//! 368000호대 ITX-청춘. 1호차(용산)에서 8호차(춘천) 순서. 각 차의 앞은 -Z.
//! CODIL OTKCRK150165 그림 2.1.5~6의 편성, 복층차 대차 간격과 평면 치수를 적용.
//! 도면에 치수가 없는 창틀, 운전실, 축거와 계단 단수는 사진과 투영 비율로 추정했다.
use super::finishes::{Stock as Decor, Surface as Skin};
use super::parts::*;
use super::rig::{self, CarPlan, Floor, Joint, Motion, Part, Room, Screen, Signal, guess, source};
use super::{BODY, Car, Detail, Draw, Euler, Mat, Material, Matrix4, Model, Shape, Shapes, Side, Surfaces, mat, posed, v3};
use crate::js;
use crate::operators::{Operator, Slot, paint};
use crate::train::geometry::{CoachMesh, Finish, SIDES, V, flat_at, mix, side_at, top_at};
use crate::train::util::rgb;

mod desk;
pub(super) mod guide;
mod saloon;
mod shell;

const HALF: f64 = 1.56;
const ENTRY: f64 = 1.15;
const LOW: f64 = 0.29;
const HIGH: f64 = 2.32;
const ROOF: f64 = 3.75;
const DOME: f64 = 4.41;
const JOINT: f64 = -7.70;
const AXLE: f64 = 2.52;
const RADIUS: f64 = 0.43;
const DOUBLE_END: f64 = 3.81;
const LANDING: f64 = 5.23;
const STEPS: usize = 7;
const STAIR_CORE: f64 = 4.182;
const STAIR_RAIL: f64 = 5.196;
const STEP_INSIDE: f64 = 0.45;
const DOUBLE_PORTAL: f64 = 0.458;
const LINTEL: f64 = 0.021;
const DOOR: f64 = 0.96;
const CAB_PLATFORM: f64 = -1.389;
const DOOR_TOP: f64 = 3.18;
const REPORT: &str = "국토교통부 CODIL OTKCRK150165 p.111 그림 2.1.5~6";
const KORAIL: &str = "한국철도공사 차량 소개 ITX-청춘 (key=1510)";
const ELECTRIC: &str = "CODIL OTKCRK180652 p.83 ITX-청춘 제원";

// 연결기 중심까지의 반 길이. 선두차 21,005 mm는 편성 공칭 162 m에 맞춰 반올림.
// 복층차 3,100 + 13,800 + 3,100 mm. 다른 차의 중심 핀은 배치도 비례 추정.
const fn plan(name: &'static str, half: f64, pivots: [f64; 2], driven: u8, turned: bool) -> CarPlan {
    CarPlan { name, faces: [-half, half], bogies: pivots, shared: [false; 2], driven, floor: ENTRY, turned }
}
const CARS: [CarPlan; 8] = [
    plan("Tc1", 10.5, [-6.55, 7.40], 0, false),
    plan("M'1", 10., [-6.9, 6.9], 4, false),
    plan("M1", 10., [-6.9, 6.9], 4, false),
    plan("T1", 10., [-6.9, 6.9], 0, false),
    plan("T2", 10., [-6.9, 6.9], 0, true),
    plan("M2", 10., [-6.9, 6.9], 4, true),
    plan("M'2", 10., [-6.9, 6.9], 4, true),
    plan("Tc2", 10.5, [-6.55, 7.40], 0, true),
];
const SPEC: rig::Spec = rig::Spec {
    name: "ITX-청춘 368000호대",
    cars: &CARS,
    width: source(3.12, KORAIL),
    height: source(4.50, ELECTRIC),
    axle_base: guess(AXLE, "복층차 측면도에서 13.8 m 대차 중심간 거리와 차축 간격 비율"),
    wheel: guess(RADIUS * 2., "레일면과 출입문 바닥 높이 및 대차 사진 비율"),
    weight: source(360., KORAIL),
    // 차량 소개의 정원 402명 대신 배치도에 나온 일반·교통약자 고정 좌석을 센다.
    seats: source(342, "ITX-청춘 좌석배치도 2025.12 korailtalk.co.kr/309/ (휠체어 공간과 보조석 제외)"),
    top_speed: source(180., ELECTRIC),
    power: source(4000., "한국철도공사 5,364 hp를 kW로 환산, 반올림"),
    traction: guess(
        &[[0., 200.], [60., 200.], [70., 194.], [80., 171.], [100., 137.], [120., 113.], [150., 91.], [180., 75.]],
        "게임용 360 t × 2 km/h/s, 이후 4 MW 등출력 한계 안에서 손실 가정",
    ),
    braking: guess(&[[0., 0.65], [8., 0.80], [45., 0.83], [130., 0.83], [180., 0.78]], "게임용 상용 3 km/h/s 전후, 저속·고속 보정"),
    start_acceleration: guess(2. / 3.6, "368000호대 공개 2차 자료의 2 km/h/s 가정"),
    emergency_deceleration: guess(4. / 3.6, "게임용 4 km/h/s 가정, 실차 제동시험 곡선 미확인"),
    electric_brake: guess("회생제동과 전기지령식 공기제동 병용", "368000호대 공개 2차 자료"),
    supply: source("교류 25 kV 60 Hz", ELECTRIC),
    signals: guess(&[Signal::Ats, Signal::Atp], "경원·경춘선 대응. 차상 장치 세부 형식 미확인"),
    pantographs: source(2, REPORT),
};

const fn screen(name: &'static str, x: f64, width: f64) -> Screen {
    let w = width / 2.;
    Screen { name, corners: [[x - w, 2.305, -8.875], [x + w, 2.305, -8.875], [x + w, 2.065, -8.788], [x - w, 2.065, -8.788]] }
}
const CAB: rig::Cab = rig::Cab {
    eyes: [[-0.56, 2.57, -8.02], [0., 2.57, -8.02]],
    floor: ENTRY,
    screens: &[screen("차내 신호", -1.015, 0.302), screen("속도·제동", -0.56, 0.405), screen("열차 정보", -0.085, 0.385)],
    proof: rig::Proof::Guess("전면·측창에서 보이는 운전대 높이와 좌측 운전석. 계기 배열·눈 위치는 추정"),
};
const fn tile(x: [f64; 2], z: [f64; 2], y: f64) -> Floor {
    Floor { x, z, y: [y, y] }
}
const fn aisle(lo: f64, hi: f64) -> Floor {
    tile([-0.33, 0.33], [lo, hi], ENTRY)
}
const fn platform(z: f64) -> Floor {
    tile([-1.48, 1.48], [z - 0.46, z + 0.46], ENTRY)
}
const fn plain(cab: bool) -> [Floor; 3] {
    if cab { [aisle(-5.80, 10.5), platform(CAB_PLATFORM), platform(7.6)] } else { [aisle(-10., 10.), platform(-7.1), platform(7.1)] }
}
const fn terrace(end: f64, side: f64, start: f64, stop: f64, y: f64) -> Floor {
    let inside = if stop <= STAIR_CORE { 0.08 } else { STEP_INSIDE };
    let x = if side > 0. { [inside, 1.27] } else { [-1.27, -inside] };
    tile(x, if end > 0. { [start, stop] } else { [-stop, -start] }, y)
}
const fn deck() -> [Floor; 8 + 4 * STEPS] {
    let mut f = [aisle(-10., 10.); 8 + 4 * STEPS];
    f[0] = tile([-0.33, 0.33], [-DOUBLE_END, DOUBLE_END], LOW);
    f[1] = tile([-0.33, 0.33], [-DOUBLE_END, DOUBLE_END], HIGH);
    f[2] = aisle(-10., -LANDING);
    f[3] = aisle(LANDING, 10.);
    f[4] = platform(-7.1);
    f[5] = platform(7.1);
    f[6] = tile([-1.27, 1.27], [-5.96, -LANDING], ENTRY);
    f[7] = tile([-1.27, 1.27], [LANDING, 5.96], ENTRY);
    let mut flight = 0;
    while flight < 4 {
        let end = if flight < 2 { -1. } else { 1. };
        let up = flight % 2 == 1;
        let y = if up { HIGH } else { LOW };
        let dx = (LANDING - DOUBLE_END) / STEPS as f64;
        let mut i = 0;
        while i < STEPS {
            let z = DOUBLE_END + i as f64 * dx;
            let h = y + (ENTRY - y) * i as f64 / STEPS as f64;
            f[8 + flight * STEPS + i] = terrace(end, if up { -end } else { end }, z, z + dx, h);
            i += 1;
        }
        flight += 1;
    }
    f
}
const DECK: [Floor; 8 + 4 * STEPS] = deck();
const ROOMS: [Room; 8] = [
    Room { car: 0, floors: &plain(true) },
    Room { car: 1, floors: &plain(false) },
    Room { car: 2, floors: &plain(false) },
    Room { car: 3, floors: &DECK },
    Room { car: 4, floors: &DECK },
    Room { car: 5, floors: &plain(false) },
    Room { car: 6, floors: &plain(false) },
    Room { car: 7, floors: &plain(true) },
];
pub const RIG: rig::Rig = rig::Rig { spec: &SPEC, cab: Some(&CAB), rooms: &ROOMS };

#[derive(Clone, Copy)]
struct Coach(usize);
impl Coach {
    fn plan(self) -> CarPlan {
        CARS[self.0 - 1]
    }
    fn cab(self) -> bool {
        matches!(self.0, 1 | 8)
    }
    fn power(self) -> bool {
        matches!(self.0, 2 | 7)
    }
    fn double(self) -> bool {
        matches!(self.0, 4 | 5)
    }
    fn start(self) -> f64 {
        if self.cab() { JOINT } else { -9.75 }
    }
    fn end(self) -> f64 {
        self.plan().faces[1] - 0.25
    }
    fn doors(self) -> [f64; 2] {
        if self.cab() { [CAB_PLATFORM, 7.6] } else { [-7.1, 7.1] }
    }

    // 3호차 1A는 전동 휠체어 고정 공간. 1D, 2A·D, 3A에는 창 쪽 좌석만 있다.
    fn places(self, row: usize, s: f64) -> usize {
        match (self.0, row, s > 0.) {
            (3, 0, true) => 0,
            (3, 0 | 1, _) | (3, 2, true) => 1,
            _ => 2,
        }
    }
    fn folding(self, end: f64) -> bool {
        !self.cab() && (end > 0. || !matches!(self.0, 3 | 6))
    }
    // 좌석표의 1호차 1~3열, 8호차 8~10열은 운전실과 첫 승강대 사이 별실이다.
    // 방마다 같은 기준에서 창문과 좌석을 나눈다. 칸막이·승강대 위치는 사진 비례 추정.
    fn bays(self) -> &'static [Bay] {
        const CAB_BAYS: &[Bay] = &[Bay::new(-5.912, -2.394, -5.161, 3), Bay::new(-0.412, 6.686, 0.253, 7)];
        const MOTOR: &[Bay] = &[Bay::new(-5.94, 5.94, -5.24, 12)];
        const ACCESSIBLE: &[Bay] = &[Bay::new(-3.08, 5.94, -2.4, 9)];
        const NURSING: &[Bay] = &[Bay::new(-4.05, 5.94, -3.35, 10)];
        const DOUBLE: &[Bay] = &[Bay::new(-DOUBLE_END, DOUBLE_END, -2.38, 6)];
        match self.0 {
            1 | 8 => CAB_BAYS,
            2 | 7 => MOTOR,
            3 => ACCESSIBLE,
            6 => NURSING,
            _ => DOUBLE,
        }
    }
}
#[derive(Clone, Copy)]
struct Bay {
    ends: [f64; 2],
    first: f64,
    rows: usize,
}
impl Bay {
    const fn new(start: f64, stop: f64, first: f64, rows: usize) -> Self {
        Self { ends: [start, stop], first, rows }
    }
}
const PITCH: f64 = 0.952;
const SILVER: f64 = rgb(0xc4c8c8);
const PEARL: f64 = rgb(0xe1e3e0);
// 일반 도색의 윗띠는 복층차의 가운데 무늬보다 밝다.
const LIME: f64 = rgb(0x62b95f);
const FOREST: f64 = rgb(0x177451);
const SIGN_SLICES: usize = 12;
const YELLOW: f64 = rgb(0xf0cd39);
const NAVY: f64 = rgb(0x285693);
const MASK: f64 = rgb(0x252830);
const EDGE: f64 = rgb(0x111417);
const TINT: f64 = rgb(0x385163);
const STEEL_GREY: f64 = rgb(0x777c80);
const DIRT: f64 = rgb(0x534c45);
const RUST: f64 = rgb(0x8b6048);
const PAINT: Finish = finish(0.28, 0.24, 0., 0.);
const GLASS: Finish = finish(0.12, 0.1, 0., 0.);
/// 간단한 모형의 객실 창. 유리는 `GLASS`와 같고 객실의 불빛이 낮에도 비친다(express-body.glsl의 34번).
/// 밝기 칸은 켜졌는지만 알린다. 4를 넘기면 차체와 따로 그려져 그리는 횟수가 는다.
const LIT_GLASS: Finish = far_pane(0.9, 0.03, 2. / 32., 34.);
/// 한 줄 좌석의 좁은 창과 승강문의 창. 좁은 창은 창틀과 좌석이 많이 가려 더 어둡다.
const SMALL_GLASS: Finish = far_pane(0.5, 0.06, 2. / 32., 34.);
const DOOR_GLASS: Finish = far_pane(0.5, 0.12, 2. / 32., 34.);
const WINDOW: Mat = mat("368 glass");
const WINDSCREEN: Mat = mat("368 windscreen");
const INSIDE_GLASS: Mat = mat("368 inner glass");
const PRINT: Mat = mat("368 print");
fn mesh() -> CoachMesh {
    CoachMesh::new(false, false, false)
}

#[derive(Clone, Copy, PartialEq)]
enum View {
    Near,
    Mid,
    Far,
}
// 점등 상태를 형상 생성 때 고른다. 진행 방향에 따른 전조·후미 전환은 공용 재질이 맡는다.
#[derive(Clone, Copy)]
pub(super) struct Lights {
    pub front: bool,
    pub tail: bool,
    pub markers: bool,
    pub saloon: bool,
    pub cab: bool,
    pub information: bool,
}
pub(super) const RUNNING: Lights = Lights { front: true, tail: true, markers: true, saloon: true, cab: true, information: true };
const MARKER: Finish = finish(0.19, 0.03, 1.67, 4.);
fn unlit(f: Finish) -> Finish {
    finish(f.v[0], f.v[1], 0., 0.)
}
fn dark_room(f: Finish) -> Finish {
    if f.v[3] == 34. {
        GLASS
    } else if f.v[3] == 1. || f.v[3] == saloon::VELOUR {
        unlit(f)
    } else {
        f
    }
}
fn dark_signs(f: Finish) -> Finish {
    if f == INFORMATION { unlit(f) } else { f }
}
fn dark_both(f: Finish) -> Finish {
    dark_signs(dark_room(f))
}
struct Shell {
    lights: Lights,
    body: CoachMesh,
    glass: CoachMesh,
    text: CoachMesh,
    view: View,
}
impl Shell {
    fn new(view: View, lights: Lights) -> Self {
        let mut body = mesh();
        // 붙이는 글자 마크의 면을 줄인다.
        body.distant = view == View::Far;
        body.surface.set(match (lights.saloon, lights.information) {
            (false, false) => Some(dark_both),
            (false, true) => Some(dark_room),
            (true, false) => Some(dark_signs),
            (true, true) => None,
        });
        Self { lights, body, glass: mesh(), text: mesh(), view }
    }
    fn display(&self, lit: [f64; 4]) -> [f64; 4] {
        // 꺼지면 같은 사각형에서 아틀라스의 빈 곳을 읽고 아래의 검은 렌즈를 남긴다.
        if self.lights.information { lit } else { uv(470., 470., 4., 4.) }
    }
    fn near(&self) -> bool {
        self.view == View::Near
    }
    fn pack(self) -> Shapes {
        Shapes::pack(self.body, self.glass, self.text)
    }
}

// 단면마다 코끝 위치와 반폭을 바꾼다. 전면 유리, 가면, 색띠와 등도 같은 좌표계를 쓴다.
const NOSE: &[[f64; 3]] = &[
    [0.255, 1.25, -10.04],
    [0.38, 1.35, -10.11],
    [0.82, 1.505, -10.157],
    [1.14, HALF, -10.155],
    [1.33, HALF, -10.11],
    [1.63, HALF, -10.026],
    [2.02, HALF, -9.861],
    [2.4, HALF, -9.642],
    [2.9, HALF, -9.318],
    [3.21, HALF, -9.064],
    [3.48, HALF, -8.76],
    [3.60, 1.518, -8.53],
    [3.69, 1.381, -8.29],
    [3.735, 1.175, -8.047],
    [ROOF, 0.86, JOINT - 0.001],
];
fn nose(u: f64, y: f64, r: f64) -> V {
    let k = NOSE.partition_point(|p| p[0] < y).clamp(1, NOSE.len() - 1);
    let [a, w, z] = NOSE[k - 1];
    let [b, v, q] = NOSE[k];
    let f = ((y - a) / (b - a)).clamp(0., 1.);
    let t = u * js::PI * 0.5;
    let (s, c) = t.sin_cos();
    let tip = mix(z, q, f);
    // 모서리를 지나면서만 옆으로 빨리 돌아간다.
    [(mix(w, v, f) + r) * s * (1. + 0.062 * c * c), y, mix(JOINT, tip - r, c.max(0.).powf(0.64))]
}
/// 옆벽에서 코 쪽으로 이어지는 겉면. 코에서는 앞뒤 위치를 돌아간 각도로 바꾼다.
fn flank(s: f64, z: f64, y: f64, r: f64) -> V {
    if z >= JOINT {
        return [s * (HALF + r), y, z];
    }
    let tip = nose(0., y, r)[2];
    let c = ((z - JOINT) / (tip - JOINT)).clamp(0., 1.).powf(1. / 0.64);
    nose(s * c.acos() / (js::PI * 0.5), y, r)
}
fn windshield(y: f64) -> f64 {
    let corner = ((y - 2.555).abs() - 0.326).max(0.) / 0.124;
    0.349 + 0.048 * (1. - corner * corner).max(0.).sqrt() + 0.012 * (y - 2.1)
}
const NEAR_COLUMNS: usize = 22;
fn windscreen_panel(m: &CoachMesh, s: f64, n: usize) {
    let panel = WINDSHIELD_Y.map(|y| (0..=n).map(|i| nose(s * mix(0., windshield(y), i as f64 / n as f64), y, -0.018)).collect::<Vec<_>>());
    skin(m, GLASS, TINT, &panel, |p| [0., p[1], JOINT]);
}
fn windscreen() -> Shapes {
    let glass = mesh();
    for s in SIDES {
        windscreen_panel(&glass, s, NEAR_COLUMNS);
    }
    Shapes::pack(mesh(), glass, mesh())
}

