//! Suwon (P155): the department store over the tracks.
//!
//! East side, photographs 26404, 26411, 26641, 28222 and 28304: on the left a
//! block of pinkish stone, a slot of blue glass, and a long concave wall of
//! grey panels that hangs over a colonnade and ends in a drum of green glass;
//! a thin roof with a stepped edge sails over both. West side, 28223 and
//! 28225: open parking decks behind white parapets under a white truss, and
//! the flat roof of the way to the transfer centre. The length follows the OSM
//! footprint; heights are read off cars and storeys and are estimates.
use super::street_face::{StreetFace, banner, bent, cut_letters, drum_post, entrance_board, panels, poster};
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const GREY: u32 = 0xb9bdbd;
const STONE: u32 = 0xc3b5aa;
const JOINT: u32 = 0x72777a;
const TEAL: u32 = 0x5f9e98;
const NAVY: u32 = 0x3a5d7c;
const EAVE: u32 = 0xa9afb1;

/// How far the edge of the hall steps back in the app, so that the concave
/// wall can stand in front of it.
pub const STEP: f64 = 9.;
pub const TOP: f64 = 27.;

pub fn suwon_east(f: &StreetFace, half: f64, top: f64) {
    let b = f.b;
    let low = -2.;
    let k = half / 52.2;
    let (left, slot, start, drum, right) = (-half, -16. * k, -10. * k, 37. * k, half);
    let out = 1.4;
    // Stone block on the left with a tall window in it.
    f.slab(PANEL, [left, slot], [-0.6, out - 0.02], [low, top - 4.2], STONE);
    for x in [[left, left + 7.5], [left + 16.5, slot]] {
        panels(f, x, out + 0.06, [low, top - 4.2], [1.5, 0.8], STONE, 0x8d8177);
    }
    panels(f, [left + 7.5, left + 16.5], out + 0.06, [top - 7., top - 4.2], [1.5, 0.8], STONE, 0x8d8177);
    f.glazing([left + 7.5, left + 16.5], out + 0.05, [4.6, top - 7.], [2.5, 2.6], TEAL, 0xaebcba);
    f.slab(PANEL, [left + 7.5, left + 16.5], [0., out + 0.06], [low, 4.6], 0x9c948a);
    for y in [8.6, 13., 17.4] {
        f.slab(Mat::BASE, [left + 18., slot - 1.], [out + 0.07, out + 0.1], [y - 0.09, y + 0.09], 0x5d6163);
    }
    for (i, (ground, text)) in [("#d86a3c", "가을맞이 상품전"), ("#e8e4da", "새봄 나들이 옷")].into_iter().enumerate() {
        banner(f, &format!("suwon-banner-{i}"), [left + 24. + i as f64 * 3.4, out + 0.1], [7., 19.], 2.1, ground, if i == 0 { "#fff" } else { "#b0523a" }, text);
    }
    // Shop windows along the pavement.
    f.glazing([left + 1., slot - 0.6], out + 0.14, [0.3, 3.6], [2.4, 3.3], 0x3d4548, 0x90979a);
    f.slab(Mat::BASE, [left, slot], [out, out + 1.5], [3.8, 4.2], 0x80868a);
    // Set-back storey under the roof.
    f.glazing([left + 1., slot], out - 2.4, [top - 4.2, top - 0.5], [3.2, 3.7], TEAL, 0xc9cfcf);
    f.slab(Mat::STEEL, [left - 0.6, slot + 0.4], [-0.6, out + 0.8], [top - 0.5, top - 0.1], EAVE);
    f.slab(Mat::PAINT, [left + 0.4, left + 12.], [out + 0.1, out + 0.4], [top - 7.4, top - 4.7], 0x24282b);
    let shop = cut_letters(b, "suwon-shop", [1024., 224.], &[("한마음백화점", 0.5, 0.72, 0.04, 0xe9ecec)]);
    f.letters(shop, left + 6.2, out + 0.46, top - 6.05, 10.6, 2.32, 0.05);

    // Slot of dark blue glass, a little higher than its neighbours.
    f.slab(Mat::STEEL, [slot, start], [-0.6, out - 1.1], [low, top + 1.2], NAVY);
    f.glazing([slot, start], out - 0.9, [0., top + 1.2], [1.2, 1.35], NAVY, 0x6d8596);
    f.slab(Mat::BASE, [slot - 0.1, start + 0.1], [-0.6, out - 0.7], [top + 1.2, top + 1.6], 0x7f898f);

    // Concave wall. It steps out again towards the drum.
    let sweep = |a: f64| {
        let t = (a - start) / (drum - start);
        0.9 + (STEP - 1.1) * js::max(0., t) * js::max(0., t)
    };
    let (sill, head) = (9.6, top - 4.4);
    bent(f, PANEL, [start, drum], 1.5, &sweep, &[(sill, head, GREY, 0.)]);
    for y in js::upto(sill + 0.62, head, 0.62) {
        let deep = js::round((y - sill) / 0.62) as i64 % 4 == 0;
        let h = if deep { 0.075 } else { 0.018 };
        bent(f, Mat::BASE, [start, drum], 3., &sweep, &[(y - h, y + h, if deep { 0x565c5f } else { JOINT }, 0.02)]);
    }
    for a in js::upto(start + 1.5, drum, 1.5) {
        f.slab(Mat::BASE, [a - 0.012, a + 0.012], [sweep(a), sweep(a) + 0.02], [sill, head], JOINT);
    }
    bent(f, Mat::STEEL, [start, drum], 1.5, &sweep, &[(head, top - 0.5, TEAL, -1.)]);
    for a in js::through(start + 0.4, drum, (drum - start - 0.4) / 9.) {
        f.box_(Mat::PAINT, a, sweep(a) - 0.6, (head + top - 0.5) / 2., 0.34, top - 0.5 - head, 0.5, 0xd2d6d6);
    }
    bent(f, Mat::PAINT, [start, drum], 1.5, &sweep, &[((head + top) / 2. - 0.3, (head + top) / 2. - 0.24, 0xc5cccb, -0.96)]);
    // Underside of the wall and the floor of the ribbon window.
    let flat = |[a, z]: [f64; 2], y: f64, [o, u]: [f64; 2], key: Mat, color: u32| {
        let n = js::round((z - a) / 1.5);
        for i in js::range(0., n) {
            let (p, q) = (a + (z - a) * i / n, a + (z - a) * (i + 1.) / n);
            f.quad(key, [[p, sweep(p) + o, y], [q, sweep(q) + o, y], [q, u, y], [p, u, y]], color, 2.);
        }
    };
    flat([start, drum], sill, [0., -0.6], Mat::BASE, 0x8d9294);
    flat([start, drum], head, [0., -0.6], Mat::BASE, 0x9ea4a5);
    // Roof whose edge steps in three thin layers.
    for (j, (o, h)) in [(2.4, 0.18), (1.9, 0.2), (1.3, 0.24)].into_iter().enumerate() {
        let y = top - 0.5 + j as f64 * 0.24;
        flat([start, right - 1.], y, [o, -0.6], Mat::STEEL, if j == 0 { 0x8f9799 } else { EAVE });
        flat([start, right - 1.], y + h, [o, -0.6], Mat::STEEL, EAVE);
        bent(f, Mat::STEEL, [start, right - 1.], 1.5, &sweep, &[(y, y + h, [0xc4c9ca, 0x858c8f, 0xb4babb][j], o)]);
    }
    // Open ground floors: dark depth, round columns and raking white struts.
    bent(f, Mat::STEEL, [start, drum], 3., &|_| 0.1, &[(low, sill, 0x2a3135, 0.)]);
    f.glazing([start + 0.4, drum], 0.24, [0., 3.6], [2.1, 3.6], 0x465357, 0x9aa1a3);
    f.glazing([start + 0.4, drum], 0.24, [5.2, 8.8], [3.2, 1.8], 0x394a50, 0x7d8a8e);
    f.slab(Mat::DIM, [start + 1., drum - 1.], [0.26, 0.28], [3.75, 3.85], 0xf2ead2);
    f.slab(Mat::DIM, [start + 1., drum - 1.], [0.26, 0.28], [8.95, 9.05], 0xf2ead2);
    for i in js::through(0., 6., 1.) {
        let a = start + 1.5 + i * (drum - start - 2.4) / 6.;
        drum_post(f, a, sweep(a) - 0.6, [low, sill], 0.56, 0xa9adad);
        if i == 1. || i == 2. {
            for o in [-1.5, 1.5] {
                f.rod([a + 3.7 + o, sweep(a) - 0.4, 4.7], [a + 3.7, sweep(a) - 0.6, sill], 0.17, 0xd7dbdb);
            }
        }
    }
    // Dark canopy over the doors, hung from the columns.
    f.slab(Mat::STEEL, [start + 0.5, drum - 5.], [0.2, 6.8], [4.5, 4.72], 0x575e61);
    f.slab(Mat::STEEL, [start + 0.4, drum - 4.9], [6.8, 6.95], [4.3, 4.95], 0x858c8e);
    for a in js::upto(start + 2., drum - 6., 2.4) {
        f.box_(Mat::LAMP, a, 5., 4.48, 0.3, 0.03, 0.3, 0xfff3da);
    }
    let gate = entrance_board(b, "suwon-way-in", &[("1", "#3a6fc4"), ("수인", "#e0a02c")], ["수원", "Suwon", "水原"], "");
    f.box_(Mat::PAINT, start + 14., 7., 5.5, 9.4, 1.1, 0.16, 0x1d4f9e);
    f.sign(gate, start + 14., 7.09, 5.5, 9.2, 1.05);
    for i in js::range(0., 4.) {
        f.doorway([start + 7.5 + i * 3.6, start + 10.6 + i * 3.6], 0.3, 2.6, 0xb4babb);
    }
    // Wide stairs from the pavement to the hall upstairs.
    for i in js::range(0., 14.) {
        f.slab(Mat::GRANITE, [drum - 13., drum - 6.5], [5.4 - i * 0.34, 5.74 - i * 0.34], [low, (i + 1.) * 0.165], 0xb4b0a7);
    }

    // Drum of green glass at the north corner.
    let (m, r) = ((drum + right) / 2., (right - drum) / 2. + 1.1);
    let v = STEP - r + 0.6;
    f.pole(Mat::STEEL, m, v, [low, top - 0.6], r, 0x5f9b8f);
    for y in js::upto(1.4, top - 0.8, 1.45) {
        f.pole(Mat::BASE, m, v, [y - 0.04, y + 0.04], r + 0.05, 0xb7ccc6);
    }
    for i in js::range(0., 26.) {
        let t = i * 2. * PI / 26.;
        f.box_(Mat::PAINT, m + (r + 0.03) * js::cos(t), v + (r + 0.03) * js::sin(t), top / 2., 0.09, top - 1., 0.09, 0xc4d5d0);
    }
    f.pole(Mat::STEEL, m, v, [top - 0.55, top - 0.2], r + 1.9, EAVE);

    let name = cut_letters(b, "suwon-letters", [1024., 448.], &[("수원역", 0.34, 0.56, 0.24, 0x3b57a0), ("Suwon Station 水原驛", 0.82, 0.2, 0., 0x3b57a0)]);
    let a = start + 13.;
    f.letters(name, a, sweep(a) + 0.34, head - 2.9, 9.2, 4., 0.2);
    let sale = poster(b, "suwon-poster", [896., 512.], "#c8473c", "#ffffff", &[("수원 화성", 0.28, 0.2), ("가을 나들이", 0.62, 0.3)]);
    f.box_(Mat::STEEL, a + 1., sweep(a + 1.) + 0.3, head - 9., 12.4, 7., 0.36, 0xd5d8d8);
    f.sign(sale, a + 1., sweep(a + 1.) + 0.5, head - 9., 12., 6.8);
    square(f, half);
}

