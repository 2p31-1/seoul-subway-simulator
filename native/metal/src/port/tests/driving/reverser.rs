use crate::{locked, names};
use seoul_port::seoul::changeover::changeover_sections;
use seoul_port::simulation::{Cause, EventName, Mode, Phase, Reverser, Simulation};

fn reverse(s: &mut Simulation) {
    s.set_notch(0);
    assert!(s.move_reverser(false));
    assert_eq!(s.reverser, Reverser::Neutral);
    assert!(s.move_reverser(false));
    assert_eq!(s.reverser, Reverser::Reverse);
}
fn forward(s: &mut Simulation) {
    assert!(s.move_reverser(true) && s.move_reverser(true));
}

#[test]
fn the_reverser_moves_by_detents_and_only_forward_allows_departure() {
    let mut s = locked("K2", 1., None);
    assert_eq!(s.reverser, Reverser::Forward);
    assert!(s.headlight && !s.foglight);
    assert!(!s.move_reverser(true));
    // Only a power notch locks the reverser. A held brake does not.
    s.set_notch(-3);
    assert!(s.move_reverser(false) && s.move_reverser(true));
    s.set_notch(-9);
    assert!(s.select_reverser(Reverser::Neutral) && s.select_reverser(Reverser::Forward));
    s.set_notch(0);
    for direction in [Reverser::Neutral, Reverser::Reverse] {
        assert!(s.move_reverser(false));
        assert_eq!(s.reverser, direction);
        assert_eq!(s.at_reverse_boundary(), direction == Reverser::Reverse);
        assert!(!s.can_dispatch());
        s.operate_ato();
        s.set_notch(5);
        s.step(3.);
        assert!(!s.ato);
        assert_eq!(s.notch, 0);
        assert_eq!(s.phase, Phase::Closed);
        assert_eq!(s.position, s.current_platform().berth);
    }
    assert!(!s.move_reverser(false));
    forward(&mut s);
    assert!(s.can_dispatch());
    s.operate_ato();
    assert!(!s.move_reverser(false));
    s.step(8.);
    assert!(s.ato && s.speed > 0. && s.position > s.current_platform().berth);
}

#[test]
fn reversing_follows_the_track_within_the_leg_at_no_more_than_25_kmh() {
    for dir in [1., -1.] {
        let mut s = locked("K4", dir, Some("한대앞"));
        let (current, target) = (s.current, s.target);
        let origin = s.current_platform().berth;
        s.set_notch(5);
        s.step(20.);
        s.set_notch(0);
        assert!(!s.move_reverser(false));
        s.set_notch(-9);
        s.step(20.);
        let (position, travelled) = (s.position, s.distance_travelled);
        assert!(position - origin > 120.);
        reverse(&mut s);
        s.driver_assist = true;
        s.set_notch(5);
        let mut top: f64 = 0.;
        for _ in 0..48 {
            s.step(0.25);
            top = top.max(s.velocity());
        }
        assert_eq!(top, 25.);
        assert_eq!(s.velocity(), 25.);
        assert!(s.position < position - 25.);
        assert!((s.distance_travelled - travelled - (position - s.position)).abs() < 1e-6);
        assert_eq!((s.current, s.target), (current, target));
        s.set_notch(0);
        assert!(!s.move_reverser(true));
        s.switch_mode();
        s.use_door();
        s.operate_ato();
        assert_eq!(s.mode, Mode::Drive);
        assert_eq!(s.doors, 0.);
        assert!(!s.ato);
        s.set_notch(-9);
        s.step(8.);
        assert_eq!(s.speed, 0.);
        assert!(s.position > origin);
        s.set_notch(5);
        s.step(120.);
        assert!(s.at_reverse_boundary());
        assert_eq!(s.position, origin);
        assert_eq!(s.speed, 0.);
        assert_eq!(s.notch, 5);
        assert!(s.results.is_empty());
        s.set_notch(-5);
        s.step(0.25);
        assert!(s.move_reverser(true) && s.move_reverser(false));
        s.set_notch(0);
        assert!(s.move_reverser(true));
        s.set_notch(5);
        s.step(3.);
        assert_eq!(s.position, origin);
        assert_eq!(s.notch, 0);
        s.switch_mode();
        s.step(4.);
        assert_eq!(s.reverser, Reverser::Forward);
        assert_eq!(s.mode, Mode::Ride);
        assert!(s.position > origin);
    }
}

