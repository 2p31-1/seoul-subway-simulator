//! 열차 무전. docs/driving-radio.md
use crate::signals::{lines, trip};
use seoul_port::drive::fall::Fall;
use seoul_port::drive::radio::{From, Kind, Rule};
use seoul_port::seoul::environment::Weather;
use seoul_port::simulation::{Mode, Phase};
use std::collections::BTreeMap;

const STEP: f64 = 1. / 60.;

/// Orders come at the right moments, and no trip gets stuck on one.
fn hear(part: usize) -> BTreeMap<Kind, usize> {
    let mut heard = BTreeMap::new();
    for (n, key) in lines().into_iter().enumerate().filter(|(n, _)| n % 3 == part) {
        for (i, hour) in [6., 8., 18., 23.8].into_iter().enumerate() {
            let dir = if (n + i) % 2 == 0 { 1. } else { -1. };
            let Some(mut s) = trip(key, dir, hour, Mode::Ride) else { continue };
            let fall = match i {
                1 => Fall { weather: Weather::Snow, amount: 60. },
                2 => Fall { weather: Weather::Rain, amount: if n % 2 == 0 { 100. } else { 75. } },
                _ => Fall { weather: Weather::Clear, amount: 40. },
            };
            s.set_fall(fall);
            s.set_radio(true, fall);
            let mut still = 0.;
            while s.phase != Phase::End && s.elapsed < 5400. {
                s.step(STEP);
                still = if s.speed == 0. { still + STEP } else { 0. };
                assert!(still < 1200., "{key} {dir} {hour}: {:?} {:?} {:?}", s.phase, s.radio.as_ref().unwrap().rules, s.signals.as_ref().map(|s| s.cab.clone()));
                assert!(s.phase != Phase::Missed, "{key} {dir} {hour}");
            }
            for _ in 0..120 {
                s.step(STEP);
            }
            let radio = s.radio.unwrap();
            let orders = radio.log.iter().filter(|l| l.from == From::Control);
            assert!(orders.clone().count() < 160, "{key} {dir} {hour}: {}", orders.count());
            for l in &radio.log {
                assert!(!l.text.contains("역역") && !l.text.contains("  "), "{}", l.text);
                *heard.entry(l.kind).or_default() += 1;
            }
            if n < 3 {
                radio.log.iter().for_each(|l| println!("{key} {:5.0} {:?} {}", l.at, l.kind, l.text));
            }
            println!("{key} {dir} {hour}: {:?}", radio.marks);
        }
    }
    println!("{heard:?}");
    heard
}
#[test]
#[ignore = "takes minutes"]
fn many_kinds_of_orders_come_and_none_holds_a_train_for_ever() {
    let heard: Vec<_> = std::thread::scope(|s| {
        let parts: Vec<_> = (0..3).map(|p| s.spawn(move || hear(p))).collect();
        parts.into_iter().map(|p| p.join().unwrap()).collect()
    });
    let kinds: std::collections::BTreeSet<Kind> = heard.iter().flat_map(|h| h.keys().copied()).collect();
    println!("{} kinds: {kinds:?}", kinds.len());
    assert!(kinds.len() >= 25);
}

