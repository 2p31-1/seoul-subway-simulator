//! Mangwolsa (112) from the pedestrian square in the west, photographs 24937
//! and 36868 (both undated).
//!
//! Orange panels rise in a quarter arc over the doors and a shop, and end at a
//! granite pier beside the embankment. The tall flats of OSM 531558812 behind
//! it and the long platform wall to the left place it at the Seoul end of the
//! west side, where the map leaves an open strip before Hoam-ro. Width and
//! heights are estimates scaled by the doors.
use super::street_face::{StreetFace, cut_letters, entrance_board};
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use crate::scene::platform_finish::ROOF_DECK;

const PANEL: Mat = mat("front-panel");
const ORANGE: u32 = 0xc96f35;
const JOINT: u32 = 0x96512a;
const EDGE: u32 = 0x5d5a5c;
const GRANITE: u32 = 0xaeaeaa;
const LINTEL: f64 = 3.7;

/// `half` is half the width, `deep` the reach from the platform wall and `top`
/// the crown above the paving.
pub fn mangwolsa_front(f: &StreetFace, half: f64, deep: f64, top: f64, pillar: Mat) {
    let b = f.b;
    let low = -1.2;
    // Height of the arc, and where it passes a height.
    let rise = |a: f64| {
        let t = js::min(1., js::max(0., (half - a) / (2. * half)));
        LINTEL + 0.1 + (top - LINTEL - 0.1) * js::sqrt(1. - t * t)
    };
    let reach = |y: f64| half - 2. * half * js::sqrt(js::max(0., 1. - js::pow((y - LINTEL - 0.1) / (top - LINTEL - 0.1), 2.)));
    // Narrow strips at the steep end.
    let n = 26;
    let cut = |i: usize| -half + 2. * half * js::pow(i as f64 / n as f64, 1.7);
    for i in 0..n {
        let (p, q) = (cut(i), cut(i + 1));
        let (g, h) = (rise(p), rise(q));
        f.quad(PANEL, [[p, deep, LINTEL], [q, deep, LINTEL], [q, deep, h], [p, deep, g]], ORANGE, 2.4);
        f.quad(ROOF_DECK, [[p, 0., g], [q, 0., h], [q, deep + 0.14, h], [p, deep + 0.14, g]], 0x7d7f80, 1.6);
        f.quad(Mat::PAINT, [[p, deep + 0.14, g - 0.05], [q, deep + 0.14, h - 0.05], [q, deep + 0.14, h + 0.26], [p, deep + 0.14, g + 0.26]], EDGE, 2.);
        f.quad(Mat::PAINT, [[p, 0., g + 0.26], [q, 0., h + 0.26], [q, deep + 0.14, h + 0.26], [p, deep + 0.14, g + 0.26]], EDGE, 2.);
    }
    for y in js::upto(LINTEL + 0.62, top - 0.2, 0.62) {
        f.slab(Mat::BASE, [reach(y), half], [deep, deep + 0.012], [y - 0.012, y + 0.012], JOINT);
    }
    for a in js::upto(-half + 1.9, half - 0.5, 1.9) {
        f.slab(Mat::BASE, [a - 0.012, a + 0.012], [deep, deep + 0.012], [LINTEL, rise(a)], JOINT);
    }
    // The end by the embankment, orange over granite, and the soffit.
    f.slab(PANEL, [half - 0.3, half], [0., deep], [LINTEL, top], ORANGE);
    f.slab(PANEL, [half - 0.35, half - 0.05], [0., deep - 0.1], [low, LINTEL], GRANITE);
    f.slab(Mat::CEMENT, [-half, half], [0., deep], [LINTEL - 0.12, LINTEL], 0xb9b7b0);
    // Ground floor from the left: pier, doors, pier, way in, pier, shop, granite.
    let at = |t: f64| -half + 2. * half * t;
    let inner = deep - 1.;
    for [p, q] in [[0., 0.055], [0.14, 0.17], [0.305, 0.335]] {
        f.slab(PANEL, [at(p), at(q)], [0., deep - 0.02], [low, LINTEL], ORANGE);
    }
    f.slab(PANEL, [at(0.79), half - 0.3], [0., deep - 0.05], [low, LINTEL], GRANITE);
    for y in [0.9, 1.85, 2.8] {
        f.slab(Mat::BASE, [at(0.79), half - 0.3], [deep - 0.05, deep - 0.04], [y - 0.012, y + 0.012], 0x8c8c88);
    }
    for [p, q] in [[0.055, 0.14], [0.17, 0.305]] {
        let (p, q) = (at(p), at(q));
        f.doorway([p, q], inner, 2.5, 0x55595b);
        f.glazing([p, q], inner, [2.55, LINTEL - 0.12], [1.3, 1.2], 0x4c5b5e, 0x55595b);
        f.pave(Mat::TILE, [p, q], [0.2, deep], 0xb8b7b2, 1.2, 0.02);
    }
    let shop = [at(0.335), at(0.79)];
    f.slab(PANEL, shop, [inner, deep - 0.05], [low, 0.62], GRANITE);
    f.glazing(shop, inner + 0.1, [0.62, LINTEL - 0.12], [2.6, 2.9], 0x39474a, 0x3a3d3e);
    f.slab(Mat::DIM, [shop[0] + 0.6, shop[1] - 0.6], [inner + 0.12, inner + 0.13], [LINTEL - 0.5, LINTEL - 0.42], 0xf2e6c8);
    // Blue board under the lintel of the way in.
    let way = (at(0.17) + at(0.305)) / 2.;
    let board = entrance_board(b, "mangwolsa-way-in", &[("112", "#2a62b8")], ["망월사", "Mangwolsa", "望月寺"], "");
    f.box_(Mat::PAINT, way, deep - 0.3, 2.95, 5., 0.6, 0.12, 0x1d4f9e);
    f.sign(board, way, deep - 0.23, 2.95, 4.9, 0.56);
    // Name in cut letters, three lines.
    let ink = 0x4a4766;
    let lines = [("망월사역", 0.22, 0.38, 0.12, ink), ("(신한대 제1캠퍼스)", 0.6, 0.2, 0.02, ink), ("Mangwolsa Station 望月寺驛", 0.87, 0.17, 0., ink)];
    let name = cut_letters(b, "mangwolsa-letters", [1024., 384.], &lines);
    f.letters(name, at(0.48), deep + 0.16, LINTEL + 2.5, 8.4, 3.15, 0.14);
    // Stone paving with a tactile strip, and the name pillar.
    f.pave(Mat::TILE, [-half - 3., half], [deep, deep + 4.4], 0xb2b1ab, 1.2, 0.);
    f.pave(Mat::PAINT, [at(0.02), at(0.79)], [deep + 0.55, deep + 0.85], 0xc99a35, 1., 0.012);
    let (a, v) = (-half - 1.8, deep + 1.2);
    if f.free(a, v, 1.2) {
        let y = f.ground(a, v);
        f.box_(Mat::GRANITE, a, v, y + 0.12, 1.7, 0.3, 0.75, 0x8f8d88);
        f.box_(Mat::PAINT, a, v, y + 3., 1.24, 5.7, 0.4, 0x2c3a4c);
        f.sign(pillar, a, v + 0.21, y + 3.75, 1.06, 2.915);
    }
}