// 전면 유리 쪽의 연녹색이 지붕 쪽으로 돌아간다. 세로등에서 좁게 시작한 노란 선은
// 양쪽 녹색 사이를 벗어나지 않는다. 앞면에서 옆면으로 꺾이는 위치와 폭은 사진 비례 추정.
const BAND_PAINT: [f64; 3] = [LIME, YELLOW, FOREST];
const BAND_Y: [f64; 4] = [3.48, 3.349, 3.289, 3.195];
// 유리에서 바깥으로 향하는 네 경계 u, 아래쪽(외판)과 위쪽(지붕)의 y.
const SHOULDER: [[f64; 6]; 14] = [
    [0.393, 0.395, 0.397, 0.609, 2.018, 2.018],
    [0.438, 0.467, 0.477, 0.644, 2.24, 2.24],
    [0.509, 0.567, 0.587, 0.701, 2.58, 2.58],
    [0.554, 0.617, 0.643, 0.729, 2.746, 2.75],
    [0.600, 0.663, 0.692, 0.758, 2.888, 2.90],
    [0.649, 0.699, 0.725, 0.787, 2.995, 3.035],
    [0.702, 0.741, 0.765, 0.817, 3.075, 3.159],
    [0.756, 0.786, 0.805, 0.849, 3.124, 3.258],
    [0.812, 0.834, 0.849, 0.883, 3.158, 3.340],
    [0.865, 0.879, 0.890, 0.914, 3.179, 3.402],
    [0.913, 0.921, 0.929, 0.942, 3.190, 3.446],
    [0.953, 0.957, 0.961, 0.968, 3.194, 3.472],
    [0.978, 0.979, 0.980, 0.981, 3.195, 3.479],
    [1., 1., 1., 1., 3.195, 3.48],
];
fn shoulder_at(r: [f64; 6], j: usize, t: f64) -> [f64; 2] {
    let height = mix(BAND_Y[j], BAND_Y[j + 1], t);
    let across = (BAND_Y[0] - height) / (BAND_Y[0] - BAND_Y[3]);
    [mix(r[j], r[j + 1], t), mix(r[5], r[4], across)]
}
fn front(sh: &Shell, car: Coach) {
    let m = &sh.body;
    let n = match sh.view {
        View::Near => NEAR_COLUMNS,
        View::Mid => 10,
        View::Far => 5,
    };
    let axis = |p: V| [0., p[1], JOINT];
    let row = |s: f64, a: f64, b: f64, y: f64, r: f64| (0..=n).map(|i| nose(s * mix(a, b, i as f64 / n as f64), y, r)).collect::<Vec<_>>();
    for s in SIDES {
        let cut = |y: f64| if y < 0.45 { 0.12 + 0.139 * (y - 0.255) / 0.195 } else { 0.259 };
        let heights = [0.255, 0.325, 0.38, 0.45, 0.82, 1.14, 1.18];
        let skirt = heights.map(|y| row(s, cut(y), 1., y, 0.));
        skin(m, PAINT, SILVER, &skirt, axis);
        // 연결기 아래 U자형으로 파인 앞치마. 속을 검게 하고 가장자리를 안으로 접는다.
        let mouth = heights.map(|y| {
            let a = nose(s * cut(y), y, 0.);
            vec![a, [a[0], y, -9.45]]
        });
        skin(m, IRON, STEEL_GREY, &mouth, axis);
        for p in skirt[0].windows(2) {
            m.tri(IRON, DIRT, p[0], p[1], [0., 0.255, JOINT]);
        }
        // 은백색 중앙 패널은 등 사이에서 끝나고 옆은 객실 외판과 같은 은색이다.
        for (a, b, c) in [(0., 0.466, PEARL), (0.466, 1., SILVER)] {
            let lower = [1.18, 1.33, 1.63, 1.84, 1.965].map(|y| row(s, a, b, y, 0.));
            skin(m, PAINT, c, &lower, axis);
        }
        // 승무원문 아래의 청색 띠가 앞치마의 절곡부로 가늘게 휘어 내려간다.
        let sweep = [
            [0.810, 0.875, 0.878],
            [0.836, 0.974, 1.031],
            [0.863, 1.051, 1.131],
            [0.895, 1.114, 1.207],
            [0.928, 1.159, 1.256],
            [0.967, 1.188, 1.285],
            [1., 1.196, 1.293],
        ]
        .map(|[u, lo, hi]| {
            let relief = if u > 0.966 { mix(0.009, 0.002, (u - 0.967) / 0.033) } else { 0.009 };
            vec![nose(s * u, lo, relief), nose(s * u, hi, relief)]
        });
        skin(m, PAINT, NAVY, &sweep, axis);
        let dark = [1.965, 2.02, 2.105].map(|y| row(s, 0., 1., y, 0.));
        skin(m, PAINT, MASK, &dark, axis);
        let wy = WINDSHIELD_Y;
        let side = wy.map(|y| row(s, windshield(y), 1., y, 0.));
        skin(m, PAINT, MASK, &side, axis);
        // 근거리 주시창은 양 끝 운전실이 하나의 버퍼를 공유한다.
        if !sh.near() {
            windscreen_panel(m, s, n);
        }
        let lip = wy.map(|y| vec![nose(s * windshield(y), y, 0.), nose(s * windshield(y), y, -0.018)]);
        skin(m, RUBBERY, EDGE, &lip, axis);
        for y in [2.105, 3.005] {
            let edge = [0., -0.018].map(|r| row(s, 0., windshield(y), y, r));
            skin(m, RUBBERY, EDGE, &edge, axis);
            if sh.near() {
                m.tube(RUBBERY, EDGE, &edge[0], 0.017, 6., false);
            }
        }
        let top = [3.005, 3.21, 3.48, 3.6, 3.69, 3.735, ROOF].map(|y| row(s, 0., 1., y, 0.));
        skin(m, PAINT, MASK, &top, axis);
        for p in top.last().unwrap().windows(2) {
            m.tri(PAINT, MASK, p[0], p[1], [0., ROOF, JOINT]);
        }
        // 세로등 위에서 가늘게 갈라진 황색과 두 녹색 띠가 지붕 모서리를 돌아 옆으로 이어진다.
        for (j, c) in BAND_PAINT.into_iter().enumerate() {
            // 어깨 곡면의 안쪽을 직선으로 가로지르면 중간에서 색띠가 가려진다.
            let samples = if sh.near() { 3 } else { 2 };
            let strip = |r: [f64; 6]| {
                (0..=samples)
                    .map(|i| {
                        let [u, y] = shoulder_at(r, j, i as f64 / samples as f64);
                        let relief = mix(0.014, 0.002, ((u - 0.950) / 0.050).clamp(0., 1.));
                        nose(s * u, y, relief)
                    })
                    .collect::<Vec<_>>()
            };
            let mut strips = vec![strip(SHOULDER[0])];
            for pair in SHOULDER.windows(2) {
                for i in 1..=samples {
                    strips.push(strip(std::array::from_fn(|k| mix(pair[0][k], pair[1][k], i as f64 / samples as f64))));
                }
            }
            skin(m, PAINT, c, &strips, axis);
        }
        // 바깥 은색 패널
        let edge = SHOULDER.map(|r| {
            (0..=n)
                .map(|i| {
                    let u = mix(r[3], 1., i as f64 / n as f64);
                    nose(s * u, r[4], mix(0.009, 0.001, ((u - 0.950) / 0.050).clamp(0., 1.)))
                })
                .collect::<Vec<_>>()
        });
        skin(m, PAINT, SILVER, &edge[..edge.len() - 1], axis);
        skin(m, PAINT, SILVER, &[row(s, 0.609, 1., 1.964, 0.011), edge[0].clone()], axis);
        lamps(sh, s);
        shell::brow(sh, s);
        if sh.near() {
            m.tube(RUBBERY, EDGE, &wy.map(|y| nose(s * windshield(y), y, 0.001)), 0.018, 6., false);
            m.tube(RUBBERY, DIRT, &row(s, cut(0.82), 1., 0.82, 0.003), 0.006, 5., false);
            let hatch = |u, y| nose(s * u, y, 0.006);
            m.ring(IRON, STEEL_GREY, &hatch, 0.729, 1.52, 0.139, 0.516, 0.023, 0.006);
            skirt_fittings(m, s);
        }
    }
    m.box_(IRON, EDGE, [0., 0.746, -9.44], [1.33, 0.868, 0.043]);
    m.box_(IRON, STEEL_GREY, [0., 0.319, -9.716], [1.215, 0.12, 0.55]);
    m.box_(IRON, MASK, [0., 0.835, -9.947], [0.314, 0.256, 0.989]);
    shell::coupler(sh);
    // 프리셋의 글자 마크. 앞코 가운데의 차호 위(368008, 368902). 옆과 달리 아랫줄이 없어 자리를 따로 둔다.
    let hood = |x: f64, y: f64| nose((x / 1.65).asin() / (js::PI * 0.5), y, 0.026);
    paint(m, Operator::IntercityCheongchun, Slot::Symbol, &hood, 0., 1.735, -0.8, 0.28);
    let panel = |u: f64, y: f64| shell::sign(-u, y, 0.018);
    m.round(GLASS, EDGE, &panel, 0., 3.271, 0.547, 0.302, 0.062, 3.);
    if sh.view != View::Far {
        // 편성 방향이 바뀌어도 틀린 종착지가 고정되지 않게 서비스명만 표시.
        // 정면에서 표지와 차호의 중앙 글자가 차체 안으로 파묻히지 않도록 곡면을 따라 나눈다.
        let count = if sh.near() { SIGN_SLICES } else { 6 };
        for i in 0..count {
            let t = i as f64 / count as f64;
            let d = 1. / count as f64;
            let left = 0.5 - t;
            let right = left - d;
            let at = |u, y| shell::sign(0.486 * u, y, 0.029);
            m.quad(GLASS, EDGE, at(left, 3.154), at(right, 3.154), at(right, 3.386), at(left, 3.386), None, None, None);
            sh.text.sticker(
                COATED,
                sh.display(uv(t * 264., 416., 264. * d, 72.)),
                &|u, y| shell::sign(-u, y, 0.041),
                -(left + right) * 0.2425,
                3.27,
                0.485 * d,
                0.217,
            );
            sh.text.sticker(
                COATED,
                uv(t * 222., (car.0 - 1) as f64 * 52., 222. * d, 52.),
                &|u, y| nose(-u, y, 0.016),
                -(left + right) * 0.165,
                1.393,
                0.330 * d,
                0.159,
            );
        }
    }
    if sh.near() {
        m.ring(STEEL, STEEL_GREY, &panel, 0., 3.271, 0.566, 0.316, 0.062, 0.008);
        m.ring(IRON, STEEL_GREY, &|u, y| nose(u, y, 0.009), -0.17, 1.875, 0.169, 0.155, 0.021, 0.004);
        for s in SIDES {
            m.rod(STEEL, STEEL_GREY, [s * 0.136, 0.927, -10.45], [s * 0.136, 0.927, -10.486], 0.036, 9., 0.028, true);
            m.rod(STEEL, STEEL_GREY, [s * 0.139, 0.718, -10.45], [s * 0.139, 0.718, -10.467], 0.024, 6., 0.021, true);
            // 코 안쪽의 지지대가 연결기 머리와 축 모두에 닿도록 한다.
            m.box_(IRON, DIRT, [s * 0.17, 0.844, -10.13], [0.044, 0.179, 0.38]);
            for y in [0.762, 0.926] {
                m.box_(IRON, RUST, [s * 0.19, y, -10.13], [0.041, 0.024, 0.38]);
            }
        }
        m.rod(IRON, DIRT, [0., 0.82, -10.447], [0., 0.82, -10.483], 0.096, 16., 0.091, false);
        m.rod(RUBBERY, EDGE, [0., 0.82, -10.467], [0., 0.82, -10.483], 0.066, 16., 0.067, false);
        let rim = |u: f64, v: f64| [-u, v, -10.483];
        m.ring_with(STEEL, STEEL_GREY, &rim, 0., 0.82, 0.182, 0.182, 0.09, 0.024, &rim, 0.066, 3.);
        m.round(IRON, EDGE, &|u, v| [-u, v, -10.467], 0., 0.82, 0.134, 0.134, 0.066, 3.);
        let [short, long] = nose_hoses();
        m.tube(RUBBERY, EDGE, &short, 0.024, 7., false);
        m.tube(RUBBERY, MASK, &long, 0.039, 8., false);
        for [a, b] in [[short[1], short[2]], [short[8], short[9]]] {
            m.rod(IRON, STEEL_GREY, a, b, 0.031, 7., 0.032, true);
        }
        m.rod(STEEL, STEEL_GREY, long[1], long[2], 0.046, 8., 0.045, true);
    }
}

// 368005·368905 정면과 368902 사선. 정면 사진의 왼쪽(+X)에만 짧은 고리가 있고
// 반대쪽은 연결기에서 안쪽 단자로 이어진다. 외판 좌표로 소켓과 호스 끝을 함께 잡는다.
const INNER_PORT: f64 = 0.343;
const OUTER_PORT: f64 = 0.527;
const PORT_Y: f64 = 0.686;
fn nose_hoses() -> [[V; 11]; 2] {
    [
        [
            nose(INNER_PORT, PORT_Y, 0.086),
            [0.847, 0.593, -10.04],
            [0.861, 0.533, -10.044],
            [0.89, 0.353, -10.045],
            [0.933, 0.227, -10.017],
            [1.002, 0.17, -9.967],
            [1.085, 0.174, -9.891],
            [1.143, 0.236, -9.821],
            [1.169, 0.409, -9.771],
            [1.167, 0.449, -9.764],
            nose(OUTER_PORT, PORT_Y, 0.063),
        ],
        [
            [-0.104, 0.82, -10.452],
            [-0.231, 0.792, -10.42],
            [-0.27, 0.741, -10.401],
            [-0.289, 0.632, -10.367],
            [-0.337, 0.496, -10.315],
            [-0.413, 0.42, -10.246],
            [-0.524, 0.396, -10.179],
            [-0.639, 0.414, -10.123],
            [-0.729, 0.476, -10.086],
            [-0.796, 0.588, -10.054],
            nose(-INNER_PORT, PORT_Y, 0.086),
        ],
    ]
}

fn skirt_fittings(m: &CoachMesh, s: f64) {
    // 앞치마에 누운 네 겹의 빗살. 두 끝단을 외판을 따라 서로 다른 각도로 돌린다.
    for k in 0..4 {
        let y = 0.907 + 0.062 * k as f64;
        let section = |u: f64| {
            let mut p = [(-0.02, -0.008), (-0.019, 0.068), (0.005, 0.072), (0.022, 0.033), (0.022, -0.008)].map(|(h, r)| nose(s * u, y + h, r));
            if s < 0. {
                p.reverse();
            }
            p
        };
        let [a, b] = [0.264, 0.373].map(section);
        m.loft(STEEL, SILVER, &a, &b, true);
        for i in 1..4 {
            m.tri(STEEL, SILVER, a[0], a[i + 1], a[i]);
            m.tri(STEEL, SILVER, b[0], b[i], b[i + 1]);
        }
    }
    for (u, r) in [(INNER_PORT, 0.086), (OUTER_PORT, 0.063)] {
        let socket = |x: f64, h: f64| nose(s * u - x / 2., PORT_Y + h, 0.017);
        m.round(RUBBERY, EDGE, &socket, 0., 0., 0.179, 0.169, 0.036, 3.);
        let base = nose(s * u, PORT_Y, -0.01);
        let tip = nose(s * u, PORT_Y, r);
        m.rod(IRON, STEEL_GREY, base, tip, 0.063, 8., 0.054, true);
        m.rod(IRON, if u == INNER_PORT { MASK } else { DIRT }, tip, nose(s * u, PORT_Y, r + 0.023), 0.056, 8., 0.043, true);
    }
}

fn lamps(sh: &Shell, s: f64) {
    let m = &sh.body;
    let at = |u: f64, y: f64| nose(s * u, y, 0.016);
    let rows =
        [[1.128, 0.392, 0.562], [1.17, 0.367, 0.594], [1.38, 0.366, 0.606], [1.63, 0.365, 0.612], [1.904, 0.375, 0.611], [2.021, 0.393, 0.609]];
    let housing = rows.map(|[y, a, b]| (0..=5).map(|i| at(mix(a, b, i as f64 / 5.), y)).collect());
    skin(m, GLASS, EDGE, &housing, |p| [0., p[1], JOINT]);
    shell::optic(sh, s, 1.821, true);
    shell::optic(sh, s, 1.502, false);
    m.round(GLASS, rgb(0x472d34), &|u, y| nose(s * 0.473 - u, y, 0.038), 0., 1.25, 0.165, 0.135, 0.019, 2.);
    let (rear, color) = if sh.lights.tail { (TAIL, rgb(0xff2420)) } else { (GLASS, rgb(0x5f181d)) };
    m.round(rear, color, &|u, y| nose(s * 0.508 - u, y, 0.054), 0., 1.25, 0.07, 0.092, 0.032, 3.);
}

// [차의 길이 방향 중심, 높이, 폭, 높이]. 복층 양쪽의 짧은 창은 서로 반대 끝에 있다.
type Pane = [f64; 4];
fn windows(car: Coach, s: f64) -> Vec<Pane> {
    let mut v = vec![];
    if car.double() {
        for floor in [LOW, HIGH] {
            let y = floor + 1.054;
            v.push([2.93 * s, y, 0.629, 0.753]);
            for j in -1..=1 {
                v.push([j as f64 * 1.91 - 0.468 * s, y, 1.594, 0.753]);
            }
        }
    } else {
        for bay in car.bays() {
            let mut i = 0;
            // 운전실 쪽 세 줄은 좁은 창 한 개와 두 줄 폭의 넓은 창 한 개.
            if car.cab() {
                v.push([bay.first, 2.298, 0.709, 0.816]);
                i = 1;
            }
            while i < bay.rows {
                let pair = i + 1 < bay.rows;
                v.push([bay.first + PITCH * (i as f64 + if pair { 0.5 } else { 0. }), 2.298, if pair { 1.584 } else { 0.729 }, 0.816]);
                i += 2;
            }
        }
        if car.cab() {
            v.extend([shell::QUARTER, [-6.63, 2.448, 0.287, 0.853]]);
        }
    }
    v.push([car.doors()[1] + 1.411, 2.301, 0.626, 0.806]);
    if !car.cab() {
        v.push([-8.511, 2.301, 0.626, 0.806]);
    }
    v.sort_by(|a, b| a[0].total_cmp(&b[0]));
    v
}
fn pane(sh: &Shell, s: f64, x: f64, [z, y, w, h]: Pane) {
    if z == shell::QUARTER[0] {
        shell::quarter(sh, s);
        return;
    }
    let m = &sh.body;
    let side = |r: f64| side_at(s * (x + r));
    let radius = (w * 0.23).min(0.128);
    // 운전실 바로 뒤의 좁은 창은 어둡게 둔다.
    let far = if w > 1. { LIT_GLASS } else if w > 0.3 { SMALL_GLASS } else { GLASS };
    if sh.near() {
        // 직각 개구에서 둥근 고무 패킹으로, 이어서 32 mm 안쪽의 유리까지 접는다.
        // 둥근 모서리 바깥쪽은 외판과 같은 색·평면. 빛을 받으면 직사각 패치로 드러나는 경사를 없앤다.
        let metal = if x > HALF { PEARL } else { SILVER };
        m.ring_with(PAINT, metal, &side(0.0005), z, y, w + 0.006, h + 0.006, 0.002, 0.011, &side(0.0005), radius, 4.);
        m.ring_with(RUBBERY, EDGE, &side(0.0005), z, y, w - 0.016, h - 0.016, radius, 0.010, &side(0.006), radius - 0.010, 4.);
        m.ring_with(RUBBERY, EDGE, &side(0.006), z, y, w - 0.036, h - 0.036, radius - 0.010, 0.029, &side(-0.032), radius - 0.034, 4.);
        m.ring_with(indoor(0.36), rgb(0xb4b6b4), &side(-0.071), z, y, w + 0.003, h + 0.003, 0.002, 0.052, &side(-0.032), radius - 0.034, 4.);
        // 양 측면 모두 유리 앞면이 차체 바깥을 향하게 한다.
        sh.glass.round(GLASS, TINT, &|u, v| side(-0.032)(z - s * u, v), 0., y, w - 0.091, h - 0.091, radius - 0.034, 4.);
        if w > 1.1 {
            m.box_(STEEL, MASK, side(-0.024)(z, y), [0.024, h - 0.061, 0.021]);
            for k in SIDES {
                let blind = 0.041 + 0.282 * ((z * 3.2 + k).sin().abs()).powi(5);
                m.box_(indoor(0.43), rgb(0xa6a2a1), side(-0.089)(z + k * w / 4., y + h / 2. - blind / 2.), [0.011, blind, w / 2. - 0.061]);
                m.box_(STEEL, SILVER, side(-0.091)(z + k * w / 4., y + h / 2. - blind), [0.019, 0.018, w / 2. - 0.051]);
            }
        }
    } else if sh.view == View::Mid {
        m.round(GLASS, EDGE, &side(0.007), z, y, w, h, radius, 2.);
        m.round(far, TINT, &side(0.012), z, y, w - 0.087, h - 0.091, radius * 0.74, 2.);
    } else {
        m.sheet(far, TINT, &side(0.015), z - w / 2., y - h / 2., z + w / 2., y + h / 2., None);
    }
}
fn wall(sh: &Shell, car: Coach, s: f64) {
    let m = &sh.body;
    let w = windows(car, s);
    let [front, back] = car.doors();
    let half = DOOR * 0.5;
    let mut cut = vec![car.start(), car.end(), front - half, front + half, back - half, back + half];
    if car.double() {
        cut.extend([-5.68, -4.30, 4.30, 5.68]);
    }
    if sh.near() {
        for &[z, _, a, _] in &w {
            cut.extend([z - a / 2., z + a / 2.]);
        }
    }
    cut.sort_by(f64::total_cmp);
    cut.dedup();
    for pair in cut.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let z = (a + b) * 0.5;
        let door = (z - front).abs() < half || (z - back).abs() < half;
        let deep = car.double() && z.abs() < 5.68;
        let top = if deep { DOME - 0.27 } else { ROOF - 0.27 };
        let mut bottom = if door {
            DOOR_TOP
        } else if deep && z.abs() < 4.3 {
            LOW - 0.098
        } else {
            0.946
        };
        let panel = |y0: f64, y1: f64| {
            if y1 - y0 < 0.0001 {
                return;
            }
            let at = side_at(s * HALF);
            if sh.near() {
                m.box_(PAINT, SILVER, [(HALF - 0.035) * s, (y0 + y1) * 0.5, z], [0.07, y1 - y0, b - a]);
                saloon::lining(m, car, s, [a, b], [y0, y1]);
            } else {
                m.sheet(PAINT, SILVER, &at, a, y0, b, y1, None);
            }
            let stripe = |lo: f64, hi: f64, c| {
                let (l, h) = (lo.max(y0), hi.min(y1));
                if h > l {
                    m.sheet(PAINT, c, &side_at(s * (HALF + 0.002)), a, l, b, h, None);
                }
            };
            stripe(1.196, 1.293, NAVY);
            for (j, color) in BAND_PAINT.into_iter().enumerate() {
                stripe(BAND_Y[j + 1], BAND_Y[j], color);
            }
            if car.double() {
                stripe(2.925, 3.057, rgb(0x0f614c));
                stripe(2.803, 2.899, rgb(0x359961));
                for (lo, hi, c, start) in [
                    (2.398, 2.735, rgb(0x167658), -6.31),
                    (2.086, 2.312, rgb(0xe4ad2a), -3.55),
                    (1.804, 2.004, rgb(0xe6b533), 0.185),
                    (1.614, 1.727, rgb(0xc73638), 3.95),
                ] {
                    // 중앙 연결면으로 갈수록 넓어지는 쐐기. 창과 도어 개구에서는 잘라 낸다.
                    let to_z = |h: f64| start + (8.63 - start) * (hi - h) / (hi - lo);
                    let upper = y1.min(hi);
                    let lower = y0.max(lo);
                    if lower >= upper || b <= to_z(upper) {
                        continue;
                    }
                    let to_y = |u: f64| hi - (hi - lo) * ((u - start) / (8.63 - start)).clamp(0., 1.);
                    let x0 = a.max(to_z(upper));
                    let x1 = b.min(to_z(lower)).max(x0);
                    let face = side_at(s * (HALF + 0.003));
                    if x1 > x0 {
                        m.quad(PAINT, c, face(x0, upper), face(x1, upper), face(x1, to_y(x1)), face(x0, to_y(x0)), None, None, None);
                    }
                    if b > x1 {
                        m.sheet(PAINT, c, &face, x1, lower, b, upper, None);
                    }
                }
            }
        };
        if sh.near() {
            for &[u, y, len, h] in &w {
                if (z - u).abs() < len / 2. {
                    panel(bottom, y - h / 2.);
                    bottom = y + h / 2.;
                }
            }
        }
        panel(bottom, top);
    }
    // 프리셋의 글자 마크. 운전실 옆창 아래와 승무원문 뒤(368907), 복층차는 앞문 옆.
    let youth = |z: f64, y: f64, w: f64, h: f64| paint(m, Operator::IntercityCheongchun, Slot::Word, &|z, y| flank(s, z, y, 0.012), z, y, -s * w, h);
    if car.cab() {
        youth(-7.63, 1.53, 0.9, 0.4);
        paint(m, Operator::Rail, Slot::Word, &side_at(s * (HALF + 0.012)), -5.5, 1.46, -s * 0.72, 0.19);
    } else if car.double() {
        youth(-5.85, 2.27, 1., 0.44);
    }
    // 청색 띠 아래의 짙은 금속 마감. 복층 중앙에서는 가장 낮은 창 밑까지만 올린다.
    let sill = |a: f64, b: f64, lo, hi| {
        let [u, v] = if s < 0. { [a, b] } else { [b, a] };
        m.sheet(IRON, rgb(0x5f6366), &side_at(s * (HALF + 0.002)), u, lo, v, hi, None);
    };
    if car.double() {
        sill(car.start(), -4.30, 0.946, 1.064);
        sill(-4.30, 4.30, LOW - 0.098, 0.946);
        sill(4.30, car.end(), 0.946, 1.064);
    } else {
        sill(car.start(), car.end(), 0.946, 1.064);
    }
    if sh.near() {
        shell::body_joins(m, car, s);
        saloon::mullions(m, car, s, &w);
    }
    for p in w {
        pane(sh, s, HALF, p);
    }
    for door in car.doors() {
        let at = side_at(s * (HALF + 0.005));
        if sh.view == View::Far {
            m.sheet(PAINT, PEARL, &at, door - half, ENTRY, door + half, DOOR_TOP, None);
            pane(sh, s, HALF, [door, 2.312, 0.548, 0.738]);
        }
        if sh.near() {
            for k in SIDES {
                let z = door + k * (half + 0.017);
                m.box_(RUBBERY, EDGE, [s * 1.526, 2.15, z], [0.084, 2.088, 0.034]);
                m.rod(STEEL, SILVER, [s * 1.425, 1.481, z], [s * 1.425, 2.442, z], 0.019, 7., 0.019, true);
                for y in [1.498, 2.423] {
                    m.box_(STEEL, STEEL_GREY, [s * 1.458, y, z], [0.083, 0.039, 0.035]);
                }
            }
            m.box_(IRON, MASK, [s * 1.524, DOOR_TOP + 0.023, door], [0.089, 0.044, DOOR + 0.084]);
            m.box_(STEEL, STEEL_GREY, [s * 1.484, ENTRY - 0.053, door], [0.246, 0.098, 1.068]);
            m.box_(COATED, YELLOW, [s * 1.54, ENTRY - 0.0025, door], [0.081, 0.003, 0.951]);
            // 레일은 차체 쪽에 남고 사각 손잡이와 씰은 미닫이 문짝에 붙어 이동한다.
            let track_y = DOOR_TOP + 0.061;
            m.box_(STEEL, STEEL_GREY, [s * 1.576, track_y, door], [0.031, 0.023, 1.157]);
            m.box_(STEEL, SILVER, [s * 1.593, track_y + 0.004, door], [0.009, 0.008, 1.132]);
            let x = door + door.signum() * 0.731;
            let label = |u, h| at(x - s * u, h);
            sh.text.sticker(COATED, uv(222., (car.0 - 1) as f64 * 52., 64., 52.), &label, 0., 2.47, 0.222, 0.094);
            sh.text.sticker(COATED, seat_tag(car.0 - 1), &label, 0., 2.317, 0.218, 0.083);
            if car.0 == 3 && door < 0. {
                // 휠체어 고정 공간이 있는 3호차 앞 승강대. 색판과 픽토그램을 직접 그린다.
                m.round(COATED, rgb(0x198356), &label, 0., 2.14, 0.179, 0.183, 0.023, 3.);
                let icon = |u, h| [s * (HALF + 0.008), 2.14 + h, x - s * u];
                m.round(COATED, PEARL, &icon, 0.003, 0.057, 0.030, 0.030, 0.015, 3.);
                let rim = (0..=12)
                    .map(|i| {
                        let a = js::PI * (0.523 + i as f64 * 0.112);
                        icon(-0.017 + 0.043 * a.cos(), -0.023 + 0.043 * a.sin())
                    })
                    .collect::<Vec<_>>();
                m.tube(COATED, PEARL, &rim, 0.005, 5., false);
                m.tube(
                    COATED,
                    PEARL,
                    &[icon(-0.011, 0.041), icon(-0.004, -0.007), icon(0.034, -0.007), icon(0.053, -0.051), icon(0.068, -0.047)],
                    0.007,
                    5.,
                    false,
                );
            }
            m.box_(STEEL, STEEL_GREY, [s * 1.573, 2.929, x], [0.047, 0.209, 0.106]);
            for k in 0..3 {
                let y = 2.864 + 0.066 * k as f64;
                let active = k == 0 && sh.lights.markers;
                let lens = if active { MARKER } else { GLASS };
                let color = if active { rgb(0xa92a33) } else { [rgb(0x471e21), rgb(0x594721), rgb(0x15382d)][k] };
                m.rod(lens, color, [s * 1.597, y, x], [s * 1.617, y, x], 0.027, 8., 0.021, true);
            }
        }
    }
    if sh.near() {
        let at = side_at(s * (HALF + 0.009));
        if car.cab() {
            m.ring(RUBBERY, STEEL_GREY, &at, -6.63, 2.155, 0.624, 2.081, 0.03, 0.015);
            m.rod(STEEL, SILVER, at(-6.421, 1.707), at(-6.421, 2.018), 0.017, 7., 0.017, true);
        }
        let here = if car.double() { -5.36 } else { 0.0 };
        sh.text.sticker(COATED, uv(0., (car.0 - 1) as f64 * 52., 222., 52.), &|u, h| at(here - s * u, h), 0., 1.506, 0.587, 0.131);
        let z = back + 1.399;
        m.round(GLASS, EDGE, &at, z, 2.925, 0.698, 0.186, 0.035, 2.);
        sh.text.sticker(
            COATED,
            sh.display(uv(286., (car.0 - 1) as f64 * 52., 226., 52.)),
            &|u, h| [s * 1.576, h, z - s * u],
            0.,
            2.927,
            0.622,
            0.141,
        );
    }
}
// 문짝은 두 단계에서 같은 투명 유리와 고무틀을 쓴다. 근경처럼 유리 표면은 외판보다 32 mm 안쪽이다.
fn leaf(s: f64, lights: Lights) -> Shapes {
    let sh = Shell::new(View::Near, lights);
    let m = &sh.body;
    let x = 1.573;
    let w = DOOR - 0.012;
    let bounds = [-w * 0.5, w * 0.5];
    let glass = [0., 2.316, 0.557, 0.795];
    let panel = |a: f64, b: f64, y0: f64, y1: f64| {
        m.box_(PAINT, PEARL, [s * (x - 0.018), (y0 + y1) * 0.5, (a + b) * 0.5], [0.036, y1 - y0, b - a]);
    };
    let [l, r] = bounds;
    panel(l, r, ENTRY, 1.9185);
    panel(l, r, 2.7135, DOOR_TOP - 0.012);
    panel(l, -0.2785, 1.9185, 2.7135);
    panel(0.2785, r, 1.9185, 2.7135);
    pane(&sh, s, x, glass);
    m.sheet(PAINT, rgb(0xe36a26), &side_at(s * (x + 0.004)), l, 1.196, r, 1.295, None);
    shell::leaf_header(m, s, x, w);
    m.ring(RUBBERY, EDGE, &side_at(s * (x + 0.002)), 0., 2.164, w, 2.018, 0.029, 0.012);
    m.box_(STEEL, STEEL_GREY, [s * (x - 0.03), 1.213, 0.], [0.067, 0.097, w]);
    let frame = side_at(s * (x + 0.005));
    m.round(STEEL, STEEL_GREY, &frame, -0.36, 1.268, 0.094, 0.118, 0.012, 2.);
    m.round(IRON, EDGE, &side_at(s * (x + 0.007)), -0.36, 1.268, 0.035, 0.089, 0.012, 2.);
    for k in SIDES {
        m.box_(indoor(0.36), SILVER, [s * 1.526, 2.274, k * 0.393], [0.026, 0.635, 0.031]);
    }
    sh.pack()
}

