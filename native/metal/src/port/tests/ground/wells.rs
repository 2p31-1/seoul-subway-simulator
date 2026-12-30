//! 지하 출구의 계단 구멍에 땅, 차도, 보도, 모퉁이나 그 밑의 다른 것이 끼어 있지 않은지 본다.
//! 출구도 함께 지어, 디딤을 밑에서 위까지 따라 오르며 그 위 2 m를 막는 것이 없는지도 본다.
use super::{Built, land, lines};
use rayon::prelude::*;
use seoul_port::material::Surfaces;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::land::Land;
use seoul_port::scene::road_grade::Clear;
use seoul_port::scene::seoul_facades::load_seoul_trees;
use seoul_port::scene::seoul_roads::{RoadTile, StreetSource};
use seoul_port::scene::stair_pit::{last, line, room};
use seoul_port::scene::stairwell::{ESCALATOR_WELL, STAIRWELL};
use seoul_port::scene::stations::exit_court::walk;
use seoul_port::scene::stations::exit_form::{exit_form, lanes};
use seoul_port::scene::stations::exit_walk::exit_walks;
use seoul_port::scene::street_finish::{SIDEWALK, Streets};
use seoul_port::scene::subway_entrances::{Entry, entrances, entrances_near, subway_entrances, threshold};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::{Arc, LazyLock};

const TILE: f64 = 4096.;

type Triangles = Vec<[[f64; 3]; 3]>;
/// 출구를 짓는 칸.
fn block(e: &Entry) -> (i32, i32) {
    ((e.x / 176.).floor() as i32, (e.z / 176.).floor() as i32)
}
/// 따로 맞추고 있는 9호선, 경의중앙선, 김포, 구로·영등포·용산·남영. 디딤 위의 흠은 적기만 한다. 역 안의 계단을 재는
/// `nothing_covers_the_stairs_of_any_hall`의 목록과 같다.
fn apart(code: &str, name: &str) -> bool {
    code.starts_with("K9") || code.starts_with("Kc") || code == "Km" || code.starts_with("K1") && matches!(name, "구로" | "영등포" | "용산" | "남영")
}

/// 출구마다 잰 것.
#[derive(Default)]
struct Found {
    all: usize,
    made: usize,
    /// 계단에 끼어 있는 땅과 길.
    stray: Vec<String>,
    /// 디딤 위 2 m를 막는 것과, 따로 맞추는 역의 것.
    low: Vec<String>,
    later: Vec<String>,
    /// 정면 보 안쪽에서 천장 밑으로 내려온 출구의 앞바닥과 길, 그리고 앞바닥을 `exit_court`가 까는 곳의 것.
    sunk: Vec<String>,
    courts: Vec<String>,
    /// 디딤을 잰 자리.
    treads: usize,
    /// 천장 밑으로 내려왔는지 보려고 보도블록의 높이를 잰 자리.
    paving: usize,
}
/// 땅과 길을 짓는 데 오래 걸려, 두 시험이 한 번 잰 것을 나누어 본다.
static FOUND: LazyLock<Found> = LazyLock::new(measure);

#[test]
fn nothing_lies_in_the_stairs_from_the_street() {
    let Found { all, made, stray, .. } = &*FOUND;
    println!("모두 {all}곳 가운데 {made}곳");
    assert!(made * 2 > *all, "구멍을 낸 출구가 너무 적다");
    stray.iter().for_each(|f| println!("  막힘 {f}"));
    assert!(stray.is_empty(), "계단에 다른 것이 끼어 있는 출구 {}곳", stray.len());
}
/// 거리의 출구에서 디딤 위 2 m 안을 땅, 차도, 보도, 출구의 바닥판, 보, 지붕, 간판, 다른 출구의 계단이 막지 않는다. 땅과 길과
/// 출구를 함께 지어 삼각형으로 잰다. 보통은 위의 노선들이고, 다른 노선은 `PLACES=Ka,Kp`, 전 노선은 `PLACES=all`이다. 구멍을 내지
/// 않아 판으로 남은 출구, 역이 따로 짓는 출구, 고가로 오르는 출구에는 잴 디딤이 없다. 건물, 마당, 역의 승강장과 대합실은 짓지 않는다.
#[test]
fn two_metres_are_free_over_the_stairs_from_the_street() {
    let Found { made, low, later, treads, .. } = &*FOUND;
    println!("출구 {made}곳에서 디딤의 자리 {treads}곳을 잼. 따로 맞추는 역 {}", later.len());
    later.iter().for_each(|f| println!("  적기만 함 {f}"));
    low.iter().for_each(|f| println!("  낮음 {f}"));
    assert!(*treads > 0, "잰 디딤이 없다");
    assert!(low.is_empty(), "디딤 위가 막힌 출구 {}곳", low.len());
}

