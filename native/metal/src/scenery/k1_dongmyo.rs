use super::{Frame, LIT, Mesh, STEEL, block, circle_column, level, strip};

// Commons: Seoul-metro-127-Dongmyo-station-platform-20181125-170430.jpg
// Estimate the soffit and cladding proportions from the adjacent PSD header.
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
    let ceiling = roof.min(floor + 3.26);
    let joint = 0x686568;
    if post {
        let column = x(3.37);
        let base = floor + 0.11;
        let seam = floor + 1.86;
        circle_column(m, a, column, floor, 0.55, base - floor, STEEL);
        circle_column(m, a, column, base, 0.56, ceiling - base, 0xf0eee9);
        circle_column(m, a, column, seam, 0.565, 0.019, joint);
        // The longitudinal seam sits on the flat face of the ten-sided wrap.
        for z in [-0.535, 0.535] {
            block(
                m,
                a,
                [column, (base + ceiling) * 0.5, z],
                [0.016, ceiling - base, 0.012],
                joint,
            );
        }
    }

    // Close only the space above the shared glass doors, not the track bore.
    let panel = x(0.16);
    strip(m, a, b, panel, panel, 3.9, 3.9, 0., ceiling - 3.9, 0xdad9d3);
    level(m, a, b, panel, x(deck), ceiling, 0xd4d1c7);
    level(m, a, b, x(0.42), x(0.69), ceiling - 0.015, STEEL);
    for z in [1.25, 3.75] {
        block(
            m,
            a,
            [x(0.555), ceiling - 0.04, z],
            [0.145, 0.055, 2.18],
            LIT | 0xfffaff,
        );
        // Short transverse fixtures over the aisle beyond the columns.
        block(
            m,
            a,
            [x(deck - 1.12), ceiling - 0.04, z],
            [1.42, 0.08, 0.19],
            LIT | 0xfaf8ff,
        );
    }
    for z in [0.625, 1.875, 3.125, 4.375] {
        block(
            m,
            a,
            [x((deck + 0.69) * 0.5), ceiling - 0.006, z],
            [deck - 0.69, 0.012, 0.014],
            joint,
        );
    }
}
