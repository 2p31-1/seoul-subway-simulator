use super::*;

mod assembly;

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
            let draw = &set.model.draws[*d];
            let mut size = draw.shape.bounding_box();
            size.apply_matrix4(set.model.world(draw.node));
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

/// 모든 차종의 간단한 모형에 불이 켜진 창이 있고, 그 밝기가 가까운 모형을 그린 그림에서 잰 값과 화면에서 10 안이다.
/// 옆면과 20도쯤으로 본 창 전체의 평균(G)이고, 가려지지 않은 창들의 가운데 값이다.
/// 줄마다 `room`은 창 높이의 객실빛, `skim`은 셰이더의 같은 이름, `rest`는 중간 모형의 그림에서 되짚은 비침의 빛이다.
#[test]
fn lit_windows_match_the_saloon_seen_through_the_glass() {
    use IntercityKind::*;
    type Row = (IntercityKind, f64, f64, Option<[f64; 2]>, [f64; 2]);
    let screen = |x: f64| {
        let y = (x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14);
        255. * if y <= 0.0031308 { 12.92 * y } else { 1.055 * y.powf(1. / 2.4) - 0.055 }
    };
    let kit = Surfaces::default();
    // (차종, room, skim, 낮의 [rest, 가까운 값], 밤의 [rest, 가까운 값]). 청룡의 낮은 가려서 재지 못했다.
    let seen: [Row; 13] = [
        (Itx, 0.127, 0.40, Some([0.055, 112.]), [-0.005, 109.]),
        (Ktx, 0.081, 0.36, Some([0.030, 67.]), [0.006, 62.]),
        (Sancheon, 0.106, 0.30, Some([0.020, 42.]), [0.004, 47.]),
        (Sancheon, 0.093, 0.35, Some([0.021, 98.]), [-0.002, 105.]),
        (Eum, 0.133, 0.31, Some([0.041, 58.]), [-0.013, 48.]),
        (Eum, 0.159, 0.35, Some([0.015, 75.]), [-0.040, 68.]),
        (Cheongryong, 0.124, 0.34, None, [-0.001, 58.]),
        (Cheongryong, 0.139, 0.37, None, [-0.028, 71.]),
        (Cheongchun, 0.119, 0.28, Some([0.019, 74.]), [-0.002, 82.]),
        (Cheongchun, 0.119, 0.28, Some([0.011, 52.]), [-0.008, 61.]),
        (Cheongchun, 0.119, 0.29, Some([0.014, 74.]), [-0.006, 71.]),
        (Mugunghwa, 0.126, 0.29, Some([0.055, 68.]), [0., 79.]),
        (Mugunghwa, 0.121, 0.25, Some([0.006, 67.]), [-0.005, 103.]),
    ];
    for kind in [Itx, Ktx, Sancheon, Srt, Eum, Cheongryong, Maeum, Cheongchun, Mugunghwa] {
        let set = make_detail(&kit, kind).unwrap();
        let mut panes = std::collections::BTreeSet::new();
        for (i, car) in set.cars.iter().enumerate() {
            let mut lit = false;
            for draw in car.middle.iter().map(|d| &set.model.draws[*d]) {
                let Shape::Coach(g) = &draw.shape else { panic!() };
                // `front`가 1/255인 것은 무궁화호의 맨 뒤 문이고, 따로 시험한다.
                for v in g.vertices.iter().filter(|v| matches!(v.finish[3], 30 | 34 | 90) && v.finish[1] != 1) {
                    // `side`가 0이면 셰이더가 비스듬한 빛을 넣지 않는다.
                    assert!(v.finish[1] > 100 && v.finish[0] > 0 && v.finish[2] > 0, "{kind:?} {i}: {:?}", v.finish);
                    panes.insert([v.finish[1], v.finish[0]]);
                    lit = true;
                }
            }
            // 기관차와 동력차에는 객실이 없다.
            assert!(lit || i == 0 || i + 1 == set.cars.len(), "{kind:?} {i}");
        }
        let rows: Vec<&Row> = seen.iter().filter(|r| r.0 == kind).collect();
        // 마음과 SRT는 옆 창을 잰 그림이 없어 밝기를 견주지 않는다.
        assert_eq!(rows.is_empty(), matches!(kind, Maeum | Srt));
        let fits = |pane: &[u8; 2], row: &Row| {
            let [front, side] = pane.map(|b| f64::from(b) / 255.);
            let &(_, room, skim, day, night) = row;
            // 노출과, 창틀의 안쪽이 받는 바깥빛
            let near = |exposure: f64, light: f64, [rest, want]: [f64; 2]| {
                let glow = (1. - skim) * front * room + skim * side * (0.99 + 0.58 * light) + rest;
                (screen(exposure * glow.max(0.)) - want).abs() < 10.
            };
            day.is_none_or(|d| near(0.57, 0.37, d)) && near(1.01, 0.067, night)
        };
        for row in &rows {
            assert!(panes.iter().any(|p| fits(p, row)), "{row:?}: {panes:?}");
        }
        for pane in &panes {
            assert!(rows.is_empty() || rows.iter().any(|r| fits(pane, r)), "{kind:?}: {pane:?}");
        }
    }
}

