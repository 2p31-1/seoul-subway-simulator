//! 2호선 본선을 몇 바퀴고 도는 열차. docs/line-2-circle.md
use super::{DB, all_runs, board, runs, stop};
use seoul_port::lines::clamp;
use seoul_port::seoul::service::{Booking, departures};
use seoul_port::simulation::{EventName, Mode, Phase, Simulation};
use std::collections::BTreeMap;

/// 시각표에서 성수의 번호.
fn seongsu() -> f64 {
    stop("K2", "성수") as f64
}

/// `station`에서 `from` 뒤 처음 떠나, 이어 달리기가 `laps`번 넘게 이어지는 열차.
fn train(station: &str, dir: f64, day: f64, from: f64, laps: usize) -> Booking {
    let all = departures(&runs("K2", day), "K2", stop("K2", station), dir, day);
    let long = |b: &Booking| {
        let mut b = b.clone();
        (0..laps).all(|_| b.follower().map(|run| b = Booking { run, at: 0, ..b.clone() }).is_some())
    };
    all.into_iter().find(|b| b.run.calls[b.at].dep > from && long(b)).unwrap_or_else(|| panic!("{station} {dir}: 이어 도는 열차가 없음"))
}
fn aboard(station: &str, dir: f64, booking: Option<&Booking>, mode: Mode) -> Simulation {
    let mut s = board("K2", stop("K2", station), dir, booking, mode);
    s.auto_doors = true;
    s
}
/// 기관사가 하는 일: 떠날 시각에 문을 닫고 자동운전을 누른다.
fn dispatch(s: &mut Simulation) {
    if s.mode != Mode::Drive {
        return;
    }
    let call = s.plan.service.as_ref().and_then(|x| x.times.get(&s.course.stations[s.current].i));
    let due = call.map_or(s.stage > 20., |c| s.service_time() >= c.dep - 8.);
    if s.phase == Phase::Open && s.stage > 5. && due {
        s.use_door();
    }
    if s.can_dispatch() {
        s.operate_ato();
    }
}
/// 노치로 모는 기관사: 남은 거리에 맞는 속도를 넘으면 제동하고, 멈출 자리 앞에서 세운다.
fn by_hand(s: &mut Simulation) {
    match s.phase {
        Phase::Open if s.stage > 5. => {
            s.use_door();
        }
        Phase::Closed if s.buzzer == 0. && s.stage > 1. => s.set_notch(3),
        Phase::Driving => {
            let left = s.remaining();
            // 제동이 듣기까지 걸리는 시간만큼 앞서 건다.
            let wanted = f64::min((2. * 0.45 * (left - 1.8 * s.speed - 0.3).max(0.)).sqrt(), 13.);
            let over = s.speed - wanted;
            s.set_notch(if left < 0.5 || over > 1.5 { -6 } else if over > 0. { -3 } else if over < -1. || s.speed < 0.15 && left > 1.2 { 2 } else { 0 });
        }
        _ => {}
    }
}
fn number(s: &Simulation) -> String {
    s.plan.train.as_ref().map_or(String::new(), |t| t.number.clone())
}

/// 이어받는 운행은 하나씩만 짝을 이루고, 같은 방향으로 같은 역에서 몇 분 안에 떠난다.
#[test]
fn every_run_is_taken_over_by_at_most_one_train() {
    for (day, linked, ending) in [(0., 448, 31), (1., 367, 22)] {
        let all: Vec<_> = all_runs("K2", day).into_iter().filter(|r| r.key == "K2").collect();
        let mut taken = BTreeMap::new();
        for run in &all {
            let Some(next) = &run.next else { continue };
            assert!(taken.insert(next, &run.number).is_none(), "{day}: {next}를 두 열차가 이어받음");
            let after = all.iter().find(|r| r.number == *next).unwrap_or_else(|| panic!("{day}: {next}가 없음"));
            let (end, start) = (run.calls.last().unwrap(), &after.calls[0]);
            assert_eq!(run.dir, after.dir, "{} → {next}", run.number);
            assert_eq!((end.station, start.station), (seongsu(), seongsu()), "{} → {next}", run.number);
            assert!((0. ..=180.).contains(&(start.dep - end.arr)), "{} → {next}: {} s", run.number, start.dep - end.arr);
        }
        assert_eq!(taken.len(), linked, "{day}");
        let last = |r: &&seoul_port::seoul::service::Run| r.next.is_none() && r.calls.last().unwrap().station == seongsu();
        assert_eq!(all.iter().filter(last).count(), ending, "{day}: 정말 성수에서 끝나는 열차");
    }
}

