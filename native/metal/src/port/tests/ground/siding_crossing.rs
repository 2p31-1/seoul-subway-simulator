//! 측선이 땅에서 길을 건너는 자리. 만들어진 면으로, 보도의 바깥 끝까지 침목 끝이 포장에 묻히는지, 연석과 보도가 레일을
//! 덮지 않는지, 끊긴 연석과 보도의 끝에 턱이 없는지 본다.
use super::spur::{at, top};
use super::{Built, land};
use seoul_port::material::{Mat, Surfaces};
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::land::{Cell, Land};
use seoul_port::scene::road_grade::Clear;
use seoul_port::scene::seoul_facades::load_seoul_trees;
use seoul_port::scene::seoul_roads::{RoadTile, StreetSource};
use seoul_port::scene::street_finish::{ASPHALT, SIDEWALK, Streets};
use std::sync::Arc;

/// 건널목의 이름, 가운데, 길의 번호. 송탄역 북쪽의 15도 건널목과 같은 측선의 다른 건널목 둘.
const SITES: [(&str, [f64; 2], f64); 3] = [("송탄 북쪽", [6698., 54056.], 3676.), ("군용선 남쪽", [6630., 53817.], 2069.), ("세마 쪽", [6402., 53276.], 3713.)];
const SLEEPER: f64 = 1.3;

