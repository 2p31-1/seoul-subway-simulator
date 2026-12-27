//! Optional fittings. Replace an existing wall appliance only at its own
//! anchor. The lift pieces leave the existing shafts, leaves and opening
//! mechanism to the concourse and way builders.
//!
//! Dimensions fit the simulator. The glazed double portal, dark header,
//! side controls and directory follow the May 2022 B2 view. The landing
//! portal and cabinet details are estimates from the existing apertures.

use super::*;

#[derive(Clone, Copy, Debug)]
pub enum Equipment {
    /// Wall surface, 0.30 m above the walking surface. Retain the separate extinguisher.
    Hydrant,
    /// Square light box only, without a support or a prescribed route.
    ExitLight,
    /// Plain grey leaf as seen at the interchange. No use assigned to the room.
    ServiceDoor,
    /// Bottom centre of each B2 portal on the shaft face (mid +/- 2.485 m).
    LiftTrim,
    /// Wall face around the smaller lift on the way to Line 5.
    LandingTrim,
    /// One per B2 leaf. Centre laterally on the leaf face, bottom 0.53 m above floor.
    LiftWindow,
    /// Centre between the two B2 portals, on the glazing, bottom at 1.21 m.
    LiftDirectory,
}

pub(super) fn size(kind: Equipment) -> Point {
    match kind {
        Equipment::Hydrant => [0.90, 1.30, 0.090],
        Equipment::ExitLight => [0.26, 0.26, 0.080],
        Equipment::ServiceDoor => [1.12, 2.20, 0.125],
        Equipment::LiftTrim => [1.48, 2.75, 0.135],
        Equipment::LandingTrim => [1.60, 2.40, 0.105],
        Equipment::LiftWindow => [0.318, 1.37, 0.012],
        Equipment::LiftDirectory => [0.54, 1.16, 0.043],
    }
}

const METAL: u32 = 0xbac0c1;
const EDGE: u32 = 0x737b80;
const INK: u32 = 0x222630;

// Three strips, clipped corners. +Z is the front even on the opposite
// face of the shaft. Avoid coincident corners on the small button caps.
fn lens(s: &Site<'_>, mat: Mat, [x, y, z]: Point, [w, h, depth]: Point, color: u32) {
    let point = |u: f64, v: f64| [x + u * w * 0.5, y + v * h * 0.5, z];
    for [a, b, l, r] in [[-1., -0.48, 0.43, 1.], [-0.48, 0.48, 1., 1.], [0.48, 1., 1., 0.43]] {
        s.quad(mat, [point(-l, a), point(l, a), point(r, b), point(-r, b)], color);
    }
    let rim = [(-0.43, -1.), (0.43, -1.), (1., -0.48), (1., 0.48), (0.43, 1.), (-0.43, 1.), (-1., 0.48), (-1., -0.48)];
    let back = |[u, v, _]: Point| [u, v, z - depth];
    for i in 0..rim.len() {
        let (a, b) = rim[i];
        let (c, d) = rim[(i + 1) % rim.len()];
        let (u, v) = (point(a, b), point(c, d));
        s.quad(mat, [back(u), back(v), v, u], color);
    }
}

fn hydrant(s: &Site<'_>) {
    // Match wall_calls::hydrant's white split front and red alarm height.
    s.block(Mat::STEEL, [0., 0.65, 0.020], [0.90, 1.30, 0.040], EDGE);
    for (bottom, top) in [(0.017, 0.986), (0.998, 1.283)] {
        s.block(Mat::PAINT, [0., (bottom + top) * 0.5, 0.046], [0.868, top - bottom, 0.012], 0xe4e2dc);
    }
    s.block(Mat::STEEL, [-0.105, 1.15, 0.058], [0.178, 0.164, 0.012], 0x929696);
    s.block(Mat::PAINT, [-0.105, 1.15, 0.072], [0.132, 0.113, 0.016], 0x92281e);
    lens(s, Mat::RED, [-0.105, 1.15, 0.086], [0.086, 0.084, 0.006], 0xc82a1d);
    s.block(Mat::STEEL, [-0.184, 0.817, 0.055], [0.282, 0.223, 0.006], 0xbcbdb9);
    s.label([0.171, 0.444, 0.052], 0.206, 0.607);
    s.detail(|s| {
        for y in [0.357, 0.524] {
            s.block(Mat::STEEL, [-0.36, y, 0.066], [0.022, 0.018, 0.028], EDGE);
        }
        s.block(Mat::STEEL, [-0.36, 0.44, 0.085], [0.022, 0.185, 0.010], METAL);
        lens(s, Mat::LAMP, [-0.115, 1.163, 0.088], [0.040, 0.026, 0.002], 0xff7459);
        for y in [0.18, 0.82, 1.14] {
            s.block(Mat::STEEL, [0.432, y, 0.05], [0.023, 0.091, 0.020], METAL);
        }
    });
}

