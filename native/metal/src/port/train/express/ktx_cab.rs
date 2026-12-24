//! KTX 동력차의 운전실과, 운전과 승차에 쓰는 자리 자료.
//!
//! 쓸 수 있는 실내 사진을 찾지 못했다. 가운데 한 자리인 운전대, 오른쪽의 출력 손잡이와 그 뒤의 전후진 손잡이는
//! 같은 계열(TGV) 운전실의 일반 배치를 따랐고, 치수와 화면의 자리는 모두 앞유리와 차체 단면 안에 맞춘 추정이다.
use super::ktx::{BELT, FULL, HALF, TIP, TOP, curve, half_ring};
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
/// 계기판의 다섯 면: 왼쪽 끝부터 x와 코끝에서의 거리. 양 끝은 운전사 쪽으로 감싼다.
const FACETS: [[f64; 2]; 6] = [[-0.98, 4.10], [-0.56, 3.89], [-0.19, 3.84], [0.19, 3.84], [0.56, 3.89], [0.98, 4.10]];

/// 계기판 `k`째 면에서 가로 u, 세로 v(위가 1)인 자리. `out`만큼 운전사 쪽으로 띄운다.
const fn facet(k: usize, u: f64, v: f64, out: f64) -> V {
    let ([a, p], [b, q]) = (FACETS[k], FACETS[k + 1]);
    [a + (b - a) * u, LOW + (HIGH - LOW) * v + out * 0.5, TIP + p + (q - p) * u - LEAN * v + out]
}
const fn screen(name: &'static str, k: usize) -> Screen {
    let (a, b, c, d) = (0.09, 0.91, 0.12, 0.90);
    Screen { name, corners: [facet(k, a, d, 0.006), facet(k, b, d, 0.006), facet(k, b, c, 0.006), facet(k, a, c, 0.006)] }
}
const EYE: V = [0., 3.22, TIP + 4.68];
pub const CAB: Cab = Cab {
    eyes: [EYE, EYE],
    screens: &[screen("차량 상태", 0), screen("차내 신호", 1), screen("속도계", 2), screen("열차 정보", 3), screen("무전", 4)],
    floor: DECK,
    proof: Proof::Guess("같은 계열 차량의 일반 배치와 이 차의 앞유리 높이에서 어림. 실내 사진은 확인하지 못함"),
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
const FIRST: [Floor; 7] = coach([-9.35, 9.35], 9.07, -6.6, [-0.70, 0.14]);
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
                2..=4 => &FIRST,
                _ => &MIDDLE,
            },
        };
        i += 1;
    }
    rooms
};

