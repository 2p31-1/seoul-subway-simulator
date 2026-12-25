//! Street sides of Yongdap. By the stream the blue ramp of the footbridge over
//! the Cheonggyecheon climbs along the station in two flights on round piers,
//! with exit 2 below it and a white lift tower at the turn (18648, 18649,
//! 18652, 21082, 30358, 49503–49511). Exit 1 opens to the houses beyond the
//! depot (27098, 49533–49537). Courses follow OSM 389643514, 948368143,
//! 948368144 and 238163913. Heights and sizes are estimates in metres.
use crate::course::Platform;
use crate::js;
use crate::material::{Mat, WEB_LOOK, mat};
use crate::geom::{Vector3, v3};
use crate::scene::geometry::*;
use crate::scene::signs::Signs;
use crate::scene::verge::verge_land;
use crate::scene::way::gap_at;
use crate::scene::wayside::cross_section;

const BLUE: u32 = 0x3f8fc0;
const UNDER: u32 = 0x2b5f94;
const WHITE_STEEL: u32 = 0xe2e5e4;
const PIER: u32 = 0xc9cbc8;
const RUBBER: u32 = 0xb27a42;
/// North end, turn and far bank of the footway in world coordinates.
const NORTH: [f64; 2] = [6407.9, 376.3];
const TURN: [f64; 2] = [6421.5, 409.7];
const BANK: [f64; 2] = [6296.9, 420.5];
const EXIT_ONE: [f64; 2] = [6486.7, 389.];
/// Levels above the ground by exit 2.
const TURN_LEVEL: f64 = 4.9;
const DECK_LEVEL: f64 = 5.6;
const LANE: f64 = 0.95;

/// The exits are doors in walls here, so the stairs of a subway mouth are left out.
pub fn yongdap_doors(station: &str) -> bool {
    !WEB_LOOK && station == "용답"
}
pub fn yongdap_name(line: &str, code: &str) -> bool {
    !WEB_LOOK && line == "K2S" && code == "211-1"
}

/// One straight piece of a footway between two points on its axis.
fn flight(b: &Batch, from: Vector3, to: Vector3) {
    let (dx, dz) = (to.x - from.x, to.z - from.z);
    let length = js::hypot(&[dx, dz]);
    if length < 0.05 {
        return;
    }
    let (nx, nz) = (-dz / length, dx / length);
    let at = |t: f64, side: f64, up: f64| v3(from.x + dx * t + nx * side, from.y + (to.y - from.y) * t + up, from.z + dz * t + nz * side);
    b.quad(Mat::BASE, at(0., -LANE, 0.), at(1., -LANE, 0.), at(1., LANE, 0.), at(0., LANE, 0.), RUBBER, 1.);
    b.quad(Mat::BASE, at(0., LANE, -0.12), at(1., LANE, -0.12), at(1., -LANE, -0.12), at(0., -LANE, -0.12), UNDER, 1.);
    let bays = js::ceil(length / 1.5);
    for k in [-1., 1.] {
        let q = k * (LANE + 0.06);
        // Plate girder with flanges, drawn as upright faces to stay plumb on a slope.
        for (out, low, high) in [(0.06, -0.62, 0.14), (0.12, -0.62, -0.55), (0.12, 0.07, 0.14)] {
            let r = q + k * out;
            b.quad(Mat::PAINT, at(0., r, low), at(1., r, low), at(1., r, high), at(0., r, high), BLUE, 1.);
            b.quad(Mat::PAINT, at(1., q - k * 0.06, low), at(0., q - k * 0.06, low), at(0., q - k * 0.06, high), at(1., q - k * 0.06, high), BLUE, 1.);
        }
        for up in [1.12, 0.86, 0.6, 0.36] {
            b.rod(Mat::STEEL, at(0., q, up), at(1., q, up), if up > 1. { 0.035 } else { 0.018 }, WHITE_STEEL, 0.);
        }
        for i in js::through(0., bays, 1.) {
            b.rod(Mat::STEEL, at(i / bays, q, 0.), at(i / bays, q, 1.12), 0.025, WHITE_STEEL, 0.);
        }
    }
    for i in js::through(0., js::ceil(length / 2.4), 1.) {
        let t = i / js::ceil(length / 2.4);
        b.rod(Mat::PAINT, at(t, -LANE, -0.3), at(t, LANE, -0.3), 0.06, UNDER, 0.2);
    }
}
fn footway(b: &Batch, points: &[Vector3]) {
    for pair in points.windows(2) {
        flight(b, pair[0], pair[1]);
    }
}
fn pier(b: &Batch, x: f64, z: f64, foot: f64, top: f64, r: f64) {
    if top - foot > 0.8 {
        b.rod(Mat::CEMENT, v3(x, foot - 0.8, z), v3(x, top, z), r, PIER, 0.);
    }
}

