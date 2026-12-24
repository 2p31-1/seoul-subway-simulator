//! Songnae (150): the bus deck in the north and the arched front in the south.
//!
//! North side, photographs 28823, 26297 and 28840: a deck for buses on round
//! piers with a rounded edge of white panels, the name on a box hung from that
//! edge, and a row of white membrane shells that ends in a long raking tip.
//! The deck follows OSM 1113337742. South side, 25329 (undated, before the
//! rebuilding): five arches of dark glass in frames of pale tiles over a deep
//! canopy. Heights are read off people and buses and are estimates.
use super::street_face::{StreetFace, bent, cut_letters, entrance_board, spaced};
use crate::canvas::{canvas_map, css};
use crate::js;
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::*;
use std::sync::Arc;

const PANEL: Mat = mat("front-panel");
const SKIN: u32 = 0xf1f2ee;
const FASCIA: u32 = 0xd6d9da;
const PIPE: u32 = 0xe6e0cc;

/// `f` stands on the inner edge of the deck, in the middle of its length.
pub fn songnae_deck(f: &StreetFace, half: f64, deep: f64) {
    let b = f.b;
    let floor = 6.6;
    // Rounded ends in plan, as on the map.
    let edge = |a: f64| {
        let t = js::max(0., (js::abs(a) - half + 14.) / 14.);
        deep - 15. * t * t
    };
    let step = 4.;
    let n = js::round(2. * half / step);
    for i in js::range(0., n) {
        let (p, q) = (-half + 2. * half * i / n, -half + 2. * half * (i + 1.) / n);
        for (y, color) in [(floor, 0x5d6063), (floor - 0.35, 0x8d8a83)] {
            f.quad(Mat::CEMENT, [[p, 0., y], [q, 0., y], [q, edge(q), y], [p, edge(p), y]], color, 3.);
        }
        // Girders under the deck.
        let m = (p + q) / 2.;
        f.slab(Mat::CEMENT, [m - 0.35, m + 0.35], [0.3, edge(m) - 0.6], [floor - 1.5, floor - 0.35], 0x8a877f);
    }
    for v in [deep * 0.3, deep * 0.72] {
        f.slab(Mat::CEMENT, [-half + 8., half - 8.], [v - 0.8, v + 0.8], [floor - 2.3, floor - 1.4], 0x807d76);
    }
    // Edge of white panels, round in section.
    let shape = [[0.05, -1.55], [0.5, -1.35], [0.82, -0.85], [0.9, -0.2], [0.78, 0.4], [0.45, 0.85], [0.05, 0.95]];
    for w in shape.windows(2) {
        let (g, h) = (w[0], w[1]);
        let n = js::round(2. * half / 2.);
        for i in js::range(0., n) {
            let (p, q) = (-half + 2. * i, -half + 2. * (i + 1.));
            f.quad(PANEL, [[p, edge(p) + g[0], floor + g[1]], [q, edge(q) + g[0], floor + g[1]], [q, edge(q) + h[0], floor + h[1]], [p, edge(p) + h[0], floor + h[1]]], FASCIA, 2.);
            f.rod([p, edge(p) + g[0] + 0.01, floor + g[1]], [p, edge(p) + h[0] + 0.01, floor + h[1]], 0.014, 0x9a9fa1);
        }
    }
    bent(f, Mat::BASE, [-half, half], 2., &edge, &[(floor - 0.86, floor - 0.83, 0x9a9fa1, 0.835), (floor + 0.39, floor + 0.42, 0x9a9fa1, 0.79)]);
    for i in js::range_to(0., half) {
        let a = -half + 2. * i;
        f.pole(Mat::PAINT, a, edge(a) - 0.1, [floor + 0.9, floor + 1.9], 0.04, 0xc6cbcc);
        if i > 0. {
            for y in [1.45, 1.9] {
                f.rod([a - 2., edge(a - 2.) - 0.1, floor + y], [a, edge(a) - 0.1, floor + y], 0.04, 0xc6cbcc);
            }
        }
    }
    for a in js::through(-half + 14., half - 14., (2. * half - 28.) / 5.) {
        for v in [deep * 0.3, deep * 0.72] {
            if f.free(a, v, 2.2) {
                f.pole(Mat::CEMENT, a, v, [f.ground(a, v) - 0.6, floor - 2.3], 1.15, 0x77766f);
            }
        }
    }
    // Hall wall in the shade of the deck.
    let low = -2.;
    f.slab(PANEL, [-half + 6., half - 6.], [-0.3, 0.], [low, floor - 0.4], 0x8b8982);
    for a in js::upto(-half + 12., half - 16., 13.) {
        f.glazing([a, a + 7.], 0.05, [0.9, 3.3], [1.4, 2.4], 0x56676a, 0xc9cdcc);
    }
    let name = 14.;
    f.doorway([name + 5., name + 9.6], 0.1, 2.7, 0xb7bdbe);
    let gate = entrance_board(b, "songnae-way-in", &[("1", "#3a6fc4")], ["송내", "Songnae", "松內"], "2");
    f.box_(Mat::PAINT, name + 7.3, 0.2, 3.7, 6.2, 0.72, 0.16, 0x1d4f9e);
    f.sign(gate, name + 7.3, 0.29, 3.7, 6.1, 0.7);
    // Box with the name on the edge.
    let v = edge(name) + 1.05;
    f.slab(PANEL, [name - 5.6, name + 5.6], [v - 1., v], [floor - 2.7, floor + 0.2], 0xdfe2e2);
    for y in [floor - 1.7, floor - 0.75] {
        f.slab(Mat::BASE, [name - 5.6, name + 5.6], [v, v + 0.01], [y - 0.012, y + 0.012], 0x9a9fa1);
    }
    let big = cut_letters(b, "songnae-letters", [1024., 224.], &[("송내역", 0.5, 0.86, 0.9, 0x43549c)]);
    f.letters(big, name, v + 0.24, floor + 0.2, 8.6, 1.88, 0.16);
    let small = cut_letters(b, "songnae-letters-small", [1024., 288.], &[("Songnae   Station", 0.27, 0.36, 0.08, 0x43549c), ("松内站      ソンネ駅", 0.74, 0.32, 0.02, 0x43549c)]);
    f.letters(small, name, v + 0.1, floor - 1.72, 7.6, 2.14, 0.06);
    membrane(f, half, deep * 0.46, floor);
    // Light masts on the square.
    for (a, v, high) in [(name + 12., deep + 9., 27.), (name - 20., deep + 10., 20.), (name + 40., deep + 8., 20.)] {
        if !f.free(a, v, 1.) {
            continue;
        }
        let y = f.ground(a, v);
        f.pole(Mat::STEEL, a, v, [y, y + high], 0.24, 0xa9b3b7);
        f.pole(Mat::STEEL, a, v, [y, y + 0.5], 0.5, 0xa9b3b7);
        f.pole(Mat::STEEL, a, v, [y + 5.2, y + 5.6], 0.75, 0xd3d6d3);
        f.pole(Mat::STEEL, a, v, [y + high - 0.4, y + high + 0.3], 0.8, 0x8f9a9f);
    }
    let worn = f.worn();
    f.pave(worn, [-half + 4., half - 4.], [0.4, deep + 13.], 0xaeaca5, 3., 0.);
    f.pave(Mat::PAINT, [-half + 14., half - 14.], [deep + 3.6, deep + 4.1], 0xc79a3a, 2., 0.012);
}

