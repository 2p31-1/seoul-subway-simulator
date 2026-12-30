//! Doors, cupboards and signs on the bare stretches of a ticket hall: grey
//! steel double doors with a defibrillator beside them and flush cupboards of
//! brushed steel with yellow warnings (39371, 39372, 36335), and the board
//! beside the gates about riding without a ticket (32326, 23435), and one lift
//! on either side of the gates: a shaft of dark green glass round a steel
//! portal (32591, 34735, 35567, 34751), on Line 9 a door in the wall (23712).
//! Which stretch has which is a guess. They only go where nothing else has been
//! drawn.
use super::hall_stands::write;
use crate::canvas::{Gradient, Pen, canvas_map, css};
use crate::js::{self, PI};
use crate::material::{Mat, Material, mat};
use crate::scene::concourse::Hall;
use crate::scene::geometry::*;
use crate::scene::platform_finish::TACTILE_TINT;
use std::sync::Arc;

fn rect(p: &Pen, color: &str, x: f64, y: f64, w: f64, h: f64) {
    p.set_fill_style(css(color));
    p.fill_rect(x, y, w, h);
}
fn disc(p: &Pen, color: &str, x: f64, y: f64, r: f64) {
    p.set_fill_style(css(color));
    p.begin_path();
    p.arc(x, y, r, 0., PI * 2.);
    p.fill();
}
/// A sheet that all halls share.
fn sheet(b: &Batch, name: &'static str, [w, h]: [f64; 2], [roughness, metalness]: [f64; 2], draw: impl FnOnce(&Pen)) -> Mat {
    let key = mat(name);
    if !b.kit.has(key) {
        let map = Some(Arc::new(canvas_map(w, h, |p, _, _| draw(p))));
        b.kit.set(name, Material { map, roughness, metalness, ..Material::standard() });
    }
    b.own_sign(key);
    key
}

/// The black, white and blue board against fare dodging.
fn dodging(p: &Pen) {
    rect(p, "#232326", 0., 0., 384., 1088.);
    rect(p, "#2f8fd0", 0., 640., 384., 448.);
    disc(p, "#d8402f", 192., 124., 88.);
    disc(p, "#232326", 192., 124., 66.);
    p.save();
    p.translate(192., 124.);
    p.rotate(-PI / 4.);
    rect(p, "#d8402f", -76., -9., 152., 18.);
    p.restore();
    write(p, "부정", 192., 98., 54., 120., "#ffffff");
    write(p, "승차", 192., 152., 54., 120., "#ffffff");
    write(p, "범죄행위입니다", 192., 250., 40., 320., "#ffffff");
    p.set_stroke_style(css("#c8402f"));
    p.set_line_width(5.);
    p.stroke_rect(28., 292., 328., 150.);
    write(p, "부가운임 30배", 192., 324., 30., 290., "#f0b4aa");
    for i in 0..3 {
        rect(p, "#d6d6d6", 48., 356. + 26. * f64::from(i), 288. - 40. * f64::from(i % 2), 7.);
    }
    disc(p, "#f4f5f3", 192., 620., 164.);
    write(p, "내 승차권으로 바르게", 192., 520., 27., 240., "#3c4044");
    for i in 0..5 {
        let x = 66. + 52. * f64::from(i);
        rect(p, "#3b4650", x, 570., 40., 62.);
        rect(p, ["#58b7d8", "#e9a23a", "#74b85c", "#d9695f", "#9a86c4"][i as usize], x + 6., 578., 28., 36.);
        rect(p, "#8d9296", x + 2., 646., 36., 6.);
    }
    write(p, "꼭 확인하세요", 192., 700., 27., 220., "#c8402f");
    // A card held to a reader.
    rect(p, "#1d3f7c", 118., 836., 148., 122.);
    rect(p, "#10274f", 130., 850., 124., 56.);
    rect(p, "#f3d45c", 176., 866., 112., 66.);
    rect(p, "#c9a93a", 176., 882., 112., 12.);
    for i in 0..3 {
        rect(p, "#ffffffc8", 42., 996. + 24. * f64::from(i), 300. - 60. * f64::from(i), 8.);
    }
}
/// Stands on the floor and is read from outside the gates.
fn stand(b: &Batch, d: f64, x: f64, f: f64) {
    let key = sheet(b, "Fare dodging board", [384., 1088.], [0.5, 0.], dodging);
    let (w, h) = (0.6, 1.7);
    b.box_(Mat::PAINT, d, x, f + 0.03 + h / 2., w, h, 0.03, 0x232326);
    b.face(key, d + 0.018, x, f + 0.03 + h / 2., w, h, PI, WHITE, 0.);
    // Plate on the floor and a strut behind.
    b.box_(Mat::PAINT, d - 0.06, x, f + 0.015, w * 0.8, 0.03, 0.42, 0x17181a);
    b.rod(Mat::PAINT, b.coord(d - 0.24, x, f + 0.03), b.coord(d - 0.02, x, f + 0.95), 0.014, 0x17181a, 0.);
}

