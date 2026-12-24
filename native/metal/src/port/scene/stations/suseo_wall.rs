//! src/scene/stations/suseo-wall.ts
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, HALF, P, tint};
use crate::scene::platform_finish::Wall;

const PALE: u32 = 0xc5cade;
const SKY: u32 = 0x9cc2d8;
const BLUE: u32 = 0x5f9dc6;
const NAVY: u32 = 0x2c5d92;
/// Courses under the boards: height of the middle, width, colour.
const COURSES: [(f64, f64, u32); 4] = [(1.48, 0.18, PALE), (1.3, 0.18, SKY), (0.98, 0.18, BLUE), (0.62, 0.18, NAVY)];
/// Where the courses under a board end and the next set begins, to the right of it.
const TURN: f64 = 1.2;

/// Blue courses of Suseo. To the right of every board they end square, and two
/// quarter circles come down to the next set, one tile lower (photographs 945,
/// 3525 and 25888). Radii are estimates. `s` points from the wall to the tracks.
#[allow(clippy::too_many_arguments)]
pub fn suseo_bay(b: &Batch, d: f64, x: f64, s: f64, f: f64, a: f64, z: f64) {
    let out = x + s * 0.018;
    let run = |from: f64, to: f64, low: f64, high: f64, color: u32| {
        let p = d + s * from;
        let q = d + s * to;
        let lo = js::max(a, js::min(p, q));
        let hi = js::min(z, js::max(p, q));
        if hi - lo > 0.02 {
            b.sweep(Wall::Square.material(), lo, hi, &[P(out, f + low), P(out, f + high)], tint(color, 1.5), Wall::Square.pitch(), 3.2);
        }
    };
    for (h, wide, color) in COURSES {
        run(-8., TURN, h - wide / 2., h + wide / 2., color);
        run(TURN, 8., h - wide / 2. - 0.1, h + wide / 2. - 0.1, color);
    }
    let middle = 1.47;
    let end = d + s * (TURN + 1.1);
    if js::min(d, end) < a || js::max(d, end) > z {
        return;
    }
    for (r, color) in [(1.03, SKY), (0.67, BLUE)] {
        for i in js::range(0., 8.) {
            let p = |t: f64, q: f64| b.coord(d + s * (TURN + js::sin(t * HALF) * q), out, f + middle + js::cos(t * HALF) * q);
            let (t, v) = (i / 8., (i + 1.) / 8.);
            b.quad(Mat::PAINT, p(t, r - 0.17), p(v, r - 0.17), p(v, r), p(t, r), tint(color, 1.7), 1.);
        }
    }
}
