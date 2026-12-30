//! 서빙고로를 건너는 군용선 건널목. 만들어진 면으로, 레일의 양옆이 보도의 바깥 끝까지 포장에 묻혀 침목이 드러나지
//! 않는지와 끊긴 보도와 연석의 끝에 턱이 없는지 본다.
use super::{Built, land};
use seoul_port::material::{Mat, Surfaces};
use seoul_port::scene::base_crossing::near;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::land::Cell;
use seoul_port::scene::road_grade::Clear;
use seoul_port::scene::road_meet::Meets;
use seoul_port::scene::seoul_facades::load_seoul_trees;
use seoul_port::scene::seoul_roads::{RoadTile, StreetSource};
use seoul_port::scene::street_finish::{ASPHALT, SIDEWALK, Streets};
use std::sync::Arc;

/// base_crossing.rs의 `TRACK`에서 건널목을 지나는 점들.
const TRACK: [[f64; 2]; 13] = [
    [732.4, 5132.7],
    [740.3, 5128.2],
    [747.9, 5123.4],
    [755.4, 5118.4],
    [762.7, 5113.1],
    [769.8, 5107.5],
    [776.7, 5101.8],
    [783.5, 5095.8],
    [790.1, 5089.6],
    [796.5, 5083.3],
    [802.7, 5076.8],
    [808.8, 5070.1],
    [814.7, 5063.3],
];
/// 침목의 반 길이보다 조금 넓게.
const SLEEPER: f64 = 1.3;
/// 남쪽 끝의 램프, 동쪽으로 가는 차도, 북쪽 끝의 차도: 양 끝과 반너비.
const RAMP: ([f64; 4], f64) = ([703., 5131., 814., 5104.], 5.);
const EAST: ([f64; 4], f64) = ([765.1, 5107.6, 782., 5106.], 5.);
const WEST: ([f64; 4], f64) = ([819., 5076., 808., 5077.], 10.);
/// 차도의 가장자리에서 보도의 바깥 끝까지. 끝의 5 cm는 재지 않는다.
const WALK: f64 = 2.61;

/// 길을 따라 `t`, 오른쪽으로 `q`인 점.
pub(super) fn at([x, z, u, v]: [f64; 4], t: f64, q: f64) -> [f64; 2] {
    let l = (u - x).hypot(v - z);
    let (dx, dz) = ((u - x) / l, (v - z) / l);
    [x + dx * t - dz * q, z + dz * t + dx * q]
}
/// 길의 오른쪽으로 잰 거리.
fn aside([x, z, u, v]: [f64; 4], p: [f64; 2]) -> f64 {
    ((p[1] - z) * (u - x) - (p[0] - x) * (v - z)) / (u - x).hypot(v - z)
}
/// 이 점의 면 가운데 `most`보다 낮은 것의 가장 높은 데.
pub(super) fn top(faces: &[&Built], [x, z]: [f64; 2], most: f64) -> f64 {
    let over = faces.iter().flat_map(|b| &b.0).filter_map(|t| {
        let [a, b, c] = t.map(|p| p.map(f64::from));
        let area = (b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0]);
        if area.abs() < 1e-6 {
            return None;
        }
        let u = ((x - a[0]) * (c[2] - a[2]) - (z - a[2]) * (c[0] - a[0])) / area;
        let v = ((b[0] - a[0]) * (z - a[2]) - (b[2] - a[2]) * (x - a[0])) / area;
        (u >= -1e-4 && v >= -1e-4 && u + v <= 1.0002).then(|| a[1] + (b[1] - a[1]) * u + (c[1] - a[1]) * v)
    });
    over.filter(|y| *y < most).fold(f64::NEG_INFINITY, f64::max)
}

/// 건널목 둘레의 서빙고로는 차로 수만 바뀌며 이어지는 길이라 교차로가 아니다. yard-roads.json이 동쪽행 차도를 꺾어
/// 이어지는 두 토막이 가로지르는 길로 보였고, 지도에 없는 신호등과 횡단보도가 섰다.
#[test]
fn no_junction_is_made_of_one_road_beside_the_spur() {
    super::road_features();
    let (_, land) = land("Kc", 1.);
    let meets = Meets::new(&land.grade, (3, 20));
    let mut seen = 0;
    for (i, way) in meets.ways.iter().enumerate().filter(|(_, w)| w.main) {
        let [x, z] = way.at(way.length / 2., 0.);
        if !near(x, z) {
            continue;
        }
        seen += 1;
        let meeting = meets.meeting(i as u32);
        assert!(meeting.junctions.is_empty() && meeting.stops.is_empty(), "{x:.0} {z:.0}: {:?} {:?}", meeting.junctions, meeting.stops);
    }
    assert!(seen >= 8, "{seen}");
}

