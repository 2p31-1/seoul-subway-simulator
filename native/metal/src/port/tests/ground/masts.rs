//! 폭이 넓은 문형 전철주의 가운데 기둥이 두 승강장 사이의 경부 본선에 서지 않는지 본다.
use crate::{FILES, db};
use seoul_port::course::Course;
use seoul_port::scene::way::gap_at;
use seoul_port::scene::wide_yards::{between_roads, mast_between};
use seoul_port::seoul::network::departure;

// 실제 본선과 문형 양끝으로 나눈 빈칸을 모두 대조한다. 동률이면 어느 쪽이든 좋지만
// 가장 가까운 빈칸 한가운데여야 하고, 빈칸이 있을 때 None으로 빠져도 안 된다.
fn check_bay(c: &Course, d: f64, roads: &[f64], lo: f64, hi: f64) -> Option<f64> {
    let middle = (lo + hi) / 2.;
    let mut edges = vec![lo];
    edges.extend(roads.iter().copied().filter(|&x| x > lo + 0.1 && x < hi - 0.1));
    edges.push(hi);
    let gaps = || edges.windows(2).filter(|w| w[1] - w[0] >= 4.6).map(|w| (w[0] + w[1]) / 2.);
    let actual = mast_between(c, d, lo, hi);
    let code = &c.nearest(d).stop.code;
    assert_eq!(actual.is_some(), gaps().next().is_some(), "{code} {} {d} {edges:?}", c.dir);
    if let Some(x) = actual {
        let eps = 1e-9;
        assert!(gaps().any(|p| (p - x).abs() < eps));
        assert!(gaps().all(|p| (x - middle).abs() <= (p - middle).abs() + eps));
        assert!(roads.iter().chain([&lo, &hi]).all(|r| (x - r).abs() + eps >= 2.3), "{code} {} {d} {x} {edges:?}", c.dir);
    }
    actual
}

fn check_portals(c: &Course, center: f64) {
    use seoul_port::scene::catenary::supports_on;
    use seoul_port::scene::road_rail::off_the_road;
    use seoul_port::scene::way::{outer_axis, side_roads};
    use seoul_port::scene::yard_joins::with_joins;
    use seoul_port::seoul::map::l1::{on_loops, open_roads};

    // way에서 전선을 거는 선로를 고른 뒤 support에서 건널목을 비키고 이음을 더한다.
    // portal이 가운데 기둥을 검토하는 이웃 쌍마다 mast_between의 후보를 검사한다.
    let code = &c.nearest(center).stop.code;
    let mut held = 0;
    supports_on(c, center - 300., center + 300., |at, _| {
        let gap = gap_at(c, at);
        let mut live = vec![0., gap];
        live.extend(side_roads(c, at));
        if let Some(lines) = open_roads(c, at) {
            // level_mains는 하행이 같은 높이일 때 그 짝도 함께 건다.
            let own = lines[..2].iter().all(|[x, _]| x.abs() < 0.02 || (x - gap).abs() < 0.02);
            let pair = if on_loops(c, at) { &lines[..] } else if own && lines[2][1].abs() < 1e-6 { &lines[2..] } else { &lines[..2] };
            for [x, _] in pair {
                if live.iter().all(|r| (r - x).abs() > 0.02) {
                    live.push(*x);
                }
            }
        }
        let d = off_the_road(c, at);
        let mut left = outer_axis(c, at, -1.).min(0.) - 2.41;
        let mut right = outer_axis(c, at, 1.).max(gap) + 2.41;
        with_joins(c, d, &mut live, &mut left, &mut right);
        live.sort_by(f64::total_cmp);
        live.dedup_by(|a, b| (*a - *b).abs() < 0.026);
        let roads = between_roads(c, d);
        for pair in live.windows(2).filter(|w| w[1] - w[0] > 7.2) {
            if let Some(x) = check_bay(c, d, &roads, pair[0], pair[1]) {
                assert!(live.iter().all(|r| (x - r).abs() + 1e-9 >= 2.3), "{code} {} {d} {x} {live:?}", c.dir);
                // 선로마다 중심선으로 옮기는 양이 다르다. 배치 좌표의 차와 별도로
                // 전주와 각 선로를 따로 옮겨 장면에서의 수평 거리까지 잰다.
                let place = |q: f64| c.place(d, q * c.layout_sign(d), 0.);
                let post = place(x);
                for &r in live.iter().chain(&roads) {
                    let rail = place(r);
                    let apart = (post.x - rail.x).hypot(post.z - rail.z);
                    assert!(apart + 1e-9 >= 2.3, "{code} {} {d} {pair:?} 기둥 {x} 선로 {r} 이격 {apart} m", c.dir);
                }
                held += 1;
            }
        }
    });
    assert!(held > 0, "{code} {}: 전주 후보 없음", c.dir);
}

