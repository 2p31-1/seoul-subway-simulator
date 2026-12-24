use super::*;
use crate::model::Shape;
use crate::scene::storefronts::testing::batch;

#[test]
fn walkways_keep_their_reserved_footprints() {
    let fixture = batch();
    samples(&mut |name, budget, build| {
        for seed in [0, 17, u32::MAX] {
            for lod in [Lod::Near, Lod::Mid] {
                let p = v3(-7.8, 3.12, 9.);
                let yaw = 1.27;
                let b = Batch::new(&fixture.course, &fixture.kit, "street footprint");
                let size = build(&b, p, yaw, seed, lod);
                let (s, c) = js::sin_cos(yaw);
                let mut triangles = 0;
                let mut at_ground = [false; 2];
                let mut highest = 0f64;
                for d in b.finish().draws {
                    let Shape::Standard(g) = &d.shape else {
                        panic!("expected a mesh")
                    };
                    let n = if g.indices.is_empty() {
                        g.vertices.len()
                    } else {
                        g.indices.len()
                    };
                    triangles += n / 3 * d.instances.len();
                    assert!(!d.instances.is_empty());
                    for instance in d.instances {
                        let m = instance.matrix();
                        for vertex in &g.vertices {
                            let q = *vertex.p().apply_matrix4(m);
                            let x = (q.x - p.x) * c - (q.z - p.z) * s;
                            let z = (q.x - p.x) * s + (q.z - p.z) * c;
                            let y = q.y - p.y;
                            assert!(x.abs() <= size.x * 0.5 + 1e-5, "{name} x={x}");
                            assert!(z.abs() <= size.z * 0.5 + 1e-5, "{name} z={z}");
                            assert!((-1e-5..=size.y + 1e-5).contains(&y), "{name} y={y}");
                            if y.abs() < 1e-5 {
                                at_ground[usize::from(x > 0.)] = true;
                            }
                            highest = highest.max(y);
                        }
                    }
                }
                assert_eq!(at_ground, [true; 2], "{name} needs support on both sides");
                assert!(highest > size.y - 0.04, "{name} height {highest}");
                let max = if lod == Lod::Near { budget } else { budget / 5 };
                assert!((1..=max).contains(&triangles), "{name} {lod:?}: {triangles}");
            }
        }
    });
}

#[test]
fn shared_finishes_do_not_grow_per_site() {
    let b = batch();
    let blocks = finishes::blocks(&b);
    let signs = finishes::notices(&b);
    let before = b.kit.names().len();
    for (seed, lod) in [(0, Lod::Near), (17, Lod::Mid), (u32::MAX, Lod::Near)] {
        let p = v3(seed as f64 % 30., 0., 0.);
        subway_vent(&b, p, 0., seed, lod);
        banner_rack(&b, p, 0., seed, lod);
    }
    assert!(std::ptr::eq(blocks, finishes::blocks(&b)));
    assert!(std::ptr::eq(signs, finishes::notices(&b)));
    assert_eq!(before, b.kit.names().len());
    for key in [blocks.long, blocks.short, blocks.grate].iter().chain(signs) {
        let material = b.kit.material(*key);
        assert!(material.map.is_some());
        assert_eq!(material.side, crate::material::Side::Front);
    }
}
