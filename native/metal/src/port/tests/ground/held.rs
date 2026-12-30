//! 급행을 먼저 보내는 완행이 자기 장면에서 레일 위를 달리는지 본다. 그 대피선은 줄기가 그리지 않고 지도의 측선으로 놓이므로
//! `own_road`처럼 선로 토막만 읽어서는 보이지 않는다. 열차의 선형으로 앱과 같은 땅을 짓고, 그 땅이 그리는 측선의 자리와 높이를
//! 열차가 달리는 자리에서 잰다.
use super::clearance::Stretch;
use super::{FILES, db, land, land_of};
use seoul_port::course::Course;
use seoul_port::scene::land::Surface;
use seoul_port::material::{Mat, Surfaces, mat};
use seoul_port::scene::ballast::SHOULDER;
use seoul_port::scene::byeongjeom_dive::on_roof;
use seoul_port::scene::other_lines::{axis, line_code, other_roads, rise, settle};
use seoul_port::scene::rail_ground::rail_decks;
use seoul_port::scene::way::{common, gap_at, track_section};
use seoul_port::scene::yard_joins::{join_offset, joins_between};
use seoul_port::seoul::city;
use seoul_port::seoul::map::l1::{Stance, crossovers, held_ends, held_road, held_stances, passing_mains};
use seoul_port::seoul::network::departure;
use seoul_port::seoul::service::{Booking, read_runs, runs_file};
use seoul_port::seoul::trunk::{Home, on_trunk};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// 본선에서 이보다 가까운 곳은 지도의 조각 대신 이음이 그린다. 조각이 가려지는 5.8 m보다 조금 넓다.
const APART: f64 = 7.;
const STEP: f64 = 4.;
/// 역에서 대피선이 끝나는 데까지보다 멀다.
const REACH: f64 = 860.;

#[test]
fn a_local_on_a_refuge_road_has_its_rails_on_the_ground() {
    let db = db();
    let names: Vec<String> = db.route("K1S").stops.iter().map(|s| s.name.clone()).collect();
    let stops: Vec<&str> = names.iter().map(String::as_str).collect();
    let (mut seen, mut bad) = (HashSet::new(), vec![]);
    for day in [0., 1.] {
        let runs = read_runs(&city::read(&format!("data/{}", runs_file("K1S", day))).unwrap(), "K1S").unwrap();
        for run in runs.iter().filter(|r| r.key == "K1S") {
            // 수원의 대피선은 줄기가 그린다.
            let held = held_stances("K1S", &stops, run).into_iter().filter(|s| s.name != "수원");
            let fresh: Vec<_> = held.filter(|s| seen.insert((s.name, s.down))).collect();
            if fresh.is_empty() {
                continue;
            }
            let booking = Booking { run: run.clone(), day, at: 0, runs: runs.clone() };
            let (plan, tracks) = departure(&db, "K1S", run.calls[0].station as usize, run.dir, Some(&booking), None);
            let c = Arc::new(Course::new(&plan.line, run.dir, &tracks));
            let (land, own) = (land_of(&c), c.map());
            for stance in fresh {
                let st = c.stations.iter().find(|s| s.stop.name == stance.name).unwrap();
                let (mut count, mut bare, mut buried) = (0, vec![], vec![]);
                for t in (0..).map(|i| f64::from(i) * STEP - REACH).take_while(|t| *t <= REACH) {
                    let d = st.d + t;
                    let at = if run.dir > 0. { d } else { c.length - d };
                    let Some((on, _)) = on_trunk(&own.track.trunks, at).filter(|(on, w)| *w == 1. && on.one_stop()) else { continue };
                    // 줄기에서 본 이 열차의 좌우 거리와, 같은 방향의 본선.
                    let (trunk, there) = (&on.course, on.at(at));
                    let (p, q) = (c.frame(d), trunk.frame(there));
                    let x = q.flat((p.z - q.z) * q.dx - (p.x - q.x) * q.dz) * trunk.layout_sign(there);
                    let main = if stance.down { 0. } else { gap_at(trunk, there) };
                    if (x - main).abs() < APART {
                        continue;
                    }
                    count += 1;
                    if !land.siding_drawn([p.x, p.z], [p.y - 0.15, p.y + 0.15], 0.8) {
                        bare.push(t);
                    }
                    if land.ground(p.x, p.z) > p.y - 0.3 {
                        buried.push(t);
                    }
                }
                let what = format!("{} {}", stance.name, run.number);
                println!("{what}: {count}점, 레일 없음 {}, 땅에 묻힘 {}", bare.len(), buried.len());
                assert!(count > 100, "{what}: {count}");
                for (name, list) in [("레일 없음", bare), ("땅에 묻힘", buried)] {
                    if let (Some(a), Some(z)) = (list.first(), list.last()) {
                        bad.push(format!("{what} {name} {a:+.0}~{z:+.0} m 안의 {}점", list.len()));
                    }
                }
            }
        }
    }
    assert_eq!(seen.len(), 6, "{seen:?}");
    assert!(bad.is_empty(), "{bad:#?}");
}

