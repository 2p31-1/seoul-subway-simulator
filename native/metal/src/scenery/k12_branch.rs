//! Line 2 branches. Commons file names and dates below follow docs/photo-audit/k2.md;
//! the 500 px views establish finishes, not measured dimensions or repeat counts.
//! Use the caller's boarding face (after the outer-face skip), post rhythm and
//! deck width, already halved on islands. No inferred stairs or platform openings.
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
    let x = |t| edge + s * t;
    let run = |m: &mut Mesh, t, y, w, h, color| {
        m.beam(a.at(x(t), y, 0.), b.at(x(t), y, 0.), w, h, color);
    };
    let column = if island { deck * 0.72 } else { 3.37 };
    let ceiling = roof - 0.59;
    let key = (route.code.as_str(), stop.code.as_str());
    match key {
        // 2025-07-08 20250708_성수역_승강장.jpg: dark stone between
        // the glass and studs. seongsu::canopy owns both halves of the arch.
        ("K2S", "211") => {
            level(m, a, b, x(0.23), x(0.53), floor + 0.007, GRANITE | 0x706f6c);
        }
        // 2018-11-22 Seoul-metro-211-1-Yongdap-station-platform-20181122-101700.jpg
        // The white light on the door cap is separate from k2_yongdap's
        // suspended aisle light, brown lining, braces and window truss.
        ("K2S", "211-1") => {
            run(m, 0.18, 3.96, 0.20, 0.12, LIT | 0xf5fbff);
        }
        // 2026-03-04 20260304_신답역_승강장.jpg: alternating cyan and
        // corrugated fields. Tint the existing canopy underside; the view
        // does not establish a through-opening or a full-width enclosure.
        ("K2S", "211-2") => {
            let y = roof - 0.57;
            let span = column.min(deck);
            let panel = |t: f32, z| a.at(x(t), y, 0.).lerp(b.at(x(t), y, 0.), z);
            for (lo, hi, color) in [(0., 0.31, 0x60c9d5), (0.31, 1., 0x879193)] {
                m.quad(
                    panel(0.28, lo),
                    panel(span, lo),
                    panel(span, hi),
                    panel(0.28, hi),
                    color,
                );
            }
            for i in 0..14 {
                let t = i as f32 / 14.;
                m.beam(
                    panel(0.28, t),
                    panel(span, t),
                    0.045,
                    0.055,
                    if i < 5 { 0x36939f } else { 0x636c71 },
                );
            }
            run(m, span, y - 0.09, 0.24, 0.18, STEEL);
            if post {
                jacket(m, a, x(column), s, deck - column, floor, y, bay, "211-2");
                m.beam(
                    a.at(x(column), y - 1.24, 0.),
                    a.at(x(0.42), y, 0.),
                    0.15,
                    0.21,
                    0xe3e2d8,
                );
            }
        }
        // 2024-11-02 Yongdu_Station_20241102_004.jpg: white segmented
        // drums, stainless caps and flush square lamps. No routing assumed
        // for the transverse tactile line outside this view.
        ("K2S", "211-3") => {
            if post {
                jacket(
                    m,
                    a,
                    x(column),
                    s,
                    deck - column,
                    floor,
                    ceiling,
                    bay,
                    "211-3",
                );
                if deck > 1.65 {
                    block(
                        m,
                        a,
                        [x(1.42), floor + 0.005, 2.5],
                        [0.34, 0.01, 0.34],
                        STEEL,
                    );
                    block(
                        m,
                        a,
                        [x(1.42), floor + 0.012, 2.5],
                        [0.21, 0.004, 0.21],
                        LIT | 0xd9f4ff,
                    );
                }
            }
            soffit(m, a, b, edge, s, deck, ceiling, 0xd6d5ca, 0xebeceb);
        }
        // 2018-11-22 Seoul-metro-211-4-Sinseol-dong-station-platform-20181122-111634.jpg
        // Running-bond pale green tiles; red-brown reveal over the doors.
        ("K2S", "211-4") => {
            soffit(m, a, b, edge, s, deck, ceiling, 0xdbd9cd, 0x925d55);
            if !island {
                tiles(m, a, b, x(deck - 0.08), s, floor, ceiling, true);
            }
        }
        // 2013-07-15 Q43298_Sindorim_A04.JPG: Kkachisan side only.
        // Silver panel joints and a dark transverse paving band, not
        // the main-line stairs. The present stair footprint is unknown.
        ("K2D", "234") => {
            soffit(m, a, b, edge, s, deck, ceiling, 0xbebfba, 0xebeceb);
            if post {
                block(
                    m,
                    a,
                    [x((deck + 0.24) * 0.5), floor + 0.004, 0.],
                    [deck - 0.24, 0.008, 0.29],
                    GRANITE | 0x76777a,
                );
            }
        }
        // 2018-11-21 Seoul-metro-234-1-Dorimcheon-station-platform-20181121-095504.jpg
        // 2018-11-21 Seoul-metro-234-3-Sinjeongnegeori-station-platform-20181121-102204.jpg
        // Add only panel seams to the low ceilings in k2_sinjeong, not
        // another wall, bench, door casing or row of light fittings.
        ("K2D", "234-1" | "234-3") => {
            let y = floor + k2_sinjeong::HEIGHT;
            let count = if stop.code == "234-1" { 5 } else { 8 };
            seams(m, a, b, x(0.29), x(deck - 0.09), y, count);
        }
        // 2018-11-21 Seoul-metro-234-2-Yangcheon-gu-office-station-platform-20181121-100822.jpg
        // Apply the rounded white/green finish to existing supports only.
        // Keep the high headspace; no inferred upper gallery or stair cut.
        ("K2D", "234-2") if post => {
            jacket(m, a, x(column), s, deck - column, floor, roof, bay, "234-2");
        }
        // 2025-04-05 20250405_2호선_까치산역_승강장.jpg: beige panels,
        // white door-side light trough and pale square wall tiles. This
        // view supplies no section through Line 5.
        ("K2D", "234-4") => {
            soffit(m, a, b, edge, s, deck, ceiling, 0xc5b892, 0xebeceb);
            if !island {
                tiles(m, a, b, x(deck - 0.08), s, floor, ceiling, false);
            }
        }
        _ => {}
    }
}

