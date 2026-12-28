//! 승강장 밑 계단과 대합실을 위해 땅에 낸 구멍이 하늘에서 보이지 않는지 본다. 계단의
//! 구멍은 선로의 노반이나 승강장 밑에만 있고, 대합실 위에는 지붕 높이로 땅이 덮여 있어야 한다.
use super::{FILES, land, lines};
use seoul_port::course::{Course, Platform};
use seoul_port::material::{Material, Surfaces};
use seoul_port::scene::land::Surface;
use seoul_port::scene::lane_station::on_map;
use seoul_port::scene::pits::{pits, platforms};
use seoul_port::scene::station::Station;
use seoul_port::scene::stations::bridge_hall::under_hall;
use seoul_port::scene::turnout::platform_access;
use seoul_port::scene::way::outer_axis;
use seoul_port::geom::Geometry;
use std::collections::{BTreeMap, HashMap};

/// 땅 한 칸의 크기.
const SIZE: f64 = 4096.;
/// 이 자리에서 가장 높은 땅.
fn top(mesh: &Geometry, x: f64, z: f64) -> Option<f64> {
    let heights = mesh.indices.as_chunks::<3>().0.iter().filter_map(|t| {
        let [a, b, c] = t.map(|i| mesh.vertices[i as usize].p());
        let whole = (b.x - a.x) * (c.z - a.z) - (c.x - a.x) * (b.z - a.z);
        if whole.abs() < 1e-6 {
            return None;
        }
        let v = ((x - a.x) * (c.z - a.z) - (c.x - a.x) * (z - a.z)) / whole;
        let w = ((b.x - a.x) * (z - a.z) - (x - a.x) * (b.z - a.z)) / whole;
        (v >= -1e-6 && w >= -1e-6 && v + w <= 1. + 1e-6).then(|| a.y + (b.y - a.y) * v + (c.y - a.y) * w)
    });
    heights.max_by(f64::total_cmp)
}
/// `d`에서 `across`만큼 옆이 이 역의 승강장 밑인가.
fn under(c: &Course, st: &Platform, d: f64, across: f64) -> bool {
    platforms(c, st).iter().any(|[l, r]| (d - st.d).abs() < st.half + 0.5 && across > l - 0.5 && across < r + 0.5)
}
/// 바깥 선로의 가운데에서 노반이 덮는 폭.
const BED: f64 = 2.;

