//! Way in 2 of Gwanak (P146) from the square in the east, photographs 18592,
//! 28267, 31697 and 37782: nine steps under a concrete canopy with the board on
//! top, a landing with windows, and to the left the long flight to the hall
//! behind glass, a telephone and cash box standing in the corner before it.
//!
//! The plan is the eastern arm of OSM 315112555. The flight is as high as the
//! hall of the app. The box carries no names. Way in 1 in the west is not built.
use super::street_face::{StreetFace, chord, entrance_board};
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const WALL: u32 = 0xcfccc2;
const GREY: u32 = 0x9aa3ab;
const FRAME: u32 = 0xb4bbbe;
const PANE: u32 = 0x5d6d70;
const CONCRETE: u32 = 0xb9b7b0;
const HALF: f64 = 12.04;
/// Mouth and landing on the right, and the back of the arm.
const MOUTH: [f64; 2] = [7.3, 11.9];
const DEEP: f64 = -6.4;
/// Front of the long flight, set back behind the canopy.
const BACK: f64 = -3.2;
/// Landing above the square and the head of the long flight.
const REST: f64 = 1.5;
const HEAD: f64 = -9.;

/// Edge of the arm on the square, from south to north.
fn axis(t: f64) -> Frame {
    chord([-6064.1, 16339.], [-6077.2, 16318.8], t)
}
/// `floor` is the level of the hall over the tracks.
pub fn gwanak_exit(b: &Batch, floor: f64) {
    b.on_axis(axis, || {
        let Some(f) = StreetFace::on_map(b) else { return };
        let high = floor - f.level;
        flight(&f, high);
        mouth(&f);
        kiosk(&f);
        let worn = f.worn();
        f.pave(worn, [-HALF, HALF + 2.], [BACK, 7.], 0x9c9a94, 1.6, 0.01);
        for i in js::range(0., 14.) {
            let v = 0.3 + i * 0.45;
            let y = f.ground(9.6, v) + 0.03;
            f.quad(Mat::BASE, [[9.3, v, y], [9.9, v, y], [9.9, v + 0.42, y], [9.3, v + 0.42, y]], 0xc9a23f, 0.4);
        }
    });
}
/// Windows in two rows between `low` and `up` over the edge `p`-`q`.
fn windows(f: &StreetFace, [p, q]: [[f64; 3]; 2], [low, up]: [f64; 2]) {
    let at = |t: f64, y: f64| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, p[2] + (q[2] - p[2]) * t + y];
    f.quad(f.glass(), [at(0., low), at(1., low), at(1., up), at(0., up)], PANE, 2.4);
    let sill = low + (up - low) * 0.32;
    for y in [low, sill, up] {
        f.rod(at(0., y), at(1., y), 0.05, FRAME);
    }
    for (t, r) in [(0., 0.08), (0.5, 0.045), (1., 0.08)] {
        f.rod(at(t, low), at(t, up), r, FRAME);
    }
}
fn flight(f: &StreetFace, high: f64) {
    let foot = MOUTH[0];
    let y = |a: f64| REST + (high - REST) * js::max(0., js::min(1., (foot - a) / (foot - HEAD)));
    let n = 8.;
    let at = |i: f64| if i > n { -HALF } else { foot + (HEAD - foot) * i / n };
    for i in js::range_to(0., n) {
        let (p, q) = (at(i), at(i + 1.));
        for v in [BACK, DEEP] {
            // The way across to the hall stays open at the top.
            if i == n && v == DEEP {
                f.slab(PANEL, [q, p], [v - 0.05, v + 0.05], [-0.6, high - 0.4], WALL);
                continue;
            }
            f.quad(PANEL, [[p, v, -0.6], [q, v, -0.6], [q, v, y(q) + 0.95], [p, v, y(p) + 0.95]], WALL, 2.4);
            windows(f, [[p, v, y(p)], [q, v, y(q)]], [0.95, 2.7]);
        }
        f.rod([p, BACK + 0.04, y(p) - 0.35], [q, BACK + 0.04, y(q) - 0.35], 0.12, CONCRETE);
        for (o, color) in [(2.7, 0xd6d5cf), (3., 0x6fae9f)] {
            f.quad(PANEL, [[p, BACK + 0.4, y(p) + o], [q, BACK + 0.4, y(q) + o], [q, DEEP - 0.3, y(q) + o], [p, DEEP - 0.3, y(p) + o]], color, 2.4);
        }
        for v in [BACK + 0.4, DEEP - 0.3] {
            f.quad(PANEL, [[p, v, y(p) + 2.65], [q, v, y(q) + 2.65], [q, v, y(q) + 3.02], [p, v, y(p) + 3.02]], CONCRETE, 2.4);
        }
    }
    let count = js::round((high - REST) / 0.17);
    let go = (foot - HEAD) / count;
    for i in js::range(0., count) {
        let a = foot - (i + 0.5) * go;
        f.box_(Mat::BASE, a, (BACK + DEEP) / 2., REST + (i + 1.) * (high - REST) / count - 0.15, go + 0.02, 0.3, BACK - DEEP - 0.1, 0xb1ada4);
    }
    f.slab(PANEL, [-HALF, HEAD], [DEEP - 0.8, BACK], [high - 0.4, high], 0xaaa69d);
    // Teal eave along the upper end, as on the hall.
    f.slab(PANEL, [-HALF - 0.05, -HALF + 0.05], [DEEP, BACK], [-0.6, high + 2.95], WALL);
    f.slab(PANEL, [-HALF - 0.3, HEAD], [DEEP - 0.8, BACK + 0.5], [high + 2.95, high + 3.35], 0x5db09f);
    // Door of a store below the flight.
    f.slab(PANEL, [-5.6, -4.6], [BACK + 0.01, BACK + 0.06], [0., 2.1], 0xe3e4e1);
}
fn mouth(f: &StreetFace) {
    let [a, z] = MOUTH;
    let mid = (a + z) / 2.;
    let front = -0.4;
    let steps = 9.;
    let go = (front - BACK) / steps;
    for i in js::range(0., steps) {
        let v = front - (i + 0.5) * go;
        let y = REST * (i + 1.) / steps;
        f.box_(Mat::BASE, mid, v, y / 2. - 0.2, z - a - 0.3, y + 0.4, go + 0.01, 0xa9a59c);
        f.box_(Mat::PAINT, mid, v + go / 2. - 0.02, y + 0.005, z - a - 0.4, 0.015, 0.05, 0xd2d3d1);
    }
    f.slab(Mat::BASE, [a, z], [DEEP, BACK], [REST - 0.3, REST], 0xa9a59c);
    // Grey parapets beside the steps, with windows that climb above them.
    for x in [a, z] {
        let [p, q] = [[x, BACK, REST], [x, front, 0.35]];
        for o in [-0.11, 0.11] {
            f.quad(PANEL, [[x + o, BACK, -0.6], [x + o, front, -0.6], [x + o, front, 1.35], [x + o, BACK, REST + 1.]], GREY, 2.4);
        }
        f.rod([x, BACK, REST + 1.], [x, front, 1.35], 0.12, CONCRETE);
        f.quad(f.glass(), [[x, p[1], p[2] + 1.], [x, q[1], q[2] + 1.], [x, q[1], 4.05], [x, p[1], 4.05]], PANE, 2.4);
        for v in [BACK, (BACK + front) / 2., front] {
            f.rod([x, v, 1.35], [x, v, 4.1], 0.07, FRAME);
        }
        f.rod([x, BACK, 3.], [x, front, 3.], 0.05, FRAME);
        let hand = if x < mid { 0.2 } else { -0.2 };
        f.rod([x + hand, BACK, REST + 0.85], [x + hand, front, 0.85], 0.03, 0xc5cacb);
        // Pillar on a grey base.
        f.box_(PANEL, x, -0.2, 0.5, 0.45, 1.9, 0.45, GREY);
        f.box_(PANEL, x, -0.2, 2.75, 0.24, 2.7, 0.24, CONCRETE);
    }
    // Landing: the wall at the back and on the right.
    f.slab(PANEL, [a, z], [DEEP - 0.05, DEEP + 0.05], [-0.6, REST + 1.], GREY);
    for i in js::range(0., 3.) {
        let x = a + (z - a) * i / 3.;
        windows(f, [[x, DEEP, REST], [x + (z - a) / 3., DEEP, REST]], [1., 2.6]);
    }
    f.slab(PANEL, [z - 0.05, z + 0.05], [DEEP, BACK], [-0.6, REST + 1.], GREY);
    windows(f, [[z, DEEP, REST], [z, BACK, REST]], [1., 2.6]);
    // Canopy with a thick folded edge.
    let (p, q, u, v) = (a - 0.55, z + 0.55, DEEP - 0.3, 0.55);
    f.slab(PANEL, [p + 0.15, q - 0.15], [u + 0.15, v - 0.15], [4.08, 4.2], 0xd2d1cb);
    f.slab(PANEL, [p, q], [u, v], [4.2, 4.72], CONCRETE);
    f.slab(PANEL, [p - 0.06, q + 0.06], [u - 0.06, v + 0.06], [4.72, 4.8], 0xd8d7d1);
    for i in js::range(1., 4.) {
        let x = p + (q - p) * i / 4.;
        f.slab(PANEL, [x - 0.012, x + 0.012], [v, v + 0.01], [4.2, 4.72], 0x77746d);
    }
    for x in [mid - 1.2, mid + 1.2] {
        f.slab(Mat::DIM, [x - 0.6, x + 0.6], [-1.6, -1.3], [4.05, 4.08], 0xf2efe2);
    }
    let sign = entrance_board(f.b, "gwanak-way-in-2", &[("P146", "#2a62b8")], ["관악", "Gwanak", "冠岳"], "2");
    f.box_(Mat::PAINT, mid, 0.3, 5.12, 4.5, 0.64, 0.16, 0xc9cdce);
    f.box_(Mat::PAINT, mid, 0.31, 5.12, 4.2, 0.62, 0.16, 0x1d4f9e);
    f.sign(sign, mid, 0.4, 5.12, 4.2, 0.481);
}
/// Blue box with a telephone and a cash machine, its boards blank.
fn kiosk(f: &StreetFace) {
    let ([a, z], [u, v]) = ([3.1, 6.4], [-3.05, -0.9]);
    f.slab(PANEL, [a, z], [u, v], [2.15, 2.6], 0x1f4fa8);
    f.slab(PANEL, [a, z], [u, u + 0.06], [0., 2.15], 0x24549f);
    f.slab(PANEL, [a, z], [u, v], [-0.2, 0.08], 0x8c8f8e);
    for x in [a + 0.05, a + 1.05, a + 2.3, z - 0.05] {
        f.box_(PANEL, x, v - 0.05, 1.1, 0.1, 2.2, 0.1, 0x1f4fa8);
    }
    for x in [a, z] {
        f.slab(f.glass(), [x - 0.02, x + 0.02], [u, v], [0.1, 2.15], 0x4f7f8e);
    }
    f.slab(f.glass(), [a + 0.05, a + 1.05], [v - 0.05, v - 0.02], [0.1, 2.15], 0x3f6f7c);
    f.slab(PANEL, [a + 1.2, a + 2.1], [u + 0.1, u + 0.9], [0.1, 1.7], 0x2f8f74);
    f.slab(PANEL, [z - 0.75, z - 0.35], [u + 0.06, u + 0.4], [0.9, 1.6], 0xc3c8ca);
}
