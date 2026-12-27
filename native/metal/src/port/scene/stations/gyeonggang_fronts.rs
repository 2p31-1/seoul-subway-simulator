//! src/scene/stations/gyeonggang-fronts.ts
//!
//! Street halls of Icheon, Bubal, Sejongdaewangneung and Yeoju, and the halls
//! under Samdong and Gyeonggi Gwangju. Outlines of the plots come from the map.
//! Arrangement and colours follow the photographs listed in
//! docs/seoul-gyeonggang-platforms.md, sizes are estimated from doors.
use super::forecourt::{BRICK, SLAB, gate_board, pave, pylon, street};
use crate::course::Platform;
use crate::geom::*;
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::platform_access::{Room, around_wells};
use crate::scene::signs::Signs;
use std::sync::{Arc, LazyLock};

/// Middle of the hall along the track, street face, outward side and level.
#[derive(Clone, Copy)]
pub struct Plot {
    pub d: f64,
    pub front: f64,
    pub s: f64,
    pub ground: f64,
    pub length: f64,
}
/// What the building must leave open: the stairs of the platforms, where they
/// stand, and the walkable hall.
#[derive(Clone, Copy)]
pub struct Openings<'a> {
    pub wells: &'a [[f64; 2]],
    pub access: f64,
    pub room: Option<&'a Room>,
}

const MULLION: u32 = 0xc9d0d3;
const DARK: u32 = 0x232c31;
const BLUE: u32 = 0x2f5f86;

/// u runs to the right of someone facing the hall, v out towards the street.
struct Site<'a> {
    b: &'a Batch,
    plot: Plot,
    open: Openings<'a>,
}
#[allow(clippy::too_many_arguments)]
impl Site<'_> {
    fn d(&self, u: f64) -> f64 {
        self.plot.d + self.plot.s * u
    }
    fn x(&self, v: f64) -> f64 {
        self.plot.front + self.plot.s * v
    }
    fn p(&self, u: f64, v: f64, h: f64) -> Vector3 {
        self.b.coord(self.d(u), self.x(v), self.plot.ground + h)
    }
    /// Box between two corners.
    fn block(&self, key: Mat, u: f64, w: f64, v: f64, o: f64, low: f64, high: f64, color: u32) {
        let (d, x, y) = (self.d((u + w) / 2.), self.x((v + o) / 2.), self.plot.ground + (low + high) / 2.);
        let (wide, tall, long) = (js::abs(o - v), high - low, js::abs(w - u));
        self.b.box_(key, d, x, y, wide, tall, long, color);
    }
    fn rod(&self, key: Mat, [a, b, c]: [f64; 3], [u, v, w]: [f64; 3], r: f64, color: u32) {
        self.b.rod(key, self.p(a, b, c), self.p(u, v, w), r, color, 0.);
    }
    fn quad(&self, key: Mat, corners: [[f64; 3]; 4], color: u32, tile: f64) {
        let [a, b, c, d] = corners.map(|[u, v, h]| self.p(u, v, h));
        self.b.quad(key, a, b, c, d, color, tile);
    }
    /// Glazing on a front face with its frame.
    fn glazing(&self, u: f64, w: f64, v: f64, low: f64, high: f64, pitch: f64, rise: f64, color: u32) {
        let (b, ground) = (self.b, self.plot.ground);
        self.block(Mat::STEEL, u, w, v - 0.1, v + 0.02, low, high, color);
        let n = js::max(1., js::round((w - u) / pitch));
        let m = js::max(1., js::round((high - low) / rise));
        for i in js::range_to(0., n) {
            b.box_(Mat::PAINT, self.d(u + (w - u) * i / n), self.x(v + 0.05), ground + (low + high) / 2., 0.12, high - low, 0.07, MULLION);
        }
        for i in js::range_to(0., m) {
            b.box_(Mat::PAINT, self.d((u + w) / 2.), self.x(v + 0.05), ground + low + (high - low) * i / m, 0.12, 0.07, w - u, MULLION);
        }
    }
    /// Joints of cladding panels on a front face.
    fn joints(&self, u: f64, w: f64, v: f64, low: f64, high: f64, pitch: f64, rise: f64, color: u32) {
        let (b, ground) = (self.b, self.plot.ground);
        for q in js::upto(u + pitch, w - 0.1, pitch) {
            b.box_(Mat::BASE, self.d(q), self.x(v + 0.006), ground + (low + high) / 2., 0.012, high - low, 0.03, color);
        }
        for h in js::upto(low + rise, high - 0.1, rise) {
            b.box_(Mat::BASE, self.d((u + w) / 2.), self.x(v + 0.006), ground + h, 0.012, 0.03, w - u, color);
        }
    }
    fn gate(&self, labels: &Signs, number: &str, u: f64, v: f64, h: f64, w: f64) {
        let key = super::kh_survey::door(self.b, labels.entrance, self.plot.d, number);
        gate_board(self.b, key, self.d(u), self.x(v), self.plot.ground + h, w, self.plot.s);
    }
    /// Letters on a white louvred frame above the roof. It faces the street, or
    /// along the building when `end` is 1 (right) or -1 (left).
    fn roof_sign(&self, key: Mat, u: f64, v: f64, h: f64, w: f64, end: f64) {
        let tall = w * 0.36;
        let white = 0xdfe2e1;
        let half = w / 2.;
        let at = |q: f64, out: f64, y: f64| if end != 0. { [u + end * out, v - end * q, h + y] } else { [u + q, v + out, h + y] };
        for i in js::range(0., 8.) {
            let y = 0.7 + tall * i / 7.;
            self.rod(Mat::PAINT, at(-half, 0., y), at(half, 0., y), 0.05, white);
        }
        for q in [-half, 0., half] {
            self.rod(Mat::PAINT, at(q, -0.06, 0.), at(q, -0.06, 0.7 + tall), 0.06, white);
            self.rod(Mat::PAINT, at(q, -1.9, 0.), at(q, -0.06, 0.5 + tall * 0.8), 0.045, white);
        }
        let s = self.plot.s;
        let [fu, fv, fh] = at(0., 0.12, 0.7 + tall / 2.);
        let yaw = if end == 0. {
            s * HALF
        } else if s * end > 0. {
            PI
        } else {
            0.
        };
        self.b.face(key, self.d(fu), self.x(fv), self.plot.ground + fh, w, w * super::kh_survey::face_share(self.b, self.plot.d), yaw, 0xffffff, 0.);
    }
    /// Bus shelter or covered walk: a flat roof on two rows of posts.
    fn shelter(&self, u: f64, w: f64, v: f64, o: f64, h: f64, post: u32, roof: u32, key: Mat) {
        self.block(key, u - 0.5, w + 0.5, v - 0.4, o + 0.4, h, h + 0.14, roof);
        for e in [v, o] {
            self.block(Mat::PAINT, u - 0.5, w + 0.5, e - 0.06, e + 0.06, h - 0.16, h, post);
        }
        let n = js::max(1., js::round((w - u) / 5.));
        for i in js::range_to(0., n) {
            for e in [v, o] {
                self.b.pole(Mat::PAINT, self.d(u + (w - u) * i / n), self.x(e), self.plot.ground + h / 2., 0.11, h, post);
            }
        }
        if key != Mat::GLASS {
            return;
        }
        // Panes lie on white rafters, on a frame carried by round posts
        // (19794 and 32994).
        for e in [u, w] {
            self.block(Mat::PAINT, e - 0.08, e + 0.08, v - 0.4, o + 0.4, h - 0.2, h - 0.02, post);
            let n = js::max(1., js::round((o - v) / 5.));
            for i in js::range(1., n) {
                self.b.pole(Mat::PAINT, self.d(e), self.x(v + (o - v) * i / n), self.plot.ground + h / 2., 0.11, h, post);
            }
        }
        let n = js::round((o - v) / 0.95);
        for i in js::range(1., n) {
            let q = v + (o - v) * i / n;
            self.block(Mat::PAINT, u - 0.5, w + 0.5, q - 0.05, q + 0.05, h - 0.12, h, post);
        }
    }
}

