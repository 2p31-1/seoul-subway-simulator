use super::{BLACK, METAL, Mesh, SIDES, STEEL, TRIM, Vec3, tube, v};

pub(super) fn gangway(m: &mut Mesh, code: &str, cab: bool) {
    for end in SIDES {
        if cab && end < 0. {
            continue;
        }
        m.box_at(v(0., 2.231, end * 9.723), v(3.1, 2.424, 0.1), 0x848b8e);
        m.box_at(v(0., 2.217, end * 9.774), v(1.43, 2.16, 0.01), BLACK);
        m.box_at(v(0., 1.056, end * 9.873), v(1.75, 0.066, 0.22), STEEL);
        bellows(m, end);

        for side in SIDES {
            // Split rubber fall guards on a continuous clamping strip.
            let at = |x, y, z| v(side * x, y, end * z);
            m.box_at(at(1.484, 1.755, 9.798), v(0.116, 1.34, 0.05), STEEL);
            for y in [1.315, 1.755, 2.195] {
                m.box_at(at(1.483, y, 9.897), v(0.06, 0.41, 0.17), 0x35393b);
                m.box_at(at(1.483, y, 9.969), v(0.085, 0.414, 0.04), BLACK);
                m.box_at(at(1.519, y, 9.85), v(0.018, 0.366, 0.059), METAL);
                m.box_at(at(1.536, y, 9.85), v(0.018, 0.027, 0.027), TRIM);
            }

            // Keep the jumpers outside the maglev's wrap-around beam skirt.
            let x = if code == "Kp" { 1.37 } else { 1.18 };
            m.box_at(at(x, 0.91, 9.739), v(0.32, 0.18, 0.12), TRIM);
            for (offset, r, sag) in [(-0.072, 0.031, 0.4), (0.072, 0.023, 0.28)] {
                let socket = |y, z| at(x + offset, y, z);
                m.box_at(socket(0.888, 9.805), v(0.1, 0.108, 0.056), STEEL);
                let mut a = socket(0.888, 9.812);
                for (drop, z) in [(0.52, 9.838), (0.87, 9.887), (1., 9.949), (1., 9.989)] {
                    let b = socket(0.888 - sag * drop, z);
                    tube(m, a, b, r, BLACK, 6);
                    a = b;
                }
            }
        }
    }
}

fn bellows(m: &mut Mesh, end: f32) {
    // Rotate both axes at the opposite end to preserve the winding of the folds.
    let ring = |z: f32, rise: f32| {
        let x = 0.732 + rise;
        let lo = 1.139 - rise;
        let hi = 3.295 + rise;
        let p = |x, y| v(end * x, y, end * z);
        [
            p(-x + 0.09, lo),
            p(x - 0.09, lo),
            p(x, lo + 0.09),
            p(x, hi - 0.09),
            p(x - 0.09, hi),
            p(-x + 0.09, hi),
            p(-x, hi - 0.09),
            p(-x, lo + 0.09),
        ]
    };
    let mut previous = ring(9.772, 0.066);
    let mut strip = |next: [Vec3; 8], color| {
        for i in 0..8 {
            let j = (i + 1) % 8;
            m.quad(previous[i], previous[j], next[j], next[i], color);
        }
        previous = next;
    };
    strip(ring(9.79, 0.066), STEEL);
    strip(ring(9.79, 0.), BLACK);
    for i in 0..4 {
        let z = 9.79 + 0.042 * i as f32;
        strip(ring(z + 0.017, 0.052), 0x26292d);
        strip(ring(z + 0.025, 0.052), 0x484c50);
        strip(ring(z + 0.042, 0.), 0x1b1e21);
    }
    // Broad mating gasket and its inner return.
    strip(ring(9.963, 0.06), BLACK);
    strip(ring(9.989, 0.06), 0x303235);
    strip(ring(9.989, -0.075), 0x202225);
    strip(ring(9.778, -0.075), TRIM);
}
