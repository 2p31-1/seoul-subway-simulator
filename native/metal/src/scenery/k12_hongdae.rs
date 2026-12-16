//! K2 main line only. Sources: docs/photo-audit/k2.md and the linked Commons
//! photographs (500 px, dates in filenames). Colours, sizes and repetitions
//! fit the existing five-metre bays, not a survey or a record of later works.
//! The caller skips outer faces. Keep the shared doors, signs, lights, posts
//! and tactile paving; `deck` already ends at the seam on an island.
use super::*;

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
    if route.code != "K2" || deck < 2.42 || (!island && deck < 5.5) {
        return;
    }
    let code = stop.code.as_str();
    let x = |u: f32| edge + s * u;
    let column = if island { deck * 0.72 } else { 3.37 };
    let signed = bay % 8 == 4;
    // Narrow longitudinal joints under the shared slab; keep the transverse
    // beams and the existing suspended equipment below the panel finish.
    let ceiling = match code {
        // 20250713_문래역_방면_승강장.jpg — only the Mullae-bound face.
        "234" if (s == platform_side(route.sample(stop.d), stop)) == (route.dir > 0) => 0xcac3b6,
        // 20260627_문래역_승강장.jpg
        "235" => 0xdad9d5,
        // 20260627_2호선_영등포구청역_승강장.jpg
        "236" => 0xd1c7b7,
        // 20250802_2호선_합정역_승강장.jpg
        "238" => 0xdddcd4,
        // 20250801_2호선_홍대입구역_승강장.jpg
        "239" => 0xbdb8af,
        // 20230624_2호선_신촌역_승강장.jpg
        "240" => 0xc9c5be,
        // Seoul-metro-241-Ewha-womans-university-station-platform-20181121-080224.jpg
        "241" => 0xe6e7dd,
        // 20260718_아현역_승강장.jpg
        "242" => 0x514843,
        // 20250801_2호선_충정로역_승강장.jpg
        "243" => 0xc7c3bb,
        _ => return,
    };
    let panels = (deck
        / match code {
            "239" => 0.18,
            "242" => 0.45,
            _ => 0.94,
        })
    .ceil() as i32;
    let pitch = deck / panels as f32;
    for i in 0..panels {
        let u = i as f32 * pitch;
        level(m, a, b, x(u), x(u + pitch - 0.018), roof - 0.04, ceiling);
    }

    // Door-side fluorescent run, separate from the common aisle light.
    if matches!(code, "234" | "235" | "236" | "238" | "241" | "242") {
        level(m, a, b, x(0.25), x(0.64), roof - 0.15, STEEL);
        // Close the 0.11 m gap up to the panel finish (roof - 0.04).
        for u in [0.25, 0.64] {
            strip(
                m,
                a,
                b,
                x(u),
                x(u),
                roof - 0.15,
                roof - 0.15,
                0.,
                0.11,
                STEEL,
            );
        }
        if matches!(code, "235" | "238" | "241") {
            block(
                m,
                a,
                [x(0.445), roof - 0.17, 2.5],
                [0.32, 0.04, 4.92],
                LIT | 0xfffcef,
            );
        } else {
            for u in [0.38, 0.51] {
                block(
                    m,
                    a,
                    [x(u), roof - 0.19, 2.5],
                    [0.065, 0.08, 4.89],
                    LIT | 0xf6fbff,
                );
            }
        }
    }

    // Only side platforms have a continuous rear wall. Leave the common
    // green belt visible where the photograph shows it.
    if !island {
        let finish = match code {
            "235" => Some((0xebeae5, 0.07)),
            "236" => Some((TILE | 0x717b96, 0.03)),
            "238" => Some((0xe6e5dc, 0.07)),
            "242" => Some((BRICK | 0xd7cdb5, 0.03)),
            _ => None,
        };
        if let Some((color, inset)) = finish {
            let wall = x(deck - inset);
            strip(m, a, b, wall, wall, floor, floor, 0., roof - floor, color);
            strip(
                m,
                a,
                b,
                x(deck - 0.08),
                x(deck - 0.08),
                floor,
                floor,
                0.,
                0.12,
                0x494746,
            );
            if matches!(code, "235" | "236") && bay % 8 == 1 {
                // Notice case and paper divisions, not invented notices.
                block(
                    m,
                    a,
                    [x(deck - 0.13), floor + 1.33, 2.5],
                    [0.14, 0.93, 2.28],
                    STEEL,
                );
                for z in [1.78, 2.5, 3.22] {
                    block(
                        m,
                        a,
                        [x(deck - 0.21), floor + 1.33, z],
                        [0.025, 0.81, 0.69],
                        0xe4e5df,
                    );
                }
            }
        }
    }

    if matches!(code, "234" | "238") && bay % 8 == 6 {
        // No arrow: the pictures do not establish a route-relative bearing.
        let middle = deck * 0.54;
        for u in [middle - 0.82, middle + 0.82] {
            block(m, a, [x(u), roof - 0.73, 2.5], [0.045, 1.46, 0.045], STEEL);
        }
        let (board, ink, label) = if code == "234" {
            (0xf5f4ef, 0x282932, "갈아타는 곳  나가는 곳")
        } else {
            (0x282932, 0xf5f4ef, "갈아타는 곳")
        };
        block(m, a, [x(middle), roof - 1.7, 2.5], [2.18, 0.5, 0.12], board);
        for sign in [-1., 1.] {
            inscription(
                m,
                label,
                a.at(x(middle), roof - 1.7, 2.5 - sign * 0.065),
                a.r * sign,
                a.up,
                1.92,
                0.23,
                ink,
            );
        }
    }

    match code {
        "234" => {
            // Horizontal glazed courses on the stair cheeks and piers.
            // No stair opening or landing location is established by this view.
            if post && !signed {
                block(
                    m,
                    a,
                    [x(column), (floor + roof) * 0.5, 0.],
                    [0.63, roof - floor, 0.67],
                    TILE | 0xe2ddd2,
                );
                for i in 1..22 {
                    let y = floor + i as f32 * 0.14;
                    block(m, a, [x(column), y, 0.], [0.64, 0.012, 0.68], 0x797772);
                }
            }
        }
        "235" if !island => {
            for z in [1.25, 3.75] {
                for u in [2.82, 4.76] {
                    block(
                        m,
                        a,
                        [x(u), roof - 0.08, z],
                        [1.38, 0.08, 0.3],
                        LIT | 0xfffae6,
                    );
                }
            }
            if bay % 8 == 5 {
                for z in [1.9, 2.5, 3.1] {
                    block(
                        m,
                        a,
                        [x(deck - 0.42), floor + 0.45, z],
                        [0.56, 0.075, 0.57],
                        REFLECT | 0xaaaeb1,
                    );
                    block(
                        m,
                        a,
                        [x(deck - 0.16), floor + 0.71, z],
                        [0.07, 0.49, 0.57],
                        REFLECT | 0xbec2c3,
                    );
                }
                for z in [1.73, 3.27] {
                    block(
                        m,
                        a,
                        [x(deck - 0.42), floor + 0.21, z],
                        [0.38, 0.42, 0.06],
                        STEEL,
                    );
                }
            }
        }
        "236" | "243" => {
            // Two-tone orthogonal paving vs. a fine square grid. Align the
            // joints with the slab chord and stay below both tactile strips.
            let patterned = code == "236";
            let (base, joint, width) = if patterned {
                (0xb3a697, 0x82766d, 0.16)
            } else {
                (0xcac2b6, 0x807b75, 0.012)
            };
            let y = floor + 0.006;
            level(m, a, b, x(0.85), x(deck), y, TILE | base);
            let count = if patterned { 10 } else { 25 };
            let step = 5. / count as f32;
            let mut u = 0.85;
            while u + width < deck {
                level(m, a, b, x(u), x(u + width), y + 0.002, TILE | joint);
                u += step;
            }
            let p = |u, z: f32| {
                a.at(x(u), y + 0.004, 0.)
                    .lerp(b.at(x(u), y + 0.004, 0.), z / 5.)
            };
            for i in 0..count {
                let z = i as f32 * step;
                m.quad(
                    p(0.85, z),
                    p(deck, z),
                    p(deck, z + width),
                    p(0.85, z + width),
                    TILE | joint,
                );
            }
            if code == "243" {
                if post && !signed {
                    block(
                        m,
                        a,
                        [x(column), (floor + roof) * 0.5, 0.],
                        [0.64, roof - floor, 0.68],
                        TILE | 0xd2c9b7,
                    );
                }
                for z in [1.35, 3.65] {
                    block(
                        m,
                        a,
                        [x(deck - 0.75), roof - 0.1, z],
                        [0.55, 0.12, 1.19],
                        LIT | 0xfffcea,
                    );
                }
            }
        }
        "239" | "241" => {
            // Advert frames above the door header, not reproductions of
            // the artwork. No unlocated stair arrows on the island floor.
            block(m, a, [x(0.12), 4.29, 2.5], [0.18, 0.77, 4.91], 0x414045);
            for z in [1.3, 3.7] {
                block(m, a, [x(0.22), 4.29, z], [0.03, 0.66, 2.32], LIT | 0xdedddb);
            }
            if code == "241" && post && !signed {
                // The extent of the wall is not visible. Turn short panels
                // over the post only, never across the open island centre.
                let profile = |theta: f32, z: f32| {
                    let (sin, cos) = theta.sin_cos();
                    a.at(
                        x(column - 0.33 - 0.86 * (1. - cos)),
                        roof - 0.91 + 0.86 * sin,
                        z,
                    )
                };
                for (i, color) in [0xf1f1e7, 0xb4d877, 0x96c855, 0xecefe4]
                    .into_iter()
                    .enumerate()
                {
                    let z = -0.66 + i as f32 * 0.33;
                    let end = z + 0.32;
                    let foot = |t| a.at(x(column - 0.33), floor, t);
                    m.quad(foot(z), foot(end), profile(0., end), profile(0., z), color);
                    for j in 0..6 {
                        let dt = std::f32::consts::FRAC_PI_2 / 6.;
                        let t = j as f32 * dt;
                        m.quad(
                            profile(t, z),
                            profile(t, end),
                            profile(t + dt, end),
                            profile(t + dt, z),
                            color,
                        );
                    }
                }
            }
        }
        "240" => {
            // Preserve the common sign face: a round sleeve large enough
            // to cover the square corners would cut through the lettering.
            if post && !signed {
                circle_column(
                    m,
                    a,
                    x(column),
                    floor,
                    0.46,
                    roof - floor,
                    REFLECT | 0xadb1b2,
                );
                for y in [floor, roof - 0.63] {
                    circle_column(m, a, x(column), y, 0.48, 0.09, REFLECT | STEEL);
                }
            }
            block(
                m,
                a,
                [x(1.08), roof - 0.09, 2.5],
                [0.66, 0.1, 0.84],
                0x363538,
            );
            for j in 0..12 {
                block(
                    m,
                    a,
                    [x(1.08), roof - 0.15, 2.13 + j as f32 * 0.067],
                    [0.61, 0.03, 0.022],
                    STEEL,
                );
            }
        }
        "242" if !island && post => {
            block(
                m,
                a,
                [x(deck - 0.28), (floor + roof) * 0.5, 0.],
                [0.56, roof - floor, 0.71],
                BRICK | 0xd7cdb5,
            );
            block(
                m,
                a,
                [x(deck - 0.29), floor + 0.07, 0.],
                [0.58, 0.14, 0.73],
                0x393633,
            );
        }
        _ => {}
    }
}

// Staggered glazed courses in station coordinates (scene.wgsl).
const BRICK: u32 = 70 << 24;
