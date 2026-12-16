//! Emit seat transforms alongside the actual bench, including on geometry reload.
use super::{Frame, Mesh};
use glam::Mat4;

pub(super) fn bench(m: &mut Mesh, f: Frame, s: f32, [x, top, z]: [f32; 3], floor: f32, pitch: f32) {
    let forward = -s * f.r;
    let centre = f.at(x, floor, z);
    let seed = ((centre.x + centre.z).round() as i32).unsigned_abs() as usize;
    // Reserve the width of the end armrests on moulded seats.
    let width = ((pitch - 0.055) / 0.52).min(1.);
    for place in 0..5 {
        if place == seed % 5 {
            continue;
        }
        let pos = centre + f.f * ((place as f32 - 2.) * pitch) + forward * 0.05;
        let basis = Mat4::from_cols(
            (f.up.cross(forward) * width).extend(0.),
            (f.up * ((top - floor) / 0.46)).extend(0.),
            forward.extend(0.),
            pos.extend(1.),
        );
        m.seated.push(((seed + place * 3) % 10, basis));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Route;
    use glam::Vec3;

    #[test]
    fn seated_contact_and_clearance_on_both_platforms() {
        let routes = Route::catalog();
        let r = routes.iter().find(|r| r.code == "K2").unwrap();
        let stop = r.stops.iter().find(|s| s.code == "212").unwrap();
        let f = r.sample(stop.d);
        for s in [-1., 1.] {
            for (pitch, height) in [(0.56, 0.46), (0.49, 0.48)] {
                let mut m = Mesh::default();
                let floor = 1.13;
                let base = f.at(s * 5.49, floor, 2.5);
                bench(&mut m, f, s, [s * 5.49, floor + height, 2.5], floor, pitch);
                assert_eq!(m.seated.len(), 4);
                for (i, &(id, t)) in m.seated.iter().enumerate() {
                    assert!(id < 10 && t.is_finite());
                    let sole = t.transform_point3(Vec3::ZERO);
                    let thigh = t.transform_point3(Vec3::Y * 0.46);
                    assert!((sole - base).dot(f.up).abs() < 0.002);
                    assert!(((thigh - base).dot(f.up) - height).abs() < 0.002);
                    assert!(t.z_axis.truncate().dot(f.r) * s < -0.99);
                    for &(_, other) in &m.seated[..i] {
                        let gap = (sole - other.w_axis.truncate()).dot(f.f).abs();
                        assert!(gap > 0.52 * t.x_axis.length());
                    }
                }
            }
        }
    }
}
