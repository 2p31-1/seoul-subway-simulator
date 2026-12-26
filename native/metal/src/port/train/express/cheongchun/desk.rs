//! 청춘 운전대의 고정 부품. 가동 손잡이와 바늘은 부모의 cab_controls 한 벌만 쓴다.
use super::*;

const RED_CAP: f64 = rgb(0xc8493c);
const GREEN_CAP: f64 = rgb(0x49a272);
const AMBER: f64 = rgb(0xe99c44);

// 측면과 뒷판까지 닫는다. 앞면 쪽으로 높이가 변하는 키 받침에도 같은 단면 순서를 쓴다.
fn case(m: &CoachMesh, f: Finish, c: f64, back: [V; 4], face: [V; 4]) {
    m.loft(f, c, &back, &face, true);
    let [a, b, p, q] = face;
    m.quad(f, c, a, b, p, q, None, None, None);
    let [a, b, p, q] = back;
    m.quad(f, c, q, p, b, a, None, None, None);
}

// 오른쪽 계기와 단말을 운전석에서 따로 볼 수 있도록 단말의 왼쪽 끝을 조금 앞쪽으로 돌렸다.
fn radio(u: f64, v: f64, depth: f64) -> V {
    let (s, c) = (-0.35_f64).sin_cos();
    [0.976 + u * c + depth * s, 2.127 + v, -8.675 - u * s + depth * c]
}

pub(super) fn terminal(m: &CoachMesh) {
    let shade = indoor(0.23);
    let shell = |d| {
        [
            radio(-0.185, -0.101, d),
            radio(0.185, -0.101, d),
            radio(0.185, 0.085, d),
            radio(-0.185, 0.085, d),
        ]
    };
    case(m, shade, MASK, shell(-0.09), shell(0.));
    let edge = |d| {
        [
            radio(-0.188, 0.079, d),
            radio(0.188, 0.079, d),
            radio(0.188, 0.089, d),
            radio(-0.188, 0.089, d),
        ]
    };
    case(m, RUBBERY, EDGE, edge(-0.092), edge(0.015));
    let front = |u, v| radio(u, v, 0.001);
    let rim = |u, v| radio(u, v, 0.005);
    m.round(GLASS, rgb(0x17252e), &front, 0.022, 0., 0.276, 0.124, 0.008, 2.);
    m.ring_with(RUBBERY, EDGE, &rim, 0.022, 0., 0.290, 0.138, 0.015, 0.007, &front, 0.008, 2.);
    for (v, c) in [(0.035, GREEN_CAP), (-0.007, AMBER)] {
        m.rod(IRON, EDGE, radio(-0.155, v, -0.001), radio(-0.155, v, 0.005), 0.014, 8., 0.013, true);
        m.rod(CAB_LIGHT, c, radio(-0.155, v, 0.004), radio(-0.155, v, 0.009), 0.009, 8., 0.008, true);
    }
    for i in 0..4 {
        let y = -0.069 + 0.008 * i as f64;
        m.sheet(IRON, EDGE, &front, -0.172, y, -0.138, y + 0.003, None);
    }
}

// 41·45초 그림은 같은 편성인지 불확실하다. 숫자나 운전 상태를 고정해 넣지 않는다.
pub(super) fn page(m: &CoachMesh, index: usize) {
    let [a, b, _, d] = CAB.screens[index].corners;
    let at = |u, v| [mix(a[0], b[0], u), mix(a[1], d[1], v), mix(a[2], d[2], v) + 0.003];
    match index {
        0 => {
            for i in 0..6 {
                let v = 0.09 + i as f64 * 0.143;
                m.sheet(
                    INFORMATION,
                    if i == 2 { AMBER } else { rgb(0x78b8b7) },
                    &at,
                    0.085,
                    v + 0.078,
                    0.21,
                    v,
                    None,
                );
                m.sheet(INFORMATION, rgb(0x366277), &at, 0.26, v + 0.056, 0.87, v + 0.022, None);
            }
        }
        1 => {
            m.sheet(INFORMATION, PEARL, &at, 0.78, 0.815, 0.79, 0.198, None);
            m.sheet(INFORMATION, PEARL, &at, 0.79, 0.815, 0.94, 0.799, None);
        }
        _ => m.sheet(INFORMATION, rgb(0x0c1924), &at, 0.029, 0.967, 0.971, 0.033, None),
    }
}

const MIC: [V; 4] = [
    [0.923, 2.056, -8.475],
    [0.918, 2.099, -8.470],
    [0.896, 2.143, -8.456],
    [0.832, 2.230, -8.417],
];
const TIP: V = [0.812, 2.255, -8.405];
fn microphone(m: &CoachMesh) {
    m.rod(IRON, MASK, [0.923, 2.025, -8.475], MIC[0], 0.035, 10., 0.024, true);
    m.tube(RUBBERY, EDGE, &MIC[..3], 0.008, 7., false);
    m.rod(STEEL, STEEL_GREY, MIC[2], MIC[3], 0.009, 7., 0.009, true);
    m.rod(RUBBERY, ARM_DARK, MIC[3], TIP, 0.014, 9., 0.020, true);
    m.rod(RUBBERY, EDGE, TIP, [0.803, 2.266, -8.400], 0.021, 9., 0.015, true);
}

