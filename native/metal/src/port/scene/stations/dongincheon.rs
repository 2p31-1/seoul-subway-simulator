//! src/scene/stations/dongincheon.ts
//!
//! Dongincheon is reached from below, but a glazed truss bridge (#24547, #28210)
//! crosses both islands and a former department store with the station's name
//! stands on the south square (#18848). Plans follow two OSM footprints, the
//! first of them mapped one level up. Heights are estimates, read off against
//! the doors, the canopies and the cars in the photographs.
//! `u` runs away from Seoul, `x` from the middle of the four tracks to the right of a train to Incheon.
use crate::course::Platform;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::{Batch, HALF, WHITE};
use crate::scene::way::gap_at;

pub const BRIDGE: Bridge = Bridge { from: -5.9, to: 0.3, left: -25.1, right: 13.4, soffit: 6.9, top: 11.1 };
pub struct Bridge {
    pub from: f64,
    pub to: f64,
    left: f64,
    right: f64,
    pub soffit: f64,
    top: f64,
}
/// Middle of the lift tower. It ends on the canopy: its foot was not seen.
const LIFT: [f64; 2] = [1.9, -6.75];
const STEEL: u32 = 0x3f78ad;
const PANE: u32 = 0x7fb7ae;
const SHADE: u32 = 0x5b6f78;
const LOW: f64 = -2.4;
pub fn draw_dongincheon(b: &Batch, st: &Platform, name: Option<Mat>) {
    let c = &*b.course;
    let k = c.dir;
    let d = |u: f64| st.d + k * u;
    let at = |u: f64, x: f64| gap_at(c, d(u)) / 2. + k * x;
    let p = |u: f64, x: f64, y: f64| b.coord(d(u), at(u, x), y);
    let block = |key: Mat, u: f64, x: f64, y: f64, l: f64, w: f64, h: f64, color: u32| b.box_(key, d(u), at(u, x), y, w, h, l, color);
    let rod = |q: [f64; 3], r: [f64; 3], size: f64| b.rod(Mat::PAINT, p(q[0], q[1], q[2]), p(r[0], r[1], r[2]), size, STEEL, size * 1.6);
    let Bridge { from, to, left, right, soffit, top } = BRIDGE;
    let wide = right - left;
    let mid = (left + right) / 2.;
    let deep = to - from;
    let half = (from + to) / 2.;
    // Deck, roof and the panes between the trusses.
    block(Mat::CEMENT, half, mid, soffit + 0.2, deep - 0.2, wide, 0.4, 0x8d9391);
    block(Mat::BASE, half, mid, top + 0.1, deep + 0.5, wide + 0.5, 0.2, SHADE);
    let n = 7.;
    let bay = wide / n;
    for u in [from, to] {
        block(Mat::GLASS, u, mid, (soffit + top) / 2. + 0.2, 0.04, wide, top - soffit - 0.5, PANE);
        for y in [soffit + 0.2, top - 0.15] {
            block(Mat::PAINT, u, mid, y, 0.3, wide, 0.36, STEEL);
        }
        for i in js::range(0., n) {
            let l = left + i * bay;
            rod([u, l, soffit + 0.3], [u, l + bay / 2., top - 0.2], 0.12);
            rod([u, l + bay / 2., top - 0.2], [u, l + bay, soffit + 0.3], 0.12);
        }
        for x in [left, right] {
            block(Mat::PAINT, u, x, (soffit + top) / 2., 0.3, 0.3, top - soffit, STEEL);
        }
    }
    for x in [left, right] {
        block(Mat::GLASS, half, x, (soffit + top) / 2. + 0.2, deep - 0.3, 0.04, top - soffit - 0.5, PANE);
    }
    // Legs stand on both islands, seen above the canopies.
    for x in [-6.75, 6.75] {
        for u in [from + 0.5, to - 0.5] {
            block(Mat::PAINT, u, x, (4.9 + soffit) / 2., 0.36, 0.36, soffit - 4.9, STEEL);
        }
    }
    // Lift tower: glass in a blue grid.
    let [u, x] = LIFT;
    let head = top + 0.9;
    let w = 2.7;
    block(Mat::GLASS, u, x, (4.9 + head) / 2., w - 0.1, w - 0.1, head - 4.9, PANE);
    for s in [-1., 1.] {
        for t in [-1., 1.] {
            block(Mat::PAINT, u + s * w / 2., x + t * w / 2., (4.9 + head) / 2., 0.16, 0.16, head - 4.9, STEEL);
        }
    }
    for y in js::through(4.9, head + 0.01, (head - 4.9) / 5.) {
        block(Mat::PAINT, u, x, y, w + 0.12, w + 0.12, 0.09, STEEL);
    }
    // Glazed lobby at the south end, one level up on round columns.
    for [u0, u1, x0, x1] in [[0.5, 38.1, -25.1, -16.4], [10.4, 38.1, -34.5, -25.1]] {
        let m = (u0 + u1) / 2.;
        let q = (x0 + x1) / 2.;
        block(Mat::CEMENT, m, q, soffit + 0.2, u1 - u0, x1 - x0, 0.4, 0x8d9391);
        block(Mat::BASE, m, q, top + 0.1, u1 - u0 + 0.4, x1 - x0 + 0.4, 0.2, SHADE);
        for i in js::range_to(0., 3.) {
            b.pole(
                Mat::CEMENT,
                d(u0 + 1. + (u1 - u0 - 2.) * i / 3.),
                at(u0 + 1. + (u1 - u0 - 2.) * i / 3., q),
                (LOW + soffit) / 2.,
                0.4,
                soffit - LOW,
                0xbab7b0,
            );
        }
    }
    let wall = |q: [f64; 2], r: [f64; 2]| {
        let length = js::hypot(&[r[0] - q[0], r[1] - q[1]]);
        let m = js::max(1., js::round(length / 2.4));
        let y0 = soffit + 0.4;
        b.quad(Mat::GLASS, p(q[0], q[1], y0), p(r[0], r[1], y0), p(r[0], r[1], top), p(q[0], q[1], top), PANE, 1.);
        for i in js::range_to(0., m) {
            block(Mat::PAINT, q[0] + (r[0] - q[0]) * i / m, q[1] + (r[1] - q[1]) * i / m, (y0 + top) / 2., 0.1, 0.1, top - y0, STEEL);
        }
        for y in [y0 + 1.1, top - 0.9] {
            rod([q[0], q[1], y], [r[0], r[1], y], 0.04);
        }
    };
    let plan = [[0.5, -16.4], [38.1, -16.4], [38.1, -34.5], [10.4, -34.5], [10.4, -25.1], [0.5, -25.1]];
    for pair in plan.windows(2) {
        wall(pair[0], pair[1]);
    }
    // The store: a tall rear block, the lower front with an orange corner, and
    // the glazed entrance under a lens-shaped roof.
    let cream = 0xe0c48c;
    let orange = 0xcf9250;
    let grey = 0xb9bab6;
    let solid = |u0: f64, u1: f64, x0: f64, x1: f64, y0: f64, y1: f64, color: u32| {
        block(mat("front-panel"), (u0 + u1) / 2., (x0 + x1) / 2., (y0 + y1) / 2., u1 - u0, x1 - x0, y1 - y0, color)
    };
    solid(64.4, 146., -44.4, -14.2, LOW + 4.2, LOW + 25.5, cream);
    solid(64.8, 145.6, -44., -14.6, LOW, LOW + 4.2, 0x8f9190);
    solid(74.4, 107., -61.8, -44.4, LOW + 4.2, LOW + 22.4, cream);
    solid(75., 107., -61., -44.4, LOW, LOW + 4.2, 0x7c8083);
    solid(107., 124.2, -62.6, -44.4, LOW + 3.6, LOW + 22.8, orange);
    solid(107.4, 123.8, -62.1, -44.4, LOW, LOW + 3.6, 0xa9743f);
    // Projecting ledge over the ground floor, and the screened plant room.
    block(Mat::BASE, 99.3, -62.2, LOW + 4.1, 50., 1.3, 0.35, orange);
    solid(125., 141., -40., -28., LOW + 25.5, LOW + 31., grey);
    block(Mat::STEEL, 133., -40.06, LOW + 28.4, 11.6, 0.06, 3.9, 0x3b4044);
    for i in js::range_to(0., 6.) {
        block(Mat::BASE, 127.2 + i * 11.6 / 6., -40.14, LOW + 28.4, 0.12, 0.1, 3.9, 0xc9cbc8);
    }
    solid(124.6, 145.4, -56., -44.4, LOW, LOW + 12.2, 0xc9c4b8);
    block(Mat::STEEL, 135., -56.06, LOW + 8.1, 16.4, 0.06, 6.6, 0x6f9d98);
    for i in js::range_to(0., 8.) {
        block(Mat::BASE, 126.8 + i * 16.4 / 8., -56.12, LOW + 8.1, 0.09, 0.08, 6.6, 0xc9d2cf);
    }
    for j in js::range_to(0., 3.) {
        block(Mat::BASE, 135., -56.12, LOW + 4.8 + j * 2.2, 16.4, 0.08, 0.09, 0xc9d2cf);
    }
    block(Mat::STEEL, 135., -56.06, LOW + 1.9, 12., 0.06, 3.2, 0x2f3b40);
    // Both edges of the roof curve, the upper more than the lower.
    let m = 12.;
    let span = 23.6;
    let at0 = 135.;
    let edge = |i: f64, h: f64| LOW + 12.2 + h * (1. - js::pow((i / m * 2. - 1.), 2.));
    for i in js::range(0., m) {
        let a = at0 - span / 2. + span * i / m;
        let z = a + span / m;
        let hi = |j: f64| edge(j, 4.);
        let lo = |j: f64| edge(j, -0.5);
        for q in [-57.6, -44.2] {
            b.quad(Mat::BASE, p(a, q, lo(i)), p(z, q, lo(i + 1.)), p(z, q, hi(i + 1.)), p(a, q, hi(i)), SHADE, 1.);
        }
        b.quad(Mat::BASE, p(a, -57.6, hi(i)), p(z, -57.6, hi(i + 1.)), p(z, -44.2, hi(i + 1.)), p(a, -44.2, hi(i)), 0x7d868a, 1.);
        b.quad(Mat::BASE, p(a, -57.6, lo(i)), p(z, -57.6, lo(i + 1.)), p(z, -44.2, lo(i + 1.)), p(a, -44.2, lo(i)), 0x6b7378, 1.);
    }
    let Some(name) = name else { return };
    for [u, x, y, w] in [[135., -57.7, LOW + 12.6, 4.8], [91., -45.5, LOW + 26.6, 4.]] {
        block(Mat::PAINT, u, x, y, w + 0.2, 0.3, w * 0.375 + 0.2, 0xc9cdcd);
        b.face(name, d(u), at(u, x - 0.18), y, w, w * 0.375, -k * HALF, WHITE, 0.);
    }
}
