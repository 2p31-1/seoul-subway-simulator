//! 601 객실. 우등실 머리받침과 팔걸이는 crom-3, 일반실 발판과 충전부는 chr-g2·g3을 참고했다.
//! https://www.ohmynews.com/NWS_Web/View/at_pg.aspx?CNTN_CD=A0003024166
//! https://www.korea.kr/news/reporterView.do?newsId=148928837
//! 좌석 중심 간격에 맞춘 추정 치수다. 앉은 사람·의자와 팔걸이는 같은 좌표계에 둔다.
use super::*;

// 머리 옆 날개의 안쪽과 앞을 덮는 덧댐. 날개의 단면에서 고르게 띄워 두 면이 서로 뚫지 않고,
// 가장자리는 날개 속으로 접힌다. 덮는 폭과 두께는 추정이다.
fn lining(wide: f64, s: f64) -> Vec<Vec<V>> {
    const PROUD: f64 = 0.007;
    const TUCK: f64 = -0.009;
    let [_, low, mid, high, _] = WING;
    [([0.90, 0.383], TUCK), (low, PROUD), (mid, PROUD), (high, PROUD), ([1.18, 0.39], TUCK)]
        .into_iter()
        .map(|([y, k], out)| {
            let [x, z, p, q] = wing_at(wide, y, k);
            // 0도가 의자 가운데 쪽, 90도가 앞이다.
            [(-20., TUCK), (-20., out), (10., out), (40., out), (70., out), (100., out), (100., TUCK)]
                .map(|(turn, out): (f64, f64)| {
                    let (sn, cs) = turn.to_radians().sin_cos();
                    [s * (x - (p + out) * cs), y, z - (q + out) * sn]
                })
                .to_vec()
        })
        .collect()
}

fn wings(m: &CoachMesh, superior: bool) {
    let (color, wide) = if superior { (rgb(0xb59695), 0.255) } else { (rgb(0x79787a), 0.228) };
    for s in SIDES {
        super::super::parts::skin(m, indoor(0.45), color, &lining(wide, s), |p| {
            let [x, z, ..] = wing_at(wide, p[1], 1.);
            [s * x, p[1], z]
        });
        if superior {
            // 좌우 목쿠션. 230mm 흰 덮개를 가리지 않고 가로 쿠션 끝에서 접힌다.
            let cheek = [(0.970, 0.296), (1.016, 0.238), (1.068, 0.211), (1.117, 0.233), (1.145, 0.341)].map(|(h, z)| {
                let back = 0.319 + (h - 0.970) * 0.23;
                vec![[s * 0.116, h, back], [s * 0.117, h, z], [s * 0.145, h, z + 0.006], [s * 0.157, h, back]]
            });
            super::super::parts::skin(m, indoor(0.43), rgb(0xa17c7c), &cheek, |p| [s * 0.132, p[1], 0.297]);
        }
    }
}

// chr-g2. 검은 발판 310mm에 비해 좁은 40mm 목이 가운데에서 다리에 붙는다.
fn standard_pedal(m: &CoachMesh, shell: f64) {
    let section = |w: f64, y, z: f64| [[-w, y, z - 0.011], [-w, y, z + 0.011], [w, y, z + 0.011], [w, y, z - 0.011]];
    let links = [
        section(0.037, 0.287, 0.184),
        section(0.020, 0.269, 0.232),
        section(0.020, 0.179, 0.307),
        section(0.035, 0.145, 0.333),
    ];
    for a in links.windows(2) {
        m.loft(indoor(0.43), tint(shell, 0.89), &a[1], &a[0], true);
    }
    let top = top_at(0.1585);
    for z in [0.316, 0.331, 0.346, 0.361] {
        m.sheet(indoor(0.31), FRAMES, &top, -0.139, z + 0.002, 0.139, z - 0.002, None);
    }
}

