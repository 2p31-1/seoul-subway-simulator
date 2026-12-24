//! src/scene/nine-oval.ts
//!
//! Seokchon Gobun (932), photo 18803: an oval well in the ceiling around the
//! middle column, with a panelled drum and a plain shallow crown. The size is
//! an estimate from the photograph.
use super::geometry::{Batch, PI};
use crate::geom::{Color, color};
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

/// Where the wells of Songpa Naru lie, as distances from the middle of the station.
pub const COVE_SPAN: [f64; 2] = [3.4, 12.4];
pub const COVE_HALF: f64 = 1.95;
pub fn cove_at(t: f64) -> bool {
    js::abs(t) > COVE_SPAN[0] && js::abs(t) < COVE_SPAN[1]
}

const LIP: f64 = 0.16;
/// Height of the vault x metres from its crown line.
pub fn cove_top(x: f64, roof: f64, slab: f64) -> f64 {
    let foot = roof + 0.2;
    let crown = js::min(slab - 0.08, roof + 0.62);
    foot + (crown - foot) * (1. - js::pow(x / (COVE_HALF + LIP), 2.))
}

/// Songpa Naru (934), photos 494 and 32310: a long well before each pair of
/// flights, with a shallow vault lit from behind its rim. The sizes are
/// estimates. The spans returned keep their ordinary flat ceiling.
pub fn cove_ceiling(b: &Batch, mid: f64, centre: f64, roof: f64, slab: f64, a: f64, z: f64) -> [[f64; 2]; 3] {
    const N: f64 = 16.;
    // The light behind the rim fades smoothly towards the crown.
    let glow = |i: f64| {
        let u = js::min(i, N - 1. - i) / (N / 2. - 1.);
        *color(0xfbf8ee).lerp(color(0xb3b0a9), u * u * (3. - 2. * u))
    };
    let at = |i: f64| {
        let x = (-1. + 2. * i / N) * (COVE_HALF + LIP);
        [centre + x, cove_top(x, roof, slab)]
    };
    for e in [-1., 1.] {
        let (v, w) = (mid + e * COVE_SPAN[0], mid + e * COVE_SPAN[1]);
        let (p, q) = (js::min(v, w), js::max(v, w));
        for i in js::range(0., N) {
            let ([x, y], [r, h]) = (at(i), at(i + 1.));
            let vault = [b.coord(p - LIP, x, y), b.coord(q + LIP, x, y), b.coord(q + LIP, r, h), b.coord(p - LIP, r, h)];
            b.quad(Mat::STRIP, vault[0], vault[1], vault[2], vault[3], glow(i), 1.);
            for d in [p - LIP, q + LIP] {
                b.quad(Mat::STRIP, b.coord(d, x, roof), b.coord(d, r, roof), b.coord(d, r, h), b.coord(d, x, y), 0xfbf8ee, 1.);
            }
        }
        // White rim, a little below the ceiling and open above for the light.
        for o in [-1., 1.] {
            b.box_(Mat::LIGHT, (p + q) / 2., centre + o * (COVE_HALF + 0.03), roof + 0.03, 0.06, 0.1, q - p + 0.12, 0xd9d7d0);
        }
        for d in [p - 0.03, q + 0.03] {
            b.box_(Mat::LIGHT, d, centre, roof + 0.03, 2. * COVE_HALF, 0.1, 0.06, 0xd9d7d0);
        }
        for i in [1., 2., 3.] {
            for j in js::range(0., N) {
                let d = p + (q - p) * i / 4.;
                let ([x, y], [r, h]) = (at(j), at(j + 1.));
                b.quad(
                    Mat::LIGHT,
                    b.coord(d - 0.008, x, y - 0.004),
                    b.coord(d + 0.008, x, y - 0.004),
                    b.coord(d + 0.008, r, h - 0.004),
                    b.coord(d - 0.008, r, h - 0.004),
                    0x9b9992,
                    1.,
                );
            }
        }
    }
    let [u, v] = COVE_SPAN;
    [[a, mid - v], [mid - u, mid + u], [mid + v, z]]
}

/// Songpa Naru, photo 494: square piers in pale panels stand on both sides of
/// the flights, carry the glass band with the exit board and run on as walls
/// beside the steps. `mouth` is the foot of the flights and `dir` the way they
/// rise. The sizes are read from the photograph.
#[allow(clippy::too_many_arguments)]
pub fn stair_piers(b: &Batch, mouth: f64, dir: f64, x: f64, span: f64, f: f64, roof: f64, color: Color) {
    const JOINT: u32 = 0x65686c;
    let h = roof - f;
    let wall = |from: f64, to: f64, q: f64, w: f64| {
        let d = mouth + dir * (from + to) / 2.;
        let l = to - from;
        b.box_(Mat::PAINT, d, q, f + h / 2., w, h, l, color);
        for y in [0.55, 1.15, 1.95, 2.75].into_iter().filter(|&y| y < h - 0.1) {
            b.box_(Mat::BASE, d, q, f + y, w + 0.008, 0.014, l + 0.008, JOINT);
        }
        b.box_(Mat::BASE, d, q, f + 0.05, w + 0.014, 0.1, l + 0.014, 0x3b3d3f);
    };
    for o in [-1., 1.] {
        let q = x + o * (span / 2. + 0.13);
        wall(-1.15, -0.35, q + o * 0.3, 0.6);
        wall(-0.35, 2.6, q + o * 0.24, 0.48);
        wall(2.6, 6.08, q + o * 0.12, 0.24);
        for t in [0.4, 1.15, 1.9] {
            b.box_(Mat::BASE, mouth + dir * t, q + o * 0.24, f + h / 2., 0.488, h, 0.012, JOINT);
        }
        for t in [3.4, 4.2, 5.] {
            b.box_(Mat::BASE, mouth + dir * t, q + o * 0.12, f + h / 2., 0.248, h, 0.012, JOINT);
        }
    }
    // Glass over the board, in a thin steel frame.
    let d = mouth - dir * 0.9;
    let low = f + 2.36;
    let w = span + 0.26;
    b.box_(Mat::GLASS, d, x, (low + roof) / 2., w, roof - low, 0.03, 0x59605f);
    b.box_(Mat::STEEL, d, x, low - 0.02, w, 0.05, 0.09, 0xb4b8ba);
    for u in [-0.25, 0., 0.25] {
        b.box_(Mat::STEEL, d, x + u * w, (low + roof) / 2., 0.03, roof - low, 0.05, 0xb4b8ba);
    }
}
