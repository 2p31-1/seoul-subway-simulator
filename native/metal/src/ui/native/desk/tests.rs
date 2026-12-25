//! Against the pictures and boxes which scripts/desk-reference.mjs saved
//! from Chromium.
//!
//!     DESK_REFERENCE=<folder> cargo test -p seoul-ui -- --ignored --nocapture desk
//!
//! DESK_STATES narrows the states, DESK_OUTPUT receives pictures.
use super::*;
use crate::core::{check, paint::Painter};
use serde_json::Value;
use std::path::{Path, PathBuf};

pub(super) struct Case {
    pub journey: Journey,
    pub trip: Trip,
    pub scene: Scene,
    pub layer: Option<Layer>,
    pub window: Window,
    pub boxes: Value,
}
pub(super) fn load(file: &Path) -> Case {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
    let size = |i: usize| v["size"][i].as_f64().unwrap() as f32;
    Case {
        window: Window { width: size(0), height: size(1), scale: size(2) },
        layer: match v["show"]["layer"].as_str() {
            Some("pause") => Some(Layer::Pause),
            Some("finish") => Some(Layer::Finish),
            Some("incident") => Some(Layer::Incident),
            Some("route") => Some(Layer::Stops),
            _ => None,
        },
        scene: serde_json::from_value(v["show"].clone()).unwrap(),
        trip: serde_json::from_value(v["trip"].clone()).unwrap(),
        journey: serde_json::from_value(v["journey"].clone()).unwrap(),
        boxes: v["boxes"].clone(),
    }
}

/// The report of an accident opens with the focus on its first button.
pub(super) fn hands(case: &Case) -> Hands<Act> {
    let mut hands = Hands::default();
    hands.focus = (case.layer == Some(Layer::Incident)).then_some(Act::Rewind);
    hands
}

#[test]
#[ignore = "Chromium 기준 폴더가 필요함"]
fn matches_chromium() {
    let root = PathBuf::from(std::env::var_os("DESK_REFERENCE").expect("DESK_REFERENCE 기준 폴더"));
    let report = check::run(&root, "DESK", |file| {
        let case = load(file);
        let show = Show { journey: &case.journey, trip: &case.trip, scene: &case.scene, bare: false, layer: case.layer, scroll: None, board: 0., touch: false, insets: [0.; 4], message: 0., mute_radio: false, sample: false, talk: None };
        let mut hands = hands(&case);
        let start = std::time::Instant::now();
        let tree = frame(case.window, &show, &mut hands);
        let built = start.elapsed();
        let mut surface = check::surface(case.window.width, case.window.height, case.window.scale);
        Painter::default().paint(&tree, f64::from(case.window.scale), &mut surface);
        check::Shown { texts: check::texts(&tree), boxes: case.boxes, surface, width: case.window.width, fine: false, built, drawn: start.elapsed() - built }
    });
    assert_eq!(report.wrong, 0, "글자 위치가 다른 화면 {}개", report.wrong);
    assert!(report.worst < 0.1, "크게 다른 화소 {}%", report.worst);
}

/// Time of a frame while the train runs: the digits, the dial and the
/// distances change.
#[test]
#[ignore = "시간 측정"]
fn frame_cost() {
    let root = PathBuf::from(std::env::var_os("DESK_REFERENCE").expect("DESK_REFERENCE 기준 폴더"));
    for file in ["1440x810/hud-run.json", "1440x900@2/hud-run.json"] {
        let mut case = load(&root.join(file));
        let w = case.window;
        let (mut hands, mut painter) = (Hands::default(), Painter::default());
        let mut surface = check::surface(w.width, w.height, w.scale);
        let mut times = [Vec::new(), Vec::new()];
        for i in 0..240 {
            case.trip.position += 0.3;
            case.trip.speed += 0.004;
            case.trip.elapsed += 1. / 60.;
            let start = check::spent();
            let show = Show { journey: &case.journey, trip: &case.trip, scene: &case.scene, bare: false, layer: None, scroll: None, board: 0., touch: false, insets: [0.; 4], message: 0., mute_radio: false, sample: false, talk: None };
            let tree = frame(w, &show, &mut hands);
            let built = check::spent() - start;
            painter.paint(&tree, f64::from(w.scale), &mut surface);
            if i > 0 {
                times[0].push(built);
                times[1].push(check::spent() - start - built);
            }
        }
        let middle = times.map(|mut t| {
            t.sort_by(f64::total_cmp);
            (t[t.len() / 2], t[t.len() * 95 / 100])
        });
        println!("{file}: 배치 중앙 {:.2} ms, 95% {:.2} ms · 그리기 중앙 {:.2} ms, 95% {:.2} ms (CPU)", middle[0].0, middle[0].1, middle[1].0, middle[1].1);
    }
}

