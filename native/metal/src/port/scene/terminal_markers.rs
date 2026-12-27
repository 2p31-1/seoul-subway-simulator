//! src/scene/terminal-markers.ts
use super::geometry::{Batch, HALF};
use super::wayside::receiver;
use super::wayside_plan::{Beacon, BeaconKind};
use crate::canvas::{canvas_map, hex, Align, Baseline, Font, Pen, LATIN};
use crate::geom::{CylinderGeometry, Geometry};
use crate::js;
use crate::material::{mat, Mat};
use crate::seoul::changeover::Signal;
use crate::seoul::terminal::terminal_system;
use std::sync::{Arc, LazyLock};

static DISC: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[0.5, 0.5, 1., 32.])));

// SR 도시철도 시스템 일반, fig. 6-11(f), table 8-14. A 250 mm white
// disc with a black cross marks the limit, distinct from the stopping point.
fn stop_limit(b: &Batch, d: f64, x: f64) {
    let base = if b.course.tunnel(d) { 0.27 } else { -0.18 };
    b.box_(Mat::CEMENT, d, x, (base - 0.39) / 2., 0.32, base + 0.39, 0.32, 0x90918d);
    b.box_(Mat::STEEL, d, x, base + 0.025, 0.23, 0.05, 0.23, 0x656769);
    b.pole(Mat::STEEL, d, x, 1. + base / 2., 0.033, 2. - base, 0x919a9e);
    for y in [0.12, 0.34, 0.56] {
        b.pole(Mat::PAINT, d, x, base + y, 0.034, 0.11, 0xe7b433);
    }
    b.place_r(&DISC, Mat::STEEL, d - 0.048, x, 2., 0.262, 0.027, 0.262, 0x333537, 0., HALF, 0.);
    b.place_r(&DISC, Mat::PAINT, d - 0.063, x, 2., 0.25, 0.006, 0.25, 0xfffef5, 0., HALF, 0.);
    b.box_(Mat::PAINT, d - 0.067, x, 2., 0.05, 0.246, 0.002, 0x101218);
    b.box_(Mat::PAINT, d - 0.067, x, 2., 0.246, 0.05, 0.002, 0x101218);
}

fn plate(p: &Pen, w: f64, h: f64, cars: f64, lit: bool) {
    p.set_fill_style(hex(if lit { 0xff4a26 } else { 0xfffef5 }));
    p.fill_rect(0., 0., w, h);
    p.set_fill_style(hex(if lit { 0xfff1e4 } else { 0xc1161c }));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(LATIN, 800, 91.));
    p.fill_text(&js::string(cars), w / 2., h * 0.45, None);
}
// KORAIL centre-of-track car count plate, between the existing two
// illuminated stopping lines (table 8-14, 선로 중앙 설치용).
// A `lit` plate glows red over its whole face. Its figures cannot be read in the videos.
fn car_count(b: &Batch, d: f64, lit: bool) {
    let n = b.course.line.train.count;
    let name = format!("terminal-cars-{}{}", if lit { "lit-" } else { "" }, js::string(n));
    let key = mat(&name);
    if !b.kit.has(key) {
        let texture = canvas_map(512., 96., |p, w, h| plate(p, w, h, n, lit));
        if lit {
            b.kit.sign(&name, &std::sync::Arc::new(texture), 1.1);
        } else {
            super::painted::painted(&b.kit, &name, texture, 0.83);
        }
    }
    b.own_sign(key);
    for x in [-0.37, 0.37] {
        b.box_(Mat::STEEL, d, x, -0.079, 0.06, 0.185, 0.07, 0x595d5d);
    }
    b.box_r(Mat::STEEL, d, 0., 0.028, 1.016, 0.2, 0.021, 0x777a76, 0., -HALF / 2., 0.);
    b.face(key, d - 0.009, 0., 0.037, 1., 0.189, 0., 0xffffff, -HALF / 2.);
}

/// Intermediate stations whose plate shows in cab videos: Daegok (8403), Imae
/// (60788) and Gonjiam (60845, 1.01 m wide by the rails). The others are unknown.
/// Tells whether it is lit: red at Daegok and Imae, plain white in the sun at Gonjiam.
fn plate_between_rails(line: &str, code: &str) -> Option<bool> {
    match (line, code) {
        ("K3", "314") | ("Kh", "K411") => Some(true),
        ("Kh", "K415") => Some(false),
        _ => None,
    }
}

// Seoul Line 7 signalling design (CODIL CIGCSP510255 §5.1). The platform
// TWC loop sits ahead of the ATO stopping coils already in waysidePlan.
fn platform_loop(b: &Batch, d: f64) {
    for side in [-1., 1.] {
        b.box_(Mat::RUBBER, d, side * 0.37, -0.076, 0.048, 0.048, 3.24, 0x282a29);
        b.box_(Mat::PAINT, d, side * 0.37, -0.047, 0.026, 0.013, 3.24, 0xd6ac59);
        b.box_(Mat::RUBBER, d + side * 1.62, 0., -0.076, 0.788, 0.048, 0.048, 0x282a29);
        b.box_(Mat::PAINT, d + side * 1.62, 0., -0.047, 0.766, 0.013, 0.026, 0xd6ac59);
    }
    for i in [-2., -1., 0., 1., 2.] {
        b.box_(Mat::STEEL, d + i * 0.65, 0., -0.126, 0.92, 0.056, 0.065, 0x868783);
        for s in [-1., 1.] {
            b.box_(Mat::STEEL, d + i * 0.65, s * 0.37, -0.066, 0.082, 0.069, 0.036, 0xaaa99e);
        }
    }
}

// Model offsets from the train nose, not surveyed device locations.
// Keep each item in one streamed chunk, including on the mirrored road.
pub fn terminal_markers(b: &Batch, a: f64, z: f64) {
    let c = &b.course;
    let owns = |d: f64| a <= d && d < z;
    for st in &c.stations {
        let Some(lit) = plate_between_rails(&c.line.code, &st.stop.code) else { continue };
        let tip = c.shift(st.berth, c.half_train);
        if owns(tip) {
            car_count(b, tip, lit);
        }
    }
    let Some(system) = terminal_system(c) else { return };
    let front = c.stations.last().unwrap().berth + c.half_train;
    let limit = front + 7.8;
    if owns(limit) {
        stop_limit(b, limit, -2.12 * c.layout_sign(limit));
    }
    if system == Signal::Ats {
        if owns(front) {
            car_count(b, front, false);
        }
        let d = limit - 20.;
        if owns(d) {
            receiver(
                b,
                &Beacon {
                    kind: BeaconKind::Ats,
                    d,
                    reverse: false,
                },
            );
        }
    } else if owns(front - 2.7) {
        platform_loop(b, front - 2.7);
    }
}
