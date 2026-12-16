use super::*;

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
            let windows = 2 * (leaves + between + if cab { end } else { 2 * end });
            assert_eq!(
                mesh.glazing.len(),
                windows * pane.glazing.len(),
                "{code} cab={cab}: expected {windows} transparent panes"
            );
        }
    }
}
