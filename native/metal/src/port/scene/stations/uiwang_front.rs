//! Uiwang (P152) from the street in the east, photographs 19094, 42732 and
//! 25961 (undated).
//!
//! Three storeys of beige plates with bands of windows, a drum in orange over
//! curved glass at the north corner and a covered stair that climbs from the
//! south. OSM 454488188 gives the length of 34 m and the round corner. Heights
//! follow the storeys and are estimates, and so is the clock on the pavement.
use super::street_face::{StreetFace, cut_letters, entrance_board, panels, poster};
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const BEIGE: u32 = 0xb9b2a4;
const JOINT: u32 = 0x8b867b;
const ORANGE: u32 = 0xc65a35;
const GLASS: u32 = 0x46575c;
const FRAME: u32 = 0x4d5354;

/// `half` is half the length of the hall and `top` its roof above the paving.
pub fn uiwang_front(f: &StreetFace, half: f64, top: f64) {
    let b = f.b;
    let low = -1.2;
    let r = 6.4;
    let (hub, out) = (half - r, -3.4);
    let wall = [-half, hub - r * 0.7];
    let ground = 3.9;
    let storey = (top - ground) / 3.;
    // Plates of the upper storeys over a ground floor set back under them.
    panels(f, wall, 0.7, [ground, top], [2.4, storey / 3.], BEIGE, JOINT);
    f.slab(PANEL, wall, [-0.4, 0.3], [ground, top], BEIGE);
    f.slab(PANEL, wall, [-1.6, 0.7], [ground - 0.12, ground], 0xd3cfc4);
    f.slab(PANEL, [wall[0] - 0.1, wall[1]], [0.7, 0.95], [top - 0.3, top + 0.05], 0xcbc5b8);
    for i in [0., 1.] {
        let y = ground + storey * (i + 0.42);
        let span = [wall[0] + 2.2, wall[1] - 1.6];
        f.glazing(span, 0.78, [y, y + storey * 0.46], [1.35, 2.], GLASS, FRAME);
        f.slab(PANEL, [span[0] - 0.15, span[1] + 0.15], [0.7, 0.95], [y - 0.14, y], 0xcbc5b8);
    }
    // Shops and the way in below, between square posts.
    f.slab(Mat::STEEL, wall, [-1.8, -1.7], [low, ground], 0x2e3436);
    let bays = js::round((wall[1] - wall[0]) / 4.4);
    let wide = (wall[1] - wall[0]) / bays;
    for i in js::range_to(0., bays) {
        let a = wall[0] + wide * i;
        f.slab(PANEL, [js::max(wall[0], a - 0.32), a + 0.32], [-0.1, 0.55], [low, ground], 0xa29b8d);
        if i < bays {
            let bay = [a + 0.4, a + wide - 0.4];
            if i == bays - 1. {
                f.doorway(bay, -1.6, 2.7, 0xaeb4b4);
            } else {
                f.glazing(bay, -1.6, [0.35, 3.], [1.2, 2.7], 0x4e5a5c, 0x9aa0a0);
            }
            if i < 2. {
                let (name, ground_color) = [("역앞분식", "#8e2f27"), ("의왕커피", "#2f4a3b")][i as usize];
                let shop = poster(b, if i == 0. { "uiwang-shop-a" } else { "uiwang-shop-b" }, [768., 144.], ground_color, "#ffffff", &[(name, 0.52, 0.6)]);
                f.box_(Mat::PAINT, a + wide / 2., -1.45, 3.35, wide - 0.9, 0.62, 0.12, 0x3a3d3d);
                f.sign(shop, a + wide / 2., -1.37, 3.35, wide - 1., 0.56);
            }
        }
    }
    let board = entrance_board(b, "uiwang-way-in", &[("P152", "#2a62b8")], ["의왕", "Uiwang", "義王"], "1");
    let door = wall[1] - wide / 2.;
    f.box_(Mat::PAINT, door, 0.85, ground + 0.42, 5.4, 0.68, 0.16, 0x1d4f9e);
    f.sign(board, door, 0.94, ground + 0.42, 5.3, 0.62);
    // Drum: glass below, orange plates on top, thin rings between the floors.
    let crown = top + 1.;
    f.pole(Mat::STEEL, hub, out, [low, ground + storey * 1.95], r, GLASS);
    f.pole(PANEL, hub, out, [ground + storey * 1.95, crown], r + 0.12, ORANGE);
    f.pole(PANEL, hub, out, [ground - 0.35, ground + 0.35], r + 0.1, ORANGE);
    f.pole(PANEL, hub, out, [ground + storey * 0.92, ground + storey * 1.12], r + 0.1, ORANGE);
    for y in js::upto(ground + storey * 1.95 + 0.9, crown, 0.9) {
        f.pole(Mat::BASE, hub, out, [y - 0.015, y + 0.015], r + 0.135, 0x8f3f26);
    }
    f.pole(Mat::BASE, hub, out, [crown, crown + 0.15], r + 0.22, 0xb0aca2);
    for i in js::range(0., 24.) {
        let t = i / 24. * 2. * PI;
        f.pole(Mat::PAINT, hub + (r + 0.03) * js::cos(t), out + (r + 0.03) * js::sin(t), [low, ground + storey * 1.95], 0.045, 0xa7aeae);
    }
    // Name in blue letters on a frame over the roof.
    let name = cut_letters(b, "uiwang-roof-name", [1024., 384.], &[("의왕역", 0.36, 0.62, 0.06, 0x274f97), ("Uiwang Station", 0.86, 0.18, 0., 0x274f97)]);
    let at = wall[1] - 5.6;
    f.letters(name, at, 0.3, top + 2., 6.8, 2.55, 0.12);
    for a in [-3., -1., 1., 3.] {
        f.pole(Mat::STEEL, at + a, 0., [top, top + 3.2], 0.05, 0x8a9092);
    }
    for y in [0.75, 1.6, 3.] {
        f.rod([at - 3.4, 0., top + y], [at + 3.4, 0., top + y], 0.035, 0x8a9092);
    }
    stair(f, -half, top);
    // Pavement and the clock on its steel legs.
    f.pave(f.worn(), [-half - 20., half + 6.], [-1.6, 9.], 0xc3c0b8, 3., 0.);
    let (a, v) = (-half + 4., 7.);
    if f.free(a, v, 2.) {
        let g = f.ground(a, v);
        f.pole(Mat::GRANITE, a, v, [g - 0.2, g + 0.35], 1., 0x9c9a94);
        for i in js::range(0., 4.) {
            let t = (i + 0.5) / 2. * PI;
            let (p, q) = (js::cos(t), js::sin(t));
            f.rod([a + p * 0.65, v + q * 0.65, g + 0.3], [a + p * 0.2, v + q * 0.2, g + 2.1], 0.06, 0xb9c0c2);
            f.rod([a + p * 0.2, v + q * 0.2, g + 2.1], [a + p * 0.6, v + q * 0.6, g + 3.5], 0.06, 0xb9c0c2);
        }
        f.box_(Mat::STEEL, a, v, g + 4.2, 1.3, 1.3, 1.3, 0xb9c0c2);
        for k in [-1., 1.] {
            f.box_(Mat::PAINT, a, v + k * 0.66, g + 4.2, 1., 1., 0.02, 0xf1f1ec);
            f.box_(Mat::BASE, a, v + k * 0.68, g + 4.37, 0.05, 0.36, 0.02, 0x222222);
            f.box_(Mat::BASE, a + 0.13, v + k * 0.68, g + 4.2, 0.28, 0.05, 0.02, 0x222222);
        }
    }
}

