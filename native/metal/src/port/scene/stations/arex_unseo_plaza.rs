//! src/scene/stations/arex-unseo-plaza.ts
//!
//! Ground in front of Unseo on both sides of the line. The town side is a broad
//! square of tan and pink slabs with grey bands and pines at its flanks
//! (photos 24754, 20268, 40813 and 46911). Beyond the expressway a brick square
//! leads to the way under the road, below a green glass roof that falls in an
//! arc, with a glazed lift beside it (19214 and 25262). The far entrance stands
//! where the map has exit 2 and the end of the subway (node 8236377497, way
//! 1107949641). The map has no outline of either square; their sizes are estimates.
use crate::canvas::{canvas_map, css};
use crate::js::{self, PI};
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::{WHITE, random};
use crate::scene::pine::pine;
use crate::scene::rail_ground::rail_street;
use crate::scene::stations::arex_hall_parts::{bar, bar_in, mass, panel, pillar, spot, tiled};
use crate::scene::stations::arex_parts::{Seat, Shed, across, along, turn_of};
use std::sync::Arc;

fn street(s: &Shed, t: f64, q: f64) -> f64 {
    rail_street(&s.b.course, along(s, t), across(s, q), -7.3)
}
const FRAME: u32 = 0xc9cdca;
const GREEN: u32 = 0x4f8f80;
pub fn paving(s: &Shed, name: &str, unit: f64, tones: &[&str], joint: &str) -> Mat {
    let kit = &s.b.kit;
    let key = mat(name);
    if !kit.has(key) {
        let rng = random(808. + unit * 10.);
        let map = canvas_map(512., 512., |p, w, h| {
            let n = js::round(4. / unit);
            let m = w / n;
            p.set_fill_style(css(joint));
            p.fill_rect(0., 0., w, h);
            for i in js::range(0., n) {
                for j in js::range(0., n) {
                    // The first tone fills most of the ground.
                    let tone = if rng.next() < 0.62 { 0. } else { js::floor(rng.next() * tones.len() as f64) };
                    p.set_fill_style(css(tones[tone as usize]));
                    p.fill_rect(i * m + 0.7, j * m + 0.7, m - 1.4, m - 1.4);
                }
            }
        });
        kit.set(name, Material { map: Some(Arc::new(map.repeating())), roughness: 0.82, ..Material::standard() });
    }
    key
}
/// Paving that follows the ground, in cells of about five metres.
#[allow(clippy::too_many_arguments)]
fn court(s: &Shed, key: Mat, a: f64, z: f64, from: f64, to: f64, lift: f64, color: u32) {
    court_on(s, key, a, z, from, to, lift, color, street);
}
#[allow(clippy::too_many_arguments)]
pub fn court_on(s: &Shed, key: Mat, a: f64, z: f64, from: f64, to: f64, lift: f64, color: u32, level: fn(&Shed, f64, f64) -> f64) {
    let n = js::max(1., js::ceil((z - a) / 5.));
    let m = js::max(1., js::ceil(js::abs(to - from) / 5.));
    let at = |i: f64, j: f64| {
        let t = a + (z - a) * i / n;
        let q = from + (to - from) * j / m;
        [t, q, level(s, t, q) + lift]
    };
    for i in js::range(0., n) {
        for j in js::range(0., m) {
            tiled(s, key, [at(i, j), at(i + 1., j), at(i + 1., j + 1.), at(i, j + 1.)], color, 4.);
        }
    }
}
/// Top of the slabs of the square, above the land.
pub const SQUARE: f64 = 0.07;
pub fn unseo_plaza(s: &Shed) {
    let b = s.b;
    let rng = random(4208.);
    let slabs = paving(s, "Unseo slabs", 0.5, &["#b9a895", "#b39a8b", "#a99f93", "#c2b4a3", "#a88f82"], "#8f857a");
    court(s, slabs, -35., 35., 36.5, 78., SQUARE, 0xd6c6c2);
    for q in [47., 62.] {
        court(s, Mat::CEMENT, -35., 35., q, q + 1.6, 0.085, 0x77787a);
    }
    for t in [-18., 17.] {
        court(s, Mat::CEMENT, t, t + 1.6, 36.5, 78., 0.09, 0x77787a);
    }
    court(s, Mat::CEMENT, -1.2, -0.85, 36.5, 78., 0.095, 0xd6a534);
    // Beds with pines beside the two low points of the roof.
    for k in [-1., 1.] {
        court(s, Mat::CEMENT, if k < 0. { -47. } else { 36. }, if k < 0. { -36. } else { 47. }, 41., 62., 0.12, 0x6d5f45);
        for i in js::range(0., 8.) {
            let t = k * (37.4 + rng.next() * 8.4);
            let q = 42.5 + i * 2.4 + rng.next();
            let p = spot(s, [t, q, street(s, t, q)]);
            pine(b, p.x, p.y, p.z, 5.6 + rng.next() * 2.6, &rng);
        }
        for q in [44., 57., 70.] {
            let t = k * 23.;
            let y = street(s, t, q);
            pillar(s, Mat::PAINT, t, q, y - 0.3, y + 4.6, 0.07, 0x4b4f52);
            mass(s, Mat::PAINT, t, q, y + 4.65, 0.5, 0.12, 0.5, 0x4b4f52);
            mass(s, Mat::LAMP, t, q, y + 4.57, 0.4, 0.05, 0.4, 0xfff4de);
        }
        // Hand rails where the ground steps down to the doors.
        for o in [0., 1.5] {
            let t = k * (9. + o);
            let y = street(s, t, 38.);
            for h in [0.5, 0.92] {
                bar_in(s, Mat::STEEL, [t, 36.6, y + h], [t, 39.4, y + h], 0.03, 0xbfc4c6);
            }
            for q in [36.6, 38., 39.4] {
                bar_in(s, Mat::STEEL, [t, q, y - 0.1], [t, q, y + 0.92], 0.03, 0xbfc4c6);
            }
        }
    }
    for t in [-12.6, -4.6, 4.2, 12.2] {
        let y = street(s, t, 37.4);
        pillar(s, Mat::BASE, t, 37.4, y, y + 0.42, 0.52, 0x2c2e30);
        pillar(s, Mat::CEMENT, t, 37.4, y + 0.42, y + 0.46, 0.46, 0x7c5b3c);
    }
    // Station pole at the road.
    let y = street(s, 12., 74.);
    mass(s, Mat::BASE, 12., 74., y + 2.6, 0.36, 5.4, 1.05, 0x24272a);
    mass(s, Mat::BASE, 12., 74.19, y + 4.55, 0.02, 0.5, 0.5, 0x2b6cb5);
    b.face(s.labels.pole, along(s, 12.), across(s, 74.2), y + 3., 0.72, 2.2, PI / 2. * b.course.dir, WHITE, 0.);
    // Laid out towards Seoul, as it is seen from the far square with the lift on
    // the right. The mouth opens at exit 2, right across from exit 1.
    let seat = Seat { d: along(s, 22.), run: -b.course.dir, x: across(s, -14.5), turn: turn_of(s) };
    underpass(&Shed { seat: Some(seat), ..*s });
}
fn underpass(s: &Shed) {
    let t0 = 18.8;
    let t1 = 25.2;
    let mouth = -75.5;
    let foot = -63.8;
    let y = street(s, 22., mouth);
    let long = foot - mouth;
    let bricks = paving(s, "Unseo bricks", 0.25, &["#b98068", "#c59078", "#a9705c", "#6f6d6e", "#c9b9a8", "#8d8a88"], "#7d6257");
    court(s, bricks, 10., 36., -92., mouth, 0.07, 0xffffff);
    court(s, bricks, 10., t0 - 0.2, mouth, -62.5, 0.07, 0xffffff);
    court(s, bricks, t1 + 0.2, 36., mouth, -62.5, 0.07, 0xffffff);
    for t in [15., 16.6, 26.4, 28.] {
        court(s, Mat::CEMENT, t, t + 0.8, -92., mouth, 0.085, if t == 15. || t == 28. { 0x6b6d70 } else { 0xc9bda9 });
    }
    // Level at the mouth, then an arc down to the kerb at the far end.
    let top = |e: f64| y + 3.35 - 2.75 * js::pow(js::max(0., (e - 0.18) / 0.82), 2.1);
    let n = 10.;
    let q = |e: f64| mouth + long * e;
    for i in js::range(0., n) {
        let e = i / n;
        let g = (i + 1.) / n;
        panel(s, Mat::GLASS, [t0, q(e), top(e)], [t1, q(e), top(e)], [t1, q(g), top(g)], [t0, q(g), top(g)], GREEN);
        panel(
            s,
            Mat::GLASS,
            [t0, q(e), top(e) - 0.02],
            [t1, q(e), top(e) - 0.02],
            [t1, q(g), top(g) - 0.02],
            [t0, q(g), top(g) - 0.02],
            GREEN,
        );
        bar(s, [t0, q(e), top(e) - 0.06], [t1, q(e), top(e) - 0.06], 0.05, FRAME);
        for t in [t0, (t0 + t1) / 2., t1] {
            bar(s, [t, q(e), top(e)], [t, q(g), top(g)], if t == t0 || t == t1 { 0.11 } else { 0.05 }, FRAME);
        }
        for t in [t0, t1] {
            panel(s, Mat::GLASS, [t, q(e), y + 0.5], [t, q(g), y + 0.5], [t, q(g), js::max(y + 0.5, top(g))], [t, q(e), top(e)], GREEN);
            if top(e) > y + 0.7 {
                mass(s, Mat::PAINT, t, q(e), (y + 0.5 + top(e)) / 2., 0.11, top(e) - y - 0.5, 0.13, FRAME);
            }
            if top(g) > y + 1.9 {
                bar(s, [t, q(e), y + 1.75], [t, q(g), y + 1.75], 0.035, FRAME);
            }
        }
    }
    panel(
        s,
        Mat::BASE,
        [t0 - 0.5, mouth - 0.7, top(0.) + 0.1],
        [t1 + 0.5, mouth - 0.7, top(0.) + 0.1],
        [t1 + 0.5, mouth + 0.6, top(0.) + 0.1],
        [t0 - 0.5, mouth + 0.6, top(0.) + 0.1],
        0xd5d7d4,
    );
    mass(s, Mat::BASE, (t0 + t1) / 2., mouth - 0.7, top(0.), 0.1, 0.24, t1 - t0 + 1., 0xd5d7d4);
    for t in [t0, t1] {
        mass(s, Mat::GRANITE, t, (mouth + foot) / 2., y + 0.2, long, 0.62, 0.4, 0xb1aca4);
    }
    mass(s, Mat::GRANITE, (t0 + t1) / 2., foot, y + 0.2, 0.4, 0.62, t1 - t0 + 0.4, 0xb1aca4);
    // Only the mouth shows. Treads grow darker towards the closed way below.
    mass(s, Mat::RUBBER, (t0 + t1) / 2., mouth + long / 2. + 1.2, y + 0.1, long - 2.6, 0.05, t1 - t0 - 0.4, 0x17191a);
    for i in js::range(0., 9.) {
        mass(
            s,
            Mat::GRANITE,
            (t0 + t1) / 2.,
            mouth + 0.9 + i * 0.34,
            y + 0.15 - i * 0.004,
            0.32,
            0.05,
            t1 - t0 - 0.42,
            0x8f8d88 - 0x0e0e0e * i as u32,
        );
    }
    for t in [t0 + 0.4, (t0 + t1) / 2., t1 - 0.4] {
        bar(s, [t, mouth + 0.5, y + 1.], [t, mouth + 1.4, y + 1.], 0.03, 0x3a3d3f);
        bar(s, [t, mouth + 1.4, y + 1.], [t, mouth + 3.6, y + 0.15], 0.03, 0x3a3d3f);
        bar(s, [t, mouth + 0.5, y], [t, mouth + 0.5, y + 1.], 0.03, 0x3a3d3f);
    }
    // Glazed lift in a grey frame.
    let c = 28.4;
    let r = -69.;
    let g = street(s, c, r);
    let high = 4.4;
    mass(s, Mat::GLASS, c, r, g + high / 2., 2.7, high, 2.7, 0x9fc0b8);
    for u in [-1.35, 0., 1.35] {
        for v in [-1.35, 1.35] {
            mass(s, Mat::PAINT, c + u, r + v, g + high / 2., 0.12, high, 0.12, FRAME);
            mass(s, Mat::PAINT, c + v, r + u, g + high / 2., 0.12, high, 0.12, FRAME);
        }
    }
    for h in [1.1, 2.2, 3.3, high] {
        mass(s, Mat::PAINT, c, r, g + h, 2.8, 0.1, 2.8, FRAME);
    }
    mass(s, Mat::STEEL, c, r - 1.38, g + 1.08, 0.08, 2.1, 1.2, 0xa9aeb0);
    // Two benches and a row of dark bicycle lockers under a slatted roof.
    for t in [12., 14.4] {
        let h = street(s, t, -79.);
        mass(s, Mat::PAINT, t, -79., h + 0.45, 0.45, 0.06, 1.7, 0x3a2c22);
        mass(s, Mat::PAINT, t, -78.76, h + 0.72, 0.05, 0.4, 1.7, 0x3a2c22);
        for o in [-0.7, 0.7] {
            mass(s, Mat::PAINT, t + o, -79., h + 0.22, 0.42, 0.44, 0.06, 0x26282a);
        }
    }
    let l = street(s, 11., -86.);
    mass(s, Mat::BASE, 11., -86., l + 1.12, 9., 2.24, 1.9, 0x4a4f57);
    for i in js::range_to(0., 9.) {
        mass(s, Mat::PAINT, 11., -90.5 + i, l + 1.12, 0.03, 2.24, 1.93, 0x33373d);
    }
    mass(s, Mat::PAINT, 11., -86., l + 1.12, 9.02, 0.03, 1.93, 0x33373d);
    mass(s, Mat::BASE, 11.4, -86., l + 2.62, 9.8, 0.08, 3.3, 0xb98a66);
}
