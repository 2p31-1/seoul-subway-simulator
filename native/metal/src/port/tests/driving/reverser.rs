use crate::{locked, names};
use seoul_port::seoul::changeover::changeover_sections;
use seoul_port::simulation::{ARRIVAL_WINDOW, Cause, EventName, Mode, Overrun, Phase, REVERSE_SPEED, Reverser, Simulation};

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

/// Exercise the normal missed-stop transition, including an active ATO leg.
fn miss(s: &mut Simulation, by: f64, ato: bool) {
    if ato {
        s.operate_ato();
        s.step(0.25);
        assert!(s.ato);
    } else {
        s.set_notch(2);
    }
    assert_eq!(s.phase, Phase::Driving);
    s.position = s.target_platform().berth + by;
    s.speed = 0.;
    s.notch = -8;
    s.settle();
    s.step(0.1);
    assert_eq!((s.phase, s.ato, s.doors), (Phase::Missed, ato, 0.));
}

fn finish_correction(s: &mut Simulation) {
    let (target, at, travelled) = (s.target, s.position, s.distance_travelled);
    // The 60 Hz sample begins here. A moving handover or restore may
    // already be part way through a correction.
    let (since, initial, mode, ato) = (s.elapsed, s.speed, s.mode, s.ato);
    let wait_at = (s.phase == Phase::Missed).then_some(s.elapsed - s.stage);
    let mut reverse_at = (s.phase == Phase::Driving).then_some(s.elapsed - s.stage);
    let mut peak = initial;
    let mut moving = false;
    for _ in 0..60 * 120 {
        let before = s.position;
        s.step(1. / 60.);
        if s.reverser == Reverser::Reverse && s.phase == Phase::Driving {
            reverse_at.get_or_insert(s.elapsed - s.stage);
        }
        peak = peak.max(s.speed);
        assert!(s.speed <= REVERSE_SPEED && s.position <= before && before - s.position <= REVERSE_SPEED / 60. + 1e-7);
        if s.phase == Phase::Stopped {
            break;
        }
        assert_eq!(s.doors, 0.);
        moving |= s.speed > 0.;
    }
    assert!(moving && s.phase == Phase::Stopped);
    assert_eq!((s.current, s.speed, s.reverser), (target, 0., Reverser::Forward));
    assert!((s.distance_travelled - travelled - (at - s.position)).abs() < 1e-6);
    assert!(s.last_error.abs() < 0.05, "stopped off the mark by {}", s.last_error);
    assert_eq!(s.results.len(), 1);
    assert!(s.results[0].automatic && s.results[0].corrected);
    let stopped = s.position;
    let (arrival, error, shut) = (s.elapsed, s.last_error, s.doors);
    s.step(3.);
    let open_ms = s.events.iter().rev().find(|(e, _)| *e == EventName::Opened)
        .map(|(_, t)| ((t - arrival) * 1000.).round() as i64);
    if let (Some(wait), Some(go)) = (wait_at, reverse_at) {
        eprintln!("overrun warning {} {:+} warning_s={:.4}", s.course.line.code, s.course.dir, go - wait);
    }
    eprintln!(
        "overrun correct {} {:+} {} {:?} ato={} sampled_m={:.4} initial_kmh={:.3} peak_sample_kmh={:.3} reverse_to_stop_ms={:?} sample_to_stop_s={:.4} mark_error_m={:.6} doors={:.3}->{:.3} open_after_stop_ms={:?} phase={:?}",
        s.course.line.code, s.course.dir, s.course.stations[target].stop.name, mode, ato,
        at - stopped, initial * 3.6, peak * 3.6, reverse_at.map(|t| ((arrival - t) * 1000.).round() as i64),
        arrival - since, error, shut, s.doors, open_ms, s.phase,
    );
    assert!(matches!(s.phase, Phase::Open | Phase::End) && !s.ato);
    assert_eq!((s.doors, s.position), (1., stopped));
    assert_eq!(names(s).iter().filter(|&&e| e == EventName::Arrival).count(), 1);
}

#[test]
fn overrun_ride_and_one_leg_ato_back_to_the_berth_before_unlocking() {
    for dir in [-1., 1.] {
        for ato in [false, true] {
            let mut s = locked("K2", dir, Some("강남"));
            miss(&mut s, if ato { ARRIVAL_WINDOW + 0.01 } else { 8. }, ato);
            let at = s.position;
            if !ato {
                s.step(12.);
                assert_eq!(s.phase, Phase::Missed);
                s.switch_mode();
                assert_eq!(s.mode, Mode::Ride);
            }
            let warning = s.elapsed - s.stage;
            s.step(1.);
            assert_eq!((s.phase, s.position, s.doors, s.overrun), (Phase::Missed, at, 0., None));
            s.step(0.5);
            eprintln!(
                "overrun handoff K2 {dir:+} ato={ato} excess_m={:.4} warning_s={:.4} decision={:?} doors={:.3}",
                at - s.target_platform().berth, s.elapsed - s.stage - warning, s.overrun, s.doors,
            );
            assert_eq!((s.reverser, s.overrun.take()), (Reverser::Reverse, Some(Overrun::Back)));
            finish_correction(&mut s);
            if ato {
                s.step(15.);
                assert_eq!((s.mode, s.phase, s.doors), (Mode::Drive, Phase::Open, 1.));
            }
        }
    }
}