#[test]
fn backing_up_after_an_overrun_records_the_place_where_it_stopped() {
    let mut s = locked("K2", 1., None);
    s.events.clear();
    let (target, marker) = (s.target, s.target_platform().berth);
    s.set_notch(4);
    s.position = marker - 2.;
    s.speed = 5.;
    s.step(12.);
    assert_eq!(s.phase, Phase::Missed);
    assert!(!s.move_reverser(false));
    s.set_notch(5);
    assert_eq!(s.notch, 4);
    s.recover();
    s.use_door();
    assert_eq!(s.phase, Phase::Missed);
    reverse(&mut s);
    let (position, travelled) = (s.position, s.distance_travelled);
    s.set_notch(5);
    s.step(1. / 60.);
    s.recover();
    s.step(2.);
    assert!(s.position < position && s.position > marker);
    s.set_notch(-8);
    s.step(4.);
    assert_eq!(s.phase, Phase::Missed);
    s.set_notch(1);
    // At a crawl, for the brake takes its time as well.
    for _ in 0..1500 {
        if s.position <= marker + 0.3 {
            break;
        }
        s.set_notch(i32::from(s.velocity() < 1.5));
        s.step(0.1);
    }
    assert_eq!(s.phase, Phase::Driving);
    s.set_notch(-8);
    s.step(5.);
    assert_eq!(s.phase, Phase::Stopped);
    assert!(s.position < marker && s.position > marker - 1.25);
    assert_eq!(s.notch, -8);
    assert_eq!(s.reverser, Reverser::Reverse);
    assert_eq!(s.current, target);
    assert!((s.distance_travelled - travelled - (position - s.position)).abs() < 1e-6);
    assert_eq!(s.results.len(), 1);
    assert!(!s.results[0].corrected && !s.results[0].automatic);
    assert_eq!(s.results[0].error, s.position - marker);
    let mut events = names(&s);
    events.retain(|e| matches!(e, EventName::Depart | EventName::Miss | EventName::Arrival));
    assert_eq!(events, [EventName::Depart, EventName::Miss, EventName::Arrival]);
    s.use_door();
    s.step(3.);
    s.use_door();
    s.step(4.5);
    s.set_notch(5);
    assert_eq!(s.phase, Phase::Closed);
    assert!(s.at_reverse_boundary());
    assert_eq!(s.notch, -8);
    s.set_notch(0);
    forward(&mut s);
    assert!(s.can_dispatch());
}

#[test]
fn a_rescue_from_a_neutral_section_only_goes_forward() {
    let mut s = locked("K1", 1., Some("서울역"));
    let cut = changeover_sections(&s.course).into_iter().find(|c| c.start > s.position).unwrap();
    s.set_notch(5);
    s.position = cut.end - 2.;
    s.set_notch(-9);
    s.step(1.);
    s.switch_power();
    s.step(1.);
    assert!(s.changeover.as_ref().unwrap().notice.to_string().contains("W 구원"));
    let position = s.position;
    reverse(&mut s);
    s.set_notch(5);
    s.step(4.);
    assert_eq!(s.position, position);
    forward(&mut s);
    s.set_notch(1);
    assert!(!s.move_reverser(false));
    s.step(5.);
    s.set_notch(-9);
    s.step(4.);
    assert!(s.position > cut.end);
    reverse(&mut s);
    s.set_notch(5);
    s.step(20.);
    assert_eq!(s.position, cut.end);
    assert!(s.at_reverse_boundary() && !s.changeover.as_ref().unwrap().neutral);
}

#[test]
fn passengers_and_wrecks_have_no_reverser() {
    let mut s = locked("K2", 1., None);
    s.switch_mode();
    assert!(!s.move_reverser(false));
    s.switch_mode();
    s.set_notch(1);
    s.set_notch(0);
    s.derail(Cause::Collision, 0, 1.);
    assert!(!s.move_reverser(false));
}

