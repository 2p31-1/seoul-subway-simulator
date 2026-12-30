//! 화면에 올리는 순서로 검사한다. 열린 문과 발판, 기관사, 반복 배치도 비용에 포함한다.
use super::super::*;
use crate::model::{Instance, ModelId, SceneSink};
use std::collections::HashSet;

struct Visible(Vec<bool>);
impl SceneSink for Visible {
    fn set_draw_visible(&mut self, _: ModelId, draw: usize, visible: bool) {
        self.0[draw] = visible;
    }
    fn insert(&mut self, _: Model) -> ModelId {
        unreachable!()
    }
    fn remove(&mut self, _: ModelId) {
        unreachable!()
    }
    fn set_transform(&mut self, _: ModelId, _: usize, _: &Matrix4) {
        unreachable!()
    }
    fn set_node_visible(&mut self, _: ModelId, _: usize, _: bool) {
        unreachable!()
    }
    fn write_instances(&mut self, _: ModelId, _: usize, _: usize, _: &[Instance]) {
        unreachable!()
    }
    fn set_instance_count(&mut self, _: ModelId, _: usize, _: usize) {
        unreachable!()
    }
    fn write_morph_weights(&mut self, _: ModelId, _: usize, _: &[f32]) {
        unreachable!()
    }
    fn write_texture(&mut self, _: u64, _: [u32; 4], _: &[u8]) {
        unreachable!()
    }
}

fn check_levels(set: &Detail) {
    let id = ModelId(1);
    let mut sink = Visible(set.model.draws.iter().map(|d| d.visible).collect());
    let mut buffers = HashSet::new();
    let mut bytes = 0;
    assert!(!sink.0.contains(&true));
    for (i, car) in set.cars.iter().enumerate() {
        let mut counts = [0; 2];
        for (level, open) in [(Level::Middle, true), (Level::Near, false), (Level::Near, true), (Level::Far, false)] {
            car.show(&mut sink, id, level, open);
            let mut triangles = 0;
            for (index, &visible) in sink.0.iter().enumerate() {
                let expected = match level {
                    Level::Near => car.near.contains(&index) || car.driver.contains(&index) || (open && car.steps.contains(&index)),
                    Level::Middle => car.middle.contains(&index),
                    Level::Far => false,
                };
                assert_eq!(visible, expected, "{i}: {index} {level:?}");
                if !visible {
                    continue;
                }
                let draw = &set.model.draws[index];
                let Shape::Coach(g) = &draw.shape else { panic!() };
                triangles += g.indices.len() / 3 * draw.instances.len().max(1);
                if buffers.insert(Arc::as_ptr(g)) {
                    assert_eq!(g.indices.len() % 3, 0);
                    assert!(g.indices.iter().all(|&j| (j as usize) < g.vertices.len()));
                    bytes += std::mem::size_of_val(g.vertices.as_slice()) + std::mem::size_of_val(g.indices.as_slice());
                }
            }
            if level == Level::Near {
                counts[0] = counts[0].max(triangles);
                car.leave_cab(&mut sink, id);
                assert!(car.driver.iter().all(|&j| !sink.0[j]));
                assert!(car.near.iter().all(|&j| sink.0[j]));
            } else if level == Level::Middle {
                counts[1] = triangles;
            }
        }
        println!("{}호차 근·중경 {counts:?}", i + 1);
        assert!((1..170_000).contains(&counts[0]) && (1..9_000).contains(&counts[1]));
    }
    println!("고유 메시 {bytes} B");
    assert!(bytes < 40_000_000);
}

// 주변 열차의 상세 표시를 꺼도 중경의 색·차체·문짝을 그대로 쓰는지 본다.
// 큰 편성은 아래 조립 검사가 만든 원본을 빌려서 메시를 다시 짓지 않는다.
fn check_middle_only(kind: IntercityKind, full: &Detail) {
    let set = full.clone().middle_only();
    assert!(full.model.nodes == set.model.nodes);
    assert_eq!(full.cars.len(), set.cars.len());
    let mut sink = Visible(set.model.draws.iter().map(|d| d.visible).collect());
    assert!(!sink.0.contains(&true));
    let mut seen = HashSet::new();
    for (i, (original, car)) in full.cars.iter().zip(&set.cars).enumerate() {
        assert!(car.near.is_empty() && car.driver.is_empty() && car.steps.is_empty());
        assert!(!car.middle.is_empty());
        assert_eq!(car.middle.len(), original.middle.len());
        assert_eq!((car.turned, car.rear_plug, car.leaves), (original.turned, original.rear_plug, original.leaves));
        for (&old, &new) in original.middle.iter().zip(&car.middle) {
            assert!(seen.insert(new), "{kind:?} {i} 중경 중복 {new}");
            let (a, b) = (&full.model.draws[old], &set.model.draws[new]);
            let (Shape::Coach(x), Shape::Coach(y)) = (&a.shape, &b.shape) else { panic!() };
            // 같은 정점 색·재질·인스턴스와 원래의 가동 마디를 함께 보존한다.
            assert!(Arc::ptr_eq(x, y) && a == b, "{kind:?} {i} 중경 변경 {old} → {new}");
        }
        let power = match kind {
            IntercityKind::Ktx | IntercityKind::Sancheon | IntercityKind::Srt => i == 0 || i + 1 == set.cars.len(),
            IntercityKind::Mugunghwa => i == 0,
            _ => false,
        };
        assert_eq!(car.leaves.is_none(), power, "{kind:?} {i}");
        for side in 0..2 {
            let mut previous = [0.; 2];
            for t in [0., 0.5, 1.] {
                let mut open = [0.; 2];
                open[side] = t;
                car.show(&mut sink, ModelId(1), Level::Middle, t > 0.);
                assert!(car.middle.iter().all(|&d| sink.0[d]));
                let moved: Vec<_> = car.opened(open).collect();
                assert!(original.opened(open).eq(moved.iter().copied()), "{kind:?} {i} {open:?}");
                let Some(leaves) = car.leaves else {
                    assert!(moved.is_empty());
                    continue;
                };
                for (k, first) in leaves.into_iter().enumerate() {
                    // 청춘·무궁화호의 둘째 문을 다른 차종의 접이식 발판과 구별한다.
                    let rear = car.rear_plug.then(|| {
                        let j = car.joints().iter().find(|j| j.part == rig::Part::Door(k)).unwrap();
                        (j.node, j.home)
                    });
                    for (index, (node, home)) in std::iter::once(first).chain(rear).enumerate() {
                        assert!(car.middle.iter().any(|&d| {
                            let draw = &set.model.draws[d];
                            sink.0[d] && draw.node == node && matches!(&draw.shape, Shape::Coach(g) if !g.indices.is_empty())
                        }), "{kind:?} {i} 문짝 {node} 누락");
                        let &(_, pose) = moved.iter().find(|(n, _)| *n == node).unwrap();
                        if t == 0. || k != (if car.turned { 1 - side } else { side }) {
                            assert_eq!(pose, home, "{kind:?} {i} 닫힌 쪽 {node}");
                        } else {
                            let slide = (pose.elements[14] - home.elements[14]).abs();
                            assert!(slide > previous[index], "{kind:?} {i} {open:?} 문짝 {node}");
                            previous[index] = slide;
                        }
                    }
                }
            }
        }
        car.show(&mut sink, ModelId(1), Level::Far, false);
        assert!(!sink.0.contains(&true));
    }
    assert_eq!(seen.len(), set.model.draws.len());
}