pub fn yongdap_street(b: &Batch, st: &Platform, labels: &Signs, lo: f64, hi: f64) {
    let c = &*b.course;
    if !yongdap_name(&c.line.code, &st.stop.code) {
        return;
    }
    let land = verge_land(c);
    let street = st.ground.unwrap_or(c.frame(st.d).y - 4.);
    let ground = |x: f64, z: f64| land.as_ref().and_then(|l| l.ground.as_ref()).map_or(street, |g| g(x, z));
    let (north, lateral) = cross_section(c, NORTH[0], NORTH[1], st.d);
    let (turn, _) = cross_section(c, TURN[0], TURN[1], st.d);
    let s = if lateral > gap_at(c, st.d) / 2. { 1. } else { -1. };
    let wall = if s < 0. { lo } else { hi };
    let along = js::sign(north - turn);
    let base = ground(TURN[0], TURN[1]);
    // Point on the ramp: distance from the turn, metres out from the wall, level.
    let point = |t: f64, out: f64, y: f64| {
        let d = turn + along * t;
        let p = b.coord(d, wall + s * out, 0.);
        v3(p.x, y, p.z)
    };
    let span = js::abs(north - turn);
    let (upper, lower) = (1.9, 4.2);
    let steps = 6.;
    let climb: Vec<Vector3> = js::through(0., steps, 1.).map(|i| point(span * i / steps, upper, base + TURN_LEVEL + (DECK_LEVEL - TURN_LEVEL) * i / steps)).collect();
    footway(b, &climb);
    // The lower flight reaches the paving some way beyond the bridge.
    let run = span + 14.;
    let end = point(run, lower, 0.);
    let foot = ground(end.x, end.z) + 0.05;
    let down: Vec<Vector3> = js::through(0., steps, 1.).map(|i| point(run * i / steps, lower, base + TURN_LEVEL + (foot - base - TURN_LEVEL) * i / steps)).collect();
    footway(b, &down);
    // Landing at the turn, and on to the lift.
    let landing = [point(-1.2, upper - LANE, base + TURN_LEVEL), point(-1.2, lower + LANE, base + TURN_LEVEL)];
    flight(b, landing[0], landing[1]);
    flight(b, point(-1.2, upper + 0.3, base + TURN_LEVEL), point(-9., upper + 0.3, base + TURN_LEVEL));
    for t in [-1.2, span * 0.52, span - 1.] {
        let p = point(t, (upper + lower) / 2. - 0.2, 0.);
        let deck = base + TURN_LEVEL + (DECK_LEVEL - TURN_LEVEL) * js::max(0., t) / span;
        pier(b, p.x, p.z, ground(p.x, p.z), deck - 0.6, 0.55);
        b.rod(Mat::PAINT, point(t, upper - LANE, deck - 0.72), point(t, upper + LANE + 0.6, deck - 0.72), 0.14, UNDER, 0.34);
    }
    // Footbridge over the stream, level with the top of the ramp.
    let head = climb[climb.len() - 1];
    // The far bank may lie higher than the deck beside the station.
    let shore = ground(BANK[0], BANK[1]);
    let far = v3(BANK[0], js::max(head.y, js::min(shore + 0.1, head.y + 6.)), BANK[1]);
    let spans = 5;
    let mid = |i: usize| {
        let t = i as f64 / spans as f64;
        v3(head.x + (far.x - head.x) * t, head.y + (far.y - head.y) * t, head.z + (far.z - head.z) * t)
    };
    for i in 0..spans {
        flight(b, mid(i), mid(i + 1));
        if i > 0 {
            let p = mid(i);
            let water = land.as_ref().and_then(|l| l.water.as_ref()).is_some_and(|w| w(p.x, p.z));
            pier(b, p.x, p.z, ground(p.x, p.z) - if water { 1.5 } else { 0. }, p.y - 0.5, 0.42);
        }
    }
    if head.y - shore > 0.3 {
        // Steps down on the far bank, OSM 389643517.
        flight(b, far, v3(far.x - 4.2, js::max(shore, head.y - 2.6), far.z + 3.));
        pier(b, far.x, far.z, shore, far.y - 0.5, 0.42);
    }
    lift(b, &|t, out, y| point(t, out, y), base);
    portal(b, labels, turn + along * 11., wall, s, base - c.frame(turn).y);
    village(b, labels, st, s, &ground);
}
/// White lattice shaft with a glazed lobby that stands out at the top.
fn lift(b: &Batch, point: &dyn Fn(f64, f64, f64) -> Vector3, base: f64) {
    let (t, out, top) = (-10.4, 2.4, base + TURN_LEVEL + 7.6);
    let corner = |i: usize, y: f64, r: f64| {
        let [u, v] = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]][i % 4];
        point(t + u * r, out + v * r, y)
    };
    for i in 0..4 {
        b.rod(Mat::PAINT, corner(i, base - 0.5, 1.35), corner(i, top, 1.35), 0.09, WHITE_STEEL, 0.18);
        b.quad(mat("dangsan-skylight"), corner(i, base, 1.3), corner(i + 1, base, 1.3), corner(i + 1, top, 1.3), corner(i, top, 1.3), 0xd5e2e4, 1.);
        for y in js::through(base + 1.5, top, 1.5) {
            b.rod(Mat::PAINT, corner(i, y, 1.35), corner(i + 1, y, 1.35), 0.04, WHITE_STEEL, 0.08);
        }
        // The lobby is a wider ring near the top.
        let (low, high) = (top - 4.2, top - 1.4);
        b.quad(mat("dangsan-skylight"), corner(i, low, 1.95), corner(i + 1, low, 1.95), corner(i + 1, high, 1.95), corner(i, high, 1.95), 0xe8ecec, 1.);
        for y in [low, (low + high) / 2., high] {
            b.rod(Mat::PAINT, corner(i, y, 1.95), corner(i + 1, y, 1.95), 0.07, WHITE_STEEL, 0.14);
        }
        b.rod(Mat::PAINT, corner(i, low, 1.95), corner(i, high, 1.95), 0.07, WHITE_STEEL, 0.14);
    }
    b.quad(Mat::BASE, corner(0, top, 1.45), corner(1, top, 1.45), corner(2, top, 1.45), corner(3, top, 1.45), 0xd9dcdb, 1.);
}
/// Exit 2: a concrete box before the wall of the station (30358).
fn portal(b: &Batch, labels: &Signs, d: f64, wall: f64, s: f64, street: f64) {
    let (high, deep, wide) = (3.75, 1.05, 6.2);
    let x = |out: f64| wall + s * out;
    b.box_(Mat::CEMENT, d, x(deep / 2.), street + high / 2. - 0.3, deep, high + 0.6, wide, 0xb7b8b4);
    b.box_(Mat::RUBBER, d, x(deep + 0.005), street + 1.32, 0.02, 2.64, 3.3, 0x2d3032);
    for k in [-1., 1.] {
        b.box_(Mat::GRANITE, d + k * 1.78, x(deep + 0.05), street + 1.36, 0.12, 2.72, 0.26, 0x9c9d9a);
        b.box_(Mat::STEEL, d + k * 0.8, x(deep + 0.03), street + 1.1, 0.03, 2.2, 0.06, 0xaab0b1);
        b.box_(Mat::GLASS, d + k * 1.2, x(deep + 0.025), street + 1.1, 0.02, 2.2, 0.74, 0x8fa6a8);
    }
    b.box_(Mat::LAMP, d, x(deep + 0.02), street + 2.5, 0.02, 0.1, 2.6, 0xf4f1e2);
    b.box_(Mat::PAINT, d, x(deep + 0.06), street + 2.93, 0.1, 0.3, 2.9, 0x4b4c4f);
    b.box_(Mat::PAINT, d - 1.25, x(deep + 0.115), street + 2.93, 0.01, 0.2, 0.2, 0x2f9a55);
    b.face(labels.exterior, d, x(deep + 0.06), street + 3.36, 2.2, 0.44, s * HALF, WHITE, 0.);
}
/// Exit 1 beyond the depot: a beige stone front below the white wall.
fn village(b: &Batch, labels: &Signs, st: &Platform, s: f64, ground: &dyn Fn(f64, f64) -> f64) {
    let c = &*b.course;
    let (d, q) = cross_section(c, EXIT_ONE[0], EXIT_ONE[1], st.d);
    let street = ground(EXIT_ONE[0], EXIT_ONE[1]) - c.frame(d).y;
    // It faces away from the station.
    let o = -s;
    let x = |out: f64| q + o * out;
    b.box_(Mat::BASE, d, x(-1.8), street + 1.9, 3.4, 4.8, 9.4, 0xd9dad6);
    b.box_(Mat::GRANITE, d, x(-0.05), street + 1.75, 0.3, 4., 9., 0xd2bd9c);
    b.box_(Mat::PAINT, d, x(-0.02), street + 3.8, 0.42, 0.12, 9.2, 0x9a6a50);
    for u in [-3., -1.5, 1.5, 3.] {
        b.box_(Mat::PAINT, d + u, x(0.103), street + 1.75, 0.008, 3.9, 0.014, 0xa8946f);
    }
    b.box_(Mat::RUBBER, d, x(0.105), street + 1.25, 0.02, 2.5, 3.6, 0x33363a);
    for u in [-1.3, 1.3] {
        b.box_(Mat::GLASS, d + u, x(0.12), street + 1.1, 0.02, 2.2, 0.9, 0x8fa6a8);
    }
    b.box_(Mat::STEEL, d, x(0.13), street + 2.62, 0.06, 0.26, 3.6, 0xb4b6b5);
    b.face(labels.exterior, d, x(0.12), street + 3.22, 2.6, 0.52, o * HALF, WHITE, 0.);
}
