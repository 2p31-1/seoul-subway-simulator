//! 8200호대 양쪽 제어대. 2011년 공개 사진의 기기 배열을 참고한 모형이다.
//! 원형 계기 네 개와 손잡이는 부모의 cab_mechanisms에서만 그린다.
use super::*;

const DISPLAY: Finish = finish(0.34, 0., 1.2, 4.);
const LENS: f64 = rgb(0x111a21);

// 진행 방향 기준 x와 레일면 위 높이로 세 면의 깊이를 구한다.
// d=+1인 뒤 운전실에서는 기기와 조작축 모두 세로축을 중심으로 반 바퀴 돈다.
fn panel(d: f64, x: f64, y: f64, depth: f64) -> V {
    [-d * x, y, d * (panel_depth(x, y) - depth)]
}

pub(super) fn lcd(m: &CoachMesh, i: usize, d: f64, on: bool) {
    let [a, _, b, _] = CAB.screens[i].corners;
    let x = (a[0] + b[0]) * 0.5;
    let y = (a[1] + b[1]) * 0.5;
    let lens = |u, v| panel(d, x + u, y + v, 0.022);
    let active = on && d < 0.;
    m.sheet(
        COATED,
        if active && i == 3 { rgb(0x394d62) } else { LENS },
        &lens,
        a[0] - x,
        b[1] - y,
        b[0] - x,
        a[1] - y,
        None,
    );
    // 꺼진 단말은 표시를 인쇄해 남기지 않는다. 베젤과 키는 그대로 보인다.
    if active {
        if i == 3 {
            mmi(m, d, x, y);
        } else {
            atp(m, d, x, y);
        }
    }
    // 아래쪽과 측면 물리 키의 개수·테두리 폭은 사진 비율에서 추정.
    let key = |u: f64, v: f64, w: f64, h: f64, c| {
        let face = |depth| {
            [
                panel(d, x + u - w, y + v - h, depth),
                panel(d, x + u + w, y + v - h, depth),
                panel(d, x + u + w, y + v + h, depth),
                panel(d, x + u - w, y + v + h, depth),
            ]
        };
        let top = face(0.023);
        m.loft(RUBBERY, DARK, &face(0.018), &top, true);
        let [a, b, c1, e] = top;
        m.quad(COATED, c, a, b, c1, e, None, None, None);
    };
    for k in 0..8 {
        let color = if i == 2 && k >= 6 { rgb(0x537c78) } else { rgb(0x71797a) };
        key((k as f64 - 3.5) * 0.028, -0.091, 0.011, 0.004, color);
    }
    if i == 3 {
        for k in 0..6 {
            key(0.123, (k as f64 - 2.5) * 0.025, 0.004, 0.009, rgb(0x687680));
        }
        // 좌측의 둥근 부품은 기존 손잡이와 간격을 둔다.
        let center = |h| panel(d, x - 0.188, y, h);
        m.rod(IRON, CAST, center(-0.013), center(0.023), 0.029, 12., 0.026, true);
        m.rod(RUBBERY, DARK, center(0.022), center(0.048), 0.018, 12., 0.020, true);
        m.rod(STEEL, GREY, center(0.047), center(0.05), 0.010, 10., 0.010, true);
    }
}

// 왼쪽 정보 표시. 두 개와 네 개로 나눈 청색 세로 막대는 표시 예시이며 실시간 전류가 아니다.
fn mmi(m: &CoachMesh, d: f64, x: f64, y: f64) {
    let plane = |depth| move |u, v| panel(d, x + u, y + v, depth);
    let field = plane(0.023);
    let ink = plane(0.024);
    m.sheet(DISPLAY, rgb(0x94aaba), &field, -0.11, 0.057, 0.11, 0.077, None);
    for (k, u) in [-0.092, -0.061, -0.018, 0.013, 0.044, 0.075].into_iter().enumerate() {
        m.sheet(DISPLAY, rgb(0xb4c0c8), &field, u - 0.010, -0.042, u + 0.010, 0.047, None);
        let top = match k {
            0 => 0.033,
            1 => 0.004,
            _ => -0.011,
        };
        m.sheet(DISPLAY, BLUE, &ink, u - 0.006, -0.039, u + 0.006, top, None);
        for j in 0..5 {
            let v = -0.038 + j as f64 * 0.02;
            m.sheet(DISPLAY, IVORY, &field, u + 0.011, v, u + 0.016, v + 0.0016, None);
        }
    }
    for i in 0..7 {
        let u = (i as f64 - 3.) * 0.031;
        m.sheet(DISPLAY, rgb(0x7894a6), &field, u - 0.013, -0.076, u + 0.013, -0.056, None);
    }
}

