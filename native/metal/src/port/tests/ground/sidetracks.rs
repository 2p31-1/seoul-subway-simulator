//! 지도의 측선이 땅에서 뜨지 않고 서로 이어지는지 본다. 자리와 모양은 그려지는
//! 그대로 읽는다. 측선은 배경이고 열차가 다니지 않는다.
use super::{Built, FILES, db, land, lines};
use seoul_port::course::Course;
use seoul_port::material::{Mat, Material, Surfaces, mat};
use seoul_port::model::{Model, Shape};
use seoul_port::scene::airport_beside::{airport, in_station, on_line};
use seoul_port::scene::daebang::underpass_roof;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::guro_junction::{guro_bounds, guro_junction_layout};
use seoul_port::scene::land::{Land, SideTrack, Surface};
use seoul_port::scene::line_one_beside;
use seoul_port::scene::seoul_land::SeoulLand;
use seoul_port::scene::sidetrack_support::{RAIL_TOP, forks_level};
use seoul_port::scene::siding_forks::{Fork, Place, fork_at};
use seoul_port::scene::way::{gap_at, side_roads};
use seoul_port::scene::siding_map::spans;
use seoul_port::scene::wide_yards::onto_refuge_road;
use seoul_port::scene::wayside::{cross_section, road_axes};
use seoul_port::seoul::map::centre::{across, centre};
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

