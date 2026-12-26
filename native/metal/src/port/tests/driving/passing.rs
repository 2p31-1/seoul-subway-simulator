//! 급행이 대피역에서 완행을 앞지르는 자리. docs/driving-signals.md
use crate::{board, line, runs};
use seoul_port::seoul::service::departures;
use seoul_port::scene::intercity::{IntercityTraffic, Train, TrainId};
use seoul_port::seoul::drive_state::DriveState;
use seoul_port::simulation::{Mode, Phase};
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
            if still >= 600. {
                // Who stands where, to tell which of them wait for each other.
                let near = |at: f64| (-500. ..9000.).contains(&(at - s.position));
                for x in s.course.stations.iter().filter(|x| near(x.d)) {
                    println!("  {:.0} {}", x.d, x.stop.name);
                }
                for g in signals.guests(time).filter(|g| near(g.at)) {
                    println!("  {:.0} intercity on this road, {:.1} m/s", g.at, g.v);
                }
                for (i, at) in before.iter().copied().filter(|g| near(g.1)) {
                    println!("  {at:.0} intercity {i}");
                }
                for t in signals.trains(time).filter(|t| near(t.at)) {
                    println!("  {:.0} local {}, {:.1} m/s, standing {:?}, aside {}", t.at, t.id, t.v, t.standing, t.aside);
                }
                panic!("{key} {dir} {} stands at {:.0}: {:?}", b.run.number, s.position, signals.cab);
            }
            assert_ne!(s.phase, Phase::Missed);
        }
    }
    println!("{key} {dir}: passed at {passed:?}, {idle} long stops without a train");
    (passed, idle)
}
#[test]
fn intercity_trains_pass_the_locals_that_wait_for_them() {
    for (key, dir, from) in [("Kc", 1., "청량리"), ("Kc", -1., "용문"), ("Kf", 1., "상봉"), ("Kf", -1., "춘천"), ("KfG", -1., "춘천")] {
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
