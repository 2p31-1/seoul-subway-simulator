//! Yanghwa Park footbridge, see src/scene/dangsan-walk.ts and docs/seoul-dangsan.md.
use super::{AWNING, Batch, Land, Mat, js, pavement};
use crate::geom::{Euler, Matrix4, Order, Quaternion, v3};

pub(super) fn dangsan_walk(b: &Batch, land: &dyn Land, rail: f64) {
    let point = |t: f64, s: f64, y: f64| v3(-6656. + 0.531 * t + 0.847 * s, y, 3456. - 0.847 * t + 0.531 * s);
    let (angle, slope) = (-js::atan2(0.531, 0.847), 0.03);
    let turn = angle - js::atan(slope);
    let axis = |t: f64| 11.77 + slope * (t - 78.6);
    let slab = |key: Mat, yaw, t, s, y, w, h, l, tone: u32| {
        let p = point(t, s, y);
        b.block(key, p.x, y, p.z, w, h, l, tone, yaw);
    };
    let panel = |t, s, y, w, h, l, tone| slab(Mat::BASE, angle, t, s, y, w, h, l, tone);
    let hall = rail - 4.804;
    let (concrete, metal, wood, steel) = (0xc8c8bf, 0xa9b2b6, 0x64473a, 0x50616c);
    let (start, crest, end, rise) = (78.56, 190., 268.8, 8.3);
    let floor = hall + rise;
    let height = |t: f64| hall + rise * js::min(1., (t - start) / (crest - start));
    let (mid, flat, run) = ((start + crest) / 2., (crest + end) / 2., (crest - start) * js::hypot(&[1., slope]));
    let pitch = *Quaternion::default().set_from_euler(Euler::ordered(js::atan2(rise, run), turn, 0., Order::YXZ));
    let strip = |key: Mat, s, h, w, r, tone: u32| {
        let p = point(mid, axis(mid) + s, height(mid) + h);
        let size = v3(w, r, js::hypot(&[run, rise]) + 0.11);
        let m = *Matrix4::new().compose(p, pitch, size);
        b.add(&AWNING, key, &m, tone);
        slab(key, turn, flat, axis(flat) + s, floor + h, w, r, (end - crest) * js::hypot(&[1., slope]) + 0.095, tone);
    };
    strip(Mat::CEMENT, 0., -0.28, 3.27, 0.44, concrete);
    strip(Mat::BASE, 0., -0.051, 3.1, 0.102, wood);
    strip(Mat::BASE, 0., -0.61, 2.18, 0.28, 0x899799);
    strip(Mat::BASE, -1.53, 1.35, 0.12, 2.7, 0xb4c2c3);
    strip(Mat::BASE, -1.45, 1.34, 0.036, 0.044, metal);
    strip(Mat::BASE, -1.36, 1.01, 0.078, 0.072, 0x8a483d);
    strip(Mat::BASE, -0.56, 2.76, 2.12, 0.15, 0x8e989b);
    strip(Mat::BASE, 1.52, 0.086, 0.155, 0.172, concrete);
    for i in 0..6 {
        strip(Mat::STEEL, 1.52, 0.27 + i as f64 * 0.151, 0.035, 0.036, metal);
    }
    strip(Mat::BASE, 1.52, 1.193, 0.108, 0.081, wood);
    for i in 0..=96 {
        let t = start + (end - start) * i as f64 / 96.;
        let floor = height(t);
        let s = axis(t);
        slab(Mat::BASE, turn, t, s - 1.45, floor + 1.34, 0.048, 2.68, 0.042, metal);
        slab(Mat::STEEL, turn, t, s + 1.52, floor + 0.593, 0.094, 1.18, 0.092, metal);
        if i % 6 != 0 {
            continue;
        }
        slab(Mat::BASE, turn, t, s + 1.52, floor + 1.39, 0.18, 2.78, 0.17, steel);
        slab(Mat::BASE, turn, t, s, floor + 2.75, 3.06, 0.17, 0.16, steel);
        slab(Mat::LAMP, turn, t, s - 0.39, floor + 2.65, 1.26, 0.054, 0.146, 0xfff7db);
    }
    for t in [99., 155., 185., 229., 259.] {
        let s = axis(t);
        let p = point(t, s, 0.);
        if b.on_street(p.x, p.z, 1.) {
            continue;
        }
        let (base, top) = (pavement(land, p.x, p.z) - 0.42, height(t) - 0.64);
        if top <= base {
            continue;
        }
        slab(Mat::CEMENT, turn, t, s, (top + base) / 2., 1.18, top - base, 1.32, concrete);
        slab(Mat::BASE, turn, t, s, top - 0.19, 3.08, 0.55, 1.57, metal);
    }

    // Round lift shaft and exposed switchback stairs at the park landing.
    let p = point(269.95, 21.3, 0.);
    let base = js::min(floor - 4., pavement(land, p.x, p.z) + 0.11);
    let shaft = |low, high, r, tone: u32| {
        b.rod(Mat::CEMENT, point(273., 17.6, low), point(273., 17.6, high), r, tone, 0.);
    };
    shaft(base - 1., floor + 3.5, 1.89, concrete);
    for y in [base, floor - 0.32, floor + 3.5] {
        shaft(y, y + 0.21, 2., metal);
    }
    slab(Mat::STEEL, angle, 273., 19.43, (floor + 3. + base) / 2., 0.16, floor + 3. - base, 1.38, 0x467486);
    for y in [base, floor] {
        panel(271.16, 17.6, y + 1.18, 1.56, 2.36, 0.21, steel);
        for j in [-1., 1.] {
            slab(Mat::STEEL, angle, 271.04, 17.6 + j * 0.337, y + 1.09, 0.665, 2.18, 0.07, metal);
        }
    }
    panel(269.95, 19.52, floor - 0.175, 7.66, 0.35, 2.42, concrete);
    panel(269.95, 19.52, floor - 0.029, 7.54, 0.066, 2.42, wood);
    for s in [15.79, 23.24] {
        for t in [268.82, 271.08] {
            panel(t, s, floor + 0.58, 0.092, 1.16, 0.092, metal);
        }
        for h in [0.24, 0.46, 0.68, 0.9, 1.12] {
            panel(269.95, s, floor + h, 0.062, 0.062, 2.31, metal);
        }
    }
    for s in [18.91, 21.08, 23.24] {
        panel(271.08, s, floor + 0.58, 0.092, 1.16, 0.092, metal);
    }
    for h in [0.24, 0.46, 0.68, 0.9, 1.12] {
        panel(271.08, 21.08, floor + h, 4.33, 0.062, 0.062, metal);
    }
    panel(265.98, 21.34, (base + floor) / 2., 0.18, floor - base + 0.9, 6.82, concrete);
    let flights = 2.max(2 * js::round((floor - base) / 5.2) as usize);
    let drop = (floor - base) / flights as f64;
    for k in 0..flights {
        let sign = if k % 2 == 1 { 1. } else { -1. };
        let (s, t, y) = (21.34 + sign * 1.035, 266. - sign * 2.8, floor - k as f64 * drop);
        let count = (drop / 0.17).ceil();
        let step = 5.6 / count;
        for j in 0..count as usize {
            let (u, h) = (t + sign * (j as f64 + 0.5) * step, y - drop * (j as f64 + 1.) / count);
            panel(u, s, h - 0.132, 1.92, 0.264, step + 0.002, wood);
            slab(Mat::PAINT, angle, u + sign * (step / 2. - 0.026), s, h + 0.006, 1.87, 0.012, 0.047, 0xe8bf58);
        }
        for h in [-0.39, 0.3, 0.53, 0.76, 1.02] {
            let (u, r, tone, w) = if h < 0. { (s, 0.18, concrete, 1.93) } else { (s + sign * 0.947, 0.034, metal, 0.) };
            b.rod(Mat::BASE, point(t, u, y + h), point(t + sign * 5.6, u, y + h - drop), r, tone, w);
        }
        for j in 0..=4 {
            panel(t + sign * 1.4 * j as f64, s + sign * 0.947, y + 0.414 - drop * j as f64 / 4., 0.08, 1.24, 0.08, metal);
        }
        let a = t + sign * 6.75;
        panel(a, 21.34, y - drop - 0.183, 4.12, 0.366, 2.34, concrete);
        if k + 1 == flights {
            continue;
        }
        panel(a, 21.34, y - drop + 0.01, 4.05, 0.046, 2.3, wood);
        for j in [-1., 0., 1.] {
            panel(a + sign * 1.12, 21.34 + j * 2., y - drop + 0.51, 0.084, 1.02, 0.084, metal);
        }
        for h in [0.3, 0.53, 0.76, 1.02] {
            panel(a + sign * 1.12, 21.34, y - drop + h, 4.1, 0.055, 0.055, metal);
            for j in [-1., 1.] {
                panel(a, 21.34 + j * 2., y - drop + h, 0.055, 0.055, 2.28, metal);
            }
        }
    }
    // Two bus bays west of the viaduct, OSM stops 12152641215 and 12152641216.
    for (t, s) in [(152.8, -15.3), (167.8, -18.7)] {
        let offset = |u: f64, v: f64| point(t + u + 0.227 * v, s - 0.227 * u + v, 0.);
        let centre = offset(0., 0.);
        let level = pavement(land, centre.x, centre.z) + 0.19;
        let part = |key, u, v, y, w, h, l, tone: u32| {
            let a = offset(u, v);
            b.block(key, a.x, level + y, a.z, w, h, l, tone, angle + js::atan(0.227));
        };
        for i in -2..=2 {
            let u = i as f64 * 2.55;
            let a = offset(u, 0.);
            let depth = js::max(0.34, level - pavement(land, a.x, a.z) + 0.48);
            part(Mat::BASE, u, 0., -depth / 2., 3.45, depth, 2.63, concrete);
        }
        part(Mat::PAINT, 0., -0.98, 0.015, 0.285, 0.03, 13.05, 0xeab74c);
        part(Mat::BASE, 0., 0., 3.23, 3.89, 0.15, 13.32, steel);
        part(Mat::BASE, 0., -1.89, 3.24, 0.18, 0.23, 13.35, 0xd5d6ce);
        for u in [-6.22, -3.11, 0., 3.11, 6.22] {
            for v in [-1.51, 1.51] {
                part(Mat::STEEL, u, v, 1.61, 0.123, 3.22, 0.123, steel);
            }
            part(Mat::BASE, u, 0., 3.09, 3.7, 0.173, 0.169, metal);
            part(Mat::LAMP, u, 0., 2.97, 1.81, 0.063, 0.098, 0xfff4dd);
        }
        for u in [-4.66, -1.55, 1.55, 4.66] {
            part(Mat::GLASS, u, 1.49, 1.58, 0.067, 2.78, 3.06, 0x879997);
            part(Mat::BASE, u, 1.16, 0.51, 0.48, 0.098, 2.8, wood);
            for j in [-1., 1.] {
                part(Mat::BASE, u + j * 1.07, 1.16, 0.25, 0.38, 0.5, 0.089, metal);
            }
        }
        part(Mat::BASE, 0., -1.48, 2.62, 0.129, 0.57, 2.65, 0x263338);
        part(Mat::LAMP, 0., -1.56, 2.62, 0.036, 0.13, 1.26, 0xe8df8a);
    }
}