fn check_tight_bay(c: &Course, center: f64) {
    // 기존 1.6 m 미만의 위험 반례를 본선 하나의 양쪽에 만든다. 왼편만
    // 4.6 m 경계 안팎으로 1 mm 바꿔, 거절과 안전한 쪽으로의 이동을 모두 확인한다.
    let roads = between_roads(c, center);
    let r = roads[0];
    for width in [4.599, 4.601] {
        let (lo, hi) = (r - width, r + 3.5);
        assert!(((lo + hi) / 2. - r).abs() < 1.6);
        assert_eq!(check_bay(c, center, &roads, lo, hi).is_some(), width > 4.6);
    }
}

#[test]
fn portal_masts_keep_clear_of_the_gyeongbu_roads() {
    let last = FILES.net.iter().find(|l| l.code == "K1S").unwrap().stops.len() - 1;
    for dir in [1., -1.] {
        let (plan, tracks) = departure(&db(), "K1S", if dir > 0. { 0 } else { last }, dir, None, None);
        let c = Course::new(&plan.line, dir, &tracks);
        for (code, count) in [("P155", 4), ("P157", 2), ("P168", 3)] {
            let st = c.stations.iter().find(|s| s.stop.code == code && !s.absent).unwrap();
            let mut middle = f64::INFINITY;
            for t in -60..=60 {
                let d = st.d + t as f64 * 5. * dir;
                let (gap, roads) = (gap_at(&c, d), between_roads(&c, d));
                assert_eq!(roads.len(), count, "{code} {dir} {d}: {roads:?}");
                assert!(gap.is_finite() && gap > 0. && roads.iter().all(|r| r.is_finite()));
                let selected = check_bay(&c, d, &roads, 0., gap);
                if gap >= 24. {
                    // 가장 많은 네 선로로 나눠도 다섯 칸 중 적어도 한 칸은 4.8 m 이상이다.
                    assert!(selected.is_some(), "{code} {dir} {d}: {gap} {roads:?}");
                    for r in roads {
                        middle = middle.min((r - gap / 2.).abs());
                    }
                }
            }
            println!("{code} {dir}: 한가운데에 세우면 본선까지 {middle:.2} m");
            assert!(middle.is_finite(), "{code} {dir}: 넓은 구내 단면 없음");
            // 두정은 실제로 가운데 본선이 있다. 수원은 저상 승강장 네 선로의
            // 중심선을 바로잡은 뒤 문형의 정중앙이 더는 위험 반례가 아니다.
            if code == "P168" {
                assert!(middle < 1.6, "{code} {dir}: {middle}");
            }
            check_tight_bay(&c, st.d);
            check_portals(&c, st.d);
        }
    }
}

