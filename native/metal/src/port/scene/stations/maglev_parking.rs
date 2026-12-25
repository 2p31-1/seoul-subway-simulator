//! src/scene/stations/maglev-parking.ts
use super::arex_hall_parts::{ground, mass, spot};
use super::arex_parts::{Shed, across, along};
use crate::scene::season::turf;
use crate::canvas::{canvas_map, css};
use crate::js;
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::*;
use std::sync::Arc;

// The long-term car parks of Terminal 1 lie on both sides of the guideway
// before and after stop 102 (OSM 233543912, 279346989, 279346991/2). The
// mapped aisles run along the track every 17.5 m. The parked cars, lamps
// and colours are estimates from the photos at kric.go.kr.
const BAY: f64 = 2.5;
const CARS: f64 = 8.;
const PAINTS: [&str; 8] = ["#e9eaea", "#2b2d31", "#c9ccd0", "#f1f1ee", "#6d7278", "#3d434c", "#dcdddb", "#7d2a2c"];
const SHADES: [u32; 8] = [0xe9eaea, 0x2b2d31, 0xc9ccd0, 0xf1f1ee, 0x6d7278, 0x3d434c, 0xdcdddb, 0x7d2a2c];
const LONG: f64 = 6.6;
const TOPS: Mat = mat("parked cars");
const SIDES: Mat = mat("parked sides");
const GRASS: u32 = 0x7c8262;

fn finishes(s: &Shed) {
    let kit = &s.b.kit;
    if kit.has(SIDES) {
        return;
    }
    // Eight cars seen from above, nose to tail across the strip.
    let top = canvas_map(512., 512., |p, w, h| {
        p.clear_rect(0., 0., w, h);
        let m = w / (BAY * CARS);
        for (i, paint) in PAINTS.into_iter().enumerate() {
            let v = h - (i as f64 + 0.5) * BAY * m;
            let half = 0.92 * m;
            let band = |a: f64, b: f64, color: &str, inset: f64| {
                p.set_fill_style(css(color));
                p.fill_rect(a * m, v - half + inset * m, (b - a) * m, 2. * half - 2. * inset * m);
            };
            band(0., LONG, paint, 0.);
            for (a, b) in [(2.05, 2.75), (4.55, 5.2)] {
                band(a, b, "#20262b", 0.13);
            }
            for a in [0., LONG - 0.55] {
                band(a, a + 0.55, "#2a2c2e", 0.05);
                band(a + 0.1, a + 0.42, paint, 0.32);
            }
        }
    });
    let side = canvas_map(256., 256., |p, w, h| {
        p.clear_rect(0., 0., w, h);
        let m = w / 4.6;
        let y = |v: f64| h - v * m;
        let shape = |color: &str, points: &[[f64; 2]]| {
            p.set_fill_style(css(color));
            p.begin_path();
            for (i, &[u, v]) in points.iter().enumerate() {
                if i == 0 { p.move_to(u * m, y(v)) } else { p.line_to(u * m, y(v)) }
            }
            p.close_path();
            p.fill();
        };
        let body = [[0., 0.28], [0., 0.82], [0.95, 0.95], [1.6, 1.44], [3.35, 1.44], [4.1, 0.98], [4.6, 0.9], [4.6, 0.28]];
        shape("#ffffff", &body);
        shape("#262c31", &[[1.2, 0.95], [1.7, 1.36], [3.25, 1.36], [3.85, 0.97]]);
        p.set_fill_style(css("#1b1c1e"));
        for u in [0.85, 3.72] {
            p.begin_path();
            p.arc(u * m, y(0.33), 0.33 * m, 0., 2. * PI);
            p.fill();
        }
    });
    for (key, map) in [("parked cars", top), ("parked sides", side)] {
        let map = Some(Arc::new(map.repeating()));
        kit.set(key, Material { map, alpha_test: 0.5, roughness: 0.35, metalness: 0.15, ..Material::standard() });
    }
}

