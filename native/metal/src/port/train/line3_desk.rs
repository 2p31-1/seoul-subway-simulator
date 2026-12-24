//! 3호선 3016호의 운전대. 2022년 2월에 찍은 같은 차의 사진
//! (https://transphoto.org/photo/1871749/)에 보이는 가운데와 오른쪽을 따랐다.
//! 사진 밖인 왼쪽 끝 화면과 무전기의 글자는 추정이다.
#![allow(non_snake_case)]
use crate::js;
use crate::train::geometry::*;
use crate::train::printing::{PLACARD, SCREEN};
use crate::train::util::*;

const STEEL: f64 = rgb(0xb7b9b8);
const BLACK: f64 = rgb(0x17191c);
const LINE: f64 = rgb(0xb8b8b2);
const AMBER: f64 = rgb(0xe3a92c);

/// 압력계 아래: 붉은 숫자, 네모 테를 두른 노란 단추, 작은 등 넷, 왼쪽의 회색 단추.
pub fn gauge_plate<R: Fn(f64, f64) -> V>(m: &CoachMesh, plate: &impl Fn(f64) -> R) {
    outline(m, plate, 0., 0., 0.402, 0.306);
    m.round(RUBBER, rgb(0x07090a), &plate(0.014), -0.03, -0.085, 0.12, 0.054, 0.006, 5.);
    m.sticker(MONITOR, SCREEN.speed_readout, &plate(0.016), -0.03, -0.085, 0.108, 0.042);
    m.ring(RAIL, STEEL, &plate(0.012), 0.077, -0.088, 0.054, 0.054, 0.004, 0.003);
    button(m, plate, 0.077, -0.088, 0.017, AMBER, true);
    for (u, v, c, on) in [
        (0.13, -0.066, rgb(0x5f8c3c), true),
        (0.168, -0.066, rgb(0xd3202a), true),
        (0.13, -0.102, rgb(0x5a2024), false),
        (0.168, -0.102, rgb(0x5a2024), false),
    ] {
        button(m, plate, u, v, 0.0075, c, on);
    }
    button(m, plate, -0.15, -0.09, 0.018, rgb(0x9b9d9b), false);
}

/// 붉은 큰 단추 둘과 노란 단추 넷.
pub fn button_plate<R: Fn(f64, f64) -> V>(m: &CoachMesh, plate: &impl Fn(f64) -> R) {
    outline(m, plate, 0., 0., 0.236, 0.306);
    let mut place = 0;
    for (u, v, r, c) in [
        (-0.083, 0.075, 0.022, rgb(0xc62a26)),
        (-0.027, 0.083, 0.013, AMBER),
        (0.027, 0.083, 0.013, AMBER),
        (0.083, 0.075, 0.022, rgb(0xc62a26)),
        (-0.036, -0.047, 0.013, AMBER),
        (0.052, -0.047, 0.013, AMBER),
    ] {
        button(m, plate, u, v, r, c, r < 0.02);
        m.sticker(BOARD, PLACARD.switch[place], &plate(0.012), u, v - r - 0.021, 0.05, 0.018);
        place += 1;
    }
}

fn outline<R: Fn(f64, f64) -> V>(m: &CoachMesh, plate: &impl Fn(f64) -> R, u: f64, v: f64, w: f64, h: f64) {
    m.ring(BOARD, LINE, &plate(0.011), u, v, w, h, 0.012, 0.0025);
}
fn button<R: Fn(f64, f64) -> V>(m: &CoachMesh, plate: &impl Fn(f64) -> R, u: f64, v: f64, r: f64, c: f64, on: bool) {
    m.rod(TRIM, BLACK, plate(0.004)(u, v), plate(0.022)(u, v), r + 0.005, 18., r + 0.005, true);
    m.rod(CHROME, STEEL, plate(0.022)(u, v), plate(0.026)(u, v), r + 0.002, 18., r + 0.002, true);
    m.rod(if on { LIGHT } else { CONTROL }, c, plate(0.026)(u, v), plate(0.034)(u, v), r, 18., r * 0.92, true);
}

