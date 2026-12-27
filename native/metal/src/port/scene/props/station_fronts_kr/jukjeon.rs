//! Jukjeon. Bay 1 under the viaduct (28608, 2018-11-27).
//! Recessed double sliding doors, blue-green spandrel glass and deep
//! champagne-coloured soffit. Left glazing continues to the side of frame.
use super::{Batch, Frame, Lod, Vector3, glazing, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let frame = 0xb3b6b5;
    // Setback between the stone reveals. Two groups of doors stand open.
    f.block(0., 2.54, -0.32, 6.08, 0.16, 0.84, 0xc1c4c0);
    glazing(&f, [0., 2.315, -0.59], [5.92, 0.29], [6, 1], [0x506464, frame], lod);
    for x in [-2.54, -0.45, 0.45, 2.54] {
        let glass = if x < 0. { 0x445958 } else { 0x55706d };
        glazing(&f, [x, 1.085, -0.63], [0.84, 2.17], [1, 1], [glass, frame], lod);
        f.block(x, 0.092, -0.59, 0.84, 0.15, 0.09, 0x858e8d);
        f.face(x, 1.06, -0.59, 0.83, 0.055, 0xc1d5ce);
    }
    for x in [-3.025, 3.025] {
        f.block(x, 1.23, -0.32, 0.13, 2.46, 0.84, frame);
    }
    // The retail bay is wider on the left. Blank opaque returns either
    // side of the portal keep the door jambs distinct from the glazing.
    f.block(-3.64, 1.31, -0.06, 1.10, 2.62, 0.12, 0x393c48);
    glazing(&f, [-5.695, 1.35, -0.042], [3.01, 2.54], [3, 2], [0x5b6969, 0x313738], lod);
    f.block(-5.695, 0.04, -0.066, 3.01, 0.08, 0.132, 0x797d7d);
    glazing(&f, [5.145, 1.37, -0.042], [4.11, 2.50], [4, 2], [0x677b7c, 0x404846], lod);
    f.block(5.145, 0.06, -0.066, 4.11, 0.12, 0.132, 0x737675);
    f.block(0., 3.18, -0.093, 14.4, 1.12, 0.186, 0x243337);
    for i in 0..12 {
        let x = (i as f64 - 5.5) * 1.2;
        let tint = [0x375259, 0x425e65, 0x466469, 0x354f57][i % 4];
        f.face(x, 3.18, 0.013, 1.181, 1.09, tint);
        if near {
            f.face(x, 3.666, 0.019, 1.181, 0.074, 0x536c70);
        }
    }
    f.block(0., 4.44, -0.11, 14.4, 1.4, 0.22, 0xe3dbd4);
    // Two brackets below the pale wall are left for the station board.
    for x in [-2.25, 2.25] {
        f.block(x, 3.96, 0.075, 0.105, 0.44, 0.15, 0x434042);
    }
    f.block(0., 5.30, 1.935, 14.4, 0.32, 4.33, 0xc3b79f);
    f.block(0., 5.04, 0.32, 14.4, 0.20, 0.64, 0xbab4a9);
    for x in [-5.4, -1.8, 1.8, 5.4] {
        f.block(x, 5.124, 2.32, 0.22, 0.032, 0.22, 0x716c63);
        f.block(x, 5.098, 2.32, 0.16, 0.02, 0.16, 0xf0e2c5);
    }
    if near {
        for i in -5..=5 {
            f.face(1.2 * f64::from(i), 4.34, 0.007, 0.018, 1.2, 0xa49c98);
        }
        for i in -23..=23 {
            let x = 0.30 * f64::from(i);
            sheet(&f, [[x, 5.133, 0.63], [x + 0.014, 5.133, 0.63], [x + 0.014, 5.133, 4.09], [x, 5.133, 4.09]], 0x877d6d);
        }
        for i in -2..=2 {
            f.block(5.92 * f64::from(i) / 6., 2.315, -0.54, 0.043, 0.29, 0.062, 0x8f9995);
        }
    }
}
