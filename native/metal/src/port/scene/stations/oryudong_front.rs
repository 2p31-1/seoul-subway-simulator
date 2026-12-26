//! Oryu-dong (144) from Seohaean-ro in the south, photographs 1410, 1085,
//! 19548, 21435, 27061 and 30901.
//!
//! A lift tower of patterned glass in the middle, and on both sides a stair
//! behind green glass that falls outwards along a pink band, under red tiled
//! roofs in four steps. Shops stand below the upper half, and each end opens
//! under a round white canopy. The plan is the southern arm of OSM 311725629.
//! The shares of the parts are read from 21435; the stair is as high as the
//! hall of the app, about 1.5 m more than the photograph shows. The boards of
//! the shops are left blank.
//!
//! In the north the same stair falls to the west only, to way in 3, and a long
//! white corridor on trestles runs east to the deck of the park (1067, 1085,
//! 19535). It is seen from the air only: its windows are a guess, and the glass
//! lift beside it is not built.
use super::street_face::{StreetFace, chord, entrance_board};
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const PINK: u32 = 0xc99a8b;
const PALE: u32 = 0xc3c5c4;
const TILES: u32 = 0x7a4038;
const GREEN: u32 = 0x2f6f5c;
const PANE: u32 = 0x4b8f82;
const SHEET: u32 = 0xdcdedb;
const HALF: f64 = 31.9;
const DEEP: f64 = -5.3;
/// Head and foot of the stairs from the middle.
const HEAD: f64 = 4.6;
const FOOT: f64 = 24.8;
/// Length of a step of the roofs and the drop to the next.
const STEP: f64 = 6.9;
const DROP: f64 = 1.6;

