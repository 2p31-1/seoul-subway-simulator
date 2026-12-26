//! src/scene/stations/rear-fences.ts
//!
//! Rear edges of four platforms north of Seoul where photographs show more
//! than the plain rail. Heights are read against the 1.9 m doors of the train
//! and the 2.4 m boards, colours from the same photographs. `x` is the outer
//! edge and `s` points away from the track.
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, P, P3};
use crate::scene::stations::mixed_brick::brick_face;
use crate::scene::stations::platform_backs::bound;
use crate::scene::stations::sun_fence::sun_fence;
use crate::scene::wayside::cross_section;

fn posts(a: f64, z: f64, bay: f64, draw: &dyn Fn(f64, f64)) {
    let n = js::max(1., js::round((z - a) / bay));
    let pitch = (z - a) / n;
    for i in js::range(0., n) {
        draw(a + i * pitch, a + (i + 1.) * pitch);
    }
}
fn kerb(b: &Batch, x: f64, s: f64, a: f64, z: f64, f: f64) {
    b.sweep(Mat::CEMENT, a, z, &[P3(x, -1.3, 0.5), P(x, f + 0.1), P(x - s * 0.2, f + 0.1), P(x - s * 0.2, f)], 0x9b9c98, 2., 3.2);
}
#[allow(clippy::too_many_arguments)]
fn rail(b: &Batch, x: f64, s: f64, a: f64, z: f64, y: f64, h: f64, w: f64, colour: u32) {
    b.sweep(
        Mat::STEEL,
        a,
        z,
        &[P(x, y - h / 2.), P(x - s * w, y - h / 2.), P(x - s * w, y + h / 2.), P(x, y + h / 2.), P(x, y - h / 2.)],
        colour,
        1.,
        3.2,
    );
}
/// An upright flat bar seen from both sides.
fn bar(b: &Batch, d: f64, x: f64, low: f64, high: f64, wide: f64, colour: u32) {
    let w = wide / 2.;
    b.quad(Mat::STEEL, b.coord(d - w, x, low), b.coord(d + w, x, low), b.coord(d + w, x, high), b.coord(d - w, x, high), colour, 1.);
}
/// True when the station has its own rear fence.
pub fn rear_fence(b: &Batch, id: &str, x: f64, s: f64, a: f64, z: f64, f: f64) -> bool {
    if id == "K323" && !WEB_LOOK {
        // It stands beyond the plain rail, which the platform keeps.
        sun_fence(b, x, s, a, z);
        return false;
    }
    if id == "K328" {
        // Yadang (#18935, #19367, #19024): thin steel rails on the platform and a
        // fence of brown pickets between capped posts just outside it.
        let steel = 0xb4b8b8;
        let q = x - s * 0.09;
        kerb(b, x, s, a, z, f);
        for h in [0.42, 0.82, 1.2] {
            rail(b, q + s * 0.02, s, a, z, f + h, 0.035, 0.035, steel);
        }
        posts(a, z, 1.9, &|p: f64, _: f64| b.box_(Mat::STEEL, p + 0.03, q, f + 0.66, 0.04, 1.28, 0.04, steel));
        let q = x + s * 0.95;
        let wood = [0x7a5636, 0x6c4b2f];
        b.sweep(Mat::CEMENT, a, z, &[P(q - s * 0.12, f - 1.3), P(q - s * 0.12, f - 0.28), P(q + s * 0.12, f - 0.28), P(q + s * 0.12, f - 1.3)], 0x9d9a92, 1., 3.2);
        for h in [-0.12, 0.62] {
            rail(b, q + s * 0.03, s, a, z, f + h, 0.08, 0.05, wood[1]);
        }
        posts(a, z, 2., &|p: f64, r: f64| {
            b.box_(Mat::BASE, p + 0.06, q, f + 0.32, 0.12, 1.2, 0.12, wood[1]);
            b.box_(Mat::BASE, p + 0.06, q, f + 0.95, 0.17, 0.06, 0.17, wood[1]);
            for i in 0..13 {
                bar(b, p + 0.12 + (i as f64 + 0.5) * (r - p) / 13., q - s * 0.03, f - 0.24, f + 0.8, 0.105, wood[i % 2]);
            }
        });
        return true;
    }
    if id == "K337" {
        // Imjingang (#2101, #29546): dark brown boards with narrow gaps between
        // taller capped posts, on both platforms.
        let wood = 0x44352d;
        let frame = 0x2d2725;
        let q = x - s * 0.09;
        kerb(b, x, s, a, z, f);
        for h in [0.32, 1.3] {
            rail(b, q + s * 0.03, s, a, z, f + h, 0.07, 0.05, frame);
        }
        posts(a, z, 2., &|p: f64, r: f64| {
            b.box_(Mat::STEEL, p + 0.05, q, f + 0.86, 0.09, 1.56, 0.09, frame);
            b.box_(Mat::STEEL, p + 0.05, q, f + 1.67, 0.13, 0.05, 0.13, frame);
            let n = 12.;
            for i in js::range(0., n) {
                bar(b, p + 0.05 + (i + 0.5) * (r - p) / n, q - s * 0.03, f + 0.18, f + 1.46, 0.11, wood);
            }
        });
        return true;
    }
    if id == "K338" && bound(&b.course, (a + z) / 2., x) == -1. {
        // Dorasan platform 1 (#2102): black iron bars, a lattice of squares in the
        // upper part of every other bay, and pale stakes behind them.
        let iron = 0x24262a;
        let q = x - s * 0.09;
        kerb(b, x, s, a, z, f);
        for h in [0.2, 1.02, 1.42] {
            rail(b, q + s * 0.02, s, a, z, f + h, 0.045, 0.04, iron);
        }
        b.sweep(Mat::BASE, a, z, &[P(x + s * 0.5, -1.3), P(x + s * 0.5, f + 1.12)], 0xb7a284, 1., 3.2);
        posts(a, z, 2., &|p: f64, r: f64| {
            b.box_(Mat::STEEL, p + 0.04, q, f + 0.8, 0.08, 1.42, 0.08, iron);
            let n = 14.;
            let w = (r - p) / n;
            for i in js::range(1., n) {
                bar(b, p + 0.04 + i * w, q, f + 0.2, f + 1.02, 0.022, iron);
            }
            // The lattice: two nested squares joined to the rails.
            let m = (p + r) / 2. + 0.04;
            for [u, h] in [[0.62, 0.13], [0.3, 0.06]] {
                for o in [-1., 1.] {
                    bar(b, m + o * u, q, f + 1.22 - h, f + 1.22 + h, 0.022, iron);
                    b.quad(
                        Mat::STEEL,
                        b.coord(m - u, q, f + 1.21 + o * h),
                        b.coord(m + u, q, f + 1.21 + o * h),
                        b.coord(m + u, q, f + 1.23 + o * h),
                        b.coord(m - u, q, f + 1.23 + o * h),
                        iron,
                        1.,
                    );
                }
            }
            for o in [-0.92, -0.62, -0.3, 0.3, 0.62, 0.92] {
                bar(b, m + o * (r - p) / 2., q, f + 1.02, f + 1.42, 0.022, iron);
            }
            for i in js::range(0., 8.) {
                bar(b, p + (i + 0.5) * (r - p) / 8., x + s * 0.48, f - 0.2, f + 1.2, 0.03, 0x8a7558);
            }
        });
        return true;
    }
    if id == "K316" && bound(&b.course, (a + z) / 2., x) == -1. {
        // Digital Media City platform 4 (#24824): a tall screen of perforated
        // grey sheets in two tiers.
        let frame = 0x9ba3a6;
        let q = x - s * 0.1;
        kerb(b, x, s, a, z, f);
        b.sweep(Mat::GLASS, a, z, &[P(q, f + 0.16), P(q, f + 2.16)], 0x8a9296, 1., 3.2);
        for h in [0.18, 1.16, 2.16] {
            rail(b, q + s * 0.03, s, a, z, f + h, 0.06, 0.06, frame);
        }
        posts(a, z, 1.3, &|p: f64, _: f64| b.box_(Mat::STEEL, p + 0.03, q, f + 1.13, 0.07, 2.1, 0.06, frame));
        return true;
    }
    if id == "K336" {
        // Uncheon (#19318, #33353): clear panes between thin dark posts, broken
        // where the brick station building closes the platform.
        let c = &*b.course;
        let at = cross_section(c, -18392.8, -34849.2, (a + z) / 2.).0;
        let panes = |from: f64, to: f64| {
            if to - from < 1. {
                return;
            }
            let q = x - s * 0.1;
            b.sweep(Mat::GLASS, from, to, &[P(q, f + 0.18), P(q, f + 1.24)], 0xb9cbc9, 1., 3.2);
            posts(from, to, 1.5, &|p: f64, _: f64| b.box_(Mat::STEEL, p + 0.03, q, f + 0.7, 0.05, 1.22, 0.05, 0x55595d));
            rail(b, q + s * 0.02, s, from, to, f + 1.26, 0.035, 0.04, 0x6d7276);
        };
        kerb(b, x, s, a, z, f);
        panes(a, at - 18.);
        panes(at + 18., z);
        uncheon_gates(b, at, x, s, f);
        return true;
    }
    false
}
/// Rear of Uncheon station building (#19318, #31407): a brick wall along the
/// platform and, between its two halves, the room of the ticket gates on the
/// level of the platform. Lengths follow the map, the rest is read off the
/// photographs.
fn uncheon_gates(b: &Batch, at: f64, x: f64, s: f64, f: f64) {
    let dir = b.course.dir;
    let brick = 0xc79d63;
    let top = f + 2.85;
    // `u` runs the same way as in the building, whichever way the train goes.
    let along = |u: f64| at + dir * u;
    let block =
        |key: Mat, u: f64, v: f64, y: f64, w: f64, deep: f64, h: f64, color: u32| b.box_(key, along(u), x + s * v, y, deep, h, w, color);
    for [from, to] in [[-18., -6.], [6.5, 18.]] {
        let u = (from + to) / 2.;
        let w = to - from;
        block(Mat::BASE, u, 0.1, (f + top) / 2. - 0.6, w, 0.24, top - f + 1.2, brick);
        for v in [-0.03, 0.23] {
            brick_face(b, [along(from), along(to)], x + s * v, [f - 0.6, top]);
        }
        block(Mat::BASE, u, 0.1, top + 0.05, w + 0.1, 0.34, 0.1, 0xd8d3c8);
    }
    block(Mat::PAINT, -7.4, -0.05, f + 1.05, 0.95, 0.06, 2.1, 0x43464a);
    // The room: floor, far wall, ceiling and the deep grey edge of its roof.
    let mid = 0.25;
    let w = 12.5;
    let deep = 3.3;
    block(Mat::BASE, mid, deep / 2., f - 0.08, w, deep, 0.16, 0x8f9192);
    if !super::gyeongui_rooms::uncheon(b, at, x, s, f) {
        block(Mat::BASE, mid, deep, f + 1.3, w, 0.12, 2.6, 0xc9cac6);
    }
    block(Mat::BASE, mid, deep / 2., f + 2.66, w, deep, 0.12, 0xb9bab8);
    block(Mat::STEEL, mid, -0.25, f + 2.95, w + 1.4, 0.9, 0.32, 0x8d9296);
    for u in [-5.7, -1.9, 2.3, 6.2] {
        block(Mat::STEEL, u, 0.12, f + 1.35, 0.18, 0.18, 2.7, 0xb4babd);
    }
    // Five gates with blue rims and the wide one at the end.
    for u in [-3.6, -2.55, -1.5, -0.45, 0.6, 2.] {
        block(Mat::STEEL, u, 1.5, f + 0.5, 0.2, 1.5, 1., 0xb4b8ba);
        block(Mat::PAINT, u, 1.5, f + 1.02, 0.24, 1.54, 0.05, 0x2c4a9a);
        block(Mat::PAINT, u, 0.74, f + 0.62, 0.16, 0.03, 0.5, 0x22262b);
    }
    for i in js::range(0., 5.) {
        let u = [-3.075, -2.025, -0.975, 0.075, 1.3][(i) as usize];
        let w = if i == 4. { 1.1 } else { 0.7 };
        block(Mat::PAINT, u, 1.6, f + 0.68, w, 0.05, 0.36, 0x2a2d31);
    }
    // Rail closing the rest of the opening, and two ticket machines.
    for y in [0.35, 1.02] {
        block(Mat::STEEL, 4.2, 0.9, f + y, 4.2, 0.05, 0.05, 0xb9bdbf);
    }
    for u in js::through(2.2, 6.3, 0.51) {
        block(Mat::STEEL, u, 0.9, f + 0.52, 0.035, 0.035, 1., 0xb9bdbf);
    }
    for u in [4., 5.1] {
        block(Mat::PAINT, u, deep - 0.4, f + 0.95, 0.85, 0.6, 1.9, 0x3c4650);
        block(Mat::PAINT, u, deep - 0.72, f + 1.3, 0.55, 0.04, 0.42, 0x9fc4d6);
    }
    // Dark board over the gates with its teal ends.
    block(Mat::PAINT, -1., 0.5, f + 2.3, 4.2, 0.14, 0.46, 0x2a2e36);
    for u in [-2.7, 0.7] {
        block(Mat::PAINT, u, 0.42, f + 2.38, 0.6, 0.03, 0.16, 0x2f9f94);
    }
}
