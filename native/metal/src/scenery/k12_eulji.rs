//! K2 201–208. Commons photographs linked in docs/photo-audit/k2.md.
//! Dates are from the filenames. Finishes describe the photographed view,
//! not a survey of both platforms or a claim about later refurbishments.
//! Sizes and repetition follow the simulator's 5 m bays, existing posts and
//! sign clearances. `deck` ends at the centre seam on an island.
use super::*;

const BRICK: u32 = 70 << 24; // scene.wgsl: staggered glazed courses
const LAMP: u32 = LIT | 0xf4f6ff;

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
    if route.code != "K2" {
        return;
    }
    let code = stop.code.as_str();
    let x = |d: f32| edge + s * d;
    // A single representative cross-aisle detail, not a surveyed exit.
    let junction = bay == (stop.length / 20.).round() as i32 * 2;
    // Above the common suspended sign (top 5.37), below the structural beams.
    let ceiling = roof - 1.26;
    let h = ceiling - floor;
    let wall = |m: &mut Mesh, depth, y, height, color| {
        let u = x(deck - depth);
        strip(m, a, b, u, u, y, y, 0., height, color);
    };
    let soffit = match code {
        // 20250515_2호선_시청역_승강장.jpg (2025-05-15).
        // Dark borders around grey paving, brick drums and a right-angle
        // tactile junction. The stair position is not established.
        "201" => {
            level(m, a, b, x(0.23), x(deck), floor + 0.006, GRANITE | 0xb3b1ae);
            level(m, a, b, x(0.86), x(0.96), floor + 0.009, 0x595956);
            0xd6d1c6
        }
        // 20260801_을지로입구역_승강장.jpg (2026-08-01).
        // Small square pavers, advertising in fixed bays, split monitor.
        "202" => {
            if bay % 4 == 1 {
                // Fit a lightbox only between actual door pairs. Never
                // infer a door centre from the canopy's five-metre pitch.
                let d = ((stop.d - stop.length * 0.5) / 5.).round() * 5. + bay as f32 * 5.;
                let mut doors = platform_doors::positions(route, stop);
                if let Some(mut prev) = doors.next() {
                    for next in doors {
                        let z = (prev + next) * 0.5 - d;
                        let clear = next - prev - 2. * platform_doors::LEAF;
                        if (0.0..5.0).contains(&z) && clear > 2. {
                            block(m, a, [x(0.32), floor + 1.26, z], [0.08, 1.98, 1.86], STEEL);
                            // Only a neutral poster field, not a specific campaign.
                            // Unlit; mid-grey so the face does not read as a void.
                            block(
                                m,
                                a,
                                [x(0.37), floor + 1.26, z],
                                [0.025, 1.86, 1.74],
                                0x6b6e75,
                            );
                            break;
                        }
                        prev = next;
                    }
                }
            }
            0xded6ca
        }
        // 20260627_2호선_을지로3가역_승강장.jpg (2026-06-27).
        // Tiled return behind the wide aisle; no inferred room beyond it.
        "203" => {
            if !island && bay % 8 == 0 {
                block(
                    m,
                    a,
                    [x(deck - 0.67), floor + h * 0.5, 2.5],
                    [1.34, h, 2.45],
                    BRICK | 0xe0c99a,
                );
                block(
                    m,
                    a,
                    [x(deck - 0.68), floor + 0.07, 2.5],
                    [1.36, 0.14, 2.49],
                    0x39333a,
                );
            }
            0xd1cfc7
        }
        // Seoul-metro-204-Euljiro-4ga-station-platform-20181122-082334.jpg
        // (2018-11-22). Pale tiled projections, green-grey infill. These
        // are wall piers, not a second row of free-standing supports.
        "204" => {
            if !island {
                wall(m, 0.035, floor, h, TILE | 0x87a19a);
                if post {
                    // The tiled reveal steps back twice to meet the infill.
                    for (depth, span) in [(0.27, 2.42), (0.51, 1.97)] {
                        block(
                            m,
                            a,
                            [x(deck - depth * 0.5), floor + h * 0.5, 0.],
                            [depth, h, span],
                            TILE | 0xd6cbaa,
                        );
                    }
                    block(
                        m,
                        a,
                        [x(deck - 0.38), floor + h * 0.5, 0.],
                        [0.76, h, 1.52],
                        TILE | 0xe1d8b9,
                    );
                    block(
                        m,
                        a,
                        [x(deck - 0.39), floor + 0.09, 0.],
                        [0.78, 0.18, 1.56],
                        0x403b36,
                    );
                }
            }
            0xdcdad3
        }
        // 20250802_2호선_동대문역사문화공원역_승강장.jpg (2025-08-02).
        // Bright cross lights and wide display. Crowd hides the lower
        // finishes; leave those and the alignment to the common station.
        "205" => 0xe3e1db,
        // Seoul-metro-206-Sindang-station-platform-20181122-085852.jpg
        // (2018-11-22). Cream running bond and green band above wall seats.
        "206" => {
            if !island {
                wall(m, 0.075, floor, h, BRICK | 0xe4d2aa);
                wall(m, 0.09, floor + 1.98, 0.34, route.color);
                wall(m, 0.09, floor, 0.13, 0x393436);
                if bay % 8 == 5 {
                    seats(m, a, x(deck - 0.09), s, floor);
                }
            }
            0xd7d5ce
        }
        // 20260716_상왕십리역_승강장.jpg (2026-07-16). Build up the
        // panels either side of the seat recess, never cut the shared wall.
        "207" => {
            if !island {
                if bay % 8 == 5 {
                    wall(m, 0.08, floor, h, 0xdddcd6);
                    seats(m, a, x(deck - 0.09), s, floor);
                } else {
                    block(
                        m,
                        a,
                        [x(deck - 0.24), floor + h * 0.5, 2.5],
                        [0.46, h, 5.],
                        0xe9e7e1,
                    );
                    for z in [0.01, 1.25, 2.5, 3.75] {
                        block(
                            m,
                            a,
                            [x(deck - 0.48), floor + h * 0.5, z],
                            [0.024, h, 0.017],
                            0x9b9a96,
                        );
                    }
                    if bay % 8 == 1 {
                        block(
                            m,
                            a,
                            [x(deck - 0.53), 2.89, 2.5],
                            [0.1, 1.03, 3.45],
                            route.color,
                        );
                        let f = Frame {
                            p: a.at(0., 0., 2.5),
                            ..a
                        };
                        nameplate(m, route, stop, f, x(deck - 0.63), s, false);
                    }
                }
            }
            0xe4e2df
        }
        // 20250727_2호선_왕십리역_승강장.jpg (2025-07-27). Looking
        // across the aisle from a passage: panelled drum, metal foot and
        // branching ribs. No location for a new passage or shutter inferred.
        "208" => 0xd4cfc4,
        _ => return,
    };

    level(m, a, b, x(0.26), x(deck), ceiling, soffit);
    for z in [0.01, 1.25, 2.5, 3.75] {
        block(
            m,
            a,
            [x((deck + 0.26) * 0.5), ceiling - 0.01, z],
            [deck - 0.26, 0.024, 0.016],
            0x898984,
        );
    }
    if matches!(code, "202" | "204") {
        // Narrow joints over the common granite, below both tactile runs.
        // Interpolate the transverse seams on the same chord as the slab.
        let at = |u, t| {
            a.at(x(u), floor + 0.008, 0.)
                .lerp(b.at(x(u), floor + 0.008, 0.), t)
        };
        let grout = 0x948b80;
        for i in 1..(deck * 4.) as i32 {
            let u = i as f32 * 0.25;
            level(m, a, b, x(u), x(u + 0.008), floor + 0.006, grout);
        }
        for i in 0..20 {
            let t = i as f32 / 20.;
            m.quad(
                at(0.23, t),
                at(deck, t),
                at(deck, t + 0.0016),
                at(0.23, t + 0.0016),
                grout,
            );
        }
    }
    if matches!(code, "201" | "208") {
        let col = if island { deck * 0.72 } else { 3.37 };
        // Keep the shared station-name boards clear on signed posts.
        if post && (code == "201" || junction) && bay % 8 != 4 && col + 0.48 <= deck {
            drum(m, a, x(col), s, floor, ceiling, code == "201");
        }
        // One junction at the model's central bay, not a repeated exit.
        if junction && deck > 2.42 {
            let end = if island { deck } else { col };
            let pad = |m: &mut Mesh, lo, hi, z, w, y, color| {
                block(
                    m,
                    a,
                    [x((lo + hi) * 0.5), floor + y, z],
                    [hi - lo, 0.006, w],
                    color,
                );
            };
            pad(m, 0.84, end, 2.5, 0.31, 0.018, 0xe7b145);
            for z in [2.41, 2.5, 2.59] {
                pad(m, 0.84, end, z, 0.036, 0.024, 0xffce62);
            }
            pad(m, 1.94, 2.39, 2.5, 0.45, 0.03, (72 << 24) | 0xf6bc4c);
        }
    }
    if matches!(code, "207" | "208") {
        for z in [1.25, 3.75] {
            let u = x(deck * 0.42);
            let length = if code == "207" { 1.24 } else { 0.76 };
            block(m, a, [u, ceiling - 0.035, z], [0.76, 0.07, length], STEEL);
            block(
                m,
                a,
                [u, ceiling - 0.075, z],
                [0.67, 0.028, length - 0.09],
                LAMP,
            );
            if code == "208" {
                for offset in [-0.17, 0., 0.17] {
                    block(
                        m,
                        a,
                        [u + offset, ceiling - 0.1, z],
                        [0.018, 0.04, 0.67],
                        0xb4aca6,
                    );
                    block(
                        m,
                        a,
                        [u, ceiling - 0.1, z + offset],
                        [0.67, 0.04, 0.018],
                        0xb4aca6,
                    );
                }
            }
        }
    } else {
        for z in [1.25, 3.75] {
            block(
                m,
                a,
                [x(0.68), ceiling - 0.04, z],
                [0.28, 0.08, 2.38],
                STEEL,
            );
            for u in [0.62, 0.74] {
                block(m, a, [x(u), ceiling - 0.09, z], [0.08, 0.04, 2.28], LAMP);
            }
            if matches!(code, "203" | "204" | "205" | "206") {
                block(
                    m,
                    a,
                    [x(deck * 0.63), ceiling - 0.05, z],
                    [deck * 0.45, 0.1, 0.18],
                    LAMP,
                );
            }
        }
    }
    if matches!(code, "202" | "203" | "205") && bay % 8 == 7 && deck >= 4.2 {
        display(m, a, x(2.32), ceiling, code == "205");
    }
}