/// Closed shell through rings of the same number of points.
fn shell(b: &Batch, rings: &[Vec<Vector3>], shade: impl Fn(usize, usize) -> u32, key: Mat) {
    for (j, w) in rings.windows(2).enumerate() {
        let (low, high) = (&w[0], &w[1]);
        for i in 0..high.len() {
            let k = (i + 1) % high.len();
            b.quad(key, low[i], low[k], high[k], high[i], shade(j, i), 1.6);
        }
    }
}

/// Icheon: a gilded hall with rounded shoulders, a low glazed link and a pale
/// shell shaped like a jar with slanted slits (18851, 19314, 19784 and 27287).
static JAR: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    let outline = [[9.7, 0.], [11.4, 4.5], [11.5, 5.], [11.1, 7.3], [9.9, 10.3], [7.8, 12.9], [5., 14.6], [2.2, 15.3], [0., 15.4]];
    Arc::new(LatheGeometry(&outline.map(|[x, y]| v2(x, y)), &[36.]).bound())
});
#[rustfmt::skip]
const SLITS: [[f64; 2]; 12] = [
    [-1.15, 7.6], [-0.85, 9.7], [-0.62, 7.], [-0.36, 9.4], [-0.2, 9.6], [0.05, 6.9],
    [0.3, 9.8], [0.55, 7.4], [0.8, 9.5], [1.1, 7.2], [1.35, 9.2], [-1.45, 9.],
];
fn icheon(e: &Site, labels: &Signs) {
    let b = e.b;
    let (gold, seam) = (0xb5a274, 0x8d7f5a);
    // Rounded in plan as well as at the eaves.
    let [u0, u1, v0, v1] = [-45.5, -17., -16.5, 1.5];
    let ring = |h: f64, inset: f64| {
        let r = 6.5;
        let mut points = vec![];
        for (cu, cv, a) in [(u1 - r, v1 - r, 0.), (u0 + r, v1 - r, 1.), (u0 + r, v0 + r, 2.), (u1 - r, v0 + r, 3.)] {
            for i in js::range_to(0., 5.) {
                let t = (a + i / 5.) * HALF;
                let q = js::max(0.3, r - inset * 0.35);
                let su = if a == 0. || a == 3. { 1. } else { -1. };
                let sv = if a < 2. { 1. } else { -1. };
                points.push(e.p(cu + js::cos(t) * q - su * inset * 0.65, cv + js::sin(t) * q - sv * inset * 0.65, h));
            }
        }
        points
    };
    let tones = [0xae9b6d, 0xb5a274, 0xbaa87c];
    let rings = [[0., 0.], [4., 0.], [5.4, 0.2], [6.5, 0.8], [7.3, 1.9], [7.9, 3.6], [8.2, 6.]].map(|[h, inset]| ring(h, inset));
    shell(b, &rings, |j, i| tones[(i * 2 + j) % 3], Mat::PAINT);
    let lid = [[u0 + 4., v1 - 4., 8.2], [u1 - 4., v1 - 4., 8.2], [u1 - 4., v0 + 4., 8.2], [u0 + 4., v0 + 4., 8.2]];
    e.quad(Mat::PAINT, lid, gold, 1.);
    for u in js::upto(u0 + 7., u1 - 6.4, 1.6) {
        e.block(Mat::BASE, u - 0.02, u + 0.02, v1, v1 + 0.02, 0., 4., seam);
    }
    e.block(Mat::BASE, u0 + 6.5, u1 - 6.5, v1, v1 + 0.03, 3.96, 4.04, seam);
    for u in [-37., -29.] {
        e.block(Mat::STEEL, u - 0.9, u + 0.9, v1, v1 + 0.05, 2., 2.9, 0x4b5a60);
    }
    e.roof_sign(labels.exterior, -28., -4., 7.8, 10.5, 0.);
    e.roof_sign(labels.exterior, -41., -8., 7.6, 10.5, -1.);
    // Link with a strip of windows over a brick sill.
    e.block(Mat::BASE, -19., 9., -15., -1.6, 0., 4.5, 0x8c8478);
    e.glazing(-17., 6., -1.58, 1.1, 3.5, 1.7, 1.2, 0x4b7470);
    e.block(Mat::PAINT, -19., 9., -15.4, -0.9, 3.75, 4.5, 0xb98a4d);
    // Splayed golden cheeks beside the doors.
    e.block(Mat::BASE, 5.2, 14., -4., 0.2, 0., 4.4, DARK);
    e.glazing(6.4, 12.6, 0.24, 0., 3.5, 1.55, 2.6, 0x55847a);
    for [u, o] in [[5.2, -1.1], [13.6, 1.1]] {
        e.quad(Mat::PAINT, [[u, -0.1, 0.], [u + o, 1.7, 0.], [u + o * 0.5, 1.7, 4.7], [u, -0.1, 4.7]], 0xd2a336, 1.);
        e.quad(Mat::PAINT, [[u + o, 1.7, 0.], [u + o * 1.9, -0.1, 0.], [u + o * 1.6, -0.1, 4.7], [u + o * 0.5, 1.7, 4.7]], 0xd9ab3e, 1.);
    }
    e.block(Mat::PAINT, 4.6, 14.4, -0.4, 1.7, 4.4, 5., 0xd2a336);
    e.gate(labels, "1", 9.5, 0.5, 3.85, 6.4);
    e.shelter(5.5, 13.5, 2., 8.5, 3.9, 0x59606a, 0x3d434b, Mat::PAINT);
    // Jar, then the plain blue-grey service wing beyond it.
    b.place(&JAR, Mat::BASE, e.d(21.5), e.x(-5.5), e.plot.ground, 1., 1., 1., 0xd3cba4);
    let profile = |h: f64| {
        if h < 4.5 {
            9.7 + 1.7 * h / 4.5
        } else if h < 7.3 {
            11.4 - (h - 5.) * 0.13
        } else if h < 10.3 {
            11.1 - (h - 7.3) * 0.4
        } else {
            9.9 - (h - 10.3) * 0.81
        }
    };
    for [turn, h] in SLITS {
        let at = |y: f64, q: f64| [21.5 + js::sin(turn + q) * (profile(y) + 0.03), -5.5 + js::cos(turn + q) * (profile(y) + 0.03), y];
        e.rod(Mat::BASE, at(h - 1.4, -0.03), at(h + 1.4, 0.03), 0.17, 0x37444a);
    }
    // Tall panes round the foot, leaning with the wall.
    let foot = |t: f64, h: f64| [21.5 + js::sin(t) * (profile(h) + 0.08), -5.5 + js::cos(t) * (profile(h) + 0.08), h];
    for i in js::range_to(-3., 3.) {
        let (t, u) = (i * 0.21 - 0.075, i * 0.21 + 0.075);
        e.quad(Mat::STEEL, [foot(t, 0.2), foot(u, 0.2), foot(u, 3.5), foot(t, 3.5)], 0x4f7f79, 1.);
    }
    e.block(Mat::BASE, 30., 45.5, -17., -2.5, 0., 5.4, 0x66748a);
    e.joints(33., 45.5, -2.5, 0., 5.4, 2.4, 1.35, 0x4e5b70);
}

