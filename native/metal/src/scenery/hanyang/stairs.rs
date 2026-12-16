//! East stair seen past the map case in LERK's 2018 platform photograph.
use super::super::{GRANITE, LIT, REFLECT, STEEL, block, inscription, level, strip};
use super::{Frame, Mesh, Route, Stop};
use glam::Vec3;

const BACK: f32 = -1.44; // Inside the shell's 350 mm piers.
const FOOT: f32 = -54.82;
const RUN: f32 = 0.30;
const RISE: f32 = 0.16;
const STEPS: i32 = 18;
const CHROME: u32 = REFLECT | 0xc1c7cb;

fn tube(m: &mut Mesh, a: Vec3, b: Vec3, radius: f32) {
    let axis = (b - a).normalize();
    let u = axis.any_orthonormal_vector() * radius;
    let v = axis.cross(u);
    let offset = |i: i32| {
        let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
        u * c + v * s
    };
    for i in 0..8 {
        let p = offset(i);
        let q = offset(i + 1);
        m.quad(a + p, a + q, b + q, b + p, REFLECT | 0x34333a);
    }
}

pub(super) fn stairwell(m: &mut Mesh, route: &Route, stop: &Stop) {
    // Origin on the finished wall at platform level, facing physical south.
    let dir = route.dir as f32;
    let track = if route.dir == 1 { -3.86 } else { 0. };
    let sample = |d: f32| {
        let f = route.sample(stop.d + dir * d);
        Frame {
            p: f.at(track - dir * 5.95, 1.13, 0.),
            r: f.r * dir,
            f: f.f * dir,
            ..f
        }
    };
    let north = sample(-55.);
    let south = sample(-45.);
    let foot = sample(FOOT);
    let throat = sample(FOOT + 9. * RUN);
    let top = sample(FOOT + STEPS as f32 * RUN);

    // Close the shaft under the structural slab, not the lower aisle soffit.
    for end in [north, south] {
        let p = |x, y| end.at(x, y, 0.);
        m.quad(p(BACK, 0.), p(0., 0.), p(0., 5.4), p(BACK, 5.4), 0x918b78);
    }
    level(m, north, foot, BACK, 0., 0.005, GRANITE | 0xb9b2a4);
    level(m, top, south, BACK, 0., STEPS as f32 * RISE, 0x76777a);
    level(m, north, south, BACK, 0., 5.4, 0xb2ada1);
    strip(m, north, south, BACK, BACK, 0., 0., 0., 5.4, 0x989681);
    strip(m, north, throat, 0., 0., 2.96, 2.96, 0., 2.44, 0x868372);
    strip(m, throat, south, 0., 0., 0., 0., 0., 5.4, 0x68664f);

    // The shallow side stair ends on a mezzanine, below the through
    // flights. A closed door marks the limit of the modelled landing.
    let landing = STEPS as f32 * RISE;
    block(
        m,
        south,
        [-0.72, landing + 1.08, -0.05],
        [1.2, 2.16, 0.1],
        0x42494b,
    );
    block(
        m,
        south,
        [-0.72, landing + 1.05, -0.11],
        [1.07, 2.1, 0.05],
        STEEL,
    );
    block(
        m,
        south,
        [-0.72, landing + 1.57, -0.15],
        [0.75, 0.58, 0.04],
        0x3a515d,
    );
    block(
        m,
        south,
        [-0.72, landing + 0.93, -0.19],
        [0.88, 0.06, 0.07],
        CHROME,
    );
    for d in [-53., -50., -47.] {
        block(
            m,
            sample(d),
            [-0.72, 5.36, 0.],
            [1.06, 0.08, 0.2],
            LIT | 0xfff9de,
        );
    }

    // Splay the first five nosings into the aisle, leaving over 3 m to the
    // screens. Return inside the shaft before the sixth rise (2.96 m soffit).
    let edge = |i: i32| match i {
        0..=4 => 0.70 - 0.05 * i as f32,
        _ => 0.,
    };
    let step = |i: i32| sample(FOOT + i as f32 * RUN);
    for i in 0..STEPS {
        let a = step(i);
        let b = step(i + 1);
        let h = (i + 1) as f32 * RISE;
        let x = edge(i);
        let y = edge(i + 1);
        let p = |x, h| a.at(x, h, 0.);
        m.quad(
            p(BACK, h - RISE),
            p(x, h - RISE),
            p(x, h),
            p(BACK, h),
            if i < 9 { 0x494449 } else { 0x999b9c },
        );
        m.quad(
            p(BACK, h),
            p(x, h),
            b.at(y, h, 0.),
            b.at(BACK, h, 0.),
            GRANITE | 0x95928a,
        );
        // Close the exposed side only up to the tread, not to handrail height.
        if i < 9 {
            m.quad(p(x, 0.), b.at(y, 0., 0.), b.at(y, h, 0.), p(x, h), 0x645d57);
        }
        m.beam(p(BACK, h), p(x, h), 0.031, 0.021, 0xb9b7b2);
    }

    for side in [BACK + 0.095, -0.095] {
        let rail = |i: i32, height| {
            let x = if side < -1. { side } else { side + edge(i) };
            step(i).at(x, i as f32 * RISE + height, 0.)
        };
        for (a, b) in [(0, 4), (4, 5), (5, 9), (9, STEPS)] {
            for h in [0.72, 1.02] {
                tube(m, rail(a, h), rail(b, h), 0.024);
            }
        }
        for i in [0, 4, 5, 8, 11, 14, 17, 18] {
            tube(m, rail(i, 0.), rail(i, 1.02), 0.019);
        }
        let end = rail(0, 1.02) - foot.f * 0.15;
        tube(m, end, rail(0, 1.02), 0.024);
        tube(m, end, end - foot.up * 1.02, 0.024);
    }

    for i in 0..7 {
        let a = sample(-52. + i as f32);
        let b = sample(-51.01 + i as f32);
        for j in 0..14 {
            let h = 0.15 + j as f32 * 0.2;
            let color = if i < 3 { 0xe0df8c } else { 0xd1ceaa };
            strip(m, a, b, 0.024, 0.024, h, h, 0., 0.191, color);
        }
    }
    strip(m, throat, south, 0.028, 0.028, 0., 0., 0., 0.15, 0x433a36);

    // Start beyond the stair opening. In each 40 m repeat wall.rs puts
    // seats, station names and maps from -1 to +8.1 m about the seat datum.
    // Leave those stretches and the central stair opening (-4..7) clear.
    for datum in [-104., -64., -24., 16., 56.] {
        for i in 0..7 {
            let d = datum + 12. + 4. * i as f32;
            if !(-5.0..8.0).contains(&d) {
                pier(m, sample(d + 0.2), d == -52.);
            }
        }
    }
    let mut bin = sample(-51.18);
    bin.p += bin.r * 0.23;
    recycling_bin(m, bin);
    for d in [-50.45, -46.3, -34.4, 29.6, 69.6] {
        notice(m, sample(d));
    }
    service_display(m, sample(-46.));
}

