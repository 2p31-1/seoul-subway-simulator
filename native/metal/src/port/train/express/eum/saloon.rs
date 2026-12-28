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

/// 창이 있는 쪽의 내벽 반폭. 비상창 표지와 옷걸이도 같은 빗면에 올라간다.
pub(super) fn lining(y: f64) -> f64 {
    INNER - 0.05 * (y - 2.60).max(0.)
}

// eum-018·chr-g3. 창을 두 칸씩 묶는 판 사이에서 선반도 갈라진다.
// 우등실 창 간격은 일반실보다 80 mm 넓다. 객차 끝의 막음판은 제외한다.
pub(super) fn joints(windows: &[f64]) -> impl Iterator<Item = f64> + '_ {
    windows.windows(2).skip(1).step_by(2).map(|w| (w[0] + w[1]) * 0.5)
}

/// 선등의 아래쪽부터 창틀까지 한 줄이다. 창 위만 밝히면 창 사이 벽과
/// 직사각형 경계가 생기므로 등 끝에서 밖으로도 완만하게 빛을 줄인다.
pub(super) fn window_headers(m: &CoachMesh, wall: Finish, side: f64, [a, b]: UV, windows: &[f64], half_light: f64) {
    let at = |z, y, inset| [side * (lining(y) - inset), y, z];
    let lintel = RECESS[0] + RECESS[2];
    let flat = RECESS[1] - RECESS[3];
    let span = |left: f64, right: f64, front: f64, back: f64| {
        let (u, v, l, r) = if side > 0. {
            (left, right, front, back)
        } else {
            (right, left, back, front)
        };
        for (lo, hi, old, new) in [(lintel, 2.855, 0., 0.085), (2.855, 2.920, 0.085, 0.235)] {
            let weight = [1. + old * l, 1. + old * r, 1. + new * r, 1. + new * l];
            m.quad(
                wall,
                IVORY,
                at(u, lo, 0.),
                at(v, lo, 0.),
                at(v, hi, 0.),
                at(u, hi, 0.),
                None,
                None,
                Some(&weight),
            );
        }
    };
    // 창 위의 두 모서리와 벽 절단선의 네 위치. 마지막 줄의 밝기는
    // 선등 반길이 348/370 mm에 따라 달라진다. 발광 채널은 그대로다.
    let spill = |dz: f64| knee(half_light + 0.095, half_light - 0.075, dz);
    let (mut last, mut light) = (a, 0.);
    for z in windows {
        for dz in [-0.42, -flat, flat, 0.42] {
            let next = z + dz;
            let weight = spill(dz.abs());
            span(last, next, light, weight);
            (last, light) = (next, weight);
        }
    }
    span(last, b, light, 0.);
    for z in joints(windows) {
        let (p, q) = (z - side * 0.002, z + side * 0.002);
        // 꺾이는 높이에서도 이음매가 벽에서 떨어지지 않게 한다.
        for (y0, y1) in [(1.66, 2.60), (2.60, 2.915)] {
            m.quad(
                wall,
                rgb(0x8f8b81),
                at(p, y0, 0.002),
                at(q, y0, 0.002),
                at(q, y1, 0.002),
                at(p, y1, 0.002),
                None,
                None,
                None,
            );
        }
    }
}

