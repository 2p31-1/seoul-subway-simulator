//! Ticket halls of the Gyeongchun and Gyeonggang lines that had none:
//! Namchuncheon under the tracks, Sindundoyechon over them, and the street
//! floors of Cheonmasan and Chowol, seen through their glass. Colours and the
//! order of things are read off the photographs named at each piece. Sizes and
//! distances are estimates, and nothing carries a real name or mark.
use super::house_parts::Site as House;
use super::line2_halls::Upper;
use super::nine_desk::sign;
use crate::course::Platform;
use crate::geom::*;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{Hall, rect, write};
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;

const FRAME: u32 = 0xaab0b2;
const BLUE: u32 = 0x2857a8;
const YELLOW: u32 = 0xf0c02c;
const PANE: u32 = 0xc3dcdc;

// ---- Halls on foot ----

/// A stretch of wall round the distance `d`. `s` points from its face at `x`
/// into the room.
struct Wall<'a> {
    b: &'a Batch,
    d: f64,
    x: f64,
    s: f64,
    y: f64,
}
impl Wall<'_> {
    /// Middle along the wall, up it and away from it, then length, height and
    /// depth.
    fn block(&self, key: Mat, [u, h, o]: [f64; 3], [l, tall, deep]: [f64; 3], color: u32) {
        self.b.box_(key, self.d + u, self.x + self.s * o, self.y + h, deep, tall, l, color);
    }
    fn sheet(&self, key: Mat, [u, h, o]: [f64; 3], [l, tall]: [f64; 2]) {
        self.b.face(key, self.d + u, self.x + self.s * o, self.y + h, l, tall, self.s * HALF, WHITE, 0.);
    }
}

/// The ticket hall, after everything the lines share.
pub fn hall(b: &Batch, id: &str, upper: &Upper, machines: f64) {
    if WEB_LOOK {
        return;
    }
    let line = &*b.course.line.code;
    let &Hall { y, gate, left, right, .. } = upper.hall;
    let wall = |side: usize, u: f64, half: f64| {
        let (x, s) = if side == 0 { (left, 1.) } else { (right, -1.) };
        (upper.bare)(gate + u, half, side).then_some(Wall { b, d: gate + u, x, s, y })
    };
    if line.starts_with("Kf") && id == "P139" {
        // Shop and waiting room under slate heads (31616, 31617, 34916).
        if let Some(w) = wall(1, 3.3, 1.65) {
            front(&w, "편의점", "Convenience Store", false);
        }
        if let Some(w) = wall(0, 13.6, 1.65) {
            front(&w, "맞이방", "Waiting Room", true);
        }
    }
    if line.starts_with("Kh") && id == "K416" {
        sindun_hall(b, upper);
        if let Some(w) = wall(0, 2.55 + machines * 0.47, machines * 0.47 + 0.4) {
            machine_frame(&w, machines * 0.94);
        }
        if let Some(w) = wall(0, 9.6, 1.7) {
            seats(&w);
        }
        if let Some(w) = wall(1, 3.25, 1.1) {
            vending(&w);
        }
    }
}

/// Glass front in a dark frame, with a slate head over it.
fn front(w: &Wall, ko: &str, en: &str, rest: bool) {
    let key = sign(w.b, &format!("Namchuncheon room {en}"), 768., 512., 1.05, |p| {
        rect(p, "#c9c4b6", 0., 0., 768., 512.);
        rect(p, "#efece2", 0., 0., 768., 96.);
        for i in 0..4 {
            rect(p, "#ffffff", 40. + f64::from(i) * 186., 34., 120., 16.);
        }
        rect(p, "#8f877a", 0., 440., 768., 72.);
        if rest {
            for i in 0..9 {
                let x = 34. + f64::from(i) * 80.;
                rect(p, "#4b6f8f", x, 306., 62., 74.);
                rect(p, "#3c5a75", x, 380., 62., 30.);
                rect(p, "#6d7376", x + 26., 410., 10., 40.);
            }
        } else {
            const GOODS: [&str; 6] = ["#b5473a", "#d9a63c", "#4f86a8", "#5f9a5b", "#e8e4da", "#8a5a86"];
            for row in 0..4 {
                let y = 128. + f64::from(row) * 76.;
                rect(p, "#8b8377", 24., y + 54., 720., 8.);
                for k in 0..26 {
                    let short = (k % 3) as f64 * 6.;
                    rect(p, GOODS[(k * 5 + row as usize * 2) % 6], 28. + k as f64 * 27.5, y + short, 21., 54. - short);
                }
            }
        }
    });
    w.block(Mat::PAINT, [0., 1.08, 0.025], [3.2, 2.16, 0.05], 0x4a4b4e);
    w.sheet(key, [0., 1.09, 0.055], [3.08, 2.05]);
    for u in [-1.54, -0.77, 0., 0.77, 1.54] {
        w.block(Mat::STEEL, [u, 1.08, 0.065], [0.05, 2.1, 0.03], FRAME);
    }
    for u in [-0.1, 0.1] {
        w.block(Mat::STEEL, [u, 1.05, 0.1], [0.03, 0.5, 0.04], 0xd6dadb);
    }
    let board = sign(w.b, &format!("Namchuncheon head {en}"), 1024., 128., 1., |p| {
        rect(p, "#4d4e52", 0., 0., 1024., 128.);
        write(p, ko, 512., 50., 66., 600., "#f2efe8", 700);
        write(p, en, 512., 104., 28., 600., "#d8d5cc", 500);
    });
    w.block(Mat::PAINT, [0., 2.38, 0.11], [3.3, 0.42, 0.22], 0x4d4e52);
    w.sheet(board, [0., 2.38, 0.224], [3.2, 0.4]);
}

