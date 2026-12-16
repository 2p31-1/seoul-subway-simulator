//! Flat roofs on rectangular city buildings only. Dimensions follow the web
//! scene's stair head and condenser row, not surveyed equipment locations.
use super::{GRAIN, Mesh, Vec3};

fn corners(p: Vec3, x: Vec3, z: Vec3) -> [Vec3; 4] {
    [p - x - z, p - x + z, p + x + z, p + x - z]
}

fn band(m: &mut Mesh, a: [Vec3; 4], b: [Vec3; 4], color: u32) {
    for i in 0..4 {
        let j = (i + 1) % 4;
        m.quad(a[i], a[j], b[j], b[i], color);
    }
}

pub(super) fn draw(
    m: &mut Mesh,
    roof: Vec3,
    [right, fwd]: [Vec3; 2],
    [w, l]: [f32; 2],
    seed: u32,
    glass: bool,
    near: bool,
) {
    let up = Vec3::Y;
    // Offset the paint to avoid z-fighting with the existing slab. All
    // structural elements start at the slab itself, not above the paint.
    let deck = roof + up * 0.04;
    let paint = if glass {
        [0x73777d, 0x7e8187, 0x858781][seed as usize % 3]
    } else {
        [0x507c70, 0x767e7a, 0x847c76, 0x648d83][seed as usize % 4]
    };
    let inner = corners(deck, right * (w * 0.5 - 0.24), fwd * (l * 0.5 - 0.24));
    m.tinted_quad(inner, [paint | GRAIN; 4]);
    if near && w.min(l) >= 5. {
        // One continuous parapet: mitred coping and no buried end faces.
        let outer = corners(roof, right * (w * 0.5), fwd * (l * 0.5));
        let rise = up * if glass { 0.84 } else { 0.62 };
        let lip = inner.map(|p| p + rise - up * 0.04);
        let rim = outer.map(|p| p + rise);
        band(m, outer, rim, 0xbab8ad);
        band(m, rim, lip, 0xd9d6ca);
        band(m, lip, inner, 0x878981);
    }
    if w <= 7. || l <= 6. {
        return;
    }

    // The back half of the roof takes the stair head. The door opens away
    // from the equipment, with room for a landing even on a 6 m deep roof.
    let side = if seed & 8 == 0 { -1. } else { 1. };
    let core = roof + right * (w * 0.13 * side) - fwd * (l * 0.06);
    let core_w = (w * 0.34).min(6.);
    let core_l = (l * 0.45).min(6.);
    let z = fwd * (core_l * 0.5);
    let bottom = corners(core, right * (core_w * 0.5), z);
    let top = bottom.map(|p| p + up * 2.5);
    band(m, bottom, top, 0xa4a29c);
    if !near {
        // Membrane, four walls and lid: same six quads as the old distant box.
        m.tinted_quad(top, [0xd7d5cb; 4]);
        return;
    }
    m.cuboid(
        core + up * 2.58,
        right,
        up,
        fwd,
        Vec3::new(core_w + 0.4, 0.16, core_l + 0.4),
        0xd7d5cb,
    );
    m.cuboid(
        core - z + up * 1.06,
        right,
        up,
        fwd,
        Vec3::new(1.05, 2.12, 0.14),
        0x535e60,
    );

    // At minimum depth the back of the bank clears the cap by 0.29 m.
    let count = (w / 8.).ceil().min(3.) as usize;
    for i in 0..count {
        let offset = side * (1.58 * i as f32 - w * 0.23);
        let p = roof + right * offset + fwd * (l * 0.31);
        let feet = corners(p, right * 0.68, fwd * 0.375);
        let casing = feet.map(|p| p + up * 1.18);
        let vent = corners(p + up * 1.15, right * 0.51, fwd * 0.26);
        band(m, feet, casing, 0xd4d5ce);
        band(m, casing, vent, 0xe1e0d9);
        m.tinted_quad(vent, [0x485457; 4]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotated_roofs_stay_inside_the_slab_and_cost_is_bounded() {
        let roof = Vec3::new(12345., 84., -19420.);
        let (x, z) = super::super::building_axes(1178.);
        for w in [2., 5., 7., 7.01, 8.01, 16.01, 210.] {
            for l in [2., 5., 6., 6.01, 14., 210.] {
                for (seed, glass, near) in [(0, false, true), (9, true, true), (4, false, false)] {
                    let mut m = Mesh::default();
                    draw(&mut m, roof, [x, z], [w, l], seed, glass, near);
                    assert!(m.indices.len() <= 6 * if near { 56 } else { 6 });
                    for v in m.vertices {
                        let d = Vec3::from(v.position) - roof;
                        // Allow for world-space rounding at kilometre offsets.
                        assert!(d.dot(x).abs() <= w * 0.5 + 0.005);
                        assert!(d.dot(z).abs() <= l * 0.5 + 0.005);
                        assert!((0.0..=2.661).contains(&d.y));
                        if w <= 7. || l <= 6. {
                            assert!(d.y <= 0.85);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn equipment_sits_on_slab_and_clears_cap_and_parapet() {
        let mut m = Mesh::default();
        draw(
            &mut m,
            Vec3::ZERO,
            [Vec3::X, Vec3::Z],
            [16.01, 6.01],
            0,
            false,
            true,
        );
        // Each condenser has four sides, a bevel and a recessed grille.
        let bank = &m.vertices[m.vertices.len() - 3 * 9 * 4..];
        for unit in bank.chunks_exact(9 * 4) {
            assert!(unit.iter().any(|v| v.position[1] == 0.));
            for v in unit {
                let z = v.position[2];
                assert!(z > 6.01 * (0.225 - 0.06) + 0.2);
                assert!(z < 6.01 * 0.5 - 0.24);
            }
        }
    }
}
