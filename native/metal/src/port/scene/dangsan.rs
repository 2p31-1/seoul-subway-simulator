//! src/scene/dangsan.ts
use super::dangsan_concourse::dangsan_concourse;
use super::geometry::{Batch, HALF, P, PI, WHITE};
use super::open_station::Apron;
use super::platform_access::underpass_steps_facing;
use super::signs::Signs;
use crate::course::Platform;
use crate::material::Mat;

// Dangsan, Line 2. The inner-circle platform photographs show a clear run
// between the PSDs and the perimeter posts. Repeat that section opposite.
// The blue folded eaves and paired translucent roof strips are visible in
// https://data.si.re.kr/photo/05t00203db3000 and /photo/05t00204db6000.
// Outer-circle driver's view gPu-4oOsXZc 24:21–24:42 and side view
// 8NF0WlOcXkQ 00:24–00:27 constrain the roof and north end cabinets.
// Dimensions and bay counts are estimates, in metres from the railhead.
const TRIM: u32 = 0x225491;
const FRAME: u32 = 0xb9b8a9;
const SASH: u32 = 0x292828;
const TILE: u32 = 0xabcddb;

// Seoul Metro station guide, OA-11984, 237. Stair halls at both
// ends of the upper platform, elevators farther towards each headwall.
pub fn dangsan_access(st: &Platform) -> [f64; 2] {
    [st.d - 44., st.d + 44.]
}

