use super::{Mesh, Plane, SIDES, Vec3, WHITE, family, v};

pub(super) fn accessibility(m: &mut Mesh, code: &str, cab: bool, doors: &[f32]) {
    let code = family(code);
    let (Some(&first), Some(&last)) = (doors.first(), doors.last()) else {
        return;
    };
    if matches!(code, "Ko" | "KeX") {
        return;
    }

    // Match the end benches: allow for the jamb, both cheeks and one place.
    let front = if cab { -7.96 } else { -9.66 };
    for (wall, door, inward) in [(front, first, 1.), (9.66, last, -1.)] {
        if (door - wall) * inward < 0.86 + 0.10 + 0.40 {
            continue;
        }
        for side in SIDES {
            if (code == "Kj" && side * wall < 0.) || (code == "Kp" && side > 0.) {
                continue;
            }
            // On the end partition, between the door frame and vertical trim.
            let origin = v(side * 1.15, 2.55, wall + inward * 0.004);
            plaque(m, Plane::new(origin, inward * Vec3::X, Vec3::Y));
        }
    }
}

fn plaque(m: &mut Mesh, p: Plane) {
    p.plate(m, 0., 0., 0., 0.32, 0.17, 0.016, 0x195699);
    // Coordinates in millimetres on the face of the plaque.
    let point = |x: f32, y: f32| p.at(x * 0.001, y * 0.001, 0.002);
    let strip = |m: &mut Mesh, a, b, c, d| {
        let at = |(x, y)| point(x, y);
        m.quad(at(a), at(b), at(c), at(d), WHITE);
    };

    // Open the wheel at the rider's knee.
    let rim = |i: i32, r: f32| {
        let (s, c) = (115. + 16. * i as f32).to_radians().sin_cos();
        point(-94. + r * c, -26. + r * s)
    };
    for i in 0..14 {
        m.quad(
            rim(i, 39.),
            rim(i + 1, 39.),
            rim(i + 1, 29.),
            rim(i, 29.),
            WHITE,
        );
    }
    p.disc(m, -0.095, 0.052, 0.002, 0.014, WHITE, 12);
    strip(m, (-95., -7.), (-80., -7.), (-88., 33.), (-103., 33.));
    strip(m, (-83.4, 10.), (-53., 10.), (-53., 20.), (-85.4, 20.));
    strip(m, (-80., -7.), (-55., -7.), (-46., 6.), (-82.6, 6.));
    strip(m, (-36., -53.), (-28., -38.), (-46., 6.), (-55., -7.));
    strip(m, (-36., -53.), (-14., -44.), (-18., -34.), (-28., -38.));

    // A stooped passenger leaning on a walking stick.
    p.disc(m, 0.084, 0.052, 0.002, 0.014, WHITE, 12);
    strip(m, (39., -9.), (57., -9.), (77.5, 32.), (61., 37.));
    strip(m, (57., -9.), (87., -9.), (87., 2.), (62.5, 2.));
    strip(m, (39., -9.), (27., -62.), (40., -62.), (57., -9.));
    strip(m, (74., -9.), (74., -62.), (87., -62.), (87., -9.));
    strip(m, (67.5, 12.), (92., 5.), (98., 15.), (72.5, 22.));
    strip(m, (92., 5.), (121., 5.), (121., 15.), (98., 15.));
    strip(m, (111., -62.), (118., -62.), (118., 5.), (111., 5.));
}