/// 대피선에 놓인 측선의 토막은 두 끝뿐 아니라 그 사이의 레일도 열차가 달리는 자리에 있다. 위의 시험은 레일이 아니라 두 끝을 잇는
/// 곧은 줄을 0.8 m까지, 아래의 시험은 0.3 m까지 보아, 분기기의 둘레에서 레일이 0.18 m까지 벗어난 것을 지나쳤다. 거기서 갈라지거나
/// 이음으로 이어지는 토막도 마디에서 꺾이지 않고 열차의 방향으로 떠난다.
#[test]
fn the_rails_of_a_refuge_road_bend_with_the_trains() {
    /// 열차의 가운데와 레일의 가운데 사이.
    const NEAR: f64 = 0.06;
    /// 토막의 끝이 대피선에 놓인 것으로 보는 거리.
    const ON: f64 = 0.05;
    /// 마디에서 레일과 열차의 방향이 이루는 각의 사인. 0.6도쯤이다.
    const KINK: f64 = 0.01;
    /// 갈라지는 토막이 열차의 방향과 이루는 각이 이보다 크면 분기기로 보지 않는다. 8도이고, 그 안에서는 접선을 다 돌린다
    /// (siding_curve.rs의 `way_along`).
    const LEAD: f64 = 0.139;
    let db = db();
    let names: Vec<String> = db.route("K1S").stops.iter().map(|s| s.name.clone()).collect();
    let stops: Vec<&str> = names.iter().map(String::as_str).collect();
    let (mut seen, mut bad) = (HashSet::new(), vec![]);
    for day in [0., 1.] {
        let runs = read_runs(&city::read(&format!("data/{}", runs_file("K1S", day))).unwrap(), "K1S").unwrap();
        for run in runs.iter().filter(|r| r.key == "K1S") {
            let held = held_stances("K1S", &stops, run).into_iter().filter(|s| s.name != "수원");
            let fresh: Vec<Stance> = held.filter(|s| seen.insert((s.name, s.down))).collect();
            if fresh.is_empty() {
                continue;
            }
            let booking = Booking { run: run.clone(), day, at: 0, runs: runs.clone() };
            let (plan, tracks) = departure(&db, "K1S", run.calls[0].station as usize, run.dir, Some(&booking), None);
            let c = Arc::new(Course::new(&plan.line, run.dir, &tracks));
            let land = land_of(&c);
            for stance in fresh {
                let what = format!("{} {}", stance.name, run.number);
                let st = c.stations.iter().find(|s| s.stop.name == stance.name).unwrap();
                let (mut pieces, mut long, mut most) = (HashSet::new(), 0., 0_f64);
                for t in (0..).map(|i| f64::from(i) * 5. - REACH).take_while(|t| *t <= REACH) {
                    // 열차의 거리와, 거기서 옆으로 떨어진 거리.
                    let beside = |[x, z]: [f64; 2]| {
                        let d = settle(&c, st.d + t, x, z);
                        let p = c.frame(d);
                        [d, p.flat((z - p.z) * p.dx - (x - p.x) * p.dz)]
                    };
                    let p = c.frame(st.d + t);
                    for road in land.sidings_about([p.x, p.z], 3.) {
                        if !pieces.insert(road.row.map(f64::to_bits)) {
                            continue;
                        }
                        let [x, z, u, v] = road.row;
                        let ends = [beside([x, z]), beside([u, v])];
                        let length = (u - x).hypot(v - z);
                        for (k, [d, q]) in ends.into_iter().enumerate() {
                            if q.abs() > ON {
                                continue;
                            }
                            let (from, to) = (c.frame(d - 0.5), c.frame(d + 0.5));
                            let (dx, dz) = (to.x - from.x, to.z - from.z);
                            let off = |[a, b]: [f64; 2]| ((a * dz - b * dx) / dx.hypot(dz)).abs();
                            if off([(u - x) / length, (v - z) / length]) < LEAD && off(road.curve.way(k as f64)) > KINK {
                                bad.push(format!("{what} {:+.0} m의 마디에서 꺾임", d - st.d));
                            }
                        }
                        if ends.iter().any(|[_, q]| q.abs() > ON) {
                            continue;
                        }
                        long += length;
                        let inside = (1..20).map(|k| beside(road.curve.at(f64::from(k) / 20.)));
                        let [d, q] = inside.max_by(|a, b| a[1].abs().total_cmp(&b[1].abs())).unwrap();
                        most = most.max(q.abs());
                        if q.abs() > NEAR {
                            bad.push(format!("{what} {:+.0} m의 레일이 {q:+.2} m 벗어남", d - st.d));
                        }
                    }
                }
                println!("{what}: 대피선에 놓인 토막 {long:.0} m, 가장 크게 벗어난 거리 {most:.3} m");
                assert!(long > 400., "{what}: {long}");
            }
        }
    }
    assert_eq!(seen.len(), 6, "{seen:?}");
    assert!(bad.is_empty(), "{bad:#?}");
}

