//! Bupyeong (152): the department store over the tracks and its back door.
//!
//! North side, photographs 24563, 26260, 28228 and 25872: a stone base with an
//! arched way in, a curtain wall of blue glass, a crown of pale panels, a
//! staircase tower with billboards, and lower wings under rows of glazed
//! vaults. South side, 26226 and 26197 (2013): the open stairs among market
//! stalls under a large name board, and a brick house of one storey. The
//! length follows the OSM footprint; heights are read off storeys and cars and
//! are estimates. Shops and advertisements are invented.
use super::street_face::{StreetFace, board, cut_letters, entrance_board, poster, spaced};
use crate::canvas::css;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const STONE: u32 = 0xbfb6aa;
const GLASS: u32 = 0x47809f;
const CROWN: u32 = 0xd9d9d1;
const MULLION: u32 = 0x9fb4be;

/// Roof of the wings; the main block rises above it.
pub const WINGS: f64 = 16.2;

pub fn bupyeong_north(f: &StreetFace, half: f64, deep: f64) {
    let b = f.b;
    let (left, right) = (-33., 33.);
    let tower = 19.;
    let low = -2.;
    // Base with pairs of small windows below the glass, along the whole front.
    f.slab(PANEL, [-half, half], [-0.4, 0.], [4.2, 11.], STONE);
    f.slab(Mat::BASE, [-half, half], [-0.3, 0.14], [10.86, 11.2], 0xa79d91);
    f.slab(Mat::BASE, [-half, half], [-0.3, 0.1], [4.05, 4.35], 0xa79d91);
    f.slab(Mat::STEEL, [-half, half], [-0.46, -0.42], [low, 4.2], 0x2b3438);
    for x in js::through(-half + 1., half - 1., (2. * half - 2.) / 18.) {
        f.slab(PANEL, [x - 0.7, x + 0.7], [-0.5, 0.05], [low, 4.2], STONE);
        f.box_(Mat::GRANITE, x, 0., 0.3, 1.6, 0.9, 0.3, 0x8e877e);
    }
    f.glazing([-half + 1., half - 1.], -0.36, [low, 3.6], [2.2, 2.8], 0x3b4a50, 0x8b9496);
    for x in js::through(-half + 4., half - 4., (2. * half - 8.) / 20.) {
        for o in [-0.75, 0.75] {
            f.slab(Mat::STEEL, [x + o - 0.55, x + o + 0.55], [0., 0.05], [7.7, 9.1], 0x3e5866);
            f.box_(Mat::BASE, x + o, 0.06, 7.62, 1.3, 0.14, 0.12, 0xd6d0c6);
            f.box_(Mat::PAINT, x + o, 0.07, 8.4, 0.06, 1.4, 0.05, 0xb9bfc0);
        }
    }
    // Gilded arch over the way into the station.
    let (centre, reach) = (-5., 15.);
    let arch = |t: f64, h: f64| [centre + reach * t, 0.2, 3.9 + h * (1. - t * t)];
    let n = 24.;
    for i in js::range(0., n) {
        let (p, q) = (i / n * 2. - 1., (i + 1.) / n * 2. - 1.);
        f.quad(Mat::STEEL, [[arch(p, 0.)[0], 0.12, 3.8], [arch(q, 0.)[0], 0.12, 3.8], [arch(q, 2.6)[0], 0.12, arch(q, 2.6)[2]], [arch(p, 2.6)[0], 0.12, arch(p, 2.6)[2]]], 0x4d5a5c, 2.);
        f.rod(arch(p, 2.6), arch(q, 2.6), 0.17, 0xd9a93c);
        f.rod(arch(p, 2.2), arch(q, 2.2), 0.08, 0xb98d35);
        f.rod(arch(p, 0.), arch(p, 2.6), 0.05, 0xb98d35);
    }
    let hall = cut_letters(b, "bupyeong-hall-letters", [1024., 192.], &[("부평역 민자역사", 0.5, 0.8, 0.04, 0xc79a35)]);
    f.letters(hall, centre, 0.2, 9.9, 9.6, 1.6, 0.12);
    let gate = entrance_board(b, "bupyeong-way-in", &[("1", "#3a6fc4"), ("I1", "#7ca8d5")], ["부평", "Bupyeong", "富平"], "");
    f.box_(Mat::PAINT, centre, 0.3, 3.35, 9., 1.05, 0.2, 0x1d4f9e);
    f.sign(gate, centre, 0.41, 3.35, 8.9, 1.02);

    // Main block above the wings.
    f.slab(PANEL, [left, right], [-deep, -0.6], [WINGS - 0.5, 32.4], 0xcdcac1);
    f.slab(Mat::BASE, [left - 0.3, right + 0.3], [-deep - 0.3, 0.25], [32.2, 32.7], 0xb9b7b0);
    f.glazing([left, tower], 0., [11.2, 23.6], [2.05, 1.55], GLASS, MULLION);
    f.glazing([left, tower - 8.], -deep, [WINGS, 23.6], [4., 3.1], GLASS, MULLION);
    f.slab(PANEL, [left, tower], [-0.6, 0.12], [23.6, 32.2], CROWN);
    for y in js::upto(24.8, 32., 1.2) {
        f.slab(Mat::BASE, [left, tower], [0.12, 0.135], [y - 0.02, y + 0.02], 0x9d9e99);
    }
    for x in js::upto(left + 2.05, tower, 2.05) {
        f.slab(Mat::BASE, [x - 0.02, x + 0.02], [0.12, 0.135], [23.6, 32.2], 0x9d9e99);
    }
    f.slab(Mat::STEEL, [-28., -13.], [0.13, 0.16], [29.4, 30.2], 0x3a6d90);
    for i in js::range(0., 5.) {
        f.slab(Mat::STEEL, [7.4 + i * 2., 9. + i * 2.], [0.13, 0.17], [27., 29.6], 0x47647a);
        f.box_(Mat::BASE, 9.2 + i * 2., 0.2, 28.3, 0.2, 2.8, 0.16, 0xc3c3bb);
    }
    // Side walls of the block over the wings.
    for x in [left, right] {
        f.slab(Mat::STEEL, [x - 0.62, x + 0.62], [-deep + 6., -6.], [WINGS + 1., 21.5], 0x4d8098);
        for v in js::upto(-deep + 6., -5.9, 4.) {
            f.box_(Mat::PAINT, x, v, (WINGS + 22.5) / 2., 1.3, 21.5 - WINGS - 1., 0.12, MULLION);
        }
    }

    // Staircase tower: three stone fins and two bays of dark glass between them.
    f.slab(PANEL, [tower, right], [-6., -0.2], [-1., 24.], 0xaea79d);
    for x in [tower + 0.9, (tower + right) / 2., right - 0.9] {
        f.slab(PANEL, [x - 0.95, x + 0.95], [-0.2, 1.6], [-1., 24.5], 0xb9b2a8);
    }
    for x in [tower + 3.95, right - 3.95] {
        for (o, v) in [(-1.5, 0.45), (0., 1.05), (1.5, 0.45)] {
            f.slab(Mat::STEEL, [x + o - 0.76, x + o + 0.76], [-0.2, v], [4.5, 23.8], 0x2c4457);
        }
        for y in js::upto(6., 23.8, 1.6) {
            f.box_(Mat::PAINT, x, 0.6, y, 4.4, 0.08, 1.1, 0x9aa4a8);
        }
    }
    f.slab(Mat::BASE, [tower - 0.4, right + 0.4], [-7., 2.2], [24.5, 33.6], 0x6d7377);
    let sky = poster(b, "bupyeong-sky", [1024., 640.], "#2f56a8", "#f7f6ee", &[("부평역 앞 새 아파트", 0.22, 0.13), ("하늘마루 33층", 0.48, 0.2), ("분양 상담 받습니다", 0.78, 0.13)]);
    f.sign(sky, (tower + right) / 2., 2.24, 29.05, 14.4, 8.8);
    f.side_sign(sky, right + 0.44, -2.4, 29.05, 9., 5.6, 1.);
    // Long board across the glass and the crown, on a steel frame.
    f.box_(Mat::STEEL, 3.4, 1., 23.7, 30.6, 4.9, 1.3, 0x8d9496);
    let long = poster(b, "bupyeong-long", [2048., 320.], "#e9e9e4", "#8b2f55", &[("별빛시네마 6F   ·   한마음 웨딩홀 5F", 0.5, 0.42)]);
    f.sign(long, 3.4, 1.67, 23.7, 30., 4.5);
    for x in js::upto(-11., 18., 2.) {
        f.rod([x, 1.6, 26.2], [x, 1.9, 26.9], 0.03, 0x6d7377);
    }
    for (id, x, y, w, h, ground, ink, text) in [
        ("bupyeong-mart", -23.4, 21., 13., 3.2, "#f0ede6", "#b3322c", "큰마당마트"),
        ("bupyeong-home", -15.6, 15.6, 7.4, 6.4, "#c23a37", "#ffffff", "생활가전관"),
        ("bupyeong-wear", -30., 21., 2.6, 2.6, "#b8322f", "#ffffff", "의류"),
    ] {
        let key = poster(b, id, [512., js::round(512. * h / w)], ground, ink, &[(text, 0.5, if h > 5. { 0.24 } else { 0.55 })]);
        f.box_(Mat::STEEL, x, 0.24, y, w + 0.1, h + 0.1, 0.3, 0xb9bcbc);
        f.sign(key, x, 0.4, y, w, h);
    }
    for (i, x) in [-29.6, -26.6, -6.2, -2.8].into_iter().enumerate() {
        f.box_(Mat::PAINT, x, 0.3, 15.4, 1.35, 7.2, 0.12, [0xe7ebe4, 0xdc7c94, 0xe8e6dd, 0xd98aa0][i]);
        for j in js::range(0., 6.) {
            f.box_(Mat::PAINT, x, 0.37, 18. - j * 1.05, 0.72, 0.62, 0.02, if i % 2 == 0 { 0x3f7a5a } else { 0xf5efe9 });
        }
    }
    // Name on a white lattice over the crown.
    let name = cut_letters(b, "bupyeong-roof-letters", [1024., 448.], &[("부평역", 0.36, 0.52, 0.12, 0x2563ad), ("Bupyeong Station 富平驛", 0.82, 0.17, 0., 0x2563ad)]);
    f.letters(name, -8., 0.3, 35.6, 8.6, 3.76, 0.14);
    for x in js::through(-12.6, -3.4, 1.84) {
        f.rod([x, 0.05, 32.2], [x, 0.05, 37.6], 0.045, 0xe3e6e4);
    }
    for y in js::through(33.5, 37.6, 0.82) {
        f.rod([-12.6, 0.05, y], [-3.4, 0.05, y], 0.045, 0xe3e6e4);
    }
    let sale = poster(b, "bupyeong-sale", [640., 448.], "#2a8fc4", "#ffffff", &[("여름맞이", 0.25, 0.2), ("알뜰 장터", 0.6, 0.34)]);
    f.box_(Mat::STEEL, -8., 0.3, 28.8, 9.4, 5.6, 0.3, 0xe3e6e4);
    f.sign(sale, -8., 0.46, 28.7, 8.9, 5.2);

    // Wings: glass above the base and vaults whose open ends face the square.
    for [a, z] in [[-half, left], [right, half]] {
        f.glazing([a, z], 0., [11.2, WINGS], [2.05, 1.7], GLASS, MULLION);
        let count = 4.;
        let w = (z - a) / count;
        for i in js::range(0., count) {
            let m = a + (i + 0.5) * w;
            let rim = |t: f64, k: f64| [m - k * w / 2. * js::cos(t), WINGS + 0.35 + k * 3.4 * js::sin(t)];
            let parts = 12.;
            for j in js::range(0., parts) {
                let ([p, y], [q, h]) = (rim(j * PI / parts, 1.), rim((j + 1.) * PI / parts, 1.));
                let back = -deep * 0.62;
                f.quad(Mat::STEEL, [[p, 0.5, y], [q, 0.5, h], [q, back, h], [p, back, y]], if j == 0. || j == parts - 1. { 0xb8bbb4 } else { 0xcfd0c4 }, 1.);
                f.quad(Mat::STEEL, [[p, 0.05, WINGS + 0.35], [q, 0.05, WINGS + 0.35], [q, 0.05, h], [p, 0.05, y]], 0x5d8597, 1.);
                f.rod([p, 0.5, y], [q, 0.5, h], 0.16, 0xe6e6df);
                if j % 3. == 0. {
                    f.rod([p, 0.1, WINGS + 0.35], [p, 0.1, y], 0.05, 0xdadcd6);
                }
            }
        }
        f.slab(Mat::BASE, [a, z], [-0.4, 0.6], [WINGS, WINGS + 0.4], 0xc9c9c0);
    }
}

