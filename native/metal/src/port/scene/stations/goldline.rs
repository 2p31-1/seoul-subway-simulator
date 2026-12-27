//! src/scene/stations/goldline.ts
use super::floor_print::{self, PRINT};
use super::fitout::{FIT, Fit, Form, Inlay, Lamp};
use crate::canvas::{Align, Baseline, Font, Pen, css};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::korean_signs::station_font;
use crate::scene::stations::line2_campus::print;

// Gimpo Goldline platforms below ground, photographed between 2019 and 2026.
// docs/seoul-goldline.md lists the pictures behind each row.
pub fn goldline(code: &str) -> Option<Fit> {
    Some(match code {
        // Gurae: one island, fare gates at both ends, a wavy light well.
        "G101" => Fit {
            pads: true,
            floor: 0xc6c4bf,
            inlay: Some((Inlay::Bars, 0x55585b)),
            wall: 0xe9e8e4,
            panel: [1.2, 0.9],
            bond: true,
            skirt: 0.13,
            roof: 3.42,
            ceiling: 0xdadcdd,
            form: Some(Form::Cove),
            lights: &[],
            stairs: -1.,
            ..FIT
        },
        // Masan: tall narrow panels with double joints and square lights.
        "G102" => Fit {
            purifier: true,
            floor: 0xc9c6bf,
            pads: true,
            inlay: Some((Inlay::Bars, 0x4b4d50)),
            wall: 0xe6e4df,
            panel: [0.62, 3.4],
            skirt: 0.15,
            roof: 3.3,
            ceiling: 0xd6d8d8,
            lights: &[(2.5, Lamp::Panel, 3.), (4.3, Lamp::Panel, 3.)],
            stairs: -1.,
            ..FIT
        },
        // Janggi: a lit trough and a folded paper-like wall top.
        "G103" => Fit {
            purifier: true,
            floor: 0xc9c7c2,
            pads: true,
            inlay: Some((Inlay::Bars, 0x494b4e)),
            wall: 0xe9e7e2,
            panel: [1.6, 3.4],
            skirt: 0.15,
            roof: 3.3,
            ceiling: 0xdcdedf,
            form: Some(Form::Fold),
            lights: if crate::material::WEB_LOOK { &[(2.4, Lamp::Cross, 1.9)] } else { &[(2.4, Lamp::Cross, 1.9), (-1.37, Lamp::Panel, 3.8)] },
            stairs: -1.,
            ..FIT
        },
        // Unyang: a barrel vault, with dark ribbed uprights along the wall.
        "G104" => Fit {
            purifier: true,
            floor: 0xc4c1ba,
            pads: true,
            inlay: Some((Inlay::Bars, 0x54565a)),
            wall: 0xe9e8e4,
            panel: [1.5, 0.98],
            skirt: 0.14,
            roof: 3.2,
            ceiling: 0xdee0e0,
            form: Some(Form::Vault),
            strips: Some([0.62, 4.7]),
            lights: &[(1.5, Lamp::Panel, 2.8), (-0.6, Lamp::Panel, 2.8)],
            stairs: -1.,
            ..FIT
        },
        // Geolpo Bukbyeon: dark slats with cross lights in front of the doors.
        "G105" => Fit {
            purifier: true,
            guide: true,
            floor: 0xc9c7c2,
            pads: true,
            wall: 0xe8e7e2,
            panel: [1.5, 0.75],
            bond: true,
            skirt: 0.14,
            roof: 3.3,
            ceiling: 0xdadcdc,
            form: Some(Form::Slats),
            lights: &[(1.15, Lamp::Spot, 1.6), (2.05, Lamp::Cross, 1.5), (-1.25, Lamp::Cross, 3.6)],
            niche: true,
            plate_bench: true,
            stairs: 1.,
            ..FIT
        },
        // Sau: one unbroken line of light, downlights over the doors, timber recesses.
        "G106" => Fit {
            floor: 0xc8c6c1,
            wall: 0xe9e8e3,
            panel: [1.3, 0.9],
            bond: true,
            skirt: 0.13,
            roof: 3.3,
            ceiling: 0xd7d9da,
            lights: &[(1.3, Lamp::Spot, 1.5), (2.6, Lamp::Line, 1.), (-1.1, Lamp::Panel, 4.2)],
            niche: true,
            // The same steel seat as at Geolpo Bukbyeon: photo 35417.
            plate_bench: true,
            stairs: -1.,
            ..FIT
        },
        // Pungmu: indirect light along the doors, pale battens on the wall side.
        "G107" => Fit {
            frames: true,
            floor: 0xc8c6c0,
            pads: true,
            inlay: Some((Inlay::Line, 0x5a5b5e)),
            wall: 0xe5e2da,
            panel: [1.4, 1.1],
            bond: true,
            skirt: 0.14,
            roof: 3.3,
            ceiling: 0xc9cbcd,
            form: Some(Form::Battens),
            lights: &[(2.7, Lamp::Panel, 3.4), (-1.3, Lamp::Cross, 4.6)],
            glow_door: true,
            stairs: -1.,
            ..FIT
        },
        // Gochon: square lights down the middle, dark cross bands on the floor.
        "G108" => Fit {
            cabinet_bench: true,
            floor: 0xc6c3bc,
            pads: true,
            inlay: Some((Inlay::Bands, 0x6a6a6b)),
            wall: 0xe6e5e0,
            panel: [1.5, 0.8],
            bond: true,
            skirt: 0.14,
            roof: 3.3,
            ceiling: 0xd2d4d4,
            lights: &[(1.3, Lamp::Spot, 2.), (2.9, Lamp::Panel, 4.), (-0.7, Lamp::Spot, 2.)],
            glow_wall: true,
            stairs: 1.,
            ..FIT
        },
        // Gimpo Int'l Airport: like Gochon, with a warmer floor and a tall room in
        // front of the escalators.
        "G109" => Fit {
            tall: Some(5.4),
            floor: 0xbfbbb3,
            pads: true,
            inlay: Some((Inlay::Bands, 0x66625e)),
            wall: 0xe5e4df,
            panel: [1.5, 0.8],
            bond: true,
            skirt: 0.14,
            roof: 3.3,
            ceiling: 0xd2d4d4,
            lights: &[(1.3, Lamp::Spot, 2.), (2.9, Lamp::Panel, 4.), (-0.7, Lamp::Spot, 2.)],
            glow_wall: true,
            stairs: -1.,
            ..FIT
        },
        _ => return None,
    })
}

