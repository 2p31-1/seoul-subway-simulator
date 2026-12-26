//! Fittings of the two platforms of Namwirye read from the photographs of
//! 2021 to 2024: broad name boards across the windows (342, 2437, 2637, 5700)
//! and the pair of escalators under an ivory portal (6318, 6321).
use crate::canvas::{Align, Baseline, Font, canvas_map, css};
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use crate::scene::korean_signs::station_font;
use std::sync::Arc;

const IVORY: u32 = 0xe4e2dc;

/// White board in a crimson frame. `onward` names the next stop towards Moran.
/// The next stop is always on the left of somebody who faces the wall.
pub fn wide_board(b: &Batch, onward: bool) -> Mat {
    let name = if onward { "Namwirye board south" } else { "Namwirye board north" };
    let key = mat(name);
    if !b.kit.has(key) {
        let map = canvas_map(1024., 488., |c, w, h| {
            c.set_fill_style(css("#a91c48"));
            c.fill_rect(0., 0., w, h);
            c.set_fill_style(css("#f4f3f0"));
            c.fill_rect(16., 16., w - 32., h - 32.);
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            let text = |t: &str, x: f64, y: f64, size: f64, width: f64, color: &str| {
                c.set_fill_style(css(color));
                c.set_font(Font::new(station_font(false, t), 700, size));
                c.fill_text(t, x, y, Some(width));
            };
            let disc = |x: f64, y: f64, r: f64, color: &str| {
                c.set_fill_style(css(color));
                c.begin_path();
                c.arc(x, y, r, 0., PI * 2.);
                c.fill();
            };
            disc(330., 102., 48., "#c2224a");
            text("821", 330., 105., 42., 84., "#ffffff");
            text("남위례", 540., 104., 96., 300., "#26262a");
            text("Namwirye", w / 2., 184., 44., 300., "#3a3a3e");
            text("南慰礼   ナムィレ", w / 2., 232., 28., 300., "#55555a");
            c.set_fill_style(css("#6b6b70"));
            for i in 0..58 {
                c.fill_rect(96. + 14.6 * f64::from(i), 295., 7., 5.);
            }
            text("←", 92., 297., 46., 60., "#55555a");
            disc(w / 2., 297., 13., "#55555a");
            disc(w / 2., 297., 8., "#f4f3f0");
            let south = ("822", "산성", "Sanseong", "山城  サンソン");
            let north = ("820", "복정", "Bokjeong", "福井  ポクチョン");
            for (x, (code, ko, en, other), color) in
                [(276., if onward { south } else { north }, "#26262a"), (748., if onward { north } else { south }, "#77777c")]
            {
                disc(x, 297., 23., "#6b6b70");
                text(code, x, 299., 22., 40., "#ffffff");
                text(ko, x, 364., 58., 180., color);
                text(en, x, 412., 27., 180., color);
                text(other, x, 444., 21., 200., color);
            }
        });
        b.kit.sign(name, &Arc::new(map), 0.92);
    }
    b.own_sign(key);
    key
}

/// Two escalators over the flight that starts at `start` and runs `run` metres
/// along the platform from height `f` to `top`, across the width at `u`.
#[allow(clippy::too_many_arguments)]
pub fn escalators(b: &Batch, start: f64, way: f64, run: f64, u: f64, f: f64, top: f64) {
    let at = |t: f64, o: f64, h: f64| b.coord(start + way * t, u + o, h);
    let rise = (top - f) / run;
    for lane in [-0.62, 0.62] {
        // Plate in the floor with its yellow comb.
        b.box_(Mat::STEEL, start - way * 0.45, u + lane, f + 0.02, 1., 0.03, 0.9, 0x8f9292);
        b.box_(Mat::PAINT, start - way * 0.03, u + lane, f + 0.028, 0.98, 0.03, 0.07, 0xe0b73a);
        for side in [-1., 1.] {
            let o = lane + side * 0.53;
            b.quad(Mat::PAINT, at(-0.5, o, f), at(run, o, top), at(run, o, top + 0.34), at(-0.5, o, f + 0.34), 0x4a4d4f, 1.);
            b.quad(Mat::GLASS, at(-0.3, o, f + 0.34), at(run, o, top + 0.34), at(run, o, top + 0.94), at(-0.3, o, f + 0.94), 0x565c5e, 1.);
            let rail = [(-1.12, f + 0.55), (-1.2, f + 0.76), (-1.05, f + 0.93), (-0.75, f + 0.98), (0.1, f + 1.), (run, top + 1.)];
            for p in rail.windows(2) {
                b.rod(Mat::RUBBER, at(p[0].0, o, p[0].1), at(p[1].0, o, p[1].1), 0.038, 0x17181a, 0.08);
            }
            b.quad(Mat::STEEL, at(-1.1, o, f), at(-0.3, o, f), at(-0.3, o, f + 0.94), at(-1.1, o, f + 0.9), 0x5b5f61, 1.);
        }
    }
    // Gate posts, grey with a dark reader.
    for o in [-1.32, -0.13, 0.13, 1.32] {
        b.box_(Mat::STEEL, start - way * 1.5, u + o, f + 0.54, 0.2, 1.08, 0.24, 0x74787a);
        b.box_(Mat::RUBBER, start - way * 1.626, u + o, f + 0.72, 0.13, 0.52, 0.008, 0x222527);
        b.box_(Mat::LIGHT, start - way * 1.632, u + o, f + 0.94, 0.05, 0.05, 0.006, if js::abs(o) > 1. { 0xff5a48 } else { 0x4dfabb });
    }
    // Portal of ivory panels round the mouth.
    let head = f + 3.35;
    for side in [-1., 1.] {
        b.box_(Mat::PAINT, start - way * 0.1, u + side * 1.52, (f + head) / 2., 0.34, head - f, 0.5, IVORY);
        for h in js::upto(f + 0.8, head - 0.2, 0.8) {
            b.box_(Mat::BASE, start - way * 0.355, u + side * 1.52, h, 0.342, 0.012, 0.012, 0x8d8b85);
        }
    }
    b.box_(Mat::PAINT, start - way * 0.1, u, head + 0.35, 3.38, 0.7, 0.5, IVORY);
    // Lit ceiling that follows the steps from the lintel.
    let lid = |t: f64| js::max(head, f + rise * t + 2.55);
    for (a, z) in [(0., 0.28 * run), (0.28 * run, 0.64 * run), (0.64 * run, run)] {
        b.quad(Mat::PAINT, at(a, -1.3, lid(a)), at(a, 1.3, lid(a)), at(z, 1.3, lid(z)), at(z, -1.3, lid(z)), IVORY, 1.);
    }
}

