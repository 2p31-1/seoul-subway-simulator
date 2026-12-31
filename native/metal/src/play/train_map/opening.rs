//! The normal play/UI path with an inert scene. There is no GPU, UIKit,
//! saved game, screen capture or injected device event in this measurement.
use super::*;
use seoul_ui::{interface::Element, train_map::{compare_headings, data::Source, take_first_paint}};
use std::{cell::Cell, io::Write, time::{Duration, Instant}};

const MONDAY_NOON: f64 = (1_798_383_600. + 43_200.) * 1000.;
thread_local! {
    static REQUESTS: Cell<Option<[usize; 5]>> = const { Cell::new(None) };
    static LOAD: Cell<[u64; 4]> = const { Cell::new([0; 4]) };
    static VISITS: Cell<usize> = const { Cell::new(0) };
}

pub(crate) fn adopted(bytes: usize) {
    VISITS.with(|v| v.set(bytes));
}

pub(crate) fn loaded(unzip: Duration, decode: Duration) {
    LOAD.with(|t| t.set([unzip.as_micros() as u64, decode.as_micros() as u64, 0, 0]));
}

pub(crate) fn located(time: Duration, trains: usize) {
    LOAD.with(|t| {
        let [unzip, decode, ..] = t.get();
        t.set([unzip, decode, time.as_micros() as u64, trains as u64]);
    });
}

// Observe the real request stream before it is consumed. A cancel is
// allowed only on the transition which causes it, never while dragging.
pub(crate) fn observe(request: &Request) {
    REQUESTS.with(|q| {
        let Some(mut counts) = q.get() else { return };
        counts[match request {
            Request::Press(Act::TrainMap) => 0,
            Request::Tap(Act::TrainMap) => 1,
            Request::Release(Act::TrainMap) => 2,
            Request::Touch(touch::Command::Release) => 3,
            _ => 4,
        }] += 1;
        q.set(Some(counts));
    });
}

fn audit() {
    REQUESTS.with(|q| assert!(q.replace(Some([0; 5])).is_none()));
}

fn expect(step: &str, button: usize, cancel: usize) {
    let events = REQUESTS.with(|q| q.take().unwrap());
    assert_eq!(events, [button, button, button, cancel, 0], "{step}");
}

fn phone(portrait: bool, small: bool) -> (Window, [f32; 4]) {
    let (width, height, insets) = match (portrait, small) {
        (true, false) => (430., 932., [59., 0., 34., 0.]),
        (false, false) => (932., 430., [0., 59., 21., 59.]),
        (true, true) => (320., 568., [20., 0., 0., 0.]),
        (false, true) => (568., 320., [0.; 4]),
    };
    (Window { width, height, scale: 2. }, insets)
}

fn centre([x, y, w, h]: [f32; 4]) -> (f32, f32) {
    (x + w * 0.5, y + h * 0.5)
}

fn button(p: &Player, label: &str) -> Element {
    p.session.ui.elements().into_iter().find(|e| e.kind == "button" && !e.disabled && e.label == label)
        .unwrap_or_else(|| panic!("missing enabled {label}"))
}

fn touch_button(p: &mut Player, label: &str) {
    let (x, y) = centre(button(p, label).rect);
    p.point(Finger::Down, x, y, true);
    p.point(Finger::Up, x, y, true);
    p.frame();
}

fn bounds(p: &Player, (w, [t, r, b, l]): (Window, [f32; 4])) -> [f32; 4] {
    let all = p.session.ui.elements();
    let buttons: Vec<_> = all.iter().filter(|e| e.kind == "button").collect();
    assert!(buttons.len() >= 10);
    for (i, e) in buttons.iter().enumerate() {
        let [x, y, a, h] = e.rect;
        assert!(x >= l - 0.5 && x + a <= w.width - r + 0.5 && y >= t - 0.5 && y + h <= w.height - b + 0.5,
            "clipped {i} {:?}", e.rect);
        assert!(a >= 43.5 && h >= 43.5, "small {i} {:?}", e.rect);
        for other in &buttons[..i] {
            let [u, v, c, d] = other.rect;
            assert!(x + a <= u + 0.5 || u + c <= x + 0.5 || y + h <= v + 0.5 || v + d <= y + 0.5,
                "overlap {i} {:?} {:?}", e.rect, other.rect);
        }
    }
    all.iter().find(|e| e.kind == "image").expect("no chart").rect
}

fn close(p: &mut Player) {
    audit();
    touch_button(p, "닫기");
    expect("close", 0, 2);
    assert_eq!(p.session.ui.sheet_name(), "");
    button(p, "계속 운행");
    button(p, "열차 위치");
    assert_eq!(p.session.game().unwrap().stage, Stage::Pause);
}

