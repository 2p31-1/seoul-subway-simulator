//! 앞뒤 열차와 신호. docs/driving-signals.md
use crate::{NETWORK, board, lock, runs};
use seoul_port::drive::signals::{Hold, Signals};
use seoul_port::seoul::service::{available, departures};
use seoul_port::simulation::{Mode, Phase, Simulation};

const STEP: f64 = 1. / 60.;

/// The first train of the day, one in the morning rush and the last.
pub fn trip(key: &str, dir: f64, hour: f64, mode: Mode) -> Option<Simulation> {
    let runs = runs(key, 0.);
    let count = crate::line(key).stops.len();
    let from = if dir == 1. { 0 } else { count - 1 };
    let mut best: Option<(f64, usize, _)> = None;
    // Most lines begin at their end. Else take the first station with trains.
    for k in 0..count - 1 {
        let index = if dir == 1. { from + k } else { from - k };
        for b in departures(&runs, key, index, dir, 0.) {
            let t = b.run.calls[b.at].dep;
            let off = (t - hour * 3600.).abs();
            if b.run.calls.len() - b.at > 3 && best.as_ref().is_none_or(|x| off < x.0) {
                best = Some((off, index, b));
            }
        }
        if best.is_some() {
            break;
        }
    }
    let (_, index, booking) = best?;
    let mut s = board(key, index, dir, Some(&booking), mode);
    s.set_signals(true);
    Some(s)
}
pub fn lines() -> Vec<&'static str> {
    NETWORK.iter().map(|l| &*l.code).filter(|k| k.starts_with('K') && available(k)).collect()
}

