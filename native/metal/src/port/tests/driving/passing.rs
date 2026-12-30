//! 급행이 대피역에서 완행을 앞지르는 자리. docs/driving-signals.md
use crate::{board, line, runs};
use seoul_port::drive::fall::Fall;
use seoul_port::drive::radio::{Kind, Rule};
use seoul_port::drive::signals::points::Way;
use seoul_port::scene::turnout::{Road, turnouts};
use seoul_port::seoul::service::departures;
use seoul_port::scene::intercity::{IntercityTraffic, Train, TrainId};
use seoul_port::seoul::drive_state::DriveState;
use seoul_port::simulation::{Mode, Phase, Simulation};
use std::collections::BTreeMap;

/// Ride from a station and tell how many trains were passed at a stand on the
/// side road. Nobody is ever in the place of another.
fn ride(key: &str, from: &str, dir: f64, kind: &str, hours: std::ops::Range<f64>, most: usize, seconds: f64) -> usize {
    let index = line(key).stops.iter().position(|s| &*s.name == from).unwrap();
    let runs = runs(key, 0.);
    let trips = departures(&runs, key, index, dir, 0.);
    let fits = |b: &&seoul_port::seoul::service::Booking| b.run.type_ == kind && hours.contains(&(b.run.calls[b.at].dep / 3600.)) && b.run.calls.len() - b.at > 4;
    let (mut passed, mut rode) = (0, 0);
    for b in trips.iter().filter(fits).take(most) {
        rode += 1;
        let mut s = board(key, index, dir, Some(b), Mode::Ride);
        s.set_signals(true);
        let mut beside = vec![];
        let mut still = 0.;
        while s.elapsed < seconds && s.phase != Phase::End {
            s.step(0.1);
            let signals = s.signals.as_ref().unwrap();
            assert_eq!(signals.overlap_of(s.position), None, "{key} {} at {:.0} s, {:.0} m", b.run.number, s.elapsed, s.position);
            for t in signals.trains(s.service_time()).filter(|t| t.aside && (t.at - s.position).abs() < 60.) {
                if !beside.contains(&t.id) {
                    beside.push(t.id);
                    println!("{key} {}: beside a train that waits at {:.0} m, {:.0} km/h", b.run.number, t.at, s.velocity());
                }
            }
            still = if s.speed == 0. && s.phase == Phase::Driving { still + 0.1 } else { 0. };
            assert!(still < 600., "{key} {} stands at {:.0}: {:?}", b.run.number, s.position, signals.cab);
            assert_ne!(s.phase, Phase::Missed);
        }
        passed += beside.len();
    }
    println!("{key} {from} {dir} {kind}: {rode} trips, {passed} trains passed");
    assert!(rode > 0, "{key} {from}");
    passed
}
/// South of Guro the rapids run on the road of the locals.
#[test]
fn rapids_pass_locals_only_where_they_wait() {
    let down = ride("K1S", "안양", 1., "급행", 6. ..22., 8, 4200.);
    let up = ride("K1S", "천안", -1., "급행", 6. ..22., 8, 4200.);
    assert!(down + up > 0);
}
#[test]
fn a_rapid_boarded_beside_a_waiting_local_has_its_own_road() {
    let mut passed = 0;
    for dir in [1., -1.] {
        passed += ride("K9X", "가양", dir, "급행", 6. ..22., 12, 200.);
    }
    assert!(passed > 0);
}

/// Every train within some kilometres of the player, for a trip that got stuck.
fn around(s: &Simulation) -> String {
    let (signals, time) = (s.signals.as_ref().unwrap(), s.service_time());
    let near = |at: f64| (at - s.position).abs() < 12_000.;
    let mut all: Vec<(f64, String)> = vec![(s.position, format!("player {:?} at {:.0} s", s.phase, s.elapsed))];
    let own = signals.trains(time).filter(|t| near(t.at));
    all.extend(own.map(|t| (t.at, format!("train {} {:.1} m/s, standing {:?}, aside {}", t.id, t.v, t.standing, t.aside))));
    all.extend((0..200).filter_map(|i| Some((i, signals.guest(i, time)?))).filter(|g| near(g.1.0)).map(|(i, g)| (g.0, format!("intercity {i}, side road {:?}", g.1))));
    all.extend(s.course.stations.iter().filter(|p| near(p.d)).map(|p| (p.d, format!("  {} {:?}", p.stop.name, p.siding))));
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all.iter().map(|(at, what)| format!("{at:>8.0} {what}\n")).collect()
}

