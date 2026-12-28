//! 이음·청룡 제어차의 앞덮개·등집·와이퍼와 객차의 금속 마감.
//! https://www.hochgeschwindigkeitszuege.com/suedkorea/ktx-eum.php 의 504호 및
//! https://railtravelstation.com/korail-ktx-703-cheongnyangni-wonju-superior-class/ 의 503호.
//! 청룡의 금색 띠·발판·출입문은 https://www.korea.kr/news/reporterView.do?newsId=148928837 참조.
//! 이음선 폭과 높이, 반사경과 축 각도는 사진과 간섭 여유로 추정했다.
use super::*;

pub(super) fn lock_offset(stock: &Stock) -> f64 {
    // 150301의 닫힌 출입문 테 안쪽 폭 227 px, 중심에서 객실 쪽 열쇠까지 60 px.
    // 모형 문짝 1.076 m에 대입하면 약 284 mm. 좌우 반전은 문 마디에서 처리한다.
    // 청룡 2호차의 열린 문은 약 169 px 중 46 px로 같은 기준 293 mm다.
    if stock.dragon { 0.29 } else { 0.28 }
}

/// eum-005·006과 chr-g1의 고정 문설주. 여닫는 단추판의 검은 면은
/// 4 mm, 단추는 8 mm부터다. 두 면 사이 은테의 폭과 돌출량은 추정이다.
pub(super) fn entry_trim(m: &CoachMesh, side: Skin, s: f64, car: Coach, button: f64) {
    let rim = |border: f64, height: f64| {
        let shape = [1.94, 0.050 + border, 0.17 + border, 0.012 + border];
        let mut p = outline(shape, button, 2.);
        if s > 0. {
            p.reverse();
        }
        p.into_iter().map(|[z, y]| raise(facing(side, z, y), height)).collect::<Vec<_>>()
    };
    let top = rim(0.005, 0.006);
    m.loft(STEEL, RIM, &rim(0.008, -0.002), &top, false);
    m.loft(STEEL, SILVER, &top, &rim(-0.001, 0.005), false);

    // eum-005의 210 px 폭 점검판. 제어차는 가까운 대차의 둥근 아치를
    // 피해서 패널과 그 아래 어두운 틈을 차체 끝 쪽으로 옮긴다.
    let door = car.door();
    let (center, half, slot, width) = if car.cab {
        (door + 0.125, 0.425, door + 0.18, 0.35)
    } else {
        (door, 0.55, door, 0.36)
    };
    frame(m, RUBBERY, SEAM, side, center, [0.86, half, 0.115, 0.02], 0.010, 0.004);
    plate(m, RUBBERY, BLACK, side, slot, [0.60, width, 0.030, 0.01], 0.004);
    trace(
        m,
        RUBBERY,
        SEAM,
        side,
        &[[center - half + 0.03, 0.945], [center + half - 0.03, 0.945]],
        0.012,
        0.004,
    );

    // 한 곳은 흐려 좌우 대칭으로 추정했다. 청룡도 이음과 같은 수로 둔다.
    for i in -2..=2 {
        let p = facing(side, center + 0.42 * half * f64::from(i), 0.832);
        m.rod(STEEL, RIM, raise(p, -0.005), raise(p, 0.004), 0.012, 6., 0.009, true);
    }
}

pub(super) fn finish_for(stock: &Stock, base: Finish, paint: f64) -> Finish {
    // 앞머리의 검은 유광 띠가 승무원문과 승강문을 지나서도 이어진다.
    if paint == NIGHT {
        GLOSS
    } else if stock.dragon && paint == GOLD {
        finish(0.23, 0.45, 0., 0.)
    } else {
        base
    }
}

/// 두 날을 서로를 향해 돌린다. 외피 법선만 축으로 쓰면 안쪽으로 돌 때 날 끝이 곡면을 뚫는다.
/// 실제 왕복각은 미상이다. 양끝이 같은 마디를 쓰므로 뒤 운전실의 회전을 두 번 적용하지 않는다.
pub(super) fn sweep(stock: &Stock, up: V, side: f64) -> Motion {
    let (tilt, angle) = if stock.dragon { (0.187, 0.22) } else { (0.17, 0.24) };
    Motion::Turn(normalize([up[0] + side * tilt, up[1], up[2]]), -side * angle)
}

