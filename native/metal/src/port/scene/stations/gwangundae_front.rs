//! Gwangundae (119) from its street in the west: photographs of 2019-20 and
//! 2024 in the landscape archive of Seoul and an undated older one.
//!
//! A long two-storey building clad in beige plates, with flattened arches along
//! the ground floor and a window over each. A block stands forward in the
//! middle; a row of low shops goes on to the south. The plan is OSM 749687604
//! in map coordinates. Heights are scaled by doors and lorries. The part north
//! of the block is not on any photograph and repeats the rest.
use super::street_face::{StreetFace, board, chord, cut_letters, entrance_board, write};
use crate::canvas::css;
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use crate::scene::platform_finish::ROOF_DECK;

const PANEL: Mat = mat("front-panel");
const TILE: u32 = 0xbfb5a2;
const JOINT: u32 = 0x8f8677;
const PANE: u32 = 0x4c5a5c;
const FRAME: u32 = 0x3b3a38;
const NAVY: u32 = 0x27365f;
/// Under the building, for ground that falls away.
const LOW: f64 = -1.5;
const TOP: f64 = 9.2;
const DEEP: f64 = -19.4;
/// Half of the straight front, and the block standing forward.
const HALF_FRONT: f64 = 53.4;
const BLOCK: [f64; 2] = [-19., 2.2];
const FORWARD: f64 = 5.9;
/// Sill and head of the upper windows, head of the arches.
const UPPER: [f64; 2] = [5.7, 7.3];
const ARCH: f64 = 4.3;

