//! 간선 열차 일곱 차종의 운전대에 붙는 부품. `express::make_with_controls`가 편성마다 한 번 붙인다.
//! 기존 시점과 계기 표시면은 부모 모듈의 rig(kind).cab에 있다.
mod cheongchun;
mod eum;
mod ktx;
mod sancheon;
mod series8200;

use super::{Control, Detail};
use crate::geom::Matrix4;
use crate::material::Mat;
use crate::model::{Draw, Shape};
use crate::train::geometry::{CoachMesh, Finish, SIDES, V};
use crate::train::intercity::IntercityKind;
use crate::train::util::rgb;
use std::sync::Arc;

/// 고정부는 선두차 좌표, 손잡이 두 개는 각각 회전 전의 마디 좌표다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Part {
    Fixed,
    Brake,
    Throttle,
}

/// 한쪽 운전실의 기존 마디와 도장. 두 손잡이는 차체 아래의 서로 다른 마디여야 한다.
struct Mount {
    car: usize,
    nodes: [usize; 3],
    material: Mat,
}

fn mount(train: &Detail, controls: &[Control], car: usize, keys: [&str; 2]) -> Option<Mount> {
    let model = &train.model;
    let near = &train.cars.get(car)?.near;
    let find = |key: &str| {
        let mut matches = controls.iter().filter(|c| c.0 == car && c.1 == key);
        let node = matches.next()?.2;
        let parent = model.nodes.get(node)?.parent?;
        let draw = near.iter().map(|&i| &model.draws[i]).find(|d| d.node == node && d.cast_shadow)?;
        matches.next().is_none().then_some((parent, node, draw.material))
    };
    let (body, brake, material) = find(keys[0])?;
    let (other, throttle, paint) = find(keys[1])?;
    (body == other && brake != throttle && material == paint).then_some(Mount { car, nodes: [body, brake, throttle], material })
}