fn square(f: &StreetFace, half: f64) {
    let worn = f.worn();
    f.pave(worn, [-half, half], [1.4, STEP + 11.], 0xa79c92, 3., 0.);
    f.pave(Mat::PAINT, [-half, half], [STEP + 8.2, STEP + 8.8], 0xc79a3a, 2., 0.012);
}

/// Decks for cars over the western tracks, seen from the transfer centre.
/// Sidings run under this side, so everything stands on the floor at `foot`.
/// The decks belong to the longer building south of the hall.
pub fn suwon_west(f: &StreetFace, half: f64, foot: f64, top: f64) {
    let b = f.b;
    let low = foot - 0.9;
    let white = 0xe6e8e6;
    f.slab(Mat::BASE, [-half, half], [-0.5, -0.1], [low, top - 6.], 0x34393b);
    let floors = 4.;
    let rise = (top - 6. - foot) / floors;
    for j in js::through(0., floors, 1.) {
        let y = foot + j * rise;
        f.slab(PANEL, [-half, half], [-0.1, 0.5], [y - 0.35, y + 1.1], white);
        for q in [0.32, 0.68] {
            f.slab(Mat::BASE, [-half, half], [0.5, 0.51], [y + q - 0.012, y + q + 0.012], 0xaeb3b3);
        }
        // Rail over the parapet.
        f.rod([-half, 0.3, y + 1.4], [half, 0.3, y + 1.4], 0.035, 0xc9cecf);
        for a in js::upto(-half + 2., half, 6.) {
            f.box_(Mat::DIM, a, -0.05, y - 0.55, 1.2, 0.06, 0.06, 0xe9eee8);
        }
    }
    for a in js::through(-half + 0.6, half - 0.6, (2. * half - 1.2) / 10.) {
        f.slab(PANEL, [a - 0.6, a + 0.6], [-0.1, 0.62], [low, top - 5.], white);
    }
    f.slab(PANEL, [-half, half], [-1.4, -0.9], [top - 6., top], 0xd9dbd8);
    // White truss on the roof with a dark board in its upper half.
    let (from, to, base, high) = (-20., 22., top - 5., top + 7.);
    for v in [0., -5.] {
        for y in [base, (base + high) / 2., high] {
            f.rod([from, v, y], [to, v, y], 0.26, white);
        }
        for i in js::through(0., 6., 1.) {
            let a = from + (to - from) * i / 6.;
            f.rod([a, v, base], [a, v, high], 0.24, white);
            if i < 6. {
                let (z, m) = (a + (to - from) / 6., (base + high) / 2.);
                f.rod([a, v, base], [z, v, m], 0.14, white);
                f.rod([z, v, base], [a, v, m], 0.14, white);
                f.rod([a, v, m], [z, v, high], 0.14, white);
                f.rod([z, v, m], [a, v, high], 0.14, white);
            }
        }
    }
    for i in js::through(0., 6., 1.) {
        let a = from + (to - from) * i / 6.;
        for y in [base, (base + high) / 2., high] {
            f.rod([a, 0., y], [a, -5., y], 0.14, white);
        }
        f.rod([a, 0., base], [a, -5., (base + high) / 2.], 0.12, white);
    }
    f.slab(Mat::PAINT, [from + 5., to - 4.], [0.3, 0.6], [high - 5.2, high - 0.6], 0x6d6f6f);
    let shop = cut_letters(b, "suwon-shop-west", [1536., 256.], &[("한마음백화점", 0.5, 0.74, 0.12, 0xf2f4f3)]);
    f.letters(shop, (from + to + 1.) / 2., 0.72, high - 2.9, 24., 4., 0.1);
    // Way to the transfer centre: a floor on posts under a flat dark roof.
    f.slab(Mat::CEMENT, [-7.6, 7.6], [0.5, 24.], [foot - 0.5, foot], 0xa9a7a0);
    f.slab(Mat::STEEL, [-7., 7.], [0.5, 24.], [foot + 4.6, foot + 4.75], 0x7b7770);
    for a in js::through(-6.6, 6.6, 1.1) {
        f.slab(Mat::STEEL, [a - 0.05, a + 0.05], [0.5, 24.], [foot + 4.5, foot + 4.6], 0x9b968d);
    }
    for (p, q) in [([-7.3, 7.3], [24., 24.3]), ([-7.3, -7.], [0.5, 24.]), ([7., 7.3], [0.5, 24.])] {
        f.slab(Mat::STEEL, p, q, [foot + 4.4, foot + 5.5], 0x5b5a56);
    }
    for v in [4., 10., 16., 22.6] {
        for a in [-6., 6.] {
            f.pole(Mat::PAINT, a, v, [foot, foot + 4.5], 0.17, 0xe3e5e4);
            if f.free(a, v, 2.) {
                f.pole(Mat::CEMENT, a, v, [f.ground(a, v) - 0.5, foot - 0.5], 0.45, 0xb1aea6);
            }
        }
    }
    for a in [-7.5, 7.5] {
        f.slab(Mat::GLASS, [a - 0.02, a + 0.02], [0.6, 24.], [foot + 0.1, foot + 1.1], 0x9fb8bb);
        f.rod([a, 0.6, foot + 1.15], [a, 24., foot + 1.15], 0.035, 0xc9cecf);
    }
    f.slab(Mat::GLASS, [-7.5, 7.5], [23.98, 24.02], [foot + 0.1, foot + 1.1], 0x9fb8bb);
    f.slab(Mat::BASE, [-7., 7.], [0.5, 0.66], [low, foot + 4.5], 0xbfc2c1);
    f.glazing([-6.6, 6.6], 0.76, [foot, foot + 2.9], [1.1, 2.9], 0x5f7478, 0xb4babb);
    let gate = entrance_board(b, "suwon-way-in-west", &[("1", "#3a6fc4"), ("수인", "#e0a02c")], ["수원", "Suwon", "水原"], "");
    f.box_(Mat::PAINT, 0., 0.85, foot + 3.7, 9., 1.05, 0.16, 0x1d4f9e);
    f.sign(gate, 0., 0.94, foot + 3.7, 8.9, 1.02);
}