/// 흰 테를 두른 판 넷이 주간제어기를 끼고 놓인다. 앞턱은 빗질한 강판이다.
pub fn worktop(m: &CoachMesh, x: f64, b: f64, z: f64) {
    let point = |u: f64, v: f64, h: f64| [x + u, b + h, z + v];
    let top = |d: f64| top_at(b + 0.722 + d);
    let panel = |u: f64, v: f64, w: f64, h: f64, c: f64| {
        m.housing(DESK, c, point(u, v, 0.724), [w, 0.008, h], 0.004, 'y', 4.);
        m.ring(RAIL, LINE, &top(0.0068), x + u, z + v, w - 0.012, h - 0.012, 0.012, 0.0025);
    };
    let push = |u: f64, v: f64, r: f64, c: f64, lit: bool| {
        m.rod(RAIL, STEEL, point(u, v, 0.727), point(u, v, 0.737), r + 0.005, 18., r + 0.004, true);
        m.rod(if lit { LIGHT } else { CONTROL }, c, point(u, v, 0.737), point(u, v, 0.746), r, 18., r * 0.9, true);
    };
    // 주간제어기 판: 가운데 긴 홈, 오른쪽에 전후진 홈과 초록 단추 둘.
    panel(0.06, 0.888, 0.42, 0.278, rgb(0x3a3d3e));
    for (u, w, l) in [(-0.019, 0.05, 0.2), (0.15, 0.034, 0.1)] {
        m.ring(RAIL, LINE, &top(0.007), x + u, z + 0.883, w + 0.026, l + 0.026, 0.005, 0.0025);
        m.round(RUBBER, rgb(0x060708), &top(0.0072), x + u, z + 0.883, w, l, 0.004, 5.);
    }
    for i in js::range(0., 9.) {
        m.box_(BOARD, rgb(0xd8d6c6), point(0.019, 0.795 + i * 0.022, 0.73), [0.009, 0.001, 0.0025]);
    }
    m.rod(RAIL, STEEL, point(0.15, 0.883, 0.72), point(0.15, 0.868, 0.79), 0.008, 10., 0.008, true);
    m.rod(CONTROL, BLACK, point(0.15, 0.868, 0.788), point(0.15, 0.862, 0.815), 0.014, 12., 0.014, true);
    push(0.215, 0.93, 0.014, rgb(0x35b27a), true);
    push(0.215, 0.975, 0.014, rgb(0x35b27a), true);
    m.box_(RUBBER, BLACK, point(-0.117, 0.9, 0.729), [0.018, 0.002, 0.11]);
    // 왼쪽 판: 초록 단추, 주황 비상 단추, 흰 바탕의 회전 스위치.
    panel(-0.262, 0.888, 0.2, 0.278, rgb(0x202326));
    push(-0.305, 0.795, 0.016, rgb(0x23724f), false);
    m.rod(CONTROL, BLACK, point(-0.248, 0.843, 0.727), point(-0.248, 0.843, 0.744), 0.018, 18., 0.018, true);
    m.rod(CONTROL, rgb(0xe5912a), point(-0.248, 0.843, 0.744), point(-0.248, 0.843, 0.757), 0.027, 20., 0.024, true);
    m.box_(LINING, rgb(0xdedfd9), point(-0.262, 0.945, 0.7285), [0.086, 0.003, 0.086]);
    m.rod(CONTROL, BLACK, point(-0.262, 0.945, 0.729), point(-0.262, 0.945, 0.745), 0.022, 18., 0.02, true);
    m.box_(CONTROL, rgb(0x2b2d2f), point(-0.262, 0.945, 0.75), [0.011, 0.012, 0.047]);
    // 그 왼쪽의 무전기.
    m.housing(CONTROL, rgb(0x1a1c1f), point(-0.53, 0.888, 0.735), [0.29, 0.034, 0.26], 0.008, 'y', 4.);
    for (i, u) in [-0.62, -0.555, -0.49].into_iter().enumerate() {
        let r = [0.021, 0.026, 0.021][i];
        m.rod(CONTROL, rgb(0x101113), point(u, 0.845, 0.752), point(u, 0.845, 0.771), r, 18., r * 0.86, true);
        m.box_(BOARD, rgb(0xd3d3cc), point(u, 0.838, 0.7715), [0.002, 0.001, 0.014]);
    }
    for (u, c) in [(-0.62, rgb(0x1f8a5c)), (-0.555, rgb(0x1f8a5c)), (-0.49, rgb(0xb02826))] {
        m.box_(CONTROL, c, point(u, 0.952, 0.757), [0.036, 0.013, 0.024]);
        m.box_(BOARD, rgb(0xc9c9c2), point(u, 0.982, 0.7525), [0.034, 0.001, 0.007]);
    }
    m.box_(RUBBER, BLACK, point(-0.425, 0.888, 0.765), [0.026, 0.03, 0.2]);
    m.housing(CONTROL, rgb(0x2a2d31), point(-0.82, 0.888, 0.728), [0.24, 0.018, 0.25], 0.006, 'y', 4.);
    // 오른쪽 작은 판의 단추 여섯.
    panel(0.4, 0.888, 0.22, 0.2, rgb(0x202326));
    for (i, c) in [0x2f7d5c, 0xb9b3ad, 0xcbb63f, 0xb9b8a0, 0x4f9a72, 0xcbb63f].into_iter().enumerate() {
        let i = i as f64;
        push(0.335 + 0.065 * (i % 3.), 0.853 + 0.07 * js::floor(i / 3.), 0.017, rgb(c), false);
    }
    m.sticker(BOARD, PLACARD.cab_strip, &top(0.003), x + 0.63, z + 0.86, 0.21, -0.06);
    // 앞턱의 은빛 테와 강판.
    m.rod(RAIL, rgb(0xa7a59c), point(-0.93, 1.05, 0.713), point(0.95, 1.05, 0.713), 0.008, 10., 0.008, true);
    m.box_(ALLOY, rgb(0xa3a7a8), point(-0.02, 1.068, 0.628), [0.86, 0.12, 0.008]);
    // 오른쪽 받침의 무전 장치와 철망.
    m.box_(CONTROL, rgb(0x121417), point(0.828, 0.968, 0.56), [0.33, 0.16, 0.016]);
    m.box_(LIGHT, rgb(0xc9d43a), point(0.84, 0.978, 0.575), [0.012, 0.05, 0.003]);
    for i in js::range(0., 5.) {
        m.rod(CONTROL, rgb(0x33363a), point(0.71 + i * 0.022, 0.97, 0.53), point(0.71 + i * 0.022, 0.986, 0.53), 0.007, 10., 0.006, true);
    }
}
