//! KTX-산천(2010년, 10량). 동력차 둘, 끝 객차 둘, 관절 대차로 이은 중간 객차 여섯. SRT도 같은 뼈대를 쓴다(srt.rs).
//!
//! 공개 제원: 편성 201 m, 동력차 22.7×2.814×4.062 m, 객차 너비 2.970 m와 높이 3.48 m, 축간 거리 3 m.
//! 앞머리, 창, 문, 도장의 자리는 옆과 앞에서 찍은 사진의 비율로 읽었다.
//! 도장의 경계, 이음선, 창 구멍은 shaders/glsl/sancheon*.glsl이 같은 좌표로 그린다.
use super::parts::{COATED, FRONT, IRON, RUBBERY, STEEL, TAIL, ellipsoid, finish, indoor, passenger, skin};
use super::rig::{Cab, CarPlan, Curve, Floor, Joint, Motion, Part, Proof, Rig, Room, Screen, Signal, Spec, guess, source};
use super::{Align, Arc, Baseline, Car, Detail, Draw, Euler, Font, LETTERS, Mat, Material, Matrix4, Model, Program, Shape, Shapes, Side, Surfaces, canvas_map, color, hex, mat, posed, v3};
use crate::js;
use crate::material::Param;
use crate::operators::{Operator, Slot, paint};
use crate::train::geometry::*;
use crate::train::util::rgb;

mod desk;
mod saloon;
mod shell;

const SKIN: [Mat; 2] = [mat("sancheon"), mat("sancheon tail")];
const PANE_MAT: [Mat; 2] = [mat("sancheon glass"), mat("sancheon glass tail")];

const TIP: f64 = -11.35;
const REAR: f64 = 11.17;
/// 동력차 대차의 중심. 코끝에서 6.0 m와 20.0 m다.
const TRUCKS: [f64; 2] = [TIP + 6., TIP + 20.];
const BELT: f64 = 0.92;
const CROWN: f64 = 4.062;
const DARK: f64 = rgb(0x1b1c1e);
const FRAME: f64 = rgb(0x4d4c49);
const SILVER: f64 = rgb(0xb7b8b4);
const GREY: f64 = rgb(0x8d9093);

/// 등의 회로. 전원마다 따로 켜고 끈다. 재질의 값만 바꾸므로 형상을 다시 만들지 않는다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lights {
    pub head: bool,
    pub tail: bool,
    /// 객차 옆면의 붉은 표지등.
    pub marker: bool,
    /// 옆면의 행선 표시기와 객실의 안내 화면.
    pub sign: bool,
    pub saloon: bool,
    pub cab: bool,
    /// 운전대의 화면과 단추.
    pub desk: bool,
}
impl Lights {
    /// 영업 중. `rear`는 맨 뒤 동력차다. 앞을 보기 좋게 운전실의 등은 끄고 달린다.
    pub const fn running(rear: bool) -> Self {
        Self { head: !rear, tail: rear, marker: true, sign: true, saloon: true, cab: false, desk: !rear }
    }
    fn params(self) -> Vec<(&'static str, Param)> {
        let on = |list: &[bool]| list.iter().map(|b| *b as u8 as f64).collect::<Vec<_>>();
        vec![("outerLamps", on(&[self.head, self.tail, self.marker, self.sign]).into()), ("innerLamps", on(&[self.saloon, self.cab, self.desk]).into())]
    }
}
/// 만든 뒤에 회로를 바꾼다. `rear`면 맨 뒤 동력차, 아니면 앞 동력차와 모든 객차다. 행선 표시기의 글자는 객차에만 있다.
pub fn switch(kit: &Surfaces, rear: bool, lights: Lights) {
    for key in [SKIN[rear as usize], PANE_MAT[rear as usize]] {
        kit.edit(key, false, |m| lights.params().into_iter().for_each(|(name, value)| m.set_param(name, value)));
    }
    if !rear {
        for key in [mat("sancheon print"), mat("srt print")].into_iter().filter(|k| kit.has(*k)) {
            kit.edit(key, false, |m| m.emissive_intensity = if lights.sign { SIGN_GLOW } else { 0. });
        }
    }
}
const SIGN_GLOW: f64 = 1.6;
/// 운전실의 것은 객실이 아니라 운전실 등을 받는다.
fn cab_finish(f: Finish) -> Finish {
    if f.v[3] == 1. { finish(f.v[0], f.v[1], f.v[2], 5.) } else { f }
}
/// 스스로 빛나는 화면: 6 안내 표시, 7 운전대.
const fn display(glow: f64, part: f64) -> Finish {
    finish(0.3, 0., glow, part)
}

/// 두 차종이 다른 곳: 도장, 호차별 정원과 좌석 간격, 객실의 색, 표기.
pub struct Look {
    pub srt: bool,
    pub print: Mat,
    pub number: &'static str,
    /// 팔리는 좌석과 전동휠체어 두 자리. 문간의 접의자, 입석, 동력차는 제외.
    pub capacity: [usize; 8],
    /// 일반실, 특실 좌석 중심 간격(m).
    pub pitch: UV,
    /// 특실과 일반실 의자의 천.
    pub cloth: [f64; 2],
    /// 의자 천의 무늬: 산천은 흩뿌린 점(특실 13, 일반실 8), SRT의 일반실은 마름모.
    pub weave: [f64; 2],
    /// 특실 의자의 어깨 띠와 머리받침.
    pub trim: [f64; 2],
    pub rest: f64,
    pub wall: f64,
    pub carpet: f64,
}
impl Look {
    const fn part(&self, n: f64) -> f64 {
        if self.srt { n + 20. } else { n }
    }
}
const LOOK: Look = Look {
    srt: false,
    print: mat("sancheon print"),
    number: "16",
    // 110000호대 16호기. 카페가 남은 109호기와 후기형은 다르다.
    // https://www.korail.com/ticket/train/trainGuide/seatingPlan 산천 A형
    capacity: [45, 52, 30, 44, 48, 48, 52, 60],
    // https://ktxmagazine.kr/wp-content/uploads/2026/02/2603.pdf#page=89
    pitch: [0.98, 1.12],
    cloth: saloon::CLOTH,
    weave: [13., 8.],
    trim: saloon::TRIM,
    rest: rgb(0xd6d5d0),
    wall: rgb(0xcfcbc2),
    carpet: rgb(0x55595a),
};

// ---------------------------------------------------------------- 제원
const fn power(turned: bool) -> CarPlan {
    CarPlan { name: "동력차", faces: [-11.35, 11.35], bogies: TRUCKS, shared: [false; 2], driven: 4, floor: CAB_FLOOR, turned }
}
/// 끝 객차. 제 좌표에서는 관절이 앞(-z), 동력차와 이은 쪽이 뒤다.
const fn end(turned: bool) -> CarPlan {
    CarPlan { name: "일반실", faces: [-10.85, 10.85], bogies: [-10.85, 7.93], shared: [true, false], driven: 0, floor: FLOOR, turned }
}
const fn trailer(name: &'static str, turned: bool) -> CarPlan {
    CarPlan { name, faces: [-9.35, 9.35], bogies: [-9.35, 9.35], shared: [true; 2], driven: 0, floor: FLOOR, turned }
}
pub const CARS: [CarPlan; 10] = [
    power(false), end(true), trailer("일반실", true), trailer("특실", true), trailer("일반실", true),
    trailer("일반실", false), trailer("일반실", false), trailer("일반실", false), end(false), power(true),
];
/// 기동 견인력 210 kN이 8,800 kW에 닿는 151 km/h까지 이어지고 그 뒤로는 속도에 반비례한다.
pub const TRACTION: Curve = &[[0., 210.], [150., 210.], [175., 181.], [200., 158.4], [225., 140.8], [250., 126.7], [275., 115.2], [305., 103.9]];
pub const BRAKING: Curve = &[[0., 0.95], [160., 0.88], [200., 0.75], [300., 0.55]];
pub const WIKI: &str = "영문 위키백과 KTX-Sancheon";
pub const KORAIL: &str = "한국철도공사 차량 안내";
const SPEC: Spec = Spec {
    name: "KTX-산천",
    cars: &CARS,
    width: source(2.970, KORAIL),
    height: source(4.062, WIKI),
    axle_base: source(3.0, WIKI),
    wheel: guess(0.92, "같은 계열 차량의 값과 사진의 비율"),
    weight: source(403., KORAIL),
    seats: source(379, KORAIL),
    top_speed: source(305., KORAIL),
    power: source(8_800., KORAIL),
    traction: guess(TRACTION, "기동 견인력 210 kN과 출력 8,800 kW에서 계산. 곡선의 모양은 추정"),
    braking: guess(BRAKING, "300 km/h에서 비상 제동 거리 3,300 m인 것보다 약하게 어림"),
    start_acceleration: source(0.45, KORAIL),
    emergency_deceleration: source(1.06, WIKI),
    electric_brake: source("회생과 발전", WIKI),
    supply: source("교류 25 kV 60 Hz", KORAIL),
    signals: source(&[Signal::Ats, Signal::Atp, Signal::Tvm], KORAIL),
    pantographs: guess(2, "동력차마다 하나. 사진"),
};
const CAB_FLOOR: f64 = 1.72;
/// 끝 객차 8호차 15열과 간격 .98 m를 지키도록 기기실 쪽 칸막이를 0.80 m 옮긴 추정.
const END_WALL: f64 = 8.15;
/// 코끝에서 운전석 가운데까지.
const SEAT: f64 = 3.74;
/// 운전대의 기운 면에 박힌 화면. 운전대가 휘어서 바깥 화면일수록 뒤로 온다.
const fn console_face(x: f64, y: f64, rise: f64) -> V {
    let t = (y - 2.51) / 0.26;
    let u = x / (1.05 - 0.21 * t);
    [x, y, TIP + 2.86 - 0.19 * t + 0.20 * u * u + rise]
}
const fn screen(name: &'static str, x: f64, w: f64) -> Screen {
    let (l, r) = (x - w * 0.5, x + w * 0.5);
    let (a, b, c, d) = (console_face(l, 2.735, 0.014), console_face(r, 2.735, 0.014), console_face(r, 2.555, 0.014), console_face(l, 2.555, 0.014));
    Screen { name, corners: [a, b, c, d] }
}
// G03 (140751) https://www.korea.net/upload/content/editImage/Seoul_Gyeonggang_Line_KTX_03.jpg
// SRT 609 (열번, 실내 차호 불명) https://m.asiatime.co.kr/article/20210609500428
// 양쪽의 넓은 화면 사이에 세로 화면 둘과 차단기 열이 보인다. 정확한 치수와 16·303호 적용은 추정.
const SCREENS: [Screen; 4] =
    [screen("운전 정보", -0.359, 0.258), screen("신호와 속도", -0.095, 0.143), screen("보조 정보", 0.095, 0.143), screen("고장 안내", 0.578, 0.242)];
/// 앞유리와 옆창을 기준으로 잡은 눈의 위치. 사진에서 가려진 착좌점은 실측할 수 없다.
pub const CAB: Cab = Cab {
    eyes: [[0., 2.90, TIP + SEAT - 0.16], [0., 2.90, TIP + SEAT - 0.16]],
    screens: &SCREENS,
    floor: CAB_FLOOR,
    proof: Proof::Guess("창과 착좌 위치에서 어림. 계기 배치는 140751과 SRT 609호의 우후방 사진으로 추정"),
};
const fn walk(x: [f64; 2], z: [f64; 2], y: f64) -> Floor {
    Floor { x, z, y: [y, y] }
}
/// 제 좌표로 적은 바닥: 연결 통로, 문간, 문 양쪽의 단, 객실 통로.
const fn floors(style: usize, first: bool) -> [Floor; 7] {
    let (m, stop) = if style == 1 { (-7.715, -10.85) } else { (-6.215, -9.35) };
    let z0 = m + 0.915;
    let z1 = if style == 1 { END_WALL } else { 8.85 };
    [
        walk([-0.38, 0.38], [stop, m - 0.75], FLOOR),
        walk([-1.18, 1.18], [m - 0.75, z0], FLOOR),
        walk([-1.32, -1.18], [m - 0.56, m + 0.56], 0.95),
        walk([1.18, 1.32], [m - 0.56, m + 0.56], 0.95),
        walk([-1.46, -1.32], [m - 0.56, m + 0.56], 0.76),
        walk([1.32, 1.46], [m - 0.56, m + 0.56], 0.76),
        walk(aisle(first), [z0, z1], FLOOR),
    ]
}
const MIDDLE_FLOORS: [Floor; 7] = floors(0, false);
const END_FLOORS: [Floor; 7] = floors(1, false);
const FIRST_FLOORS: [Floor; 7] = floors(0, true);
const CAB_FLOORS: [Floor; 1] = [walk([-0.95, 0.95], [TIP + 3.3, TIP + 5.5], CAB_FLOOR)];
const fn room(car: usize) -> Room {
    Room {
        car,
        floors: match car {
            0 | 9 => &CAB_FLOORS,
            1 | 8 => &END_FLOORS,
            3 => &FIRST_FLOORS,
            _ => &MIDDLE_FLOORS,
        },
    }
}
pub const ROOMS: [Room; 10] = [room(0), room(1), room(2), room(3), room(4), room(5), room(6), room(7), room(8), room(9)];
pub const RIG: Rig = Rig { spec: &SPEC, cab: Some(&CAB), rooms: &shell::ROOMS_16 };

// ---------------------------------------------------------------- 동력차의 겉
/// 점 사이를 넘치지 않게 부드럽게 잇는다.
fn curve(knots: &[[f64; 2]], d: f64) -> f64 {
    let n = knots.len();
    let i = knots.partition_point(|k| k[0] <= d);
    if i == 0 {
        return knots[0][1];
    }
    if i == n {
        return knots[n - 1][1];
    }
    let slope = |i: usize| (knots[i + 1][1] - knots[i][1]) / (knots[i + 1][0] - knots[i][0]);
    let tangent = |i: usize| match i {
        0 => slope(0),
        i if i == n - 1 => slope(n - 2),
        i => {
            let (a, b) = (slope(i - 1), slope(i));
            if a * b <= 0. { 0. } else { 2. * a * b / (a + b) }
        }
    };
    let i = i - 1;
    let h = knots[i + 1][0] - knots[i][0];
    let t = (d - knots[i][0]) / h;
    let (t2, t3) = (t * t, t * t * t);
    knots[i][1] * (2. * t3 - 3. * t2 + 1.) + tangent(i) * h * (t3 - 2. * t2 + t) + knots[i + 1][1] * (3. * t2 - 2. * t3) + tangent(i + 1) * h * (t3 - t2)
}
const HALF: [[f64; 2]; 14] = [
    [0., 0.02], [0.03, 0.19], [0.10, 0.36], [0.20, 0.50], [0.40, 0.62], [0.70, 0.745], [1.05, 0.86], [1.5, 0.99], [2.1, 1.13], [2.8, 1.255], [3.6, 1.34], [4.6, 1.392], [5.66, 1.407], [23., 1.407],
];
const TOP: [[f64; 2]; 18] = [
    [0., 0.94], [0.05, 1.04], [0.15, 1.155], [0.30, 1.30], [0.42, 1.41], [0.70, 1.70], [1.08, 2.10], [1.2, 2.185], [1.6, 2.42], [2.2, 2.78], [2.84, 3.13], [3.3, 3.35], [3.78, 3.58], [4.6, 3.86], [5.4, 4.0], [6.3, CROWN - 0.01], [8., CROWN], [23., CROWN],
];
const LOW: [[f64; 2]; 9] = [[0., 0.90], [0.03, 0.75], [0.10, 0.61], [0.20, 0.51], [0.40, 0.39], [0.70, 0.285], [1.05, 0.215], [2., 0.145], [23., 0.145]];
const FULL: [[f64; 2]; 7] = [[0., 2.0], [1.05, 2.35], [2., 2.7], [3., 3.15], [4., 3.85], [5.66, 4.8], [8., 5.0]];

