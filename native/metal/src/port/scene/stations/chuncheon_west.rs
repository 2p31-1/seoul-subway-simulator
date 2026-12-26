//! 춘천역 서쪽 2번 출구: 선로 위 역사에서 측선을 넘어오는 흰 통로, 지붕 덮인 계단, 유리 승강기 탑,
//! 붉은 벽돌 마당.
//!
//! 모양은 남쪽 마당에서 찍은 사진 25276에서 읽었다. 선로를 가로지르는 자리는 지도의 출구 점이고,
//! 선로를 따라서는 공용 역사의 가운데에 맞춘다. 치수는 계단 난간과 문으로 어림했다. 걸어 들어갈 수는
//! 없다.
use super::bridge_hall::deck_reach;
use super::house_parts::*;
use super::name_band::name_print;
use crate::course::Platform;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::avenue_trees;
use crate::scene::geometry::{Batch, random};
use crate::scene::props::trees_kr::Species;
use crate::scene::turnout::platform_access;
use crate::scene::verge::verge_land;
use crate::scene::wayside::cross_section;
use std::cell::{Cell, RefCell};

/// Small matt blocks. Four pictures of them fill a field of the square.
const BLOCKS: Mat = if WEB_LOOK { mat("paving-open") } else { mat("paving-block") };
/// The exit on the map.
const EXIT: [f64; 2] = [65262.8, -35373.73];
/// Floor of the hall over the tracks, above the rail.
const FLOOR: f64 = 7.62;
const PANEL: u32 = 0xdfe2df;
const GREEN: u32 = 0x3a574d;
const GLASS: u32 = 0x8ea9a3;
const FRAME: u32 = 0x4d5a55;
const SHEET: u32 = 0x9aa19f;

/// Edge of the roof over the tracks, dark green in 25276 and 25618.
pub fn roof_edge(line: &str, code: &str) -> Option<u32> {
    (!WEB_LOOK && line.starts_with("Kf") && code == "P140").then_some(GREEN)
}

/// `lo` and `hi` are the ends of the hall across the tracks.
pub fn exit_two(b: &Batch, st: &Platform, lo: f64, hi: f64) {
    let c = &b.course;
    if roof_edge(&c.line.code, &st.stop.code).is_none() {
        return;
    }
    let Some([from, to]) = deck_reach(c, st) else { return };
    let Some(land) = verge_land(c) else { return };
    let Some(ground) = land.ground.as_ref() else { return };
    let d = platform_access(c, st) + (from + to) / 2.;
    // The west has the smaller x of the world.
    let ends = [lo - 1.3, hi + 1.3];
    let [p, q] = ends.map(|x| b.coord(d, x, 0.));
    let (wall, side) = if p.x < q.x { (ends[0], -1.) } else { (ends[1], 1.) };
    let foot = b.coord(d, wall, 0.);
    let next = b.coord(d, wall + side, 0.);
    let frame = c.frame(d);
    let along = [frame.dx * c.dir, frame.dz * c.dir];
    // u runs north along the tracks and v west from the wall of the hall. y is
    // counted from the rail.
    let s = &Site {
        b,
        stop: &st.stop,
        exits: &["2"],
        x: foot.x,
        z: foot.z,
        base: foot.y,
        along,
        out: [next.x - foot.x, next.z - foot.z],
        yaw: js::atan2(along[0], along[1]),
        d,
        q: wall,
        s: side,
        turned: false,
        rail: foot.y,
        half: Cell::new(0.),
        front: Cell::new(0.),
        blocks: RefCell::default(),
        slopes: RefCell::default(),
    };
    let level = |u: f64, v: f64| {
        let p = s.at([u, v, 0.]);
        ground(p.x, p.z) - s.base
    };
    let street = |u: f64, v: f64| {
        let p = s.at([u, v, 0.]);
        land.street.as_ref().is_some_and(|street| street(p.x, p.z))
    };
    let clear = |u: f64, v: f64, r: f64| {
        let p = s.at([u, v, 0.]);
        land.rail_pier_clear.as_ref().is_none_or(|clear| clear(p.x, p.z, r))
    };
    let mapped = (cross_section(c, EXIT[0], EXIT[1], st.d).1 - wall) * side;
    // Keep the stairs off the road beyond, which is drawn wider than it is.
    let plan = |door: f64| {
        let low = level(SOUTH, door);
        let run = (FLOOR - low - STEPS) * 1.72;
        (low, run, door + ROOM / 2. + run)
    };
    let fits = |door: f64| {
        let (_, _, top) = plan(door);
        [-9., SOUTH, NORTH].iter().all(|&u| !street(u, door) && !street(u, top + LANDING + 3.8)) && clear(SOUTH, door - ROOM / 2., 1.)
    };
    let Some(door) = js::through(0., 14., 1.).map(|k| mapped - k).find(|&door| door > 5. && fits(door)) else { return };
    let (low, run, top) = plan(door);
    if !(9. ..26.).contains(&run) {
        return;
    }
    corridor(s, top + LANDING, &level, &clear);
    flight(s, door + ROOM / 2., top, low + STEPS);
    room(s, door, low);
    tower(s, top + LANDING + 1.75, low);
    court(s, door, &level, &|u, v| !street(u, v) && clear(u, v, 2.));
}
/// Faces of the corridor, and the outer wall of the stairs along its south side.
const NORTH: f64 = 2.2;
const INNER: f64 = -2.2;
const SOUTH: f64 = -5.4;
/// Length of the glass room at the foot, its floor above the square, and the
/// landing at the head of the stairs.
const ROOM: f64 = 5.;
const STEPS: f64 = 0.72;
const LANDING: f64 = 3.4;

