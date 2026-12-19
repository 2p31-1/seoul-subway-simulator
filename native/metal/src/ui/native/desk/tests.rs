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

struct Case {
    journey: Journey,
    trip: Trip,
    scene: Scene,
    layer: Option<Layer>,
    window: Window,
    boxes: Value,
}
fn load(file: &Path) -> Case {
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

#[test]
#[ignore = "Chromium 기준 폴더가 필요함"]
fn matches_chromium() {
    let root = PathBuf::from(std::env::var_os("DESK_REFERENCE").expect("DESK_REFERENCE 기준 폴더"));
    let report = check::run(&root, "DESK", |file| {
        let case = load(file);
        let show = Show { journey: &case.journey, trip: &case.trip, scene: &case.scene, bare: false, layer: case.layer, scroll: None };
        let mut hands = Hands::default();
        let start = std::time::Instant::now();
        let tree = frame(case.window, &show, &mut hands);
        let built = start.elapsed();
        let mut surface = check::surface(case.window.width, case.window.height, case.window.scale);
        Painter::default().paint(&tree, f64::from(case.window.scale), &mut surface);
        check::Shown { texts: check::texts(&tree), boxes: case.boxes, surface, fine: case.window.scale > 1., built, drawn: start.elapsed() - built }
    });
    assert_eq!(report.wrong, 0, "글자 위치가 다른 화면 {}개", report.wrong);
    assert!(report.worst < 0.6, "크게 다른 화소 {}%", report.worst);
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
            let start = std::time::Instant::now();
            let show = Show { journey: &case.journey, trip: &case.trip, scene: &case.scene, bare: false, layer: None, scroll: None };
            let tree = frame(w, &show, &mut hands);
            let built = start.elapsed();
            painter.paint(&tree, f64::from(w.scale), &mut surface);
            if i > 0 {
                times[0].push(built.as_secs_f64() * 1e3);
                times[1].push((start.elapsed() - built).as_secs_f64() * 1e3);
            }
        }
        let middle = times.map(|mut t| {
            t.sort_by(f64::total_cmp);
            (t[t.len() / 2], t[t.len() * 95 / 100])
        });
        println!("{file}: 배치 중앙 {:.2} ms, 95% {:.2} ms · 그리기 중앙 {:.2} ms, 95% {:.2} ms", middle[0].0, middle[0].1, middle[1].0, middle[1].1);
    }
}
