//! K1 110–123. Commons files linked in docs/photo-audit/k1.md, inspected at
//! 330/500 px. Dates below follow that audit (including dates in filenames).
//! One view per station: colours, spacing and profiles are approximations,
//! not a survey of both faces or of present-day alterations. Keep the parent
//! deck, structure, screens, signs, lights, seats and tactile paving.
use super::*;

pub(super) fn replaces_wall(route: &str, stop: &str) -> bool {
    matches!(route, "K1" | "K1S" | "K1D") && matches!(stop, "112" | "122")
}

// Mangwolsa replaces the whole opaque screen. Other stations retain the
// blue-grey backing behind the window lining.
fn windows(m: &mut Mesh, a: Frame, b: Frame, outside: f32, s: f32, floor: f32, code: &str) {
    let (sill, frame, panel) = match code {
        "112" => (1.18, 0xabb5b5, TILE | 0xe6bb61),
        "114" => (1.12, 0x85898a, GRANITE | 0xd8d4cb),
        "115" => (0.94, 0x808e82, 0xdadbd1),
        "117" => (0.87, 0x49795a, 0xd4d9d1),
        _ => return,
    };
    let x = if code == "112" {
        outside
    } else {
        outside - s * 0.074
    };
    let pane = if code == "112" { 1.54 } else { 1.12 };
    let y = floor + sill;
    strip(m, a, b, x, x, floor, floor, 0., sill, panel);
    strip(m, a, b, x, x, y, y, 0., pane, crate::mesh::GLASS | 0xd0e5eb);
    let rail = x - s * 0.034;
    for h in [y, y + pane] {
        m.beam(a.at(rail, h, 0.), b.at(rail, h, 0.), 0.063, 0.071, frame);
    }
    for i in 0..4 {
        let p = a
            .at(rail, floor, 0.)
            .lerp(b.at(rail, floor, 0.), i as f32 / 4.);
        let low = if code == "114" { sill } else { 0. };
        m.beam(p + a.up * low, p + a.up * (sill + pane), 0.062, 0.06, frame);
    }
}

// The 2018 Hankuk University view looks past an open rail to foliage.
// Mirror this section on both outer edges; the photo does not identify a run.
fn hankuk(m: &mut Mesh, a: Frame, b: Frame, outside: f32, s: f32, floor: f32) {
    k12_north::railing(m, a, b, outside - s * 0.09, floor, 0x59746a);
    // Keep even the widest crossed tree card clear of the deck and eaves.
    let base = a
        .at(outside + s * 5.6, -1.47, 0.)
        .lerp(b.at(outside + s * 5.6, -1.47, 0.), 0.5);
    let seed = hash(base.x.round() as i32, base.z.round() as i32);
    if seed % 4 != 0 {
        tree(m, base, 5.4 + (seed % 19) as f32 * 0.1, seed, true);
    }
}