/// 간단한 모형의 운전실 옆창은 앞유리와 갈라져 있다. 새마을은 면이 따로라 1, KTX는 한 장이라 2로 표시한다.
#[test]
fn distant_cab_side_windows_are_marked() {
    use IntercityKind::*;
    let kit = Surfaces::default();
    for (kind, want) in [(Itx, vec![0, 1]), (Ktx, vec![2])] {
        let set = make_detail(&kit, kind).unwrap();
        for i in [0, set.cars.len() - 1] {
            let mut marks = std::collections::BTreeSet::new();
            for draw in set.cars[i].middle.iter().map(|d| &set.model.draws[*d]) {
                let Shape::Coach(g) = &draw.shape else { panic!() };
                marks.extend(g.vertices.iter().filter(|v| v.finish[3] == 33).map(|v| v.finish[2]));
            }
            assert_eq!(marks.into_iter().collect::<Vec<_>>(), want, "{kind:?} {i}");
        }
    }
}

/// 모든 차종의 두 단계가 하늘 밑의 면을 가지고, 가까운 차체에는 차 안의 면이 따로 남는다.
#[test]
fn every_set_shows_its_outside_to_the_sky() {
    use IntercityKind::*;
    let kit = Surfaces::default();
    for kind in [Ktx, Sancheon, Srt, Eum, Cheongryong, Cheongchun, Itx, Maeum, Mugunghwa] {
        let set = make_detail(&kit, kind).unwrap();
        for (i, car) in set.cars.iter().enumerate() {
            // 바깥 삼각형과 안쪽 삼각형의 수.
            let count = |list: &[usize]| {
                let mut n = [0; 2];
                for draw in list.iter().map(|d| &set.model.draws[*d]) {
                    let Shape::Coach(g) = &draw.shape else { panic!() };
                    let (all, first) = g.parted();
                    assert!(first == all.len() || !kit.material(draw.material).transparent, "{kind:?} {i} 유리");
                    assert!(g.vertices.iter().all(|v| !v.outside() || v.finish[2] <= 4), "{kind:?} {i} 빛나는 면");
                    n = [n[0] + (all.len() - first) / 3, n[1] + first / 3];
                }
                n
            };
            let (near, middle) = (count(&car.near), count(&car.middle));
            assert!(near[0] > 1000 && near[1] > 1000 && middle[0] > 100, "{kind:?} {i}: {near:?} {middle:?}");
        }
    }
}

