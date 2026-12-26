//! Low things below ground that are models of their own: a steel case under a
//! name board and wire baskets. They were seen in the photographs named below.
//! Sizes are estimates.
use super::under::{Piece, Thing};
use super::*;
use crate::canvas::{Align, Baseline, Font, Pen, css};
use crate::scene::geometry::{HALF, WHITE};
use crate::scene::korean_signs::station_font;
use crate::scene::stations::line2_campus::print;

/// Steel case with two doors for rescue tools (6981). Its top reaches almost to
/// the name board.
pub(super) const GEAR: Thing = Thing::Own(&Piece { name: "under gear", half: 0.84, out: 0.16, draw: gear });
/// Black basket with a clear bag (6995).
pub(super) const BASKET: Thing = Thing::Own(&Piece { name: "under basket", half: 0.3, out: 0.36, draw: black_basket });
/// Baskets for refuse in steel frames with a yellow strip, orange on Line 3 (5870,
/// 851) and blue on Line 4 (330, 28517). The small print is left out.
pub(super) const ORANGE_BASKET: Thing = Thing::Own(&Piece { name: "under basket", half: 0.3, out: 0.36, draw: orange_basket });
pub(super) const BLUE_BASKET: Thing = Thing::Own(&Piece { name: "under basket", half: 0.3, out: 0.36, draw: blue_basket });
/// Green on Line 2 (38438, 33728).
pub(super) const GREEN_BASKET: Thing = Thing::Own(&Piece { name: "under basket", half: 0.3, out: 0.36, draw: green_basket });
/// Slim steel post to call for help or information (2462, 20876, 33704).
pub(super) const STEEL_POST: Thing = Thing::Own(&Piece { name: "under post", half: 0.2, out: 0.11, draw: steel_post });

fn gear(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let words = print(b, "under-gear", 1024., 160., label);
    b.box_(Mat::STEEL, d, x + s * 0.15, f + 0.45, 0.3, 0.9, 1.6, 0xa39f93);
    for k in [-1., 1.] {
        b.box_(Mat::STEEL, d + k * 0.375, x + s * 0.304, f + 0.46, 0.012, 0.78, 0.735, 0xb4b0a4);
        b.box_(Mat::RUBBER, d + k * 0.06, x + s * 0.314, f + 0.44, 0.012, 0.12, 0.03, 0x2b2d2e);
    }
    b.face(words, d, x + s * 0.312, f + 0.7, 1.36, 0.2125, s * HALF, WHITE, 0.);
}
fn label(p: &Pen, w: f64, h: f64) {
    p.set_fill_style(css("#20285f"));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    for (text, at) in [("인명구조", 0.25), ("장비함", 0.75)] {
        p.set_font(Font::new(station_font(false, text), 700, 96.));
        p.fill_text(text, w * at, h / 2., Some(w * 0.44));
    }
}
fn black_basket(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    basket(b, [d, x + s * 0.36, f], 0x1d1f21);
}
fn orange_basket(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    basket(b, [d, x + s * 0.36, f], 0xd9651f);
    b.box_(Mat::PAINT, d, x + s * 0.625, f + 0.71, 0.01, 0.1, 0.5, 0xe3c02a);
}
fn blue_basket(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    basket(b, [d, x + s * 0.36, f], 0x2272b0);
    b.box_(Mat::PAINT, d, x + s * 0.625, f + 0.71, 0.01, 0.1, 0.5, 0xe3c02a);
}
fn green_basket(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    basket(b, [d, x + s * 0.36, f], 0x4fae3a);
    b.box_(Mat::PAINT, d, x + s * 0.625, f + 0.71, 0.01, 0.1, 0.5, 0xe3c02a);
}
fn steel_post(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let words = print(b, "under-post", 96., 640., post_words);
    b.box_(Mat::STEEL, d, x + s * 0.11, f + 0.92, 0.2, 1.84, 0.32, 0xa7abad);
    b.face(words, d, x + s * 0.212, f + 1.16, 0.18, 1.2, s * HALF, WHITE, 0.);
    for (h, color) in [(0.46, 0xb52a2e), (0.36, 0x2f8a4c)] {
        b.box_(Mat::PAINT, d, x + s * 0.212, f + h, 0.012, 0.05, 0.05, color);
    }
}
/// The words run down the post.
fn post_words(p: &Pen, w: f64, h: f64) {
    p.set_fill_style(css("#a7abad"));
    p.fill_rect(0., 0., w, h);
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    for (text, color, from, pitch) in [("SOS", "#b3202a", 0.08, 0.075), ("INFORMATION", "#33383b", 0.36, 0.057)] {
        p.set_fill_style(css(color));
        p.set_font(Font::new(station_font(false, text), 700, h * pitch * 0.9));
        for (i, letter) in text.chars().enumerate() {
            p.fill_text(&letter.to_string(), w / 2., h * (from + i as f64 * pitch), Some(w * 0.8));
        }
    }
}
/// `q` is the middle of it.
pub(super) fn basket(b: &Batch, [d, q, f]: [f64; 3], paint: u32) {
    const TALL: f64 = 0.78;
    const HALF_WIDE: f64 = 0.26;
    b.box_(Mat::GLASS, d, q, f + TALL / 2., 0.42, TALL - 0.1, 0.42, 0xdfe6e6);
    for h in [0.04, 0.28, 0.52, TALL - 0.02] {
        for k in [-1., 1.] {
            b.box_(Mat::PAINT, d + k * HALF_WIDE, q, f + h, HALF_WIDE * 2., 0.03, 0.02, paint);
            b.box_(Mat::PAINT, d, q + k * HALF_WIDE, f + h, 0.02, 0.03, HALF_WIDE * 2., paint);
        }
    }
    for i in [-1., 0., 1.] {
        for k in [-1., 1.] {
            b.box_(Mat::PAINT, d + i * HALF_WIDE, q + k * HALF_WIDE, f + TALL / 2., 0.02, TALL, 0.02, paint);
            b.box_(Mat::PAINT, d + k * HALF_WIDE, q + i * HALF_WIDE, f + TALL / 2., 0.02, TALL, 0.02, paint);
        }
    }
}

/// As `SIZES` in `under_b.rs`.
#[cfg(test)]
pub(super) const SIZES: &[(&str, [f64; 4])] =
    &[("under gear", [0.82, 0.17, 0., 0.92]), ("under basket", [0.28, 0.28, 0., 0.8]), ("under post", [0.18, 0.12, 0., 1.86])];