/// The soffit of the open storey and the wall behind it at Namchuncheon, from
/// `a` to `z`, without the parts where the stairs and the hall stand. `o` is
/// the outer edge on the side `s`, `at` the middle of the stairs.
pub fn arcade(b: &Batch, [a, z]: [f64; 2], o: f64, s: f64, at: f64, hall: &Hall) {
    let inner = o - s * 5.;
    let soffit = |u: f64, v: f64, from: f64, to: f64| {
        if v - u > 0.01 && (from - to) * s > 0.01 {
            b.sweep(Mat::BASE, u, v, &[P(from, -2.7), P(to, -2.7)], 0x8f8c87, 2., 8.);
        }
    };
    let (first, last, end) = (at - 7.05, at + 7.05, js::min(z, hall.z + 1.9));
    let side = if s < 0. { hall.left - 0.12 } else { hall.right + 0.12 };
    let middle = o - s * 2.5;
    let x = hall.flights.iter().map(|f| f.x).min_by(|p, q| js::abs(p - middle).total_cmp(&js::abs(q - middle))).unwrap_or(middle);
    soffit(a, first, o, inner);
    soffit(first, last, o, x + s * 1.11);
    soffit(first, last, x - s * 1.11, inner);
    soffit(last, end, o, side);
    soffit(end, z, o, inner);
    for [u, v] in [[a, hall.a - 0.15], [end, z]] {
        if v - u > 0.01 {
            b.sweep(Mat::BASE, u, v, &[P(inner, -2.7), P(inner, -9.6)], 0x75736f, 2.4, 8.);
        }
    }
}

/// The hall over the tracks at Sindundoyechon. The stairs that `sindun.rs`
/// draws end at the doors in its back wall.
pub fn sindun_plan(b: &Batch, st: &Platform, aprons: &[Apron], [near, far]: [f64; 2], floor: f64) {
    if WEB_LOOK {
        return;
    }
    // Top of the flights, their length and the inside of the far wall.
    const TOP: f64 = 9.8;
    const RUN: f64 = 13.4;
    const END: f64 = 33.8;
    let c = &*b.course;
    let dir = c.dir;
    let stairs: Vec<f64> = aprons.iter().map(|p| (p.left + p.right) / 2. + p.fence * 1.42).collect();
    let (lo, hi) = (js::min(dir * near, dir * far) + 0.15, js::max(dir * near, dir * far) - 0.15);
    if super::bridge_hall::plan_end_hall(c, st, st.d + dir * TOP, dir, END - TOP, lo, hi, &stairs, RUN, None).is_none() {
        return;
    }
    // The slab of the building leaves the last metre behind the steps open.
    for x in stairs {
        b.box_(Mat::GRANITE, st.d + dir * (TOP + 0.72), x, floor - 0.57, 2.6, 1.1, 1.4, 0xb7b7b2);
    }
}

/// Yellow squares between the lamps (33002, 35473).
fn sindun_hall(b: &Batch, upper: &Upper) {
    let &Hall { a, z, gate, left, right, .. } = upper.hall;
    // As `build_hall` spaces the rows of lamps.
    let rows = js::max(3., js::round((right - left) / 3.4));
    let h = upper.top - 0.006;
    for d in js::upto(gate - 7.5, z - 1.2, 3.) {
        if d < a + 0.8 {
            continue;
        }
        for i in js::range(1., rows) {
            let x = left + (right - left) * i / rows;
            b.sweep(Mat::PAINT, d - 0.3, d + 0.3, &[P(x - 0.3, h), P(x + 0.3, h)], YELLOW, 1., 3.2);
        }
    }
}
/// The yellow wall round the ticket machines (19706, 40529).
fn machine_frame(w: &Wall, run: f64) {
    for k in [-1., 1.] {
        w.block(Mat::PAINT, [k * (run / 2. + 0.17), 1.17, 0.365], [0.3, 2.34, 0.73], YELLOW);
    }
    w.block(Mat::PAINT, [0., 2.13, 0.365], [run + 0.04, 0.42, 0.73], YELLOW);
}
/// Black seats on silver legs (30660, 40530).
fn seats(w: &Wall) {
    w.block(Mat::STEEL, [0., 0.36, 0.36], [3., 0.05, 0.08], 0xc2c6c8);
    for u in [-1.2, 1.2] {
        w.block(Mat::STEEL, [u, 0.18, 0.36], [0.05, 0.36, 0.05], 0xc2c6c8);
        w.block(Mat::STEEL, [u, 0.02, 0.36], [0.06, 0.04, 0.5], 0xc2c6c8);
    }
    for i in 0..5 {
        let u = (f64::from(i) - 2.) * 0.58;
        w.block(Mat::RUBBER, [u, 0.42, 0.38], [0.5, 0.06, 0.44], 0x1d1f21);
        w.block(Mat::RUBBER, [u, 0.67, 0.15], [0.5, 0.42, 0.05], 0x1d1f21);
    }
}
/// Two drinks machines without a maker's mark (19705).
fn vending(w: &Wall) {
    for (i, u) in [-0.5, 0.5].into_iter().enumerate() {
        w.block(Mat::PAINT, [u, 0.93, 0.4], [0.95, 1.8, 0.74], if i == 0 { 0xdfe1e0 } else { 0x3f6fae });
        w.block(Mat::RUBBER, [u, 1.3, 0.776], [0.8, 0.9, 0.012], 0x1b2126);
        for row in 0..3 {
            for k in 0..6 {
                let at = [u + (f64::from(k) - 2.5) * 0.125, 1.02 + f64::from(row) * 0.29, 0.786];
                w.block(Mat::PAINT, at, [0.07, 0.17, 0.012], CANS[((k * 2 + row * 3) as usize + i) % 6]);
            }
        }
        w.block(Mat::RUBBER, [u - 0.1, 0.36, 0.778], [0.5, 0.2, 0.014], 0x1b1d1f);
    }
}
const CANS: [u32; 6] = [0xb03b32, 0x2f6e9c, 0xd6b13c, 0x3b8a57, 0xe3e3de, 0x7a4a33];

