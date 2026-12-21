//! src/scene/dangsan-concourse.ts
use super::geometry::{Batch, P, PI, WHITE};
use super::open_station::Apron;
use super::platform_access::UNDERPASS_DROP;
use super::rail_ground::rail_foot;
use super::signs::Signs;
use crate::course::Platform;
use crate::material::Mat;

const CONCRETE: u32 = 0xbdbdb5;
const FRAME: u32 = 0xc4c2b8;
const METAL: u32 = 0xb3b7ba;
const GLASS: u32 = 0x384d58;

// Distances along the inner loop increase towards Hapjeong.
// Sources, entrance offsets and estimated geometry in dangsan-concourse.ts.
pub fn dangsan_concourse(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, f: f64, gap: f64) {
    let (lo, hi, c) = (aprons[0].left, aprons[1].right, gap / 2.);
    let dir = b.course.dir;
    let side = dir * b.course.layout_sign(st.d);
    let at = |t: f64| st.d + t * dir;
    let (start, end, floor) = (st.d - 84., st.d + 84., f - UNDERPASS_DROP);
    b.sweep(Mat::CEMENT, start, end, &[P(lo, -5.12), P(hi, -5.12)], CONCRETE, 2., 3.2);
    b.sweep(Mat::GRANITE, start, end, &[P(lo, floor), P(hi, floor)], 0xd0cfca, 2., 3.2);
    for d in [start, end] {
        b.box_(Mat::CEMENT, d, c, -3.24, hi - lo, 3.76, 0.13, CONCRETE);
    }
    for s in [-1., 1.] {
        let wall = if s < 0. { lo } else { hi };
        let west = s * side < 0.;
        let (near, far) = if west { (-45.4, 59.9) } else { (-44.1, 65.1) };
        let wing = |t: f64, x: f64, run: f64| {
            let d = at(t);
            let w = (x - wall).abs() + 1.5;
            let mid = wall + s * w / 2.;
            b.box_(Mat::CEMENT, d, mid, (floor - 5.12) / 2., w, 5.12 + floor, 3.6, CONCRETE);
            b.box_(Mat::BASE, d, mid, -1.45, w + 0.25, 0.18, 3.87, FRAME);
            b.box_(Mat::LAMP, d, mid, -1.56, 1.22, 0.04, 0.21, 0xfff6de);
            b.box_(Mat::CEMENT, d, wall + s * w, -3.24, 0.16, 3.76, 3.6, CONCRETE);
            for j in [-1., 1.] {
                let a = d + j * 1.76;
                if !west && run == dir && j == dir {
                    for (from, to) in [(0., 2.7), (6.35, w)] {
                        let mid = wall + s * (from + to) / 2.;
                        b.box_(Mat::CEMENT, a, mid, -4.42, to - from, 1.4, 0.12, CONCRETE);
                        b.box_(Mat::STEEL, a, mid, -2.84, to - from, 1.76, 0.08, GLASS);
                    }
                    b.box_(Mat::BASE, a, wall + s * w / 2., -1.66, w, 0.60, 0.12, FRAME);
                    continue;
                }
                let l = if j == -run { w - 2.94 } else { w };
                let u = wall + s * l / 2.;
                b.box_(Mat::CEMENT, a, u, -4.42, l, 1.4, 0.12, CONCRETE);
                b.box_(Mat::STEEL, a, u, -2.84, l, 1.76, 0.08, GLASS);
                b.box_(Mat::BASE, a, u, -1.66, l, 0.60, 0.12, FRAME);
                if j == -run {
                    continue;
                }
                for i in 1..w.ceil() as usize {
                    b.box_(Mat::BASE, a, wall + s * i as f64, -2.84, 0.075, 1.76, 0.13, FRAME);
                }
            }
            let column = rail_foot(&b.course, d, x, -10.97, 1., 1.);
            if column < -5.12 {
                b.box_(Mat::COLUMN, d, x, (column - 5.12) / 2., 1., -5.12 - column, 1., CONCRETE)
            }
        };
        let (first, second) = (near - 12., far + 12.);
        let panels = |a: f64, z: f64, x: f64| {
            let (left, right) = (at(a).min(at(z)), at(a).max(at(z)));
            b.sweep(Mat::CEMENT, left, right, &[P(x, -5.12), P(x, -3.72)], CONCRETE, 2., 3.2);
            b.sweep(Mat::STEEL, left, right, &[P(x, -3.72), P(x, -1.99)], GLASS, 1., 3.2);
            b.sweep(Mat::BASE, left, right, &[P(x, -1.99), P(x, -1.36)], FRAME, 1., 3.2);
            let count = ((z - a) / 2.).ceil();
            for i in 0..=count as usize {
                b.box_(
                    Mat::BASE,
                    left + (right - left) * i as f64 / count,
                    x,
                    -2.855,
                    0.096,
                    1.73,
                    0.097,
                    FRAME,
                );
            }
        };
        for (a, z) in [
            (-84., -80.8),
            (-77.2, first - 1.8),
            (first + 1.8, -40.5),
            (-37.5, 39.),
            (45., second - 1.8),
            (second + 1.8, 84.),
        ] {
            panels(a, z, wall);
        }
        for (a, z) in [(-54.5, -37.5), (25., 59.)] {
            let x = wall + s * 1.32;
            panels(a, z, wall + s * 2.64);
            b.box_(Mat::CEMENT, at((a + z) / 2.), x, (floor - 5.12) / 2., 2.64, 5.12 + floor, z - a, CONCRETE);
            for t in [a, z] {
                b.box_(Mat::CEMENT, at(t), x, -3.24, 2.64, 3.76, 0.12, CONCRETE);
            }
        }
        for (a, z) in [(-40.5, -37.5), (39., 45.)] {
            b.box_(Mat::PAINT, at((a + z) / 2.), wall + s * 0.55, floor + 0.012, 1.09, 0.024, 0.29, 0xe3ac43);
            b.box_(Mat::LAMP, at((a + z) / 2.), wall, -1.48, 0.21, 0.068, z - a - 0.32, 0xfff5df);
        }
        let (x1, x2) = if west {
            (c - side * 19., c - side * 21.)
        } else {
            (c + side * 21.5, c + side * 19.25)
        };
        wing(first, x1, -dir);
        wing(second, x2, dir);
        stairs(b, labels, at(near), x1, -dir, floor, if west { 2 } else { 5 });
        stairs(b, labels, at(far), x2, dir, floor, if west { 3 } else { 4 });
        stairs(b, labels, at(-91.), c + side * if west { -26.6 } else { 25.8 }, dir, floor, if west { 1 } else { 6 });
        b.box_(
            Mat::TILE,
            st.d,
            c + s * 3.5,
            (floor - 1.36) / 2.,
            0.14,
            -1.36 - floor,
            59.,
            0xc4d2ce,
        );
        for i in -3..=3 {
            let d = at(i as f64 * 8.5);
            b.box_(Mat::STEEL, d, c + s * 3.41, floor + 1.12, 0.01, 2.24, 1.16, 0x6b7679);
            b.box_(Mat::BASE, d, c + s * 3.39, floor + 1.6, 0.04, 0.42, 0.5, GLASS);
        }
        let lane = c + s * 2.3;
        b.sweep(
            Mat::PAINT,
            st.d - 75.,
            st.d + 75.,
            &[P(lane - 0.14, floor + 0.012), P(lane + 0.14, floor + 0.012)],
            0xe3ac43,
            1.,
            3.2,
        );
        for t in [-31., 31.] {
            let d = at(t);
            b.box_(Mat::BASE, d, lane, -2.15, 1.98, 0.5, 0.16, 0x393e42);
            b.face(
                labels.exit,
                d + dir * 0.084,
                lane,
                -2.15,
                1.93,
                0.472,
                if dir > 0. { PI } else { 0. },
                WHITE,
                0.,
            );
            b.face(
                labels.exterior,
                d - dir * 0.084,
                lane,
                -2.15,
                1.88,
                0.269,
                if dir > 0. { 0. } else { PI },
                WHITE,
                0.,
            );
            for j in [-1., 1.] {
                b.pole(Mat::STEEL, d, lane + j * 0.72, -1.69, 0.027, 0.48, METAL)
            }
        }
        for i in -9..=9 {
            b.box_(Mat::LAMP, at(8.5 * i as f64), c + s * 1.93, -1.65, 0.23, 0.085, 2.6, 0xfff5df)
        }
    }
    for i in -9..=9 {
        let d = at(8.5 * i as f64);
        b.pole(Mat::COLUMN, d, c, (floor - 1.56) / 2., 0.44, -1.56 - floor, CONCRETE);
        b.pole(Mat::STEEL, d, c, floor + 0.143, 0.455, 0.286, 0x5b6262);
        b.pole(Mat::PAINT, d, c, floor + 1.73, 0.444, 0.165, 0x287859);
    }
    for t in [-56., 70.5] {
        for i in -5..=5 {
            let x = c + i as f64 * 0.92;
            b.box_(Mat::STEEL, at(t), x, floor + 0.455, 0.23, 0.91, 1.34, 0xafb2ae);
            b.box_(Mat::RUBBER, at(t), x, floor + 0.92, 0.24, 0.085, 1.35, 0x374148);
            b.box_(Mat::LIGHT, at(t), x, floor + 0.971, 0.145, 0.021, 0.23, 0x41a780);
        }
    }
}

