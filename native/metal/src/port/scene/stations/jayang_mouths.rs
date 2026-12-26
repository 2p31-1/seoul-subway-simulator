//! Street ends of the covered stairs of Jayang. Exit 1 has a broad gable of
//! pale green sheets over a dark name board, three flights behind it and
//! granite stubs in front (23827, 23805, 23860). The hoods of the other stairs
//! begin with the same board (20824, 23811). Sizes are estimates against the
//! people on the photographs.
use super::lot::door_board;
use crate::canvas::{Align, Baseline, Font, canvas_map, css};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, Surfaces, mat};
use crate::scene::geometry::Batch;
use crate::scene::korean_signs::station_font;
use crate::scene::painted::painted;

/// The axes of one staircase: `l` runs up the stairs, `q` across them.
pub struct Stair<'a> {
    /// `(l, q, y)`
    pub at: &'a dyn Fn(f64, f64, f64) -> Vector3,
    /// `(mat, l, q, y, width, height, length, color)`
    pub block: &'a dyn Fn(Mat, f64, f64, f64, f64, f64, f64, u32),
    /// `(mat, l, q, y, width, height)`, towards somebody who comes up.
    pub board: &'a dyn Fn(Mat, f64, f64, f64, f64, f64),
    pub width: f64,
}
const SHEET: u32 = 0x9fbfb3;
const PIPE: u32 = 0x74aeab;
const LINTEL: u32 = 0x4b4744;

fn name_board(b: &Batch, exit: &str) -> Mat {
    door_board(b, "자양", "Jayang", exit, "#747f28")
}
/// The word on the granite stub, one letter below the other.
pub(crate) fn stub_word(kit: &Surfaces) -> Mat {
    let name = "Jayang stub";
    let key = mat(name);
    if !kit.has(key) {
        let map = canvas_map(96., 288., |c, w, h| {
            c.set_fill_style(css("#c6c2b8"));
            c.fill_rect(0., 0., w, h);
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            c.set_fill_style(css("#2c2b2a"));
            for (i, t) in ["지", "하", "철", "입", "구"].into_iter().enumerate() {
                c.set_font(Font::new(station_font(false, t), 700, 46.));
                c.fill_text(t, w / 2., 38. + 53. * i as f64, Some(60.));
            }
        });
        painted(kit, name, map, 0.92);
    }
    key
}

/// Exit 1 at its lowest step, `y` above the rails.
pub fn broad_mouth(b: &Batch, s: &Stair, y: f64) {
    let (at, block) = (s.at, s.block);
    let half = s.width / 2. + 0.42;
    let (front, deep) = (-0.6, 1.7);
    let crown = |q: f64| y + 3.88 + 1.5 * js::sqrt(js::max(0., 1. - js::pow(q / half, 2.)));
    let n = 14.;
    for i in js::range(0., n) {
        // Closer slices where the curve turns down at both ends.
        let slice = |i: f64| -half * js::cos(js::PI * i / n);
        let (p, q) = (slice(i), slice(i + 1.));
        b.quad(Mat::PAINT, at(front, p, y + 3.5), at(front, q, y + 3.5), at(front, q, crown(q)), at(front, p, crown(p)), SHEET, 1.);
        b.quad(Mat::PAINT, at(front, p, crown(p)), at(front, q, crown(q)), at(deep, q, crown(q)), at(deep, p, crown(p)), 0x8fb0a6, 1.);
        b.rod(Mat::PAINT, at(front, p, crown(p)), at(front, q, crown(q)), 0.05, 0xb7cec4, 0.);
    }
    for i in js::range(1., 7.) {
        let q = half * (i / 3.5 - 1.);
        b.rod(Mat::PAINT, at(front - 0.01, q, y + 3.5), at(front - 0.01, q, crown(q)), 0.018, 0x7f9c92, 0.);
    }
    for q in [-half, half] {
        b.quad(Mat::PAINT, at(front, q, y + 3.5), at(deep, q, y + 3.5), at(deep, q, crown(q)), at(front, q, crown(q)), SHEET, 1.);
    }
    block(Mat::PAINT, front + 0.12, 0., y + 3.3, 2. * half + 0.1, 0.46, 0.34, LINTEL);
    (s.board)(name_board(b, "1"), front - 0.06, 0., y + 3.3, 5.9, 0.393);
    // Dark soffit behind the lintel.
    b.quad(Mat::BASE, at(front, -half, y + 3.5), at(front, half, y + 3.5), at(deep, half, y + 3.5), at(deep, -half, y + 3.5), 0x59605f, 1.);
    for side in [-1., 1.] {
        let q = side * (half - 0.16);
        block(Mat::TILE, 0.75, q, y + 0.55, 0.24, 1.1, 1.9, 0xb7c4bd);
        block(Mat::STEEL, 0.75, q, y + 1.13, 0.3, 0.06, 1.94, 0xa9b0ae);
        for l in [-0.1, 0.36, 0.98, 1.6] {
            b.rod(Mat::PAINT, at(l, q, y + 1.1), at(l, q, y + 3.5), 0.085, PIPE, 0.);
        }
        b.quad(Mat::GLASS, at(0.36, q, y + 1.16), at(1.6, q, y + 1.16), at(1.6, q, y + 3.4), at(0.36, q, y + 3.4), 0x9cc6c4, 1.);
        b.rod(Mat::PAINT, at(0.36, q, y + 2.3), at(1.6, q, y + 2.3), 0.04, PIPE, 0.);
        block(Mat::BASE, -0.42, side * (half + 0.12), y + 0.72, 0.62, 1.5, 0.5, 0xc6c2b8);
        // Posts of the gates in front of the escalators.
        for q in [1.04, 2.45] {
            block(Mat::STEEL, 0.02, side * q, y + 0.5, 0.17, 1., 0.17, 0xb9bcbb);
            block(Mat::RUBBER, -0.068, side * q, y + 0.72, 0.11, 0.34, 0.006, 0x25282a);
        }
    }
    let word = stub_word(&b.kit);
    b.own_sign(word);
    (s.board)(word, -0.68, -half - 0.12, y + 0.86, 0.36, 1.08);
    // Pictograms hang below the lintel over the left flight.
    block(Mat::PAINT, 0.1, -1.5, y + 2.72, 1.2, 0.3, 0.07, 0x2b2c2e);
    for i in js::range(0., 5.) {
        block(Mat::BASE, 0.06, -1.95 + 0.225 * i, y + 2.72, 0.17, 0.17, 0.01, if i < 4. { 0xe9e8e2 } else { 0xe7c23c });
    }
}
/// First arch of a hood, where the stairs come in from the open flight.
pub fn hood_board(b: &Batch, s: &Stair, exit: &str, l: f64, y: f64) {
    let w = s.width * 1.08;
    (s.block)(Mat::PAINT, l - 0.08, 0., y + 3.2, w + 0.12, w / 15. + 0.08, 0.14, LINTEL);
    (s.board)(name_board(b, exit), l - 0.16, 0., y + 3.2, w, w / 15.);
}