/// 중경에서도 근경의 와이퍼를 같은 회전축과 모형으로 움직인다. 중경에는 축 아래의
/// 36 mm 볼록한 앞판이 없어, 밑동을 평평한 판에 닿을 때까지 더 내린다.
pub(super) fn middle(m: &CoachMesh, stock: &Stock) {
    let deck = stock.deck();
    for s in SIDES {
        let at = stock.side(s);
        let root = wiper_root(stock, s);
        let base = facing(&deck, stock.screen[0] - 0.07, s * 0.25);
        // 두 조각으로 줄인 중경의 외피는 계산 곡면보다 이 자리에서 약 17 mm 낮다.
        m.rod(RUBBERY, BLACK, raise(base, -0.026), raise(root, 0.05), 0.042, 6., 0.030, true);
        for [d, y, w, h] in stock.hatches {
            let edge = outline([y, w / 2., h / 2., 0.045], d, 1.);
            trace(m, RUBBERY, SEAM, &at, &edge, 0.018, 0.008);
        }
        let b = stock.quarter_bar;
        let bar = [[b, flow(stock.quarter[0], b)], [b + 0.02, flow(stock.quarter[1], b)]];
        trace(m, RUBBERY, SEAM, &at, &bar, 0.055, 0.006);
    }
}

/// 견인구는 코끝에서 -Z를 향한다. 왼쪽 끝은 앞면이 이미 15 mm 물러난 자리여서
/// 근접하면 옆에서 차체와 구멍 사이로 빛이 새지 않도록 측벽을 안쪽까지 돌린다.
pub(super) fn socket(m: &CoachMesh, near: bool) {
    let mut rim = rounded(-0.10, 0.74, 0.20, 0.13, 0.05, if near { 4. } else { 2. });
    let front = -CAB_HALF - 0.006;
    if near {
        let section = |z| rim.iter().map(|[x, y]| [*x, *y, z]).collect::<Vec<V>>();
        m.loft(RUBBERY, BLACK, &section(front), &section(-CAB_HALF + 0.022), true);
    }
    rim.reverse();
    m.fill(RUBBERY, BLACK, &flat_at(front), &rim);
}

/// 검은 연결기 덮개 틈의 양쪽을 접어 올린다. 가운데 고무와 같은 선 위에서 시작하고
/// 6 mm 떨어진 꼭대기를 지나 외피 쪽으로 다시 내려온다.
pub(super) fn bead(m: &CoachMesh, at: Skin, path: &[UV], blue: f64) {
    let points: Vec<_> = path.iter().map(|[u, v]| facing(at, *u, *v)).collect();
    let strip = |i: usize, side: f64| {
        let (p, n) = points[i];
        let along = minus(points[(i + 1).min(points.len() - 1)].0, points[i.saturating_sub(1)].0);
        let across = normalize(cross(n, along)).map(|v| side * v);
        [(0.014, 0.004, -0.55), (0.020, 0.008, 0.), (0.029, 0.001, 0.45)].map(|(w, h, slope)| {
            let v = [0, 1, 2].map(|j| p[j] + across[j] * w + n[j] * h);
            let normal = normalize([0, 1, 2].map(|j| n[j] + slope * across[j]));
            (v, normal)
        })
    };
    for side in SIDES {
        let mut a = strip(0, side);
        for i in 1..points.len() {
            let b = strip(i, side);
            for k in 0..2 {
                let q = [a[k], a[k + 1], b[k + 1], b[k]];
                patch4(m, PAINTED, blue, q.map(|p| p.0), q.map(|p| p.1));
            }
            a = b;
        }
    }
}

/// 전조등 유리 아래에서 흰 렌즈와 은색 받침 사이를 잇는 경사진 은테.
pub(super) fn reflector(m: &CoachMesh, at: Skin, [d, x]: UV) {
    let ring = |i: usize| {
        let a = TAU * i as f64 / 12.;
        let (du, dv) = (js::sin(a) / 0.76, js::cos(a));
        [(0.033, 0.012), (0.039, 0.009)].map(|(r, h)| {
            let (p, n) = facing(at, d + r * du, x + r * dv);
            let out = normalize(minus(p, at(d, x)));
            let normal = normalize([0, 1, 2].map(|j| n[j] + 0.5 * out[j]));
            (raise((p, n), h), normal)
        })
    };
    let mut a = ring(0);
    for k in 1..=12 {
        let b = ring(k);
        let q = [a[0], a[1], b[1], b[0]];
        patch4(m, finish(0.18, 0.74, 0., 0.), SILVER, q.map(|p| p.0), q.map(|p| p.1));
        a = b;
    }
}