#[test]
fn itx_and_maeum_middle_only_keep_moving_doors_and_colours() {
    for kind in [IntercityKind::Itx, IntercityKind::Maeum] {
        check_middle_only(kind, &make_detail(&Surfaces::default(), kind).unwrap());
    }
}

#[test]
fn distance_changes_do_not_toggle_inside_the_margin() {
    use Level::*;
    let mut level = Far;
    for (d, expected) in [
        (170., Far),
        (169.99, Middle),
        (45., Middle),
        (44.99, Near),
        (48.59, Near),
        (48.61, Middle),
        (183.59, Middle),
        (183.61, Far),
    ] {
        level = Level::at(d, level);
        assert_eq!(level, expected, "{d}");
    }
}

// 움직이는 손잡이와 압력계 바늘이 빠져나온 뒤에도 원래 운전대에
// 고정된 복제물이 남았는지 옛 막대 끝단의 중심 정점으로 검사한다.
fn check_fixed_cab(set: &Detail, i: usize, name: &str, home: Matrix4) {
    let lever = |height: f64, lean: f64| [home.elements[12], home.elements[13] + height, home.elements[14] - lean];
    let needle = |angle: f64| {
        let p = *v3(0.045 * angle.sin(), 0.045 * angle.cos(), -0.004).apply_matrix4(home);
        [p.x, p.y, p.z]
    };
    let tip = match name {
        "reverser" => lever(0.15, 0.03),
        "brake" => lever(0.15, 0.02),
        "throttle" => lever(0.17, -0.03),
        "pressure_main" => needle(-0.7),
        "pressure_brake" => needle(0.9),
        _ => return,
    };
    let car = &set.cars[i];
    let cab = set.model.draws[car.near[0]].node;
    let has_vertex = |point: [f64; 3]| {
        car.near.iter().any(|&index| {
            let draw = &set.model.draws[index];
            if draw.node != cab || !draw.instances.is_empty() {
                return false;
            }
            let Shape::Coach(g) = &draw.shape else { panic!() };
            g.vertices
                .iter()
                .any(|v| v.position.iter().zip(point).all(|(&p, x)| (f64::from(p) - x).abs() < 1e-5))
        })
    };
    if name == "pressure_main" {
        // 바늘의 회전축은 삭제되지 않아야 한다.
        assert!(has_vertex([home.elements[12], home.elements[13], home.elements[14]]));
    }
    assert!(!has_vertex(tip), "{i} {name}: 고정 막대 잔존");
}

#[test]
fn motions_use_the_home_axes_and_keep_signed_travel() {
    // 뒤집힌 차에서 로컬 +z는 편성의 -z다. 역전기의 음수 범위도 잘라내지 않는다.
    let home = posed(v3(7., 8., 9.), Euler::new(0., js::PI, 0.));
    for t in [-1., 0., 1.] {
        let slide = rig::Motion::Slide([0.075, 0., 0.97]);
        let joint = rig::Joint {
            part: rig::Part::Door(0),
            node: 1,
            home,
            motion: slide,
        };
        let p = slide.at(home, t);
        assert_eq!(joint.at(t), p);
        assert!((p.elements[12] - (7. - 0.075 * t)).abs() < 1e-9);
        assert!((p.elements[14] - (9. - 0.97 * t)).abs() < 1e-9);
        let tilt = rig::Motion::Turn([1., 0., 0.], js::PI / 2.);
        let tip = *v3(0., 1., 0.).apply_matrix4(tilt.at(home, t));
        assert!((tip.x - 7.).abs() < 1e-9 && (tip.y - (9. - t.abs())).abs() < 1e-9 && (tip.z - (9. - t)).abs() < 1e-9);
    }
}

fn checked_set(kind: IntercityKind, names: &[&str]) -> (Detail, HashSet<usize>) {
    let kit = Surfaces::default();
    let (set, controls) = make_with_controls(&kit, kind).unwrap();
    {
        let normal = make_detail(&kit, kind).unwrap();
        assert!(set.model == normal.model);
        assert_eq!(set.cars.len(), normal.cars.len());
        for (a, b) in set.cars.iter().zip(&normal.cars) {
            assert_eq!((&a.near, &a.middle, &a.steps, &a.driver), (&b.near, &b.middle, &b.steps, &b.driver));
            assert_eq!((a.leaves, a.slide, a.turned), (b.leaves, b.slide, b.turned));
            assert_eq!(a.rear_plug, b.rear_plug);
            assert_eq!(a.rear_plug, kind == IntercityKind::Cheongchun);
            let parts = |p: &rig::Joint| (p.node, p.part, p.home, p.motion);
            assert!(a.joints().iter().map(parts).eq(b.joints().iter().map(parts)));
        }
    }
    check_middle_only(kind, &set);
    check_levels(&set);
    assert_eq!(controls.len(), 2 * names.len());
    let mut nodes = HashSet::new();
    for i in [0, set.cars.len() - 1] {
        let car = &set.cars[i];
        let cab = set.model.draws[car.near[0]].node;
        for &name in names {
            let &(_, _, node, home, motion) = controls.iter().find(|c| c.0 == i && c.1 == name).unwrap();
            assert!(nodes.insert(node));
            assert_eq!(set.model.nodes[node].parent, Some(cab), "{i} {name}");
            assert_eq!(set.model.nodes[node].local, home);
            assert_eq!(motion.at(home, 0.), home);
            let linear = kind == IntercityKind::Cheongchun && matches!(name, "horn" | "emergency" | "seat");
            let low = if name == "reverser" || name.starts_with("switch_") { -1. } else { 0. };
            assert_ne!(motion.at(home, low), motion.at(home, 1.));
            for t in [low, 0.5, 1.] {
                let local = motion.at(home, t);
                assert!(local.elements.iter().all(|v| v.is_finite()));
                if linear {
                    assert_eq!(local.elements[..12], home.elements[..12]);
                    let rig::Motion::Slide(delta) = motion else { panic!("{name}") };
                    let [x, y, z] = delta.map(|v| v * t);
                    let p = *v3(x, y, z).apply_matrix4(home);
                    assert_eq!(local.elements[12..15], [p.x, p.y, p.z]);
                } else {
                    assert_eq!(local.elements[12..15], home.elements[12..15]);
                }
            }
            if matches!(kind, IntercityKind::Eum | IntercityKind::Cheongryong) {
                check_fixed_cab(&set, i, name, home);
            }
            let on_axis = |&j: &usize| set.model.draws[j].node == node;
            assert!(car.near.iter().any(on_axis));
            let wiper = name.starts_with("wiper_");
            assert_eq!(car.middle.iter().any(on_axis), wiper);
            assert_eq!(car.joints().iter().filter(|j| j.node == node).count(), usize::from(wiper));
            if wiper {
                let j = car.joints().iter().find(|j| j.node == node).unwrap();
                assert_eq!((j.part, j.home, j.motion), (rig::Part::Wiper, home, motion));
                if matches!(kind, IntercityKind::Srt | IntercityKind::Cheongryong) {
                    check_paired_sweep(&set.model, car, j, if name == "wiper_left" { -1. } else { 1. });
                }
            }
            if let rig::Motion::Turn(axis, angle) = motion {
                assert!((axis.iter().map(|x| x * x).sum::<f64>() - 1.).abs() < 1e-6);
                assert!(angle.is_finite() && angle.abs() > 1e-5);
            } else {
                assert!(linear, "{name}: 회전축 누락");
            }
        }
    }
    (set, nodes)
}

