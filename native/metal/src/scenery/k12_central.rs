use super::*;

// Commons files and dates below follow docs/photo-audit/k1.md. Colours and
// proportions are estimates from the boarding aisle, not surveyed dimensions.
// Called after the outer-face skip. Keep the shared doors, paving studs, signs,
// benches and structural posts; deck already ends at the island centreline.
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
    if !matches!(route.code.as_str(), "K1" | "K1S" | "K1D") {
        return;
    }
    let x = |d: f32| edge + s * d;
    let panel = |m: &mut Mesh, l, r, y, c| level(m, a, b, x(l), x(r), y, c);
    let band = |m: &mut Mesh, d, y, h, c| strip(m, a, b, x(d), x(d), y, y, 0., h, c);
    let code = stop.code.as_str();
    // Low passenger soffit; the common hanging board tops out at 5.37 m.
    let ceiling = roof.min(floor + 4.48);
    let column = if island { deck * 0.72 } else { 3.37 };
    let signed = bay % 8 == 4;
    let white = LIT | 0xf5f8ff;

    match code {
        // Only details absent from the four dedicated k1_* halls.
        // 2013-02-15 127_Dongmyo_Turnstile_and_Platform_for_Guro.JPG:
        // dark inlay in pale paving. The gate line is local, not a bay feature.
        "127" if !island => {
            panel(m, 0.23, deck, floor + 0.006, GRANITE | 0xbebbb5);
            panel(m, 2.81, 3.02, floor + 0.009, GRANITE | 0x817e7d);
        }
        // 2018-11-26 Seoul-metro-128-Dongdaemun-station-platform-20181126-090120.jpg:
        // inclined silver fascia immediately above the existing blue wall course.
        "128" if !island => {
            let wall = x(deck - 0.1);
            let y = floor + 2.48;
            strip(
                m,
                a,
                b,
                wall,
                wall,
                y,
                y,
                -s * 0.19,
                0.32,
                REFLECT | 0xbfc1be,
            );
            band(m, deck - 0.29, y + 0.32, 0.05, 0x37393b);
        }
        // 2024-07-19 20240719_1호선_종로3가역_승강장.jpg:
        // wine-coloured passenger face of the dark closure, not another map.
        "130" if !island => {
            band(m, 0.18, 3.91, 0.36, 0x915961);
        }
        // 2024-04-13 20240413_종각역_승강장.jpg: recessed tan grilles
        // between light and conduit runs. Keep the existing direction boards.
        "131" if !island && !post => {
            let y = floor + 3.56;
            block(m, a, [x(1.65), y, 3.5], [0.44, 0.08, 0.88], 0xc8c3b7);
            block(m, a, [x(1.65), y - 0.045, 3.5], [0.37, 0.02, 0.8], 0x655b50);
        }
        // 2019-10-23 Seoul-metro-124-Cheongnyangni-station-platform-20191023-110350.jpg.
        // Exposed red main and smaller grey runs, pale square piers. Exclude
        // freestanding racks and fire cabinets: their spacing is unknown.
        "124" => {
            panel(m, 0.23, deck, floor + 0.006, TILE | 0xc6beb0);
            panel(m, 0.16, deck, ceiling, 0x353437);
            band(m, 0.16, 3.9, ceiling - 3.9, 0xe8e7e3);
            panel(m, 0.25, 0.68, ceiling - 0.025, white);
            if deck > 2.4 {
                for (d, r, color) in [
                    (1.26, 0.055, STEEL),
                    (1.52, 0.09, 0x9d3f32),
                    (1.84, 0.04, STEEL),
                    (1.98, 0.04, STEEL),
                ] {
                    let point = |i: i32| {
                        let (sin, cos) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                        (x(d + cos * r), ceiling - 0.13 + sin * r)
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
                    [x(1.62), ceiling - 0.24, 2.5],
                    [1.16, 0.04, 0.055],
                    STEEL,
                );
                for d in [1.06, 2.18] {
                    block(m, a, [x(d), ceiling - 0.12, 2.5], [0.03, 0.24, 0.03], STEEL);
                }
            }
        }
        // 2013-08-26 Q490277_Jegi-dong_A02.jpg: staggered warm brick,
        // high blue band, dark skirting. The stairs and clock are not repeated.
        "125" if !island => {
            let wall = deck - 0.09;
            band(m, wall, floor, ceiling - floor, (70 << 24) | 0xcca77c);
            band(m, wall - 0.014, floor, 0.14, 0x302b2c);
            band(m, wall - 0.015, floor + 2.14, 0.22, 0x247bb5);
            panel(m, 0.16, deck, ceiling, 0x484647);
            for d in [0.56, deck - 0.62] {
                panel(m, d - 0.12, d + 0.12, ceiling - 0.12, STEEL);
                // Housing sides up to the soffit; the plate no longer floats.
                for e in [d - 0.12, d + 0.12] {
                    band(m, e, ceiling - 0.12, 0.12, STEEL);
                }
                for z in [1.25, 3.75] {
                    block(m, a, [x(d), ceiling - 0.16, z], [0.15, 0.08, 1.94], white);
                }
            }
        }
        // 2021-04-20 20210420_신설동역_1호선_승강장.jpg.
        // 2021-10-16 20211016_종로5가역_승강장.jpg.
        // Both have a smooth lit door margin. Only Sinseol-dong has cross
        // fins making square cells. Simplify the pitch at cab viewing distance.
        "126" | "129" => {
            let grid = code == "126";
            let margin = deck.min(if grid { 1.14 } else { 1.46 });
            band(m, 0.16, 3.9, ceiling - 3.9, 0xe8e7e5);
            panel(m, 0.16, margin, ceiling, 0xd8d7d3);
            panel(m, 0.31, 0.56, ceiling - 0.012, white);
            if deck > margin {
                panel(m, margin, deck, ceiling, 0x373638);
                let pitch = if grid { 0.25 } else { 0.18 };
                let mut d = margin;
                while d + 0.035 < deck {
                    band(m, d, ceiling - 0.11, 0.11, 0x888988);
                    panel(m, d, d + 0.035, ceiling - 0.11, 0xc6c6c3);
                    d += pitch;
                }
                if grid {
                    for i in 0..20 {
                        let z = 0.125 + i as f32 * 0.25;
                        block(
                            m,
                            a,
                            [x((margin + deck) * 0.5), ceiling - 0.055, z],
                            [deck - margin, 0.1, 0.025],
                            0xaaa9a4,
                        );
                    }
                    // Keep the common board; do not repeat the blue equipment
                    // or invent departure text. Recessed discs sit below cells.
                    if deck > 3.6 {
                        let center = a.at(x(2.76), ceiling - 0.125, 3.5);
                        let point = |i: i32| {
                            let (sin, cos) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                            center + (a.r * cos + a.f * sin) * 0.15
                        };
                        for i in [0, 2, 4, 6] {
                            m.quad(center, point(i), point(i + 1), point(i + 2), white);
                        }
                    }
                }
            }
            panel(m, 0.23, deck, floor + 0.006, GRANITE | 0xb3afaa);
        }
        // 2008-09-15 132cityhall.jpg: pre-PSD view towards Soyosan.
        // Retain modern shared doors. The old sign, ads and exact chair count
        // are not evidence of today's layout.
        "132" if !island => {
            let wall = deck - 0.09;
            band(m, wall, floor, ceiling - floor, (70 << 24) | 0xc9ba91);
            band(m, wall - 0.015, floor, 0.15, 0x302e2a);
            band(m, wall - 0.015, floor + 2.03, 0.24, 0x237bbd);
            band(m, wall - 0.015, floor + 2.27, 0.14, 0x409877);
            panel(m, 0.23, deck, floor + 0.006, GRANITE | 0xc3bca9);
            if bay % 8 == 6 {
                city_hall_seats(m, a, x(wall - 0.39), s, floor);
            }
        }
        // 2026-07-18 20260718_1호선_서울역_섬식_승강장.jpg. Island only;
        // keep both common post axes, not a second set at the centre seam.
        "133" if island => {
            panel(m, 0.23, deck, floor + 0.006, GRANITE | 0xbfb9af);
            panel(m, 0.16, deck, ceiling, 0x353338);
            band(m, 0.16, 3.9, ceiling - 3.9, 0x714856);
            panel(m, 0.36, 0.65, ceiling - 0.02, white);
            if post && !signed && deck - column > 0.62 {
                let seat = bay % 8 == 6 && deck - column > 0.7 && column > 3.1;
                seoul_wrap(m, a, x(column), floor, ceiling, seat);
            }
        }
        _ => {}
    }
    if post && matches!(code, "124" | "129") && column + 0.38 < deck {
        // Leave clearance for the shared station-name backing.
        let w = if signed { 0.6 } else { 0.74 };
        let h = ceiling - floor;
        block(
            m,
            a,
            [x(column), floor + h * 0.5, 0.],
            [w, h, 0.74],
            0xe2dfd6,
        );
        block(
            m,
            a,
            [x(column), floor + 0.06, 0.],
            [w + 0.02, 0.12, 0.76],
            0x28282a,
        );
        if code == "129" {
            block(
                m,
                a,
                [x(column), ceiling - 0.62, 0.],
                [w + 0.02, 1.24, 0.76],
                0x434447,
            );
            for y in [1.05, 2.1] {
                block(
                    m,
                    a,
                    [x(column), floor + y, 0.],
                    [w + 0.01, 0.012, 0.75],
                    0x999994,
                );
            }
        }
    }
}