fn axis(t: f64) -> Frame {
    chord([-11829.4, 8007.7], [-11768., 7990.3], t)
}
/// The northern gallery, its middle where the passage from the hall arrives.
fn north(t: f64) -> Frame {
    chord([-11793., 7904.3], [-11850.8, 7920.3], t)
}
/// `floor` is the level of the hall over the tracks.
pub fn oryudong_front(b: &Batch, floor: f64) {
    b.on_axis(axis, || {
        let Some(f) = StreetFace::on_map(b) else { return };
        let high = floor - f.level;
        for (s, exit) in [(-1., "2"), (1., "1")] {
            wing(&f, s, high);
            shops(&f, s, high);
            end(&f, s, exit);
        }
        middle(&f, high);
        tower(&f, high);
        let worn = f.worn();
        f.pave(worn, [-HALF - 5., HALF + 5.], [DEEP, 8.], 0xb1a89d, 2.4, 0.01);
    });
    b.on_axis(north, || {
        let Some(f) = StreetFace::on_map(b) else { return };
        let high = floor - f.level;
        // Longer than those in the south.
        wing(&f, 1.18, high);
        end(&f, 1.18, "3");
        middle(&f, high);
        corridor(&f, high, high + 1.43);
    });
}
/// Closed bridge from the landing to the park, `far` its floor at the end.
fn corridor(f: &StreetFace, high: f64, far: f64) {
    let (from, to, n) = (-HEAD, -66., 12.);
    let x = |i: f64| from + (to - from) * i / n;
    let y = |i: f64| high + (far - high) * i / n;
    for i in js::range(0., n) {
        let (a, z, p, q) = (x(i), x(i + 1.), y(i), y(i + 1.));
        for w in [0., DEEP] {
            for (low, up, key, color) in [(-0.8, 1.1, PANEL, SHEET), (1.1, 2.2, f.glass(), PANE), (2.2, 3.1, PANEL, SHEET)] {
                f.quad(key, [[a, w, p + low], [z, w, q + low], [z, w, q + up], [a, w, p + up]], color, 2.4);
            }
            for o in [0., 0.5] {
                let (u, h) = (a + (z - a) * o, p + (q - p) * o);
                f.rod([u, w, h + 1.1], [u, w, h + 2.2], 0.07, SHEET);
            }
        }
        for (o, color) in [(-0.8, 0xb5b7b4), (0., 0xa8a6a0), (2.9, 0xd8d9d5)] {
            f.quad(PANEL, [[a, 0., p + o], [z, 0., q + o], [z, DEEP, q + o], [a, DEEP, p + o]], color, 2.4);
        }
        f.quad(PANEL, [[a, 0.3, p + 3.1], [z, 0.3, q + 3.1], [z, DEEP / 2., q + 3.7], [a, DEEP / 2., p + 3.7]], 0x9c2f3a, 2.4);
        f.quad(PANEL, [[a, DEEP - 0.3, p + 3.1], [z, DEEP - 0.3, q + 3.1], [z, DEEP / 2., q + 3.7], [a, DEEP / 2., p + 3.7]], 0x9c2f3a, 2.4);
        // Trestles where the ground lies well below.
        if i > 0. && i % 2. == 0. {
            for w in [-0.4, DEEP + 0.4] {
                let foot = f.ground(a, w);
                if p - foot > 2.5 && f.free(a, w, 0.6) {
                    f.box_(PANEL, a, w, (foot + p - 1.3) / 2., 0.35, p - 0.3 - foot, 0.35, SHEET);
                }
            }
        }
    }
    f.quad(PANEL, [[to, 0., far + 2.3], [to, DEEP, far + 2.3], [to, DEEP, far + 3.4], [to, 0., far + 3.4]], SHEET, 2.4);
}
fn span(p: f64, q: f64) -> [f64; 2] {
    [js::min(p, q), js::max(p, q)]
}
fn roof(f: &StreetFace, [a, z]: [f64; 2], y: f64) {
    let (u, v, mid) = (0.55, DEEP - 0.35, DEEP / 2.);
    f.quad(PANEL, [[a, u, y], [z, u, y], [z, mid, y + 1.05], [a, mid, y + 1.05]], TILES, 1.2);
    f.quad(PANEL, [[a, v, y], [z, v, y], [z, mid, y + 1.05], [a, mid, y + 1.05]], TILES, 1.2);
    f.quad(PANEL, [[a, u, y - 0.05], [z, u, y - 0.05], [z, v, y - 0.05], [a, v, y - 0.05]], 0xcfd0cb, 2.4);
    f.slab(PANEL, [a, z], [u - 0.06, u + 0.02], [y - 0.24, y + 0.02], SHEET);
    for x in [a, z] {
        f.quad(PANEL, [[x, u, y - 0.05], [x, v, y - 0.05], [x, mid, y + 1.02], [x, mid, y + 1.02]], SHEET, 2.4);
    }
    for x in js::upto(a + 0.6, z, 0.6) {
        f.rod([x, u, y + 0.02], [x, mid, y + 1.07], 0.02, 0x643229);
    }
}
/// Stair behind glass on the side `s`.
fn wing(f: &StreetFace, s: f64, high: f64) {
    let y = |x: f64| high * js::max(0., js::min(1., (FOOT - x) / (FOOT - HEAD)));
    let band = if s < 0. { PINK } else { PALE };
    for i in js::range(0., 4.) {
        let (p, q) = (HEAD - 0.3 + i * STEP, js::min(HEAD - 0.3 + (i + 1.) * STEP, HALF));
        let top = high + 3.5 - i * DROP;
        roof(f, span(s * p, s * q), top);
        // Gable where the roof drops.
        for w in [0.1, DEEP - 0.1] {
            f.box_(PANEL, s * q, w, top / 2. - 0.3, 0.24, top + 0.6, 0.24, if i == 3. { GREEN } else { SHEET });
        }
        f.slab(f.glass(), span(s * q - 0.03, s * q + 0.03), [DEEP, 0.], [js::max(top - DROP, y(q) + 2.4), top], PANE);
        let n = 6.;
        for j in js::range(0., n) {
            let (u, v) = (p + (q - p) * j / n, p + (q - p) * (j + 1.) / n);
            for w in [0., DEEP] {
                let strip = |low: f64, high: [f64; 2], key: Mat, color: u32| {
                    f.quad(key, [[s * u, w, y(u) + low], [s * v, w, y(v) + low], [s * v, w, high[1]], [s * u, w, high[0]]], color, 2.4);
                };
                strip(1., [top, top], f.glass(), PANE);
                strip(-1.7, [y(u) + 1., y(v) + 1.], PANEL, band);
            }
            f.rod([s * u, 0.05, y(u) + 1.], [s * u, 0.05, top], 0.045, GREEN);
            f.rod([s * u, 0.02, y(u) - 1.7], [s * u, 0.02, y(u) + 1.], 0.014, 0x9c7469);
        }
        for h in js::upto(js::ceil(y(q) + 1.4), top - 0.4, 1.35) {
            // A rail starts where the band has fallen below it.
            let from = js::max(p, js::min(q, FOOT - (h - 1.) / high * (FOOT - HEAD)));
            if q - from > 0.3 {
                f.slab(Mat::PAINT, span(s * from, s * q), [0., 0.08], [h - 0.035, h + 0.035], GREEN);
            }
        }
    }
    f.rod([s * HEAD, 0.06, high + 1.], [s * FOOT, 0.06, 1.], 0.06, SHEET);
    // Steps and the underside of the flight.
    let n = js::max(1., js::round(high / 0.17));
    for i in js::range(0., n) {
        let x = FOOT - (FOOT - HEAD) * (i + 0.5) / n;
        f.box_(Mat::BASE, s * x, DEEP / 2., y(x) - 0.05, (FOOT - HEAD) / n + 0.02, 0.3, -DEEP - 0.2, 0xb4afa6);
    }
    f.quad(PANEL, [[s * HEAD, 0., high - 0.6], [s * FOOT, 0., -0.6], [s * FOOT, DEEP, -0.6], [s * HEAD, DEEP, high - 0.6]], 0x9f9d97, 2.4);
}
/// Shops under the upper half of a stair: dark fronts below blank boards.
fn shops(f: &StreetFace, s: f64, high: f64) {
    let far = 18.6;
    let y = |x: f64| high * (FOOT - x) / (FOOT - HEAD) - 1.65;
    let n = 6.;
    for i in js::range(0., n) {
        let (u, v) = (3.8 + (far - 3.8) * i / n, 3.8 + (far - 3.8) * (i + 1.) / n);
        let low = |x: f64| js::min(3.9, js::max(1., y(x)));
        f.quad(PANEL, [[s * u, -0.06, low(u)], [s * v, -0.06, low(v)], [s * v, -0.06, js::max(low(v), y(v))], [s * u, -0.06, js::max(low(u), y(u))]], 0xb9bcba, 2.4);
    }
    f.slab(PANEL, span(s * 3.8, s * 16.), [-0.5, -0.1], [-0.8, 2.7], 0x33312f);
    let colors = if s < 0. { [0xd9d8d0, 0x2f7fb5] } else { [0x2b3036, 0xb23330] };
    for (i, color) in colors.into_iter().enumerate() {
        let p = 4. + i as f64 * 6.2;
        f.slab(PANEL, span(s * p, s * (p + 5.9)), [-0.1, 0.4], [2.7, 3.75], color);
        f.glazing(span(s * (p + 0.3), s * (p + 5.6)), -0.04, [0.2, 2.6], [1.7, 2.4], 0x4a5a5c, 0x8d9494);
    }
    f.slab(PANEL, span(s * 5., s * 8.6), [-0.06, 0.02], [4.3, 5.4], 0x2f5b52);
}
/// Round white canopy over the way in at the end.
fn end(f: &StreetFace, s: f64, exit: &str) {
    let (x, v, r) = (s * HALF, DEEP / 2., 3.35);
    let (low, high) = (3.9, 4.9);
    f.pole(PANEL, x, v, [low, high], r, SHEET);
    f.pole(PANEL, x, v, [low + 0.22, high - 0.2], r + 0.02, 0x1d4f9e);
    f.pole(PANEL, x, v, [high, high + 0.16], r + 0.12, 0xb9b3ad);
    for w in [DEEP + 0.35, -0.35] {
        f.pole(PANEL, x + s * 1.9, w, [-0.6, low], 0.16, SHEET);
    }
    let sign = entrance_board(f.b, &format!("oryudong-way-in-{exit}"), &[("144", "#2a62b8")], ["오류동", "Oryu-dong", "梧柳洞"], exit);
    f.box_(Mat::PAINT, x + s * (r - 0.02), v, (low + high) / 2., 0.14, 0.52, 4.3, 0x1d4f9e);
    f.side_sign(sign, x + s * (r + 0.07), v, (low + high) / 2., 4.2, 0.481, s);
    // Glass over the opening, a low platform with steps before it.
    f.slab(f.glass(), [x - 0.03, x + 0.03], [DEEP, 0.], [high, 6.2], PANE);
    for i in js::range(0., 2.) {
        f.slab(Mat::BASE, span(x, x + s * (2.6 - i * 0.35)), [DEEP + 0.2, -0.2], [-0.5, -0.12 + i * 0.12], 0xaaa69d);
    }
}
/// Landing between the two stairs, with the hipped roof behind the tower.
fn middle(f: &StreetFace, high: f64) {
    let (a, z) = (-HEAD, HEAD);
    f.slab(PANEL, [a, z], [DEEP, 0.], [high - 0.6, high], 0xa6a49e);
    f.slab(PANEL, [a, z], [-0.35, 0.], [high - 1.7, high + 1.], PINK);
    f.glazing([a, z], -0.05, [high + 1., high + 3.5], [1.5, 1.25], PANE, GREEN);
    f.slab(PANEL, [a, z], [-0.5, -0.1], [-0.8, high - 1.7], 0xa7aaa8);
    let (y, o, v) = (high + 4.4, 0.6, DEEP / 2.);
    f.slab(PANEL, [a, z], [DEEP, 0.], [high + 3.5, y], PINK);
    let corners = [[a - o, o], [z + o, o], [z + o, DEEP - o], [a - o, DEEP - o]];
    for i in 0..4 {
        let ([p, u], [q, w]) = (corners[i], corners[(i + 1) % 4]);
        let ridge = |x: f64| js::max(a + 2.4, js::min(z - 2.4, x));
        f.quad(PANEL, [[p, u, y], [q, w, y], [ridge(q), v, y + 1.7], [ridge(p), v, y + 1.7]], TILES, 1.2);
    }
    f.quad(PANEL, corners.map(|[x, v]| [x, v, y]), 0xcfd0cb, 2.4);
}
/// Two shafts side by side, patterned glass on the left and dark on the right.
fn tower(f: &StreetFace, high: f64) {
    let (a, z, u, v, top) = (-3.8, 3.8, 0.7, 5.6, high + 7.6);
    let deck = [high - 0.1, high + 1.3];
    for ([p, q], pane) in [([a, 0.], 0x7f9a80), ([0., z], 0x33505a)] {
        for [low, up] in [[-0.4, deck[0]], [deck[1], top - 1.6]] {
            let pane = if p == 0. && low < 0. { 0x55807a } else { pane };
            f.slab(f.glass(), [p, q], [v - 0.05, v], [low, up], pane);
            let x = if p < 0. { a } else { z };
            f.slab(f.glass(), [x - 0.03, x + 0.03], [u, v], [low, up], pane);
        }
        for x in [p, (p + q) / 2., q] {
            f.box_(PANEL, x, v, top / 2. - 0.2, 0.15, top + 0.4, 0.15, 0xa9b0b0);
        }
    }
    // Dark green twigs printed on the left half.
    for i in 0..5 {
        let y = [1., 3.6, 6.2, deck[1] + 0.4, deck[1] + 2.9][i];
        for (x, o) in [(-2.85, 0.35), (-0.95, -0.3)] {
            f.rod([x, v + 0.02, y], [x + o, v + 0.02, y + 1.9], 0.05, 0x3f5b47);
            for k in [0.5, 1., 1.5] {
                f.rod([x + o * k / 1.9, v + 0.02, y + k], [x + o * k / 1.9 + 0.45, v + 0.02, y + k + 0.35], 0.04, 0x4a6b52);
                f.rod([x + o * k / 1.9, v + 0.02, y + k], [x + o * k / 1.9 - 0.45, v + 0.02, y + k + 0.3], 0.04, 0x4a6b52);
            }
        }
    }
    f.slab(PANEL, [a, z], [u, v + 0.04], deck, 0xb9c0c2);
    f.slab(PANEL, [a, z], [u, v + 0.04], [top - 1.6, top], 0x8d9698);
    for y in js::upto(top - 1.45, top, 0.18) {
        f.slab(Mat::BASE, [a, z], [v + 0.04, v + 0.07], [y, y + 0.05], 0x6d7678);
    }
    for y in js::upto(2.6, top - 1.7, 2.5) {
        for (p, q) in [([a, z], [v, v + 0.08]), ([a - 0.04, a + 0.04], [u, v]), ([z - 0.04, z + 0.04], [u, v])] {
            f.slab(Mat::PAINT, p, q, [y - 0.05, y + 0.05], 0xa9b0b0);
        }
    }
    // Way across to the landing.
    f.slab(PANEL, [a + 0.4, z - 0.4], [-0.1, u + 0.1], [high - 0.5, high + 3.3], 0xb9c0c2);
    f.slab(Mat::STEEL, [0.9, 2.9], [v + 0.02, v + 0.08], [0., 2.2], 0xaab1b3);
    f.slab(PANEL, [0., z], [v, v + 0.3], [2.75, 3.15], 0x2a62b8);
}