/// Which trains there are, how late the trip gets and whether anyone is
/// stuck or stands inside another.
fn ride(part: usize, parts: usize, seconds: f64) {
    let mut bad = vec![];
    for (n, key) in lines().into_iter().enumerate() {
        if n % parts != part {
            continue;
        }
        for dir in [1., -1.] {
            for hour in [4., 8., 25.] {
                let Some(mut s) = trip(key, dir, hour, Mode::Ride) else { continue };
                let name = format!("{key} {dir} {hour}");
                if s.signals.is_none() {
                    println!("{name}: no other trains");
                    continue;
                }
                let begun = std::time::Instant::now();
                let (mut late, mut still, mut longest, mut near) = (0f64, 0., 0f64, f64::INFINITY);
                while s.phase != Phase::End && s.elapsed < seconds {
                    s.step(STEP);
                    let signals = s.signals.as_ref().unwrap();
                    near = near.min(signals.cab.gap);
                    if let Some(at) = signals.overlap_of(s.position) {
                        bad.push(format!("{name}: {at} at {:.0} s", s.elapsed));
                        break;
                    }
                    still = if s.speed == 0. && s.phase == Phase::Driving { still + STEP } else { 0. };
                    longest = longest.max(still);
                    if s.phase == Phase::Missed || still > 900. {
                        bad.push(format!("{name}: {:?} {:.0} s at {:.0}, {:?}", s.phase, still, s.position, signals.cab));
                        break;
                    }
                    if let Some(at) = s.arrival_time().filter(|t| *t > 0.) {
                        late = late.max(s.service_time() - at);
                    }
                }
                if s.phase != Phase::End && s.elapsed >= 7200. && s.results.len() < 5 {
                    bad.push(format!("{name}: {} calls in two hours", s.results.len()));
                }
                let took = begun.elapsed().as_secs_f64() * 1e3 / s.elapsed;
                println!("{name}: {took:.2} ms for a second, {:.0} min, {} calls, late {late:.0} s, held {longest:.0} s, nearest {near:.0} m", s.elapsed / 60., s.results.len());
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
/// Every sixth line for twenty minutes.
#[test]
fn trains_neither_meet_nor_wait_for_ever() {
    ride(1, 6, 1200.);
}
#[test]
#[ignore = "takes minutes"]
fn every_line_from_end_to_end_1() {
    ride(0, 6, 7200.);
}
#[test]
#[ignore = "takes minutes"]
fn every_line_from_end_to_end_2() {
    ride(1, 6, 7200.);
}
#[test]
#[ignore = "takes minutes"]
fn every_line_from_end_to_end_3() {
    ride(2, 6, 7200.);
}
#[test]
#[ignore = "takes minutes"]
fn every_line_from_end_to_end_4() {
    ride(3, 6, 7200.);
}
#[test]
#[ignore = "takes minutes"]
fn every_line_from_end_to_end_5() {
    ride(4, 6, 7200.);
}
#[test]
#[ignore = "takes minutes"]
fn every_line_from_end_to_end_6() {
    ride(5, 6, 7200.);
}
/// A driver who stops at no station and looks at no signal, behind a train
/// that stays long. Stopped close behind it, the driver waits: whoever asks
/// for the special running at 15 km/h has to look out for the train.
#[test]
fn the_equipment_stops_a_driver_who_does_not_look() {
    for key in ["K1", "K2", "K3", "K5", "K9", "Kc", "Kg"] {
        let mut s = trip(key, 1., 8., Mode::Drive).unwrap();
        s.driver_assist = false;
        lock(&mut s);
        s.calls = vec![s.calls[0], s.last];
        s.target = s.last;
        let (mut held, mut near, mut slowed) = (0, f64::INFINITY, None);
        for i in 0..60 * 2400 {
            if matches!(s.phase, Phase::Missed | Phase::Derailed | Phase::End) {
                break;
            }
            let signals = s.signals.as_mut().unwrap();
            let ahead = signals.ahead().map(|a| a.0);
            if ahead.is_some() && ahead != slowed {
                signals.delay_ahead(3000.);
                slowed = ahead;
            }
            let (hold, room) = (signals.cab.hold, signals.cab.gap);
            held += usize::from(hold != Hold::None);
            s.set_notch(if hold == Hold::Emergency && s.speed == 0. && room > 1200. { -9 } else if s.velocity() > 55. { 0 } else { 3 });
            s.step(STEP);
            let signals = s.signals.as_ref().unwrap();
            near = near.min(signals.cab.gap);
            assert_eq!(signals.overlap_of(s.position), None, "{key} {i}");
        }
        let cab = &s.signals.as_ref().unwrap().cab;
        println!("{key}: {:.0} m, equipment on for {:.0} s, {} stops, nearest {near:.0} m, {:?}", s.position, held as f64 * STEP, cab.stops, s.phase);
        assert!(held > 0, "{key}");
        assert!(near > 0., "{key}");
    }
}

#[test]
fn without_a_timetable_or_with_the_switch_off_nothing_changes() {
    let mut s = board("K2", 3, 1., None, Mode::Ride);
    s.set_signals(true);
    assert!(s.signals.is_none());
    let mut s = trip("K2", 1., 8., Mode::Ride).unwrap();
    assert!(s.signals.as_ref().and_then(Signals::ahead).is_some());
    s.set_signals(false);
    assert!(s.signals.is_none());
}

/// A driver on the Jungang line between 회기 and 중랑, without a timetable,
/// with a KTX-이음 at a stand some way ahead.
fn behind_an_intercity_train(ahead: f64) -> Simulation {
    let stops = &crate::line("Kc").stops;
    let from = stops.iter().position(|s| &*s.name == "회기").unwrap();
    let mut s = board("Kc", from, 1., None, Mode::Drive);
    s.driver_assist = false;
    s.set_signals(true);
    lock(&mut s);
    let front = s.position + s.course.half_train;
    assert!(s.signals.as_mut().unwrap().park_guest(front + ahead, 1e5));
    s.step(STEP);
    s
}
#[test]
fn an_intercity_train_ahead_stops_the_train() {
    let mut s = behind_an_intercity_train(700.);
    let cab = &s.signals.as_ref().unwrap().cab;
    assert!((cab.gap - 700.).abs() < 12. && cab.free < cab.gap, "{cab:?}");
    // The last signal before it is at stop.
    let front = s.position + s.course.half_train;
    let signals = s.signals.as_ref().unwrap();
    let heads: Vec<f64> = (0..700).filter_map(|i| signals.shown_at(front + f64::from(i))).collect();
    println!("free {:.0} m, speeds at the signals {heads:?}", signals.cab.free);
    for _ in 0..60 * 300 {
        s.set_notch(4);
        s.step(STEP);
    }
    let signals = s.signals.as_ref().unwrap();
    println!("stands {:.0} m behind, {:?}", signals.cab.gap, signals.cab);
    assert!(s.derailment.is_none() && signals.cab.gap > 5. && s.speed < 0.1, "{:?}", signals.cab);
    assert!(signals.cab.hold != Hold::None || signals.cab.stops > 0);
}
/// Past the signals at walking pace the driver alone keeps the train apart.
fn creep(kmh: f64) -> Simulation {
    let mut s = behind_an_intercity_train(150.);
    for _ in 0..60 * 400 {
        if s.derailment.is_some() || s.bumped.is_some() {
            break;
        }
        let signals = s.signals.as_mut().unwrap();
        let hold = signals.cab.hold;
        if s.speed == 0. && hold == Hold::None {
            signals.allow_special();
        }
        s.set_notch(if hold == Hold::Emergency && s.speed == 0. { -9 } else if s.velocity() < kmh { 2 } else if s.velocity() > kmh + 1. { -2 } else { 0 });
        s.step(STEP);
    }
    s
}
#[test]
fn whoever_runs_into_an_intercity_train_has_an_accident() {
    let s = creep(13.);
    println!("{:?} {:?}", s.derailment, s.bumped);
    assert_eq!(s.phase, Phase::Derailed);
    let s = creep(4.);
    println!("{:?} {:?}", s.derailment, s.bumped);
    assert!(s.derailment.is_none() && s.bumped.is_some_and(|b| b.1 < 8.) && s.speed == 0.);
}
#[test]
fn intercity_trains_share_the_road_without_meeting_anyone() {
    for key in ["Kc", "Kf"] {
        for dir in [1., -1.] {
            let stops = &crate::line(key).stops;
            let name = if dir == 1. { "청량리" } else { "망우" };
            let Some(from) = stops.iter().position(|s| &*s.name == name) else { continue };
            let runs = runs(key, 0.);
            let trips = departures(&runs, key, from, dir, 0.);
            let mut seen = 0;
            for b in trips.iter().filter(|b| (7. ..10.).contains(&(b.run.calls[b.at].dep / 3600.)) && b.run.calls.len() - b.at > 4).take(8) {
                let mut s = board(key, from, dir, Some(b), Mode::Ride);
                s.set_signals(true);
                let mut still = 0.;
                while s.elapsed < 1200. && s.phase != Phase::End {
                    s.step(STEP);
                    let signals = s.signals.as_ref().unwrap();
                    seen += usize::from(signals.guests(s.service_time()).next().is_some());
                    assert_eq!(signals.overlap_of(s.position), None, "{key} {dir} at {:.0} s", s.elapsed);
                    still = if s.speed == 0. && s.phase == Phase::Driving { still + STEP } else { 0. };
                    assert!(still < 400., "{key} {dir} stands at {:.0}: {:?}", s.position, signals.cab);
                    assert_ne!(s.phase, Phase::Missed);
                }
            }
            println!("{key} {dir}: {} trips, an intercity train for {:.0} s", trips.len(), seen as f64 * STEP);
        }
    }
}

#[test]
fn a_train_that_touched_another_can_back_away() {
    let mut s = creep(4.);
    assert!(s.derailment.is_none() && s.bumped.is_some() && s.speed == 0.);
    let from = s.position;
    assert!(s.select_reverser(seoul_port::simulation::Reverser::Reverse));
    for _ in 0..60 * 3 {
        s.set_notch(2);
        s.step(STEP);
    }
    assert!(s.position < from - 0.3, "{from} {}", s.position);
}
