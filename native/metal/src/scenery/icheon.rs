use super::{CAST, GRAIN, GROUND, Land, Mesh, REFLECT, Route, Stop, building_axes, inscription};
use glam::Vec3;

pub(super) fn landmark(m: &mut Mesh, route: &Route, stop: &Stop, land: &Land) {
    if route.code != "Kh" || stop.code != "K417" {
        return;
    }

    // The two surveyed rails run east at z=33490.7 and 33494.3. Keep the
    // fill fixed between them even when the simulated track spacing differs.
    let rail = route.sample(stop.d).p.y;
    let (east, south) = building_axes(-7.);
    let centre = Vec3::new(41033.8, rail, 33492.5);
    for side in [-1., 1.] {
        let section = |d: f32| {
            let p = centre + east * d;
            let taper = ((125. - d.abs()) / 75.).clamp(0., 1.);
            let shoulder = p + south * side * (4.6 + 5.2 * taper) - Vec3::Y * 0.73;
            let mut toe = shoulder + south * side * 9.;
            toe.y = land.ground(toe.x, toe.z).min(shoulder.y) - 1.;
            let drop = Vec3::Y * (shoulder.y - toe.y) * (1. - taper);
            [p - Vec3::Y * 0.73 - drop, shoulder - drop, toe]
        };
        let mut a = section(-125.);
        for i in -24..=25 {
            let b = section(i as f32 * 5.);
            m.quad(a[0], b[0], b[1], a[1], GROUND | 0x897960);
            m.quad(a[1], b[1], b[2], a[2], GROUND | 0x829057);
            a = b;
        }
    }

    // seoul-buildings: 93 × 44 m parcel on the north side of the line.
    // The low east wing and the pot-shaped west hall share a gold cornice.
    let (x, z) = building_axes(-21.);
    let base = Vec3::new(41055., rail - 6., 33456.);
    let at = |u, y, v| base + x * u + Vec3::Y * y + z * v;
    let mut part = |u, y, v, w, h, l, colour| {
        m.cuboid(at(u, y, v), x, Vec3::Y, z, Vec3::new(w, h, l), colour);
    };
    part(11., 0., 1., 70., 10., 30., CAST | 0xd6c49d);
    part(11., 5.3, 1., 71., 0.65, 31., 0xc08a47);
    for side in [-1., 1.] {
        part(5., 2.8, 1. + side * 15., 40., 2.9, 0.2, REFLECT | 0x31585c);
        for i in -7..=7 {
            part(
                5. + i as f32 * 2.7,
                2.8,
                1. + side * 15.12,
                0.1,
                3.,
                0.1,
                0x848686,
            );
        }
    }
    for i in 0..15 {
        part(32., 5.8 + i as f32 * 0.27, -9., 13., 0.1, 0.15, 0x8c9493);
    }
    inscription(
        m,
        "이천역",
        at(32., 8.2, -9.15),
        -x,
        Vec3::Y,
        11.,
        2.3,
        0x123470,
    );
    inscription(
        m,
        "Icheon Station",
        at(32., 6.4, -9.15),
        -x,
        Vec3::Y,
        11.,
        0.78,
        0x123470,
    );

    let profile = [
        (-5., 16., CAST | 0xcdbb9a),
        (5., 16., 0xbd8845),
        (5.65, 16., GRAIN | 0xb1bfb0),
        (9., 15., GRAIN | 0xb8c4b5),
        (13., 13.4, GRAIN | 0xc0c9b7),
        (16., 11.7, 0xd6d5b9),
        (17., 10.4, 0xe2dfc5),
        (17.6, 8., 0xe2dfc5),
        (17.6, 0., 0),
    ];
    for i in 0..96 {
        let point = |j, (y, r, _)| {
            let (sin, cos) = (std::f32::consts::TAU * j as f32 / 96.).sin_cos();
            at(-29. + r * cos, y, r * sin)
        };
        for (band, pair) in profile.windows(2).enumerate() {
            // Stagger the narrow recessed lights on the two sloping tiers.
            let slit = (band == 3 && i % 8 == 4) || (band == 4 && i % 8 == 0);
            m.quad(
                point(i + 1, pair[0]),
                point(i, pair[0]),
                point(i, pair[1]),
                point(i + 1, pair[1]),
                if slit { REFLECT | 0x233e45 } else { pair[0].2 },
            );
        }
    }
}
