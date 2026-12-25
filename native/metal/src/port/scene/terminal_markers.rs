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

fn plate(p: &Pen, w: f64, h: f64, cars: f64) {
    p.set_fill_style(hex(0xfffef5));
    p.fill_rect(0., 0., w, h);
    p.set_fill_style(hex(0xc1161c));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(LATIN, 800, 91.));
    p.fill_text(&js::string(cars), w / 2., h * 0.45, None);
}
// KORAIL centre-of-track car count plate, between the existing two
// illuminated stopping lines (table 8-14, 선로 중앙 설치용).
fn car_count(b: &Batch, d: f64) {
    let n = b.course.line.train.count;
    let name = format!("terminal-cars-{}", js::string(n));
    let key = mat(&name);
    if !b.kit.has(key) {
        let texture = canvas_map(512., 96., |p, w, h| plate(p, w, h, n));
        super::painted::painted(&b.kit, &name, texture, 0.83);
    }
    b.own_sign(key);
    for x in [-0.37, 0.37] {
        b.box_(Mat::STEEL, d, x, -0.079, 0.06, 0.185, 0.07, 0x595d5d);
    }
    b.box_r(Mat::STEEL, d, 0., 0.028, 1.016, 0.2, 0.021, 0x777a76, 0., -HALF / 2., 0.);
    b.face(key, d - 0.009, 0., 0.037, 1., 0.189, 0., 0xffffff, -HALF / 2.);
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
    let Some(system) = terminal_system(c) else { return };
    let front = c.stations.last().unwrap().d + c.half_train;
    let owns = |d: f64| a <= d && d < z;
    let limit = front + 7.8;
    if owns(limit) {
        stop_limit(b, limit, -2.12 * c.layout_sign(limit));
    }
    if system == Signal::Ats {
        if owns(front) {
            car_count(b, front);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::oracle::{Value, check, course, model};
    use seoul_canvas::trace::{NoPictures, compare};

    #[test]
    fn same_as_web() {
        check("scene/terminal-markers", |_, input| {
            let (c, kit) = (course(input), Surfaces::open());
            let models = input["spans"].list().iter().map(|s| {
                let b = Batch::new(&c, &kit, "");
                terminal_markers(&b, s[0].num(), s[1].num());
                model(&b.finish(), &kit)
            });
            let models = Value::List(models.collect());
            let shown = kit.has(mat(&format!("terminal-cars-{}", js::string(c.line.train.count))));
            let pen = Pen::new(512., 96.).traced();
            plate(&pen, 512., 96., c.line.train.count);
            // The trace compares drawings; the web's log stands for an equal one.
            let log = input["plate"].some().map(|v| v.text().to_string());
            let same = log.as_ref().is_some_and(|v| compare(&pen, &serde_json::from_str(v).unwrap(), &NoPictures).is_ok());
            Value::object([("models", models), ("plate", (shown && same).into())])
        });
    }
}
