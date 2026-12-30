//! 광운대에 서는 모든 열차를 맞은편 열차에서 볼 때와 직접 탈 때 같은 자리에 서고 같은 쪽 문을 여는지 본다.
//! 하행 선로가 둘(2번과 3번 승강장)이라, 시발과 도중 정차, 계통에 따라 옆으로 9.6 m쯤 다른 곳에 선다.
//! 같은 방향의 앞뒤 열차는 보지 않는다(scene/traffic/following.rs의 시험이 본다).
//! 온 하루를 보는 것은 12분쯤 걸린다. `the_seven_trains`로 시작하는 시험은 어긋났던 일곱 편만 본다.
//! `cargo test --release -p seoul-port --test gwangun_stops -- --nocapture`
use seoul_port::course::{Course, Frame};
use seoul_port::scene::traffic::Traffic;
use seoul_port::seoul::city;
use seoul_port::seoul::map::l1::own_roads;
use seoul_port::seoul::network::{Database, departure, seoul_network};
use seoul_port::seoul::service::{Booking, Call, Run, read_runs, runs_file};
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

const NAME: &str = "광운대";
/// 상행에서 볼 때 옆으로 9.60 m 어긋났던 평일 하행 일곱 편.
const SEVEN: [&str; 7] = ["K101", "K103", "K107", "K447", "K641", "K811", "K1607"];
/// 문이 다 열려 있으려면 정차의 가운데에서 앞뒤로 이만큼 남아야 한다(초).
const OPEN: f64 = 2.9;

/// 이 역에 서 있는 순간. 시발은 떠나는 때, 종착은 닿는 때, 도중 정차는 그 가운데다. 통과하면 없다.
fn moment(j: usize, a: &Call) -> Option<f64> {
    match (a.arr > 0., a.dep > 0.) {
        (true, true) => Some((a.arr + a.dep) / 2.),
        (true, false) => Some(a.arr),
        (false, true) => (j == 0).then_some(a.dep),
        (false, false) => None,
    }
}
fn calls_at(run: &Run, station: f64) -> bool {
    run.calls.iter().enumerate().any(|(j, a)| a.station == station && moment(j, a).is_some())
}
/// 관찰하는 열차의 시간표에 실리는 열차의 번호(seoul/service.rs의 `book`).
fn listed(b: &Booking, across: &[&Arc<Run>]) -> BTreeSet<String> {
    let (from, until) = (b.start(), b.run.calls.last().unwrap().arr + 900.);
    let within = |r: &&&Arc<Run>| r.number != b.run.number && r.calls.last().unwrap().arr >= from && r.calls[0].dep <= until;
    across.iter().filter(within).map(|r| r.number.clone()).collect()
}
/// 직접 탔을 때 서는 자리와 문 쪽.
#[derive(Clone, Copy)]
struct Berth {
    at: Frame,
    side: f64,
}

#[test]
fn every_train_at_gwangun_stands_where_its_passengers_see_it() {
    compare(None);
}
/// 어긋났던 평일 하행 일곱 편만, 상행의 세 계통에서 저마다 본다. 견주는 자리와 허용값은 위와 같다.
#[test]
fn the_seven_trains_once_misplaced_at_gwangun_stand_on_their_own_road() {
    compare(Some(&SEVEN));
}