pub fn dangsan_station(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, f: f64, gap: f64) {
    let a = st.d - st.half;
    let z = st.d + st.half;
    let c = gap / 2.;
    let dir = b.course.dir;
    let bays = 2. * (st.half / 6.).round();
    let pitch = (z - a) / bays;
    dangsan_concourse(b, st, aprons, labels, f, gap);
    for &Apron { left, right, fence: s } in aprons {
        let wall = if s < 0. { left } else { right };
        let mid = (left + right) / 2.;
        let radius = (wall - c).abs();
        let x = |u: f64| wall - s * u;
        let y = |u: f64| 5.5 + 1.86 * u / (radius - 1.85);
        for d in [a, z] {
            b.box_(Mat::CEMENT, d, mid, (f - 1.36) / 2., right - left, f + 1.36, 0.14, 0x858685);
            for idx in 0..4 {
                let i = idx as f64;
                b.box_(Mat::STEEL, d, mid, f + 0.18 + 0.31 * i, right - left, 0.04, 0.04, 0x999a9c);
            }
            for idx in 0..6 {
                let i = idx as f64;
                b.box_(Mat::STEEL, d, left + 0.07 + i * (right - left - 0.14) / 5., f + 0.56, 0.047, 1.13, 0.06, 0x8b9291);
            }
        }
        let north = st.d + dir * (st.half - 1.32);
        for offset in [1.15, 1.96] {
            b.box_(Mat::BASE, north, x(offset), f + 1.17, 0.77, 2.34, 0.78, 0xcccac4);
            b.box_(Mat::PAINT, north - dir * 0.397, x(offset), f + 1.17, 0.722, 2.22, 0.027, 0xe4e2d9);
            b.box_(Mat::STEEL, north - dir * 0.418, x(offset + 0.235), f + 1.18, 0.054, 0.178, 0.022, 0x70716c);
            for idx in 0..5 {
                let k = idx as f64;
                b.box_(Mat::STEEL, north - dir * 0.417, x(offset), f + 0.18 + 0.039 * k, 0.57, 0.018, 0.019, 0x817f7b);
            }
        }
        // Louvered wall over the horizontal blue-tile dado and black sashes.
        b.sweep(
            Mat::BASE,
            a,
            z,
            &[P(wall, f + 1.15), P(x(-0.075), f + 1.15), P(x(-0.075), -1.36), P(x(0.13), -1.36), P(x(0.13), f + 1.15)],
            0xb3b5b3,
            1.,
            3.2,
        );
        for h in [-1.01, -0.23, 0.55, 1.33, 2.11] {
            b.sweep(Mat::BASE, a, z, &[P(x(-0.083), h), P(x(-0.083), h + 0.021)], 0x71736f, 1., 3.2);
        }
        // 33 short edges and ten long edges in the tile material.
        for idx in 0..7 {
            let k = idx as f64;
            let t = k * 0.15;
            let shade = if k == 2. { 0x94b3d9 } else { TILE };
            b.sweep(Mat::TILE, a, z, &[P(x(0.14), f + 0.1 + t), P(x(0.14), f + 0.25 + t)], shade, 2.45, 3.2);
        }
        b.sweep(Mat::RUBBER, a, z, &[P(x(0.15), f), P(x(0.15), f + 0.105)], SASH, 1., 3.2);
        b.sweep(Mat::GLASS, a, z, &[P(x(0.065), f + 1.15), P(x(0.065), f + 2.77)], 0xc7c1be, 1., 3.2);
        for h in [1.15, 2.77] {
            b.sweep(
                Mat::BASE,
                a,
                z,
                &[P(wall, f + h - 0.04), P(x(0.145), f + h - 0.04), P(x(0.145), f + h + 0.04), P(wall, f + h + 0.04)],
                SASH,
                1.,
                3.2,
            );
        }
        b.sweep(Mat::BASE, a, z, &[P(wall, f + 2.81), P(wall, 5.5)], 0x636564, 1., 3.2);
        for idx in 0..12 {
            let j = idx as f64;
            let h = f + 2.82 + j * 0.124;
            b.sweep(Mat::BASE, a, z, &[P(x(0.145), h), P(x(0.145), h + 0.023), P(x(0.012), h + 0.112)], 0xc7c6b9, 1., 3.2);
        }
        // A shallow gable spans the two tracks. The translucent
        // section runs over the walking lane.
        let ridge = radius - 1.85;
        for [u, v] in [[-0.46, 1.84], [1.84, 4.13], [4.13, ridge], [ridge, radius]] {
            let clear = u == 1.84;
            let high = if v == radius { 7.91 } else { y(v) };
            b.sweep(
                if clear { Mat::GLASS } else { Mat::BASE },
                a,
                z,
                &[P(x(u), y(u)), P(x(v), high)],
                if clear { 0xd5d6df } else { 0x777879 },
                1.,
                3.2,
            );
            b.sweep(
                Mat::BASE,
                a,
                z,
                &[P(x(u), y(u) - 0.19), P(x(u), y(u) + 0.025), P(x(u + 0.085), y(u) + 0.025), P(x(u + 0.085), y(u) - 0.19)],
                FRAME,
                1.,
                3.2,
            );
            for d in [a, z] {
                b.rod(Mat::PAINT, b.coord(d, x(u), y(u) - 0.16), b.coord(d, x(v), high - 0.16), 0.097, TRIM, 0.35);
            }
        }
        b.sweep(Mat::PAINT, a, z, &[P(x(-0.47), 5.43), P(x(-0.47), 4.57), P(x(-0.31), 4.57)], TRIM, 1., 3.2);
        for u in [0.45, 0.53, 0.61, 0.69, 0.77, 3.94, 4.02, 4.1] {
            let h = y(u) - 0.33;
            b.sweep(Mat::STEEL, a, z, &[P(x(u), h), P(x(u + 0.021), h - 0.042), P(x(u + 0.048), h), P(x(u), h)], 0x69675f, 1., 3.2);
        }
        for idx in 0..=bays as i32 {
            let i = idx as f64;
            let d = a + i * pitch;
            b.box_(Mat::PAINT, d, x(0.16), (f + 5.49) / 2., 0.36, 5.49 - f, 0.37, 0xd5d6c6);
            b.box_(Mat::RUBBER, d, x(0.16), f + 0.086, 0.38, 0.172, 0.39, SASH);
            b.rod(Mat::BASE, b.coord(d, x(0.2), 4.84), b.coord(d, x(1.33), y(1.33) - 0.16), 0.09, FRAME, 0.16);
            b.rod(Mat::BASE, b.coord(d, wall, 5.35), b.coord(d, x(ridge), 7.21), 0.099, FRAME, 0.21);
            b.rod(Mat::BASE, b.coord(d, x(ridge), 7.21), b.coord(d, c, 7.76), 0.099, FRAME, 0.21);
            b.rod(Mat::STEEL, b.coord(d, x(0.1), 4.99), b.coord(d, x(4.35), y(4.35) - 0.14), 0.041, 0x787868, 0.093);
            for u in [0.63, 4.02] {
                b.box_(Mat::STEEL, d, x(u), y(u) - 0.386, 0.52, 0.047, 0.065, FRAME);
                for k in [-1., 1.] {
                    b.box_(Mat::STEEL, d, x(u + k * 0.23), y(u) - 0.199, 0.027, 0.372, 0.062, FRAME);
                }
            }
            for k in [-1., 1.] {
                b.rod(
                    Mat::RUBBER,
                    b.coord(d + dir * k * 0.056, x(0.63), y(0.63) - 0.326),
                    b.coord(d + dir * k * 0.056, x(1.71), y(1.71) - 0.407),
                    0.017,
                    SASH,
                    0.,
                );
                b.rod(
                    Mat::RUBBER,
                    b.coord(d + dir * k * 0.056, x(1.71), y(1.71) - 0.407),
                    b.coord(d + dir * k * 0.056, x(4.02), y(4.02) - 0.339),
                    0.017,
                    SASH,
                    0.,
                );
            }
            b.box_(Mat::BASE, d, x(0.425), f + 2.68, 0.17, 0.36, 0.48, 0x55564e);
            b.box_r(Mat::LAMP, d, x(0.52), f + 2.68, 0.033, 0.31, 0.42, 0xfff8dc, 0., 0., -s * 0.31);
            if i == bays {
                continue;
            }
            for idx in 1..5 {
                let j = idx as f64;
                let at = d + j * pitch / 5.;
                b.box_(Mat::BASE, at, x(0.076), f + 1.96, 0.105, 1.6, 0.072, SASH);
                b.box_(Mat::BASE, at, x(0.072), 4.695, 0.16, 1.59, 0.055, FRAME);
                if j == 2. {
                    let length = pitch / 5. - 0.087;
                    for h in [1.29, 2.66] {
                        b.box_(Mat::BASE, at + pitch / 10., x(0.13), f + h, 0.058, 0.054, length, SASH);
                    }
                    for o in [-0.5, 0.5] {
                        b.box_(Mat::BASE, at + pitch / 10. + o * length, x(0.13), f + 1.975, 0.058, 1.42, 0.054, SASH);
                    }
                    b.box_(Mat::STEEL, at + pitch / 10., x(0.183), f + 1.32, 0.055, 0.039, 0.19, FRAME);
                }
            }
            for idx in 1..20 {
                let j = idx as f64;
                let at = d + j * pitch / 20.;
                b.rod(Mat::BASE, b.coord(at, x(1.84), y(1.84) - 0.03), b.coord(at, x(4.13), y(4.13) - 0.03), 0.024, 0xbdbcc1, 0.046);
                if j % 2. == 0. {
                    b.rod(Mat::BASE, b.coord(at, x(4.13), y(4.13) - 0.03), b.coord(at, x(ridge), 7.33), 0.022, 0x595956, 0.057);
                }
            }
            if (if dir > 0. { i } else { bays - i }) % 3. == 1. {
                camera(b, d, x(4.14), y(4.14) - 0.11, f);
            }
            let bay = if dir > 0. { i } else { bays - 1. - i };
            if bay % 3. == 2. {
                b.box_(Mat::BASE, d, x(3.82), 5.845, 0.148, 0.369, 0.174, 0xc4c4b9);
                b.pole(Mat::STEEL, d, x(3.82), 6.097, 0.016, 0.198, FRAME);
                for k in [-1., 1.] {
                    b.box_(Mat::RUBBER, d + k * 0.09, x(3.82), 5.848, 0.119, 0.325, 0.015, SASH);
                }
            }
            let at = d + pitch / 2.;
            if ((at - st.d).abs() - 44.).abs() < 11. || ((at - st.d).abs() - 64.).abs() < 5. {
                continue;
            }
            if bay % 3. == 0. {
                seat(b, labels, at, wall, s, f, s != st.side);
            }
            if bay % 6. == 1. && s == st.side {
                board(b, labels, at, mid, f, s);
            }
            if bay % 6. == 4. {
                guide(b, labels, at, mid, f, s, s != st.side);
            }
        }
        for d in dangsan_access(st) {
            entrance(b, labels, d, mid, s, f);
        }
        for o in [-1., 1.] {
            lift(b, st.d + o * 64., mid, f, o);
        }
    }
}

