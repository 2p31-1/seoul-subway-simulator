//! 고속열차가 함께 쓰는 부품: 매끈한 겉, 대차, 의자, 앉은 사람, 집전장치.
use crate::js;
use crate::scene::passengers::settled;
use crate::train::geometry::*;
use crate::train::intercity::{cross, minus, normalize};
use crate::train::util::rgb;

/// 거침, 금속, 밝기, 셰이더의 갈래(shaders/glsl/express-body.glsl).
pub const fn finish(rough: f64, metal: f64, glow: f64, part: f64) -> Finish {
    Finish::new([rough, metal, glow, part])
}
pub const STEEL: Finish = finish(0.42, 0.72, 0., 0.);
pub const IRON: Finish = finish(0.62, 0.35, 0., 0.);
pub const RUBBERY: Finish = finish(0.82, 0.02, 0., 0.);
pub const COATED: Finish = finish(0.38, 0.06, 0., 0.);
pub const FRONT: Finish = finish(0.2, 0., 7.5, 2.);
pub const TAIL: Finish = finish(0.2, 0., 5., 3.);
/// 객실 안. 바깥 빛 대신 객실 등을 받는다.
pub const fn indoor(glow: f64) -> Finish {
    finish(0.6, 0.02, glow, 1.)
}

/// 간단한 모형의 객실 창. 유리의 거칠기와 금속은 셰이더가 정하므로 그 두 칸에 창의 밝기를 적는다.
/// `front`는 정면에서 본 객실의 몫(ITX-새마을이 1), `side`는 비스듬히 볼 때 창을 채우는 창틀 안쪽의 밝기다.
/// 두 값은 옆면과 20도쯤으로 본 두 모형의 그림을 낮과 밤에 재어 창 전체의 평균이 맞게 정했다. 정면의 몫은 따로 재지 않았다.
/// 마음과 SRT는 그 각도의 그림이 없어 같은 유리의 무궁화와 산천에서 옮긴 추정이다.
/// `glow`는 등이 켜졌는지만 알린다. 4/32를 넘기면 차체와 따로 그려진다.
pub const fn far_pane(front: f64, side: f64, glow: f64, part: f64) -> Finish {
    finish(side, front, glow, part)
}

const FRAME: f64 = rgb(0x4b4a47);
const DARK: f64 = rgb(0x1d1e1f);
const TREAD: f64 = rgb(0x8f8d88);
const RUSTY: f64 = rgb(0x5b4a3c);
const SILVER: f64 = rgb(0xb3b2ad);

