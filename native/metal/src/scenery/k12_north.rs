//! Gyeongwon line, Yeoncheon to Ganeung. Commons views in docs/photo-audit/k1.md
//! and k1-platform-evidence.md. Colours, sections and pitches are estimates.
//! Keep the shared slabs, lighting, signs, doors and columns. Only Jihaeng
//! replaces the shared island roof; other bright soffits simulate daylight.
use super::*;

pub(super) fn replaces_roof(route: &str, stop: &str) -> bool {
    matches!(route, "K1" | "K1S") && stop == "104"
}

pub(super) fn replaces_wall(route: &str, stop: &str) -> bool {
    matches!(route, "K1" | "K1S") && stop == "109"
}

#[test]
fn north_replacements_match_both_directions_and_platform_layouts() {
    let mut counts = [0; 4];
    for route in Route::catalog() {
        for stop in &route.stops {
            let roof = replaces_roof(&route.code, &stop.code);
            let wall = replaces_wall(&route.code, &stop.code)
                || k12_dobong::replaces_wall(&route.code, &stop.code);
            if !roof && !wall {
                continue;
            }
            let f = route.sample(stop.d);
            assert!(!f.tunnel && f.gap >= 2.);
            assert_eq!(roof, stop.side == f.side && f.gap >= 6.);
            counts[match stop.code.as_str() {
                "104" => 0,
                "109" => 1,
                "112" => 2,
                "122" => 3,
                _ => unreachable!(),
            }] += 1;
        }
    }
    // K1 and K1S in both directions; K1D also calls at 112 and 122.
    assert_eq!(counts, [4, 4, 6, 6]);
}

// Jihaeng_Station_Platforms.JPG (2007-11-24): the two roads share a barrel
// roof. Direction unidentified; each side contributes half, in either run.
fn jihaeng(m: &mut Mesh, a: Frame, b: Frame, edge: f32, s: f32, deck: f32, roof: f32, post: bool) {
    let steel = 0x989fa2;
    // This island sits between tracks 28.76 m apart. Start at their midpoint
    // and reach 2.35 m beyond each track, not just to the platform doors.
    let point = |f: Frame, t: f32| {
        let mid = offset(f) * 0.5;
        let x = mid - s * (f.gap * 0.5 + 2.35) * t;
        // The lower chord above the tracks must clear the 6.695 m wire gantry.
        f.at(x, roof + 3.25 - 2.38 * t * t, 0.)
    };
    let mut left = 0.;
    for right in [0.13, 0.26, 0.39, 0.52, 0.64, 0.76, 0.88, 1.] {
        let (p, q) = (point(a, left), point(a, right));
        let glass = left >= 0.52 && right <= 0.76;
        let panel = if glass {
            crate::mesh::GLASS | 0xcce2e9
        } else {
            0x81888a
        };
        m.quad(p, point(b, left), point(b, right), q, panel);
        m.beam(p - a.up * 0.12, q - a.up * 0.12, 0.19, 0.26, steel);
        m.beam(q, point(b, right), 0.11, 0.17, steel);
        left = right;
    }
    // Carry the lamp and the two hanging sign rods below the raised vault.
    for (inset, y) in [(0.85, 6.93), (1.76, roof - 0.18), (2.93, 6.93)] {
        let x = edge + s * inset;
        m.beam(a.at(x, y, 0.), b.at(x, y, 0.), 0.15, 0.19, steel);
        let t = (deck - inset) / (a.gap * 0.5 + 2.35);
        m.beam(a.at(x, y, 0.), point(a, t) - a.up * 0.12, 0.1, 0.1, steel);
    }
    if post {
        let foot = a.at(edge + s * deck * 0.72, roof - 0.27, 0.);
        for t in [0.13, 0.26, 0.39] {
            m.beam(foot, point(a, t) - a.up * 0.12, 0.31, 0.26, steel);
        }
    }
}