pub(super) fn chair(m: &CoachMesh, stock: &Stock, superior: bool, behind: impl Fn(f64, f64, f64) -> V) {
    debug_assert!(stock.dragon);
    wings(m, superior);
    if superior {
        saloon::footrest(m, stock.shell);
        // 개인 화면의 가는 테두리. 화면 유효면은 바꾸지 않는다.
        let frame = |w: f64, a, b, d| [behind(-w, a, d), behind(w, a, d), behind(w, b, d), behind(-w, b, d)];
        m.loft(
            indoor(0.47),
            IVORY,
            &frame(0.148, 0.872, 1.098, 0.002),
            &frame(0.140, 0.88, 1.09, 0.007),
            true,
        );
    } else {
        standard_pedal(m, stock.shell);
        // 윗주머니와 접상 사이에는 가로로 짧은 종이 꺼내는 홈이 있다.
        for (w, a, b, d, color) in [
            (0.111, 0.664, 0.702, 0.018, tint(stock.shell, 1.07)),
            (0.101, 0.670, 0.696, 0.020, GREASE),
            (0.085, 0.671, 0.685, 0.022, IVORY),
        ] {
            m.quad(
                indoor(0.43),
                color,
                behind(-w, a, d),
                behind(w, a, d),
                behind(w, b, d),
                behind(-w, b, d),
                None,
                None,
                None,
            );
        }
    }
}

// 손을 얹는 천, 앞 모서리, 좌판에 닿는 뒤쪽 다리를 하나로 잇는다.
// 같은 자리에 팔걸이가 둘씩 생기지 않도록 짝을 구분한 뒤 조립한다.
fn arm(m: &CoachMesh, x: f64, z: f64, width: f64, cloth: f64) {
    let contour = |s: f64| {
        let outer = s * width / 2.;
        let foot = if width == 0.044 { s * 0.029 } else { outer };
        [
            [x + outer, FLOOR + 0.581, z - 0.197],
            [x + outer, FLOOR + 0.629, z - 0.189],
            [x + outer, FLOOR + 0.641, z + 0.166],
            [x + foot, FLOOR + 0.382, z + 0.104],
            [x + outer, FLOOR + 0.559, z + 0.053],
        ]
    };
    let [l, r] = SIDES.map(contour);
    let lit = indoor(0.45);
    for i in 0..5 {
        let j = (i + 1) % 5;
        m.quad(lit, if i == 1 { cloth } else { IVORY }, l[i], l[j], r[j], r[i], None, None, None);
    }
    m.quad(lit, IVORY, r[0], r[1], r[2], r[4], None, None, None);
    m.tri(lit, IVORY, r[4], r[2], r[3]);
    m.quad(lit, IVORY, l[4], l[2], l[1], l[0], None, None, None);
    m.tri(lit, IVORY, l[3], l[2], l[4]);
}

fn charging(m: &CoachMesh, x: f64, z: f64, superior: bool, shell: f64) {
    // 기존 두 칸 충전함의 한쪽 밑에는 검은 원형 단자가 있다.
    let p = x - 0.066;
    let rim = |w: f64, h: f64| {
        [
            [p - w, FLOOR + h, z + 0.315],
            [p + w, FLOOR + h, z + 0.315],
            [p + w, FLOOR + h, z + 0.375],
            [p - w, FLOOR + h, z + 0.375],
        ]
    };
    let [a, b] = [rim(0.042, 0.274), rim(0.031, 0.194)];
    let lit = indoor(0.39);
    m.loft(lit, tint(shell, 0.93), &a, &b, true);
    m.quad(lit, shell, b[0], b[1], b[2], b[3], None, None, None);
    saloon::socket(m, [p, FLOOR + 0.231, z + 0.376], 1.);
    if superior {
        // 폭이 좁은 팔걸이와 충전함을 좌우 좌판의 다리에 연결한다.
        m.box_(STEEL, FRAMES, [x, FLOOR + 0.282, z + 0.014], [0.625, 0.046, 0.107]);
        m.box_(STEEL, FRAMES, [x, FLOOR + 0.284, z + 0.175], [0.050, 0.036, 0.240]);
        // 1호 중앙 팔걸이 앞면의 두 포트와 아래 원형 두 단자.
        let panel = |w: f64, a: f64, b: f64, d: f64, color| m.sheet(lit, color, &flat_at(z - d), x + w, FLOOR + a, x - w, FLOOR + b, None);
        panel(0.024, 0.298, 0.544, 0.278, SEAM);
        for s in SIDES {
            let u = x + s * 0.011;
            m.sheet(lit, SILVER, &flat_at(z - 0.280), u + 0.008, FLOOR + 0.509, u - 0.008, FLOOR + 0.518, None);
            m.sheet(lit, BLACK, &flat_at(z - 0.282), u + 0.006, FLOOR + 0.511, u - 0.006, FLOOR + 0.516, None);
        }
        for h in [0.347, 0.416] {
            saloon::socket(m, [x, FLOOR + h, z - 0.280], -1.);
        }
    }
}

