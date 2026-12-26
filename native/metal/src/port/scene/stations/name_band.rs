//! The blue band over the entrances of a station building: the code in a ring,
//! the name in three scripts and the number of the exit (31443, 31779, 31776,
//! 31774, 31769, 31760, 26212). Doors behind a porch carry a second one that
//! points to the tracks (28684, 19121). No mark of the operator is drawn.
use super::house_parts::{FromSquare, Site};
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css, hex};
use crate::js;
use crate::lines::Stop;
use crate::material::{Mat, Material, mat};
use crate::scene::korean_signs::{station_font, station_reading};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq)]
enum Words {
    Name,
    Tracks,
}

/// Text from `x` to the right. Returns its end.
fn run(p: &Pen, text: &str, x: f64, y: f64, size: f64, weight: u16) -> f64 {
    p.set_text_align(Align::Left);
    p.set_font(Font::new(station_font(false, text), weight, size));
    p.fill_text(text, x, y, None);
    x + p.measure_text(text).width
}
fn length(p: &Pen, text: &str, size: f64, weight: u16) -> f64 {
    p.set_font(Font::new(station_font(false, text), weight, size));
    p.measure_text(text).width
}
/// White on the blue of the band. `h` is its height.
fn name(p: &Pen, stop: &Stop, exit: Option<&str>, w: f64, h: f64) {
    let mid = h * 0.53;
    // The exit stands at the right-hand end, its number in a frame.
    let small = length(p, "Entrance", h * 0.2, 500);
    let mut right = w - h * 0.35 - small;
    run(p, "출입구", right, h * 0.38, h * 0.32, 600);
    run(p, "Entrance", right, h * 0.74, h * 0.2, 500);
    if let Some(exit) = exit {
        let side = h * 0.64;
        right -= side + h * 0.16;
        p.set_line_width(h * 0.035);
        p.stroke_rect(right, (h - side) / 2., side, side);
        let wide = length(p, exit, h * 0.52, 700);
        run(p, exit, right + (side - wide) / 2., mid, h * 0.52, 700);
    }
    let hanja = station_reading(stop);
    let parts = [(stop.name.as_str(), 0.62, 700), (stop.en.as_str(), 0.36, 500), (hanja, 0.34, 500)];
    let gap = h * 0.32;
    let ring = h * 0.38;
    let room = right - h * 0.4;
    let whole = |n: usize| {
        let text: f64 = parts[..n].iter().map(|&(text, size, weight)| length(p, text, h * size, weight) + gap).sum();
        ring * 2. + text
    };
    // Short bands leave out the characters, then the romanised name.
    let n = (1..=3).rev().find(|&n| whole(n) < room).unwrap_or(1);
    let mut x = h * 0.3 + js::max(0., (room - whole(n)) * 0.45);
    p.set_line_width(h * 0.03);
    p.begin_path();
    p.arc(x + ring, h / 2., ring, 0., js::PI * 2.);
    p.stroke();
    let size = h * if stop.code.len() > 4 { 0.2 } else { 0.27 };
    let wide = length(p, &stop.code, size, 600);
    run(p, &stop.code, x + ring - wide / 2., mid, size, 600);
    x += ring * 2. + gap;
    for (text, size, weight) in &parts[..n] {
        x = run(p, text, x, mid, h * size, *weight) + gap;
    }
}
fn tracks(p: &Pen, w: f64, h: f64) {
    let (mid, gap) = (h * 0.53, h * 0.3);
    let whole = h * 0.7 + length(p, "타는 곳", h * 0.52, 700) + gap + length(p, "Tracks", h * 0.34, 500);
    let x = (w - whole) / 2.;
    // An arrow straight ahead.
    let at = x + h * 0.25;
    p.set_line_width(h * 0.09);
    p.begin_path();
    p.move_to(at, h * 0.8);
    p.line_to(at, h * 0.24);
    p.move_to(at - h * 0.2, h * 0.44);
    p.line_to(at, h * 0.22);
    p.line_to(at + h * 0.2, h * 0.44);
    p.stroke();
    let x = run(p, "타는 곳", x + h * 0.7, mid, h * 0.52, 700) + gap;
    run(p, "Tracks", x, mid, h * 0.34, 500);
}
fn print(s: &Site, words: Words, along: f64, high: f64, color: u32) -> Mat {
    let h = js::round(js::min(128., 2048. * high / along));
    let w = js::round(h * along / high);
    let kind = if words == Words::Name { "Name" } else { "Track" };
    let id = format!("{kind} band {} {w} {h}", s.stop.code);
    let key = mat(&id);
    if !s.b.kit.has(key) {
        let map = canvas_map(w, h, |p, w, h| {
            p.set_fill_style(hex(color));
            p.fill_rect(0., 0., w, h);
            p.set_fill_style(css("#fff"));
            p.set_stroke_style(css("#fff"));
            p.set_text_baseline(Baseline::Middle);
            match words {
                // One number only where the station has a single exit.
                Words::Name => name(p, s.stop, if let [exit] = s.exits { Some(*exit) } else { None }, w, h),
                Words::Tracks => tracks(p, w, h),
            }
        });
        s.b.kit.sign(&id, &Arc::new(map), 0.95);
    }
    s.b.own_sign(key);
    key
}

