//! 이음과 청룡 운전대의 근접 마감. 이음 E15(현대차그룹 CONT0000000000220468),
//! 국가철도공단 2021-003007 ⑧, 청룡 서울역 보도사진 6611332와 대조했다.
//! 강릉선 보도(2022-08-08 01:17)는 앞창, 청룡 시승(2024-04-23 00:31~35)은
//! 계기 배열의 근거다. 차호별 차이와 손잡이의 기능·행정은 판독되지 않는다.
//! 원래 조작 마디와 의자를 유지하고, 가려진 단면과 마감 두께는 추정했다.
use super::super::eum::CAB;
use super::*;
use crate::train::emu_ktx::dimensions::{CAB_HALF, DRAGON_NOSE, EUM_NOSE, HALF, Nose, flow};
use crate::train::geometry::along;
use crate::train::intercity::{cross, minus, normalize};

const EYE: V = CAB.eyes[0];
const EDGE: Finish = Finish::new([0.39, 0.39, 0., 0.]);
const SATIN: Finish = Finish::new([0.53, 0.08, 0., 0.]);
const RUBBER: Finish = Finish::new([0.76, 0.02, 0., 0.]);
const DARK: f64 = rgb(0x14171a);

pub(super) fn draw(m: &CoachMesh, kind: IntercityKind, part: Part) {
    match part {
        Part::Brake => grip(m, 0.150),
        Part::Throttle => grip(m, 0.170),
        Part::Fixed => {
            let dragon = kind == IntercityKind::Cheongryong;
            lower_seal(m, if dragon { &DRAGON_NOSE } else { &EUM_NOSE });
            for angle in [-60., -46.] {
                gate(m, angle);
            }
            boot(m);
            switches(m);
            for k in 0..3 {
                bezel(m, k, dragon);
            }
            if dragon {
                selector(m);
            }
        }
    }
}

// 손잡이의 축이 원점이다. eum/desk::handle의 8각 쇠줄기와 10각 캡 사이에
// 죔쇠를 끼우고 손잡이 끝의 턱을 감싼다. 양끝은 원래 단면 안으로 물린다.
fn grip(m: &CoachMesh, length: f64) {
    let sleeve = |y: f64, n: f64, f, color, profile: &[[f64; 2]]| {
        for pair in profile.windows(2) {
            let [[a, r], [b, s]] = [pair[0], pair[1]];
            m.rod(f, color, [0., y + a, 0.], [0., y + b, 0.], r, n, s, false);
        }
    };
    sleeve(0., 8., EDGE, rgb(0x646970), &[[0.012, 0.006], [0.014, 0.009], [0.020, 0.009], [0.023, 0.006]]);
    sleeve(length * 0.6, 10., SATIN, rgb(0x25282b), &[[-0.009, 0.0055], [-0.006, 0.009], [0., 0.010], [0.005, 0.009]]);
    sleeve(length * 0.91, 10., RUBBER, rgb(0x1e2226), &[[-0.005, 0.016], [-0.003, 0.0183], [0.001, 0.0183], [0.004, 0.0145]]);
}

type Plane<'a> = &'a dyn Fn(f64, f64, f64) -> V;

// 윗면의 가운데를 비워 둔다. 가장자리 단면은 바깥에서 안으로 읽는다.
fn rim(m: &CoachMesh, at: Plane, shape: &[[f64; 3]]) {
    let ring = |[u, v, h]: V| [at(-u, -v, h), at(u, -v, h), at(u, v, h), at(-u, v, h)];
    for pair in shape.windows(2) {
        let color = if pair[1][2] >= pair[0][2] { rgb(0x464a50) } else { DARK };
        m.loft(SATIN, color, &ring(pair[0]), &ring(pair[1]), true);
    }
}

