//! 출발신호기는 앞이 비면 문이 열려 있어도 바로 바뀐다. docs/driving-signals.md
use crate::signals::trip;
use crate::{board, runs, stop};
use seoul_port::scene::signal_traffic::{Aspect, Estimates, SignalState, aspect_for};
use seoul_port::scene::wayside_plan::{SignalRole, WaysidePlan, WaysideSite};
use seoul_port::seoul::service::departures;
use seoul_port::simulation::{Mode, Phase, Simulation};

/// What the starting signal of the station shows, as it is drawn.
fn starting_signal(s: &Simulation, plan: &WaysidePlan) -> Aspect {
    let estimates = Estimates::default();
    let state = SignalState {
        course: &s.course,
        service: s.plan.service.as_deref(),
        service_time: s.service_time(),
        position: s.position,
        last: s.last,
        estimates: &estimates,
        signals: s.signals.as_ref(),
    };
    let own = |site: &&WaysideSite| matches!(site, WaysideSite::Signal(h) if !h.reverse && h.role == SignalRole::Departure && h.station == s.current);
    let Some(WaysideSite::Signal(h)) = plan.sites.iter().find(own) else { panic!("no starting signal") };
    aspect_for(h, &state, false)
}
/// The driver stays at the platform with the doors open, long after the time
/// to leave, and the trains ahead go away.
fn changes_with_open_doors(key: &str) {
    let mut seen = 0;
    for hour in [7., 8., 9., 18.] {
        let Some(mut s) = trip(key, 1., hour, Mode::Drive) else { continue };
        s.driver_assist = false;
        let plan = WaysidePlan::new(&s.course);
        // Stay until the next train is through, so that one is seen close ahead.
        let mut was = None;
        let mut cleared: Option<f64> = None;
        for _ in 0..4 * 600 {
            s.step(0.25);
            s.events.clear();
            assert_eq!(s.phase, Phase::Open);
            let aspect = starting_signal(&s, &plan);
            let free = s.signals.as_ref().unwrap().cab.free;
            if was != Some(aspect) {
                let leader = s.signals.as_ref().unwrap().ahead().map(|a| a.1);
                println!("{key} {hour}: {:.0} s {aspect:?}, free {free:.0} m, ahead {leader:.0?}", s.stage);
                seen += usize::from(was == Some(Aspect::R));
                was = Some(aspect);
            }
            // As soon as the way is free the lamp must follow.
            cleared = if free > 60. { cleared.or(Some(s.elapsed)) } else { None };
            if let Some(t) = cleared {
                assert!(aspect != Aspect::R || s.elapsed - t < 2., "{key} {hour}: free for {:.0} m but at stop", free);
            } else if free < 25. {
                assert_eq!(aspect, Aspect::R, "{key} {hour}: free {free:.0} m");
            }
        }
        // Nobody is ahead any more. The doors are still open.
        assert_ne!(was, Some(Aspect::R), "{key} {hour}");
    }
    println!("{key}: went from stop to proceed {seen} times");
}
#[test]
fn starting_signal_of_the_jungang_line() {
    changes_with_open_doors("Kc");
}
#[test]
fn starting_signal_of_line_2() {
    changes_with_open_doors("K2");
}
#[test]
fn starting_signal_of_the_gyeongchun_line() {
    changes_with_open_doors("Kf");
}
/// A train stands close ahead when the doors are open, and then goes on.
/// The trip begins at `name`, after many trains of the timetable have left.
fn follows_the_train_ahead(key: &str, name: &str) {
    let from = stop(key, name);
    let runs = runs(key, 0.);
    let trips = departures(&runs, key, from, 1., 0.);
    let mut s = board(key, from, 1., trips.get(trips.len() / 2), Mode::Drive);
    s.driver_assist = false;
    s.set_signals(true);
    let plan = WaysidePlan::new(&s.course);
    s.step(0.25);
    // Nobody passes it here.
    assert!(!s.signals.as_ref().unwrap().waits(), "{key} {name}");
    let front = s.position + s.course.half_train;
    assert!(s.signals.as_mut().unwrap().park_guest(front + 150., 60.));
    let (mut red, mut green) = (None, None);
    for _ in 0..4 * 400 {
        s.step(0.25);
        assert_eq!(s.phase, Phase::Open);
        let gap = s.signals.as_ref().unwrap().cab.gap;
        let (aspect, free) = (starting_signal(&s, &plan), s.signals.as_ref().unwrap().cab.free);
        assert!(aspect == Aspect::R || gap > 160., "{key} {name}: {aspect:?} with a train {gap:.0} m ahead");
        if aspect == Aspect::R {
            red = red.or(Some(s.stage));
        } else if red.is_some() && green.is_none() {
            println!("{key} {name}: stop at {:.0} s, {aspect:?} at {:.0} s with the doors open, free {free:.0} m", red.unwrap(), s.stage);
            assert!(free > 25.);
            green = Some(s.stage);
        }
    }
    assert!(red.is_some() && green.is_some(), "{key} {name}: {red:?} {green:?}");
}
#[test]
fn starting_signal_follows_the_train_ahead() {
    for key in ["Kc", "Kf"] {
        for name in ["회기", "중랑"] {
            follows_the_train_ahead(key, name);
        }
    }
}