/// Covered stair along the front: it climbs towards the hall, which stands to
/// its right, with a band of windows that follows the steps.
fn stair(f: &StreetFace, end: f64, top: f64) {
    let (foot, start) = (end - 18., end - 3.);
    let (u, v) = (-3.4, 0.4);
    let floor = top - 5.2;
    // Lower edge, sill, head and roof at both ends of the slope.
    let line = |a: f64, y0: f64, y1: f64| {
        let t = js::max(0., js::min(1., (a - foot) / (start - foot)));
        y0 + (y1 - y0) * t
    };
    let roof = |a: f64| line(a, 3.4, floor + 4.);
    let head = |a: f64| line(a, 2.75, floor + 3.1);
    let sill = |a: f64| line(a, 1.1, floor + 1.3);
    let n = 9.;
    for i in js::range(0., n) {
        let (p, q) = (foot + (end - foot) * i / n, foot + (end - foot) * (i + 1.) / n);
        for (k, face) in [(1., v), (-1., u)] {
            // Plates run down to the pavement at the front.
            f.quad(PANEL, [[p, face, -1.2], [q, face, -1.2], [q, face, sill(q)], [p, face, sill(p)]], BEIGE, 2.4);
            f.quad(PANEL, [[p, face, head(p)], [q, face, head(q)], [q, face, roof(q)], [p, face, roof(p)]], BEIGE, 2.4);
            f.quad(Mat::STEEL, [[p, face - k * 0.06, sill(p)], [q, face - k * 0.06, sill(q)], [q, face - k * 0.06, head(q)], [p, face - k * 0.06, head(p)]], GLASS, 2.4);
            f.rod([p, face, sill(p)], [p, face, head(p)], 0.05, FRAME);
            f.rod([p, face, sill(p)], [q, face, sill(q)], 0.05, FRAME);
            f.rod([p, face, head(p)], [q, face, head(q)], 0.05, FRAME);
        }
        f.quad(PANEL, [[p, u - 0.15, roof(p)], [q, u - 0.15, roof(q)], [q, v + 0.15, roof(q)], [p, v + 0.15, roof(p)]], 0xa9a498, 2.4);
    }
    // Way in at the foot, facing along the street.
    f.slab(Mat::STEEL, [foot + 0.5, foot + 0.6], [u + 0.2, v - 0.2], [0., 2.6], 0x24292c);
    for w in [u, v] {
        f.box_(PANEL, foot, w, 1.1, 0.4, 4.6, 0.4, BEIGE);
    }
    f.slab(PANEL, [foot - 0.2, foot + 0.2], [u, v], [2.6, 3.4], BEIGE);
    let board = entrance_board(f.b, "uiwang-stair", &[("P152", "#2a62b8")], ["의왕", "Uiwang", "義王"], "2");
    f.side_sign(board, foot - 0.22, (u + v) / 2., 3., 3.4, 0.39, -1.);
}
