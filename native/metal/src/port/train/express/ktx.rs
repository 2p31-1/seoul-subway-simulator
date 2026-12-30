//! KTX(2004년, 20량). 동력차 둘, 동력 장치가 있는 끝 객차 둘, 관절 대차로 이은 객차 열여섯.
//!
//! 편성 388 m, 동력차 연결면 간격 22.7 m와 너비 2.814 m, 객차 간격 18.7 m, 너비 2.904 m. 축간 거리는 3 m로 추정.
//! 나머지 자리는 서울역에서 옆으로 찍은 사진의 길이 비로 읽었다(docs/express-trains.md).
//! 서울발 133열차의 rts-009·012·015·020·022·024·025·031·034~036과 부산발 158열차의 rtb-029·032·036·039가 기준이다.
//! https://railtravelstation.com/korea-train-express-ktx-133-seoul-to-busan-by-gyeongbu-ktx-line-ktx-i-tgv-k-train/
//! https://railtravelstation.com/korea-train-express-ktx-158-busan-to-seoul-by-gyeongbu-ktx-line-ktx-i-tgv-k-train/
//! https://commons.wikimedia.org/wiki/File:Korail_KTX-I%2C_Guro_%2820240403b%29_%2854219627407%29.jpg
//! 도장의 경계, 이음선, 창 구멍은 shaders/glsl/express*.glsl이 같은 좌표로 그린다.
use super::finishes::{Stock as Decor, Surface as Skin};
use super::ktx_cab::{CAB, ROOMS, cab};
use super::parts::*;
use super::rig::{CarPlan, Curve, Rig, Signal, Spec, guess, source};
use super::{Shapes, Style};
use crate::js;
use crate::train::geometry::*;
use crate::train::intercity::emblem;
use crate::train::util::rgb;

pub(super) mod far;
mod saloon;
mod shell;

pub(super) const TIP: f64 = -11.35;
const REAR: f64 = 11.23;
const ROOF: f64 = rgb(0x9a9994);
const DARK: f64 = rgb(0x17181a);
const SILVER: f64 = rgb(0xb9b8b2);
const TEAL: f64 = rgb(0x2a5450);

const fn power(turned: bool) -> CarPlan {
    CarPlan { name: "동력차", faces: [-11.35, 11.35], bogies: [TIP + 5.64, TIP + 19.86], shared: [false; 2], driven: 4, floor: 2.04, turned }
}
const fn end(turned: bool) -> CarPlan {
    CarPlan { name: "동력 객차", faces: [-10.85, 10.85], bogies: [-7.93, 10.85], shared: [false, true], driven: 2, floor: 1.06, turned }
}
const fn trailer(name: &'static str, turned: bool) -> CarPlan {
    CarPlan { name, faces: [-9.35, 9.35], bogies: [-9.35, 9.35], shared: [true; 2], driven: 0, floor: 1.06, turned }
}
const CARS: [CarPlan; 20] = {
    let mut cars = [trailer("일반실", false); 20];
    let mut i = 0;
    while i < 20 {
        cars[i] = match i {
            0 | 19 => power(i > 9),
            1 | 18 => end(i > 9),
            2..=4 => trailer("특실", false),
            _ => trailer("일반실", i > 9),
        };
        i += 1;
    }
    cars
};
/// 견인력은 낮은 속도에서 일정하고, 출력에 닿은 뒤에는 속도에 반비례한다.
const TRACTION: Curve = &[[0., 385.], [126., 385.], [150., 325.4], [175., 278.9], [200., 244.], [225., 216.9], [250., 195.2], [275., 177.5], [300., 162.7]];
const BRAKING: Curve = &[[0., 0.95], [160., 0.85], [200., 0.7], [300., 0.5]];
const WIKI: &str = "영문 위키백과 KTX-I";
const KORAIL: &str = "한국철도공사 영문 차량 안내";
const SPEC: Spec = Spec {
    name: "KTX",
    cars: &CARS,
    width: source(2.904, WIKI),
    height: source(4.10, WIKI),
    axle_base: guess(3.0, "같은 계열 차량의 값과 사진의 비율"),
    wheel: guess(0.92, "같은 계열 차량의 값과 사진의 비율"),
    weight: source(701.1, KORAIL),
    seats: source(955, KORAIL),
    top_speed: source(305., WIKI),
    power: source(13_560., WIKI),
    traction: guess(TRACTION, "기동 견인력 385 kN과 출력 13,560 kW에서 계산. 곡선의 모양은 추정"),
    braking: guess(BRAKING, "300 km/h에서 비상 제동 거리 3,300 m인 것보다 약하게 어림"),
    start_acceleration: source(0.47, WIKI),
    emergency_deceleration: source(1.04, WIKI),
    electric_brake: source("회생과 저항", WIKI),
    supply: source("교류 25 kV 60 Hz", WIKI),
    signals: source(&[Signal::Ats, Signal::Atp, Signal::Tvm], WIKI),
    pantographs: guess(2, "동력차마다 하나. 사진"),
};
pub const RIG: Rig = Rig { spec: &SPEC, cab: Some(&CAB), rooms: &ROOMS };

/// 점 사이를 넘치지 않게 부드럽게 잇는다.
pub(super) fn curve(knots: &[[f64; 2]], d: f64) -> f64 {
    let n = knots.len();
    if d <= knots[0][0] {
        return knots[0][1];
    }
    if d >= knots[n - 1][0] {
        return knots[n - 1][1];
    }
    let i = knots.iter().position(|k| k[0] > d).unwrap() - 1;
    let slope = |i: usize| (knots[i + 1][1] - knots[i][1]) / (knots[i + 1][0] - knots[i][0]);
    let tangent = |i: usize| {
        if i == 0 {
            return slope(0);
        }
        if i == n - 1 {
            return slope(n - 2);
        }
        let (a, b) = (slope(i - 1), slope(i));
        if a * b <= 0. { 0. } else { 2. * a * b / (a + b) }
    };
    let h = knots[i + 1][0] - knots[i][0];
    let t = (d - knots[i][0]) / h;
    let (a, b) = (knots[i][1], knots[i + 1][1]);
    let (p, q) = (tangent(i) * h, tangent(i + 1) * h);
    let (t2, t3) = (t * t, t * t * t);
    a * (2. * t3 - 3. * t2 + 1.) + p * (t3 - 2. * t2 + t) + b * (3. * t2 - 2. * t3) + q * (t3 - t2)
}
pub(super) const HALF: [[f64; 2]; 12] = [
    [0., 0.02], [0.04, 0.25], [0.12, 0.43], [0.25, 0.61], [0.5, 0.83], [0.8, 0.995], [1.2, 1.14], [1.75, 1.262], [2.7, 1.355], [4.3, 1.402], [5.5, 1.407], [23., 1.407],
];
pub(super) const TOP: [[f64; 2]; 15] = [
    [0., 1.07], [0.04, 1.15], [0.12, 1.21], [0.25, 1.25], [0.5, 1.35], [0.8, 1.48], [1.2, 1.67], [1.75, 1.965], [2.3, 2.275], [2.72, 2.515], [3.3, 2.84], [4.4, 3.50], [5.6, 3.93], [7., 4.05], [23., 4.08],
];
const LOW: [[f64; 2]; 9] = [[0., 0.99], [0.04, 0.89], [0.12, 0.79], [0.25, 0.70], [0.5, 0.57], [0.8, 0.46], [1.2, 0.38], [1.75, 0.32], [3., 0.28]];
pub(super) const FULL: [[f64; 2]; 6] = [[0., 2.1], [1.75, 2.25], [2.7, 2.5], [4., 3.3], [6., 4.4], [23., 4.6]];
pub(super) const BELT: f64 = 1.02;

/// 코끝에서 `d`인 단면의 한쪽. 아래 가운데에서 허리를 지나 지붕 가운데로 간다.
pub(super) fn half_ring(d: f64, s: f64, inset: f64) -> Vec<V> {
    let (w, top, low, n) = (curve(&HALF, d) - inset, curve(&TOP, d) - inset, curve(&LOW, d) + inset, curve(&FULL, d));
    let under = mix(2.2, 6., clamp(d / 3., 0., 1.));
    let point = |a: f64, h: f64, n: f64| [s * w * js::pow(js::cos(a).abs(), 2. / n), BELT + h * js::pow(js::sin(a), 2. / n), TIP + d];
    let lower = (0..8).map(|k| point(js::PI / 2. * (1. - k as f64 / 8.), low - BELT, under));
    let upper = (0..=30).map(|k| point(js::PI / 2. * k as f64 / 30., top - BELT, n));
    lower.chain(upper).collect()
}
/// 앞에서 본 자리 (x, y)에서 겉까지의 깊이 d.
fn depth(x: f64, y: f64) -> f64 {
    let outside = |d: f64| {
        let (w, h, n) = (curve(&HALF, d), curve(&TOP, d) - BELT, curve(&FULL, d));
        js::pow((x / w).abs(), n) + js::pow(((y - BELT) / h).max(0.), n) > 1.
    };
    let (mut a, mut b) = (0., 8.);
    for _ in 0..40 {
        let c = (a + b) / 2.;
        if outside(c) { a = c } else { b = c }
    }
    b
}
fn front(x: f64, y: f64, out: f64) -> V {
    [x, y + out * 0.45, TIP + depth(x, y) - out]
}
// 옆면에서 보는 잠금쇠·번호판은 같은 초타원의 바깥에 붙인다. d는 코끝에서 뒤로 잰 거리다.
fn power_side(s: f64, d: f64, y: f64, out: f64) -> V {
    let (w, h, n) = (curve(&HALF, d), curve(&TOP, d) - BELT, curve(&FULL, d));
    let x = w * js::pow((1. - js::pow((y - BELT) / h, n)).max(0.), 1. / n);
    [s * (x + out), y, TIP + d]
}

// rts-012·015(033), rtb-029(030)와 구로 #27573(042). 덮개 크기와 높이는 기존 판금 이음선에 맞췄다.
// 033의 승무원문은 약 171 px, 손잡이 홈은 약 128 px. 홈은 위아래 받침을 포함해 1.60 m로 추정했다.
fn power_fittings(m: &CoachMesh, s: f64) {
    let side = |d, y, out| power_side(s, d, y, out);
    for d in [6.21, 7.17] {
        let at = |y| [s * 1.448, y, TIP + d];
        // 윗부분에서 차체가 안으로 좁아진다. 손잡이는 곧게, 매입 홈은 판을 따라 붙인다.
        for i in 0..8 {
            let a = 1.05 + 0.20 * i as f64;
            let wall = |u: f64, y: f64| side(d - s * u, y, 0.004);
            m.sheet(RUBBERY, rgb(0x2c2b27), &wall, -0.059, a, 0.059, a + 0.2, None);
        }
        m.rod(STEEL, SILVER, at(1.091), at(2.609), 0.017, 8., 0.017, true);
        for y in [1.091, 2.609] {
            m.rod(STEEL, rgb(0x72726c), side(d, y, -0.007), at(y), 0.033, 8., 0.023, true);
        }
    }
    // 검은 매입부, 크롬 손잡이와 잠금핀. 여러 편성에서 같은 위치에 보이는 하단 작은 구멍도 분리한다.
    for (d, y, w, h) in [(6.72, 1.285, 0.193, 0.11), (1.38, 1.165, 0.085, 0.045), (3.385, 1.39, 0.055, 0.117)] {
        let face = |u: f64, v: f64| side(d - s * u, y + v, 0.005);
        m.round(RUBBERY, DARK, &face, 0., 0., w, h, 0.012, 2.);
        // 작은 두 개는 굽은 판금면에 놓인다.
        if d > 6. {
            m.box_(STEEL, SILVER, side(d, y - 0.013, 0.012), [0.018, 0.029, 0.154]);
        } else {
            m.rod(STEEL, SILVER, side(d - 0.008, y, 0.003), side(d - 0.008, y, 0.013), 0.011, 8., 0.011, true);
        }
    }
    // 점검구의 두 쌍 경첩과 하단 배수구.
    for y in [1.33, 1.90] {
        for d in [2.38, 2.46] {
            m.rod(STEEL, rgb(0x85837b), side(d, y, 0.004), side(d + 0.05, y, 0.004), 0.011, 6., 0.011, true);
        }
    }
    m.rod(STEEL, rgb(0x777875), side(4.72, 1.045, -0.004), side(4.72, 1.045, 0.006), 0.055, 12., 0.054, true);
    m.rod(RUBBERY, DARK, side(4.72, 1.045, 0.005), side(4.72, 1.045, 0.01), 0.038, 12., 0.038, true);
    m.box_(STEEL, rgb(0xb2a890), [s * 1.406, 0.948, TIP + 6.71], [0.025, 0.082, 0.66]);
    // 옆면 골판의 윗단과 아랫단. 셰이더의 골 간격과 오염은 그대로 둔다.
    for y in [1.62, 2.70] {
        let mut previous = side(7.36, y, 0.007);
        for d in [8.4, 11., 14., 17., 17.58] {
            let next = side(d, y, 0.007);
            m.rod(STEEL, rgb(0x81817b), previous, next, 0.012, 6., 0.012, false);
            previous = next;
        }
    }
    // 앞창 하단 흡기구. 창 구멍의 하단(y = 2.70 − 0.05 |x|) 바로 아래에 5칸씩 둔다.
    let vent = |x: f64, h| front(s * x, 2.70 - 0.05 * x - h, 0.008);
    for i in 0..5 {
        let a = 0.025 + 0.20 * i as f64;
        let q = |x| [vent(x, 0.012), vent(x, 0.081)];
        let ends = [q(a), q(a + 0.19)];
        m.loft(RUBBERY, DARK, &ends[0], &ends[1], false);
        m.rod(COATED, rgb(0x878887), ends[0][0], ends[0][1], 0.008, 5., 0.008, false);
    }
}
fn axis(p: V) -> V {
    [0., js::min(p[1], 1.6) * 0.5 + 0.8, js::max(p[2], TIP + 2.4)]
}
fn stations(from: f64, to: f64) -> Vec<f64> {
    let fine = [0., 0.015, 0.04, 0.08, 0.13, 0.2, 0.3, 0.42, 0.56, 0.72, 0.9, 1.1, 1.3, 1.52, 1.75];
    let mid = (1..=36).map(|k| 1.75 + 0.16 * k as f64);
    let far = [8.4, 11., 14., 17., 20., REAR - TIP];
    fine.into_iter().chain(mid).chain(far).filter(|d| (from..=to).contains(d)).collect()
}
fn shell(m: &CoachMesh, f: Finish, color: f64, from: f64, to: f64, inset: f64, coarse: bool) {
    let every = if coarse { 2 } else { 1 };
    // 유리는 d=0.72(9번째)부터 시작한다. 코끝 기준으로 함께 솎어 차체와 유리의 이음이 어긋나지 않게 한다.
    let along = shell::sections(from, to, coarse);
    for s in SIDES {
        let rows: Vec<Vec<V>> = along.iter().map(|d| half_ring(*d, s, inset).into_iter().step_by(every).collect()).collect();
        skin(m, f, color, &rows, axis);
    }
}