fn open(p: &mut Player, portrait: bool, repeat: bool) {
    let (x, y) = centre(button(p, "열차 위치").rect);
    take_first_paint();
    LOAD.with(|t| t.take());
    audit();
    let start = Instant::now();
    p.point(Finger::Down, x, y, true);
    p.point(Finger::Up, x, y, true);
    let button_done = Instant::now();
    p.frame();
    let done = Instant::now();
    let total = done.duration_since(start);
    let [unzip, decode, locate, trains] = LOAD.with(|t| t.take());
    let adopted = VISITS.with(|v| v.take());
    let [paint, frame, route, stops, marks, labels, image, shown, pairs, solved] = take_first_paint();
    let _ = writeln!(std::io::stderr().lock(),
        "map57 unit=us portrait={portrait} repeat={repeat} total={} within100ms={} event={} first_frame={} unzip={unzip} decode={decode} locate={locate} trains={trains} adopted_bytes={adopted} paint={paint} frame={frame} route={route} stops={stops} marks={marks} labels={labels} image={image} visible={shown} segments={pairs} solved={solved}",
        total.as_micros(), total <= Duration::from_millis(100), button_done.duration_since(start).as_micros(),
        done.duration_since(button_done).as_micros());
    expect("open", 1, 1);
    assert_eq!(p.session.ui.sheet_name(), "열차 위치");
    assert!(p.says("내 열차") && button(p, "지도").on);
    bounds(p, phone(portrait, false));
    assert!(trains > 0 && paint > 0 && shown > 0 && 0 < solved && solved < pairs);
    p.frame();
    assert_eq!(take_first_paint()[0], 0, "unchanged map was redrawn");
}

fn rotate_and_drag(p: &mut Player, portrait: bool) {
    audit();
    touch_button(p, "다이어그램");
    touch_button(p, "하루");
    expect("diagram", 0, 0);
    for (rotated, small) in [(!portrait, false), (portrait, true)] {
        let (window, safe) = phone(rotated, small);
        audit();
        p.session.ui.resize(window, true, safe);
        p.frame();
        expect("resize", 0, 1);
        bounds(p, phone(rotated, small));
        if !small {
            assert!(button(p, "다이어그램").on);
            audit();
            touch_button(p, "지도");
            expect("map tab", 0, 0);
        }
    }

    let at = centre(bounds(p, phone(portrait, true)));
    let (a, b) = (at.0 - 30., at.0 + 30.);
    audit();
    let touch = |p: &mut Player, phase, id, x| {
        assert!(p.session.event(p.scene.as_mut(), Event::Point { phase, id, x, y: at.1, touch: true }));
    };
    for (phase, id, x) in [(Finger::Down, 1, a), (Finger::Down, 2, b), (Finger::Up, 2, b), (Finger::Up, 1, a)] {
        touch(p, phase, id, x);
    }
    p.frame();
    for (phase, x) in [(Finger::Down, a), (Finger::Move, b), (Finger::Up, b)] {
        touch(p, phase, 1, x);
    }
    p.frame();
    expect("contacts", 0, 0);
    assert!(button(p, "지도").on);
    bounds(p, phone(portrait, true));
}

#[derive(Debug, PartialEq)]
enum Visit {
    Future,
    AtMarker,
    BeyondLast,
    Invalid,
}

// Local running trains must still have a future call. The intercity path
// can continue beyond the last stop on this branch or dwell on a mark.
fn check_visit(t: &seoul_ui::train_map::data::Train, now: f64, intercity: bool) -> Visit {
    if !t.pos.is_some_and(|pos| pos.iter().all(|x| x.is_finite())) || !t.d.is_finite() || !now.is_finite() {
        return Visit::Invalid;
    }
    let ahead = |c: &seoul_ui::train_map::data::Call| (c.d - t.d) * f64::from(t.dir);
    let Some(i) = t.next else {
        return if intercity && !t.calls.is_empty() && t.calls.iter().all(|c| {
            ahead(c) < -1.25 && c.dep.or(c.arr).is_some_and(|s| s.is_finite() && s <= now)
        }) { Visit::BeyondLast } else { Visit::Invalid };
    };
    let Some(c) = t.calls.get(i) else { return Visit::Invalid };
    let Some(s) = c.dep.or(c.arr).filter(|s| s.is_finite()) else { return Visit::Invalid };
    if s > now {
        Visit::Future
    } else if intercity && !c.pass && ahead(c).abs() <= 1.25 && now - s <= 15. + 1. / 60. {
        Visit::AtMarker
    } else {
        Visit::Invalid
    }
}

