use super::*;

// docs/photo-audit/k2.md, Commons platform views (files below). Finishes only:
// dimensions, panel counts and repeats fit the shared 5 m mesh, not a survey.
// No stair locations, exit directions, live messages or unseen wall layouts.
pub(super) fn bay(
    m: &mut Mesh,
    route: &Route,
    stop: &Stop,
    a: Frame,
    b: Frame,
    edge: f32,
    s: f32,
    deck: f32,
    floor: f32,
    roof: f32,
    post: bool,
    bay: i32,
    island: bool,
) {
    let code = stop.code.as_str();
    if route.code != "K2" || !matches!(code, "224" | "225" | "226" | "227" | "228" | "229" | "230")
    {
        return;
    }
    let x = |d: f32| edge + s * d;
    let band = |m: &mut Mesh, d, y, h, color| strip(m, a, b, x(d), x(d), y, y, 0., h, color);
    // Shared suspended signs top out at 5.37. Keep their faces exposed.
    let ceiling = roof.min(5.52);
    let (paving, panels) = match code {
        // 224_seocho_02.jpg (2012-02-22): reflected door lights on grey slabs.
        // Historical finish only; neither current refurbishment nor stair run verified.
        "224" => (0xaaa9a1, 0xc3c4bd),
        "225" => (0xb9ada6, 0xd0c6bc),
        "226" => (0xafa4a0, 0xcac6c3),
        "227" => (0xa39e99, 0xbcb9b1),
        "228" => (0xcbbcb3, 0xd8cebf),
        "229" => (0xbbb8b4, 0xd7d6d2),
        _ => (0xcdb9a5, 0xe1d5c6),
    };
    // Below both shared tactile courses. Use the slab chord for curved bays.
    level(m, a, b, x(0.23), x(deck), floor + 0.007, GRANITE | paving);
    level(m, a, b, x(0.27), x(deck), ceiling, panels);
    if code != "224" {
        let mut d = 1.06;
        while d + 0.012 < deck {
            level(m, a, b, x(d), x(d + 0.012), ceiling - 0.006, 0x67645e);
            d += 0.86;
        }
        let point = |d, t| {
            a.at(x(d), ceiling - 0.007, 0.)
                .lerp(b.at(x(d), ceiling - 0.007, 0.), t)
        };
        for i in 0..4 {
            let t = i as f32 * 0.25;
            m.quad(
                point(0.27, t),
                point(deck, t),
                point(deck, t + 0.003),
                point(0.27, t + 0.003),
                0x68635e,
            );
        }
    }

    // Common moving leaves stay untouched. Finish the passenger side of the
    // header (0.16 m centre + 0.106 m trim) and carry it up to the soffit.
    let silver = matches!(code, "225" | "230");
    let casing = if silver { 0x969a9d } else { 0xf1f1ee };
    band(m, 0.278, 3.45, 0.055, 0x34363b);
    band(m, 0.278, 3.505, ceiling - 3.505, casing);
    if !silver {
        band(m, 0.286, 3.55, 0.039, route.color);
    }
    band(m, 0.286, 3.91, 0.018, 0x737578);
    if code != "230" {
        level(m, a, b, x(0.28), x(0.57), ceiling - 0.045, STEEL);
        for d in [0.32, 0.44] {
            level(m, a, b, x(d), x(d + 0.085), ceiling - 0.053, LIT | 0xf3faff);
        }
        band(m, 0.57, ceiling - 0.045, 0.045, STEEL);
    }
    let column = if island { deck * 0.72 } else { 3.37 };
    if post && column + 0.57 < deck {
        // The shared plate sits only 0.31 m from the axis. Do not bury it
        // inside a sleeve wide enough to cover the corners of the stock post.
        if matches!(code, "226" | "228" | "230") && bay % 8 != 4 {
            round_cladding(m, a, x(column), floor, ceiling);
            if code == "226" {
                block(
                    m,
                    a,
                    [x(column), ceiling - 0.095, 0.],
                    [1.14, 0.19, 1.14],
                    0xd2cdc6,
                );
            }
        }
        if code == "229" {
            let height = ceiling - floor;
            block(
                m,
                a,
                [x(column), floor + height * 0.5, 0.],
                [0.59, height, 0.65],
                0xe6e5df,
            );
            for (h, thickness) in [(0., 0.1), (0.88, 0.013), (2.51, 0.013)] {
                block(
                    m,
                    a,
                    [x(column), floor + h + thickness * 0.5, 0.],
                    [0.6, thickness, 0.66],
                    0x343435,
                );
            }
        }
    }
    match code {
        "224" => {
            for z in [1.25, 3.75] {
                for d in [1.65, 1.83, 2.01] {
                    if d + 0.06 < deck {
                        block(
                            m,
                            a,
                            [x(d), ceiling - 0.04, z],
                            [0.1, 0.06, 0.43],
                            LIT | 0xfffef1,
                        );
                    }
                }
            }
        }
        // 20260516_방배역_승강장.jpg (2026-05-16): wall-mounted black
        // information case beside brick panels, transverse recessed lighting.
        "225" if !island => {
            block(
                m,
                a,
                [x(deck - 1.45), ceiling - 0.033, 2.5],
                [1.54, 0.055, 0.19],
                LIT | 0xfffcf4,
            );
            band(m, deck - 0.09, floor, ceiling - floor, TILE | 0xd7d0ca);
            band(m, deck - 0.11, floor, 0.12, 0x373439);
            match bay % 8 {
                1 => {
                    masonry(m, a, x(deck - 0.16), s, floor, ceiling, false);
                    wall_seat(m, a, x(deck - 0.68), s, floor);
                }
                0 => {
                    let panel = |m: &mut Mesh, inset, y, z, width, height, color| {
                        block(
                            m,
                            a,
                            [x(deck - inset), floor + y, z],
                            [0.12, height, width],
                            color,
                        );
                    };
                    panel(m, 0.19, 1.13, 2.5, 3.86, 2.24, 0x2d2e33);
                    for (z, w) in [(1.12, 0.78), (2.04, 0.81), (3.4, 1.7)] {
                        panel(m, 0.26, 1.12, z, w, 1.34, 0x87999e);
                    }
                    panel(m, 0.26, 2.07, 4.32, 0.21, 0.32, 0xd99c21);
                }
                _ => {}
            }
        }
        // 20250705_2호선_사당역_승강장.jpg (2025-07-05): black foot,
        // thin white drum joints and a brick arch. Model relief, not a passage.
        "226" if !island => {
            band(m, deck - 0.09, floor, ceiling - floor, TILE | 0xd1c7bf);
            band(m, deck - 0.11, floor, 0.12, 0x332d2b);
            if bay % 8 == 1 {
                masonry(m, a, x(deck - 0.16), s, floor, ceiling, true);
            }
            if bay % 8 == 3 {
                wall_seat(m, a, x(deck - 0.5), s, floor);
            }
            if bay % 8 == 5 {
                display(m, a, x(4.58), floor, ceiling);
            }
        }
        // 20250723_낙성대역_승강장.jpg (2025-07-23): square dark inlays,
        // green pendant and round ceiling outlets. Rear wall out of frame.
        "227" if deck > 2. => {
            for z in [0.5, 1.5, 2.5, 3.5, 4.5] {
                block(
                    m,
                    a,
                    [x(1.39), floor + 0.01, z],
                    [0.29, 0.005, 0.29],
                    0x323236,
                );
            }
            outlet(m, a, x(1.55), ceiling);
            if bay % 8 == 1 {
                for d in [1.08, 1.26] {
                    block(
                        m,
                        a,
                        [x(d), ceiling - 0.18, 2.5],
                        [0.025, 0.36, 0.025],
                        STEEL,
                    );
                }
                block(
                    m,
                    a,
                    [x(1.17), ceiling - 0.56, 2.5],
                    [0.4, 0.44, 0.08],
                    0xebece9,
                );
                block(
                    m,
                    a,
                    [x(1.17), ceiling - 0.56, 2.5],
                    [0.35, 0.39, 0.09],
                    LIT | 0x00af83,
                );
                // Running-person mark only; no inferred directional arrow.
                for z in [2.45, 2.55] {
                    let p = |dx: f32, dy: f32| a.at(x(1.17 + dx), ceiling - 0.56 + dy, z);
                    for (u, v, w, h) in [
                        (-0.03, 0.12, 0.025, 0.12),
                        (0.01, 0.08, -0.04, -0.015),
                        (-0.04, -0.015, -0.1, -0.14),
                        (-0.04, -0.015, 0.05, -0.04),
                        (0.05, -0.04, 0.08, -0.14),
                        (-0.1, 0.03, 0.01, 0.07),
                        (0.01, 0.07, 0.1, 0.015),
                    ] {
                        let start = p(u, v);
                        let end = p(w, h);
                        let normal = (end - start).cross(a.f).normalize() * 0.018;
                        m.quad(
                            start - normal,
                            end - normal,
                            end + normal,
                            start + normal,
                            LIT | 0xf4fffa,
                        );
                    }
                }
            }
        }
        // 20250513_서울대입구역_승강장.jpg (2025-05-13): faceted case,
        // vertical blue screen and split overhead display.
        // 20250513_신림역_승강장(봉천방면).jpg (2025-05-13): similar fittings,
        // but two longitudinal fluorescent rows set back from the doors.
        "228" | "230" if island => {
            if code == "230" {
                for d in [1.14, 2.64] {
                    if d + 0.17 < deck {
                        block(m, a, [x(d), ceiling - 0.03, 2.5], [0.31, 0.06, 4.65], STEEL);
                        for offset in [-0.073, 0.073] {
                            block(
                                m,
                                a,
                                [x(d + offset), ceiling - 0.071, 2.5],
                                [0.084, 0.03, 4.57],
                                LIT | 0xfffaf2,
                            );
                        }
                    }
                }
            }
            if bay % 8 == 5 && deck > 3.6 {
                display(m, a, x(1.62), floor, ceiling);
                kiosk(m, a, x(deck - 0.76), s, floor, code == "228");
            }
        }
        // 20210411_봉천역_승강장.jpg (2021-04-11): white panel piers,
        // dark plinths and metal seats. Wrap only the existing bench bays.
        "229" if island && post && bay % 8 == 2 && deck > 3. && column + 0.86 < deck => {
            block(
                m,
                a,
                [x(column + 0.51), floor + 0.39, 2.14],
                [0.58, 0.17, 2.84],
                0xaeb3b6,
            );
            block(
                m,
                a,
                [x(column + 0.76), floor + 0.665, 2.14],
                [0.12, 0.56, 2.84],
                0xbac0c1,
            );
            for z in [0.71, 3.57] {
                block(
                    m,
                    a,
                    [x(column + 0.27), floor + 0.35, z],
                    [0.045, 0.7, 0.045],
                    STEEL,
                );
                block(
                    m,
                    a,
                    [x(column + 0.51), floor + 0.7, z],
                    [0.52, 0.045, 0.045],
                    STEEL,
                );
            }
        }
        _ => {}
    }
}