/// 코끝에서 `d`인 단면의 한쪽. 아래 가운데에서 허리를 지나 지붕 가운데로 간다.
fn half_ring(d: f64, s: f64, inset: f64, fine: usize) -> Vec<V> {
    let (w, top, low, n) = (curve(&HALF, d) - inset, curve(&TOP, d) - inset, curve(&LOW, d) + inset, curve(&FULL, d));
    let under = mix(2.2, 6., clamp(d / 3.2, 0., 1.));
    let point = |a: f64, h: f64, n: f64| [s * w * js::pow(js::cos(a).abs(), 2. / n), BELT + h * js::pow(js::sin(a), 2. / n), TIP + d];
    let quarter = js::PI / 2.;
    let lower = (0..fine / 3).map(|k| point(quarter * (1. - k as f64 / (fine / 3) as f64), low - BELT, under));
    let upper = (0..=fine).map(|k| point(quarter * k as f64 / fine as f64, top - BELT, n));
    lower.chain(upper).collect()
}
/// 높이 `y`에서의 반너비.
fn width_at(d: f64, y: f64) -> f64 {
    let (w, h, n) = (curve(&HALF, d), curve(&TOP, d) - BELT, curve(&FULL, d));
    w * js::pow((1. - js::pow(((y - BELT) / h).max(0.), n)).max(0.), 1. / n)
}
/// 앞에서 본 자리 (x, y)에서 겉까지의 깊이.
fn depth(x: f64, y: f64) -> f64 {
    let (mut a, mut b) = (0., 8.);
    for _ in 0..40 {
        let c = (a + b) / 2.;
        if curve(&TOP, c) < y || width_at(c, y) < x.abs() { a = c } else { b = c }
    }
    b
}
/// 겉의 점과 바깥을 보는 방향.
fn front(x: f64, y: f64) -> (V, V) {
    let e = 0.01;
    let d = depth(x, y);
    let (dx, dy) = ((depth(x + e, y) - depth(x - e, y)) / (2. * e), (depth(x, y + e) - depth(x, y - e)) / (2. * e));
    let n = js::hypot(&[dx, dy, 1.]);
    ([x, y, TIP + d], [dx / n, dy / n, -1. / n])
}
fn off(x: f64, y: f64, out: f64) -> V {
    let (p, n) = front(x, y);
    [p[0] + n[0] * out, p[1] + n[1] * out, p[2] + n[2] * out]
}
fn flank_at(s: f64, d: f64, y: f64, out: f64) -> V {
    [s * (width_at(d, y) + out), y, TIP + d]
}
fn axis(p: V) -> V {
    [0., js::min(p[1], 1.6) * 0.5 + 0.75, js::max(p[2], TIP + 2.6)]
}
fn stations(from: f64, to: f64, near: bool) -> Vec<f64> {
    let nose = [0., 0.012, 0.03, 0.06, 0.10, 0.15, 0.20, 0.27, 0.34, 0.45, 0.58, 0.70, 0.86, 1.05, 1.2, 1.4];
    let step = if near { 0.13 } else { 0.32 };
    let mid = (1..).map(|k| 1.4 + step * k as f64).take_while(|d| *d < 6.6);
    let far = [6.8, 8.2, 11., 14., 17., 20., REAR - TIP];
    nose.into_iter().chain(mid).chain(far).filter(|d| (from..=to).contains(d)).collect()
}
fn shell(m: &CoachMesh, f: Finish, color: f64, [from, to]: [f64; 2], inset: f64, near: bool) {
    for s in SIDES {
        let rows: Vec<Vec<V>> = stations(from, to, near).into_iter().map(|d| half_ring(d, s, inset, if near { 33 } else { 18 })).collect();
        skin(m, f, color, &rows, axis);
    }
}
fn mesh() -> CoachMesh {
    CoachMesh::new(false, false, false)
}
fn power_shell(m: &CoachMesh, look: &Look, near: bool) {
    shell(m, finish(0.3, 0.05, 0., look.part(40.)), WHITE, [0., REAR - TIP], 0., near);
    let half = |s: f64| half_ring(REAR - TIP, s, 0., 18).iter().map(|p| [p[0], p[1]]).collect::<Vec<UV>>();
    let rear: Vec<UV> = half(1.).into_iter().chain(half(-1.).into_iter().rev()).collect();
    m.fill(COATED, rgb(0x3d3f42), &flat_at(REAR), &rear);
    // 대차 사이의 바닥 기기와 그 위의 어두운 속
    m.box_(IRON, rgb(0x2b2c2d), [0., 0.66, TIP + 13.], [2.3, 0.72, 9.6]);
    m.box_(IRON, rgb(0x202122), [0., 0.98, TIP + 12.6], [2.5, 0.10, 18.0]);
    // 프리셋의 글자 마크. 옆 사진에서 차호와 승무원 문 사이, 옆창 아래에 있다.
    if !look.srt {
        for s in SIDES {
            paint(m, Operator::HighSpeed, Slot::Word, &|z, y| flank_at(s, z - TIP, y, 0.012), TIP + 4.5, 1.65, -s * 1.5, 0.5);
        }
    }
}
pub fn power_mid(look: &Look) -> Shapes {
    power_lod(look, false)
}
fn power_lod(look: &Look, far: bool) -> Shapes {
    let m = mesh();
    power_shell(&m, look, false);
    let glass_start = if look.srt { 0.86 } else { 0.45 };
    shell(&m, finish(0.08, 0., 0., 93.), WHITE, [glass_start, 6.], 0.014, false);
    TRUCKS.iter().for_each(|z| plain_bogie(&m, *z));
    if look.srt {
        m.rod(STEEL, FRAME, [0., 4.30, PANTO - 0.42], [0., 4.50, PANTO + 0.78], 0.05, 5., 0.04, false);
        m.box_(IRON, FRAME, [0., 4.57, PANTO - 0.32], [1.57, 0.05, 0.40]);
    } else {
        shell::distant_fittings(&m, far);
    }
    Shapes::pack(m, mesh(), mesh())
}
fn plain_bogie(m: &CoachMesh, z: f64) {
    m.box_(IRON, rgb(0x33332f), [0., 0.60, z], [2.1, 0.30, 3.4]);
    for d in SIDES {
        for s in SIDES {
            m.rod(STEEL, rgb(0x807d77), [s * 0.68, R, z + d * 1.5], [s * 0.82, R, z + d * 1.5], R, 14., R, true);
            m.box_(IRON, rgb(0x474542), [s * 1.06, 0.52, z + d * 1.5], [0.2, 0.34, 0.4]);
        }
    }
}
pub fn power_near(look: &Look) -> Shapes {
    let (m, glass, text) = (mesh(), mesh(), mesh());
    power_shell(&m, look, true);
    shell(&glass, finish(0.05, 0., 0., look.part(40.)), WHITE, [0.40, 5.6], 0.012, true);
    if look.srt { lamps(&m) } else { shell::optics(&m, true) }
    cab_glazing(&m);
    cab(&m, look);
    // 운전실의 안벽. 유리 자리는 셰이더가 비운다.
    shell(&m, finish(0.7, 0., 0.17, look.part(45.)), WHITE, [1.30, 5.60], 0.045, true);
    overhead(&m);
    roof_gear(&m);
    chin(&m);
    if !look.srt {
        shell::fittings(&m, true);
    }
    power_joint(&m);
    for s in SIDES {
        crew_door(&m, s);
        // 앞 치마 뒤의 받침, 모래관
        for (d, t) in [(4.25, 1.), (18.1, 1.), (7.95, -1.), (21.85, -1.)] {
            let z = TIP + d;
            m.box_(COATED, rgb(0x707376), [s * 1.33, 0.72, z + t * 0.12], [0.03, 0.26, 0.24]);
            m.tube(RUBBERY, DARK, &[[s * 1.02, 0.95, z + t * 0.15], [s * 0.90, 0.5, z - t * 0.12], [s * 0.76, 0.12, z + t * 0.02]], 0.024, 6., false);
        }
        // 차호. 앞 점검 뚜껑 위에 있다.
        let at = |z: f64, y: f64| flank_at(s, z - TIP, y, 0.007);
        label(&text, NUMBER, &at, s, TIP + 2.34, 1.545, 0.54, 0.27);
    }
    Shapes::pack(m, glass, text)
}
/// TFV-05와 TFS-02의 둥근 모서리와 아래 검은 띠. 기존 유리 구멍과 같은 x/y 식을
/// 따르되 평면 사각형 대신 앞머리 단면을 따라 꺾는다. 패킹의 폭·돌출량은 추정이다.
/// http://www.trainfrontview.net/ktx/kr-ktx2e.jpg
/// http://www.trainfrontview.net/ktx/kr120000b.jpg
fn windscreen_loop(clearance: f64, offset: f64) -> Vec<V> {
    let mut points = Vec::new();
    let path = rounded(0., 2.81, 1.65 + 2. * clearance, 1.02 + 2. * clearance, 0.05 + clearance, 5.);
    for (a, b) in path.iter().zip(path.iter().cycle().skip(1)) {
        let steps = if (a[0] - b[0]).abs() > 1. {
            24
        } else if (a[1] - b[1]).abs() > 0.8 {
            16
        } else {
            1
        };
        for i in 0..steps {
            let t = i as f64 / steps as f64;
            let h = mix(a[1], b[1], t);
            let x = mix(a[0], b[0], t) * (1. - 0.045 * (h - 2.2) / 0.825);
            let y = h + x * x * mix(0.02, -0.08, clamp((h - 2.3) / 1.02, 0., 1.));
            points.push(off(x, y, offset));
        }
    }
    points
}
fn cab_glazing(m: &CoachMesh) {
    let inner = windscreen_loop(-0.007, -0.059);
    let lip = windscreen_loop(-0.007, 0.004);
    let edge = windscreen_loop(0.011, 0.008);
    let seam = windscreen_loop(0.028, -0.002);
    m.loft(RUBBERY, DARK, &inner, &lip, true);
    m.loft(RUBBERY, rgb(0x272a2c), &lip, &edge, true);
    m.loft(RUBBERY, rgb(0x17191c), &edge, &seam, true);
    for s in SIDES {
        // JUN-45의 옆 미닫이창 뒤쪽 테두리와 손잡이. 두 모서리를 잇는 살을 내벽까지 접는다.
        let opening = [[4.24, 2.57], [4.84, 2.70], [4.80, 3.14], [4.24, 3.02]];
        let frame = |out: f64| {
            let mut path = Vec::new();
            for (a, b) in opening.iter().zip(opening.iter().cycle().skip(1)) {
                for i in 0..6 {
                    let t = i as f64 / 6.;
                    path.push(flank_at(s, mix(a[0], b[0], t), mix(a[1], b[1], t), out));
                }
            }
            path
        };
        let fg = frame(0.003);
        let back = frame(-0.058);
        m.loft(RUBBERY, DARK, &fg, &back, true);
        m.tube(COATED, rgb(0x474b4e), &fg, 0.012, 6., true);
        m.tube(RUBBERY, DARK, &back, 0.011, 6., true);
        let p = |out, y| flank_at(s, 4.806, y, out);
        m.tube(STEEL, GREY, &[p(-0.033, 2.785), p(-0.089, 2.805), p(-0.089, 2.932), p(-0.033, 2.952)], 0.009, 6., false);
    }
}
/// JUN-40·46의 동력차 뒤 고무막. 객차가 자신의 연결면까지 이어지므로 이쪽 180 mm만 채운다.
/// https://2427junction.com/61z-07241.jpg
fn power_joint(m: &CoachMesh) {
    let cross = |z: f64, w: f64| rounded(0., 2.21, w, 2.31, 0.17, 3.).into_iter().map(|[x, y]| [x, y, z]).collect::<Vec<_>>();
    let mut old = cross(REAR, 2.32);
    for i in 1..=8 {
        let z = mix(REAR, -TIP, i as f64 / 8.);
        let next = cross(z, if i % 2 == 0 { 2.30 } else { 2.39 });
        m.loft(RUBBERY, if i % 2 == 0 { DARK } else { rgb(0x313335) }, &old, &next, true);
        old = next;
    }
    // 지붕의 높이가 바뀌는 곳은 차체보다 좁은 상단 덮개로 마감한다.
    m.housing(RUBBERY, DARK, [0., 3.59, (REAR - TIP) * 0.5], [2.07, 0.58, -TIP - REAR], 0.16, 'z', 4.);
    m.box_(IRON, FRAME, [0., 0.81, (REAR - TIP) * 0.5], [0.43, 0.29, -TIP - REAR]);
}
/// 가운데에서 x만큼 벗어난 지붕의 높이.
fn roof_at(x: f64, d: f64) -> f64 {
    let (w, h, n) = (curve(&HALF, d), curve(&TOP, d) - BELT, curve(&FULL, d));
    BELT + h * js::pow(1. - js::pow((x / w).abs(), n), 1. / n)
}
/// 앞유리 위 천장의 기기함. 지붕 전조등의 몸통을 안에서 가리고, 뒤로 가며 천장에 붙는다.
/// G03과 SRT 609에 윗부분 일부만 보여 내부 형상은 추정이다.
fn overhead(m: &CoachMesh) {
    const HALF_WIDE: f64 = 0.44;
    let dull = finish(0.7, 0., 0.17, 5.);
    let low = [[3.52, 3.300], [3.55, 3.285], [3.88, 3.285], [4.02, 3.325], [4.16, 3.390], [4.62, 3.690]];
    let at = |x: f64, d: f64, down: f64| {
        let roof = roof_at(x, d) - 0.035;
        let k = 1. - js::pow((x / HALF_WIDE).abs().min(1.), 7.);
        [x, mix(roof, roof.min(curve(&low, d)), k * down), TIP + d]
    };
    let row = |d: f64, down: f64| (-14..=14).map(|k| at(HALF_WIDE * js::sin(k as f64 / 14. * js::PI / 2.), d, down)).collect::<Vec<V>>();
    let mut rows = vec![row(3.50, 0.), row(3.505, 0.85)];
    rows.extend(low.iter().map(|p| row(p[0], 1.)));
    rows.push(row(4.72, 0.));
    skin(m, dull, rgb(0x7f8486), &rows, |p| [0., 3.62, clamp(p[2], TIP + 3.75, TIP + 4.2)]);
    // 기운 면의 스피커 구멍과 양옆의 작은 등
    for k in 0..6 {
        let d = 4.22 + 0.035 * k as f64;
        let p = |x: f64, d: f64| {
            let q = at(x, d, 1.);
            [q[0], q[1] - 0.003, q[2]]
        };
        let quad = [p(-0.11, d), p(0.11, d), p(0.11, d + 0.014), p(-0.11, d + 0.014)];
        m.quad(dull, rgb(0x1f2224), quad[0], quad[1], quad[2], quad[3], None, None, None);
    }
    for s in SIDES {
        let q = at(s * 0.25, 4.31, 1.);
        m.rod(dull, rgb(0x2b2e31), [q[0], q[1] + 0.01, q[2]], [q[0], q[1] - 0.007, q[2] + 0.004], 0.034, 14., 0.030, true);
    }
}
fn lip(k: i32, y: f64, back: f64) -> V {
    let u = k as f64 / 9.;
    let d = 1.0 + 1.9 * js::pow(u.abs(), 2.4) + back;
    [u.signum() * width_at(d, 0.9).min(1.24 * u.abs()), y, TIP + d]
}
fn chin(m: &CoachMesh) {
    // 치마 아래의 검은 고무 날과 견인 고리
    let row = |y, back| (-9..=9).map(|k| lip(k, y, back)).collect::<Vec<V>>();
    skin(m, RUBBERY, rgb(0x26282a), &[row(0.185, 0.02), row(0.090, 0.05), row(0.085, 0.09), row(0.185, 0.12)], |p| [p[0] * 0.8, 0.9, p[2] + 0.6]);
    m.box_(IRON, rgb(0x141516), [0.10, 0.44, TIP + 0.33], [0.15, 0.05, 0.05]);
    m.rod(STEEL, rgb(0x55524c), [0.10, 0.42, TIP + 0.40], [0.13, 0.31, TIP + 0.22], 0.022, 8., 0.018, true);
}
fn crew_door(m: &CoachMesh, s: f64) {
    let side = |d: f64, y: f64, out: f64| flank_at(s, d, y, out);
    for d in [6.33, 7.07] {
        // 긴 손잡이와 그 뒤의 홈
        let slot = |z: f64, y: f64| flank_at(s, z - TIP, y, 0.004);
        m.sheet(RUBBERY, DARK, &slot, TIP + d - 0.042, 1.13, TIP + d + 0.042, 2.50, None);
        m.rod(STEEL, rgb(0x9c9e9d), side(d, 1.22, 0.030), side(d, 2.42, 0.030), 0.015, 8., 0.015, true);
        for y in [1.22, 1.82, 2.42] {
            m.rod(STEEL, rgb(0x77797a), side(d, y, -0.01), side(d, y, 0.034), 0.011, 6., 0.011, true);
        }
    }
    // 문 손잡이, 문 아래의 발판 상자와 매단 발판
    m.box_(STEEL, SILVER, side(6.53, 1.33, 0.012), [0.025, 0.030, 0.12]);
    m.box_(COATED, rgb(0x6f7274), side(6.70, 0.80, 0.0), [0.10, 0.16, 0.36]);
    m.box_(STEEL, rgb(0x9a9b98), side(6.70, 0.515, 0.02), [0.20, 0.026, 0.42]);
    m.box_(STEEL, rgb(0x7f807d), side(6.70, 0.30, 0.0), [0.18, 0.026, 0.38]);
    for d in [6.51, 6.89] {
        m.rod(STEEL, rgb(0x6d6c68), side(d, 0.29, 0.0), side(d, 0.80, 0.0), 0.012, 6., 0.012, true);
    }
}
/// 겉면 위의 글자. 읽는 방향이 차의 어느 쪽에서도 바르다.
fn label(m: &CoachMesh, rect: Rect, at: Surface, s: f64, z: f64, y: f64, w: f64, h: f64) {
    // 굽은 면에 파묻히지 않게 여덟 칸으로 나누어 붙인다.
    let p = |i: usize, j: usize| at(z - s * (i as f64 / 4. - 0.5) * w, y + (0.5 - j as f64 / 2.) * h);
    let [left, top, wide, tall] = rect;
    for j in 0..2 {
        for i in 0..4 {
            let cell = [left + wide * i as f64 / 4., top + tall * j as f64 / 2., wide / 4., tall / 2.];
            m.card(finish(0.4, 0., 0., 0.), cell, p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1));
        }
    }
}
fn lamps(m: &CoachMesh) {
    // 유리 안쪽의 은빛 그릇. 앞유리에 닿지 않게 등의 높이까지만 있다.
    for s in SIDES {
        let bowl: Vec<Vec<V>> = (0..=8)
            .map(|i| {
                let y = mix(1.33, 2.02, i as f64 / 8.);
                (0..=6).map(|j| off(s * (mix(0.30, 0.52, i as f64 / 8.) + 0.42 * j as f64 / 6.), y, -0.10 - 0.03 * js::sin(js::PI * j as f64 / 6.))).collect()
            })
            .collect();
        skin(m, finish(0.36, 0.5, 0., 0.), rgb(0x4d5054), &bowl, |p| [p[0], p[1] - 0.3, p[2] + 1.]);
        for (x, y, r, f, c) in [(0.592, 1.545, 0.088, FRONT, rgb(0xfff6e4)), (0.705, 1.795, 0.064, TAIL, rgb(0xff2416))] {
            let (p, q) = (off(s * x, y, -0.13), off(s * x, y, -0.045));
            // 등은 유리의 기울기보다 앞을 본다.
            let q = [mix(q[0], p[0], 0.7), mix(q[1], p[1], 0.55), q[2] - 0.02];
            m.rod(finish(0.16, 0.9, 0., 0.), rgb(0xd8dade), p, q, r * 0.6, 22., r, false);
            m.rod(STEEL, rgb(0x232527), [q[0], q[1], q[2] + 0.012], [q[0], q[1], q[2] - 0.006], r * 1.14, 22., r * 1.14, false);
            m.rod(f, c, [p[0], p[1], p[2] - 0.004], [q[0], q[1], q[2] + 0.022], r * 0.55, 20., r * 0.90, true);
        }
    }
    // 앞유리 위 지붕 가운데의 전조등
    let (d, y) = (3.70, curve(&TOP, 3.70));
    let (p, q) = ([0., y - 0.185, TIP + d + 0.14], [0., y - 0.140, TIP + d - 0.05]);
    m.rod(finish(0.16, 0.9, 0., 0.), rgb(0xd8dade), p, q, 0.060, 22., 0.108, false);
    m.rod(FRONT, rgb(0xfff6e4), [p[0], p[1] + 0.004, p[2]], [0., q[1] - 0.004, q[2] + 0.020], 0.055, 20., 0.092, true);
}
const PANTO: f64 = TIP + 19.45;
fn roof_gear(m: &CoachMesh) {
    // 안테나 다섯, 경적, 점검 판
    for (x, d, tall) in [(-0.46, 6.05, 0.15), (0., 6.30, 0.20), (0.46, 6.05, 0.15), (0., 7.45, 0.13), (-0.30, 8.6, 0.12)] {
        let (y, z) = (roof_at(x, d) - 0.005, TIP + d);
        m.rod(COATED, rgb(0xb9bbbb), [x, y, z], [x, y + 0.06, z], 0.088, 14., 0.055, true);
        m.rod(COATED, rgb(0x33363a), [x, y + 0.06, z], [x, y + tall, z + 0.02], 0.016, 6., 0.009, true);
    }
    for s in SIDES {
        m.rod(STEEL, SILVER, [s * 0.16, roof_at(0.16, 6.9) + 0.045, TIP + 7.05], [s * 0.16, roof_at(0.16, 6.9) + 0.05, TIP + 6.62], 0.022, 10., 0.055, false);
        // 지붕 양옆의 골과 걷는 판의 가장자리
        m.box_(COATED, rgb(0x4a4d50), [s * 0.82, CROWN - 0.012, TIP + 13.6], [0.03, 0.035, 10.8]);
    }
    for k in 0..5 {
        let z = TIP + 9.2 + 2.1 * k as f64;
        m.box_(COATED, rgb(0x5d6063), [0., CROWN + 0.006, z], [1.20, 0.016, 1.92]);
        for x in [-0.52, 0.52] {
            m.rod(STEEL, rgb(0x8f9294), [x, CROWN + 0.014, z - 0.8], [x, CROWN + 0.03, z - 0.8], 0.03, 8., 0.02, true);
        }
    }
    // TFV-05, JUN-46의 집전장치와 절연 받침. 주름 사이의 심과 프레임 밑 눈은 형상 추정.
    // https://2427junction.com/61z-07247.jpg
    let red = rgb(0x6b3527);
    let post = |x: f64, z: f64, n: usize| {
        m.rod(COATED, red, [x, CROWN - 0.010, z], [x, CROWN + 0.197, z], 0.028, 9., 0.028, true);
        for k in 0..n {
            let h = CROWN + 0.045 * k as f64;
            m.rod(COATED, red, [x, h, z], [x, h + 0.026, z], 0.066, 10., 0.036, true);
        }
    };
    for s in SIDES {
        for d in SIDES {
            post(s * 0.44, PANTO + d * 0.62, 4);
        }
        // 뿌리 회전축은 팔과 함께 움직이므로 축받이와 판을 고정틀 쪽에 따로 둔다.
        m.box_(STEEL, FRAME, [s * 0.156, HINGE - 0.052, PANTO - 0.42], [0.058, 0.056, 0.132]);
        m.rod(STEEL, SILVER, [s * 0.132, HINGE, PANTO - 0.42], [s * 0.176, HINGE, PANTO - 0.42], 0.055, 10., 0.055, true);
        m.rod(STEEL, FRAME, [s * 0.44, CROWN + 0.21, PANTO - 0.78], [s * 0.44, CROWN + 0.21, PANTO + 0.78], 0.027, 8., 0.027, true);
        m.rod(STEEL, FRAME, [-0.44, CROWN + 0.21, PANTO + s * 0.62], [0.44, CROWN + 0.21, PANTO + s * 0.62], 0.027, 8., 0.027, true);
    }
    m.box_(STEEL, FRAME, [0., HINGE - 0.066, PANTO - 0.42], [0.91, 0.055, 0.108]);
    for (x, z) in [(0.34, PANTO - 1.35), (0.34, PANTO + 1.35), (-0.30, PANTO + 1.75), (0.20, PANTO + 2.55)] {
        post(x, z, 5);
        m.rod(STEEL, SILVER, [x, CROWN + 0.193, z], [x, CROWN + 0.246, z], 0.033, 8., 0.024, true);
    }
    m.housing(COATED, rgb(0xaaaca9), [-0.40, CROWN + 0.13, PANTO - 1.45], [0.40, 0.25, 0.82], 0.05, 'z', 2.);
    let y = CROWN + 0.245;
    m.tube(RUBBERY, rgb(0x3b3533), &[[0.34, y, PANTO - 1.35], [0.42, y + 0.01, PANTO - 0.7], [0.44, CROWN + 0.22, PANTO - 0.4]], 0.016, 6., false);
    m.tube(RUBBERY, rgb(0x3b3533), &[[0.44, CROWN + 0.22, PANTO + 0.6], [0.34, y, PANTO + 1.35], [0.20, y, PANTO + 2.55], [0.12, y - 0.10, REAR + 0.02], [0.08, y - 0.24, REAR + 0.16]], 0.018, 6., false);
}
/// 집전장치의 세 마디: 아래 팔, 위 팔, 습판. 편 높이는 전차선 4.6 m에 맞춘다.
const LOW_ARM: f64 = 1.20;
const HIGH_ARM: f64 = 1.10;
const HINGE: f64 = CROWN + 0.25;
const KNEE: f64 = 0.13;
const HEAD: f64 = 4.50;
fn arms(look: &Look) -> [Shapes; 3] {
    let (a, b, c) = (mesh(), mesh(), mesh());
    a.rod(STEEL, FRAME, [0.; 3], [0., 0., LOW_ARM], 0.046, 10., 0.038, true);
    a.rod(STEEL, FRAME, [-0.20, 0., 0.], [0.20, 0., 0.], 0.045, 10., 0.045, true);
    a.rod(STEEL, FRAME, [0.09, -0.02, 0.24], [0.03, -0.055, LOW_ARM - 0.05], 0.016, 7., 0.016, true);
    if !look.srt {
        a.rod(STEEL, FRAME, [0., 0., 0.24], [0.09, -0.02, 0.24], 0.016, 6., 0.016, true);
        a.rod(STEEL, FRAME, [0., 0., LOW_ARM - 0.05], [0.03, -0.055, LOW_ARM - 0.05], 0.016, 6., 0.016, true);
    }
    for s in SIDES {
        b.rod(STEEL, FRAME, [s * 0.05, 0., 0.], [s * 0.25, 0., -HIGH_ARM], 0.022, 8., 0.017, true);
        let q = |x: f64, y: f64| [x, 0.082 + y, s * 0.19];
        c.rod(STEEL, rgb(0x2e2d2c), q(-0.52, 0.), q(0.52, 0.), 0.018, 8., 0.018, true);
        for e in SIDES {
            c.tube(STEEL, rgb(0x8a8781), &[q(e * 0.52, 0.), q(e * 0.68, -0.017), q(e * 0.79, -0.082), q(e * 0.84, -0.182)], 0.015, 7., false);
        }
        c.rod(STEEL, FRAME, [s * 0.30, 0.012, -0.19], [s * 0.30, 0.012, 0.19], 0.013, 6., 0.013, true);
        for d in SIDES {
            c.rod(STEEL, SILVER, [s * 0.30, 0.012, d * 0.19], [s * 0.30, 0.080, d * 0.19], 0.012, 6., 0.012, true);
        }
    }
    b.rod(STEEL, FRAME, [-0.09, 0., 0.], [0.09, 0., 0.], 0.04, 10., 0.04, true);
    c.rod(STEEL, FRAME, [-0.32, 0., 0.], [0.32, 0., 0.], 0.017, 8., 0.017, true);
    [a, b, c].map(|m| Shapes::pack(m, mesh(), mesh()))
}
/// 와이퍼의 축은 앞유리 밑 가운데에 있다. 쉬는 자리는 사진처럼 왼쪽 위로 누운 것이다.
const WIPER: UV = [0., 2.250];
/// 와이퍼 하나: 팔 두 개와 날. 쉴 때는 날이 유리 옆에 선다. `s`는 쉬는 쪽, `reach`는 팔이 닿는 높이다.
fn wiper(s: f64, reach: f64, srt: bool) -> (V, V, Shapes) {
    let m = mesh();
    let (root, normal) = front(WIPER[0], WIPER[1]);
    let at = |x: f64, y: f64, out: f64| {
        let p = off(s * x, y, out);
        [p[0] - root[0], p[1] - root[1], p[2] - root[2]]
    };
    let (y0, side) = (WIPER[1], 0.60);
    m.rod(RUBBERY, DARK, at(0.015, y0, -0.01), at(0.015, y0, 0.05), 0.034, 12., 0.028, true);
    // 나란한 팔 둘. 가운데가 조금 처지며 휜다.
    for k in [0., 0.055] {
        let end = reach - k * 0.6;
        let arm: Vec<V> = (0..=6)
            .map(|i| {
                let t = i as f64 / 6.;
                at(0.02 + (side - 0.02) * t, y0 + (end - y0) * t - 0.10 * js::sin(js::PI * t) * (1. - k), mix(0.050, 0.038, t))
            })
            .collect();
        m.tube(IRON, DARK, &arm, 0.010, 6., false);
    }
    let normal = if srt {
        let blade = |out: f64| (0..=8).map(|k| at(side + 0.012, mix(reach - 0.34, reach + 0.32, k as f64 / 8.), out)).collect::<Vec<V>>();
        m.tube(RUBBERY, DARK, &blade(0.014), 0.010, 6., false);
        m.tube(IRON, DARK, &blade(0.030), 0.007, 6., false);
        m.box_(IRON, DARK, at(side + 0.004, reach - 0.01, 0.034), [0.045, 0.075, 0.045]);
        normal
    } else {
        m.tube(RUBBERY, DARK, &shell::blade(root, 0.), 0.010, 6., false);
        let brace = shell::blade(root, 0.014);
        m.tube(IRON, DARK, &brace, 0.007, 6., false);
        for end in [reach, reach - 0.033] {
            m.rod(IRON, DARK, at(side, end, 0.038), brace[4], 0.014, 6., 0.014, false);
        }
        crate::train::intercity::normalize([0., 0.51, -1.])
    };
    (root, normal, Shapes::pack(m, mesh(), mesh()))
}

