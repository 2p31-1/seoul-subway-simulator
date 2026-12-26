//! src/scene/stations/gonjiam.ts
//!
//! Gonjiam. Two long walls of green glass stand outside the loops, lowest over
//! the entrance, and end in cream fins with a yellow edge. A panelled beam and
//! a grid of pipes cross the four tracks at both ends (y1SC3C0GhiI 1311-1317
//! and 1377-1386 s, photographs 19312, 19773 and 25619). Lengths come from the
//! angle of view of the footage, scaled on the platform spacing.
use super::forecourt::{SLAB, pave, street as ground};
use crate::course::{Course, Platform};
use crate::geom::Vector3;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, HALF, P};
use crate::scene::way::{gap_at, siding_at};

const CREAM: u32 = 0xeae6d6;
const FRAME: u32 = 0xe6dfc6;
const YELLOW: u32 = 0xd3d33c;
const PANEL: u32 = 0xd6dbca;
const GLASS: u32 = 0x3f9c86;
const PILLAR: u32 = 0xe6e6df;
const STREET: f64 = -6.5;
const CROWN: f64 = 13.4;

/// Distance along the station, towards Yeoju, of the walls and their ends.
pub const FROM: f64 = -88.;
pub const TO: f64 = 56.;
const ROOFLINE: [[f64; 2]; 4] = [[-68., 7.6], [-15., 5.6], [5., 5.6], [36., 7.6]];
pub fn gonjiam_top(t: f64) -> f64 {
    if t <= ROOFLINE[0][0] {
        return ROOFLINE[0][1];
    }
    for w in ROOFLINE.windows(2) {
        let ([p, h], [q, y]) = (w[0], w[1]);
        if t <= q {
            return h + (y - h) * (t - p) / (q - p);
        }
    }
    ROOFLINE[3][1]
}
/// Inner face of the wall on one side, clear of the loop.
pub fn gonjiam_wall(c: &Course, st: &Platform, side: f64) -> f64 {
    let reach = js::abs(siding_at(c, st.d)) + 3.75;
    if side < 0. { -reach } else { gap_at(c, st.d) + reach }
}

/// The slabs along one wall: from and to along the line, then across it.
pub fn gonjiam_paving(c: &Course, st: &Platform, side: f64) -> [f64; 4] {
    let wall = gonjiam_wall(c, st, side);
    let (near, far) = if c.dir > 0. { (FROM, TO) } else { (TO, FROM) };
    [st.d + c.dir * near, st.d + c.dir * far, wall + side * 0.6, wall + side * 9.]
}