// ---- Street floors behind glass ----

/// A plan with `u` along the front, `v` out to the street and `h` up.
struct Plan<'a> {
    b: &'a Batch,
    yaw: f64,
    p: &'a dyn Fn(f64, f64, f64) -> Vector3,
}
impl Plan<'_> {
    /// Box between two corners.
    fn block(&self, key: Mat, [u, w]: [f64; 2], [v, o]: [f64; 2], [low, high]: [f64; 2], color: u32) {
        if high - low < 0.002 {
            return;
        }
        let c = (self.p)((u + w) / 2., (v + o) / 2., (low + high) / 2.);
        self.b.block(key, c.x, c.y, c.z, js::abs(o - v), high - low, js::abs(w - u), color, self.yaw);
    }
    fn rod(&self, key: Mat, [u, v, h]: [f64; 3], [w, o, y]: [f64; 3], r: f64, color: u32) {
        self.b.rod(key, (self.p)(u, v, h), (self.p)(w, o, y), r, color, 0.);
    }
    /// Seen from both sides.
    fn quad(&self, corners: [[f64; 3]; 4], color: u32) {
        let [a, b, c, d] = corners.map(|[u, v, h]| (self.p)(u, v, h));
        self.b.quad(Mat::BASE, a, b, c, d, color, 1.6);
        self.b.quad(Mat::BASE, d, c, b, a, color, 1.6);
    }
    /// A print that faces along `[u, v]`.
    fn sheet(&self, key: Mat, [u, v, h]: [f64; 3], [wide, tall]: [f64; 2], [du, dv]: [f64; 2]) {
        let (at, to) = ((self.p)(u, v, h), (self.p)(u + du, v + dv, h));
        let q = *Quaternion::default().set_from_euler(Euler::ordered(0., js::atan2(to.x - at.x, to.z - at.z), 0., Order::YXZ));
        self.b.add(&UNITS.plane, key, Matrix4::new().compose(at, q, v3(wide, tall, 1.)), 0xffffff);
    }
    /// A board across `v`, read from both sides and hung from `top`.
    fn board(&self, key: Mat, [u, v, h]: [f64; 3], [wide, tall]: [f64; 2], top: f64) {
        self.block(Mat::PAINT, [u - wide / 2. - 0.03, u + wide / 2. + 0.03], [v - 0.06, v + 0.06], [h - tall / 2. - 0.03, h + tall / 2. + 0.03], BLUE);
        for s in [-1., 1.] {
            self.sheet(key, [u, v + s * 0.066, h], [wide, tall], [0., s]);
            self.rod(Mat::STEEL, [u + s * wide * 0.4, v, h + tall / 2.], [u + s * wide * 0.4, v, top], 0.02, 0x7f888b);
        }
    }
    /// The same across `u`.
    fn cross_board(&self, key: Mat, [u, v, h]: [f64; 3], [wide, tall]: [f64; 2], top: f64) {
        self.block(Mat::PAINT, [u - 0.06, u + 0.06], [v - wide / 2. - 0.03, v + wide / 2. + 0.03], [h - tall / 2. - 0.03, h + tall / 2. + 0.03], BLUE);
        for s in [-1., 1.] {
            self.sheet(key, [u + s * 0.066, v, h], [wide, tall], [s, 0.]);
            self.rod(Mat::STEEL, [u, v + s * wide * 0.4, h + tall / 2.], [u, v + s * wide * 0.4, top], 0.02, 0x7f888b);
        }
    }
    /// Two dark monitors that face along `v`.
    fn screens(&self, [u, v, h]: [f64; 3], top: f64) {
        for k in [-0.75, 0.75] {
            self.block(Mat::RUBBER, [u + k - 0.6, u + k + 0.6], [v - 0.06, v + 0.06], [h - 0.35, h + 0.35], 0x15181b);
            self.rod(Mat::STEEL, [u + k, v, h + 0.35], [u + k, v, top], 0.025, 0x4a4f52);
            for row in 0..3 {
                let y = h + 0.18 - f64::from(row) * 0.19;
                for s in [-1., 1.] {
                    self.block(Mat::LIGHT, [u + k - 0.48, u + k + 0.1], [v + s * 0.062, v + s * 0.066], [y - 0.035, y + 0.035], 0xe88a2e);
                    self.block(Mat::LIGHT, [u + k + 0.2, u + k + 0.48], [v + s * 0.062, v + s * 0.066], [y - 0.035, y + 0.035], 0x4fc06a);
                }
            }
        }
    }
    /// Fare gates with blue ends and bent rails, `lanes` narrow ones from `u`
    /// and a wide one after them. Returns the end of the row.
    fn gates(&self, u: f64, v: f64, lanes: usize, h: f64) -> f64 {
        const PITCH: f64 = 0.86;
        let end = u + lanes as f64 * PITCH + 1.2;
        let posts = (0..=lanes).map(|i| u + i as f64 * PITCH).chain([end]);
        for (i, x) in posts.enumerate() {
            self.block(Mat::STEEL, [x - 0.13, x + 0.13], [v - 0.6, v + 0.6], [h, h + 0.96], 0xb4b9ba);
            for s in [-1., 1.] {
                self.block(Mat::PAINT, [x - 0.14, x + 0.14], [v + s * 0.4, v + s * 0.62], [h + 0.12, h + 0.99], 0x4a76b8);
                let (lamp, color) = if (i % 2 == 0) == (s > 0.) { (Mat::LIGHT, 0x35e070) } else { (Mat::RED, 0xffffff) };
                self.block(lamp, [x - 0.04, x + 0.04], [v + s * 0.622, v + s * 0.632], [h + 0.76, h + 0.84], color);
                self.rod(Mat::PAINT, [x, v + s * 0.5, h + 0.98], [x, v + s * 0.3, h + 1.3], 0.025, 0x4a76b8);
            }
            self.rod(Mat::PAINT, [x, v - 0.3, h + 1.3], [x, v + 0.3, h + 1.3], 0.025, 0x4a76b8);
        }
        end
    }
    /// Low glass between the gates and the walls.
    fn screen(&self, [u, w]: [f64; 2], v: f64, h: f64) {
        self.block(Mat::GLASS, [u, w], [v - 0.01, v + 0.01], [h + 0.08, h + 1.2], PANE);
        self.block(Mat::STEEL, [u, w], [v - 0.03, v + 0.03], [h + 1.2, h + 1.25], FRAME);
        let n = js::max(1., js::round((w - u) / 1.4));
        for i in js::range_to(0., n) {
            let x = u + (w - u) * i / n;
            self.block(Mat::STEEL, [x - 0.025, x + 0.025], [v - 0.03, v + 0.03], [h, h + 1.2], FRAME);
        }
    }
    /// A wooden bench along `u`.
    fn bench(&self, u: f64, v: f64, h: f64, seat: u32) {
        self.block(Mat::PAINT, [u - 0.95, u + 0.95], [v - 0.22, v + 0.22], [h + 0.4, h + 0.46], seat);
        for k in [-0.7, 0.7] {
            self.block(Mat::STEEL, [u + k - 0.03, u + k + 0.03], [v - 0.2, v + 0.2], [h, h + 0.4], 0x8f9597);
        }
    }
    /// A drinks machine that faces the street.
    fn machine(&self, u: f64, v: f64, h: f64, color: u32) {
        self.block(Mat::PAINT, [u - 0.47, u + 0.47], [v, v + 0.74], [h, h + 1.83], color);
        self.block(Mat::RUBBER, [u - 0.4, u + 0.4], [v + 0.74, v + 0.752], [h + 0.85, h + 1.72], 0x1b2126);
        for row in 0..3 {
            for k in 0..6 {
                let (x, y) = (u + (f64::from(k) - 2.5) * 0.125, h + 0.94 + f64::from(row) * 0.27);
                self.block(Mat::PAINT, [x - 0.035, x + 0.035], [v + 0.752, v + 0.762], [y, y + 0.17], CANS[(k * 2 + row * 3) as usize % 6]);
            }
        }
    }
}
fn blue_board(b: &Batch, name: &str, ko: &str, en: &str) -> Mat {
    sign(b, name, 1024., 160., 1.05, |p| {
        rect(p, "#2857a8", 0., 0., 1024., 160.);
        write(p, ko, 512., 60., 74., 960., "#fff", 700);
        write(p, en, 512., 126., 38., 960., "#fff", 500);
    })
}

