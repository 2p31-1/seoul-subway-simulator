//! src/scene/dobong.ts
use super::platform_details::platform_details;
use super::station_survey::station_survey;
use super::catenary::{support, supports};
use super::geometry::*;
use super::open_station::Apron;
use super::signs::Signs;
use crate::course::Platform;
use crate::js;
use crate::material::Mat;

const CREAM: u32 = 0xd8d7ce;
const STEEL: u32 = 0x828a8f;
const GREEN: u32 = 0x576923;
const GLASS: u32 = 0x466066;
// Existing station and yard, before the October 2026 move to a temporary
// platform. OSM 382002933, 455955630, 1021365193 and 1021365196.
// Fixed building axes keep the long workshop straight even though the
// running line bends away. Heights and doors from 75HL-jZ6Hvk, 02:44–03:09.
fn workshops(b: &Batch, ground: f64) {
    let shed = |x: f64, z: f64, angle: f64, length: f64, width: f64, h: f64, bays: f64| {
        let dx = -js::sin(angle);
        let dz = -js::cos(angle);
        let part = |key: Mat, t: f64, u: f64, y: f64, l: f64, w: f64, height: f64, color: u32| {
            b.block(key, x + dx * t - dz * u, ground + y, z + dz * t + dx * u, w, height, l, color, angle)
        };
        part(Mat::CEMENT, 0., 0., h / 2. - 1., length, width, h + 2., CREAM);
        let pitch = width / bays;
        for i in js::range(0., bays) {
            let u = (i + 0.5) * pitch - width / 2.;
            part(Mat::BASE, 0., u, h + 0.13, length + 1.1, pitch, 0.36, 0x929990);
            part(Mat::PAINT, 0., u, h + 0.43, length * 0.77, pitch * 0.29, 0.23, 0xc4c8c1);
            for k in [-1., 1.] {
                let t = k * (length / 2. + 0.08);
                let w = js::min(5.5, pitch * 0.78);
                part(Mat::BASE, t, u, 2.91, 0.21, w, 5.82, 0x333c3c);
                for level in [1.3, 3., 4.7] {
                    part(Mat::STEEL, t + k * 0.13, u, level, 0.07, w - 0.16, 0.074, STEEL);
                }
                part(Mat::GLASS, t, u, h - 1.32, 0.29, pitch - 0.81, 1.32, 0x688683);
                part(Mat::PAINT, t, u, h - 0.43, 0.41, pitch, 0.42, 0x5b8984);
                part(Mat::BASE, t, u - pitch / 2., h / 2., 0.44, 0.28, h, 0xe6e6da);
            }
        }
        for k in [-1., 1.] {
            let u = k * (width / 2. + 0.1);
            part(Mat::PAINT, 0., u, h - 0.43, length, 0.34, 0.44, 0x5b8984);
            part(Mat::STEEL, 0., u, h - 1.94, length, 0.22, 1.87, GLASS);
            for t in js::upto(1. - length / 2., length / 2., 4.6) {
                part(Mat::BASE, t, u, h / 2., 0.21, 0.34, h, CREAM);
            }
        }
    };
    // OSM's existing service tracks are rendered by the adjacent-rail layer.
    // The main maintenance shop has a narrow extension at its northwest end.
    shed(6447.7, -14823.6, 2.783, 181., 109., 10.6, 12.);
    shed(6510.4, -14966.8, 2.783, 130., 18.6, 8.1, 3.);
    shed(6563., -14892., 2.804, 29., 18., 7.46, 3.);
    shed(6583., -15055., 2.789, 59., 26., 7.95, 4.);
}
pub fn jangam_station(b: &Batch, st: &Platform, apron: &Apron, labels: &Signs, f: f64) {
    let survey = station_survey(&b.course.line.code, &st.stop.code);
    let c = &*b.course;
    let s = c.dir;
    let a = st.d - st.half;
    let z = st.d + st.half;
    let at = |t: f64| st.d + t * s;
    let back = if s > 0. { apron.right } else { apron.left };
    let mid = (apron.left + apron.right) / 2.;
    let ground = c.surface_level(st.d) - c.frame(st.d).y;
    workshops(b, c.surface_level(st.d));
    // The single side platform faces the depot across the one running road.
    // Leave the back of the platform open at the entrance passage.
    let end = if s > 0. { back + 0.27 } else { 2.55 };
    let start = if s > 0. { -2.55 } else { back - 0.27 };
    b.sweep(Mat::CEMENT, a, z, &[P(start, ground - 0.17), P(start, -0.42), P(end, -0.42), P(end, ground - 0.17)], 0x94958e, 2., 3.2);
    let bay_width = if survey.tile.is_some() { 7.64 } else { 0. };
    for [l, r] in [[-st.half, -26.8], [-20.4 + bay_width, st.half]] {
        let u = js::min(at(l), at(r));
        let v = js::max(at(l), at(r));
        for y in [0.24, 0.7, 1.2] {
            b.sweep(Mat::STEEL, u, v, &[P(back, f + y), P(back, f + y + 0.05), P(back - s * 0.048, f + y + 0.05)], STEEL, 1., 3.2);
        }
        for t in js::through(l, r, 1.83) {
            b.box_(Mat::BASE, at(t), back, f + 0.61, 0.063, 1.22, 0.062, STEEL);
        }
    }
    for t in [-st.half, st.half] {
        b.box_(Mat::CEMENT, at(t), mid, (f - 0.4) / 2., apron.right - apron.left, f + 0.4, 0.16, 0xb4b2a8);
        for j in js::range_to(-2., 2.) {
            b.pole(Mat::STEEL, at(t), mid + j * 0.69, f + 0.61, 0.043, 1.22, STEEL);
        }
        for y in [0.24, 0.7, 1.2] {
            b.box_(Mat::STEEL, at(t), mid, f + y, 3.1, 0.055, 0.055, STEEL);
        }
    }
    let near = s * 1.06;
    let outer = back + s * 0.48;
    b.sweep(Mat::BASE, a, z, &[P(near, 4.78), P(near, 4.93), P(outer, 4.68), P(outer, 4.53)], 0xbdc2be, 1., 3.2);
    b.sweep(Mat::BASE, a, z, &[P(outer, 4.53), P(near, 4.78)], survey.ceiling.unwrap_or(0xbdc2be), 1., 3.2);
    for x in [near, outer] {
        b.sweep(Mat::PAINT, a, z, &[P(x, 4.55), P(x, 4.91), P(x + 0.06, 4.91)], STEEL, 1., 3.2);
    }
    for j in js::range_to(-10., 10.) {
        let d = at(j * 8.17);
        let x = back + s * if j == -2. && bay_width > 0. { 0.09 } else { -0.21 };
        if j != -3. {
            b.box_(Mat::BASE, d, x, (4.6 + f) / 2., 0.164, 4.6 - f, 0.17, CREAM);
            b.rod(Mat::STEEL, b.coord(d, x, 3.61), b.coord(d, mid, 4.51), 0.085, survey.beam.unwrap_or(STEEL), 0.09);
        }
        b.box_(Mat::BASE, d, mid, 4.53, 4.15, 0.174, 0.138, survey.beam.unwrap_or(STEEL));
        for k in [-1., 1.] {
            b.box_(Mat::LAMP, d + k * 1.95, mid, 4.42, 0.13, 0.062, 3.68, 0xe3f3ff);
        }
        if j % 4. == 0. {
            for k in [-1., 1.] {
                b.box_(Mat::STEEL, d, mid + k * 0.83, 4.26, 0.045, 0.44, 0.045, STEEL);
            }
            b.box_(Mat::RUBBER, d, mid, 3.78, 2.41, 0.57, 0.14, 0x1b2226);
            b.face(labels.platform, d - 0.075, mid, 3.78, 2.32, 0.51, 0., WHITE, 0.);
            b.face(labels.platform, d + 0.075, mid, 3.78, 2.32, 0.51, js::PI, WHITE, 0.);
        }
    }
    if let Some(tile) = survey.tile {
        let seat = platform_details(&c.line.code, &st.stop.code, 1.).bench.unwrap_or(0xb4552a);
        let bay = at(-20.4 + bay_width / 2.);
        b.box_(Mat::TILE, bay, back + s * 0.09, f + 1.66, 0.18, 3.32, bay_width, tile);
        for k in [-1., 1.] {
            let d = bay + k * 1.44;
            b.box_(Mat::PAINT, d, back - s * 0.25, f + 0.45, 0.476, 0.069, 2.74, seat);
            b.box_(Mat::PAINT, d, back - s * 0.039, f + 0.83, 0.078, 0.16, 2.74, seat);
            for end in [-1., 1.] {
                b.box_(Mat::STEEL, d + end * 1.07, back - s * 0.2, f + 0.218, 0.268, 0.436, 0.055, STEEL);
            }
        }
        b.face(labels.name_for(false), bay, back - s * 0.006, f + 1.84, 4.42, 0.83, -s * js::PI / 2., WHITE, 0.);
    }
    let hall = at(-23.6);
    let x = s * 36.5;
    b.box_(Mat::CEMENT, hall, x, (ground + 5.28) / 2., 14.8, 5.28 - ground, 27.8, CREAM);
    b.box_(Mat::BASE, hall, x, 5.48, 15.87, 0.41, 28.91, 0x818886);
    b.box_(Mat::PAINT, hall, x, 4.84, 15.24, 0.48, 28.2, GREEN);
    for k in [-1., 1.] {
        let edge = x + k * 7.43;
        b.box_(Mat::STEEL, hall, edge, 2.39, 0.11, 3.49, 26.8, GLASS);
        for j in js::range_to(-8., 8.) {
            b.box_(Mat::BASE, hall + j * 1.6, edge, 2.38, 0.16, 3.52, 0.091, CREAM);
        }
        b.face(labels.exterior, hall, edge + k * 0.25, 4.83, 5.36, 0.59, k * js::PI / 2., WHITE, 0.);
    }
    let reach = js::abs(x - back) - 7.4;
    let walk = back + s * reach / 2.;
    b.box_(Mat::CEMENT, hall, walk, (f + ground) / 2., reach, f - ground, 6.35, 0xb3b2a6);
    b.box_(Mat::BASE, hall, walk, 4.53, reach, 0.18, 6.46, 0x949e9d);
    for k in [-1., 1.] {
        b.box_(Mat::GLASS, hall + k * 3.11, walk, 2.81, reach, 3.28, 0.093, 0x84a5a4);
        b.box_(Mat::PAINT, hall + k * 3.22, walk, 4.46, reach, 0.29, 0.12, GREEN);
        b.box_(Mat::BASE, hall + k * 3.11, walk, 2.19, reach, 0.12, 0.16, CREAM);
        for j in js::range_to(0., 11.) {
            b.box_(Mat::STEEL, hall + k * 3.11, back + s * j * reach / 11., 2.81, 0.067, 3.35, 0.13, STEEL);
        }
    }
    supports(a, z, |d, _| support(b, d, &[0.], start, end));
}
// OSM 201236014, 1011394714/5. A single steel shed follows both
// curved platforms. The transfer passage leads west to Line 1.
pub fn dobongsan_station(b: &Batch, st: &Platform, lo: f64, hi: f64, labels: &Signs) {
    let c = &*b.course;
    let a = st.d - st.half;
    let z = st.d + st.half;
    let mid = (lo + hi) / 2.;
    let span = hi - lo + 1.6;
    let parts = 16.;
    let xs = |i: f64| mid + span * (i / parts - 0.5);
    let ys = |i: f64| 6.54 + 1.94 * (1. - js::pow((i / parts * 2. - 1.), 2.));
    for i in js::range(0., parts) {
        let x = xs(i);
        let q = xs(i + 1.);
        let y = ys(i);
        let h = ys(i + 1.);
        b.sweep(if i == 7. || i == 8. { Mat::GLASS } else { Mat::BASE }, a, z, &[P(x, y), P(q, h)], 0xbac5be, 1., 3.2);
        b.sweep(Mat::STEEL, a, z, &[P(x, y), P(x, y - 0.143), P(x + 0.075, y - 0.143)], STEEL, 1., 3.2);
        // Fold the fascia around both portals, between the end truss chords.
        let angle = js::atan2(h - y, q - x);
        let length = js::hypot(&[q - x, h - y]);
        for d in [a - 0.1, z + 0.1] {
            b.box_r(Mat::PAINT, d, (x + q) / 2., (y + h) / 2. - 0.22, length + 0.02, 0.37, 0.13, GREEN, 0., 0., angle);
            b.box_r(Mat::BASE, d, (x + q) / 2., (y + h) / 2. - 0.03, length + 0.01, 0.085, 0.16, CREAM, 0., 0., angle);
        }
        for j in js::range_to(0., 20.) {
            let d = a + j * (z - a) / 20.;
            for v in [0., -0.44] {
                b.rod(Mat::BASE, b.coord(d, x, y + v), b.coord(d, q, h + v), 0.065, STEEL, 0.083);
            }
            b.rod(Mat::STEEL, b.coord(d, x, y), b.coord(d, q, h - 0.44), 0.033, STEEL, 0.);
        }
    }
    for k in [-1., 1.] {
        let x = if k > 0. { hi } else { lo };
        b.sweep(Mat::BASE, a, z, &[P(x, 0.13), P(x, 2.19)], 0xb3b2a8, 1., 3.2);
        b.sweep(Mat::GLASS, a, z, &[P(x, 2.19), P(x, 6.54)], 0x80a29e, 1., 3.2);
        b.sweep(Mat::BASE, a, z, &[P(x - k * 0.1, 2.12), P(x - k * 0.1, 2.24), P(x + k * 0.1, 2.24)], CREAM, 1., 3.2);
        b.sweep(Mat::PAINT, a, z, &[P(x - k * 0.11, 4.25), P(x - k * 0.11, 4.58)], GREEN, 1., 3.2);
        b.sweep(Mat::STEEL, a, z, &[P(x, 6.15), P(x, 6.85), P(x + k * 0.85, 6.56)], STEEL, 1., 3.2);
        for j in js::range_to(0., 40.) {
            let d = a + j * (z - a) / 40.;
            b.box_(Mat::BASE, d, x, 3.11, 0.26, 7.03, if j % 2. != 0. { 0.097 } else { 0.39 }, CREAM);
            if (j % 2.) == 0. {
                b.rod(Mat::STEEL, b.coord(d, x, 4.75), b.coord(d, x - k * 1.66, 6.46), 0.132, STEEL, 0.18);
            }
        }
        b.face(labels.exterior, st.d, x + k * 0.18, 4.43, 6.23, 0.78, k * js::PI / 2., WHITE, 0.);
    }
    let passage = st.d + c.dir * 17.;
    let west = if c.dir > 0. { lo } else { hi };
    let ground = c.surface_level(passage) - c.frame(passage).y;
    b.box_(Mat::CEMENT, passage, west - c.dir * 5.8, (ground - 0.64) / 2., 12.2, -0.64 - ground, 6.74, 0xb5b6ac);
    b.box_(Mat::PAINT, passage, west - c.dir * 5.8, -0.54, 12.45, 0.22, 7.2, 0x758983);
    for k in [-1., 1.] {
        b.box_(Mat::STEEL, passage + k * 3.39, west - c.dir * 5.8, -2.19, 11.64, 1.77, 0.18, GLASS);
    }
    for side in [-1., 1.] {
        for i in js::range(0., 10.) {
            let d = a + 8.5 + 17. * i;
            b.pole(Mat::CEMENT, d, mid + side * span * 0.29, (ground - 1.3) / 2., 0.51, -1.3 - ground, 0xacaba0);
        }
    }
}