// ---------------------------------------------------------------- 운전실
/// 옆벽의 안쪽 면.
fn cab_wall(m: &CoachMesh, f: Finish, c: f64, y: [f64; 2], d: [f64; 2]) {
    for s in SIDES {
        let rows: Vec<Vec<V>> = (0..=6)
            .map(|i| (0..=5).map(|j| flank_at(s, mix(d[0], d[1], i as f64 / 6.), mix(y[0], y[1], j as f64 / 5.), -0.075)).collect())
            .collect();
        skin(m, f, c, &rows, |p| [p[0] * 1.5, p[1], p[2]]);
    }
}
fn cab(m: &CoachMesh, look: &Look) {
    m.surface.set(Some(cab_finish));
    let dim = indoor(0.17);
    let z = |d: f64| TIP + d;
    let (pale, dark) = (rgb(0x9da1a2), rgb(0x2a2d31));
    // 바닥, 옆벽, 창 사이의 기둥, 천장, 뒷벽
    m.box_(dim, rgb(0x3a3d3f), [0., CAB_FLOOR - 0.025, z(4.15)], [2.44, 0.05, 2.80]);
    cab_wall(m, dim, pale, [CAB_FLOOR, 2.40], [2.6, 5.55]);
    // 창턱을 따라가는 짙은 띠와 옆벽의 스위치 판, 시각표 꽂이
    cab_wall(m, dim, rgb(0x33363a), [2.40, 2.45], [2.6, 5.55]);
    for s in SIDES {
        let x = |d: f64, y: f64| s * (width_at(d, y) - 0.105);
        m.housing(dim, rgb(0x4a4f53), [x(4.55, 2.2), 2.20, z(4.55)], [0.05, 0.24, 0.44], 0.02, 'x', 2.);
        for k in 0..6 {
            for j in 0..2 {
                let c = [0xb9bdbe, 0x9fa3a5, 0xc78a2a, 0xb9bdbe, 0x3f9a58, 0x9fa3a5][(k + j * 2) % 6];
                m.box_(indoor(0.3), rgb(c), [x(4.55, 2.2) - s * 0.029, 2.255 - 0.10 * j as f64, z(4.375 + 0.07 * k as f64)], [0.014, 0.034, 0.026]);
            }
        }
    }
    let lamp = curve(&TOP, 4.95) - 0.11;
    m.housing(indoor(0.2), rgb(0xa9abaa), [0., lamp, z(5.10)], [0.62, 0.05, 0.20], 0.02, 'x', 2.);
    m.box_(indoor(1.4), rgb(0xfff2dc), [0., lamp - 0.028, z(5.10)], [0.50, 0.012, 0.12]);
    let half = |s: f64| half_ring(5.55, s, 0.05, 12).iter().map(|p| [p[0], p[1]]).collect::<Vec<UV>>();
    let wall: Vec<UV> = half(1.).into_iter().chain(half(-1.).into_iter().rev()).collect();
    m.fill(dim, rgb(0x8b8f91), &flat_at(z(5.55)), &wall);
    // 뒷벽 가운데의 기기실 문과 양옆의 차단기 함, 소화기
    let door = |x: f64, y: f64| [x, y, z(5.53)];
    m.round(dim, rgb(0x767b7e), &door, 0., 2.62, 0.62, 1.74, 0.06, 4.);
    m.ring(indoor(0.10), dark, &door, 0., 2.62, 0.66, 1.78, 0.07, 0.016);
    m.rod(STEEL, SILVER, [0.22, 2.58, z(5.50)], [0.22, 2.72, z(5.50)], 0.012, 8., 0.012, true);
    for s in SIDES {
        m.housing(dim, rgb(0x6d7275), [s * 0.80, 2.50, z(5.44)], [0.66, 1.42, 0.20], 0.04, 'z', 2.);
        for k in 0..5 {
            for j in 0..6 {
                m.box_(indoor(0.24), if (j + k) % 4 == 0 { rgb(0xb8bcbd) } else { rgb(0x34383c) }, [s * 0.80 - 0.22 + 0.11 * k as f64, 2.90 - 0.09 * j as f64, z(5.335)], [0.055, 0.045, 0.012]);
            }
        }
    }
    m.rod(indoor(0.26), rgb(0xb2231c), [-1.02, CAB_FLOOR + 0.06, z(5.22)], [-1.02, CAB_FLOOR + 0.50, z(5.22)], 0.065, 12., 0.065, true);
    // 운전대: 무릎 자리 위로 낮은 앞면, 손을 두는 판, 기운 계기 면, 앞유리까지의 덮개
    let profile = [(CAB_FLOOR, 2.92), (2.34, 2.98), (2.40, 3.27), (2.455, 3.27), (2.51, 2.86), (2.77, 2.67), (2.785, 2.56), (2.62, 2.18), (2.42, 1.92)];
    let paint = [rgb(0x45494d), rgb(0x3a3e42), rgb(0x24272a), rgb(0x5d6367), rgb(0x2b2f33), rgb(0x24272a), rgb(0x212427), rgb(0x1c1f22)];
    let xs: Vec<f64> = (-8..=8).map(|k| k as f64 / 8.).collect();
    for (i, c) in paint.into_iter().enumerate() {
        let row = |(y, d): (f64, f64)| {
            xs.iter()
                .map(|u| {
                    if (2.51..=2.77).contains(&y) && d > 2.30 {
                        return console_face(u * if y == 2.77 { 0.84 } else { 1.05 }, y, 0.);
                    }
                    let d = d + if d > 2.3 { 0.20 * u * u } else { 0. };
                    [u * js::min(1.05, width_at(d, js::max(y, BELT)) - 0.09), y, z(d)]
                })
                .collect::<Vec<V>>()
        };
        skin(m, indoor(0.17), c, &[row(profile[i]), row(profile[i + 1])], |p| [p[0], 2.2, z(2.45)]);
    }
    instrument_panel(m, look);
    console(m, look);
    m.box_(indoor(0.18), rgb(0x55595c), [0., CAB_FLOOR + 0.07, z(3.02)], [0.46, 0.10, 0.20]);
    // 의자 둘: 가운데의 운전석과 왼쪽 뒤의 보조석
    crew_seat(m, [0., CAB_FLOOR, z(SEAT)]);
    crew_seat(m, [-0.80, CAB_FLOOR, z(4.72)]);
    // 앞유리 위쪽에 반쯤 내린 햇빛 가리개와 감개
    let blind = |y: f64| (-6..=6).map(|k| off(0.118 * k as f64, y, -0.075)).collect::<Vec<V>>();
    skin(m, indoor(0.34), rgb(0xb9bab4), &[blind(3.10), blind(3.17), blind(3.26)], |p| [p[0], p[1] - 0.2, p[2] + 1.]);
    m.tube(indoor(0.2), rgb(0x54585b), &blind(3.095), 0.012, 6., false);
    m.tube(indoor(0.2), rgb(0x54585b), &blind(3.27), 0.024, 8., false);
    m.surface.set(None);
}
/// 원형 압력계와 세로 화면 둘, 차단기 열, 우측 차상 장치. G03과 609에서 함께 보이는 순서.
/// 수치나 문자는 실시간 운전 정보로 오인하지 않도록 그리지 않는다.
fn instrument_panel(m: &CoachMesh, look: &Look) {
    let black = indoor(0.14);
    let base = |x: f64, y: f64| console_face(x, y, 0.009);
    for (i, screen) in SCREENS.iter().enumerate() {
        let [a, b, c, d] = screen.corners;
        let at = |u: f64, v: f64, dz: f64| {
            let p = along(along(a, b, u), along(d, c, u), v);
            [p[0], p[1], p[2] + dz]
        };
        let surface = |u, v| at(u, v, 0.003);
        let wide = i == 0 || i == 3;
        let frame = |u, v| at(u, v, 0.007);
        m.ring_with(black, rgb(0x181a1b), &frame, 0.5, 0.5, 1.14, 1.125, 0.038, 0.065, &surface, 0.012, 3.);
        m.quad(display(0.35, 7.), if wide { rgb(0x242a31) } else { rgb(0x192335) }, a, b, c, d, None, None, None);
        let bar = |c: f64, x0, y0, x1, y1| m.sheet(display(0.94, 7.), c, &surface, x0, y0, x1, y1, None);
        if !look.srt {
            desk::lcd(m, i);
        } else if wide {
            bar(rgb(0x4e8999), 0.025, 0.04, 0.97, 0.105);
            for k in 0..6 {
                let t = 0.153 + k as f64 * 0.109;
                bar(rgb(0x637178), 0.04, t, 0.96, t + 0.009);
                for j in 0..5 {
                    let x = 0.07 + j as f64 * 0.174;
                    let ink = [0xb2c1be, 0x748794, 0xe0b469, 0x839faf][(j * 3 + k + i) % 4];
                    bar(rgb(ink), x, t + 0.020, x + 0.066 + 0.018 * ((k + j) % 4) as f64, t + 0.048);
                }
            }
            for k in 0..6 {
                let x = 0.042 + 0.154 * k as f64;
                bar(rgb([0x5577a8, 0x92874b, 0x558997, 0x597184][(k + i) % 4]), x, 0.864, x + 0.146, 0.951);
            }
        } else if i == 1 {
            // 중앙 왼쪽의 원호형 속도계.
            for k in 0..=28 {
                let a = -0.72 * js::PI + 1.44 * js::PI * k as f64 / 28.;
                let p = |r: f64| surface(0.46 + 0.39 * r * js::sin(a), 0.47 - 0.249 * r * js::cos(a));
                m.rod(display(1.2, 7.), rgb(0xe2e8de), p(if k % 4 == 0 { 0.76 } else { 0.87 }), p(1.), 0.00085, 4., 0.00085, true);
            }
            for k in 0..7 {
                let y = 0.11 + k as f64 * 0.118;
                bar(rgb(0x7f929d), 0.87, y, 0.95, y + 0.053);
            }
        }
        // 실사진에서 중앙 오른쪽의 화면은 어둡고 양쪽 세로 키와 밑의 두 줄 키가 남는다.
        if !wide {
            for j in 0..2 {
                for k in 0..6 {
                    let p = at(0.061 + 0.174 * k as f64, 1.105 + 0.080 * j as f64, 0.005);
                    m.box_(indoor(0.3), rgb(0xb1b4a7), p, [0.016, 0.009, 0.014]);
                }
            }
        }
    }
    if !look.srt {
        desk::meters(m);
    } else {
        for (x, y, r) in [(-0.619, 2.685, 0.055), (-0.619, 2.562, 0.044), (0.362, 2.688, 0.044)] {
            let center = console_face(x, y, 0.013);
            let face = |dx: f64, dy: f64| console_face(x + dx, y + dy * 0.83, 0.022);
            let radial = |a: f64, k: f64| face(r * k * js::sin(a), r * k * js::cos(a));
            m.round(black, DARK, &face, 0., 0., 2. * r, 2. * r, r, 6.);
            let meter = |dx, dy| {
                let mut p = face(dx, dy);
                p[2] += 0.002;
                p
            };
            m.round(indoor(0.45), if x < 0. { rgb(0xd5d6cb) } else { rgb(0x232726) }, &meter, 0., 0., 1.72 * r, 1.72 * r, 0.86 * r, 6.);
            for k in 0..=16 {
                let a = -2.38 + 4.76 * k as f64 / 16.;
                let p = |r| {
                    let mut p = radial(a, r);
                    p[2] += 0.005;
                    p
                };
                m.rod(indoor(0.42), if x < 0. { DARK } else { SILVER }, p(0.65), p(0.80), 0.0009, 4., 0.0009, true);
            }
            let mut tip = radial(-2.38, 0.65);
            tip[2] += 0.008;
            m.rod(indoor(0.4), rgb(0xa33f2a), [center[0], y, center[2] + 0.017], tip, 0.0025, 6., 0.001, true);
        }
    }
    // 운전석 오른쪽의 경고등과 나란한 은색 토글 스위치.
    for x in [0.23, 0.255] {
        m.sheet(display(1.0, 7.), rgb(if x < 0.24 { 0x7bad6a } else { 0xe8bc68 }), &base, x, 2.65, x + 0.012, 2.727, None);
    }
    for i in 0..8 {
        let x = 0.213 + i as f64 * 0.027;
        let p = base(x, 2.602);
        m.box_(black, DARK, p, [0.025, 0.055, 0.018]);
        m.rod(STEEL, SILVER, p, console_face(x, 2.621, 0.056), 0.004, 6., 0.007, true);
    }
    let red = if look.srt { 0.448 } else { 0.413 };
    for (x, y, c) in [(0.265, 2.543, 0xe4bf4b), (0.345, 2.543, 0xe4bf4b), (red, 2.543, 0xbc2c20), (0.750, 2.58, 0x538359), (0.796, 2.58, 0xedc030)] {
        m.rod(black, DARK, base(x, y), console_face(x, y, 0.021), 0.022, 12., 0.020, true);
        m.rod(display(0.85, 7.), rgb(c), console_face(x, y, 0.021), console_face(x, y, 0.027), 0.015, 10., 0.015, true);
    }
    for s in SIDES {
        for i in 0..4 {
            let p = base(s * 0.765, 2.622 + 0.034 * i as f64);
            m.box_(indoor(0.3), rgb(if i == 1 && look.srt { 0x496576 } else { 0x858881 }), p, [0.044, 0.022, 0.019]);
        }
    }
}

/// 촬영 구도상 오른손은 서류대 옆의 짧은 손잡이에 있다. 바깥쪽 수직봉과는 별개다.
/// 왼손은 가려져 있으므로 기존 손목 위치를 유지하고 그 아래에 짧은 손잡이를 붙인다.
fn console(m: &CoachMesh, look: &Look) {
    let desk = |x: f64, d: f64| [x, 2.455 + (3.27 - d) * 0.134, TIP + d + 0.20 * (x / 1.05) * (x / 1.05)];
    let graphite = rgb(0x303439);
    let dim = indoor(0.19);
    if !look.srt {
        desk::support(m);
    } else {
        // G03의 벌린 서류철과 609의 청색 받침. 정확한 종이 크기와 높이는 추정이다.
        m.housing(dim, graphite, [0.052, 2.521, TIP + 3.086], [0.326, 0.112, 0.345], 0.016, 'y', 2.);
        m.box_(dim, if look.srt { rgb(0x7898af) } else { rgb(0x3d4244) }, [0.052, 2.579, TIP + 3.086], [0.346, 0.012, 0.352]);
        for side in SIDES {
            let p = |t: f64, d: f64| [0.052 + side * t, 2.591 + 0.039 * t, TIP + d];
            m.quad(indoor(0.53), rgb(0xe1ded3), p(0., 2.926), p(0.154, 2.926), p(0.154, 3.236), p(0., 3.236), None, None, None);
            for i in 0..9 {
                let d = 2.952 + i as f64 * 0.030;
                m.box_(indoor(0.40), rgb(if i == 2 && side < 0. { 0xcd7970 } else { 0xb5b9b8 }), [0.052 + side * 0.078, 2.597, TIP + d], [0.125, 0.001, 0.003]);
            }
        }
        for (x, d, h) in [(-0.187, 3.09, 2.586), (0.303, 3.108, 2.648)] {
            let p = desk(x, d);
            m.housing(dim, graphite, [x, p[1] + 0.012, p[2]], [0.13, 0.038, 0.245], 0.018, 'y', 2.);
            m.box_(dim, DARK, [x, p[1] + 0.033, p[2]], [0.027, 0.012, 0.187]);
            m.rod(STEEL, SILVER, p, [x, h, TIP + 3.15], 0.013, 8., 0.011, true);
            m.rod(dim, DARK, [x - 0.055, h, TIP + 3.15], [x + 0.055, h, TIP + 3.15], 0.021, 12., 0.021, true);
        }
    }
    let p = desk(0.48, if look.srt { 3.078 } else { 3.11 });
    m.housing(dim, DARK, [p[0], p[1] + 0.010, p[2]], [0.119, 0.034, 0.210], 0.014, 'y', 2.);
    let at = |h| [p[0], p[1] + h, p[2]];
    for k in 0..4 {
        let h = 0.025 + 0.011 * k as f64;
        let r = 0.038 - 0.004 * k as f64;
        m.rod(dim, DARK, at(h), at(h + 0.012), r, 10., r - 0.006, true);
    }
    m.rod(dim, DARK, at(0.063), at(0.148), 0.011, 10., 0.014, true);
    ellipsoid(m, dim, DARK, at(0.15), [0.017, 0.026, 0.017], 5);
    let stop = desk(0.672, 3.152);
    let up = |h| [stop[0], stop[1] + h, stop[2]];
    m.housing(dim, DARK, up(0.011), [0.145, 0.033, 0.144], 0.018, 'y', 2.);
    m.rod(dim, graphite, up(0.024), up(0.052), 0.033, 14., 0.024, true);
    m.rod(indoor(0.38), rgb(0xc62a1b), up(0.05), up(0.071), 0.036, 14., 0.038, true);
    for x in [-0.781, 0.849] {
        let p = desk(x, 3.087);
        m.housing(dim, graphite, [x, p[1] + 0.018, p[2]], [0.105, 0.046, 0.264], 0.021, 'y', 2.);
        m.housing(dim, DARK, [x, p[1] + 0.071, p[2]], [0.055, 0.05, 0.215], 0.02, 'z', 2.);
        for s in SIDES {
            m.housing(dim, DARK, [x, p[1] + 0.056, p[2] + s * 0.092], [0.078, 0.066, 0.072], 0.015, 'z', 2.);
        }
    }
}