fn west(t: f64) -> Frame {
    chord([7343.4, -6462.9], [7379.3, -6361.9], t)
}
fn south(t: f64) -> Frame {
    chord([7379.3, -6361.9], [7397.7, -6368.6], t)
}
pub fn gwangundae_front(b: &Batch) {
    b.on_axis(west, || {
        if let Some(f) = StreetFace::on_map(b) {
            long_side(&f);
            shops(&f);
            square(&f);
        }
    });
    b.on_axis(south, || {
        if let Some(f) = StreetFace::on_map(b) {
            end(&f);
        }
    });
}
/// Wall in square plates, its face at `v`.
fn plates(f: &StreetFace, [p, q]: [f64; 2], v: f64, [low, high]: [f64; 2]) {
    f.slab(PANEL, [p, q], [v - 0.4, v], [low, high], TILE);
    for y in js::upto(js::ceil(low / 0.9) * 0.9, high - 0.05, 0.9) {
        f.slab(Mat::BASE, [p, q], [v, v + 0.01], [y - 0.012, y + 0.012], JOINT);
    }
    for a in js::upto(p + 1.3, q - 0.2, 1.3) {
        f.slab(Mat::BASE, [a - 0.012, a + 0.012], [v, v + 0.01], [low, high], JOINT);
    }
}
/// One bay: arch below, window above, wall around both.
fn bay(f: &StreetFace, [p, q]: [f64; 2], v: f64, below: Below) {
    let pier = 0.55;
    let (l, r) = (p + pier, q - pier);
    for side in [[p, l], [r, q]] {
        plates(f, side, v, [LOW, ARCH]);
    }
    // Round shoulders of the flattened arch.
    let round = 1.;
    for i in js::range(0., 6.) {
        let w = round * (i + 0.5) / 6.;
        let rise = round - js::sqrt(round * round - (round - w) * (round - w));
        for [x, z] in [[l + round * i / 6., l + round * (i + 1.) / 6.], [r - round * (i + 1.) / 6., r - round * i / 6.]] {
            f.slab(PANEL, [x, z], [v - 0.4, v], [ARCH - rise, ARCH], TILE);
        }
    }
    match below {
        Below::Glass => f.glazing([l, r], v - 0.3, [0.4, ARCH], [1.4, 1.95], PANE, FRAME),
        Below::Shop(color) => {
            f.glazing([l, r], v - 0.3, [0.4, 2.8], [1.4, 2.4], PANE, FRAME);
            f.slab(Mat::PAINT, [l, r], [v - 0.35, v - 0.12], [2.8, ARCH], color);
        }
        Below::Doors => {
            f.doorway([l + 0.2, r - 0.2], v - 0.3, 2.5, 0x6d7274);
            f.glazing([l, r], v - 0.3, [2.55, ARCH], [1.4, 1.75], PANE, FRAME);
        }
        Below::Shutter => {
            f.slab(Mat::STEEL, [l, r], [v - 0.35, v - 0.25], [LOW, ARCH], 0x7d8894);
            for y in js::upto(0.3, ARCH - 0.1, 0.3) {
                f.slab(Mat::BASE, [l, r], [v - 0.25, v - 0.235], [y - 0.01, y + 0.01], 0x5d666f);
            }
        }
    }
    // Plinth under the glass, or the threshold.
    let sill = if matches!(below, Below::Doors) { 0. } else { 0.4 };
    f.slab(PANEL, [l, r], [v - 0.4, v - 0.1], [LOW, sill], 0x8d877c);
    plates(f, [p, q], v, [ARCH, UPPER[0]]);
    upper(f, [p, q], v, 0.95);
}
/// Window in a strip of wall, `edge` metres of wall at each side.
fn upper(f: &StreetFace, [p, q]: [f64; 2], v: f64, edge: f64) {
    plates(f, [p, p + edge], v, UPPER);
    plates(f, [q - edge, q], v, UPPER);
    f.glazing([p + edge, q - edge], v - 0.16, UPPER, [1.15, 1.6], PANE, FRAME);
    f.slab(PANEL, [p + edge, q - edge], [v - 0.3, v + 0.05], [UPPER[0] - 0.08, UPPER[0]], 0xa79d8b);
}
#[derive(Clone, Copy)]
enum Below {
    Glass,
    Shop(u32),
    Doors,
    Shutter,
}
fn long_side(f: &StreetFace) {
    let b = f.b;
    let [left, right] = BLOCK;
    // Eight bays to the right of the block; the second and third let people in.
    let n = 8.;
    let w = (HALF_FRONT - right) / n;
    for i in js::range(0., n) {
        let below = match i as i32 {
            0 => Below::Shop(0x9c3b34),
            1 | 2 => Below::Doors,
            4 => Below::Shop(0x33507f),
            _ => Below::Glass,
        };
        bay(f, [right + w * i, right + w * (i + 1.)], 0., below);
    }
    plates(f, [right, HALF_FRONT], 0., [UPPER[1], TOP]);
    let n = 5.;
    let w = (left + HALF_FRONT) / n;
    for i in js::range(0., n) {
        bay(f, [-HALF_FRONT + w * i, -HALF_FRONT + w * (i + 1.)], 0., Below::Shutter);
    }
    plates(f, [-HALF_FRONT, left], 0., [UPPER[1], TOP]);
    // The block: closed below, taller, its sides back to the front.
    let tall = 11.2;
    let w = (right - left) / 3.;
    for i in js::range(0., 3.) {
        bay(f, [left + w * i, left + w * (i + 1.)], FORWARD, Below::Shutter);
    }
    plates(f, [left, right], FORWARD, [UPPER[1], tall]);
    for a in [left, right - 0.4] {
        f.slab(PANEL, [a, a + 0.4], [-9., FORWARD - 0.4], [LOW, tall], TILE);
    }
    f.slab(PANEL, [left, right], [-9., -8.6], [TOP - 0.6, tall], TILE);
    roof(f, [left, right], [-9., FORWARD], tall);
    // Back and the end towards Wolgye, roof with its parapet.
    f.slab(PANEL, [-HALF_FRONT, HALF_FRONT], [DEEP, DEEP + 0.4], [LOW, TOP], TILE);
    for a in js::upto(-HALF_FRONT + 2., HALF_FRONT - 3., 6.4) {
        for y in [1.4, 5.7] {
            f.slab(f.glass(), [a, a + 3.6], [DEEP - 0.04, DEEP], [y, y + 1.5], PANE);
        }
    }
    f.slab(PANEL, [-HALF_FRONT, -HALF_FRONT + 0.4], [DEEP, -0.4], [LOW, TOP], TILE);
    roof(f, [-HALF_FRONT, HALF_FRONT], [DEEP, 0.], TOP);
    // Board over the way in, and one on legs upon the roof.
    let sign = entrance_board(b, "gwangundae-way-in", &[("119", "#2a62b8")], ["광운대", "Kwangwoon Univ.", "光云大"], "2");
    let mid = right + (HALF_FRONT - right) / 4.;
    f.box_(Mat::PAINT, mid, 0.08, 3.05, 6.2, 0.74, 0.16, 0x1d4f9e);
    f.sign(sign, mid, 0.17, 3.05, 6., 0.6875);
    let name = board(b, "gwangundae-roof", [768., 320.], 0.5, |p, w, h| {
        p.set_fill_style(css("#2467ad"));
        p.fill_rect(0., 0., w, h);
        write(p, "광운대역", [w * 0.12, h * 0.36], h * 0.42, "#ffffff", w * 0.76);
        write(p, "Kwangwoon Univ. Station", [w * 0.12, h * 0.68], h * 0.14, "#ffffff", w * 0.76);
        write(p, "光云大驛", [w * 0.38, h * 0.87], h * 0.12, "#ffffff", w * 0.3);
    });
    f.box_(Mat::PAINT, mid, -1.2, TOP + 1.85, 5., 2.1, 0.3, 0x2467ad);
    f.sign(name, mid, -1.04, TOP + 1.85, 4.9, 2.04);
    for a in [-1.8, 0., 1.8] {
        f.pole(Mat::STEEL, mid + a, -1.2, [TOP - 0.3, TOP + 0.85], 0.06, 0xc2c6c8);
    }
}
fn roof(f: &StreetFace, [p, q]: [f64; 2], [u, v]: [f64; 2], top: f64) {
    let y = top - 0.5;
    f.quad(ROOF_DECK, [[p, u, y], [q, u, y], [q, v, y], [p, v, y]], 0x6f8a78, 2.4);
    f.slab(PANEL, [p, q], [v - 0.45, v + 0.03], [top - 0.06, top + 0.04], 0xa79d8b);
}
/// Short side towards Seokgye with the name in letters.
fn end(f: &StreetFace) {
    let half = (js::abs(DEEP) - 0.1) / 2.;
    plates(f, [-half, half], 0., [LOW, UPPER[0]]);
    let w = half / 2.;
    for i in js::range(0., 4.) {
        upper(f, [-half + w * i, -half + w * (i + 1.)], 0., 0.35);
    }
    plates(f, [-half, half], 0., [UPPER[1], TOP + 1.3]);
    let name = cut_letters(f.b, "gwangundae-letters", [1024., 288.], &[
        ("광운대역", 0.36, 0.62, 0.12, NAVY),
        ("Kwangwoon Univ. Station", 0.86, 0.2, 0.02, NAVY),
    ]);
    f.letters(name, -half + 5.4, 0.16, 9.1, 7.4, 2.08, 0.12);
    // Glass porch beside the shops.
    let bay = [-half + 0.3, -half + 5.];
    f.slab(PANEL, [bay[0], bay[1]], [0., 3.], [3.05, 3.4], 0xe2e2dc);
    f.doorway([bay[0] + 0.3, bay[1] - 0.3], 0.1, 2.5, 0xc2c6c6);
    f.glazing([bay[0] + 0.3, bay[1] - 0.3], 0.1, [2.55, 3.05], [1.3, 0.5], PANE, 0xc2c6c6);
    for a in bay {
        f.pole(Mat::STEEL, a, 2.8, [LOW, 3.05], 0.07, 0xd8dbdb);
    }
    // Board of way in 1 along the edge of its roof (#31390).
    let sign = entrance_board(f.b, "gwangundae-way-in-1", &[("119", "#2a62b8")], ["광운대", "Kwangwoon Univ.", "光云大"], "1");
    let mid = (bay[0] + bay[1]) / 2.;
    f.box_(Mat::PAINT, mid, 3.04, 3.22, 4.5, 0.56, 0.1, 0x1d4f9e);
    f.sign(sign, mid, 3.1, 3.22, 4.4, 0.504);
}
/// Low shops towards Seokgye under a blue fascia with a green edge.
fn shops(f: &StreetFace) {
    let (p, q, u, v, top) = (HALF_FRONT + 0.2, 91., -18.6, -5.8, 3.9);
    f.slab(PANEL, [p, q], [u, u + 0.3], [LOW, top], 0xcfcabd);
    f.slab(PANEL, [q - 0.3, q], [u, v], [LOW, top], 0xcfcabd);
    f.quad(ROOF_DECK, [[p, u, top], [q, u, top], [q, v + 1., top], [p, v + 1., top]], 0x7d9486, 2.4);
    f.slab(Mat::PAINT, [p, q], [v + 0.9, v + 1.1], [2.75, top], 0x1f6fb8);
    f.slab(Mat::PAINT, [p, q], [v + 0.8, v + 1.25], [top, top + 0.12], 0x4d7566);
    f.slab(Mat::DIM, [p, q], [v - 0.6, v - 0.4], [2.62, 2.7], 0xf3efdf);
    let n = 7.;
    let w = (q - p) / n;
    for i in js::range(0., n) {
        let a = p + w * i;
        f.glazing([a + 0.2, a + w - 0.2], v, [0.3, 2.7], [1.3, 2.4], 0x586a6c, 0x8d9698);
        f.slab(PANEL, [a - 0.2, a + 0.2], [v - 0.2, v + 0.1], [LOW, 2.75], 0xc9c3b4);
    }
    let name = cut_letters(f.b, "gwangundae-shops", [1024., 160.], &[("역 앞 마트", 0.5, 0.72, 0.2, 0xffffff)]);
    for a in [p + 9.5, q - 9.5] {
        f.letters(name, a, v + 1.16, 3.32, 6.4, 1., 0.05);
    }
}
/// Pavement, the white sail over a small stage, posts and trees by the lane.
fn square(f: &StreetFace) {
    let [left, right] = BLOCK;
    f.pave(Mat::TILE, [-HALF_FRONT, left], [0., 9.6], 0x9b9891, 1.2, 0.);
    f.pave(Mat::TILE, [left, right], [FORWARD, 9.6], 0x9b9891, 1.2, 0.);
    f.pave(Mat::TILE, [right, HALF_FRONT], [0., 9.6], 0x9b9891, 1.2, 0.);
    f.pave(Mat::TILE, [HALF_FRONT, 91.], [-5.8, 4.], 0x9b9891, 1.2, 0.);
    f.pave(Mat::PAINT, [-HALF_FRONT, HALF_FRONT], [9.35, 9.5], 0xd9a52c, 1., 0.012);
    for a in js::upto(-48., 53., 3.4) {
        if f.free(a, 9., 0.5) {
            let y = f.ground(a, 9.);
            f.pole(Mat::PAINT, a, 9., [y, y + 0.85], 0.075, 0x274a86);
            for h in [0.45, 0.68] {
                f.pole(Mat::PAINT, a, 9., [y + h, y + h + 0.1], 0.079, 0xe0b32e);
            }
        }
    }
    for i in js::range(0., 8.) {
        let (a, v) = (16. + 5. * i, 7.);
        if f.free(a, v, 1.2) {
            let p = f.at(a, v, f.ground(a, v));
            crate::scene::seoul_facades::tree(f.b, p.x, p.y, p.z, 6.4, &random(119. + i), 4., false);
        }
    }
    // Stage with a sail on four posts.
    let ([p, q], [u, v]) = ([4.4, 11.6], [2.6, 7.2]);
    let y = f.ground((p + q) / 2., (u + v) / 2.);
    f.slab(Mat::BASE, [p, q], [u, v], [y, y + 0.55], 0x2b2b2c);
    f.slab(Mat::BASE, [q, q + 0.9], [4., 5.6], [y, y + 0.28], 0x2b2b2c);
    let lift = |a: f64, v2: f64| {
        let (s, t) = ((a - (p + q) / 2.) / (q - p) * 2., (v2 - (u + v) / 2.) / (v - u) * 2.);
        y + 4.35 + 0.55 * s * s - 0.65 * t * t
    };
    let (n, m) = (8., 6.);
    for i in js::range(0., n) {
        for j in js::range(0., m) {
            let at = |i: f64, j: f64| {
                let (a, w) = (p - 0.5 + (q - p + 1.) * i / n, u - 0.4 + (v - u + 0.8) * j / m);
                [a, w, lift(a, w)]
            };
            f.quad(PANEL, [at(i, j), at(i + 1., j), at(i + 1., j + 1.), at(i, j + 1.)], 0xe4e1d8, 2.4);
        }
    }
    for (a, w) in [(p, u), (q, u), (p, v), (q, v)] {
        f.pole(Mat::PAINT, a, w, [y, lift(a, w)], 0.09, 0xe6e6e2);
    }
}