/// 사다리꼴 이마등. 발광판 네 변의 6·4개 구간을 맞추고 둘레를 검은 유리 안쪽까지 접는다.
/// 안쪽은 휘어진 등면, 바깥은 덱 곡면을 따르므로 위쪽 양 끝도 바탕판에서 떨어지지 않는다.
pub(super) fn visor(m: &CoachMesh, stock: &Stock) {
    let deck = stock.deck();
    let band = |u: f64, v: f64| {
        [(0.095, 0.120, 0.155, 0.010), (0.12, 0.140, 0.180, 0.013), (0.133, 0.155, 0.195, 0.002)].map(|(h, a, b, lift)| {
            let d = mix(stock.brow - h, stock.brow + h, u);
            let w = mix(a, b, u);
            let (_, n) = facing(&deck, d, mix(-w, w, clamp(v, 0.0005, 0.9995)));
            (raise((deck(d, mix(-w, w, v)), n), lift), n)
        })
    };
    for side in [0., 1.] {
        for (n, horizontal) in [(6, true), (4, false)] {
            let row = |k: i32| {
                let t = k as f64 / n as f64;
                if horizontal { band(side, t) } else { band(t, side) }
            };
            let mut a = row(0);
            for i in 1..=n {
                let b = row(i);
                for (j, f, color) in [(0, STEEL, SILVER), (1, COATED, FRAMES)] {
                    let q = [a[j], b[j], b[j + 1], a[j + 1]];
                    patch4(m, f, color, q.map(|v| v.0), q.map(|v| v.1));
                }
                a = b;
            }
        }
    }
}

/// 두 단 중 아랫단의 빗금 안쪽에만 미끄럼 방지 홈을 둔다. 홈 간격은 추정이다.
pub(super) fn tread(m: &CoachMesh, side: f64, a: f64, y: f64, long: f64) {
    for k in 1..=5 {
        let x = side * (a + 0.030 * k as f64);
        let z = long * 0.5 - 0.015;
        m.sheet(IRON, FRAMES, &top_at(y + 0.016), x - 0.003, z, x + 0.003, -z, None);
    }
}

/// 아래팔과 접힌 위팔의 축 간격이 16·27 mm에 불과하다. 횡보 가운데를 솟게 구부려
/// 마디가 접히는 동안에도 양쪽 팔 사이에 여유를 둔다. 단면과 구부림은 모형용 추정이다.
pub(super) fn bridge(m: &CoachMesh, z: f64, end: f64, r: f64, sides: f64) {
    let path = [[-end, 0.], [-0.130, 0.], [-0.075, 0.053], [0.075, 0.053], [0.130, 0.], [end, 0.]];
    let c = rgb(0x83888b);
    m.tube(STEEL, c, &path.map(|[x, y]| [x, y, z]), r, sides, false);
    for s in SIDES {
        let p = |k: usize| {
            let a = s * TAU * k as f64 / sides;
            [s * end, r * js::cos(a), z + r * js::sin(a)]
        };
        for k in 1..sides as usize - 1 {
            m.tri(STEEL, c, p(0), p(k), p(k + 1));
        }
    }
}

/// 503·504호 사선 사진의 작은 옆창은 위 모서리를 따라 뒤쪽이 높다.
pub(super) fn slider(m: &CoachMesh, at: Skin, d: f64, y: f64) {
    let tilt = |u: f64, v: f64| at(u, v + 0.22 * (u - d));
    frame(m, RUBBERY, BLACK, &tilt, d, [y, 0.235, 0.13, 0.05], 0.030, 0.004);
    frame(m, STEEL, rgb(0x52565a), &tilt, d, [y, 0.222, 0.117, 0.04], 0.007, 0.007);
}

/// 하부 통풍구의 짙은 틈 위에 아래로 향한 날 한 장을 더한다.
pub(super) fn louvre(m: &CoachMesh, at: Skin, z: f64, y: f64) {
    let p = |offset: f64, dy: f64, h: f64| {
        let (p, n) = facing(at, z + offset, y + dy);
        let normal = normalize([n[0], n[1] + 0.45, n[2]]);
        (raise((p, n), h), normal)
    };
    let q = [p(-0.29, 0.011, 0.003), p(-0.29, 0., 0.010), p(0.29, 0., 0.010), p(0.29, 0.011, 0.003)];
    patch4(m, STEEL, rgb(0x6a7786), q.map(|p| p.0), q.map(|p| p.1));
}