// 평행한 두 홈의 검은 판과 바깥 눈금 사이. 본체의 상판이 기울어져 있어
// 손잡이마다 따로 x와 z를 반지름으로 바꿔 높이를 읽는다.
fn gate(m: &CoachMesh, angle: f64) {
    let (s, c) = angle.to_radians().sin_cos();
    let at = |u, v, h| {
        let x: f64 = 0.68 * s + u;
        let d: f64 = 0.68 * c + v;
        [x, 2.170 + (x.hypot(d) - 0.5) / 12. + h, EYE[2] - d]
    };
    rim(m, &at, &[[0.019, 0.079, 0.008], [0.018, 0.078, 0.013], [0.014, 0.074, 0.013], [0.0135, 0.0735, 0.009]]);
    for x in [-0.027, 0.027] {
        m.rod(EDGE, rgb(0x73767b), at(x, -0.077, 0.008), at(x, -0.077, 0.012), 0.003, 6., 0.0024, true);
    }
}

// E15 우측의 짧은 독립 봉이다. 기존 다섯 고무턱 사이 1 mm의 빈 골 네 곳과
// 위아래만 잇는다. 청룡은 손에 가려 기존 공용 봉에 같은 마감을 가정했다.
fn boot(m: &CoachMesh) {
    let (s, c) = 46_f64.to_radians().sin_cos();
    let at = |y| [0.62 * s, 2.19 + y, EYE[2] - 0.62 * c];
    let join = |a, b, r, t| m.rod(RUBBER, DARK, at(a), at(b), r, 14., t, false);
    join(-0.007, 0.001, 0.038, 0.034);
    for i in 0..4 {
        let (y, r) = (0.011 * f64::from(i), 0.036 - 0.004 * f64::from(i));
        join(y + 0.0097, y + 0.0113, 0.8 * r - 0.0004, r - 0.0045);
    }
    join(0.0535, 0.061, 0.0155, 0.006);
}

// 청룡의 왼쪽 가로판 아래 적색 단추와 녹색 사각 둘 옆에 있는 금속 조작부.
// 기존 검은 축 아래의 와셔와 두 귀퉁이 체결부만 둔다.
fn selector(m: &CoachMesh) {
    let (s, c) = (-41_f64).to_radians().sin_cos();
    let at = |x, z, h| [0.80 * s + x, 2.170 + 0.30 * 0.083 + h, EYE[2] - 0.80 * c + z];
    m.rod(EDGE, rgb(0x666b70), at(0., 0., 0.005), at(0., 0., 0.009), 0.020, 12., 0.0185, true);
    for side in SIDES {
        let pin = |h| at(0.019 * side, 0.019 * side, h);
        m.rod(EDGE, DARK, pin(0.005), pin(0.008), 0.0032, 6., 0.0028, true);
    }
}

fn switch_at(u: f64, v: f64, h: f64) -> V {
    // eum::PANELS[5]. 오른쪽 판은 화면 네 장과 기울기가 다르다.
    let (s, c) = 22_f64.to_radians().sin_cos();
    let (a, b) = 26_f64.to_radians().sin_cos();
    let r = 0.90 + v * a - h * b;
    [s * r + c * u, 2.310 + v * b + h * a, EYE[2] - c * r + s * u]
}

// 두 줄 모두 기존 스위치 7개와 구분대 8개를 받치는 홈과 빗장.
// 반대쪽 회전 노브는 u=65 mm부터이고 이름표는 각 줄의 v=-12 mm 아래다.
fn switches(m: &CoachMesh) {
    for row in [0.012, -0.066] {
        let at = |u, v, d| switch_at(u, row + v, d);
        let bar = |x: f64, w: f64, lo, hi, depth, color| {
            let quad = |d| [at(x - w, lo, d), at(x + w, lo, d), at(x + w, hi, d), at(x - w, hi, d)];
            let top = quad(depth);
            m.loft(SATIN, color, &quad(0.009), &top, true);
            let [a, b, c, d] = top;
            m.quad(SATIN, color, a, b, c, d, None, None, None);
        };
        for i in 0..7 {
            bar(-0.112 + 0.0255 * f64::from(i), 0.0104, -0.006, 0.037, 0.0118, DARK);
        }
        bar(-0.0355, 0.093, 0.032, 0.039, 0.0175, rgb(0x43484b));
        m.rod(EDGE, rgb(0x51565b), at(-0.128, 0.001, 0.015), at(0.057, 0.001, 0.015), 0.0037, 8., 0.0037, true);
    }
}

