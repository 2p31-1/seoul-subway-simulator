//! Emergency telephones, notices and hydrant cases on the platform walls of
//! Line 9 (photos 36509 and 36497) and the Gimpo Goldline (519, 520, 523, 6718
//! and 40254). Sizes are read against the wall panels beside them. The places
//! along the platform are estimates. `s` points from the wall to the platform.
use crate::canvas::{Align, Baseline, Font, css};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, HALF, WHITE, tint};
use crate::scene::korean_signs::station_font;
use crate::scene::stations::line2_campus::print;

/// Glowing red handset over the letters, and the talk box below it.
pub fn telephone(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let sign = print(b, "wall-sos", 256., 320., |p, _, _| {
        p.set_fill_style(css("#e8281f"));
        p.save();
        p.translate(128., 104.);
        p.rotate(-0.42);
        p.fill_rect(-34., -84., 30., 168.);
        for y in [-88., 36.] {
            p.fill_rect(-34., y, 74., 52.);
        }
        p.restore();
        p.set_text_align(Align::Center);
        p.set_text_baseline(Baseline::Middle);
        p.set_font(Font::new(station_font(false, "SOS"), 800, 96.));
        p.fill_text("SOS", 128., 264., Some(240.));
    });
    b.face(sign, d, x + s * 0.03, f + 1.86, 0.36, 0.45, s * HALF, tint(WHITE, 1.7), 0.);
    b.box_(Mat::PAINT, d, x + s * 0.02, f + 1.3, 0.04, 0.32, 0.2, 0x2c2f32);
    b.box_(Mat::PAINT, d, x + s * 0.042, f + 1.41, 0.004, 0.06, 0.15, 0xb4352c);
    b.box_(Mat::RED, d, x + s * 0.044, f + 1.23, 0.01, 0.045, 0.045, 0xd8301f);
}

/// Sheet of small print in a thin dark frame.
pub fn notice(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let sheet = print(b, "wall-notice", 256., 384., |p, w, h| {
        p.set_fill_style(css("#f1ece0"));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(css("#8e2f2a"));
        p.set_text_align(Align::Center);
        p.set_text_baseline(Baseline::Middle);
        p.set_font(Font::new(station_font(false, "안내"), 700, 30.));
        p.fill_text("이용 안내", w / 2., 40., Some(200.));
        p.set_fill_style(css("#62615c"));
        for (i, y) in js::upto(82., 350., 19.).enumerate() {
            p.fill_rect(26., y, if i % 4 == 3 { 118. } else { 204. }, 5.);
        }
    });
    b.box_(Mat::PAINT, d, x + s * 0.012, f + 1.5, 0.024, 0.8, 0.55, 0x4d3a30);
    b.face(sheet, d, x + s * 0.027, f + 1.5, 0.5, 0.75, s * HALF, WHITE, 0.);
}

/// White hydrant case set in the wall, with its call point and red lamp.
pub fn hydrant(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let door = print(b, "wall-hydrant", 288., 416., |p, w, h| {
        p.set_fill_style(css("#e9e8e3"));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(css("#8a8c8c"));
        for (x, y, u, v) in
            [(0., 0., w, 3.), (0., h - 3., w, 3.), (0., 0., 3., h), (w - 3., 0., 3., h), (0., 96., w, 3.), (22., 250., 12., 60.)]
        {
            p.fill_rect(x, y, u, v);
        }
        p.set_fill_style(css("#a5241f"));
        p.fill_rect(84., 28., 54., 48.);
        p.set_fill_style(css("#c9c7c0"));
        p.fill_rect(36., 118., 92., 74.);
        p.set_fill_style(css("#33373a"));
        p.set_text_align(Align::Center);
        p.set_text_baseline(Baseline::Middle);
        p.set_font(Font::new(station_font(false, "소화전"), 700, 40.));
        for (i, c) in ["소", "화", "전"].into_iter().enumerate() {
            p.fill_text(c, 196., 226. + i as f64 * 56., None);
        }
    });
    b.box_(Mat::PAINT, d, x + s * 0.012, f + 0.95, 0.024, 1.3, 0.9, 0xd9d8d3);
    b.face(door, d, x + s * 0.027, f + 0.95, 0.9, 1.3, s * HALF, WHITE, 0.);
    b.box_(Mat::RED, d, x + s * 0.05, f + 1.45, 0.06, 0.07, 0.07, 0xc2281f);
}

/// Mirror in a thin bright frame, `wide` metres along the wall.
pub fn mirror(b: &Batch, d: f64, x: f64, s: f64, f: f64, wide: f64) {
    b.box_(Mat::STEEL, d, x + s * 0.012, f + 1.68, 0.024, 1.24, wide + 0.05, 0xd5d9da);
    b.box_(Mat::CHROME, d, x + s * 0.026, f + 1.68, 0.006, 1.18, wide, 0xaab4b6);
}

/// Dark post of the safety zone under a red lamp, with a low screen behind it.
pub fn zone_post(b: &Batch, d: f64, wall: f64, s: f64, f: f64, dir: f64) {
    let x = wall + s * 0.62;
    let words = print(b, "wall-zone", 64., 256., |p, _, _| {
        p.set_fill_style(css("#e6e9e9"));
        p.set_text_align(Align::Center);
        p.set_text_baseline(Baseline::Middle);
        p.set_font(Font::new(station_font(false, "안전구역"), 600, 48.));
        for (i, c) in ["안", "전", "구", "역"].into_iter().enumerate() {
            p.fill_text(c, 32., 34. + i as f64 * 62., None);
        }
    });
    b.pole(Mat::BASE, d, x, f + 0.04, 0.15, 0.08, 0x55585a);
    b.box_(Mat::PAINT, d, x, f + 0.84, 0.15, 1.6, 0.15, 0x4a4d50);
    b.box_(Mat::STRIP, d, x, f + 1.79, 0.16, 0.3, 0.16, 0xf05a3c);
    b.face(words, d, x + s * 0.077, f + 1.2, 0.12, 0.48, s * HALF, WHITE, 0.);
    let screen = d + dir * 0.2;
    b.box_(Mat::GLASS, screen, wall + s * 0.28, f + 0.6, 0.5, 0.9, 0.012, 0x7fb39c);
    b.box_(Mat::STEEL, screen, wall + s * 0.54, f + 0.55, 0.03, 1.1, 0.03, 0xc3c7c8);
}
