use super::*;

fn corridor(atlas: &Atlas, start: i32, tunnel: bool) -> Land<'_> {
    Land {
        atlas,
        campus: None,
        konkuk: None,
        samples: (start..=start + 80)
            .step_by(20)
            .map(|z| Frame {
                p: Vec3::new(-256., 3., z as f32),
                f: Vec3::NEG_Z,
                r: Vec3::X,
                up: Vec3::Y,
                tunnel,
                gap: 0.,
                side: 1.,
                wire: 0.,
                limit: 0.,
                grade: 0.,
            })
            .collect(),
    }
}

#[test]
fn overlapping_windows_preserve_shared_terrain_geometry_and_tint() {
    let atlas = Atlas::default();
    let window = |start| {
        let mut mesh = Mesh::default();
        terrain(
            &mut mesh,
            &corridor(&atlas, start, false),
            Vec3::new(-256., 0., start as f32),
            Vec3::new(-224., 0., start as f32 + 64.),
        );
        assert_eq!(mesh.vertices.len(), 8);
        mesh
    };
    let first = window(-96);
    let next = window(-64);
    // The second 32 m cell becomes the first, with a different sampling origin.
    assert_eq!(
        bytemuck::cast_slice::<_, u8>(&first.vertices[4..]),
        bytemuck::cast_slice::<_, u8>(&next.vertices[..4]),
    );
}

#[test]
fn tunnel_hides_nearby_buildings_but_not_the_far_side_of_the_block() {
    let atlas = Atlas::default();
    let visible = |tunnel, x| {
        let mut mesh = Mesh::default();
        building(
            &mut mesh,
            &corridor(&atlas, -80, tunnel),
            &[x, -40., 8., 8., 0., 12., 0., 4.],
        );
        !mesh.indices.is_empty()
    };
    assert!(visible(false, -217.));
    assert!(!visible(true, -217.));
    assert!(visible(true, -216.));
}

#[test]
fn negative_tiles_include_lower_edges_and_exclude_upper_edges() {
    assert_eq!(tile(-250.01, -500.01), (-2, -3));
    assert_eq!(tile(-250., -500.), (-1, -2));
    assert_eq!(tile(-0.01, -250.01), (-1, -2));
    assert_eq!(tile(0., -250.), (0, -1));
}