fn roof(sh: &Shell, car: Coach) {
    let m = &sh.body;
    let arch = |z: f64, h: f64| {
        let mut line = vec![];
        for s in SIDES {
            let mut points = NOSE[10..].iter().map(|r| [s * r[1], h + r[0] - ROOF, z]).collect::<Vec<_>>();
            if s > 0. {
                points.reverse();
            }
            line.extend(points);
        }
        line
    };
    let zone = |a, b, h| {
        let rows = [arch(a, h), arch(b, h)];
        skin(m, PAINT, SILVER, &rows, |p| [0., h - 0.748, p[2]]);
        if sh.near() {
            for s in SIDES {
                for i in 0..4 {
                    m.box_(STEEL, STEEL_GREY, [s * (0.709 + 0.038 * i as f64), h + 0.007, (a + b) / 2.], [0.019, 0.018, b - a]);
                }
            }
        }
    };
    if car.double() {
        zone(-5.68, 5.68, DOME);
        shell::double_ends(sh, car);
        return;
    } else {
        zone(car.start(), car.end(), ROOF);
    }
    let hvac = |z: f64, len: f64| {
        if sh.view == View::Far {
            m.box_(IRON, SILVER, [0., ROOF + 0.137, z], [2.187, 0.293, len]);
            return;
        }
        m.housing(IRON, SILVER, [0., ROOF + 0.142, z], [2.341, 0.367, len], 0.148, 'z', if sh.near() { 4. } else { 2. });
        for s in SIDES {
            let at = side_at(s * 1.174);
            m.sheet(IRON, DIRT, &at, z - len * 0.278, ROOF + 0.067, z + len * 0.278, ROOF + 0.247, None);
            if sh.near() {
                for j in 0..5 {
                    m.box_(STEEL, SILVER, [s * 1.178, ROOF + 0.082 + 0.037 * j as f64, z], [0.019, 0.014, len * 0.558]);
                }
                for j in -2..=2 {
                    m.box_(IRON, STEEL_GREY, [s * 1.182, ROOF + 0.167, z + len * j as f64 * 0.104], [0.021, 0.201, 0.024]);
                }
                let cap = top_at(ROOF + 0.328);
                let fan = z + s * len * 0.216;
                m.round(IRON, DIRT, &cap, 0., fan, 0.913, 0.913, 0.456, 5.);
                m.ring(STEEL, STEEL_GREY, &top_at(ROOF + 0.332), 0., fan, 0.933, 0.933, 0.464, 0.039);
                for j in -7..=7 {
                    let x = j as f64 * 0.055;
                    m.box_(STEEL, STEEL_GREY, [x, ROOF + 0.343, fan], [0.014, 0.014, 2. * (0.188 - x * x).sqrt()]);
                }
                for k in SIDES {
                    m.box_(STEEL, STEEL_GREY, [s * 1.202, ROOF + 0.022, z + k * len * 0.418], [0.117, 0.081, 0.11]);
                }
            }
        }
    };
    hvac(if car.power() { 1.03 } else { 0. }, 5.972);
    if car.cab() {
        m.box_(STEEL, STEEL_GREY, [0., 3.81, -6.87], [0.414, 0.144, 0.275]);
        m.rod(IRON, MASK, [0., 3.85, -6.87], [0., 4.131, -6.87], 0.071, 7., 0.037, true);
        for s in SIDES {
            m.rod(IRON, DIRT, [s * 0.959, 3.74, -7.247], [s * 0.959, 3.987, -7.247], 0.069, 7., 0.036, true);
        }
    }
    if car.power() {
        for s in SIDES {
            for z in [-8.83, -7.412, -5.244] {
                let x = s * 0.568;
                m.rod(IRON, DIRT, [x, 3.735, z], [x, 4.017, z], 0.072, 7., 0.063, true);
                if sh.near() {
                    for i in 0..5 {
                        let y = 3.76 + 0.049 * i as f64;
                        m.rod(COATED, rgb(0xb8ac91), [x, y, z], [x, y + 0.037, z], 0.105, 9., 0.058, true);
                    }
                }
            }
            m.box_(STEEL, STEEL_GREY, [s * 0.554, 4.023, -8.094], [0.094, 0.097, 1.778]);
            m.rod(IRON, RUST, [s * 0.58, 4.001, -7.418], [s * 0.58, 4.064, -5.219], 0.023, 6., 0.023, true);
        }
        m.box_(IRON, DIRT, [0., 4.062, -8.312], [1.36, 0.097, 0.284]);
    }
}

// 차체 끝에서 연결면까지 250 mm의 절반 이음부. 바깥 주름막은 통로 안쪽의 주름과 별개다.
// 실차 1~2호차와 복층차 측면의 은색 보호판은 한쪽 두 장씩 서로 엇갈린다.
const CUFF: [[f64; 2]; 7] = [[0., 0.013], [0.029, 0.023], [0.061, 0.063], [0.097, 0.033], [0.143, 0.072], [0.19, 0.041], [0.247, 0.079]];
const GUARD_HEIGHT: f64 = 0.26;
fn guard_centers(car: Coach, end: f64) -> [f64; 2] {
    let towards_eight = if car.plan().turned { end < 0. } else { end > 0. };
    if towards_eight { [2.01, 2.73] } else { [1.65, 2.37] }
}
fn outer_gangway(sh: &Shell, car: Coach, end: f64) {
    let m = &sh.body;
    let z = car.end() * end;
    let section = |[depth, inset]: [f64; 2]| {
        let at = z + end * depth;
        let mut arch = Vec::with_capacity(12);
        for side in SIDES {
            let mut flank = vec![[side * (HALF - inset), 0.949, at]];
            for &[y, x, _] in &NOSE[10..] {
                let t = (y - 3.48) / (ROOF - 3.48);
                flank.push([side * (x - inset * (1. - t)), y - inset * t, at]);
            }
            if side > 0. {
                flank.reverse();
            }
            arch.extend(flank);
        }
        arch
    };
    let axis = |p: V| [0., 2.3, p[2]];
    if !sh.near() {
        skin(m, RUBBERY, MASK, &[section(CUFF[0]), section(CUFF[CUFF.len() - 1])], axis);
        return;
    }
    skin(m, RUBBERY, MASK, &CUFF.map(section), axis);
    let h = GUARD_HEIGHT / 2.;
    for s in SIDES {
        for y in guard_centers(car, end) {
            let mut outline = [[-0.012, -h], [0.163, -h], [0.2, -h + 0.031], [0.2, h - 0.031], [0.163, h], [-0.012, h]];
            if s == end {
                outline.reverse();
            }
            let plate = |d: f64, v: f64| [s * (HALF + 0.006 - d * 0.045), y + v, z + end * d];
            let face = outline.map(|[d, v]| plate(d, v));
            let back = face.map(|[x, h, u]| [x - s * 0.018, h, u]);
            m.loft(STEEL, STEEL_GREY, &back, &face, true);
            m.fill(STEEL, SILVER, &plate, &outline);
            for i in 1..back.len() - 1 {
                m.tri(STEEL, STEEL_GREY, back[0], back[i + 1], back[i]);
            }
        }
    }
}

fn underframe(sh: &Shell, car: Coach) {
    let m = &sh.body;
    let base = |a: f64, b: f64| m.box_(IRON, STEEL_GREY, [0., 1.043, (a + b) * 0.5], [3.077, 0.202, b - a]);
    if car.double() {
        base(-car.end(), -LANDING);
        base(LANDING, car.end());
        m.box_(IRON, STEEL_GREY, [0., 0.232, 0.], [3.072, 0.102, 8.6]);
        for s in SIDES {
            let v = |z: f64, y: f64| vec![[-1.56, y, s * z], [1.56, y, s * z]];
            m.loft(IRON, STEEL_GREY, &v(4.3, 0.183), &v(LANDING, 0.946), false);
            for k in SIDES {
                let side = side_at(k * HALF);
                m.tri(IRON, STEEL_GREY, side(4.3 * s, 0.183), side(4.3 * s, 0.946), side(LANDING * s, 0.946));
            }
        }
    } else {
        base(car.start(), car.end());
        // 차마다 기기는 서로 달라도 복층차 중앙은 완전히 비운다.
        let motor = car.plan().driven > 0;
        let spacing = if motor { 1.442 } else { 1.647 };
        for i in -2..=2 {
            let z = spacing * i as f64;
            let width = if i == 0 && car.power() { 2.433 } else { 2.713 };
            let h = if motor { 0.647 } else { 0.539 };
            let c = if i % 2 == 0 { rgb(0x626365) } else { rgb(0x515154) };
            m.box_(IRON, c, [0., 0.929 - h / 2., z], [width, h, spacing - 0.093]);
            if !sh.near() {
                continue;
            }
            for s in SIDES {
                let at = side_at(s * (width * 0.5 + 0.007));
                m.ring(IRON, DIRT, &at, z, 0.929 - h / 2., spacing - 0.191, h - 0.073, 0.042, 0.022);
                if motor && i % 2 == 0 {
                    for k in 0..8 {
                        m.box_(IRON, MASK, at(z, 0.397 + 0.047 * k as f64), [0.016, 0.022, spacing - 0.429]);
                    }
                }
                for k in SIDES {
                    m.box_(IRON, RUST, at(z + k * spacing * 0.382, 0.48), [0.059, 0.088, 0.037]);
                    m.box_(STEEL, STEEL_GREY, at(z + k * spacing * 0.366, 0.81), [0.036, 0.031, 0.096]);
                }
            }
        }
        for s in SIDES {
            m.rod(IRON, DIRT, [s * 0.617, 0.598, 3.946], [s * 0.617, 0.598, 5.193], 0.194, 8., 0.194, true);
            if sh.near() {
                for k in 0..3 {
                    let x = s * (1.283 + 0.059 * k as f64);
                    m.rod(RUBBERY, DIRT, [x, 0.878, -4.79], [x, 0.878, 4.79], 0.023, 6., 0.023, true);
                }
            }
        }
    }
    for end in SIDES {
        if car.cab() && end < 0. {
            continue;
        }
        outer_gangway(sh, car, end);
        let z = end * car.end();
        let wall = flat_at(z);
        let a = flat_at(z + end * 0.247);
        let cap = |x: f64| wall(x, 3.436);
        if !car.double() {
            for w in NOSE[10..].windows(2) {
                let [[y, x, _], [h, v, _]] = [w[0], w[1]];
                m.quad(PAINT, SILVER, wall(-x, y), wall(x, y), wall(v, h), wall(-v, h), None, None, None);
            }
        }
        for s in SIDES {
            m.sheet(PAINT, SILVER, &wall, s * 0.441, 0.96, s * HALF, 3.48, None);
            m.quad(RUBBERY, MASK, wall(s * 0.518, ENTRY), cap(s * 0.518), a(s * 0.518, 3.436), a(s * 0.518, ENTRY), None, None, None);
            if sh.near() {
                for i in 0..4 {
                    m.box_(RUBBERY, DIRT, [s * 0.533, 2.278, z + end * (0.031 + 0.058 * i as f64)], [0.051, 2.319, 0.026]);
                }
                m.tube(
                    RUBBERY,
                    MASK,
                    &[[s * 1.109, 0.902, z], [s * 0.92, 0.549, z + end * 0.121], [s * 0.746, 0.418, z + end * 0.205]],
                    0.041,
                    7.,
                    false,
                );
                m.rod(STEEL, STEEL_GREY, [s * 0.473, 1.504, z - end * 0.063], [s * 0.473, 2.373, z - end * 0.063], 0.019, 7., 0.019, true);
            }
        }
        m.sheet(PAINT, SILVER, &wall, -0.448, 3.193, 0.448, 3.48, None);
        m.box_(IRON, MASK, [0., 0.681, z + end * 0.125], [0.446, 0.232, 0.249]);
        m.box_(STEEL, STEEL_GREY, [0., ENTRY - 0.036, z + end * 0.125], [1.032, 0.068, 0.249]);
        m.box_(RUBBERY, MASK, [0., 3.359, z + end * 0.125], [1.087, 0.098, 0.249]);
        if !sh.near() {
            m.sheet(IRON, MASK, &wall, -0.453, ENTRY, 0.453, 3.215, None);
        }
    }
}

fn wheel() -> Shapes {
    let m = mesh();
    let disc = |c, x0: f64, x1: f64, r| m.rod(STEEL, c, [x0, 0., 0.], [x1, 0., 0.], r, 18., r, true);
    disc(DIRT, -1.048, 1.048, 0.089);
    for s in SIDES {
        disc(rgb(0x504c48), s * 0.681, s * 0.831, RADIUS - 0.021);
        disc(rgb(0x989696), s * 0.692, s * 0.813, RADIUS);
        disc(DIRT, s * 0.669, s * 0.699, RADIUS + 0.021);
        disc(rgb(0x61534b), s * 0.832, s * 0.849, 0.317);
        disc(SILVER, s * 0.421, s * 0.486, 0.283);
        disc(RUST, s * 0.864, s * 0.98, 0.119);
        for i in 0..6 {
            let a = i as f64 * js::PI / 3.;
            m.box_(IRON, DIRT, [s * 0.852, a.sin() * 0.243, a.cos() * 0.243], [0.018, 0.036, 0.036]);
        }
    }
    Shapes::pack(m, mesh(), mesh())
}
fn truck(motor: bool) -> Shapes {
    let m = mesh();
    m.box_(IRON, DIRT, [0., 0.587, 0.], [2.306, 0.215, 0.358]);
    for s in SIDES {
        let x = s * 1.083;
        m.box_(IRON, rgb(0x4a4846), [x, 0.555, 0.], [0.204, 0.23, AXLE + 0.337]);
        m.rod(RUBBERY, MASK, [x, 0.671, 0.], [x, 0.903, 0.], 0.29, 13., 0.279, true);
        for y in [0.68, 0.774, 0.886] {
            m.rod(IRON, DIRT, [x, y, 0.], [x, y + 0.032, 0.], 0.308, 13., 0.307, true);
        }
        for k in SIDES {
            let z = k * AXLE / 2.;
            if motor {
                m.box_(IRON, STEEL_GREY, [s * 0.435, 0.519, z - k * 0.378], [0.679, 0.359, 0.39]);
            }
            m.box_(IRON, DIRT, [s * 0.448, 0.451, z - k * 0.278], [0.197, 0.253, 0.178]);
            m.rod(IRON, STEEL_GREY, [s * 1.131, RADIUS, z], [s * 1.286, RADIUS, z], 0.188, 12., 0.164, true);
            m.rod(IRON, DIRT, [s * 1.282, RADIUS, z], [s * 1.316, RADIUS, z], 0.116, 10., 0.115, true);
            for i in 0..5 {
                let a = i as f64 * js::PI * 0.4;
                m.box_(STEEL, SILVER, [s * 1.32, RADIUS + a.sin() * 0.085, z + a.cos() * 0.085], [0.021, 0.025, 0.025]);
            }
            let coil: Vec<_> = (0..=39)
                .map(|i| {
                    let t = i as f64 / 39.;
                    [x + 0.12 * (t * js::PI * 8.).cos(), 0.582 + 0.271 * t, z + 0.12 * (t * js::PI * 8.).sin()]
                })
                .collect();
            m.tube(IRON, DIRT, &coil, 0.024, 5., false);
            m.box_(IRON, STEEL_GREY, [x, 0.86, z], [0.315, 0.072, 0.367]);
            m.rod(STEEL, STEEL_GREY, [s * 1.25, 0.4, z - k * 0.298], [s * 1.25, 0.858, z - k * 0.759], 0.041, 7., 0.041, true);
            m.rod(IRON, RUST, [s * 1.25, 0.4, z - k * 0.298], [s * 1.25, 0.654, z - k * 0.554], 0.068, 8., 0.066, true);
            m.tube(RUBBERY, EDGE, &[[s * 1.314, 0.35, z], [s * 1.334, 0.265, z - k * 0.334], [s * 1.208, 0.47, z - k * 0.559]], 0.019, 5., false);
        }
    }
    Shapes::pack(m, mesh(), mesh())
}

