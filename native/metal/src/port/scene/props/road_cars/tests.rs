//! Exercise the buffers consumed by the fleet shaders without a device or a canvas.
use super::{Bus, Geometry, RoadVehicle, bus_body, road_body};
use crate::geom::{ExtraData, Vertex, color, v3};
use crate::scene::{bus_routes::bus_terminals, road_flow, road_traffic};
use std::sync::Arc;

#[test]
fn traffic_slots_and_seeds_are_stable() {
    use RoadVehicle::*;
    assert_eq!(RoadVehicle::ALL, [Sedan, Suv, Taxi, Blue, Green, Kia, Truck, Van]);
    assert_eq!(Bus::ALL, [Bus::Blue, Bus::Green, Bus::Red]);
    let span = road_traffic::RoadSpan {
        x: 0.,
        z: 0.,
        dx: 0.,
        dz: 1.,
        length: 100.,
        a: 0.,
        b: 0.,
        width: 8.,
        forward: 1.,
        back: 1.,
        freeway: false,
        salt: 0.,
        offset: 0.,
        entry: 0.,
        exit: 0.,
    };
    let lane = &road_traffic::lanes(&span)[0];
    // At this kerb lane the id selects both the mesh and the instance paint.
    for (slot, (id, kind, seed)) in [
        (1, Sedan, 1478441923_u32),
        (0, Suv, 1968577791),
        (65, Taxi, 4223450495),
        (4, Blue, 2542232900),
        (9, Green, 2106704308),
        (6, Kia, 263153845),
        (18, Truck, 3127936356),
        (5, Van, 2956484458),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(kind as usize, slot);
        assert_eq!(road_flow::vehicle_kind(lane, id as f64), (kind, seed));
    }
}

// Half width, half length and the right-hand brake overlay (centre, width, height).
// The additional coach uses the same traffic clearance as the city buses.
fn reference(kind: RoadVehicle) -> (f64, f64, [f64; 5]) {
    use RoadVehicle::*;
    match kind {
        Sedan | Taxi => (1.07, 2.46, [0.644, 0.621, -2.383, 0.455, 0.051]),
        Suv => (1.07, 2.46, [0.65, 0.62, -2.39, 0.46, 0.095]),
        Blue | Green => (1.42, 5.54, [1.08, 0.89, -5.466, 0.13, 0.49]),
        Kia => (1.06, 2.47, [0.705, 0.727, -2.465, 0.31, 0.055]),
        Truck => (1.01, 2.60, [0.63, 0.603, -2.593, 0.26, 0.105]),
        Van => (1.13, 2.65, [0.876, 1.105, -2.646, 0.096, 0.42]),
    }
}

#[test]
fn reference_boxes_match_traffic_clearance() {
    for kind in RoadVehicle::ALL {
        // The traffic uses the bodies in `street`, where this slot is a short hatchback.
        let (width, half) = if kind == RoadVehicle::Kia { (0.98, 1.81) } else { (reference(kind).0, reference(kind).1) };
        assert_eq!(road_flow::vehicle_half(kind), half);
        // Exercise the private body width via the actual occupancy boundary.
        let mut grid = road_traffic::VehicleGrid::default();
        assert!(grid.claim(v3(0., 0., 0.), 0., 1., kind));
        assert!(!grid.claim(v3(2. * width - 0.0001, 0., 0.), 0., 1., kind));
        assert!(grid.claim(v3(2. * width + 0.0001, 0., 0.), 0., 1., kind));
    }
}

fn triangles(g: &Geometry) -> usize {
    assert!(!g.indices.is_empty() && g.indices.len().is_multiple_of(3));
    g.indices.len() / 3
}

#[test]
fn triangle_counts() {
    let report = |name: &str, near: Geometry, far: Geometry| {
        let (near, far) = (triangles(&near), triangles(&far));
        println!("road_cars {name} near={near} far={far}");
        assert!(near > far, "{name} did not simplify");
    };
    for kind in RoadVehicle::ALL {
        report(kind.name(), road_body(kind, false, None), road_body(kind, true, None));
    }
    report("red", bus_body(Bus::Red, false, None), bus_body(Bus::Red, true, None));
    for (bus, route) in [(Bus::Blue, "271"), (Bus::Green, "7016"), (Bus::Red, "9401")] {
        report(
            &format!("{bus:?}-{route}"),
            bus_body(bus, false, Some(route)),
            bus_body(bus, true, Some(route)),
        );
    }
}

