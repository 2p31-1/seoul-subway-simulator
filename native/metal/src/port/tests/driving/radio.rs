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
