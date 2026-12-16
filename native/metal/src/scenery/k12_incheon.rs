//! K1 152–161, Wikimedia Commons views in docs/photo-audit/k1.md.
//! Call after the outer-face skip. `deck` already ends at the island seam.
//! Colours and sections are visual matches, not surveys. Use the existing
//! bay rhythm, columns and sign anchors, not inferred track or stair layouts.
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
    if route.code != "K1" {
        return;
    }
    let x = |u: f32| edge + s * u;
    let run = |m: &mut Mesh, u, y, w, h, color| {
        m.beam(a.at(x(u), y, 0.), b.at(x(u), y, 0.), w, h, color);
    };
    let column = if island { deck * 0.72 } else { 3.37 };
    let code = stop.code.as_str();
    // Reface suspended_sign between its backing and the glyphs.
    if bay % 8 == 3 && deck >= 3.46 && matches!(code, "152" | "154" | "155" | "158") {
        let blue = match code {
            "154" => 0x325b99,
            "155" => 0x184993,
            _ => 0x235695,
        };
        block(m, a, [x(1.89), 4.98, 1.64], [3.06, 0.7, 0.174], blue);
        if matches!(code, "154" | "155") {
            block(m, a, [x(1.89), 4.75, 1.64], [3.04, 0.055, 0.184], 0xe8bd44);
        }
    }
    match code {
        // 20250703_1호선_부평역_승강장.jpg (2025-07-03, filename).
        // Turquoise light well between dark rails. Keep the opaque shared
        // roof intact: the luminous lining suggests daylight, not an opening.
        "152" => {
            let inner = if island { deck } else { deck * 0.5 };
            let half = inner.min(1.05);
            let y = roof - 0.16;
            for dir in [-1., 1.] {
                if island && dir > 0. {
                    continue;
                }
                let rim = inner + dir * half;
                strip(
                    m,
                    a,
                    b,
                    x(inner),
                    x(inner),
                    y,
                    y,
                    s * dir * half,
                    -0.27,
                    LIT | 0x70c8c3,
                );
                run(m, rim, y - 0.28, 0.13, 0.22, 0x465e60);
                for z in [0., 2.5] {
                    m.beam(
                        a.at(x(inner), y - 0.05, z),
                        a.at(x(rim), y - 0.32, z),
                        0.08,
                        0.1,
                        0x536c6d,
                    );
                }
            }
            // Finish the existing posts rather than add a second row.
            if post {
                let top = roof - 0.55;
                block(
                    m,
                    a,
                    [x(column), (floor + top) * 0.5, 0.],
                    [0.55, top - floor, 0.62],
                    0x388f9c,
                );
                for (h, color) in [(2.43, 0xd1caa1), (2.79, 0x4686a4)] {
                    block(m, a, [x(column), floor + h, 0.], [0.58, 0.35, 0.65], color);
                }
            }
            level(m, a, b, x(0.86), x(deck), floor + 0.007, GRANITE | 0x858c87);
        }
        // 백운역_승강장.jpg (2016-06-23): bright blue edge, pale
        // braces and mint post feet. The glazed overpass is outside a bay.
        "153" => {
            run(m, 0.09, roof - 0.19, 0.18, 0.38, 0x378ece);
            if post {
                m.beam(
                    a.at(x(column), roof - 1.18, 0.),
                    a.at(x(column * 0.55), roof - 0.49, 0.),
                    0.12,
                    0.14,
                    0xb5b5a5,
                );
                block(
                    m,
                    a,
                    [x(column), floor + 0.48, 0.],
                    [0.56, 0.96, 0.63],
                    0x89b8ad,
                );
            }
        }
        // Dongam_Station_3.JPG (2014-10-01), Ganseok_Station_3.JPG
        // (2014-10-04): sign close-ups only. Teal vs white girders,
        // blue sign with yellow rule. No old destinations or arrows.
        "154" | "155" => {
            let steel = if code == "154" { 0x467f78 } else { 0xd3d7cb };
            run(m, 0.85, roof - 0.22, 0.09, 0.44, steel);
            run(m, 0.85, roof - 0.45, 0.26, 0.05, steel);
            if post {
                block(
                    m,
                    a,
                    [x(deck * 0.5), roof - 0.57, 0.],
                    [deck, 0.07, 0.42],
                    steel,
                );
            }
        }
        // 20250703_1호선_주안역_승강장.jpg (2025-07-03, filename).
        // Curved transverse ribs. The stair opening and 4/3 assignment
        // cannot be located on this face from this view.
        "156" => {
            // The rib crowns between the outer eave and the support.
            let span = column * 0.5;
            let rib = |u: f32| {
                let rise = (u - span) / span;
                a.at(x(u), roof - 0.62 - 0.31 * rise * rise, 0.)
            };
            let step = column / 6.;
            for i in 0..6 {
                m.beam(
                    rib(step * i as f32),
                    rib(step * (i + 1) as f32),
                    0.18,
                    0.16,
                    0xc0c1b6,
                );
            }
            run(m, 0.22, roof - 0.48, 0.13, 0.89, 0xa8aca5);
            run(m, column, roof - 0.75, 0.17, 0.48, 0x47645b);
            if post {
                block(
                    m,
                    a,
                    [x(column), roof - 1.23, 0.],
                    [0.53, 1.34, 0.59],
                    0x467160,
                );
            }
        }
        // 도화역4.jpg (2016-07-13) is an entrance, not a platform.
        // Korail_Gyeongin_Line_Dohwa_Station.jpg (2008-05-10), distant
        // track view: only the blue canopy outline, not supports or PSDs.
        "157" => {
            run(m, 0.12, roof - 0.13, 0.24, 0.26, 0x477da9);
            level(m, a, b, x(0.), x(deck), roof + 0.025, 0x5999cb);
        }
        // Korail-Jemulpo_Station-Platform_2.jpg (2017-06-25).
        // Exposed service runs and turquoise column finish. Retain the
        // original base and sign clearance; no change to the yellow paving.
        "158" => {
            for u in [0.45, 0.66, 0.87] {
                run(m, u, roof - 0.64, 0.115, 0.115, 0xa6a59d);
            }
            if post {
                block(
                    m,
                    a,
                    [x(0.66), roof - 0.71, 0.],
                    [0.76, 0.06, 0.1],
                    0x676e71,
                );
                block(
                    m,
                    a,
                    [x(0.36), roof - 0.35, 0.],
                    [0.04, 0.7, 0.06],
                    0x676e71,
                );
                let bottom = floor + 0.7;
                let top = roof - 0.55;
                block(
                    m,
                    a,
                    [x(column), (bottom + top) * 0.5, 0.],
                    [0.535, top - bottom, 0.595],
                    0x398d89,
                );
            }
        }
        // 도원역_승강장.jpg (2016-07-13): bowed blue canopy lip.
        // Leave the cross-track catenary truss to the overhead builder.
        "159" => {
            let lip = [(0., 0.65), (0.43, 0.38), (1., 0.2), (1.16, 0.18)];
            for [(u, h), (v, k)] in lip.array_windows::<2>().copied() {
                strip(
                    m,
                    a,
                    b,
                    x(u),
                    x(u),
                    roof - h,
                    roof - h,
                    s * (v - u),
                    h - k,
                    0x6096b1,
                );
                m.beam(
                    a.at(x(u), roof - h, 0.),
                    a.at(x(v), roof - k, 0.),
                    0.13,
                    0.14,
                    0x53839c,
                );
            }
            run(m, 0.08, roof - 0.64, 0.16, 0.19, 0x477a98);
        }
        // 20260708_동인천역_승강장.jpg (2026-07-08, filename).
        // Follow k1_exterior's butterfly roof and round posts; add only
        // the thin framing across the translucent bays and dark paving.
        "160" => {
            if bay % 3 == 1 {
                let centre = deck * 0.5;
                for end in [0., deck - 0.24] {
                    let y = floor + 3.94;
                    let rise = (end - centre).abs() * 0.19;
                    m.beam(
                        a.at(x(centre), y, 2.5),
                        a.at(x(end), y + rise, 2.5),
                        0.055,
                        0.06,
                        0x345f77,
                    );
                }
            }
            level(m, a, b, x(0.86), x(deck), floor + 0.007, GRANITE | 0x888989);
        }
        // 20260708_1호선_인천역_승강장_2.jpg (2026-07-08, filename).
        // Light rectangular slabs. The open end, isolated paving repairs
        // and lattice mast are not repeated or used to infer a roof cutoff.
        "161" => {
            let count = ((deck - 0.86) / 0.58).ceil() as i32;
            let point = |u, t| {
                a.at(x(u), floor + 0.007, 0.)
                    .lerp(b.at(x(u), floor + 0.007, 0.), t)
            };
            for i in 0..count {
                let u = 0.86 + i as f32 * 0.58;
                let v = (u + 0.58).min(deck);
                let tint = if i % 2 == 0 { 0xc9c7c2 } else { 0xbebebd };
                level(m, a, b, x(u), x(v), floor + 0.005, GRANITE | tint);
                level(
                    m,
                    a,
                    b,
                    x(u),
                    x((u + 0.012).min(v)),
                    floor + 0.007,
                    0x80817e,
                );
                for j in 0..5 {
                    let t = (j as f32 + 0.5 * (i % 2) as f32) / 5.;
                    m.quad(
                        point(u, t),
                        point(u, t + 0.002),
                        point(v, t + 0.002),
                        point(v, t),
                        0x80817e,
                    );
                }
            }
        }
        _ => {}
    }
}
