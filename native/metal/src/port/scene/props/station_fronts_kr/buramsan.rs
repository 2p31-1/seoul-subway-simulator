//! Buramsan, street side of exit 2. The older entrance view (28447) and
//! details at 30970 and 36032 show the slatted hood and paired ring joints.
//! Ground at the opening is the datum. Leave the central passage open.
use super::{Batch, Frame, Lod, Vector3, glazing, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let metal = 0xb8b9b4;
    // The open bay has a short fanlight and two narrow fixed lights.
    glazing(&f, [0., 2.59, -0.10], [6.52, 0.74], [7, 1], [0x434750, metal], lod);
    f.block(0., 2.20, -0.07, 6.52, 0.09, 0.14, metal);
    f.block(0., 3.28, -0.12, 15.6, 0.64, 0.24, 0xdddbcd);
    f.block(0., 3.095, 0.048, 6.52, 0.27, 0.096, 0x443e41);
    for side in [-1., 1.] {
        let x = side * 2.79;
        glazing(&f, [x, 1.08, -0.14], [0.91, 2.16], [1, 2], [0x343e49, metal], lod);
        f.block(side * 2.32, 1.08, -0.08, 0.085, 2.16, 0.14, metal);
        f.block(side * 3.24, 1.48, -0.10, 0.08, 2.96, 0.17, metal);
        glazing(&f, [side * 6.35, 1.61, -0.09], [2.9, 2.7], [3, 2], [0x53626a, metal], lod);
        f.block(side * 6.35, 0.13, -0.12, 2.9, 0.26, 0.24, 0x8b8a86);

        // Half-round metal jackets return into the wall. The grooves follow
        // the curve, including the pair below the fanlight.
        let n = if near { 12 } else { 6 };
        let at = |i: i32, y, r: f64| {
            let theta = std::f64::consts::PI * f64::from(i) / f64::from(n);
            [side * 4.08 - r * theta.cos(), y, r * theta.sin()]
        };
        for i in 0..n {
            let band = |lo, hi, r, c| sheet(&f, [at(i, lo, r), at(i + 1, lo, r), at(i + 1, hi, r), at(i, hi, r)], c);
            band(0., 0.115, 0.82, 0x575655);
            band(0.115, 3.6, 0.82, 0xc9c9c0);
            for y in [1.10, 2.19, 2.90] {
                band(y, y + 0.032, 0.829, 0x84847e);
                if near {
                    band(y + 0.075, y + 0.096, 0.829, 0x93938e);
                }
            }
        }
    }

    f.block(0., 3.766, 1.40, 15.6, 0.332, 3.28, 0xd0cec3);
    f.block(0., 3.818, 3.07, 15.6, 0.274, 0.06, 0x408fba);
    f.block(0., 3.56, 1.34, 15.6, 0.08, 0.19, 0xaaa99f);
    for x in [-5.4, -1.8, 1.8, 5.4] {
        f.block(x, 3.586, 2.34, 0.42, 0.028, 0.51, 0x515253);
        if near {
            f.block(x, 3.568, 2.34, 0.32, 0.012, 0.42, 0xd9d6bf);
        }
    }
    if near {
        for i in -38..=38 {
            let x = 0.20 * f64::from(i);
            sheet(&f, [[x, 3.593, -0.05], [x + 0.016, 3.593, -0.05], [x + 0.016, 3.593, 3.03], [x, 3.593, 3.03]], 0x8f8b82);
        }
        for i in -6..=6 {
            f.face(1.2 * f64::from(i), 3.818, 3.106, 0.016, 0.27, 0x215670);
        }
    }
}
