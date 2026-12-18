//! Line 5, 527. Platform looking towards Yeouido along the Banghwa-bound doors.
//! https://commons.wikimedia.org/wiki/File:Seoul-metro-527-Yeouinaru-station-platform-20180915-141340.jpg

use super::{Frame, Mesh};
use std::f32::consts::TAU;

// Island posts sit 72% of the way to the centreline. Leave clearance
// between the two rows even where the tracks converge.
pub(super) fn radius(deck: f32) -> f32 {
    (deck * 0.26).min(0.59)
}

pub(super) fn pillar(m: &mut Mesh, f: Frame, x: f32, floor: f32, roof: f32, deck: f32, bay: i32) {
    let r = radius(deck);
    let h = roof - floor;
    let base = f.at(x, floor, 0.);
    let signed = bay % 4 == 0;
    let rows = ((h - 0.14) / 0.235).round() as i32;
    let radial = |i: i32| {
        let (sin, cos) = (TAU * (i % 24) as f32 / 24.).sin_cos();
        f.r * cos + f.f * sin
    };
    for i in 0..24 {
        let (a, b) = (radial(i), radial(i + 1));
        let mut strip = |u, v, low: f32, high: f32, depth: f32, color| {
            let left = base + a.lerp(b, u) * (r + depth);
            let right = base + a.lerp(b, v) * (r + depth);
            m.quad(
                left + f.up * low,
                right + f.up * low,
                right + f.up * high,
                left + f.up * high,
                color,
            );
        };

        // Narrow porcelain tiles. Cross the continuous joints rather than
        // emitting a separate quad for every tile on every post.
        strip(0., 1., 0., h, 0., 0xd8d7d5);
        for u in [0., 0.5] {
            strip(u, u + 0.043, 0.14, h, 0.003, 0x50494b);
        }
        for row in 1..rows {
            let y = 0.14 + (h - 0.14) * row as f32 / rows as f32;
            strip(0., 1., y, y + 0.01, 0.005, 0x595154);
        }

        // Brushed kick plate, dark joint and ceiling collar.
        strip(0., 1., 0., 0.12, 0.009, 0x898482);
        strip(0., 1., 0.12, 0.14, 0.009, 0x483e41);
        strip(0., 1., h - 0.045, h, 0.011, 0x696466);
        // Uneven tarnish and short shoe rubs, stable as the mesh rebuilds.
        let wear = (i * 7 + bay * 3) % 13;
        strip(0., 1., 0., 0.009 + wear as f32 * 0.001, 0.012, 0x605a57);
        if wear < 3 {
            let y = 0.035 + wear as f32 * 0.017;
            strip(0.08, 0.68, y, y + 0.008, 0.012, 0x514d4c);
            strip(0.31, 0.84, y + 0.01, y + 0.014, 0.012, 0xada8a2);
        }

        // Only the nameplate bays carry the white wrap with indigo rules.
        if signed {
            let y = 2.89 - floor;
            strip(0., 1., y - 0.58, y + 0.58, 0.012, 0xe3e3e8);
            for (dy, width) in [(-0.58, 0.05), (-0.22, 0.012), (0.53, 0.05)] {
                strip(0., 1., y + dy, y + dy + width, 0.015, 0x332578);
            }
        }
    }
    if signed {
        let face = crate::fonts::station("K5", true);
        // Set each glyph tangent to the wrap so the ends don't float off
        // the cylinder. Repeat for both approaches and across the platform.
        for side in 0..4 {
            for (text, height, pitch, color) in [
                ("여의나루", 3.14, 0.32, 0x171624),
                ("Yeouinaru", 2.89, 0.143, 0x171624),
                ("527", 2.51, 0.19, 0x332578),
            ] {
                let mid = (text.chars().count() - 1) as f32 * 0.5;
                let start = side as f32 * TAU / 4.;
                // The station name is baked whole: bend its spans round the wrap.
                let style = crate::fonts::Style::Seoul;
                if let Some(art) = crate::fonts::station_art(style, crate::fonts::INSCRIPTION, text)
                {
                    let at = f.at(x, height, 0.);
                    let arc = (2. * mid + 0.94) * pitch * r;
                    wrap(m, f, art, at, r, start, arc, pitch * r * 1.2, color);
                    continue;
                }
                for (j, ch) in text.chars().enumerate() {
                    let angle = start + (j as f32 - mid) * pitch;
                    let (sin, cos) = angle.sin_cos();
                    let normal = f.r * cos + f.f * sin;
                    crate::fonts::lettering(
                        m,
                        face,
                        ch.encode_utf8(&mut [0; 4]),
                        f.at(x, height, 0.) + normal * (r + 0.019),
                        f.up.cross(normal),
                        f.up,
                        pitch * r * 0.94,
                        pitch * r * 1.2,
                        color,
                        23.,
                    );
                }
            }
        }
    }
}

// Lay a baked label on the column: arc length along the face is the label's
// x, fitted into `arc` × `h` like `lettering`. Long spans are split so the
// chords stay on the 19 mm offset instead of cutting into the column.
fn wrap(
    m: &mut Mesh,
    f: Frame,
    art: crate::fonts::Art,
    at: glam::Vec3,
    r: f32,
    start: f32,
    arc: f32,
    h: f32,
    color: u32,
) {
    let (width, height) = (art.width as f32, art.height as f32);
    let k = (arc / width).min(h / height);
    let point = |x: f32, y: f32| {
        let (sin, cos) = (start + (x - width * 0.5) * k / r).sin_cos();
        at + (f.r * cos + f.f * sin) * (r + 0.019) + f.up * ((height * 0.5 - y) * k)
    };
    for [x0, y0, x1, y1] in art.spans() {
        let (x0, x1, y0, y1) = (x0 as f32, x1 as f32, y0 as f32, y1 as f32);
        let pieces = ((x1 - x0) * k / r / 0.06).ceil().max(1.);
        for i in 0..pieces as usize {
            let a = x0 + (x1 - x0) * i as f32 / pieces;
            let b = x0 + (x1 - x0) * (i + 1) as f32 / pieces;
            m.quad(
                point(a, y1),
                point(b, y1),
                point(b, y0),
                point(a, y0),
                color,
            );
        }
    }
}
