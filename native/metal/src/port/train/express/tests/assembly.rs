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
            let parts = |p: &rig::Joint| (p.node, p.part, p.home, p.motion);
            assert!(a.joints().iter().map(parts).eq(b.joints().iter().map(parts)));
        }
    }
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
            let low = if name == "reverser" { -1. } else { 0. };
            assert_ne!(motion.at(home, low), motion.at(home, 1.));
            for t in [low, 0.5, 1.] {
                let local = motion.at(home, t);
                assert!(local.elements.iter().all(|v| v.is_finite()));
                assert_eq!(local.elements[12..15], home.elements[12..15]);
            }
            if kind == IntercityKind::Eum {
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
                if kind == IntercityKind::Srt {
                    check_paired_sweep(&set.model, car, j, if name == "wiper_left" { -1. } else { 1. });
                }
            }
            if let rig::Motion::Turn(axis, angle) = motion {
                assert!((axis.iter().map(|x| x * x).sum::<f64>() - 1.).abs() < 1e-6);
                assert!(angle.is_finite() && angle.abs() > 1e-5);
            } else {
                panic!("{name}: 회전축 누락");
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

#[test]
fn eum_controls_share_the_running_model_and_clear_both_doors() {
    let names = [
        "brake",
        "throttle",
        "reverser",
        "pressure_main",
        "pressure_brake",
        "speed",
        "wiper_left",
        "wiper_right",
    ];
    let (set, nodes) = checked_set(IntercityKind::Eum, &names);
    assert_eq!(set.cars.len(), 6);
    assert!(set.cars.iter().all(|car| car.leaves.is_some()));
    check_steps(&set, &nodes, 0.34, 0.97, true);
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
