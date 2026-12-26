//! src/scene/stations/geombawi.ts
//!
//! Side passages of Geombawi Station, from Naver blog views of its four
//! exits. Exits 1 and 2 are open granite stairs meeting at a landing on the
//! hillside; exit 3 climbs to a white box across the road. The stairs start
//! behind the mapped positions of exits 2 and 3. The closed way to exit 4
//! leaves the same box. All sizes beyond those positions are estimates.
use super::geombawi_exit4::geombawi_exit4;
use super::grand_park::{exit_boards, forecourt, paved};
use crate::course::Platform;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::rail_ground::rail_street;

const STEEL: u32 = 0xb3b1aa;
const PALE: u32 = 0xe4e5e2;
const CONCRETE: u32 = 0xb1b0a9;
const DARK: u32 = 0x3b4240;
const DECK: f64 = -2.05;
const NEAR: f64 = 9.3;
const LINE: [f64; 2] = [-19.6, -15.];
struct Stair {
    exit: &'static str,
    u: f64,
    from: f64,
    to: f64,
}
const STAIRS: [Stair; 3] = [
    Stair { exit: "2", u: 19.2, from: -15., to: -4.7 },
    Stair { exit: "1", u: 19.2, from: -19.6, to: -29.9 },
    Stair { exit: "3", u: -17.2, from: -15., to: -4.7 },
];

