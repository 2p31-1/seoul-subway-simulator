use super::*;

#[test]
fn ktx_fits_its_place_and_budget() {
    let set = ktx_set();
    assert_eq!(set.cars.len(), 20);
    let lengths = crate::train::intercity::intercity_lengths(IntercityKind::Ktx);
    let mut seen = std::collections::HashMap::new();
    for (i, car) in set.cars.iter().enumerate() {
        assert!(car.near.iter().all(|d| !car.middle.contains(d)), "{i} 두 단계가 같은 그리기를 쓴다");
        for (list, limit) in [(&car.near, 170_000), (&car.middle, 9_000)] {
            let triangles: usize = list.iter().map(|d| if let Shape::Coach(g) = &set.model.draws[*d].shape { g.indices.len() / 3 } else { 0 }).sum();
            assert!(triangles < limit, "{i}: {triangles}");
        }
        for d in car.near.iter().chain(&car.middle).chain(&car.steps) {
            let Shape::Coach(g) = &set.model.draws[*d].shape else { panic!() };
            seen.insert(Arc::as_ptr(g), g.vertices.len() * 40 + g.indices.len() * 4);
            let size = set.model.draws[*d].shape.bounding_box();
            assert!(size.max.y < 4.75 && size.min.y > -0.05, "{i} 높이 {size:?}");
            assert!(size.max.x < 1.68, "{i} 너비 {size:?}");
            // 관절 대차와 돌아 나온 고압선은 이웃 차 쪽으로 넘어간다.
            assert!(size.max.z < lengths[i] / 2. + 2.2 && size.min.z > -lengths[i] / 2. - 2.2, "{i} 길이 {size:?}");
            assert!(g.vertices.iter().all(|v| v.position.iter().all(|c| c.is_finite())));
        }
    }
    let bytes: usize = seen.values().sum();
    println!("모양 {}개, {:.1} MB", seen.len(), bytes as f64 / 1e6);
    assert!(bytes < 40_000_000, "{bytes}");
}

#[test]
fn doors_close_back_to_their_place() {
    let set = ktx_set();
    let car = &set.cars[5];
    let closed = car.doors([0., 0.]).unwrap();
    assert_eq!(closed[0].1.elements, car.leaves.unwrap()[0].1.elements);
    let open = car.doors([1., 0.]).unwrap();
    assert!((open[0].1.elements[14] - 0.97).abs() < 1e-6 && open[1].1.elements[14] == 0.);
    // 돌려 이은 차는 반대쪽 문이 열린다.
    let turned = set.cars[15].doors([1., 0.]).unwrap();
    assert!(turned[0].1.elements[14] == 0. && turned[1].1.elements[14] > 0.9);
}

#[test]
fn rigs_match_their_trains() {
    use crate::train::intercity::intercity_lengths;
    for kind in [IntercityKind::Ktx, IntercityKind::Sancheon, IntercityKind::Eum, IntercityKind::Cheongryong, IntercityKind::Mugunghwa, IntercityKind::Itx] {
        if let Some(rig) = rig(kind) {
            rig::check(rig, &intercity_lengths(kind));
        }
    }
    let joint = rig::Joint { part: rig::Part::Wiper, node: 1, home: Matrix4::new(), motion: rig::Motion::Slide([0., 2., 0.]) };
    assert_eq!(joint.at(0.5).elements[13], 1.);
    assert_eq!(rig::read(&[[0., 2.], [10., 4.]], 5.), 3.);
}
