//! 원형 고속열차. 2003년 시운전 영상의 은색 계기 테와 단차, 2010년 시승 사진의
//! 자판과 양쪽 차광막을 기준으로 했다. 가려진 결합부 단면과 치수는 모형에 맞춘 추정이다.
use super::super::{ktx::TIP, ktx_cab::CAB};
use super::*;
use crate::train::intercity::{cross, normalize};
use std::f64::consts::TAU;

const ALLOY: Finish = Finish::new([0.36, 0.57, 0., 24.]);
const MOULD: Finish = Finish::new([0.63, 0.025, 0., 24.]);
const RUBBER: Finish = Finish::new([0.81, 0., 0., 24.]);
const BLACK: f64 = rgb(0x1b2024);

// 기존 받침 위 축 중심. 가동 마디는 이 위치와 기울기를 이미 가진다.
const BRAKE: V = [-0.712, 2.7945824, TIP + 4.203];
const POWER: V = [0.30, 2.7980363, TIP + 4.163];
const REVERSE: V = [0.30, 2.7866358, TIP + 4.327];

pub(super) fn draw(m: &CoachMesh, kind: IntercityKind, part: Part) {
    debug_assert_eq!(kind, IntercityKind::Ktx);
    match part {
        Part::Fixed => {
            instruments(m);
            keypad(m);
            mounts(m);
            blinds(m);
        }
        Part::Brake => grip(m, 0.058, 0.020, rgb(0x60211c)),
        Part::Throttle => grip(m, 0.082, 0.024, rgb(0x292e33)),
    }
}

fn instruments(m: &CoachMesh) {
    // 압력계는 경사진 왼쪽 면의 직교축을 따른다. 반지름 38 mm 유리 밖,
    // 기존 은회색 바탕의 폭 5.32 mm 안에서만 바깥 턱과 안쪽 모따기를 만든다.
    let right = normalize([0.26, 0., -0.13]);
    let rise = [0., 0.17, -0.105];
    let normal = normalize(cross(right, rise));
    let up = cross(normal, right);
    let skew = normalize(rise);
    let centre = [-0.85, 2.884, TIP + 3.9905];
    for (x, y) in [(0., 0.046), (-0.066, -0.042), (0.066, -0.042)] {
        let ring = |r: f64, h: f64| -> [V; 28] {
            std::array::from_fn(|i| {
                let (s, c) = (TAU * i as f64 / 28.).sin_cos();
                [0, 1, 2].map(|k| centre[k] + x * right[k] + y * skew[k] + r * (right[k] * c + up[k] * s) + h * normal[k])
            })
        };
        let lip = ring(0.0422, 0.0019);
        m.loft(ALLOY, rgb(0xb9bdbb), &ring(0.0432, -0.0004), &lip, true);
        m.loft(ALLOY, rgb(0x858b8b), &lip, &ring(0.0391, -0.0004), true);
    }

    // 긴 눈금창의 아래 턱. 예약면 하단에서 비탈을 따라 내려오며 양 끝을 접는다.
    let [_, _, br, bl] = CAB.screens[1].corners;
    let section = |[x, y, z]: V, side: f64| {
        let dx = side * 0.008;
        let p = |down: f64, out: f64| [x + dx, y - 0.003 - down + 0.5 * out, z - 0.006 - dx / 14. + down * 0.105 / 0.17 + out];
        [p(0.008, -0.0004), p(0.007, 0.003), p(0.004, 0.0042), p(0.002, 0.001), p(0.002, -0.0004)]
    };
    let (left, right) = (section(bl, -1.), section(br, 1.));
    m.loft(MOULD, rgb(0x555c60), &right, &left, false);
    for i in 1..4 {
        m.tri(MOULD, BLACK, left[0], left[i], left[i + 1]);
        m.tri(MOULD, BLACK, right[0], right[i + 1], right[i]);
    }
}

// 직사각형의 네 면을 모서리에서 맞대어 잇는다. 안쪽은 빈 채로 남긴다.
fn frame(m: &CoachMesh, half: [f64; 2], width: f64, height: f64, at: impl Fn(f64, f64, f64) -> V) {
    let edge = |inset: f64, h: f64| {
        let [x, y] = half.map(|v| v - inset);
        [at(-x, -y, h), at(x, -y, h), at(x, y, h), at(-x, y, h)]
    };
    let a = edge(width * 0.22, height);
    let b = edge(width * 0.72, height);
    m.loft(MOULD, rgb(0x4b5052), &edge(0., -0.0004), &a, true);
    m.loft(ALLOY, rgb(0x767b7b), &a, &b, true);
    m.loft(RUBBER, BLACK, &b, &edge(width, -0.0004), true);
}