/// The floor in front of one door: a row of studs with three triangles, red
/// corners where people queue, blue arrows for those who get off and yellow ones
/// for those who get on. Photos 40257, 40263, 40278, 40283, 40289 and 40294.
/// Before 2022 blue mats lay at 102 to 104. Lengths are estimates.
pub fn door_marks(b: &Batch, d: f64, at: &dyn Fn(f64) -> f64, f: f64) {
    // All of it lies flat: no course of stone runs this near to the doors.
    const PAD: f64 = 0.004;
    const ON: f64 = PAD + PRINT;
    let s = js::sign(at(1.) - at(0.));
    let pad = tint(0xfff0dc, 0.9);
    let row = [P(at(0.5), f + PAD), P(at(0.8), f + PAD)];
    b.sweep_with(Mat::OCHRE_BUMPS, d - 1.05, d + 1.05, &row, pad, 0.3, 2., Sweep { uv_origin: d, ..Sweep::default() });
    // A triangle that narrows along the track from its middle at `q`.
    let arrow = |q: f64, foot: f64, long: f64, half: f64, color: u32| {
        let shift = |_: f64| at(foot);
        let stretch = |t: f64| js::max(0., 1. - js::abs(t - q) / half);
        let form = Sweep { shift: Some(&shift), stretch: Some(&stretch), ..Sweep::default() };
        b.sweep_with(Mat::PAINT, q - half, q + half, &[P(0., f + ON), P(long, f + ON)], color, 1., half, form);
    };
    for o in [-0.8, 0., 0.8] {
        let (foot, way) = if o == 0. { (0.502, s) } else { (0.798, -s) };
        arrow(d + o, foot, way * 0.13, 0.148, 0x26272a);
    }
    b.sweep(Mat::OCHRE_RIBS, d - 0.15, d + 0.15, &[P(at(0.8), f + PAD), P(at(1.46), f + PAD)], pad, 0.29, 3.2);
    // A line of paint from (t,u) to (v,w): along the track and off the edge.
    let line = |t: f64, u: f64, v: f64, w: f64, wide: f64, color: u32| {
        floor_print::line(b, Mat::PAINT, [d + t, at(u)], [d + v, at(w)], f + PAD, wide, color);
    };
    for o in [-1., 1.] {
        line(o * 1.8, 0.93, o * 0.86, 0.93, 0.07, 0xb3272b);
        line(o * 0.86, 0.93, o * 0.66, 1.2, 0.07, 0xb3272b);
        line(o * 0.66, 1.2, o * 0.98, 1.9, 0.07, 0xb3272b);
        line(o * 0.36, 0.93, o * 0.36, 1.28, 0.07, 0x24489c);
        line(o * 1.55, 1.62, o * 1.28, 1.3, 0.06, 0xe2c325);
        let q = d + o * 0.36;
        let (shift, stretch) = (|_: f64| at(1.28), |t: f64| js::max(0., 1. - js::abs(t - d - o * 0.36) / 0.09));
        let form = Sweep { shift: Some(&shift), stretch: Some(&stretch), ..Sweep::default() };
        b.sweep_with(Mat::PAINT, q - 0.09, q + 0.09, &[P(0., f + ON), P(s * 0.14, f + ON)], 0x24489c, 1., 0.09, form);
        line(o * 1.36, 1.21, o * 1.2, 1.21, 0.05, 0xe2c325);
        line(o * 1.2, 1.4, o * 1.2, 1.21, 0.05, 0xe2c325);
    }
}

