//! src/scene/stations/suin-hall.ts
//!
//! Station buildings of the Suin section with separate platform canopies.
//! Footprints follow the OpenStreetMap ways named below, fitted around the
//! platforms of the game. Sources are in docs/seoul-suin-platforms.md.
//! Storeys and panels are estimated from doors, stairs and people, in metres.
use super::escalator_gates::{Gates, Posts, keep_right};
use super::floor_print::{PRINT, SHEET};
use super::moving_stairs::{Rig, Side, Steps};
use super::bridge_hall::{building_hall, deck_slab};
use super::cross_beam::cross_beam;
use super::landing::{FLOOR, Landing};
use super::loop_rail::loop_rail;
use super::forecourt::{BRICK, SLAB, flags, gate_board, letters, pave, pylon, street};
use super::yeonsu::{yeonsu, yeonsu_over};
use crate::course::{Course, Platform};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;
use crate::scene::open_concrete;
use crate::scene::open_station::{Apron, well_centre};
use crate::scene::props::Lod;
use crate::scene::props::station_fronts_kr::sari;
use crate::scene::rail_ground::rail_foot;
use crate::scene::signs::Signs;
use crate::scene::way::{gap_at, siding_at};

#[derive(Clone, Copy, PartialEq)]
enum Roof {
    Curve,
    Flat,
}
struct Over {
    half: f64,
    near: f64,
    far: f64,
    top: f64,
    wall: u32,
    glass: u32,
    trim: u32,
    roof: Roof,
    front: f64,
}
fn over(code: &str) -> Option<Over> {
    Some(match code {
        // 842929990. Three storeys beside the tracks, reached by a bridge.
        "K249" => {
            Over { half: 7.4, near: 2., far: 9., top: 12.4, wall: 0xe0d8c6, glass: 0x2f62ad, trim: 0xd3b04c, roof: Roof::Flat, front: 0. }
        }
        // 842929999. White hall under a low curved roof with an ochre edge.
        "K250" => Over {
            half: 19.,
            near: 12.5,
            far: 18.,
            top: 12.,
            wall: 0xe0e1dd,
            glass: 0x72aaa0,
            trim: 0xc69a55,
            roof: Roof::Curve,
            front: 1.,
        },
        // 488054810. White panels with one strip of green windows.
        "K267" => {
            Over { half: 33., near: 34., far: 3., top: 16.4, wall: 0xe4e4e6, glass: 0x5aa39a, trim: 0xb898a4, roof: Roof::Flat, front: -1. }
        }
        _ => return None,
    })
}
pub fn suin_hall(c: &Course, st: &Platform) -> bool {
    c.line.code == "Kd" && matches!(&*st.stop.code, "K249" | "K250" | "K266" | "K267" | "K259" | "K264")
}
/// Yamok has its hall in the building beside the tracks.
fn walked(code: &str) -> bool {
    matches!(code, "K250" | "K267")
}
/// Height of the slab which carries the overhead line inside these halls.
pub fn suin_slab(c: &Course, st: &Platform, d: f64) -> f64 {
    if yeonsu_over(c, st, d) {
        6.52
    } else if c.line.code == "Kd" && st.stop.code == "K250" && annex_over(c, st, d) {
        6.44
    } else if c.line.code != "Kd" || js::abs(d - st.d) >= over(&st.stop.code).map_or(-1., |o| o.half) + 0.3 {
        0.
    } else if walked(&st.stop.code) {
        6.44
    } else {
        6.52
    }
}

