use super::*;
use glam::{Vec2, Vec3Swizzles};

fn points(face: &[crate::mesh::Vertex]) -> [Vec3; 4] {
    std::array::from_fn(|i| Vec3::from_slice(bytemuck::cast_slice(std::slice::from_ref(&face[i]))))
}

// Check entire projected faces, including a column straddling a segment seam
// without any of its corners inside the asphalt quad.
fn overlaps(a: [Vec2; 4], b: [Vec2; 4]) -> bool {
    for polygon in [a, b] {
        for i in 0..4 {
            let normal = (polygon[(i + 1) % 4] - polygon[i]).perp();
            let span = |p: [Vec2; 4]| {
                let dots = p.map(|v| normal.dot(v - a[0]));
                (
                    dots.into_iter().fold(f32::INFINITY, f32::min),
                    dots.into_iter().fold(f32::NEG_INFINITY, f32::max),
                )
            };
            let (lo, hi) = span(a);
            let (min, max) = span(b);
            if hi < min || max < lo {
                return false;
            }
        }
    }
    true
}

#[test]
fn neungdong_approach_stays_above_rendered_terrain_through_the_crossing() {
    let atlas = Atlas::load();
    for route in Route::catalog().iter().filter(|r| r.code == "K2") {
        let stop = route.stops.iter().find(|s| s.code == "212").unwrap();
        let land = Land {
            atlas: &atlas,
            samples: (-35..=35)
                .map(|i| route.sample(stop.d + i as f32 * 20.))
                .collect(),
            campus: None,
            konkuk: Some(route.sample(stop.d)),
        };
        let mut links = 0;
        for Row(row) in &atlas.roads[&(32, 11)] {
            if row[9] != 2685. || !(2920. ..2964.).contains(&row[1]) {
                continue;
            }
            links += 1;
            let mut mesh = Mesh::default();
            road(&mut mesh, &land, row);
            let [a, b, c, d] = points(&mesh.vertices[..4]);
            for i in 0..=40 {
                let t = i as f32 / 40.;
                for lateral in [0., 0.5, 0.875, 1.] {
                    let p = a.lerp(b, t).lerp(d.lerp(c, t), lateral);
                    assert!(p.y > street_trees::surface(&land, p) + 0.05, "{p:?}");
                }
            }
            // The 6 m crossing must carry the same footway as its neighbours.
            let top = mesh
                .vertices
                .chunks_exact(4)
                .find(|face| {
                    let v: [u32; 7] = bytemuck::cast(face[0]);
                    v[6] == TILE | 0xbab3a6 && points(face).iter().all(|p| p.y > a.y + 0.13)
                })
                .unwrap_or_else(|| panic!("missing footway: {row:?}"));
            let along = (c - d).normalize();
            let bounds = points(top).map(|p| (p - d).dot(along));
            if row[1] > 2926. {
                assert!(bounds.into_iter().fold(0., f32::max) >= d.distance(c) - 0.27);
            }
            if row[1] < 2927. {
                assert!(bounds.into_iter().fold(f32::INFINITY, f32::min) <= 0.27);
            }
        }
        assert_eq!(links, 3);
    }
}

#[test]
fn platform_piers_clear_all_three_konkuk_roads() {
    let (roads, _): (Rows<16>, serde::de::IgnoredAny) =
        serde_json::from_slice(&bytes("seoul-streets.bin")).unwrap();
    let atlas = Atlas {
        terrain: index(read("seoul-dem.bin")),
        roads: index(roads),
        ..Atlas::default()
    };
    let mut directions = 0;
    for route in Route::catalog().iter().filter(|r| r.code == "K2") {
        let stop = route.stops.iter().find(|s| s.code == "212").unwrap();
        let site = route.sample(stop.d);
        let land = Land {
            atlas: &atlas,
            samples: (-12..=12)
                .map(|i| route.sample(stop.d + i as f32 * 20.))
                .collect(),
            campus: None,
            konkuk: Some(site),
        };
        let mut pavement = Vec::new();
        // The three parallel roads and the links at either end of the station.
        for id in [
            3694, 5492, 7942, 4437, 3930, 5285, 5090, 6791, 6046, 1381, 741,
        ] {
            let before = pavement.len();
            for Row(row) in atlas.roads[&(31, 11)].iter().chain(&atlas.roads[&(32, 11)]) {
                if row[9] as i32 != id {
                    continue;
                }
                let mut mesh = Mesh::default();
                road(&mut mesh, &land, row);
                assert!(!mesh.indices.is_empty(), "missing road {row:?}");
                let asphalt = points(&mesh.vertices[..4]).map(|v| v.xz());
                assert!(
                    asphalt[0].distance(asphalt[3]) >= 5.99,
                    "narrow road {row:?}"
                );
                // The short end overlaps extend along the road only. Neither
                // end may move sideways to make the supports fit.
                let start = Vec2::new(row[0], row[1]);
                let end = Vec2::new(row[2], row[3]);
                let normal = (end - start).normalize().perp();
                for (a, b, point) in [(0, 3, start), (1, 2, end)] {
                    let delta = (asphalt[a] + asphalt[b]) * 0.5 - point;
                    assert!(delta.dot(normal).abs() < 0.002, "shifted road {row:?}");
                }
                if matches!(id, 3694 | 5492 | 7942) {
                    // Two edge lines and the lane divider follow the pavement.
                    assert!(mesh.vertices.len() >= 16);
                }
                pavement.push((id, asphalt));
            }
            assert!(pavement.len() > before, "missing fixture {id}");
        }
        // build() places piers every eighth 5 m span. Include the first
        // off-platform support over the east junction at about 109 m.
        for i in ((stop.d - 110.) / 40.).ceil() as i32..=((stop.d + 110.) / 40.).floor() as i32 {
            let d = i as f32 * 40.;
            let f = route.sample(d);
            let mut mesh = Mesh::default();
            let station = (stop.d - d - 2.5).abs() <= stop.length * 0.5;
            pier(&mut mesh, &land, f, false, station);
            let ground = land.ground(axis(f).x, axis(f).z);
            let mut grounded = false;
            for face in mesh.vertices.chunks_exact(4).map(points) {
                if face.iter().all(|v| v.y > ground + 4.5) {
                    continue;
                }
                grounded |= face.iter().any(|v| v.y <= ground);
                for &(id, asphalt) in &pavement {
                    assert!(
                        !overlaps(face.map(|v| v.xz()), asphalt),
                        "pier at {d} m ({:?}) overlaps road {id}",
                        axis(f)
                    );
                }
            }
            assert!(grounded, "no grounded support at {d}");
        }
        directions += 1;
    }
    assert_eq!(directions, 2);
}