type Point<'a> = &'a dyn Fn(f64, f64, f64) -> Vector3;
pub fn gonjiam_walls(b: &Batch, st: &Platform, name: Mat) {
    let c = &*b.course;
    let dir = c.dir;
    let gap = gap_at(c, st.d);
    let mid = gap / 2.;
    let d = |t: f64| st.d + dir * t;
    let p = |t: f64, x: f64, y: f64| b.coord(d(t), x, y);
    let loop_ = js::abs(siding_at(c, st.d)) / 2.;
    for s in [-1., 1.] {
        let wall = gonjiam_wall(c, st, s);
        let x = |out: f64| wall + s * out;
        let a = js::min(d(FROM + 6.), d(TO - 6.));
        let z = js::max(d(FROM + 6.), d(TO - 6.));
        // Panelled band from the edge of the deck to the sill of the glass.
        b.sweep(Mat::BASE, a, z, &[P(x(0.), -0.9), P(x(0.), 1.5), P(x(0.45), 1.5), P(x(0.45), -1.6)], CREAM, 2.4, 4.);
        let bays = 26.;
        let pitch = (36. + 68.) / bays;
        for i in js::range_to(0., bays) {
            let t = -68. + i * pitch;
            let h = gonjiam_top(t);
            b.box_(Mat::PAINT, d(t), x(0.12), (1.5 + h) / 2., 0.2, h - 1.5, 0.2, FRAME);
            if i == bays {
                break;
            }
            let u = t + pitch;
            let k = gonjiam_top(u);
            for out in [0.3, 0.34] {
                b.quad(Mat::GLASS, p(t, x(out), 1.5), p(u, x(out), 1.5), p(u, x(out), k), p(t, x(out), h), GLASS, 1.);
            }
            for v in [1. / 3., 2. / 3., 1.] {
                let r = if v == 1. { 0.13 } else { 0.07 };
                b.rod(Mat::PAINT, p(t, x(0.12), 1.5 + (h - 1.5) * v), p(u, x(0.12), 1.5 + (k - 1.5) * v), r, FRAME, 0.);
            }
            // Inner braces, a pair to every other bay.
            let odd = i % 2. != 0.;
            b.rod(Mat::PAINT, p(t, x(-0.1), if odd { h } else { 1.6 }), p(u, x(-0.1), if odd { 1.6 } else { k }), 0.055, FRAME, 0.);
        }
        // White colonnade under the band and slabs along the pavement (19773, 25619).
        // The doors under the dark canopy have yellow columns of their own, and the
        // hall reaches past the line of columns on the other side.
        for t in js::through(-76., 44., 8.) {
            if if s == dir { t > -28. && t < 18. } else { t > -46. && t < 36. } {
                continue;
            }
            let q = d(t);
            let foot = js::min(-3., ground(b, q, x(3.1)));
            b.box_(Mat::BASE, q, x(3.1), (foot - 0.4 - 1.7) / 2., 0.6, -1.7 - foot + 0.4, 0.6, PILLAR);
        }
        b.sweep(Mat::BASE, a, z, &[P(x(0.4), -1.7), P(x(3.6), -1.7), P(x(3.6), -0.95), P(x(0.4), -0.7)], PILLAR, 2.4, 4.);
        let [near, far, inner, outer] = gonjiam_paving(c, st, s);
        pave(b, near, far, inner, outer, &SLAB);
        for e in [-1., 1.] {
            let end = if e < 0. { FROM } else { TO };
            let low = if e < 0. { -68. } else { 36. };
            let high = end - e * 8.;
            // Solid panel between the glass and the fin, higher towards the fin.
            for out in [0., 0.5] {
                b.quad(Mat::BASE, p(low, x(out), 1.5), p(high, x(out), 1.5), p(high, x(out), 10.8), p(low, x(out), 7.6), CREAM, 1.);
            }
            b.quad(Mat::BASE, p(low, x(0.), 7.6), p(high, x(0.), 10.8), p(high, x(0.5), 10.8), p(low, x(0.5), 7.6), PANEL, 1.);
            b.quad(Mat::BASE, p(high, x(0.), 1.5), p(high, x(0.5), 1.5), p(high, x(0.5), 10.8), p(high, x(0.), 10.8), CREAM, 1.);
            for i in js::range(0., 3.) {
                b.box_(Mat::RUBBER, d((low + high) / 2. + e * 0.6), x(0.52), 3. + i * 1.5, 0.05, 0.34, 7.4 - i * 0.5, 0x59605a);
            }
            fin(b, &p, end, e, &x);
            // Blue letters on the upper half, leaning out with the face (19773).
            // Only the end towards Chowol has them: the other fin is bare (19312, 46490).
            if e > 0. {
                continue;
            }
            let lean = js::atan(5. / (CROWN - STREET));
            b.face(name, d(end - e * 3.), x(2.2 + 5. * 0.7 + 0.1), STREET + (CROWN - STREET) * 0.7, 14., 14. * super::kh_survey::face_share(b, st.d), s * HALF, 0xffffff, lean);
        }
    }
    for e in [-1., 1.] {
        let end = if e < 0. { FROM } else { TO };
        let post = end - e * 18.;
        let left = gonjiam_wall(c, st, -1.);
        let right = gonjiam_wall(c, st, 1.);
        let span = right - left;
        b.box_(Mat::BASE, d(end), mid, 12.3, span + 12.6, 2.2, 3., PANEL);
        b.box_(Mat::PAINT, d(end + e * 1.52), mid, 13.32, span + 12.6, 0.16, 0.05, YELLOW);
        // Lattice under the beam.
        for y in [9.5, 11.] {
            b.box_(Mat::PAINT, d(end), mid, y, span + 3.4, 0.2, 0.2, FRAME);
        }
        let cells = 12.;
        let w = (span + 3.4) / cells;
        for i in js::range(0., cells) {
            let u = left - 1.7 + i * w;
            let (h, k) = if i % 2. != 0. { (11., 9.5) } else { (9.5, 11.) };
            b.rod(Mat::PAINT, p(end, u, h), p(end, u + w, k), 0.06, FRAME, 0.);
            b.box_(Mat::PAINT, d(end), u, 10.25, 0.12, 1.5, 0.12, FRAME);
        }
        // Pipes at one level, on two columns standing on the platform axes.
        b.rod(Mat::PAINT, p(post, left, 9.6), p(post, right, 9.6), 0.24, FRAME, 0.);
        for x in [left + 1.2, -loop_, mid, gap + loop_, right - 1.2] {
            b.rod(Mat::PAINT, p(post, x, 9.6), p(end, x, 9.6), 0.2, FRAME, 0.);
            b.pole(Mat::PAINT, d(post), x, 9.6, 0.32, 0.5, YELLOW);
        }
        for x in [-loop_, gap + loop_] {
            let foot = if e < 0. { -0.4 } else { 1.1 };
            b.pole(Mat::PAINT, d(post), x, (foot + 9.6) / 2., 0.25, 9.6 - foot, FRAME);
            b.pole(Mat::CEMENT, d(post), x, foot + 0.25, 0.42, 0.5, 0x9b9a92);
        }
    }
}
/// Leans outwards and widens upwards, standing on the street.
fn fin(b: &Batch, p: Point, end: f64, e: f64, x: &dyn Fn(f64) -> f64) {
    let at = |top: bool, far: bool, out: bool| {
        let along = match (top, far) {
            (true, true) => 4.,
            (true, false) => -9.,
            (false, true) => -3.6,
            (false, false) => -8.,
        };
        let across = match (top, out) {
            (true, true) => 7.2,
            (true, false) => 3.2,
            (false, true) => 2.2,
            (false, false) => 0.,
        };
        p(end + e * along, x(across), if top { CROWN } else { STREET })
    };
    let (a, q, r, s) = (at(false, false, true), at(false, true, true), at(true, true, true), at(true, false, true));
    let (t, u, v, w) = (at(false, false, false), at(false, true, false), at(true, true, false), at(true, false, false));
    b.quad(Mat::BASE, a, q, r, s, CREAM, 1.);
    b.quad(Mat::BASE, t, u, v, w, CREAM, 1.);
    b.quad(Mat::BASE, q, u, v, r, CREAM, 1.);
    b.quad(Mat::PAINT, a, t, w, s, YELLOW, 1.);
    b.quad(Mat::PAINT, s, r, v, w, YELLOW, 1.);
    // Yellow border and three slots on the street face.
    let face = |m: f64, n: f64| {
        let (mut g, mut h, mut away) = (a, s, a);
        g.lerp(q, m);
        h.lerp(r, m);
        away.sub(t).y = 0.;
        away.normalize().multiply_scalar(0.04);
        *g.lerp(h, n).add(away)
    };
    b.quad(Mat::PAINT, face(0., 0.955), face(1., 0.955), face(1., 1.), face(0., 1.), YELLOW, 1.);
    b.quad(Mat::PAINT, face(0., 0.3), face(0.12, 0.3), face(0.08, 1.), face(0., 1.), YELLOW, 1.);
    for n in [0.13, 0.19, 0.25] {
        b.quad(Mat::RUBBER, face(0.14, n), face(0.72, n), face(0.72, n + 0.018), face(0.14, n + 0.018), 0x59605a, 1.);
    }
}
