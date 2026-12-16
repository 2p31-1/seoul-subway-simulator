//! K2 216–223. Wikimedia Commons files linked in docs/photo-audit/k2.md;
//! dates below are from filenames. Each photograph covers only one view.
//! Colours, dimensions and repetition fit the simulator's existing five-metre
//! grid, not a survey. No inferred passage depths, destinations or ad copy.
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
    if route.code != "K2" {
        return;
    }
    let code = stop.code.as_str();
    let x = |d: f32| edge + s * d;
    // Keep the common sign (top 5.37) visible below the panel ceiling.
    let lid = roof - 1.18;
    let wall = deck - 0.08;
    let column = if island { deck * 0.72 } else { 3.37 };
    let band = |m: &mut Mesh, d, y, h, c| strip(m, a, b, x(d), x(d), y, y, 0., h, c);
    // A representative clear bay for a local feature, not an assertion
    // about chainage. Avoid the common bench, post and hanging-sign bays.
    let feature = bay == 17;

    match code {
        // 2024-08-10: 20240810_2호선_잠실역_승강장.jpg
        "216" if !island => {
            let enamel = REFLECT | 0x238598;
            band(m, wall, floor, lid - floor, enamel);
            band(m, wall - 0.01, floor, 0.14, 0x323334);
            band(m, wall - 0.01, lid - 0.72, 0.028, 0x324953);
            for z in [0., 1.25, 2.5, 3.75] {
                block(
                    m,
                    a,
                    [x(wall), (lid + floor) * 0.5, z],
                    [0.035, lid - floor, 0.018],
                    0x244451,
                );
            }
            if feature {
                portal(m, a, x(wall), s, floor, lid, enamel);
            }
            level(m, a, b, x(0.28), x(deck), floor + 0.006, GRANITE | 0xdac4b7);
        }
        // 2025-07-21: 20250721_잠실새내역_승강장.jpg
        "217" if !island => {
            band(m, wall, floor, 1.13, TILE | 0x888888);
            band(m, wall, floor + 1.13, lid - floor - 1.13, TILE | 0xe7e4dc);
            band(m, wall - 0.01, floor + 1.11, 0.04, STEEL);
            if bay % 8 == 5 {
                let px = x(wall - 0.16);
                block(m, a, [px, floor + 1.03, 0.9], [0.32, 2.06, 0.88], 0xafb2b0);
                block(
                    m,
                    a,
                    [px - s * 0.17, floor + 1.03, 0.9],
                    [0.03, 1.94, 0.79],
                    0xd6d8d3,
                );
                block(
                    m,
                    a,
                    [px - s * 0.2, floor + 1., 1.18],
                    [0.045, 0.24, 0.04],
                    STEEL,
                );
                for z in [2.35, 3.95] {
                    block(
                        m,
                        a,
                        [x(wall - 0.3), floor + 0.2, z],
                        [0.41, 0.4, 0.06],
                        STEEL,
                    );
                }
                for z in [2.25, 2.85, 3.45, 4.05] {
                    block(
                        m,
                        a,
                        [x(wall - 0.3), floor + 0.44, z],
                        [0.55, 0.09, 0.58],
                        0x989c9d,
                    );
                    block(
                        m,
                        a,
                        [x(wall - 0.06), floor + 0.69, z],
                        [0.07, 0.45, 0.58],
                        0xa8abad,
                    );
                }
            }
        }
        // 2025-07-05: 20250705_2호선_종합운동장역_승강장.jpg
        "218" => {
            if feature {
                crossing(m, a, b, edge, s, deck, floor);
                board(m, a, x(2.18), lid, "9호선", 0x77613d);
            }
        }
        // 2026-08-17: 20260817_삼성역_승강장.jpg. The exposed services,
        // mesh and striped construction beams are not confirmed permanent.
        "219" => {
            level(m, a, b, x(0.84), x(deck), floor + 0.006, GRANITE | 0xded3c7);
            level(m, a, b, x(1.85), x(1.92), floor + 0.009, 0x77746f);
            if feature && deck > 3.1 {
                emergency(m, a, x(2.86), floor);
            }
            return;
        }
        // 2025-05-13: 20250513_2호선_선릉역_승강장.jpg
        "220" => {
            if feature {
                board(m, a, x(2.18), lid, "갈아타는 곳", 0x23252a);
            }
        }
        // 2025-07-05: 20250705_역삼역_승강장.jpg
        "221" if !island => {
            // Horizontal glazed courses, as in k1_dongdaemun.
            band(m, wall, floor, lid - floor, (70 << 24) | 0xb7caae);
            band(m, wall - 0.012, floor, 0.12, 0x484846);
            if feature {
                block(
                    m,
                    a,
                    [x(wall - 0.14), floor + 1.24, 2.5],
                    [0.28, 2.38, 3.76],
                    0x25252d,
                );
                for (z, width, color) in [
                    (1.09, 0.76, 0x909da6),
                    (1.91, 0.77, 0xc3bfb3),
                    (3.32, 1.86, 0xd9e6db),
                ] {
                    block(
                        m,
                        a,
                        [x(wall - 0.29), floor + 1.27, z],
                        [0.045, 1.35, width],
                        color,
                    );
                }
                // Two distinct display panes, without fabricating live data.
                let cx = x(2.18);
                block(m, a, [cx, lid - 0.27, 2.5], [1.51, 0.54, 0.12], STEEL);
                block(m, a, [cx, lid - 0.96, 2.5], [2.63, 0.94, 0.19], 0x25232b);
                for dx in [-0.64, 0.64] {
                    block(
                        m,
                        a,
                        [cx + dx, lid - 0.96, 2.5],
                        [1.23, 0.83, 0.21],
                        0x0e1221,
                    );
                }
            }
        }
        // 2026-08-08: 20260808_2호선_강남역_내선순환_승강장.jpg.
        // Only the white stair cheeks and yellow header at the island seam;
        // no flight or connection to the unseen mezzanine.
        "222" => {
            // scene.wgsl's staggered pavers require a 2.56 m wide quad.
            if deck >= 3.4 {
                level(m, a, b, x(0.84), x(3.4), floor + 0.006, 0x41bab3a6);
            }
            if feature && island && deck > 3.4 {
                crossing(m, a, b, edge, s, deck, floor);
                let width = deck - 2.75;
                block(
                    m,
                    a,
                    [x(2.86), (lid + floor) * 0.5, 4.1],
                    [0.22, lid - floor, 1.42],
                    0xe4e4e1,
                );
                for y in [0.79, 1.58, 2.37] {
                    block(m, a, [x(2.86), floor + y, 4.1], [0.23, 0.022, 1.44], STEEL);
                }
                block(
                    m,
                    a,
                    [x(deck - width * 0.5), lid - 0.74, 3.52],
                    [width, 1.48, 0.22],
                    0xdadbd8,
                );
                block(
                    m,
                    a,
                    [x(deck - width * 0.5), lid - 1.27, 3.39],
                    [width, 0.38, 0.074],
                    LIT | 0xffca28,
                );
                crate::fonts::lettering(
                    m,
                    crate::fonts::station("K2", true),
                    "나가는 곳",
                    a.at(x(deck - width * 0.5), lid - 1.27, 3.34),
                    a.r,
                    a.up,
                    width * 0.84,
                    0.2,
                    0x2b2924,
                    18.,
                );
            }
        }
        // 2018-11-23: Seoul-metro-223-Seoul-national-university-of-education-station-platform-20181123-142000.jpg
        // Historical finish only; later alterations not established.
        "223" if !island => {
            band(m, wall, floor, lid - floor, (70 << 24) | 0xd4d0bf);
            if feature {
                portal(m, a, x(wall), s, floor, lid, (70 << 24) | 0xd4d0bf);
                crossing(m, a, b, edge, s, wall, floor);
            }
        }
        _ => return,
    }

    if post && (code == "218" || code == "220") && column + 0.54 < deck {
        // Do not bury the existing station nameboard in a thicker jacket.
        if bay % 8 != 4 {
            jacket(
                m,
                a,
                x(column),
                floor,
                lid,
                code == "218",
                code == "220" && bay % 8 == 0,
            );
        }
    }
    let paint = match code {
        "216" => 0xcbbda9,
        "218" | "221" => 0xe0d9c9,
        _ => 0xe1dfda,
    };
    level(m, a, b, x(0.16), x(deck), lid, paint);
    band(m, 0.16, 3.9, lid - 3.9, paint);
    for i in 1..=4 {
        let d = deck * i as f32 / 5.;
        level(m, a, b, x(d), x(d + 0.017), lid - 0.008, 0x777470);
    }
    for z in [1.25, 3.75] {
        block(
            m,
            a,
            [x((deck + 0.16) * 0.5), lid - 0.009, z],
            [deck - 0.16, 0.018, 0.02],
            0x797672,
        );
    }
    let rows = if code == "217" { 2 } else { 1 };
    for d in [0.65, deck - 0.86].into_iter().take(rows) {
        level(m, a, b, x(d - 0.17), x(d + 0.17), lid - 0.026, STEEL);
        block(
            m,
            a,
            [x(d), lid - 0.064, 2.5],
            [0.18, 0.082, 4.54],
            LIT | 0xf4f7ff,
        );
    }
    if code == "216" {
        band(m, 0.18, 3.91, 0.71, 0x915f60);
    }
    if matches!(code, "221" | "222" | "223") {
        // Inclined lightboxes above, not on, the common moving doors.
        let p = |d, y, t| a.at(x(d), y, 0.).lerp(b.at(x(d), y, 0.), t);
        band(m, 0.17, 3.91, 0.68, 0x53575b);
        for t in [0.02, 0.52] {
            m.quad(
                p(0.2, 3.94, t),
                p(0.2, 3.94, t + 0.46),
                p(0.42, 4.56, t + 0.46),
                p(0.42, 4.56, t),
                LIT | 0xdce7ec,
            );
        }
    }
}