/// 두 바퀴 넘게 도는 동안 한 번도 끝나지 않고, 시각과 자리가 뛰지 않으며, 성수에서도 문이 열린다.
#[test]
fn the_train_goes_round_and_round() {
    for (station, dir, booked, mode) in [
        ("성수", 1., true, Mode::Ride),
        ("성수", -1., true, Mode::Ride),
        ("강남", 1., true, Mode::Drive),
        ("신도림", -1., true, Mode::Drive),
        ("한양대", 1., true, Mode::Ride),
        ("뚝섬", -1., true, Mode::Ride),
        ("강남", -1., false, Mode::Ride),
        ("왕십리", 1., false, Mode::Drive),
    ] {
        let name = format!("{station} {dir} {booked} {mode:?}");
        let booking = booked.then(|| train(station, dir, 0., 9. * 3600., 3));
        let mut s = aboard(station, dir, booking.as_ref(), mode);
        assert!(s.goes_round(), "{name}");
        let begun = s.position;
        let (mut laps, mut opened, mut numbers) = (vec![], vec![], vec![number(&s)]);
        let mut late: f64 = 0.;
        for _ in 0..19000 {
            let (position, time, clock, distance) = (s.position, s.elapsed, s.service_time(), s.distance_travelled);
            let (arrived, score) = (s.results.len(), s.score());
            let before = s.course.frame(position);
            dispatch(&mut s);
            s.step(1.);
            assert_ne!(s.phase, Phase::End, "{name}: {}에서 끝남", s.current_platform().stop.name);
            assert!(s.derailment.is_none(), "{name}");
            assert!(s.elapsed > time && s.service_time() > clock, "{name}: 시각이 거꾸로 감");
            assert!((0. ..40.).contains(&(s.distance_travelled - distance)), "{name}: 달린 거리 {}", s.distance_travelled - distance);
            // 점수는 새로 닿은 역이 있을 때만 바뀐다. 이음매에서 지워지지 않는다.
            assert!((arrived..=arrived + 1).contains(&s.results.len()), "{name}: 정차 기록 {arrived} → {}", s.results.len());
            assert!(s.results.len() > arrived || s.score() == score, "{name}: 점수 {score} → {}", s.score());
            let after = s.course.frame(s.position);
            let moved = (after.x - before.x).hypot(after.z - before.z);
            assert!(moved < 40. && (after.y - before.y).abs() < 2., "{name}: {position} → {}에서 {moved} m 뜀", s.position);
            if s.position < position - 1000. {
                laps.push(s.elapsed);
                assert_eq!(s.current, 0, "{name}");
                assert_eq!(s.current_platform().stop.name, station, "{name}: 한 바퀴는 탄 역에서 넘어간다");
                numbers.push(number(&s));
            }
            if s.doors == 1. && opened.last() != Some(&s.current) {
                opened.push(s.current);
                assert!(s.screen_doors() > 0.9, "{name}: {} 안전문", s.current);
                if booked && let Some(call) = s.plan.service.as_ref().and_then(|x| x.times.get(&s.course.stations[s.current].i)) {
                    late = late.max(clock - clamp(clock, call.arr - 120., f64::max(call.dep, call.arr) + 120.));
                }
            }
            s.events.clear();
            if laps.len() == 2 && s.current == 3 {
                break;
            }
        }
        assert_eq!(laps.len(), 2, "{name}: {opened:?}");
        // 두 바퀴와 세 역의 거리와 정차 기록이 한 운행의 것으로 남아 있다.
        let far = 2. * s.course.length + s.position - begun;
        assert!((s.distance_travelled - far).abs() < 100., "{name}: {} m, 자리로는 {far} m", s.distance_travelled);
        assert_eq!(s.results.len(), 2 * 43 + 3, "{name}");
        // 한 바퀴의 모든 역에서 문이 열렸다. 성수도 한 번만 센다.
        let lap: Vec<usize> = (0..43).collect();
        let from = opened.iter().position(|&i| i == 0 || i == 43).unwrap_or(0);
        let seen: Vec<usize> = opened[from..].iter().map(|i| i % 43).collect();
        let round = seen.iter().skip_while(|&&i| i != 0).copied().collect::<Vec<_>>();
        assert!(round.len() >= 43 && round[..43] == lap, "{name}: {opened:?}");
        if booked {
            assert_eq!(numbers.iter().collect::<std::collections::BTreeSet<_>>().len(), 3, "{name}: {numbers:?}");
            assert!(late < 120., "{name}: {late} s 늦음");
        }
        println!("{name}: {numbers:?} {laps:?} 늦음 {late}");
    }
}