/// 가까운 편성에 운전대의 고정부와 손잡이 이음을 붙인다. 양끝의 제동·역행 손잡이는
/// `controls`의 마디를 따라 움직인다. 대상 밖의 편성이거나 마디 구성이 다르면 그대로 두고 false.
pub(super) fn fit(kind: IntercityKind, train: &mut Detail, controls: &[Control]) -> bool {
    use IntercityKind::*;
    let draw: fn(&CoachMesh, IntercityKind, Part) = match kind {
        Ktx => ktx::draw,
        Sancheon | Srt => sancheon::draw,
        Eum | Cheongryong => eum::draw,
        Cheongchun => cheongchun::draw,
        Mugunghwa => series8200::draw,
        _ => return false,
    };
    let last = train.cars.len().saturating_sub(1);
    let single = kind == Mugunghwa;
    let (end, keys) = if single { (0, ["rear_brake", "rear_throttle"]) } else { (last, ["brake", "throttle"]) };
    let (Some(front), Some(mut rear)) = (mount(train, controls, 0, ["brake", "throttle"]), mount(train, controls, end, keys)) else {
        return false;
    };
    if single {
        // 8200은 같은 기관차 안에 두 운전실이 있다. 뒤 손잡이는 이미 home에서
        // 돌아가므로 고정부에만 반 바퀴를 준다. 다른 차종은 부모가 돌아가 있다.
        rear.nodes[0] = train.model.node(rear.nodes[0], *Matrix4::new().make_rotation_y(std::f64::consts::PI));
    }

    // 고유 메시 세 벌만 만들고 기존 차종별 셰이더와 두 끝의 서로 다른 도장을 쓴다.
    for (i, part) in [Part::Fixed, Part::Brake, Part::Throttle].into_iter().enumerate() {
        let mesh = CoachMesh::new(false, false, false);
        mesh.surface.set(Some(|mut f| {
            f.v[2] = 0.;
            f
        }));
        draw(&mesh, kind, part);
        let buffers = mesh.take();
        debug_assert!(buffers.glass.indices.is_empty() && buffers.atlas.indices.is_empty() && buffers.screen.indices.is_empty());
        let shape = Shape::Coach(Arc::new(buffers.body));
        for end in [&front, &rear] {
            let mut panel = Draw::new(shape.clone(), end.material);
            panel.node = end.nodes[i];
            panel.visible = false;
            panel.cast_shadow = true;
            panel.receive_shadow = true;
            train.cars[end.car].near.push(train.model.push(panel));
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::super::{make_with_controls, rig};
    use super::*;
    use crate::material::Surfaces;
    use crate::geom::{Vector3, v3};
    use crate::model::CoachGeometry;
    use std::collections::HashSet;

    fn geometry(draw: &Draw) -> &Arc<CoachGeometry> {
        let Shape::Coach(g) = &draw.shape else { panic!("차량 버퍼 필요") };
        g
    }

    // 눈에서 계기 중심까지의 유한 선분과 추가한 양면 삼각형 사이의 교점.
    fn blocks(eye: Vector3, ray: Vector3, [a, b, c]: [Vector3; 3]) -> bool {
        let (u, v) = (b - a, c - a);
        let p = *Vector3::default().cross_vectors(ray, v);
        let det = u.dot(p);
        if det.abs() < 1e-12 {
            return false;
        }
        let t = eye - a;
        let q = *(eye - a).cross(u);
        let (x, y, z) = (t.dot(p) / det, ray.dot(q) / det, v.dot(q) / det);
        x >= 0. && y >= 0. && x + y <= 1. && (0.0..1.0).contains(&z)
    }

    fn sightlines(cab: &rig::Cab, g: &CoachGeometry, local: Matrix4) {
        let [x, y, z] = cab.eyes[0];
        let eye = v3(x, y, z);
        let point = |i: u32| {
            let [x, y, z] = g.vertices[i as usize].position.map(f64::from);
            *v3(x, y, z).apply_matrix4(local)
        };
        for screen in cab.screens {
            let [a, _, b, _] = screen.corners;
            let [x, y, z] = crate::train::geometry::along(a, b, 0.5);
            let ray = v3(x, y, z) - eye;
            for t in g.indices.chunks_exact(3) {
                assert!(!blocks(eye, ray, [t[0], t[1], t[2]].map(point)), "{} 중앙 가림", screen.name);
            }
        }
    }

    fn cost(set: &Detail, first: usize) {
        let mut buffers = HashSet::new();
        let mut bytes = 0;
        for car in &set.cars {
            let mut count = |indices: &[usize]| {
                let mut triangles = 0;
                for &i in indices {
                    let d = &set.model.draws[i];
                    let g = geometry(d);
                    triangles += g.indices.len() / 3 * d.instances.len().max(1);
                    if buffers.insert(Arc::as_ptr(g)) {
                        bytes += std::mem::size_of_val(g.vertices.as_slice()) + std::mem::size_of_val(g.indices.as_slice());
                    }
                }
                triangles
            };
            assert!(count(&car.near) + count(&car.driver) + count(&car.steps) < 170_000);
            assert!(count(&car.middle) < 9_000);
            assert!(car.middle.iter().chain(&car.driver).chain(&car.steps).all(|&i| i < first));
        }
        assert!(bytes < 40_000_000);
    }

    #[test]
    fn both_ends_share_only_geometry_and_keep_the_existing_controls() {
        use IntercityKind::*;
        // 제어 키 개수에는 기존 와이퍼와 계기 바늘도 포함한다.
        for (kind, n, displays) in
            [(Ktx, 20, 3), (Sancheon, 16, 4), (Srt, 18, 4), (Eum, 16, 4), (Cheongryong, 16, 4), (Cheongchun, 28, 3), (Mugunghwa, 24, 4)]
        {
            let kit = Surfaces::default();
            let (set, controls) = make_with_controls(&kit, kind).unwrap();
            let rig = rig(kind).unwrap();
            let cab = rig.cab.unwrap();
            assert_eq!(set.cars.len(), rig.spec.cars.len());
            assert_eq!(controls.len(), n);
            assert_eq!(cab.screens.len(), displays);
            let model = &set.model;
            let first = model.draws.len() - 6;
            cost(&set, first);
            let mut used = HashSet::new();
            for end in 0..2 {
                let turned = end == 1;
                let same = turned && kind == Mugunghwa;
                let car = if turned && !same { set.cars.len() - 1 } else { 0 };
                let fixed = model.draws[first + end].node;
                let base = model.world(fixed);
                assert!((base.elements[10] - if turned { -1. } else { 1. }).abs() < 1e-9);
                let parent = if same { model.nodes[fixed].parent.unwrap() } else { fixed };
                let keys = if same { ["rear_brake", "rear_throttle"] } else { ["brake", "throttle"] };
                for (i, max) in [1200, 240, 240].into_iter().enumerate() {
                    let index = first + 2 * i + end;
                    let draw = &model.draws[index];
                    let g = geometry(draw);
                    assert!(!draw.visible && draw.cast_shadow && draw.receive_shadow);
                    assert!(kit.has(draw.material) && !kit.material(draw.material).transparent);
                    assert!(Arc::ptr_eq(g, geometry(&model.draws[first + 2 * i])));
                    assert!(!g.indices.is_empty() && g.indices.len() % 3 == 0 && g.indices.len() / 3 <= max);
                    assert!(g.indices.iter().all(|&k| (k as usize) < g.vertices.len()));
                    assert!(g.vertices.iter().all(|v| v.finish[2] == 0 && v.position.iter().all(|p| p.is_finite())));
                    assert!(set.cars[car].near.contains(&index));
                    if i == 0 {
                        if !turned {
                            sightlines(cab, g, Matrix4::new());
                        }
                        continue;
                    }
                    let &(_, _, node, home, motion) = controls.iter().find(|c| c.0 == car && c.1 == keys[i - 1]).unwrap();
                    assert!(used.insert(node));
                    assert_eq!(draw.node, node);
                    assert_eq!(model.nodes[node].parent, Some(parent));
                    assert_eq!(model.nodes[node].local, home);
                    let source = model.draws[..first].iter().find(|d| d.node == node && d.cast_shadow).unwrap();
                    assert_eq!(source.material, draw.material);
                    assert_ne!(motion.at(home, 1.), home);
                    for t in [0., 0.5, 1.] {
                        let pose = motion.at(home, t);
                        assert!(pose.elements.iter().all(|c| c.is_finite()));
                        assert_eq!(pose.elements[12..15], home.elements[12..15]);
                        // 뒷자리의 제어기와 고정부를 앞자리로 되돌렸을 때 원래 홈과 일치한다.
                        let world = *model.world(parent).multiply(pose);
                        let local = *model.world(fixed).invert().multiply(world);
                        let front = controls.iter().find(|c| c.0 == 0 && c.1 == ["brake", "throttle"][i - 1]).unwrap();
                        let expected = front.4.at(front.3, t);
                        assert!(local.elements.iter().zip(expected.elements).all(|(a, b)| (a - b).abs() < 1e-9));
                        if !turned {
                            sightlines(cab, g, local);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn other_stock_does_not_create_materials() {
        let kit = Surfaces::default();
        let before = kit.names();
        for kind in [IntercityKind::Itx, IntercityKind::Maeum] {
            assert!(make_with_controls(&kit, kind).is_none());
        }
        assert_eq!(kit.names(), before);
    }
}
