//! Doors, cupboards and signs on the bare stretches of a ticket hall: grey
//! steel double doors with a defibrillator beside them and flush cupboards of
//! brushed steel with yellow warnings (39371, 39372, 36335), and the board
//! beside the gates about riding without a ticket (32326, 23435). Which stretch
//! has which is a guess. They only go where nothing else has been drawn.
use super::hall_stands::write;
use crate::canvas::{Gradient, Pen, canvas_map, css};
use crate::js::{self, PI};
use crate::material::{Mat, Material, mat};
use crate::scene::concourse::Hall;
use crate::scene::geometry::*;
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

/// What the hall leaves free: `bare` as in `line2_halls::Upper`, `gates` the
/// left end of the row, `color` that of the doors.
pub fn hall_walls(b: &Batch, id: &str, hall: &Hall, bare: &dyn Fn(f64, f64, usize) -> bool, gates: Option<f64>, color: u32) {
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
    let odd = id.bytes().map(usize::from).sum::<usize>() % 2 == 1;
    let hand = |side: usize, d: f64| walls[side].1 * b.layout_sign(d);
    let steel = |side: usize, d: f64, tall: bool| {
        let (x, s) = walls[side];
        if tall { cupboard(b, d, x, s, y) } else { lids(b, d, x, s, y) }
    };
    // Outside the gates past the network map: the door with its neighbours, or
    // as much of that as there is room for.
    let (from, to) = (gate + 13.4, z - 1.6);
    let (x, s) = walls[0];
    if let Some(d) = seek(0, from, to, 2.2) {
        let r = hand(0, d);
        defibrillator(b, d - r * 1.9, x, s, y);
        door(b, d - r * 0.5, x, s, y, color);
        steel(0, d + r * 1.5, true);
    } else if let Some(d) = seek(0, from - 0.8, to, 1.1) {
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
        if wants && let Some(d) = seek(side, from, to, 1.1) {
            door(b, d, x, s, y, color);
        } else if let Some(d) = seek(side, from, to, 0.7) {
            steel(side, d, wants);
        }
    }
}
