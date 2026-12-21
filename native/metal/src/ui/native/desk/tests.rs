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
        let show = Show { journey: &case.journey, trip: &case.trip, scene: &case.scene, bare: false, layer: case.layer, scroll: None, board: 0., touch: false, insets: [0.; 4] };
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
            let show = Show { journey: &case.journey, trip: &case.trip, scene: &case.scene, bare: false, layer: None, scroll: None, board: 0., touch: false, insets: [0.; 4] };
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
        let show = Show { journey: &journey, trip: &trip, scene: &scene, bare: false, layer: None, scroll: None, board: 0., touch: false, insets: [0.; 4] };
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