fn round_cladding(m: &mut Mesh, a: Frame, x: f32, floor: f32, ceiling: f32) {
    // 0.46 m clears the original 0.56 x 0.61 trim even at the polygon flats.
    circle_column(m, a, x, floor, 0.46, ceiling - floor, 0xe4e3e0);
    for (h, height) in [(0., 0.12), (0.92, 0.022), (2.45, 0.022)] {
        circle_column(m, a, x, floor + h, 0.467, height, 0x312e30);
    }
}

// Wall seating in non-post bays, clear of the occupied shared benches.
fn wall_seat(m: &mut Mesh, a: Frame, x: f32, s: f32, floor: f32) {
    for z in [1.55, 3.45] {
        block(m, a, [x, floor + 0.2, z], [0.38, 0.4, 0.07], STEEL);
    }
    for z in [1.6, 2.2, 2.8, 3.4] {
        block(m, a, [x, floor + 0.44, z], [0.53, 0.09, 0.58], 0xa9adae);
        block(
            m,
            a,
            [x + s * 0.23, floor + 0.67, z],
            [0.07, 0.48, 0.58],
            0xb7b9b8,
        );
    }
}

fn masonry(m: &mut Mesh, a: Frame, x: f32, s: f32, floor: f32, ceiling: f32, arch: bool) {
    let h = ceiling - floor;
    block(m, a, [x, floor + h * 0.5, 2.5], [0.16, h, 4.65], 0x996c56);
    for i in 1..(h / 0.13) as i32 {
        block(
            m,
            a,
            [x - s * 0.085, floor + i as f32 * 0.13, 2.5],
            [0.014, 0.012, 4.65],
            0xb7957d,
        );
    }
    if !arch {
        for z in [0.24, 2.5, 4.76] {
            block(
                m,
                a,
                [x - s * 0.12, floor + h * 0.5, z],
                [0.1, h, 0.15],
                0xe1d6c7,
            );
        }
        return;
    }
    let spring = floor + 2.21;
    for side in [-1., 1.] {
        block(
            m,
            a,
            [x - s * 0.16, floor + 1.105, 2.5 + side * 1.56],
            [0.16, 2.21, 0.28],
            0x80543f,
        );
    }
    let p = |i: i32, r: f32, depth| {
        let (sin, cos) = (i as f32 * std::f32::consts::PI / 16.).sin_cos();
        a.at(x - s * depth, spring + r * sin, 2.5 + r * cos)
    };
    for i in 0..16 {
        m.quad(
            p(i, 1.42, 0.24),
            p(i + 1, 1.42, 0.24),
            p(i + 1, 1.7, 0.24),
            p(i, 1.7, 0.24),
            if i % 2 == 0 { 0x80543f } else { 0x895f47 },
        );
        for r in [1.42, 1.7] {
            m.quad(
                p(i, r, 0.08),
                p(i + 1, r, 0.08),
                p(i + 1, r, 0.24),
                p(i, r, 0.24),
                0x674637,
            );
        }
    }
}

