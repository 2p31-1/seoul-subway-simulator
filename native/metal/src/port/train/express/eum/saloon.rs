//! 이음 객실. 좌석·팔걸이·선반은 기존 메시와 그 좌표계를 그대로 쓴다.
//! 우등실 703편 좌석 앞뒤와 충전부 https://railtravelstation.com/korail-ktx-703-cheongnyangni-wonju-superior-class/
//! 일반실 등판과 객실 전경 https://m.korea.kr/news/reporterView.do?newsId=148882857
//! 치수는 등판 폭, 충전함 폭과 창 간격에 대한 사진 비례로 추정했다.
use super::*;

/// 이음 1호차 발판. 상단은 의자 다리에, 넓어진 하단은 홈이 있는 발판에 물린다.
pub(super) fn footrest(m: &CoachMesh, shell: f64) {
    let section = |w: f64, y: f64, z: f64| [[-w, y, z - 0.012], [-w, y, z + 0.012], [w, y, z + 0.012], [w, y, z - 0.012]];
    let rings = [
        section(0.041, 0.292, 0.184),
        section(0.030, 0.261, 0.239),
        section(0.030, 0.190, 0.302),
        section(0.045, 0.158, 0.316),
    ];
    for pair in rings.windows(2) {
        m.loft(indoor(0.42), tint(shell, 0.94), &pair[1], &pair[0], true);
    }
}

/// 좁은 흰 덮개 양옆으로 드러나는 남색 쿠션. 단면은 등받이 쪽에서 닫힌다.
fn headrest(m: &CoachMesh, cloth: f64) {
    for s in SIDES {
        let pads = [
            (0.948, 0.013, 0.299),
            (0.978, 0.035, 0.230),
            (1.062, 0.044, 0.211),
            (1.126, 0.039, 0.237),
            (1.156, 0.014, 0.337),
        ]
        .map(|(y, w, z)| {
            let at = |k: f64, depth: f64| [s * (0.114 + k * w), y, depth];
            let back = 0.324 + (y - 0.948) * 0.22;
            vec![at(0., back), at(0., z + 0.012), at(0.33, z), at(0.86, z + 0.009), at(1., back)]
        });
        super::super::parts::skin(m, indoor(0.40), tint(cloth, 0.70), &pads, |p| [s * 0.126, p[1], 0.297]);
    }
}

/// 접상의 아래쪽 수납부. 주머니의 윗입술과 인쇄물 단면은 뒷자리에서 보인다.
fn pocket(m: &CoachMesh, shell: f64) {
    let lit = indoor(0.40);
    let face = |w: f64, y: f64, z: f64| [[-w, y, z], [w, y, z]];
    let [a, b] = face(0.129, 0.257, 0.238);
    let [c, d] = face(0.162, 0.344, 0.350);
    let [e, f] = face(0.162, 0.349, 0.339);
    m.quad(lit, tint(shell, 0.90), a, b, d, c, None, None, None);
    m.quad(lit, IVORY, c, d, f, e, None, None, None);
    m.quad(
        lit,
        tint(shell, 0.66),
        e,
        f,
        [0.162, 0.313, 0.228],
        [-0.162, 0.313, 0.228],
        None,
        None,
        None,
    );
    for s in SIDES {
        m.quad(
            lit,
            tint(shell, 0.78),
            [s * 0.129, 0.257, 0.238],
            [s * 0.162, 0.344, 0.350],
            [s * 0.162, 0.425, 0.320],
            [s * 0.129, 0.353, 0.210],
            None,
            None,
            None,
        );
    }
    for (x, h, c, z) in [
        (-0.013, 0.408, 0xe1dccf, 0.293),
        (0.009, 0.395, 0x9aa9ae, 0.302),
        (-0.008, 0.386, 0xc7c5bd, 0.312),
    ] {
        m.quad(
            lit,
            rgb(c),
            [x - 0.116, 0.330, z],
            [x + 0.116, 0.330, z],
            [x + 0.116, h - 0.008, z + 0.010],
            [x - 0.116, h, z + 0.010],
            None,
            None,
            None,
        );
    }
}

