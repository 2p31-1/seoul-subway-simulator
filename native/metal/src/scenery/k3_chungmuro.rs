//! Chungmuro, Line 3: pale ribbed vault springing from large dark wall tiles.
//! https://en.wikipedia.org/wiki/File:Seoul_subway_Line_3_Chungmuro_station_platform_20130503.jpg

use super::{Frame, Mesh, offset, width};
use std::f32::consts::FRAC_PI_2;

pub(super) fn bay(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    edge: f32,
    s: f32,
    deck: f32,
    floor: f32,
    roof: f32,
    _post: bool,
) {
    // Each island half owns the arch over its track. Follow the changing
    // track separation at both ends so adjacent bays share their seams.
    let mid_a = edge + s * deck;
    let mid_b = offset(b) * 0.5;
    let span_a = width(a) + 0.75;
    let span_b = width(b) + 0.75;
    let spring = floor + 2.1;
    let profile = |angle: f32, recess: f32| {
        let (sin, cos) = angle.sin_cos();
        let y = spring + (roof - spring + recess) * cos;
        [
            a.at(mid_a - s * (span_a + recess) * sin, y, 0.),
            b.at(mid_b - s * (span_b + recess) * sin, y, 0.),
        ]
    };

    // Recess the narrow joints between the pale longitudinal ribs.
    let mut prev = profile(0., 0.);
    for i in 0..32 {
        for (t, recess, color) in [
            (0.82, 0., 0xe5e3da),
            (0.91, 0.026, 0x979995),
            (1., 0., 0xc3c4bd),
        ] {
            let next = profile((i as f32 + t) * FRAC_PI_2 / 32., recess);
            m.quad(prev[0], prev[1], next[1], next[0], color);
            prev = next;
        }
    }

    // Set the tile faces just proud of the continuous grout backing.
    let [left, right] = prev;
    let height = spring + 0.66;
    m.quad(
        left,
        right,
        right - b.up * height,
        left - a.up * height,
        0x83817d,
    );
    let tile = |t: f32, drop: f32| {
        (left + a.r * (s * 0.012) - a.up * drop).lerp(right + b.r * (s * 0.012) - b.up * drop, t)
    };
    for row in 0..6 {
        let top = height * row as f32 / 6.;
        let bottom = top + height / 6. - 0.014;
        for col in 0..4 {
            let u = col as f32 / 4.;
            let v = u + 0.247;
            m.quad(
                tile(u, top),
                tile(v, top),
                tile(v, bottom),
                tile(u, bottom),
                0x454749,
            );
        }
    }
}
