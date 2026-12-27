//! 303편성용 운전실. 2021년 수서발 609열차 사진에서 청색 서류 받침과 오른쪽 수화기,
//! 높은 파란 등받이 및 세로 화면의 표시 배치를 참고했다. 609는 열차번호이고 편성은 다를 수 있다.
//! https://m.asiatime.co.kr/article/20210609500428
//! 손잡이의 축, 계기별 역할, 차양의 세부 기구와 의자의 치수는 추정이다.
pub(super) use super::desk::meters;
use super::*;

const SEA: f64 = rgb(0x325581);
const FABRIC: Finish = indoor(0.23);
const CASE: Finish = indoor(0.20);

// 현재 속도는 위쪽 원호 안의 가동 지침으로만 나타낸다. 그 아래는 숫자가 들어갈 자리,
// 맨 아래 녹색 세 칸은 지정 속도다. 사진의 운행 중 숫자를 고정하지 않는다.
pub(super) fn lcd(m: &CoachMesh, i: usize) {
    desk::lcd(m, i);
    if i != 1 && i != 2 {
        return;
    }
    let at = |u, v| desk::screen_at(i, u, v, 0.005);
    if i == 1 {
        let cyan = display(0.74, 7.);
        m.ring_with(cyan, rgb(0x829aab), &at, 0.46, 0.706, 0.270, 0.092, 0.015, 0.008, &at, 0.007, 2.);
        for k in 0..3 {
            let u = 0.267 + 0.178 * f64::from(k);
            m.ring_with(cyan, rgb(0x77b99c), &at, u, 0.8795, 0.169, 0.092, 0.009, 0.007, &at, 0.002, 2.);
        }
        m.sheet(cyan, rgb(0x708891), &at, 0.10, 0.788, 0.80, 0.794, None);
    }
    // 오른쪽 기능 키 아홉 개의 윗면. 원본 문자 대신 짧은 홈을 넣는다.
    let key = |u, v| desk::screen_at(i, u, v, 0.0118);
    for j in 0..9 {
        let v = 0.074 + 0.106 * f64::from(j);
        m.sheet(CASE, DARK, &key, 1.026, v - 0.004, 1.067, v + 0.004, None);
    }
}

pub(super) fn support(m: &CoachMesh) {
    desk::covered_support(m, rgb(0x7196ad));
}

// 운전석 오른쪽의 송수화기 한 벌. 아래쪽 받침은 상판의 경사 안까지 닿는다.
// 누름부와 짧은 나선줄의 방향은 뒤쪽에서 본 사진에 맞춰 어림했다.
pub(super) fn phone(m: &CoachMesh) {
    let x: f64 = 0.852;
    let y = 2.455 + (3.27 - 3.09) * 0.134;
    let z = TIP + 3.09 + 0.20 * (x / 1.05).powi(2);
    let p = |u: f64, h: f64, d: f64| [x + u, y + h, z + d];
    m.housing(CASE, rgb(0x383e43), p(0., 0., 0.), [0.128, 0.056, 0.266], 0.017, 'y', 2.);
    m.housing(CASE, DARK, p(0., 0.073, 0.), [0.049, 0.039, 0.198], 0.018, 'z', 3.);
    for s in SIDES {
        m.housing(CASE, rgb(0x15181c), p(0., 0.055, 0.089 * s), [0.079, 0.064, 0.074], 0.018, 'z', 3.);
        for k in -2..=2 {
            let u = f64::from(k) * 0.008;
            m.box_(CASE, rgb(0x42484e), p(u, 0.0874, 0.107 * s), [0.0025, 0.0012, 0.012]);
        }
    }
    let mut wire = vec![p(0.029, 0.058, 0.089), p(0.060, 0.061, 0.09), p(0.082, 0.054, 0.09)];
    for j in 0..=48 {
        let phase = TAU * f64::from(j) / 8.;
        wire.push(p(0.085 + 0.008 * phase.cos(), 0.036 + 0.008 * phase.sin(), 0.081 - 0.003 * f64::from(j)));
    }
    wire.extend([p(0.076, 0.031, -0.074), p(0.054, 0.016, -0.075)]);
    m.tube(CASE, rgb(0x181a1c), &wire, 0.0026, 5., false);
}

// 차양의 기존 가로봉에 물린 두 짧은 당김 탭. 내린 길이를 바꾸지 않는다.
pub(super) fn blind(m: &CoachMesh) {
    for s in SIDES {
        let [x, y, z] = off(s * 0.472, 3.095, -0.075);
        m.housing(CASE, rgb(0x535656), [x, y - 0.002, z + 0.005], [0.052, 0.031, 0.029], 0.006, 'x', 2.);
        m.box_(CASE, rgb(0x8b8981), [x, y - 0.026, z + 0.006], [0.028, 0.031, 0.004]);
        m.rod(
            CASE,
            DARK,
            [x - 0.021, y - 0.043, z + 0.007],
            [x + 0.021, y - 0.043, z + 0.007],
            0.006,
            8.,
            0.006,
            true,
        );
    }
}

