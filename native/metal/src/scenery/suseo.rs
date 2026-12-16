//! GTX-A island platform, based on Commons: 20240330 gtx 수서역 승강장.jpg.

use super::{
    Frame, GRANITE, LIT, Mesh, REFLECT, Route, STEEL, Stop, block, circle_column, hanging_sign,
    inscription, level, offset, strip,
};

const FLOOR: f32 = 1.13;
const CEILING: f32 = 4.62;
const PURPLE: u32 = 0xb969a1;

fn pillar(m: &mut Mesh, f: Frame, x: f32) {
    circle_column(m, f, x, FLOOR, 0.62, 0.09, REFLECT | STEEL);
    circle_column(
        m,
        f,
        x,
        FLOOR + 0.09,
        0.63,
        CEILING - FLOOR - 0.09,
        0xf5f1ec,
    );
    // Horizontal joints between the five white ceramic courses.
    for i in 1..5 {
        let y = FLOOR + 0.09 + (CEILING - FLOOR - 0.09) * i as f32 / 5.;
        circle_column(m, f, x, y, 0.635, 0.014, 0x827e7b);
    }
}

fn ceiling(m: &mut Mesh, a: Frame, b: Frame, mid: f32, half: f32) {
    // Leave the higher tunnel roof above the contact wires. Only the
    // passenger space between the two screen walls has a dropped ceiling.
    level(m, a, b, mid - half, mid + half, CEILING, 0xd5d0cb);
    let seam = 0x625f60;
    for i in -3..=3 {
        let x = mid + half * i as f32 / 4.;
        level(m, a, b, x - 0.009, x + 0.009, CEILING - 0.008, seam);
    }
    for i in 0..4 {
        let z = i as f32 * 1.25;
        let p = |x, dz| a.at(mid + x, CEILING - 0.01, z + dz);
        m.quad(
            p(-half, 0.),
            p(half, 0.),
            p(half, 0.016),
            p(-half, 0.016),
            seam,
        );
    }
    for s in [-1., 1.] {
        let x = mid + s * half * 0.625;
        block(m, a, [x, CEILING - 0.02, 1.875], [0.98, 0.05, 0.41], STEEL);
        block(
            m,
            a,
            [x, CEILING - 0.05, 1.875],
            [0.92, 0.02, 0.36],
            LIT | 0xfffaf5,
        );
        circle_column(
            m,
            a,
            mid + s * half * 0.875,
            CEILING - 0.05,
            0.1,
            0.05,
            STEEL,
        );
    }
}

/// Replaces the generic station only for the southern GTX-A service.
pub(super) fn station(m: &mut Mesh, route: &Route, stop: &Stop) -> bool {
    if route.code != "KoS" || stop.code != "X108" {
        return false;
    }
    let start = stop.d - stop.length * 0.5;
    let bays = (stop.length / 5.).round() as usize;
    for i in 0..bays {
        let d = start + i as f32 * 5.;
        let a = route.sample(d);
        let b = route.sample(d + 5.);
        let mid = offset(a) * 0.5;
        let half = a.gap * 0.5 - 1.61;
        let outer = a.gap * 0.5 + 3.4;
        level(m, a, b, mid - outer, mid + outer, 6.89, 0x777572);
        level(m, a, b, mid - half, mid + half, FLOOR, GRANITE | 0xeeeae6);
        ceiling(m, a, b, mid, half - 0.16);
        if i % 2 == 1 {
            pillar(m, a, mid);
            block(
                m,
                a,
                [mid, FLOOR + 0.004, 0.],
                [half * 2., 0.01, 0.24],
                0x827f81,
            );
        }
        if i % 4 == 0 {
            hanging_sign(m, route, stop, a, mid, 3.84, false);
        }
        if i == 0 || i + 1 == bays {
            let end = if i == 0 { a } else { b };
            block(m, end, [mid, 3.2, 0.], [2. * half, 7.4, 0.16], 0xd9d6d3);
        }
        for s in [-1., 1.] {
            let wall = mid - s * outer;
            strip(m, a, b, wall, wall, -0.66, -0.66, 0., 7.55, 0xbcb9b7);
            let edge = mid - s * half;
            strip(
                m,
                a,
                b,
                edge,
                edge,
                -0.46,
                -0.46,
                0.,
                FLOOR + 0.46,
                0x777475,
            );
            level(
                m,
                a,
                b,
                edge + s * 0.56,
                edge + s * 0.86,
                FLOOR + 0.016,
                0xe2b84c,
            );
            let x = edge + s * 0.16;
            for (y, top, color) in [
                (FLOOR, 1.24, REFLECT | STEEL),
                (1.24, 3.36, crate::mesh::PLATFORM_GLASS | 0x9fa6ac),
                (3.36, 3.49, PURPLE),
                (3.49, CEILING, 0xf2f1ef),
                (CEILING, 6.89, 0x787779),
            ] {
                strip(m, a, b, x, x, y, y, 0., top - y, color);
            }
            if i % 3 == 2 {
                let p = a.at(x, 3.81, 0.);
                for face in [-s, s] {
                    let right = face * a.f;
                    let origin = p + a.r * face * 0.018;
                    inscription(m, &stop.name, origin, right, a.up, 0.86, 0.26, 0x24202a);
                    inscription(
                        m,
                        &stop.code,
                        origin - right * 0.82,
                        right,
                        a.up,
                        0.62,
                        0.18,
                        0x923977,
                    );
                }
            }
        }
    }

    // The three GTX door pairs per car do not follow the ceiling grid.
    for car in 0..route.cars {
        let centre = stop.d + (car as f32 - (route.cars - 1) as f32 * 0.5) * route.car_length;
        for &z in crate::coach::door_centres(&route.code) {
            let f = route.sample(centre + z * route.car_length / 20.);
            for x in [stop.side * 1.77, offset(f) - stop.side * 1.77] {
                block(m, f, [x, 2.30, 0.], [0.04, 2.12, 0.034], STEEL);
                for side in [-1., 1.] {
                    block(m, f, [x, 2.30, side * 0.92], [0.09, 2.12, 0.076], STEEL);
                    block(m, f, [x, 2.25, side * 1.38], [0.17, 2.24, 0.19], PURPLE);
                }
            }
        }
    }
    true
}

#[test]
fn gtx_island_fits_both_directions() {
    let mut directions = Vec::new();
    for route in Route::catalog() {
        for stop in &route.stops {
            if stop.name != "수서" && route.code != "KoS" {
                continue;
            }
            let mut mesh = Mesh::default();
            let handled = station(&mut mesh, &route, stop);
            assert_eq!(handled, route.code == "KoS" && stop.name == "수서");
            if !handled {
                assert!(mesh.indices.is_empty());
                continue;
            }
            directions.push(route.dir);
            assert!(!mesh.glazing.is_empty());
            for fraction in [-0.5, 0., 0.5] {
                let f = route.sample(stop.d + fraction * stop.length);
                assert!(f.tunnel && f.side == stop.side && f.gap >= 6.);
            }
        }
    }
    directions.sort_unstable();
    assert_eq!(directions, [-1, 1]);
}