fn drum(m: &mut Mesh, a: Frame, x: f32, s: f32, floor: f32, ceiling: f32, brick: bool) {
    // Enclose the existing square core, including its 0.56 x 0.61 trim.
    for i in 0..20 {
        let point = |j: i32, radius, y| {
            let (sin, cos) = (j as f32 * std::f32::consts::TAU / 20.).sin_cos();
            a.at(x - s * radius * cos, y, radius * sin)
        };
        let panel = |m: &mut Mesh, r, lo, hi, color| {
            m.quad(
                point(i, r, lo),
                point(i + 1, r, lo),
                point(i + 1, r, hi),
                point(i, r, hi),
                color,
            );
        };
        panel(
            m,
            0.45,
            floor,
            ceiling,
            if brick { BRICK | 0x995741 } else { 0xd1c8be },
        );
        panel(
            m,
            0.46,
            floor,
            floor + 0.13,
            if brick { 0x473535 } else { REFLECT | 0x999691 },
        );
        if brick && !(3..17).contains(&i) {
            // Wrapped map backing and header only; no invented route diagram.
            panel(m, 0.458, floor + 0.87, floor + 2.19, 0xf0eee2);
            panel(m, 0.458, floor + 2.19, floor + 2.43, 0x242931);
        } else if !brick {
            for y in [floor + 1.16, floor + 2.32] {
                panel(m, 0.454, y, y + 0.018, 0x625e59);
            }
        }
    }
}

