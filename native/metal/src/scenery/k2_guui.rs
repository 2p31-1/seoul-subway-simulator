//! Guui (213). Commons: File:Seoul-metro-213-Guui-station-platform-20181122-094816.jpg
use super::{Frame, LIT, Mesh, REFLECT, TILE, block, circle_column, strip};
use crate::mesh::GLASS;

const PAINT: u32 = 0xc6c9ae;
const SASH: u32 = 0x484147;
const METAL: u32 = REFLECT | 0x989698;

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
    let x = |d: f32| edge + s * d;
    let at = |d, y, t| a.at(x(d), y, 0.).lerp(b.at(x(d), y, 0.), t);
    let wall = x(deck);
    let sill = floor + 1.;
    let head = sill + 1.76;
    let vent = head + 0.56;
    let lip = -0.4;
    let pitch = |d: f32| roof - 0.19 * (d - lip);
    let eave = pitch(deck);

    // Face the shared parapet; above the glass a cream header separates
    // the dark window frames from the horizontal ventilation blades.
    for (inset, low, high, finish) in [
        (0.025, floor, floor + 0.1, 0x383639),
        (0.025, floor + 0.1, sill, TILE | 0xe0e9d8),
        (0., sill, head, GLASS | 0xc7d9de),
        (0., head, vent, 0xf2e5cc),
        (0., vent, eave, 0x3d3435),
    ] {
        let u = wall - s * inset;
        strip(m, a, b, u, u, low, low, 0., high - low, finish);
    }
    for (y, w, h, finish) in [
        (sill, 0.2, 0.08, METAL),
        (head, 0.11, 0.08, SASH),
        (vent, 0.14, 0.08, PAINT),
    ] {
        m.beam(at(deck, y, 0.), at(deck, y, 1.), w, h, finish);
    }
    for i in 1..5 {
        let y = vent + (eave - vent) * i as f32 / 5.;
        let u = wall - s * 0.09;
        strip(m, a, b, u, u, y, y, s * 0.09, 0.046, 0x837973);
    }
    for i in 1..5 {
        let t = i as f32 / 5.;
        m.beam(at(deck, sill, t), at(deck, head, t), 0.055, 0.08, SASH);
    }
    block(
        m,
        a,
        [wall, (sill + eave) * 0.5, 0.],
        [0.19, eave - sill, 0.16],
        PAINT,
    );

    // Sloping charcoal sheets, pale transverse rafters and longitudinal
    // purlins. Thin tension rods cross in the plane under the rafters.
    strip(
        m,
        a,
        b,
        x(lip),
        x(lip),
        roof,
        roof,
        wall - x(lip),
        eave - roof,
        0x4b4848,
    );
    let column = 3.37;
    for d in [lip, 0.84, 2.1, column, 4.69, deck] {
        let y = pitch(d) - 0.06;
        m.beam(at(d, y, 0.), at(d, y, 1.), 0.09, 0.13, PAINT);
    }
    for t in [0., 0.5] {
        m.beam(
            at(lip, roof - 0.19, t),
            at(deck, eave - 0.19, t),
            0.12,
            0.17,
            PAINT,
        );
    }
    let cap = pitch(column) - 0.28;
    for t in [0., 1.] {
        m.beam(
            at(column, cap, t),
            at(deck, eave - 0.28, 1. - t),
            0.024,
            0.024,
            METAL,
        );
    }
    m.beam(at(column, cap, 0.), at(column, cap, 1.), 0.22, 0.25, PAINT);
    if post {
        let u = x(column);
        // The post beside the tiled stair enclosure has a round metal foot.
        let boot = 0.28;
        circle_column(m, a, u, floor, 0.28, boot, METAL);
        block(
            m,
            a,
            [u, floor + boot - 0.01, 0.],
            [0.56, 0.02, 0.56],
            METAL,
        );
        let h = cap - floor - boot;
        block(
            m,
            a,
            [u, floor + boot + h * 0.5, 0.],
            [0.49, h, 0.46],
            PAINT,
        );
        block(m, a, [u, cap - 0.17, 0.], [0.55, 0.28, 0.5], PAINT);
    }

    // Paired cool tubes over the boarding side, warmer along the windows.
    let light = pitch(0.84) - 0.34;
    m.beam(at(0.84, light, 0.), at(0.84, light, 1.), 0.32, 0.12, METAL);
    for d in [0.77, 0.91] {
        let y = light - 0.08;
        m.beam(at(d, y, 0.02), at(d, y, 0.98), 0.09, 0.05, LIT | 0xf4f7ff);
    }
    let tube = |t| at(deck - 0.055, vent - 0.16, t);
    m.beam(tube(0.06), tube(0.94), 0.11, 0.074, LIT | 0xfff4dd);
}
