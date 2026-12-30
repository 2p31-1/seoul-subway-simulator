//! 승강장 밑 계단과 대합실을 위해 땅에 낸 구멍이 하늘에서 보이지 않는지 본다. 계단의
//! 구멍은 선로의 노반이나 승강장 밑에만 있고, 대합실 위에는 지붕 높이로 땅이 덮여 있어야 한다.
use super::wells::height;
use super::{Built, FILES, land, lines};
use seoul_port::course::{Course, Platform};
use seoul_port::material::{Material, Surfaces};
use seoul_port::scene::land::Surface;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::lane_station::on_map;
use seoul_port::scene::other_lines::partners;
use seoul_port::scene::pits::{pits, platforms};
use seoul_port::scene::platform_access::{PlatformExit, platform_exits};
use seoul_port::scene::station::Station;
use seoul_port::scene::stations::bridge_hall::{hall_footing, under_hall};
use seoul_port::scene::turnout::platform_access;
use seoul_port::scene::way::{outer_axis, track_section};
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
/// 함께 지은 옆 노선의 승강장 밑인가. 옆 노선의 선형에서 잰다.
fn under_partner(c: &Course, st: &Platform, x: f64, z: f64) -> bool {
    partners(c, &st.stop.name).into_iter().any(|(beside, at)| {
        let mut d = at.d;
        for _ in 0..12 {
            let f = beside.frame(d);
            d += (x - f.x) * f.dx + (z - f.z) * f.dz;
        }
        let f = beside.frame(d);
        under(beside, at, d, f.flat((z - f.z) * f.dx - (x - f.x) * f.dz) * beside.layout_sign(d))
    })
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
                        None => under(&c, st, d, across) || &*st.stop.code == "119" && under_partner(&c, st, x, z),
                        Some(stand) => {
                            let home = &stand.home.course;
                            let mut d = stand.home.reference(d);
                            for _ in 0..3 {
                                let f = home.frame(d);
                                d += (x - f.x) * f.dx + (z - f.z) * f.dz;
                            }
                            let f = home.frame(d);
                            let own = under(home, &stand.st, d, f.flat((z - f.z) * f.dx - (x - f.x) * f.dz) * home.layout_sign(d));
                            own || &*st.stop.code == "119" && under_partner(home, &stand.st, x, z)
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

/// 녹양과 동두천중앙의 승강장 밑 대합실은 옆의 어느 차도에도 들지 않고, 창동에는 승강장 밑 대합실이 없다. 역의 가운데는 두 방향의
/// 정차점 사이다. 한쪽 정차점(열차의 앞머리)에서 재면 대합실이 100 m쯤 밀려 서부로와 큰시장로에 놓인다.
#[test]
fn halls_under_the_platforms_keep_off_the_streets() {
    let mut failed = vec![];
    for (key, dir) in lines(&["K1", "K4"]).iter().flat_map(|key| [(key, 1.), (key, -1.)]) {
        let (c, land) = land(key, dir);
        let mut seen = 0;
        for st in c.stations.iter().filter(|st| ["녹양", "동두천중앙", "창동"].contains(&&*st.stop.name)) {
            seen += 1;
            let hall = under_hall(&c, st, &platforms(&c, st), c.line.train.floor - 0.026, platform_access(&c, st), None);
            if &*st.stop.name == "창동" {
                if hall.is_some() {
                    failed.push(format!("{key} {dir} 창동에 대합실이 놓임"));
                }
                continue;
            }
            let Some(hall) = hall else {
                failed.push(format!("{key} {dir} {}에 대합실이 없음", st.stop.name));
                continue;
            };
            // 벽의 발치는 방의 끝에서 1.7 m까지 나간다(`hall_footing`).
            let (from, to) = (hall.a.min(hall.z) - 1.7, hall.a.max(hall.z) + 1.7);
            let mut least = (f64::INFINITY, [0.; 2]);
            for (n, m) in (0..=60).flat_map(|n| (0..=20).map(move |m| (f64::from(n) / 60., f64::from(m) / 20.))) {
                let p = hall.place(&c, from + (to - from) * n, hall.left + (hall.right - hall.left) * m, hall.y);
                let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
                for id in (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))).flat_map(|c| land.roads.corrected(c).collect::<Vec<_>>()) {
                    let r = &land.roads[id];
                    let (dx, dz) = (r.u - r.x, r.v - r.z);
                    let t = (((p.x - r.x) * dx + (p.z - r.z) * dz) / (dx * dx + dz * dz).max(1e-9)).clamp(0., 1.);
                    let gap = (r.x + dx * t - p.x).hypot(r.z + dz * t - p.z) - r.width / 2.;
                    if !r.bridge && gap < least.0 {
                        least = (gap, [p.x, p.z]);
                    }
                }
            }
            println!("{key} {dir} {}: 가장 가까운 차도까지 {:.1} m {:.0?}", st.stop.name, least.0, least.1);
            if least.0 <= 0. {
                failed.push(format!("{key} {dir} {}: 차도로 {:.1} m 들어감 {:.0?}", st.stop.name, -least.0, least.1));
            }
        }
        assert_eq!(seen, if key == "K1" { 3 } else { 1 }, "{key} {dir}: 볼 역");
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// 도봉, 대방, 대야미의 대합실은 바닥이 길보다 2 m 안팎만 높아 밑으로 차가 지날 수 없다. 옆의 골목과 앞의 지하차도에 들지 않아야 한다.
#[test]
fn low_halls_keep_off_the_roads_beside_and_before_them() {
    let mut failed = vec![];
    for (key, dir) in ["K1", "K4"].into_iter().flat_map(|key| [(key, 1.), (key, -1.)]) {
        let (c, land) = land(key, dir);
        let mut seen = 0;
        for st in c.stations.iter().filter(|st| ["도봉", "대방", "대야미"].contains(&&*st.stop.name)) {
            seen += 1;
            let hall = under_hall(&c, st, &platforms(&c, st), c.line.train.floor - 0.026, platform_access(&c, st), None).expect("대합실");
            let mut least = (f64::INFINITY, [0.; 2]);
            for (n, m) in (0..=60).flat_map(|n| (0..=40).map(move |m| (f64::from(n) / 60., f64::from(m) / 40.))) {
                let p = hall.place(&c, hall.a - 0.2 + (hall.z - hall.a + 1.9) * n, hall.left + (hall.right - hall.left) * m, hall.y);
                let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
                for id in (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))).flat_map(|c| land.roads.corrected(c).collect::<Vec<_>>()) {
                    let r = &land.roads[id];
                    let (dx, dz) = (r.u - r.x, r.v - r.z);
                    let t = (((p.x - r.x) * dx + (p.z - r.z) * dz) / (dx * dx + dz * dz).max(1e-9)).clamp(0., 1.);
                    let gap = (r.x + dx * t - p.x).hypot(r.z + dz * t - p.z) - r.width / 2.;
                    if !r.bridge && gap < least.0 {
                        least = (gap, [p.x, p.z]);
                    }
                }
            }
            println!("{key} {dir} {}: 가장 가까운 차도까지 {:.1} m {:.0?}", st.stop.name, least.0, least.1);
            if least.0 <= 0. {
                failed.push(format!("{key} {dir} {}: 차도로 {:.1} m 들어감 {:.0?}", st.stop.name, -least.0, least.1));
            }
        }
        assert_eq!(seen, if key == "K1" { 2 } else { 1 }, "{key} {dir}: 볼 역");
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// 인천논현의 대합실은 두 차도 위에 떠 있으므로 바닥에서 땅까지 벽을 세우지 않는다. 땅에 선 대야미에는 그 벽이 있다.
#[test]
fn no_wall_closes_the_street_under_the_hall_of_incheon_nonhyeon() {
    let kit = Surfaces::open();
    for (key, name, walled) in [("Kd", "인천논현", false), ("K4", "대야미", true)] {
        for dir in [1., -1.] {
            let (c, land) = land(key, dir);
            let st = c.stations.iter().find(|st| &*st.stop.name == name).unwrap();
            let hall = under_hall(&c, st, &platforms(&c, st), c.line.train.floor - 0.026, platform_access(&c, st), None).expect("대합실");
            let b = Batch::new(&c, &kit, "");
            hall_footing(&b, st, &hall, &|x, z| land.ground(x, z));
            let low = Built::new(&b.finish()).0.iter().flatten().map(|p| f64::from(p[1])).fold(f64::INFINITY, f64::min);
            let floor = c.frame(st.d).y + hall.y;
            assert_eq!(low < floor - 0.5, walled, "{key} {dir} {name}: 가장 낮은 벽 {low:.2}, 바닥 {floor:.2}");
        }
    }
}

/// 인천논현의 역사는 두 차도 위에 떠 있어 그 밑으로 버스가 지난다. 건물의 밑면은 대합실의 바닥보다 0.36 m 낮고, 역의 가운데에서 앞뒤로
/// 34 m 안에 있다. 버스의 높이는 3.5 m 안팎이고, 4.5 m는 도로의 시설 한계다.
#[test]
fn buses_pass_under_the_hall_of_incheon_nonhyeon() {
    const HEADROOM: f64 = 4.5;
    for dir in [1., -1.] {
        let (c, land) = land("Kd", dir);
        let st = c.stations.iter().find(|st| &*st.stop.name == "인천논현").unwrap();
        let hall = under_hall(&c, st, &platforms(&c, st), c.line.train.floor - 0.026, platform_access(&c, st), None).expect("대합실");
        let under = c.frame(st.d).y + hall.y - 0.36;
        // 가장 낮은 곳과, 역의 왼쪽과 오른쪽에서 차도 위에 든 점의 수.
        let (mut least, mut seen) = ((f64::INFINITY, [0.; 2]), [0; 2]);
        for (n, m) in (0..=68).flat_map(|n| (0..=40).map(move |m| (f64::from(n) - 34., f64::from(m) / 40.))) {
            let p = hall.place(&c, st.d + n, hall.left + (hall.right - hall.left) * m, hall.y);
            let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
            for id in (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))).flat_map(|c| land.roads.corrected(c).collect::<Vec<_>>()) {
                let r = &land.roads[id];
                let (dx, dz) = (r.u - r.x, r.v - r.z);
                let t = (((p.x - r.x) * dx + (p.z - r.z) * dz) / (dx * dx + dz * dz).max(1e-9)).clamp(0., 1.);
                if (r.x + dx * t - p.x).hypot(r.z + dz * t - p.z) > r.width / 2. {
                    continue;
                }
                let grade = land.grade.profile(id);
                let room = under - (grade.a + (grade.b - grade.a) * t);
                seen[usize::from(m > 0.5)] += 1;
                if room < least.0 {
                    least = (room, [p.x, p.z]);
                }
            }
        }
        println!("Kd {dir} 인천논현: 가장 낮은 곳 {:.2} m {:.0?}, 차도의 점 {seen:?}", least.0, least.1);
        assert!(seen.iter().all(|n| *n > 0), "Kd {dir}: 밑을 지나는 차도가 없음 {seen:?}");
        assert!(least.0 >= HEADROOM, "Kd {dir}: 역사의 밑이 차도 위 {:.2} m {:.0?}", least.0, least.1);
    }
}

