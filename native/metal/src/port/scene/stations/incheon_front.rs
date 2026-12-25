//! Incheon (161) from the square in front of Chinatown.
//!
//! Photographs 29003, 27399, 27421, 28232, 26344, 23498 and 35969 (2019 to
//! 2023). The heights are read off the doors, about 2.6 m, and the lengths off
//! the OSM footprint; all of them are estimates. The stone locomotive says that
//! Korea's railways began here.
use super::street_face::{StreetFace, board, cut_letters, entrance_board, spaced, write};
use crate::canvas::css;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::seoul_facades::tree;

const CREAM: u32 = 0xd8d1c1;
const WHITEWASH: u32 = 0xe9e8e3;
const TEAL: u32 = 0x4b8f8d;
const BLUE: u32 = 0x2563ad;
const PIPE: u32 = 0x9b9a92;
const GRANITE: u32 = 0xc9c6bd;
const IRON: u32 = 0x4a4440;

/// The front looks over `f`, which has its middle 15 m from either end of the
/// two-storey house.
pub fn incheon_front(f: &StreetFace) {
    house(f);
    annex(f);
    signs(f);
    square(f);
    locomotive(f, 10.6, 9.4);
}

fn house(f: &StreetFace) {
    let half = 15.;
    // Whitewashed below, cream concrete above, under a plain cornice.
    f.slab(Mat::BASE, [-half, half], [-0.4, 0.], [-1.2, 3.6], WHITEWASH);
    f.slab(Mat::BASE, [-half, half], [-0.4, 0.], [3.6, 7.35], CREAM);
    f.slab(Mat::CEMENT, [-half, half], [0., 0.03], [-0.6, 0.28], 0x8d8b84);
    f.slab(Mat::BASE, [-half - 0.15, half + 0.15], [-0.6, 0.26], [7.35, 8.05], 0xcfc8b9);
    f.slab(Mat::STEEL, [-half - 0.2, half + 0.2], [-0.6, 0.32], [8.05, 8.13], 0x9ea3a3);
    // Ledge over the ground floor, stained along its edge.
    f.slab(Mat::CEMENT, [-12.9, 13.1], [0., 1.35], [3.5, 3.64], 0xc3bfb3);
    f.slab(Mat::BASE, [-12.9, 13.1], [1.33, 1.37], [3.48, 3.66], 0x98958b);
    // One raised frame round eight groups of three tall windows.
    let (a, z, low, high) = (-11.9, 11.9, 4.05, 7.0);
    f.slab(Mat::STEEL, [a + 0.2, z - 0.2], [0., 0.05], [low + 0.2, high - 0.2], 0x31484a);
    for y in [low, high] {
        f.slab(Mat::BASE, [a, z], [0., 0.42], [y - 0.14, y + 0.14], 0xddd7c9);
    }
    let groups = 8.;
    let pitch = (z - a) / groups;
    for i in js::range(0., groups) {
        let g = a + pitch * (i + 0.5);
        // The sill panel leans back below the panes.
        f.slab(Mat::BASE, [g - pitch / 2., g + pitch / 2.], [0., 0.2], [low, low + 0.55], CREAM);
        for k in [-1., 0., 1.] {
            let x = g + k * 0.82;
            f.slab(Mat::STEEL, [x - 0.29, x + 0.29], [0.04, 0.08], [low + 0.55, high - 0.24], TEAL);
            for y in [low + 0.55, low + 1.55, high - 0.24] {
                f.box_(Mat::PAINT, x, 0.1, y, 0.6, 0.07, 0.08, 0xe6e8e4);
            }
        }
        for k in [-1.5, -0.5, 0.5, 1.5] {
            let wide = if js::abs(k) > 1. { 0.3 } else { 0.19 };
            f.box_(Mat::BASE, g + k * 0.82, 0.2, (low + high) / 2., wide, high - low, 0.4, 0xe0dacd);
        }
    }
    for i in js::range_to(0., groups) {
        f.box_(Mat::BASE, a + pitch * i, 0.17, (low + high) / 2., pitch - 3.02 + 0.3, high - low, 0.34, CREAM);
    }
    // Rainwater pipes with their hoppers.
    for x in [-half + 0.3, -9.2, -3.05, 3., 9.05, half - 0.35] {
        f.pole(Mat::PAINT, x, 0.5, [3.64, 7.1], 0.055, PIPE);
        f.pole(Mat::PAINT, x, 0.12, [0.1, 3.5], 0.055, PIPE);
        f.box_(Mat::PAINT, x, 0.46, 7.18, 0.26, 0.26, 0.24, 0xb4b3ab);
    }
    // Ground floor, from the left: glass door, shop, the two ways in, exits.
    f.doorway([-11.4, -9.4], 0.02, 2.55, 0xd9dcdc);
    f.slab(Mat::BASE, [-9.1, -3.3], [0., 0.06], [2.72, 3.4], 0x35373a);
    f.glazing([-9.1, -3.3], 0.06, [0.1, 2.72], [1.45, 2.62], 0x4b5b5d, 0x6c7273);
    f.slab(Mat::PAINT, [-8.75, -6.7], [0.05, 0.13], [0.12, 1.25], 0xe2701f);
    f.slab(Mat::PAINT, [-6.6, -5.5], [0.05, 0.13], [0.12, 2.72], 0xe2701f);
    f.doorway([-2.75, -0.55], 0.02, 2.65, 0x80878a);
    f.doorway([0.25, 2.45], 0.02, 2.65, 0x80878a);
    f.doorway([6.3, 8.25], 0.02, 2.55, 0x80878a);
    f.doorway([9.4, 11.3], 0.02, 2.55, 0x80878a);
    f.slab(Mat::CEMENT, [-12.6, 12.2], [0., 1.5], [-0.3, 0.03], 0x9a988f);
    for x in [-14., 4.4, 5.4, 13.2] {
        f.box_(Mat::PAINT, x, 0.03, 1.5, 0.42, 0.3, 0.03, 0xf4f5f4);
    }
    // Floodlights on the corners of the roof.
    for x in [-half + 0.4, half - 0.4] {
        f.box_(Mat::STEEL, x, -0.1, 8.42, 0.5, 0.36, 0.3, 0x5b5f61);
        f.pole(Mat::STEEL, x, -0.1, [8.1, 8.3], 0.04, 0x5b5f61);
    }
}

