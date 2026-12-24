//! src/scene/stations/maglev-ramp.ts
//!
//! Yongyu, exit 2: a paved footbridge leaves the concourse on the road side,
//! turns along the station wall and slopes down to the pavement between rails
//! with teal panes and bent lamp posts. A flat canopy with a sky-blue board
//! covers its head. Photos 44058, 44061 and 44063. The length, the bend and
//! the gradient are estimates.
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::WHITE;
use crate::scene::nine_signs::SignKey;
use crate::scene::stations::arex_hall_parts::{bar, bar_in, ground, mass, panel};
use crate::scene::stations::arex_parts::{Shed, across, along};

const RAIL: u32 = 0xb4babc;
const PANE: u32 = 0x5fa0a0;
const PALE: u32 = 0xe3e4e0;
pub fn maglev_ramp(s: &Shed, side: &dyn Fn(f64) -> f64, top: f64, under: f64, sign: SignKey) {
    let b = s.b;
    let n = 26.;
    let wide = 3.4;
    let run = 30.;
    // Out from the wall, round a bend, then along it away from the terminal.
    let axis = |e: f64| -> [f64; 2] {
        if e < 0.2 {
            return [top, 0.1 + e / 0.2 * 4.4];
        }
        let u = (e - 0.2) / 0.8;
        let bend = js::min(1., u / 0.22);
        [top + u * run, 4.5 + 1.7 * js::sin(bend * PI / 2.) + 1.3 * js::sin(u * PI)]
    };
    let low = ground(s, axis(1.)[0], side(axis(1.)[1]));
    let y = |e: f64| under + (low + 0.05 - under) * js::max(0., (e - 0.3) / 0.7);
    let edge = |e: f64, k: f64| {
        let [t, o] = axis(e);
        let [a, p] = axis(js::max(0., e - 0.03));
        let [c, q] = axis(js::min(1., e + 0.03));
        let l = js::or(js::hypot(&[c - a, q - p]), 1.);
        [t - k * wide / 2. * (q - p) / l, o + k * wide / 2. * (c - a) / l]
    };
    let at = |e: f64, k: f64, h: f64| {
        let [t, o] = edge(e, k);
        [t, side(o), y(e) + h]
    };
    for i in js::range(0., n) {
        let e = i / n;
        let g = (i + 1.) / n;
        panel(s, Mat::CEMENT, at(e, -1., 0.), at(e, 1., 0.), at(g, 1., 0.), at(g, -1., 0.), 0xa9a69e);
        panel(s, Mat::CEMENT, at(e, -1., -0.5), at(e, 1., -0.5), at(g, 1., -0.5), at(g, -1., -0.5), 0x8f918e);
        panel(s, Mat::PAINT, at(e, -0.08, 0.012), at(e, 0.08, 0.012), at(g, 0.08, 0.012), at(g, -0.08, 0.012), 0xd9a62e);
        for k in [-1., 1.] {
            panel(s, Mat::BASE, at(e, k, -0.55), at(g, k, -0.55), at(g, k, 0.14), at(e, k, 0.14), PALE);
            if e < 0.04 {
                continue;
            }
            panel(s, Mat::GLASS, at(e, k * 0.98, 0.2), at(g, k * 0.98, 0.2), at(g, k * 0.98, 0.8), at(e, k * 0.98, 0.8), PANE);
            for h in [0.88, 1.1] {
                bar_in(s, Mat::STEEL, at(e, k * 0.98, h), at(g, k * 0.98, h), 0.03, RAIL);
            }
            bar_in(s, Mat::STEEL, at(e, k * 0.98, 0.1), at(e, k * 0.98, 1.1), 0.028, RAIL);
        }
        // Lamps bend in over the way from alternate sides.
        if i > 8. && i % 4. == 1. {
            for k in [-1., 1.] {
                let p = at(e, k * 1.02, 0.);
                let v = at(e, k * 0.72, 0.);
                let h = 3.7;
                bar(s, [p[0], p[1], p[2] - 0.3], [p[0], p[1], p[2] + h], 0.05, 0x5b6062);
                bar(s, [p[0], p[1], p[2] + h], [(p[0] + v[0]) / 2., (p[1] + v[1]) / 2., p[2] + h + 0.25], 0.04, 0x5b6062);
                bar(s, [(p[0] + v[0]) / 2., (p[1] + v[1]) / 2., p[2] + h + 0.25], [v[0], v[1], p[2] + h + 0.1], 0.04, 0x5b6062);
                mass(s, Mat::PAINT, v[0], v[1], p[2] + h + 0.04, 0.5, 0.1, 0.5, 0x4d5254);
                mass(s, Mat::LAMP, v[0], v[1], p[2] + h - 0.02, 0.36, 0.04, 0.36, 0xfff2dc);
            }
        }
        // Columns while the deck is still off the ground.
        if i % 6. == 3. {
            let [t, o] = axis(e);
            let foot = ground(s, t, side(o)) - 0.8;
            let head = y(e) - 0.5;
            if head > foot + 1.1 {
                mass(s, Mat::CEMENT, t, side(o), (foot + head) / 2., 1., head - foot, 1., 0xb0b1ad);
            }
        }
    }
    // Canopy over the head of the bridge, with the name toward the road.
    let roof = under + 2.95;
    let far = 6.4;
    panel(
        s,
        Mat::BASE,
        [top - 2.6, side(0.1), roof],
        [top + 2.6, side(0.1), roof],
        [top + 2.6, side(far), roof],
        [top - 2.6, side(far), roof],
        PALE,
    );
    panel(
        s,
        Mat::PAINT,
        [top - 2.5, side(0.1), roof - 0.35],
        [top + 2.5, side(0.1), roof - 0.35],
        [top + 2.5, side(far - 0.1), roof - 0.35],
        [top - 2.5, side(far - 0.1), roof - 0.35],
        0xaeb9bd,
    );
    mass(s, Mat::BASE, top, side(far), roof - 0.2, 0.12, 0.8, 5.3, PALE);
    for k in [-1., 1.] {
        panel(
            s,
            Mat::BASE,
            [top + k * 2.6, side(0.1), roof - 0.6],
            [top + k * 2.6, side(far), roof - 0.6],
            [top + k * 2.6, side(far), roof + 0.2],
            [top + k * 2.6, side(0.1), roof + 0.2],
            PALE,
        );
        for o in [0.5, far - 0.25] {
            mass(s, Mat::BASE, top + k * 2.4, side(o), (under + roof) / 2. - 0.2, 0.18, roof - under - 0.2, 0.18, 0xeceeea);
        }
    }
    mass(s, Mat::BASE, top, side(far + 0.1), roof + 0.05, 0.12, 0.86, 3.9, 0x3fa9d6);
    let facing = if side(1.) > side(0.) { 1. } else { -1. };
    b.face(sign, along(s, top), across(s, side(far + 0.18)), roof + 0.05, 3.8, 0.76, facing * b.course.dir * PI / 2., WHITE, 0.);
    mass(s, Mat::BASE, top, side(0.12), under + 1.15, 0.04, 2.3, 3.2, 0x272d31);
}