#[test]
fn nothing_can_be_requested_before_the_departure_buzzer_ends() {
    let mut s = locked("K2", 1., None);
    s.events.clear();
    s.use_door();
    s.step(3.);
    s.use_door();
    s.step(3.7);
    use EventName::*;
    assert_eq!(names(&s), [Unlock, Opened, Close, Lock, Buzzer]);
    assert!(s.buzzer > 0.6 && !s.can_dispatch() && !s.traction_ready());
    s.set_notch(4);
    s.operate_ato();
    assert!(!s.ato && s.notch == 0);
    s.use_door();
    assert_eq!(s.buzzer, 0.);
    s.step(3.);
    s.use_door();
    s.step(4.3);
    s.set_notch(1);
    s.operate_ato();
    s.step(2.);
    assert!(!s.ato && s.notch == 0 && s.can_dispatch());
    assert_eq!(s.phase, Phase::Closed);
    assert!(s.select_reverser(Reverser::Reverse) && s.select_reverser(Reverser::Neutral));
    s.set_notch(2);
    assert_eq!(s.notch, 0);
    assert!(s.select_reverser(Reverser::Forward));
    s.set_notch(2);
    s.step(2.);
    assert!(s.speed > 0.);
}

#[test]
fn a_stop_keeps_its_place_and_brake_while_the_doors_open_and_close() {
    for auto in [true, false] {
        for brake in [-3, -9] {
            let mut s = locked("K2", 1., None);
            let (target, marker) = (s.target, s.target_platform().berth);
            if auto {
                s.toggle_auto_doors();
            }
            s.set_notch(1);
            s.position = marker - 0.72;
            s.speed = 0.24;
            s.set_notch(brake);
            s.step(1.);
            let d = s.position;
            assert!(d > marker - 0.72 && d < marker - 0.4);
            assert_eq!(s.current, target);
            assert_eq!(s.last_error, d - marker);
            if !auto {
                s.use_door();
            }
            s.step(3.);
            assert_eq!(s.phase, Phase::Open);
            assert_eq!(s.notch, brake);
            if !auto {
                s.use_door();
            }
            s.step(24.);
            assert_eq!(s.phase, Phase::Closed);
            assert_eq!((s.position, s.speed), (d, 0.));
            assert_eq!(s.notch, brake);
            assert_eq!(s.reverser, Reverser::Forward);
            assert!(s.select_reverser(Reverser::Neutral) && s.select_reverser(Reverser::Forward));
            s.use_door();
            s.step(20.);
            assert!(!s.auto_doors && s.phase == Phase::Open);
            assert_eq!(s.notch, brake);
        }
    }
}

#[test]
fn doors_do_not_move_a_train_outside_the_stopping_range() {
    let mut s = locked("K2", 1., None);
    let marker = s.target_platform().berth;
    s.set_notch(1);
    s.set_notch(-5);
    s.position = marker - 2.;
    s.step(1.);
    s.recover();
    s.use_door();
    assert_eq!(s.position, marker - 2.);
    assert_eq!(s.phase, Phase::Driving);
    s.position = marker + 4.;
    s.step(1.);
    assert_eq!(s.phase, Phase::Missed);
    assert_eq!(s.notch, -5);
    // In reverse the marker is passed as well.
    reverse(&mut s);
    s.set_notch(4);
    s.step(8.);
    assert!(s.speed > 0. && s.position < marker - 2.);
    s.set_notch(-4);
    s.step(16.);
    assert_eq!(s.speed, 0.);
    assert_eq!(s.phase, Phase::Driving);
    assert!(s.results.is_empty());
    s.set_notch(0);
    assert!(s.select_reverser(Reverser::Forward));
    s.set_notch(2);
    s.step(2.);
    assert!(s.speed > 0.);
}

#[test]
fn a_lower_power_notch_does_not_restart_a_train_the_assistance_has_stopped() {
    let mut s = locked("K2", 1., None);
    s.driver_assist = true;
    s.toggle_auto_doors();
    s.set_notch(5);
    s.step(240.);
    assert_eq!(s.phase, Phase::Closed);
    assert_eq!(s.notch, 5);
    let d = s.position;
    assert_eq!(d - s.current_platform().berth, s.last_error);
    assert!(s.last_error.abs() < 0.25);
    s.set_notch(4);
    s.step(1.);
    assert_eq!(s.notch, 4);
    assert_eq!(s.position, d);
    s.set_notch(0);
    s.set_notch(2);
    s.step(2.);
    assert!(s.position > d);
}