#[allow(clippy::too_many_arguments)]
pub fn suin_halls(b: &Batch, st: &Platform, labels: &Signs, a: f64, z: f64, f: f64, lo: f64, hi: f64, aprons: &[Apron]) {
    let code = &*st.stop.code;
    if code == "K267" && !WEB_LOOK {
        // No screen doors along the loops of Songdo (station.rs), a steel railing instead. No
        // photograph shows it closely, so its make is that of the stops before.
        for p in aprons {
            let (edge, s) = if p.left + p.right < lo + hi { (p.left, 1.) } else { (p.right, -1.) };
            loop_rail(b, a, z, edge, s, f);
        }
    }
    if code == "K259" {
        return darwol(b, st, labels, a, z, f, lo, hi);
    }
    if code == "K264" {
        return namdong(b, st, labels, lo, hi);
    }
    if code == "K266" {
        return yeonsu(b, st, aprons.iter().map(|p| well_centre(&b.course, st, p.left, p.right)).collect(), labels, lo, hi);
    }
    let Some(plan) = over(code) else { return };
    let Over { half, top, wall, glass, trim, .. } = plan;
    let dir = b.course.dir;
    // Footprints are recorded towards Incheon. Swap the sides on the way back.
    let l = lo - if dir > 0. { plan.near } else { plan.far };
    let r = hi + if dir > 0. { plan.far } else { plan.near };
    let mid = (l + r) / 2.;
    let span = r - l;
    let d = st.d;
    let floor = 7.54;
    let (open, holes) = if walked(code) {
        let hall = building_hall(&b.course, st, aprons, lo, hi, half);
        deck_slab(b, st, &hall, [-half, half], [l, r], 0x9d9b94);
        (hall.well, hall.holes())
    } else {
        let stairs = aprons.iter().map(|p| well_centre(&b.course, st, p.left, p.right)).collect();
        let inner = half - 0.15;
        let room = Landing { d: [d - inner, d + inner], x: [l + 0.15, r - 0.15], under: 6.54, floor: FLOOR, stairs, open: [d - 1.25, d + 6.62] };
        room.build(b, 0x9d9b94, [0.15; 2]);
        (room.open, room.holes())
    };
    for u in js::upto(-half + 1.6, half, 4.4) {
        // The beams stop at the openings of the stairs.
        let cut = d + u > open[0] - 0.3 && d + u < open[1] + 0.3;
        let mut from = l;
        for [p, q] in if cut { &holes[..] } else { &[] }.iter().copied().chain([[r, r]]) {
            if p - from > 0.01 {
                b.box_(Mat::PAINT, d + u, (from + p) / 2., 6.43, p - from, 0.22, 0.34, 0x8d8f8c);
            }
            from = q;
        }
    }
    let sill = if code == "K267" { 10.2 } else { 8.65 };
    let head = if code == "K267" { 11.5 } else { 10.7 };
    let side = |x: f64, s: f64| {
        b.box_(Mat::BASE, d, x, (floor - 1. + sill) / 2., 0.3, sill - floor + 1., 2. * half, wall);
        b.box_(Mat::GLASS, d, x, (sill + head) / 2., 0.12, head - sill, 2. * half, glass);
        b.box_(Mat::BASE, d, x, (head + top) / 2., 0.3, top - head, 2. * half, wall);
        b.box_(Mat::PAINT, d, x + s * 0.02, 6.72, 0.34, 0.42, 2. * half + 0.1, trim);
        let n = js::round(2. * half / 1.6);
        for i in js::range_to(0., n) {
            b.box_(Mat::STEEL, d - half + 2. * half * i / n, x + s * 0.09, (sill + head) / 2., 0.12, head - sill, 0.07, 0xd5d8d6);
        }
        for y in js::upto(floor + 0.4, top - 0.2, 1.05) {
            if y < sill || y > head {
                b.box_(Mat::STEEL, d, x + s * 0.152, y, 0.006, 0.02, 2. * half, 0xa9adae);
            }
        }
    };
    let end = |o: f64| {
        let q = d + o * half;
        b.box_(Mat::BASE, q, mid, (floor - 1. + sill) / 2., span, sill - floor + 1., 0.3, wall);
        b.box_(Mat::GLASS, q, mid, (sill + head) / 2., span, head - sill, 0.12, glass);
        b.box_(Mat::BASE, q, mid, (head + top) / 2., span, top - head, 0.3, wall);
        b.box_(Mat::PAINT, q + o * 0.02, mid, 6.72, span + 0.1, 0.42, 0.34, trim);
        let n = js::round(span / 1.6);
        for i in js::range_to(0., n) {
            b.box_(Mat::STEEL, q + o * 0.09, l + span * i / n, (sill + head) / 2., 0.07, head - sill, 0.12, 0xd5d8d6);
        }
        b.box_(Mat::STEEL, q + o * 0.09, mid, (sill + head) / 2., span, 0.07, 0.12, 0xd5d8d6);
        for y in js::upto(floor + 0.4, top - 0.2, 1.05) {
            if y < sill || y > head {
                b.box_(Mat::STEEL, q + o * 0.152, mid, y, span, 0.02, 0.006, 0xa9adae);
            }
        }
    };
    side(l, -1.);
    side(r, 1.);
    end(-1.);
    end(1.);
    if plan.roof == Roof::Curve {
        curve(b, d, l, r, half, top, trim, wall);
    } else {
        b.box_(Mat::BASE, d, mid, top + 0.1, span + 0.5, 0.24, 2. * half + 0.5, 0xb9bcba);
    }
    // Columns stand behind the platforms, clear of every running track.
    for u in [-half + 1.2, half - 1.2] {
        for (p, s) in [(lo, -1.), (hi, 1.)] {
            let x = p + s * 0.62;
            let foot = rail_foot(&b.course, d + u, x, -3., 0.8, 0.8);
            b.box_(Mat::CEMENT, d + u, x, (foot + 6.54) / 2., 0.7, 6.54 - foot, 0.7, 0xc9c8c1);
        }
    }
    if code == "K249" {
        return yamok(b, st, labels, l, r, hi, lo);
    }
    for s in [-1., 1.] {
        let x = if s < 0. { l } else { r };
        let inner = if s < 0. { lo - 1.6 } else { hi + 1.6 };
        let width = js::abs(x - inner);
        if width < 4. {
            continue;
        }
        // Someone facing the front has d growing to the right when s is 1, so an
        // offset of s * u stays at the same place in both directions.
        let main = s == plan.front * dir;
        let foot = rail_foot(&b.course, d, x, -6., 2., 2. * half);
        let room = js::max(1., width - 4.2);
        // Open ground floor with a glazed entrance set behind the columns.
        b.box_(Mat::BASE, d, (x + inner) / 2. - s * 1.8, (foot + 6.54) / 2., room, 6.54 - foot, 2. * half - 2., wall);
        // Joints of the panels on the side of the platform, as upstairs.
        let back = (x + inner) / 2. - s * (1.8 + room / 2. + 0.004);
        let long = 2. * half - 2.;
        for y in js::upto(foot + 1.05, 6.5, 1.05) {
            b.box_(Mat::STEEL, d, back, y, 0.008, 0.02, long, 0xa9adae);
        }
        for u in js::upto(2.4, long, 2.4) {
            b.box_(Mat::STEEL, d - long / 2. + u, back, (foot + 6.54) / 2., 0.008, 6.54 - foot, 0.02, 0xa9adae);
        }
        let face = (x + inner) / 2. - s * 1.8 + s * room / 2.;
        let door = street(b, d, face + s * 2.) - 0.3;
        b.box_(Mat::GLASS, d, face + s * 0.05, door + 2.2, 0.1, 3.4, js::min(24., 2. * half - 6.), 0x4c7470);
        for u in js::through(-js::min(11., half - 4.), js::min(half - 4., 11.), 2.2) {
            b.box_(Mat::STEEL, d + u, face + s * 0.12, door + 2.2, 0.08, 3.4, 0.08, 0xd4d7d5);
        }
        for u in js::through(-half + 1.5, half - 1.4, (2. * half - 3.) / js::round(half / 3.4)) {
            b.pole(Mat::BASE, d + u, x - s * 0.7, (foot + 6.54) / 2., 0.4, 6.54 - foot, 0xd6d5d2);
        }
        if !main {
            continue;
        }
        gate_board(b, labels.entrance, d, x + s * 0.2, 6.72, 7.4, s);
        match code {
            "K250" => {
                letters(b, labels.exterior, d - s * 6., x + s * 0.2, 11.4, 1.15, s);
                escalators(b, labels.entrance, d + s * (half - 5.), x, s);
                let mut to = [-half - 3., half + 3.];
                if !WEB_LOOK {
                    let other = if s < 0. { r } else { l };
                    annex(b, d, s, x - s * ANNEX_BACK, inner, other + s * 8.3, [lo, hi]);
                    // Up to the front of the annex, which stands back.
                    let long = ANNEX + ANNEX_HALF + 1.;
                    let [u, v] = [d + s * (half + 0.4), d + s * long];
                    pave(b, js::min(u, v), js::max(u, v), x - s * ANNEX_BACK, x, &BRICK);
                    to = if s < 0. { [-long, half + 3.] } else { [-half - 3., long] };
                }
                pave(b, d + to[0], d + to[1], x, x + s * 12., &BRICK);
            }
            _ => {
                letters(b, labels.exterior, d + s * half * 0.42, x + s * 0.2, 13.9, 2.1, s);
                // A few pink panels break up the white cladding.
                for (u, y, l) in [(-0.72, 14.6, 1.9), (-0.3, 9.4, 2.1), (-0.05, 8.3, 1.7), (0.1, 14.9, 1.8), (0.72, 9.2, 2.)] {
                    b.box_(Mat::PAINT, d + s * u * half, x + s * 0.156, y, 0.012, 1., l, 0xcfa3b4);
                }
                flags(b, d - s * 4., x + s * 7.);
                pylon(b, labels.pylon, d + s * (half + 3.), x + s * 15., 8.2);
                pave(b, d - half - 4., d + half + 4., x - s * 3., x + s * 22., &SLAB);
            }
        }
        if code == "K267" {
            tower(b, d - s * (half - 3.), x + s * 2.1, foot, top);
        }
    }
}

