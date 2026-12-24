use super::*;

fn lens(f: &Frame, lit: bool, w: f64, h: f64, z: f64) {
    let (mat, c) = if lit { (Mat::LAMP, 0xfff1d6) } else { (Mat::BASE, 0x8b989b) };
    f.panel(mat, 0., 0., z, w, h, c);
}

/// A six-head floodlight mast. The 24.3 m deck and 3.2 m square plan follow
/// the yard proxy. Anchor at grade with a 1 m footing below. Both ±Z faces
/// carry lights. light_tower(b, foundation, yaw, seed, lod, lights_on).
pub fn light_tower(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, lit: bool) -> Vector3 {
    let f = Frame::new(b, p, yaw);
    let zinc = if seed & 1 == 0 { STEEL } else { 0x868f90 };
    f.block(0., -0.25, 0., 1.7, 1.5, 1.7, 0x969487);
    f.block(0., 24.38, 0., 3.2, 0.16, 3.2, TRIM);
    if lod == Lod::Mid {
        for i in 0..4 {
            let width = 0.9 - 0.14 * i as f64;
            f.block(0., 3.5 + 6. * i as f64, 0., width, 6., width, zinc);
        }
    } else {
        // Four continuous legs. Tie chords at panel joints, alternating
        // diagonal bracing on all faces and outriggers under the deck.
        let corner = |i: usize, x: f64, z: f64| {
            let t = i as f64 / 12.;
            let r = 0.51 - 0.29 * t;
            [x * r, 0.5 + 23.83 * t, z * r]
        };
        for (x, z) in [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)] {
            f.block(0.51 * x, 0.547, 0.51 * z, 0.28, 0.095, 0.28, TRIM);
            bar(&f, corner(0, x, z), corner(12, x, z), 0.096, zinc);
            for i in 0..12 {
                let j = i + 1;
                let (a, c) = if i % 2 == 0 { (i, j) } else { (j, i) };
                bar(&f, corner(a, x, z), corner(c, -z, x), 0.047, zinc);
                if i % 2 == 0 {
                    bar(&f, corner(i + 1, x, z), corner(i + 1, -z, x), 0.06, TRIM);
                }
            }
            bar(&f, corner(11, x, z), [1.39 * x, 24.33, 1.39 * z], 0.095, zinc);
            f.block(1.46 * x, 24.88, 1.12 * z, 0.056, 0.91, 0.056, zinc);
            if z > 0. {
                bar(&f, [1.46 * x, 25.32, 1.12], [1.46 * x, 25.32, -1.12], 0.054, zinc);
            }
        }
    }
    for sign in [-1., 1.] {
        let g = Frame::new(b, p, yaw + if sign < 0. { js::PI } else { 0. });
        if lod == Lod::Near {
            g.block(0., 25.32, 1.12, 2.91, 0.053, 0.054, zinc);
        }
        for x in [-1.1, 0., 1.1] {
            let head = Frame::new(b, g.at(x, 24.76, 1.43), g.yaw);
            head.block(0., 0., 0., 0.62, 0.46, 0.3, 0x3d4244);
            lens(&head, lit, 0.54, 0.36, 0.154);
            head.block(0., -0.265, 0., 0.32, 0.096, 0.23, zinc);
            if lod == Lod::Near {
                head.block(0., 0.21, 0.218, 0.635, 0.032, 0.16, TRIM);
                head.face(0., 0., 0.157, 0.022, 0.36, TRIM);
            }
        }
    }
    v3(3.32, 26.4, 3.5)
}

/// Shielded work lamp. Wall anchor behind the lens, +Z faces the yard.
/// work_light(b, jamb, outward_yaw, seed, lod, lights_on). Clear signage.
pub fn work_light(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, lit: bool) -> Vector3 {
    let f = Frame::new(b, p, yaw);
    let rim = if seed & 1 == 0 { TRIM } else { 0x6a6e69 };
    f.block(0., 0., 0.103, 0.71, 0.198, 0.206, rim);
    lens(&f, lit, 0.622, 0.132, 0.209);
    if lod == Lod::Near {
        piece(
            &f,
            &UNITS.unit_box,
            [0., 0.105, 0.174],
            [0.776, 0.026, 0.343],
            [0.095, 0., 0.],
            STEEL,
        );
        for s in [-1., 1.] {
            f.block(s * 0.334, 0., 0.212, 0.035, 0.169, 0.039, STEEL);
            f.block(s * 0.247, -0.094, 0.053, 0.068, 0.125, 0.092, rim);
            f.face(s * 0.247, -0.13, 0.101, 0.019, 0.019, 0x323638);
        }
        f.face(0., 0., 0.211, 0.626, 0.012, rim);
        for i in -2..=2 {
            f.face(i as f64 * 0.117, 0., 0.213, 0.009, 0.14, rim);
        }
    }
    v3(0.8, 0.31, 0.36)
}
