//! 백마역과 문산역의 1번 출구, 곡산역 2번 출구의 문 앞: 돌 턱과 계단, 유리문, 이름 판, 난간.
//!
//! 모양은 백마 52883·46463, 문산 34827·31399·19021, 곡산 52884·42269에서 읽었다. 잰 치수는 없고, 모두 문과
//! 계단의 크기에 견준 어림이다. 이름 판의 노선 표지에는 글자를 넣지 않았다.
use super::house_parts::*;
use super::houses_plaza::drum;
use super::name_band::name_print;
use super::street_face::{board, write};
use crate::canvas::css;
use crate::course::Platform;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::Batch;
use crate::scene::rail_ground::rail_foot;
use std::cell::{Cell, RefCell};

const BLUE: u32 = 0x2357a5;
const STEEL: u32 = 0xc3c8c9;
const GRANITE: u32 = 0xb9b7b1;
const TACTILE: u32 = 0xe2b23c;

/// Glass doors in steel frames, from the floor `lo` to the head `hi`. `n` leaves, with
/// a lintel over them and a thin blue strip across the glass.
fn leaves(s: &Site, u: f64, v: f64, along: f64, [lo, hi]: [f64; 2], n: f64, tint: u32) {
    let lintel = lo + 2.3;
    s.box_(Mat::PAINT, u, v, (lo + hi) / 2., along, 0.05, hi - lo, tint);
    s.box_(Mat::PAINT, u, v + 0.03, lo + 1.12, along, 0.02, 0.05, BLUE);
    for (y, high) in [(lo + 0.07, 0.14), (lintel, 0.1), (hi - 0.04, 0.08)] {
        s.box_(Mat::STEEL, u, v + 0.05, y, along, 0.1, high, STEEL);
    }
    let wide = along / n;
    for i in js::range_to(0., n) {
        s.box_(Mat::STEEL, u - along / 2. + wide * i, v + 0.05, (lo + hi) / 2., 0.07, 0.11, hi - lo, STEEL);
    }
    // Upright handles on both sides of the middle of each pair.
    for i in js::range(1., n).filter(|i| i % 2. == 1.) {
        for o in [-0.14, 0.14] {
            let x = u - along / 2. + wide * i + o;
            s.rod([x, v + 0.13, lo + 0.75], [x, v + 0.13, lo + 1.5], 0.018, 0xdfe3e4);
        }
    }
}
/// A flat strip that is seen from above, whichever way round the plan is.
fn flat(s: &Site, key: Mat, p: [Spot; 4], color: u32, tile: f64) {
    let [e, f, g, h] = p.map(|p| s.at(p));
    s.b.quad(key, e, f, g, h, color, tile);
    s.b.quad(key, h, g, f, e, color, tile);
}
/// Yellow studs on a floor at `y`.
fn studs(s: &Site, [a, z]: [f64; 2], [near, far]: [f64; 2], y: f64) {
    flat(s, Mat::BUMPS, [[a, near, y], [z, near, y], [z, far, y], [a, far, y]], TACTILE, 0.3);
}