/// The glass annex of Sari, from the middle of the hall towards Incheon, and
/// how far its front stands back from that of the hall (842929999).
const ANNEX: f64 = 27.5;
const ANNEX_HALF: f64 = 7.5;
const ANNEX_BACK: f64 = 10.;
fn annex_over(c: &Course, st: &Platform, d: f64) -> bool {
    !WEB_LOOK && js::abs((d - st.d) * c.dir - ANNEX) < ANNEX_HALF + 0.3
}
/// The storeys behind the glass front of the annex (18578, 28727). The upper
/// ones reach over the tracks to `far`, the lowest ends at `inner` beside them.
/// The plan is on the map. The finish away from the street is an estimate.
fn annex(b: &Batch, d: f64, s: f64, front: f64, inner: f64, far: f64, rows: [f64; 2]) {
    let mid = d + s * ANNEX;
    let base = street(b, mid, front);
    let [p, o] = [b.coord(mid, front, base), b.coord(mid, front + s, base)];
    sari::front(b, p, js::atan2(o.x - p.x, o.z - p.z), Lod::Near);
    let (wall, metal) = (0xd4d8d6, 0xb9c2c1);
    let (top, long) = (base + sari::WALL, 2. * ANNEX_HALF);
    let back = front - s * 0.25;
    let foot = rail_foot(&b.course, mid, (back + inner) / 2., -6., js::abs(back - inner), long);
    b.box_(Mat::BASE, mid, (back + inner) / 2., (foot + 6.54) / 2., js::abs(back - inner), 6.54 - foot, long, wall);
    b.box_(Mat::BASE, mid, (back + far) / 2., (6.54 + top) / 2., js::abs(back - far), top - 6.54, long, wall);
    for (x, o) in [(rows[0], -1.), (rows[1], 1.)] {
        let x = x + o * 0.62;
        for u in [-ANNEX_HALF + 0.9, ANNEX_HALF - 0.9] {
            let foot = rail_foot(&b.course, mid + u, x, -3., 0.8, 0.8);
            b.box_(Mat::CEMENT, mid + u, x, (foot + 6.54) / 2., 0.7, 6.54 - foot, 0.7, 0xc9c8c1);
        }
    }
    // Rows of windows on the end away from the hall and over the tracks.
    let (end, deep) = (mid + s * ANNEX_HALF, js::abs(back - far) - 2.4);
    for y in [8.2, top - 1.5] {
        let x = (back + far) / 2.;
        b.box_(Mat::PAINT, end + s * 0.02, x, y, deep, 1.7, 0.06, 0x487676);
        b.box_(Mat::PAINT, mid, far - s * 0.02, y, 0.06, 1.7, long - 1.6, 0x487676);
        let n = js::round(deep / 1.6);
        for i in js::range_to(0., n) {
            b.box_(Mat::STEEL, end + s * 0.06, x + deep * (i / n - 0.5), y, 0.07, 1.7, 0.06, metal);
        }
        for i in js::range_to(0., 8.) {
            b.box_(Mat::STEEL, mid + (long - 1.6) * (i / 8. - 0.5), far - s * 0.06, y, 0.06, 1.7, 0.07, metal);
        }
        for o in [-0.85, 0.85] {
            b.box_(Mat::STEEL, end + s * 0.06, x, y + o, deep + 0.07, 0.08, 0.08, metal);
            b.box_(Mat::STEEL, mid, far - s * 0.06, y + o, 0.08, 0.08, long - 1.53, metal);
        }
    }
    // The thin roof of the front runs on over the building.
    let line = |i: i32, x: f64, h: f64| {
        let u = -7.6 + 1.9 * f64::from(i);
        b.coord(mid + s * u, x, base + sari::roof(u) + h)
    };
    let (from, to) = (front - s * 1.3, far - s * 0.6);
    for i in 0..8 {
        for h in [-0.22, 0.22] {
            b.quad(Mat::BASE, line(i, from, h), line(i + 1, from, h), line(i + 1, to, h), line(i, to, h), metal, 2.);
        }
        b.quad(Mat::BASE, line(i, to, -0.22), line(i + 1, to, -0.22), line(i + 1, to, 0.22), line(i, to, 0.22), metal, 2.);
        let low = |i: i32| b.coord(mid + s * (-7.6 + 1.9 * f64::from(i)).clamp(-ANNEX_HALF, ANNEX_HALF), far, top);
        b.quad(Mat::BASE, low(i), low(i + 1), line(i + 1, far, 0.), line(i, far, 0.), wall, 2.);
    }
    for (i, o) in [(0, -1.), (8, 1.)] {
        b.quad(Mat::BASE, line(i, from, -0.22), line(i, to, -0.22), line(i, to, 0.22), line(i, from, 0.22), metal, 2.);
        let at = |x: f64, y: f64| b.coord(mid + s * o * ANNEX_HALF, x, y);
        let h = base + sari::roof(o * ANNEX_HALF);
        b.quad(Mat::BASE, at(back, top), at(far, top), at(far, h), at(back, h), wall, 2.);
    }
}

