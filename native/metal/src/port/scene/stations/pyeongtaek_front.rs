//! Pyeongtaek (P165): the department store on the square east of the tracks.
//!
//! Photographs 26999, 26046, 47179, 29645 and 27000: a tower of white panels
//! with the name of the station, a long white wall hanging before green glass,
//! a glazed storey under a sloping sunshade, and a round glass stair with a
//! ring and a mast at the north corner. Steel columns and a canopy carry it
//! over the pavement; pines in wooden tubs stand on the square. The length and
//! the place north of the platforms follow OSM (way 1009489097, 11 storeys);
//! heights are read off the storeys and people and are estimates.
use super::street_face::{StreetFace, banner, chord, cut_letters, drum_post, entrance_board, panels, poster};
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use crate::scene::seoul_facades::tree;

const PANEL: Mat = mat("front-panel");
const WHITE_PANEL: u32 = 0xd9dcdd;
const JOINT: u32 = 0x9aa0a3;
const TEAL: u32 = 0x7fb0ab;
const SHADE: u32 = 0x8f979a;

/// The front of the OSM outline, left hand first. The building is straight
/// where the tracks bend.
fn axis(t: f64) -> Frame {
    chord([9557.3, 63819.4], [9503.1, 63750.3], t)
}
pub fn pyeongtaek_front(b: &Batch) {
    b.on_axis(axis, || {
        if let Some(f) = StreetFace::on_map(b) {
            front(&f, 44.5, 31.);
        }
    });
}
/// `half` is half the length of the front and `deep` its depth.
fn front(f: &StreetFace, half: f64, deep: f64) {
    let b = f.b;
    let low = -2.;
    let k = half / 34.;
    let (left, tower, strip, drum, right) = (-half, -17. * k, -9.5 * k, 23.5 * k, half);
    let (sill, belt, roof, top) = (7.8, 32.4, 41., 46.6);
    // Body behind the front.
    f.slab(PANEL, [left + 0.4, right - 3.], [-deep, -0.6], [sill, roof - 0.4], 0xcfcfc9);
    f.slab(PANEL, [left + 0.4, right - 3.], [-deep, -3.6], [low, sill], 0x8e9190);
    f.slab(Mat::BASE, [left + 0.2, right - 2.8], [-deep - 0.2, -0.4], [roof - 0.4, roof], 0xb7bab8);
    f.slab(PANEL, [drum - 1., right - 3.], [-15., -5.], [roof, top - 0.8], 0xd4d0c4);
    f.slab(PANEL, [left + 0.4, left + 7.], [-deep + 3., -8.], [roof, top - 1.5], 0xd4d0c4);

    // Tower of panels: a dark joint at every storey.
    f.slab(PANEL, [left, tower], [-9., 0.2], [sill, top], WHITE_PANEL);
    panels(f, [left, tower], 0.6, [sill, top], [1.4, 0.7], WHITE_PANEL, JOINT);
    for x in [left, tower] {
        f.slab(PANEL, [x - 0.02, x + 0.02], [-9., 0.6], [sill, top], WHITE_PANEL);
    }
    for y in js::upto(sill + 4.2, top - 1., 4.2) {
        f.slab(Mat::BASE, [left - 0.03, tower + 0.03], [0.6, 0.63], [y - 0.1, y + 0.1], 0x565c60);
    }
    let name = cut_letters(b, "pyeongtaek-letters", [1024., 416.], &[("평택역", 0.33, 0.58, 0.16, 0x3563a3), ("Pyeongtaek Station 平澤驛", 0.83, 0.2, 0., 0x3563a3)]);
    f.letters(name, (left + tower) / 2. + 1.2, 0.86, 39.6, 12.4, 5.04, 0.2);
    banner(f, "pyeongtaek-banner-0", [left + 6.6, 0.66], [11., 29.], 2.8, "#5f7f93", "#fff", "가을 정기 문화강좌");
    banner(f, "pyeongtaek-banner-1", [left + 10.2, 0.66], [11., 29.], 2.8, "#a9b7c6", "#33475c", "평택 사랑 나눔장터");

    // Green glass between the tower and the hanging wall, and behind both.
    f.glazing([tower, drum + 1.], -0.2, [sill, belt - 0.4], [1.9, 1.4], TEAL, 0xa9bdba);
    f.slab(PANEL, [strip, drum], [-0.1, 1.], [sill, belt - 2.6], WHITE_PANEL);
    panels(f, [strip, drum], 1.4, [sill, belt - 2.6], [1.4, 0.7], WHITE_PANEL, JOINT);
    for y in js::upto(sill + 4.2, belt - 3., 4.2) {
        f.slab(Mat::BASE, [strip - 0.03, drum + 0.03], [1.4, 1.43], [y - 0.1, y + 0.1], 0x565c60);
    }
    let shop = cut_letters(b, "pyeongtaek-shop", [1024., 160.], &[("한빛플라자", 0.5, 0.84, 0.3, 0x8b9194)]);
    f.letters(shop, (strip + drum) / 2., 1.62, belt - 4.8, 17., 2.66, 0.14);
    let sale = poster(b, "pyeongtaek-poster", [896., 512.], "#3f8fb8", "#ffffff", &[("평택 배꽃 축제", 0.34, 0.25), ("사월 둘째 주말", 0.68, 0.16)]);
    f.box_(Mat::STEEL, (strip + drum) / 2. + 0.6, 1.56, belt - 12.2, 17.3, 9.9, 0.24, 0xd5d8d8);
    f.sign(sale, (strip + drum) / 2. + 0.6, 1.7, belt - 12.2, 17., 9.7);

    // Glazed storey with white posts under the roof.
    f.glazing([tower, drum + 1.], 0.2, [belt, roof - 0.5], [1.1, 0.8], 0x6d9a97, 0x9db4b2);
    for x in js::through(tower + 0.3, drum + 0.6, (drum + 0.3 - tower) / 8.) {
        f.slab(PANEL, [x - 0.24, x + 0.24], [0.1, 0.75], [belt, roof - 0.4], 0xe2e5e4);
    }
    f.slab(Mat::BASE, [tower, drum + 1.], [-0.6, 0.8], [roof - 0.6, roof - 0.1], 0xaab0b1);
    // Sunshade sloping down to the north, on brackets.
    let (from, to) = (left + 4., drum + 0.4);
    let fall = |a: f64| belt + 0.9 - 1.5 * (a - from) / (to - from);
    let n = 14.;
    for i in js::range(0., n) {
        let (p, q) = (from + (to - from) * i / n, from + (to - from) * (i + 1.) / n);
        let reach = |a: f64| 0.8 + 2.9 * js::min(1., (a - from) / 9.);
        for (o, color) in [(0., SHADE), (0.22, 0xb5bbbc)] {
            f.quad(Mat::STEEL, [[p, reach(p), fall(p) + o], [q, reach(q), fall(q) + o], [q, 0.2, fall(q) + o + 0.3], [p, 0.2, fall(p) + o + 0.3]], color, 2.);
        }
        f.quad(Mat::STEEL, [[p, reach(p), fall(p)], [q, reach(q), fall(q)], [q, reach(q), fall(q) + 0.22], [p, reach(p), fall(p) + 0.22]], 0x737b7e, 2.);
        if p > tower {
            f.rod([p, 0.7, fall(p) - 1.6], [p, reach(p) - 0.4, fall(p)], 0.09, 0xc9cecf);
        }
    }

    // Round stair of glass with its ring, cap and mast.
    let r = (right - drum) / 2.;
    let (m, v) = (right - r, 1.4 - r);
    f.pole(f.glass(), m, v, [low, roof + 0.4], r, 0x86b3ae);
    for y in js::upto(2.1, roof, 1.4) {
        f.pole(Mat::BASE, m, v, [y - 0.04, y + 0.04], r + 0.05, 0xb9cbc8);
    }
    for i in js::range(0., 24.) {
        let t = i * 2. * PI / 24.;
        let thick = if i % 4. == 0. { 0.32 } else { 0.08 };
        f.box_(Mat::PAINT, m + (r + 0.05) * js::cos(t), v + (r + 0.05) * js::sin(t), (low + roof) / 2., thick, roof - low, thick, 0xdfe4e3);
    }
    f.pole(Mat::STEEL, m, v, [belt - 0.9, belt - 0.5], r + 2.3, 0xa3aaac);
    f.pole(Mat::STEEL, m, v, [belt - 0.5, belt - 0.35], r + 2.5, 0xc2c8c9);
    f.pole(Mat::STEEL, m, v, [roof + 0.4, roof + 1.1], r + 0.5, 0xb9c0c1);
    f.pole(Mat::STEEL, m, v + r + 0.3, [belt, top + 6.], 0.2, 0xe2e5e4);

    // Pavement under the building: dark shop fronts, steel columns, canopy.
    f.slab(Mat::BASE, [left, drum + 1.], [-3.6, 1.2], [sill - 0.12, sill], 0x5a6062);
    f.slab(PANEL, [left, drum + 1.], [-3.7, -3.5], [low, sill], 0x35383b);
    f.glazing([left + 1., tower - 1.], -3.4, [0.2, 3.7], [2.6, 3.5], 0x495a5e, 0xb9bfc0);
    f.glazing([strip, drum - 1.], -3.4, [0.2, 3.7], [2.6, 3.5], 0x495a5e, 0xb9bfc0);
    f.slab(Mat::DIM, [left + 1., drum - 1.], [-3.36, -3.34], [3.9, 4.], 0xf3ead2);
    let posts = js::round((drum - left) / 6.4);
    for i in js::through(0., posts, 1.) {
        drum_post(f, left + 1. + (drum - left - 1.) * i / posts, 0., [low, sill], 0.6, 0xb1b6b7);
    }
    f.slab(Mat::STEEL, [left - 0.5, drum + 2.], [-1.6, 3.6], [4.35, 4.55], 0x4c565d);
    f.slab(Mat::STEEL, [left - 0.6, drum + 2.1], [3.6, 3.95], [4.25, 4.8], 0x9da4a7);
    for a in js::upto(left + 1.6, drum, 3.2) {
        f.box_(Mat::LAMP, a, 1.9, 4.33, 0.24, 0.03, 0.24, 0xfff3da);
    }
    let low_shop = cut_letters(b, "pyeongtaek-shop-low", [1024., 192.], &[("한빛플라자", 0.5, 0.84, 0.14, 0xeef1f1)]);
    f.letters(low_shop, drum - 7., 3.7, 5.6, 7.4, 1.39, 0.12);
    // Broad steps to the hall, beside the tower.
    for i in js::range(0., 18.) {
        f.slab(Mat::GRANITE, [tower - 0.4, strip - 0.4], [-0.4 - i * 0.3, -0.1 - i * 0.3], [low, (i + 1.) * 0.165], 0xb6b2a9);
    }
    let gate = entrance_board(b, "pyeongtaek-way-in", &[("1", "#3a6fc4")], ["평택", "Pyeongtaek", "平澤"], "1");
    f.box_(Mat::PAINT, (tower + strip) / 2. - 0.4, 4.05, 5.45, 7.6, 0.9, 0.16, 0x1d4f9e);
    f.sign(gate, (tower + strip) / 2. - 0.4, 4.14, 5.45, 7.4, 0.85);
    square(f, half);
}

