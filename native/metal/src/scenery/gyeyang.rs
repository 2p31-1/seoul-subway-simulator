//! Ka I110. Commons Incheon-Rapid-Transit-1-Gyeyang-station-platform.jpg
//! and the post-extension photos at blog.naver.com/ianhan/224175627408.
//! One shallow steel vault covers both through tracks and both side platforms.
use super::{
    Frame, GRANITE, LIT, Mesh, Route, STEEL, Stop, block, circle_column, hanging_sign, level,
    nameplate, offset, strip,
};
use crate::mesh::{GLASS, PLATFORM_GLASS};

const FLOOR: f32 = 1.13;
const EDGE: f32 = 1.61;
const PSD: f32 = 1.77;
const WALL: f32 = 7.62;
const SILVER: u32 = 0xc4c9c8;
const BLUE: u32 = 0x4066a9;

pub(super) fn station(m: &mut Mesh, route: &Route, stop: &Stop) {
    // Keep the accessible length and door centres tied to the exported train,
    // not the longer physical station building.
    let pitch = stop.length / 20.;
    let frame = |i: i32| route.sample(stop.d + i as f32 * pitch);
    for i in -10..10 {
        let (a, b) = (frame(i), frame(i + 1));
        vault(m, a, b, i);
        for side in [-a.side, a.side] {
            let rail = if side == a.side { offset(a) } else { 0. };
            let x = |u| rail + side * u;
            platform(m, a, b, side, rail, i);
            if i.abs() == 6 {
                nameplate(m, route, stop, a, x(7.25), side, false);
            }
            if i.abs() == 4 {
                hanging_sign(m, route, stop, a, x(3.7), 4.65, false);
                for dx in [-1.04, 1.04] {
                    let post = x(3.7) + dx;
                    m.beam(
                        a.at(post, 6.6, 1.64),
                        a.at(post, 6.79, 0.),
                        0.05,
                        0.05,
                        STEEL,
                    );
                }
            }
            if i == 0 {
                lift(m, a, x(5.8));
            }
            if i == -10 || i == 9 {
                end_gate(
                    m,
                    if i == -10 { a } else { b },
                    rail,
                    side,
                    -i.signum() as f32,
                );
            }
        }
    }

    for car in 0..route.cars {
        for &z in crate::coach::door_centres(&route.code) {
            let d =
                stop.d + route.car_length * (car as f32 - (route.cars - 1) as f32 * 0.5 + z / 20.);
            let f = route.sample(d);
            for (rail, side) in [(0., -f.side), (offset(f), f.side)] {
                let x = rail + side * PSD;
                for dz in [-0.88, 0., 0.88] {
                    let width = if dz == 0. { 0.043 } else { 0.12 };
                    block(m, f, [x, 2.33, dz], [0.14, 2.4, width], SILVER);
                }
                block(
                    m,
                    f,
                    [x - side * 0.08, 3.56, 0.],
                    [0.04, 0.07, 0.24],
                    LIT | 0xff7140,
                );
                block(m, f, [x, 2.53, 0.], [0.04, 0.11, 1.53], BLUE);
                // Separate yellow boarding pads, not a continuous edge stripe.
                block(
                    m,
                    f,
                    [x + side * 0.68, FLOOR + 0.008, 0.],
                    [0.31, 0.016, 1.73],
                    0xe6b749,
                );
            }
        }
    }
}

fn vault(m: &mut Mesh, a: Frame, b: Frame, i: i32) {
    let rib = |f: Frame, j: i32| {
        let t = j as f32 / 6.;
        f.at(
            offset(f) * 0.5 + t * (f.gap * 0.5 + WALL),
            8.65 - 1.65 * t * t,
            0.,
        )
    };
    for j in -6..6 {
        let (p, q, r, s) = (rib(a, j), rib(a, j + 1), rib(b, j + 1), rib(b, j));
        let u = p.lerp(s, 0.10);
        let v = q.lerp(r, 0.10);
        m.quad(p, q, v, u, GLASS | 0xdde9e7);
        m.quad(u, v, r, s, 0x9d9e97);
        m.beam(p, q, 0.24, 0.29, SILVER);
        m.beam(p, s, 0.09, 0.14, STEEL);
        if i == 9 {
            m.beam(s, r, 0.24, 0.29, SILVER);
        }
    }
    // The shared overhead system supplies contact wire and 6.60 m crossbars.
    let mid = offset(a) * 0.5;
    block(
        m,
        a,
        [mid, 6.79, 0.],
        [a.gap + 2. * WALL, 0.15, 0.16],
        STEEL,
    );
    for j in -5..=5 {
        let top = rib(a, j);
        m.beam(
            top,
            a.at(mid + j as f32 * (a.gap * 0.5 + WALL) / 6., 6.79, 0.),
            0.085,
            0.085,
            SILVER,
        );
    }
}

