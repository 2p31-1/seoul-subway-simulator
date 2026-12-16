use super::{Frame, LIT, Mesh, STEEL, block, level, strip};

// K1/128. Commons: Seoul-metro-128-Dongdaemun-station-platform-20181126-090120.jpg
// The shared screen doors and tactile paving define the aisle. Keep the
// services over the passenger deck and the supports against the brick wall.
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
    let ceiling = (floor + 3.72).min(roof);
    let wall = deck - 0.08;
    let band = |m: &mut Mesh, d, y, h, c| strip(m, a, b, x(d), x(d), y, y, 0., h, c);

    // Use the staggered glazed brick material in scene.wgsl, not square tile.
    const BRICK: u32 = 70 << 24;
    band(m, wall, floor, ceiling - floor, BRICK | 0xd6b783);
    band(m, wall - 0.015, floor, 0.14, 0x28262b);
    band(m, wall - 0.015, floor + 2.21, 0.23, 0x198ad2);
    band(m, wall - 0.02, floor + 2.44, 0.035, 0x243448);
    if post {
        // Stainless service cabinet and its narrow vertical feed.
        block(
            m,
            a,
            [x(wall - 0.05), floor + 1.32, 0.],
            [0.12, 0.98, 0.88],
            STEEL,
        );
        block(
            m,
            a,
            [x(wall - 0.04), (floor + 1.81 + ceiling) * 0.5, 0.],
            [0.09, ceiling - floor - 1.81, 0.16],
            STEEL,
        );
    }

    // Open dark soffit, with parallel fluorescent runs and exposed pipework.
    level(m, a, b, x(0.16), x(deck), ceiling, 0x39373b);
    band(m, 0.16, 3.9, ceiling - 3.9, 0xbec2c6);
    for d in [0.38, deck - 1.36] {
        level(m, a, b, x(d - 0.14), x(d + 0.14), ceiling - 0.29, STEEL);
        for z in [1.25, 3.75] {
            block(
                m,
                a,
                [x(d), ceiling - 0.33, z],
                [0.15, 0.065, 1.92],
                LIT | 0xf4f8ff,
            );
        }
    }
    for (d, radius, color) in [(0.38, 0.075, 0xbd2537), (0.55, 0.045, STEEL)] {
        let center = x(deck * d);
        let point = |i: i32| {
            let (sin, cos) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            (center + cos * radius, ceiling - 0.26 + sin * radius)
        };
        for i in 0..8 {
            let (u, y) = point(i);
            let (v, t) = point(i + 1);
            strip(m, a, b, u, u, y, y, v - u, t - y, color);
        }
    }
}