/// Arch along the railway, turned down at both ends.
#[allow(clippy::too_many_arguments)]
fn curve(b: &Batch, d: f64, l: f64, r: f64, half: f64, top: f64, edge: u32, wall: u32) {
    let n = 10.;
    let u = |i: f64| (half + 0.8) * (2. * i / n - 1.);
    let y = |i: f64| top + 0.15 + 1.7 * (1. - js::pow(2. * i / n - 1., 2.));
    for i in js::range(0., n) {
        let p = |j: f64, x: f64| b.coord(d + u(j), x, y(j));
        b.quad(Mat::STEEL, p(i, l - 0.6), p(i + 1., l - 0.6), p(i + 1., r + 0.6), p(i, r + 0.6), 0xb7bbb9, 1.);
        b.quad(Mat::STEEL, p(i, r + 0.6), p(i + 1., r + 0.6), p(i + 1., l - 0.6), p(i, l - 0.6), 0xb7bbb9, 1.);
        for x in [l, r] {
            let at = |j: f64, h: f64| b.coord(d + js::max(-half, js::min(half, u(j))), x, h);
            let k = i + 1.;
            b.quad(Mat::BASE, at(i, top - 0.1), at(k, top - 0.1), at(k, y(k)), at(i, y(i)), wall, 1.);
            b.quad(Mat::BASE, at(i, y(i)), at(k, y(k)), at(k, top - 0.1), at(i, top - 0.1), wall, 1.);
            let s = if x == l { -1. } else { 1. };
            let q = |j: f64, h: f64| b.coord(d + u(j), x + s * 0.62, y(j) + h);
            b.quad(Mat::PAINT, q(i, -0.3), q(k, -0.3), q(k, 0.35), q(i, 0.35), edge, 1.);
            b.quad(Mat::PAINT, q(i, 0.35), q(k, 0.35), q(k, -0.3), q(i, -0.3), edge, 1.);
        }
    }
    for o in [-1., 1.] {
        b.box_(Mat::PAINT, d + o * (half + 0.8), (l + r) / 2., top + 0.18, r - l + 1.2, 0.65, 0.1, edge);
    }
}

/// Glazed lift at Songdo.
fn tower(b: &Batch, d: f64, x: f64, foot: f64, top: f64) {
    let (h, w) = (top + 1.2, 3.4);
    b.box_(Mat::GLASS, d, x, (foot + h) / 2., w, h - foot, w, 0x7fc2bb);
    for o in [-1., 1.] {
        for k in [-1., 1.] {
            b.box_(Mat::STEEL, d + o * w / 2., x + k * w / 2., (foot + h) / 2., 0.18, h - foot, 0.18, 0xb9c4c2);
        }
    }
    for y in js::upto(foot + 2.5, h, 2.5) {
        b.box_(Mat::STEEL, d, x, y, w + 0.1, 0.12, w + 0.1, 0xb9c4c2);
    }
    b.box_(Mat::BASE, d, x, h + 0.12, w + 0.4, 0.24, w + 0.4, 0xcfd2d0);
    for i in js::range(0., 4.) {
        b.pole(Mat::BASE, d, x, h + 0.6 + i * 0.85, 1.15 - i * 0.2, 0.7, if i % 2. != 0. { 0xd4d6d4 } else { 0xc3c6c8 });
    }
    b.pole(Mat::STEEL, d, x, h + 5., 0.07, 3., 0x8f9698);
}

/// Escalators of exit 1 at Sari under an ochre portal on green legs.
fn escalators(b: &Batch, board: Mat, d: f64, x: f64, s: f64) {
    let out = x + s * 11.;
    let y = street(b, d, out);
    let (top, half) = (7.54, 3.3);
    let (ochre, green) = (0xc98f45, 0x2f8070);
    let rise = top - y;
    let p = |u: f64, q: f64, h: f64| b.coord(d + u, q, h);
    // Two moving stairs and a fixed one climb to the hall above the tracks.
    let steps = 24.;
    for i in js::range(0., steps) {
        let t = (i + 0.5) / steps;
        let q = out - s * (1.6 + t * 9.2);
        let h = y + rise * t * 0.62;
        for (u, w, c) in [(-2., 1.05, 0x3b3f41), (-0.55, 1.05, 0x3b3f41), (1.65, 2.5, 0xb4b2aa)] {
            // The bodies of the escalators stay below their own steps.
            let h = if w < 2. { js::max(y, h - 0.35) } else { h };
            b.box_(Mat::BASE, d + u, q, h / 2. + y / 2. - 0.1, 9.2 / steps + 0.02, h - y + 0.2, w, c);
        }
    }
    let climb = |t: f64, u: f64, h: f64| p(u, out - s * (1.6 + t), y + h);
    Rig { b, at: &climb }.escalators(&Steps::over(9.2, rise * 0.62, true), &[-2., -0.55], 0.94, &[-2.54, -1.46, -1.09, -0.01], Side::Tint(0x2f7a62));
    let foot = Rig { b: b, at: &climb };
    let lanes = keep_right(&foot, &[-2., -0.55]);
    // An estimate after 18687.
    Gates { posts: Posts::White, lanes: &lanes, half: 0.54, outer: 0.54, before: [1.45, 0.], print: 0.45, lift: SHEET - PRINT, studs: false }.foot(&foot);
    for u in [0.3, 2.95] {
        let a = p(u, out - s * 1.2, y + 0.95);
        let c = p(u, out - s * 10.8, y + rise * 0.62 + 0.95);
        b.rod(Mat::STEEL, a, c, 0.045, 0xb9bdbd, 0.);
    }
    for o in [-1., 1.] {
        b.box_(Mat::GLASS, d + o * half, x + s * 5.6, y + 2.7, 10.8, 5.2, 0.08, 0x7fb5a6);
        for q in [0.4, 4., 7.6] {
            b.box_(Mat::PAINT, d + o * half, x + s * q, y + 2.7, 0.24, 5.4, 0.24, green);
        }
        b.rod(Mat::PAINT, p(o * half, out - s * 0.4, y), p(o * (half - 0.9), out - s * 0.4, y + 4.9), 0.17, green, 0.);
    }
    b.box_(Mat::GLASS, d, x + s * 5.4, y + 5.35, 10., 0.08, 2. * half, 0x8fc4b5);
    b.box_(Mat::PAINT, d, out - s * 0.7, y + 5.5, 1.9, 1.35, 2. * half + 1.7, ochre);
    gate_board(b, board, d, out + s * 0.3, y + 5.55, 5.8, s);
}

/// Height on a polyline of distance and height.
fn level(line: &[[f64; 2]], u: f64) -> f64 {
    let i = line.iter().position(|q| q[0] >= u).map_or(1, |i| i.max(1));
    let ([a, y], [c, h]) = (line[i - 1], line[i]);
    y + (h - y) * js::max(0., js::min(1., (u - a) / (c - a)))
}