fn stairs(b: &Batch, labels: &Signs, d: f64, x: f64, run: f64, floor: f64, n: u8) {
    let at = |u: f64| d + u * run;
    let ground = (floor - 2.).min(rail_foot(&b.course, d, x, -10.97, 0., 0.) + 0.84 + if n == 4 { 1.13 } else { 0. });
    let (rise, step) = ((floor - ground) / 32., 10.2 / 32.);
    let y = |u: f64| ground + (floor - ground) * u / 10.2;
    let cream = 0xe5dfd0u32;
    let right = run * b.course.layout_sign(d);
    b.box_(Mat::CEMENT, at(-0.73), x, ground - 0.74, 3.1, 1.48, 1.5, 0x989890);
    b.box_(Mat::PAINT, at(-0.38), x, ground + 0.014, 2.47, 0.028, 0.47, 0xf0c64c);
    for i in 0..32 {
        let (u, h) = ((i as f64 + 0.5) * step, ground + (i as f64 + 1.) * rise);
        b.box_(Mat::GRANITE, at(u), x, h - 0.15, 2.65, 0.3, step + 0.002, 0xaeadaa);
        if n == 3 && i >= 6 {
            b.box_(Mat::STEEL, at(u), x + right * 0.614, h + 0.005, 0.91, 0.012, step, 0x51585c);
            b.box_(Mat::PAINT, at(u - 0.136), x + right * 0.614, h + 0.014, 0.91, 0.008, 0.036, 0xf0c34e);
            b.box_(Mat::STEEL, at(u - 0.117), x - right * 0.674, h + 0.004, 1.05, 0.008, 0.046, METAL);
        } else {
            b.box_(Mat::STEEL, at(u - 0.117), x, h + 0.004, 2.15, 0.008, 0.046, METAL);
        }
    }
    let bar = |m: Mat, offset: f64, h: f64, r: f64, color: u32, width: f64| {
        b.rod(
            m,
            b.coord(d, x + offset, ground + h),
            b.coord(at(10.2), x + offset, floor + h),
            r,
            color,
            width,
        )
    };
    bar(Mat::CEMENT, 0., -0.29, 0.14, CONCRETE, 2.67);
    let arch = n == 1 || n == 6;
    for j in [-1., 1.] {
        b.box_(Mat::CEMENT, d, x + j * 1.35, ground + 0.42, 0.158, 1.35, 0.244, CONCRETE);
        bar(Mat::CEMENT, 1.35 * j, 0.31, 0.67, CONCRETE, 0.155);
        bar(Mat::STEEL, 1.35 * j, 1.06, 0.055, METAL, 0.17);
        bar(Mat::STEEL, 1.2 * j, 0.84, 0.039, METAL, 0.);
        if n == 4 {
            bar(Mat::STEEL, 1.16 * j, 0.228, 0.036, METAL, 0.152)
        }
        for u in [0., 5.1, 10.2] {
            let h = if arch { 1.28 } else if n == 4 { 1.94 } else { floor + 1.89 - y(u) };
            b.pole(Mat::STEEL, at(u), x + j * 1.36, y(u) + 1. + h / 2., 0.054, h, METAL);
        }
    }
    if n == 3 {
        for offset in [0.061, 1.17] {
            let pt = |u, h| b.coord(at(u), x + right * offset, y(u) + h);
            b.rod(Mat::STEEL, pt(1.91, 0.426), pt(10.2, 0.426), 0.531, METAL, 0.143);
            b.rod(Mat::RUBBER, pt(1.91, 1.036), pt(10.2, 1.036), 0.078, 0x282a2c, 0.152);
        }
        b.box_(Mat::GLASS, at(5.1), x, floor + 2.88, 3.18, 0.092, 10.2, 0x93b4c1);
        b.box_(Mat::LAMP, at(5.1), x, floor + 2.72, 0.112, 0.069, 9.96, 0xfff6da);
        for i in 0..=8 {
            b.box_(Mat::STEEL, at(1.275 * i as f64), x, floor + 2.802, 3.22, 0.094, 0.078, FRAME);
        }
        for j in [-1., 1.] {
            b.box_(Mat::STEEL, at(5.1), x + j * 1.43, floor + 2.77, 0.158, 0.242, 10.28, METAL);
            for i in 0..8 {
                let u = (i as f64 + 0.5) * 1.275;
                let h = floor + 1.6 - y(u);
                b.box_(Mat::GLASS, at(u), x + j * 1.39, floor + 2.64 - h / 2., 0.047, h, 1.267, 0x77969f);
            }
        }
    } else if arch {
        let rib = |u: f64, i: f64| {
            let angle = i * PI / 12.;
            b.coord(at(u), x + 1.46 * crate::js::sin(angle), y(u) + 2.04 + 1.36 * crate::js::cos(angle))
        };
        for k in -6..6 {
            let i = k as f64;
            let material = if (-3..3).contains(&k) { Mat::BASE } else { Mat::GLASS };
            let (a, c, e, g) = (rib(0., i), rib(10.2, i), rib(10.2, i + 1.), rib(0., i + 1.));
            b.quad(material, a, c, e, g, 0x218f92, 1.);
            b.quad(material, g, e, c, a, 0x218f92, 1.);
            for u in [0., 2.55, 5.1, 7.65, 10.2] {
                b.rod(Mat::BASE, rib(u, i), rib(u, i + 1.), if u == 0. { 0.11 } else { 0.041 }, METAL, 0.094);
            }
        }
        for j in [-1., 1.] {
            bar(Mat::GLASS, 1.36 * j, 1.54, 0.55, 0x3b9b9e, 0.085);
            bar(Mat::BASE, 1.43 * j, 2.07, 0.053, METAL, 0.074);
            bar(Mat::BASE, 1.38 * j, 1.24, 0.139, 0x228d89, 0.074);
        }
        b.box_(Mat::RUBBER, d, x, ground + 3.46, 1.32, 0.33, 0.14, 0x252426);
    } else if n == 4 {
        let point = |u: f64, i: f64| b.coord(at(u), x + i * 0.4, y(u) + 3.18 - 0.0225 * i * i);
        for k in -4..4 {
            let i = k as f64;
            b.quad(
                Mat::BASE,
                point(0., i),
                point(10.2, i),
                point(10.2, i + 1.),
                point(0., i + 1.),
                cream,
                1.,
            );
            b.rod(Mat::BASE, point(0., i), point(0., i + 1.), 0.046, cream, 0.085);
            if k % 2 == 0 {
                bar(Mat::BASE, i * 0.4, 3.18 - 0.0225 * i * i, 0.022, 0xcac7b9, 0.041)
            }
        }
        bar(Mat::BASE, 1.6, 2.82, 0.022, 0xcac7b9, 0.041)
    } else {
        b.box_(Mat::BASE, at(5.1), x, floor + 2.89, 3.17, 0.18, 10.2, cream)
    }
    let face = if run > 0. { 0. } else { PI };
    let h = ground + 2.67;
    b.box_(Mat::RUBBER, d, x, h, 3.05, 0.392, 0.18, 0x342f31);
    b.face(labels.exterior, at(-0.094), x, h, 2.52, 0.36, face, WHITE, 0.);
    let digit = if arch { x } else { x + right * 1.386 };
    let stroke = |u: f64, v: f64, w: f64, height: f64| {
        let y = if arch { ground + 3.46 } else { h };
        b.box_(Mat::PAINT, at(-0.097), digit + right * u, y + v, w, height, 0.009, 0xf7bd34);
    };
    if n != 1 {
        stroke(0., 0., 0.129, 0.023);
    }
    if n != 1 && n != 4 {
        for v in [-0.104, 0.104] {
            stroke(0., v, 0.129, 0.023)
        }
    }
    if n != 1 && n != 3 {
        stroke(-0.055, if n == 2 { -0.052 } else { 0.052 }, 0.023, 0.109)
    }
    if n == 6 {
        stroke(-0.055, -0.052, 0.023, 0.109);
    }
    if n != 5 && n != 6 {
        stroke(0.055, 0.052, 0.023, 0.109)
    }
    if n != 2 {
        stroke(0.055, -0.052, 0.023, 0.109)
    }
    let lamp = x - run * 1.33;
    b.pole(Mat::STEEL, at(-0.46), lamp, ground + 1.9, 0.047, 3.8, METAL);
    b.box_(Mat::STEEL, at(-0.46), lamp - run * 0.33, ground + 3.8, 0.72, 0.08, 0.08, METAL);
    b.pole(Mat::LAMP, at(-0.46), lamp - run * 0.64, ground + 3.65, 0.15, 0.245, 0xf7f3df);
}