/// Shells of membrane, each rising to its western rim, on trumpets of pipe.
fn membrane(f: &StreetFace, half: f64, mid: f64, floor: f64) {
    let count = 9.;
    let (from, to) = (-half + 4., half - 20.);
    let bay = (to - from) / count;
    let eave = floor + 5.2;
    let reach = |a: f64| 9.6 - 2.4 * js::max(0., js::abs(a) / half - 0.4);
    let sides = 14.;
    let point = |a: f64, t: f64, rise: f64| [a, mid - reach(a) * js::cos(t), eave + rise * js::sin(t)];
    for i in js::range(0., count) {
        let a = from + i * bay;
        for (p, q) in [(0., 0.5), (0.5, 1.08)] {
            for j in js::range(0., sides) {
                let (t, u) = (PI * j / sides, PI * (j + 1.) / sides);
                let rise = |k: f64| 2. + 2.5 * k * k;
                f.quad(Mat::PAINT, [point(a + p * bay, t, rise(p)), point(a + q * bay, t, rise(q)), point(a + q * bay, u, rise(q)), point(a + p * bay, u, rise(p))], SKIN, 2.);
            }
        }
        // Hoop under the high rim, tied across at the eaves.
        let rim = a + 1.04 * bay;
        for j in js::range(0., sides) {
            f.rod(point(rim, PI * j / sides, 4.55), point(rim, PI * (j + 1.) / sides, 4.55), 0.09, PIPE);
        }
        f.rod([rim, mid - reach(rim), eave], [rim, mid + reach(rim), eave], 0.09, PIPE);
        for v in [mid - 4.6, mid + 4.6] {
            trumpet(f, a + bay / 2., v, [floor, eave]);
        }
        for s in [-1., 1.] {
            let (p, q) = (a, a + bay);
            f.rod([p, mid + s * reach(p), eave], [q, mid + s * reach(q), eave], 0.1, PIPE);
            f.rod([p, mid + s * 4.6, eave - 0.1], [q, mid + s * 4.6, eave - 0.1], 0.1, PIPE);
        }
    }
    // The last sheet narrows and climbs to a tip beyond the deck.
    let tip = [half + 8., mid, eave + 7.4];
    for j in js::range(0., sides) {
        let (t, u) = (PI * j / sides, PI * (j + 1.) / sides);
        let half_way = |t: f64| {
            let p = point(to, t, 4.5);
            [(p[0] * 0.55 + tip[0] * 0.45), p[1] * 0.62 + tip[1] * 0.38, p[2] * 0.62 + tip[2] * 0.38 - 0.5]
        };
        f.quad(Mat::PAINT, [point(to, t, 4.5), half_way(t), half_way(u), point(to, u, 4.5)], SKIN, 2.);
        f.quad(Mat::PAINT, [half_way(t), tip, tip, half_way(u)], SKIN, 2.);
    }
    for s in [-1., 1.] {
        let root = [to, mid + s * reach(to), eave];
        f.rod(root, tip, 0.13, PIPE);
        f.rod([to, mid + s * 3., eave - 1.6], [tip[0], tip[1], tip[2] - 0.2], 0.1, PIPE);
        for i in js::range(0., 7.) {
            let at = |k: f64, low: bool| {
                let foot = if low { [to, mid + s * 3., eave - 1.6] } else { root };
                [foot[0] + (tip[0] - foot[0]) * k, foot[1] + (tip[1] - foot[1]) * k, foot[2] + (tip[2] - foot[2]) * k]
            };
            f.rod(at(i / 7., i % 2. == 0.), at((i + 1.) / 7., i % 2. != 0.), 0.06, PIPE);
        }
    }
}
/// Pipes that open upwards like a goblet, with two hoops.
fn trumpet(f: &StreetFace, a: f64, v: f64, [low, high]: [f64; 2]) {
    let n = 8.;
    let ring = |i: f64, r: f64, y: f64| [a + r * js::cos(i * 2. * PI / n), v + r * js::sin(i * 2. * PI / n), y];
    let waist = low + (high - low) * 0.42;
    f.pole(Mat::STEEL, a, v, [low, waist], 0.3, PIPE);
    for i in js::range(0., n) {
        f.rod(ring(i, 0.28, waist), ring(i, 1.7, high), 0.055, PIPE);
        for (r, y) in [(0.85, waist + (high - waist) * 0.42), (1.7, high)] {
            f.rod(ring(i, r, y), ring(i + 1., r, y), 0.05, PIPE);
        }
    }
}

