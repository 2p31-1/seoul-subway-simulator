use super::{Frame, LIT, Mesh, STEEL, block, level, strip};

// K1 130 종로3가. Commons: Seoul-metro-130-Jongno-3ga-station-platform-20181126-075020.jpg
// Wall and exposed services: Commons 20240719_1호선_종로3가역_승강장.jpg.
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
    let tiles = deck.min(3.67);
    if tiles > trough {
        panel(m, trough, tiles, ceiling, 0xcecbc1);
        let joint = 0x938f87;
        for i in 1..8 {
            let l = trough + i as f32 * 0.625;
            if l + 0.016 < tiles {
                panel(m, l, l + 0.016, ceiling - 0.01, joint);
            }
        }
        for i in 0..8 {
            block(
                m,
                a,
                [x((trough + tiles) * 0.5), ceiling - 0.01, i as f32 * 0.625],
                [tiles - trough, 0.012, 0.016],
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

    if deck > tiles {
        panel(m, tiles, deck, ceiling, charcoal);
        let wall = x(deck - 0.09);
        strip(
            m,
            a,
            b,
            wall,
            wall,
            floor,
            floor,
            0.,
            ceiling - floor,
            (70 << 24) | 0xd6b681,
        );
        strip(
            m,
            a,
            b,
            wall - s * 0.01,
            wall - s * 0.01,
            floor,
            floor,
            0.,
            0.16,
            charcoal,
        );
        if !post {
            guide(m, a, wall, s, floor);
        }
        for (inset, radius, color) in [
            (0.42, 0.08, 0xb52d32),
            (0.68, 0.055, STEEL),
            (0.88, 0.055, STEEL),
        ] {
            let center = x(deck - inset);
            let point = |i: i32| {
                let (sin, cos) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                (center + cos * radius, ceiling - 0.31 + sin * radius)
            };
            for i in 0..8 {
                let (u, y) = point(i);
                let (v, t) = point(i + 1);
                strip(m, a, b, u, u, y, y, v - u, t - y, color);
            }
        }
        block(
            m,
            a,
            [x(deck - 0.63), ceiling - 0.41, 2.5],
            [0.92, 0.05, 0.08],
            STEEL,
        );
        for inset in [0.22, 1.04] {
            block(
                m,
                a,
                [x(deck - inset), ceiling - 0.20, 2.5],
                [0.04, 0.4, 0.04],
                STEEL,
            );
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

// A schematic of the three intersecting lines, not a full network map.
fn guide(m: &mut Mesh, a: Frame, wall: f32, s: f32, floor: f32) {
    let center = a.at(wall, floor + 1.57, 2.5);
    let right = -a.f * s;
    let front = -a.r * s;
    let at = |x, y, depth| center + right * x + a.up * y + front * depth;
    block(
        m,
        a,
        [wall - s * 0.05, floor + 1.57, 2.5],
        [0.10, 1.66, 3.05],
        STEEL,
    );
    block(
        m,
        a,
        [wall - s * 0.11, floor + 1.57, 2.5],
        [0.03, 1.55, 2.94],
        0xfffdf5,
    );
    let line = |m: &mut Mesh, x, y, w: f32, h: f32, depth, color| {
        let p = at(x, y, depth);
        let u = right * (w * 0.5);
        let v = a.up * (h * 0.5);
        m.quad(p - u - v, p + u - v, p + u + v, p - u + v, color);
    };
    line(m, 0., 0.61, 2.94, 0.33, 0.13, 0x193662);
    crate::fonts::lettering(
        m,
        crate::fonts::seoul(),
        "종로3가 환승안내",
        at(0., 0.61, 0.14),
        right,
        a.up,
        2.45,
        0.21,
        LIT | 0xffffff,
        20.,
    );
    line(m, 0., -0.38, 2.65, 0.075, 0.13, 0x12459f);
    line(m, 0., 0.13, 2.65, 0.075, 0.13, 0x8947ac);
    line(m, 0., -0.14, 0.075, 1.04, 0.135, 0xf57b24);
    for y in [-0.38, 0.13] {
        for x in [-1., -0.5, 0., 0.5, 1.] {
            let size = if x == 0. { 0.18 } else { 0.11 };
            line(m, x, y, size, size, 0.14, 0x24303c);
            line(m, x, y, size - 0.04, size - 0.04, 0.145, 0xffffff);
        }
    }
}