/// Way out to the market. `tall` is the height of the wall behind it.
pub fn bupyeong_south(f: &StreetFace, tall: f64) {
    let b = f.b;
    let low = -1.6;
    // Only up to the windows: the wall of the hall bends with the track and
    // would come through a taller plate in one half.
    f.slab(PANEL, [-52., 52.], [-0.5, -0.3], [low, js::min(tall, 6.6)], 0xd2cdc3);
    // Brick house of the staff with a deep blue and white fascia.
    let brick = 0x7a4c40;
    f.slab(Mat::BASE, [-40., -9.], [-0.3, 3.6], [low, 3.4], brick);
    for y in js::upto(0.2, 3.3, 0.24) {
        f.slab(Mat::BASE, [-40., -9.], [3.6, 3.606], [y - 0.012, y + 0.012], 0x9a7468);
    }
    for (x, w, y, h) in [(-37.5, 2., 2.2, 0.9), (-34.6, 2., 2.2, 0.9), (-31., 1.7, 2.2, 0.8), (-14., 2.2, 2.2, 0.9), (-11., 1.8, 2.2, 0.9)] {
        f.glazing([x - w / 2., x + w / 2.], 3.66, [y - h / 2., y + h / 2.], [0.7, 0.9], 0x40525a, 0xe5e7e5);
    }
    f.doorway([-26.6, -23.4], 3.62, 2.5, 0xc3c8c8);
    f.doorway([-21.8, -17.6], 3.62, 2.5, 0x4d3a34);
    f.slab(Mat::PAINT, [-40.6, -8.6], [-0.3, 4.6], [3.4, 4.25], 0xe4e7e7);
    f.slab(Mat::PAINT, [-40.62, -8.58], [-0.3, 4.62], [3.62, 4.08], 0x2f6fb4);
    let slim = entrance_board(b, "bupyeong-south-slim", &[("1", "#3a6fc4")], ["부평", "Bupyeong", "富平"], "7");
    f.sign(slim, -19.6, 4.64, 3.85, 3.9, 0.45);

    // Open stairs between the stalls, up to the hall.
    let (a, z, head) = (-3.8, 4.6, 5.2);
    let steps = 26.;
    let rise = 4.6 / steps;
    f.slab(Mat::STEEL, [a, z], [-0.3, -0.26], [low, head], 0x3a3f41);
    for i in js::range(0., steps) {
        f.slab(Mat::GRANITE, [a, z], [3.3 - i * 0.14, 3.44 - i * 0.14], [i * rise - 0.4, (i + 1.) * rise], 0xaaa69d);
    }
    for x in [a, z] {
        f.slab(PANEL, [x - 0.35, x + 0.35], [-0.3, 4.2], [low, head], 0xb9b6ae);
    }
    f.slab(Mat::LAMP, [a + 1.2, a + 1.35], [0.4, 3.4], [head - 0.1, head - 0.04], 0xfff6df);
    f.slab(Mat::LAMP, [z - 1.35, z - 1.2], [0.4, 3.4], [head - 0.1, head - 0.04], 0xfff6df);
    f.slab(Mat::BASE, [a - 0.7, z + 0.7], [-0.3, 4.6], [head, head + 0.2], 0xb4b8b8);
    f.slab(Mat::PAINT, [a - 0.7, z + 4.], [4.3, 4.7], [head, head + 1.55], 0xc3ccd3);
    f.slab(Mat::PAINT, [a - 0.7, z + 4.], [4.7, 4.72], [head + 0.35, head + 1.25], 0x3a76b8);
    let wide = entrance_board(b, "bupyeong-south", &[("1", "#3a6fc4")], ["부평", "Bupyeong", "富平"], "7");
    f.sign(wide, 0.6, 4.74, head + 0.8, 7.6, 0.87);
    // Name board on its two posts, angled to nobody: it faces the market.
    let big = board(b, "bupyeong-south-name", [1024., 560.], 0.85, |p, w, h| {
        p.set_fill_style(css("#34478f"));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(css("#fff"));
        spaced(p, "부평역", [w / 2., h * 0.32], h * 0.42, 0.12, w * 0.86);
        spaced(p, "Bupyeong Station | 富平驛", [w / 2., h * 0.68], h * 0.13, 0., w * 0.9);
        p.fill_rect(w * 0.06, h * 0.79, w * 0.88, 4.);
        spaced(p, "남부 출입구", [w / 2., h * 0.89], h * 0.12, 0.03, w * 0.9);
    });
    f.box_(Mat::BASE, 0.2, 3.4, head + 4.3, 7.8, 5., 0.7, 0x7d878d);
    f.box_(Mat::PAINT, 0.2, 3.85, head + 4.7, 7.3, 4.05, 0.24, 0x3a4b91);
    f.sign(big, 0.2, 3.98, head + 4.7, 7.2, 3.94);
    for x in [-2.4, 2.8] {
        f.box_(Mat::STEEL, x, 3.4, head + 1.2, 0.35, 2., 0.35, 0x6b7478);
    }
    // Glazed lobby with a green barrel beside the board.
    let (u, w) = (5.8, 13.4);
    f.slab(Mat::BASE, [u - 0.6, w + 0.8], [-0.3, 4.4], [head - 0.15, head + 0.2], 0xc3c0b7);
    f.glazing([u, w], 3.6, [head + 0.2, head + 3.2], [1.5, 1.], 0x7fa69a, 0xe8ebe6);
    let n = 10.;
    for i in js::range(0., n) {
        let rim = |i: f64| [(u + w) / 2. - (w - u) / 2. * 1.06 * js::cos(PI * i / n), head + 3.2 + 1.6 * js::sin(PI * i / n)];
        let ([p, y], [q, h]) = (rim(i), rim(i + 1.));
        f.quad(Mat::STEEL, [[p, 4.1, y], [q, 4.1, h], [q, -0.3, h], [p, -0.3, y]], 0x6fb08e, 1.);
        f.quad(Mat::STEEL, [[p, 3.6, head + 3.2], [q, 3.6, head + 3.2], [q, 3.6, h], [p, 3.6, y]], 0x8fc0a8, 1.);
        f.rod([p, 4.1, y], [q, 4.1, h], 0.09, 0xe8ebe6);
    }
    // Rail of the terrace, and the stalls below it.
    for y in [0.4, 0.75, 1.1] {
        f.rod([w + 0.8, 4.3, head + y], [44., 4.3, head + y], 0.03, 0xaeb4b5);
    }
    f.slab(Mat::BASE, [w + 0.8, 44.], [-0.3, 4.4], [head - 0.15, head + 0.1], 0xc3c0b7);
    let shops = [("떡집", 0xe2d9ae, 0x3b7a4c), ("분식", 0x2b2624, 0xb93b30), ("만두", 0xd8d4c8, 0xb8443a), ("과일", 0x7f8f9a, 0x4c8450), ("신발", 0x8a5a40, 0x9a3a32), ("옷수선", 0x40566b, 0x35586f)];
    for (i, (word, ground, awning)) in shops.into_iter().enumerate() {
        let x = 7.6 + i as f64 * 5.6;
        f.slab(Mat::BASE, [x - 2.7, x + 2.7], [-0.3, 3.2], [low, 4.9], 0x8c8880);
        f.slab(Mat::DIM, [x - 2.4, x + 2.4], [3.2, 3.24], [0.7, 2.7], 0x8b7a5a);
        f.slab(Mat::BASE, [x - 2.3, x + 2.3], [3.2, 4.1], [low, 0.8], 0x9a7c58);
        let rng = random(1520. + i as f64);
        for k in js::range(0., 9.) {
            f.box_(Mat::BASE, x - 2. + k * 0.5, 3.75, 0.92, 0.4, 0.24, 0.55, [0xc9593f, 0xd9b44a, 0x7c9a52, 0xe5e0d2][(rng.next() * 4.) as usize]);
        }
        let key = poster(b, &format!("bupyeong-stall-{i}"), [512., 128.], &format!("#{ground:06x}"), if ground > 0xc00000 { "#5a3424" } else { "#f6f0e2" }, &[(word, 0.52, 0.7)]);
        f.box_(Mat::BASE, x, 3.3, 4.2, 5.2, 1.3, 0.22, ground);
        f.sign(key, x, 3.42, 4.2, 5., 1.25);
        f.quad(Mat::BASE, [[x - 2.6, 5.2, 2.75], [x + 2.6, 5.2, 2.75], [x + 2.6, 3.4, 3.5], [x - 2.6, 3.4, 3.5]], awning, 1.);
        f.slab(Mat::BASE, [x - 2.6, x + 2.6], [5.18, 5.2], [2.5, 2.76], awning);
        for o in [-2.5, 2.5] {
            f.rod([x + o, 5.15, 0.], [x + o, 5.15, 2.75], 0.03, 0xb4b8b8);
        }
    }
    // Shuttered stall on the left.
    f.slab(Mat::BASE, [-8.6, -4.4], [-0.3, 3.4], [low, 3.2], 0xa5a7a3);
    for y in js::upto(0.1, 3., 0.12) {
        f.slab(Mat::STEEL, [-8.4, -4.6], [3.4, 3.42], [y, y + 0.08], 0xc9cbc7);
    }
    for (y, c) in [(1.2, 0xd98a3a), (1.45, 0xd8c14a), (1.7, 0x5f94b8)] {
        f.slab(Mat::PAINT, [-8.4, -4.6], [3.42, 3.44], [y - 0.05, y + 0.05], c);
    }
    f.quad(Mat::BASE, [[-8.8, 5., 3.], [-4.2, 5., 3.], [-4.2, 3.2, 3.5], [-8.8, 3.2, 3.5]], 0x8f3a35, 1.);
}
