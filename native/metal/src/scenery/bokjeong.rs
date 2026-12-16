//! K8 / 820. Commons: 820_Bokjeong_Platform.JPG (2013-04-05).
//! The view down the island shows the screen wall, not the far tunnel lining.
use super::{Frame, Mesh, REFLECT, block, strip};
use std::f32::consts::TAU;

// Keep the compact station plate just outside the curved cladding.
pub(super) const RADIUS: f32 = 0.58;

pub(super) fn column(m: &mut Mesh, f: Frame, x: f32, floor: f32, roof: f32, banded: bool) {
    const JOINT: u32 = 0xb6afa1;
    const RED: u32 = REFLECT | 0xcb4947;
    let base = floor + 0.11;
    let course = (roof - 0.49 - base) / 5.;

    // The banded service surround is wider along the platform. Straight
    // cheeks join the two half-round ends; its depth is estimated.
    let extension = if banded { 0.52 } else { 0. };
    let point = |angle: f32, z: f32| f.at(x + RADIUS * angle.cos(), base, z + RADIUS * angle.sin());
    // Split the surface at the joints rather than stacking nearly coincident
    // cylinders. Four narrow vertical joints divide each course into panels.
    for i in 0..(if banded { 26 } else { 24 }) {
        let angle = TAU * i as f32 / 24.;
        let z = if i < 12 { extension } else { -extension };
        let (a, b) = match i {
            24 => (point(0., -extension), point(0., extension)),
            25 => (point(TAU / 2., extension), point(TAU / 2., -extension)),
            _ => (point(angle, z), point(TAU * ((i + 1) % 24) as f32 / 24., z)),
        };
        let mut face = |left, right, low: f32, high: f32, color| {
            m.quad(
                left + f.up * low,
                right + f.up * low,
                right + f.up * high,
                left + f.up * high,
                color,
            );
        };
        face(a, b, -0.11, 0., 0x252329);
        face(a, b, 5. * course, roof - base, JOINT);
        let start = if i < 24 && i % 6 == 0 {
            let seam = point(angle + 0.016 / RADIUS, z);
            face(a, seam, 0., 5. * course, JOINT);
            seam
        } else {
            a
        };
        for row in 0..5 {
            let low = row as f32 * course;
            let high = low + course;
            if banded && row == 3 {
                face(start, b, low, low + 0.10, RED);
                face(start, b, low + 0.10, low + 0.28, 0xf6d744);
                face(start, b, low + 0.28, high - 0.016, RED);
            } else {
                face(start, b, low, high - 0.016, RED);
            }
            face(start, b, high - 0.016, high, JOINT);
        }
    }
    if banded {
        // Stainless access panel on the rounded end, above the black plinth.
        let z = extension + RADIUS;
        block(m, f, [x, base + 1., z - 0.04], [0.65, 2., 0.13], 0x494849);
        block(
            m,
            f,
            [x, base + 1., z + 0.04],
            [0.61, 1.96, 0.04],
            REFLECT | 0x928d83,
        );
    }
}

// Backless timber seats run along the column line, not across the aisle.
pub(super) fn bench(m: &mut Mesh, f: Frame, x: f32, floor: f32) {
    for dx in [-0.18, 0., 0.18] {
        block(
            m,
            f,
            [x + dx, floor + 0.43, 2.85],
            [0.17, 0.065, 2.8],
            0xa66433,
        );
    }
    for z in [1.8, 3.9] {
        block(m, f, [x, floor + 0.37, z], [0.5, 0.055, 0.08], 0x373536);
        for dx in [-0.19, 0.19] {
            block(
                m,
                f,
                [x + dx, floor + 0.175, z],
                [0.05, 0.35, 0.07],
                0x484547,
            );
        }
    }
}

// Replace the standard five-metre PSD bay, retaining the shared end returns.
pub(super) fn screen_wall(m: &mut Mesh, a: Frame, b: Frame, panel: f32) {
    let metal = REFLECT | 0xa7adae;
    let mut course = |low, high, color| {
        strip(m, a, b, panel, panel, low, low, 0., high - low, color);
    };
    course(1.13, 1.46, metal);
    course(1.46, 1.51, 0x393f43);
    course(1.51, 3.45, crate::mesh::GLASS | 0x9bb6bc);
    course(3.45, 3.53, metal);
    course(3.53, 3.85, 0x434b51);
    course(3.85, 3.90, metal);
    block(m, a, [panel, 2.515, 0.], [0.128, 2.77, 0.123], metal);
}
