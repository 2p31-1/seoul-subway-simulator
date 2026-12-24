//! The original cabinets, coin slots and displays remain in dangsan::vending.
//! +Z faces the aisle, +X is across the display and Y starts at the platform.
use super::super::{Batch, Frame, Lod, Mat, Vector3, add_detail, js, v3};

/// Resolve both cabinets against the parent batch before add_detail creates
/// fresh children. This also handles a reversed layout or a curved platform.
pub(crate) fn at_vending(b: &Batch, d: f64, machine: f64, side: f64, floor: f64, inner: bool) {
    let centre = b.coord(d, machine, floor);
    let dir = b.course.dir;
    let pose = |at: f64| {
        let p = b.coord(at, machine, floor);
        let front = *b.coord(at, machine - side, floor).sub(p);
        (p, js::atan2(front.x, front.z))
    };
    let coffee = pose(d);
    let other = (!inner).then(|| pose(d + dir * 1.10));
    add_detail(b, centre, "Dangsan vending", |detail, lod| {
        let coffee_frame = Frame::new(detail, coffee.0, coffee.1);
        if let Some((p, yaw)) = other {
            // Just 65 mm between the facing sides. Fit the exposed ends only.
            let end = *p.clone().sub(centre);
            let out = (end.x * coffee_frame.cos - end.z * coffee_frame.sin).signum();
            shell(&coffee_frame, lod, false, -out);
            shell(&Frame::new(detail, p, yaw), lod, true, out);
        } else {
            shell(&coffee_frame, lod, false, 0.);
        }
    });
}

// The photograph of the Line 2 inner platform shows an ochre side with a
// dark inset and red return. Replace the printed cup with two plain fields.
// Outer platform, https://youtu.be/cK9ZuZJxzAg?t=228. Cabinet sizes from
// dangsan.rs. Trim widths, rear panel, cable route and vents are estimates.
pub(super) fn shell(f: &Frame<'_>, lod: Lod, cold: bool, exposed: f64) -> Vector3 {
    let (half, depth, top, paint, inset, edge) = if cold {
        (0.675, 0.3995, 1.91, 0x297459, 0x1b483f, 0x99b299)
    } else {
        (0.36, 0.400, 1.90, 0xc38c3d, 0x423d42, 0x963d34)
    };
    for sign in [-1., 1.] {
        if exposed != 0. && sign != exposed {
            continue;
        }
        let g = Frame::new(f.batch, f.at(sign * half, 0., 0.), f.yaw + sign * js::PI / 2.);
        g.face(0., top * 0.5, 0.003, 0.786, top - 0.064, paint);
        g.face(-sign * 0.34, 0.95, 0.006, 0.089, top - 0.056, edge);
        g.face(sign * 0.043, 1.269, 0.006, 0.662, if cold { 0.23 } else { 0.41 }, inset);
        g.face(0., 0.051, 0.009, 0.798, 0.081, 0x333635);
        if lod == Lod::Near {
            // Folded steel edging, door seam and traces of a service label.
            g.block(0., top - 0.018, 0.004, 0.80, 0.034, 0.010, 0xbfbeb0);
            for x in [0.388, -0.388] {
                g.block(x, top * 0.5, 0.007, 0.015, top - 0.04, 0.009, 0x77736a);
            }
            g.face(-sign * 0.288, 0.98, 0.008, 0.009, 1.75, 0x493d35);
            g.face(sign * 0.043, 1.025, 0.007, 0.662, 0.018, 0xe1d9bc);
            g.face(sign * 0.246, 0.342, 0.007, 0.136, 0.082, 0xe2decd);
            for j in 0..3 {
                g.face(sign * 0.246, 0.32 + 0.018 * j as f64, 0.01, 0.093, 0.005, 0x64615a);
            }
            for x in [-0.309, 0.309] {
                g.block(x, 0.026, 0.011, 0.096, 0.052, 0.018, 0x242628);
            }
        }
    }
    // Rear plane. A wider refrigerated cabinet has a larger cooling grille.
    let r = Frame::new(f.batch, f.at(0., 0., -depth), f.yaw + js::PI);
    let width = 2. * half - 0.044;
    r.face(0., 0.95, 0.003, width, top - 0.064, if cold { 0x46605a } else { 0x84786b });
    r.face(0., 0.229, 0.006, width - 0.05, 0.356, 0x383b39);
    r.face(0., 0.048, 0.008, width + 0.028, 0.083, 0x282829);
    if lod == Lod::Near {
        r.face(0., 0.229, 0.009, width - 0.064, 0.336, 0x666a66);
        let slats = if cold { 9 } else { 4 };
        for i in 0..slats {
            let y = 0.36 - i as f64 * 0.028;
            r.face(0., y, 0.011, width * 0.71, 0.015, 0x282d2b);
            r.face(0., y + 0.009, 0.011, width * 0.72, 0.004, 0xadb0a7);
        }
        for x in [-1., 1.] {
            r.block(x * (half - 0.034), 0.966, 0.006, 0.026, 1.79, 0.013, 0x545953);
            for y in [0.135, 0.42, 1.74] {
                r.face(x * (half - 0.034), y, 0.015, 0.009, 0.009, 0xb1b5aa);
            }
        }
        let x = -width * 0.21;
        r.face(x, 1.55, 0.007, 0.182, 0.112, 0xe2ded4);
        r.face(x, 1.582, 0.010, 0.165, 0.021, 0xb55c3e);
        for y in [1.52, 1.54] {
            r.face(x, y, 0.010, 0.142, 0.006, 0x5f635d);
        }
        // Short strain relief and a slack loop, confined to the back of the
        // machine. The wall connection itself is hidden in the photographs.
        let x = width * 0.25;
        r.block(x, 0.121, 0.024, 0.041, 0.045, 0.031, 0x282a29);
        let cord = [
            r.at(x, 0.121, 0.036),
            r.at(x, 0.091, 0.075),
            r.at(x - 0.022, 0.019, 0.098),
            r.at(x - 0.101, 0.009, 0.122),
            r.at(-0.055, 0.009, 0.104),
            r.at(-0.106, 0.011, 0.015),
        ];
        for pair in cord.windows(2) {
            f.batch.rod(Mat::BASE, pair[0], pair[1], 0.006, 0x222425, 0.);
        }
    }
    v3(2. * half + 0.044, top + 0.01, 0.950)
}
