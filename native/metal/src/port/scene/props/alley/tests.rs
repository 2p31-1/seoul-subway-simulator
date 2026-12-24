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
        v3(0., LINE_HEIGHT, 36.01),
        v3(6., LINE_HEIGHT + 1.51, 0.),
        v3(f64::NAN, LINE_HEIGHT, 0.),
        v3(9., f64::INFINITY, 0.),
    ] {
        assert!(connect(&b, p, q, 4, Lod::Near).is_none());
        assert!(connect(&b, q, p, 4, Lod::Mid).is_none());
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
