//! `src/scene/stations/ui-atrium.ts`.
use super::ui::ui_bench;
use crate::course::{Course, Platform};
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::scene::concourse::{Flight, Hall, Open};
use crate::scene::geometry::{Batch, HALF, P, WHITE};

/// Samyang to Jeongneung and Sinseol-dong on the Ui line. Two flights rise along the
/// wall towards each other and meet on a landing. From there a short flight
/// crosses the platform to the ticket hall over the tracks, and the ceiling is
/// left out above all of it (photographs 7184, 7188, 7205, 7213, 21429 and
/// 21430). Steps are counted on 21429 and 7213, other sizes are estimates.
/// Jeongneung (20564, 35462) and Sinseol-dong (30509, 32787) are built alike.
pub fn ui_atrium(c: &Course, st: &Platform) -> bool {
    c.line.code == "Kl" && matches!(&*st.stop.code, "S115" | "S116" | "S117" | "S118" | "S119" | "S122")
}

const RISER: f64 = 0.157;
const TREAD: f64 = 0.292;
const LOWER: f64 = 17.;
const CROSS: f64 = 10.;
const WIDTH: f64 = 2.;
const INNER: f64 = WIDTH + 0.06;
const REST: f64 = 2.1;
/// From the wall to the edge of the hall, where the short flight ends.
pub const REACH: f64 = INNER + CROSS * TREAD;
/// Foot of the first flight, middle of the landing and foot of the second.
fn plan(st: &Platform) -> [f64; 3] {
    let foot = st.d - 15.5;
    let middle = foot - TREAD / 2. + LOWER * TREAD + REST / 2.;
    [foot, middle, 2. * middle - foot]
}
pub fn plan_atrium(st: &Platform, f: f64, ceiling: f64, left: f64, right: f64) -> Hall {
    let [foot, middle, far] = plan(st);
    let end = far + 1.2;
    let mid = (left + right) / 2.;
    let off = js::min(4.1, (right - left) * 0.24);
    let gate = end + 8.6;
    let flight = |x| Flight { d: foot, x, width: WIDTH, low: LOWER, count: LOWER + CROSS };
    Hall {
        y: f + (LOWER + CROSS) * RISER,
        a: foot - 6.2,
        gate,
        z: gate + 17.5,
        left,
        right,
        flights: [left + 0.06 + WIDTH / 2., right - 0.06 - WIDTH / 2.].map(flight).to_vec(),
        well: [foot - 1.2, end],
        mouths: [mid - off, mid + off],
        open: Some(Open { reach: REACH, middle, under: ceiling }),
        ..Hall::default()
    }
}

const STONE: u32 = 0x9f9e9b;
const LIP: u32 = 0xb7b6b2;
const PALE: u32 = 0xe4e5e1;
const MINT: u32 = 0xd9ebe4;
const EDGE: u32 = 0x8fc4ae;
const STEEL: u32 = 0xd3d6d7;
/// Clear glass between posts under a round rail, from one place (d, x, h) to
/// another.
fn pane(b: &Batch, p: [f64; 3], q: [f64; 3]) {
    let at = |t: f64, h: f64| b.coord(p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, p[2] + (q[2] - p[2]) * t + h);
    b.quad(Mat::GLASS, at(0., 0.06), at(0., 0.95), at(1., 0.95), at(1., 0.06), MINT, 1.);
    b.rod(Mat::PAINT, at(0., 0.96), at(1., 0.96), 0.013, EDGE, 0.);
    b.rod(Mat::STEEL, at(0., 1.05), at(1., 1.05), 0.024, STEEL, 0.);
    let n = js::max(1., js::round(js::hypot(&[q[0] - p[0], q[1] - p[1]]) / 1.2));
    for i in js::range_to(0., n) {
        b.rod(Mat::STEEL, at(i / n, -0.04), at(i / n, 1.04), 0.018, 0xb9bebf, 0.);
    }
}

