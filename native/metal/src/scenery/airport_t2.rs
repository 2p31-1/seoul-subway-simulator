//! A11. Commons Q31178924_ICN_Terminal_2_02.jpg (2018-08-04).
//! Suspended panels below the structural tunnel roof, one half per face.
use super::{Frame, LIT, Mesh, REFLECT, circle_column, level, strip};

pub(super) const SOFFIT: f32 = 1.13 + 3.87;
pub(super) const RADIUS: f32 = 0.46;

pub(super) fn bay(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    edge: f32,
    s: f32,
    deck: f32,
    floor: f32,
    _roof: f32,
    post: bool,
) {
    let x = |u: f32| edge + s * u;
    let panel = x(0.16);
    // Extend the shared screen-door header up to the ceiling without
    // lowering the tunnel over either track.
    strip(
        m,
        a,
        b,
        panel,
        panel,
        3.9,
        3.9,
        0.,
        SOFFIT - 3.9,
        REFLECT | 0xb7bcbe,
    );
    level(m, a, b, panel, x(deck), SOFFIT, 0xe6e7e4);
    let at = |u, t| {
        a.at(x(u), SOFFIT - 0.012, 0.)
            .lerp(b.at(x(u), SOFFIT - 0.012, 0.), t)
    };
    for i in 0..4 {
        let u = 0.16 + (deck - 0.16) * i as f32 / 4.;
        m.beam(at(u, 0.), at(u, 1.), 0.015, 0.012, 0x979da0);
        let t = i as f32 / 4.;
        m.beam(at(0.16, t), at(deck, t), 0.015, 0.012, 0x979da0);
        if i % 2 == 0 {
            m.beam(at(0.46, t), at(deck * 0.62, t), 0.12, 0.04, LIT | 0xf3faff);
        }
    }
    if post {
        let axis = x(deck * 0.72);
        circle_column(m, a, axis, floor, RADIUS, SOFFIT - floor, 0xf3f3ee);
        circle_column(m, a, axis, floor, RADIUS + 0.01, 0.11, REFLECT | 0x878c8d);
        for h in [1., 2., 3., 3.81] {
            circle_column(m, a, axis, floor + h, RADIUS + 0.005, 0.015, 0x939696);
        }
    }
}
