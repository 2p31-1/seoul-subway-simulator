//! 지도의 측선이 땅에서 뜨지 않고 서로 이어지는지 본다. 자리와 모양은 그려지는
//! 그대로 읽는다. 측선은 배경이고 열차가 다니지 않는다.
use super::{FILES, land, lines};
use seoul_port::course::Course;
use seoul_port::material::{Mat, Material, Surfaces, mat};
use seoul_port::model::Model;
use seoul_port::scene::airport_beside::{airport, on_line};
use seoul_port::scene::daebang::underpass_roof;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::land::{Land, SideTrack, Surface};
use seoul_port::scene::seoul_land::SeoulLand;
use seoul_port::scene::way::{gap_at, side_roads};
use seoul_port::scene::siding_map::spans;
use seoul_port::scene::wide_yards::onto_refuge_road;
use seoul_port::scene::wayside::{cross_section, road_axes};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

type Columns = [[f64; 3]; 4];
fn placed(model: &Model, key: Mat) -> Vec<Columns> {
    let draws = model.draws.iter().filter(|d| d.material == key);
    draws.flat_map(|d| d.instances.iter().map(|i| i.columns.map(|c| c.map(f64::from)))).collect()
}
fn long(v: [f64; 3]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}
fn middle(m: &Columns) -> [i64; 2] {
    [0, 2].map(|k| (m[3][k] * 50.).round() as i64)
}

/// 수원 북쪽의 서쪽 바깥 측선에서는 두 칸만 비탈의 높이 안에 들어, 옹벽 사이로 흙판처럼 튀어나왔다. 여주역 앞에 길게 이어지는
/// 비탈은 그대로 있다.
#[test]
fn no_bank_stands_alone_north_of_suwon() {
    let kit: Arc<Surfaces> = Surfaces::open();
    let slopes = |c: &Arc<Course>, land: &SeoulLand, cell: (i32, i32)| {
        let b = Batch::new(c, &kit, "");
        land.sidetracks(&b, cell);
        placed(&b.finish(), mat("yard-slope"))
    };
    for dir in [1., -1.] {
        let (c, land) = land("K1S", dir);
        let found = slopes(&c, &land, (6, 131));
        for [x, z] in [[1741., 32923.1], [1745.85, 32936.95]] {
            assert!(land.background_tracks((6, 131)).iter().any(|t| ((t.x + t.u) / 2. - x).hypot((t.z + t.v) / 2. - z) < 0.2), "{dir}: 측선이 없다");
            let on = found.iter().filter(|m| (m[3][0] - x).hypot(m[3][2] - z) < 0.5).count();
            assert_eq!(on, 0, "{dir}: {x} {z}");
        }
    }
    let (c, land) = land("Kh", 1.);
    let p = c.frame(c.stations.last().unwrap().d);
    let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
    let cells = (i - 2..=i + 2).flat_map(|a| (j - 2..=j + 2).map(move |b| (a, b)));
    let long: usize = cells.map(|cell| slopes(&c, &land, cell).len()).sum();
    assert!(long >= 3, "여주역 앞의 비탈 {long}칸");
}