// 화면 그림의 네 모서리에서 국소축을 잡는다. 직사각형 안쪽은 속도 지침과
// 화면이 꺼진 예비판까지 원래 운전실의 영역이다. h=0이 실제 표시 면이다.
fn display(k: usize) -> (f64, f64, impl Fn(f64, f64, f64) -> V) {
    let [tl, tr, br, bl] = CAB.screens[k].corners;
    let (a, b) = (minus(tr, tl), minus(tl, bl));
    let (x, y) = (normalize(a), normalize(b));
    let z = normalize(cross(x, y));
    let centre = [0, 1, 2].map(|i| (tl[i] + br[i]) / 2.);
    let half = |v: V| (v[0].hypot(v[1]).hypot(v[2])) / 2.;
    (half(a), half(b), move |u, v, h| [0, 1, 2].map(|i| centre[i] + u * x[i] + v * y[i] + h * z[i]))
}

fn bezel(m: &CoachMesh, k: usize, dragon: bool) {
    let (w, h, at) = display(k);
    rim(m, &at, &[[w + 0.011, h + 0.011, -0.003], [w + 0.010, h + 0.010, 0.0005], [w + 0.004, h + 0.004, 0.0005], [w + 0.003, h + 0.003, -0.003]]);
    if k == 0 {
        // E15에서 확인되는 가로판 모서리의 작은 고정구.
        if !dragon {
            for s in SIDES {
                for t in SIDES {
                    let pin = |d| at(s * (w + 0.007), t * (h + 0.007), d);
                    m.rod(EDGE, rgb(0x797d80), pin(-0.001), pin(0.002), 0.0025, 6., 0.002, true);
                }
            }
        }
    } else {
        // 세로판 오른쪽 아홉 개의 연한 키. 상부와 하부의 두 줄 키는 건드리지 않는다.
        for i in 0..9 {
            let key = |u, v, d| at(w + 0.025 + u, h - 0.012 - 0.021 * f64::from(i) + v, d);
            rim(m, &key, &[[0.009, 0.008, -0.006], [0.008, 0.007, -0.0015], [0.007, 0.006, -0.004]]);
        }
    }
}

// 앞창 아래가 코에서 뒤로 220 mm 휜다. 두 차종 모두 이 범위는 d < 2.6,
// 어깨 높이 > 1.5라 eum::Stock::deck의 반폭과 지수는 아래 식으로 줄어든다.
const SWEEP: f64 = 0.22;
fn crown(nose: &Nose, d: f64, x: f64) -> f64 {
    let shoulder = flow(nose.crease, d);
    let width = flow(HALF, d) * (1. - 0.05 * ((shoulder - 1.5) / 1.79).powi(2));
    let top = flow(nose.top, d);
    top - (top - shoulder) * (x.abs() / width).powf(2.6)
}

// 앞창 둘레 겉판과 유리가 14 mm, 내장이 75 mm 안에 있다. 안쪽의 검은
// 마감판이 유리에서 4 mm 더 넓어지는 부분까지 창턱의 두께만 넣는다.
fn jamb(nose: &Nose, d: f64, s: f64) -> [V; 4] {
    let [a, b] = nose.screen;
    let x = s * (0.87 + 0.07 * (d - a) / (b - a)) * ((d - a) / SWEEP).clamp(0., 1.).powf(1. / 3.2);
    let offset = |x: f64, sample: f64, depth: f64| {
        let dx = crown(nose, d, sample + 0.004) - crown(nose, d, sample - 0.004);
        let dz = crown(nose, d + 0.004, sample) - crown(nose, d - 0.004, sample);
        let n = normalize([-dx, 0.008, -dz]);
        let p = [x, crown(nose, d, x), d - CAB_HALF];
        [0, 1, 2].map(|i| p[i] - depth * n[i])
    };
    // 유리는 끝점 법선을 반폭의 .9995에서, 내장판은 첫 단면을 .0005만큼
    // 안으로 들어와서 계산한다. 좌우가 만나는 맨 아래는 한 점으로 모은다.
    let inner = if d == a { 0. } else { x + s * 0.004 };
    let sample = if d == a { 0. } else { inner + s * 0.0005 * (x.abs().max(0.80) + 0.10 - inner.abs()) };
    [offset(x, x, 0.), offset(x, 0.9995 * x, 0.014), offset(x, x, 0.066), offset(inner, sample, 0.075)]
}

