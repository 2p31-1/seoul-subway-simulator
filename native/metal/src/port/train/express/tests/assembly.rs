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

#[test]
fn eum_controls_share_the_running_model_and_clear_both_doors() {
    let kit = Surfaces::default();
    let (set, controls) = make_with_controls(&kit, IntercityKind::Eum).unwrap();
    {
        let normal = make_detail(&kit, IntercityKind::Eum).unwrap();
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
    assert_eq!(controls.len(), 2 * names.len());
    let mut nodes = HashSet::new();
    for i in [0, 5] {
        let car = &set.cars[i];
        let cab = set.model.draws[car.near[0]].node;
        for name in names {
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
            check_fixed_cab(&set, i, name, home);
            let on_axis = |&j: &usize| set.model.draws[j].node == node;
            assert!(car.near.iter().any(on_axis));
            let wiper = name.starts_with("wiper_");
            assert_eq!(car.middle.iter().any(on_axis), wiper);
            assert_eq!(car.joints().iter().filter(|j| j.node == node).count(), usize::from(wiper));
            if wiper {
                let j = car.joints().iter().find(|j| j.node == node).unwrap();
                assert_eq!((j.part, j.home, j.motion), (rig::Part::Wiper, home, motion));
            }
            if let rig::Motion::Turn(axis, angle) = motion {
                assert!((axis.iter().map(|x| x * x).sum::<f64>() - 1.).abs() < 1e-6);
                assert!(angle.is_finite() && angle.abs() > 1e-5);
            } else {
                panic!("{name}: 회전축 누락");
            }
        }
    }
    for car in &set.cars {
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
                    let along = (z - local.elements[14]) * z.signum();
                    let out = SIDES[k] * local.elements[12];
                    let extension = SIDES[k] * (floor.elements[12] - set.model.nodes[step].local.elements[12]);
                    if k != active {
                        assert_eq!((along, out, extension), (0., 0., 0.));
                        continue;
                    }
                    assert!((extension - 0.34 * t).abs() < 1e-9);
                    assert!((out - 0.075 * (t / 0.22).min(1.)).abs() < 1e-9);
                    assert!(along >= prev && (t > 0.14 || along.abs() < 1e-9));
                    if t == 1. {
                        assert!((along - 0.97).abs() < 1e-9);
                    }
                    prev = along;
                }
            }
        }
    }
}
