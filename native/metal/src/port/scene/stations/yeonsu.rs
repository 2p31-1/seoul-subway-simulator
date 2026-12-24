//! Station building of Yeonsu, only in this version.
//!
//! OpenStreetMap 402809850 gives the outline: a hall 38 m long over the tracks
//! on the Songdo side of the middle of the platforms, and a narrow wing to the
//! square on either side. Photographs 19045 (the front) and 32233 (exit 1) give
//! the storeys. From the ground up the front has a stone porch, a strip of
//! windows under a red band, plain panels and a storey all of green glass with
//! the name above. A panelled tower stands at the Songdo end. Heights are read
//! against the doors and the width of the outline.
use super::gate_room::{GateRoom, dark_slabs, panels};
use super::landing::{self, FLOOR, Landing};
use super::forecourt::{BRICK, flags, gate_board, letters, pave, street};
use crate::course::{Course, Platform};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::rail_ground::rail_foot;
use crate::scene::signs::Signs;

const HALF: f64 = 23.;
/// From the middle of the platforms, towards Oido. The stairs of the game come
/// up at the middle, so the hall reaches 10 m past it.
const SHIFT: f64 = -13.;
/// From the back of the platforms to the front.
const OUT: f64 = 9.;
const SILL: f64 = 7.6;
const HEAD: f64 = 8.95;
const EAVE: f64 = 13.5;
const TOP: f64 = 18.3;
const PANEL: u32 = 0xd8d5d4;
const JOINT: u32 = 0xa9a7a8;
const GREEN: u32 = 0x3f8f80;
const BAND: u32 = 0xb9706a;
const BAR: u32 = 0xc3d2cc;

/// Whether the hall stands over the track at `d`.
pub fn yeonsu_over(c: &Course, st: &Platform, d: f64) -> bool {
    c.line.code == "Kd" && st.stop.code == "K266" && js::abs(d - st.d - c.dir * SHIFT) < HALF + 0.3
}

pub fn yeonsu(b: &Batch, st: &Platform, stairs: Vec<f64>, labels: &Signs, lo: f64, hi: f64) {
    let dir = b.course.dir;
    let d = st.d + dir * SHIFT;
    let (l, r) = (lo - OUT, hi + OUT);
    let (mid, span) = ((l + r) / 2., r - l);
    // The whole storey is one room. The stairs come up on one side of the gates.
    let room = Landing {
        d: [d - HALF + 0.3, d + HALF - 0.3],
        x: [l + 0.35, r - 0.35],
        under: 6.54,
        floor: FLOOR,
        stairs,
        open: [st.d - 1.25, st.d + 6.62],
    };
    room.build_with(b, 0x9d9b94, [0.3, 0.35], |room| {
        room.shell(b, landing::HEAD);
        panels(b, room, FLOOR + landing::HEAD);
        dark_slabs(b, room);
    });
    GateRoom { gate: st.d - dir * 12., out: -dir, x: room.x, floor: FLOOR, lanes: 7., blue: true }.build(b, st, labels);
    for u in js::upto(-HALF + 1.6, HALF, 4.4) {
        // The beams stop at the openings.
        let cut = d + u > room.open[0] - 0.3 && d + u < room.open[1] + 0.3;
        let mut from = l;
        for [p, q] in if cut { room.holes() } else { vec![] }.into_iter().chain([[r; 2]]) {
            b.box_(Mat::PAINT, d + u, (from + p) / 2., 6.43, p - from, 0.22, 0.34, 0x8d8f8c);
            from = q;
        }
    }
    for o in [-1., 1.] {
        end(b, d + o * HALF, mid, span, o);
    }
    b.box_(Mat::BASE, d, mid, TOP + 0.12, span + 0.3, 0.24, 2. * HALF + 0.3, 0xc9cbca);
    for u in [-HALF + 1.2, -HALF / 3., HALF / 3., HALF - 1.2] {
        for (p, s) in [(lo, -1.), (hi, 1.)] {
            let x = p + s * 0.62;
            let foot = rail_foot(&b.course, d + u, x, -3., 0.8, 0.8);
            b.box_(Mat::CEMENT, d + u, x, (foot + 6.54) / 2., 0.7, 6.54 - foot, 0.7, 0xc9c8c1);
        }
    }
    for s in [-1., 1.] {
        let x = if s < 0. { l } else { r };
        let foot = rail_foot(&b.course, d, x, -6., 2., 2. * HALF);
        // Rooms on the ground beside the tracks.
        b.box_(Mat::BASE, d, x - s * (OUT - 1.4) / 2., (foot + SILL) / 2., OUT - 1.4, SILL - foot, 2. * HALF, PANEL);
        side(b, d, x, s, foot);
        wing(b, st, labels, x, s, s == -dir);
        let main = s == -dir;
        pave(
            b,
            st.d - if dir > 0. { 52. } else { 33. },
            st.d + if dir > 0. { 33. } else { 52. },
            x,
            x + s * if main { 40. } else { 34. },
            &BRICK,
        );
        if main {
            front(b, labels, d, x, s, dir);
        }
    }
}

