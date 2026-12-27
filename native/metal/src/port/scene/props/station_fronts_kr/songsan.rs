//! Songsan from Eoryong (#44725). The two silver louvres are inset
//! behind the cyan ribs. The far end has glazing (#8930). The datum
//! is the bottom of the end screens, estimated 1.3 m below rail.
use super::{Batch, Frame, Lod, Vector3, ribbon, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    for s in [-1., 1.] {
        // Two broad fields of panel work flank each vent bank.
        f.block(s * 6.86, 2.81, -0.21, 4.25, 5.62, 0.42, 0xb7bec1);
        let (a, c, ha, hc) = if s < 0. { (-8.985, -4.735, 6.02, 7.46) } else { (4.735, 8.985, 7.46, 6.02) };
        sheet(&f, [[a, 5.62, 0.], [c, 5.62, 0.], [c, hc, 0.], [a, ha, 0.]], 0xb7bec1);
        ribbon(&f, [s * 5.02, 0.035], [s * 4.53, 8.05], 0.14, 0.57, 0.65, 0x79bfce);
        for y in [1.13, 2.36, 3.59, 4.82, 6.05] {
            f.face(s * 6.79, y, 0.015, 3.81, 0.028, 0x70787b);
        }
        f.block(s * 4.39, 2.29, -0.06, 0.85, 4.58, 0.35, 0x7d929b);
        f.block(s * 3.57, 5.96, -0.2, 1.64, 3.09, 0.36, 0x677176);
        for u in [2.806, 4.327] {
            f.block(s * u, 5.96, 0.045, 0.112, 3.11, 0.171, 0xb9c4c9);
        }
        for y in [4.46, 5.95, 7.45] {
            f.block(s * 3.57, y, 0.061, 1.66, 0.103, 0.19, 0xb4bfc1);
        }
        let slats = if lod == Lod::Near { 24 } else { 12 };
        for i in 0..slats {
            let step = 2.97 / slats as f64;
            f.face(s * 3.57, 4.46 + (i as f64 + 0.5) * step, 0.011, 1.44, step * 0.48, 0xadb6b8);
        }
        if lod == Lod::Near {
            for x in [6.14, 7.54] {
                f.face(s * x, 3.13, 0.026, 0.024, 6.26, 0x868e90);
            }
            for i in 1..=6 {
                f.face(s * (5.02 - 0.074 * i as f64), 1.21 * i as f64, 0.476, 0.56, 0.031, 0x5194a4);
            }
        }
    }
    // A raised central cap, with a folded drip edge along each half of the roof.
    let roof = [
        (-9.55, 6.4),
        (-7.65, 7.),
        (-5.65, 7.55),
        (-3.57, 8.01),
        (-1.26, 8.28),
        (1.26, 8.28),
        (3.57, 8.01),
        (5.65, 7.55),
        (7.65, 7.),
        (9.55, 6.4),
    ];
    for pair in roof.windows(2) {
        let ((a, y), (c, v)) = (pair[0], pair[1]);
        sheet(&f, [[a, y - 0.88, 0.54], [c, v - 0.88, 0.54], [c, v, 0.54], [a, y, 0.54]], 0x89c4d5);
        sheet(&f, [[a, y, 0.54], [c, v, 0.54], [c, v, -0.58], [a, y, -0.58]], 0xb9c6c8);
        sheet(&f, [[a, y - 0.88, -0.58], [c, v - 0.88, -0.58], [c, v - 0.88, 0.54], [a, y - 0.88, 0.54]], 0x567787);
        if lod == Lod::Near {
            f.face(a + 0.024, y - 0.44, 0.551, 0.037, 0.85, 0x618e9b);
        }
    }
    for s in [-1., 1.] {
        ribbon(&f, [0., 8.65], [1.26 * s, 8.38], 0.019 + s * 0.006, 0.36, 1.09, 0x639cab);
        f.block(9.55 * s, 5.96, -0.019, 0.07, 0.92, 1.15, 0x7ab5c0);
    }
    f.block(0., 8.33, 0.051, 2.51, 0.34, 1.14, 0x709fb4);
    // The ladder rises above the left grille and turns back over the eave.
    for x in [-4.22, -3.73] {
        f.block(x, 4.405, 0.75, 0.052, 8.81, 0.053, 0x8f999e);
        f.block(x, 8.79, 0.28, 0.056, 0.059, 0.99, 0xa2aeb0);
        f.block(x, 8.21, -0.2, 0.055, 1.16, 0.053, 0xa2aeb0);
    }
    for y in [0.84, 3.2, 5.95, 7.65] {
        f.block(-4.43, y, 0.44, 0.52, 0.052, 0.65, 0x71797a);
    }
    if lod == Lod::Near {
        for i in 1..=25 {
            f.block(-3.975, 0.33 * i as f64, 0.753, 0.5, 0.03, 0.039, 0xb2bdbe);
        }
    }
}