/// Where intercity trains go past the player's local at a stand, by station,
/// and how many of its long stops nobody used.
fn locals(key: &str, dir: f64, from: &str, most: usize) -> (BTreeMap<String, usize>, usize) {
    let index = line(key).stops.iter().position(|s| &*s.name == from).unwrap();
    let runs = runs(key, 0.);
    let trips = departures(&runs, key, index, dir, 0.);
    let long = |b: &&seoul_port::seoul::service::Booking| b.run.calls[b.at + 1..].iter().any(|c| c.arr > 0. && c.dep - c.arr >= 120.);
    let (mut passed, mut idle) = (BTreeMap::new(), 0);
    for b in trips.iter().filter(long).take(most) {
        let mut s = board(key, index, dir, Some(b), Mode::Ride);
        s.set_signals(true);
        let mut before: Vec<(usize, f64)> = vec![];
        let (mut here, mut still, mut stood) = (0, 0., 0.);
        while s.elapsed < 7200. && s.phase != Phase::End {
            s.step(0.1);
            let time = s.service_time();
            let signals = s.signals.as_ref().unwrap();
            assert_eq!(signals.overlap_of(s.position), None, "{key} {dir} {} at {:.0} s, {:.0} m", b.run.number, s.elapsed, s.position);
            let now: Vec<(usize, f64)> = (0..200).filter_map(|i| Some((i, signals.guest(i, time)?.0))).collect();
            let past = now.iter().filter(|g| g.1 > s.position && before.iter().any(|b| b.0 == g.0 && b.1 <= s.position)).count();
            if past > 0 {
                assert!(s.speed == 0., "{key} {dir} {}: passed at {:.0} km/h", b.run.number, s.velocity());
                *passed.entry(s.current_platform().stop.name.clone()).or_insert(0) += past;
                here += past;
            }
            before = now;
            if s.speed == 0. && s.phase != Phase::Driving {
                stood += 0.1;
            } else {
                idle += usize::from(stood > 150. && here == 0);
                (stood, here) = (0., 0);
            }
            still = if s.speed == 0. && s.phase == Phase::Driving { still + 0.1 } else { 0. };
            assert!(still < 600., "{key} {dir} {} stands at {:.0}: {:?}\n{}", b.run.number, s.position, signals.cab, around(&s));
            assert_ne!(s.phase, Phase::Missed);
        }
    }
    println!("{key} {dir}: passed at {passed:?}, {idle} long stops without a train");
    (passed, idle)
}
#[test]
fn intercity_trains_pass_the_locals_that_wait_for_them() {
    for (key, dir, from) in [("Kc", 1., "청량리"), ("Kc", 1., "용산"), ("Kc", -1., "용문"), ("Kf", 1., "상봉"), ("Kf", -1., "춘천"), ("KfG", -1., "춘천")] {
        let (passed, idle) = locals(key, dir, from, 6);
        assert!(passed.values().sum::<usize>() > idle, "{key} {dir}");
    }
}
/// The one that goes past is drawn whole, and beside the player's train.
#[test]
fn whoever_passes_a_waiting_local_is_drawn_beside_it() {
    let index = line("Kf").stops.iter().position(|s| &*s.name == "상봉").unwrap();
    let runs = runs("Kf", 0.);
    let mut seen = 0;
    for b in departures(&runs, "Kf", index, 1., 0.).iter().filter(|b| b.run.calls[b.at + 1..].iter().any(|c| c.arr > 0. && c.dep - c.arr >= 240.)).take(3) {
        let mut s = board("Kf", index, 1., Some(b), Mode::Ride);
        s.set_signals(true);
        let mut traffic = IntercityTraffic::new(&s.course).unwrap();
        while s.elapsed < 5000. && s.phase != Phase::End {
            s.step(0.1);
            let state: DriveState = s.state();
            traffic.update(&state, &[], s.signals.as_ref());
            let me = s.course.place(s.position, 0., 0.);
            let ahead = |t: &&Train| matches!(t.id, TrainId::Road(i) if traffic.paths()[i].forward > 0.);
            for t in traffic.trains().iter().filter(ahead) {
                for car in &t.cars {
                    let apart = (car.position[0] - me.x).hypot(car.position[2] - me.z);
                    assert!(apart > 3.4, "{} at {:.0} m: {apart:.1} m", b.run.number, s.position);
                    seen += usize::from(apart < 12. && s.speed == 0.);
                }
            }
        }
    }
    assert!(seen > 0);
}