/// Yamok. A yellow roof edge climbs across the street front. Pale walls and
/// blue glass lie below it, with an orange block and the lift shaft behind.
fn yamok(b: &Batch, st: &Platform, labels: &Signs, l: f64, r: f64, hi: f64, lo: f64) {
    const PATH: [[f64; 2]; 9] =
        [[-28., 1.], [-22., 3.9], [-15., 6.9], [-7., 9.6], [2., 11.8], [11., 13.5], [20., 14.8], [28., 15.6], [33.4, 15.8]];
    const WAVE: [[f64; 2]; 6] = [[2., 10.6], [9., 9.4], [16., 7.4], [23., 4.6], [28., 2.2], [33., 0.6]];
    let dir = b.course.dir;
    let s = dir;
    let near = if s > 0. { r } else { l };
    let width = 15.4;
    let half = 32.;
    let top = 13.6;
    let at = |q: f64| near + s * q;
    let d = |u: f64| st.d + dir * u;
    let foot = rail_foot(&b.course, st.d, at(width / 2.), -3., width, 2. * half);
    let ground = street(b, st.d, at(width));
    if js::abs(hi - lo) < 1. {
        return;
    }
    let x = at(width);
    let (pale, orange, blue, mullion, yellow) = (0xd9d7cf, 0xd9793f, 0x1b4a9c, 0xb9c6d6, 0xd8bd3c);
    let eave = |u: f64| ground + level(&PATH, js::min(33.3, js::max(-28., u)));
    let roof = |u: f64| js::max(top - if u > 0. { u * 0.14 } else { 0. }, if u > -10. { eave(u) + 0.8 } else { 0. });
    let sill = |u: f64| ground + level(&WAVE, js::min(32., js::max(2., u)));
    // Panel between two curves on the plane q, facing the street.
    let panel = |key: Mat, u: f64, v: f64, low: &dyn Fn(f64) -> f64, high: &dyn Fn(f64) -> f64, q: f64, color: u32| {
        let n = js::ceil((v - u) / 3.);
        for i in js::range(0., n) {
            let a = u + (v - u) * i / n;
            let c = u + (v - u) * (i + 1.) / n;
            b.quad(
                key,
                b.coord(d(a), q, low(a)),
                b.coord(d(c), q, low(c)),
                b.coord(d(c), q, js::max(low(c), high(c))),
                b.coord(d(a), q, js::max(low(a), high(a))),
                color,
                1.6,
            );
        }
    };
    let base = |_: f64| foot;
    // Core behind the street face, stepped down under the sloping roof.
    b.box_(Mat::BASE, d(-13.5), at(width / 2. - 0.3), (foot + top - 0.2) / 2., width - 0.7, top - 0.2 - foot, 31., pale);
    b.box_(Mat::BASE, d(16.8), at(width / 2. - 1.3), (foot + 9.) / 2., width - 2.7, 9. - foot, 29.6, blue);
    panel(Mat::BASE, -29., 2., &base, &|u| js::min(eave(u), roof(u)), x, pale);
    panel(Mat::BASE, 2., 32., &base, &sill, x, pale);
    panel(Mat::BASE, 2., 32., &sill, &eave, x - s * 0.1, blue);
    panel(Mat::GLASS, 2., 32., &sill, &eave, x, 0x2f66c0);
    panel(Mat::BASE, -29., -17., &eave, &|_| top, x, orange);
    panel(Mat::BASE, -17., -6., &eave, &|_| top - 0.3, x - s * 0.1, blue);
    panel(Mat::GLASS, -17., -6., &eave, &|_| top - 0.3, x, 0x2f66c0);
    panel(Mat::BASE, -1.6, 14., &eave, &roof, x - s * 2.4, orange);
    panel(Mat::BASE, 2., 32., &|_| 9., &roof, at(0.1), pale);
    // Joints of the cladding and the staggered window grid.
    for y in js::upto(ground + 1.4, top, 1.4) {
        // Each course ends where the yellow edge or the glass begins.
        let start = js::range(-29., -6.2).take_while(|q| eave(*q) < y).last().unwrap_or(-29.);
        let stop = js::range(2., 31.).find(|q| sill(*q) < y).unwrap_or(31.);
        for (a, e, hidden) in [(start, -6.2, false), (-1.4, stop, eave(-1.4) < y)] {
            if !hidden && e - a > 1. {
                b.box_(Mat::STEEL, d((a + e) / 2.), x + s * 0.004, y, 0.01, 0.025, e - a, 0xb0aea6);
            }
        }
    }
    for u in js::upto(2.4, 32., 1.35) {
        let (y, h) = (sill(u), eave(u));
        b.box_(Mat::STEEL, d(u), x + s * 0.03, (y + h) / 2., 0.1, h - y, 0.07, mullion);
        let first = js::ceil((y - ground) / 2.3) * 2.3 + (js::round(u / 1.35) % 3.) * 0.75 + ground;
        for q in js::upto(first, h - 0.3, 2.3) {
            b.box_(Mat::STEEL, d(u + 0.67), x + s * 0.03, q, 0.08, 0.06, 1.35, mullion);
        }
    }
    for u in js::through(-17., -6., 1.1) {
        let y = eave(u);
        if y < top - 0.6 {
            b.box_(Mat::STEEL, d(u), x + s * 0.03, (y + top - 0.3) / 2., 0.1, top - 0.3 - y, 0.07, mullion);
        }
    }
    // Roof, with a flat part over the hall and a slope behind the edge.
    let cuts: Vec<f64> = [-29.].into_iter().chain(js::upto(-2., 32., 4.)).collect();
    for (i, &u) in cuts.iter().enumerate() {
        let v = cuts.get(i + 1).copied().unwrap_or(32.);
        b.quad(
            Mat::BASE,
            b.coord(d(u), at(0.), roof(u) + 0.1),
            b.coord(d(v), at(0.), roof(v) + 0.1),
            b.coord(d(v), x, roof(v) + 0.1),
            b.coord(d(u), x, roof(u) + 0.1),
            0xb8bab6,
            1.6,
        );
    }
    let out = x + s * 2.2;
    for w in PATH.windows(2) {
        let (u, v) = (w[0][0], w[1][0]);
        let p = |t: f64, q: f64, k: f64| b.coord(d(t), q, eave(t) + k);
        b.quad(Mat::PAINT, p(u, out, 0.), p(v, out, 0.), p(v, out, 0.9), p(u, out, 0.9), yellow, 1.);
        b.quad(Mat::PAINT, p(u, out, 0.9), p(v, out, 0.9), p(v, x - s * 0.4, 0.9), p(u, x - s * 0.4, 0.9), 0xcdb23c, 1.);
        b.quad(Mat::PAINT, p(u, out - s * 0.5, 0.12), p(v, out - s * 0.5, 0.12), p(v, x, 0.12), p(u, x, 0.12), 0xb39a35, 1.);
    }
    for u in js::upto(-26., 33., 1.6) {
        b.box_(Mat::PAINT, d(u), x + s * 1., eave(u) - 0.1, 2., 0.45, 0.16, yellow);
    }
    // End wall towards Eocheon or Sari: glass between white posts.
    let end = eave(32.) - 0.1;
    b.box_(Mat::GLASS, d(32.), at(width / 2.), (ground + end) / 2., width, end - ground, 0.1, 0x2f66c0);
    for i in js::range_to(0., 8.) {
        let (w, color) = if i % 8. != 0. { (0.08, mullion) } else { (0.5, 0xe4e4df) };
        b.box_(Mat::STEEL, d(32.06), at(width * i / 8.), (ground + end) / 2., w, end - ground, 0.14, color);
    }
    for y in js::upto(ground + 2.2, end, 2.2) {
        b.box_(Mat::STEEL, d(32.06), at(width / 2.), y, width, 0.07, 0.12, mullion);
    }
    b.face(labels.exterior, d(32.16), at(width - 5.), end - 2.2, 8.6 * 1.25, 1.72 * 1.25, if dir > 0. { PI } else { 0. }, WHITE, 0.);
    // Lift shaft crossing the yellow edge.
    b.box_(Mat::BASE, d(-3.8), x + s * 0.5, (foot + top + 2.) / 2., 2.6, top + 2. - foot, 3.7, blue);
    b.box_(Mat::GLASS, d(-3.8), x + s * 0.55, (foot + top + 2.) / 2., 2.7, top + 2. - foot, 3.9, 0x2f66c0);
    for o in [-1., 1.] {
        b.box_(Mat::BASE, d(-3.8 + o * 2.), x + s * 1.2, (foot + top + 2.2) / 2., 1.5, top + 2.2 - foot, 0.3, 0xe1e1dc);
    }
    for y in js::upto(ground + 2.2, top + 2., 2.2) {
        b.box_(Mat::STEEL, d(-3.8), x + s * 1.92, y, 0.07, 0.09, 3.8, 0xd7dde2);
    }
    b.box_(Mat::BASE, d(-3.8), x + s * 0.5, top + 2.3, 3.4, 0.3, 4.7, 0xd9dad6);
    // Open white frame at the far end.
    for q in [0., width - 0.4] {
        for u in [-33.4, -29.4] {
            b.box_(Mat::BASE, d(u), at(q), (foot + top - 1.) / 2., 0.6, top - 1. - foot, 0.6, 0xe1e1dc);
        }
    }
    for y in [ground + 4.8, ground + 9.4, top - 0.9] {
        b.box_(Mat::BASE, d(-31.4), at(width / 2.), y, width, 0.5, 4.6, 0xe1e1dc);
    }
    // Covered pavement along the road, with the entrance at the far end.
    b.box_(Mat::BASE, st.d, x + s * 4.3, ground + 3.1, 2.6, 0.14, 2. * half + 4., 0x54575a);
    for u in js::through(-half, half, 4.6) {
        b.pole(Mat::STEEL, d(u), x + s * 5.2, ground + 1.55, 0.06, 3.1, 0x54575a);
    }
    b.box_(Mat::GLASS, d(26.), x + s * 0.08, ground + 1.7, 0.12, 3., 8., 0x36567e);
    gate_board(b, labels.entrance, d(26.), x + s * 0.24, ground + 3.6, 5.6, s);
    letters(b, labels.exterior, d(-23.4), x + s * 0.12, top - 2.2, 1.6, s);
    pave(b, st.d - half - 4., st.d + half + 4., x, x + s * 6.4, &SLAB);
}