// 오른쪽 표시의 왼쪽 원호와 세로 신호칸. 기울어진 좌표계에서도 원호가 타원이 되지 않게 한다.
// 20 단위 12구간의 눈금만 두고 현재 속도나 신호를 고정 숫자·지침으로 표시하지 않는다.
fn atp(m: &CoachMesh, d: f64, x: f64, y: f64) {
    let at = |u, v| panel(d, x + u, y + v, 0.023);
    let polar = |a, r| {
        let [u, v, _] = dial_point(x, a, 0., r);
        at(u - 0.047, v + 0.005)
    };
    for k in 0..=48 {
        let a = (k as f64 / 48. - 0.5) * DIAL_SWEEP;
        let (r, t) = if k % 4 == 0 { (0.049, 0.019) } else { (0.055, 0.011) };
        m.quad(
            DISPLAY,
            IVORY,
            polar(a - t, r),
            polar(a + t, r),
            polar(a + t, 0.06),
            polar(a - t, 0.06),
            None,
            None,
            None,
        );
    }
    for i in 0..4 {
        let v = 0.053 - i as f64 * 0.028;
        m.sheet(DISPLAY, rgb(0x70848b), &at, 0.038, v - 0.01, 0.055, v + 0.01, None);
        m.sheet(DISPLAY, rgb(0x384952), &at, 0.06, v - 0.01, 0.1, v + 0.01, None);
    }
    for i in 0..6 {
        let u = (i as f64 - 2.5) * 0.036;
        let tint = if i >= 4 { rgb(0x7fa984) } else { rgb(0x467bab) };
        m.sheet(DISPLAY, tint, &at, u - 0.015, -0.077, u + 0.015, -0.055, None);
    }
}