/// 동력차의 겉. 중간 거리에서도 쓴다.
fn power_shell(m: &CoachMesh, coarse: bool) {
    shell(m, finish(0.3, 0.05, 0., 10.), WHITE, 0., REAR - TIP, 0., coarse);
    let end: Vec<UV> = [1., -1.]
        .into_iter()
        .flat_map(|s| {
            let ring = half_ring(REAR - TIP, s, 0.);
            let side: Vec<UV> = ring.iter().step_by(2).map(|p| [p[0], p[1]]).collect();
            if s > 0. { side } else { side.into_iter().rev().collect() }
        })
        .collect();
    m.fill(COATED, rgb(0x55565a), &flat_at(REAR), &end);
    m.box_(IRON, rgb(0x2b2c2d), [0., 0.72, 1.4], [2.3, 0.76, 9.6]);
    shell::trim(m, coarse);
    for s in SIDES {
        emblem(m, s, 1.386, -5.95, 0.80);
    }
}
/// 간단한 모형의 운전실 유리. 앞유리와 옆창이 한 장이라, 밝기 칸의 2로 셰이더가 옆창을 가르게 한다.
pub(super) const FAR_CAB: Finish = finish(0.08, 0., 2. / 32., 33.);
pub fn power_mid() -> Shapes {
    let (m, none) = (CoachMesh::new(false, false, false), CoachMesh::new(false, false, false));
    power_shell(&m, true);
    shell(&m, FAR_CAB, WHITE, 0.72, 6., 0.012, true);
    shell::lamps_lod(&m);
    for z in [TIP + 5.64, TIP + 19.86] {
        plain_bogie(&m, z);
    }
    // 가동부는 근경과 같은 세 관절을 쓴다. 선두의 접힌 집전기를 중경에서 다시 펴지 않는다.
    mast_base(&m);
    Shapes::pack(m, none, CoachMesh::new(false, false, false))
}
fn plain_bogie(m: &CoachMesh, z: f64) {
    m.box_(IRON, rgb(0x33332f), [0., 0.62, z], [2.1, 0.34, 3.4]);
    for d in SIDES {
        for s in SIDES {
            m.rod(STEEL, rgb(0x807d77), [s * 0.68, 0.46, z + d * 1.5], [s * 0.82, 0.46, z + d * 1.5], 0.46, 16., 0.46, true);
            m.box_(IRON, rgb(0x474542), [s * 1.08, 0.52, z + d * 1.5], [0.2, 0.34, 0.4]);
        }
    }
}
pub fn power_near(style: &Style) -> Shapes {
    let (m, glass, text) = (CoachMesh::new(false, false, false), CoachMesh::new(false, false, false), CoachMesh::new(false, false, false));
    power_shell(&m, false);
    shell(&glass, finish(0.05, 0., 0., 10.), WHITE, 0.72, 5.6, 0.012, false);
    lamps(&m);
    m.outdoors();
    cab(&m);
    blinds(&m);
    m.indoors();
    for z in [TIP + 5.64, TIP + 19.86] {
        for s in SIDES {
            // 모래관과 배장기 뒤의 배관
            m.tube(RUBBERY, DARK, &[[s * 1.0, 1.0, z - 2.05], [s * 0.88, 0.5, z - 2.12], [s * 0.76, 0.12, z - 2.02]], 0.026, 6., false);
        }
    }
    mast_base(&m);
    roof_gear(&m);
    // 배장기 아래 테두리에서 동력차의 아래쪽 초타원까지 잇는다. 깊이는 rts-012의 그림자로 어림했다.
    let lip: Vec<V> = (-6..=6)
        .map(|k| {
            let x = k as f64 * 0.17;
            [x, 0.255, TIP + 1.35 + x * x * 0.62]
        })
        .collect();
    let skirt: Vec<V> = lip
        .iter()
        .map(|&[x, _, z]| {
            let d = z - TIP;
            let n = mix(2.2, 6., d / 3.);
            let h = js::pow(1. - js::pow(x.abs() / curve(&HALF, d), n), 1. / n);
            [x, BELT + (curve(&LOW, d) - BELT) * h + 0.023, z]
        })
        .collect();
    m.loft(RUBBERY, rgb(0x343438), &lip, &skirt, false);
    m.tube(RUBBERY, DARK, &lip, 0.035, 6., false);
    for s in SIDES {
        let side = |d: f64, y: f64, out: f64| [s * (1.40 + out), y, TIP + d];
        power_fittings(&m, s);
        m.box_(STEEL, SILVER, side(6.71, 0.60, -0.06), [0.20, 0.03, 0.62]);
        m.box_(STEEL, rgb(0x6d6c68), side(6.71, 0.33, -0.05), [0.18, 0.03, 0.56]);
        for d in [6.42, 7.0] {
            m.rod(STEEL, rgb(0x6d6c68), side(d, 0.30, -0.05), side(d, 0.85, -0.05), 0.014, 6., 0.014, true);
        }
        // 문 위의 물받이
        m.box_(COATED, rgb(0x8f8e89), power_side(s, 6.71, 3.215, 0.011), [0.05, 0.022, 1.0]);
        let number = |z: f64, y: f64| power_side(s, z - TIP, y, 0.006);
        label(&text, style.print("set"), &number, s, TIP + 2.69, 1.67, 0.42, 0.20);
    }
    m.outdoors();
    Shapes::pack(m, glass, text)
}
/// 집전장치 바탕틀의 가운데 z와 지붕 높이.
pub const MAST: UV = [5.44, 4.08];
/// 양쪽 와이퍼의 회전축과 작동각은 곡면 위에서 날 끝이 중앙 기둥을 넘지 않도록 맞춘 추정값이다.
pub(super) fn wipe(s: f64) -> super::rig::Motion {
    let axis = crate::train::intercity::normalize([s * 0.052, 0.596, -1.]);
    super::rig::Motion::Turn(axis, -s * 0.80)
}
pub fn wiper_root(s: f64) -> V {
    front(s * 0.30, 2.66, 0.05)
}
/// 축을 원점에 둔 와이퍼. 쉴 때는 가운데 밑에서 바깥 위로 눕는다.
pub fn wiper(s: f64) -> Shapes {
    let empty = || CoachMesh::new(false, false, false);
    let m = empty();
    shell::wiper_arm(&m, s);
    Shapes::pack(m, empty(), empty())
}
/// 겉면 위의 글자. 읽는 방향이 차의 어느 쪽에서도 바르다.
fn label(m: &CoachMesh, rect: Rect, at: Surface, s: f64, z: f64, y: f64, w: f64, h: f64) {
    let p = |u: f64, v: f64| at(z - s * (u - 0.5) * w, y + (0.5 - v) * h);
    // 굽은 면에 파묻히지 않게 나누어 붙인다.
    for i in 0..4 {
        for j in 0..3 {
            let (a, b, c, d) = (i as f64 / 4., (i + 1) as f64 / 4., j as f64 / 3., (j + 1) as f64 / 3.);
            let part = [rect[0] + rect[2] * a, rect[1] + rect[3] * c, rect[2] / 4., rect[3] / 3.];
            m.card(finish(0.4, 0., 0., 0.), part, p(a, c), p(b, c), p(b, d), p(a, d));
        }
    }
}
fn lamps(m: &CoachMesh) {
    // 유리 안쪽의 은빛 그릇
    shell(m, shell::BOWL, rgb(shell::BOWL_TONE), 0.72, 2.8, 0.13, false);
    shell::lamps_near(m);
}
fn blinds(m: &CoachMesh) {
    // 창마다 위쪽 말이에 감아 올린 햇빛 가리개와 당김 고리. 눈높이(3.22 m)보다 위에 둔다.
    let cloth = rgb(0xa9a598);
    for s in SIDES {
        let (a, b) = (front(s * 0.08, 3.415, -0.08), front(s * 0.80, 3.365, -0.08));
        m.rod(finish(0.8, 0., 0.24, 24.), cloth, a, b, 0.020, 12., 0.020, true);
        let (c, d) = (front(s * 0.08, 3.355, -0.07), front(s * 0.80, 3.315, -0.07));
        m.quad(finish(0.8, 0., 0.30, 24.), cloth, a, b, d, c, None, None, None);
        m.rod(finish(0.6, 0.02, 0.18, 24.), DARK, c, d, 0.006, 6., 0.006, true);
        // 가로대 위 실제 점에서 고리를 내린다. 굽은 창의 표면은 가로대의 현에서 벗어난다.
        let cap = std::array::from_fn::<_, 3, _>(|i| mix(c[i], d[i], (0.42 - 0.08) / (0.8 - 0.08)));
        let ring = [cap[0], cap[1] - 0.036, cap[2]];
        m.rod(STEEL, SILVER, cap, [cap[0], ring[1] + 0.011, cap[2]], 0.005, 6., 0.002, true);
        m.tube(STEEL, SILVER, &(0..10).map(|k| js::PI * k as f64 / 5.).map(|t| [ring[0] + 0.012 * js::cos(t), ring[1] + 0.012 * js::sin(t), ring[2]]).collect::<Vec<_>>(), 0.002, 5., true);
    }
}
/// 근경과 중경 모두 애자 심봉이 지붕에 잠기고 주축은 움직이는 아래팔의 중심을 지난다.
fn mast_base(m: &CoachMesh) {
    shell::low_frame(m);
    let [_, y, z] = hinges(MAST, 1.)[0];
    m.rod(STEEL, rgb(0x575851), [-0.42, y, z], [0.42, y, z], 0.028, 10., 0.028, true);
}
fn roof_gear(m: &CoachMesh) {
    // 안테나, 경적, 옥상 점검 판과 차단기, 뒤 객차로 가는 고압선
    for (x, d) in [(0., 5.75), (-0.42, 6.35), (0.42, 6.35), (0., 7.3)] {
        let y = curve(&TOP, d) - 0.01 - x * x * 0.10;
        m.rod(COATED, rgb(0xcfcdc6), [x, y, TIP + d], [x, y + 0.07, TIP + d], 0.085, 14., 0.06, true);
        m.rod(COATED, rgb(0x3a3b3c), [x, y + 0.07, TIP + d], [x, y + 0.20, TIP + d + 0.03], 0.014, 6., 0.008, true);
    }
    for s in SIDES {
        let y = 4.0;
        m.rod(STEEL, SILVER, [s * 0.20, y + 0.05, TIP + 6.75], [s * 0.20, y + 0.07, TIP + 6.35], 0.026, 10., 0.058, false);
        // 경적 고정대
        m.box_(STEEL, rgb(0x706e69), [s * 0.20, 4.017, TIP + 6.67], [0.066, 0.078, 0.092]);
    }
    for k in 0..5 {
        let d = 8.6 + 2.0 * k as f64;
        m.box_(COATED, rgb(0x8c8b86), [0., 4.082, TIP + d], [1.0, 0.014, 1.86]);
    }
    let red = rgb(0x6d3b2a);
    for z in [7.4, 8.4, 9.5, 10.7] {
        m.rod(COATED, red, [0.3, 4.06, z], [0.3, 4.30, z], 0.021, 8., 0.021, true);
        for k in 0..4 {
            let h = 4.08 + 0.05 * k as f64;
            m.rod(COATED, red, [0.30, h, z], [0.30, h + 0.026, z], 0.062, 10., 0.036, true);
        }
    }
    m.box_(COATED, rgb(0xb9b7b0), [-0.36, 4.20, 8.1], [0.42, 0.24, 0.86]);
    m.tube(
        RUBBERY,
        rgb(0x3b3533),
        &[[0.42, 4.32, MAST[0] + 0.62], [0.30, 4.30, 7.4], [0.30, 4.30, 9.5], [0.30, 4.30, 10.7], [0.15, 4.18, 11.2]],
        0.019,
        6.,
        false,
    );
}