/// 기존 편성 검사에서 실제 양 끝 제어차의 근·중경 마디를 함께 확인한다.
#[cfg(test)]
pub(super) fn check_wipers(model: &Model, car: &Car, stock: &Stock) {
    let mut n = 0;
    for j in car.joints().iter().filter(|j| j.part == Part::Wiper) {
        let s = SIDES[n];
        n += 1;
        let mut shapes = vec![];
        for stage in [&car.near, &car.middle] {
            let mut drawings = stage.iter().map(|k| &model.draws[*k]).filter(|draw| draw.node == j.node);
            let Shape::Coach(g) = &drawings.next().unwrap().shape else { panic!() };
            assert!(drawings.next().is_none());
            shapes.push(g);
        }
        assert!(Arc::ptr_eq(shapes[0], shapes[1]));
        // 회전 마디는 운전실의 진행방향을 기준으로 계산한다. 뒤차도 같은 국소 좌표다.
        let deck = stock.deck();
        let mut outer = [0_f64; 2];
        for step in 0_usize..=40 {
            let pose = j.at(step as f64 / 40.);
            for v in &shapes[0].vertices {
                let [x, y, z] = v.position.map(f64::from);
                let p = *v3(x, y, z).apply_matrix4(pose);
                let d = p.z + CAB_HALF;
                assert!((0.22..0.92).contains(&(s * p.x)), "{step} {p:?}");
                assert!(p.y > deck(d, p.x)[1] + 0.001, "{step} {p:?}");
                if d > stock.screen[0] + 0.23 {
                    assert!(d < stock.screen[1] && p.x.abs() < windscreen(stock, d));
                }
                if step == 0 || step == 40 {
                    outer[step / 40] = outer[step / 40].max(s * p.x);
                }
            }
        }
        assert!(outer[0] - outer[1] > 0.08);
    }
    assert_eq!(n, 2);
}

#[cfg(test)]
mod tests {
    use super::super::super::cheongryong::LONG;
    use super::*;

    #[test]
    fn entry_trim_stays_on_the_skin_above_the_bogie_cutout() {
        for stock in [&EUM, &LONG] {
            for &car in stock.cars {
                let door = car.door();
                let button = door + if car.cab { 0.735 } else { -0.735 };
                for side in SIDES {
                    let m = mesh();
                    entry_trim(&m, &plain(stock, side), side, car, button);
                    let g = m.take().body;
                    let mut studs = Vec::new();
                    for v in &g.vertices {
                        let [x, y, z] = v.position.map(f64::from);
                        assert!((1.46..1.59).contains(&(x * side)));
                        assert!(z.abs() < car.end());
                        if y > 1. {
                            assert!((z - button).abs() < 0.059 && (z - door).abs() > 0.67);
                            assert!((1.76..2.12).contains(&y));
                        } else {
                            assert!(y > hem_at(car, z) + 0.020, "{y} at {z}");
                            if (0.81..0.85).contains(&y) {
                                studs.push(z);
                            }
                        }
                    }
                    studs.sort_by(f64::total_cmp);
                    assert_eq!(studs.windows(2).filter(|w| w[1] - w[0] > 0.10).count(), 4);
                }
            }
        }
    }

    #[test]
    fn lock_is_on_the_cabin_side_of_both_leaves() {
        assert_eq!(lock_offset(&LONG), 0.29);
        assert_eq!(finish_for(&LONG, PAINTED, NIGHT), GLOSS);
        assert_eq!(finish_for(&LONG, PAINTED, GOLD), finish(0.23, 0.45, 0., 0.));
        assert_eq!(finish_for(&EUM, PAINTED, GOLD), PAINTED);
        assert_eq!(finish_for(&EUM, PAINTED, NIGHT), GLOSS);
        assert_eq!(finish_for(&EUM, PAINTED, EUM.blue), PAINTED);
        for (stock, pixels, delta) in [(&EUM, 227., 60.), (&LONG, 169., 46.)] {
            let estimate = (DOOR[1] - 0.012) * 2. * delta / pixels;
            assert!((lock_offset(stock) - estimate).abs() < 0.005);
            for s in SIDES {
                for reverse in [false, true] {
                    let leaf = leaf(stock, s, reverse, true);
                    let out = if reverse { 1. } else { -1. };
                    // 돌린 마디는 4−y와 −z로 복원한다. 중심점이 나오는 원판 한가운데를 찾는다.
                    assert!(leaf.body.vertices.iter().any(|v| {
                        let [x, y, z] = v.position.map(f64::from);
                        let (y, z) = if reverse { (4. - y, -z) } else { (y, z) };
                        x * s > 1.56 && (y - 1.80).abs() < 0.001 && (z + out * lock_offset(stock)).abs() < 0.001
                    }));
                }
            }
        }
    }