pub(super) fn railing(m: &mut Mesh, a: Frame, b: Frame, x: f32, floor: f32, color: u32) {
    for h in [0.16, 0.93, 1.12] {
        m.beam(
            a.at(x, floor + h, 0.),
            b.at(x, floor + h, 0.),
            0.052,
            0.052,
            color,
        );
    }
    for i in 0..20 {
        let p = a.at(x, floor, 0.).lerp(b.at(x, floor, 0.), i as f32 / 20.);
        let (base, top, w) = if i % 5 == 0 {
            (0., 1.12, 0.065)
        } else {
            (0.16, 0.93, 0.025)
        };
        m.beam(p + a.up * base, p + a.up * top, w, w, color);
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
    if !matches!(route.code.as_str(), "K1" | "K1S") {
        return;
    }
    // deck already stops at the island centre. Follow the shared post axis.
    let x = |u: f32| edge + s * u;
    let axis = if island { deck * 0.72 } else { 3.37 };
    let run = |m: &mut Mesh, u, y, w, h, c| {
        m.beam(a.at(x(u), y, 0.), b.at(x(u), y, 0.), w, h, c);
    };
    let rib = |m: &mut Mesh, u, y, v, z, w, h, c| {
        m.beam(a.at(x(u), y, 0.), a.at(x(v), z, 0.), w, h, c);
    };
    let lip = |m: &mut Mesh, color| {
        run(m, 0.10, roof - 0.18, 0.14, 0.36, color);
        run(m, 0.14, roof - 0.37, 0.25, 0.045, color);
    };
    let rail = |m: &mut Mesh, color| railing(m, a, b, x(deck - 0.19), floor, color);

    match stop.code.as_str() {
        // Q483790_Yeoncheon_05.jpg / Q483775_Jeongok_02.jpg (2025-02-07).
        // Bent transverse steel, dark corrugated bays and pale longitudinal
        // panels. Jeongok's exposed blue framing has slender diagonal stays.
        "100-3" | "100-2" => {
            let jeongok = stop.code == "100-2";
            let steel = if jeongok { 0x476379 } else { 0x686c70 };
            lip(m, steel);
            let channel = deck * 0.34;
            level(m, a, b, x(0.18), x(deck), roof - 0.03, 0x606164);
            level(
                m,
                a,
                b,
                x(channel - 0.28),
                x(channel + 0.28),
                roof - 0.05,
                0xc2c2b7,
            );
            for u in [channel - 0.31, channel + 0.31, axis] {
                run(m, u, roof - 0.13, 0.085, 0.24, steel);
            }
            let knee = roof - if post { 0.59 } else { 0.44 };
            rib(m, 0.1, roof - 0.25, axis, knee, 0.16, 0.21, steel);
            rib(m, axis, knee, deck - 0.04, roof - 0.29, 0.16, 0.21, steel);
            if post {
                // Slim silver faces on the existing square supports, not an
                // additional row through the passenger aisle.
                for dz in [-0.22, 0.22] {
                    block(
                        m,
                        a,
                        [x(axis - 0.29), (floor + knee) * 0.5, dz],
                        [0.06, knee - floor, 0.065],
                        REFLECT | 0xb3b6b5,
                    );
                }
                if jeongok {
                    rib(
                        m,
                        axis - 0.26,
                        knee - 0.37,
                        0.21,
                        roof - 0.32,
                        0.065,
                        0.08,
                        0xacb4b4,
                    );
                }
            }
        }
        // Cheongsan, night, capture date unknown (not the dated exterior):
        // https://file.alphawiki.org/e4/e4c04508737e223d9c6a44af49c9940c820a1f5a22ca64225d6f8a826bbd25c5.webp
        // Dark rafters, pendant spots and a three-tier window screen. The
        // view shows reflections only; retain the backing behind the panes.
        "100-1" => {
            let steel = 0x343942;
            level(m, a, b, x(0.05), x(deck), roof - 0.06, 0x24282c);
            for u in [0.18, deck - 0.20] {
                run(m, u, roof - 0.23, 0.18, 0.37, steel);
            }
            let mid = deck * 0.5;
            for u in [0.08, deck - 0.08] {
                rib(m, u, roof - 0.43, mid, roof - 0.19, 0.18, 0.21, steel);
            }
            if bay % 8 != 3 {
                block(m, a, [x(mid), roof - 0.4, 0.], [0.04, 0.32, 0.04], steel);
                block(m, a, [x(mid), roof - 0.56, 0.], [0.31, 0.09, 0.31], steel);
                block(
                    m,
                    a,
                    [x(mid), roof - 0.62, 0.],
                    [0.25, 0.035, 0.25],
                    LIT | 0xfff9ef,
                );
            }
            if !island {
                let wall = deck - 0.09;
                let frame = 0xbfc1c1;
                strip(m, a, b, x(wall), x(wall), floor, floor, 0., 1., 0xd0ceca);
                strip(
                    m,
                    a,
                    b,
                    x(wall),
                    x(wall),
                    floor + 1.,
                    floor + 1.,
                    0.,
                    2.46,
                    REFLECT | 0x374246,
                );
                run(m, wall - 0.04, floor + 0.06, 0.10, 0.12, 0x48494b);
                for h in [1., 1.9, 2.54, 3.46] {
                    run(m, wall - 0.05, floor + h, 0.12, 0.09, frame);
                }
                for i in 0..4 {
                    block(
                        m,
                        a,
                        [x(wall - 0.04), floor + 2.23, i as f32 * 1.25],
                        [0.095, 2.46, 0.095],
                        frame,
                    );
                }
                // Polished vertical drain beside the grey wall piers.
                if post {
                    block(
                        m,
                        a,
                        [x(deck - 0.29), (floor + roof) * 0.5, 0.],
                        [0.39, roof - floor, 0.46],
                        0x96979c,
                    );
                    circle_column(
                        m,
                        a,
                        x(deck - 0.52),
                        floor,
                        0.08,
                        roof - floor,
                        REFLECT | 0xadb2b6,
                    );
                }
            }
        }
        // Korail_Gyeongwon_Line_Soyosan_Station_Platform1.jpg (2007).
        // High view: only the pale roof edge, not the stair barrel or doors.
        "100" => lip(m, 0xa1abad),
        // Dongducheon_Station_Platform.jpg (2007-12-28). Blue fascia,
        // curved grey ribs and a narrow suspended run. The glazed bridge
        // and railings at the platform end are not repeating bay fittings.
        "101" => {
            lip(m, 0x2873a2);
            run(m, deck * 0.28, roof - 0.19, 0.16, 0.24, 0xbfc2ba);
            let mid = deck * 0.54;
            rib(m, 0.1, roof - 0.33, mid, roof - 0.09, 0.13, 0.15, 0x999b91);
            rib(
                m,
                mid,
                roof - 0.09,
                deck - 0.05,
                roof - 0.29,
                0.13,
                0.15,
                0x999b91,
            );
        }
        // Bosan_train_station_north.jpg (2008-05). Green end rails, not a
        // platform-length fence. Keep the boarding edge and gates clear.
        "102" => {
            let north = if route.dir > 0 {
                bay
            } else {
                (stop.length / 5.).round() as i32 - 1 - bay
            };
            if !island && north < 2 {
                rail(m, 0x426858);
            }
        }
        // Dongducheonjungang towards Bosan, 2024-06, kotonoha_seki:
        // https://note.com/ktnh/n/n0d128ef1e927 / 1724659761180-Bi8VBMLEc8.jpg
        // Warm corrugated lining, grey pitched frames with fine purlins.
        // The daylight gap is visible in the distance only; no full-length
        // skylight or inferred track covering. Retain shared tactile markers.
        "103" => {
            let steel = 0x928d86;
            let ridge = deck * 0.42;
            for u in [0.04, deck - 0.04] {
                let rise = 0.20;
                strip(
                    m,
                    a,
                    b,
                    x(u),
                    x(u),
                    roof - 0.25,
                    roof - 0.25,
                    s * (ridge - u),
                    rise,
                    0xb8aa99,
                );
                for i in 1..5 {
                    let t = i as f32 / 5.;
                    run(
                        m,
                        u + (ridge - u) * t,
                        roof - 0.28 + rise * t,
                        0.054,
                        0.08,
                        steel,
                    );
                }
                for t in [0., 0.5] {
                    let p = |v, y| a.at(x(v), y, 0.).lerp(b.at(x(v), y, 0.), t);
                    m.beam(p(u, roof - 0.35), p(ridge, roof - 0.15), 0.14, 0.21, steel);
                }
            }
            run(m, ridge, roof - 0.12, 0.14, 0.16, steel);
            // Grey paving and short transverse dark inlays behind the
            // warning strip. Stay below both existing raised tactile runs.
            level(m, a, b, x(0.24), x(deck), floor + 0.004, GRANITE | 0xa29f9c);
            if post && deck > 1.4 {
                let p = |u, t| {
                    a.at(x(u), floor + 0.008, 0.)
                        .lerp(b.at(x(u), floor + 0.008, 0.), t)
                };
                m.quad(
                    p(1.2, 0.46),
                    p(1.2, 0.50),
                    p(deck, 0.50),
                    p(deck, 0.46),
                    0x494849,
                );
            }
        }
        "104" if island => jihaeng(m, a, b, edge, s, deck, roof, post),
        // 20210626_덕정역_승강장.jpg (filename date): paired
        // curved beams with daylight along doors; not the isolated red kiosk.
        // Deokgye-pf.png (2021-08-23): cream barrel with a brighter crown.
        // Model only the shoulders above the deck, not a cross-track span.
        "105" | "106" => {
            let (steel, lining, drop, light) = match stop.code.as_str() {
                "105" => (0xb4aaa0, 0x655f5d, 0.58, 0.12),
                _ => (0xb0a99b, 0xd3cabc, 0.93, 0.37),
            };
            // The shared lamp is 1.76 m in, its top 0.27 m below the roof.
            // Reduce the fall on narrow half-decks rather than burying it.
            let drop = f32::min(drop, 0.18 * (deck / 1.86).powi(2));
            let y = |t: f32| roof - 0.08 - drop * t * t;
            let mut prev = 0.;
            for t in [light, 0.54, 0.78, 0.99] {
                let (u, v) = (deck * prev, deck * t);
                let panel = if prev == 0. { LIT | 0xd6dcd9 } else { lining };
                strip(
                    m,
                    a,
                    b,
                    x(u),
                    x(u),
                    y(prev),
                    y(prev),
                    s * (v - u),
                    y(t) - y(prev),
                    panel,
                );
                rib(m, u, y(prev) - 0.09, v, y(t) - 0.09, 0.16, 0.19, steel);
                run(m, v - 0.04, y(t) - 0.05, 0.08, 0.12, steel);
                prev = t;
            }
        }
        // 20230617_양주역_승강장.jpg (filename date). Dark brown roof
        // panels, pale close grid and deeper arches over existing benches.
        "107" => {
            level(m, a, b, x(0.04), x(deck), roof - 0.04, 0x655653);
            for i in 1..5 {
                run(m, deck * i as f32 / 5., roof - 0.12, 0.085, 0.16, 0xafa7a1);
            }
            for i in 0..4 {
                let z = i as f32 * 1.25;
                block(
                    m,
                    a,
                    [x(deck * 0.5), roof - 0.16, z],
                    [deck - 0.1, 0.15, 0.09],
                    0x99948d,
                );
            }
            for u in [0.05, deck - 0.05] {
                rib(
                    m,
                    u,
                    roof - 0.58,
                    deck * 0.5,
                    roof - 0.26,
                    0.22,
                    0.19,
                    0xbcb8b3,
                );
            }
        }
        // Nogyang-pf.jpg (2018-12-26). Glossy sky-blue drums, black feet
        // and a horizontal joint. Leave clearance for shared name boards.
        "108" => {
            level(
                m,
                a,
                b,
                x(0.06),
                x(deck * 0.32),
                roof - 0.08,
                LIT | 0xd4dddf,
            );
            rib(
                m,
                0.06,
                roof - 0.2,
                deck - 0.06,
                roof - 0.32,
                0.16,
                0.22,
                0x8c827e,
            );
            if post && deck - axis > 0.47 {
                let drum = |m: &mut Mesh, low, high, r, c| {
                    circle_column(m, a, x(axis), low, r, high - low, c)
                };
                drum(m, floor, floor + 0.13, 0.47, 0x292930);
                let blue = REFLECT | 0x7dbac7;
                if bay % 8 == 4 {
                    drum(m, floor + 0.13, 2.44, 0.45, blue);
                    drum(m, 3.34, roof, 0.45, blue);
                } else {
                    drum(m, floor + 0.13, floor + 1.48, 0.45, blue);
                    drum(m, floor + 1.48, floor + 1.52, 0.46, 0xacbcbf);
                    drum(m, floor + 1.52, roof, 0.45, blue);
                }
            }
        }
        // 109_Ganeung.jpg (2009-09-13) and Korail_EMU_series_1000(1).JPG
        // (2012-12-15, location by Commons category). Two tiers of daylight
        // above a solid sill. Direction and extent unknown; repeat on both
        // outer faces, keeping the metal rail clear of the modern doors.
        "109" if !island => {
            let wall = deck;
            strip(m, a, b, x(wall), x(wall), floor, floor, 0., 1., 0xb3aa9a);
            strip(
                m,
                a,
                b,
                x(wall),
                x(wall),
                floor + 1.,
                floor + 1.,
                0.,
                1.75,
                crate::mesh::GLASS | 0xc5e3e6,
            );
            for i in 0..5 {
                block(
                    m,
                    a,
                    [x(wall - 0.04), floor + 1.88, i as f32],
                    [0.075, 1.8, 0.06],
                    0xbdbdb4,
                );
            }
            for h in [1., 1.28, 2.76] {
                run(m, wall - 0.04, floor + h, 0.1, 0.08, 0xc5c4bd);
            }
            rail(m, REFLECT | 0x97968d);
        }
        _ => {}
    }
}