fn pier(m: &mut Mesh, f: Frame, first: bool) {
    let skirt = if first { 0.22 } else { 0.13 };
    let mid = (2.96 + skirt) * 0.5;
    block(m, f, [0.2, mid, 0.], [0.4, 2.96 - skirt, 0.4], 0xf2f1ef);
    block(m, f, [0.21, skirt * 0.5, 0.], [0.42, skirt, 0.42], 0x392f32);
    for h in [0.8, 1.5, 2.2] {
        block(m, f, [0.2, h, 0.], [0.404, 0.012, 0.404], 0x938e83);
    }

    // Recessed opal strips on both returns, with a yellow reveal against
    // the masonry. The return, not the narrow aisle face, reads down-platform.
    for side in [-1., 1.] {
        block(
            m,
            f,
            [0.066, mid, side * 0.22],
            [0.075, 2.96 - skirt, 0.04],
            0xe5bc48,
        );
        let at = |x, h| f.at(x, h, side * 0.206);
        m.tinted_quad(
            [
                at(0.105, skirt + 0.03),
                at(0.32, skirt + 0.03),
                at(0.32, 2.88),
                at(0.105, 2.88),
            ],
            [0xb9c1db, 0x858ca3, 0xd5dcf8, 0xfffce5].map(|c| LIT | c),
        );
    }
}

fn recycling_bin(m: &mut Mesh, f: Frame) {
    // Green liner in an open stainless frame beside the first pier.
    block(m, f, [0.32, 0.2, 0.], [0.38, 0.36, 0.4], 0x288842);
    block(m, f, [0.32, 0.385, 0.], [0.41, 0.04, 0.43], 0x75b742);
    block(m, f, [0.32, 0.41, 0.], [0.34, 0.012, 0.36], 0x183324);
    for x in [0.115, 0.525] {
        for z in [-0.215, 0.215] {
            block(m, f, [x, 0.38, z], [0.023, 0.76, 0.023], CHROME);
        }
    }
    block(m, f, [0.32, 0.76, 0.], [0.46, 0.04, 0.48], CHROME);
    block(m, f, [0.32, 0.72, -0.23], [0.43, 0.06, 0.02], 0x589834);
}

fn notice(m: &mut Mesh, f: Frame) {
    block(m, f, [0.05, 1.57, 0.], [0.1, 0.78, 1.22], CHROME);
    block(m, f, [0.105, 1.57, 0.], [0.01, 0.72, 1.16], LIT | 0xffed74);
    inscription(
        m,
        "나가는 곳",
        f.at(0.116, 1.78, 0.),
        f.f,
        f.up,
        0.94,
        0.19,
        0x322e28,
    );
    for (i, number) in ["1", "2", "3", "4"].iter().enumerate() {
        let z = (i as f32 - 1.5) * 0.25;
        block(m, f, [0.115, 1.44, z], [0.01, 0.22, 0.21], 0x312d25);
        inscription(
            m,
            number,
            f.at(0.125, 1.44, z),
            f.f,
            f.up,
            0.17,
            0.17,
            LIT | 0xfff397,
        );
    }
}

fn service_display(m: &mut Mesh, f: Frame) {
    for x in [0.8, 2.2] {
        block(m, f, [x, 2.86, 0.], [0.035, 0.2, 0.035], STEEL);
    }
    block(m, f, [1.5, 2.49, 0.], [1.98, 0.56, 0.14], 0x191a22);
    for side in [-1., 1.] {
        let p = |x, h| f.at(1.5 + x * side, h, -0.078 * side);
        for (x, label, color) in [
            (-0.47, "2호선", LIT | 0x79937b),
            (0.47, "열차 안내", 0x22282b),
        ] {
            block(
                m,
                f,
                [1.5 + x * side, 2.49, -0.07 * side],
                [0.91, 0.46, 0.008],
                color,
            );
            inscription(
                m,
                label,
                p(x, 2.49),
                f.r * side,
                f.up,
                0.76,
                0.16,
                LIT | 0xe9f6cf,
            );
        }
    }
}