pub fn geombawi_passages(b: &Batch, st: &Platform, c: f64) {
    geombawi_exit4(b, st, DECK);
    let dir = b.course.dir;
    let side = dir * b.course.layout_sign(st.d);
    let at = |t: f64| st.d + t * dir;
    let x = |u: f64| c - side * u;
    let p = |t: f64, u: f64, h: f64| b.coord(at(t), x(u), h);
    let block = |key: Mat, t: f64, u: f64, h: f64, w: f64, k: f64, l: f64, color: u32| b.box_(key, at(t), x(u), h, w, k, l, color);
    let ground = |t: f64, u: f64| rail_street(&b.course, at(t), x(u), -7.4);
    let mid = (LINE[0] + LINE[1]) / 2.;
    let long = LINE[1] - LINE[0];
    let half = 1.55;
    // Balusters between two rails, level or beside a flight.
    let fence = |[t0, u0, h0]: [f64; 3], [t1, u1, h1]: [f64; 3]| {
        let n = js::max(2., js::round(js::hypot(&[t1 - t0, u1 - u0]) / 0.24));
        for h in [0.16, 1.08] {
            b.rod(Mat::STEEL, p(t0, u0, h0 + h), p(t1, u1, h1 + h), if h > 1. { 0.032 } else { 0.022 }, STEEL, 0.);
        }
        for i in js::range_to(0., n) {
            // Thin strips; every eighth one is a post.
            let w = (if i % 8. != 0. { 0.014 } else { 0.035 }) / js::hypot(&[t1 - t0, u1 - u0]);
            let q = |e: f64, h: f64| {
                let k = i / n + e * w;
                p(t0 + (t1 - t0) * k, u0 + (u1 - u0) * k, h0 + (h1 - h0) * k + h)
            };
            b.quad(Mat::STEEL, q(-1., 0.), q(1., 0.), q(1., 1.08), q(-1., 1.08), STEEL, 1.);
        }
    };
    for s in [1., -1.] {
        let u = if s > 0. { 19.2 } else { -17.2 };
        let far = js::abs(u) + half;
        let span = far - NEAR;
        let centre = s * (NEAR + span / 2.);
        block(Mat::CEMENT, mid, centre, DECK - 0.15, span, 0.3, long, CONCRETE);
        for t in [LINE[0] + 0.7, LINE[1] - 0.7] {
            block(Mat::BASE, t, centre, DECK - 0.6, span, 0.6, 0.5, 0xc3c1b8);
        }
        for t in [LINE[0] + 0.7, LINE[1] - 0.7] {
            let foot = ground(t, u) - 0.8;
            let top = DECK - 0.3;
            block(Mat::COLUMN, t, s * (far - 0.6), (top + foot) / 2., 0.6, top - foot, 0.6, 0xc4c2ba);
        }
        // Glazed door in the side of the station building.
        block(Mat::GLASS, mid, s * (NEAR + 0.03), DECK + 1.35, 0.06, 2.7, 3.4, 0x8ea9aa);
        for k in [-1.7, -0.57, 0.57, 1.7] {
            block(Mat::PAINT, mid + k, s * (NEAR + 0.07), DECK + 1.35, 0.1, 2.7, 0.07, PALE);
        }
        block(Mat::BASE, mid, s * (NEAR + 1.), DECK + 2.98, 2.2, 0.24, long, PALE);
        let inner = s * (far - 2. * half);
        if s > 0. {
            for t in LINE {
                fence([t, s * (NEAR + 0.1), DECK], [t, inner, DECK]);
            }
            fence([LINE[0], s * far, DECK], [LINE[1], s * far, DECK]);
            continue;
        }
        // White box over the way to exit 3, with green glass along its flanks.
        block(Mat::BASE, mid, centre, DECK + 3.02, span + 0.2, 0.36, long + 0.2, PALE);
        block(Mat::PAINT, mid, centre, DECK + 2.82, span - 0.1, 0.04, long - 0.1, 0x8d9088);
        for (t, from, to) in [(LINE[0], NEAR, far - 2. * half), (LINE[1], NEAR, far - 2. * half)] {
            let m = s * (from + to) / 2.;
            let w = to - from;
            block(Mat::GLASS, t, m, DECK + 1.75, w, 2.1, 0.06, 0x9dbdb3);
            block(Mat::BASE, t, m, DECK + 0.35, w, 0.7, 0.14, PALE);
            for i in js::range_to(0., 3.) {
                block(Mat::BASE, t, s * (from + w * i / 3.), DECK + 1.42, 0.12, 2.84, 0.16, PALE);
            }
        }
        block(Mat::GLASS, mid, s * far, DECK + 1.75, 0.06, 2.1, long, 0x9dbdb3);
        block(Mat::BASE, mid, s * far, DECK + 0.35, 0.14, 0.7, long, PALE);
        for t in LINE {
            for e in [far, far - 2. * half] {
                block(Mat::BASE, t, s * e, DECK + 1.42, 0.22, 2.84, 0.22, PALE);
            }
        }
        let [name, _] = exit_boards(b, "검바위", "Geombawi", "3");
        block(Mat::RUBBER, LINE[1] + 0.14, u, DECK + 3.02, 2.72, 0.38, 0.08, 0x34363a);
        b.face(name, at(LINE[1] + 0.19), x(u), DECK + 3.02, 2.64, 0.33, if dir > 0. { PI } else { 0. }, WHITE, 0.);
    }
    for Stair { exit, u, from, to } in STAIRS {
        let s = js::sign(to - from);
        let foot = ground(to, u) + 0.12;
        let n = js::round((DECK - foot) / 0.17);
        let run = js::abs(to - from) / n;
        let h = |t: f64| DECK + (foot - DECK) * (t - from) / (to - from);
        // As pale as the stringers beside them (27247, 19443).
        let (tread, riser) = (0xc2bfb7, 0xaeaba3);
        let flip = -1.25 * s;
        for i in js::range(0., n) {
            let t = from + s * run * i;
            let v = t + s * run;
            let y = DECK - (DECK - foot) * (i + 1.) / n;
            let up = y + (DECK - foot) / n;
            b.quad(Mat::BASE, p(t, u - flip, y), p(t, u + flip, y), p(v, u + flip, y), p(v, u - flip, y), tread, 1.);
            b.quad(Mat::BASE, p(t, u - flip, y), p(t, u - flip, up), p(t, u + flip, up), p(t, u + flip, y), riser, 1.);
        }
        b.quad(
            Mat::CEMENT,
            p(from, u - 1.25, h(from) - 0.5),
            p(to, u - 1.25, foot - 0.24),
            p(to, u + 1.25, foot - 0.24),
            p(from, u + 1.25, h(from) - 0.5),
            0x77766f,
            1.,
        );
        for o in [-1.33, 1.33] {
            // Pale stringers carry the balustrade on both flanks.
            for k in [-0.09, 0.09] {
                b.quad(
                    Mat::BASE,
                    p(from, u + o + k, DECK - 0.55),
                    p(to, u + o + k, foot - 0.3),
                    p(to, u + o + k, foot + 0.24),
                    p(from, u + o + k, DECK + 0.12),
                    0xc9c7bd,
                    1.,
                );
            }
            b.quad(
                Mat::BASE,
                p(from, u + o - 0.09, DECK + 0.12),
                p(to, u + o - 0.09, foot + 0.24),
                p(to, u + o + 0.09, foot + 0.24),
                p(from, u + o + 0.09, DECK + 0.12),
                0xc9c7bd,
                1.,
            );
            fence([from, u + o, DECK + 0.1], [to, u + o, foot + 0.2]);
        }
        let lamp = to - s * 0.2;
        let q = u + if u > 0. { 1.72 } else { -1.72 };
        let base = ground(lamp, q) - 0.1;
        b.rod(Mat::PAINT, p(lamp, q, base), p(lamp, q, base + 4.6), 0.06, DARK, 0.);
        b.rod(Mat::PAINT, p(lamp, q, base), p(lamp, q, base + 0.7), 0.12, DARK, 0.);
        b.rod(Mat::PAINT, p(lamp, q, base + 4.5), p(lamp - s * 0.75, q, base + 4.75), 0.035, DARK, 0.);
        for (y, w) in [(4.32, 0.24), (4.46, 0.34), (4.6, 0.24)] {
            block(Mat::BASE, lamp - s * 0.75, q, base + y, w, 0.14, w, 0xe9ece8);
        }
        let (along, across) = ([to, to + s * 4.5], [u - 2.6, u + 2.6]);
        if exit == "3" {
            forecourt(b, &p, &ground, along, across);
        } else {
            // Grey stone at the hillside (19443, 27247). The green pavers are at exit 3 (27253, 30708).
            paved(b, &p, &ground, along, across, (Mat::TILE, 0xb3ada2, 1.2));
        }
        // The numbered pillar at the foot of the flight.
        let [_, post] = exit_boards(b, "검바위", "Geombawi", exit);
        let t = to + s * 1.4;
        let e = u - 2.1;
        let g = ground(t, e);
        block(Mat::STEEL, t, e, g + 1.95, 0.42, 3.9, 0.42, 0x8b8e90);
        for k in [-1., 1.] {
            b.face(post, at(t + k * 0.215), x(e), g + 1.95, 0.42, 3.9, if k * dir > 0. { PI } else { 0. }, WHITE, 0.);
            b.face(post, at(t), x(e + k * 0.215), g + 1.95, 0.42, 3.9, -k * side * HALF, WHITE, 0.);
        }
    }
}
