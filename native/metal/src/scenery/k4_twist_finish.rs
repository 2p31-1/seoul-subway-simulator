//! Cab-side bore between the K4 noses. Reference: Seoul Metro photograph
//! https://www.segye.com/content/image/2018/04/17/20180417521089.jpg
//! The camera direction is unknown. Lamp side (driver's left in each bore),
//! section dimensions, equipment spacing and bracket geometry are estimates.
use super::{CAST, LIT, block, level, shade, strip};
use crate::mesh::Mesh;
use crate::route::{Frame, Route};
use std::f32::consts::PI;

pub(super) const HALF: f32 = 2.65 + 0.44;
pub(super) const SPRING: f32 = 2.4;
pub(super) const RISE: f32 = 4.43;

// Shared with the headwall and the short view down the other bore.
pub(super) fn arch(c: f32, k: f32) -> (f32, f32) {
    let t = PI * k / 10.;
    (c + HALF * t.cos(), SPRING + RISE * t.sin())
}

fn lining(m: &mut Mesh, a: Frame, b: Frame, i: i32) {
    // Tint at shared section boundaries, not per panel: falloff away from
    // the lamps should stay continuous as the streamed window moves.
    let tint = |x: f32, y: f32, index: i32| {
        let near = if index.rem_euclid(3) == 0 { 1. } else { 0.18 };
        let light = (1. - x / HALF) * 0.5 * (1. - (y - SPRING).abs() / RISE);
        CAST | shade(0xb3afa5, 0.69 + near * light * 0.48)
    };
    let mut panel = |(x, y): (f32, f32), (u, v): (f32, f32)| {
        m.tinted_quad(
            [
                a.at(x, y, 0.),
                b.at(x, y, 0.),
                b.at(u, v, 0.),
                a.at(u, v, 0.),
            ],
            [
                tint(x, y, i),
                tint(x, y, i + 1),
                tint(u, v, i + 1),
                tint(u, v, i),
            ],
        );
    };
    panel((HALF, -0.65), arch(0., 0.));
    for k in 0..10 {
        panel(arch(0., k as f32), arch(0., (k + 1) as f32));
    }
    panel(arch(0., 10.), (-HALF, -0.65));
    // The shared track base stops 44 cm short of the lining on each side.
    for s in [-1., 1.] {
        level(m, a, b, s * 2.65, s * HALF, -0.65, CAST | 0x716d64);
    }
}

fn services(m: &mut Mesh, a: Frame, b: Frame, i: i32) {
    // Low cable troughs, lamp feed and a thinner service run opposite.
    for s in [-1., 1.] {
        let x = s * (HALF - 0.15);
        strip(m, a, b, x, x, 0.52, 0.52, 0., 0.12, 0x343838);
        level(m, a, b, x, s * HALF, 0.64, 0x555753);
    }
    for (x, y) in [(-3.03, 1.81), (-3.03, 1.88), (3.03, 1.24)] {
        strip(m, a, b, x, x, y, y, 0., 0.033, 0x393c39);
    }
    if i.rem_euclid(3) == 0 {
        block(m, a, [-2.98, 2.14, 0.], [0.22, 0.2, 1.5], 0x545959);
        block(m, a, [-2.85, 2.13, 0.], [0.07, 0.13, 1.38], LIT | 0xe5faff);
        block(m, a, [-3.02, 1.96, 0.], [0.08, 0.21, 0.07], 0x454846);
    }
    if i.rem_euclid(6) == 2 {
        block(m, a, [2.98, 1.28, 0.], [0.22, 0.31, 0.36], 0x78776e);
        block(m, a, [3.01, 0.88, 0.], [0.05, 0.5, 0.06], 0x444641);
    }
}

fn conductor(m: &mut Mesh, a: Frame, b: Frame, i: i32, change_at: f32) {
    if a.wire <= 0. || b.wire <= 0. {
        return;
    }
    // Seoul Metro quotes 66–70 m for an FRP separator (Segye, 2018-04-21).
    // Estimate 14 five-metre spans around the route's electrical midpoint,
    // not the geometric crossing. Keep the shared contact height at both ends.
    let centre = (change_at / 5.).round() as i32;
    let neutral = (-7..7).contains(&(i - centre));
    let contact = if neutral { 0xccc4a4 } else { 0x725035 };
    let p = a.at(0., a.wire, 0.);
    let q = b.at(0., b.wire, 0.);
    m.beam(p, q, 0.097, 0.1, contact);
    let spine = if neutral { 0x9a8968 } else { 0x94958e };
    m.beam(p + a.up * 0.09, q + b.up * 0.09, 0.16, 0.08, spine);
    if neutral {
        // Dark parallel carrier and short transverse ties above the runner.
        m.beam(
            a.at(-0.44, a.wire + 0.24, 0.),
            b.at(-0.44, b.wire + 0.24, 0.),
            0.14,
            0.13,
            0x373c3d,
        );
    }
    let h = a.wire + 0.16;
    if neutral || i == centre + 7 {
        block(m, a, [-0.22, h, 0.], [0.62, 0.08, 0.13], 0x555958);
        if (i - centre).abs() == 7 {
            block(m, a, [0., h, 0.], [0.27, 0.18, 0.56], 0x837357);
        }
    }
    if i.rem_euclid(3) != 0 {
        return;
    }
    if neutral {
        // Horizontal ribbed insulator on the right haunch, as in the photo.
        let (x, y) = arch(0., 2.);
        let joint = a.at(1.37, h + 0.12, 0.);
        m.beam(a.at(x, y, 0.), joint, 0.12, 0.15, 0x514b42);
        m.beam(a.at(0., h + 0.12, 0.), joint, 0.09, 0.09, 0x5c4132);
        for n in 0..8 {
            block(
                m,
                a,
                [0.43 + n as f32 * 0.1, h + 0.12, 0.],
                [0.047, 0.21, 0.21],
                0x704b39,
            );
        }
    }
    let top = SPRING + RISE;
    let drop = top - h;
    if drop > 0. {
        block(m, a, [0., top - 0.1, 0.], [1.04, 0.11, 0.18], 0x494b49);
        block(m, a, [0., h + drop * 0.5, 0.], [0.08, drop, 0.09], 0x58544e);
        for k in 1..=3 {
            block(
                m,
                a,
                [0., h + drop * k as f32 / 5., 0.],
                [0.2, 0.045, 0.2],
                0x754e38,
            );
        }
        block(m, a, [0., h, 0.], [0.25, 0.1, 0.26], 0x555958);
    }
}

/// Replaces the generic tunnel and overhead only; the caller owns the bed.
pub(super) fn draw(m: &mut Mesh, route: &Route, a: Frame, b: Frame, i: i32) {
    let Some(t) = route.twist else { return };
    lining(m, a, b, i);
    services(m, a, b, i);
    conductor(m, a, b, i, t.change_at);
}