// ---------------------------------------------------------------- 객차
/// 객차 단면의 한쪽: 높이와 반너비. 창띠 위에서 안으로 꺾인다.
const SECTION: [[f64; 2]; 17] = [
    [0.30, 1.26], [0.40, 1.335], [0.60, 1.392], [0.80, 1.428], [1.00, 1.447], [1.70, 1.452], [2.40, 1.452], [2.715, 1.450], [2.745, 1.446], [3.05, 1.392], [3.32, 1.345], [3.385, 1.318], [3.432, 1.262], [3.458, 1.17], [3.472, 1.0], [3.482, 0.5], [3.485, 0.],
];
fn width(y: f64) -> f64 {
    let i = SECTION.iter().position(|p| p[0] >= y).unwrap_or(SECTION.len() - 1).max(1);
    let ([a, p], [b, q]) = (SECTION[i - 1], SECTION[i]);
    mix(p, q, clamp((y - a) / (b - a), 0., 1.))
}
/// 겉을 [y0, y1] 높이와 [z0, z1] 자리만큼.
fn flank(m: &CoachMesh, f: Finish, s: f64, [y0, y1]: UV, zs: &[f64], out: f64) {
    let mut ys: Vec<f64> = vec![y0];
    ys.extend(SECTION.iter().map(|p| p[0]).filter(|y| *y > y0 && *y < y1));
    ys.push(y1);
    let rows: Vec<Vec<V>> = zs.iter().map(|z| ys.iter().map(|y| [s * js::max(0., width(*y) + out), *y, *z]).collect()).collect();
    skin(m, f, WHITE, &rows, |p| [0., js::min(p[1], 2.6), p[2]]);
}
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Middle,
    End,
    First,
}
impl Kind {
    fn code(self) -> f64 {
        match self {
            Self::Middle => 0.,
            Self::End => 1.,
            Self::First => 2.,
        }
    }
    /// 겉의 끝. 관절까지는 0.28 m가 남는다.
    fn stop(self) -> f64 {
        if self == Self::End { 10.57 } else { 9.07 }
    }
    pub fn door(self) -> f64 {
        if self == Self::End { -5.95 } else { -6.6 }
    }
    /// 셰이더의 `bays`와 같다.
    fn bays(self) -> [f64; 2] {
        if self == Self::End { [-4.18, 1.575] } else { [-4.83, 1.468] }
    }
}
pub const LEAF: [f64; 2] = [-7.05, -6.15];

fn coach_shell(m: &CoachMesh, kind: Kind) {
    let (stop, part) = (kind.stop(), finish(0.3, 0.05, 0., 11. + kind.code()));
    let start = if kind == Kind::End { -10.7 } else { -stop };
    for s in SIDES {
        flank(m, part, s, [0.30, 3.485], &[start, stop], 0.);
        shell::door_rebate(m, s, kind.door());
    }
    // 끝벽과 연결막
    for (z, d) in [(start, -1.), (stop, 1.)] {
        // 아래 끝은 공기 스프링의 위쪽이다.
        let side: Vec<UV> = [[1.10, width(1.10)]].iter().chain(&SECTION[5..]).map(|p| [js::max(0., p[1] - 0.02), p[0]]).collect();
        let ring: Vec<UV> = side.iter().copied().chain(side.iter().rev().skip(1).map(|p| [-p[0], p[1]])).collect();
        m.fill(COATED, rgb(0x3f4042), &flat_at(z), &ring);
        if kind == Kind::End && d < 0. {
            // 동력차와 동력 객차가 만나는 0.27 m 틈. 지붕 덮개 안쪽에서 동력차의 뒷면까지 잇는 주름막이다.
            let gap = 10.85 + z + 11.35 - REAR;
            for s in SIDES {
                let curve = half_ring(REAR - TIP, s, 0.085);
                let boot = |u: f64| -> Vec<V> { curve.iter().step_by(2).map(|&[x, y, _]| [x, y, z - u]).collect() };
                m.loft(RUBBERY, rgb(0x282829), &boot(-0.01), &boot(gap), false);
            }
            continue;
        }
        // 비워 둔 아래 모서리 안쪽의 검은 벽
        m.box_(RUBBERY, rgb(0x141414), [0., 0.96, z - d * 0.185], [2.72, 0.50, 0.37]);
        let hoop = |z: f64, w: f64| -> Vec<V> { ring.iter().map(|p| [p[0] * w, mix(1.12, p[1], 0.5 + 0.5 * w), z]).collect() };
        let mut last = z;
        // rts-009, 9·10호 사이의 60px 중 안쪽 음영은 약 24px. 차체 간격과 주름 수는 그대로 둔다.
        for (from, to) in shell::PLEATS {
            let (a, b) = (z + d * from, z + d * to);
            m.loft(RUBBERY, DARK, &hoop(last, 0.88), &hoop(a, 0.88), true);
            m.loft(RUBBERY, rgb(0x393735), &hoop(a, 0.985), &hoop(b, 0.985), true);
            m.loft(RUBBERY, rgb(0x111113), &hoop(b, 0.985), &hoop(b, 0.88), true);
            m.loft(RUBBERY, rgb(0x111113), &hoop(a, 0.88), &hoop(a, 0.985), true);
            last = b;
        }
        m.loft(RUBBERY, rgb(0x131416), &hoop(last, 0.88), &hoop(z + d * 0.28, 0.90), true);
        m.box_(RUBBERY, rgb(0x0c0c0d), [0., 2.24, z + d * 0.14], [2.42, 2.22, 0.28]);
    }
    m.box_(IRON, rgb(0x2b2c2d), [0., 0.66, if kind == Kind::End { 1.1 } else { 0. }], [2.36, 0.66, 13.6]);
    if kind == Kind::End {
        fairing(m);
    }
}
/// 동력차와 높이를 맞춘 끝 객차 앞쪽 지붕.
fn fairing(m: &CoachMesh) {
    let row = |z: f64, k: f64, s: f64| -> Vec<V> {
        half_ring(20., s, 0.0).into_iter().filter(|p| p[1] > 3.10).map(|p| [p[0], 3.25 + (p[1] - 3.25) * k, z]).collect()
    };
    for s in SIDES {
        let rows = [row(-10.7, 1., s), row(-9.2, 1., s), row(-8.75, 0.93, s), row(-8.35, 0.62, s), row(-8.05, 0.16, s)];
        skin(m, finish(0.4, 0.05, 0., 0.), ROOF, &rows, |p| [0., 2.4, p[2] + 0.4]);
        for k in 0..7 {
            let y = 3.56 + 0.062 * k as f64;
            let x = 1.407 * js::pow(1. - js::pow((y - BELT) / 3.06, 4.6), 1. / 4.6);
            m.box_(IRON, rgb(0x101112), [s * (x - 0.004), y, -9.95], [0.03, 0.042, 1.2]);
        }
    }
}
/// 간단한 모형의 객실 창.
pub(super) const FAR_PANE: Finish = far_pane(0.75, 0.04, 0.55, 30.);
pub fn coach_mid(kind: Kind, centre: bool) -> Shapes {
    let empty = || CoachMesh::new(false, false, false);
    let m = empty();
    coach_shell(&m, kind);
    for s in SIDES {
        // 문 유리는 이동하는 문짝에만 붙인다. 고정된 중경용 판이 열린 출입구를 가리지 않는다.
        let [first, _] = kind.bays();
        flank(&m, FAR_PANE, s, [1.7, 2.6], &[first - 0.08, kind.stop()], -0.014);
    }
    // 승강문 유리의 뒤는 근경과 같은 문간이다. 좌석과 짐은 가까이에서만 만든다.
    entrance(&m, kind, false);
    bogies(kind, centre, |z, _| plain_bogie(&m, z));
    Shapes::pack(m, empty(), empty())
}
pub fn bogies(kind: Kind, centre: bool, mut put: impl FnMut(f64, bool)) {
    if kind == Kind::End { put(-7.93, false) } else { put(-9.35, true) }
    if centre {
        put(9.35, true)
    }
}
/// 20량을 채울 때 같은 배치의 차는 한 번만 만든다. 9호차의 두 번째 대차는 이 안에 포함되지 않는다.
pub(super) fn coach_body<'a>(number: usize, end: &'a [Shapes], first: &'a [Shapes], middle: &'a [Shapes], centre: &'a [Shapes]) -> &'a Shapes {
    match number {
        1 | 18 => &end[0],
        2..=4 => &first[0],
        5 => &centre[0],
        6 | 8 | 11 | 13 | 15 | 17 => &middle[0],
        7 | 9 | 10 | 12 | 14 | 16 => &middle[1],
        _ => unreachable!("객차 호수는 1~18이다"),
    }
}

pub fn coach_near(kind: Kind, seed: u32, number: usize) -> Shapes {
    let empty = || CoachMesh::new(false, false, false);
    let (m, glass) = (empty(), empty());
    coach_shell(&m, kind);
    for s in SIDES {
        flank(&glass, finish(0.05, 0., 0., 11. + kind.code()), s, [1.7, 2.6], &[-kind.stop(), kind.stop()], -0.012);
    }
    m.outdoors();
    saloon(&m, kind, seed, number);
    m.indoors();
    under(&m, kind);
    roof(&m, kind);
    m.outdoors();
    Shapes::pack(m, glass, empty())
}
fn under(m: &CoachMesh, kind: Kind) {
    for s in SIDES {
        // 문 아래의 발판 둘: 문턱과 그 밑
        let z = kind.door();
        // 바깥 쇠 테까지 1.382m. 닫힌 문 안쪽과 5mm 이상 띄우고 밑 발판과 30mm 겹친다.
        m.box_(STEEL, SILVER, [s * 1.27, 0.865, z], [0.22, 0.028, 0.80]);
        for k in 0..5 {
            m.box_(STEEL, rgb(0x82817c), [s * (1.20 + 0.035 * k as f64), 0.882, z], [0.012, 0.010, 0.78]);
        }
        // 문턱 밑의 청록 면과 가운데의 흰 명판(글자는 넣지 않는다)
        m.box_(indoor(0.34), rgb(0x2f8f88), [s * 1.172, 0.94, z], [0.024, 0.25, 0.84]);
        m.box_(indoor(0.34), rgb(0xc9ccc8), [s * 1.187, 0.965, z], [0.006, 0.085, 0.21]);
        for y in [0.933, 0.997] {
            for d in SIDES {
                m.rod(STEEL, rgb(0x60605a), [s * 1.189, y, z + d * 0.094], [s * 1.192, y, z + d * 0.094], 0.005, 6., 0.005, true);
            }
        }
        // 디딤판의 닳은 쇠 테
        m.box_(STEEL, rgb(0xd6d4cc), [s * 1.369, 0.882, z], [0.026, 0.008, 0.80]);
        // rts-009의 9·10호차 연결부. 각 관절에서 0.8 m쯤 안쪽에 있는 어두운 점검 구멍.
        for d in SIDES {
            if d < 0. && kind == Kind::End {
                continue;
            }
            let z = d * (kind.stop() - 0.55);
            let hole = |x| [s * (width(0.938) + x), 0.938, z];
            m.rod(STEEL, rgb(0x78776e), hole(-0.006), hole(0.006), 0.046, 12., 0.046, true);
            m.rod(RUBBERY, DARK, hole(0.005), hole(0.008), 0.039, 12., 0.039, true);
        }
        if kind == Kind::End {
            for k in 0..3 {
                shell::intake_frame(m, s, -10.42 + 1.17 * k as f64 + 0.53);
            }
        }
    }
}
fn roof(m: &CoachMesh, kind: Kind) {
    // 지붕 가운데를 지나는 고압선과 받침. 관절 위에서는 늘어져 돈다.
    let stop = kind.stop();
    let from = if kind == Kind::End { -8.0 } else { -stop };
    let y = 3.485;
    // 9·10호 사이 rts-009의 U자 여유분. 곡선에서 꺾이는 관절 중심에 양 끝을 모은다.
    // 다른 관절의 여유분과 동력차까지의 경로는 추정이다.
    let loop_end = |d: f64| {
        let z = stop + 0.28;
        [(0., -0.042), (0.057, -0.030), (0.086, 0.006), (0.094, 0.083), (0.28, 0.083), (0.43, 0.055)].map(|(u, h)| [0., y + h, d * (z - u)])
    };
    let mut cable = if kind == Kind::End {
        vec![[0.15, 4.18, -11.0], [0.09, 4.20, -10.70], [0., 4.17, -9.2], [0., 4.10, -8.75], [0., 3.87, -8.35], [0., 3.59, -8.05]]
    } else {
        loop_end(-1.).to_vec()
    };
    cable.extend(loop_end(1.).into_iter().rev());
    m.tube(RUBBERY, rgb(0x4a4440), &cable, 0.019, 7., false);
    if kind == Kind::End {
        for z in [-10.42, -9.4] {
            m.box_(COATED, rgb(0x6b6a66), [0.048, 4.123, z], [0.146, 0.124, 0.08]);
        }
    }
    let n = 11;
    for k in 0..n {
        let z = mix(from + 0.5, stop - 0.5, k as f64 / (n - 1) as f64);
        m.box_(COATED, rgb(0x6b6a66), [0., y + 0.02, z], [0.13, 0.05, 0.07]);
    }
    for (z, d) in [(from, 1.), (stop, -1.)] {
        m.box_(COATED, rgb(0x7d7c78), [0., y + 0.012, z + d * 0.16], [2.2, 0.022, 0.09]);
        m.box_(COATED, rgb(0x6b6a66), [0., y + 0.038, z + d * 0.16], [0.13, 0.054, 0.074]);
    }
}
// 높이, 좌판 폭에 대한 반폭, 앞뒤 반두께. 윗단으로 갈수록 양쪽 어깨가 둥글게 좁아진다.
// 일반실 앞·뒤·사선 사진의 비례를 썼다. 천 두께와 곡률, 특실 단면은 추정이다.
const CREST: [[f64; 3]; 5] = [
    [1.125, 0.392, 0.065],
    [1.153, 0.384, 0.058],
    [1.175, 0.364, 0.042],
    [1.188, 0.342, 0.023],
    [1.192, 0.322, 0.008],
];
/// 좌석의 벨벳, 요철 고무 바닥, 벽과 선반 밑의 펠트. 무늬는 셰이더가 그린다.
const fn velour(glow: f64) -> Finish {
    finish(0.92, 0., glow, 25.)
}
const STUDDED: Finish = finish(0.38, 0.02, 0.34, 26.);
const fn felt(glow: f64) -> Finish {
    finish(0.95, 0., glow, 27.)
}
const FELT: u32 = 0x96958f;
const CLOTH_THICKNESS: f64 = 0.0025;