    #[test]
    fn dragon_brow_and_steps_face_out() {
        let m = mesh();
        visor(&m, &LONG);
        let bezel = m.take().body;
        assert_eq!(bezel.indices.len() / 3, 80);
        for tri in bezel.indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| bezel.vertices[tri[k] as usize].position.map(f64::from));
            assert!(cross(minus(b, a), minus(c, a))[1] > 0.);
        }
        for s in SIDES {
            let step = step(&LONG, s);
            let g = &step.body;
            assert_eq!(g.indices.len() / 3, 146);
            let mut marked = 0;
            for tri in g.indices.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|k| g.vertices[tri[k] as usize].position.map(f64::from));
                if [0.665, 0.955].into_iter().any(|y| (0.0159..0.0176).contains(&(a[1] - y))) {
                    assert!(cross(minus(b, a), minus(c, a))[1] > 0.);
                    marked += 1;
                }
            }
            assert_eq!(marked, 50);
        }
    }

    #[test]
    fn dragon_bellows_have_two_outward_faces() {
        let car = LONG.cars[1];
        for d in SIDES {
            for near in [false, true] {
                let m = mesh();
                gangway(&m, &LONG, car, d, near);
                let g = m.take().body;
                for s in SIDES {
                    let mut faces = 0;
                    for tri in g.indices.chunks_exact(3) {
                        let [a, b, c] = [0, 1, 2].map(|k| g.vertices[tri[k] as usize].position.map(f64::from));
                        if [a, b, c]
                            .iter()
                            .all(|[x, y, z]| s * x > 1.3 && (1.1..3.1).contains(y) && d * z > car.end() + 0.04 && d * z < car.half(&LONG) - 0.04)
                        {
                            assert!(s * cross(minus(b, a), minus(c, a))[0] > 0.);
                            faces += 1;
                        }
                    }
                    assert!(faces > 0);
                }
            }
        }
    }

    #[test]
    fn dragon_crossbars_clear_the_lower_arm() {
        let pickup = collector(&LONG);
        let [rest, angle] = PANTO_TURNS[1];
        let mut seen = [false; 2];
        for v in &pickup.upper.body.vertices {
            let [x, y, z] = v.position.map(f64::from);
            if x.abs() < 0.09 && z > 0.50 {
                seen[(z > 0.9) as usize] = true;
                for i in 0..=40 {
                    let t = rest + angle * i as f64 / 40.;
                    // 아래팔 국소 좌표의 높이. 가장 굵은 곳의 반지름도 50 mm 이하다.
                    assert!(y * js::cos(t) - z * js::sin(t) > 0.053);
                }
            }
        }
        assert_eq!(seen, [true; 2]);
        let top = pickup.head.body.vertices.iter().map(|v| f64::from(v.position[1])).fold(0., f64::max);
        assert!((top - 0.093).abs() < 1e-6);
    }

    #[test]
    fn middle_has_both_hatches_and_a_closed_tow_cover() {
        for stock in [&EUM, &LONG] {
            let m = mesh();
            middle(&m, stock);
            cover(&m, stock, false);
            let g = m.take().body;
            assert!(g.indices.len() / 3 < 400);
            for s in SIDES {
                for [d, y, w, h] in stock.hatches {
                    assert!(g.vertices.iter().any(|v| {
                        let [x, vy, z] = v.position.map(f64::from);
                        x * s > 1. && (z + CAB_HALF - d).abs() < w / 2. && (vy - y - h / 2.).abs() < 0.016
                    }));
                }
            }
            assert!(g.vertices.iter().any(|v| v.position[2] < (-CAB_HALF - 0.060) as f32));
            assert!(g.vertices.iter().any(|v| v.position[0].abs() < 0.02 && v.position[1] > 1.48));
        }
    }
}
