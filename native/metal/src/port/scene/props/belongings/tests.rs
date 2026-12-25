use super::*;
use crate::model::Shape;

// 끈의 중심점뿐 아니라 끝 단면 전체가 +X와 -X 양쪽에서 외피에 가려져야 한다.
fn between_sides(mesh: &Mesh, [x, y, z]: Point) -> bool {
    let mut sides = [false; 2];
    for triangle in mesh.indices.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|k| {
            let p = 3 * triangle[k];
            [mesh.xyz[p] - x, mesh.xyz[p + 1] - y, mesh.xyz[p + 2] - z]
        });
        // YZ 평면의 원점을 포함하는 삼각형과 광선이 만나는 x 위치.
        let weights = [cross(b, c)[0], cross(c, a)[0], cross(a, b)[0]];
        let total = weights.iter().sum::<f64>();
        if total.abs() < 1e-12 || weights.iter().any(|w| w / total < -1e-8) {
            continue;
        }
        let hit = (weights[0] * a[0] + weights[1] * b[0] + weights[2] * c[0]) / total;
        if hit.abs() > 0.0001 {
            sides[(hit > 0.) as usize] = true;
        }
    }
    sides == [true, true]
}

#[test]
fn both_straps_meet_the_pack() {
    for (near, rows, width) in [(true, 9usize, 4usize), (false, 5, 3)] {
        let [body, straps, _] = fabric::pack(near);
        for side in 0..2 {
            for end in [0, rows - 1] {
                for i in 0..width {
                    let index = ((side * rows + end) * width + i) * 3;
                    let p = std::array::from_fn(|j| straps.xyz[index + j]);
                    assert!(between_sides(&body, p), "loose strap near={near} at {p:?}");
                }
            }
        }
    }
}

#[test]
fn carry_points_and_clearance() {
    // 원점 기준이다. 끈과 손잡이가 있는 곳, 바퀴가 닿는 곳은 두 거리에서 일치해야 한다.
    for near in [true, false] {
        let vertices = |parts: Layers| {
            parts
                .into_iter()
                .flat_map(|m| m.xyz.chunks_exact(3).map(|v| [v[0], v[1], v[2]]).collect::<Vec<_>>())
                .collect::<Vec<_>>()
        };
        let bag = vertices(fabric::pack(near));
        assert!(bag.iter().any(|p| p[0].abs() < 0.02 && p[1].abs() < 0.10 && p[2].abs() < 0.003));
        for s in [-1., 1.] {
            assert!(bag.iter().any(|p| s * p[0] > 0.070 && p[1] > 0.23 && p[2] < -0.07));
        }
        let tote = vertices(fabric::tote(near));
        for s in [-1., 1.] {
            assert!(tote.iter().any(|p| p[0].abs() < 0.05 && p[1].abs() < 0.025 && s * p[2] > 0.));
        }
        assert!(tote.iter().all(|p| p[1] > -0.58));
        let umbrella = vertices(fabric::umbrella(near));
        assert!(umbrella.iter().all(|p| p[1] >= -0.751));
        assert!(umbrella.iter().any(|p| p[1] < -0.749));
        assert!(umbrella.iter().any(|p| p[0] < -0.09 && p[1] > 0.04));
        let stroller = vertices(stroller::folded(near));
        assert!(stroller.iter().all(|p| p[1] >= -0.00001));
        for s in [-1., 1.] {
            assert!(
                stroller
                    .iter()
                    .any(|p| p[1].abs() < 0.00001 && p[0] * s > 0.17 && p[2].abs() < 0.001)
            );
            if near {
                // 바퀴의 접촉점은 z=0이다. 두 받침은 앞쪽에서 독립적으로 닿아야 한다.
                assert!(
                    stroller
                        .iter()
                        .any(|p| p[1].abs() < 0.00001 && (p[0] * s - 0.134).abs() < 0.001 && (p[2] - 0.1135).abs() < 0.001)
                );
            }
        }
    }
}

#[test]
fn grouped_by_mesh_with_independent_yaw_and_tint() {
    let fixture = crate::scene::storefronts::testing::batch();
    samples(&mut |name, limit, build| {
        for lod in [Lod::Near, Lod::Mid] {
            let b = Batch::new(&fixture.course, &fixture.kit, "belongings");
            let p = v3(-3.5, 1.18, 6.75);
            let q = v3(6.5, 0.65, -7.5);
            let size = build(&b, p, 0.86, 17, lod);
            assert_eq!(size, build(&b, q, -0.86, 42, lod));
            let m = b.finish();
            assert!((2..=3).contains(&m.draws.len()), "{name}");
            assert_ne!(m.draws[0].instances[0].color, m.draws[0].instances[1].color);
            let mut count = 0;
            for draw in &m.draws {
                assert_eq!(draw.instances.len(), 2);
                let Shape::Standard(g) = &draw.shape else {
                    panic!("unexpected material type")
                };
                count += g.indices.len() / 3;
                for face in g.indices.chunks_exact(3) {
                    let [a, b, c] = [0, 1, 2].map(|k| g.vertices[face[k] as usize].position.map(f64::from));
                    let edge = |p: Point| std::array::from_fn(|j| p[j] - a[j]);
                    let area = cross(edge(b), edge(c));
                    assert!(area.iter().map(|v| v * v).sum::<f64>() > 1e-24, "{name} degenerate triangle");
                }
                for (instance, (anchor, yaw)) in draw.instances.iter().zip([(p, 0.86), (q, -0.86)]) {
                    let pose = instance.matrix();
                    for vertex in &g.vertices {
                        let [x, y, z] = vertex.position.map(f64::from);
                        let expected = [
                            anchor.x + js::cos(yaw) * x + js::sin(yaw) * z,
                            anchor.y + y,
                            anchor.z - js::sin(yaw) * x + js::cos(yaw) * z,
                        ];
                        let actual = vertex.p().apply_matrix4(pose).to_array();
                        for (real, reference) in actual.into_iter().zip(expected) {
                            assert!((real - reference).abs() < 2e-6, "{name}");
                        }
                    }
                }
            }
            let max = if lod == Lod::Near { limit } else { 150.min(limit / 5) };
            assert!(count > 0 && count <= max, "{name} {count}/{max}");
        }
    });
}