/// 강남에서 직접 운전해 한 바퀴를 돌고, 넘는 앞뒤의 두 구간은 손으로 몬다.
#[test]
fn a_driver_brings_the_train_round_by_hand() {
    for (dir, booked) in [(1., true), (-1., true), (1., false)] {
        let booking = booked.then(|| train("강남", dir, 0., 9. * 3600., 2));
        let mut s = aboard("강남", dir, booking.as_ref(), Mode::Drive);
        for _ in 0..9000 {
            if s.target == s.last && s.phase == Phase::Closed {
                break;
            }
            dispatch(&mut s);
            s.step(1.);
        }
        assert!(s.target == s.last && s.phase == Phase::Closed, "{dir} {booked}: {} {:?}", s.current, s.phase);
        let end = s.elapsed + 900.;
        while s.elapsed < end && !(s.current == 1 && s.stopped()) {
            by_hand(&mut s);
            s.step(1. / 20.);
            assert!(s.phase != Phase::End && s.derailment.is_none(), "{dir} {booked}: {:?}", s.phase);
        }
        assert!(s.current == 1 && s.stopped(), "{dir} {booked}: {} {:?} {}", s.current, s.phase, s.position);
        assert!(s.goes_round() && !s.ato, "{dir} {booked}: {} {}", s.plan.bound(), s.ato);
    }
}

/// 다음 운행이 없는 열차는 성수에서 끝난다.
#[test]
fn a_train_that_ends_at_seongsu_still_ends_there() {
    for (dir, day) in [(1., 0.), (-1., 0.), (1., 1.), (-1., 1.)] {
        let all = departures(&runs("K2", day), "K2", stop("K2", if dir > 0. { "한양대" } else { "구의" }), dir, day);
        let ends = |b: &&Booking| b.run.next.is_none() && b.run.calls.last().unwrap().station == seongsu() && b.at + 2 < b.run.calls.len();
        let b = all.iter().find(ends).unwrap_or_else(|| panic!("{dir} {day}: 성수에서 끝나는 열차가 없음"));
        let mut s = aboard(if dir > 0. { "한양대" } else { "구의" }, dir, Some(b), Mode::Ride);
        assert!(!s.goes_round() && s.plan.bound() == "성수", "{}: {}", b.run.number, s.plan.bound());
        for _ in 0..9000 {
            if s.phase == Phase::End {
                break;
            }
            s.step(1.);
        }
        assert_eq!((s.phase, &*s.current_platform().stop.name), (Phase::End, "성수"), "{}", b.run.number);
    }
}