pub fn maglev_parking(s: &Shed) {
    let b = s.b;
    let rng = random(1605.);
    finishes(s);
    for (from, to) in [(-226., -66.), (-15., 92.)] {
        for k in [-1., 1.] {
            let (p, q) = (along(s, from), along(s, to));
            let (a, z) = (js::min(p, q), js::max(p, q));
            let near = if k < 0. { -27. } else { 29. };
            let far = k * 200.;
            // The mapped lots are level. Lift each one clear of the 32 m terrain
            // mesh and close its rim down to the ground.
            let mut level = f64::NEG_INFINITY;
            for i in js::range_to(0., 6.) {
                for j in js::range_to(0., 10.) {
                    level = js::max(level, ground(s, from - 4. + (to - from + 8.) * i / 6., near + (far - near) * j / 10.));
                }
            }
            level += 0.06;
            let strip = |q: f64, u: f64, y: f64, color: u32| {
                let (p, q) = (across(s, q), across(s, u));
                b.sweep(Mat::CEMENT, a - 4., z + 4., &[P(js::min(p, q), y), P(js::max(p, q), y)], color, 4., 24.);
            };
            strip(near, far, level, 0x56595c);
            for q in [near, far] {
                // A grassed bank, one and a half across to one down.
                let out = if q == near { -k } else { k } * 4.8;
                b.sweep(turf(b, Mat::CEMENT), a - 4., z + 4., &[P(across(s, q + out), level - 3.2), P(across(s, q), level)], GRASS, 3., 8.);
            }
            for t in [from - 4., to + 4.] {
                let p = |q: f64, y: f64| spot(s, [t, q, y]);
                let foot = |q: f64| spot(s, [t + if t < from { -4.8 } else { 4.8 }, q, level - 3.2]);
                b.quad(turf(b, Mat::CEMENT), foot(near - k * 4.8), foot(far + k * 4.8), p(far, level), p(near, level), GRASS, 3.);
            }
            // Planted kerb along the guideway side.
            strip(near, near + k * 1.6, level + 0.12, 0x6f7a52);
            for i in js::range(0., 9.) {
                let aisle = k * (49.5 + 17.5 * i);
                for o in [-1., 1.] {
                    let middle = aisle + o * 5.7;
                    if js::abs(middle) > 232. {
                        continue;
                    }
                    // The strip follows bonnet, screen, roof and boot.
                    let origin = js::floor(rng.next() * CARS) * BAY;
                    let profile =
                        [[-2.3, 0.3], [-2.28, 0.85], [-1.35, 0.98], [-0.7, 1.45], [1.05, 1.45], [1.8, 0.98], [2.28, 0.9], [2.3, 0.3]];
                    let line = profile.map(|[u, y]| P(across(s, middle + u), level + y));
                    b.sweep_with(TOPS, a, z, &line, WHITE, BAY * CARS, 24., Sweep { uv_origin: origin, ..Sweep::default() });
                    // One flank per car. The strip itself is hollow.
                    let (start, end) = (js::ceil((a - origin) / BAY), js::floor((z - origin) / BAY));
                    for n in js::range(start, end) {
                        let d = origin + (n + 0.5) * BAY - 0.92;
                        let t = (d - s.st.d) * b.course.dir;
                        let color = SHADES[(n as i64).rem_euclid(CARS as i64) as usize];
                        let p = |q: f64, y: f64| spot(s, [t, middle + q, level + y]);
                        b.quad(SIDES, p(-2.3, 0.), p(2.3, 0.), p(2.3, 1.5), p(-2.3, 1.5), color, 4.6);
                    }
                }
                if i % 2. != 0. {
                    continue;
                }
                for t in js::upto(from + 18., to, 42.) {
                    mass(s, Mat::PAINT, t, aisle + k * 8.75, level + 4.5, 0.14, 9., 0.14, 0xb9bdc0);
                    mass(s, Mat::PAINT, t, aisle + k * 8.75, level + 9., 2.6, 0.1, 0.3, 0xb9bdc0);
                }
            }
        }
    }
}