/// Two benches end to end: a dark red plank in a grey frame between blocks of
/// pale granite, with a low arm rest halfway (6325, 6331, 6333).
pub fn stone_benches(b: &Batch, d: f64, x: f64, f: f64) {
    for o in [-1.13, 1.13] {
        for k in [-0.98, 0.98] {
            b.box_(mat("paving"), d + o + k, x, f + 0.21, 0.46, 0.42, 0.26, 0xc4c2bc);
        }
        b.box_(Mat::BASE, d + o, x, f + 0.35, 0.42, 0.09, 1.7, 0x55575a);
        b.box_(Mat::PAINT, d + o, x, f + 0.41, 0.4, 0.04, 1.7, 0x8c4a37);
        b.box_(Mat::STEEL, d + o, x, f + 0.5, 0.3, 0.14, 0.08, 0xb4b7b8);
    }
}

/// Square column of ivory panels on a granite foot (6326, 18697), `s` towards
/// the track. It carries the narrow name board.
pub fn panel_column(b: &Batch, d: f64, u: f64, f: f64, top: f64, plate: Option<(Mat, f64)>) {
    b.box_(Mat::PAINT, d, u, (f + top) / 2., 0.62, top - f, 0.62, IVORY);
    b.box_(mat("paving"), d, u, f + 0.09, 0.65, 0.18, 0.65, 0x8b8782);
    b.box_(Mat::BASE, d, u, f + 0.006, 1.3, 0.012, 1.3, 0x3f4144);
    for h in js::upto(f + 0.98, top - 0.2, 0.8) {
        b.box_(Mat::BASE, d, u, h, 0.626, 0.014, 0.626, 0x77756f);
    }
    if let Some((key, s)) = plate {
        b.box_(Mat::PAINT, d, u + s * 0.325, f + 1.68, 0.03, 0.9, 0.52, 0xa91c48);
        b.face(key, d, u + s * 0.342, f + 1.68, 0.5, 0.88, s * HALF, 0xffffff, 0.);
    }
}

/// Glass lift of 6327 between ivory walls, its door at `u` facing side `s`.
pub fn glass_lift(b: &Batch, d: f64, u: f64, s: f64, f: f64, top: f64) {
    let deep = 1.7;
    let back = u - s * deep;
    let middle = (u + back) / 2.;
    let mid = (f + top) / 2.;
    for k in [-1., 1.] {
        b.box_(Mat::GLASS, d + k * 1.06, middle, mid, deep, top - f, 0.05, 0x4f8fb4);
        b.box_(Mat::GLASS, d + k * 0.86, u, mid, 0.05, top - f, 0.36, 0x4f8fb4);
        b.box_(Mat::PAINT, d + k * 1.52, u - s * 0.16, mid, 0.34, top - f, 0.9, IVORY);
        for o in [0.68, 1.06] {
            b.box_(Mat::PAINT, d + k * o, u, mid, 0.09, top - f, 0.07, 0x222a33);
        }
        b.box_(Mat::PAINT, d + k * 1.06, back, mid, 0.09, top - f, 0.07, 0x222a33);
        // Jamb and door leaf, frosted below.
        b.box_(Mat::STEEL, d + k * 0.56, u + s * 0.05, f + 1.1, 0.2, 2.2, 0.17, 0xa9a49c);
        b.box_(Mat::GLASS, d + k * 0.235, u + s * 0.02, f + 1.55, 0.03, 0.96, 0.45, 0xa9c4bd);
        b.box_(Mat::BASE, d + k * 0.235, u + s * 0.02, f + 0.55, 0.03, 1.04, 0.45, 0xb9d6cf);
        b.box_(Mat::STEEL, d + k * 0.02, u + s * 0.03, f + 1.05, 0.05, 2.1, 0.035, 0x8f8b84);
    }
    b.box_(Mat::STEEL, d, u + s * 0.05, f + 2.36, 0.2, 0.34, 1.3, 0xa9a49c);
    b.box_(Mat::RUBBER, d, u + s * 0.156, f + 2.38, 0.01, 0.14, 0.86, 0x1d1f22);
    for h in js::upto(f + 2.6, top, 1.3) {
        b.box_(Mat::PAINT, d, u, h, 0.09, 0.08, 2.12, 0x222a33);
    }
    b.box_(Mat::GLASS, d, u, (f + 2.6 + top) / 2., 0.05, top - f - 2.6, 1.36, 0x3f7fa8);
}