#[test]
fn the_spur_crosses_the_road_and_its_walks_in_pavement() {
    super::road_features();
    let (course, land) = land("Kc", 1.);
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let envelope = land.envelope.clone();
    let clearance: Arc<Clear> = Arc::new(move |x: f64, z: f64, w: f64, l: f64, r: f64| envelope.floor(x, z, w, l, r));
    let source = StreetSource { course: course.clone(), kit: kit.clone(), land: land.clone(), clearance, grade: land.grade.clone() };
    let cells: Vec<Cell> = (2..=3).map(|i| (i, 20)).collect();
    let streets = Streets { roads: source.grade.roads.clone(), tiles: Arc::new(cells.iter().copied().collect()) };
    let close = |mut built: Built| {
        built.0.retain(|t| t.iter().any(|p| (f64::from(p[0]) - 775.).hypot(f64::from(p[2]) - 5095.) < 120.));
        built
    };
    let (mut road, mut walk, mut kerb) = (Built(vec![]), Built(vec![]), Built(vec![]));
    for cell in &cells {
        let mut grove = Batch::new(&course, &kit, "");
        grove.streets = Some(streets.check());
        let tile = RoadTile::new(&source, &grove, *cell, &streets);
        road.0.extend(close(Built::of(&tile.pavement, |m| m == ASPHALT)).0);
        walk.0.extend(close(Built::of(&tile.street, |m| m == SIDEWALK)).0);
        kerb.0.extend(close(Built::of(&tile.street, |m| m == Mat::BASE)).0);
    }
    let ids = land.roads.corrected((3, 20));
    let level = ids.into_iter().find(|id| {
        let r = &land.roads[*id];
        [r.x, r.z, r.u, r.v].iter().zip(EAST.0).all(|(a, b)| (a - b).abs() < 0.05)
    });
    let level = land.grade.profile(level.expect("동쪽으로 가는 차도가 지도의 자리에 없다")).a;

    // 남쪽 보도의 바깥 끝에서 북쪽 보도의 바깥 끝까지, 두 레일과 침목 끝의 자리.
    let (mut seen, mut bare) = (0, vec![]);
    for w in TRACK.windows(2) {
        let row = [w[0][0], w[0][1], w[1][0], w[1][1]];
        let long = (row[2] - row[0]).hypot(row[3] - row[1]);
        for (i, q) in (0..(long / 0.3) as usize).flat_map(|i| [-SLEEPER, -0.75, 0., 0.75, SLEEPER].map(move |q| (i, q))) {
            let p = at(row, i as f64 * 0.3, q);
            if aside(RAMP.0, p) > RAMP.1 + WALK || aside(WEST.0, p) > WEST.1 + WALK {
                continue;
            }
            seen += 1;
            let y = top(&[&road], p, level + 1.) - level;
            if y.abs() > 0.1 {
                bare.push((p.map(|v| (v * 10.).round() / 10.), y));
            }
        }
    }
    assert!(seen > 1000, "{seen}");
    assert!(bare.is_empty(), "포장이 레일 높이가 아닌 자리 {}: {:?}", bare.len(), &bare[..bare.len().min(12)]);

    // 끊긴 보도와 연석, 분리대의 끝을 따라가며 잰 높이에 턱이 없다.
    let runs = [
        ("남쪽 보도", RAMP.0, RAMP.1 + 1.38, [16., 53.], vec![&road, &walk]),
        ("남쪽 연석", RAMP.0, RAMP.1 + 0.075, [21., 56.], vec![&road, &kerb]),
        ("분리대", EAST.0, -EAST.1 - 0.05, [2., 7.5], vec![&road, &kerb]),
    ];
    for (name, row, q, [from, to], faces) in runs {
        let heights: Vec<f64> = (0..=((to - from) / 0.1) as usize).map(|i| top(&faces, at(row, from + i as f64 * 0.1, q), level + 0.45) - level).collect();
        let step = heights.windows(2).map(|h| (h[1] - h[0]).abs()).fold(0., f64::max);
        let (low, high) = heights.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), y| (a.min(*y), b.max(*y)));
        println!("{name}: {low:.3}~{high:.3} m, 가장 큰 턱 {step:.3} m");
        assert!(low > -0.1 && low < 0.05 && high > 0.1 && step < 0.05, "{name}: {low:.3}~{high:.3}, 턱 {step:.3}");
    }
}
