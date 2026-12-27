//! 산천과 SRT의 운전대. 경강선 140751과 수서발 609열차의 우후방 사진에서
//! 서류대 옆 짧은 축과 바깥쪽 독립 봉을 구별했다. 609는 열차 번호다.
//! 2018년 경강선 보도와 2016년 SRT 개통 보도에서 하단 키와 스위치 열을,
//! 후자에서 윗덮개와 솟은 어깨를 참고했다. 16·303편성의 실측은 아니다.
use super::super::sancheon::CAB;
use super::*;

const TIP: f64 = -11.35;
const STEEL: Finish = Finish::new([0.38, 0.64, 0., 0.]);
const TRIM: Finish = Finish::new([0.56, 0.06, 0., 0.]);
const CLOTH: Finish = Finish::new([0.83, 0.01, 0., 0.]);
const GRAPHITE: f64 = rgb(0x24292f);

// sancheon/desk.rs의 손잡이 중심과 반폭. 가려진 왼쪽도 원래 위치와 행정을 쓴다.
#[derive(Clone, Copy)]
struct Lever {
    x: f64,
    d: f64,
    height: f64,
    half: f64,
    radius: f64,
}

const LEFT: Lever = Lever { x: -0.194, d: 3.090, height: 0.068, half: 0.048, radius: 0.019 };
const RIGHT: Lever = Lever { x: 0.303, d: 3.108, height: 0.108, half: 0.054, radius: 0.020 };

fn desk(x: f64, d: f64) -> V {
    [x, 2.455 + (3.27 - d) * 0.134, TIP + d + 0.20 * (x / 1.05).powi(2)]
}

impl Lever {
    fn pivot(self) -> V {
        let [x, y, z] = desk(self.x, self.d);
        [x, y + 0.036, z]
    }

    // 기존 폭 28 mm 홈 양옆의 턱. 오른쪽 19~30 mm에 있는 눈금을 비운다.
    fn mount(self, m: &CoachMesh) {
        let [x, y, z] = self.pivot();
        for s in SIDES {
            m.box_(TRIM, rgb(0x505459), [x + s * 0.0164, y - 0.002, z], [0.003, 0.006, 0.184]);
            for end in SIDES {
                let bolt = |h| [x + s * 0.041, y + h, z + end * 0.080];
                m.rod(STEEL, rgb(0x838581), bolt(-0.005), bolt(-0.0018), 0.0054, 6., 0.0045, true);
            }
        }
    }

    // 아래 부싱과 검은 손잡이로 넓어지는 목은 축의 국소 좌표에 둔다.
    // 양 끝의 작은 마개와 고무 띠도 같은 마디를 따라간다.
    fn moving(self, m: &CoachMesh, sr: bool) {
        let silver = rgb(0xa3a7a5);
        let h = self.height;
        let at = |y| [0., y, 0.];
        m.rod(STEEL, silver, at(0.0065), at(0.019), 0.013, 10., 0.0118, true);
        m.rod(TRIM, GRAPHITE, at(h - 0.032), at(h - 0.020), 0.0104, 8., 0.0146, true);
        for s in SIDES {
            let end = |inset| [s * (self.half - inset), h, 0.];
            let r = self.radius + 0.0012;
            m.rod(TRIM, rgb(0x313438), end(0.013), end(0.009), r, 12., r, true);
            m.rod(TRIM, if sr { GRAPHITE } else { rgb(0x555958) }, end(0.001), end(-0.0016), 0.009, 8., 0.007, true);
        }
    }
}

// 운전석에서 보아 좌하단부터 반시계 방향. 밑면은 원래 판에 물리고 윗면만 닫는다.
fn moulding(m: &CoachMesh, base: [V; 4], lift: [f64; 2], color: f64) {
    let top: [V; 4] = std::array::from_fn(|i| {
        let [x, y, z] = base[i];
        [x, y, z + lift[i / 2]]
    });
    m.loft(TRIM, GRAPHITE, &base, &top, true);
    let [a, b, c, d] = top;
    m.quad(TRIM, color, a, b, c, d, None, None, None);
}

