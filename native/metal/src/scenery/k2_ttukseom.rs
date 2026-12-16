//! Ttukseom (210), platform interior, 22 November 2018:
//! https://commons.wikimedia.org/wiki/File:Seoul-metro-210-Ttukseom-station-platform-20181122-092930.jpg
use super::{Frame, GRANITE, LIT, Mesh, TILE, block, strip};
use crate::mesh::GLASS;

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
    let x = |t: f32| edge + s * t;
    let wall = x(deck);
    let sill = floor + 1.;
    let eave = roof - 1.65;
    let head = eave - 0.62;
    let steel = 0xc9c2ac;
    let frame = 0x625f59;
    let band = |m: &mut Mesh, inset, y, h, color| {
        let u = wall - s * inset;
        strip(m, a, b, u, u, y, y, 0., h, color);
    };

    // Face the shared knee wall in pale green tile below the projecting sill.
    band(m, 0.025, floor, 0.09, 0x605657);
    band(m, 0.025, floor + 0.09, 0.91, TILE | 0xd3dfc5);
    let rail = |m: &mut Mesh, t, y, w, h, color| {
        m.beam(a.at(x(t), y, 0.), b.at(x(t), y, 0.), w, h, color);
    };
    rail(m, deck - 0.08, sill, 0.25, 0.07, 0xaba69c);
    band(m, 0., sill, head - sill, GLASS | 0xc3d8df);
    band(m, 0., head, eave - head, frame);
    for i in 0..5 {
        band(m, 0.045, head + i as f32 * 0.12, 0.055, 0x928b80);
    }
    for z in [1., 2., 3., 4.] {
        block(
            m,
            a,
            [wall, (sill + eave) * 0.5, z],
            [0.11, eave - sill, 0.065],
            frame,
        );
    }

    // Dark sheet roof with a daylight strip toward the tracks. Follow the
    // same pitch for the purlins and the exposed, flanged transverse rafters.
    let pitch = |t: f32| roof - (roof - eave) * t / deck;
    for (l, r, color) in [(-0.4, 0.62, GLASS | 0xd9e6eb), (0.62, deck + 0.2, 0x505457)] {
        let y = pitch(l);
        strip(m, a, b, x(l), x(l), y, y, s * (r - l), pitch(r) - y, color);
    }
    for t in [-0.4, 0.62, 2., 3.37, 4.7, deck] {
        rail(m, t, pitch(t) - 0.05, 0.09, 0.11, 0x999689);
    }
    let joint = |t, drop| a.at(x(t), pitch(t) - drop, 0.);
    for (drop, w, h) in [(0.11, 0.23, 0.04), (0.26, 0.08, 0.3), (0.41, 0.23, 0.04)] {
        m.beam(joint(-0.4, drop), joint(deck, drop), w, h, steel);
    }
    let jamb = deck - 0.13;
    block(
        m,
        a,
        [x(jamb), (sill + eave) * 0.5, 0.],
        [0.25, eave - sill, 0.29],
        0xe0dac2,
    );
    m.beam(
        joint(jamb, 0.91),
        joint(jamb - 0.78, 0.41),
        0.16,
        0.16,
        steel,
    );
    if post {
        let column = x(3.37);
        let top = pitch(3.37) - 0.3;
        block(
            m,
            a,
            [column, (floor + top) * 0.5, 0.],
            [0.56, top - floor, 0.55],
            0xd6d0bd,
        );
        block(
            m,
            a,
            [column, floor + 0.29, 0.],
            [0.59, 0.58, 0.58],
            GRANITE | 0x98918b,
        );
    }

    // Suspended aisle lighting and the angled box fixtures by the windows.
    let light = pitch(1.76) - 0.58;
    rail(m, 1.76, light, 0.2, 0.09, 0x757475);
    rail(m, 1.76, light - 0.055, 0.16, 0.035, LIT | 0xfff9e9);
    block(m, a, [x(1.76), light + 0.1, 0.], [0.035, 0.2, 0.035], frame);
    let mount = joint(jamb - 0.39, 0.66);
    let face = mount - (a.up + a.r * s) * 0.15;
    m.beam(mount, face, 0.46, 0.3, 0x797875);
    m.beam(
        face,
        face - (a.up + a.r * s) * 0.02,
        0.39,
        0.24,
        LIT | 0xe9ece4,
    );
}
