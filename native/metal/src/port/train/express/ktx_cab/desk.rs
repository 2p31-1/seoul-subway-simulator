//! 원형 KTX의 왼쪽 압력계와 두 제동 기구, 오른쪽 손잡이와 계기.
//! 사진과 도식으로는 밸브별 기능과 눈금 단위, 레버 각도를 확정할 수 없다.
//! 아래 입력과 0~1의 지침 범위는 모형용이며, 중앙 속도계는 기존 가로 화면을 쓴다.
use super::super::{BODY, Draw, Euler, Matrix4, Shape, posed, rig::Motion, v3};
use super::*;
use crate::train::intercity::{cross, normalize};
use std::sync::Arc;

const DIM: Finish = finish(0.6, 0.02, 0.17, 24.);
const DARK: f64 = rgb(0x303335);
const VALVE: UV = [-0.84, 4.24];
const CAP: f64 = 0.019;

pub(super) const DIALS: [(&str, usize, UV, f64); 4] = [
    ("pressure_main", 0, [0., 0.046], 0.038),
    ("pressure_pipe", 0, [-0.066, -0.042], 0.038),
    ("pressure_brake", 0, [0.066, -0.042], 0.038),
    ("current", 3, [0.102, 0.036], 0.044),
];

pub(super) fn panel(k: usize, x: f64, y: f64, out: f64) -> V {
    let ([a, p], [b, q]) = (FACETS[k], FACETS[k + 1]);
    facet(k, 0.5 + x / js::hypot(&[b - a, q - p]), 0.5 + y / js::hypot(&[HIGH - LOW, LEAN]), out)
}

// 판은 평행사변형이므로 두 변을 그대로 쓰면 원판이 찌그러지고 지침의 길이도 달라진다.
// 수평 모서리와 법선으로 직교축을 만들어 눈금과 지침에 함께 쓴다.
fn axes(k: usize) -> [V; 3] {
    let ([a, p], [b, q]) = (FACETS[k], FACETS[k + 1]);
    let right = normalize([b - a, 0., q - p]);
    let normal = normalize(cross(right, [0., HIGH - LOW, -LEAN]));
    [right, cross(normal, right), normal]
}

pub(super) fn round(k: usize, [x, y]: UV, u: f64, v: f64, out: f64) -> V {
    let [right, up, _] = axes(k);
    let base = panel(k, x, y, out);
    [0, 1, 2].map(|i| base[i] + right[i] * u + up[i] * v)
}

pub(super) fn angle(value: f64) -> f64 {
    js::PI * (1.25 - 1.5 * value)
}

fn dial_home(k: usize, [x, y]: UV) -> Matrix4 {
    let [u, v, n] = axes(k);
    let [a, b, c] = panel(k, x, y, 0.0125);
    Matrix4 {
        elements: [u[0], u[1], u[2], 0., v[0], v[1], v[2], 0., n[0], n[1], n[2], 0., a, b, c, 1.],
    }
}

pub(super) fn rim(x: f64) -> f64 {
    4.10 + 0.42 * js::pow(clamp(((x - SEAT).abs() - 0.36) / 0.26, 0., 1.), 0.6)
}

pub(super) fn far(x: f64) -> f64 {
    let k = (0..5).find(|k| x <= FACETS[k + 1][0]).unwrap_or(4);
    mix(
        FACETS[k][1],
        FACETS[k + 1][1],
        clamp((x - FACETS[k][0]) / (FACETS[k + 1][0] - FACETS[k][0]), 0., 1.),
    )
}

pub(super) fn position(x: f64, d: f64) -> V {
    [x, 2.760 + (LOW - 2.755) * clamp((rim(x) - d) / (rim(x) - far(x)), 0., 1.), TIP + d]
}

pub(super) fn rack(x: f64, v: f64, up: f64) -> V {
    [SEAT + x, 2.775 + 0.043 * v + up, TIP + 4.085 - 0.161 * v]
}

struct Lever {
    key: &'static str,
    at: UV,
    depth: f64,
    height: f64,
    grip: f64,
    color: f64,
    rest: f64,
    sweep: f64,
}

// 원형계 하단과 컴퓨터 아랫줄의 시야를 비우도록 손잡이 높이와 축을 정했다.
const LEVERS: [Lever; 3] = [
    Lever {
        key: "throttle",
        at: [0.30, 4.163],
        depth: 0.17,
        height: 0.082,
        grip: 0.024,
        color: rgb(0x191c20),
        rest: 0.21,
        sweep: -0.49,
    },
    Lever {
        key: "reverser",
        at: [0.30, 4.327],
        depth: 0.104,
        height: 0.044,
        grip: 0.014,
        color: rgb(0x8d8f90),
        rest: 0.,
        sweep: -0.27,
    },
    Lever {
        key: "brake",
        at: [-0.712, 4.203],
        depth: 0.15,
        height: 0.058,
        grip: 0.020,
        color: rgb(0x7d2620),
        rest: -0.22,
        sweep: 0.50,
    },
];

