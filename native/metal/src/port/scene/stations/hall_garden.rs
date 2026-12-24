//! Beds of shrubs and flowers inside the stations.
use super::incheon2::stone;
use crate::canvas::{Gradient, canvas_map, css, rgba};
use crate::geom::Vector3;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::concourse::Hall;
use crate::scene::geometry::*;
use crate::scene::platform_finish::GLOSS_PAVING;
use crate::scene::seoul_facades::potted;
use std::sync::Arc;

/// Shrubs and flowers of an indoor bed. `spot` gives the ground at a share of
/// its length and depth. Every third plant stands tall at the back, but only
/// beyond `clear` of the length, where nothing on the wall is covered.
pub fn planting(b: &Batch, seed: f64, count: u32, tall: f64, clear: f64, spot: impl Fn(f64, f64) -> Vector3) {
    let rng = random(seed);
    for i in 0..count {
        let along = (f64::from(i) + 0.5) / f64::from(count);
        let low = i % 3 > 0 || along < clear;
        let deep = if low { rng.next() * 0.7 } else { 0.55 + rng.next() * 0.3 };
        let p = spot(along, deep);
        let h = if low { 0.35 + rng.next() * 0.35 } else { tall * (0.75 + rng.next() * 0.25) };
        potted(b, p, h, &rng, h * if low { 1.5 } else { 0.7 });
    }
}

/// Grey stone behind falling water, washed by pink lamps in soft streaks
/// (#40666).
fn water_wall(b: &Batch) -> Mat {
    const NAME: &str = "water-wall";
    let key = mat(NAME);
    if !b.kit.has(key) {
        let map = canvas_map(512., 336., |p, w, h| {
            p.set_fill_style(css("#a8a1a8"));
            p.fill_rect(0., 0., w, h);
            for (at, wide, strength) in [(0.06, 0.1, 0.55), (0.25, 0.08, 0.45), (0.43, 0.1, 0.7), (0.57, 0.07, 0.6), (0.75, 0.07, 0.3), (0.93, 0.08, 0.7)] {
                let pink = |a: f32| rgba(214., 132., 204., a);
                let wash = Gradient::linear((at - wide) * w, 0., (at + wide) * w, 0.);
                p.set_fill_style(wash.stop(0., pink(0.)).stop(0.5, pink(strength)).stop(1., pink(0.)));
                p.fill_rect(0., 0., w, h);
            }
            let dusk = |a: f32| rgba(150., 146., 150., a);
            p.set_fill_style(Gradient::linear(0., 0., 0., h).stop(0., dusk(0.5)).stop(0.35, dusk(0.)).stop(1., dusk(0.65)));
            p.fill_rect(0., 0., w, h);
            p.set_fill_style(rgba(90., 84., 92., 0.35));
            for i in js::range(1., 6.) {
                p.fill_rect(i * w / 6., 0., 1.5, h);
            }
            p.fill_rect(0., h / 2., w, 1.5);
        });
        b.kit.sign(NAME, &Arc::new(map), 0.8);
    }
    b.own_sign(key);
    key
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Garden {
    Curb,
    Basin,
}
/// A bed along the wall outside the gates of a ticket hall. `Curb` is a winding
/// granite edge below the map (#40626 at I219, #40641 at I216), `Basin` a black
/// stone one with a lit wall of water between two pillars (#40666 at I212). The
/// photographs do not show where the beds lie; place and sizes are estimates.
pub fn hall_garden(b: &Batch, hall: &Hall, kind: Garden, seed: f64) {
    let &Hall { y, gate, z, left, .. } = hall;
    let from = gate + 7.2;
    let to = js::min(gate + 14.4, z - 2.6);
    let len = to - from;
    let basin = kind == Garden::Basin;
    let n = if basin { 1. } else { 16. };
    let high = if basin { 0.5 } else { 0.46 };
    let edge = if basin { tint(0x35373b, 3.) } else { stone(0xb9b7b1, 5.) };
    let key = if basin { GLOSS_PAVING } else { Mat::GRANITE };
    // Depth of the bed. Both ends of the winding edge run back to the wall.
    let deep = |t: f64| {
        if basin { 1.25 } else { (0.86 + 0.2 * js::sin(t * 9.4)) * js::min(1., js::sqrt(js::min(t, 1. - t) * 9.) + 0.02) }
    };
    let p = |t: f64, u: f64, h: f64| b.coord(from + len * t, left + u, y + h);
    for i in js::range(0., n) {
        let (t, v) = (i / n, (i + 1.) / n);
        let (q, r) = (deep(t), deep(v));
        let inner = |u: f64| js::max(0.01, u - 0.2);
        b.quad(key, p(t, q, 0.), p(v, r, 0.), p(v, r, high), p(t, q, high), edge, 1.);
        b.quad(key, p(t, q, high), p(v, r, high), p(v, inner(r), high), p(t, inner(q), high), edge, 1.);
        let soil = if basin { 0xa7ab98 } else { 0x4b6136 };
        let g = high - 0.04;
        b.quad(Mat::BASE, p(t, inner(q), g), p(v, inner(r), g), p(v, 0.005, g), p(t, 0.005, g), soil, 1.);
    }
    if basin {
        for t in [0., 1.] {
            b.quad(key, p(t, 0., 0.), p(t, 1.25, 0.), p(t, 1.25, high), p(t, 0., high), edge, 1.);
        }
        let mid = (from + to) / 2.;
        for o in [-1.75, 1.75] {
            b.box_(GLOSS_PAVING, mid + o, left + 0.36, y + 1.3, 0.7, 2.6, 0.62, edge);
        }
        b.box_(Mat::GRANITE, mid, left + 0.2, y + 1.45, 0.3, 1.9, 2.9, stone(0xc9b3bf, 9.));
        b.box_(GLOSS_PAVING, mid, left + 0.34, y + 0.6, 0.62, 0.24, 2.9, edge);
        b.face(water_wall(b), mid, left + 0.356, y + 1.45, 2.88, 1.88, HALF, WHITE, 0.);
    }
    let (count, clear) = if basin { (16, 0.) } else { (22, 0.66) };
    planting(b, seed, count, 1.5, clear, |t, u| {
        // Nothing grows before the wall of water.
        let s = if !basin {
            t * 0.94 + 0.03
        } else if t < 0.5 {
            t * 0.5
        } else {
            1. - (1. - t) * 0.5
        };
        p(s, 0.12 + (deep(s) - 0.36) * (1. - u), high - 0.04)
    });
}
