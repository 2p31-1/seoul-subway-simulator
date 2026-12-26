//! Songtan (P162) from its square, photographs 25517, 28174, 47152, 47153 and
//! 47156.
//!
//! Pale plates between orange bands, a porch on orange pillars with glass
//! bricks at both ends, and a glass lantern under an arched roof that carries
//! the name. The square is a deck over the tracks with a loop of road, covered
//! walks at the sides and a dark pillar. A stair falls along the east wall from
//! a glazed tower to way in 1. The face is the south side of OSM 395045912, the
//! deck 878532949, the stair 878532951. Heights are scaled by the pillars. The
//! deck ends before the road bridge, whose level is not the one of the map.
use super::gyeongin_halls::SLAB;
use super::street_face::{StreetFace, chord, cut_letters, entrance_board, panels};
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const PALE: u32 = 0xd6d5d1;
const JOINT: u32 = 0x9d9b96;
const ORANGE: u32 = 0xc4714f;
const TAN: u32 = 0xc9a46c;
const PANE: u32 = 0x3d5a58;
const GREEN: u32 = 0x4c8376;
const FRAME: u32 = 0x3b6158;
const POST: u32 = 0x5a5552;
const HALF: f64 = 17.45;
const TOP: f64 = 6.75;
/// Middle of the porch, on the node of way in 3.
const DOOR: f64 = 3.6;
/// Edge of the deck, from the front.
const EDGE: f64 = 37.;
const THICK: f64 = 0.95;

