//! Sheets and paint on a floor. They have no thickness: a box of a few millimetres shows its
//! sides beside a camera near the floor and reads as a lath.
use crate::geom::{Color, Shade};
use crate::material::Mat;
use crate::js;
use crate::scene::geometry::{Batch, HALF, PI};

/// Over a platform whose courses of stone are laid up to 8 mm proud of the paving.
pub const SHEET: f64 = 0.0095;
/// What is printed on such a sheet.
pub const PRINT: f64 = 0.0015;

/// A level strip: `w` wide and `l` long, turned like a `box_r` of the same measures.
#[allow(clippy::too_many_arguments)]
pub fn strip<'a>(b: &Batch, key: Mat, d: f64, x: f64, y: f64, w: f64, l: f64, turn: f64, color: impl Into<Shade<'a>>) {
    b.face(key, d, x, y, w, l, turn, color, -HALF);
}
/// A line of paint from `[d, x]` to `[d, x]`, with square ends that run a fifth of the width on.
pub fn line<'a>(b: &Batch, key: Mat, [d, x]: [f64; 2], [e, u]: [f64; 2], y: f64, wide: f64, color: impl Into<Shade<'a>>) {
    let long = js::hypot(&[e - d, u - x]);
    if long < 0.001 {
        return;
    }
    let (p, q) = ((e - d) / long, (u - x) / long);
    let (more, half) = (wide * 0.2, wide / 2.);
    let at = |t: f64, o: f64| b.coord(d + p * t - q * o, x + q * t + p * o, y);
    b.floor_quad(key, [at(-more, -half), at(long + more, -half), at(long + more, half), at(-more, half)], color, 1.);
}
/// A round sheet.
pub fn disc<'a>(b: &Batch, key: Mat, [d, x]: [f64; 2], y: f64, r: f64, color: impl Into<Shade<'a>>) {
    let color = Color::of(color);
    let p = |i: usize| {
        let turn = PI * i as f64 / 8.;
        b.coord(d + js::cos(turn) * r, x + js::sin(turn) * r, y)
    };
    for i in 0..7 {
        b.floor_quad(key, [p(i), p(i + 1), p(14 - i), p(15 - i)], color, 1.);
    }
}
