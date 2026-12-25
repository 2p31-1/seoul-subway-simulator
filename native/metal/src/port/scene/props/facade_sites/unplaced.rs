//! Alley studies without world coordinates. Only singil.rs selects sites.
//! In particular, the low window
//! in the street walk cannot establish the use of the room behind it.
//! Sizes are estimates in metres.
use super::{Batch, Frame, Lod, Mat, Vector3, cable, drum};
use crate::geom::{Geometry, v3};
use crate::js;
use std::sync::{Arc, LazyLock};

const IRON: u32 = 0x505251;
const STEEL: u32 = 0xa0a49e;
const STONE: u32 = 0xa2a199;
const IVORY: u32 = 0xd9d7c9;

#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub(crate) enum Study {
    Switch,
    Meters,
    Window,
    Balcony,
    Dish,
    Entry,
    Low,
    Stairs,
}

/// p is the lower centre at the wall, switch mounting plane or roof base.
/// The entire model faces local +Z. The host must provide its own clearance.
#[allow(dead_code)]
pub(crate) fn model(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, kind: Study) -> Vector3 {
    let f = Frame::new(b, p, yaw);
    match kind {
        Study::Switch => switch(&f, lod),
        Study::Meters => meters(&f, lod),
        Study::Window => window(&f, lod, false),
        Study::Balcony => balcony(&f, lod, seed),
        Study::Dish => dish(&f, lod),
        Study::Entry => entry(&f, lod, seed),
        Study::Low => window(&f, lod, true),
        Study::Stairs => steps(&f, lod, false),
    }
}

// Illustrative enclosed switch. The actual device type in the KfG
// footage is ambiguous. No identifiers or supposed electrical rating.
fn switch(f: &Frame<'_>, lod: Lod) -> Vector3 {
    f.block(0., 0.043, 0.289, 1.12, 0.086, 0.578, IRON);
    f.block(0., 0.276, 0.31, 1.04, 0.38, 0.44, 0x838d83);
    f.block(0., 0.483, 0.31, 1.086, 0.038, 0.49, 0xb0b5ac);
    for x in [-0.36, 0., 0.36] {
        for z in [0.19, 0.43] {
            drum(f, x, 0.63, z, 0.087, 0.26, 0x53463a);
            if lod == Lod::Near {
                for y in [0.54, 0.59, 0.64, 0.69] {
                    drum(f, x, y, z, 0.152, 0.019, 0x775b47);
                }
                f.block(x, 0.789, z, 0.043, 0.068, 0.042, STEEL);
            }
        }
    }
    if lod == Lod::Near {
        f.block(0.325, 0.276, 0.542, 0.222, 0.18, 0.03, IRON);
        f.face(0.325, 0.276, 0.559, 0.155, 0.069, 0x815342);
        f.block(-0.36, 0.246, 0.565, 0.075, 0.16, 0.071, 0xc09a4e);
        f.block(-0.27, 0.191, 0.61, 0.227, 0.037, 0.04, 0xc09a4e);
    }
    v3(1.13, 0.84, 0.65)
}

pub(super) fn meter(f: &Frame<'_>, lod: Lod, x: f64, y: f64) {
    f.block(x, y, 0.14, 0.236, 0.264, 0.162, 0xa09988);
    f.block(x, y + 0.044, 0.236, 0.151, 0.073, 0.039, IRON);
    if lod == Lod::Near {
        f.face(x, y + 0.044, 0.257, 0.118, 0.038, 0x878675);
        f.block(x, y - 0.042, 0.218, 0.092, 0.024, 0.04, 0xd1cdb4);
    }
}