fn timetable(p: &Player) {
    let session = &p.session;
    let ride = session.ride.as_ref().unwrap();
    let catalog = session.ui.catalog();
    let start = Instant::now();
    let (map, added) = crate::train_map::tests::with_traffic(ride, &session.railway, catalog);
    let merge_us = start.elapsed().as_micros();
    assert!(!map.timetable_missing && !map.holiday && !map.estimated);
    assert_eq!(map.now, 43_215.);
    let (headings, full_us, pruned_us) = compare_headings(catalog, &map);
    let (mut strict, mut dwell, mut last, mut invalid) = (0, 0, 0, 0);
    let mut examples = [None, None];
    for t in map.trains.iter().filter(|t| t.source == Source::Timetable && t.pos.is_some()) {
        let result = check_visit(t, map.now, added.contains(&t.number));
        match result {
            Visit::Future => strict += 1,
            Visit::AtMarker => dwell += 1,
            Visit::BeyondLast => last += 1,
            Visit::Invalid => invalid += 1,
        }
        if let Some(i) = ["1154", "31"].iter().position(|&id| t.number == id) {
            examples[i] = Some(result);
        }
    }
    let _ = writeln!(std::io::stderr().lock(),
        "map57 independent_traffic_us={merge_us} headings={headings} full_us={full_us} pruned_us={pruned_us} future={strict} at_marker={dwell} past_last={last} invalid={invalid} samples_1154_31={examples:?}");
    assert!(strict > 0 && invalid == 0 && headings > 0, "visits {strict} {dwell} {last} {invalid} {examples:?}");
}

#[test]
fn first_train_map_and_repeat_without_device_or_live_input() {
    for portrait in [true, false] {
        let (window, safe) = phone(portrait, false);
        let mut p = Player::new(window.width, window.height);
        p.session.ui.resize(window, true, safe);
        let index = p.session.railway.line("K1").unwrap().stops.iter().position(|s| s.code == "133").unwrap();
        p.session.set_out(Pick { key: "K1".into(), index, dir: 1., booking: None, vehicle: "312025".into() }, Mode::Drive);
        p.frame();
        p.frame();
        p.press("KeyP");
        let ride = p.session.ride.as_mut().unwrap();
        assert_eq!(ride.game.stage, Stage::Pause);
        assert!(ride.game.sim.plan.service.is_none());
        ride.game.sim.environment_start = MONDAY_NOON;
        ride.game.sim.elapsed = 15.;
        ride.read();
        p.frame();
        let before = |p: &Player| {
            let s = p.sim();
            (s.elapsed, s.position, s.speed, s.current, s.notch, s.reverser, p.session.ui.pick(), p.session.ui.map_look())
        };
        let frozen = before(&p);
        let save = p.file.clone();
        open(&mut p, portrait, false);
        close(&mut p);
        open(&mut p, portrait, true);
        rotate_and_drag(&mut p, portrait);
        close(&mut p);
        assert_eq!(before(&p), frozen);
        assert_eq!(p.file, save);
        if !portrait { timetable(&p); }
    }
}

#[test]
fn emergency_release_cannot_mask_a_drive_request_or_a_broken_timetable() {
    use seoul_ui::train_map::data::{Call, Train};
    audit();
    observe(&Request::Touch(touch::Command::Release));
    observe(&Request::Touch(touch::Command::Notch(1)));
    observe(&Request::GoTo(0));
    observe(&Request::Return);
    observe(&Request::Tap(Act::Power));
    assert_eq!(REQUESTS.with(|q| q.take()), Some([0, 0, 0, 1, 4]));

    let mut t = Train { pos: Some([0., 0.]), dir: 1, next: Some(0),
        calls: vec![Call { arr: Some(43200.), ..Call::default() }], ..Train::default() };
    assert_eq!(check_visit(&t, 43215., true), Visit::AtMarker);
    assert_eq!(check_visit(&t, 43215., false), Visit::Invalid);
    assert_eq!(check_visit(&t, 43216., true), Visit::Invalid);
    t.next = None;
    assert_eq!(check_visit(&t, 43215., true), Visit::Invalid);
    t.d = 2.;
    assert_eq!(check_visit(&t, 43215., true), Visit::BeyondLast);
    assert_eq!(check_visit(&t, 43215., false), Visit::Invalid);
    t.next = Some(2);
    assert_eq!(check_visit(&t, 43215., true), Visit::Invalid);
    t.next = Some(0);
    t.pos = Some([f64::NAN, 0.]);
    assert_eq!(check_visit(&t, 43100., true), Visit::Invalid);
}
