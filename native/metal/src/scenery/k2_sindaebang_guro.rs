//! Outer windows and train sheds, looking along the platform with the doors on the left.
//! https://commons.wikimedia.org/wiki/File:20260730_신대방역_승강장.jpg
//! https://commons.wikimedia.org/wiki/File:20250730_구로디지털단지역_승강장.jpg
use super::{Frame, LIT, Mesh, TILE, circle_column, strip};
use crate::mesh::GLASS;

pub(super) fn pitch(roof: f32, deck: f32, d: f32) -> f32 {
    roof - 0.84 + 0.31 * (deck - d)
}

pub(super) fn bay<const GURO: bool>(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    edge: f32,
    s: f32,
    deck: f32,
    floor: f32,
    roof: f32,
    post: bool,
) {
    let x = |d| edge + s * d;
    let top = |d| pitch(roof, deck, d);
    let run = |m: &mut Mesh, d, y, w, h, color| {
        m.beam(a.at(x(d), y, 0.), b.at(x(d), y, 0.), w, h, color);
    };
    let wall = x(deck);
    let sill = floor + 1.;
    let eave = top(deck);
    let head = eave - if GURO { 1.23 } else { 0.76 };
    let steel = if GURO { 0x397459 } else { 0xbab6a5 };
    let sash = if GURO { 0x725f55 } else { 0xc8c1b9 };
    let panel = if GURO { 0x98a19b } else { 0xd7bfb6 };
    let face = wall - s * 0.035;
    strip(m, a, b, face, face, floor, floor, 0., 1., TILE | panel);
    strip(
        m,
        a,
        b,
        wall,
        wall,
        sill,
        sill,
        0.,
        head - sill,
        GLASS | 0xd4e6eb,
    );
    run(m, deck - 0.06, sill, 0.24, 0.09, sash);
    run(m, deck, sill + 0.64, 0.1, 0.06, sash);
    for i in 0..4 {
        let at = |y| a.at(wall, y, 0.).lerp(b.at(wall, y, 0.), i as f32 / 4.);
        m.beam(at(sill), at(head), 0.075, 0.075, sash);
    }
    strip(
        m,
        a,
        b,
        wall,
        wall,
        head,
        head,
        0.,
        eave - head,
        if GURO { 0x423b38 } else { panel },
    );
    if GURO {
        // Deep brown ventilation blades over the smaller window lights.
        for i in 0..10 {
            run(
                m,
                deck - 0.045,
                head + 0.065 + i as f32 * 0.12,
                0.1,
                0.075,
                sash,
            );
        }
    }
    run(m, deck, head, 0.16, 0.1, sash);

    // Split at the track centre; both halves follow the same ridge on curves.
    let ridge = -1.61 - a.gap * 0.5;
    let light = if GURO { (0.8, 2.96) } else { (1.7, 4.48) };
    let sheet = if GURO { 0x43454a } else { 0x998f82 };
    for (l, r, color) in [
        (ridge, light.0, sheet),
        (light.0, light.1, GLASS | 0xf5edcd),
        (light.1, deck, sheet),
    ] {
        strip(
            m,
            a,
            b,
            x(l),
            x(l),
            top(l),
            top(l),
            s * (r - l),
            top(r) - top(l),
            color,
        );
    }
    // Only one half owns the shared longitudinal ridge beam.
    if s > 0. {
        run(m, ridge, top(ridge) - 0.065, 0.13, 0.14, steel);
    }
    for d in [-1.4, light.0, light.1, deck] {
        run(m, d, top(d) - 0.065, 0.13, 0.14, steel);
    }
    let joint = |d, drop| a.at(x(d), top(d) - drop, 0.);
    m.beam(joint(ridge, 0.16), joint(deck, 0.16), 0.2, 0.32, steel);
    if !GURO {
        // Sindaebang's open triangular web under the pale rafters.
        let node = |i| {
            let d = ridge + (deck - ridge) * i as f32 / 10.;
            joint(d, if i % 2 == 0 { 0.78 } else { 0.23 })
        };
        m.beam(node(0), node(10), 0.11, 0.11, steel);
        for i in 0..10 {
            m.beam(node(i), node(i + 1), 0.075, 0.075, steel);
        }
    }
    // Keep the aisle clear: support the rafters at the window line.
    let pier = deck - 0.28;
    if post {
        circle_column(m, a, x(pier), floor, 0.26, eave - floor, panel);
        m.beam(
            a.at(x(pier), eave - 1.16, 0.),
            joint(pier - 1.23, 0.23),
            0.16,
            0.19,
            steel,
        );
    }
    for d in [0.38, 3.74] {
        let y = top(d) - 1.03;
        m.beam(joint(d, 0.2), joint(d, 1.03), 0.04, 0.04, steel);
        run(m, d, y, 0.19, 0.12, 0x58595a);
        run(m, d, y - 0.08, 0.13, 0.05, LIT | 0xfff9eb);
    }
}
