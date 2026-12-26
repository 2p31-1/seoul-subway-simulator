//! 이음 제어차의 앞덮개·등집·와이퍼와 객차의 금속 마감.
//! https://www.hochgeschwindigkeitszuege.com/suedkorea/ktx-eum.php 의 504호 및
//! https://railtravelstation.com/korail-ktx-703-cheongnyangni-wonju-superior-class/ 의 503호.
//! 505호를 직접 잰 값은 없다. 이음선 폭과 높이, 반사경과 축 각도는 사진과 간섭 여유로 추정했다.
use super::*;

pub(super) fn lock_offset(stock: &Stock) -> f64 {
    // 150301의 닫힌 출입문 테 안쪽 폭 227 px, 중심에서 객실 쪽 열쇠까지 60 px.
    // 모형 문짝 1.076 m에 대입하면 약 284 mm. 좌우 반전은 문 마디에서 처리한다.
    if stock.dragon { 0.25 } else { 0.28 }
}

pub(super) fn finish_for(stock: &Stock, base: Finish, paint: f64) -> Finish {
    // 앞머리의 검은 유광 띠가 승무원문과 승강문을 지나서도 이어진다.
    if !stock.dragon && paint == NIGHT { GLOSS } else { base }
}

/// 두 날을 서로를 향해 돌린다. 외피 법선만 축으로 쓰면 안쪽으로 돌 때 날 끝이 곡면을 뚫는다.
/// 실제 왕복각은 미상이다. 양끝이 같은 마디를 쓰므로 뒤 운전실의 회전을 두 번 적용하지 않는다.
pub(super) fn sweep(up: V, side: f64) -> Motion {
    Motion::Turn(normalize([up[0] + side * 0.17, up[1], up[2]]), -side * 0.24)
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
pub(super) fn check_wipers(model: &Model, car: &Car) {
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
        let deck = EUM.deck();
        let mut outer = [0_f64; 2];
        for step in 0_usize..=40 {
            let pose = j.at(step as f64 / 40.);
            for v in &shapes[0].vertices {
                let [x, y, z] = v.position.map(f64::from);
                let p = *v3(x, y, z).apply_matrix4(pose);
                let d = p.z + CAB_HALF;
                assert!((0.22..0.92).contains(&(s * p.x)), "{step} {p:?}");
                assert!(p.y > deck(d, p.x)[1] + 0.001, "{step} {p:?}");
                if d > EUM.screen[0] + 0.23 {
                    assert!(d < EUM.screen[1] && p.x.abs() < windscreen(&EUM, d));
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
    fn lock_is_on_the_cabin_side_of_both_leaves() {
        assert_eq!(lock_offset(&LONG), 0.25);
        assert_eq!(finish_for(&LONG, PAINTED, NIGHT), PAINTED);
        assert_eq!(finish_for(&EUM, PAINTED, NIGHT), GLOSS);
        assert_eq!(finish_for(&EUM, PAINTED, EUM.blue), PAINTED);
        let estimate = (DOOR[1] - 0.012) * 2. * 60. / 227.;
        assert!((lock_offset(&EUM) - estimate).abs() < 0.005);
        for s in SIDES {
            for reverse in [false, true] {
                let leaf = leaf(&EUM, s, reverse, true);
                let out = if reverse { 1. } else { -1. };
                // 돌린 마디는 4−y와 −z로 복원한다. 중심점이 나오는 원판 한가운데를 찾는다.
                assert!(leaf.body.vertices.iter().any(|v| {
                    let [x, y, z] = v.position.map(f64::from);
                    let (y, z) = if reverse { (4. - y, -z) } else { (y, z) };
                    x * s > 1.56 && (y - 1.80).abs() < 0.001 && (z + out * 0.28).abs() < 0.001
                }));
            }
        }
    }

    #[test]
    fn middle_has_both_hatches_and_a_closed_tow_cover() {
        let m = mesh();
        middle(&m, &EUM);
        cover(&m, &EUM, false);
        let g = m.take().body;
        assert!(g.indices.len() / 3 < 400);
        for s in SIDES {
            for [d, y, w, h] in EUM.hatches {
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
