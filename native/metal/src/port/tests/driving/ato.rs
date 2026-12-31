use crate::{line, locked, service, start};
use seoul_port::seoul::service::Call;
use seoul_port::simulation::{Mode, Phase};
use std::collections::BTreeMap;

#[test]
fn leaving_ato_standby_for_passenger_mode_still_waits_for_the_departure_across_midnight() {
    let mut s = locked("K5", 1., None);
    let here = s.current_platform().i;
    service(&mut s, |service| {
        service.start = 86390.;
        service.times = BTreeMap::from([(here, Call::new(here as f64, 86390., 86410.))]);
    });
    s.operate_ato();
    s.step(8.);
    assert!(s.ato);
    s.switch_mode();
    assert!(!s.ato);
    s.step(7.);
    assert_eq!(s.phase, Phase::Closed);
    assert_eq!(s.position, s.current_platform().berth);
    s.step(2.);
    assert_eq!(s.phase, Phase::Driving);
    assert!(s.speed > 0.);
}

#[test]
fn reopening_the_doors_cancels_the_dispatch_even_after_relocking() {
    let mut s = locked("K2", 1., None);
    s.operate_ato();
    s.use_door();
    assert!(!s.ato);
    s.step(3.);
    s.use_door();
    s.step(10.);
    assert!(s.can_dispatch() && !s.ato);
    assert_eq!(s.position, s.current_platform().berth);
}

#[test]
fn taking_control_during_ato_braking_ends_the_automatic_brake_at_once() {
    for notch in [None, Some(0), Some(-1), Some(-9)] {
        let mut s = locked("K2", 1., None);
        s.operate_ato();
        while !s.auto_braking && s.elapsed < 180. {
            s.step(0.1);
        }
        assert!(s.ato && s.auto_braking);
        let speed = s.speed;
        match notch {
            None => s.operate_ato(),
            Some(n) => s.set_notch(n),
        }
        assert!(!s.ato && !s.auto_braking);
        assert_eq!(s.notch, notch.unwrap_or(0));
        assert_eq!(s.speed, speed);
        s.operate_ato();
        assert!(!s.ato);
    }
}

#[test]
fn ato_brakes_to_the_next_call_in_both_directions_before_handing_back() {
    for key in ["K2", "K2S", "K2D", "K5M", "K9X", "KjD", "Kp"] {
        for dir in [1., -1.] {
            let stops = line(key).stops.len();
            let first = if dir == 1. { 0 } else { stops - 1 };
            let mut s = crate::board(key, first, dir, None, Mode::Drive);
            crate::lock(&mut s);
            assert!(s.can_dispatch());
            let (target, origin) = (s.target, s.position);
            s.operate_ato();
            let mut speed = 0.;
            while s.results.is_empty() && s.elapsed < 360. {
                speed = s.speed;
                s.step(1. / 60.);
            }
            let leg = format!("{key} {dir}");
            assert_eq!(s.phase, Phase::Stopped, "{leg}");
            assert_eq!(s.current, target, "{leg}");
            assert!(speed < 0.06, "{leg}");
            assert!(s.last_error.abs() < 0.005, "{leg}");
            // The odometer counts metres of rail, which a curve makes longer than the course.
            let reached = s.course.shift(origin, s.distance_travelled);
            let short = s.current_platform().berth - reached;
            assert!(short.abs() < 0.005, "{leg}: {short:.3} m");
            assert!(s.results[0].automatic && !s.results[0].corrected, "{leg}");
            s.step(15.);
            assert_eq!(s.phase, Phase::Stopped, "{leg}");
            assert!(!s.ato && !s.auto_braking && s.notch == 0 && s.doors == 0., "{leg}");
        }
    }
}

#[test]
fn ato_runs_one_stop_after_the_doors_lock_and_yields_to_the_driver() {
    for key in ["K1", "K3", "K4", "Kc", "Kd"] {
        assert!(!start(key, 1., None, Mode::Drive).ato_available(), "{key}");
    }
    let lines = [
        "K2", "K2D", "K5", "K5M", "K6", "K7", "K8", "K9", "K9X", "Ka", "Kb", "Ke", "Kg", "Kj", "Kk", "Kl", "Km", "Kn",
    ];
    for key in lines {
        let mut s = crate::board(key, 0, 1., None, Mode::Drive);
        s.operate_ato();
        assert!(!s.ato);
        crate::lock(&mut s);
        s.set_notch(-9);
        s.operate_ato();
        assert!(!s.ato);
        s.set_notch(0);
        s.operate_ato();
        s.step(6.);
        assert!(s.ato && s.speed > 0., "{key}");
        for _ in 0..600 {
            if s.phase != Phase::Driving {
                break;
            }
            s.step(1.);
        }
        assert_eq!(s.phase, Phase::Stopped, "{key}");
        assert!(!s.ato && s.results[0].automatic && s.last_error.abs() < 0.15, "{key}");
        s.use_door();
        s.step(3.);
        if s.phase == Phase::End {
            continue;
        }
        crate::lock(&mut s);
        s.operate_ato();
        s.step(5.);
        s.set_notch(-9);
        s.step(1.);
        assert_eq!(s.notch, -9);
        assert!(!s.ato);
    }
}

/// The remaining ATO routes have a departure test from the first station.
/// Start at the other end here. Direction −1 is a forward journey, not backing up.
#[test]
fn ato_brakes_and_yields_on_the_other_fourteen_return_legs() {
    let mut bad = Vec::new();
    for key in ["K5", "K6", "K7", "K8", "K9", "Ka", "Kb", "Ke", "Kg", "Kj", "Kk", "Kl", "Km", "Kn"] {
        let mut s = crate::board(key, line(key).stops.len() - 1, -1., None, Mode::Drive);
        crate::lock(&mut s);
        if !s.can_dispatch() {
            bad.push(format!("{key} -1: dispatch disabled"));
            continue;
        }
        let (target, origin) = (s.target, s.position);
        s.operate_ato();
        let mut speed = 0.;
        while s.results.is_empty() && s.elapsed < 360. {
            speed = s.speed;
            s.step(1. / 60.);
        }
        if s.phase != Phase::Stopped || s.current != target || s.results.len() != 1 {
            bad.push(format!("{key} -1: {:?}, current={} target={} calls={}", s.phase, s.current, target, s.results.len()));
            continue;
        }
        let reached = s.course.shift(origin, s.distance_travelled);
        let short = s.current_platform().berth - reached;
        let error = s.last_error;
        let automatic = s.results[0].automatic && !s.results[0].corrected;
        s.step(15.);
        let yielded = s.phase == Phase::Stopped && !s.ato && !s.auto_braking && s.notch == 0 && s.doors == 0.;
        println!("ATO {key} -1: speed={speed:.6} error={error:.6} short={short:.6} automatic={automatic} yielded={yielded}");
        if !(speed < 0.06 && error.abs() < 0.005 && short.abs() < 0.005 && automatic && yielded) {
            bad.push(format!("{key} -1: speed={speed} error={error} short={short} automatic={automatic} yielded={yielded}"));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
