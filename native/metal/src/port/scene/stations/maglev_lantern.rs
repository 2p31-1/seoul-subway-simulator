//! src/scene/stations/maglev-lantern.ts
use super::arex_hall_parts::{Spot, bar, panel};
use super::arex_parts::Shed;
use crate::geom::{Color, color};
use crate::js::{self, PI};
use crate::material::{Mat, Material};
use crate::scene::airport_stations::DAYLIGHT;

/// The opening left in the deck, from t to t and half as wide as x.
#[derive(Clone, Copy)]
pub struct Hole {
    pub from: f64,
    pub to: f64,
    pub x: f64,
}
/// The oval lantern of Paradise City and Water Park. It breaks through the
/// closed deck above the tracks and rises as a shallow dome of milky panes in
/// a white grid. The frames of the roof run on beneath it: photos 465, 18430,
/// 8823 and 43214.
///
/// `low` and `high` give the soffit and the weather skin at a lateral offset.
pub fn oval_lantern(
    s: &Shed,
    q: &dyn Fn(f64) -> f64,
    hole: Hole,
    low: &dyn Fn(f64) -> f64,
    high: &dyn Fn(f64) -> f64,
    soffit: Color,
    deck: u32,
) {
    if !s.b.kit.has(DAYLIGHT) {
        s.b.kit.set("arex-skylight", Material { color: color(0xc5e7ff), ..Material::basic() });
    }
    let mid = (hole.from + hole.to) / 2.;
    let half = (hole.to - hole.from) / 2.;
    let long = half - 1.1;
    let wide = hole.x - 0.5;
    let sides = 32.;
    let crown = 1.15;
    const PALE: u32 = 0xe4e6e4;
    const MILK: u32 = 0xf2f4ee;
    let oval = |i: f64, k: f64| {
        let e = i / sides * PI * 2.;
        [mid + long * k * js::cos(e), wide * k * js::sin(e)]
    };
    // The corners of the opening fall on the diagonals of the oval. The ring
    // reaches a little under the deck, as their edges are divided differently.
    let lap = 0.12;
    let sink = 0.03;
    let edge = |i: f64| {
        let e = i / sides * PI * 2.;
        let k = 1. / js::max(js::abs(js::cos(e)), js::abs(js::sin(e)));
        [mid + (half + lap) * k * js::cos(e), (hole.x + lap) * k * js::sin(e)]
    };
    let put = |[t, x]: [f64; 2], y: f64| -> Spot { [t, q(x), y] };
    let dome = |t: f64, x: f64| high(0.) + 0.1 + crown * (1. - js::pow((t - mid) / long, 2.) - js::pow(x / wide, 2.));
    let skin = |i: f64, k: f64, lift: f64| {
        let [t, x] = oval(i, k);
        put([t, x], dome(t, x) + lift)
    };
    for i in js::range(0., sides) {
        let (a, z) = (oval(i, 1.), oval(i + 1., 1.));
        let (c, d) = (edge(i), edge(i + 1.));
        panel(s, Mat::PAINT, put(a, low(a[1])), put(z, low(z[1])), put(d, low(d[1]) + sink), put(c, low(c[1]) + sink), soffit);
        panel(s, Mat::BASE, put(a, high(a[1])), put(z, high(z[1])), put(d, high(d[1]) - sink), put(c, high(c[1]) - sink), deck);
        panel(s, Mat::PAINT, put(a, low(a[1])), put(z, low(z[1])), skin(i + 1., 1., 0.), skin(i, 1., 0.), PALE);
        bar(s, put(a, low(a[1]) - 0.06), put(z, low(z[1]) - 0.06), 0.09, PALE);
        for [k, n] in [[1., 0.72], [0.72, 0.4], [0.4, 0.]] {
            let glass = [skin(i, k, 0.08), skin(i + 1., k, 0.08), skin(i + 1., n, 0.08), skin(i, n, 0.08)];
            panel(s, Mat::GLASS, glass[0], glass[1], glass[2], glass[3], 0x67a9d6);
            // The panes shine on one side only, so they are wound to face down.
            let (p, q, r, o) = (skin(i, k, 0.), skin(i + 1., k, 0.), skin(i + 1., n, 0.), skin(i, n, 0.));
            if s.b.course.dir < 0. {
                panel(s, DAYLIGHT, p, q, r, o, MILK);
            } else {
                panel(s, DAYLIGHT, q, p, o, r, MILK);
            }
        }
    }
    // Bars of the grid follow the dome a hand below the panes.
    let rib = |from: [f64; 2], to: [f64; 2], parts: f64, r: f64| {
        let at = |i: f64| {
            let u = i / parts;
            let t = from[0] + (to[0] - from[0]) * u;
            let x = from[1] + (to[1] - from[1]) * u;
            put([t, x], dome(t, x) - 0.05)
        };
        for i in js::range(0., parts) {
            bar(s, at(i), at(i + 1.), r, PALE);
        }
    };
    for t in js::upto(-js::floor(long / 1.3) * 1.3, long, 1.3) {
        let x = wide * js::sqrt(1. - js::pow(t / long, 2.)) - 0.12;
        if x > 0.5 {
            rib([mid + t, -x], [mid + t, x], 4., 0.05);
        }
    }
    for x in js::upto(-3.9, 4., 1.3) {
        let t = long * js::sqrt(1. - js::pow(x / wide, 2.)) - 0.12;
        rib([mid - t, x], [mid + t, x], 8., 0.035);
    }
}