fn pairs(m: &CoachMesh, stock: &Stock, car: Coach) {
    let first = car.superior;
    let cloth = stock.cloth[first as usize];
    for (i, z) in car.seating().0.into_iter().enumerate() {
        for (side, pair) in car.layout.places(i).chunks_exact(2).enumerate() {
            let s = SIDES[side];
            if pair == [Place::Chair; 2] {
                if first {
                    // 가운데는 두 단자가 있는 원래 우등실 팔걸이를 한 번만 쓴다.
                    for x in [0.342, 1.408] {
                        arm(m, s * x, z, 0.038, cloth);
                    }
                } else {
                    for x in [0.394, 1.356] {
                        arm(m, s * x, z, 0.050, cloth);
                    }
                    arm(m, s * 0.875, z, 0.044, cloth);
                }
                charging(m, s * 0.875, z, first, stock.shell);
            } else if pair.contains(&Place::Chair) {
                // 3호 2D 창가 단좌석의 양끝. 1D와 2A의 결박 공간을 건드리지 않는다.
                for x in [0.884, 1.356] {
                    arm(m, s * x, z, 0.050, cloth);
                }
            }
        }
    }
}

pub(super) fn detail(m: &CoachMesh, glass: &CoachMesh, seating: &CoachMesh, stock: &Stock, car: Coach, index: usize) {
    debug_assert!(stock.dragon && car == stock.cars[index]);
    pairs(seating, stock, car);
    saloon::reflections(glass, car);
    let [a, b] = car.room();
    for s in SIDES {
        // 연녹 선반 유리와 바깥 테의 경사면. 창마다 달린 선등 길이 740mm는 그대로 둔다.
        let p = |x, y, z| [s * x, y, z];
        let [lo, hi] = if s > 0. { [a, b] } else { [b, a] };
        m.quad(
            indoor(0.72),
            rgb(0xc1e6d8),
            p(0.798, 3.062, lo),
            p(0.798, 3.062, hi),
            p(0.788, 3.075, hi),
            p(0.788, 3.075, lo),
            None,
            None,
            None,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::cheongryong::LONG;
    use super::*;

    #[test]
    fn cushions_and_single_central_supports_stay_within_the_chair() {
        for superior in [false, true] {
            let g = super::super::chair(&LONG, superior);
            let (half, y, z) = if superior { (0.030, 0.190, 0.314) } else { (0.020, 0.179, 0.318) };
            let locations = places(&LONG, superior);
            for s in SIDES {
                assert!(g.body.vertices.iter().any(|v| {
                    let [x, h, t] = v.position.map(f64::from);
                    (x - s * half).abs() < 1e-5 && (h - y).abs() < 1e-5 && (t - z).abs() < 1e-5
                }));
            }
            let mut grounded = false;
            for v in &g.body.vertices {
                let [x, h, z] = v.position.map(f64::from);
                grounded |= h.abs() < 1e-5;
                if (0.128..0.301).contains(&h) && (0.124..0.165).contains(&x.abs()) {
                    // 예전 두 봉과 측판은 발판 윗면보다 높게 뻗어 있었다.
                    assert!(h <= 0.171 || z < 0.205);
                }
                for u in locations {
                    assert!((0.320..INNER).contains(&(x + u).abs()));
                }
            }
            assert!(grounded);
        }
        assert_eq!(places(&EUM, true), [-1.09, -0.53, 0.53, 1.09]);
    }

    /// 덧댐은 날개의 겉면 위에 떠 있다. 두 면이 엇갈리면 덧댐이 의자를 뚫고 나온다.
    #[test]
    fn the_lining_lies_over_the_wing() {
        for wide in [0.255, 0.228] {
            for s in SIDES {
                let rows = lining(wide, s);
                for (i, [y, k]) in WING.into_iter().enumerate().skip(1).take(3) {
                    let [x, z, p, q] = wing_at(wide, y, k);
                    let ring: Vec<UV> = span(0., 2. * js::PI, 7).into_iter().map(|a| [s * x + p * a.cos(), z + q * a.sin()]).collect();
                    for pair in rows[i][1..6].windows(2) {
                        for t in [0., 0.25, 0.5, 0.75, 1.] {
                            let at = along(pair[0], pair[1], t);
                            let out = ring.windows(2).map(|e| {
                                let (u, v) = (e[1][0] - e[0][0], e[1][1] - e[0][1]);
                                ((at[0] - e[0][0]) * v - (at[2] - e[0][1]) * u) / u.hypot(v)
                            });
                            let gap = out.fold(f64::NEG_INFINITY, f64::max);
                            assert!(gap > 0.003, "{wide} {s} {y}: {gap}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn paired_arms_leave_the_aisle_and_both_tie_downs_clear() {
        let mut people = 0;
        for (index, &car) in LONG.cars.iter().enumerate() {
            let m = mesh();
            pairs(&m, &LONG, car);
            let g = m.take().body;
            let mut arm_count = 0;
            let mut width = INNER;
            for (i, z) in car.seating().0.into_iter().enumerate() {
                let row = car.layout.places(i);
                people += row.iter().filter(|&&p| matches!(p, Place::Chair | Place::TieDown)).count();
                for (side, pair) in row.chunks_exact(2).enumerate() {
                    let count = pair.iter().filter(|&&p| p == Place::Chair).count();
                    let expected = match count {
                        2 if !car.superior => 3,
                        1 | 2 => 2,
                        _ => 0,
                    };
                    let mut corners = 0;
                    let mut has_outlet = false;
                    for v in &g.vertices {
                        let [x, y, u] = v.position.map(f64::from);
                        if x * SIDES[side] <= 0. || (u - z).abs() >= 0.45 {
                            continue;
                        }
                        assert_ne!(count, 0);
                        width = width.min(x.abs());
                        assert!(x.abs() < INNER);
                        corners += usize::from((y - FLOOR - 0.629).abs() < 1e-5);
                        has_outlet |= (u - z - 0.378).abs() < 1e-5;
                    }
                    assert_eq!(corners, 6 * expected);
                    assert_eq!(has_outlet, count == 2);
                    arm_count += expected;
                }
            }
            assert_eq!(arm_count, [46, 114, 80, 102, 111, 102, 114, 78][index]);
            assert!(width >= 0.3229);
        }
        assert_eq!(people, 515);
    }

    #[test]
    fn reflections_skip_the_fixed_door_and_shared_meshes_stay_within_budget() {
        let bytes = |g: &CoachGeometry| g.vertices.len() * 40 + g.indices.len() * 4;
        let mut counted = Vec::new();
        let mut total = 0;
        for superior in [false, true] {
            let m = mesh();
            chair(&m, &LONG, superior, |x, h, d| [x, h, 0.40 + d]);
            let g = m.take().body;
            assert_eq!(g.indices.len() / 3, if superior { 176 } else { 134 });
            total += bytes(&g);
        }
        for (i, &car) in LONG.cars.iter().enumerate() {
            let (m, glass, seats) = (mesh(), mesh(), mesh());
            detail(&m, &glass, &seats, &LONG, car, i);
            let [rack, doors, fittings] = [m, glass, seats].map(|g| g.take().body);
            let [a, b] = car.room();
            let near = |z: f64| doors.vertices.iter().any(|v| (f64::from(v.position[2]) - z).abs() < 0.002);
            assert_eq!(near(a), !car.cab);
            assert!(near(b));
            assert!((rack.indices.len() + doors.indices.len() + fittings.indices.len()) / 3 < 3000);
            let key = Coach { turned: false, ..car };
            if !counted.contains(&key) {
                counted.push(key);
                total += bytes(&rack) + bytes(&doors) + bytes(&fittings);
            }
        }
        assert!(total < 1_500_000, "{total}");
    }
}