/// Baengma: one step of granite along the front with a ramp to the doors, two groups of
/// doors under boards of their own, and the glass lift between them. `v` is the wall in
/// the middle and `bow` its place along the front.
pub fn baengma(s: &Site, v: f64, bow: &dyn Fn(f64) -> f64) {
    const FLOOR: f64 = 0.16;
    let edge = v + 6.;
    s.box_(Mat::GRANITE, 1., (4. + edge) / 2., FLOOR / 2. - 0.25, 64., edge - 4., FLOOR + 0.5, GRANITE);
    s.box_(Mat::GRANITE, 1., edge - 0.15, FLOOR + 0.004, 64., 0.3, 0.012, 0xcac8c2);
    for u in [-17.5, -7.5, -2.5, 2.5] {
        leaves(s, u, bow(u) + 0.18, 4.1, [FLOOR, 3.05], 4., 0x2f6463);
    }
    for (u, along) in [(-17.5, 4.4), (-5., 5.8)] {
        s.band(u, bow(u) + 0.45, 3.35, along, 0.12, 0.56, BLUE);
    }
    // The ramp of pale slabs, with its low cheeks.
    let ([a, z], foot) = ([-6.4, -3.6], v + 7.25);
    flat(s, Mat::GRANITE, [[a, edge, FLOOR + 0.012], [z, edge, FLOOR + 0.012], [z, foot, 0.02], [a, foot, 0.02]], 0xd3d0c9, 1.2);
    for u in [a, z] {
        s.box_(Mat::GRANITE, u, (edge + foot) / 2., -0.12, 0.14, foot - edge, 0.48, GRANITE);
    }
    studs(s, [a + 0.2, z - 0.2], [edge - 0.95, edge - 0.35], FLOOR + 0.018);
    lift(s, -13., [bow(-13.) + 1.29, v + 4.3], FLOOR);
}
/// The glass lift that stands out of the front between two parts of the canopy.
fn lift(s: &Site, u: f64, [back, front]: [f64; 2], floor: f64) {
    const TOP: f64 = 16.;
    let (half, bar) = (1.8, 0x5d7f7a);
    let mid = (back + front) / 2.;
    s.box_(Mat::PAINT, u, mid, (floor + TOP) / 2., 2. * half, front - back, TOP - floor, 0x6aa59c);
    s.box_(Mat::BASE, u, mid, TOP + 0.12, 2. * half + 0.2, front - back + 0.2, 0.24, 0xdfe2e1);
    for x in [-1., -1. / 3., 1. / 3., 1.] {
        s.box_(Mat::STEEL, u + x * half, front + 0.03, (floor + TOP) / 2., 0.09, 0.1, TOP - floor, bar);
    }
    for o in [-1., 1.] {
        for t in [0.34, 0.67] {
            s.box_(Mat::STEEL, u + o * (half + 0.03), back + (front - back) * t, (floor + TOP) / 2., 0.1, 0.08, TOP - floor, bar);
        }
    }
    for y in js::upto(floor + 1.3, TOP, 1.3) {
        s.box_(Mat::STEEL, u, mid + 0.03, y, 2. * half + 0.12, front - back + 0.06, 0.07, bar);
    }
    // The doors of the lift, and the blue belt over them.
    s.box_(Mat::STEEL, u, front + 0.07, floor + 1.05, 1.1, 0.06, 2.1, 0xb8bdbe);
    s.box_(Mat::BASE, u, front + 0.105, floor + 1.05, 0.02, 0.01, 2.1, 0x5c6264);
    let belt = board(s.b, "baengma-lift", [1536., 128.], 0.8, |p, w, h| {
        p.set_fill_style(css("#2357a5"));
        p.fill_rect(0., 0., w, h);
        write(p, "엘리베이터", [w * 0.33, h * 0.53], h * 0.62, "#fff", 480.);
        write(p, "Elevator", [w * 0.33 + 440., h * 0.55], h * 0.36, "#fff", 260.);
    });
    let y = floor + 2.5;
    s.box_(Mat::PAINT, u, mid + 0.08, y, 2. * half + 0.18, front - back + 0.14, 0.3, BLUE);
    s.sign(belt, u, front + 0.17, y, 2. * half + 0.1, 0.3);
}