/// Bubal: blue glazing below a long orange eave, a panelled block with the name
/// on the right and orange frames before a terrace on the left (19315, 19789,
/// 23693, 23696 and 27266).
fn bubal(e: &Site, labels: &Signs) {
    let (b, ground) = (e.b, e.plot.ground);
    let (orange, stone, line) = (0xdb6a2a, 0xcbbb9f, 0xa5967d);
    e.block(Mat::BASE, 14., 46., -17., 0., 0., 10.4, stone);
    e.joints(14., 46., 0., 0., 10.4, 2.6, 1.3, line);
    e.block(Mat::BASE, 30., 45., -0.02, 0.03, 0., 2.9, DARK);
    for u in js::through(30., 45., 3.75) {
        e.block(Mat::BASE, u - 0.35, u + 0.35, 0., 0.4, 0., 2.9, stone);
    }
    b.face(labels.exterior, e.d(29.), e.x(0.1), ground + 7.9, 15.5, 3.1, e.plot.s * HALF, 0xffffff, 0.);
    e.block(Mat::BASE, -16., 14., -17., -0.15, 0., 8.3, 0x2b3f4e);
    e.glazing(-16., 14., 0., 0.3, 8.3, 2., 1.35, BLUE);
    e.block(Mat::BASE, -34., -16., -17., -5., 0., 8.3, stone);
    e.joints(-34., -16., -5., 0., 8.3, 2.6, 1.3, line);
    for h in [3.4, 6.2] {
        e.block(Mat::BASE, -33., -16., -5., -3.4, h, h + 0.25, 0xd8d3c8);
        for u in js::upto(-32.4, -16., 1.1) {
            e.block(Mat::BASE, u - 0.16, u + 0.16, -3.7, -3.45, h + 0.25, h + 1.3, 0xe2ded4);
        }
    }
    e.block(Mat::PAINT, -38., 15., -17., 2.4, 8.3, 9.7, orange);
    e.joints(-38., 15., 2.4, 8.3, 9.7, 3., 2., 0xb55420);
    for u in [-37., -27.] {
        e.block(Mat::PAINT, u - 1., u + 1., -4.5, 2.2, 0., 8.3, orange);
    }
    e.block(Mat::BASE, -46., -38., -17., -1., 0., 4.9, 0x7d7f7e);
    e.block(Mat::PAINT, -46.3, -38., -17., -0.5, 4.9, 5.7, orange);
    // Porch over the doors.
    e.block(Mat::BASE, -2.4, 8.4, -0.1, 0.1, 0., 3.7, DARK);
    e.glazing(-2.4, 8.4, 0.12, 0., 3.6, 1.55, 2.6, 0x496b70);
    e.block(Mat::PAINT, -4., 10., -0.1, 4.6, 3.7, 4.8, orange);
    for u in [-2.6, 8.6] {
        b.pole(Mat::BASE, e.d(u), e.x(3.6), ground + 1.85, 0.42, 3.7, 0xdfe1df);
    }
    e.gate(labels, "1", 3., 4.7, 4.25, 7.4);
    e.shelter(-10., 2., 6.5, 12., 4.2, 0xb9b6ab, 0xaaa89f, Mat::PAINT);
    // Pale metal cube standing on a corner on a white mound (19315 and 23693).
    let (d, x) = (e.d(19.), e.x(11.));
    let foot = js::max(ground, street(b, d, x) + 0.25);
    b.pole(Mat::BASE, d, x, foot + 0.1, 3.2, 0.7, 0xd8d8d3);
    b.pole(Mat::BASE, d, x, foot + 0.6, 2., 0.5, 0xe2e2dd);
    b.box_r(Mat::PAINT, d, x, foot + 3.05, 2.6, 2.6, 2.6, 0xc6cacb, 0., 0.6155, PI / 4.);
}