#[test]
fn a_driver_who_says_nothing_is_called_three_times() {
    let mut s = trip("K2", 1., 8., Mode::Drive).unwrap();
    s.set_radio(true, Fall { weather: Weather::Clear, amount: 40. });
    for _ in 0..60 * 60 {
        s.step(STEP);
    }
    let radio = s.radio.as_ref().unwrap();
    let words: Vec<_> = radio.log.iter().map(|l| (l.from, &*l.text)).collect();
    // The call, the answer, and only then the order.
    assert!(words[0].0 == From::Control && words[0].1.ends_with("관제 이상."), "{words:?}");
    assert!(words[1].0 == From::Driver && words[1].1.starts_with("예, "), "{words:?}");
    assert_eq!(words.iter().filter(|w| w.1.contains("감도")).count(), 3, "{words:?}");
    assert_eq!(radio.marks.missed, 1);
    assert!(!s.answer_radio());
}
#[test]
fn the_order_to_go_slowly_counts_for_the_limit_and_the_score() {
    let mut s = trip("K5", 1., 11., Mode::Drive).unwrap();
    s.set_radio(true, Fall { weather: Weather::Clear, amount: 40. });
    s.step(4.);
    // Nothing to repeat before the order is given.
    assert!(!s.answer_radio());
    s.step(8.);
    assert!(s.answer_radio());
    let limit = s.line_speed();
    let from = s.position;
    s.radio.as_mut().unwrap().rules.push((Kind::SlowZone, Rule::Slow { from, to: from + 100., limit: 30. }));
    assert!(limit > 30. && s.line_speed() == 30.);
    assert_eq!(s.radio.as_ref().unwrap().marks.score(), Some(100.));
}
/// Only ordinary calls are left when the settings keep incidents away.
#[test]
fn without_incidents_only_ordinary_calls_come() {
    let mut kinds = std::collections::BTreeSet::new();
    for (key, hour) in [("K2", 8.), ("Kc", 18.), ("K5", 23.8)] {
        let Some(mut s) = trip(key, 1., hour, Mode::Ride) else { continue };
        let fall = Fall { weather: Weather::Rain, amount: 100. };
        s.set_fall(fall);
        s.set_radio(true, fall);
        s.set_incidents(false);
        while s.phase != Phase::End && s.elapsed < 3600. {
            s.step(STEP * 3.);
        }
        for l in &s.radio.as_ref().unwrap().log {
            assert!(!l.kind.incident(), "{key} {:?} {}", l.kind, l.text);
            kinds.insert(l.kind);
        }
    }
    println!("{kinds:?}");
    assert!(kinds.contains(&Kind::Check));
}
/// What has happened is over as soon as they are switched off.
#[test]
fn switching_incidents_off_ends_them() {
    let mut s = trip("K5", 1., 11., Mode::Drive).unwrap();
    s.set_radio(true, Fall { weather: Weather::Clear, amount: 40. });
    let (from, now) = (s.position, s.elapsed);
    let radio = s.radio.as_mut().unwrap();
    radio.rules.push((Kind::SlowZone, Rule::Slow { from, to: from + 5000., limit: 30. }));
    radio.rules.push((Kind::Rescue, Rule::Stay { until: now + 500. }));
    radio.rules.push((Kind::PowerOff, Rule::NoPower { until: now + 500. }));
    assert!(s.line_speed() == 30. && s.radio.as_ref().unwrap().stay(now + 1.));
    s.set_incidents(false);
    let radio = s.radio.as_ref().unwrap();
    assert!(radio.rules.is_empty() && !radio.stay(now + 1.) && !radio.no_power(now + 1.));
    assert!(s.line_speed() > 30.);
}

/// Whoever hands over the train takes the order about the doors along.
#[test]
fn the_order_to_reopen_the_doors_does_not_hold_a_train_that_drives_itself() {
    for ato in [false, true] {
        let mut s = trip("K5", 1., 11., Mode::Drive).unwrap();
        s.set_radio(true, Fall { weather: Weather::Clear, amount: 40. });
        s.set_incidents(false);
        crate::lock(&mut s);
        s.step(1.);
        s.radio.as_mut().unwrap().rules.push((Kind::Doors, Rule::Doors { closed: false }));
        if ato {
            s.operate_ato();
            assert!(s.ato);
        } else {
            s.switch_mode();
            assert_eq!(s.mode, Mode::Ride);
        }
        for _ in 0..60 * 900 {
            if s.phase == Phase::Driving {
                break;
            }
            s.step(STEP);
        }
        assert_eq!(s.phase, Phase::Driving, "ato {ato}");
    }
}

