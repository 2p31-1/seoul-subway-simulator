use super::{Mesh, tube};
use glam::{Vec3, vec3 as v};

const STEEL: u32 = 0xb4bdba;
const IVORY: u32 = 0xe6e2d9;
const CLEAR: f32 = 0.86;

pub(super) fn transverse(m: &mut Mesh, code: &str, cab: bool, doors: &[f32]) {
    for s in [-1., 1.] {
        match (code, doors) {
            ("Ko", &[front, middle, rear]) => {
                for z in [(front + middle) * 0.5, (middle + rear) * 0.5] {
                    gtx_bank(m, s, z, 7);
                }
                if !cab {
                    gtx_bank(m, s, (-9.66 + front - CLEAR) * 0.5, 3);
                }
                let z = (rear + CLEAR + 9.66) * 0.5;
                if cab && s < 0. {
                    // Wheelchair space opposite the last priority bank.
                    m.box_at(v(s * 1.43, 1.69, z), v(0.1, 0.31, 1.43), 0x8db5ca);
                    tube(
                        m,
                        v(s * 1.29, 1.9, z - 0.72),
                        v(s * 1.29, 1.9, z + 0.72),
                        0.018,
                        STEEL,
                        6,
                    );
                    for end in [-0.72, 0.72] {
                        m.box_at(v(s * 1.38, 1.9, z + end), v(0.19, 0.035, 0.035), STEEL);
                    }
                } else {
                    gtx_bank(m, s, z, 3);
                }
            }
            ("KeX", &[front, rear]) => express(m, s, cab, front, rear),
            _ => {}
        }
    }
}

// GTX-A has longitudinal shells, individual arm dividers and suspended grips,
// not the express train's overhead baggage shelves.
fn gtx_bank(m: &mut Mesh, s: f32, mid: f32, count: usize) {
    let pitch = 3.784 / 7.;
    let width = count as f32 * pitch;
    let start = mid - width * 0.5;
    let at = |x, y, z| v(s * x, y, z);
    m.box_at(at(1.24, 1.43, mid), v(0.48, 0.14, width), 0x787f83);
    for y in [1.39, 1.425, 1.46] {
        m.box_at(at(0.996, y, mid), v(0.012, 0.015, width - 0.06), 0x48555a);
    }
    let up = v(s * 0.17, 0.985, 0.);
    let face = v(-0.985, s * 0.17, 0.);
    for i in 0..count {
        let z = start + (i as f32 + 0.5) * pitch;
        let (shell, pad) = if count == 3 {
            (0x8cb3c4, 0xeb9d5e)
        } else if mid * s > 0. && i == if s > 0. { count - 1 } else { 0 } {
            (0xc45d84, 0xffc2d6)
        } else {
            (0x6faacb, IVORY)
        };
        m.box_at(at(1.218, 1.547, z), v(0.52, 0.098, pitch - 0.008), shell);
        m.cuboid(
            at(1.405, 1.738, z),
            face,
            up,
            Vec3::Z,
            v(0.076, 0.38, pitch - 0.008),
            shell,
        );
        m.cuboid(
            at(1.367, 1.79, z),
            face,
            up,
            Vec3::Z,
            v(0.045, 0.23, 0.436),
            pad,
        );
        if i > 0 {
            let seam = z - pitch * 0.5;
            let elbow = at(1.045, 1.728, seam);
            tube(m, at(1.39, 1.728, seam), elbow, 0.022, STEEL, 6);
            tube(m, elbow, at(1.045, 1.58, seam), 0.022, STEEL, 6);
        }
    }

    let rail = |z| at(0.76, 3.06, z);
    tube(m, rail(start), rail(start + width), 0.02, STEEL, 6);
    for q in [-1., 1.] {
        let end = mid + q * (width * 0.5 - 0.02);
        m.box_at(rail(end) + Vec3::Y * 0.12, v(0.044, 0.24, 0.044), STEEL);
        let z = mid + q * if count == 7 { 1.5 * pitch } else { width * 0.5 };
        let bend = at(0.905, 2.74, z);
        let foot = at(0.905, 1.46, z);
        tube(m, at(1.05, 1.46, z), foot, 0.017, STEEL, 6);
        tube(m, foot, bend, 0.017, STEEL, 6);
        tube(m, bend, rail(z), 0.017, STEEL, 6);
    }
    for i in 0..count {
        let z = start + (i as f32 + 0.5) * pitch;
        m.box_at(at(0.76, 2.975, z), v(0.018, 0.19, 0.036), 0xbeb6a9);
        let left = at(0.76, 2.77, z - 0.071);
        let right = at(0.76, 2.77, z + 0.071);
        let top = at(0.76, 2.9, z);
        for (a, b) in [(left, right), (right, top), (top, left)] {
            m.beam(a, b, 0.026, 0.026, 0x1a5166);
        }
    }
}