/// White air purifier against the wall: grille below, two round intakes above.
pub fn purifier(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let body = tint(0xe6e6e3, 1.4);
    let q = x + s * 0.27;
    b.box_(Mat::PAINT, d, q, f + 0.86, 0.44, 1.6, 0.62, body);
    b.box_(Mat::PAINT, d, q - s * 0.03, f + 1.72, 0.38, 0.13, 0.58, body);
    b.box_(Mat::BASE, d, q, f + 0.05, 0.4, 0.1, 0.56, 0x303337);
    b.box_(Mat::BASE, d, q + s * 0.222, f + 0.6, 0.006, 0.8, 0.46, 0x6f7579);
    for i in (1..6).map(f64::from) {
        b.box_(Mat::BASE, d, q + s * 0.227, f + 0.2 + i * 0.133, 0.006, 0.012, 0.46, 0x3b3f43);
    }
    for o in [-0.14, 0.14] {
        b.box_r(Mat::BASE, d + o, q + s * 0.224, f + 1.36, 0.01, 0.2, 0.2, 0x24282d, 0., PI / 4., 0.);
        b.box_(Mat::BASE, d + o, q + s * 0.226, f + 1.36, 0.012, 0.2, 0.2, 0x24282d);
        b.box_r(Mat::BASE, d + o, q + s * 0.234, f + 1.36, 0.01, 0.1, 0.1, 0x3465a8, 0., PI / 4., 0.);
    }
}