/// 앞에서 뒤로 이어지는 단면들을 매끈한 면으로 잇는다. 면은 `axis`에서 멀어지는 쪽을 본다.
pub fn skin(m: &CoachMesh, f: Finish, color: f64, rows: &[Vec<V>], axis: impl Fn(V) -> V) {
    let (n, w) = (rows.len(), rows[0].len());
    let normal = |i: usize, j: usize| {
        let p = rows[i][j];
        let across = minus(rows[i][(j + 1).min(w - 1)], rows[i][j.saturating_sub(1)]);
        let along = minus(rows[(i + 1).min(n - 1)][j], rows[i.saturating_sub(1)][j]);
        let v = normalize(cross(across, along));
        let out = minus(p, axis(p));
        if v[0] * out[0] + v[1] * out[1] + v[2] * out[2] < 0. { v.map(|c| -c) } else { v }
    };
    let normals: Vec<Vec<V>> = (0..n).map(|i| (0..w).map(|j| normal(i, j)).collect()).collect();
    for i in 0..n - 1 {
        for j in 0..w - 1 {
            let at = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)];
            let mut p = at.map(|(i, j)| rows[i][j]);
            let mut q = at.map(|(i, j)| normals[i][j]);
            let face = cross(minus(p[2], p[0]), minus(p[3], p[1]));
            let sum: f64 = (0..3).map(|k| face[k] * (q[0][k] + q[2][k])).sum();
            if sum < 0. {
                p.reverse();
                q.reverse();
            }
            m.quad(f, color, p[0], p[1], p[2], p[3], None, Some(&q), None);
        }
    }
}
pub fn ellipsoid(m: &CoachMesh, f: Finish, color: f64, [x, y, z]: V, [a, b, c]: V, n: usize) {
    let rows: Vec<Vec<V>> = (0..=n)
        .map(|i| {
            let t = js::PI * i as f64 / n as f64;
            let ring = |j: usize| {
                let u = TAU * j as f64 / (n * 2) as f64;
                [x + a * js::sin(t) * js::cos(u), y + b * js::cos(t), z + c * js::sin(t) * js::sin(u)]
            };
            (0..=n * 2).map(ring).collect()
        })
        .collect();
    skin(m, f, color, &rows, |_| [x, y, z]);
}
/// 세로로 감긴 스프링.
fn coil(m: &CoachMesh, [x, y, z]: V, r: f64, height: f64, turns: f64) {
    let n = (turns * 9.) as usize;
    let at = |i: usize| {
        let t = i as f64 / n as f64;
        let a = TAU * turns * t;
        [x + r * js::cos(a), y + height * t, z + r * js::sin(a)]
    };
    m.tube(IRON, DARK, &(0..=n).map(at).collect::<Vec<_>>(), 0.021, 5., false);
}
/// 유압 댐퍼: 굵은 통과 가는 봉, 양끝의 고무.
fn damper(m: &CoachMesh, a: V, b: V, r: f64) {
    let c = along(a, b, 0.58);
    m.rod(IRON, rgb(0x8b8a84), a, c, r, 12., r, true);
    m.rod(IRON, rgb(0xaaa9a2), c, b, r * 0.62, 10., r * 0.62, true);
    for p in [a, b] {
        m.rod(RUBBERY, DARK, [p[0] - 0.045, p[1], p[2]], [p[0] + 0.045, p[1], p[2]], r * 1.25, 10., r * 1.25, true);
    }
}
/// 바퀴의 반지름과 대차 가운데에서 축까지의 거리.
pub const WHEEL: f64 = 0.46;
pub const AXLE: f64 = 1.5;
/// 축 하나와 바퀴 둘. 축의 가운데가 (0, y, z)다.
pub fn wheelset(m: &CoachMesh, y: f64, z: f64, powered: bool) {
    const R: f64 = WHEEL;
    m.rod(STEEL, FRAME, [-0.72, y, z], [0.72, y, z], 0.085, 12., 0.085, true);
    for s in SIDES {
        // 답면, 테두리, 얇은 디스크, 바퀴통
        m.rod(STEEL, TREAD, [s * 0.685, y, z], [s * 0.812, y, z], R, 32., R, true);
        m.rod(STEEL, TREAD, [s * 0.655, y, z], [s * 0.687, y, z], R + 0.028, 32., R + 0.028, true);
        m.rod(IRON, RUSTY, [s * 0.812, y, z], [s * 0.822, y, z], R - 0.055, 28., R - 0.075, true);
        m.rod(IRON, FRAME, [s * 0.82, y, z], [s * 0.90, y, z], 0.13, 14., 0.115, true);
        // 도는 것이 보이게 하는 디스크의 당김 구멍
        for k in 0..2 {
            let a = js::PI * k as f64;
            let p = [s * 0.822, y + 0.25 * js::cos(a), z + 0.25 * js::sin(a)];
            m.rod(IRON, DARK, p, [s * 0.8235, p[1], p[2]], 0.026, 10., 0.026, true);
        }
    }
    if !powered {
        // 축마다 제동 원판 넷
        for x in [-0.45, -0.17, 0.17, 0.45] {
            m.rod(STEEL, TREAD, [x - 0.04, y, z], [x + 0.04, y, z], 0.32, 20., 0.32, true);
        }
    }
}
/// 축간 거리 3 m, 바퀴 지름 0.92 m의 대차. `joint`면 두 차가 함께 얹히는 관절 대차다.
/// 여기에는 틀과 스프링만 있고, 구르는 바퀴는 `wheelset`이다.
pub fn truck(m: &CoachMesh, z: f64, joint: bool, powered: bool) {
    const R: f64 = WHEEL;
    for d in SIDES {
        let axle = z + d * AXLE;
        for s in SIDES {
            // 축상과 그 위의 스프링 둘
            m.housing(IRON, FRAME, [s * 1.0, R, axle], [0.24, 0.29, 0.36], 0.07, 'x', 3.);
            m.rod(IRON, FRAME, [s * 1.11, R, axle], [s * 1.165, R, axle], 0.118, 16., 0.105, true);
            for k in 0..6 {
                let a = TAU * k as f64 / 6.;
                let p = [s * 1.165, R + 0.078 * js::cos(a), axle + 0.078 * js::sin(a)];
                m.rod(STEEL, SILVER, p, [s * 1.18, p[1], p[2]], 0.013, 6., 0.013, true);
            }
            coil(m, [s * 1.0, R + 0.16, axle], 0.098, 0.25, 4.);
            m.rod(IRON, FRAME, [s * 1.0, R + 0.41, axle], [s * 1.0, R + 0.47, axle], 0.135, 12., 0.135, true);
            // 축상을 틀에 잇는 팔
            m.rod(IRON, FRAME, [s * 1.0, R + 0.03, axle - d * 0.17], [s * 1.0, R + 0.09, axle - d * 0.62], 0.058, 8., 0.075, true);
            damper(m, [s * 1.17, R + 0.03, axle + d * 0.20], [s * 1.17, R + 0.42, axle + d * 0.27], 0.036);
            // 답면 제동 자
            m.housing(IRON, RUSTY, [s * 0.75, R + 0.03, axle - d * (R + 0.075)], [0.13, 0.34, 0.09], 0.03, 'x', 2.);
            m.rod(IRON, FRAME, [s * 0.75, R + 0.06, axle - d * (R + 0.11)], [s * 0.75, R + 0.30, axle - d * (R + 0.30)], 0.03, 6., 0.03, true);
        }
        if powered {
            m.housing(IRON, FRAME, [0., R + 0.14, axle - d * 0.42], [1.05, 0.52, 0.62], 0.12, 'x', 3.);
        }
    }
    for s in SIDES {
        // 옆틀: 가운데가 낮은 상자 보
        let side = [[-1.72, 0.80], [-1.2, 0.86], [-0.72, 0.74], [-0.42, 0.60], [0.42, 0.60], [0.72, 0.74], [1.2, 0.86], [1.72, 0.80]];
        for k in side.windows(2) {
            let [[a, p], [b, q]] = [k[0], k[1]];
            let e = |x: f64| [[x, p + 0.09, z + a], [x, p - 0.09, z + a], [x, q - 0.09, z + b], [x, q + 0.09, z + b]];
            let (l, r) = (e(s * 0.925), e(s * 1.085));
            m.loft(IRON, FRAME, &l, &r, true);
            for f in [l, r] {
                m.quad(IRON, FRAME, f[0], f[1], f[2], f[3], None, None, None);
            }
        }
        m.rod(IRON, FRAME, [s * 0.2, 0.62, z - 0.24], [s * 1.0, 0.62, z - 0.24], 0.085, 10., 0.085, true);
        m.rod(IRON, FRAME, [s * 0.2, 0.62, z + 0.24], [s * 1.0, 0.62, z + 0.24], 0.085, 10., 0.085, true);
        if joint {
            // 두 차 사이의 큰 공기 스프링과 그 앞의 긴 댐퍼
            m.rod(STEEL, rgb(0x8f8d86), [s * 1.02, 0.72, z], [s * 1.02, 0.79, z], 0.27, 22., 0.345, true);
            m.rod(STEEL, rgb(0x93918a), [s * 1.02, 0.79, z], [s * 1.02, 1.0, z], 0.345, 22., 0.345, true);
            m.rod(STEEL, rgb(0x8f8d86), [s * 1.02, 1.0, z], [s * 1.02, 1.09, z], 0.345, 22., 0.22, true);
            // 스프링 위의 받침 기둥과, 차체에서 댐퍼 쪽으로 내려오는 구멍 뚫린 판
            m.rod(STEEL, rgb(0x6f6c66), [s * 1.02, 1.09, z], [s * 1.02, 1.14, z], 0.30, 22., 0.26, true);
            m.box_(STEEL, rgb(0x716e68), [s * 1.235, 1.54, z], [0.05, 0.82, 0.13]);
            for d in SIDES {
                let plate = |u: f64, y: f64, x: f64| [s * x, y, z + d * u];
                for x in [1.375, 1.395] {
                    m.quad(IRON, rgb(0x98968f), plate(0.80, 0.86, x), plate(1.10, 0.86, x), plate(0.98, 0.36, x), plate(0.86, 0.36, x), None, None, None);
                }
                for (u, w) in [([0.80, 0.86], [0.86, 0.36]), ([0.98, 0.36], [1.10, 0.86])] {
                    m.quad(IRON, rgb(0x7f7d77), plate(u[0], u[1], 1.375), plate(u[0], u[1], 1.395), plate(w[0], w[1], 1.395), plate(w[0], w[1], 1.375), None, None, None);
                }
                for (u, y, r) in [(0.95, 0.72, 0.034), (0.92, 0.46, 0.022)] {
                    m.rod(RUBBERY, DARK, plate(u, y, 1.39), plate(u, y, 1.397), r, 12., r, true);
                }
                m.box_(IRON, FRAME, [s * 1.27, 0.66, z + d * 0.73], [0.20, 0.17, 0.07]);
            }
            damper(m, [s * 1.34, 0.63, z - 0.70], [s * 1.34, 0.63, z + 0.70], 0.062);
            damper(m, [s * 1.29, 0.40, z - 0.88], [s * 1.29, 0.42, z + 0.10], 0.058);
            // 아래 댐퍼의 안쪽 끝을 무는 받침. 옆틀에서 내려온다.
            for w in [-1., 1.] {
                m.box_(IRON, FRAME, [s * 1.29 + w * 0.062, 0.50, z + 0.10], [0.022, 0.26, 0.13]);
            }
            m.box_(IRON, FRAME, [s * 1.21, 0.62, z + 0.10], [0.27, 0.07, 0.15]);
        } else {
            for d in SIDES {
                coil(m, [s * 1.0, 0.70, z + d * 0.22], 0.115, 0.34, 4.);
            }
            damper(m, [s * 1.27, 0.72, z - 0.55], [s * 1.27, 0.76, z + 0.66], 0.06);
            damper(m, [s * 1.2, 0.44, z + 0.05], [s * 1.2, 1.0, z + 0.05], 0.045);
        }
        // 공기 호스
        for d in SIDES {
            let hose = [[s * 1.05, 0.82, z + d * 0.62], [s * 1.16, 0.60, z + d * 0.78], [s * 1.13, 0.56, z + d * 1.02], [s * 1.02, 0.80, z + d * 1.16]];
            m.tube(RUBBERY, DARK, &hose, 0.017, 5., false);
        }
    }
}