fn express(m: &mut Mesh, s: f32, cab: bool, front: f32, rear: f32) {
    let start = front + CLEAR;
    let end = rear - CLEAR;
    let length = end - start;
    let mid = (start + end) * 0.5;
    // Fixed 2+2 pairs face out towards the vestibules, back to back at the split.
    let rows = if cab { 12 } else { 13 };
    let split = rows - 7;
    let pitch = length / rows as f32;
    for row in 0..rows {
        let dir = if row < split { -1. } else { 1. };
        let z = start + (row as f32 + 0.5) * pitch - dir * 0.06;
        express_row(m, s, z, dir, 2);
    }

    m.box_at(v(s * 1.185, 2.93, mid), v(0.58, 0.045, length), 0xc4d7d6);
    m.box_at(v(s * 0.89, 2.96, mid), v(0.045, 0.105, length), STEEL);
    for i in 0..=6 {
        let z = start + 0.025 + i as f32 * (length - 0.05) / 6.;
        m.box_at(v(s * 1.18, 2.897, z), v(0.59, 0.03, 0.04), 0x718185);
    }
    for (door, dir, limit) in [
        (front, -1., if cab { -7.96 } else { -9.66 }),
        (rear, 1., 9.66),
    ] {
        let post = v(s * 0.52, 2.21, door - dir * (CLEAR + 0.03));
        m.box_at(post, v(0.05, 2.12, 0.05), STEEL);
        m.box_at(
            post + v(s * 0.49, -0.55, 0.),
            v(0.93, 1.02, 0.035),
            0xa4a9a7,
        );

        let edge = door + dir * CLEAR;
        let span = (limit - edge).abs();
        let z = (limit + edge) * 0.5;
        if !cab && dir * s < 0. {
            // Diagonally opposite solo seats across from the end racks.
            express_row(m, s, z, -dir, 1);
        } else if span > 0.8 {
            luggage(m, s, z, span - 0.18);
        } else {
            // Cab bulkhead leaves no depth beyond this door: turn the rack across the car.
            m.box_at(v(s * 1., 1.19, z), v(0.87, 0.08, span - 0.04), STEEL);
            m.box_at(v(s * 1., 1.93, z), v(0.87, 0.04, span - 0.04), STEEL);
            for x in [0.58, 1.42] {
                m.box_at(v(s * x, 1.58, z), v(0.04, 0.86, span - 0.06), STEEL);
            }
        }
    }
}

fn express_row(m: &mut Mesh, s: f32, z: f32, dir: f32, seats: usize) {
    let width = seats as f32 * 0.52;
    let center = s * (1.42 - width * 0.5);
    m.box_at(v(center, 1.32, z), v(0.29, 0.34, 0.24), 0x545966);
    m.box_at(v(center, 1.48, z), v(width, 0.09, 0.4), 0x989ca7);
    let up = v(0., 0.985, -dir * 0.17);
    let face = v(0., 0.17, dir * 0.985);
    for i in 0..seats {
        let x = s * (1.16 - 0.52 * i as f32);
        let back = v(x, 1.924, z - dir * 0.219);
        m.box_at(v(x, 1.573, z), v(0.49, 0.117, 0.474), 0x202b50);
        m.cuboid(back, Vec3::X, up, face, v(0.47, 0.8, 0.125), 0x243462);
        // White cloth wraps over the headrest, visible from either direction.
        m.cuboid(
            back + up * 0.307,
            Vec3::X,
            up,
            face,
            v(0.32, 0.2, 0.142),
            0xf1eff0,
        );
        for side in [-1., 1.] {
            let wing = back + v(side * 0.198, 0., 0.) + up * 0.255 + face * 0.047;
            m.cuboid(wing, Vec3::X, up, face, v(0.077, 0.27, 0.123), 0x192449);
        }
    }
    for i in 0..=seats {
        let x = s * (1.42 - 0.52 * i as f32);
        m.box_at(v(x, 1.62, z - dir * 0.14), v(0.038, 0.24, 0.058), 0x838895);
        m.box_at(v(x, 1.761, z), v(0.055, 0.065, 0.417), 0xb2b4bd);
        m.box_at(v(x, 1.8, z), v(0.045, 0.02, 0.362), 0x1d284b);
    }
}

fn luggage(m: &mut Mesh, s: f32, mid: f32, length: f32) {
    // Open steel shelf with a clear floor below for upright suitcases.
    for end in [-1., 1.] {
        let z = mid + end * length * 0.5;
        let top = v(s * 0.8, 2.56, z);
        tube(m, v(s * 0.8, 1.15, z), top, 0.022, STEEL, 6);
        tube(m, top, v(s * 1.47, 2.81, z), 0.022, STEEL, 6);
        for y in [1.21, 1.99] {
            m.box_at(v(s * 1.135, y, z), v(0.67, 0.044, 0.044), STEEL);
        }
    }
    for i in 0..6 {
        let x = s * (0.8 + i as f32 * 0.12);
        m.box_at(v(x, 2.02, mid), v(0.04, 0.04, length), STEEL);
    }
    m.box_at(v(s * 0.8, 2.105, mid), v(0.034, 0.034, length), STEEL);
}