/// Pale slabs with darker bands, pines in tubs, bowls of flowers and a bed.
fn square(f: &StreetFace, half: f64) {
    let worn = f.worn();
    f.pave(worn, [-half, half], [-3.4, 30.], 0xb7b3ab, 3., 0.);
    for a in js::upto(-half + 4., half, 8.) {
        f.pave(worn, [a, a + 1.1], [0., 30.], 0x8d8a85, 3., 0.012);
    }
    let rng = random(1650.);
    for (a, v) in [(-28., 12.), (-20., 17.), (-26., 24.), (-12., 22.), (2., 12.), (10., 12.)] {
        if !f.free(a, v, 2.) {
            continue;
        }
        let y = f.ground(a, v);
        f.box_(Mat::BASE, a, v, y + 0.45, 1.7, 0.9, 1.7, 0x7a4f33);
        for h in [0.12, 0.42, 0.72] {
            f.box_(Mat::BASE, a, v, y + h, 1.76, 0.05, 1.76, 0x55351f);
        }
        f.box_(Mat::BASE, a, v, y + 0.92, 1.56, 0.06, 1.56, 0x4c4032);
        let p = f.at(a, v, y + 0.9);
        tree(f.b, p.x, p.y, p.z, 3.4 + rng.next() * 0.9, &rng, 1.1, false);
    }
    let bowl = |a: f64, v: f64, y: f64, r: f64| {
        f.pole(Mat::BASE, a, v, [y, y + 0.35], r * 0.7, 0x8a5a43);
        f.pole(Mat::BASE, a, v, [y + 0.35, y + 0.6], r, 0x9a674d);
        for i in 0..14 {
            let (t, q) = (i as f64 * 2.4, r * 0.8 * js::sqrt((i as f64 + 0.5) / 14.));
            f.box_(Mat::BASE, a + q * js::cos(t), v + q * js::sin(t), y + 0.68 + rng.next() * 0.1, r * 0.4, 0.2, r * 0.4, [0xb0508e, 0x7d4a9c, 0xd9739f, 0x5f8a48][i % 4]);
        }
    };
    for (a, v) in [(8., 17.), (14., 15.), (13., 20.), (20., 17.)] {
        if f.free(a, v, 1.6) {
            bowl(a, v, f.ground(a, v), 0.95);
        }
    }
}
