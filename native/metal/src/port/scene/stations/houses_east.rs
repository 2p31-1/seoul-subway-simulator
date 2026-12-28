//! src/scene/stations/houses-east.ts
use super::house_parts::*;
use super::pole_sign::pole_print;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::signs::Signs;

// Stations at the eastern ends of the Gyeongui-Jungang and Gyeongchun Lines,
// read from the photographs in docs/seoul-station-survey.md. Depths are
// estimates: only the fronts and the track side are pictured.
/// Yongmun: a stone gate under a wide tiled roof, with stepped wings.
/// The square is north of the tracks: `u` grows to the left of someone who stands there,
/// and has the pylon and the lit window on the left (19035).
pub fn yongmun(s: &Site, labels: &Signs) {
    let stone = 0xd3c3ba;
    let front = 8.;
    let eave = 15.4;
    let soffit = [0xd9dad6, 0xecece8];
    s.box_(Mat::BASE, 0., 0., 3.5, 26., 16., 8.6, stone);
    s.box_(Mat::BASE, 0., front + 0.5, 3.2, 10.4, 1.2, 8.4, 0xcbbab1);
    for i in js::range(0., 10.) {
        // Voussoirs of the blind arch over the doors.
        let p = |k: f64, r: f64| [-r * js::cos(PI * k / 10.), front + 1.13, 2.2 + r * js::sin(PI * k / 10.)];
        s.quad(if i % 2. != 0. { 0xb9a79d } else { 0xc2b0a6 }, &[p(i, 3.3), p(i + 1., 3.3), p(i + 1., 3.75), p(i, 3.75)]);
    }
    for o in [-1., 1.] {
        s.box_(Mat::BASE, o * 3.52, front + 1.1, 0.8, 0.45, 0.1, 2.8, 0xbeaca2);
    }
    s.box_(Mat::RUBBER, -1.3, front + 1.12, 1.1, 2., 0.06, 2.2, 0x26282b);
    s.box_(Mat::PAINT, 1.4, front + 1.12, 1.5, 1.7, 0.06, 1.1, 0x9fc0b4);
    joints(s, 0., front + 0.02, 26., -0.4, 7.4, 1.2);
    // Glass behind lattice screens above the stone.
    s.box_(Mat::BASE, 0., -0.3, 11.4, 24.6, 14., 7.4, 0xc8cccb);
    for o in [-1., 1.] {
        glazed(s, 0., o * 7.12 - 0.3, 24.2, 7.9, 9.2, 1.5, 0x6aa3a6);
        s.box_(Mat::PAINT, 0., o * 7.13 - 0.3, 12., 24.2, 0.1, 5.4, 0x55636a);
        for y in js::upto(9.5, 14.8, 0.55) {
            s.box_(Mat::BASE, 0., o * 7.2 - 0.3, y, 24.2, 0.08, 0.13, 0xd6d8d5);
        }
        for i in js::range_to(0., 30.) {
            s.box_(Mat::BASE, -12.1 + i * 24.2 / 30., o * 7.22 - 0.3, 12., 0.13, 0.08, 5.4, 0xd6d8d5);
        }
        for u in [-12.6, -5.6, 5.6, 12.6] {
            s.box_(
                Mat::BASE,
                u,
                o * 7.7 - 0.3,
                if u * u > 100. { 7.4 } else { 11. },
                0.75,
                0.75,
                if u * u > 100. { 16.4 } else { 8.8 },
                WHITE,
            );
        }
    }
    s.box_(Mat::BASE, 0., front - 0.35, 12.3, 8., 0.2, 2.2, 0xa9aeb0);
    tiled(s, 0., 0., 15.4, 10.6, eave, 18.4, Axis::U, 0xdcd9d0, soffit);
    for o in [-1., 1.] {
        // Each wing steps down away from the gate.
        s.box_(Mat::BASE, o * 17.4, -1., 3.2, 9., 12., 8., stone);
        s.box_(Mat::BASE, o * 16.6, -1., 8.6, 7.4, 11.4, 3.2, 0xc8cccb);
        glazed(s, o * 17., 5.1, 7.6, 7.2, 10., 1.3, 0x5d9aa0);
        tiled(s, o * 17., -1., 5.6, 7.6, 10.3, 12.6, Axis::U, 0xdcd9d0, soffit);
        s.box_(Mat::BASE, o * 25.4, -2., 2., 8., 9., 5.6, stone);
        glazed(s, o * 25.4, 2.6, 6.8, 2.6, 4.6, 1.3, 0x5d9aa0);
        tiled(s, o * 25.4, -2., 5.2, 6.2, 5., 7.2, Axis::U, 0xdcd9d0, soffit);
    }
    // Blue pylon beside the forecourt.
    s.box_(Mat::PAINT, 14.5, front + 5., 3.4, 1.5, 0.4, 7.6, 0x22509a);
    s.sign(pole_print(s.b, s.stop), 14.5, front + 5.21, 4., 1.42, 5.77);
    s.sign(labels.exterior, 0., front - 0.1, 12.3, 7.4, 1.48);
}
/// Jipyeong: a glazed stair hall under a falling parapet, and a brick wing.
pub fn jipyeong(site: &Site, labels: &Signs) {
    let s = &FromSquare(site);
    let front = 6.;
    let top = |u: f64| 10.6 - 0.13 * (u + 13.);
    // Trapezoid from u to w, following the parapet.
    let wall = |color: u32, u: f64, w: f64, lo: f64, v: f64, drop: f64| {
        s.quad(color, &[[u, v, lo], [w, v, lo], [w, v, top(w) - drop], [u, v, top(u) - drop]])
    };
    wall(0xdfddd4, -13., 10., -0.6, front, 0.);
    wall(0xdfddd4, -13., 10., -0.6, -front, 0.);
    s.quad(0xb9bab6, &[[-13., -front, top(-13.)], [10., -front, top(10.)], [10., front, top(10.)], [-13., front, top(-13.)]]);
    for u in [-13., 10.] {
        s.quad(0xe4e2da, &[[u, -front, -0.6], [u, front, -0.6], [u, front, top(u)], [u, -front, top(u)]]);
    }
    for v in [front + 0.05, -front - 0.05] {
        wall(0x6f7f83, -10.6, 9.4, 4.3, v, 0.7);
        for i in js::range_to(0., 16.) {
            let u = -10.6 + i * 20. / 16.;
            s.box_(Mat::STEEL, u, v, (4.3 + top(u) - 0.7) / 2., 0.07, 0.14, top(u) - 5., 0xb7bfbf);
        }
        for y in js::upto(5.4, 9.4, 1.05) {
            let w = js::min(9.4, (10.6 - 0.7 - y) / 0.13 - 13.);
            s.box_(Mat::STEEL, (w - 10.6) / 2., v, y, w + 10.6, 0.14, 0.06, 0xb7bfbf);
        }
    }
    // Open entrance in the end wall, under a gridded window.
    s.box_(Mat::PAINT, -13.04, -0.4, 2., 0.08, 7., 3.6, 0x5a4238);
    s.box_(Mat::PAINT, -13.05, -0.4, 6.2, 0.08, 7., 4., 0x7d8a8c);
    for i in js::range_to(0., 5.) {
        s.box_(Mat::STEEL, -13.1, -3.9 + 1.4 * i, 6.2, 0.1, 0.07, 4., 0xc3c9c8);
    }
    for i in js::range_to(0., 4.) {
        s.box_(Mat::STEEL, -13.1, -0.4, 4.2 + i, 0.1, 7., 0.07, 0xc3c9c8);
    }
    s.box_(Mat::PAINT, -13.2, -0.4, 4., 0.3, 7.6, 0.5, 0x2357a5);
    let brick = 0x8a6152;
    s.box_(Mat::BASE, 17., -0.2, 3.6, 14., 11.4, 8.4, brick);
    s.box_(Mat::BASE, 17., -0.2, 7.9, 14.3, 11.7, 0.25, 0xc9c6bd);
    for u in [12.6, 16.9, 21.4] {
        for v in [5.53, -5.93] {
            s.box_(Mat::BASE, u, v, 5.6, 1.7, 0.08, 1.7, 0xe5e2da);
            s.box_(Mat::PAINT, u, v + js::sign(v) * 0.03, 5.6, 1.2, 0.08, 1.2, 0x59686f);
        }
    }
    s.box_(Mat::BASE, 9., front + 1., 3., 26., 2.2, 0.16, 0xb9bcb9);
    s.box_(Mat::PAINT, 4., front + 0.04, 1.2, 1.1, 0.06, 2.3, 0xd9dbd8);
    site.sign(labels.exterior, 5.4, front + 0.32, 7.6, 6.4, 1.28);
}
/// Chuncheon: a bowed glass front of three storeys under a green gable. The
/// house stands east of the tracks, so u counts to the right of somebody on the
/// square. The gable, the name and the way in share one axis right of the middle
/// (24141, 24775, 25618, 26020, 27075); how far is read off the ends of the bow.
pub fn chuncheon(s: &Site, labels: &Signs) {
    let axis = 7.;
    let back = -8.;
    let half = 25.;
    let bulge = 8.5;
    let n = 20.;
    let bow = |k: f64, o: f64| {
        let t = 2. * k / n - 1.;
        [(half + o) * t, 1. + (bulge + o) * (1. - t * t)]
    };
    let band = |color: &dyn Fn(f64) -> u32, lo: f64, hi: f64, o: f64, q: f64| {
        for k in js::range(0., n) {
            let [u, v] = bow(k, o);
            let [w, x] = bow(k + 1., o);
            let [u2, v2] = bow(k, q);
            let [w2, x2] = bow(k + 1., q);
            s.quad(color(k), &[[u, v, lo], [w, x, lo], [w2, x2, hi], [u2, v2, hi]]);
        }
    };
    s.box_(Mat::BASE, 0., (back + 1.) / 2., 7.03, 2. * half, 1. - back, 15.26, PALE);
    // Ground floor, set back beneath the drum: shops behind glass, and an open
    // porch with the stairs up to the hall (24141, 26020). Right of the porch the
    // glass comes down to the ground in one sheet and turns the corner (25617).
    let [near, far] = [10., 15.];
    let open = |k: f64| k >= near && k < far;
    for k in js::range(0., n).filter(|&k| !open(k)) {
        let o = if k < near { -1.2 } else { 0. };
        let [u, v] = bow(k, o);
        let [w, x] = bow(k + 1., o);
        s.quad(if k % 2. != 0. { 0x7b9a9b } else { 0x86a5a5 }, &[[u, v, -0.6], [w, x, -0.6], [w, x, 3.6], [u, v, 3.6]]);
    }
    let [left, right] = [bow(near, -1.2), bow(far, -1.2)];
    for [u, v] in [left, [right[0], bow(far, 0.)[1]]] {
        s.box_(Mat::BASE, u, (1. + v) / 2., 1.5, 0.2, v - 1., 4.2, PALE);
    }
    // Its ceiling, and the lamps in it.
    let deep = js::min(left[1], right[1]);
    let [mid, wide] = [(left[0] + right[0]) / 2., right[0] - left[0]];
    s.box_(Mat::BASE, mid, (1. + deep) / 2., 3.68, wide, deep - 1., 0.16, 0xe4e5e1);
    for u in [mid - wide / 4., mid + wide / 4.] {
        s.box_(Mat::LAMP, u, 4.6, 3.58, 1.2, 0.3, 0.04, 0xfff4e0);
    }
    // Stairs rise to the right along the rear wall, an escalator in front.
    let foot = left[0] + 1.6;
    let run = right[0] - foot - 0.4;
    let steps = 20.;
    for i in js::range(0., steps) {
        let h = 0.18 * (i + 1.);
        s.box_(Mat::BASE, foot + run * (i + 0.5) / steps, 2.3, h / 2. - 0.3, run / steps, 2.2, h + 0.6, if i % 2. != 0. { 0x9b9a96 } else { 0xa9a8a3 });
    }
    let slope = |v: f64, up: f64| ([foot, v, up], [foot + run, v, 3.6 + up]);
    for (v, color) in [(1.3, 0xc3c8ca), (3.45, 0xc3c8ca)] {
        let (e, f) = slope(v, 0.95);
        s.rod(e, f, 0.045, color);
    }
    for v in [3.75, 4.85] {
        let (e, f) = slope(v, 0.9);
        s.rod(e, f, 0.06, 0x24282a);
        s.quad(0x8b9396, &[[foot, v, -0.3], [foot + run, v, 3.2], [foot + run, v, 4.4], [foot, v, 0.85]]);
        s.quad(0x8b9396, &[[foot, v, 0.85], [foot + run, v, 4.4], [foot + run, v, 3.2], [foot, v, -0.3]]);
    }
    s.quad(0x3d4245, &[[foot, 4.85, 0.1], [foot + run, 4.85, 3.7], [foot + run, 3.75, 3.7], [foot, 3.75, 0.1]]);
    for k in js::range(0., far) {
        for (color, lo, hi, o) in [(0xc9cbc8, 3.6, 3.6, -1.2), (WHITE, 3.6, 5., 0.5)] {
            let ([u, v], [w, x]) = (bow(k, o), bow(k + 1., o));
            let ([u2, v2], [w2, x2]) = (bow(k, 0.5), bow(k + 1., 0.5));
            s.quad(color, &[[u, v, lo], [w, x, lo], [w2, x2, hi], [u2, v2, hi]]);
        }
    }
    for k in js::range(far, n) {
        let ([u, v], [w, x]) = (bow(k, 0.), bow(k + 1., 0.));
        s.quad(if k % 3. != 0. { 0x6f9f9c } else { 0x82b0ab }, &[[u, v, 3.6], [w, x, 3.6], [w, x, 5.], [u, v, 5.]]);
        let ([u, v], [w, x]) = (bow(k, 0.06), bow(k + 1., 0.3));
        s.rod([u, v, -0.4], [u, v, 5.], 0.05, 0xc9d6d4);
        for y in [2.5, 5.] {
            s.rod([bow(k, 0.3)[0], bow(k, 0.3)[1], y], [w, x, y], 0.09, 0xe2e6e3);
        }
    }
    s.box_(Mat::PAINT, half, -0.6, 5.8, 0.1, 3.2, 12.8, 0x6f9f9c);
    for v in [-2.2, -0.6, 1.] {
        s.box_(Mat::STEEL, half + 0.04, v, 5.8, 0.12, 0.09, 12.8, 0xe3e8e8);
    }
    for y in [2.5, 5., 7.3, 9.7, 12.2] {
        s.box_(Mat::STEEL, half + 0.04, -0.6, y, 0.12, 3.2, 0.09, 0xe3e8e8);
    }
    band(&|k| if k % 3. != 0. { 0x6f9f9c } else { 0x82b0ab }, 5., 12.2, 0., 0.);
    band(&|_| 0xd4d6d2, 12.2, 12.2, 0., 0.6);
    for j in js::range(0., 4.) {
        band(&|_| WHITE, 12.2 + 0.42 * j, 12.45 + 0.42 * j, 0.6, 0.6);
        band(&|_| 0x8d9391, 12.45 + 0.42 * j, 12.62 + 0.42 * j, 0.35, 0.35);
    }
    band(&|_| 0xc6c5bd, 13.9, 14.7, 0.6, 0.6);
    for k in js::range(0., n) {
        let [u, v] = bow(k, 0.6);
        let [w, x] = bow(k + 1., 0.6);
        s.quad(0xb4b5b0, &[[u, v, 14.7], [w, x, 14.7], [w, back, 14.7], [u, back, 14.7]]);
    }
    for k in js::range_to(0., n) {
        let [u, v] = bow(k, 0.06);
        s.rod([u, v, 5.], [u, v, 12.2], 0.05, 0xc9d6d4);
        if k == n {
            continue;
        }
        let [w, x] = bow(k + 1., 0.3);
        for y in [7.3, 9.7] {
            s.rod([bow(k, 0.3)[0], bow(k, 0.3)[1], y], [w, x, y], 0.09, 0xe2e6e3);
        }
    }
    s.band(axis, 9.9, 4.3, 7.4, 0.1, 0.95, 0x2357a5);
    // Gable: two green slopes carried above the roof on white posts. They run
    // back over the upper floor (25617, 25618).
    let rear = -42.;
    let [low, high] = [15.4, 20.6];
    for (y, color) in [(0., 0x3d6156), (-0.35, 0xe4e6e2)] {
        s.quad(color, &[[axis, rear, high + y], [axis, 8., high + y], [axis - 10.5, 8., low + y], [axis - 10.5, rear, low + y]]);
        s.quad(color, &[[axis, rear, high + y], [axis, 8., high + y], [axis + 10.5, 8., low + y], [axis + 10.5, rear, low + y]]);
    }
    for o in [-1., 1.] {
        s.rod([axis, 8., high - 0.15], [axis + o * 10.5, 8., low - 0.15], 0.3, 0x3d6156);
        s.box_(Mat::BASE, axis + o * 4.4, 6.6, 16.2, 0.6, 0.6, 3.6, WHITE);
        s.box_(Mat::BASE, axis + o * 4.4, -24., 16.2, 0.6, 0.6, 3.6, WHITE);
    }
    // The upper floor runs back over the sidings on posts, as far as the
    // platforms (#25618).
    // Its right wall goes on from the right end of the bow.
    // The left wall stands clear of the doors at the end of the hall over the tracks, which
    // the floor takes in. How far it reaches is an estimate.
    let wide = 35.6;
    s.box_(Mat::BASE, half - wide / 2., -26., 10.45, wide, 36., 8.3, PALE);
    s.box_(Mat::BASE, half - wide / 2., -26., 14.65, wide + 0.6, 36.6, 0.3, 0xb9bbb6);
    for u in [half - wide - 0.04, half + 0.04] {
        // One narrow ribbon high in the white wall (25617).
        s.box_(Mat::PAINT, u, -25., 11.6, 0.08, 36., 1.4, 0x54888b);
        for v in js::upto(-43., -7.2, 1.9) {
            s.box_(Mat::STEEL, u, v, 11.6, 0.16, 0.09, 1.4, 0xe3e8e8);
        }
    }
    s.sign(labels.exterior, axis, 10.2, 12.6, 10.5, 2.1);
    // The name stands once more on the rear roof, on a frame (25617, 24141).
    let [u, v] = [half - 6., -38.];
    for o in [-3.2, 0., 3.2] {
        s.rod([u + o, v, 14.7], [u + o, v, 18.6], 0.07, 0xb8bcbd);
    }
    for y in [16.5, 18.4] {
        s.rod([u - 3.6, v, y], [u + 3.6, v, y], 0.05, 0xb8bcbd);
    }
    s.sign(labels.exterior, u, v + 0.12, 17.45, 7., 1.4);
}
/// Cheonmasan: a folded pale shell with cut openings and red portals.
pub fn cheonmasan(site: &Site, labels: &Signs) {
    let s = &FromSquare(site);
    let front = 8.;
    let back = -8.;
    let shell = 0xc9d0da;
    // Parapet falls from the left and runs out into a prow on the right.
    let line = [[-33., 14.8], [-14., 13.6], [6., 11.8], [24., 10.4], [31., 9.6]];
    let last = line.len() as f64 - 1.;
    for i in js::range(1., line.len() as f64) {
        let [u, y] = line[(i - 1.) as usize];
        let [w, h] = line[i as usize];
        // The app has a ground floor behind glass (gyeongchun_rooms.rs).
        let foot = if i == last { 6.6 } else if WEB_LOOK { -0.6 } else { 4.3 };
        s.quad(
            shell,
            &[
                [u, front, if i == last { 5. } else { foot }],
                [w, front + (if i == 4. { 1.4 } else { 0. }), foot],
                [w, front + (if i == 4. { 1.4 } else { 0. }), h],
                [u, front, y],
            ],
        );
        s.quad(0xaeb4ba, &[[u, back, y], [w, back, h], [w, front + (if i == 4. { 1.4 } else { 0. }), h], [u, front, y]]);
        // Grey visor and glass storey facing the platforms.
        s.quad(0x8e8c8d, &[[u, back - 1.6, y - 0.2], [w, back - 1.6, h - 0.2], [w, back - 1., h - 1.5], [u, back - 1., y - 1.5]]);
        s.quad(0xa5a3a3, &[[u, back - 1.6, y - 0.2], [w, back - 1.6, h - 0.2], [w, back, h], [u, back, y]]);
        s.quad(0x787778, &[[u, back - 1., y - 1.5], [w, back - 1., h - 1.5], [w, back, h - 1.5], [u, back, y - 1.5]]);
    }
    s.box_(Mat::BASE, -4.5, back + 0.2, 3.4, 57., 0.4, 8., 0xc9cbcc);
    glazed(s, -4.5, back - 0.06, 56., 7.4, 8.9, 2.2, 0x6fa3a2);
    s.box_(Mat::BASE, -33., 0., 6.8, 0.3, 16., 14.8, shell);
    s.box_(Mat::BASE, 24., 0., 4.6, 0.3, 16., 10.4, shell);
    // Diagonal joints of the shell.
    for u in js::upto(-30., 22., 3.4) {
        s.rod([u, front + 0.03, 9.6], [u + 2.6, front + 0.03, 12.], 0.025, 0x98a1ad);
        s.rod([u + 2.6, front + 0.03, 9.6], [u, front + 0.03, 12.], 0.025, 0x98a1ad);
    }
    // Slanted openings with chamfered corners.
    for (p, color) in [
        (&[[-27., 5.6], [-13.4, 5.6], [-11.6, 7.], [-14.4, 8.4], [-24.6, 9.6], [-26., 9.]][..], 0x4b5a63),
        (&[[-23.4, 0.2], [-9., 0.2], [-9., 3.6], [-21., 3.9], [-23.4, 2.4]][..], 0x4b5a63),
        (&[[3., 0.2], [15.6, 0.2], [14.8, 3.4], [13., 4.], [3., 3.7]][..], 0x4b5a63),
        (&[[6., 5.4], [20.4, 5.4], [18.6, 6.9], [8., 6.6]][..], 0x55656e),
    ] {
        let n = p.len() as f64;
        let [cu, cy] = p.iter().fold([0., 0.], |[a, b], [u, y]| [a + u / n, b + y / n]);
        for i in js::range(0., n) {
            let [u, y] = p[i as usize];
            let [w, h] = p[((i + 1.) % n) as usize];
            if WEB_LOOK || cy > 4. {
                s.quad(color, &[[cu, front + 0.05, cy], [u, front + 0.05, y], [w, front + 0.05, h], [cu, front + 0.05, cy]]);
            }
            s.rod([u, front + 0.08, y], [w, front + 0.08, h], 0.09, 0x8d959e);
        }
    }
    for i in js::range(0., 5.) {
        s.box_(Mat::STEEL, -21.6 + 2.7 * i, front + 0.1, 2., 0.07, 0.08, 3.4, 0xaab4b8);
    }
    for i in js::range(0., 4.) {
        s.box_(Mat::STEEL, 4.6 + 2.7 * i, front + 0.1, 2., 0.07, 0.08, 3.4, 0xaab4b8);
    }
    if WEB_LOOK {
        s.box_(Mat::RUBBER, -3., front + 0.06, 1.8, 9., 0.1, 3.6, 0x262c31);
    } else {
        super::gyeongchun_rooms::cheonmasan(site);
    }
    for u in [-7.6, 1.6] {
        s.box_(Mat::PAINT, u, front + 0.4, 1.9, 1.9, 0.9, 4.2, 0xc22c2c);
    }
    s.band(-3., front + 0.5, 3.9, 8., 0.8, 0.7, 0x2357a5);
    // Tubular shelter across the forecourt.
    let arc = 6.;
    for i in js::range(0., arc) {
        let p = |k: f64| [front + 9. - 1.9 * js::cos(PI * k / arc), 3.3 + 0.9 * js::sin(PI * k / arc)];
        let [v, y] = p(i);
        let [x, h] = p(i + 1.);
        s.quad(if i % 2. != 0. { 0x99a6b4 } else { 0xa6b2be }, &[[-28., v, y], [20., v, y], [20., x, h], [-28., x, h]]);
    }
    for u in js::upto(-27., 20., 5.8) {
        for o in [-1.7, 1.7] {
            s.rod([u, front + 9. + o, -0.6], [u, front + 9. + o, 3.35], 0.07, 0xaeb3b6);
        }
    }
    site.sign(labels.exterior, -3.4, front + 0.3, 8.9, 8.4, 1.68);
}
/// 신내: 고가 서쪽 광장을 보는 흰 판 건물. 정면에서 보아 오른쪽 아래가 1번 출구, 왼쪽 위에 역명과
/// 큰 창이 있고, 맨 위에 파란 띠창과 앞으로 들린 검은 지붕이 있다(45518~45524). 뒷벽에도 띠창이
/// 있다(45526). 높이와 칸은 문으로 어림했다.
pub fn sinnae(s: &Site, labels: &Signs) {
    let front = 6.6;
    let a = 12.6;
    // `u` counts to the right of somebody who faces the building.
    let k = if s.along[0] * s.out[1] - s.along[1] * s.out[0] > 0. { 1. } else { -1. };
    s.box_(Mat::BASE, 0., 0., 6.2, 2. * a, 2. * front, 13.8, 0xe3e5e8);
    s.box_(Mat::BASE, 0., -0.3, 14.6, 2. * a - 1., 2. * front - 0.8, 3.2, 0xd8dbdf);
    // Lower rooms reach back to the piers of the viaduct.
    // They stay under the ticket hall and its stairs.
    let top = if WEB_LOOK { 5.5 } else { js::min(5.5, s.rail - s.base - 5.25) };
    s.box_(Mat::BASE, 0., -front - 2.6, (top - 0.7) / 2., 2. * a - 2., 5.4, top + 0.7, 0xd8dbdf);
    for v in [front + 0.02, -front - 0.02] {
        joints(s, 0., v, 2. * a, 0.4, 13., 1.2);
    }
    for v in [front - 0.6, -front] {
        for u in [-8.1, 0., 8.1] {
            glazed(s, u, v, 6.9, 13.4, 15.9, 1.4, 0x3f7f9c);
        }
    }
    s.box_(Mat::BASE, 0., front + 0.2, 13.1, 2. * a + 0.4, 0.6, 0.35, 0xa9adb1);
    // The storey of the way in stands out a little below a grey ledge.
    s.box_(Mat::BASE, 0., front + 0.15, 2.1, 2. * a + 0.3, 0.5, 4.6, 0xe6e8ea);
    s.box_(Mat::BASE, 0., front + 0.22, 4.6, 2. * a + 0.5, 0.75, 0.55, 0xa3a7ac);
    // The roof tips up towards the forecourt.
    let y = |v: f64| 17. + 0.09 * v;
    let p = |u: f64, v: f64, o: f64| [u, v, y(v) + o];
    let w = a + 1.6;
    let f = front + 2.2;
    // It ends short of the back wall: the ticket hall over the tracks begins there,
    // with its floor just below the height of this edge.
    let r = -front + 0.8;
    // The side of the line decides which way round a face looks out.
    let sheet = |color: u32, p: [Spot; 4]| {
        s.quad(color, &p);
        s.quad(color, &[p[3], p[2], p[1], p[0]]);
    };
    sheet(0x55504e, [p(-w, r, 0.5), p(w, r, 0.5), p(w, f, 0.5), p(-w, f, 0.5)]);
    sheet(0x6b6563, [p(-w, r, -0.3), p(w, r, -0.3), p(w, f, -0.3), p(-w, f, -0.3)]);
    for v in [r, f] {
        sheet(0x4a4644, [p(-w, v, -0.3), p(w, v, -0.3), p(w, v, 0.5), p(-w, v, 0.5)]);
    }
    for u in [-w, w] {
        sheet(0x4a4644, [p(u, r, -0.3), p(u, f, -0.3), p(u, f, 0.5), p(u, r, 0.5)]);
    }
    glazed(s, k * -0.6, front + 0.05, 6.2, 5.9, 8.9, 1.5, 0x3f7f9c);
    for u in [-10.4, -7.4] {
        glazed(s, k * u, front + 0.05, 1.4, 6., 8.4, 1.4, 0x3f6f8c);
    }
    // Dark lines run behind the name over most of the front.
    for i in js::range(0., 5.) {
        s.box_(Mat::BASE, k * -3.2, front + 0.05, 9.9 + 0.36 * i, 2. * a - 6.6, 0.08, 0.07, 0x7d848c);
    }
    // Louvres over the way in, its silver hood on two posts, and the band.
    let door = k * 8.2;
    for i in js::range(0., 6.) {
        s.box_(Mat::BASE, door, front + 0.06, 6.7 + 0.32 * i, 5., 0.1, 0.1, 0xb4b8bc);
    }
    s.box_(Mat::BASE, door, front + 1.7, 5.9, 7.4, 3., 0.55, 0x9aa1a8);
    s.box_(Mat::BASE, door, front + 1.7, 5.58, 6.8, 2.6, 0.12, 0x767c82);
    for u in [-3.1, 3.1] {
        s.box_(Mat::STEEL, door + u, front + 2.6, 2.6, 0.16, 0.16, 6.1, 0xb9bfc3);
        s.rod([door + u, front + 2.6, 6.1], [door + u, front + 0.1, 8.1], 0.05, 0x9fb5a6);
    }
    s.box_(Mat::RUBBER, door, front + 0.42, 1.6, 5.2, 0.1, 3.4, 0x22272b);
    s.band(door, front + 3.1, 5.15, 4.6, 0.12, 0.62, 0x2f86c8);
    // Barred window and shutter on the left of the way in.
    glazed(s, k * 3.4, front + 0.42, 1.5, 1.5, 3.1, 0.75, 0x55636b);
    for i in js::range(0., 7.) {
        s.box_(Mat::BASE, k * 0.4, front + 0.42, 0.9 + 0.33 * i, 1.7, 0.06, 0.08, 0x9ea4a8);
    }
    // Three flagpoles stand on the left of the square.
    for u in [-10.5, -7.6, -5.] {
        s.rod([k * u, front + 9., -0.6], [k * u, front + 9., 12.8], 0.06, 0xc3c7c9);
    }
    s.sign(labels.exterior, k * -0.8, front + 0.3, 10.9, 6., 1.2);
}
