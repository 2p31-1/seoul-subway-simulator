//! Front of a fire hydrant case, printed on sheets that all stations share. Most
//! are bare steel with a red alarm bell, a red lamp and a call button over one
//! door whose name runs down it: 127, 3534, 26249, 33621, 18806 and 18808. Newer
//! lines have the same in off-white: 965. The plan of the parts follows 26249.
use super::hall_stands::write;
use crate::canvas::{Gradient, Pen, canvas_map, css};
use crate::js;
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::*;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq)]
pub enum Coat {
    Steel,
    White,
}

fn rect(p: &Pen, color: &str, x: f64, y: f64, w: f64, h: f64) {
    p.set_fill_style(css(color));
    p.fill_rect(x, y, w, h);
}
fn disc(p: &Pen, color: &str, x: f64, y: f64, r: f64) {
    p.set_fill_style(css(color));
    p.begin_path();
    p.arc(x, y, r, 0., js::PI * 2.);
    p.fill();
}
/// Height of the panel with the bell, of 1.
const PANEL: f64 = 0.19;

fn front(p: &Pen, w: f64, h: f64, coat: Coat) {
    let steel = coat == Coat::Steel;
    if steel {
        let g = Gradient::linear(0., 0., w, h).stop(0., css("#b4b6b4")).stop(0.45, css("#989b9a")).stop(1., css("#a9abaa"));
        p.set_fill_style(g);
        p.fill_rect(0., 0., w, h);
        // Fine upright brushing and years of scratches.
        let rng = random(41.);
        for _ in 0..260 {
            let (x, y) = (rng.next() * w, rng.next() * h);
            rect(p, if rng.next() < 0.5 { "#ffffff14" } else { "#00000010" }, x, y, 1. + rng.next() * 2., 40. + rng.next() * h * 0.4);
        }
    } else {
        rect(p, "#dddcd5", 0., 0., w, h);
    }
    let gap = if steel { "#4b4e4e" } else { "#8a8b87" };
    for (x, y, u, v) in [(6., 6., w - 12., 3.), (6., h - 9., w - 12., 3.), (6., 6., 3., h - 12.), (w - 9., 6., 3., h - 12.), (6., h * PANEL, w - 12., 4.)] {
        rect(p, gap, x, y, u, v);
    }
    // Lamp, button and the round lid of the telephone socket beside the bell.
    let row = h * PANEL * 0.52;
    rect(p, "#f2efe6", w * 0.5, 16., w * 0.2, 12.);
    disc(p, "#6d6f6e", w * 0.6, row, 15.);
    disc(p, "#c4c6c5", w * 0.6, row, 11.);
    disc(p, "#7c7f7e", w * 0.84, row, 27.);
    disc(p, if steel { "#b3b5b4" } else { "#d3d2cb" }, w * 0.84, row, 23.);
    for i in 0..5 {
        rect(p, "#5d605f", w * 0.84 - 12., row - 11. + f64::from(i) * 5., 24., 2.);
    }
    // The pull lies in a slot on the left.
    rect(p, "#3b3e3e", 28., h * 0.42, 17., h * 0.17);
    rect(p, "#8d908f", 33., h * 0.43, 6., h * 0.15);
    // How to use it: a sheet with a red head.
    let (x, y, u, v) = (w * 0.64, h * PANEL + 34., w * 0.26, h * 0.2);
    rect(p, "#f1efe6", x, y, u, v);
    rect(p, "#c23a30", x, y, u, v * 0.17);
    for i in 0..6 {
        rect(p, if i % 3 == 2 { "#c9695f" } else { "#8b8d88" }, x + 8., y + v * 0.26 + f64::from(i) * v * 0.115, u - if i % 2 == 0 { 16. } else { 30. }, 4.);
    }
    for (i, c) in ["소", "화", "전"].into_iter().enumerate() {
        write(p, c, w * 0.47, h * (0.5 + 0.155 * i as f64), h * 0.066, w * 0.3, if steel { "#8a6f2c" } else { "#b3362d" });
    }
}

