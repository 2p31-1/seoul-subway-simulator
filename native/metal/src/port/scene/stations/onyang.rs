//! `src/scene/stations/onyang.ts`.
use crate::scene::open_concrete;
use super::gyeongin::timber_seat;
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::{Batch, P};
use crate::scene::platform_finish::OPEN_PAVING;

// Onyangoncheon has four platforms. Line 1 stops between the inner two. The
// outer two, for the Janghang line, lie against the glazed walls (#37330,
// #33419). Their width is an estimate, the height is that of Korean low
// platforms.
pub const ONYANG_WIDTH: f64 = 5.6;
const HEIGHT: f64 = 0.5;
pub fn onyang_sides(b: &Batch, a: f64, z: f64, left: f64, right: f64) {
    let (s0, s1) = (a + 6., z - 6.);
    for s in [-1., 1.] {
        let wall = if s < 0. { left } else { right };
        let rim = wall - s * ONYANG_WIDTH;
        let m = (wall + rim) / 2.;
        // Sections run from left to right, so that they face upwards.
        let line = |p: f64, q: f64, y: f64| if s < 0. { [P(p, y), P(q, y)] } else { [P(q, y), P(p, y)] };
        let mut edge = [P(wall, HEIGHT - 0.02), P(rim, HEIGHT - 0.02), P(rim, -0.9)];
        if s > 0. {
            edge.reverse();
        }
        b.sweep(Mat::CEMENT, s0, s1, &edge, 0x9a958b, 2., 3.2);
        b.sweep(OPEN_PAVING, s0, s1, &line(wall, rim, HEIGHT), 0x9b9791, 2.1, 3.2);
        b.sweep(Mat::PAINT, s0, s1, &line(rim + s * 0.1, rim + s * 0.02, HEIGHT + 0.014), 0xe2ded2, 1., 3.2);
        b.sweep(open_concrete::tactile(b, Mat::BUMPS, true), s0, s1, &line(rim + s * 1.1, rim + s * 0.8, HEIGHT + 0.0105), 0xffffff, 0.6, 3.2);
        for d in [s0, s1] {
            b.box_(Mat::CEMENT, d, m, HEIGHT / 2. - 0.45, ONYANG_WIDTH, HEIGHT + 0.9, 0.16, 0x8b8781);
        }
        let n = js::floor((s1 - s0) / 24.);
        for i in js::range(0., n) {
            timber_seat(b, s0 + (i + 0.5) * (s1 - s0) / n, wall - s * 1., HEIGHT, 0x9a6a3e);
        }
        // Glazed waiting room with a blue head (#37330).
        let (d, w) = ((a + z) / 2. + 34., 2.3);
        let (x, top) = (wall - s * (w / 2. + 0.35), HEIGHT + 2.5);
        let (front, mid) = (x - s * w / 2., (HEIGHT + top) / 2.);
        for o in [-1., 1.] {
            b.box_(Mat::GLASS, d + o * 3.4, x, mid, w, 2.5, 0.05, 0x4f9c93);
            b.box_(Mat::STEEL, d + o * 3.4, front, mid, 0.1, 2.5, 0.1, 0x9aa3a6);
        }
        b.box_(Mat::GLASS, d, front, mid, 0.05, 2.5, 6.8, 0x4f9c93);
        for o in [-1.1, 1.1] {
            b.box_(Mat::STEEL, d + o, front, mid, 0.09, 2.5, 0.08, 0x9aa3a6);
        }
        b.box_(Mat::PAINT, d, x, top + 0.22, w + 0.1, 0.44, 7., 0x24548f);
        b.face(Mat::SHADOW, d, x - s * 0.4, HEIGHT + 0.02, 2.6, 7.2, 0., 0xffffff, -PI / 2.);
    }
}
