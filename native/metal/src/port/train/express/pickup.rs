//! 배경 고속열차가 보이는 구간은 광명 구내와 수서 합류 뒤의 고속선, 또는 기존선이다.
//! 전환 경사는 전용 굴 안이어서 배경 고속열차가 나오지 않는다. 두 높이의 원경은 객차를 공유한다.
use super::rig::{Motion, Part};
use super::{Car, ktx, sancheon, srt};
use crate::geom::Matrix4;
use crate::model::{CoachVertex, Model, Shape};
use crate::train::collector::{angles, raised};
use crate::train::intercity::{CarModel, IntercityKind, intercity_cars};
use std::sync::Arc;

/// 일반선 모형에서의 접촉선 높이.
pub const NORMAL: f64 = 4.60;

/// 실제 모형에서 펴 놓은 집전장치만 맞춘다. 산천과 SRT는 양쪽, 원형은 뒤쪽,
/// 이음과 청룡은 전반부의 집전차다. 접은 장치와 대차는 건드리지 않는다.
fn in_use(kind: IntercityKind, turned: bool) -> bool {
    match kind {
        IntercityKind::Ktx => turned,
        IntercityKind::Sancheon | IntercityKind::Srt => true,
        IntercityKind::Eum | IntercityKind::Cheongryong => !turned,
        _ => false,
    }
}

/// 근·중경은 같은 관절을 공유하므로 삽입할 때 한 번만 맞춘다.
pub fn align(model: &mut Model, cars: &[Car], kind: IntercityKind, wire: f64) {
    for car in cars.iter().filter(|car| in_use(kind, car.turned)) {
        let mut joints = car.joints().iter().filter(|j| j.part == Part::Pantograph);
        let (Some(low), Some(high), Some(shoe)) = (joints.next(), joints.next(), joints.next()) else { continue };
        let nodes = [low, high, shoe];
        let mut m = Matrix4::new();
        let rest = nodes.map(|j| {
            m = *Matrix4::new().multiply_matrices(m, j.at(1.));
            [m.elements[12], m.elements[13], m.elements[14]]
        });
        let thickness = if matches!(kind, IntercityKind::Eum | IntercityKind::Cheongryong) { 0.093 } else { 0.10 };
        let [a, b] = angles(rest, raised(rest, wire - thickness));
        // 자식은 부모에 대한 상대각을 써야 팔꿈치와 습판에 부모의 회전이 더해지지 않는다.
        for (joint, turn) in nodes.into_iter().zip([a, b - a, -b]) {
            model.nodes[joint.node].local = Motion::Turn([1., 0., 0.], turn).at(joint.at(1.), 1.);
        }
    }
}

/// 원경의 팔은 한 장짜리 차체에 들어 있다. 변하는 차체만 다시 만들고 나머지 버퍼는 공유한다.
pub fn far(model: &Model, kind: IntercityKind, wire: f64) -> Option<Model> {
    use IntercityKind::*;
    let cars = intercity_cars(kind);
    let powered = |i: usize| match cars[i].model {
        CarModel::Power { .. } => in_use(kind, cars[i].reverse),
        CarModel::Emu { pickup: true, turned, .. } => in_use(kind, turned),
        _ => false,
    };
    let first = (0..cars.len()).find(|&i| powered(i))?;
    let mut shape = match kind {
        Ktx => Arc::new(ktx::far::power_body(true, wire)),
        Sancheon => sancheon::power_at(&sancheon::LOOK, Some(wire)).body,
        Srt => sancheon::power_at(&srt::LOOK, Some(wire)).body,
        Eum | Cheongryong => Arc::new(cars[first].model.build_at(Some(wire))),
        _ => return None,
    };
    // `make_intercity`처럼 겉으로 적는다. 그러지 않으면 밤에 이 차만 실내의 빛을 받는다.
    Arc::make_mut(&mut shape).vertices.iter_mut().for_each(CoachVertex::expose);
    let mut fitted = model.clone();
    for i in (first..cars.len()).filter(|&i| powered(i)) {
        // 첫 그리기는 차체다. 뒤집은 차체는 방향을 바꾼 마디 아래에 있다.
        let body = |d: &&mut crate::model::Draw| d.node == i + 1 || model.nodes[d.node].parent == Some(i + 1);
        let draw = fitted.draws.iter_mut().find(body).expect("a body on the collector car");
        draw.shape = Shape::Coach(shape.clone());
    }
    Some(fitted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::gwangmyeong_yard::WIRE;
    use crate::train::express::{make_detail, rig};
    use crate::train::intercity::make_intercity;

    /// 한 번에 한 종류만 만든다. 뒷차를 돌린 뒤의 실제 습판 꼭짓점과 레일면 기준 바퀴 접점을 본다.
    #[test]
    fn five_express_sets_keep_their_wheels_and_touch_at_all_three_levels() {
        use IntercityKind::*;
        for kind in [Ktx, Sancheon, Srt, Eum, Cheongryong] {
            let kit = Surfaces::default();
            let detail = make_detail(&kit, kind).unwrap();
            let (plain, _) = make_intercity(&kit, kind);
            let radius = rig(kind).unwrap().spec.wheel.value / 2.;
            let mut model = detail.model.clone();
            for wire in [NORMAL, WIRE, NORMAL] {
                align(&mut model, &detail.cars, kind, wire);
                let distant = far(&plain, kind, wire).unwrap();
                assert_eq!(plain.draws.len(), distant.draws.len());
                let (mut up, mut wheels) = (0, 0);
                for (i, car) in detail.cars.iter().enumerate() {
                    let mut arm = vec![];
                    for j in car.joints() {
                        if j.part == Part::Pantograph {
                            arm.push(j);
                        } else {
                            assert_eq!(model.nodes[j.node].local, detail.model.nodes[j.node].local);
                            if j.part == Part::Wheels {
                                assert!((model.world(j.node).elements[13] - radius).abs() < 1e-6, "{kind:?} {i}");
                                wheels += 1;
                            }
                        }
                    }
                    let Some(head) = arm.last() else { continue };
                    assert_eq!(arm.len(), 3);
                    let body = |d: &&crate::model::Draw| d.node == i + 1 || plain.nodes[d.node].parent == Some(i + 1);
                    let (old, new) = (plain.draws.iter().find(body).unwrap(), distant.draws.iter().find(body).unwrap());
                    let size = new.shape.bounding_box();
                    assert!((size.min.y - old.shape.bounding_box().min.y).abs() < 1e-6);
                    if !in_use(kind, car.turned) {
                        for j in arm {
                            assert_eq!(model.nodes[j.node].local, detail.model.nodes[j.node].local);
                        }
                        assert!(size.max.y < NORMAL);
                        continue;
                    }
                    up += 1;
                    let world = model.world(head.node);
                    assert!(world.elements[6].abs() < 1e-7);
                    for level in [&car.near, &car.middle] {
                        let draw = level.iter().map(|&d| &model.draws[d]).find(|d| d.node == head.node).unwrap();
                        let mut bounds = draw.shape.bounding_box();
                        bounds.apply_matrix4(world);
                        assert!((bounds.max.y - wire).abs() < 0.001, "{kind:?} {i} {wire} {:?}", bounds.max);
                    }
                    assert!((size.max.y - wire).abs() < 1e-5, "{kind:?} {i} {wire} {:?}", size.max);
                }
                assert_eq!(up, if matches!(kind, Sancheon | Srt) { 2 } else { 1 });
                assert!(wheels > 0);
            }
        }
    }
}
