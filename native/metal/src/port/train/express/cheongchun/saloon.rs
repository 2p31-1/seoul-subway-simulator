//! 일반실 마감. C15~18, F11의 팔걸이 안 접상과 머리 날개, C14·F12의 접힌 의자,
//! R0·R2·A5의 문 위 안내판과 층별 천장을 참조했다. 폭·돌출량은 사진 비례 추정.
use super::*;

pub(super) fn draw(sh: &Shell, car: Coach) {
    let m = &sh.body;
    for &bay in car.bays() {
        if car.double() {
            for (floor, ceiling) in [(LOW, 2.217), (HIGH, 4.252)] {
                seating(m, car, bay, floor);
                deck(m, bay, floor, ceiling);
            }
        } else {
            seating(m, car, bay, ENTRY);
            single(m, car, bay);
        }
    }
    for end in SIDES {
        if car.folding(end) {
            folded(m, end * (car.end() - 0.925));
        }
    }
    if car.0 == 3 {
        wheelchair(m);
    }
}

fn seating(m: &CoachMesh, car: Coach, bay: Bay, floor: f64) {
    let f = if car.plan().turned { 1. } else { -1. };
    let short = car.cab() && bay.rows == 3;
    for s in SIDES {
        for row in 0..bay.rows {
            let count = car.places(row, s);
            if count == 0 {
                continue;
            }
            let z = bay.first + PITCH * row as f64 - if car.double() { s * PITCH / 2. } else { 0. };
            for (i, x) in SEAT_X.into_iter().take(count).enumerate() {
                chair(m, [s * x, floor, z], f, if i == 0 { s } else { -s }, short);
            }
            // 휠체어 옆의 창가 한 자리는 양쪽 끝 모두 좁은 팔걸이다.
            for i in [0, count] {
                rail(m, [s * ARM_X[i], floor, z], f);
            }
            if count == 2 {
                tray(m, [s * ARM_X[1], floor, z], f);
            }
        }
    }
}

fn chair(m: &CoachMesh, [x, y, z]: V, f: f64, grip: f64, short: bool) {
    let back = |h: f64| z - f * (0.17 + (h - 0.40) * 0.27);
    // C18. 흰 천 밖에서 양옆으로 솟는 쿠션이다. 안쪽과 바깥쪽 끝은 등받이에 물린다.
    let cloth = if short { rgb(0x275e90) } else { rgb(0x214475) };
    for s in SIDES {
        let rows = [
            (0.916, [(0.140, 0.046), (0.158, 0.052), (0.186, 0.036), (0.205, 0.014)]),
            (0.995, [(0.131, 0.049), (0.172, 0.111), (0.203, 0.121), (0.224, 0.014)]),
            (1.096, [(0.131, 0.050), (0.179, 0.135), (0.216, 0.116), (0.238, 0.014)]),
            (1.158, [(0.136, 0.037), (0.159, 0.043), (0.178, 0.037), (0.212, 0.009)]),
        ]
        .map(|(h, row)| row.map(|(u, d)| [x + s * u, y + h, back(h) + f * d]).to_vec());
        skin(m, indoor(0.46), cloth, &rows, |p| [x + s * 0.178, p[1], back(p[1] - y) + f * 0.031]);
    }
    // 허리 절개선과 짧은 등주머니에서 살짝 나온 무지 속지.
    let face = |u: f64, h: f64| [x + f * u, y + h, back(h) + f * 0.066];
    m.sheet(indoor(0.37), rgb(0x162e55), &face, -0.133, 0.801, 0.133, 0.806, None);
    let paper = |d: f64| move |u: f64, h: f64| [x - f * u, y + h, back(h) - f * d];
    m.sheet(indoor(0.50), PEARL, &paper(0.082), -0.093, 0.633, 0.094, 0.694, None);
    m.sheet(indoor(0.46), rgb(0x59917d), &paper(0.083), -0.087, 0.676, 0.088, 0.686, None);

    // 기존 검은 육각 손잡이의 위 테두리를 그대로 잇는다.
    let at = |i: usize| {
        let a = js::PI * i as f64 / 3.;
        [x + grip * 0.158 - a.sin() * 0.013, y + 1.237, back(1.175) - a.cos() * 0.013]
    };
    for i in 0..6 {
        m.tri(indoor(0.40), MASK, [x + grip * 0.158, y + 1.239, back(1.175)], at(i), at(i + 1));
    }
}

