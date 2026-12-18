//! Tunnel lining, fittings and portals.
use super::*;

pub(super) fn tunnel(m: &mut Mesh, a: Frame, b: Frame, index: i32, round: bool, portal: bool) {
    let mid = offset(a) * 0.5;
    let end = offset(b) * 0.5;
    let half = width(a) + 0.44;
    let half_end = width(b) + 0.44;
    let wall = if round { 3.8 } else { 6.83 };
    let base_color = CAST | shade(0xb5b2ad, 1. + (index.rem_euclid(5) as f32 - 2.) * 0.012);
    for s in [-1., 1.] {
        let x = mid + s * half;
        let u = end + s * half_end;
        strip(m, a, b, x, u, -0.74, -0.74, 0., wall + 0.74, base_color);
        strip(
            m,
            a,
            b,
            x - s * 0.09,
            u - s * 0.09,
            0.22,
            0.22,
            0.,
            0.32,
            0x464e4b,
        );
        for h in [0.95, 1.24, 2.34] {
            strip(
                m,
                a,
                b,
                x - s * 0.19,
                u - s * 0.19,
                h,
                h,
                0.,
                0.088,
                0x3a3d41,
            )
        }
        block(m, a, [x - s * 0.13, 1.51, 0.], [0.26, 2.48, 0.11], 0x626667);
        if index.rem_euclid(3) == 0 {
            block(m, a, [x - s * 0.23, 3.03, 0.], [0.3, 0.22, 1.82], 0x60676a);
            block(
                m,
                a,
                [x - s * 0.38, 3.01, 0.],
                [0.03, 0.135, 1.57],
                LIT | 0xe5f5e5,
            );
        }
        if index.rem_euclid(19) == 1 {
            block(m, a, [x - s * 0.32, 1.52, 0.], [0.41, 0.74, 0.49], 0x973b32);
            block(
                m,
                a,
                [x - s * 0.56, 1.74, 0.],
                [0.12, 0.118, 0.16],
                LIT | 0xff3d28,
            );
        }
        if portal {
            block(m, a, [x, 3.13, 0.], [0.71, 7.88, 0.88], 0x918a7d)
        }
    }
    if round {
        let cap = |f: Frame, s: f32| {
            let t = std::f32::consts::PI * s / 10.;
            f.at(
                offset(f) * 0.5 + (width(f) + 0.44) * t.cos(),
                wall + 3.88 * t.sin(),
                0.,
            )
        };
        for i in 0..10 {
            let n = i as f32;
            m.quad(
                cap(a, n),
                cap(b, n),
                cap(b, n + 1.),
                cap(a, n + 1.),
                shade(base_color, 1. - (n - 5.).abs() * 0.025),
            );
        }
    } else {
        m.quad(
            a.at(mid - half, wall, 0.),
            a.at(mid + half, wall, 0.),
            b.at(end + half_end, wall, 0.),
            b.at(end - half_end, wall, 0.),
            base_color,
        );
        if index.rem_euclid(3) == 0 {
            block(
                m,
                a,
                [mid, wall - 0.08, 0.],
                [half * 2., 0.17, 0.21],
                0x646567,
            )
        }
    }
    if portal {
        block(
            m,
            a,
            [mid, 7.61, 0.],
            [2. * half + 1.65, 1.88, 0.85],
            0x8e8980,
        )
    }
}