// 같은 좌석이 반복되므로 모서리마다 정점을 복제하지 않고 이웃 단면끼리 인덱스를 공유한다.
// 등받이는 닫힌 둘레이고 덮개의 표면과 양 옆단은 열린 띠다.
fn upholstery<const N: usize>(m: &CoachMesh, rows: &[[V; N]], closed: bool, f: f64, finish: Finish, color: f64) {
    use crate::train::intercity::{cross, minus, normalize};
    let cols = if closed { N } else { N - 1 };
    let mut indices = Vec::with_capacity((rows.len() - 1) * cols * 6);
    for i in 0..rows.len() - 1 {
        for j in 0..cols {
            let a = (i * N + j) as u32;
            let b = (i * N + (j + 1) % N) as u32;
            let (c, d) = (b + N as u32, a + N as u32);
            indices.extend(if f > 0. { [a, b, c, a, c, d] } else { [a, c, b, a, d, c] });
        }
    }
    let light = linear(color);
    let vertices = (0..rows.len() * N).map(|k| {
        let (i, j) = (k / N, k % N);
        let left = if closed { (j + N - 1) % N } else { j.saturating_sub(1) };
        let right = if closed { (j + 1) % N } else { (j + 1).min(N - 1) };
        let across = minus(rows[i][right], rows[i][left]);
        let along = minus(rows[(i + 1).min(rows.len() - 1)][j], rows[i.saturating_sub(1)][j]);
        [rows[i][j], normalize(cross(across, along)).map(|v| v * f), light]
    });
    m.moulded(finish, vertices, &indices);
}

fn seat_back(m: &CoachMesh, [x, y, z]: V, f: f64, cloth: f64, wide: f64) {
    let at = |u: f64, h: f64, d: f64| [x + u, y + h, z + f * (d - 0.17 - (h - 0.40) * 0.27)];
    // 아래가 넓고 어깨부터 머리받이로 좁아진다.
    let base = [[0.34, 0.470, 0.065], [0.70, 0.485, 0.065], [0.94, 0.432, 0.065]];
    let rows: Vec<_> = base.into_iter().chain(CREST).map(|[h, half, t]| {
        let b = wide * half;
        [[-b, 0.4 * t], [-0.9 * b, t], [0.9 * b, t], [b, 0.4 * t], [b, -0.6 * t], [0.9 * b, -t], [-0.9 * b, -t], [-b, -0.6 * t]]
            .map(|[u, d]| at(u, h, d))
    }).collect();
    let fabric = velour(0.44);
    upholstery(m, &rows, true, f, fabric, cloth);
    // 윗면을 덮개 양옆까지 막는다. 방향을 바꾼 좌석도 윗면 법선은 +Y다.
    for (row, side) in [(&rows[0], -1.), (&rows[rows.len() - 1], 1.)] {
        for j in 0..3 {
            let mut face = [row[j], row[j + 1], row[6 - j], row[7 - j]];
            if side * f < 0. {
                face.reverse();
            }
            m.quad(fabric, cloth, face[0], face[1], face[2], face[3], None, None, None);
        }
    }

    // 등판 중앙 평탄부에 닿는 안쪽과 그 위에 놓인 바깥쪽을 같은 단면에서 구한다.
    // 앞자락은 길고 뒤는 덮개 폭의 약 3분의 1만 내려온다. 단 끝 두 모서리도 말아 준다.
    let mut band = Vec::new();
    for (face, bottom) in [(1., 0.955), (-1., 1.108)] {
        let mut side = Vec::new();
        let mut add = |h: f64, t: f64, inset: f64| {
            let rise = (h - CREST[0][0]).max(0.);
            let k = CLOTH_THICKNESS / rise.hypot(t);
            let edge = |offset: f64| SIDES.map(|s| at(s * (wide * 0.245 - inset), h + offset * rise, face * t * (1. + offset)));
            side.push((edge(0.), edge(k)));
        };
        for (dh, inset) in [(0., 0.012), (0.0035, 0.0035), (0.012, 0.)] {
            add(bottom + dh, CREST[0][2], inset);
        }
        for [h, _, t] in CREST {
            add(h, t, 0.);
        }
        if face < 0. {
            side.reverse();
        }
        band.extend(side);
    }
    let white = rgb(0xe4e0d6);
    let outer: Vec<_> = band.iter().map(|(_, edge)| *edge).collect();
    let left: Vec<_> = band.iter().map(|(a, b)| [a[0], b[0]]).collect();
    let right: Vec<_> = band.iter().map(|(a, b)| [b[1], a[1]]).collect();
    upholstery(m, &outer, false, f, indoor(0.55), white);
    upholstery(m, &left, false, f, indoor(0.43), white);
    upholstery(m, &right, false, f, indoor(0.43), white);
    let hem = |a: V, b: V, c: V, d: V| {
        if f > 0. {
            m.quad(indoor(0.43), white, a, b, c, d, None, None, None);
        } else {
            m.quad(indoor(0.43), white, d, c, b, a, None, None, None);
        }
    };
    let (a, b) = band[0];
    hem(a[1], b[1], b[0], a[0]);
    let (a, b) = band[band.len() - 1];
    hem(a[0], b[0], b[1], a[1]);
}

// 좌판: 앞이 둥글게 말려 내려간 두툼한 방석. 단면은 앞에서 뒤로 잇는다.
fn seat_pan(m: &CoachMesh, [x, y, z]: V, f: f64, cloth: f64, wide: f64) {
    let rows: Vec<_> = [
        [0.322, 0.40, 0.4055, 0.4045],
        [0.314, 0.455, 0.436, 0.372],
        [0.285, 0.478, 0.455, 0.350],
        [0.200, 0.485, 0.468, 0.338],
        [0.020, 0.480, 0.458, 0.335],
        [-0.190, 0.470, 0.452, 0.335],
    ]
    .into_iter()
    .map(|[d, half, hi, lo]| {
        let (b, h) = (wide * half, |t: f64| mix(lo, hi, t));
        [[-b, h(0.7)], [-0.88 * b, hi], [0.88 * b, hi], [b, h(0.7)], [b, h(0.2)], [0.9 * b, lo], [-0.9 * b, lo], [-b, h(0.2)]].map(|[u, v]| [x + u, y + v, z + f * d])
    })
    .collect();
    upholstery(m, &rows, true, f, velour(0.44), cloth);
}
// 자리마다 다른 여섯 면체. `at`은 좌석의 좌표(옆, 높이, 앞)를 차의 좌표로 옮기고 `f`가 음수면 방향이 뒤집힌다.
fn block(m: &CoachMesh, finish: Finish, c: f64, at: &dyn Fn(f64, f64, f64) -> V, f: f64, [u0, u1]: UV, [h0, h1]: UV, [d0, d1]: UV) {
    let p = |i: usize| at(if i & 1 == 0 { u0 } else { u1 }, if i & 2 == 0 { h0 } else { h1 }, if i & 4 == 0 { d0 } else { d1 });
    for mut q in [[0, 2, 3, 1], [4, 5, 7, 6], [0, 4, 6, 2], [1, 3, 7, 5], [0, 1, 5, 4], [2, 6, 7, 3]] {
        if f < 0. {
            q.reverse();
        }
        m.quad(finish, c, p(q[0]), p(q[1]), p(q[2]), p(q[3]), None, None, None);
    }
}
// 등받이 뒤: 그물 주머니와 책자, 접어 올린 탁자, 발받침. 사진 rts-025·035·036의 비례다.
fn seat_rear(m: &CoachMesh, [x, y, z]: V, f: f64, wide: f64, pick: f64) {
    let at = |u: f64, h: f64, d: f64| [x + u * wide, y + h, z + f * (d - 0.17 - (h - 0.40) * 0.27)];
    let back = |finish: Finish, c: f64, [a, b, p, q]: [UV; 4], d: f64| {
        let mut corners = [a, b, p, q].map(|[u, h]| at(u, h, -d));
        if f > 0. {
            corners.reverse();
        }
        let [a, b, p, q] = corners;
        m.quad(finish, c, a, b, p, q, None, None, None);
    };
    let sheet = |finish: Finish, c: f64, [u0, u1]: UV, [h0, h1]: UV, d: f64| back(finish, c, [[u0, h0], [u1, h0], [u1, h1], [u0, h1]], d);
    // 탁자: 밝은 판, 위의 두툼한 단, 걸쇠, 아래 홈
    block(m, indoor(0.42), rgb(0xa9aeae), &at, f, [-0.43, 0.43], [0.355, 0.655], [-0.094, -0.066]);
    block(m, indoor(0.46), rgb(0xbfc3c2), &at, f, [-0.45, 0.45], [0.622, 0.662], [-0.104, -0.066]);
    sheet(indoor(0.34), rgb(0x8d9293), [-0.39, 0.39], [0.382, 0.390], 0.0948);
    sheet(indoor(0.30), rgb(0x45494b), [-0.085, 0.085], [0.574, 0.590], 0.0948);
    // 책자
    if pick < 0.86 {
        let (lean, tint) = (0.02 * (pick * 7.).fract() - 0.01, [0x857b66, 0x5f7579, 0x6c6f73, 0x7b6d62][(pick * 23.) as usize % 4]);
        let page = |u: f64, h: f64| [u + lean * (h - 0.70) * 20., h];
        back(indoor(0.46), rgb(0xd9d6cc), [page(-0.30, 0.715), page(0.30, 0.715), page(0.30, 1.03), page(-0.30, 1.03)], 0.069);
        back(indoor(0.42), rgb(tint), [page(-0.26, 0.735), page(0.26, 0.735), page(0.26, 0.965), page(-0.26, 0.965)], 0.070);
        // 사진 아래쪽의 어두운 땅과 위의 제목 칸. 글자는 넣지 않는다.
        back(indoor(0.36), rgb(0x35352f), [page(-0.26, 0.735), page(0.26, 0.735), page(0.26, 0.80), page(-0.26, 0.825)], 0.0705);
        back(indoor(0.36), rgb(0x2b2d30), [page(-0.10, 0.955), page(0.10, 0.955), page(0.10, 1.015), page(-0.10, 1.015)], 0.0705);
    }
    // 그물: 둘레의 철선과 어긋나게 엮은 끈
    let (cord, thin) = (rgb(0x16283f), indoor(0.40));
    let (left, low, high) = (0.42, 0.715, 0.925);
    let strand = |a: UV, b: UV, t: f64, d: f64| {
        let (du, dh) = ((b[0] - a[0]) * wide, b[1] - a[1]);
        let k = t / js::hypot(&[du, dh]);
        let n = [-dh * k / wide, du * k];
        back(thin, cord, [[a[0] - n[0], a[1] - n[1]], [b[0] - n[0], b[1] - n[1]], [b[0] + n[0], b[1] + n[1]], [a[0] + n[0], a[1] + n[1]]], d);
    };
    for (a, b) in [([-left, low], [left, low]), ([-left, high], [left, high]), ([-left, low], [-left, high]), ([left, low], [left, high])] {
        strand(a, b, 0.0022, 0.077);
    }
    // 끈은 그물 폭의 여섯째마다 비스듬히 내려간다. 테두리에서 잘린다.
    let (pitch, run) = (2. * left / 6., 2. * left * 0.62);
    for i in -4..=6 {
        let from = -left + pitch * i as f64;
        let (a, b) = (js::max(from, -left), js::min(from + run, left));
        if b - a > 0.02 {
            let h = |u: f64| mix(low, high, (u - from) / run);
            strand([a, h(a)], [b, h(b)], 0.0014, 0.075);
            strand([-a, h(a)], [-b, h(b)], 0.0014, 0.076);
        }
    }
    for s in SIDES {
        block(m, indoor(0.42), rgb(0x8d9092), &at, f, [s * left - 0.009, s * left + 0.009], [high - 0.004, high + 0.004], [-0.079, -0.064]);
    }
    // 좌판 밑의 틀과 뒷사람의 발받침
    let flat = |u: f64, h: f64, d: f64| [x + u * wide, y + h, z + f * d];
    block(m, indoor(0.34), rgb(0x8f9596), &flat, f, [-0.46, 0.46], [0.285, 0.34], [-0.20, 0.24]);
    m.rod(indoor(0.24), rgb(0x1c1e20), flat(-0.36, 0.17, -0.27), flat(0.36, 0.17, -0.27), 0.017, 8., 0.017, true);
    for s in SIDES {
        block(m, indoor(0.34), rgb(0x8f9596), &flat, f, [s * 0.40 - 0.02, s * 0.40 + 0.02], [0.16, 0.30], [-0.28, -0.16]);
    }
}
// 팔걸이 하나: 앞이 둥근 회색 몸통, 윗면에 박은 천, 뒤에서 앞으로 비스듬히 내려가는 다리
fn armrest(m: &CoachMesh, [x, y, z]: V, f: f64, cloth: f64, stands: bool) {
    let at = |u: f64, h: f64, d: f64| [x + u, y + h + 0.10 * d, z + f * d];
    let (shell, half) = (indoor(0.45), 0.022);
    let outline = [[-0.22, 0.655], [0.225, 0.655], [0.245, 0.648], [0.252, 0.628], [0.245, 0.603], [0.215, 0.592], [0.02, 0.600], [-0.08, 0.575], [-0.22, 0.555]];
    let grey = rgb(0xb4b8b6);
    let n = outline.len();
    let put = |s: f64, k: usize| at(s * half, outline[k % n][1], outline[k % n][0]);
    for k in 0..n {
        let mut q = [put(-1., k), put(1., k), put(1., k + 1), put(-1., k + 1)];
        if f > 0. {
            q.reverse();
        }
        m.quad(shell, grey, q[0], q[1], q[2], q[3], None, None, None);
    }
    for s in SIDES {
        // 옆면은 앞끝에서 부챗살로 채운다. 몸통이 거의 볼록해 접히지 않는다.
        for k in 1..n - 1 {
            let (a, b) = if s * f > 0. { (k, k + 1) } else { (k + 1, k) };
            m.tri(shell, grey, put(s, 6), put(s, 6 + a), put(s, 6 + b));
        }
    }
    block(m, velour(0.46), cloth, &at, f, [-0.0145, 0.0145], [0.654, 0.6585], [0.03, 0.225]);
    // 통로 쪽에만 다리가 바닥까지 내려간다. 창 쪽과 가운데는 좌석 틀에 붙어 있다.
    if !stands {
        return;
    }
    let leg = |u: f64, h: f64, d: f64| [x + u, y + h, z + f * (d - 0.02 - (h - 0.02) * 0.30)];
    block(m, indoor(0.36), rgb(0x868c8d), &leg, f, [-0.012, 0.012], [0., 0.58], [-0.025, 0.04]);
}