pub(super) fn bases(m: &CoachMesh) {
    for lever in LEVERS {
        let [x, y, z] = position(lever.at[0], lever.at[1]);
        m.housing(DIM, DARK, [x, y + CAP - 0.016, z], [0.080, 0.032, lever.depth], 0.017, 'y', 3.);
        let length = lever.depth * 0.5 - 0.018;
        let top = |u: f64, v: f64| [x + u, y + CAP + 0.0007, z - v];
        m.sheet(DIM, rgb(0x0d1012), &top, -0.011, -length, 0.011, length, None);
        let count = if lever.key == "reverser" { 2 } else { 6 };
        for i in 0..=count {
            let d = length * (2. * f64::from(i) / f64::from(count) - 1.);
            m.sheet(
                indoor(0.27),
                rgb(0xc5c8c7),
                &top,
                0.016,
                d - 0.001,
                if i % 2 == 0 { 0.027 } else { 0.023 },
                d + 0.001,
                None,
            );
        }
    }
    let [x, y, z] = position(VALVE[0], VALVE[1]);
    m.rod(DIM, DARK, [x, y - 0.012, z], [x, y + 0.030, z], 0.045, 16., 0.040, true);
    m.rod(STEEL, rgb(0xb5b7b8), [x, y + 0.030, z], [x, y + 0.055, z], 0.014, 10., 0.014, true);
}

// 좁은 목과 턱, 손에 닿는 넓은 몸통, 끝이 살짝 좁아진 덮개가 한 덩어리로 움직인다.
fn handle(m: &CoachMesh, l: &Lever) {
    let (h, r) = (l.height, l.grip);
    let at = |d: f64| [0., h + r * d, 0.];
    m.rod(STEEL, rgb(0xb5b7b8), [0., -0.004, 0.], at(-0.65), 0.008, 8., 0.007, true);
    m.rod(DIM, DARK, at(-0.80), at(-0.54), 0.010, 10., 0.013, true);
    m.rod(DIM, l.color, at(-0.56), at(-0.27), 0.011, 12., r, false);
    m.rod(DIM, l.color, at(-0.27), at(0.52), r, 12., r * 0.93, false);
    m.rod(DIM, l.color, at(0.52), at(0.81), r * 0.93, 12., r * 0.66, true);
}