/// A local that is late leaves while an intercity train comes up beside it.
/// Whoever has left the platform goes first, and the two never wait for each other.
#[test]
fn a_late_local_and_the_train_beside_it_do_not_wait_for_each_other() {
    let mut level = 0;
    for (name, dir) in [("양정", 1.), ("양정", -1.), ("양평", 1.), ("양평", -1.), ("용문", -1.)] {
        let index = line("Kc").stops.iter().position(|s| &*s.name == name).unwrap();
        let runs = runs("Kc", 0.);
        let trips = departures(&runs, "Kc", index, dir, 0.);
        let day = |b: &&seoul_port::seoul::service::Booking| (7. ..21.).contains(&(b.run.calls[b.at].dep / 3600.)) && b.run.calls.len() - b.at > 1;
        // How far behind the player the other is when the doors may close. The player needs half a
        // minute from there to the points, in which the other covers some 600 to 1200 m.
        // 출발신호는 옆의 열차가 대피선 앞에서 설 수 있을 때만 열리므로, 제 속도로 떠난 완행은 언제나 먼저 분기기에 닿는다.
        // 두 열차가 나란해지는 것은 문을 닫고 떠난 완행이 천천히 나갈 때다. `slowly`이면 분기기까지 시속 7 km로 간다.
        let ride = |b: &seoul_port::seoul::service::Booking, away: f64, slowly: bool| {
            let mut s = board("Kc", index, dir, Some(b), Mode::Ride);
            s.set_signals(true);
            s.set_radio(true, Fall::default());
            s.set_incidents(false);
            s.radio.as_mut().unwrap().rules.push((Kind::Spacing, Rule::Stay { until: f64::INFINITY }));
            let course = s.course.clone();
            let from = s.position;
            let out = |t: &&seoul_port::scene::turnout::Turnout| (t.main, t.branch) == (Road::Own, Road::Siding) && t.start > from && t.start < from + 900.;
            let points = turnouts(&course).iter().find(out);
            let (mut freed, mut still, mut beside, mut nearest) = (None, 0., false, f64::NEG_INFINITY);
            while s.elapsed < 5400. && s.phase != Phase::End && s.position < from + 1500. {
                s.step(0.1);
                let time = s.service_time();
                let signals = s.signals.as_ref().unwrap();
                let near = (0..200).filter_map(|i| Some(signals.guest(i, time)?.0 - s.position));
                let next = near.filter(|d| *d < 300.).max_by(f64::total_cmp);
                assert_eq!(signals.overlap_of(s.position), None, "{name} {dir} {} at {:.0} s", b.run.number, s.elapsed);
                if freed.is_none() && next.is_some_and(|d| d < -away && d > -away - 200.) {
                    freed = Some(s.elapsed);
                    let rules = &mut s.radio.as_mut().unwrap().rules;
                    rules.clear();
                    if let Some(t) = points.filter(|_| slowly) {
                        rules.push((Kind::SlowZone, Rule::Slow { from, to: t.start - course.half_train, limit: 9. }));
                    }
                    continue;
                }
                let front = s.position + course.half_train;
                if s.phase == Phase::Driving && s.position > from + 5. && points.is_some_and(|t| front < t.start) {
                    beside |= next.is_some_and(|d| d > -200.);
                    nearest = nearest.max(next.unwrap_or(nearest));
                    // One that was on them before the player left may still clear them.
                    let ahead = (0..200).filter_map(|i| signals.guest(i, time)).any(|g| g.0 > s.position && g.0 < from + 1200.);
                    let side = signals.points(&course, points.unwrap()) == Some(Way::Side);
                    assert!(!side || ahead, "{name} {dir} {}: the points turn against the player", b.run.number);
                }
                still = if s.speed == 0. && s.phase == Phase::Driving { still + 0.1 } else { 0. };
                assert!(still < 240., "{name} {dir} {} {away}: stands at {:+.0} m: {:?}", b.run.number, s.position - from, signals.cab);
            }
            println!("{name} {dir} {} {away}{}: free at {freed:.0?} s, beside {beside}, nearest {nearest:.0} m, {:+.0} m at {:.0} s", b.run.number, if slowly { " 천천히" } else { "" }, s.position - from, s.elapsed);
            assert!(freed.is_none() || s.position >= from + 1500. || s.phase == Phase::End, "{name} {dir} {}: never got away", b.run.number);
            (freed.is_some(), beside)
        };
        for (b, away) in trips.iter().filter(day).step_by(5).zip([500., 700., 900., 1200., 1500., 2200.]) {
            let (freed, beside) = ride(b, away, false);
            let beside = beside || freed && ride(b, away, true).1;
            level += usize::from(beside);
        }
    }
    println!("{level} times side by side");
    assert!(level > 0);
}

