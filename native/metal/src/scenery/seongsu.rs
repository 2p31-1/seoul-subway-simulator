//! Seongsu (211), looking along the island in the 2018 Commons platform photo.
//! Two islands flank a pair of inner tracks.

use super::{Frame, LIT, Mesh, Route, Stop, block, circle_column, level, strip};
use std::f32::consts::FRAC_PI_2;

// Station materials in scene.wgsl: weathered reflective metal and dusty
// daylight panels. Only the fluorescent tubes should glow at night.
const INOX: u32 = 86 << 24;
const OPAL: u32 = 88 << 24;
const TEAL: u32 = 0x397a70;
const GIRDER: u32 = 0x254e44;

pub(super) fn matches(route: &Route, stop: &Stop) -> bool {
    matches!(route.code.as_str(), "K2" | "K2S") && stop.code == "211"
}

// way.ts gapAt = base + 2 * sidingAt. Recover the split from each
// exported sample so both inner lines merge back onto the running rails.
const BASE: f32 = 3.86;
pub(super) fn split(f: Frame) -> f32 {
    ((f.gap - BASE) * 0.5).max(0.)
}

pub(super) fn inner(f: Frame) -> Frame {
    Frame {
        p: f.at(f.side * split(f), 0., 0.),
        gap: BASE,
        ..f
    }
}

#[test]
fn islands_and_approaches_fit_both_services() {
    let mut runs = 0;
    for route in Route::catalog() {
        let Some(stop) = route.stops.iter().find(|s| matches(&route, s)) else {
            continue;
        };
        runs += 1;
        let centre = route.sample(stop.d);
        assert!((split(centre) - 3.22 - 9.01).abs() < 0.01);
        for side in [-1., 1.] {
            let end = route.sample(stop.d + side * (stop.length * 0.5 + 175.));
            assert_eq!(split(end), 0.);
            for f in [centre, end] {
                for k in 0..2 {
                    let track = inner(f).at(super::track_axis(inner(f), k), 0., 0.);
                    let face = f.at(super::track_axis(f, k + 2), 0., 0.);
                    assert!(track.distance(face) < 0.002);
                }
            }
        }
    }
    assert_eq!(runs, 4);
}

/// One 5 m bay, from the outer screen doors to the inner doors. Owns the
/// roof, light fittings and post, but not the signs or platform furniture.
pub(super) fn canopy(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    edge: f32,
    column: f32,
    outside: f32,
    floor: f32,
    roof: f32,
    post: bool,
) {
    let s = (outside - edge).signum();
    let header = edge + s * 0.16;
    let crown = header + s * 3.1;
    let spine = column + s * 0.85;

    // The curved clerestory springs from the top of the PSD fascia, not
    // from the middle of the island. Alternate heavy hoops and thin beads.
    strip(m, a, b, header, header, 3.9, 3.9, 0., 0.34, OPAL | 0xeee4cb);
    let arc = |f: Frame, j: usize| {
        let t = FRAC_PI_2 * j as f32 / 8.;
        f.at(
            header + (crown - header) * (1. - t.cos()),
            4.24 + (roof - 4.24) * t.sin(),
            0.,
        )
    };
    for j in 0..8 {
        let (p, q) = (arc(a, j), arc(a, j + 1));
        let (u, v) = (arc(b, j), arc(b, j + 1));
        let tint = if j == 0 { 0xdcdac9 } else { 0xf6f7ed };
        m.quad(p, q, v, u, OPAL | tint);
        m.beam(p, q, 0.14, 0.16, TEAL);
        m.beam(p.lerp(u, 0.5), q.lerp(v, 0.5), 0.056, 0.065, 0x74988e);
        if j == 0 || j == 5 {
            m.beam(p, u, 0.047, 0.054, GIRDER);
        }
    }

    // Recessed green steelwork under the dark service roof.
    level(m, a, b, crown, spine, roof, 0x302f31);
    let run = |m: &mut Mesh, x, y, w, h, color| {
        m.beam(a.at(x, y, 0.), b.at(x, y, 0.), w, h, color);
    };
    for x in [crown, column, spine] {
        run(m, x, roof - 0.18, 0.15, 0.36, GIRDER);
        run(m, x, roof - 0.36, 0.26, 0.04, TEAL);
    }
    for t in [0., 0.25, 0.5, 0.75] {
        let across = |x| a.at(x, roof - 0.09, 0.).lerp(b.at(x, roof - 0.09, 0.), t);
        m.beam(across(crown), across(spine), 0.09, 0.17, GIRDER);
    }

    // Shallow gridded skylight towards the inner track.
    let slope = |f: Frame, t: f32| f.at(spine + (outside - spine) * t, roof - 0.65 * t, 0.);
    m.quad(
        slope(a, 0.),
        slope(a, 1.),
        slope(b, 1.),
        slope(b, 0.),
        OPAL | 0xc3ced0,
    );
    for t in [0., 0.5] {
        let point = |x| slope(a, x).lerp(slope(b, x), t);
        m.beam(point(0.), point(1.), 0.13, 0.15, 0x343e40);
    }
    for t in [0.33, 0.67] {
        m.beam(slope(a, t), slope(b, t), 0.07, 0.09, 0x414b49);
    }
    let lamp = spine + (outside - spine) * 0.33;
    run(m, lamp, roof - 0.32, 0.32, 0.13, 0x394247);
    for dx in [-0.072, 0.072] {
        let x = lamp + dx;
        let (p, q) = (a.at(x, roof - 0.41, 0.), b.at(x, roof - 0.41, 0.));
        m.beam(
            p.lerp(q, 0.04),
            p.lerp(q, 0.96),
            0.073,
            0.052,
            LIT | 0xe1edff,
        );
    }

    if post {
        // Stainless jacket ends below the exposed green support. The
        // narrow dark seam and scuffed kick ring break up the reflection.
        let collar = floor + 3.22;
        circle_column(m, a, column, floor, 0.31, collar - floor, INOX | 0xc0bdbb);
        circle_column(m, a, column, floor, 0.32, 0.16, INOX | 0x858381);
        circle_column(m, a, column, collar - 0.06, 0.33, 0.08, INOX | 0xd4d4ce);
        block(
            m,
            a,
            [column, (collar + roof) * 0.5, 0.],
            [0.38, roof - collar, 0.39],
            GIRDER,
        );
        for z in [-0.296, 0.296] {
            block(
                m,
                a,
                [column, (floor + collar) * 0.5, z],
                [0.018, collar - floor, 0.019],
                0x393637,
            );
        }
        m.beam(
            a.at(column, roof - 1.12, 0.),
            a.at(crown, roof - 0.28, 0.),
            0.17,
            0.21,
            TEAL,
        );
    }
}
