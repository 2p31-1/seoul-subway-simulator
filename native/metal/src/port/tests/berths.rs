//! 량수가 다른 열차가 함께 서는 승강장. 안전문은 가장 긴 열차의 문에 한 번만 놓이고, 짧은 열차의 문은 모두
//! 그 문 앞에 온다. 어느 계통을 몰아도 같은 승강장이다. docs/rail-map.md
use seoul_port::course::{Course, Platform};
use seoul_port::material::{Material, Surfaces};
use seoul_port::model::Model;
use seoul_port::scene::gates::Sliding;
use seoul_port::scene::incheon_terminal::incheon_island;
use seoul_port::scene::lane_station::{calls, on_map};
use seoul_port::scene::station::Station;
use seoul_port::scene::turnout::platform_end;
use seoul_port::seoul::network::{Database, departure, seoul_network};
use seoul_port::seoul::service::{Booking, Call, corridor, read_runs, runs_file};
use seoul_port::seoul::trunk::on_trunk;
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

/// 짧은 열차의 문과 안전문이 어긋날 수 있는 거리.
const DOOR: f64 = 0.3;
/// 자동으로 세어 나와야 하는 승강장. 새로 생기면 자리의 근거를 확인하고 docs/rail-map.md와 여기에 적는다.
const SHARED: [(&str, &[&str]); 3] = [
    ("K1G", &["영등포", "신도림", "구로", "가산디지털단지", "독산", "금천구청"]),
    ("Kd", &["중앙", "고잔", "초지", "안산", "신길온천", "정왕"]),
    ("Ki", &["일산", "풍산", "백마", "곡산"]),
];

fn database() -> Arc<Database> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
    seoul_port::seoul::city::set_source_dir(root);
    Database::read(&std::fs::read(format!("{root}/data/seoul.json")).unwrap()).unwrap()
}
fn course(db: &Arc<Database>, key: &str, dir: f64) -> Arc<Course> {
    let last = seoul_network(db).iter().find(|l| l.code == key).unwrap().stops.len() - 1;
    let from = if dir > 0. || key == "K2" { 0 } else { last };
    let (plan, tracks) = departure(db, key, from, dir, None, None);
    Arc::new(Course::new(&plan.line, dir, &tracks))
}
/// 같은 승강장에 서는 긴 열차의 선형과 그 역. 같은 쪽으로 달리는 것이다.
fn host(c: &Arc<Course>, st: &Platform) -> (Arc<Course>, Platform) {
    let map = c.map();
    let k = if c.track.lane.is_some() { c.stations.len() - 1 - st.index } else { st.index };
    let here = &map.stations[k];
    let (on, _) = on_trunk(&map.track.trunks, here.d).expect("줄기가 없음");
    let far = |s: &&Platform| (s.d - on.at(here.d)).abs();
    let there = on.course.stations.iter().filter(|s| s.stop.name == here.stop.name).min_by(|a, b| far(a).total_cmp(&far(b))).unwrap();
    if c.track.lane.is_none() {
        return (on.course.clone(), there.clone());
    }
    let back = on.course.track.facing.as_ref().expect("맞은편 열차가 없음").0.clone();
    let there = back.stations[back.stations.len() - 1 - there.index].clone();
    (back, there)
}
/// 문의 가운데. 선로 위에서 잰다.
fn doors(c: &Course, st: &Platform) -> Vec<[f64; 4]> {
    doors_from(c, st.berth, c.line.train.count)
}
/// 가운데가 `d`에 서는 `count`량의 문.
fn doors_from(c: &Course, d: f64, count: f64) -> Vec<[f64; 4]> {
    let t = &c.line.train;
    let at = |i: usize| {
        let centre = c.shift(d, (count / 2. - i as f64 - 0.5) * t.length);
        // 맨 뒤 칸은 돌려세운 칸이다.
        let kind = if i + 1 == count as usize { t.count as usize - 1 } else { i.min(t.count as usize - 2) };
        t.doors_of(kind).map(move |dz| c.frame(c.shift(centre, -dz))).map(|p| [p.x, p.z, p.dx, p.dz]).collect::<Vec<_>>()
    };
    (0..count as usize).flat_map(at).collect()
}
/// 긴 열차가 짧은 열차의 선로에 서면 그 문이 오는 자리. 신도림과 구로에서 각역 열차는 다른 선로에 서고 승강장이 굽어
/// 있어, 그 열차의 문을 옆으로 옮긴 자리와는 몇 m까지 다르다.
fn doors_on_the_road(c: &Course, st: &Platform, long: &Course, there: &Platform) -> Vec<[f64; 4]> {
    let p = long.frame(there.berth);
    let mut d = st.d;
    for _ in 0..12 {
        let q = c.frame(d);
        d += (p.x - q.x) * q.dx + (p.z - q.z) * q.dz;
    }
    let q = c.frame(d);
    if (p.x - q.x).hypot(p.z - q.z) < 1. { doors(long, there) } else { doors_from(c, d, long.line.train.count) }
}