#[test]
fn each_lamp_circuit_switches_alone() {
    // 등마다 밝기가 있는 꼭짓점의 수: 전조등, 후미등, 객실, 운전실, 표시기, 운전대
    let count = |set: &Detail| {
        let mut n = [0usize; 6];
        for (i, car) in set.cars.iter().enumerate() {
            for d in car.near.iter().chain(&car.middle) {
                let draw = &set.model.draws[*d];
                let Shape::Coach(g) = &draw.shape else { panic!() };
                n[4] += (draw.material == PRINT) as usize;
                for v in g.vertices.iter().filter(|v| v.finish[2] > 0) {
                    match v.finish[3] {
                        2 => n[0] += 1,
                        3 => n[1] += 1,
                        1 if i == 0 || i == 19 => n[5] += 1,
                        1 | 20..=27 | 30 => n[if i == 0 || i == 19 { 3 } else { 2 }] += 1,
                        _ => {}
                    }
                }
            }
        }
        n
    };
    let on = count(&ktx_lit(Circuits::ON));
    assert!(on.iter().all(|n| *n > 0), "{on:?}");
    let cases = [
        Circuits { front: false, ..Circuits::ON },
        Circuits { tail: false, ..Circuits::ON },
        Circuits { saloon: false, ..Circuits::ON },
        Circuits { cab: false, ..Circuits::ON },
        Circuits { board: false, ..Circuits::ON },
        Circuits { desk: false, ..Circuits::ON },
    ];
    for (k, lights) in cases.into_iter().enumerate() {
        let now = count(&ktx_lit(lights));
        for j in 0..6 {
            assert_eq!(now[j], if j == k { 0 } else { on[j] }, "{lights:?} {j}");
        }
    }
}

#[test]
fn moving_parts_have_their_joints() {
    use rig::Part;
    let set = ktx_set();
    for (i, car) in set.cars.iter().enumerate() {
        let count = |part: Part| car.joints.iter().filter(|j| j.part == part).count();
        // 관절 대차는 앞차가 하나씩, 가운데 차가 뒤쪽 것까지 가진다.
        let trucks = if [0, 9, 19].contains(&i) { 2 } else { 1 };
        assert_eq!([count(Part::Bogie), count(Part::Wheels)], [trucks, trucks * 2], "{i}");
        let end = i == 0 || i == 19;
        assert_eq!([count(Part::Wiper), count(Part::Pantograph)], if end { [2, 3] } else { [0, 0] }, "{i}");
        assert_eq!([count(Part::Door(0)), count(Part::Door(1))], if end { [0, 0] } else { [1, 1] }, "{i}");
    }
    // 편 집전장치만 전차선 높이에 닿고, 발판은 문이 열려야 문턱 밖으로 나온다.
    let head = |i: usize| set.model.world(set.cars[i].joints.iter().rfind(|j| j.part == Part::Pantograph).unwrap().node).elements[13];
    assert!((head(19) - 4.5).abs() < 1e-6 && head(0) < 4.42, "{} {}", head(0), head(19));
    let step = set.cars[5].joints.iter().find(|j| j.part == Part::Door(1)).unwrap();
    assert_eq!([step.at(0.).elements[12], step.at(1.).elements[12]], [-0.30, 0.]);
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
    for kind in [IntercityKind::Ktx, IntercityKind::Sancheon, IntercityKind::Eum, IntercityKind::Cheongryong, IntercityKind::Mugunghwa, IntercityKind::Itx, IntercityKind::Srt, IntercityKind::Cheongchun, IntercityKind::Maeum] {
        if let Some(rig) = rig(kind) {
            rig::check(rig, &intercity_lengths(kind));
        }
    }
    let joint = rig::Joint { part: rig::Part::Wiper, node: 1, home: Matrix4::new(), motion: rig::Motion::Slide([0., 2., 0.]) };
    assert_eq!(joint.at(0.5).elements[13], 1.);
    assert_eq!(rig::read(&[[0., 2.], [10., 4.]], 5.), 3.);
}