const WALL: f64 = 1.335;
const SHELF: f64 = 2.675;

fn window_bays(kind: Kind) -> [UV; 9] {
    let [first, pitch] = kind.bays();
    std::array::from_fn(|k| {
        if k == 8 {
            [kind.stop() - 1.96, kind.stop() - 1.29]
        } else {
            let a = first + pitch * k as f64;
            [a, a + 1.09]
        }
    })
}

// 창 위 전구색, 선반 아랫면의 녹색 띠, 짐칸, 천장 간접등과 중앙 덮개 순서.
// 발광 띠 자체를 단면에 넣어 그 앞에 불투명한 천장판이 겹치지 않는다.
fn ceiling(m: &CoachMesh, s: f64, [z0, z1]: UV, bays: &[UV], decor: Decor) {
    use Skin::{Shelf, Trim};
    use saloon::Headliner::{Cove, Crown, Shoulder, Slope};
    // rts-025·034의 선반과 천장판. 단면을 따라 등 쪽 변(p 또는 q)부터 그늘 쪽으로 잇는다.
    enum Band {
        Lamp,
        Solid(Skin),
        FromP(Skin),
        FromQ(Skin),
        Lining(saloon::Headliner),
    }
    use Band::*;
    let mut p = [WALL, 2.62];
    for (q, color, glow, joints, band) in [
        ([1.293, 2.620], 0xbbb9ac, 0.55, true, FromQ(Shelf)),
        ([1.203, 2.620], 0xffedc8, 3.20, false, Lamp),
        ([1.125, 2.622], FELT, 0.57, true, FromP(Shelf)),
        ([0.995, 2.643], 0x739f93, 0.53, true, Solid(Shelf)),
        ([0.865, 2.656], FELT, 0.51, true, Solid(Shelf)),
        ([0.844, 2.669], 0xd1d2cc, 0.70, false, Solid(Trim)),
        ([0.844, 2.711], 0x888d8c, 0.52, false, Solid(Trim)),
        ([0.867, 2.711], 0xd2d2cd, 0.67, false, Solid(Trim)),
        ([0.867, SHELF], 0x7d8383, 0.40, false, Solid(Trim)),
        ([WALL, SHELF], 0x959793, 0.43, true, FromP(Shelf)),
        ([WALL, 2.964], 0xabaeac, 0.51, true, FromQ(Shelf)),
        ([0.800, 3.036], 0xb1b6b8, 0.96, true, Lining(Slope)),
        ([0.486, 3.066], 0xb1b6b8, 0.96, true, Lining(Shoulder)),
        ([0.404, 3.081], 0xb1b6b8, 0.96, false, Lining(Cove)),
        ([0.336, 3.076], 0xf4f6ff, 3.40, false, Lamp),
        ([0.333, 3.077], 0x92948c, 0.50, false, Solid(Trim)),
        ([0.321, 3.078], 0xd6cfc2, 0.69, false, Solid(Trim)),
        ([0.000, 3.079], 0xccc6b9, 0.58, true, Lining(Crown)),
    ] {
        let draw = |a: f64, b: f64, seam: bool| {
            let mut face = [[s * p[0], p[1], a], [s * p[0], p[1], b], [s * q[0], q[1], b], [s * q[0], q[1], a]];
            if s < 0. {
                face.reverse();
            }
            let old = if color == FELT { felt(glow) } else { indoor(glow) };
            let (finish, tint) = match band {
                _ if seam => {
                    // 선반의 깊은 줄눈보다 천장판 사이의 가는 그늘은 옅다.
                    let shade = if matches!(band, Lining(_)) { 0x999991 } else { 0x75756f };
                    (indoor(0.42), rgb(shade))
                }
                Lamp => (old, rgb(color)),
                Solid(skin) => (decor.material(skin, old), rgb(color)),
                Lining(board) => {
                    // 좌우 모두 첫 변을 선반 쪽(중앙판은 등 쪽)으로 맞춘다.
                    if s < 0. {
                        face.rotate_left(2);
                    }
                    return board.draw(m, decor, old, rgb(color), face);
                }
                FromP(skin) | FromQ(skin) => {
                    if matches!(band, FromP(_)) != (s > 0.) {
                        face.rotate_left(2);
                    }
                    return decor.panel(m, skin, old, rgb(color), face);
                }
            };
            m.quad(finish, tint, face[0], face[1], face[2], face[3], None, None, None);
        };
        // 선반 줄눈은 창 사이 기둥 쪽에 있다. 중앙판의 피치도 같은 간격으로 추정했다.
        let mut start = z0;
        if joints {
            for pair in bays.windows(2) {
                let z = (pair[0][1] + pair[1][0]) * 0.5;
                draw(start, z - 0.003, false);
                draw(z - 0.003, z + 0.003, true);
                start = z + 0.003;
            }
        }
        draw(start, z1, false);
        p = q;
    }
}

// 기울어진 녹색 띠에 한 자리마다 금속 독서등과 누름단추. 등은 꺼진 상태다.
fn reading_light(m: &CoachMesh, s: f64, z: f64) {
    let at = |x: f64, d: f64, depth: f64| [s * (1.06 + x), 2.6325 - x * (0.021 / 0.13) - depth, z + s * d];
    let panel = |x0, z0, x1, z1, depth, glow, c| {
        let corners = |d| [at(x0, z0, d), at(x1, z0, d), at(x1, z1, d), at(x0, z1, d)];
        let rim = corners(depth);
        m.loft(indoor(0.35), rgb(0x555957), &corners(depth - 0.002), &rim, true);
        m.quad(indoor(glow), rgb(c), rim[0], rim[1], rim[2], rim[3], None, None, None);
    };
    panel(-0.061, -0.091, 0.061, 0.091, 0.002, 0.52, 0x888987);
    // rts-027·rtb-038의 녹색 단추와 검은 테, 그 옆의 좌석표 바탕.
    // 같은 차체를 여러 호차가 쓰므로 좌석 번호를 특정해 새기지 않는다.
    panel(-0.050, 0.032, -0.013, 0.074, 0.004, 0.31, 0x272b2b);
    let patch = |x0, d0, x1, d1, depth, glow, c| {
        m.sheet(indoor(glow), rgb(c), &|x, d| at(x, d, depth), x0, d0, x1, d1, None);
    };
    patch(-0.046, 0.036, -0.017, 0.070, 0.005, 0.44, 0x649274);
    patch(-0.004, 0.023, 0.050, 0.082, 0.003, 0.37, 0x474a4d);
    let rim = |i: usize, radius: f64, depth: f64| {
        let a = js::PI * i as f64 / 4.;
        at(radius * js::cos(a), radius * js::sin(a) - 0.037, depth)
    };
    let outer = std::array::from_fn::<_, 8, _>(|i| rim(i, 0.043, 0.002));
    let inner = std::array::from_fn::<_, 8, _>(|i| rim(i, 0.026, 0.014));
    let lens = std::array::from_fn::<_, 8, _>(|i| rim(i, 0.020, 0.010));
    m.loft(indoor(0.57), SILVER, &outer, &inner, true);
    m.loft(indoor(0.40), rgb(0x777976), &inner, &lens, true);
    for k in 1..7 {
        m.tri(indoor(0.32), rgb(0x585957), lens[0], lens[k], lens[k + 1]);
    }
}

const FLOOR: f64 = 1.06;
const TABLE_GAP: f64 = 0.23;
const WHEELCHAIR_BAYS: [f64; 2] = [-0.85, 0.85];

// 하행 좌석 수와 열별 결번은 한국철도공사의 좌석배치표와 호차별 도면을 대조했다.
// https://www.korail.com/ticket/train/trainGuide/seatingPlan
// https://korailtalk.co.kr/299/
// 2호차의 1A·1C는 전동휠체어 고정 공간이다. 2열 세 좌석은 의자로 옮겨 앉는다.
// https://info.korail.com/info/selectBbsNttList.do?bbsNo=205&key=817&pageIndex=8&searchCnd=all
// 5호차는 2017년 일반실 개조 후 정원 55석이다.
// https://info.korail.com/info/selectBbsNttView.do?bbsNo=199&key=911&nttNo=6680
// 열 중심과 간격은 rts-025·034·rtb-039를 바탕으로 창과 출입문 사이에 맞춘 추정값이다.
struct Row {
    index: usize,
    z: f64,
    facing: f64,
    places: &'static [f64],
    arms: &'static [f64],
}

fn seat_rows(number: usize, mut put: impl FnMut(Row)) {
    let kind = match number {
        1 | 18 => Kind::End,
        2..=4 => Kind::First,
        _ => Kind::Middle,
    };
    // 2~4호차의 뒷 23석은 같은 위치다. 3·4호차는 앞에 각각 네 줄과 세 줄을 더 놓는다.
    // 5호차는 회전식 일반실로, 앞의 1A가 단독석이고 동반석이 없다.
    let (rows, pitch) = match number {
        2..=4 => (12, 1.12),
        5 => (14, 0.965),
        7 | 9 | 10 | 12 | 14 | 16 => (15, 0.93),
        _ => (14, 0.93),
    };
    let facing_pair = !(2..=5).contains(&number);
    let mid = (kind.door() + 0.95 + kind.stop() - 0.35) / 2.;
    let begin = mid - (pitch * (rows - 1) as f64 + if facing_pair { TABLE_GAP } else { 0. }) * 0.5;
    for k in 0..rows {
        let (places, arms): (&[f64], &[f64]) = match number {
            2 if k < 4 => continue,
            4 if k == 0 => continue,
            2..=4 if k == 11 => (&[-1.0, 0.98], &[-1.26, -0.71, 0.73, 1.24]),
            2..=4 => (&[-1.0, -0.42, 0.98], &[-1.26, -0.71, -0.17, 0.73, 1.24]),
            5 if k == 0 => (&[-1.07, -0.59, 1.07], &[-1.298, -0.83, -0.362, 0.83, 1.298]),
            _ => (&[-1.07, -0.59, 0.59, 1.07], &[-1.298, -0.83, -0.362, 0.362, 0.83, 1.298]),
        };
        // 8·9열이 마주 보는 일반실. 10~18호차는 차량 자체의 회전으로 전후가 바뀐다.
        let z = begin + pitch * k as f64 + if facing_pair && k >= 8 { TABLE_GAP } else { 0. };
        put(Row { index: k, z, facing: if facing_pair && k < 8 { 1. } else { -1. }, places, arms });
    }
}

