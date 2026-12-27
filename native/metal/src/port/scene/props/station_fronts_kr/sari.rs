//! Sari. Glass annex to the right of the portal at exit 1 (18578).
//! The wide construction view (28727) gives the rising return of its eave.
//! Its eave stands above that of the hall beside it (28727), so the storeys
//! over the doors are taller than first drawn. All heights are estimates.
//! Datum at the annex, independent of the stairs and the ochre canopy.
use super::{Batch, Frame, Lod, Vector3, glazing, ribbon, sheet};

/// Top of the wall, and of the thin roof at `x` along the front.
pub const WALL: f64 = 13.8;
pub fn roof(x: f64) -> f64 {
    let t = (x + 7.6) / 15.2;
    WALL + 0.88 + 1.6 * (t - 0.32) * (t - 0.32)
}
/// Heights above the door, which keeps its own.
fn up(y: f64) -> f64 {
    if y < 2.4 { y } else { 2.4 + (y - 2.4) * (WALL - 2.4) / 7.54 }
}

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let aluminium = 0xb9c2c1;
    let dark = 0x374b4d;
    // Curtain wall with a recessed entrance below a narrow projecting shaft.
    for i in 0..3 {
        let x = 1.8 + f64::from(i) * 2.16;
        let glass = if i == 1 { 0x498686 } else { 0x487676 };
        glazing(&f, [x, WALL / 2. + 0.09, -0.13], [2.16, WALL - 0.18], [2, 8], [glass, 0x95adac], lod);
        f.block(x, 0.09, -0.11, 2.16, 0.18, 0.22, 0x878984);
        f.block(x - 1.08, WALL / 2. + 0.09, -0.09, 0.074, WALL - 0.18, 0.18, aluminium);
        f.face(x, up(5.12), -0.095, 2.09, 0.69, 0x899b9d);
        if near {
            f.face(x, up(5.12) + 0.3, -0.085, 2.09, 0.045, 0xc8ccca);
        }
    }
    f.block(7.15, WALL / 2. + 0.09, 0., 0.14, WALL - 0.18, 0.35, aluminium);
    for x in [-7.05, -3.23, 0.59] {
        f.block(x, WALL / 2., 0.36, 0.26, WALL, 0.98, 0xd4d8d6);
        if near {
            for j in 1..11 {
                f.face(x, 1.22 * f64::from(j), 0.86, 0.255, 0.024, 0x787e7b);
            }
        }
    }
    for x in [-5.14, -1.32] {
        glazing(&f, [x, (up(9.36) + 2.4) / 2., 0.615], [3.56, up(9.36) - 2.4], [3, 8], [0x385455, 0x879693], lod);
        f.block(x, 2.34, 0.52, 3.56, 0.12, 0.38, aluminium);
        f.block(x, WALL - 0.29, 0.54, 3.56, 0.58, 0.35, 0x273539);
        // Alternating opaque bands are interrupted by the white uprights.
        for y in [3.72, 6.04, 8.36] {
            f.face(x, up(y), 0.65, 3.54, 0.21, 0x779894);
        }
        if near {
            for j in 0..5 {
                f.block(x, WALL - 0.54 + f64::from(j) * 0.105, 0.755, 3.56, 0.046, 0.08, 0x768080);
            }
        }
    }
    glazing(&f, [-1.32, 1.14, 0.52], [3.56, 2.28], [3, 2], [0x355255, 0x859495], lod);
    f.block(-3.23, WALL + 0.105, 0.365, 7.9, 0.21, 1.00, 0xcfd4d2);

    // A thin trough roof over the grey wing, rising more on its outer end.
    let point = |i: i32| {
        let x = -7.6 + 1.9 * f64::from(i);
        [x, roof(x)]
    };
    for i in 0..8 {
        let [l, a] = point(i);
        let [r, c] = point(i + 1);
        sheet(&f, [[l, WALL, -0.10], [r, WALL, -0.10], [r, c, -0.1], [l, a, -0.1]], dark);
        ribbon(&f, [l, a], [r, c], 0.14, 0.48, 2.92, aluminium);
        if near {
            ribbon(&f, [l, a - 0.208], [r, c - 0.208], 1.62, 0.032, 0.045, 0x7a8889);
        }
    }
}