// Shared doors end at 3.90 m. The trough is at their head, not over the
// generic aisle light or its hanging sign.
fn soffit(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    edge: f32,
    s: f32,
    deck: f32,
    y: f32,
    color: u32,
    reveal: u32,
) {
    let x = |t| edge + s * t;
    level(m, a, b, x(0.27), x(deck), y, color);
    seams(m, a, b, x(0.27), x(deck), y, 5);
    let p = x(0.27);
    strip(m, a, b, p, p, 3.9, 3.9, 0., y - 3.9, reveal);
    for (t, h, w, c) in [
        (0.48, 0.06, 0.41, STEEL),
        (0.48, 0.11, 0.14, LIT | 0xf4fbff),
    ] {
        m.beam(a.at(x(t), y - h, 0.), b.at(x(t), y - h, 0.), w, 0.065, c);
    }
}

fn seams(m: &mut Mesh, a: Frame, b: Frame, left: f32, right: f32, y: f32, count: i32) {
    for i in 0..count {
        let t = i as f32 / count as f32;
        let point = |p| a.at(p, y - 0.012, 0.).lerp(b.at(p, y - 0.012, 0.), t);
        m.beam(point(left), point(right), 0.016, 0.012, 0x77766b);
    }
}

fn jacket(
    m: &mut Mesh,
    a: Frame,
    x: f32,
    s: f32,
    room: f32,
    floor: f32,
    top: f32,
    bay: i32,
    code: &str,
) {
    // Wrap the shared square post. Flatten the signed face behind the
    // existing nameplate (centre offset 0.31 m); never cross the half-deck.
    let r = room.min(if code == "211-2" { 0.44 } else { 0.55 });
    let front = if bay % 8 == 4 { 0.29 } else { r };
    let mut bottom = floor;
    let mut band = |y: f32, color: u32| {
        let point = |i: i32| {
            let angle = i as f32 * std::f32::consts::TAU / 16.;
            a.at(
                x + s * (r * angle.cos()).max(-front),
                bottom,
                r * angle.sin(),
            )
        };
        let up = a.up * (y - bottom);
        for i in 0..16 {
            let (p, q) = (point(i), point(i + 1));
            m.quad(p, q, q + up, p + up, color);
        }
        bottom = y;
    };
    let white = 0xe9e9e5;
    match code {
        "211-3" => {
            band(floor + 0.14, REFLECT | 0x959694);
            for h in [0.35, 0.63] {
                let y = floor + (top - floor) * h;
                band(y, white);
                band(y + 0.022, 0x626261);
            }
            band(top - 0.69, white);
            band(top, REFLECT | 0xa4a4a2);
        }
        "234-2" => {
            band(floor + 0.08, 0x433e3a);
            for h in [1.1, 2.05, 3.] {
                band(floor + h, white);
                band(floor + h + 0.15, 0x809e84);
            }
            band(top, white);
        }
        _ => band(top, 0xe1e7dc),
    }
}

fn tiles(m: &mut Mesh, a: Frame, b: Frame, wall: f32, s: f32, floor: f32, top: f32, stagger: bool) {
    let (cols, rows, tint) = if stagger {
        (15, 30, 0xc9d6bf)
    } else {
        (20, 20, 0xd7d6b1)
    };
    strip(m, a, b, wall, wall, floor, floor, 0., top - floor, tint);
    let p = wall - s * 0.009;
    let step = (top - floor) / rows as f32;
    let point = |t, y| a.at(p, y, 0.).lerp(b.at(p, y, 0.), t);
    let grout = 0x676a60;
    for row in 0..rows {
        let y = floor + step * row as f32;
        strip(m, a, b, p, p, y, y, 0., 0.011, grout);
        if stagger || row == 0 {
            let end = if stagger { y + step } else { top };
            for i in 0..cols {
                let t = (i as f32 + (row % 2) as f32 * 0.5) / cols as f32;
                m.quad(
                    point(t, y),
                    point(t, end),
                    point(t + 0.002, end),
                    point(t + 0.002, y),
                    grout,
                );
            }
        }
    }
    let stripe = wall - s * 0.018;
    strip(
        m,
        a,
        b,
        stripe,
        stripe,
        floor + 1.48,
        floor + 1.48,
        0.,
        0.22,
        0x21845b,
    );
}
