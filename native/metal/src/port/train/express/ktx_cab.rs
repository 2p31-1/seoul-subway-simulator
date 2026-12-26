//! KTX 동력차의 운전실과, 운전과 승차에 쓰는 자리 자료.
//!
//! 계기판의 배치는 2010년 경부선 시승 사진(국제신문)과 철도산업정보센터의 2008년 운전실 도식을 따랐다. 왼쪽부터
//! 압력계 셋, 단추와 표시등, 신호 표시와 가로 속도창, 전압·전류계, 운전용 컴퓨터다. 두 자료 모두 치수가 없어 크기와
//! 높이, 좌석이 왼쪽으로 치우친 정도는 앞유리와 차체 단면 안에 맞춘 추정이고, 뒷벽과 의자는 근거를 찾지 못했다.
use super::Shapes;
use super::ktx::{TIP, TOP, curve, half_ring};
use super::parts::*;
use super::rig::{Cab, Floor, Proof, Room, Screen};
use crate::js;
use crate::train::geometry::*;
use crate::train::util::rgb;

pub const DECK: f64 = 2.05;
/// 계기판의 아래와 위. 위가 앞으로 눕는다.
const LOW: f64 = 2.795;
const HIGH: f64 = 2.965;
const LEAN: f64 = 0.105;
/// 기관사 자리의 가운데. 두 앞유리 사이의 기둥이 앞을 가리지 않게 왼쪽 창 뒤로 둔다.
const SEAT: f64 = -0.24;
/// 계기판의 다섯 면: 왼쪽 끝부터 x와 코끝에서의 거리. 양 끝은 운전사 쪽으로 감싼다.
const FACETS: [[f64; 2]; 6] = [[-0.98, 4.10], [-0.72, 3.97], [-0.42, 3.87], [0.0, 3.84], [0.42, 3.87], [0.98, 4.10]];

/// 계기판 `k`째 면에서 가로 u, 세로 v(위가 1)인 자리. `out`만큼 운전사 쪽으로 띄운다.
const fn facet(k: usize, u: f64, v: f64, out: f64) -> V {
    let ([a, p], [b, q]) = (FACETS[k], FACETS[k + 1]);
    [a + (b - a) * u, LOW + (HIGH - LOW) * v + out * 0.5, TIP + p + (q - p) * u - LEAN * v + out]
}
/// 면의 가로 [u0, u1], 세로 [v0, v1]을 차지하는 화면.
const fn screen(name: &'static str, k: usize, [a, b]: UV, [c, d]: UV) -> Screen {
    Screen { name, corners: [facet(k, a, d, 0.006), facet(k, b, d, 0.006), facet(k, b, c, 0.006), facet(k, a, c, 0.006)] }
}
const SIGNAL: [UV; 2] = [[0.12, 0.88], [0.44, 0.92]];
const SPEED: [UV; 2] = [[0.16, 0.84], [0.12, 0.34]];
const COMPUTER: [UV; 2] = [[0.14, 0.72], [0.12, 0.92]];
const EYE: V = [SEAT, 3.22, TIP + 4.68];
pub const CAB: Cab = Cab {
    eyes: [EYE, EYE],
    screens: &[screen("차내 신호", 2, SIGNAL[0], SIGNAL[1]), screen("속도계", 2, SPEED[0], SPEED[1]), screen("운전용 컴퓨터", 4, COMPUTER[0], COMPUTER[1])],
    floor: DECK,
    proof: Proof::Guess("계기의 배열은 2010년 시승 사진과 2008년 도식, 눈 자리와 치수는 앞유리 높이에서 어림"),
};