/// 아산역의 위를 고속선의 고가가 넘는다(사진 52907, 6996). 선로 여섯이 1호선의 레일에서 9 m 넘게 위에 있고, 상판은 전차선과 역의
/// 지붕보다 높으며, 기둥은 1호선의 선로에 서지 않는다.
#[test]
fn the_high_speed_line_passes_over_asan() {
    let kit: Arc<Surfaces> = Surfaces::open();
    for dir in [1., -1.] {
        let (c, land) = land("K1S", dir);
        let st = c.stations.iter().find(|s| &*s.stop.name == "아산").unwrap().d;
        let rail = c.frame(st).y;
        let (mut roads, mut slabs, mut posts) = (0, 0, 0);
        for cell in (44..=45).flat_map(|i| (340..=345).map(move |j| (i, j))) {
            // 승강장의 동쪽 끝을 가로지르는 줄.
            for t in land.siding_bridges(cell).iter().filter(|t| (t.z - 85880.) * (t.v - 85880.) < 0.) {
                roads += 1;
                assert!(t.y.min(t.h) + 0.593 > rail + 9., "{dir}: {:.1} {:.1}", t.x, t.y);
            }
            let b = Batch::new(&c, &kit, "");
            land.sidetracks(&b, cell);
            let model = b.finish();
            for m in placed(&model, Mat::CEMENT).iter().filter(|m| long(m[0]) > 12.) {
                slabs += 1;
                let under = m[3][1] - long(m[1]) / 2.;
                assert!(under > rail + 7.7, "{dir}: 상판의 밑면 {under:.2}, 레일 {rail:.2}");
            }
            for m in placed(&model, Mat::SEOUL_PIER).iter().filter(|m| (long(m[0]) - 1.5).abs() < 0.01 && (long(m[2]) - 1.5).abs() < 0.01) {
                posts += 1;
                assert!(!land.envelope.on_track(m[3][0], m[3][2], 3.), "{dir}: 선로 위의 기둥 {:.1?}", m[3]);
            }
        }
        println!("{dir:+}: 선로 {roads}, 상판 {slabs}칸, 기둥 {posts}개");
        assert!(roads == 6 && slabs > 100 && posts > 300, "{dir}: {roads} {slabs} {posts}");
        // 역의 북쪽 끝에서도 본선 넷이 모두 이어진다.
        let north = (43..=45).flat_map(|i| land.siding_bridges((i, 339))).filter(|t| (t.z - 84900.) * (t.v - 84900.) < 0.).count();
        assert_eq!(north, 4, "{dir}: 북쪽의 선로");
    }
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

/// 레일 한 가닥의 끝: 방향, 선로의 가운데가 놓인 쪽, 높이.
struct RailEnd {
    way: [f64; 2],
    side: f64,
    y: f64,
}
/// 갈라진 두 선로가 크로싱까지 가장 크게 어긋난 높이. `drawn`은 그려진 칸의 끝에서 받침의 높이이고, 두 갈래가 모두 그려진
/// 자리만 답한다.
fn fork_step(fork: &Fork, drawn: &HashMap<[u64; 2], f64>) -> Option<f64> {
    let level = |Place { ends: [p, q], t }: Place| {
        let [y, h] = [p, q].map(|at| drawn.get(&at.map(f64::to_bits)).copied());
        Some(y? + (h? - y?) * t)
    };
    let steps = fork.level_places().into_iter().filter_map(|[p, q]| Some((level(p)? - level(q)?).abs()));
    steps.reduce(f64::max)
}
/// 서울역 승강장의 북쪽에서 갈라지는 측선만 본다. 땅이 본선보다 높아, 본선의 끝에 맞추는 단계가 이미 맞춘 갈래를 되돌렸다
/// (-603, 1041에서 0.176 m). 온 노선은 아래의 시험이 본다.
#[test]
fn forks_north_of_the_seoul_platforms_are_level() {
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (c, land) = land("K1", dir);
        let mut drawn: HashMap<[u64; 2], f64> = HashMap::new();
        for cell in (-4..=-2).flat_map(|i| (2..=5).map(move |j| (i, j))) {
            for t in land.background_tracks(cell) {
                drawn.extend([([t.x, t.z], t.y), ([t.u, t.v], t.h)].map(|(at, y)| (at.map(f64::to_bits), y)));
            }
        }
        let (mut looked, mut known) = (0, false);
        for node in drawn.keys().map(|k| k.map(f64::from_bits)).filter(|[x, z]| forks_level(&c, *x, *z)) {
            let Some(step) = fork_at(&land.data.yards, node).and_then(|fork| fork_step(&fork, &drawn)) else { continue };
            looked += 1;
            known |= (node[0] + 602.7).hypot(node[1] - 1041.) < 1.;
            if step > 0.02 {
                failed.push(format!("{dir:+} {node:.1?}: {step:.3} m"));
            }
        }
        println!("K1 {dir:+}: 분기기 {looked}곳");
        assert!(known, "{dir:+}: [-603, 1041]의 분기기가 없다({looked}곳)");
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 두정과 천안 구내에서 갈라지는 측선만 본다. 1호선의 신창 방면 장면에만 있어 아래의 시험이 보지 않는다. 천안 북쪽의
/// 두 자리에서 0.068 m와 0.057 m 어긋났다(셈).
#[test]
fn forks_between_dujeong_and_cheonan_are_level() {
    /// 그 두 분기기. 지도의 마디는 [14860.1, 83748.8]과 [14852.5, 83816.7]인데, 꺾인 점을 둥글리며(yard_curves.rs) 가지가 줄기에서
    /// 8 m와 4 m 앞서 갈라진다.
    const ONCE_APART: [[f64; 2]; 2] = [[14861.7, 83740.7], [14851.9, 83820.2]];
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (c, land) = land("K1S", dir);
        let mut drawn: HashMap<[u64; 2], f64> = HashMap::new();
        let mut steep = (0., [0.; 2]);
        for cell in (58..=61).flat_map(|i| (321..=339).map(move |j| (i, j))) {
            for t in land.background_tracks(cell) {
                drawn.extend([([t.x, t.z], t.y), ([t.u, t.v], t.h)].map(|(at, y)| (at.map(f64::to_bits), y)));
                let long = (t.u - t.x).hypot(t.v - t.z);
                if long > 1. && (t.h - t.y).abs() / long > steep.0 {
                    steep = ((t.h - t.y).abs() / long, [t.x, t.z]);
                }
            }
        }
        let (mut looked, mut known, mut most) = (0, [false; 2], 0_f64);
        for node in drawn.keys().map(|k| k.map(f64::from_bits)).filter(|[x, z]| forks_level(&c, *x, *z)) {
            let Some(step) = fork_at(&land.data.yards, node).and_then(|fork| fork_step(&fork, &drawn)) else { continue };
            looked += 1;
            most = most.max(step);
            for (seen, [x, z]) in known.iter_mut().zip(ONCE_APART) {
                *seen |= (node[0] - x).hypot(node[1] - z) < 1.;
            }
            if step > 0.02 {
                failed.push(format!("{dir:+} {node:.1?}: {step:.3} m"));
            }
        }
        println!("K1S {dir:+}: 분기기 {looked}곳, 턱 최대 {most:.3} m, 가장 급한 칸 {:.1}‰ {:.1?}", steep.0 * 1000., steep.1);
        assert!(known == [true; 2], "{dir:+}: {ONCE_APART:?}의 분기기가 없다({known:?}, {looked}곳)");
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 용산, 영등포, 구로 구내의 측선은 갈래에서 한 높이이고 25‰보다 가파르지 않다. 구로는 완행이 옆의 고가를 달리는 장면도 본다.
/// 거기서 측선이 고가의 높이를 받아 1.2 m까지 어긋났다. 온 노선은 아래의 시험이 본다.
#[test]
fn forks_at_yongsan_yeongdeungpo_and_guro_are_level() {
    /// 이름, 가운데와 반지름, 전에 어긋났던 갈래. 지도의 마디라도 구로의 모형이 선로를 그리는 곳(`guro_right_of_way`)에서는 배경의
    /// 측선이 없으므로, 배경으로 그려지는 갈래만 적는다. 구로의 것은 K1에서 0.06 m, K1S에서 1.1 m 어긋났다(셈). 영등포에서 한도를
    /// 넘던 갈래는 모두 모형이나 본선에 가려 있었고, 그려지는 갈래는 고치기 전에도 0.012 m 안이었다(셈).
    type Yard = (&'static str, [f64; 3], Option<[f64; 2]>);
    let yongsan: Yard = ("용산", [-1120., 3900., 600.], Some([-937.3, 3701.5]));
    let yeongdeungpo: Yard = ("영등포", [-6365., 5637., 900.], None);
    let guro: Yard = ("구로", [-8535., 7029., 1000.], Some([-8814.5, 7586.6]));
    let mut failed = vec![];
    for (key, yards) in [("K1", vec![yongsan, yeongdeungpo, guro]), ("K1S", vec![guro])] {
        for dir in [1., -1.] {
            let (_, land) = land(key, dir);
            for &(name, [a, b, r], seen) in &yards {
                let cells = |q: f64| ((q - r) / 250.).floor() as i32..=((q + r) / 250.).floor() as i32;
                let inside = |[x, z]: &[f64; 2]| (x - a).hypot(z - b) <= r;
                let mut drawn: HashMap<[u64; 2], f64> = HashMap::new();
                let mut steep = (0., [0.; 2]);
                for cell in cells(a).flat_map(|i| cells(b).map(move |j| (i, j))) {
                    for t in land.background_tracks(cell) {
                        drawn.extend([([t.x, t.z], t.y), ([t.u, t.v], t.h)].map(|(at, y)| (at.map(f64::to_bits), y)));
                        let long = (t.u - t.x).hypot(t.v - t.z);
                        // 본선에 붙이는 이음은 빼고 지도의 칸만 본다.
                        let mapped = land.data.yards.get(&cell).is_some_and(|rows| rows.contains(&[t.x, t.z, t.u, t.v]));
                        if mapped && [[t.x, t.z], [t.u, t.v]].iter().all(inside) && long > 1. && (t.h - t.y).abs() / long > steep.0 {
                            steep = ((t.h - t.y).abs() / long, [t.x, t.z]);
                        }
                    }
                }
                let (mut looked, mut known, mut most) = (0, seen.is_none(), 0_f64);
                // `forks_level`로 거르지 않는다. 맞추지 않는 구내로 되돌아가면 본 갈래가 없어지는 것이 아니라 턱으로 떨어진다.
                for node in drawn.keys().map(|k| k.map(f64::from_bits)).filter(inside) {
                    let Some(step) = fork_at(&land.data.yards, node).and_then(|fork| fork_step(&fork, &drawn)) else { continue };
                    looked += 1;
                    most = most.max(step);
                    known |= seen.is_some_and(|[x, z]| (node[0] - x).hypot(node[1] - z) < 1.);
                    if step > 0.02 {
                        failed.push(format!("{key} {dir:+} {name} {node:.1?}: {step:.3} m"));
                    }
                }
                println!("{key} {dir:+} {name}: 분기기 {looked}곳, 턱 최대 {most:.3} m, 가장 급한 칸 {:.1}‰ {:.1?}", steep.0 * 1000., steep.1);
                assert!(known, "{key} {dir:+} {name}: {seen:?}의 분기기가 없다({looked}곳)");
                // 1호선 하행의 기록에서 용산이 5곳, 영등포가 7곳이었다.
                assert!(looked >= 4, "{key} {dir:+} {name}: 분기기를 {looked}곳만 보았다");
                // 25‰에 셈의 끝자리만 더한다.
                if steep.0 > 0.02501 {
                    failed.push(format!("{key} {dir:+} {name} {:.1?}: {:.1}‰", steep.1, steep.0 * 1000.));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 서울역 지상 구내의 서쪽 유치선과 남영 구내의 측선은 갈래에서 한 높이이다. 유치선은 25‰보다 가파르지도 않다. 표고의 언덕에
/// 놓여 갈래가 0.22 m 어긋나고 80‰로 기울었다.
#[test]
fn forks_between_seoul_and_namyeong_are_level() {
    let inside = |[x, z]: &[f64; 2]| (x + 600.).hypot(z - 2400.) <= 1000.;
    let west = |[x, z]: &[f64; 2]| (-725. ..-612.).contains(x) && (1480. ..1960.).contains(z);
    let mut failed = vec![];
    for key in ["K1", "K1S", "K1D"] {
        for dir in [1., -1.] {
            let (_, land) = land(key, dir);
            let mut drawn: HashMap<[u64; 2], f64> = HashMap::new();
            let (mut steep, mut pieces) = ((0., [0.; 2]), 0);
            for cell in (-7..=1).flat_map(|i| (5..=13).map(move |j| (i, j))) {
                for t in land.background_tracks(cell) {
                    drawn.extend([([t.x, t.z], t.y), ([t.u, t.v], t.h)].map(|(at, y)| (at.map(f64::to_bits), y)));
                    let long = (t.u - t.x).hypot(t.v - t.z);
                    // 본선에 붙이는 이음은 빼고 지도의 칸만 본다.
                    let mapped = land.data.yards.get(&cell).is_some_and(|rows| rows.contains(&[t.x, t.z, t.u, t.v]));
                    if mapped && [[t.x, t.z], [t.u, t.v]].iter().all(west) && long > 1. {
                        pieces += 1;
                        if (t.h - t.y).abs() / long > steep.0 {
                            steep = ((t.h - t.y).abs() / long, [t.x, t.z]);
                        }
                    }
                }
            }
            let (mut looked, mut known, mut most) = (0, false, 0_f64);
            // `forks_level`로 거르지 않는다. 맞추지 않는 구내로 되돌아가면 턱으로 떨어진다.
            for node in drawn.keys().map(|k| k.map(f64::from_bits)).filter(inside) {
                let Some(step) = fork_at(&land.data.yards, node).and_then(|fork| fork_step(&fork, &drawn)) else { continue };
                looked += 1;
                most = most.max(step);
                known |= (node[0] + 687.9).hypot(node[1] - 1684.6) < 1.;
                if step > 0.02 {
                    failed.push(format!("{key} {dir:+} {node:.1?}: {step:.3} m"));
                }
            }
            println!("{key} {dir:+}: 분기기 {looked}곳, 턱 최대 {most:.3} m, 유치선 {pieces}칸, 가장 급한 칸 {:.1}‰ {:.1?}", steep.0 * 1000., steep.1);
            assert!(known && pieces > 0, "{key} {dir:+}: [-687.9, 1684.6]의 분기기나 유치선이 없다({looked}곳, {pieces}칸)");
            // 25‰에 셈의 끝자리만 더한다.
            if steep.0 > 0.02501 {
                failed.push(format!("{key} {dir:+} {:.1?}: {:.1}‰", steep.1, steep.0 * 1000.));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 구로에서 기지로 가는 두 선로(6번과 11번)는 모형이 지상의 높이(17.5 m)로 끝내고 지도의 측선이 이어받는다. 두 레일은 한 자리에서
/// 한 높이로 만난다. 측선이 땅이나 옆 고가의 높이를 따르면 여기서 레일이 끊긴다. 갈래의 턱과 비탈만 보는 위의 시험은 구내가
/// 통째로 떠올라도 붙는다.
#[test]
fn the_depot_leads_at_guro_meet_the_mapped_tracks() {
    /// 두 레일의 높이 차. 갈래의 턱과 같은 한도다.
    const MOST: f64 = 0.02;
    // 지도의 측선이 시작하는 마디(OSM 311725619, 311725692).
    let joints: [(f64, [f64; 2]); 2] = [(6., [-8815.2, 7573.2]), (11., [-8811.5, 7572.8])];
    let mut failed = vec![];
    for key in ["K1", "K1S", "K1D", "K1G"] {
        for dir in [1., -1.] {
            let (c, land) = land(key, dir);
            let plan = guro_junction_layout(&c, &guro_bounds(&c).unwrap());
            for (id, [x, z]) in joints {
                let lead = plan.roads.iter().find(|r| r.id == id).and_then(|r| r.nodes.last()).unwrap().p;
                if (lead.x - x).hypot(lead.z - z) > 0.05 {
                    failed.push(format!("{key} {dir:+} {id}번: 모형이 [{:.1}, {:.1}]에서 끝난다", lead.x, lead.z));
                }
                let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
                let cells = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j)));
                let ends = cells.flat_map(|cell| land.background_tracks(cell)).flat_map(|t| [(t.x, t.z, t.y), (t.u, t.v, t.h)]);
                let rails: Vec<f64> = ends.filter(|(u, v, _)| (u - x).hypot(v - z) < 0.05).map(|(.., y)| y + RAIL_TOP).collect();
                assert!(!rails.is_empty(), "{key} {dir:+} {id}번: 이어받는 측선이 없다");
                for rail in rails {
                    println!("{key} {dir:+} {id}번: 모형 {:.2} m, 측선 {rail:.2} m", lead.y);
                    if (rail - lead.y).abs() > MOST {
                        failed.push(format!("{key} {dir:+} {id}번: 모형 {:.2} m, 측선 {rail:.2} m", lead.y));
                    }
                }
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 구로삼각선이 상행에 붙기 전에 갈라지는 유치선(OSM 311747053)은 땅이 놓고 삼각선은 모형이 놓는다. 두 레일은 갈라지는 마디와 그다음
/// 마디에서 한 높이다. 유치선이 경부 본선의 높이를 따르던 때에는 1.4 m쯤 낮아 삼각선의 자갈에 묻혔다.
#[test]
fn the_stabling_road_at_guro_leaves_the_leg_on_its_level() {
    /// 두 레일의 높이 차. 갈래의 턱과 같은 한도다.
    const MOST: f64 = 0.02;
    /// 유치선의 마디.
    const NODES: [[f64; 2]; 2] = [[-8699., 8150.2], [-8699.1, 8181.1]];
    /// 삼각선의 이어지는 토막(guro_junction.rs의 `LEG_ID`에 100을 더한 번호).
    const LEG: f64 = 112.;
    let mut failed = vec![];
    for key in ["K1S", "K1D", "K1G"] {
        for dir in [1., -1.] {
            let (c, land) = land(key, dir);
            let plan = guro_junction_layout(&c, &guro_bounds(&c).unwrap());
            let leg = &plan.beyond.iter().find(|r| r.id == LEG).unwrap().nodes;
            for [x, z] in NODES {
                let far = |p: &seoul_port::geom::Vector3| (p.x - x).hypot(p.z - z);
                let near = leg.iter().map(|n| n.p).min_by(|p, q| far(p).total_cmp(&far(q))).unwrap();
                let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
                let cells = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j)));
                let ends = cells.flat_map(|cell| land.background_tracks(cell)).flat_map(|t| [(t.x, t.z, t.y), (t.u, t.v, t.h)]);
                let rails: Vec<f64> = ends.filter(|(u, v, _)| (u - x).hypot(v - z) < 0.05).map(|(.., y)| y + RAIL_TOP).collect();
                assert!(!rails.is_empty(), "{key} {dir:+} [{x}, {z}]: 유치선이 없다");
                for rail in rails {
                    println!("{key} {dir:+} [{x}, {z}]: 삼각선 {:.2} m, 유치선 {rail:.2} m", near.y);
                    if (rail - near.y).abs() > MOST {
                        failed.push(format!("{key} {dir:+} [{x}, {z}]: 삼각선 {:.2} m, 유치선 {rail:.2} m", near.y));
                    }
                }
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn side_tracks_lie_on_the_ground_and_join() {
    let kit: Arc<Surfaces> = Surfaces::open();
    let (mut failed, mut looked, mut first) = (vec![], [0_usize; 2], [0_usize; 2]);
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
            // The level of the rails at each end of a track, by its place. 지도의 마디에 닿는 끝은 그 마디에 모은다.
            // 갈라진 두 선로가 옆으로 겹치는 자리는 같은 마디가 아니므로 아래에서 따로 본다.
            let mut ends: HashMap<[i64; 2], Vec<RailEnd>> = HashMap::new();
            // 그려진 칸의 두 끝에서 받침의 높이.
            let mut drawn: HashMap<[u64; 2], f64> = HashMap::new();
            for cell in cells {
                let over = land.over_roads(cell);
                // 짧은 다리는 바닥판과 보로 받치고 땅에 닿지 않는다.
                let decks = land.siding_bridges(cell);
                let tracks = land.background_tracks(cell);
                let nodes: Vec<[f64; 2]> = tracks.iter().chain(&decks).flat_map(|t| [[t.x, t.z], [t.u, t.v]]).collect();
                drawn.extend(tracks.iter().flat_map(|t| [([t.x, t.z], t.y), ([t.u, t.v], t.h)]).map(|(at, y)| (at.map(f64::to_bits), y)));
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
                    let way = [along[0], along[2]].map(|v| v / along[0].hypot(along[2]));
                    for sign in [-share, share] {
                        let q: [f64; 3] = std::array::from_fn(|k| at[k] + sign * along[k]);
                        // Both rails of a pair meet at the mapped node.
                        for side in [-0.751, 0.751] {
                            let middle = [q[0] + way[1] * side, q[2] - way[0] * side];
                            let near = nodes.iter().map(|n| ((n[0] - middle[0]).hypot(n[1] - middle[1]), *n)).min_by(|a, b| a.0.total_cmp(&b.0));
                            let place = near.filter(|n| n.0 < 0.1).map_or(middle, |n| n.1);
                            ends.entry(place.map(|v| (v * 50.).round() as i64)).or_default().push(RailEnd { way, side, y: q[1] });
                        }
                    }
                }
            }
            for (node, all) in &ends {
                // 옆 선로의 레일 하나가 우연히 여기를 가운데로 삼을 수 있다. 나란한 짝이 맞은편에 있는 레일만 이 선로의 것이다.
                let paired = |e: &&RailEnd| all.iter().any(|o| o.side != e.side && (o.way[0] * e.way[1] - o.way[1] * e.way[0]).abs() < 0.005);
                let levels: Vec<f64> = all.iter().filter(paired).map(|e| e.y).collect();
                if levels.len() < 4 {
                    continue;
                }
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
            // 한 마디에서 갈라진 두 선로는 크로싱까지 같은 높이에 있다. 두 갈래가 모두 그려진 자리만 본다.
            let (mut forks, mut even, mut apart, mut kept) = (0, 0, (0f64, [0.; 2]), (0, 0f64));
            for node in drawn.keys().map(|k| k.map(f64::from_bits)) {
                let Some(fork) = fork_at(&land.data.yards, node) else { continue };
                forks += 1;
                let Some(step) = fork_step(&fork, &drawn) else { continue };
                if !forks_level(&c, node[0], node[1]) {
                    kept = (kept.0 + 1, kept.1.max(step));
                    continue;
                }
                even += 1;
                if step > apart.0 {
                    apart = (step, node);
                }
            }
            println!(
                "{key} {dir}: 분기기 {forks}곳, 맞춘 {even}곳의 크로싱까지 높이 차 최대 {:.3} m {:.0?}, 맞추지 않는 {}곳 {:.3} m",
                apart.0, apart.1, kept.0, kept.1
            );
            if key.starts_with("K1") {
                first = [first[0] + 1, first[1] + even];
            }
            looked[0] += beds;
            looked[1] += joined;
            if !floating.is_empty() || widest.0 > 0.02 || apart.0 > 0.02 {
                failed.push(format!("{key} {dir}"));
            }
        }
    }
    assert!(looked.iter().all(|n| *n > 0), "본 측선 칸과 이음: {looked:?}");
    assert!(first[0] == 0 || first[1] > 0, "1호선에서 본 분기기가 없음");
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

/// 남영 북쪽에서 두 본선 사이의 선로와 서쪽 선로로 드나드는 여섯 갈래는 어느 장면에서나 칸마다 한 벌로 이어지고, 본선 쪽의 끝은
/// 그 장면의 본선 위에 놓인다. 본선의 여유에 걸려 두 갈래는 8 m와 16 m의 동강만, 넷은 한 칸도 보이지 않았다.
#[test]
fn the_roads_between_the_mains_north_of_namyeong_reach_them() {
    use seoul_port::scene::yard_joins::project;
    /// 본선에 닿는 마디부터 적은 OSM의 마디와, 거기까지 지도의 칸 수.
    const ROADS: [(&str, &[[f64; 2]], usize); 6] = [
        ("428889989", &[[-601.9, 2219.8], [-606.3, 2125.3]], 6),
        ("428889996", &[[-600.4, 2395.6], [-603.3, 2345.6], [-605.3, 2311.8], [-605.7, 2303.6]], 6),
        ("380059560", &[[-610.3, 2204.], [-605.8, 2285.1]], 5),
        ("428893917", &[[-606.5, 2056.7], [-606.3, 2125.3], [-606.2, 2141.7]], 5),
        ("428889991", &[[-610.9, 2156.7], [-614.4, 2237.]], 5),
        ("380059555", &[[-609.8, 2322.2], [-610.9, 2309.9], [-614.3, 2269.5]], 4),
    ];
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
        let cells: Vec<(i32, i32)> = (8..=9).map(|j| (-3, j)).collect();
        let tracks: Vec<SideTrack> = cells.iter().flat_map(|cell| land.background_tracks(*cell)).collect();
        let away = |d: &f64, [x, z]: [f64; 2]| (c.frame(*d).x - x).hypot(c.frame(*d).z - z);
        for (way, road, count) in ROADS {
            let x_at = |z: f64| {
                let w = road.windows(2).find(|w| (z - w[0][1]) * (z - w[1][1]) <= 0.02)?;
                Some(w[0][0] + (w[1][0] - w[0][0]) * (z - w[0][1]) / (w[1][1] - w[0][1]))
            };
            let rows: Vec<[f64; 4]> = cells
                .iter()
                .filter_map(|cell| land.data.yards.get(cell))
                .flatten()
                .filter(|r| [[r[0], r[1]], [r[2], r[3]]].iter().all(|[x, z]| x_at(*z).is_some_and(|q| (q - x).abs() < 0.12)))
                .copied()
                .collect();
            if rows.len() != count {
                failed.push(format!("{name} {way}: 지도의 칸 {}개", rows.len()));
            }
            let near = (0..).map(|i| f64::from(i) * 10.).take_while(|d| *d < c.length).min_by(|p, q| away(p, road[0]).total_cmp(&away(q, road[0]))).unwrap();
            // 본선에서 먼 끝부터 칸을 따라간다. 옮긴 끝끼리도 만나야 한다.
            let mut at = road[road.len() - 1];
            let end = at[1];
            let mut left = rows;
            while !left.is_empty() {
                let meets = |x: f64, z: f64| (x - at[0]).hypot(z - at[1]) < 0.02;
                let on = tracks.iter().filter_map(|t| {
                    let (near, far) = if meets(t.x, t.z) { ([t.x, t.z], [t.u, t.v]) } else if meets(t.u, t.v) { ([t.u, t.v], [t.x, t.z]) } else { return None };
                    // 지도의 칸은 본선에 가까울수록 1 m까지 옮겨진다.
                    let fits = |p: [f64; 2], [x, z]: [f64; 2]| {
                        let share = (end - z) / (end - road[0][1]);
                        (p[0] - x).abs() < 0.05 + share && (p[1] - z).abs() < 0.1 + 0.1 * share
                    };
                    let k = left.iter().position(|r| {
                        let [p, q] = [[r[0], r[1]], [r[2], r[3]]];
                        fits(near, p) && fits(far, q) || fits(near, q) && fits(far, p)
                    })?;
                    Some((far, k))
                });
                let on: Vec<([f64; 2], usize)> = on.collect();
                let &[(far, k)] = on.as_slice() else {
                    let why: Vec<_> = left.iter().map(|r| land.why_cut(c, r[0], r[1], near)).collect();
                    failed.push(format!("{name} {way}: {at:.1?}에서 이어지는 칸 {}개, 남은 {}칸 {why:?}", on.len(), left.len()));
                    break;
                };
                left.remove(k);
                at = far;
            }
            if left.is_empty() {
                let spot = project(c, at[0], at[1], near);
                let off = road_axes(c, spot.d, false).iter().map(|x| (x - spot.x).abs()).fold(f64::INFINITY, f64::min);
                println!("{name} {way}: {count}칸, 본선에서 {off:.3} m");
                // 텅레일의 끝이 기본레일에 붙은 것으로 보는 폭이다(skew.rs `TOUCH`).
                if off > 0.16 {
                    failed.push(format!("{name} {way}: 끝이 본선에서 {off:.2} m"));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 용산 북쪽 구내의 서쪽 바깥에서 12·13번으로 가는 선로에 드나드는 배경 선로는 칸마다 한 벌이고, 모형에 닿는 끝은 모형의 레일에
/// 자리와 높이가 맞는다. 본선 상행 곁이라 가려져 두 선로가 65~90 m 앞에서 끊겼고, 13번으로 가는 선로에는 배경의 레일이 0.3 m
/// 옆에 한 벌 더 놓였다.
#[test]
fn the_western_leads_north_of_yongsan_reach_the_yard() {
    use seoul_port::scene::yard_joins::project;
    use seoul_port::scene::yongsan_north_yard::yongsan_north_axes;
    /// 지도의 마디. 모형에 닿는 마디(`ENDS`)는 모형의 선로로 옮겨진다.
    const LEADS: [&[[f64; 2]]; 3] = [
        &[[-875.4, 3665.3], [-885.6, 3677.2], [-893.4, 3684.9], [-901.2, 3692.5], [-912., 3702.3], [-918.9, 3708.5], [-925.8, 3714.8], [-938.4, 3725.8], [-950.9, 3736.8]],
        &[[-898.1, 3686.7], [-905., 3694.5], [-912., 3702.3]],
        &[[-998.8, 3775.3], [-1013.8, 3783.8]],
    ];
    const ENDS: [[f64; 2]; 2] = [[-950.9, 3736.8], [-998.8, 3775.3]];
    /// 모형이 그리는 13번으로 가는 선로의 두 칸의 가운데.
    const TWICE: [[f64; 2]; 2] = [[-983., 3763.2], [-993.5, 3771.3]];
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
        let tracks: Vec<SideTrack> = (-5..=-4).flat_map(|i| (14..=15).map(move |j| (i, j))).flat_map(|cell| land.background_tracks(cell)).collect();
        let away = |d: &f64, [x, z]: [f64; 2]| (c.frame(*d).x - x).hypot(c.frame(*d).z - z);
        let near = |p: [f64; 2]| (0..).map(|i| f64::from(i) * 10.).take_while(|d| *d < c.length).min_by(|a, b| away(a, p).total_cmp(&away(b, p))).unwrap();
        for w in LEADS.iter().flat_map(|lead| lead.windows(2)) {
            let at = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]) < if ENDS.contains(&q) { 0.6 } else { 0.05 };
            let same = |t: &&SideTrack| at([t.x, t.z], w[0]) && at([t.u, t.v], w[1]) || at([t.x, t.z], w[1]) && at([t.u, t.v], w[0]);
            let found: Vec<&SideTrack> = tracks.iter().filter(same).collect();
            let &[t] = found.as_slice() else {
                // 까닭은 같은 점에 닿는 다른 칸의 것일 수 있어, 둘레에 그려진 칸의 두 끝도 적는다.
                let beside = |p: [f64; 2]| w.iter().any(|q| (p[0] - q[0]).hypot(p[1] - q[1]) < 3.);
                let drawn: Vec<[f64; 4]> = tracks.iter().filter(|t| beside([t.x, t.z]) || beside([t.u, t.v])).map(|t| [t.x, t.z, t.u, t.v]).collect();
                failed.push(format!("{name} {w:?}: {}칸, {:?}, 둘레의 칸 {drawn:.2?}", found.len(), land.why_cut(c, w[0][0], w[0][1], near(w[0]))));
                continue;
            };
            let Some(node) = w.iter().find(|p| ENDS.contains(p)) else { continue };
            let (x, z, y) = if at([t.x, t.z], *node) { (t.x, t.z, t.y) } else { (t.u, t.v, t.h) };
            let spot = project(c, x, z, near(*node));
            let off = yongsan_north_axes(c, spot.d).into_iter().flatten().map(|q| (q - spot.x).abs()).fold(f64::INFINITY, f64::min);
            let rise = y + RAIL_TOP - c.frame(spot.d).y;
            println!("{name} {node:?}: 모형의 선로에서 {off:.3} m, 높이 차 {rise:+.3} m");
            if off > 0.1 || rise.abs() > 0.1 {
                failed.push(format!("{name} {node:?}: 모형의 선로에서 {off:.2} m, 높이 차 {rise:+.2} m"));
            }
        }
        for [x, z] in TWICE {
            let n = tracks.iter().filter(|t| ((t.x + t.u) / 2. - x).hypot((t.z + t.v) / 2. - z) < 0.6).count();
            if n != 0 {
                failed.push(format!("{name} [{x}, {z}]: 모형의 선로에 겹친 배경 선로 {n}칸"));
            }
        }
    }
    assert!(failed.is_empty(), "{}곳 {failed:#?}", failed.len());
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
            // 본선에서 가까운 줄기는 배경이 숨기고 이음이 그 자리를 그린다. 거기서 갈라지는 가지의 첫 칸들은 배경 칸끼리와 똑같이
            // 분기기의 두 갈래로 본다(천안 +181 m). 달리는 선로와 대피선 위에 놓인 칸은 봐주지 않는다.
            let on_road = |p: [f64; 2]| {
                let (d, x) = place(p);
                road_axes(&map, d, false).into_iter().any(|q| (q - x).abs() < DOUBLE)
            };
            let branch = || {
                let stem = |r: &Row| {
                    let [p, q] = ends(*r);
                    *r != row && !drawn.contains(r) && along(*r) && trunk([(p[0] + q[0]) / 2., (p[1] + q[1]) / 2.], &[0.]) < MEETS
                };
                ![from, middle, to].into_iter().any(on_road) && mapped.iter().any(|r| stem(r) && parts(&mapped[..], row, *r))
            };
            if [from, middle, to].into_iter().all(|p| trunk(p, &[0.]) < DOUBLE) && !branch() {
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

/// 천안 북쪽에서 완행보다 조금 낮은 측선도 끊기지 않는다. 본선에서 3.55 m 넘게 떨어진 칸은 측선으로 그려지고, 더 가까워지는 마디부터는
/// 이음이 본선이나 다시 그려지는 측선까지 잇는다. 레일은 칸과 칸, 칸과 이음이 만나는 데서 높이가 맞는다. 완행이 거기까지 다 내려와
/// 있으므로 이음과 완행의 높이 차는 0.7 m, 비탈은 30‰ 안이다.
#[test]
fn the_low_sidings_north_of_cheonan_run_on() {
    use seoul_port::scene::yard_joins::{join_offset, rise_at};
    /// 본선으로 다가가는 측선의 마디들. 뒤의 셋째까지는 짧은 다리를 지난다.
    const CHAINS: [&[[f64; 2]]; 4] = [
        &[[15011.8, 83230.7], [15009.2, 83248.3], [15006.83, 83260.5], [15004.47, 83272.7], [15002.1, 83284.9]],
        &[[15005.3, 83249.1], [15003.7, 83267.], [15002.1, 83284.9]],
        &[[15021.9, 83262.8], [15017.13, 83277.27], [15012.37, 83291.73]],
        &[[15051.2, 83127.3], [15048.1, 83140.5], [15045.9, 83154.5]],
    ];
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (c, land) = land("K1S", dir);
        for chain in CHAINS {
            let [x, z] = chain[0];
            let away = |d: &f64| (c.frame(*d).x - x).hypot(c.frame(*d).z - z);
            let near = (0..).map(|i| f64::from(i) * 10.).take_while(|d| *d < c.length).min_by(|p, q| away(p).total_cmp(&away(q))).unwrap();
            let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
            let cells: Vec<_> = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))).collect();
            let joins: Vec<_> = cells.iter().flat_map(|cell| land.joins(&c, *cell, near)).collect();
            // 그려진 칸마다 두 끝과 거기서의 레일 높이.
            let tracks = cells.iter().flat_map(|cell| land.background_tracks(*cell).into_iter().chain(land.siding_bridges(*cell)));
            let drawn: Vec<[([f64; 2], f64); 2]> = tracks.map(|t| [([t.x, t.z], t.y + 0.593), ([t.u, t.v], t.h + 0.593)]).collect();
            let hit = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]) < 0.3;
            // 이 마디에 닿는 칸들의 레일 높이.
            let levels = |p: [f64; 2]| drawn.iter().flatten().filter(|(q, _)| hit(*q, p)).map(|q| q.1).collect::<Vec<_>>();
            let mut stop = 0;
            while stop + 1 < chain.len() {
                let (p, q) = (chain[stop], chain[stop + 1]);
                let Some([a, b]) = drawn.iter().find(|[a, b]| hit(a.0, p) && hit(b.0, q) || hit(a.0, q) && hit(b.0, p)) else { break };
                let slope = (a.1 - b.1).abs() / (p[0] - q[0]).hypot(p[1] - q[1]);
                if slope > 0.03 {
                    failed.push(format!("{dir:+} {p:?}: 칸의 비탈 {slope:.3}"));
                }
                stop += 1;
            }
            let from = chain[stop];
            let meeting = levels(from);
            let apart = meeting.iter().copied().fold(f64::NEG_INFINITY, f64::max) - meeting.iter().copied().fold(f64::INFINITY, f64::min);
            if meeting.is_empty() || apart > 0.05 {
                failed.push(format!("{dir:+} {from:?}: 칸들의 높이 {meeting:.2?}"));
                continue;
            }
            // 끝까지 칸으로 그려지고 그 너머로도 이어지면 이음이 없어도 된다.
            if stop + 1 == chain.len() && meeting.len() > 1 {
                println!("{dir:+} {:?}: 칸으로 이어짐", chain[0]);
                continue;
            }
            let [x, z] = from;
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
            let mut step = (meeting[0] - rail(start)).abs();
            let gap = if join.merges {
                road_axes(&c, end[0], false).into_iter().map(|q| (q - join_offset(join, end[0])).abs()).fold(f64::INFINITY, f64::min)
            } else {
                // 다른 끝은 그려진 칸의 끝이다.
                let p = c.place(end[0], end[1] * c.layout_sign(end[0]), 0.);
                let far = drawn.iter().flatten().map(|(q, y)| ((q[0] - p.x).hypot(q[1] - p.z), *y));
                let (off, y) = far.min_by(|a, b| a.0.total_cmp(&b.0)).expect("그려진 측선");
                step = step.max((y - rail(end[0])).abs());
                off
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

/// 본선에서 4 m 넘게 떨어져 나란한 측선은 한 벌로 그려진다. 본선의 여유(5.8 m)로 가려져, 드나드는 끝까지 그 안에 든 선로는 이음도
/// 그리지 못하고 통째로 빠졌다. 자리는 그런 칸의 가운데다.
#[test]
fn the_sidings_right_beside_the_mains_are_drawn_once() {
    const SIDINGS: [(&str, &str, [f64; 2]); 13] = [
        ("K1S", "천안 624255511", [14892.4, 83731.3]),
        ("K1S", "천안 624255497", [14959., 83578.9]),
        ("K1S", "오산 624401451", [7763.6, 47383.2]),
        ("K1S", "평택 624370851", [10097.6, 64620.2]),
        ("K1S", "병점 476324291", [4842.6, 39736.5]),
        ("K1S", "수원 477092657", [2032.8, 33432.5]),
        ("K1", "광운대 425371622", [7385.9, -6493.9]),
        ("K1", "의정부 455657944", [6074., -18467.]),
        ("K1S", "의왕 남부화물기지선 481594603", [-2612.7, 27551.3]),
        ("K1S", "평택 평택선 624370807", [9179.8, 63416.6]),
        ("K1S", "천안 624255495", [14879.7, 84045.6]),
        ("K1S", "수원 495578257", [2370.4, 34226.3]),
        ("K1S", "직산 624352436", [14765., 77407.]),
    ];
    let mut failed = vec![];
    for (key, name, [x, z]) in SIDINGS {
        for dir in [1., -1.] {
            let (c, land) = land(key, dir);
            let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
            let tracks = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))).flat_map(|cell| land.background_tracks(cell));
            let off = |t: &SideTrack| {
                let (dx, dz) = (t.u - t.x, t.v - t.z);
                let k = (((x - t.x) * dx + (z - t.z) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
                (t.x + k * dx - x).hypot(t.z + k * dz - z)
            };
            let n = tracks.filter(|t| off(t) < 1.5).count();
            // 장면의 선로에서 옆으로 떨어진 거리.
            let away = |d: &f64| (c.frame(*d).x - x).hypot(c.frame(*d).z - z);
            let near = (0..).map(|i| f64::from(i) * 10.).take_while(|d| *d < c.length).min_by(|p, q| away(p).total_cmp(&away(q))).unwrap();
            let (d, q) = cross_section(&c, x, z, near);
            let beside = road_axes(&c, d, false).into_iter().map(|r| (r - q).abs()).fold(f64::INFINITY, f64::min);
            println!("{name} {dir:+}: {n}벌, 가장 가까운 선로와 {beside:.2} m");
            if n != 1 || beside < 3.4 {
                failed.push(format!("{name} {dir:+}: {n}벌, 선로와 {beside:.2} m {:?}", land.why_cut(&c, x, z, near)));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 본선의 중심선이 지도보다 측선 쪽으로 치우친 자리에서도 측선을 잇는 선로는 본선에서 떨어져 달리고, 두 끝은 그려진 측선에 닿는다.
/// 지도의 마디를 그대로 지나 본선과 2.48 m, 3.01 m, 2.53 m, 3.12 m였다. 자리는 가장 가깝던 마디다.
#[test]
fn the_joins_beside_leaning_mains_keep_their_distance() {
    use seoul_port::scene::yard_joins::join_offset;
    use seoul_port::seoul::trunk::scenery;
    const NODES: [(&str, &str, [f64; 2], f64); 4] = [
        ("K1S", "천안 624255511", [14865.7, 83903.4], 3.4),
        ("K1", "의정부 762165623", [6059.1, -18865.2], 3.3),
        ("K1S", "수원 477092657", [2118.5, 33621.5], 3.1),
        ("K1S", "수원 495578269", [2194., 33875.1], 3.4),
    ];
    const MEETS: f64 = 0.15;
    let mut failed = vec![];
    for (key, name, [x, z], least) in NODES {
        for dir in [1., -1.] {
            let (c, land) = land(key, dir);
            // 땅과 이음은 두 방향이 함께 쓰는 선형의 것이다.
            let c = scenery(&c).course;
            let away = |d: &f64| (c.frame(*d).x - x).hypot(c.frame(*d).z - z);
            let near = (0..).map(|i| f64::from(i) * 10.).take_while(|d| *d < c.length).min_by(|p, q| away(p).total_cmp(&away(q))).unwrap();
            let (d, q) = cross_section(&c, x, z, near);
            let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
            let cells: Vec<(i32, i32)> = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))).collect();
            let ends = |p: &[[f64; 2]]| [p[0], p[p.len() - 1]];
            let own = |p: &[[f64; 2]]| ends(p)[0][0] < d && d < ends(p)[1][0];
            let mut joins = cells.iter().flat_map(|cell| land.joins(&c, *cell, near));
            // 지도의 마디에서 바깥으로 1.1 m까지 옮겨진다.
            let found = joins.find(|j| !j.merges && own(&j.points) && (join_offset(j, d) - q).abs() < 1.3);
            let Some(join) = found else {
                failed.push(format!("{name} {dir:+}: 이음이 없다 {:?}", land.why_cut(&c, x, z, near)));
                continue;
            };
            let gap = road_axes(&c, d, false).into_iter().map(|r| (r - join_offset(&join, d)).abs()).fold(f64::INFINITY, f64::min);
            let drawn = cells.iter().flat_map(|cell| land.background_tracks(*cell).into_iter().chain(land.siding_bridges(*cell)));
            let drawn: Vec<[f64; 2]> = drawn.flat_map(|t| [[t.x, t.z], [t.u, t.v]]).collect();
            let loose = ends(&join.points).map(|[d, x]| {
                let p = c.place(d, x * c.layout_sign(d), 0.);
                drawn.iter().map(|[x, z]| (p.x - x).hypot(p.z - z)).fold(f64::INFINITY, f64::min)
            });
            println!("{name} {dir:+}: 본선과 {gap:.2} m, 두 끝은 측선에서 {loose:.2?} m");
            if gap < least || loose.into_iter().any(|m| m > MEETS) {
                failed.push(format!("{name} {dir:+}: 본선과 {gap:.2} m, 두 끝은 측선에서 {loose:.2?} m"));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 금천구청의 하행 쪽 두 측선은 세 노선의 장면에서 모두 갈라지는 마디부터 본선에 붙는 분기기 앞까지 이어진다. 앞의 것은 남쪽 138 m에서
/// 갑자기 시작했고, 광명셔틀의 장면에서는 두 측선 모두 남쪽 끝이 본선에 닿지 않았다. 뒤의 것은 두 측선이 갈라진 31 m가 비었다.
#[test]
fn the_sidings_at_geumcheon_run_from_switch_to_switch() {
    use seoul_port::scene::yard_joins::join_offset;
    use seoul_port::seoul::trunk::scenery;
    const SIDINGS: [(&str, &[[f64; 2]]); 2] = [
        ("315014303", &[[-7512.4, 11962.9], [-7487., 12034.9], [-7470.9, 12079.3], [-7460.2, 12109.], [-7450.6, 12135.1], [-7426.2, 12202.1], [-7401.7, 12269.], [-7371.2, 12352.7], [-7360.8, 12381.1], [-7350.5, 12409.5], [-7340., 12443.7], [-7329.5, 12477.9], [-7319.1, 12512.]]),
        ("315014327", &[[-7450.6, 12135.1], [-7438.2, 12163.8], [-7432.1, 12178.1], [-7397.2, 12272.7], [-7368.1, 12351.6], [-7348.2, 12407.8], [-7337.7, 12441.8], [-7327.2, 12475.7], [-7321.8, 12499.9], [-7319.1, 12512.]]),
    ];
    /// 측선의 곡선은 지도의 마디를 이은 선에서 조금 벗어난다.
    const OFF: f64 = 0.6;
    let mut failed = vec![];
    for key in ["K1S", "K1D", "K1G"] {
        for dir in [1., -1.] {
            let (c, land) = land(key, dir);
            // 땅과 이음은 두 방향이 함께 쓰는 선형의 것이다.
            let c = scenery(&c).course;
            let st = c.stations.iter().find(|s| s.stop.code == "P144").unwrap().d;
            let cells = || (-32..=-28).flat_map(|i| (46..=51).map(move |j| (i, j)));
            let mut drawn: Vec<[f64; 4]> = cells().flat_map(|cell| land.background_tracks(cell)).map(|t| [t.x, t.z, t.u, t.v]).collect();
            for join in cells().flat_map(|cell| land.joins(&c, cell, st)) {
                let (first, last) = (join.points[0][0], join.points[join.points.len() - 1][0]);
                let steps = ((last - first) / 2.).ceil();
                let at = |k: f64| {
                    let d = first + (last - first) * k / steps;
                    let p = c.place(d, join_offset(&join, d) * c.layout_sign(d), 0.);
                    [p.x, p.z]
                };
                drawn.extend((0..).map(f64::from).take_while(|k| *k < steps).map(|k| [at(k)[0], at(k)[1], at(k + 1.)[0], at(k + 1.)[1]]));
            }
            let away = |x: f64, z: f64| {
                let off = |[a, b, u, v]: &[f64; 4]| {
                    let (dx, dz) = (u - a, v - b);
                    let t = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
                    (a + t * dx - x).hypot(b + t * dz - z)
                };
                drawn.iter().map(off).fold(f64::INFINITY, f64::min)
            };
            for (name, road) in SIDINGS {
                let (mut looked, mut bare) = (0, vec![]);
                for w in road.windows(2) {
                    let ([a, b], [u, v]) = (w[0], w[1]);
                    let steps = (u - a).hypot(v - b).ceil();
                    for k in (0..).map(f64::from).take_while(|k| *k < steps) {
                        let (x, z) = (a + (u - a) * k / steps, b + (v - b) * k / steps);
                        looked += 1;
                        if away(x, z) > OFF {
                            bare.push([x, z]);
                        }
                    }
                }
                println!("{key} {dir:+} {name}: {looked}곳 가운데 빈 곳 {}", bare.len());
                assert!(looked > 300, "{name}: 본 곳이 {looked}뿐이다");
                if let (Some(p), Some(q)) = (bare.first(), bare.last()) {
                    failed.push(format!("{key} {dir:+} {name}: 빈 곳 {}, {p:.1?}~{q:.1?}", bare.len()));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 신내기지의 세 인입선은 본선에서 갈라진다. 앞의 둘은 땅이 본선보다 2.5 m 낮아 이음이 빠지고, 두 선로가 갈림에서 40 m와 66 m쯤 떨어진 맨땅에서 끝났다.
/// 셋째는 승강장 옆에서 통째로 숨었다. 자리는 지도에서 갈라진 뒤의 마디다.
#[test]
fn the_depot_leads_at_sinnae_reach_the_main() {
    use seoul_port::scene::yard_joins::join_offset;
    use seoul_port::seoul::trunk::scenery;
    const LEADS: [(&str, [f64; 2]); 3] =
        [("378591432", [10980., -5250.]), ("837543067", [10977.7, -5248.9]), ("864037260", [11065.6, -5207.5])];
    /// 이음의 곡선은 지도의 마디를 이은 선에서 조금 벗어난다.
    const OFF: f64 = 0.6;
    const LEVEL: f64 = 0.3;
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (c, land) = land("K6", dir);
        // 땅과 이음은 두 방향이 함께 쓰는 선형의 것이다.
        let c = scenery(&c).course;
        for (name, [x, z]) in LEADS {
            let away = |d: &f64| (c.frame(*d).x - x).hypot(c.frame(*d).z - z);
            let near = (0..).map(|i| f64::from(i) * 10.).take_while(|d| *d < c.length).min_by(|p, q| away(p).total_cmp(&away(q))).unwrap();
            let (d, q) = cross_section(&c, x, z, near);
            let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
            let mut joins = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))).flat_map(|cell| land.joins(&c, cell, near));
            let last = |points: &[[f64; 2]]| points[points.len() - 1];
            let found = joins.find(|j| j.merges && j.points[0][0] < d && d < last(&j.points)[0] && (join_offset(j, d) - q).abs() < OFF);
            let Some(join) = found else {
                failed.push(format!("{name} {dir:+}: 이음이 없다"));
                continue;
            };
            // 본선에 붙는 끝은 측선에 이어지지 않는 쪽이다.
            let end = if join.meets[0] { last(&join.points) } else { join.points[0] };
            let gap = road_axes(&c, end[0], false).into_iter().map(|r| (r - end[1]).abs()).fold(f64::INFINITY, f64::min);
            println!("{name} {dir:+}: 끝에서 선로와 {gap:.3} m, 두 끝의 높이 차 {:.2?}", join.rise);
            if gap > 0.05 || join.rise.iter().any(|y| y.abs() > LEVEL) {
                failed.push(format!("{name} {dir:+}: 끝에서 선로와 {gap:.2} m, 높이 차 {:.2?}", join.rise));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 신내의 셋째 인입선(OSM 864037260)은 본선에서 갈라진 데부터 승강장 옆을 지나 기지까지 끊기지 않고, 거기 선 열차는 승강장 지붕의
/// 기둥에 닿지 않는다. 전에는 본선의 여유에 걸려 갈림에서 승강장 너머까지 비어 있었다.
#[test]
fn the_third_depot_lead_at_sinnae_passes_the_platform() {
    use seoul_port::scene::yard_joins::join_offset;
    use seoul_port::seoul::trunk::scenery;
    const LEAD: [[f64; 2]; 7] =
        [[11056., -5211.4], [11065.6, -5207.5], [11131.5, -5181.8], [11216.8, -5147.6], [11269.4, -5126.1], [11293.1, -5117.7], [11357.5, -5092.3]];
    /// 그린 선로는 지도의 마디를 이은 선에서 조금 벗어난다.
    const OFF: f64 = 0.6;
    /// 본선에서 기둥의 바깥 면까지(stations/sinnae.rs `open_side`)와 차체의 반너비.
    const PIER: f64 = 3.2;
    const BODY: f64 = 1.56;
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (c, land) = land("K6", dir);
        let c = scenery(&c).course;
        let st = c.stations.iter().find(|s| s.stop.code == "648").unwrap();
        let cells = || (43..=46).flat_map(|i| (-22..=-20).map(move |j| (i, j)));
        let mut drawn: Vec<[f64; 4]> = cells().flat_map(|cell| land.background_tracks(cell)).map(|t| [t.x, t.z, t.u, t.v]).collect();
        for join in cells().flat_map(|cell| land.joins(&c, cell, st.d)) {
            let (first, last) = (join.points[0][0], join.points[join.points.len() - 1][0]);
            let steps = ((last - first) / 2.).ceil();
            let at = |k: f64| {
                let d = first + (last - first) * k / steps;
                let p = c.place(d, join_offset(&join, d) * c.layout_sign(d), 0.);
                [p.x, p.z]
            };
            drawn.extend((0..).map(f64::from).take_while(|k| *k < steps).map(|k| [at(k)[0], at(k)[1], at(k + 1.)[0], at(k + 1.)[1]]));
        }
        let away = |x: f64, z: f64| {
            let off = |[a, b, u, v]: &[f64; 4]| {
                let (dx, dz) = (u - a, v - b);
                let t = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
                (a + t * dx - x).hypot(b + t * dz - z)
            };
            drawn.iter().map(off).fold(f64::INFINITY, f64::min)
        };
        let (mut looked, mut bare, mut room) = (0, vec![], f64::INFINITY);
        for w in LEAD.windows(2) {
            let ([a, b], [u, v]) = (w[0], w[1]);
            let steps = (u - a).hypot(v - b).ceil();
            for k in (0..).map(f64::from).take_while(|k| *k < steps) {
                let (x, z) = (a + (u - a) * k / steps, b + (v - b) * k / steps);
                looked += 1;
                if away(x, z) > OFF {
                    bare.push([x, z]);
                }
                let (d, q) = cross_section(&c, x, z, st.d);
                if (d - st.d).abs() < st.half {
                    room = room.min(q.abs() - PIER - BODY);
                }
            }
        }
        println!("{dir:+}: {looked}곳 가운데 빈 곳 {}, 차체와 기둥 사이 {room:.2} m", bare.len());
        assert!(looked > 300, "본 곳이 {looked}뿐이다");
        if let (Some(p), Some(q)) = (bare.first(), bare.last()) {
            failed.push(format!("{dir:+}: 빈 곳 {}, {p:.1?}~{q:.1?}", bare.len()));
        }
        // 0.3 m는 차체가 흔들리는 몫을 어림한 것이다.
        if room < 0.3 {
            failed.push(format!("{dir:+}: 차체와 기둥 사이 {room:.2} m"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 신내의 셋째 인입선의 전선은 승강장 옆에서도 받침 사이가 측선의 간격(50 m)을 넘지 않는다. 전에는 옆의 유치선들이 전주 설 자리를 막아
/// 정차점의 +5 m에서 +90 m까지 85 m가 비었다.
#[test]
fn the_wire_of_the_third_lead_at_sinnae_is_held() {
    /// 승강장 앞에서 동쪽 끝 너머까지의 마디.
    const LEAD: [[f64; 2]; 6] =
        [[11082.1, -5201.1], [11131.5, -5181.8], [11216.8, -5147.6], [11256.3, -5131.5], [11269.4, -5126.1], [11293.1, -5117.7]];
    const SPAN: f64 = 50.;
    let kit: Arc<Surfaces> = Surfaces::open();
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (c, land) = land("K6", dir);
        let mut grips: Vec<[f64; 3]> = vec![];
        for cell in (43..=46).flat_map(|i| (-22..=-20).map(move |j| (i, j))) {
            let b = Batch::new(&c, &kit, "");
            land.sidetracks(&b, cell);
            let model = b.finish();
            let hanger = |m: &Columns| (long(m[0]) - 0.055).abs() < 1e-4 && (long(m[1]) - 0.95).abs() < 1e-4 && (long(m[2]) - 0.055).abs() < 1e-4;
            grips.extend(placed(&model, Mat::STEEL).into_iter().filter(hanger).map(|m| m[3]));
            let tubes = |diameter: f64| {
                let round = move |m: &Columns| (long(m[0]) - diameter).abs() < 1e-4 && (long(m[2]) - diameter).abs() < 1e-4;
                placed(&model, Mat::BASE).into_iter().filter(round).collect::<Vec<_>>()
            };
            let bars = tubes(0.036);
            grips.extend(tubes(0.028).into_iter().filter_map(|bow| seated_bow(bow, &bars)));
        }
        // 인입선 위에 있는 받침까지, 처음 마디에서 잰 거리.
        let (mut held, mut run) = (vec![], 0.);
        for w in LEAD.windows(2) {
            let ([a, b], [u, v]) = (w[0], w[1]);
            let (dx, dz) = (u - a, v - b);
            let size = dx.hypot(dz);
            for [x, _, z] in &grips {
                let t = ((x - a) * dx + (z - b) * dz) / size;
                // 그린 선로는 이 마디들을 이은 선에서 조금 벗어난다. 가장 가까운 유치선은 1.4 m 옆이다.
                if (0. ..=size).contains(&t) && (((x - a) * dz - (z - b) * dx) / size).abs() < 0.6 {
                    held.push(run + t);
                }
            }
            run += size;
        }
        held.sort_by(f64::total_cmp);
        println!("{dir:+}: 받침 {held:.0?}, 마디 사이 {run:.0} m");
        let ends = [0.].into_iter().chain(held.iter().copied()).chain([run]).collect::<Vec<_>>();
        if let Some(w) = ends.windows(2).find(|w| w[1] - w[0] > SPAN) {
            failed.push(format!("{dir:+}: {:.0}~{:.0} m에 받침이 없다", w[0], w[1]));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 신호기와 선로 곁의 표지는 본선 옆에 그려지는 측선의 열차에 닿지 않는다. 두 선로 사이가 좁아 어디에 세워도 닿는 자리는 따로
/// 적는다. 측선의 자리는 기둥을 비키는 셈(off_tracks.rs)이 아니라 땅이 그리는 칸에서 바로 읽는다.
#[test]
fn signals_and_boards_keep_off_the_side_tracks_of_line_one() {
    use seoul_port::scene::lane_station::drawn_reach;
    use seoul_port::scene::rail_signals::models::layout::half;
    use seoul_port::scene::rail_signals::{Mount, places, plan_head};
    use seoul_port::scene::wayside::post_position;
    use seoul_port::scene::wayside_plan::{MarkerKind, WaysidePlan, WaysideSite};
    // 기둥을 옮길 만한 자리로 세려면 두 열차의 차체에서 이만큼은 더 비어야 한다.
    const SPARE: f64 = 0.1;
    let (mut wrong, mut count, mut near) = (vec![], 0, 0);
    for key in ["K1", "K1S"] {
        for dir in [1., -1.] {
            let (c, land) = land(key, dir);
            let mut posts: Vec<(f64, f64, f64, String)> = vec![];
            for site in &WaysidePlan::of(&c).sites {
                match site {
                    WaysideSite::Signal(h) if plan_head::applies(&c, h) => {
                        posts.extend(plan_head::place(&c, h, false).map(|p| (h.d, p.x, plan_head::SLIM, format!("신호 {:?} {}", h.role, h.reverse))));
                    }
                    WaysideSite::Marker(m) => {
                        let margin = if matches!(m.kind, MarkerKind::Metres { .. }) { 0.124 } else { 0.345 };
                        let d = m.post.unwrap_or(m.d);
                        posts.extend(post_position(&c, d, false, margin, 2.12, false).map(|x| (d, x, margin, format!("표지 {:?}", m.kind))));
                    }
                    _ => {}
                }
            }
            let yard = places::sites(&c, 0., c.length).into_iter().filter(|s| s.mount != Mount::Wall);
            posts.extend(yard.map(|s| (s.d, s.x, half(&s), format!("구내 {:?} {:?}", s.kind, s.mount))));
            for (d, x, half, what) in posts {
                let st = c.nearest(d);
                if c.tunnel(d) || (st.d - d).abs() < drawn_reach(&c, st, d - st.d) + 1.2 {
                    continue;
                }
                count += 1;
                let rail = c.frame(d).y;
                let body = c.line.train.width / 2. + half;
                let on = |x: f64, room: f64| {
                    let p = c.place(d, x * c.layout_sign(d), 0.);
                    land.siding_drawn([p.x, p.z], [rail - 4., rail + 4.], room)
                };
                near += usize::from(on(x, body + 1.));
                if !on(x, body) {
                    continue;
                }
                // 같은 두 선로 사이의 다른 자리.
                let roads = road_axes(&c, d, true);
                let same = |at: f64| roads.iter().all(|r| (r - x) * (r - at) > 0. && (r - at).abs() >= body + SPARE);
                let room = (-50..=50).map(|k| x + f64::from(k) * 0.02).any(|at| same(at) && !on(at, body + SPARE));
                let line = format!("{key} {dir:+} {} {:+.0} m {what}: {x:.2}", st.stop.name, d - st.d);
                if room { wrong.push(line) } else { println!("자리가 없음: {line}") }
            }
        }
    }
    println!("기둥 {count}개, 측선 가까이 {near}개");
    assert!(near > 0 && wrong.is_empty(), "{count} {near} {wrong:#?}");
}

/// 인천의 3번 선로는 따로 만든 모형이 그린다. 지도에도 있는 그 선로(OSM 317148744, 317148743)가 배경의 조각으로 한 벌 더 놓이지 않는다.
#[test]
fn the_third_road_at_incheon_is_drawn_once() {
    use seoul_port::scene::incheon_terminal::incheon_spur;
    /// 두 선로의 열차가 닿지 않는 사이(3.55 m)보다 조금 좁다. 유치선은 3.4 m에서 건넘선이 갈라진다.
    const APART: f64 = 3.;
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (c, land) = land("K1", dir);
        let st = c.stations.iter().find(|s| &*s.stop.name == "인천").unwrap().d;
        let mut looked = 0;
        for d in (-50..=50).map(|i| st + f64::from(i) * 5.) {
            let Some(q) = incheon_spur(&c, d) else { continue };
            let p = c.place(d, q * c.layout_sign(d), 0.);
            let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
            let tracks = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))).flat_map(|cell| land.background_tracks(cell));
            let off = |t: &SideTrack| {
                let (dx, dz) = (t.u - t.x, t.v - t.z);
                let k = (((p.x - t.x) * dx + (p.z - t.z) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
                (t.x + k * dx - p.x).hypot(t.z + k * dz - p.z)
            };
            looked += 1;
            if let Some(t) = tracks.min_by(|a, b| off(a).total_cmp(&off(b))).filter(|t| off(t) < APART) {
                let near = [(t.x + t.u) / 2., (t.z + t.v) / 2.];
                failed.push(format!("{dir:+} {:+.0} m: 배경 선로가 {:.2} m 옆 {near:.1?}", d - st, off(&t)));
            }
        }
        println!("{dir:+}: 3번 선로에서 본 곳 {looked}");
        assert!(looked > 50, "{dir:+}: 본 곳이 {looked}뿐이다");
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 그려진 측선에서 본선으로 가는 분기기의 가지도 그려진다. 곧은 쪽이 보이거나 두 측선이 모이는 마디라, 끝에서만 시작하던 이음이 찾지 못했다.
/// 가지가 갈라지는 마디와 그다음 마디다. 이음은 그 둘을 지나 어느 선로의 가운데에 붙는다. 그 사이의 칸이 측선으로 그려지면(안양,
/// 본선에서 3.7 m 넘게 떨어졌다) 이음은 둘째 마디에서 시작한다. 완행의 대피선으로 가는 이음은 열차가 달리는 자리를 지난다(평택).
#[test]
fn the_branches_from_the_sidings_to_the_mains_are_drawn() {
    use seoul_port::scene::yard_joins::{Join, join_offset, project};
    use seoul_port::seoul::map::l1::near_refuge;
    const BRANCHES: [(&str, &str, [[f64; 2]; 2]); 12] = [
        ("K1S", "금천구청 315014318", [[-7604.1, 11782.2], [-7607.3, 11765.6]]),
        ("K1S", "안양 584174650", [[-5124., 17878.9], [-5129.3, 17867.3]]),
        ("K1S", "의왕 493442101", [[-2536.7, 28003.], [-2527.3, 28016.9]]),
        ("K1S", "의왕 493442100", [[-2362.4, 28270.2], [-2372.5, 28256.8]]),
        ("K1S", "수원 495578248", [[1684.4, 32784.6], [1680.3, 32770.6]]),
        ("K1S", "수원 495578254", [[1879.4, 33103.9], [1871.4, 33090.6]]),
        ("K1S", "수원 495578240", [[2003.1, 33542.1], [2011.9, 33555.7]]),
        ("K1S", "수원 495578260", [[2307.7, 34091.2], [2316.1, 34105.2]]),
        ("K1S", "평택 624370837", [[9961.6, 64441.8], [9970.6, 64455.6]]),
        ("K1S", "천안 624334434", [[14860.6, 84046.5], [14862.5, 84058.8]]),
        ("K1", "광운대 425371625", [[7348., -6601.3], [7352.3, -6584.4]]),
        ("K1", "석계 425371618", [[7609.5, -5866.6], [7613.7, -5854.1]]),
    ];
    let mut failed = vec![];
    for (key, name, nodes) in BRANCHES {
        for dir in [1., -1.] {
            let (c, land) = land(key, dir);
            let [x, z] = nodes[0];
            let away = |d: &f64| (c.frame(*d).x - x).hypot(c.frame(*d).z - z);
            let near = (0..).map(|i| f64::from(i) * 10.).take_while(|d| *d < c.length).min_by(|p, q| away(p).total_cmp(&away(q))).unwrap();
            let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
            let cells: Vec<_> = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))).collect();
            let joins: Vec<_> = cells.iter().flat_map(|cell| land.joins(&c, *cell, near)).collect();
            let passes = |join: &Join, [x, z]: [f64; 2]| {
                let spot = project(&c, x, z, near);
                let road = near_refuge(&c, spot.d, spot.x).unwrap_or(spot.x);
                let [from, to] = [join.points[0][0], join.points[join.points.len() - 1][0]];
                (from - 0.3..=to + 0.3).contains(&spot.d) && (join_offset(join, spot.d) - road).abs() < 0.3
            };
            // 측선에 이어지는 끝이 이 마디인가.
            let starts = |join: &Join, [x, z]: [f64; 2]| {
                let [d, _] = if join.meets[0] { join.points[0] } else { join.points[join.points.len() - 1] };
                (project(&c, x, z, near).d - d).abs() < 0.3
            };
            let hit = |x: f64, z: f64, p: [f64; 2]| (x - p[0]).hypot(z - p[1]) < 0.3;
            let along = |t: &SideTrack, p: [f64; 2], q: [f64; 2]| hit(t.x, t.z, p) && hit(t.u, t.v, q);
            let laid = cells.iter().flat_map(|cell| land.background_tracks(*cell)).any(|t| along(&t, nodes[0], nodes[1]) || along(&t, nodes[1], nodes[0]));
            let on = |join: &&Join| passes(join, nodes[1]) && if laid { starts(join, nodes[1]) } else { passes(join, nodes[0]) };
            let Some(join) = joins.iter().find(on) else {
                failed.push(format!("{name} {dir:+}: 이음이 없다 {:?}", land.why_cut(&c, x, z, near)));
                continue;
            };
            // 본선에 붙는 끝은 측선에 이어지지 않는 쪽이다.
            let end = if join.meets[0] { join.points[join.points.len() - 1] } else { join.points[0] };
            let gap = road_axes(&c, end[0], false).into_iter().map(|r| (r - end[1]).abs()).fold(f64::INFINITY, f64::min);
            println!("{name} {dir:+}: 끝에서 선로와 {gap:.3} m, 두 끝의 높이 차 {:.2?}", join.rise);
            if !join.merges || gap > 0.05 {
                failed.push(format!("{name} {dir:+}: 끝에서 선로와 {gap:.2} m, 붙음 {}", join.merges));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 한쪽 끝에서만 찾아지거나 1호선이 아닌 선로에 붙는 건넘선 둘이 지도의 마디를 모두 지난다. 의정부 남쪽의 것은 북쪽 분기기에서 본선에 더
/// 가까운 가지가 뽑혀 67 m가 비었고, 광운대 남쪽의 것은 망우선에 붙어 1호선까지 오지 않으므로 38 m가 비었다.
#[test]
fn the_crossovers_that_miss_the_mains_are_drawn() {
    use seoul_port::scene::other_lines::{axis, line_code, other_roads, rise};
    use seoul_port::seoul::trunk::scenery;
    const UIJEONGBU: &[[f64; 2]] = &[[6055.6, -18652.], [6057., -18638.9], [6058.4, -18625.7], [6059., -18612.6], [6060.2, -18598.8], [6061.3, -18585.]];
    /// 마지막 마디는 망우선 위다.
    const GWANGUN: &[[f64; 2]] = &[[7751., -5492.], [7752.8, -5482.1], [7754.3, -5476.5], [7757.9, -5465.6], [7761.5, -5454.6]];
    let mut failed = vec![];
    for key in ["K1", "K1S"] {
        for dir in [1., -1.] {
            let (c, land) = land(key, dir);
            // 땅과 이음은 두 방향이 함께 쓰는 선형의 것이다.
            let c = scenery(&c).course;
            for (name, code, nodes, mangu) in [("의정부 455657960", "110", UIJEONGBU, false), ("광운대 425371596", "119", GWANGUN, true)] {
                let near = c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
                let [x, z] = nodes[0];
                let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
                let cells = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j)));
                let joins: Vec<_> = cells.flat_map(|cell| land.joins(&c, cell, near)).collect();
                let away = |[d, q]: [f64; 2], [x, z]: [f64; 2]| {
                    let p = c.place(d, q * c.layout_sign(d), 0.);
                    (p.x - x).hypot(p.z - z)
                };
                // 망우선에 붙는 끝은 앱의 선로에 맞추므로 따로 본다.
                let mapped = if mangu { &nodes[..nodes.len() - 1] } else { nodes };
                let Some(join) = joins.iter().find(|join| mapped.iter().all(|node| join.points.iter().any(|p| away(*p, *node) < 0.3))) else {
                    failed.push(format!("{key} {dir:+} {name}: 이음이 없다 {:?}", land.why_cut(&c, x, z, near)));
                    continue;
                };
                if !mangu {
                    println!("{key} {dir:+} {name}: 두 끝의 높이 차 {:.2?}", join.rise);
                    if join.merges || join.meets != [true; 2] {
                        failed.push(format!("{key} {dir:+} {name}: 측선에 이어지지 않는다 {:?}", join.meets));
                    }
                    continue;
                }
                let end = if join.meets[0] { join.points[join.points.len() - 1] } else { join.points[0] };
                let road = other_roads(&c).find(|(i, [a, z])| line_code(&c, *i) == Some("KfG") && (*a..=*z).contains(&end[0]));
                let Some((i, _)) = road else {
                    failed.push(format!("{key} {dir:+} {name}: 망우선이 없다"));
                    continue;
                };
                let (gap, step, off) = ((axis(&c, i, end[0]) - end[1]).abs(), rise(&c, i, end[0]).abs(), away(end, nodes[nodes.len() - 1]));
                println!("{key} {dir:+} {name}: 망우선에서 옆으로 {gap:.3} m, 위아래로 {step:.3} m, 지도의 마디에서 {off:.2} m");
                if !join.merges || gap > 0.05 || step > 0.05 || off > 0.6 {
                    failed.push(format!("{key} {dir:+} {name}: 망우선에서 옆 {gap:.2} m, 위아래 {step:.2} m, 지도에서 {off:.2} m, 붙음 {}", join.merges));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 노선의 거리 가운데 땅의 점 `x`, `z`에 가장 가까운 것. 10 m마다 본다.
fn passing(c: &Course, [x, z]: [f64; 2]) -> f64 {
    let away = |d: &f64| (c.frame(*d).x - x).hypot(c.frame(*d).z - z);
    (0..).map(|i| f64::from(i) * 10.).take_while(|d| *d < c.length).min_by(|p, q| away(p).total_cmp(&away(q))).unwrap()
}
/// 노선 `o`의 두 본선을 잇는 건넘선이 지도의 마디 `nodes`를 지나 그려지는가. 앞의 마디가 하행 위, 뒤의 것이 상행 위다. 두 끝은 본선에
/// 올라타고, 그 사이 어디에나 두 레일과 침목이 있으며, 침목은 두 본선의 것과 겹치지 않는다. 장면 `c`의 토막 가운데 건넘선이 지나는
/// 것만 짓는다. 찾은 흠과, 레일을 본 곳의 수를 낸다. `paired`면 거기서 X로 엇갈리는 짝이 하나 더 있어야 하고(가위 모양), 두 건넘선의 레일
/// 머리와 침목도 서로 겹치지 않아야 한다.
fn crossover_faults(kit: &Arc<Surfaces>, c: &Arc<Course>, o: &Arc<Course>, nodes: &[[f64; 2]], paired: bool, tag: &str) -> (Vec<String>, usize) {
    use super::clearance::Stretch;
    use seoul_port::geom::Matrix4;
    use seoul_port::scene::way::track_section;
    use seoul_port::scene::yard_joins::{Join, crosses_mains, join_offset, joins_between};
    /// 앱이 선로를 짓는 토막의 길이.
    const SECTION: f64 = 60.;
    /// 텅레일과 겹친 레일은 머리의 가운데가 옮겨 읽히므로, 머리의 단면이 제자리에서 이만큼 안을 덮는지 본다.
    const SLACK: f64 = 0.03;
    /// 침목의 반길이.
    const TIE: f64 = 1.235;
    /// 이보다 벌어진 데에는 분기기의 레일이 겹치지 않는다.
    const APART: f64 = 1.8;
    /// 뒤에 놓인 건넘선의 레일이 앞의 것과 만나 끊긴 데. 두 레일의 가운데가 0.112 m 안이면 0.25 m의 눈금으로 끊는다.
    const CUT: f64 = 0.15;
    /// 토막의 끝이 두 노선의 거리에서 어긋나는 것보다 넉넉하다.
    const SKEW: f64 = 5.;
    let mut bad = vec![];
    let centre = nodes[nodes.len() / 2];
    let near = passing(o, centre);
    let spots: Vec<_> = nodes.iter().map(|[x, z]| cross_section(o, *x, *z, near)).collect();
    let middle = cross_section(o, centre[0], centre[1], near).0;
    let joins = joins_between(o, middle - 0.5, middle + 0.5);
    let found: Vec<_> = joins.iter().filter(|j| crosses_mains(j)).collect();
    // 짝에서는 지도의 마디를 모두 지나는 것이 이 건넘선이다.
    let passes = |j: &Join| spots.iter().all(|(d, q)| (join_offset(j, *d) - q).abs() < 1.);
    let (own, others): (Vec<&Join>, Vec<&Join>) = found.iter().copied().partition(|j| !paired || passes(j));
    let ([join], [mate]) = (&own[..], if paired { &others[..] } else { &own[..] }) else {
        return (vec![format!("{tag}: 건넘선이 {}개다", found.len())], 0);
    };
    let mate = paired.then_some(*mate);
    let [first, last] = [join.points[0], join.points[join.points.len() - 1]];
    let far = |d: f64| gap_at(o, d);
    // 어느 본선 위의 끝인지는 노선이 가는 쪽에 따라 다르다.
    let on_main = |[d, x]: [f64; 2]| x.abs().min((x - far(d)).abs());
    let (ends, step) = ([on_main(first), on_main(last)], o.beside(first[0]).abs().max(o.beside(last[0]).abs()));
    let joined = (first[1].abs() < 0.01) != (last[1].abs() < 0.01);
    let off = spots.iter().map(|(d, q)| (join_offset(join, *d) - q).abs()).fold(0., f64::max);
    println!("{tag}: {:+.1}~{:+.1} m, 두 끝에서 본선까지 {ends:.3?}, 두 본선의 높이 차 {step:.2} m, 지도의 마디에서 {off:.2} m", first[0] - near, last[0] - near);
    if !joined || ends[0] > 0.01 || ends[1] > 0.01 || step > 0.05 || off > 0.5 {
        bad.push(format!("{tag}: 끝 {ends:.3?}, 두 본선을 이음 {joined}, 높이 차 {step:.2}, 지도에서 {off:.2}"));
    }
    // 건넘선의 레일을 1 m마다 이 장면의 단면에서 찾는다.
    let own_near = passing(c, centre);
    let places = (1..(last[0] - first[0]) as i32).map(|k| first[0] + f64::from(k));
    let cut = |d: f64, x: f64| mate.is_some_and(|m| [-0.751, 0.751].iter().any(|g| (join_offset(m, d) + g - x).abs() < CUT));
    let rails: Vec<_> = places
        .flat_map(|d| [-0.751, 0.751].map(|g| (d, join_offset(join, d) + g)))
        .filter(|(d, x)| !cut(*d, *x))
        .map(|(d, x)| (d, o.place(d, x * o.layout_sign(d), 0.)))
        .map(|(d, p)| (d, cross_section(c, p.x, p.z, own_near)))
        // 경의중앙선의 장면에서는 두 노선의 레일 높이가 다를 수 있다.
        .map(|(d, (u, x))| (d, (u, x, o.frame(d).y - c.frame(u).y)))
        .collect();
    let (lo, hi) = rails.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), (_, (u, ..))| (lo.min(*u), hi.max(*u)));
    let (mut seen, mut twice) = (0, 0);
    // 옆 노선은 토막의 끝을 제 거리로 옮겨 나눈다. 두 선로가 비스듬하면 `c`의 거리로 고른 토막에는 끝 가까이의 레일이 없다.
    let edge = |u: f64| {
        let p = c.frame(u);
        cross_section(o, p.x, p.z, middle).0
    };
    for i in ((lo - SKEW).max(0.) / SECTION) as usize..=((hi + SKEW) / SECTION) as usize {
        let (a, z) = (i as f64 * SECTION, (i + 1) as f64 * SECTION);
        let model = track_section(c, kit, a, z).model;
        let built = Stretch::new(&model, c, a, z);
        let (from, to) = (edge(a).min(edge(z)), edge(a).max(edge(z)));
        for (d, (u, x, up)) in rails.iter().filter(|(d, _)| (from + 0.5..to - 0.5).contains(d)) {
            seen += 1;
            let level = |y: f64| (y - up).abs() < 0.35;
            let heads = built.across(*u, |m| m == Mat::CHROME);
            let head = heads.iter().any(|[p, q]| p[0] - SLACK < *x && q[0] + SLACK > *x && level(p[1]));
            // 레일의 윗면이 한 자리에 둘이면 두 번 그린 것이다.
            let tops = heads.iter().filter(|[p, q]| p[0] < *x && q[0] > *x && level(p[1])).count();
            let q = join_offset(join, *d);
            twice += usize::from(tops > 1 && q.abs().min((q - far(*d)).abs()) > APART);
            // 침목은 0.625 m마다 있다.
            let tie = (-4..=4).any(|k| built.across(u + f64::from(k) / 10., |m| m == Mat::SLEEPER).iter().any(|[p, q]| p[0] - 0.15 < *x && q[0] + 0.15 > *x && level(p[1] + 0.2)));
            if !head || !tie {
                bad.push(format!("{tag} {:+.1} m: 레일 {x:+.2}{}{}", d - near, if head { "" } else { " 없음" }, if tie { "" } else { ", 침목 없음" }));
            }
        }
        // 엇갈리는 데에서는 두 본선 사이의 어느 두 레일도 맞닿지 않는다. 두 본선의 레일 가까이는 분기기라 뺀다.
        if mate.is_some() {
            const INSIDE: f64 = 1.2;
            for d in (0..((last[0] - first[0]) * 4.) as i32).map(|k| first[0] + f64::from(k) / 4.) {
                let [(u, p), (_, q)] = [0., far(d)].map(|x| {
                    let at = o.place(d, x * o.layout_sign(d), 0.);
                    cross_section(c, at.x, at.z, own_near)
                });
                if !(a + 0.5..z - 0.5).contains(&u) {
                    continue;
                }
                let up = o.frame(d).y - c.frame(u).y;
                let between = |x: f64| x > p.min(q) + INSIDE && x < p.max(q) - INSIDE;
                for [lo, hi, top] in built.rail_heads(u) {
                    if between((lo + hi) / 2.) && (top - up).abs() < 0.35 && hi - lo > 0.09 {
                        bad.push(format!("{tag} {:+.2} m: 맞닿은 레일의 너비 {:.3} m", d - near, hi - lo));
                    }
                }
            }
        }
        // 건넘선의 침목마다 그 노선의 거리와 옆 자리, 길이의 반.
        let mut ties: Vec<[f64; 3]> = vec![];
        for draw in model.draws.iter().filter(|d| d.material == Mat::SLEEPER) {
            for at in &draw.instances {
                let e = Matrix4::new().multiply_matrices(model.world(draw.node), at.matrix()).elements;
                let (d, q) = cross_section(o, e[12], e[14], middle);
                if d > first[0] && d < last[0] && (o.frame(d).y - e[13]).abs() < 0.5 {
                    ties.push([d, q, e[0].hypot(e[1]).hypot(e[2]) / 2.]);
                }
            }
        }
        // 두 건넘선의 침목은 서로도 겹치지 않는다.
        if mate.is_some() {
            let loose: Vec<_> = ties.iter().filter(|[d, q, _]| [0., far(*d)].iter().all(|road| (road - q).abs() >= 0.3) && q * far(*d) > 0. && q.abs() < far(*d).abs()).collect();
            for (i, [d, q, half]) in loose.iter().enumerate() {
                let over = loose[..i].iter().filter(|t| (t[0] - d).abs() < 0.1).map(|t| t[2] + half - (t[1] - q).abs()).fold(0., f64::max);
                if over > 0.02 {
                    bad.push(format!("{tag} {:+.1} m: 두 건넘선의 침목이 {over:.2} m 겹침", d - near));
                }
            }
        }
        for [d, q, half] in &ties {
            let on_main = [0., far(*d)].iter().any(|road| (road - q).abs() < 0.3);
            if on_main || (q - join_offset(join, *d)).abs() > TIE {
                continue;
            }
            for main in [0., far(*d)] {
                let over = half + TIE - (q - main).abs();
                if over > 0.02 {
                    bad.push(format!("{tag} {:+.1} m: 침목이 {main:.1} m의 본선에 {over:.2} m 겹침", d - near));
                }
            }
        }
    }
    // 단면이 세모꼴의 모서리를 바로 지나면 한 윗면도 둘로 읽힐 수 있다.
    if twice > 2 {
        bad.push(format!("{tag}: 레일이 두 벌인 데 {twice}곳"));
    }
    println!("{tag}: 레일 {seen}곳");
    (bad, seen)
}

/// 상봉 앞에서 경춘선의 상행과 하행을 잇는 건넘선이 지도의 자리에 그려진다. 두 본선이 8~13 m 떨어져 그 사이의 조각이 모두 본선의 여유에
/// 걸려 숨으므로, 자갈만 있고 선로가 없었다. 두 끝은 본선에 올라타고, 그 사이 어디에나 두 레일과 침목이 있으며, 침목은 두 본선의 것과
/// 겹치지 않는다. 경의중앙선의 장면에서도 같다.
#[test]
fn the_crossover_before_sangbong_joins_both_mains() {
    use seoul_port::scene::other_lines::lines_beside;
    use seoul_port::seoul::trunk::scenery;
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let mut bad = vec![];
    // 두 끝이 모두 건넘선의 마디를 이은 선에서 0.6 m 안인 조각.
    let on = |x: f64, z: f64| {
        SANGBONG.windows(2).any(|w| {
            let ([a, b], [u, v]) = (w[0], w[1]);
            let (dx, dz) = (u - a, v - b);
            let k = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
            (a + k * dx - x).hypot(b + k * dz - z) < 0.6
        })
    };
    for (key, dir) in [("Kf", 1.), ("Kf", -1.), ("Kc", 1.), ("Kc", -1.)] {
        let (c, land) = land(key, dir);
        // 땅이 그 조각을 배경의 측선으로 남기면 두 본선 사이에 끊긴 동강이 된다.
        let cells = (36..=38).flat_map(|i| (-15..=-13).map(move |j| (i, j)));
        let left = cells.flat_map(|cell| land.background_tracks(cell)).filter(|t| on(t.x, t.z) && on(t.u, t.v)).count();
        if left > 0 {
            bad.push(format!("{key} {dir:+}: 땅이 그 위에 측선 {left}칸을 그린다"));
        }
        let map = scenery(&c).course;
        let o = if key == "Kf" { map } else { lines_beside(&map).iter().find(|o| o.line.code == "Kf").expect("경춘선이 없다").clone() };
        let (faults, seen) = crossover_faults(&kit, &c, &o, &SANGBONG, false, &format!("{key} {dir:+}"));
        bad.extend(faults);
        if seen < 200 {
            bad.push(format!("{key} {dir:+}: 레일을 {seen}곳만 보았다"));
        }
    }
    assert!(bad.is_empty(), "{}곳 {bad:#?}", bad.len());
}
/// 상봉 앞의 건넘선에서 지도의 마디. 앞의 것이 하행 위, 뒤의 것이 상행 위다.
const SANGBONG: [[f64; 2]; 6] = [[9342.7, -3401.], [9362.7, -3406.1], [9396., -3412.9], [9423., -3419.4], [9442.8, -3424.7], [9452.4, -3427.4]];

/// 땅 위의 두 본선을 홀로 잇는 건넘선은 규칙이 지도에서 저절로 골라 그린다. 여기 적은 자리가 모두 그려지고, 적지 않은 자리에는 나오지
/// 않는다. 두 본선은 4~6 m 떨어져 있다. 같은 두 본선을 달리는 다른 계통의 장면에서도 줄기가 똑같이 그린다.
/// 공항철도의 계양, 검암, 영종은 따로 만든 모형(tunnel_links.rs)이 그리므로 규칙이 고르지 않는다. 고르면 적지 않은 건넘선으로 드러난다.
/// 상록수의 둘은 X로 엇갈리는 짝이라(가위 모양) 함께 그려지고, 서로의 레일과 침목도 비킨다.
/// 이름 뒤의 수는 하행의 정차점에서 하행 쪽 끝까지 어림한 거리(m)다.
#[test]
fn the_lone_crossovers_join_both_mains() {
    use seoul_port::scene::yard_joins::{crosses_mains, joins_between};
    use seoul_port::seoul::trunk::{beside_view, scenery};
    #[rustfmt::skip]
    const SITES: [(&str, &str, &[[f64; 2]]); 29] = [
        ("K1", "양주 -2615", &[[6338.8, -25456.6], [6341.4, -25440.9], [6344., -25425.2], [6346.6, -25409.4], [6349.2, -25393.7]]),
        ("K1", "양주 -1673", &[[6444.1, -24530.1], [6445.1, -24546.4], [6446., -24562.7], [6447., -24579.], [6447.9, -24595.4]]),
        ("K1", "동두천 +159", &[[6832., -39875.6], [6833.1, -39860.1], [6834.2, -39844.6], [6835.3, -39829.], [6836.4, -39813.5]]),
        ("Kc", "신원 -359", &[[34773., 4256.], [34764.3, 4245.6], [34755.7, 4235.2], [34747., 4224.8]]),
        ("Kc", "운길산 -483", &[[28996.3, 1050.9], [29008.3, 1058.6], [29020.4, 1066.4], [29032.5, 1074.2], [29044.6, 1082.]]),
        ("Kc", "아신 -472", &[[40773., 5664.6], [40756.6, 5661.5], [40740.2, 5658.4], [40723.8, 5655.3], [40707.4, 5652.2]]),
        ("Kc", "팔당 +396", &[[23906.8, 2319.7], [23893., 2313.], [23879.2, 2306.3], [23865.5, 2299.7], [23851.7, 2293.], [23837.9, 2286.3]]),
        ("Kc", "팔당 -845", &[[23110.3, 1415.1], [23116., 1429.3], [23121.8, 1443.5], [23127.6, 1457.8], [23133.4, 1472.], [23139.2, 1486.2]]),
        ("Kc", "월롱 +566", &[[-16591.2, -24933.9], [-16586.9, -24949.6], [-16582.5, -24965.3], [-16578.1, -24981.], [-16573.7, -24996.7]]),
        ("Kc", "운정 -564", &[[-18487.1, -18131.6], [-18492.6, -18118.8], [-18495.2, -18113.3], [-18500., -18103.8], [-18504.7, -18094.4], [-18507.2, -18089.3], [-18513.2, -18074.7]]),
        ("Kc", "운정 +375", &[[-18802.7, -17246.9], [-18799.1, -17258.8], [-18795.5, -17270.7], [-18792., -17286.8], [-18788.2, -17298.6], [-18784.5, -17310.4]]),
        ("Kc", "일산 +551", &[[-17910.9, -12622.4], [-17897.4, -12614.2], [-17883.9, -12606.], [-17870.5, -12597.8], [-17857., -12589.6], [-17843.5, -12581.4]]),
        ("Kc", "일산 +726", &[[-17756.8, -12540.4], [-17770.2, -12546.5], [-17783.7, -12552.5], [-17797.2, -12558.5], [-17810.6, -12564.6], [-17824.1, -12570.6]]),
        ("Kc", "양정 +280", &[[19283.9, -3906.3], [19288.5, -3891.9], [19293.1, -3877.4], [19297.7, -3862.9], [19302.4, -3848.5]]),
        ("Kc", "양정 -432", &[[18958., -4536.], [18948.4, -4548.6], [18938.9, -4561.3], [18929.4, -4574.], [18919.8, -4586.7]]),
        ("Kc", "백마 -442", &[[-16371.7, -10566.8], [-16377., -10575.8], [-16382.3, -10584.9], [-16389.6, -10597.7], [-16396.9, -10610.5]]),
        ("Kc", "백마 +342", &[[-16043.5, -9854.9], [-16037.7, -9840.4], [-16031.9, -9825.9], [-16026.1, -9811.4], [-16020.3, -9796.9], [-16014.4, -9782.4]]),
        ("Kc", "대곡 -678", &[[-15114.3, -7860.9], [-15121.7, -7874.8], [-15129.1, -7888.7], [-15136.5, -7902.7], [-15143.9, -7916.6], [-15151.4, -7930.5]]),
        ("Kf", "가평 -422", &[[46764.2, -27323.8], [46777.3, -27333.], [46790.5, -27342.1], [46803.6, -27351.2], [46816.7, -27360.4]]),
        ("Kf", "대성리 -319", &[[35435.1, -12768.1], [35433.2, -12750.9], [35431.3, -12733.6], [35429.4, -12716.4]]),
        ("Kf", "퇴계원 -455", &[[14207.2, -8967.8], [14222.1, -8972.3], [14237.1, -8976.9], [14252., -8981.4], [14267., -8985.9]]),
        ("Kf", "김유정 +383", &[[65364.9, -28287.6], [65357.7, -28279.8], [65350.5, -28272.1], [65344.4, -28264.7], [65338.2, -28257.4], [65329.4, -28248.], [65320.6, -28238.5]]),
        ("K4", "상록수 -407", &[[-9525.2, 29243.3], [-9537.3, 29240.9], [-9549.5, 29238.6], [-9562.3, 29236.1], [-9575.2, 29233.7]]),
        ("K4", "상록수 -356", &[[-9575.9, 29238.7], [-9562.7, 29238.7], [-9549.5, 29238.6], [-9537.1, 29238.6], [-9524.7, 29238.5]]),
        ("Kd", "야목 +185", &[[-8509.2, 33664.2], [-8517.3, 33655.8], [-8525.5, 33647.5], [-8534.6, 33638.1], [-8543.6, 33628.8]]),
        ("Kd", "야목 -348", &[[-8099., 34005.3], [-8086.1, 34013.9], [-8073.1, 34022.5], [-8060.1, 34031.1]]),
        ("Ke", "운서 -157", &[[-42726.5, 7988.], [-42734.2, 7998.], [-42742., 8007.9], [-42749.8, 8017.9]]),
        ("Kh", "부발 +404", &[[45667.4, 33776.5], [45684.3, 33772.], [45701.3, 33767.4], [45718.2, 33762.8]]),
        ("Kh", "부발 -365", &[[44945.6, 34041.6], [44960.5, 34037.6], [44975.3, 34033.6], [44990.1, 34029.6], [45004.9, 34025.5]]),
    ];
    /// 가위 모양을 이루는 것.
    const PAIRED: [&str; 2] = ["상록수 -407", "상록수 -356"];
    // 장면의 노선, 건넘선이 놓이는 줄기, 그 가운데 이 열차가 지나는 역.
    const SCENES: [(&str, &str, &[&str]); 11] = [
        ("K4", "K4", &["상록수"]),
        ("K1", "K1", &["양주", "동두천"]),
        ("K1S", "K1", &["양주", "동두천"]),
        ("Kc", "Kc", &["신원", "운길산", "아신", "팔당", "월롱", "운정", "일산", "양정", "백마", "대곡"]),
        ("KcS", "Kc", &["월롱", "운정", "일산", "백마", "대곡"]),
        ("Ki", "Kc", &["일산", "백마", "대곡"]),
        ("Kf", "Kf", &["가평", "대성리", "퇴계원", "김유정"]),
        ("KfG", "Kf", &["가평", "대성리", "퇴계원", "김유정"]),
        ("Kd", "Kd", &["야목"]),
        ("Ke", "Ke", &["운서"]),
        ("Kh", "Kh", &["부발"]),
    ];
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let mut bad = vec![];
    // 상행의 토막은 제 선형에서 지어지기도 하므로 두 방향을 모두 본다.
    for ((key, line, stops), dir) in SCENES.into_iter().flat_map(|scene| [(scene, 1.), (scene, -1.)]) {
        let (c, land) = land(key, dir);
        let own = scenery(&c).course;
        let sites: Vec<_> = SITES.iter().filter(|site| site.0 == line && stops.iter().any(|stop| site.1.split(' ').next() == Some(*stop))).collect();
        assert!(!sites.is_empty(), "{key}");
        for (_, name, nodes) in &sites {
            let tag = format!("{key} {dir:+} {name}");
            // 줄기를 함께 달리는 계통에서는 이음이 줄기의 선형에 있다.
            let mut o = own.clone();
            while o.line.code != line {
                let near = passing(&o, nodes[nodes.len() / 2]);
                o = beside_view(&o, near).unwrap_or_else(|| panic!("{tag}: 줄기 {line}을 따르지 않는다")).0.clone();
            }
            let (faults, seen) = crossover_faults(&kit, &c, &o, nodes, PAIRED.contains(name), &tag);
            if !faults.is_empty() {
                let near = passing(&o, nodes[0]);
                println!("{tag}: 첫 마디 {:?}, 끝 마디 {:?}", land.why_cut(&o, nodes[0][0], nodes[0][1], near), land.why_cut(&o, nodes[nodes.len() - 1][0], nodes[nodes.len() - 1][1], near));
            }
            bad.extend(faults);
            let long = nodes.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum::<f64>();
            // 1 m마다 두 레일을 보고, 토막의 경계에 걸린 데만 빠진다.
            if (seen as f64) < 2. * long {
                bad.push(format!("{tag}: 레일을 {seen}곳만 보았다"));
            }
            // 땅이 그리는 측선이 건넘선 위에 한 벌 더 놓이지 않는다.
            let [x, z] = nodes[nodes.len() / 2];
            let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
            let on = |t: &SideTrack| nodes.windows(2).any(|w| ((w[0][0] + w[1][0] - t.x - t.u) / 2.).hypot((w[0][1] + w[1][1] - t.z - t.v) / 2.) < 1.);
            let drawn = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))).flat_map(|cell| land.background_tracks(cell)).filter(on).count();
            if drawn > 0 {
                bad.push(format!("{tag}: 땅이 그 위에 측선 {drawn}칸을 그린다"));
            }
        }
        // 적지 않은 건넘선은 줄기인 노선의 장면에서 센다.
        if key != line {
            continue;
        }
        let o = own;
        // 1호선은 창동까지만 저절로 고른다. 그 남쪽에는 이런 이음이 나올 수 없다.
        let end = if key == "K1" { o.stations.iter().find(|s| s.stop.code == "117").unwrap().d } else { o.length };
        let known: Vec<_> = sites.iter().map(|site| site.2[0]).chain((key == "Kf").then_some(SANGBONG[0])).collect();
        for join in joins_between(&o, 0., end).iter().filter(|j| crosses_mains(j)) {
            let [p, q] = [join.points[0], join.points[join.points.len() - 1]].map(|[d, x]| o.place(d, x * o.layout_sign(d), 0.));
            // 이음은 지도의 마디보다 10 m 앞에서 시작한다.
            if !known.iter().any(|[x, z]| (p.x - x).hypot(p.z - z).min((q.x - x).hypot(q.z - z)) < 13.) {
                let st = o.nearest(join.points[0][0]);
                bad.push(format!("{key} {dir:+}: 적지 않은 건넘선 {} {:+.0} m, [{:.1}, {:.1}]", st.stop.name, (join.points[0][0] - st.d) * o.dir, p.x, p.z));
            }
        }
    }
    assert!(bad.is_empty(), "{}곳 {bad:#?}", bad.len());
}

/// 땅 위의 건넘선의 두 분기기는 같은 본선의 다음 분기기와 겹치지 않는다. 역의 대피선은 지도의 마디보다 앞에서 휘기 시작하므로, 등을
/// 맞댄 둘(양주, 일산, 퇴계원, 김유정)은 그려지는 텅레일의 끝부터 크로싱까지로 잰다. 가까운 이웃이 없으면 재지 못한 것이다.
#[test]
fn the_lone_crossovers_keep_off_the_next_turnout() {
    use seoul_port::scene::turnout::{TIP, turnout_spans};
    use seoul_port::scene::yard_joins::{Join, crosses_mains, join_offset, joins_between};
    use seoul_port::seoul::trunk::scenery;
    /// 텅레일 끝의 전철기와 간이 놓일 자리. 추정.
    const LEAST: f64 = 2.;
    const NEAR: f64 = 30.;
    /// 크로싱에서 두 선로 사이.
    const CROSSING: f64 = 1.5;
    let mut bad = vec![];
    for (key, dir) in [("K1", 1.), ("K1", -1.), ("K4", 1.), ("K4", -1.), ("Kc", 1.), ("Kc", -1.), ("Kf", 1.), ("Kf", -1.)] {
        let (c, _land) = land(key, dir);
        let o = scenery(&c).course;
        let end = if key == "K1" { o.stations.iter().find(|s| s.stop.code == "117").unwrap().d } else { o.length };
        let joins = joins_between(&o, 0., end);
        // 이음의 두 끝 가운데 본선에 붙은 것마다, 반대 선로인지와 텅레일 끝부터 크로싱까지.
        let spans = |j: &Join| {
            let mut out: Vec<(bool, [f64; 2])> = vec![];
            for (k, way) in [(0, 1.), (j.points.len() - 1, -1.)] {
                let [from, x] = j.points[k];
                let Some(opposite) = [false, true].into_iter().find(|up| (x - if *up { gap_at(&o, from) } else { 0. }).abs() < 0.05) else { continue };
                let main = |d: f64| if opposite { gap_at(&o, d) } else { 0. };
                let parts = |by: f64| (0..240).map(|i| from + way * f64::from(i) / 4.).find(|d| (join_offset(j, *d) - main(*d)).abs() > by);
                let (Some(tip), Some(crossing)) = (parts(TIP), parts(CROSSING)) else { continue };
                out.push((opposite, [tip.min(crossing), tip.max(crossing)]));
            }
            out
        };
        let stations = [false, true].map(|opposite| turnout_spans(&o, opposite));
        let mut near = 0;
        for (i, join) in joins.iter().enumerate().filter(|(_, j)| crosses_mains(j)) {
            let st = o.nearest(join.points[0][0]);
            // 상봉의 것은 규칙이 고르지 않고 따로 적었다.
            if st.stop.name == "상봉" {
                continue;
            }
            let tag = format!("{key} {dir:+} {} {:+.0} m", st.stop.name, (join.points[0][0] - st.d) * o.dir);
            let others: Vec<_> = joins.iter().enumerate().filter(|(k, _)| *k != i).flat_map(|(_, j)| spans(j)).collect();
            let own = spans(join);
            if own.len() != 2 {
                bad.push(format!("{tag}: 본선에 붙은 끝이 {}개다", own.len()));
            }
            for (opposite, [a, z]) in own {
                let there = others.iter().filter(|other| other.0 == opposite).map(|other| other.1).chain(stations[usize::from(opposite)].iter().copied());
                let least = there.map(|[p, q]| (p - z).max(a - q)).fold(f64::INFINITY, f64::min);
                if least < NEAR {
                    near += 1;
                    println!("{tag} {}: 다음 분기기까지 {least:.1} m", if opposite { "반대 선로" } else { "내 선로" });
                }
                if least < LEAST {
                    bad.push(format!("{tag} {}: 다음 분기기까지 {least:.1} m", if opposite { "반대 선로" } else { "내 선로" }));
                }
            }
        }
        if near == 0 {
            bad.push(format!("{key} {dir:+}: 가까운 분기기를 하나도 재지 못했다"));
        }
    }
    assert!(bad.is_empty(), "{}곳 {bad:#?}", bad.len());
}

/// 의정부 남쪽에서 건넘선(OSM 455657960)이 갈라져 나오는 측선(455657956)의 자갈이 그 건넘선의 침목을 덮지 않는다. 측선의 둔덕이 갈래
/// 쪽에도 서서, 분기기에서 30 m쯤까지 침목의 안쪽이 묻히고 레일이 한 가닥만 있는 것처럼 보였다.
#[test]
fn the_ballast_south_of_uijeongbu_leaves_the_crossover_bare() {
    use seoul_port::scene::yard_joins::{join_offset, joins_between, rise_at};
    /// 건넘선의 가운데 마디와, 거기서 분기기(28 m)까지 드는 거리.
    const NODE: [f64; 2] = [6059., -18612.6];
    const REACH: f64 = 30.;
    /// 이음의 침목 윗면(-0.1545 m)보다 조금 낮은 데.
    const COVERED: f64 = -0.16;
    let kit: Arc<Surfaces> = Surfaces::open();
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (_, land) = land("K1", dir);
        let c = land.course.clone();
        let away = |d: &f64| (c.frame(*d).x - NODE[0]).hypot(c.frame(*d).z - NODE[1]);
        let near = (0..).map(|i| f64::from(i) * 10.).take_while(|d| *d < c.length).min_by(|p, q| away(p).total_cmp(&away(q))).unwrap();
        let (d, q) = cross_section(&c, NODE[0], NODE[1], near);
        let joins = joins_between(&c, d - 0.5, d + 0.5);
        let join = joins.iter().find(|j| (join_offset(j, d) - q).abs() < 0.3).expect("건넘선이 없다");
        let b = Batch::new(&c, &kit, "");
        land.sidetracks(&b, ((NODE[0] / 250.).floor() as i32, (NODE[1] / 250.).floor() as i32));
        let (mut seen, mut high) = (0, f64::NEG_INFINITY);
        for draw in b.finish().draws.iter().filter(|d| d.material == mat("yard-ballast")) {
            let Shape::Standard(shape) = &draw.shape else { continue };
            // 자갈의 겉은 길이만 늘인 모형이다. 밑을 채우는 상자는 너비로 가린다.
            for m in draw.instances.iter().map(|i| i.columns.map(|c| c.map(f64::from))).filter(|m| (long(m[0]) - 1.).abs() < 1e-3) {
                if (m[3][0] - NODE[0]).hypot(m[3][2] - NODE[1]) > REACH + 10. {
                    continue;
                }
                for v in &shape.vertices {
                    let [x, y, z] = [0, 1, 2].map(|k| m[3][k] + (0..3).map(|i| f64::from(v.position[i]) * m[i][k]).sum::<f64>());
                    let (u, p) = cross_section(&c, x, z, d);
                    let on = (join.points[0][0]..=join.points[join.points.len() - 1][0]).contains(&u);
                    if on && (u - d).abs() < REACH && (p - join_offset(join, u)).abs() < 1.235 {
                        seen += 1;
                        high = high.max(y - c.frame(u).y - rise_at(&c, join, u));
                    }
                }
            }
        }
        println!("{dir:+}: 건넘선의 침목 위에서 측선의 자갈은 레일 윗면에서 {high:.3} m, 점 {seen}개");
        if seen == 0 || high > COVERED {
            failed.push(format!("{dir:+}: {high:.3} m, 점 {seen}개"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 선로들 사이에 있는 측선도 허공에서 끝나지 않고 가까운 선로에 붙는다. 자리는 본선에서 2 m쯤 떨어진 지도의 마디라, 구내의 조각은
/// 그려지지 않고 이음만 지난다. 이음은 그 자리에서 떠나는 쪽의 선로 위에서 끝난다.
#[test]
fn the_sidings_between_the_roads_run_onto_one() {
    use seoul_port::scene::yard_joins::{join_offset, joins_between};
    const SWITCHES: [(&str, [f64; 2]); 8] = [
        ("천안 624255495", [14875.2, 84100.2]),
        ("수원 495578257", [2253., 33969.1]),
        ("수원 495578258", [2259.6, 33995.5]),
        ("수원 495578259", [2299.2, 34080.6]),
        ("직산 624352436 북쪽", [14752.4, 77364.8]),
        ("직산 624352438 북쪽", [14732.1, 77372.1]),
        ("직산 624352436 남쪽", [14777.7, 77449.2]),
        ("직산 624352438 남쪽", [14769.1, 77452.4]),
    ];
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (c, land) = land("K1S", dir);
        for (name, [x, z]) in SWITCHES {
            let away = |d: &f64| (c.frame(*d).x - x).hypot(c.frame(*d).z - z);
            let near = (0..).map(|i| f64::from(i) * 10.).take_while(|d| *d < c.length).min_by(|p, q| away(p).total_cmp(&away(q))).unwrap();
            let (d, q) = cross_section(&c, x, z, near);
            let joins = joins_between(&c, d - 0.5, d + 0.5);
            let Some(join) = joins.iter().find(|j| (join_offset(j, d) - q).abs() < 0.3) else {
                failed.push(format!("{dir:+} {name}: 이음이 없다 {:?}", land.why_cut(&c, x, z, near)));
                continue;
            };
            // 본선에 붙는 끝은 측선에 이어지지 않는 쪽이다.
            let end = if join.meets[0] { join.points[join.points.len() - 1] } else { join.points[0] };
            let gap = road_axes(&c, end[0], false).into_iter().map(|r| (r - end[1]).abs()).fold(f64::INFINITY, f64::min);
            println!("{dir:+} {name}: {:.0} m, 끝에서 선로와 {gap:.2} m", (end[0] - d).abs());
            if !join.merges || join.meets == [true; 2] || gap > 0.05 {
                failed.push(format!("{dir:+} {name}: 끝에서 선로와 {gap:.2} m, {:?}", join.meets));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 동두천 남쪽에서 한 분기기로 모이는 두 측선이 모두 본선까지 이어진다. 두 이음은 본선 쪽 끝과 마디의 수가 같아, 하나를 다른 하나로 알고
/// 버리면 그 측선의 끝 13~15 m가 빈다. 자리는 두 측선이 갈라진 뒤의 첫 마디다.
#[test]
fn both_sidings_from_the_switch_at_dongducheon_are_joined() {
    use seoul_port::scene::yard_joins::{joins_between, own_part};
    const ENDS: [(&str, [f64; 2]); 2] = [("471514888", [6740.8, -40437.2]), ("471514890", [6742., -40439.9])];
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (c, land) = land("K1", dir);
        let near = c.stations.iter().find(|s| s.stop.code == "101").unwrap().d;
        for (name, [x, z]) in ENDS {
            let (d, q) = cross_section(&c, x, z, near);
            // 이 마디에 닿는 칸이 대피선의 여유에 걸려 숨으면 이음은 더 먼 마디에서 시작해 여기를 지난다. 어느 쪽이든 이 마디에서 제
            // 레일을 그려야 한다. 다른 이음에 넘긴 구간(`own_part`)이면 빈 것이다.
            let all = joins_between(&c, d - 0.5, d + 0.5);
            let here = |p: &[f64; 2]| (p[0] - d).abs() < 0.3 && (p[1] - q).abs() < 0.3;
            let drawn = |k: usize| {
                let [from, to] = own_part(&all, k);
                (from - 0.3..=to + 0.3).contains(&d)
            };
            if !all.iter().enumerate().any(|(k, j)| j.merges && j.points.iter().any(here) && drawn(k)) {
                failed.push(format!("{dir:+} {name}: 이음이 없다 {:?}", land.why_cut(&c, x, z, near)));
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
    use seoul_port::scene::way::track_section;
    use seoul_port::seoul::map::terminal_yards::{cut, ends as handovers};
    use seoul_port::scene::yard_joins::project;
    use seoul_port::seoul::map::l1::{from_north_end, meets_north_mains};
    use seoul_port::scene::byeongjeom_yard::under_portals;
    use seoul_port::scene::other_lines::{axis, line_code, other_roads};
    let kit: Arc<Surfaces> = Surfaces::open();
    // 굴의 어귀에 심는 관목의 재질. 본선의 토막을 지을 때 쓴다.
    kit.set("Seoul foliage", Material::standard());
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
        // 석계의 가지는 측선이 아니라 망우선에서 갈라진다. 그 끝의 전선은 망우선의 것이라 측선에서 찾지 않는다.
        let on_mangu = |[d, x]: [f64; 2]| other_roads(&c).any(|(i, [a, z])| line_code(&c, i) == Some("KfG") && (a..=z).contains(&d) && (axis(&c, i, d) - x).abs() < 0.01);
        for (cell, d) in &cells {
            for join in land.joins(&c, *cell, *d) {
                for (at, meets) in [join.points[0], join.points[join.points.len() - 1]].into_iter().zip(join.meets) {
                    if meets && !(key.starts_with("K1") && on_mangu(at)) {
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
        // 본선을 지도의 선로에 넘기는 자리마다, 그 앞 토막에 걸린 접촉선(지름 16 mm)의 두 끝.
        let mut contacts: Vec<[f64; 3]> = vec![];
        for [face, out] in handovers(&c) {
            let (a, z) = if out > 0. { (face - 60., face) } else { (face, face + 60.) };
            for [across, along, deep, at] in placed(&track_section(&c, &kit, a, z).model, Mat::BASE) {
                if (long(across) - 0.016).abs() < 1e-4 && (long(deep) - 0.016).abs() < 1e-4 {
                    contacts.extend([-0.5, 0.5].map(|s| std::array::from_fn::<f64, 3, _>(|k| at[k] + s * along[k])));
                }
            }
        }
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
            // 남영 북쪽에서 본선에 닿는 갈래(`MIDDLE_ROADS`)는 그 끝을 장면의 본선까지 0.8 m쯤 옮겨 그린다. 그 갈래의 마디만, 옮긴 끝에서 재고,
            // 끝이 정말 본선 위에 있을 때만 본선에 넘긴 것으로 센다. 0.16 m는 텅레일의 끝이 기본레일에 붙은 것으로 보는 폭이다.
            let on_main = |[x, z]: [f64; 2]| {
                let spot = project(&c, x, z, cells[&(i, j)]);
                road_axes(&c, spot.d, false).iter().any(|q| (q - spot.x).abs() < 0.16)
            };
            let moved = |row: [f64; 4]| {
                let [a, b, u, v] = row;
                (meets_north_mains(a, b) || meets_north_mains(u, v))
                    && from_north_end(&c, row).is_some_and(|[p, q, r, s]| {
                        [([a, b], [p, q]), ([u, v], [r, s])].into_iter().any(|(node, tip)| meets_north_mains(node[0], node[1]) && close(tip) && on_main(tip))
                    })
            };
            // 끝역 너머에서 본선을 넘기는 자리에 걸친 칸은 거기서 잘라 그린다(`terminal_yards::cut`). 지도의 마디가 아닌 그 끝은, 본선의
            // 접촉선이 정말 거기서 끝날 때만 본선에 넘긴 것으로 센다. 오이도 상행은 마디가 2.6 m 앞이다.
            let handed = |row: [f64; 4]| {
                cut(&c, row).is_some_and(|[p, q, r, s]| {
                    let node = |tip: [f64; 2]| tip == [row[0], row[1]] || tip == [row[2], row[3]];
                    [[p, q], [r, s]].into_iter().any(|tip| !node(tip) && close(tip) && contacts.iter().any(|w| (w[0] - x).hypot(w[2] - z) < 0.45 && (w[1] - y).abs() < 0.2))
                })
            };
            if arm {
                held += 1;
            } else if rows.clone().copied().any(handed) || under_portals(x, z) || rows.clone().copied().any(moved) || rows.copied().any(own) && !links.iter().any(|(p, wired)| !wired && close(*p)) {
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
/// 이어진다. 전에는 땅을 따라 6 m까지 낮았다. 승강장 옆의 안쪽 두 선로는 지도의 중심선 위에 있다. 배치의 좌표끼리만 견주면 선형이
/// 통째로 비켜난 것을 모른다. 하행이 그렇게 0.96 m 비켜 있었다.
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
            // 배치의 옆 좌표와 땅 위의 자리.
            let mut met: Vec<(f64, [f64; 2])> = tracks
                .iter()
                .filter_map(|t| {
                    let (a, b) = (ahead(t.x, t.z), ahead(t.u, t.v));
                    if (a > 0.) == (b > 0.) {
                        return None;
                    }
                    let k = a / (a - b);
                    let at = [t.x + (t.u - t.x) * k, t.z + (t.v - t.z) * k];
                    on_line(&c, at[0], at[1]).map(|q| (q.x, at))
                })
                .collect();
            met.sort_by(|a, b| a.0.total_cmp(&b.0));
            let found: Vec<f64> = met.iter().map(|m| m.0).collect();
            let mut axes = road_axes(o, own + t * o.dir, false);
            axes.sort_by(f64::total_cmp);
            axes.dedup_by(|a, b| (*a - *b).abs() < 0.1);
            let same = found.len() == count && axes.len() == count && found.iter().zip(&axes).all(|(a, b)| (a - b).abs() < 0.15);
            if !same {
                failed.push(format!("{dir:+} 자리 {t:.0}: {found:.2?}, 선형 {axes:.2?}"));
            } else if count == 4 {
                for (name, (_, at)) in ["down", "up"].into_iter().zip(&met[1..3]) {
                    let road = centre("Ke", name);
                    let off = across(road, road.nearest(*at), *at, [p.dx, p.dz]).map_or(f64::INFINITY, |(_, x)| x.abs());
                    if off >= 0.15 {
                        failed.push(format!("{dir:+} 중심선 {t:.0}: {name} {off:.2}"));
                    }
                }
            }
        }
    }
    assert!(failed.is_empty(), "{} {:#?}", failed.len(), &failed[..failed.len().min(40)]);
}

/// 2호선과 신정지선의 장면에서 신도림과 구로 사이에 배경으로 그리는 1호선은, 1호선의 장면에서 열차가 달리는 레일과 같은 높이에 있고
/// 둑이 받친다. 두 끝에서는 턱 없이 땅으로 내려온다. 전에는 땅을 따라 4 m쯤 낮아, 그 밑의 공원로가 두 장면에서 다르게 보였다.
#[test]
fn line_one_keeps_its_level_west_of_sindorim() {
    use seoul_port::seoul::trunk::scenery;
    /// 신도림에서 구로 쪽으로, 높이를 지키는 구간. 그 밖은 땅까지의 비탈이다.
    const HELD: std::ops::Range<f64> = 295. ..615.;
    let mut failed = vec![];
    // 1호선의 장면에서 달리는 선로. 2호선에 붙인 선형이 아니라 1호선의 장면이 쓰는 것이다.
    let first = scenery(&land("K1", 1.).0).course;
    let own = first.stations.iter().find(|s| s.stop.name == "신도림").unwrap().d;
    let frames: Vec<_> = (0..=1000).map(|t| first.frame(own + f64::from(t) * first.dir)).collect();
    for (key, dir) in ["K2", "K2D"].into_iter().flat_map(|key| [1., -1.].map(|dir| (key, dir))) {
        let (c, land) = land(key, dir);
        assert!(line_one_beside::line(&c).is_some(), "{key} {dir:+}: 1호선의 선형이 없다");
        let cells = (-34..=-31).flat_map(|i| (25..=27).map(move |j| (i, j)));
        let tracks: Vec<SideTrack> = cells.flat_map(|cell| land.background_tracks(cell)).collect();
        let ends: Vec<[f64; 3]> = tracks.iter().flat_map(|t| [[t.x, t.z, t.y], [t.u, t.v, t.h]]).collect();
        let (mut seen, mut worst, mut hung) = (0, 0f64, f64::NEG_INFINITY);
        for &[x, z, y] in &ends {
            let Some(p) = line_one_beside::on_line(&c, x, z) else { continue };
            // 만나는 토막들의 끝은 높이도 같다.
            if ends.iter().any(|e| (e[0] - x).hypot(e[1] - z) < 0.02 && (e[2] - y).abs() > 0.01) {
                failed.push(format!("{key} {dir:+} 턱 {:.0}: {x:.1} {z:.1}", p.t));
            }
            if !HELD.contains(&p.t) {
                continue;
            }
            seen += 1;
            let rail = frames.iter().min_by(|a, b| (a.x - x).hypot(a.z - z).total_cmp(&(b.x - x).hypot(b.z - z))).unwrap().y;
            let off = y + RAIL_TOP - rail;
            worst = worst.max(off.abs());
            if off.abs() > 0.1 {
                failed.push(format!("{key} {dir:+} 높이 {:.0}: 레일 {:.2}, 1호선에서 {rail:.2}", p.t, y + RAIL_TOP));
            }
            // 받침 밑의 틈. 둑의 윗면은 받침의 높이보다 0.21 m 낮다.
            let gap = y - land.under_siding(x, z);
            hung = hung.max(gap);
            if gap > 0.4 {
                failed.push(format!("{key} {dir:+} 뜸 {:.0}: {gap:.2}", p.t));
            }
        }
        println!("{key} {dir:+}: 본 끝 {seen}, 높이 차 {worst:.3} m, 받침 밑의 틈 {hung:.2} m");
        assert!(seen > 120, "{key} {dir:+}: 본 끝 {seen}");
        for t in &tracks {
            let on = line_one_beside::on_line(&c, t.x, t.z).is_some() && line_one_beside::on_line(&c, t.u, t.v).is_some();
            let long = (t.u - t.x).hypot(t.v - t.z);
            // 배경 선로에 허용하는 8 %를 넘지 않는다.
            if on && long > 0.5 && (t.h - t.y).abs() > 0.081 * long {
                failed.push(format!("{key} {dir:+} 비탈 {:.1} {:.1}: {:.3}", t.x, t.z, (t.h - t.y) / long));
            }
        }
    }
    assert!(failed.is_empty(), "{} {:#?}", failed.len(), &failed[..failed.len().min(40)]);
}

/// 1호선의 두 선로에 레일과 침목이 다 있는지 `from`부터 `to`까지 `step`마다 보고, 없는 자리를 적는다. `model`은 지은 토막이다.
fn bare_mains(o: &Course, model: &Model, [from, to]: [f64; 2], step: f64, tag: &str) -> Vec<String> {
    /// 침목과 침목 사이를 건너 찾는 길이.
    const TIE: f64 = 0.75;
    let half = (o.line.train.gauge + 0.067) / 2.;
    let heads = Built::of(model, |m| m == Mat::CHROME);
    let beds = Built::of(model, |m| m == Mat::SLEEPER || m == Mat::CEMENT);
    let mut out = vec![];
    for u in (0..=((to - from) / step) as i32).map(|k| from + f64::from(k) * step) {
        for (road, rise) in [(0., 0.), (gap_at(o, u), o.beside(u))] {
            let covers = |cuts: &[super::Slice], x: f64, low: f64, high: f64| {
                cuts.iter().any(|[a, b]| a[0] - 0.05 < x && b[0] + 0.05 > x && (low..high).contains(&(a[1].max(b[1]) - rise)))
            };
            let rails = heads.at(o, u);
            let rail = [-half, half].iter().all(|x| covers(&rails, road + x, -0.17, 0.17));
            let tie = (0..=6).any(|i| {
                let cuts = beds.at(o, u - TIE / 2. + f64::from(i) * TIE / 6.);
                [-half, half].iter().all(|x| covers(&cuts, road + x, -0.6, -0.05))
            });
            if !(rail && tie) {
                out.push(format!("{tag} {u:.0} 선로 {road:.1}: 레일 {rail}, 침목 {tie}"));
            }
        }
    }
    out
}

/// 서동탄행은 의정부에서 시작하지만, 그 북쪽에서도 1호선의 본선이 줄기에서 지어져 가능 쪽으로 이어진다.
#[test]
fn the_mains_run_on_north_of_uijeongbu_for_seodongtan() {
    use seoul_port::scene::way::track_section;
    const SECTION: f64 = 60.;
    let kit = Surfaces::open();
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (c, _land) = land("K1D", dir);
        let o = db().trunk("K1")[0].clone();
        let stop = |c: &Course| c.stations.iter().find(|s| s.stop.code == "110").unwrap().d;
        // 의정부에서 북쪽으로. 배경 선로는 455 m에서 끝나고 그 너머는 고가다.
        for t in [270., 390., 510., 630., 690.] {
            let (d, u) = (stop(&c) - c.dir * t, stop(&o) - o.dir * t);
            let a = (d / SECTION).floor() * SECTION;
            let model = track_section(&c, &kit, a, a + SECTION).model;
            failed.extend(bare_mains(&o, &model, [u, u], 1., &format!("K1D {dir:+} {t:.0} m")));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 서동탄행의 의정부와 서해선의 일산 너머에서는 줄기의 본선이 이어지고, 지도의 같은 본선이 그 위에 한 벌 더 놓이지 않는다. 전에는
/// 본선의 여유가 끝나는 180 m부터 두 벌이었다. 건넘선과 측선으로 갈라지는 첫 조각은 남고, 숨긴 자리에는 본선의 레일과 침목이 있다.
#[test]
fn the_mains_carried_past_the_terminals_are_drawn_once() {
    use seoul_port::material::WEB_LOOK;
    use seoul_port::scene::way::track_section;
    use seoul_port::scene::world::stream::Stream;
    use seoul_port::seoul::map::terminal_yards::carried;
    const SECTION: f64 = 60.;
    if WEB_LOOK {
        return;
    }
    let kit = Surfaces::open();
    let mut failed = vec![];
    // 줄기, 역의 이름, 남아야 하는 갈래의 첫 조각들.
    let list: [(&str, &str, &str, &[[f64; 4]]); 2] = [
        ("K1D", "K1", "의정부", &[[6000.6, -19352.7, 6002.4, -19342.1], [5998.2, -19341.7, 5997.6, -19357.7]]),
        ("Ki", "Kc", "일산", &[[-18764.4, -13086.4, -18751.4, -13080.2], [-18771.2, -13075.9, -18758.4, -13067.8]]),
    ];
    for (key, trunk, name, branches) in list {
        let o = db().trunk(trunk)[0].clone();
        let there = o.stations.iter().find(|s| s.stop.name == name).unwrap().d;
        for dir in [1., -1.] {
            let (c, land) = land(key, dir);
            let tag = format!("{key} {dir:+}");
            let [at, out, end] = carried(&c).unwrap();
            let p = c.frame(at);
            let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
            let cells = (i - 3..=i + 3).flat_map(|a| (j - 3..=j + 3).map(move |b| (a, b)));
            let rows: Vec<SideTrack> = cells.flat_map(|cell| land.background_tracks(cell)).collect();
            let same = |s: &SideTrack, [x, z, u, v]: [f64; 4]| (s.x - x).hypot(s.z - z) < 0.05 && (s.u - u).hypot(s.v - v) < 0.05;
            for row in branches {
                if !rows.iter().any(|s| same(s, *row)) {
                    failed.push(format!("{tag} 갈래의 조각 {row:?}이 없다"));
                }
            }
            for s in rows.iter().filter(|s| !branches.iter().any(|row| same(s, *row))) {
                // 두 끝이 모두 한 본선 위에 있으면 같은 선로가 두 벌이다.
                let off = [[s.x, s.z], [s.u, s.v]].map(|[x, z]| {
                    let away = (x - p.x).hypot(z - p.z);
                    let (d, q) = cross_section(&o, x, z, there - o.dir * away);
                    let run = (there - d) * o.dir;
                    let q = if (190. ..end - 10.).contains(&run) { q } else { f64::INFINITY };
                    [q.abs(), (q - gap_at(&o, d)).abs()]
                });
                if (0..2).any(|k| off[0][k] < 0.5 && off[1][k] < 0.5) {
                    failed.push(format!("{tag} ({:.1}, {:.1})의 배경 선로가 본선에 겹친다: {off:.2?}", s.x, s.z));
                }
            }
            for run in [200., 290., 380., 450.] {
                let (d, u) = (at + out * run, there - o.dir * run);
                let a = (d / SECTION).floor() * SECTION;
                failed.extend(bare_mains(&o, &track_section(&c, &kit, a, a + SECTION).model, [u, u], 1., &format!("{tag} {run:.0} m")));
            }
            // 열차가 역에서 500 m를 가도 숨긴 자리의 본선이 지어져 있다.
            for run in [0., 250., 500.] {
                let mut stream = Stream::default();
                stream.update(&c, at - out * run, false);
                let [a, z] = stream.extent();
                if !(a..=z).contains(&(at + out * end)) {
                    failed.push(format!("{tag} 역에서 {run:.0} m: 본선이 {a:.0}~{z:.0}에만 있다"));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{} {:#?}", failed.len(), &failed[..failed.len().min(40)]);
}

/// 장암, 서동탄, 연천, 신창, 오이도, 지평, 춘천, 신내, 청량리, 광운대의 정차점 너머에서 본선은 넘겨주는 자리까지 레일과 침목이 있고, 거기서 지도의
/// 선로가 턱 없이 이어받아 100 m를 더 간다. 본선이 있는 동안 그 자리에 배경 선로가 없고, 넘겨준 뒤에는 본선의 레일이 없다. 전에는 본선이 498 m까지 곧게
/// 이어져, 180 m쯤부터 나타나는 지도의 선로와 두 벌이었다.
#[test]
fn the_mains_run_on_into_the_map_past_the_terminals() {
    use seoul_port::material::WEB_LOOK;
    use seoul_port::scene::way::track_section;
    use seoul_port::seoul::map::terminal_yards::{end_past, handover_at};
    const SECTION: f64 = 60.;
    /// 이어진 자리에서 옆과 위로 벗어나도 되는 거리.
    const STEP: f64 = 0.3;
    /// 넘겨받은 선로를 따라가 보는 거리.
    const ON: f64 = 100.;
    /// 레일이 서로 비킨 두 선로의 사이. 이보다 가까우면 한 선로가 두 벌이다.
    const APART: f64 = 1.6;
    if WEB_LOOK {
        return;
    }
    let kit = Surfaces::open();
    let mut failed = vec![];
    let list = [
        ("K7", "709"),
        ("K1D", "P157-1"),
        ("K1", "100-3"),
        ("K1S", "100-3"),
        ("K1S", "P177"),
        ("K4", "456"),
        ("Kc", "K138"),
        ("Kf", "P140"),
        ("KfG", "P140"),
        ("K6", "648"),
        ("Kf", "K117"),
        ("KfG", "119"),
    ];
    for (key, code) in list {
        for dir in [1., -1.] {
            let (c, land) = land(key, dir);
            let tag = format!("{key} {code} {dir:+}");
            let st = c.stations.iter().find(|s| s.stop.code == code).unwrap();
            let [face, out] = end_past(&c, st).unwrap();
            let long = (face - st.d) * out;
            // 본선의 레일과 침목: 승강장 끝부터 넘겨주는 자리의 1 m 앞까지 있고, 1 m 뒤부터는 없다.
            for run in (0..).map(|i| 110. + f64::from(i) * 6.).take_while(|t| *t < long - 1.).chain([long - 1.]) {
                let d = st.d + out * run;
                let a = (d / SECTION).floor() * SECTION;
                failed.extend(bare_mains(&c, &track_section(&c, &kit, a, a + SECTION).model, [d, d], 1., &tag));
                // 토막에 레일이 있어도 땅이 그보다 높으면 화면에서는 묻힌다.
                for x in [0., gap_at(&c, d)] {
                    let p = c.place(d, x * c.layout_sign(d), 0.);
                    let over = land.ground(p.x, p.z) - (p.y - RAIL_TOP);
                    if over > 0. {
                        failed.push(format!("{tag} {run:.0} m: 옆 {x:.1} m의 선로가 땅에 {over:.2} m 묻힌다"));
                    }
                }
            }
            for run in [1., 6., 30., 90., 200.] {
                let d = face + out * run;
                let a = (d / SECTION).floor() * SECTION;
                let heads = Built::of(&track_section(&c, &kit, a, a + SECTION).model, |m| m == Mat::CHROME);
                let cuts = heads.at(&c, d);
                let on = |x: f64| cuts.iter().any(|[a, b]| (a[0].min(b[0])..=a[0].max(b[0])).contains(&(x + 0.75)));
                if on(0.) || on(gap_at(&c, d)) {
                    failed.push(format!("{tag} {:.0} m: 넘겨준 뒤에도 본선의 레일이 있다", long + run));
                }
            }
            let p = c.frame(face);
            let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
            let cells = (i - 2..=i + 2).flat_map(|a| (j - 2..=j + 2).map(move |b| (a, b)));
            let rows: Vec<SideTrack> = cells.flat_map(|cell| land.background_tracks(cell)).collect();
            // 배경 선로는 넘겨주는 자리의 앞에서 본선과 겹치지 않는다.
            for s in &rows {
                let n = ((s.u - s.x).hypot(s.v - s.z) / 2.).ceil().max(1.);
                for t in (0..=n as i32).map(|k| f64::from(k) / n) {
                    let (x, z) = (s.x + (s.u - s.x) * t, s.z + (s.v - s.z) * t);
                    if (x - p.x).hypot(z - p.z) > 220. {
                        continue;
                    }
                    let (d, q) = cross_section(&c, x, z, face);
                    let run = (d - st.d) * out;
                    if (0. ..long - 1.).contains(&run) && [0., gap_at(&c, d)].iter().any(|road| (q - road).abs() < APART) {
                        failed.push(format!("{tag} {run:.0} m: 옆 {q:.2} m에 배경 선로가 겹친다"));
                    }
                }
            }
            // 두 본선의 끝마다 배경 선로가 이어받아 끊기지 않고 나간다.
            for (k, [x, rail, z]) in handover_at(&c, face).into_iter().enumerate() {
                let ends = rows.iter().flat_map(|s| [([s.x, s.z, s.y], [s.u, s.v]), ([s.u, s.v, s.h], [s.x, s.z])]);
                let away = |[u, v]: [f64; 2]| ((u - p.x) * p.dx + (v - p.z) * p.dz) * out;
                let first = ends.filter(|(_, to)| away(*to) > 2.).min_by(|a, b| (a.0[0] - x).hypot(a.0[1] - z).total_cmp(&(b.0[0] - x).hypot(b.0[1] - z)));
                let Some(([u, v, y], mut at)) = first else {
                    failed.push(format!("{tag} 선로 {k}: 이어받는 선로가 없다"));
                    continue;
                };
                let (off, step) = ((u - x).hypot(v - z), y + RAIL_TOP - rail);
                println!("{tag} 선로 {k}: {long:.1} m에서 옆 {off:.2} m, 위 {step:+.2} m");
                if off > STEP || step.abs() > STEP {
                    failed.push(format!("{tag} 선로 {k}: 이어지는 자리가 {off:.2} m, 높이가 {step:+.2} m 어긋난다"));
                }
                while away(at) < ON {
                    let next = rows.iter().flat_map(|s| [([s.x, s.z], [s.u, s.v]), ([s.u, s.v], [s.x, s.z])]);
                    let on = next.filter(|(from, to)| (from[0] - at[0]).hypot(from[1] - at[1]) < 0.05 && away(*to) > away(at) + 0.2);
                    let Some((_, to)) = on.min_by(|a, b| away(a.1).total_cmp(&away(b.1))) else {
                        failed.push(format!("{tag} 선로 {k}: 넘겨받은 선로가 {:.0} m에서 끊긴다", long + away(at)));
                        break;
                    };
                    at = to;
                }
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 둘레의 땅이 레일보다 높은 장암, 서동탄, 신내의 너머에서 땅은 본선을 넘기는 자리까지 노반의 밑에 넉넉히 남고, 이어받는 배경 선로와
/// 턱이 없다. 전에는 땅을 128 m까지만 맞추어 장암은 203 m에서 0.11 m, 서동탄은 192 m에서 0.25 m 묻히고 배경 선로가 0.18~0.30 m 높았다.
/// 장암은 노선의 앞쪽 끝이라 땅의 단면도 거기까지 늘려야 한다.
#[test]
fn the_ground_stays_under_the_mains_to_the_handover() {
    use seoul_port::material::WEB_LOOK;
    use seoul_port::seoul::map::terminal_yards::{end_past, handover_at};
    /// 땅이 노반의 밑으로 남는 높이. 고친 뒤의 셈은 세 역 모두 1.3 m가 넘는다.
    const UNDER: f64 = 0.5;
    /// 넘기는 자리에서 배경 선로가 본선과 다른 높이. 셈은 0.01 m다.
    const STEP: f64 = 0.05;
    /// 배경 선로의 마디를 찾는 거리. 장암의 마디는 본선의 끝에서 0.19 m다.
    const NODE: f64 = 0.3;
    if WEB_LOOK {
        return;
    }
    let mut failed = vec![];
    for (key, code) in [("K7", "709"), ("K1D", "P157-1"), ("K6", "648")] {
        for dir in [1., -1.] {
            let (c, land) = land(key, dir);
            let tag = format!("{key} {code} {dir:+}");
            let st = c.stations.iter().find(|s| s.stop.code == code).unwrap();
            let [face, out] = end_past(&c, st).unwrap();
            let long = (face - st.d) * out;
            let mut most = f64::NEG_INFINITY;
            for run in (0..).map(|i| 110. + f64::from(i) * 2.).take_while(|t| *t < long - 1.).chain([long - 1.]) {
                let d = st.d + out * run;
                for x in [0., gap_at(&c, d)] {
                    let p = c.place(d, x * c.layout_sign(d), 0.);
                    let over = land.ground(p.x, p.z) - (p.y - RAIL_TOP);
                    most = most.max(over);
                    if over > -UNDER {
                        failed.push(format!("{tag} {run:.0} m: 옆 {x:.1} m의 노반에서 땅까지 {over:+.2} m"));
                    }
                }
            }
            println!("{tag}: 노반에서 가장 높은 땅까지 {most:+.2} m");
            let p = c.frame(face);
            let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
            let cells = (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b)));
            let rows: Vec<SideTrack> = cells.flat_map(|cell| land.background_tracks(cell)).collect();
            for (k, [x, rail, z]) in handover_at(&c, face).into_iter().enumerate() {
                let ends = rows.iter().flat_map(|s| [[s.x, s.z, s.y], [s.u, s.v, s.h]]);
                let steps: Vec<f64> = ends.filter(|[u, v, _]| (u - x).hypot(v - z) < NODE).map(|[_, _, y]| y + RAIL_TOP - rail).collect();
                if steps.is_empty() || steps.iter().any(|step| step.abs() > STEP) {
                    failed.push(format!("{tag} 선로 {k}: 이어받는 선로의 턱 {steps:.2?}"));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 오이도의 정차점 너머에서 네 선로 사이의 바닥이 넘기는 자리에서 끊기지 않고 선로를 따라 내려간다. 전에는 가운데의 두 선로가 5 m 밑의 땅에
/// 있고, 바닥은 162 m에서 턱으로 끝났다(그림). 그 두 선로의 레일도 옆 노선의 모형이 끝나는 150 m와 그 자리 사이에서 끊기지 않는다.
#[test]
fn the_floor_of_oido_goes_down_with_its_four_roads() {
    use seoul_port::material::WEB_LOOK;
    use seoul_port::seoul::map::terminal_yards::{end_past, handover_at};
    /// 넘기는 자리에서 본선의 비탈(8 m 평지 뒤 30‰)로 잰 레일보다 바닥이 낮아도 되는 폭.
    const UNDER: f64 = 0.9;
    if WEB_LOOK {
        return;
    }
    let kit = Surfaces::open();
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (c, land) = land("K4", dir);
        let st = c.stations.iter().find(|s| s.stop.code == "456").unwrap();
        let [face, out] = end_past(&c, st).unwrap();
        let p = c.frame(face);
        let (dx, dz) = (p.dx * out, p.dz * out);
        let across = |x: f64, z: f64| (z - p.z) * dx - (x - p.x) * dz;
        // 바깥을 볼 때 가장 왼쪽 본선.
        let ends = handover_at(&c, face);
        let left = ends.iter().map(|[x, _, z]| across(*x, *z)).fold(f64::INFINITY, f64::min);
        let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
        let cells: Vec<_> = (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b))).collect();
        let b = Batch::new(&c, &kit, "");
        cells.iter().for_each(|cell| land.sidetracks(&b, *cell));
        let built = Built::new(&b.finish()).0;
        // 이 자리의 위아래로 놓인 면 가운데 `top`보다 낮은 가장 높은 것.
        let highest = |x: f64, z: f64, top: f64| {
            let over = built.iter().filter_map(|t| {
                let [a, b, c] = t.map(|p| p.map(f64::from));
                let area = (b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0]);
                if area.abs() < 1e-6 {
                    return None;
                }
                let u = ((x - a[0]) * (c[2] - a[2]) - (z - a[2]) * (c[0] - a[0])) / area;
                let v = ((b[0] - a[0]) * (z - a[2]) - (b[2] - a[2]) * (x - a[0])) / area;
                (u >= 0. && v >= 0. && u + v <= 1.).then(|| a[1] + (b[1] - a[1]) * u + (c[1] - a[1]) * v)
            });
            over.filter(|y| *y < top).fold(f64::NEG_INFINITY, f64::max)
        };
        // 네 선로의 옆 거리는 0, 10.4, 15.2, 25.8 m다. 본선은 178 m부터 안으로 휜다.
        for run in [1_f64, 6., 12., 25., 40., 55.] {
            let rail = ends[0][1] - 0.03 * (run - 8.).max(0.);
            for q in [6., 12.9, 19.5] {
                let (x, z) = (p.x + dx * run - dz * (left + q), p.z + dz * run + dx * (left + q));
                let floor = highest(x, z, rail);
                if floor < rail - UNDER {
                    failed.push(format!("{dir:+} {run:.0} m, 옆 {q:.1} m: 바닥이 레일에서 {:.2} m 밑", rail - floor));
                }
            }
        }
        let rows: Vec<SideTrack> = cells.iter().flat_map(|cell| land.background_tracks(*cell)).collect();
        for run in [-9., -5., -1.] {
            for q in [10.4, 15.2] {
                let along = |x: f64, z: f64| (x - p.x) * dx + (z - p.z) * dz;
                let on = rows.iter().any(|s| {
                    let (a, b) = (along(s.x, s.z), along(s.u, s.v));
                    let t = (run - a) / (b - a);
                    let side = across(s.x, s.z) + (across(s.u, s.v) - across(s.x, s.z)) * t;
                    (0. ..=1.).contains(&t) && (side - left - q).abs() < 0.5 && (s.y + (s.h - s.y) * t + RAIL_TOP - ends[0][1]).abs() < 0.3
                });
                if !on {
                    failed.push(format!("{dir:+} {run:.0} m, 옆 {q:.1} m: 레일이 끊긴다"));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 춘천의 3번 선로는 본선을 넘기는 자리(162.1 m)의 앞뒤에서 끊기지 않고, 지도의 선로 위에 한 벌만 있으며, 이어지는 데에 턱이 없다. 전에는
/// 옆 선로의 표가 173 m까지 이어져 배경의 칸을 숨기는데 토막은 162.1 m에서 끝나, 11 m가 비었다(그림, 셈).
#[test]
fn road_three_of_chuncheon_runs_on_into_the_map() {
    use seoul_port::material::WEB_LOOK;
    use seoul_port::scene::way::track_section;
    use seoul_port::seoul::map::terminal_yards::end_past;
    const SECTION: f64 = 60.;
    /// 지도의 3번 선로(OSM)의 마디.
    const ROAD: [[f64; 2]; 4] = [[65358., -35476.2], [65365.5, -35491.8], [65372.9, -35507.4], [65380.4, -35523.]];
    /// 지도의 선로에서 옆으로, 본선의 레일에서 위로 벗어나도 되는 거리.
    const STEP: f64 = 0.3;
    /// 이 안의 다른 선로는 같은 선로의 한 벌 더다.
    const APART: f64 = 1.6;
    if WEB_LOOK {
        return;
    }
    let kit = Surfaces::open();
    let mut failed = vec![];
    for key in ["Kf", "KfG"] {
        for dir in [1., -1.] {
            let (c, land) = land(key, dir);
            let st = c.stations.iter().find(|s| s.stop.code == "P140").unwrap();
            let [face, out] = end_past(&c, st).unwrap();
            let long = (face - st.d) * out;
            let half = (c.line.train.gauge + 0.067) / 2.;
            let p = c.frame(face);
            let spot = |x: f64, z: f64| {
                let (d, q) = cross_section(&c, x, z, face);
                [(d - st.d) * out, q]
            };
            // 두 마디 사이에서 정차점에서 `run`만큼 간 자리의 값.
            let between = |a: [f64; 2], b: [f64; 2], run: f64| {
                let t = (run - a[0]) / (b[0] - a[0]);
                (0. ..=1.).contains(&t).then_some((a[1] + (b[1] - a[1]) * t, t))
            };
            let nodes = ROAD.map(|[x, z]| spot(x, z));
            let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
            let cells = (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b)));
            let rows = cells.flat_map(|cell| land.background_tracks(cell)).filter(|s| (s.x - p.x).hypot(s.z - p.z) < 100.);
            let rows: Vec<_> = rows.map(|s| (spot(s.x, s.z), spot(s.u, s.v), [s.y, s.h])).collect();
            for run in (0..36).map(|k| 150.5 + f64::from(k)) {
                let d = st.d + out * run;
                let on_map = nodes.windows(2).find_map(|w| between(w[0], w[1], run)).unwrap().0;
                let a = (d / SECTION).floor() * SECTION;
                let heads = Built::of(&track_section(&c, &kit, a, a + SECTION).model, |m| m == Mat::CHROME).at(&c, d);
                let on = |x: f64| heads.iter().any(|[a, b]| a[0] - 0.05 < x && b[0] + 0.05 > x);
                let offs = (-32..=32).map(|k| f64::from(k) * 0.05).filter(|e| on(on_map + e - half) && on(on_map + e + half));
                // 토막에 그린 선로와 배경 선로마다 지도에서 벗어난 거리.
                let mut found: Vec<f64> = offs.min_by(|a, b| a.abs().total_cmp(&b.abs())).into_iter().collect();
                for (a, b, [y, h]) in &rows {
                    let Some((q, t)) = between(*a, *b, run).filter(|(q, _)| (q - on_map).abs() < APART) else { continue };
                    found.push(q - on_map);
                    let rise = y + (h - y) * t + RAIL_TOP - p.y;
                    if run < long + 3. && rise.abs() > STEP {
                        failed.push(format!("{key} {dir:+} {run:.1} m: 배경 선로가 본선보다 {rise:+.2} m 높다"));
                    }
                }
                if found.len() != 1 || found[0].abs() > STEP {
                    failed.push(format!("{key} {dir:+} {run:.1} m: 지도에서 벗어난 거리가 {found:.2?}"));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 신창 너머의 두 대피선은 승강장에서 본선에 붙는 자리까지 레일이 끊기지 않고, 본선을 지도에 넘기기 전에 다 붙는다. 넘긴 뒤까지
/// 이어지면 거기서 끊긴다. 본선과 레일이 엇갈리는 목은 궤간의 시험(gauge.rs)이 잰다.
#[test]
fn the_loops_of_sinchang_join_the_mains_before_they_are_handed_over() {
    use seoul_port::material::WEB_LOOK;
    use seoul_port::scene::way::{far_siding_at, siding_at, track_section};
    use seoul_port::seoul::map::terminal_yards::end_past;
    const SECTION: f64 = 60.;
    /// 이보다 가까우면 두 선로의 레일이 엇갈린다.
    const PARTED: f64 = 2.;
    /// 다 붙은 것으로 보는 사이.
    const JOINED: f64 = 0.01;
    if WEB_LOOK {
        return;
    }
    let kit = Surfaces::open();
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (c, _land) = land("K1S", dir);
        let st = c.stations.iter().find(|s| s.stop.code == "P177").unwrap();
        let [face, out] = end_past(&c, st).unwrap();
        let half = (c.line.train.gauge + 0.067) / 2.;
        let mut seen = [0; 2];
        for run in (0..).map(|i| 110. + f64::from(i) * 6.).take_while(|t| *t < (face - st.d) * out) {
            let d = st.d + out * run;
            let a = (d / SECTION).floor() * SECTION;
            let heads = Built::of(&track_section(&c, &kit, a, a + SECTION).model, |m| m == Mat::CHROME).at(&c, d);
            for (k, (road, main)) in [(siding_at(&c, d), 0.), (far_siding_at(&c, d), gap_at(&c, d))].into_iter().enumerate() {
                if (road - main).abs() < PARTED {
                    continue;
                }
                seen[k] += 1;
                let on = |x: f64| heads.iter().any(|[a, b]| a[0] - 0.05 < x && b[0] + 0.05 > x);
                if !(on(road - half) && on(road + half)) {
                    failed.push(format!("{dir:+} {run:.0} m: 옆 {road:.1} m에 대피선의 레일이 없다"));
                }
            }
        }
        let left = [siding_at(&c, face), far_siding_at(&c, face) - gap_at(&c, face)];
        println!("{dir:+}: 대피선을 잰 곳 {seen:?}, 넘기는 자리에 남은 사이 {left:.3?}");
        // 표의 대피선은 410 m까지 본선에서 3 m 넘게 떨어져 있다.
        if seen.iter().any(|n| *n < 45) || left.iter().any(|x| x.abs() > JOINED) {
            failed.push(format!("{dir:+}: 잰 곳 {seen:?}, 남은 사이 {left:?}"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 경전철의 장면에서 의정부 북쪽의 1호선은 배경 선로가 끝나는 자리에서 고가로 이어지고, 거기서 자리와 높이가 맞으며, 한 벌만 놓인다.
/// 배경 선로에는 이 고가가 없어 455 m에서 레일이 끊겼다.
#[test]
fn line_one_runs_on_under_the_light_rail() {
    use seoul_port::scene::crossing_line::over;
    use seoul_port::scene::way::track_section;
    use seoul_port::seoul::trunk::scenery;
    const SECTION: f64 = 60.;
    /// 1호선과 만나는 자리.
    const MEETS: [f64; 2] = [5964.75, -19705.5];
    let kit = Surfaces::open();
    let mut failed = vec![];
    for (key, dir) in ["Kj", "KjD"].into_iter().flat_map(|key| [1., -1.].map(|dir| (key, dir))) {
        let (c, land) = land(key, dir);
        let map = scenery(&c).course;
        let (o, [from, to]) = over(&map, 0., map.length).expect("1호선의 선형이 없다");
        let away = |d: &f64| {
            let p = c.frame(*d);
            (p.x - MEETS[0]).hypot(p.z - MEETS[1])
        };
        let d = (0..c.length as i32).map(f64::from).min_by(|a, b| away(a).total_cmp(&away(b))).unwrap();
        let a = (d / SECTION).floor() * SECTION;
        let model = track_section(&c, &kit, a, a + SECTION).model;
        failed.extend(bare_mains(&o, &model, [from + 1., to - 1.], 20., &format!("{key} {dir:+}")));
        // 의정부 쪽의 끝에서 배경 선로와 만난다.
        let end = o.frame(if o.dir > 0. { to } else { from });
        let cells = (22..=24).flat_map(|i| (-82..=-77).map(move |j| (i, j)));
        let tracks: Vec<SideTrack> = cells.flat_map(|cell| land.background_tracks(cell)).collect();
        let tips = tracks.iter().flat_map(|t| [[t.x, t.z, t.y], [t.u, t.v, t.h]]);
        let near = tips.min_by(|p, q| (p[0] - end.x).hypot(p[1] - end.z).total_cmp(&(q[0] - end.x).hypot(q[1] - end.z))).expect("배경 선로가 없다");
        let (off, step) = ((near[0] - end.x).hypot(near[1] - end.z), near[2] + RAIL_TOP - end.y);
        println!("{key} {dir:+}: 고가 {:.0} m, 배경 선로와 이음 {off:.2} m, 턱 {step:+.2} m", to - from);
        if off > 1. || step.abs() > 0.3 {
            failed.push(format!("{key} {dir:+} 이음: 옆 {off:.2}, 턱 {step:+.2}"));
        }
        // 그 북쪽에서 1호선 위에 놓인 배경 선로는 없다.
        let mains: Vec<[f64; 2]> = (0..=(to - from - 10.) as i32)
            .map(|k| from + 5. + f64::from(k))
            .flat_map(|u| [0., gap_at(&o, u)].map(|x| o.place(u, x * o.layout_sign(u), 0.)))
            .map(|p| [p.x, p.z])
            .collect();
        for t in &tracks {
            let on = |[x, z]: [f64; 2]| mains.iter().any(|p| (p[0] - x).hypot(p[1] - z) < 1.);
            if [[t.x, t.z], [(t.x + t.u) / 2., (t.z + t.v) / 2.], [t.u, t.v]].into_iter().all(on) {
                failed.push(format!("{key} {dir:+} 두 벌 {:.1} {:.1}", t.x, t.z));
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
        // 역 안의 전차선은 지붕에 매달리므로 승강장과 대합실에는 서지 않는다.
        bad.extend(masts.iter().filter(|m| in_station(&c, m[0], m[2], 0.)).map(|m| format!("{dir:+} 역 안의 전주 {:.1} {:.1}", m[0], m[2])));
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
/// 닿지 않는지는 그려진 땅에서 재고, 고가가 지나치게 높지 않은지는 역의 높이를 정한 지표에서 잰다. 그려진 땅은 고가 밑을
/// 지나는 공항철도의 둑과 도로에 맞추어 깎여 지표보다 1 m 넘게 낮은 곳이 있고, 그것은 고가의 높이와 상관이 없다.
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
            assert!(room >= 4.7, "{dir} {t:+}: 대합실 밑의 높이 {room:.2}");
            let rise = f.y - BOTTOM - c.surface_level(st.d + t);
            assert!(rise < 9., "{dir} {t:+}: 지표에서 대합실 밑까지 {rise:.2}");
        }
    }
}

/// 검암의 두 역은 상대 노선의 장면에도 제 선형의 자리와 높이에 한 벌씩만 있고, 어느 선로의 열차 자리에도 들지 않는다.
#[test]
fn each_scene_of_geomam_has_the_other_station_once() {
    use seoul_port::scene::station::Station;
    // 레일에서 잰 열차 몸체의 밑과 위, 그리고 반너비에서 봐주는 몫. 모두 clearance.rs와 같다(0.02를 더하고 0.06까지 봐준다).
    const BODY: std::ops::Range<f64> = 0.42..3.9;
    const SPARE: f64 = 0.04;
    let kit = Surfaces::open();
    kit.set("Seoul foliage", Material::standard());
    let stop = |c: &Course, code: &str| c.stations.iter().find(|s| s.stop.code == code).unwrap().clone();
    let build = |c: &Arc<Course>, code: &str| Built::new(&Station::new(c, &kit, &stop(c, code), &FILES.net).model);
    // 두 선로의 가운데를 지나는 면의 높이: 바닥판과 지붕.
    let heights = |model: &Built, c: &Course, d: f64| {
        let axis = gap_at(c, d) / 2.;
        let cuts = model.at(c, d);
        let over = cuts.iter().filter(|[a, b]| a[0] <= axis && axis < b[0]);
        let mut out: Vec<f64> = over.map(|[a, b]| a[1] + (b[1] - a[1]) * (axis - a[0]) / (b[0] - a[0])).filter(|y| (-1.5..-0.3).contains(y) || *y > 4.).collect();
        out.sort_by(f64::total_cmp);
        out
    };
    let mut failed = vec![];
    for (key, code, there) in [("Ke", "A07", "I207"), ("Kb", "I207", "A07")] {
        for dir in [1., -1.] {
            let (c, _land) = land(key, dir);
            let trunk = c.track.lane.as_ref().map_or(&c, |lane| &lane.course);
            let (o, st) = seoul_port::scene::crossing_line::station_beside(trunk, code).expect("상대 역이 없다");
            let (scene, alone) = (build(&c, code), build(o, there));
            // 인천2호선의 승강장은 짧아 바깥의 두 자리가 역 밖이다. 역 안에는 반드시 있고, 역 밖에는 두 장면 모두 없다.
            assert!(st.half > 13.7, "{there}: 승강장의 반길이 {:.1}", st.half);
            for t in [-31.3, -11.3, 13.7, 33.7_f64] {
                let (found, own) = (heights(&scene, o, st.d + t), heights(&alone, o, st.d + t));
                let inside = t.abs() < st.half;
                if inside == own.is_empty() || found.len() != own.len() || found.iter().zip(&own).any(|(a, b)| (a - b).abs() > 0.02) {
                    failed.push(format!("{key} {dir:+} {there} {t:+}: {found:.2?}, 제 장면 {own:.2?}"));
                }
            }
            // 두 노선의 선로마다, 두 역의 둘레에서.
            for (line, at) in [(trunk, stop(trunk, code).d), (o, st.d)] {
                for t in (-20..=20).map(|k| f64::from(k) * 9.7) {
                    let cuts = scene.at(line, at + t);
                    let half = line.line.train.width / 2. - SPARE;
                    for axis in road_axes(line, at + t, false) {
                        let inside = |[a, b]: &[[f64; 2]; 2]| {
                            let count = ((b[0] - a[0]).hypot(b[1] - a[1]) / 0.2).ceil().max(1.) as usize;
                            (0..=count).map(|i| i as f64 / count as f64).any(|k| {
                                let (x, y) = (a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k);
                                (x - axis).abs() < half && BODY.contains(&y)
                            })
                        };
                        if let Some(cut) = cuts.iter().find(|cut| inside(cut)) {
                            failed.push(format!("{key} {dir:+} {} {t:+.0} 선로 {axis:.1}: {cut:.2?}", line.line.code));
                        }
                    }
                }
            }
        }
    }
    assert!(failed.is_empty(), "{} {:#?}", failed.len(), &failed[..failed.len().min(40)]);
}

/// 인천2호선 장면에서 공항철도의 둑은 검암역의 남쪽 대합실로 들지 않고, 승강장의 계단을 막지 않는다.
#[test]
fn the_airport_bank_leaves_room_for_geomam() {
    let kit: Arc<Surfaces> = Surfaces::open();
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (c, land) = land("Kb", dir);
        let o = airport(&c).expect("공항철도의 선형이 없다");
        let own = o.stations.iter().find(|s| s.stop.code == "A07").unwrap().d;
        let mut ground = vec![];
        for cell in (-109..=-106).flat_map(|i| (-3..=-1).map(move |j| (i, j))) {
            let b = Batch::new(&c, &kit, "");
            land.sidetracks(&b, cell);
            ground.push(Built::new(&b.finish()));
        }
        for t in (-10..=10).map(|k| f64::from(k) * 5. + 0.7) {
            let d = own + t;
            let axes = road_axes(o, d, false);
            let (low, high) = (axes.iter().copied().fold(f64::INFINITY, f64::min), axes.iter().copied().fold(f64::NEG_INFINITY, f64::max));
            let cuts: Vec<_> = ground.iter().flat_map(|g| g.at(o, d)).collect();
            // 대합실의 뒷벽은 바깥 선로에서 3.55 m, 유리면은 거기서 8.3 m다.
            if let Some(cut) = cuts.iter().find(|[a, b]| b[0] > low - 11.8 && a[0] < low - 3.5) {
                failed.push(format!("{dir:+} 대합실 {t:+}: {cut:.2?}"));
            }
            // 두 섬의 가운데. 계단은 앞뒤로 7 m다.
            for x in [low / 2., (gap_at(o, d) + high) / 2.] {
                if let Some(cut) = cuts.iter().find(|[a, b]| t.abs() < 8. && a[0] < x + 1. && b[0] > x - 1.) {
                    failed.push(format!("{dir:+} 계단 {t:+} {x:.1}: {cut:.2?}"));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
