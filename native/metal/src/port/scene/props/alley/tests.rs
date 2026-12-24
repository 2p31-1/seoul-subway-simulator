use super::*;
use crate::geom::Matrix4;
use crate::model::Shape;
use crate::scene::storefronts::testing::batch;

// The city queries the box before drawing. Check position relative to
// the supplied anchor too, not just the total extent of the mesh.
#[test]
fn declared_placement_boxes_enclose_their_geometry() {
    let fixture = batch();
    for kind in Alley::ALL {
        let (mid, size) = kind.bounds();
        let center = mid.to_array();
        let dims = size.to_array();
        for lod in [Lod::Near, Lod::Mid] {
            for seed in [0, 17, 42, u32::MAX] {
                let b = Batch::new(&fixture.course, &fixture.kit, "alley envelope");
                let p = v3(0., 0., 0.);
                assert_eq!(model(&b, p, 0., seed, lod, kind), size);
                let m = b.finish();
                assert!(!m.draws.is_empty());
                for draw in m.draws {
                    let Shape::Standard(g) = &draw.shape else {
                        panic!("expected a mesh")
                    };
                    for i in 0..draw.instances.len().max(1) {
                        let matrix = draw.instances.get(i).map_or_else(Matrix4::new, |instance| instance.matrix());
                        for vertex in &g.vertices {
                            let local = vertex.p().apply_matrix4(matrix).to_array();
                            for axis in 0..3 {
                                let delta = (local[axis] - center[axis]).abs();
                                assert!(
                                    delta <= dims[axis] / 2. + 1e-5,
                                    "{kind:?}, {lod:?}, seed {seed}, axis {axis}, point {local:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn spans_require_two_finite_distinct_supported_endpoints() {
    let b = batch();
    let p = v3(0., LINE_HEIGHT, 0.);
    for q in [
        p,
        v3(2.99, LINE_HEIGHT, 0.),
        v3(0., LINE_HEIGHT, 48.072),
        v3(6., LINE_HEIGHT + 1.51, 0.),
        v3(f64::NAN, LINE_HEIGHT, 0.),
        v3(9., f64::INFINITY, 0.),
    ] {
        assert!(connect(&b, p, q, 4, Lod::Near).is_none());
        assert!(connect(&b, q, p, 4, Lod::Mid).is_none());
        assert!(connect_aligned(&b, (p, 0.5), (q, 1.), 4, Lod::Near).is_none());
        assert!(strand(&b, p, q, 0.03, 0., Lod::Mid).is_none());
    }
    let q = v3(37., LINE_HEIGHT, 0.);
    assert!(connect_aligned(&b, (p, f64::INFINITY), (q, 0.), 4, Lod::Mid).is_none());
    assert!(connect_aligned(&b, (p, 0.), (q, f64::NAN), 4, Lod::Near).is_none());
    for (w, sag) in [
        (0., 0.),
        (0.08, 0.),
        (0.06, -0.01),
        (0.06, 1.2),
        (f64::NAN, 0.),
        (0.06, f64::NAN),
    ] {
        assert!(strand(&b, p, q, w, sag, Lod::Near).is_none());
    }
    assert!(b.finish().draws.is_empty());
}

#[test]
fn sag_preserves_supports_and_midpoint_across_distance_bands() {
    let a = v3(11., LINE_HEIGHT, 4.);
    let z = v3(2., LINE_HEIGHT + 0.45, 16.);
    let fixture = batch();
    let mut lowest = vec![];
    for lod in [Lod::Near, Lod::Mid] {
        let b = Batch::new(&fixture.course, &fixture.kit, "alley wire");
        let size = connect(&b, a, z, 17, lod).unwrap();
        assert!(size.x >= 9. && size.z >= 12. && size.y > 0.45);
        let mut low = f64::INFINITY;
        let mut at_start = false;
        let mut at_end = false;
        for d in b.finish().draws {
            let Shape::Standard(g) = &d.shape else { panic!("wire mesh") };
            for entry in d.instances {
                for v in &g.vertices {
                    let pt = *v.p().apply_matrix4(entry.matrix());
                    low = low.min(pt.y);
                    for (flag, p) in [(&mut at_start, a), (&mut at_end, z)] {
                        *flag |= (pt.y - p.y).abs() < 0.04 && js::hypot(&[pt.x - p.x, pt.z - p.z]) < 0.19;
                    }
                }
            }
        }
        assert!(at_start && at_end);
        assert!(low < LINE_HEIGHT - 0.18);
        lowest.push(low);
    }
    assert!((lowest[0] - lowest[1]).abs() < 0.025);
}

fn vertices(b: Batch, budget: usize) -> Vec<Vector3> {
    let mut points = vec![];
    let mut triangles = 0;
    for draw in b.finish().draws {
        let Shape::Standard(g) = &draw.shape else {
            panic!("alley mesh")
        };
        let n = if g.indices.is_empty() {
            g.vertices.len()
        } else {
            g.indices.len()
        };
        triangles += n / 3 * draw.instances.len().max(1);
        for i in 0..draw.instances.len().max(1) {
            let mat = draw.instances.get(i).map_or_else(Matrix4::new, |entry| entry.matrix());
            points.extend(g.vertices.iter().map(|v| *v.p().apply_matrix4(mat)));
        }
    }
    assert!((1..=budget).contains(&triangles), "{triangles} triangles");
    points
}

#[test]
fn fitted_gates_stay_between_both_rotated_jambs() {
    let fixture = batch();
    let a = v3(-11., 3., 17.);
    for lod in [Lod::Near, Lod::Mid] {
        for width in [1.24, 1.3, 1.36, 2.15, 2.2, 2.25] {
            for yaw in [-0.86, 0., 2.52] {
                let (s, c) = js::sin_cos(yaw);
                let z = v3(a.x + c * width, a.y, a.z - s * width);
                let b = Batch::new(&fixture.course, &fixture.kit, "fitted gate");
                let size = gate_between(&b, a, z, 17, lod).unwrap();
                assert!((size.x - width).abs() < 1e-6);
                let mut ends = [false; 2];
                for p in vertices(b, if lod == Lod::Near { 600 } else { 120 }) {
                    let (x, y, z) = (p.x - a.x, p.y - a.y, p.z - a.z);
                    let along = c * x - s * z;
                    assert!((0.0..=width).contains(&along));
                    assert!((s * x + c * z).abs() <= size.z / 2. + 1e-5);
                    assert!((-1e-5..=size.y).contains(&y));
                    ends[0] |= along < 0.01 && y.abs() < 1e-5;
                    ends[1] |= along > width - 0.01 && y.abs() < 1e-5;
                }
                assert_eq!(ends, [true, true]);
            }
        }
    }
    for width in [0., 1.22, 1.4, 1.75, 2.12, 2.28, 7.006, f64::INFINITY, f64::NAN] {
        assert!(gate_between(&fixture, a, v3(a.x + width, a.y, a.z), 0, Lod::Near).is_none());
    }
    assert!(gate_between(&fixture, a, v3(a.x + 1.3, a.y + 0.1, a.z), 0, Lod::Near).is_none());
    assert!(fixture.finish().draws.is_empty());
}

#[test]
fn long_spans_reach_clamps_on_both_rotated_poles() {
    let fixture = batch();
    // First and last rows match the horizontal extrema of the 20:53 town pack,
    // translated to the origin. Heights are synthetic, including a steep limit.
    for (dx, dz, rise, yaw_a, yaw_z) in [
        (2.95, 13.6, 0., -2.528, -0.705),
        (48.071, 0., 48.071 / 4., -1.5, 2.55),
        (46.4, -11.35, -1.2, 0.29, 0.183),
    ] {
        let a = v3(0., 0., 0.);
        let z = v3(dx, rise, dz);
        for lod in [Lod::Near, Lod::Mid] {
            let b = Batch::new(&fixture.course, &fixture.kit, "bent span");
            let size = connect_aligned(&b, (a, yaw_a), (z, yaw_z), 4, lod).unwrap();
            let points = vertices(b, if lod == Lod::Near { 1500 } else { 300 });
            for (p, yaw) in [(a, yaw_a), (z, yaw_z)] {
                let (s, c) = js::sin_cos(yaw);
                for side in [-0.14, 0.14] {
                    let clamp = v3(p.x + side * s, p.y, p.z + side * c);
                    assert!(points.iter().any(|v| v.distance_to(clamp) < 0.027));
                }
            }
            for (i, dim) in size.to_array().into_iter().enumerate() {
                let mut lo = f64::INFINITY;
                let mut hi = f64::NEG_INFINITY;
                for p in &points {
                    lo = lo.min(p.to_array()[i]);
                    hi = hi.max(p.to_array()[i]);
                }
                assert!(hi - lo <= dim);
            }
        }
    }
}

#[test]
fn legacy_six_wires_keep_individual_heights_offsets_and_sag() {
    let fixture = batch();
    for lod in [Lod::Near, Lod::Mid] {
        let b = Batch::new(&fixture.course, &fixture.kit, "tall pole conductors");
        let mut markers = vec![];
        for (h, q, width, sag30) in [
            (8.9, 0., 0.03, 0.35),
            (8.5, 0.16, 0.03, 0.4),
            (8.1, 0.16, 0.03, 0.42),
            (6.5, 0.22, 0.075, 0.55),
            (6.1, -0.2, 0.06, 0.75),
            (5.8, 0.18, 0.045, 0.9),
        ] {
            let a = v3(-q, h, 0.);
            let z = v3(-q, h + 0.8, 48.);
            let sag = sag30 * 48. / 30.;
            strand(&b, a, z, width, sag, lod).unwrap();
            markers.extend([a, z, v3(-q, h + 0.4 - sag, 24.)].map(|p| (p, width)));
        }
        let points = vertices(b, if lod == Lod::Near { 1500 } else { 300 });
        for (p, width) in markers {
            assert!(points.iter().any(|v| v.distance_to(p) < 0.72 * width));
        }
    }
}
