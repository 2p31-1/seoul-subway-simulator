//! 노치를 바꾼 뒤 힘이 늦게 바뀌는 시간. docs/driving-response.md
use crate::{NETWORK, board, locked};
use seoul_port::drive::effort::{Lag, response};
use seoul_port::simulation::{Mode, Phase, Simulation};

const STEP: f64 = 1. / 60.;

/// Cylinder pressure of the leading car in kPa.
fn cylinder(s: &Simulation) -> f64 {
    s.brakes.as_ref().unwrap().cars[0].bc
}
/// At 36 km/h with nothing asked for, on free track.
fn rolling(key: &str) -> Simulation {
    let mut s = locked(key, 1., None);
    s.set_signals(false);
    s.driver_assist = false;
    s.set_notch(1);
    s.step(STEP);
    s.set_notch(0);
    s.step(3.);
    (s.position, s.speed) = (s.position + 60., 10.);
    s
}
/// Seconds until the force leaves its place and until it no longer changes.
fn answer(s: &mut Simulation, notch: i32) -> [f64; 2] {
    let (from, at) = (s.effort.force(), s.position);
    s.set_notch(notch);
    assert_eq!(s.notch, notch, "the handle itself moves at once");
    let (mut first, mut last, mut time) = (None, 0., 0.);
    let mut was = from;
    while time < 6. {
        // The speed would change the tractive effort, and stations are near.
        (s.position, s.speed) = (at, 10.);
        s.step(STEP);
        time += STEP;
        let now = s.effort.force();
        if (now - from).abs() > 1e-3 {
            first.get_or_insert(time);
        }
        if (now - was).abs() > 1e-3 {
            last = time;
        }
        was = now;
    }
    [first.expect("an answer"), last]
}

#[test]
fn every_change_of_the_notch_works_only_after_a_while_and_little_by_little() {
    for key in ["K1", "K2", "K5", "K9X", "Kb", "Kj", "Kk", "Kp"] {
        let mut s = rolling(key);
        let kind = response(&s.plan.line.code);
        let plus = |l: Lag, t: f64| Lag { dead: l.dead + t, ..l };
        for (notch, lag) in [
            (4, kind.power),
            (2, kind.cut),
            (0, kind.cut),
            (-3, kind.brake),
            (-6, kind.brake),
            (-2, kind.release),
            (0, kind.release),
            (3, kind.power),
            (-5, plus(kind.brake, kind.turn)),
            (-9, kind.emergency),
        ] {
            let from = s.effort.force();
            let [first, last] = answer(&mut s, notch);
            assert!((first - lag.dead).abs() < 0.05, "{key} {notch}: begins after {first:.2} s instead of {:.2}", lag.dead);
            let least = (s.effort.force() - from).abs() / kind.emergency.jerk;
            assert!(last - first > least * 0.9, "{key} {notch}: all at once in {:.2} s", last - first);
        }
    }
}

#[test]
fn the_gauges_move_with_the_brake_and_not_with_the_handle() {
    let mut s = rolling("K2");
    s.toggle_regen();
    let kind = s.effort.kind;
    s.set_notch(-8);
    let mut before = cylinder(&s);
    assert_eq!(before, 0.);
    let (mut t, mut rising) = (0., 0);
    while t < 4. {
        s.step(STEP);
        t += STEP;
        let now = cylinder(&s);
        if t < kind.brake.dead - 0.02 {
            assert_eq!(now, 0., "{t:.2} s");
        }
        assert!(now >= before - 1e-9 && now - before < 15., "{t:.2} s: from {before:.0} to {now:.0} kPa");
        rising += usize::from(now > before + 1e-6);
        before = now;
    }
    assert!((before - 360.).abs() < 1. && rising > 30, "{before} kPa in {rising} steps");
    s.speed = 15.;
    s.set_notch(-9);
    s.step(2.);
    assert!((cylinder(&s) - 440.).abs() < 1.);
    // Power as the motors take it.
    let mut s = rolling("K2");
    s.set_notch(5);
    assert_eq!(s.powering(), 0.);
    s.step(0.2);
    assert_eq!(s.powering(), 0.);
    s.step(3.);
    assert!(s.powering() > 0.99);
    s.set_notch(0);
    s.step(0.1);
    assert!(s.powering() > 0.9);
    s.step(2.);
    assert_eq!(s.powering(), 0.);
}

/// By hand every detent counts once. Automatic driving leaves the handle alone.
#[test]
fn detents_are_counted_for_the_hand_only() {
    let mut s = locked("K5", 1., None);
    let from = s.detents;
    for n in 1..=4 {
        s.set_notch(n);
    }
    s.set_notch(-2);
    assert_eq!(s.detents - from, 10);
    let mut s = locked("K5", 1., None);
    s.operate_ato();
    s.step(60.);
    assert!(s.ato && s.speed > 0. && s.detents == from);
}

/// On every line, in both directions, the first calls are made at the mark
/// and without haste, though the brake is late.
#[test]
fn automatic_trains_stop_at_the_mark_on_every_line() {
    let mut bad = vec![];
    for l in NETWORK.iter().filter(|l| l.code.starts_with('K')) {
        for dir in [1., -1.] {
            let first = if dir == 1. { 0 } else { l.stops.len() - 1 };
            let mut s = board(&l.code, first, dir, None, Mode::Ride);
            let mut over = 0f64;
            while s.results.len() < 3 && s.phase != Phase::End && s.elapsed < 1500. {
                s.step(STEP);
                over = over.max(s.velocity() - s.line_speed());
            }
            let off = s.results.iter().fold(0f64, |m, r| m.max(r.error.abs()));
            if off > 0.05 || over > 2. || s.results.is_empty() {
                bad.push(format!("{} {dir}: {off:.2} m off, {over:.1} km/h too fast, {} calls", l.code, s.results.len()));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