/// The sheet with the whole front.
pub fn print(b: &Batch, coat: Coat) -> Mat {
    let steel = coat == Coat::Steel;
    let name = if steel { "Fire case steel" } else { "Fire case white" };
    let key = mat(name);
    if !b.kit.has(key) {
        let map = Arc::new(canvas_map(480., 768., |p, w, h| front(p, w, h, coat)));
        let (roughness, metalness) = if steel { (0.42, 0.35) } else { (0.4, 0.04) };
        b.kit.set(name, Material { map: Some(map), roughness, metalness, ..Material::standard() });
    }
    b.own_sign(key);
    key
}
/// A case `wide` by `high` metres on the wall `x`, its foot `low` over the floor.
#[allow(clippy::too_many_arguments)]
pub fn fire_case(b: &Batch, d: f64, x: f64, s: f64, f: f64, coat: Coat, [wide, high, low]: [f64; 3]) {
    let steel = coat == Coat::Steel;
    let key = print(b, coat);
    let deep = 0.045;
    let y = f + low + high / 2.;
    let (body, paint) = if steel { (Mat::STEEL, 0x9da09f) } else { (Mat::PAINT, 0xd6d5ce) };
    b.box_(body, d, x + s * deep / 2., y, deep, high, wide, paint);
    // 종과 등은 그림 위에 붙으므로 그림과 함께 나온다.
    let deep = deep + b.print_gap(d);
    b.face(key, d, x + s * (deep + 0.003), y, wide - 0.012, high - 0.012, s * HALF, WHITE, 0.);
    // The print starts at the left hand of the viewer.
    let right = s * b.layout_sign(d);
    let row = y + high / 2. - high * PANEL * 0.52;
    let at = |u: f64| d + right * (u - 0.5) * wide;
    let r = js::min(0.085, wide * 0.12);
    // Bell: a shallow red dome of two steps with a bright boss.
    for (k, out, thick) in [(1., 0.018, 0.036), (0.78, 0.045, 0.02)] {
        disc3(b, at(0.24), x + s * (deep + out), row, r * k, thick, s, 0xb8261f);
    }
    disc3(b, at(0.24), x + s * (deep + 0.058), row, r * 0.2, 0.01, s, 0xd9d9d4);
    // Lamp in a steel ring.
    disc3(b, at(0.44), x + s * (deep + 0.008), row + 0.012, 0.034, 0.016, s, 0x8f9291);
    b.box_(Mat::RED, at(0.44), x + s * (deep + 0.03), row + 0.012, 0.045, 0.04, 0.04, 0xe0382c);
}
/// An upright disc on a wall, from eight-sided strips.
#[allow(clippy::too_many_arguments)]
fn disc3(b: &Batch, d: f64, x: f64, y: f64, r: f64, thick: f64, s: f64, color: u32) {
    const N: usize = 14;
    let ring = |i: usize, out: f64| {
        let a = js::PI * 2. * i as f64 / N as f64;
        b.coord(d + r * js::cos(a), x + s * out, y + r * js::sin(a))
    };
    let half = thick / 2.;
    for i in 0..N {
        b.quad(Mat::PAINT, ring(i, -half), ring(i + 1, -half), ring(i + 1, half), ring(i, half), color, 1.);
        if i % 2 == 0 {
            b.quad(Mat::PAINT, b.coord(d, x + s * half, y), ring(i, half), ring(i + 1, half), ring(i + 2, half), color, 1.);
        }
    }
}
/// Red tag with an arrow over the case (127, 18808).
pub fn tag(b: &Batch, d: f64, x: f64, s: f64, y: f64) {
    let name = "Fire case tag";
    let key = mat(name);
    if !b.kit.has(key) {
        let map = canvas_map(128., 128., |p, w, h| {
            rect(p, "#c2281f", 0., 0., w, h);
            write(p, "소화전", w / 2., 28., 34., w - 16., "#ffffff");
            p.set_fill_style(css("#ffffff"));
            p.begin_path();
            p.move_to(64., 116.);
            p.line_to(28., 80.);
            p.line_to(52., 80.);
            p.line_to(52., 52.);
            p.line_to(76., 52.);
            p.line_to(76., 80.);
            p.line_to(100., 80.);
            p.fill();
        });
        b.kit.set(name, Material { map: Some(Arc::new(map)), roughness: 0.5, ..Material::standard() });
    }
    b.own_sign(key);
    b.face(key, d, x + s * 0.008, y, 0.16, 0.16, s * HALF, WHITE, 0.);
}
