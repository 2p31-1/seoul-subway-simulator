//! Details on the shallow side of an elevated concourse. Both parts face
//! outwards (+Z). Keep the platform windows, deck and street clearance.

use super::{Batch, Frame, Lod, Vector3, sheet};

/// 25063 and 24780. Two blue arms meet just below the upper windows.
/// The darker edges are treated as returns, not a second pair of struts.
/// Centre the foot on the outer wall at the bottom of the narrow ochre strip.
/// Use only where the short wall omits the V and the eave is 6.48 m above
/// the foot. Spread, section and outward rake are estimates.
pub fn splayed_eave_stay(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    // Section in XZ. The two small folds catch the light at close range.
    let profile: &[(f64, f64, u32)] = match lod {
        Lod::Near => &[
            (-0.07, 0.06, 0x309bb5),
            (0.07, 0.06, 0x1c7891),
            (0.09, 0.04, 0x145674),
            (0.09, -0.06, 0x123e54),
            (-0.09, -0.06, 0x195f79),
            (-0.09, 0.04, 0x63bcd0),
        ],
        Lod::Mid => &[(-0.09, 0.06, 0x309bb5), (0.09, 0.06, 0x145674), (0.09, -0.06, 0x123e54), (-0.09, -0.06, 0x195f79)],
    };
    f.block(0., 0.1, 0.15, 0.56, 0.2, 0.32, 0x1d5265);
    for side in [-1., 1.] {
        // Both cuts are buried inside their seats. The rest of the span is open.
        f.block(side * 3.4, 6.42, 0.49, 0.36, 0.12, 0.24, 0x254d5b);
        let foot = |(x, z, _)| [side * 0.13 + x, 0.16, 0.235 + z];
        let head = |(x, z, _)| [side * 3.4 + x, 6.41, 0.49 + z];
        for (i, &a) in profile.iter().enumerate() {
            let next = profile[(i + 1) % profile.len()];
            sheet(&f, [foot(a), foot(next), head(next), head(a)], a.2);
        }
    }
}

/// 24780. Right end of the ochre surround, with a shallow upper row over
/// blue glazing. The six divisions and the return depths are estimates.
/// Replace the rightmost 10 m of the narrow strip only on a blank side
/// with 2.08 m of clear backing. Anchor at the lower centre of that patch.
/// The uninterrupted wall to the left and the space below stay with the host.
pub fn ochre_window_return(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    f.block(0., 1.04, 0.035, 9.96, 2.04, 0.09, 0xd8a444);
    f.block(0., 1.95, 0.16, 10., 0.26, 0.30, 0xe9b44a);
    f.block(0., 0.10, 0.096, 10., 0.20, 0.16, 0xc58f33);
    f.block(4.83, 1., 0.14, 0.32, 1.70, 0.24, 0xe1aa3f);

    // The opaque metal behind the reflections shows through as mullions.
    f.block(0.15, 0.90, 0.10, 8.72, 1.36, 0.06, 0xa8b8b9);
    for i in 0..6 {
        let x = 0.15 + (f64::from(i) - 2.5) * 1.44;
        f.face(x, 0.78, 0.142, 1.385, 1.04, 0x406c82);
        f.face(x, 1.44, 0.142, 1.385, 0.19, 0x728893);
        if lod == Lod::Near {
            f.face(x, 1.275, 0.153, 1.385, 0.05, 0x2d5367);
            f.face(x - 0.681, 0.755, 0.153, 0.023, 0.99, 0x26485c);
        }
    }
    if lod == Lod::Near {
        // A recessed joint beneath the projecting cap and narrow panel seams.
        f.face(-0.16, 1.786, 0.092, 9.60, 0.066, 0xa07633);
        for i in 0..6 {
            let x = 0.15 + (f64::from(i) - 3.) * 1.44;
            f.face(x, 1.95, 0.322, 0.018, 0.25, 0xc59134);
            f.face(x, 0.10, 0.188, 0.018, 0.19, 0xab7828);
        }
    }
}

#[cfg(test)]
pub(super) const SAMPLES: &[super::Sample] =
    &[("splayed_eave_stay", splayed_eave_stay), ("ochre_window_return", ochre_window_return)];
