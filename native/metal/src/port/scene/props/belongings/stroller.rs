//! 접은 휴대형 유모차. 앞면으로 접어 내린 발받침, 뒤쪽으로 말려 올라간 작은 바퀴,
//! 한 쌍의 큰 바퀴와 바닥에 닿는 받침을 기준으로 조립한다. 펼친 상태는 포함하지 않는다.
use super::{Layers, Mesh, Point, X, Y, Z, js, rounded};

const AXLE: f64 = 0.079;
const GRIP: f64 = 0.522;

// X축을 따라 배치한다. 큰 바퀴에는 안쪽까지 돌아 들어가는 타이어와 다섯 살을 둔다.
fn wheel(frame: &mut Mesh, caps: &mut Mesh, [x, y, z]: Point, large: bool, near: bool) {
    let (r, w) = if large { (AXLE, 0.018) } else { (0.055, 0.014) };
    let profile: &[[f64; 2]] = if !near {
        &[[-1., 1.], [1., 1.]]
    } else if large {
        &[[-0.84, 0.72], [-1., 1.], [1., 1.], [0.84, 0.72], [-0.84, 0.72]]
    } else {
        &[[-0.82, 0.92], [0., 1.], [0.82, 0.92]]
    };
    let n = if !near {
        4
    } else if large {
        12
    } else {
        8
    };
    frame.loft(profile.len(), n, [!near || !large; 2], |row, _, t| {
        let [dx, rho] = profile[row];
        [x + w * dx, y + r * rho * js::cos(t), z + r * rho * js::sin(t)]
    });
    if near {
        if large {
            for i in 0..5 {
                let a = i as f64 * std::f64::consts::TAU / 5.;
                frame.rod(
                    &[[x, y, z], [x, y + 0.062 * js::cos(a), z + 0.062 * js::sin(a)]],
                    X,
                    0.0085,
                    3,
                    false,
                );
            }
        }
        let cap = if large { 0.017 } else { 0.029 };
        caps.rod(&[[x - w - 0.004, y, z], [x + w + 0.004, y, z]], Y, cap, 6, true);
    }
}

