//! Line 3, stop 335. Reference: Commons `File:3호선_옥수역_승강장.JPG`.
use super::{Frame, LIT, Mesh, REFLECT, TILE, block, circle_column, level};
use std::f32::consts::FRAC_PI_2;

// scene.wgsl adds world-space rain and dust to both finishes, but only
// the diffuser transmits skylight. Keep the lamps on the emissive path.
const ENAMEL: u32 = 86 << 24;
const DIFFUSER: u32 = 88 << 24;
const RED: u32 = ENAMEL | 0xc74738;
const OXIDE: u32 = ENAMEL | 0x89382e;
const REBATE: u32 = 0x51453c;

/// Call once per apron at stop.d. Match `downstairs` in oksu-station.ts:
/// the stair opens at -7 m and the tiled return closes the far end.
pub(super) fn parapet(m: &mut Mesh, centre: Frame, edge: f32, outside: f32, floor: f32) {
    let mid = (edge + outside) * 0.5;
    for (base, h, thickness, finish) in [
        (0., 0.51, 0.12, TILE | 0xeddab3),
        (0.51, 0.18, 0.12, TILE | 0xce996d),
        (0.69, 0.28, 0.12, TILE | 0xeddab3),
        (0.97, 0.08, 0.16, REFLECT | 0x96847a),
    ] {
        let y = floor + base + h * 0.5;
        for x in [mid - 1.09, mid + 1.09] {
            block(m, centre, [x, y, 0.], [thickness, h, 14.11], finish);
        }
        block(m, centre, [mid, y, 7.], [2.18 - thickness, h, 0.11], finish);
    }
}

/// One five-metre bay on one platform. The shared wall glass ends at 3.84 m.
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
    let lip = edge - s * 0.4;
    let inner = column - s * 1.35;
    let outer = column + s * 0.73;
    let spring = 3.84;
    let along = |x, y, t| a.at(x, y, 0.).lerp(b.at(x, y, 0.), t);

    // Above the doors the glazing is cooler than the milky outer vault.
    level(m, a, b, lip, inner, roof, DIFFUSER | 0xc9dbce);
    level(m, a, b, inner, outer, roof, 0x393432);
    for x in [lip, inner, outer] {
        let y = roof - 0.12;
        m.beam(along(x, y, 0.), along(x, y, 1.), 0.09, 0.32, REBATE);
    }
    for dx in [-1.12, -0.49, 0.49] {
        let x = column + s * dx;
        let y = roof - 0.33;
        m.beam(along(x, y, 0.), along(x, y, 1.), 0.16, 0.18, OXIDE);
    }
    for dx in [-0.96, -0.82, -0.68] {
        let x = column + s * dx;
        let y = roof - 0.12;
        m.beam(along(x, y, 0.), along(x, y, 1.), 0.066, 0.066, 0x918c80);
    }

    // Narrow seams between the red hoops; dust collects above the windows.
    let arc = |j: i32, t| {
        let angle = j as f32 * FRAC_PI_2 / 10.;
        let x = outer + (outside - outer) * angle.sin();
        let y = spring + (roof - spring) * angle.cos();
        along(x, y, t)
    };
    for j in 0..10 {
        let clean = DIFFUSER | 0xfff9e3;
        let lower = if j == 9 { DIFFUSER | 0xc5b99e } else { clean };
        m.tinted_quad(
            [arc(j, 0.), arc(j + 1, 0.), arc(j + 1, 1.), arc(j, 1.)],
            [clean, lower, lower, clean],
        );
    }
    for y in [floor + 1., spring] {
        m.beam(
            along(outside, y, 0.),
            along(outside, y, 1.),
            0.14,
            0.11,
            REBATE,
        );
    }
    for i in 0..4 {
        let t = i as f32 * 0.25;
        let hoop = i % 2 == 0;
        let (w, finish) = if hoop { (0.105, RED) } else { (0.032, REBATE) };
        for j in 0..10 {
            m.beam(arc(j, t), arc(j + 1, t), w, w, finish);
        }
        let top = roof - 0.06;
        m.beam(along(lip, top, t), along(inner, top, t), 0.085, 0.11, OXIDE);
        if hoop {
            m.beam(along(outside, floor + 1., t), arc(10, t), w, w, RED);
            let y = roof - 0.21;
            m.beam(along(inner, y, t), along(outer, y, t), 0.11, 0.13, OXIDE);
        }
        // Separate warm tubes on the track-side edge of the dark spine.
        let lamp = |u| along(inner, roof - 0.32, u);
        m.beam(lamp(t + 0.012), lamp(t + 0.238), 0.2, 0.09, LIT | 0xfff4df);
    }
    if post {
        circle_column(m, a, column, floor, 0.315, roof - floor, RED);
        circle_column(m, a, column, floor, 0.326, 0.15, ENAMEL | 0x262221);
    }
}
