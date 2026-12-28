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
        let ride = |b: &seoul_port::seoul::service::Booking, away: f64| {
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
                    s.radio.as_mut().unwrap().rules.clear();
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
            println!("{name} {dir} {} {away}: free at {freed:.0?} s, beside {beside}, nearest {nearest:.0} m, {:+.0} m at {:.0} s", b.run.number, s.position - from, s.elapsed);
            assert!(freed.is_none() || s.position >= from + 1500. || s.phase == Phase::End, "{name} {dir} {}: never got away", b.run.number);
            (freed.is_some(), beside, nearest)
        };
        for (b, away) in trips.iter().filter(day).step_by(5).zip([500., 700., 900., 1200., 1500., 2200.]) {
            let (freed, mut beside, nearest) = ride(b, away);
            // The other came up behind but stayed out of reach. Let the player go later, halfway each
            // time between too early and too late, until the two run side by side.
            if freed && !beside && nearest > -1000. {
                let (mut late, mut early) = (300., away);
                for _ in 0..5 {
                    let middle = (late + early) / 2.;
                    let (freed, met, nearest) = ride(b, middle);
                    beside = met;
                    if beside || !freed {
                        break;
                    }
                    *(if nearest.is_finite() { &mut early } else { &mut late }) = middle;
                }
            }
            level += usize::from(beside);
        }
    }
    println!("{level} times side by side");
    assert!(level > 0);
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