/// Darwol. A window strip runs between an orange band and a pale fascia over
/// the retaining wall. 553259151: the ticket hall stands below, on one side.
#[allow(clippy::too_many_arguments)]
/// The round columns of Darwol stand nearer to the doors, with the escalators between them
/// and the wall (#216, #24745, #25053). The share of the width is an estimate.
pub fn darwol_row(left: f64, right: f64, fence: f64) -> f64 {
    (left + right) / 2. - fence * 0.15 * (right - left)
}
/// How much higher both edges of the roof lie than the girder over the columns, an estimate.
const DARWOL_RISE: f64 = 0.4;
/// The roof is lowest over its columns and rises to both edges (#216, #25053, #33754).
#[allow(clippy::too_many_arguments)]
pub fn darwol_roof(b: &Batch, a: f64, z: f64, x: f64, [lo, hi]: [f64; 2], y: f64, sheet: u32, steel: u32, fascia: u32) {
    let top = y + DARWOL_RISE;
    for [edge, s] in [[lo, -1.], [hi, 1.]] {
        let skin = [P(edge, top + 0.26), P(x, y + 0.26)];
        b.sweep(open_concrete::sheet(b, &skin), a, z, &skin, 0x858c8c, 1., 3.2);
        b.sweep(Mat::BASE, a, z, &[P(edge, top), P(x, y)], sheet, 1., 3.2);
        b.sweep(Mat::PAINT, a, z, &[P(edge, top - 0.08), P(edge, top + 0.28), P(edge - s * 0.07, top + 0.28)], fascia, 1., 3.2);
        for t in [0.3, 0.55, 0.8] {
            let (q, h) = (x + (edge - x) * t, y + DARWOL_RISE * t);
            b.sweep(Mat::STEEL, a, z, &[P(q - 0.04, h), P(q - 0.04, h - 0.1), P(q + 0.04, h - 0.1), P(q + 0.04, h)], steel, 1., 3.2);
        }
        for d in [a, z] {
            cross_beam(b, Mat::PAINT, d, edge, top + 0.1, x, y + 0.1, 0.12, 0.34, fascia);
        }
    }
    b.sweep(Mat::STEEL, a, z, &[P(x - 0.13, y), P(x - 0.13, y - 0.3), P(x + 0.13, y - 0.3), P(x + 0.13, y)], steel, 1., 3.2);
}
/// Beams from the girder up to both edges.
pub fn darwol_beams(b: &Batch, d: f64, x: f64, [lo, hi]: [f64; 2], y: f64, steel: u32) {
    for edge in [lo, hi] {
        cross_beam(b, Mat::STEEL, d, x, y - 0.13, edge, y + DARWOL_RISE - 0.09, 0.16, 0.22, steel);
    }
}