// Window-mounted green wayfinding rail, timber slats and brushed feet.
fn seat(b: &Batch, labels: &Signs, d: f64, wall: f64, s: f64, f: f64, far: bool) {
    let x = |u: f64| wall - s * u;
    b.box_(Mat::PAINT, d, x(0.26), f + 1.79, 0.071, 0.205, 5.16, 0x1d6f46);
    for h in [1.69, 1.89] {
        b.box_(Mat::STEEL, d, x(0.26), f + h, 0.084, 0.017, 5.19, 0xbcbcb9);
    }
    let park = if far { labels.far_hangang } else { labels.hangang };
    if let Some(park) = park {
        b.box_(Mat::RUBBER, d + s * 1.386, x(0.19), f + 0.585, 0.086, 1.024, 0.704, 0x202124);
        b.face(park, d + s * 1.386, x(0.24), f + 0.585, 0.66, 0.98, -s * HALF, WHITE, 0.);
    }
    for o in [-1., 1.] {
        b.box_(Mat::STEEL, d + o * 1.84, x(0.245), f + 0.875, 0.086, 1.75, 0.086, 0xb6b7b6);
        for h in [0.24, 1.048] {
            b.box_(Mat::STEEL, d + o * 1.84, x(0.186), f + h, 0.111, 0.052, 0.091, 0xaaa69c);
        }
        b.box_(Mat::STEEL, d + o * 1.84, x(0.245), f + 0.028, 0.175, 0.055, 0.165, 0x999a99);
        b.box_(Mat::STEEL, d + o * 0.73, x(0.53), f + 0.205, 0.423, 0.41, 0.077, 0x93938b);
        b.box_(Mat::STEEL, d + o * 0.73, x(0.293), f + 0.594, 0.068, 0.406, 0.058, 0x90908e);
    }
    b.face(labels.name_for(far), d, x(0.305), f + 1.79, 5.16, 0.61, -s * HALF, WHITE, 0.);
    for idx in 0..4 {
        let j = idx as f64;
        b.box_(Mat::BASE, d, x(0.337 + j * 0.132), f + 0.445, 0.127, 0.085, 1.94, if j % 2. == 0. { 0x976837 } else { 0xb3804e });
    }
    b.box_(Mat::BASE, d, x(0.34), f + 0.774, 0.061, 0.179, 1.94, 0x956837);
    for o in [-1., 1.] {
        b.box_(Mat::RUBBER, d + o * 0.729, x(0.374), f + 0.777, 0.009, 0.024, 0.024, SASH);
    }
    b.face(Mat::SHADOW, d, x(0.543), f + 0.024, 1.33, 2.5, 0., 0xffffff, -HALF);
}