fn uv(x: f64, y: f64, w: f64, h: f64) -> [f64; 4] {
    [x, y, w, h].map(|t| t / 512.)
}
// 아래쪽 빈 칸에 2열×4행. 전면 LED가 차지한 왼쪽 264픽셀과 소등용 (470,470)을 비운다.
fn seat_rect(index: usize) -> [f64; 4] {
    [266. + 100. * (index % 2) as f64, 418. + 23. * (index / 2) as f64, 98., 22.]
}
fn seat_tag(index: usize) -> [f64; 4] {
    let [x, y, w, h] = seat_rect(index);
    uv(x, y, w, h)
}
fn glass_surfaces(kit: &Surfaces) {
    // 외부에서 본 주시창은 하늘과 승강장 지붕이 비쳐 운전실 뒤가 흐리다.
    // 불투명도는 사진을 참고한 추정치다. 실내에서 보는 면은 측창과 같은 값을 유지한다.
    for (name, side, opacity) in [("368 windscreen", Side::Front, 0.84), ("368 inner glass", Side::Back, 0.11), ("368 glass", Side::Front, 0.57)] {
        // set은 모든 면을 양면으로 바꾸므로 바깥쪽 착색이 운전석에서도 겹쳐 보인다.
        kit.set_apart(
            name,
            Material {
                vertex_colors: true,
                transparent: true,
                depth_write: false,
                opacity,
                side,
                roughness: if name == "368 windscreen" { 0.083 } else { 0.12 },
                metalness: if name == "368 windscreen" { 0.235 } else { 0.165 },
                ..Material::standard()
            },
        );
    }
}
fn fittings(kit: &Surfaces) {
    use super::{Align, Arc, Baseline, Font, LETTERS, canvas_map, color, hex};
    if kit.has(WINDOW) {
        return;
    }
    glass_surfaces(kit);
    let atlas = |lit: bool| {
        canvas_map(512., 512., |c, w, h| {
            c.clear_rect(0., 0., w, h);
            if lit {
                c.set_fill_style(hex(0x000000));
                c.fill_rect(0., 0., w, h);
            }
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            let write = |text: &str, x, y, size, tint| {
                c.set_font(Font::new(LETTERS, 700, size));
                c.set_fill_style(hex(tint));
                c.fill_text(text, x, y, None);
            };
            for (i, k) in [0, 1, 2, 3, 4, 5, 6, 9].into_iter().enumerate() {
                let y = i as f64 * 52.;
                if !lit {
                    write(&format!("368{k}02"), 111., y + 26., 43., 0x214785);
                    c.set_fill_style(hex(0x185192));
                    c.fill_rect(224., y + 2., 60., 48.);
                    write(&format!("{}호차", i + 1), 254., y + 18., 20., 0xffffff);
                    write("Car number", 254., y + 38., 9., 0xffffff);
                    let [u, v, w, h] = seat_rect(i);
                    c.set_fill_style(hex(0xe2e4e4));
                    c.fill_rect(u + 1., v + 1., w - 2., h - 2.);
                    // 고정식 좌석 범위. 방향 화살표는 역전 운행 시 혼동을 피하도록 생략한다.
                    let range = ["1A-10D", "1A-12D", "1A-9D", "1~7 / 11~17", "1~7 / 11~17", "1A-10D", "1A-12D", "1A-10D"][i];
                    write(range, u + w * 0.5, v + h * 0.5, 15., 0x214785);
                    c.set_fill_style(hex(0x111815));
                    c.fill_rect(286., y + 1., 226., 50.);
                }
                write(&format!("{}호차   {}", i + 1, if matches!(i, 3 | 4) { "2층차" } else { "일반실" }), 399., y + 26., 29., 0xf5b646);
            }
            write("I T X   청 춘", 132., 451., 40., 0xffad36);
            for i in 0..13 {
                c.set_fill_style(hex(0x191918));
                c.fill_rect(1., 419. + 5. * i as f64, 262., 0.84);
            }
        })
    };
    kit.set(
        "368 print",
        Material {
            map: Some(Arc::new(atlas(false))),
            emissive_map: Some(Arc::new(atlas(true))),
            emissive: color(0xffffff),
            emissive_intensity: 1.49,
            side: Side::Double,
            polygon_offset: Some([-1., -2.]),
            transparent: true,
            depth_write: false,
            ..Material::standard()
        },
    );
}
fn attach(model: &mut Model, list: &mut Vec<usize>, shape: &Shapes, node: usize, tail: bool, far: bool) {
    attach_with_window(model, list, shape, node, tail, far, WINDOW);
}
fn attach_with_window(model: &mut Model, list: &mut Vec<usize>, shape: &Shapes, node: usize, tail: bool, far: bool, outside: Mat) {
    let paint = BODY[tail as usize];
    for (g, mat) in [(&shape.body, paint), (&shape.glass, outside), (&shape.glass, INSIDE_GLASS), (&shape.text, PRINT)] {
        if g.indices.is_empty() {
            continue;
        }
        let mut d = Draw::new(Shape::Coach(g.clone()), mat);
        d.node = node;
        d.visible = far;
        d.receive_shadow = true;
        d.cast_shadow = !far && mat == paint;
        list.push(model.push(d));
    }
}
fn movement(model: &mut Model, car: &mut Car, parent: usize, part: Part, home: Matrix4, motion: Motion) -> usize {
    let node = model.node(parent, home);
    let joint = Joint { part, node, home, motion };
    if part == Part::Pantograph {
        model.nodes[node].local = joint.at(1.);
    }
    car.joints.push(joint);
    node
}
fn place([x, y, z]: V) -> Matrix4 {
    posed(v3(x, y, z), Euler::new(0., 0., 0.))
}
const BASE: V = [0., 4.119, -8.312];
const LINK: f64 = 1.487;
const LIFT: f64 = 0.378;
fn collector(model: &mut Model, car: &mut Car, node: usize) {
    let mut parent = node;
    // 하부 팔 -θ, 상부 팔 +2θ, 집전판 -θ. 접거나 펴도 집전판은 수평을 유지한다.
    for (i, (p, k)) in [(BASE, -1.), ([0., 0., LINK], 2.), ([0., 0., -LINK], -1.)].into_iter().enumerate() {
        let home = posed(v3(p[0], p[1], p[2]), Euler::new(0.065 * k, 0., 0.));
        parent = movement(model, car, parent, Part::Pantograph, home, Motion::Turn([1., 0., 0.], k * (LIFT - 0.065)));
        let m = mesh();
        m.rod(STEEL, STEEL_GREY, [-0.382, 0., 0.], [0.382, 0., 0.], 0.047, 9., 0.047, true);
        for s in SIDES {
            if i < 2 {
                let (x, next, z) = if i == 0 { (0.307, 0.112, LINK) } else { (0.112, 0.336, -LINK) };
                m.rod(IRON, DIRT, [s * x, 0., 0.], [s * next, 0., z], 0.044, 7., 0.03, true);
                m.rod(STEEL, STEEL_GREY, [s * x, 0.063, 0.], [s * next, 0.063, z], 0.014, 5., 0.014, true);
            } else {
                m.box_(STEEL, DIRT, [0., 0.111, s * 0.121], [1.663, 0.046, 0.056]);
                m.rod(STEEL, STEEL_GREY, [s * 0.24, 0., 0.], [s * 0.585, 0.095, 0.], 0.024, 6., 0.023, true);
                m.box_(IRON, DIRT, [s * 0.585, 0.095, 0.], [0.041, 0.04, 0.289]);
                for d in SIDES {
                    m.tube(
                        STEEL,
                        DIRT,
                        &[[s * 0.805, 0.11, d * 0.122], [s * 0.954, 0.065, d * 0.106], [s * 1.119, -0.104, d * 0.079]],
                        0.021,
                        6.,
                        false,
                    );
                }
            }
        }
        let shape = Shapes::pack(m, mesh(), mesh());
        attach(model, &mut car.near, &shape, parent, car.turned, false);
        attach(model, &mut car.middle, &shape, parent, car.turned, false);
    }
}
// 전면·사선 사진에서 두 축의 상대 위치를 판독했다. 운전실에서 보면 날은 오른쪽에 누운다.
// 각 날의 높이와 깊이는 유리 곡면에 맞춘 근사치다. 같은 평면에서 돌리면 한쪽이 외피 안으로 파고든다.
pub(super) fn wiper(s: f64) -> (V, Motion, [V; 5]) {
    let pivot = nose(s * 0.135, 1.986, 0.060);
    let (axis, depth) = if s < 0. {
        ([0.116f64, -0.470, 1.], [0.111, 0.111, 0.115, 0.111, 0.108])
    } else {
        ([-0.206, -0.426, 1.], [0.090, 0.150, 0.203, 0.251, 0.301])
    };
    let len = axis.iter().map(|v| v * v).sum::<f64>().sqrt();
    let blade = [[-0.044, 0.161], [0.101, 0.169], [0.247, 0.174], [0.387, 0.172], [0.536, 0.162]];
    // 서로 다른 위상에서도 날과 지지대가 겹치지 않도록 축 간격을 두고 원래 각도는 유지한다.
    (pivot, Motion::Turn(axis.map(|x| x / len), 1.128), std::array::from_fn(|i| [blade[i][0], blade[i][1], depth[i]]))
}
fn wipers(model: &mut Model, car: &mut Car, node: usize) {
    for s in SIDES {
        let (pivot, motion, blade) = wiper(s);
        let hinge = movement(model, car, node, Part::Wiper, place(pivot), motion);
        let w = mesh();
        let Motion::Turn(axis, _) = motion else { unreachable!() };
        w.rod(IRON, MASK, [0., 0., 0.], axis.map(|u| u * 0.068), 0.031, 9., 0.039, true);
        let [x, y, z] = blade[2];
        for d in [-0.012, 0.012] {
            w.rod(IRON, EDGE, [d, 0., 0.], [x + d, y, z - 0.022], 0.009, 6., 0.008, true);
        }
        w.rod(STEEL, ARM_DARK, [x, y, z - 0.032], [x, y, z], 0.019, 8., 0.016, true);
        w.tube(RUBBERY, EDGE, &blade, 0.011, 6., false);
        let brace = blade.map(|[u, v, h]| [u, v + 0.008, h - 0.015]);
        w.tube(IRON, MASK, &brace, 0.007, 6., false);
        let shape = Shapes::pack(w, mesh(), mesh());
        attach(model, &mut car.near, &shape, hinge, car.turned, false);
        attach(model, &mut car.middle, &shape, hinge, car.turned, false);
    }
}

// 승강문에서 차 끝을 향해 비스듬히 보이는 접이석의 등받이와 접힌 밑판, 지지대.
fn folded_seats(m: &CoachMesh, s: f64, z: f64) {
    for i in -1..=1 {
        let d = z + i as f64 * 0.493;
        m.box_(indoor(0.42), CLOTH, [s * 1.409, 1.667, d], [0.131, 0.386, 0.462]);
        m.box_(indoor(0.49), rgb(0xb1b7c3), [s * 1.326, 1.606, d], [0.137, 0.354, 0.458]);
        m.box_(STEEL, STEEL_GREY, [s * 1.423, 1.455, d], [0.126, 0.585, 0.071]);
    }
}

// 두 단계에서 같은 문창을 통해 맞은편 문까지 보인다. 중경에도 승강대 쪽 내장만 남긴다.
// 내벽은 문을 비우고, 객실 칸막이는 통로를 비운다. 복층 계단에는 가짜 칸막이를 놓지 않는다.
fn middle_vestibules(m: &CoachMesh, car: Coach) {
    let bays = car.bays();
    let spans = if car.cab() {
        [[bays[0].ends[1], bays[1].ends[0]], [bays[1].ends[1], car.end()]]
    } else if car.double() {
        [[car.start(), -5.68], [5.68, car.end()]]
    } else {
        // 3·6호차의 앞 승강대는 좌석보다 먼저 화장실 외벽과 만난다.
        let front = if matches!(car.0, 3 | 6) { -6.309 } else { bays[0].ends[0] };
        [[car.start(), front], [bays[0].ends[1], car.end()]]
    };
    if car.double() {
        // 문창을 사선으로 보면 맞은편 외판보다 계단의 단면과 참이 먼저 보인다.
        stairs(m, false);
        for end in SIDES {
            let span = if end < 0. { [-5.68, -DOUBLE_END] } else { [DOUBLE_END, 5.68] };
            for s in SIDES {
                saloon::lining(m, car, s, span, [0.946, DOME - 0.27]);
                if car.folding(end) {
                    folded_seats(m, s, end * (car.end() - 0.925));
                }
            }
        }
    }
    for (z, [a, b]) in car.doors().into_iter().zip(spans) {
        m.sheet(indoor(0.43), VINYL, &top_at(ENTRY - 0.001), -1.5035, b, 1.5035, a, None);
        m.sheet(indoor(0.57), LINER, &top_at(3.4455), -1.492, a, 1.492, b, None);
        for s in SIDES {
            for span in [[a, z - DOOR / 2.], [z + DOOR / 2., b]] {
                saloon::lining(m, car, s, span, [ENTRY, 3.4455]);
            }
            if !car.double() {
                for end in [a, b] {
                    if end != car.start() && end != car.end() {
                        m.sheet(indoor(0.52), LINER, &flat_at(end), s * 0.453, ENTRY, s * 1.49, 3.41, None);
                    }
                }
            }
        }
    }
}