fn lower_seal(m: &CoachMesh, nose: &Nose) {
    // 유리 하단은 screen_steps의 아홉 줄에 앞머리의 0.12 m 이하 간격
    // 단면과 도장 경계(2.2 m)를 합친다. 양끝 운전실에는 같은 부품을 쓴다.
    let a = nose.screen[0];
    let lining = [0., 0.0005, 0.006, 0.03, 0.08, 0.2, 0.4, 0.7, 1.].map(|t| a + SWEEP * t);
    let mut cuts = lining.to_vec();
    cuts.extend((0..=47).map(|i| 1. + 5.6 * f64::from(i) / 47.).chain([2.2]).filter(|d| *d > a && *d < a + SWEEP));
    cuts.sort_by(f64::total_cmp);
    for side in SIDES {
        let mut prev = jamb(nose, a, side);
        for d in cuts.iter().skip(1) {
            let mut next = jamb(nose, *d, side);
            // 겉판에만 있는 두 단면의 안쪽 끝은 기존 내장판의 직선 변에 꽂는다.
            // 같은 곡선을 재표본화하면 이음의 2.20 m 단면에서 5.3 mm 벗어난다.
            let i = lining.partition_point(|t| t < d);
            if lining[i] != *d {
                let (lo, hi) = (lining[i - 1], lining[i]);
                next[3] = along(jamb(nose, lo, side)[3], jamb(nose, hi, side)[3], (*d - lo) / (hi - lo));
            }
            let (left, right) = if side > 0. { (&prev, &next) } else { (&next, &prev) };
            for i in 0..3 {
                let color = [DARK, rgb(0x25282b), rgb(0x393c40)][i];
                m.quad(RUBBER, color, left[i], left[i + 1], right[i + 1], right[i], None, None, None);
            }
            prev = next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::CoachGeometry;

    fn model(kind: IntercityKind, part: Part) -> CoachGeometry {
        let m = CoachMesh::new(false, false, false);
        draw(&m, kind, part);
        let result = m.take();
        assert!(result.glass.indices.is_empty() && result.atlas.indices.is_empty() && result.screen.indices.is_empty());
        result.body
    }

    #[test]
    fn grips_clear_the_slots_paper_tray_and_buttons_throughout_travel() {
        // eum/desk::install 의 원점과 X축 회전. 제동은 왼쪽 둘 중 안쪽 봉이다.
        for (which, deg, r, rest, arc, len) in [(Part::Brake, -46_f64, 0.68, -0.14, 0.46, 0.15), (Part::Throttle, 26., 0.60, 0.17, -0.46, 0.17)] {
            let mesh = model(IntercityKind::Eum, which);
            assert_eq!(mesh.indices.len(), 168 * 3);
            assert_eq!(mesh, model(IntercityKind::Cheongryong, which));
            let (s, c) = deg.to_radians().sin_cos();
            for step in 0..=40 {
                let angle: f64 = rest + arc * f64::from(step) / 40.;
                let (sin, cos) = angle.sin_cos();
                for v in &mesh.vertices {
                    let [u, h, w] = v.position.map(f64::from);
                    assert!(h > 0. && h < len);
                    let x = s * r + u;
                    let above = h * cos - w * sin;
                    let d = c * r - (w * cos + h * sin);
                    assert!(above > 0.004 + (x.hypot(d) - r) / 12.);
                    assert!(x.abs() > 0.244 && above < len);
                    if which == Part::Throttle {
                        assert!(x < 0.60 * 31_f64.to_radians().sin() - 0.017);
                        // 최대로 밀면 손잡이 끝이 서류대 옆 봉 위를 지난다.
                        let y = 2.180 + (r - 0.50) * 0.083 + above;
                        assert!((d - 0.60).hypot(y - 2.199) > 0.0245);
                    } else {
                        assert!(x > -0.68 * 60_f64.to_radians().sin() + 0.038);
                        assert!(x < -0.66 * 32.5_f64.to_radians().sin() - 0.038);
                    }
                }
            }
        }
    }

    #[test]
    fn boot_spans_all_four_gaps_and_both_toggle_rows_have_hinges() {
        let m = CoachMesh::new(false, false, false);
        boot(&m);
        switches(&m);
        let mesh = m.take().body;
        let has = |point: V| mesh.vertices.iter().any(|v| minus(v.position.map(f64::from), point).iter().all(|e| e.abs() < 1e-6));
        let (s, c) = 46_f64.to_radians().sin_cos();
        for step in 0..4 {
            // 14각 주름관의 첫 점은 축에서 앞쪽으로 반지름만큼 떨어진 곳이다.
            let y = 2.19 + 0.011 * f64::from(step);
            let r = 0.036 - 0.004 * f64::from(step);
            let z = EYE[2] - 0.62 * c;
            assert!(has([0.62 * s, y + 0.010 - 0.0003, z - (r * 0.8 - 0.0004)]));
            assert!(has([0.62 * s, y + 0.011 + 0.0003, z - (r - 0.0045)]));
        }
        for row in [0.012, -0.066] {
            for u in [-0.128, 0.057] {
                assert!(has(switch_at(u, row + 0.001, 0.015)));
            }
            for i in 0..7 {
                let u = -0.112 + f64::from(i) * 0.0255;
                assert!(has(switch_at(u - 0.0104, row - 0.006, 0.009)));
                assert!(has(switch_at(u + 0.0104, row + 0.037, 0.0118)));
            }
        }
    }

    #[test]
    fn frame_stays_outside_the_display_from_the_drivers_eye() {
        let dot = |a: V, b: V| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        for k in 0..3 {
            let (w, h, at) = display(k);
            let p = at(0., 0., 0.);
            let x = minus(at(1., 0., 0.), p);
            let y = minus(at(0., 1., 0.), p);
            let n = minus(at(0., 0., 1.), p);
            let eye = minus(EYE, p);
            assert!(dot(n, eye) > 0.8);
            let m = CoachMesh::new(false, false, false);
            bezel(&m, k, false);
            for v in &m.take().body.vertices {
                let q = minus(v.position.map(f64::from), p);
                let ray = minus(q, eye);
                let t = -dot(eye, n) / dot(ray, n);
                let at_glass = [0, 1, 2].map(|i| eye[i] + t * ray[i]);
                assert!(dot(at_glass, x).abs() > w + 0.002 || dot(at_glass, y).abs() > h + 0.002);
            }
        }
    }

    #[test]
    fn seal_meets_the_glass_below_the_sightline_on_each_nose() {
        for (kind, nose) in [(IntercityKind::Eum, &EUM_NOSE), (IntercityKind::Cheongryong, &DRAGON_NOSE)] {
            let model = model(kind, Part::Fixed);
            assert_eq!(model.indices.len(), 1112 * 3);
            for v in &model.vertices {
                let [x, y, z] = v.position.map(f64::from);
                assert!(x.abs() < 0.90 && y > 2.15 && y < EYE[1] - 0.1 && z < EYE[2] - 0.24 && z >= -CAB_HALF);
            }
            let a = nose.screen[0];
            assert!(a + SWEEP < 2.6 && flow(nose.crease, a) > 1.5);
            for step in 0..=16 {
                let d = a + SWEEP * f64::from(step) / 16.;
                let [lip, glass, _, lining] = jamb(nose, d, 1.);
                let length = |p: V| p[0].hypot(p[1]).hypot(p[2]);
                assert!((length(minus(glass, lip)) - 0.014).abs() < 1e-6);
                assert!((length(minus(lining, lip)) - 0.075).abs() < 0.001);
                assert!(lip[1] > glass[1] && glass[1] > lining[1]);
            }
        }
    }
}