fn camera(b: &Batch, d: f64, x: f64, h: f64, f: f64) {
    let y = f + 2.48;
    b.pole(Mat::BASE, d, x, (h + y) / 2., 0.023, h - y, FRAME);
    b.pole(Mat::PAINT, d, x, y, 0.109, 0.157, 0xddd9cc);
    b.pole(Mat::RUBBER, d, x, y - 0.113, 0.071, 0.077, 0x191c22);
    b.box_(Mat::STEEL, d, x, h - 0.086, 0.18, 0.167, 0.25, 0x717474);
}

fn board(b: &Batch, labels: &Signs, d: f64, x: f64, f: f64, s: f64) {
    let y = f + 2.69;
    b.box_(Mat::RUBBER, d, x, y, 2.47, 0.722, 0.188, 0x26272d);
    for o in [-1., 1.] {
        b.face(labels.led, d + o * 0.099, x, y, 2.35, 0.626, if o > 0. { PI } else { 0. }, WHITE, 0.);
        let top = 6.2 - s * o * 0.193;
        b.pole(Mat::RUBBER, d, x + o * 0.78, (top + y) / 2., 0.029, top - y, SASH);
    }
}

fn guide(b: &Batch, labels: &Signs, d: f64, x: f64, f: f64, s: f64, far: bool) {
    let y = f + 2.61;
    b.box_(Mat::BASE, d, x, y, 3.64, 0.396, 0.115, 0xd6d6c9);
    for o in [-1., 1.] {
        let face = if o > 0. { PI } else { 0. };
        b.face(
            if far { labels.far_platform.unwrap_or(labels.platform) } else { labels.platform },
            d + o * 0.062,
            x,
            y,
            3.54,
            0.35,
            face,
            WHITE,
            0.,
        );
        let top = 6.2 - s * o * 0.286;
        b.pole(Mat::STEEL, d, x + o * 1.16, (top + y) / 2., 0.014, top - y, FRAME);
    }
}