#[test]
fn sidings_cross_the_roads_in_pavement() {
    super::road_features();
    let (course, land) = land("K1S", 1.);
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let envelope = land.envelope.clone();
    let clearance: Arc<Clear> = Arc::new(move |x: f64, z: f64, w: f64, l: f64, r: f64| envelope.floor(x, z, w, l, r));
    let source = StreetSource { course: course.clone(), kit: kit.clone(), land: land.clone(), clearance, grade: land.grade.clone() };
    let mut failed = vec![];
    for (name, [x, z], salt) in SITES {
        let cells = |r: f64| {
            let of = move |v: f64| ((v - r) / 250.).floor() as i32..=((v + r) / 250.).floor() as i32;
            of(x).flat_map(move |i| of(z).map(move |j| (i, j))).collect::<Vec<Cell>>()
        };
        let streets = Streets { roads: source.grade.roads.clone(), tiles: Arc::new(cells(100.).into_iter().collect()) };
        let mut faces = [Built(vec![]), Built(vec![]), Built(vec![])];
        for cell in cells(100.) {
            let mut grove = Batch::new(&course, &kit, "");
            grove.streets = Some(streets.check());
            let tile = RoadTile::new(&source, &grove, cell, &streets);
            for (all, built) in faces.iter_mut().zip([Built::of(&tile.pavement, |m| m == ASPHALT), Built::of(&tile.street, |m| m == SIDEWALK), Built::of(&tile.street, |m| m == Mat::BASE)]) {
                all.0.extend(built.0.into_iter().filter(|t| t.iter().any(|p| (f64::from(p[0]) - x).hypot(f64::from(p[2]) - z) < 90.)));
            }
        }
        let [road, walk, kerb] = &faces;
        // 둘레의 길: 두 끝, 반너비, 두 끝의 높이, 이 건널목의 길인가.
        let ways: Vec<_> = cells(100.)
            .into_iter()
            .flat_map(|cell| land.roads.corrected(cell))
            .map(|id| {
                let (r, g) = (&land.roads[id], land.grade.profile(id));
                ([r.x, r.z, r.u, r.v], r.width / 2., [g.a, g.b], r.chained && r.salt == salt && !r.bridge)
            })
            .filter(|(r, ..)| (r[2] - r[0]).hypot(r[3] - r[1]) > 1. && ((r[0] + r[2]) / 2. - x).hypot((r[1] + r[3]) / 2. - z) < 90.)
            .collect();
        let local = |[a, b, u, v]: [f64; 4], p: [f64; 2]| {
            let l = (u - a).hypot(v - b);
            let (dx, dz) = ((u - a) / l, (v - b) / l);
            ((p[0] - a) * dx + (p[1] - b) * dz, (p[1] - b) * dx - (p[0] - a) * dz, l)
        };
        // 이 길을 가로지르는 측선에서 이어진 토막들.
        let mut rows: Vec<[f64; 4]> = vec![];
        let near: Vec<[f64; 4]> = cells(100.).iter().filter_map(|c| super::FILES.land.yards.get(c)).flat_map(|r| r.iter().copied()).filter(|r| ((r[0] + r[2]) / 2. - x).hypot((r[1] + r[3]) / 2. - z) < 60.).collect();
        for row in &near {
            let crosses = ways.iter().filter(|w| w.3).any(|(r, ..)| {
                let ((s, p, l), (t, q, _)) = (local(*r, [row[0], row[1]]), local(*r, [row[2], row[3]]));
                p * q < 0. && (0. ..=l).contains(&(s + (t - s) * p / (p - q)))
            });
            if crosses {
                rows.push(*row);
            }
        }
        let mut n = 0;
        while n < rows.len() {
            let ends = [[rows[n][0], rows[n][1]], [rows[n][2], rows[n][3]]];
            let more: Vec<_> = near.iter().filter(|r| !rows.contains(r) && (ends.contains(&[r[0], r[1]]) || ends.contains(&[r[2], r[3]]))).copied().collect();
            rows.extend(more);
            n += 1;
        }
        assert!(rows.iter().any(|r| land.siding_rail((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.).is_some()), "{name}: 그려지는 측선이 없다");
        let (mut seen, mut bare, mut covered) = (0, vec![], vec![]);
        for row in &rows {
            let long = (row[2] - row[0]).hypot(row[3] - row[1]);
            for (i, q) in (0..(long / 0.3) as usize).flat_map(|i| [-SLEEPER, -0.75, 0.75, SLEEPER].map(move |q| (i, q))) {
                let p = at(*row, i as f64 * 0.3, q);
                // 다른 길의 포장 위는 그 길의 높이다.
                if ways.iter().filter(|w| !w.3).any(|(r, half, ..)| { let (t, q, l) = local(*r, p); (-0.5..l + 0.5).contains(&t) && q.abs() < half + 0.5 }) {
                    continue;
                }
                let on = ways.iter().filter(|w| w.3).find_map(|(r, half, [a, b], _)| {
                    let (t, q, l) = local(*r, p);
                    let walk = if *half >= 5. { 2.61 } else { 1.69 };
                    ((0. ..=l).contains(&t) && q.abs() < half + walk).then(|| a + (b - a) * t / l)
                });
                let Some(y) = on else { continue };
                seen += 1;
                let at = p.map(|v| (v * 10.).round() / 10.);
                if (top(&[road], p, y + 0.3) - y).abs() > 0.1 {
                    bare.push(at);
                }
                if q.abs() < 1. && top(&[walk, kerb], p, y + 0.45) > y + 0.03 {
                    covered.push(at);
                }
            }
        }
        // 길을 따라가며 연석과 보도의 윗면에 턱이 있는지.
        let mut worst = (0., [0.; 2]);
        for (r, half, [a, b], _) in ways.iter().filter(|w| w.3) {
            let long = (r[2] - r[0]).hypot(r[3] - r[1]);
            for (q, face) in [-1., 1.].into_iter().flat_map(|s| [(s * (half + 0.075), kerb), (s * (half + if *half >= 5. { 1.38 } else { 0.92 }), walk)]) {
                let mut last: Option<f64> = None;
                for i in 0..=(long / 0.1) as usize {
                    let (t, p) = (i as f64 * 0.1, at(*r, i as f64 * 0.1, q));
                    let beside = rows.iter().any(|row| { let (t, q, l) = local(*row, p); (-6. ..l + 6.).contains(&t) && q.abs() < 6. });
                    let other = ways.iter().filter(|w| !w.3).any(|(r, half, ..)| { let (t, q, l) = local(*r, p); (-3. ..l + 3.).contains(&t) && q.abs() < half + 3. });
                    if !beside || other {
                        last = None;
                        continue;
                    }
                    let y = a + (b - a) * t / long;
                    let high = top(&[road, face], p, y + 0.45) - y;
                    if let Some(step) = last.map(|l| (high - l).abs()).filter(|step| *step > worst.0) {
                        worst = (step, p);
                    }
                    last = Some(high);
                }
            }
        }
        println!("{name}: 본 점 {seen}, 드러난 침목 {}, 덮인 레일 {}, 가장 큰 턱 {:.3} m {:.0?}", bare.len(), covered.len(), worst.0, worst.1);
        if seen < 60 || !bare.is_empty() || !covered.is_empty() || worst.0 > 0.05 {
            failed.push((name, seen, bare.into_iter().take(8).collect::<Vec<_>>(), covered.into_iter().take(8).collect::<Vec<_>>(), worst));
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}