#[test]
fn overrun_handover_while_reversing_and_manual_cancellation() {
    let mut s = locked("K2", 1., Some("강남"));
    miss(&mut s, 12., false);
    reverse(&mut s);
    s.set_notch(4);
    crate::until(&mut s, |s| s.speed > 0.4);
    let state = (s.position, s.speed);
    let handoff = s.elapsed;
    s.switch_mode();
    assert_eq!((s.mode, s.reverser), (Mode::Ride, Reverser::Reverse));
    assert_eq!((s.position, s.speed), state);
    crate::until(&mut s, |s| s.phase == Phase::Missed);
    eprintln!(
        "overrun moving_handoff K2 +1 entry_kmh={:.3} coast_m={:.4} brake_s={:.4} excess_left_m={:.4} doors={:.3}",
        state.1 * 3.6, state.0 - s.position, s.elapsed - s.stage - handoff, s.position - s.target_platform().berth, s.doors,
    );
    assert!(s.position < state.0 && s.position > s.target_platform().berth);
    finish_correction(&mut s);

    let mut s = locked("K2", -1., Some("강남"));
    miss(&mut s, 10., true);
    crate::until(&mut s, |s| s.speed > 0.3);
    let cancelled = (s.elapsed, s.speed);
    s.set_notch(-8);
    assert!(!s.ato);
    s.step(12.);
    eprintln!(
        "overrun manual_cancel K2 -1 entry_kmh={:.3} observed_s={:.3} phase={:?} speed_kmh={:.3} notch={} doors={:.3} arrivals={}",
        cancelled.1 * 3.6, s.elapsed - cancelled.0, s.phase, s.speed * 3.6, s.notch, s.doors, s.results.len(),
    );
    assert_eq!((s.phase, s.speed, s.notch, s.doors), (Phase::Missed, 0., -8, 0.));
    assert!(s.results.is_empty());
}

#[test]
fn overrun_after_the_limit_or_with_an_intercity_follower_skips_only_the_missed_call() {
    let mut far = locked("K2", 1., Some("강남"));
    let limit = (far.course.half_train + 20.).min(120.);
    miss(&mut far, limit + 0.01, false);
    let mut followed = locked("Kc", 1., Some("회기"));
    let rear = followed.position + followed.course.half_train + 700.;
    miss(&mut followed, 4., false);
    followed.set_signals(true);
    assert!(followed.signals.as_mut().unwrap().park_guest(rear, 1e5));
    assert!(followed.signals.as_ref().unwrap().guests(followed.service_time()).any(|t| t.at < followed.position));
    for mut s in [far, followed] {
        let (here, next, at) = (s.current, s.calls[2], s.position);
        let excess = at - s.target_platform().berth;
        s.switch_mode();
        let warning = s.elapsed - s.stage;
        s.step(1.4);
        eprintln!(
            "overrun skip {} reason={} excess_m={excess:.4} warning_s={:.4} decision={:?} target={} delta_m={:.4} doors={:.3} arrivals={}",
            s.course.line.code, if s.course.line.code == "K2" { "limit" } else { "follower" },
            s.elapsed - s.stage - warning, s.overrun, s.target_platform().stop.name,
            s.position - at, s.doors, s.results.len(),
        );
        assert_eq!((s.phase, s.current, s.target), (Phase::Driving, here, next));
        assert_eq!(s.overrun, Some(Overrun::Next(next)));
        assert!(s.position >= at && s.doors == 0. && s.results.is_empty());
        assert!(!names(&s).contains(&EventName::Arrival));
    }
}

#[test]
fn overrun_limit_is_inclusive_but_a_turnout_in_the_return_path_still_blocks_it() {
    use seoul_port::scene::turnout::{Road, turnouts};

    // Select by the track data, not by a guessed turnout location.
    for (key, blocked) in [("K2", false), ("K9", true)] {
        let mut s = locked(key, 1., None);
        let half = s.course.half_train;
        let limit = (half + 20.).min(120.);
        let pair = s.calls.windows(2).find(|pair| {
            let marker = s.course.stations[pair[1]].berth;
            let points = turnouts(&s.course).iter().any(|t| {
                t.main == Road::Own && t.start.max(t.end) >= marker - half && t.start.min(t.end) <= marker + half + limit
            });
            pair[1] < s.last && points == blocked
        }).expect("ordinary station or approach to a passing loop");
        (s.current, s.target) = (pair[0], pair[1]);
        let target = s.target;
        miss(&mut s, limit, false);
        let excess = s.position - s.target_platform().berth;
        s.switch_mode();
        let warning = s.elapsed - s.stage;
        s.step(1.4);
        eprintln!(
            "overrun boundary {key} turnout={blocked} limit_m={limit:.4} excess_m={excess:.4} warning_s={:.4} decision={:?} target={} doors={:.3}",
            s.elapsed - s.stage - warning, s.overrun, s.target_platform().stop.name, s.doors,
        );
        if blocked {
            assert!(s.target > target);
            assert_eq!(s.overrun, Some(Overrun::Next(s.target)));
        } else {
            assert_eq!((s.target, s.overrun), (target, Some(Overrun::Back)));
        }
    }
}