fn entrance(b: &Batch, labels: &Signs, d: f64, x: f64, s: f64, f: f64) {
    let dir = b.course.dir;
    underpass_steps_facing(b, d, x, f, dir);
    b.box_(Mat::BUMPS, d - dir * 7.33, x, f + 0.014, 2.18, 0.025, 0.4, 0xffffff);
    b.box_(Mat::RIBS, d - dir * 7.73, x - s * 0.93, f + 0.015, 1.71, 0.024, 0.3, 0xffffff);
    for o in [-1., 1.] {
        let q = x + o * 1.095;
        b.sweep(
            Mat::TILE,
            d - 7.,
            d + 7.,
            &[P(q - o * 0.065, f), P(q - o * 0.065, f + 0.92), P(q + o * 0.065, f + 0.92), P(q + o * 0.065, f)],
            TILE,
            2.45,
            3.2,
        );
        b.box_(Mat::STEEL, d, q, f + 0.94, 0.154, 0.047, 14.1, 0xb2b4b3);
        b.box_(Mat::GLASS, d, q, f + 1.842, 0.032, 1.75, 13.98, 0xaad2c7);
        b.box_(Mat::STEEL, d, q, f + 2.8, 0.157, 0.195, 14.1, 0xb4b3ac);
        for idx in 0..=7 {
            let i = idx as f64;
            b.box_(Mat::STEEL, d + dir * (-7. + 2. * i), q, f + 1.84, 0.078, 1.79, 0.073, 0x82827d);
        }
        b.pipe(Mat::STEEL, d - 7.12, d + 7.12, q - o * 0.154, f + 0.82, 0.032, 0xbfc0b9);
        for idx in 0..=7 {
            let i = idx as f64;
            b.box_(Mat::STEEL, d + dir * (-7. + 2. * i), q - o * 0.094, f + 0.82, 0.133, 0.036, 0.043, FRAME);
        }
        b.box_(Mat::STEEL, d - dir * 7., q, f + 0.47, 0.141, 0.94, 0.057, FRAME);
        b.box_(Mat::GLASS, d, q + o * 0.029, f + 1.257, 0.012, 0.568, 13.98, 0x3cd49a);
        b.box_(Mat::STEEL, d, q, f + 1.55, 0.079, 0.044, 13.97, 0x595e5c);
        for idx in 0..3 {
            let i = idx as f64;
            let at = d - dir * (6.66 - 0.655 * i);
            b.box_(Mat::PAINT, at, q + o * 0.031, f + 1.254, 0.028, 0.49, 0.623, 0x65a787);
            b.box_(Mat::BASE, at, q + o * 0.047, f + 1.008, 0.055, 0.048, 0.64, SASH);
            b.box_(Mat::STEEL, at, q + o * 0.078, f + 1.041, 0.055, 0.035, 0.132, FRAME);
            b.box_(Mat::BASE, at + dir * 0.321, q + o * 0.039, f + 1.247, 0.049, 0.562, 0.039, SASH);
        }
        b.box_(Mat::PAINT, d - dir * 5.7, q + o * 0.076, f + 0.554, 0.018, 0.32, 0.73, 0xe0e3df);
        for idx in 0..4 {
            let k = idx as f64;
            b.box_(Mat::BASE, d - dir * 5.7, q + o * 0.088, f + 0.473 + k * 0.051, 0.012, 0.013, 0.519, 0x777d83);
        }
    }
    b.box_(Mat::BASE, d, x, f + 2.875, 2.19, 0.07, 14.08, 0xb8b8ae);
    for idx in 0..16 {
        let j = idx as f64;
        b.box_(Mat::BASE, d, x - 0.99 + 0.132 * j, f + 2.827, 0.017, 0.024, 14., 0x767674);
    }
    for step in [-5.95, -1.95, 2.05, 6.05] {
        b.box_(Mat::LAMP, d + dir * step, x, f + 2.776, 1.29, 0.061, 0.101, 0xfff9df);
    }
    b.box_(Mat::TILE, d + dir * 6.99, x, f + 0.47, 2.2, 0.94, 0.112, TILE);
    b.box_(Mat::GLASS, d + dir * 6.99, x, f + 1.846, 2.17, 1.809, 0.041, 0x92b6b2);
    b.box_(Mat::STEEL, d + dir * 6.99, x, f + 2.8, 2.29, 0.19, 0.15, FRAME);
    b.box_(Mat::BASE, d - dir * 7.11, x, f + 2.646, 2.35, 0.567, 0.171, 0xb7b6ad);
    b.face(labels.exit, d - dir * 7.205, x, f + 2.646, 2.27, 0.529, if dir > 0. { 0. } else { PI }, WHITE, 0.);
    // Emergency phone and coffee machine by the glazed stair enclosure.
    let post = x + s * 1.227;
    b.box_(Mat::PAINT, d - dir * 6.15, post, f + 2.196, 0.108, 0.377, 0.372, 0xa13631);
    b.box_r(Mat::BASE, d - dir * 6.15, post + s * 0.061, f + 2.19, 0.059, 0.2, 0.068, 0xf3f2e9, 0., 0.46, 0.);
    b.box_(Mat::STEEL, d - dir * 6.15, post, f + 2.535, 0.049, 0.379, 0.04, 0xadb2b2);
    b.box_(Mat::STEEL, d - dir * 6.15, x + s * 1.16, f + 2.732, 0.17, 0.064, 0.042, 0xaab0ae);
    b.pole(Mat::PAINT, d - dir * 7.48, x + s * 1.42, f + 0.304, 0.116, 0.552, 0xb42f30);
    b.pole(Mat::RUBBER, d - dir * 7.48, x + s * 1.42, f + 0.588, 0.055, 0.088, SASH);
    b.box_(Mat::STEEL, d - dir * 7.48, x + s * 1.42, f + 0.654, 0.237, 0.034, 0.035, FRAME);
    let machine = x + s * 2.12;
    b.box_(Mat::BASE, d + dir * 8.38, machine, f + 0.95, 0.8, 1.9, 0.72, 0x8c7962);
    b.box_(Mat::PAINT, d + dir * 8.38, machine - s * 0.406, f + 0.95, 0.021, 1.84, 0.68, 0xbd822c);
    b.box_(Mat::RUBBER, d + dir * 8.38, machine - s * 0.422, f + 1.249, 0.016, 0.445, 0.61, SASH);
    b.box_(Mat::STEEL, d + dir * 8.38, machine - s * 0.433, f + 0.78, 0.032, 0.197, 0.362, 0x434444);
    for idx in 0..6 {
        let i = idx as f64;
        b.box_(Mat::LIGHT, d + dir * (8.16 + 0.088 * i), machine - s * 0.434, f + 1.286, 0.015, 0.051, 0.046, 0xc0de98);
    }
}

