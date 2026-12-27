//! Independent street-side fittings. The caller supplies the existing level
//! and the clear opening. No entrance positions, signs or stair lanes here.
use super::{Batch, Frame, Lod, Mat, Vector3, ribbon, sheet};

/// 44720. Narrow walk to a lift. Facing the lift, the pier is on the left
/// and the open edge on the right. Fit only to an existing clear, level run.
/// Origin between the two front rails, +Z out. Length and spacing estimated.
pub fn pier_walk_rails(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let steel = 0x8a8c86;
    for x in [-0.88, 0.88] {
        // Fold the hand tube around the longitudinal axis. Brighter facets
        // catch the light on top, with a dark reflected edge underneath.
        let n = if near { 12 } else { 6 };
        let point = |i: i32, z| {
            let theta = std::f64::consts::TAU * f64::from(i) / f64::from(n);
            [x + 0.026 * theta.cos(), 0.92 + 0.026 * theta.sin(), z]
        };
        for i in 0..n {
            let c = if i < n / 3 {
                0xc8c9c5
            } else if i < n / 2 {
                0x989d9c
            } else {
                0x585c5b
            };
            sheet(&f, [point(i, 0.), point(i + 1, 0.), point(i + 1, -4.50), point(i, -4.50)], c);
        }
        for z in [0.016, -4.516] {
            f.block(x, 0.92, z, 0.056, 0.056, 0.032, steel);
            if near {
                f.block(x, 0.92, z, 0.061, 0.061, 0.012, 0x656b69);
            }
        }
        // The wall side ends in brackets to the pier, the free edge on feet.
        for z in [-0.32, -1.60, -2.88, -4.16] {
            if x < 0. && z < -1. {
                f.block(x - 0.063, 0.876, z, 0.16, 0.032, 0.035, steel);
                f.block(x, 0.90, z, 0.024, 0.04, 0.029, steel);
                if near {
                    f.block(x - 0.152, 0.876, z, 0.018, 0.084, 0.084, 0x737574);
                }
            } else {
                f.block(x, 0.455, z, 0.034, 0.91, 0.039, steel);
                if near {
                    f.block(x, 0.023, z, 0.086, 0.036, 0.088, 0x535250);
                    f.block(x, 0.87, z, 0.048, 0.042, 0.051, 0xb0b0ab);
                }
            }
        }
    }
    f.block(0.88, 0.66, -2.24, 0.026, 0.027, 3.84, 0x777e7d);
}

/// 43852. Silver-framed glass lift beside an elevated hall. Origin at
/// shaft centre on the pavement, +Z towards the exposed side. Leave the
/// bottom bay clear and keep the bridge, lift doors and equipment separate.
/// The bay heights and side depth are estimates from the visible grid.
pub fn glazed_lift_cage(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let side = Frame::new(b, f.at(0., 0., 0.), yaw + std::f64::consts::FRAC_PI_2);
    let near = lod == Lod::Near;
    let alloy = 0xa4adac;
    let glass = 0x89aaa9;
    for s in [-1., 1.] {
        let x = s * 1.12;
        for z in [-0.98, 0.98] {
            f.block(x, 3.48, z, 0.115, 6.96, 0.115, alloy);
            if near {
                f.block(x, 0.15, z, 0.15, 0.28, 0.15, 0x686f70);
                f.face(x, 3.61, z + 0.062, 0.024, 6.58, 0xd1d3d0);
            }
        }
        // One transparent pane each side, one at the upper front. No
        // backing plate, so the internal grid is visible from the street.
        side.panel(Mat::GLASS, 0., 3.48, x, 1.845, 6.96, glass);
        f.block(x, 3.48, 0., 0.052, 6.96, 0.056, 0x869091);
        f.block(s * 0.37, 4.64, 0.98, 0.058, 4.64, 0.065, 0x889797);
        for i in 1..6 {
            let y = 1.16 * f64::from(i);
            f.block(x, y, 0., 0.083, 0.092, 1.845, alloy);
            if near {
                f.block(s * 1.17, y - 0.052, 0., 0.022, 0.026, 1.84, 0x737d7e);
            }
        }
    }
    f.panel(Mat::GLASS, 0., 4.64, 0.98, 2.125, 4.64, glass);
    for i in 2..6 {
        let y = 1.16 * f64::from(i);
        f.block(0., y, 0.98, 2.125, 0.105, 0.095, alloy);
        if near {
            f.face(0., y - 0.031, 1.033, 2.12, 0.014, 0x6d7575);
            for x in [-0.37, 0.37] {
                f.block(x, y, 1.04, 0.084, 0.128, 0.026, 0xc1c7c6);
            }
        }
    }
    f.block(0., 7.025, 0., 2.40, 0.13, 2.12, 0x818b8b);
    f.block(0., 7.13, 0., 2.44, 0.08, 2.16, 0xb7bebe);
}