/// Munsan: the wing left of the tower. The doors stand back under it between slim posts,
/// and the board with the name hangs on the wall above. `front` is the wall.
pub fn munsan(s: &Site, front: f64, white: u32) {
    const HEAD: f64 = 3.2;
    const FLOOR: f64 = 0.2;
    let [a, z] = [-18., -10.];
    let (back, wall) = (-9., front - 1.8);
    let whole = (back + front) / 2.;
    // The wing around the opening.
    s.box_(Mat::BASE, -19., whole, (HEAD + 12.8) / 2., 20., front - back, 12.8 - HEAD, white);
    for [p, q] in [[-29., a], [z, -9.]] {
        s.box_(Mat::BASE, (p + q) / 2., whole, HEAD / 2. - 0.4, q - p, front - back, HEAD + 0.8, white);
    }
    s.box_(Mat::BASE, (a + z) / 2., (back + wall) / 2., HEAD / 2. - 0.4, z - a, wall - back, HEAD + 0.8, 0x4b5051);
    joints(s, (a - 29.) / 2., front + 0.02, a + 29., 0.4, 2.2, 1.5);
    joints(s, -19., front + 0.02, 20., 1.9, 12.4, 1.5);
    let mid = (a + z) / 2.;
    leaves(s, mid, wall + 0.05, z - a, [FLOOR, 2.75], 8., 0x1c2527);
    // Slats over the doors and under the eaves, with small round lamps.
    for y in js::upto(2.8, HEAD - 0.05, 0.1) {
        s.box_(Mat::STEEL, mid, wall + 0.09, y, z - a, 0.08, 0.05, 0x7d8384);
    }
    s.box_(Mat::BASE, mid, (wall + front) / 2., HEAD - 0.02, z - a, front - wall, 0.05, 0x4d4740);
    for v in js::upto(wall + 0.2, front, 0.2) {
        s.box_(Mat::BASE, mid, v, HEAD - 0.05, z - a, 0.02, 0.02, 0x2f2b27);
    }
    for i in js::range(0., 4.) {
        let (u, v) = (a + (z - a) * (i + 0.5) / 4., front - 0.65);
        s.box_(Mat::PAINT, u, v, HEAD - 0.07, 0.24, 0.24, 0.03, 0xf4f0e2);
    }
    for t in [1. / 3., 2. / 3.] {
        let u = a + (z - a) * t;
        s.rod([u, wall + 0.32, -0.3], [u, wall + 0.32, HEAD], 0.09, 0xb4b9ba);
    }
    // One low step of granite, with studs along the doors.
    let edge = front + 1.15;
    s.box_(Mat::GRANITE, -14.8, (wall + edge) / 2., FLOOR / 2. - 0.25, 10.4, edge - wall, FLOOR + 0.5, GRANITE);
    studs(s, [-19.6, -9.9], [front + 0.2, front + 0.5], FLOOR + 0.008);
    studs(s, [mid - 0.6, mid + 0.6], [wall + 0.55, wall + 1.15], FLOOR + 0.008);
    // A guide on a post at the right-hand doors.
    let (u, v) = (-11.1, front - 0.35);
    s.box_(Mat::STEEL, u, v, FLOOR + 0.5, 0.16, 0.12, 1., 0xc9cdce);
    s.box_(Mat::STEEL, u, v, FLOOR + 0.02, 0.5, 0.4, 0.04, 0xa9aeaf);
    flat(s, Mat::PAINT, [[u - 0.36, v - 0.2, FLOOR + 1.28], [u + 0.36, v - 0.2, FLOOR + 1.28], [u + 0.36, v + 0.2, FLOOR + 1.02], [u - 0.36, v + 0.2, FLOOR + 1.02]], 0x34434c, 1.);
    // The board, between two round lamps on arms.
    let name = board(s.b, "munsan-way-in", [1344., 176.], 0.8, |p, w, h| {
        p.set_fill_style(css("#22307f"));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(css("#3fb6ae"));
        p.begin_path();
        p.arc(150., h / 2., 66., 0., 2. * PI);
        p.fill();
        write(p, "문산", [590., h * 0.53], h * 0.6, "#fff", 230.);
        write(p, "Munsan", [815., h * 0.34], h * 0.28, "#fff", 220.);
        write(p, "文山", [815., h * 0.72], h * 0.22, "#fff", 150.);
        write(p, "출입구", [1122., h * 0.36], h * 0.24, "#fff", 110.);
        write(p, "Entrance", [1122., h * 0.7], h * 0.17, "#fff", 110.);
        write(p, "1", [1248., h * 0.54], h * 0.72, "#fff", 70.);
    });
    let (wide, high, y) = (6.6, 0.864, HEAD + 0.72);
    s.box_(Mat::PAINT, mid, front + 0.09, y, wide + 0.08, 0.18, high + 0.08, 0xb9bec2);
    s.sign(name, mid, front + 0.2, y, wide, high);
    for o in [-1., 1.] {
        let (u, v) = (mid + o * (wide / 2. + 0.35), front + 0.5);
        s.rod([u, front, y + 0.1], [u, v, y + 0.5], 0.03, 0x8a8f91);
        globe(s, [u, v, y + 0.28], 0.22, 0xd9d2b4);
    }
}
fn globe(s: &Site, [u, v, y]: Spot, r: f64, color: u32) {
    let ring = |k: f64| {
        let t = PI * (k / 6. - 0.5);
        (r * js::cos(t), y + r * js::sin(t))
    };
    for k in js::range(0., 6.) {
        let ((lower, lo), (upper, hi)) = (ring(k), ring(k + 1.));
        drum(s, u, v, lower, -PI, PI, lo, hi, 12., &|_| color, upper);
    }
}

