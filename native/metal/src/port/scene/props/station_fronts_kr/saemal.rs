//! U119 (44754, 44740). Platform end seen from the guideway. The raised
//! cap, ribbed covers, grille and inspection ladder break up the standard
//! blue arch. Datum is the guideway centre at the end of the shed.
use super::{Batch, Frame, Lod, Vector3, ribbon, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let blue = 0x6fb3cf;
    let light = 0xa3cfdf;
    let crown = |x: f64| 7.03 - 2.05 * (x / 8.).powi(2);
    // The shallow second hump sits on the rooflight, outside the soffit.
    for i in 0..6 {
        let x = -1.18 + 2.36 * i as f64 / 6.;
        let u = x + 2.36 / 6.;
        let high = |q: f64| 7.58 - 0.21 * (q / 1.18).powi(2);
        sheet(&f, [[x, 6.94, 0.16], [u, 6.94, 0.16], [u, high(u), 0.16], [x, high(x), 0.16]], 0x72b1cc);
        sheet(&f, [[x, high(x), 0.16], [u, high(u), 0.16], [u, high(u), -0.68], [x, high(x), -0.68]], 0x879ca5);
        ribbon(&f, [x, high(x)], [u, high(u)], 0.167, 0.048, 0.074, light);
    }
    // Preserve the open running envelope. The vertical fins stop well
    // outside the train paths, and the lower end of each is recessed.
    for s in [-1., 1.] {
        for i in 0..7 {
            let x = 8. * i as f64 / 7.;
            let u = x + 8. / 7.;
            let (y, v) = (crown(x), crown(u));
            ribbon(&f, [s * x, y - 0.24], [s * u, v - 0.24], 0., 0.69, 0.28, blue);
            if lod == Lod::Near {
                ribbon(&f, [s * u, v - 0.58], [s * u, v + 0.08], 0.152, 0.023, 0.038, 0x487d94);
            }
        }
        f.block(s * 4.38, 3.21, 0.046, 0.31, 6.42, 0.62, blue);
        f.block(s * 5.93, 2.15, -0.13, 2.79, 4.3, 0.26, 0xbdc3c6);
        let x = 4.535;
        let u = 7.325;
        sheet(&f, [[s * x, 4.3, 0.], [s * u, 4.3, 0.], [s * u, crown(u) - 0.37, 0.], [s * x, crown(x) - 0.37, 0.]], 0xb5bdc1);
        f.block(s * 3.66, 4.68, -0.09, 1.10, 3.44, 0.35, 0xb3b7b8);
        f.block(s * 3.66, 1.5, -0.54, 1.1, 3., 0.21, 0x3a4145);
        f.block(s * 3.66, 1.05, -0.39, 0.87, 1.82, 0.12, 0x465565);
        for i in 0..3 {
            f.face(s * 5.93, 1.22 + 1.27 * i as f64, 0.011, 2.78, 0.031, 0x717d86);
        }
        if lod == Lod::Near {
            for i in 0..7 {
                f.face(s * 3.66, 3.12 + 0.46 * i as f64, 0.10, 1.1, 0.027, 0x848b8f);
            }
            f.face(s * 4.38, 3.21, 0.37, 0.069, 6.4, light);
        }
    }
    // Ladder on the left and a recessed utility panel on the right.
    f.block(3.66, 2.62, -0.397, 1.04, 0.65, 0.13, 0xad945c);
    for x in [-4.15, -3.57] {
        f.block(x, 3.64, 0.429, 0.049, 7.28, 0.062, 0xc4c7bf);
        for y in [0.55, 3.79, 6.45] {
            f.block(x, y, 0.03, 0.047, 0.05, 0.84, 0x9ca3a4);
        }
    }
    let n = if lod == Lod::Near { 23 } else { 10 };
    for i in 0..n {
        f.block(-3.86, 0.31 + i as f64 * 6.78 / n as f64, 0.43, 0.58, 0.037, 0.037, 0xa0a9a9);
    }
}