// 축과 두 팔, 날이 모두 자기 쪽에 있어야 한쪽만 움직이거나 양쪽 속도가 달라도 부딪히지 않는다.
fn check_paired_sweep(model: &Model, car: &Car, j: &rig::Joint, side: f64) {
    let mut count = 0;
    for draw in car.near.iter().map(|&n| &model.draws[n]).filter(|d| d.node == j.node) {
        let Shape::Coach(g) = &draw.shape else { panic!() };
        count += g.vertices.len();
        for k in 0..=64 {
            let m = j.at(f64::from(k) / 64.).elements;
            for v in &g.vertices {
                let [x, y, z] = v.position.map(f64::from);
                let clearance = side * (x * m[0] + y * m[4] + z * m[8] + m[12]);
                assert!(clearance > 0.010, "와이퍼 {side} 단계 {k}/64 중심선 여유 {clearance}");
            }
        }
    }
    assert_ne!(count, 0);
}

const EMU_KEYS: [&str; 8] = [
    "brake",
    "throttle",
    "reverser",
    "pressure_main",
    "pressure_brake",
    "speed",
    "wiper_left",
    "wiper_right",
];

#[test]
fn eum_controls_share_the_running_model_and_clear_both_doors() {
    let (set, nodes) = checked_set(IntercityKind::Eum, &EMU_KEYS);
    assert_eq!(set.cars.len(), 6);
    assert!(set.cars.iter().all(|car| car.leaves.is_some()));
    check_steps(&set, &nodes, 0.34, 0.97, true);
}

#[test]
fn cheongryong_both_cabs_and_collectors_follow_their_own_car() {
    use rig::Part;
    let (set, nodes) = checked_set(IntercityKind::Cheongryong, &EMU_KEYS);
    assert_eq!(set.cars.len(), 8);
    check_steps(&set, &nodes, 0.34, 0.97, true);
    for (i, car) in set.cars.iter().enumerate() {
        assert!(car.leaves.is_some());
        assert_eq!(car.turned, i >= 4);
        assert_eq!(!car.driver.is_empty(), i == 0);
        let count = |part| car.joints().iter().filter(|j| j.part == part).count();
        assert_eq!((count(Part::Bogie), count(Part::Wheels)), (2, 4));
        assert_eq!(count(Part::Wiper), if i == 0 || i == 7 { 2 } else { 0 });
        let pickup = i == 1 || i == 6;
        assert_eq!(count(Part::Pantograph), if pickup { 3 } else { 0 });
        for j in car.joints() {
            match j.part {
                Part::Wheels => wheel_contact(&set.model, j, 0.43),
                Part::Pantograph | Part::Wiper => shared_joint(&set, car, j.node),
                _ => {}
            }
        }
        if pickup {
            // 2호차는 전개, 반대쪽을 향하는 7호차는 접은 자세로 출발한다.
            let initial = if i == 1 { 1. } else { 0. };
            let mut arm = Model {
                nodes: set.model.nodes.clone(),
                ..Model::default()
            };
            let mut top = 0.;
            for k in 0..=40 {
                let t = f64::from(k) / 40.;
                let mut y = 0.;
                for j in car.joints().iter().filter(|j| j.part == Part::Pantograph) {
                    assert_eq!(set.model.nodes[j.node].local, j.at(initial));
                    arm.nodes[j.node].local = j.at(t);
                    y = arm.world(j.node).elements[13] + 0.093;
                }
                assert!((4.3..4.65).contains(&y) && y >= top - 1e-8, "{i} {k} {top} {y}");
                top = y;
            }
            assert!((top - 4.60).abs() < 0.05);
        }
    }
}

#[test]
fn cheongryong_lights_do_not_cross_between_desk_cab_and_saloon() {
    use cheongryong::LONG;
    // 앞뒤 제어차의 전조등·후미등은 같은 모형을 쓰며 실제 점등 방향은 재질이 정한다.
    // 세 번의 점등 순서를 여섯 회로마다 다르게 해 선이 바뀌어도 잡는다.
    for k in 0..3 {
        let kit = Surfaces::default();
        furnish(&kit);
        let lights = eum::Lights {
            front: k == 0,
            tail: k == 1,
            cab: k == 2,
            desk: k != 2,
            saloon: k != 0,
            board: k != 1,
        };
        let (set, _) = eum::build(&kit, &LONG, lights);
        assert_eq!(kit.material(LONG.labels).emissive_intensity > 0., lights.board);
        assert_eq!(kit.material(LONG.desk).emissive_intensity > 0., lights.desk);
        for i in [0, 7] {
            let mut lit = [false; 5];
            assert_eq!(set.model.draws[set.cars[i].near[0]].material, BODY[usize::from(i == 7)]);
            for &index in &set.cars[i].near {
                let draw = &set.model.draws[index];
                let panel = draw.instances.is_empty() && draw.shape.bounding_box().max.z < 0.;
                let Shape::Coach(g) = &draw.shape else { panic!() };
                for v in &g.vertices {
                    let channel = match v.finish[3] {
                        2 => 0,
                        3 => 1,
                        24 => 2,
                        1 if panel && v.finish[2] < 10 => 2,
                        1 if panel => 3,
                        1 | 30 => 4,
                        _ => continue,
                    };
                    lit[channel] |= v.finish[2] > 0;
                }
            }
            assert_eq!(lit, [lights.front, lights.tail, lights.cab, lights.desk, lights.saloon], "{i}");
        }
    }
}

