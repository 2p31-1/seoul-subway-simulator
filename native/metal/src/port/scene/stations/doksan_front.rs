//! Eastern front of Doksan (P143) on the street, photographs 19115, 19269,
//! 20029 and 26989: a long wall of tan panels under a dark cap with teal
//! windows. At its northern end the roof falls with the stairs, three windows
//! step down with it, and way in 1 opens at the corner of a low box beside the
//! road bridge, around a round column.
//!
//! The plan is the eastern edge of OSM 315014334. In life the stairs lie over
//! the back of the platform. The platform of the app is walked on over its full
//! width, so the building is only as deep as the strip outside it and the
//! stairs are narrow. Heights follow the hall of the app.
use super::street_face::{StreetFace, chord, entrance_board, panels};
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const TAN: u32 = 0xc8b083;
const JOINT: u32 = 0x94815f;
const CAP: u32 = 0x62666b;
const PLINTH: u32 = 0xa48d86;
const TEAL: u32 = 0x1f5650;
const PANE: u32 = 0x40595b;
const HALF: f64 = 41.;
const DEEP: f64 = -1.45;
/// Northern end of the hall, and the low box with the way in.
const HALL: f64 = 13.;
const BOX: [f64; 2] = [28.2, 33.2];
const LID: f64 = 4.4;
const FOOT: f64 = 27.2;

