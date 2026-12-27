//! 폭이 넓은 문형 전철주의 가운데 기둥이 두 승강장 사이의 경부 본선에 서지 않는지 본다.
use crate::{FILES, db};
use seoul_port::course::Course;
use seoul_port::scene::way::gap_at;
use seoul_port::scene::wide_yards::{between_roads, mast_between};
use seoul_port::seoul::network::departure;

#[test]
fn portal_masts_keep_clear_of_the_gyeongbu_roads() {
    let last = FILES.net.iter().find(|l| l.code == "K1S").unwrap().stops.len() - 1;
    for dir in [1., -1.] {
        let (plan, tracks) = departure(&db(), "K1S", if dir > 0. { 0 } else { last }, dir, None, None);
        let c = Course::new(&plan.line, dir, &tracks);
        for code in ["P155", "P157", "P168"] {
            let st = c.stations.iter().find(|s| s.stop.code == code && !s.absent).unwrap();
            let mut middle = f64::INFINITY;
            for t in -60..=60 {
                let d = st.d + t as f64 * 5. * dir;
                let (gap, roads) = (gap_at(&c, d), between_roads(&c, d));
                if gap < 24. || roads.is_empty() {
                    continue;
                }
                let near = |x: f64| roads.iter().map(|r| (r - x).abs()).fold(f64::INFINITY, f64::min);
                middle = middle.min(near(gap / 2.));
                if let Some(x) = mast_between(&c, d, 0., gap) {
                    assert!(near(x) > 2.29, "{code} {dir} {t}: {x} {roads:?}");
                }
            }
            println!("{code} {dir}: 한가운데에 세우면 본선까지 {middle:.2} m");
            assert!(middle < 1.6, "{code}: {middle}");
        }
    }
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
    let trains = ["K1", "K1D"].into_iter().flat_map(|key| [1., -1.].map(|dir| super::land(key, dir).1));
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
