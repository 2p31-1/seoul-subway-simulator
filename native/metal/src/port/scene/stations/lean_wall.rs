//! `src/scene/stations/lean-wall.ts`.
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

// Walls stand upright at most stations. Those of Seongnam on Line 7 lean
// away from the platform and curve back under a line of light at the ceiling.
// The lean is measured from a photograph, see docs/seoul-platform-form.md.
/// How far the wall stands behind its nominal line at its widest.
pub const LEAN_DEPTH: f64 = 0.42;
pub struct LeanWall {
    pub a: f64,
    pub z: f64,
    pub x: f64,
    pub sign: f64,
    pub f: f64,
    pub ceiling: f64,
    pub y: f64,
    pub key: Mat,
    pub tile: f64,
    pub color: u32,
    pub dado: Option<u32>,
    /// Opening in the ceiling over the stairs.
    pub well: Option<[f64; 2]>,
}
const FOOT: f64 = 0.28;
/// Offset from the nominal line towards the platform at a height above it.
pub fn lean_at(h: f64) -> f64 {
    FOOT - (FOOT + LEAN_DEPTH) * js::min(1., h / 2.3)
}
pub fn lean_wall(b: &Batch, w: &LeanWall) {
    let &LeanWall { a, z, x, sign, f, ceiling, y, key, tile, color: tone, dado, .. } = w;
    let h = ceiling - f;
    let at = |q: f64, h: f64, k: f64| P3(x + sign * q, f + h, k);
    let lower = [at(lean_at(-0.12), -0.12, 0.5), at(lean_at(0.9), 0.9, 0.78), at(lean_at(1.6), 1.6, 1.), at(-LEAN_DEPTH, 2.3, 1.12)];
    let bent = [&lower[..], &[at(-0.4, h - 0.62, 1.16), at(-0.27, h - 0.34, 1.2), at(-0.02, h - 0.12, 1.24), at(0.26, h, 1.28)]].concat();
    let upright = [&lower[..], &[at(-LEAN_DEPTH, y - f, 0.8)]].concat();
    let open = w.well.filter(|well| well[1] > a && well[0] < z);
    let parts = match open {
        Some([lo, hi]) => vec![(a, lo, &bent), (lo, hi, &upright), (hi, z, &bent)],
        None => vec![(a, z, &bent)],
    };
    for (u, v, profile) in parts {
        b.sweep(key, u, v, profile, tone, tile, 3.2);
    }
    // Joints of the tall panels, bent with the wall.
    let lift = |p: &[ProfilePoint]| -> Vec<ProfilePoint> { p.iter().map(|p| P(p[0] + sign * 0.006, p[1])).collect() };
    let dark = *crate::geom::color(tone).multiply_scalar(0.42);
    for d in js::upto(js::ceil(a / 1.8) * 1.8, z, 1.8) {
        let straight = open.is_some_and(|[lo, hi]| d > lo && d < hi);
        b.sweep(Mat::BASE, d - 0.008, d + 0.008, &lift(if straight { &upright } else { &bent }), dark, 1., 3.2);
    }
    b.sweep(Mat::BASE, a, z, &lift(&[at(lean_at(1.72), 1.72, 1.), at(lean_at(1.735), 1.735, 1.)]), dark, 1., 3.2);
    if let Some(dado) = dado {
        let line = [P3(x + sign * (lean_at(0.1) + 0.012), f + 0.1, 0.75), P3(x + sign * (lean_at(0.85) + 0.012), f + 0.85, 0.9)];
        b.sweep(mat("wall-panel"), a, z, &line, dado, tile, 3.2);
    }
    b.sweep(Mat::BASE, a, z, &[P(x + sign * (FOOT + 0.02), f), P(x + sign * (lean_at(0.12) + 0.02), f + 0.12)], 0x2a2829, 1., 3.2);
    // The lamp lies in the slot between the wall and the ceiling.
    for [u, v] in open.map_or(vec![[a, z]], |[lo, hi]| vec![[a, lo], [hi, z]]) {
        b.sweep(Mat::LAMP, u, v, &[P(x + sign * 0.27, ceiling - 0.025), P(x + sign * 0.36, ceiling - 0.025)], 0xf0f4ff, 1., 4.2);
    }
}