// Singil O2w-twbAeRQ 270 and 612 s. Offset elbows, meter housings and
// an adjacent utility cabinet. No account numbers or private labels.
fn meters(f: &Frame<'_>, lod: Lod) -> Vector3 {
    let rust = 0x935843;
    for x in [-0.34, -0.02] {
        meter(f, lod, x, 0.966);
        f.block(x - 0.069, 0.417, 0.125, 0.036, 0.834, 0.036, rust);
        f.block(x + 0.066, 1.58, 0.125, 0.036, 0.98, 0.036, rust);
        if lod == Lod::Near {
            for y in [0.79, 1.137, 1.202] {
                drum(f, if y < 1. { x - 0.069 } else { x + 0.066 }, y, 0.125, 0.061, 0.038, 0x705e49);
            }
            for (dx, y) in [(-0.069, 0.373), (0.066, 1.848)] {
                f.block(x + dx, y, 0.075, 0.069, 0.024, 0.15, STEEL);
            }
            f.block(x + 0.066, 1.17, 0.157, 0.134, 0.025, 0.046, 0xc39844);
        }
    }
    f.block(0.355, 1.426, 0.093, 0.366, 0.575, 0.186, 0xb0b5ab);
    f.face(0.355, 1.427, 0.188, 0.331, 0.531, 0x87938d);
    if lod == Lod::Near {
        f.block(0.355, 1.717, 0.107, 0.385, 0.031, 0.213, STEEL);
        f.face(0.355, 1.529, 0.19, 0.233, 0.136, 0x4d554f);
        f.block(0.464, 1.351, 0.199, 0.024, 0.078, 0.027, IRON);
        for dx in [-0.065, 0.065] {
            cable(
                f,
                &[
                    [0.355 + dx, 1.148, 0.125],
                    [0.355 + dx, 1.05, 0.125],
                    [0.355 + dx, 0.92, 0.035],
                    [0.355 + dx, 0.424, 0.035],
                ],
                0.032,
                0x757e76,
            );
        }
    }
    v3(1.04, 2.08, 0.28)
}

// O2w-twbAeRQ 606 s and low opening at 528 s. A removable screen in one
// sliding leaf, security rails on stand-offs and a low splash guard.
fn window(f: &Frame<'_>, lod: Lod, low: bool) -> Vector3 {
    let h = if low { 0.584 } else { 1.18 };
    let y = 0.122 + 0.5 * h;
    let rail = if low { IRON } else { STEEL };
    f.block(0., y, 0.036, 1.582, h + 0.094, 0.072, IVORY);
    f.face(0., y, 0.074, 1.48, h, 0x374145);
    f.face(0.367, y, 0.076, 0.729, h, 0x606968);
    f.face(0., y, 0.089, 0.036, h, IVORY);
    f.block(0., 0.038, 0.124, 1.694, 0.076, 0.248, STONE);
    for s in [-1., 1.] {
        f.block(0., y + s * h * 0.435, 0.173, 1.567, 0.034, 0.036, rail);
        f.block(s * 0.763, y, 0.131, 0.036, h, 0.113, rail);
    }
    for i in -6i32..=6 {
        let x = 0.111 * i as f64;
        if lod == Lod::Near {
            f.block(x, y, 0.147, 0.016, h * 0.87, 0.022, rail);
        } else {
            f.face(x, y, 0.148, 0.016, h * 0.87, rail);
        }
    }
    if low {
        f.block(0., 0.154, 0.219, 1.614, 0.16, 0.039, 0x899691);
        if lod == Lod::Near {
            f.block(0., 0.239, 0.22, 1.631, 0.025, 0.049, STEEL);
            for s in [-1., 1.] {
                f.block(s * 0.81, 0.199, 0.123, 0.037, 0.249, 0.246, IRON);
            }
        }
    } else if lod == Lod::Near {
        f.block(0., y, 0.17, 1.552, 0.022, 0.028, rail);
    }
    if lod == Lod::Near {
        for i in 1..12 {
            f.face(0.06 * i as f64, y, 0.078, 0.005, h * 0.99, 0x505857);
        }
        f.block(-0.039, y, 0.104, 0.03, 0.109, 0.028, 0x8e8f86);
        f.block(0., y + h * 0.5 + 0.036, 0.074, 1.615, 0.025, 0.149, STEEL);
    }
    v3(1.71, h + 0.19, 0.26)
}