fn finish(g: &Geometry) -> impl Iterator<Item = (&Vertex, f32, f32)> {
    let attr = g.extra.iter().find(|a| a.name == "finish").expect("fleet finish attribute");
    assert_eq!(attr.size, 2);
    assert!(!attr.normalized);
    let ExtraData::F32(values) = &attr.data else {
        panic!("finish must be float2")
    };
    assert_eq!(values.len(), 2 * g.vertices.len());
    g.vertices.iter().zip(values.chunks_exact(2)).map(|(v, f)| (v, f[0], f[1]))
}

fn rgb(hex: i32) -> [f32; 3] {
    color(hex).to_array().map(|x| x as f32)
}

fn check_geometry(g: &Geometry, kind: RoadVehicle, name: &str) {
    let (width, half, _) = reference(kind);
    assert!(g.has.normal && g.has.color && g.has.uv);
    let mut roof = 0_f64;
    for (i, v) in g.vertices.iter().enumerate() {
        let p = v.p();
        roof = roof.max(p.y);
        assert!(
            p.x.abs() <= width + 0.0001 && p.z.abs() <= half + 0.0001 && p.y >= -0.0001,
            "{name} vertex {i} outside clearance: {p:?}"
        );
        assert!(
            v.uv.iter().chain(&v.color).all(|c| (0.0..=1.0).contains(c)),
            "{name} vertex {i}: {v:?}"
        );
        assert!((v.n().length_sq() - 1.).abs() < 0.0001, "{name} vertex {i}: {v:?}");
    }
    let height = match kind {
        RoadVehicle::Blue | RoadVehicle::Green => 3.0..3.4201,
        RoadVehicle::Sedan | RoadVehicle::Taxi | RoadVehicle::Kia => 1.3..1.75,
        RoadVehicle::Suv => 1.5..2.1,
        RoadVehicle::Truck | RoadVehicle::Van => 1.7..3.5,
    };
    assert!(height.contains(&roof), "{name} roof at {roof} m");
    // Probe the cab of the truck, the lower body for the other eight models.
    // Require an outward surface on each axis even after distant simplification.
    let origin = if kind == RoadVehicle::Truck {
        v3(0.031, 0.815, 1.21)
    } else {
        v3(0.031, 0.472, 0.091)
    };
    let mut exits = [[false; 2]; 3];
    for (i, face) in g.indices.chunks_exact(3).enumerate() {
        let [a, b, c] = [0_usize, 1, 2].map(|j| g.vertices[face[j] as usize].p());
        let normal = *(b - a).cross(c - a);
        let twice_area = normal.length();
        assert!(
            twice_area.is_finite() && twice_area > 1e-12,
            "{name} triangle {i}: {a:?} {b:?} {c:?}"
        );
        let [a, b, c] = [a - origin, b - origin, c - origin];
        if normal.dot(a) <= 0. {
            continue;
        }
        for (axis, hits) in exits.iter_mut().enumerate() {
            // Project the triangle onto the plane perpendicular to the ray.
            let n = normal.get_component(axis);
            if n.abs() > twice_area * 0.5
                && [(a, b), (b, c), (c, a)]
                    .into_iter()
                    .all(|(mut u, v)| u.cross(v).get_component(axis) * n >= 0.)
            {
                hits[usize::from(n > 0.)] = true;
            }
        }
    }
    assert_eq!(exits, [[true; 2]; 3], "{name} missing outward body face");
    for side in [-1., 1.] {
        for end in [-1., 1.] {
            let mut tread = (f64::INFINITY, f64::NEG_INFINITY);
            for v in &g.vertices {
                let p = v.p();
                let x = p.x * side;
                if p.y.abs() < 0.0001 && x > width * 0.25 && p.z * end > half * 0.3 && v.color == rgb(0x191b20) {
                    tread.0 = tread.0.min(x);
                    tread.1 = tread.1.max(x);
                }
            }
            assert!(tread.1 - tread.0 > 0.08, "{name} missing tyre contact at x={side}, z={end}");
        }
    }
}