/// 한 창에 양옆으로 얇은 걸쇠가 하나씩 있다. eum-018의 약 194 px 창 위
/// 34 px 짙은 판은 비스듬한 창틀에 붙인다. 글씨와 기능은 확인되지 않았다.
pub(super) fn window_fittings(m: &CoachMesh, side: f64, z: f64) {
    for d in SIDES {
        let center = z + d * 0.412;
        let at = |u, y, h| [side * (lining(y) - h), y, center + side * u];
        let ring = |r: f64, h| [at(-r, 2.557, h), at(r, 2.557, h), at(r, 2.643, h), at(-r, 2.643, h)];
        let cap = ring(0.009, 0.012);
        m.loft(indoor(0.34), rgb(0xa19b92), &ring(0.014, -0.002), &cap, true);
        let [a, b, c, d] = cap;
        m.quad(indoor(0.44), rgb(0xeeeae0), a, b, c, d, None, None, None);
        m.quad(
            indoor(0.32),
            GREASE,
            at(-0.0035, 2.568, 0.014),
            at(0.0035, 2.568, 0.014),
            at(0.0035, 2.631, 0.014),
            at(-0.0035, 2.631, 0.014),
            None,
            None,
            None,
        );
    }
    let outer = RECESS[0] + RECESS[2];
    let inner = SALOON_PANE[0] + SALOON_PANE[2];
    let at = |u, t| [side * (mix(lining(outer), 1.525, t) - 0.002), mix(outer, inner, t), z + side * u];
    m.quad(
        indoor(0.28),
        rgb(0x35363c),
        at(-0.060, 0.40),
        at(0.060, 0.40),
        at(0.060, 0.12),
        at(-0.060, 0.12),
        None,
        None,
        None,
    );
}