/// Choosing a camera: the letters go from grey to white within 0.16 s, the
/// icon is orange at once. Letting go of it the icon has the colour of the
/// letters again and follows them.
#[test]
fn the_icon_of_a_camera_does_not_lag_behind() {
    use crate::canvas::color::Color;
    use crate::core::{Picture, layout::Content};
    let all: Value = serde_json::from_str(include_str!("../../touch/gestures.json")).unwrap();
    let journey: Journey = serde_json::from_value(all["journey"].clone()).unwrap();
    let trip: Trip = serde_json::from_value(all["trip"].clone()).unwrap();
    let scene: Scene = serde_json::from_value(all["show"].clone()).unwrap();
    let window = Window { width: 1440., height: 810., scale: 1. };
    let mut hands = Hands::default();
    hands.animate(true);
    let mut look = |view: View, act: Act| {
        hands.step(1. / 60.);
        let scene = Scene { view, ..scene.clone() };
        let show = Show { journey: &journey, trip: &trip, scene: &scene, bare: false, layer: None, scroll: None, board: 0., touch: false, insets: [0.; 4], message: 0., mute_radio: false, sample: false, talk: None };
        let mut tree = frame(window, &show, &mut hands);
        hands.tint(&mut tree);
        let n = tree.nodes.iter().find(|n| n.action == Some(act)).unwrap();
        let (mut icon, mut text) = (Color::BLACK, Color::BLACK);
        for &c in &n.children {
            match &tree.nodes[c].content {
                Content::Picture(Picture::Drawing { shapes, .. }) => icon = shapes[0].stroke.as_ref().unwrap().color,
                Content::Text(items) => text = items[0].style.color,
                _ => (),
            }
        }
        (icon, text)
    };
    let (amber, grey) = (css("#ffbd59"), css("#b0becc"));
    let drone = Act::View(View::Drone);
    assert_eq!(look(View::Cab, drone), (grey, grey));
    look(View::Drone, drone);
    let (icon, text) = look(View::Drone, drone);
    assert_eq!(icon, amber);
    assert!(text != grey && text != WHITE);
    for _ in 0..12 {
        look(View::Drone, drone);
    }
    assert_eq!(look(View::Drone, drone), (amber, WHITE));
    look(View::Cab, drone);
    let (icon, text) = look(View::Cab, drone);
    assert!(icon == text && text != grey && text != WHITE, "{icon:?} {text:?}");
}

/// The panel behind an announcement is as tall as its lines, also when the
/// text is only a little too long for one.
#[test]
fn an_announcement_stays_on_its_panel() {
    use crate::core::layout::Content;
    let all: Value = serde_json::from_str(include_str!("../../touch/gestures.json")).unwrap();
    let journey: Journey = serde_json::from_value(all["journey"].clone()).unwrap();
    let trip: Trip = serde_json::from_value(all["trip"].clone()).unwrap();
    let scene: Scene = serde_json::from_value(all["show"].clone()).unwrap();
    let window = Window { width: 393., height: 852., scale: 2. };
    let mut most = 0;
    for letters in 1..80 {
        let caption = "This train is bound for Ogeum, Ogeum. Thank you. The doors are on your right. Mind".chars().take(letters).collect();
        let scene = Scene { caption, ..scene.clone() };
        let show = Show { journey: &journey, trip: &trip, scene: &scene, bare: false, layer: None, scroll: None, board: 0., touch: true, insets: [59., 0., 34., 0.], message: 0., mute_radio: false, sample: false, talk: None };
        let tree = frame(window, &show, &mut Hands::default());
        let said = |n: &&crate::core::layout::Node<Act>| matches!(&n.content, Content::Text(items) if items.iter().flat_map(|i| &i.chars).collect::<String>() == scene.caption);
        let n = tree.nodes.iter().filter(said).last().unwrap();
        let tall: f32 = n.lines.iter().map(|l| l.height).sum();
        assert!((n.size().1 - tall - 16.).abs() < 3., "{}: {} {tall}", scene.caption, n.size().1);
        most = most.max(n.lines.len());
    }
    assert_eq!(most, 2);
}

