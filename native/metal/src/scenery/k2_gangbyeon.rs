//! Gangbyeon (K2 214), platform interior, 21 November 2018.
//! https://commons.wikimedia.org/wiki/File:Seoul-metro-214-Gangbyeon-station-platform-20181121-163702.jpg
use super::{Frame, LIT, Mesh, REFLECT, TILE, block, circle_column, offset, strip};
use crate::mesh::GLASS;

const IRON: u32 = 0x716e69;
const SASH: u32 = 0x413e43;

pub(super) fn bay(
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
    let wall = edge + s * deck;
    let run = |m: &mut Mesh, x, y, w, h, color| {
        m.beam(a.at(x, y, 0.), b.at(x, y, 0.), w, h, color);
    };

    // Face the shared low wall with pale tile, then a dark sill, tall
    // narrow lights and a white boxed header rolling back at the top.
    let sill = floor + 1.06;
    let head = roof - 1.26;
    let face = wall - s * 0.035;
    strip(m, a, b, face, face, floor, floor, 0., 1.06, TILE | 0xd5d3d0);
    run(m, face, floor + 0.045, 0.09, 0.09, SASH);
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
        GLASS | 0xc6deea,
    );
    for y in [sill, head] {
        run(m, wall, y, 0.16, 0.085, SASH);
    }
    for i in 0..7 {
        let point = |y| a.at(wall, y, 0.).lerp(b.at(wall, y, 0.), i as f32 / 7.);
        m.beam(point(sill), point(head), 0.075, 0.075, SASH);
    }
    let panel = wall - s * 0.1;
    strip(m, a, b, panel, panel, head, head, 0., 0.78, 0xe2dfdf);
    let bend = head + 0.78;
    strip(m, a, b, panel, panel, bend, bend, s * 0.1, 0.14, 0xccc9cb);
    run(m, wall, roof - 0.17, 0.18, 0.34, 0x484348);

    // Each platform owns half of the continuous dark train shed.
    let ridge = offset(a) * 0.5;
    let span = ridge - wall;
    let top = |t: f32| roof + 1.05 * t;
    strip(m, a, b, wall, wall, roof, roof, span, 1.05, 0x393942);
    let tie = roof - 0.19;
    let node = |i: i32| {
        let t = i as f32 / 8.;
        let y = if i % 2 == 0 { tie } else { top(t) - 0.09 };
        a.at(wall + span * t, y, 0.)
    };
    m.beam(node(0), node(8), 0.14, 0.16, IRON);
    for i in 0..8 {
        m.beam(node(i), node(i + 1), 0.08, 0.085, IRON);
        if i % 2 == 1 {
            let t = i as f32 / 8.;
            run(m, wall + span * t, top(t) - 0.08, 0.1, 0.16, IRON);
        }
    }
    let light = edge + s * 0.52;
    run(m, light, tie - 0.13, 0.29, 0.11, 0x88878a);
    for dx in [-0.063, 0.063] {
        run(m, light + dx, tie - 0.21, 0.084, 0.06, LIT | 0xf5f7ff);
    }

    // In the 2018 window row only the polished boot is round. The exposed
    // flanges continue past the blue paint line to the roof tie.
    let pier = wall - s * 0.35;
    let boot = REFLECT | 0xc4c3cb;
    circle_column(m, a, pier, floor, 0.26, 0.34, boot);
    block(m, a, [pier, floor + 0.33, 0.], [0.52, 0.02, 0.52], boot);
    for (lo, hi, color) in [
        (floor + 0.34, tie - 0.68, 0x829eac),
        (tie - 0.68, tie, 0xaaa9a1),
    ] {
        let y = (lo + hi) * 0.5;
        block(m, a, [pier, y, 0.], [0.32, hi - lo, 0.03], color);
        for dx in [-0.175, 0.175] {
            block(m, a, [pier + dx, y, 0.], [0.03, hi - lo, 0.30], color);
        }
    }
    if post {
        // Keep the secondary row on the shared nameplate axis.
        let x = edge + s * 3.37;
        circle_column(m, a, x, floor, 0.26, 0.34, boot);
        circle_column(m, a, x, floor + 0.34, 0.23, tie - floor - 1.02, 0x829eac);
        circle_column(m, a, x, tie - 0.68, 0.23, 0.68, 0xaaa9a1);
    }
}