fn keypad(m: &CoachMesh) {
    // 기존 6×4 자판의 2.790~2.813 m 경사와 오른쪽 계기면의 꺾임을 함께 따른다.
    frame(m, [0.129, 0.084], 0.006, 0.003, |u, v, h| {
        let x = 0.66 + u;
        [x, 2.8015 + v * 0.023 / 0.17 + h, TIP + 3.87 + (x - 0.42) * 0.23 / 0.56 + 0.10 - v]
    });
}

fn mounts(m: &CoachMesh) {
    // 폭 22 mm 검은 홈과 오른쪽 눈금 사이의 빈 폭은 5 mm다.
    for ([x, y, z], length) in [(BRAKE, 0.057), (POWER, 0.067), (REVERSE, 0.034)] {
        frame(m, [0.0146, length + 0.0036], 0.0035, 0.0022, |u, v, h| [x + u, y + h, z - v]);
    }

    // 보조 제동의 둥근 받침 위 짧은 고정 부싱. 가로로 도는 팔은 기존 독립 마디에 남긴다.
    let p = |h: f64| [-0.84, 2.8121393 + h, TIP + 4.24];
    m.rod(MOULD, BLACK, p(-0.001), p(0.0035), 0.030, 16., 0.027, false);
    m.rod(ALLOY, rgb(0x919495), p(0.0035), p(0.006), 0.027, 16., 0.019, false);
    m.rod(RUBBER, BLACK, p(0.006), p(0.0068), 0.019, 16., 0.0135, false);
}

fn blinds(m: &CoachMesh) {
    // 기존 차광막의 안쪽·바깥쪽 끝을 잇는 롤러 축을 연장한다.
    // 가운데 칸막이와 양측 안감으로 올라가는 받침은 눈높이보다 위에만 둔다.
    for s in SIDES {
        let axis = |x: f64| {
            let t = (x - 0.08) / 0.72;
            [s * x, 3.379 - 0.05 * t, TIP + 4.308334 + 0.101850 * t]
        };
        for (edge, support) in [(0.08_f64, 0.026), (0.80, 0.824)] {
            let [x, y, z] = axis(support);
            let sign = (support - edge).signum();
            let face = axis(edge + sign * 0.008);
            m.box_(MOULD, rgb(0x77776f), [x, y + 0.005, z], [0.011, 0.037, 0.026]);
            m.rod(ALLOY, rgb(0x9fa19e), [x, y, z], face, 0.007, 8., 0.008, false);
            m.rod(MOULD, rgb(0x484a48), face, axis(edge - sign * 0.002), 0.015, 12., 0.019, true);
        }
    }
}