const fn floor(x: [f64; 2], z: [f64; 2], y: f64) -> Floor {
    Floor { x, z, y: [y; 2] }
}
const FLOOR: f64 = 1.06;
/// 객차 하나: 앞뒤 끝, 겉의 끝, 문의 가운데, 통로의 너비.
const fn coach([front, back]: [f64; 2], stop: f64, door: f64, aisle: [f64; 2]) -> [Floor; 7] {
    let (z0, z1, span) = (door + 0.95, stop - 0.35, [door - 0.38, door + 0.38]);
    [
        floor([-1.16, 1.16], [front, z0], FLOOR),
        floor(aisle, [z0, z1], FLOOR),
        floor([-0.41, 0.41], [z1, back], FLOOR),
        floor([-1.42, -1.16], span, 0.88),
        floor([1.16, 1.42], span, 0.88),
        floor([-1.65, -1.42], span, 0.635),
        floor([1.42, 1.65], span, 0.635),
    ]
}
const MIDDLE: [Floor; 7] = coach([-9.35, 9.35], 9.07, -6.6, [-0.33, 0.33]);
// 특실 두 자리 쪽 팔걸이 끝은 -0.148, 한 자리 쪽은 +0.708이다.
const FIRST: [Floor; 7] = coach([-9.35, 9.35], 9.07, -6.6, [-0.14, 0.70]);
// 2호차만 양쪽 고정 공간 사이로 걷는다. [1]은 다른 객차와 같이 좌석 사이,
// [2]는 뒤 통로, [3..7]은 승강문 단차다. 아래는 유리문이 열린 경우의 바닥 범위다.
const SECOND_CAR: [Floor; 10] = {
    let aisle = FIRST[1];
    let door = aisle.z[0] + 0.10;
    [
        FIRST[0],
        floor(aisle.x, [-1.00, aisle.z[1]], FLOOR),
        FIRST[2], FIRST[3], FIRST[4], FIRST[5], FIRST[6],
        floor([-0.42, 0.42], [door, -1.40], FLOOR),
        floor([-0.42, aisle.x[1]], [-1.40, -1.00], FLOOR),
        floor([-0.40, 0.40], [aisle.z[0], door], FLOOR),
    ]
};
const END: [Floor; 7] = coach([-6.80, 10.85], 10.57, -5.95, [-0.33, 0.33]);
const POWER: [Floor; 3] = [
    floor([-1.05, 1.05], [TIP + 4.40, TIP + 5.59], DECK),
    floor([0.36, 0.96], [TIP + 5.59, TIP + 5.66], DECK),
    floor([-1.30, 1.30], [TIP + 5.66, TIP + 7.15], DECK),
];
pub const ROOMS: [Room; 20] = {
    let mut rooms = [Room { car: 0, floors: &MIDDLE }; 20];
    let mut i = 0;
    while i < 20 {
        rooms[i] = Room {
            car: i,
            floors: match i {
                0 | 19 => &POWER,
                1 | 18 => &END,
                2 => &SECOND_CAR,
                3 | 4 => &FIRST,
                _ => &MIDDLE,
            },
        };
        i += 1;
    }
    rooms
};

/// 사선 받침의 윗면과 네 옆면. 아래쪽은 상판 또는 바닥에 묻힌다.
fn stand(m: &CoachMesh, f: Finish, color: f64, top: [V; 4], y: f64) {
    let bottom = top.map(|[x, _, z]| [x, y, z]);
    m.loft(f, color, &bottom, &top, true);
    m.quad(f, color, top[0], top[1], top[2], top[3], None, None, None);
}

/// 분할창의 가운데 안쪽 덮개. 유리 셰이더가 남기는 폭 70 mm 안에서만 앞뒤 곡률을 따른다.
fn divider(m: &CoachMesh) {
    let lining = finish(0.78, 0., 0.12, 24.);
    let section = |d: f64| {
        let h = curve(&TOP, d);
        [(-0.033, 0.041), (-0.026, 0.062), (0.026, 0.062), (0.033, 0.041)].map(|(x, inset)| [x, h - inset, TIP + d])
    };
    let mut a = section(3.56);
    for i in 1..=12 {
        let b = section(3.56 + 0.08 * i as f64);
        m.loft(lining, rgb(0x99958a), &a, &b, false);
        a = b;
    }
    // 사진의 작은 원형 돌출부. 성격과 치수는 불명이다.
    let p = [0., curve(&TOP, 4.04) - 0.059, TIP + 4.04];
    let q = [0., p[1] - 0.016, p[2] + 0.010];
    m.rod(lining, rgb(0x464849), p, q, 0.020, 12., 0.019, true);
    m.rod(lining, rgb(0x672e27), q, [0., q[1] - 0.005, q[2] + 0.003], 0.013, 12., 0.012, true);
}