/// 좌석마다 인스턴싱한다. 공용 등판의 높이별 깊이를 따라 화면 테와 성형 홈을 만든다.
/// `behind`는 등판 한가운데의 깊이, `around`는 양옆으로 휜 겉면을 따른다.
pub(super) fn chair(m: &CoachMesh, stock: &Stock, superior: bool, behind: impl Fn(f64, f64, f64) -> V, around: impl Fn(f64, f64, f64) -> V) {
    debug_assert!(!stock.dragon);
    let shell = stock.shell;
    let edge = |w: f64, y: f64, d: f64| [behind(-w, y, d), behind(w, y, d)];
    let band = |[a, b]: [V; 2], [c, d]: [V; 2], k: f64| m.quad(indoor(0.43), tint(shell, k), a, b, d, c, None, None, None);
    if superior {
        headrest(m, stock.cloth[1]);
        footrest(m, shell);
        pocket(m, shell);
        let frame = |w: f64, y0, y1, t| [behind(-w, y0, t), behind(w, y0, t), behind(w, y1, t), behind(-w, y1, t)];
        m.loft(
            indoor(0.45),
            IVORY,
            &frame(0.149, 0.871, 1.099, 0.001),
            &frame(0.140, 0.880, 1.090, 0.006),
            true,
        );
    } else {
        // 넓은 판은 등판의 굽음을 따라 네 폭으로 나눈다. 한 장으로 이으면 가장자리가 등판에서 뜬다.
        let bent = |[w, y, d]: V, [q, h, e]: V, k: f64| {
            for pair in [-1., -0.75, 0., 0.75, 1.].windows(2) {
                let [a, b] = [pair[0], pair[1]];
                band([around(a * w, y, d), around(b * w, y, d)], [around(a * q, h, e), around(b * q, h, e)], k);
            }
        };
        // 접상의 위쪽. 넓은 면에서 좁은 수납 입구로 갈수록 옆 빗면이 깊어진다.
        let levels = [(0.900, 0.108, 0.118), (0.937, 0.130, 0.145), (1.060, 0.144, 0.159), (1.118, 0.141, 0.156)];
        for pair in levels.windows(2) {
            let [(a, u, v), (b, w, t)] = [pair[0], pair[1]];
            bent([u, a, 0.004], [w, b, 0.004], 0.87);
            for s in SIDES {
                m.quad(
                    indoor(0.45),
                    tint(shell, 0.96),
                    around(s * u, a, 0.004),
                    around(s * v, a, 0.014),
                    around(s * t, b, 0.014),
                    around(s * w, b, 0.004),
                    None,
                    None,
                    None,
                );
            }
        }
        bent([0.141, 1.118, 0.004], [0.156, 1.133, 0.014], 0.76);
        band(edge(0.105, 0.896, 0.018), edge(0.116, 0.907, 0.013), 1.12);
        band(edge(0.120, 0.674, 0.016), edge(0.117, 0.681, 0.021), 1.08);
        band(edge(0.117, 0.681, 0.021), edge(0.116, 0.693, 0.016), 0.52);
    }
}

/// 팔걸이 앞(-z) 또는 충전함 뒤(+z)를 향한 원형 콘센트.
pub(super) fn socket(m: &CoachMesh, [x, y, z]: V, d: f64) {
    for (r, h, c) in [(0.021, 0., FRAMES), (0.017, 0.002, BLACK)] {
        let rim: [V; 8] = std::array::from_fn(|i| {
            let a = TAU * i as f64 / 8.;
            [x + d * r * js::cos(a), y + r * js::sin(a), z + d * h]
        });
        for j in [1, 3, 5] {
            m.quad(indoor(0.28), c, rim[0], rim[j], rim[j + 1], rim[j + 2], None, None, None);
        }
    }
}

fn outlets(m: &CoachMesh, stock: &Stock, car: Coach) {
    // 좌석과 같은 변환을 받는다. 단독 좌석, 결박 공간과 짐칸은 비워 둔다.
    for (i, z) in car.seating().0.into_iter().enumerate() {
        for (side, pair) in car.layout.places(i).chunks_exact(2).enumerate() {
            if pair != [Place::Chair; 2] {
                continue;
            }
            let x = SIDES[side] * if car.superior { 0.81 } else { 0.875 };
            if car.superior {
                let panel = |x0, y0, x1, y1, h, c| m.sheet(indoor(0.38), c, &flat_at(z - h), x + x1, FLOOR + y0, x + x0, FLOOR + y1, None);
                panel(-0.024, 0.298, 0.024, 0.544, 0.278, SEAM);
                for a in [-0.011, 0.011] {
                    for y in [0.499, 0.521] {
                        panel(a - 0.009, y - 0.005, a + 0.009, y + 0.005, 0.280, SILVER);
                        panel(a - 0.007, y - 0.003, a + 0.007, y + 0.003, 0.282, BLACK);
                    }
                }
                for y in [0.347, 0.416] {
                    socket(m, [x, FLOOR + y, z - 0.280], -1.);
                }
            } else {
                let rim = |w: f64, y: f64| {
                    [
                        [x - w, FLOOR + y, z + 0.315],
                        [x + w, FLOOR + y, z + 0.315],
                        [x + w, FLOOR + y, z + 0.374],
                        [x - w, FLOOR + y, z + 0.374],
                    ]
                };
                let bottom = rim(0.032, 0.196);
                let (lit, c) = (indoor(0.38), tint(stock.shell, 0.91));
                m.loft(lit, c, &rim(0.045, 0.274), &bottom, true);
                let [a, b, c0, d] = bottom;
                m.quad(lit, c, a, b, c0, d, None, None, None);
                socket(m, [x, FLOOR + 0.232, z + 0.376], 1.);
            }
        }
    }
}

pub(super) fn half_light(superior: bool) -> f64 {
    if superior { 0.348 } else { 0.370 }
}

