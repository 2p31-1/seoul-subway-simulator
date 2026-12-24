//! src/scene/stations/cheonmasan.ts
//!
//! Cheonmasan platforms (636, 3644, 4608, 32190, 33729): a white panelled wall
//! with bays of tall windows, a flat panelled ceiling and round pipes between
//! them. The bay spacing and all dimensions are estimates in metres.
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, P, Sweep};

const BAY: f64 = 24.6;
const LONG: f64 = 7.2;
const SKEW: f64 = 1.1;
const SILL: f64 = 1.12;
/// Window bays between a and z, clear of the stairs.
pub fn window_bays(a: f64, z: f64, middle: f64, access: f64) -> Vec<[f64; 2]> {
    let mut out = vec![];
    for k in js::range(js::ceil((a + LONG - middle) / BAY - 0.5), f64::INFINITY) {
        if middle + (k + 0.5) * BAY >= z - LONG {
            break;
        }
        let d = middle + (k + 0.5) * BAY;
        if js::abs(d - access) > 13. {
            out.push([d - LONG / 2., d + LONG / 2.]);
        }
    }
    out
}
/// The wall at `x`. `s` points away from the platform.
pub fn cheonmasan_wall(b: &Batch, a: f64, z: f64, x: f64, s: f64, f: f64, roof: f64, color: u32, bays: &[[f64; 2]]) {
    let inner = x - s * 0.136;
    let low = f + SILL;
    let joint = 0x85898c;
    b.sweep(Mat::BASE, a, z, &[P(x, -1.3), P(x, low), P(inner, low), P(inner, f)], color, 1., 3.2);
    b.sweep(Mat::BASE, a, z, &[P(inner - s * 0.012, f + 0.13), P(inner - s * 0.012, f + 0.004)], 0x77736f, 1., 3.2);
    let edges: Vec<f64> = [a].into_iter().chain(bays.iter().flatten().copied()).chain([z]).collect();
    for edge in edges.chunks(2) {
        let (u, v) = (edge[0], edge[1]);
        b.sweep(Mat::BASE, u, v, &[P(x, low), P(x, roof), P(inner, roof), P(inner, low)], color, 1., 3.2);
        for y in js::upto(f + 1.47, roof, 0.67) {
            b.sweep(Mat::STEEL, u, v, &[P(inner - s * 0.008, y), P(inner - s * 0.008, y + 0.016)], joint, 1., 3.2);
        }
    }
    for y in [0.13, 0.8] {
        b.sweep(Mat::STEEL, a, z, &[P(inner - s * 0.008, f + y), P(inner - s * 0.008, f + y + 0.016)], joint, 1., 3.2);
    }
    for d in js::upto(a, z, 1.48) {
        let open = bays.iter().any(|[u, v]| d > u - 0.02 && d < v + 0.02);
        let top = if open { low } else { roof };
        b.box_(Mat::STEEL, d, inner, (top + f) / 2., 0.022, top - f, 0.016, joint);
    }
    let m = (x + inner) / 2.;
    for &[u, v] in bays {
        b.sweep(Mat::GLASS, u, v, &[P(m, low), P(m, roof)], 0x8fb7ac, 1., 3.2);
        b.sweep(Mat::PAINT, u, v, &[P(inner - s * 0.02, low - 0.03), P(inner - s * 0.02, low + 0.05), P(x, low + 0.05)], 0xd9dcda, 1., 3.2);
        // The first pane leans; the white panel beside it fills the triangle.
        let p = |d: f64, y: f64| b.coord(d, inner, y);
        b.quad(Mat::BASE, p(u, low), p(u + SKEW, low), p(u, roof), p(u, roof), color, 1.);
        b.rod(Mat::PAINT, p(u + SKEW, low), p(u, roof), 0.09, 0xd9dcda, 0.);
        for j in js::range_to(1., 4.) {
            b.box_(Mat::PAINT, u + SKEW + (v - u - SKEW) * j / 4. - 0.05, m, (low + roof) / 2., 0.15, roof - low, 0.09, 0xd9dcda);
        }
    }
}
/// Flat white panels under the canopy, a little higher over the track.
pub fn cheonmasan_ceiling(b: &Batch, a: f64, z: f64, left: f64, right: f64, roof: f64, color: u32, origin: f64) {
    let line = [P(right, roof - 0.012), P(left, roof - 0.012)];
    b.sweep_with(Mat::BASE, a, z, &line, color, 1., 3.2, Sweep { lum: Some(&|_, _, _| 2.1), ..Default::default() });
    let n = js::round((right - left) / 1.15);
    let joint = 0x7c8084;
    for j in js::range(1., n) {
        let x = left + (right - left) * j / n;
        b.sweep(Mat::BASE, a, z, &[P(x + 0.011, roof - 0.018), P(x - 0.011, roof - 0.018)], joint, 1., 3.2);
    }
    for k in js::range(js::ceil((a - origin) / 2.4), f64::INFINITY) {
        if origin + k * 2.4 >= z {
            break;
        }
        let d = origin + k * 2.4;
        if d > a + 0.02 && d < z - 0.02 {
            b.sweep(Mat::BASE, d - 0.011, d + 0.011, &[P(right, roof - 0.018), P(left, roof - 0.018)], joint, 1., 3.2);
        }
    }
}
/// One pipe from the wall up to the ceiling with a plate at each end.
pub fn cheonmasan_brace(b: &Batch, d: f64, x: f64, s: f64, h: f64) {
    let wall = x - s * 0.16;
    let out = x - s * 1.36;
    let low = h - 1.36;
    b.rod(Mat::PAINT, b.coord(d, wall, low), b.coord(d, out, h - 0.05), 0.13, 0xd4d8da, 0.);
    b.box_(Mat::STEEL, d, wall, low - 0.02, 0.05, 0.5, 0.34, 0xc3c8ca);
    b.box_(Mat::STEEL, d, out, h - 0.04, 0.46, 0.04, 0.34, 0xc3c8ca);
}
