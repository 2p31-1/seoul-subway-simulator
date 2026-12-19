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
        let show = Show { journey: &case.journey, trip: &case.trip, scene: &case.scene, layer: case.layer, scroll: None };
        let mut hands = Hands::default();
        let start = std::time::Instant::now();
        let tree = frame(case.window, &show, &mut hands);
        let built = start.elapsed();
        let mut surface = check::surface(case.window.width, case.window.height, case.window.scale);
        Painter::default().paint(&tree, f64::from(case.window.scale), &mut surface);
        check::Shown { texts: check::texts(&tree), boxes: case.boxes, surface, built, drawn: start.elapsed() - built }
    });
    assert_eq!(report.wrong, 0, "글자 위치가 다른 화면 {}개", report.wrong);
    // Lists of the browser may lie half a pixel off at two pixels per point.
    assert!(report.worst < 1., "크게 다른 화소 {}%", report.worst);
}