/// Glass, bars and joints of one long side.
fn side(b: &Batch, d: f64, x: f64, s: f64, foot: f64) {
    b.box_(Mat::GLASS, d, x - s * 0.06, (SILL + HEAD) / 2., 0.12, HEAD - SILL, 2. * HALF, GREEN);
    b.box_(Mat::BASE, d, x - s * 0.15, (HEAD + EAVE) / 2., 0.3, EAVE - HEAD, 2. * HALF, PANEL);
    b.box_(Mat::GLASS, d, x - s * 0.06, (EAVE + TOP) / 2., 0.12, TOP - EAVE, 2. * HALF, GREEN);
    b.box_(Mat::PAINT, d, x + s * 0.04, HEAD + 0.15, 0.2, 0.3, 2. * HALF + 0.1, BAND);
    b.box_(Mat::STEEL, d, x + s * 0.03, SILL, 0.14, 0.1, 2. * HALF, BAR);
    b.box_(Mat::BASE, d, x + s * 0.05, EAVE, 0.24, 0.22, 2. * HALF + 0.1, 0xc9cbca);
    let n = 32.;
    for i in js::range_to(0., n) {
        let q = d - HALF + 2. * HALF * i / n;
        b.box_(Mat::STEEL, q, x + s * 0.03, (EAVE + TOP) / 2., 0.1, TOP - EAVE, 0.05, BAR);
        if i % 2. == 0. {
            b.box_(Mat::STEEL, q, x + s * 0.03, (SILL + HEAD) / 2., 0.1, HEAD - SILL, 0.07, BAR);
            for [p, t] in [[foot, SILL], [HEAD + 0.3, EAVE]] {
                b.box_(Mat::STEEL, q, x + s * 0.004, (p + t) / 2., 0.01, t - p, 0.025, JOINT);
            }
        }
    }
    for y in js::upto(EAVE + 0.8, TOP - 0.1, 0.8) {
        b.box_(Mat::STEEL, d, x + s * 0.05, y, 0.12, 0.06, 2. * HALF, BAR);
    }
    for y in js::upto(foot + 0.9, EAVE - 0.3, 0.75) {
        if y < SILL - 0.2 || y > HEAD + 0.4 {
            b.box_(Mat::STEEL, d, x + s * 0.004, y, 0.01, 0.025, 2. * HALF, JOINT);
        }
    }
}
/// The ends over the tracks, with the same storeys as the front.
fn end(b: &Batch, q: f64, mid: f64, span: f64, o: f64) {
    for (key, [p, t], color) in [
        (Mat::BASE, [6.54, SILL], PANEL),
        (Mat::GLASS, [SILL, HEAD], GREEN),
        (Mat::BASE, [HEAD, EAVE], PANEL),
        (Mat::GLASS, [EAVE, TOP], GREEN),
    ] {
        b.box_(key, q - o * 0.1, mid, (p + t) / 2., span - 0.3, t - p, 0.2, color);
    }
    b.box_(Mat::PAINT, q + o * 0.04, mid, HEAD + 0.15, span, 0.3, 0.2, BAND);
    b.box_(Mat::BASE, q + o * 0.05, mid, EAVE, span, 0.22, 0.24, 0xc9cbca);
    let n = js::round(span / 1.35);
    for i in js::range_to(0., n) {
        for [p, t] in [[SILL, HEAD], [EAVE, TOP]] {
            b.box_(Mat::STEEL, q + o * 0.03, mid - span / 2. + span * i / n, (p + t) / 2., 0.05, t - p, 0.1, BAR);
        }
    }
    for y in js::upto(EAVE + 0.8, TOP - 0.1, 0.8) {
        b.box_(Mat::STEEL, q + o * 0.05, mid, y, span, 0.06, 0.12, BAR);
    }
    for y in js::upto(HEAD + 0.9, EAVE - 0.3, 0.75) {
        b.box_(Mat::STEEL, q + o * 0.004, mid, y, span, 0.025, 0.01, JOINT);
    }
}