fn light(s: &Site<'_>) {
    s.block(Mat::STEEL, [0., 0.13, 0.032], [0.26, 0.26, 0.064], 0x5c6664);
    s.block(Mat::BASE, [0., 0.13, 0.068], [0.246, 0.246, 0.008], 0xd5ddda);
    s.block(Mat::LAMP, [0., 0.13, 0.076], [0.223, 0.223, 0.008], 0x32bf8c);
    s.label([0., 0.13, 0.080], 0.219, 0.219);
}

fn service(s: &Site<'_>) {
    s.block(Mat::STEEL, [0., 1.10, 0.020], [1.12, 2.20, 0.04], EDGE);
    s.block(Mat::BASE, [0., 1.063, 0.042], [0.981, 2.122, 0.004], 0x4a4d4e);
    for x in [-0.526, 0.526] {
        s.block(Mat::STEEL, [x, 1.065, 0.063], [0.068, 2.13, 0.046], 0xaeafb0);
    }
    s.block(Mat::STEEL, [0., 2.165, 0.063], [1.12, 0.07, 0.046], 0xaeafb0);
    s.block(Mat::PAINT, [0., 1.07, 0.051], [0.96, 2.10, 0.014], 0xa5aaab);
    s.block(Mat::STEEL, [0.376, 1.012, 0.062], [0.066, 0.152, 0.008], 0x454648);
    s.block(Mat::STEEL, [0.376, 1.046, 0.086], [0.035, 0.035, 0.040], EDGE);
    s.block(Mat::BASE, [0.318, 1.046, 0.115], [0.149, 0.027, 0.020], INK);
    s.detail(|s| {
        for y in [0.205, 1.035, 1.935] {
            s.block(Mat::STEEL, [-0.486, y, 0.055], [0.018, 0.113, 0.028], METAL);
        }
        lens(s, Mat::STEEL, [0.376, 0.973, 0.068], [0.033, 0.033, 0.002], METAL);
        s.block(Mat::BASE, [0.376, 0.973, 0.070], [0.004, 0.015, 0.002], INK);
        s.block(Mat::STEEL, [0., 2.14, 0.087], [0.985, 0.012, 0.002], METAL);
    });
}

// At B2 the glass projects 50 mm from the shaft face, the doors 90 mm,
// the centre seal 100 mm and the new window trim 102 mm. On the landing
// the door fronts project 70 mm. Keep all uprights in front of the swept
// volume. Only the lintel above the doors returns to the mounting plane.
#[derive(Clone, Copy)]
struct Portal {
    half: f64,
    head: f64,
    back: f64,
    face: f64,
}
const B2: Portal = Portal { half: 0.48, head: 2.21, back: 0.108, face: 0.119 };
const LANDING: Portal = Portal { half: 0.56, head: 2.11, back: 0.076, face: 0.100 };

fn portal(s: &Site<'_>, main: bool) {
    let (p, wide, high) = if main { (B2, 1.48, 2.45) } else { (LANDING, 1.60, 2.40) };
    let width = wide * 0.5 - p.half;
    for side in [-1., 1.] {
        let centre = side * (p.half + width * 0.5);
        s.block(Mat::STEEL, [centre, p.head * 0.5, (p.face + p.back) * 0.5], [width, p.head, p.face - p.back], METAL);
        s.block(Mat::STEEL, [side * (p.half + 0.009), p.head * 0.5, p.face + 0.0015], [0.018, p.head, 0.003], EDGE);
    }
    // Above the opening only. A cap against the shaft and a metal fascia
    // in front of the existing glass and header.
    let mid = (p.head + high) * 0.5;
    s.block(Mat::STEEL, [0., mid, (p.face + 0.053) * 0.5], [wide, high - p.head, p.face - 0.053], METAL);
    let mount = if main { 2.375 } else { 2.31 };
    s.block(Mat::STEEL, [0., (high + mount) * 0.5, 0.0265], [wide, high - mount, 0.053], EDGE);
    lens(s, Mat::BASE, [0., mid, p.face + 0.003], [0.378, 0.085, 0.003], 0x191a1d);
    // Warm pilot light. Do not assert a floor or a direction of movement.
    lens(s, Mat::LAMP, [0., mid, p.face + 0.005], [0.038, 0.019, 0.002], 0xe69545);
    if main {
        s.block(Mat::BASE, [0., 2.60, 0.051], [wide, 0.30, 0.102], 0x484353);
        s.label([0., 2.60, 0.102], 1.42, 0.25);
        s.block(Mat::STEEL, [0.638, 1.046, 0.122], [0.112, 0.424, 0.006], 0x919b9c);
        s.block(Mat::BASE, [0.638, 1.87, 0.122], [0.118, 0.62, 0.006], 0x363946);
        for y in [0.991, 1.094] {
            s.block(Mat::BASE, [0.638, y, 0.128], [0.058, 0.058, 0.006], INK);
            lens(s, Mat::STEEL, [0.638, y, 0.135], [0.039, 0.039, 0.004], METAL);
        }
    }
    // The landing already has a separate call panel 1.06 m to one side.
    s.detail(|s| {
        for side in [-1., 1.] {
            s.block(Mat::STEEL, [side * (wide * 0.5 - 0.014), high * 0.5, p.face + 0.002], [0.022, high, 0.004], 0xd5d8d7);
            s.block(Mat::STEEL, [side * (p.half + width * 0.5), 0.032, p.face + 0.002], [width - 0.052, 0.064, 0.004], EDGE);
        }
        s.block(Mat::STEEL, [0., p.head + 0.01, p.face + 0.002], [wide - 0.07, 0.02, 0.004], EDGE);
    });
}