/// 두정에서 문형의 가운데 기둥이 지도의 측선과 거기로 나가는 갈래 위에 서지 않는지 본다. 위의 시험은 본선의 표와만 견주어, 표에 없는
/// 측선의 두 레일 사이에 선 기둥을 놓쳤다. 전주의 격자가 어디에 놓이든 맞도록 1 m마다 본다.
#[test]
fn portal_masts_keep_off_the_sidings_of_dujeong() {
    use seoul_port::scene::land::Land;
    use seoul_port::scene::way::side_roads;
    use seoul_port::seoul::map::l1::{crossovers, open_roads};
    // 열차 너비의 반과 받침의 반은 1.93 m다.
    const LEAST: f64 = 2.;
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (c, ground) = super::land("K1S", dir);
        let st = c.stations.iter().find(|s| s.stop.code == "P168" && !s.absent).unwrap();
        let cells = (58..=62).flat_map(|i| (320..=328).map(move |j| (i, j)));
        let rows: Vec<[f64; 4]> = cells.flat_map(|cell| ground.background_tracks(cell)).map(|t| [t.x, t.z, t.u, t.v]).collect();
        let mut seen = [0, 0];
        // 북쪽은 측선이 대피선을 떠난 뒤부터, 남쪽은 줄기의 구내가 끝나기 전까지다. 그 사이에는 승강장이 있다.
        for t in (-500..=-180).chain(170..=290) {
            let d = st.d + f64::from(t) * dir;
            let gap = gap_at(&c, d);
            let mut live = vec![0., gap];
            live.extend(side_roads(&c, d));
            live.extend(open_roads(&c, d).into_iter().flatten().map(|r| r[0]));
            live.sort_by(f64::total_cmp);
            live.dedup_by(|a, b| (*a - *b).abs() < 0.026);
            let leads = crossovers(&c, d);
            for w in live.windows(2).filter(|w| w[1] - w[0] > 7.2) {
                seen[0] += 1;
                let Some(x) = mast_between(&c, d, w[0], w[1]) else { continue };
                seen[1] += 1;
                let p = c.place(d, x * c.layout_sign(d), 0.);
                let off = |r: &[f64; 4]| {
                    let (dx, dz) = (r[2] - r[0], r[3] - r[1]);
                    let k = (((p.x - r[0]) * dx + (p.z - r[1]) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
                    (r[0] + k * dx - p.x).hypot(r[1] + k * dz - p.z)
                };
                let siding = rows.iter().map(off).fold(f64::INFINITY, f64::min);
                let lead = leads.iter().flatten().map(|r| (r - x).abs()).fold(f64::INFINITY, f64::min);
                let road = live.iter().map(|r| (r - x).abs()).fold(f64::INFINITY, f64::min);
                if siding.min(lead).min(road) < LEAST - 1e-6 {
                    failed.push(format!("{dir:+} {t:+} m [{:.1}, {:.1}] 옆 {x:.2} m: 측선까지 {siding:.2}, 갈래까지 {lead:.2}, 문형의 선로까지 {road:.2}", p.x, p.z));
                }
            }
        }
        println!("{dir:+}: 두 선로 사이 {}곳, 기둥 {}곳", seen[0], seen[1]);
        assert!(seen[1] > 100, "{dir:+}: 본 기둥이 {}뿐이다", seen[1]);
    }
    assert!(failed.is_empty(), "{}곳\n{}", failed.len(), failed.join("\n"));
}

/// 지도의 측선이 막힌 끝에 놓인 차막이의 자리인가. 자갈 더미는 끝에서 4.2 m까지 덮는다.
fn at_a_blind_end(x: f64, z: f64) -> bool {
    use seoul_port::scene::siding_map::ends;
    let cells = |q: f64| ((q - 6.) / 250.).floor() as i32..=((q + 6.) / 250.).floor() as i32;
    cells(x).any(|i| cells(z).any(|j| ends((i, j)).iter().any(|e| {
        let (dx, dz) = (x - e.at[0], z - e.at[1]);
        let (along, across) = (dx * e.inward[0] + dz * e.inward[1], dx * e.inward[1] - dz * e.inward[0]);
        (-1. ..5.).contains(&along) && across.abs() < 1.6
    })))
}

/// 용산의 고가로 오르는 선로는 땅까지 찬 옹벽 위에 있다. 지도의 같은 선로를 땅 높이에 한 번 더 놓으면 벽 속에 묻히거나 벽을 뚫고 나온다.
#[test]
fn no_side_track_lies_inside_the_walls_of_the_yongsan_flyover() {
    use seoul_port::material::{Mat, Surfaces};
    use seoul_port::scene::geometry::Batch;
    use seoul_port::scene::yongsan_tracks::yongsan_tracks;
    use std::collections::HashSet;
    let kit = Surfaces::open();
    let mut found = vec![];
    let expresses = super::clearance::seoul_expresses().into_iter().map(|c| super::land_of(&c));
    for ground in expresses.chain([1., -1.].map(|dir| super::land("Kc", dir).1)) {
        let c = &ground.course;
        let hub = yongsan_tracks(c).unwrap();
        let walls: Vec<_> = [&hub.ktx, &hub.spur, &hub.down, &hub.up]
            .iter()
            .flat_map(|r| r.points().iter().filter(|p| p.s < r.bridge_start || p.s >= r.bridge_end + 5.))
            .collect();
        let cells: HashSet<_> = walls.iter().map(|p| ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32)).collect();
        let mut seen = 0;
        for cell in cells {
            let b = Batch::new(c, &kit, "");
            ground.sidetracks(&b, cell);
            let model = b.finish();
            for at in model.draws.iter().filter(|d| d.material == Mat::CHROME).flat_map(|d| d.instances.iter().map(|i| i.columns[3].map(f64::from))) {
                seen += 1;
                let inside = |p: &&&seoul_port::scene::yongsan_tracks::YongsanPoint| {
                    let (dx, dz) = (at[0] - p.x, at[2] - p.z);
                    at[1] < p.y - 1. && (dx * p.dx + dz * p.dz).abs() <= 1.01 && (dx * p.dz - dz * p.dx).abs() < 1.2
                };
                if let Some(p) = walls.iter().find(inside) {
                    found.push(format!("{} {:+}: [{:.1}, {:.1}, {:.1}] 고가의 레일보다 {:.2} m 아래", c.line.code, c.dir, at[0], at[1], at[2], p.y - at[1]));
                }
            }
        }
        println!("{} {:+}: 배경 레일 {seen}개를 봄", c.line.code, c.dir);
        assert!(seen > 0);
    }
    assert!(found.is_empty(), "{}곳\n{}", found.len(), found.join("\n"));
}

