//! 8200호대와 장대형 객차. 중경과 같은 외판에 주행 자세의 가동부를 합쳐 차량당 한 번 그린다.
use super::*;

/// 뒤쪽 집전장치는 두 링크의 양 끝을 차체 좌표로 환산한다.
/// 앞쪽에 접어 둔 한 벌과 두 받침은 기관차 외판에 들어 있다.
fn raised(m: &CoachMesh) {
    let rise = 0.20;
    let knee = [0., PIVOT[1] + rise, PIVOT[2] - (ARM[1].powi(2) + ARM[2].powi(2) - rise * rise).sqrt()];
    let y = PIVOT[1] + rise * 2.;
    let z = PIVOT[2];
    m.rod(STEEL, CAST, PIVOT, knee, 0.048, 6., 0.041, true);
    m.box_(STEEL, CAST, knee, [0.216, 0.090, 0.090]);
    m.box_(STEEL, CAST, [0., y, z], [0.672, 0.042, 0.042]);
    for s in SIDES {
        m.rod(STEEL, CAST, [s * 0.035, knee[1], knee[2]], [s * 0.247, y, z], 0.025, 5., 0.019, false);
        m.box_(IRON, CAST, [s * 0.267, y + 0.035, z], [0.042, 0.096, 0.396]);
        let p = z + s * 0.184;
        m.box_(IRON, DARK, [0., y + 0.082, p], [1.074, 0.036, 0.036]);
        for a in SIDES {
            m.rod(STEEL, GREY, [a * 0.532, y + 0.082, p], [a * 0.683, y + 0.060, p], 0.016, 4., 0.016, false);
            m.rod(STEEL, GREY, [a * 0.683, y + 0.060, p], [a * 0.851, y - 0.101, p], 0.016, 4., 0.016, false);
        }
    }
}

fn parked_wipers(m: &CoachMesh) {
    for d in SIDES {
        for s in SIDES {
            let [x, y, z] = wiper_origin(s, d);
            let place = |[a, b, c]: V| [x + a, y + b, z + c];
            let [low, high] = wiper_blade(s, d).map(place);
            let clip = crate::train::geometry::along(low, high, (0.471 - BLADE_ENDS[0][1]) / (BLADE_ENDS[1][1] - BLADE_ENDS[0][1]));
            let arm = place([-0.076 * s, 0.471, -d * 0.61 * 0.471]);
            m.rod(IRON, DARK, [x, y, z], arm, 0.017, 4., 0.014, false);
            m.rod(IRON, CAST, arm, clip, 0.014, 4., 0.011, false);
            m.rod(RUBBERY, DARK, low, high, BLADE_RADIUS, 4., BLADE_RADIUS, true);
        }
    }
}

fn body(i: usize) -> Arc<CoachGeometry> {
    let shell = Shell::new(false);
    if i == 0 {
        locomotive_shell(&shell);
        raised(&shell.body);
        parked_wipers(&shell.body);
    } else {
        coach_shell(&shell);
        gangway(&shell, 1., END, 1.6, i == 6);
        for s in SIDES {
            for end in SIDES {
                door(&shell, s, end);
            }
        }
    }
    let (spacing, radius) = if i == 0 {
        (SPEC.axle_base.value, SPEC.wheel.value * 0.5)
    } else {
        (2.10, 0.43)
    };
    for z in CARS[i].bogies {
        bogie(&shell, z, spacing, radius);
        for s in SIDES {
            wheel_pair(&shell.body, false, radius, z + s * spacing * 0.5, radius);
        }
    }
    let shapes = shell.pack();
    debug_assert!(shapes.glass.indices.is_empty() && shapes.text.indices.is_empty());
    shapes.body
}