// Identify the transfer without inventing an arrow for the reverse view.
fn board(m: &mut Mesh, a: Frame, x: f32, lid: f32, text: &str, color: u32) {
    for dx in [-0.54, 0.54] {
        block(m, a, [x + dx, lid - 0.19, 2.5], [0.04, 0.38, 0.04], STEEL);
    }
    block(m, a, [x, lid - 0.62, 2.5], [1.7, 0.52, 0.12], color);
    for side in [-1., 1.] {
        crate::fonts::lettering(
            m,
            crate::fonts::station("K2", true),
            text,
            a.at(x, lid - 0.62, 2.5 - side * 0.07),
            a.r * side,
            a.up,
            1.48,
            0.26,
            LIT | 0xf6f5ed,
            18.,
        );
    }
}

fn portal(m: &mut Mesh, a: Frame, x: f32, s: f32, floor: f32, lid: f32, color: u32) {
    // Shallow relief against the uncut wall, with a returned soffit.
    let top = floor + 2.85;
    block(
        m,
        a,
        [x - s * 0.05, (top + floor) * 0.5, 2.5],
        [0.04, top - floor, 2.92],
        0x47535b,
    );
    for z in [0.9, 4.1] {
        block(
            m,
            a,
            [x - s * 0.26, (top + floor) * 0.5, z],
            [0.52, top - floor, 0.3],
            color,
        );
    }
    block(
        m,
        a,
        [x - s * 0.26, (lid + top) * 0.5, 2.5],
        [0.52, lid - top, 3.5],
        color,
    );
}