fn rail(m: &CoachMesh, [x, y, z]: V, f: f64) {
    // 파란 팔걸이 밑으로 보이는 은회색 테가 앞 끝에서 가늘어진다.
    let section = |u, w: f64, bottom| [(-w, 0.591), (-w, bottom), (w, bottom), (w, 0.591)].map(|(dx, h)| [x + f * dx, y + h, z + f * u]);
    m.loft(indoor(0.49), LINER, &section(-0.071, 0.016, 0.542), &section(0.246, 0.021, 0.580), false);
}

fn tray(m: &CoachMesh, [x, y, z]: V, f: f64) {
    // 접은 상태. 가운데 팔걸이 앞쪽의 두 수납 홈만 위에서 앞면까지 잇는다.
    m.box_(indoor(0.51), PEARL, [x, y + 0.546, z + f * 0.1785], [0.052, 0.158, 0.156]);
    for d in SIDES {
        let a = x + d * 0.011;
        m.sheet(
            indoor(0.38),
            STEEL_GREY,
            &top_at(y + 0.626),
            a - 0.002,
            z + 0.1785 * f + 0.078,
            a + 0.002,
            z + 0.1785 * f - 0.078,
            None,
        );
        m.sheet(
            indoor(0.38),
            STEEL_GREY,
            &flat_at(z + 0.2575 * f),
            a - f * 0.002,
            y + 0.489,
            a + f * 0.002,
            y + 0.625,
            None,
        );
    }
}

fn single(m: &CoachMesh, car: Coach, bay: Bay) {
    let [a, b] = bay.ends;
    for s in SIDES {
        // R0·C15. 짧은 별실의 운전실 쪽은 원래부터 별도 문과 모니터가 있다.
        if !(car.cab() && bay.rows == 3 && s < 0.) {
            let end = if s < 0. { a } else { b };
            m.box_(indoor(0.52), LINER, [0., 3.264, end - s * 0.065], [1.768, 0.188, 0.091]);
            let at = |d: f64| move |x: f64, y: f64| [-s * x, y, end - s * d];
            m.sheet(indoor(0.28), EDGE, &at(0.112), -0.179, 3.181, 0.179, 3.347, None);
            m.sheet(INFORMATION, rgb(0x406e86), &at(0.113), -0.165, 3.222, 0.165, 3.336, None);
            m.sheet(INFORMATION, YELLOW, &at(0.113), -0.111, 3.195, 0.111, 3.209, None);
            for k in SIDES {
                let x = k * 0.443;
                m.sheet(indoor(0.31), MASK, &at(0.112), x - 0.219, 3.191, x + 0.219, 3.301, None);
                for i in 0..4 {
                    let t = x + (i as f64 - 1.5) * 0.103;
                    m.sheet(
                        INFORMATION,
                        if i == 0 { LIME } else { PEARL },
                        &at(0.113),
                        t - 0.027,
                        3.219,
                        t + 0.027,
                        3.274,
                        None,
                    );
                }
            }
        }
        // 선반 앞 띠의 황색·보라색은 살리고 얇은 위아래 테와 선반 이음쇠를 더한다.
        let (lo, hi) = if s < 0. { (b, a) } else { (a, b) };
        for h in [1.650, 1.728] {
            m.sheet(
                indoor(0.52),
                SILVER,
                &side_at(s * 0.928),
                lo,
                ENTRY + h - 0.004,
                hi,
                ENTRY + h + 0.004,
                None,
            );
        }
        for row in (1..bay.rows).step_by(2) {
            let z = bay.first + (row as f64 - 0.5) * PITCH;
            m.box_(indoor(0.52), SILVER, [s * 0.955, ENTRY + 1.686, z], [0.061, 0.100, 0.028]);
            m.sheet(
                indoor(0.40),
                STEEL_GREY,
                &top_at(ENTRY + 1.603),
                0.970 * s,
                z - s * 0.009,
                1.480 * s,
                z + s * 0.009,
                None,
            );
        }
    }
}

