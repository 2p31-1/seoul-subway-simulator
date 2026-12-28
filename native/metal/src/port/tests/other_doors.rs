//! 다른 열차가 서는 승강장의 안전문이 그 열차의 문과 함께 열리고 닫히는가. docs/driving-signals.md
//! 보통은 급행과 대피선이 있는 노선만 보고, `ALL=1`이면 모든 계통을 본다.
mod drawn;

use drawn::Leaves;
use seoul_port::course::Course;
use seoul_port::material::{Material, Surfaces};
use seoul_port::scene::gates::REACH;
use seoul_port::scene::intercity::IntercityTraffic;
use seoul_port::scene::station::Station;
use seoul_port::scene::traffic::Traffic;
use seoul_port::seoul::network::{Database, departure, seoul_network};
use seoul_port::seoul::service::{Booking, available, departures, read_runs, runs_file};
use seoul_port::simulation::{Mode, Phase, Simulation};
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

const NINE: [&str; 2] = ["K9", "K9X"];
const SOME: [&str; 8] = ["K1", "K1S", "K4", "K5", "Kc", "Kd", "Ke", "Kf"];
const STEP: f64 = 0.25;

/// 한 열차가 문을 연 자리: 역, 지도 위의 점, 누구인가.
type Seen = BTreeMap<(usize, i64, i64), ([f64; 3], &'static str)>;

/// 처음부터 끝까지 타고 가며 옆 열차들이 문을 연 자리를 모으고, 서서 문을 닫고 있던 가장 긴 시간을 잰다.
fn ride(s: &mut Simulation, seen: &mut Seen, wrong: &mut Vec<String>, name: &str) -> f64 {
    let c = s.course.clone();
    let mut traffic = Traffic::new(&c, s.position, 0., None);
    let leaves = Leaves::new(&c.line.train);
    let mut far = 0f64;
    let mut shut: HashMap<usize, f64> = HashMap::new();
    let mut longest = 0f64;
    while s.elapsed < 7200. && s.phase != Phase::End {
        s.step(STEP);
        let signals = s.signals.as_ref();
        traffic.update(&c, s.plan.service.as_deref(), s.position, s.elapsed, None, signals);
        let same = traffic.same.iter().map(|(_, t)| (t, "같은 방향"));
        for (t, who) in [(&traffic.other, "반대 방향"), (&traffic.passing, "앞지르는 열차")].into_iter().chain(same) {
            if let Some(p) = t.edge {
                // 문이 열린 동안은 움직이지 않는다.
                if t.open() > 0. && t.motion.speed > 1. {
                    wrong.push(format!("{name}: {who} 열차가 문을 {:.2} 연 채 {:.0} km/h", t.open(), t.motion.speed));
                }
                // 그려지는 문짝이 승강장 쪽에서 열린다.
                if t.open() > 0. && !t.cars.is_empty() {
                    let away = leaves.away(t, p, c.line.train.count as usize);
                    if away > 0.8 && far <= 0.8 {
                        wrong.push(format!("{name}: {who} 열차가 {}에서 승강장 반대쪽 문을 엶({away:.2} m)", c.stations[t.motion.station].stop.name));
                    }
                    far = far.max(away);
                }
                seen.entry((t.motion.station, (p[0] / 3.) as i64, (p[2] / 3.) as i64)).or_insert((p, who));
            }
        }
        let mut now = HashMap::new();
        for (id, t) in traffic.same.iter().filter(|(_, t)| t.motion.standing && t.open() == 0.) {
            let since = shut.get(id).copied().unwrap_or(0.) + STEP;
            longest = longest.max(since);
            if since == 20. {
                wrong.push(format!("{name}: {} 열차가 {}에 문을 닫고 20초째 서 있음", id, c.stations[t.motion.station].stop.name));
            }
            now.insert(*id, since);
        }
        shut = now;
    }
    println!("{name}: 열린 문짝이 승강장 쪽 옆면에서 {far:.2} m까지");
    longest
}

#[test]
fn screen_doors_open_for_every_train_that_stops() {
    let all = std::env::var("ALL").is_ok();
    screen_doors_open(|key| !NINE.contains(&key) && (all || SOME.contains(&key)), 100);
}
/// 급행이 지나는 역에서 비켜 선 완행의 문도 본다.
#[test]
fn screen_doors_open_for_every_train_of_line_9() {
    screen_doors_open(|key| NINE.contains(&key), 60);
}
/// 본선을 달리는 서울 급행 옆에서 역에 선 완행과 급행은 제 선로에 서 있다. 급행이 서지 않는 역에서는 급행의 두 선로에
/// 아무도 서지 않는다.
#[test]
fn trains_beside_the_seoul_express_stand_on_their_own_roads() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
    seoul_port::seoul::city::set_source_dir(root);
    let read = |name: &str| std::fs::read(format!("{root}/data/{name}")).unwrap();
    let db = Database::read(&read("seoul.json")).unwrap();
    let guro = seoul_network(&db).iter().find(|l| l.code == "K1S").unwrap().stops.iter().position(|s| s.name == "구로").unwrap() as f64;
    // `turning`: 구로에서 떠나거나 끝나는 열차. 구로에서 다른 승강장 선로에 선다.
    let pick = |file: &str, key: &str, kind: &str, dir: f64, turning: bool| {
        let runs = read_runs(&read(&runs_file(file, 0.)), file).unwrap();
        let turns = |r: &seoul_port::seoul::service::Run| if dir > 0. { r.calls.first() } else { r.calls.last() }.is_some_and(|c| c.station == guro);
        let run = runs.iter().find(|r| r.key == key && r.type_ == kind && r.dir == dir && turns(r) == turning).unwrap_or_else(|| panic!("{key} {kind} {dir}: 열차가 없음"));
        let booking = Booking { run: run.clone(), day: 0., at: 0, runs: runs.clone() };
        let (plan, tracks) = departure(&db, file, run.calls[0].station as usize, dir, Some(&booking), None);
        (Arc::new(Course::new(&plan.line, dir, &tracks)), Arc::new(plan))
    };
    let book = |file: &str, key: &str, kind: &str, dir: f64| pick(file, key, kind, dir, false);
    let (mut wrong, mut met) = (BTreeMap::new(), BTreeMap::new());
    for dir in [1., -1.] {
        let (c, plan) = book("K1S", "K1S", "서울 급행", dir);
        // 방향마다 완행 둘과 용산에서 떠나는 급행의 선형. 이 시험의 선형은 급행의 장면과 따로 만든다.
        let roads = [1., -1.].map(|dir| [book("K1", "K1", "일반", dir).0, book("K1S", "K1S", "일반", dir).0, book("K1", "K1", "급행", dir).0, pick("K1S", "K1S", "일반", dir, true).0]);
        let mut s = Simulation::new(c.clone(), plan, Mode::Ride).unwrap();
        s.set_signals(true);
        let mut traffic = Traffic::new(&c, s.position, 0., None);
        while s.elapsed < 7200. && s.phase != Phase::End {
            s.step(0.5);
            traffic.update(&c, s.plan.service.as_deref(), s.position, s.elapsed, None, s.signals.as_ref());
            let same = traffic.same.iter().map(|(_, t)| (t, dir));
            for (t, way) in [(&traffic.other, -dir)].into_iter().chain(same) {
                let st = &c.stations[t.motion.station];
                // 급행도 서는 역에서는 다른 서울 급행일 수 있다.
                if !t.motion.standing || t.cars.is_empty() || s.plan.service.as_ref().unwrap().times.contains_key(&st.i) {
                    continue;
                }
                let place = format!("{dir:+} {} {}", st.stop.name, if way == dir { "같은 방향" } else { "반대 방향" });
                for car in &t.cars {
                    let [x, y, z] = car.position;
                    let off = |c: &Arc<Course>| {
                        let at = c.stations.iter().find(|o| o.stop.name == st.stop.name && !o.absent)?.d;
                        let all = (-250..=250).map(|k| c.frame(at + f64::from(k)));
                        let near = all.min_by(|a, b| (a.x - x).hypot(a.z - z).total_cmp(&(b.x - x).hypot(b.z - z)))?;
                        let across = ((z - near.z) * near.dx - (x - near.x) * near.dz).abs();
                        Some([across, (y - near.y).abs()])
                    };
                    let own = roads[usize::from(way < 0.)].iter().filter_map(off).min_by(|a, b| a[0].total_cmp(&b[0]));
                    let own = own.unwrap_or([f64::INFINITY; 2]);
                    let worst = met.entry(place.clone()).or_insert([0f64; 2]);
                    *worst = [worst[0].max(own[0]), worst[1].max(own[1])];
                    if own[0] > 0.3 || own[1] > 0.3 {
                        if !wrong.contains_key(&place) {
                            // 어느 열차가 어느 선로의 곁에 섰는지 적는다.
                            let near: Vec<_> = roads[usize::from(way < 0.)].iter().map(|c| off(c)).collect();
                            let service = s.plan.service.as_ref().unwrap();
                            let list = service.signal_trains.iter().flatten().filter(|t| t.reverse == (way != dir));
                            let kinds: Vec<_> = list.map(|t| (t.express, t.limited)).collect();
                            println!("{place}: {}번째 량 [{x:.1}, {y:.1}, {z:.1}], 속도 {:.1}, 완행 K1·K1S, K1 급행, 구로 착발까지 {near:.2?}, 열차(급행 선로, 서울 급행) {kinds:?}", car.car, t.motion.speed);
                        }
                        wrong.insert(place.clone(), *worst);
                    }
                }
            }
        }
        assert_eq!(s.phase, Phase::End, "{dir}: 끝까지 가지 못함");
    }
    println!("역에 선 옆 열차가 제 선로에서 옆으로, 위로 벗어난 거리(m): {met:#.2?}");
    assert!(!met.is_empty(), "옆에 선 열차를 하나도 보지 못함");
    assert!(wrong.is_empty(), "{wrong:#.2?}");
}
fn screen_doors_open(wanted: impl Fn(&str) -> bool, least: usize) {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
    seoul_port::seoul::city::set_source_dir(root);
    let read = |name: &str| std::fs::read(format!("{root}/data/{name}")).unwrap();
    let db = Database::read(&read("seoul.json")).unwrap();
    let net = Arc::new(seoul_network(&db));
    let keys: Vec<&str> = net.iter().map(|l| &*l.code).filter(|k| k.starts_with('K') && available(k) && wanted(k)).collect();
    let jobs: Vec<(&str, f64)> = keys.iter().flat_map(|k| [(*k, 1.), (*k, -1.)]).collect();
    let next = AtomicUsize::new(0);
    let (wrong, bare, count) = (Mutex::new(vec![]), Mutex::new(vec![]), AtomicUsize::new(0));
    let work = || {
        let kit = Surfaces::open();
        kit.set("Seoul foliage", Material::standard());
        while let Some(&(key, dir)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
            let line = net.iter().find(|l| l.code == key).unwrap();
            let from = if dir == 1. { 0 } else { line.stops.len() - 1 };
            let runs = read_runs(&read(&runs_file(key, 0.)), key).unwrap();
            let trips = departures(&runs, key, from, dir, 0.);
            for hour in [8., 14., 19.] {
                let far = |t: f64| (t / 3600. - hour).abs();
                let Some(b) = trips.iter().filter(|b| b.run.calls.len() - b.at > 4).min_by(|a, b| far(a.run.calls[a.at].dep).total_cmp(&far(b.run.calls[b.at].dep))) else { continue };
                let (plan, tracks) = departure(&db, key, from, dir, Some(b), None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let mut s = Simulation::new(c.clone(), Arc::new(plan), Mode::Ride).unwrap();
                s.set_signals(true);
                let name = format!("{key} {dir:+} {hour}시 {}", b.run.number);
                let (mut seen, mut bad) = (Seen::new(), vec![]);
                let longest = ride(&mut s, &mut seen, &mut bad, &name);
                println!("{name}: 문을 연 자리 {}곳, 닫고 선 시간 {longest:.1}초까지", seen.len());
                let mut stations: HashMap<usize, Station> = HashMap::new();
                for (&(i, ..), &(p, who)) in &seen {
                    let st = &c.stations[i];
                    let station = stations.entry(i).or_insert_with(|| Station::new(&c, &kit, st, &net));
                    count.fetch_add(1, Ordering::Relaxed);
                    let away = station.edges().filter_map(|e| e.away(p)).fold(f64::INFINITY, f64::min);
                    // 가장 가까운 안전문의 줄까지 옆으로 얼마인가.
                    let d = (-220..=220).map(|k| st.d + f64::from(k)).min_by(|a, b| {
                        let far = |d: f64| (c.frame(d).x - p[0]).hypot(c.frame(d).z - p[2]);
                        far(*a).total_cmp(&far(*b))
                    });
                    let q = c.frame(d.unwrap());
                    let across = q.flat((p[2] - q.z) * q.dx - (p[0] - q.x) * q.dz) * c.layout_sign(st.d);
                    let face = station.screens.faces().iter().map(|x| (x - across).abs()).fold(f64::INFINITY, f64::min);
                    let place = format!("{name} {} {who}", st.stop.name);
                    if away < REACH {
                        let moved = station.update(0., &[(p, 1.)]);
                        if !moved.rows && !moved.doors {
                            wrong.lock().unwrap().push(format!("{place}: 문짝이 움직이지 않음"));
                        }
                        station.update(0., &[]);
                    } else if face < 1.5 {
                        wrong.lock().unwrap().push(format!("{place}: 열차 문만 열리고 안전문은 닫힘(문짝까지 {away:.2} m, 줄까지 {face:.2} m)"));
                    } else if face < 4.6 {
                        // 열차 폭만큼 떨어져 있으면 승강장은 열차의 반대쪽이다.
                        wrong.lock().unwrap().push(format!("{place}: 승강장 반대쪽 문을 엶(줄까지 {face:.1} m)"));
                    } else {
                        bare.lock().unwrap().push(format!("{place}: 가까운 줄까지 {face:.1} m"));
                    }
                }
                wrong.lock().unwrap().append(&mut bad);
            }
        }
    };
    std::thread::scope(|s| (0..4).for_each(|_| drop(s.spawn(work))));
    let (mut wrong, mut bare) = (wrong.into_inner().unwrap(), bare.into_inner().unwrap());
    wrong.sort();
    bare.sort();
    println!("본 자리 {}곳, 안전문이 없는 자리 {}곳\n{}", count.load(Ordering::Relaxed), bare.len(), bare.join("\n"));
    assert!(count.load(Ordering::Relaxed) > least);
    assert!(wrong.is_empty(), "{}곳\n{}", wrong.len(), wrong.join("\n"));
}

/// ITX-청춘이 문을 열고 선 자리에 안전문이 있으면 그 문도 열린다.
#[test]
fn screen_doors_open_for_the_itx_cheongchun() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
    seoul_port::seoul::city::set_source_dir(root);
    let db = Database::read(&std::fs::read(format!("{root}/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let kit = Surfaces::open();
    kit.set("Seoul foliage", Material::standard());
    let line = net.iter().find(|l| l.code == "Kf").unwrap();
    let (mut stood, mut wrong) = (0, vec![]);
    for dir in [1., -1.] {
        let from = if dir == 1. { 0 } else { line.stops.len() - 1 };
        let (plan, tracks) = departure(&db, "Kf", from, dir, None, None);
        let c = Arc::new(Course::new(&plan.line, dir, &tracks));
        let mut s = Simulation::new(c.clone(), Arc::new(plan), Mode::Drive).unwrap();
        for name in ["가평", "평내호평", "청평"] {
            let st = c.stations.iter().find(|p| p.stop.name == name).unwrap();
            let mut station = Station::new(&c, &kit, st, &net);
            let mut traffic = IntercityTraffic::new(&c).unwrap();
            s.position = st.d;
            let mut far = 0f64;
            for t in (0..86400).step_by(10) {
                s.elapsed = f64::from(t);
                traffic.update(&s.state(), &[], None);
                for (p, open) in traffic.trains().iter().filter_map(|t| t.opened()) {
                    stood += 1;
                    let faces = station.edges().filter_map(|e| e.away(p)).fold(f64::INFINITY, f64::min);
                    far = if faces.is_finite() { far.max(faces) } else { far };
                    if faces < REACH && open > 0.5 {
                        let moved = station.update(0., &[(p, open)]);
                        if !moved.rows && !moved.doors {
                            wrong.push(format!("{name} {dir:+}: 문짝이 움직이지 않음"));
                        }
                        station.update(0., &[]);
                    } else if (REACH..3.).contains(&faces) {
                        wrong.push(format!("{name} {dir:+}: 안전문 줄에서 {faces:.2} m 떨어져 섬"));
                    }
                }
            }
            println!("{name} {dir:+}: 줄까지 {far:.2} m, 줄 {}곳", station.edges().count());
        }
    }
    wrong.dedup();
    assert!(stood > 50 && wrong.is_empty(), "{stood}번\n{}", wrong.join("\n"));
}