// O2w-twbAeRQ, 549–555 s. Only the railing, slab and glazing are visible.
pub(super) fn balcony_shell(f: &Frame<'_>, lod: Lod) {
    f.block(0., 0.054, 0.34, 2.22, 0.108, 0.68, STONE);
    for s in [-1., 1.] {
        f.face(0.529 * s, 1.147, 0.042, 1.055, 2.082, if s < 0. { 0x45545a } else { 0x586267 });
        if lod == Lod::Near {
            f.block(1.047 * s, 1.147, 0.036, 0.054, 2.082, 0.072, IVORY);
            f.block(0., 1.147 + s * 1.02, 0.036, 2.11, 0.044, 0.072, IVORY);
            f.block(0.016 * s, 1.147, 0.035 + 0.014 * s, 0.029, 2.082, 0.039, IVORY);
        }
    }
    for x in [-1.046, 0., 1.046] {
        f.block(x, 0.637, 0.61, 0.04, 1.058, 0.04, IRON);
    }
    for y in [0.232, 1.158] {
        f.block(0., y, 0.61, 2.14, 0.04, 0.049, STEEL);
    }
    for i in -8i32..=8 {
        if i != 0 {
            f.face(i as f64 * 0.114, 0.693, 0.618, 0.018, 0.909, STEEL);
        }
    }
    if lod == Lod::Near {
        for x in [-1.046, 1.046] {
            f.block(x, 1.158, 0.299, 0.041, 0.04, 0.598, STEEL);
        }
    }
}

// Drying rack and planting are for the standalone study only.
fn balcony(f: &Frame<'_>, lod: Lod, seed: u32) -> Vector3 {
    balcony_shell(f, lod);
    f.block(-0.529, 0.211, 0.33, 0.737, 0.208, 0.277, 0x985a43);
    if lod == Lod::Near {
        for x in [-1.046, 1.046] {
            f.block(x, 1.832, 0.301, 0.038, 0.04, 0.602, STEEL);
            cable(f, &[[x, 1.52, 0.002], [x, 1.819, 0.367]], 0.025, STEEL);
        }
        for z in [0.203, 0.431] {
            f.block(0., 1.862, z, 2.194, 0.023, 0.024, 0xb0b8b2);
        }
        f.block(-0.529, 0.315, 0.33, 0.761, 0.037, 0.302, 0xb57658);
        f.floor(-0.529, 0.335, 0.33, 0.719, 0.25, 0x4b4033);
        for i in 0..16 {
            let x = -0.83 + i as f64 * 0.039;
            let (s, c) = js::sin_cos(i as f64 * 2.4 + f64::from(seed % 29));
            cable(
                f,
                &[[x, 0.319, 0.33], [x + 0.08 * s, 0.546 + c * 0.1, 0.33 + 0.114 * c]],
                0.043,
                if s > 0. { 0x68844a } else { 0x415e37 },
            );
        }
    }
    v3(2.24, 2.21, 0.71)
}

// A generic rooftop study. A 600 mm paraboloid facing forward and up
// (sin 0.6, cos 0.8), with a separate back and a 10 mm return at the rim.
fn reflector(rings: usize, sides: usize) -> Arc<Geometry> {
    let mut pos = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();
    let back = 1 + sides * rings;
    for offset in [0, back] {
        let sign = if offset == 0 { 1. } else { -1. };
        let bias = sign * 0.005;
        pos.extend([0., 0.6 * bias, 0.8 * bias]);
        normals.extend([0., 0.6 * sign, 0.8 * sign]);
        for i in 0..rings {
            let r = 0.3 * (i + 1) as f64 / rings as f64;
            let z = r * r + bias;
            let k = sign / (1. + 4. * r * r).sqrt();
            for j in 0..sides {
                let (s, c) = js::sin_cos(2. * js::PI * j as f64 / sides as f64);
                let (x, y) = (c * r, s * r);
                pos.extend([x, 0.8 * y + 0.6 * z, 0.8 * z - 0.6 * y]);
                normals.extend([-2. * x * k, (0.6 - 1.6 * y) * k, (0.8 + 1.2 * y) * k]);
                let a = offset + 1 + i * sides + j;
                let b = offset + 1 + i * sides + (j + 1) % sides;
                let mut tri = |u, v, w| {
                    indices.extend(if offset == 0 { [u, v, w] } else { [u, w, v] });
                };
                if i == 0 {
                    tri(offset, a, b);
                } else {
                    tri(a - sides, a, b);
                    tri(a - sides, b, b - sides);
                }
                if offset == 0 && i + 1 == rings {
                    tri(a, a + back, b);
                    tri(b, a + back, b + back);
                }
            }
        }
    }
    Arc::new(Geometry::from_lists(&indices, &pos, Some(&normals), None, None).bound())
}