/// Porch, tinted panels, tower and name on the side of exit 1. `u` runs to the
/// left of someone facing it, towards Songdo.
fn front(b: &Batch, labels: &Signs, d: f64, x: f64, s: f64, dir: f64) {
    let at = |u: f64| d + dir * u;
    for (u, w, [p, t], color) in [
        (6.4, 1.3, [HEAD + 0.32, EAVE - 0.12], 0xc9a9a6),
        (0.9, 4.2, [HEAD + 0.32, EAVE - 0.12], 0xa9b5b8),
        (-18.6, 2.4, [HEAD + 0.32, EAVE - 0.12], 0xa9b5b8),
        (9.6, 1.3, [2.6, EAVE - 0.12], 0xb6bfc1),
    ] {
        b.box_(Mat::PAINT, at(u), x + s * 0.006, (p + t) / 2., 0.012, t - p, w, color);
    }
    let y = street(b, d, x + s * 2.);
    // Two pairs of doors stand back under a grey stone lintel.
    let (stone, dark) = (0x8d8d8a, 0x3c4042);
    let porch = 0.9;
    b.box_(Mat::GRANITE, at(1.), x + s * porch / 2., y + 4.6, porch, 1.4, 19., stone);
    for u in [-7., -4.6, 6.6, 9., 10.2] {
        b.box_(Mat::GRANITE, at(u), x + s * porch / 2., y + 1.85, porch, 4.2, if u == 6.6 { 1.5 } else { 0.9 }, stone);
    }
    b.box_(Mat::GRANITE, at(1.), x + s * 0.02, y + 1.85, 0.03, 4.1, 18.6, 0xa5a5a1);
    for u in [2.9, -1.3] {
        b.box_(Mat::PAINT, at(u), x + s * 0.06, y + 1.5, 0.08, 3., 2.6, 0xd9d8cd);
        b.box_(Mat::STEEL, at(u), x + s * 0.105, y + 1.5, 0.01, 3., 0.03, 0x8b8c86);
        for o in [-0.18, 0.18] {
            b.box_(Mat::STEEL, at(u + o), x + s * 0.13, y + 1.1, 0.05, 0.3, 0.04, 0x9b9d9c);
        }
    }
    b.box_(Mat::GLASS, at(2.9), x + s * 0.11, y + 2.65, 0.02, 0.5, 2.3, dark);
    flags(b, at(-12.5), x + s * 4.);
    // The mesh frame of the name stands on the edge of the roof.
    let (name, h) = (at(3.), TOP + 1.7);
    for k in js::range_to(0., 12.) {
        b.box_(Mat::STEEL, name - 4.5 + k * 0.75, x - s * 0.5, h, 0.05, 2.9, 0.05, 0xc4c8c8);
    }
    for k in js::range_to(0., 14.) {
        b.box_(Mat::STEEL, name, x - s * 0.5, h - 1.4 + k * 0.2, 0.04, 0.07, 9.1, 0xd3d6d5);
    }
    letters(b, labels.exterior, name, x - s * 0.42, h, 1.35, s);
    // Tower at the Songdo end, a little behind the front.
    let (q, p, w) = (at(HALF - 2.4), x - s * 3.2, 4.2);
    let top = TOP + 5.6;
    b.box_(Mat::BASE, q, p, (TOP + top) / 2., w, top - TOP, w, PANEL);
    b.box_(Mat::PAINT, q, p, top - 1.9, w + 0.03, 0.5, w + 0.03, 0xc78a7e);
    for y in js::upto(TOP + 0.9, top, 0.95) {
        b.box_(Mat::STEEL, q, p, y, w + 0.012, 0.025, w + 0.012, JOINT);
    }
    b.box_(Mat::BASE, q, p, top + 0.1, w + 0.12, 0.2, w + 0.12, 0xcfd2d0);
    b.pole(Mat::BASE, q, p, top + 0.9, 0.95, 1.5, 0xcfcfcb);
    b.pole(Mat::BASE, q, p, top + 1.85, 1.65, 0.75, 0x9d6a62);
    b.pole(Mat::BASE, q, p, top + 2.45, 1.05, 0.5, 0xb07a70);
    b.pole(Mat::STEEL, q, p, top + 4.6, 0.09, 4., 0x8f9698);
}