fn check_steps(set: &Detail, nodes: &HashSet<usize>, travel: f64, slide: f64, toward_center: bool) {
    for car in &set.cars {
        if car.leaves.is_none() {
            assert!(car.opened([1., 1.]).next().is_none());
            continue;
        }
        for side in 0..2 {
            let active = if car.turned { 1 - side } else { side };
            let mut prev = 0.;
            for t in [0., 0.14, 0.22, 0.5, 1.] {
                let mut open = [0.; 2];
                open[side] = t;
                let moved: Vec<_> = car.opened(open).collect();
                assert_eq!(moved.len(), 4);
                for (k, (node, home)) in car.leaves.unwrap().into_iter().enumerate() {
                    let (leaf, local) = moved[k];
                    let (step, floor) = moved[k + 2];
                    assert_eq!(leaf, node);
                    assert!(!nodes.contains(&leaf) && !nodes.contains(&step));
                    let z = home.elements[14];
                    let along = (local.elements[14] - z) * if toward_center { -z.signum() } else { 1. };
                    let out = SIDES[k] * local.elements[12];
                    let extension = SIDES[k] * (floor.elements[12] - set.model.nodes[step].local.elements[12]);
                    if k != active {
                        assert_eq!((along, out, extension), (0., 0., 0.));
                        continue;
                    }
                    assert!((extension - travel * t).abs() < 1e-9);
                    assert!((out - 0.075 * (t / 0.22).min(1.)).abs() < 1e-9);
                    assert!(along >= prev && (t > 0.14 || along.abs() < 1e-9));
                    if t == 1. {
                        assert!((along - slide).abs() < 1e-9);
                    }
                    prev = along;
                }
            }
        }
    }
}

// 거리마다 표시 마스크만 바뀌고 움직이는 마디와 정점 버퍼는 공유해야 한다.
fn shared_joint(set: &Detail, car: &Car, node: usize) {
    let attached = |list: &[usize]| list.iter().copied().find(|&k| set.model.draws[k].node == node).unwrap();
    let a = attached(&car.near);
    let b = attached(&car.middle);
    assert_ne!(a, b);
    let (Shape::Coach(x), Shape::Coach(y)) = (&set.model.draws[a].shape, &set.model.draws[b].shape) else {
        panic!()
    };
    assert!(Arc::ptr_eq(x, y));
}

// 차를 돌려 이은 쪽도 선로에 닿는 점은 차량의 진행 방향과 반대로 움직인다.
fn wheel_contact(model: &Model, joint: &rig::Joint, radius: f64) {
    let bogie = model.nodes[joint.node].parent.unwrap();
    let world = *Matrix4::new().multiply_matrices(model.world(bogie), joint.at(0.1));
    let contact = *v3(0., -radius, 0.).apply_matrix4(world);
    assert!(contact.z > model.world(joint.node).elements[14]);
}

#[test]
fn ktx_controls_pantographs_wheels_and_platform_steps() {
    use rig::Part;
    let names = [
        "reverser",
        "throttle",
        "brake",
        "brake_aux",
        "pressure_main",
        "pressure_brake",
        "pressure_pipe",
        "current",
        "wiper_left",
        "wiper_right",
    ];
    let (set, nodes) = checked_set(IntercityKind::Ktx, &names);
    let mut counts = [0; 4];
    for (i, car) in set.cars.iter().enumerate() {
        let power = i == 0 || i == 19;
        assert_eq!(car.leaves.is_none(), power);
        assert_eq!(car.turned, i >= 10);
        assert_eq!(!car.driver.is_empty(), i == 0);
        if !power {
            let floors = ktx::RIG.rooms[i].floors;
            let Shape::Coach(body) = &set.model.draws[car.near[0]].shape else {
                panic!()
            };
            for (k, side) in SIDES.into_iter().enumerate() {
                let (fixed, moving) = (floors[3 + k], floors[5 + k]);
                let edge = fixed.x[k];
                assert_eq!(edge, moving.x[1 - k]);
                assert_eq!(fixed.z, moving.z);
                assert_eq!(moving.x[k], side * 1.65);
                let lip = body
                    .vertices
                    .iter()
                    .filter_map(|v| {
                        let [x, y, z] = v.position.map(f64::from);
                        let center = (fixed.z[0] + fixed.z[1]) * 0.5;
                        ((y - fixed.y[0]).abs() < 0.008 && ((z - center).abs() - 0.40).abs() < 1e-5).then_some(side * x)
                    })
                    .fold(0., f64::max);
                assert!((lip - side * edge).abs() < 0.004, "{i} {side} {lip}");
            }
        }
        let mut parent = set.model.draws[car.near[0]].node;
        for j in car.joints() {
            match j.part {
                Part::Wiper | Part::Pantograph => {
                    assert!(power);
                    if j.part == Part::Pantograph {
                        assert_eq!(set.model.nodes[j.node].parent, Some(parent));
                        assert_eq!(set.model.nodes[j.node].local, j.at(if car.turned { 1. } else { 0. }));
                        parent = j.node;
                        counts[0] += 1;
                    } else {
                        assert!(nodes.contains(&j.node));
                        counts[1] += 1;
                    }
                    shared_joint(&set, car, j.node);
                }
                Part::Wheels => {
                    wheel_contact(&set.model, j, parts::WHEEL);
                    counts[2] += 1;
                }
                Part::Bogie => counts[3] += 1,
                Part::Door(_) => assert!(!power),
            }
        }
    }
    assert_eq!(counts, [6, 4, 46, 23]);
    check_steps(&set, &nodes, 0.30, 0.97, false);
    for i in [0, 19] {
        let arms: Vec<_> = set.cars[i].joints().iter().filter(|j| j.part == Part::Pantograph).collect();
        let mut prior = 0.;
        for k in 0..=40 {
            let t = f64::from(k) / 40.;
            let lower = arms[0].at(t);
            let upper = *Matrix4::new().multiply_matrices(lower, arms[1].at(t));
            let head = *Matrix4::new().multiply_matrices(upper, arms[2].at(t));
            let pickup = head.elements[13] + 0.100;
            assert!((head.elements[5] - 1.).abs() < 1e-9 && pickup > prior && pickup <= 4.600001);
            if k == 0 || k == 40 {
                let target = if k == 0 { 4.51365 } else { 4.60 };
                assert!((pickup - target).abs() < 1e-5);
            }
            // 습판 가로축과 바로 아래 본봉의 최소 수직 여유. 단면 반경은 각각 17, 최대 48 mm이다.
            let t0 = (head.elements[14] - lower.elements[14]) / (upper.elements[14] - lower.elements[14]);
            assert!((0.0..=1.0).contains(&t0));
            let height = lower.elements[13] + t0 * (upper.elements[13] - lower.elements[13]);
            assert!(head.elements[13] + 0.01 - height > 0.017 + 0.048 + 0.005);
            prior = pickup;
        }
    }
}

