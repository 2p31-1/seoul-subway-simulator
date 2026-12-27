//! Hogupo. The broad square-clad return over the entrance has a ribbed
//! underside (32237). Dark two-storey glazing and slanting glazed seams
//! join the metal skin (38984, 25055). Stop short of the lift at x = 16 m.
use super::{Batch, Frame, Lod, Vector3, glazing, ribbon, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let metal = 0x92a19f;
    let panel = 0xbfbdb7;
    // On both flanks the horizontal siding is split by narrow panes raked
    // in the same direction, not mirrored about the opening.
    for side in [-1., 1.] {
        let x = side * 8.10;
        glazing(&f, [x, 2.40, -0.16], [8.40, 4.80], [6, 3], [0x23504f, metal], lod);
        for dx in [-2.1, 2.1] {
            f.block(x + dx, 2.4, -0.088, 0.12, 4.8, 0.176, 0x546463);
        }
        f.block(x, 5.99, -0.16, 8.4, 2.38, 0.32, 0x99958d);
        for i in 0..10 {
            let y = 4.919 + 0.238 * f64::from(i);
            if near {
                f.block(x, y, 0.022, 8.4, 0.196, 0.044, 0xb0aea6);
            } else {
                f.face(x, y, 0.012, 8.4, 0.196, 0xb0aea6);
            }
        }
        for dx in [-2.6, 0.2, 3.0] {
            let a = x + dx;
            ribbon(&f, [a, 4.8], [a - 0.74, 7.18], 0.059, 0.31, 0.05, 0x395e60);
            if near {
                for edge in [-0.173, 0.173] {
                    ribbon(&f, [a + edge, 4.8], [a + edge - 0.74, 7.18], 0.065, 0.038, 0.056, metal);
                }
            }
        }
        // Narrow glazed returns beside the dark recessed entrance.
        let u = side * 3.90;
        sheet(&f, [[u, 0., -2.9], [u, 0., -0.15], [u, 3.80, -0.15], [u, 3.80, -2.9]], 0x28413f);
        for z in [-2.86, -1.49, -0.18] {
            f.block(u, 1.9, z, 0.12, 3.8, 0.11, 0x516363);
        }
    }
    // In plan the hood is deeper than the projecting portion outside.
    f.block(0., 5.49, 0.57, 7.8, 3.38, 1.46, panel);
    f.block(0., 3.90, -1.53, 7.8, 0.20, 2.74, 0x888780);
    for i in -2..=2 {
        f.face(1.30 * f64::from(i), 5.49, 1.307, 0.025, 3.38, 0x8c8983);
    }
    for y in [4.28, 5.73] {
        f.face(0., y, 1.314, 7.8, 0.021, 0x96948f);
    }
    for x in [-2.63, 0., 2.63] {
        f.block(x, 3.782, 0.32, 0.18, 0.036, 0.21, 0x4d4f4c);
    }
    if near {
        for i in -19..=19 {
            let x = 0.20 * f64::from(i);
            sheet(&f, [[x, 3.791, -2.89], [x + 0.034, 3.791, -2.89], [x + 0.034, 3.791, 1.28], [x, 3.791, 1.28]], 0x5c5b57);
        }
    }
}