/// 측선의 전주를 가까이 보는 구내: 노선, 역, 거기에 서는 전주의 가장 적은 수.
const MAST_YARDS: [(&str, &str, usize); 4] = [("K1", "석계", 50), ("K1S", "의왕", 50), ("K1S", "천안", 50), ("K1S", "두정", 5)];
/// 측선 전주의 기초는 어느 측선의 두 레일 사이에도 없고, 두 선로 사이가 4 m를 넘으면 양쪽에서 2 m를 비운다. 4.1~4.3 m인 의왕에서는
/// 제 선로에서 2.32 m를 비우느라 옆 선로에서 1.8 m에 섰다. 4 m가 안 되는 곳은 비킬 자리가 없어 수만 적는다.
#[test]
fn siding_masts_keep_off_the_next_siding() {
    let kit: Arc<Surfaces> = Surfaces::open();
    let mut bad = vec![];
    for (key, name, least) in MAST_YARDS {
        let (c, land) = land(key, 1.);
        let p = c.frame(c.stations.iter().find(|s| &*s.stop.name == name && !s.absent).unwrap().d);
        let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
        let (mut masts, mut rows) = (vec![], vec![]);
        for cell in (i - 4..=i + 4).flat_map(|a| (j - 4..=j + 4).map(move |b| (a, b))) {
            let b = Batch::new(&c, &kit, "");
            land.sidetracks(&b, cell);
            // 전주의 기초는 0.42 m 너비에 높이 1.12 m인 상자다.
            let size = |m: &Columns| (long(m[0]) - 0.42).abs() < 0.005 && (long(m[1]) - 1.12).abs() < 0.005 && (long(m[2]) - 0.42).abs() < 0.005;
            masts.extend(placed(&b.finish(), Mat::CEMENT).into_iter().filter(size).map(|m| m[3]));
            rows.extend(land.background_tracks(cell).into_iter().chain(land.siding_bridges(cell)));
        }
        let mut narrow = 0;
        for [x, y, z] in &masts {
            // 둘레의 측선까지: 거리와 그 쪽.
            let near: Vec<(f64, [f64; 2])> = rows
                .iter()
                .filter(|t| (t.x - x).abs() < 30. && (t.z - z).abs() < 30.)
                .filter_map(|t| {
                    let (dx, dz) = (t.u - t.x, t.v - t.z);
                    let k = (((x - t.x) * dx + (z - t.z) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
                    let (a, b) = (t.x + k * dx - x, t.z + k * dz - z);
                    let off = a.hypot(b);
                    (off < 6. && (t.y + (t.h - t.y) * k + 0.73 - y).abs() < 1.5).then(|| (off, [a / off.max(1e-9), b / off.max(1e-9)]))
                })
                .collect();
            let Some((first, way)) = near.iter().copied().min_by(|a, b| a.0.total_cmp(&b.0)) else { continue };
            // 선로의 가운데에서 0.75 m 안에 기초가 걸치는가.
            if first < 0.75 + 0.21 {
                bad.push(format!("{name} {x:.1} {z:.1}: 두 레일 사이, 가운데에서 {first:.2} m"));
            }
            if first < 1.99 {
                narrow += 1;
                // 제 선로는 어깨의 거리(2.0 m나 2.32 m)에 있다.
                let across = near.iter().filter(|(_, w)| w[0] * way[0] + w[1] * way[1] < -0.9).map(|q| q.0).fold(f64::INFINITY, f64::min);
                if across < 2.34 && first + across > 4.05 {
                    bad.push(format!("{name} {x:.1} {z:.1}: 한쪽은 {first:.2} m, 다른 쪽은 {across:.2} m"));
                }
            }
        }
        println!("{name}: 측선 전주 {}본, 옆 측선까지 2 m가 안 되는 것 {narrow}본", masts.len());
        assert!(masts.len() >= least, "{name}: {}", masts.len());
    }
    assert!(bad.is_empty(), "{}곳\n{}", bad.len(), bad[..bad.len().min(20)].join("\n"));
}
/// 짧은 다리 위의 측선 가운데 두 선로가 갈라지는 곳: 노선과 그 한가운데.
const DECKS: [(&str, &str, [f64; 2]); 6] = [
    ("K1", "가능", [5811., -20385.]),
    ("K1", "의정부", [5991., -19406.]),
    ("K1S", "천안", [15015., 83281.]),
    ("K1", "덕정", [7349., -30959.]),
    ("K1", "덕정", [7354., -30894.]),
    ("K1S", "아산", [11267., 85946.]),
];
/// 거기서도 가까운 두 선로는 긴 침목 하나에 놓인다. 다리의 칸이 옆 선로를 보지 않아 온전한 침목이 2.4 m까지 겹쳤다.
#[test]
fn side_tracks_on_short_bridges_share_their_ties() {
    let kit: Arc<Surfaces> = Surfaces::open();
    let mut bad = vec![];
    for (key, name, [x, z]) in DECKS {
        let (c, land) = land(key, 1.);
        let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
        let cells: Vec<_> = (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b))).collect();
        let decks = cells.iter().flat_map(|cell| land.siding_bridges(*cell)).filter(|t| ((t.x + t.u) / 2. - x).hypot((t.z + t.v) / 2. - z) < 45.).count();
        assert!(decks > 1, "{name}: 다리의 칸 {decks}");
        let mut ties = vec![];
        for cell in cells {
            let b = Batch::new(&c, &kit, "");
            land.sidetracks(&b, cell);
            ties.extend(placed(&b.finish(), Mat::SLEEPER).into_iter().filter(|m| (m[3][0] - x).hypot(m[3][2] - z) < 45. && long(m[0]) > 2.));
        }
        println!("{name}: 다리의 칸 {decks}, 침목 {}개", ties.len());
        assert!(ties.len() > 60, "{name}: {}", ties.len());
        for (n, p) in ties.iter().enumerate() {
            let half = long(p[0]) / 2.;
            let across = p[0].map(|v| v / (2. * half));
            for q in &ties[n + 1..] {
                let off: [f64; 3] = std::array::from_fn(|k| q[3][k] - p[3][k]);
                let same = (across[0] * q[0][0] + across[2] * q[0][2]).abs() > 0.94 * long(q[0]);
                let side = (off[0] * across[0] + off[2] * across[2]).abs();
                let ahead = (off[0] * across[2] - off[2] * across[0]).abs();
                let over = half + long(q[0]) / 2. - side;
                if same && ahead < 0.2 && off[1].abs() < 0.1 && over > 0.1 {
                    bad.push(format!("{name} {:.0} {:.0}: {over:.2} m", p[3][0], p[3][2]));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}곳 {:#?}", bad.len(), &bad[..bad.len().min(20)]);
}

/// 가능의 승강장 옆에는 교외선의 두 선로가 따로 된 고가로 본선과 같은 높이에 나란하다(사진 26459). 승강장에도 정면에도 닿지 않는다.
#[test]
fn the_gyooe_line_runs_level_beside_ganeung() {
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (c, land) = land("K1", dir);
        let st = c.stations.iter().find(|s| &*s.stop.name == "가능").unwrap().d;
        for d in (-5..=5).map(|k| st + f64::from(k) * 20.) {
            let p = c.frame(d);
            let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
            let decks = (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b))).flat_map(|cell| land.siding_bridges(cell));
            // 이 자리를 지나는 토막마다: 가운데 선로에서의 거리와 레일의 높이 차.
            let mut found: Vec<[f64; 2]> = decks
                .filter_map(|t| {
                    let (dx, dz) = (t.u - t.x, t.v - t.z);
                    let long = dx.hypot(dz);
                    let k = ((p.x - t.x) * dx + (p.z - t.z) * dz) / (long * long);
                    let off = ((p.x - t.x) * dz - (p.z - t.z) * dx).abs() / long;
                    ((0. ..1.).contains(&k) && off < 30.).then_some([off, t.y + (t.h - t.y) * k + 0.593 - p.y])
                })
                .collect();
            found.sort_by(|a, b| a[0].total_cmp(&b[0]));
            println!("{dir:+} {:+.0} m: {found:.2?}", d - st);
            if found.len() != 2 || found[1][0] - found[0][0] < 3.3 || found.iter().any(|q| q[1].abs() > 0.25) {
                failed.push(format!("{dir:+} {:+.0} m: {found:.2?}", d - st));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 가능의 서쪽 벽과 정면은 교외선 고가와 지도의 길 사이에 선다. 바깥 고가의 상판과 레일의 자리, 고가의 기둥, 나란한 길에 역의
/// 어느 것도 들지 않는다. 가로지르는 가능로는 정차점에서 160 m 남쪽이라 역에 닿지 않는다.
#[test]
fn the_front_of_ganeung_stands_between_the_viaduct_and_the_street() {
    use seoul_port::scene::station::Station;
    let kit: Arc<Surfaces> = Surfaces::open();
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (c, land) = land("K1", dir);
        let st = c.stations.iter().find(|s| &*s.stop.name == "가능").unwrap();
        let built = super::Built::new(&Station::new(&c, &kit, st, &super::FILES.net).model);
        let p = c.frame(st.d);
        let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
        let cells: Vec<_> = (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b))).collect();
        let decks: Vec<SideTrack> = cells.iter().flat_map(|cell| land.siding_bridges(*cell)).collect();
        let b = Batch::new(&c, &kit, "");
        cells.iter().for_each(|cell| land.sidetracks(&b, *cell));
        let piers: Vec<[f64; 2]> = placed(&b.finish(), Mat::SEOUL_PIER).iter().map(|m| [m[3][0], m[3][2]]).collect();
        // 선로와 나란한 길.
        let along = |r: [f64; 4]| {
            let (dx, dz) = (r[2] - r[0], r[3] - r[1]);
            (dx * p.dx + dz * p.dz).abs() > 0.9 * dx.hypot(dz)
        };
        let streets: Vec<([f64; 4], f64)> =
            cells.iter().flat_map(|cell| land.roads.corrected(*cell)).map(|id| &land.roads[id]).map(|r| ([r.x, r.z, r.u, r.v], r.width / 2.)).filter(|r| along(r.0)).collect();
        // 선로를 따라 잰 거리, 두 본선의 가운데에서 `side` 쪽으로 잰 거리.
        let (mut seen, mut near_street, mut near_pier, mut face) = (0, 0, 0, 0);
        for d in (-202..=200).map(|k| st.d + dir * f64::from(k) * 0.5) {
            let (p, sign, middle) = (c.frame(d), c.layout_sign(d), gap_at(&c, d) / 2.);
            let across = |[x, z]: [f64; 2]| [(x - p.x) * p.dx + (z - p.z) * p.dz, ((z - p.z) * p.dx - (x - p.x) * p.dz) * sign - middle];
            let outer = decks
                .iter()
                .filter_map(|t| {
                    let ([a, u], [b, v]) = (across([t.x, t.z]), across([t.u, t.v]));
                    let k = a / (a - b);
                    (a * b <= 0. && a != b && (u + (v - u) * k).abs() < 30.).then_some(u + (v - u) * k)
                })
                .max_by(|a, b| a.abs().total_cmp(&b.abs()));
            let Some(outer) = outer else { continue };
            seen += 1;
            let side = outer.signum();
            let posts: Vec<f64> = piers.iter().map(|q| across(*q)).filter(|q| q[0].abs() <= 0.25 && q[1] * side > 7. && q[1].abs() < 25.).map(|q| q[1] * side).collect();
            near_pier += posts.len();
            let deck = outer.abs();
            for [l, r] in built.at(&c, d) {
                let [mut u, mut v] = [l, r].map(|q| (q[0] - middle) * side);
                if u > v {
                    std::mem::swap(&mut u, &mut v);
                }
                let (low, high) = (l[1].min(r[1]), l[1].max(r[1]));
                let at = || format!("{dir:+} {:+.1} m: 옆 {u:.2}~{v:.2}, 높이 {low:.2}~{high:.2}", (d - st.d) * dir);
                if v < deck - 2.45 {
                    continue;
                }
                face += usize::from(u > deck + 2.45 && high > 2.9);
                // 상판은 반너비가 2.45 m이고 레일 밑 1.49 m까지다. 기둥의 머리까지 비운다.
                if u < deck + 2.45 && high > -2.11 && low < 4.5 {
                    failed.push(format!("{} 상판 {deck:.2}", at()));
                }
                if posts.iter().any(|q| u < q + 0.75 && v > q - 0.75 && high > -4.5 && low < -2.75) {
                    failed.push(format!("{} 고가의 기둥", at()));
                }
                for (r, half) in &streets {
                    let ([a, x], [b, z]) = (across([r[0], r[1]]), across([r[2], r[3]]));
                    if a * b > 0. || a == b {
                        continue;
                    }
                    let q = (x + (z - x) * a / (a - b)) * side;
                    if q < deck {
                        continue;
                    }
                    near_street += 1;
                    if u < q + half && v > q - half {
                        failed.push(format!("{} 길 {q:.2}", at()));
                    }
                }
            }
        }
        println!("{dir:+}: 본 자리 {seen}, 길 {near_street}, 고가의 기둥 {near_pier}, 높은 벽 {face}, 걸린 곳 {}", failed.len());
        assert!(seen > 380 && near_street > 0 && near_pier > 8 && face > 280, "{dir:+}: {seen} {near_street} {near_pier} {face}");
    }
    assert!(failed.is_empty(), "{}곳 {:#?}", failed.len(), &failed[..failed.len().min(20)]);
}

#[test]
fn side_tracks_lie_on_the_ground_and_join() {
    let kit: Arc<Surfaces> = Surfaces::open();
    let (mut failed, mut looked) = (vec![], [0_usize; 2]);
    for key in lines(&["K1", "Kc", "Kf"]) {
        for dir in [1., -1.] {
            let (c, land) = land(&key, dir);
            let (mut seen, mut cells) = (HashSet::new(), HashSet::new());
            for d in (0..).map(|i| f64::from(i) * 4.).take_while(|d| *d < c.length + 4.) {
                if c.tunnel(d) && c.tunnel(d + 335.) && c.tunnel(d - 335.) {
                    continue;
                }
                let p = c.frame(d);
                let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
                if seen.insert((i, j)) {
                    cells.extend((i - 2..=i + 2).flat_map(|a| (j - 2..=j + 2).map(move |b| (a, b))));
                }
            }
            let (mut beds, mut spans, mut floating, mut joined, mut widest) = (0, 0, vec![], 0, (0f64, [0; 2]));
            // The level of the rails at each end of a track, by its place.
            let mut ends: HashMap<[i64; 2], Vec<f64>> = HashMap::new();
            for cell in cells {
                let over = land.over_roads(cell);
                // 짧은 다리는 바닥판과 보로 받치고 땅에 닿지 않는다.
                let decks = land.siding_bridges(cell);
                let b = Batch::new(&c, &kit, "");
                land.sidetracks(&b, cell);
                let model = b.finish();
                let walls: HashMap<_, _> = [Mat::SEOUL_PIER, mat("yard-slope")].into_iter().flat_map(|m| placed(&model, m)).map(|m| (middle(&m), m)).collect();
                // 자갈은 땅까지 내려가는 상자와 그 위의 겉으로 놓인다. 겉은 너비를 늘이지 않은 모형이라 너비로 가린다. 땅에
                // 닿는 것은 상자다.
                for bed in placed(&model, mat("yard-ballast")).into_iter().filter(|m| (long(m[0]) - 1.).abs() > 1e-3) {
                    beds += 1;
                    let deck = |t: &SideTrack| ((t.x + t.u) / 2. - bed[3][0]).hypot((t.z + t.v) / 2. - bed[3][2]) < 0.05;
                    if decks.iter().any(deck) {
                        spans += 1;
                        continue;
                    }
                    let foot = walls.get(&middle(&bed)).unwrap_or(&bed);
                    let [across, up, along, at] = *foot;
                    let roof = (c.track.han.is_some() && at[1] > 24.).then(|| underpass_roof(at[0], at[2])).flatten();
                    // 다른 선로의 위를 건너는 토막은 그 선로의 지붕까지만 내려간다.
                    let bridge = over.iter().find(|([x, z, u, v], ..)| ((x + u) / 2. - at[0]).hypot((z + v) / 2. - at[2]) < 0.05);
                    let level = |x: f64, z: f64| bridge.map_or(land.ground(x, z), |(.., roof)| roof.max(land.ground(x, z)));
                    let count = long(along).ceil();
                    let mut low = f64::INFINITY;
                    for i in 0..=count as usize {
                        for side in [-0.5, 0., 0.5] {
                            let q: [f64; 3] = std::array::from_fn(|k| {
                                at[k] + side * across[k] - 0.5 * up[k] + (i as f64 / count - 0.5) * along[k]
                            });
                            low = low.min(q[1] - roof.unwrap_or_else(|| level(q[0], q[2])));
                        }
                    }
                    if low > 0.02 {
                        floating.push((at.map(f64::round), low));
                    }
                }
                // The bright heads of the rails, without the overlap at both ends. 레일은 길이만 늘인 모형이다.
                let rail = |m: &Columns| [m[0], m[1]].iter().all(|v| (long(*v) - 1.).abs() < 1e-4);
                for [_, _, along, at] in placed(&model, Mat::CHROME).into_iter().filter(rail) {
                    let share = 0.5 * (1. - 0.04 / long(along));
                    let normal = [along[2], -along[0]].map(|v| v / along[0].hypot(along[2]));
                    for sign in [-share, share] {
                        let q: [f64; 3] = std::array::from_fn(|k| at[k] + sign * along[k]);
                        // Both rails of a pair meet at the mapped node.
                        for side in [-0.751, 0.751] {
                            let node = [q[0] + normal[0] * side, q[2] + normal[1] * side].map(|v| (v * 50.).round() as i64);
                            ends.entry(node).or_default().push(q[1]);
                        }
                    }
                }
            }
            for (node, levels) in ends.iter().filter(|(_, l)| l.len() >= 4) {
                let (low, high) = levels.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), y| (a.min(*y), b.max(*y)));
                joined += 1;
                if high - low > widest.0 {
                    widest = (high - low, node.map(|v| v / 50));
                }
            }
            println!("{key} {dir}: 측선 {beds}칸(다리 {spans}), 뜬 칸 {}, 이음 {joined}곳, 높이 차 최대 {:.3} m {:?}", floating.len(), widest.0, widest.1);
            for (at, gap) in floating.iter().take(5) {
                println!("  {at:?} {gap:.2} m");
            }
            looked[0] += beds;
            looked[1] += joined;
            if !floating.is_empty() || widest.0 > 0.02 {
                failed.push(format!("{key} {dir}"));
            }
        }
    }
    assert!(looked.iter().all(|n| *n > 0), "본 측선 칸과 이음: {looked:?}");
    assert!(failed.is_empty(), "{failed:?}");
}