/// 대합실 위를 덮은 흙은 대합실의 끝에서 멈춘다. 예전에는 토막 하나가 더 놓여, 굴봉산역 밑을 지나는 길을 흙벽이 막았다.
#[test]
fn the_land_over_a_hall_ends_with_it() {
    /// 굴봉산역 춘천 쪽 끝의 밑을 지나는 서백길의 한 토막.
    const ROAD: [[f64; 2]; 2] = [[51234., -29515.], [51232., -29537.]];
    let (mut past, mut seen) = (std::collections::BTreeSet::new(), 0);
    let keys = lines(&["K1", "K1S", "K1D", "K1G", "K3", "K4", "Kc", "KcS", "Kd", "Kf", "Kh"]);
    for (key, dir) in keys.iter().flat_map(|key| [(key, 1.), (key, -1.)]) {
        let (c, land) = land(key, dir);
        let lids: Vec<_> = pits(&c, |x, z| land.ground(x, z)).into_iter().filter(|pit| pit.roof().is_some()).collect();
        for st in c.stations.iter().filter(|st| st.outside && !st.absent) {
            let access = platform_access(&c, st);
            if access != st.d && c.line.code != "Kh" {
                continue;
            }
            let Some(hall) = under_hall(&c, st, &platforms(&c, st), c.line.train.floor - 0.026, access, None) else { continue };
            let held = |d: f64| {
                let p = hall.place(&c, d, (hall.left + hall.right) / 2., hall.y);
                lids.iter().any(|pit| pit.holds(p.x, p.z))
            };
            if !held((hall.a + hall.z) / 2.) {
                continue;
            }
            seen += 1;
            assert!(held(hall.z + 1.5), "{key} {dir} {}: 문 앞이 덮이지 않음", st.stop.name);
            if [2.5, 4., 6.].iter().any(|more| held(hall.z + more)) {
                past.insert(format!("{key} {dir} {}", st.stop.name));
            }
        }
        if key == "Kf" {
            let [[x, z], [u, v]] = ROAD;
            let length = (u - x).hypot(v - z);
            let (dx, dz) = ((u - x) / length, (v - z) / length);
            for (t, q) in (0..=20).flat_map(|t| [-2.5, 0., 2.5].map(|q| (length * f64::from(t) / 20., q))) {
                let (x, z) = (x + dx * t - dz * q, z + dz * t + dx * q);
                assert!(!lids.iter().any(|pit| pit.holds(x, z)), "{dir}: 굴봉산역 밑의 길 {t:.0} m, 옆 {q}에 흙이 덮임");
            }
        }
    }
    assert!(seen > 0, "땅을 판 대합실이 없습니다");
    assert!(past.is_empty(), "흙이 대합실보다 더 나간 역 {past:?}");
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

/// 광운대 계단의 디딤판 위, 승강장 바닥 밑에 땅이나 자갈이 없고, 계단 속에 전철주가 서지 않아야 한다. 구멍의
/// 자리(`pits`)가 아니라 역 모형에 놓인 디딤판(`platform_exits`)의 세계 좌표에서 본다. 1호선과 망우선은 어느 장면에서나 두 모형을 함께 지으므로, 한 노선에서
/// 찾은 계단을 모든 계통의 두 방향 장면에서 확인한다.
#[test]
fn nothing_covers_the_stairs_of_gwangun() {
    use seoul_port::scene::seoul_facades::load_seoul_trees;
    const NAME: &str = "광운대";
    /// 토막 하나의 길이. 앱이 선로를 짓는 단위다.
    const SECTION: f64 = 60.;
    /// 정차점에서 살피는 거리. 두 노선의 정차점은 약 73 m 떨어져 있어, 60 m로는 상대 노선의 계단을 보지 못했다.
    const AROUND: f64 = 160.;
    /// 가운데 참 때문에 디딤판이 두 끝을 이은 선에서 벗어나는 높이.
    const LANDING: f64 = 0.35;
    /// 발치 너머 통로의 길이와, 거기서 비어 있어야 하는 높이.
    const PASSAGE: [f64; 2] = [2.4, 2.];
    /// 승강장 바닥 밑에서 이만큼 위까지 한 면으로 뻗은 것은 기둥이다. 난간과 디딤판, 계단의 벽은 이보다 낮다.
    const POST: f64 = 2.5;
    /// 디딤판의 한 점에서 기둥의 면까지. 점의 간격은 좌우 0.4 m 남짓이고 전철주의 굵기는 0.3 m쯤이다.
    const NEAR: f64 = 0.2;
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    // 장면마다 계단이 놓인 자리 둘레의 땅과 선로. 줄기에 붙인 땅은 마지막 것만 남으므로 한 장면씩 짓는다.
    let mut scenes: Vec<(String, Vec<(&str, Vec<[[f64; 3]; 3]>)>)> = vec![];
    // 디딤판마다 자리와, 비어 있어야 하는 가장 낮은 높이와 가장 높은 높이.
    let mut flights: Vec<(String, [f64; 2], Vec<[f64; 4]>)> = vec![];
    for (key, dir) in ["K1", "K1S", "K1D", "KfG"].into_iter().flat_map(|key| [(key, 1.), (key, -1.)]) {
        let (c, land) = land(key, dir);
        let st = c.stations.iter().find(|s| s.stop.name == NAME).unwrap();
        // 전철주는 역의 모형에 들어 있고, 함께 짓는 상대 노선의 모형도 여기에 붙는다.
        let station = Station::new(&c, &kit, st, &FILES.net);
        let down: Vec<PlatformExit> = platform_exits(&c, st).iter().copied().filter(|e| e.end_y < e.y - 4.).collect();
        assert!(!down.is_empty(), "{key} {dir:+}: 내려가는 계단을 찾지 못함");
        for PlatformExit { d, x, y, end_d, end_x, end_y, width, .. } in down {
            let (run, way) = ((end_d - d).abs(), (end_d - d).signum());
            let mut points = vec![];
            for i in 0..=((run + PASSAGE[0]) / 0.2) as usize {
                let u = i as f64 * 0.2;
                let t = (u / run).min(1.);
                let at = d + way * u;
                for side in [-0.8, -0.4, 0., 0.4, 0.8] {
                    let p = c.place(at, x + (end_x - x) * t + side * width / 2., 0.);
                    let foot = p.y + y + (end_y - y) * t;
                    let top = if u > run { foot + PASSAGE[1] } else { p.y + y - 0.05 };
                    points.push([p.x, p.z, foot + LANDING, top]);
                }
            }
            let head = [points[2][0], points[2][1]];
            // 여러 계통이 같은 계단을 쓴다.
            if flights.iter().all(|(_, [x, z], _)| (x - head[0]).hypot(z - head[1]) > 1.) {
                flights.push((format!("{key} {dir:+}"), head, points));
            }
        }
        let here = c.frame(st.d);
        let near = |t: &[[f64; 3]; 3]| {
            let apart = |k: usize, m: f64| t.iter().all(|p| p[k] < m - AROUND) || t.iter().all(|p| p[k] > m + AROUND);
            !apart(0, here.x) && !apart(2, here.z)
        };
        let mut parts: Vec<(&str, Vec<[[f64; 3]; 3]>)> = vec![];
        let mut put = |what: &'static str, list: Vec<[[f64; 3]; 3]>| parts.push((what, list.into_iter().filter(|t| near(t)).collect()));
        let tiles: std::collections::BTreeSet<_> =
            [-AROUND, AROUND].iter().flat_map(|a| [-AROUND, AROUND].map(|b| (((here.x + a) / SIZE).floor() as i32, ((here.z + b) / SIZE).floor() as i32))).collect();
        for tile in tiles {
            let (mesh, middle) = (land.surface.mesh(tile), [tile.0, tile.1].map(|k| (f64::from(k) + 0.5) * SIZE));
            let corner = |i: u32| {
                let p = mesh.vertices[i as usize].p();
                [p.x + middle[0], p.y, p.z + middle[1]]
            };
            put("땅", mesh.indices.as_chunks::<3>().0.iter().map(|t| t.map(corner)).collect());
        }
        let whole = |built: Built| built.0.into_iter().map(|t| t.map(|p| p.map(f64::from))).collect::<Vec<_>>();
        let first = ((st.d - AROUND).max(0.) / SECTION).floor() as usize;
        for i in (first..).take_while(|i| *i as f64 * SECTION < (st.d + AROUND).min(c.length)) {
            let (a, z) = (i as f64 * SECTION, c.length.min((i + 1) as f64 * SECTION));
            put("선로", whole(Built::new(&track_section(&c, &kit, a, z).model)));
        }
        // 역의 모형에는 디딤판과 벽, 난간도 들어 있어 기둥만 견준다.
        let tall = |t: &[[f64; 3]; 3]| t.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max) - t.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min) > POST;
        put("역의 기둥", whole(Built::new(&station.model)).into_iter().filter(tall).collect());
        let (u, v) = ((here.x / 250.).floor() as i32, (here.z / 250.).floor() as i32);
        for cell in (u - 1..=u + 1).flat_map(|i| (v - 1..=v + 1).map(move |j| (i, j))) {
            let b = Batch::new(&c, &kit, "");
            land.sidetracks(&b, cell);
            put("옆 선로", whole(Built::new(&b.finish())));
        }
        for what in ["땅", "선로", "역의 기둥"] {
            assert!(parts.iter().any(|(kind, list)| *kind == what && !list.is_empty()), "{key} {dir:+}: 견줄 {what}이 없음");
        }
        scenes.push((format!("{key} {dir:+}"), parts));
    }
    let found: Vec<_> = flights.iter().map(|(from, [x, z], _)| format!("{from} ({x:.1}, {z:.1})")).collect();
    println!("계단 {}곳: {}", flights.len(), found.join(", "));
    // 1호선의 섬과 상행 승강장, 망우선의 승강장.
    assert!(flights.iter().filter(|f| f.0.starts_with("K1")).count() >= 2 && flights.iter().any(|f| f.0.starts_with("KfG")), "빠진 승강장이 있음");
    let (mut covered, mut seen) = (BTreeMap::new(), 0);
    for (scene, parts) in &scenes {
        for (from, _, points) in &flights {
            let floor = points[0][3];
            for &[x, z, low, high] in points {
                seen += 1;
                // 발치 너머의 통로는 승강장 밑이라 그 위에 기둥이 서도 된다.
                let flight = high > floor - 0.5;
                for (what, list) in parts {
                    // 기둥은 곧게 서서 `height`에 걸리지 않으므로, 바닥 밑에서 바닥 위로 뻗은 면이 가까운지 본다.
                    let posts = list.iter().filter(|t| flight && t.iter().any(|p| p[1] < high) && t.iter().any(|p| p[1] > high + POST));
                    let near = posts.filter(|t| t.iter().any(|p| (p[0] - x).hypot(p[2] - z) < NEAR)).count();
                    if near > 0 {
                        let e = covered.entry(format!("{scene} 장면, {from}의 계단: {what}에 선 기둥")).or_insert((0, 0f64));
                        *e = (e.0 + 1, e.1.max(high + POST - low + LANDING));
                    }
                    if *what == "역의 기둥" {
                        continue;
                    }
                    for y in list.iter().filter_map(|t| height(t, x, z)).filter(|y| *y > low && *y < high) {
                        let e = covered.entry(format!("{scene} 장면, {from}의 계단: {what}")).or_insert((0, 0f64));
                        *e = (e.0 + 1, e.1.max(y - low + LANDING));
                    }
                }
            }
        }
    }
    println!("장면 {}개에서 {seen}점을 봄", scenes.len());
    for (at, (count, deep)) in &covered {
        println!("  덮임 {at} {count}점, 디딤판 위 {deep:.2} m까지");
    }
    assert!(covered.is_empty(), "광운대의 계단을 덮는 곳 {}", covered.len());
}