#[test]
fn holes_stay_below_the_tracks_and_platforms() {
    let mut shown = BTreeMap::new();
    let mut count = 0;
    let mut all = std::collections::BTreeSet::new();
    let keys = lines(&["K1", "K1S", "K1D", "K1G", "K2", "K3", "K4", "Kc", "KcS", "Kd", "Kf", "KfG", "Kh", "Ki", "Ka"]);
    for (key, dir) in keys.iter().flat_map(|key| [(key, 1.), (key, -1.)]) {
        // 앱은 어느 방향에서나 그 노선의 한 장면에서 땅을 판다.
        let (c, land) = land(key, dir);
        let c = c.map();
        let mut tiles = HashMap::new();
        let mut stands = HashMap::new();
        for pit in pits(&c, |x, z| land.ground(x, z)) {
            count += 1;
            let mut bare = 0;
            let at = pit.corners();
            let mix = |i: usize, j: usize, t: f64| [0, 1].map(|k| at[i][k] + (at[j][k] - at[i][k]) * t);
            for n in 0..=20 {
                for m in 0..=8 {
                    let (p, q) = (mix(0, 1, f64::from(n) / 20.), mix(3, 2, f64::from(n) / 20.));
                    let [x, z] = [0, 1].map(|k| p[k] + (q[k] - p[k]) * f64::from(m) / 8.);
                    let st = c.stations.iter().min_by(|a, b| {
                        let far = |d: f64| (c.frame(d).x - x).hypot(c.frame(d).z - z);
                        far(a.d).total_cmp(&far(b.d))
                    });
                    let st = st.unwrap();
                    let d = (-300..=300).map(|k| st.d + f64::from(k) / 2.).min_by(|a, b| {
                        let far = |d: f64| (c.frame(d).x - x).hypot(c.frame(d).z - z);
                        far(*a).total_cmp(&far(*b))
                    });
                    let d = d.unwrap();
                    let f = c.frame(d);
                    let across = f.flat((z - f.z) * f.dx - (x - f.x) * f.dz) * c.layout_sign(d);
                    let (left, right) = (outer_axis(&c, d, -1.) - BED, outer_axis(&c, d, 1.) + BED);
                    // 승강장은 모형을 지은 선형에 있고, 타는 열차의 선형과 길이나 너비가 다를 수 있다.
                    let below = match stands.entry(st.index).or_insert_with(|| on_map(&c, st)) {
                        None => under(&c, st, d, across),
                        Some(stand) => {
                            let home = &stand.home.course;
                            let mut d = stand.home.reference(d);
                            for _ in 0..3 {
                                let f = home.frame(d);
                                d += (x - f.x) * f.dx + (z - f.z) * f.dz;
                            }
                            let f = home.frame(d);
                            under(home, &stand.st, d, f.flat((z - f.z) * f.dx - (x - f.x) * f.dz) * home.layout_sign(d))
                        }
                    };
                    all.insert(format!("{key} {dir} {}", st.stop.name));
                    let over = if below { 0. } else { (left - across).max(across - right) };
                    if let Some(roof) = pit.roof() {
                        // 토막의 둘레는 이웃한 토막과 만나는 자리라 안쪽만 본다.
                        if n % 20 == 0 || m % 8 == 0 {
                            continue;
                        }
                        let tile = ((x / SIZE).floor() as i32, (z / SIZE).floor() as i32);
                        let mesh = tiles.entry(tile).or_insert_with(|| land.surface.mesh(tile));
                        let (ox, oz) = ((f64::from(tile.0) + 0.5) * SIZE, (f64::from(tile.1) + 0.5) * SIZE);
                        let covered = top(mesh, x - ox, z - oz).is_some_and(|y| y >= roof - 0.01);
                        // 계단이 대합실로 들어오는 자리는 승강장이 덮는다.
                        if !covered && !below {
                            bare += 1;
                            shown.insert(format!("{key} {dir} {} 지붕", st.stop.name), (f64::from(bare), d - st.d, land.ground(x, z) - f.y, format!("덮이지 않은 자리, 옆 {across:.1}")));
                        }
                        continue;
                    }
                    if over > 0.05 {
                        let e = shown.entry(format!("{key} {dir} {}", st.stop.name)).or_insert((0f64, 0., 0., String::new()));
                        let ground = land.ground(x, z) - f.y;
                        if over > e.0 {
                            *e = (over, d - st.d, ground, format!("선로 {left:.1}..{right:.1}, 옆 {across:.1}, 승강장 {:?} {:.1}", st.layout, st.edge));
                        }
                    }
                }
            }
        }
    }
    assert!(count > 0, "구멍이 없습니다");
    for (at, (over, d, ground, more)) in &shown {
        println!("{at}: {over:.1} m 밖, {d:.1} m, 땅 {ground:.1}, {more}");
    }
    if std::env::var("RUNS").is_ok() {
        println!("구멍을 낸 역: {}", all.into_iter().collect::<Vec<_>>().join(", "));
    }
    assert!(shown.is_empty(), "구멍이 밖으로 드러난 역 {}", shown.len());
}

/// 대합실을 놓으려고 땅을 판 역에는 그 대합실이 보여야 한다. 그렇지 않으면 승강장 밑이 빈 굴이다.
#[test]
fn a_dug_hall_is_shown() {
    let (mut empty, mut seen) = (std::collections::BTreeSet::new(), 0);
    let keys = lines(&["K1", "K1S", "K1D", "K1G", "K3", "K4", "Kc", "KcS", "Kd", "Kf", "Kh"]);
    for (key, dir) in keys.iter().flat_map(|key| [(key, 1.), (key, -1.)]) {
        let (c, land) = land(key, dir);
        let ground = |x: f64, z: f64| land.ground(x, z);
        let dug: Vec<_> = pits(&c, ground).into_iter().filter(|pit| pit.roof().is_some()).collect();
        for st in c.stations.iter().filter(|st| st.outside && !st.absent) {
            let access = platform_access(&c, st);
            if access != st.d && c.line.code != "Kh" {
                continue;
            }
            let Some(hall) = under_hall(&c, st, &platforms(&c, st), c.line.train.floor - 0.026, access, None) else { continue };
            let middle = hall.place(&c, (hall.a + hall.z) / 2., (hall.left + hall.right) / 2., hall.y);
            if !dug.iter().any(|pit| pit.holds(middle.x, middle.z)) {
                continue;
            }
            seen += 1;
            if !hall.buried(&c, ground) {
                empty.insert(format!("{key} {dir} {} {:?}", st.stop.name, st.platform_depth));
            }
        }
    }
    assert!(seen > 0, "땅을 판 대합실이 없습니다");
    assert!(empty.is_empty(), "땅만 파고 대합실이 없는 역 {empty:?}");
}