// 축 중심을 원점으로 한다. 가는 축의 아래 이음, 손잡이 밑 쇠테와 윗마개만 함께 회전한다.
fn grip(m: &CoachMesh, height: f64, radius: f64, cap: f64) {
    let ring = |h: f64, r: f64| -> [V; 12] {
        std::array::from_fn(|i| {
            let (s, c) = (TAU * i as f64 / 12.).sin_cos();
            [r * c, h, -r * s]
        })
    };
    let sleeve = |f, tint, profile: [[f64; 2]; 4]| {
        let rows = profile.map(|[h, r]| ring(h, r));
        for pair in rows.windows(2) {
            m.loft(f, tint, &pair[0], &pair[1], true);
        }
    };
    sleeve(RUBBER, BLACK, [[0.004, 0.0069], [0.005, 0.0095], [0.011, 0.0095], [0.013, 0.007]]);
    let at = |k: f64| height + radius * k;
    sleeve(ALLOY, rgb(0x858b8d), [[at(-0.97), 0.0065], [at(-0.88), 0.010], [at(-0.81), 0.0109], [at(-0.74), 0.009]]);
    let a = ring(at(0.78), 0.62 * radius);
    let b = ring(at(0.85), 0.58 * radius);
    let c = ring(at(0.90), 0.44 * radius);
    m.loft(RUBBER, BLACK, &a, &b, true);
    m.loft(MOULD, cap, &b, &c, true);
    for i in 1..11 {
        m.tri(MOULD, cap, c[0], c[i], c[i + 1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::v3;
    use crate::model::{CoachGeometry, Model};
    use crate::train::express::{Car, Circuits, ktx_cab, rig::Motion};
    use crate::train::intercity::minus;

    #[test]
    fn blind_supports_clear_the_glass_and_keypad_trim_clears_the_keys() {
        use crate::train::express::ktx::{BELT, FULL, HALF, TOP, curve};
        let m = CoachMesh::new(false, false, false);
        blinds(&m);
        let mut attached = [false; 4];
        for v in &m.take().body.vertices {
            let [x, y, z] = v.position.map(f64::from);
            let d = z - TIP;
            let n = curve(&FULL, d);
            let top = curve(&TOP, d);
            let width = curve(&HALF, d);
            let skin = |inset: f64| BELT + (top - BELT - inset) * (1. - (x.abs() / (width - inset)).powf(n)).powf(1. / n);
            assert!(y > CAB.eyes[0][1] + 0.07 && y < skin(0.) - 0.02);
            let middle = x.abs() < 0.033;
            let touch = if middle { top - 0.062 } else { skin(0.045) };
            attached[2 * usize::from(x > 0.) + usize::from(middle)] |= y >= touch;
        }
        assert!(attached.into_iter().all(|yes| yes));

        let m = CoachMesh::new(false, false, false);
        keypad(&m);
        for v in &m.take().body.vertices {
            let [x, y, z] = v.position.map(f64::from);
            let u = (TIP + 3.87 + (x - 0.42) * 0.23 / 0.56 + 0.185 - z) / 0.17;
            assert!((0.53..0.79).contains(&x) && (0.0..1.0).contains(&u));
            assert!(!(0.545..=0.775).contains(&x) || !(0.075..=0.913).contains(&u));
            assert!(y < CAB.screens[2].corners[3][1]);
        }
    }

    fn body(part: Part) -> CoachGeometry {
        let mesh = CoachMesh::new(false, false, false);
        draw(&mesh, IntercityKind::Ktx, part);
        mesh.take().body
    }

    // 화면 모서리와 눈으로 만든 네 평면 중 하나의 바깥에 삼각형 전체가 있어야 한다.
    fn clear_screens(mesh: &CoachGeometry, pose: Matrix4) {
        let eye = CAB.eyes[0];
        let ray = |i: u32| {
            let [x, y, z] = mesh.vertices[i as usize].position.map(f64::from);
            let p = *v3(x, y, z).apply_matrix4(pose);
            minus([p.x, p.y, p.z], eye)
        };
        for screen in CAB.screens {
            let corners = screen.corners.map(|p| minus(p, eye));
            let planes = [0, 1, 2, 3].map(|k| normalize(cross(corners[(k + 1) % 4], corners[k])));
            for t in mesh.indices.chunks_exact(3) {
                let points = [t[0], t[1], t[2]].map(ray);
                let clear = planes.iter().any(|[a, b, c]| points.iter().all(|[x, y, z]| a * x + b * y + c * z > 0.0005));
                assert!(clear, "{} {points:?}", screen.name);
            }
        }
    }

    #[test]
    fn trims_clear_the_instruments_and_follow_both_slots() {
        let mut controls = Vec::new();
        ktx_cab::install(&mut Model::default(), &mut Car::default(), 0, 0, Circuits::RUNNING, &mut controls);
        let hinge = |key: &str| *controls.iter().find(|c| c.1 == key).unwrap();
        let fixed = body(Part::Fixed);
        clear_screens(&fixed, Matrix4::new());
        for key in ["pressure_main", "pressure_pipe", "pressure_brake"] {
            let matrix = hinge(key).3.elements;
            // 축은 패널에서 12.5 mm, 기존 계기 바탕은 8 mm 튀어나온다.
            let centre = [matrix[12], matrix[13] - 0.00225, matrix[14] - 0.0045];
            let mut rim = 0;
            for v in &fixed.vertices {
                let [x, y, z] = minus(v.position.map(f64::from), centre);
                let d = (x * x + y * y + z * z).sqrt();
                if d < 0.045 {
                    assert!(d > 0.0389 && d < 0.0434, "{key} {d}");
                    rim += 1;
                }
            }
            assert!(rim >= 28);
        }

        assert!(matches!(hinge("brake_aux").4, Motion::Turn([0., 1., 0.], _)));
        for (key, pivot, part, travel) in [("brake", BRAKE, Part::Brake, 0.057), ("throttle", POWER, Part::Throttle, 0.067)] {
            let (_, _, _, home, motion) = hinge(key);
            assert!(matches!(motion, Motion::Turn([1., 0., 0.], _)));
            for i in 0..3 {
                assert!((pivot[i] - home.elements[12 + i]).abs() < 1e-6);
            }
            let grip = body(part);
            for j in 0..=20 {
                let pose = motion.at(home, f64::from(j) / 20.);
                clear_screens(&grip, pose);
                for v in &grip.vertices {
                    let [x, y, z] = v.position.map(f64::from);
                    let p = *v3(x, y, z).apply_matrix4(pose);
                    let [dx, dy, dz] = minus([p.x, p.y, p.z], pivot);
                    assert!(dy > 0.0007 && dz.abs() < travel);
                    assert!(dy > 0.003 || dx.abs() < 0.010);
                    // 보조 제동과 역전기가 차지하는 범위 밖이다.
                    assert!(if part == Part::Brake { p.x > -0.744 } else { p.z < TIP + 4.24 });
                }
            }
        }
    }
}