/// 병점의 상행 대피선에 놓인 측선은 신창 열차에서 보든 서동탄 열차에서 보든 같은 곡선이다. 두 장면에서 가려지는 이웃이 달라도 그렇다.
#[test]
fn the_refuge_road_at_byeongjeom_bends_alike_in_both_scenes() {
    let db = db();
    let [trunk, _] = db.trunk("K1S");
    let st = trunk.stations.iter().find(|s| s.stop.name == "병점").unwrap();
    // 두 끝이 대피선에 놓인 토막의 [한 끝, 가운데, 다른 끝].
    let [one, other] = ["K1S", "K1D"].map(|key| {
        let (_, land) = land(key, 1.);
        let (mut pieces, mut out) = (HashSet::new(), vec![]);
        for t in (-460..=200).step_by(5).map(f64::from) {
            let d = st.d + t;
            let Some(road) = held_road(&trunk, d, true) else { continue };
            let p = trunk.place(d, road * trunk.layout_sign(d), 0.);
            for road in land.sidings_about([p.x, p.z], 3.) {
                let on = |at: [f64; 2]| {
                    let d = settle(&trunk, d, at[0], at[1]);
                    let p = trunk.frame(d);
                    let x = p.flat((at[1] - p.z) * p.dx - (at[0] - p.x) * p.dz) * trunk.layout_sign(d);
                    held_road(&trunk, d, true).is_some_and(|road| (road - x).abs() < 0.05)
                };
                let [x, z, u, v] = road.row;
                if on([x, z]) && on([u, v]) && pieces.insert(road.row.map(f64::to_bits)) {
                    out.push([0., 0.5, 1.].map(|t| road.curve.at(t)));
                }
            }
        }
        out
    });
    let away = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]);
    let (mut both, mut bad) = (0, vec![]);
    for a in &one {
        let Some(b) = other.iter().find(|b| away(a[0], b[0]) < 0.05 && away(a[2], b[2]) < 0.05) else { continue };
        both += 1;
        if away(a[1], b[1]) > 0.05 {
            bad.push(format!("{:.1?}: {:.2} m", a[1], away(a[1], b[1])));
        }
    }
    println!("K1S {}, K1D {}, 두 장면에 다 있는 것 {both}", one.len(), other.len());
    assert!(both > 20, "{both}");
    assert!(bad.is_empty(), "{bad:#?}");
}