// The renderer addresses the three terminal cells per row in Object.entries order.
fn atlas() -> (Vec<&'static str>, f32) {
    let routes: Vec<_> = bus_terminals()
        .iter()
        .filter(|(_, stops)| stops.len() >= 2 && !stops[0].is_empty() && !stops[1].is_empty())
        .map(|(number, _)| number.as_str())
        .collect();
    let height = 2048 + routes.len().div_ceil(3) * 20;
    (routes, height as f32)
}

fn check_surfaces(g: &Geometry, kind: RoadVehicle, bus: Option<Bus>, distant: bool, name: &str, height: f32) {
    let (_, half, [x, y, z, w, h]) = reference(kind);
    let plate = if bus.is_some() {
        12
    } else if kind == RoadVehicle::Taxi {
        13
    } else {
        11
    };
    let mut paint = 0;
    for (v, tint, light) in finish(g) {
        assert!(light.is_finite() && (tint == 0. || tint == 1.), "{name}: {tint} {light}");
        if tint == 1. {
            assert_eq!(light, 0., "{name} recoloured lamp");
            paint += 1;
        }
        let tile = ((1. - v.uv[1]) * height / 64.).floor() as i32;
        let slot = match tile {
            8 | 10 => -1.,
            9 => -2.,
            11..=13 => {
                assert_eq!(tile, plate, "{name} plate class");
                -(tile as f32)
            }
            _ => {
                // Plain glass is only the cover of a headlamp.
                let cover = light == -1. && tile == 0 && v.p().z > 0.8 * half;
                assert!(light >= 0. || cover, "{name} light {light} at tile {tile}");
                continue;
            }
        };
        assert_eq!((tint, light), (0., slot), "{name} tile {tile}");
    }
    assert_eq!(paint > 0, bus.is_none(), "{name} paint mask");
    if let Some(bus) = bus {
        let livery = rgb(match bus {
            Bus::Blue => 0x185ec1,
            Bus::Green => 0x5eb430,
            Bus::Red => 0xc73443,
        });
        assert!(g.vertices.iter().any(|v| v.color == livery), "{name} lost its fixed colour");
    }
    for s in [-1., 1.] {
        let lamps = |hex, power| {
            finish(g)
                .filter(move |(v, t, l)| *t == 0. && *l == power && v.color == rgb(hex))
                .map(|(v, _, _)| v)
        };
        assert!(
            lamps(0xe9f7ff, 1.43).any(|v| v.p().x * s > 0.3 && v.p().z > 0.8 * half && v.n().z > 0.9),
            "{name} head {s}"
        );
        assert!(
            lamps(0xd62328, 0.84).any(|v| {
                let p = v.p();
                (p.x - s * x).abs() <= w / 2. + 0.0001 && (p.y - y).abs() <= h / 2. + 0.0001 && (p.z - z).abs() <= 0.0181 && v.n().z < -0.9
            }),
            "{name} brake overlay {s}"
        );
        assert!(
            finish(g).any(|(v, _, l)| l == -(plate as f32) && v.p().z * s > 0.8 * half && v.n().z * s > 0.9),
            "{name} plate {s}"
        );
        // The seated coach uses the seat-back tile, the two city buses use the standing bay.
        let reflection = if matches!(bus, Some(Bus::Blue | Bus::Green)) { -2. } else { -1. };
        assert!(
            finish(g).any(|(v, t, l)| {
                v.p().x * s > 0.45
                    && v.n().x * s > 0.5
                    && v.p().y > 0.9
                    && t == 0.
                    && l == reflection
            }),
            "{name} side glass {s}"
        );
    }
    if bus.is_some() && !distant {
        assert!(
            finish(g).any(|(v, _, l)| l == -1. && v.p().z > 5. && v.n().z > 0.8),
            "{name} windscreen"
        );
    }
}