/// 기관사. 앞 동력차에만 탄다.
fn driver(look: &Look) -> Shapes {
    let m = mesh();
    m.surface.set(Some(cab_finish));
    // 서류대 양쪽 핸들에 놓이는 손목의 목표점. 가려진 왼손은 추정이며 손가락 파지는 별개다.
    let hands = if look.srt {
        [[-0.12, 2.605, TIP + 3.225], [0.30, 2.690, TIP + 3.215]]
    } else {
        [[-0.17, 2.605, TIP + 3.225], [0.30, 2.664, TIP + 3.215]]
    };
    super::parts::driver(&m, [0., CAB_FLOOR + 0.04, TIP + SEAT], -1., rgb(0x1f2a44), rgb(0x1c1917), hands);
    Shapes::pack(m, mesh(), mesh())
}
fn crew_seat(m: &CoachMesh, [x, y, z]: V) {
    let (f, cloth) = (indoor(0.17), rgb(0x2b3346));
    m.rod(f, rgb(0x3f4346), [x, y, z], [x, y + 0.36, z], 0.13, 14., 0.055, true);
    m.housing(f, cloth, [x, y + 0.42, z - 0.05], [0.50, 0.12, 0.48], 0.07, 'y', 3.);
    m.housing(f, cloth, [x, y + 0.80, z + 0.21], [0.48, 0.66, 0.11], 0.09, 'z', 3.);
    m.housing(f, cloth, [x, y + 1.21, z + 0.23], [0.27, 0.17, 0.09], 0.05, 'z', 3.);
    for s in SIDES {
        m.housing(f, rgb(0x1d1f22), [x + s * 0.29, y + 0.62, z + 0.02], [0.055, 0.05, 0.32], 0.02, 'z', 2.);
        m.rod(f, rgb(0x3f4346), [x + s * 0.27, y + 0.44, z + 0.13], [x + s * 0.29, y + 0.61, z + 0.13], 0.014, 6., 0.014, true);
    }
}

// ---------------------------------------------------------------- 대차
const R: f64 = 0.46;
/// 스스로 도는 바퀴 한 쌍. 원점은 축의 가운데다.
fn wheels(powered: bool) -> Shapes {
    let m = mesh();
    let tread = rgb(0x8f8d88);
    m.rod(STEEL, FRAME, [-0.72, 0., 0.], [0.72, 0., 0.], 0.085, 12., 0.085, true);
    for s in SIDES {
        m.rod(STEEL, tread, [s * 0.685, 0., 0.], [s * 0.812, 0., 0.], R, 36., R, true);
        m.rod(STEEL, tread, [s * 0.655, 0., 0.], [s * 0.687, 0., 0.], R + 0.028, 36., R + 0.028, true);
        m.rod(IRON, rgb(0x5b4a3c), [s * 0.812, 0., 0.], [s * 0.822, 0., 0.], R - 0.055, 28., R - 0.075, true);
        m.rod(IRON, FRAME, [s * 0.82, 0., 0.], [s * 0.90, 0., 0.], 0.13, 14., 0.115, true);
        // 도는 것이 보이는 볼트
        for k in 0..8 {
            let a = TAU * k as f64 / 8.;
            let p = [s * 0.822, 0.22 * js::cos(a), 0.22 * js::sin(a)];
            m.rod(STEEL, SILVER, p, [s * 0.838, p[1], p[2]], 0.018, 6., 0.016, true);
        }
    }
    for x in if powered { vec![-0.38, 0.38] } else { vec![-0.45, -0.15, 0.15, 0.45] } {
        m.rod(STEEL, tread, [x - 0.04, 0., 0.], [x + 0.04, 0., 0.], 0.32, 24., 0.32, true);
    }
    Shapes::pack(m, mesh(), mesh())
}
fn damper(m: &CoachMesh, a: V, b: V, r: f64) {
    let c = along(a, b, 0.60);
    m.rod(COATED, rgb(0x7b807f), a, c, r, 12., r, true);
    m.rod(STEEL, rgb(0x9c9d99), c, b, r * 0.60, 10., r * 0.60, true);
    for p in [a, b] {
        m.rod(RUBBERY, DARK, [p[0] - 0.045, p[1], p[2]], [p[0] + 0.045, p[1], p[2]], r * 1.25, 10., r * 1.25, true);
    }
}
fn coil(m: &CoachMesh, [x, y, z]: V, r: f64, height: f64) {
    let path: Vec<V> = (0..=36).map(|i| { let t = i as f64 / 36.; [x + r * js::cos(TAU * 4. * t), y + height * t, z + r * js::sin(TAU * 4. * t)] }).collect();
    m.tube(IRON, DARK, &path, 0.021, 5., false);
}
/// 옆에서 본 윤곽을 두께만큼 밀어낸 판.
fn slab(m: &CoachMesh, f: Finish, c: f64, outline: &[UV], x: f64, thick: f64) {
    let face = |x: f64| outline.iter().map(|p| [x, p[1], p[0]]).collect::<Vec<V>>();
    let (a, b) = (face(x - thick / 2.), face(x + thick / 2.));
    m.loft(f, c, &a, &b, true);
    for (x, q) in [(x - thick / 2., &a), (x + thick / 2., &b)] {
        let mid = [x, q.iter().map(|p| p[1]).sum::<f64>() / q.len() as f64, q.iter().map(|p| p[2]).sum::<f64>() / q.len() as f64];
        for i in 0..q.len() {
            m.tri(f, c, mid, q[i], q[(i + 1) % q.len()]);
        }
    }
}
/// 바퀴를 뺀 대차. 원점은 두 축의 가운데, 레일면이다. `joint`면 두 차가 함께 얹힌다.
fn bogie(joint: bool, powered: bool) -> Shapes {
    let m = mesh();
    // 바퀴 사이를 채우는 들보와 배관의 어두운 덩어리. 건너편이 비쳐 보이지 않게 한다.
    m.housing(IRON, rgb(0x262523), [0., 0.52, 0.], [1.24, 0.50, if powered { 1.10 } else { 1.86 }], 0.06, 'x', 2.);
    for d in SIDES {
        let axle = d * 1.5;
        for s in SIDES {
            m.housing(IRON, FRAME, [s * 1.0, R, axle], [0.24, 0.30, 0.36], 0.07, 'x', 3.);
            m.rod(IRON, rgb(0x5b5955), [s * 1.11, R, axle], [s * 1.17, R, axle], 0.120, 16., 0.105, true);
            for k in 0..6 {
                let a = TAU * k as f64 / 6.;
                m.rod(STEEL, SILVER, [s * 1.165, R + 0.078 * js::cos(a), axle + 0.078 * js::sin(a)], [s * 1.18, R + 0.078 * js::cos(a), axle + 0.078 * js::sin(a)], 0.013, 6., 0.013, true);
            }
            coil(&m, [s * 1.0, R + 0.16, axle], 0.098, 0.22);
            m.rod(IRON, FRAME, [s * 1.0, R + 0.38, axle], [s * 1.0, R + 0.44, axle], 0.135, 12., 0.135, true);
            // 축상에서 옆틀로 가는 굵은 팔
            slab(&m, IRON, rgb(0x55534f), &[[axle - d * 0.12, 0.36], [axle - d * 0.72, 0.44], [axle - d * 0.80, 0.56], [axle - d * 0.66, 0.64], [axle - d * 0.12, 0.58]], s * 1.05, 0.09);
            m.rod(STEEL, SILVER, [s * 1.10, 0.535, axle - d * 0.70], [s * 1.125, 0.535, axle - d * 0.70], 0.055, 12., 0.045, true);
            damper(&m, [s * 1.17, R + 0.03, axle + d * 0.20], [s * 1.17, R + 0.36, axle + d * 0.25], 0.034);
            if powered {
                m.housing(IRON, rgb(0x5b4a3c), [s * 0.75, R + 0.03, axle - d * (R + 0.075)], [0.13, 0.34, 0.09], 0.03, 'x', 2.);
                m.rod(IRON, FRAME, [s * 0.75, R + 0.06, axle - d * (R + 0.11)], [s * 0.75, R + 0.26, axle - d * (R + 0.30)], 0.03, 6., 0.03, true);
            }
            m.tube(RUBBERY, DARK, &[[s * 1.05, 0.78, d * 0.62], [s * 1.15, 0.60, d * 0.78], [s * 1.12, 0.56, d * 1.02], [s * 1.02, 0.76, d * 1.16]], 0.016, 5., false);
        }
        if powered {
            m.housing(IRON, FRAME, [0., R + 0.12, axle - d * 0.42], [1.05, 0.50, 0.62], 0.12, 'x', 3.);
        }
    }
    for s in SIDES {
        slab(&m, IRON, FRAME, &[[-1.72, 0.70], [-1.15, 0.74], [-0.70, 0.62], [-0.40, 0.48], [0.40, 0.48], [0.70, 0.62], [1.15, 0.74], [1.72, 0.70], [1.72, 0.88], [1.15, 0.92], [0.70, 0.80], [0.40, 0.67], [-0.40, 0.67], [-0.70, 0.80], [-1.15, 0.92], [-1.72, 0.88]], s * 1.0, 0.15);
        for d in SIDES {
            m.rod(IRON, FRAME, [0., 0.60, d * 0.24], [s * 1.0, 0.60, d * 0.24], 0.085, 10., 0.085, true);
        }
        if joint {
            // 바퀴 사이를 거의 가리는 옆판. 둥근 뚜껑과 명판이 붙는다.
            let plate = rgb(0x625c51);
            slab(&m, IRON, plate, &[[-1.22, 0.32], [-0.98, 0.24], [0.98, 0.24], [1.22, 0.32], [1.34, 0.42], [1.26, 0.55], [1.02, 0.62], [-1.02, 0.62], [-1.26, 0.55], [-1.34, 0.42]], s * 1.13, 0.10);
            for d in SIDES {
                m.rod(IRON, tint(plate, 1.12), [s * 1.18, 0.42, d * 0.96], [s * 1.188, 0.42, d * 0.96], 0.105, 24., 0.100, true);
                // SRG-48의 관절 대차. 회색 판 뒤에서 뻗는 가로 댐퍼의 양 끝을 축받이에 물린다.
                m.box_(IRON, FRAME, [s * 1.205, 0.573, d * 0.72], [0.227, 0.136, 0.138]);
                m.rod(STEEL, GREY, [s * 1.238, 0.615, d * 0.72], [s * 1.386, 0.615, d * 0.72], 0.028, 8., 0.026, true);
                m.housing(COATED, rgb(0xa9a698), [s * 1.184, 0.37, d * 0.64], [0.008, 0.052, 0.15], 0.02, 'x', 3.);
                // 팔을 물린 굵은 핀과 볼트
                m.rod(IRON, tint(plate, 0.9), [s * 1.16, 0.40, d * 1.27], [s * 1.23, 0.40, d * 1.27], 0.092, 16., 0.080, true);
                for k in 0..5 {
                    let a = TAU * k as f64 / 5.;
                    m.rod(STEEL, rgb(0x8b8980), [s * 1.23, 0.40 + 0.056 * js::cos(a), d * 1.27 + 0.056 * js::sin(a)], [s * 1.242, 0.40 + 0.056 * js::cos(a), d * 1.27 + 0.056 * js::sin(a)], 0.013, 6., 0.013, true);
                }
            }
            // 두 차 사이의 큰 공기 스프링과 회색 겉통, 그 위의 흰 공기통, 긴 요 댐퍼 둘
            m.rod(RUBBERY, rgb(0x3a3b3c), [s * 1.06, 0.64, 0.], [s * 1.06, 0.70, 0.], 0.25, 24., 0.30, true);
            let shell = rgb(0x858a88);
            for (a, b, p, q) in [(0.70, 0.735, 0.30, 0.335), (0.735, 0.90, 0.335, 0.345), (0.90, 0.925, 0.345, 0.362), (0.925, 0.95, 0.362, 0.362), (0.95, 1.05, 0.350, 0.325), (1.05, 1.09, 0.325, 0.20)] {
                m.rod(COATED, shell, [s * 1.06, a, 0.], [s * 1.06, b, 0.], p, 28., q, true);
            }
            m.box_(STEEL, SILVER, [s * 1.22, 1.17, 0.], [0.20, 0.20, 0.16]);
            m.box_(IRON, FRAME, [s * 1.27, 1.286, 0.], [0.16, 0.050, 0.15]);
            for (a, b, r) in [(1.30, 1.36, 0.070), (1.36, 1.88, 0.098), (1.88, 1.94, 0.098)] {
                m.rod(COATED, rgb(0xdfe0dd), [s * 1.27, a, 0.], [s * 1.27, b, 0.], r, 16., if a > 1.8 { 0.05 } else { 0.098 }, true);
            }
            damper(&m, [s * 1.33, 0.615, -0.72], [s * 1.33, 0.615, 0.72], 0.056);
            damper(&m, [s * 1.27, 0.40, -0.95], [s * 1.27, 0.41, 0.12], 0.060);
        } else {
            for d in SIDES {
                coil(&m, [s * 1.0, 0.67, d * 0.22], 0.115, 0.30);
                m.box_(IRON, FRAME, [s * 1.134, 0.66, d * 0.64], [0.224, 0.144, 0.096]);
                m.rod(STEEL, GREY, [s * 1.17, 0.675 + d * 0.015, d * 0.64], [s * 1.30, 0.675 + d * 0.015, d * 0.64], 0.025, 8., 0.024, true);
            }
            damper(&m, [s * 1.24, 0.66, -0.62], [s * 1.24, 0.69, 0.66], 0.056);
            damper(&m, [s * 1.17, 0.42, 0.05], [s * 1.17, 0.94, 0.05], 0.042);
        }
    }
    Shapes::pack(m, mesh(), mesh())
}
/// 관절 대차 옆에 차체에서 내려온 회색 받침판. 둥근 구멍 하나와 네모 구멍 둘이 있고, 한쪽 차의 것은 아래로 길다.
fn hanger(m: &CoachMesh, z: f64, d: f64) {
    for s in SIDES {
        let at = |a: f64, y: f64| [z + d * a, y];
        let grey = rgb(0x858b8d);
        let deep: [UV; 7] = if s * d > 0. {
            [at(0.66, 0.82), at(1.34, 0.82), at(1.37, 0.62), at(1.02, 0.60), at(0.88, 0.36), at(0.76, 0.36), at(0.66, 0.58)]
        } else {
            [at(0.66, 0.82), at(1.34, 0.82), at(1.37, 0.62), at(1.04, 0.61), at(0.90, 0.57), at(0.78, 0.50), at(0.66, 0.56)]
        };
        slab(m, COATED, grey, &deep, s * 1.385, 0.030);
        // 접힌 윗변과 안쪽의 살
        m.box_(COATED, grey, [s * 1.395, 0.818, z + d * 1.0], [0.055, 0.016, 0.70]);
        m.box_(COATED, tint(grey, 0.8), [s * 1.33, 0.71, z + d * 1.35], [0.10, 0.20, 0.014]);
        m.rod(RUBBERY, DARK, [s * 1.395, 0.725, z + d * 0.88], [s * 1.403, 0.725, z + d * 0.88], 0.040, 14., 0.040, true);
        for a in [1.05, 1.21] {
            m.box_(RUBBERY, DARK, [s * 1.400, 0.728, z + d * a], [0.006, 0.058, 0.105]);
        }
    }
}

// ---------------------------------------------------------------- 객차의 겉
const FLOOR: f64 = 1.13;
/// 객차 단면의 한쪽: 높이와 반너비.
const SECTION: [[f64; 2]; 19] = [
    [0.30, 1.30], [0.42, 1.392], [0.60, 1.435], [0.745, 1.455], [1.0, 1.476], [1.35, 1.484], [1.85, 1.485], [2.35, 1.482], [2.65, 1.470], [2.90, 1.445], [3.08, 1.408], [3.20, 1.362], [3.29, 1.298], [3.36, 1.205], [3.41, 1.075], [3.445, 0.86], [3.465, 0.58], [3.477, 0.28], [3.48, 0.],
];
fn width(y: f64) -> f64 {
    let i = SECTION.iter().position(|p| p[0] >= y).unwrap_or(SECTION.len() - 1).max(1);
    let ([a, p], [b, q]) = (SECTION[i - 1], SECTION[i]);
    mix(p, q, clamp((y - a) / (b - a), 0., 1.))
}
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
    fn style(self) -> f64 {
        (self == Self::End) as u8 as f64
    }
    fn face(self) -> f64 {
        if self == Self::End { 10.85 } else { 9.35 }
    }
    fn door(self) -> f64 {
        if self == Self::End { -7.715 } else { -6.215 }
    }
    /// 셰이더의 `bayPane`과 같다.
    fn bays(self) -> Vec<UV> {
        let a = if self == Self::End { -5.80 } else { -4.30 };
        let mut list: Vec<UV> = (0..7).map(|i| [a + 1.78 * i as f64, a + 1.78 * i as f64 + 1.27]).collect();
        if self == Self::End {
            list.push([6.66, 7.28]);
        }
        list
    }
    /// 객실의 앞뒤 칸막이.
    fn saloon(self) -> UV {
        [self.door() + 0.915, if self == Self::End { END_WALL } else { 8.85 }]
    }
}
const BOOT: f64 = 0.20;
fn coach_shell(m: &CoachMesh, kind: Kind, look: &Look, near: bool) {
    let stop = kind.face() - BOOT;
    let part = finish(0.3, 0.05, 0., look.part(41. + kind.style()));
    let slot = near && !look.srt;
    for s in SIDES {
        if slot {
            shell::skirt(m, part, s, stop, kind.door());
        } else {
            flank(m, part, s, [0.30, 3.48], &[-stop, stop], 0.);
        }
    }
    let ring: Vec<UV> = SECTION[4..].iter().map(|p| [js::max(0., p[1] - 0.015), p[0]]).chain(SECTION[4..].iter().rev().skip(1).map(|p| [0.015 - p[1], p[0]])).collect();
    for d in SIDES {
        let z = d * stop;
        m.fill(COATED, rgb(0x3a3c3f), &flat_at(z), &ring);
        // 검은 회색 고무막 하나. 이웃 차의 것과 사이에 흰 공기통이 보인다.
        let hoop = |z: f64, w: f64| -> Vec<V> { ring.iter().map(|p| [p[0] * w, mix(1.02, p[1], 0.5 + 0.5 * w), z]).collect() };
        m.loft(RUBBERY, rgb(0x3b3d40), &hoop(z, 0.992), &hoop(z + d * 0.10, 0.992), true);
        m.loft(RUBBERY, rgb(0x2a2c2e), &hoop(z + d * 0.10, 0.992), &hoop(z + d * 0.10, 0.90), true);
        if !look.srt {
            m.loft(RUBBERY, DARK, &hoop(z + d * 0.10, 0.90), &hoop(z + d * BOOT, 0.87), true);
        }
        m.box_(RUBBERY, rgb(0x0c0c0d), [0., 2.18, z + d * 0.10], [2.30, 2.36, 0.20]);
        // 치마가 들린 자리로 건너편 외판이 보이지 않게 막는다.
        if kind != Kind::End || d < 0. {
            m.box_(IRON, rgb(0x1a1a1b), [0., 0.92, z - d * 0.55], [1.44, 0.36, 1.10]);
        }
    }
    // 바닥 밑의 어두운 속. 대차 자리에서는 얇다.
    m.box_(IRON, rgb(0x1d1e1f), [0., 0.90, 0.], [2.6, 0.08, 2. * stop]);
    let [a, b] = if kind == Kind::End { [-8.75, 5.7] } else { [-7.25, 7.25] };
    if slot {
        shell::equipment(m, a, b, kind.door());
    } else {
        m.box_(IRON, rgb(0x2b2c2d), [0., 0.58, (a + b) / 2.], [2.36, 0.52, b - a]);
    }
    if kind == Kind::End {
        fairing(m, look);
    }
}
/// 동력차와 높이를 맞춘 끝 객차의 지붕. 1.6 m쯤에 걸쳐 낮아진다.
fn fairing(m: &CoachMesh, look: &Look) {
    let paint = if look.srt { rgb(0x492a40) } else { rgb(0x5964b6) };
    let row = |z: f64, k: f64, s: f64| -> Vec<V> {
        half_ring(20., s, 0.004, 33)
            .into_iter()
            .filter(|p| p[1] > 3.02)
            .map(|p| {
                let low = SECTION.iter().rev().find(|q| q[1] >= p[0].abs()).map_or(3.02, |q| q[0]);
                [p[0], mix(low - 0.03, p[1], k), z]
            })
            .collect()
    };
    for s in SIDES {
        let rows: Vec<Vec<V>> = [(10.65, 1.), (10.1, 1.), (9.8, 0.98), (9.5, 0.90), (9.2, 0.74), (8.9, 0.50), (8.65, 0.26), (8.4, 0.08), (8.2, 0.)].map(|(z, k)| row(z, k, s)).to_vec();
        skin(m, finish(0.28, 0.05, 0., 0.), paint, &rows, |p| [0., 2.4, p[2] + 0.6]);
    }
}
pub fn coach_mid(kind: Kind, look: &Look) -> Shapes {
    coach_lod(kind, look, true)
}
fn coach_lod(kind: Kind, look: &Look, shared: bool) -> Shapes {
    let m = mesh();
    coach_shell(&m, kind, look, false);
    for s in SIDES {
        let start = if look.srt { -kind.face() + BOOT } else { kind.bays()[0][0] - 0.15 };
        flank(&m, finish(0.08, 0., 0.55, 90.), s, [1.8, 2.65], &[start, kind.face() - BOOT], -0.014);
        let (y, h) = if look.srt { (0.41, 0.22) } else { (0.385, 0.17) };
        m.box_(COATED, GREY, [s * 1.462, y, kind.door()], [0.06, h, 0.95]);
    }
    if shared {
        plain_bogie(&m, -kind.face());
    }
    if kind == Kind::End {
        plain_bogie(&m, 7.93);
    }
    Shapes::pack(m, mesh(), mesh())
}
pub fn coach_near(kind: Kind, look: &Look) -> Shapes {
    let (m, glass) = (mesh(), mesh());
    coach_shell(&m, kind, look, true);
    let stop = kind.face() - BOOT;
    for s in SIDES {
        flank(&glass, finish(0.05, 0., 0., look.part(41. + kind.style())), s, [1.8, 2.65], &[-stop, stop], -0.012);
    }
    hanger(&m, -kind.face(), 1.);
    if kind != Kind::End {
        hanger(&m, kind.face(), -1.);
    }
    under(&m, kind, look);
    roof(&m, kind);
    saloon(&m, kind, look);
    vestibule(&m, kind, look);
    Shapes::pack(m, glass, mesh())
}
fn under(m: &CoachMesh, kind: Kind, look: &Look) {
    let z = kind.door();
    for s in SIDES {
        // 치마에 접어 넣은 발판
        let (y, h, lip) = if look.srt { (0.41, 0.215, 0.505) } else { (0.385, 0.17, 0.468) };
        m.housing(COATED, rgb(0xa9acad), [s * 1.440, y, z], [0.10, h, 0.95], 0.02, 'x', 2.);
        m.box_(STEEL, SILVER, [s * 1.492, lip, z], [0.012, 0.018, 0.93]);
        for k in 0..5 {
            m.box_(RUBBERY, rgb(0x5c5f61), [s * 1.4915, 0.34 + 0.03 * k as f64, z], [0.006, 0.006, 0.90]);
        }
        // 문 위의 물받이, 문 앞의 여닫이 단추, 제동 표시등
        let rail = [z - 0.79, z + 0.90];
        m.box_(COATED, if kind == Kind::First { GREY } else { rgb(0x9a9ca0) }, [s * (width(3.31) + 0.006), 3.318, (rail[0] + rail[1]) / 2.], [0.035, 0.020, rail[1] - rail[0]]);
        let panel = side_at(s * (width(1.25) + 0.004));
        m.round(COATED, if look.srt { rgb(0x8f8c84) } else { rgb(0x4a55a0) }, &panel, z - 0.76, 1.23, 0.105, 0.34, 0.012, 3.);
        for (y, c) in [(1.35, 0x3aa35c), (1.27, 0xc33a2c)] {
            m.rod(COATED, rgb(c), panel(z - 0.76, y), [s * (width(1.25) + 0.012), y, z - 0.76], 0.026, 12., 0.022, true);
        }
        let mark = side_at(s * (width(1.1) + 0.003));
        m.round(COATED, rgb(0x4b4d4f), &mark, -kind.face() + 0.55, 1.10, 0.11, 0.062, 0.012, 2.);
        m.box_(finish(0.3, 0., 1.2, 4.), rgb(0xb12a20), [s * (width(1.1) + 0.004), 1.10, -kind.face() + 0.535], [0.006, 0.036, 0.045]);
    }
}
fn roof(m: &CoachMesh, kind: Kind) {
    // 지붕 가운데를 지나는 고압선과 받침, 관절 위의 애자, 환기구
    let stop = kind.face() - BOOT;
    let to = if kind == Kind::End { 8.6 } else { stop };
    let y = 3.48;
    m.tube(RUBBERY, rgb(0x4a4440), &[[0.16, y - 0.02, -stop - 0.2], [0.16, y + 0.12, -stop - 0.02], [0., y + 0.12, -stop + 0.25], [0., y + 0.05, -stop + 0.55], [0., y + 0.05, 0.], [0., y + 0.05, to - 0.3], [0., y + 0.11, to]], 0.020, 7., false);
    for k in 0..12 {
        m.box_(COATED, rgb(0x6b6a66), [0., y + 0.015, mix(-stop + 0.6, to - 0.4, k as f64 / 11.)], [0.13, 0.045, 0.07]);
    }
    let ends: &[f64] = if kind == Kind::End { &[-1.] } else { &SIDES };
    for d in ends {
        for x in [-0.22, 0.16] {
            m.rod(COATED, rgb(0x6b3527), [x, y - 0.005, d * (stop - 0.22)], [x, y + 0.109, d * (stop - 0.22)], 0.025, 8., 0.022, true);
            for k in 0..3 {
                let h = y + 0.04 * k as f64;
                m.rod(COATED, rgb(0x6b3527), [x, h, d * (stop - 0.22)], [x, h + 0.024, d * (stop - 0.22)], 0.055, 10., 0.032, true);
            }
        }
        m.box_(COATED, rgb(0x7d7f80), [0., y - 0.012, d * (stop - 0.05)], [1.9, 0.03, 0.07]);
    }
    for z in [-2.4, 3.1] {
        m.box_(COATED, rgb(0x717374), [0.55, y - 0.021, z], [0.40, 0.041, 1.04]);
        m.housing(COATED, rgb(0x9c9e9d), [0.55, y + 0.012, z], [0.44, 0.07, 1.1], 0.05, 'y', 2.);
        for k in 0..11 {
            m.box_(IRON, FRAME, [0.55, y + 0.048, z - 0.4 + 0.08 * k as f64], [0.298, 0.005, 0.031]);
        }
    }
}