fn both(s: &Site, color: u32, p: [Spot; 4]) {
    s.quad(color, &p);
    s.quad(color, &[p[3], p[2], p[1], p[0]]);
}
/// White panels between a sill and a dark green edge, with a few square windows.
fn corridor(s: &Site, end: f64, level: &dyn Fn(f64, f64) -> f64, clear: &dyn Fn(f64, f64, f64) -> bool) {
    let (under, eave) = (FLOOR - 1.1, FLOOR + 3.5);
    let mid = end / 2.;
    s.box_(Mat::BASE, 0., mid, (under + eave) / 2., NORTH - INNER, end, eave - under, PANEL);
    s.box_(Mat::BASE, 0., mid, eave + 0.17, NORTH - INNER + 0.7, end + 0.5, 0.34, GREEN);
    s.box_(Mat::BASE, 0., mid, eave + 0.37, NORTH - INNER + 0.3, end + 0.1, 0.08, 0xa9aeab);
    for (u, o) in [(NORTH, 1.), (INNER, -1.)] {
        for y in [under + 0.55, FLOOR + 1.1, FLOOR + 2.3] {
            s.box_(Mat::BASE, u, mid, y, 0.03, end, 0.035, 0xa4a9a7);
        }
        for v in js::upto(1.2, end, 1.2) {
            s.box_(Mat::BASE, u, v, (under + eave) / 2., 0.03, 0.035, eave - under, 0xa4a9a7);
        }
        // In pairs, far apart.
        for v in js::upto(4.2, end - 5., 9.6) {
            for v in [v, v + 2.4] {
                s.box_(Mat::PAINT, u + o * 0.02, v, FLOOR + 1.7, 0.06, 1.1, 0.95, 0xe3e8e8);
                s.box_(Mat::PAINT, u + o * 0.05, v, FLOOR + 1.7, 0.04, 0.94, 0.8, 0x3f6e70);
            }
        }
    }
    // Pairs of posts where no track runs.
    for v in js::upto(3., end, 7.2) {
        if !clear(0., v, 2.8) {
            continue;
        }
        for u in [-1.5, 1.5] {
            let foot = level(u, v) - 0.4;
            s.box_(Mat::BASE, u, v, (foot + under) / 2., 0.6, 0.6, under - foot, 0xc9cbc6);
        }
        s.box_(Mat::BASE, 0., v, under - 0.25, 4.2, 0.7, 0.5, 0xc9cbc6);
    }
}
/// Stairs up to the west between glass, under a ribbed sheet.
fn flight(s: &Site, foot: f64, head: f64, low: f64) {
    let run = head - foot;
    let rise = FLOOR - low;
    let y = |v: f64| low + rise * (v - foot) / run;
    let mid = (SOUTH + INNER) / 2.;
    let steps = js::round(rise / 0.17);
    for i in js::range(0., steps) {
        let v = foot + run * (i + 0.5) / steps;
        let top = low + rise * (i + 1.) / steps;
        s.box_(Mat::GRANITE, mid, v, top - 0.2, INNER - SOUTH - 0.3, run / steps + 0.01, 0.4, if i % 2. != 0. { 0x9b9a94 } else { 0xa6a59f });
    }
    // Panels below the slope reach the ground.
    let base = low - STEPS - 0.5;
    both(s, PANEL, [[SOUTH, foot, base], [SOUTH, head, base], [SOUTH, head, y(head) + 0.15], [SOUTH, foot, y(foot) + 0.15]]);
    let n = js::round(run / 1.3);
    for i in js::range_to(0., n) {
        let v = foot + run * i / n;
        s.box_(Mat::BASE, SOUTH - 0.01, v, (base + y(v)) / 2., 0.03, 0.035, y(v) - base, 0xa4a9a7);
        s.rod([SOUTH - 0.03, v, y(v) + 0.1], [SOUTH - 0.03, v, y(v) + 2.9], 0.05, FRAME);
    }
    let sheet = |color: u32, lift: [f64; 2], u: f64| {
        both(s, color, [[u, foot, y(foot) + lift[0]], [u, head, y(head) + lift[0]], [u, head, y(head) + lift[1]], [u, foot, y(foot) + lift[1]]]);
    };
    sheet(GLASS, [0.15, 2.9], SOUTH);
    sheet(0xe6e8e4, [0., 0.32], SOUTH - 0.04);
    for lift in [1.25, 2.9] {
        s.rod([SOUTH - 0.03, foot, y(foot) + lift], [SOUTH - 0.03, head, y(head) + lift], 0.05, FRAME);
    }
    // The roof goes on level over the landing.
    let [from, to] = [SOUTH - 0.35, INNER + 0.1];
    let slab = |a: Spot, b: Spot| {
        for (o, color) in [(0., SHEET), (-0.16, 0xd5d8d4)] {
            both(s, color, [[from, a[1], a[2] + o], [to, a[1], a[2] + o], [to, b[1], b[2] + o], [from, b[1], b[2] + o]]);
        }
        both(s, 0x7d8583, [[from, a[1], a[2] - 0.16], [from, b[1], b[2] - 0.16], [from, b[1], b[2]], [from, a[1], a[2]]]);
        for u in js::upto(from + 0.05, to, 0.42) {
            s.rod([u, a[1], a[2] + 0.02], [u, b[1], b[2] + 0.02], 0.035, 0xb1b7b5);
        }
    };
    let end = head + LANDING;
    slab([0., foot - 0.5, y(foot - 0.5) + 3.02], [0., head, FLOOR + 3.02]);
    slab([0., head, FLOOR + 3.02], [0., end, FLOOR + 3.02]);
    // The landing.
    s.box_(Mat::BASE, mid, (head + end) / 2., (base + FLOOR) / 2., INNER - SOUTH, LANDING, FLOOR - base, PANEL);
    s.box_(Mat::PAINT, SOUTH + 0.05, (head + end) / 2., FLOOR + 1.45, 0.08, LANDING, 2.9, GLASS);
    for v in [head, head + LANDING / 2., end] {
        s.box_(Mat::STEEL, SOUTH, v, FLOOR + 1.45, 0.1, 0.1, 2.9, FRAME);
    }
}
/// The glass room at the foot, a flat roof over a few steps, and the blue band.
fn room(s: &Site, door: f64, low: f64) {
    let floor = low + STEPS;
    let head = floor + 2.75;
    let mid = (SOUTH + INNER) / 2.;
    let deep = INNER - SOUTH;
    s.box_(Mat::GRANITE, mid, door, (floor + low) / 2. - 0.2, deep, ROOM, STEPS + 0.4, 0xa6a59f);
    let [a, z] = [door - ROOM / 2., door + ROOM / 2.];
    // Open in the middle.
    let gate = 1.25;
    for [p, q] in [[a, door - gate], [door + gate, z]] {
        s.box_(Mat::PAINT, SOUTH, (p + q) / 2., (floor + head) / 2., 0.08, q - p, head - floor, GLASS);
    }
    s.box_(Mat::PAINT, mid, a, (floor + head) / 2., deep, 0.08, head - floor, GLASS);
    s.box_(Mat::PAINT, SOUTH + 0.1, door, (floor + head) / 2., 0.06, 2. * gate, head - floor, 0x2c3533);
    for v in [a, (a + door - gate) / 2., door - gate, door, door + gate, (z + door + gate) / 2., z] {
        s.box_(Mat::STEEL, SOUTH - 0.03, v, (floor + head) / 2., 0.1, 0.09, head - floor, FRAME);
    }
    for u in [SOUTH, mid, INNER] {
        s.box_(Mat::STEEL, u, a - 0.03, (floor + head) / 2., 0.09, 0.1, head - floor, FRAME);
    }
    for y in [floor + 0.05, floor + 2.1, head] {
        s.box_(Mat::STEEL, SOUTH - 0.03, door, y, 0.1, ROOM, 0.09, FRAME);
        s.box_(Mat::STEEL, mid, a - 0.03, y, deep, 0.1, 0.09, FRAME);
    }
    // The roof stands out over the steps, on two posts.
    let lip = SOUTH - 2.1;
    s.box_(Mat::BASE, (lip + INNER) / 2., door - 0.2, head + 0.28, INNER - lip, ROOM + 0.8, 0.46, 0x5d5a52);
    s.box_(Mat::BASE, (lip + SOUTH) / 2., door - 0.2, head + 0.04, SOUTH - lip - 0.2, ROOM + 0.5, 0.04, 0xd7d8d2);
    for v in [a + 0.2, z - 0.2] {
        s.box_(Mat::STEEL, lip + 0.25, v, (low - 0.3 + head) / 2., 0.14, 0.14, head - low + 0.3, FRAME);
    }
    for i in js::range(0., 4.) {
        let y = floor - 0.18 * (i + 1.);
        s.box_(Mat::GRANITE, SOUTH - 0.2 - 0.34 * i, door, (y + low) / 2. - 0.15, 0.36, ROOM - 0.8, y - low + 0.3, 0xb3b1aa);
    }
    let (wide, high) = (3.6, 0.62);
    let y = head + 0.3;
    s.box_(Mat::PAINT, lip - 0.06, door, y, 0.1, wide, high, 0x2357a5);
    // It faces south, towards somebody who walks north.
    let north = s.b.course.dir;
    let key = name_print(s, wide, high, 0x2357a5);
    s.b.face(key, s.d + north * (lip - 0.125), s.q + s.s * door, y, wide, high, if north > 0. { 0. } else { PI }, WHITE, 0.);
}
/// The glass lift behind the landing.
fn tower(s: &Site, v: f64, low: f64) {
    let (u, half, top) = ((SOUTH + INNER) / 2., 1.7, FLOOR + 4.9);
    let (foot, high) = (low - 0.4, top - low + 0.4);
    s.box_(Mat::PAINT, u, v, foot + high / 2., 2. * half, 2. * half, high, 0xa3bab4);
    s.box_(Mat::BASE, u, v, low + 0.2, 2. * half + 0.1, 2. * half + 0.1, 1., 0xb9bbb5);
    s.box_(Mat::BASE, u, v, top + 0.1, 2. * half + 0.3, 2. * half + 0.3, 0.24, 0x6f7a76);
    for p in [-1., 0., 1.] {
        for q in [-1., 0., 1.] {
            if p != 0. || q != 0. {
                s.box_(Mat::STEEL, u + p * half, v + q * half, foot + high / 2., 0.14, 0.14, high, 0x5f6f69);
            }
        }
    }
    for y in js::upto(low + 1.6, top, 1.55) {
        s.box_(Mat::STEEL, u, v, y, 2. * half + 0.1, 2. * half + 0.1, 0.09, 0x5f6f69);
    }
    s.box_(Mat::PAINT, u - half - 0.03, v, low + 1.1, 0.08, 1.2, 2.2, 0x9aa3a3);
}
/// Red brick with pale bands, draped over the ground.
fn court(s: &Site, door: f64, level: &dyn Fn(f64, f64) -> f64, open: &dyn Fn(f64, f64) -> bool) {
    const STEP: f64 = 2.5;
    let bed = bed(door, open);
    let [south, east] = [-25.4, door - 6.5];
    let on = |i: f64, j: f64| {
        let (u, v) = (south + i * STEP, east + j * STEP);
        s.at([u, v, level(u, v) + 0.09])
    };
    // West as far as the road on the map. How the square ends there is an estimate.
    let far = js::through(9., 48., 1.).find(|&j| !open(south + 2. * STEP, east + (j + 1.) * STEP)).unwrap_or(9.);
    for i in js::range(0., 8.) {
        for j in js::range(0., far) {
            let corners = [[i, j], [i + 1., j], [i + 1., j + 1.], [i, j + 1.]];
            // The bed keeps its soil between the bricks and the tracks.
            let planted = south + i * STEP < BED && bed.is_some_and(|v| east + j * STEP < v + 1.3);
            if planted || !corners.iter().all(|&[i, j]| open(south + i * STEP, east + j * STEP)) {
                continue;
            }
            let lay = |i: f64, j: f64, p: f64, q: f64, color: u32| {
                // Either way round, for the ground has no underside.
                s.b.quad(BLOCKS, on(i, j), on(i, q), on(p, q), on(p, j), color, STEP / 2.);
                s.b.quad(BLOCKS, on(i, j), on(p, j), on(p, q), on(i, q), color, STEP / 2.);
            };
            let band = if j % 2. == 0. { 0.18 } else { 0. };
            if band > 0. {
                lay(i, j, i + 1., j + band, 0xcdbfa8);
            }
            lay(i, j + band, i + 1., j + 1., 0xa67e6d);
        }
    }
    if let Some(v) = bed {
        planting(s, v, level);
    }
}
/// The bed ends here and leaves the way to the door open.
const BED: f64 = -12.;
/// The line of the hedge nearest to the tracks that keeps clear of the outer siding.
fn bed(door: f64, open: &dyn Fn(f64, f64) -> bool) -> Option<f64> {
    let free = |v: f64| js::through(-25., BED, 0.9).all(|u| open(u, v) && open(u, v + 0.9));
    js::through(0., 24., 1.).map(|k| door - ROOM / 2. - 1.6 + k * 0.4).find(|&v| free(v))
}
/// Clipped hedges with ginkgos among them, between the square and the tracks (25276).
/// Their number and places are estimates.
fn planting(s: &Site, edge: f64, level: &dyn Fn(f64, f64) -> f64) {
    let rng = random(140.);
    let chance = || [rng.next(), rng.next()];
    for u in js::through(-25., BED, 0.9) {
        for v in [edge, edge + 0.9] {
            avenue_trees::bush(s.b, u > -19., s.at([u, v, level(u, v)]), [1.5, 1.3], chance());
        }
    }
    for u in [-24., -18.5, -13.] {
        let v = edge + 0.45;
        avenue_trees::stand(s.b, Species::Ginkgo, s.at([u, v, level(u, v)]), [3.2, 6.4, 0.92], chance());
    }
}