/// 대피선으로 드나드는 두 끝에서도 완행이 레일 위를 달린다. 본선 가까이에서는 이음이 레일을 놓는다. 선로 토막은 모두 줄기에서
/// 짓고, 첨단은 표의 대피선이 본선에 닿는 자리에 있다.
#[test]
fn a_local_goes_onto_a_refuge_road_along_its_points() {
    /// 토막의 길이(scene/world/stream.rs의 `SECTION`).
    const SECTION: f64 = 60.;
    /// 본선에 이만큼 다가간 데부터는 레일이 열차 밑에 꼭 맞아야 한다. 조각은 접촉한계(seoul_land.rs의 `runs_beside`, 3.55 m)까지
    /// 그려지고 그 안에는 이음만 있으므로, 여기서도 둘 가운데 하나가 맞으면 된다.
    const CLOSE: f64 = 4.;
    const EXACT: f64 = 0.2;
    /// 대피선의 어디서나 열차의 가운데와 레일의 가운데가 이보다 가깝다. 측선의 곧은 칸이 굽은 선로에서 벗어나는 몫이 들어 있다.
    const MIDDLE: f64 = 0.3;
    let db = db();
    let names: Vec<String> = db.route("K1S").stops.iter().map(|s| s.name.clone()).collect();
    let stops: Vec<&str> = names.iter().map(String::as_str).collect();
    let (mut seen, mut bad) = (HashSet::new(), vec![]);
    for day in [0., 1.] {
        let runs = read_runs(&city::read(&format!("data/{}", runs_file("K1S", day))).unwrap(), "K1S").unwrap();
        for run in runs.iter().filter(|r| r.key == "K1S") {
            let held = held_stances("K1S", &stops, run).into_iter().filter(|s| s.name != "수원");
            let fresh: Vec<Stance> = held.filter(|s| seen.insert((s.name, s.down))).collect();
            if fresh.is_empty() {
                continue;
            }
            let booking = Booking { run: run.clone(), day, at: 0, runs: runs.clone() };
            let (plan, tracks) = departure(&db, "K1S", run.calls[0].station as usize, run.dir, Some(&booking), None);
            let c = Arc::new(Course::new(&plan.line, run.dir, &tracks));
            let (land, own) = (land_of(&c), c.map());
            for stance in fresh {
                let what = format!("{} {}", stance.name, run.number);
                let st = c.stations.iter().find(|s| s.stop.name == stance.name).unwrap();
                let (mut count, mut off, mut aside, mut apart, mut on_it) = (0, vec![], vec![], vec![], None);
                for t in (0..).map(|i| f64::from(i) * 2. - REACH).take_while(|t| *t <= REACH) {
                    let d = st.d + t;
                    let at = if run.dir > 0. { d } else { c.length - d };
                    let Some((on, _)) = on_trunk(&own.track.trunks, at).filter(|(on, w)| *w == 1. && on.one_stop()) else { continue };
                    let (trunk, there) = (&on.course, on.at(at));
                    on_it = Some(trunk.clone());
                    let (p, q) = (c.frame(d), trunk.frame(there));
                    let x = q.flat((p.z - q.z) * q.dx - (p.x - q.x) * q.dz) * trunk.layout_sign(there);
                    let away = (x - if stance.down { 0. } else { gap_at(trunk, there) }).abs();
                    // 텅레일의 끝에서는 두 선로가 이만큼 붙어 있다.
                    if away < 0.05 {
                        continue;
                    }
                    let n = (d / SECTION).floor();
                    if !Arc::ptr_eq(&Home::of(&c, n * SECTION, (n + 1.) * SECTION, common).course, trunk) {
                        apart.push(t);
                    }
                    let joins = joins_between(trunk, there, there + 0.01);
                    let near = joins.iter().map(|j| (join_offset(j, there) - x).abs()).fold(f64::INFINITY, f64::min);
                    if near > MIDDLE && !land.siding_drawn([p.x, p.z], [p.y - 0.15, p.y + 0.15], MIDDLE) {
                        aside.push(t);
                    }
                    if away > APART {
                        continue;
                    }
                    count += 1;
                    // 조각의 두 끝을 잇는 곧은 줄이 아니라 레일의 곡선까지 잰다.
                    let on_rails = || {
                        land.sidings_about([p.x, p.z], 3.).iter().any(|road| {
                            let line: Vec<[f64; 2]> = (0..=20).map(|k| road.curve.at(f64::from(k) / 20.)).collect();
                            line.windows(2).any(|w| {
                                let ([a, b], [u, v]) = (w[0], w[1]);
                                let (dx, dz) = (u - a, v - b);
                                let k = (((p.x - a) * dx + (p.z - b) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
                                (a + k * dx - p.x).hypot(b + k * dz - p.z) < EXACT
                            })
                        })
                    };
                    let drawn = |room: f64| land.siding_drawn([p.x, p.z], [p.y - 0.15, p.y + 0.15], room);
                    let held = if away < CLOSE { near <= EXACT || drawn(MIDDLE) && on_rails() } else { near <= 0.6 || drawn(0.8) };
                    if !held {
                        off.push(t);
                    }
                }
                println!("{what}: {count}점, 레일에서 벗어남 {off:?}, 레일의 가운데에서 벗어남 {aside:?}, 완행의 선형에서 지음 {apart:?}");
                assert!(count > 40, "{what}: {count}");
                let lists = [("레일에서 벗어남", off), ("레일의 가운데에서 벗어남", aside), ("줄기에서 짓지 않음", apart)];
                for (name, list) in lists {
                    if let (Some(a), Some(z)) = (list.first(), list.last()) {
                        bad.push(format!("{what} {name} {a:+.0}~{z:+.0} m 안의 {}점", list.len()));
                    }
                }
                let trunk = on_it.unwrap();
                let home = trunk.stations.iter().find(|s| s.stop.name == stance.name).unwrap();
                for side in [-1., 1.] {
                    let [toe, _] = held_ends(&trunk, home, side, !stance.down, 1.7).unwrap();
                    let ends = |j: &seoul_port::scene::yard_joins::Join| j.merges && [j.points[0], j.points[j.points.len() - 1]].iter().any(|p| (p[0] - toe).abs() < 1.);
                    if !joins_between(&trunk, toe - 2., toe + 2.).iter().any(ends) {
                        bad.push(format!("{what} {:+.0} m의 첨단에 분기기가 없음", toe - home.d));
                    }
                }
            }
        }
    }
    assert_eq!(seen.len(), 6, "{seen:?}");
    assert!(bad.is_empty(), "{bad:#?}");
}

/// 병점 남쪽에서 서동탄 상행은 대피선과 엇갈리지 않는다. OSM에서는 4번에서 나온 선로에 합쳐 함께 달리다가 갈라진다. 분기기
/// 둘의 사이에서는 레일이 한 벌이도록 두 선로의 자리가 같다.
#[test]
fn the_seodongtan_up_road_joins_the_refuge_road_and_leaves_it() {
    let (plan, tracks) = departure(&db(), "K1S", 0, 1., None, None);
    let c = Course::new(&plan.line, 1., &tracks);
    let st = c.stations.iter().find(|s| s.stop.name == "병점").unwrap();
    let probe = st.d + 250.;
    let (road, ends) = other_roads(&c)
        .find(|(i, [a, z])| line_code(&c, *i) == Some("K1D") && (*a..=*z).contains(&probe) && axis(&c, *i, probe) > 0.)
        .expect("서동탄 상행");
    // 대피선에서 서동탄 상행까지. 북쪽에서는 본선 쪽, 남쪽에서는 바깥쪽이다.
    let off = |t: f64| axis(&c, road, st.d + t) - held_road(&c, st.d + t, true).unwrap();
    let list: Vec<[f64; 2]> = (190..=325).map(f64::from).map(|t| [t, off(t)]).collect();
    println!("{ends:?} {list:.2?}");
    assert!(ends[0] < st.d + 190. && ends[1] > st.d + 325., "{ends:?}");
    assert!(list.iter().all(|[t, _]| rise(&c, road, st.d + t).abs() < 0.2 || *t > 290.));
    let shared: Vec<f64> = list.iter().filter(|[_, x]| x.abs() < 0.03).map(|[t, _]| *t).collect();
    let (Some(&a), Some(&z)) = (shared.first(), shared.last()) else { panic!("한 선로인 데가 없음: {list:.2?}") };
    assert!(z - a >= 5. && shared.len() as f64 == z - a + 1. && a > 205. && z < 245., "{shared:?}");
    let sides = |[t, x]: &[f64; 2]| (*t >= a || *x < 0.) && (*t <= z || *x > 0.);
    assert!(list.iter().all(sides), "{list:.2?}");
}

/// 병점 남쪽에서 4번으로 드는 대피선은 신창 열차에서 보든 서동탄 열차에서 보든 이음이 끊김 없이 그린다. 서동탄의 장면에서는 상행이
/// 측선에 더 다가가 이음이 시작하는 조각이 하나 더 가려진다.
#[test]
fn the_refuge_road_south_of_byeongjeom_is_drawn_in_both_scenes() {
    let db = db();
    let [trunk, _] = db.trunk("K1S");
    let st = trunk.stations.iter().find(|s| s.stop.name == "병점").unwrap();
    let mut bad = vec![];
    for key in ["K1S", "K1D"] {
        let (_, land) = land(key, 1.);
        let p = trunk.frame(st.d + 190.);
        let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
        let cells = (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b)));
        let joins: Vec<_> = cells.flat_map(|cell| land.joins(&trunk, cell, st.d + 190.)).collect();
        for t in (205..=330).step_by(5).map(f64::from) {
            let (d, road) = (st.d + t, held_road(&trunk, st.d + t, true).unwrap());
            let on = |points: &[[f64; 2]]| points[0][0] <= d && d <= points[points.len() - 1][0];
            if !joins.iter().any(|join| on(&join.points) && (join_offset(join, d) - road).abs() < 0.3) {
                bad.push(format!("{key} {t} m"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

/// 서동탄 상행이 내려가기 시작하는 곳의 옹벽은 대피선의 자갈을 건너지 않는다. 288~316 m에서 벽의 윗면이 대피선의 자갈 위로 3 cm까지
/// 나와 있었다. 벽이 서기 전에는 둑이 상행의 바깥쪽을 땅까지 받친다.
#[test]
fn the_walls_of_the_seodongtan_up_road_keep_off_the_refuge_road() {
    const SECTION: f64 = 60.;
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let db = db();
    let [trunk, _] = db.trunk("K1S");
    let stop = trunk.stations.iter().find(|s| s.stop.name == "병점").unwrap().d;
    let probe = stop + 250.;
    let (road, _) = other_roads(&trunk)
        .find(|(i, [a, z])| line_code(&trunk, *i) == Some("K1D") && (*a..=*z).contains(&probe) && axis(&trunk, *i, probe) > 0.)
        .expect("서동탄 상행");
    let (mut seen, mut bad) = (0, vec![]);
    for key in ["K1S", "K1D"] {
        let last = FILES.net.iter().find(|l| l.code == key).unwrap().stops.len() - 1;
        for (dir, start) in [(1., 0), (-1., last)] {
            let (plan, tracks) = departure(&db, key, start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let near = c.stations.iter().find(|s| s.stop.name == "병점").unwrap().d;
            // 줄기의 `at`에서 `x`만큼 옆인 자리를 이 열차에서 본 것.
            let on = |at: f64, x: f64| {
                let p = trunk.place(at, x * trunk.layout_sign(at), 0.);
                let d = settle(&c, near, p.x, p.z);
                let q = c.frame(d);
                [d, q.flat((p.z - q.z) * q.dx - (p.x - q.x) * q.dz) * c.layout_sign(d)]
            };
            let mut built: Option<(i64, Stretch)> = None;
            for t in (236..=346).step_by(2).map(f64::from) {
                let at = stop + t;
                let ([d, up], [e, refuge], [_, main]) = (on(at, axis(&trunk, road, at)), on(at, held_road(&trunk, at, true).unwrap()), on(at, gap_at(&trunk, at)));
                let i = (d / SECTION).floor() as i64;
                if built.as_ref().is_none_or(|b| b.0 != i) {
                    let (a, z) = (i as f64 * SECTION, (i + 1) as f64 * SECTION);
                    built = Some((i, Stretch::new(&track_section(&c, &kit, a, z).model, &c, a, z)));
                }
                let (_, model) = built.as_ref().unwrap();
                seen += 1;
                let side = (up - main).signum();
                // 옹벽의 안쪽 면(2.75 m)과 바깥 면(3.05 m). 본선 옆의 전선관과 바닥판은 세지 않는다.
                let mut walls = model.across(e, |m| m == Mat::CEMENT);
                walls.retain(|ends| ends.iter().all(|p| (2.7..3.1).contains(&((up - p[0]) * side))));
                if walls.iter().any(|[p, q]| p[0] < refuge + 1.4 && q[0] > refuge - 1.4 && p[1].max(q[1]) > -0.3 && p[1].min(q[1]) < 1.) {
                    bad.push(format!("{key} {dir:+} {t:+} m: 대피선 위의 콘크리트"));
                }
                // 둑의 가장자리(2.44 m)와 옹벽의 바깥 면(3.05 m) 사이에 선 면의 밑과 위. 단면의 높이는 이 열차의 레일에서 재므로 상행의
                // 레일도 거기서 잰다. 서동탄 상행의 장면에서는 이 열차가 내려가는 선로를 달려 0이다.
                let level = trunk.frame(at).y + rise(&trunk, road, at) - c.frame(d).y;
                let faces = model.across(d, |m| m == SHOULDER || m == Mat::CEMENT);
                let outside = faces.iter().filter(|[p, q]| [p, q].iter().all(|p| (2.3..3.2).contains(&((p[0] - up) * side))));
                let (low, high) = outside.fold((0f64, f64::NEG_INFINITY), |(low, high), [p, q]| (low.min(p[1]).min(q[1]), high.max(p[1]).max(q[1])));
                if low > level - 1.9 || high < level - 0.65 {
                    bad.push(format!("{key} {dir:+} {t:+} m: 상행의 바깥쪽이 빔 {low:.2}~{high:.2}"));
                }
            }
        }
    }
    assert_eq!(seen, 4 * 56);
    assert!(bad.is_empty(), "{bad:#?}");
}

/// 서동탄 상행이 경부선 밑을 지나는 굴의 지붕 자갈은 신창과 서동탄, 두 방향의 장면에서 모두 경부선의 자갈 밑에 있다. 가지 하행의
/// 레일에서 재던 때에는 경부선 레일의 0.25~0.36 m 밑까지 올라와 선로의 자갈 가장자리(-0.41 m)를 덮었다.
#[test]
fn the_gravel_on_the_roof_lies_under_the_gyeongbu_roads() {
    const SECTION: f64 = 60.;
    const WIDE: f64 = 110.;
    /// 경부선의 레일에서. 선로의 자갈 가장자리보다 조금 위다.
    const HIGH: f64 = -0.38;
    /// 지붕의 반너비 3.05 m에서 `on_roof`가 이미 보는 굴의 안쪽 2.75 m를 뺀 것.
    const ROOF: f64 = 0.3;
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let db = db();
    let [trunk, _] = db.trunk("K1S");
    let stop = trunk.stations.iter().find(|s| s.stop.name == "병점").unwrap().d;
    let mut bad = vec![];
    for key in ["K1S", "K1D"] {
        let last = FILES.net.iter().find(|l| l.code == key).unwrap().stops.len() - 1;
        for (dir, start) in [(1., 0), (-1., last)] {
            let (plan, tracks) = departure(&db, key, start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let near = c.stations.iter().find(|s| s.stop.name == "병점").unwrap().d;
            let build = |i: i64| {
                let span = |j: i64| [j as f64 * SECTION, (j + 1) as f64 * SECTION];
                let [a, z] = span(i);
                let part = |j: i64| {
                    let [u, v] = span(j);
                    Stretch::within(&track_section(&c, &kit, u, v).model, &[], &c, a, z, WIDE)
                };
                part(i).with(part(i - 1)).with(part(i + 1))
            };
            let mut built: HashMap<i64, Stretch> = HashMap::new();
            let mut found = vec![];
            for t in (594..=660).step_by(3).map(f64::from) {
                let at = stop + t;
                let [a, b] = passing_mains(&trunk, at).unwrap();
                for (name, road) in [("하행", 0.), ("본선 하행", a), ("본선 상행", b), ("상행", gap_at(&trunk, at))] {
                    let p = trunk.place(at, road * trunk.layout_sign(at), 0.);
                    // 지붕 밖에서 네 선로의 사이를 메우는 노반(loop_bed.rs)도 재질이 같고 레일의 0.335 m 밑이다. 그것은 지붕이 아니다.
                    if !on_roof(&trunk, p.x, p.z, ROOF) {
                        continue;
                    }
                    let d = settle(&c, near + (at - stop) * c.dir, p.x, p.z);
                    let q = c.frame(d);
                    let x = q.flat((p.z - q.z) * q.dx - (p.x - q.x) * q.dz) * c.layout_sign(d);
                    let i = (d / SECTION).floor() as i64;
                    let cuts = built.entry(i).or_insert_with(|| build(i)).across(d, |m| m == mat("ballast"));
                    let here = cuts.iter().filter(|[p, q]| p[0] <= x && x < q[0]);
                    let level = |[u, v]: &[[f64; 2]; 2]| u[1] + (v[1] - u[1]) * (x - u[0]) / (v[0] - u[0]) - (p.y - q.y);
                    for y in here.map(level).filter(|y| (-0.7..1.).contains(y)) {
                        found.push(y);
                        if y > HIGH {
                            bad.push(format!("{key} {dir:+} {t:+} m: {name}의 레일에서 {y:+.2} m"));
                        }
                    }
                }
            }
            let (low, high) = found.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), y| (low.min(*y), high.max(*y)));
            println!("{key} {dir:+}: 지붕의 자갈을 본 자리 {}, {low:+.2}~{high:+.2} m", found.len());
            // 비스듬히 건너는 지붕은 한 선로를 따라 18 m쯤이다.
            assert!(found.len() >= 12, "{key} {dir:+}: {}", found.len());
        }
    }
    assert!(bad.is_empty(), "{} {bad:#?}", bad.len());
}

/// 서동탄 열차의 장면에서 굴의 상자는 경부선의 레일 위로 솟지 않는다. 경부선의 선로가 굴을 건너는 4 m쯤마다 그 선로의 높이에 상자를
/// 하나씩 더 지어, 지붕의 자갈이 네 선로의 레일에서 6 m 위에 떠 있었다. 위의 시험은 레일의 둘레만 읽어 그것을 보지 못한다.
#[test]
fn no_bore_stands_on_the_gyeongbu_roads() {
    const SECTION: f64 = 60.;
    const WIDE: f64 = 110.;
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let db = db();
    let [trunk, _] = db.trunk("K1S");
    let stop = trunk.stations.iter().find(|s| s.stop.name == "병점").unwrap().d;
    let last = FILES.net.iter().find(|l| l.code == "K1D").unwrap().stops.len() - 1;
    let (mut under, mut bad) = (0, vec![]);
    for (dir, start) in [(1., 0), (-1., last)] {
        let (plan, tracks) = departure(&db, "K1D", start, dir, None, None);
        let c = Arc::new(Course::new(&plan.line, dir, &tracks));
        let near = c.stations.iter().find(|s| s.stop.name == "병점").unwrap().d;
        let build = |i: i64| {
            let span = |j: i64| [j as f64 * SECTION, (j + 1) as f64 * SECTION];
            let [a, z] = span(i);
            let part = |j: i64| {
                let [u, v] = span(j);
                Stretch::within(&track_section(&c, &kit, u, v).model, &[], &c, a, z, WIDE)
            };
            part(i).with(part(i - 1)).with(part(i + 1))
        };
        let mut built: HashMap<i64, Stretch> = HashMap::new();
        for t in (594..=672).step_by(2).map(f64::from) {
            let at = stop + t;
            let [a, b] = passing_mains(&trunk, at).unwrap();
            for (name, road) in [("하행", 0.), ("본선 하행", a), ("본선 상행", b), ("상행", gap_at(&trunk, at))] {
                let p = trunk.place(at, road * trunk.layout_sign(at), 0.);
                let d = settle(&c, near + (at - stop) * c.dir, p.x, p.z);
                let q = c.frame(d);
                let x = q.flat((p.z - q.z) * q.dx - (p.x - q.x) * q.dz) * c.layout_sign(d);
                let i = (d / SECTION).floor() as i64;
                let cuts = built.entry(i).or_insert_with(|| build(i)).across(d, |m| m == mat("ballast"));
                let here = cuts.iter().filter(|[p, q]| p[0] <= x && x < q[0]);
                for y in here.map(|[u, v]| u[1] + (v[1] - u[1]) * (x - u[0]) / (v[0] - u[0]) - (p.y - q.y)) {
                    if (0.5..8.).contains(&y) {
                        bad.push(format!("{dir:+} {t:+} m: {name}의 레일에서 {y:+.2} m"));
                    }
                    under += usize::from((-0.7..0.).contains(&y));
                }
            }
        }
    }
    // 경부선 밑의 제 굴은 그대로 있다.
    assert!(under >= 24, "{under}");
    assert!(bad.is_empty(), "{} {bad:#?}", bad.len());
}

/// 서동탄 열차의 장면에서도 병점 남쪽의 경부선 네 선로는 가지가 갈라진 뒤까지 끊기지 않는다. 가지가 줄기를 떠나는 토막에서 네 선로가
/// 모두, 그 뒤 300 m에서는 가운데 두 본선이 비어 있었다. 네 선로는 한 벌이고 밑에 자갈과 노반이 있으며, 그 사이의 건넘선 셋도 이어진다.
/// 건넘선은 지도의 동강만 15 m쯤씩 떠 있었다.
#[test]
fn the_four_gyeongbu_roads_run_on_beside_the_seodongtan_branch() {
    const SECTION: f64 = 60.;
    // 상행은 경부선의 서쪽으로 45 m까지 나간다.
    const WIDE: f64 = 110.;
    /// 제 레일에서 이 안에 다른 레일이 이만큼 거푸 있으면 두 벌이다. 분기기의 두 레일은 20 m 안에 벌어진다. 3 m마다 잰다.
    const TWIN: f64 = 0.6;
    const LONG: usize = 10;
    /// 가지가 네 선로의 노반을 까는 구간. 그 앞뒤는 줄기의 바닥판이 대신하고, 뒤의 굴 위에서는 굴의 지붕이 대신한다.
    const PACKED: [f64; 2] = [380., 570.];
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let db = db();
    let [trunk, _] = db.trunk("K1S");
    let stop = trunk.stations.iter().find(|s| s.stop.name == "병점").unwrap().d;
    let last = FILES.net.iter().find(|l| l.code == "K1D").unwrap().stops.len() - 1;
    let (mut seen, mut beds, mut bad) = (0, 0, vec![]);
    let mut crossed: HashMap<(bool, usize), usize> = HashMap::new();
    for (dir, start) in [(1., 0), (-1., last)] {
        let (plan, tracks) = departure(&db, "K1D", start, dir, None, None);
        let c = Arc::new(Course::new(&plan.line, dir, &tracks));
        let near = c.stations.iter().find(|s| s.stop.name == "병점").unwrap().d;
        let span = |i: i64| [i as f64 * SECTION, (i + 1) as f64 * SECTION];
        // 비스듬한 선로는 앞뒤의 토막이 그리기도 한다.
        let build = |i: i64| {
            let [a, z] = span(i);
            let part = |j: i64| {
                let [u, v] = span(j);
                Stretch::within(&track_section(&c, &kit, u, v).model, &[], &c, a, z, WIDE)
            };
            part(i).with(part(i - 1)).with(part(i + 1))
        };
        let mut built: HashMap<i64, Stretch> = HashMap::new();
        let mut twins: HashMap<&str, usize> = HashMap::new();
        // 신창 하행의 `at`에서 좌우로 `x`인 자리: 토막, 이 장면의 거리와 좌우 거리, 레일의 높이.
        let spot = |at: f64, x: f64| {
            let p = trunk.place(at, x * trunk.layout_sign(at), 0.);
            let d = settle(&c, near + (at - stop) * c.dir, p.x, p.z);
            let q = c.frame(d);
            let x = q.flat((p.z - q.z) * q.dx - (p.x - q.x) * q.dz) * c.layout_sign(d);
            ((d / SECTION).floor() as i64, d, x, p.y - q.y)
        };
        for t in (300..=720).step_by(3).map(f64::from) {
            let at = stop + t;
            let [a, b] = passing_mains(&trunk, at).unwrap();
            for (name, road) in [("하행", 0.), ("본선 하행", a), ("본선 상행", b), ("상행", gap_at(&trunk, at))] {
                let (mut bare, mut twin) = (false, false);
                for side in [-0.751, 0.751] {
                    let (i, d, x, up) = spot(at, road + side);
                    let mut heads = built.entry(i).or_insert_with(|| build(i)).rail_heads(d);
                    heads.retain(|r| (r[2] - up).abs() < 0.3 && r[0] - TWIN < x && x < r[1] + TWIN);
                    bare |= !heads.iter().any(|r| r[0] - 0.1 < x && x < r[1] + 0.1);
                    // 맞닿은 두 레일은 하나로 넓게 읽힌다.
                    twin |= heads.len() > 1 || heads.iter().any(|r| r[1] - r[0] > 0.12);
                }
                seen += 1;
                if bare {
                    bad.push(format!("{dir:+} {t:+} m: {name}의 레일이 없음"));
                }
                let run = twins.entry(name).or_default();
                *run = if twin { *run + 1 } else { 0 };
                if *run == LONG {
                    bad.push(format!("{dir:+} {t:+} m까지: {name}의 레일이 두 벌"));
                }
                // 다리에는 자갈도 둑도 없을 수 있다.
                let (i, d, x, up) = spot(at, road);
                if [(&trunk, at), (&c, d)].into_iter().any(|(k, d)| rail_decks(k).iter().any(|s| s.a < d && d < s.z)) {
                    continue;
                }
                let stretch = built.entry(i).or_insert_with(|| build(i));
                let under = |wanted: Mat, low: f64, high: f64| {
                    let cuts = stretch.across(d, |m| m == wanted);
                    let here = cuts.iter().filter(|[p, q]| p[0] <= x && x < q[0]);
                    here.map(|[p, q]| p[1] + (q[1] - p[1]) * (x - p[0]) / (q[0] - p[0]) - up).any(|y| low < y && y < high)
                };
                beds += 1;
                if !under(mat("track-ballast"), -0.3, -0.1) {
                    bad.push(format!("{dir:+} {t:+} m: {name}의 자갈이 없음"));
                }
                if (PACKED[0]..=PACKED[1]).contains(&t) && !under(SHOULDER, -0.75, -0.4) {
                    bad.push(format!("{dir:+} {t:+} m: {name}의 노반이 없음"));
                }
                // 가지의 높이에 깐 노반이 경부선의 레일보다 높았다.
                if under(SHOULDER, -0.15, 3.) {
                    bad.push(format!("{dir:+} {t:+} m: {name}을 노반이 덮음"));
                }
            }
            for (which, road) in crossovers(&trunk, at).into_iter().enumerate().filter_map(|(i, x)| Some((i, x?))) {
                *crossed.entry((dir > 0., which)).or_default() += 1;
                for side in [-0.751, 0.751] {
                    let (i, d, x, up) = spot(at, road + side);
                    let heads = built.entry(i).or_insert_with(|| build(i)).rail_heads(d);
                    if !heads.iter().any(|r| r[0] - 0.1 < x && x < r[1] + 0.1 && (r[2] - up).abs() < 0.3) {
                        bad.push(format!("{dir:+} {t:+} m: 건넘선 {which}의 레일이 없음"));
                    }
                }
            }
        }
    }
    println!("노반을 본 자리 {beds}, 건넘선 {crossed:?}");
    assert_eq!(seen, 2 * 141 * 4);
    assert!(beds > seen / 2, "{beds}");
    // 두 방향에서 건넘선 셋씩. 하나가 65 m보다 길다.
    assert!(crossed.len() == 6 && crossed.values().all(|n| *n > 20), "{crossed:?}");
    assert!(bad.is_empty(), "{} {bad:#?}", bad.len());
}