/// Wing with the stairs down to the square. It steps down towards the exit,
/// where a deep roof on four columns covers the doors.
fn wing(b: &Batch, st: &Platform, labels: &Signs, x: f64, s: f64, main: bool) {
    let d = st.d;
    let long = if main { 21. } else { 15. };
    let half = 3.4;
    let parts = 6.;
    for i in js::range(0., parts) {
        let (p, w) = (x + s * long * (i + 0.5) / parts, long / parts);
        let foot = rail_foot(&b.course, d, p, -6., w, 2. * half);
        let top = js::max(street(b, d, p) + 4.6, 11.6 - i * 1.25);
        b.box_(Mat::BASE, d, p, (foot + top) / 2., w + 0.02, top - foot, 2. * half, PANEL);
        b.box_(Mat::BASE, d, p, top + 0.08, w + 0.12, 0.16, 2. * half + 0.24, 0xc3c5c4);
        for o in [-1., 1.] {
            // Two slits of green glass to each step.
            for k in [-0.25, 0.25] {
                b.box_(Mat::GLASS, d + o * (half + 0.01), p + s * k * w, (foot + top) / 2. + 0.9, 0.7, top - foot - 3., 0.04, GREEN);
            }
            b.box_(Mat::STEEL, d + o * (half + 0.004), p + s * w / 2., (foot + top) / 2., 0.025, top - foot, 0.01, JOINT);
        }
    }
    let e = x + s * long;
    let y = street(b, d, e + s * 1.) - 0.1;
    b.box_(Mat::GLASS, d, e + s * 0.04, y + 1.7, 0.08, 3.2, 2. * half - 0.8, 0x4c7470);
    for i in js::range_to(0., 5.) {
        b.box_(Mat::STEEL, d - 3. + i * 1.2, e + s * 0.1, y + 1.7, 0.08, 3.2, 0.08, 0xd4d7d5);
    }
    // The soffit rises towards the square.
    let (deep, wide) = (6.4, 5.2);
    let under = |q: f64| y + 3.5 + q * 0.14;
    let p = |u: f64, q: f64, h: f64| b.coord(d + u, e + s * q, h);
    for (h, t) in [(0., 0xb9b5ae), (0.55, 0xc9cbca)] {
        let v = [p(-wide, 0., under(0.) + h), p(wide, 0., under(0.) + h), p(wide, deep, under(deep) + h), p(-wide, deep, under(deep) + h)];
        let [a, c, g, k] = if (h == 0.) == (s > 0.) { v } else { [v[1], v[0], v[3], v[2]] };
        b.quad(Mat::BASE, a, c, g, k, t, 1.6);
        b.quad(Mat::BASE, c, a, k, g, t, 1.6);
    }
    for o in [-1., 1.] {
        let [a, c] = [p(o * wide, 0., under(0.) + 0.28), p(o * wide, deep, under(deep) + 0.28)];
        b.rod(Mat::BASE, a, c, 0.3, 0xc9cbca, 0.);
    }
    b.box_(Mat::BASE, d, e + s * deep, under(deep) + 0.3, 0.2, 0.8, 2. * wide + 0.3, 0xd3d3d0);
    if main {
        gate_board(b, labels.entrance, d, e + s * (deep + 0.18), under(deep) + 0.3, 5.8, s);
    }
    for u in [-4.2, -3.4, 3.4, 4.2] {
        let q = if js::abs(u) > 4. { deep - 0.8 } else { deep - 2.6 };
        b.pole(Mat::BASE, d + u, e + s * q, (y - 0.3 + under(q)) / 2., 0.24, under(q) - y + 0.3, 0xcfc8bf);
    }
}