fn seats(m: &mut Mesh, a: Frame, wall: f32, s: f32, floor: f32) {
    for z in [1.3, 3.7] {
        block(
            m,
            a,
            [wall - s * 0.26, floor + 0.2, z],
            [0.39, 0.4, 0.08],
            STEEL,
        );
    }
    for i in 0..6 {
        let z = 1. + 0.6 * i as f32;
        block(
            m,
            a,
            [wall - s * 0.29, floor + 0.43, z],
            [0.56, 0.08, 0.57],
            0xb68e72,
        );
        block(
            m,
            a,
            [wall - s * 0.05, floor + 0.68, z],
            [0.08, 0.43, 0.57],
            0xb68e72,
        );
    }
}

fn display(m: &mut Mesh, a: Frame, x: f32, ceiling: f32, wide: bool) {
    let y = ceiling - 0.88;
    for dx in [-1.18, 1.18] {
        block(
            m,
            a,
            [x + dx, ceiling - 0.21, 2.5],
            [0.05, 0.42, 0.05],
            STEEL,
        );
    }
    block(m, a, [x, y, 2.5], [3.46, 0.96, 0.16], 0x202128);
    // Photo-time arrivals and video content are deliberately not baked in.
    if wide {
        block(m, a, [x, y, 2.5], [3.31, 0.82, 0.18], LIT | 0x222632);
    } else {
        for sign in [-1., 1.] {
            let z = 2.5 + sign * 0.09;
            block(
                m,
                a,
                [x - sign * 0.76, y, z],
                [1.8, 0.82, 0.03],
                LIT | 0x1c2230,
            );
            block(
                m,
                a,
                [x + sign * 0.93, y, z],
                [1.46, 0.82, 0.03],
                LIT | 0x577290,
            );
            block(
                m,
                a,
                [x - sign * 0.76, y - 0.32, z + sign * 0.02],
                [1.65, 0.036, 0.014],
                LIT | 0x19bc52,
            );
        }
    }
}