fn dish(f: &Frame<'_>, lod: Lod) -> Vector3 {
    static DISH: LazyLock<Arc<Geometry>> = LazyLock::new(|| reflector(3, 24));
    static FAR: LazyLock<Arc<Geometry>> = LazyLock::new(|| reflector(1, 12));
    let g = if lod == Lod::Near { &*DISH } else { &*FAR };
    let p = f.at(0., 0.647, 0.071);
    f.batch.solid(g, Mat::BASE, p.x, p.y, p.z, 1., 1., 1., IVORY, f.yaw);
    f.block(0., 0.037, 0., 0.339, 0.074, 0.292, STONE);
    f.block(0., 0.345, 0., 0.042, 0.543, 0.042, STEEL);
    f.block(0., 0.599, 0.035, 0.105, 0.091, 0.089, IRON);
    cable(f, &[[0., 0.463, 0.314], [0., 0.564, 0.392], [0., 0.815, 0.295]], 0.021, STEEL);
    f.block(0., 0.814, 0.291, 0.062, 0.061, 0.068, IRON);
    if lod == Lod::Near {
        cable(f, &[[0., 0.811, 0.29], [0., 0.794, 0.269]], 0.047, 0xb4ad9b);
        for s in [-1., 1.] {
            cable(f, &[[s * 0.126, 0.063, -0.1], [0., 0.312, 0.]], 0.017, STEEL);
        }
    }
    v3(0.62, 0.972, 0.59)
}

// O2w-twbAeRQ 198, 342 and 549 s. A dark two-leaf gate with a smaller
// pedestrian leaf, stone-faced piers, canopy, intercom and mail slot.
fn entry(f: &Frame<'_>, lod: Lod, seed: u32) -> Vector3 {
    let paint = if seed & 1 == 0 { 0x424e50 } else { 0x5a453c };
    f.block(0., 0.078, 0.347, 2.23, 0.156, 0.694, 0x888880);
    f.block(0., 0.236, 0.194, 2.23, 0.16, 0.388, STONE);
    for x in [-1.029, 1.029] {
        f.block(x, 1.372, 0.188, 0.366, 2.124, 0.376, 0x8b8980);
        if lod == Lod::Near {
            f.block(x, 2.4, 0.184, 0.423, 0.082, 0.42, STONE);
        }
    }
    f.block(0., 2.451, 0.189, 2.605, 0.112, 0.61, 0x686764);
    for (x, w) in [(-0.541, 0.606), (0.304, 1.077)] {
        f.block(x, 1.294, 0.182, w, 1.914, 0.085, paint);
        f.face(x, 1.147, 0.226, w - 0.104, 1.337, 0x343537);
        if lod == Lod::Near {
            let n = (w / 0.107).floor() as i32;
            let pitch = (w - 0.112) / n as f64;
            for i in 0..n {
                f.block(
                    x + (i as f64 + 0.5 - n as f64 * 0.5) * pitch,
                    1.147,
                    0.232,
                    pitch - 0.011,
                    1.302,
                    0.017,
                    paint,
                );
            }
            for i in 0..4 {
                f.face(x, 1.909 + 0.063 * i as f64, 0.227, w - 0.136, 0.033, 0x312f2a);
            }
        }
    }
    f.block(-1.029, 1.414, 0.441, 0.317, 0.382, 0.132, 0x6f4940);
    f.face(-1.029, 1.507, 0.509, 0.261, 0.043, 0x342f2c);
    if lod == Lod::Near {
        for x in [-1.029, 1.029] {
            for i in 1..8 {
                f.face(x, 0.323 + 0.264 * i as f64, 0.378, 0.362, 0.009, 0x585856);
            }
        }
        f.block(-1.029, 1.61, 0.446, 0.344, 0.033, 0.161, 0x824e43);
        f.block(1.029, 1.696, 0.398, 0.136, 0.214, 0.047, STEEL);
        f.face(1.029, 1.73, 0.423, 0.096, 0.079, 0x323e40);
        f.block(1.029, 1.636, 0.427, 0.039, 0.039, 0.016, IVORY);
        f.block(-0.14, 1.367, 0.241, 0.093, 0.239, 0.045, 0x8f8977);
        cable(
            f,
            &[
                [-0.14, 1.291, 0.254],
                [-0.14, 1.291, 0.32],
                [-0.14, 1.458, 0.32],
                [-0.14, 1.458, 0.254],
            ],
            0.023,
            STEEL,
        );
        for y in [0.151, 0.312] {
            f.floor(0., y + 0.006, if y < 0.2 { 0.639 } else { 0.34 }, 2.182, 0.029, IRON);
        }
    }
    v3(2.62, 2.52, 0.83)
}