/// 앉은 자리 하나. `x`는 자리 가운데, `f`는 등받이가 보는 쪽(-1이면 앞).
pub fn seat(m: &CoachMesh, [x, y, z]: V, f: f64, cloth: f64, wide: f64) {
    let lean = |h: f64| z - f * (0.17 + (h - 0.40) * 0.27);
    // 등받이: 아래에서 위로 기울고 위가 조금 좁다.
    let rows: Vec<Vec<V>> = [0.34, 0.60, 0.92, 1.12, 1.19]
        .into_iter()
        .map(|h| {
            let half = wide * if h > 1.0 { 0.42 } else { 0.485 };
            let thick = if h > 1.15 { 0.03 } else { 0.065 };
            let c = lean(h);
            [[-half, thick * 0.4], [-half * 0.9, thick], [half * 0.9, thick], [half, thick * 0.4], [half, -thick * 0.6], [half * 0.9, -thick], [-half * 0.9, -thick], [-half, -thick * 0.6], [-half, thick * 0.4]]
                .into_iter()
                .map(|[u, v]| [x + u, y + h, c + v])
                .collect()
        })
        .collect();
    skin(m, indoor(0.44), cloth, &rows, |p| [x, p[1] - 0.05, lean(p[1] - y)]);
    seat_cushion(m, [x, y, z], f, cloth, wide);
    // 흰 머리 덮개
    m.box_(indoor(0.55), rgb(0xe4e0d6), [x, y + 1.10, lean(1.10)], [wide * 0.62, 0.19, 0.142]);
    seat_frame(m, [x, y, z], f, wide);
}
// KTX 본형은 등받이와 덮개만 따로 만들고 좌판, 팔걸이와 받침은 함께 쓴다.
pub(super) fn seat_cushion(m: &CoachMesh, [x, y, z]: V, f: f64, cloth: f64, wide: f64) {
    m.housing(indoor(0.44), cloth, [x, y + 0.40, z + f * 0.07], [wide * 0.96, 0.13, 0.48], 0.05, 'y', 2.);
}
pub(super) fn seat_frame(m: &CoachMesh, [x, y, z]: V, f: f64, wide: f64) {
    let lean = |h: f64| z - f * (0.17 + (h - 0.40) * 0.27);
    // 등 뒤의 플라스틱 받침과 접힌 탁자
    m.box_(indoor(0.42), rgb(0x9da2a3), [x, y + 0.56, lean(0.56) - f * 0.075], [wide * 0.86, 0.36, 0.028]);
    for s in SIDES {
        m.box_(indoor(0.45), rgb(0xb4b9ba), [x + s * wide * 0.5, y + 0.60, z + f * 0.05], [0.05, 0.045, 0.40]);
        m.box_(indoor(0.4), rgb(0x8b9091), [x + s * wide * 0.5, y + 0.46, z - f * 0.06], [0.034, 0.25, 0.08]);
    }
    m.box_(indoor(0.32), rgb(0x73787a), [x, y + 0.17, z], [0.07, 0.34, 0.32]);
}
/// 의자에 앉은 승객. 역과 전동차의 승객과 같은 몸이고 자리마다 다른 사람이다.
/// 원점은 엉덩이 밑의 바닥, `f`는 보는 쪽(z)이며 겉옷과 머리 색만 받는다.
/// 밖을 보는 사람은 창이 있는 쪽에 앉힌다. 몸의 왼쪽이 차의 `f`쪽이다.
pub fn passenger(m: &CoachMesh, at: V, f: f64, coat: f64, hair: f64) {
    let first = ((at[0] * 37.3 + at[1] * 5.1 + at[2] * 91.7).abs() * 10.) as usize;
    let fits = |who: &usize| match settled::gaze(who % settled::KINDS) {
        settled::Gaze::Out(side) => f64::from(side) * f * at[0] > 0.,
        _ => true,
    };
    let who = (first..first + settled::KINDS).find(fits).unwrap_or(first);
    settle(m, settled::settled(who), at, f, coat, hair);
}
/// 운전실에 앉아 앞을 보는 기관사. `hands`는 운전대에 얹은 왼손과 오른손 손목의 자리(차의 좌표)다.
/// 직접 운전할 때 숨길 수 있게 `Car::driver`에 따로 담는다.
pub fn driver(m: &CoachMesh, at: V, f: f64, coat: f64, hair: f64, hands: [V; 2]) {
    let own = hands.map(|h| [f * (h[0] - at[0]), h[1] - at[1], f * (h[2] - at[2])]);
    settle(m, &settled::at_controls(own), at, f, coat, hair);
}
fn settle(m: &CoachMesh, who: &settled::Settled, [x, y, z]: V, f: f64, coat: f64, hair: f64) {
    let mut paint = who.paint;
    paint[settled::COAT] = linear(coat);
    paint[settled::HAIR] = linear(hair);
    let corner = |p: &settled::Point| {
        let ([u, v, w], [a, b, c]) = (p.at, p.normal);
        [[x + f * u, y + v, z + f * w], [f * a, b, f * c], std::array::from_fn(|k| p.shade[k] * paint[p.zone][k])]
    };
    // 옷과 머리카락은 빛을 흩고 살갗만 조금 번들거린다.
    let bare = |t: &[u32]| t.iter().all(|i| who.points[*i as usize].zone == settled::SKIN);
    let (skin, cloth): (Vec<&[u32]>, Vec<&[u32]>) = who.indices.chunks_exact(3).partition(|t| bare(t));
    for (rough, faces) in [(0.55, skin), (0.88, cloth)] {
        // 쓰는 점만 옮긴다.
        let mut place = vec![u32::MAX; who.points.len()];
        let mut used = vec![];
        let indices: Vec<u32> = faces
            .concat()
            .into_iter()
            .map(|i| {
                let to = &mut place[i as usize];
                if *to == u32::MAX {
                    *to = used.len() as u32;
                    used.push(corner(&who.points[i as usize]));
                }
                *to
            })
            .collect();
        m.moulded(finish(rough, 0., 0.42, 1.), used.into_iter(), &indices);
    }
}
/// 외팔 집전장치. 바탕틀은 `base`, 전차선은 4.6 m다(scene/catenary.rs와 같은 값).
pub fn pantograph(m: &CoachMesh, z: f64, dir: f64, base: f64) {
    mast(m, [z, base]);
    for k in 0..3 {
        arm(m, k, [z, base], dir, [0.; 3]);
    }
}
const WIRE: f64 = 4.6;
/// 편 집전장치의 세 마디: 아래팔의 밑, 무릎, 습판 받침.
pub fn hinges([z, base]: UV, dir: f64) -> [V; 3] {
    [[0., base + 0.27, z - dir * 0.42], [0., (base + WIRE) * 0.5 + 0.10, z + dir * 0.78], [0., WIRE - 0.10, z - dir * 0.32]]
}
/// 지붕에 붙은 애자와 바탕틀.
pub fn mast(m: &CoachMesh, [z, base]: UV) {
    let red = rgb(0x6d3b2a);
    for s in SIDES {
        for d in SIDES {
            // 갓이 여럿인 애자
            let p = [s * 0.42, z + d * 0.62];
            for k in 0..4 {
                let h = base + 0.02 + 0.05 * k as f64;
                m.rod(COATED, red, [p[0], h, p[1]], [p[0], h + 0.028, p[1]], 0.075, 12., 0.045, true);
            }
        }
        m.rod(STEEL, FRAME, [s * 0.42, base + 0.24, z - 0.75], [s * 0.42, base + 0.24, z + 0.75], 0.028, 8., 0.028, true);
        m.rod(STEEL, FRAME, [-0.42, base + 0.24, z + s * 0.62], [0.42, base + 0.24, z + s * 0.62], 0.028, 8., 0.028, true);
    }
}
/// 집전장치의 움직이는 마디 `k`(아래팔, 위팔, 습판). 좌표에서 `from`을 뺀다.
pub fn arm(m: &CoachMesh, k: usize, [z, base]: UV, dir: f64, from: V) {
    let put = |p: V| minus(p, from);
    let at = |x: f64, y: f64, d: f64| put([x, y, z + dir * d]);
    let wire = WIRE;
    let [low, knee, head] = hinges([z, base], dir);
    match k {
        0 => {
            m.rod(STEEL, FRAME, put(low), put(knee), 0.048, 10., 0.040, true);
            m.rod(STEEL, FRAME, at(0.10, base + 0.27, -0.16), at(0.03, knee[1] - 0.06, 0.74), 0.018, 7., 0.018, true);
        }
        1 => {
            for s in SIDES {
                m.rod(STEEL, FRAME, put([s * 0.05, knee[1], knee[2]]), put([s * 0.26, head[1], head[2]]), 0.024, 8., 0.018, true);
            }
        }
        _ => {
            for s in SIDES {
                // 휜 뿔과 습판 둘
                let q = |x: f64, y: f64| at(x, wire + y, -0.32 + s * 0.19);
                m.rod(STEEL, rgb(0x2e2d2c), q(-0.52, -0.018), q(0.52, -0.018), 0.018, 8., 0.018, true);
                for e in SIDES {
                    m.tube(STEEL, rgb(0x8a8781), &[q(e * 0.52, -0.018), q(e * 0.68, -0.035), q(e * 0.79, -0.10), q(e * 0.84, -0.20)], 0.015, 7., false);
                }
                m.rod(STEEL, FRAME, at(s * 0.30, wire - 0.09, -0.51), at(s * 0.30, wire - 0.09, -0.13), 0.013, 6., 0.013, true);
            }
            m.rod(STEEL, FRAME, at(-0.32, wire - 0.09, -0.32), at(0.32, wire - 0.09, -0.32), 0.017, 8., 0.017, true);
        }
    }
}