pub fn cab(m: &CoachMesh) {
    let z = |d: f64| TIP + d;
    let (black, grey, cream) = (rgb(0x303335), rgb(0x4a4f53), rgb(0xa8a496));
    let (dim, matt) = (finish(0.6, 0.02, 0.17, 24.), finish(0.9, 0., 0.10, 24.));
    // 바닥과 옆벽, 천장
    for (a, b, w) in [(3.45, 4.40, 2.30), (4.40, 7.15, 2.62)] {
        m.box_(dim, rgb(0x343534), [0., DECK - 0.03, z((a + b) / 2.)], [w, 0.06, b - a]);
    }
    for s in SIDES {
        // 옆벽과 천장은 겉면을 안으로 들인 한 겹이다. 창 자리는 셰이더가 겉과 같은 식으로 뚫는다.
        let lining: Vec<Vec<V>> = (0..=20).map(|i| half_ring(2.96 + 2.66 * i as f64 / 20., s, 0.045)[8..].to_vec()).collect();
        skin(m, finish(0.7, 0.02, 0.17, 23.), cream, &lining, |p| [0., 2.4, p[2]]);
        // 옆창 아래 손잡이
        m.rod(STEEL, rgb(0x55585b), [s * 1.20, 2.62, z(4.55)], [s * 1.20, 2.62, z(5.2)], 0.014, 8., 0.014, true);
    }
    divider(m);
    // 운전대 앞을 막는 벽. 앞유리 밑에서 끝난다.
    let nose: Vec<UV> = half_ring(2.975, 1., 0.04)[8..].iter().map(|p| [p[0], p[1]]).collect();
    let nose: Vec<UV> = nose.iter().copied().chain(nose.iter().rev().skip(1).map(|p| [-p[0], p[1]])).collect();
    m.fill(dim, grey, &flat_at(z(2.975)), &nose);
    // 뒷벽: 배전반 문과 기기실로 가는 문
    let back = |x: f64, y: f64| [x, y, z(5.60)];
    let half: Vec<UV> = half_ring(5.62, 1., 0.05)[8..].iter().map(|p| [p[0], p[1]]).collect();
    let whole: Vec<UV> = half.iter().copied().chain(half.iter().rev().skip(1).map(|p| [-p[0], p[1]])).collect();
    m.fill(dim, cream, &flat_at(z(5.62)), &whole);
    for (x0, x1) in [(-1.10, -0.68), (-0.66, -0.24)] {
        m.sheet(dim, rgb(0x8f8c81), &back, x0, 2.14, x1, 3.48, None);
        m.box_(STEEL, rgb(0x2b2d2f), [x1 - 0.05, 2.80, z(5.59)], [0.022, 0.11, 0.02]);
        for k in 0..6 {
            m.box_(matt, black, [(x0 + x1) / 2., 2.24 + 0.03 * k as f64, z(5.598)], [0.26, 0.010, 0.006]);
        }
    }
    m.box_(dim, rgb(0x6c6a62), [0.66, 2.80, z(5.605)], [0.70, 1.52, 0.02]);
    m.box_(dim, rgb(0x9a978b), [0.66, 2.79, z(5.592)], [0.60, 1.44, 0.02]);
    m.rod(STEEL, rgb(0xb9bab8), [0.42, 2.74, z(5.555)], [0.42, 2.92, z(5.555)], 0.012, 8., 0.012, true);
    m.rod(finish(0.35, 0.05, 0.2, 24.), rgb(0xa81f1a), [0.10, 2.16, z(5.52)], [0.10, 2.52, z(5.52)], 0.062, 14., 0.055, true);
    m.rod(STEEL, black, [0.10, 2.52, z(5.52)], [0.10, 2.58, z(5.52)], 0.022, 8., 0.018, true);

    // 운전대: 무릎 자리를 비운 두 다리와 말굽 모양의 윗면
    m.box_(dim, grey, [0., 2.36, z(3.78)], [1.90, 0.62, 0.05]);
    for (x, w) in [(-0.82, 0.32), (0.67, 0.62)] {
        m.housing(dim, grey, [x, 2.38, z(4.12)], [w, 0.66, 0.70], 0.05, 'y', 3.);
        m.box_(matt, black, [x, 2.10, z(4.12)], [w - 0.02, 0.08, 0.66]);
        m.box_(dim, rgb(0x54585c), [x, 2.36, z(4.477)], [w - 0.10, 0.30, 0.008]);
    }
    // 오른쪽 다리의 무전기: 스피커 살과 다이얼 둘
    m.housing(dim, black, [0.74, 2.60, z(4.49)], [0.30, 0.13, 0.05], 0.015, 'z', 3.);
    for k in 0..6 {
        m.box_(dim, rgb(0x4d5256), [0.64 + 0.016 * k as f64, 2.60, z(4.517)], [0.006, 0.08, 0.004]);
    }
    for x in [0.79, 0.85] {
        m.rod(STEEL, rgb(0x8d8f90), [x, 2.59, z(4.512)], [x, 2.59, z(4.535)], 0.017, 12., 0.015, true);
    }
    let rim = |x: f64| 4.10 + 0.42 * js::pow(clamp(((x - SEAT).abs() - 0.36) / 0.26, 0., 1.), 0.6);
    let edge: Vec<f64> = (0..=32).map(|k| -1. + 2. * k as f64 / 32.).collect();
    let far = |x: f64| {
        let k = (0..5).find(|k| x <= FACETS[k + 1][0]).unwrap_or(4);
        mix(FACETS[k][1], FACETS[k + 1][1], clamp((x - FACETS[k][0]) / (FACETS[k + 1][0] - FACETS[k][0]), 0., 1.))
    };
    let top = |x: f64| [[x, 2.70, z(rim(x) + 0.012)], [x, 2.735, z(rim(x) + 0.02)], [x, 2.755, z(rim(x))], [x, LOW, z(far(x))]];
    for w in edge.windows(2) {
        let (a, b) = (top(w[0]), top(w[1]));
        for k in 0..3 {
            m.quad(if k == 2 { dim } else { matt }, if k == 2 { rgb(0x4a4f54) } else { black }, a[k], b[k], b[k + 1], a[k + 1], None, None, None);
        }
    }
    // 계기판과 그 앞의 검은 덮개
    for k in 0..5 {
        m.quad(matt, black, facet(k, 0., 0., 0.), facet(k, 1., 0., 0.), facet(k, 1., 1., 0.), facet(k, 0., 1., 0.), None, None, None);
        let (a, b) = (facet(k, 0., 1., 0.), facet(k, 1., 1., 0.));
        let low = |p: V| {
            let x = clamp(p[0], -0.90, 0.90);
            [x, 2.50 - 0.10 * x * x, z(2.95 + 0.55 * x * x)]
        };
        // 앞유리 밑으로 내려가는 면은 겉면 안에 머물도록 둘로 꺾는다.
        let bend = |p: V| [p[0] * 0.95, 2.86 - 0.05 * p[0] * p[0], z(3.56 + 0.22 * p[0] * p[0])];
        m.quad(matt, black, a, b, bend(b), bend(a), None, None, None);
        m.quad(matt, black, bend(a), bend(b), low(b), low(a), None, None, None);
    }
    instruments(m);
    let desk = |x: f64, d: f64| [x, 2.756 + (LOW - 2.755) * clamp((rim(x) - d) / (rim(x) - far(x)), 0., 1.) + 0.004, z(d)];
    // 서류 받침: 넓고 기울었으며 양옆이 올라온 판
    let rack = |x: f64, v: f64, up: f64| [SEAT + x, 2.775 + 0.055 * v + up, z(4.085 - 0.175 * v)];
    stand(m, dim, rgb(0x41474e), [rack(-0.19, 0., 0.), rack(0.19, 0., 0.), rack(0.19, 1., 0.), rack(-0.19, 1., 0.)], 2.751);
    let paper = |x, v| rack(x, v, 0.003);
    let ink = |x, v| rack(x, v, 0.0045);
    m.sheet(finish(0.8, 0., 0.30, 24.), rgb(0xd9d6ca), &paper, -0.15, 0.075, 0.15, 0.94, None);
    let print = finish(0.8, 0., 0.16, 24.);
    for x in [-0.08, -0.026, 0.064] {
        m.sheet(print, rgb(0x737b7e), &ink, x, 0.11, x + 0.001, 0.9, None);
    }
    for i in 0..10 {
        let v = 0.15 + 0.08 * i as f64;
        for (a, b) in [(-0.13, -0.091), (-0.069, -0.038), (-0.016, 0.020 + 0.014 * (i % 3) as f64), (0.08, 0.12)] {
            m.sheet(print, rgb(0x676c70), &ink, a, v, b, v + 0.010, None);
        }
    }
    for (a, b) in [((-0.19, 0.), (-0.19, 1.)), ((0.19, 0.), (0.19, 1.)), ((-0.19, 0.), (0.19, 0.))] {
        m.rod(dim, black, rack(a.0, a.1, 0.006), rack(b.0, b.1, 0.006), 0.009, 8., 0.009, true);
    }
    // 자판의 뒤쪽은 오른쪽 화면 바로 아래에 붙고 키의 윗면도 받침과 같이 기운다.
    // 받침 윗단(2.813 m)은 컴퓨터의 표시 영역 아랫단(2.8184 m)보다 낮다.
    let pad = |x: f64, v: f64, up: f64| [x, 2.790 + 0.023 * v + up, z(far(x) + 0.185 - 0.17 * v)];
    stand(m, dim, black, [pad(0.53, 0., 0.), pad(0.79, 0., 0.), pad(0.79, 1., 0.), pad(0.53, 1., 0.)], 2.755);
    for i in 0..6 {
        for j in 0..4 {
            let x = 0.56 + 0.04 * i as f64;
            let v = 0.155 + 0.226 * j as f64;
            let key = |dx, dv| pad(x + dx, v + dv, 0.006);
            let tint = if i == 5 { rgb(0x989c92) } else { rgb(0xdddcd2) };
            stand(m, dim, tint, [key(-0.015, -0.08), key(0.015, -0.08), key(0.015, 0.08), key(-0.015, 0.08)], pad(x, v - 0.08, 0.)[1]);
        }
    }
    let lever = |x: f64, d: f64, h: f64, knob: f64, c: f64| {
        let p = desk(x, d);
        m.housing(matt, black, [p[0], p[1] + 0.008, p[2]], [0.09, 0.022, 0.19], 0.02, 'y', 3.);
        m.rod(STEEL, rgb(0xb5b7b8), p, [p[0], p[1] + h, p[2] + 0.03], 0.009, 8., 0.008, true);
        ellipsoid(m, dim, c, [p[0], p[1] + h + knob * 0.6, p[2] + 0.034], [knob, knob * 1.25, knob], 7);
    };
    // 오른쪽에 출력 손잡이와 그 뒤의 전후진(추정), 왼쪽에 모양이 다른 제동 기구 둘
    lever(0.30, 4.12, 0.11, 0.026, black);
    lever(0.30, 4.32, 0.055, 0.015, rgb(0x8d8f90));
    lever(-0.69, 4.12, 0.10, 0.024, rgb(0x7d2620));
    let valve = desk(-0.84, 4.24);
    m.rod(matt, black, valve, [valve[0], valve[1] + 0.03, valve[2]], 0.045, 16., 0.040, true);
    m.rod(STEEL, rgb(0xb5b7b8), [valve[0], valve[1] + 0.03, valve[2]], [valve[0], valve[1] + 0.055, valve[2]], 0.014, 10., 0.014, true);
    m.rod(dim, black, [valve[0] - 0.01, valve[1] + 0.055, valve[2] - 0.01], [valve[0] + 0.075, valve[1] + 0.065, valve[2] + 0.06], 0.011, 10., 0.014, true);
    // 자판 앞의 짙은 원통 받침과 붉은 머리. 안쪽 노랑 단추와의 간격은 사진에서 추정했다.
    let stop = desk(0.78, 4.40);
    m.rod(matt, black, stop, [stop[0], stop[1] + 0.012, stop[2]], 0.036, 16., 0.034, true);
    m.rod(dim, rgb(0xb01c17), [stop[0], stop[1] + 0.01, stop[2]], [stop[0], stop[1] + 0.05, stop[2]], 0.022, 14., 0.028, true);
    let p = desk(0.47, 4.32);
    m.rod(matt, black, p, [p[0], p[1] + 0.009, p[2]], 0.025, 12., 0.024, true);
    m.rod(dim, rgb(0xc7a326), [p[0], p[1] + 0.009, p[2]], [p[0], p[1] + 0.016, p[2]], 0.016, 12., 0.016, true);
    // 송수화기와 선
    let hand = desk(-0.86, 4.43);
    m.housing(dim, black, [hand[0], hand[1] + 0.03, hand[2]], [0.20, 0.034, 0.045], 0.015, 'x', 3.);
    for s in SIDES {
        m.rod(dim, black, [hand[0] + s * 0.082, hand[1] + 0.03, hand[2]], [hand[0] + s * 0.082, hand[1] + 0.002, hand[2]], 0.024, 10., 0.027, true);
    }
    // 따로 떨어진 두 페달
    for s in SIDES {
        let foot = |x: f64, v: f64| [SEAT + s * 0.15 + x, 2.09 + 0.13 * v, z(4.12 - 0.26 * v)];
        stand(m, matt, black, [foot(-0.085, 0.), foot(0.085, 0.), foot(0.085, 1.), foot(-0.085, 1.)], DECK);
        for k in 0..5 {
            let v = 0.14 + 0.18 * k as f64;
            m.rod(matt, grey, foot(-0.07, v), foot(0.07, v), 0.006, 6., 0.006, true);
        }
    }

    // 기관사 의자와 벽에 접힌 보조 의자
    let (cloth, sit) = (rgb(0x26334a), z(4.80));
    m.rod(STEEL, black, [SEAT, DECK, sit], [SEAT, DECK + 0.05, sit], 0.24, 20., 0.22, true);
    m.rod(STEEL, rgb(0x6c6f72), [SEAT, DECK + 0.05, sit], [SEAT, DECK + 0.36, sit], 0.055, 14., 0.055, true);
    m.housing(dim, cloth, [SEAT, DECK + 0.43, sit - 0.04], [0.50, 0.13, 0.50], 0.05, 'y', 3.);
    let shape = [[0.46, 0.22, 0.20], [0.66, 0.25, 0.225], [0.94, 0.235, 0.27], [1.06, 0.15, 0.295], [1.08, 0.13, 0.30], [1.24, 0.13, 0.32], [1.28, 0.10, 0.325]];
    let rows: Vec<Vec<V>> = shape
        .iter()
        .map(|[h, w, d]| {
            (0..=16)
                .map(|k| TAU * k as f64 / 16.)
                .map(|a| {
                    let r = |c: f64| c.signum() * js::pow(c.abs(), 0.55);
                    [SEAT + w * r(js::cos(a)), DECK + h, sit + d + 0.055 * r(js::sin(a))]
                })
                .collect()
        })
        .collect();
    skin(m, dim, cloth, &rows, |p| [SEAT, p[1], sit + 0.20 + (p[1] - DECK - 0.46) * 0.15]);
    // 목받침 윗단을 닫고 쿠션과의 경계에 가는 봉제선을 두른다.
    let top = rows.last().unwrap();
    for i in 1..top.len() - 2 {
        m.tri(dim, cloth, top[0], top[i + 1], top[i]);
    }
    for i in [1, 4] {
        m.tube(matt, rgb(0x192639), &rows[i][..16], 0.003, 5., true);
    }
    for s in SIDES {
        m.housing(dim, black, [SEAT + s * 0.30, DECK + 0.68, sit + 0.02], [0.055, 0.05, 0.34], 0.02, 'z', 3.);
        m.rod(STEEL, black, [SEAT + s * 0.30, DECK + 0.66, sit + 0.16], [SEAT + s * 0.26, DECK + 0.46, sit + 0.18], 0.014, 8., 0.014, true);
    }
    m.housing(dim, cloth, [-0.46, 2.62, z(5.55)], [0.40, 0.44, 0.07], 0.04, 'z', 3.);
}
/// 두 손은 제동 기구와 출력 손잡이 바로 뒤의 운전대에 얹는다.
pub fn crew() -> Shapes {
    let empty = || CoachMesh::new(false, false, false);
    let m = empty();
    let hands = [[-0.62, 2.80, TIP + 4.38], [0.22, 2.80, TIP + 4.38]];
    // 계기처럼 늘 빛나지 않게 운전실 재질로 바꾼다.
    m.surface.set(Some(|f| Finish::new([f.v[0], 0., 0.17, 24.])));
    driver(&m, [SEAT, DECK + 0.02, TIP + 4.82], -1., rgb(0x27324b), rgb(0x1c1917), hands);
    Shapes::pack(m, empty(), empty())
}