fn city_hall_seats(m: &mut Mesh, a: Frame, x: f32, s: f32, floor: f32) {
    for z in [1.75, 3.25] {
        block(m, a, [x, floor + 0.18, z], [0.36, 0.36, 0.07], STEEL);
    }
    block(m, a, [x, floor + 0.38, 2.5], [0.48, 0.08, 3.14], 0x87392e);
    for (i, c) in [0x205442, 0x205442, 0x902637, 0x205442, 0x205442, 0x205442]
        .into_iter()
        .enumerate()
    {
        let z = 1.2 + i as f32 * 0.52;
        block(m, a, [x, floor + 0.45, z], [0.48, 0.06, 0.49], REFLECT | c);
        m.beam(
            a.at(x + s * 0.21, floor + 0.45, z),
            a.at(x + s * 0.31, floor + 0.9, z),
            0.49,
            0.06,
            REFLECT | c,
        );
    }
}

fn seoul_wrap(m: &mut Mesh, a: Frame, x: f32, floor: f32, ceiling: f32, seat: bool) {
    circle_column(m, a, x, floor, 0.59, ceiling - floor, 0xdad8d2);
    for h in [2.6, 3.05] {
        circle_column(m, a, x, floor + h, 0.603, 0.03, STEEL);
    }
    for i in 0..10 {
        let (sin, cos) = (i as f32 * std::f32::consts::TAU / 10.).sin_cos();
        block(
            m,
            a,
            [x + 0.59 * cos, (floor + 2.54 + ceiling) * 0.5, 0.59 * sin],
            [0.022, ceiling - floor - 2.54, 0.022],
            0x635d5a,
        );
    }
    if !seat {
        return;
    }
    // Grey kiosk with yellow shoulders, facing down the aisle. The sitter
    // obscures the seat profile; approximate only the low ledge, not a ring.
    block(m, a, [x, floor + 1.27, 0.], [1.38, 2.54, 1.28], 0x535057);
    for side in [-1., 1.] {
        block(
            m,
            a,
            [x + side * 0.58, floor + 2.43, 0.],
            [0.23, 0.23, 1.3],
            0xdba92f,
        );
        block(
            m,
            a,
            [x, floor + 1.42, side * 0.66],
            [0.92, 1.76, 0.06],
            0x1c2028,
        );
        block(
            m,
            a,
            [x, floor + 1.42, side * 0.697],
            [0.78, 1.5, 0.02],
            LIT | 0x78cada,
        );
        block(
            m,
            a,
            [x, floor + 0.22, side * 0.85],
            [0.92, 0.44, 0.42],
            0x505056,
        );
    }
}