/// The street floor of Cheonmasan: gates between speckled round columns, with
/// the escalators and stairs to the passage behind them (18902, 30094, 32188,
/// 35126, 35127). It replaces the lower part of the front, whose two slanted
/// openings and doors become clear. One cannot walk in.
pub fn cheonmasan(site: &House) {
    if WEB_LOOK {
        return;
    }
    // From the square, as the house is written.
    let place = |u: f64, v: f64, h: f64| site.at([-u, v, h]);
    let e = &Plan { b: site.b, yaw: site.yaw, p: &place };
    const SHELL: u32 = 0xc9d0da;
    const FRONT: f64 = 8.;
    const TOP: f64 = 4.3;
    const LOW: f64 = -0.6;
    // A piece of the front from one height line to another.
    let wall = |[u, w]: [f64; 2], [a, z]: [f64; 2], [y, h]: [f64; 2]| {
        e.quad([[u, FRONT, a], [w, FRONT, z], [w, FRONT, h], [u, FRONT, y]], SHELL);
    };
    for span in [[-33., -23.4], [-9., -7.5], [1.5, 3.], [15.6, 24.]] {
        wall(span, [LOW; 2], [TOP; 2]);
    }
    // Under and over the slanted openings, whose outlines stay in the house.
    wall([-23.4, -9.], [LOW; 2], [0.2; 2]);
    wall([3., 15.6], [LOW; 2], [0.2; 2]);
    wall([-7.5, 1.5], [LOW; 2], [0.; 2]);
    wall([-7.5, 1.5], [3.6; 2], [TOP; 2]);
    for (u, w, a, z) in [(-23.4, -21., 2.4, 3.9), (-21., -9., 3.9, 3.6), (3., 13., 3.7, 4.), (13., 14.8, 4., 3.4), (14.8, 15.6, 3.4, 0.2)] {
        wall([u, w], [a, z], [TOP; 2]);
    }
    for [u, w] in [[-23.4, -9.], [3., 15.6]] {
        e.block(Mat::GLASS, [u, w], [FRONT - 0.12, FRONT - 0.08], [0.2, 3.7], PANE);
    }
    // Doors under the blue board.
    e.block(Mat::GLASS, [-7.5, 1.5], [FRONT - 0.12, FRONT - 0.08], [0., 3.6], PANE);
    e.block(Mat::STEEL, [-7.5, 1.5], [FRONT - 0.16, FRONT - 0.04], [2.45, 2.55], FRAME);
    for i in 0..=6 {
        let u = -7.5 + 1.5 * f64::from(i);
        e.block(Mat::STEEL, [u - 0.04, u + 0.04], [FRONT - 0.16, FRONT - 0.04], [0., 3.6], FRAME);
    }

    // Dark polished floor, white walls and a white grid overhead.
    const FLOOR: f64 = 0.06;
    const ROOF: f64 = 4.12;
    let (l, r, back) = (-25., 17., -7.55);
    let inside = FRONT - 0.2;
    e.block(Mat::TILE, [l, r], [back, inside], [-0.4, FLOOR], 0x4c4b4a);
    for u in js::upto(l + 3., r - 0.5, 6.) {
        e.block(Mat::BASE, [u - 0.2, u + 0.2], [back, inside], [FLOOR, FLOOR + 0.004], 0x8a8781);
    }
    for u in [l, r] {
        e.block(Mat::BASE, [u - 0.1, u + 0.1], [back, inside], [LOW, ROOF], 0xdfe0dc);
    }
    e.block(Mat::BASE, [l, r], [back, back + 0.06], [FLOOR, ROOF], 0xdfe0dc);
    // The way up goes through the ceiling at the left.
    let (near, far, foot, head) = (-6.9, -3.2, -9.5, -20.);
    let lid = |span: [f64; 2], deep: [f64; 2]| e.block(Mat::BASE, span, deep, [ROOF, ROOF + 0.08], 0xecedea);
    lid([-13., r], [back, inside]);
    lid([l, -13.], [far, inside]);
    lid([l, -13.], [back, near]);
    lid([l, -22.], [near, far]);
    for v in js::upto(back + 1.2, inside, 1.2) {
        e.block(Mat::PAINT, [-12.9, r], [v - 0.012, v + 0.012], [ROOF - 0.006, ROOF], 0xb9bcba);
    }
    for u in js::upto(-12., r - 1., 4.) {
        for v in [-4.6, 0., 4.6] {
            e.block(Mat::LIGHT, [u - 0.6, u + 0.6], [v - 0.14, v + 0.14], [ROOF - 0.02, ROOF - 0.008], 0xf4f7f8);
        }
    }
    for u in [-19., -11.5, -4., 3.5, 11.] {
        for v in [-2.4, 4.4] {
            e.rod(Mat::GRANITE, [u, v, FLOOR], [u, v, ROOF], 0.42, 0x55524f);
            e.rod(Mat::BASE, [u, v, FLOOR], [u, v, FLOOR + 0.16], 0.45, 0x2a2829);
        }
    }

    // Four gates and a wide one, with the board for both platforms.
    let v = 0.6;
    let end = e.gates(-8.6, v, 4, FLOOR);
    e.screen([l, -8.8], v, FLOOR);
    e.screen([end + 0.2, 5.9], v, FLOOR);
    // The machines and the counter lie outside the gates.
    e.block(Mat::BASE, [5.9, 6.], [back, v + 0.03], [FLOOR, 2.6], 0xdfe0dc);
    let tracks = blue_board(e.b, "Cheonmasan tracks", "1 · 2  타는 곳", "Tracks");
    e.board(tracks, [-6.2, v + 0.1, 3.05], [4.2, 0.656], ROOF);
    e.screens([-1.9, v + 0.1, 3.05], ROOF);
    // Two escalators and the stairs beside them, all glazed at the sides.
    let rise = 5.4;
    let steps = 33.;
    for i in js::range(0., steps) {
        let (u, w) = (foot + (head - foot) * i / steps, foot + (head - foot) * (i + 1.) / steps);
        let h = FLOOR + rise * (i + 1.) / steps;
        e.block(Mat::GRANITE, [w, u], [-6.8, -5.45], [h - 0.35, h], 0xa9a7a2);
        for v in [-4.85, -3.75] {
            e.block(Mat::STEEL, [w, u], [v - 0.42, v + 0.42], [h - 0.35, h - 0.02], 0x3d4143);
        }
    }
    for v in [-6.85, -5.4, -4.3, -3.25] {
        let edge = |u: f64, h: f64| [u, v, h];
        e.rod(Mat::RUBBER, edge(foot, FLOOR + 0.95), edge(head, FLOOR + rise + 0.95), 0.04, 0x25282a);
        e.rod(Mat::STEEL, edge(foot, FLOOR + 0.12), edge(head, FLOOR + rise + 0.12), 0.05, 0xc2c6c5);
        e.block(Mat::STEEL, [foot - 0.03, foot + 0.03], [v - 0.04, v + 0.04], [FLOOR, FLOOR + 0.95], 0xc2c6c5);
    }
    // White lining of the opening overhead.
    for v in [near, far] {
        e.block(Mat::BASE, [-22., -13.], [v - 0.05, v + 0.05], [ROOF, 7.9], 0xe4e5e1);
    }
    e.block(Mat::BASE, [-22.05, -21.95], [near, far], [ROOF, 7.9], 0xe4e5e1);
    e.block(Mat::BASE, [-13.05, -12.95], [near, far], [ROOF + 0.08, 7.9], 0xe4e5e1);
    e.block(Mat::BASE, [-22., -13.], [near, far], [7.9, 7.96], 0xecedea);
    e.block(Mat::GRANITE, [-22., head], [near, far], [FLOOR + rise - 0.3, FLOOR + rise], 0x8a8781);

    // Counter of the station office at the right, ticket machines beside it.
    e.block(Mat::BASE, [6.2, 11.8], [back, -4.6], [FLOOR, 1.05], 0xd8d6cf);
    e.block(Mat::RUBBER, [6.1, 11.9], [-4.75, -4.35], [1.05, 1.12], 0x202224);
    e.block(Mat::GLASS, [6.2, 11.8], [-4.62, -4.58], [1.12, 2.5], PANE);
    e.block(Mat::PAINT, [6.1, 11.9], [-4.8, -4.4], [2.5, 3.1], BLUE);
    let help = blue_board(e.b, "Cheonmasan office", "고객지원실", "Information");
    e.sheet(help, [9., -4.39, 2.8], [3.6, 0.5625], [0., 1.]);
    for (i, u) in [13.2, 14.15].into_iter().enumerate() {
        e.block(Mat::PAINT, [u - 0.45, u + 0.45], [back + 0.1, back + 0.8], [FLOOR, 1.95], 0x24406f);
        e.block(Mat::LIGHT, [u - 0.25, u + 0.25], [back + 0.8, back + 0.81], [1.1, 1.5], if i == 0 { 0x9cc4e8 } else { 0xa8cdb6 });
    }
    e.machine(15.9, back + 0.1, FLOOR, 0xdfe1e0);
    for u in [6., 9., 12.] {
        e.bench(u, 5.9, FLOOR, 0x9a6b42);
    }
}