/// Sejongdaewangneung: a dark roof tilted over brown cladding, carried by V
/// posts on the left, a red portal, and a lower striped wing (19316, 19317,
/// 19793, 19794 and 34520).
fn sejong(e: &Site, labels: &Signs) {
    let (clay, line, red, roof) = (0xa8522f, 0x7d3a20, 0xb93a25, 0x494e56);
    e.block(Mat::BASE, -22., 8., -16., 0., 0., 6., clay);
    e.joints(-22., -8.4, 0., 0., 6., 2.4, 0.75, line);
    e.block(Mat::BASE, -20., 7.6, -15., -1.4, 6., 7.4, 0x6b3b2a);
    // Glazed tiles with relief letters: only their colours are repeated.
    let tile = [0xc97a2f, 0xa9472a, 0xd9953c, 0xb8562f];
    for i in 0..11 {
        for j in 0..5 {
            let (u, h) = (-8.4 + i as f64 * 0.74, 2.6 + j as f64 * 0.68);
            let face = [[u, 0.03, h], [u + 0.71, 0.03, h], [u + 0.71, 0.03, h + 0.65], [u, 0.03, h + 0.65]];
            e.quad(Mat::BASE, face, tile[(i * 7 + j * 5 + i * j) % 4], 1.);
        }
    }
    e.glazing(-8.4, -0.3, 0.03, 0., 2.55, 1.6, 2.55, 0x39536b);
    e.glazing(-0.2, 8., 0.03, 0., 7.2, 1.64, 1.4, BLUE);
    let top = |u: f64| 7.35 + (9. - u) * 0.032;
    let (left, right, front, back) = (-37., 9.6, 5.4, -17.);
    for (o, c) in [(0., 0x857f78), (0.62, roof)] {
        let plate = [[left, back, top(left) + o], [right, back, top(right) + o], [right, front, top(right) + o], [left, front, top(left) + o]];
        e.quad(Mat::BASE, plate, c, 1.6);
    }
    for [u, v, w, q] in [[left, front, right, front], [right, front, right, back], [right, back, left, back], [left, back, left, front]] {
        e.quad(Mat::PAINT, [[u, v, top(u)], [w, q, top(w)], [w, q, top(w) + 0.62], [u, v, top(u) + 0.62]], roof, 1.);
    }
    for v in [2.6, -8.] {
        for o in [-1., 1.] {
            e.rod(Mat::PAINT, [-33., v, 0.], [-33. + o * 1.9, v + o * 0.5, top(-33.)], 0.24, 0xd9dbd9);
        }
    }
    for u in [-22.5, -12.] {
        e.rod(Mat::PAINT, [u, 2.8, 0.], [u, 2.8, top(u)], 0.2, 0xd9dbd9);
    }
    e.roof_sign(labels.exterior, -9., -2., 8., 10.5, 0.);
    e.roof_sign(labels.exterior, -16., -8., 8.2, 10.5, -1.);
    // Portal.
    e.block(Mat::PAINT, 2.2, 11.4, -1., 1.3, 0., 4.3, red);
    e.block(Mat::BASE, 3.3, 10.3, 1.2, 1.33, 0., 3., DARK);
    e.glazing(3.3, 10.3, 1.35, 0., 3., 1.4, 2.4, 0x4a6670);
    e.gate(labels, "1", 6.8, 1.4, 3.65, 7.);
    e.block(Mat::BASE, 11.4, 29., -16., 0., 0., 5.5, clay);
    e.joints(11.4, 18.5, 0., 0., 5.5, 2.4, 0.75, line);
    for i in js::range(0., 5.) {
        let u = 18.6 + i * 2.05;
        e.block(Mat::STEEL, u, u + 1., -0.05, 0.04, 0.5, 5., BLUE);
        e.block(Mat::PAINT, u + 1., u + 2.05, -0.05, 0.05, 0.1, 5.4, if i % 2. != 0. { red } else { 0x8a3221 });
    }
    e.block(Mat::BASE, 11.2, 29.2, -16.2, 0.2, 5.5, 5.8, roof);
    e.shelter(3.5, 10.5, 2.6, 15., 4.5, 0xe4e6e4, 0x9fc0c0, Mat::GLASS);
}