/// One leaf of a cupboard: brushed steel, the name plate and the warning.
fn leaf(p: &Pen) {
    let g = Gradient::linear(0., 0., 90., 512.).stop(0., css("#b9bab6")).stop(0.4, css("#8f918e")).stop(0.7, css("#a5a6a2")).stop(1., css("#949592"));
    p.set_fill_style(g);
    p.fill_rect(0., 0., 320., 512.);
    let rng = random(67.);
    for _ in 0..240 {
        let (x, y) = (rng.next() * 320., rng.next() * 512.);
        rect(p, if rng.next() < 0.5 { "#ffffff12" } else { "#00000010" }, x, y, 1. + rng.next(), 60. + rng.next() * 200.);
    }
    for [x, y, w, h] in [[0., 0., 320., 3.], [0., 509., 320., 3.], [0., 0., 3., 512.], [317., 0., 3., 512.]] {
        rect(p, "#54575799", x, y, w, h);
    }
    rect(p, "#d5d6d2", 108., 34., 104., 24.);
    rect(p, "#6b6d6a", 122., 43., 76., 6.);
    rect(p, "#e8b21c", 92., 164., 136., 58.);
    p.set_fill_style(css("#22201a"));
    p.begin_path();
    p.move_to(122., 170.);
    p.line_to(106., 198.);
    p.line_to(119., 198.);
    p.line_to(112., 216.);
    p.line_to(134., 190.);
    p.line_to(121., 190.);
    p.line_to(130., 170.);
    p.fill();
    write(p, "위험", 180., 194., 34., 76., "#22201a");
    // Lock with a ring.
    disc(p, "#5f6261", 294., 268., 10.);
    disc(p, "#c6c8c6", 294., 268., 7.);
    rect(p, "#3f4241", 293., 262., 2., 12.);
}
const STEEL: u32 = 0x9ea09e;
/// Four doors in the wall, the upper two taller.
fn cupboard(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let key = sheet(b, "Cupboard leaf", [320., 512.], [0.38, 0.4], leaf);
    let (wide, low, high) = (1.16, 0.16, 1.86);
    let part = low + 0.66;
    b.box_(Mat::STEEL, d, x + s * 0.008, f + (low + high) / 2., 0.016, high - low, wide, STEEL);
    for o in [-0.25, 0.25] {
        for [u, v] in [[low, part], [part, high]] {
            b.face(key, d + o * wide, x + s * 0.019, f + (u + v) / 2., wide / 2. - 0.016, v - u - 0.016, s * HALF, WHITE, 0.);
        }
    }
}
/// One tall lid and a small one beside it (39372).
fn lids(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let key = sheet(b, "Cupboard leaf", [320., 512.], [0.38, 0.4], leaf);
    let right = s * b.layout_sign(d);
    for [o, w, u, v] in [[-0.21, 0.72, 0.72, 1.86], [0.42, 0.52, 0.72, 1.22]] {
        let at = d + right * o;
        b.box_(Mat::STEEL, at, x + s * 0.008, f + (u + v) / 2., 0.016, v - u, w, STEEL);
        b.face(key, at, x + s * 0.019, f + (u + v) / 2., w - 0.016, v - u - 0.016, s * HALF, WHITE, 0.);
    }
}