const SAN_CONTROLS: [&str; 8] = [
    "reverser",
    "throttle",
    "brake",
    "pressure_main",
    "pressure_brake",
    "current",
    "speed",
    "wiper_left",
];

#[test]
fn sancheon_controls_axles_and_retracting_treads() {
    let (set, nodes) = checked_set(IntercityKind::Sancheon, &SAN_CONTROLS);
    check_sancheon(&set, &nodes, IntercityKind::Sancheon, 1);
}

#[test]
fn srt_controls_keep_two_wipers_on_each_power_car() {
    let mut names = SAN_CONTROLS.to_vec();
    names.push("wiper_right");
    let (set, nodes) = checked_set(IntercityKind::Srt, &names);
    check_sancheon(&set, &nodes, IntercityKind::Srt, 2);
    check_reading_lights(&set);
}

// 좌석과 한 묶음인 독서등으로 실제 조립한 열의 간격과 좌우 배치를 잰다.
// 1호차 마지막 줄의 휠체어 두 자리는 고정 좌석과 독서등이 없다.
fn check_reading_lights(set: &Detail) {
    let mut count = 0;
    for (i, rows) in [14, 14, 11, 14, 12, 12, 14, 15].into_iter().enumerate() {
        let n = i + 1;
        let car = &set.cars[n];
        let [lo, hi] = srt::RIG.rooms[n].floors[6].z;
        let center = (lo + hi) * if car.turned { -0.5 } else { 0.5 };
        let pitch = if n == 3 { 1.06 } else { 0.96 };
        let mut expected = Vec::new();
        for row in 0..rows {
            if n == 1 && row == 13 {
                continue;
            }
            let z = center + (f64::from(row) - 0.5 * f64::from(rows - 1)) * pitch;
            for s in SIDES {
                expected.push((s, z - 0.1));
                if s > 0. || !(n == 3 || (n == 1 && row == 12)) {
                    expected.push((s, z + 0.1));
                }
            }
        }
        let mut found = vec![0_usize; expected.len()];
        for draw in car.near.iter().map(|&k| &set.model.draws[k]) {
            let Shape::Coach(g) = &draw.shape else { panic!() };
            let world = set.model.world(draw.node);
            for v in &g.vertices {
                // 1.3 배율의 독서등만 골라 가운데 바람 구멍과 구분한다.
                if v.finish[3] != 1 || v.finish[2] != 42 || !(2.76..2.78).contains(&v.position[1]) {
                    continue;
                }
                let [x, y, z] = v.position.map(f64::from);
                let p = *v3(x, y, z).apply_matrix4(world);
                let k = expected.iter().position(|&(side, at)| side * p.x > 0. && (at - p.z).abs() < 0.019);
                found[k.unwrap_or_else(|| panic!("{n}호차 독서등 위치 {}", p.z))] += 1;
            }
        }
        // 한 등은 8각 옆면과 양쪽 마개다. 같은 위치에 등 두 개를 포개도 걸러낸다.
        assert!(found.iter().all(|&vertices| vertices == 8 * (4 + 4 + 4)), "{n}호차 독서등 누락 또는 중복");
        count += found.len();
    }
    assert_eq!(count, 408);
}