/// 배경 선로가 열차가 달리는 선로의 위를 건너는 모든 자리. 역에서 잰 거리와 높이 차를 적는다.
#[test]
#[ignore = "a table of the whole network"]
fn side_tracks_over_the_roads() {
    let all: Vec<&str> = super::FILES.net.iter().map(|l| &*l.code).collect();
    for key in lines(&all) {
        for dir in [1., -1.] {
            let (c, land) = land(&key, dir);
            // 칸마다 가장 가까운 선로의 자리. 배경 선로는 두 칸 밖까지 그린다.
            let mut cells: HashMap<(i32, i32), Vec<f64>> = HashMap::new();
            for d in (0..).map(|i| f64::from(i) * 4.).take_while(|d| *d < c.length + 4.) {
                let p = c.frame(d);
                let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
                for cell in (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b))) {
                    cells.entry(cell).or_default().push(d);
                }
            }
            let mut found = vec![];
            for (cell, near) in &cells {
                for ([x, z, u, v], rail, roof) in land.over_roads(*cell) {
                    let (mx, mz) = ((x + u) / 2., (z + v) / 2.);
                    let off = |d: &f64| (c.frame(*d).x - mx).hypot(c.frame(*d).z - mz);
                    let d = near.iter().copied().min_by(|a, b| off(a).total_cmp(&off(b))).unwrap();
                    found.push((d, off(&d), (u - x).hypot(v - z), rail - roof + 6.05, [mx, mz]));
                }
            }
            found.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut runs: Vec<Vec<(f64, f64, f64, f64, [f64; 2])>> = vec![];
            for at in found {
                match runs.last_mut().filter(|run| at.0 - run.last().unwrap().0 < 60.) {
                    Some(run) => run.push(at),
                    None => runs.push(vec![at]),
                }
            }
            for run in runs {
                let (from, to) = (run[0].0, run[run.len() - 1].0);
                let s = c.stations.iter().rfind(|s| s.d <= from).unwrap_or(&c.stations[0]);
                let low = run.iter().map(|r| r.3).fold(f64::INFINITY, f64::min);
                let off = run.iter().map(|r| r.1).fold(f64::INFINITY, f64::min);
                let long: f64 = run.iter().map(|r| r.2).sum();
                println!(
                    "OVER {key} {dir} {} {:+.0}~{:+.0} m, 토막 {}개 {long:.0} m, 레일 차 {low:.2} m, 옆 {off:.1} m, {:.0?}",
                    s.stop.name, from - s.d, to - s.d, run.len(), run[0].4
                );
            }
        }
    }
}