/// Teal border printed round the glass of the platform doors.
pub const BORDER: u32 = 0x3d7468;
fn letters(p: &Pen, text: &str, color: &str, x: f64, y: f64, size: f64, wide: f64) {
    p.set_fill_style(css(color));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(false, text), 700, size));
    p.fill_text(text, x, y, Some(wide));
}
/// Yellow plate at the foot of a door leaf, dark at both ends with a warning
/// triangle on each. Photos 40263, 40269 and 40283.
fn gap_plate(p: &Pen, w: f64, h: f64, text: &str) {
    p.set_fill_style(css("#ecc825"));
    p.fill_rect(0., 0., w, h);
    for x in [0., w - 84.] {
        p.set_fill_style(css("#24262a"));
        p.fill_rect(x, 0., 84., h);
        p.set_fill_style(css("#ecc825"));
        p.begin_path();
        p.move_to(x + 42., 22.);
        p.line_to(x + 74., h - 24.);
        p.line_to(x + 10., h - 24.);
        p.close_path();
        p.fill();
        p.set_fill_style(css("#24262a"));
        p.fill_rect(x + 39., 50., 6., 26.);
        p.fill_rect(x + 39., 82., 6., 7.);
    }
    letters(p, text, "#1f2124", w / 2., h / 2. + 3., 58., w - 190.);
}
/// Prints on a door leaf: a red bar along the top (520, 522 and 523) and the
/// yellow plate at the foot, Korean on the left leaf and English on the right.
pub fn leaf_prints(b: &Batch, d: f64, x: f64, s: f64, f: f64, wide: f64, left: bool) {
    let plate = if left {
        print(b, "goldline-gap", 768., 128., |p, w, h| gap_plate(p, w, h, "발빠짐 주의"))
    } else {
        print(b, "goldline-gap-en", 768., 128., |p, w, h| gap_plate(p, w, h, "Please, Mind the gap"))
    };
    b.face(plate, d, x, f + 0.29, wide, 0.15, s * HALF, WHITE, 0.);
    let bar = print(b, "goldline-rush", 768., 128., |p, w, h| {
        p.set_fill_style(css("#b92a31"));
        p.fill_rect(0., 0., w, h);
        letters(p, "무리한 승차 금지", "#fff", w / 2., h / 2. + 3., 74., w - 60.);
    });
    b.face(bar, d, x, f + 2.05, wide, 0.13, s * HALF, WHITE, 0.);
}
/// Words on the lime bar of the emergency panes: photo 6720.
pub fn exit_bar(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let bar = print(b, "goldline-exit", 1024., 64., |p, w, h| {
        p.set_fill_style(css("#c3d23f"));
        p.fill_rect(0., 0., w, h);
        letters(p, "비상문 EMERGENCY EXIT DOOR 非常门", "#2b3a22", w / 2., h / 2. + 2., 38., w - 40.);
    });
    b.face(bar, d, x, f + 1.02, 0.96, 0.06, s * HALF, WHITE, 0.);
}
/// Poster over the whole height of one pane, a picture above plain lines:
/// photos 520, 522, 523 and 40283. Which panes have one is an estimate.
pub fn pane_poster(b: &Batch, art: Mat, d: f64, x: f64, s: f64, f: f64) {
    let sheet = print(b, "goldline-poster", 288., 640., |p, w, h| {
        p.set_fill_style(css("#f3f2ee"));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(css("#8c2348"));
        p.fill_rect(0., 0., w, 74.);
        p.fill_rect(0., h - 56., w, 56.);
        p.set_fill_style(css("#5c5f66"));
        for (i, y) in js::upto(400., 540., 26.).enumerate() {
            p.fill_rect(34., y, if i % 3 == 2 { 140. } else { 220. }, 9.);
        }
    });
    b.box_(Mat::PAINT, d, x, f + 1.16, 0.012, 1.96, 0.9, 0xe9e8e4);
    b.face(sheet, d, x + s * 0.008, f + 1.16, 0.88, 1.94, s * HALF, WHITE, 0.);
    b.face(art, d, x + s * 0.011, f + 1.45, 0.88, 0.88, s * HALF, WHITE, 0.);
}
