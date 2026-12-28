//! Against the pictures and boxes which scripts/touch-reference.mjs saved
//! from Chromium.
//!
//!     TOUCH_REFERENCE=<folder> cargo test --release -- --ignored --nocapture touch
//!
//! TOUCH_STATES narrows the states, TOUCH_OUTPUT receives pictures.
use super::{
    Command, EMERGENCY, Fit, Fly, Kind, Part, Pointer, Press, Screen, Sheet, TouchHud, Way,
    draw::{Area, Draw, rgba},
    reading, visible_share,
    trip::{Journey, Phase, Scene, Trip, View},
};
use crate::canvas::surface::Surface;
use serde_json::Value;

fn number(v: &Value) -> f32 {
    v.as_f64().unwrap_or(0.) as f32
}

/// Recorded fingers, each run until one of them drags the lever. How that
/// goes is in `lever`.
#[test]
fn taps_and_holds_keep_their_meaning() {
    let all: Value = serde_json::from_str(include_str!("gestures.json")).unwrap();
    let journey: Journey = serde_json::from_value(all["journey"].clone()).unwrap();
    let first: Trip = serde_json::from_value(all["trip"].clone()).unwrap();
    let scene: Scene = serde_json::from_value(all["show"].clone()).unwrap();
    let mut checked = 0;
    for (n, run) in all["runs"].as_array().unwrap().iter().enumerate() {
        let mut trip = first.clone();
        let mut hud = TouchHud::new(Screen::new(393., 852., 2., [0.; 4]), 0.);
        hud.still = true;
        hud.follow(trip.phase);
        hud.update(&journey, &trip, &scene, 0.);
        let calls = std::cell::RefCell::new(Vec::<String>::new());
        let apply = |hud: &mut TouchHud, trip: &mut Trip| {
            for c in std::mem::take(&mut hud.commands) {
                let way = |w| if w == Way::Power { ("power", 1) } else { ("brake", -1) };
                let notch = |trip: &mut Trip, n: i32| {
                    trip.notch = n.clamp(-9, 5);
                    trip.ato = false;
                };
                match c {
                    Command::Notch(v) => {
                        calls.borrow_mut().push(format!("notch {v}"));
                        notch(trip, v);
                    }
                    Command::Hold(w) | Command::Step(w) => {
                        let (name, by) = way(w);
                        let from = if trip.ato { 0 } else { trip.notch };
                        calls.borrow_mut().push(format!("{} {name}", if c == Command::Hold(w) { "press" } else { "step" }));
                        notch(trip, from + by);
                    }
                    Command::Release => calls.borrow_mut().push("release".into()),
                    Command::EmergencyHint => calls.borrow_mut().push("hint".into()),
                    Command::Tap(_) | Command::Fly(..) | Command::Steer { .. } => (),
                }
            }
        };
        for (i, e) in run.as_array().unwrap().iter().enumerate() {
            if e["do"] == "move" && hud.pose.gripped && number(&e["dy"]).abs() >= 8. {
                break;
            }
            let time = e["t"].as_f64().unwrap();
            while let Some(at) = hud.due(time).filter(|&at| at <= time) {
                hud.update(&journey, &trip, &scene, at);
                apply(&mut hud, &mut trip);
                hud.update(&journey, &trip, &scene, at);
            }
            let part = match e["on"].as_str().unwrap_or("") {
                "power" => Some(Part::Handle(Press::Power)),
                "neutral" => Some(Part::Handle(Press::Neutral)),
                "brake" => Some(Part::Handle(Press::Brake)),
                "emergency" => Some(Part::Handle(Press::Emergency)),
                "views" => Some(Part::Toggle(Sheet::Views)),
                "cab" => Some(Part::Toggle(Sheet::Cab)),
                "menu" => Some(Part::Toggle(Sheet::Menu)),
                "drone" => Some(Part::View(View::Drone)),
                "door-auto" => Some(Part::AutoDoors),
                "sound" => Some(Part::Sound),
                "settings" => Some(Part::Settings),
                _ => None,
            };
            let (x, y) = match part {
                // An empty place in the scene.
                None => (150., 330.),
                Some(p) => {
                    // A disabled part is the bare lever.
                    let own = |s: &&super::Spot| s.part == p || p == Part::Handle(Press::Power) && s.name.starts_with("역행");
                    let spot = hud.spots().iter().find(own);
                    let a = spot.unwrap_or_else(|| panic!("{n}.{i} {p:?}")).area;
                    (a.x + a.w / 2., a.y + a.h / 2.)
                }
            };
            let id = e["id"].as_u64().unwrap_or(0);
            let dy = number(&e["dy"]);
            let mut send = |kind, y| {
                hud.pointer(&Pointer { kind, id, x, y, time }, &trip);
                apply(&mut hud, &mut trip);
            };
            match e["do"].as_str().unwrap() {
                "down" => send(Kind::Down, y),
                "move" => send(Kind::Move, y + dy),
                "up" => send(Kind::Up, y + dy),
                "lost" => send(Kind::Cancel, y + dy),
                "tap" => {
                    send(Kind::Down, y);
                    send(Kind::Up, y);
                }
                "cancel" => {
                    hud.cancel();
                    apply(&mut hud, &mut trip);
                }
                "set" => {
                    let set = &e["set"];
                    trip.phase = serde_json::from_value(set["phase"].clone()).unwrap();
                    trip.ato = set["ato"] == true;
                    trip.ato_available = set["atoAvailable"] == true;
                    trip.reverser = number(&set["reverser"]) as i32;
                    hud.follow(trip.phase);
                }
                _ => (),
            }
            hud.update(&journey, &trip, &scene, time);
            apply(&mut hud, &mut trip);
            let cues: Vec<_> = hud.pose.cues.iter().map(|c| format!("{c:?}").to_lowercase()).collect();
            let sheet = hud.sheet().map_or(String::new(), |s| format!("{s:?}").to_lowercase());
            let state = format!(
                "{}|{}|{}|{}|{}|{sheet}|{}",
                calls.borrow().join(","),
                trip.notch,
                i32::from(hud.pose.awake),
                i32::from(hud.pose.gripped),
                i32::from(hud.pose.arming.is_some()),
                cues.join(",")
            );
            assert_eq!(state, e["want"].as_str().unwrap(), "{n}번 동작 {i}: {e}");
            calls.borrow_mut().clear();
            checked += 1;
        }
    }
    println!("동작 {checked}개");
    assert!(checked > 800);
}

/// While a finger has the lever its notch is written large beside it.
#[test]
fn the_notch_is_shown_beside_the_finger() {
    let (j, mut t, mut scene) = example();
    for ((w, h), lefty) in [(393., 852.), (852., 393.), (320., 568.)].into_iter().flat_map(|s| [(s, false), (s, true)]) {
        scene.lefty = lefty;
        let mut hud = TouchHud::new(Screen::new(w, h, 3., [0.; 4]), 0.);
        hud.still = true;
        for notch in [5, 0, -8, EMERGENCY] {
            t.notch = notch;
            hud.update(&j, &t, &scene, 0.);
            let words = hud.frame.draws.len();
            let lever = hud.spots().iter().find(|s| s.part == Part::Lever).unwrap().area;
            let (x, y) = at(&hud, Part::Handle(Press::Brake));
            hud.pointer(&Pointer { kind: Kind::Down, id: 1, x, y, time: 10. }, &t);
            hud.update(&j, &t, &scene, 20.);
            let large = hud.frame.draws.iter().filter_map(Draw::line).filter(|a| a.h >= 30.).last().unwrap();
            assert!(hud.frame.draws.len() > words && !large.meets(lever), "{w}x{h} {lefty} {notch}: {large:?} {lever:?}");
            assert!(large.x >= 0. && large.right() <= w && large.y >= 0. && large.bottom() <= h);
            hud.pointer(&Pointer { kind: Kind::Up, id: 1, x, y, time: 30. }, &t);
        }
    }
}

