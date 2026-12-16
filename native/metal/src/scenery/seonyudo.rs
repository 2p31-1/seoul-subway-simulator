use super::{Frame, LIT, Mesh, STEEL, block, circle_column, level, strip};

// Continuous glazing between the low sill and the louvred header. The
// shared car-door loop locates the actual doorway jambs along this plane.
pub(super) fn screens(m: &mut Mesh, a: Frame, b: Frame, panel: f32, side: f32, floor: f32) {
    let band = |m: &mut Mesh, y, h, color| strip(m, a, b, panel, panel, y, y, 0., h, color);
    band(m, floor, 0.13, STEEL);
    let sill = floor + 0.13;
    band(m, sill, 3.45 - sill, crate::mesh::PLATFORM_GLASS | 0xabc9c6);
    band(m, 3.45, 0.12, 0x53585c);
    band(m, 3.57, 0.33, 0x858589);
    for y in [3.47, 3.51, 3.55] {
        let x = panel + side * 0.012;
        strip(m, a, b, x, x, y, y, 0., 0.014, 0xc4c8cb);
    }
    block(
        m,
        a,
        [panel, (floor + 3.57) * 0.5, 0.],
        [0.055, 3.57 - floor, 0.045],
        STEEL,
    );
}

// Commons: Seoul-metro-line-9-912-Seonyudo-station-platform-20180914-155830.jpg
// Five courses of pale cladding over a metal kick plate. Dimensions estimated
// from the door header; retain the shared platform's 5 m bays and post grid.
pub(super) fn bay(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    edge: f32,
    side: f32,
    deck: f32,
    column: f32,
    floor: f32,
    post: bool,
) {
    let ceiling = floor + 3.55;
    let x = |inset: f32| edge + side * inset;
    let joint = 0x504e4c;
    if post {
        let base = floor + 0.13;
        let course = (ceiling - base) / 5.;
        circle_column(m, a, column, floor, 0.75, base - floor, STEEL);
        for i in 0..5 {
            let y = base + i as f32 * course;
            circle_column(m, a, column, y, 0.76, 0.018, joint);
            circle_column(m, a, column, y + 0.018, 0.76, course - 0.018, 0xd6d3ca);
        }
        // Vertical joints on the two flat facets facing along the platform.
        for z in [-0.727, 0.727] {
            block(
                m,
                a,
                [column, (base + ceiling) * 0.5, z],
                [0.014, ceiling - base, 0.012],
                joint,
            );
        }
    }

    // Drop the passenger soffit only, leaving the track and wire envelope open.
    let panel = |m: &mut Mesh, l, r, y, c| level(m, a, b, x(l), x(r), y, c);
    panel(m, 0.16, deck, ceiling, 0xc9c6bd);
    strip(
        m,
        a,
        b,
        x(0.16),
        x(0.16),
        3.9,
        3.9,
        0.,
        ceiling - 3.9,
        0x4c4b50,
    );
    for h in [0.06, 0.12, 0.18, 0.24] {
        strip(
            m,
            a,
            b,
            x(0.18),
            x(0.18),
            ceiling - h,
            ceiling - h,
            0.,
            0.018,
            STEEL,
        );
    }
    panel(m, 0.57, 0.59, ceiling - 0.01, joint);
    panel(m, 2.18, 2.20, ceiling - 0.01, joint);
    for z in [0.625, 1.875, 3.125, 4.375] {
        block(
            m,
            a,
            [x(1.17), ceiling - 0.014, z],
            [2.02, 0.018, 0.016],
            STEEL,
        );
        block(
            m,
            a,
            [x(0.38), ceiling - 0.015, z],
            [0.16, 0.05, 0.32],
            LIT | 0xfffaf2,
        );
    }
    block(
        m,
        a,
        [x(1.18), ceiling - 0.015, 2.5],
        [0.55, 0.05, 0.55],
        STEEL,
    );
    for j in -2..=2 {
        block(
            m,
            a,
            [x(1.18), ceiling - 0.045, 2.5 + j as f32 * 0.09],
            [0.46, 0.018, 0.055],
            joint,
        );
    }
    // The wall-side light run sits in a separate silver tray.
    panel(m, deck - 1.72, deck - 0.62, ceiling - 0.03, 0x9fa5a9);
    block(
        m,
        a,
        [x(deck - 1.17), ceiling - 0.09, 2.5],
        [0.16, 0.12, 4.62],
        LIT | 0xf3f7ff,
    );
}