fn check_sancheon(set: &Detail, nodes: &HashSet<usize>, kind: IntercityKind, wipers: usize) {
    use rig::Part;
    let rig = rig(kind).unwrap();
    let far = make_far(&Surfaces::default(), kind).unwrap();
    assert_eq!(set.cars.len(), 10);
    check_steps(set, nodes, 0.30, 1.20, false);
    let mut bogies = Vec::new();
    let mut front = 0.0_f64;
    for (i, car) in set.cars.iter().enumerate() {
        let power = matches!(i, 0 | 9);
        assert_eq!(car.turned, matches!(i, 1..=4 | 9));
        assert_eq!(car.leaves.is_none(), power);
        assert_eq!(!car.driver.is_empty(), i == 0);
        let length = match i {
            0 | 9 => 22.70,
            1 | 8 => 21.70,
            _ => 18.70,
        };
        let mut arms = Vec::new();
        let mut parent = set.model.draws[car.near[0]].node;
        let (mut blades, mut wheels, mut trucks) = (0, 0, 0);
        for j in car.joints() {
            match j.part {
                Part::Wiper => {
                    assert!(power && nodes.contains(&j.node));
                    shared_joint(set, car, j.node);
                    blades += 1;
                }
                Part::Pantograph => {
                    assert!(power);
                    assert_eq!(set.model.nodes[j.node].parent, Some(parent));
                    assert_eq!(set.model.nodes[j.node].local, j.at(1.));
                    shared_joint(set, car, j.node);
                    parent = j.node;
                    arms.push(j);
                }
                Part::Bogie => {
                    bogies.push(front + length * 0.5 + set.model.world(j.node).elements[14]);
                    trucks += 1;
                }
                Part::Wheels => {
                    wheel_contact(&set.model, j, 0.46);
                    wheels += 1;
                }
                Part::Door(k) => {
                    assert!(!power);
                    let side = SIDES[k];
                    let floor = rig.rooms[i].floors[4 + k];
                    let edge = floor.x[k];
                    assert_eq!(edge, side * 1.40);
                    let open = j.at(1.).elements;
                    let z = (floor.z[0] + floor.z[1]) * 0.5;
                    assert!((open[14] - z).abs() < 1e-6 && open[12].abs() < 1e-6);
                    // 고정 디딤판 윗면과 보행 영역의 끝을 맞추고 아래 발판과 겹치는 폭을 잰다.
                    let Shape::Coach(body) = &set.model.draws[car.near[0]].shape else {
                        panic!()
                    };
                    assert!(body.vertices.iter().any(|v| {
                        let [x, y, d] = v.position.map(f64::from);
                        (x - edge).abs() < 0.002 && (y - floor.y[0]).abs() < 0.005 && (d - floor.z[0]).abs() < 1e-5
                    }));
                    let step = car.near.iter().map(|&n| &set.model.draws[n]).find(|d| d.node == j.node).unwrap();
                    let bounds = step.shape.bounding_box();
                    let inner = side * if k == 0 { bounds.max.x } else { bounds.min.x };
                    let outer = side * if k == 0 { bounds.min.x } else { bounds.max.x };
                    assert!((0.015..=0.025).contains(&(edge * side - inner)));
                    assert!((outer - 1.66).abs() < 0.003);
                }
            }
        }
        assert_eq!(
            (trucks, wheels),
            match i {
                0 | 1 | 8 | 9 => (2, 4),
                4 => (0, 0),
                _ => (1, 2),
            }
        );
        assert_eq!(blades, if power { wipers } else { 0 });
        if !power {
            let z = (rig.rooms[i].floors[4].z[0] + rig.rooms[i].floors[4].z[1]) * 0.5;
            // 발판이 드나드는 공간을 외피와 아래 기기함에서 모두 비워야 한다.
            // 수납 때의 안쪽 끝은 1.08 m, 양쪽 고정판과의 여유는 10 mm다.
            let Shape::Coach(body) = &set.model.draws[car.near[0]].shape else {
                panic!()
            };
            for tri in body.indices.chunks_exact(3) {
                let [a, b, c] = [0_usize, 1, 2].map(|k| &body.vertices[tri[k] as usize]);
                let outside = |axis: usize, lo: f64, hi: f64| {
                    let values = [a, b, c].map(|v| f64::from(v.position[axis]));
                    values.iter().all(|&v| v <= lo) || values.iter().all(|&v| v >= hi)
                };
                if !outside(1, 0.486, 0.520) && !outside(2, z - 0.47, z + 0.47) {
                    assert!(outside(0, 1.079, 1.662) && outside(0, -1.662, -1.079), "{i}: 발판 출입구 {tri:?}");
                }
            }
            // 4호차 아래는 5호차가 지지한다. 중·원경도 같은 관절을 두 번 만들지 않는다.
            let outer = far
                .draws
                .iter()
                .find(|d| d.node == i + 1 || far.nodes[d.node].parent == Some(i + 1))
                .unwrap();
            for draw in [outer, &set.model.draws[car.middle[0]]] {
                let Shape::Coach(coach) = &draw.shape else { panic!() };
                let wheel = coach.vertices.iter().any(|v| v.position[1] < 0.1);
                assert_eq!(wheel, i != 4);
                let start = coach
                    .vertices
                    .iter()
                    .filter(|v| v.finish[3] == 90)
                    .map(|v| f64::from(v.position[2]))
                    .fold(f64::INFINITY, f64::min);
                assert!(start.is_finite() && start > z + 0.59, "{i}: 창띠가 문을 가림");
            }
        }
        if power {
            assert_eq!(arms.len(), 3);
            let mut prior = 0.;
            for k in 0..=40 {
                let t = f64::from(k) / 40.;
                let low = arms[0].at(t);
                let knee = *Matrix4::new().multiply_matrices(low, arms[1].at(t));
                let head = *Matrix4::new().multiply_matrices(knee, arms[2].at(t));
                let height = head.elements[13] + 0.100;
                assert!((head.elements[5] - 1.).abs() < 1e-9 && height > prior);
                let at = (head.elements[14] - low.elements[14]) / (knee.elements[14] - low.elements[14]);
                assert!((0.0..=1.0).contains(&at));
                let arm = low.elements[13] + at * (knee.elements[13] - low.elements[13]);
                assert!(head.elements[13] - arm > 0.017 + 0.046 + 0.005);
                prior = height;
            }
            assert!((prior - 4.60).abs() < 1e-6);
        }
        front += length;
    }
    // 차를 뒤집어 이은 4·5호차 사이(100.50 m)에도 관절 대차가 하나만 있어야 한다.
    assert!((front - 201.).abs() < 1e-9);
    let centers = [6., 20., 25.62, 44.40, 63.10, 81.80, 100.50, 119.20, 137.90, 156.60, 175.38, 181., 195.];
    bogies.sort_by(f64::total_cmp);
    assert_eq!(bogies.len(), centers.len());
    assert!(bogies.iter().zip(centers).all(|(&a, b)| (a - b).abs() < 1e-6));
}

// 발끝판은 문 끝까지 닿지만 안쪽 손잡이와 창틀은 그보다 짧다.
// 두 묶음의 보수적인 외접 사각형을 구해 설주 모서리까지의 여유를 계산한다.
fn cheongchun_leaf(set: &Detail, car: &Car, node: usize, side: f64) {
    for list in [&car.near, &car.middle] {
        let mut bounds = [(f64::INFINITY, 0_f64); 2];
        for d in list.iter().map(|&n| &set.model.draws[n]).filter(|d| d.node == node) {
            let Shape::Coach(g) = &d.shape else { panic!() };
            for tri in g.indices.chunks_exact(3) {
                let mut width = 0_f64;
                let mut inside = f64::INFINITY;
                for &index in tri {
                    let [x, _, z] = g.vertices[index as usize].position.map(f64::from);
                    width = width.max(z.abs());
                    inside = inside.min(side * x);
                }
                let b = &mut bounds[usize::from(width > 0.410)];
                b.0 = b.0.min(inside);
                b.1 = b.1.max(width);
            }
        }
        assert!(bounds[0].0 >= 1.5019 && bounds[0].1 <= 0.410);
        assert!(bounds[1].0 >= 1.5094 && (bounds[1].1 - 0.474).abs() < 1e-5);
    }
}

