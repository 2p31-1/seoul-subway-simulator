//! Y116 (19056). Bridge-facing concourse wall, including the recessed
//! service balcony just above the bridge. Bottom datum at the hall soffit.
//! Estimated bay widths. The bridge, lift and upper platform remain in place.
use super::{Batch, Frame, Lod, Mat, Vector3, ribbon, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let clad = 0xaaa49e;
    let frame = 0x343d42;
    // Break up the panel wall around the two holes. Leave the lower left
    // corner open for the bridge and the adjoining doorway.
    let bay = |x0: f64, x1: f64, y0: f64, y1: f64| {
        f.block((x0 + x1) / 2., (y0 + y1) / 2., -0.12, x1 - x0, y1 - y0, 0.24, clad);
    };
    bay(-18., -12., 0., 6.7);
    bay(-12., -8., 0., 0.21);
    bay(-12., -8., 2.65, 3.27);
    bay(-12., -8., 5.25, 6.7);
    bay(-8., 0., 0., 6.7);
    bay(0., 14.4, 0., 0.65);
    bay(0., 14.4, 5.25, 6.7);
    bay(14.4, 18., 0., 6.7);
    f.panel(Mat::GLASS, 7.2, 2.95, -0.12, 14.4, 4.6, 0x537582);
    for i in 0..=8 {
        f.block(1.8 * i as f64, 2.95, -0.065, 0.075, 4.6, 0.18, frame);
    }
    for i in 0..=6 {
        let h = 0.65 + 4.6 * i as f64 / 6.;
        f.block(7.2, h, -0.009, 14.4, 0.071, 0.14, 0x262d32);
    }
    // The black louvres interrupt a single row of the blue windows.
    f.block(3.6, 4.10, -0.025, 3.54, 0.69, 0.12, 0x292929);
    let n = if lod == Lod::Near { 10 } else { 4 };
    for i in 0..n {
        f.face(3.6, 3.76 + (i as f64 + 0.5) * 0.68 / n as f64, 0.071, 3.5, 0.32 / n as f64, 0x585b5c);
    }
    // Recess, its cheeks and the guard at the open edge.
    f.block(-10., 4.26, -1.05, 4., 1.98, 0.12, 0x4a4744);
    for x in [-11.94, -8.06] {
        f.block(x, 4.26, -0.59, 0.12, 1.98, 0.91, 0x676562);
    }
    for y in [3.31, 5.21] {
        f.block(-10., y, -0.5, 3.78, 0.08, 1., 0x817e7b);
    }
    for y in [3.46, 3.88] {
        f.block(-10., y, -0.115, 3.85, 0.045, 0.048, frame);
    }
    for x in [-11.8, -10., -8.2] {
        f.block(x, 3.63, -0.12, 0.047, 0.55, 0.043, frame);
    }
    // Two stays over the bridge receiver. The bridge roof meets this lip.
    f.block(-10., 2.68, 0.41, 4.6, 0.19, 1.16, 0x686969);
    for x in [-12.14, -7.86] {
        let a = |x, z| [x, 3.23 - z * 0.52, z];
        sheet(&f, [a(x - 0.04, 0.), a(x + 0.04, 0.), a(x + 0.04, 0.99), a(x - 0.04, 0.99)], frame);
    }
    // Corner rainwater pipe on the cladding, kicked in at the underside.
    ribbon(&f, [16.68, 0.23], [16.68, 6.7], 0.098, 0.113, 0.145, 0xc2c0bc);
    ribbon(&f, [16.68, 0.23], [16.35, 0.03], 0.083, 0.113, 0.144, 0xaaa8a2);
    for y in [1.33, 5.44] {
        f.block(16.68, y, 0.093, 0.192, 0.063, 0.206, 0x8f8d86);
    }
    for (x, y, w) in [(-13.16, 4.41, 0.55), (-3.05, 4.86, 0.36), (-2.23, 4.86, 0.48), (15.34, 3.16, 0.81)] {
        f.face(x, y, 0.014, w, 0.29, 0x444341);
        if lod == Lod::Near {
            for i in -2..=2 {
                f.face(x, y + i as f64 * 0.052, 0.029, w, 0.017, 0x9f9e9c);
            }
        }
    }
    if lod == Lod::Near {
        for x in [-17., -14., -6., -3.4, 15.71] {
            f.face(x, 3.35, 0.009, 0.018, 6.7, 0x807e7a);
        }
        for i in 1..10 {
            let y = 0.67 * i as f64;
            for (x, w) in [(-15., 6.), (-4., 8.), (16.2, 3.6)] {
                f.face(x, y, 0.006, w, 0.016, 0x848481);
            }
        }
        for i in 1..18 {
            f.face(-11.8 + i as f64 * 0.2, 3.63, -0.067, 0.018, 0.47, frame);
        }
    }
}