// Static enclosures. The door faces the nearest stair landing.
fn lift(b: &Batch, d: f64, x: f64, f: f64, o: f64) {
    for side in [-1., 1.] {
        b.box_(Mat::GLASS, d, x + side * 1.04, f + 1.42, 0.036, 2.84, 2.37, 0x8bb3ad);
        b.box_(Mat::STEEL, d, x + side * 1.04, f + 0.215, 0.092, 0.43, 2.39, 0xbebfbe);
        for k in [-1., 1.] {
            b.box_(Mat::STEEL, d + k * 1.18, x + side * 1.04, f + 1.42, 0.094, 2.84, 0.095, 0xa0a39c);
        }
        b.box_(Mat::BASE, d - o * 1.18, x + side * 0.31, f + 1.09, 0.61, 2.18, 0.1, 0x777c77);
        b.box_(Mat::STEEL, d - o * 1.18, x + side * 0.83, f + 1.09, 0.417, 2.18, 0.127, 0xbabeba);
    }
    b.box_(Mat::GLASS, d + o * 1.18, x, f + 1.42, 2.07, 2.84, 0.045, 0x85a299);
    b.box_(Mat::STEEL, d - o * 1.18, x, f + 2.44, 2.1, 0.52, 0.122, 0xb2b6af);
    b.box_(Mat::LIGHT, d - o * 1.248, x, f + 2.42, 0.36, 0.14, 0.027, 0x4c735d);
    b.box_(Mat::STEEL, d, x, f + 2.799, 2.21, 0.202, 2.54, 0x989d98);
    b.box_(Mat::BUMPS, d - o * 1.625, x, f + 0.014, 1.32, 0.026, 0.324, 0xffffff);
}