// rts-034의 접힌 두 겹 상판과 중앙 기둥. 2인 너비에서 양 끝을 조금씩 물린다.
fn family_table(m: &CoachMesh, s: f64, z: f64) {
    let x = 0.831 * s;
    let at = |y, d| [x, FLOOR + y, z + d];
    let frame = indoor(0.44);
    let grey = rgb(0xa1a5a4);
    m.rod(frame, grey, at(0., 0.), at(0.719, 0.), 0.033, 10., 0.029, false);
    m.box_(frame, grey, at(0.706, 0.), [0.45, 0.026, 0.113]);
    m.box_(frame, rgb(0x747878), at(0.725, 0.), [0.916, 0.015, 0.179]);
    for d in SIDES {
        let p = [x + d * 0.230, FLOOR + 0.744, z];
        m.housing(indoor(0.55), rgb(0xe1dfd6), p, [0.457, 0.024, 0.185], 0.014, 'y', 2.);
        m.box_(frame, grey, [p[0], p[1] + 0.0125, z], [0.453, 0.0015, 0.012]);
        for e in SIDES {
            m.box_(frame, rgb(0x605f5b), [x + e * 0.329, FLOOR + 0.731, z + d * 0.091], [0.048, 0.015, 0.008]);
        }
    }
    m.box_(frame, grey, [s * 1.295, FLOOR + 0.722, z], [0.067, 0.043, 0.18]);
}

fn seats(m: &CoachMesh, number: usize, chance: &mut impl FnMut() -> f64) {
    // 공통 등판·좌판, 특실의 덧댄 날개와 팔걸이까지 같은 벨벳만 골라 마감한다.
    fn fabric<const FIRST: bool>(f: Finish) -> Finish {
        if f == velour(f.v[2]) { Decor::Ktx(FIRST).material(Skin::Cloth, f) } else { f }
    }
    let first = (2..=4).contains(&number);
    let previous_surface = m.surface.get();
    if previous_surface.is_none() {
        m.surface.set(Some(if first { fabric::<true> } else { fabric::<false> }));
    }
    let (cloth, wide) = if first { (rgb(0x5d2f35), 0.52) } else { (rgb(0x1b506b), 0.45) };
    let coats = [0x2a2c31, 0x5b5f66, 0x7c6a55, 0x33475f, 0x8c8478, 0x6e3335, 0xb9b4a8, 0x3d4a3c];
    let mut previous: Option<(f64, f64)> = None;
    seat_rows(number, |row| {
        if matches!(number, 3 | 4) && row.index >= 4 {
            return; // 이 23석은 2호차와 공유하는 몸체에 이미 있다.
        }
        let (z, f) = (row.z, row.facing);
        if let Some((p, _)) = previous.filter(|&(_, dir)| dir > f) {
            for s in SIDES {
                family_table(m, s, (p + z) * 0.5);
                saloon::table(m, s, (p + z) * 0.5);
            }
        }
        previous = Some((z, f));
        // 통로 양쪽의 받침만 바닥까지 내려간다. 양쪽 단독석도 각자 안쪽 받침이 필요하다.
        for &x in row.arms {
            let inside = row.arms.iter().all(|other| other * x <= 0. || other.abs() >= x.abs());
            if first {
                saloon::first_arm(m, [x, FLOOR, z], f, cloth, inside, row.places.len() == 3 && x == -0.71);
            } else {
                armrest(m, [x, FLOOR, z], f, cloth, inside);
            }
        }
        for &x in row.places {
            let at = [x, FLOOR, z];
            seat_back(m, at, f, cloth, wide);
            seat_pan(m, at, f, cloth, wide);
            seat_rear(m, at, f, wide, chance());
            saloon::chair(m, at, f, cloth, wide, number);
            let offset = if first && x > 0. {
                0.
            } else if x.abs() < 0.8 {
                -0.094
            } else {
                0.094
            };
            reading_light(m, x.signum(), z + f * offset);
            let occupied = chance() < 0.34;
            if occupied {
                let coat = rgb(coats[(chance() * 7.99) as usize]);
                let hair = rgb(if chance() < 0.8 { 0x1d1a18 } else { 0x4a3a2c });
                // 접은 동반석의 탁자와 무릎 및 팔 위치가 교차하지 않게 이 두 줄은 비워 둔다.
                if !matches!(row.index, 7 | 8) || (2..=5).contains(&number) {
                    passenger(m, [x, FLOOR + 0.02, z], f, coat, hair);
                }
            }
        }
    });
    m.surface.set(previous_surface);
}

/// 특실의 공통 23석 앞쪽. 일반 좌석 수와 휠체어 고정 공간을 따로 센다.
pub(super) fn first_extension(number: usize) -> Option<Shapes> {
    if !(2..=4).contains(&number) {
        return None;
    }
    let empty = || CoachMesh::new(false, false, false);
    let m = empty();
    if number == 2 {
        // 고정 장치의 방식과 위치는 보이지 않아 추정한 바닥 경계만 표현한다.
        // 휠체어가 놓이지 않은 상태다. 실제 점유 시의 통로 폭을 뜻하지 않는다.
        for x in WHEELCHAIR_BAYS {
            for side in SIDES {
                m.box_(indoor(0.27), SILVER, [x + side * 0.37, FLOOR + 0.001, -2.18], [0.018, 0.002, 1.47]);
            }
        }
    } else {
        // 공통 몸체 밖의 앞줄은 승객 없이 책자만 둔다.
        seats(&m, number, &mut || 0.44);
    }
    Some(Shapes::pack(m, empty(), empty()))
}

// 158열차 rtb-039에서 창 사이에 보이는 위아래 USB 두 곳과 둥근 콘센트.
// 흰 판은 사진 속 창 사이 176px에서 약 23×45px이다. 폭과 높이는 원근을 감안한 추정이다.
fn outlet(m: &CoachMesh, s: f64, z: f64) {
    let at = |p: f64, y: f64, out: f64| [s * (WALL - out), y, z + s * p];
    let panel = |u, v| at(u, v, 0.013);
    let hole = |u, v| at(u, v, 0.014);
    m.box_(indoor(0.48), rgb(0xe1dfd6), at(0., 1.91, 0.006), [0.012, 0.113, 0.062]);
    m.sheet(indoor(0.36), rgb(0x999997), &panel, -0.021, 1.907, 0.021, 1.952, None);
    for y in [1.922, 1.937] {
        m.sheet(indoor(0.22), DARK, &hole, -0.009, y, 0.009, y + 0.005, None);
    }
    let face = std::array::from_fn::<_, 8, _>(|i| {
        let a = js::PI * i as f64 / 4.;
        [0.020 * js::cos(a), 1.883 + 0.020 * js::sin(a)]
    });
    m.fill(indoor(0.32), rgb(0x747670), &panel, &face);
    for x in [-0.009, 0.009] {
        m.sheet(indoor(0.20), DARK, &hole, x - 0.002, 1.881, x + 0.002, 1.885, None);
    }
}

// rts-020·022, rtb-032·036. 문이 열린 쪽에서 보이는 가로로 긴 전구색 등 셋과 상부 기구.
fn vestibule(m: &CoachMesh, door: f64) {
    m.box_(indoor(0.38), rgb(0xb49458), [0., 3.11, door], [2.6, 0.03, 1.9]);
    for x in [-0.57, 0., 0.57] {
        m.box_(indoor(0.36), rgb(0x675744), [x, 3.093, door], [0.146, 0.012, 0.214]);
        m.box_(indoor(4.0), rgb(0xffdd9c), [x, 3.082, door], [0.12, 0.013, 0.175]);
    }
    for s in SIDES {
        let at = |x: f64, y, d| [s * x, y, door + d];
        // 닫힌 문짝의 안쪽과 겹치지 않도록 개폐기는 x 절댓값 1.32 m 안으로 넣는다.
        m.box_(indoor(0.28), rgb(0x363637), at(1.23, 3.09, 0.), [0.172, 0.10, 0.82]);
        m.rod(STEEL, SILVER, at(1.293, 3.045, -0.40), at(1.293, 3.045, 0.40), 0.012, 8., 0.012, false);
        m.box_(STEEL, rgb(0x55585b), at(1.278, 3.045, 0.), [0.082, 0.048, 0.121]);
        for d in [-0.033, 0.033] {
            m.rod(STEEL, SILVER, at(1.316, 3.045, d), at(1.324, 3.045, d), 0.010, 6., 0.010, true);
        }
        // 물받이의 아랫단은 문짝 윗단(3.15 m) 위에 있다. 문은 +z로 밀려 나간다.
        m.box_(STEEL, SILVER, at(width(3.22) + 0.014, 3.22, 0.143), [0.045, 0.034, 1.24]);
        for d in SIDES {
            m.box_(indoor(0.34), rgb(0xb8a67e), at(1.16, 1.98, d * 0.455), [0.35, 2.2, 0.07]);
            let grip = |y| at(1.12, y, d * 0.399);
            m.rod(STEEL, SILVER, grip(1.35), grip(2.05), 0.015, 8., 0.015, true);
            for y in [1.35, 2.05] {
                m.rod(STEEL, SILVER, grip(y), at(1.12, y, d * 0.427), 0.016, 8., 0.021, false);
            }
        }
    }
}

/// 객실의 앞뒤 끝과 천장에 매단 화면의 자리.
fn room(kind: Kind) -> UV {
    [kind.door() + 0.95, kind.stop() - 0.35]
}
fn hung(kind: Kind) -> UV {
    let [a, b] = room(kind);
    [0.18, 0.82].map(|t| mix(a, b, t))
}
/// 안내 화면과 비상창 표지의 자리. 양쪽 끝의 큰 창이 비상창이다(자리는 추정).
pub(super) fn guide(kind: Kind, fit: impl FnOnce(&[super::guide::Panel], &super::guide::Wall)) {
    let list: Vec<_> = hung(kind).into_iter().flat_map(|z| SIDES.map(|d| ([0., 2.9535, z + d * 0.0372], d, [0.345, 0.203]))).collect();
    let bays = window_bays(kind);
    let windows = [0, 7].map(|k| (bays[k][0] + bays[k][1]) / 2.).to_vec();
    fit(&list, &super::guide::Wall { at: &|_| WALL, windows, y: 2.558, hammer: [WALL + 0.024, 2.445], caption: [1.428, 1.84], pale: false });
}
fn lining_start(kind: Kind) -> f64 {
    if kind == Kind::End { -7.0 } else { -kind.stop() + 0.05 }
}