/// Time of the frames in which the report of an accident comes up over the
/// buttons of the replay, the first of all with everything still to be made.
#[test]
#[ignore = "시간 측정"]
fn report_cost() {
    use crate::touch::trip::{Cause, Fault};
    let all: Value = serde_json::from_str(include_str!("../../touch/gestures.json")).unwrap();
    let journey: Journey = serde_json::from_value(all["journey"].clone()).unwrap();
    let mut trip: Trip = serde_json::from_value(all["trip"].clone()).unwrap();
    let scene: Scene = serde_json::from_value(all["show"].clone()).unwrap();
    trip.fault = Some(Fault { cause: Cause::Overspeed, position: 1000., speed: 93., limit: 60. });
    for (width, height, scale, touch) in [(402., 874., 3., true), (874., 402., 3., true), (1440., 810., 2., false)] {
        let window = Window { width, height, scale };
        let mut all = [const { Vec::new() }; 3];
        for _ in 0..7 {
            let (mut hands, mut painter) = (Hands::default(), Painter::default());
            let mut surface = check::surface(width, height, scale);
            for (times, layer) in all.iter_mut().zip([None, Some(Layer::Incident), Some(Layer::Incident)]) {
                let show = Show { journey: &journey, trip: &trip, scene: &scene, bare: touch, layer, scroll: None, board: 0., touch, insets: [0.; 4], message: 0., mute_radio: false, sample: false, talk: None };
                hands.focus = layer.map(|_| Act::Rewind);
                if layer.is_none() {
                    let show = Show { layer: Some(Layer::Incident), ..show };
                    painter.prepare(&frame(window, &show, &mut Hands::default()), f64::from(scale), [surface.width as i32, surface.height as i32]);
                    std::thread::sleep(std::time::Duration::from_millis(80));
                }
                let start = check::spent();
                let tree = frame(window, &show, &mut hands);
                painter.paint(&tree, f64::from(scale), &mut surface);
                times.push(check::spent() - start);
            }
        }
        let line = all.map(|mut t| {
            t.sort_by(f64::total_cmp);
            format!("{:.1} / {:.1}", t[0], t[3])
        });
        println!("{width}x{height}@{scale} 최소 / 중앙: 연출 {} · 결과 창 {} · 다음 {} ms (CPU)", line[0], line[1], line[2]);
    }
}

/// Shadows made ahead by another thread change nothing.
#[test]
fn a_report_prepared_ahead_looks_the_same() {
    use crate::touch::trip::{Cause, Fault};
    let all: Value = serde_json::from_str(include_str!("../../touch/gestures.json")).unwrap();
    let journey: Journey = serde_json::from_value(all["journey"].clone()).unwrap();
    let mut trip: Trip = serde_json::from_value(all["trip"].clone()).unwrap();
    let scene: Scene = serde_json::from_value(all["show"].clone()).unwrap();
    trip.fault = Some(Fault { cause: Cause::Overspeed, position: 1000., speed: 93., limit: 60. });
    for (width, height, scale, touch) in [(402., 874., 3., true), (1440., 810., 2., false)] {
        let window = Window { width, height, scale };
        let draw = |ahead: bool| {
            let (mut painter, mut surface) = (Painter::default(), check::surface(width, height, scale));
            for layer in [None, Some(Layer::Incident)] {
                let show = Show { journey: &journey, trip: &trip, scene: &scene, bare: touch, layer, scroll: None, board: 0., touch, insets: [0.; 4], message: 0., mute_radio: false, sample: false, talk: None };
                if ahead && layer.is_none() {
                    let show = Show { layer: Some(Layer::Incident), ..show };
                    painter.prepare(&frame(window, &show, &mut Hands::default()), f64::from(scale), [surface.width as i32, surface.height as i32]);
                }
                painter.paint(&frame(window, &show, &mut Hands::default()), f64::from(scale), &mut surface);
            }
            surface
        };
        assert!(draw(true).pixels() == draw(false).pixels(), "{width}x{height}");
    }
}

