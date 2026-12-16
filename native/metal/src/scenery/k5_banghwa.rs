//! Banghwa (510): round stainless posts with polished upper bands.
//! https://commons.wikimedia.org/wiki/Special:FilePath/Seoul-metro-510-Banghwa-station-platform-20180914-173620.jpg

use super::{Frame, Mesh, REFLECT, circle_column};

pub(super) fn column(m: &mut Mesh, a: Frame, x: f32, floor: f32, roof: f32) {
    circle_column(m, a, x, floor, 0.49, roof - floor, 0xa6adaf);
    // Stand the polished rings just clear of the satin shaft, below the beam.
    for drop in [1.16, 0.83] {
        circle_column(m, a, x, roof - drop, 0.50, 0.16, REFLECT | 0xd1dadc);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    #[test]
    fn shaft_spans_platform_and_two_reflective_rings_clear_the_beam() {
        let a = Frame {
            p: Vec3::ZERO,
            f: Vec3::NEG_Z,
            r: Vec3::X,
            up: Vec3::Y,
            tunnel: true,
            gap: 0.,
            side: 0.,
            wire: 0.,
            limit: 0.,
            grade: 0.,
        };
        let (x, floor, roof) = (-3.5, 1.13, 6.89);
        let mut mesh = Mesh::default();
        column(&mut mesh, a, x, floor, roof);

        let mut ring_heights = Vec::new();
        let mut shaft_ends = [false; 2];
        for vertex in &mesh.vertices {
            // Packed Mesh vertex: position, normal, material/color.
            let [px, y, z, _, _, _, color]: [f32; 7] = bytemuck::cast(*vertex);
            let radius = (px - x).hypot(z);
            if color.to_bits() & REFLECT != 0 {
                assert!(radius > 0.49 && (roof - 1.2..roof - 0.55).contains(&y));
                ring_heights.push(y);
            } else {
                assert!((radius - 0.49).abs() < 1e-5);
                shaft_ends[0] |= (y - floor).abs() < 1e-5;
                shaft_ends[1] |= (y - roof).abs() < 1e-5;
            }
        }
        assert_eq!(shaft_ends, [true; 2]);
        ring_heights.sort_by(f32::total_cmp);
        ring_heights.dedup();
        assert_eq!(ring_heights.len(), 4);
        assert!(mesh.glazing.is_empty());
    }
}
