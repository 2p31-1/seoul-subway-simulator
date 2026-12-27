//! Dong-o, view from the bridge over the stream (#46009 and #46010).
//! From the low left return to a splice in both window bands on the right.
//! The soffit at the bottom of the ticket hall is the height datum.
use super::{Batch, Frame, Lod, Vector3, glazing, ribbon};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    // The narrow terrace extends beyond the glazed part. Two setback
    // courses above a projecting joint lead to the low parapet.
    f.block(0., 3.19, -0.18, 24., 6.38, 0.36, 0xc6cbcf);
    f.block(-9.65, 1.08, 0.061, 4.7, 0.16, 0.17, 0x86959b);
    f.block(-9.65, 6.48, -0.22, 4.7, 0.2, 0.61, 0x99a2a3);
    f.block(-9.65, 6.8, -0.33, 4.7, 0.076, 0.074, 0xaab0b0);
    for x in [-11.94, -9.65, -7.36] {
        f.block(x, 6.66, -0.33, 0.07, 0.33, 0.07, 0x959ea2);
    }
    // Full-height inset in a deep yellow frame. The left blank field
    // remains visible below the diagonal. The right edge continues.
    f.block(2.35, 1.54, 0.18, 19.3, 0.39, 0.39, 0xe5a328);
    f.block(2.35, 4.78, 0.18, 19.3, 0.39, 0.39, 0xefae32);
    f.block(-7.105, 3.16, 0.18, 0.39, 2.85, 0.39, 0xe7a126);
    glazing(&f, [5.36, 3.05, 0.031], [13.28, 1.94], [9, 1], [0x203c49, 0xadb9bd], lod);
    f.block(5.36, 4.27, 0.045, 13.28, 0.5, 0.106, 0x515958);
    f.block(5.36, 2.06, 0.09, 13.28, 0.084, 0.21, 0x9ca9ac);
    f.face(5.36, 2.54, 0.047, 13.28, 0.066, 0xb2bcbf);
    // A taller, tighter rhythm above the unlettered belt. The V meets
    // the top rail of the reveal and runs under the projecting eave.
    f.block(2.35, 7.91, -0.19, 19.3, 3.06, 0.29, 0x283b49);
    glazing(&f, [2.35, 7.91, -0.029], [19.3, 3.06], [15, 1], [0x31556a, 0xb3c3c8], lod);
    f.face(2.35, 6.86, 0.003, 19.3, 0.072, 0xbfcbce);
    f.block(2.35, 6.4, 0.016, 19.3, 0.104, 0.15, 0xe1e2db);
    f.block(2.09, 9.59, 0.032, 19.82, 0.54, 1.19, 0x76aec2);
    f.block(2.09, 9.28, 0.173, 19.82, 0.105, 0.79, 0x435d69);
    for s in [-1., 1.] {
        ribbon(&f, [-4.42, 4.94], [-4.42 + s * 2.67, 9.32], 0.288 + s * 0.005, 0.185, 0.16, 0x3d9fc4);
    }
    if lod == Lod::Near {
        for i in 1..=6 {
            f.face(5.36, 4.02 + i as f64 * 0.07, 0.111, 13.28, 0.034, 0x929690);
        }
        for i in 0..9 {
            f.face(-1.28 + i as f64 * (13.28 / 9.), 4.27, 0.122, 0.068, 0.5, 0xb3bcbc);
        }
        for y in [2.18, 2.71, 3.24, 3.77, 4.3] {
            f.face(-4.095, y, 0.009, 5.63, 0.026, 0x919a9e);
        }
        for i in 1..14 {
            let x = -12. + i as f64 * 1.72;
            f.face(x, 5.69, 0.011, 0.023, 1.42, 0x909a9e);
            f.face(x, 0.66, 0.011, 0.023, 1.32, 0x8a969c);
        }
        for y in [5.42, 5.91] {
            f.face(0., y, 0.021, 24., 0.026, 0x9ba3a5);
        }
        for i in 0..11 {
            f.face(-7.7 + i as f64 * 1.81, 9.59, 0.639, 0.037, 0.54, 0x52889d);
            f.face(-7.14 + i as f64 * 1.81, 4.78, 0.389, 0.026, 0.39, 0xbc7920);
            f.face(-7.14 + i as f64 * 1.81, 1.54, 0.389, 0.026, 0.39, 0xb47219);
        }
        // Narrow bottom vents break the uniform upper curtain wall.
        for x in [6.24, 7.525] {
            f.face(x, 6.65, 0.001, 1.18, 0.19, 0x1c2c34);
        }
    }
}