fn keys(m: &CoachMesh) {
    // 1분 27~32초의 녹·녹·적·녹·녹 한 줄. 위쪽 쐐기형 판의 키 간격과 수량은 추정.
    for i in 0..5 {
        let x = 0.34 + 0.114 * i as f64;
        let color = if i == 2 { RED_CAP } else { GREEN_CAP };
        m.rod(IRON, EDGE, [x, 2.026, -8.466], [x, 2.044, -8.466], 0.035, 10., 0.033, true);
        m.rod(CAB_LIGHT, color, [x, 2.043, -8.466], [x, 2.059, -8.466], 0.026, 10., 0.024, true);
    }
    let face = |x: f64, t: f64, h: f64| [x, 2.047 + t * 0.224 + h, -8.565 - t];
    let back = |x, t| [x, 2.026, -8.565 - t];
    case(
        m,
        indoor(0.32),
        ARM_DARK,
        [back(0.308, 0.), back(0.66, 0.), back(0.66, 0.142), back(0.308, 0.142)],
        [face(0.308, 0., 0.), face(0.66, 0., 0.), face(0.66, 0.142, 0.), face(0.308, 0.142, 0.)],
    );
    for i in 0..7 {
        let x = 0.343 + i as f64 * 0.047;
        for (t, c) in [(0.043, if i == 1 || i == 5 { RED_CAP } else { AMBER }), (0.099, STEEL_GREY)] {
            let button = |h| {
                [
                    face(x - 0.019, t - 0.016, h),
                    face(x + 0.019, t - 0.016, h),
                    face(x + 0.019, t + 0.016, h),
                    face(x - 0.019, t + 0.016, h),
                ]
            };
            case(m, if t < 0.05 { CAB_LIGHT } else { indoor(0.40) }, c, button(-0.001), button(0.009));
        }
    }
}

// 오른쪽 측창 손잡이 아래. 실차의 반대편 배열은 확인되지 않아 좌우로 복사하지 않는다.
fn side(m: &CoachMesh) {
    m.housing(indoor(0.41), STEEL_GREY, [1.436, 2.052, -7.35], [0.026, 0.083, 0.497], 0.015, 'x', 2.);
    for i in 0..4 {
        let z = -7.54 + 0.09 * i as f64;
        m.rod(IRON, MASK, [1.428, 2.052, z], [1.409, 2.052, z], 0.031, 9., 0.030, true);
        m.rod(
            CAB_LIGHT,
            if i % 2 == 0 { GREEN_CAP } else { RED_CAP },
            [1.411, 2.052, z],
            [1.396, 2.052, z],
            0.023,
            9.,
            0.021,
            true,
        );
    }
    m.rod(STEEL, SILVER, [1.426, 2.052, -7.169], [1.405, 2.052, -7.169], 0.023, 8., 0.020, true);
    m.box_(STEEL, STEEL_GREY, [1.39, 2.052, -7.169], [0.036, 0.010, 0.005]);
    m.housing(RUBBERY, EDGE, [1.369, 2.052, -7.169], [0.023, 0.033, 0.013], 0.006, 'z', 2.);
}

pub(super) fn draw(sh: &Shell) {
    let m = &sh.body;
    page(m, 1);
    keys(m);
    microphone(m);
    side(m);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_eyes_separate_gauge_terminal_and_microphone() {
        let m = mesh();
        pressure_gauge(&m, 1.);
        let gauge = m.take().body;
        microphone(&m);
        let mic = m.take().body;
        for [x, _, z] in CAB.eyes {
            let ray = |p: V| (p[0] - x) / (z - p[2]);
            let left = ray(radio(-0.174, 0., 0.001));
            let right = ray(radio(0.160, 0., 0.005));
            assert!(gauge.vertices.iter().all(|v| ray(v.position.map(f64::from)) + 0.02 < left));
            assert!(
                mic.vertices
                    .iter()
                    .all(|v| v.position[1] < 2.09 || ray(v.position.map(f64::from)) > right + 0.02)
            );
        }
    }

    #[test]
    fn switch_rows_clear_moving_controls_and_sill() {
        let m = mesh();
        keys(&m);
        for v in &m.take().body.vertices {
            let [x, y, z] = v.position.map(f64::from);
            // 토글 지지판의 우단과 기적·마스콘·역전기는 모두 이보다 왼쪽이다.
            assert!(x > 0.261 + 0.035 && x < 0.85);
            assert!(y < PRESSURE_Y - 0.113 - 0.01 && z > -8.72 && z < -8.42);
        }
        side(&m);
        for v in &m.take().body.vertices {
            let [x, y, _] = v.position.map(f64::from);
            assert!(x > 1.35 && x < 1.47);
            assert!(y > 1.999 && y < 2.128 - 0.023 - 0.008);
        }
        terminal(&m);
        microphone(&m);
        for v in &m.take().body.vertices {
            let [x, _, z] = v.position.map(f64::from);
            assert!(x > 0.78 && x < 1.20);
            assert!((x - 1.036).hypot(z + 8.535) > 0.066 + 0.015);
        }
    }

    #[test]
    fn cab_switch_also_extinguishes_fixed_indicators() {
        for cab_on in [true, false] {
            let sh = Shell::new(View::Near, RUNNING);
            if !cab_on {
                sh.body.surface.set(Some(dark_both));
            }
            terminal(&sh.body);
            for i in [0, 2] {
                page(&sh.body, i);
            }
            draw(&sh);
            let g = sh.pack().body;
            assert!(g.indices.len() / 3 < 1600);
            assert_eq!(g.vertices.iter().any(|v| v.finish[2] > 0), cab_on);
        }
    }
}
