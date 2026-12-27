//! Sanggye. Closed arcade along the street, stopping at the open road span
//! on the right (20262, 28764). The platform windows above belong to the
//! existing station. Length is inferred from the six repeated recesses.
use super::{Batch, Frame, Lod, Vector3, glazing, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let tile = 0xb7aaa1;
    let edge = 0x98897e;
    let count = if near { 8 } else { 4 };
    // A flat back set behind an arched reveal. The recesses are blind.
    f.block(0., 1.96, -0.39, 27., 3.92, 0.18, 0x9e928a);
    for i in 0..6 {
        let x = (f64::from(i) - 2.5) * 4.5;
        let arch = |j: i32| {
            let t = 2. * f64::from(j) / f64::from(count) - 1.;
            (x + 1.94 * t, 3.15 - 0.55 * t * t)
        };
        for j in 0..count {
            let (l, yl) = arch(j);
            let (r, yr) = arch(j + 1);
            sheet(&f, [[l, yl, 0.], [r, yr, 0.], [r, 3.92, 0.], [l, 3.92, 0.]], tile);
            sheet(&f, [[l, yl, -0.30], [r, yr, -0.30], [r, yr, 0.], [l, yl, 0.]], 0x635953);
        }
        if near {
            for j in 1..18 {
                f.face(x, f64::from(j) * 0.15, -0.292, 3.88, 0.012, 0x857c74);
            }
        }
    }
    for i in 0..=6 {
        let x = (f64::from(i) - 3.) * 4.5;
        let end = i == 0 || i == 6;
        let w = if end { 0.31 } else { 0.62 };
        let q = if end { x - x.signum() * 0.155 } else { x };
        f.block(q, 1.96, -0.15, w, 3.92, 0.30, tile);
        if near {
            if !end {
                f.face(x, 1.96, 0.009, 0.025, 3.92, edge);
            }
            for j in 1..21 {
                f.face(q, 0.15 * f64::from(j), 0.014, w, 0.012, edge);
            }
        }
    }
    f.block(0., 3.96, -0.135, 27., 0.08, 0.43, 0x5f5751);
    glazing(&f, [0., 4.78, -0.23], [27., 1.56], [24, 2], [0x343434, 0x787267], lod);
    f.block(0., 5.62, -0.15, 27., 0.12, 0.37, 0x605c59);
    f.block(0., 7.02, -0.18, 27., 2.68, 0.36, 0xc9bfb5);
    for i in -2..=2 {
        let x = f64::from(i) * 4.5;
        f.block(x, 4.78, -0.12, 0.145, 1.56, 0.23, 0x867e74);
        // Folded drainpipe clears the projecting sill.
        f.block(x, 6.19, 0.075, 0.084, 4.34, 0.15, 0x796b60);
        f.block(x, 3.90, 0.11, 0.084, 0.24, 0.085, 0x756657);
        f.block(x, 1.89, 0.048, 0.084, 3.78, 0.096, 0x85776a);
    }
    if near {
        for i in 21..26 {
            f.face(0., 0.15 * f64::from(i), 0.014, 27., 0.012, edge);
        }
        for i in -11..=11 {
            f.face(f64::from(i) * 1.125, 7.02, 0.008, 0.018, 2.68, 0x998f86);
        }
        for y in [6.35, 7.02, 7.69] {
            f.face(0., y, 0.014, 27., 0.02, 0x998f86);
        }
    }
}