/// Grey double door to the rooms behind the wall.
fn door(b: &Batch, d: f64, x: f64, s: f64, f: f64, color: u32) {
    let (half, high) = (0.9, 2.16);
    let frame = tint(color, 0.72);
    for o in [-1., 1.] {
        b.box_(Mat::PAINT, d + o * (half + 0.03), x + s * 0.03, f + high / 2. + 0.03, 0.06, high + 0.06, 0.06, frame);
        // The leaves lie behind the face of their frame.
        b.box_(Mat::PAINT, d + o * half / 2., x + s * 0.012, f + high / 2., 0.024, high - 0.012, half - 0.008, color);
        for h in [0.28, 1.08, 1.9] {
            b.box_(Mat::STEEL, d + o * (half - 0.012), x + s * 0.03, f + h, 0.014, 0.11, 0.022, 0xa3a7a8);
        }
        b.box_(Mat::STEEL, d + o * 0.07, x + s * 0.028, f + 1.02, 0.01, 0.17, 0.05, 0xb9bcbc);
        b.box_(Mat::CHROME, d + o * 0.13, x + s * 0.062, f + 1.04, 0.018, 0.02, 0.13, 0xd2d5d5);
        b.box_(Mat::CHROME, d + o * 0.07, x + s * 0.046, f + 1.04, 0.036, 0.018, 0.018, 0xd2d5d5);
        // Door closer.
        b.box_(Mat::STEEL, d + o * (half - 0.3), x + s * 0.05, f + high - 0.09, 0.05, 0.055, 0.24, 0x9fa3a3);
    }
    b.box_(Mat::PAINT, d, x + s * 0.03, f + high + 0.03, 0.06, 0.06, half * 2., frame);
    b.box_(Mat::RUBBER, d, x + s * 0.0255, f + high / 2., 0.003, high - 0.02, 0.01, 0x2b2d2e);
    let note = sheet(b, "Hall door note", [256., 80.], [0.5, 0.], |p| {
        rect(p, "#eceeec", 0., 0., 256., 80.);
        rect(p, "#b93a30", 0., 0., 256., 12.);
        write(p, "관계자 외 출입금지", 128., 47., 27., 236., "#33383b");
    });
    b.face(note, d + s * b.layout_sign(d) * 0.45, x + s * 0.028, f + 1.55, 0.32, 0.1, s * HALF, WHITE, 0.);
}
/// Defibrillator in a red and white case under a green sign.
fn defibrillator(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let front = sheet(b, "Defibrillator case", [256., 288.], [0.4, 0.], |p| {
        rect(p, "#c42d2a", 0., 0., 256., 288.);
        rect(p, "#f3f2ee", 24., 26., 208., 236.);
        rect(p, "#2a2f33", 62., 54., 132., 164.);
        // The bag behind the pane.
        rect(p, "#c23a34", 78., 100., 100., 104.);
        rect(p, "#8f2723", 108., 84., 40., 18.);
        rect(p, "#e8e9e6", 100., 128., 56., 40.);
        rect(p, "#ffffff26", 62., 54., 46., 164.);
        write(p, "AED", 128., 240., 30., 100., "#c42d2a");
    });
    let sign = sheet(b, "Defibrillator sign", [256., 192.], [0.5, 0.], |p| {
        rect(p, "#1f8a4c", 0., 0., 256., 192.);
        disc(p, "#ffffff", 104., 58., 26.);
        disc(p, "#ffffff", 152., 58., 26.);
        p.set_fill_style(css("#ffffff"));
        p.begin_path();
        p.move_to(80., 68.);
        p.line_to(176., 68.);
        p.line_to(128., 122.);
        p.fill();
        write(p, "자동심장충격기", 128., 154., 32., 232., "#ffffff");
    });
    b.box_(Mat::PAINT, d, x + s * 0.09, f + 1.24, 0.18, 0.45, 0.4, 0xc42d2a);
    b.face(front, d, x + s * 0.183, f + 1.24, 0.4, 0.45, s * HALF, WHITE, 0.);
    b.box_(Mat::RED, d, x + s * 0.09, f + 1.49, 0.05, 0.05, 0.05, 0xd8342c);
    b.box_(Mat::PAINT, d, x + s * 0.008, f + 1.7, 0.016, 0.19, 0.25, 0x1f8a4c);
    b.face(sign, d, x + s * 0.019, f + 1.7, 0.25, 0.19, s * HALF, WHITE, 0.);
}