/// 승강장을 먼저 떠난 완행이 출발신호기 앞에서 멈춘 사이 옆 선로의 간선열차가 선로가 모이는 자리까지 와서 완행을 기다린다. 완행이
/// 다시 움직이면 분기기는 완행의 쪽이어야 한다. 간선열차의 쪽이면 완행은 분기기를, 간선열차는 완행을 끝없이 기다린다.
#[test]
fn a_local_that_stops_beyond_the_platform_and_the_train_beside_it_both_get_away() {
    let mut met = 0;
    for name in ["양평", "용문"] {
        let index = line("Kc").stops.iter().position(|s| &*s.name == name).unwrap();
        let runs = runs("Kc", 0.);
        let trips = departures(&runs, "Kc", index, -1., 0.);
        let day = |b: &&seoul_port::seoul::service::Booking| (7. ..21.).contains(&(b.run.calls[b.at].dep / 3600.)) && b.run.calls.len() - b.at > 1;
        // 위의 시험에서 간선열차가 완행의 옆까지 온 두 편과 문을 닫는 거리.
        for (b, away) in trips.iter().filter(day).step_by(5).skip(4).zip([1500., 2200.]) {
            let mut s = board("Kc", index, -1., Some(b), Mode::Ride);
            s.set_signals(true);
            s.set_radio(true, Fall::default());
            s.set_incidents(false);
            s.radio.as_mut().unwrap().rules.push((Kind::Spacing, Rule::Stay { until: f64::INFINITY }));
            let course = s.course.clone();
            let from = s.position;
            let out = |t: &&seoul_port::scene::turnout::Turnout| (t.main, t.branch) == (Road::Own, Road::Siding) && t.start > from && t.start < from + 900.;
            let points = turnouts(&course).iter().find(out).unwrap();
            let paths = IntercityTraffic::new(&course).unwrap().paths().to_vec();
            let guests = |s: &Simulation| -> Vec<(usize, f64)> {
                let (signals, time) = (s.signals.as_ref().unwrap(), s.service_time());
                (0..paths.len()).filter_map(|i| Some((i, signals.guest(i, time)?.0))).collect()
            };
            let check = |s: &Simulation| assert_eq!(s.signals.as_ref().unwrap().overlap_of(s.position), None, "{name} {} at {:.0} s", b.run.number, s.elapsed);
            let mut freed = false;
            while s.elapsed < 5400. && s.position < from + 10. {
                s.step(0.1);
                check(&s);
                let next = guests(&s).iter().map(|g| g.1 - s.position).filter(|d| *d < 300.).max_by(f64::total_cmp);
                if !freed && next.is_some_and(|d| d < -away && d > -away - 200.) {
                    freed = true;
                    s.radio.as_mut().unwrap().rules.clear();
                }
            }
            if s.position < from + 10. {
                println!("{name} {}: 떠나지 못함", b.run.number);
                continue;
            }
            // 기관사가 출발신호기 앞에서 세운다. 간선열차가 분기기 너머까지 와서 30초 서 있으면 다시 간다.
            let (place, until) = (s.position, s.elapsed + 600.);
            let (mut waits, mut stood) = (None, 0.);
            while s.elapsed < until && stood < 30. {
                let before = guests(&s);
                s.step(0.1);
                (s.position, s.speed) = (place, 0.);
                check(&s);
                let beyond = |g: &&(usize, f64)| {
                    let front = g.1 + paths[g.0].kind.lengths().iter().sum::<f64>() / 2.;
                    front > points.start.min(points.end) && g.1 < from + 1000. && before.iter().any(|b| b.0 == g.0 && (b.1 - g.1).abs() < 0.001)
                };
                waits = guests(&s).iter().find(beyond).copied();
                stood = if waits.is_some() { stood + 0.1 } else { 0. };
            }
            let Some((id, at)) = waits.filter(|_| stood >= 30.) else {
                println!("{name} {}: 옆에 선 열차 없음\n{}", b.run.number, around(&s));
                continue;
            };
            met += 1;
            let until = s.elapsed + 600.;
            while s.elapsed < until && s.position < from + 1500. {
                s.step(0.1);
                check(&s);
            }
            println!("{name} {}: {} 옆에서 {:+.0} m, {:?}", b.run.number, paths[id].number, s.position - from, s.signals.as_ref().unwrap().cab.cause);
            assert!(s.position >= from + 1500., "{name} {}: stands at {:+.0} m: {:?}\n{}", b.run.number, s.position - from, s.signals.as_ref().unwrap().cab, around(&s));
            // 기다리던 열차도 따라 떠난다.
            let now = guests(&s).iter().find(|g| g.0 == id).map(|g| g.1);
            assert!(now.is_none_or(|d| d > at + 10.), "{name} {}: {now:?} {at}", paths[id].number);
        }
    }
    assert!(met > 0);
}

