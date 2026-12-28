//! 8200호대. 기존 두 축에는 손잡이 이음만 얹는다. 짧은 주름관 레버와
//! 둥근 손잡이는 각각 별도 마디다. 뒤 운전실 고정부는 조립할 때만 돌린다.
use super::*;

const RUBBER: Finish = Finish::new([0.72, 0.02, 0., 0.]);
const SATIN: Finish = Finish::new([0.39, 0.54, 0., 0.]);
const DARK: Finish = Finish::new([0.43, 0.09, 0., 0.]);

const THROTTLE: f64 = -1.165;
const BRAKE: f64 = -0.438;

pub(super) fn draw(m: &CoachMesh, _kind: IntercityKind, part: Part) {
    match part {
        Part::Fixed => {
            guides(m);
            shades(m);
        }
        Part::Throttle => neck(m, 0.117),
        Part::Brake => neck(m, 0.111),
    }
}

// 2011년 공개된 8200호대 조작대 근접 사진의 금속 슬롯.
// 왼쪽 눈금과 오른쪽 은색 가이드는 기존 부품이다. 체결부 수와 마모 색은 추정.
fn guides(m: &CoachMesh) {
    for x in [THROTTLE, BRAKE, -0.319, -1.031] {
        // 받침의 깎인 모서리를 피해 검은 홈의 양 끝 위에 수평 덧쇠를 얹는다.
        for z in [-8.183, -8.059] {
            m.box_(SATIN, rgb(0x909695), [x, 2.5415, z], [0.055, 0.003, 0.007]);
            for side in SIDES {
                let a = x + side * 0.021;
                m.rod(DARK, rgb(0x393d3d), [a, 2.5425, z], [a, 2.5445, z], 0.0026, 6., 0.0022, true);
                let p = |u, v| [a + u, 2.54485, z + v];
                m.quad(
                    RUBBER,
                    rgb(0x171a1c),
                    p(-0.00145, -0.00032),
                    p(-0.00145, 0.00032),
                    p(0.00145, 0.00032),
                    p(0.00145, -0.00032),
                    None,
                    None,
                    None,
                );
            }
        }
    }
    // 두 긴 손잡이의 축 끝은 중심에서 23 mm. 고정 베어링은 24 mm부터,
    // 눈금은 28 mm 바깥이다. 기울어지는 막대 쪽으로 고무를 연장하지 않는다.
    for x in [THROTTLE, BRAKE] {
        for side in SIDES {
            let at = |u| [x + side * u, 2.54, -8.104];
            m.rod(SATIN, rgb(0x717879), at(0.024), at(0.027), 0.019, 12., 0.017, true);
            m.rod(DARK, rgb(0x242628), at(0.0268), at(0.0278), 0.008, 8., 0.007, true);
        }
        for (z, length) in [(-8.155, 0.052), (-8.067, 0.017)] {
            m.box_(SATIN, rgb(0xb2b3ac), [x - 0.0251, 2.538, z], [0.003, 0.003, length]);
        }
    }
}

// 원래 막대는 z=0.31y로 기울고 넓어지는 검은 손잡이는 수직이다.
// 양 끝을 원래 표면 안으로 묻고 가운데만 넓혀 두 축의 방향 차이를 잇는다.
fn neck(m: &CoachMesh, h: f64) {
    let ring = |y: f64, z: f64, r: f64| -> [V; 12] {
        std::array::from_fn(|i| {
            let (s, c) = (std::f64::consts::TAU * i as f64 / 12.).sin_cos();
            [r * s, h + y, 0.31 * h + z + r * c]
        })
    };
    let mut last = ring(-0.036, -0.036 * 0.31, 0.0085);
    for (y, z, r, finish, color) in [
        (-0.033, -0.0102, 0.0122, SATIN, 0x868d8f),
        (-0.030, -0.0093, 0.0125, SATIN, 0x63696c),
        (-0.022, -0.0028, 0.0143, RUBBER, 0x262b2e),
        (-0.017, 0., 0.0111, RUBBER, 0x191c1e),
    ] {
        let next = ring(y, z, r);
        m.loft(finish, rgb(color), &last, &next, true);
        last = next;
    }
    // 윗단은 그립과 같은 열두 각으로 맞춘다. 손에 닿는 턱의 단면은 근사.
    let mut last = ring(0.0075, 0., 0.0235);
    for (y, r, c) in [(0.008, 0.0248, 0x161a1b), (0.0115, 0.02645, 0x343739), (0.012, 0.0257, 0x242527)] {
        let next = ring(y, 0., r);
        m.loft(DARK, rgb(c), &last, &next, true);
        last = next;
    }
}