/// The other way round: pulling gives power, pushing brakes, and the
/// emergency brake is at the upper end.
#[test]
fn a_lever_can_give_power_when_it_is_pulled() {
    let (j, mut t, scene) = example();
    (t.phase, t.ato, t.reverser, t.traction_ready, t.changeover) = (Phase::Driving, false, 1, true, None);
    for (w, h, insets) in [(393., 852., [59., 0., 34., 0.]), (852., 393., [0., 59., 21., 59.]), (320., 568., [0.; 4])] {
        let mut hud = TouchHud::new(Screen::new(w, h, 3., insets), 0.);
        hud.still = true;
        for pull_power in [false, true] {
            hud.fit(Fit { pull_power, ..Fit::default() }, 1.);
            t.notch = 0;
            hud.update(&j, &t, &scene, 0.);
            let place = |part| at(&hud, Part::Handle(part)).1;
            let places = [Press::Power, Press::Neutral, Press::Brake, Press::Emergency].map(place);
            assert!(places.is_sorted_by(|a, b| if pull_power { a > b } else { a < b }), "{w}x{h} {places:?}");
            // The knob is where the finger took it.
            let knob = |hud: &TouchHud| match &hud.frame.draws[hud.frame.knob.unwrap()] {
                Draw::Fill(a, ..) => a.y + a.h / 2.,
                _ => panic!("손잡이"),
            };
            let from = knob(&hud);
            let mut to = |by: f32| {
                let (x, y) = at(&hud, Part::Handle(Press::Neutral));
                let p = |kind, y, time| Pointer { kind, id: 1, x, y, time };
                hud.pointer(&p(Kind::Down, y, 10.), &t);
                hud.pointer(&p(Kind::Move, y + by, 20.), &t);
                let notch = hud.commands.iter().rev().find_map(|c| if let Command::Notch(n) = c { Some(*n) } else { None }).unwrap();
                hud.pointer(&p(Kind::Up, y + by, 30.), &t);
                hud.commands.clear();
                let mut moved = t.clone();
                moved.notch = notch;
                hud.update(&j, &moved, &scene, 40.);
                let way = knob(&hud) - from;
                hud.update(&j, &t, &scene, 50.);
                (notch, way)
            };
            let ((up, above), (down, below)) = (to(-40.), to(40.));
            assert!(above < 0. && below > 0., "{w}x{h}: 손잡이가 손가락과 반대로 간다 {above} {below}");
            assert!(if pull_power { up < 0 && down > 0 } else { up > 0 && down < 0 }, "{w}x{h} {pull_power}: {up} {down}");
            // A second pull beyond the last notch is the emergency brake.
            t.notch = -8;
            hud.update(&j, &t, &scene, 60.);
            let (x, y) = at(&hud, Part::Handle(Press::Brake));
            let far = if pull_power { -60. } else { 60. };
            hud.pointer(&Pointer { kind: Kind::Down, id: 1, x, y, time: 70. }, &t);
            hud.pointer(&Pointer { kind: Kind::Move, id: 1, x, y: y + far, time: 80. }, &t);
            hud.update(&j, &t, &scene, 1000.);
            assert!(hud.commands.contains(&Command::Notch(EMERGENCY)), "{w}x{h} {pull_power}: {:?}", hud.commands);
            // A finger on the lever does not go on when the way changes.
            hud.commands.clear();
            hud.fit(Fit { pull_power: !pull_power, ..Fit::default() }, 1.);
            assert_eq!(hud.commands, [Command::Release]);
            hud.commands.clear();
        }
    }
}

fn at(hud: &TouchHud, part: Part) -> (f32, f32) {
    let a = hud.spots().iter().find(|s| s.part == part).unwrap().area;
    (a.x + a.w / 2., a.y + a.h / 2.)
}
fn example() -> (Journey, Trip, Scene) {
    let all: Value = serde_json::from_str(include_str!("gestures.json")).unwrap();
    let part = |k: &str| all[k].clone();
    (
        serde_json::from_value(part("journey")).unwrap(),
        serde_json::from_value(part("trip")).unwrap(),
        serde_json::from_value(part("show")).unwrap(),
    )
}

#[test]
fn one_thumb_brakes_while_the_other_looks_around() {
    let (j, t, scene) = example();
    let mut hud = TouchHud::new(Screen::new(393., 852., 3., [59., 0., 34., 0.]), 0.);
    hud.update(&j, &t, &scene, 0.);
    let (x, y) = at(&hud, Part::Handle(Press::Brake));
    let p = |kind, id, x, y, time| Pointer { kind, id, x, y, time };
    assert!(hud.pointer(&p(Kind::Down, 1, x, y, 10.), &t));
    assert!(!hud.pointer(&p(Kind::Down, 2, 100., 300., 20.), &t), "장면은 카메라 몫");
    // The finger leaves the lever sideways and keeps it.
    assert!(hud.pointer(&p(Kind::Move, 1, 100., y + 55., 30.), &t));
    assert!(!hud.pointer(&p(Kind::Move, 2, 200., 300., 40.), &t));
    assert!(!hud.pointer(&p(Kind::Up, 2, x, y, 50.), &t), "레버 위에서 떼도 카메라 몫");
    assert_eq!(hud.commands, [Command::Notch(-3)]);
}

/// As in the page, where one place is kept for all fingers on the scene.
#[test]
fn the_last_finger_on_the_scene_tells_a_tap() {
    let (j, t, scene) = example();
    for (moved, awake) in [(0., true), (60., false)] {
        let mut hud = TouchHud::new(Screen::new(393., 852., 3., [59., 0., 34., 0.]), 0.);
        hud.update(&j, &t, &scene, 9000.);
        assert!(!hud.awake());
        let mut p = |kind, id, y, time| hud.pointer(&Pointer { kind, id, x: 200., y, time }, &t);
        p(Kind::Down, 1, 300., 9010.);
        p(Kind::Down, 2, 400., 9020.);
        p(Kind::Move, 2, 400. + moved, 9030.);
        p(Kind::Up, 2, 400. + moved, 9040.);
        p(Kind::Up, 1, 300., 9050.);
        assert_eq!(hud.awake(), awake);
    }
}

/// The picture may stand still while a finger goes down. What counts is how
/// long it was there, not when the next frame came.
#[test]
fn a_tap_on_the_emergency_brake_stays_a_tap_when_the_picture_stood_still() {
    let (j, t, scene) = example();
    let run = |down: f64, up: f64, between: Option<f64>| {
        let mut hud = TouchHud::new(Screen::new(393., 852., 3., [59., 0., 34., 0.]), 0.);
        hud.update(&j, &t, &scene, 1000.);
        let spot = hud.spots().iter().find(|s| s.part == Part::Handle(Press::Emergency)).unwrap().area;
        let (x, y) = (spot.x + spot.w / 2., spot.y + spot.h / 2.);
        hud.pointer(&Pointer { kind: Kind::Down, id: 1, x, y, time: down }, &t);
        if let Some(now) = between {
            hud.update(&j, &t, &scene, now);
        }
        hud.pointer(&Pointer { kind: Kind::Up, id: 1, x, y, time: up }, &t);
        hud.commands.retain(|c| *c != Command::Release);
        std::mem::take(&mut hud.commands)
    };
    // The frame of 1500 ms sees the finger of 1450 ms.
    assert_eq!(run(1450., 1520., Some(1500.)), [Command::EmergencyHint]);
    assert_eq!(run(1050., 1120., None), [Command::EmergencyHint]);
    // Really held, and let go before a frame came.
    assert_eq!(run(1050., 1450., None), [Command::Notch(EMERGENCY)]);
    assert_eq!(run(1050., 1450., Some(1400.)), [Command::Notch(EMERGENCY)]);
}