/// Two steel leaves with a narrow pane in each.
fn leaves(p: &Pen) {
    let (w, h) = (256., 528.);
    let sheen = Gradient::linear(0., 0., w, 0.)
        .stop(0., css("#8f9696"))
        .stop(0.24, css("#c3c8c7"))
        .stop(0.5, css("#9aa1a0"))
        .stop(0.52, css("#a8aeae"))
        .stop(0.8, css("#ced2d0"))
        .stop(1., css("#989e9e"));
    p.set_fill_style(sheen);
    p.fill_rect(0., 0., w, h);
    for x in [30., 146.] {
        rect(p, "#6b7272", x - 4., 56., 88., 372.);
        rect(p, "#2c3b39", x, 60., 80., 364.);
        // The lit car behind.
        rect(p, "#7f918c", x + 8., 60., 64., 250.);
        rect(p, "#c9d3cd", x + 8., 60., 64., 26.);
        rect(p, "#e8ebe8", x + 26., 128., 28., 28.);
        rect(p, "#50605c", x, 296., 80., 8.);
        rect(p, "#e4c42c", x + 24., 440., 32., 44.);
    }
    rect(p, "#3b4040", w / 2. - 2., 0., 4., h);
}
/// Lift at the wall at `d`, its shaft `deep` before it and up to the ceiling at
/// `high`. A shallow one is a door in the wall.
pub fn lift(b: &Batch, d: f64, x: f64, s: f64, f: f64, size: [f64; 2]) {
    clad_lift(b, d, x, s, f, size, None);
}
/// 같은 승강기. `clad`가 있으면 초록 유리 대신 그 색의 판으로 통로를 두른다.
pub fn clad_lift(b: &Batch, d: f64, x: f64, s: f64, f: f64, [deep, high]: [f64; 2], clad: Option<u32>) {
    const STEEL: u32 = 0xb9bebe;
    let nine = deep < 0.1;
    // The reader's right.
    let r = s * b.layout_sign(d);
    let out = x + s * deep;
    let front = sheet(b, "Hall lift doors", [256., 528.], [0.34, 0.45], leaves);
    if nine {
        let head = sheet(b, "Hall lift head", [512., 128.], [0.5, 0.], |p| {
            rect(p, "#41454f", 0., 0., 512., 128.);
            write(p, "B1", 96., 62., 66., 130., "#d8b83c");
            // People in a box under two arrows.
            rect(p, "#e6e8ea", 398., 46., 66., 62.);
            rect(p, "#41454f", 404., 52., 54., 50.);
            for i in 0..3 {
                let x = 416. + 15. * f64::from(i);
                disc(p, "#e6e8ea", x, 64., 5.);
                rect(p, "#e6e8ea", x - 5., 71., 10., 25.);
            }
            for (x, up) in [(418., 1.), (444., -1.)] {
                p.set_fill_style(css("#e6e8ea"));
                p.begin_path();
                p.move_to(x - 10., 28. + 8. * up);
                p.line_to(x + 10., 28. + 8. * up);
                p.line_to(x, 28. - 8. * up);
                p.fill();
            }
        });
        b.face(head, d, out + s * 0.012, f + 2.42, 1.56, 0.39, s * HALF, WHITE, 0.);
        b.box_(Mat::PAINT, d, out - s * 0.02, f + 2.42, 0.06, 0.39, 1.56, 0x41454f);
    } else {
        b.box_(Mat::PAINT, d, x + s * (deep / 2. - 0.02), f + high / 2., deep - 0.04, high, 2.16, clad.unwrap_or(0x213834));
        if let Some(color) = clad {
            // 문의 양옆도 같은 판이고, 옆면에는 가로 줄눈이 둘 있다.
            for o in [-1., 1.] {
                b.box_(Mat::PAINT, d + o * 0.875, out - s * 0.02, f + high / 2., 0.06, high, 0.41, color);
            }
            for h in [0.98, 1.96] {
                b.box_(Mat::RUBBER, d, x + s * (deep / 2. - 0.02), f + h, deep - 0.05, 0.012, 2.164, 0x8f918c);
            }
        }
        // Two posts to a side with green panes between them and the portal.
        for o in [-1., 1.].into_iter().filter(|_| clad.is_none()) {
            b.box_(Mat::GLASS, d + o * 0.87, out, f + high / 2., 0.02, high - 0.1, 0.4, 0x3f8a78);
            b.box_(Mat::GLASS, d + o * 1.09, x + s * deep / 2., f + high / 2., deep - 0.06, high - 0.1, 0.02, 0x3f8a78);
            b.box_(Mat::STEEL, d + o * 1.09, out, f + high / 2., 0.06, high, 0.06, STEEL);
            b.box_(Mat::STEEL, d + o * 0.87, out + s * 0.004, f + 0.06, 0.05, 0.12, 0.42, STEEL);
        }
        b.box_(Mat::STEEL, d, out - s * 0.02, f + (high + 2.34) / 2., 0.05, high - 2.34, 1.36, STEEL);
        let band = sheet(b, "Hall lift band", [1024., 128.], [0.45, 0.], |p| {
            rect(p, "#1f62b8", 0., 0., 1024., 128.);
            write(p, "엘리베이터", 440., 66., 74., 420., "#ffffff");
            write(p, "Elevator", 780., 70., 42., 210., "#ffffff");
        });
        if high > 2.68 {
            b.face(band, d, out + s * 0.036, f + 2.52, 2.24, 0.28, s * HALF, WHITE, 0.);
        }
    }
    // Jambs, a head that shows the floor, and the leaves a little behind.
    for o in [-1., 1.] {
        b.box_(Mat::STEEL, d + o * 0.6, out - s * 0.01, f + 1.11, 0.1, 2.22, 0.14, STEEL);
    }
    b.box_(Mat::STEEL, d, out - s * 0.01, f + 2.2, 0.1, 0.2, 1.34, STEEL);
    b.box_(Mat::RUBBER, d, out + s * 0.043, f + 2.2, 0.006, 0.1, 0.34, 0x15181a);
    b.box_(Mat::LAMP, d, out + s * 0.047, f + 2.2, 0.004, 0.055, 0.07, 0xe4562a);
    b.face(front, d, out - s * 0.01, f + 1.05, 1.06, 2.1, s * HALF, WHITE, 0.);
    b.box_(Mat::STEEL, d, out + s * 0.03, f + 0.006, 0.09, 0.012, 1.06, 0x8f9595);
    // Buttons on the right, and the studs that lead a hand to them.
    let call = d + r * if nine { 0.92 } else { 0.87 };
    b.box_(Mat::STEEL, call, out + s * 0.018, f + 1.12, 0.03, 0.46, 0.13, 0xd0d4d3);
    b.box_(Mat::RUBBER, call, out + s * 0.035, f + 1.27, 0.004, 0.09, 0.08, 0x15181a);
    for (h, tone) in [(1.12, 0xe8c23a), (1.02, 0xe8c23a)] {
        b.box_(Mat::PAINT, call, out + s * 0.036, f + h, 0.008, 0.045, 0.045, tone);
    }
    let [near, far] = [0.3, 0.6].map(|q| out + s * q);
    b.sweep(Mat::BUMPS, call - 0.3, call + 0.3, &[P(js::min(near, far), f + 0.0105), P(js::max(near, far), f + 0.0105)], TACTILE_TINT, 0.3, 3.2);
}

