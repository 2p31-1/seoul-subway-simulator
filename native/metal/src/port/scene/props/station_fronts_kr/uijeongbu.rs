//! LRT Uijeongbu. City Hall end, seen beside the lift (#43830, #8970).
//! Centre of the concourse soffit, about 6.5 m below rail. The central
//! notch above the window belt receives the existing elevated guideway.
use super::{Batch, Frame, Lod, Vector3, glazing, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    // A dark underside recessed from the stone-coloured skirt. The guard
    // rails run across the open landing in front of the tall glazing.
    f.block(0., 1.06, -0.35, 18.2, 2.12, 0.7, 0xb4b2b0);
    f.block(0., 2.12, 0.17, 18.23, 0.165, 0.94, 0x898b8b);
    f.block(0., 3.3, -0.24, 18.2, 2.36, 0.16, 0x444e57);
    glazing(&f, [0., 3.3, -0.146], [18.2, 2.33], [14, 1], [0x435c68, 0xb4c2c8], lod);
    f.block(0., 4.46, -0.02, 18.21, 0.16, 0.51, 0x646f76);
    for i in -6..=6 {
        f.block(i as f64 * 1.49, 2.76, 0.55, 0.063, 1.16, 0.064, 0xbfc6c7);
    }
    for y in [2.47, 2.73, 2.99, 3.29] {
        f.block(0., y, 0.557, 18.06, 0.047, 0.052, 0xd7d7d2);
    }
    // Recessed panel ends below the blue return of the roof. No duplicate
    // bridge, stair, lift or guideway in this part.
    for s in [-1., 1.] {
        let x = s * 6.79;
        f.block(x, 7.61, -0.17, 4.46, 6.2, 0.34, 0xbec5ca);
        let (a, c, ha, hc) = if s < 0. { (-9.02, -4.56, 11.25, 12.43) } else { (4.56, 9.02, 12.43, 11.25) };
        sheet(&f, [[a, 10.71, 0.], [c, 10.71, 0.], [c, hc, 0.], [a, ha, 0.]], 0xbec5ca);
        f.block(4.51 * s, 8.64, 0.155, 0.54, 8.29, 0.66, 0x79b8cc);
        f.block(4.51 * s, 10.08, -0.42, 1.14, 5.25, 0.55, 0xa9b2b7);
        f.block(x, 4.69, 0.2, 4.37, 0.14, 0.75, 0x7894a3);
        for y in [5.85, 7.1, 8.35, 9.6, 10.85] {
            f.face(x, y, 0.012, 4.46, 0.033, 0x838f95);
        }
        if lod == Lod::Near {
            for u in [5.66, 7.91] {
                f.face(u * s, 8.02, 0.024, 0.028, 6.76, 0x8c979d);
            }
            for y in [5.56, 6.76, 7.96, 9.16, 10.36, 11.56] {
                f.face(4.51 * s, y, 0.492, 0.54, 0.032, 0x577f8d);
            }
        }
    }
    let lip =
        [(-9.7, 11.57), (-7.25, 12.38), (-4.46, 13.03), (-2., 13.36), (2., 13.36), (4.46, 13.03), (7.25, 12.38), (9.7, 11.57)];
    for pair in lip.windows(2) {
        let ((a, y), (c, v)) = (pair[0], pair[1]);
        sheet(&f, [[a, y - 0.83, 0.59], [c, v - 0.83, 0.59], [c, v, 0.59], [a, y, 0.59]], 0x81bcd6);
        sheet(&f, [[a, y, 0.59], [c, v, 0.59], [c, v, -0.68], [a, y, -0.68]], 0xa1b7c3);
        sheet(&f, [[a, y - 0.83, -0.68], [c, v - 0.83, -0.68], [c, v - 0.83, 0.59], [a, y - 0.83, 0.59]], 0x5e8798);
    }
    f.block(0., 13.42, -0.05, 2.2, 0.44, 1.2, 0x86b7c8);
    if lod == Lod::Near {
        for i in -5..=5 {
            f.face(i as f64 * 1.6, 1., 0.012, 0.026, 2., 0x8a8988);
        }
        f.face(0., 1.32, 0.022, 18.2, 0.026, 0x807e7d);
        for i in -4..=4 {
            f.block(i as f64 * 2., 0.24, -0.75, 0.11, 0.16, 0.85, 0x636366);
        }
    }
}