#[test]
fn fleet_geometry_and_shader_slots() {
    let (_, height) = atlas();
    for distant in [false, true] {
        let mut shapes: Vec<(String, Vec<[f32; 3]>)> = vec![];
        let mut check = |g: Geometry, kind, bus, name: &str| {
            let label = format!("{name} distant={distant}");
            check_geometry(&g, kind, &label);
            check_surfaces(&g, kind, bus, distant, &label, height);
            // A different paint or plate alone does not make a distinct body.
            let positions = g.vertices.iter().map(|v| v.position).collect::<Vec<_>>();
            for (other, vertices) in &shapes {
                assert!(*vertices != positions, "{label} duplicates {other}");
            }
            shapes.push((label, positions));
        };
        for kind in RoadVehicle::ALL {
            let bus = match kind {
                RoadVehicle::Blue => Some(Bus::Blue),
                RoadVehicle::Green => Some(Bus::Green),
                _ => None,
            };
            let body = road_body(kind, distant, None);
            if let Some(b) = bus {
                assert!(body == bus_body(b, distant, None), "{kind:?} dispatch");
            }
            check(body, kind, bus, kind.name());
        }
        check(bus_body(Bus::Red, distant, None), RoadVehicle::Blue, Some(Bus::Red), "red");
    }
}

#[test]
fn route_signs_and_terminal_uvs() {
    let (routes, height) = atlas();
    for bus in Bus::ALL {
        let blank = bus_body(bus, false, None);
        let defaults = finish(&blank)
            .filter(|(v, _, _)| (128.0..192.0).contains(&((1. - v.uv[1]) * height)))
            .count();
        assert_eq!(defaults, if bus == Bus::Red { 0 } else { 4 * 4 }, "{bus:?} unnumbered boards");
        for invalid in ["", "   ", "27", "27101", "2A1", "271 ", "가"] {
            assert!(bus_body(bus, false, Some(invalid)) == blank, "{bus:?} accepted {invalid:?}");
        }
        let far = bus_body(bus, true, None);
        for route in ["271", "7016", "0017", "9401"] {
            assert!(bus_body(bus, true, Some(route)) == far, "{bus:?} far {route}");
            let g = bus_body(bus, false, Some(route));
            if bus != Bus::Red {
                let slot = if bus == Bus::Blue { RoadVehicle::Blue } else { RoadVehicle::Green };
                assert!(g == road_body(slot, false, Some(route)), "{bus:?} dropped {route}");
            }
            // Each near board carries the same number, read from the outside.
            for axis in [0, 2] {
                for side in [-1., 1.] {
                    let mut digits: Vec<_> = finish(&g)
                        .filter(|(v, _, l)| *l == 1.34 && v.normal[axis] * side > 0.9)
                        .map(|(v, _, _)| {
                            let y = (1. - v.uv[1]) * height;
                            assert!((64.0..128.0).contains(&y));
                            let along = if axis == 2 { v.position[0] } else { -v.position[2] };
                            ((along * side * 10000.).round() as i32, v.uv[0] * 10.)
                        })
                        .collect();
                    assert_eq!(digits.len(), 4 * route.len(), "{bus:?} {route} face {axis} {side}");
                    // For adjacent cells the right and next left edges touch. Break ties by UV fraction.
                    digits.sort_by(|(x, a), (y, b)| x.cmp(y).then_with(|| b.fract().total_cmp(&a.fract())));
                    for (cell, d) in digits.chunks_exact(4).zip(route.bytes()) {
                        assert!(cell[0].0 < cell[3].0);
                        for (i, (_, u)) in cell.iter().enumerate() {
                            let edge = if i < 2 { 0.01 } else { 0.99 };
                            assert!(
                                (*u - f32::from(d - b'0') - edge).abs() < 1e-4,
                                "{bus:?} {route} face {axis} {side}: {cell:?}"
                            );
                        }
                    }
                }
            }
            let label: Vec<_> = finish(&g).filter(|(v, _, _)| (1. - v.uv[1]) * height >= 2048.).collect();
            if let Some(cell) = routes.iter().position(|r| *r == route) {
                assert_eq!(label.len(), 4, "{bus:?} {route}");
                for (v, _, light) in label {
                    assert_eq!(light, 0.93);
                    assert!(v.position[2] > 5. && v.normal[2] > 0.9);
                    assert_eq!((v.uv[0] * 512. / 170.).floor() as usize, cell % 3);
                    assert_eq!((((1. - v.uv[1]) * height - 2048.) / 20.).floor() as usize, cell / 3);
                }
            } else {
                assert!(label.is_empty(), "{bus:?} {route} invented a destination");
            }
        }
    }
}