fn deck(m: &CoachMesh, bay: Bay, floor: f64, ceiling: f64) {
    let [a, b] = bay.ends;
    for s in SIDES {
        // A5·R2. 분절등의 짧은 테, 두 줄 환기구 사이의 가는 칸막이, 녹색 봉을 묶는 은색 띠.
        let span = (b - a) / 7.;
        for i in 0..7 {
            let center = a + span * (i as f64 + 0.5);
            for d in SIDES {
                let u = center + d * (span / 2. - 0.037);
                m.sheet(
                    indoor(0.47),
                    SILVER,
                    &top_at(ceiling - 0.056),
                    s * 0.573,
                    u - s * 0.005,
                    s * 0.817,
                    u + s * 0.005,
                    None,
                );
            }
        }
        for x in [0.566, 0.824] {
            m.sheet(
                indoor(0.36),
                STEEL_GREY,
                &top_at(ceiling - 0.0425),
                s * x - 0.005,
                a + 0.026,
                s * x + 0.005,
                b - 0.026,
                None,
            );
        }
        let at = side_at(s * 0.914);
        m.sheet(indoor(0.48), SILVER, &at, s * a, ceiling - 0.100, s * b, ceiling - 0.095, None);
        for i in 0..4 {
            let z = a + (b - a) * (i as f64 + 0.5) / 4.;
            m.box_(indoor(0.57), SILVER, [s * 0.902, ceiling - 0.180, z], [0.074, 0.062, 0.047]);
        }
        // 4·5호는 짐대 맞은편 화면의 벽 체결판과 짐대 위 2단 표시판으로 분리한다.
        let end = if s < 0. { a } else { b };
        let center = ceiling - 0.450;
        m.box_(STEEL, STEEL_GREY, [-s * 0.844, center, end - s * 0.034], [0.476, 0.268, 0.031]);
        m.box_(STEEL, SILVER, [s * 0.831, floor + 0.548, end - s * 0.750], [0.798, 0.036, 0.040]);
        let board = |d: f64| move |x: f64, h: f64| [s * (0.831 - x), center + h, end - s * d];
        m.sheet(indoor(0.33), MASK, &board(0.026), -0.260, -0.132, 0.260, 0.132, None);
        for i in 0..4 {
            let x = (i as f64 - 1.5) * 0.127;
            for h in [-0.060, 0.060] {
                m.sheet(
                    INFORMATION,
                    if i == 0 { LIME } else { PEARL },
                    &board(0.027),
                    x - 0.037,
                    h - 0.037,
                    x + 0.037,
                    h + 0.037,
                    None,
                );
            }
        }
    }
}

fn folded(m: &CoachMesh, z: f64) {
    // C14·F12. 접은 밑판 양쪽 경첩과 바닥의 긴 열풍구. 천 무늬나 문자는 전사하지 않는다.
    for s in SIDES {
        m.box_(STEEL, SILVER, [s * 1.369, ENTRY + 0.109, z], [0.242, 0.218, 1.495]);
        for i in 0..4 {
            let y = ENTRY + 0.051 + 0.035 * i as f64;
            m.sheet(indoor(0.30), MASK, &side_at(s * 1.246), z - s * 0.702, y, z + s * 0.702, y + 0.016, None);
        }
        for i in -1..=1 {
            let u = z + i as f64 * 0.493;
            for d in SIDES {
                let t = u + d * 0.188;
                m.sheet(STEEL, STEEL_GREY, &side_at(s * 1.256), t - s * 0.023, 1.453, t + s * 0.023, 1.487, None);
            }
            m.sheet(indoor(0.39), VINYL, &side_at(s * 1.256), u - s * 0.207, 1.759, u + s * 0.207, 1.772, None);
        }
    }
}

