use super::{Frame, LIT, Mesh, block, level, strip};

// K1 130 종로3가. Commons: Seoul-metro-130-Jongno-3ga-station-platform-20181126-075020.jpg
// Proportions estimated against the shared screen-door header and 5 m bay.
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
    let x = |inset: f32| edge + s * inset;
    let ceiling = (floor + 3.55).min(roof);
    let charcoal = 0x343039;
    let white = 0xe6e6e4;

    // Dark continuous light trough above the glass, then pale ceiling tiles
    // with a separate row of shorter recessed fixtures along the aisle.
    let panel = |m: &mut Mesh, l, r, y, color| level(m, a, b, x(l), x(r), y, color);
    let trough = deck.min(1.32);
    panel(m, 0.16, trough, ceiling, charcoal);
    panel(m, 0.47, 0.68, ceiling - 0.025, LIT | 0xf6f7ff);
    let header = x(0.16);
    strip(
        m,
        a,
        b,
        header,
        header,
        3.9,
        3.9,
        0.,
        ceiling - 3.9,
        0x402f35,
    );
    if deck > trough {
        panel(m, trough, deck, ceiling, 0xcecbc1);
        let joint = 0x938f87;
        for i in 1..8 {
            let l = trough + i as f32 * 0.625;
            if l + 0.016 < deck {
                panel(m, l, l + 0.016, ceiling - 0.01, joint);
            }
        }
        for i in 0..8 {
            block(
                m,
                a,
                [x((trough + deck) * 0.5), ceiling - 0.01, i as f32 * 0.625],
                [deck - trough, 0.012, 0.016],
                joint,
            );
        }
        if deck > 3.2 {
            for z in [1.25, 3.75] {
                let light = x(trough + 2.5 * 0.625);
                block(
                    m,
                    a,
                    [light, ceiling - 0.03, z],
                    [0.41, 0.04, 1.25],
                    charcoal,
                );
                block(
                    m,
                    a,
                    [light, ceiling - 0.06, z],
                    [0.34, 0.03, 1.17],
                    LIT | 0xfffaff,
                );
            }
        }
    }

    if post && deck > 3.7 {
        // Square white piers with dark skirting and charcoal wayfinding faces.
        let column = x(3.37);
        let height = ceiling - floor;
        block(
            m,
            a,
            [column, floor + height * 0.5, 0.],
            [0.58, height, 0.58],
            white,
        );
        block(
            m,
            a,
            [column, floor + 0.05, 0.],
            [0.60, 0.10, 0.60],
            0x252229,
        );
        for dir in [-1., 1.] {
            block(
                m,
                a,
                [column, floor + 1.17, dir * 0.30],
                [0.58, 2.14, 0.024],
                charcoal,
            );
            // Yellow exit strip above the orange and purple transfer markers.
            for (y, w, color) in [
                (1.7, 0.41, 0xe3b43f),
                (1.23, 0.09, 0xe96522),
                (0.98, 0.09, 0x8752a5),
            ] {
                block(
                    m,
                    a,
                    [column + dir * (w - 0.48) * 0.5, floor + y, dir * 0.32],
                    [w, 0.09, 0.02],
                    color,
                );
            }
        }
    }
}