// O2w-twbAeRQ 126 and 342 s, estimated exterior stair beside a boundary
// wall. Top landing against the building at z=0. Downhill faces +Z.
pub(super) fn steps(f: &Frame<'_>, lod: Lod, open: bool) -> Vector3 {
    const RISE: f64 = 0.168;
    const RUN: f64 = 0.279;
    for i in 0..5 {
        let y = (5 - i) as f64 * RISE;
        let z = (i as f64 + 0.5) * RUN;
        f.block(-0.098, y / 2., z, 1.136, y, RUN, STONE);
        if lod == Lod::Near {
            f.block(-0.098, y - 0.012, z + 0.014, 1.141, 0.026, RUN + 0.002, 0xbebdb6);
            for dz in [0.086, 0.118] {
                f.floor(-0.098, y + 0.002, z + dz, 1.06, 0.012, 0x716f67);
            }
        }
        if i == 0 || i == 4 || lod == Lod::Near {
            f.block(-0.578, y + 0.442, z, 0.036, 0.888, 0.036, IRON);
            if lod == Lod::Near {
                f.block(-0.578, y + 0.018, z, 0.084, 0.036, 0.084, STEEL);
            }
        }
    }
    let rail = |offset| [[-0.578, 5. * RISE + offset, RUN * 0.5], [-0.578, RISE + offset, RUN * 4.5]];
    cable(f, &rail(0.888), 0.049, STEEL);
    if open {
        // 630 s. A second steel rail on the entrance stair, no yard wall.
        for i in 0..5 {
            if lod == Lod::Near || i == 0 || i == 4 {
                let y = (5 - i) as f64 * RISE;
                f.block(0.383, y + 0.442, (i as f64 + 0.5) * RUN, 0.036, 0.888, 0.036, STEEL);
            }
        }
        cable(f, &rail(0.888).map(|[_, y, z]| [0.383, y, z]), 0.049, STEEL);
        if lod == Lod::Near {
            for offset in [0.315, 0.59] {
                cable(f, &rail(offset), 0.021, STEEL);
                cable(f, &rail(offset).map(|[_, y, z]| [0.383, y, z]), 0.021, STEEL);
            }
        }
        return v3(1.16, 1.77, 1.44);
    }
    f.block(0.58, 0.797, 0.698, 0.22, 1.594, 1.396, 0x915d49);
    f.block(0.58, 1.635, 0.698, 0.291, 0.085, 1.451, 0x99978e);
    if lod == Lod::Near {
        cable(f, &rail(0.456), 0.026, IRON);
        for i in 1..8 {
            f.block(0.58, 0.2 * i as f64, 0.698, 0.224, 0.009, 1.4, 0xb5a594);
        }
        for i in 0..7 {
            f.block(0.58, 1.819, 0.095 + i as f64 * 0.2, 0.021, 0.289, 0.021, IRON);
        }
        f.block(0.58, 1.973, 0.698, 0.041, 0.033, 1.388, IRON);
    }
    v3(1.42, 2.01, 1.48)
}
