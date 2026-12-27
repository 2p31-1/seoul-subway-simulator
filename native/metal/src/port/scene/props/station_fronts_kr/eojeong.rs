//! Eojeong, long bridge side (19054, 46446, 46447). The small high
//! openings alternate between louvred vents and flush pieces of glass.
use super::{Batch, Frame, Lod, Mat, Vector3};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let clad = 0xa79787;
    let steel = 0xaea89f;
    let seam = 0x827466;
    // Keep the landing and railings. Replace the entrance and the flat
    // canopy of the 10.05 m link up to the turn over the stairs.
    f.block(-9.275, 3.35, -0.12, 22.25, 6.7, 0.24, clad);
    f.block(12.675, 3.35, -0.12, 15.45, 6.7, 0.24, clad);
    f.block(3.4, 0.35, -0.12, 3.1, 0.7, 0.24, seam);
    f.block(3.4, 5., -0.12, 3.1, 3.4, 0.24, clad);
    f.panel(Mat::GLASS, 3.4, 2., -0.135, 3.1, 2.6, 0x4e696e);
    for x in [1.9, 2.57, 3.4, 4.23, 4.9] {
        f.block(x, 2., -0.075, 0.075, 2.6, 0.17, steel);
    }
    f.block(3.4, 3.02, -0.042, 3.1, 0.09, 0.16, steel);
    f.block(3.4, 3.577, 5.025, 3.84, 0.135, 10.05, 0x847d71);
    f.block(3.4, 3.695, 5.024, 2.7, 0.11, 10.018, 0xb5a995);
    for s in [-1., 1.] {
        f.block(3.4 + s * 1.889, 3.58, 5.025, 0.21, 0.29, 10.08, steel);
        // Exposed bottom flanges on either side of the slab.
        let x = 3.4 + s * 1.28;
        f.block(x, 0.051, 5.025, 0.12, 0.15, 10.05, 0x756e66);
        f.block(x, -0.045, 5.025, 0.39, 0.05, 10.04, steel);
    }
    f.block(3.4, 0.157, 0.065, 3.58, 0.12, 0.15, seam);
    f.block(1.64, 1.893, 0.145, 0.091, 3.39, 0.095, steel);
    f.block(1.64, 0.222, 5.04, 0.096, 0.094, 9.88, steel);

    // Removable panel just before the wide twin grille.
    f.block(-16.98, 2.38, 0.017, 2.76, 3.61, 0.046, seam);
    f.face(-16.98, 2.38, 0.048, 2.7, 3.55, 0xa99a8c);
    for [x, y, w] in [
        [-14.37, 3.39, 0.76],
        [-13.58, 3.39, 0.76],
        [-12.32, 3.32, 0.36],
        [-9.12, 3.18, 0.4],
        [-7.13, 3.09, 0.43],
        [-3.79, 3.04, 0.45],
    ] {
        f.face(x, y, 0.024, w, 0.43, 0x423b34);
        if near {
            for i in 0..6 {
                f.face(x, y - 0.16 + f64::from(i) * 0.063, 0.032, w - 0.05, 0.02, steel);
            }
        }
    }
    f.face(-10.22, 3.19, 0.023, 1.51, 0.4, 0x647177);
    for (x, tint) in [(-6.18, 0x66777c), (-5.47, 0x8a9492), (-4.76, 0xb2a392)] {
        f.face(x, 3.06, 0.023, 0.675, 0.4, tint);
    }
    if near {
        for y in [0.51, 1.56, 2.62, 3.74, 4.89, 6.] {
            f.face(-9.275, y, 0.006, 22.25, 0.017, seam);
            f.face(12.675, y, 0.006, 15.45, 0.017, seam);
        }
        for i in 1..11 {
            f.face(-20.4 + f64::from(i) * 2.02, 3.35, 0.01, 0.017, 6.7, seam);
        }
        for i in 1..8 {
            f.face(4.95 + f64::from(i) * 1.92, 3.35, 0.01, 0.017, 6.7, seam);
        }
        for i in 0..8 {
            let z = 0.62 + f64::from(i) * 1.25;
            f.block(3.4, 3.776, z, 2.74, 0.053, 0.06, steel);
            f.block(3.4, 3.478, z, 3.81, 0.08, 0.068, 0x6e685e);
        }
    }
}