/// Arched front towards the old square. `top` is the roof behind it.
pub fn songnae_south(f: &StreetFace, half: f64, top: f64) {
    let b = f.b;
    let low = -2.;
    let tile = 0xcfd0cc;
    f.slab(PANEL, [-half, half], [-0.4, 0.], [low, top - 0.4], 0xc3c4bf);
    for y in js::upto(0.8, top - 0.6, 0.8) {
        f.slab(Mat::BASE, [-half, half], [0., 0.01], [y - 0.012, y + 0.012], 0x9fa19c);
    }
    let sill = 4.9;
    // Middle, half width, crown and whether the corner is round on one side only.
    for (m, w, high, lean) in [(-17.6, 4.2, 10.2, -1.), (17.6, 4.2, 10.2, 1.), (-9., 4.6, 12.4, -1.), (9., 4.6, 12.4, 1.), (0., 4.6, 16.6, 0.)] {
        let round = if lean == 0. { w } else { 3.4 };
        let foot = high - round;
        let n = 12.;
        // Upper outline from left to right.
        let mut line: Vec<[f64; 2]> = vec![];
        for i in js::range_to(0., n) {
            let t = PI * (1. - i / n);
            let x = if lean == 0. {
                m + w * js::cos(t)
            } else if js::cos(t) * lean > 0. {
                m + lean * (w - round) + round * js::cos(t)
            } else {
                m - lean * w
            };
            line.push([x, if lean == 0. || js::cos(t) * lean > 0. { foot + round * js::sin(t) } else { high }]);
        }
        let out = if lean == 0. { 1.1 } else { 0.7 };
        f.slab(PANEL, [m - w - 0.5, m + w + 0.5], [0., out - 0.35], [low, js::min(foot, top)], 0xb5b8b4);
        for p in line.windows(2) {
            let ([x, y], [z, h]) = (p[0], p[1]);
            if js::abs(z - x) > 0.001 {
                f.quad(Mat::STEEL, [[x, out - 0.3, sill], [z, out - 0.3, sill], [z, out - 0.3, h], [x, out - 0.3, y]], 0x4a5f60, 1.);
                f.quad(PANEL, [[x, out, y], [z, out, h], [z, -0.4, h], [x, -0.4, y]], tile, 1.);
            }
            f.rod([x, out - 0.1, y], [z, out - 0.1, h], 0.4, tile);
        }
        for s in [-1., 1.] {
            let high = if lean == 0. || s == lean { foot } else { high };
            f.slab(PANEL, [m + s * w - 0.42, m + s * w + 0.42], [0., out + 0.1], [low, high], tile);
        }
        // Mullions, cut at the arch.
        for i in js::range(1., 8.) {
            let x = m - w + 2. * w * i / 8.;
            let y = line.windows(2).find(|p| x >= p[0][0] && x <= p[1][0]).map_or(high, |p| {
                let k = (x - p[0][0]) / js::max(0.001, p[1][0] - p[0][0]);
                p[0][1] + (p[1][1] - p[0][1]) * k
            });
            f.slab(Mat::PAINT, [x - 0.04, x + 0.04], [out - 0.28, out - 0.18], [sill, y], 0x93a09e);
        }
        for y in js::upto(sill + 1.2, foot + 0.1, 1.2) {
            f.slab(Mat::PAINT, [m - w, m + w], [out - 0.28, out - 0.18], [y - 0.04, y + 0.04], 0x93a09e);
        }
    }
    // Deep canopy on posts, the way in behind it.
    f.slab(Mat::BASE, [-15., 15.], [0., 5.2], [4., 4.75], 0x8b8379);
    f.slab(Mat::BASE, [-15.2, 15.2], [5.2, 5.5], [3.9, 4.85], 0x9a9186);
    for a in [-14., -4.8, 4.8, 14.] {
        f.pole(Mat::STEEL, a, 4.6, [low, 4.], 0.22, 0x8d8f8e);
    }
    let gate = entrance_board(b, "songnae-south-way-in", &[("1", "#3a6fc4")], ["송내", "Songnae", "松內"], "1");
    f.box_(Mat::PAINT, 0., 5.6, 4.4, 9., 0.9, 0.14, 0x1d4f9e);
    f.sign(gate, 0., 5.69, 4.4, 8.6, 0.86);
    for [a, z] in [[-13., -9.], [-4., 0.], [0.2, 4.2], [9., 13.]] {
        f.doorway([a, z], 1.2, 2.7, 0xb7bdbe);
    }
    // Green letters lean outwards along the crown and stand on a lattice that
    // follows the arch.
    f.letters(crown_letters(b), 0., 0.9, 17.7, 12., 3.8, 0.12);
    let worn = f.worn();
    f.pave(worn, [-half - 6., half + 6.], [0.2, 24.], 0xa89f95, 3., 0.);
}