/// 짧은 열차의 모든 문이 긴 열차의 어느 문과 같은 자리에 있다. 그런 승강장을 모든 계통에서 세어 목록과 견준다.
#[test]
fn every_door_of_a_short_train_is_at_a_door_of_the_long_one() {
    let db = database();
    let mut found: BTreeMap<String, HashSet<String>> = BTreeMap::new();
    let mut wrong = vec![];
    for line in seoul_network(&db).iter() {
        for dir in [1., -1.] {
            let c = course(&db, &line.code, dir);
            for st in c.stations.iter().filter(|s| s.bank.is_some()) {
                let (long, there) = host(&c, st);
                let name = format!("{} {dir:+} {}", line.code, st.stop.name);
                found.entry(line.code.clone()).or_default().insert(st.stop.name.clone());
                assert_eq!(st.bank, Some(long.line.train.count), "{name}");
                let theirs = doors_on_the_road(&c, st, &long, &there);
                let mut most = 0f64;
                for p in doors(&c, st) {
                    let off = |q: &[f64; 4]| ((q[0] - p[0]) * p[2] + (q[1] - p[1]) * p[3]).abs();
                    most = most.max(theirs.iter().map(off).fold(f64::INFINITY, f64::min));
                }
                println!("{name}: 승강장의 기준에서 {:+.2} m, 문의 차이 {most:.3} m까지", st.berth - st.d);
                if most > DOOR {
                    wrong.push(format!("{name}: {most:.2} m"));
                }
            }
        }
    }
    let expected: BTreeMap<String, HashSet<String>> = SHARED.iter().map(|(key, names)| (key.to_string(), names.iter().map(|n| n.to_string()).collect())).collect();
    assert_eq!(found, expected, "함께 서는 승강장의 목록이 다름");
    assert!(wrong.is_empty(), "{wrong:#?}");
}
/// 마주 오는 열차의 자리는 그 열차가 스스로 서는 자리와 같다.
#[test]
fn both_ways_agree_on_the_berth_of_the_opposing_train() {
    let db = database();
    // K1은 두 승강장이 64 m 어긋난 인천 때문이다.
    for key in SHARED.map(|s| s.0).into_iter().chain(["K1"]) {
        let [down, up] = [1., -1.].map(|dir| course(&db, key, dir));
        for (a, b) in down.stations.iter().zip(up.stations.iter().rev()) {
            assert!((down.length - a.meets - b.berth).abs() < 0.05, "{key} {}: {} {}", a.stop.name, down.length - a.meets, b.berth);
            assert!((up.length - b.meets - a.berth).abs() < 0.05, "{key} {}: {} {}", a.stop.name, up.length - b.meets, a.berth);
        }
    }
}