/// `only`가 있으면 평일의 상행에서 그 번호의 열차만 본다.
fn compare(only: Option<&[&str]>) {
    city::set_source_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets"));
    let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let names = |key: &str| net.iter().find(|l| *l.code == *key).unwrap().stops.iter().map(|s| s.name.as_str()).collect::<Vec<_>>();
    let mut own: HashMap<String, Berth> = HashMap::new();
    let (mut seen, mut opened, mut wrong) = (0, 0, vec![]);
    for day in [0., 1.] {
        let file = city::read(&format!("data/{}", runs_file("K1", day))).unwrap();
        let books: HashMap<&str, _> = ["K1", "K1S", "K1D"].map(|key| (key, read_runs(&file, key).unwrap())).into();
        for key in ["K1", "K1S", "K1D"] {
            let station = names(key).iter().position(|n| *n == NAME).unwrap() as f64;
            for dir in [-1., 1.] {
                if only.is_some() && (day != 0. || dir > 0.) {
                    continue;
                }
                let runs = &books[key];
                let wanted = |r: &Run| only.is_none_or(|only| only.contains(&r.number.as_str()));
                let across: Vec<_> = runs.iter().filter(|r| r.dir != dir && wanted(r) && calls_at(r, station)).collect();
                let mut left: BTreeSet<String> = across.iter().map(|r| r.number.clone()).collect();
                let all = left.len();
                // 하루를 덮을 만큼만 관찰할 열차를 고른다.
                let riders = runs.iter().filter(|r| r.key == key && r.dir == dir && calls_at(r, station));
                let mut riders: Vec<_> = riders
                    .map(|run| {
                        let b = Booking { run: run.clone(), day, at: 0, runs: runs.clone() };
                        let list = listed(&b, &across);
                        (b, list)
                    })
                    .collect();
                let mut checked = BTreeSet::new();
                while let Some(i) = (0..riders.len()).max_by_key(|&i| riders[i].1.intersection(&left).count()) {
                    let (b, list) = riders.swap_remove(i);
                    let new: Vec<String> = list.intersection(&left).cloned().collect();
                    if new.is_empty() {
                        break;
                    }
                    let (plan, tracks) = departure(&db, key, b.run.calls[0].station as usize, dir, Some(&b), None);
                    let mut c = Course::new(&plan.line, dir, &tracks);
                    let st = c.stations.iter().find(|s| s.stop.name == NAME).unwrap().clone();
                    let service = plan.service.as_deref().unwrap();
                    for number in new {
                        left.remove(&number);
                        checked.insert(number.clone());
                        let what = format!("{} {key} {dir:+} {}에서 본 {number}", if day == 0. { "평일" } else { "휴일" }, b.run.number);
                        let signal = service.signal_trains.iter().flatten().find(|t| t.reverse && t.number == number);
                        let signal = signal.unwrap_or_else(|| panic!("{what}: 시간표에 실리지 않음"));
                        // 그 열차 하나만 남겨, 가까이 선 다른 열차를 대신 보지 않게 한다.
                        let mut alone = service.clone();
                        (alone.opposing, alone.signal_trains) = (vec![signal.calls.clone()], Some(vec![signal.clone()]));
                        let alone = Arc::new(alone);
                        Arc::make_mut(&mut c.track).service = Some(alone.clone());
                        let (j, call) = signal.calls.iter().enumerate().find(|(_, a)| a.station == st.d).unwrap();
                        let elapsed = moment(j, call).unwrap() - service.start;
                        let mut traffic = Traffic::new(&c, st.meets, elapsed, None);
                        traffic.update(&c, Some(&alone), st.meets, elapsed, None, None);
                        let t = &traffic.other;
                        if !t.updated || t.cars.is_empty() || t.motion.station != st.index {
                            wrong.push(format!("{what}: 보이지 않음"));
                            continue;
                        }
                        let row = across.iter().find(|r| r.number == number).unwrap();
                        // 옆 계통의 열차는 겹치는 구간만 실려 있다. 온전한 것은 제 계통의 시간표에 있다.
                        let run = books[&*row.key].iter().find(|r| r.key == row.key && r.number == number).unwrap();
                        let (stops, start) = (names(&run.key), run.calls[0].station as usize);
                        // 서는 자리를 정하는 것이 모두 같은 열차는 한 번만 짓는다.
                        let same = format!("{} {} {} {start} {} {:?}", run.key, run.type_, run.dir, run.calls.last().unwrap().station, own_roads(&run.key, &stops, run.dir, Some(run)).1);
                        let berth = *own.entry(same).or_insert_with(|| {
                            let ride = Booking { run: run.clone(), day, at: 0, runs: books[&*run.key].clone() };
                            let (plan, tracks) = departure(&db, &run.key, start, run.dir, Some(&ride), None);
                            let c = Course::new(&plan.line, run.dir, &tracks);
                            let st = c.stations.iter().find(|s| s.stop.name == NAME).unwrap();
                            Berth { at: c.frame(st.berth), side: c.door_side(st) }
                        });
                        let mid = berth.at;
                        let near = |p: &[f64; 3]| (p[0] - mid.x).hypot(p[2] - mid.z);
                        let car = t.cars.iter().min_by(|a, b| near(&a.position).total_cmp(&near(&b.position))).unwrap();
                        let [x, _, z] = car.position;
                        let off = ((z - mid.z) * mid.dx - (x - mid.x) * mid.dz).abs();
                        if near(&car.position) >= 15. || off >= 0.3 {
                            wrong.push(format!("{what}({} {}): 옆으로 {off:.2} m, 차까지 {:.1} m", run.key, run.type_, near(&car.position)));
                        }
                        // 시발과 종착은 문을 연 동안이 시간표에 없다.
                        if call.arr > 0. && call.dep - call.arr >= 2. * OPEN {
                            opened += 1;
                            if t.open() != 1. || t.motion.right - t.motion.left != berth.side {
                                wrong.push(format!("{what}({} {}): 문 {:+}, 직접 타면 {:+}", run.key, run.type_, t.motion.right - t.motion.left, berth.side));
                            }
                        }
                        seen += 1;
                    }
                }
                // 남은 것은 이 계통의 어느 열차를 타도 시간표에 실리지 않아 화면에 나오지 않는다.
                println!("{day} {key} {dir:+}: {all}편 가운데 {}편을 봄, 만나지 않는 열차 {left:?}", checked.len());
                assert!(checked.len() + 5 > all, "{day} {key} {dir:+}: 보지 못한 열차가 많음 {left:?}");
                if day == 0. && dir < 0. {
                    let absent: Vec<_> = SEVEN.iter().filter(|n| !checked.contains(**n)).collect();
                    assert!(absent.is_empty(), "{key}: 확인하지 못한 열차 {absent:?}");
                }
            }
        }
    }
    println!("모두 {seen}번 견줌, 문까지 본 것 {opened}번, 직접 탄 선형 {}개", own.len());
    assert!(opened > 0);
    wrong.iter().for_each(|w| println!("  {w}"));
    assert!(wrong.is_empty(), "광운대에서 다른 자리에 서거나 다른 쪽 문을 여는 열차 {}", wrong.len());
}