/// 코끝에서 `d`, 높이 `y`인 겉면의 반너비.
fn wide(d: f64, y: f64) -> f64 {
    let (w, h, n) = (curve(&HALF, d), curve(&TOP, d) - BELT, curve(&FULL, d));
    w * js::pow(js::max(0., 1. - js::pow((y - BELT) / h, n)), 1. / n)
}
pub fn cab(m: &CoachMesh) {
    let z = |d: f64| TIP + d;
    let (black, grey, cream) = (rgb(0x1d1f21), rgb(0x3c4044), rgb(0xa8a496));
    let (dim, matt) = (indoor(0.17), finish(0.9, 0., 0.10, 1.));
    // 바닥과 옆벽, 천장
    for (a, b, w) in [(3.45, 4.40, 2.30), (4.40, 7.15, 2.62)] {
        m.box_(dim, rgb(0x343534), [0., DECK - 0.03, z((a + b) / 2.)], [w, 0.06, b - a]);
    }
    for s in SIDES {
        let wall: Vec<Vec<V>> = (0..=8).map(|i| 3.45 + 2.17 * i as f64 / 8.).map(|d| (0..=6).map(|k| DECK + 0.65 * k as f64 / 6.).map(|y| [s * (wide(d, y) - 0.06), y, z(d)]).collect()).collect();
        skin(m, dim, cream, &wall, |p| [0., p[1], p[2]]);
        let roof: Vec<Vec<V>> = (0..=4).map(|i| half_ring(4.82 + 0.80 * i as f64 / 4., s, 0.07)[22..].to_vec()).collect();
        skin(m, dim, rgb(0xbab7ab), &roof, |p| [0., 2.6, p[2]]);
        // 옆창 뒤의 기둥과 아래 손잡이
        let post = |d: f64, y: f64| [s * (wide(d, y) - 0.06), y, z(d)];
        m.quad(dim, cream, post(5.34, 2.70), post(5.62, 2.70), post(5.62, 3.34), post(5.34, 3.34), None, None, None);
        m.rod(STEEL, rgb(0x55585b), [s * 1.20, 2.62, z(4.55)], [s * 1.20, 2.62, z(5.2)], 0.014, 8., 0.014, true);
    }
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
    m.rod(finish(0.35, 0.05, 0.2, 1.), rgb(0xa81f1a), [0.10, 2.16, z(5.52)], [0.10, 2.52, z(5.52)], 0.062, 14., 0.055, true);
    m.rod(STEEL, black, [0.10, 2.52, z(5.52)], [0.10, 2.58, z(5.52)], 0.022, 8., 0.018, true);

    // 운전대: 무릎 자리를 비운 두 다리와 말굽 모양의 윗면
    m.box_(dim, grey, [0., 2.36, z(3.78)], [1.90, 0.62, 0.05]);
    for s in SIDES {
        m.housing(dim, grey, [s * 0.77, 2.38, z(4.12)], [0.42, 0.66, 0.70], 0.05, 'y', 3.);
        m.box_(matt, black, [s * 0.77, 2.10, z(4.12)], [0.40, 0.08, 0.66]);
        m.box_(dim, rgb(0x54585c), [s * 0.77, 2.42, z(4.477)], [0.32, 0.40, 0.008]);
    }
    let rim = |x: f64| 4.10 + 0.42 * js::pow(clamp((x.abs() - 0.36) / 0.26, 0., 1.), 0.6);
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
        // 화면: 꺼진 바탕과 스스로 빛나는 눈금
        let q = |u: f64, v: f64, out: f64| facet(k, u, v, out);
        m.quad(finish(0.12, 0., 0.5, 1.), rgb(0x0c1a20), q(0.09, 0.12, 0.004), q(0.91, 0.12, 0.004), q(0.91, 0.90, 0.004), q(0.09, 0.90, 0.004), None, None, None);
        let bar = |u0: f64, v0: f64, u1: f64, v1: f64, c: f64| m.quad(indoor(1.3), c, q(u0, v0, 0.0055), q(u1, v0, 0.0055), q(u1, v1, 0.0055), q(u0, v1, 0.0055), None, None, None);
        let (white, green, amber) = (rgb(0xbfd4d6), rgb(0x4fb477), rgb(0xd49a3a));
        match k {
            2 => {
                // 둥근 속도계
                let dial = |a: f64, r: f64| (0.5 + 0.40 * r * js::cos(a), 0.47 + 0.36 * r * js::sin(a) * 1.75);
                for i in 0..=30 {
                    let a = js::PI * (1.15 - 1.30 * i as f64 / 30.);
                    let ((u0, v0), (u1, v1)) = (dial(a, if i % 5 == 0 { 0.80 } else { 0.89 }), dial(a, 1.));
                    let t = 0.006;
                    m.quad(indoor(1.3), white, q(u0 - t, v0.min(0.89), 0.0055), q(u0 + t, v0.min(0.89), 0.0055), q(u1 + t, v1.min(0.89), 0.0055), q(u1 - t, v1.min(0.89), 0.0055), None, None, None);
                }
                bar(0.40, 0.20, 0.60, 0.36, green);
            }
            1 => {
                bar(0.30, 0.34, 0.70, 0.74, green);
                bar(0.16, 0.18, 0.84, 0.22, white);
            }
            _ => {
                for i in 0..4 {
                    let v = 0.24 + 0.15 * i as f64;
                    bar(0.15, v, 0.15 + 0.12 * (1 + (i * 7 + k) % 5) as f64, v + 0.045, if (i + k) % 3 == 0 { amber } else { white });
                }
            }
        }
    }
    // 시각표를 끼우는 판
    let desk = |x: f64, d: f64| [x, 2.756 + (LOW - 2.755) * clamp((rim(x) - d) / (rim(x) - far(x)), 0., 1.) + 0.004, z(d)];
    m.quad(indoor(0.30), rgb(0xd9d6ca), desk(-0.12, 4.07), desk(0.12, 4.07), desk(0.12, 3.90), desk(-0.12, 3.90), None, None, None);
    // 스위치와 표시등
    let tints = [0xc9c9c2, 0xc9c9c2, 0x3f8a55, 0xc9c9c2, 0xc99a2e, 0x8f2620, 0xc9c9c2];
    for s in SIDES {
        for i in 0..5 {
            for j in 0..3 {
                let p = desk(s * (0.66 + 0.065 * i as f64), 4.17 + 0.06 * j as f64);
                m.rod(matt, black, p, [p[0], p[1] + 0.006, p[2]], 0.017, 10., 0.017, true);
                m.rod(indoor(0.30), rgb(tints[(i * 3 + j * 2 + (s > 0.) as usize) % 7]), p, [p[0], p[1] + 0.015, p[2]], 0.011, 10., 0.010, true);
            }
        }
    }
    let lever = |x: f64, d: f64, h: f64, knob: f64, c: f64| {
        let p = desk(x, d);
        m.housing(matt, black, [p[0], p[1] + 0.008, p[2]], [0.09, 0.022, 0.19], 0.02, 'y', 3.);
        m.rod(STEEL, rgb(0xb5b7b8), p, [p[0], p[1] + h, p[2] + 0.03], 0.009, 8., 0.008, true);
        ellipsoid(m, dim, c, [p[0], p[1] + h + knob * 0.6, p[2] + 0.034], [knob, knob * 1.25, knob], 7);
    };
    // 오른쪽에 출력 손잡이와 그 뒤의 전후진, 왼쪽에 제동 손잡이
    lever(0.50, 4.16, 0.11, 0.026, black);
    lever(0.50, 4.38, 0.055, 0.015, rgb(0x8d8f90));
    lever(-0.50, 4.16, 0.10, 0.024, rgb(0x7d2620));
    let stop = desk(0.90, 4.40);
    m.rod(matt, rgb(0xc7a326), stop, [stop[0], stop[1] + 0.012, stop[2]], 0.036, 16., 0.034, true);
    m.rod(dim, rgb(0xb01c17), [stop[0], stop[1] + 0.01, stop[2]], [stop[0], stop[1] + 0.05, stop[2]], 0.022, 14., 0.028, true);
    // 송수화기와 선
    let hand = desk(-0.86, 4.43);
    m.housing(dim, black, [hand[0], hand[1] + 0.03, hand[2]], [0.20, 0.034, 0.045], 0.015, 'x', 3.);
    for s in SIDES {
        m.rod(dim, black, [hand[0] + s * 0.082, hand[1] + 0.03, hand[2]], [hand[0] + s * 0.082, hand[1] + 0.002, hand[2]], 0.024, 10., 0.027, true);
    }
    // 발판 페달
    m.quad(matt, black, [-0.26, 2.09, z(4.12)], [0.26, 2.09, z(4.12)], [0.26, 2.22, z(3.86)], [-0.26, 2.22, z(3.86)], None, None, None);

    // 기관사 의자와 벽에 접힌 보조 의자
    let (cloth, sit) = (rgb(0x26334a), z(4.80));
    m.rod(STEEL, black, [0., DECK, sit], [0., DECK + 0.05, sit], 0.24, 20., 0.22, true);
    m.rod(STEEL, rgb(0x6c6f72), [0., DECK + 0.05, sit], [0., DECK + 0.36, sit], 0.055, 14., 0.055, true);
    m.housing(dim, cloth, [0., DECK + 0.43, sit - 0.04], [0.50, 0.13, 0.50], 0.05, 'y', 3.);
    let shape = [[0.46, 0.22, 0.20], [0.66, 0.25, 0.225], [0.94, 0.235, 0.27], [1.06, 0.15, 0.295], [1.08, 0.13, 0.30], [1.24, 0.13, 0.32], [1.28, 0.10, 0.325]];
    let rows: Vec<Vec<V>> = shape
        .iter()
        .map(|[h, w, d]| {
            (0..=16)
                .map(|k| TAU * k as f64 / 16.)
                .map(|a| {
                    let r = |c: f64| c.signum() * js::pow(c.abs(), 0.55);
                    [w * r(js::cos(a)), DECK + h, sit + d + 0.055 * r(js::sin(a))]
                })
                .collect()
        })
        .collect();
    skin(m, dim, cloth, &rows, |p| [0., p[1], sit + 0.20 + (p[1] - DECK - 0.46) * 0.15]);
    for s in SIDES {
        m.housing(dim, black, [s * 0.30, DECK + 0.68, sit + 0.02], [0.055, 0.05, 0.34], 0.02, 'z', 3.);
        m.rod(STEEL, black, [s * 0.30, DECK + 0.66, sit + 0.16], [s * 0.26, DECK + 0.46, sit + 0.18], 0.014, 8., 0.014, true);
    }
    m.housing(dim, cloth, [-0.46, 2.62, z(5.55)], [0.40, 0.44, 0.07], 0.04, 'z', 3.);
    passenger(m, [0., DECK + 0.02, sit + 0.02], -1., rgb(0x27324b), rgb(0x1c1917));
}