/// Gabled house and the low row to the left of it, up to the lanes of the port.
fn annex(f: &StreetFace) {
    let roof = |[a, z]: [f64; 2], [u, v]: [f64; 2], low: f64, rise: f64, color: u32| {
        let m = (u + v) / 2.;
        f.quad(Mat::STEEL, [[a - 0.4, v + 0.5, low - 0.1], [z + 0.4, v + 0.5, low - 0.1], [z + 0.4, m, low + rise], [a - 0.4, m, low + rise]], color, 1.);
        f.quad(Mat::STEEL, [[a - 0.4, u - 0.3, low], [z + 0.4, u - 0.3, low], [z + 0.4, m, low + rise], [a - 0.4, m, low + rise]], color, 1.);
        for x in [a, z] {
            f.quad(Mat::BASE, [[x, u, low - 0.1], [x, v, low - 0.1], [x, m, low + rise - 0.06], [x, m, low + rise - 0.06]], WHITEWASH, 2.);
        }
        for i in js::range_to(0., js::round((z - a) / 0.6)) {
            let x = a + 0.6 * i;
            f.rod([x, v + 0.48, low - 0.05], [x, m, low + rise + 0.04], 0.022, 0x8a9094);
        }
    };
    // Two storeys, three metres behind the front.
    f.slab(Mat::BASE, [-25., -15.], [-11.5, -3.], [-1.2, 6.1], WHITEWASH);
    f.slab(Mat::BASE, [-25.2, -14.9], [-3., -2.5], [5.85, 6.25], 0xf1f0ec);
    roof([-25., -15.], [-11.5, -3.], 6.2, 1.7, 0x777c7e);
    f.glazing([-19.9, -17.2], -2.96, [4., 5.5], [0.9, 1.6], 0x3f5552, 0xeceeec);
    f.slab(Mat::BASE, [-25., -15.], [-3., -2.4], [3.2, 3.38], 0xd5d3cb);
    f.slab(Mat::STEEL, [-18.4, -17.4], [-3., -2.95], [0., 2.1], 0x6a7072);
    f.glazing([-21.4, -20.2], -2.96, [1.5, 2.2], [0.6, 0.8], 0x4b5b5d, 0xeceeec);
    // Single storey: visitor centre and shops under a seamed roof.
    f.slab(Mat::BASE, [-43., -25.], [-11., -3.4], [-1.2, 3.5], 0xe4e2da);
    roof([-43., -25.], [-11., -3.4], 3.5, 1.3, 0x8d9294);
    f.slab(Mat::PAINT, [-30.2, -25.2], [-3.4, -2.6], [2.6, 3.35], 0x6b4b37);
    f.glazing([-30., -25.4], -3.34, [0.1, 2.6], [1.2, 2.6], 0x2c4a42, 0x4a3a2f);
    f.slab(Mat::PAINT, [-36.4, -31.], [-3.4, -2.3], [2.55, 2.7], 0x74b7a4);
    f.glazing([-36.2, -31.2], -3.34, [0.1, 2.5], [1.3, 2.4], 0x4f6a6a, 0xdfe3e2);
    f.glazing([-42.2, -37.4], -3.34, [0.9, 2.4], [1.2, 1.5], 0x4f6a6a, 0xdfe3e2);
    // Painted boards of the ward in front of the row, with invented pictures.
    let posters = board(f.b, "incheon-posters", [1024., 288.], 0.8, |p, w, h| {
        p.set_fill_style(css("#f3f2ee"));
        p.fill_rect(0., 0., w, h);
        let rng = random(1161.);
        for i in 0..4 {
            let x = 18. + i as f64 * 252.;
            p.set_fill_style(css(["#cfe0ea", "#e9d7bd", "#d9e4cf", "#ead0cc"][i]));
            p.fill_rect(x, 24., 232., h - 48.);
            for j in 0..7 {
                p.set_fill_style(css(["#b8483a", "#d79a3f", "#4f7c96", "#6c8c5a"][(i + j) % 4]));
                let t = 40. + rng.next() * 110.;
                p.fill_rect(x + 8. + j as f64 * 31., h - 34. - t, 27., t);
            }
        }
    });
    f.box_(Mat::BASE, -34., 0.9, 1.35, 6.9, 2.0, 0.14, 0xe8e8e4);
    f.sign(posters, -34., 0.98, 1.4, 6.6, 1.85);
    for x in [-38., -30.] {
        f.box_(Mat::PAINT, x, 0.9, 1.15, 1.05, 2.3, 0.3, 0x2263ae);
    }
}