// Weld the UV seams of the two closed primitives, excluding the surface-only
// overlays, glazing and wheel wells of assembled vehicles.
#[test]
fn solid_shells_pair_opposite_edges() {
    use super::{PAINT, common, road_kit};
    for distant in [false, true] {
        for block in [false, true] {
            let kit = road_kit(distant, false);
            if block {
                common::bevel(&kit, distant, PAINT, [0., 0.5, 0.], [1.8, 0.8, 4.6], 0.12);
            } else {
                common::body(
                    &kit,
                    distant,
                    PAINT,
                    &[[0.1, 0.87, -2.2, 2.2, 0.25, 0.19], [0.9, 0.92, -2.3, 2.3, 0.25, 0.19]],
                );
            }
            let g = kit.complete();
            let mut edges = std::collections::BTreeMap::new();
            let centre = v3(0., 0.5, 0.);
            let weld = |v: crate::geom::Vector3| [v.x, v.y, v.z].map(|c| (c * 1e6).round() as i32);
            for f in g.indices.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|j| g.vertices[f[j] as usize].p());
                assert!((b - a).cross(c - a).dot(a - centre) > 0., "inside-out solid at {a:?}");
                for (a, b) in [(a, b), (b, c), (c, a)] {
                    let (u, v) = (weld(a), weld(b));
                    assert_ne!(u, v);
                    let count = edges.entry((u.min(v), u.max(v))).or_insert([0, 0]);
                    count[usize::from(u > v)] += 1;
                }
            }
            assert!(!edges.is_empty());
            for (edge, pair) in edges {
                assert_eq!(pair, [1, 1], "distant={distant} block={block} edge {edge:?}");
            }
        }
    }
}

#[test]
fn standing_cars_change_their_body_by_distance() {
    use super::{NEAR, banded, shared, standing};
    use crate::geom::Matrix4;
    use crate::model::{Draw, Instance};
    use crate::scene::road_models::FLEET;
    let at = |x: f64, z: f64| Instance::new(Matrix4::new().set_position(x, 3., z), [1.; 3]);
    let cars = vec![at(-51_000., 7.), at(-50_998., 9.), at(4., 5.)];
    let draws = banded(Draw::instanced(standing(RoadVehicle::Sedan), FLEET, cars.clone()));
    assert_eq!(draws.len(), 4);
    for distant in [false, true] {
        let shape = shared(RoadVehicle::Sedan, distant);
        let mine: Vec<_> = draws.iter().filter(|d| matches!(&d.shape, crate::model::Shape::Standard(g) if Arc::ptr_eq(g, shape))).collect();
        assert_eq!(mine.iter().map(|d| d.instances.len()).sum::<usize>(), cars.len());
        for d in mine {
            let r = d.range.unwrap();
            assert_eq!((r.near, r.far), if distant { (NEAR, f64::INFINITY) } else { (0., NEAR) });
            for i in &d.instances {
                let [x, y, z] = i.columns[3].map(f64::from);
                assert!(r.center.distance_to(v3(x, y, z)) < 17.1);
            }
        }
    }
    // Moving vehicles and other shapes stay one draw.
    let other = Draw::instanced(shared(RoadVehicle::Sedan, true), FLEET, cars);
    assert_eq!(banded(other).len(), 1);
}

/// The bus must not go dark where the distant body takes over.
#[test]
fn a_distant_city_bus_keeps_its_lights() {
    for bus in [Bus::Blue, Bus::Green] {
        let g = bus_body(bus, true, None);
        for axis in [0, 2] {
            for side in [-1., 1.] {
                assert!(finish(&g).any(|(v, _, l)| l == 0.55 && v.normal[axis] * side > 0.9), "{bus:?} sign {axis} {side}");
            }
        }
        for side in [-1., 1.] {
            assert!(finish(&g).filter(|(v, _, l)| *l == -2. && v.normal[0] * side > 0.9).count() >= 20, "{bus:?} panes {side}");
        }
    }
}
