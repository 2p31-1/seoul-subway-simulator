use super::*;

pub(super) fn bay(m: &mut Mesh, a: Frame, b: Frame, edge: f32, s: f32, deck: f32, roof: f32) {
    let x = |t: f32| edge + s * t;
    // Line only the underside of the canopy. Leave the opening above the doors clear.
    level(m, a, b, x(-0.38), x(deck + 0.28), roof - 0.04, 0x292932);
    block(
        m,
        a,
        [x(deck * 0.5), roof - 0.17, 2.5],
        [deck, 0.26, 0.12],
        0x45454b,
    );

    // Run the duct and raised-edge cable tray below the station crossbeams,
    // on the track side of the column line.
    let light = deck - 0.78;
    for (t, drop, width, height, color) in [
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