#[test]
fn backing_up_to_the_mark_is_no_departure() {
    let mut s = trip("K5", 1., 11., Mode::Drive).unwrap();
    s.set_signals(false);
    s.set_radio(true, Fall { weather: Weather::Clear, amount: 40. });
    crate::lock(&mut s);
    s.step(1.);
    s.phase = Phase::Missed;
    s.position = s.target_platform().berth + 3.;
    s.step(STEP);
    let until = s.elapsed + 60.;
    s.radio.as_mut().unwrap().rules.push((Kind::Patient, Rule::Stay { until }));
    assert!(s.select_reverser(seoul_port::simulation::Reverser::Reverse));
    s.set_notch(1);
    assert_eq!(s.phase, Phase::Driving);
    s.step(STEP);
    let radio = s.radio.as_ref().unwrap();
    assert!(radio.rules.iter().any(|r| r.0 == Kind::Patient));
    assert_eq!(radio.marks.broken, 0);
}

#[test]
fn the_speed_for_the_weather_ends_with_the_weather() {
    let mut s = trip("K2", 1., 8., Mode::Drive).unwrap();
    let rain = |amount: f64| Fall { weather: Weather::Rain, amount };
    s.set_radio(true, rain(100.));
    let rule = Rule::Slow { from: 0., to: s.course.length, limit: 60. };
    s.radio.as_mut().unwrap().rules.push((Kind::Rain, rule));
    s.set_radio(true, rain(75.));
    assert_eq!(s.radio.as_ref().unwrap().limit(s.position), 60.);
    s.set_radio(true, Fall { weather: Weather::Clear, amount: 100. });
    assert_eq!(s.radio.as_ref().unwrap().limit(s.position), f64::INFINITY);
}

/// Less rain brings the higher speed, and only the end of it the release.
#[test]
fn control_tells_when_the_weather_no_longer_slows_the_train() {
    let mut s = trip("Kc", 1., 11., Mode::Ride).unwrap();
    let rain = |amount: f64| Fall { weather: Weather::Rain, amount };
    let count = |s: &seoul_port::simulation::Simulation, kind: Kind| {
        let log = &s.radio.as_ref().unwrap().log;
        log.iter().filter(|l| l.kind == kind && l.from == From::Control && l.text.contains("서행")).count()
    };
    let wait = |s: &mut seoul_port::simulation::Simulation, kind: Kind| {
        for _ in 0..60 * 1800 {
            if count(s, kind) > 0 || s.phase == Phase::End {
                break;
            }
            s.step(STEP);
        }
        assert_eq!(count(s, kind), 1, "{kind:?} at {:.0} s: {:?}", s.elapsed, s.radio.as_ref().unwrap().rules);
    };
    s.set_radio(true, rain(100.));
    wait(&mut s, Kind::Wind);
    s.set_radio(true, rain(75.));
    wait(&mut s, Kind::Rain);
    assert_eq!(count(&s, Kind::WeatherEnd), 0);
    s.set_radio(true, rain(20.));
    wait(&mut s, Kind::WeatherEnd);
    for _ in 0..60 * 120 {
        s.step(STEP);
    }
    assert_eq!(count(&s, Kind::WeatherEnd), 1);
}

/// Without electric braking: by hand it takes the switch, by itself nothing.
#[test]
fn the_order_to_cut_out_the_electric_brake_is_checked_at_the_next_stop() {
    let begin = || {
        let mut s = trip("K5", 1., 11., Mode::Drive).unwrap();
        s.set_signals(false);
        s.set_radio(true, Fall { weather: Weather::Clear, amount: 40. });
        s.set_incidents(false);
        crate::lock(&mut s);
        s.step(1.);
        s.radio.as_mut().unwrap().rules.push((Kind::Fault, Rule::NoRegen));
        s
    };
    for cut in [false, true] {
        let mut s = begin();
        if cut {
            s.toggle_regen();
        }
        s.set_notch(1);
        s.step(STEP);
        assert_eq!(s.phase, Phase::Driving);
        (s.position, s.speed) = (s.target_platform().berth - 0.2, 0.);
        s.set_notch(-5);
        s.step(STEP);
        assert_eq!(s.phase, Phase::Stopped);
        s.step(STEP);
        let marks = s.radio.as_ref().unwrap().marks;
        assert_eq!((marks.kept, marks.broken), if cut { (1, 0) } else { (0, 1) });
    }
    let mut s = begin();
    s.operate_ato();
    for _ in 0..60 * 900 {
        if s.phase == Phase::Stopped {
            break;
        }
        s.step(STEP);
    }
    assert_eq!(s.phase, Phase::Stopped);
    s.step(STEP);
    assert_eq!(s.radio.as_ref().unwrap().marks.broken, 0);
}