/// eumkr-7과 chr-g3에서 보이는 좁은 천장 옆판. 중앙 홈·간접등은 유지하고
/// 네모 상자 여섯을 빗면에 들어간 등으로 교체한다. 이음의 원형 살 위치는 추정.
pub(super) fn ceiling(m: &CoachMesh, decor: Decor, s: f64, [a, b]: UV, dragon: bool) {
    let at = |x: f64, z, h| [s * x, 3.505 - (x - 0.50) * 0.15 - h, z];
    let panel = |lo, hi| [at(0.80, lo, 0.), at(0.80, hi, 0.), at(0.50, hi, 0.), at(0.50, lo, 0.)];
    let seam = decor.material(FinishSkin::Trim, indoor(0.49));
    let mut start = a;
    for k in 0..6 {
        let z = mix(a + 1., b - 1., k as f64 / 5.);
        let end = if k == 5 { b } else { z + (b - a - 2.) / 10. - 0.002 };
        let face = |u, v| if s > 0. { panel(u, v) } else { panel(v, u) };
        decor.panel(m, FinishSkin::Ceiling, indoor(0.80), rgb(0xe6e2d7), face(start, end));
        start = end + 0.004;
        if k < 5 {
            let [p, q, r, t] = face(end, start);
            m.quad(seam, rgb(0x918f88), p, q, r, t, None, None, None);
        }
        let fixture = |z: f64, grille: bool| {
            let disc = |r: f64, h| -> [V; 12] {
                std::array::from_fn(|i| {
                    let theta = TAU * i as f64 / 12.;
                    at(0.64 + s * r * theta.cos(), z + r * theta.sin(), h)
                })
            };
            let face = disc(0.044, 0.004);
            m.loft(seam, SILVER, &disc(0.050, -0.001), &face, true);
            let (f, c) = if grille {
                (indoor(0.38), rgb(0x666761))
            } else {
                (indoor(2.2), rgb(0xfff6e6))
            };
            for j in [1, 3, 5, 7, 9] {
                m.quad(f, c, face[0], face[j], face[j + 1], face[j + 2], None, None, None);
            }
            if grille {
                for i in -2..=2 {
                    let v = f64::from(i) * 0.013;
                    let dx = (0.037_f64.powi(2) - v * v).sqrt();
                    let point = |u, v| at(0.64 + s * u, z + v, 0.0055);
                    m.quad(
                        seam,
                        GREASE,
                        point(-dx, v - 0.003),
                        point(dx, v - 0.003),
                        point(dx, v + 0.003),
                        point(-dx, v + 0.003),
                        None,
                        None,
                        None,
                    );
                }
            }
        };
        fixture(z, false);
        if !dragon && k == 2 {
            fixture(z + 0.38, true);
        }
    }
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
    use super::super::super::cheongryong::LONG;
    use super::*;

    #[test]
    fn light_spill_crosses_the_posts_without_a_rectangular_edge() {
        for stock in [&EUM, &LONG] {
            for &car in stock.cars {
                let [a, b] = car.room();
                let windows = sorted(car.windows().into_iter().chain(car.spare()).collect());
                let light = if stock.dragon { 0.37 } else { half_light(car.superior) };
                let wall = stock.decor(car.superior).material(FinishSkin::Wall, indoor(0.46));
                for s in SIDES {
                    let m = mesh();
                    window_headers(&m, wall, s, [a, b], &windows, light);
                    let g = m.take().body;
                    let count = 4 * windows.len() + 1;
                    assert_eq!(g.indices.len() / 3, 4 * count + 4 * joints(&windows).count());
                    let mut seen = std::collections::HashMap::new();
                    let mut area = 0.;
                    let mut peak = 0;
                    for v in &g.vertices[..8 * count] {
                        let [_, y, z] = v.position.map(f64::from);
                        let p = ((y * 10000.).round() as i32, (z * 10000.).round() as i32);
                        if let Some(c) = seen.insert(p, v.color) {
                            assert_eq!(c, v.color);
                        }
                        assert!(s * f64::from(v.normal[0]) < -32000.);
                        assert_eq!(v.finish[2..], [15, 1]);
                        peak = peak.max(v.color[0]);
                    }
                    assert_eq!(seen.len(), 3 * (count + 1));
                    assert!((220..=230).contains(&peak));
                    for tri in g.indices[..12 * count].chunks_exact(3) {
                        let [p, q, r] = [0_usize, 1, 2].map(|i| g.vertices[tri[i] as usize].position.map(f64::from));
                        let cross = s * ((q[2] - p[2]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[2] - p[2]));
                        assert!(cross > 0.);
                        area += 0.5 * cross;
                    }
                    assert!((area - (b - a) * 0.16).abs() < 1e-5);
                    for z in joints(&windows) {
                        assert!(windows.iter().all(|w| (z - w).abs() > 0.48));
                    }
                }
            }
        }
    }

    #[test]
    fn paired_hooks_clear_the_opening_and_the_emergency_labels() {
        for s in SIDES {
            let m = mesh();
            window_fittings(&m, s, 0.);
            let g = m.take().body;
            assert_eq!(g.indices.len() / 3, 26);
            let mut count = [0; 2];
            for v in &g.vertices {
                let [x, y, z] = v.position.map(f64::from);
                if z.abs() > 0.30 {
                    count[usize::from(z > 0.)] += 1;
                    assert!(z.abs() > RECESS[1] + 0.050 && z.abs() < 0.43);
                    assert!((2.55..2.65).contains(&y));
                    assert!((-0.003..0.015).contains(&(lining(y) - x * s)));
                } else {
                    assert!(z.abs() < 0.061 && y > 2.672 && y < 2.76);
                    assert!(x * s > INNER && x * s < 1.52);
                }
            }
            assert_eq!(count, [24, 24]);
        }
    }

    #[test]
    fn six_lenses_follow_each_ceiling_slope_and_switch_off() {
        for stock in [&EUM, &LONG] {
            for &car in stock.cars {
                let [a, b] = car.room();
                for side in SIDES {
                    let m = mesh();
                    ceiling(&m, stock.decor(car.superior), side, [a, b], stock.dragon);
                    let g = Arc::new(m.take().body);
                    assert_eq!(g.indices.len() / 3, if stock.dragon { 262 } else { 306 });
                    let mut lenses = [0; 6];
                    for v in &g.vertices {
                        let [x, y, z] = v.position.map(f64::from);
                        let depth = 3.505 - (side * x - 0.50) * 0.15 - y;
                        assert!((-0.0011..0.0056).contains(&depth));
                        assert!(z >= a - 1e-5 && z <= b + 1e-5);
                        if v.finish[2] == 70 {
                            assert!(v.normal[1] < -32000);
                            assert!((depth - 0.004).abs() < 1e-5);
                            for (i, c) in lenses.iter_mut().enumerate() {
                                if (z - mix(a + 1., b - 1., i as f64 / 5.)).abs() < 0.045 {
                                    *c += 1;
                                }
                            }
                        }
                    }
                    assert_eq!(lenses, [20; 6]);
                    let off = Lights { saloon: false, ..RUNNING }.wire(&g, false);
                    assert!(off.vertices.iter().all(|v| v.finish[2] == 0));
                }
            }
        }
    }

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