/// Stairs, landing and the edge of the hall. They stand at any distance.
pub fn atrium_stairs(b: &Batch, st: &Platform, hall: &Hall, f: f64, y: f64) {
    let [foot, middle, far] = plan(st);
    let &Hall { y: floor, left, right, well: [w0, w1], .. } = hall;
    let half = REST / 2.;
    let rest = f + LOWER * RISER;
    let bumps = |u: f64, v: f64, l: f64, r: f64, h: f64| b.sweep(Mat::BUMPS, u, v, &[P(l, h), P(r, h)], 0xf4e2b4, 0.3, 2.);
    for (wall, s) in [(left, 1.), (right, -1.)] {
        let x = wall + s * (0.06 + WIDTH / 2.);
        let out = wall + s * INNER;
        let rim = wall + s * REACH;
        for (d, dir) in [(foot, 1.), (far, -1.)] {
            let at = |j: f64| d + dir * j * TREAD;
            let top = at(LOWER - 0.5);
            for j in js::range(0., LOWER) {
                let h = (j + 1.) * RISER;
                let t = js::min(h, 0.34);
                b.box_(Mat::BASE, at(j), x, f + h - t / 2., WIDTH, t, TREAD + 0.002, STONE);
                b.box_(Mat::BASE, at(j) - dir * 0.13, x, f + h - 0.012, WIDTH + 0.004, 0.03, 0.05, LIP);
            }
            // Soffit and white stringer. The space below is open to the platform.
            let line = |d: f64| f + js::max(0., ((d - at(-0.5)) * dir) / TREAD * RISER);
            let near = at(1.6);
            let edge = wall + s * 0.02;
            let under = line(top) - 0.34;
            b.quad(Mat::BASE, b.coord(near, edge, f), b.coord(near, out, f), b.coord(top, out, under), b.coord(top, edge, under), 0xc9cac8, 1.);
            let side = |d: f64, h: f64| b.coord(d, out + s * 0.004, h);
            b.quad(Mat::BASE, side(at(-0.5), f), side(near, f), side(top, line(top) - 0.36), side(top, line(top) + 0.06), PALE, 1.);
            // Milky mint glass hides the steps up to knee height (7206, 7211, 7212).
            let milk = |d: f64, h: f64| b.coord(d, out + s * 0.009, h);
            b.quad(Mat::PAINT, milk(at(-0.5), f + 0.04), milk(top, line(top) - 0.02), milk(top, line(top) + 0.5), milk(at(-0.5), f + 0.5), 0x9fd2c2, 1.);
            pane(b, [at(-0.3), out, f + RISER], [top, out, rest]);
            // Bent rails keep heads out of the low space below (7197, 7211).
            for j in [8.2, 12.3] {
                let (u, v) = (at(j), at(j + 3.6));
                let bend = [(u, 0.), (u, 0.74), (u + (v - u) * 0.1, 0.84), (v - (v - u) * 0.1, 0.84), (v, 0.74), (v, 0.)];
                for i in 1..bend.len() {
                    let [p, q] = [bend[i - 1], bend[i]].map(|(d, h)| b.coord(d, out - s * 0.06, f + h));
                    b.rod(Mat::STEEL, p, q, 0.03, STEEL, 0.);
                }
            }
            for q in [out - s * 0.1, wall + s * 0.1] {
                b.rod(Mat::STEEL, b.coord(at(-0.9), q, f + 0.86), b.coord(top, q, rest + 0.86), 0.022, STEEL, 0.);
            }
            let (u, v) = (at(-3.2), at(-1.2));
            bumps(js::min(u, v), js::max(u, v), x - WIDTH / 2., x + WIDTH / 2., f + 0.017);
            let post = at(-1.5);
            let exit = mat("ui-exit");
            b.box_(Mat::BASE, post, out, f + 0.95, 0.17, 1.9, 0.17, 0x33363a);
            b.face(exit, post - 0.088, out, f + 1.3, 0.165, 0.8, 0., WHITE, 0.);
            b.face(exit, post + 0.088, out, f + 1.3, 0.165, 0.8, PI, WHITE, 0.);
            b.face(exit, post, out + s * 0.088, f + 1.3, 0.165, 0.8, s * HALF, WHITE, 0.);
            b.face(mat("ui-way"), at(-5.), wall + s * 0.02, f + 1.45, 0.82, 2.5, s * HALF, WHITE, 0.);
        }
        // Benches with steel arms under the landing (7205, 7209).
        for o in [-1., 1.] {
            ui_bench(b, middle + o * 1.05, out - s * 0.45, f, 0xa5673f);
        }
        b.box_(Mat::BASE, middle, (wall + out) / 2., rest - 0.17, INNER, 0.34, REST, STONE);
        // The order of the profile decides which way the sheet faces.
        let line = [P(out - s * 0.45, rest + 0.012), P(out - s * 0.05, rest + 0.012)];
        b.sweep(Mat::BUMPS, middle - half + 0.05, middle + half - 0.05, &line, 0xf4e2b4, 0.3, 2.);
        let up = |j: f64| out + s * (j + 0.5) * TREAD;
        for j in js::range(0., CROSS) {
            let top = rest + (j + 1.) * RISER;
            b.box_(Mat::BASE, middle, up(j), top - 0.17, TREAD + 0.002, 0.34, REST - 0.1, STONE);
            b.box_(Mat::BASE, middle, up(j) - s * 0.13, top - 0.012, 0.05, 0.03, REST - 0.09, LIP);
        }
        for o in [-1., 1.] {
            let d = middle + o * (half - 0.04);
            let p = |x: f64, h: f64| b.coord(d + o * 0.01, x, h);
            b.quad(Mat::BASE, p(out, rest + 0.04), p(rim, floor + 0.04), p(rim, floor - 0.36), p(out, rest - 0.36), PALE, 1.);
            pane(b, [d, out, rest + RISER], [d, rim, floor]);
            b.rod(Mat::STEEL, b.coord(d - o * 0.1, out, rest + 0.86), b.coord(d - o * 0.1, rim, floor + 0.86), 0.022, STEEL, 0.);
        }
        let (u, v) = (middle - half, middle + half);
        let p = |d: f64, x: f64, h: f64| b.coord(d, x, h - 0.34);
        b.quad(Mat::BASE, p(u, out, rest), p(v, out, rest), p(v, rim, floor), p(u, rim, floor), 0xc9cac8, 1.);
        // White band round the opening between the ceiling below and the hall.
        let band = (floor + y) / 2.;
        let tall = floor - y + 0.02;
        for [u, v] in [[w0, u], [v, w1]] {
            b.box_(Mat::BASE, (u + v) / 2., rim + s * 0.05, band, 0.1, tall, v - u, PALE);
        }
        b.box_(Mat::BASE, middle, rim + s * 0.05, (y + floor - 0.36) / 2., 0.1, floor - 0.36 - y, REST, PALE);
        // The row of tubes beside the doors goes on under the edge of the hall.
        let tray = [P(rim + s * 0.16, y - 0.02), P(rim + s * 0.16, y - 0.12), P(rim + s * 0.6, y - 0.12), P(rim + s * 0.6, y - 0.02)];
        b.sweep(Mat::STEEL, w0, w1, &tray, 0x9a9fa1, 1., 3.2);
        b.sweep(Mat::LAMP, w0, w1, &[P(rim + s * 0.24, y - 0.125), P(rim + s * 0.52, y - 0.125)], 0xe4eeff, 1., 3.2);
        for d in [w0, w1] {
            b.box_(Mat::BASE, d, (wall + rim) / 2., band, REACH, tall, 0.1, PALE);
        }
        pane(b, [w0, rim, floor], [u, rim, floor]);
        pane(b, [v, rim, floor], [w1, rim, floor]);
        for d in [w0, w1] {
            pane(b, [d, wall + s * 0.05, floor], [d, rim, floor]);
        }
    }
}