fn darwol(b: &Batch, st: &Platform, labels: &Signs, a: f64, z: f64, f: f64, lo: f64, hi: f64) {
    let dir = b.course.dir;
    let clay = 0xbd8f64;
    let pale = 0xc7b48f;
    let frame = 0xe1e2de;
    let sill = f + 0.95;
    let head = f + 2.95;
    let top = 5.45;
    for s in [-1., 1.] {
        let x = if s < 0. { lo } else { hi };
        let q = x - s * 0.14;
        b.sweep(Mat::CEMENT, a, z, &[P(x + s * 0.05, -7.), P(x + s * 0.05, -0.9)], 0xb7b2a8, 2.4, 3.2);
        b.sweep(Mat::BASE, a, z, &[P(x + s * 0.1, -0.9), P(x + s * 0.1, sill), P(q, sill), P(q, f)], clay, 1.6, 3.2);
        b.sweep(Mat::BASE, a, z, &[P(q - s * 0.01, f), P(q - s * 0.01, sill)], 0xdedfda, 1.6, 3.2);
        b.sweep(Mat::GLASS, a, z, &[P(x, sill), P(x, head)], 0xa9c4cb, 1., 3.2);
        b.sweep(Mat::BASE, a, z, &[P(x + s * 0.12, head), P(x + s * 0.12, top), P(x - s * 0.5, top)], pale, 1.6, 3.2);
        b.sweep(Mat::BASE, a, z, &[P(q, 4.7), P(q, head)], 0xdedfda, 1.6, 3.2);
        for y in [sill, (sill + head) / 2. + 0.35, head - 0.07] {
            b.sweep(Mat::PAINT, a, z, &[P(q - s * 0.02, y), P(q - s * 0.02, y + 0.07), P(x + s * 0.12, y + 0.07)], frame, 1., 3.2);
        }
        let n = js::round((z - a) / 1.5);
        for i in js::range_to(0., n) {
            let (w, l) = if i % 4. != 0. { (0.16, 0.08) } else { (0.34, 0.2) };
            b.box_(Mat::PAINT, a + (z - a) * i / n, x, (sill + head) / 2., w, head - sill, l, frame);
        }
        for i in js::through(0., n, 2.) {
            b.box_(Mat::STEEL, a + (z - a) * i / n, x + s * 0.104, (sill - 0.9) / 2., 0.008, sill + 0.9, 0.02, 0x8c6b4a);
        }
    }
    let s = dir;
    let near = (if s > 0. { hi } else { lo }) + s * 0.3;
    let half = 26.;
    let width = 27.;
    let foot = rail_foot(&b.course, st.d, near + s * width / 2., -6., width, 2. * half);
    let h = foot + 7.4;
    let d = |u: f64| st.d + dir * u;
    if foot > -3. {
        return;
    }
    let ground = street(b, st.d, near + s * width);
    // Straight sides and back with a bowed street front. The clay wall rises
    // above a white eave, and tall windows stand between clay piers below.
    let bow = |u: f64| width - 4.6 + 4.6 * js::sqrt(js::max(0., 1. - js::pow(u / (half + 7.), 2.)));
    let at = |u: f64, out: f64| near + s * (bow(u) + out);
    let n = 14.;
    let cut = |i: f64| -half + 2. * half * i / n;
    // White eave, widest at the middle of the front.
    let reach = |q: f64| 0.6 + 2.4 * js::cos(q / half * PI / 2.);
    for i in js::range(0., n) {
        let (u, v) = (cut(i), cut(i + 1.));
        let a = |q: f64, y: f64, out: f64| b.coord(d(q), at(q, out), y);
        let wide = |key: Mat, low: f64, high: f64, out: f64, c: u32| {
            b.quad(key, a(u, low, out), a(v, low, out), a(v, high, out), a(u, high, out), c, 1.6);
        };
        wide(Mat::BASE, ground + 4., h, 0., clay);
        if u >= -half + 4. && v <= half - 7. {
            wide(Mat::BASE, foot, ground + 4., -1.6, 0x4a4d4b);
            wide(Mat::GLASS, ground, ground + 4., -0.5, 0x7e8f8d);
            for k in js::range(0., 4.) {
                let q = u + (v - u) * k / 4.;
                b.box_(Mat::STEEL, d(q), at(q, -0.42), ground + 2., 0.1, 4., 0.07, 0xcfd3d2);
            }
            for y in [1.1, 2.4, 3.4] {
                b.rod(Mat::STEEL, a(u, ground + y, -0.42), a(v, ground + y, -0.42), 0.03, 0xcfd3d2, 0.);
            }
            b.box_(Mat::BASE, d(u), at(u, -0.35), ground + 2., 1.1, 4.1, 0.75, clay);
        } else {
            wide(Mat::BASE, foot, ground + 4., 0., clay);
        }
        for y in js::upto(ground + 4.9, h, 1.1) {
            b.rod(Mat::STEEL, a(u, y, 0.006), a(v, y, 0.006), 0.012, 0x8c6b4a, 0.);
        }
        b.box_(Mat::STEEL, d(u), at(u, 0.006), (ground + 4. + h) / 2., 0.014, h - ground - 4., 0.025, 0x8c6b4a);
        let e = |q: f64, y: f64| b.coord(d(q), at(q, reach(q)), y);
        b.quad(Mat::BASE, e(u, ground + 4.5), e(v, ground + 4.5), a(v, ground + 4.5, 0.), a(u, ground + 4.5, 0.), 0xe2ded2, 1.);
        b.quad(Mat::BASE, e(u, ground + 4.1), e(v, ground + 4.1), a(v, ground + 4.1, 0.), a(u, ground + 4.1, 0.), 0xd2cec3, 1.);
        b.quad(Mat::BASE, e(u, ground + 4.1), e(v, ground + 4.1), e(v, ground + 4.5), e(u, ground + 4.5), 0xe8e4d9, 1.);
        b.quad(Mat::BASE, b.coord(d(u), near, h), b.coord(d(v), near, h), a(v, h, 0.), a(u, h, 0.), 0x9a9a94, 1.6);
        b.quad(Mat::PAINT, a(u, h, 0.04), a(v, h, 0.04), a(v, h + 0.3, 0.04), a(u, h + 0.3, 0.04), 0xa07a54, 1.);
    }
    for o in [-1., 1.] {
        let q = o * half;
        let w = bow(q);
        b.box_(Mat::BASE, d(q), near + s * w / 2., (foot + h + 0.3) / 2., w, h + 0.3 - foot, 0.3, clay);
        for y in js::upto(ground + 1.1, h, 1.1) {
            b.box_(Mat::STEEL, d(q + o * 0.155), near + s * w / 2., y, w, 0.025, 0.01, 0x8c6b4a);
        }
    }
    // Door in the end wall below the station board.
    let e = half + 0.2;
    let door = near + s * (bow(half) - 4.);
    b.box_(Mat::GLASS, d(e), door, ground + 1.35, 1.9, 2.6, 0.12, 0x7e8f8d);
    b.box_(Mat::PAINT, d(e + 0.4), door, ground + 2.85, 2.9, 0.2, 1., 0xb0835a);
    b.face(labels.entrance, d(e + 0.02), door, ground + 3.6, 4.8, 0.6, if dir > 0. { PI } else { 0. }, WHITE, 0.);
    pylon(b, labels.pylon, d(half - 3.), at(half - 3., 4.6), 7.4);
    pave(b, st.d - half - 2., st.d + half + 2., near + s * (width - 3.), near + s * (width + 7.), &SLAB);
}