/// 성수의 도착은 다른 역과 같은 도착이고 종착 안내가 없다.
#[test]
fn seongsu_is_an_ordinary_stop_on_the_way_round() {
    use seoul_port::seoul::announcement_scripts::{Occasion, bulletin};
    for dir in [1., -1.] {
        let b = train("강남", dir, 0., 10. * 3600., 1);
        let mut s = aboard("강남", dir, Some(&b), Mode::Ride);
        assert!(s.plan.bound() == "순환", "{}", s.plan.bound());
        let mut told = false;
        for _ in 0..9000 {
            s.step(1.);
            if s.target_platform().stop.name == "성수" && s.phase == Phase::Driving && !told {
                told = true;
                let said = bulletin(Occasion::Approach, &s.state(), 1.);
                assert!(said.ko.contains("성수") && !said.ko.contains("종착"), "{}", said.ko);
            }
            if s.events.iter().any(|e| e.0 == EventName::Arrival) && s.current == 0 {
                break;
            }
            s.events.clear();
        }
        assert!(told && s.current == 0);
    }
}

/// 지난 자리와 새 자리에서 선로, 높이, 터널, 제한 속도가 같다.
#[test]
fn the_course_is_the_same_on_both_sides_of_the_seam() {
    for (station, dir) in ["성수", "강남", "신도림", "신촌", "한양대", "잠실"].into_iter().flat_map(|s| [(s, 1.), (s, -1.)]) {
        let s = aboard(station, dir, None, Mode::Ride);
        let c = &s.course;
        assert!(c.closed_circuit() && DB.route("K2").stops.len() == 44);
        for i in -8..=8 {
            let d = f64::from(i) * 20.;
            let (a, b) = (c.frame(d), c.frame(d + c.length));
            let off = (a.x - b.x).hypot(a.z - b.z);
            assert!(off < 0.6 && (a.y - b.y).abs() < 0.05, "{station} {dir} {d}: {off} {}", a.y - b.y);
            assert!((a.yaw - b.yaw).sin().abs() < 0.01, "{station} {dir} {d}: {} {}", a.yaw, b.yaw);
            assert_eq!(c.tunnel(d), c.tunnel(d + c.length), "{station} {dir} {d}");
            assert!((c.surface_level(d) - c.surface_level(d + c.length)).abs() < 0.5, "{station} {dir} {d}");
        }
    }
}

/// 맞은편 열차와 앞뒤 열차는 한 바퀴를 넘는 순간에도 제자리에 있다.
#[test]
fn other_trains_do_not_jump_at_the_seam() {
    use seoul_port::seoul::service::counterpart;
    for dir in [1., -1.] {
        let b = train("강남", dir, 0., 10. * 3600., 1);
        let mut s = aboard("강남", dir, Some(&b), Mode::Ride);
        let places = |s: &Simulation| -> Vec<[f64; 2]> {
            let service = s.plan.service.as_ref().unwrap();
            let time = s.service_time();
            let all = service.opposing.iter().filter_map(|calls| counterpart(calls, time, true));
            let near = |at: f64| at.abs() < 2000. || (at - s.course.length).abs() < 2000.;
            all.filter(|c| near(c.at)).map(|c| s.course.frame(c.at)).map(|p| [p.x, p.z]).collect()
        };
        let mut old = places(&s);
        let mut passed = false;
        for _ in 0..9000 {
            let position = s.position;
            s.step(1.);
            let now = places(&s);
            if s.position < position - 1000. {
                assert!(!now.is_empty(), "{dir}");
                for p in &now {
                    let gap = old.iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::INFINITY, f64::min);
                    assert!(gap < 60., "{dir}: 맞은편 열차가 {gap} m 뜀");
                }
                passed = true;
                break;
            }
            old = now;
        }
        assert!(passed, "{dir}: 한 바퀴를 넘지 못함");
    }
}
