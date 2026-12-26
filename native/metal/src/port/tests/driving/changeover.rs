use crate::{board, start, until};
use seoul_port::material::WEB_LOOK;
use seoul_port::scene::line_signs::{COASTING, FOREWARNED};
use seoul_port::scene::wayside_plan::{Marker, MarkerKind, WaysidePlan, WaysideSite};
use seoul_port::seoul::changeover::{CHANGEOVER_WARNING, ChangeoverState, Notice, Power, Signal, changeover_sections};
use seoul_port::simulation::{Mode, Phase, Simulation};
use std::collections::BTreeSet;

fn state(s: &Simulation) -> &ChangeoverState {
    s.changeover.as_ref().unwrap()
}
fn depart(s: &mut Simulation) {
    s.use_door();
    s.step(4.5);
    s.set_notch(5);
    assert_eq!(s.phase, Phase::Driving);
}

#[test]
fn the_two_sections_of_line_1_follow_the_route_in_each_direction() {
    for key in ["K1", "K1S", "K1D"] {
        for dir in [1., -1.] {
            let cuts = changeover_sections(&start(key, dir, None, Mode::Drive).course);
            let places: Vec<_> = cuts.iter().map(|c| c.location).collect();
            let expected = if dir > 0. { ["회기–청량리", "서울역–남영"] } else { ["남영–서울역", "청량리–회기"] };
            assert_eq!(places, expected, "{key} {dir}");
            assert_eq!(cuts.iter().map(|c| c.power).collect::<Vec<_>>(), [Some(Power::Dc), Some(Power::Ac)]);
            assert!(cuts.iter().all(|c| (c.end - c.start - 66.).abs() < 0.001));
        }
    }
    for key in ["K1G", "K2", "K3"] {
        assert!(start(key, 1., None, Mode::Drive).changeover.is_none(), "{key}");
    }
}

#[test]
fn the_cab_passes_each_board_where_the_changeover_happens() {
    for key in ["K1", "K4"] {
        for dir in [1., -1.] {
            let course = start(key, dir, None, Mode::Drive).course;
            let board = |site: &WaysideSite| match site {
                WaysideSite::Marker(Marker { d, kind: MarkerKind::Power { action, .. }, .. }) => Some((*d, action.name())),
                WaysideSite::Marker(Marker { d, kind: MarkerKind::Transition { to }, .. }) => Some((*d, to.name())),
                _ => None,
            };
            let boards: Vec<_> = WaysidePlan::new(&course).sites.iter().filter_map(board).collect();
            let mut expected = vec![];
            for c in changeover_sections(&course) {
                let warning = c.start - CHANGEOVER_WARNING;
                match c.signal {
                    Some(Signal::Ats) => expected.push((warning, "ats")),
                    Some(Signal::Atc) => expected.push((warning, "atc")),
                    None if WEB_LOOK => expected.extend([(warning, "warning"), (c.start, "coast"), (c.end, "resume")]),
                    None => expected.extend([
                        (c.start - FOREWARNED, "warning"),
                        (c.start - COASTING, "coast"),
                        (c.start, "section"),
                        (c.end, "resume"),
                    ]),
                }
            }
            expected.iter_mut().for_each(|e| e.0 += course.half_train);
            assert_eq!(boards.len(), expected.len(), "{key} {dir}");
            for (found, told) in boards.iter().zip(&expected) {
                assert!(found.1 == told.1 && (found.0 - told.0).abs() < 1e-6, "{key} {dir}: {found:?} {told:?}");
            }
        }
    }
}

#[test]
fn power_is_selected_at_the_warning_and_traction_drops_only_in_the_gap() {
    use Power::{Ac, Dc};
    for (key, dir, name, initial, target) in [
        ("K1", 1., "서울역", Dc, Ac),
        ("K1", -1., "남영", Ac, Dc),
        ("K1S", 1., "회기", Ac, Dc),
        ("K1D", -1., "청량리", Dc, Ac),
        ("K4", 1., "남태령", Dc, Ac),
        ("K4", -1., "선바위", Ac, Dc),
    ] {
        let mut s = start(key, dir, Some(name), Mode::Drive);
        s.switch_power();
        assert_eq!(state(&s).power, initial);
        assert_eq!(state(&s).notice, Notice::None);
        depart(&mut s);
        until(&mut s, |s| state(s).can_switch_power());
        let distance = state(&s).distance;
        assert!(distance <= CHANGEOVER_WARNING && distance > CHANGEOVER_WARNING - 4.);
        assert_eq!(state(&s).required_power(), target);
        s.switch_power();
        assert_eq!(state(&s).power, target);
        assert!(!state(&s).can_switch_power() && !state(&s).traction_blocked);
        assert_eq!(s.notch, 5);
        until(&mut s, |s| state(s).neutral);
        assert!(state(&s).traction_blocked);
        s.set_notch(5);
        s.step(0.2);
        assert_eq!(s.notch, 0);
        assert!(s.accel <= -s.course.grade(s.position) * 9.806 + 0.01);
        until(&mut s, |s| !state(s).neutral);
        assert!(!state(&s).traction_blocked);
        assert_eq!(state(&s).distance, f64::INFINITY);
        s.set_notch(3);
        assert_eq!(s.notch, 3);
    }
}

