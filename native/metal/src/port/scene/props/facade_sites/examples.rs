//! The samples include only the host fragments required to inspect each
//! fitting by itself. They are never instantiated in a route.
use super::unplaced::Study;
use super::{Batch, Frame, Lod, Vector3, Villa, cable, distribution_wrap, drum, homes, overhead, singil, unplaced};
use crate::{geom::v3, js};

#[derive(Clone, Copy, Debug)]
pub(crate) enum Example {
    Mast,
    Arm,
    Pot,
    Coil,
    Condenser,
    Pipe,
    Tank,
    Stairhead,
    Garden,
    Boundary,
    Study(Study),
}

impl Example {
    pub(crate) const ALL: [Self; 18] = [
        Self::Mast,
        Self::Arm,
        Self::Pot,
        Self::Coil,
        Self::Study(Study::Switch),
        Self::Condenser,
        Self::Pipe,
        Self::Study(Study::Meters),
        Self::Study(Study::Window),
        Self::Study(Study::Balcony),
        Self::Tank,
        Self::Stairhead,
        Self::Study(Study::Dish),
        Self::Study(Study::Entry),
        Self::Study(Study::Low),
        Self::Study(Study::Stairs),
        Self::Garden,
        Self::Boundary,
    ];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Mast => "E2-Mast",
            Self::Arm => "E2-Arm",
            Self::Pot => "E3-Pot",
            Self::Coil => "E3-Loop",
            Self::Study(Study::Switch) => "E3-Switch",
            Self::Condenser => "F2-Condenser",
            Self::Pipe => "F2-Pipe",
            Self::Study(Study::Meters) => "F2-Meters",
            Self::Study(Study::Window) => "F3-Window",
            Self::Study(Study::Balcony) => "F3-Balcony",
            Self::Tank => "F4-Tank",
            Self::Stairhead => "F4-Stairhead",
            Self::Study(Study::Dish) => "F4-Dish",
            Self::Study(Study::Entry) => "F5-Entry",
            Self::Study(Study::Low) => "F5-Low",
            Self::Study(Study::Stairs) => "F5-Stairs",
            Self::Garden => "F5-Garden",
            Self::Boundary => "F5-Boundary",
        }
    }

    pub(crate) fn budget(self) -> usize {
        match self {
            Self::Mast | Self::Arm | Self::Pot | Self::Coil | Self::Study(Study::Switch) | Self::Garden | Self::Boundary => 1500,
            _ => 600,
        }
    }
}

pub(crate) fn sample(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, example: Example) -> Vector3 {
    let f = Frame::new(b, p, yaw);
    let offset = |y| Frame::new(b, f.at(0., y, 0.), yaw);
    match example {
        Example::Garden => {
            singil::white(&f, lod);
            v3(4.55, 1.68, 0.49)
        }
        Example::Boundary => {
            singil::boundary(&f, lod);
            v3(6.72, 2.82, 4.12)
        }
        Example::Study(kind) => unplaced::model(b, p, yaw, seed, lod, kind),
        Example::Mast => {
            let f = offset(-2.15);
            drum(&f, 0., 5.15, 0., 0.322, 6., 0x99978c);
            f.block(0., 2.55, 0.185, 0.17, 0.31, 0.024, 0xe4e4de);
            f.block(0., 2.63, 0.199, 0.155, 0.057, 0.014, 0x286596);
            overhead::steps(&f, lod);
            v3(0.69, 6.01, 0.4)
        }
        Example::Arm => {
            let f = offset(-10.2);
            drum(&f, 0., 10.95, 0., 0.23, 1.5, 0x99978c);
            f.block(0., 11.7 * 0.96, 0., 0.109, 0.109, 2.3, 0x737675);
            for z in [-1., -0.25, 1.] {
                drum(&f, 0., 11.7 * 0.975, z, 0.134, 0.32, 0x675447);
                if lod == Lod::Near {
                    drum(&f, 0., 11.7 * 0.984, z, 0.172, 0.077, 0x747671);
                }
            }
            if lod == Lod::Near {
                for z in [-0.86, 0.86] {
                    cable(&f, &[[0., 11.7 * 0.96, z], [0., 11.7 * 0.885, 0.]], 0.065, 0x737675);
                }
            }
            overhead::insulators(&f, lod);
            v3(0.26, 1.51, 2.32)
        }
        Example::Pot => {
            let f = offset(0.68);
            drum(&f, 0., 0., 0., 0.554, 0.798, 0x9ea49c);
            for y in [-0.363, 0.035, 0.374] {
                drum(&f, 0., y, 0., 0.59, 0.058, 0x828983);
            }
            drum(&f, 0., 0.562, 0., 0.112, 0.26, 0x534637);
            overhead::pot(&f, lod, if seed & 1 == 0 { -1. } else { 1. });
            v3(0.69, 1.41, 0.83)
        }
        Example::Coil => {
            let f = offset(-5.81);
            f.block(0., 11.7 * 0.533, 0.28, 0.38, 0.47, 0.24, 0xb3b7b3);
            f.block(0., 11.7 * 0.553, 0.284, 0.4, 0.045, 0.26, 0x787e77);
            let mut points = [[0.; 3]; 11];
            for (i, v) in points.iter_mut().enumerate() {
                let (s, c) = js::sin_cos(i as f64 * js::PI / 5.);
                *v = [0.42 + 0.304 * s, 11.7 * 0.552 + 0.304 * c, 0.32];
            }
            cable(&f, &points, 0.039, 0x27282a);
            overhead::telecom(&f, lod);
            v3(0.98, 1., 0.33)
        }
        Example::Condenser => {
            let f = offset(0.543);
            f.block(0., 0., 0.22, 0.85, 0.6, 0.34, 0xd2d3cc);
            homes::condenser(&f, lod);
            v3(1.03, 0.88, 0.44)
        }
        Example::Pipe => {
            homes::downpipe(&f, lod, 3.2);
            v3(0.19, 3.26, 0.4)
        }
        Example::Tank => {
            f.block(0., 0.95, 0., 1.6, 1.5, 1.6, 0x9fb0b8);
            homes::tank(&f, lod);
            v3(1.69, 1.85, 1.92)
        }
        Example::Stairhead => {
            f.block(0., 1.2, -1.5, 3., 2.4, 3., 0x8d6353);
            homes::stairhead(&f, lod);
            v3(3.25, 2.52, 3.58)
        }
    }
}