// ---------------------------------------------------------------- 객실
const WALL: f64 = 1.36;
/// 앞뒤로 긴 면을 양옆에 하나씩.
fn strip(m: &CoachMesh, f: Finish, c: f64, a: UV, b: UV, [z0, z1]: UV) {
    for s in SIDES {
        m.quad(f, c, [s * a[0], a[1], z0], [s * a[0], a[1], z1], [s * b[0], b[1], z1], [s * b[0], b[1], z0], None, None, None);
    }
}
/// 폭을 따라 밝기가 고르게 바뀌는 띠. `[p, q]`는 두 변의 밝기 비율이다.
fn fade(m: &CoachMesh, f: Finish, c: f64, a: UV, b: UV, [p, q]: UV, [z0, z1]: UV) {
    for s in SIDES {
        m.quad(f, c, [s * a[0], a[1], z0], [s * a[0], a[1], z1], [s * b[0], b[1], z1], [s * b[0], b[1], z0], None, None, Some(&[p, p, q, q]));
    }
}
fn chain(m: &CoachMesh, f: Finish, c: f64, points: &[UV], z: UV) {
    points.windows(2).for_each(|p| strip(m, f, c, p[0], p[1], z));
}
fn saloon(m: &CoachMesh, kind: Kind, look: &Look) {
    let zs = kind.saloon();
    let [z0, z1] = zs;
    let (wall, stop) = (if look.srt { look.wall } else { saloon::wall(kind) }, kind.face() - BOOT);
    let start = -stop + 0.03;
    for s in SIDES {
        let lining = finish(0.6, 0.02, 0.50, 50. + 2. * kind.style());
        m.sheet(lining, wall, &side_at(s * WALL), start, FLOOR - 0.07, stop - 0.02, 2.72, None);
        // 창틀의 안쪽 깊이와 굽은 턱
        for (i, [a, b]) in kind.bays().into_iter().enumerate() {
            let (z, w) = ((a + b) / 2., b - a);
            m.ring_with(indoor(0.40), tint(wall, 0.92), &side_at(s * WALL), z, 2.22, w - 0.02, 0.67, 0.09, 0.022, &side_at(s * 1.42), 0.07, 4.);
            m.ring_with(indoor(0.16), rgb(0x303234), &side_at(s * 1.42), z, 2.22, w - 0.064, 0.626, 0.07, 0.006, &side_at(s * 1.462), 0.07, 4.);
            // 말아 올리는 가리개
            let drop = [0.10, 0., 0.22, 0.05, 0., 0.42, 0.08, 0.][(i * 3 + (s > 0.) as usize * 2 + kind.style() as usize) % 8];
            if drop > 0. {
                m.sheet(indoor(0.44), rgb(0xd3c7ac), &side_at(s * 1.405), a + 0.04, 2.54 - drop, b - 0.04, 2.55, None);
                m.box_(indoor(0.34), rgb(0x9a968c), [s * 1.405, 2.54 - drop, z], [0.012, 0.018, w - 0.09]);
            }
            // 창턱의 바람 구멍
            for k in 0..6 {
                m.box_(indoor(0.18), rgb(0x55575a), [s * 1.392, 1.8905, mix(a + 0.12, b - 0.12, k as f64 / 5.)], [0.03, 0.002, 0.12]);
            }
        }
        // 벽 아래의 난방 덮개와 띠
        m.box_(indoor(0.36), tint(wall, 0.82), [s * (WALL - 0.03), FLOOR + 0.10, (z0 + z1) / 2.], [0.06, 0.18, z1 - z0]);
        m.sheet(indoor(0.30), rgb(0x8d8f8f), &side_at(s * (WALL - 0.004)), z0, 1.665, z1, 1.680, None);
        // 비상 망치와 안내판
        for z in [z0 + 1.1, (z0 + z1) / 2. - 0.7, z1 - 1.2] {
            for (d, w, h) in [(-0.13, 0.13, 0.16), (0.09, 0.24, 0.13)] {
                m.box_(indoor(0.7), rgb(0x2f8f3e), [s * (WALL - 0.004), 2.60, z + d], [0.006, h, w]);
                m.box_(indoor(0.7), rgb(0xe8efe6), [s * (WALL - 0.008), 2.59, z + d - 0.2 * w], [0.004, h * 0.55, w * 0.34]);
                m.box_(indoor(0.7), rgb(0xe8efe6), [s * (WALL - 0.008), 2.60, z + d + 0.24 * w], [0.004, h * 0.12, w * 0.30]);
            }
        }
    }
    match (look.srt, kind == Kind::First) {
        (true, true) => bins(m, zs, Seating::new(look, 3)),
        (true, false) => shelves(m, zs, look.pitch[0]),
        _ => {
            racks(m, zs, wall);
            saloon::room(m, kind);
        }
    }
    // 특실은 무늬가 있는 깔개다. 산천은 의자 밑에만, SRT는 통로까지 이어진다.
    let first = kind == Kind::First;
    let rug = |plain: bool| finish(0.95, 0., 0.34, if !first || plain { 1. } else if look.srt { 12. } else { 11. });
    m.quad(rug(false), look.carpet, [-WALL, FLOOR, z0], [-WALL, FLOOR, z1], [WALL, FLOOR, z1], [WALL, FLOOR, z0], None, None, None);
    let [l, r] = aisle(first);
    let edge = |x: f64, z: f64| [x, FLOOR + 0.002, z];
    m.quad(
        rug(!look.srt),
        if first && look.srt { look.carpet } else { tint(look.carpet, 1.35) },
        edge(l, z0),
        edge(l, z1),
        edge(r, z1),
        edge(r, z0),
        None,
        None,
        None,
    );
    for x in [l, r] {
        m.box_(STEEL, SILVER, [x, FLOOR + 0.002, (z0 + z1) * 0.5], [0.015, 0.004, z1 - z0]);
    }
    partition(m, z0, 1., look);
    partition(m, z1, -1., look);
    // 천장에 매단 화면
    let mid = (z0 + z1) / 2.;
    for z in [mid - 2.9, mid + 2.9] {
        m.housing(indoor(0.34), rgb(0x9fa1a1), [0., 3.12, z], [0.62, 0.34, 0.16], 0.05, 'z', 2.);
        for d in SIDES {
            monitor(m, [0., 3.11, z + d * 0.083], 0.46, 0.27);
        }
    }
}
fn monitor(m: &CoachMesh, [x, y, z]: V, w: f64, h: f64) {
    let at = flat_at(z);
    m.sheet(display(1.5, 6.), rgb(0x2b5f9a), &at, x - w / 2., y - h / 2., x + w / 2., y + h / 2., None);
    for e in SIDES {
        let at = flat_at(z + e * 0.002);
        m.sheet(display(1.9, 6.), rgb(0xe8ecee), &at, x - w * 0.38, y + h * 0.10, x + w * 0.30, y + h * 0.24, None);
        m.sheet(display(1.7, 6.), rgb(0xd7b64a), &at, x - w * 0.38, y - h * 0.16, x + w * 0.12, y - h * 0.04, None);
    }
}
/// 산천: 풀빛 유리 선반과 그 밑의 독서등 상자, 간접 조명.
fn racks(m: &CoachMesh, zs: UV, wall: f64) {
    let lit = indoor(0.46);
    chain(m, lit, tint(wall, 0.96), &[[WALL, 2.72], [WALL, 2.98]], zs);
    m_glass_rack(m, zs);
    chain(m, lit, rgb(0xdcdcd8), &[[1.30, 2.99], [1.16, 3.17], [0.92, 3.26]], zs);
    strip(m, indoor(2.5), rgb(0xf3f6ff), [0.84, 3.258], [0.66, 3.274], zs);
    // 등의 빛을 받아 밝은 흰 금속 천장. 가운데로 갈수록 조금 어둡다.
    let white = rgb(0xe3e5e4);
    chain(m, indoor(1.15), white, &[[0.92, 3.26], [0.84, 3.258]], zs);
    chain(m, indoor(1.02), white, &[[0.66, 3.274], [0.44, 3.275], [0.42, 3.225]], zs);
    fade(m, indoor(1.15), white, [0.42, 3.225], [0.21, 3.225], [0.86, 0.60], zs);
    fade(m, indoor(1.15), white, [0.21, 3.225], [0., 3.225], [0.60, 0.50], zs);
    // 천장 가운데 판의 이음과 바람 나오는 틈
    let n = ((zs[1] - zs[0]) / 1.78) as usize;
    for k in 0..=n {
        m.box_(indoor(0.18), rgb(0x55585a), [0., 3.2245, zs[0] + 1.78 * k as f64], [0.84, 0.003, 0.010]);
    }
    let boxes = ((zs[1] - zs[0] - 0.3) / 1.96) as usize;
    for k in 0..boxes {
        let z = zs[0] + 1.12 + 1.96 * k as f64;
        for s in SIDES {
            m.housing(lit, tint(wall, 0.95), [s * 1.285, 2.815, z], [0.17, 0.16, 1.62], 0.05, 'z', 2.);
            for d in [-0.49, 0.49] {
                m.box_(indoor(0.22), rgb(0x63676a), [s * 1.215, 2.752, z + d], [0.075, 0.012, 0.26]);
                for e in SIDES {
                    m.box_(indoor(1.7), rgb(0xfff0cf), [s * 1.215, 2.744, z + d + e * 0.07], [0.034, 0.006, 0.034]);
                }
            }
        }
    }
}
fn m_glass_rack(m: &CoachMesh, zs: UV) {
    let glass = finish(0.12, 0.05, 0.62, 1.);
    chain(m, glass, rgb(0x9db7a9), &[[WALL - 0.02, 2.955], [0.88, 2.985]], zs);
    chain(m, indoor(0.5), rgb(0xc7cbc8), &[[0.88, 2.965], [0.845, 2.975], [0.845, 3.005], [0.88, 3.01]], zs);
    let n = ((zs[1] - zs[0]) / 0.98) as usize;
    for k in 0..=n {
        for s in SIDES {
            m.box_(indoor(0.40), rgb(0x8d9291), [s * 1.10, 2.962, zs[0] + 0.98 * k as f64], [0.46, 0.022, 0.018]);
        }
    }
}
/// 창 위에서 벽을 비추는 가는 등. SRT의 두 객실이 같다.
fn valance(m: &CoachMesh, zs: UV) {
    strip(m, indoor(1.8), rgb(0xffe6c0), [WALL - 0.004, 2.680], [WALL - 0.02, 2.700], zs);
}
/// 천장 옆의 홈에 한 칸씩 끊겨 누운 등.
fn cove(m: &CoachMesh, [z0, z1]: UV, pitch: f64, c: f64, glow: f64) {
    let n = ((z1 - z0) / pitch) as usize;
    for k in 0..n {
        let z = (z0 + z1) * 0.5 + pitch * (k as f64 - n as f64 * 0.5);
        strip(m, indoor(glow), c, [0.815, 3.246], [0.735, 3.260], [z + 0.07, z + pitch - 0.07]);
    }
}
/// JUN-33·34의 독서등과 바람 구멍. 객차 길이가 같은 1·8호차도 좌석 열 수가 달라
/// 공통 차체 대신 좌석과 같은 마디에 붙인다. 외좌석에는 등 하나로 추정한다.
fn reading(m: &CoachMesh, z: f64, first: bool, single_left: bool) {
    let (x, y, plate, lamp) = if first { (1.19, 2.789, rgb(0x6d6664), rgb(0xffe8c4)) } else { (1.20, 2.792, rgb(0xb5a58d), rgb(0xffdfae)) };
    for s in SIDES {
        let p = |z: f64, down: f64| [s * x, y - down, z];
        m.box_(indoor(0.30), plate, p(z, 0.006), [0.10, 0.012, 0.34]);
        for e in [-0.1, 0., 0.1] {
            if single_left && s < 0. && e > 0. {
                continue;
            }
            m.rod(indoor(0.25), rgb(0x34322f), p(z + e, 0.012), p(z + e, 0.018), 0.030, 10., 0.028, true);
            m.rod(indoor(if e == 0. { 0.4 } else { 1.3 }), lamp, p(z + e, 0.018), p(z + e, 0.021), 0.018, 8., 0.016, true);
        }
    }
}
/// SRT 특실: 비행기처럼 덮개가 달린 흰 선반. 덮개 밑은 짙고 천장은 은빛이다.
fn bins(m: &CoachMesh, zs: UV, layout: Seating) {
    let pitch = layout.pitch;
    let lit = indoor(0.50);
    valance(m, zs);
    chain(m, indoor(0.44), rgb(0xcfc8bc), &[[WALL - 0.02, 2.70], [1.27, 2.785]], zs);
    chain(m, indoor(0.36), rgb(0x4d4242), &[[1.27, 2.785], [1.00, 2.800]], zs);
    chain(m, lit, rgb(0xe4e1da), &[[1.00, 2.800], [0.945, 2.825], [0.895, 2.88], [0.87, 2.95], [0.865, 3.03], [0.88, 3.11], [0.92, 3.18], [0.93, 3.21]], zs);
    chain(m, lit, rgb(0xd6d3cc), &[[0.93, 3.21], [0.815, 3.246]], zs);
    cove(m, zs, pitch, rgb(0xfff3dc), 3.2);
    let ceiling = rgb(0xcfccc5);
    fade(m, indoor(1.15), ceiling, [0.735, 3.260], [0.45, 3.273], [1., 0.76], zs);
    fade(m, indoor(1.15), ceiling, [0.45, 3.273], [0., 3.280], [0.76, 0.64], zs);
    let n = layout.rows();
    for k in 0..=n {
        let z = (zs[1] + zs[0]) * 0.5 + pitch * (k as f64 - n as f64 * 0.5);
        for s in SIDES {
            m.box_(indoor(0.22), rgb(0x6f6c67), [s * 0.866, 3.00, z], [0.006, 0.22, 0.005]);
            if k < n {
                // 덮개의 잠금쇠: 위는 은빛, 아래는 검은 손잡이
                m.housing(indoor(0.42), rgb(0xc2c0ba), [s * 0.864, 2.985, z + pitch * 0.5], [0.016, 0.050, 0.055], 0.008, 'x', 2.);
                m.housing(indoor(0.16), rgb(0x2a2a2b), [s * 0.867, 2.935, z + pitch * 0.5], [0.014, 0.034, 0.050], 0.007, 'x', 2.);
            }
        }
        m.box_(indoor(0.22), rgb(0x7d7b77), [0., 3.2745, z], [1.2, 0.003, 0.006]);
    }
}
/// SRT 일반실: 밑이 비스듬히 올라가는 트인 선반과 누런 천장.
fn shelves(m: &CoachMesh, zs: UV, pitch: f64) {
    let (lit, tan) = (indoor(0.46), rgb(0xd9c6a8));
    valance(m, zs);
    chain(m, lit, rgb(0xe3d6c0), &[[WALL - 0.02, 2.70], [1.27, 2.775]], zs);
    chain(m, lit, tan, &[[1.27, 2.775], [1.05, 2.835], [0.88, 2.925]], zs);
    // 앞턱과 짐이 놓이는 바닥
    chain(m, lit, rgb(0xe6dcc8), &[[0.88, 2.925], [0.855, 2.945], [0.85, 2.975], [0.868, 2.995]], zs);
    chain(m, indoor(0.36), rgb(0xb7a68b), &[[0.868, 2.995], [1.30, 2.90]], zs);
    chain(m, lit, tan, &[[1.31, 2.90], [1.30, 3.00], [1.16, 3.16], [0.96, 3.225], [0.815, 3.246]], zs);
    cove(m, zs, pitch, rgb(0xffd9a0), 3.0);
    let ceiling = rgb(0xd6c09c);
    fade(m, indoor(1.10), ceiling, [0.735, 3.260], [0.45, 3.273], [1., 0.74], zs);
    fade(m, indoor(1.10), ceiling, [0.45, 3.273], [0., 3.280], [0.74, 0.60], zs);
    let n = ((zs[1] - zs[0]) / (2. * pitch)) as usize;
    for k in 0..=n {
        let z = (zs[1] + zs[0]) * 0.5 + pitch * (2. * k as f64 - n as f64);
        m.box_(indoor(0.22), rgb(0x84745c), [0., 3.2745, z], [1.4, 0.003, 0.006]);
        // 천장 가운데의 감지기
        if k < n {
            m.rod(indoor(0.6), rgb(0xefe9dc), [0., 3.279, z + pitch], [0., 3.262, z + pitch], 0.045, 14., 0.030, true);
        }
        for s in SIDES {
            m.box_(indoor(0.26), rgb(0x9b8a70), [s * 0.866, 2.955, z], [0.034, 0.050, 0.005]);
        }
    }
}
/// 객실과 문간 사이의 짙은 벽. `d`는 객실이 있는 쪽이다.
fn partition(m: &CoachMesh, z: f64, d: f64, look: &Look) {
    let (dark, f) = (if look.srt { rgb(0x6a6156) } else { rgb(0x565759) }, indoor(0.40));
    for s in SIDES {
        m.box_(f, dark, [s * 0.90, 2.17, z], [0.96, 2.10, 0.05]);
        // 벽의 작은 화면과 잡지꽂이, 접는 탁자
        m.box_(indoor(0.25), rgb(0x1c1e20), [s * 0.86, 2.42, z + d * 0.035], [0.42, 0.28, 0.03]);
        monitor(m, [s * 0.86, 2.42, z + d * 0.052], 0.37, 0.23);
        m.housing(f, rgb(0xb9bab6), [s * 0.86, 1.86, z + d * 0.05], [0.70, 0.34, 0.05], 0.03, 'z', 2.);
        for k in 0..4 {
            m.box_(indoor(0.28), rgb(0x8c8d8a), [s * 0.86, 1.34 + 0.05 * k as f64, z + d * 0.03], [0.56, 0.018, 0.012]);
        }
    }
    m.box_(f, dark, [0., 3.12, z], [0.86, 0.20, 0.05]);
    // 문 위의 표시기: 호차, 화장실, 문
    m.housing(indoor(0.20), rgb(0x1a1b1d), [0., 3.00, z + d * 0.05], [1.90, 0.115, 0.06], 0.03, 'z', 2.);
    let sign = flat_at(z + d * 0.084);
    for (x, w, c) in [(-0.80, 0.07, 0xd84a34), (-0.68, 0.06, 0xe9e9e4), (-0.58, 0.06, 0xe9e9e4), (-0.40, 0.07, 0xff4a2c), (0.40, 0.06, 0xd84a34), (0.55, 0.09, 0x49b45f), (0.72, 0.09, 0x49b45f)] {
        m.sheet(display(1.8, 6.), rgb(c), &sign, x - w / 2., 2.972, x + w / 2., 3.028, None);
    }
    // 저절로 열리는 유리문. 아래는 흰 무늬 유리다.
    m.box_(indoor(0.30), rgb(0x9b9ea0), [0., 2.12, z], [0.84, 1.98, 0.02]);
    for e in SIDES {
        let at = flat_at(z + e * 0.013);
        m.round(indoor(0.52), rgb(0xe1e6e4), &at, 0., 1.83, 0.70, 1.26, 0.03, 3.);
        m.round(finish(0.08, 0., 0.24, 1.), rgb(0x40484b), &at, 0., 2.77, 0.70, 0.50, 0.03, 3.);
        m.box_(STEEL, SILVER, [0.30, 2.05, z + e * 0.024], [0.03, 0.26, 0.02]);
    }
}
/// 문간: 짐칸, 접는 의자, 화장실 바깥벽, 연결 통로.
fn vestibule(m: &CoachMesh, kind: Kind, look: &Look) {
    let (door, [z0, z1], stop) = (kind.door(), kind.saloon(), kind.face() - BOOT);
    let pale = if look.srt { rgb(0xd9ccb4) } else { rgb(0xd9dbdc) };
    let f = indoor(0.46);
    let gate = door - 0.74;
    let ground = if look.srt { rgb(0xa8947a) } else { rgb(0x7c8082) };
    // 겉판의 안쪽을 가리는 안벽. 문 자리만 비운다.
    for s in SIDES {
        flank(m, finish(0.6, 0., 0.42, look.part(48. + kind.style())), s, [FLOOR - 0.07, 3.40], &[-stop, z0 + 0.03], -0.035);
    }
    m.quad(indoor(0.30), ground, [-1.20, FLOOR, -stop - 0.2], [-1.20, FLOOR, z0], [1.20, FLOOR, z0], [1.20, FLOOR, -stop - 0.2], None, None, None);
    let edge = if look.srt { 1.36 } else { 1.28 };
    m.quad(f, tint(pale, 0.97), [-edge, 3.14, -stop], [-edge, 3.14, z0], [edge, 3.14, z0], [edge, 3.14, -stop], None, None, None);
    for (x, z) in [(-0.6, door + 0.2), (0.6, door + 0.2), (0., door - 0.35), (0., gate - 0.6), (0., gate - 1.4)] {
        m.rod(indoor(3.6), rgb(0xfff4e0), [x, 3.137, z], [x, 3.128, z], 0.062, 14., 0.055, true);
    }
    for s in SIDES {
        // 문 옆 기둥의 세로 손잡이와 비상 장치
        for (z, d) in [(door - 0.66, 1.), (door + 0.66, -1.)] {
            let (x, w) = if look.srt { (1.27, 0.24) } else { (1.2575, 0.215) };
            m.housing(f, pale, [s * x, 2.06, z], [w, 1.90, 0.15], 0.05, 'y', 2.);
            m.tube(STEEL, rgb(0xc9cac7), &[[s * 1.15, 1.42, z + d * 0.02], [s * 1.12, 1.46, z + d * 0.03], [s * 1.12, 2.20, z + d * 0.03], [s * 1.15, 2.24, z + d * 0.02]], 0.014, 7., false);
            m.housing(indoor(0.46), tint(pale, 1.12), [s * 1.143, 2.47, z], [0.022, 0.34, 0.11], 0.012, 'x', 2.);
            if d > 0. {
                // 비상 문 손잡이가 든 붉은 창
                m.box_(indoor(0.50), rgb(0xa8261e), [s * 1.130, 2.48, z], [0.006, 0.20, 0.062]);
                m.box_(indoor(0.60), rgb(0xe9e6de), [s * 1.126, 2.44, z], [0.004, 0.020, 0.040]);
            } else {
                // 말하는 곳과 여닫이 단추
                m.box_(indoor(0.60), rgb(0xd9b63c), [s * 1.130, 2.57, z], [0.006, 0.075, 0.070]);
                for (y, c) in [(2.47, 0x55585a), (2.40, 0x3aa35c), (2.35, 0xc33a2c)] {
                    m.rod(indoor(0.55), rgb(c), [s * 1.133, y, z], [s * 1.124, y, z], 0.016, 10., 0.014, true);
                }
            }
        }
        // 문을 여는 기기를 덮은 불룩한 천장
        let x = if look.srt { 1.13 } else { 1.03 };
        m.housing(f, tint(pale, 0.96), [s * x, 3.13, door], [0.50, 0.24, 1.26], 0.10, 'z', 4.);
        // 문턱 양옆의 막음판과 단 둘, 휠체어용 경사판
        for d in SIDES {
            let (x, w) = if look.srt { (1.33, 0.26) } else { (1.2975, 0.195) };
            m.box_(indoor(0.36), tint(pale, 0.82), [s * x, 0.93, door + d * 0.585], [w, 0.44, 0.02]);
        }
        m.box_(STEEL, rgb(0xb5b8b8), [s * 1.255, 0.94, door], [0.13, 0.025, 1.12]);
        m.box_(indoor(0.42), rgb(0xc4c7c8), [s * 1.195, 1.04, door], [0.014, 0.18, 1.10]);
        m.box_(indoor(0.38), rgb(0xa9acad), [s * 1.32, 0.85, door], [0.014, 0.17, 1.10]);
        let (x, w) = if look.srt { (1.385, 0.14) } else { (1.3575, 0.085) };
        m.box_(STEEL, rgb(0xa3a6a6), [s * x, 0.752, door], [w, 0.022, 1.12]);
        for k in 0..9 {
            m.box_(indoor(0.24), rgb(0x73777a), [s * 1.187, 0.965 + 0.017 * k as f64, door], [0.003, 0.004, 1.06]);
        }
    }
    // SRG-48 https://sonicrailgarden.sakura.ne.jp/seat_korea_140000ktx/201.jpg
    // 미끄럼 방지선은 strip 한 번에 양측이 모두 생긴다.
    strip(m, finish(0.5, 0.3, 0.3, 1.), rgb(0xd3b23a), [1.20, FLOOR + 0.003], [1.165, FLOOR + 0.003], [door - 0.56, door + 0.56]);
    // 왼쪽은 화장실의 굽은 벽, 오른쪽은 짐칸과 기기함
    let inner = [gate - 0.02, -stop + 0.02];
    let mid = (inner[0] + inner[1]) / 2.;
    let long = inner[0] - inner[1];
    for s in SIDES {
        m.housing(f, pale, [s * 0.90, 2.13, mid], [0.94, 2.02, long], 0.16, 'y', 3.);
    }
    let left = side_at(-0.424);
    m.ring(indoor(0.18), rgb(0x505457), &left, mid, 2.06, 0.66, 1.84, 0.05, 0.010);
    m.box_(STEEL, SILVER, [-0.415, 2.02, mid + 0.24], [0.03, 0.16, 0.035]);
    m.box_(indoor(1.4), rgb(0x3aa35c), [-0.421, 2.17, mid + 0.24], [0.006, 0.026, 0.06]);
    let sign = flat_at(gate - 0.010);
    m.sheet(indoor(0.7), rgb(0x2a4f9b), &sign, -1.00, 2.34, -0.88, 2.46, None);
    // 소화기 칸: 흰 테, 어두운 속, 붉은 통과 그 밑의 안내판
    m.ring(indoor(0.30), rgb(0xa8acae), &sign, -0.66, 2.36, 0.22, 0.56, 0.02, 0.008);
    m.round(indoor(0.14), rgb(0x24272a), &sign, -0.66, 2.37, 0.13, 0.46, 0.02, 3.);
    m.rod(indoor(0.42), rgb(0xb7261d), [-0.66, 2.17, gate], [-0.66, 2.44, gate], 0.048, 12., 0.048, true);
    m.rod(indoor(0.30), rgb(0x2b2b2c), [-0.66, 2.44, gate], [-0.66, 2.52, gate], 0.022, 8., 0.016, true);
    m.sheet(indoor(0.55), rgb(0xb2302a), &flat_at(gate - 0.004), -0.74, 1.99, -0.66, 2.06, None);
    m.sheet(indoor(0.55), rgb(0x3b7f45), &flat_at(gate - 0.004), -0.66, 1.99, -0.58, 2.06, None);
    // 짐칸 위쪽의 갈색 유리와 알루미늄 테, 안내문
    let pane = flat_at(gate + 0.004);
    m.sheet(finish(0.08, 0., 0.42, 1.), rgb(0x65574a), &pane, 0.63, 2.03, 1.15, 2.97, None);
    m.housing(indoor(0.36), rgb(0xb9bcbd), [0.89, 2.99, gate + 0.004], [0.58, 0.036, 0.036], 0.008, 'x', 1.);
    m.housing(indoor(0.36), rgb(0xb9bcbd), [0.89, 2.01, gate + 0.004], [0.58, 0.036, 0.036], 0.008, 'x', 1.);
    for x in [0.615, 1.165] {
        m.housing(indoor(0.36), rgb(0xb9bcbd), [x, 2.50, gate + 0.004], [0.036, 1.0, 0.036], 0.008, 'y', 1.);
    }
    m.sheet(indoor(0.55), rgb(0xe2e0d4), &flat_at(gate + 0.010), 0.76, 2.22, 1.02, 2.72, None);
    // 유리 너머로 비치는 선반 셋
    for y in [2.14, 2.42, 2.78] {
        m.sheet(indoor(0.24), rgb(0x8b7a68), &flat_at(gate + 0.007), 0.63, y, 1.15, y + 0.018, None);
    }
    for k in 0..8 {
        m.sheet(indoor(0.40), rgb(0x9a9a86), &flat_at(gate + 0.013), 0.79, 2.28 + 0.05 * k as f64, 0.99, 2.30 + 0.05 * k as f64, None);
    }
    // 연결 통로 양옆의 접는 의자: 천 등받이 앞에 흰 앉을깨가 접혀 있다.
    for s in SIDES {
        let z = gate + 0.02;
        m.housing(finish(0.85, 0., 0.42, look.weave[1]), look.cloth[1], [s * 0.84, 1.78, z + 0.03], [0.42, 0.36, 0.09], 0.05, 'z', 3.);
        m.housing(f, tint(pale, 1.04), [s * 0.84, 1.55, z + 0.09], [0.44, 0.46, 0.05], 0.05, 'z', 3.);
        m.box_(indoor(0.30), rgb(0x9a9d9e), [s * 0.84, 1.31, z + 0.05], [0.34, 0.05, 0.05]);
    }
    // 객실 벽 쪽: 위는 유리, 아래는 난방 덮개. 한쪽에는 신문꽂이가 있다.
    for s in SIDES {
        let wall = z0 - 0.028;
        m.sheet(finish(0.08, 0., 0.20, 1.), rgb(0x3b3a37), &flat_at(wall - 0.004), s * 0.82 - 0.34, 2.52, s * 0.82 + 0.34, 3.00, None);
        m.housing(f, tint(pale, 1.03), [s * 0.82, 1.47, wall - 0.07], [0.68, 0.60, 0.13], 0.02, 'x', 2.);
        for k in 0..14 {
            m.box_(indoor(0.22), rgb(0x5d6163), [s * 0.82 - 0.30 + 0.046 * k as f64, 1.735, wall - 0.137], [0.024, 0.075, 0.004]);
        }
        if s < 0. {
            for k in 0..3 {
                let y = 1.92 + 0.19 * k as f64;
                m.box_(f, pale, [s * 0.82, y, wall - 0.065], [0.66, 0.11, 0.012]);
                m.box_(f, pale, [s * 0.82, y - 0.05, wall - 0.035], [0.66, 0.012, 0.07]);
                for e in SIDES {
                    m.box_(indoor(0.44), rgb(0xc9c5b8), [s * 0.82 + e * 0.165, y + 0.04, wall - 0.035], [0.30, 0.15, 0.016]);
                    m.box_(indoor(0.30), rgb(0x5a5a58), [s * 0.82 + e * 0.165, y + 0.088, wall - 0.044], [0.22, 0.022, 0.003]);
                }
            }
        }
    }
    // 연결 통로의 둥근 테
    for z in [gate - 0.06, -stop + 0.05] {
        let at = flat_at(z);
        m.ring(indoor(0.30), rgb(0x8f9497), &at, 0., 2.12, 0.98, 2.06, 0.16, 0.055);
        m.ring(indoor(0.12), rgb(0x26282a), &at, 0., 2.12, 0.87, 1.95, 0.13, 0.014);
    }
    m.box_(indoor(0.10), rgb(0x141517), [0., 2.1, -stop - 0.18], [0.90, 2.0, 0.01]);
    // 반대쪽 끝
    if kind == Kind::End {
        m.box_(IRON, rgb(0x232527), [0., 2.2, (z1 + stop) / 2. + 0.05], [2.68, 2.1, stop - z1 - 0.15]);
    } else {
        m.quad(indoor(0.30), ground, [-0.45, FLOOR, z1], [-0.45, FLOOR, stop + 0.2], [0.45, FLOOR, stop + 0.2], [0.45, FLOOR, z1], None, None, None);
        m.box_(indoor(0.10), rgb(0x141517), [0., 2.1, stop + 0.18], [0.90, 2.0, 0.01]);
    }
}
/// JUN-38,39 (https://2427junction.com/61z-07240.jpg)의 자판기. SRT 6호차에서 5호차로 가는 문간
/// 짐칸의 통로 쪽에 매립한다. 유리와 결제부의 높이 및 깊이는 사진 비례 추정이다.
fn vending_machine(kind: Kind) -> Shapes {
    let m = mesh();
    let z = (kind.door() - 0.74 - kind.face() + BOOT) / 2.;
    let plate = |x: f64, dz: f64, h: f64, w: f64, tall: f64, c: f64, glow: f64| {
        m.box_(indoor(glow), c, [x, FLOOR + h, z + dz], [0.006, tall, w]);
    };
    plate(0.428, 0., 0.98, 0.82, 1.84, rgb(0xd4cbbb), 0.42);
    plate(0.423, 0., 1.37, 0.72, 0.89, rgb(0x273143), 0.33);
    for i in 0..4 {
        let h = 0.962 + 0.205 * i as f64;
        plate(0.414, 0., h, 0.695, 0.022, SILVER, 0.62);
        for j in 0..7 {
            let dz = 0.092 * (j as f64 - 3.);
            let c = [0x799cae, 0x6b899b, 0xb0c0c7, 0x748b80, 0xb99775][(i * 3 + j) % 5];
            plate(0.417, dz, h + 0.078, 0.065, 0.132, rgb(c), 0.73);
            plate(0.416, dz, h + 0.157, 0.031, 0.027, SILVER, 0.76);
        }
    }
    plate(0.410, 0., 1.780, 0.67, 0.026, rgb(0xc6ddff), 2.4);
    plate(0.421, 0., 0.31, 0.44, 0.155, DARK, 0.25);
    plate(0.422, 0.07, 0.72, 0.37, 0.202, DARK, 0.14);
    plate(0.416, 0.12, 0.76, 0.119, 0.052, rgb(0x91bdbc), 0.95);
    plate(0.412, -0.075, 0.65, 0.14, 0.134, rgb(0xd09a2a), 0.58);
    plate(0.407, -0.075, 0.65, 0.108, 0.032, DARK, 0.22);
    m.rod(COATED, DARK, [0.424, FLOOR + 0.764, z - 0.237], [0.393, FLOOR + 0.764, z - 0.237], 0.071, 12., 0.063, true);
    Shapes::pack(m, mesh(), mesh())
}

