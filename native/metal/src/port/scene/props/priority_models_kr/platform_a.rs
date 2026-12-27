use super::{Batch, Frame, Lod, Mat, Vector3, sheet};

/// Photo 520: lit rectangular diffuser inside a stepped silver rim on a lower
/// ceiling panel. For a single clear spot beside the raised centre
/// lights. Dimensions and colours are estimates. Spacing is unknown.
/// Place p at the centre of the lowest lip, 44 mm below a flat soffit. +X
/// spans the panel across the platform, +Z follows it and the lens faces down.
pub fn soffit_panel_light(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let corners = |inset: f64, y: f64| {
        let x = 0.310 - inset;
        let z = 0.155 - inset;
        [[-x, y, -z], [x, y, -z], [x, y, z], [-x, y, z]]
    };

    // The ceiling closes the back. Four mitred strips per fold leave the
    // aperture clear and share their last edge with the next fold.
    let mut edge = corners(0.016, 0.044);
    let mut fold = |inset, y, colour| {
        let next = corners(inset, y);
        for i in 0..4 {
            let j = (i + 1) % 4;
            sheet(&f, [edge[i], edge[j], next[j], next[i]], colour);
        }
        edge = next;
    };
    if lod == Lod::Near {
        fold(0.016, 0.033, 0x494b52);
        fold(0., 0.033, 0x85858b);
        fold(0., 0.015, 0x96969e);
        fold(0.010, 0., 0xd5d6dd);
        fold(0.024, 0., 0xbdbec7);
        fold(0.030, 0.007, 0x747581);
    } else {
        fold(0., 0.033, 0x585860);
        fold(0., 0., 0xa6a7ae);
        fold(0.024, 0., 0xc2c3cc);
    }
    fold(0.038, 0.010, 0x898a96);

    let [back_left, back_right, front_right, front_left] = edge.map(|[x, y, z]| f.at(x, y, z));
    b.quad(Mat::LIGHT, back_left, back_right, front_right, front_left, 0xfafcfc, 1.);
}

/// Photo 29369: a low channel on thin vertical hangers with breaks in the
/// luminous underside. The small round pendants are separate fixtures.
/// p is midway between the two upper hanger ends. +Z follows the channel.
/// Allow a clear span below the roof beams. The drop, lengths, finish and
/// hanger spacing are estimates. Roof fasteners are obscured.
pub fn suspended_strip_light(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    const HALF: f64 = 1.30;
    const LIP: f64 = 0.064;
    const BOTTOM: f64 = -1.06;

    let f = Frame::new(b, p, yaw);
    for z in [-1., 1.] {
        // Allow the ends to enter the channel by 10 mm.
        f.block(0., -0.505, z, 0.018, 1.01, 0.018, 0x797d80);
    }

    let rim = |w: f64, y: f64| [[-w, y, -HALF], [w, y, -HALF], [w, y, HALF], [-w, y, HALF]];
    let top = rim(0.086, -1.);
    sheet(&f, [top[3], top[2], top[1], top[0]], 0x85898c);
    let mut edge = top;
    let mut fold = |w, y, colour| {
        let next = rim(w, y);
        for i in 0..4 {
            let j = (i + 1) % 4;
            sheet(&f, [edge[i], edge[j], next[j], next[i]], colour);
        }
        edge = next;
    };
    if lod == Lod::Near {
        fold(0.086, -1.041, 0xabadb1);
    }
    fold(LIP, BOTTOM, 0xd2d4d7);

    // End margins and the centre joint occupy the gaps between lenses.
    let strip = |from, to, material, colour: u32| {
        let left = |z| f.at(-LIP, BOTTOM, z);
        let right = |z| f.at(LIP, BOTTOM, z);
        b.quad(material, left(from), right(from), right(to), left(to), colour, 1.);
    };
    for (start, end) in [(-HALF, -1.24), (-0.06, 0.06), (1.24, HALF)] {
        strip(start, end, Mat::BASE, 0x989ca0);
    }
    for (start, end) in [(-1.24, -0.06), (0.06, 1.24)] {
        strip(start, end, Mat::LIGHT, 0xf9fbff);
    }
}

#[cfg(test)]
pub(super) const SAMPLES: &[super::Sample] =
    &[("soffit_panel_light", soffit_panel_light), ("suspended_strip_light", suspended_strip_light)];