/// The words of the control room lie below those of the station, inside the
/// window, with one button to answer.
#[test]
fn an_order_has_its_panel_and_its_button() {
    use crate::{core::layout::Content, touch::trip::Radio};
    let all: Value = serde_json::from_str(include_str!("../../touch/gestures.json")).unwrap();
    let journey: Journey = serde_json::from_value(all["journey"].clone()).unwrap();
    let mut trip: Trip = serde_json::from_value(all["trip"].clone()).unwrap();
    let mut scene: Scene = serde_json::from_value(all["show"].clone()).unwrap();
    trip.mode = Mode::Drive;
    let text = "여기는 관제, 앞 열차가 늦어져 다음 역에서 삼십 초 동안 기다린 뒤 신호를 확인하고 출발해 주세요.";
    trip.radio = Some(Radio { text: text.into(), driver: false, since: 1., open: true, count: 1, score: None });
    for (width, height, small) in [(1440., 900., false), (700., 480., false), (393., 852., true), (320., 568., true), (568., 320., true)] {
        for caption in ["", "이번 역은 종로3가, 종로3가역입니다."] {
            for (branches, message) in [(0, 0.), (2, 0.), (0, 130.)] {
                scene.caption = caption.into();
                scene.branches = vec!["구로 분기 · 신창행".into(); branches];
                let window = Window { width, height, scale: 2. };
                let show = Show { journey: &journey, trip: &trip, scene: &scene, bare: small, layer: None, scroll: None, board: 0., touch: small, insets: [0.; 4], message, mute_radio: false, sample: false, talk: None };
                let tree = frame(window, &show, &mut Hands::default());
                let find = |words: &str| {
                    let said = |n: &&crate::core::layout::Node<Act>| matches!(&n.content, Content::Text(items) if items.iter().flat_map(|i| &i.chars).collect::<String>().contains(words));
                    tree.nodes.iter().filter(said).last().map(|n| (n.area(), n.lines.iter().map(|l| l.height).sum::<f32>()))
                };
                let name = format!("{width}x{height} {caption} {branches}");
                let ([x, y, w, h], tall) = find("여기는 관제").unwrap();
                assert!(x >= 0. && x + w <= width && y + h <= height, "{name}: {x} {y} {w} {h}");
                assert!((h - tall - 16.).abs() < 3., "{name}: 글이 판을 넘친다 {h} {tall}");
                assert!((x + w / 2. - width / 2.).abs() < 1., "{name}: 가운데가 아니다");
                assert!(y >= message, "{name}: 알림에 가린다");
                if !caption.is_empty() {
                    let ([_, top, _, high], _) = find(caption).unwrap();
                    assert!(top + high <= y, "{name}: 안내방송과 겹친다");
                }
                let button = tree.nodes.iter().find(|n| n.action == Some(Act::Answer));
                assert_eq!(button.is_some(), !small, "{name}");
                assert!(button.is_none_or(|b| b.area()[1] >= y + h), "{name}");
            }
        }
    }
}

/// The card with the times stays inside its corner in every window.
#[test]
fn the_card_has_room_for_the_timetable() {
    use crate::{core::layout::Content, touch::trip::Timing};
    let all: Value = serde_json::from_str(include_str!("../../touch/gestures.json")).unwrap();
    let journey: Journey = serde_json::from_value(all["journey"].clone()).unwrap();
    let mut trip: Trip = serde_json::from_value(all["trip"].clone()).unwrap();
    let mut scene: Scene = serde_json::from_value(all["show"].clone()).unwrap();
    scene.times = true;
    let stop = Timing { station: "디지털미디어시티".into(), stops: true, arrive: Some(43400.), dwell: Some(30.), close: Some(43425.), depart: Some(43430.), late: Some(72.), estimated: true };
    for mode in [Mode::Drive, Mode::Ride] {
        trip.mode = mode;
        for timing in [stop.clone(), Timing { stops: false, ..stop.clone() }] {
            trip.timing = Some(timing);
            for (width, height) in [(1440., 900.), (1024., 700.), (800., 600.), (640., 400.), (640., 1000.)] {
                let show = Show { journey: &journey, trip: &trip, scene: &scene, bare: false, layer: None, scroll: None, board: 0., touch: false, insets: [0.; 4], message: 0., mute_radio: false, sample: false, talk: None };
                let tree = frame(Window { width, height, scale: 1. }, &show, &mut Hands::default());
                let card = tree.nodes.iter().find(|n| n.action == Some(Act::Line)).unwrap().area();
                let written = |n: &crate::core::layout::Node<Act>| match &n.content {
                    Content::Text(items) => items.iter().flat_map(|i| &i.chars).collect::<String>(),
                    _ => String::new(),
                };
                let name = format!("{width}x{height} {mode:?}");
                let late = tree.nodes.iter().find(|n| written(n) == "1분 12초 늦음").unwrap_or_else(|| panic!("{name}")).area();
                println!("{name}: {card:?} {late:?}");
                assert!(late[0] >= card[0] && late[0] + late[2] <= card[0] + card[2] && late[1] + late[3] <= card[1] + card[3], "{name}: {card:?} {late:?}");
                assert!(card[1] + card[3] <= 0.5 * height, "{name}: {card:?}");
                if height > 500. {
                    assert!(card[1] + card[3] < 0.3 * height, "{name}: {card:?}");
                }
            }
        }
    }
}