/// Yeoju: a tapering drum banded in glass and white metal, with a brown wing
/// on each side and a pale upper storey on the right (18850, 19797, 19800,
/// 19802 and 20550).
fn yeoju(e: &Site, labels: &Signs) {
    let b = e.b;
    let (brown, line, pale, grey, red) = (0x6e473c, 0x4f3129, 0xc3c8cb, 0x6f747a, 0xa6342c);
    for [u, w, h] in [[-9., 44., 4.8], [-44., -27., 5.2]] {
        e.block(Mat::BASE, u, w, -17., 0., 0., h, brown);
        e.joints(u, w, 0., 0., h, 2.6, 0.65, line);
        e.block(Mat::BASE, u - 0.1, w + 0.1, -17.1, 0.1, h, h + 0.22, 0x5a3a31);
    }
    for u in js::upto(1., 43., 6.2) {
        e.glazing(u, u + 1.6, 0.03, 1.7, 3.2, 0.8, 1.5, 0x40525c);
    }
    for u in [-41., -37.5] {
        e.glazing(u, u + 1.5, 0.03, 1.7, 3.1, 0.75, 1.4, 0x40525c);
    }
    // Upper storeys are set back behind a railing.
    e.block(Mat::BASE, -14., 43., -17., -4.2, 4.8, 8.5, pale);
    e.joints(-14., 43., -4.2, 4.8, 8.5, 2.8, 1.25, 0x9fa6aa);
    e.block(Mat::BASE, -14.2, 43.2, -17.2, -3.9, 8.5, 9.4, grey);
    for u in js::upto(-10., 42., 5.2) {
        e.glazing(u, u + 1.3, -4.17, 6., 7.4, 0.65, 1.4, 0x40525c);
    }
    e.block(Mat::PAINT, -9., 44., -0.4, -0.34, 5.95, 6.01, 0xb9bdbf);
    for u in js::through(-9., 44., 2.65) {
        e.block(Mat::PAINT, u - 0.03, u + 0.03, -0.4, -0.34, 5., 6., 0xb9bdbf);
    }
    e.block(Mat::BASE, -40., -27., -15., -1.6, 5.2, 7.8, 0x9b9a99);
    e.joints(-40., -27., -1.6, 5.2, 7.8, 1.9, 1.3, 0x7e7d7c);
    e.block(Mat::BASE, -34., -30., -1.6, -1.55, 5.8, 7.4, DARK);
    // Drum.
    let (cu, cv, n) = (-19., -3.6, 28);
    #[rustfmt::skip]
    let bands = [
        (0., 0xb9c2c8), (0.7, 0x2f6276), (2.6, 0xc5ccd0), (5., 0x2f6276),
        (7.3, 0xc5ccd0), (9.4, 0x23485a), (10.5, 0x8b9297), (11., 0x8b9297),
    ];
    let radius = |h: f64| 9.6 - h * 0.19;
    let rings = bands.map(|(h, _)| -> Vec<_> {
        let at = |i| {
            let t = i as f64 / n as f64 * 2. * PI;
            e.p(cu + js::sin(t) * radius(h), cv + js::cos(t) * radius(h), h)
        };
        (0..n).map(at).collect()
    });
    shell(b, &rings, |j, _| bands[j].1, Mat::STEEL);
    let crown = e.p(cu, cv, 11.1);
    for i in 0..n {
        b.quad(Mat::BASE, rings[7][i], rings[7][(i + 1) % n], crown, crown, 0x8d9396, 1.);
        b.rod(Mat::PAINT, rings[0][i], rings[7][i], 0.05, MULLION, 0.);
    }
    // Red porch between the drum and the right wing, and the way in on the left.
    e.block(Mat::BASE, -10.5, -3.4, -0.1, 0.2, 0., 3.2, DARK);
    e.glazing(-10.5, -3.4, 0.22, 0., 3.2, 1.4, 2.4, 0x4a6670);
    e.block(Mat::PAINT, -11., -2.6, -0.1, 3.6, 3.3, 3.9, red);
    e.gate(labels, "1", -6.8, 3.7, 3.6, 6.4);
    e.block(Mat::BASE, -34.6, -29., -0.1, 0.1, 0., 3., DARK);
    e.glazing(-34.6, -29., 0.12, 0., 3., 1.4, 2.4, 0x4a6670);
    e.gate(labels, "2", -31.8, 0.2, 3.6, 6.);
    e.block(Mat::PAINT, -28.6, -28., 0.1, 0.7, 0., 5.2, red);
    e.roof_sign(labels.exterior, 35., -6., 9.2, 9.5, 0.);
    e.roof_sign(labels.exterior, 42., -11., 9.2, 9.5, 1.);
    e.shelter(-10., 8., 9., 13., 3.8, 0xc4c8c9, 0x8d9396, Mat::PAINT);
}