#[test]
fn pole_fittings_keep_host_reflectors_on_unwrapped_supports() {
    for (x, z, seed, wrap) in [
        (-5198.5, 5570.5, 336872, true),
        (-5162.6, 5587.7, 341393, true),
        (3173.5, -6029.7, 529029, true),
        (3134.3, -6035.8, 532405, true),
        (8419.4, -3585.4, 123096, false),
        (8599., -3451.4, 151611, false),
    ] {
        let b = crate::scene::storefronts::testing::batch();
        let p = v3(x, 7.3, z);
        assert_eq!(distribution_wrap(&b, p, 0.48, seed), wrap);
        assert_eq!(overhead::pot_site(x, z), seed % 5 == 1);
        let m = b.finish();
        for (near, far) in [(0., 25.), (25., 80.)] {
            assert!(
                m.draws
                    .iter()
                    .any(|d| { d.range.as_ref().is_some_and(|r| r.near == near && r.far == far && r.center == p) })
            );
        }
        let b = crate::scene::storefronts::testing::batch();
        assert!(!distribution_wrap(&b, v3(x + 0.1, 7.3, z), 0.48, seed));
        assert!(b.finish().draws.is_empty());
    }
}

#[test]
fn grille_matches_existing_floor_and_tank_draw_order() {
    for (metres, width, table) in [
        (3098, 11., &[(1, -1.209), (6, -0.553), (7, -1.593), (8, 2.810)][..]),
        (3156, 10., &[(2, -2.048), (7, -1.537), (8, 1.534)]),
        (3230, 12., &[(1, 3.392), (4, -3.073), (7, 2.132)]),
        (3262, 10., &[(3, 1.795), (5, 0.377), (7, -2.894)]),
        (3294, 10., &[(7, -0.696), (8, 1.361)]),
        (3768, 24., &[(2, -1.085), (5, 0.879), (6, -6.584)]),
    ] {
        let mut v = Villa {
            foot: v3(0., 0., 0.),
            yaw: 0.,
            width,
            height: 0.,
            depth: 9.,
            metres,
        };
        for n in 1..=8 {
            v.height = 0.4 + 2.8 * f64::from(n);
            let mut actual = Vec::new();
            homes::outdoor_units(&v, |x, y| actual.push((x, y)));
            let rows = table.iter().filter(|(floor, _)| *floor <= n);
            assert_eq!(actual.len(), rows.clone().count(), "house {metres} floors {n}");
            for ((u, y), &(floor, target)) in actual.into_iter().zip(rows) {
                assert!((u - target).abs() < 0.001, "house {metres} floor {floor} offset {u}");
                assert!((y - (0.9 + 2.8 * f64::from(floor - 1))).abs() < 1e-8);
            }
        }
    }
}