fn wheelchair(m: &CoachMesh) {
    // 3호 1A 고정구. 벽 받침과 레일 체결홈은 사진으로 간격까지 알 수 없어 기존 축을 따른다.
    for s in SIDES {
        let z = -2.441 + 0.412 * s;
        m.rod(
            STEEL,
            SILVER,
            [1.401, ENTRY + 0.632, z],
            [1.495, ENTRY + 0.632, z],
            0.015,
            6.,
            0.015,
            false,
        );
        let x = 0.954 + 0.305 * s;
        for i in -4..=4 {
            let z = -2.381 + 0.102 * i as f64;
            m.sheet(IRON, MASK, &top_at(ENTRY + 0.019), x - 0.013, z + 0.024, x + 0.013, z - 0.024, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seat_edges_stay_in_their_pitch_and_leave_the_aisle_clear() {
        for f in SIDES {
            for s in SIDES {
                let sh = Shell::new(View::Near, RUNNING);
                for (i, x) in SEAT_X.into_iter().enumerate() {
                    chair(&sh.body, [s * x, 0., 0.], f, if i == 0 { s } else { -s }, false);
                }
                for i in [0, 2] {
                    rail(&sh.body, [s * ARM_X[i], 0., 0.], f);
                }
                tray(&sh.body, [s * ARM_X[1], 0., 0.], f);
                let g = sh.pack().body;
                assert_eq!(g.indices.len() / 3, 128);
                for v in &g.vertices {
                    let [x, y, z] = v.position.map(f64::from);
                    assert!((0.339..1.388).contains(&(x * s)) && (0.46..1.24).contains(&y));
                    assert!(z.abs() < PITCH / 2.);
                }
            }
        }
    }

    #[test]
    fn all_levels_have_their_own_seats_and_end_displays() {
        let mut hinges = 0;
        for n in 1..=8 {
            let car = Coach(n);
            let sh = Shell::new(View::Near, RUNNING);
            draw(&sh, car);
            let g = sh.pack().body;
            let tris = g.indices.len() / 3;
            assert!(tris < 4000);
            let mut crowns = [0; 3];
            let mut screens = 0;
            for v in &g.vertices {
                let [x, y, z] = v.position.map(f64::from);
                assert!(x.abs() < 1.50 && z > car.start() && z < car.end());
                if x.abs() < 0.33 {
                    assert!(!car.double() && y > ENTRY + 2.01);
                }
                for (i, floor) in [ENTRY, LOW, HIGH].into_iter().enumerate() {
                    if (y - floor - 1.239).abs() < 1e-5 {
                        crowns[i] += 1;
                    }
                }
                if (x.abs() - 1.256).abs() < 1e-5 && (y - 1.453).abs() < 1e-5 {
                    hinges += 1;
                }
                if (x.abs() - 0.165).abs() < 1e-5 && (y - 3.336).abs() < 1e-5 {
                    screens += 1;
                }
            }
            // 손잡이마다 꼭짓점 6개, 화면 한 개에 윗모서리 두 개. 운전실문 위는 기존 부품.
            let count = [40, 48, 30, 48, 48, 40, 48, 40][n - 1];
            assert_eq!(crowns, if car.double() { [0, 144, 144] } else { [count * 6, 0, 0] });
            assert_eq!(
                screens,
                if car.double() {
                    0
                } else if car.cab() {
                    6
                } else {
                    4
                }
            );
        }
        assert_eq!(hinges, 60 * 4);
    }

    #[test]
    fn double_deck_wall_screens_reach_their_mounts_below_the_duct() {
        let car = Coach(4);
        let bay = car.bays()[0];
        for (floor, ceiling) in [(LOW, 2.217), (HIGH, 4.252)] {
            let sh = Shell::new(View::Near, RUNNING);
            fit_bay(car, &sh.body, floor, ceiling, bay);
            deck(&sh.body, bay, floor, ceiling);
            let g = sh.pack().body;
            for s in SIDES {
                // (+X) 쪽 끝에 짐대가 있으면 화면은 (-X) 쪽이다.
                let corner = |x: f64, inset: f64| {
                    g.vertices
                        .iter()
                        .filter_map(|v| {
                            let [u, h, z] = v.position.map(f64::from);
                            ((u * s + x).abs() < 1e-5 && (DOUBLE_END - z * s - inset).abs() < 1e-5).then_some(h)
                        })
                        .reduce(f64::max)
                        .expect("벽과 체결판, 화면 외곽의 접점")
                };
                let duct = ceiling - 0.237;
                let top = corner(0.844 + 0.3105, 0.0435);
                let bracket = corner(0.844 + 0.238, 0.0495);
                assert!(top + 0.010 < duct);
                assert!((top - bracket - 0.068395).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn first_accessible_bay_has_no_table_or_fixed_seat_in_1a() {
        let sh = Shell::new(View::Near, RUNNING);
        let car = Coach(3);
        let bay = car.bays()[0];
        seating(&sh.body, car, bay, ENTRY);
        let g = sh.pack().body;
        assert_eq!(g.indices.len() / 3, 13 * 128 + 4 * 60);
        for v in &g.vertices {
            let [x, _, z] = v.position.map(f64::from);
            if x > 0. {
                assert!(z > bay.first + PITCH / 2.);
                if z < bay.first + 2.5 * PITCH {
                    assert!(x > 0.83);
                }
            }
        }
    }
}