fn signs(f: &StreetFace) {
    let b = f.b;
    let name = cut_letters(b, "incheon-roof-letters", [2048., 1024.], &[("인천역", 0.3, 0.55, 0.62, BLUE), ("Incheon Station 仁川驛", 0.85, 0.2, 0., BLUE)]);
    let (y, tall) = (10.6, 4.25);
    f.letters(name, 0., -0.3, y, 8.5, tall, 0.16);
    for x in [-3., -0.15, 2.85] {
        f.rod([x, -0.55, 8.], [x, -0.55, 12.6], 0.045, 0x8f9698);
        f.rod([x, -0.55, 11.2], [x, -2.3, 8.05], 0.03, 0x8f9698);
    }
    for y in [8.75, 9.35, 10.3, 11.35, 12.4] {
        f.rod([-4.3, -0.52, y], [4.3, -0.52, y], 0.022, 0x8f9698);
    }
    let door = entrance_board(b, "incheon-way-in", &[("1", "#3a6fc4"), ("수인", "#e0b02c")], ["인천", "Incheon", "仁川"], "1");
    f.box_(Mat::PAINT, -0.15, 0.1, 3.08, 6.1, 0.72, 0.16, 0x1d4f9e);
    f.sign(door, -0.15, 0.19, 3.08, 6.04, 0.692);
    let shop = board(b, "incheon-shop", [1024., 128.], 0.8, |p, w, h| {
        p.set_fill_style(css("#35373a"));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(css("#e2701f"));
        p.fill_rect(w * 0.36, h * 0.28, h * 0.44, h * 0.44);
        write(p, "편의점", [w * 0.44, h * 0.53], h * 0.54, "#fff", w * 0.3);
    });
    f.sign(shop, -6.2, 0.075, 3.06, 5.7, 0.68);
    let info = board(b, "incheon-visitors", [1024., 160.], 0.75, |p, w, h| {
        p.set_fill_style(css("#6b4b37"));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(css("#fff"));
        spaced(p, "관광안내소", [w / 2., h * 0.36], h * 0.4, 0.05, w * 0.8);
        spaced(p, "Tourist Information", [w / 2., h * 0.76], h * 0.22, 0., w * 0.8);
    });
    f.sign(info, -27.7, -2.58, 2.98, 4.8, 0.75);
}