fn parts(model: &Model) -> impl Iterator<Item = [f64; 3]> + '_ {
    model.draws.iter().flat_map(|d| d.instances.iter().map(|i| i.columns[3].map(f64::from)).map(|p| [p[0], p[1], p[2]]))
}
/// 움직이는 문짝에 달린 조각의 자리.
fn leaves(station: &Station) -> Vec<[f64; 3]> {
    let rows = station.rows.iter().flat_map(|r| &r.leaves);
    let all: Vec<&Sliding> = [&station.slide_a, &station.slide_b].into_iter().chain(rows).collect();
    all.into_iter().flat_map(|s| parts(&s.model)).collect()
}
fn near(all: &[[f64; 3]], p: &[f64; 3]) -> f64 {
    all.iter().map(|q| (q[0] - p[0]).hypot(q[2] - p[2]).hypot(q[1] - p[1])).fold(f64::INFINITY, f64::min)
}

/// 차 문의 가운데 `q`에서 그 앞에서 움직이는 두 문짝의 가운데까지. 문짝이 없으면 무한대다.
fn middle(station: &Station, q: &[f64; 4]) -> f64 {
    let mean = |s: &Sliding| {
        let near: Vec<f64> = parts(&s.model).map(|p| (p[0] - q[0]) * q[2] + (p[2] - q[1]) * q[3]).filter(|v| v.abs() < 1.6).collect();
        near.iter().sum::<f64>() / near.len() as f64
    };
    let off = ((mean(&station.slide_a) + mean(&station.slide_b)) / 2.).abs();
    if off.is_nan() { f64::INFINITY } else { off }
}