pub(super) fn install(model: &mut Model, car: &mut Car, index: usize, node: usize, lights: Circuits, controls: &mut Vec<Control>) {
    debug_assert!(index == 0 || index == 19);
    let mesh = || CoachMesh::new(false, false, false);
    let mut mount = |key: &'static str, m: CoachMesh, home: Matrix4, motion: Motion| {
        let hinge = model.node(node, home);
        let body = lights.wire(&Arc::new(m.take().body), true);
        let mut draw = Draw::new(Shape::Coach(body), BODY[car.turned as usize]);
        (draw.node, draw.visible, draw.receive_shadow, draw.cast_shadow) = (hinge, false, true, true);
        car.near.push(model.push(draw));
        controls.push((index, key, hinge, home, motion));
    };
    for lever in LEVERS {
        let m = mesh();
        handle(&m, &lever);
        let [x, y, z] = position(lever.at[0], lever.at[1]);
        let home = posed(v3(x, y + CAP, z), Euler::new(lever.rest, 0., 0.));
        mount(lever.key, m, home, Motion::Turn([1., 0., 0.], lever.sweep));
    }
    // 좌측 두 번째 기구는 원통 위에 있어 가로로 돈다.
    let m = mesh();
    let [x, y, z] = position(VALVE[0], VALVE[1]);
    let home = posed(v3(x, y + 0.055, z), Euler::new(0., 0., 0.));
    m.rod(DIM, DARK, [-0.009, 0., -0.008], [0.056, 0.009, 0.050], 0.011, 10., 0.014, true);
    m.rod(DIM, rgb(0x171b1c), [0.043, 0.007, 0.038], [0.062, 0.010, 0.055], 0.016, 10., 0.016, true);
    mount("brake_aux", m, home, Motion::Turn([0., 1., 0.], -0.76));
    for (name, k, centre, r) in DIALS {
        let m = mesh();
        let (s, c) = angle(0.).sin_cos();
        let p = |d: f64, w: f64| [d * r * c - w * s, d * r * s + w * c, 0.];
        m.quad(
            indoor(0.9),
            rgb(0xd8862c),
            p(-0.18, -0.0015),
            p(0.74, -0.0008),
            p(0.74, 0.0008),
            p(-0.18, 0.0015),
            None,
            None,
            None,
        );
        mount(name, m, dial_home(k, centre), Motion::Turn([0., 0., 1.], angle(1.) - angle(0.)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::train::intercity::minus;

    fn fixture(lights: Circuits) -> (Model, Vec<Control>) {
        let mut model = Model::default();
        let mut car = Car::default();
        let mut controls = Vec::new();
        install(&mut model, &mut car, 0, 0, lights, &mut controls);
        assert_eq!((controls.len(), car.near.len()), (8, 8));
        assert!(car.middle.is_empty() && car.joints.is_empty());
        (model, controls)
    }

    fn point(m: Matrix4, [x, y, z]: V) -> V {
        let p = *v3(x, y, z).apply_matrix4(m);
        [p.x, p.y, p.z]
    }

    #[test]
    fn four_pointers_reach_their_ticks_on_the_tilted_panel() {
        let (model, controls) = fixture(Circuits::RUNNING);
        for (key, k, at, r) in DIALS {
            let &(_, _, node, home, motion) = controls.iter().find(|c| c.1 == key).unwrap();
            let draw = model.draws.iter().find(|d| d.node == node).unwrap();
            let Shape::Coach(g) = &draw.shape else { panic!() };
            let tip = along(g.vertices[1].position.map(f64::from), g.vertices[2].position.map(f64::from), 0.5);
            for i in 0..=20 {
                let value = f64::from(i) / 20.;
                let (s, c) = angle(value).sin_cos();
                let goal = round(k, at, r * 0.74 * c, r * 0.74 * s, 0.0125);
                let actual = point(motion.at(home, value), tip);
                assert!(js::hypot(&minus(actual, goal)) < 1e-6, "{key} {i} {actual:?}");
            }
        }
    }

    #[test]
    fn desk_and_cab_circuits_remain_independent() {
        for (desk, cab) in [(true, false), (false, true), (true, true), (false, false)] {
            let (model, controls) = fixture(Circuits {
                desk,
                cab,
                ..Circuits::RUNNING
            });
            for (_, key, node, home, _) in controls {
                assert_eq!(model.nodes[node].local.elements, home.elements);
                let draw = model.draws.iter().find(|d| d.node == node).unwrap();
                let Shape::Coach(g) = &draw.shape else { panic!() };
                let dial = DIALS.iter().any(|d| d.0 == key);
                let tag = if dial { 1 } else { 24 };
                assert!(g.vertices.iter().any(|v| v.finish[3] == tag));
                assert_eq!(g.vertices.iter().any(|v| v.finish[2] > 0), if dial { desk } else { cab }, "{key}");
            }
        }
    }

    #[test]
    fn documents_and_handles_leave_the_instruments_visible() {
        let back = rack(0., 1., 0.015);
        let [_, _, br, bl] = CAB.screens[1].corners;
        for [_, y, z] in [bl, br] {
            let sight = mix(EYE[1], y, (back[2] - EYE[2]) / (z - EYE[2]));
            assert!(sight - back[1] > 0.015);
        }
        // 눈에서 1 m 앞 평면으로 투영한다. 네 원판의 둘레와 세 화면의 아랫변을
        // 각 레버의 투영 사각형과 비교한다. 몸체 전체의 차량 좌표 외접 상자도 분리한다.
        let view = |[x, y, z]: V| [(x - EYE[0]) / (EYE[2] - z), (y - EYE[1]) / (EYE[2] - z)];
        let mut targets = Vec::new();
        for i in 0..=64 {
            let t = f64::from(i) / 64.;
            let (s, c) = (t * TAU).sin_cos();
            for (_, k, at, r) in DIALS {
                targets.push(view(round(k, at, r * c, r * s, 0.0115)));
            }
            for screen in CAB.screens {
                targets.push(view(along(screen.corners[2], screen.corners[3], t)));
            }
        }
        let (model, controls) = fixture(Circuits::RUNNING);
        for (_, key, node, home, motion) in controls {
            if DIALS.iter().any(|d| d.0 == key) {
                continue;
            }
            let draw = model.draws.iter().find(|d| d.node == node).unwrap();
            let Shape::Coach(g) = &draw.shape else { panic!() };
            for i in 0..=20 {
                let t = f64::from(i) / 20.;
                let pose = motion.at(home, if key == "reverser" { 2. * t - 1. } else { t });
                let (mut left, mut right, mut top) = (f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
                for v in &g.vertices {
                    let p = point(pose, v.position.map(f64::from));
                    let [u, v] = view(p);
                    left = left.min(u);
                    right = right.max(u);
                    top = top.max(v);
                    let [x, _, z] = p;
                    let d = z - TIP;
                    assert!(d > far(x) && d < rim(x));
                    let clear = match key {
                        "brake_aux" => x < -0.756 && d < 4.39,
                        "brake" => x > -0.744 && x < -0.45,
                        "throttle" => x > 0.25 && x < 0.39 && d < 4.24,
                        "reverser" => x > 0.25 && x < 0.39 && d > 4.27,
                        _ => false,
                    };
                    assert!(clear, "{key} {i} {p:?}");
                }
                for &[x, y] in &targets {
                    assert!(x < left - 0.008 || x > right + 0.008 || y > top + 0.008, "{key} {i} {x} {y}");
                }
            }
        }
    }
}