pub(super) fn detail(shell: &Shell, d: f64) {
    let m = &shell.body;
    let at = |x: f64, y: f64, z: f64| [-d * x, y, d * z];
    let lit = shell.lights.cab && d < 0.;
    // 원형계 하단의 기존 2×7 받침 끝에 렌즈만 얹는다.
    for i in 0..7 {
        let x = -0.799 + 0.059 * i as f64;
        for j in 0..2 {
            let y = 2.545 + 0.027 * j as f64;
            let lens = match (i, j) {
                (0, 1) | (4, 0) => rgb(0xa24b40),
                (1, 0) | (3, 1) => rgb(0x578465),
                _ => rgb(0x999583),
            };
            let f = if lit && j == 0 && (i == 1 || i == 5) { indoor(0.64) } else { COATED };
            m.rod(f, lens, panel(d, x, y, 0.013), panel(d, x, y, 0.016), 0.007, 7., 0.006, true);
        }
    }
    // 네 슬롯은 왼쪽 눈금과 가동 손잡이 사이를 비워 두고 오른쪽 가장자리만 마감한다.
    for x in HANDLES {
        m.box_(STEEL, GREY, at(x + 0.031, 2.538, 8.121), [0.004, 0.003, 0.119]);
        for z in [8.066, 8.176] {
            m.rod(IRON, DARK, at(x + 0.031, 2.539, z), at(x + 0.031, 2.541, z), 0.002, 6., 0.002, true);
        }
    }
    // 오른쪽 고정 스위치 세 줄과 아래의 두 가동 스위치를 구분한다.
    for i in 0..3 {
        let x = 0.128 + i as f64 * 0.058;
        for j in 0..3 {
            let y = 2.607 + j as f64 * 0.055;
            let plate = |u, v| panel(d, x + u, y + v, 0.001);
            m.sheet(COATED, CAST, &plate, -0.023, -0.026, 0.023, 0.026, None);
            m.sheet(COATED, GREY, &plate, -0.016, -0.027, 0.016, -0.026, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 주로 쓰는 왼쪽 눈과 중앙 눈에서 손잡이의 점을 각 표시판 아래 모서리의 평면에 투영한다.
    fn below_displays(p: V) {
        for [x, y, z] in CAB.eyes {
            for screen in CAB.screens {
                let [_, _, right, left] = screen.corners;
                let slope = (left[2] - right[2]) / (right[0] - left[0]);
                let scale = (z - left[2] + slope * (x - left[0])) / (z - p[2] - slope * (p[0] - x));
                let hit = x + scale * (p[0] - x);
                if scale > 1. && (left[0]..=right[0]).contains(&hit) {
                    assert!(y + scale * (p[1] - y) < left[1] - 0.01, "{p:?} {}", screen.name);
                }
            }
        }
    }

    #[test]
    fn both_desks_clear_the_moving_parts() {
        let mut count = [0; 2];
        cab_mechanisms(true, |name, home, motion, shape| {
            let rear = name.starts_with("rear_");
            let item = name.strip_prefix("rear_").unwrap_or(name);
            count[usize::from(rear)] += 1;
            let sign = if rear { -1. } else { 1. };
            let e = home.elements;
            let x = sign * e[12];
            let lever = HANDLES.iter().any(|k| (k - x).abs() < 1e-8);
            let gauge = matches!(item, "pressure_main" | "pressure_brake" | "speed" | "effort");
            for k in 0..=32 {
                let t = k as f64 / 32.;
                let travel = if item == "effort" { 2. * t - 1. } else { t };
                let mut rot = Matrix4::new();
                let shift = match motion {
                    Motion::Turn(axis, sweep) => {
                        rot.make_rotation_axis(v3(axis[0], axis[1], axis[2]), travel * sweep);
                        [0.; 3]
                    }
                    Motion::Slide(v) => v.map(|a| a * travel),
                };
                let r = rot.elements;
                for v in &shape.body.vertices {
                    let [a, b, c] = v.position.map(f64::from);
                    let q: V = std::array::from_fn(|i| r[i] * a + r[i + 4] * b + r[i + 8] * c + shift[i]);
                    let mut p: V = std::array::from_fn(|i| e[i] * q[0] + e[i + 4] * q[1] + e[i + 8] * q[2] + e[i + 12]);
                    p[0] *= sign;
                    p[2] *= sign;
                    if lever {
                        assert!((p[0] - x).abs() < 0.029 && -p[2] < 8.2);
                        if p[1] > 2.56 {
                            below_displays(p);
                        }
                    } else if gauge {
                        let depth = panel_depth(p[0], p[1]) + p[2];
                        let front = if item.starts_with("pressure_") { 0.034 } else { 0.027 };
                        assert!((front - 0.0001..front + 0.005).contains(&depth));
                    } else if item == "seat" {
                        assert!(-p[2] < 8. && p[1] < 3.3);
                    } else {
                        // 양쪽 토글과 경보 버튼은 경사면 아래 조작판의 앞쪽에 남는다.
                        assert!(p[0] > 0. && p[0] < 0.24 && -p[2] < 8.17);
                    }
                }
            }
        });
        assert_eq!(count, [12, 12]);
    }

    #[test]
    fn dark_rear_display_and_cab_power() {
        for d in SIDES {
            for on in [true, false] {
                let mut shell = Shell::new(true);
                shell.lights.cab = on;
                detail(&shell, d);
                for i in [2, 3] {
                    lcd(&shell.body, i, d, on);
                }
                let shape = shell.pack().body;
                assert!(shape.indices.len() / 3 < 1500);
                assert_eq!(shape.vertices.iter().any(|v| v.finish[2] > 0), on && d < 0.);
                for v in &shape.vertices {
                    let [x, y, z] = v.position.map(f64::from);
                    assert!(y < HOOD_BOTTOM && x.abs() < 1.32 && d * z < cab_nose(y) - 0.1);
                }
            }
        }
    }
}
