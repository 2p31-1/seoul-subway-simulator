//! Catenary and rigid overhead conductor.
use super::*;

pub(super) fn overhead(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    d: f32,
    indoor: bool,
    station: bool,
    rigid: bool,
    next_rigid: bool,
    inner_insets: Option<[f32; 2]>,
    vaulted: bool,
    cantilever: bool,
) {
    if a.wire <= 0. || b.wire <= 0. {
        return;
    }
    let zig = |d: f32, rigid: bool| {
        if rigid {
            0.
        } else {
            ((d.rem_euclid(80.) - 40.).abs() * 0.012) - 0.24
        }
    };
    let support = (d / 5.).round() as i32 % 8 == 0;
    let mid = offset(a) * 0.5;
    let contact = |f: Frame| f.wire;
    let count = if inner_insets.is_some() {
        4
    } else if a.gap.max(b.gap) < 0.1 {
        1
    } else {
        2
    };
    for k in 0..count {
        let (x, u) = match inner_insets {
            Some([p, q]) if k == 2 => (a.side * p, b.side * q),
            Some([p, q]) if k == 3 => (offset(a) - a.side * p, offset(b) - b.side * q),
            _ => (track_axis(a, k), track_axis(b, k)),
        };
        let p = a.at(x + zig(d, rigid), contact(a), 0.);
        let q = b.at(u + zig(d + 5., next_rigid), contact(b), 0.);
        m.beam(
            p,
            q,
            if rigid { 0.097 } else { 0.036 },
            if rigid { 0.10 } else { 0.031 },
            0x725035,
        );
        if rigid {
            strip(
                m,
                a,
                b,
                x - 0.065,
                u - 0.065,
                contact(a) + 0.08,
                contact(b) + 0.08,
                0.13,
                0.,
                0xb3b7b0,
            )
        } else {
            let sag = |d: f32| {
                let t = d.rem_euclid(40.) / 40.;
                0.85 - 1.84 * t * (1. - t)
            };
            let r = p + Vec3::Y * sag(d);
            m.beam(r, q + Vec3::Y * sag(d + 5.), 0.031, 0.031, 0x413b34);
            m.beam(p, r, 0.021, 0.021, 0x51463a);
        }
        if support {
            let s = if k % 2 == 0 { -a.side } else { a.side };
            // Chungmuro's rigid conductor hangs directly from the vault.
            // Its spring is at 3.23 m and its crown at 6.89 m.
            let top = if vaulted {
                let t = (a.gap * 0.5) / (width(a) + 0.75);
                3.23 + (6.89 - 3.23) * (1. - t * t).sqrt()
            } else if indoor || station {
                6.59
            } else {
                7.08
            };
            let h = (top - contact(a) - if rigid { 0.06 } else { 0.87 }).max(0.1);
            block(m, a, [x, top - h * 0.5, 0.], [0.112, h, 0.128], 0x675245);
            for i in 1..4 {
                block(
                    m,
                    a,
                    [x, top - h * (i as f32) * 0.25, 0.],
                    [0.231, 0.055, 0.231],
                    0x6e4937,
                );
            }
            m.beam(a.at(x, top - h, 0.), p, 0.044, 0.044, STEEL);
            if !indoor && !station && k < 2 {
                m.beam(
                    p,
                    a.at(x + s * 2.62, contact(a) + 0.21, 0.),
                    0.062,
                    0.071,
                    STEEL,
                )
            }
        }
    }
    if !support || vaulted {
        return;
    }
    let w = width(a);
    if indoor || station {
        block(m, a, [mid, 6.60, 0.], [2. * w, 0.19, 0.22], STEEL);
        return;
    }
    for s in [-1., 1.] {
        let x = mid + s * (w - 0.38);
        block(m, a, [x, 0.26, 0.], [0.55, 1.57, 0.57], 0x7b766d);
        block(m, a, [x, 4.42, 0.], [0.263, 7.02, 0.259], 0xa2a69e);
        block(m, a, [x, 4.42, 0.], [0.17, 6.95, 0.282], 0x7f8984);
        for y in [1.27, 1.61, 1.95] {
            block(m, a, [x, y, 0.], [0.275, 0.17, 0.27], 0x33332f);
            block(m, a, [x, y + 0.162, 0.], [0.275, 0.145, 0.27], 0xe7ab29);
        }
        m.beam(
            a.at(x, 4.9, 0.),
            a.at(x - s * 1.39, 7.16, 0.),
            0.13,
            0.12,
            STEEL,
        );
    }
    if cantilever {
        for side in [-1., 1.] {
            block(
                m,
                a,
                [mid + side * (w - 1.9), 7.08, 0.],
                [3.4, 0.14, 0.15],
                STEEL,
            );
        }
        return;
    }
    for y in [7.08, 7.74] {
        block(m, a, [mid, y, 0.], [2. * w, 0.134, 0.14], 0x909a98);
    }
    for i in 0..10 {
        let p = mid - w + i as f32 * 0.2 * w;
        let (y, h) = if i % 2 == 0 {
            (7.11, 7.72)
        } else {
            (7.72, 7.11)
        };
        m.beam(
            a.at(p, y, 0.),
            a.at(p + w * 0.2, h, 0.),
            0.069,
            0.073,
            STEEL,
        );
    }
}
