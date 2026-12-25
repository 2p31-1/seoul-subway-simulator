//! Small yard gates. Singil O2w-twbAeRQ at 198 and 342 s for the
//! ironwork. Opening widths are from town/floor.py, not surveyed doors.
use super::*;

/// Bottom endpoints in world metres, both at the level of the threshold.
/// +X runs from a to z. Swap them to reverse the street face (+Z).
/// Returns local full XYZ reservation. Use the original site model for a
/// 7 m works entrance, a slope without a level sill or an unknown opening.
pub fn gate_between(b: &Batch, a: Vector3, z: Vector3, seed: u32, lod: Lod) -> Option<Vector3> {
    if !valid_pair(a, z) || (a.y - z.y).abs() > 1e-6 {
        return None;
    }
    let (dx, dz) = (z.x - a.x, z.z - a.z);
    let length = js::hypot(&[dx, dz]);
    // Two endpoints rounded to the nearest 5 cm can shift length by
    // at most sqrt(2)*0.05 m. Do not stretch one type into another.
    let single = (length - 1.3).abs() <= 0.071;
    if !single && (length - 2.2).abs() > 0.071 {
        return None;
    }
    let mid = v3(a.x + dx * 0.5, a.y, a.z + dz * 0.5);
    let f = Frame::new(b, mid, -js::atan2(dz, dx));
    let steel = [0x34534c, 0x445262, 0x623f37, 0x585957][seed as usize % 4];
    let brick = [0x965e4b, 0x9c725d, 0x8f624e][seed as usize % 3];
    let stone = 0xb0aba1;
    let width = length - 0.008;
    let post = if single { 0.218 } else { 0.293 };
    let opening = width - 2. * post;
    f.block(0., 0.039, 0., width, 0.078, 0.36, stone);
    for side in [-1., 1.] {
        let x = side * (width - post) / 2.;
        f.block(x, 1.032, 0., post, 1.908, 0.292, brick);
        f.block(x, 2.04, 0., post, 0.108, 0.35, stone);
        if lod == Lod::Near {
            f.block(x, 0.157, 0., post, 0.158, 0.31, 0x878276);
            let at = |x, y| f.at(x, y, 0.148);
            let h = post / 2.;
            f.batch.quad(
                facade_sites::masonry(&f.batch.kit),
                at(x - h, 0.236),
                at(x + h, 0.236),
                at(x + h, 1.986),
                at(x - h, 1.986),
                0xb58571,
                1.,
            );
        }
    }
    if single {
        f.block(0., 2.16, 0., width, 0.132, 0.48, stone);
        if lod == Lod::Near {
            f.block(0., 2.203, 0.236, width, 0.043, 0.026, 0x615749);
        }
    }

    // Keep the post, hinge and lock sizes fixed. Only panel widths change.
    let leaf = if single { opening } else { opening / 2. } - 0.014;
    for side in [-1., 1.] {
        if single && side > 0. {
            break;
        }
        let x = if single { 0. } else { side * opening / 4. };
        f.block(x, 0.979, 0., leaf, 1.756, 0.064, steel);
        f.face(x, 1.59, 0.034, leaf - 0.118, 0.247, 0x232b2a);
        if lod == Lod::Mid {
            f.block(x + side * (leaf / 2. + 0.003), 0.979, 0., 0.034, 1.756, 0.038, 0x292b2b);
            continue;
        }
        let edge = leaf / 2. - 0.021;
        for r in [-1., 1.] {
            f.block(x + r * edge, 0.979, 0.032, 0.042, 1.756, 0.037, steel);
        }
        for y in [0.37, 1.627] {
            f.block(x + side * (leaf / 2. + 0.003), y, 0.023, 0.034, 0.124, 0.047, 0x292b2b);
        }
        for y in [0.155, 1.355, 1.797] {
            f.block(x, y, 0.036, leaf - 0.084, 0.061, 0.026, steel);
        }
        for j in -2..=2 {
            f.block(
                x + f64::from(j) * (leaf - 0.105) / 5.,
                1.59,
                0.038,
                0.016,
                0.262,
                0.016,
                steel,
            );
        }
        for j in -1..=1 {
            f.block(
                x + f64::from(j) * (leaf - 0.105) / 4.,
                0.757,
                0.035,
                0.023,
                1.104,
                0.014,
                steel,
            );
        }
        let latch = x - side * (edge - 0.068);
        f.block(latch, 1.007, 0.04, 0.062, 0.216, 0.022, 0x373838);
        f.block(latch, 1.041, 0.063, 0.027, 0.116, 0.046, 0xb0a899);
    }
    Some(v3(length, if single { 2.23 } else { 2.1 }, if single { 0.50 } else { 0.36 }))
}
