//! Buildings beside the exits of Lines 5 and 6 that only the app draws.
//! Gaehwasan: photograph 28367 shows a silver drum over exit 2, with a red
//! frame round the doors and the name of the station along its top. The common
//! data has one box for the whole building. The box keeps its place behind the
//! drum. Curve, heights and storeys are read against doors 2.4 m high.
use super::town_parts::{Block, Pen, Spot, length, sides, turn};
use crate::canvas::{Align, Baseline, Font, canvas_map, css};
use crate::geom::v2;
use crate::js::{self, PI};
use crate::material::{Mat, Material, mat};
use crate::scene::korean_signs::station_font;
use std::sync::Arc;

const SILVER: u32 = 0x9aa2aa;
const SEAM: u32 = 0x6c7379;
const LEDGE: u32 = 0x868d94;
const GLASS: u32 = 0x39464f;
const FRAME: u32 = 0xb3202a;
/// Middle of the drum on the map, its radius and half its opening.
const DRUM: [f64; 2] = [-15191.6, -694.3];
const RADIUS: f64 = 20.;
const HALF: f64 = 1.016;
const HIGH: f64 = 11.8;
/// Doors of exit 2.
const DOOR: f64 = -15195.6;

/// Point of the front at an angle from the street side.
fn arc(t: f64, r: f64) -> Spot {
    [DRUM[0] + js::sin(t) * r, DRUM[1] - js::cos(t) * r]
}
/// Part of a wall between two shares of its length.
fn part([a, z]: [Spot; 2], p: f64, q: f64) -> [Spot; 2] {
    [p, q].map(|k| [a[0] + (z[0] - a[0]) * k, a[1] + (z[1] - a[1]) * k])
}
/// Square panels with dark joints.
fn panels(d: &Pen, side: [Spot; 2], low: f64, high: f64, wide: f64) {
    let l = length(side[0], side[1]);
    for i in js::range(1., js::ceil((high - low) / 0.95)) {
        d.sheet(Mat::BASE, side, [low + i * 0.95 - 0.015, low + i * 0.95 + 0.015], SEAM, 0.02);
    }
    let n = js::max(1., js::round(l / wide));
    for i in js::range(0., n) {
        d.sheet(Mat::BASE, part(side, i / n, i / n + 0.03 / l), [low, high], SEAM, 0.02);
    }
}
/// The disc of the line and the name, a print to each letter.
fn name(d: &Pen) {
    const SIZE: f64 = 1.45;
    for (i, letter) in ["5", "개", "화", "산", "역"].into_iter().enumerate() {
        let title = format!("Gaehwasan front {letter}");
        let key = mat(&title);
        if !d.b.kit.has(key) {
            let mut map = canvas_map(256., 256., |p, _, _| {
                p.clear_rect(0., 0., 256., 256.);
                if i == 0 {
                    p.set_fill_style(css("#7a5bb0"));
                    p.begin_path();
                    p.arc(128., 128., 104., 0., PI * 2.);
                    p.fill();
                }
                p.set_font(Font::new(station_font(false, letter), 700, if i == 0 { 150. } else { 232. }));
                p.set_fill_style(css(if i == 0 { "#ffffff" } else { "#2456b8" }));
                p.set_text_align(Align::Center);
                p.set_text_baseline(Baseline::Middle);
                p.fill_text(letter, 128., 138., 250.);
            })
            .repeating();
            map.repeat = v2(1., 1.);
            d.b.kit.set(&title, Material { map: Some(Arc::new(map)), alpha_test: 0.5, roughness: 0.6, ..Material::standard() });
        }
        d.b.own_sign(key);
        // Read from the street, west lies on the right.
        let t = 0.12 - i as f64 * (SIZE + 0.12) / RADIUS;
        let half = SIZE / 2. / RADIUS;
        let [a, z] = [arc(t + half, RADIUS + 0.12), arc(t - half, RADIUS + 0.12)];
        let (low, high) = (HIGH - 0.35 - SIZE, HIGH - 0.35);
        d.b.quad(key, d.at(a, low), d.at(z, low), d.at(z, high), d.at(a, high), 0xffffff, SIZE);
    }
}
fn gaehwasan(d: &Pen, _: &[Spot]) {
    let box_ = |[u, v]: [f64; 2], [low, high]: [f64; 2], [s, t]: [f64; 2], color: u32| {
        d.prism(&turn(vec![[u, s], [v, s], [v, t], [u, t]]), low, high, color, color);
    };
    // The office wing.
    let wing = turn(vec![[-15253.5, -704.6], [-15174.5, -704.6], [-15174.5, -672.5], [-15253.5, -672.5]]);
    d.prism(&wing, -3., 10.6, SILVER, 0x8d908f);
    for (i, a, z) in sides(&wing) {
        panels(d, [a, z], 0.3, 10.6, 1.9);
        let n = js::floor(length(a, z) / 3.8);
        for floor in [1.3, 4.6, 7.8] {
            for k in js::range(0., n) {
                d.pane([a, z], [(k + 0.22) / n, (k + 0.78) / n], [floor, floor + 1.3], GLASS, i * 31. + k);
            }
        }
    }
    // The drum in front of it.
    const PARTS: f64 = 22.;
    let mut plan: Vec<Spot> = js::range_to(0., PARTS).map(|i| arc(HALF * (2. * i / PARTS - 1.), RADIUS)).collect();
    plan.extend([[DRUM[0] + 17., -704.], [DRUM[0] - 17., -704.]]);
    let plan = turn(plan);
    d.prism(&plan, -3., HIGH, SILVER, 0x8d908f);
    for (i, a, z) in sides(&plan) {
        let middle = [(a[0] + z[0]) / 2., (a[1] + z[1]) / 2.];
        if middle[1] > -704.3 {
            continue;
        }
        panels(d, [a, z], 0.3, HIGH, 0.95);
        for h in [4.5, 7.1, 9.7, HIGH - 0.12] {
            d.sheet(Mat::STEEL, [a, z], [h - 0.11, h + 0.11], LEDGE, 0.16);
            d.sheet(Mat::BASE, [a, z], [h - 0.17, h - 0.11], 0x5d6368, 0.1);
        }
        if i % 3. == 1. {
            d.pane([a, z], [0.18, 0.82], [7.7, 9.1], GLASS, i);
        }
    }
    // Dark glass doors in a red frame that stands clear of the curve.
    let (front, back) = (-716.4, -711.);
    let dark = turn(vec![[DOOR - 4.4, -714.], [DOOR + 4.4, -714.], [DOOR + 4.4, back], [DOOR - 4.4, back]]);
    d.prism(&dark, -0.2, 3.3, 0x23292e, 0x23292e);
    for k in js::range_to(-3., 3.) {
        box_([DOOR + k * 1.4 - 0.05, DOOR + k * 1.4 + 0.05], [0., 3.3], [-714.12, -713.9], 0x8f979b);
    }
    for s in [-1., 1.] {
        let u = DOOR + s * 4.85;
        box_([u - 0.45, u + 0.45], [-0.3, 4.3], [front, back], FRAME);
    }
    box_([DOOR - 4.4, DOOR + 4.4], [3.3, 4.3], [front + 0.25, back], FRAME);
    name(d);
}

pub fn line56_block(x: f64, z: f64) -> Option<Block> {
    match (x, z) {
        (-15214., -693.) => Some(Block { height: HIGH, draw: Some(gaehwasan), ..Block::default() }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_drum_stays_behind_the_doors_of_exit_2() {
        // Closest to the street is its middle. Exit 2 is mapped at -714.5.
        let nearest = arc(0., RADIUS)[1];
        assert!(nearest > -714.5 && nearest < -714., "{nearest}");
        // At its ends it runs into the box behind it.
        assert!(arc(HALF, RADIUS)[1] > -705.);
        assert!(line56_block(-15214., -693.).is_some() && line56_block(0., 0.).is_none());
    }
}