/// Red asphalt, the blue guide line of the harbour walk, a mound with a kerb.
fn square(f: &StreetFace) {
    let worn = f.worn();
    f.pave(worn, [-46., 34.], [0., 34.], 0xab837a, 9., 0.);
    f.pave(Mat::PAINT, [-46., 30.], [15.2, 15.9], 0x4b9fd0, 2., 0.012);
    f.pave(Mat::PAINT, [-1.4, -0.7], [1.6, 15.2], 0x4b9fd0, 2., 0.012);
    f.pave(Mat::PAINT, [-2.2, -1.5], [1.6, 15.2], 0xc56a62, 2., 0.01);
    let rng = random(1610.);
    let (a, v) = (-18.5, 9.5);
    if f.free(a, v, 4.) {
        let y = f.ground(a, v);
        let edge = |t: f64, r: f64| [a + r * 1.25 * js::cos(t), v + r * js::sin(t)];
        let n = 18.;
        for i in js::range(0., n) {
            let (t, u) = (i / n * 2. * PI, (i + 1.) / n * 2. * PI);
            let ([p, q], [g, h]) = (edge(t, 2.6), edge(u, 2.6));
            for j in [0., 1.] {
                f.quad(Mat::STONE, [[p, q, y - 0.3 + j * 0.3], [g, h, y - 0.3 + j * 0.3], [g, h, y + j * 0.3 - 0.02], [p, q, y + j * 0.3 - 0.02]], 0x9b9284, 1.);
            }
            f.quad(Mat::BASE, [[p, q, y + 0.28], [g, h, y + 0.28], [a, v, y + 0.85], [a, v, y + 0.85]], 0x8b7f5b, 1.);
        }
    }
    for (a, v) in [(20., 9.), (27., 13.), (-26., 17.), (-38., 13.)] {
        if !f.free(a, v, 2.6) {
            continue;
        }
        let y = f.ground(a, v);
        let p = f.at(a, v, y);
        for (o, u) in [(0.7, 0.), (-0.7, 0.), (0., 0.7), (0., -0.7)] {
            f.box_(Mat::GRANITE, a + o, v + u, y + 0.1, if o == 0. { 1.5 } else { 0.14 }, 0.24, if o == 0. { 0.14 } else { 1.5 }, 0xb7b4ab);
        }
        tree(f.b, p.x, p.y, p.z, 7.5 + rng.next() * 2.5, &rng, 1., false);
    }
    // Bicycle racks before the low wall on the right, which stands 6 m out.
    for i in js::range(0., 7.) {
        let x = 17.2 + i * 0.7;
        if f.free(x, 7.2, 1.) {
            let y = f.ground(x, 7.2);
            f.rod([x, 6.8, y], [x, 6.8, y + 0.8], 0.025, 0xc8cccd);
            f.rod([x, 7.6, y], [x, 7.6, y + 0.8], 0.025, 0xc8cccd);
            f.rod([x, 6.8, y + 0.8], [x, 7.6, y + 0.8], 0.025, 0xc8cccd);
        }
    }
}

