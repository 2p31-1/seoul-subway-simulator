//! Exercise finished, indexed bodies without creating a graphics device.
use super::*;
use crate::geom::{ExtraData, Matrix4};
use crate::model::{Instance, Shape};

fn check(g: &Geometry, s: &Spec, far: bool, plate: f32, name: &str) {
    let n = g.indices.len() / 3;
    let limit = s.budget[usize::from(far)];
    println!("{name} far={far}: {n}/{limit} triangles, {} vertices", g.vertices.len());
    assert!(n > 0 && n <= limit && g.indices.len().is_multiple_of(3), "{name} far={far}: {n}");
    assert!(g.has.color && g.has.uv && g.has.normal);
    let attr = g.extra.iter().find(|a| a.name == "finish").unwrap();
    let ExtraData::F32(finish) = &attr.data else { panic!("missing fleet finish") };
    assert_eq!(attr.size, 2);
    assert_eq!(finish.len(), 2 * g.vertices.len());
    for (v, pair) in g.vertices.iter().zip(finish.chunks_exact(2)) {
        let p = v.p();
        assert!(p.x.abs() <= s.width + 0.0001 && p.z.abs() <= s.half + 0.0001 && p.y >= -0.0001 && p.y < 3.5, "{name} {p:?}");
        assert!((v.n().length_sq() - 1.).abs() < 0.0001, "{name} at {p:?}");
        assert!(v.uv.iter().chain(&v.color).all(|c| (0. ..=1.).contains(c)));
        assert!(pair[1].is_finite() && (pair[0] == 0. || pair == [1., 0.]));
        if (-13. ..=-11.).contains(&pair[1]) {
            assert_eq!(pair[1], -plate, "{name} plate material");
        }
    }
    for face in g.indices.chunks_exact(3) {
        let [a, b, c] = [0_usize, 1, 2].map(|i| g.vertices[face[i] as usize].p());
        assert!((b - a).cross(c - a).length_sq() > 1e-24, "{name} {face:?}");
    }
    let tagged = |tag: f32| g.vertices.iter().enumerate().filter(move |(i, _)| finish[*i * 2 + 1] == tag).map(|(_, v)| v);
    let bike = s.beam == 0.;
    assert!(tagged(-plate).any(|v| v.p().z < 0. && v.n().z < -0.85));
    assert_eq!(tagged(-plate).any(|v| v.p().z > 0. && v.n().z > 0.85), !bike);
    assert!(tagged(1.43).any(|v| v.p().z > 0. && v.n().z > 0.8), "{name} headlights");
    for patch in s.brakes() {
        assert!(
            tagged(0.84).any(|v| {
                v.normal[2] < -0.8 && (0..3).all(|i| (f64::from(v.position[i]) - patch.center[i]).abs() <= patch.size[i] * 0.5 + 0.0001)
            }),
            "{name} brake {patch:?}"
        );
    }
    for [z, radius] in s.axles {
        for side in [-1., 1.] {
            let contact = g.vertices.iter().map(|v| v.p()).any(|p| {
                (p.z - z).abs() < 0.0001 && p.y.abs() < 0.0001 && if bike { p.x.abs() < 0.08 } else { p.x * side > s.width * 0.25 }
            });
            assert!(contact, "{name} missing tyre at {side}, {z}");
            assert!(g.vertices.iter().map(|v| v.p()).any(|p| (p.z - z).abs() < 0.0001 && (p.y - 2. * radius).abs() < 0.0001));
        }
    }
}

#[test]
fn indexed_budgets_clearance_and_shader_channels() {
    use RoadVehicle::*;
    assert_eq!(RoadVehicle::ALL, [Sedan, Suv, Taxi, Blue, Green, Kia, Truck, Van]);
    for kind in RoadVehicle::ALL {
        let plate = match kind {
            Taxi => 13.,
            Blue | Green => 12.,
            _ => 11.,
        };
        let s = spec(kind);
        for far in [false, true] {
            let g = shared(kind, far);
            assert!(Arc::ptr_eq(g, shared(kind, far)));
            check(g, s, far, plate, kind.name());
        }
        assert!(shared(kind, true).triangles() < shared(kind, false).triangles());
        // Close buses have one more sign-bearing mesh per route.
        if matches!(kind, Blue | Green) {
            let numbered = road_body(kind, false, Some("7016"));
            check(&numbered, s, false, plate, "7016");
            assert!(road_body(kind, true, Some("7016")) == road_body(kind, true, None));
        }
    }
}