/// Half of the wall that a door takes, and what stays clear of deep things on either side.
const DOOR: f64 = 1.1;
const BESIDE: f64 = 0.6;
/// What the hall leaves free: `bare` as in `line2_halls::Upper`, `gates` the
/// left end of the row, `color` that of the doors, `top` the ceiling.
pub fn hall_walls(b: &Batch, id: &str, hall: &Hall, bare: &dyn Fn(f64, f64, usize) -> bool, gates: Option<f64>, color: u32, top: f64) {
    let &Hall { y, a, z, gate, left, right, .. } = hall;
    if let Some(end) = gates {
        let x = end - 0.68;
        if x - left > 0.5 && b.clear(gate + 0.95, left, 1., 0.32, [x - left - 0.34, x - left + 0.34], [y + 0.05, y + 1.9]) {
            stand(b, gate + 0.95, x, y);
        }
    }
    if hall.windows.is_some() {
        return;
    }
    let walls = [(left, 1.), (right, -1.)];
    let free = |side: usize, d: f64, half: f64| {
        let (x, s) = walls[side];
        d - half > a + 0.3
            && d + half < z - 0.3
            && hall.wells().all(|[u, v]| d + half < u - 0.4 || d - half > v + 1.)
            && bare(d, half, side)
            // Posters count from 12 mm, the lines painted on the wall do not.
            // In short pieces, because the wall may follow a curve.
            && {
                let n = js::ceil(half / 0.55);
                js::range(0., n).all(|i| b.clear(d - half + half * (2. * i + 1.) / n, x, s, half / n, [0.012, 0.8], [y + 0.2, y + 2.3]))
            }
    };
    let seek = |side: usize, from: f64, to: f64, half: f64| {
        let step = if to > from { 0.5 } else { -0.5 };
        let n = js::floor(js::abs(to - from) / 0.5);
        js::upto(0., n, 1.).map(|i| from + i * step).find(|&d| free(side, d, half))
    };
    // A door right beside lockers or machines is hidden behind their depth, and nobody
    // could carry anything through it.
    let door_at = |side: usize, from: f64, to: f64| {
        let (x, s) = walls[side];
        let step = if to > from { 0.5 } else { -0.5 };
        let open = |d: f64| [-1., 1.].iter().all(|o| b.clear(d + o * (DOOR + BESIDE / 2.), x, s, BESIDE / 2., [0.3, 0.8], [y + 0.2, y + 1.9]));
        js::upto(0., js::floor(js::abs(to - from) / 0.5), 1.).map(|i| from + i * step).find(|&d| free(side, d, DOOR) && open(d))
    };
    let odd = id.bytes().map(usize::from).sum::<usize>() % 2 == 1;
    let hand = |side: usize, d: f64| walls[side].1 * b.layout_sign(d);
    let steel = |side: usize, d: f64, tall: bool| {
        let (x, s) = walls[side];
        if tall { cupboard(b, d, x, s, y) } else { lids(b, d, x, s, y) }
    };
    // One lift from the street and one to the trains.
    let nine = b.course.line.code.starts_with("K9");
    let half = if nine { 1.05 } else { 1.2 };
    let own = usize::from(odd);
    let runs = [
        [(1, gate + 2.2, z - 6.8), (0, gate + 13.4, z - 1.6)],
        [(own, gate - 2.4, a + 1.2), (1 - own, gate - 2.4, a + 1.2)],
    ];
    for run in runs {
        let spot = run.into_iter().filter(|&(_, from, to)| (to - from) * (from - gate) > 0.);
        if let Some((side, d)) = spot.into_iter().find_map(|(side, from, to)| Some((side, seek(side, from, to, half)?))) {
            let (x, s) = walls[side];
            lift(b, d, x, s, y, [if nine { 0.05 } else { 0.42 }, js::min(top - y, 3.)]);
        }
    }
    // Outside the gates past the network map: the door with its neighbours, or
    // as much of that as there is room for.
    let (from, to) = (gate + 13.4, z - 1.6);
    let (x, s) = walls[0];
    if let Some(d) = seek(0, from, to, 2.2) {
        let r = hand(0, d);
        defibrillator(b, d - r * 1.9, x, s, y);
        door(b, d - r * 0.5, x, s, y, color);
        steel(0, d + r * 1.5, true);
    } else if let Some(d) = door_at(0, from - 0.8, to) {
        door(b, d, x, s, y, color);
    } else if let Some(d) = seek(0, from - 1.1, to, 0.65) {
        steel(0, d, odd);
    }
    // Between the gates and the stairs, one of either on each wall.
    for (side, wants) in [(usize::from(odd), true), (usize::from(!odd), false)] {
        let (x, s) = walls[side];
        let (from, to) = (gate - 7.6, a + 1.);
        if from <= to {
            continue;
        }
        if wants && let Some(d) = door_at(side, from, to) {
            door(b, d, x, s, y, color);
        } else if let Some(d) = seek(side, from, to, 0.7) {
            steel(side, d, wants);
        }
    }
}