/// 다섯 면의 계기.
fn instruments(m: &CoachMesh) {
    let (black, white, glass) = (rgb(0x26292c), rgb(0xc9d2d2), rgb(0x0c1a20));
    let (matt, pane, lit) = (finish(0.9, 0., 0.10, 24.), finish(0.12, 0., 0.5, 24.), indoor(0.9));
    // 면의 가운데에서 잰 가로 x, 비탈을 따라 잰 세로 y(m)
    let on = |k: usize, x: f64, y: f64, out: f64| {
        let ([a, p], [b, q]) = (FACETS[k], FACETS[k + 1]);
        facet(k, 0.5 + x / js::hypot(&[b - a, q - p]), 0.5 + y / js::hypot(&[HIGH - LOW, LEAN]), out)
    };
    let patch = |f: Finish, c: f64, k: usize, [x0, x1]: UV, [y0, y1]: UV, out: f64| m.quad(f, c, on(k, x0, y0, out), on(k, x1, y0, out), on(k, x1, y1, out), on(k, x0, y1, out), None, None, None);
    // 양 날개가 기울어져 있다. 원판을 차체 z축에 맞춰 돌출하면 눈금이 유리 안으로 들어간다.
    // 옆면과 앞판, 눈금 모두 같은 면의 좌표로 그린다. 뒤는 바로 아래의 패널로 막힌다.
    let disc = |f: Finish, c: f64, k: usize, [x, y]: UV, r: f64, base: f64, out: f64| {
        let n = if r > 0.03 { 28 } else { 12 };
        let at = |i: usize, d: f64| {
            let a = TAU * i as f64 / n as f64;
            on(k, x + r * js::cos(a), y + r * js::sin(a), d)
        };
        let first = at(0, out);
        let (mut p, mut q) = (at(0, base), first);
        for i in 1..=n {
            let (a, b) = (at(i, base), at(i, out));
            m.quad(matt, rgb(0x393d40), p, a, b, q, None, None, None);
            if i > 1 && i < n {
                m.tri(f, c, first, q, b);
            }
            (p, q) = (a, b);
        }
    };
    let line = |c: f64, k: usize, [x, y]: UV, a: f64, [r0, r1]: UV, t: f64, out: f64| {
        let (u, v) = (js::cos(a), js::sin(a));
        let p = |r: f64, s: f64| on(k, x + r * u - s * v, y + r * v + s * u, out);
        m.quad(lit, c, p(r0, -t), p(r1, -t), p(r1, t), p(r0, t), None, None, None);
    };
    let gauge = |k: usize, at: UV, r: f64, value: f64| {
        let turn = |v: f64| js::PI * (1.25 - 1.5 * v);
        disc(matt, rgb(0x747c7d), k, at, r * 1.14, 0., 0.008);
        disc(pane, glass, k, at, r, 0.008, 0.010);
        for i in 0..=20 {
            let long = i % 5 == 0;
            line(white, k, at, turn(i as f64 / 20.), [r * if long { 0.65 } else { 0.79 }, r * 0.92], if long { 0.0011 } else { 0.00054 }, 0.0115);
        }
        line(rgb(0xd8862c), k, at, turn(value), [-r * 0.18, r * 0.74], 0.0014, 0.0125);
        disc(matt, rgb(0x727679), k, at, r * 0.12, 0.010, 0.0145);
    };
    // 압력계 셋: 위에 하나, 아래에 둘
    for (at, value) in [([0., 0.046], 0.62), ([-0.066, -0.042], 0.50), ([0.066, -0.042], 0.78)] {
        gauge(0, at, 0.038, value);
    }
    // 왼쪽 작은 시계. 눈금만 넣고 실시간 시각은 표시하지 않는다.
    let clock = [-0.105, 0.039];
    patch(matt, rgb(0x4d5455), 0, [-0.137, -0.073], [0.007, 0.084], 0.002);
    disc(pane, glass, 0, clock, 0.026, 0.002, 0.007);
    for i in 0..12 {
        line(white, 0, clock, i as f64 * TAU / 12., [0.017, 0.023], 0.0009, 0.008);
    }
    // 윗줄의 사각 표시창 아래에 따로 솟은 단추들.
    patch(matt, rgb(0x505357), 1, [-0.148, 0.148], [0.003, 0.089], 0.002);
    let tints = [0xc9c9c2, 0x3f8a55, 0xc9c9c2, 0xc99a2e, 0x8f2620, 0xc9c9c2, 0x3b5f93];
    for i in 0..6 {
        let x = -0.115 + 0.046 * i as f64;
        for j in 0..2 {
            let y = 0.027 + 0.037 * j as f64;
            patch(pane, glass, 1, [x - 0.022, x + 0.022], [y - 0.017, y + 0.017], 0.004);
            patch(indoor(0.36), rgb(0x99aaad), 1, [x - 0.017, x + 0.017], [y - 0.013, y + 0.013], 0.005);
            let at = [x, -0.070 + 0.046 * j as f64];
            disc(matt, rgb(0x787b7a), 1, at, 0.016, 0., 0.005);
            disc(indoor(0.28), rgb(tints[(i * 3 + j * 2) % 7]), 1, at, 0.0115, 0.005, 0.014);
        }
    }
    // 신호 표시창과 그 아래 긴 속도창. 컴퓨터를 포함한 세 화면의 바탕은 화면 예약면(6 mm) 뒤에 둔다.
    let spread = |[a, b]: UV, n: usize, i: usize, gap: f64| [a + (b - a) * i as f64 / n as f64 + gap, a + (b - a) * (i + 1) as f64 / n as f64 - gap];
    let area = |f: Finish, c: f64, k: usize, [u0, u1]: UV, [v0, v1]: UV, out: f64| m.quad(f, c, facet(k, u0, v0, out), facet(k, u1, v0, out), facet(k, u1, v1, out), facet(k, u0, v1, out), None, None, None);
    area(matt, rgb(0x565955), 2, [0.093, 0.907], [0.39, 0.96], 0.001);
    area(pane, black, 2, SIGNAL[0], SIGNAL[1], 0.002);
    for i in 0..10 {
        for j in 0..3 {
            area(indoor(0.30), rgb(0x354347), 2, spread(SIGNAL[0], 10, i, 0.005), spread(SIGNAL[1], 3, j, 0.011), 0.0035);
        }
    }
    area(matt, rgb(0x565955), 2, [0.14, 0.86], [0.085, 0.375], 0.001);
    area(pane, glass, 2, SPEED[0], SPEED[1], 0.002);
    for i in 0..=30 {
        let u = SPEED[0][0] + 0.02 + (SPEED[0][1] - SPEED[0][0] - 0.04) * i as f64 / 30.;
        area(lit, white, 2, [u - 0.0016, u + 0.0016], [SPEED[1][1] - if i % 5 == 0 { 0.10 } else { 0.06 }, SPEED[1][1] - 0.015], 0.0035);
    }
    // 전압·전류 표시부는 세로 창과 원형계가 한 묶음이다. 아래에는 가로 덮개와 조작기 열이 있다.
    patch(matt, rgb(0x585d5e), 3, [-0.185, 0.185], [-0.018, 0.092], 0.002);
    for i in 0..4 {
        let x = -0.15 + 0.052 * i as f64;
        patch(pane, glass, 3, [x - 0.018, x + 0.018], [-0.010, 0.084], 0.004);
        patch(indoor(0.41), rgb(0xb9c4bd), 3, [x - 0.011, x + 0.011], [-0.006, 0.080], 0.005);
        for j in 0..6 {
            let y = 0.001 + 0.014 * j as f64;
            patch(matt, black, 3, [x - 0.011, x - 0.002], [y, y + 0.002], 0.006);
        }
    }
    gauge(3, [0.102, 0.036], 0.044, 0.10);
    patch(matt, rgb(0x686b69), 3, [-0.181, 0.179], [-0.053, -0.024], 0.003);
    for i in 0..8 {
        let x = -0.154 + 0.044 * i as f64;
        patch(pane, black, 3, [x - 0.018, x + 0.018], [-0.049, -0.028], 0.005);
        disc(matt, rgb(0x858b89), 3, [x, -0.075], 0.013, 0., 0.009);
    }
    // 어두운 화면에 반사되는 가장자리와 매입 틀. 점등 문구는 동적 화면에 맡긴다.
    area(matt, rgb(0x414447), 4, [0.11, 0.75], [0.05, 0.98], 0.001);
    area(matt, black, 4, [0.12, 0.74], [0.08, 0.96], 0.002);
    area(pane, glass, 4, COMPUTER[0], COMPUTER[1], 0.003);
    area(indoor(0.17), rgb(0x263038), 4, [0.15, 0.71], [0.86, 0.91], 0.004);
    // 컴퓨터 바깥 경사면의 세로 구멍과 아래쪽 스위치.
    patch(matt, rgb(0x474a4b), 4, [0.170, 0.275], [-0.016, 0.084], 0.003);
    for i in 0..7 {
        let x = 0.182 + 0.0135 * i as f64;
        patch(pane, glass, 4, [x - 0.003, x + 0.003], [-0.005, 0.074], 0.005);
    }
    for i in 0..3 {
        let x = 0.185 + 0.038 * i as f64;
        patch(matt, white, 4, [x - 0.013, x + 0.013], [-0.039, -0.030], 0.003);
        disc(matt, rgb(0x666a69), 4, [x, -0.062], 0.013, 0., 0.014);
    }
}