fn shell(car: Coach, view: View, lights: Lights) -> Shapes {
    let sh = Shell::new(view, lights);
    if car.cab() {
        front(&sh, car);
    }
    for s in SIDES {
        wall(&sh, car, s);
    }
    roof(&sh, car);
    underframe(&sh, car);
    let m = &sh.body;
    m.outdoors();
    if sh.near() {
        interior(&sh, car);
    } else if view == View::Mid {
        middle_vestibules(m, car);
    }
    if !sh.near() {
        for pivot in car.plan().bogies {
            m.box_(IRON, DIRT, [0., 0.529, pivot], [2.238, 0.566, AXLE + 0.448]);
            for k in SIDES {
                let z = pivot + k * AXLE / 2.;
                m.rod(IRON, MASK, [-0.952, RADIUS, z], [0.952, RADIUS, z], RADIUS, 8., RADIUS, true);
            }
        }
    }
    if view == View::Far && car.power() {
        let y = LINK * LIFT.sin();
        let knee = [0., BASE[1] + y, BASE[2] + LINK * LIFT.cos()];
        let top = [0., BASE[1] + 2. * y, BASE[2]];
        m.rod(IRON, DIRT, BASE, knee, 0.059, 5., 0.047, true);
        m.rod(IRON, DIRT, knee, top, 0.047, 5., 0.038, true);
        for s in SIDES {
            m.box_(STEEL, DIRT, [0., top[1] + 0.111, top[2] + s * 0.121], [1.663, 0.046, 0.056]);
            m.rod(IRON, STEEL_GREY, top, [s * 0.585, top[1] + 0.095, top[2]], 0.034, 5., 0.027, true);
            m.box_(IRON, DIRT, [s * 0.585, top[1] + 0.095, top[2]], [0.041, 0.04, 0.289]);
            for d in SIDES {
                m.rod(
                    STEEL,
                    DIRT,
                    [s * 0.807, top[1] + 0.111, top[2] + d * 0.121],
                    [s * 1.119, top[1] - 0.104, top[2] + d * 0.079],
                    0.022,
                    5.,
                    0.019,
                    true,
                );
            }
        }
    }
    sh.pack()
}
fn frame() -> Model {
    let mut model = Model::default();
    for _ in CARS {
        model.node(0, Matrix4::new());
    }
    model
}
fn root(model: &mut Model, c: Coach) -> usize {
    if c.plan().turned { model.node(c.0, posed(v3(0., 0., 0.), Euler::new(0., js::PI, 0.))) } else { c.0 }
}
fn distant(lights: Lights) -> Model {
    let mut model = frame();
    for i in 1..=8 {
        let c = Coach(i);
        let node = root(&mut model, c);
        attach(&mut model, &mut vec![], &shell(c, View::Far, lights), node, c.plan().turned, true);
    }
    model
}
pub(super) fn far(kit: &Surfaces) -> Model {
    super::furnish(kit);
    distant(RUNNING)
}
// 차 순서(0부터), 제어기 이름, 마디, 기준 자세, 기준 자세에 대한 변위.
// 의자·핸들과 바늘은 0~1, 역전기와 토글은 -1~1로 정규화한 게임용 입력이다.
pub(super) type Control = (usize, &'static str, usize, Matrix4, Motion);
pub(super) fn make_with_controls(kit: &Surfaces, lights: Lights) -> (Detail, Vec<Control>) {
    fittings(kit);
    guide::furnish(kit, lights.information);
    consist(lights)
}
fn consist(lights: Lights) -> (Detail, Vec<Control>) {
    let mut controls = Vec::with_capacity(30);
    let mut model = frame();
    let mut cars = Vec::with_capacity(8);
    let axle = wheel();
    let chassis = [truck(false), truck(true)];
    let front_glass = windscreen();
    let leaves = SIDES.map(|s| leaf(s, lights));
    for number in 1..=8 {
        let c = Coach(number);
        let spec = c.plan();
        let node = root(&mut model, c);
        let mut car = Car { turned: spec.turned, rear_plug: true, ..Car::default() };
        attach(&mut model, &mut car.near, &shell(c, View::Near, lights), node, car.turned, false);
        attach(&mut model, &mut car.middle, &shell(c, View::Mid, lights), node, car.turned, false);
        for pivot in spec.bogies {
            let child = movement(&mut model, &mut car, node, Part::Bogie, place([0., 0., pivot]), Motion::Turn([0., 1., 0.], 1.));
            attach(&mut model, &mut car.near, &chassis[(spec.driven > 0) as usize], child, car.turned, false);
            for s in SIDES {
                let spin = if spec.turned { 1. } else { -1. };
                let roller =
                    movement(&mut model, &mut car, child, Part::Wheels, place([0., RADIUS, s * AXLE / 2.]), Motion::Turn([1., 0., 0.], spin));
                attach(&mut model, &mut car.near, &axle, roller, car.turned, false);
            }
        }
        if c.cab() {
            attach_with_window(&mut model, &mut car.near, &front_glass, node, car.turned, false, WINDSCREEN);
            wipers(&mut model, &mut car, node);
            cab_controls(&mut model, &mut car, node, number - 1, lights.cab, &mut controls);
        }
        guide::install(&mut model, &mut car, node, c);
        if c.power() {
            collector(&mut model, &mut car, node);
        }
        let [front, rear] = c.doors();
        let first = [0, 1].map(|side| {
            let home = place([0., 0., front]);
            let first = model.node(node, home);
            // 두 문 모두 차의 좌우로 기록한다. 편성 방향은 Car::opened가 한 번만 바꾼다.
            let second =
                movement(&mut model, &mut car, node, Part::Door(side), place([0., 0., rear]), Motion::Slide([SIDES[side] * 0.075, 0., -0.97]));
            for door in [first, second] {
                for list in [&mut car.near, &mut car.middle] {
                    attach(&mut model, list, &leaves[side], door, car.turned, false);
                }
            }
            (first, home)
        });
        car.leaves = Some(first);
        cars.push(car);
    }
    (Detail { model, cars }, controls)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::HashMap, sync::Arc};

    #[test]
    fn plans_and_flights() {
        rig::check(&RIG, &[21., 20., 20., 20., 20., 20., 20., 21.]);
        assert_eq!(CARS.iter().map(CarPlan::length).sum::<f64>(), 162.);
        assert_eq!(CARS.iter().map(|p| p.driven).sum::<u8>(), 16);
        let mut total = 0;
        let mut fold = 0;
        for n in 1..=8 {
            let c = Coach(n);
            let count: usize =
                c.bays().iter().flat_map(|bay| 0..bay.rows).map(|r| SIDES.iter().map(|s| c.places(r, *s)).sum::<usize>()).sum::<usize>()
                    * if c.double() { 2 } else { 1 };
            assert_eq!(count, [40, 48, 30, 48, 48, 40, 48, 40][n - 1]);
            total += count;
            fold += SIDES.iter().filter(|s| c.folding(**s)).count() * 6;
            for s in SIDES {
                for [z, y, w, h] in windows(c, s) {
                    assert!(z - w / 2. > c.start() && z + w / 2. < c.end());
                    assert!(c.doors().iter().all(|d| (z - d).abs() > (w + DOOR) / 2.));
                    if c.double() && z.abs() < 5.68 {
                        assert!(y + h / 2. < DOME - 0.27);
                    }
                }
            }
        }
        assert_eq!(total, SPEC.seats.value as usize);
        assert_eq!(fold, 60);
        for (i, flight) in DECK[8..].chunks_exact(STEPS).enumerate() {
            let end = if i < 2 { 0 } else { 1 };
            assert_eq!(flight[0].y, DECK[i % 2].y);
            assert_eq!(flight[0].z[1 - end], DECK[i % 2].z[end]);
            assert!((flight.last().unwrap().z[end] - DECK[6 + end].z[1 - end]).abs() < 1e-6);
            for step in flight.windows(2) {
                assert!((step[0].z[end] - step[1].z[1 - end]).abs() < 1e-6);
                assert!((step[0].y[0] - step[1].y[0]).abs() < 0.18);
            }
        }
    }
    #[test]
    fn cab_vestibule_separates_three_and_seven_rows() {
        for i in [0, 7] {
            let car = Coach(i + 1);
            let [short, long] = car.bays() else { panic!("선두차 두 객실") };
            assert_eq!((short.rows, long.rows), (3, 7));
            assert!(short.ends[0] > -5.987);
            let [door, back] = car.doors();
            assert!(short.ends[1] < door - DOOR / 2. && long.ends[0] > door + DOOR / 2.);
            assert!(long.ends[1] < back - DOOR / 2.);
            assert_eq!(ROOMS[i].floors[1], platform(door));
            assert_eq!(ROOMS[i].floors[2], platform(back));
            for bay in [short, long] {
                let [lo, hi] = bay.ends;
                for s in SIDES {
                    let panes = windows(car, s).into_iter().filter(|p| p[0] > lo && p[0] < hi).collect::<Vec<_>>();
                    assert_eq!(panes.len(), bay.rows.div_ceil(2));
                    assert!(panes.iter().all(|[z, _, w, _]| z - w * 0.5 > lo && z + w * 0.5 < hi));
                    for r in 0..bay.rows {
                        let row = bay.first + PITCH * r as f64;
                        assert!(panes.iter().any(|[z, _, w, _]| (z - row).abs() < w * 0.5));
                        assert!(row - 0.459 > lo && row + 0.459 < hi);
                    }
                }
            }
            // 열려도 두 문짝은 각각 객실 쪽으로 움직이며 서로 닿지 않는다.
            assert!(door + 0.97 + DOOR / 2. < back - 0.97 - DOOR / 2.);
            assert!(door - DOOR / 2. > short.ends[1]);
        }
    }
    fn surface_z(x: f64, y: f64, offset: f64) -> f64 {
        let (mut lo, mut hi) = (-1., 1.);
        for _ in 0..20 {
            let u = (lo + hi) * 0.5;
            if nose(u, y, offset)[0] < x {
                lo = u;
            } else {
                hi = u;
            }
        }
        nose((lo + hi) * 0.5, y, offset)[2]
    }
    #[test]
    fn cab_sightline_and_wiper_sweep() {
        let sill = WINDSHIELD_Y[0];
        for [eye, height, z] in CAB.eyes {
            let front = surface_z(eye, sill, -0.018);
            for [_, h, d] in hood_section(eye) {
                let visible = mix(height, sill, (z - d) / (z - front));
                assert!(visible > h + 0.005, "차광판 침범 {eye} {d}");
            }
        }
        for s in SIDES {
            let (pivot, motion, blade) = wiper(s);
            let joint = Joint { part: Part::Wiper, node: 0, home: place(pivot), motion };
            let Motion::Turn(axis, angle) = motion else { panic!() };
            assert_eq!(angle, 1.128);
            assert_eq!(pivot, nose(s * 0.135, 1.986, 0.060));
            for i in 0..=32 {
                let e = joint.at(i as f64 / 32.).elements;
                for j in 0..3 {
                    let end: f64 = (0..3).map(|k| axis[k] * 0.068 * e[j + 4 * k]).sum();
                    assert!((end - axis[j] * 0.068).abs() < 1e-7);
                }
                for edge in blade.windows(2) {
                    for p in 0..=8 {
                        let [a, b, c]: V = std::array::from_fn(|j| mix(edge[0][j], edge[1][j], p as f64 / 8.));
                        let [x, y, z]: V = std::array::from_fn(|j| a * e[j] + b * e[j + 4] + c * e[j + 8] + e[j + 12]);
                        let r = if y < sill { 0. } else { -0.018 };
                        let gap = surface_z(x, y, r) - z;
                        assert!((0.02..0.08).contains(&gap), "와이퍼 {s} {i} {gap}");
                        let bead = (surface_z(x, sill, 0.) - z).hypot(y - sill);
                        assert!(bead > 0.017 + 0.011, "와이퍼와 앞유리 하단 몰딩 접촉");
                    }
                }
            }
        }
    }
    #[test]
    fn handles_clear_the_bottom_edge_of_the_instruments() {
        let [_, h, z] = CAB.eyes[0];
        for s in SIDES {
            let [_, _, [_, bottom, face], _] = CAB.screens[if s < 0. { 0 } else { 2 }].corners;
            for j in 0..=64 {
                let (sn, cs) = (-s * LEVER_ANGLE * j as f64 / 64.).sin_cos();
                // 손잡이 원의 위쪽과 먼 쪽을 동시에 적용한 보수적인 외접 사각형.
                let at = LEVER_Z + LEVER_HEIGHT * sn - 0.029;
                let limit = mix(h, bottom, (z - at) / (z - face));
                assert!(limit > LEVER_Y + LEVER_HEIGHT * cs + 0.029 + 0.006);
            }
        }
    }
    #[test]
    fn deck_clearances() {
        for (floor, ceiling) in [(LOW, 2.217), (HIGH, 4.252)] {
            assert!(ceiling - LINTEL - floor >= 1.9);
        }
        for (flight, steps) in DECK[8..].chunks_exact(STEPS).enumerate() {
            let approach = DECK[flight % 2];
            assert!(DOUBLE_PORTAL - 0.12 > approach.x[1]);
            let landing = DECK[6 + flight / 2];
            assert!(STAIR_RAIL + 0.022 < landing.z[1 - flight / 2].abs());
            for t in steps {
                let [l, r] = t.x.map(f64::abs);
                let [a, b] = t.z.map(f64::abs);
                if a.max(b) > STAIR_CORE {
                    assert!(l.min(r) > 0.406 + 0.022);
                }
                assert!(l.max(r) < 1.334 - 0.023);
            }
        }
    }
    #[test]
    fn gangway_covers_all_seven_gaps_after_reversal() {
        let toward_eight = |car: Coach| if car.plan().turned { -1. } else { 1. };
        for i in 1..8 {
            let (a, b) = (Coach(i), Coach(i + 1));
            let ends = [(a, toward_eight(a)), (b, -toward_eight(b))];
            let [[p, q], [r, t]] = ends.map(|(car, end)| guard_centers(car, end));
            for pair in [r, p, t, q].windows(2) {
                assert!(pair[1] - pair[0] > GUARD_HEIGHT + 0.09);
            }
            for (car, end) in ends {
                assert!(end > 0. || !car.cab());
                for view in [View::Near, View::Mid, View::Far] {
                    let sh = Shell::new(view, RUNNING);
                    outer_gangway(&sh, car, end);
                    let g = sh.pack().body;
                    let near = view == View::Near;
                    assert_eq!(g.indices.len() / 3, if near { 212 } else { 22 });
                    let mut crown = false;
                    let mut toes = [false; 2];
                    for v in &g.vertices {
                        let [x, y, z] = v.position.map(f64::from);
                        let d = z * end - car.end();
                        assert!(d > -0.013 && d < 0.25);
                        assert!(x.abs() >= 0.85 && x.abs() < 1.57 && y > 0.948 && y <= ROOF);
                        if d > 0.246 {
                            crown |= y > ROOF - 0.08;
                            if y < 0.95 && x.abs() > 1.48 {
                                toes[usize::from(x > 0.)] = true;
                            }
                        }
                    }
                    assert!(crown && toes == [true, true]);
                    for s in SIDES {
                        for center in guard_centers(car, end) {
                            assert_eq!(
                                g.vertices.iter().any(|v| {
                                    let [x, y, z] = v.position.map(f64::from);
                                    x * s > 1.55 && (y - center).abs() < GUARD_HEIGHT / 2. && (z * end - car.end() - 0.2).abs() < 1e-5
                                }),
                                near
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn nose_hoses_reach_their_sockets_and_clear_the_coupling_plane() {
        let [short, long] = nose_hoses();
        assert_eq!(short[0], nose(INNER_PORT, PORT_Y, 0.086));
        assert_eq!(short[10], nose(OUTER_PORT, PORT_Y, 0.063));
        assert_eq!(long[10], nose(-INNER_PORT, PORT_Y, 0.086));
        assert!(short.iter().all(|p| p[0] > 0.8));
        assert!(long.iter().all(|p| p[0] < 0.));
        let sh = Shell::new(View::Near, RUNNING);
        for s in SIDES {
            skirt_fittings(&sh.body, s);
        }
        let mounts = sh.pack().body;
        for tip in [short[0], short[10], long[10]] {
            assert!(mounts.vertices.iter().any(|v| (0..3).all(|k| (f64::from(v.position[k]) - tip[k]).abs() < 1e-6)));
        }
        for (path, radius) in [(short, 0.024), (long, 0.039)] {
            for [x, y, z] in path {
                assert!(x.abs() + radius < 1.25 && y - radius > 0.14);
                assert!(z - radius > CARS[0].faces[0] && -z + radius < CARS[7].faces[1]);
            }
        }
    }

    #[test]
    fn double_deck_door_views_keep_the_steps_and_the_opposite_lining() {
        for car in [Coach(4), Coach(5)] {
            let mid = Shell::new(View::Mid, RUNNING);
            middle_vestibules(&mid.body, car);
            let body = mid.pack().body;
            let has = |x: f64, y: f64, z: f64| {
                body.vertices.iter().any(|v| {
                    let [a, b, c] = v.position.map(f64::from);
                    (a - x).abs() < 1e-5 && (b - y).abs() < 1e-5 && (c - z).abs() < 1e-5
                })
            };
            // 복층차 양쪽 승강대에서 안감보다 먼저 보이는 세 좌석의 상단 모서리.
            for end in SIDES {
                for s in SIDES {
                    for i in -1..=1 {
                        let z = end * 8.825 + i as f64 * 0.493;
                        assert!(has(s * 1.3435, 1.860, z + end * 0.231));
                        assert!(has(s * 1.2575, 1.783, z + end * 0.229));
                    }
                }
            }
            // 문창에서 대각선으로 보이는 디딤판과 수직 단차가 실제 보행 높이에 맞아야 한다.
            for (i, flight) in DECK[8..].chunks_exact(STEPS).enumerate() {
                let end: f64 = if i < 2 { -1. } else { 1. };
                let x = 1.487 * if i % 2 == 1 { -end } else { end };
                for (j, step) in flight.iter().enumerate() {
                    let z = step.z[usize::from(end > 0.)];
                    assert!(has(x, step.y[0], z));
                    assert!(has(x, flight.get(j + 1).map_or(ENTRY, |next| next.y[0]), z));
                }
                assert!(has(x.signum() * (HALF - 0.072), 0.946, end * 5.68));
            }
        }
    }

    #[test]
    fn middle_vestibules_leave_both_doorways_open() {
        for car in (1..=8).map(Coach) {
            let sh = Shell::new(View::Mid, RUNNING);
            middle_vestibules(&sh.body, car);
            let body = sh.pack().body;
            for z in car.doors() {
                let mut floor = false;
                let mut ceiling = false;
                for tri in body.indices.chunks_exact(3) {
                    let p = [0, 1, 2].map(|i| body.vertices[tri[i] as usize].position.map(f64::from));
                    if p.iter().all(|v| v[2] <= z - DOOR / 2. + 1e-5) || p.iter().all(|v| v[2] >= z + DOOR / 2. - 1e-5) {
                        continue;
                    }
                    let low = p.iter().all(|v| v[1] < ENTRY);
                    let high = p.iter().all(|v| v[1] > DOOR_TOP);
                    assert!(low || high, "승강문 안쪽을 가리는 면 {} {z} {p:?}", car.0);
                    floor |= low;
                    ceiling |= high;
                }
                assert!(floor && ceiling);
            }
        }
    }

    #[test]
    fn single_reading_light_and_riser_fit_their_openings() {
        for side in SIDES {
            let sh = Shell::new(View::Near, RUNNING);
            reading_lamps(&sh.body, side, 1.598, 0., 1);
            let body = sh.pack().body;
            assert_eq!(body.vertices.iter().filter(|p| p.finish[2] > 0).count(), 24);
            let door = leaf(side, RUNNING);
            for p in &door.body.vertices {
                let [x, y, z] = p.position.map(f64::from);
                assert!(y > ENTRY - 0.001 && y < DOOR_TOP + 0.001);
                assert!(x * side + 0.075 >= 1.5769 && z.abs() < DOOR * 0.5);
            }
            assert!(!door.glass.vertices.is_empty());
            for p in &door.glass.vertices {
                let [x, y, z] = p.position.map(f64::from);
                assert!((x * side - 1.541).abs() < 1e-6 && z.abs() < 0.234 && (y - 2.316).abs() < 0.353);
            }
        }
    }
    /// 간단한 모형도 객실 창과 승강문 창에 불빛이 비친다. 등을 끄면 어두운 유리와 같고, 그리는 묶음은 갈라지지 않는다.
    #[test]
    fn distant_windows_know_that_the_saloon_is_lit() {
        for car in [Coach(1), Coach(4), Coach(6)] {
            for view in [View::Near, View::Mid, View::Far] {
                for saloon in [true, false] {
                    let mut g = shell(car, view, Lights { saloon, ..RUNNING }).body;
                    let panes = g.vertices.iter().filter(|v| v.finish[3] == 34).count();
                    assert_eq!(panes > 0, saloon && view != View::Near, "{}", car.0);
                    let glass = |f: Finish| crate::train::geometry::finish_bytes(f);
                    for lit in [LIT_GLASS, SMALL_GLASS, DOOR_GLASS] {
                        assert_eq!(glass(dark_room(lit)), glass(GLASS));
                    }
                    let g = Arc::make_mut(&mut g);
                    g.vertices.iter_mut().for_each(crate::model::CoachVertex::expose);
                    assert!(g.vertices.iter().filter(|v| v.finish[3] == 34).all(|v| v.finish[2] > 0 && v.outside()));
                }
            }
        }
    }
    #[test]
    fn saloon_ceiling_preserves_the_slab_and_deck_finishes() {
        let mut roughness = Vec::new();
        for (floor, ceiling, half) in [(LOW, 2.217, 1.497), (ENTRY, 3.41, 1.497), (HIGH, 4.252, 1.404)] {
            for on in [true, false] {
                let sh = Shell::new(View::Near, Lights { saloon: on, ..RUNNING });
                ceiling_panel(&sh.body, saloon_finish(floor), LINER, half, ceiling, -3.81, 3.81);
                let g = sh.pack().body;
                assert_eq!(g.indices.len(), 42 * 3);
                let top = g.vertices.iter().filter(|v| v.normal[1] > 0);
                assert_eq!(top.clone().count(), 4);
                for v in top {
                    assert!((f64::from(v.position[1]) - ceiling - 0.0635).abs() < 1e-6);
                }
                let underside = g.vertices.iter().filter(|v| v.normal[1] < 0);
                assert_eq!(underside.clone().count(), 64);
                for x in [-half, -0.695, 0., 0.695, half] {
                    assert!(underside.clone().any(|v| (f64::from(v.position[0]) - x).abs() < 1e-6));
                }
                if on {
                    roughness.push(underside.clone().next().unwrap().finish[0]);
                }
                for v in underside {
                    assert!((f64::from(v.position[1]) - ceiling - 0.0005).abs() < 1e-6);
                    assert_eq!(v.finish[2] > 0, on);
                }
            }
        }
        assert!(roughness[0] > roughness[1] && roughness[1] > roughness[2]);
    }
    #[test]
    fn saloon_seat_envelope_and_paired_lenses() {
        assert!(ARM_X[2] - ARM_WIDTH / 2. > 0.33);
        assert!(ARM_X[0] + ARM_WIDTH / 2. < HALF - 0.072);
        for f in SIDES {
            for (i, x) in SEAT_X.into_iter().enumerate() {
                assert!(((ARM_X[i] + ARM_X[i + 1]) / 2. - x).abs() < 1e-9);
                let sh = Shell::new(View::Near, RUNNING);
                upholstered_seat(&sh.body, [x, 0., 0.], f, CLOTH, if i == 0 { 1. } else { -1. });
                let g = sh.pack().body;
                assert_eq!(g.indices.len() / 3, 212);
                for v in &g.vertices {
                    let [u, h, z] = v.position.map(f64::from);
                    assert!(u > ARM_X[i + 1] && u < ARM_X[i]);
                    assert!((-1e-6..1.24).contains(&h) && z.abs() < PITCH / 2.);
                }
            }
            for on in [true, false] {
                let sh = Shell::new(View::Near, Lights { saloon: on, ..RUNNING });
                reading_lamps(&sh.body, f, 1.598, 0., 2);
                let g = sh.pack().body;
                assert_eq!(g.indices.len() / 3, 56);
                for s in SIDES {
                    let mut lit = g.vertices.iter().filter(|v| v.finish[2] > 0 && (f64::from(v.position[0]) * f - 1.1815) * s > 0.);
                    assert_eq!(lit.clone().count(), if on { 24 } else { 0 });
                    assert!(lit.all(|v| v.normal[1] < 0));
                }
            }
        }
    }

    #[test]
    fn shoulder_bands_follow_the_roof_without_crossing() {
        assert_eq!(BAND_PAINT, [LIME, YELLOW, FOREST]);
        let last = *SHOULDER.last().unwrap();
        for j in 0..3 {
            for k in 0..=1 {
                let [u, y] = shoulder_at(last, j, k as f64);
                assert_eq!(u, 1.);
                assert!((y - BAND_Y[j + k]).abs() < 1e-9);
            }
            // (u, y) 도장면의 네 모서리에서 감기는 방향이 바뀌면 띠가 접힌다.
            for pair in SHOULDER.windows(2) {
                let q = [shoulder_at(pair[0], j, 0.), shoulder_at(pair[0], j, 1.), shoulder_at(pair[1], j, 1.), shoulder_at(pair[1], j, 0.)];
                for i in 0..4 {
                    let [u, y] = q[i];
                    let [a, b] = q[(i + 1) % 4];
                    let [c, d] = q[(i + 3) % 4];
                    assert!((a - u) * (d - y) - (b - y) * (c - u) > 0., "띠 {j} {q:?}");
                }
            }
        }
    }
    #[test]
    fn windscreen_only_shows_the_inner_face_to_the_driver() {
        use crate::train::intercity::{cross, minus};
        let kit = Surfaces::default();
        glass_surfaces(&kit);
        for (key, side, opacity) in [(WINDOW, Side::Front, 0.57), (WINDSCREEN, Side::Front, 0.84), (INSIDE_GLASS, Side::Back, 0.11)] {
            let m = kit.material(key);
            assert_eq!(m.side, side);
            assert_eq!(m.opacity, opacity);
            assert!(m.transparent && !m.depth_write);
        }
        let front = windscreen();
        let g = &front.glass;
        assert_eq!(g.indices.len(), 2 * (WINDSHIELD_Y.len() - 1) * NEAR_COLUMNS * 6);
        for triangle in g.indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|i| g.vertices[triangle[i] as usize].position.map(f64::from));
            let n = cross(minus(b, a), minus(c, a));
            for eye in CAB.eyes {
                let to_eye = minus(eye, a);
                assert!((0..3).map(|k| n[k] * to_eye[k]).sum::<f64>() < 0.);
            }
        }
    }
    #[test]
    fn independent_lights() {
        // 실내에서 전면·측면의 높은 불투명도 재질이 뒤집혀 보이지 않게 면 방향을 검사한다.
        let check_glass = |shape: &Shapes| {
            assert!(!shape.glass.vertices.is_empty());
            for v in &shape.glass.vertices {
                let [x, _, z] = v.position.map(f64::from);
                let [nx, _, nz, _] = v.normal.map(f64::from);
                assert!(x * nx + (z - JOINT).min(0.) * nz > 0., "유리 방향 {x} {z} {nx} {nz}");
            }
        };
        check_glass(&windscreen());
        for s in SIDES {
            check_glass(&leaf(s, RUNNING));
        }
        for i in 0..CARS.len() {
            let [x, y, w, h] = seat_rect(i);
            assert!(x >= 264. && y >= 416. && x + w < 0.91 * 512. && y + h <= 512.);
        }
        // 각 회로 하나만 끈 선두차를 만들고 GPU로 넘기는 발광값과 인쇄면을 직접 비교한다.
        let inspect = |lights: Lights| {
            let built = shell(Coach(1), View::Near, lights);
            check_glass(&built);
            let mut active = [0; 6];
            for v in &built.body.vertices {
                let [_, _, glow, kind] = v.finish;
                match (kind, glow) {
                    (2, 1..) => active[0] += 1,
                    (3, 1..) => active[1] += 1,
                    (4, 53) => active[2] += 1,
                    (1, 46) => active[3] += 1,
                    (1, 28) => active[4] += 1,
                    (4, 40) if v.position[2] > -5.95 => active[5] += 1,
                    _ => {}
                }
            }
            let blank = built.text.vertices.iter().filter(|v| v.uv[0] > 0.91 && v.uv[1] < 0.1).count();
            (active, blank, built.body.indices.len() + built.glass.indices.len() + built.text.indices.len())
        };
        let (normal, blank, indices) = inspect(RUNNING);
        // 객실의 화면과 그림판은 따로 그린다(`guide`). 선두차의 차체에는 안내 회로가 켜는 면이 없다.
        assert!(normal[..5].iter().all(|n| *n > 0) && normal[5] == 0);
        assert_eq!(blank, 0);
        let choices = [
            Lights { front: false, ..RUNNING },
            Lights { tail: false, ..RUNNING },
            Lights { markers: false, ..RUNNING },
            Lights { saloon: false, ..RUNNING },
            Lights { cab: false, ..RUNNING },
            Lights { information: false, ..RUNNING },
        ];
        for (k, l) in choices.into_iter().enumerate() {
            let (active, blank, size) = inspect(l);
            let mut expected = normal;
            expected[k] = 0;
            assert_eq!(active, expected, "회로 {k}");
            assert_eq!(blank, if k == 5 { 4 * (SIGN_SLICES + 2) } else { 0 });
            assert_eq!(size, indices);
        }
    }
    fn check_controls(set: &Detail, controls: &[Control]) {
        const NAMES: [&str; 14] = [
            "throttle",
            "brake",
            "reverser",
            "speed",
            "pressure_main",
            "pressure_brake",
            "wiper_left",
            "wiper_right",
            "switch_headlights",
            "switch_wiper",
            "horn",
            "emergency",
            "pedal",
            "seat",
        ];
        assert_eq!(controls.len(), 2 * NAMES.len());
        for i in [0, 7] {
            let car = &set.cars[i];
            let root = set.model.draws[car.near[0]].node;
            let mut nodes = std::collections::HashSet::new();
            for name in NAMES {
                let &(_, _, node, home, motion) = controls.iter().find(|(j, k, ..)| *j == i && *k == name).unwrap();
                assert!(nodes.insert(node));
                assert_eq!(set.model.nodes[node].parent, Some(root));
                assert_eq!(set.model.nodes[node].local, home);
                assert!(car.near.iter().any(|d| set.model.draws[*d].node == node));
                assert_eq!(car.middle.iter().any(|d| set.model.draws[*d].node == node), name.starts_with("wiper"));
                if name.starts_with("wiper") {
                    assert!(car.joints().iter().any(|j| j.node == node && j.part == Part::Wiper && j.home == home && j.motion == motion));
                }
                let mut transform = Matrix4::new();
                match motion {
                    Motion::Turn(axis, angle) => {
                        assert!((axis.iter().map(|c| c * c).sum::<f64>() - 1.).abs() < 1e-6);
                        transform.make_rotation_axis(v3(axis[0], axis[1], axis[2]), angle);
                    }
                    Motion::Slide([a, b, c]) => {
                        transform.make_translation(a, b, c);
                    }
                }
                let end = *Matrix4::new().multiply_matrices(home, transform);
                assert_ne!(home, end);
                assert!(end.elements.iter().all(|v| v.is_finite()));
                if matches!(motion, Motion::Turn(..)) {
                    assert_eq!(home.elements[12..15], end.elements[12..15]);
                }
                if name == "seat" {
                    assert!(end.elements[14] > home.elements[14]);
                    assert!(home.elements[14] - SEAT_BASE / 2. > CHAIR_Z + STOPS[0] + 0.0225);
                    assert!(end.elements[14] + SEAT_BASE / 2. < CHAIR_Z + STOPS[1] - 0.0225);
                }
                if matches!(name, "throttle" | "brake") {
                    let (side, count) = if name == "brake" { (-1., 7) } else { (1., 4) };
                    let Motion::Turn([a, b, c], angle) = motion else { panic!() };
                    for i in 0..=count {
                        let amount = i as f64 / count as f64;
                        let mut delta = Matrix4::new();
                        delta.make_rotation_axis(v3(a, b, c), angle * amount);
                        let matrix = *Matrix4::new().multiply_matrices(home, delta);
                        let knob = matrix.elements[14] + matrix.elements[6] * LEVER_HEIGHT;
                        assert!((knob - notch_z(side, amount)).abs() < 1e-6);
                    }
                }
                if name.starts_with("pressure_") {
                    let [x, _, z] = CAB.eyes[0];
                    let [cx, cy, cz] = pressure_origin(if name == "pressure_main" { -1. } else { 1. });
                    assert_eq!(home.elements[12..15], [cx, cy, cz]);
                    let yaw = home.elements[8].atan2(home.elements[10]);
                    assert!((yaw - (x - cx).atan2(z - cz)).abs() < 25f64.to_radians());
                }
                if name == "speed" {
                    let [a, b, _, d] = CAB.screens[1].corners;
                    assert!((home.elements[12] - (a[0] + b[0]) * 0.5).abs() < 1e-6);
                    assert!((home.elements[13] - mix(a[1], d[1], 0.51)).abs() < 1e-6);
                    assert!((home.elements[14] - mix(a[2], d[2], 0.51) - 0.009).abs() < 1e-6);
                }
            }
        }
    }
    #[test]
    fn orientation_motion_and_budget() {
        let (set, controls) = consist(RUNNING);
        check_controls(&set, &controls);
        let far = distant(RUNNING);
        let mut bytes = HashMap::new();
        assert_eq!(far.draws.len(), 8);
        for (i, car) in set.cars.iter().enumerate() {
            let c = Coach(i + 1);
            assert_eq!(car.turned, i >= 4);
            let root = set.model.draws[car.near[0]].node;
            let panes = car.near.iter().map(|i| &set.model.draws[*i]);
            assert_eq!(panes.clone().filter(|d| d.material == WINDSCREEN).count(), usize::from(c.cab()));
            if c.cab() {
                let pane = panes.clone().find(|d| d.material == WINDSCREEN).unwrap();
                assert_eq!(pane.node, root);
                let Shape::Coach(outer) = &pane.shape else { panic!() };
                assert!(
                    panes
                        .filter(|d| d.material == INSIDE_GLASS && d.node == root)
                        .any(|d| matches!(&d.shape, Shape::Coach(inner) if Arc::ptr_eq(outer, inner)))
                );
            }
            let f = far.draws[i].node;
            assert_eq!(set.model.world(root), far.world(f));
            assert_eq!(set.model.nodes[i + 1].parent, Some(0));
            assert_eq!(if car.turned { far.nodes[f].parent.unwrap() } else { f }, i + 1);
            assert!(car.near.iter().all(|d| !car.middle.contains(d)));
            let count = |p| car.joints().iter().filter(|j| j.part == p).count();
            assert_eq!(count(Part::Bogie), 2);
            assert_eq!(count(Part::Wheels), 4);
            assert_eq!(count(Part::Pantograph), if c.power() { 3 } else { 0 });
            assert_eq!(count(Part::Wiper), if c.cab() { 2 } else { 0 });
            for j in car.joints() {
                assert_eq!(j.at(0.), j.home);
                assert_ne!(j.at(1.), j.home);
                if j.part == Part::Wheels {
                    assert_eq!(j.motion, Motion::Turn([1., 0., 0.], if car.turned { 1. } else { -1. }));
                }
            }
            assert!(car.rear_plug);
            for d in 0..2 {
                let mut open = [0., 0.];
                open[d] = 1.;
                let k = if car.turned { 1 - d } else { d };
                let opened: HashMap<_, _> = car.opened(open).collect();
                let first = car.doors([0., 0.]).unwrap();
                let rear = |side| car.joints().iter().find(|j| j.part == Part::Door(side)).unwrap();
                let a = &opened[&first[k].0];
                let b = &opened[&rear(k).node];
                // 마디와 도형은 같고 보이기 전환용 그리기 번호만 다르다.
                for door in [first[k].0, rear(k).node] {
                    for key in [BODY[car.turned as usize], WINDOW, INSIDE_GLASS] {
                        let matching = |list: &[usize]| {
                            let mut found = list.iter().copied().filter(|&j| {
                                let draw = &set.model.draws[j];
                                draw.node == door && draw.material == key
                            });
                            let i = found.next().unwrap();
                            assert!(found.next().is_none());
                            i
                        };
                        let [a, b] = [&car.near, &car.middle].map(|ids| matching(ids));
                        let (Shape::Coach(near), Shape::Coach(mid)) = (&set.model.draws[a].shape, &set.model.draws[b].shape) else {
                            panic!();
                        };
                        assert!(Arc::ptr_eq(near, mid));
                    }
                }
                assert!((a.elements[14] - c.doors()[0] - 0.97).abs() < 1e-6);
                assert!((b.elements[14] - c.doors()[1] + 0.97).abs() < 1e-6);
                for door in [a, b] {
                    let offset = set.model.world(root).elements[0] * door.elements[12];
                    assert!((offset - SIDES[d] * 0.075).abs() < 1e-6);
                }
                assert_eq!(opened[&first[1 - k].0], first[1 - k].1);
                assert_eq!(opened[&rear(1 - k).node], rear(1 - k).home);
                for t in [0., 0.14, 0.175, 0.18, 0.22, 0.5, 0.95] {
                    open[d] = t;
                    let pose: HashMap<_, _> = car.opened(open).collect();
                    let a = &pose[&first[k].0].elements;
                    let b = &pose[&rear(k).node].elements;
                    let delta = a[14] - c.doors()[0];
                    let x = b[12] * SIDES[k];
                    assert!((x - a[12] * SIDES[k]).abs() < 1e-7);
                    assert!((c.doors()[1] - b[14] - delta).abs() < 1e-7);
                    assert_eq!(pose[&rear(1 - k).node], rear(1 - k).home);
                    if t <= 0.14 {
                        assert!(delta.abs() < 1e-7);
                    }
                    if t >= 0.22 {
                        assert!((x - 0.075).abs() < 1e-7);
                    }
                    // 설주 바깥면과 겹치는 길이에 도달할 때 발끝 막음판도 밖에 있어야 한다.
                    if delta >= 0.006 {
                        assert!(1.5095 + x > 1.568);
                    }
                    if delta >= 0.2 {
                        assert!(1.502 + x > 1.568);
                    }
                }
            }
            for (model, draws, cap) in
                [(&set.model, car.near.as_slice(), 170_000), (&set.model, car.middle.as_slice(), 9_000), (&far, &[i][..], 9_000)]
            {
                let mut tris = 0;
                for d in draws {
                    let draw = &model.draws[*d];
                    let Shape::Coach(g) = &draw.shape else { panic!() };
                    tris += g.indices.len() / 3;
                    bytes.insert(Arc::as_ptr(g), g.vertices.len() * std::mem::size_of::<crate::model::CoachVertex>() + g.indices.len() * 4);
                    let m = model.world(draw.node).elements;
                    for v in &g.vertices {
                        let [x, y, z] = v.position.map(f64::from);
                        let p = |k: usize| x * m[k] + y * m[4 + k] + z * m[8 + k] + m[12 + k];
                        assert!(
                            p(0).abs() < 1.68 && p(1) > -0.05 && p(1) < 5.65 && p(2).abs() < c.plan().faces[1] + 0.005,
                            "{i} {d} {:?}",
                            [p(0), p(1), p(2)]
                        );
                    }
                }
                println!("368000 {}호차 {tris} triangles", i + 1);
                assert!(tris < cap, "{} {tris}/{cap}", i + 1);
            }
        }
        let total = bytes.values().sum::<usize>();
        println!("368000 {total} bytes");
        assert!(total < 40_000_000, "{total}");
    }
}

// 실내는 조명과 표시기 발광을 구분한다. 고정식 의자는 공통 착석 위치와 방향을 따른다.
const LINER: f64 = rgb(0xd4d8d7);
const VINYL: f64 = rgb(0x888a8c);
const TEAL: f64 = rgb(0x9bb7ba);
const CLOTH: f64 = rgb(0x1c386b);
const LIGHT: Finish = indoor(1.43);
const CAB_LIGHT: Finish = indoor(0.88);
const INFORMATION: Finish = finish(0.29, 0.08, 1.24, 4.);
fn interior(sh: &Shell, car: Coach) {
    let m = &sh.body;
    let base = |lo: f64, hi: f64| {
        m.box_(indoor(0.43), VINYL, [0., ENTRY - 0.004, (lo + hi) * 0.5], [3.007, 0.006, hi - lo]);
        m.box_(indoor(0.57), LINER, [0., 3.471, (lo + hi) * 0.5], [2.984, 0.051, hi - lo]);
        for s in SIDES {
            m.box_(LIGHT, rgb(0xfff9e9), [s * 0.77, 3.429, (lo + hi) * 0.5], [0.125, 0.034, hi - lo - 0.091]);
        }
    };
    if car.double() {
        base(car.start(), -5.68);
        base(5.68, car.end());
        stairs(m, true);
        saloon(car, m, LOW, 2.217);
        saloon(car, m, HIGH, 4.252);
    } else {
        base(car.start(), car.end());
        saloon(car, m, ENTRY, 3.41);
        if car.cab() {
            // 운전실 신호 화면은 안내기와 전원을 공유하지 않는다.
            let saved = m.surface.get();
            m.surface.set(if sh.lights.cab { None } else { Some(dark_both) });
            cab(sh);
            m.surface.set(saved);
        }
    }
    for end in SIDES {
        if end < 0. && !car.folding(end) {
            continue;
        }
        let z = end * (car.end() - 0.925);
        for s in SIDES {
            if car.cab() {
                // 1·8호차 4대씩 걸 수 있는 수직 거치대와 하부 타이어 홈.
                for offset in [-0.37, 0.37] {
                    m.box_(STEEL, STEEL_GREY, [s * 1.416, 2.139, z + offset], [0.089, 1.838, 0.139]);
                    for d in SIDES {
                        m.box_(STEEL, SILVER, [s * 1.354, 2.15, z + offset + d * 0.083], [0.11, 1.787, 0.027]);
                    }
                    m.tube(
                        STEEL,
                        EDGE,
                        &[
                            [s * 1.422, 2.992, z + offset],
                            [s * 1.175, 2.931, z + offset],
                            [s * 1.155, 2.848, z + offset],
                            [s * 1.218, 2.816, z + offset],
                        ],
                        0.019,
                        6.,
                        false,
                    );
                    m.box_(STEEL, STEEL_GREY, [s * 1.242, 1.209, z + offset], [0.448, 0.089, 0.169]);
                }
            } else {
                folded_seats(m, s, z);
            }
        }
    }
    if car.0 == 3 {
        // 휠체어 고정부와 낮은 손잡이.
        for s in SIDES {
            m.box_(STEEL, STEEL_GREY, [0.954 + s * 0.305, ENTRY + 0.009, -2.381], [0.063, 0.018, 0.961]);
        }
        m.rod(STEEL, SILVER, [1.401, ENTRY + 0.632, -2.926], [1.401, ENTRY + 0.632, -1.956], 0.021, 7., 0.021, true);
    }
    if matches!(car.0, 3 | 6) {
        // 승강대와 좌석 사이의 화장실 외벽. 통로 반대쪽은 수유실 또는 자판기.
        let (a, b) = (-6.309, car.bays()[0].ends[0]);
        for s in SIDES {
            let len = if car.0 == 3 && s > 0. { 1.125 } else { b - a - 0.034 };
            let z = a + len / 2.;
            m.box_(indoor(0.46), LINER, [s * 0.978, 2.273, z], [1.028, 2.218, len]);
            let at = side_at(s * 0.457);
            if len > 1.5 {
                m.ring(IRON, STEEL_GREY, &at, z, 2.168, 0.93, 1.981, 0.044, 0.022);
                m.box_(STEEL, SILVER, [s * 0.409, 2.064, z + 0.367], [0.068, 0.315, 0.041]);
                m.box_(INFORMATION, rgb(0x79dfb3), [s * 0.442, 2.906, z], [0.029, 0.121, 0.268]);
            } else {
                m.sheet(IRON, MASK, &at, z - 0.48, 1.439, z + 0.48, 2.949, None);
                m.box_(STEEL, STEEL_GREY, [s * 0.442, 1.701, z], [0.042, 0.188, 0.705]);
            }
        }
    }
    saloon::draw(sh, car);
    guide::frames(m, car);
}
fn stairs(m: &CoachMesh, detailed: bool) {
    for s in SIDES {
        m.box_(indoor(0.34), VINYL, [0., ENTRY - 0.003, s * 5.455], [2.98, 0.006, 0.45]);
    }
    // 보행표와 같은 높이의 단판을 부채꼴로 벌린다. 난간은 중앙 벽 모서리를 따라 돈다.
    for (f, step) in DECK[8..].chunks_exact(STEPS).enumerate() {
        let end = if f < 2 { -1. } else { 1. };
        let up = f % 2 == 1;
        let s = if up { -end } else { end };
        let mut rail = vec![];
        for (i, t) in step.iter().enumerate() {
            let [a, b] = t.z.map(f64::abs);
            let (z0, z1) = (a.min(b), a.max(b));
            let h = t.y[0];
            // 보행표 안은 직선인 단판. 곡선은 중앙 기둥 옆의 좁은 마감 구간에만 준다.
            let turn = STAIR_CORE - 0.028;
            let line = |z: f64| {
                let side = if z >= turn { STEP_INSIDE } else { 0.08 };
                let bend = if z >= turn { 0.045 * ((z - turn) * js::PI / (LANDING - turn)).sin() } else { 0. };
                let u = if z >= turn { 0.3545 } else { 0.017 };
                [[s * u, h, end * (z + bend)], [s * side, h, end * z], [s * 1.487, h, end * z]]
            };
            let a = line(z0);
            let b = line(z1);
            if z0 < turn && z1 > turn {
                let corner = line(turn);
                m.loft(indoor(0.39), rgb(0x928778), &a, &corner, false);
                m.loft(indoor(0.39), rgb(0x928778), &corner, &b, false);
            } else {
                m.loft(indoor(0.39), rgb(0x928778), &a, &b, false);
            }
            let next = step.get(i + 1).map_or(ENTRY, |t| t.y[0]);
            m.loft(STEEL, STEEL_GREY, &b, &b.map(|[x, _, z]| [x, next, z]), false);
            m.tube(STEEL, rgb(0xd7b365), if up { &b } else { &a }, 0.014, 5., false);
            rail.push([s * 1.334, h + 0.853, end * (z0 + z1) * 0.5]);
        }
        m.tube(STEEL, SILVER, &rail, 0.023, 7., false);
        if detailed {
            for p in [rail[0], *rail.last().unwrap()] {
                m.rod(STEEL, SILVER, p, [s * 1.494, p[1], p[2]], 0.019, 6., 0.019, true);
            }
        }
        if up {
            // 낮은 객실에서 승강대로 올라가는 경사판 위로 중앙벽 밑단도 들어 올린다.
            let core = |z: f64, foot| {
                let x = end * 0.3545;
                [[-x, foot, end * z], [x, foot, end * z], [x, 4.1525, end * z], [-x, 4.1525, end * z]]
            };
            let a = core(STAIR_CORE, 0.2795);
            let b = core(STAIR_CORE + 0.914, 0.900);
            m.loft(indoor(0.51), LINER, &a, &b, true);
            m.quad(indoor(0.51), LINER, a[3], a[2], a[1], a[0], None, None, None);
            m.quad(indoor(0.51), LINER, b[0], b[1], b[2], b[3], None, None, None);
            if detailed {
                stair_landing(m, end);
            }
            let gap = LANDING - STAIR_CORE - 0.914;
            m.box_(indoor(0.34), VINYL, [0., ENTRY - 0.015, end * (LANDING - gap * 0.5)], [0.709, 0.03, gap]);
            let rail = [
                [-0.406, 2.299, 4.39],
                [-0.406, 2.077, 5.095],
                [-0.29, 2., STAIR_RAIL],
                [0.29, 2., STAIR_RAIL],
                [0.406, 1.922, 5.095],
                [0.406, 1.615, 4.41],
            ];
            m.tube(STEEL, SILVER, &rail.map(|[x, y, z]| [x * end, y, z * end]), 0.022, 7., false);
            if detailed {
                m.box_(LIGHT, rgb(0xfff5dd), [0., 4.249, end * 4.501], [1.935, 0.032, 0.154]);
            }
        }
    }
}
// 4·5호차 승강대에서 본 다각형 벽, 손잡이 고정대와 층별 화살표.
fn stair_landing(m: &CoachMesh, end: f64) {
    saloon::landing_return(m, end);
    let finish = indoor(0.51);
    let section =
        |y| [[-0.3545 * end, y, 5.096 * end], [-0.2815 * end, y, 5.149 * end], [0.2815 * end, y, 5.149 * end], [0.3545 * end, y, 5.096 * end]];
    m.loft(STEEL, STEEL_GREY, &section(ENTRY), &section(ENTRY + 0.038), false);
    m.loft(finish, LINER, &section(ENTRY + 0.038), &section(3.465), false);
    m.box_(finish, LINER, [0., 3.471, end * 5.388], [2.989, 0.051, 0.584]);
    for k in -5..=5 {
        m.box_(IRON, STEEL_GREY, [k as f64 * 0.034, 3.443, end * 5.412], [0.016, 0.007, 0.295]);
    }
    for s in SIDES {
        m.box_(LIGHT, PEARL, [s * 0.796, 3.429, end * 5.412], [0.158, 0.034, 0.319]);
        m.rod(STEEL, STEEL_GREY, [s * 0.161, 1.966, end * 5.148], [s * 0.161, 1.988, end * STAIR_RAIL], 0.013, 6., 0.013, true);
        let plate = |x, y| [end * (s * 0.184 + x), 2.635 + y, end * 5.151];
        m.sheet(STEEL, SILVER, &plate, -0.063, -0.039, 0.063, 0.039, None);
        let mark = |u, v| [end * (s * 0.184 + u), 2.635 + v, end * 5.154];
        let arrow = s * 0.032;
        let y0 = if s > 0. { -0.005 } else { -0.022 };
        m.sheet(IRON, EDGE, &mark, arrow - 0.004, y0, arrow + 0.004, y0 + 0.027, None);
        m.tri(IRON, EDGE, mark(arrow - 0.017 * s, -0.005 * s), mark(arrow, -0.026 * s), mark(arrow + 0.017 * s, -0.005 * s));
        // 가까이서도 구분되도록 한쪽은 2, 다른 쪽은 1.
        if s < 0. {
            for h in [-0.022, 0., 0.022] {
                m.sheet(IRON, EDGE, &mark, 0.012, h - 0.003, 0.04, h + 0.003, None);
            }
            m.sheet(IRON, EDGE, &mark, 0.012, -0.019, 0.018, -0.003, None);
            m.sheet(IRON, EDGE, &mark, 0.034, 0.003, 0.04, 0.019, None);
        } else {
            m.sheet(IRON, EDGE, &mark, -0.029, -0.025, -0.022, 0.025, None);
            m.sheet(IRON, EDGE, &mark, -0.04, 0.019, -0.029, 0.025, None);
            m.sheet(IRON, EDGE, &mark, -0.04, -0.025, -0.009, -0.019, None);
        }
    }
}
fn saloon(car: Coach, m: &CoachMesh, y: f64, ceiling: f64) {
    for &bay in car.bays() {
        fit_bay(car, m, y, ceiling, bay);
    }
}

fn saloon_finish(y: f64) -> Decor {
    Decor::Cheongchun(if y == LOW {
        -1
    } else if y == HIGH {
        1
    } else {
        0
    })
}

// 6호차와 복층 객실의 둥근 어깨, 바깥쪽 손잡이, 짧은 뒤 덮개와 얕은 수납주머니.
// 좌판 기준점과 등받이 기울기는 착석 모형과 맞추고 폭과 두께는 정면·후면 사진에서 추정했다.
const SEAT_X: [f64; 2] = [1.114, 0.613];
const ARM_X: [f64; 3] = [1.3645, 0.8635, 0.3625];
const ARM_WIDTH: f64 = 0.047;
const BACK: [[f64; 3]; 6] =
    [[0.34, 0.222, 0.062], [0.72, 0.207, 0.06], [0.94, 0.223, 0.063], [1.09, 0.243, 0.067], [1.165, 0.216, 0.049], [1.19, 0.172, 0.027]];
fn upholstered_seat(m: &CoachMesh, [x, y, z]: V, forward: f64, cloth: f64, grip: f64) {
    let decor = saloon_finish(y);
    let fabric = saloon::velour(y, 0.44);
    let cover = decor.material(Skin::Cloth, indoor(0.55));
    let lean = |h: f64| z - forward * (0.17 + (h - 0.40) * 0.27);
    let rows = BACK.map(|[h, w, t]| {
        let shoulder = w * 0.77;
        let e = 0.42 * t;
        [(-w, e), (-shoulder, t), (shoulder, t), (w, e), (w, -e), (shoulder, -t), (-shoulder, -t), (-w, -e), (-w, e)]
            .map(|(u, v)| [x + u, y + h, lean(h) + v])
            .to_vec()
    });
    skin(m, fabric, cloth, &rows, |p| [x, p[1], lean(p[1] - y)]);
    for (i, upper) in [(0, false), (rows.len() - 1, true)] {
        for j in 0..3 {
            let mut q = [j, j + 1, 6 - j, 7 - j].map(|k| rows[i][k]);
            if !upper {
                q.reverse();
            }
            m.quad(fabric, cloth, q[0], q[1], q[2], q[3], None, None, None);
        }
    }
    // 무지 머리천이 앞면에서 윗면을 감아 뒤쪽으로 넘어간다.
    let drape = [(0.98, 0.068), (1.09, 0.071), (1.165, 0.053), (1.194, 0.031), (1.194, -0.031), (1.165, -0.053), (1.09, -0.071), (1.074, -0.071)]
        .map(|(h, d)| SIDES.map(|s| [x + s * forward * 0.124, y + h, lean(h) + forward * d]));
    for strip in drape.windows(2) {
        m.loft(cover, PEARL, &strip[0], &strip[1], false);
    }
    let handle = |h| [x + grip * 0.158, y + h, lean(1.175)];
    m.rod(indoor(0.32), MASK, handle(1.16), handle(1.237), 0.027, 6., 0.013, true);
    m.housing(fabric, cloth, [x, y + 0.40, z + forward * 0.07], [0.475, 0.13, 0.48], 0.042, 'y', 1.);
    m.box_(indoor(0.32), VINYL, [x, y + 0.17, z], [0.07, 0.34, 0.32]);
    let pocket = |h: f64, depth: f64| {
        [(-0.134, 0.056), (-0.134, depth), (0.134, depth), (0.134, 0.056)].map(|(u, v)| [x + forward * u, y + h, lean(h) - forward * v])
    };
    let [base, lip] = [pocket(0.438, 0.077), pocket(0.641, 0.114)];
    m.loft(indoor(0.43), SILVER, &lip, &base, true);
    m.quad(indoor(0.32), VINYL, lip[3], lip[2], lip[1], lip[0], None, None, None);
}

fn reading_lamps(m: &CoachMesh, side: f64, y: f64, z: f64, count: usize) {
    let (offsets, width): (&[f64], f64) = if count == 1 { (&[1.1815], 0.125) } else { (&[1.1, 1.263], 0.271) };
    m.box_(STEEL, STEEL_GREY, [side * 1.1815, y, z], [width, 0.032, 0.122]);
    for &offset in offsets {
        let x = side * offset;
        m.rod(STEEL, SILVER, [x, y - 0.014, z], [x, y - 0.044, z], 0.044, 8., 0.031, false);
        let lens: [[f64; 2]; 8] = std::array::from_fn(|i| {
            let a = js::PI * i as f64 / 4.;
            [x + 0.031 * a.cos(), z + 0.031 * a.sin()]
        });
        m.fill(LIGHT, PEARL, &top_at(y - 0.044), &lens);
    }
}

// 단층은 원형 무늬를 엇갈려 놓고, 4·5호차는 회갈색 상층과 황색 하층의
// 조각 무늬를 구분한다. 통로 안쪽에만 배치해 좌석 밑의 면을 늘리지 않는다.
fn aisle_pattern(m: &CoachMesh, y: f64, a: f64, b: f64) {
    let upper = y == HIGH;
    let flat = top_at(y + 0.002);
    let columns = if y == ENTRY { 3 } else { 5 };
    for i in 0..((b - a) / 0.14) as usize {
        for k in 0..columns {
            let n = i * columns + k;
            let x = if y == ENTRY { (k as f64 - 1.) * 0.20 } else { (k as f64 - 2.) * 0.122 };
            let z = a + (i as f64 + 0.5) * 0.14;
            let off = |n: usize| (n % 17) as f64 / 16. - 0.5;
            if y == ENTRY {
                // 6호차 일반실의 보랏빛 바탕에 작은 밝은 고리와 드문 황토색 고리.
                let ochre = (7 * i + 3 * k) % 11 == 0;
                let r = if ochre { 0.047 } else { 0.034 };
                let at = |q: f64| -> [[f64; 2]; 6] {
                    std::array::from_fn(|j| {
                        let (s, c) = (js::PI * j as f64 / 3.).sin_cos();
                        [x + q * s, z + q * c + if k % 2 == 0 { 0.017 } else { -0.017 }]
                    })
                };
                let points = |q: f64| at(q).map(|[u, v]| flat(u, v));
                m.loft(indoor(0.33), if ochre { rgb(0xbb9d50) } else { rgb(0x736e91) }, &points(r), &points(r * 0.63), true);
            } else {
                let tone = if upper { [0x918d90, 0xb3aaa5, 0x675f64] } else { [0xd4ac29, 0xab7d3f, 0xd3c6b7] };
                let r = if upper { 0.033 } else { 0.049 };
                let bits: [[f64; 2]; 6] = std::array::from_fn(|j| {
                    let (s, c) = (js::PI * j as f64 / 3. + off(n * 7)).sin_cos();
                    let radius = r * (1. + off(n * 3 + j * 7) * 0.45);
                    [x + radius * s, z + radius * c + off(n * 11) * 0.015]
                });
                m.fill(indoor(0.33), rgb(tone[(n * 13 % 17) % 3]), &flat, &bits);
            }
        }
    }
}

// 단층·상층·하층의 바탕색은 다르다. 두 등줄에서 중앙과 벽 쪽으로
// 어두워지는 아랫면만 나누고 원래 천장 상자의 나머지 다섯 면은 유지한다.
fn ceiling_panel(m: &CoachMesh, decor: Decor, color: f64, half: f64, ceiling: f64, a: f64, b: f64) {
    let old = indoor(0.53);
    let finish = decor.material(Skin::Ceiling, old);
    let bottom = ceiling + 0.032 - 0.063 / 2.;
    let rim = |h| [[-half, h, a], [-half, h, b], [half, h, b], [half, h, a]];
    let top = rim(ceiling + 0.032 + 0.063 / 2.);
    m.loft(finish, color, &rim(bottom), &top, true);
    m.quad(finish, color, top[0], top[1], top[2], top[3], None, None, None);
    for s in SIDES {
        let lamp = s * 0.695;
        for edge in [0., s * half] {
            let [u, v] = if edge < lamp { [a, b] } else { [b, a] };
            let points = [[lamp, bottom, u], [lamp, bottom, v], [edge, bottom, v], [edge, bottom, u]];
            decor.panel(m, Skin::Ceiling, old, color, points);
        }
    }
}

fn fit_bay(car: Coach, m: &CoachMesh, y: f64, ceiling: f64, bay: Bay) {
    let Bay { ends: [a, b], first, rows } = bay;
    let decor = saloon_finish(y);
    let partition = decor.material(Skin::Wall, indoor(0.52));
    let short = car.cab() && rows == 3;
    let (len, z) = (b - a, (a + b) / 2.);
    let double = car.double();
    let carpet = if y == LOW {
        rgb(0xbda069)
    } else if double {
        rgb(0x524b52)
    } else if short {
        rgb(0x878b89)
    } else {
        rgb(0x433c5c)
    };
    let trim = if car.0 == 6 { rgb(0xcfad31) } else { rgb(0x632c63) };
    m.box_(decor.material(Skin::Floor, indoor(0.36)), carpet, [0., y - 0.018, z], [2.985, 0.036, len]);
    let headlining = if y == LOW {
        rgb(0xe0c5b4)
    } else if double {
        TEAL
    } else {
        LINER
    };
    // 상층은 외피가 안쪽으로 꺾이기 전까지 평판을 놓고 양쪽 환기 덮개로 잇는다.
    ceiling_panel(m, decor, headlining, if y == HIGH { 1.404 } else { 1.497 }, ceiling, a, b);
    if double {
        m.box_(decor.material(Skin::Trim, indoor(0.44)), SILVER, [0., ceiling - 0.004, z], [0.026, 0.012, len]);
        saloon::deck_seams(m, decor, ceiling, a, b);
    } else {
        saloon::grille(m, ceiling, a, b);
    }
    aisle_pattern(m, y, a, b);
    for s in SIDES {
        let end = if s < 0. { a } else { b };
        let x = s * 0.831;
        saloon::heater(m, s, y, a, b);
        // 복층 끝벽과 수하물 칸. 통로의 꺾인 쪽 문선은 모따기 아래에서 끝난다.
        let half = if double { DOUBLE_PORTAL } else { 0.453 };
        let top = ceiling - if double { LINTEL } else { guide::HEADER };
        let corner = if double { saloon::portal(m, s, end, y, top) } else { 0. };
        for k in SIDES {
            m.box_(
                partition,
                if double { TEAL } else { LINER },
                [k * (1.49 + half) / 2., (y + ceiling) / 2., end],
                [1.49 - half, ceiling - y, 0.049],
            );
            let stop = if k == corner { top - saloon::BEVEL } else { top };
            m.box_(STEEL, SILVER, [k * half, (y + stop) / 2., end - s * 0.039], [0.023, stop - y, if double { 0.030 } else { 0.022 }]);
        }
        m.box_(partition, LINER, [0., (ceiling + top) / 2., end], [half * 2., ceiling - top, 0.048]);
        if double {
            let rack_z = end - s * 0.397;
            for h in [0.042, 0.544] {
                m.box_(decor.material(Skin::Shelf, indoor(0.38)), VINYL, [x, y + h, rack_z], [0.81, 0.047, 0.705]);
            }
            for k in SIDES {
                m.rod(STEEL, SILVER, [x + k * 0.376, y, rack_z - s * 0.318], [x + k * 0.376, y + 0.779, rack_z - s * 0.318], 0.019, 6., 0.019, true);
            }
            m.rod(STEEL, SILVER, [x - 0.376, y + 0.778, rack_z - s * 0.318], [x + 0.376, y + 0.778, rack_z - s * 0.318], 0.019, 6., 0.019, true);
            m.box_(indoor(0.38), rgb(0x504848), [x, y + 0.667, rack_z], [0.47, 0.209, 0.334]);
        } else if short && s < 0. {
            // 뒤에서 보이는 운전실 문, 하단 통풍구와 상부 정보판.
            let back = flat_at(a + 0.015);
            m.sheet(indoor(0.45), LINER, &back, -0.442, y, 0.442, top, None);
            m.ring(STEEL, STEEL_GREY, &flat_at(a + 0.018), 0., y + 1.015, 0.662, 1.996, 0.027, 0.019);
            for i in 0..7 {
                m.box_(IRON, STEEL_GREY, [0., y + 0.109 + 0.022 * i as f64, a + 0.024], [0.387, 0.011, 0.011]);
            }
            m.box_(IRON, MASK, [0., ceiling - 0.221, a + 0.04], [1.528, 0.212, 0.057]);
            m.rod(indoor(0.45), rgb(0xa4372a), [-0.613, 1.192, a + 0.169], [-0.613, 1.625, a + 0.169], 0.078, 10., 0.066, true);
            m.box_(IRON, MASK, [-0.601, 1.641, a + 0.169], [0.147, 0.056, 0.041]);
        } else {
            // 객실 통로에 열려 있는 미닫이 유리문과 상부 안내기.
            m.box_(STEEL, STEEL_GREY, [s * 0.537, (y + 0.035 + top) / 2., end - s * 0.063], [0.067, top - y - 0.035, 0.041]);
        }
        let light = if double {
            7
        } else if short {
            3
        } else {
            10
        };
        let lamp_y = if double { ceiling - 0.032 } else { ceiling - 0.021 };
        for i in 0..light {
            let d = len / light as f64;
            m.box_(LIGHT, rgb(0xfff9eb), [s * 0.695, lamp_y, a + d * (i as f64 + 0.5)], [0.245, 0.045, d - 0.061]);
        }
        if double {
            // 복층의 휜 천장과 분절등 받침. 초록 봉 위로 두 줄의 환기구가 이어진다.
            let curve = |at| saloon::ARCH.map(|[x, h]| [s * x, ceiling - h, at]);
            let ends = if s > 0. { [a, b] } else { [b, a] };
            m.loft(decor.material(Skin::Ceiling, indoor(0.51)), headlining, &curve(ends[0]), &curve(ends[1]), false);
            m.box_(decor.material(Skin::Ceiling, indoor(0.44)), TEAL, [s * 1.203, ceiling - 0.118, z], [0.573, 0.238, len]);
            saloon::vents(m, s, ceiling, a, b);
            m.rod(indoor(0.47), rgb(0x47844b), [s * 0.894, ceiling - 0.18, a], [s * 0.894, ceiling - 0.18, b], 0.027, 7., 0.027, true);
        } else {
            m.box_(decor.material(Skin::Shelf, indoor(0.47)), TEAL, [s * 1.22575, y + 1.645, z], [0.5245, 0.081, len]);
            m.box_(decor.material(Skin::Trim, indoor(0.53)), trim, [s * 0.957, y + 1.688, z], [0.055, 0.09, len]);
            m.box_(decor.material(Skin::Trim, indoor(0.48)), trim, [s * 0.282, ceiling - 0.011, z], [0.129, 0.031, len]);
            m.box_(indoor(0.43), rgb(0x6f524a), [s * 1.22, y + 1.819, z + s * 1.15], [0.376, 0.263, 0.569]);
            saloon::cove(m, s, ceiling, bay);
        }
        for row in 0..rows {
            let count = car.places(row, s);
            if count == 0 {
                continue;
            }
            let u = first + PITCH * row as f64 - if double { s * 0.476 } else { 0. };
            let forward = if car.plan().turned { 1. } else { -1. };
            for (i, k) in SEAT_X.into_iter().take(count).enumerate() {
                upholstered_seat(m, [s * k, y, u], forward, if short { rgb(0x206197) } else { CLOTH }, if i == 0 { s } else { -s });
            }
            // 가운데 팔걸이는 두 좌석이 공유한다. 3호차의 한 자리 열도 동일한 기준으로 마감한다.
            for x in ARM_X.into_iter().take(count + 1) {
                m.box_(indoor(0.45), LINER, [s * x, y + 0.46, u - forward * 0.06], [0.034, 0.25, 0.08]);
                m.box_(indoor(0.45), rgb(0x275582), [s * x, y + 0.60, u + forward * 0.05], [ARM_WIDTH, 0.045, 0.40]);
            }
            if !short && row == if s > 0. { rows / 2 } else { rows - 2 } {
                passenger(m, [s * 1.114, y, u], forward, if s < 0. { rgb(0x594a48) } else { rgb(0x607b8a) }, EDGE);
            }
            reading_lamps(m, s, if double { ceiling - 0.242 } else { y + 1.598 }, u, count);
            if row % 2 == 0 {
                m.box_(STEEL, SILVER, [s * 1.482, y + 0.396, u + 0.309], [0.024, 0.097, 0.157]);
                for j in SIDES {
                    m.box_(IRON, EDGE, [s * 1.468, y + 0.396, u + 0.309 + j * 0.038], [0.013, 0.026, 0.026]);
                }
            }
        }
    }
}

fn cab(sh: &Shell) {
    let m = &sh.body;
    let f = indoor(0.37);
    let grey = rgb(0x646b70);
    let deck = rgb(0x393f45);
    let x = CAB.eyes[0][0];
    m.box_(f, grey, [0., ENTRY - 0.068, -8.491], [2.541, 0.129, 1.588]);
    m.box_(f, deck, [0., 1.536, -9.069], [2.294, 0.761, 0.513]);
    m.housing(f, grey, [0., 1.961, -8.816], [2.496, 0.135, 0.883], 0.11, 'y', 3.);
    window_lining(m);
    desk_hood(m);
    // 화면 사각형과 계기판 매립면은 동일한 기준점을 쓴다.
    for (index, screen) in CAB.screens.iter().enumerate() {
        let [a, b, c, d] = screen.corners;
        let surface = |u: f64, t: f64, r: f64| [mix(a[0], b[0], u), mix(a[1], d[1], t), mix(a[2], d[2], t) + r];
        let panel = |color, f, u0, u1, t0, t1, r| {
            m.quad(f, color, surface(u0, t0, r), surface(u1, t0, r), surface(u1, t1, r), surface(u0, t1, r), None, None, None);
        };
        panel(EDGE, f, -0.072, 1.072, -0.081, 1.083, -0.003);
        m.card(INFORMATION, [0., 0., 1., 1.], a, b, c, d);
        panel(rgb(0x122d40), INFORMATION, 0., 1., 0., 1., 0.001);
        if index == 1 {
            let gauge = |u, v| surface(u, v, 0.004);
            m.ring_with(INFORMATION, PEARL, &gauge, 0.5, 0.51, 0.462, 0.799, 0.23, 0.017, &gauge, 0.219, 6.);
            // 바늘과 같은 중심·경사를 쓰고, 눈금은 바늘 면 뒤 3.5 mm의 동심원 위에 놓는다.
            let [x, y, z] = surface(0.5, 0.51, 0.009);
            let (sn, cs) = (d[2] - a[2]).atan2(a[1] - d[1]).sin_cos();
            for k in 0..17 {
                let angle = (-0.77 + k as f64 * 0.09625) * js::PI;
                let tick = |r: f64| {
                    let up = angle.cos() * r;
                    [x + angle.sin() * r, y + up * cs - 0.0035 * sn, z - up * sn - 0.0035 * cs]
                };
                m.rod(INFORMATION, if k > 13 { RUST } else { PEARL }, tick(0.069), tick(0.080), 0.003, 4., 0.003, true);
            }
            // 속도 바늘은 cab_controls의 화면에 평행한 마디에서 그린다.
        } else {
            desk::page(m, index);
        }
    }
    // 두 핸들, 계기, 스위치 열. 정확한 자리는 확인 전까지 운전석 기준의 근사치.
    for s in SIDES {
        let u = x + s * 0.312;
        m.housing(f, deck, [u, 2.052, LEVER_Z], [0.187, 0.058, 0.224], 0.027, 'y', 2.);
        m.box_(IRON, EDGE, [u, 2.084, LEVER_Z], [0.029, 0.006, 0.162]);
        // 위치 눈금은 운전 모형의 역행 4단·제동 7단에 맞춘다.
        let count = if s < 0. { 7 } else { 4 };
        for i in 0..=count {
            let p = i as f64 / count as f64;
            m.box_(
                f,
                if i == 0 { YELLOW } else { SILVER },
                [u + s * 0.074, 2.082, notch_z(s, p)],
                [if i == 0 { 0.029 } else { 0.017 }, 0.003, 0.004],
            );
        }
        pressure_gauge(m, s);
        // 측창 아래의 손잡이
        m.rod(STEEL, SILVER, [s * 1.397, 2.128, -7.643], [s * 1.397, 2.128, -6.986], 0.023, 7., 0.023, true);
        m.box_(f, LINER, [s * 0.992, 2.296, -5.987], [1.008, 2.269, 0.076]);
        m.rod(STEEL, SILVER, [s * 0.477, 1.979, -6.067], [s * 0.477, 2.587, -6.067], 0.018, 7., 0.018, true);
        m.box_(CAB_LIGHT, rgb(0xfff4dc), [s * 0.575, 3.328, -7.494], [0.128, 0.051, 1.561]);
    }
    // 평평한 천장 모서리가 앞머리 밖으로 삐져나오지 않도록 안쪽 단면에서 이은다.
    m.box_(f, LINER, [0., 3.331, (JOINT - 5.987) * 0.5], [2.944, 0.046, -5.987 - JOINT]);
    for s in SIDES {
        let lip = |u: f64| nose(s * u, 3.308, -0.075);
        for i in 0..18 {
            let p = lip(i as f64 / 18.);
            let q = lip((i + 1) as f64 / 18.);
            m.quad(f, LINER, p, q, [q[0], 3.308, JOINT], [p[0], 3.308, JOINT], None, None, None);
        }
    }
    m.box_(f, LINER, [0., 2.298, -5.987], [0.973, 2.268, 0.059]);
    m.ring(IRON, grey, &flat_at(-6.021), 0., 2.178, 0.818, 2.016, 0.036, 0.023);
    m.box_(IRON, STEEL_GREY, [0.319, 2.064, -6.055], [0.063, 0.217, 0.063]);
    cab_fittings(m, x);
    desk::draw(sh);
}

// 368000호대 운전실 내부 정면 자료는 미확보. 측창과 운전실 뒷벽 사진을 기준으로,
// 스위치·계기·발판·좌석의 위치와 조작 범위는 운전 시야를 위한 추정값으로 둔다.
const LEVER_Y: f64 = 2.089;
const LEVER_Z: f64 = -8.495;
const PRESSURE_Y: f64 = 2.213;
const PRESSURE_YAW: f64 = -0.589;
const LEVER_ANGLE: f64 = 0.626;
const LEVER_HEIGHT: f64 = 0.090;
const WINDSHIELD_Y: [f64; 9] = [2.105, 2.119, 2.154, 2.229, 2.4, 2.88, 2.94, 2.987, 3.005];
const SWITCHES: [(&str, f64); 2] = [("switch_headlights", 0.118), ("switch_wiper", 0.213)];
const CHAIR_Z: f64 = -7.982;
const SEAT_TRAVEL: f64 = 0.179;
const SEAT_BASE: f64 = 0.391;
const STOPS: [f64; 2] = [-0.246, 0.416];
const ARM_DARK: f64 = rgb(0x252c34);
const ARM_CLOTH: f64 = rgb(0x29394f);

fn cab_fittings(m: &CoachMesh, x: f64) {
    let dim = indoor(0.30);
    let pale = rgb(0xc0c2be);
    // 계기 앞턱과 좌우 다리. 제어기 뒤는 발을 넣을 수 있도록 비워 둔다.
    m.box_(dim, ARM_DARK, [0., 1.967, -8.367], [2.329, 0.083, 0.034]);
    for u in [-1.075, 0.055, 1.036] {
        m.housing(dim, rgb(0x555c64), [u, 1.531, -8.678], [0.247, 0.75, 0.411], 0.043, 'y', 2.);
        m.box_(RUBBERY, EDGE, [u, 1.203, -8.669], [0.241, 0.084, 0.395]);
        for k in 0..6 {
            m.box_(IRON, ARM_DARK, [u, 1.398 + 0.032 * k as f64, -8.466], [0.146, 0.009, 0.009]);
        }
    }
    // 화면 외곽과 하단 물리 키. 표시 영역은 CAB.screens 안쪽이다.
    for screen in CAB.screens {
        let [a, b, _, d] = screen.corners;
        let at = |u: f64, v: f64| [mix(a[0], b[0], u), mix(a[1], d[1], v), mix(a[2], d[2], v) + 0.002];
        for s in [0., 1.] {
            let k = if s == 0. { -0.032 } else { 1.032 };
            m.rod(dim, ARM_DARK, at(k, -0.022), at(k, 1.021), 0.007, 6., 0.007, true);
        }
        for i in 0..7 {
            let p = (i as f64 + 1.) / 8.;
            let c = match i {
                0 => rgb(0x547769),
                6 => rgb(0x87514f),
                _ => STEEL_GREY,
            };
            m.box_(dim, c, at(p, 1.04), [0.021, 0.009, 0.011]);
        }
    }
    for s in SIDES {
        m.box_(STEEL, STEEL_GREY, [x + s * 0.18, ENTRY + 0.02, CHAIR_Z + 0.086], [0.04, 0.04, 0.728]);
        for stop in STOPS {
            m.box_(RUBBERY, EDGE, [x + s * 0.18, ENTRY + 0.051, CHAIR_Z + stop], [0.041, 0.036, 0.045]);
            m.rod(
                STEEL,
                STEEL_GREY,
                [x + s * 0.18, ENTRY + 0.068, CHAIR_Z + stop],
                [x + s * 0.18, ENTRY + 0.075, CHAIR_Z + stop],
                0.009,
                6.,
                0.009,
                true,
            );
        }
        // 뒷벽 배전함의 틈과 손잡이
        m.ring(IRON, STEEL_GREY, &flat_at(-6.03), s * 0.986, 2.279, 0.741, 1.873, 0.029, 0.011);
        m.box_(STEEL, MASK, [s * 0.725, 2.03, -6.046], [0.026, 0.139, 0.027]);
        for j in 0..6 {
            m.box_(dim, STEEL_GREY, [s * 1.021, 1.489 + j as f64 * 0.031, -6.032], [0.352, 0.01, 0.007]);
        }
        m.box_(dim, ARM_DARK, [s * 1.253, 1.965, -7.359], [0.443, 0.068, 0.598]);
    }
    m.housing(dim, ARM_DARK, [-0.062, 2.052, LEVER_Z], [0.097, 0.054, 0.179], 0.018, 'y', 2.);
    m.box_(RUBBERY, EDGE, [-0.062, 2.079, LEVER_Z], [0.019, 0.004, 0.121]);
    m.housing(dim, ARM_DARK, [0.1655, 2.031, -8.628], [0.191, 0.013, 0.152], 0.016, 'y', 2.);
    for (name, u) in SWITCHES {
        let c = if name == "switch_headlights" { rgb(0xe4cb79) } else { rgb(0x80cccc) };
        m.box_(CAB_LIGHT, c, [u, 2.039, -8.688], [0.052, 0.004, 0.011]);
        m.box_(IRON, SILVER, [u, 2.039, -8.575], [0.026, 0.004, 0.007]);
        m.rod(IRON, MASK, [u, 2.031, -8.63], [u, 2.049, -8.63], 0.027, 8., 0.023, true);
        m.rod(STEEL, pale, [u, 2.048, -8.63], [u, 2.055, -8.63], 0.019, 8., 0.016, true);
    }
    m.rod(IRON, YELLOW, [1.036, 2.021, -8.535], [1.036, 2.044, -8.535], 0.066, 18., 0.061, true);
    m.rod(RUBBERY, EDGE, [0.166, 2.026, -8.469], [0.166, 2.04, -8.469], 0.043, 10., 0.04, true);
    // 송수화기와 짧은 나선형 코드
    m.housing(dim, EDGE, [-1.097, 2.104, -8.525], [0.054, 0.048, 0.216], 0.022, 'z', 2.);
    for s in SIDES {
        let z = -8.525 + s * 0.087;
        m.rod(dim, MASK, [-1.097, 2.034, z], [-1.097, 2.113, z], 0.046, 10., 0.035, true);
    }
    let mut cord = vec![[-1.097, 2.071, -8.442], [-1.111, 2.051, -8.342]];
    for i in 0..=42 {
        let t = i as f64 / 42.;
        let a = t * js::PI * 12.;
        cord.push([-1.11 + 0.146 * t + 0.012 * a.sin(), 2.044 - 0.339 * t, -8.32 + 0.012 * a.cos()]);
    }
    cord.extend([[-0.951, 1.641, -8.34], [-0.987, 1.598, -8.466]]);
    m.tube(RUBBERY, EDGE, &cord, 0.006, 5., false);
    // 후면 접이석, 하부 소화기와 송풍구
    m.housing(dim, ARM_CLOTH, [0.944, 1.822, -6.117], [0.542, 0.461, 0.098], 0.048, 'z', 2.);
    m.rod(dim, rgb(0x9f3c33), [-1.24, 1.17, -6.285], [-1.24, 1.629, -6.285], 0.083, 12., 0.069, true);
    m.rod(STEEL, MASK, [-1.24, 1.626, -6.285], [-1.24, 1.682, -6.285], 0.029, 7., 0.022, true);
    m.box_(IRON, MASK, [-1.204, 1.692, -6.285], [0.143, 0.023, 0.028]);
    m.box_(dim, STEEL_GREY, [0., 3.294, -6.649], [0.851, 0.027, 0.305]);
    for i in -3..=3 {
        m.box_(dim, ARM_DARK, [0., 3.279, -6.649 + 0.036 * i as f64], [0.78, 0.006, 0.012]);
    }
}

fn chair(m: &CoachMesh) {
    let dim = indoor(0.34);
    m.box_(STEEL, MASK, [0., 0.066, 0.], [0.429, 0.056, SEAT_BASE]);
    m.rod(IRON, ARM_DARK, [0., 0.09, 0.], [0., 0.331, 0.], 0.113, 12., 0.088, true);
    for i in 0..5 {
        let y = 0.117 + i as f64 * 0.044;
        let radius = 0.117 - i as f64 * 0.004;
        m.rod(RUBBERY, EDGE, [0., y, 0.], [0., y + 0.018, 0.], radius, 12., radius + 0.004, true);
    }
    m.rod(STEEL, SILVER, [0., 0.33, 0.], [0., 0.414, 0.], 0.053, 10., 0.053, true);
    m.housing(dim, ARM_CLOTH, [0., 0.458, -0.033], [0.534, 0.129, 0.514], 0.055, 'y', 3.);
    // 등받이는 흉부에서 넓고 머리받침으로 올라가면서 좁아진다.
    let sections =
        [[0.448, 0.228, 0.183], [0.534, 0.244, 0.202], [0.759, 0.273, 0.229], [0.948, 0.253, 0.273], [1.088, 0.199, 0.294], [1.101, 0.135, 0.308]];
    let rows = sections.map(|[height, width, z]| {
        (0..=16)
            .map(|i| {
                let angle = i as f64 * js::PI / 8.;
                let contour = |a: f64| a.signum() * a.abs().powf(0.578);
                [width * contour(angle.cos()), height, z + 0.065 * contour(angle.sin())]
            })
            .collect::<Vec<_>>()
    });
    skin(m, dim, ARM_CLOTH, &rows, |p| [0., p[1], 0.181 + (p[1] - 0.45) * 0.183]);
    m.housing(dim, ARM_DARK, [0., 1.215, 0.314], [0.342, 0.202, 0.121], 0.057, 'z', 3.);
    for s in SIDES {
        // 앞쪽의 봉제선부터 등받이 양 측면까지 같은 슬라이드 마디에 묶는다.
        m.housing(dim, rgb(0x354965), [s * 0.218, 0.524, -0.033], [0.077, 0.042, 0.383], 0.034, 'y', 3.);
        let seam = sections.map(|[y, w, z]| [s * w * 0.724, y, z - 0.061]);
        m.tube(dim, STEEL_GREY, &seam, 0.003, 5., false);
        m.rod(IRON, MASK, [s * 0.224, 0.539, 0.191], [s * 0.266, 0.539, 0.191], 0.037, 10., 0.042, true);
        m.rod(STEEL, STEEL_GREY, [s * 0.264, 0.539, 0.191], [s * 0.27, 0.539, 0.191], 0.025, 9., 0.024, true);
        m.rod(STEEL, STEEL_GREY, [s * 0.092, 1.053, 0.302], [s * 0.092, 1.183, 0.302], 0.011, 6., 0.011, true);
        m.rod(IRON, ARM_DARK, [s * 0.274, 0.449, 0.114], [s * 0.295, 0.678, 0.153], 0.021, 7., 0.021, true);
        m.housing(dim, MASK, [s * 0.294, 0.698, 0.008], [0.062, 0.049, 0.338], 0.025, 'z', 2.);
        m.rod(IRON, MASK, [s * 0.226, 0.41, -0.117], [s * 0.277, 0.394, -0.187], 0.009, 6., 0.012, true);
    }
}

fn needle(m: &CoachMesh, c: f64, angle: f64, length: f64) {
    let p = |r: f64, d: f64| [angle.sin() * r + angle.cos() * d, angle.cos() * r - angle.sin() * d, 0.];
    m.quad(CAB_LIGHT, c, p(-0.017, -0.004), p(length, -0.001), p(length, 0.001), p(-0.017, 0.004), None, None, None);
    m.rod(IRON, EDGE, [0., 0., -0.002], [0., 0., 0.005], 0.009, 10., 0.008, true);
}
fn cab_controls(model: &mut Model, car: &mut Car, node: usize, index: usize, on: bool, controls: &mut Vec<Control>) {
    // 와이퍼는 rig와 이 표에서 같은 회전축을 공유한다.
    for (i, j) in car.joints().iter().filter(|j| j.part == Part::Wiper).enumerate() {
        controls.push((index, ["wiper_left", "wiper_right"][i], j.node, j.home, j.motion));
    }
    let mut add = |name: &'static str, home: Matrix4, motion: Motion, draw: &dyn Fn(&CoachMesh)| {
        let m = mesh();
        if !on {
            m.surface.set(Some(dark_both));
        }
        draw(&m);
        let hinge = model.node(node, home);
        let shape = Shapes::pack(m, mesh(), mesh());
        attach(model, &mut car.near, &shape, hinge, car.turned, false);
        controls.push((index, name, hinge, home, motion));
    };
    let turn = |r| Motion::Turn([1., 0., 0.], r);
    let x = CAB.eyes[0][0];
    for s in SIDES {
        let name = if s < 0. { "brake" } else { "throttle" };
        add(name, place([x + s * 0.312, LEVER_Y, LEVER_Z]), turn(-s * LEVER_ANGLE), &|m| {
            let grip = if s < 0. { rgb(0x722f32) } else { ARM_DARK };
            m.rod(STEEL, SILVER, [0., 0., 0.], [0., LEVER_HEIGHT - 0.007, 0.], 0.013, 8., 0.011, true);
            m.rod(RUBBERY, EDGE, [0., 0., 0.], [0., 0.048, 0.], 0.028, 9., 0.019, true);
            m.rod(RUBBERY, grip, [-0.061, LEVER_HEIGHT, 0.], [0.061, LEVER_HEIGHT, 0.], 0.029, 12., 0.029, true);
            for k in SIDES {
                m.rod(STEEL, STEEL_GREY, [k * 0.057, LEVER_HEIGHT, 0.], [k * 0.066, LEVER_HEIGHT, 0.], 0.028, 10., 0.025, true);
            }
        });
        let gauge = if s < 0. { "pressure_main" } else { "pressure_brake" };
        add(gauge, pressure_home(s), Motion::Turn([0., 0., 1.], -1.5 * js::PI), &|m| {
            needle(m, if s < 0. { EDGE } else { rgb(0xa52724) }, -0.75 * js::PI, 0.073)
        });
    }
    add("reverser", place([-0.062, 2.083, LEVER_Z]), turn(0.528), &|m| {
        m.rod(STEEL, SILVER, [0., 0., 0.], [0., 0.063, 0.], 0.009, 7., 0.009, true);
        m.housing(IRON, ARM_DARK, [0., 0.069, 0.], [0.066, 0.032, 0.053], 0.013, 'y', 2.);
    });
    let [a, b, _, d] = CAB.screens[1].corners;
    let tilt = (d[2] - a[2]).atan2(a[1] - d[1]);
    let home = posed(v3(mix(a[0], b[0], 0.5), mix(a[1], d[1], 0.51), mix(a[2], d[2], 0.51) + 0.009), Euler::new(-tilt, 0., 0.));
    add("speed", home, Motion::Turn([0., 0., 1.], -1.54 * js::PI), &|m| needle(m, rgb(0xf29942), -0.77 * js::PI, 0.077));
    for (name, u) in SWITCHES {
        add(name, place([u, 2.055, -8.63]), turn(0.59), &|m| {
            m.rod(STEEL, SILVER, [0., 0., 0.], [0., 0.039, 0.], 0.007, 7., 0.006, true);
            m.rod(RUBBERY, ARM_DARK, [0., 0.034, 0.], [0., 0.058, 0.], 0.011, 7., 0.009, true);
        });
    }
    add("horn", place([0.166, 2.04, -8.469]), Motion::Slide([0., -0.011, 0.]), &|m| {
        m.rod(CAB_LIGHT, PEARL, [0., 0., 0.], [0., 0.024, 0.], 0.027, 10., 0.026, true);
    });
    add("emergency", place([1.036, 2.044, -8.535]), Motion::Slide([0., -0.023, 0.]), &|m| {
        m.rod(IRON, EDGE, [0., 0., 0.], [0., 0.036, 0.], 0.021, 9., 0.021, true);
        m.rod(indoor(0.53), rgb(0xb52623), [0., 0.032, 0.], [0., 0.063, 0.], 0.043, 14., 0.046, true);
    });
    add("pedal", place([x, ENTRY + 0.046, -8.518]), turn(-0.252), &|m| {
        let tread = |x: f64, z: f64| [x, -z * 0.465, z];
        m.quad(IRON, MASK, tread(-0.156, 0.), tread(0.156, 0.), tread(0.156, -0.234), tread(-0.156, -0.234), None, None, None);
        for i in 1..7 {
            let z = -0.032 * i as f64;
            m.rod(RUBBERY, EDGE, tread(-0.133, z), tread(0.133, z), 0.006, 5., 0.006, true);
        }
    });
    add("seat", place([x, ENTRY, CHAIR_Z]), Motion::Slide([0., 0., SEAT_TRAVEL]), &chair);
}

// 368008 정면과 368807 측면의 유리 경계가 기준이다. 실내 쪽에 안쪽 몰딩과
// 차양을 붙였다. 크림색 라이닝과 압력계의 경사는 ITX-새마을 운전실 사진을 참고한 추정이다.
fn window_lining(m: &CoachMesh) {
    let inward = |p: V| [2. * p[0], p[1], 2. * p[2] - JOINT];
    let trim = indoor(0.34);
    let shell = rgb(0xbcbdb4);
    for s in SIDES {
        let side = |y: f64| nose(s * windshield(y), y, -0.018);
        let lip = |y: f64| nose(s * (windshield(y) + 0.017), y, -0.071);
        let rubber = WINDSHIELD_Y.map(side);
        let inner = WINDSHIELD_Y.map(lip);
        m.loft(RUBBERY, EDGE, &rubber, &inner, false);
        m.tube(trim, shell, &inner, 0.017, 7., false);
        let rows = WINDSHIELD_Y.map(|y| (0..=10).map(|k| nose(s * mix(windshield(y) + 0.017, 1., k as f64 / 10.), y, -0.071)).collect::<Vec<_>>());
        skin(m, trim, shell, &rows, inward);
        for (y, edge) in [(2.105, 1.948), (3.005, 3.308)] {
            let sill = |f: f64, h: f64, r: f64| (0..=12).map(|k| nose(s * f * k as f64 / 12., h, r)).collect::<Vec<V>>();
            let aperture = sill(windshield(y), y, -0.018);
            let reveal = sill(windshield(y) + 0.017, y, -0.071);
            m.loft(RUBBERY, EDGE, &aperture, &reveal, false);
            m.tube(RUBBERY, ARM_DARK, &reveal, 0.013, 6., false);
            let fold = [y, mix(y, edge, 0.45), edge].map(|h| sill(1., h, -0.071));
            skin(m, trim, if edge > y { shell } else { ARM_DARK }, &fold, inward);
        }
        // 1개의 차양통 양단의 지지대와 줄.
        m.box_(IRON, ARM_DARK, [s * 0.884, 3.109, -8.794], [0.055, 0.193, 0.09]);
        m.tube(IRON, STEEL_GREY, &[[s * 0.871, 3.014, -8.789], [s * 0.895, 2.874, -8.836], [s * 0.898, 2.699, -8.925]], 0.006, 5., false);
        let x = s * 1.47;
        m.box_(trim, shell, [x, 2.021, -7.342], [0.049, 0.216, 0.698]);
        m.ring(IRON, STEEL_GREY, &side_at(s * 1.478), -7.322, 2.549, 0.678, 0.769, 0.103, 0.023);
    }
    m.rod(trim, shell, [-0.889, 3.083, -8.803], [0.889, 3.083, -8.803], 0.062, 14., 0.062, true);
    m.box_(RUBBERY, ARM_DARK, [0., 3.031, -8.832], [1.709, 0.105, 0.014]);
    m.rod(IRON, STEEL_GREY, [-0.855, 2.978, -8.827], [0.855, 2.978, -8.827], 0.009, 7., 0.009, true);
}
// 앞쪽으로 내려가는 차광 덮개. 두 눈 위치에서 창 하단까지 그은 직선 아래에 놓는다.
fn hood_section(x: f64) -> [V; 4] {
    [[x, 2.038, -8.811], [x, 2.323, -8.891], [0.937 * x, 2.174, -9.203], [0.72 * x, 2.051, -9.400]]
}
fn desk_hood(m: &CoachMesh) {
    let shade = finish(0.87, 0.013, 0.17, 1.);
    let [a, b, c, d] = hood_section(-1.198);
    let [p, q, r, t] = hood_section(0.159);
    for [w, x, y, z] in [[a, p, q, b], [b, q, r, c], [c, r, t, d], [a, b, c, d], [p, q, r, t]] {
        m.quad(shade, ARM_DARK, w, x, y, z, None, None, None);
    }
    m.rod(shade, EDGE, b, q, 0.004, 6., 0.004, true);
    for i in 0..14 {
        let x = -0.993 + 0.072 * i as f64;
        m.rod(IRON, EDGE, [x, 2.198, -9.158], [x, 2.225, -9.101], 0.005, 5., 0.005, true);
    }
    desk::terminal(m);
}
fn notch_z(side: f64, amount: f64) -> f64 {
    LEVER_Z + LEVER_HEIGHT * (-side * LEVER_ANGLE * amount).sin()
}
fn pressure_origin(side: f64) -> V {
    if side < 0. { [0.316, PRESSURE_Y, -8.88] } else { [0.539, PRESSURE_Y, -8.734] }
}
fn pressure_home(side: f64) -> Matrix4 {
    let [x, y, z] = pressure_origin(side);
    posed(v3(x, y, z), Euler::new(0., PRESSURE_YAW, 0.))
}
fn pressure_gauge(m: &CoachMesh, s: f64) {
    let [x, y, z] = pressure_origin(s);
    let (sn, cs) = PRESSURE_YAW.sin_cos();
    // 눈금과 바늘 회전 마디 모두 같은 기울기. z=0이 바늘 면이다.
    let at = |u: f64, v: f64, d: f64| [x + u * cs + d * sn, y + v, z - u * sn + d * cs];
    m.rod(IRON, EDGE, at(0., 0., -0.126), at(0., 0., -0.013), 0.112, 22., 0.113, true);
    m.rod(CAB_LIGHT, PEARL, at(0., 0., -0.012), at(0., 0., -0.009), 0.094, 22., 0.094, true);
    m.ring(STEEL, STEEL_GREY, &|u, v| at(u, v, -0.004), 0., 0., 0.211, 0.211, 0.106, 0.011);
    for j in 0..=24 {
        let theta = (-0.75 + j as f64 / 16.) * js::PI;
        let tick = |r: f64| at(r * theta.sin(), r * theta.cos(), -0.006);
        m.rod(IRON, if j >= 21 { RUST } else { MASK }, tick(if j % 4 == 0 { 0.062 } else { 0.073 }), tick(0.085), 0.002, 4., 0.002, true);
    }
    m.box_(indoor(0.30), ARM_DARK, at(0., -0.134, -0.071), [0.122, 0.106, 0.075]);
    let lip = |u, d| at(u, 0.111, d);
    m.quad(indoor(0.25), ARM_DARK, lip(-0.114, -0.11), lip(0.114, -0.11), lip(0.114, 0.028), lip(-0.114, 0.028), None, None, None);
}
