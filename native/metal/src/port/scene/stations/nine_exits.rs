//! src/scene/stations/nine-exits.ts
use super::exit_form::Site;
use super::gurae_ring::ring;
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::subway_entrances::Entrance;

// Street exits that share their shape with no other station.
// Local u runs across the mouth and v into the exit. Sizes are estimates from
// people, steps and handrails. See docs/seoul-exit-shape.md.

#[derive(Clone, Copy, PartialEq)]
pub enum Single {
    Tube,
    Shell,
    Court,
    Ring,
}
pub fn single_exit(b: &Batch, e: &Entrance, s: &Site, kind: Single) {
    match kind {
        Single::Tube => tube(b, e, s),
        Single::Shell => shell(b, e, s),
        Single::Court => court(b, e, s),
        Single::Ring => ring(b, s),
    }
}
/// Dongjak 6: a level glass barrel behind a broad ring of dull metal, on low
/// walls clad in the same metal. Photo 24856.
fn tube(b: &Batch, e: &Entrance, s: &Site) {
    let (point, block) = (s.point, s.block);
    let front = -e.length / 2.;
    let back = e.length / 2.;
    let n = 14.;
    let m = 7.;
    let ring = 0.42;
    let foot = 0.95;
    let crown = 3.25;
    let metal = 0x9a958b;
    let at = |i: f64, v: f64, inner: f64| {
        let t = PI * i / n;
        point((e.width / 2. + 0.06 - inner) * js::cos(t), foot + (crown - foot - inner) * js::sin(t), v)
    };
    let thick = 0.26;
    for i in js::range(0., n) {
        b.quad(Mat::STEEL, at(i, front, 0.), at(i + 1., front, 0.), at(i + 1., front, thick), at(i, front, thick), metal, 1.2);
        b.quad(Mat::STEEL, at(i, front, 0.), at(i, front + ring, 0.), at(i + 1., front + ring, 0.), at(i + 1., front, 0.), metal, 1.2);
        b.quad(
            Mat::STEEL,
            at(i, front, thick),
            at(i + 1., front, thick),
            at(i + 1., front + ring, thick),
            at(i, front + ring, thick),
            metal,
            1.2,
        );
        for k in js::range(0., m) {
            let v0 = front + ring + (back - front - ring) * k / m;
            let v1 = front + ring + (back - front - ring) * (k + 1.) / m;
            b.quad(Mat::GLASS, at(i, v0, 0.04), at(i, v1, 0.04), at(i + 1., v1, 0.04), at(i + 1., v0, 0.04), 0x8fb3b1, 1.);
            b.rod(Mat::STEEL, at(i, v1 - 0.05, 0.08), at(i + 1., v1 - 0.05, 0.08), 0.045, 0x2c3133, 0.);
        }
        // The far end is closed with glass.
        b.quad(
            Mat::GLASS,
            point(0., foot, back - 0.04),
            at(i, back - 0.04, 0.06),
            at(i + 1., back - 0.04, 0.06),
            point(0., foot, back - 0.04),
            0x8fb3b1,
            1.,
        );
    }
    for i in [3., 7., 11.] {
        b.rod(Mat::STEEL, at(i, front + ring, 0.08), at(i, back - 0.05, 0.08), 0.03, 0x2c3133, 0.);
    }
    for side in [-1., 1.] {
        block(Mat::STEEL, side * (e.width / 2. - 0.09), foot / 2., front + ring / 2., 0.3, foot, ring, metal);
        block(Mat::STEEL, side * (e.width / 2. + 0.03), foot / 2., (front + ring + back) / 2., 0.05, foot, back - front - ring, metal);
    }
}
/// National Assembly 6: a dark lattice shell under a green copper roof. It
/// spreads over the pavement at the mouth, like the cap of a mushroom, and
/// draws in behind it. Pale stone horns stand at its feet. Photo 19636.
fn shell(b: &Batch, e: &Entrance, s: &Site) {
    let (point, block) = (s.point, s.block);
    let front = -e.length / 2. - js::min(1.1, e.apron[2] - 0.4);
    let back = e.length / 2.;
    let n = 12.;
    let m = 8.;
    let edge = e.width / 2. - 0.13;
    let reach = js::min_of([1.25, e.apron[0], e.apron[1]]);
    let dark = 0x262b2c;
    let copper = 0x86aa9c;
    let ease = |v: f64| js::pow(((back - v) / (back - front)), 1.7);
    // Across the roof from -1 to 1. The rim is lower than the crown.
    let at = |k: f64, v: f64, up: f64| {
        let t = ease(v);
        let half = edge + 0.12 + reach * t;
        let crown = 2.75 + 1.35 * t;
        let rim = 2.4 + 0.6 * t;
        point(half * k, rim + (crown - rim) * js::pow(js::cos(k * PI / 2.), 0.85) + up, v)
    };
    for j in js::range(0., m) {
        let v0 = front + (back - front) * j / m;
        let v1 = front + (back - front) * (j + 1.) / m;
        for i in js::range(0., n) {
            let k0 = -1. + 2. * i / n;
            let k1 = -1. + 2. * (i + 1.) / n;
            b.quad(Mat::BASE, at(k0, v0, 0.2), at(k0, v1, 0.2), at(k1, v1, 0.2), at(k1, v0, 0.2), copper, 1.2);
            b.quad(Mat::BASE, at(k1, v0, 0.), at(k1, v1, 0.), at(k0, v1, 0.), at(k0, v0, 0.), dark, 1.2);
            // Small lozenges fill the vault.
            if j < m - 2. {
                b.rod(Mat::STEEL, at(k0, v0, -0.04), at(k1, v1, -0.04), 0.028, 0x4a5152, 0.);
                b.rod(Mat::STEEL, at(k1, v0, -0.04), at(k0, v1, -0.04), 0.028, 0x4a5152, 0.);
            }
            if j == 0. {
                b.quad(Mat::BASE, at(k0, v0, 0.), at(k1, v0, 0.), at(k1, v0, 0.2), at(k0, v0, 0.2), 0x6f9a8c, 1.);
            }
        }
        for side in [-1., 1.] {
            b.quad(Mat::BASE, at(side, v0, 0.), at(side, v1, 0.), at(side, v1, 0.2), at(side, v0, 0.2), 0x6f9a8c, 1.);
            // Crossing ribs climb from the wall to the rim.
            let w0 = js::max(-e.length / 2. + 0.35, v0);
            let w1 = js::min(back - 0.1, v1 + 0.5);
            let low = |v: f64| point(side * edge, 1.03, v);
            b.rod(Mat::STEEL, low(w0), at(side * 0.93, v1, 0.), 0.055, dark, 0.);
            b.rod(Mat::STEEL, low(w1), at(side * 0.93, v0, 0.), 0.055, dark, 0.);
        }
    }
    for k in [-0.55, 0.55] {
        b.rod(Mat::STEEL, at(k, front, -0.1), at(k, back, -0.1), 0.075, dark, 0.);
    }
    for side in [-1., 1.] {
        let v = -e.length / 2. - 0.12;
        let u = side * (edge + 0.02);
        b.rod(Mat::BASE, point(u, -0.4, v - 0.22), point(u, 1.02, v + 0.3), 0.22, 0xe3e1da, 0.);
        block(Mat::BASE, u, 0.5, v + 0.55, 0.4, 1., 0.8, 0xe3e1da);
        // Round lamps under the front of the vault.
        b.rod(Mat::LAMP, at(side * 0.42, front + 0.25, -0.16), at(side * 0.42, front + 0.25, -0.05), 0.12, 0xf4f2ea, 0.);
    }
}
/// Hanseong Baekje 2: walls of warm sandstone behind the escalators, a screen
/// of close white fins on the left and a flat roof of white slats. Photo 27230.
fn court(b: &Batch, e: &Entrance, s: &Site) {
    let (point, block) = (s.point, s.block);
    let front = -e.length / 2.;
    let back = e.length / 2.;
    let u = e.width / 2. - 0.1;
    let top = 2.95;
    let white = 0xe9ebe8;
    let sand = [0xb9a27f, 0xab9472, 0xc4ae8b];
    // Courses of long blocks, each in a slightly different shade.
    for i in 0..7 {
        let course = i as f64;
        let h = (course + 0.5) * top / 7.;
        block(Mat::BASE, -u, h, 0.35, 0.24, top / 7. - 0.012, e.length - 0.7, sand[i % 3]);
        block(Mat::BASE, 0., h, back - 0.13, e.width - 0.24, top / 7. - 0.012, 0.22, sand[(i + 1) % 3]);
    }
    let n = js::round(e.length / 0.42);
    for i in js::range_to(0., n) {
        block(Mat::PAINT, u, 1.98, front + 0.08 + (e.length - 0.16) * i / n, 0.2, 1.9, 0.06, white);
    }
    b.quad(
        Mat::GLASS,
        point(u, 1.05, front + 0.1),
        point(u, 1.05, back - 0.1),
        point(u, top, back - 0.1),
        point(u, top, front + 0.1),
        0xc9dbd6,
        1.,
    );
    for side in [-1., 1.] {
        block(Mat::PAINT, side * u, top + 0.09, 0., 0.24, 0.18, e.length, white);
    }
    for v in [front + 0.1, back - 0.1] {
        block(Mat::PAINT, 0., top + 0.09, v, e.width, 0.18, 0.2, white);
    }
    for i in js::range(1., n) {
        block(Mat::PAINT, 0., top + 0.07, front + 0.08 + (e.length - 0.16) * i / n, e.width - 0.3, 0.13, 0.06, white);
    }
    b.quad(
        Mat::GLASS,
        point(-u, top + 0.19, front),
        point(-u, top + 0.19, back),
        point(u, top + 0.19, back),
        point(u, top + 0.19, front),
        0xc9dbd6,
        1.,
    );
    block(Mat::RUBBER, 0., 2.66, front + 0.55, 0.3, 0.42, 0.08, 0x1d2022);
}
