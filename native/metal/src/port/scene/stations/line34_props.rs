//! src/scene/stations/line34-props.ts
//!
//! Single objects read from platform photographs of Lines 3 and 4. Links are in
//! docs/seoul-line34-platforms.md. Sizes and places along the platform are estimates.
use crate::canvas::{Pen, css};
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::{Batch, HALF, P, P3, WHITE};
use crate::scene::stations::hall_fittings::print;
use crate::scene::stations::hall_stands::{station_plan, write};
use crate::scene::stations::plastic_seats::EIGHT;
use crate::scene::stations::platform_furniture::Shop;

/// Rescue lockers beside the window seats of Changdong and Oksu.
pub fn wall_locker_color(route: &str, id: &str) -> Option<u32> {
    match (route, id) {
        ("K4", "412") => Some(0x1d55a5),
        ("K3", "335") => Some(0x1f7a4c),
        _ => None,
    }
}
/// `s` points from the platform to the wall behind the locker.
pub fn wall_locker(b: &Batch, d: f64, x: f64, s: f64, f: f64, color: u32) {
    let w = 0.56;
    let l = 0.92;
    let h = 1.95;
    let front = x - s * w / 2.;
    b.box_(Mat::PAINT, d, x, f + h / 2. + 0.04, w, h, l, color);
    b.box_(Mat::RUBBER, d, x, f + 0.03, w - 0.05, 0.06, l - 0.05, 0x25282b);
    b.box_(Mat::GLASS, d, front - s * 0.006, f + 1.12, 0.012, 1.45, l - 0.2, 0x9fb3ad);
    b.box_(Mat::PAINT, d, front - s * 0.008, f + h - 0.12, 0.014, 0.16, l - 0.12, 0xe6e9e6);
    b.box_(Mat::STEEL, d + l / 2. - 0.09, front - s * 0.02, f + 1.05, 0.03, 0.2, 0.04, 0xb9bcbd);
}
/// Dongjak: glazed lift shaft between steel posts, its doors towards the
/// middle of the platform.
pub fn platform_lift(b: &Batch, d: f64, x: f64, f: f64, top: f64, face: f64) {
    let w = 2.1;
    let l = 2.2;
    let door = 2.12;
    let steel = 0xb4b6b5;
    for p in [-1., 1.] {
        for q in [-1., 1.] {
            b.box_(Mat::STEEL, d + p * l / 2., x + q * w / 2., (f + top) / 2., 0.16, top - f, 0.16, steel);
        }
    }
    for h in [f + 0.1, f + door + 0.36, top - 0.1] {
        for q in [-1., 1.] {
            b.box_(Mat::STEEL, d, x + q * w / 2., h, 0.1, 0.16, l, steel);
        }
        for p in [-1., 1.] {
            b.box_(Mat::STEEL, d + p * l / 2., x, h, w, 0.16, 0.1, steel);
        }
    }
    let mid = (f + top) / 2.;
    for q in [-1., 1.] {
        b.box_(Mat::GLASS, d, x + q * w / 2., mid, 0.03, top - f - 0.3, l - 0.16, 0x9fbdbd);
    }
    b.box_(Mat::GLASS, d - face * l / 2., x, mid, w - 0.16, top - f - 0.3, 0.03, 0x9fbdbd);
    b.box_(Mat::GLASS, d + face * l / 2., x, (f + door + top) / 2. + 0.2, w - 0.16, top - f - door - 0.6, 0.03, 0x9fbdbd);
    let e = d + face * l / 2.;
    for q in [-1., 1.] {
        b.box_(Mat::GLASS, e, x + q * 0.78, f + door / 2. + 0.12, 0.42, door, 0.03, 0x9fbdbd);
        b.box_(Mat::STEEL, e, x + q * 0.27, f + door / 2. + 0.08, 0.52, door, 0.06, 0xc2c4c3);
        b.box_(Mat::GLASS, e + face * 0.034, x + q * 0.24, f + 1.3, 0.16, 1.1, 0.012, 0x4f6468);
    }
    b.box_(Mat::STEEL, e + face * 0.02, x, f + door + 0.2, w, 0.2, 0.1, 0xcfd1d0);
    b.box_(Mat::STEEL, e + face * 0.06, x + 0.62, f + 1.1, 0.09, 0.3, 0.02, 0x6b7072);
    // The car waits at the platform.
    b.box_(Mat::PAINT, d - face * 0.06, x, f + 1.2, w - 0.36, 2.3, 0.05, 0xcfcdc6);
    b.box_(Mat::LAMP, d, x, f + 2.36, 1.2, 0.03, 1.2, 0xf1f4ff);
    b.face(Mat::SHADOW, d, x, f + 0.03, w + 0.7, l + 0.7, 0., WHITE, -HALF);
}
/// Island platforms of Seoul Metro, where the free-standing board has a blue head
/// on bright round posts (Seoul Nat'l Univ. of Education, 28519). The others
/// share its design.
pub fn info_stand_stop(route: &str, id: &str) -> bool {
    match route {
        "K3" => ("320"..="342").contains(&id),
        "K4" => ("409"..="433").contains(&id),
        _ => false,
    }
}
pub fn info_stand(b: &Batch, d: f64, x: f64, f: f64) {
    let (long, high) = (2.6, 1.5);
    b.box_(Mat::STEEL, d, x, f + 1.42, 0.07, high + 0.06, long + 0.06, 0xaab0b2);
    for s in [-1., 1.] {
        b.face(station_plan(b), d, x + s * 0.041, f + 1.42, long, high, s * HALF, WHITE, 0.);
        b.pole(Mat::STEEL, d + s * (long / 2. + 0.06), x, f + 1.1, 0.03, 2.2, 0xc3c8c9);
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 0.9, long + 0.5, 0., WHITE, -HALF);
}
fn block(p: &Pen, color: &str, x: f64, y: f64, w: f64, h: f64) {
    p.set_fill_style(css(color));
    p.fill_rect(x, y, w, h);
}
/// A crumpled foil bag, `n` picks its creases.
fn foil(p: &Pen, n: u32, x: f64, y: f64, w: f64, h: f64) {
    const TONES: [&str; 5] = ["#d6dadd", "#8f959a", "#eef1f2", "#686e74", "#b4babe"];
    let at = |k: u32| f64::from((n * 37 + k * 53 + n * k * 11) % 97) / 97.;
    p.set_fill_style(css("#a9afb4"));
    p.begin_path();
    p.move_to(x + w * 0.12, y);
    p.line_to(x + w * 0.86, y + h * 0.05);
    p.line_to(x + w, y + h * 0.55);
    p.line_to(x + w * 0.92, y + h);
    p.line_to(x + w * 0.06, y + h);
    p.line_to(x, y + h * 0.5);
    p.fill();
    for k in 0..14 {
        let (u, v) = (0.1 + 0.62 * at(k * 3), 0.08 + 0.66 * at(k * 3 + 1));
        let (a, c) = (0.1 + 0.18 * at(k * 3 + 2), 0.08 + 0.2 * at(k + 41));
        p.set_fill_style(css(TONES[(k % 5) as usize]));
        p.begin_path();
        p.move_to(x + w * u, y + h * v);
        p.line_to(x + w * (u + a), y + h * (v + c * 0.4));
        p.line_to(x + w * (u + a * 0.3), y + h * (v + c));
        p.fill();
    }
}
/// Front of the relief cabinet of Seoul Metro, 1.2 by 1.94 m: foil bags on
/// blue shelves behind glass, a blue strip across the middle (28564, 20120).
fn relief_front(p: &Pen) {
    block(p, "#4a7fd0", 0., 0., 600., 970.);
    for (x, y, w, h) in [(24., 24., 268., 130.), (308., 24., 268., 130.), (24., 166., 268., 122.), (308., 166., 268., 122.), (24., 300., 268., 116.), (308., 300., 268., 116.)] {
        block(p, "#23292f", x, y, w, h);
        for i in 0..3u32 {
            foil(p, i + (x + y) as u32, x + 6. + f64::from(i) * 86., y + 22., 84., h - 24.);
        }
    }
    for (x, y, w, h) in [(24., 520., 140., 426.), (178., 520., 398., 90.), (178., 622., 398., 132.), (178., 766., 398., 180.)] {
        block(p, "#262c32", x, y, w, h);
    }
    foil(p, 5, 386., 634., 150., 118.);
    for i in 0..3u32 {
        foil(p, 11 + i, 186. + f64::from(i) * 128., 790., 124., 154.);
    }
    block(p, "#1646b4", 0., 418., 600., 100.);
    p.set_fill_style(css("#ffffff"));
    p.begin_path();
    p.arc(92., 458., 27., 0., PI * 2.);
    p.fill();
    block(p, "#ffffff", 70., 470., 58., 30.);
    block(p, "#1646b4", 84., 458., 34., 16.);
    write(p, "구호용품 보관함", 350., 454., 50., 400., "#ffffff");
    write(p, "Relief Goods Storage", 350., 496., 23., 300., "#dfe8fb");
    for (x, y) in [(62., 156.), (330., 524.)] {
        block(p, "#c8232b", x, y, 200., 34.);
        write(p, "화재발생시 사용", x + 100., y + 18., 24., 180., "#ffffff");
    }
    block(p, "#f3f2ee", 344., 160., 190., 142.);
    block(p, "#c8232b", 344., 160., 190., 30.);
    block(p, "#e9e8e2", 34., 532., 118., 104.);
    for i in 0..5 {
        block(p, "#c8232b", 356. + f64::from(i) * 35., 234., 24., 26.);
    }
    for i in 0..6 {
        block(p, "#5d6367", 44. + f64::from(i % 3) * 36., 546. + f64::from(i / 3) * 42., 24., 32.);
    }
    block(p, "#e2c62f", 312., 382., 180., 32.);
    write(p, "감시 카메라 작동중", 402., 399., 20., 170., "#23272b");
    block(p, "#e2c62f", 44., 790., 58., 82.);
    block(p, "#20824c", 50., 796., 46., 48.);
}
/// Side of it: the name down a white strip in a red frame over a round mark.
fn relief_side(p: &Pen) {
    block(p, "#4a7fd0", 0., 0., 220., 970.);
    block(p, "#c8232b", 48., 40., 124., 452.);
    block(p, "#f7f6f2", 62., 54., 96., 424.);
    for (i, c) in ["구", "호", "용", "품", "보", "관", "함"].into_iter().enumerate() {
        write(p, c, 110., 88. + i as f64 * 59., 52., 80., "#b01f27");
    }
    for (r, color) in [(66., "#ffffff"), (56., "#1f5fc0")] {
        p.set_fill_style(css(color));
        p.begin_path();
        p.arc(110., 640., r, 0., PI * 2.);
        p.fill();
    }
    block(p, "#ffffff", 84., 612., 52., 24.);
    block(p, "#ffffff", 98., 640., 24., 34.);
}
/// Front of the olive steel cabinet of Korail with masks for a fire (29326).
fn mask_front(p: &Pen) {
    block(p, "#747a58", 0., 0., 600., 970.);
    for x in [34., 312.] {
        block(p, "#2b2d29", x, 40., 254., 820.);
        for i in 0..5 {
            let y = 190. + f64::from(i) * 160.;
            block(p, "#5b6048", x, y, 254., 10.);
            block(p, if i > 2 { "#8a2f2c" } else { "#565a55" }, x + 20., y - 84., 214., 84.);
        }
    }
    block(p, "#f4f3ee", 44., 46., 96., 806.);
    for (i, c) in ["화", "재", "용", "마", "스", "크", "보", "관", "함"].into_iter().enumerate() {
        write(p, c, 92., 96. + i as f64 * 88., 72., 90., "#bf2a26");
    }
    block(p, "#efeee8", 320., 60., 238., 82.);
    write(p, "화재발생시 사용", 439., 102., 30., 220., "#a5272a");
    block(p, "#24476f", 320., 156., 238., 300.);
    for i in 0..6 {
        block(p, "#c9cfd2", 334. + f64::from(i % 2) * 112., 214. + f64::from(i / 2) * 76., 98., 62.);
    }
    block(p, "#e2b92f", 362., 470., 150., 42.);
}
fn mask_side(p: &Pen) {
    block(p, "#747a58", 0., 0., 220., 970.);
    block(p, "#24303a", 48., 110., 124., 120.);
    block(p, "#147a4a", 30., 400., 160., 190.);
    p.set_fill_style(css("#ffffff"));
    p.begin_path();
    p.arc(104., 470., 38., 0., PI * 2.);
    p.fill();
    block(p, "#ffffff", 88., 508., 32., 44.);
}
/// Glazed relief cabinet of Lines 3 and 4, 1.2 m wide. `s` points away from
/// the wall behind it. Zero is among the columns,
/// where people come from both ends and either end shows the front.
pub fn relief_case(b: &Batch, route: &str, id: &str, d: f64, x: f64, s: f64, f: f64) {
    let (wide, deep, high) = (1.2, 0.44, 1.94);
    let korail = if route.starts_with("K3") { id < "320" } else { id > "433" };
    let (front, side, paint) = if korail {
        (print(b, "mask-front", 600., 970., 0.74, mask_front), print(b, "mask-side", 220., 970., 0.74, mask_side), 0x747a58)
    } else {
        (print(b, "relief-front", 600., 970., 0.74, relief_front), print(b, "relief-side", 220., 970., 0.74, relief_side), 0x4a7fd0)
    };
    let y = f + 0.06 + high / 2.;
    let (across, along) = if s == 0. { (wide, deep) } else { (deep, wide) };
    b.box_(Mat::PAINT, d, x, y, across, high, along, paint);
    b.box_(Mat::RUBBER, d, x, f + 0.03, across - 0.03, 0.06, along - 0.03, 0x23272b);
    let (near, far) = (deep / 2. + 0.004, wide / 2. + 0.004);
    if s == 0. {
        b.face(front, d + near, x, y, wide, high, PI, WHITE, 0.);
        b.face(front, d - near, x, y, wide, high, 0., WHITE, 0.);
        for q in [-1., 1.] {
            b.face(side, d, x + q * far, y, deep, high, q * HALF, WHITE, 0.);
        }
    } else {
        b.face(front, d, x + s * near, y, wide, high, s * HALF, WHITE, 0.);
        for q in [-1., 1.] {
            b.face(side, d + q * far, x, y, deep, high, if q < 0. { 0. } else { PI }, WHITE, 0.);
        }
    }
    b.face(Mat::SHADOW, d, x, f + 0.028, across + 0.5, along + 0.5, 0., WHITE, -HALF);
}
/// Drink machines are dark green on Lines 3 and 4 (38330, 20120, 26380, 505).
pub fn vending_paint(line: &str) -> u32 {
    if matches!(line, "K3" | "K4") { 0x1f6a3e } else { 0xf1efe9 }
}
/// Indeogwon: shop against the wall, pale below and glazed above, with a dark head.
pub fn wall_shop(route: &str, id: &str) -> Option<Shop> {
    ((route, id) == ("K4", "440")).then_some(Shop { fascia: 0x565a60, frame: 0xc9cdcd, panel: 0xa9c9c8, open: true })
}
/// Anguk alone has these seats.
pub fn foot_seat_stop(route: &str, id: &str) -> bool {
    (route, id) == ("K3", "328")
}
/// Anguk: white eight-sided seat on a narrower foot round some of the columns.
/// Its sides are pierced with rows of small upright slots (848).
pub fn foot_seat(b: &Batch, d: f64, x: f64, f: f64, side: f64) {
    let holes = print(b, "foot-seat-holes", 512., 768., 0.88, |p| {
        p.set_fill_style(css("#e9e9e7"));
        p.fill_rect(0., 0., 512., 768.);
        p.set_fill_style(css("#4a4a4a"));
        for i in 0..26 {
            for j in 0..32 {
                // Gaps scattered along each file.
                if (i * 7 + j * 5 + i * j) % 6 != 0 {
                    p.fill_rect(20. + f64::from(i) * 18.4, 16. + f64::from(j) * 23.2, 4.5, 13.);
                }
            }
        }
    });
    for (o, q, turn) in [(0., 1., HALF), (0., -1., -HALF), (1., 0., PI), (-1., 0., 0.)] {
        b.face(holes, d + o * (side + 0.004), x + q * (side + 0.004), f + 1.72, side * 1.86, 2.1, turn, WHITE, 0.);
    }
    b.place(&EIGHT, Mat::BASE, d, x, f + 0.17, 1., 0.34, 1., 0xdededb);
    b.place(&EIGHT, Mat::BASE, d, x, f + 0.4, 1.36, 0.12, 1.36, 0xf0f0ee);
    b.face(Mat::SHADOW, d, x, f + 0.03, 3.3, 3.3, 0., WHITE, -HALF);
}
/// Painted stripes round the square posts of the open platforms, as the middle
/// above the floor, the height and the colour.
pub fn post_stripes(route: &str, id: &str) -> &'static [(f64, f64, u32)] {
    match (route, id) {
        ("K4", "445") => &[(1.32, 0.1, 0xd98f2b), (1.44, 0.14, 0xb63a2c), (1.56, 0.1, 0xd98f2b)],
        ("K4", "447") => &[(1.85, 0.2, 0xcf8650)],
        ("K4", "451") if !crate::material::WEB_LOOK => &[(1.95, 0.2, 0xa8362f), (1.77, 0.16, 0xe4e6e2), (1.6, 0.18, 0x3a7fb0)],
        ("K4", "454") => &[(0.6, 0.2, 0xd9902f), (0.81, 0.22, 0xa52f2c), (1.02, 0.2, 0xd9902f)],
        ("K4", "452") => &[(0.95, 0.3, 0xb5382f), (1.25, 0.3, 0xd9b23a)],
        _ => &[],
    }
}
/// Ansan line stations with an upright blue name strip on the canopy posts:
/// Banwol (#33688), Jungang (#27286) and Singil Oncheon (#6697).
pub fn blue_strips(route: &str, id: &str) -> bool {
    route == "K4" && matches!(id, "447" | "450" | "454")
}
/// Colour of the slats where such benches stand.
pub fn twin_bench_color(route: &str, id: &str) -> Option<u32> {
    ((route, id) == ("K3", "346")).then_some(0xa8322a)
}
/// Hangnyeoul: red slatted benches back to back, one between the columns.
pub fn twin_bench(b: &Batch, d: f64, x: f64, f: f64, color: u32) {
    twin_bench_on(b, d, x, f, color, color, 0x2b2c2e);
}
/// The same bench with its own colours for the uprights and the legs.
pub fn twin_bench_on(b: &Batch, d: f64, x: f64, f: f64, color: u32, upright: u32, leg: u32) {
    let long = 1.9;
    for q in [-1., 1.] {
        for o in [0.09, 0.21, 0.33, 0.45] {
            b.box_(Mat::PAINT, d, x + q * o, f + 0.42, 0.1, 0.05, long, color);
        }
        b.box_(Mat::PAINT, d, x + q * 0.055, f + 0.76, 0.045, 0.16, long - 0.12, color);
        b.box_(Mat::PAINT, d + q * 0.66, x, f + 0.58, 0.06, 0.42, 0.09, upright);
        b.box_(Mat::STEEL, d + q * 0.7, x, f + 0.37, 0.94, 0.06, 0.07, leg);
        for o in [-0.36, 0.36] {
            b.box_(Mat::STEEL, d + q * 0.7, x + o, f + 0.18, 0.09, 0.36, 0.07, leg);
        }
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 1.9, long + 0.7, 0., WHITE, -HALF);
}
/// Dongdaemun: towards Oido a block fills the middle of the island, and only
/// the ways along the doors are left. Offsets run from the middle of the
/// station towards Oido, `half` is half the width.
pub struct Block {
    pub from: f64,
    pub to: f64,
    pub half: f64,
}
pub fn centre_block_at(route: &str, id: &str) -> Option<Block> {
    ((route, id) == ("K4", "421")).then_some(Block { from: 66., to: 101., half: 1.2 }).or_else(|| super::k6_survey::block_at(route, id))
}
/// White panels over a dark foot, with a sky blue band at eye level.
pub fn centre_block(b: &Batch, a: f64, z: f64, x: f64, half: f64, f: f64, top: f64) {
    let white = 0xeceeec;
    let sky = 0x4a9fd2;
    let joint = 0x3c4044;
    let foot = f + 0.12;
    let low = f + 1.75;
    let high = f + 2.05;
    for s in [-1., 1.] {
        let face = x + s * half;
        let out = face + s * 0.006;
        b.sweep(Mat::BASE, a, z, &[P3(face, f, 0.5), P(face, foot)], 0x2a2829, 1.6, 3.2);
        b.sweep(Mat::PAINT, a, z, &[P3(face, foot, 0.95), P3(face, low, 1.03)], white, 1., 6.4);
        b.sweep(Mat::PAINT, a, z, &[P(face, low), P(face, high)], sky, 1., 6.4);
        b.sweep(Mat::PAINT, a, z, &[P3(face, high, 1.03), P3(face, top, 0.9)], white, 1., 6.4);
        for y in [low, high] {
            b.sweep(Mat::BASE, a, z, &[P(out, y - 0.007), P(out, y + 0.007)], joint, 1., 6.4);
        }
        for d in js::upto(a + 1.8, z - 0.3, 1.8) {
            b.sweep(Mat::BASE, d - 0.007, d + 0.007, &[P(out, foot), P(out, top)], joint, 1., 3.2);
        }
    }
    for d in [a + 0.04, z - 0.04] {
        let part = |from: f64, to: f64, color: u32| b.box_(Mat::PAINT, d, x, (from + to) / 2., half * 2. - 0.004, to - from, 0.08, color);
        part(f, foot, 0x2a2829);
        part(foot, low, white);
        part(low, high, sky);
        part(high, top, white);
    }
}
/// Yangjae: a ribbed pale strip and a glossy plum panel lean out from the head of
/// the platform screens to the ceiling (850, 5029).
pub fn plum_fascia(b: &Batch, a: f64, z: f64, x: f64, s: f64, low: f64, high: f64) {
    if high < low + 0.1 {
        return;
    }
    let near = x + s * 0.124;
    let rib = js::min(0.2, (high - low) * 0.35);
    b.sweep(Mat::BASE, a, z, &[P(x - s * 0.12, low), P(x - s * 0.12, high)], 0x8f8c88, 1.4, 3.2);
    b.sweep(Mat::BASE, a, z, &[P(near, low - 0.01), P(near, low + rib)], 0xd9d7d3, 1., 3.2);
    for i in js::range(0., 5.) {
        let h = low + (i + 0.5) * rib / 5.;
        b.sweep(Mat::BASE, a, z, &[P(near + s * 0.003, h - 0.006), P(near + s * 0.003, h + 0.006)], 0x8d8b88, 1., 3.2);
    }
    let far = near + s * js::min(0.26, (high - low - rib) * 0.6);
    b.sweep(Mat::PAINT, a, z, &[P(near + s * 0.02, low + rib), P(far, high)], 0x80626c, 1.4, 3.2);
    for d in js::upto(a + 1.5, z, 3.) {
        b.sweep(Mat::BASE, d - 0.006, d + 0.006, &[P(near + s * 0.023, low + rib), P(far + s * 0.003, high)], 0x4c3440, 1., 3.2);
    }
}