#[test]
fn a_stop_signal_passed_is_told_again_after_the_trains_were_switched_off() {
    let mut s = trip("K2", 1., 8., Mode::Drive).unwrap();
    s.set_radio(true, Fall { weather: Weather::Clear, amount: 40. });
    s.set_incidents(false);
    s.step(4.);
    s.step(8.);
    assert!(s.answer_radio());
    for _ in 0..2 {
        s.set_signals(false);
        s.step(STEP);
        s.set_signals(true);
        s.signals.as_mut().unwrap().cab.passed = 1;
        s.step(STEP);
        s.step(8.);
        assert!(s.answer_radio());
    }
    let calls = s.radio.as_ref().unwrap().log.iter();
    assert_eq!(calls.filter(|l| l.kind == Kind::RedPassed && l.text.ends_with("열차, 관제 이상.")).count(), 2);
}

#[test]
fn doors_opened_again_may_close_by_themselves() {
    let mut s = trip("K5", 1., 11., Mode::Drive).unwrap();
    s.set_radio(true, Fall { weather: Weather::Clear, amount: 40. });
    let radio = s.radio.as_mut().unwrap();
    radio.rules.push((Kind::Doors, Rule::Doors { closed: false }));
    assert!(radio.stay(0.));
    radio.rules[0].1 = Rule::Doors { closed: true };
    assert!(!radio.stay(0.));
}

/// However late the train comes, the passenger is still to be helped off.
#[test]
fn a_patient_is_helped_off_after_a_late_arrival() {
    let mut s = trip("K5", 1., 11., Mode::Ride).unwrap();
    s.set_signals(false);
    s.set_radio(true, Fall { weather: Weather::Clear, amount: 40. });
    s.set_incidents(false);
    let until = |s: &mut seoul_port::simulation::Simulation, phase: Phase| {
        for _ in 0..60 * 900 {
            if s.phase == phase {
                return s.elapsed;
            }
            s.step(STEP);
        }
        panic!("never {phase:?}, but {:?}", s.phase);
    };
    until(&mut s, Phase::Driving);
    // Control calls on the way. An order given at the platform ends with the departure.
    s.step(1.);
    let now = s.elapsed;
    s.radio.as_mut().unwrap().rules.push((Kind::Patient, Rule::Stay { until: now + 1. }));
    let arrived = until(&mut s, Phase::Stopped);
    let left = until(&mut s, Phase::Driving);
    assert!(left - arrived >= 60., "left after {:.0} s", left - arrived);
}

/// 번호 없이 가는 열차는 어느 운영사에서도 "임시열차"다. "제"는 번호 앞에만 붙는다.
#[test]
fn a_train_without_a_number_is_a_special_one() {
    for (key, booked) in [("K1", false), ("K3", false), ("K1", true)] {
        let mut s = if booked { trip(key, 1., 8., Mode::Drive).unwrap() } else { crate::start(key, 1., None, Mode::Drive) };
        let fall = Fall { weather: Weather::Clear, amount: 40. };
        s.set_fall(fall);
        s.set_radio(true, fall);
        let call = match &s.plan.train {
            Some(train) => format!("제{}열차 기관사", train.number),
            None if key == "K1" => "임시열차 기관사".into(),
            None => "임시열차".into(),
        };
        assert_eq!(s.plan.train.is_some(), booked, "{key}");
        s.step(STEP);
        let what = *s.asks().first().unwrap_or_else(|| panic!("{key}: 물을 것이 없음"));
        assert!(s.ask(what), "{key}");
        for _ in 0..60 * 60 {
            s.step(STEP);
        }
        let said: Vec<_> = s.radio.as_ref().unwrap().log.iter().map(|l| l.text.as_str()).collect();
        assert!(said.iter().any(|t| t.contains(&call)), "{key} {booked}: {said:?}");
        assert!(!said.iter().any(|t| t.contains("제임시")), "{key} {booked}: {said:?}");
    }
}