/// Samdong below its vault: name on a white band, ochre panels with stray
/// orange ones, a green lift tower and square piers (19307, 19308, 19762 and
/// 25456). The tower follows map outline 627904279.
pub fn samdong_hall(b: &Batch, st: &Platform, m: f64, r: f64, labels: &Signs, open: Openings) {
    let dir = b.course.dir;
    let (silver, ochre, green, pier) = (0xb9bec0, 0xcfac82, 0x4d8279, 0xb4b7b5);
    around_wells(b, open.wells, open.access, Mat::CEMENT, st.d, m, -4.1, 2. * r, 6.56, 80., 0xabaaa2, open.room);
    for s in [-1., 1.] {
        let e = &Site { b, plot: Plot { d: st.d, front: m + dir * s * r, s: s * dir, ground: -6.31, length: 80. }, open };
        e.block(Mat::BASE, -40., 40., 0., 0.25, 5.75, 7.45, 0xdfe1de);
        e.joints(-40., 40., 0.25, 5.75, 7.45, 3.2, 0.85, 0xb0b4b3);
        e.block(Mat::BASE, -40., 40., 0., 0.2, 2.95, 5.75, ochre);
        e.joints(-40., 40., 0.2, 2.95, 5.75, 3.2, 0.47, 0xb59670);
        for i in js::range(0., 15.) {
            let u = -37. + (i * 23. % 74.);
            let h = 3.42 + (i * 3. % 5.) * 0.47;
            if js::abs(u + 3. * s) > 4. {
                e.block(Mat::BASE, u, u + 1.55, 0.2, 0.215, h, h + 0.45, 0xdf8238);
            }
        }
        for h in [2.95, 7.45, 11.15] {
            e.block(Mat::BASE, -40.2, 40.2, 0., 0.42, h - 0.08, h + 0.08, 0xd5d8d5);
        }
        for i in js::upto(-10., 10., 4.) {
            for k in [-1., 1.] {
                e.rod(Mat::PAINT, [i * 4. + 8., 0.3, 7.6], [i * 4. + 8. + k * 4., 0.3, 11.1], 0.24, green);
            }
        }
        // Tower of green glass, standing clear of the wall.
        let t = -3. * s;
        e.block(Mat::STEEL, t - 1.85, t + 1.85, 0.1, 2.25, 0., 11.9, 0x3f8478);
        for k in [-1., 1.] {
            e.block(Mat::PAINT, t + k * 1.85 - 0.07, t + k * 1.85 + 0.07, 0.1, 2.3, 0., 12., 0x2f6a60);
        }
        for h in js::upto(1.2, 11.9, 1.2) {
            e.block(Mat::PAINT, t - 1.88, t + 1.88, 2.2, 2.31, h, h + 0.07, 0x2f6a60);
        }
        b.face(labels.exterior, e.d(20.), e.x(0.32), 0.3, 9.2, 1.84, s * dir * HALF, 0xffffff, 0.);
        // Doors between green panels, below a canopy of glass on white posts.
        e.block(Mat::BASE, -24., -8., -0.1, 0.22, 0., 2.95, silver);
        e.glazing(-22., -10., 0.26, 0., 2.9, 1.5, 1.45, 0x3f6f66);
        for u in [-22., -16., -10.] {
            e.block(Mat::BASE, u - 0.7, u + 0.7, 0.1, 0.4, 0., 2.95, 0x5fa08b);
        }
        e.gate(labels, if s > 0. { "1" } else { "2" }, -16., 0.46, 2.55, 6.);
        e.shelter(-21., -11., 2.6, 8.6, 3.4, 0xe6e8e6, 0x9ac1b7, Mat::GLASS);
        for [u, w] in [[-40., -24.], [8., 40.]] {
            e.block(Mat::BASE, u, w, -0.1, 0.05, 0., 2.95, 0x454b4c);
            for q in js::upto(u + 1., w, 5.) {
                e.block(Mat::BASE, q - 0.5, q + 0.5, 0., 0.5, 0., 2.95, pier);
            }
        }
        if s > 0. {
            pylon(b, labels.pylon, e.d(47.), e.x(11.), PYLON);
        }
        e.block(Mat::BASE, -8., 8., -0.1, 0.2, 0., 2.95, silver);
        e.joints(-8., 8., 0.2, 0., 2.95, 2., 0.74, 0x959b9e);
    }
}