/// 44556. Wall grip on the right of the mouth when looking in. In this
/// side elevation the drop is towards -X and +Z faces the clear passage.
/// Datum on the existing landing below the bend. Brackets and pitch are
/// estimated. This fitting says nothing about the adjoining stair type.
pub fn descending_wall_grip(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    // Short horizontal lead, radiused elbow and first descending section.
    for (x, y, u, v, z) in [
        (0.92, 0.90, 0., 0.90, 0.119),
        (0., 0.90, -0.12, 0.891, 0.123),
        (-0.12, 0.891, -0.23, 0.862, 0.119),
        (-0.23, 0.862, -0.34, 0.812, 0.123),
        (-0.34, 0.812, -1.48, 0.242, 0.119),
    ] {
        ribbon(&f, [x, y], [u, v], z, 0.046, 0.039, 0x717877);
        if near {
            ribbon(&f, [x, y + 0.009], [u, v + 0.009], z + 0.022, 0.009, 0.006, 0xcfd3d0);
        }
    }
    for (x, y) in [(0.69, 0.90), (-0.34, 0.812), (-1.24, 0.362)] {
        f.block(x, y - 0.098, 0.062, 0.031, 0.032, 0.124, 0x727875);
        f.block(x, y - 0.052, 0.119, 0.028, 0.072, 0.028, 0x9fa7a5);
        if near {
            f.block(x, y - 0.098, 0.012, 0.084, 0.078, 0.016, 0x5d6465);
            for dx in [-0.027, 0.027] {
                f.face(x + dx, y - 0.098, 0.023, 0.011, 0.012, 0xaaaead);
            }
        }
    }
    // The free end turns back into the existing wall.
    f.block(0.94, 0.90, 0.069, 0.040, 0.045, 0.138, 0x858c8b);
}

/// 43357 and 43361. Projecting pale metal portal and two fixed glazed
/// returns. Origin at the door line, +Z towards the forecourt. The width
/// is inferred from the doors. Fit to a broad glazed hall only, replacing
/// the barrel hood. Keep the central opening for the moving leaves.
pub fn square_glass_portal(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let stone = 0xd6d3cf;
    let metal = 0x969591;
    f.block(0., 2.775, 0.34, 6.72, 0.69, 1.36, stone);
    f.block(0., 2.401, 0.394, 5.58, 0.058, 1.206, 0x9d9b97);
    f.block(0., 2.284, -0.027, 5.58, 0.176, 0.226, metal);
    for s in [-1., 1.] {
        let x = s * 3.075;
        f.block(x, 1.215, 0.34, 0.57, 2.43, 1.36, 0xd0ceca);
        f.block(s * 2.763, 1.098, 0., 0.054, 2.196, 0.145, 0x858681);
        f.panel(Mat::GLASS, s * 2.044, 1.105, 0., 1.384, 2.178, 0x98adb0);
        f.block(s * 1.327, 1.098, 0., 0.05, 2.196, 0.079, metal);
        f.block(s * 2.044, 0.04, 0., 1.384, 0.08, 0.068, metal);
        f.block(s * 2.044, 2.164, 0., 1.384, 0.064, 0.068, metal);
        if near {
            f.block(s * 2.044, 1.106, -0.018, 0.033, 2.05, 0.058, 0x858989);
            f.block(s * 2.725, 1.098, 0.045, 0.018, 2.196, 0.021, 0xc7c5bf);
            f.face(x, 1.17, 1.027, 0.56, 0.012, 0xb0aea9);
            f.face(x, 0.065, 1.027, 0.56, 0.020, 0xafafa9);
            for i in 0..2 {
                let y = 1.02 + 1.12 * f64::from(i);
                f.block(s * 3.366, y, 0.34, 0.012, 0.014, 1.35, 0xb4b1aa);
            }
        }
    }
    if near {
        for i in -2..=2 {
            let x = f64::from(i) * 1.12;
            f.face(x, 2.775, 1.028, 0.014, 0.684, 0xb7b4b2);
            f.block(x, 2.366, 0.55, 0.014, 0.012, 0.86, 0x746e69);
        }
        f.face(0., 2.232, 0.093, 5.56, 0.016, 0x5c5a57);
    }
}

