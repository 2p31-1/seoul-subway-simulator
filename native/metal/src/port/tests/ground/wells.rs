//! 지하 출구의 계단 구멍에 땅, 차도, 보도, 모퉁이나 그 밑의 다른 것이 끼어 있지 않은지 본다.
use super::{Built, land, lines};
use rayon::prelude::*;
use seoul_port::material::Surfaces;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::land::Land;
use seoul_port::scene::road_grade::Clear;
use seoul_port::scene::seoul_roads::{RoadTile, StreetSource};
use seoul_port::scene::stair_pit::room;
use seoul_port::scene::street_finish::Streets;
use seoul_port::scene::subway_entrances::{Entry, entrances, threshold};
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

const TILE: f64 = 4096.;

#[test]
fn nothing_lies_in_the_stairs_from_the_street() {
    let (mut failed, mut all, mut made) = (vec![], 0, 0);
    for key in lines(&["K1", "K2", "K3", "K4", "K5", "K6", "K7", "K8", "K9", "Kc", "Kb", "Ks", "Ki"]) {
        let (c, land) = land(&key, 1.);
        let mine: Vec<&Entry> = entrances()
            .filter(|e| c.stations.iter().any(|s| s.stop.name == e.station && (c.frame(s.d).x - e.x).hypot(c.frame(s.d).z - e.z) < 500.))
            .collect();
        let open: Vec<&Entry> = mine.iter().copied().filter(|e| land.dug(e)).collect();
        println!("{key}: 출구 {}곳 가운데 {}곳에 계단을 냄", mine.len(), open.len());
        mine.iter().filter(|e| !land.dug(e)).for_each(|e| println!("  판으로 남음 {} {}", e.station, e.exit));
        (all, made) = (all + mine.len(), made + open.len());
        let kit = Surfaces::open();
        let envelope = land.envelope.clone();
        let clearance: Arc<Clear> = Arc::new(move |x: f64, z: f64, w: f64, l: f64, r: f64| envelope.floor(x, z, w, l, r));
        let source = StreetSource { course: c.clone(), kit: kit.clone(), land: land.clone(), clearance, grade: land.grade.clone() };
        let mut tiles: BTreeMap<(i32, i32), Vec<&Entry>> = BTreeMap::new();
        for e in open {
            tiles.entry(((e.x / TILE).floor() as i32, (e.z / TILE).floor() as i32)).or_default().push(e);
        }
        for (tile, list) in tiles {
            let mut ground = land.surface.mesh(tile);
            let middle = [tile.0, tile.1].map(|k| (f64::from(k) + 0.5) * TILE);
            let whole: Vec<[[f32; 3]; 3]> = std::mem::take(&mut ground.indices)
                .as_chunks::<3>()
                .0
                .iter()
                .map(|t| {
                    t.map(|i| {
                        let p = ground.vertices[i as usize].p();
                        [(p.x + middle[0]) as f32, p.y as f32, (p.z + middle[1]) as f32]
                    })
                })
                .collect();
            let found: Vec<String> = list
                .par_iter()
                .filter_map(|e| {
                    let (i, j) = ((e.x / 250.).floor() as i32, (e.z / 250.).floor() as i32);
                    let cells: HashSet<(i32, i32)> = (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b))).collect();
                    let streets = Streets { roads: land.roads.clone(), tiles: Arc::new(cells.clone()) };
                    let mut parts = vec![("땅".to_string(), near(&whole, e))];
                    for cell in cells {
                        let mut grove = Batch::new(&c, &kit, "");
                        grove.streets = Some(streets.check());
                        let made = RoadTile::new(&source, &grove, cell, &streets);
                        parts.push(("차도".into(), near(&Built::new(&made.pavement).0, e)));
                        parts.extend(Built::by_material(&made.street).into_iter().map(|(what, b)| (format!("보도와 시설 {what}"), near(&b.0, e))));
                    }
                    let level = threshold(&*land, e)?;
                    let (s, k) = e.yaw.sin_cos();
                    let mut hits: BTreeMap<&str, (usize, f64, f64, f64)> = BTreeMap::new();
                    for step in 0..46 {
                        let v = 0.9 + f64::from(step) * 0.3;
                        let Some([low, high]) = room(e, v) else { continue };
                        for side in [-0.8, -0.4, 0., 0.4, 0.8] {
                            let (u, w) = (side * (e.width / 2. - 0.3), v - e.length / 2.);
                            let (x, z) = (e.x + k * u + s * w, e.z - s * u + k * w);
                            for (what, list) in &parts {
                                for y in list.iter().filter_map(|t| height(t, x, z)).map(|y| y - level).filter(|y| *y > low && *y < high) {
                                    // 걸린 점의 수, 처음 걸린 깊이, 문턱에서 잰 가장 낮은 곳과 높은 곳.
                                    let what = if what == "차도" && !streets.contains(x, z, 0.) { "모퉁이" } else { what };
                                    let hit = hits.entry(what).or_insert((0, v, y, y));
                                    *hit = (hit.0 + 1, hit.1, hit.2.min(y), hit.3.max(y));
                                }
                            }
                        }
                    }
                    let list: Vec<String> = hits.iter().map(|(what, (n, v, a, b))| format!("{what} {n}점 {v:.1} m부터 {a:.2}~{b:.2}")).collect();
                    (!hits.is_empty()).then(|| format!("{key} {} {} [{}] 길이 {:.1} ({:.0}, {:.0})", e.station, e.exit, list.join(", "), e.length, e.x, e.z))
                })
                .collect();
            failed.extend(found);
        }
    }
    println!("모두 {all}곳 가운데 {made}곳");
    assert!(made * 2 > all, "구멍을 낸 출구가 너무 적다");
    failed.iter().for_each(|f| println!("  막힘 {f}"));
    assert!(failed.is_empty(), "계단에 다른 것이 끼어 있는 출구 {}곳", failed.len());
}

fn near(list: &[[[f32; 3]; 3]], e: &Entry) -> Vec<[[f64; 3]; 3]> {
    const REACH: f64 = 16.;
    let apart = |t: &[[f64; 3]; 3], k: usize, m: f64| t.iter().all(|p| p[k] < m - REACH) || t.iter().all(|p| p[k] > m + REACH);
    list.iter().map(|t| t.map(|p| p.map(f64::from))).filter(|t| !apart(t, 0, e.x) && !apart(t, 2, e.z)).collect()
}
/// 위에서 본 점이 세모 안이면 거기의 높이.
pub fn height([a, b, c]: &[[f64; 3]; 3], x: f64, z: f64) -> Option<f64> {
    let area = (b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0]);
    if area.abs() < 1e-6 {
        return None;
    }
    let u = ((x - a[0]) * (c[2] - a[2]) - (z - a[2]) * (c[0] - a[0])) / area;
    let v = ((b[0] - a[0]) * (z - a[2]) - (b[2] - a[2]) * (x - a[0])) / area;
    (u >= 0. && v >= 0. && u + v <= 1.).then(|| a[1] + (b[1] - a[1]) * u + (c[1] - a[1]) * v)
}