pub(super) fn make(_kit: &Surfaces) -> Model {
    let mut model = Model::default();
    let shapes = [body(0), body(1), body(6)];
    for i in 0..CARS.len() {
        let index = match i {
            0 => 0,
            6 => 2,
            _ => 1,
        };
        let mut draw = Draw::new(Shape::Coach(shapes[index].clone()), BODY[usize::from(i == 6)]);
        draw.node = model.node(0, Matrix4::new());
        draw.receive_shadow = true;
        model.push(draw);
    }
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::train::intercity::make_intercity;
    use std::collections::HashSet;

    #[test]
    fn seven_car_shells_keep_axle_contacts_and_the_rear_marker_pair() {
        let kit = Surfaces::default();
        let (model, lengths) = make_intercity(&kit, IntercityKind::Mugunghwa);
        assert_eq!((model.draws.len(), lengths.len()), (7, 7));
        assert!((lengths.iter().sum::<f64>() - 160.58).abs() < 1e-7);
        let (mut total, mut bytes) = (0, 0);
        let mut unique = HashSet::new();
        for (i, draw) in model.draws.iter().enumerate() {
            assert_eq!(draw.node, i + 1);
            assert_eq!(draw.material, BODY[usize::from(i == 6)]);
            assert!(kit.has(draw.material));
            assert!((lengths[i] - if i == 0 { 19.58 } else { 23.5 }).abs() < 1e-7);
            let Shape::Coach(g) = &draw.shape else { panic!() };
            let tris = g.indices.len() / 3;
            assert!((1..9000).contains(&tris));
            total += tris;
            if unique.insert(Arc::as_ptr(g)) {
                bytes += std::mem::size_of_val(g.vertices.as_slice()) + std::mem::size_of_val(g.indices.as_slice());
                assert!(g.indices.iter().all(|&j| (j as usize) < g.vertices.len()));
                assert!(g.vertices.iter().all(|v| v.position.iter().all(|x| x.is_finite())));
            }
            let mut tail = [false; 2];
            let mut front = false;
            for v in &g.vertices {
                let [x, y, z] = v.position.map(f64::from);
                if v.finish[3] == 3 {
                    assert!(i == 6 && (x.abs() - 1.468).abs() < 0.033 && (y - 3.137).abs() < 0.033 && (11.538..11.557).contains(&z));
                    tail[usize::from(x > 0.)] = true;
                }
                if v.finish[3] == 2 {
                    assert!(i == 0 && z < 0.);
                    front = true;
                }
            }
            assert_eq!(tail, [i == 6; 2]);
            assert_eq!(front, i == 0);
            let (centre, half) = if i == 0 { (4.95, 1.50) } else { (7.95, 1.05) };
            for s in SIDES {
                for end in SIDES {
                    for a in SIDES {
                        let axis = centre * end + half * a;
                        assert!(
                            g.vertices.iter().any(|v| {
                                let [x, y, z] = v.position.map(f64::from);
                                (x * s - 0.83).abs() < 1e-5 && y.abs() < 1e-5 && (z - axis).abs() < 1e-5
                            }),
                            "{i} {s} {axis}"
                        );
                    }
                }
            }
        }
        println!("무궁화호 원경 {total}삼각형, {bytes} B");
        assert!(unique.len() == 3 && total < 25_000 && bytes < 1_700_000);
    }

    #[test]
    fn nine_pairs_of_side_windows_one_frosted_pane_and_three_coolers() {
        let g = body(1);
        for s in SIDES {
            let mut windows = [[false; 2]; 9];
            let mut matte = false;
            let mut doors = [[false; 2]; 2];
            let mut coolers = [[false; 2]; 3];
            for v in &g.vertices {
                let [x, y, z] = v.position.map(f64::from);
                if (s * x - 1.609).abs() < 1e-5 && (1.995..2.765).contains(&y) {
                    if v.finish[3] == 30 {
                        let i = ((z + 6.38) / 1.93).round();
                        let dz = z + 6.38 - i * 1.93;
                        assert!((0.0..=8.).contains(&i) && dz.abs() < 0.787);
                        if (dz.abs() - 0.7865).abs() < 1e-5 {
                            windows[i as usize][usize::from(dz > 0.)] = true;
                        }
                    } else if (z + 9.795).abs() < 0.307 && (y - 2.6005).abs() < 0.068 {
                        matte = true;
                    }
                }
                if (s * x - 1.569).abs() < 1e-5 && (y - 2.3405).abs() < 0.341 {
                    let dz = z.abs() - 10.97;
                    if (dz.abs() - 0.206).abs() < 1e-5 {
                        doors[usize::from(z > 0.)][usize::from(dz > 0.)] = true;
                    }
                }
                if (s * x - 0.768).abs() < 1e-5 && (y - 4.138).abs() < 1e-5 {
                    for (k, mid) in [-4.673, 1.346, 7.365].into_iter().enumerate() {
                        let dz = z - mid;
                        if (dz.abs() - 1.8165).abs() < 1e-5 {
                            coolers[k][usize::from(dz > 0.)] = true;
                        }
                    }
                }
            }
            assert_eq!(windows, [[true; 2]; 9]);
            assert_eq!(matte, s < 0.);
            assert_eq!(doors, [[true; 2]; 2]);
            assert_eq!(coolers, [[true; 2]; 3]);
        }
    }

    #[test]
    fn cab_side_windows_are_in_front_of_the_crew_doors() {
        let engine = body(0);
        for s in SIDES {
            for d in SIDES {
                for (half_width, bottom, top, z0, z1) in [(1.472, 2.68, 3.25, 7.14, 7.75), (1.517, 1.105, 3.242, 6.172, 6.818)] {
                    for edge in [bottom, top] {
                        for at in [z0, z1] {
                            assert!(engine.vertices.iter().any(|v| {
                                let [x, y, z] = v.position.map(f64::from);
                                (x * s - half_width).abs() < 1e-5 && (y - edge).abs() < 1e-5 && (z * d - at).abs() < 1e-5
                            }));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn collector_height_and_resting_wipers_match_the_motor_car() {
        let g = body(0);
        let vertices = || g.vertices.iter().map(|v| v.position.map(f64::from));
        assert!((vertices().map(|p| p[1]).fold(0., f64::max) - 4.60).abs() < 1e-5);
        for d in SIDES {
            assert!(vertices().any(|[x, y, z]| (x.abs() - 0.537).abs() < 1e-5 && (y - 4.60).abs() < 1e-5 && (z - 5.66 - d * 0.184).abs() < 0.019));
            for s in SIDES {
                let [x, y, z] = wiper_origin(s, d);
                for [a, b, c] in wiper_blade(s, d) {
                    assert!(vertices().any(|p| (p[0] - x - a).abs() < 1e-5 && (p[1] - y - b).abs() < 1e-5 && (p[2] - z - c).abs() < 1e-5));
                }
            }
        }
    }
}
