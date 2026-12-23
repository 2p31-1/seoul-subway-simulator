//! `src/scene/stations/geombawi-exit4.ts`.
//!
//! Exit 4 of Geombawi, Commons Q20823461_Geombawi_I208_Exit4: a white folded
//! shell. The roof runs level from the street, then turns up at a sharp valley
//! and follows the escalator to the level of the ticket hall, with a tapering
//! band of green glass along its lower edge. The mapped node fixes the mouth;
//! the closed way back to the box above exit 3 and all sizes are estimates.
use super::grand_park::{exit_boards, forecourt};
use super::incheon2::stone;
use crate::course::Platform;
use crate::geom::{Color, color};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::rail_ground::rail_street;
use crate::scene::way::gap_at;

const WALK: f64 = 0.75;
const PALE: u32 = 0xe4e5e2;
const SHADE: u32 = 0xc9cbc6;
const JOINT: u32 = 0x8f938e;
const PANE: u32 = 0x5f9486;
const TALL: f64 = 3.4;
const MOUTH: f64 = -59.4;
const VALLEY: f64 = -51.6;
const FOOT: f64 = -50.4;
const TOP: f64 = -41.2;
const END: f64 = -19.6;
const AXIS: f64 = -17.2;
const REACH: f64 = 1.55;