/// Everything within reach of a thumb, on every device and in every state.
#[test]
fn buttons_are_large_and_the_lever_stays_free() {
    let (j, mut t, mut scene) = example();
    t.phase = Phase::Closed;
    t.ato_available = true;
    let branches = vec!["구로 분기 · 신창행".to_string(), "구로 분기 · 서동탄행".to_string()];
    for (w, h, insets) in [
        (320., 568., [0.; 4]),
        (568., 320., [0.; 4]),
        (375., 667., [20., 0., 0., 0.]),
        (393., 852., [59., 0., 34., 0.]),
        (852., 393., [0., 59., 21., 59.]),
        (667., 375., [0.; 4]),
        (932., 430., [0., 59., 21., 59.]),
        (744., 1133., [24., 0., 20., 0.]),
        (1366., 1024., [24., 0., 20., 0.]),
        // Small windows of the Mac.
        (640., 480., [0.; 4]),
        (899., 700., [0.; 4]),
        (1280., 540., [0.; 4]),
    ] {
        let fits = [0.8, 1., 1.4, 1.5, 2.2].into_iter().flat_map(|size| [0., 1.].map(|place| Fit { size, place, pull_power: size == 1.4 }));
        for fit in fits {
        for (lefty, view) in [false, true].into_iter().flat_map(|l| [View::Cab, View::Drone, View::Free, View::Glide].map(|v| (l, v))) {
            (scene.lefty, scene.view) = (lefty, view);
            for sheet in [None, Some(Sheet::Views), Some(Sheet::Cab), Some(Sheet::Menu)] {
                // As on a phone, with a button for the way of the screen.
                (scene.turns, scene.fullscreen) = (true, false);
                let mut hud = TouchHud::new(Screen { lever: fit, ..Screen::new(w, h, 2., insets) }, 0.);
                hud.pose.sheet = sheet;
                scene.branches = if sheet.is_none() { branches.clone() } else { vec![] };
                hud.update(&j, &t, &scene, 0.);
                for a in hud.spots().iter().filter(|s| matches!(s.part, Part::Branch(_))) {
                    for b in hud.spots().iter().filter(|s| s.part != Part::Panel && s.part != a.part) {
                        // Their margins may touch.
                        let (p, q) = (a.area.grow(0., -4.), b.area);
                        let clear = p.right() <= q.x || p.x >= q.right() || p.bottom() <= q.y || p.y >= q.bottom();
                        assert!(clear, "{w}x{h} {view:?} 왼손 {lefty} {fit:?}: 분기 {p:?}와 {:?} {q:?}", b.part);
                    }
                }
                let mut numbers: Vec<_> = hud.spots().iter().filter(|s| s.part != Part::Panel).map(super::Spot::number).collect();
                numbers.sort_unstable();
                assert!(numbers.windows(2).all(|n| n[0] != n[1]), "{w}x{h} {sheet:?}: 같은 번호");
                let lever = hud.spots().iter().find(|s| s.part == Part::Lever).unwrap().area;
                assert!(lever.x >= 0. && lever.right() <= w && lever.y >= 0. && lever.bottom() <= h, "{w}x{h} {fit:?}: {lever:?}");
                // Words as well, if they are not its own.
                if sheet.is_none() {
                    for (words, a) in hud.texts() {
                        assert!(!a.meets(lever.grow(-1., -1.)), "레버와 겹침: {w}x{h} {view:?} {fit:?} 왼손 {lefty} {words} {a:?} {lever:?}");
                    }
                }
                for s in hud.spots().iter().filter(|s| s.part != Part::Lever && !matches!(s.part, Part::Handle(_))) {
                    let a = s.area;
                    let name = format!("{w}x{h} {view:?} {sheet:?} {fit:?} 왼손 {lefty} {:?} {a:?}", s.part);
                    let clear = a.right() <= lever.x || a.x >= lever.right() || a.bottom() <= lever.y || a.y >= lever.bottom();
                    assert!(clear, "레버와 겹침: {name}");
                    assert!(a.x >= 0. && a.right() <= w && a.y >= 0. && a.bottom() <= h, "화면 밖: {name}");
                    // Scrolling reveals the rest of a button that is cut.
                    if hud.frame.overflow == 0. && s.enabled {
                        // The narrowest phone has five tiles in a row.
                        assert!(a.w >= if w < 350. { 40. } else { 44. } && a.h >= 44., "작음: {name}");
                    }
                }
            }
        }
        }
    }
}