pub(super) fn folded(near: bool) -> Layers {
    let [mut cloth, mut frame, mut caps] = Layers::default();
    // 등받이의 패드와 위쪽 차양이 정면에서 살짝 기운다.
    let cushion: &[[f64; 4]] = if near {
        &[
            [0.109, 0.120, -0.006, 0.051],
            [0.178, 0.154, -0.011, 0.068],
            [0.312, 0.163, -0.014, 0.074],
            [0.387, 0.158, -0.019, 0.061],
            [0.429, 0.163, -0.019, 0.069],
            [0.589, 0.145, -0.042, 0.034],
            [0.620, 0.112, -0.046, 0.025],
        ]
    } else {
        &[
            [0.034, 0.126, 0.061, 0.093],
            [0.254, 0.161, 0.017, 0.151],
            [0.402, 0.164, -0.016, 0.074],
            [0.614, 0.115, -0.037, 0.040],
        ]
    };
    cloth.loft(cushion.len(), if near { 12 } else { 6 }, [true; 2], |r, _, a| {
        let [y, w, z, d] = cushion[r];
        let x = rounded(js::sin(a));
        let dent = if near && (r == 3 || r == 4) {
            0.012 * js::sin(4. * a + 1.3 * r as f64)
        } else {
            0.
        };
        [w * x, y - 0.016 * (1. - x * x), z + d * rounded(js::cos(a)) + dent]
    });
    if near {
        // 발받침을 접어 올리면 겉감이 두 줄로 잡히고 가운데는 처진다.
        let front = [
            [0.040, 0.127, 0.099, 0.029],
            [0.091, 0.151, 0.098, 0.054],
            [0.223, 0.154, 0.105, 0.053],
            [0.262, 0.146, 0.097, 0.046],
            [0.332, 0.119, 0.084, 0.046],
        ];
        let apron = |r: usize, a: f64| {
            let [y, w, z, d] = front[r];
            let u = rounded(js::sin(a));
            let fold = [0.002, 0.006, 0.011, 0.009, 0.004][r] * js::sin(6. * a + 0.8 * r as f64);
            [w * u, y - 0.019 * (1. - u * u), z + d * rounded(js::cos(a)) + fold]
        };
        cloth.loft(front.len(), 12, [true; 2], |r, _, a| apron(r, a));
        let welt = [
            (0, -3),
            (2, -3),
            (3, -3),
            (4, -2),
            (4, -1),
            (4, 0),
            (4, 1),
            (4, 2),
            (3, 3),
            (2, 3),
            (0, 3),
        ]
        .map(|(r, k)| apron(r, js::PI * k as f64 / 6.));
        frame.rod(&welt, Z, 0.004, 3, false);
    }

    frame.rod(&[[-0.196, AXLE, 0.], [0.196, AXLE, 0.]], Y, 0.014, if near { 6 } else { 3 }, false);
    for s in [-1., 1.] {
        wheel(&mut frame, &mut caps, [s * 0.195, AXLE, 0.], true, near);
        wheel(&mut frame, &mut caps, [s * 0.101, 0.202, -0.124], false, near);

        let pivot = [s * 0.174, 0.448, -0.051];
        if near {
            frame.rod(&[[s * 0.172, AXLE, 0.], [s * 0.175, 0.302, 0.013], pivot], X, 0.015, 5, false);
            frame.rod(&[[s * 0.145, AXLE, 0.], [s * 0.165, 0.156, -0.112], pivot], X, 0.014, 5, false);
            caps.rod(&[[s * 0.160, 0.448, -0.051], [s * 0.195, 0.448, -0.051]], Y, 0.027, 7, true);
            frame.rod(
                &[
                    [s * 0.172, 0.448, -0.051],
                    [s * 0.148, 0.361, -0.113],
                    [s * 0.126, 0.243, -0.149],
                    [s * 0.116, 0.202, -0.124],
                ],
                X,
                0.013,
                5,
                false,
            );
            // 양쪽 굽힘 사이에 수평 접선으로 된 단면을 둔다. 이 단면의 아래 꼭짓점이 바닥에 닿는다.
            frame.rod(
                &[
                    [s * 0.170, AXLE, 0.],
                    [s * 0.143, 0.012, 0.097],
                    [s * 0.134, 0.012, 0.1135],
                    [s * 0.125, 0.012, 0.130],
                    [s * 0.116, 0.048, 0.126],
                ],
                Y,
                0.012,
                4,
                false,
            );
        } else {
            frame.rod(&[[s * 0.175, AXLE, 0.], pivot], X, 0.017, 3, false);
        }
    }
    // 두 개의 U자 손잡이. 위쪽 가로대 중앙이 운반할 때 잡는 곳이다.
    let handle: &[Point] = if near {
        &[
            [-0.174, 0.448, -0.051],
            [-0.147, 0.457, 0.044],
            [-0.119, GRIP, 0.079],
            [0.119, GRIP, 0.079],
            [0.147, 0.457, 0.044],
            [0.174, 0.448, -0.051],
        ]
    } else {
        &[
            [-0.174, 0.448, -0.051],
            [-0.135, GRIP, 0.079],
            [0.135, GRIP, 0.079],
            [0.174, 0.448, -0.051],
        ]
    };
    frame.rod(handle, Z, 0.017, if near { 6 } else { 3 }, false);
    if near {
        frame.rod(
            &[
                [-0.161, 0.174, 0.026],
                [-0.160, 0.326, 0.099],
                [-0.124, 0.372, 0.101],
                [0.124, 0.372, 0.101],
                [0.160, 0.326, 0.099],
                [0.161, 0.174, 0.026],
            ],
            Z,
            0.013,
            5,
            false,
        );
        caps.rod(&[[-0.047, 0.372, 0.101], [0.047, 0.372, 0.101]], Z, 0.016, 5, true);
    }
    [cloth, frame, caps]
}