// 높고 양옆이 둥근 푸른 시트. 쿠션과 좌판 앞쪽 모서리, 눈의 자리는 공용 운전실에 맞춘다.
pub(super) fn seat(m: &CoachMesh, [x, y, z]: V) {
    let p = |u: f64, h: f64, d: f64| [x + u, y + h, z + d];
    let steel = rgb(0x3f4346);
    m.rod(CASE, steel, p(0., 0., 0.), p(0., 0.36, 0.), 0.13, 14., 0.055, true);
    m.housing(FABRIC, SEA, p(0., 0.42, -0.05), [0.50, 0.12, 0.48], 0.07, 'y', 3.);
    m.housing(FABRIC, SEA, p(0., 0.862, 0.225), [0.47, 0.804, 0.130], 0.085, 'z', 4.);
    m.housing(FABRIC, rgb(0x294569), p(0., 1.208, 0.206), [0.289, 0.215, 0.105], 0.049, 'z', 3.);
    for s in SIDES {
        // 둥근 좌판 뒷모서리와 등판 사이에 두 지지대를 묻는다.
        m.rod(CASE, steel, p(s * 0.15, 0.413, 0.144), p(s * 0.15, 0.537, 0.228), 0.018, 8., 0.016, true);
        m.housing(CASE, rgb(0x1d1f22), p(s * 0.29, 0.62, 0.02), [0.055, 0.05, 0.32], 0.02, 'z', 2.);
        m.rod(CASE, steel, p(s * 0.226, 0.425, 0.10), p(s * 0.29, 0.61, 0.13), 0.014, 6., 0.014, true);
    }
    // 등판의 평평한 부분 안에 다색 곡선을 짧게 끊어 짠다. 무늬는 자체 도안이다.
    let colors = [0x678fba, 0x43a4b1, 0xb6a482, 0x719bc6, 0x395e9e];
    for s in SIDES {
        let d = 0.225 + s * 0.066;
        for row in 0..8 {
            let ribbon = |k: f64, extra: f64| {
                let t = k / 16.;
                let h = 0.555 + 0.069 * row as f64 + 0.022 * (TAU * (1.5 * t + row as f64 * 0.19)).sin();
                p((t - 0.5) * 0.344, h + extra, d)
            };
            for j in 0..16 {
                if (row + j) % 5 == 0 {
                    continue;
                }
                let k = j as f64;
                let c = colors[(row + j / 4) % colors.len()];
                let w = if j % 4 == 0 { 0.008 } else { 0.004 };
                m.quad(
                    FABRIC,
                    rgb(c),
                    ribbon(k, 0.),
                    ribbon(k + 1., 0.),
                    ribbon(k + 1., w),
                    ribbon(k, w),
                    None,
                    None,
                    None,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fittings() -> CoachMesh {
        let m = mesh();
        m.surface.set(Some(cab_finish));
        m
    }

    #[test]
    fn handset_seats_and_shade_are_outside_the_driver_view() {
        let eye = CAB.eyes[0];
        let x_limit = SCREENS[3].corners.into_iter().map(|[x, _, z]| x / (eye[2] - z)).fold(0., f64::max);
        let m = fittings();
        phone(&m);
        for v in &m.take().body.vertices {
            let [x, y, z] = v.position.map(f64::from);
            assert!(x > 0.76 && x + 0.016 < width_at(z - TIP, y));
            assert!(z < eye[2] && x / (eye[2] - z) > x_limit + 0.25);
        }
        blind(&m);
        for v in &m.take().body.vertices {
            let [x, y, z] = v.position.map(f64::from);
            assert!(y > eye[1] + 0.06);
            assert!(x.abs() + 0.016 < width_at(z - TIP, y));
        }
        for at in [[0., CAB_FLOOR, TIP + SEAT], [-0.80, CAB_FLOOR, TIP + 4.72]] {
            seat(&m, at);
            let g = m.take().body;
            for v in &g.vertices {
                let [x, y, z] = v.position.map(f64::from);
                assert!(x.abs() + 0.016 < width_at(z - TIP, y));
                assert!(y < eye[1] - 0.44 || z > eye[2] + 0.28);
                assert_eq!(v.finish[3], 5);
            }
            assert!(g.vertices.iter().any(|v| v.position[1] as f64 > eye[1] + 0.10));
        }
    }

    #[test]
    fn lower_speed_cells_have_separate_borders_and_light() {
        let base = fittings();
        desk::lcd(&base, 1);
        let count = base.take().body.vertices.len();
        let sr = fittings();
        lcd(&sr, 1);
        let g = sr.take().body;
        let [a, b, _, d] = SCREENS[1].corners;
        let mut present = [false; 3];
        for vertex in &g.vertices[count..] {
            if vertex.finish[3] != 7 {
                continue;
            }
            let [x, y, z] = vertex.position.map(f64::from);
            let u = (x - a[0]) / (b[0] - a[0]);
            let v = (y - a[1]) / (d[1] - a[1]);
            assert!(v > 0.65 && z > desk::screen_at(1, u, v, 0.0045)[2]);
            if v > 0.81 {
                for (k, seen) in present.iter_mut().enumerate() {
                    *seen |= (u - (0.267 + 0.178 * k as f64)).abs() < 0.085;
                }
            }
        }
        assert!(present.into_iter().all(|p| p));
    }
}