/// 출구 뒤의 앞바닥과 길이 낮은 땅을 따라 정면 보와 천장 밑으로 내려오지 않는다. 동대문 4번에서는 보 밑에 보도블록이 비스듬히 보였다.
#[test]
fn no_paving_hangs_below_the_ceiling_of_the_stairs() {
    let Found { made, sunk, courts, paving, .. } = &*FOUND;
    println!("출구 {made}곳에서 보도블록의 자리 {paving}곳을 봄");
    assert!(*paving > 0, "잰 보도블록이 없다");
    courts.iter().for_each(|f| println!("  적기만 함 {f}"));
    sunk.iter().for_each(|f| println!("  드러남 {f}"));
    assert!(sunk.is_empty(), "천장 밑으로 보도블록이 드러난 출구 {}곳", sunk.len());
}

/// 디딤을 끝 벽에서 문턱까지 따라 오르며 그 위 2 m를 막는 것을 칸과 재질마다 모은다. 칸을 다섯 줄로 나누어, 이웃한 두 줄이 같은
/// 자리에서 막힐 때만 센다. 손잡이와 옆판은 한 줄에만 걸린다. `built`는 `parts`에서 출구의 것이 시작하는 자리다.
fn covered(e: &Entry, level: f64, parts: &[(String, Triangles)], built: usize) -> (usize, Vec<String>) {
    const CLEAR: f64 = 2.;
    const STEP: f64 = 0.15;
    /// 문턱에서 첫 자리까지. 디딤판의 모서리와 겹치지 않는 값이다.
    const FIRST: f64 = 0.06;
    /// 디딤판 끝을 이은 선에서 실제 디딤까지. 이동계단은 한 단이 0.23 m다.
    const TREAD: [f64; 2] = [-0.26, 0.1];
    /// 디딤에 붙은 낮은 것은 넘어간다.
    const LOW: f64 = 0.3;
    let (s, k) = e.yaw.sin_cos();
    let mut treads = 0;
    // 걸린 자리의 수, 가장 좁은 여유와 그 자리의 깊이.
    let mut hits: BTreeMap<String, (usize, f64, f64)> = BTreeMap::new();
    let mut hit = |what: String, room: f64, v: f64| {
        let hit = hits.entry(what).or_insert((0, room, v));
        *hit = if room < hit.1 { (hit.0 + 1, room, v) } else { (hit.0 + 1, hit.1, hit.2) };
    };
    for lane in lanes(e.width, exit_form(e).mouth.unwrap_or("s")) {
        let wide = lane.width / 2. - if lane.lift { 0.36 } else { 0.3 };
        let count = ((last(e) - FIRST) / STEP).floor() as i32;
        for v in (0..count).rev().map(|i| FIRST + f64::from(i) * STEP) {
            // 줄마다 막는 것과 그 높이. 디딤이 없으면 이름이 비어 있다.
            let rows: [Option<(&str, f64)>; 5] = std::array::from_fn(|i| {
                let (u, w) = (lane.u + wide * (i as f64 - 2.) / 2., v - e.length / 2.);
                let (x, z) = (e.x + k * u + s * w, e.z - s * u + k * w);
                let faces: Vec<(usize, f64)> =
                    parts.iter().enumerate().flat_map(|(n, (_, list))| list.iter().filter_map(move |t| height(t, x, z)).map(move |y| (n, y - level))).collect();
                let flat = line(&lane, v);
                let tread = faces.iter().filter(|(n, y)| *n >= built && *y > flat + TREAD[0] && *y < flat + TREAD[1]).map(|f| f.1).fold(f64::NEG_INFINITY, f64::max);
                if !tread.is_finite() {
                    return Some(("", 0.));
                }
                treads += 1;
                let over = faces.iter().filter(|(_, y)| *y > tread + LOW && *y < tread + CLEAR).min_by(|a, b| a.1.total_cmp(&b.1));
                over.map(|(n, y)| (parts[*n].0.as_str(), y - tread))
            });
            for pair in rows.windows(2) {
                if let [Some((a, p)), Some((b, q))] = pair {
                    match (a.is_empty(), b.is_empty()) {
                        (true, true) => hit("디딤 없음".into(), 0., v),
                        (false, false) => {
                            let (what, room) = if p <= q { (a, p) } else { (b, q) };
                            hit(what.to_string(), *room, v);
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    (treads, hits.into_iter().map(|(what, (n, room, v))| format!("{what} {n}점, 문턱에서 {v:.1} m 안쪽의 여유 {room:.2}")).collect())
}

fn measure() -> Found {
    let mut out = Found::default();
    let far = [STAIRWELL, ESCALATOR_WELL].map(|m| format!("{m:?}"));
    for key in lines(&["K1", "K2", "K3", "K4", "K5", "K6", "K7", "K8", "K9", "Kc", "Kb", "Ks", "Ki"]) {
        let (c, land) = land(&key, 1.);
        let mine: Vec<&Entry> = entrances()
            .filter(|e| c.stations.iter().any(|s| s.stop.name == e.station && (c.frame(s.d).x - e.x).hypot(c.frame(s.d).z - e.z) < 500.))
            .collect();
        let open: Vec<&Entry> = mine.iter().copied().filter(|e| land.dug(e)).collect();
        println!("{key}: 출구 {}곳 가운데 {}곳에 계단을 냄", mine.len(), open.len());
        mine.iter().filter(|e| !land.dug(e)).for_each(|e| println!("  판으로 남음 {} {}", e.station, e.exit));
        (out.all, out.made) = (out.all + mine.len(), out.made + open.len());
        // 출구와 그 앞의 길. 옆 칸의 출구가 땅 밑으로 들어오기도 한다.
        let blocks: BTreeSet<(i32, i32)> = open.iter().flat_map(|e| entrances_near(e.x, e.z).filter(move |o| (o.x - e.x).hypot(o.z - e.z) < 30.)).map(block).collect();
        let fitted = Surfaces::open();
        load_seoul_trees(&fitted);
        let exits: BTreeMap<(i32, i32), Vec<(String, Built)>> = blocks
            .into_iter()
            .map(|at| {
                let cell = |i: i32| ((f64::from(i) + 0.5) * 176. / 250.).floor() as i32;
                let cells: HashSet<(i32, i32)> = (-2..=2).flat_map(|a| (-2..=2).map(move |b| (cell(at.0) + a, cell(at.1) + b))).collect();
                let road = Streets { roads: land.roads.clone(), tiles: Arc::new(cells) }.check();
                let mut b = Batch::new(&c, &fitted, "Exits");
                b.streets = Some(road.clone());
                subway_entrances(&b, &*land, at);
                exit_walks(&b, &*land, at, &|_, _| f64::NEG_INFINITY, &road);
                // 멀리서만 구멍을 덮는 판은 가까이에서 보이지 않는다.
                (at, Built::by_material(&b.finish()).into_iter().filter(|(what, _)| !far.contains(what)).collect())
            })
            .collect();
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
            let paved = format!("{SIDEWALK:?}");
            let found: Vec<(&Entry, Option<String>, [usize; 2], Option<String>, Option<String>)> = list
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
                    let told = |list: &[String]| (!list.is_empty()).then(|| format!("{key} {} {} [{}] 길이 {:.1} ({:.0}, {:.0})", e.station, e.exit, list.join(", "), e.length, e.x, e.z));
                    let stray = told(&list);
                    let built = parts.len();
                    let around: BTreeSet<(i32, i32)> = entrances_near(e.x, e.z).filter(|o| (o.x - e.x).hypot(o.z - e.z) < 30.).map(block).collect();
                    parts.extend(around.iter().filter_map(|at| exits.get(at)).flatten().map(|(what, b)| (format!("출구 {what}"), near(&b.0, e))));
                    // 출구의 바닥에 깐 보도블록이 보에서 끝 벽까지 천장 밑으로 얼마나 내려왔는지 잰다.
                    let (mut under, mut paving) = (0_f64, 0);
                    for v in (0..46).map(|i| e.length - 0.15 + f64::from(i) * 0.15).filter(|v| *v < last(e)) {
                        let Some([low, high]) = room(e, v) else { continue };
                        for side in [-0.8, -0.4, 0., 0.4, 0.8] {
                            let (u, w) = (side * (e.width / 2. - 0.3), v - e.length / 2.);
                            let (x, z) = (e.x + k * u + s * w, e.z - s * u + k * w);
                            let faces = parts[built..].iter().filter(|(what, _)| what.contains(&paved)).flat_map(|(_, list)| list);
                            under = faces.filter_map(|t| height(t, x, z)).inspect(|_| paving += 1).map(|y| y - level).filter(|y| *y > low && *y < high).fold(under, |most, y| most.max(high - y));
                        }
                    }
                    let sunk = if under > 0. { vec![format!("천장보다 {under:.2} 낮음")] } else { vec![] };
                    let (treads, low) = covered(e, level, &parts, built);
                    Some((*e, stray, [treads, paving], told(&low), told(&sunk)))
                })
                .collect();
            for (e, stray, [treads, paving], low, sunk) in found {
                out.stray.extend(stray);
                out.treads += treads;
                out.paving += paving;
                let to = if apart(&key, e.station) { &mut out.later } else { &mut out.low };
                to.extend(low);
                let to = if walk(e).is_some() { &mut out.courts } else { &mut out.sunk };
                to.extend(sunk);
            }
        }
    }
    out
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
