//! Donghodaegyo_1.jpg: dark fastener rows at the top nodes and an orange
//! approach railing. Plate depth, paint wear and tread spacing are estimates.
use super::{Frame, Mesh, Vec3, offset, strip};
use crate::scenery::{hash, width};

// One tapered gusset at each Warren apex. The broad edge follows the chord;
// the narrow edge reaches into the web. Keep both faces outside the 0.65 m
// chord, but between the deck railing and the road divider.
pub(super) fn gusset(m: &mut Mesh, f: Frame, center: Vec3, upper: bool, station: f32) {
    let web = if upper { -f.up } else { f.up };
    let along = f.f * f.f.z.signum();
    let point = |x: f32, y: f32, z: f32| center + f.r * x + web * y + along * z;
    let rim = [(-0.2, -0.78), (-0.2, 0.78), (0.77, 0.46), (0.77, -0.46)];
    let left = rim.map(|(y, z)| point(-0.35, y, z));
    let right = rim.map(|(y, z)| point(0.35, y, z));
    for i in 0..4 {
        let j = (i + 1) % 4;
        m.quad(left[i], left[j], right[j], right[i], 0xad5528);
    }
    let seed = hash(station as i32, upper as i32);
    let paint = [0xe08a46, 0xd77c38, 0xe58b40][seed as usize % 3];
    let worn = 0xa4522b;
    let colors = if upper {
        [paint, paint, worn, worn]
    } else {
        [worn, worn, paint, paint]
    };
    m.tinted_quad(left, colors);
    m.tinted_quad(right, colors);
    for side in [-1., 1.] {
        // Two fastener groups per face. Use single shaded quads rather than
        // cylinders for marks only a few pixels wide at track level.
        for z in [-0.39, -0.24, 0.24, 0.39] {
            let at = |y, dz: f32| point(side * 0.365, y, z + dz);
            for y in [-0.05, 0.13, 0.31, 0.49] {
                m.tinted_quad(
                    [
                        at(y - 0.04, -0.035),
                        at(y - 0.04, 0.035),
                        at(y + 0.04, 0.035),
                        at(y + 0.04, -0.035),
                    ],
                    [0x93542f, 0x93542f, 0x582f20, 0x582f20],
                );
            }
        }
        // A tapered rain stain below one bolt, always down in world space.
        let z = if seed & 4 == 0 { -0.24 } else { 0.39 };
        let (start, end) = if upper { (0.36, 0.73) } else { (0.44, -0.18) };
        let stain = |y, dz: f32| point(side * 0.357, y, z + dz);
        m.tinted_quad(
            [
                stain(start, -0.035),
                stain(start, 0.035),
                stain(end, 0.01),
                stain(end, -0.01),
            ],
            [0x8d4325, 0x8d4325, worn, worn],
        );
    }
}

// Finish the existing viaduct shoulder, not the public sidewalk outside the
// roadway. The posts and mid-rail already come from scenery::base.
pub(super) fn inspection_path(m: &mut Mesh, a: Frame, b: Frame, side: f32) {
    let edge = |f: Frame| offset(f) * 0.5 + side * width(f);
    let (x, u) = (edge(a), edge(b));
    strip(m, a, b, x, u, -0.43, -0.43, -side * 0.84, 0., 0x676963);
    strip(m, a, b, x, u, -0.41, -0.41, -side * 0.07, 0., 0xce7732);
    m.beam(a.at(x, 0.97, 0.), b.at(u, 0.97, 0.), 0.08, 0.09, 0xdf8235);
    for i in 0..10 {
        let t = (i as f32 + 0.5) / 10.;
        let p = a.at(x, 0., 0.).lerp(b.at(u, 0., 0.), t);
        let z = a.f * 0.022;
        let inward = a.r * (-side * 0.84);
        let foot = p - a.up * 0.416;
        m.quad(
            foot - z,
            foot + z,
            foot + z + inward,
            foot - z + inward,
            0x979587,
        );
        let post = p + a.up * 0.2;
        let top = p + a.up * 0.95;
        m.quad(post - z, post + z, top + z, top - z, 0xc5682d);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::route::Route;
    use crate::scenery::{Atlas, Land, axis};

    #[test]
    fn both_directions_own_each_apex_once_and_leave_the_rail_envelope_clear() {
        let atlas = Atlas::default();
        let routes = Route::catalog();
        for dir in [-1, 1] {
            let route = routes
                .iter()
                .find(|r| r.code == "K3" && r.dir == dir)
                .unwrap();
            let south = route.stops.iter().find(|s| s.code == "336").unwrap();
            let land = Land {
                atlas: &atlas,
                samples: vec![route.sample(south.d - dir as f32 * 1300.)],
                campus: None,
                konkuk: None,
            };
            let mut bolts = 0;
            let mut paths = 0;
            for i in 0..140 {
                let d = south.d - dir as f32 * (1600. - 5. * i as f32);
                let (a, b) = (route.sample(d), route.sample(d + 5.));
                let mut mesh = Mesh::default();
                super::super::segment(&mut mesh, &land, a, b);
                for face in mesh.vertices.chunks_exact(4) {
                    let words: &[u32] = bytemuck::cast_slice(face);
                    let min = match words[6] {
                        0x93542f => {
                            bolts += 1;
                            4.58
                        }
                        0x676963 => {
                            paths += 1;
                            3.73
                        }
                        _ => continue,
                    };
                    for v in face {
                        let p = Vec3::from_array(v.position);
                        assert!((p - axis(a)).dot(a.r).abs() > min);
                    }
                }
            }
            // 60 panels have 61 nodes, including both portal feet.
            assert_eq!(bolts, 61 * 2 * 2 * 16);
            assert!((214..=218).contains(&paths));
        }
    }
}
