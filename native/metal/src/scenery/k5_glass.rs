//! Platform photo survey (colours and frame spacing are approximations):
//! - Cheonho, dark glazing with silver uprights:
//!   https://commons.wikimedia.org/wiki/File:Seoul-metro-547-Cheonho-station-platform-20180914-131950.jpg
//! - Hanam Geomdansan, closer silver uprights:
//!   https://commons.wikimedia.org/wiki/File:20210327_하남검단산역_승강장.jpg

use super::{Frame, Mesh, REFLECT};
use crate::mesh::GLASS;

pub(super) fn glazing(m: &mut Mesh, code: &str, a: Frame, b: Frame, panel: f32) {
    let (tint, panes) = match code {
        "547" => (0x47595e, 3),
        "558" => (0x39494d, 4),
        _ => return,
    };

    // Partition the five-metre bay rather than layering faces. The existing
    // posts cap both ends; leave the waist stripe and header to station().
    for (low, high) in [(1.51, 2.29), (2.335, 3.45)] {
        let edge = |t| [low, high].map(|y| a.at(panel, y, 0.).lerp(b.at(panel, y, 0.), t));
        let mut left = edge(0.);
        for i in 1..panes {
            let t = i as f32 / panes as f32;
            let right = edge(t - 0.005);
            m.quad(left[0], right[0], right[1], left[1], GLASS | tint);
            left = edge(t + 0.005);
            m.quad(right[0], left[0], left[1], right[1], REFLECT | 0xbac1c2);
        }
        let right = edge(1.);
        m.quad(left[0], right[0], right[1], left[1], GLASS | tint);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    fn bay(code: &str) -> Mesh {
        let a = Frame {
            p: Vec3::ZERO,
            f: Vec3::NEG_Z,
            r: Vec3::X,
            up: Vec3::Y,
            tunnel: true,
            gap: 4.,
            side: 1.,
            wire: 0.,
            limit: 0.,
            grade: 0.,
        };
        let b = Frame {
            p: Vec3::new(0.1, 0., -5.),
            ..a
        };
        let mut m = Mesh::default();
        glazing(&mut m, code, a, b, -2.);
        m
    }

    #[test]
    fn only_surveyed_stops_add_panes_and_silver_dividers() {
        for (code, panes) in [("547", 3), ("558", 4)] {
            let m = bay(code);
            assert_eq!(m.glazing.len(), 2 * panes * 6);
            assert_eq!(m.indices.len(), 2 * (panes - 1) * 6);
        }
        for code in ["512", "548", "P549", "811", "902"] {
            assert!(bay(code).vertices.is_empty());
        }
    }

    #[test]
    fn panes_and_frames_tile_only_the_two_openings() {
        let m = bay("558");
        let position = |i: u32| {
            let words: &[f32] = bytemuck::cast_slice(std::slice::from_ref(&m.vertices[i as usize]));
            Vec3::from_slice(words)
        };
        let mut area = 0.;
        for indices in [&m.glazing, &m.indices] {
            for tri in indices.chunks_exact(3) {
                let [a, b, c] = [tri[0], tri[1], tri[2]].map(position);
                for p in [a, b, c] {
                    assert!((-5.0..=0.).contains(&p.z));
                    assert!((p.x + 2. + 0.02 * p.z).abs() < 1e-5);
                    assert!((1.51..=2.29).contains(&p.y) || (2.335..=3.45).contains(&p.y));
                }
                assert!(a.y.max(b.y).max(c.y) <= 2.29 || a.y.min(b.y).min(c.y) >= 2.335);
                let projected = (b - a).cross(c - a).x;
                assert!(projected > 0.);
                area += projected * 0.5;
            }
        }
        assert!((area - 5. * (3.45 - 1.51 - 0.045)).abs() < 1e-4);
    }
}