/// 도는 의자 하나. `f`는 앉은 사람이 보는 쪽이다. 원점은 바닥, 의자 가운데다.
fn chair(m: &CoachMesh, [x, y, z]: V, f: f64, first: bool, single: bool, look: &Look) {
    let (cloth, rest) = (look.cloth[!first as usize], look.rest);
    let lit = indoor(0.44);
    let woven = finish(0.85, 0., 0.44, look.weave[!first as usize]);
    let half = if first { 0.255 } else { 0.215 };
    let wing = if first { 0.085 } else { 0.040 };
    let plastic = rgb(0xcfd0cb);
    // 등받이: 아래가 좁고 어깨가 넓으며, 양옆이 앞으로 나와 몸을 감싼다.
    let lean = |h: f64| z - f * (0.165 + (h - 0.42) * 0.31);
    // 특실은 머리 옆이 날개처럼 벌어지고 위가 곧다. 일반실의 산천은 어깨가 조금 벌어지고 SRT는 위가 둥글다.
    let shape = if first {
        [(0.40, 0.88, 0.050, 0.3), (0.55, 0.86, 0.060, 0.7), (0.72, 0.87, 0.056, 0.8), (0.88, 0.94, 0.052, 1.0), (0.985, 1.05, 0.052, 1.3), (1.10, 1.13, 0.050, 1.35), (1.20, 1.12, 0.040, 1.1), (1.235, 1.04, 0.008, 0.6)]
    } else if look.srt {
        [(0.40, 0.92, 0.050, 0.3), (0.55, 0.96, 0.060, 0.7), (0.72, 1.00, 0.056, 0.8), (0.88, 1.01, 0.052, 1.0), (1.02, 1.00, 0.052, 1.1), (1.13, 0.94, 0.050, 0.9), (1.20, 0.80, 0.036, 0.6), (1.232, 0.58, 0.008, 0.2)]
    } else {
        [(0.40, 0.90, 0.050, 0.3), (0.55, 0.88, 0.060, 0.7), (0.72, 0.89, 0.056, 0.8), (0.88, 0.96, 0.052, 1.0), (1.02, 1.05, 0.052, 1.25), (1.13, 1.08, 0.050, 1.2), (1.195, 1.00, 0.036, 0.8), (1.232, 0.74, 0.008, 0.2)]
    };
    let rows: Vec<Vec<V>> = shape
        .into_iter()
        .map(|(h, w, thick, k)| {
            let point = |u: f64, t: f64| [x + u * half * w, y + h, lean(h) + f * t];
            let mut ring: Vec<V> = [-1., -0.88, -0.6, 0., 0.6, 0.88, 1.].map(|u: f64| point(u, thick + wing * k * u.abs().powi(3) - if u.abs() > 0.95 { 0.025 } else { 0. })).to_vec();
            ring.extend([0.96, 0.7, -0.7, -0.96].map(|u: f64| point(u, -thick)));
            ring.push(ring[0]);
            ring
        })
        .collect();
    let middle = |p: V| [x, p[1] - 0.04, lean(p[1] - y)];
    skin(m, woven, cloth, &rows[..5], middle);
    skin(m, woven, if first { look.trim[0] } else { cloth }, &rows[4..], middle);
    // 방석: 앞이 둥글게 말려 내려간다.
    let pad = [(-0.17, 0.36, 0.44, 0.9), (0.05, 0.355, 0.455, 0.98), (0.20, 0.36, 0.468, 1.), (0.29, 0.375, 0.455, 0.98), (0.335, 0.40, 0.425, 0.92)];
    let rows: Vec<Vec<V>> = pad
        .into_iter()
        .map(|(t, lo, hi, w)| {
            [[-1., 0.5], [-0.93, 1.], [-0.5, 0.92], [0.5, 0.92], [0.93, 1.], [1., 0.5], [0.9, 0.], [-0.9, 0.], [-1., 0.5]].map(|[u, v]: UV| [x + u * half * w, y + mix(lo, hi, v), z + f * t]).to_vec()
        })
        .collect();
    skin(m, woven, tint(cloth, 0.94), &rows, |p| [x, y + 0.40, p[2] - f * 0.05]);
    // 머리받침과 흰 덮개
    if first {
        m.housing(lit, look.trim[1], [x, y + 1.08, lean(1.08) + f * 0.085], [0.40, 0.19, 0.07], 0.06, 'x', 2.);
    }
    // 특실의 것은 불룩한 머리받침 위로, 일반실의 것은 오목한 등받이를 따라 덮인다.
    let front = if first { [0.100, 0.138, 0.162, 0.055] } else { [0.064, 0.066, 0.062, 0.030] };
    let rows = [(0.96, front[0]), (1.05, front[1]), (1.17, front[2]), (1.244, front[3]), (1.242, -0.030), (1.19, -0.056), (1.12, -0.064)];
    let cover: Vec<Vec<V>> = rows
        .map(|(h, t)| {
            let bend = |u: f64| if t > 0.05 && !first { wing * 1.25 * u.abs().powi(3) } else { 0. };
            [-0.50, -0.34, -0.17, 0., 0.17, 0.34, 0.50].map(|u| [x + u * half, y + h, lean(h) + f * (t + bend(u))]).to_vec()
        })
        .to_vec();
    skin(m, finish(0.8, 0., 0.44, 10.), rest, &cover, |_| [x, y + 1.05, lean(1.05)]);
    // TFV-04 가운데, SRG-25. 수직판을 세우면 기울어진 등판 위쪽에 파묻힌다.
    // 등받이 뒤 테이블과 접힘 경첩을 등판에서 같은 간격으로 띄운다.
    let back = |dx: f64, h: f64, t: f64| [x + dx, y + h, lean(h) - f * t];
    let panel = |h0: f64, h1: f64, t: f64, w: f64, c: f64| {
        let p = |dx: f64, h: f64| back(dx, h, t);
        m.quad(lit, c, p(-w, h0), p(w, h0), p(w, h1), p(-w, h1), None, None, None);
    };
    let w = half * 0.83;
    panel(0.48, 0.96, 0.067, w, tint(plastic, 0.80));
    panel(0.59, 0.88, 0.079, w - 0.014, plastic);
    for s in SIDES {
        let dx = s * (w - 0.014);
        m.rod(STEEL, SILVER, back(dx, 0.52, 0.061), back(dx, 0.60, 0.080), 0.009, 6., 0.008, true);
        m.rod(lit, plastic, back(dx, 0.59, 0.079), back(dx, 0.88, 0.079), 0.007, 6., 0.007, true);
    }
    m.box_(lit, rgb(0x757775), back(0., 0.888, 0.080), [0.053, 0.043, 0.020]);
    // 특실 앞 좌석의 T자 발받침. SRG-25의 폭과 굽은 지지대는 사진 비례 추정.
    if first {
        let p = |dx: f64, h: f64, d: f64| [x + dx, y + h, z - f * d];
        m.box_(lit, plastic, p(0., 0.28, 0.184), [0.094, 0.08, 0.112]);
        m.rod(lit, plastic, p(0., 0.28, 0.21), p(0., 0.16, 0.35), 0.034, 6., 0.030, true);
        m.housing(lit, rgb(0x797a77), p(0., 0.16, 0.35), [0.32, 0.042, 0.073], 0.014, 'x', 2.);
        for i in -8..=8 {
            m.box_(lit, SILVER, p(0.018 * i as f64, 0.181, 0.35), [0.005, 0.005, 0.056]);
        }
    }
    for s in SIDES {
        // JUN-35 좌석 한 쌍에 팔걸이 셋. 중앙은 통로 쪽 의자에서만 만든다.
        if !single && x.abs() > 0.85 && s * x < 0. {
            continue;
        }
        let edge = armrest(x, s, first, single);
        if !look.srt {
            saloon::arm(m, [edge, y, z], f, s, first, look);
            continue;
        }
        m.housing(lit, plastic, [edge, y + 0.625, z + f * 0.07], [0.052, 0.055, 0.40], 0.02, 'z', 2.);
        m.housing(woven, tint(cloth, 1.05), [edge, y + 0.656, z + f * 0.09], [0.044, 0.016, 0.31], 0.007, 'z', 2.);
        let side = [[-0.17, 0.62], [-0.02, 0.62], [0.10, 0.36], [0.02, 0.27], [-0.14, 0.30]].map(|[t, h]: UV| [edge - s * 0.012, y + h, z + f * t]);
        for k in 1..4 {
            m.tri(lit, tint(plastic, 0.94), side[0], side[k], side[k + 1]);
        }
    }
    m.box_(lit, tint(plastic, 0.86), [x, y + 0.30, z + f * 0.03], [half * 1.7, 0.09, 0.36]);
    m.box_(indoor(0.32), rgb(0x7d8183), [x, y + 0.13, z], [0.09, 0.26, 0.30]);
    if !look.srt {
        saloon::chair(m, [x, y, z], f, first, look);
    }
}
// 국토교통부 철도업무편람 105쪽 KTX-II와 호남고속의 좌석 폭 535/660, 통로 폭 450/520 mm.
// https://www.codil.or.kr/filebank/original/MA/OTKCMA160589/OTKCMA160589.pdf#page=109
// 팔걸이 공유를 포함한 모듈 폭으로 해석. SRT 303은 같은 계열 치수를 적용한 추정이다.
const PAIR: f64 = 0.760;
const STANDARD: [f64; 4] = [-1.0275, -0.4925, 0.4925, 1.0275];
const FIRST: [f64; 3] = [-0.92, 0.26, 0.92];
const ACCESSIBLE: [f64; 3] = [-1.0275, 0.4925, 1.0275];
const fn aisle(first: bool) -> UV {
    // 3호차는 차체가 돌아가므로 객실 좌표계에서는 통로가 오른쪽에 있다.
    if first { [0.07, 0.59] } else { [-0.225, 0.225] }
}
fn armrest(x: f64, s: f64, first: bool, single: bool) -> f64 {
    let half = if first { 0.33 } else { 0.2675 };
    let center = !single && x.abs() < 0.85 && s * x > 0.;
    x + s * if center { half } else { half - 0.026 }
}