pub fn geombawi_exit4(b: &Batch, st: &Platform, deck: f64) {
    let dir = b.course.dir;
    let side = dir * b.course.layout_sign(st.d);
    let at = |t: f64| st.d + t * dir;
    // The tracks draw apart here. Measure from their centre line.
    let x = |t: f64, u: f64| gap_at(&b.course, at(t)) / 2. - side * u;
    let p = |t: f64, u: f64, h: f64| b.coord(at(t), x(t, u), h);
    let block = |key: Mat, t: f64, u: f64, h: f64, w: f64, k: f64, l: f64, color: Color| b.box_(key, at(t), x(t, u), h, w, k, l, color);
    let ground = |t: f64, u: f64| rail_street(&b.course, at(t), x(t, u), -7.4);
    // The pavement runs along a low wall above the grass behind it.
    let street = ground(MOUTH, AXIS) + WALK;
    let floor = street + 0.46;
    let slope = (deck - floor) / (TOP - FOOT);
    let low = |t: f64| floor + js::max(0., t - FOOT) * slope;
    let high = |t: f64| floor + TALL + js::max(0., t - VALLEY) * slope;
    // The level roof takes over where the fold reaches its height.
    let peak = deck + 3.2;
    let crest = VALLEY + (peak - floor - TALL) / slope;

    for s in [-1., 1.] {
        let u = AXIS + s * REACH;
        let out = u + s * 0.012;
        let sheet = |key: Mat, color: Color, v: f64, q: [[f64; 2]; 4]| {
            let [a, b1, c, d] = q.map(|[t, h]| p(t, v, h));
            b.quad(key, a, b1, c, d, color, 1.);
        };
        let wall = |tone: u32, v: f64, q: [[f64; 2]; 4]| sheet(Mat::BASE, color(tone), v, q);
        let pane = |q: [[f64; 2]; 4]| sheet(Mat::GLASS, color(PANE), u, q);
        // Granite plinth, then the panels left above the slanted window.
        sheet(
            Mat::GRANITE,
            stone(0xa9a7a1, 3.2),
            u,
            [[MOUTH, street - 1.3], [FOOT + 0.6, ground(FOOT, AXIS) - 0.6], [FOOT + 0.6, floor + 0.05], [MOUTH, floor + 0.05]],
        );
        let sill = floor + 0.05;
        let head = floor + 2.72;
        let point = VALLEY + 0.7;
        wall(PALE, u, [[MOUTH, head], [VALLEY, head], [VALLEY, floor + TALL], [MOUTH, floor + TALL]]);
        wall(PALE, u, [[MOUTH + 0.3, head], [point, sill], [VALLEY + 0.9, sill], [VALLEY + 0.9, head]]);
        pane([[MOUTH + 0.3, sill], [point, sill], [MOUTH + 0.3, head], [MOUTH + 0.3, head]]);
        b.rod(Mat::PAINT, p(MOUTH + 0.3, u, head), p(point, u, sill), 0.1, PALE, 0.12);
        for t in [MOUTH + 2., MOUTH + 3.9] {
            let y = head + (sill - head) * (t - MOUTH - 0.3) / (point - MOUTH - 0.3);
            b.rod(Mat::PAINT, p(t, u, sill), p(t, u, y), 0.06, PALE, 0.08);
        }
        // The rising arm. Its glass widens from a point at the foot.
        let band = |t: f64| low(t) + 0.32;
        let edge = |t: f64| band(t) + 2.35 * (t - FOOT - 0.4) / (TOP - FOOT - 0.4);
        let start = FOOT + 0.4;
        wall(PALE, u, [[VALLEY, floor], [start, floor], [start, high(start)], [VALLEY, floor + TALL]]);
        wall(SHADE, out, [[FOOT, floor - 0.2], [TOP, deck - 0.42], [TOP, band(TOP)], [FOOT, band(FOOT)]]);
        pane([[start, band(start)], [TOP, band(TOP)], [TOP, edge(TOP)], [start, band(start)]]);
        let over = |t: f64| js::min(high(t), peak);
        wall(PALE, u, [[start, band(start)], [crest, edge(crest)], [crest, over(crest)], [start, over(start)]]);
        wall(PALE, u, [[crest, edge(crest)], [TOP, edge(TOP)], [TOP, peak], [crest, peak]]);
        for i in js::range_to(1., 10.) {
            let t = FOOT + 0.4 + (TOP - FOOT - 0.4) * i / 11.;
            b.rod(Mat::PAINT, p(t, u, band(t)), p(t, u, edge(t)), 0.03, 0xdfe3df, 0.05);
        }
        // Panel joints: upright on the level part, along the fold above it.
        for t in [MOUTH + 2.6, MOUTH + 5.2, VALLEY] {
            wall(JOINT, out, [[t, head], [t + 0.018, head], [t + 0.018, floor + TALL], [t, floor + TALL]]);
        }
        for h in [0.95, 1.85] {
            let l = VALLEY - 0.4 - h * 1.6;
            let r = FOOT + 0.4 + h * 0.55;
            wall(JOINT, out, [[l, floor + h], [r, floor + h], [r, floor + h + 0.016], [l, floor + h + 0.016]]);
        }
        wall(JOINT, out, [[VALLEY, high(VALLEY) - 1.], [crest, high(crest) - 1.], [crest, high(crest) - 0.984], [VALLEY, high(VALLEY) - 0.984]]);
        // Closed way at the level of the hall: sill, green glazing, pale posts.
        let span = END - TOP;
        let mid = (TOP + END) / 2.;
        block(Mat::BASE, mid, u, deck + 0.3, 0.14, 0.9, span, color(PALE));
        block(Mat::GLASS, mid, u, deck + 1.75, 0.06, 2.1, span, color(0x9dbdb3));
        for i in js::range_to(0., 8.) {
            block(Mat::PAINT, TOP + span * i / 8., u, deck + 1.75, 0.1, 2.1, 0.1, color(PALE));
        }
        // Posts of the mouth.
        block(Mat::PAINT, MOUTH + 0.16, u, floor + 1.35, 0.3, 2.7, 0.3, color(PALE));
    }
    let across = |key: Mat, color: Color, [t, h]: [f64; 2], [v, k]: [f64; 2]| {
        b.quad(key, p(t, AXIS - REACH, h), p(t, AXIS + REACH, h), p(v, AXIS + REACH, k), p(v, AXIS - REACH, k), color, 1.);
    };
    // Roof with its fold, ceiling and underside.
    across(Mat::BASE, color(PALE), [MOUTH - 0.1, floor + TALL], [VALLEY, floor + TALL]);
    across(Mat::BASE, color(PALE), [VALLEY, floor + TALL], [crest, peak]);
    across(Mat::BASE, color(PALE), [crest, peak], [END, peak]);
    across(Mat::BASE, color(0xd9dad5), [MOUTH, floor + 2.74], [VALLEY, floor + 2.74]);
    across(Mat::BASE, color(SHADE), [VALLEY, floor + 2.74], [crest + 0.6, peak - 0.3]);
    across(Mat::BASE, color(SHADE), [crest + 0.6, peak - 0.3], [END, peak - 0.3]);
    across(Mat::CEMENT, color(0x8d8f88), [FOOT, floor - 0.2], [TOP, deck - 0.42]);
    block(Mat::CEMENT, (TOP + END) / 2., AXIS, deck - 0.24, 2. * REACH, 0.44, END - TOP, color(0xb1b0a9));
    // Fascia, station board and downlights over the steps.
    block(Mat::BASE, MOUTH - 0.06, AXIS, floor + 3.07, 2. * REACH + 0.3, 0.68, 0.12, color(PALE));
    let [name, post] = exit_boards(b, "검바위", "Geombawi", "4");
    let yaw = if dir > 0. { 0. } else { PI };
    block(Mat::RUBBER, MOUTH - 0.16, AXIS, floor + 3.02, 2.72, 0.4, 0.1, color(0x34363a));
    b.face(name, at(MOUTH - 0.22), x(MOUTH, AXIS), floor + 3.02, 2.64, 0.33, yaw, WHITE, 0.);
    for t in [MOUTH + 1.2, MOUTH + 3.] {
        for o in [-0.7, 0.7] {
            block(Mat::LAMP, t, AXIS + o, floor + 2.73, 0.16, 0.015, 0.16, color(0xf6f7ee));
        }
    }
    // Hall floor and three granite steps down to the pavement.
    across(Mat::GRANITE, stone(0xbcbab4, 3.4), [MOUTH, floor], [FOOT, floor]);
    for i in js::range(0., 3.) {
        block(
            Mat::GRANITE,
            MOUTH - 0.17 - 0.34 * i,
            AXIS,
            floor - 0.153 * (i + 1.) - 0.15,
            2. * REACH + 0.2 + 0.24 * i,
            0.3,
            0.35,
            stone(0xb0aea8, 3.2),
        );
    }
    block(Mat::GRANITE, MOUTH - 0.6, AXIS, street - 0.6, 2. * REACH + 0.7, 1.26, 1.3, stone(0xa19f99, 3.));

    // A flight on one side and a standing escalator on the other.
    let n = js::round((deck - floor) / 0.17);
    let run = (TOP - FOOT) / n;
    let rise = (deck - floor) / n;
    let tread = stone(0xc0bdb5, 3.4);
    let riser = stone(0x9d9a93, 3.4);
    for i in js::range(0., n) {
        let t = FOOT + run * i;
        let v = t + run;
        let y = floor + rise * (i + 1.);
        let u0 = AXIS - REACH + 0.1;
        let u1 = AXIS - 0.05;
        b.quad(Mat::GRANITE, p(t, u0, y), p(t, u1, y), p(v, u1, y), p(v, u0, y), tread, 1.);
        b.quad(Mat::GRANITE, p(t, u0, y - rise), p(t, u1, y - rise), p(t, u1, y), p(t, u0, y), riser, 1.);
    }
    let (u0, u1) = (AXIS + 0.2, AXIS + 1.35);
    b.quad(Mat::RUBBER, p(FOOT, u0, floor + 0.08), p(TOP, u0, deck + 0.08), p(TOP, u1, deck + 0.08), p(FOOT, u1, floor + 0.08), 0x33363a, 1.);
    for u in [AXIS + 0.12, AXIS + 1.42] {
        b.quad(
            Mat::GLASS,
            p(FOOT - 0.7, u, floor),
            p(TOP, u, deck + 0.05),
            p(TOP, u, deck + 0.98),
            p(FOOT - 0.7, u, floor + 0.95),
            0x2f9184,
            1.,
        );
        b.rod(Mat::RUBBER, p(FOOT - 0.7, u, floor + 0.98), p(TOP, u, deck + 1.), 0.05, 0x1d2022, 0.09);
    }
    for o in [-0.5, 0.5] {
        b.rod(Mat::STEEL, p(FOOT - 1.6, AXIS + o, floor), p(FOOT - 1.6, AXIS + o, floor + 1.), 0.05, 0xd9dbd8, 0.1);
    }

    // Round piers carry the closed way over the pavement.
    for t in [-40., -30.5, -21.] {
        let g = ground(t, AXIS) - 0.8;
        let h = deck - 0.45 - g;
        b.pole(Mat::COLUMN, at(t), x(t, AXIS), g + h / 2., 0.42, h, 0xbab8b0);
        block(Mat::COLUMN, t, AXIS, deck - 0.62, 2.3, 0.36, 1., color(0xb7b5ad));
    }
    let pavement = |t: f64, u: f64| ground(t, u) + WALK;
    forecourt(b, &p, &pavement, [MOUTH - 1.2, MOUTH - 5.], [AXIS - 2.4, AXIS + 2.4]);
    let edge = |[t, u]: [f64; 2], [v, w]: [f64; 2]| {
        b.quad(
            Mat::CEMENT,
            p(t, u, ground(t, u) - 0.4),
            p(v, w, ground(v, w) - 0.4),
            p(v, w, ground(v, w) + WALK + 0.07),
            p(t, u, ground(t, u) + WALK + 0.07),
            0x9b9a94,
            1.,
        );
    };
    edge([MOUTH - 1.2, AXIS - 2.4], [MOUTH - 5., AXIS - 2.4]);
    edge([MOUTH - 5., AXIS - 2.4], [MOUTH - 5., AXIS + 2.4]);
    let t = MOUTH - 0.5;
    let u = AXIS + 2.35;
    let g = ground(t, u) + WALK - 0.1;
    block(Mat::STEEL, t, u, g + 1.95, 0.42, 3.9, 0.42, color(0x8b8e90));
    for k in [-1., 1.] {
        b.face(post, at(t + k * 0.215), x(t, u), g + 1.95, 0.42, 3.9, if k * dir > 0. { PI } else { 0. }, WHITE, 0.);
        b.face(post, at(t), x(t, u + k * 0.215), g + 1.95, 0.42, 3.9, -k * side * HALF, WHITE, 0.);
    }
}