// 8280호 시운전 사진에서 양쪽 차광막 단부의 접힌 천이 보인다.
// 내림량은 기존값, 끝마개·솔기와 주름의 깊이는 추정이다.
fn shades(m: &CoachMesh) {
    for (x, y) in [(-0.607, 3.367), (0.607, 3.317)] {
        let at = |u, v, d| [x + u, y + v, -9.38 + 0.61 * (y + v - 2.38) + 0.161 + d];
        m.quad(
            RUBBER,
            rgb(0xb5a781),
            at(-0.52, 0.011, 0.0012),
            at(0.52, 0.011, 0.0012),
            at(0.52, 0.016, 0.0012),
            at(-0.52, 0.016, 0.0012),
            None,
            None,
            None,
        );
        for s in SIDES {
            m.rod(DARK, rgb(0x333537), at(s * 0.538, 0., 0.), at(s * 0.546, 0., 0.), 0.014, 8., 0.012, true);
            let corner = s * 0.49;
            let fold = at(corner, 0.016, 0.005);
            let tip = at(corner - s * 0.039, 0.076, 0.001);
            m.tri(RUBBER, rgb(0xc5b98e), at(corner - 0.016, 0.016, 0.0012), fold, tip);
            m.tri(RUBBER, rgb(0xd9cca1), fold, at(corner + 0.016, 0.016, 0.0012), tip);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_ends_clear_all_four_spindles_and_the_glass() {
        let m = CoachMesh::new(false, false, false);
        draw(&m, IntercityKind::Mugunghwa, Part::Fixed);
        let body = m.take().body;
        assert_eq!(body.indices.len() / 3, 1020);
        for vertex in body.vertices {
            let [x, y, z] = vertex.position.map(f64::from);
            if y > 3. {
                // 두 차광막의 하단 금구는 차체 중심 쪽 기둥 및 유리 안쪽에 있다.
                let glass = 9.38 - 0.61 * (y - 2.38) - 0.029 - 0.01 * x * x;
                assert!(y > 3.30 && y < 3.45 && x.abs() > 0.06 && x.abs() < 1.16);
                assert!(glass + z > 0.09);
            } else {
                assert!(y < 2.56 && z < -8.04 && z > -8.20);
                for axis in [THROTTLE, BRAKE, -0.319, -1.031] {
                    if (x - axis).abs() < 0.0239 {
                        assert!((y - 2.54).hypot(z + 8.104) > 0.024);
                    }
                }
            }
        }
    }

    #[test]
    fn collars_stay_clear_of_the_desk_and_below_both_views() {
        let cab = crate::train::express::rig(IntercityKind::Mugunghwa).unwrap().cab.unwrap();
        for (part, x, other, turn) in [(Part::Brake, BRAKE, -0.319, -0.69_f64), (Part::Throttle, THROTTLE, -1.031, -0.79)] {
            let m = CoachMesh::new(false, false, false);
            draw(&m, IntercityKind::Mugunghwa, part);
            let body = m.take().body;
            assert_eq!(body.indices.len() / 3, 168);
            for k in 0..=32 {
                let (s, c) = (turn * f64::from(k) / 32.).sin_cos();
                for vertex in &body.vertices {
                    let [u, v, w] = vertex.position.map(f64::from);
                    let [a, b, d] = [x + u, 2.54 + c * v - s * w, -8.104 + s * v + c * w];
                    assert!(u.abs() < 0.0265 && (a - other).abs() > 0.09);
                    assert!(b > 2.60 && b < 2.69 && d > -8.19 && d < -8.04);
                    for [i, j, l] in cab.eyes {
                        for screen in cab.screens {
                            // 화면 아랫변을 지나는 수직면까지 시선을 연장한다.
                            let [_, _, right, left] = screen.corners;
                            let slope = (left[2] - right[2]) / (right[0] - left[0]);
                            let scale = (l - left[2] + slope * (i - left[0])) / (l - d - slope * (a - i));
                            let hit = i + scale * (a - i);
                            if scale > 1. && (left[0]..=right[0]).contains(&hit) {
                                assert!(j + scale * (b - j) < left[1] - 0.01);
                            }
                        }
                    }
                }
            }
        }
    }
}