fn crossing(m: &mut Mesh, a: Frame, b: Frame, edge: f32, s: f32, end: f32, floor: f32) {
    let p = |d, y, t| {
        let x = edge + s * d;
        a.at(x, floor + y, 0.).lerp(b.at(x, floor + y, 0.), t)
    };
    for (lo, hi) in [(0.84, 2.01), (2.32, end)] {
        if hi <= lo {
            continue;
        }
        let mut bar = |t, w, h, c| {
            m.quad(
                p(lo, h, t),
                p(lo, h, t + w),
                p(hi, h, t + w),
                p(hi, h, t),
                c,
            )
        };
        bar(0.469, 0.062, 0.017, 0xd59e38);
        for t in [0.478, 0.496, 0.514] {
            bar(t, 0.007, 0.022, 0xffcd61);
        }
    }
}

fn jacket(m: &mut Mesh, a: Frame, x: f32, floor: f32, lid: f32, round: bool, dark: bool) {
    let n = if round { 16 } else { 8 };
    let point = |i: i32, y| {
        let angle = ((i % n) as f32 + 0.5) * std::f32::consts::TAU / n as f32;
        let (sin, cos) = angle.sin_cos();
        a.at(x + cos * 0.53, y, sin * 0.53)
    };
    let skin = if dark { 0x22252a } else { 0xf0eeeb };
    if dark {
        // Keep the lettering on the flat of the chamfered jacket.
        for side in [-1., 1.] {
            crate::fonts::lettering(
                m,
                crate::fonts::station("K2", true),
                "갈아타는 곳",
                a.at(x, floor + 1.51, -side * 0.5),
                a.r * side,
                a.up,
                0.38,
                0.1,
                0xf7f6ed,
                16.,
            );
            for dx in [-0.08, 0.08] {
                block(
                    m,
                    a,
                    [x + dx, floor + 1.34, side * 0.496],
                    [0.082, 0.082, 0.012],
                    0xe6b637,
                );
            }
        }
    }
    for i in 0..n {
        let mut face = |lo, hi, c| {
            m.quad(
                point(i, lo),
                point(i + 1, lo),
                point(i + 1, hi),
                point(i, hi),
                c,
            )
        };
        face(floor, floor + 0.11, STEEL);
        face(floor + 0.11, floor + 1.72, skin);
        face(floor + 1.72, floor + 1.75, STEEL);
        face(floor + 1.75, lid, skin);
        if round && i % 4 == 0 {
            let p = point(i, floor);
            let q = point(i, lid);
            let side = (point(i + 1, floor) - point(i - 1, floor)) * 0.06;
            let lift = (p - a.at(x, floor, 0.)) * 0.01;
            m.quad(
                p - side + lift,
                p + side + lift,
                q + side + lift,
                q - side + lift,
                STEEL,
            );
        }
    }
}

fn emergency(m: &mut Mesh, a: Frame, x: f32, floor: f32) {
    // Narrow freestanding SOS / INFORMATION totem, seen end-on.
    block(m, a, [x, floor + 1.08, 2.5], [0.34, 2.16, 0.29], 0xe6e3db);
    for side in [-1., 1.] {
        for (text, height, width, color) in [
            ("SOS", 1.72, 0.38, 0xa52827),
            ("INFORMATION", 0.94, 1.04, 0x363332),
        ] {
            crate::fonts::lettering(
                m,
                crate::fonts::station("K2", true),
                text,
                a.at(x, floor + height, 2.5 - side * 0.152),
                -a.up,
                a.r * side,
                width,
                0.17,
                color,
                16.,
            );
        }
    }
}