/// 열 번호는 서울 쪽에서 시작한다. 좌석은 객차의 회전과 무관하게 진행 쪽을 본다.
#[derive(Clone, Copy)]
struct Seating {
    standard_rows: usize,
    accessible: bool,
    first: bool,
    pitch: f64,
}
impl Seating {
    fn new(look: &Look, coach: usize) -> Self {
        let (first, accessible) = (coach == 3, coach == 1);
        let seats = look.capacity[coach - 1];
        Self { standard_rows: (seats - if accessible { 5 } else { 0 }) / if first { 3 } else { 4 }, accessible, first, pitch: look.pitch[first as usize] }
    }
    fn rows(self) -> usize {
        self.standard_rows + if self.accessible { 2 } else { 0 }
    }
    fn center(self, row: usize) -> f64 {
        (row as f64 - (self.rows() - 1) as f64 / 2.) * self.pitch
    }
}

/// 같은 일반실의 4열, 2열, 1열 묶음을 공유한다. 1호차 끝 두 열은 따로 만든다.
fn chairs(xs: &[f64], rows: usize, look: &Look, first: bool) -> Shapes {
    let m = mesh();
    for i in 0..rows {
        let z = i as f64 * look.pitch[first as usize];
        if look.srt {
            reading(&m, z, first, xs.len() == 3);
        }
        for &x in xs {
            chair(&m, [x, FLOOR, z], -1., first, xs.len() == 3 && x < 0., look);
            if first || x.abs() > 0.85 {
                continue;
            }
            let mid = PAIR * x.signum();
            m.box_(indoor(0.42), rgb(0xd6d6d1), [mid, FLOOR + 0.24, z - 0.22], [0.085, 0.085, 0.05]);
            m.rod(indoor(0.14), DARK, [mid, FLOOR + 0.24, z - 0.245], [mid, FLOOR + 0.24, z - 0.249], 0.026, 10., 0.026, true);
        }
    }
    Shapes::pack(m, mesh(), mesh())
}
/// 전동휠체어석은 고정구 네 곳이 있는 빈 공간. 각 고정구의 위치와 크기는 추정이다.
fn bays() -> Shapes {
    let m = mesh();
    for side in SIDES {
        for dx in SIDES {
            for dz in SIDES {
                let p = [side * 0.82 + dx * 0.295, FLOOR + 0.003, dz * 0.38];
                m.box_(STEEL, GREY, p, [0.09, 0.006, 0.12]);
                m.box_(RUBBERY, DARK, [p[0], p[1] + 0.004, p[2]], [0.048, 0.004, 0.076]);
            }
        }
    }
    Shapes::pack(m, mesh(), mesh())
}
fn people(kind: Kind, seed: u32, even: bool, look: &Look) -> Shapes {
    let m = mesh();
    let mut dice = seed.wrapping_mul(2654435761) | 1;
    let mut chance = || {
        dice ^= dice << 13;
        dice ^= dice >> 17;
        dice ^= dice << 5;
        dice as f64 / u32::MAX as f64
    };
    let coats = [0x2a2c31, 0x5b5f66, 0x7c6a55, 0x33475f, 0x8c8478, 0x6e3335, 0xb9b4a8, 0x3d4a3c];
    // 1호차는 전동휠체어 공간과 그 앞줄을 비운다. 일반실은 같은 홀짝 열의 중앙 10/11열만 공유.
    let xs: &[f64] = if kind == Kind::First { &FIRST } else { &STANDARD };
    let pitch = look.pitch[(kind == Kind::First) as usize];
    let n = if even { 10 } else { 11 };
    for row in 0..n {
        let z = (row as f64 - (n - 1) as f64 / 2. - if kind == Kind::End { 1. } else { 0. }) * pitch;
        for &x in xs {
            if chance() < 0.34 {
                let coat = rgb(coats[(chance() * 7.99) as usize]);
                passenger(&m, [x, FLOOR, z], -1., coat, rgb(if chance() < 0.8 { 0x1d1a18 } else { 0x4a3a2c }));
            }
        }
    }
    let [z0, z1] = kind.saloon();
    let half = (z1 - z0) / 2. - 0.7;
    for _ in 0..7 {
        let (s, z, w) = (if chance() < 0.5 { -1. } else { 1. }, mix(-half, half, chance()), mix(0.35, 0.6, chance()));
        let c = [0x23252b, 0x3a4c66, 0x6a3a34, 0x77705f][(chance() * 3.99) as usize];
        m.housing(indoor(0.3), rgb(c), [s * 1.10, 3.075, z], [0.36, 0.15, w], 0.05, 'z', 2.);
    }
    Shapes::pack(m, mesh(), mesh())
}

// ---------------------------------------------------------------- 문짝과 발판
/// 문짝은 문틀보다 조금 크고 겉으로 나온 플러그도어다. 중간차의 좌표로 만들고 끝 객차는 마디를 옮긴다.
const LEAF: UV = [-6.835, -5.595];
fn far_leaf(m: &CoachMesh, s: f64, look: &Look) {
    flank(m, finish(0.3, 0.05, 0., look.part(44.)), s, [0.70, 3.215], &LEAF, 0.006);
    flank(m, finish(0.08, 0., 0.45, 90.), s, [1.5, 2.65], &[-6.6, -5.83], -0.006);
}
fn leaf(s: f64, look: &Look, near: bool) -> Shapes {
    let (m, glass) = (mesh(), mesh());
    if !near {
        far_leaf(&m, s, look);
        return Shapes::pack(m, glass, mesh());
    }
    flank(&m, finish(0.3, 0.05, 0., look.part(44.)), s, [0.70, 3.215], &LEAF, 0.006);
    flank(&glass, finish(0.05, 0., 0., look.part(44.)), s, [1.5, 2.65], &[-6.6, -5.83], -0.006);
    let inside = if look.srt { rgb(0xcfc3ac) } else { rgb(0x3c4594) };
    let edge = |y: f64, z: f64, t: f64| [s * (width(y) + 0.006 - t), y, z];
    let middle = (LEAF[0] + LEAF[1]) / 2.;
    let back = |z: f64, y: f64| edge(y, z, 0.055);
    if !look.srt {
        shell::lining(&m, s, inside);
    } else {
        let hs: Vec<f64> = (0..=10).map(|k| mix(0.70, 3.215, k as f64 / 10.)).collect();
        for z in LEAF {
            for h in hs.windows(2) {
                m.quad(RUBBERY, rgb(0x232527), edge(h[0], z, 0.), edge(h[1], z, 0.), edge(h[1], z, 0.055), edge(h[0], z, 0.055), None, None, None);
            }
        }
        // 안쪽 면: 둥근 창을 비우고 채운다.
        let hole = rounded(middle, 2.08, 0.67, 1.04, 0.325, 6.);
        let rim: Vec<V> = hole.iter().map(|[z, y]| back(*z, *y)).collect();
        let (w, lo, hi) = ((LEAF[1] - LEAF[0]) / 2., 0.70, 3.215);
        let outer: Vec<V> = hole
            .iter()
            .map(|[z, y]| {
                let (u, v) = (z - middle, y - 2.08);
                let k = js::min(w / u.abs().max(1e-6), if v > 0. { (hi - 2.08) / v.max(1e-6) } else { (2.08 - lo) / (-v).max(1e-6) });
                back(middle + u * k, 2.08 + v * k)
            })
            .collect();
        m.loft(indoor(0.34), inside, &outer, &rim, true);
        m.loft(indoor(0.22), rgb(0x9da1a4), &rim, &hole.iter().map(|[z, y]| edge(*y, *z, 0.014)).collect::<Vec<_>>(), true);
    }
    let at = |z, y| edge(y, z, -0.004);
    m.ring(COATED, GREY, &at, middle, 2.08, 0.737, 1.105, 0.353, 0.018);
    // 하부 오목 손잡이는 손톱 홈과 테두리가 문짝과 같이 움직인다.
    let x = LEAF[0] + 0.10;
    m.round(RUBBERY, DARK, &at, x, 1.315, 0.057, 0.211, 0.026, 3.);
    m.ring(STEEL, SILVER, &at, x, 1.315, 0.078, 0.237, 0.034, 0.011);
    m.rod(STEEL, SILVER, edge(1.237, x, -0.009), edge(1.384, x, -0.009), 0.009, 7., 0.009, true);
    m.rod(STEEL, SILVER, back(LEAF[0] + 0.10, 1.30), back(LEAF[0] + 0.10, 1.62), 0.014, 8., 0.014, true);
    Shapes::pack(m, glass, mesh())
}
/// 문이 열리면 치마에서 나오는 발판.
fn step(s: f64, look: &Look) -> Shapes {
    let m = mesh();
    let (x, w) = if look.srt { (1.555, 0.21) } else { (1.52, 0.28) };
    m.box_(STEEL, rgb(0xb9bcbc), [s * x, 0.50, 0.], [w, 0.026, 0.94]);
    for k in 0..5 {
        let rib = if look.srt { 1.475 + 0.040 * k as f64 } else { 1.415 + 0.054 * k as f64 };
        m.box_(STEEL, rgb(0x7f8384), [s * rib, 0.515, 0.], [0.012, 0.008, 0.92]);
    }
    m.box_(STEEL, rgb(0xd0b03a), [s * 1.655, 0.508, 0.], [0.012, 0.020, 0.94]);
    Shapes::pack(m, mesh(), mesh())
}

// ---------------------------------------------------------------- 글자
const SHEET: UV = [1024., 512.];
const fn spot(x: f64, y: f64, w: f64, h: f64) -> Rect {
    [x / SHEET[0], y / SHEET[1], w / SHEET[0], h / SHEET[1]]
}
const NUMBER: Rect = spot(0., 256., 256., 128.);
fn seat_range(coach: usize) -> Rect {
    spot((coach - 1) as f64 * 128., 384., 128., 128.)
}
const CHAIR: Rect = spot(512., 256., 128., 128.);
const NOTES: Rect = spot(640., 256., 256., 128.);
fn board(car: usize) -> Rect {
    let i = (car - 1) as f64;
    spot((i % 4.) * 256., js::floor(i / 4.) * 128., 256., 112.)
}
fn prints(look: &Look, lit: bool) -> crate::texture::Texture {
    canvas_map(SHEET[0], SHEET[1], |c, w, h| {
        c.clear_rect(0., 0., w, h);
        if lit {
            c.set_fill_style(hex(0x000000));
            c.fill_rect(0., 0., w, h);
        }
        c.set_text_align(Align::Center);
        c.set_text_baseline(Baseline::Middle);
        let write = |s: &str, x: f64, y: f64, size: f64, weight: u16, color: u32| {
            c.set_fill_style(hex(color));
            c.set_font(Font::new(LETTERS, weight, size));
            c.fill_text(s, x, y, None);
        };
        for i in 0..8 {
            let (x, y) = ((i % 4) as f64 * 256., (i / 4) as f64 * 128.);
            if !lit {
                c.set_fill_style(hex(0x0b0c0e));
                c.fill_rect(x, y, 256., 112.);
                c.set_fill_style(hex(0x1d1d18));
                c.fill_rect(x + 12., y + 10., 232., 92.);
            }
            // 윗줄은 네모 안의 호차 번호, 아랫줄은 붉은 글이다. 열차마다 다른 열번과 행선 대신 호차와 객실만 적는다.
            c.set_stroke_style(hex(0x7ee04a));
            c.set_line_width(3.);
            c.stroke_rect(x + 18., y + 15., 52., 36.);
            write(&format!("{}", i + 1), x + 44., y + 34., 38., 700, 0xff8a2a);
            write("호차", x + 112., y + 34., 38., 700, 0x7ee04a);
            write(if CARS[i + 1].name == "특실" { "특    실" } else { "일 반 실" }, x + 128., y + 79., 40., 700, 0xff3a34);
            // 점으로 된 화면
            c.set_fill_style(hex(if lit { 0x000000 } else { 0x12120f }));
            for k in 0..58 {
                c.fill_rect(x + 12. + 4. * k as f64, y + 10., 1.2, 92.);
            }
            for k in 0..23 {
                c.fill_rect(x + 12., y + 10. + 4. * k as f64, 232., 1.2);
            }
        }
        if lit {
            return;
        }
        write(look.number, 128., 320., 118., 600, 0x24262a);
        let ink = if look.srt { 0x3a3136 } else { 0xf4f4f0 };
        // TFV-04 2호차 13D→1A. 3호차 끝자리는 10C/11C, 303편성의 표기 방식은 B형 준용.
        // https://korailtalk.co.kr/304/  https://korailtalk.co.kr/486/
        for coach in 1..=8 {
            let x = (coach as f64 - 0.5) * 128.;
            let layout = Seating::new(look, coach);
            write("좌석번호", x, 418., 22., 500, ink);
            write(&format!("{}{}→1A", layout.rows(), if layout.first { "C" } else { "D" }), x, 472., 28., 500, ink);
        }
        // 휠체어 표시
        c.set_fill_style(hex(ink));
        c.begin_path();
        c.arc(570., 272., 10., 0., TAU);
        c.fill();
        c.set_stroke_style(hex(ink));
        c.set_line_width(9.);
        c.begin_path();
        c.move_to(570., 288.);
        c.line_to(572., 322.);
        c.line_to(598., 322.);
        c.line_to(612., 356.);
        c.line_to(624., 350.);
        c.stroke();
        c.set_line_width(7.);
        c.begin_path();
        c.arc(576., 338., 32., 0.25, 4.2);
        c.stroke();
        write("Bogie", 700., 280., 22., 500, 0x55585b);
        write("1000 kg", 820., 280., 20., 500, 0x55585b);
        write("▽", 700., 330., 30., 500, 0x55585b);
    })
}
fn furnish(kit: &Surfaces, look: &Look) {
    if !kit.has(SKIN[0]) {
        for i in 0..2 {
            let params = || Lights::running(i == 1).params();
            let body = Material { vertex_colors: true, side: Side::Double, ..Material::standard() };
            kit.set(["sancheon", "sancheon tail"][i], body.with_program(Program("sancheon"), params()));
            let glass = Material { vertex_colors: true, transparent: true, depth_write: false, ..Material::standard() };
            kit.set(["sancheon glass", "sancheon glass tail"][i], glass.with_program(Program("sancheon-glass"), params()));
        }
    }
    if !kit.has(look.print) {
        let print = Material {
            map: Some(Arc::new(prints(look, false))),
            emissive: color(0xffffff),
            emissive_intensity: SIGN_GLOW,
            emissive_map: Some(Arc::new(prints(look, true))),
            transparent: true,
            depth_write: false,
            roughness: 0.4,
            polygon_offset: Some([-1., -2.]),
            ..Material::standard()
        };
        kit.set(if look.srt { "srt print" } else { "sancheon print" }, print);
    }
}
/// 차마다 다른 글자: 표시기, 좌석 범위, 휠체어 표시.
fn labels(kind: Kind, number: usize) -> Shapes {
    let (m, text) = (mesh(), mesh());
    let z = kind.door() - 1.275;
    for s in SIDES {
        let at = |z: f64, y: f64| [s * (width(y) + 0.007), y, z];
        label(&text, board(number), &at, s, z, 2.375, 0.51, 0.225);
        label(&text, seat_range(number), &at, s, z, 2.105, 0.36, 0.18);
        if number == 1 {
            label(&text, CHAIR, &at, s, z, 1.62, 0.38, 0.38);
        }
        label(&text, NOTES, &at, s, -kind.face() + 0.62, 1.19, 0.32, 0.16);
        // 표시기의 검은 테
        m.ring(COATED, rgb(0x17181a), &|z, y| [s * (width(y) + 0.006), y, z], z, 2.375, 0.56, 0.275, 0.012, 0.028);
    }
    Shapes::pack(m, mesh(), text)
}