fn axis(t: f64) -> Frame {
    chord([6732., 54492.3], [6766.9, 54490.3], t)
}
/// `rail` is the level of the rails at the platforms.
pub fn songtan_front(b: &Batch, rail: f64) {
    b.on_axis(axis, || {
        let Some(mut f) = StreetFace::on_map(b) else { return };
        f.level = rail + SLAB + 1.16;
        front(&f);
        porch(&f);
        lantern(&f);
        deck(&f);
        stair(&f);
    });
}
fn front(f: &StreetFace) {
    let (a, z) = (DOOR - 10., DOOR + 10.);
    panels(f, [-HALF, HALF], 0.4, [3.3, TOP], [2.2, 1.1], PALE, JOINT);
    f.slab(PANEL, [-HALF - 0.05, HALF + 0.05], [-0.1, 0.5], [TOP - 0.05, TOP + 0.22], ORANGE);
    f.slab(PANEL, [-HALF, HALF], [0.4, 0.46], [3.3, 3.75], ORANGE);
    // Windows in orange plates beside the porch.
    for [u, v] in [[-HALF, a], [z, HALF]] {
        f.slab(PANEL, [u, v], [0., 0.4], [-0.6, 3.3], ORANGE);
        f.glazing([u + 0.5, v - 0.3], 0.45, [0.9, 2.8], [1.5, 0.95], PANE, FRAME);
        f.slab(PANEL, [u, v], [0.4, 0.44], [-0.6, 0.55], PALE);
    }
}
fn porch(f: &StreetFace) {
    let b = f.b;
    let (a, z, out) = (DOOR - 10., DOOR + 10., 3.);
    f.slab(PANEL, [a, z], [0.4, out], [3., 4.35], PALE);
    for y in [3., 4.2] {
        f.slab(PANEL, [a - 0.06, z + 0.06], [0.4, out + 0.06], [y, y + 0.28], ORANGE);
    }
    f.slab(PANEL, [a, z], [0.4, out - 0.1], [2.97, 3.], 0xb9b6ae);
    for i in js::range_to(0., 5.) {
        let x = a + 0.35 + (z - a - 0.7) * i / 5.;
        f.box_(PANEL, x, out - 0.35, 1.5, 0.55, 3., 0.55, ORANGE);
    }
    // Glass bricks in the outer bays, doors in the three between them.
    let bay = (z - a - 0.7) / 5.;
    for p in [a + 0.35, z - 0.35 - bay] {
        f.glazing([p + 0.3, p + bay - 0.3], out - 0.3, [0.1, 2.95], [0.32, 0.32], 0x6c7f7c, 0xa8adaa);
    }
    for i in js::range(1., 4.) {
        let p = a + 0.35 + bay * i;
        f.glazing([p, p + bay], 0.45, [2.35, 2.97], [1.9, 0.6], PANE, 0x9aa1a0);
        f.doorway([p + 0.2, p + bay - 0.2], 0.45, 2.35, 0x9aa1a0);
    }
    for [p, q] in [[a, a + 0.35 + bay], [z - 0.35 - bay, z]] {
        f.glazing([p, q], 0.45, [0.1, 2.97], [1.3, 1.4], PANE, 0x9aa1a0);
    }
    let sign = entrance_board(b, "songtan-way-in", &[("P162", "#2a62b8")], ["송탄", "Songtan", "松炭"], "3");
    f.box_(Mat::PAINT, DOOR, out + 0.1, 3.74, 9.4, 1.02, 0.14, 0x1d4f9e);
    f.sign(sign, DOOR, out + 0.18, 3.74, 8.7, 0.997);
}
/// Glass box widening upwards under a flat arch.
fn lantern(f: &StreetFace) {
    let (mid, foot, brow) = (DOOR, 4.7, 6.2);
    let (low, high, out, back) = (TOP - 0.3, TOP + 2.5, -1.2, -13.);
    let arch = |t: f64| high + 1.25 * (1. - t * t);
    let n = 12.;
    let t = |i: f64| -1. + 2. * i / n;
    for v in [out, back] {
        for i in js::range(0., n) {
            let (p, q) = (t(i), t(i + 1.));
            f.quad(f.glass(), [[mid + foot * p, v, low], [mid + foot * q, v, low], [mid + brow * q, v + 0.02, arch(q)], [mid + brow * p, v + 0.02, arch(p)]], GREEN, 2.4);
        }
        for i in js::range_to(0., 6.) {
            let p = t(i * 2.);
            f.rod([mid + foot * p, v, low], [mid + brow * p, v, arch(p)], 0.06, FRAME);
        }
        f.rod([mid - 5.4, v, low + 1.25], [mid + 5.4, v, low + 1.25], 0.05, FRAME);
    }
    for s in [-1., 1.] {
        f.quad(f.glass(), [[mid + s * foot, out, low], [mid + s * foot, back, low], [mid + s * brow, back, high], [mid + s * brow, out, high]], GREEN, 2.4);
    }
    // The arched roof with its thick edge.
    for i in js::range(0., n) {
        let (p, q) = (t(i), t(i + 1.));
        let (x, y) = (mid + (brow + 0.45) * p, mid + (brow + 0.45) * q);
        let (u, v) = (out + 0.7, back - 0.7);
        for (o, color) in [(0., 0xa8a499), (0.5, TAN)] {
            f.quad(PANEL, [[x, u, arch(p) + o], [y, u, arch(q) + o], [y, v, arch(q) + o], [x, v, arch(p) + o]], color, 2.4);
        }
        for w in [u, v] {
            f.quad(PANEL, [[x, w, arch(p)], [y, w, arch(q)], [y, w, arch(q) + 0.5], [x, w, arch(p) + 0.5]], TAN, 2.4);
        }
    }
    for s in [-1., 1.] {
        f.slab(PANEL, [mid + s * (brow + 0.45) - 0.03, mid + s * (brow + 0.45) + 0.03], [back - 0.7, out + 0.7], [high, high + 0.5], TAN);
    }
    // Blue box with the name, left of the middle.
    let (a, y) = (mid - 0.9, TOP + 1.95);
    f.slab(PANEL, [a - 2.75, a + 2.75], [-0.85, -0.3], [y - 1.5, y + 1.5], 0x3565ae);
    for x in [a - 1.8, a + 1.8] {
        f.box_(Mat::PAINT, x, -0.6, (low + y - 1.5) / 2., 0.14, y - 1.5 - low, 0.14, POST);
    }
    let name = cut_letters(f.b, "songtan-letters", [1024., 512.], &[("송탄역", 0.38, 0.5, 0.06, 0xf4f7fa), ("Songtan Station 松炭驛", 0.78, 0.16, 0., 0xf4f7fa)]);
    f.letters(name, a, -0.22, y, 5.1, 2.55, 0.07);
}
/// The square over the tracks.
fn deck(f: &StreetFace) {
    let worn = f.worn();
    let (a, z) = (-HALF, HALF + 0.5);
    f.slab(PANEL, [a, z], [0.4, EDGE], [-THICK, -0.03], 0xa5a39d);
    let lay = |key: Mat, [p, q]: [f64; 2], [u, v]: [f64; 2], y: f64, color: u32| {
        f.quad(key, [[p, u, y], [q, u, y], [q, v, y], [p, v, y]], color, 2.4);
    };
    lay(worn, [a, z], [0.4, EDGE], 0., 0xb9b4ab);
    // Dark stones in the pale brick.
    for x in js::upto(a + 1.5, z, 3.) {
        for v in js::upto(4.5, 12., 3.) {
            lay(worn, [x - 0.25, x + 0.25], [v - 0.25, v + 0.25], 0.012, 0x77736d);
        }
    }
    // Road up to the front and back, round an island.
    let (p, q) = (-9., 13.);
    lay(Mat::BASE, [p, q], [13., EDGE], 0.02, 0x4b4c4d);
    f.slab(PANEL, [p + 5.5, q - 5.5], [18.5, EDGE - 5.], [0., 0.15], 0xb0aca4);
    for x in js::upto(p + 1., q - 0.5, 1.1) {
        lay(Mat::BASE, [x, x + 0.55], [EDGE - 4., EDGE - 1.], 0.03, 0xdcdcd6);
    }
    let (x, v) = ((p + q) / 2., 24.);
    f.box_(PANEL, x, v, 3.6, 0.75, 7., 0.75, 0x4a4b4d);
    f.box_(PANEL, x, v, 0.35, 1.5, 0.4, 1.5, 0x8d8a83);
    // Covered walks along both sides.
    for s in [-1., 1.] {
        let mid = if s < 0. { a + 2.6 } else { z - 2.3 };
        for u in js::through(8., EDGE - 3., 4.4) {
            for o in [-0.95, 0.95] {
                f.box_(Mat::PAINT, mid + o, u, 1.3, 0.13, 2.6, 0.13, POST);
            }
            f.rod([mid - 1.5, u, 2.55], [mid + 1.5, u, 2.75], 0.06, POST);
        }
        let (u, w) = (7., EDGE - 2.);
        f.quad(f.glass(), [[mid - 1.7, u, 2.72], [mid + 1.7, u, 2.9], [mid + 1.7, w, 2.9], [mid - 1.7, w, 2.72]], 0x8fa39c, 2.4);
        for (o, y) in [(-1.7, 2.7), (1.7, 2.88)] {
            f.slab(Mat::PAINT, [mid + o - 0.06, mid + o + 0.06], [u, w], [y - 0.1, y + 0.08], POST);
        }
    }
    // Railings on a kerb. The one in the east leaves room for the stairs.
    for (x, from) in [(a + 0.1, 0.5), (z - 0.1, 6.)] {
        f.slab(PANEL, [x - 0.12, x + 0.12], [from, EDGE], [0., 0.25], 0xa5a39d);
        for y in [0.7, 1.25] {
            f.rod([x, from, y], [x, EDGE, y], 0.035, POST);
        }
        for v in js::through(from, EDGE, 1.5) {
            f.rod([x, v, 0.2], [x, v, 1.25], 0.03, POST);
        }
        for v in js::upto(5., EDGE, 8.) {
            let foot = f.ground(x, v);
            if f.free(x, v, 2.6) && foot < -2. {
                f.box_(PANEL, x, v, (foot - 0.5 - THICK) / 2., 0.8, -THICK - foot + 0.5, 0.8, 0xa9a69f);
            }
        }
    }
    for [p, q] in [[a, -9.], [13., z]] {
        f.slab(PANEL, [p, q], [EDGE - 0.25, EDGE], [0., 1.1], PALE);
    }
}
/// White stair along the wall in the east, and the tower at its head.
fn stair(f: &StreetFace) {
    let (p, q, foot) = (18.5, 21.1, -23.);
    let ground = f.ground((p + q) / 2., foot);
    let y = |v: f64| ground + (0. - ground) * (v - foot) / -foot;
    f.quad(PANEL, [[p, foot, y(foot)], [q, foot, y(foot)], [q, 0., 0.], [p, 0., 0.]], 0x8d8b85, 2.4);
    let n = js::max(1., js::round(-ground / 0.17));
    for i in js::range(0., n) {
        let v = foot - foot * (i + 0.5) / n;
        f.box_(Mat::BASE, (p + q) / 2., v, y(v) + 0.02, q - p, 0.1, 0.2, 0xb1aea7);
    }
    for x in [p, q] {
        let low = |v: f64| js::min(f.ground(x, v), y(v)) - 0.6;
        for i in js::range(0., 5.) {
            let (u, v) = (foot - foot * i / 5., foot - foot * (i + 1.) / 5.);
            f.quad(PANEL, [[x, u, low(u)], [x, v, low(v)], [x, v, y(v) + 1.05], [x, u, y(u) + 1.05]], 0xdcdbd6, 2.4);
        }
        f.rod([x, foot, y(foot) + 1.08], [x, 0., 1.08], 0.09, ORANGE);
    }
    let (u, v, high) = (0., 5.6, 3.1);
    let base = f.ground((p + q) / 2., 3.) - 0.5;
    f.slab(PANEL, [HALF, q + 0.15], [u, v], [-THICK, 0.], 0xa5a39d);
    for x in [p, q] {
        for w in [u + 0.15, v - 0.15] {
            f.box_(PANEL, x, w, (base + high) / 2., 0.35, high - base, 0.35, GREEN);
        }
    }
    f.slab(f.glass(), [q - 0.03, q + 0.03], [u, v], [0.1, high], GREEN);
    f.slab(f.glass(), [p, q], [v - 0.03, v], [0.1, high], GREEN);
    let mid = (p + q) / 2.;
    for i in js::range(0., 8.) {
        let at = |i: f64| (mid + 1.75 * (-1. + i / 4.), high + 0.8 * js::sqrt(js::max(0., 1. - (-1. + i / 4.) * (-1. + i / 4.))));
        let ((x, y), (z, w)) = (at(i), at(i + 1.));
        f.quad(PANEL, [[x, u - 0.4, y], [z, u - 0.4, w], [z, v + 0.4, w], [x, v + 0.4, y]], TAN, 2.4);
        for e in [u - 0.38, v + 0.38] {
            f.quad(PANEL, [[x, e, high], [z, e, high], [z, e, w], [x, e, y]], PALE, 2.4);
        }
    }
}
