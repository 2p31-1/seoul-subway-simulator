//! docs/photo-audit/k1.md, P142–P150 and P144-1. Compared the linked
//! Commons 500 px platform views directly (2026-12-16 KST). Dates marked
//! "filename" below are not EXIF. Colours, section sizes and repetition fit
//! the existing 5 m bays, not a survey. No inference about other tracks,
//! current PSD coverage, platform numbers or the extent of each roof type.
use super::*;

// Wrap the existing square post and its projecting trim. Leave the original
// station board exposed on signed posts rather than burying its lettering.
fn jacket(
    m: &mut Mesh,
    a: Frame,
    x: f32,
    floor: f32,
    roof: f32,
    signed: bool,
    round: bool,
    paint: u32,
) {
    let section = |m: &mut Mesh, bottom, top| {
        if round {
            circle_column(m, a, x, bottom, 0.45, top - bottom, paint);
        } else {
            block(
                m,
                a,
                [x, (bottom + top) * 0.5, 0.],
                [0.58, top - bottom, 0.64],
                paint,
            );
        }
    };
    if signed {
        section(m, floor, 2.44);
        section(m, 3.34, roof - 0.12);
    } else {
        section(m, floor, roof - 0.12);
    }
}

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
    if !matches!(route.code.as_str(), "K1S" | "K1D" | "K1G") {
        return;
    }
    let x = |t| edge + s * t;
    let run = |m: &mut Mesh, t, y, w, h, color| {
        m.beam(a.at(x(t), y, 0.), b.at(x(t), y, 0.), w, h, color);
    };
    let code = stop.code.as_str();
    if code == "P144-1" && route.code == "K1G" && !island {
        // K410_Gwangmyeong_Platform_for_Yeongdeungpo.JPG (2013). Only
        // the passage: keep k1_exterior's round posts, blue beams and sign.
        // Coarsened perforations inside its four-by-four panel grid.
        let wall = x(deck - 0.047);
        for row in 0..4 {
            for i in 0..16 {
                let t = (i as f32 + 0.5) / 16.;
                for j in 0..3 {
                    let y = floor + 0.42 + row as f32 * 0.94 + j as f32 * 0.25;
                    let p = a.at(wall, y, 0.).lerp(b.at(wall, y, 0.), t);
                    let u = a.up * 0.047;
                    let v = a.f * 0.035;
                    m.quad(p, p + v, p + v + u, p + u, 0x969895);
                }
            }
        }
        if post {
            m.beam(
                a.at(x(deck - 0.08), floor + 3.39, 0.),
                a.at(x(deck - 0.48), floor + 3.79, 0.),
                0.39,
                0.18,
                0xdbd9cc,
            );
        }
        return;
    }
    // Match station()'s support centres. `deck` already ends at the
    // midline of an island; never mirror a second wing across that line.
    let axis = if island { deck * 0.72 } else { 3.37 };
    let column = x(axis);
    let signed = bay % 8 == 4;
    // Keep even the widest band clear of the 2.32 m tactile strip.
    let clad = post && axis > 2.79 && deck - axis > 0.47;
    let wrap = |m: &mut Mesh, round, paint| {
        if clad {
            jacket(m, a, column, floor, roof, signed, round, paint);
        }
    };
    let cross = |m: &mut Mesh, t, y, end, height, w, h, paint| {
        m.beam(a.at(x(t), y, 0.), a.at(x(end), height, 0.), w, h, paint);
    };
    let low = roof - 0.62;
    // These three views show a low rail opposite the screens. Do not
    // fence an island's centre or remove the existing outer parapet.
    if !island && matches!(code, "P145" | "P146" | "P148") {
        for y in [0.61, 1.07] {
            run(m, deck - 0.15, floor + y, 0.055, 0.055, 0xbabbb3);
        }
        for z in [0., 2.5] {
            block(
                m,
                a,
                [x(deck - 0.15), floor + 0.54, z],
                [0.06, 1.08, 0.06],
                0x969993,
            );
        }
    }
    // Bring the light face down below the added roof lining, at the
    // original fixture inset. Keep the stock hangers and sign bays.
    if matches!(code, "P144" | "P145" | "P146" | "P148" | "P150") && deck > 1.91 {
        run(m, 1.76, low, 0.17, 0.57, 0x878b85);
        block(
            m,
            a,
            [x(1.76), low - 0.31, 2.5],
            [0.15, 0.06, 4.49],
            LIT | 0xeaf8e9,
        );
    }
    match code {
        // Q54328_Gasan_Digital_Complex_A02.JPG (2013-07-15). Exposed
        // green haunches and slatted timber; the post base is obscured.
        "P142" => {
            let green = 0x387d68;
            run(m, axis, low, 0.25, 0.23, green);
            run(m, 0.47, roof - 0.18, 0.13, 0.29, green);
            if post {
                cross(m, 0.18, low, deck - 0.1, low, 0.24, 0.18, green);
                for t in [axis * 0.55, (axis + deck) * 0.5] {
                    cross(m, axis, low - 0.91, t, low, 0.15, 0.15, green);
                }
            }
            if bay % 8 == 2 && deck - axis > 0.81 {
                for i in 0..5 {
                    let t = axis + 0.29 + i as f32 * 0.105;
                    block(
                        m,
                        a,
                        [x(t), floor + 0.466, 2.14],
                        [0.094, 0.02, 2.79],
                        0xc58652,
                    );
                }
            }
        }
        // 20261023_독산역_승강장_2.jpg (filename 2026-10-23). Tile,
        // two brown courses and glazing; no visible roof section.
        "P143" => {
            wrap(m, true, TILE | 0xd7d4c4);
            if clad {
                for y in [0.89, 1.14] {
                    circle_column(m, a, column, floor + y, 0.46, 0.14, TILE | 0x815644);
                }
            }
            if !island {
                let t = deck - 0.09;
                strip(
                    m,
                    a,
                    b,
                    x(t),
                    x(t),
                    floor + 1.,
                    floor + 1.,
                    0.,
                    1.77,
                    crate::mesh::GLASS | 0xbacac5,
                );
                run(m, t, floor + 2.74, 0.07, 0.08, 0xa6aba6);
            }
        }
        // 20230711_금천구청역_승강장.jpg (2023), 20230711_석수역_승강장.jpg
        // (filename 2023-07-11), 20230712_관악역_승강장.jpg (filename
        // 2023-07-12). Rising wings; blue underside at Geumcheon,
        // pale round shaft at Seoksu, green shaft and braces at Gwanak.
        "P144" | "P145" | "P146" => {
            let (paint, skin) = match code {
                "P144" => (0x328067, 0x627d9e),
                "P145" => (0xb4bbad, 0xb8bfbe),
                _ => (0x528d79, 0x919b94),
            };
            wrap(m, true, paint);
            run(m, axis, low - 0.22, 0.32, 0.29, paint);
            for end in [0.12, deck - 0.09] {
                let rise = (end - axis).abs() * 0.16;
                strip(
                    m,
                    a,
                    b,
                    x(axis),
                    x(axis),
                    low,
                    low,
                    s * (end - axis),
                    rise,
                    skin,
                );
                let t = (axis + end) * 0.5;
                run(m, t, low + rise * 0.5 - 0.07, 0.09, 0.14, paint);
                if post {
                    cross(
                        m,
                        axis,
                        low - 0.15,
                        end,
                        low + rise - 0.15,
                        0.18,
                        0.28,
                        paint,
                    );
                    if code == "P146" {
                        cross(
                            m,
                            axis,
                            low - 0.9,
                            t,
                            low + rise * 0.5 - 0.18,
                            0.12,
                            0.12,
                            paint,
                        );
                    }
                }
            }
        }
        // 20260707_안양역_승강장.jpg (filename 2026-07-07). One
        // white panelled pier per face, grey soffit and green LED boxes.
        // Do not repeat the photographed track number or train message.
        "P147" => {
            wrap(m, false, 0xe3e1da);
            for i in 0..8 {
                run(
                    m,
                    (i as f32 + 0.5) * deck / 8.,
                    roof - 0.03,
                    0.027,
                    0.055,
                    0x767777,
                );
            }
            if post && bay % 8 == 0 && axis > 2.1 {
                let t = axis - 1.06;
                let y = floor + 2.91;
                block(
                    m,
                    a,
                    [x(t), (y + low) * 0.5, 0.],
                    [0.06, low - y, 0.06],
                    0x494e49,
                );
                block(m, a, [x(t), y, 0.], [1.42, 0.49, 0.26], 0x555c58);
                block(m, a, [x(t), y, 0.], [1.3, 0.38, 0.27], 0x123f32);
                for face in [-1., 1.] {
                    for row in [-0.075, 0.075] {
                        block(
                            m,
                            a,
                            [x(t), y + row, face * 0.14],
                            [1.05, 0.035, 0.014],
                            LIT | 0x61e19c,
                        );
                    }
                }
            }
        }
        // 20260707_명학역_승강장.jpg (filename 2026-07-07) and
        // Gunpo_Stn._Platform.jpg (2015-08-01). Curved green ribs and
        // striped shafts. Only Gunpo shows clear roof inserts; these
        // overlay the stock roof, not a cut-through skylight.
        "P148" | "P150" => {
            let gunpo = code == "P150";
            let steel = if gunpo { 0x377764 } else { 0x206c57 };
            wrap(m, true, if gunpo { 0x70a995 } else { 0x55aaa2 });
            if clad && !signed {
                circle_column(m, a, column, floor + 1.24, 0.46, 0.22, 0xb54737);
                circle_column(m, a, column, floor + 1.29, 0.465, 0.12, 0xe0b655);
            }
            run(m, axis, low - 0.09, 0.33, 0.31, steel);
            for end in [0.12, deck - 0.09] {
                let point = |i: i32| {
                    let u = i as f32 / 5.;
                    (axis + (end - axis) * u, low + u * (1.08 - 0.76 * u))
                };
                for i in 0..5 {
                    let (t, y) = point(i);
                    let (next, h) = point(i + 1);
                    let panel = if gunpo && i == 3 {
                        crate::mesh::GLASS | 0xaedace
                    } else {
                        0x8b9984
                    };
                    strip(m, a, b, x(t), x(t), y, y, s * (next - t), h - y, panel);
                    if i % 2 == 0 {
                        run(m, next, h - 0.06, 0.08, 0.12, steel);
                    }
                    cross(m, t, y - 0.14, next, h - 0.14, 0.15, 0.25, steel);
                }
            }
        }
        // 20250517_금정역_승강장.jpg (filename 2025-05-17). Blue
        // upright and exposed triangulated truss, not a solid fascia.
        "P149" => {
            wrap(m, false, 0x3988a5);
            let steel = 0x908c7f;
            for end in [0.14, deck - 0.1] {
                let top = roof - 0.13;
                for y in [top, low - 0.28] {
                    cross(m, axis, y, end, y, 0.09, 0.09, steel);
                }
                let step = (end - axis) / 4.;
                for i in 0..4 {
                    let t = axis + step * i as f32;
                    let (y, h) = if i % 2 == 0 {
                        (top, low - 0.28)
                    } else {
                        (low - 0.28, top)
                    };
                    cross(m, t, y, t + step, h, 0.055, 0.055, steel);
                }
                run(m, end, low - 0.28, 0.09, 0.1, steel);
            }
        }
        _ => {}
    }
}
