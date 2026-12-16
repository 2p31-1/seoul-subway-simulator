//! Gwanghwamun (533): segmented white round columns with black plinths.
//! https://commons.wikimedia.org/wiki/Special:Redirect/file/Seoul-metro-533-Gwanghwamun-station-platform-20180915-125016.jpg
use super::{Frame, Mesh, circle_column};

const BLACK: u32 = 0x252627;
const WHITE: u32 = 0xecece7;
const JOINT: u32 = 0xaaaead;

pub(super) fn column(m: &mut Mesh, a: Frame, x: f32, floor: f32, roof: f32) {
    let radius = 0.46;
    let start = floor + 0.24;
    circle_column(m, a, x, floor, radius, start - floor, BLACK);

    // Fit whole cladding panels between the plinth and ceiling. Keep the
    // joints flush so the open-sided cylinders meet without gaps.
    let panels = ((roof - start) / 0.6).round() as usize;
    let mut y = start;
    for i in 1..panels {
        let seam = start + (roof - start) * i as f32 / panels as f32;
        circle_column(m, a, x, y, radius, seam - y, WHITE);
        circle_column(m, a, x, seam, radius, 0.014, JOINT);
        y = seam + 0.014;
    }
    circle_column(m, a, x, y, radius, roof - y, WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    #[test]
    fn round_cladding_spans_plinth_to_roof_at_the_post_offset() {
        let a = Frame {
            p: Vec3::ZERO,
            r: Vec3::X,
            up: Vec3::Y,
            f: Vec3::NEG_Z,
            tunnel: true,
            gap: 0.,
            side: 0.,
            wire: 0.,
            limit: 0.,
            grade: 0.,
        };
        let mut m = Mesh::default();
        column(&mut m, a, -3., 1.13, 4.37);
        let mut bands = Vec::new();
        // Mesh stores each vertex as position, normal, then packed color.
        for v in &m.vertices {
            let [x, y, z, _, _, _, color] = bytemuck::cast::<_, [u32; 7]>(*v);
            let radius = (f32::from_bits(x) + 3.).hypot(f32::from_bits(z));
            assert!((radius - 0.46).abs() < 1e-5);
            let y = f32::from_bits(y);
            if bands.last().map(|&(c, _, _)| c) != Some(color) {
                bands.push((color, y, y));
            }
            let (_, low, high) = bands.last_mut().unwrap();
            *low = low.min(y);
            *high = high.max(y);
        }
        let mut bottom = 1.13;
        assert_eq!(bands.len(), 10);
        for (i, (color, low, high)) in bands.into_iter().enumerate() {
            assert!((low - bottom).abs() < 1e-5 && high > low);
            assert_eq!(
                color,
                if i == 0 {
                    BLACK
                } else if i % 2 == 1 {
                    WHITE
                } else {
                    JOINT
                }
            );
            bottom = high;
        }
        assert!((bottom - 4.37).abs() < 1e-5);
    }
}
