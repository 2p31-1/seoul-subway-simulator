//! AREX local island, Commons: 202403 AREX Local Platform 1,2 of
//! Incheon International Airport Terminal 1 Station. Dimensions estimated
//! from the March photo and the web station's two concourse wells.

use super::{
    CAST, Frame, GRANITE, LIT, Mesh, REFLECT, Route, Stop, block, circle_column, inscription,
    level, offset, strip,
};
use crate::mesh::PLATFORM_GLASS;

const FLOOR: f32 = 1.13;
const SOFFIT: f32 = FLOOR + 4.14;
const SILVER: u32 = REFLECT | 0xb9b9b6;
const DARK: u32 = 0x292b31;
const BLUE: u32 = 0x1258ae;
const INK: u32 = LIT | 0xf4f6ff;
const GUIDE: u32 = 0xe5bd68;

pub(super) fn station(m: &mut Mesh, route: &Route, stop: &Stop) {
    let sample = |d| route.sample(stop.d + d);
    let mid = offset(sample(0.)) * 0.5;
    let edge = mid.abs() - 1.61;
    let half = stop.length * 0.5;
    // Match the five-metre tunnel cutout, but keep the door grid and the
    // interiors centred on the actual stopping point.
    let start = ((stop.d - half) / 5.).round() * 5.;
    let end = ((stop.d + half) / 5.).round() * 5.;
    for i in 0..((end - start) / 5.) as i32 {
        let a = route.sample(start + i as f32 * 5.);
        let b = route.sample(start + (i + 1) as f32 * 5.);
        let w = mid.abs() + 3.4;
        level(m, a, b, mid - w, mid + w, 9., CAST | 0x53504d);
        for x in [mid - w, mid + w] {
            strip(m, a, b, x, x, -0.66, -0.66, 0., 9.66, CAST | 0x797671);
        }
    }

    let bays = half.round() as i32;
    for i in -bays..bays {
        let d = i as f32;
        let (a, b) = (sample(d), sample(d + 1.));
        level(m, a, b, mid - edge, mid + edge, FLOOR, GRANITE | 0xc6c2b9);
        level(
            m,
            a,
            sample(d + 0.012),
            mid - edge,
            mid + edge,
            FLOOR + 0.003,
            0x898580,
        );
        if !(12.0..30.0).contains(&(d + 0.5).abs()) {
            level(m, a, b, mid - 1.8, mid + 1.8, SOFFIT, CAST | 0xccc6bb);
        }
        for side in [-1., 1.] {
            let x = |inset: f32| mid + side * (edge - inset);
            let face = |m: &mut Mesh, inset, y, h, c| {
                strip(m, a, b, x(inset), x(inset), y, y, 0., h, c);
            };
            face(m, 0., -0.4, FLOOR + 0.4, CAST | 0x847f77);
            level(m, a, b, x(1.07), x(1.36), FLOOR + 0.009, GUIDE);
            for k in 0..4 {
                let t = 1.1 + k as f32 * 0.068;
                level(m, a, b, x(t), x(t + 0.023), FLOOR + 0.014, 0xfce093);
            }

            // Stainless door gear, thin red collision stripe and open space
            // above the header on the track side of the suspended ceiling.
            face(m, 0.16, FLOOR, 0.12, SILVER);
            face(m, 0.16, FLOOR + 0.12, 2.18, PLATFORM_GLASS | 0xaab9bd);
            face(m, 0.17, 2.29, 0.047, 0xb36c69);
            face(m, 0.16, 3.43, 0.06, DARK);
            face(m, 0.16, 3.49, 0.48, SILVER);
            face(m, 0.16, 3.97, 0.035, DARK);
            if i % 5 == 0 {
                block(m, a, [x(0.16), 2.56, 0.], [0.12, 2.86, 0.09], SILVER);
            }

            // Three rows of square recesses; cross ribs sit below the grid.
            level(m, a, b, mid + side * 1.8, x(0.21), SOFFIT, 0x79756e);
            for k in 0..=3 {
                let u = 0.21 + (edge - 2.01) * k as f32 / 3.;
                level(m, a, b, x(u), x(u + 0.07), SOFFIT - 0.04, 0xc4bfb7);
            }
            level(
                m,
                a,
                sample(d + 0.08),
                mid + side * 1.8,
                x(0.21),
                SOFFIT - 0.05,
                0xd3cec4,
            );
            if i % 2 == 0 {
                let f = sample(d + 0.54);
                let p = |j: i32| {
                    let angle = j as f32 * std::f32::consts::FRAC_PI_4;
                    f.at(
                        x(1.44) + 0.14 * angle.cos(),
                        SOFFIT - 0.07,
                        0.14 * angle.sin(),
                    )
                };
                for j in 0..3 {
                    m.quad(p(j), p(j + 1), p(6 - j), p(7 - j), INK);
                }
            }
        }
    }

    for side in [-1., 1.] {
        let panel = mid + side * (edge - 0.16);
        for car in 0..route.cars {
            for &z in crate::coach::door_centres(&route.code) {
                let d = route.car_length * (car as f32 - (route.cars - 1) as f32 * 0.5 + z / 20.);
                let f = sample(d);
                for dz in [-0.88, 0., 0.88] {
                    let width = if dz == 0. { 0.036 } else { 0.11 };
                    block(m, f, [panel, 2.28, dz], [0.13, 2.3, width], SILVER);
                }
                block(m, f, [panel, 3.46, 0.], [0.14, 0.055, 0.21], LIT | 0xffbc54);
            }
        }
        for i in -6..=6 {
            let f = sample(i as f32 * 10.);
            let x = mid + side * 2.18;
            circle_column(m, f, x, FLOOR, 0.46, SOFFIT - FLOOR, 0xd3d2cd);
            circle_column(m, f, x, FLOOR, 0.468, 0.085, DARK);
            for h in [1., 2., 3.] {
                circle_column(m, f, x, FLOOR + h, 0.464, 0.012, 0x595958);
            }
            if i % 3 == 0 {
                let f = sample(i as f32 * 10. + 2.5);
                let seoul = side * route.dir as f32 > 0.;
                board(m, f, mid + side * 3.15, seoul);
                block(m, f, [panel, 3.73, 0.], [0.12, 0.41, 2.55], BLUE);
                for s in [-1., 1.] {
                    let p = f.at(panel + s * 0.067, 3.73, 0.);
                    inscription(m, &stop.name, p, s * f.f, f.up, 2.33, 0.23, INK);
                }
            }
        }
        let f = sample(side * 11.);
        block(
            m,
            f,
            [mid, FLOOR + 0.012, 0.],
            [2. * (edge - 1.2), 0.01, 0.29],
            GUIDE,
        );
        escalators(m, sample(side * 13.), mid, side);
        block(
            m,
            sample(side * half),
            [mid, 2.55, 0.],
            [2. * edge, 2.84, 0.16],
            CAST | 0x898882,
        );
    }
}

