use super::{Frame, GRANITE, LIT, Mesh, STEEL, block, level, strip};

// 131 종각 — Commons: Seoul-metro-131-Jonggak-station-platform-20181125-171906.jpg
// Repeat finishes and fittings, not the stairs and exit signs at the photographed bay.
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
    let band = |m: &mut Mesh, inset, y, h, color| {
        strip(m, a, b, x(inset), x(inset), y, y, 0., h, color);
    };
    // Passenger face only; the shared screen doors supply the glazing and jambs.
    band(m, 0.24, 3.45, 0.45, 0xf7f8fa);
    band(m, 0.25, 3.55, 0.028, 0x243d77);
    band(m, 0.25, 3.45, 0.035, 0x414449);

    // Grey paving below the shared tactile strips, buff stone over dark skirting.
    let ceiling = (floor + 3.6).min(roof);
    let height = ceiling - floor;
    level(m, a, b, x(0.23), x(deck), floor + 0.007, GRANITE | 0x969696);
    band(m, deck - 0.08, floor, height, GRANITE | 0xc7bda5);
    band(m, deck - 0.1, floor, 0.16, 0x29242a);
    for z in [0., 1.25, 2.5, 3.75] {
        block(
            m,
            a,
            [x(deck - 0.09), floor + 0.5 * height, z],
            [0.012, height, 0.012],
            0x756d60,
        );
    }
    let course = height / 5.;
    for i in 1..5 {
        band(m, deck - 0.09, floor + course * i as f32, 0.012, 0x756d60);
    }

    // Exposed services and paired fluorescent tubes below a dark ceiling.
    level(m, a, b, x(0.24), x(deck), ceiling, 0x343336);
    for inset in [0.5, 1.96, 2.12, 2.24] {
        band(m, inset, ceiling - 0.17, 0.17, STEEL);
        level(m, a, b, x(inset), x(inset + 0.07), ceiling - 0.17, STEEL);
    }
    for inset in [1.22, deck - 0.92] {
        let y = ceiling - 0.35;
        for z in [0.5, 4.5] {
            block(m, a, [x(inset), y + 0.18, z], [0.024, 0.36, 0.024], STEEL);
        }
        block(m, a, [x(inset), y, 2.5], [0.24, 0.055, 4.95], 0x56565b);
        for offset in [-0.055, 0.055] {
            block(
                m,
                a,
                [x(inset + offset), y - 0.05, 2.5],
                [0.045, 0.045, 4.86],
                LIT | 0xf9faff,
            );
        }
    }

    if post {
        // Keep the shared nameplate clear of the stone courses. The surface
        // conduit runs down the end face rather than the track-facing side.
        let column = x(3.37);
        let mid = floor + height * 0.5;
        block(m, a, [column, mid, 0.], [0.58, height, 0.62], 0x665d50);
        for i in 0..5 {
            block(
                m,
                a,
                [column, floor + (i as f32 + 0.5) * course, 0.],
                [0.6, course - 0.012, 0.64],
                GRANITE | 0xbeb197,
            );
        }
        block(m, a, [column, mid, 0.34], [0.028, height, 0.028], STEEL);
        for h in [0.32, 1.42, 2.52] {
            block(
                m,
                a,
                [column, floor + h, 0.34],
                [0.056, 0.025, 0.04],
                0x616263,
            );
        }
    }
}
