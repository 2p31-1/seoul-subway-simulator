//! I201/I202: Commons Q20823454_Geomdan_Oryu_A02.jpg and
//! Q20823455_Wangil_A02.jpg, 2016-08-08. Estimated rib and glazing spacing.
use super::{Frame, LIT, Mesh, block, strip};
use crate::mesh::GLASS;

pub(super) const LIGHT_RAIL: f32 = 5.35;
const FRAME: u32 = 0xadb1ae;

fn profile(gap: f32, deck: f32) -> [(f32, f32); 7] {
    [
        (-1.61 - gap * 0.5, 6.95),
        (-0.7, 6.95),
        (1.2, 6.95),
        (2.8, 6.8),
        (4.3, 6.42),
        (5.45, 5.72),
        (deck, 4.8),
    ]
}

pub(super) fn end_wall(m: &mut Mesh, f: Frame, edge: f32, s: f32, deck: f32, floor: f32) {
    // Close only the platform, keeping the running track unobstructed.
    let at = |u, y| f.at(edge + s * u, y, 0.);
    let mut left = 0.16;
    let mut height = 6.95;
    for (right, top) in profile(f.gap, deck).into_iter().skip(2) {
        let p = at(left, height);
        let q = at(right, top);
        m.quad(at(left, floor), p, q, at(right, floor), GLASS | 0xc9dfe1);
        m.beam(p, q, 0.13, 0.14, FRAME);
        m.beam(at(right, floor), q, 0.09, 0.09, FRAME);
        left = right;
        height = top;
    }
    for y in [3.38, 4.8] {
        m.beam(at(0.16, y), at(deck, y), 0.09, 0.09, FRAME);
    }
}

pub(super) fn bay(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    edge: f32,
    s: f32,
    deck: f32,
    floor: f32,
    _roof: f32,
    _post: bool,
) {
    // Each face extends from the centre of the track pair to its outer
    // window wall. The translucent strip follows the screen-door line.
    let x = |u: f32| edge + s * u;
    let at = |u, y, t| a.at(x(u), y, 0.).lerp(b.at(x(u), y, 0.), t);
    let profile = profile(a.gap, deck);
    for (i, [(u, y), (v, z)]) in profile.array_windows::<2>().copied().enumerate() {
        let tint = if i == 1 { GLASS | 0xddeff6 } else { 0xbfc1bc };
        strip(m, a, b, x(u), x(u), y, y, s * (v - u), z - y, tint);
        for t in [0., 0.5] {
            m.beam(at(u, y, t), at(v, z, t), 0.12, 0.17, FRAME);
        }
        m.beam(at(v, z, 0.), at(v, z, 1.), 0.09, 0.11, FRAME);
    }
    let sill = floor + 1.;
    strip(
        m,
        a,
        b,
        x(deck),
        x(deck),
        sill,
        sill,
        0.,
        4.8 - sill,
        GLASS | 0xa6c6d0,
    );
    for t in [0., 0.25, 0.5, 0.75] {
        m.beam(at(deck, sill, t), at(deck, 4.8, t), 0.09, 0.09, FRAME);
    }
    m.beam(at(deck, 3.38, 0.), at(deck, 3.38, 1.), 0.08, 0.09, FRAME);
    // The two carriers anchor the shared sign's rods (1.89 ± 1.04 m).
    for (u, top) in [(0.85, 6.95), (2.93, 6.77)] {
        m.beam(
            at(u, LIGHT_RAIL, 0.),
            at(u, LIGHT_RAIL, 1.),
            0.09,
            0.09,
            FRAME,
        );
        m.beam(at(u, LIGHT_RAIL, 0.), at(u, top, 0.), 0.04, 0.04, FRAME);
    }
    block(
        m,
        a,
        [x(2.93), LIGHT_RAIL - 0.07, 2.5],
        [0.16, 0.06, 4.72],
        LIT | 0xf5fffc,
    );
}