/// The bay of a building over the tracks in which a way in is let into the wall.
pub struct Bay {
    /// Its middle along the line and its width there.
    pub d: f64,
    pub wide: f64,
    /// The outer face across the line, the side it looks to, and how deep the building is.
    pub face: f64,
    pub side: f64,
    pub deep: f64,
    /// Lowest and highest point of the wall, from the rail.
    pub foot: f64,
    pub top: f64,
    pub wall: u32,
}
/// Exit 2 of Goksan: a square mouth in the stone wall behind five steps, with a round
/// post at its right-hand corner and the board hung on three rods. The caller leaves
/// the wall of the bay to this. False at any other exit.
pub fn goksan_two(b: &Batch, st: &Platform, bay: &Bay) -> bool {
    let c = &b.course;
    // Exit 1 has a front of its own on the other side.
    if WEB_LOOK || !matches!(&*c.line.code, "Kc" | "KcS") || &*st.stop.code != "K323" || bay.side * c.dir > 0. {
        return false;
    }
    const RISE: f64 = 0.15;
    const DEEP: f64 = 4.6;
    const HALF: f64 = 3.5;
    let p = c.frame(bay.d);
    let turn = c.layout_sign(bay.d) * bay.side;
    let along = [p.dx * c.dir, p.dz * c.dir];
    let at = b.coord(bay.d, bay.face, 0.);
    // `rail_foot` counts from .8 m below the ground.
    let grade = rail_foot(c, bay.d, bay.face + bay.side * 1.2, -2., 0., 0.) + 0.8;
    // u runs along the line towards Jipyeong, to the left of somebody who walks in.
    let s = &Site {
        b,
        stop: &st.stop,
        exits: &["2"],
        x: at.x,
        z: at.z,
        base: p.y + grade,
        along,
        out: [-p.dz * turn, p.dx * turn],
        yaw: js::atan2(along[0], along[1]),
        d: bay.d,
        q: bay.face,
        s: bay.side,
        turned: false,
        rail: p.y,
        half: Cell::new(0.),
        front: Cell::new(0.),
        blocks: RefCell::default(),
        slopes: RefCell::default(),
    };
    let floor = 5. * RISE;
    let head = floor + 4.4;
    let (foot, top) = (bay.foot - grade, bay.top - grade);
    let half = bay.wide / 2. + 0.02;
    // The wall above, beside and behind the mouth.
    s.box_(Mat::BASE, 0., -bay.deep / 2., (head + top) / 2., 2. * half, bay.deep, top - head, bay.wall);
    for o in [-1., 1.] {
        s.box_(Mat::BASE, o * (HALF + half) / 2., -bay.deep / 2., (foot + head) / 2., half - HALF, bay.deep, head - foot, bay.wall);
    }
    s.box_(Mat::BASE, 0., -(DEEP + bay.deep) / 2., (foot + head) / 2., 2. * HALF, bay.deep - DEEP, head - foot, 0x77736a);
    joints(s, 0., 0.02, 2. * half, head - 0.4, top - 0.2, 0.95);
    for o in [-1., 1.] {
        joints(s, o * (HALF + half) / 2., 0.02, half - HALF, 0.2, head, 0.95);
    }
    // Dark panels inside, with their joints.
    for y in js::upto(floor + 0.75, head - 0.2, 0.75) {
        s.box_(Mat::BASE, 0., 0.01 - DEEP, y, 2. * HALF, 0.02, 0.025, 0x55524b);
    }
    for u in js::upto(1.4 - HALF, HALF, 1.4) {
        s.box_(Mat::BASE, u, 0.01 - DEEP, (floor + head) / 2., 0.025, 0.02, head - floor, 0x55524b);
    }
    for o in [-1., 1.] {
        s.box_(Mat::BASE, o * (HALF - 0.02), -DEEP / 2., (floor + head) / 2., 0.04, DEEP - 0.1, head - floor, 0x8b867b);
    }
    s.box_(Mat::BASE, 0., -DEEP / 2., head - 0.03, 2. * HALF, DEEP, 0.06, 0x5f5a50);
    // The way on into the building at the left, a cabinet beside it and a skirting.
    s.box_(Mat::STEEL, 2.2, 0.03 - DEEP, floor + 1.1, 1.5, 0.06, 2.2, 0xa9adac);
    s.box_(Mat::BASE, 2.2, 0.065 - DEEP, floor + 1.1, 0.02, 0.01, 2.2, 0x5c6264);
    s.box_(Mat::PAINT, -1.6, 0.18 - DEEP, floor + 0.95, 0.62, 0.34, 1.3, 0xd5d4cd);
    s.box_(Mat::BASE, -0.4, 0.02 - DEEP, floor + 0.08, 3.6, 0.04, 0.16, 0x2f2e2c);
    // The floor and the steps. Two of them lie behind the line of the wall.
    s.box_(Mat::GRANITE, 0., -(DEEP + 0.32) / 2., (foot + floor) / 2., 2. * HALF, DEEP - 0.32, floor - foot, 0xaaa8a2);
    for i in js::range(0., 4.) {
        let y = floor - RISE * (i + 1.);
        let v = -0.16 + 0.32 * i;
        // In front of the wall they run past the mouth to the rails.
        let wide = if v < 0. { 2. * HALF } else { 2. * HALF + 0.5 };
        s.box_(Mat::GRANITE, 0., v, (y - 0.5) / 2., wide, 0.32, y + 0.5, if i % 2. == 0. { 0xb8b6b0 } else { 0xaeaca6 });
        s.box_(Mat::GRANITE, 0., v + 0.145, y + 0.003, wide, 0.03, 0.008, 0x8b8983);
    }
    // The round post at the corner, to the right of somebody who walks in.
    s.rod([0.5 - HALF, -0.5, floor - 0.02], [0.5 - HALF, -0.5, head], 0.46, 0xc4bca9);
    for y in [floor + 1.5, floor + 3.] {
        s.rod([0.5 - HALF, -0.5, y], [0.5 - HALF, -0.5, y + 0.02], 0.465, 0x9a9384);
    }
    // Double rails of steel on both sides of the steps.
    for o in [-1., 1.] {
        let u = o * (HALF + 0.12);
        let (near, far) = ([u, 0.08, floor], [u, 0.98, 0.1]);
        for lift in [0.6, 0.9] {
            s.rod([near[0], near[1], near[2] + lift], [far[0], far[1], far[2] + lift], 0.025, 0xc9cdce);
        }
        for [u, v, y] in [near, far] {
            s.rod([u, v, y - 0.2], [u, v, y + 0.92], 0.03, 0xc9cdce);
        }
    }
    // The board hangs just before the wall.
    let (wide, high, y) = (6.9, 0.72, floor + 3.35);
    s.box_(Mat::PAINT, 0., 0.1, y, wide, 0.12, high, BLUE);
    s.sign(name_print(s, wide, high, BLUE), 0., 0.172, y, wide, high);
    for u in [-2.4, 0., 2.4] {
        s.rod([u, 0.1, y + high / 2.], [u, 0.1, head + 0.35], 0.025, 0xd4d8d9);
        s.box_(Mat::STEEL, u, 0.05, head + 0.35, 0.12, 0.12, 0.12, 0xb9bebf);
    }
    true
}