// Cover the common 510 x 570 mm post and its wider trim. Keep the nameplate
// face clear. The stock core precludes reproducing the slender steel sections.
fn jacket(
    m: &mut Mesh,
    a: Frame,
    x: f32,
    floor: f32,
    top: f32,
    code: &str,
    steel: u32,
    signed: bool,
) {
    let height = top - floor;
    let square = |m: &mut Mesh, lo: f32, hi: f32, w: f32, colour| {
        block(
            m,
            a,
            [x, floor + (lo + hi) * 0.5, 0.],
            [w, hi - lo, w + 0.06],
            colour,
        );
    };
    let round = |m: &mut Mesh, lo: f32, hi: f32, colour| {
        circle_column(m, a, x, floor + lo, 0.45, hi - lo, colour);
    };
    match code {
        "110" => {
            square(m, 0., 1.29, 0.68, GRANITE | 0xb5a99a);
            square(m, 1.29, height, 0.68, GRANITE | 0xe1d9ca);
        }
        "112" | "114" => {
            square(
                m,
                0.,
                1.13,
                0.59,
                if code == "112" { 0xc9924b } else { 0x878b88 },
            );
            square(m, 1.13, height, 0.59, 0xe2e0d7);
        }
        "113" | "116" | "118" | "120" | "121" | "123" => {
            // The round sleeve would hide the common board at x ± 0.415.
            // Keep a flat backing on the signed posts.
            let finish = match code {
                "113" | "116" => 0xd5d6d3,
                "118" => 0xe4e0cf,
                "120" => 0x56a38b,
                "121" => 0x54948f,
                _ => 0xbab9ae,
            };
            let shoulder = if matches!(code, "118" | "123") {
                2.42
            } else {
                height
            };
            if signed {
                square(m, 0., 0.17, 0.67, 0x45494a);
                square(m, 0.17, shoulder, 0.64, finish);
            } else {
                round(m, 0., 0.17, 0x45494a);
                round(m, 0.17, shoulder, finish);
            }
            if shoulder < height {
                if !signed {
                    square(m, shoulder - 0.035, shoulder + 0.035, 0.91, finish);
                }
                square(m, shoulder, height, 0.59, steel);
            }
            if !signed && matches!(code, "120" | "121" | "123") {
                circle_column(m, a, x, floor + 1.26, 0.46, 0.12, 0xe9ad32);
                let band = if code == "123" { 0x253d59 } else { 0xb84933 };
                circle_column(m, a, x, floor + 1.39, 0.46, 0.052, band);
            }
        }
        _ => {
            square(m, 0., 0.21, 0.63, 0x343b3c);
            square(m, 0.21, height, 0.59, steel);
            // Projecting edges of the painted flanges.
            for z in [-0.317, 0.317] {
                block(
                    m,
                    a,
                    [x, floor + height * 0.5, z],
                    [0.66, height, 0.042],
                    steel,
                );
            }
            if matches!(code, "111" | "115" | "117" | "122") {
                square(m, 1.21, 1.34, 0.676, 0xe3a932);
                if code == "117" {
                    square(m, 1.43, 1.48, 0.676, 0xe3a932);
                }
                if matches!(code, "115" | "122") {
                    square(m, 1.36, 1.41, 0.676, 0xba5035);
                }
            }
        }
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
    if !matches!(route.code.as_str(), "K1" | "K1S" | "K1D") {
        return;
    }
    let code = stop.code.as_str();
    let (steel, paving) = match code {
        // Q490234_Uijeongbu_A02.JPG · 2014-07-05: dark soffit, polished floor.
        "110" => (0x474c4b, 0x9d9483),
        // Q490254_Hoeryong_A02.JPG · 2014-07-05: mint posts, dark cross strips.
        "111" => (0x60977f, 0xb6b1aa),
        // Mangwolsa_Stn._platform.jpg · 2014-08-15: old yellow dado and roof
        // light. Do not copy the pre-PSD railing or assume the old shed survives.
        "112" => (0x9fa5a3, 0xc4a799),
        // Korail-113-Dobongsan-station-platform-20181122-124704.jpg · 2018-11-22
        "113" => (0xb7b7af, 0xc9c5bb),
        // 도봉역_방학방면_승강장.jpg · 2018-04-28: glazing over the screen line.
        "114" => (0x928e82, 0xc4b9aa),
        // Korail-115-Banghak-station-platform-20181126-132324.jpg · 2018-11-26
        "115" => (0x718e78, 0xd8d4c9),
        // 20260710_1호선_창동역_승강장.jpg · 2026-07-10. Both thumbnail sizes
        // show a pale round pier and dark trusses, not the all-blue post in
        // the audit summary. k4_changdong owns the rail and full roof slab.
        "116" => (0x494c51, 0xb9b3aa),
        // Korail-117-Nokcheon-station-platform-20181126-141730.jpg · 2018-11-26
        "117" => (0x478357, 0xbebebb),
        // Korail-118-Wolgye-station-platform-20181126-134020.jpg · 2018-11-26
        "118" => (0x295e4c, 0xb6b5b1),
        // Korail-119-Kwangwoon-university-station-platform-20181122-123400.jpg · 2018-11-22
        "119" => (0x778460, 0xbdbab4),
        // 1석계역_승강장.JPG · 2012-05-27: alternating stone and green arches.
        "120" => (0x287557, 0xe0dfd7),
        // Korail-121-Sinimun-station-platform-20180914-094326.jpg · 2018-09-14
        "121" => (0x38736c, 0xdedbd2),
        // Korail-122-Hankuk-university-of-foreign-studies-station-platform-20180914-085450.jpg · 2018-09-14
        "122" => (0x2f665e, 0xd0ccc3),
        // 20260801_1호선_회기역_승강장.jpg · 2026-08-01: arch above clad piers.
        "123" => (0x386b50, 0xb2aaa0),
        _ => return,
    };
    // Called after the outer-face skip. deck is already a half-width on
    // shared islands; never build a wall or mirror geometry across the seam.
    let x = |t: f32| edge + s * t;
    let column = if island { deck * 0.72 } else { 3.37 };
    let run = |m: &mut Mesh, t, y, w, h, colour| {
        m.beam(a.at(x(t), y, 0.), b.at(x(t), y, 0.), w, h, colour);
    };
    if !island {
        if code == "122" {
            hankuk(m, a, b, x(deck), s, floor);
        } else {
            windows(m, a, b, x(deck), s, floor, code);
        }
    }
    // All finish layers stay below the tactile strips and above the stock slab.
    level(m, a, b, x(0.24), x(deck), floor + 0.006, GRANITE | paving);
    if matches!(code, "120" | "121") {
        let (pitch, width) = if code == "120" {
            (1.32, 0.66)
        } else {
            (0.83, 0.15)
        };
        let mut t = 0.93_f32;
        while t < deck {
            level(
                m,
                a,
                b,
                x(t),
                x((t + width).min(deck)),
                floor + 0.01,
                GRANITE | 0x999891,
            );
            t += pitch;
        }
    }
    if matches!(code, "111" | "121") {
        let count = if code == "111" { 1 } else { 6 };
        let y = floor + 0.012;
        let point = |t, z| a.at(x(t), y, 0.).lerp(b.at(x(t), y, 0.), z);
        for i in 0..count {
            let start = i as f32 / count as f32;
            let end = start + if code == "111" { 0.07 } else { 0.03 };
            m.quad(
                point(0.86, start),
                point(deck, start),
                point(deck, end),
                point(0.86, end),
                GRANITE | if code == "111" { 0x716f6a } else { 0x999891 },
            );
        }
    }
    if code == "111" {
        // Inward black triangles on the yellow blocks, indexed to actual
        // door centres rather than the 5 m construction cadence.
        let start = ((stop.d - 0.5 * stop.length) / 5.).round() * 5. + bay as f32 * 5.;
        for d in platform_doors::positions(route, stop) {
            for (offset, t, tip) in [(-0.82, 0.54, 0.71), (0., 0.83, 0.66), (0.82, 0.54, 0.71)] {
                let z = d + offset - start;
                if (0.0..5.0).contains(&z) {
                    let p = |u, dz| {
                        a.at(x(u), floor + 0.024, 0.)
                            .lerp(b.at(x(u), floor + 0.024, 0.), (z + dz) / 5.)
                    };
                    m.quad(
                        p(t, -0.13),
                        p(t, 0.13),
                        p(tip, 0.009),
                        p(tip, -0.009),
                        0x393838,
                    );
                }
            }
        }
    }
    if post && column + 0.47 < deck {
        jacket(
            m,
            a,
            x(column),
            floor,
            roof - 0.12,
            code,
            steel,
            bay % 8 == 4,
        );
    }
    let soffit = roof - 0.20;
    match code {
        "110" => {
            level(m, a, b, x(0.18), x(deck), soffit, steel);
            run(m, column, soffit - 0.08, 0.75, 0.17, 0x565957);
        }
        "112" | "114" | "115" | "117" => {
            // Translucent-looking inset under the intact common roof, not
            // an actual opening. Dobong has the broadest visible light strip.
            let end = (deck - 0.18).min(if code == "114" { 1.48 } else { 1.04 });
            level(m, a, b, x(0.18), x(end), soffit, LIT | 0xdde4df);
            for t in [0.18, end, column, deck - 0.18] {
                run(m, t, soffit, 0.092, 0.22, steel);
            }
            for z in [0., 2.5] {
                block(
                    m,
                    a,
                    [x((0.18 + end) * 0.5), soffit - 0.042, z],
                    [end - 0.18, 0.085, 0.062],
                    steel,
                );
            }
            if code == "115" {
                // Dark folded soffit behind the narrow light strip.
                for i in 0..8 {
                    let step = (deck - end) / 8.;
                    let t = end + i as f32 * step;
                    let y = soffit + if i % 2 == 0 { 0. } else { 0.11 };
                    strip(
                        m,
                        a,
                        b,
                        x(t),
                        x(t),
                        y,
                        y,
                        s * step,
                        if i % 2 == 0 { 0.11 } else { -0.11 },
                        0x56554e,
                    );
                }
            }
        }
        "116" => {
            for t in [column, deck - 0.62] {
                run(m, t, soffit - 0.45, 0.13, 0.12, steel);
                for j in 0..4 {
                    let joint = |i: i32| {
                        let y = soffit - if i % 2 == 0 { 0.45 } else { 0. };
                        a.at(x(t), y, 0.).lerp(b.at(x(t), y, 0.), i as f32 * 0.25)
                    };
                    m.beam(joint(j), joint(j + 1), 0.075, 0.085, steel);
                }
            }
        }
        "120" | "123" => {
            // A shallow segmented rib below the stock crossbar. Its crown
            // meets the other face only on an actual shared island.
            let crown = if island { deck } else { deck * 0.5 };
            let height = |t: f32| {
                let u = (t - crown) / crown;
                roof - 0.54 - 0.53 * u * u
            };
            for t in [0.43, column] {
                run(m, t, height(t), 0.21, 0.32, steel);
            }
            if post {
                let steps = if island { 5 } else { 10 };
                for i in 0..steps {
                    let joint = |j| {
                        let t = 0.24 + (deck - 0.24) * j as f32 / steps as f32;
                        a.at(x(t), height(t), 0.)
                    };
                    m.beam(joint(i), joint(i + 1), 0.24, 0.22, steel);
                }
            }
        }
        _ => {
            // Painted longitudinal girders and the visible haunches.
            run(m, column, soffit - 0.16, 0.32, 0.39, steel);
            run(m, 0.52, soffit, 0.16, 0.24, steel);
            if post {
                for t in [0.53, deck - 0.18] {
                    m.beam(
                        a.at(x(column), roof - 0.99, 0.),
                        a.at(x(t), soffit, 0.),
                        0.16,
                        0.18,
                        steel,
                    );
                }
            }
        }
    }
    // Only the observed colour split, not unverified exit numbers or text.
    if code == "113" && bay % 8 == 3 && deck > 3.46 {
        for (t, w, colour) in [(1.36, 2.05, 0x21559d), (2.9, 1.03, 0xe7ae32)] {
            block(m, a, [x(t), 5.32, 1.64], [w, 0.094, 0.174], colour);
        }
    }
    if code == "119" && post && bay % 8 == 0 && column > 2.42 {
        // Paired display housings under the fork. One per face on a shared
        // island; preserve the common sign and omit historical LED messages.
        for t in [column - 1.39, column + 1.39] {
            if t + 0.86 > deck || (island && t > column) {
                continue;
            }
            let y = roof - 1.62;
            for rod in [t - 0.56, t + 0.56] {
                block(m, a, [x(rod), y + 0.86, 0.], [0.05, 1.13, 0.05], steel);
            }
            block(m, a, [x(t), y, 0.], [1.71, 0.62, 0.21], 0x454843);
            block(m, a, [x(t), y, 0.], [1.59, 0.50, 0.23], 0x25282a);
        }
    }
}