#[test]
fn a_missed_power_change_stops_traction_but_not_braking() {
    let mut s = start("K1", 1., Some("서울역"), Mode::Drive);
    depart(&mut s);
    until(&mut s, |s| state(s).traction_blocked && !state(s).neutral);
    assert_eq!(state(&s).required_power(), Power::Ac);
    s.set_notch(3);
    assert_eq!(s.notch, 0);
    s.set_notch(-3);
    assert_eq!(s.notch, -3);
    s.switch_power();
    assert!(!state(&s).traction_blocked);
    assert_eq!(s.notch, -3);
    s.set_notch(3);
    assert_eq!(s.notch, 3);
}

#[test]
fn the_signal_change_at_geumjeong_is_needed_to_depart() {
    use Signal::{Atc, Ats};
    for (dir, origin, initial, target) in [(1., "범계", Atc, Ats), (-1., "산본", Ats, Atc)] {
        let mut s = start("K4", dir, Some(origin), Mode::Drive);
        assert_eq!(state(&s).signal, initial);
        s.driver_assist = true;
        depart(&mut s);
        until(&mut s, |s| state(s).can_switch_signal());
        assert!(!state(&s).neutral && !state(&s).traction_blocked);
        until(&mut s, |s| s.phase == Phase::Stopped);
        assert_eq!(s.current_platform().stop.name, "금정");
        assert_eq!(state(&s).power, Power::Ac);
        assert_eq!(state(&s).required_signal(), target);
        assert!(state(&s).traction_blocked);
        s.use_door();
        s.step(3.);
        s.use_door();
        s.step(4.5);
        s.set_notch(5);
        assert_eq!(s.phase, Phase::Closed);
        s.switch_signal();
        assert_eq!(state(&s).signal, target);
        assert!(!state(&s).traction_blocked);
        s.set_notch(5);
        assert_eq!(s.phase, Phase::Driving);
        assert_eq!(state(&start("K4", dir, Some("금정"), Mode::Drive)).signal, target);
    }
}

#[test]
fn a_stranded_train_is_towed_out_once_the_power_is_selected() {
    let mut s = start("K1", -1., Some("청량리"), Mode::Drive);
    depart(&mut s);
    let cut = changeover_sections(&s.course).into_iter().find(|c| c.start > s.position).unwrap();
    s.position = cut.start + 2.;
    s.set_notch(-9);
    s.step(1.);
    assert_eq!(s.speed, 0.);
    assert!(state(&s).neutral);
    s.switch_power();
    s.set_notch(1);
    until(&mut s, |s| !state(s).neutral);
    assert!(!state(&s).traction_blocked && s.speed <= 1.6);
    assert_eq!(s.notch, 0);
}

#[test]
fn passenger_trains_switch_by_themselves_on_the_whole_trip() {
    let mut s = start("K1", 1., Some("서울역"), Mode::Drive);
    depart(&mut s);
    until(&mut s, |s| state(s).traction_blocked && !state(s).neutral);
    s.switch_mode();
    assert!(!state(&s).traction_blocked && state(&s).automatic);
    assert_eq!(state(&s).power, Power::Ac);
    for key in ["K1", "K4"] {
        for dir in [1., -1.] {
            let first = if dir == 1. { 0 } else { crate::line(key).stops.len() - 1 };
            let mut ride = board(key, first, dir, None, Mode::Ride);
            let mut places = BTreeSet::new();
            while ride.phase != Phase::End && ride.elapsed < 15000. {
                ride.step(1.);
                let state = state(&ride);
                if !state.location.is_empty() {
                    places.insert(state.location);
                }
                assert!(!state.can_switch_power() && !state.can_switch_signal());
            }
            assert_eq!(places.len(), 2);
            assert_eq!(ride.phase, Phase::End);
            assert_eq!(ride.results.len(), ride.calls.len() - 1);
            assert!(ride.results.iter().all(|r| !r.corrected));
        }
    }
}
