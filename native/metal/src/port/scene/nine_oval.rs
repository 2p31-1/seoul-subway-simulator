//! src/scene/nine-oval.ts
//!
//! Seokchon Gobun (932), photo 18803: an oval well in the ceiling around the
//! middle column, with a panelled drum and a plain shallow crown. The size is
//! an estimate from the photograph.
use super::geometry::{Batch, PI};
use crate::geom::Color;
use crate::js;
use crate::material::Mat;

const LONG: f64 = 6.;
const WIDE: f64 = 2.9;
const STEPS: usize = 18;

/// Half width of the oval t metres from its centre, zero outside it.
pub fn oval_at(t: f64, inset: f64) -> f64 {
    let (l, w) = (LONG - inset, WIDE - inset);
    if js::abs(t) < l { w * (1. - js::pow(t / l, 2.)).sqrt() } else { 0. }
}

/// Draws the ceiling around and inside the oval. The spans returned keep
/// their ordinary flat ceiling.
#[allow(clippy::too_many_arguments)]
pub fn oval_ceiling(b: &Batch, mid: f64, left: f64, right: f64, roof: f64, slab: f64, color: Color, a: f64, z: f64) -> [[f64; 2]; 2] {
    let c = (left + right) / 2.;
    let top = slab - 0.06;
    let at = |i: usize, k: f64| {
        let e = PI * (1. - i as f64 / STEPS as f64);
        [mid + k * LONG * js::cos(e), k * WIDE * js::sin(e)]
    };
    let p = |d: f64, x: f64, y: f64| b.coord(d, x, y);
    for i in 0..STEPS {
        let ([d, w], [e, v]) = (at(i, 1.), at(i + 1, 1.));
        let ([g, q], [h, r]) = (at(i, 0.86), at(i + 1, 0.86));
        for s in [-1., 1.] {
            let edge = if s < 0. { left } else { right };
            b.quad(Mat::LIGHT, p(d, edge, roof), p(e, edge, roof), p(e, c + s * v, roof), p(d, c + s * w, roof), color, 1.);
            // Drum in alternating panels, then the crown.
            let panel = if i % 2 == 1 { 0xb4b5b5 } else { 0xaaabac };
            b.quad(
                Mat::LIGHT,
                p(d, c + s * w, roof),
                p(e, c + s * v, roof),
                p(e, c + s * v, top - 0.12),
                p(d, c + s * w, top - 0.12),
                panel,
                1.,
            );
            b.quad(
                Mat::LIGHT,
                p(d, c + s * w, top - 0.12),
                p(e, c + s * v, top - 0.12),
                p(h, c + s * r, top),
                p(g, c + s * q, top),
                0x9a9b9b,
                1.,
            );
            b.quad(Mat::LIGHT, p(g, c + s * q, top), p(h, c + s * r, top), p(h, c, top), p(g, c, top), 0x8d8e8e, 1.);
        }
    }
    [[a, mid - LONG], [mid + LONG, z]]
}