/// 남영 북쪽에서 줄기가 그리는 경부 본선이 끝나는 자리에 배경 선로가 틈과 턱 없이 이어진다.
#[test]
fn the_mains_run_on_into_the_mapped_tracks_north_of_namyeong() {
    use seoul_port::scene::land::Land;
    use seoul_port::seoul::map::l1::north_end;
    let mut failed = vec![];
    for key in ["K1", "K1S", "K1D"] {
        for dir in [1., -1.] {
            let (c, land) = land(key, dir);
            let Some(([x, z], [dx, dz], rail)) = north_end(&c.map()) else { continue };
            let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
            let rows: Vec<_> = (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b))).flat_map(|cell| land.background_tracks(cell)).collect();
            // 본선은 가운데에서 2 m 안팎의 양쪽에 있다.
            for side in [-1., 1.] {
                let near = rows.iter().flat_map(|s| [([s.x, s.z], s.y), ([s.u, s.v], s.h)]).filter_map(|([a, b], y)| {
                    let (t, q) = ((a - x) * dx + (b - z) * dz, (b - z) * dx - (a - x) * dz);
                    (t.abs() < 0.3 && (q * side - 2.).abs() < 0.4).then_some((y + 0.593 - rail).abs())
                });
                let step = near.fold(f64::INFINITY, f64::min);
                if step > 0.05 {
                    // 까닭을 알 수 있게 가까운 끝들을 끝에서 앞으로, 옆으로, 위로 잰 거리로 적는다.
                    let ends = rows.iter().flat_map(|s| [([s.x, s.z], s.y), ([s.u, s.v], s.h)]);
                    let mut ends: Vec<[f64; 3]> = ends.map(|([a, b], y)| [(a - x) * dx + (b - z) * dz, (b - z) * dx - (a - x) * dz, y + 0.593 - rail]).collect();
                    ends.sort_by(|p, q| p[0].hypot(p[1] - 2. * side).total_cmp(&q[0].hypot(q[1] - 2. * side)));
                    failed.push(format!("{key} {dir} {side} [{x:.1}, {z:.1}] 방향 [{dx:.3}, {dz:.3}]: 턱 {step:.2} m, 가까운 끝 {:.2?}", &ends[..ends.len().min(5)]));
                    // 그 둘레의 지도 조각과, 숨겼다면 그 까닭.
                    let away = |d: &f64| (c.frame(*d).x - x).hypot(c.frame(*d).z - z);
                    let near = (0..).map(|i| f64::from(i) * 10.).take_while(|d| *d < c.length).min_by(|p, q| away(p).total_cmp(&away(q))).unwrap();
                    let cells = (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b)));
                    for row in cells.filter_map(|cell| land.data.yards.get(&cell)).flatten() {
                        let at = |a: f64, b: f64| [(a - x) * dx + (b - z) * dz, (b - z) * dx - (a - x) * dz];
                        let [p, q] = [at(row[0], row[1]), at(row[2], row[3])];
                        let (low, high) = (p[0].min(q[0]), p[0].max(q[0]));
                        if low < 30. && high > -30. && p[1].abs().min(q[1].abs()) < 5. {
                            println!("{key} {dir} 조각 {p:.1?}~{q:.1?}: {:?} {:?}", land.why_cut(&c, row[0], row[1], near), land.why_cut(&c, row[2], row[3], near));
                        }
                    }
                }
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 남영 북쪽에서 완행 상행을 떠나는 측선(OSM 309151503)은 어느 장면에서나 마디마다 배경 선로 하나로 이어진다. 한 칸이라도
/// 숨으면 이음이 그 칸을 곧은 선로로 메우고, 줄기를 함께 쓰는 다음 장면에서 레일이 두 벌이 된다.
#[test]
fn the_siding_north_of_namyeong_is_drawn_once_in_every_scene() {
    const NODES: [[f64; 2]; 5] = [[-591.9, 1884.], [-592.9, 1867.9], [-593.9, 1854.6], [-594.9, 1841.3], [-595.2, 1831.9]];
    const CELL: (i32, i32) = (-3, 7);
    let mut scenes: Vec<(String, Arc<Course>, Arc<SeoulLand>)> = vec![];
    for key in ["K1", "K1S", "K1D"] {
        for dir in [1., -1.] {
            let (c, land) = land(key, dir);
            scenes.push((format!("{key} {dir:+}"), c, land));
        }
    }
    for c in super::clearance::seoul_expresses() {
        let land = super::land_of(&c);
        scenes.push((format!("서울 급행 {:+}", c.dir), c, land));
    }
    let mut failed = vec![];
    for (name, c, land) in &scenes {
        let tracks = land.background_tracks(CELL);
        let at = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]) < 0.05;
        for w in NODES.windows(2) {
            let same = |t: &&SideTrack| at([t.x, t.z], w[0]) && at([t.u, t.v], w[1]) || at([t.x, t.z], w[1]) && at([t.u, t.v], w[0]);
            let n = tracks.iter().filter(same).count();
            if n != 1 {
                let away = |d: &f64| (c.frame(*d).x - w[0][0]).hypot(c.frame(*d).z - w[0][1]);
                let near = (0..).map(|i| f64::from(i) * 10.).take_while(|d| *d < c.length).min_by(|p, q| away(p).total_cmp(&away(q))).unwrap();
                failed.push(format!("{name} {w:?}: {n}칸, {:?}", land.why_cut(c, w[0][0], w[0][1], near)));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 남영 철교에서 경부 본선 사이의 선로(OSM 380059556)는 어느 장면에서나 한 벌이다. 구내와 다리의 두 자료에 모두 있어, 본선을
/// 그리지 않는 4호선의 장면에서 0.04 m 어긋난 두 벌이 놓였다. 1호선의 장면에서는 다리 위에서 끊긴 적이 있다.
#[test]
fn the_bridge_at_namyeong_carries_that_track_once() {
    const CELL: (i32, i32) = (-3, 10);
    let mut failed = vec![];
    for key in ["K1", "K1S", "K1D", "K4"] {
        for dir in [1., -1.] {
            let (_, land) = land(key, dir);
            let tracks: Vec<SideTrack> = land.background_tracks(CELL).into_iter().chain(land.siding_bridges(CELL)).collect();
            for [x, z] in [[-604.65, 2682.6], [-604.5, 2698.5]] {
                let on = |t: &&SideTrack| ((t.x + t.u) / 2. - x).hypot((t.z + t.v) / 2. - z) < 0.3;
                let n = tracks.iter().filter(on).count();
                if n != 1 {
                    failed.push(format!("{key} {dir:+} [{x}, {z}]: {n}벌"));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 두정에서 줄기가 그리지 않는 선로를 배경 선로가 틈 없이 그린다. 남쪽에서 이어받는 경부1선의 상행과 상행 쪽 대피선, 하행 쪽
/// 대피선에서 갈라지는 두 측선이다. 지도의 마디를 따라 1 m마다 그려진 조각을 찾고, 1 m 넘게 비면 그 자리의 조각을 숨긴 까닭을
/// 적는다.
#[test]
fn the_tracks_run_on_without_a_gap_at_dujeong() {
    // OSM 624334357과 1205424184, 571156272, 624334366, 770547913의 마디다. 앞의 둘은 줄기가 끝나고 10 m쯤 뒤부터, 뒤의 둘은
    // 대피선에서 갈라지는 첫 칸의 끝부터다.
    const ROADS: [(&str, &[[f64; 2]]); 4] = [
        ("경부1선 상행", &[[15126.13, 81541.3], [15136.78, 81690.7], [15142.28, 81769.33], [15157.82, 81999.48], [15165.63, 82140.44]]),
        ("상행 쪽 대피선", &[[15121.72, 81541.3], [15132.75, 81691.18], [15135.05, 81716.32], [15142.28, 81769.33]]),
        ("가운데 측선", &[[15071.4, 80728.1], [15075.4, 80773.1], [15086.5, 80872.], [15097.9, 81004.]]),
        ("곧게 가는 측선", &[[15130.9, 81419.7], [15135.5, 81482.9], [15142., 81566.8], [15140.1, 81625.6], [15143.4, 81654.4]]),
    ];
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (c, land) = land("K1S", dir);
        let mut rows = vec![];
        for cell in (58..=62).flat_map(|i| (322..=331).map(move |j| (i, j))) {
            rows.extend(land.background_tracks(cell).into_iter().map(|t| [t.x, t.z, t.u, t.v]));
        }
        let away = |x: f64, z: f64| {
            let off = |[a, b, u, v]: &[f64; 4]| {
                let (dx, dz) = (u - a, v - b);
                let t = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
                (a + t * dx - x).hypot(b + t * dz - z)
            };
            rows.iter().map(off).fold(f64::INFINITY, f64::min)
        };
        for (name, road) in ROADS {
            let (mut looked, mut bare) = (0, vec![]);
            for w in road.windows(2) {
                let ([a, b], [u, v]) = (w[0], w[1]);
                let steps = (u - a).hypot(v - b).ceil();
                for k in (0..).map(f64::from).take_while(|k| *k < steps) {
                    let (x, z) = (a + (u - a) * k / steps, b + (v - b) * k / steps);
                    looked += 1;
                    if away(x, z) > 0.5 {
                        bare.push([x, z]);
                    }
                }
            }
            println!("{dir:+} {name}: {looked}곳 가운데 빈 곳 {}", bare.len());
            assert!(looked > 150, "{name}: 본 곳이 {looked}뿐이다");
            if bare.len() > 1 {
                let near = (0..).map(|i| f64::from(i) * 10.).take_while(|d| *d < c.length);
                let near = near.min_by(|p, q| (c.frame(*p).z - bare[0][1]).abs().total_cmp(&(c.frame(*q).z - bare[0][1]).abs())).unwrap();
                // 빈 곳에 놓였어야 할 지도 조각과 숨긴 까닭.
                let all = (58..=62).flat_map(|i| (322..=331).map(move |j| (i, j))).filter_map(|cell| land.data.yards.get(&cell)).flatten();
                for r in all.filter(|r| bare.iter().any(|[x, z]| ((r[0] + r[2]) / 2. - x).hypot((r[1] + r[3]) / 2. - z) < 0.8)) {
                    println!("  조각 {r:.1?}: {:?}", land.why_cut(&c, r[0], r[1], near));
                }
                failed.push(format!("{dir:+} {name}: 빈 곳 {}, {:.0?}~{:.0?}", bare.len(), bare[0], bare[bare.len() - 1]));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 두정에서 천안까지, 지도의 측선은 다른 선로와 겹쳐 그려지지 않고, 지도에서 이어지는 끝은 그려진 선로에 닿는다. 두정의 대피선에서
/// 갈라지는 두 측선(OSM 624334366, 770547913)은 대피선의 1.0 m와 1.7 m 옆에서 시작했다.
#[test]
fn every_rail_between_dujeong_and_cheonan_leads_somewhere() {
    // 두정 북쪽의 건넘선 앞부터 천안 남쪽의 시저스 뒤까지.
    const REACH: [f64; 2] = [80150., 84330.];
    // 레일의 머리가 0.07 m다. 두 배보다 벌어지면 이어진 것으로 보이지 않는다.
    const MEETS: f64 = 0.15;
    // 궤간보다 가까운 채로 한 칸을 함께 가면 두 벌이다. 갈라지는 분기기의 첫 칸은 마디 하나를 나눈다.
    const DOUBLE: f64 = 1.;
    type Row = [f64; 4];
    let ends = |[x, z, u, v]: Row| [[x, z], [u, v]];
    let same = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]) < 0.1;
    let away = |[x, z]: [f64; 2], [a, b, u, v]: Row| {
        let (dx, dz) = (u - a, v - b);
        let t = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
        (a + t * dx - x).hypot(b + t * dz - z)
    };
    // `row`의 `end` 쪽으로 가장 곧게 이어지는 점들과 거기까지의 길이. 첫 점은 반대쪽 끝이다.
    let lane = |map: &[Row], row: Row, end: usize, most: f64| {
        let mut points = vec![(ends(row)[1 - end], 0.), (ends(row)[end], (row[2] - row[0]).hypot(row[3] - row[1]))];
        let mut last = row;
        while points[points.len() - 1].1 < most {
            let ((p, _), (q, run)) = (points[points.len() - 2], points[points.len() - 1]);
            let turn = |to: [f64; 2]| {
                let ([a, b], [u, v]) = ([q[0] - p[0], q[1] - p[1]], [to[0] - q[0], to[1] - q[1]]);
                (a * v - b * u).atan2(a * u + b * v).abs()
            };
            let next = map.iter().filter(|r| **r != last).flat_map(|r| [(*r, 0), (*r, 1)]);
            let next = next.filter(|(r, k)| (ends(*r)[*k][0] - q[0]).hypot(ends(*r)[*k][1] - q[1]) < 0.02).map(|(r, k)| (r, ends(r)[1 - k]));
            let Some((r, to)) = next.filter(|(_, to)| turn(*to) < 0.4).min_by(|a, b| turn(a.1).total_cmp(&turn(b.1))) else { break };
            points.push((to, run + (to[0] - q[0]).hypot(to[1] - q[1])));
            last = r;
        }
        points
    };
    // 분기기의 두 갈래인가. 천안 구내의 갈래는 곡선으로 둥글려(yard_curves.rs) 1~2 m 칸으로 놓이므로, 마디를 나누는 첫 칸 뒤의
    // 칸들도 아직 1 m 안에 있다. 한쪽으로는 30 m 안에서 한 마디에 모이고 다른 쪽으로는 40 m 안에서 1 m 넘게 벌어져야 한다. 나란히
    // 두 벌로 놓인 선로는 모이지도 벌어지지도 않는다.
    let parts = |map: &[Row], r: Row, q: Row| {
        let along = (r[2] - r[0]) * (q[2] - q[0]) + (r[3] - r[1]) * (q[3] - q[1]) > 0.;
        [0, 1].into_iter().any(|end| {
            let other = if along { end } else { 1 - end };
            let (a, b) = (lane(map, r, end, 30.), lane(map, q, other, 30.));
            let joined = a.iter().any(|(p, _)| b.iter().any(|(s, _)| (p[0] - s[0]).hypot(p[1] - s[1]) < 0.02));
            let (a, b) = (lane(map, r, 1 - end, 40.), lane(map, q, 1 - other, 40.));
            let clear = |p: [f64; 2]| b.windows(2).all(|w| away(p, [w[0].0[0], w[0].0[1], w[1].0[0], w[1].0[1]]) >= DOUBLE);
            joined && a.iter().any(|(p, _)| clear(*p))
        })
    };
    let mut failed = vec![];
    // 서울 급행의 기준 선형은 완행의 것보다 15.9 m 길다. 배경 칸을 숨기는 표본의 자리도 달라, 갈래 바로 뒤의 칸이 거기서만 빠질
    // 수 있다. 땅은 마지막에 지은 것만 남으므로 하나씩 짓는다.
    let locals = [1., -1.].into_iter().map(|dir| (format!("K1S {dir:+}"), land("K1S", dir)));
    let expresses = super::clearance::seoul_expresses().into_iter().map(|c| {
        let land = super::land_of(&c);
        (format!("서울 급행 {:+}", c.dir), (c, land))
    });
    for (dir, (c, land)) in locals.chain(expresses) {
        // 땅은 두 방향 모두 기준 선형으로 짓는다.
        let map = c.map();
        let cells = || (58..=62).flat_map(|i| (320..=338).map(move |j| (i, j)));
        let (mut drawn, mut mapped): (Vec<Row>, Vec<Row>) = (vec![], vec![]);
        for cell in cells() {
            let tracks = land.background_tracks(cell).into_iter().chain(land.siding_bridges(cell));
            drawn.extend(tracks.map(|t| [t.x, t.z, t.u, t.v]));
            mapped.extend(land.data.yards.get(&cell).into_iter().flatten().copied());
            mapped.extend(spans(cell).iter().map(|s| s.row));
        }
        // 한 조각이 지도에 두 번 있기도 하다.
        for list in [&mut drawn, &mut mapped] {
            list.sort_by(|p, q| p.partial_cmp(q).unwrap());
            list.dedup();
        }
        let [from, to] = ["P168", "P169"].map(|code| map.stations.iter().find(|s| s.stop.code == code).unwrap().d);
        let marks = (0..).map(|i| from - 1300. + f64::from(i) * 20.).take_while(|d| *d < to + 700.);
        let marks: Vec<[f64; 3]> = marks.map(|d| (d, map.frame(d))).map(|(d, p)| [d, p.x, p.z]).collect();
        let place = |[x, z]: [f64; 2]| {
            let far = |m: &[f64; 3]| (m[1] - x).hypot(m[2] - z);
            cross_section(&map, x, z, marks.iter().min_by(|p, q| far(p).total_cmp(&far(q))).unwrap()[0])
        };
        // 장면이 그리는 가장 가까운 선로까지. 선로의 끝에서 묻기도 하므로 앞뒤 1 m도 본다.
        let trunk = |p: [f64; 2], reach: &[f64]| {
            let (d, x) = place(p);
            let near = reach.iter().flat_map(|u| road_axes(&map, d + u, true)).map(|q| (q - x).abs());
            near.fold(f64::INFINITY, f64::min)
        };
        let inside = |p: [f64; 2]| (REACH[0]..REACH[1]).contains(&p[1]);
        let (mut looked, mut dead) = (0, 0);
        for &row in drawn.iter().filter(|r| ends(**r).into_iter().all(inside)) {
            let [from, to] = ends(row);
            let middle = [(from[0] + to[0]) / 2., (from[1] + to[1]) / 2.];
            let beside = |r: &Row| *r != row && (r[1] - row[1]).abs() < 40.;
            let others: Vec<Row> = drawn.iter().copied().filter(beside).collect();
            let shared = |r: Row| [from, to].into_iter().filter(|p| ends(r).into_iter().any(|q| same(*p, q))).count();
            let along = |r: Row| [from, middle, to].into_iter().all(|p| away(p, r) < DOUBLE);
            if let Some(twin) = others.iter().find(|r| shared(**r) != 1 && along(**r) && !parts(&mapped[..], row, **r)) {
                failed.push(format!("{dir} {row:.1?}: {twin:.1?}와 겹침"));
            }
            if [from, middle, to].into_iter().all(|p| trunk(p, &[0.]) < DOUBLE) {
                failed.push(format!("{dir} {row:.1?}: 장면의 선로와 겹침"));
            }
            for end in [from, to] {
                looked += 1;
                if others.iter().any(|r| away(end, *r) < 0.3) {
                    continue;
                }
                // 지도에서도 그 조각뿐이면 막힌 끝이다. 차막이는 siding_ends.rs가 놓는다.
                if mapped.iter().filter(|r| ends(**r).into_iter().any(|q| same(end, q))).count() == 1 {
                    dead += 1;
                    continue;
                }
                let gap = trunk(end, &[-1., 0., 1.]);
                if gap > MEETS {
                    let (d, _) = place(end);
                    // 거기서 시작하는 이음의 레일이 있으면 끊긴 것이 아니다. 이음의 다른 끝은 아래의 시험이 본다.
                    let (i, j) = ((end[0] / 250.).floor() as i32, (end[1] / 250.).floor() as i32);
                    let near = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j)));
                    let starts = |[d, q]: [f64; 2]| {
                        let p = map.place(d, q * map.layout_sign(d), 0.);
                        (p.x - end[0]).hypot(p.z - end[1]) < MEETS
                    };
                    if near.flat_map(|cell| land.joins(&map, cell, d)).any(|join| starts(join.points[0]) || starts(join.points[join.points.len() - 1])) {
                        continue;
                    }
                    let st = map.nearest(d);
                    failed.push(format!("{dir} {} {:+.0} m {end:.1?}: 선로에서 {gap:.2} m 떨어져 끝남 {:?}", st.stop.name, d - st.d, land.why_cut(&map, end[0], end[1], d)));
                }
            }
        }
        println!("{dir}: 칸의 끝 {looked}곳, 지도에서도 막힌 끝 {dead}곳");
        assert!(looked > 500 && dead > 5, "{dir}: 견줄 칸이 없다({looked}, {dead})");
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 천안 북쪽에서 완행보다 조금 낮은 측선도 이음으로 이어진다. 서쪽 둘은 상행에, 동쪽 하나는 하행에 붙고, 다른 하나는 하행 옆의 두 칸을
/// 제 높이로 지나 다시 측선이 된다. 레일은 두 끝에서 측선의 높이에 맞는다. 완행이 거기까지 다 내려와 있으므로 높이 차는 0.7 m,
/// 비탈은 30‰ 안이다.
#[test]
fn the_low_sidings_north_of_cheonan_run_on() {
    use seoul_port::scene::yard_joins::{join_offset, rise_at};
    /// 측선이 멈추는 마디와, 이음이 다시 닿는 측선의 마디(없으면 본선에 붙는다).
    const ENDS: [([f64; 2], Option<[f64; 2]>); 4] = [
        ([15011.8, 83230.7], None),
        ([15005.3, 83249.1], None),
        ([15021.9, 83262.8], None),
        ([15051.2, 83127.3], Some([15045.9, 83154.5])),
    ];
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (c, land) = land("K1S", dir);
        for (from, to) in ENDS {
            let [x, z] = from;
            let away = |d: &f64| (c.frame(*d).x - x).hypot(c.frame(*d).z - z);
            let near = (0..).map(|i| f64::from(i) * 10.).take_while(|d| *d < c.length).min_by(|p, q| away(p).total_cmp(&away(q))).unwrap();
            let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
            let cells = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j)));
            let joins: Vec<_> = cells.flat_map(|cell| land.joins(&c, cell, near)).collect();
            let at = |[d, q]: [f64; 2], [x, z]: [f64; 2]| {
                let p = c.place(d, q * c.layout_sign(d), 0.);
                (p.x - x).hypot(p.z - z) < 0.3
            };
            // 진행 방향에 따라 이음의 처음이나 마지막 점이 측선의 끝이다.
            let Some((join, start, end)) = joins.iter().find_map(|join| {
                let (p, q) = (join.points[0], join.points[join.points.len() - 1]);
                let ends = [(p, q), (q, p)].into_iter().find(|(start, _)| at(*start, from));
                ends.map(|(start, end)| (join, start[0], end))
            }) else {
                failed.push(format!("{dir:+} {from:?}: 이음이 없다 {:?}", land.why_cut(&c, x, z, near)));
                continue;
            };
            let rail = |d: f64| c.frame(d).y + rise_at(&c, join, d);
            let mut step = (land.siding_level(x, z).expect("측선의 끝") - rail(start)).abs();
            let gap = match to {
                Some([u, v]) => {
                    step = step.max((land.siding_level(u, v).expect("측선의 다른 끝") - rail(end[0])).abs());
                    if at(end, [u, v]) && !join.merges { 0. } else { f64::INFINITY }
                }
                None => road_axes(&c, end[0], false).into_iter().map(|q| (q - join_offset(join, end[0])).abs()).fold(f64::INFINITY, f64::min),
            };
            let (first, long) = (start.min(end[0]), (end[0] - start).abs());
            let steps = (long / 2.).ceil();
            let y: Vec<f64> = (0..=steps as i32).map(|i| rail(first + long * f64::from(i) / steps)).collect();
            let slope = y.windows(2).map(|w| (w[1] - w[0]).abs() * steps / long).fold(0., f64::max);
            let low = rise_at(&c, join, start);
            println!("{dir:+} {from:?}: {long:.0} m, 완행보다 {low:.2} m, 비탈 {:.0}‰, 턱 {step:.3} m", slope * 1000.);
            if gap > 0.05 || step > 0.05 || low.abs() > 0.7 || slope > 0.03 {
                failed.push(format!("{dir:+} {from:?}: 끝에서 {gap:.2} m, 턱 {step:.2} m, 완행보다 {low:.2} m, 비탈 {slope:.3}"));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 인천에 드는 목에서는 유치선과 3번 선로 사이의 두 건넘선이 X자로 엇갈린다. 둘 다 그려지고, 저마다 3번 선로의 가운데에 붙는다.
#[test]
fn both_crossovers_before_incheon_are_drawn() {
    use seoul_port::scene::incheon_terminal::incheon_spur;
    use seoul_port::scene::yard_joins::join_offset;
    /// 건넘선이 유치선에서 시작하는 마디와 둘이 엇갈리는 마디.
    const STARTS: [[f64; 2]; 2] = [[-31901.0, 9744.7], [-31906.9, 9769.5]];
    const CROSSING: [f64; 2] = [-31903.1, 9759.9];
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (c, land) = land("K1", dir);
        let st = c.stations.iter().find(|s| &*s.stop.name == "인천").unwrap().d;
        let (i, j) = ((CROSSING[0] / 250.).floor() as i32, (CROSSING[1] / 250.).floor() as i32);
        let cells = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j)));
        let joins: Vec<_> = cells.flat_map(|cell| land.joins(&c, cell, st)).collect();
        let (middle, across) = cross_section(&c, CROSSING[0], CROSSING[1], st);
        for [x, z] in STARTS {
            let at = |[d, q]: [f64; 2]| {
                let p = c.place(d, q * c.layout_sign(d), 0.);
                (p.x - x).hypot(p.z - z) < 0.3
            };
            let ends = joins.iter().filter(|join| join.merges).filter_map(|join| {
                let (p, q) = (join.points[0], join.points[join.points.len() - 1]);
                [(p, q), (q, p)].into_iter().find(|(start, _)| at(*start)).map(|(_, end)| (join, end))
            });
            let found: Vec<_> = ends.collect();
            let [(join, end)] = found[..] else {
                failed.push(format!("{dir:+} {x} {z}: 이음 {}개 {:?}", found.len(), land.why_cut(&c, x, z, st)));
                continue;
            };
            let off = (incheon_spur(&c, end[0]).expect("3번 선로") - end[1]).abs();
            let beside = (join_offset(join, middle) - across).abs();
            println!("{dir:+} {x} {z}: 끝에서 {off:.3} m, 엇갈리는 자리에서 {beside:.3} m");
            if off > 0.05 || beside > 0.5 {
                failed.push(format!("{dir:+} {x} {z}: 끝에서 {off:.2} m, 엇갈리는 자리에서 {beside:.2} m"));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 두정 남쪽에서 천안을 지날 때까지 경부선의 열차 밑에는 그려진 배경 선로나 다리가 있고, 열차는 그 레일의 높이에 있다.
#[test]
fn the_mainline_trains_keep_to_the_rails_drawn_through_cheonan() {
    use seoul_port::scene::intercity::{ROWS, Roads, intercity_paths, to_janghang};
    /// 레일에서 벗어나도 되는 옆 거리와 높이.
    const OFF: [f64; 2] = [0.3, 0.3];
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (c, land) = land("K1S", dir);
        let mut rows = vec![];
        for cell in (58..=61).flat_map(|i| (325..=339).map(move |j| (i, j))) {
            rows.extend(land.background_tracks(cell));
            rows.extend(land.siding_bridges(cell));
        }
        let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
        let (dujeong, cheonan) = (at("P168"), at("P169"));
        let (roads, paths) = (Roads::new(&c), intercity_paths(&c, &ROWS, None));
        for way in [1., -1.] {
            let path = paths.iter().find(|p| p.forward == way && !p.via_gm && !to_janghang(&c, p)).unwrap();
            let (mut looked, mut worst, mut bare) = (0, [0f64; 2], vec![]);
            // 줄기의 본선은 두정에서 300 m에 끝난다.
            for t in (0..).map(|i| 302. + f64::from(i) * 2.).take_while(|t| *t < (cheonan - dujeong).abs() + 498.) {
                let d = dujeong + t * dir;
                let Some(x) = roads.axis(&c, path, d) else {
                    bare.push(format!("{t:.0} m: 열차 없음"));
                    continue;
                };
                let p = c.place(d, x * c.layout_sign(d), roads.level(&c, path, d));
                let near = rows.iter().map(|r| {
                    let (dx, dz) = (r.u - r.x, r.v - r.z);
                    let k = (((p.x - r.x) * dx + (p.z - r.z) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
                    [(r.x + k * dx - p.x).hypot(r.z + k * dz - p.z), (r.y + (r.h - r.y) * k + 0.593 - p.y).abs()]
                });
                let [off, up] = near.min_by(|a, b| a[0].total_cmp(&b[0])).unwrap();
                looked += 1;
                if off > OFF[0] || up > OFF[1] {
                    bare.push(format!("{t:.0} m: 옆으로 {off:.2}, 높이 {up:.2}"));
                } else {
                    worst = [worst[0].max(off), worst[1].max(up)];
                }
            }
            println!("{dir:+} {way:+} 경부 본선: {looked}곳, 가장 먼 곳 옆 {:.2} m, 높이 {:.2} m, 틀린 곳 {}", worst[0], worst[1], bare.len());
            assert!(looked > 1000, "본 곳이 {looked}뿐이다");
            if !bare.is_empty() {
                failed.push(format!("{dir:+} {way:+} {}곳: {:?}", bare.len(), &bare[..bare.len().min(8)]));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 지도의 조각이 장면이 그리는 대피선이나 바깥 본선 위에 한 번 더 놓이지 않는다. 두 선형은 1 m쯤
/// 어긋나므로 겹치면 레일이 두 벌로 보인다.
#[test]
fn no_side_track_doubles_a_loop() {
    let mut failed = vec![];
    for key in lines(&["K1S", "K4", "Kh", "Ki"]) {
        let (c, land) = land(&key, 1.);
        let mut cells: HashMap<(i32, i32), f64> = HashMap::new();
        for d in (0..).map(|i| f64::from(i) * 20.).take_while(|d| *d < c.length) {
            if !c.tunnel(d) {
                let p = c.frame(d);
                cells.entry(((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32)).or_insert(d);
            }
        }
        // 조각의 처음, 가운데, 끝이 대피선에서 벗어난 거리.
        let off = |[x, z, u, v]: [f64; 4], near: f64| {
            let at = [0., 0.5, 1.].map(|t| {
                let (d, q) = cross_section(&c, x + (u - x) * t, z + (v - z) * t, near);
                let loops = side_roads(&c, d).filter(|x| x.abs() > 0.1);
                loops.map(|x| (x - q).abs()).fold(f64::INFINITY, f64::min)
            });
            at.into_iter().fold(0., f64::max)
        };
        // 옆 선로가 없는 곳의 `side_roads`는 달리는 상행 자체를 준다. 상행의 축에서 시작해 벌어지며 떠나는 칸은 그 위에 한 번
        // 더 놓인 것이 아니라 분기의 첫 칸이다(남영 북쪽의 OSM 309151503, 496108972). 한 칸의 길이는 지도의 마디에 달렸으므로
        // 이어지는 칸까지 따라가, 그려진 선로가 끊기거나 도로 다가오지 않고 60 m 안에서 상행을 3 m 벗어나는지 본다.
        // 양 끝에서 옆 선로까지와 상행까지의 거리.
        let ends = |[x, z, u, v]: [f64; 4], near: f64| {
            [[x, z], [u, v]].map(|[x, z]| {
                let (d, q) = cross_section(&c, x, z, near);
                let others = side_roads(&c, d).filter(|x| x.abs() > 0.1 && (x - gap_at(&c, d)).abs() > 0.1);
                (others.map(|x| (x - q).abs()).fold(f64::INFINITY, f64::min), (gap_at(&c, d) - q).abs())
            })
        };
        let leaves = |row: [f64; 4], near: f64| {
            const OUT: f64 = 3.;
            const WITHIN: f64 = 60.;
            let [a, b] = ends(row, near);
            if a.0 <= OUT || b.0 <= OUT || a.1.min(b.1) >= 0.3 {
                return false;
            }
            let (i, j) = ((row[0] / 250.).floor() as i32, (row[1] / 250.).floor() as i32);
            let cells = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j)));
            let tracks: Vec<[f64; 4]> = cells.flat_map(|cell| land.background_tracks(cell)).map(|t| [t.x, t.z, t.u, t.v]).collect();
            let same = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]) < 0.05;
            // 상행에서 먼 끝을 앞으로 둔다.
            let onward = |r: [f64; 4], ahead: bool| if ahead { [r[2], r[3]] } else { [r[0], r[1]] };
            let (mut from, mut at) = (row, onward(row, a.1 < b.1));
            let (mut last, mut out, mut run) = (a.1.min(b.1), a.1.max(b.1), 0.);
            loop {
                let long = (from[2] - from[0]).hypot(from[3] - from[1]);
                if out <= last {
                    return false;
                }
                // 3 m에 닿는 자리까지의 길이.
                if out > OUT {
                    return run + long * (OUT - last) / (out - last) <= WITHIN;
                }
                run += long;
                let next = tracks.iter().filter(|r| **r != from).find_map(|r| {
                    let ahead = same([r[0], r[1]], at);
                    (ahead || same([r[2], r[3]], at)).then_some((*r, ahead))
                });
                let Some((r, ahead)) = next.filter(|_| run < WITHIN) else { return false };
                (from, at, last, out) = (r, onward(r, ahead), out, ends(r, near)[usize::from(ahead)].1);
            }
        };
        let (mut left, mut twice, mut leads) = (0., vec![], vec![]);
        for (cell, near) in cells {
            for row in land.data.yards.get(&cell).into_iter().flatten() {
                left += if off(*row, near) < 1.5 { (row[2] - row[0]).hypot(row[3] - row[1]) } else { 0. };
            }
            for t in land.background_tracks(cell) {
                let level = c.frame(cross_section(&c, t.x, t.z, near).0).y;
                let row = [t.x, t.z, t.u, t.v];
                if (t.y + 0.593 - level).abs() < 1.5 && off(row, near) < 1.5 {
                    let list = if leaves(row, near) {
                        &mut leads
                    } else {
                        println!("  겹친 칸 {row:.2?}: 양 끝의 (옆 선로까지, 상행까지) {:.2?}", ends(row, near));
                        &mut twice
                    };
                    list.push([t.x, t.z, (t.u - t.x).hypot(t.v - t.z)].map(f64::round));
                }
            }
        }
        println!("{key}: 부본선 위의 지도 조각 {left:.0} m, 그 가운데 그려진 것 {}칸 {:?}, 상행에서 갈라지는 첫 칸 {leads:?}", twice.len(), &twice[..twice.len().min(12)]);
        assert!(left > 500., "{key}: 견줄 조각이 없다");
        if !twice.is_empty() {
            failed.push(format!("{key} {}", twice.len()));
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

// 문형의 수직 쇠막대 또는 기둥에서 내민 아랫관에 물린 활의 전차선 쪽 끝.
enum Grip {
    Hanger(Columns),
    Bow([f64; 3]),
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

impl Grip {
    fn holds(&self, wire: [f64; 3]) -> bool {
        match self {
            // 전선 단면은 44 mm 정사각형이고 조각 양끝으로 25 mm씩 더 나간다.
            Self::Bow(tip) => long(std::array::from_fn(|k| wire[k] - tip[k])) < 0.022,
            Self::Hanger(m) => {
                let offset = std::array::from_fn(|k| wire[k] - m[3][k]);
                m[..3].iter().all(|&v| dot(v, offset).abs() < 0.5 * dot(v, v))
            }
        }
    }
}

// 관의 길이축은 인스턴스의 두 번째 열이다. 활의 윗끝이 지름 36 mm
// 아랫관의 유효 길이 안이고 십각 단면의 내접원 안에 들어야 한다.
fn seated_bow(bow: Columns, bars: &[Columns]) -> Option<[f64; 3]> {
    let end = |s: f64| -> [f64; 3] { std::array::from_fn(|k| bow[3][k] + s * bow[1][k]) };
    let heel = end(-0.5);
    let seated = bars.iter().any(|m| {
        let offset = std::array::from_fn(|k| heel[k] - m[3][k]);
        let axis = m[1];
        let t = dot(offset, axis) / dot(axis, axis);
        t.abs() < 0.5 && long(std::array::from_fn(|k| offset[k] - t * axis[k])) < 0.017
    });
    seated.then(|| end(0.5))
}

#[test]
fn siding_grips_need_contact_at_both_ends() {
    let bar = [[0., 0.036, 0.], [1.4, 0., 0.], [0., 0., 0.036], [0.35, 5.55, 0.]];
    let wire = [0., 5.19, 0.];
    let bow = |y: f64, tip: f64| [[0.; 3], [-0.7, tip - y, 0.], [0.; 3], [0.35, (y + tip) / 2., 0.]];
    assert!(Grip::Bow(seated_bow(bow(5.55, 5.19), &[bar]).unwrap()).holds(wire));
    assert!(!Grip::Bow(seated_bow(bow(5.55, 5.24), &[bar]).unwrap()).holds(wire));
    assert!(seated_bow(bow(5.45, 5.19), &[bar]).is_none());
    let hanger = Grip::Hanger([[0.055, 0., 0.], [0., 0.95, 0.], [0., 0., 0.055], [0., 5.65, 0.]]);
    assert!(hanger.holds(wire));
    assert!(!hanger.holds([0., 5.14, 0.]));
}

/// 측선의 전차선이 공중에서 끝나지 않는다. 그려진 전선의 끝을 모아, 이어지는 전선도 전주의 팔도 없는 끝을 센다.
/// 본선이나 그리로 드는 선로가 넘겨받는 자리는 따로 센다.
#[test]
fn every_siding_wire_ends_on_a_mast() {
    use seoul_port::scene::byeongjeom_yard::under_portals;
    let kit: Arc<Surfaces> = Surfaces::open();
    let all: Vec<&str> = super::FILES.net.iter().map(|l| &*l.code).collect();
    let mut failed = vec![];
    for key in lines(&all) {
        let (c, land) = land(&key, 1.);
        let mut cells = HashMap::new();
        for d in (0..).map(|i| f64::from(i) * 20.).take_while(|d| *d < c.length + 20.) {
            if c.tunnel(d) && c.tunnel(d + 335.) && c.tunnel(d - 335.) {
                continue;
            }
            let p = c.frame(d);
            let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
            for cell in (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b))) {
                let off = |d: f64| (c.frame(d).x - 125. - 250. * f64::from(cell.0)).hypot(c.frame(d).z - 125. - 250. * f64::from(cell.1));
                let near = cells.entry(cell).or_insert(d);
                if off(d) < off(*near) {
                    *near = d;
                }
            }
        }
        // 칸의 경계에서 이어지는 전선도 보이도록 한 칸 밖까지 짓는다.
        let around: HashSet<_> = cells.keys().flat_map(|&(i, j)| (i - 1..=i + 1).flat_map(move |a| (j - 1..=j + 1).map(move |b| (a, b)))).collect();
        let (mut ends, mut arms) = (vec![], HashMap::<[i64; 2], Vec<Grip>>::new());
        let bin = |x: f64, z: f64| [x, z].map(|v| v.floor() as i64);
        for cell in around {
            let b = Batch::new(&c, &kit, "");
            land.sidetracks(&b, cell);
            let model = b.finish();
            for m in placed(&model, Mat::STEEL) {
                let [across, up, along, at] = m;
                let size = [long(across), long(up), long(along)];
                if (size[0] - 0.044).abs() < 1e-4 && (size[1] - 0.044).abs() < 1e-4 {
                    let share = 0.5 * (1. - 0.05 / size[2]);
                    // 전선은 레일 위 5.19 m에 있고, 기울기만큼 옆으로 옮겨진 것은 도로 뺀다.
                    ends.extend([-share, share].map(|s| ([0, 2].map(|k| at[k] + s * along[k]), at[1] + s * along[1], cell)));
                } else if (size[0] - 0.055).abs() < 1e-4 && (size[1] - 0.95).abs() < 1e-4 && (size[2] - 0.055).abs() < 1e-4 {
                    arms.entry(bin(at[0], at[2])).or_default().push(Grip::Hanger(m));
                }
            }
            let (mut bars, mut bows) = (vec![], vec![]);
            for draw in model.draws.iter().filter(|d| d.material == Mat::BASE) {
                for instance in &draw.instances {
                    let m = instance.columns.map(|c| c.map(f64::from));
                    let tube = |diameter: f64| (long(m[0]) - diameter).abs() < 1e-4 && (long(m[2]) - diameter).abs() < 1e-4;
                    if tube(0.036) {
                        bars.push(m);
                    } else if tube(0.028) {
                        bows.push(m);
                    }
                }
            }
            for tip in bows.into_iter().filter_map(|bow| seated_bow(bow, &bars)) {
                arms.entry(bin(tip[0], tip[2])).or_default().push(Grip::Bow(tip));
            }
        }
        let mut wires = HashMap::<[i64; 2], Vec<usize>>::new();
        for (n, ([x, z], ..)) in ends.iter().enumerate() {
            wires.entry(bin(*x, *z)).or_default().push(n);
        }
        let near = |x: f64, z: f64| {
            let [i, j] = bin(x, z);
            (i - 1..=i + 1).flat_map(move |a| (j - 1..=j + 1).map(move |b| [a, b]))
        };
        let (mut held, mut taken, mut loose) = (0, 0, vec![]);
        // 측선과 본선을 잇는 선로가 측선에 닿는 끝과, 거기 전선이 있는지.
        let mut links = vec![];
        for (cell, d) in &cells {
            for join in land.joins(&c, *cell, *d) {
                for (at, meets) in [join.points[0], join.points[join.points.len() - 1]].into_iter().zip(join.meets) {
                    if meets {
                        let p = c.place(at[0], at[1] * c.layout_sign(at[0]), 0.);
                        links.push(([p.x, p.z], join.wired));
                    }
                }
            }
        }
        for ([x, z], _) in links.iter().filter(|l| l.1) {
            if !near(*x, *z).filter_map(|k| wires.get(&k)).flatten().any(|k| (ends[*k].0[0] - x).hypot(ends[*k].0[1] - z) < 0.6) {
                loose.push([*x, *z].map(f64::round));
            }
        }
        let bare = links.iter().filter(|l| !l.1).count();
        for (n, &([x, z], y, (i, j))) in ends.iter().enumerate() {
            // 비탈에서는 위로 띄운 만큼 끝이 앞뒤로 어긋난다.
            let close = |p: [f64; 2]| (p[0] - x).hypot(p[1] - z) < 0.45;
            if !cells.contains_key(&(i, j)) || near(x, z).filter_map(|k| wires.get(&k)).flatten().any(|k| *k != n && close(ends[*k].0) && (ends[*k].1 - y).abs() < 0.2) {
                continue;
            }
            let arm = near(x, z).filter_map(|k| arms.get(&k)).flatten().any(|p| p.holds([x, y, z]));
            let rows = (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b))).filter_map(|cell| land.data.yards.get(&cell)).flatten();
            let own = |[a, b, u, v]: [f64; 4]| {
                let (dx, dz) = (u - a, v - b);
                // 대피선의 마디는 앱이 열차의 자리로 옮겨 그린다. 지도의 자리가 아니라 옮긴 자리에서 잰다.
                let [p, q, r, s] = onto_refuge_road(&c, [a, b, u, v]);
                (close([p, q]) || close([r, s])) && land.envelope.floor((a + u) / 2., (b + v) / 2., 5., dx.hypot(dz), -dx.atan2(dz)) != f64::NEG_INFINITY
            };
            if arm {
                held += 1;
            } else if under_portals(x, z) || rows.copied().any(own) && !links.iter().any(|(p, wired)| !wired && close(*p)) {
                taken += 1;
            } else {
                loose.push([x, z].map(f64::round));
            }
        }
        println!("{key}: 측선 전선의 끝 {}개, 전주에 묶인 끝 {held}, 본선에 넘기는 끝 {taken}, 잇는 선로의 끝 {}개(전선 없음 {bare}), 공중에서 끝나는 끝 {} {:?}", ends.len(), links.len(), loose.len(), &loose[..loose.len().min(12)]);
        if !loose.is_empty() {
            failed.push(format!("{key} {}", loose.len()));
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

/// 인천2호선 장면에서 공항철도의 네 선로는 검암의 고가 밑에서도 끊기지 않고, 한 자리에 한 벌씩만 놓인다. 고가의 건축한계에 드는 칸을
/// 숨겨 네 선로가 저마다 17~36 m씩 비었다. 레일은 공항철도 제 선형의 높이에 있다.
#[test]
fn the_airport_line_runs_on_under_geomam() {
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (c, land) = land("Kb", dir);
        let st = c.stations.iter().find(|s| s.stop.code == "I207").unwrap().d;
        let deck: Vec<_> = (-200..=200).map(|k| c.frame(st + f64::from(k))).collect();
        let cells = (-109..=-106).flat_map(|i| (-3..=-1).map(move |j| (i, j)));
        let tracks: Vec<SideTrack> = cells.flat_map(|cell| land.background_tracks(cell)).collect();
        for x in (0..=28).map(|k| -26798.5 + 3. * f64::from(k)) {
            // 이 x를 지나는 토막마다: z와 레일의 높이.
            let mut found: Vec<[f64; 2]> = tracks
                .iter()
                .filter(|t| t.x.min(t.u) <= x && x < t.x.max(t.u))
                .map(|t| {
                    let k = (x - t.x) / (t.u - t.x);
                    [t.z + (t.v - t.z) * k, t.y + (t.h - t.y) * k + 0.593]
                })
                .filter(|p| (-385. ..-330.).contains(&p[0]))
                .collect();
            found.sort_by(|a, b| a[0].total_cmp(&b[0]));
            let apart = found.windows(2).all(|w| w[1][0] - w[0][0] > 3.5);
            let low = found.iter().all(|p| deck.iter().filter(|f| (f.x - x).hypot(f.z - p[0]) < 8.).all(|f| f.y - p[1] > 5.5));
            let level = found.iter().all(|p| on_line(&c, x, p[0]).is_some_and(|q| (q.course.frame(q.d).y - p[1]).abs() < 0.1));
            if found.len() != 4 || !apart || !low || !level {
                failed.push(format!("{dir:+} x {x:.1}: {found:.2?}"));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 인천2호선 장면에서 검암 둘레의 공항철도는 제 선형의 높이와 자리에 한 벌만 있고, 둑이 받치며, 두 끝에서 턱 없이 배경 선로로
/// 이어진다. 전에는 땅을 따라 6 m까지 낮았다.
#[test]
fn the_airport_line_keeps_its_own_level_at_geomam() {
    // 땅보다 높은 구간. 그 밖에서는 땅을 따른다.
    const RAISED: std::ops::Range<f64> = -1020. ..760.;
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (c, land) = land("Kb", dir);
        let o = airport(&c).expect("공항철도의 선형이 없다");
        let own = o.stations.iter().find(|s| s.stop.code == "A07").unwrap().d;
        let cells = (-113..=-102).flat_map(|i| (-3..=-1).map(move |j| (i, j)));
        let tracks: Vec<SideTrack> = cells.flat_map(|cell| land.background_tracks(cell)).collect();
        // 토막의 두 끝: 자리와 받침의 높이.
        let ends: Vec<[f64; 3]> = tracks.iter().flat_map(|t| [[t.x, t.z, t.y], [t.u, t.v, t.h]]).collect();
        let mut seen = 0;
        for &[x, z, y] in &ends {
            let Some(p) = on_line(&c, x, z) else { continue };
            // 만나는 토막들의 끝은 높이도 같다.
            if ends.iter().any(|e| (e[0] - x).hypot(e[1] - z) < 0.02 && (e[2] - y).abs() > 0.01) {
                failed.push(format!("{dir:+} 턱 {:.0}: {x:.1} {z:.1}", p.t));
            }
            if RAISED.contains(&p.t) {
                seen += 1;
                let off = y + 0.593 - o.frame(p.d).y;
                if off.abs() > 0.1 {
                    failed.push(format!("{dir:+} 높이 {:.0}: {off:+.2}", p.t));
                }
                // 받침 밑의 틈. 둑의 윗면은 받침의 높이보다 0.21 m 낮다.
                let gap = y - land.under_siding(x, z);
                if gap > 0.4 {
                    failed.push(format!("{dir:+} 뜸 {:.0}: {gap:.2}", p.t));
                }
            }
        }
        assert!(seen > 600, "{dir:+}: 본 끝 {seen}");
        for t in &tracks {
            let on = on_line(&c, t.x, t.z).is_some() && on_line(&c, t.u, t.v).is_some();
            let long = (t.u - t.x).hypot(t.v - t.z);
            // 배경 선로에 허용하는 8 %를 넘지 않는다.
            if on && long > 0.5 && (t.h - t.y).abs() > 0.081 * long {
                failed.push(format!("{dir:+} 비탈 {:.1} {:.1}: {:.3}", t.x, t.z, (t.h - t.y) / long));
            }
        }
        // 한 자리에 한 벌: 승강장 옆에서는 네 선로, 계양 쪽의 두 선로가 저마다 공항철도의 선로 위에 있다.
        let places = (-5..=5).map(|k| (f64::from(k) * 20., 4)).chain((0..=24).map(|k| (-1000. + f64::from(k) * 20., 2)));
        for (t, count) in places {
            let p = o.frame(own + t * o.dir);
            let ahead = |x: f64, z: f64| (x - p.x) * p.dx + (z - p.z) * p.dz;
            let mut found: Vec<f64> = tracks
                .iter()
                .filter_map(|t| {
                    let (a, b) = (ahead(t.x, t.z), ahead(t.u, t.v));
                    if (a > 0.) == (b > 0.) {
                        return None;
                    }
                    let k = a / (a - b);
                    on_line(&c, t.x + (t.u - t.x) * k, t.z + (t.v - t.z) * k).map(|q| q.x)
                })
                .collect();
            found.sort_by(f64::total_cmp);
            let mut axes = road_axes(o, own + t * o.dir, false);
            axes.sort_by(f64::total_cmp);
            axes.dedup_by(|a, b| (*a - *b).abs() < 0.1);
            let same = found.len() == count && axes.len() == count && found.iter().zip(&axes).all(|(a, b)| (a - b).abs() < 0.15);
            if !same {
                failed.push(format!("{dir:+} 자리 {t:.0}: {found:.2?}, 선형 {axes:.2?}"));
            }
        }
    }
    assert!(failed.is_empty(), "{} {:#?}", failed.len(), &failed[..failed.len().min(40)]);
}

/// 검암 둘레의 측선 전주는 공항철도의 자리로 옮겨 그린 선로에서도 1.8 m를 비운다. 지도의 자리로 재어 역에서 계양 쪽 155 m쯤의 두 본이
/// 옮긴 선로의 1.4 m와 1.7 m 옆에 섰다(셈).
#[test]
fn masts_keep_off_the_moved_airport_line() {
    let kit: Arc<Surfaces> = Surfaces::open();
    let mut bad = vec![];
    for dir in [1., -1.] {
        let (c, land) = land("Kb", dir);
        let (mut masts, mut tracks) = (vec![], vec![]);
        for cell in (-113..=-102).flat_map(|i| (-3..=-1).map(move |j| (i, j))) {
            let b = Batch::new(&c, &kit, "");
            land.sidetracks(&b, cell);
            // 전주의 기초는 0.42 m 너비에 높이 1.12 m인 상자다.
            let size = |m: &Columns| (long(m[0]) - 0.42).abs() < 0.005 && (long(m[1]) - 1.12).abs() < 0.005 && (long(m[2]) - 0.42).abs() < 0.005;
            masts.extend(placed(&b.finish(), Mat::CEMENT).into_iter().filter(size).map(|m| m[3]));
            tracks.extend(land.background_tracks(cell));
        }
        masts.retain(|m| on_line(&c, m[0], m[2]).is_some());
        for [x, _, z] in &masts {
            let off = |t: &SideTrack| {
                let (dx, dz) = (t.u - t.x, t.v - t.z);
                let k = (((x - t.x) * dx + (z - t.z) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
                (t.x + k * dx - x).hypot(t.z + k * dz - z)
            };
            let first = tracks.iter().map(off).fold(f64::INFINITY, f64::min);
            // 기울기만큼 상자가 옆으로 비끼고 좌표가 f32라 1 cm를 뺀다.
            if first < 1.79 {
                bad.push(format!("{dir:+} {x:.1} {z:.1}: {first:.2} m"));
            }
        }
        println!("Kb {dir:+}: 공항철도 선로 옆의 전주 {}본", masts.len());
        assert!(masts.len() > 100, "{dir:+}: 전주 {}본", masts.len());
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// 검암에서 승강장의 계단은 고가에 매달린 대합실의 바닥에서 끝나고, 그 대합실은 밑의 길에 닿지 않는다.
#[test]
fn the_stairs_of_geomam_end_in_the_hall_over_the_street() {
    // 레일 윗면에서 대합실 밑면까지(incheon2.rs의 HALL_BOTTOM).
    const BOTTOM: f64 = 5.62;
    for dir in [1., -1.] {
        let (c, land) = land("Kb", dir);
        let kit = Surfaces::open();
        kit.set("Seoul foliage", Material::standard());
        let st = c.stations.iter().find(|s| s.stop.code == "I207").unwrap();
        let _station = seoul_port::scene::station::Station::new(&c, &kit, st, &FILES.net);
        let hall = seoul_port::scene::concourse::station_hall(&c, st).expect("대합실이 없다");
        let exits = seoul_port::scene::platform_access::platform_exits(&c, st);
        assert!(!exits.is_empty(), "{dir}: 계단이 없다");
        for e in exits.iter() {
            assert!((e.end_y - hall.y).abs() < 0.05, "{dir}: 계단 끝 {:.2}, 대합실 바닥 {:.2}", e.end_y, hall.y);
        }
        for t in [-20., -10., 0., 10., 20.] {
            let f = c.frame(st.d + t);
            let room = f.y - BOTTOM - land.ground(f.x, f.z);
            assert!((4.7..9.).contains(&room), "{dir} {t:+}: 대합실 밑의 높이 {room:.2}");
        }
    }
}