/// Granite tank engine in a fenced bed of ballast.
fn locomotive(f: &StreetFace, a: f64, v: f64) {
    if !f.free(a, v, 3.6) {
        return;
    }
    let y = f.ground(a, v);
    let (half, deep) = (4.6, 1.75);
    f.slab(Mat::BED, [a - half, a + half], [v - deep, v + deep], [y - 0.4, y + 0.24], 0xb7b0a4);
    // Low iron fence: a panelled foot and two waves above it.
    for (p, q) in [([-half, deep], [half, deep]), ([-half, -deep], [half, -deep]), ([-half, -deep], [-half, deep]), ([half, -deep], [half, deep])] {
        let run = js::hypot(&[q[0] - p[0], q[1] - p[1]]);
        let spot = |t: f64| [a + p[0] + (q[0] - p[0]) * t, v + p[1] + (q[1] - p[1]) * t];
        let m = js::max(1., js::round(run / 3.));
        for i in js::range_to(0., m) {
            let [x, u] = spot(i / m);
            f.box_(Mat::PAINT, x, u, y + 0.4, 0.09, 0.8, 0.09, IRON);
        }
        let [x, u] = spot(0.5);
        let long = q[0] != p[0];
        f.box_(Mat::PAINT, x, u, y + 0.17, if long { run } else { 0.07 }, 0.3, if long { 0.07 } else { run }, IRON);
        let n = js::round(run / 0.25);
        for (base, turn) in [(0.5, 0.), (0.68, 1.2)] {
            let wave = |i: f64| {
                let [x, u] = spot(i / n);
                [x, u, y + base + 0.06 * js::sin(i / n * run * 2.6 + turn)]
            };
            for i in js::range(0., n) {
                f.rod(wave(i), wave(i + 1.), 0.028, IRON);
            }
        }
    }
    let stone = |x: [f64; 2], u: f64, h: [f64; 2]| f.slab(Mat::GRANITE, [a + x[0], a + x[1]], [v - u, v + u], [y + h[0], y + h[1]], GRANITE);
    stone([-3., 3.05], 0.62, [0.24, 0.34]);
    // Frame, side tanks, cab with its roof, boiler, domes and chimney.
    stone([-2.75, 2.7], 0.5, [0.78, 1.]);
    stone([-1.55, 1.35], 0.56, [1., 1.95]);
    stone([-2.7, -1.6], 0.58, [1., 2.05]);
    stone([-2.7, -2.5], 0.58, [2.05, 2.6]);
    stone([-1.75, -1.6], 0.58, [2.05, 2.6]);
    stone([-2.85, -1.45], 0.64, [2.58, 2.68]);
    let across = |x0: f64, x1: f64, h: f64, r: f64| {
        // A drum lying along the engine, from flat staves.
        let n = 12.;
        for i in js::range(0., n) {
            let (s, t) = (i / n * 2. * PI, (i + 1.) / n * 2. * PI);
            let p = |x: f64, t: f64| [a + x, v + r * js::sin(t), y + h + r * js::cos(t)];
            f.quad(Mat::GRANITE, [p(x0, s), p(x1, s), p(x1, t), p(x0, t)], GRANITE, 1.);
            f.quad(Mat::GRANITE, [p(x1, s), p(x1, t), [a + x1, v, y + h], [a + x1, v, y + h]], GRANITE, 1.);
        }
    };
    across(1.3, 2.62, 1.62, 0.43);
    across(2.62, 2.7, 1.62, 0.36);
    for (x, r, low, high) in [(-0.95, 0.24, 1.9, 2.35), (0.35, 0.27, 1.9, 2.4), (2.25, 0.13, 1.95, 2.85), (2.25, 0.19, 2.8, 2.95)] {
        f.pole(Mat::GRANITE, a + x, v, [y + low, y + high], r, GRANITE);
    }
    for (x, r) in [(-1.95, 0.4), (-0.6, 0.4), (0.7, 0.4), (2.2, 0.29)] {
        for u in [-0.5, 0.5] {
            let hub = [a + x, v + u, y + 0.34 + r];
            let n = 14.;
            let rim = |t: f64, k: f64| [hub[0] + k * r * js::cos(t), hub[1], hub[2] + k * r * js::sin(t)];
            for i in js::range(0., n) {
                let (s, t) = (i / n * 2. * PI, (i + 1.) / n * 2. * PI);
                f.rod(rim(s, 0.92), rim(t, 0.92), 0.05, 0xbbb8ae);
                if i % 2. == 0. {
                    f.rod(hub, rim(s, 0.9), 0.028, 0xbbb8ae);
                }
            }
        }
    }
    for u in [-0.62, 0.62] {
        f.rod([a - 1.95, v + u, y + 0.66], [a + 0.9, v + u, y + 0.72], 0.035, 0xb0ada3);
    }
    let words = cut_letters(f.b, "incheon-engine", [768., 96.], &[("한국철도 탄생역", 0.5, 0.78, 0.02, 0x2b2927)]);
    f.sign(words, a - 0.1, v + 0.57, y + 1.32, 2.4, 0.3);
}