#[test]
fn second_car_aisle_clears_both_wheelchair_bays() {
    let floors = ROOMS[2].floors;
    let path = [0, 9, 7, 8, 1, 2].map(|i| floors[i]);
    for pair in path.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        assert_eq!(a.z[1], b.z[0]);
        assert_eq!(a.y[1], b.y[0]);
        assert!(a.x[1].min(b.x[1]) - a.x[0].max(b.x[0]) >= 0.55 - 1e-9);
    }
    let door = floors[9];
    let opening = 0.43 - 0.05 / 2.;
    assert!(door.x[0] > -opening && door.x[1] < opening && door.z[1] - door.z[0] > 0.049);
    let passage = floors[7];
    let bays = super::ktx::first_extension(2).unwrap();
    assert!(!bays.body.vertices.is_empty());
    for vertex in &bays.body.vertices {
        let [x, _, z] = vertex.position.map(f64::from);
        assert!(z > passage.z[0] && z < passage.z[1]);
        assert!((passage.x[0] - x).max(x - passage.x[1]) >= 0.051 - 1e-6);
    }
    assert_eq!(floors[1].x, FIRST[1].x);
    assert_eq!(&floors[2..7], &FIRST[2..7]);
}

#[test]
fn instrument_faces_clear_the_screen_planes() {
    let m = CoachMesh::new(false, false, false);
    instruments(&m);
    let body = m.take().body;
    for screen in CAB.screens {
        let [tl, tr, _, bl] = screen.corners;
        let mut inside = 0;
        for vertex in &body.vertices {
            let [x, y, z] = vertex.position.map(f64::from);
            // 화면마다 가로 경사와 세로 경사가 다르므로 평면의 z를 구해 비교한다.
            let u = (x - tl[0]) / (tr[0] - tl[0]);
            let v = (y - tl[1]) / (bl[1] - tl[1]);
            if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
                let front = tl[2] + u * (tr[2] - tl[2]) + v * (bl[2] - tl[2]);
                assert!(front - z > 0.001, "{}: {:?}", screen.name, vertex.position);
                inside += 1;
            }
        }
        assert!(inside >= 4, "{}: {inside}", screen.name);
    }
}