/// 지하역의 대합실은 모두 땅에 묻혀 있어야 그려진다. 땅의 표고만 낮추고 역의 높이를 그대로 두면
/// 대합실이 말없이 사라진다. 9호선 여의도가 그랬다.
#[test]
fn every_underground_hall_is_shown() {
    let (mut hidden, mut seen) = (std::collections::BTreeSet::new(), 0);
    let every: Vec<String> = FILES.net.iter().map(|l| l.code.to_string()).collect();
    let keys = lines(&every.iter().map(String::as_str).collect::<Vec<_>>());
    for (key, dir) in keys.iter().flat_map(|key| [(key, 1.), (key, -1.)]) {
        let (c, land) = land(key, dir);
        let kit = Surfaces::open();
        kit.set("Seoul foliage", Material::standard());
        for st in c.stations.iter().filter(|st| !st.outside && !st.absent) {
            let station = Station::new(&c, &kit, st, &FILES.net);
            let Some(upstairs) = &station.upstairs else { continue };
            seen += 1;
            if !upstairs.hall.buried(&c, |x, z| land.ground(x, z)) {
                let f = c.frame(st.d);
                hidden.insert(format!("{key} {dir} {}: 레일 {:.1}, 땅 {:.1}, 대합실 바닥 {:.1}", st.stop.name, f.y, land.ground(f.x, f.z), f.y + upstairs.hall.y));
            }
        }
    }
    println!("대합실 {seen}곳");
    for line in &hidden {
        println!("숨은 대합실 {line}");
    }
    assert!(seen > 0, "지하 대합실이 없습니다");
    assert!(hidden.is_empty(), "그려지지 않는 지하 대합실 {}", hidden.len());
}

/// 구멍을 낸 역의 치수를 적는다.
#[test]
#[ignore = "prints measurements"]
fn sizes() {
    let stop = std::env::var("STOP").unwrap();
    for key in lines(&["K1"]) {
        let (c, land) = land(&key, 1.);
        let st = c.stations.iter().find(|s| *s.stop.name == *stop).unwrap();
        println!("{key} {stop}: {:?} {:?} side {} edge {} depth {:?} platforms {:?}", st.layout, st.siding, st.side, st.edge, st.platform_depth, platforms(&c, st));
        for t in [-20., -10., 0., 7., 15., 25., 34.] {
            let (d, f) = (st.d + t, c.frame(st.d + t));
            let level = |q: f64| {
                let p = c.place(d, q * c.layout_sign(d), 0.);
                let y = land.ground(p.x, p.z) - f.y;
                if land.surface.open(p.x, p.z) { format!("({y:.1})") } else { format!("{y:.1}") }
            };
            println!("  {t}: 선로 {:.1}..{:.1} 땅 {}", outer_axis(&c, d, -1.), outer_axis(&c, d, 1.), (-12..=12).map(|q| format!("{}:{}", q * 2, level(f64::from(q * 2)))).collect::<Vec<_>>().join(" "));
        }
        for pit in pits(&c, |x, z| land.ground(x, z)) {
            let at = pit.corners().map(|[x, z]| {
                let d = (-120..=120).map(|k| st.d + f64::from(k) / 2.).min_by(|a, b| {
                    let far = |d: f64| (c.frame(d).x - x).hypot(c.frame(d).z - z);
                    far(*a).total_cmp(&far(*b))
                }).unwrap();
                let f = c.frame(d);
                [d - st.d, f.flat((z - f.z) * f.dx - (x - f.x) * f.dz) * c.layout_sign(d)]
            });
            if at.iter().all(|[d, q]| d.abs() < 59. && q.abs() < 60.) {
                println!("  구멍 {at:.1?}");
            }
        }
    }
}