#[test]
fn overrun_resume_keeps_the_wait_the_moving_brake_and_the_departure_boundary() {
    use seoul_port::scene::world::view::Mode as View;
    use seoul_port::seoul::environment::Preferences;
    use seoul_port::session::Pick;
    use seoul_port::simulation::saved::{Look, Saved};

    let pick = Pick { key: "K2".into(), index: crate::stop("K2", "강남"), dir: 1., booking: None, vehicle: "312025".into() };
    let look = Look { view: View::Passenger, car: 0, sitting: false, at: None, cab: None };
    let fresh = || locked("K2", 1., Some("강남"));
    let resume = |s: &Simulation, boundary: Option<f64>| {
        let mut text = Saved::new(s, &pick, look, "real", 1.76e12).unwrap().write();
        if let Some(d) = boundary {
            let mut saved: serde_json::Value = serde_json::from_str(&text).unwrap();
            saved["sim"]["reverseBoundary"] = d.into();
            text = saved.to_string();
        }
        let saved = Saved::read(&text, &crate::NETWORK).unwrap();
        let mut next = fresh();
        next.resume(&saved, "real", &Preferences::default(), 1.76e12).unwrap();
        assert_eq!((next.phase, next.mode, next.reverser), (s.phase, s.mode, s.reverser));
        assert!(next.events.is_empty() && next.overrun.is_none());
        assert!((next.position - s.position).abs() < 1e-7 && (next.speed - s.speed).abs() < 1e-7);
        next
    };
    let mut s = fresh();
    miss(&mut s, 8., false);
    s.switch_mode();
    s.step(0.8);
    let marker = s.target_platform().berth;
    let mut blocked = resume(&s, Some(marker + 0.01));
    let blocked_at = blocked.elapsed;
    blocked.step(0.6);
    assert_eq!(blocked.overrun, Some(Overrun::Next(s.calls[2])));
    let mut allowed = resume(&s, Some(marker));
    let allowed_at = allowed.elapsed;
    allowed.step(0.6);
    eprintln!(
        "overrun restored K2 +1 waited_s={:.4} boundary_plus_1cm={:?} wait_left_s={:.4} doors={:.3} boundary_equal={:?} wait_left_s={:.4} doors={:.3}",
        s.stage, blocked.overrun, blocked.elapsed - blocked.stage - blocked_at, blocked.doors,
        allowed.overrun, allowed.elapsed - allowed.stage - allowed_at, allowed.doors,
    );
    assert_eq!(allowed.overrun, Some(Overrun::Back));
    crate::until(&mut allowed, |s| s.speed > 0.3);
    let mut moving = resume(&allowed, None);
    eprintln!("overrun restored_moving K2 +1 entry_kmh={:.3} doors={:.3}", moving.speed * 3.6, moving.doors);
    finish_correction(&mut moving);
    assert!(moving.overrun.is_none());
}

#[test]
fn overrun_at_the_last_stop_ends_only_after_a_real_arrival() {
    for far in [false, true] {
        let mut s = locked("K4", 1., Some("정왕"));
        assert_eq!(s.target, s.last);
        // Model the stand after braking without driving into a buffer.
        s.phase = Phase::Missed;
        s.position = s.target_platform().berth + if far { 121. } else { 3. };
        let at = s.position;
        s.switch_mode();
        let since = s.elapsed;
        eprintln!("overrun terminal K4 +1 far={far} excess_m={:.4}", at - s.target_platform().berth);
        if far {
            s.step(20.);
            eprintln!(
                "overrun terminal_hold observed_s={:.3} decision={:?} delta_m={:.4} doors={:.3} arrivals={} phase={:?}",
                s.elapsed - since, s.overrun, s.position - at, s.doors, s.results.len(), s.phase,
            );
            assert_eq!((s.phase, s.position, s.doors), (Phase::Missed, at, 0.));
            assert_eq!(s.overrun.take(), Some(Overrun::Hold));
            s.step(3.);
            assert!(s.overrun.is_none() && s.results.is_empty());
        } else {
            finish_correction(&mut s);
            assert_eq!(s.phase, Phase::End);
        }
    }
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