// 아래 두 줄의 키는 원래 판에 있다. 중앙 세로 화면의 아래쪽 삼각형을
// 그대로 연장해 경사진 받침에 열 사이의 홈과 칸막이를 맞춘다.
fn keys(m: &CoachMesh, sr: bool) {
    let edge = if sr { rgb(0x465661) } else { rgb(0x45494b) };
    for screen in &CAB.screens[1..3] {
        let [a, _, c, d] = screen.corners;
        let at = |u: f64, v: f64| {
            let mut p = [0, 1, 2].map(|i| d[i] + u * (c[i] - d[i]) + (v - 1.) * (d[i] - a[i]));
            p[2] -= 0.001;
            p
        };
        let strip = |l, r, t, b, h, color| {
            moulding(m, [at(l, b), at(r, b), at(r, t), at(l, t)], [h; 2], color);
        };
        for (l, r) in [(-0.042, -0.018), (1.018, 1.042)] {
            strip(l, r, 1.069, 1.232, 0.009, edge);
        }
        for (t, b) in [(1.069, 1.074), (1.140, 1.150), (1.218, 1.232)] {
            strip(-0.018, 1.018, t, b, 0.008, edge);
        }
        for k in 0..5 {
            let u = 0.148 + 0.174 * f64::from(k);
            for (t, b) in [(1.074, 1.140), (1.150, 1.218)] {
                strip(u - 0.010, u + 0.010, t, b, 0.006, GRAPHITE);
            }
        }
    }
}

// 은색 토글 위, 기존 전류계 왼쪽에 보이는 두 번째 줄. 폭·수량·기울기는
// 빈 폭에서 어림했다. 스위치의 용도나 글자는 정하지 않는다.
fn rockers(m: &CoachMesh) {
    let face = |x: f64, y: f64| {
        let t = (y - 2.51) / 0.26;
        [x, y, TIP + 2.86 - 0.19 * t + 0.20 * (x / (1.05 - 0.21 * t)).powi(2)]
    };
    for k in 0..4 {
        let x = 0.213 + 0.027 * f64::from(k);
        let block = |w, a, b, depth| [face(x - w, a), face(x + w, a), face(x + w, b), face(x - w, b)].map(|[u, y, z]| [u, y, z + depth]);
        moulding(m, block(0.012, 2.632, 2.647, -0.005), [0.014; 2], rgb(0x3d4346));
        moulding(m, block(0.009, 2.634, 2.645, 0.008), [0.011, 0.005], rgb(0xa7a9a3));
    }
}

fn outer_post(m: &CoachMesh) {
    // 609의 손 옆 짧은 금속 축과, 그 바깥에 따로 서는 주름대.
    // 기존 봉 아래 플랜지와 손잡이 아래의 이음만 고정한다.
    let [x, y, z] = desk(0.48, 3.11);
    let p = |h| [x, y + h, z];
    m.rod(TRIM, rgb(0x515456), p(0.025), p(0.033), 0.042, 10., 0.038, true);
    m.rod(TRIM, rgb(0x393d41), p(0.119), p(0.130), 0.0158, 10., 0.015, true);
}

// SRT의 운전석만. 기존 청색 등판의 무늬가 끝나는 높이 위에서 양 어깨가
// 앞으로 나온다. 덧씌운 윗단에 줄을 넣고 안쪽 쿠션과 보조석은 보존한다.
fn shoulders(m: &CoachMesh) {
    let p = |x, h, d| [x, CAB.floor + h, TIP + 3.74 + d];
    for s in SIDES {
        m.housing(CLOTH, rgb(0x395a82), p(s * 0.194, 1.157, 0.182), [0.076, 0.158, 0.094], 0.033, 'z', 2.);
    }
    m.housing(CLOTH, rgb(0x344d70), p(0., 1.291, 0.206), [0.244, 0.070, 0.129], 0.024, 'z', 3.);
    for s in SIDES {
        for k in -3..=3 {
            let x = 0.028 * f64::from(k);
            let band = |depth| {
                let at = |x, h| p(s * x, h, 0.206 + s * depth);
                [at(x - 0.004, 1.274), at(x, 1.274), at(x + 0.004, 1.308), at(x, 1.308)]
            };
            let top = band(0.0656);
            m.loft(CLOTH, rgb(0x4d6380), &band(0.063), &top, true);
            let [a, b, c, d] = top;
            m.quad(CLOTH, rgb(0x647c96), a, b, c, d, None, None, None);
        }
    }
}