fn board(m: &mut Mesh, f: Frame, x: f32, seoul: bool) {
    let (number, text) = if seoul {
        ("2", "검암   김포공항   홍대입구   서울역")
    } else {
        ("1", "인천공항2터미널")
    };
    for s in [-1., 1.] {
        block(m, f, [x + s * 0.82, 4.72, 0.], [0.026, 1.1, 0.026], SILVER);
    }
    block(m, f, [x, 4.03, 0.], [2.29, 0.43, 0.12], DARK);
    for s in [-1., 1.] {
        let p = f.at(x, 4.03, -s * 0.068);
        let r = f.r * s;
        inscription(m, text, p - r * 0.21, r, f.up, 1.77, 0.15, INK);
        block(
            m,
            f,
            [x + s * 0.93, 4.03, -s * 0.064],
            [0.35, 0.36, 0.01],
            BLUE,
        );
        inscription(
            m,
            number,
            p + r * 0.93 - f.f * s * 0.01,
            r,
            f.up,
            0.25,
            0.29,
            INK,
        );
    }
}

fn escalators(m: &mut Mesh, f: Frame, mid: f32, dir: f32) {
    let rise = 4.65;
    let run = 9.;
    for x in [mid - 0.72, mid + 0.72] {
        m.beam(
            f.at(x, FLOOR - 0.17, 0.),
            f.at(x, FLOOR + rise - 0.17, dir * run),
            1.25,
            0.3,
            DARK,
        );
        for i in 0..30 {
            let t = (i as f32 + 0.5) / 30.;
            block(
                m,
                f,
                [x, FLOOR + rise * t - 0.08, dir * run * t],
                [1.25, 0.16, 0.3],
                0x585859,
            );
        }
    }
    for x in [mid - 1.44, mid, mid + 1.44] {
        let p = |y| f.at(x, FLOOR + y, 0.);
        let q = |y| f.at(x, FLOOR + rise + y, dir * run);
        m.quad(p(0.), q(0.), q(0.94), p(0.94), PLATFORM_GLASS | 0x9cbbb8);
        m.beam(p(0.), q(0.), 0.21, 0.32, SILVER);
        m.beam(p(0.94), q(0.94), 0.13, 0.09, DARK);
        block(m, f, [x, FLOOR + 0.47, 0.], [0.12, 0.94, 0.12], SILVER);
    }
    block(
        m,
        f,
        [mid, FLOOR + rise - 0.17, dir * 13.],
        [3.6, 0.34, 8.],
        CAST | 0x84817a,
    );
}