#[test]
fn bike_stand_and_central_lights_stay_out_of_the_traffic_slots() {
    let s = delivery_spec();
    assert_eq!(s.brakes().len(), 1);
    assert_eq!(s.beams(false).len(), 1);
    assert_eq!(s.beams(true).len(), 2);
    assert!(s.brakes().chain(s.beams(true)).all(|p| p.center[0] == 0.));
    for far in [false, true] {
        for parked in [false, true] {
            let g = delivery(far, parked);
            check(g, s, far, 11., "delivery");
            assert!(Arc::ptr_eq(g, delivery(far, parked)));
            assert_eq!(g.vertices.iter().any(|v| v.p().y.abs() < 0.0001 && v.p().x > 0.20), parked);
        }
    }
}

#[test]
fn clearance_and_projection_use_the_same_half_length_as_the_queue() {
    for kind in RoadVehicle::ALL {
        let s = spec(kind);
        let half = vehicle_half(kind);
        assert_eq!(s.claim(), (s.width, half + 0.18));
        assert_eq!(s.brakes().len(), 2);
        let beams: Vec<_> = s.beams(true).collect();
        assert_eq!(beams.len(), 3);
        assert_eq!(beams[0].center[0], -beams[1].center[0]);
        assert_eq!(beams[0].center[2], half + 2.66);
        assert_eq!(beams[2].center[2], -half - 0.42);
        assert_eq!(s.contact().size[2], 2. * half + 1.95);
        assert!(s.paint.contains(&s.color(u32::MAX)));
    }
    let small = spec(RoadVehicle::Kia);
    assert_eq!(small.claim(), (0.98, 1.81 + 0.18));
    assert!((small.lamp[2] + 2.465 - 0.680).abs() < 1e-9);
    assert!((2.47 - small.half - 0.66).abs() < 1e-9);
    assert_eq!(small.beam, 0.553);
    assert_eq!(vehicle_half(RoadVehicle::Blue), vehicle_half(RoadVehicle::Green));
    assert_eq!(distant_at(167.99 * 167.99), Some(false));
    assert_eq!(distant_at(168. * 168.), Some(true));
    assert_eq!(distant_at(535. * 535.), Some(true));
    for d in [535. * 535. + 1., -1., f64::NAN, f64::INFINITY] {
        assert_eq!(distant_at(d), None);
    }
}

#[test]
fn standing_cells_keep_one_near_and_one_far_draw_per_occupied_cell() {
    let kind = RoadVehicle::Kia;
    for (near, far) in [(shared(kind, false), shared(kind, true)), (delivery(false, true), delivery(true, true))] {
        let instances = [-0.01, 0.01, 23.99].map(|x| Instance::new(Matrix4::new().set_position(x, 1., 0.), [1.; 3]));
        let mut draw = Draw::instanced(near, FLEET, instances.to_vec());
        draw.cast_shadow = true;
        draw.receive_shadow = true;
        let parts = banded(draw);
        assert_eq!(parts.len(), 4);
        for (i, pair) in parts.chunks_exact(2).enumerate() {
            assert_eq!(pair[0].instances.len(), i + 1);
            assert_eq!(pair[0].instances, pair[1].instances);
            for (part, mesh) in pair.iter().zip([near, far]) {
                assert!(part.cast_shadow && part.receive_shadow);
                assert!(matches!(&part.shape,Shape::Standard(g) if Arc::ptr_eq(g,mesh)));
            }
            let a = pair[0].range.unwrap();
            let b = pair[1].range.unwrap();
            assert_eq!(a.center, b.center);
            assert_eq!([a.near, a.far, b.near, b.far], [0., 70., 70., f64::INFINITY]);
        }
    }
}