// ---------------------------------------------------------------- 편성
fn attach(model: &mut Model, list: &mut Vec<usize>, shapes: &Shapes, node: usize, tail: bool, look: &Look) {
    let paint = SKIN[tail as usize];
    for (g, material) in [(&shapes.body, paint), (&shapes.glass, PANE_MAT[tail as usize]), (&shapes.text, look.print)] {
        if g.indices.is_empty() {
            continue;
        }
        let mut draw = Draw::new(Shape::Coach(g.clone()), material);
        (draw.node, draw.visible, draw.receive_shadow) = (node, false, true);
        draw.cast_shadow = material == paint;
        list.push(model.push(draw));
    }
}
fn still(p: V) -> Matrix4 {
    posed(v3(p[0], p[1], p[2]), Euler::new(0., 0., 0.))
}
const STEP_SLIDE: f64 = 0.30;
/// 값이 0일 때의 자리로 마디를 만들고 지금은 `amount`에 둔다.
fn hinge(model: &mut Model, car: &mut Car, parent: usize, part: Part, home: Matrix4, motion: Motion, amount: f64) -> usize {
    let mut joint = Joint { part, node: 0, home, motion };
    joint.node = model.node(parent, joint.at(amount));
    car.joints.push(joint);
    joint.node
}
pub(super) fn make(kit: &Surfaces) -> Detail {
    assemble(kit, &LOOK)
}
pub(super) fn make_with_controls(kit: &Surfaces) -> (Detail, Vec<super::Control>) {
    furnish(kit, &LOOK);
    with_controls(&LOOK)
}
pub(super) fn far(kit: &Surfaces) -> Model {
    distant(kit, &LOOK)
}
/// 먼 모형. 중간 단계와 같은 형상이라 단계가 바뀔 때 도장과 윤곽이 그대로다. 문짝은 닫혀 있고 차마다 그리기는 둘까지다.
pub(super) fn distant(kit: &Surfaces, look: &Look) -> Model {
    furnish(kit, look);
    let mut model = Model::default();
    for _ in 0..10 {
        model.node(0, Matrix4::new());
    }
    let kinds = [Kind::Middle, Kind::End];
    let (power, coach) = (power_lod(look, true), kinds.map(|k| coach_mid(k, look)));
    let fourth = (!look.srt).then(|| coach_lod(Kind::Middle, look, false));
    let doors = mesh();
    SIDES.iter().for_each(|s| far_leaf(&doors, *s, look));
    let doors = Shapes::pack(doors, mesh(), mesh());
    let mut list = vec![];
    for (i, plan) in CARS.iter().enumerate() {
        let node = if plan.turned { model.node(i + 1, posed(v3(0., 0., 0.), Euler::new(0., js::PI, 0.))) } else { i + 1 };
        if i == 0 || i == 9 {
            attach(&mut model, &mut list, &power, node, i == 9, look);
            continue;
        }
        let k = matches!(i, 1 | 8) as usize;
        let body = if i == 4 { fourth.as_ref().unwrap_or(&coach[k]) } else { &coach[k] };
        attach(&mut model, &mut list, body, node, false, look);
        let node = if k == 1 { model.node(node, still([0., 0., Kind::End.door() - Kind::Middle.door()])) } else { node };
        attach(&mut model, &mut list, &doors, node, false, look);
    }
    model.draws.iter_mut().for_each(|d| d.visible = true);
    model
}
pub(super) fn assemble(kit: &Surfaces, look: &Look) -> Detail {
    furnish(kit, look);
    consist(look)
}
pub(super) fn consist(look: &Look) -> Detail {
    with_controls(look).0
}
pub(super) fn with_controls(look: &Look) -> (Detail, Vec<super::Control>) {
    let mut model = Model::default();
    let mut controls = Vec::new();
    for _ in 0..10 {
        model.node(0, Matrix4::new());
    }
    let power = [power_near(look), power_mid(look)];
    let arms = arms(look);
    // 산천은 앞에서 보아 왼쪽에 하나, SRT는 가운데에서 좌우로 벌어진 둘이다.
    let wipers = if look.srt {
        vec![(1., 0.48, wiper(1., 2.79, true)), (-1., 0.48, wiper(-1., 2.79, true))]
    } else {
        vec![(1., shell::SWEEP, wiper(1., 2.81, false))]
    };
    let axles = [false, true].map(wheels);
    let trucks = [bogie(false, true), bogie(false, false), bogie(true, false)];
    let kinds = [Kind::Middle, Kind::End, Kind::First];
    let coach = kinds.map(|k| (coach_near(k, look), coach_mid(k, look)));
    // 4·5호 사이의 관절 대차는 5호에만 붙는다. 뒤집힌 4호에 같은 대차를 하나 더 두지 않는다.
    let fourth = (!look.srt).then(|| coach_lod(Kind::Middle, look, false));
    const GROUP_ROWS: [usize; 3] = [4, 2, 1];
    let groups = GROUP_ROWS.map(|n| chairs(&STANDARD, n, look, false));
    let accessible = chairs(&ACCESSIBLE, 1, look, false);
    let bays = bays();
    let premium = Seating::new(look, 3);
    let first = chairs(&FIRST, premium.rows(), look, true);
    let crowd = [(0, 37, true), (0, 52, false), (1, 11, true), (2, 23, premium.rows() % 2 == 0)].map(|(k, seed, even)| people(kinds[k], seed, even, look));
    let leaves = SIDES.map(|s| [true, false].map(|near| leaf(s, look, near)));
    let steps = SIDES.map(|s| step(s, look));
    let mut cars = vec![];
    for i in 0..10usize {
        let plan = CARS[i];
        let turned = plan.turned;
        let node = if turned { model.node(i + 1, posed(v3(0., 0., 0.), Euler::new(0., js::PI, 0.))) } else { i + 1 };
        let tail = i == 9;
        let mut car = Car { turned, ..Car::default() };
        // 대차와 바퀴
        let truck = |model: &mut Model, car: &mut Car, z: f64, form: usize| {
            let base = hinge(model, car, node, Part::Bogie, still([0., 0., z]), Motion::Turn([0., 1., 0.], 1.), 0.);
            attach(model, &mut car.near, &trucks[form], base, tail, look);
            for d in SIDES {
                let spin = if !look.srt && turned { 1. } else { -1. };
                let axle = hinge(model, car, base, Part::Wheels, still([0., R, d * 1.5]), Motion::Turn([1., 0., 0.], spin), 0.);
                attach(model, &mut car.near, &axles[(form == 0) as usize], axle, tail, look);
            }
        };
        if i == 0 || i == 9 {
            attach(&mut model, &mut car.near, &power[0], node, tail, look);
            attach(&mut model, &mut car.middle, &power[1], node, tail, look);
            if !look.srt {
                desk::install(&mut model, &mut car, i, node, look, &mut controls);
            }
            if !tail {
                attach(&mut model, &mut car.driver, &driver(look), node, tail, look);
            }
            TRUCKS.iter().for_each(|z| truck(&mut model, &mut car, *z, 0));
            // 집전장치: 접으면 팔이 눕는다. 지금은 편 자리에 둔다.
            let rise = (KNEE / LOW_ARM).asin();
            let climb = ((HEAD - HINGE - KNEE) / HIGH_ARM).asin();
            let mut joint = |parent, p, angle| {
                let (home, motion) = shell::joint(look, p, angle);
                hinge(&mut model, &mut car, parent, Part::Pantograph, home, motion, 1.)
            };
            let low = joint(node, [0., HINGE, PANTO - 0.42], -rise);
            let high = joint(low, [0., 0., LOW_ARM], rise + climb);
            let head = joint(high, [0., 0., -HIGH_ARM], -climb);
            for (shape, at) in arms.iter().zip([low, high, head]) {
                attach(&mut model, &mut car.near, shape, at, tail, look);
                if !look.srt {
                    attach(&mut model, &mut car.middle, shape, at, tail, look);
                }
            }
            for (s, turn, (root, normal, blade)) in &wipers {
                let (home, motion) = (still(*root), Motion::Turn(*normal, -s * turn));
                let sweep = hinge(&mut model, &mut car, node, Part::Wiper, home, motion, 0.);
                attach(&mut model, &mut car.near, blade, sweep, tail, look);
                if !look.srt {
                    controls.push((i, "wiper_left", sweep, home, motion));
                    attach(&mut model, &mut car.middle, blade, sweep, tail, look);
                }
            }
        } else {
            let k = match i {
                1 | 8 => 1,
                3 => 2,
                _ => 0,
            };
            let (kind, (near, mid)) = (kinds[k], &coach[k]);
            attach(&mut model, &mut car.near, near, node, tail, look);
            let middle = if i == 4 { fourth.as_ref().unwrap_or(mid) } else { mid };
            attach(&mut model, &mut car.middle, middle, node, tail, look);
            attach(&mut model, &mut car.near, &labels(kind, i), node, tail, look);
            let [z0, z1] = kind.saloon();
            let place = posed(v3(0., 0., (z0 + z1) / 2.), Euler::new(0., if turned { js::PI } else { 0. }, 0.));
            let place = model.node(node, place);
            let layout = Seating::new(look, i);
            let mut put = |shape: &Shapes, row| {
                let at = model.node(place, still([0., 0., layout.center(row)]));
                attach(&mut model, &mut car.near, shape, at, tail, look);
            };
            if layout.first {
                put(&first, 0);
            } else {
                let mut start = 0;
                for (n, group) in GROUP_ROWS.into_iter().zip(&groups) {
                    while start + n <= layout.standard_rows {
                        put(group, start);
                        start += n;
                    }
                }
                if layout.accessible {
                    put(&accessible, start);
                    put(&bays, start + 1);
                }
            }
            let riders = if layout.accessible {
                2
            } else if layout.first {
                3
            } else {
                layout.rows() % 2
            };
            attach(&mut model, &mut car.near, &crowd[riders], place, tail, look);
            if look.srt && i == 6 {
                attach(&mut model, &mut car.near, &vending_machine(kind), node, tail, look);
            }
            // 관절 대차는 제 좌표의 앞쪽 것을 갖는다. 문끼리 마주 보는 4, 5호차 사이는 5호차가 갖는다.
            if i != 4 {
                truck(&mut model, &mut car, -kind.face(), 2);
            }
            if kind == Kind::End {
                truck(&mut model, &mut car, 7.93, 1);
            }
            let home = still([0., 0., kind.door() - Kind::Middle.door()]);
            car.leaves = Some([0, 1].map(|side| {
                let hinge = model.node(node, home);
                attach(&mut model, &mut car.near, &leaves[side][0], hinge, tail, look);
                attach(&mut model, &mut car.middle, &leaves[side][1], hinge, tail, look);
                // 발판은 문이 닫히면 문턱 밑으로 들어간다.
                let s = SIDES[side];
                let plate = self::hinge(&mut model, &mut car, node, Part::Door(side), still([-s * STEP_SLIDE, 0., kind.door()]), Motion::Slide([s * STEP_SLIDE, 0., 0.]), 0.);
                attach(&mut model, &mut car.near, &steps[side], plate, tail, look);
                (hinge, home)
            }));
            car.slide = Some(1.20);
        }
        cars.push(car);
    }
    (Detail { model, cars }, controls)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use std::collections::HashMap;

    pub fn verify_seating(look: &Look, capacity: u32, rows: [usize; 8]) {
        assert!((CARS.iter().map(CarPlan::length).sum::<f64>() - 201.).abs() < 1e-6);
        let mut sold = 0;
        let mut seated = 0;
        for (n, expected) in rows.into_iter().enumerate() {
            let i = n + 1;
            let kind = match i {
                1 | 8 => Kind::End,
                3 => Kind::First,
                _ => Kind::Middle,
            };
            let layout = Seating::new(look, i);
            assert_eq!(layout.rows(), expected);
            let fixed = layout.standard_rows * if layout.first { FIRST.len() } else { STANDARD.len() } + if layout.accessible { ACCESSIBLE.len() } else { 0 };
            let spaces = if layout.accessible { 2 } else { 0 };
            assert_eq!(fixed + spaces, look.capacity[n]);
            seated += fixed;
            sold += fixed + spaces;

            let [a, b] = kind.saloon();
            let walk = ROOMS[i].floors[6];
            assert_eq!(walk.z, [a, b]);
            assert_eq!(walk.x, aisle(layout.first));
            assert!(kind.door() + (LEAF[1] - LEAF[0]) * 0.5 < a);
            for row in 0..layout.rows() {
                let z = (a + b) / 2. + if CARS[i].turned { -layout.center(row) } else { layout.center(row) };
                // 좌석 한쪽 최대 0.52 m, 칸막이 붙박이 안내기 등 0.09 m.
                assert!(a + 0.61 < z && z < b - 0.61, "{i} {row} {z}");
            }
        }
        assert_eq!(sold, capacity as usize);
        assert_eq!(seated + 2, sold);
        assert_eq!(aisle(false), [-0.225, 0.225]);
        assert_eq!(aisle(true), [0.07, 0.59]);
        // 의자와 고정구의 실제 표면이 통로를 침범하지 않는지 검사한다.
        for (xs, first) in [(&STANDARD[..], false), (&ACCESSIBLE[..], false), (&FIRST[..], true)] {
            let [left, right] = aisle(first);
            let shape = chairs(xs, 1, look, first);
            for v in &shape.body.vertices {
                let [x, _, z] = v.position;
                let x = if first { -f64::from(x) } else { f64::from(x) };
                assert!(x.abs() < WALL && (x <= left + 1e-5 || x >= right - 1e-5), "{x}");
                assert!(z.abs() < 0.52);
            }
        }
        assert!(bays().body.vertices.iter().all(|v| v.position[0].abs() > 0.38 && f64::from(v.position[1]) < FLOOR + 0.011 && v.position[2].abs() < 0.45));
        if look.srt {
            let [a, b] = ROOMS[6].floors[0].z;
            for v in &vending_machine(Kind::Middle).body.vertices {
                let [x, _, z] = v.position;
                assert!(x > 0.38 && f64::from(z) > a && f64::from(z) < b);
            }
        }
    }
    #[test]
    fn sancheon_has_eight_coaches_and_two_wheelchair_bays() {
        verify_seating(&LOOK, SPEC.seats.value, [12, 13, 10, 11, 12, 12, 13, 15]);
    }
    #[test]
    fn cab_screens_and_windscreen_fit_the_nose() {
        let mut edge = -1.;
        for (i, screen) in CAB.screens.iter().enumerate() {
            let [a, b, _, d] = screen.corners;
            assert!(a[0] > edge);
            edge = b[0];
            assert_eq!(b[0] - a[0] > a[1] - d[1], i == 0 || i == 3);
            for [x, y, z] in screen.corners {
                assert!(y < CAB.eyes[0][1] && x.abs() + 0.045 < width_at(z - TIP, y));
            }
        }
        let lip = windscreen_loop(-0.007, 0.004);
        let inner = windscreen_loop(-0.007, -0.059);
        assert!(lip.len() >= 80 && lip.len() == inner.len());
        assert_eq!(lip.len(), windscreen_loop(0.028, -0.002).len());
        for (a, b) in lip.iter().zip(inner) {
            let delta = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
            assert!((js::hypot(&delta) - 0.063).abs() < 1e-6);
        }
    }

    /// 삼각형 수, 크기, 놓이는 자리.
    pub fn fits(look: &Look) {
        let set = consist(look);
        assert_eq!(set.cars.len(), 10);
        let mut bytes = HashMap::new();
        for (i, car) in set.cars.iter().enumerate() {
            assert_eq!(set.model.nodes[i + 1].parent, Some(0));
            assert!(car.near.iter().all(|d| !car.middle.contains(d)));
            for (list, limit) in [(&car.near, 170_000), (&car.middle, 9_000)] {
                let mut count = 0;
                for d in list {
                    let draw = &set.model.draws[*d];
                    assert!(!draw.visible);
                    let Shape::Coach(g) = &draw.shape else { panic!() };
                    count += g.indices.len() / 3;
                    bytes.insert(Arc::as_ptr(g), g.vertices.len() * 40 + g.indices.len() * 4);
                    assert!(g.vertices.iter().all(|v| v.position.iter().all(|c| c.is_finite())), "{i}");
                    let b = draw.shape.bounding_box();
                    assert!(b.max.x < 1.68 && b.min.x > -1.68 && b.max.y < 4.75, "{i} {b:?}");
                }
                println!("{i}: {count}");
                assert!(count < limit, "{i}: {count}");
            }
        }
        let total: usize = bytes.values().sum();
        println!("모양 {}개, {:.1} MB", bytes.len(), total as f64 / 1e6);
        assert!(total < 40_000_000, "{total}");
    }
    #[test]
    fn distant_train_keeps_the_same_places() {
        verify_distant_train(&LOOK);
    }
    pub fn verify_distant_train(look: &Look) {
        let far = distant(&Surfaces::default(), look);
        let near = consist(look);
        let count: usize = far.draws.iter().map(|d| if let Shape::Coach(g) = &d.shape { g.indices.len() / 3 } else { 0 }).sum();
        println!("먼 모형: 그리기 {}, 삼각형 {count}", far.draws.len());
        assert!(far.draws.len() <= 18 && count < 60_000 && far.draws.iter().all(|d| d.visible));
        for (i, car) in near.cars.iter().enumerate() {
            let body = far.draws.iter().find(|d| d.node == i + 1 || far.nodes[d.node].parent == Some(i + 1)).unwrap();
            let middle = &near.model.draws[car.middle[0]];
            assert_eq!(far.world(body.node).elements, near.model.world(middle.node).elements, "{i}");
        }
    }
    #[test]
    fn sancheon_fits() {
        fits(&LOOK);
    }
    #[test]
    fn nose_follows_the_photographs() {
        // 옆 사진에서 읽은 가운데 윗선과 치마의 끝
        for (d, y) in [(0.30, 1.30), (1.08, 2.10), (2.2, 2.78), (3.78, 3.58)] {
            assert!((curve(&TOP, d) - y).abs() < 0.03, "{d}");
        }
        // 앞에서 본 깊이는 겉을 다시 가리킨다.
        for (x, y) in [(0.3, 1.5), (0.7, 1.8), (0.6, 3.0)] {
            let d = depth(x, y);
            assert!((width_at(d, y) - x).abs() < 1e-3, "{x} {y} {d}");
        }
    }
    #[test]
    fn lamps_switch_one_by_one() {
        let set = consist(&LOOK);
        let glows = |car: usize, part: u8| {
            set.cars[car].near.iter().any(|d| {
                let Shape::Coach(g) = &set.model.draws[*d].shape else { panic!() };
                g.vertices.iter().any(|v| v.finish[3] == part && v.finish[2] > 0)
            })
        };
        // 동력차에는 전조등, 후미등, 운전실, 운전대가, 객차에는 표지등, 안내 화면, 객실이 있다.
        assert!([2, 3, 5, 7].iter().all(|p| glows(0, *p)) && !glows(0, 1));
        assert!([1, 4, 6].iter().all(|p| glows(2, *p)) && !glows(2, 5));
        let kit = Surfaces::default();
        furnish(&kit, &LOOK);
        let values = |key: Mat| kit.material(key).params.clone();
        let before = values(SKIN[1]);
        for k in 0..7 {
            let mut on = [true; 7];
            on[k] = false;
            let [head, tail, marker, sign, saloon, cab, desk] = on;
            switch(&kit, false, Lights { head, tail, marker, sign, saloon, cab, desk });
            let got: Vec<f64> = values(SKIN[0]).iter().flat_map(|(_, v)| if let Param::Numbers(v) = v { v.clone() } else { panic!() }).collect();
            assert_eq!(got, on.map(|b| b as u8 as f64));
            assert_eq!(kit.material(LOOK.print).emissive_intensity > 0., sign);
        }
        assert_eq!(values(SKIN[1]), before);
    }
    #[test]
    fn pantograph_reaches_the_wire() {
        let set = consist(&LOOK);
        let car = &set.cars[0];
        let mut at = Matrix4::new();
        for joint in car.joints.iter().filter(|j| j.part == Part::Pantograph) {
            at = *Matrix4::new().multiply_matrices(at, joint.at(1.));
        }
        assert!((at.elements[13] - HEAD).abs() < 1e-6, "{}", at.elements[13]);
        assert!((at.elements[5] - 1.).abs() < 1e-6, "습판이 기울었다");
    }
}