/// Every train on the road of the player gets on, not the player's alone, at
/// all hours. `LINES` and `HOURS` narrow it.
#[test]
fn no_train_near_the_player_stands_for_ever() {
    let only = std::env::var("LINES").unwrap_or("Kc Kf KfG Ki".into());
    let hours: Vec<f64> = std::env::var("HOURS").map_or(vec![6., 8., 11., 15., 18., 21.], |h| h.split(' ').map(|h| h.parse().unwrap()).collect());
    let (mut trips, mut stuck) = (0, vec![]);
    for key in only.split(' ') {
        let day = runs(key, 0.);
        for dir in [1., -1.] {
            let from = if dir == 1. { 0 } else { line(key).stops.len() - 1 };
            let all = departures(&day, key, from, dir, 0.);
            for hour in &hours {
                let far = |b: &seoul_port::seoul::service::Booking| (b.run.calls[b.at].dep / 3600. - hour).abs();
                let Some(b) = all.iter().filter(|b| b.run.calls.len() - b.at > 4).min_by(|a, b| far(a).total_cmp(&far(b))) else { continue };
                let mut s = board(key, from, dir, Some(b), Mode::Ride);
                s.set_signals(true);
                trips += 1;
                let mut since: BTreeMap<(bool, usize), (f64, f64)> = BTreeMap::new();
                let mut told = false;
                while s.elapsed < 9000. && s.phase != Phase::End && !told {
                    s.step(0.25);
                    let (time, signals) = (s.service_time(), s.signals.as_ref().unwrap());
                    let own = signals.trains(time).map(|t| ((false, t.id), t.at));
                    let guests = (0..200).filter_map(|i| Some(((true, i), signals.guest(i, time)?.0)));
                    for (id, at) in own.chain(guests).chain([((false, usize::MAX), s.position)]) {
                        let last = since.entry(id).or_insert((at, s.elapsed));
                        if (last.0 - at).abs() > 1. {
                            *last = (at, s.elapsed);
                        } else if s.elapsed - last.1 > 1200. {
                            stuck.push(format!("{key} {dir} {hour} {}: {id:?} at {at:.0} since {:.0} s, {:?}\n{}", b.run.number, last.1, signals.cab, around(&s)));
                            told = true;
                            break;
                        }
                    }
                }
            }
        }
    }
    println!("{trips} trips");
    assert!(trips > 0 && stuck.is_empty(), "{} of {trips} stuck\n{}", stuck.len(), stuck.join("\n"));
}