/// 43420 and 43439. Short luminous insert below the rail at the open
/// side of the stair mouth. Seen on opposite sides in the two views.
/// Centre the datum below the light at the upper landing. +Z faces into
/// the throat. The edge height and aperture are estimates. Fit only to
/// an existing cheek, keeping the portal, glass and lane geometry.
pub fn lit_cheek_trim(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    // Flush, shallow lamp with a dark return around the diffuser.
    f.block(0., 0.313, 0.013, 0.52, 0.087, 0.026, 0x686565);
    f.block(0., 0.313, 0.029, 0.461, 0.052, 0.006, 0xeee9db);
    f.panel(Mat::LAMP, 0., 0.313, 0.036, 0.438, 0.037, 0xfff9e7);
    // A polished cap and tubular rail, short of the landing corner.
    f.block(0., 0.785, 0.036, 1.80, 0.045, 0.072, 0x777976);
    f.block(0., 0.918, 0.111, 1.80, 0.038, 0.041, 0x757b7b);
    for x in [-0.72, 0.72] {
        f.block(x, 0.838, 0.064, 0.032, 0.034, 0.128, 0x818987);
        f.block(x, 0.878, 0.111, 0.03, 0.060, 0.03, 0x8e928e);
        if near {
            f.block(x, 0.838, 0.010, 0.064, 0.057, 0.014, 0x636865);
        }
    }
    if near {
        f.face(0., 0.925, 0.137, 1.80, 0.012, 0xced0c8);
        f.face(0., 0.796, 0.078, 1.80, 0.013, 0xbfc2bd);
        for x in [-0.245, 0.245] {
            f.face(x, 0.313, 0.032, 0.009, 0.012, 0xb7b2a7);
        }
    }
}

/// 47099. Short teal translucent walkway cover, with thin silver hoops
/// above two open sides. Origin at grade under the front hoop centre,
/// +Z facing out. The rise is about a third of the visible span. Width,
/// run and post height are estimates. Use only over a verified open walk.
/// The adjoining roofs, connection, landing and exit identity are unknown.
pub fn teal_walk_vault(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let n = if near { 20 } else { 10 };
    let point = |i: i32, offset: f64, z| {
        let angle = std::f64::consts::PI * f64::from(i) / f64::from(n);
        [-(1.33 + offset) * angle.cos(), 2.28 + (0.82 + offset) * angle.sin(), z]
    };
    for i in 0..n {
        // Stop each translucent skin at the hoop, without a second inner pane.
        for (front, back, tint) in [(-0.028, -0.852, 0x59aaa0), (-0.908, -1.732, 0x529d95)] {
            let [a, c, d, e] = [point(i, 0., front), point(i + 1, 0., front), point(i + 1, 0., back), point(i, 0., back)]
                .map(|[x, y, z]| f.at(x, y, z));
            b.quad(Mat::GLASS, a, c, d, e, tint, 1.);
        }
        // Continuous folded profiles share both edges at each joint.
        for z in [0., -0.88, -1.76] {
            let section = |j| {
                [point(j, -0.035, z + 0.028), point(j, 0.025, z + 0.028), point(j, 0.025, z - 0.028), point(j, -0.035, z - 0.028)]
            };
            let (l, r) = (section(i), section(i + 1));
            for (j, color) in [0xb0bdb9, 0x9ba6a3, 0x8d9997, 0x657774].into_iter().enumerate() {
                let k = (j + 1) % 4;
                sheet(&f, [l[j], r[j], r[k], l[k]], color);
            }
            if near {
                let lip = z + 0.034;
                sheet(
                    &f,
                    [point(i, 0.006, z + 0.028), point(i + 1, 0.006, z + 0.028), point(i + 1, 0.018, lip), point(i, 0.018, lip)],
                    0xd3d8d1,
                );
            }
        }
    }
    // No side glass, walls or plinth. The thin uprights carry edge beams.
    let sides = if near { 8 } else { 6 };
    for x in [-1.33, 1.33] {
        f.block(x, 2.245, -0.88, 0.09, 0.07, 1.816, 0x818e8d);
        for z in [-0.075, -1.685] {
            f.block(x, 2.16, z, 0.11, 0.10, 0.118, 0x9ca6a4);
            let tube = |i: i32, y| {
                let angle = std::f64::consts::TAU * f64::from(i % sides) / f64::from(sides);
                [x + 0.037 * angle.cos(), y, z + 0.037 * angle.sin()]
            };
            for j in 0..sides {
                sheet(&f, [tube(j, 0.), tube(j, 2.11), tube(j + 1, 2.11), tube(j + 1, 0.)], 0xa4b0af);
            }
        }
    }
}

#[cfg(test)]
pub(super) const SAMPLES: &[super::Sample] = &[
    ("pier_walk_rails", pier_walk_rails),
    ("glazed_lift_cage", glazed_lift_cage),
    ("descending_wall_grip", descending_wall_grip),
    ("square_glass_portal", square_glass_portal),
    ("lit_cheek_trim", lit_cheek_trim),
    ("teal_walk_vault", teal_walk_vault),
];