#[test]
fn cheongchun_both_plug_doors_clear_the_jamb_on_both_halves() {
    use rig::Part;
    let names = [
        "throttle",
        "brake",
        "reverser",
        "speed",
        "pressure_main",
        "pressure_brake",
        "wiper_left",
        "wiper_right",
        "switch_headlights",
        "switch_wiper",
        "horn",
        "emergency",
        "pedal",
        "seat",
    ];
    let (set, nodes) = checked_set(IntercityKind::Cheongchun, &names);
    assert_eq!(set.cars.len(), 8);
    for (i, car) in set.cars.iter().enumerate() {
        assert_eq!(car.turned, i >= 4);
        let count = |p| car.joints().iter().filter(|j| j.part == p).count();
        assert_eq!(count(Part::Bogie), 2);
        assert_eq!(count(Part::Wheels), 4);
        assert_eq!(count(Part::Pantograph), if matches!(i, 1 | 6) { 3 } else { 0 });
        assert_eq!(count(Part::Wiper), if matches!(i, 0 | 7) { 2 } else { 0 });
        for j in car.joints() {
            match j.part {
                Part::Wheels => wheel_contact(&set.model, j, 0.43),
                Part::Pantograph | Part::Wiper => shared_joint(&set, car, j.node),
                _ => (),
            }
        }
        let first = car.leaves.unwrap();
        for k in 0..2 {
            let rear = car.joints().iter().find(|j| j.part == Part::Door(k)).unwrap();
            let (front, home) = first[k];
            for node in [front, rear.node] {
                assert!(!nodes.contains(&node));
                cheongchun_leaf(&set, car, node, SIDES[k]);
            }
            let mut prev = (0_f64, 0_f64);
            for step in 0..=1000 {
                let t = f64::from(step) / 1000.;
                let mut open = [0.; 2];
                open[if car.turned { 1 - k } else { k }] = t;
                let mut poses = car.opened(open);
                let a = poses.next().unwrap();
                let b = poses.next().unwrap();
                let c = poses.next().unwrap();
                let d = poses.next().unwrap();
                assert!(poses.next().is_none());
                let [(f, p), (r, q)] = [[a, b][k], [c, d][k]];
                assert_eq!((f, r), (front, rear.node));
                assert_eq!([a, b][1 - k], first[1 - k]);
                let (other, held) = [c, d][1 - k];
                assert_eq!(held, set.model.nodes[other].local);
                let out = p.elements[12] * SIDES[k];
                let slide = p.elements[14] - home.elements[14];
                assert!((q.elements[12] - p.elements[12]).abs() < 1e-9);
                assert!((rear.home.elements[14] - q.elements[14] - slide).abs() < 1e-9);
                assert!(out >= prev.0 && slide >= prev.1);
                assert!((out - 0.075 * (t / 0.22).min(1.)).abs() < 1e-9);
                if t <= 0.14 {
                    assert_eq!(slide, 0.);
                }
                // 횡이동이 먼저 증가하고, 문 끝과 설주의 종방향 여유는 감소한다.
                // 구간의 앞 시점에서 x 최솟값, 뒤 시점에서 z 최솟값을 사용한다.
                for (inside, half) in [(1.5094, 0.47401), (1.5019, 0.410)] {
                    let dx = (inside + prev.0 - 1.568).max(0.);
                    let dz = (0.480 - half - slide).max(0.);
                    assert!(dx.hypot(dz) > 0.001, "{i} {k} {step}");
                }
                prev = (out, slide);
            }
            assert!((prev.1 - 0.97).abs() < 1e-9);
        }
    }
}

#[test]
fn an_unmarked_slide_still_uses_its_raw_motion() {
    let leaf = rig::Joint {
        part: rig::Part::Door(0),
        node: 1,
        home: Matrix4::new(),
        motion: rig::Motion::Slide([-0.075, 0., -0.97]),
    };
    let step = rig::Joint {
        part: rig::Part::Door(1),
        node: 2,
        home: Matrix4::new(),
        motion: rig::Motion::Slide([0.30, 0., 0.]),
    };
    let car = Car {
        joints: vec![leaf, step],
        ..Car::default()
    };
    for t in [0., 0.14, 0.18, 0.22, 0.5, 1.] {
        assert!(car.opened([t, 1. - t]).eq([(1, leaf.at(t)), (2, step.at(1. - t))]));
    }
}

// 청춘의 두 날은 가운데를 함께 지나간다. 양쪽 스위치의 위상이 달라도 날,
// 지지대, 허브와 팔을 감싼 원통이 서로 만나지 않는지 조립한 축으로 확인한다.
#[test]
fn cheongchun_wipers_can_sweep_out_of_phase() {
    type P = [f64; 3];
    type Rod = (P, P, f64);
    fn clear((a, b, r): Rod, (c, d, s): Rod, depth: u8) {
        let mid = |p: P, q: P| std::array::from_fn(|i| (p[i] + q[i]) * 0.5);
        let dist = |p: P, q: P| ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt();
        let (x, y) = (mid(a, b), mid(c, d));
        let (u, v) = (dist(x, a), dist(y, c));
        // 각 표본 중간까지 양쪽이 동시에 움직여도 중심선 변위의 합은
        // 2 × 0.65 m × 1.128 / 128 < 12 mm. 긴 선분부터 잘라 여유를 좁혀 간다.
        if dist(x, y) > r + s + u + v + 0.012 {
            return;
        }
        assert!(depth < 26 && dist(x, y) > r + s + 0.012);
        if u > v {
            clear((a, x, r), (c, d, s), depth + 1);
            clear((x, b, r), (c, d, s), depth + 1);
        } else {
            clear((a, b, r), (c, y, s), depth + 1);
            clear((a, b, r), (y, d, s), depth + 1);
        }
    }
    let [left, right] = SIDES.map(|side| {
        let (pivot, motion, blade) = cheongchun::wiper(side);
        let rig::Motion::Turn(axis, angle) = motion else { panic!() };
        assert!((angle - 1.128).abs() < 1e-9);
        let mut home = Matrix4::new();
        home.make_translation(pivot[0], pivot[1], pivot[2]);
        let mut rods = Vec::new();
        let brace = blade.map(|[x, y, z]| [x, y + 0.008, z - 0.015]);
        for k in 0..4 {
            rods.push((blade[k], blade[k + 1], 0.011));
            rods.push((brace[k], brace[k + 1], 0.007));
        }
        let [x, y, z] = blade[2];
        rods.push(([0.; 3], axis.map(|v| v * 0.068), 0.039));
        rods.push(([x, y, z - 0.032], blade[2], 0.019));
        for d in [-0.012, 0.012] {
            rods.push(([d, 0., 0.], [x + d, y, z - 0.022], 0.009));
        }
        (0..=64)
            .map(|k| {
                let m = motion.at(home, f64::from(k) / 64.);
                let point = |[x, y, z]: P| {
                    assert!(x * x + y * y + z * z <= 0.65 * 0.65);
                    let p = *v3(x, y, z).apply_matrix4(m);
                    [p.x, p.y, p.z]
                };
                rods.iter().map(|&(a, b, r)| (point(a), point(b), r)).collect::<Vec<Rod>>()
            })
            .collect::<Vec<_>>()
    });
    for &a in left.iter().flatten() {
        for &b in right.iter().flatten() {
            clear(a, b, 0);
        }
    }
}