fn outlet(m: &mut Mesh, a: Frame, x: f32, y: f32) {
    let p = |i: i32, r: f32| {
        let (sin, cos) = (i as f32 * std::f32::consts::TAU / 12.).sin_cos();
        a.at(x + r * cos, y - 0.022, 2.5 + r * sin)
    };
    for i in 0..12 {
        for (inner, outer, color) in [
            (0.001, 0.13, 0x77746d),
            (0.13, 0.17, 0xd3d2ca),
            (0.17, 0.23, 0x605f59),
            (0.23, 0.265, 0xd3d2ca),
        ] {
            m.quad(
                p(i, inner),
                p(i + 1, inner),
                p(i + 1, outer),
                p(i, outer),
                color,
            );
        }
    }
}

fn display(m: &mut Mesh, a: Frame, x: f32, floor: f32, ceiling: f32) {
    let y = floor + 3.03;
    for dx in [-0.74, 0.74] {
        let drop = ceiling - y - 0.4;
        block(
            m,
            a,
            [x + dx, ceiling - drop * 0.5, 2.5],
            [0.042, drop, 0.042],
            STEEL,
        );
    }
    block(m, a, [x, y, 2.5], [2.43, 0.8, 0.15], 0x181921);
    for side in [-1., 1.] {
        block(
            m,
            a,
            [x + side * 0.59, y, 2.5],
            [1.14, 0.7, 0.168],
            0x253043,
        );
    }
}

fn kiosk(m: &mut Mesh, a: Frame, x: f32, s: f32, floor: f32, blue: bool) {
    let y = floor + 1.1;
    block(m, a, [x, y, 2.5], [1.04, 2.2, 1.04], 0x343438);
    // Chamfered end faces and an upright display, not a post nameplate.
    for end in [-1., 1.] {
        let z = 2.5 + end * 0.52;
        for side in [-1., 1.] {
            let l = a.at(x + side * 0.52, floor, z);
            let r = a.at(x + side * 0.34, floor, z + end * 0.18);
            let up = a.up * 2.2;
            m.quad(l, r, r + up, l + up, 0x505055);
        }
        block(m, a, [x, y, z + end * 0.09], [0.68, 2.2, 0.18], 0x292a2f);
        block(
            m,
            a,
            [x, y, z + end * 0.19],
            [0.56, 1.44, 0.03],
            if blue { 0x537fb5 } else { 0xa4b8c6 },
        );
    }
    block(m, a, [x - s * 0.53, y, 2.5], [0.03, 1.52, 0.86], 0x75848c);
}
