//! Boarding-side details, 134–141. Commons filenames from docs/photo-audit/k1.md;
//! dates from the originals. These are single views, not measured sections:
//! spacing, colour and sizes are estimates, not evidence of identical platforms.
//! Keep the shared lights, PSDs, signs, seats and structural cores. The caller
//! skips outer faces; `deck` already ends at the centre of an island.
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
    if !matches!(route.code.as_str(), "K1" | "K1S" | "K1D" | "K1G") {
        return;
    }
    let x = |d| edge + s * d;
    let run = |m: &mut Mesh, d, y, w, h, c| {
        m.beam(a.at(x(d), y, 0.), b.at(x(d), y, 0.), w, h, c);
    };
    // Match the common support line, not the track axis or the opposite face.
    let column = if island { deck * 0.72 } else { 3.37 };
    let p = x(column);
    let signed = bay % 8 == 4;
    match stop.code.as_str() {
        // Q137143_Namyeong_A01.JPG, 2014-12-16. Silver round jackets,
        // two blue belts, green open rafters. No infill above the doors.
        "134" => {
            let green = 0x346951;
            run(m, column, roof - 0.61, 0.28, 0.24, green);
            for d in [0.16, 0.38, 0.58, 0.88] {
                run(m, deck * d, roof - 0.13, 0.09, 0.23, green);
            }
            for d in [0.25, deck - 0.1] {
                m.beam(
                    a.at(p, roof - 0.61, 0.),
                    a.at(x(d), roof - 0.16, 0.),
                    0.15,
                    0.2,
                    green,
                );
            }
            // Leave the common name board unobstructed on signed posts.
            if post && deck - column > 0.44 {
                let mut bottom = floor;
                for (top, paint) in [
                    (floor + 1.49, 0xb5b7b7),
                    (floor + 1.88, 0x204575),
                    (roof - 1.25, 0xd4d5cf),
                    (roof - 0.95, 0x244b78),
                    (roof - 0.62, 0xc0c4c2),
                ] {
                    let start = if signed { bottom.max(3.36) } else { bottom };
                    if top > start {
                        circle_column(m, a, p, start, 0.43, top - start, paint);
                    }
                    bottom = top;
                }
            }
        }
        // 20250815_1호선_용산역_승강장.jpg, 2025-08-15. Dark exposed
        // services over the PSD, pale panels on the aisle side. The blue
        // stair directory is local, not a repeated exit or platform number.
        "135" => {
            level(m, a, b, x(0.09), x(deck.min(1.55)), roof - 0.06, 0x454449);
            for d in [0.35, 0.48, 0.61] {
                run(m, d, roof - 0.43, 0.064, 0.064, 0x858383);
            }
            for z in [1.25, 3.75] {
                block(
                    m,
                    a,
                    [x(0.48), roof - 0.49, z],
                    [0.63, 0.06, 0.07],
                    0x69676a,
                );
                for d in [0.21, 0.75] {
                    block(m, a, [x(d), roof - 0.26, z], [0.03, 0.46, 0.03], 0x777575);
                }
            }
            if deck > 2.1 {
                level(m, a, b, x(1.91), x(deck), roof - 0.1, 0xd8d5c6);
                run(m, 1.93, roof - 0.18, 0.09, 0.27, 0xbab9b0);
            }
        }
        // 20250815_1호선_노량진역_승강장.jpg, 2025-08-15. Suspended
        // black display with green and amber lines. Use only the actual
        // service terminus, never a fabricated countdown or opposite route.
        "136" => {
            run(m, 0.42, roof - 0.32, 0.18, 0.55, 0x8a9090);
            run(m, 0.42, roof - 0.61, 0.29, 0.07, 0xb5b7b4);
            if bay % 8 == 7
                && deck >= 2.65
                && (edge - stop.side * 1.61).abs() < 0.01
                && let Some(end) = route.stops.last()
                && end.code != stop.code
                && stop.serve
            {
                let y = floor + 2.96;
                for d in [0.84, 2.16] {
                    m.beam(
                        a.at(x(d), y + 0.34, 2.5),
                        a.at(x(d), roof, 2.5),
                        0.045,
                        0.045,
                        0x565958,
                    );
                }
                block(m, a, [x(1.5), y, 2.5], [2.24, 0.72, 0.18], 0x171c20);
                let destination = format!("{}행", end.name);
                for side in [-1., 1.] {
                    let face = a.at(x(1.5), y, 2.5 - side * 0.1);
                    inscription(
                        m,
                        &stop.name,
                        face + a.up * 0.16,
                        a.r * side,
                        a.up,
                        1.98,
                        0.2,
                        LIT | 0x7cda87,
                    );
                    inscription(
                        m,
                        &destination,
                        face - a.up * 0.13,
                        a.r * side,
                        a.up,
                        1.98,
                        0.24,
                        LIT | 0xf4ab4e,
                    );
                }
            }
        }
        // 20250517_1호선_대방역_승강장.jpg, 2025-05-17 and
        // 20230711_신길역_승강장.jpg, 2023-07-11. Blue folded soffits.
        // Only Singil shows the turquoise post rows with black feet and
        // striped corner guards. Don't copy Daebang's photographed “2”.
        "137" | "138" => {
            let singil = stop.code == "138";
            let (blue, steel) = if singil {
                (0x285370, 0x91a29c)
            } else {
                (0x396687, 0xb0b9ba)
            };
            // Shallow pitch above the common lamp (roof - 0.33).
            let height = |d: f32| roof - 0.22 + 0.18 * d / deck;
            strip(
                m,
                a,
                b,
                edge,
                edge,
                height(0.),
                height(0.),
                s * deck,
                0.18,
                blue,
            );
            for i in 0..5 {
                let d = deck * (i as f32 + 0.5) / 5.;
                run(m, d, height(d) - 0.06, 0.075, 0.14, steel);
            }
            m.beam(
                a.at(edge, height(0.) - 0.15, 0.),
                a.at(x(deck), height(deck) - 0.15, 0.),
                0.17,
                0.24,
                steel,
            );
            if singil && post && deck - column > 0.31 {
                let black = 0x292d30;
                block(m, a, [p, floor + 0.36, 0.], [0.58, 0.72, 0.65], black);
                let h = roof - 0.55 - (floor + 0.72);
                block(
                    m,
                    a,
                    [p, floor + 0.72 + h * 0.5, 0.],
                    [0.57, h, 0.63],
                    0x41999b,
                );
                if !signed {
                    for z in [-0.32, 0.32] {
                        for i in 0..8 {
                            block(
                                m,
                                a,
                                [p - s * 0.25, floor + 1.08 + 0.13 * i as f32, z],
                                [0.09, 0.13, 0.04],
                                if i % 2 == 0 { 0xeac151 } else { black },
                            );
                        }
                    }
                }
            }
        }
        // 202403_L1_Platforms_at_Yeongdeungpo_Station.jpg, 2024-03-18.
        // Pale triangular steelwork at the near eave, not the crossing
        // bridge. The photo doesn't identify the Gwangmyeong shuttle face.
        "139" if route.code != "K1G" => {
            let steel = 0xa5a9a5;
            let d = 0.27;
            let top = roof - 0.12;
            let foot = roof - 0.98;
            for y in [top, foot] {
                run(m, d, y, 0.14, 0.1, steel);
            }
            let joint = |t, y| a.at(x(d), y, 0.).lerp(b.at(x(d), y, 0.), t);
            for i in 0..4 {
                let t = i as f32 * 0.25;
                let (from, to) = if i % 2 == 0 { (top, foot) } else { (foot, top) };
                m.beam(joint(t, from), joint(t + 0.25, to), 0.09, 0.08, steel);
            }
            // The web turns back under the corrugated roof in plan.
            let inner = deck - 0.16;
            run(m, inner, foot, 0.12, 0.09, steel);
            let apex = a.at(x(inner), foot, 0.).lerp(b.at(x(inner), foot, 0.), 0.5);
            for t in [0., 1.] {
                m.beam(joint(t, foot), apex, 0.075, 0.075, steel);
            }
        }
        // k1_sindorim_guro::Face::bay owns these roofs and their trusses,
        // columns, lamps and signs. Stay in the narrow strip before the
        // lamps (0.95 / 0.84 m inboard), even on a fenced full deck.
        // 20260815_1호선_신도림역_승강장.jpg, 2026-08-15. Cross ties
        // behind the vertical web; no second set of door-head triangles.
        "140" if !stop.aprons.is_empty() => {
            let steel = 0x657982;
            // The existing destination board starts 0.585 m inboard.
            run(m, 0.51, 4.23, 0.065, 0.07, steel);
            for (from, to) in [(0.03, 0.51), (0.51, 0.03)] {
                m.beam(
                    a.at(x(from), 4.23, 0.),
                    b.at(x(to), 4.23, 0.),
                    0.044,
                    0.045,
                    steel,
                );
            }
        }
        // 141_Guro_Platform_4_and_5.JPG, 2013-01-26. Parallel conduits
        // under the green beams; no inference of platform numbering.
        "141" if !stop.aprons.is_empty() => {
            for d in [0.28, 0.39, 0.5] {
                run(m, d, 4.53, 0.052, 0.054, 0x94968b);
            }
            block(m, a, [x(0.39), 4.48, 0.], [0.37, 0.05, 0.074], 0x537b62);
            for d in [0.22, 0.56] {
                block(m, a, [x(d), 4.56, 0.], [0.04, 0.17, 0.06], 0x537b62);
            }
        }
        _ => {}
    }
}
