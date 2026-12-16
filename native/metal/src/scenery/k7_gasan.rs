//! Gasan Digital Complex, Line 7.
//! https://commons.wikimedia.org/wiki/File:Q54328_Gasan_Digital_Complex_A04.JPG
//! The view along the doors shows a pale, jointed vault over the walkway
//! with paired lights at its crown. The profile, panel pitch and repetition
//! along both platforms are estimates; the track ceiling is not visible.

use super::{Frame, Mesh};
use std::f32::consts::FRAC_PI_2;

pub(super) fn bay(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    edge: f32,
    s: f32,
    deck: f32,
    _floor: f32,
    roof: f32,
    _post: bool,
) {
    // Spring from the generic PSD header to the back wall. The slab and
    // transverse beams stay above the lining, including at the crown.
    let door = 0.16;
    let mid = (door + deck) * 0.5;
    let crown = roof - 0.68;
    let half_light = 0.16;
    let joint = 0x505457;
    let point = |x, y, t| {
        let lateral = edge + s * x;
        a.at(lateral, y, 0.).lerp(b.at(lateral, y, 0.), t)
    };
    let mut face = |left, right, start, end, color| {
        let ((x, y), (u, v)) = if s > 0. { (left, right) } else { (right, left) };
        m.quad(
            point(x, y, start),
            point(x, y, end),
            point(u, v, end),
            point(u, v, start),
            color,
        );
    };

    // Tile each facet with adjoining faces rather than layering joint
    // lines over the panels, which flickers down the length of the hall.
    for side in [-1., 1.] {
        let profile = |i: usize| {
            let (sin, cos) = (FRAC_PI_2 * i as f32 / 7.).sin_cos();
            let x = half_light + (mid - door - half_light) * sin;
            (mid + side * x, 3.90 + (crown - 3.90) * cos)
        };
        for i in 0..7 {
            let (x, y) = profile(i);
            let (u, v) = profile(i + 1);
            let seam = (x + (u - x) * 0.035, y + (v - y) * 0.035);
            let (left, right) = if side > 0. {
                face((x, y), seam, 0., 1., joint);
                (seam, (u, v))
            } else {
                face(seam, (x, y), 0., 1., joint);
                ((u, v), seam)
            };
            for row in 0..4 {
                let t = row as f32 * 0.25;
                face(left, right, t, t + 0.004, joint);
                face(left, right, t + 0.004, t + 0.25, 0xbcbdb9);
            }
        }
    }

    // Flush twin diffusers in the flat centre panel.
    let mut band = |l, r, start, end, color| {
        face((mid + l, crown), (mid + r, crown), start, end, color);
    };
    for t in [0., 0.5] {
        band(-half_light, half_light, t, t + 0.12, joint);
        band(-half_light, half_light, t + 0.38, t + 0.5, joint);
        for (l, r, color) in [
            (-half_light, -0.13, joint),
            (-0.13, -0.015, super::LIT | 0xeaf5ff),
            (-0.015, 0.015, joint),
            (0.015, 0.13, super::LIT | 0xeaf5ff),
            (0.13, half_light, joint),
        ] {
            band(l, r, t + 0.12, t + 0.38, color);
        }
    }
}
