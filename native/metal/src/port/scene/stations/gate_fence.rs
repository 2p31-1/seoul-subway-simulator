//! What closes the rest of a row of fare gates at Korail stations on Line 1,
//! the Gyeongui-Jungang and the Gyeongchun Line (31790, 31787, 31780, 32939,
//! 31329, 30987, 32188, 26629, 19385):
//! railings of thin upright bars under two round rails, and a steel emergency
//! gate with hoops above and below its frame and a lamp on its posts
//! (31245, 31358, 31881, 31239, 31249, 31613, 32196, 32922, 31230). Sizes are
//! estimates, taking 1.05 m for the height of the fare gates.
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::Batch;

const TUBE: u32 = 0xc3c8c9;
/// Width of the emergency gate with its posts.
pub const SWING: f64 = 1.5;

/// Where the emergency gate stands between `u` and `v`, next to the fare gates
/// at `near`, and what is left for the railing.
pub fn split([u, v]: [f64; 2], near: f64) -> (Option<f64>, [f64; 2]) {
    if v - u < SWING + 0.1 {
        (None, [u, v])
    } else if js::abs(near - u) < js::abs(near - v) {
        (Some(u), [u + SWING, v])
    } else {
        (Some(v - SWING), [u, v - SWING])
    }
}

/// Railing across the hall from `u` to `v` at the gates `g`, on the floor `y`.
pub fn railing(b: &Batch, g: f64, [u, v]: [f64; 2], y: f64) {
    if v - u < 0.35 {
        return;
    }
    const GAP: f64 = 0.125;
    let n = js::max(1., js::round((v - u) / 1.5));
    let l = (v - u) / n;
    for i in js::range(0., n) {
        let (p, q) = (u + i * l + 0.04, u + (i + 1.) * l - 0.04);
        for x in [p, q] {
            b.pole(Mat::STEEL, g, x, y + 0.53, 0.024, 1.06, TUBE);
            b.pole(Mat::STEEL, g, x, y + 0.012, 0.055, 0.024, TUBE);
        }
        for (h, r) in [(1.07, 0.024), (0.93, 0.016), (0.12, 0.016)] {
            b.rod(Mat::STEEL, b.coord(g, p, y + h), b.coord(g, q, y + h), r, TUBE, 0.);
        }
        let m = js::max(2., js::round((q - p) / GAP));
        for k in js::range(1., m) {
            b.pole(Mat::STEEL, g, p + (q - p) * k / m, y + 0.525, 0.008, 0.81, TUBE);
        }
    }
}

/// Emergency gate from `x` on, `SWING` wide.
pub fn swing(b: &Batch, g: f64, x: f64, y: f64) {
    const WIDE: f64 = 0.13;
    let end = x + SWING;
    // Both posts, the one beside the hinges lower. Red and green plates.
    for (at, h) in [(x + 0.09, 0.98), (end - 0.09, 1.1)] {
        b.box_(Mat::STEEL, g, at, y + h / 2., WIDE, h, 0.09, TUBE);
        for s in [-1., 1.] {
            b.box_(Mat::RUBBER, g + s * 0.049, at, y + h - 0.07, 0.1, 0.08, 0.01, 0x171b1c);
            b.box_(Mat::LIGHT, g + s * 0.056, at, y + h - 0.07, 0.07, 0.022, 0.006, 0x46e07a);
        }
    }
    for s in [-1., 1.] {
        b.box_(Mat::PAINT, g + s * 0.049, end - 0.09, y + 0.87, 0.1, 0.2, 0.01, 0xd8432f);
    }
    // The frame of flat bars: four long ones, cut and tied like a key pattern.
    let (l, r) = (x + 0.2, end - 0.19);
    let at = |t: f64| l + (r - l) * t;
    let bar = |p: f64, q: f64, h: f64| b.box_(Mat::STEEL, g, (at(p) + at(q)) / 2., y + h, at(q) - at(p), 0.036, 0.026, TUBE);
    let tie = |t: f64, low: f64, high: f64| b.box_(Mat::STEEL, g, at(t), y + (low + high) / 2., 0.036, high - low, 0.026, TUBE);
    const ROWS: [f64; 4] = [0.4, 0.53, 0.68, 0.8];
    bar(0., 1., ROWS[0]);
    bar(0., 1., ROWS[3]);
    bar(0., 0.62, ROWS[1]);
    bar(0.36, 1., ROWS[2]);
    for t in [0.018, 0.982] {
        tie(t, ROWS[0], ROWS[3]);
    }
    tie(0.36, ROWS[2], ROWS[3]);
    tie(0.62, ROWS[0], ROWS[1]);
    tie(0.8, ROWS[1], ROWS[2]);
    // A plate for the notice in the middle.
    b.box_(Mat::PAINT, g, at(0.5), y + 0.605, 0.34, 0.09, 0.03, 0xd9dcda);
    // Four hoops above and below.
    for k in 0..4 {
        let m = at(0.14 + 0.24 * f64::from(k));
        const HALF: f64 = 0.042;
        for (foot, up) in [(ROWS[3], 1.), (ROWS[0], -1.)] {
            let bend = foot + up * 0.12;
            let p = |i: f64| b.coord(g, m - js::cos(PI * i / 4.) * HALF, y + bend + up * js::sin(PI * i / 4.) * HALF);
            for s in [-1., 1.] {
                b.rod(Mat::STEEL, b.coord(g, m + s * HALF, y + foot), b.coord(g, m + s * HALF, y + bend), 0.009, TUBE, 0.);
            }
            for i in js::range(0., 4.) {
                b.rod(Mat::STEEL, p(i), p(i + 1.), 0.009, TUBE, 0.);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_emergency_gate_stands_next_to_the_fare_gates() {
        assert_eq!(split([2., 6.], 2.), (Some(2.), [2. + SWING, 6.]));
        assert_eq!(split([-6., -2.], -2.), (Some(-2. - SWING), [-6., -2. - SWING]));
        assert_eq!(split([2., 3.], 2.), (None, [2., 3.]));
    }
}