/// 긴 열차에서 본 안전문의 문짝이 짧은 열차에서 본 역에도 모두 같은 자리에 있고, 짧은 열차의 문 앞에서만 움직인다.
#[test]
fn the_screen_doors_are_the_same_whichever_line_is_driven() {
    let db = database();
    let net = Arc::new(seoul_network(&db));
    let kit = Surfaces::open();
    kit.set("Seoul foliage", Material::standard());
    let mut wrong = vec![];
    for (key, _) in SHARED {
        for dir in [1., -1.] {
            let c = course(&db, key, dir);
            for st in c.stations.iter().filter(|s| s.bank.is_some()) {
                let (long, there) = host(&c, st);
                let name = format!("{key} {dir:+} {}", st.stop.name);
                let mine = Station::new(&c, &kit, st, &net);
                let theirs = Station::new(&long, &kit, &there, &net);
                let moving = leaves(&mine);
                let mut all = moving.clone();
                all.extend(parts(&mine.model));
                let list = leaves(&theirs);
                let missing = list.iter().filter(|p| near(&all, p) > 0.05).count();
                let own: Vec<_> = [&mine.slide_a, &mine.slide_b].into_iter().flat_map(|s| parts(&s.model)).collect();
                let doors = doors(&c, st);
                // 문의 가운데에서 문짝까지. 선로 방향으로 잰다.
                let along = |p: &[f64; 3]| doors.iter().map(|q| ((p[0] - q[0]) * q[2] + (p[2] - q[1]) * q[3]).abs()).fold(f64::INFINITY, f64::min);
                let stray = own.iter().map(along).fold(0., f64::max);
                let off = doors.iter().map(|q| middle(&mine, q)).fold(0., f64::max);
                let bare = doors.iter().filter(|q| !own.iter().any(|p| ((p[0] - q[0]) * q[2] + (p[2] - q[1]) * q[3]).abs() < 1.)).count();
                println!("{name}: 문짝의 조각 {} 가운데 빠진 것 {missing}, 움직이는 것 {}, 문에서 {stray:.2} m까지, 가운데의 차이 {off:.2} m까지, 문짝이 없는 문 {bare}", list.len(), own.len());
                if list.is_empty() || missing > 0 || own.is_empty() || stray > 1.5 || off > DOOR || bare > 0 {
                    wrong.push(name);
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// 1호선 모형의 옆 선로에 서는 10량 열차(경인 급행, 구로에서 떠나거나 끝나는 경부선 열차)의 문도 안전문 앞에 온다.
#[test]
fn the_doors_of_a_train_on_another_road_are_at_its_own_screens() {
    let db = database();
    let net = Arc::new(seoul_network(&db));
    let kit = Surfaces::open();
    kit.set("Seoul foliage", Material::standard());
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data");
    let (mut seen, mut wrong) = (HashSet::new(), vec![]);
    for (key, kind) in [("K1", "급행"), ("K1S", "일반"), ("K1D", "일반")] {
        let guro = net.iter().find(|l| l.code == key).unwrap().stops.iter().position(|s| s.name == "구로").unwrap();
        let runs = read_runs(&std::fs::read(format!("{root}/{}", runs_file(key, 0.))).unwrap(), key).unwrap();
        for dir in [1., -1.] {
            let ends = |calls: &[Call]| kind == "급행" || (if dir > 0. { calls.first() } else { calls.last() }).is_some_and(|c| c.station as usize == guro);
            let own = runs.iter().filter(|r| r.dir == dir && r.key == corridor(key) && r.type_ == kind && r.calls.len() > 1 && ends(&r.calls));
            let Some(run) = own.max_by_key(|r| r.calls.len()) else {
                println!("{key} {dir:+} {kind}: 열차가 없음");
                continue;
            };
            let booking = Booking { run: run.clone(), day: 0., at: 0, runs: runs.clone() };
            let (plan, tracks) = departure(&db, key, run.calls[0].station as usize, dir, Some(&booking), None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            for st in c.stations.iter().filter(|s| !s.absent && s.outside && s.siding.as_deref() != Some("bypass") && calls(&c, s)) {
                if on_map(&c, st).is_none_or(|s| s.home.course.line.code != "K1") {
                    continue;
                }
                let station = Station::new(&c, &kit, st, &net);
                if station.screens.faces().is_empty() {
                    continue;
                }
                let off = doors(&c, st).iter().map(|q| middle(&station, q)).fold(0., f64::max);
                println!("{key} {dir:+} {kind} {}: 문의 차이 {off:.2} m까지", st.stop.name);
                seen.insert((key, st.stop.name.clone()));
                if off > DOOR {
                    wrong.push(format!("{key} {dir:+} {kind} {}: {off:.2} m", st.stop.name));
                }
            }
        }
    }
    for at in [("K1", "신도림"), ("K1", "구로"), ("K1S", "구로")] {
        assert!(seen.contains(&(at.0, at.1.to_string())), "{at:?}를 보지 않음");
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// 1호선 계통의 열차가 서는 모든 역에서 모든 문이 승강장의 두 끝 안에서 열린다. 문은 폭까지 잰다. 옆 선로에 서는
/// 열차는 그려진 승강장의 선로로 옮겨 잰다. 굽은 역에서는 그 자리가 몇 m까지 밀린다(아산).
#[test]
fn every_door_of_line_one_opens_within_the_platform() {
    /// 짧은 쪽인 천안 8번 승강장(197 m, OSM 624352475)의 절반과 두 승강장의 가운데.
    const CHEONAN: (f64, [f64; 2]) = (98.5, [14891.9, 83867.1]);
    let db = database();
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data");
    let (mut seen, mut wrong) = (HashSet::new(), vec![]);
    for key in ["K1", "K1S", "K1D", "K1G"] {
        let runs = read_runs(&std::fs::read(format!("{root}/{}", runs_file(key, 0.))).unwrap(), key).unwrap();
        for dir in [1., -1.] {
            let mut trains = vec![("모든 역".to_string(), course(&db, key, dir))];
            // 종류마다 가장 많은 역에 서는 열차. 급행은 다른 선로에 선다.
            let mut longest: BTreeMap<&str, _> = BTreeMap::new();
            for run in runs.iter().filter(|r| r.dir == dir && r.key == corridor(key) && r.calls.len() > 1) {
                let best = longest.entry(run.type_.as_str()).or_insert(run);
                if run.calls.len() > best.calls.len() {
                    *best = run;
                }
            }
            for (kind, run) in longest {
                let booking = Booking { run: run.clone(), day: 0., at: 0, runs: runs.clone() };
                let (plan, tracks) = departure(&db, key, run.calls[0].station as usize, dir, Some(&booking), None);
                trains.push((kind.to_string(), Arc::new(Course::new(&plan.line, dir, &tracks))));
            }
            for (kind, c) in trains {
                for st in c.stations.iter().filter(|s| !s.absent && calls(&c, s)) {
                    let name = format!("{key} {dir:+} {kind} {}", st.stop.name);
                    let (home, there) = on_map(&c, st).map_or_else(|| (c.clone(), st.clone()), |s| (s.home.course.clone(), s.st));
                    // 인천의 섬은 1번 선로의 정차점에서 앞뒤로 길이가 다르고, 상행은 64 m 안쪽의 2번 선로에 선다. 그려진 섬의 끝으로 잰다.
                    let island = home.line.code == "K1" && there.stop.code == "161";
                    let [a, z] = if island { incheon_island(&home, &there) } else { [-1., 1.].map(|side| platform_end(&home, &there, side)) };
                    let half = c.line.train.door_width / 2.;
                    let mut room = f64::INFINITY;
                    for p in doors(&c, st) {
                        let mut d = there.d;
                        for _ in 0..12 {
                            let q = home.frame(d);
                            d += (p[0] - q.x) * q.dx + (p[1] - q.z) * q.dz;
                        }
                        room = room.min(d - half - a).min(z - d - half);
                    }
                    if st.stop.code == "P169" {
                        // 그린 승강장은 실제보다 길다. 실제 길이에도 견준다.
                        let (reach, [x, y]) = CHEONAN;
                        for p in doors(&c, st) {
                            room = room.min(reach - half - ((p[0] - x) * p[2] + (p[1] - y) * p[3]).abs());
                        }
                    }
                    println!("{name}: 끝 문에서 승강장의 끝까지 {room:.2} m");
                    seen.insert((key, st.stop.name.clone()));
                    if room < 0. {
                        wrong.push(format!("{name}: {:.2} m 밖", -room));
                    }
                }
            }
        }
    }
    for at in [("K1", "구로"), ("K1S", "천안"), ("K1S", "아산"), ("K1G", "영등포")] {
        assert!(seen.contains(&(at.0, at.1.to_string())), "{at:?}를 보지 않음");
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// 옆 선로가 있어 끝 칸의 문이 안전문과 어긋날 수 있던 열한 역과 천안. 종류마다, 또 뒤의 열차를 먼저 보내느라 비켜 서는 것마다
/// 한 열차씩 세워, 모든 문이 승강장의 두 끝 안에 있고 그 앞의 안전문 가운데에 오는지 잰다. 안전문은 그 역의 모형이 선 선로의
/// 길이로 놓이므로, 굽은 역에서는 옆 선로에 선 열차의 끝 문이 밀린다.
#[test]
fn the_end_doors_at_the_stations_with_side_roads_are_at_their_screens() {
    const PLACES: [(&str, &[&str]); 6] = [
        ("K1", &["창동", "동두천"]),
        ("K1S", &["천안", "아산", "세마", "수원", "창동", "동두천"]),
        ("K1D", &["수원", "창동"]),
        ("Kc", &["강매", "팔당", "양정"]),
        ("KcS", &["강매"]),
        ("K9", &["동작", "사평", "삼성중앙"]),
    ];
    /// 아직 고치지 않은 자리. 강매의 안쪽 두 면은 서울역 계통만 서는데 안전문은 바깥 선로의 길이로 놓여 있다. 좌표로 셈한
    /// 차이는 0.44 m이고, 여기서 더 벌어지지 않는지만 본다.
    const KNOWN: (&str, &str, f64) = ("KcS", "강매", 0.5);
    /// 비켜 선 열차의 앞에 안전문이 아니라 문 자리가 트인 난간이 있는 역(사진 25830).
    const RAILING: (&str, &str) = ("Kc", "팔당");
    let db = database();
    let net = Arc::new(seoul_network(&db));
    let kit = Surfaces::open();
    kit.set("Seoul foliage", Material::standard());
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data");
    let (mut seen, mut wrong) = (HashSet::new(), vec![]);
    for (key, names) in PLACES {
        let stops = &net.iter().find(|l| l.code == key).unwrap().stops;
        let runs = read_runs(&std::fs::read(format!("{root}/{}", runs_file(key, 0.))).unwrap(), key).unwrap();
        for dir in [1., -1.] {
            let mut own: Vec<_> = runs.iter().filter(|r| r.dir == dir && r.key == corridor(key) && r.calls.len() > 1).collect();
            // 많은 역에 서는 열차부터 보아 짓는 선형의 수를 줄인다.
            own.sort_by_key(|r| std::cmp::Reverse(r.calls.len()));
            let mut taken = HashSet::new();
            for run in own {
                let last = run.calls.len() - 1;
                let mut here = vec![];
                for (j, call) in run.calls.iter().enumerate() {
                    let i = call.station as usize;
                    if !names.contains(&&*stops[i].name) || j > 0 && call.arr == 0. {
                        continue;
                    }
                    let waits = call.pass_at.is_some_and(|t| t != 0.) || j > 0 && j < last && call.dep - call.arr >= 120.;
                    if taken.insert((i, run.type_.clone(), waits)) {
                        here.push((i, waits));
                    }
                }
                if here.is_empty() {
                    continue;
                }
                let booking = Booking { run: run.clone(), day: 0., at: 0, runs: runs.clone() };
                let (plan, tracks) = departure(&db, key, run.calls[0].station as usize, dir, Some(&booking), None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                for (i, waits) in here {
                    let Some(st) = c.stations.iter().find(|s| s.i == i && !s.absent && calls(&c, s)) else { continue };
                    let stop = &*st.stop.name;
                    let name = format!("{key} {dir:+} {}{} {stop}", run.type_, if waits { "(비킴)" } else { "" });
                    seen.insert((key, stop.to_string()));
                    // 문의 두 모서리에서 그려진 승강장의 두 끝까지.
                    let (home, there) = on_map(&c, st).map_or_else(|| (c.clone(), st.clone()), |s| (s.home.course.clone(), s.st));
                    let [a, z] = [-1., 1.].map(|side| platform_end(&home, &there, side));
                    let half = c.line.train.door_width / 2.;
                    let doors = doors(&c, st);
                    let room = doors.iter().map(|p| {
                        let mut d = there.d;
                        for _ in 0..12 {
                            let q = home.frame(d);
                            d += (p[0] - q.x) * q.dx + (p[1] - q.z) * q.dz;
                        }
                        (d - half - a).min(z - d - half)
                    });
                    let room = room.fold(f64::INFINITY, f64::min);
                    if room < 0. {
                        wrong.push(format!("{name}: 문이 승강장 밖으로 {:.2} m", -room));
                    }
                    let station = Station::new(&c, &kit, st, &net);
                    if !station.screens.faces().iter().any(|x| (x - st.side * st.edge).abs() < 1.) {
                        println!("{name}: 끝까지 {room:.2} m, 안전문 없음");
                        if (key, stop) != RAILING || !waits {
                            wrong.push(format!("{name}: 안전문이 없음"));
                        }
                        continue;
                    }
                    let off: Vec<f64> = doors.iter().map(|q| middle(&station, q)).collect();
                    let most = off.iter().copied().fold(0., f64::max);
                    println!("{name}: 끝까지 {room:.2} m, 안전문과의 차이 {most:.2} m까지, 문마다 {off:.2?}");
                    let limit = if (key, stop) == (KNOWN.0, KNOWN.1) { KNOWN.2 } else { DOOR };
                    if most > limit {
                        wrong.push(format!("{name}: 안전문과 {most:.2} m"));
                    }
                }
            }
        }
    }
    for (key, names) in PLACES {
        for name in names {
            assert!(seen.contains(&(key, name.to_string())), "{key} {name}을 보지 않음");
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
