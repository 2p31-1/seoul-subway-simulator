use super::*;

// Trace a forward sightline through the finished coach, including trim that
// might accidentally cover an otherwise correctly tagged glass pane.
fn front_hit(mesh: &Mesh, indices: &[u32], x: f32, y: f32) -> Option<f32> {
    let position = |i: u32| {
        // The GPU vertex layout starts with three position floats.
        let bytes = bytemuck::bytes_of(&mesh.vertices[i as usize]);
        Vec3::from_array(bytemuck::pod_read_unaligned(&bytes[..12]))
    };
    indices
        .chunks_exact(3)
        .filter_map(|tri| {
            let [a, b, c] = [tri[0], tri[1], tri[2]].map(position);
            let u = b - a;
            let v = c - a;
            let p = glam::vec3(x, y, 0.) - a;
            let area = u.cross(v).z;
            if area == 0. {
                return None;
            }
            let s = p.cross(v).z / area;
            let t = u.cross(p).z / area;
            let z = a.z + s * u.z + t * v.z;
            (s >= 0. && t >= 0. && s + t <= 1. && z < -7.).then_some(z)
        })
        .max_by(f32::total_cmp)
}

#[test]
fn observation_windows_are_clear_only_on_driverless_leading_cars() {
    let routes = Route::catalog();
    for code in ["Kg", "Kl", "K2"] {
        let route = routes.iter().find(|r| r.code == code).unwrap();
        let mut mesh = Mesh::default();
        build(&mut mesh, code, route.color, false, route);
        let scale = body_scale(code);
        let hit = |indices: &[u32], x, y| front_hit(&mesh, indices, x * scale.x, y * scale.y);
        for x in [-0.87, 0.03, 0.87] {
            let opaque = hit(&mesh.indices, x, 2.61);
            let glass = hit(&mesh.glazing, x, 2.61);
            if code == "K2" {
                assert!(opaque.is_some_and(|z| z > -8.), "missing cab wall at {x}");
                assert!(glass.is_none());
            } else {
                assert_eq!(opaque, None, "{code} blocked pane at {x}");
                assert!(glass.is_some(), "{code} missing glass at {x}");
            }
        }
        for x in [-0.44, 0.44] {
            assert!(hit(&mesh.indices, x, 2.61).is_some(), "{code} pillar {x}");
            assert!(hit(&mesh.glazing, x, 2.61).is_none());
        }
        // Kg has a lower sill than Kl.
        assert_eq!(hit(&mesh.glazing, 0.03, 2.1).is_some(), code == "Kg");

        let mut trailer_mesh = Mesh::default();
        trailer(&mut trailer_mesh, code, route.color, false);
        assert!(front_hit(&trailer_mesh, &trailer_mesh.indices, 0.03, 2.61).is_some());
        assert!(front_hit(&trailer_mesh, &trailer_mesh.glazing, 0.03, 2.61).is_none());
    }
}

#[test]
fn motor_positions_match_formation_masks() {
    for (code, expected) in [
        ("K4", "TMMTMMTMMT"),
        ("K2", "TMMTMTTMMT"),
        ("K5M", "TMMTTMMT"),
        ("K9X", "TMMTMT"),
        ("K2S", "TMMT"),
        ("Kl", "MM"),
    ] {
        let cars = expected.len();
        let actual: String = (0..cars)
            .map(|j| if motor(code, cars, j) { 'M' } else { 'T' })
            .collect();
        assert_eq!(actual, expected, "{code}");
    }
}

#[test]
fn transparent_side_windows_per_car() {
    // Measure a pane independently of the surrounding trim and body geometry.
    let mut pane = Mesh::default();
    let panel = Plane::new(Vec3::ZERO, Vec3::X, Vec3::Y);
    panel.rect(&mut pane, 0., 0., 0., 1., 1., crate::mesh::TRAIN_GLASS);
    assert!(!pane.glazing.is_empty());

    // Per side: door leaves, windows between doors, windows at each passenger end.
    // The leading car has an opaque crew door instead of the first passenger end.
    for (code, leaves, between, end) in [
        ("K2", 8, 3, 1),
        ("Ko", 3, 4, 2),
        ("KeX", 4, 7, 2),
        ("Kl", 4, 4, 3),
    ] {
        let f = model(code, 0);
        for cab in [true, false] {
            let mut mesh = Mesh::default();
            sides(&mut mesh, &f, code, cab);
            let (moving, _) = leaves::build(code, 0);
            assert_eq!(moving.glazing.len(), 2 * leaves * pane.glazing.len());
            let windows = 2 * (leaves + between + if cab { end } else { 2 * end });
            assert_eq!(
                mesh.glazing.len() + moving.glazing.len(),
                windows * pane.glazing.len(),
                "{code} cab={cab}: expected {windows} transparent panes"
            );
        }
    }
}