/// Passengers read the control room only where they would hear it.
#[test]
fn passengers_follow_the_radio_in_the_cab() {
    use crate::{core::layout::Content, touch::trip::Radio};
    let all: Value = serde_json::from_str(include_str!("../../touch/gestures.json")).unwrap();
    let journey: Journey = serde_json::from_value(all["journey"].clone()).unwrap();
    let mut trip: Trip = serde_json::from_value(all["trip"].clone()).unwrap();
    let mut scene: Scene = serde_json::from_value(all["show"].clone()).unwrap();
    trip.radio = Some(Radio { text: "여기는 관제".into(), driver: false, since: 1., open: false, count: 1, score: None });
    for (mode, view, shown) in [(Mode::Ride, View::Cab, true), (Mode::Ride, View::Passenger, false), (Mode::Drive, View::Exterior, true)] {
        (trip.mode, scene.view) = (mode, view);
        let show = Show { journey: &journey, trip: &trip, scene: &scene, bare: false, layer: None, scroll: None, board: 0., touch: false, insets: [0.; 4], message: 0., mute_radio: false, sample: false, talk: None };
        let tree = frame(Window { width: 1440., height: 900., scale: 1. }, &show, &mut Hands::default());
        let said = |n: &crate::core::layout::Node<Act>| matches!(&n.content, Content::Text(items) if items.iter().flat_map(|i| &i.chars).collect::<String>().contains("여기는 관제"));
        assert_eq!(tree.nodes.iter().any(said), shown, "{mode:?} {view:?}");
    }
}

/// The list for the control room lies inside every window, with a digit for
/// each of its rows.
#[test]
fn the_list_for_the_control_room_fits() {
    use crate::touch::trip::{Talk, Topic};
    let all: Value = serde_json::from_str(include_str!("../../touch/gestures.json")).unwrap();
    let journey: Journey = serde_json::from_value(all["journey"].clone()).unwrap();
    let mut trip: Trip = serde_json::from_value(all["trip"].clone()).unwrap();
    let scene: Scene = serde_json::from_value(all["show"].clone()).unwrap();
    trip.mode = Mode::Drive;
    let topics = (0..12).map(|id| Topic { id, label: "통과 승인 요청".into(), report: id >= 8 }).collect();
    trip.talk = Some(Talk { busy: false, topics });
    for (width, height) in [(1440., 900.), (1024., 700.), (640., 400.), (640., 1000.)] {
        for (reports, first, count) in [(false, 0, 8), (true, 8, 4)] {
            let show = Show { journey: &journey, trip: &trip, scene: &scene, bare: false, layer: None, scroll: None, board: 0., touch: false, insets: [0.; 4], message: 0., mute_radio: false, sample: false, talk: Some(reports) };
            let tree = frame(Window { width, height, scale: 1. }, &show, &mut Hands::default());
            let rows: Vec<_> = tree.nodes.iter().filter(|n| matches!(n.action, Some(Act::Topic(_) | Act::TopicPage))).collect();
            assert_eq!((rows.len(), rows[0].action), (count + 1, Some(Act::Topic(first))));
            for n in rows {
                let [x, y, w, h] = n.area();
                assert!(x >= 0. && x + w <= width && y >= 0. && y + h <= height, "{width}x{height}: {x} {y} {w} {h}");
            }
        }
    }
}