// 앞뒤 운전실을 한 기관차에 담는다. 반대쪽 조작기는 뒤 객차로 옮기지 않는다.
#[test]
fn mugunghwa_both_desks_stay_on_the_locomotive_and_share_running_gear() {
    use rig::{Motion, Part};
    let kit = Surfaces::default();
    let kind = IntercityKind::Mugunghwa;
    let (set, controls) = make_with_controls(&kit, kind).unwrap();
    assert!(set.model == make_detail(&kit, kind).unwrap().model);
    assert_eq!((set.cars.len(), controls.len()), (7, 24));
    check_middle_only(kind, &set);
    check_levels(&set);
    let keys = [
        "throttle",
        "brake",
        "independent_brake",
        "reverser",
        "speed",
        "effort",
        "pressure_main",
        "pressure_brake",
        "headlight_switch",
        "wiper_switch",
        "alert",
        "seat",
    ];
    let mut seen = HashSet::new();
    for &(car, name, node, home, motion) in &controls {
        assert_eq!(car, 0);
        assert!(seen.insert(name));
        let key = name.strip_prefix("rear_").unwrap_or(name);
        assert!(keys.contains(&key));
        assert_eq!(matches!(motion, Motion::Slide(_)), matches!(key, "alert" | "seat"));
        assert_eq!(name.starts_with("rear_"), home.elements[14] > 0.);
        assert_eq!(set.model.nodes[node].parent, Some(1));
        assert_eq!(motion.at(home, 0.), set.model.nodes[node].local);
        assert_ne!(motion.at(home, 1.), home);
        assert!(set.cars[0].joints().iter().all(|j| j.node != node));
    }
    for (i, car) in set.cars.iter().enumerate() {
        let count = |p| car.joints().iter().filter(|j| j.part == p).count();
        assert_eq!((count(Part::Bogie), count(Part::Wheels)), (2, 4));
        assert_eq!((count(Part::Pantograph), count(Part::Wiper)), if i == 0 { (3, 4) } else { (0, 0) });
        let (offset, half, radius) = if i == 0 { (4.95, 1.5, 0.625) } else { (7.95, 1.05, 0.43) };
        for j in car.joints() {
            match j.part {
                Part::Pantograph | Part::Wiper => shared_joint(&set, car, j.node),
                Part::Bogie => assert!((j.home.elements[14].abs() - offset).abs() < 1e-8),
                Part::Wheels => {
                    wheel_contact(&set.model, j, radius);
                    assert!((j.home.elements[14].abs() - half).abs() < 1e-8);
                    assert!((j.home.elements[13] - radius).abs() < 1e-8);
                }
                _ => (),
            }
        }
    }
}

// 문 창의 고무틀은 외판보다 31 mm 안쪽이다. 중간 개도에서 둘째 문만
// 직선 이동하면 이 부분이 설주를 넘을 때 객실 벽을 가로지른다.
#[test]
fn mugunghwa_windows_clear_both_reveals_before_travelling_along_the_body() {
    let set = make_detail(&Surfaces::default(), IntercityKind::Mugunghwa).unwrap();
    assert!(set.cars[0].opened([1., 1.]).next().is_none());
    for car in &set.cars[1..] {
        assert!(car.rear_plug && !car.turned);
        for (k, s) in SIDES.into_iter().enumerate() {
            let front = car.leaves.unwrap()[k].0;
            let back = car.joints().iter().find(|j| j.part == rig::Part::Door(k)).unwrap().node;
            for node in [front, back] {
                for list in [&car.near, &car.middle] {
                    let mut pane = false;
                    for draw in list.iter().map(|&j| &set.model.draws[j]).filter(|d| d.node == node) {
                        let Shape::Coach(g) = &draw.shape else { panic!() };
                        for v in &g.vertices {
                            let [x, y, z] = v.position.map(f64::from);
                            if (1.965..2.714).contains(&y) {
                                assert!(x * s > 1.5689);
                                if x * s < 1.58 {
                                    assert!((z.abs() - 10.97).abs() < 0.239);
                                    pane = true;
                                }
                            }
                        }
                    }
                    assert!(pane);
                }
            }
            let mut last = (0_f64, 0_f64);
            for n in 0..=1000 {
                let t = n as f64 / 1000.;
                let mut open = [0.; 2];
                open[k] = t;
                let mut poses = car.opened(open);
                let first = [poses.next().unwrap(), poses.next().unwrap()];
                let second = [poses.next().unwrap(), poses.next().unwrap()];
                assert!(poses.next().is_none());
                assert_eq!((first[k].0, second[k].0), (front, back));
                for &(node, h) in &[first[1 - k], second[1 - k]] {
                    assert_eq!(h, set.model.nodes[node].local);
                }
                let (out, along) = (s * first[k].1.elements[12], first[k].1.elements[14]);
                assert!(out >= last.0 && along >= last.1);
                assert!((out - s * second[k].1.elements[12]).abs() < 1e-9);
                assert!((along + second[k].1.elements[14]).abs() < 1e-9);
                // 구간 양 끝의 최악값을 사용한다. 고무틀이 설주 안쪽으로
                // 들어설 때에는 외판 밖에 이미 35 mm 이상 나와 있어야 한다.
                if along + 0.239 >= 0.399 {
                    assert!(1.5689 + last.0 > 1.635);
                }
                last = (out, along);
            }
            assert!((last.0 - 0.075).abs() < 1e-9 && (last.1 - 0.97).abs() < 1e-9);
        }
    }
}

// 직선 정렬 때의 고정 외피 검사. 카메라가 차량 사이를 이동할 수 있는지는 별도 조건이다.
#[test]
fn mugunghwa_internal_passages_have_one_floor_and_no_opaque_wall() {
    fn inside([x, y]: [f64; 2], tri: [[f64; 2]; 3]) -> bool {
        let side = |[u, v]: [f64; 2], [a, b]: [f64; 2]| (a - u) * (y - v) - (b - v) * (x - u);
        let [a, b, c] = tri;
        let cross = [side(a, b), side(b, c), side(c, a)];
        cross.iter().all(|&dx| dx > 1e-10) || cross.iter().all(|&dx| dx < -1e-10)
    }
    let set = make_detail(&Surfaces::default(), IntercityKind::Mugunghwa).unwrap();
    for i in 1..=6 {
        for end in SIDES {
            let closed = (i == 1 && end < 0.) || (i == 6 && end > 0.);
            let mut wall = false;
            // 중앙 바닥, 승강대, 주름막 경계 양옆과 233 mm 연결판 끝.
            let mut floors = [0; 5];
            for draw in set.cars[i].near.iter().map(|&j| &set.model.draws[j]).filter(|d| d.node == i + 1) {
                let Shape::Coach(g) = &draw.shape else { panic!() };
                for idx in g.indices.chunks_exact(3) {
                    let vert = |j: usize| g.vertices[idx[j] as usize].position.map(f64::from);
                    let points = [vert(0), vert(1), vert(2)];
                    if points.iter().all(|p| p[2] * end > 11.35) {
                        wall |= inside([0.041, 1.833], points.map(|[x, y, _]| [x, y]));
                    }
                    if points.iter().all(|p| (p[1] - 1.195).abs() < 0.0001) {
                        let floor = points.map(|[x, _, z]| [x, z * end]);
                        for (k, at) in [10.440, 10.492, 11.5015, 11.5025, 11.747].into_iter().enumerate() {
                            if inside([0.041, at], floor) {
                                floors[k] += 1;
                            }
                        }
                    }
                }
            }
            assert_eq!(wall, closed, "{i} {end}");
            if !closed {
                assert_eq!(floors, [1; 5], "{i} {end}");
            }
        }
    }
}
