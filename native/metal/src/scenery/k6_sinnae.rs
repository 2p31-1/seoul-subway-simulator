use super::*;

pub(super) fn bay(m: &mut Mesh, a: Frame, b: Frame, edge: f32, s: f32, deck: f32, roof: f32) {
    let x = |t: f32| edge + s * t;
    // SinnaeStationLine6Platform.jpg (2020-03-28): the bright edge is
    // suspended from the canopy; daylight is still visible over the doors.
    level(m, a, b, x(-0.38), x(deck + 0.28), roof - 0.04, 0x292932);
    block(
        m,
        a,
        [x(deck * 0.5), roof - 0.17, 2.5],
        [deck, 0.26, 0.12],
        0x45454b,
    );

    // Keep the continuous edge diffuser clear of the signs (their nearest
    // end is 0.325 m inboard) and separate from the short wall-side lamps.
    let edge_light = 0.16;
    let light = deck - 0.78;
    for (t, drop, width, height, color) in [
        (edge_light, 0.96, 0.28, 0.14, 0x55585c),
        (edge_light, 1.11, 0.25, 0.16, LIT | 0xfffef7),
        (edge_light, 1.21, 0.28, 0.04, 0x999fa1),
        (1.65, 0.72, 0.68, 0.28, 0x747e80),
        (2.53, 0.81, 0.46, 0.05, 0xa99e88),
        (2.32, 0.73, 0.04, 0.11, 0x918873),
        (2.74, 0.73, 0.04, 0.11, 0x918873),
        (4.21, 0.63, 0.09, 0.09, 0x777e80),
        (4.38, 0.63, 0.09, 0.09, 0x777e80),
        (light, 0.61, 0.15, 0.12, 0x77777a),
    ] {
        m.beam(
            a.at(x(t), roof - drop, 0.),
            b.at(x(t), roof - drop, 0.),
            width,
            height,
            color,
        );
    }
    for (t, bottom) in [
        (edge_light, 0.89),
        (1.19, 0.89),
        (2.87, 0.89),
        (4.21, 0.59),
        (4.38, 0.59),
        (light, 0.59),
    ] {
        block(
            m,
            a,
            [x(t), roof - bottom * 0.5, 2.5],
            [0.032, bottom, 0.032],
            STEEL,
        );
    }
    block(m, a, [x(2.03), roof - 0.89, 2.5], [1.82, 0.06, 0.09], STEEL);

    // The galvanized duct has transverse flanges between the trapeze
    // supports. The narrower sand-coloured tray has closely spaced ribs.
    for z in [1.25, 3.75] {
        block(
            m,
            a,
            [x(1.65), roof - 0.72, z],
            [0.74, 0.34, 0.055],
            0xb6bfbd,
        );
    }
    for i in 0..10 {
        block(
            m,
            a,
            [x(2.53), roof - 0.85, 0.25 + i as f32 * 0.5],
            [0.46, 0.03, 0.055],
            0xd1c7b2,
        );
    }

    // Short paired fluorescent tubes along the wall rather than a luminous fascia.
    block(
        m,
        a,
        [x(light), roof - 0.73, 2.5],
        [0.29, 0.12, 1.52],
        0xb4b3ad,
    );
    for t in [light - 0.065, light + 0.065] {
        block(
            m,
            a,
            [x(t), roof - 0.82, 2.5],
            [0.065, 0.06, 1.39],
            LIT | 0xfffcef,
        );
    }
}