fn saloon(m: &CoachMesh, kind: Kind, seed: u32, number: usize) {
    let decor = Decor::Ktx(kind == Kind::First);
    let stop = kind.stop();
    let [z0, z1] = room(kind);
    let near = lining_start(kind);
    let wall = WALL;
    let bays = window_bays(kind);
    let mut dice = seed.wrapping_mul(2654435761) | 1;
    let mut chance = || {
        dice ^= dice << 13;
        dice ^= dice >> 17;
        dice ^= dice << 5;
        dice as f64 / u32::MAX as f64
    };
    for s in SIDES {
        // 벽, 선반 밑, 비스듬한 선반 앞면, 천장
        saloon::wall(m, s, [near, stop - 0.02], &bays, kind, decor);
        ceiling(m, s, [z0 + 0.02, z1 + 0.03], &bays, decor);
        saloon::shelf(m, s, [z0 + 0.02, z1 + 0.03], &bays, kind);
        // 벽 아래의 회색 천과 바닥 옆 난방 덮개
        let lower = side_at(s * (wall - 0.008));
        decor.panel(m, Skin::Cloth, felt(0.36), rgb(0x8a8883), [lower(z1, 1.70), lower(z0, 1.70), lower(z0, FLOOR), lower(z1, FLOOR)]);
        // 창 아래로 길게 이어지는 회색 턱. 윗면에 바람 나오는 살이 있다.
        m.box_(indoor(0.42), rgb(0xaab2b5), [s * (wall - 0.018), 1.735, (z0 + z1) / 2.], [0.040, 0.075, z1 - z0]);
        for k in 0..3 {
            m.box_(indoor(0.26), rgb(0x4c5254), [s * (wall - 0.030 + 0.010 * k as f64), 1.7735, (z0 + z1) / 2.], [0.0035, 0.0015, z1 - z0 - 0.06]);
        }
        m.box_(indoor(0.36), rgb(0x9b9c99), [s * (wall - 0.05), FLOOR + 0.10, (z0 + z1) / 2.], [0.08, 0.17, z1 - z0]);
        // 덮개의 바람 구멍과 창 사이 기둥의 옷걸이
        for pair in bays.windows(2) {
            let z = (pair[0][1] + pair[1][0]) / 2.;
            if z < z0 + 0.3 || z > z1 - 0.3 {
                continue;
            }
            outlet(m, s, z - 0.044);
            for k in 0..4 {
                m.box_(indoor(0.20), rgb(0x34383a), [s * (wall - 0.0905), FLOOR + 0.065 + 0.022 * k as f64, z], [0.002, 0.009, 0.42]);
            }
            saloon::hooks(m, s, z, kind);
        }
        // 창틀의 안쪽 깊이와 내린 가리개
        for &[a, b] in &bays {
            let (x0, x1) = (s * wall, s * 1.432);
            let trim = decor.material(Skin::Trim, indoor(0.22));
            let c = rgb(0x8d8a80);
            for (y, z, w, h) in [(1.785, a, b, 1.785), (2.495, a, b, 2.495), (1.785, a, a, 2.495), (1.785, b, b, 2.495)] {
                m.quad(trim, c, [x0, y, z], [x1, y, z], [x1, h, w], [x0, h, w], None, None, None);
            }
            let drop = chance();
            if drop > 0.66 {
                let y = if drop > 0.95 { 1.80 } else { mix(2.42, 2.10, (drop - 0.66) / 0.29) };
                // rtb-039처럼 아래쪽에 금속 바와 가운데의 당김 탭이 있다.
                m.sheet(felt(0.44), rgb(0xc6bfb2), &side_at(s * (wall + 0.03)), a + 0.01, y, b - 0.01, 2.50, None);
                m.box_(indoor(0.3), rgb(0x8e8a80), [s * (wall + 0.03), y, (a + b) / 2.], [0.012, 0.022, b - a - 0.03]);
                m.box_(indoor(0.49), SILVER, [s * (wall + 0.02), y - 0.012, (a + b) / 2.], [0.027, 0.010, 0.094]);
            }
        }
    }
    // 바닥: 청록 고무. 문간은 발판 앞에서 끝난다.
    for s in SIDES {
        let (a, b) = if s > 0. { (z0, stop) } else { (stop, z0) };
        decor.panel(m, Skin::Floor, STUDDED, TEAL, [[0., FLOOR, a], [0., FLOOR, b], [s * wall, FLOOR, b], [s * wall, FLOOR, a]]);
    }
    entrance(m, kind, true);
    saloon::end_wall(m, z1);
    seats(m, number, &mut chance);
    if kind != Kind::First {
        saloon::ceiling_grilles(m, &bays);
    }
    // 천장 가운데에 매단 앞뒤 두 면의 안내 화면
    for z in hung(kind) {
        m.housing(indoor(0.40), rgb(0x9ea3a5), [0., 2.955, z], [0.46, 0.25, 0.07], 0.02, 'z', 3.);
        for d in SIDES {
            let face = |x: f64, y: f64| [d * x, y, z + d * 0.0362];
            m.sheet(indoor(0.20), rgb(0x15191c), &face, -0.215, 2.845, 0.215, 3.062, None);
        }
    }
    // 선반 위의 짐
    for _ in 0..7 {
        let (s, z, w) = (if chance() < 0.5 { -1. } else { 1. }, mix(z0 + 0.6, z1 - 0.6, chance()), mix(0.35, 0.6, chance()));
        let c = [0x23252b, 0x3a4c66, 0x6a3a34, 0x77705f][(chance() * 3.99) as usize];
        m.housing(indoor(0.3), rgb(c), [s * 1.06, SHELF + 0.125, z], [0.36, 0.25, w], 0.05, 'z', 2.);
    }
}

/// 문간 양쪽 칸막이와 승강문 너머로 보이는 바닥, 손잡이, 조명. 객실 반대편 유리문은 근경에만 둔다.
fn entrance(m: &CoachMesh, kind: Kind, full: bool) {
    let (door, near) = (kind.door(), lining_start(kind));
    let [z0, z1] = room(kind);
    // 문간은 노란 등 아래라 바닥이 풀빛, 벽이 누런빛으로 보인다.
    m.quad(STUDDED, rgb(0x566a4c), [-1.16, FLOOR, near], [-1.16, FLOOR, z0], [1.16, FLOOR, z0], [1.16, FLOOR, near], None, None, None);
    for s in SIDES {
        m.box_(STEEL, SILVER, [s * 1.165, FLOOR + 0.004, door], [0.07, 0.014, 0.88]);
    }
    // 문간의 칸막이: 객실 쪽은 유리문, 연결 통로 쪽은 주황 벽과 통로 문
    let cross_wall = |z: f64, c: f64, glow: f64| {
        for s in SIDES {
            m.box_(indoor(glow), c, [s * 0.87, 2.08, z], [0.93, 2.04, 0.04]);
        }
        m.box_(indoor(glow), c, [0., 2.98, z], [0.82, 0.24, 0.04]);
    };
    cross_wall(z0, rgb(0xb59c6c), 0.40);
    // 객실 양 끝의 유리문: 금속 틀, 짙은 유리, 세로 손잡이와 눈높이의 띠(사진 rts-025·031)
    let glass_door = |z: f64, d: f64| {
        let at = |x: f64, y: f64, out: f64| [x, y, z + d * out];
        let frame = rgb(0xb9bdbb);
        for (c, w, h, x, y) in [(frame, 0.05, 1.96, -0.43, 2.04), (frame, 0.05, 1.96, 0.43, 2.04), (frame, 0.91, 0.06, 0., 2.99), (rgb(0x9b9d99), 0.81, 0.09, 0., 1.105)] {
            m.box_(indoor(0.42), c, at(x, y, 0.012), [w, h, 0.03]);
        }
        m.box_(finish(0.10, 0.02, 0.30, 1.), rgb(0x4d4334), at(0., 2.055, 0.006), [0.81, 1.81, 0.008]);
        m.box_(indoor(0.40), rgb(0xa7b0ae), at(0., 2.12, 0.0115), [0.78, 0.022, 0.002]);
        saloon::door(m, z, d);
        // 호차 자리의 짙은 판과 금지 표시 둘
        m.box_(indoor(0.30), rgb(0x3b3f41), at(0., 2.86, 0.0115), [0.13, 0.09, 0.002]);
        for x in [-0.30, 0.20] {
            m.rod(indoor(0.44), rgb(0xc43a30), at(x, 2.40, 0.010), at(x, 2.40, 0.0135), 0.034, 16., 0.034, true);
            m.rod(indoor(0.44), rgb(0xe6e3da), at(x, 2.40, 0.0135), at(x, 2.40, 0.0145), 0.025, 16., 0.025, true);
        }
    };
    glass_door(z0 + 0.022, 1.);
    if full {
        glass_door(z1 + 0.028, -1.);
    }
    // 그 옆의 난방 상자
    for s in SIDES {
        m.box_(indoor(0.34), rgb(0xa08c62), [s * 0.72, FLOOR + 0.36, z0 - 0.12], [0.50, 0.72, 0.20]);
        m.box_(indoor(0.20), rgb(0x3a372e), [s * 0.72, FLOOR + 0.725, z0 - 0.12], [0.44, 0.012, 0.15]);
        m.box_(indoor(0.40), rgb(0xc8322a), [s * 0.72, 2.42, z0 - 0.025], [0.14, 0.26, 0.012]);
    }
    cross_wall(door - 0.85, rgb(0xb8653f), 0.40);
    m.box_(indoor(0.22), rgb(0x32383a), [0., 1.96, door - 0.90], [0.80, 1.80, 0.02]);
    vestibule(m, door);
}
/// 문짝 하나. 중간차의 좌표로 만들고 끝 객차는 마디를 옮긴다.
pub fn leaf(s: f64, first: bool) -> Shapes {
    let empty = || CoachMesh::new(false, false, false);
    let (m, glass) = (empty(), empty());
    let zs = [LEAF[0] + 0.006, LEAF[1] - 0.006];
    shell::leaf_plate(&m, s, first, zs);
    flank(&glass, finish(0.05, 0., 0., 14.), s, [1.7, 2.6], &zs, -0.010);
    let edge = |y: f64, z: f64, t: f64| [s * (width(y) - t), y, z];
    // rts-020·022의 이동식 문짝. 바깥 창 구멍과 같은 둥근 모서리를 문 두께까지 연장한다.
    let jamb = |w: f64, h: f64, r: f64, t: f64| -> Vec<V> { rounded(-6.46, 2.145, w, h, r, 4.).into_iter().map(|[z, y]| edge(y, z, t)).collect() };
    let gasket = rgb(0x262729);
    let (a, b) = (jamb(0.40, 0.71, 0.10, -0.006), jamb(0.40, 0.71, 0.10, 0.048));
    m.loft(RUBBERY, gasket, &jamb(0.437, 0.747, 0.1185, -0.003), &a, true);
    m.loft(RUBBERY, gasket, &a, &b, true);
    m.loft(RUBBERY, gasket, &b, &jamb(0.47, 0.763, 0.11, 0.046), true);
    // 셰이더의 표시판과 같은 중심. 이 부분도 문과 함께 움직인다.
    let z = Kind::Middle.door() + 0.245;
    let at = |y, out: f64| edge(y, z, -out);
    m.housing(STEEL, rgb(0xd5d4cd), at(1.55, 0.007), [0.013, 0.26, 0.13], 0.017, 'x', 2.);
    m.box_(RUBBERY, DARK, at(1.611, 0.015), [0.012, 0.056, 0.055]);
    m.box_(STEEL, rgb(0x686863), at(1.505, 0.016), [0.012, 0.099, 0.043]);
    m.rod(STEEL, SILVER, at(1.24, 0.001), at(1.24, 0.011), 0.030, 10., 0.030, true);
    m.rod(RUBBERY, DARK, at(1.24, 0.01), at(1.24, 0.014), 0.013, 8., 0.013, true);
    Shapes::pack(m, glass, empty())
}
/// 문이 열릴 때 나오는 아래 발판 하나. 다 나온 자리로 만든다.
pub fn step(s: f64) -> Shapes {
    let empty = || CoachMesh::new(false, false, false);
    let m = empty();
    m.box_(STEEL, rgb(0xc6c5bf), [s * 1.50, 0.62, 0.], [0.30, 0.026, 0.92]);
    m.box_(STEEL, rgb(0xd6d4cc), [s * 1.638, 0.6345, 0.], [0.022, 0.006, 0.90]);
    for k in 0..5 {
        m.box_(STEEL, rgb(0x8b8a85), [s * (1.38 + 0.046 * k as f64), 0.636, 0.], [0.012, 0.010, 0.90]);
    }
    for d in SIDES {
        m.box_(STEEL, rgb(0x6d6c68), [s * 1.34, 0.60, d * 0.40], [0.56, 0.03, 0.035]);
    }
    Shapes::pack(m, empty(), empty())
}
/// 차마다 다른 글자: 호차 번호판, 좌석 범위.
pub fn labels(kind: Kind, number: usize, style: &Style) -> CoachMesh {
    let m = CoachMesh::new(false, false, false);
    let plate = style.number(number);
    for s in SIDES {
        let at = |z: f64, y: f64| [s * (width(y) + 0.005), y, z];
        let door = kind.door();
        for z in [door - 0.77, kind.stop() - 0.71] {
            label(&m, plate, &at, s, z, 1.77, 0.25, 0.25);
            // 글자판의 유일한 좌석 표기는 14D ← 1A다. 다른 열수와 반대 방향에는 그리지 않는다.
            if matches!(number, 1 | 5 | 6 | 8 | 11 | 13 | 15 | 17 | 18) && ((z < 0.) == (s > 0.)) {
                label(&m, style.print("seats"), &at, s, z, 2.05, 0.36, 0.18);
            }
        }
    }
    m
}
/// 문 옆 표시기의 판. 홀수 호차는 열차 번호, 짝수 호차는 행선을 보인다.
pub fn boards(kind: Kind, number: usize) -> CoachMesh {
    let m = CoachMesh::new(false, false, false);
    let page = super::signs::PAGES[usize::from(number % 2 == 0)];
    for s in SIDES {
        let at = |z: f64, y: f64| [s * (width(y) + 0.005), y, z];
        label(&m, page, &at, s, kind.door() - 1.215, 2.43, 0.45, 0.14);
    }
    m
}

#[cfg(test)]
mod saloon_tests {
    use super::*;
    use crate::model::{CoachGeometry, Shape};
    use crate::train::intercity::{cross, minus};

    // 지정한 밝기의 면에 처음 닿을 때의 광선 계수. 점등면과 가림판을 따로 검사한다.
    fn hit(g: &CoachGeometry, from: V, dir: V, glow: Option<u8>) -> f64 {
        let dot = |a: V, b: V| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let point = |k: u32| g.vertices[k as usize].position.map(f64::from);
        let mut best = f64::INFINITY;
        for tri in g.indices.chunks_exact(3) {
            if glow.is_some_and(|v| g.vertices[tri[0] as usize].finish[2] != v) {
                continue;
            }
            let a = point(tri[0]);
            let (b, c) = (minus(point(tri[1]), a), minus(point(tri[2]), a));
            let (p, d) = (cross(dir, c), minus(from, a));
            let det = dot(b, p);
            if det.abs() < 1e-12 {
                continue;
            }
            let q = cross(d, b);
            let (u, v, t) = (dot(d, p) / det, dot(dir, q) / det, dot(c, q) / det);
            if u >= -1e-6 && v >= -1e-6 && u + v <= 1.000001 && t > 0. {
                best = best.min(t);
            }
        }
        best
    }

