//! Seryu (P156) from the street in the east, a photograph of 2023 and two
//! undated ones on Commons and on a blog.
//!
//! A pink gable with the name on white louvres stands before a two-storey
//! building of pale plates; a deep canopy of ribbed metal covers the doors.
//! The building is OSM 475246349, 51 by 18 m, at its place on the map. Heights
//! are scaled by the doors; the gable is set in the middle as an estimate.
use super::street_face::{StreetFace, chord, cut_letters, entrance_board, panels};
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use crate::scene::platform_finish::ROOF_DECK;

const PANEL: Mat = mat("front-panel");
const PINK: u32 = 0xd9aea4;
const PLATE: u32 = 0xcfd1ce;
const GREY: u32 = 0x9aa4aa;
const PANE: u32 = 0x6d97ab;
const FRAME: u32 = 0x8e969b;

fn axis(t: f64) -> Frame {
    chord([3210.5, 35731.8], [3190.8, 35684.9], t)
}
pub fn seryu_front(b: &Batch) {
    b.on_axis(axis, || {
        if let Some(f) = StreetFace::on_map(b) {
            front(&f);
        }
    });
}
fn front(f: &StreetFace) {
    let b = f.b;
    let (half, deep, low, top) = (25.4, -17.8, -1.2, 8.6);
    // Body with its flat roof; the front in plates over a grey band of windows.
    f.slab(PANEL, [-half, half], [deep, deep + 0.3], [low, top], PLATE);
    for a in [-half, half - 0.3] {
        f.slab(PANEL, [a, a + 0.3], [deep, 0.], [low, top], PLATE);
    }
    f.quad(ROOF_DECK, [[-half, deep, top - 0.3], [half, deep, top - 0.3], [half, 0., top - 0.3], [-half, 0., top - 0.3]], 0x8f9391, 2.4);
    for [p, q] in [[-half, -9.], [9., half]] {
        panels(f, [p, q], 0., [low, top], [1.25, 1.2], PLATE, 0x9fa3a1);
        for [y, z, tall] in [[5.1, 6.9, 0.4], [1., 2.7, 0.4]] {
            f.slab(PANEL, [p + 0.6, q - 0.6], [0., 0.03], [y - tall, z + tall], GREY);
            let n = 3.;
            for i in js::range(0., n) {
                let a = p + 0.6 + (q - p - 1.2) * (i + 0.5) / n;
                f.glazing([a - 1.6, a + 1.6], 0.07, [y, z], [1.6, 1.7], PANE, FRAME);
            }
        }
    }
    // Pink gable, a little forward, with a shallow ridge.
    let (wide, out, eave, apex) = (9., 0.6, 9.7, 10.4);
    for [p, q, g, h] in [[-wide, 0., eave, apex], [0., wide, apex, eave]] {
        f.quad(PANEL, [[p, out, 7.5], [q, out, 7.5], [q, out, h], [p, out, g]], PINK, 2.4);
        f.quad(PANEL, [[p, -1.4, g], [q, -1.4, h], [q, out + 0.05, h], [p, out + 0.05, g]], 0xb9b4b0, 2.4);
        f.quad(PANEL, [[p, -1.4, top - 0.4], [q, -1.4, top - 0.4], [q, -1.4, h], [p, -1.4, g]], PINK, 2.4);
        f.rod([p, out + 0.02, g], [q, out + 0.02, h], 0.05, 0x8c807c);
    }
    for a in [-wide, wide] {
        f.slab(PANEL, [a - 0.02, a + 0.02], [-1.4, out], [low, eave], PINK);
        f.slab(PANEL, [a - 0.65, a + 0.65].map(|x| js::max(-wide, js::min(wide, x))), [-0.1, out], [low, 7.5], PINK);
    }
    for y in [8.2, 8.95] {
        f.slab(Mat::BASE, [-wide, wide], [out, out + 0.012], [y - 0.012, y + 0.012], 0xa98880);
    }
    for a in js::through(-7.5, 7.5, 1.5) {
        f.slab(Mat::BASE, [a - 0.012, a + 0.012], [out, out + 0.012], [7.5, 9.7], 0xa98880);
    }
    // Window band, set back in a grey frame.
    f.glazing([-7.9, 7.9], 0.3, [5.3, 7.3], [1.2, 1.], PANE, FRAME);
    f.slab(Mat::STEEL, [-8.35, 8.35], [0.2, out + 0.02], [7.3, 7.52], 0x9ba1a4);
    for a in [-8.13, 8.13] {
        f.slab(Mat::STEEL, [a - 0.22, a + 0.22], [0.2, out + 0.02], [5., 7.3], 0x9ba1a4);
    }
    // Louvres with the name.
    for y in js::upto(7.75, 9.95, 0.2) {
        f.slab(Mat::PAINT, [-3.4, 3.6], [out + 0.2, out + 0.27], [y, y + 0.1], 0xe9e9e6);
    }
    for a in [-3.3, 0.1, 3.5] {
        f.slab(Mat::STEEL, [a - 0.04, a + 0.04], [out, out + 0.2], [7.75, 9.95], 0x9aa1a3);
    }
    let blue = 0x33509f;
    let name = cut_letters(b, "seryu-letters", [1024., 352.], &[("세류역", 0.33, 0.56, 0.3, blue), ("Seryu Station 細柳驛", 0.83, 0.23, 0.02, blue)]);
    f.letters(name, 0.1, out + 0.4, 8.85, 6.5, 2.23, 0.12);
    // Canopy of ribbed metal, longer to the right.
    let (p, q, reach) = (-8.8, 13.4, 3.);
    f.slab(Mat::STEEL, [p, q], [0.2, reach], [3.25, 5.], 0xb9bdbe);
    for y in js::upto(3.5, 4.95, 0.29) {
        f.slab(Mat::BASE, [p, q], [reach, reach + 0.012], [y - 0.015, y + 0.015], 0x84898b);
    }
    f.slab(Mat::CEMENT, [p + 0.1, q - 0.1], [0.2, reach - 0.1], [3.2, 3.25], 0x73777a);
    let board = entrance_board(b, "seryu-way-in", &[("P156", "#2a62b8")], ["세류", "Seryu", "細柳"], "1");
    f.box_(Mat::PAINT, -0.1, reach + 0.06, 4.2, 11.2, 1.05, 0.12, 0x1d4f9e);
    f.sign(board, -0.1, reach + 0.13, 4.2, 8.6, 0.985);
    // Two pairs of doors between pink piers, a shop window at the right.
    for a in [-8.3, -0.1, 8.1] {
        f.slab(PANEL, [a - 0.55, a + 0.55], [-0.3, 0.9], [low, 3.25], 0xd99f80);
    }
    for bay in [[-7.7, -0.7], [0.5, 7.5]] {
        f.doorway(bay, 0.1, 2.75, 0xb4babb);
        f.glazing(bay, 0.1, [2.8, 3.2], [1.4, 0.5], 0x4d5e62, 0xb4babb);
    }
    f.glazing([9., 13.], 0.1, [0.35, 3.1], [1.3, 1.4], 0x55686c, 0xb4babb);
    // Pavement up to the kerb and a green shelter for cycles.
    f.pave(Mat::TILE, [-half, half], [0.2, 7.6], 0xb1a79c, 1.2, 0.);
    f.pave(Mat::PAINT, [-0.35, -0.05], [3.4, 7.4], 0xc99a35, 1., 0.012);
    shelter(f, [14.5, 23.5], 5.4);
}
/// Curved green sheets on posts, open to the street.
fn shelter(f: &StreetFace, [a, z]: [f64; 2], v: f64) {
    if ![a, z].iter().all(|&a| f.free(a, v, 2.2)) {
        return;
    }
    let y = f.ground((a + z) / 2., v);
    let bow = |i: f64| {
        let t = i / 6.;
        [v - 1. + 2.3 * t, y + 1.75 + 0.75 * js::sin(PI * (0.12 + 0.8 * t))]
    };
    for i in js::range(0., 6.) {
        let ([u, g], [w, h]) = (bow(i), bow(i + 1.));
        f.quad(Mat::GLASS, [[a, u, g], [z, u, g], [z, w, h], [a, w, h]], 0x7fcab0, 2.);
        for x in js::through(a, z, 3.) {
            f.rod([x, u, g], [x, w, h], 0.035, 0x4d5a52);
        }
    }
    for x in js::through(a, z, 3.) {
        f.pole(Mat::PAINT, x, v - 0.9, [y, y + 2.05], 0.05, 0x4d5a52);
    }
    f.rod([a, v, y + 0.5], [z, v, y + 0.5], 0.03, 0xb5babc);
}
