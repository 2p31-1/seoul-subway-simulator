//! 368000호대 운전대. 2012년 12월 15일 경춘선 보도의 1분 27~29초에
//! 측창 고무, 꺾인 판, 측면 단추 넷, 탁상 원형부 다섯과 굽은 마이크가 보인다.
//! 차호와 손잡이 단면은 판독하기 어렵다. 이음의 치수와 재질은 기존 모형에 맞춘 추정이다.
use super::*;
use crate::train::geometry::rounded;

const SEAL: Finish = Finish::new([0.81, 0.015, 0., 0.]);
const COAT: Finish = Finish::new([0.49, 0.24, 0., 0.]);
const METAL: Finish = Finish::new([0.36, 0.67, 0., 0.]);
const INK: f64 = rgb(0x1e252b);
const GREY: f64 = rgb(0x485059);
const SATIN: f64 = rgb(0x92999d);
const SHAFT_Z: f64 = -8.495;
const GRIP: f64 = 0.090;

// shell::quarter의 사각 내장판에서 윗변이 짧은 측창으로 넘어가는 빗면에
// 고무 턱을 물린다. 양쪽 끝을 내장판 안으로 넣고 유리 앞은 비운다.
fn gasket(m: &CoachMesh, side: f64) {
    let outer = rounded(0., 2.549, 0.619, 0.691, 0.002, 5.);
    let inner = rounded(0., 2.549, 0.525, 0.597, 0.060, 5.);
    let band = |t: f64, rise: f64| {
        outer
            .iter()
            .zip(&inner)
            .map(|(&[u, y], &[v, h])| {
                let z = side * v;
                let taper = 0.121 * ((h - 2.549) / 0.688 + 0.5) * (0.5 - z / 0.616);
                [side * (1.489 + t * 0.039 - rise), y + (h - y) * t, -7.322 + side * u * (1. - t) + (z + taper) * t]
            })
            .collect::<Vec<V>>()
    };
    let rings = [band(0.49, -0.001), band(0.58, 0.004), band(0.86, 0.004), band(0.95, -0.001)];
    for pair in rings.windows(2) {
        m.loft(SEAL, INK, &pair[0], &pair[1], true);
    }
}

// 기존 단추 몸통과 같은 방향·분할 수로 얇은 고정환을 감싼다.
// 단추의 발광면과 그 색은 desk::keys, desk::side에만 있다.
fn bezel(m: &CoachMesh, [a, b, c]: [V; 3], [lo, lip, hi]: [f64; 3], sides: f64) {
    m.rod(METAL, GREY, a, b, lo, sides, lip, false);
    m.rod(METAL, SATIN, b, c, lip, sides, hi, false);
}

fn side_panel(m: &CoachMesh) {
    // 한쪽만 보이는 영상이므로 기존 오른쪽 판의 가장자리만 접는다.
    for side in SIDES {
        let section = |z| {
            let at = |x, y| [x, 2.052 + side * y, z];
            [at(1.436, 0.038), at(1.400, 0.041), at(1.400, 0.045), at(1.436, 0.043)]
        };
        let (front, back) = (section(-7.591), section(-7.109));
        let (a, b) = if side > 0. { (back, front) } else { (front, back) };
        m.loft(COAT, INK, &a, &b, true);
        m.quad(COAT, INK, a[3], a[2], a[1], a[0], None, None, None);
        m.quad(COAT, INK, b[0], b[1], b[2], b[3], None, None, None);
    }
    for i in 0..4 {
        let z = -7.54 + 0.09 * i as f64;
        bezel(m, [1.422, 1.417, 1.412].map(|x| [x, 2.052, z]), [0.029, 0.033, 0.029], 9.);
    }
}

fn desk(m: &CoachMesh) {
    for i in 0..5 {
        let x = 0.34 + 0.114 * i as f64;
        bezel(m, [2.030, 2.034, 2.039].map(|y| [x, y, -8.466]), [0.033, 0.037, 0.032], 10.);
    }
    // 키 두 줄을 둘러싼 턱은 경사판을 따라간다.
    let face = |h| move |x: f64, t: f64| [x, 2.047 + 0.224 * t + h, -8.565 - t];
    let (root, edge) = (face(-0.001), face(0.0035));
    m.ring_with(COAT, GREY, &root, 0.484, 0.071, 0.344, 0.134, 0.012, 0.003, &edge, 0.009, 3.);
    m.ring_with(COAT, INK, &edge, 0.484, 0.071, 0.338, 0.128, 0.009, 0.004, &root, 0.005, 3.);

    // 기존 마이크의 밑동과 곡관이 강관을 만나는 자리.
    let foot = |t| [0.923 - 0.005 * t, 2.056 + 0.043 * t, -8.475 + 0.005 * t];
    m.rod(SEAL, INK, foot(-0.09), foot(0.10), 0.018, 8., 0.014, false);
    m.rod(SEAL, GREY, foot(0.10), foot(0.47), 0.014, 8., 0.006, false);
    let stem = |t| [0.896 - 0.064 * t, 2.143 + 0.087 * t, -8.456 + 0.039 * t];
    for t in [0.12, 0.20, 0.28] {
        bezel(m, [t, t + 0.024, t + 0.05].map(stem), [0.008, 0.011, 0.008], 7.);
    }
}

