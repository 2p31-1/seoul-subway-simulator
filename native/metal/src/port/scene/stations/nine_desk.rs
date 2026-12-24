//! `src/scene/stations/nine-desk.ts`.
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css, rgba};
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::scene::geometry::{Batch, WHITE};
use crate::scene::korean_signs::station_font;
use std::sync::Arc;

fn rect(p: &Pen, color: &str, x: f64, y: f64, w: f64, h: f64) {
    p.set_fill_style(css(color));
    p.fill_rect(x, y, w, h);
}
pub fn sign(b: &Batch, name: &str, w: f64, h: f64, lit: f64, draw: impl FnOnce(&Pen)) -> Mat {
    let key = mat(name);
    if !b.kit.has(key) {
        b.kit.sign(name, &Arc::new(canvas_map(w, h, |p, _, _| draw(p))), lit);
    }
    b.own_sign(key);
    key
}
/// What is seen through the glass of an office: a lit ceiling, cupboards, and
/// frosted stripes over the lower half.
fn room(p: &Pen, w: f64, h: f64, frost: f64) {
    rect(p, "#aeb9b5", 0., 0., w, h);
    rect(p, "#d3dad6", 0., 0., w, h * 0.24);
    for i in js::range(0., 3.) {
        rect(p, "#f8fbfa", w * (0.08 + i * 0.33), h * 0.07, w * 0.2, h * 0.035);
    }
    rect(p, "#8d9a97", 0., h * 0.24, w, h * 0.02);
    rect(p, "#c5c2b6", w * 0.06, h * 0.36, w * 0.26, h * 0.64);
    rect(p, "#8b8f8c", w * 0.42, h * 0.42, w * 0.2, h * 0.58);
    rect(p, "#d9d6cb", w * 0.7, h * 0.33, w * 0.24, h * 0.67);
    rect(p, "#3c4346", w * 0.46, h * 0.5, w * 0.12, h * 0.1);
    for i in js::range(0., 9.) {
        p.set_fill_style(rgba(232., 240., 238., 0.72));
        p.fill_rect(0., h * (frost + i * 0.035), w, h * (0.012 + i * 0.002));
    }
}

/// Safety office of the first stage beside the gates: windows over a tiled
/// sill, a glass door and an orange panel over it. Photographs 39250, 39257,
/// 39277, 39305, 39317 and 39333. Its place on the wall is estimated.
pub fn nine_desk(b: &Batch, right: f64, y: f64, gate: f64) {
    let view = sign(b, "Nine office window", 512., 320., 0.85, |p| room(p, 512., 320., 0.62));
    let door = sign(b, "Nine office door", 384., 448., 0.85, |p| {
        room(p, 384., 448., 0.36);
        for x in [0., 188., 376.] {
            rect(p, "#c3c8c9", x, 0., 8., 448.);
        }
        rect(p, "#d7dadb", 0., 0., 384., 10.);
        rect(p, "#d7dadb", 0., 430., 384., 18.);
        for x in [172., 206.] {
            rect(p, "#eef1f1", x, 190., 6., 110.);
        }
        rect(p, "#f4f4ef", 58., 176., 70., 52.);
        rect(p, "#f4f4ef", 250., 190., 64., 38.);
    });
    let name = sign(b, "Nine office name", 512., 136., 1.05, |p| {
        rect(p, "#e58a2b", 0., 0., 512., 136.);
        p.set_stroke_style(css("#fff"));
        p.set_line_width(6.);
        p.stroke_rect(26., 28., 72., 80.);
        p.set_fill_style(css("#fff"));
        p.set_text_baseline(Baseline::Middle);
        p.set_text_align(Align::Center);
        p.set_font(Font::new(station_font(false, "i"), 700, 66.));
        p.fill_text("i", 62., 70., None);
        p.set_text_align(Align::Left);
        p.set_font(Font::new(station_font(false, "안전관리실"), 700, 56.));
        p.fill_text("안전관리실", 124., 54., Some(270.));
        p.set_font(Font::new(station_font(false, "Safety"), 500, 27.));
        p.fill_text("Safety Control Room", 124., 104., Some(270.));
    });
    const STEEL: u32 = 0xc6cbcc;
    let x = right - 0.035;
    let from = gate + 0.55;
    let (sill, head, wide, way) = (0.98, 2.4, 2.3, 1.72);
    let to = from + wide + way;
    b.face(view, from + wide / 2., x, y + (sill + head) / 2., wide, head - sill, -PI / 2., WHITE, 0.);
    b.face(door, from + wide + way / 2., x, y + 1.09, way, 2.14, -PI / 2., WHITE, 0.);
    b.face(name, from + wide + way / 2., x - 0.03, y + 2.42, way, way * 136. / 512., -PI / 2., WHITE, 0.);
    // Steel posts and rails, and a stone foot under the sill.
    for d in [from, from + wide * 0.36, from + wide * 0.72, from + wide, to] {
        let (mid, tall) = if d >= from + wide - 0.01 { (1.33, 2.66) } else { ((sill + head) / 2., head - sill) };
        b.box_(Mat::STEEL, d, x, y + mid, 0.05, tall, 0.06, STEEL);
    }
    for h in [sill, head] {
        b.box_(Mat::STEEL, from + wide / 2., x, y + h, 0.055, 0.05, wide, STEEL);
    }
    b.box_(Mat::STEEL, from + wide + way / 2., x, y + 2.17, 0.05, 0.04, way, STEEL);
    b.box_(Mat::GRANITE, from + wide / 2., right - 0.012, y + 0.32, 0.024, 0.38, wide, 0xa9a8a4);
}

/// Seonyudo has dark reeds on the wall behind the gates: photograph 32383.
pub fn nine_mural(b: &Batch, id: &str, x: f64, y: f64, a: f64) {
    if id != "912" {
        return;
    }
    let reeds = sign(b, "Seonyudo reeds", 1024., 320., 0.95, |p| {
        rect(p, "#b9bdb4", 0., 0., 1024., 320.);
        for i in js::range(0., 260.) {
            let u = (i * 137.5) % 1024.;
            let h = 90. + (i * 53.) % 190.;
            let lean = ((i * 29.) % 90.) - 30.;
            p.set_stroke_style(css(["#2f352f", "#4a5148", "#6b7266"][(i % 3.) as usize]));
            p.set_line_width(1.5 + (i % 4.));
            p.begin_path();
            p.move_to(u, 320.);
            p.quadratic_curve_to(u + lean * 0.3, 320. - h * 0.6, u + lean, 320. - h);
            p.stroke();
        }
    });
    b.box_(Mat::STEEL, a + 0.02, x, y + 1.6, 6.5, 2.06, 0.04, 0x8f9492);
    b.face(reeds, a + 0.045, x, y + 1.6, 6.4, 2., PI, WHITE, 0.);
}