pub(super) fn draw(m: &CoachMesh, kind: IntercityKind, part: Part) {
    let sr = kind == IntercityKind::Srt;
    match part {
        Part::Fixed => {
            LEFT.mount(m);
            RIGHT.mount(m);
            keys(m, sr);
            rockers(m);
            outer_post(m);
            if sr {
                shoulders(m);
            }
        }
        Part::Brake => LEFT.moving(m, sr),
        Part::Throttle => RIGHT.moving(m, sr),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KINDS: [IntercityKind; 2] = [IntercityKind::Sancheon, IntercityKind::Srt];

    fn points(kind: IntercityKind, part: Part) -> Vec<V> {
        let m = CoachMesh::new(false, false, false);
        draw(&m, kind, part);
        let buffers = m.take();
        assert!(buffers.glass.indices.is_empty() && buffers.screen.indices.is_empty() && buffers.atlas.indices.is_empty());
        let faces = match part {
            Part::Fixed if kind == IntercityKind::Srt => 1148,
            Part::Fixed => 700,
            _ => 232,
        };
        assert_eq!(buffers.body.indices.len(), 3 * faces);
        buffers.body.vertices.iter().map(|v| v.position.map(f64::from)).collect()
    }

    fn view([x, y, z]: V) -> [f64; 2] {
        let [a, b, c] = CAB.eyes[0];
        [(x - a) / (c - z), (y - b) / (c - z)]
    }

    #[test]
    fn both_handles_clear_the_tray_and_leave_the_displays_visible() {
        for kind in KINDS {
            for (part, lever, rest, span) in [(Part::Brake, LEFT, -0.17, 0.45), (Part::Throttle, RIGHT, 0.18, -0.37)] {
                let [a, b, c] = lever.pivot();
                let grip = points(kind, part);
                for k in 0..=20 {
                    let (s, t) = (rest + span * f64::from(k) / 20.).sin_cos();
                    for &[dx, dy, dz] in &grip {
                        let [x, y, z] = [a + dx, b + dy * t - dz * s, c + dy * s + dz * t];
                        // 서류대 양옆, 역전기와 독립 봉 사이. 바닥의 홈 위에서만 움직인다.
                        assert!((x - 0.043).abs() > 0.180 && (-0.35..0.41).contains(&x));
                        assert!(y > b + 0.002 && (3.06..3.17).contains(&(z - TIP)));
                        let [u, v] = view([x, y, z]);
                        assert!(u.abs() > 0.26);
                        for screen in CAB.screens {
                            let [l, bottom] = view(screen.corners[3]);
                            let [r, end] = view(screen.corners[2]);
                            let edge = bottom + (end - bottom) * ((u - l) / (r - l)).clamp(0., 1.);
                            assert!(u < l - 0.006 || u > r + 0.006 || v < edge - 0.006);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn dividers_fit_between_existing_keys_above_the_paper() {
        let m = CoachMesh::new(false, false, false);
        keys(&m, false);
        let keys = m.take().body;
        // 각 테는 옆면 넷과 앞면 하나다. 실제 키 24개와 테의 투영 폭을 비교한다.
        assert_eq!(keys.vertices.len(), 30 * 20);
        for strip in keys.vertices.chunks_exact(20) {
            let bounds =
                |i: usize| strip.iter().map(|p| f64::from(p.position[i])).fold([f64::INFINITY, f64::NEG_INFINITY], |[l, r], x| [l.min(x), r.max(x)]);
            let ([l, r], [b, t]) = (bounds(0), bounds(1));
            for side in SIDES {
                for i in 0..6 {
                    let x = side * 0.095 + 0.143 * (0.061 + 0.174 * f64::from(i) - 0.5);
                    for v in [1.105, 1.185] {
                        let y = 2.555 - (v - 1.) * 0.180;
                        assert!(r < x - 0.0088 || l > x + 0.0088 || t < y - 0.0053 || b > y + 0.0053);
                    }
                }
            }
            for p in strip {
                let [u, v] = view(p.position.map(f64::from));
                let [_, y, z] = CAB.eyes[0];
                assert!(u.abs() < 0.26 && y + (z - TIP - 2.949) * v > 2.535 + 0.010);
            }
        }
    }

    #[test]
    fn fixed_trim_stays_below_the_window_or_behind_the_eye() {
        for kind in KINDS {
            let mut seat = false;
            for [x, y, z] in points(kind, Part::Fixed) {
                if z > CAB.eyes[0][2] {
                    seat = true;
                    assert!(x.abs() < 0.24 && z > CAB.eyes[0][2] + 0.28);
                    assert!((1.070..1.330).contains(&(y - CAB.floor)));
                } else {
                    assert!(x.abs() < 0.53 && y < 2.65 && z < CAB.eyes[0][2] - 0.25);
                    if (2.631..2.648).contains(&y) {
                        // 토글 끝과 경고등 열 사이, 전류계 왼쪽.
                        assert!(x > 0.20 && x < 0.362 - 0.044);
                    }
                }
            }
            assert_eq!(seat, kind == IntercityKind::Srt);
        }
    }
}