fn window(s: &Site<'_>) {
    // Reflective insert on the face of one retained leaf. The opaque
    // backing remains part of the door. No clear view into the shaft.
    s.block(Mat::STEEL, [0., 0.685, 0.003], [0.318, 1.37, 0.006], EDGE);
    s.block(Mat::BASE, [0., 0.685, 0.007], [0.291, 1.349, 0.002], 0x263e42);
    s.block(Mat::GLASS, [0., 0.685, 0.010], [0.27, 1.33, 0.004], 0x759991);
    s.detail(|s| {
        for x in [-0.151, 0.151] {
            s.block(Mat::STEEL, [x, 0.685, 0.0075], [0.007, 1.344, 0.003], METAL);
        }
    });
}

fn directory(s: &Site<'_>) {
    s.block(Mat::STEEL, [0., 0.38, 0.013], [0.54, 0.76, 0.026], EDGE);
    s.block(Mat::BASE, [0., 0.337, 0.0345], [0.522, 0.653, 0.017], 0x383645);
    s.block(Mat::BASE, [0., 0.711, 0.0345], [0.522, 0.087, 0.017], 0xd7d5d1);
    s.block(Mat::BASE, [0., 0.96, 0.0215], [0.39, 0.40, 0.043], 0x454454);
    s.label([0., 0.96, 0.043], 0.37, 0.37);
    s.label([0., 0.337, 0.043], 0.50, 0.63);
}

pub(super) fn draw(s: &Site<'_>, kind: Equipment) {
    match kind {
        Equipment::Hydrant => hydrant(s),
        Equipment::ExitLight => light(s),
        Equipment::ServiceDoor => service(s),
        Equipment::LiftTrim => portal(s, true),
        Equipment::LandingTrim => portal(s, false),
        Equipment::LiftWindow => window(s),
        Equipment::LiftDirectory => directory(s),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn b2_inserts_fit_one_leaf_and_clear_jambs_at_full_travel() {
        let [w, h, d] = size(Equipment::LiftWindow);
        assert!(0.23 - w * 0.5 > 0.006);
        assert!(0.23 + w * 0.5 < 0.46);
        assert!(0.53 + h < 2.20);
        for side in [-1., 1.] {
            for opening in [0., 0.5, 1.] {
                let x: f64 = side * (0.23 + 0.46 * opening);
                let passes_jamb = x.abs() + w * 0.5 >= B2.half;
                assert!(!passes_jamb || B2.back >= 0.090 + d + 0.005);
                let gap = 1.30 - size(Equipment::LiftDirectory)[0] * 0.5;
                assert!(x.abs() + 0.23 < gap);
            }
        }
    }

    #[test]
    fn trims_leave_original_doors_and_landing_controls_clear() {
        for (kind, p, leaf, top, z) in [(Equipment::LiftTrim, B2, 0.46, 2.20, 0.10), (Equipment::LandingTrim, LANDING, 0.545, 2.10, 0.07)] {
            let [width, height, depth] = size(kind);
            assert!(p.half > leaf && p.head > top && p.back > z);
            assert!(p.face + 0.005 <= depth + 1e-9);
            assert!(height > p.head && width > p.half * 2.);
        }
        // The smaller lift's call button starts 1.00 m from the centre.
        assert!(size(Equipment::LandingTrim)[0] * 0.5 < 1.);
    }
}
