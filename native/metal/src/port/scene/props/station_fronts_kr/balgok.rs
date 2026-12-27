//! Balgok, Hoeryong end (26457). Origin on the centreline at the bottoms
//! of the two sills, about 1.3 m below rail. Keep the track opening clear.
use super::{Batch, Frame, Lod, Vector3, glazing, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    // Four lights in each end, with a shallow second row below the transom.
    for s in [-1., 1.] {
        let x = s * 6.52;
        f.block(x, 1.47, -0.16, 4.76, 2.94, 0.32, 0xc5c8c7);
        f.block(x, 4.2, -0.23, 4.76, 2.52, 0.18, 0x203546);
        glazing(&f, [x, 4.2, -0.13], [4.76, 2.52], [4, 1], [0x243f52, 0xc7c7bf], lod);
        f.block(x, 3.45, -0.051, 4.76, 0.095, 0.19, 0xe0dfd3);
        f.block(x, 2.95, -0.036, 4.83, 0.12, 0.38, 0x9eabb1);
        for edge in [4.15, 8.86] {
            f.block(s * edge, 4.2, -0.075, 0.105, 2.4, 0.22, 0xc6c9c7);
        }
        // Header slopes down to the outer corner.
        let (a, c, ha, hc) = if s < 0. { (-8.9, -4.14, 6.03, 7.41) } else { (4.14, 8.9, 7.41, 6.03) };
        sheet(&f, [[a, 5.46, 0.], [c, 5.46, 0.], [c, hc, 0.], [a, ha, 0.]], 0xcac9c2);
        f.block(x, 5.46, -0.03, 4.76, 0.12, 0.34, 0xe6e4d8);
        if lod == Lod::Near {
            for i in 1..4 {
                let u = i as f64 / 4.;
                let h = ha + (hc - ha) * u - 5.52;
                f.face(a + (c - a) * u, 5.52 + h * 0.5, 0.008, 0.025, h, 0x858986);
                f.face(a + (c - a) * u, 1.43, 0.009, 0.022, 2.86, 0x8b9191);
            }
            f.face(x, 1.42, 0.018, 4.76, 0.025, 0xa2a5a7);
        }
    }
    // The folded blue cap steps forward and drops in the middle of the arch.
    let roof = [
        (-9.6, 6.4),
        (-7.6, 7.1),
        (-5.5, 7.69),
        (-3.55, 8.06),
        (-1.12, 8.28),
        (1.12, 8.28),
        (3.55, 8.06),
        (5.5, 7.69),
        (7.6, 7.1),
        (9.6, 6.4),
    ];
    for (i, pair) in roof.windows(2).enumerate() {
        let ((x, y), (u, v)) = (pair[0], pair[1]);
        let (depth, drop, color) = if i == 4 { (0.79, 1.1, 0x8db9ce) } else { (0.54, 0.81, 0xa5cbd7) };
        sheet(&f, [[x, y - drop, depth], [u, v - drop, depth], [u, v, depth], [x, y, depth]], color);
        sheet(&f, [[x, y, depth], [u, v, depth], [u, v, -0.44], [x, y, -0.44]], 0xbac9ce);
        sheet(&f, [[x, y - drop, -0.44], [u, v - drop, -0.44], [u, v - drop, depth], [x, y - drop, depth]], 0x60869b);
        if lod == Lod::Near {
            f.face(x + 0.024, y - drop * 0.5, depth + 0.009, 0.035, drop - 0.04, 0x7298a7);
        }
    }
    for s in [-1., 1.] {
        f.block(1.12 * s, 7.73, 0.645, 0.064, 1.13, 0.35, 0x80a8b6);
        f.block(9.6 * s, 5.995, 0.05, 0.055, 0.84, 1.03, 0x89adbd);
    }
}