    #[test]
    fn assembled_cars_have_their_own_seat_counts() {
        // 조립된 근거리 모형에서 머리받이의 벨벳만 센다. 기본 차체와 덧붙인 좌석의 중복도 잡는다.
        let crest = |g: &CoachGeometry| g.vertices.iter().filter(|v| v.finish[3] == 25 && f64::from(v.position[1]) > FLOOR + 1.18).count();
        let m = CoachMesh::new(false, false, false);
        seat_back(&m, [0., FLOOR, 0.], 1., WHITE, 0.45);
        let unit = crest(&m.take().body);
        assert!(unit > 0);
        let set = super::super::ktx_set();
        let fixed: [usize; 20] = [0, 56, 23, 35, 32, 55, 56, 60, 56, 60, 60, 56, 60, 56, 60, 56, 60, 56, 56, 0];
        assert_eq!(set.cars.len(), fixed.len());
        for (i, car) in set.cars.iter().enumerate() {
            let vertices: usize = car
                .near
                .iter()
                .map(|&d| {
                    let Shape::Coach(g) = &set.model.draws[d].shape else { panic!() };
                    crest(g)
                })
                .sum();
            assert_eq!(vertices, unit * fixed[i], "{i}호차");
        }
        assert_eq!(fixed.iter().sum::<usize>(), 953);
        assert_eq!(fixed.iter().sum::<usize>() + WHEELCHAIR_BAYS.len(), SPEC.seats.value as usize);
    }

    #[test]
    fn arms_clear_the_aisle_and_facing_rows_leave_room_for_the_table() {
        for i in 1..=18 {
            let aisle = ROOMS[i].floors[1];
            let mut previous: Option<Row> = None;
            let mut tables = 0;
            seat_rows(i, |row| {
                assert!(row.z - 0.45 > aisle.z[0] && row.z + 0.45 < aisle.z[1], "{i}호차 {}", row.index);
                for x in row.arms {
                    assert!(x + 0.022 < aisle.x[0] || x - 0.022 > aisle.x[1], "{i}호차 {x}");
                }
                if let Some(p) = previous.take() {
                    if row.facing != p.facing {
                        assert_eq!((p.index, row.index), (7, 8));
                        assert!(p.facing > 0. && row.facing < 0.);
                        assert!((row.z - p.z - 0.93 - TABLE_GAP).abs() < 1e-6);
                        tables += 1;
                    }
                } else if i == 5 {
                    assert_eq!(row.places, &[-1.07, -0.59, 1.07]);
                }
                previous = Some(row);
            });
            assert_eq!(tables, if (2..=5).contains(&i) { 0 } else { 1 });
        }
    }

    #[test]
    fn ktx_door_views_reach_the_same_post_and_partition_at_both_levels() {
        // 창 한가운데에서 안벽의 개구를 지난 광선. 한쪽은 문설주, 반대쪽은 연결 통로의 주황 벽을 본다.
        for (kind, number) in [(Kind::Middle, 6), (Kind::First, 2), (Kind::End, 1)] {
            let near = coach_near(kind, 37, number);
            let mid = coach_mid(kind, false);
            for s in SIDES {
                let from = [s * 1.334, 2.145, kind.door() + 0.14];
                for (slope, wall, glow) in [(0.95, 0.42, 11), (-1.25, -0.83, 13)] {
                    let ray = [-s, -0.28, slope];
                    let at = (wall - 0.14) / slope;
                    for g in [&near.body, &mid.body] {
                        let first = hit(g, from, ray, None);
                        assert!((first - at).abs() < 1e-5, "{number} {s} {slope} {first}");
                        assert_eq!(first, hit(g, from, ray, Some(glow)));
                    }
                }
            }
        }
    }

    #[test]
    fn vestibule_fixtures_clear_the_door_and_leave_the_three_lamps_exposed() {
        let m = CoachMesh::new(false, false, false);
        vestibule(&m, 0.);
        let g = m.take().body;
        for v in &g.vertices {
            let [x, y, z] = v.position.map(f64::from);
            if y <= 3.15 && z.abs() <= 0.45 {
                assert!(x.abs() < width(y) - 0.045, "{x} {y} {z}");
            }
            if (0.88..=2.75).contains(&y) {
                assert!(z.abs() > 0.38, "{x} {y} {z}");
            }
        }
        for x in [-0.57, 0., 0.57] {
            let first = |glow| hit(&g, [x, 2., 0.], [0., 1., 0.], glow);
            assert!(first(Some(128)).is_finite());
            assert_eq!(first(None), first(Some(128)));
        }
    }

    #[test]
    fn cover_wraps_the_closed_back_in_both_directions() {
        for f in SIDES {
            for wide in [0.45, 0.52] {
                let m = CoachMesh::new(false, false, false);
                seat_back(&m, [0.; 3], f, rgb(0x17426f), wide);
                let g = m.take().body;
                assert!(g.vertices.len() <= 192 && g.indices.len() <= 218 * 3);
                // 머리 덮개의 앞에서 정수리를 지나 뒤까지. 14는 등판, 18은 흰 천이다.
                let center = [0., 1.125, -f * (0.17 + 0.725 * 0.27)];
                for i in 0..=72 {
                    let (s, c) = (js::PI * i as f64 / 72.).sin_cos();
                    let dir = [0., s, f * (c - s * 0.27)];
                    let gap = (hit(&g, center, dir, Some(18)) - hit(&g, center, dir, Some(14))) * s.hypot(dir[2]);
                    assert!((0.002..0.003).contains(&gap), "{f} {wide} {i} {gap}");
                }
                let sheet: Vec<_> = g.vertices.iter().filter(|v| v.finish[2] == 18).map(|v| v.position.map(f64::from)).collect();
                let high = sheet.iter().map(|p| p[1]).fold(0., f64::max);
                let width = 2. * sheet.iter().map(|p| p[0].abs()).fold(0., f64::max);
                let drop = |side: f64| high - sheet.iter()
                    .filter(|p| side * f * (p[2] - center[2]) > 0.)
                    .map(|p| p[1]).fold(high, f64::min);
                assert!((0.25..=0.40).contains(&(drop(-1.) / width)));
                assert!(drop(1.) > 2. * drop(-1.));
                assert!((0.57..0.63).contains(&(width / (2. * CREST[0][1] * wide))));
                // 중앙의 천 바깥에서도 위가 열려 있지 않다.
                let shoulder = [0.30 * wide, center[1], center[2]];
                assert!((hit(&g, shoulder, [0., 1., -f * 0.27], None) - 0.067).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn reading_light_glass_sits_inside_the_unlit_metal_rim() {
        for s in SIDES {
            let m = CoachMesh::new(false, false, false);
            reading_light(&m, s, 0.);
            let g = m.take().body;
            assert_eq!(g.indices.len() / 3, 62);
            let mut lens = 0;
            for v in &g.vertices {
                let [x, y, z] = v.position.map(f64::from);
                let across = s * x - 1.06;
                let depth = 2.6325 - across * (0.021 / 0.13) - y;
                assert!(across.abs() < 0.065 && z.abs() < 0.094);
                assert!((-0.0001..0.0141).contains(&depth));
                assert!(v.finish[2] < 32 && v.finish[3] == 1);
                if v.finish[2] == 10 && z * s < 0. {
                    assert!((depth - 0.010).abs() < 1e-5);
                    lens += 1;
                }
            }
            assert_eq!(lens, 6 * 4);
        }
    }

    #[test]
    fn ceiling_lights_are_exposed_from_both_ends() {
        for kind in [Kind::End, Kind::First, Kind::Middle] {
            let m = CoachMesh::new(false, false, false);
            let bays = window_bays(kind);
            for s in SIDES {
                ceiling(&m, s, [kind.door() + 0.97, kind.stop() - 0.32], &bays, Decor::Ktx(kind == Kind::First));
            }
            let g = m.take().body;
            // 기존 648개 중 양쪽 각각 7줄×9칸과 연속판 한 장을 네 폭으로 나눈다.
            let panels = 2 * (7 * 9 + 1);
            // 양쪽의 천장판 각 28장에 가로 이음 옆 18 mm 폭 두 개를 더한다.
            let transverse = 2 * 28 * 4 * 2 * 2;
            assert_eq!(g.indices.len(), (648 + panels * 6 + transverse) * 3);
            for glow in [102, 109] {
                assert_eq!(g.vertices.iter().filter(|v| v.finish[2..] == [glow, 1]).count(), 2 * 4);
            }
            let grain = g.vertices.iter().filter(|v| v.finish[3] == 27);
            assert_eq!(grain.clone().filter(|v| v.position[1] < 2.70).count(), 2 * 9 * (4 + 1) * 4);
            assert_eq!(grain.filter(|v| v.position[1] > 2.90).count(), 2 * 19 * 3 * 4 * 4);
            for pair in bays.windows(2) {
                let z = (pair[0][1] + pair[1][0]) * 0.5;
                for edge in [z - 0.003, z + 0.003] {
                    let seam = g.vertices.iter().filter(|v| v.finish == [153, 5, 13, 1] && (f64::from(v.position[2]) - edge).abs() < 1e-6);
                    assert_eq!(seam.count(), 2 * 9 * 2);
                }
                assert!(hit(&g, [0.20, 2.4, z], [0., 1., 0.], Some(13)).is_finite());
            }
            for eye in [[0., 2.75, 4.6], [0.1, 2.50, -3.], [-0.59, 2.13, -2.]] {
                for s in SIDES {
                    for t in [0.05, 0.50, 0.95] {
                        let dir = minus([s * mix(0.336, 0.404, t), mix(3.076, 3.081, t), 1.], eye);
                        let light = hit(&g, eye, dir, Some(109));
                        assert!((light - 1.).abs() < 1e-5);
                        assert!((light - hit(&g, eye, dir, None)).abs() < 1e-5);
                    }
                }
            }
        }
    }

    #[test]
    fn ceiling_grain_keeps_a_single_light_falloff_and_obeys_the_room_switch() {
        use super::super::Circuits;
        for kind in [Kind::First, Kind::Middle] {
            let m = CoachMesh::new(false, false, false);
            for s in SIDES {
                ceiling(&m, s, room(kind), &window_bays(kind), Decor::Ktx(kind == Kind::First));
            }
            let g = std::sync::Arc::new(m.take().body);
            let grain = || g.vertices.iter().filter(|v| v.finish[3] == 27 && v.position[1] > 2.90);
            let centre = g.vertices.iter().filter(|v| v.position[0].abs() < 0.32 && v.finish[2] == 19);
            let gloss = centre.map(|v| v.finish[0]).max().unwrap();
            assert!(grain().all(|v| v.finish[0] > gloss && v.color[..3].iter().all(|&c| c < 255)));
            for s in SIDES {
                let mut previous = 0;
                for x in [1.335, 0.800, 0.486, 0.404] {
                    let light =
                        grain().filter(|v| (f64::from(v.position[0]) - s * x).abs() < 1e-5).map(|v| v.color[1]).max().unwrap();
                    assert!(light > previous);
                    previous = light;
                }
            }
            let off = Circuits { saloon: false, ..Circuits::ON }.wire(&g, false);
            assert!(off.vertices.iter().all(|v| v.finish[2] == 0));
        }
    }

    #[test]
    fn warm_lamps_split_only_above_the_large_first_class_windows() {
        for kind in [Kind::End, Kind::Middle, Kind::First] {
            let m = CoachMesh::new(false, false, false);
            let bays = window_bays(kind);
            for s in SIDES {
                ceiling(&m, s, room(kind), &bays, Decor::Ktx(kind == Kind::First));
                saloon::shelf(&m, s, room(kind), &bays, kind);
            }
            let g = m.take().body;
            for s in SIDES {
                for (i, &[a, b]) in bays.iter().enumerate() {
                    for t in [0.28, 0.50, 0.72] {
                        let p = [s * 1.249, 2.2, mix(a, b, t)];
                        let blocked = kind == Kind::First && i < 8 && t == 0.50;
                        let y = hit(&g, p, [0., 1., 0.], None) + p[1];
                        assert!((y - if blocked { 2.617 } else { 2.620 }).abs() < 1e-5);
                    }
                }
            }
        }
    }

    #[test]
    fn rear_bulkhead_meets_both_side_walls_above_and_below_the_racks() {
        let m = CoachMesh::new(false, false, false);
        saloon::end_wall(&m, 0.);
        let g = m.take().body;
        assert_eq!(g.indices.len() / 3, 20);
        for s in SIDES {
            for x in [1.301, 1.320, 1.334] {
                for y in [1.40, 2.32, 2.84, 2.96] {
                    let t = hit(&g, [s * x, y, -0.50], [0., 0., 1.], None);
                    assert!((0.51..0.531).contains(&t));
                }
            }
        }
    }
}