/// Name bent along the middle arch, whose centre lies 4.6 m under the crown.
/// The picture shows 12 m by 3.8 m, from 15.8 m to 19.6 m above the paving.
fn crown_letters(b: &Batch) -> Mat {
    const KEY: Mat = mat("songnae-crown");
    if !b.kit.has(KEY) {
        let map = canvas_map(1200., 380., |p, w, h| {
            p.clear_rect(0., 0., w, h);
            // Pixels per metre, and the centre of the arch below the picture.
            let (k, x, y) = (100., w / 2., (19.6 - 12.) * 100.);
            let at = |r: f64, t: f64| (x + r * k * js::sin(t), y - r * k * js::cos(t));
            p.set_stroke_style(css("#2f6f59"));
            p.set_line_width(9.);
            for r in [5.15, 5.42, 5.7] {
                p.begin_path();
                for i in js::range_to(0., 24.) {
                    let (u, v) = at(r, -0.62 + 1.24 * i / 24.);
                    if i == 0. { p.move_to(u, v) } else { p.line_to(u, v) }
                }
                p.stroke();
            }
            for i in js::range_to(0., 30.) {
                let t = -0.62 + 1.24 * i / 30.;
                let ((u, v), (s, q)) = (at(5., t), at(5.75, t));
                p.begin_path();
                p.move_to(u, v);
                p.line_to(s, q);
                p.stroke();
            }
            p.set_fill_style(css("#2f7a5c"));
            for (i, t) in ["송", "내", "역"].into_iter().enumerate() {
                let turn = (i as f64 - 1.) * 0.56;
                let (u, v) = at(6.5, turn);
                p.save();
                p.translate(u, v);
                p.rotate(turn);
                spaced(p, t, [0., 0.], 135., 0., 200.);
                p.restore();
            }
        });
        b.kit.set("songnae-crown", Material { map: Some(Arc::new(map)), alpha_test: 0.5, roughness: 0.55, ..Material::standard() });
    }
    b.own_sign(KEY);
    KEY
}