/// Namdong Induspark. Frosted glass carries the name above both entrances,
/// held by five triangular lattice masts.
fn namdong(b: &Batch, st: &Platform, labels: &Signs, lo: f64, hi: f64) {
    let half = NAMDONG_HALF;
    let wall = 0xdcd8cd;
    let d = st.d;
    let dir = b.course.dir;
    for s in [-1., 1.] {
        let p = if s < 0. { lo } else { hi };
        let beyond = s == -dir;
        let x = p + s * namdong_out(dir, s);
        let foot = rail_foot(&b.course, d, x, -6., 2., 2. * half);
        if foot > -3. {
            continue;
        }
        if beyond {
            b.box_(Mat::CEMENT, d, x - s * 4.6, -1.05, 7.8, 0.5, 2. * half, 0x9d9b94);
        }
        b.box_(Mat::BASE, d, x - s * 0.35, (-3. + 0.2) / 2., 0.7, 3.2, 2. * half, wall);
        for y in js::upto(-2.4, 0.2, 0.8) {
            b.box_(Mat::STEEL, d, x + s * 0.004, y, 0.01, 0.025, 2. * half, 0xb1ada3);
        }
        b.box_(Mat::GLASS, d, x + s * 0.25, 3.5, 0.08, 6.4, 2. * half - 1., 0xb9d5cc);
        b.box_(Mat::GLASS, d, x + s * 0.24, 1.2, 0.1, 1.8, 2. * half - 1., 0x8fb9ac);
        for y in js::upto(0.4, 6.8, 0.8) {
            b.box_(Mat::STEEL, d, x + s * 0.33, y, 0.06, 0.05, 2. * half - 1., 0xdfe5e2);
        }
        for i in js::range_to(0., 26.) {
            b.box_(Mat::STEEL, d - half + 0.5 + i * (2. * half - 1.) / 26., x + s * 0.33, 3.5, 0.06, 6.4, 0.05, 0xdfe5e2);
        }
        for i in js::range(0., 5.) {
            mast(b, d - half + 3. + i * (2. * half - 6.) / 4., x + s * 0.42, s);
        }
        // Recessed doors under a yellow canopy.
        b.box_(Mat::GLASS, d, x - s * 2.6, (foot - 3.) / 2., 0.12, -3. - foot, 30., 0x4d6865);
        for i in js::range_to(0., 12.) {
            b.box_(Mat::STEEL, d - 15. + i * 2.5, x - s * 2.5, (foot - 3.) / 2., 0.1, -3. - foot, 0.08, 0xcfd3d1);
        }
        for i in js::range_to(0., 6.) {
            b.box_(Mat::BASE, d - 24. + i * 8., x - s * 0.6, (foot - 3.) / 2., 1.3, -3. - foot, 1.4, wall);
        }
        b.box_(Mat::PAINT, d, x + s * 0.9, -2.75, 1.9, 0.5, 31., 0xd9ab3b);
        // Both fronts carry the name at the Hogupo end: on the left at exit 2 and
        // on the right at exit 1 (25257 and 25258).
        gate_board(b, labels.entrance, d - dir * 5., x + s * 1.92, -2.72, 7.2, s);
        letters(b, labels.exterior, d - dir * (half - 9.), x + s * 0.42, 4.6, 1.7, s);
        let [from, to, u, v] = namdong_yard(st, x, s);
        pave(b, from, to, u, v, &BRICK);
    }
}
const NAMDONG_HALF: f64 = 27.;
/// From the station to the wall. Four sidings lie between the platform and
/// exit 1, up to 25 m from the running line, so that front stands beyond them.
fn namdong_out(dir: f64, s: f64) -> f64 {
    if s == -dir { 17.9 } else { 0.9 }
}
fn namdong_yard(st: &Platform, x: f64, s: f64) -> [f64; 4] {
    [st.d - NAMDONG_HALF, st.d + NAMDONG_HALF, x - s * 2.4, x + s * 18.]
}
/// The brick on one side of Namdong Induspark for a place outside the station:
/// from and to along the line, then across it.
pub fn namdong_paving(c: &Course, st: &Platform, s: f64) -> [f64; 4] {
    let reach = js::max(st.edge + st.width.unwrap_or(5.8), 2.36 - siding_at(c, st.d)) + namdong_out(c.dir, s);
    namdong_yard(st, if s < 0. { -reach } else { gap_at(c, st.d) + reach }, s)
}

fn mast(b: &Batch, d: f64, x: f64, s: f64) {
    let y = -0.4;
    let h = 6.2;
    let tip = b.coord(d, x + s * 0.5, 9.4);
    let white = 0xeceeec;
    let foot = [[-0.55, 0.05], [0.55, 0.05], [0., 1.05]];
    let p = |i: usize, k: f64| b.coord(d + foot[i % 3][0], x + s * foot[i % 3][1], y + k);
    for i in 0..3 {
        b.rod(Mat::PAINT, p(i, 0.), p(i, h), 0.055, white, 0.);
        b.rod(Mat::PAINT, p(i, h), tip, 0.045, white, 0.);
        for k in 0..4 {
            let u = h * k as f64 / 4.;
            let v = h * (k + 1) as f64 / 4.;
            let (near, far) = if k % 2 != 0 { (i, i + 1) } else { (i + 1, i) };
            b.rod(Mat::PAINT, p(i, v), p(i + 1, v), 0.03, white, 0.);
            b.rod(Mat::PAINT, p(near, u), p(far, v), 0.03, white, 0.);
        }
    }
}