/// Gyeonggi Gwangju: a deep white eave on four thick columns that branch out,
/// over a stone wall with arched windows and an open gallery (19309, 19310,
/// 19694, 25277, 31525 and 37293).
pub fn gwangju_hall(b: &Batch, st: &Platform, mid: f64, r: f64, labels: &Signs, open: Openings) {
    let s = b.course.dir;
    let e = &Site { b, plot: Plot { d: st.d, front: mid + s * r, s, ground: -6.31, length: 72. }, open };
    let ground = e.plot.ground;
    let (stone, white, teal) = (0xcac6ba, 0xe4e5e1, 0x3f7f7b);
    around_wells(b, open.wells, open.access, Mat::CEMENT, st.d, mid, -4.17, 2. * r, 6.4, 71.83, 0xb8b2a1, open.room);
    e.block(Mat::BASE, -36., 36., -0.1, 0.2, 0., 6.3, stone);
    e.joints(-36., 36., 0.2, 0., 6.3, 2.4, 0.9, 0xa9a598);
    // Louvres, then the glazed parapet of the gallery.
    for i in js::range(0., 4.) {
        e.block(Mat::PAINT, -36., 36., 0.18, 0.34, 6. + i * 0.24, 6.12 + i * 0.24, 0x9aa0a0);
    }
    e.block(Mat::STEEL, -36., 36., 0.1, 0.2, 7., 8.1, teal);
    for i in js::range_to(0., 24.) {
        e.block(Mat::PAINT, -36. + i * 3. - 0.04, -36. + i * 3. + 0.04, 0.16, 0.28, 7., 8.2, 0xb9c0bf);
    }
    // Half-round windows.
    for u in [-31., 9., 27.] {
        let n = 8.;
        let wide = if u < 0. { 3.6 } else { 5.2 };
        let at = |i: f64| [u - js::cos(i / n * PI) * wide, 0.24, js::sin(i / n * PI) * wide * 0.86];
        for i in js::range(0., n) {
            e.quad(Mat::STEEL, [[u, 0.24, 0.], at(i), at(i + 1.), [u, 0.24, 0.]], 0x3d6664, 1.);
            e.rod(Mat::PAINT, at(i), at(i + 1.), 0.09, white);
        }
        for i in js::range(1., n) {
            e.rod(Mat::PAINT, [u - js::cos(i / n * PI) * wide, 0.27, 0.], at(i), 0.045, 0xc9d0ce);
        }
        for h in [1.4, 2.8] {
            e.rod(Mat::PAINT, [u - wide * 0.93, 0.27, h], [u + wide * 0.93, 0.27, h], 0.045, 0xc9d0ce);
        }
    }
    // Rounded porch with a leaning strip of glass above it.
    e.block(Mat::BASE, -24., -7., 0.1, 0.24, 0., 4.6, 0x283234);
    e.glazing(-23., -8., 0.3, 0., 3.1, 1.5, 2.5, 0x466b69);
    let bow = |q: f64| 1. + 2.6 * (1. - js::pow((q + 15.5) / 8.5, 2.));
    for i in js::range(0., 10.) {
        let u = -24. + i * 1.7;
        let w = u + 1.7;
        e.quad(Mat::BASE, [[u, 0., 3.2], [w, 0., 3.2], [w, bow(w), 3.2], [u, bow(u), 3.2]], 0xcfd1cd, 1.);
        e.quad(Mat::BASE, [[u, bow(u), 3.2], [w, bow(w), 3.2], [w, bow(w), 4.], [u, bow(u), 4.]], white, 1.);
        e.quad(Mat::BASE, [[u, bow(u), 4.], [w, bow(w), 4.], [w, 0.2, 4.1], [u, 0.2, 4.1]], 0xd5d7d3, 1.);
        e.quad(Mat::STEEL, [[u, 0.9, 4.1], [w, 0.9, 4.1], [w, 0.3, 5.3], [u, 0.3, 5.3]], 0x7fa39e, 1.);
        e.rod(Mat::PAINT, [u, 0.95, 4.1], [u, 0.35, 5.3], 0.05, white);
    }
    e.gate(labels, "1", -15.5, 0.5, 2.75, 6.4);
    for u in [-27., -9., 9., 27.] {
        b.pole(Mat::BASE, e.d(u), e.x(4.4), ground + 3.35, 0.74, 6.7, white);
        for h in [1.4, 2.8, 4.2, 5.6] {
            b.pole(Mat::BASE, e.d(u), e.x(4.4), ground + h, 0.75, 0.04, 0xb5b7b3);
        }
        for k in [-1., 1.] {
            for o in [7.4, 3.] {
                e.rod(Mat::PAINT, [u + k * 0.3, 4.4, 6.6], [u + k * o, 4.4 + if o > 5. { -1.6 } else { 3.1 }, 12.], 0.17, white);
            }
        }
        for k in [-1., 1.] {
            e.rod(Mat::PAINT, [u + k * 0.3, 4.4, 6.6], [u + k * 4.6, 1., 11.9], 0.14, white);
        }
    }
    e.block(Mat::BASE, -34.5, 34.5, -0.4, 8.3, 11.95, 12.45, 0xc3c7c6);
    e.block(Mat::BASE, -34.6, 34.6, 8.2, 8.5, 11.9, 12.75, white);
    // White slats with blue letters hang from the eave on the right.
    for i in js::range(0., 9.) {
        e.block(Mat::PAINT, 5., 18., 8.55, 8.62, 8.6 + i * 0.36, 8.78 + i * 0.36, 0xe8eae8);
    }
    for u in [5., 11.5, 18.] {
        e.block(Mat::PAINT, u - 0.06, u + 0.06, 8.45, 8.56, 8.5, 12., 0xc9cdcb);
    }
    b.face(labels.exterior, e.d(11.5), e.x(8.66), ground + 10.1, 12.6, 2.52, s * HALF, 0xffffff, 0.);
    pylon(b, labels.pylon, e.d(46.), e.x(13.), PYLON);
}
/// Height of the name pylons in the forecourts.
const PYLON: f64 = 8.2;

/// The pavement before the hall: from and to along the line, then across it.
pub fn hall_paving(plot: &Plot) -> [f64; 4] {
    let half = plot.length / 2.;
    [plot.d - half, plot.d + half, plot.front + plot.s * 0.3, plot.front + plot.s * 16.]
}
pub fn has_street_hall(code: &str) -> bool {
    matches!(code, "K417" | "K418" | "K419" | "K420")
}
pub fn street_hall(b: &Batch, code: &str, plot: Plot, labels: &Signs, open: Openings) {
    let e = &Site { b, plot, open };
    match code {
        "K417" => icheon(e, labels),
        "K418" => bubal(e, labels),
        "K419" => sejong(e, labels),
        _ => yeoju(e, labels),
    }
    let kind = if code == "K419" { &SLAB } else { &BRICK };
    let [a, z, u, v] = hall_paving(&plot);
    pave(b, a, z, u, v, kind);
    pylon(b, labels.pylon, e.d(if code == "K418" { -44. } else { 44. }), e.x(20.), PYLON);
    super::kh_survey::square(b, code, plot);
}
