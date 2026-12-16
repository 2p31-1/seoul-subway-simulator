//! Geomdan Oryu, viewed from the open north frontage (Commons Q20823454
//! GeomdanOryu Station Panorama). The stair pair meets at the east lift.
use super::{CAST, Frame, Land, Mesh, REFLECT, Route, Stop, Vec3, block};
use crate::mesh::GLASS;

const PANEL: u32 = 0xb9bcc8;
const FRAME: u32 = 0x747f88;
const PANE: u32 = REFLECT | 0x73939f;

pub(super) fn station(m: &mut Mesh, route: &Route, stop: &Stop, land: &Land) {
    if route.code != "Kb" || stop.code != "I201" {
        return;
    }
    let rail = route.sample(stop.d);
    if !land.raised(rail) {
        return;
    }

    // The two stopping points are 70 m apart. Use their midpoint for the
    // track axis, not the centroid of the 79 x 19 m GIS building (which
    // includes the entrance). Local +z points to Wanggil, +x south.
    let f = Frame {
        p: Vec3::new(-30948.25, rail.p.y, -3217.65),
        f: Vec3::new(0.974, 0., 0.227).normalize(),
        r: Vec3::new(-0.227, 0., 0.974).normalize(),
        up: Vec3::Y,
        ..rail
    };
    let base = |x, z| {
        let p = f.at(x, 0., z);
        land.ground(p.x, p.z) - p.y
    };
    // Only ~6 m separate the exported rail and DEM. Compress the suspended
    // hall vertically, leaving an open undercroft and the road to the south.
    block(m, f, [0., -1.7, 0.], [19., 2.6, 79.], PANEL);
    block(m, f, [0., -3.14, 0.], [18.8, 0.28, 63.], FRAME);
    for z in [-32., -12., 12., 32.] {
        for x in [-6., 6.] {
            let y = base(x, z) - 0.35;
            block(
                m,
                f,
                [x, (y - 3.) / 2., z],
                [1.4, -3. - y, 2.],
                CAST | 0xaba9a5,
            );
        }
    }

    for side in [-1., 1.] {
        let x = side * 9.69;
        block(m, f, [x, -0.57, 0.], [0.34, 4.86, 79.], PANEL);
        block(m, f, [x, 2., 0.], [0.43, 0.28, 80.], FRAME);
        for y in [3.4, 4.68, 5.84] {
            block(m, f, [x, y, 0.], [0.11, 0.09, 81.], FRAME);
        }
        for i in -10..10 {
            let z = i as f32 * 4.;
            let pane = |y, t| f.at(x, y, t);
            m.quad(
                pane(2.14, z),
                pane(5.9, z),
                pane(5.9, z + 4.),
                pane(2.14, z + 4.),
                GLASS | 0x9fbcc5,
            );
            block(m, f, [x, 4., z], [0.13, 3.9, 0.13], FRAME);
        }
        // Rolled eaves above the existing flat platform canopies.
        let arc = |i: i32, z| {
            let t = i as f32 * std::f32::consts::FRAC_PI_2 / 6.;
            f.at(side * (8. + 2. * t.cos()), 5.85 + 1.55 * t.sin(), z)
        };
        for i in 0..6 {
            m.quad(
                arc(i, -41.),
                arc(i, 41.),
                arc(i + 1, 41.),
                arc(i + 1, -41.),
                0xdce0e2,
            );
            for z in (-40..=40).step_by(4) {
                m.beam(arc(i, z as f32), arc(i + 1, z as f32), 0.06, 0.07, 0xb3bbc0);
            }
        }
    }
    block(m, f, [0., 7.31, 0.], [16., 0.18, 82.], 0xdce0e2);

    // Trapezoidal curtain wall with clipped lower corners.
    let sill = |z: f32| -2.68 + (z.abs() - 9.).max(0.) * 0.46;
    let glass = |z, y| f.at(-9.89, y, z);
    for i in -12..12 {
        let z = i as f32 * 1.5;
        let end = z + 1.5;
        m.quad(
            glass(z, sill(z)),
            glass(z, 1.62),
            glass(end, 1.62),
            glass(end, sill(end)),
            PANE,
        );
        m.beam(glass(z, sill(z)), glass(z, 1.62), 0.075, 0.075, FRAME);
    }
    for y in [-2., -0.8, 0.4, 1.62] {
        let span = 9. + (y + 2.68) / 0.46;
        block(m, f, [-9.93, y, 0.], [0.08, 0.07, span * 2.], FRAME);
    }
    for (x, z, bottom, top) in [
        (-10.6, -2., -3., 8.),
        (-14., 18., base(-14., 18.) - 0.3, 1.),
    ] {
        let mid = (bottom + top) / 2.;
        let h = top - bottom;
        block(m, f, [x, mid, z], [2.7, h, 3.4], PANE);
        for dz in [-1.63, 0., 1.63] {
            block(m, f, [x - 1.36, mid, z + dz], [0.15, h, 0.13], PANEL);
        }
        block(m, f, [x, top - 0.45, z], [2.9, 0.9, 3.6], PANEL);
        for i in 0..4 {
            block(
                m,
                f,
                [x - 1.47, top - 0.25 - i as f32 * 0.14, z],
                [0.08, 0.06, 2.8],
                FRAME,
            );
        }
    }

    // Covered flights, a continuous upper landing and short level exit hoods.
    for z in [11., 25.] {
        let y = base(-11.6, z) - 0.3;
        block(
            m,
            f,
            [-11.6, (y - 2.) / 2., z],
            [0.6, -2. - y, 0.6],
            CAST | 0xa8a69d,
        );
    }
    let east = base(-11.6, 44.);
    let west = base(-11.6, -10.);
    let path = [
        (-13., west),
        (-8., west),
        (10., -2.25),
        (27., -2.25),
        (41., east),
        (48., east),
    ];
    for pair in path.windows(2) {
        let [(a, y), (b, h)] = [pair[0], pair[1]];
        let at = |x, rise, t| f.at(x, y + (h - y) * t + rise, a + (b - a) * t);
        for (rise, depth) in [(0.24, 0.95), (2.36, 0.28)] {
            m.beam(at(-11.6, rise, 0.), at(-11.6, rise, 1.), 3.4, depth, PANEL);
        }
        let n = ((b - a) / 1.4).ceil() as i32;
        for x in [-13.2, -10.] {
            m.quad(
                at(x, 0.7, 0.),
                at(x, 2.25, 0.),
                at(x, 2.25, 1.),
                at(x, 0.7, 1.),
                GLASS | 0x839fa8,
            );
            for i in 0..=n {
                let t = i as f32 / n as f32;
                m.beam(at(x, 0.67, t), at(x, 2.27, t), 0.09, 0.09, FRAME);
            }
        }
    }
}