/// How the shafts of a hall are cut.
#[derive(Clone, Copy, PartialEq)]
pub enum Shaft {
    Round,
    /// Four sides, `0.8` of the radius from the middle.
    Square,
    /// Eight sides, the radius from the middle.
    Eight,
}
/// A sheet of `w` by `h` metres on the column `[d, x, r]`, its middle at the
/// height `at`, on the side that looks along the line (`way` 1) or back. It lies
/// `off` metres to the reader's right.
fn on_shaft(b: &Batch, key: Mat, [d, x, r]: [f64; 3], shaft: Shaft, way: f64, off: f64, at: f64, [w, h]: [f64; 2]) {
    // The reader's right as a lateral place.
    let right = -way * b.layout_sign(d);
    let n = if shaft == Shaft::Round { 6 } else { 1 };
    let point = |u: f64| {
        let along = off + (u - 0.5) * w;
        if shaft == Shaft::Round {
            let q = r + 0.014;
            let t = along / q;
            (d + way * q * js::cos(t), x + right * q * js::sin(t))
        } else {
            (d + way * (if shaft == Shaft::Square { r * 0.8 } else { r } + 0.012), x + right * along)
        }
    };
    for i in 0..n {
        let [u, v] = [i, i + 1].map(|i| f64::from(i) / f64::from(n));
        let corner = |u: f64, up: f64| {
            let (d, x) = point(u);
            (b.coord(d, x, at + (up - 0.5) * h), [u, up])
        };
        b.quad_uv(key, [corner(u, 0.), corner(v, 0.), corner(v, 1.), corner(u, 1.)], WHITE);
    }
}
fn ahead(p: &Pen, color: &str, x: f64, y: f64, r: f64) {
    p.set_stroke_style(css(color));
    p.set_line_width(r * 0.32);
    p.begin_path();
    p.move_to(x, y + r);
    p.line_to(x, y - r * 0.8);
    p.move_to(x - r * 0.7, y - r * 0.15);
    p.line_to(x, y - r * 0.88);
    p.line_to(x + r * 0.7, y - r * 0.15);
    p.stroke();
}
/// The exits by number: black on a white sheet in Incheon (29093), elsewhere on
/// the yellow of the signs, which is an estimate.
fn way_out(b: &Batch, id: &str, exits: &[&str]) -> Mat {
    let code = &*b.course.line.code;
    let white = matches!(code.get(..2), Some("Ka" | "Kb"));
    let name = format!("Hall column exits {code} {id}");
    let key = mat(&name);
    if !b.kit.has(key) {
        let map = canvas_map(288., 512., |p, w, h| {
            rect(p, if white { "#f2f3f0" } else { "#efbb1c" }, 0., 0., w, h);
            if white {
                for (i, c) in ["#f08a24", "#6cb544", "#2f7fc4"].into_iter().enumerate() {
                    rect(p, c, i as f64 * w / 3., 0., w / 3., 16.);
                }
            }
            write(p, "나가는 곳", w / 2., 72., 58., w - 36., "#1c1e21");
            write(p, "Way out", w / 2., 122., 28., w - 60., "#3a3d42");
            ahead(p, "#1c1e21", w / 2., 202., 48.);
            for (i, e) in exits.iter().take(4).enumerate() {
                let one = exits.len() == 1 || i == 2 && exits.len() == 3;
                let (x, y) = (if one { w / 2. } else { w * (0.29 + 0.42 * (i % 2) as f64) }, 332. + 108. * (i / 2) as f64);
                disc(p, "#1c1e21", x, y, 46.);
                write(p, e, x, y + 2., 58., 70., if white { "#f2f3f0" } else { "#f6c935" });
            }
        });
        b.kit.set(&name, Material { map: Some(Arc::new(map)), roughness: 0.5, ..Material::standard() });
    }
    b.own_sign(key);
    key
}
/// Two paper notices: rules in small print and a warning (18891).
fn notices(b: &Batch) -> [Mat; 2] {
    let rules = sheet(b, "Hall column rules", [256., 360.], [0.7, 0.], |p| {
        rect(p, "#f4f5f3", 0., 0., 256., 360.);
        rect(p, "#2f62a5", 0., 0., 256., 62.);
        write(p, "역사 이용 안내", 128., 33., 32., 230., "#ffffff");
        for i in 0..3 {
            let y = 86. + 88. * f64::from(i);
            rect(p, ["#dce8f4", "#e4f0df", "#f6ead6"][i as usize], 18., y, 66., 66.);
            disc(p, ["#4c86c0", "#5d9f57", "#d08d35"][i as usize], 51., y + 33., 20.);
            for k in 0..3 {
                rect(p, "#8c9298", 98., y + 10. + 20. * f64::from(k), 138. - 34. * f64::from(k), 6.);
            }
        }
    });
    let care = sheet(b, "Hall column warning", [256., 360.], [0.7, 0.], |p| {
        rect(p, "#ef8d22", 0., 0., 256., 360.);
        disc(p, "#c8322a", 128., 132., 88.);
        disc(p, "#ffffff", 128., 132., 68.);
        // A cigarette under a bar.
        rect(p, "#2b2d30", 82., 124., 74., 16.);
        rect(p, "#e0862c", 156., 124., 16., 16.);
        p.save();
        p.translate(128., 132.);
        p.rotate(PI / 4.);
        rect(p, "#c8322a", -72., -9., 144., 18.);
        p.restore();
        write(p, "금연구역", 128., 264., 48., 220., "#ffffff");
        write(p, "No Smoking", 128., 316., 28., 200., "#ffffff");
    });
    [rules, care]
}
/// What sticks to the columns outside the gates: the way to the exits where one
/// comes from the gates, and notices on every other one towards the street.
pub fn column_notes(b: &Batch, id: &str, hall: &Hall, posts: &[[f64; 4]], shaft: Shaft, exits: &[&str]) {
    let &Hall { y, z, gate, .. } = hall;
    let mut out: Vec<[f64; 4]> = posts.iter().copied().filter(|p| p[0] > gate + 1.5 && p[0] < z - 1.5 && p[2] > 0.28).collect();
    js::sort_by(&mut out, |p, q| p[0] - q[0]);
    // Nothing stands before that side of the column.
    // Sheets on it start 2 cm from the shaft, its own rims end at 1.4 cm.
    let near = |r: f64| 0.278 + if shaft == Shaft::Square { r * 0.8 } else { r };
    let open = |[d, x, r, _]: [f64; 4], way: f64| b.clear(d + way * near(r), x - 0.3, 1., 0.26, [0., 0.6], [y + 0.9, y + 2.3]);
    for (i, &post) in out.iter().enumerate() {
        let [d, x, r, high] = post;
        if high < 2.4 {
            continue;
        }
        let turn = i % 2 != i / 2 % 2;
        if turn && !exits.is_empty() && open(post, -1.) {
            let w = js::min(0.5, r * 1.1);
            on_shaft(b, way_out(b, id, exits), [d, x, r], shaft, -1., 0., y + 1.75, [w, w * 512. / 288.]);
        }
        if !turn && i < 6 && open(post, 1.) {
            let [rules, care] = notices(b);
            let w = js::min(0.3, r * 0.55);
            on_shaft(b, rules, [d, x, r], shaft, 1., -w * 0.62, y + 1.5, [w, w * 1.41]);
            on_shaft(b, care, [d, x, r], shaft, 1., w * 0.62, y + 1.5, [w, w * 1.41]);
        }
    }
}
