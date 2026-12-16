//! Gojan (K253): https://commons.wikimedia.org/wiki/File:230909_고잔역_승강장.jpg
use super::{Frame, LIT, Mesh, level, strip};
use crate::mesh::GLASS;

const GREEN: u32 = 0x27594b;
const OPAL: u32 = 88 << 24;

// Distance from boarding edge, height above rail. A narrow clear band sits
// between the louvred sill and the frosted, inward-curving upper lights.
const PROFILE: [(f32, f32); 8] = [
    (6.01, 2.61),
    (5.97, 3.64),
    (5.75, 4.62),
    (5.28, 5.54),
    (4.56, 6.24),
    (3.65, 6.77),
    (2.56, 7.08),
    (1.16, 7.28),
];

pub(super) fn bay(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    edge: f32,
    side: f32,
    floor: f32,
    post: bool,
    last: bool,
) {
    let x = |d| edge + side * d;
    level(m, a, b, edge, x(6.01), -1.45, 0x777770);
    strip(
        m,
        a,
        b,
        x(6.01),
        x(6.01),
        -1.47,
        -1.47,
        0.,
        floor + 2.47,
        0x939c90,
    );
    strip(
        m,
        a,
        b,
        x(6.),
        x(6.),
        floor + 1.,
        floor + 1.,
        0.,
        0.48,
        GLASS | 0x9fbeab,
    );
    for j in 0..9 {
        let y = floor + 0.09 + j as f32 * 0.11;
        m.beam(
            a.at(x(5.98), y, 0.),
            b.at(x(5.98), y, 0.),
            0.07,
            0.045,
            GREEN,
        );
    }
    // Each flank owns half of the skylight. The crown clears the 6.695 m
    // overhead crossbar even at the bottom of the steel rib.
    let crown = (-1.61 - a.gap * 0.5, 7.52);
    let mut prev = (6.01, floor);
    for (i, next) in PROFILE.into_iter().chain([crown]).enumerate() {
        let p = |f: Frame, (d, y): (f32, f32)| f.at(x(d), y, 0.);
        let (l, r) = (p(a, prev), p(a, next));
        let (u, v) = (p(b, prev), p(b, next));
        if i > 0 {
            let panel = if i >= 7 {
                GLASS | 0x81c6ac
            } else {
                OPAL | 0x7abc83
            };
            m.quad(l, r, v, u, panel);
        }
        m.beam(r, v, 0.12, 0.12, GREEN);
        m.beam(l, r, 0.16, 0.18, GREEN);
        m.beam(l.lerp(u, 0.5), r.lerp(v, 0.5), 0.078, 0.09, GREEN);
        if last {
            m.beam(u, v, 0.16, 0.18, GREEN);
        }
        prev = next;
    }
    if post || last {
        let f = if last { b } else { a };
        let foot = f.at(x(3.37), floor, 0.);
        let knee = f.at(x(3.92), 3.43, 0.);
        m.beam(foot, knee, 0.44, 0.41, GREEN);
        m.beam(knee, f.at(x(3.65), 6.77, 0.), 0.44, 0.41, GREEN);
        m.beam(knee, f.at(x(5.28), 5.54, 0.), 0.23, 0.25, GREEN);
    }
    let lamp = x(1.16);
    m.beam(
        a.at(lamp, 7.15, 0.),
        b.at(lamp, 7.15, 0.),
        0.15,
        0.14,
        LIT | 0xe9ffef,
    );
}
