//! Eocheon. Entrance 1 seen across the square (19041, 2020-10-02).
//! The high central stone panel breaks the rhythm of the arched openings.
//! Match the 6.5 m lower arcade pitch and leave the covered walk separate.
use super::{Batch, Frame, Lod, Vector3, glazing, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let stone = 0xd0c9c3;
    let metal = 0x647476;
    // Stop below the existing upper row of dark windows.
    f.block(0., 5.46, -0.22, 19.5, 3.48, 0.44, stone);
    for x in [-9.59, -3.25, 3.25, 9.59] {
        f.block(x, 3.59, -0.07, 0.34, 7.18, 0.54, 0xd9d4cd);
        if near {
            f.block(x, 3.6, 0.23, 0.083, 7.2, 0.06, 0x9d948b);
            for y in [0.48, 2.26, 4.04, 5.82] {
                f.block(x, y, 0.27, 0.15, 0.064, 0.035, 0xbab6b0);
            }
        }
    }
    for x in [-6.50, 6.50] {
        f.block(x, 0.24, -0.19, 5.68, 0.48, 0.38, stone);
        glazing(&f, [x, 1.55, -0.14], [5.68, 2.14], [5, 2], [0x275a60, metal], lod);
        // The upper lights are cut to the arch, with a shallow stone return.
        let arc = |j: i32| {
            let t = (f64::from(j) - 5.) / 5.;
            (x + 2.84 * t, 3.34 - 0.72 * t * t)
        };
        for i in 0..10 {
            let (l, a) = arc(i);
            let (r, c) = arc(i + 1);
            sheet(&f, [[l, 2.58, -0.15], [r, 2.58, -0.15], [r, c, -0.15], [l, a, -0.15]], 0x20464c);
            sheet(&f, [[l, a, 0.], [r, c, 0.], [r, 3.72, 0.], [l, 3.72, 0.]], stone);
            sheet(&f, [[l, a, -0.15], [r, c, -0.15], [r, c, 0.], [l, a, 0.]], 0x69635c);
            if i > 0 && i % 2 == 0 {
                f.face(l, (a + 2.62) * 0.5, -0.12, 0.05, a - 2.62, metal);
            }
        }
        for s in [-1., 1.] {
            let w = if x * s > 0. { 0.08 } else { 0.24 };
            f.block(x + s * (2.84 + w / 2.), 1.86, -0.19, w, 3.72, 0.38, stone);
        }
        f.block(x, 2.61, -0.112, 5.68, 0.059, 0.076, metal);
    }
    // The narrow bronze canopy has a dark fascia, thin pale upper edge
    // and a recessed row of doors between fixed turquoise panels.
    for s in [-1., 1.] {
        glazing(&f, [s * 2.42, 1.67, -0.11], [1.32, 3.34], [2, 3], [0x295e64, metal], lod);
        f.block(s * 1.74, 1.67, -0.34, 0.12, 3.34, 0.70, 0x5b534a);
        f.block(s * 2.96, 1.67, 2.29, 0.14, 3.34, 0.15, 0x513d36);
    }
    glazing(&f, [0., 2.81, -0.53], [3.36, 1.06], [4, 1], [0x2b3a3c, metal], lod);
    f.block(0., 2.25, -0.47, 3.36, 0.08, 0.15, 0x756b60);
    f.block(0., 3.53, 0.945, 6.16, 0.38, 3.29, 0x41332d);
    f.block(0., 3.55, 2.63, 6.54, 0.28, 0.08, 0x332927);
    f.block(0., 3.707, 1.38, 6.54, 0.034, 2.62, 0x746359);
    if near {
        for i in -7..=7 {
            f.face(f64::from(i) * 1.30, 5.46, 0.009, 0.017, 3.46, 0xa49c93);
        }
        for i in 0..6 {
            f.face(0., 3.78 + f64::from(i) * 0.57, 0.014, 19.4, 0.018, 0xaea69f);
        }
        for x in [-2.35, -1.2, 0., 1.2, 2.35] {
            f.block(x, 3.323, 1.19, 0.13, 0.034, 2.80, 0x2d2623);
        }
    }
}