/// The street floor of Chowol behind the glass of both exits (671, 672, 19700,
/// 30663, 33007, 35475 and 40550 to 40555). `under` is the lower edge of the
/// silver band and `top` its upper one. One cannot walk in: the platforms lie in
/// the cut below, and the model has no way down to them.
pub fn chowol(b: &Batch, yaw: f64, p: &dyn Fn(f64, f64, f64) -> Vector3, under: &dyn Fn(f64) -> f64, top: &dyn Fn(f64) -> f64) {
    if WEB_LOOK {
        return;
    }
    let e = &Plan { b, yaw, p };
    const WHITE: u32 = 0xe3e4e1;
    const GREY: u32 = 0x8a8e90;
    // Left end behind the doors of exit 2, right end, back wall, porch glass
    // and the glass at the left of it.
    let (l, r, back) = (-50.8, 9., -26.8);
    let (porch, glass, step) = (-6.15, -0.55, -31.);
    let deck = |u: f64| top(u) - 0.3;

    // Grey deck on trusses, with a black duct below.
    let n = 20.;
    // A piece ends where the front steps back.
    let at = |i: f64| if i <= 7. { l + (step - l) * i / 7. } else { step + (r - step) * (i - 7.) / (n - 7.) };
    for i in js::range(0., n) {
        let (u, w) = (at(i), at(i + 1.));
        let front = if w <= step + 0.01 { glass } else { porch };
        e.quad([[u, back, deck(u)], [w, back, deck(w)], [w, front, deck(w)], [u, front, deck(u)]], 0x9b9fa1);
        // Inner side of the band over the glass, and of the back wall.
        e.quad([[u, front, under(u)], [w, front, under(w)], [w, front, deck(w)], [u, front, deck(u)]], WHITE);
        e.quad([[u, back, 0.], [w, back, 0.], [w, back, deck(w)], [u, back, deck(u)]], WHITE);
        e.rod(Mat::PAINT, [u, -12.6, deck(u) - 0.75], [w, -12.6, deck(w) - 0.75], 0.32, 0x26292b);
        if i % 2. != 0. {
            continue;
        }
        let (h, f) = (deck(u) - 0.12, if u < step { glass } else { porch });
        e.rod(Mat::PAINT, [u, back, h], [u, f, h], 0.06, GREY);
        e.rod(Mat::PAINT, [u, back, h - 0.9], [u, f, h - 0.9], 0.06, GREY);
        let m = js::round((f - back) / 2.2);
        for k in js::range(0., m) {
            let (v, o) = (back + (f - back) * k / m, back + (f - back) * (k + 1.) / m);
            let (a, z) = if k % 2. == 0. { (h, h - 0.9) } else { (h - 0.9, h) };
            e.rod(Mat::PAINT, [u, v, a], [u, o, z], 0.035, GREY);
        }
        for v in [-23., -16.5, -9.5] {
            e.block(Mat::LIGHT, [u + 1.2, u + 2.6], [v - 0.14, v + 0.14], [h - 1.02, h - 0.96], 0xf4f7f8);
        }
    }
    // Over exit 2 and beside the step in the front.
    e.block(Mat::BASE, [l - 0.05, l], [back, glass], [under(-54.), deck(l)], WHITE);
    e.block(Mat::BASE, [step - 0.1, step], [porch, glass], [under(step), deck(step)], WHITE);
    e.block(Mat::GLASS, [step - 0.07, step - 0.03], [porch, glass], [0., under(step)], 0x31524c);
    for v in js::upto(porch + 0.05, glass, 1.37) {
        e.block(Mat::PAINT, [step - 0.1, step], [v - 0.03, v + 0.03], [0., under(step)], 0xd2dad6);
    }
    // Grey stone floor in large slabs.
    e.block(Mat::TILE, [l, r], [back, porch], [0., 0.012], 0x9d9c98);
    e.block(Mat::TILE, [l, step], [porch, glass], [0., 0.012], 0x9d9c98);
    for u in js::upto(l + 4., r - 0.5, 4.8) {
        e.block(Mat::BASE, [u - 0.15, u + 0.15], [-19., porch], [0.012, 0.016], 0x77777a);
    }

    // Rooms along the back: terracotta, green panels, then the station office.
    let room = -19.;
    let high = 4.4;
    e.block(Mat::BASE, [step, r], [back, room], [0., high], WHITE);
    e.block(Mat::BASE, [-38., step], [back, room - 0.6], [0., high], 0xa9583c);
    for h in js::upto(0.55, high, 0.55) {
        e.block(Mat::BASE, [-38., step], [room - 0.6, room - 0.592], [h - 0.012, h + 0.012], 0x7f3f2a);
    }
    for i in 0..10 {
        let u = step + 0.05 + 2.5 * f64::from(i);
        for (k, [low, up]) in [[0.12, 1.3], [1.34, 2.52], [2.56, 3.74]].into_iter().enumerate() {
            let tone = if (i as usize + k) % 4 == 1 { 0x9cc05a } else { 0x5f9c80 };
            e.block(Mat::PAINT, [u, u + 2.45], [room, room + 0.05], [low, up], tone);
        }
    }
    for u in [-4.6, -3.4, -2.2, -1.] {
        e.block(Mat::GLASS, [u, u + 1.14], [room + 0.02, room + 0.05], [0.05, 2.5], 0x9fb6b4);
        e.block(Mat::STEEL, [u - 0.03, u + 0.03], [room, room + 0.08], [0., 2.5], FRAME);
    }
    e.block(Mat::PAINT, [-4.7, 0.2], [room, room + 0.14], [2.5, 3.1], BLUE);
    let help = blue_board(b, "Chowol office", "고객지원실", "Information");
    e.sheet(help, [-2.25, room + 0.145, 2.8], [3.6, 0.5625], [0., 1.]);

    // White panels at the right end, with a door in a green frame.
    e.block(Mat::BASE, [r, r + 0.1], [room, porch], [0., deck(r)], WHITE);
    for h in js::upto(1.2, deck(r), 1.2) {
        e.block(Mat::BASE, [r - 0.006, r], [room, porch], [h - 0.01, h + 0.01], 0xb3b6b4);
    }
    e.block(Mat::PAINT, [r - 0.08, r], [-14.2, -11.2], [0., 2.75], 0x4f9a5e);
    e.block(Mat::BASE, [r - 0.09, r - 0.02], [-13.8, -11.6], [0., 2.3], 0x3b4144);
    let toilet = blue_board(b, "Chowol toilet", "화장실", "Toilet");
    e.sheet(toilet, [r - 0.1, -12.7, 2.53], [2., 0.3125], [-1., 0.]);

    // Tall windows behind the gates at the back. The outer wall has none.
    for i in 0..4 {
        let u = -49.8 + 3. * f64::from(i);
        e.block(Mat::PAINT, [u, u + 2.8], [back, back + 0.05], [0.5, 4.6], 0xf0f1ee);
        for k in 0..2 {
            let w = u + 0.1 + 1.33 * f64::from(k);
            for [low, up] in [[0.6, 2.5], [2.6, 4.5]] {
                e.block(Mat::PAINT, [w, w + 1.25], [back + 0.05, back + 0.06], [low, up], 0xb9ccd2);
            }
        }
    }
    // Two rows of gates, one for each direction, under low white ceilings.
    let east = blue_board(b, "Chowol east", "부발 · 여주 방면", "for Bubal · Yeoju");
    let west = blue_board(b, "Chowol west", "경기광주 · 판교 방면", "for Gyeonggi Gwangju · Pangyo");
    for (u, v, key) in [(-47.6, -20.4, east), (-46.4, -6.6, west)] {
        let end = e.gates(u, v, 6, 0.012);
        e.block(Mat::BASE, [u - 1.4, end + 1.4], [v - 1.2, v + 2.], [3.7, 3.78], 0xecedea);
        for k in [0.2, 0.8] {
            let q = u + (end - u) * k;
            e.block(Mat::LIGHT, [q - 0.6, q + 0.6], [v + 0.8, v + 1.1], [3.685, 3.698], 0xf4f7f8);
            e.rod(Mat::STEEL, [q, v + 0.4, 3.78], [q, v + 0.4, deck(q) - 0.9], 0.025, 0x7f888b);
        }
        e.board(key, [u + 1.8, v + 0.2, 3.1], [3.6, 0.5625], 3.7);
        e.screens([end - 1.4, v + 0.2, 3.1], 3.7);
        e.screen([l + 0.1, u - 0.2], v, 0.012);
        if v < -10. {
            e.screen([end + 0.2, -38.], v, 0.012);
        } else {
            e.screen([-35., step - 0.1], v, 0.012);
        }
    }
    // Curved counter between the gates and the wall: white over blue.
    let (cu, cv) = (-37., -7.6);
    for i in 0..10 {
        let t = |k: f64| PI * 2. * k / 10.;
        let (a, z) = (t(f64::from(i)), t(f64::from(i) + 1.));
        let spot = |k: f64, q: f64, h: f64| [cu + q * js::cos(k), cv + q * js::sin(k), h];
        for (q, low, up, color) in [(1.55, 0., 0.7, BLUE), (1.55, 0.7, 1.08, WHITE), (1.5, 2.55, 3., BLUE)] {
            e.quad([spot(a, q, low), spot(z, q, low), spot(z, q, up), spot(a, q, up)], color);
        }
        e.quad([spot(a, 1.6, 1.08), spot(z, 1.6, 1.08), spot(z, 1.2, 1.08), spot(a, 1.2, 1.08)], 0xd9dbd8);
        e.quad([spot(a, 1.5, 3.), spot(z, 1.5, 3.), spot(z, 0., 3.), spot(a, 0., 3.)], WHITE);
        if i % 2 == 0 {
            e.rod(Mat::STEEL, spot(a, 1.45, 1.08), spot(a, 1.45, 2.55), 0.03, FRAME);
        }
    }
    // Glazed lift in a teal frame near the glass of exit 2.
    let (u, w, v, o) = (-49.6, -47.6, -4.2, -2.);
    e.block(Mat::GLASS, [u, w], [v, o], [0.1, 4.6], 0x9fc8c0);
    for h in [0.05, 2.4, 4.6] {
        e.block(Mat::PAINT, [u - 0.06, w + 0.06], [v - 0.06, o + 0.06], [h - 0.05, h + 0.05], 0x3f8f8a);
    }
    for u in [u, w] {
        for v in [v, o] {
            e.block(Mat::PAINT, [u - 0.08, u + 0.08], [v - 0.08, v + 0.08], [0., 4.6], 0x3f8f8a);
        }
    }

    // Orange tactile paths from exit 1 to both rows of gates and to exit 2.
    let path = |span: [f64; 2], deep: [f64; 2]| e.block(Mat::PAINT, span, deep, [0.016, 0.022], 0xd58a34);
    path([-0.15, 0.15], [-13.15, porch - 0.4]);
    path([l + 0.6, -0.15], [-13.15, -12.85]);
    for (u, [v, o]) in [(-41.8, [-19.4, -13.15]), (-40.6, [-12.85, -7.6])] {
        path([u - 0.15, u + 0.15], [v, o]);
    }
    // Signs across the hall, benches, drinks and lockers along the green wall.
    let tracks = blue_board(b, "Chowol tracks", "타는 곳", "Tracks");
    let out = blue_board(b, "Chowol out", "나가는 곳  1 · 2", "Exit");
    e.cross_board(tracks, [-29.5, -10.2, 3.3], [3.6, 0.5625], deck(-29.5) - 0.9);
    e.cross_board(out, [-12., -10.2, 3.3], [3.6, 0.5625], deck(-12.) - 0.9);
    for u in [-28., -25., -10.] {
        e.bench(u, room + 0.9, 0.012, 0x9a6b42);
    }
    for (u, color) in [(-21.5, 0xdfe1e0), (-20.5, 0x3f6fae)] {
        e.machine(u, room + 0.08, 0.012, color);
    }
    for i in 0..5 {
        let u = -17.6 + 0.92 * f64::from(i);
        e.block(Mat::STEEL, [u, u + 0.9], [room + 0.06, room + 0.6], [0.012, 1.9], 0xb7bcbe);
        for h in [0.62, 1.25] {
            e.block(Mat::RUBBER, [u + 0.03, u + 0.87], [room + 0.6, room + 0.604], [h - 0.008, h + 0.008], 0x5a6063);
        }
    }
}