fn rack(m: &CoachMesh, car: Coach) {
    let [a, b] = car.room();
    let windows: Vec<_> = car.windows().into_iter().chain(car.spare()).collect();
    for s in SIDES {
        // 연녹 유리 가장자리가 흰 테 아래서 반사되는 좁은 빗면.
        let at = |x: f64, y: f64, z: f64| [s * x, y, z];
        m.quad(
            indoor(0.73),
            rgb(0xcfede2),
            at(0.798, 3.062, a),
            at(0.798, 3.062, b),
            at(0.788, 3.075, b),
            at(0.788, 3.075, a),
            None,
            None,
            None,
        );
        for &z in &windows {
            for d in SIDES {
                let p = z + d * half_light(car.superior);
                let q = p + d * 0.011;
                m.quad(
                    indoor(0.51),
                    SILVER,
                    at(1.408, 2.920, p),
                    at(1.408, 2.923, q),
                    at(1.332, 2.933, q),
                    at(1.332, 2.930, p),
                    None,
                    None,
                    None,
                );
            }
        }
    }
}

/// 맑은 자동문. 가운데는 비워 기존 반투명 사각 띠와 건너편 승강대가 보인다.
pub(super) fn reflections(glass: &CoachMesh, car: Coach) {
    let [a, b] = car.room();
    for (z, d) in [(a, 1.), (b, -1.)] {
        if car.cab && d > 0. {
            continue;
        }
        let at = flat_at(z + d * 0.001);
        for s in SIDES {
            glass.sheet(CLEAR, rgb(0x9baead), &at, s * 0.362, FLOOR + 0.012, s * 0.372, 3.009, None);
        }
        for (x, w, c) in [(0.071, 0.013, 0x9eacb0), (0.104, 0.005, 0xc0c5bf)] {
            glass.quad(
                CLEAR,
                rgb(c),
                at(x, 2.239),
                at(x + w, 2.239),
                at(x + 0.179 + w, 2.968),
                at(x + 0.179, 2.968),
                None,
                None,
                None,
            );
        }
    }
}

pub(super) fn detail(m: &CoachMesh, _text: &CoachMesh, glass: &CoachMesh, seating: &CoachMesh, stock: &Stock, car: Coach, index: usize) {
    debug_assert!(!stock.dragon && car == stock.cars[index]);
    outlets(seating, stock, car);
    rack(m, car);
    reflections(glass, car);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_superior_chairs_have_a_central_footrest() {
        for superior in [true, false] {
            let shapes = super::super::chair(&EUM, superior);
            for s in SIDES {
                let support = shapes.body.vertices.iter().any(|v| {
                    let [x, y, z] = v.position.map(f64::from);
                    (x - s * 0.030).abs() < 1e-5 && (y - 0.190).abs() < 1e-5 && (z - 0.314).abs() < 1e-5
                });
                assert_eq!(support, superior);
            }
            // 분기별 추가 메시만 따로 세어 인스턴싱 전 예산을 확인한다.
            let extra = mesh();
            super::chair(&extra, &EUM, superior, |x, y, u| [x, y, 0.35 + u], |x, y, u| [x, y, 0.35 + u]);
            let g = extra.take().body;
            let limit = if superior { 240 } else { 110 };
            assert!(!g.indices.is_empty() && g.indices.len() / 3 <= limit);
            for v in &g.vertices {
                let [x, y, z] = v.position.map(f64::from);
                assert!(x.abs() < 0.20 && (0.13..1.20).contains(&y) && (0.15..0.45).contains(&z));
            }
        }
    }

    #[test]
    fn outlets_follow_pairs_and_reflections_skip_the_cab() {
        let mut capacity = 0;
        for (i, &car) in EUM.cars.iter().enumerate() {
            let (m, text, glass, seating) = (mesh(), mesh(), mesh(), mesh());
            detail(&m, &text, &glass, &seating, &EUM, car, i);
            let (rack, doors, fittings) = (m.take().body, glass.take().body, seating.take().body);
            let triangles = (rack.indices.len() + doors.indices.len() + fittings.indices.len()) / 3;
            assert!(triangles <= 1200, "car {}: {triangles}", i + 1);
            let [a, b] = car.room();
            let on_door = |z: f64| doors.vertices.iter().any(|v| (f64::from(v.position[2]) - z).abs() < 0.002);
            assert_eq!(on_door(a), !car.cab);
            assert!(on_door(b));
            assert!(rack.vertices.iter().all(|v| {
                let [x, y, z] = v.position.map(f64::from);
                x.abs() < INNER && y > 2.91 && z >= a - 1e-5 && z <= b + 1e-5
            }));
            let mut count = 0;
            for (row, z) in car.seating().0.into_iter().enumerate() {
                let places = car.layout.places(row);
                capacity += places.iter().filter(|&&p| p == Place::Chair || p == Place::TieDown).count();
                for (side, pair) in places.chunks_exact(2).enumerate() {
                    let fitted = fittings.vertices.iter().any(|v| {
                        let [x, _, depth] = v.position.map(f64::from);
                        x * SIDES[side] > 0. && (depth - z).abs() < 0.40
                    });
                    assert_eq!(fitted, pair == [Place::Chair; 2]);
                    count += usize::from(fitted);
                }
            }
            assert_eq!(count, [23, 39, 26, 37, 38, 26][i]);
        }
        assert_eq!(capacity, 381);
    }
}