/// The readings for developers keep clear of the frame counter and of all
/// that is drawn or pressed.
#[test]
fn the_debug_readings_have_their_own_place() {
    let (j, mut t, mut scene) = example();
    t.phase = Phase::Closed;
    t.ato_available = true;
    let readings = [
        "프레임 95% 16.9 · 99% 21.4 · 최대 104 ms",
        "20 ms 넘음 12/600 · GPU 95% 14.2 · CPU 99% 11.8 ms",
        "화질 자동 3/6+CPU · 1320×2868",
        "발열 매우 높음 · 메모리 1480 MB (남음 1900 MB)",
        "앱 1.0 (45)",
        "수도권 전철 1호선 · 신창행 · 동대문역사문화공원 → 신길온천",
        "위치 123456 m · 시속 110.0 km",
    ];
    let plates = |hud: &TouchHud| -> Vec<(usize, Area)> {
        let fill = |(i, d): (usize, &Draw)| match d {
            Draw::Fill(a, _, c) if *c == rgba(0x08111cb8) => Some((i, *a)),
            _ => None,
        };
        hud.frame.draws.iter().enumerate().filter_map(fill).collect()
    };
    let mut wrong = Vec::new();
    for (w, h, insets) in [
        (320., 568., [0.; 4]),
        (568., 320., [0.; 4]),
        (375., 667., [20., 0., 0., 0.]),
        (393., 852., [59., 0., 34., 0.]),
        (852., 393., [0., 59., 21., 59.]),
        (667., 375., [0.; 4]),
        (440., 956., [62., 0., 34., 0.]),
        (956., 440., [0., 62., 21., 62.]),
        (744., 1133., [24., 0., 20., 0.]),
        (1366., 1024., [24., 0., 20., 0.]),
    ] {
        for (lefty, view) in [false, true].into_iter().flat_map(|l| [View::Cab, View::Passenger, View::Drone, View::Free, View::Glide].map(|v| (l, v))) {
            (scene.lefty, scene.view) = (lefty, view);
            for (branches, now) in [(0, 0.), (0, 9000.), (2, 0.), (2, 9000.)] {
                scene.fps = Some("60 FPS".into());
                scene.branches = ["구로 분기 · 신창행", "구로 분기 · 서동탄행"][..branches].iter().map(ToString::to_string).collect();
                let mut hud = TouchHud::new(Screen::new(w, h, 2., insets), 0.);
                scene.debug = vec![];
                hud.update(&j, &t, &scene, now);
                assert!(plates(&hud).is_empty());
                let (plain, spots) = (hud.frame.draws.len(), hud.spots().len());
                scene.debug = readings.map(Into::into).to_vec();
                hud.update(&j, &t, &scene, now);
                let name = format!("{w}x{h} {view:?} 왼손 {lefty} 분기 {branches} {now}");
                let narrow = w == 320.;
                let &[(at, plate)] = &plates(&hud)[..] else {
                    if branches == 0 && !narrow || w.min(h) > 375. {
                        wrong.push(format!("{name}: 판이 없다"));
                    }
                    continue;
                };
                assert_eq!((at, hud.spots().len()), (plain, spots), "{name}: 다른 것은 그대로");
                assert!(plate.x >= insets[3] && plate.right() <= w - insets[1] && plate.bottom() <= h - insets[2], "{name}: 화면 밖 {plate:?}");
                let mut said = String::new();
                for d in &hud.frame.draws[at + 1..] {
                    let (Some(line), Draw::Text { label, .. }) = (d.line(), d) else { panic!("{name}: 글자뿐이다") };
                    assert!(line.x >= plate.x && line.right() <= plate.right() + 0.01 && line.y >= plate.y && line.bottom() <= plate.bottom(), "{name}: 판 밖 {}", label.text);
                    said += &label.text;
                }
                // Only small phones lose some, below two branches or beside
                // the lever.
                let bare = |s: &str| s.replace(' ', "");
                let shown = readings.iter().filter(|r| bare(&said).contains(&bare(r))).count();
                if shown < readings.len() && (branches == 0 && !narrow || w.min(h) > 375.) {
                    wrong.push(format!("{name}: {shown}줄만 보인다"));
                }
                for line in hud.frame.draws[..at].iter().filter_map(Draw::line).filter(|l| l.meets(plate)) {
                    wrong.push(format!("{name}: {plate:?} 글자 {line:?}"));
                }
                for s in hud.spots().iter().filter(|s| s.area.meets(plate)) {
                    wrong.push(format!("{name}: {plate:?} {:?} {:?}", s.part, s.area));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} 곳\n{}", wrong.len(), wrong.join("\n"));
    // Also without the instruments and in an accident, not over a sheet.
    let mut hud = TouchHud::new(Screen::new(393., 852., 3., [59., 0., 34., 0.]), 0.);
    hud.pose.sheet = Some(Sheet::Menu);
    hud.update(&j, &t, &scene, 0.);
    let sheet = hud.spots().iter().find(|s| s.part == Part::Panel).unwrap().area;
    assert!(plates(&hud).iter().all(|p| !p.1.meets(sheet)));
    hud.pose.sheet = None;
    scene.hidden = true;
    hud.update(&j, &t, &scene, 0.);
    assert_eq!(plates(&hud).len(), 1);
    assert!(hud.spots().iter().all(|s| !s.area.meets(plates(&hud)[0].1)));
    scene.hidden = false;
    t.phase = Phase::Derailed;
    hud.update(&j, &t, &scene, 0.);
    assert_eq!(plates(&hud).len(), 1);
}

#[test]
fn a_tall_sheet_scrolls_under_the_finger() {
    let (j, t, scene) = example();
    let mut hud = TouchHud::new(Screen::new(320., 440., 2., [0.; 4]), 0.);
    hud.pose.sheet = Some(Sheet::Cab);
    hud.update(&j, &t, &scene, 0.);
    assert!(hud.frame.overflow > 0.);
    let (x, y) = at(&hud, Part::SwapMode);
    let p = |kind, y, time| Pointer { kind, id: 1, x, y, time };
    hud.pointer(&p(Kind::Down, y, 1.), &t);
    hud.pointer(&p(Kind::Move, y - 20., 2.), &t);
    hud.pointer(&p(Kind::Up, y - 20., 3.), &t);
    // Ten points tell it from a tap.
    assert_eq!((hud.pose.scroll, hud.commands.len()), (10., 0));
    // Beyond its end it follows less, and comes back.
    hud.pointer(&p(Kind::Down, y, 1000.), &t);
    for i in 1..=10 {
        hud.pointer(&p(Kind::Move, y + 10. * i as f32, 1000. + 16. * f64::from(i)), &t);
    }
    assert!((-50. ..-20.).contains(&hud.pose.scroll), "{}", hud.pose.scroll);
    hud.pointer(&p(Kind::Up, y + 100., 1500.), &t);
    for i in 0..120 {
        hud.update(&j, &t, &scene, 1500. + 16. * f64::from(i));
    }
    assert!(hud.pose.scroll == 0. && hud.pan.is_none() && hud.commands.is_empty());
}

#[test]
fn only_the_changed_part_is_painted() {
    let (j, mut t, scene) = example();
    let mut hud = TouchHud::new(Screen::new(393., 852., 2., [59., 0., 34., 0.]), 0.);
    let mut s = Surface::new(786, 1704);
    hud.update(&j, &t, &scene, 0.);
    assert_eq!(hud.paint(&mut s), [[0, 0, 786, 1704]]);
    assert!(hud.paint(&mut s).is_empty());
    t.speed = 12.;
    hud.update(&j, &t, &scene, 10.);
    let parts = hud.paint(&mut s);
    assert!(parts.iter().all(|p| p[1] > 1200 && p[2] < 400), "{parts:?}");
    // The same picture as one painted at once.
    let mut whole = Surface::new(786, 1704);
    hud.painter.reset();
    hud.paint(&mut whole);
    let far = s.pixels().iter().zip(whole.pixels()).filter(|(a, b)| a.abs_diff(**b) > 2).count();
    assert_eq!(far, 0);
    assert!(visible_share(&whole) > 0.9);
}

/// Milliseconds this thread has computed, whatever else the machine does.
fn spent() -> f64 {
    unsafe extern "C" {
        fn clock_gettime_nsec_np(clock: i32) -> u64;
    }
    const CLOCK_THREAD_CPUTIME_ID: i32 = 16;
    unsafe { clock_gettime_nsec_np(CLOCK_THREAD_CPUTIME_ID) as f64 / 1e6 }
}
/// Cost of one frame, for the figures in the documentation.
#[test]
#[ignore = "시간 측정"]
fn frame_cost() {
    let (j, mut t, scene) = example();
    t.phase = Phase::Driving;
    t.position -= 400.;
    t.speed = 15.;
    let mut hud = TouchHud::new(Screen::new(393., 852., 3., [59., 0., 34., 0.]), -1e6);
    let mut s = Surface::new(1179, 2556);
    let (mut plan, mut paint) = (Vec::new(), Vec::new());
    for i in 0..300 {
        t.position += 0.25;
        t.elapsed += 1. / 60.;
        t.speed += 0.01;
        let start = spent();
        hud.update(&j, &t, &scene, f64::from(i) * 16.7);
        plan.push(spent() - start);
        let start = spent();
        hud.paint(&mut s);
        paint.push(spent() - start);
    }
    let first = paint[0];
    for list in [&mut plan, &mut paint] {
        list.sort_by(f64::total_cmp);
    }
    println!("배치 중앙값 {:.3} ms, 그리기 중앙값 {:.3} ms, 95% {:.3} ms, 처음 {first:.2} ms (CPU)", plan[150], paint[150], paint[285]);
}

/// Like the web the buttons take 0.16 s for the colours of a new state.
#[test]
fn buttons_change_their_state_softly() {
    let (journey, mut trip, scene) = example();
    (trip.phase, trip.speed, trip.reverser) = (Phase::Closed, 0., 0);
    let mut hud = TouchHud::new(Screen::new(393., 852., 2., [59., 0., 34., 0.]), 0.);
    let back = |hud: &TouchHud, way| {
        let (x, y) = at(hud, Part::Reverser(way));
        let inside = |a: &Area| a.contains(x, y) && a.w < 100.;
        hud.frame.draws.iter().rev().find_map(|d| match d {
            Draw::Fill(a, _, c) if inside(a) => Some(*c),
            _ => None,
        })
    };
    hud.update(&journey, &trip, &scene, 0.);
    let (on, off) = (back(&hud, 0), back(&hud, -1));
    assert_ne!(on, off);
    trip.reverser = -1;
    hud.update(&journey, &trip, &scene, 16.);
    assert_eq!(back(&hud, -1), off);
    hud.update(&journey, &trip, &scene, 96.);
    let half = back(&hud, -1);
    assert!(half != off && half != on, "{half:?}");
    for now in [176., 256.] {
        hud.update(&journey, &trip, &scene, now);
    }
    assert_eq!((back(&hud, -1), back(&hud, 0)), (on, off));
}

/// With a sheet open a part may be on the screen twice. The sign and the bar
/// of the line keep their colour in every frame, and all others are those of
/// a still picture once the button of the sheet has changed its own.
#[test]
fn colours_settle_with_every_sheet() {
    let (journey, trip, scene) = example();
    let colours = |hud: &TouchHud| -> Vec<(Area, crate::canvas::color::Color)> {
        let fills = hud.frame.draws.iter().filter_map(|d| match d {
            Draw::Fill(a, _, c) | Draw::Ring(a, _, _, c) => Some((*a, *c)),
            Draw::Icon { area, color, .. } => Some((*area, *color)),
            Draw::Text { label, x, y, color, .. } => Some((Area::new(*x, *y, label.width, label.height), *color)),
            _ => None,
        });
        fills.collect()
    };
    let line = |hud: &TouchHud| {
        let all = hud.spots().iter().find(|s| s.part == Part::Stops).unwrap().area;
        let mut list = colours(hud);
        list.retain(|(a, _)| all.contains(a.x + a.w / 2., a.y + a.h / 2.));
        list
    };
    for (wide, high, insets) in [(402., 874., [62., 0., 34., 0.]), (874., 402., [0., 62., 21., 62.]), (1180., 820., [24., 0., 20., 0.])] {
        for sheet in [Sheet::Menu, Sheet::Views, Sheet::Cab] {
            let screen = Screen::new(wide, high, 3., insets);
            let (mut moving, mut still) = (TouchHud::new(screen, 0.), TouchHud::new(screen, 0.));
            still.still = true;
            for hud in [&mut moving, &mut still] {
                hud.update(&journey, &trip, &scene, 0.);
            }
            assert_eq!(colours(&moving), colours(&still));
            for step in 1..40 {
                let now = f64::from(step) * 16.;
                for hud in [&mut moving, &mut still] {
                    if step == 2 {
                        hud.open(Some(sheet), now, super::SHEET_IDLE);
                    }
                    hud.update(&journey, &trip, &scene, now);
                }
                assert!(line(&still).len() > 4);
                assert_eq!(line(&moving), line(&still), "{wide} {sheet:?} {step}");
                // 0.16 s after the sheet has opened.
                if !(2..14).contains(&step) {
                    assert_eq!(colours(&moving), colours(&still), "{wide} {sheet:?} {step}");
                }
            }
            let stops = moving.spots().iter().filter(|s| s.part == Part::Stops).count();
            assert!(sheet != Sheet::Menu || stops == 2, "{stops}");
        }
    }
}

/// The readings fold up and come back at once, in their own colours.
#[test]
fn the_next_stop_folds_without_changing_colours() {
    let (journey, trip, scene) = example();
    for (wide, high, insets) in [(402., 874., [62., 0., 34., 0.]), (874., 402., [0., 62., 21., 62.])] {
        let screen = Screen::new(wide, high, 3., insets);
        let (mut moving, mut still) = (TouchHud::new(screen, 0.), TouchHud::new(screen, 0.));
        still.still = true;
        let mut sizes = std::collections::HashSet::new();
        for step in 0..90 {
            let now = f64::from(step) * 16.;
            for hud in [&mut moving, &mut still] {
                // By hand, for a timer does it after some seconds.
                hud.pose.awake = !(20..50).contains(&step);
                hud.update(&journey, &trip, &scene, now);
            }
            let top = |hud: &TouchHud| -> Vec<String> {
                let all = hud.spots().iter().find(|s| s.part == Part::Stops).unwrap().area;
                let inside = |d: &&Draw| matches!(d, Draw::Fill(a, ..) if all.contains(a.x + a.w / 2., a.y + a.h / 2.)) || matches!(d, Draw::Text { x, y, .. } if all.contains(*x + 1., *y - 2.));
                hud.frame.draws.iter().filter(inside).map(|d| format!("{d:?}")).collect()
            };
            sizes.insert(top(&still).len());
            assert!(top(&moving) == top(&still), "{wide} {step}");
        }
        assert!(sizes.len() > 1, "nothing was folded");
    }
}

/// What the signals, the wheels and the control room ask for.
#[test]
fn the_signals_and_the_wheels_are_told_in_words() {
    use super::{orders::{self, Ask}, trip::{Mode, Radio, Signal}};
    let (j, mut t, scene) = example();
    (t.mode, t.phase, t.notch, t.speed, t.reverser) = (Mode::Drive, Phase::Driving, 2, 15., 1);
    (t.terminal, t.changeover, t.line_speed, t.buzzer, t.derail_risk) = (None, None, 80., 0., 0.);
    let plain = reading::read(&j, &t, &scene);
    assert!(!plain.notable && !plain.slip && plain.ask.is_none());
    let free = Signal { limit: None, alarm: false, braking: false, emergency: false, special: false, lamps: false, ahead: None };
    let mut with = |s: Option<Signal>, slipping, speed| {
        (t.signal, t.slipping, t.speed) = (s, slipping, speed);
        reading::read(&j, &t, &scene)
    };
    // A free way changes nothing.
    assert_eq!(with(Some(free), [0.; 2], 15.), plain);
    let r = with(Some(Signal { limit: Some(45.8), ahead: Some(347.), ..free }), [0.; 2], 10.);
    assert_eq!((&*r.limit, &*r.state, r.alarm, r.notable), ("45", "차내 신호 45 km/h · 앞차 350 m", false, true));
    let r = with(Some(Signal { limit: Some(45.), alarm: true, ..free }), [0.; 2], 15.);
    assert_eq!((&*r.state, &*r.hint, r.ask, r.alarm && r.overspeed), ("신호 경보", "제동하세요 · 신호 허용 45 km/h", Some(Ask::Brake), true));
    let hold = Signal { limit: Some(0.), braking: true, emergency: true, ..free };
    let r = with(Some(hold), [0.; 2], 15.);
    assert_eq!((&*r.hint, r.ask, r.alarm), ("정차 후 비상 위치로 해제", Some(Ask::Heed), true));
    let r = with(Some(hold), [0.; 2], 0.);
    assert_eq!((r.ask, r.alarm, r.overspeed), (Some(Ask::Confirm), true, false));
    let r = with(Some(Signal { limit: Some(0.), special: true, ..free }), [0.; 2], 3.);
    assert_eq!((&*r.limit, &*r.state), ("15", "특수 운전 15 km/h"));
    let r = with(None, [0.4, 0.], 5.);
    assert_eq!((&*r.state, r.slip, r.alarm), ("공전", true, false));
    let r = with(None, [0.1, 0.4], 5.);
    assert_eq!((&*r.state, r.hint.contains("늦추세요")), ("활주", false));

    // The words go when they were read, unless an answer is due.
    let said = |since, open| Some(Radio { text: "여기는 관제, 통화 시험입니다.".into(), driver: false, since, open, count: 1, score: None });
    t.radio = said(2., false);
    assert!(orders::call(&t, 1).is_some_and(|c| c.who == "관제" && !c.open));
    t.radio = said(20., false);
    assert!(orders::call(&t, 1).is_none() && orders::call(&t, 10).is_some());
    t.radio = said(20., true);
    assert!(orders::call(&t, 1).is_some_and(|c| c.open));
    t.mode = Mode::Ride;
    assert!(orders::call(&t, 1).is_some_and(|c| !c.open), "승객 모드에서는 기관사가 답한다");
}

/// The button to answer is there on every screen, clear of the others and of
/// the lever.
#[test]
fn an_order_can_be_answered_by_the_thumb() {
    use super::trip::{Mode, Radio};
    let (j, mut t, mut scene) = example();
    (t.mode, t.phase, t.ato_available) = (Mode::Drive, Phase::Closed, true);
    t.radio = Some(Radio { text: "앞차가 늦습니다.".into(), driver: false, since: 1., open: true, count: 1, score: None });
    for (w, h) in [(320., 568.), (568., 320.), (393., 852.), (852., 393.), (744., 1133.), (1366., 1024.)] {
        for (lefty, view) in [false, true].into_iter().flat_map(|l| [View::Cab, View::Drone, View::Free].map(|v| (l, v))) {
            (scene.lefty, scene.view) = (lefty, view);
            let mut hud = TouchHud::new(Screen::new(w, h, 2., [0.; 4]), 0.);
            hud.update(&j, &t, &scene, 0.);
            let own = hud.spots().iter().find(|s| s.part == Part::Answer).expect("복창 단추").area;
            assert!(own.w >= 44. && own.h >= 44. && own.x >= 0. && own.right() <= w && own.bottom() <= h, "{w}x{h} {own:?}");
            for s in hud.spots().iter().filter(|s| !matches!(s.part, Part::Answer | Part::Panel)) {
                assert!(!s.area.grow(-0.1, -0.1).meets(own), "{w}x{h} {view:?} 왼손 {lefty}: {own:?} {:?} {:?}", s.part, s.area);
            }
        }
    }
    t.mode = Mode::Ride;
    let mut hud = TouchHud::new(Screen::new(393., 852., 2., [0.; 4]), 0.);
    hud.update(&j, &t, &scene, 0.);
    assert!(hud.spots().iter().all(|s| s.part != Part::Answer));
}

/// The times stay inside the screen and clear of everything else, and say
/// what matters at the time.
#[test]
fn the_timetable_is_written_below_the_next_stop() {
    use super::{reading::Punctual, trip::Timing};
    let (j, mut t, mut scene) = example();
    scene.times = true;
    (t.phase, t.speed) = (Phase::Driving, 20.);
    let next = j.stations[t.target].name.clone();
    let stop = Timing { station: next.clone(), stops: true, arrive: Some(43400.), dwell: Some(30.), close: Some(43425.), depart: Some(43430.), late: Some(72.), estimated: false };
    let words = |t: &Trip| super::reading::read(&j, t, &scene).times.unwrap();
    t.timing = Some(stop.clone());
    let w = words(&t);
    assert_eq!(w.first, [("도착", "12:03:20".to_string())]);
    assert_eq!(w.second, [("정차", "30초".to_string()), ("문 닫기", "12:03:45".to_string()), ("출발", "12:03:50".to_string())]);
    assert_eq!(w.late, Some(("1분 12초 늦음".to_string(), Punctual::Late)));
    t.timing = Some(Timing { station: "가온".to_string(), stops: false, late: Some(-8.), estimated: true, ..stop.clone() });
    let w = words(&t);
    assert_eq!(w.first, [("", "추정".to_string()), ("통과", "가온".to_string()), ("", "12:03:20".to_string())]);
    assert_eq!((w.second.len(), w.late), (0, Some(("8초 빠름".to_string(), Punctual::Early))));
    scene.times = false;
    assert!(super::reading::read(&j, &t, &scene).times.is_none());
    scene.times = true;
    for timing in [t.timing.clone().unwrap(), stop.clone(), Timing { station: "디지털미디어시티".to_string(), late: Some(0.3), ..stop }] {
        t.timing = Some(timing);
        for (w, h) in [(320., 568.), (393., 852.), (667., 375.), (852., 393.), (820., 1180.)] {
            for (lefty, fps) in [(false, false), (true, true)] {
                (scene.lefty, scene.fps) = (lefty, fps.then(|| "60 FPS".to_string()));
                let mut areas = |times| -> Vec<Area> {
                    scene.times = times;
                    let mut hud = TouchHud::new(Screen::new(w, h, 2., [0.; 4]), 0.);
                    hud.update(&j, &t, &scene, 0.);
                    hud.frame.draws.iter().filter_map(|d| d.line()).collect()
                };
                let (others, all) = (areas(false), areas(true));
                let name = format!("{w}x{h} {lefty}");
                assert!(all.len() > others.len() + 2, "{name}");
                for (i, a) in all.iter().enumerate().filter(|(_, a)| !others.contains(a)) {
                    assert!(a.x >= 0. && a.x + a.w <= w && a.y + a.h <= h, "{name}: {a:?}");
                    for b in all.iter().enumerate().filter(|b| b.0 != i).map(|b| b.1) {
                        let apart = a.x + a.w <= b.x + 0.5 || b.x + b.w <= a.x + 0.5 || a.y + a.h <= b.y + 3. || b.y + b.h <= a.y + 3.;
                        assert!(apart, "{name}: {a:?} {b:?}");
                    }
                }
            }
        }
    }
}

/// A passenger reads all times in one column at the edge, above the buttons
/// to walk and to fly.
#[test]
fn the_times_stay_together_above_the_pad() {
    use super::trip::{Mode, Timing};
    let (j, mut t, mut scene) = example();
    scene.times = true;
    (t.mode, t.phase, t.speed) = (Mode::Ride, Phase::Open, 0.);
    let station = j.stations[t.target].name.clone();
    t.timing = Some(Timing { station, stops: true, arrive: Some(43400.), dwell: Some(30.), close: Some(43425.), depart: Some(43430.), late: Some(72.), estimated: true });
    let mut wrong = Vec::new();
    for (w, h, insets) in [(320., 568., [20., 0., 0., 0.]), (568., 320., [0.; 4]), (667., 375., [0.; 4]), (393., 852., [59., 0., 34., 0.]), (852., 393., [0., 59., 21., 59.]), (744., 1133., [24., 0., 20., 0.])] {
        for view in [View::Passenger, View::Window, View::Drone, View::Free, View::Glide] {
            for (lefty, awake, size) in [false, true].into_iter().flat_map(|l| [false, true].into_iter().flat_map(move |a| [1., 2.].map(|s| (l, a, s)))) {
                (scene.lefty, scene.view) = (lefty, view);
                let mut hud = TouchHud::new(Screen { pad: size, ..Screen::new(w, h, 2., insets) }, 0.);
                hud.update(&j, &t, &scene, if awake { 0. } else { 9000. });
                let name = format!("{w}x{h} {view:?} 왼손 {lefty} {awake} {size}");
                let texts = hud.texts();
                let leave = texts.iter().find(|(words, _)| words.contains("출발")).unwrap_or_else(|| panic!("{name}: 출발 없음")).1;
                let first = leave.x;
                let title = texts.iter().map(|(_, b)| b).filter(|b| b.y < leave.y).map(|b| b.x).fold(f32::MAX, f32::min);
                if !lefty && (first - title).abs() > 4. {
                    wrong.push(format!("{name}: 줄이 {title}가 아니라 {first}에서 시작"));
                }
                for (words, b) in &texts {
                    for a in hud.spots().iter().filter(|s| matches!(s.part, Part::Fly(_) | Part::ResetCamera) && b.grow(-1., -1.).meets(s.area)) {
                        wrong.push(format!("{name}: {:?}와 글 {words}", a.part));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} 곳\n{}", wrong.len(), wrong.join("\n"));
}

/// The radio opens a small list beside its button, whose choices are sent and
/// close it.
#[test]
fn the_control_room_is_asked_from_a_small_list() {
    use super::trip::{Mode, Talk, Topic};
    let (j, mut t, mut scene) = example();
    t.mode = Mode::Drive;
    let mut hud = TouchHud::new(Screen::new(393., 852., 2., [0.; 4]), 0.);
    hud.update(&j, &t, &scene, 0.);
    assert!(!hud.spots().iter().any(|s| s.part == Part::Toggle(Sheet::Radio)));
    let ask = ["앞 열차 위치", "신호 정지 까닭", "대피 여부", "제한속도 까닭", "다음 역 선로", "통과 승인 요청"];
    let tell = ["정위치 벗어남", "출입문 고장", "승객 구호", "선로 이상"];
    let topic = |(i, l): (usize, &&str)| Topic { id: i as u8, label: l.to_string(), report: i >= 6 };
    let topics = ask.iter().chain(&tell).enumerate().map(topic).collect();
    t.talk = Some(Talk { busy: false, topics });
    for (w, h) in [(320., 568.), (393., 852.), (568., 320.), (667., 375.), (852., 393.), (820., 1180.)] {
        for lefty in [false, true] {
            scene.lefty = lefty;
            let name = format!("{w}x{h} {lefty}");
            let mut hud = TouchHud::new(Screen::new(w, h, 2., [0.; 4]), 0.);
            hud.update(&j, &t, &scene, 0.);
            hud.tap(Part::Toggle(Sheet::Radio), 10.);
            hud.update(&j, &t, &scene, 20.);
            let find = |hud: &TouchHud, part| hud.spots().iter().find(|s| s.part == part).cloned();
            let button = find(&hud, Part::Toggle(Sheet::Radio)).unwrap().area;
            let sheet = hud.spots().iter().find(|s| s.part == Part::Panel).unwrap().area;
            assert!(!sheet.meets(button), "{name}: {sheet:?} {button:?}");
            println!("{name}: 화면의 {:.0}%", sheet.w * sheet.h / w / h * 100.);
            for i in 0..6 {
                let a = find(&hud, Part::Topic(i)).unwrap().area;
                assert!(a.h >= 40. && a.w >= 80. && a.x >= sheet.x && a.x + a.w <= sheet.x + sheet.w && a.y >= sheet.y && a.y + a.h <= sheet.y + sheet.h, "{name}: {a:?} {sheet:?}");
            }
            for l in hud.frame.draws.iter().filter_map(|d| d.line()).filter(|l| sheet.contains(l.x + l.w / 2., l.y + l.h / 2.)) {
                assert!(l.x >= sheet.x && l.x + l.w <= sheet.x + sheet.w, "{name}: {l:?}");
            }
            assert!(find(&hud, Part::Topic(6)).is_none());
            hud.tap(Part::TopicPage, 30.);
            hud.update(&j, &t, &scene, 40.);
            assert!(find(&hud, Part::Topic(6)).is_some() && find(&hud, Part::Topic(0)).is_none());
            hud.commands.clear();
            hud.tap(Part::Topic(7), 50.);
            assert_eq!((hud.commands.as_slice(), hud.sheet()), (&[Command::Tap(Part::Topic(7))][..], None));
        }
    }
    t.talk.as_mut().unwrap().busy = true;
    let mut hud = TouchHud::new(Screen::new(393., 852., 2., [0.; 4]), 0.);
    hud.tap(Part::Toggle(Sheet::Radio), 10.);
    hud.update(&j, &t, &scene, 20.);
    assert!(hud.spots().iter().filter(|s| matches!(s.part, Part::Topic(_))).all(|s| !s.enabled));
    t.talk = None;
    hud.update(&j, &t, &scene, 30.);
    assert_eq!(hud.sheet(), None);
}

/// The button to run stays lit until it is pressed again or nobody walks any
/// more. Forward twice does the same.
#[test]
fn a_person_runs_with_the_button_or_with_forward_twice() {
    let (j, t, mut scene) = example();
    let run = |hud: &TouchHud| hud.spots().iter().find(|s| s.part == Part::Fly(Fly::Run)).and_then(|s| s.on);
    for (w, h, view) in [(393., 852., View::Free), (393., 852., View::Glide), (568., 320., View::Free), (852., 393., View::Glide)] {
        scene.view = view;
        let mut hud = TouchHud::new(Screen::new(w, h, 2., [0.; 4]), 0.);
        hud.update(&j, &t, &scene, 0.);
        let mut now = 0.;
        let mut press = |hud: &mut TouchHud, id: u64, m: Fly, kind: Kind, after: f64| {
            now += after;
            let (x, y) = at(hud, Part::Fly(m));
            assert!(hud.pointer(&Pointer { kind, id, x, y, time: now }, &t));
            hud.update(&j, &t, &scene, now);
            std::mem::take(&mut hud.commands)
        };
        assert_eq!(run(&hud), Some(false));
        assert_eq!(press(&mut hud, 1, Fly::Run, Kind::Down, 500.), [Command::Fly(Fly::Run, true)]);
        assert!(press(&mut hud, 1, Fly::Run, Kind::Up, 50.).is_empty());
        assert_eq!(press(&mut hud, 1, Fly::Forward, Kind::Down, 500.), [Command::Fly(Fly::Forward, true)]);
        assert_eq!(run(&hud), Some(true));
        // Another finger beside it does not end the walk.
        press(&mut hud, 2, Fly::Left, Kind::Down, 50.);
        assert_eq!(press(&mut hud, 2, Fly::Left, Kind::Up, 50.), [Command::Fly(Fly::Left, false)]);
        assert_eq!(press(&mut hud, 1, Fly::Forward, Kind::Up, 900.), [Command::Fly(Fly::Forward, false), Command::Fly(Fly::Run, false)]);
        assert_eq!(run(&hud), Some(false));
        // On and off again by the button.
        press(&mut hud, 1, Fly::Run, Kind::Down, 500.);
        press(&mut hud, 1, Fly::Run, Kind::Up, 50.);
        assert_eq!(press(&mut hud, 1, Fly::Run, Kind::Down, 500.), [Command::Fly(Fly::Run, false)]);
        press(&mut hud, 1, Fly::Run, Kind::Up, 50.);
        // Twice, but slowly, and then quickly.
        for (pause, runs) in [(400., false), (200., true)] {
            press(&mut hud, 1, Fly::Forward, Kind::Down, 900.);
            press(&mut hud, 1, Fly::Forward, Kind::Up, 60.);
            press(&mut hud, 1, Fly::Forward, Kind::Down, pause - 60.);
            assert_eq!(run(&hud), Some(runs), "{view:?} {pause}");
            press(&mut hud, 1, Fly::Forward, Kind::Up, 60.);
        }
        // A menu forgets it.
        press(&mut hud, 1, Fly::Run, Kind::Down, 900.);
        hud.halt();
        assert_eq!(hud.commands, [Command::Fly(Fly::Run, false)]);
    }
    // Inside the train and with the drone nobody runs.
    for view in [View::Passenger, View::Drone] {
        scene.view = view;
        let mut hud = TouchHud::new(Screen::new(393., 852., 2., [0.; 4]), 0.);
        hud.update(&j, &t, &scene, 0.);
        assert_eq!(run(&hud), None);
    }
}

/// The buttons to walk grow with the setting as far as nothing else is in
/// their way.
#[test]
fn the_buttons_to_walk_grow_into_free_room() {
    let (j, mut t, mut scene) = example();
    t.phase = Phase::Driving;
    let mut wrong = Vec::new();
    for (w, h, insets) in [
        (320., 568., [20., 0., 0., 0.]),
        (568., 320., [0.; 4]),
        (375., 667., [20., 0., 0., 0.]),
        (393., 852., [59., 0., 34., 0.]),
        (852., 393., [0., 59., 21., 59.]),
        (932., 430., [0., 59., 21., 59.]),
        (744., 1133., [24., 0., 20., 0.]),
        (1366., 1024., [24., 0., 20., 0.]),
    ] {
        for (lefty, branches) in [(false, 0), (true, 0), (false, 2)] {
            for (view, awake) in [View::Passenger, View::Drone, View::Free, View::Glide].into_iter().flat_map(|v| [(v, false), (v, true)]) {
                (scene.lefty, scene.view) = (lefty, view);
                scene.branches = ["구로 분기 · 신창행", "구로 분기 · 서동탄행"][..branches].iter().map(ToString::to_string).collect();
                let mut last = 0.;
                for size in [0.8, 1., 1.3, 1.6, 2.] {
                    // The words come and go, but the buttons stay.
                    if awake {
                        let mut hud = TouchHud::new(Screen { pad: size, ..Screen::new(w, h, 2., insets) }, 0.);
                        let mut cell = |now| {
                            hud.update(&j, &t, &scene, now);
                            hud.spots().iter().find(|s| s.part == Part::Fly(Fly::Forward)).unwrap().area
                        };
                        assert_eq!(cell(0.), cell(9000.), "{w}x{h} {view:?} {size}");
                    }
                    let mut hud = TouchHud::new(Screen { pad: size, ..Screen::new(w, h, 2., insets) }, 0.);
                    hud.update(&j, &t, &scene, if awake { 0. } else { 9000. });
                    let name = format!("{w}x{h} {view:?} 왼손 {lefty} 분기 {branches} {awake} {size}");
                    let cell = hud.spots().iter().find(|s| s.part == Part::Fly(Fly::Forward)).unwrap().area.w;
                    let wanted = (52. * size).round();
                    if cell < last || cell > wanted || cell < wanted.min(44.) {
                        wrong.push(format!("{name}: {cell}"));
                    }
                    last = cell;
                    let own = |p: Part| matches!(p, Part::Fly(_) | Part::ResetCamera);
                    let spots: Vec<_> = hud.spots().iter().filter(|s| s.part != Part::Panel).collect();
                    for a in spots.iter().filter(|s| own(s.part)) {
                        if a.area.x < 0. || a.area.right() > w || a.area.y < 0. || a.area.bottom() > h {
                            wrong.push(format!("{name}: 화면 밖 {:?} {:?}", a.part, a.area));
                        }
                        for b in spots.iter().filter(|b| b.part != a.part && b.area.grow(-0.5, -0.5).meets(a.area)) {
                            wrong.push(format!("{name}: {:?} {:?}와 {:?} {:?}", a.part, a.area, b.part, b.area));
                        }
                        for (words, b) in hud.texts().into_iter().filter(|(_, b)| b.grow(-1., -1.).meets(a.area)) {
                            wrong.push(format!("{name}: {:?} {:?}와 글 {words} {b:?}", a.part, a.area));
                        }
                    }
                }
                println!("{w}x{h} {view:?} 왼손 {lefty} 분기 {branches}: {last}");
            }
        }
    }
    assert!(wrong.is_empty(), "{} 곳\n{}", wrong.len(), wrong.join("\n"));
}

/// In the air the speed which was chosen has two buttons, and nowhere else.
#[test]
fn the_speed_to_fly_at_has_its_buttons_in_the_air() {
    let (j, t, mut scene) = example();
    scene.pace = 120.;
    scene.glide.speed = 10.9;
    for (w, h) in [(320., 568.), (393., 852.), (568., 320.), (852., 393.), (744., 1133.)] {
        for view in [View::Passenger, View::Drone, View::Free, View::Glide] {
            scene.view = view;
            let mut hud = TouchHud::new(Screen::new(w, h, 2., [0.; 4]), 0.);
            hud.update(&j, &t, &scene, 0.);
            let count = hud.spots().iter().filter(|s| matches!(s.part, Part::Pace(_))).count();
            assert_eq!(count, if view == View::Glide { 2 } else { 0 }, "{w}x{h} {view:?}");
            let words: Vec<String> = hud.texts().into_iter().map(|t| t.0).collect();
            assert_eq!(words.iter().any(|l| l.contains("120 km/h")), view == View::Glide, "{w}x{h} {view:?} {words:?}");
        }
        for faster in [true, false] {
            let mut hud = TouchHud::new(Screen::new(w, h, 2., [0.; 4]), 0.);
            hud.update(&j, &t, &scene, 0.);
            let (x, y) = at(&hud, Part::Pace(faster));
            for (kind, time) in [(Kind::Down, 10.), (Kind::Up, 60.)] {
                hud.pointer(&Pointer { kind, id: 1, x, y, time }, &t);
            }
            assert_eq!(hud.commands, [Command::Tap(Part::Pace(faster))]);
        }
    }
}

/// On the smallest phone the note of the open doors makes room for subtitles
/// in the air. On foot there is room for both.
#[test]
fn the_open_doors_are_told_on_foot() {
    let (j, mut t, mut scene) = example();
    (t.mode, t.phase, t.speed) = (crate::touch::Mode::Drive, Phase::Open, 0.);
    for (w, h, view, told) in [(320., 568., View::Free, true), (320., 568., View::Glide, false), (393., 852., View::Glide, true)] {
        scene.view = view;
        let mut hud = TouchHud::new(Screen::new(w, h, 2., [0.; 4]), 0.);
        hud.update(&j, &t, &scene, 0.);
        let words: Vec<String> = hud.texts().into_iter().map(|t| t.0).collect();
        assert_eq!(words.iter().any(|l| l.contains("출입문 열림")), told, "{w}x{h} {view:?} {words:?}");
    }
}