/// The name band as a picture, for one that does not face away from the tracks.
pub fn name_print(s: &Site, along: f64, high: f64, color: u32) -> Mat {
    print(s, Words::Name, along, high, color)
}

#[allow(clippy::too_many_arguments)]
impl Site<'_> {
    fn lettered(&self, words: Words, [u, v, y]: [f64; 3], [along, deep, high]: [f64; 3], color: u32) {
        self.box_(Mat::PAINT, u, v, y, along, deep, high, color);
        self.sign(print(self, words, along, high, color), u, v + deep / 2. + 0.012, y, along, high);
    }
    pub fn band(&self, u: f64, v: f64, y: f64, along: f64, deep: f64, high: f64, color: u32) {
        self.lettered(Words::Name, [u, v, y], [along, deep, high], color);
    }
    pub fn track_band(&self, u: f64, v: f64, y: f64, along: f64, deep: f64, high: f64, color: u32) {
        self.lettered(Words::Tracks, [u, v, y], [along, deep, high], color);
    }
}
#[allow(clippy::too_many_arguments)]
impl FromSquare<'_> {
    pub fn band(&self, u: f64, v: f64, y: f64, along: f64, deep: f64, high: f64, color: u32) {
        self.0.band(-u, v, y, along, deep, high, color);
    }
}

/// Letters that follow the rim of a round gable, over 1024 × 512 for a half
/// circle whose radius fills the picture (26212, 27021).
pub fn arch_letters(s: &Site) -> Mat {
    let id = format!("Arch letters {}", s.stop.code);
    let key = mat(&id);
    if !s.b.kit.has(key) {
        let map = canvas_map(1024., 512., |p, _, _| {
            p.set_fill_style(hex(0x2453a8));
            p.set_text_align(Align::Center);
            p.set_text_baseline(Baseline::Middle);
            let round = |text: &str, r: f64, size: f64, reach: f64| {
                p.set_font(Font::new(station_font(false, text), 700, size));
                let letters: Vec<String> = text.chars().map(String::from).collect();
                let widths: Vec<f64> = letters.iter().map(|c| p.measure_text(c).width).collect();
                let whole: f64 = widths.iter().sum();
                let mut done = 0.;
                for (c, wide) in letters.iter().zip(widths) {
                    let turn = ((done + wide / 2.) / whole - 0.5) * reach;
                    done += wide;
                    p.save();
                    p.translate(512. + r * js::sin(turn), 512. - r * js::cos(turn));
                    p.rotate(turn);
                    p.fill_text(c, 0., 0., None);
                    p.restore();
                }
            };
            round(&format!("{}역", s.stop.name), 452., 92., 2.1);
            round(&format!("{} Station", s.stop.en), 384., 28., 1.1);
        });
        s.b.kit.set(&id, Material { map: Some(Arc::new(map)), alpha_test: 0.48, roughness: 0.55, ..Material::standard() });
    }
    s.b.own_sign(key);
    key
}