/// 용산 고가의 상판은 지도에 짧은 다리로 적혀 있다. 그것을 측선의 다리로 또 놓으면 고가 밑의 땅에 선로가 한 벌 더 생겨
/// 벽 속에 묻히고, 그 전주의 팔이 벽 밖으로 나온다.
#[test]
fn the_decks_of_the_yongsan_flyover_are_not_laid_again_as_side_tracks() {
    use seoul_port::scene::siding_map;
    use seoul_port::scene::yongsan_tracks::yongsan_tracks;
    use std::collections::HashSet;
    let mut found = vec![];
    let expresses = super::clearance::seoul_expresses().into_iter().map(|c| super::land_of(&c));
    for ground in expresses.chain([1., -1.].map(|dir| super::land("Kc", dir).1)) {
        let c = &ground.course;
        let hub = yongsan_tracks(c).unwrap();
        let points: Vec<_> = [&hub.ktx, &hub.spur, &hub.down, &hub.up].iter().flat_map(|r| r.points().iter()).collect();
        let deck = |x: f64, z: f64| {
            points.iter().any(|p| {
                let (dx, dz) = (x - p.x, z - p.z);
                (dx * p.dx + dz * p.dz).abs() <= 1.01 && (dx * p.dz - dz * p.dx).abs() < 1.2
            })
        };
        let cells: HashSet<_> = points.iter().map(|p| ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32)).collect();
        let mapped = cells.iter().flat_map(|cell| siding_map::spans(*cell)).filter(|s| deck((s.row[0] + s.row[2]) / 2., (s.row[1] + s.row[3]) / 2.));
        assert!(mapped.count() > 20, "지도에 고가의 상판이 없음");
        for t in cells.iter().flat_map(|cell| ground.siding_bridges(*cell)) {
            let (x, z) = ((t.x + t.u) / 2., (t.z + t.v) / 2.);
            if deck(x, z) {
                found.push(format!("{} {:+}: [{x:.1}, {:.1}, {z:.1}]", c.line.code, c.dir, (t.y + t.h) / 2. + 0.593));
            }
        }
    }
    assert!(found.is_empty(), "{}곳\n{}", found.len(), found.join("\n"));
}