fn base(m: &CoachMesh, x: f64) {
    // 받침의 아랫단. 슬롯과 단수 눈금이 있는 윗면에는 네 모서리의 나사만 보인다.
    let at = |y| move |u, v: f64| [x + u, y, SHAFT_Z - v];
    let (foot, lip, top) = (at(2.027), at(2.037), at(2.040));
    m.ring_with(COAT, INK, &foot, 0., 0., 0.200, 0.237, 0.0335, 0.004, &lip, 0.0295, 2.);
    m.ring_with(METAL, GREY, &lip, 0., 0., 0.192, 0.229, 0.0295, 0.005, &top, 0.0245, 2.);
    for u in SIDES {
        for v in SIDES {
            let screw = |y| at(y)(u * 0.055, v * 0.078);
            m.rod(METAL, SATIN, screw(2.080), screw(2.083), 0.0055, 6., 0.0045, true);
        }
    }
}

// 두 손잡이 모두 제어 마디의 +Y가 중립 막대, X가 회전축이다.
// 기존 적갈색·먹색 손잡이와 고무 부츠를 잇는 목, 양 끝 이음과 마개만 보탠다.
fn grip(m: &CoachMesh) {
    let neck = |y| [0., y, 0.];
    m.rod(SEAL, GREY, neck(0.046), neck(0.050), 0.016, 8., 0.018, false);
    m.rod(METAL, SATIN, neck(0.050), neck(0.055), 0.018, 8., 0.015, false);
    m.rod(COAT, INK, neck(0.055), neck(0.070), 0.015, 8., 0.019, false);
    for side in SIDES {
        let end = |r| [r * side, GRIP, 0.];
        bezel(m, [0.053, 0.056, 0.058].map(end), [0.027, 0.0305, 0.027], 12.);
        m.rod(COAT, INK, end(0.065), end(0.068), 0.012, 10., 0.0095, true);
    }
}

pub(super) fn draw(m: &CoachMesh, _kind: IntercityKind, part: Part) {
    match part {
        Part::Fixed => {
            for side in SIDES {
                gasket(m, side);
                base(m, -0.56 + side * 0.312);
            }
            side_panel(m);
            desk(m);
            // 분리 머리받침과 은색 지주 두 개는 기존 seat 마디에서 의자와 함께 움직인다.
        }
        Part::Brake | Part::Throttle => grip(m),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_fit_the_sill_and_leave_the_desktop_keys_clear() {
        let m = CoachMesh::new(false, false, false);
        for side in SIDES {
            gasket(&m, side);
            let seal = m.take().body;
            assert_eq!(seal.indices.len() / 3, 144);
            for vertex in seal.vertices {
                let [x, y, z] = vertex.position.map(f64::from);
                // 안쪽 테와 유리 사이. 앞쪽 모서리는 위로 갈수록 뒤로 물린다.
                assert!((1.489..1.528).contains(&(side * x)));
                assert!((2.204..2.895).contains(&y) && (-7.632..-7.012).contains(&z));
            }
        }
        side_panel(&m);
        for vertex in m.take().body.vertices {
            let [x, y, z] = vertex.position.map(f64::from);
            assert!(x > 1.39 && x < 1.446 && (-7.60..-7.10).contains(&z));
            assert!(y > 1.999 + 0.007 && y < 2.128 - 0.023 - 0.007);
        }
        desk(&m);
        let cab = crate::train::express::rig(IntercityKind::Cheongchun).unwrap().cab.unwrap();
        let (sn, cs) = (-0.35_f64).sin_cos();
        let right = 0.976 + 0.160 * cs + 0.005 * sn;
        let face = -8.675 - 0.160 * sn + 0.005 * cs;
        for vertex in m.take().body.vertices {
            let [x, y, z] = vertex.position.map(f64::from);
            if x > 0.84 {
                // 비상 단추를 비우고 두 눈 위치에서 단말 화면 오른쪽에 남는다.
                assert!((x - 1.036).hypot(z + 8.535) > 0.081 && z > -8.52);
                for [eye, _, from] in cab.eyes {
                    assert!(y < 2.09 || (x - eye) / (from - z) > (right - eye) / (from - face) + 0.02);
                }
            } else {
                assert!(x > 0.261 + 0.035 && y < 2.213 - 0.113 - 0.01);
                assert!(z > -8.72 && z < -8.42);
            }
        }
        draw(&m, IntercityKind::Cheongchun, Part::Fixed);
        assert_eq!(m.take().body.indices.len() / 3, 1124);
    }

    #[test]
    fn collars_move_with_their_grips_below_the_screens() {
        let kind = IntercityKind::Cheongchun;
        let cab = crate::train::express::rig(kind).unwrap().cab.unwrap();
        let m = CoachMesh::new(false, false, false);
        for (part, x, travel) in [(Part::Brake, -0.872, 0.626_f64), (Part::Throttle, -0.248, -0.626)] {
            draw(&m, kind, part);
            let moving = m.take().body;
            assert_eq!(moving.indices.len() / 3, 224);
            for step in 0..=64 {
                let (sn, cs) = (travel * step as f64 / 64.).sin_cos();
                for vertex in &moving.vertices {
                    let [u, v, w] = vertex.position.map(f64::from);
                    let y = 2.089 + v * cs - w * sn;
                    let z = SHAFT_Z + v * sn + w * cs;
                    // 좌측 송수화기와 우측 역전기 사이. 하단 눈금과 제어기 받침을 넘는다.
                    assert!(u.abs() < 0.069 && x + u > -1.051 && x + u < -0.111);
                    assert!(y > 2.087 + 0.020 && (z - SHAFT_Z).abs() < 0.087);
                    for [_, eye, from] in cab.eyes {
                        for screen in cab.screens {
                            let [_, bottom, face] = screen.corners[3];
                            let sight = eye + (bottom - eye) * (from - z) / (from - face);
                            assert!(y + 0.006 < sight);
                        }
                    }
                }
            }
        }
    }
}