fn platform(m: &mut Mesh, a: Frame, b: Frame, side: f32, rail: f32, i: i32) {
    let x = |u| rail + side * u;
    let face = |m: &mut Mesh, u, y, h, color| strip(m, a, b, x(u), x(u), y, y, 0., h, color);
    let band = |m: &mut Mesh, l, r, y, color| level(m, a, b, x(l), x(r), y, color);
    face(m, EDGE, -0.65, FLOOR + 0.65, 0x928f89);
    face(m, WALL, -1.5, 3.34, 0xb3b5b0);
    band(m, EDGE, WALL, -1.5, STEEL);
    band(m, EDGE, WALL, FLOOR, GRANITE | 0xe1dcd4);
    band(m, EDGE, PSD, FLOOR + 0.01, STEEL);
    band(m, 4.06, 4.21, FLOOR + 0.01, 0xb9a593);
    face(m, PSD, FLOOR, 0.14, STEEL);
    face(m, PSD, FLOOR + 0.14, 2.19, PLATFORM_GLASS | 0x91abae);
    face(m, PSD, 3.46, 0.53, 0xe0e2e2);
    face(m, PSD - 0.02, 3.62, 0.054, BLUE);
    face(m, PSD + 0.02, 3.62, 0.054, BLUE);
    band(m, PSD - 0.08, PSD + 0.08, 3.99, SILVER);
    block(m, a, [x(PSD), 5.37, 0.], [0.08, 2.76, 0.08], SILVER);
    band(m, 3.29, 3.48, 6.58, LIT | 0xfffbe9);
    face(m, 3.29, 6.58, 0.21, STEEL);

    // Window bands and the blue/ochre Gyeyang fortress mosaic on the sill.
    face(m, WALL, 1.84, 5.16, GLASS | 0xb6cfcf);
    for y in [1.84, 2.13, 3.85, 5.57] {
        face(m, WALL - 0.06, y, 0.11, SILVER);
    }
    face(m, WALL - 0.03, FLOOR, 0.69, 0x344d75);
    let p = |t: f32, h| {
        a.at(x(WALL - 0.05), h, 0.)
            .lerp(b.at(x(WALL - 0.05), h, 0.), t)
    };
    for j in 0..6 {
        let t = j as f32 / 6.;
        let u = (j + 1) as f32 / 6.;
        let (lo, hi) = if j % 2 == 0 {
            (1.22, 1.65)
        } else {
            (1.65, 1.22)
        };
        m.quad(
            p(t, lo),
            p(u, hi),
            p(u, hi + 0.15),
            p(t, lo + 0.15),
            0xe1b754,
        );
    }
    for t in [0., 0.25, 0.5, 0.75] {
        m.beam(p(t, 1.84), p(t, 7.), 0.09, 0.09, SILVER);
    }
    circle_column(m, a, x(7.25), FLOOR, 0.255, 7. - FLOOR, SILVER);
    if i == 9 {
        circle_column(m, b, x(7.25), FLOOR, 0.255, 7. - FLOOR, SILVER);
    }
    circle_column(m, a, x(7.25), FLOOR, 0.32, 0.21, STEEL);
    block(
        m,
        a,
        [x(6.98), 4.45, 0.],
        [0.24, 0.25, 0.28],
        LIT | 0xfff3d0,
    );
    if i.abs() == 7 || i.abs() == 3 {
        block(m, a, [x(6.93), 1.57, 3.], [0.49, 0.11, 2.36], 0x796256);
        for z in [2.1, 3.9] {
            block(m, a, [x(6.93), 1.32, z], [0.45, 0.39, 0.22], 0xa7a59e);
        }
    }
}

fn lift(m: &mut Mesh, f: Frame, x: f32) {
    for s in [-1., 1.] {
        for t in [-1., 1.] {
            block(
                m,
                f,
                [x + s * 1.12, 2.96, t * 1.31],
                [0.09, 3.66, 0.09],
                0x466762,
            );
        }
        let p = |u, y, z| f.at(x + u, y, z);
        let glass = GLASS | 0x457e73;
        let u = s * 1.12;
        let z = s * 1.31;
        m.quad(
            p(u, FLOOR, -1.31),
            p(u, FLOOR, 1.31),
            p(u, 4.79, 1.31),
            p(u, 4.79, -1.31),
            glass,
        );
        m.quad(
            p(-1.12, FLOOR, z),
            p(1.12, FLOOR, z),
            p(1.12, 4.79, z),
            p(-1.12, 4.79, z),
            glass,
        );
    }
    block(m, f, [x, 4.8, 0.], [2.39, 0.12, 2.82], 0x486962);
}

fn end_gate(m: &mut Mesh, f: Frame, rail: f32, side: f32, inward: f32) {
    let x = |u| rail + side * u;
    block(
        m,
        f,
        [x(PSD), 2.56, inward * 0.46],
        [0.15, 2.86, 0.92],
        STEEL,
    );
    block(
        m,
        f,
        [x(PSD - 0.09), 3.67, inward * 0.46],
        [0.04, 0.11, 0.23],
        LIT | 0xffbd52,
    );
    let centre = (PSD + WALL) * 0.5;
    block(
        m,
        f,
        [x(centre), 0., 0.],
        [WALL - PSD, 2.26, 0.12],
        0x989793,
    );
    for j in 0..=5 {
        let u = PSD + (WALL - PSD) * j as f32 / 5.;
        block(m, f, [x(u), FLOOR + 0.64, 0.], [0.08, 1.28, 0.08], STEEL);
    }
    for h in [0.22, 0.75, 1.28] {
        block(
            m,
            f,
            [x(centre), FLOOR + h, 0.],
            [WALL - PSD, 0.07, 0.07],
            SILVER,
        );
    }
}
