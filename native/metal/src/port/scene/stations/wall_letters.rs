//! `src/scene/stations/wall-letters.ts`.
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, Material, Surfaces, mat};
use crate::scene::geometry::*;
use crate::scene::korean_signs::station_font;
use std::sync::Arc;

// Express Bus Terminal: the name is cut into two stripes of the wall, brown on
// the pale one and pale on the brown one below it. Read from the photographs
// linked in docs/seoul-line34-platforms.md. Spacing along the wall is an estimate.
pub const LETTERS: Mat = mat("wall-letters");
const BROWN: &str = "#7b5846";
const PALE: &str = "#d0c0ab";
/// Length of the print in stripe widths.
const RUN: f64 = 7.8;

fn letters(c: &Pen, w: f64, h: f64) {
    c.clear_rect(0., 0., w, h);
    c.set_text_align(Align::Left);
    c.set_text_baseline(Baseline::Alphabetic);
    let put = |t: &str, x: f64, base: f64, width: f64, tall: f64, color: &str| {
        c.set_font(Font::new(station_font(false, t), 700, 100.));
        let m = c.measure_text(t);
        let (up, down) = (js::or(m.actual_bounding_box_ascent, 74.), m.actual_bounding_box_descent);
        c.save();
        c.translate(x, base);
        c.scale(width / js::or(m.width, 400.), tall / (up + down));
        c.set_fill_style(css(color));
        c.fill_text(t, 0., -down, None);
        c.restore();
    };
    put("고속버스터미널", 6., h * 0.48, w * 0.93, h * 0.42, BROWN);
    put("BUS", w * 0.12, h * 0.95, w * 0.25, h * 0.4, PALE);
    put("TERMINAL", w * 0.45, h * 0.95, w * 0.54, h * 0.4, PALE);
}
struct Installed;
fn letter_material(kit: &Surfaces) {
    kit.memo.peek(|| {
        // `quad` counts U and V in lengths of the print.
        let mut map = canvas_map(1024., 256., letters).repeating();
        map.repeat = v2(1., RUN / 2.);
        kit.set("wall-letters", Material { map: Some(Arc::new(map)), alpha_test: 0.5, roughness: 0.6, ..Material::standard() });
        Installed
    });
}

/// `d` and `y` are a point on the joint between the two stripes, the middle of
/// the print. `rise` is the slope of the stripes along the line and `stripe`
/// their width across. `out` points from the wall to the reader.
#[allow(clippy::too_many_arguments)]
pub fn wall_letters(b: &Batch, d: f64, x: f64, y: f64, rise: f64, stripe: f64, out: f64, color: Color) {
    letter_material(&b.kit);
    let o = b.coord(d, x, y);
    let (east, front) = (b.coord(d + 1., x, y) - o, b.coord(d, x + out, y) - o);
    // The reader's right hand, as a direction along the line.
    let right = js::or(js::sign(v3(0., 1., 0.).cross(front).dot(east)), 1.);
    let slope = rise * right;
    let n = js::hypot(&[1., slope]);
    let (u, v) = ([right / n, slope / n], [-right * slope / n, 1. / n]);
    let at = |p: f64, q: f64| b.coord(d + u[0] * p + v[0] * q, x, y + u[1] * p + v[1] * q);
    let l = RUN * stripe / 2.;
    b.quad(LETTERS, at(-l, -stripe), at(l, -stripe), at(l, stripe), at(-l, stripe), color, RUN * stripe);
}