/// 고가 모형의 KTX 연결선이 북쪽으로 끝나는 자리를 지도의 배경 선로가 이어받는지 본다. 급행에서 4 m쯤이라 여유에 걸려
/// 숨겨지면 선로가 찻길 앞에서 끊긴다.
#[test]
fn the_west_road_runs_on_north_of_namyeong() {
    use seoul_port::scene::land::Land;
    use seoul_port::scene::yongsan_tracks::yongsan_tracks;
    // OSM의 마디.
    const ROAD: [[f64; 2]; 5] = [[-615.1, 2099.8], [-614.4, 2237.], [-614.3, 2269.5], [-614.1, 2309.6], [-613.3, 2345.5]];
    let axis = |z: f64| {
        let w = ROAD.windows(2).find(|w| z >= w[0][1] - 0.1 && z <= w[1][1] + 0.1)?;
        Some(w[0][0] + (w[1][0] - w[0][0]) * (z - w[0][1]) / (w[1][1] - w[0][1]))
    };
    let mut failed = vec![];
    let trains = ["K1", "K1S", "K1D"].into_iter().flat_map(|key| [1., -1.].map(|dir| super::land(key, dir).1));
    for ground in super::clearance::seoul_expresses().into_iter().map(|c| super::land_of(&c)).chain(trains) {
        let c = &ground.course;
        let name = format!("{} {:+}", c.line.code, c.dir);
        let model = yongsan_tracks(c).unwrap().ktx;
        let end = model.point(model.start);
        // 북쪽 끝부터의 칸: z의 두 끝과 레일의 높이.
        let mut rows: Vec<[[f64; 2]; 2]> = (8..=9)
            .flat_map(|j| ground.background_tracks((-3, j)))
            .filter(|t| [[t.x, t.z], [t.u, t.v]].iter().all(|[x, z]| axis(*z).is_some_and(|q| (q - x).abs() < 0.3)))
            .map(|t| if t.z < t.v { [[t.z, t.y + 0.593], [t.v, t.h + 0.593]] } else { [[t.v, t.h + 0.593], [t.z, t.y + 0.593]] })
            .collect();
        rows.sort_by(|a, b| a[0][0].total_cmp(&b[0][0]));
        let mut at = ROAD[0][1];
        for [from, to] in &rows {
            if from[0] > at + 0.1 {
                failed.push(format!("{name}: z {at:.1}~{:.1}에 선로가 없음", from[0]));
            }
            at = at.max(to[0]);
        }
        let level = rows.last().map_or(f64::NAN, |r| r[1][1]);
        println!("{name}: 배경 선로 {}칸, 끝 z {at:.1} 높이 {level:.3}, 모형의 끝 [{:.1}, {:.3}, {:.1}]", rows.len(), end.x, end.y, end.z);
        if (at - end.z).abs() > 0.3 || !((level - end.y).abs() < 0.05) {
            failed.push(format!("{name}: 배경 선로의 끝 z {at:.2} 높이 {level:.3}, 모형의 끝 z {:.2} 높이 {:.3}", end.z, end.y));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// 전차선 기둥의 받침이나 신호기, 표지가 레일 위에 서지 않는지 본다. 배경 선로와 그 기둥까지, 그려진 삼각형만 읽는다.
/// 레일의 머리 위 15 cm에서 2.5 m 사이를 덮는 면이 있으면 그 자리를 적는다.
fn standing_on_rails(name: &str, c: &std::sync::Arc<Course>, ground: &seoul_port::scene::seoul_land::SeoulLand, range: [f64; 2]) -> Vec<String> {
    use super::clearance::Stretch;
    use seoul_port::material::{Mat, Surfaces};
    use seoul_port::scene::geometry::Batch;
    use seoul_port::scene::way::track_section;
    use std::collections::HashMap;
    const SECTION: f64 = 60.;
    const WIDE: f64 = 14.;
    let kit = Surfaces::open();
    let mut cells = HashMap::new();
    let (mut seen, mut found) = (0, vec![]);
    for i in (range[0].max(0.) / SECTION) as usize..(range[1].min(c.length) / SECTION).ceil() as usize {
        let (a, z) = (i as f64 * SECTION, c.length.min((i + 1) as f64 * SECTION));
        if z - a < 1. || c.tunnel((a + z) / 2.) {
            continue;
        }
        let mut parts = vec![Stretch::new(&track_section(c, &kit, a, z).model, c, a, z)];
        let mut near: Vec<(i32, i32)> = [a, (a + z) / 2., z].iter().flat_map(|d| {
            let p = c.frame(*d);
            [-WIDE, WIDE].map(|e| (((p.x + e) / 250.).floor() as i32, ((p.z + e) / 250.).floor() as i32))
        }).collect();
        near.sort_unstable();
        near.dedup();
        for cell in near {
            let model = cells.entry(cell).or_insert_with(|| {
                let b = Batch::new(&ground.course, &kit, "");
                ground.sidetracks(&b, cell);
                b.finish()
            });
            parts.push(Stretch::new(model, c, a, z));
        }
        let mut last: Vec<(f64, f64)> = vec![];
        for k in 0..((z - a) / 0.3) as usize {
            let d = a + 0.15 + k as f64 * 0.3;
            let rails: Vec<[f64; 2]> = parts.iter().flat_map(|p| p.rails(d)).filter(|r| r[0].abs() < WIDE).collect();
            seen += rails.len();
            // 재질의 값까지 적는다. 이름은 원본에서 같은 값을 내는 글자를 찾으면 된다.
            let over: Vec<_> = parts.iter().enumerate().flat_map(|(i, p)| {
                let kinds = std::cell::RefCell::new(vec![]);
                p.across(d, |m| {
                    if m != Mat::CHROME && m != Mat::RAIL_WEB && !kinds.borrow().contains(&m) {
                        kinds.borrow_mut().push(m);
                    }
                    false
                });
                let kinds = kinds.into_inner();
                kinds.into_iter().flat_map(|kind| p.across(d, |m| m == kind).into_iter().map(move |cut| (cut, kind, i > 0))).collect::<Vec<_>>()
            }).collect();
            for [x, y] in rails {
                let Some((top, left, right, kind, back)) = over.iter().filter(|([p, q], ..)| p[0] < x && q[0] > x).map(|&([p, q], kind, back)| (p[1] + (q[1] - p[1]) * (x - p[0]) / (q[0] - p[0]) - y, p[0], q[0], kind, back)).find(|t| (0.15..2.5).contains(&t.0)) else { continue };
                // 한 물건은 한 번만 적는다.
                let known = last.iter().any(|(at, side)| d - at < 0.7 && (side - x).abs() < 0.3);
                // 지도의 측선이 막힌 끝에는 차막이가 그 선로의 레일 위에 놓인다.
                let q = c.place(d, x * c.layout_sign(d), 0.);
                if back && at_a_blind_end(q.x, q.z) {
                    continue;
                }
                last.push((d, x));
                if !known {
                    let (p, st) = (c.frame(d), c.nearest(d));
                    found.push(format!("{name}: {} {:+.1} m [{:.1}, {:.1}] 옆 {x:+.2} m의 레일 위 {top:.2} m, 면 {left:+.2}~{right:+.2} m, {kind:?}{}", st.stop.name, (d - st.d) * c.dir, p.x, p.z, if back { ", 배경 선로" } else { "" }));
                }
            }
        }
    }
    println!("{name}: 레일의 단면 {seen}개를 봄, 위에 선 것 {}개", found.len());
    assert!(seen > 0, "{name}: 본 레일이 없습니다");
    found
}

/// 서울역 남쪽 건넘선의 추가 받침이 완행 레일에 걸렸다. 각 열차의 60 m 토막을 그대로 짓고,
/// 같은 전주의 양쪽 기초와 상부가 남았는지는 두 방향이 공유하는 단면에서 잰다.
#[test]
fn seoul_express_portals_clear_the_neighbouring_rails() {
    use super::clearance::Stretch;
    use seoul_port::material::{Mat, Surfaces};
    use seoul_port::scene::catenary::supports_on;
    use seoul_port::scene::off_tracks::on_siding;
    use seoul_port::scene::road_rail::off_the_road;
    use seoul_port::scene::stations::neighbour::level_roads;
    use seoul_port::scene::way::track_section;
    use seoul_port::seoul::map::l1::{bay_roads, seoul_bay};

    let kit = Surfaces::open();
    let mut found = vec![];
    for c in super::clearance::seoul_expresses() {
        let booked = c.track.service.as_ref().and_then(|s| s.booking.as_ref()).unwrap();
        let name = booked.run.number.as_str();
        assert_eq!(name, if c.dir > 0. { "K1945" } else { "K1902" });
        let ground = super::land_of(&c);
        let map = c.map();
        let target = seoul_bay(&c).unwrap().d + c.dir * 407.;
        // Lane::reference는 선로 길이에서 빼므로 상행과 기준 거리 사이에 양방향으로 쓴다.
        let reference = |d| c.track.lane.as_ref().map_or(d, |lane| lane.reference(d));
        let mut posts = vec![];
        supports_on(&map, reference(target) - 2., reference(target) + 2., |d, i| posts.push((off_the_road(&map, d), i)));
        assert_eq!(posts.len(), 1, "{name} 서울역 건넘선의 받침 {posts:?}");
        let (d, i) = posts[0];
        assert!(i.fract() != 0., "{name} 추가 받침 없음");
        // 상행도 실제로 읽는 토막을 먼저 고른 뒤 그 양 끝을 하행 기준으로 옮긴다.
        let a = (reference(d) / 60.).floor() * 60.;
        let z = a + 60.;
        found.extend(standing_on_rails(name, &c, &ground, [a, z]));
        let (p, q) = (reference(a), reference(z));
        let part = Stretch::new(&track_section(&c, &kit, a, z).model, &map, p.min(q), p.max(q));
        let heads = part.rails(d);
        assert!(heads.iter().any(|[x, y]| (-14. ..-10.).contains(x) && y.abs() < 0.15), "{name} 완행 레일 없음 {heads:?}");
        let mut roads = bay_roads(&map, d);
        assert!(!roads.is_empty());
        roads.extend(level_roads(&map, d));
        let steel = part.across(d, |m| m == Mat::BASE);
        for side in [-1., 1.] {
            // mast_foot의 윗면(0.72 × 0.8 m) 한 삼각형으로 축을 찾는다. 다른 콘크리트와 합치지 않는다.
            let axis = part.pieces.iter().filter(|p| p.material == Mat::CEMENT).find_map(|p| {
                if !p.at.iter().all(|[at, x, y]| x * side > 0. && ((at - d).abs() - 0.4).abs() < 0.02 && (y - 0.591).abs() < 0.01) {
                    return None;
                }
                let (lo, hi) = p.at.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), [_, x, _]| (lo.min(*x), hi.max(*x)));
                ((hi - lo - 0.72).abs() < 0.02).then_some((lo + hi) / 2.)
            });
            let x = axis.unwrap_or_else(|| panic!("{name} 전주 {i} 방향 {side:+}의 기초 없음"));
            let held = |height: f64| steel.iter().any(|[u, v]| {
                (u[0] - x).abs() < 0.36 && (v[0] - x).abs() < 0.36 && (u[1] - height) * (v[1] - height) <= 0.
            });
            assert!(held(0.617) && held(5.), "{name} 전주 {x:.2} 받침판·기둥 없음");
            let gap = roads.iter().map(|r| (r - x).abs()).fold(f64::INFINITY, f64::min);
            println!("{name} 받침 {i} 옆 {x:.2} m, 가장 가까운 선로까지 {gap:.2} m");
            assert!(gap >= 2.2 && !on_siding(&map, d, x), "{name} 전주 {x:.2} 선로 {roads:.2?}");
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn nothing_stands_on_a_rail_before_the_seoul_express() {
    let mut found = vec![];
    for c in super::clearance::seoul_expresses() {
        let ground = super::land_of(&c);
        let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
        let (a, z) = (at("133"), at("P142"));
        found.extend(standing_on_rails(&format!("서울 급행 {:+}", c.dir), &c, &ground, [a.min(z), a.max(z)]));
    }
    assert!(found.is_empty(), "{}곳\n{}", found.len(), found.join("\n"));
}

/// `c`의 장면에서 역의 앞뒤(하행으로 잰 거리)에 그려진 선로마다, 두 레일 사이에 콘크리트의 기초가 서 있는 자리. 위의 시험은 레일의
/// 머리 위만 보아, 0.72 m 너비의 기초가 두 레일 사이 한가운데에 서면 놓친다.
fn standing_between_rails(name: &str, c: &std::sync::Arc<Course>, ground: &seoul_port::scene::seoul_land::SeoulLand, ends: [f64; 2]) -> Vec<String> {
    use super::clearance::Stretch;
    use seoul_port::material::{Mat, Surfaces};
    use seoul_port::scene::geometry::Batch;
    use seoul_port::scene::way::track_section;
    use std::collections::HashMap;
    const SECTION: f64 = 60.;
    const WIDE: f64 = 24.;
    /// 선로의 가운데에서 레일의 가운데까지.
    const HALF: f64 = 0.75;
    let kit = Surfaces::open();
    let st = c.stations.iter().find(|s| &*s.stop.name == name && !s.absent).unwrap();
    let [p, q] = ends.map(|t| st.d + t * c.dir);
    let (lo, hi) = (p.min(q).max(0.), p.max(q).min(c.length));
    let mut cells = HashMap::new();
    let (mut seen, mut found) = (0, vec![]);
    for i in (lo / SECTION) as usize..(hi / SECTION).ceil() as usize {
        let (a, z) = (i as f64 * SECTION, c.length.min((i + 1) as f64 * SECTION));
        let mut parts = vec![Stretch::new(&track_section(c, &kit, a, z).model, c, a, z)];
        let mut near: Vec<(i32, i32)> = [a, (a + z) / 2., z].iter().flat_map(|d| {
            let p = c.frame(*d);
            [-WIDE, WIDE].into_iter().flat_map(move |e| [-WIDE, WIDE].map(|f| (((p.x + e) / 250.).floor() as i32, ((p.z + f) / 250.).floor() as i32)))
        }).collect();
        near.sort_unstable();
        near.dedup();
        for cell in near {
            let model = cells.entry(cell).or_insert_with(|| {
                let b = Batch::new(&ground.course, &kit, "");
                ground.sidetracks(&b, cell);
                b.finish()
            });
            parts.push(Stretch::new(model, c, a, z));
        }
        let mut last: Vec<(f64, f64)> = vec![];
        for k in 0..((z - a) / 0.3) as usize {
            let d = a + 0.15 + k as f64 * 0.3;
            let rails: Vec<[f64; 2]> = parts.iter().flat_map(|p| p.rails(d)).filter(|r| r[0].abs() < WIDE).collect();
            let blocks: Vec<_> = parts.iter().flat_map(|p| p.across(d, |m| m == Mat::CEMENT)).filter(|[p, q]| q[0] - p[0] > 0.05).collect();
            for [x, y] in &rails {
                // 표준궤의 짝이 되는 레일.
                let Some([far, _]) = rails.iter().find(|r| (r[0] - x - 2. * HALF).abs() < 0.08 && (r[1] - y).abs() < 0.1) else { continue };
                seen += 1;
                let middle = (x + far) / 2.;
                let on = |[p, q]: &&[[f64; 2]; 2]| q[0] > middle - HALF && p[0] < middle + HALF && (0.15..2.5).contains(&(p[1].max(q[1]) - y));
                let Some([p, q]) = blocks.iter().find(on) else { continue };
                let at = c.place(d, middle * c.layout_sign(d), 0.);
                if at_a_blind_end(at.x, at.z) {
                    continue;
                }
                // 한 물건은 한 번만 적는다.
                if !last.iter().any(|(was, side)| d - was < 0.7 && (side - middle).abs() < 0.3) {
                    found.push(format!("{name} {:+}: {:+.1} m [{:.1}, {:.1}] 옆 {middle:+.2} m의 선로에 {:+.2}~{:+.2} m, 레일 위 {:.2} m", c.dir, (d - st.d) * c.dir, at.x, at.z, p[0], q[0], p[1].max(q[1]) - y));
                }
                last.push((d, middle));
            }
        }
    }
    println!("{name} {:+}: 선로의 단면 {seen}개를 봄, 두 레일 사이에 선 것 {}개", c.dir, found.len());
    assert!(seen > 1000, "{name}: 본 선로가 {seen}뿐입니다");
    found
}
/// 구내가 넓은 네 역의 문형 기둥과 전주는 어느 선로의 두 레일 사이에도 서지 않는다. 두정에서는 문형의 가운데 기둥이 +216 m의 측선에 섰다.
#[test]
fn no_footing_stands_between_the_rails_of_four_yards() {
    let mut found = vec![];
    for (key, places) in [("K1S", &[("두정", [-530., 300.]), ("천안", [-660., 460.]), ("의왕", [-400., 400.])][..]), ("K1", &[("석계", [-400., 400.])][..])] {
        for dir in [1., -1.] {
            let (c, ground) = super::land(key, dir);
            for (name, ends) in places {
                found.extend(standing_between_rails(name, &c, &ground, *ends));
            }
        }
    }
    assert!(found.is_empty(), "{}곳\n{}", found.len(), found.join("\n"));
}

#[test]
#[ignore = "한 지도로 옮긴 1호선과 2호선의 토막을 모두 짓는다"]
fn nothing_stands_on_a_rail_of_the_shared_lines() {
    let mut found = vec![];
    for key in super::lines(&["K1", "K1S", "K1D", "K1G", "K2", "K2S", "K2D"]) {
        for dir in [1., -1.] {
            let (c, ground) = super::land(&key, dir);
            let range = [0., c.length];
            found.extend(standing_on_rails(&format!("{key} {dir:+}"), &c, &ground, range));
        }
    }
    assert!(found.is_empty(), "{}곳\n{}", found.len(), found.join("\n"));
}

/// 상봉의 간선 섬은 본선의 옆 선로 바로 뒤에 있다. 그 선로를 비킨 전주가 승강장의 노란 띠 위에 섰다.
#[test]
fn no_mast_stands_on_the_mainline_island_at_sangbong() {
    use super::clearance::Stretch;
    use seoul_port::material::Surfaces;
    use seoul_port::scene::stations::mainline_islands::on_mainline_island;
    use seoul_port::scene::way::track_section;
    let kit = Surfaces::open();
    let mut found = vec![];
    for (key, dir) in [("Kc", 1.), ("Kc", -1.), ("Kf", 1.), ("Kf", -1.)] {
        let c = super::land(key, dir).0;
        let st = c.stations.iter().find(|s| &*s.stop.name == "상봉" && !s.absent).unwrap();
        let mut seen = 0;
        for i in ((st.d - 420.).max(0.) / 60.) as usize..((st.d + 420.).min(c.length) / 60.) as usize {
            let (a, z) = (i as f64 * 60., (i + 1) as f64 * 60.);
            let part = Stretch::new(&track_section(&c, &kit, a, z).model, &c, a, z);
            for p in &part.pieces {
                // 전주의 몸통: 승강장의 바닥보다 높고 지붕보다 낮다.
                let [d, x, y] = [0, 1, 2].map(|k| p.at.iter().map(|q| q[k]).sum::<f64>() / 3.);
                if !(1. ..4.).contains(&y) {
                    continue;
                }
                seen += 1;
                let q = c.place(d, x * c.layout_sign(d), 0.);
                if on_mainline_island(q.x, q.z, 0.) {
                    found.push(format!("{key} {dir:+}: {:+.0} m, 옆 {x:+.2} m [{:.1}, {:.1}] {:?}", (d - st.d) * c.dir, q.x, q.z, p.material));
                }
            }
        }
        println!("{key} {dir:+}: 면 {seen}개를 봄");
        assert!(seen > 0);
    }
    assert!(found.is_empty(), "{}곳\n{}", found.len(), found[..found.len().min(20)].join("\n"));
}