/// Wall on the street, from south to north.
fn axis(t: f64) -> Frame {
    chord([-7798.62, 11116.41], [-7825.68, 11039.], t)
}
/// `floor` is the level of the hall over the tracks and `roof` its top.
pub fn doksan_front(b: &Batch, floor: f64, roof: f64) {
    b.on_axis(axis, || {
        let Some(f) = StreetFace::on_map(b) else { return };
        let (high, top) = (floor - f.level, roof - f.level);
        long_wall(&f, high, top);
        falling_wall(&f, high, top);
        way_in(&f);
        let worn = f.worn();
        f.pave(worn, [-HALF, HALF], [0., 3.], 0xaaa79f, 1.6, 0.01);
        rail(&f);
    });
}
/// Teal window of one light over two small ones.
fn window(f: &StreetFace, a: f64, [low, up]: [f64; 2], wide: f64) {
    let (p, q) = (a - wide / 2., a + wide / 2.);
    f.slab(f.glass(), [p, q], [-0.02, 0.015], [low, up], PANE);
    let sill = low + (up - low) * 0.3;
    for y in [low, sill, up] {
        f.slab(Mat::PAINT, [p - 0.05, q + 0.05], [0., 0.06], [y - 0.05, y + 0.05], TEAL);
    }
    for x in [p, q] {
        f.slab(Mat::PAINT, [x - 0.05, x + 0.05], [0., 0.06], [low, up], TEAL);
    }
    f.slab(Mat::PAINT, [a - 0.03, a + 0.03], [0., 0.05], [low, sill], TEAL);
}
/// The wall before the hall.
fn long_wall(f: &StreetFace, high: f64, top: f64) {
    let ends = [-HALF, HALL];
    let foot = js::min_of([-HALF, -HALF / 2., 0., HALL].map(|a| f.ground(a, 0.))) - 0.6;
    let shops = 2.5;
    let band = [4., 5.];
    panels(f, ends, 0., [band[1], top - 0.7], [1.8, 0.9], TAN, JOINT);
    f.slab(PANEL, ends, [-0.4, 0.03], [top - 0.7, top], CAP);
    f.slab(PANEL, ends, [DEEP, -0.4], [top - 0.25, top - 0.05], CAP);
    f.slab(PANEL, [-HALF, shops], [-0.4, 0.05], band, CAP);
    panels(f, [shops, HALL], 0., [foot, band[1]], [1.8, 0.9], TAN, JOINT);
    // Closed bays set back below the dark band.
    f.slab(PANEL, [-HALF, shops], [-0.9, -0.55], [foot, band[0]], 0xb39c70);
    for a in js::upto(-HALF + 6.8, shops - 1., 6.8) {
        f.slab(PANEL, [a - 0.3, a + 0.3], [-0.6, 0.], [foot, band[0]], TAN);
    }
    f.slab(PANEL, [-HALF, HALL], [-0.6, 0.03], [foot, 0.85], PLINTH);
    f.slab(PANEL, [-HALF, -HALF + 0.3], [DEEP, 0.], [foot, top - 0.1], TAN);
    for a in js::upto(-HALF + 3.4, HALL - 3., 5.4) {
        window(f, a, [high + 0.5, high + 3.5], 1.9);
    }
    // Rain pipe at the end of the band.
    f.pole(Mat::PAINT, shops + 1.6, 0.14, [0.1, high + 0.4], 0.09, 0x9b978e);
    f.box_(Mat::PAINT, shops + 1.6, 0.16, high + 0.5, 0.34, 0.3, 0.26, 0x9b978e);
}
/// The wall beside the stairs, whose edge falls to the box of the way in.
fn falling_wall(f: &StreetFace, high: f64, top: f64) {
    let [end, _] = BOX;
    let foot = js::min(f.ground(HALL, 0.), f.ground(end, 0.)) - 0.6;
    // Slightly hollow, steeper near the hall.
    let edge = |a: f64| {
        let t = (a - HALL) / (end - HALL);
        top + (LID - top) * t - 0.5 * js::sin(PI * t)
    };
    let n = 8.;
    let at = |i: f64| HALL + (end - HALL) * i / n;
    for i in js::range(0., n) {
        let (p, q) = (at(i), at(i + 1.));
        for v in [0., DEEP] {
            f.quad(PANEL, [[p, v, foot], [q, v, foot], [q, v, edge(q)], [p, v, edge(p)]], TAN, 2.4);
        }
        f.quad(PANEL, [[p, DEEP - 0.1, edge(p) + 0.02], [q, DEEP - 0.1, edge(q) + 0.02], [q, 0.08, edge(q) + 0.02], [p, 0.08, edge(p) + 0.02]], CAP, 2.4);
        f.rod([p, 0.04, edge(p)], [q, 0.04, edge(q)], 0.06, 0xb7ab92);
        f.slab(Mat::BASE, [p - 0.015, p + 0.015], [0., 0.012], [foot, edge(p)], JOINT);
    }
    for y in js::upto(0.9, top - 0.5, 0.9) {
        // The joint ends where the edge comes down to it.
        let mut z = HALL;
        while z < end && edge(z) > y {
            z += 0.2;
        }
        f.slab(Mat::BASE, [HALL, js::min(z, end)], [0., 0.012], [y - 0.02, y + 0.02], JOINT);
    }
    f.slab(PANEL, [HALL, end], [0., 0.03], [foot, 0.7], PLINTH);
    // Steps behind it, seen from the way in.
    let head = HALL + 0.4;
    let count = js::max(1., js::round(high / 0.165));
    let go = (FOOT - head) / count;
    for i in js::range(0., count) {
        let y = (i + 1.) * high / count;
        f.box_(Mat::BASE, FOOT - (i + 0.5) * go, DEEP / 2., y - 0.15, go + 0.02, 0.3, -DEEP - 0.12, 0x8f8d88);
    }
    let stair = |a: f64| high * (FOOT - a) / (FOOT - head);
    for a in [21.9, 16.6] {
        window(f, a, [stair(a) - 0.7, stair(a) + 1.8], 1.5);
    }
}
/// Low box, open at the front and to the north.
fn way_in(f: &StreetFace) {
    let [a, z] = BOX;
    f.slab(PANEL, [a, z], [DEEP, 0.], [2.65, LID], TAN);
    f.slab(PANEL, [a, z + 0.05], [DEEP - 0.05, 0.05], [LID, LID + 0.1], CAP);
    f.slab(PANEL, [a - 0.6, a + 3.3], [0., 0.03], [3.35, LID - 0.1], CAP);
    f.slab(Mat::BASE, [a, z], [0., 0.012], [3.28, 3.31], JOINT);
    f.slab(PANEL, [a, z], [DEEP, DEEP + 0.15], [-0.6, 2.65], 0xb39c70);
    f.slab(Mat::BASE, [a - 1., z], [DEEP, 0.4], [-0.3, 0.02], 0x8d8b86);
    f.pole(PANEL, a + 3.5, -0.3, [-0.2, 2.65], 0.24, 0xb9a47c);
    f.slab(PANEL, [z - 0.2, z], [DEEP, DEEP + 0.45], [-0.3, 2.65], TAN);
    f.box_(Mat::LAMP, a + 1.8, DEEP / 2., 2.63, 1.2, 0.04, 0.12, 0xeef2f4);
    let sign = entrance_board(f.b, "doksan-way-in-1", &[("P143", "#2a62b8")], ["독산", "Doksan", "禿山"], "1");
    let (w, h) = (3.05, 3.05 * 176. / 1536.);
    f.box_(Mat::PAINT, a + 1.75, 0.09, 2.95, w + 0.06, h + 0.06, 0.12, 0x1d4f9e);
    f.sign(sign, a + 1.75, 0.16, 2.95, w, h);
}
/// Steel rail between the pavement and the road.
fn rail(f: &StreetFace) {
    let v = 2.3;
    for a in js::upto(12., 38., 2.6) {
        if !f.free(a, v, 0.3) || !f.free(a + 2.2, v, 0.3) {
            continue;
        }
        let (y, g) = (f.ground(a, v), f.ground(a + 2.2, v));
        for (x, y) in [(a, y), (a + 2.2, g)] {
            f.pole(Mat::STEEL, x, v, [y - 0.1, y + 0.95], 0.035, 0xb9bdbd);
        }
        for o in [0.35, 0.95] {
            f.rod([a, v, y + o], [a + 2.2, v, g + o], 0.03, 0xb9bdbd);
        }
    }
}
