//! ITX-새마을 210000호대. Tc–M′–M–T–M′–Tc. 앞이 -z, 높이는 레일 윗면 기준.
//! 한국철도공사 차량 소개와 철도산업정보센터 차량도감의 편성 길이 143 m, 폭 3.15 m,
//! 지붕 3.82 m, 선두차 23.905 m, 중간차 23 m를 기준으로 했다. 유리, 도장 경계,
//! 하부 및 옥상 기기 위치는 측면과 사선 사진에서 읽은 근삿값이다.
use super::finishes::{Stock as Decor, Surface as Skin};
use super::parts::*;
use super::rig::{self, Cab, CarPlan, Curve, Floor, Joint, Motion, Part, Proof, Room, Screen, Signal, Spec, guess, source};
use super::{BODY, Car, Detail, Draw, Euler, Mat, Material, Matrix4, Model, Shape, Shapes, Side, Surfaces, mat, posed, signs, v3};
use crate::js;
use crate::operators::{Operator, Slot, paint};
use crate::train::geometry::{CoachMesh, Finish, SIDES, Surface, V, along, clamp, flat_at, mix, side_at, top_at};
use crate::train::util::rgb;

/// 모형 생성 시 선택하는 전원 상태. 운행 방향에 따른 앞·뒤 전환은 공통 셰이더가 담당한다.
#[derive(Clone, Copy)]
pub(super) struct Lights {
    pub front: bool,
    pub tail: bool,
    pub markers: bool,
    pub saloon: bool,
    pub cab: bool,
    pub information: bool,
}
const RUNNING: Lights = Lights {
    front: true,
    tail: true,
    markers: true,
    saloon: true,
    cab: true,
    information: true,
};

fn unlit(f: Finish) -> Finish {
    let [rough, metal, _, part] = f.v;
    if part == 30. {
        finish(rough, metal, 0., 33.)
    } else if part == 1. || part == 4. {
        finish(rough, metal, 0., 0.)
    } else {
        f
    }
}
fn lighting(m: &CoachMesh, on: bool) {
    m.surface.set(if on { None } else { Some(unlit) });
}

const WINDOW: Mat = mat("itx window");
const RED: f64 = rgb(0xd3253c);
const MASK: f64 = rgb(0x303440);
const BLACK: f64 = rgb(0x12151b);
const LIP: f64 = rgb(0xebeae4);
const SILVER: f64 = rgb(0x9ea8b2);
const SMOKE: f64 = rgb(0x273844);
const GREASE: f64 = rgb(0x302e2c);
const FRAME: f64 = rgb(0x494745);
const PRIMER: f64 = rgb(0x6f5140);
const ENAMEL: Finish = finish(0.25, 0.13, 0., 0.);
const GLAZE: Finish = finish(0.11, 0.20, 0., 0.);
const MID_PANE: Finish = far_pane(1., 0.13, 1., 30.);
/// 간단한 모형의 운전실 유리. 가까이에서 비치는 어두운 내장만큼만 밝다.
const MID_CAB: Finish = finish(0.08, 0., 0., 33.);
/// 그 옆창. 밝은 안벽이 바로 보여 앞유리보다 밝다. 밝기 칸의 1은 옆창이라는 표시다.
const MID_CAB_SIDE: Finish = finish(0.08, 0., 1. / 32., 33.);
// 승강장에서 앞유리 너머로 보이는 무광 벽에는 약한 간접광만 남긴다.
// 계기판과 실내등은 별도의 밝기를 쓰며 운전석에서 보는 유리의 투과율은 유지한다.
const CAB_LINING: Finish = indoor(0.0625);
const CAB_CEILING: f64 = 3.305;
const HALF: f64 = 1.575;
const FLOOR: f64 = 1.16;
const ROOF: f64 = 3.82;
const JOIN: f64 = -8.87;
const PITCH: f64 = 0.98;
const DOOR: f64 = 0.94;
const SILL: f64 = 1.93;
const HEAD: f64 = 2.85;
const BAND: f64 = 3.04;

// 한국철도공사 차량 안내의 최고속도 165는 설계값이다. CODIL의 신기술 개요
// 「ITX-새마을」(OTKCRK180652 본문 91쪽)은 영업 150과 설계 165를 따로 구분한다.
// 차체 중심 간격은 원거리 형상과 같은 게임 좌표이며 바닥과 대차 중심은 사진에서 추정했다.
const KORAIL: &str = "한국철도공사 ITX-새마을 https://info.korail.com/info/contents.do?key=1507";
const CODIL: &str = "https://www.codil.or.kr/filebank/original/RK/OTKCRK180652/OTKCRK180652.pdf#page=113";
const KRIC: &str = "https://www.kric.go.kr/jsp/board/portal/sub02/rcd/railDogam4Detail.jsp?p_id=A030502001&seq=78";
const AXLE: f64 = 1.25;
const RADIUS: f64 = 0.43;
const CAB_FLOOR: f64 = 1.32;
const DRIVER_X: f64 = -0.44;
const COLLECTOR: f64 = -9.13;
const fn plan(name: &'static str, end: bool, motor: bool, turned: bool) -> CarPlan {
    let half = if end { 12.25 } else { 11.75 };
    let pivot = if end { 8.43 } else { 8.16 };
    CarPlan {
        name,
        faces: [-half, half],
        bogies: [-pivot, pivot],
        shared: [false; 2],
        driven: if motor { 4 } else { 0 },
        floor: FLOOR,
        turned,
    }
}
const CARS: [CarPlan; 6] = [
    plan("TC1", true, false, false),
    plan("M′1", false, true, false),
    plan("M", false, true, false),
    plan("T", false, false, true),
    plan("M′2", false, true, true),
    plan("TC2", true, false, true),
];

// 게임의 향후 보간용 추정치다. 운전·제동 지침이나 실측 곡선으로 사용할 수 없다.
// 기동 견인력은 267 t × (2.5/3.6) m/s². 연속 출력 3 MW로는 전 구간에서
// 이 가속도를 유지할 수 없어 실차의 단시간 과부하 대신 연속 출력으로 제한한다.
const START: f64 = 2.5 / 3.6;
const TRACTION: Curve = &[
    [0., 267. * START],
    [58., 267. * START],
    // 1/v 곡선을 직선으로 잇는 구간 속에서도 연속출력을 넘지 않도록 약 1% 여유를 뒀다.
    [65., 164.4],
    [75., 142.55],
    [90., 118.8],
    [105., 101.8],
    [120., 89.1],
    [135., 79.2],
    [150., 71.28],
];
const BRAKING: Curve = &[[0., 0.72], [8., 3. / 3.6], [90., 3. / 3.6], [120., 0.79], [150., 0.75]];
const SPEC: Spec = Spec {
    name: "ITX-새마을",
    cars: &CARS,
    width: source(HALF * 2., KORAIL),
    height: source(ROOF, KRIC),
    axle_base: guess(AXLE * 2., "측면 실차 사진에서 읽은 대차 내 축거리"),
    wheel: guess(RADIUS * 2., "측면 사진의 대차와 레일 높이 비례"),
    weight: guess(267., "한국철도공사 267 t을 공차로 간주. 하중 조건은 명시되지 않음"),
    seats: source(376, KORAIL),
    top_speed: source(150., CODIL),
    power: source(3000., CODIL),
    traction: guess(TRACTION, "게임용. 공차 기동가속도와 연속출력 상한에서 산출, 주행저항 제외"),
    braking: guess(BRAKING, "게임용. CODIL 상용 감속도 3 km/h/s를 기준으로 고속 및 정차 직전 감소 가정"),
    start_acceleration: source(START, CODIL),
    emergency_deceleration: source(4. / 3.6, CODIL),
    electric_brake: source("회생제동 병용 전기지령식 공기제동", KRIC),
    supply: source("교류 25 kV 60 Hz", CODIL),
    signals: source(&[Signal::Ats, Signal::Atp], KRIC),
    pantographs: source(2, KORAIL),
};

/// 운전실 사진에서 읽은 앞쪽 네 표시기. 위쪽을 앞으로 눕히고 양 끝은 운전사 쪽으로 감싼다.
const fn display(name: &'static str, x: f64, z: f64, width: f64, skew: f64) -> Screen {
    let a = width / 2.;
    Screen {
        name,
        corners: [
            [x - a, 2.123, z - skew - 0.026],
            [x + a, 2.123, z + skew - 0.026],
            [x + a, 1.966, z + skew + 0.026],
            [x - a, 1.966, z - skew + 0.026],
        ],
    }
}
const CAB: Cab = Cab {
    eyes: [[DRIVER_X, 2.593, -9.355], [0., 2.593, -9.355]],
    screens: &[
        display("차량 상태", -0.957, -10.082, 0.218, -0.062),
        display("차내 신호", -0.416, -10.225, 0.207, 0.),
        display("속도계", -0.143, -10.225, 0.207, 0.),
        display("열차 정보", 0.443, -10.098, 0.231, 0.066),
    ],
    floor: CAB_FLOOR,
    // https://korailtalk.co.kr/168/
    proof: Proof::Guess("운전실 실내 두 시점의 사진 비례. 화면 기능 이름·눈높이는 게임용 추정"),
};

const fn floor(x: [f64; 2], z: [f64; 2], y: f64) -> Floor {
    Floor { x, z, y: [y; 2] }
}
const fn entrance(door: f64, front: f64, rear: f64) -> [Floor; 8] {
    let span = [door - DOOR * 0.5, door + DOOR * 0.5];
    [
        floor([-0.304, 0.304], [front, rear], FLOOR),
        floor([-0.995, 0.995], span, FLOOR),
        floor([-1.565, -1.375], span, 0.81),
        floor([-1.375, -1.185], span, 0.99),
        floor([-1.185, -0.995], span, 1.17),
        floor([0.995, 1.185], span, 1.17),
        floor([1.185, 1.375], span, 0.99),
        floor([1.375, 1.565], span, 0.81),
    ]
}
const fn end_floors() -> [Floor; 10] {
    let [a, b, c, d, e, f, g, h] = entrance(10.94, -7.57, 12.25);
    [
        a,
        b,
        c,
        d,
        e,
        f,
        g,
        h,
        floor([-0.96, 0.96], [-9.64, -7.61], CAB_FLOOR),
        floor([-0.31, 0.31], [-7.61, -7.57], CAB_FLOOR),
    ]
}
const ROOMS: &[Room] = &[
    Room {
        car: 0,
        floors: &end_floors(),
    },
    Room {
        car: 1,
        floors: &entrance(-10.44, -11.75, 11.75),
    },
    Room {
        car: 2,
        floors: &entrance(-10.44, -11.75, 11.75),
    },
    Room {
        car: 3,
        floors: &entrance(10.44, -11.75, 11.75),
    },
    Room {
        car: 4,
        floors: &entrance(10.44, -11.75, 11.75),
    },
    Room {
        car: 5,
        floors: &end_floors(),
    },
];
pub const RIG: rig::Rig = rig::Rig {
    spec: &SPEC,
    cab: Some(&CAB),
    rooms: ROOMS,
};

fn mesh() -> CoachMesh {
    CoachMesh::new(false, false, false)
}

#[derive(Clone, Copy)]
struct Coach {
    number: usize,
}
impl Coach {
    fn cab(self) -> bool {
        matches!(self.number, 1 | 6)
    }
    fn collector(self) -> bool {
        matches!(self.number, 2 | 5)
    }
    fn motor(self) -> bool {
        self.collector() || self.number == 3
    }
    fn turned(self) -> bool {
        self.number >= 4
    }
    fn half(self) -> f64 {
        if self.cab() { 12.25 } else { 11.75 }
    }
    fn end(self) -> f64 {
        self.half() - 0.25
    }
    fn start(self) -> f64 {
        if self.cab() { JOIN } else { -self.end() }
    }
    // 1호차의 문은 2호차 쪽. 나머지는 1호차 쪽에 한 쌍씩 있다.
    fn door(self) -> f64 {
        let sign = if matches!(self.number, 2 | 3) { -1. } else { 1. };
        sign * (self.end() - 1.06)
    }
    fn rows(self) -> usize {
        match self.number {
            1 | 6 => 15,
            2 | 5 => 19,
            3 => 14,
            _ => 16,
        }
    }
    // 문 옆에서 객실로 가는 쪽. 바깥에서 보는 글자의 오른쪽은 -side * z 방향이다.
    // 5·6호차 사진의 19D←1C, 15D←1C와 3호차의 B→A 면을 바탕으로
    // 나머지 면의 좌석군과 흐릿한 끝 번호는 이 모형의 편성 방향과 열 수로 추정했다.
    fn seat_range(self, side: f64) -> String {
        let (end, start) = if (side > 0.) != self.turned() { ('D', 'C') } else { ('B', 'A') };
        let arrow = if self.door() * side > 0. { '→' } else { '←' };
        format!("{}{end}{arrow}1{start}", self.rows())
    }
    fn row(self, n: usize) -> f64 {
        let start = match self.number {
            1 | 6 => -6.51,
            2 | 5 => -8.82,
            3 => -5.62,
            _ => -7.35,
        };
        start + n as f64 * PITCH
    }
    fn pair(self, row: usize, side: f64) -> bool {
        let first = if self.turned() { self.rows() - 1 - row } else { row };
        let right = if self.turned() { side < 0. } else { side > 0. };
        match self.number {
            1 => first < 14 || right,
            3 => first > 2 || (first == 2 && right),
            _ => first > 0 || !right,
        }
    }
    // 한 창에 두 줄. 홀수 줄인 차는 출입구 쪽 마지막 한 줄만 작은 창이다.
    fn windows(self) -> Vec<(f64, f64)> {
        let mut result = vec![];
        let mut row = 0;
        while row < self.rows() {
            let single = (self.number == 2 && row == 0) || row + 1 == self.rows();
            let half = if single { 0.39 } else { 0.807 };
            let z = self.row(row) + if single { 0. } else { PITCH * 0.5 };
            result.push((z - half, z + half));
            row += if single { 1 } else { 2 };
        }
        result
    }
}

// 앞머리 수평 단면의 높이, 반폭, 앞끝 좌표. 아래턱은 앞이 둥글고, 앞유리부터
// 지붕 쪽으로 점점 많이 눕는다. 맨 뒤 단면은 차체의 둥근 어깨와 일치한다.
const PROFILE: &[[f64; 3]] = &[
    [0.56, 1.23, -11.74],
    [0.64, 1.34, -11.86],
    [0.90, 1.53, -11.905],
    [1.12, HALF, -11.905],
    [1.39, HALF, -11.85],
    [1.52, HALF, -11.78],
    [1.76, HALF, -11.61],
    [2.18, HALF, -11.27],
    [2.56, HALF, -10.91],
    [2.95, HALF, -10.50],
    [3.24, HALF, -10.16],
    [3.42, 1.555, -9.92],
    [3.58, 1.501, -9.67],
    [3.70, 1.397, -9.43],
    [3.77, 1.237, -9.21],
    [3.81, 0.91, -9.01],
    [ROOF, 0.001, JOIN - 0.001],
];
fn section(y: f64) -> (f64, f64) {
    let i = PROFILE.partition_point(|r| r[0] < y).clamp(1, PROFILE.len() - 1);
    let ([a, aw, az], [b, bw, bz]) = (PROFILE[i - 1], PROFILE[i]);
    let t = clamp((y - a) / (b - a), 0., 1.);
    (mix(aw, bw, t), mix(az, bz, t))
}
// u=0은 마스크 중심, ±1은 운전실 옆면. 앞쪽 수직 접합선과 유리·등화도 같은 식을 쓴다.
fn nose(u: f64, y: f64, relief: f64) -> V {
    let (half, tip) = section(y);
    let angle = u * js::PI * 0.5;
    let (sin, cos) = (js::sin(angle), js::cos(angle));
    let tail = JOIN - 1.07 * clamp((0.90 - y) / 0.34, 0., 1.);
    [
        (half + relief) * sin * (1. + 0.075 * cos * cos),
        y,
        tail + (tip - tail - relief) * cos,
    ]
}
fn chin(u: f64) -> f64 {
    1.52 + 0.43 * clamp((u.abs() - 0.27) / 0.73, 0., 1.).powi(2)
}
// 승무원문을 가로지르는 붉은 띠 아래 경계가 코 옆면까지 이어진다.
const STRIPE_HEIGHT: f64 = 1.20;
const STRIPE_SLOPE: f64 = (2.94 - STRIPE_HEIGHT) / (-6.91 - JOIN);
fn wind(y: f64) -> f64 {
    let shoulder = (1. - ((y - 2.69).abs() - 0.395).max(0.).powi(2) / 0.105f64.powi(2)).max(0.).sqrt();
    0.335 + 0.046 * (y - 2.19) + 0.047 * shoulder
}

const EDGES: [f64; 10] = [2.19, 2.204, 2.24, 2.295, 2.56, 2.95, 3.085, 3.14, 3.176, 3.19];
// 2014년형 측면 사진 두 시점에서 쪽창 폭/높이는 인접 승무원문 각각의
// 약 1.4배/0.30배다. 곡면의 안쪽 두께와 모서리 반경은 추정치다.
// 각 행은 높이, 유리 앞쪽과 뒤쪽의 차체 z 좌표다.
const QUARTER: [[f64; 3]; 10] = [
    [2.46, -9.808, -9.167],
    [2.474, -9.875, -9.113],
    [2.514, -9.918, -9.078],
    [2.56, -9.935, -9.063],
    [2.64, -9.918, -9.063],
    [2.72, -9.838, -9.063],
    [2.95, -9.536, -9.063],
    [3.002, -9.455, -9.084],
    [3.038, -9.382, -9.127],
    [3.052, -9.321, -9.189],
];
const CAB_EDGES: [f64; 18] = [
    2.19, 2.204, 2.24, 2.295, 2.46, 2.474, 2.514, 2.56, 2.64, 2.72, 2.95, 3.002, 3.038, 3.052, 3.085, 3.14, 3.176, 3.19,
];
fn quarter_angles(y: f64) -> (f64, f64) {
    if let Some(&[_, a, b]) = QUARTER.iter().find(|p| p[0] == y) {
        let tip = section(y).1;
        let angle = |z: f64| ((z - JOIN) / (tip - JOIN)).acos() * 2. / js::PI;
        (angle(a), angle(b))
    } else {
        // 머리 상단과 하단의 원래 10칸 각도 분할에 이어 붙인다.
        (mix(wind(y), 1., 0.6), mix(wind(y), 1., 0.9))
    }
}
fn quarter_vertex(s: f64, y: f64, u: f64, d: f64) -> V {
    let outside = nose(s * u, y, 0.);
    let mut inside = nose(s * u, y, -0.065);
    let t = clamp((u - wind(y) - 0.119) / (1. - wind(y) - 0.119), 0., 1.);
    inside[0] *= 1. - 0.086 * t.powi(3);
    along(outside, inside, d)
}
fn quarter_row(s: f64, y: f64, d: f64) -> Vec<V> {
    let (a, b) = quarter_angles(y);
    (0..=3).map(|i| quarter_vertex(s, y, mix(a, b, i as f64 / 3.), d)).collect()
}
fn cab_side(m: &CoachMesh, s: f64) {
    // 앞유리에서 옆면까지를 앞 기둥, 창 위아래, 뒷기둥으로 나눈다.
    // 유리 가운데를 가로지르는 불투명한 면은 바깥과 안쪽 모두 두지 않는다.
    let trim = CAB_LINING;
    let wall = rgb(0xc9c9bd);
    let vertex = |y, u, d| quarter_vertex(s, y, u, d);
    let opening = |y, d| quarter_row(s, y, d);
    for d in [0., 1.] {
        let axis = |p: V| {
            if d == 0. {
                [0., p[1], JOIN]
            } else {
                [p[0] * 2., p[1], p[2] * 2. - JOIN]
            }
        };
        let (finish, color) = if d == 0. { (ENAMEL, MASK) } else { (trim, wall) };
        let front = CAB_EDGES.map(|y| {
            let a = quarter_angles(y).0;
            (0..=6)
                .map(|i| vertex(y, mix(wind(y) + 0.119 * d, a, i as f64 / 6.), d))
                .collect::<Vec<_>>()
        });
        let rear = CAB_EDGES.map(|y| vec![vertex(y, quarter_angles(y).1, d), vertex(y, 1., d)]);
        skin(m, finish, color, &front, axis);
        skin(m, finish, color, &rear, axis);
        for rows in [&CAB_EDGES[..=4], &CAB_EDGES[13..]] {
            let band = rows.iter().map(|&y| opening(y, d)).collect::<Vec<_>>();
            skin(m, finish, color, &band, axis);
        }
    }
    let rim = |d: f64| {
        let r = QUARTER.map(|[y, _, _]| opening(y, d));
        let top = r.last().unwrap();
        r.iter()
            .map(|v| v[0])
            .chain([top[1], top[2]])
            .chain(r.iter().rev().map(|v| v[3]))
            .chain([r[0][2], r[0][1]])
            .collect::<Vec<_>>()
    };
    let (outer, inner) = (rim(0.), rim(1.));
    m.loft(RUBBERY, BLACK, &outer, &inner, true);
    m.tube(RUBBERY, BLACK, &outer, 0.021, 7., true);
    m.tube(trim, wall, &inner, 0.024, 7., true);
}

fn windscreen(m: &CoachMesh, s: f64, near: bool) {
    let (divisions, edges): (usize, &[f64]) = if near { (10, &CAB_EDGES) } else { (5, &EDGES) };
    let pane = edges
        .iter()
        .map(|&y| {
            (0..=divisions)
                .map(|i| nose(s * i as f64 * wind(y) / divisions as f64, y, -0.026))
                .collect()
        })
        .collect::<Vec<_>>();
    skin(m, if near { GLAZE } else { MID_CAB }, SMOKE, &pane, |p| [0., p[1], JOIN]);
}
fn face(m: &CoachMesh, glass: &CoachMesh, near: bool, lights: Lights) {
    let n = if near { 20 } else { 10 };
    let axis = |p: V| [0., p[1], JOIN];
    let corners: &[f64] = if near { &CAB_EDGES } else { &EDGES };
    // 유리 개구의 양 끝에서 면 분할점을 맞춰 유리와 마스크 사이에 틈이 없게 한다.
    let angular = |t: f64, y: f64| {
        if t < 0.5 { 2. * t * wind(y) } else { mix(wind(y), 1., 2. * t - 1.) }
    };
    for s in SIDES {
        let angles = |y: f64| (0..=n).map(move |i| s * angular(i as f64 / n as f64, y));
        let plain = |y| angles(y).map(|u| nose(u, y, 0.)).collect::<Vec<_>>();
        let seam = angles(2.19).map(|u| nose(u, chin(u), 0.)).collect::<Vec<_>>();
        // 턱 뒤 끝의 경사면과 띠가 만나는 높이. 도색을 덧대지 않고 곡면을 나눈다.
        let low = 0.9 - (STRIPE_HEIGHT - 0.9) / (STRIPE_SLOPE * 1.07 / 0.34 - 1.);
        let mut red = [0.56, 0.64, low, 0.9, 1.12, STRIPE_HEIGHT, 1.39].map(plain).to_vec();
        for row in &mut red[3..=4] {
            let y = row[0][1];
            let cut = ((y - STRIPE_HEIGHT) / (STRIPE_SLOPE * (section(y).1 - JOIN))).acos() * 2. / js::PI;
            let before = angular((n - 2) as f64 / n as f64, 2.19);
            row[n - 1] = nose(s * mix(before, cut, 0.5), y, 0.);
            row[n] = nose(s * cut, y, 0.);
        }
        let (a, b) = (nose(s, 0.9, 0.), nose(s, 1.12, 0.));
        m.tri(ENAMEL, MASK, red[2][n], red[3][n], a);
        m.quad(ENAMEL, MASK, red[3][n], red[4][n], b, a, None, None, None);
        m.tri(ENAMEL, MASK, red[4][n], red[5][n], b);
        red.push(seam.clone());
        skin(m, ENAMEL, RED, &red, axis);
        skin(m, ENAMEL, MASK, &[seam, plain(2.19)], axis);
        let upper = [3.19, 3.24, 3.42, 3.58, 3.70, 3.77, 3.81, ROOF].map(plain);
        skin(m, ENAMEL, MASK, &upper, axis);
        if near {
            cab_side(m, s);
        } else {
            let cheek = EDGES.map(|y| angles(y).skip(n / 2).map(|u| nose(u, y, 0.)).collect());
            skin(m, ENAMEL, MASK, &cheek, axis);
        }
        let frame = corners
            .iter()
            .map(|&y| vec![nose(s * wind(y), y, 0.), nose(s * wind(y), y, -0.026)])
            .collect::<Vec<_>>();
        skin(m, RUBBERY, BLACK, &frame, axis);
        if !near {
            windscreen(m, s, false);
        }
        let rim = corners.iter().map(|&y| nose(s * wind(y), y, 0.003)).collect::<Vec<_>>();
        m.tube(RUBBERY, BLACK, &rim, 0.022, 6., false);
        for y in [2.19, 3.19] {
            let edge = angles(y).take(n / 2 + 1).map(|u| nose(u, y, 0.002)).collect::<Vec<_>>();
            m.tube(RUBBERY, BLACK, &edge, 0.023, 6., false);
        }
        // 아랫면과 치마 끝.
        for pair in red[0].windows(2) {
            m.tri(IRON, GREASE, pair[0], pair[1], [0., 0.56, -9.94]);
        }
        lamps(m, glass, s, near, lights);
        if near {
            nose_detail(m, s);
        }
    }
    if near {
        m.rod(IRON, BLACK, nose(0., PIVOT, 0.005), nose(0., PIVOT, 0.083), 0.044, 10., 0.03, true);
        let seam = [0.58, 0.64, 0.90, 1.12, 1.39, 1.52, 1.76, 1.92].map(|y| nose(0., y, 0.004));
        m.tube(RUBBERY, FRAME, &seam, 0.005, 5., false);
        // 두 세로 걸쇠 아래에서 덮개 중앙의 이음선을 가로지르는 짧은 잠금쇠.
        let center = |x, y| nose(x, y, 0.023);
        m.round(RUBBERY, BLACK, &center, 0., 1.74, 0.052, 0.034, 0.006, 2.);
        m.rod(STEEL, SILVER, center(-0.02, 1.745), center(0.02, 1.745), 0.009, 6., 0.009, true);
        m.box_(STEEL, SILVER, [0., 1.08, -11.912], [0.119, 0.087, 0.015]);
        m.outdoors();
        cab_interior(m);
    }
}

// 2014년 시운전 시기 공개 사진 두 장의 배치. 네 화면과 아날로그 압력계,
// 왼쪽 다섯 단추와 오른쪽 장치함은 형태만 나타내고 실제 운전 수치는 표시하지 않는다.
/// 왼쪽 꺾인 패널의 누름단추. 왼쪽 위부터 세 개, 그 아래 두 개다.
fn alarm(i: usize) -> V {
    let x = -1.209 + (i % 3) as f64 * 0.049;
    let y = 2.083 - (i / 3) as f64 * 0.078;
    [x, y, -9.933 - (x + 1.236) * 0.55 - (y - 2.044) * 0.332]
}

// 화면의 기능이나 단수, 작동 각도는 실측 자료가 없으므로 게임용 배치로 둔다.
const LEVERS: [(&str, V, f64); 2] = [
    ("throttle", [-0.629, 1.923, -9.947], 0.63),
    ("brake", [0.237, 1.923, -9.931], -0.58),
];
const REVERSER: V = [-0.775, 1.913, -9.882];
const SEAT: V = [DRIVER_X, CAB_FLOOR, -9.321];
// 실내 사진에서 압력계 외경은 화면 높이의 약 0.5~0.65배다.
const GAUGE_RADIUS: f64 = 0.049;
const GAUGE: V = [0.137, 2.047, -10.221];
const TILT: f64 = -0.32055;
const SCALE: f64 = 2.334;
const TOGGLES: [&str; 4] = ["headlight", "marker", "cab_light", "wiper_switch"];
fn toggle(i: usize) -> V {
    let x = 0.493 + i as f64 * 0.039;
    [x, 1.909, -9.853 + (x - 0.297) * 0.51]
}

/// 계기판과 같은 경사로 놓은 압력계. 눈금 길이와 바늘 색은 가독성을 위한 추정이다.
fn gauge(m: &CoachMesh) {
    let plane = |d: f64| {
        move |u: f64, v: f64| {
            [
                GAUGE[0] + u,
                GAUGE[1] + v * js::cos(TILT) - d * js::sin(TILT),
                GAUGE[2] + v * js::sin(TILT) + d * js::cos(TILT),
            ]
        }
    };
    let dark = indoor(0.27);
    let r = GAUGE_RADIUS;
    m.rod(dark, BLACK, plane(-0.035)(0., 0.), plane(-0.003)(0., 0.), r, 32., r - 0.001, true);
    m.ring_with(
        indoor(0.42),
        SILVER,
        &plane(-0.003),
        0.,
        0.,
        2. * (r - 0.002),
        2. * (r - 0.002),
        r - 0.002,
        0.004,
        &plane(0.004),
        r - 0.006,
        8.,
    );
    m.round(
        indoor(0.32),
        rgb(0xe2dfcd),
        &plane(0.),
        0.,
        0.,
        2. * (r - 0.005),
        2. * (r - 0.005),
        r - 0.005,
        8.,
    );
    for k in -24..=24 {
        let a = k as f64 * SCALE / 24.;
        let tick = |r: f64, dx: f64| plane(0.0006)(js::sin(a) * r + js::cos(a) * dx, js::cos(a) * r - js::sin(a) * dx);
        let (inner, h) = if k % 4 == 0 { (r - 0.017, 0.0008) } else { (r - 0.013, 0.0004) };
        m.quad(
            dark,
            if k > 18 { RED } else { BLACK },
            tick(inner, -h),
            tick(inner, h),
            tick(r - 0.009, h),
            tick(r - 0.009, -h),
            None,
            None,
            None,
        );
    }
    m.rod(dark, BLACK, plane(0.)(0., 0.), plane(0.015)(0., 0.), 0.007, 10., 0.006, true);
    m.rod(STEEL, SILVER, plane(0.015)(0., 0.), plane(0.016)(0., 0.), 0.003, 8., 0.003, true);
}

// 뉴스1의 2014년 5월 2일 운전실 사진과 2025년 코레일 제공 사진을 참고했다.
// https://www.news1.kr/photos/846952
// https://www.mimint.co.kr/bbs/view/news/s1n17/4750169
// 왼쪽 탁상판의 색과 줄 배치만 읽을 수 있다. 아래 식별자는 게임용이며 실제 스위치 기능과 무관하다.
const DESK_KEYS: [(&str, u32); 12] = [
    ("key_01", 0xa62e39),
    ("key_02", 0x426291),
    ("key_03", 0x379063),
    ("key_04", 0xb23842),
    ("key_05", 0x458264),
    ("key_06", 0x488b64),
    ("key_07", 0xe0a649),
    ("key_08", 0x408365),
    ("key_09", 0x237b4d),
    ("key_10", 0x307e55),
    ("key_11", 0xdaa041),
    ("key_12", 0x408455),
];
fn key_at(i: usize) -> V {
    let x = -1.131 + (i % 4) as f64 * 0.062;
    let z = -9.931 - (x + 1.236) * 0.549 + 0.138 + (i / 4) as f64 * 0.075;
    [x, 1.9, z]
}
const DESK_GLOW: Finish = finish(0.24, 0., 0.78, 4.);
fn console(m: &CoachMesh) {
    let dark = indoor(0.26);
    let metal = indoor(0.36);
    let left = |x: f64, z: f64| [x, 1.89, -9.931 - (x + 1.236) * 0.549 + z];
    m.round(metal, rgb(0x393f49), &left, -1.035, 0.216, 0.263, 0.259, 0.012, 2.);
    for i in 0..DESK_KEYS.len() {
        let [x, y, z] = key_at(i);
        m.rod(dark, BLACK, [x, 1.889, z], [x, y, z], 0.024, 10., 0.024, true);
        m.ring_with(
            metal,
            SILVER,
            &top_at(y),
            x,
            z,
            0.047,
            0.047,
            0.023,
            0.005,
            &top_at(y + 0.002),
            0.018,
            2.,
        );
        m.box_(dark, BLACK, [x, 1.893, z + 0.031], [0.043, 0.003, 0.012]);
    }
    // 탁상 마이크로 추정한 장치와 왼쪽의 작은 조작판.
    m.housing(dark, BLACK, [-0.516, 1.9, -9.978], [0.112, 0.023, 0.201], 0.011, 'y', 2.);
    for i in 0..3 {
        for k in 0..3 {
            let c = [
                0xb0b5bc, 0xb0b5bc, 0x4d9773, 0xbf7237, 0x49936a, 0xb0b5bc, 0x5a91ae, 0x5a91ae, 0xaa3940,
            ][i * 3 + k];
            m.box_(
                indoor(0.54),
                rgb(c),
                [-0.548 + k as f64 * 0.031, 1.917, -9.994 + i as f64 * 0.032],
                [0.023, 0.011, 0.024],
            );
        }
    }
    m.rod(
        metal,
        FRAME,
        [-0.514, 1.909, -10.045],
        [-0.514, 1.933, -10.045],
        0.024,
        10.,
        0.018,
        true,
    );
    let stalk = [
        [-0.514, 1.932, -10.045],
        [-0.514, 2.008, -10.031],
        [-0.509, 2.065, -9.988],
        [-0.488, 2.094, -9.949],
        [-0.474, 2.106, -9.905],
    ];
    m.tube(dark, BLACK, &stalk, 0.007, 8., false);
    let tip = [-0.463, 2.112, -9.881];
    m.rod(dark, BLACK, stalk[4], tip, 0.015, 12., 0.018, true);
    m.rod(metal, SILVER, tip, [-0.462, 2.113, -9.878], 0.016, 12., 0.016, true);
    // 서류판은 내용 없이 집게, 받침, 종이 테만 둔다.
    let panel = |d: f64| move |x: f64, y: f64| [x, y, -9.583 - (y - 2.08) * 0.196 + (x - 0.806) * 0.22 + d];
    m.round(dark, BLACK, &panel(0.), 0.806, 2.079, 0.186, 0.263, 0.009, 2.);
    m.sheet(indoor(0.13), rgb(0xc0c4c8), &panel(0.003), 0.724, 1.958, 0.888, 2.183, None);
    m.sheet(metal, SILVER, &panel(0.006), 0.767, 2.174, 0.845, 2.198, None);
    m.rod(
        STEEL,
        FRAME,
        panel(0.011)(0.758, 2.176),
        panel(0.011)(0.854, 2.176),
        0.006,
        7.,
        0.006,
        true,
    );
    for s in SIDES {
        let x = 0.806 + s * 0.071;
        m.rod(dark, BLACK, [x, 1.955, -9.687], panel(-0.002)(x, 1.961), 0.006, 6., 0.006, true);
    }
}

// 왼쪽 화면과 중앙 화면 사이의 세로 표시 세 줄과 그 아래의 원형 렌즈 세 개.
fn indicators(m: &CoachMesh) {
    let grey = indoor(0.3);
    let face = |d: f64| move |x: f64, y: f64| [x, y, -10.194 - (x + 0.757) * 0.172 - (y - 2.044) * 0.332 + d];
    for (i, c) in [0xc39936, 0x289454, 0x397655].into_iter().enumerate() {
        let x = -0.733 + i as f64 * 0.06;
        m.round(grey, BLACK, &face(-0.01), x, 2.074, 0.051, 0.148, 0.004, 2.);
        m.sheet(grey, FRAME, &face(-0.008), x - 0.021, 2.127, x + 0.021, 2.14, None);
        for j in 0..10 {
            let y = 2.009 + j as f64 * 0.011;
            let on = match i {
                0 => j < 7,
                1 => j < 5,
                _ => false,
            };
            m.sheet(
                if on { DESK_GLOW } else { grey },
                if on { rgb(c) } else { rgb(0x3a4442) },
                &face(-0.006),
                x - 0.01,
                y,
                x - 0.002,
                y + 0.007,
                None,
            );
            m.sheet(
                grey,
                SILVER,
                &face(-0.005),
                x + 0.006,
                y,
                x + if j % 5 == 0 { 0.019 } else { 0.013 },
                y + 0.001,
                None,
            );
        }
        m.round(grey, SILVER, &face(-0.007), x, 1.976, 0.037, 0.037, 0.018, 3.);
        m.round(indoor(0.58), rgb(c), &face(-0.005), x, 1.976, 0.028, 0.028, 0.014, 3.);
    }
    for i in 0..6 {
        let x = -0.75 + i as f64 * 0.031;
        m.sheet(
            DESK_GLOW,
            if i % 2 == 0 { rgb(0xce922d) } else { RED },
            &face(0.),
            x - 0.012,
            1.921,
            x + 0.012,
            1.941,
            None,
        );
    }
}

fn desk_hardware(m: &CoachMesh) {
    console(m);
    let dim = indoor(0.31);
    let metal = indoor(0.47);
    let edge = rgb(0x565d66);
    // 파란 서류판과 양끝 고정쇠, 서랍 손잡이.
    m.housing(dim, rgb(0x34445b), [-0.168, 1.901, -9.973], [0.552, 0.025, 0.303], 0.021, 'y', 2.);
    for x in [-0.404, 0.068] {
        m.box_(metal, BLACK, [x, 1.917, -10.048], [0.044, 0.009, 0.097]);
        m.tube(
            STEEL,
            SILVER,
            &[[x, 1.919, -10.086], [x, 1.936, -10.087], [x, 1.924, -10.011]],
            0.004,
            6.,
            false,
        );
    }
    m.tube(
        STEEL,
        SILVER,
        &[
            [-0.683, 1.854, -9.79],
            [-0.677, 1.854, -9.755],
            [-0.553, 1.854, -9.755],
            [-0.544, 1.854, -9.817],
        ],
        0.009,
        8.,
        false,
    );
    // 손잡이 받침과 가이드 홈.
    for (name, [x, y, z], _) in LEVERS {
        m.housing(dim, BLACK, [x, 1.904, z], [0.113, 0.041, 0.198], 0.019, 'y', 2.);
        m.box_(metal, edge, [x, y + 0.003, z], [0.082, 0.006, 0.172]);
        m.box_(dim, BLACK, [x, y + 0.006, z], [0.031, 0.004, 0.153]);
        let n = if name == "brake" { 7 } else { 4 };
        for i in 0..=n {
            let line_z = z + 0.061 * (2. * i as f64 / n as f64 - 1.);
            m.box_(
                metal,
                if i == 0 { RED } else { LIP },
                [x + 0.031, y + 0.007, line_z],
                [0.012, 0.002, 0.003],
            );
        }
    }
    let [x, y, z] = REVERSER;
    m.rod(dim, BLACK, [x, 1.882, z], [x, y, z], 0.041, 14., 0.035, true);
    m.rod(metal, SILVER, [x, y, z], [x, y + 0.005, z], 0.031, 14., 0.03, true);
    // 오른쪽 단추 네 개와 줄지은 토글 스위치 네 개.
    let base = |x: f64, z: f64| [x, 1.89, -9.853 + (x - 0.297) * 0.51 + z];
    m.sheet(metal, edge, &base, 0.286, -0.053, 0.639, 0.049, None);
    for (i, c) in [0x579ad3, 0xe6ab40, 0x579ad3, 0x5abb7b].into_iter().enumerate() {
        let [x, _, z] = base(0.319 + i as f64 * 0.045, 0.);
        m.rod(dim, BLACK, [x, 1.89, z], [x, 1.899, z], 0.018, 10., 0.018, true);
        m.rod(indoor(0.68), rgb(c), [x, 1.899, z], [x, 1.906, z], 0.013, 10., 0.013, true);
    }
    for i in 0..TOGGLES.len() {
        let [x, y, z] = toggle(i);
        m.rod(STEEL, SILVER, [x, 1.89, z], [x, y, z], 0.012, 6., 0.011, true);
        m.rod(dim, BLACK, [x, y - 0.002, z], [x, y + 0.003, z], 0.009, 8., 0.007, true);
    }
    // 손을 뻗어 조작하는 장치와 발판을 같은 차체 좌표로 둔다.
    let plate = |x: f64, z: f64| [x, 1.375 - 0.32 * (z + 9.602), z];
    m.sheet(dim, FRAME, &plate, -0.72, -10.02, -0.16, -9.602, None);
    for i in 0..11 {
        let z = -9.63 - i as f64 * 0.036;
        m.rod(dim, BLACK, plate(-0.701, z), plate(-0.18, z), 0.005, 5., 0.005, false);
    }
    for s in SIDES {
        m.box_(
            dim,
            BLACK,
            [DRIVER_X + s * 0.148, CAB_FLOOR + 0.021, SEAT[2] + 0.067],
            [0.069, 0.042, 0.478],
        );
        m.box_(
            metal,
            edge,
            [DRIVER_X + s * 0.148, CAB_FLOOR + 0.045, SEAT[2] + 0.067],
            [0.043, 0.011, 0.465],
        );
    }
}

fn drivers_desk(m: &CoachMesh) {
    let graphite = rgb(0x282f3b);
    let edge = rgb(0x565d66);
    let lamp = DESK_GLOW;
    let metal = indoor(0.34);
    let dim = indoor(0.27);
    let green = rgb(0x7ed88f);
    let amber = rgb(0xffb84c);
    let blue = rgb(0x6a98b8);
    // 상하 두 패널 사이에는 손을 놓는 파란 판과 작은 고정쇠가 있다.
    for (a, b, z0, z1) in [
        (-1.236, -0.757, -9.931, -10.194),
        (-0.757, -0.577, -10.194, -10.225),
        (-0.577, 0.216, -10.225, -10.225),
        (0.216, 0.679, -10.225, -9.974),
        (0.679, 1.181, -9.974, -9.832),
    ] {
        let unit = |x: f64| mix(z0, z1, (x - a) / (b - a));
        let p = |x: f64, y: f64| [x, y, unit(x) - (y - 2.044) * 0.332 - 0.026];
        m.sheet(dim, graphite, &p, a, 1.893, b, 2.196, None);
        for y in [1.893, 2.196] {
            let point = |x: f64| [x, y, -10.408];
            m.quad(dim, BLACK, p(a, y), p(b, y), point(b), point(a), None, None, None);
        }
        let front = |x: f64| [x, 1.887, unit(x) + 0.419];
        let back = |x: f64| [x, 1.887, unit(x) - 0.053];
        m.quad(metal, graphite, back(a), back(b), front(b), front(a), None, None, None);
        for (lo, hi, c) in [(1.832, 1.887, BLACK), (CAB_FLOOR, 1.832, graphite)] {
            m.sheet(
                dim,
                c,
                &|x, y| [x, y, unit(x) + if lo > 1.8 { 0.419 } else { 0.191 }],
                a,
                lo,
                b,
                hi,
                None,
            );
        }
        m.rod(IRON, edge, front(a), front(b), 0.013, 6., 0.013, true);
    }
    for (i, panel) in CAB.screens.iter().enumerate() {
        let [tl, tr, br, bl] = panel.corners;
        let layer = |d: f64| {
            move |x: f64, y: f64| {
                let [x, y, z] = along(along(bl, br, x), along(tl, tr, x), y);
                [x, y, z + d]
            }
        };
        m.sheet(dim, BLACK, &layer(-0.013), -0.106, -0.155, 1.106, 1.155, None);
        m.ring_with(
            metal,
            edge,
            &layer(-0.009),
            0.5,
            0.5,
            1.128,
            1.159,
            0.033,
            0.064,
            &layer(-0.003),
            0.021,
            2.,
        );
        m.quad(indoor(0.84), rgb(0x142935), tl, tr, br, bl, None, None, None);
        let pixels = layer(0.002);
        m.sheet(indoor(1.08), blue, &pixels, 0.027, 0.865, 0.973, 0.961, None);
        if i == 2 {
            m.ring_with(
                indoor(0.90),
                blue,
                &|x, y| pixels(0.5 + x * 0.727, 0.469 + y),
                0.,
                0.,
                0.684,
                0.684,
                0.342,
                0.022,
                &|x, y| pixels(0.5 + x * 0.727, 0.469 + y),
                0.32,
                5.,
            );
            let dial = |u: f64, v: f64| pixels(0.5 + u * 0.727, 0.469 + v);
            for j in 0..13 {
                let t = -2.37 + 4.74 * j as f64 / 12.;
                let segment = |r: f64| dial(r * js::sin(t), r * js::cos(t));
                m.rod(indoor(1.29), LIP, segment(0.276), segment(0.308), 0.0014, 4., 0.0014, false);
            }
        } else {
            for line in 0..5 {
                let y = 0.117 + line as f64 * 0.144;
                m.sheet(indoor(0.69), rgb(0x32516a), &pixels, 0.056, y, 0.942, y + 0.116, None);
                m.sheet(
                    indoor(1.14),
                    if line == 1 { green } else { blue },
                    &pixels,
                    0.07,
                    y + 0.031,
                    0.13,
                    y + 0.087,
                    None,
                );
                m.sheet(
                    indoor(1.14),
                    rgb(0xb4c5ca),
                    &pixels,
                    0.198,
                    y + 0.05,
                    0.43 + 0.069 * ((i + line) % 5) as f64,
                    y + 0.068,
                    None,
                );
            }
        }
    }
    // 버튼 자체는 양끝 운전실마다 따로 누른다. 외곽 베젤은 차체에 고정한다.
    for i in 0..5 {
        let [x, y, z] = alarm(i);
        m.rod(STEEL, SILVER, [x, y, z - 0.033], [x, y, z + 0.005], 0.023, 12., 0.022, true);
        m.rod(dim, BLACK, [x, y, z + 0.005], [x, y, z + 0.007], 0.019, 12., 0.019, true);
    }
    indicators(m);
    // 모니터 하단의 하드 키 및 좌우 고정 나사.
    for (i, panel) in CAB.screens.iter().enumerate() {
        let [tl, tr, br, bl] = panel.corners;
        let p = |u: f64, v: f64| {
            let [x, y, z] = along(along(bl, br, u), along(tl, tr, u), v);
            [x, y, z + 0.004]
        };
        for u in [-0.067, 1.067] {
            for v in [-0.103, 1.103] {
                let [x, y, z] = p(u, v);
                m.rod(STEEL, edge, [x, y, z - 0.015], [x, y, z], 0.004, 6., 0.004, true);
            }
        }
        if i < 3 {
            for j in 0..7 {
                let u = 0.078 + j as f64 * 0.138;
                m.sheet(dim, BLACK, &p, u - 0.064, -0.25, u + 0.064, -0.113, None);
                let key = |u, v| {
                    let [x, y, z] = p(u, v);
                    [x, y, z + 0.002]
                };
                m.sheet(
                    lamp,
                    [amber, RED, amber, green, RED, RED, amber][j],
                    &key,
                    u - 0.05,
                    -0.237,
                    u + 0.05,
                    -0.134,
                    None,
                );
            }
        } else {
            for j in 0..12 {
                let u = 0.56 + j as f64 * 0.035;
                m.sheet(dim, BLACK, &p, u, -0.124, u + 0.018, -0.045, None);
            }
        }
    }
    gauge(m);
    m.rod(
        STEEL,
        SILVER,
        [0.037, 2.118, -10.275],
        [0.037, 2.118, -10.195],
        0.027,
        12.,
        0.027,
        true,
    );
    for (i, c) in [RED, amber, green].into_iter().enumerate() {
        let y = 2.049 - i as f64 * 0.035;
        m.box_(dim, BLACK, [0.032, y, -10.192], [0.041, 0.03, 0.009]);
        m.box_(lamp, c, [0.032, y, -10.186], [0.03, 0.018, 0.005]);
    }
    desk_hardware(m);
    // 우측 통신 장치, 키패드와 송수화기.
    m.housing(dim, BLACK, [0.957, 1.951, -9.822], [0.482, 0.323, 0.347], 0.036, 'z', 2.);
    for j in 0..4 {
        for k in 0..5 {
            m.box_(
                indoor(0.73),
                if j == 0 { [RED, amber, green, RED, green][k] } else { edge },
                [0.967 + j as f64 * 0.048, 2.028 - k as f64 * 0.039, -9.637],
                [0.028, 0.018, 0.019],
            );
        }
    }
    m.housing(dim, edge, [0.957, 2.163, -9.828], [0.262, 0.104, 0.182], 0.019, 'z', 2.);
    m.tube(
        RUBBERY,
        BLACK,
        &[
            [0.819, 2.146, -9.783],
            [0.859, 2.198, -9.783],
            [1.018, 2.198, -9.783],
            [1.051, 2.146, -9.783],
        ],
        0.024,
        7.,
        false,
    );
}

// 천안발 서울행 운전실 측면 사진 https://www.ajunews.com/view/20140908094646405
// 왼쪽의 선반, 천장 원형 장치, 유리 위 걸이와 밝은 문 안쪽이 보인다.
// 오른쪽 문 안쪽과 손잡이는 왼쪽의 대칭으로 추정한다. 장치의 실제 기능은 확인되지 않았다.
fn cab_lining(m: &CoachMesh) {
    let trim = CAB_LINING;
    let cream = rgb(0xc6c4b9);
    let dark = indoor(0.22);
    // 계기판 끝과 승무원문 사이의 아래 벽, 창 아래의 얕은 선반.
    for s in SIDES {
        let p = |z: f64, y: f64| [s * mix(1.285, 1.372, (z + 9.92) / (JOIN + 9.92)), y, z];
        m.sheet(trim, cream, &p, -9.92, CAB_FLOOR, JOIN, 2.193, None);
        for z in [CREW_Z - 0.296, CREW_Z + 0.296] {
            m.rod(dark, FRAME, [s * 1.354, 1.338, z], [s * 1.354, 3.157, z], 0.007, 6., 0.007, false);
        }
        m.box_(dark, FRAME, [s * 1.339, 3.183, CREW_Z], [0.04, 0.022, 0.637]);
        m.housing(trim, cream, [s * 1.317, 3.222, CREW_Z], [0.082, 0.045, 0.674], 0.011, 'x', 2.);
    }
    m.housing(trim, cream, [-1.176, 1.903, -9.268], [0.31, 0.036, 0.615], 0.033, 'y', 3.);
    m.housing(dark, BLACK, [-1.215, 1.597, -9.272], [0.231, 0.574, 0.534], 0.018, 'x', 2.);
    for i in 0..3 {
        let y = 1.819 - i as f64 * 0.117;
        m.box_(dark, MASK, [-1.094, y, -9.27], [0.012, 0.101, 0.446]);
        m.rod(STEEL, FRAME, [-1.078, y, -9.313], [-1.078, y, -9.227], 0.008, 7., 0.008, true);
    }
    // 천장 옆 돌출부와 둥근 테, 중앙 덮개 및 방사상 홈.
    m.housing(trim, cream, [-1.221, 3.224, -9.041], [0.319, 0.181, 0.351], 0.059, 'x', 3.);
    let hub = [-1.071, 3.151, -9.041];
    let disc = |r: f64, a: f64, d: f64| {
        [
            hub[0] + d * 0.8 + r * 0.6 * js::cos(a),
            hub[1] - d * 0.6 + r * 0.8 * js::cos(a),
            hub[2] + r * js::sin(a),
        ]
    };
    for (depth, r, c) in [(0., 0.116, cream), (0.014, 0.087, rgb(0x919086)), (0.026, 0.068, cream)] {
        m.rod(trim, c, disc(0., 0., depth - 0.02), disc(0., 0., depth), r, 20., r * 0.94, true);
    }
    for i in 0..20 {
        let a = i as f64 * js::PI / 10.;
        m.rod(dark, FRAME, disc(0.069, a, 0.015), disc(0.081, a, 0.015), 0.0022, 4., 0.0022, false);
    }
    // 천장에 매입된 보조등 덮개와 좁은 통기 슬릿.
    for s in SIDES {
        m.housing(trim, cream, [s * 0.72, 3.302, -8.65], [0.344, 0.034, 0.612], 0.021, 'y', 2.);
        m.box_(indoor(0.23), rgb(0xa6b7ac), [s * 0.72, 3.282, -8.686], [0.166, 0.009, 0.351]);
        for i in 0..7 {
            m.box_(dark, FRAME, [s * 0.72, 3.281, -8.992 + i as f64 * 0.015], [0.164, 0.006, 0.006]);
        }
        m.tube(
            IRON,
            BLACK,
            &[
                [s * 0.71, 3.18, -9.685],
                [s * 0.71, 3.085, -9.662],
                [s * 0.71, 3.065, -9.646],
                [s * 0.71, 3.083, -9.628],
            ],
            0.004,
            6.,
            false,
        );
    }
}

// 앞창과 쪽창 위 내장면의 원래 분할을 따라 천장 가장자리를 만든다.
// 직사각형 천장판의 양쪽 앞 모서리가 경사진 지붕 밖으로 나가지 않도록 한다.
fn cab_header(s: f64, y: f64) -> Vec<V> {
    let edge = wind(3.19) + 0.119;
    let (a, b) = quarter_angles(3.19);
    let point = |u| quarter_vertex(s, y, u, 1.);
    let mut row = Vec::with_capacity(22);
    row.extend((0..=11).map(|i| point(edge * i as f64 / 11.)));
    row.extend((1..=6).map(|i| point(mix(edge, a, i as f64 / 6.))));
    row.extend((1..=3).map(|i| point(mix(a, b, i as f64 / 3.))));
    row.push(point(1.));
    row
}

fn cab_interior(m: &CoachMesh) {
    cab_lining(m);
    let wall = rgb(0xc9c9bd);
    let floor = rgb(0x49494c);
    let trim = CAB_LINING;
    m.box_(indoor(0.25), floor, [0., CAB_FLOOR - 0.052, -8.958], [2.745, 0.104, 2.696]);
    m.box_(trim, wall, [0., 2.372, -7.61], [2.835, 2.111, 0.064]);
    m.housing(trim, rgb(0x727b7b), [0., 2.286, -7.668], [0.739, 1.933, 0.056], 0.042, 'z', 3.);
    // 측면 사진의 후벽 상단은 밝은 불투명판과 가로 레일로 보인다.
    m.housing(trim, rgb(0xbebcb2), [0., 2.289, -7.699], [0.686, 1.886, 0.008], 0.024, 'z', 2.);
    m.box_(indoor(0.27), FRAME, [0., 3.263, -7.729], [0.974, 0.032, 0.036]);
    m.box_(trim, wall, [0., 3.283, -7.756], [1.006, 0.036, 0.029]);
    m.box_(STEEL, SILVER, [0.227, 2.184, -7.716], [0.122, 0.039, 0.049]);
    m.sheet(trim, wall, &top_at(CAB_CEILING), -1.372, JOIN, 1.372, -7.615, None);

    // 태양 가리개 축과 양쪽 지지대, 당김 손잡이.
    m.rod(
        STEEL,
        FRAME,
        [-0.883, 3.184, -9.716],
        [0.883, 3.184, -9.716],
        0.048,
        10.,
        0.048,
        true,
    );
    m.box_(indoor(0.32), rgb(0x858a81), [0., 3.117, -9.713], [1.722, 0.143, 0.016]);
    // 차광막의 하단과 당김 손잡이는 따로 내릴 수 있다.
    for s in SIDES {
        let jamb = CAB_EDGES;
        let reveal = jamb.map(|y| vec![nose(s * wind(y), y, -0.029), nose(s * (wind(y) + 0.119), y, -0.065)]);
        skin(m, trim, wall, &reveal, |p| [0., p[1], JOIN]);
        let trim_line = jamb.map(|y| nose(s * wind(y), y, -0.032));
        m.tube(RUBBERY, BLACK, &trim_line, 0.018, 6., false);
        crew_sheet(m, trim, wall, &side_at(s * 1.372), JOIN, 1.306, -7.611, 3.32);
        crew_sheet(
            m,
            CAB_LINING,
            rgb(0xbab8ae),
            &side_at(s * 1.356),
            CREW_Z - 0.296,
            1.331,
            CREW_Z + 0.296,
            3.155,
        );
        m.housing(
            indoor(0.26),
            BLACK,
            [s * 1.348, 2.13, CREW_Z + 0.135],
            [0.018, 0.143, 0.087],
            0.01,
            'x',
            2.,
        );
        m.rod(
            STEEL,
            SILVER,
            [s * 1.348, 2.13, CREW_Z + 0.135],
            [s * 1.309, 2.13, CREW_Z + 0.135],
            0.024,
            9.,
            0.018,
            true,
        );
        for y in [1.54, 2.092, 3.076] {
            m.rod(
                indoor(0.26),
                FRAME,
                [s * 1.353, y - 0.047, CREW_Z - 0.296],
                [s * 1.353, y + 0.047, CREW_Z - 0.296],
                0.012,
                6.,
                0.012,
                true,
            );
        }
        m.box_(indoor(0.28), SILVER, [s * 1.344, CAB_FLOOR + 0.013, CREW_Z], [0.069, 0.024, 0.64]);
        m.box_(indoor(0.24), FRAME, [s * 0.866, 3.234, -9.683], [0.037, 0.155, 0.105]);
    }
    // 운전실 안쪽 경사면의 빈틈을 막고 좌우 내장 패널을 옆문까지 연결한다.
    for s in SIDES {
        let cap = [3.19, 3.24, CAB_CEILING].map(|y| cab_header(s, y));
        skin(m, trim, wall, &cap, |p| [p[0] * 2., p[1], p[2] * 2. - JOIN]);
        let center = [0., CAB_CEILING, JOIN];
        for pair in cap[2].windows(2) {
            let (a, b) = if s > 0. { (0, 1) } else { (1, 0) };
            m.tri(trim, wall, center, pair[a], pair[b]);
        }
        m.tube(
            RUBBERY,
            BLACK,
            &[nose(s * 0.33, 2.207, -0.064), [s * 0.808, 3.105, -9.721], [s * 0.808, 3.21, -9.722]],
            0.005,
            5.,
            false,
        );
        // 차광막 위 점검 뚜껑의 양쪽 홈과 고정쇠.
        m.box_(indoor(0.31), BLACK, [s * 0.208, 3.277, -9.536], [0.176, 0.013, 0.035]);
        for z in [-9.428, -9.684] {
            m.rod(STEEL, FRAME, [s * 0.62, 3.283, z], [s * 0.62, 3.27, z], 0.013, 8., 0.01, true);
        }
    }
    m.housing(trim, rgb(0xbabbb1), [0., 3.301, -9.543], [1.371, 0.04, 0.349], 0.039, 'y', 3.);
    drivers_desk(m);
}

/// 압력계와 핸들 등의 국소 좌표다. 앞뒤 두 운전실이 형상을 공유하고 각 마디는 따로 움직인다.
type Control = (usize, &'static str, usize, Matrix4, Motion);
type Mechanism = (&'static str, Matrix4, Motion, Shapes);

fn driving_seat(m: &CoachMesh) {
    let cloth = rgb(0x212749);
    let thread = rgb(0xb8344e);
    let dim = indoor(0.34);
    let shell = indoor(0.29);
    // 의자와 함께 움직이는 슬라이드 받침 및 높이 조절 기둥.
    m.box_(IRON, FRAME, [0., 0.067, 0.], [0.37, 0.045, 0.269]);
    m.rod(IRON, FRAME, [0., 0.088, 0.], [0., 0.36, 0.], 0.097, 12., 0.074, true);
    m.rod(STEEL, SILVER, [0., 0.356, 0.], [0., 0.442, 0.], 0.068, 12., 0.068, true);
    m.housing(dim, cloth, [0., 0.487, 0.], [0.502, 0.12, 0.481], 0.045, 'y', 3.);
    // 방석의 줄무늬와 별개로, 운행 중 사진에서 등받이와 머리 받침에는 가로줄이 보인다.
    for i in -5..=5 {
        let x = i as f64 * 0.039;
        for offset in [0., 0.006] {
            let x = x + offset;
            m.sheet(dim, thread, &top_at(0.548), x, -0.211, x + 0.0023, 0.153, None);
        }
    }
    let back: Vec<Vec<V>> = [
        (0.462, 0.208, 0.178),
        (0.532, 0.259, 0.174),
        (0.633, 0.249, 0.184),
        (0.813, 0.245, 0.229),
        (1.028, 0.257, 0.26),
        (1.14, 0.202, 0.286),
        (1.159, 0.167, 0.289),
    ]
    .into_iter()
    .map(|(y, w, z)| {
        (0..=20)
            .map(|i| {
                let a = i as f64 * js::PI / 10.;
                let bent = |c: f64| c.signum() * c.abs().powf(0.62);
                [w * bent(js::cos(a)), y, z + 0.067 * bent(js::sin(a))]
            })
            .collect()
    })
    .collect();
    skin(m, shell, BLACK, &back, |p| [0., p[1], 0.174 + (p[1] - 0.53) * 0.18]);
    for (i, c) in [(0, BLACK), (back.len() - 1, cloth)] {
        for w in back[i].windows(2) {
            m.tri(dim, c, w[0], w[1], [0., w[0][1], back[i][0][2]]);
        }
    }
    let pad = |x: f64, y: f64| [x, y, 0.096 + 0.175 * (y - 0.57)];
    m.round(dim, cloth, &pad, 0., 0.824, 0.393, 0.549, 0.067, 4.);
    for i in 0..10 {
        let y = 0.579 + i as f64 * 0.052;
        let w = if i == 0 || i == 9 { 0.17 } else { 0.194 };
        for offset in [0., 0.007] {
            m.sheet(
                dim,
                thread,
                &|x, y| {
                    let [u, v, z] = pad(x, y);
                    [u, v, z - 0.001]
                },
                -w,
                y + offset,
                w,
                y + offset + 0.0028,
                None,
            );
        }
    }
    m.housing(shell, BLACK, [0., 1.302, 0.313], [0.306, 0.194, 0.119], 0.055, 'z', 3.);
    m.housing(dim, cloth, [0., 1.297, 0.264], [0.286, 0.166, 0.062], 0.04, 'z', 3.);
    for y in [1.249, 1.3, 1.351] {
        m.sheet(dim, thread, &flat_at(0.232), -0.12, y, 0.12, y + 0.003, None);
    }
    for s in SIDES {
        m.rod(
            STEEL,
            FRAME,
            [s * 0.086, 1.109, 0.276],
            [s * 0.086, 1.246, 0.313],
            0.012,
            7.,
            0.012,
            true,
        );
        m.rod(
            IRON,
            BLACK,
            [s * 0.239, 0.544, 0.133],
            [s * 0.272, 0.669, 0.143],
            0.014,
            7.,
            0.014,
            true,
        );
        m.housing(shell, BLACK, [s * 0.272, 0.674, 0.027], [0.054, 0.057, 0.312], 0.021, 'x', 2.);
        m.rod(
            STEEL,
            FRAME,
            [s * 0.262, 0.646, 0.143],
            [s * 0.284, 0.646, 0.143],
            0.015,
            7.,
            0.015,
            true,
        );
    }
}

/// 별도 조작값은 게임용이다. 역전기는 -1..1, 나머지는 0..1.
/// 속도계는 앞의 화면에 속한다. 물리 바늘 두 개는 우측 원형 압력계에서만 돈다.
fn cab_controls(powered: bool) -> Vec<Mechanism> {
    let moving = || {
        let m = mesh();
        lighting(&m, powered);
        m
    };
    let mut parts = Vec::new();
    let dark = indoor(0.31);
    let metal = indoor(0.52);
    for (name, position, angle) in LEVERS {
        let m = moving();
        let s = angle.signum();
        let pivot = [0., 0., 0.];
        let bar = [0., 0.092, -0.019 * s];
        m.rod(metal, SILVER, pivot, bar, 0.011, 10., 0.009, true);
        m.rod(dark, FRAME, pivot, [0., 0.035, -0.007 * s], 0.015, 9., 0.013, true);
        m.rod(
            dark,
            BLACK,
            [-0.059, bar[1], bar[2]],
            [0.059, bar[1], bar[2]],
            0.021,
            12.,
            0.021,
            true,
        );
        for d in SIDES {
            m.rod(
                metal,
                FRAME,
                [d * 0.042, bar[1], bar[2]],
                [d * 0.047, bar[1], bar[2]],
                0.022,
                10.,
                0.022,
                true,
            );
            ellipsoid(&m, dark, BLACK, [d * 0.058, bar[1], bar[2]], [0.011, 0.021, 0.021], 4);
        }
        parts.push((name, at(position), Motion::Turn([1., 0., 0.], angle), solid(m)));
    }
    let m = moving();
    m.rod(dark, BLACK, [0., 0., 0.], [0., 0.023, 0.], 0.014, 10., 0.012, true);
    m.housing(dark, BLACK, [0., 0.029, -0.021], [0.024, 0.02, 0.071], 0.008, 'y', 2.);
    m.box_(metal, LIP, [0., 0.04, -0.039], [0.004, 0.002, 0.022]);
    parts.push(("reverser", at(REVERSER), Motion::Turn([0., 1., 0.], 0.79), solid(m)));
    for (name, d, c, r) in [
        ("pressure_main", 0.003, BLACK, GAUGE_RADIUS - 0.012),
        ("pressure_brake", 0.009, RED, GAUGE_RADIUS - 0.017),
    ] {
        let m = moving();
        let p = |length: f64| [-length * js::sin(SCALE), length * js::cos(SCALE), 0.];
        m.rod(dark, c, p(-0.008), p(r), 0.0018, 5., 0.0006, true);
        let home = posed(
            v3(GAUGE[0], GAUGE[1] - d * js::sin(TILT), GAUGE[2] + d * js::cos(TILT)),
            Euler::new(TILT, 0., 0.),
        );
        parts.push((name, home, Motion::Turn([0., 0., 1.], -2. * SCALE), solid(m)));
    }
    for (i, name) in TOGGLES.into_iter().enumerate() {
        let m = moving();
        m.rod(metal, SILVER, [0., 0., 0.], [0., 0.026, 0.012], 0.003, 6., 0.004, true);
        m.rod(dark, BLACK, [0., 0.02, 0.009], [0., 0.029, 0.013], 0.005, 6., 0.004, true);
        parts.push((name, at(toggle(i)), Motion::Turn([1., 0., 0.], -0.84), solid(m)));
    }
    // 여섯 붉은 누름단추의 기능은 사진에서 확인되지 않아 위치만 구분한다.
    for (i, name) in ["button_1", "button_2", "button_3", "button_4", "button_5", "button_6"]
        .into_iter()
        .enumerate()
    {
        let m = moving();
        let position = if i == 5 { [0.037, 2.118, -10.195] } else { alarm(i) };
        let r = if i == 5 { 0.022 } else { 0.0165 };
        m.rod(dark, RED, [0., 0., 0.], [0., 0., 0.021], r, 12., r * 0.96, true);
        m.rod(
            metal,
            rgb(0xe04750),
            [0., 0., 0.021],
            [0., 0., 0.022],
            r * 0.78,
            10.,
            r * 0.69,
            true,
        );
        parts.push((name, at(position), Motion::Slide([0., 0., -0.011]), solid(m)));
    }
    // 누름단추의 표면만 움직이며, 테와 조명판은 탁상판에 고정한다.
    for (i, (name, c)) in DESK_KEYS.into_iter().enumerate() {
        let m = moving();
        m.rod(indoor(0.47), rgb(c), [0., 0., 0.], [0., 0.008, 0.], 0.0175, 9., 0.016, true);
        parts.push((name, at(key_at(i)), Motion::Slide([0., -0.004, 0.]), solid(m)));
    }
    for (s, name) in [(-1., "crew_handle_left"), (1., "crew_handle_right")] {
        let m = moving();
        m.tube(
            metal,
            SILVER,
            &[
                [0., 0., 0.],
                [-s * 0.021, 0., -0.013],
                [-s * 0.021, 0., -0.129],
                [-s * 0.01, 0., -0.143],
            ],
            0.012,
            8.,
            false,
        );
        parts.push((
            name,
            at([s * 1.309, 2.13, CREW_Z + 0.135]),
            Motion::Turn([1., 0., 0.], -0.57),
            solid(m),
        ));
    }
    let shade = moving();
    shade.box_(indoor(0.32), rgb(0x858a81), [0., 0.061, 0.], [1.722, 0.122, 0.008]);
    shade.box_(RUBBERY, GREASE, [0., 0., 0.], [1.732, 0.014, 0.028]);
    shade.box_(IRON, BLACK, [0., -0.015, 0.018], [0.167, 0.021, 0.032]);
    parts.push(("sunshade", at([0., 3.048, -9.696]), Motion::Slide([0., -0.116, 0.]), solid(shade)));
    let seat = moving();
    driving_seat(&seat);
    parts.push(("seat", at(SEAT), Motion::Slide([0., 0., 0.134]), solid(seat)));
    parts
}

// 등기구는 위로 가며 뒤로 휘는 검은 하우징 속에 아래 전조등, 위 후미등 순서로 들어간다.
fn lamps(m: &CoachMesh, glass: &CoachMesh, s: f64, near: bool, lights: Lights) {
    let lens = |u: f64, y: f64, depth: f64| nose(s * u, y, depth);
    let bounds = [
        [1.62, 0.391, 0.416],
        [1.66, 0.384, 0.535],
        [1.77, 0.413, 0.620],
        [1.91, 0.465, 0.676],
        [2.04, 0.532, 0.706],
        [2.19, 0.613, 0.741],
        [2.32, 0.684, 0.750],
        [2.41, 0.739, 0.744],
    ];
    let panel = |d| bounds.map(|[y, a, b]| (0..=5).map(|j| lens(mix(a, b, j as f64 / 5.), y, d)).collect::<Vec<_>>());
    skin(m, ENAMEL, BLACK, &panel(0.033), |p| [0., p[1], JOIN]);
    if near {
        let cover = panel(0.089);
        skin(glass, GLAZE, rgb(0x96978f), &cover, |p| [0., p[1], JOIN]);
        // 사선에서 덮개와 차체 사이로 바탕색이 비치지 않도록 양옆과 두 끝을 잇는다.
        let edge = |rows: &[Vec<V>]| {
            let mut outline: Vec<_> = rows.iter().map(|r| r[0]).collect();
            outline.extend(rows[rows.len() - 1][1..5].iter().copied());
            outline.extend(rows.iter().rev().map(|r| r[5]));
            outline.extend(rows[0][1..5].iter().rev().copied());
            outline
        };
        m.loft(RUBBERY, BLACK, &edge(&panel(-0.003)), &edge(&cover), true);
        for edge in [0, 5] {
            let lip: Vec<_> = cover.iter().map(|r| r[edge]).collect();
            m.tube(RUBBERY, BLACK, &lip, 0.015, 6., false);
        }
    }
    // 2중 반사경. u의 단위는 모선 각도의 비율이므로 세로와 가로 축척이 다르다.
    for (u, y, r, f, paint) in [
        (
            0.515,
            1.808,
            0.125,
            if lights.front { FRONT } else { GLAZE },
            if lights.front { rgb(0xfff3d5) } else { SILVER },
        ),
        (
            0.645,
            2.105,
            0.076,
            if lights.tail { TAIL } else { GLAZE },
            if lights.tail { rgb(0xff1712) } else { rgb(0x651424) },
        ),
    ] {
        let at = |d| move |x: f64, dy: f64| lens(u + x / 3.65 + dy * 0.25, y + dy, d);
        if near {
            m.round(STEEL, SILVER, &at(0.052), 0., 0., r * 2.6, r * 2.6, r * 1.3, 4.);
            m.ring(IRON, FRAME, &at(0.061), 0., 0., r * 2.45, r * 2.45, r * 1.22, r * 0.19);
        }
        m.round(f, paint, &at(0.071), 0., 0., r * 2., r * 2., r, if near { 4. } else { 2. });
    }
    if !near {
        let side = QUARTER.map(|[y, _, _]| {
            let (a, b) = quarter_angles(y);
            (0..=2).map(|j| lens(mix(a, b, j as f64 / 2.), y, 0.022)).collect::<Vec<_>>()
        });
        skin(m, MID_CAB_SIDE, SMOKE, &side, |p| [0., p[1], JOIN]);
    }
}

fn nose_detail(m: &CoachMesh, s: f64) {
    // 연결기 덮개, 작은 걸쇠와 힌지, 앞쪽 원형 통풍구 두 개.
    let line = |pts: &[[f64; 2]], radius| {
        let path = pts.iter().map(|[u, y]| nose(s * u, *y, 0.014)).collect::<Vec<_>>();
        m.tube(RUBBERY, GREASE, &path, radius, 5., false);
    };
    line(
        &[
            [0., 1.92],
            [0.09, 1.915],
            [0.18, 1.90],
            [0.26, 1.87],
            [0.32, 1.81],
            [0.36, 1.70],
            [0.373, 1.52],
            [0.373, 1.39],
            [0.373, 1.12],
            [0.373, 0.90],
            [0.373, 0.64],
        ],
        0.006,
    );
    line(
        &[
            [0.373, 1.12],
            [0.46, 1.12],
            [0.55, 1.12],
            [0.64, 1.12],
            [0.73, 1.12],
            [0.82, 1.12],
            [0.91, 1.12],
            [1., 1.12],
        ],
        0.006,
    );
    let clip = |x: f64, dy: f64| nose(s * (0.133 + x * 0.39), 1.852 + dy, 0.019);
    m.round(RUBBERY, BLACK, &clip, 0., 0., 0.046, 0.093, 0.008, 2.);
    m.rod(STEEL, SILVER, clip(0., -0.029), clip(0., 0.037), 0.011, 6., 0.011, true);
    for (u, y) in [(0.166, 1.629), (0.328, 0.806)] {
        let latch = |x: f64, dy: f64, relief| nose(s * (u + x * 0.34), y + dy, relief);
        for k in SIDES {
            m.rod(
                IRON,
                BLACK,
                latch(k * 0.052, 0.009, 0.),
                latch(k * 0.052, 0.009, 0.024),
                0.015,
                7.,
                0.012,
                true,
            );
        }
        let handle = [
            latch(-0.052, 0.009, 0.018),
            latch(-0.05, -0.012, 0.038),
            latch(-0.039, -0.019, 0.044),
            latch(0.039, -0.019, 0.044),
            latch(0.05, -0.012, 0.038),
            latch(0.052, 0.009, 0.018),
        ];
        m.tube(STEEL, FRAME, &handle, 0.007, 6., false);
    }
    let grille = |d| move |x: f64, dy: f64| nose(s * (0.101 + x * 0.405), 0.87 + dy, d);
    m.round(RUBBERY, rgb(0x4d181c), &grille(0.023), 0., 0., 0.248, 0.248, 0.124, 4.);
    m.ring(ENAMEL, rgb(0x9b1e2c), &grille(0.03), 0., 0., 0.276, 0.276, 0.138, 0.018);
    for i in -4..=4 {
        let y = i as f64 * 0.024;
        let r = (0.0139 - y * y).sqrt();
        m.sheet(ENAMEL, rgb(0x8f2028), &grille(0.035), -r, y - 0.005, r, y + 0.005, None);
    }
}

// 객실 쪽 세로 분할. 문과 창의 모서리에 구멍이 남지 않도록 바깥은 사각으로,
// 유리 쪽으로 안팎 두 겹의 고무와 경사진 둥근 테를 두른다.
fn pane<F: Fn(f64, f64) -> V>(m: &CoachMesh, glass: &CoachMesh, at: impl Fn(f64) -> F, z: f64, y: f64, w: f64, h: f64, near: bool) {
    let r = if w < 0.55 { 0.108 } else { 0.139 };
    let outside = at(0.);
    if near {
        m.ring_with(COATED, MASK, &outside, z, y, w, h, 0., 0.011, &at(0.004), r, 3.);
        m.ring_with(
            RUBBERY,
            BLACK,
            &at(0.004),
            z,
            y,
            w - 0.022,
            h - 0.022,
            r,
            0.049,
            &at(-0.024),
            r - 0.037,
            3.,
        );
        glass.round(GLAZE, SMOKE, &at(-0.024), z, y, w - 0.12, h - 0.12, r - 0.037, 3.);
    } else {
        m.ring_with(ENAMEL, MASK, &outside, z, y, w, h, 0., 0.038, &outside, r, 2.);
        m.round(MID_PANE, SMOKE, &outside, z, y, w - 0.076, h - 0.076, r, 2.);
    }
}

// 아래쪽에는 열 줄 가까운 은회색 요철, 그 위에는 꺾여 올라가는 흰 띠가 있다.
// 승강문 닫힘 상태에도 골 높이가 차체와 이어진다.
fn fluting(m: &CoachMesh, side: Surface, start: f64, end: f64, cab: bool, near: bool) {
    let taper = |y: f64| if cab { -5.97 + (y - 0.9) * 1.26 } else { start };
    let point = |z, y, lift: f64| {
        let mut p = side(z, y);
        p[0] += p[0].signum() * lift;
        p
    };
    let strip = |f, c, y: f64, top: f64, lo: f64, hi: f64| {
        m.quad(
            f,
            c,
            point(taper(y), y, lo),
            point(end, y, lo),
            point(end, top, hi),
            point(taper(top), top, hi),
            None,
            None,
            None,
        );
    };
    let n = if near { 9 } else { 5 };
    let ridge = if near { 0.004 } else { 0. };
    for j in 0..n {
        let y = 0.90 + 0.84 * j as f64 / n as f64;
        let h = 0.84 / n as f64;
        strip(STEEL, rgb(0x7b8591), y, y + h * 0.48, 0., ridge);
        strip(STEEL, SILVER, y + h * 0.48, y + h, ridge, 0.);
    }
    strip(COATED, LIP, 1.74, 1.89, 0., 0.);
    if cab {
        // 급하게 꺾이는 흰 띠 윗모서리는 사선에서 수평으로 부드럽게 돈다.
        let inside = side(taper(1.74), 1.74);
        let corner = taper(1.89) - 0.24;
        let run = (corner + 6.29) * 0.10 / 0.99;
        let mut previous = side(corner - run, 1.79);
        m.quad(
            COATED,
            LIP,
            side(-6.29, 0.90),
            side(-5.97, 0.90),
            inside,
            previous,
            None,
            None,
            None,
        );
        for t in [0.25, 0.5, 0.75, 1.] {
            let p = side(corner + run * (2. * t - 1.), 1.89 - 0.10 * (1. - t) * (1. - t));
            m.tri(COATED, LIP, previous, inside, p);
            previous = p;
        }
        m.tri(COATED, LIP, previous, inside, side(taper(1.89), 1.89));
    }
}

const CREW_Z: f64 = -8.408;
const CREW_FRONT: f64 = CREW_Z - 0.16;
const CREW_BACK: f64 = CREW_Z + 0.16;
const CREW_LOW: f64 = 2.366;
const CREW_HIGH: f64 = 3.126;

// 승무원문 뒤에서 검은 면의 경계가 지붕으로 올라간다. 문 옆의 기울기를
// 이어받아 꼭대기에서 완만하게 끝낸다. 경계는 측면 사진에서 읽은 근삿값이다.
const SHOULDER_CUT: f64 = -7.40;
fn roof_cut(y: f64) -> f64 {
    let h = y - 3.24;
    let slope = (SHOULDER_CUT + 7.63) / (3.24 - BAND);
    SHOULDER_CUT + slope * h * (1. - 0.5 * h / (ROOF - 3.24))
}

// 승무원문 창을 가로지르는 내장판과 외판의 해당 부분만 자른다.
fn crew_sheet(m: &CoachMesh, f: Finish, c: f64, side: Surface, z0: f64, y0: f64, z1: f64, y1: f64) {
    let (a, b) = (z0.max(CREW_FRONT), z1.min(CREW_BACK));
    let (lo, hi) = (y0.max(CREW_LOW), y1.min(CREW_HIGH));
    if a >= b || lo >= hi {
        m.sheet(f, c, side, z0, y0, z1, y1, None);
        return;
    }
    if z0 < a {
        m.sheet(f, c, side, z0, y0, a, y1, None);
    }
    if z1 > b {
        m.sheet(f, c, side, b, y0, z1, y1, None);
    }
    if y0 < lo {
        m.sheet(f, c, side, a, y0, b, lo, None);
    }
    if hi < y1 {
        m.sheet(f, c, side, a, hi, b, y1, None);
    }
}
fn crew_paint(m: &CoachMesh, side: Surface) {
    let lower = |z: f64| STRIPE_HEIGHT + STRIPE_SLOPE * (z - JOIN);
    let upper = |z: f64| mix(1.95, BAND, (z - JOIN) / (-7.63 - JOIN));
    for (a, b) in [(JOIN, CREW_FRONT), (CREW_BACK, -7.63)] {
        m.fill(ENAMEL, RED, side, &[[a, lower(a)], [b, lower(b)], [b, upper(b)], [a, upper(a)]]);
        m.fill(ENAMEL, MASK, side, &[[a, upper(a)], [b, upper(b)], [b, 3.24], [a, 3.24]]);
    }
    m.fill(
        ENAMEL,
        RED,
        side,
        &[
            [CREW_FRONT, lower(CREW_FRONT)],
            [CREW_BACK, lower(CREW_BACK)],
            [CREW_BACK, CREW_LOW],
            [CREW_FRONT, CREW_LOW],
        ],
    );
    m.sheet(ENAMEL, MASK, side, CREW_FRONT, CREW_HIGH, CREW_BACK, 3.24, None);
    // 창 위의 수평선과 사선을 접선으로 잇는다. 끝은 폭이 0이므로 삼각형으로 닫는다.
    let mut bottom = side(-7.63, lower(-7.63));
    let mut top = side(-7.63, BAND);
    let bend = 2. * (BAND - 2.94) / STRIPE_SLOPE;
    for t in [0., 0.25, 0.5, 0.75] {
        let z = -6.91 + bend * t;
        let next = side(z, BAND - (BAND - 2.94) * (1. - t) * (1. - t));
        let rim = side(z, BAND);
        m.quad(ENAMEL, RED, bottom, next, rim, top, None, None, None);
        (bottom, top) = (next, rim);
    }
    m.tri(ENAMEL, RED, bottom, side(-6.91 + bend, BAND), top);
    m.tri(ENAMEL, MASK, side(-7.63, BAND), side(SHOULDER_CUT, 3.24), side(-7.63, 3.24));
}
fn crew(m: &CoachMesh, s: f64, near: bool) {
    let side = |d| side_at(s * (HALF + d));
    let z = CREW_Z;
    // 붉은 띠는 운전실 승강문의 손잡이와 쪽창 사이를 비스듬하게 가른다.
    crew_paint(m, &side(0.005));
    m.ring_with(
        RUBBERY,
        BLACK,
        &side(0.014),
        z,
        2.251,
        0.651,
        1.997,
        0.021,
        0.031,
        &side(0.01),
        0.01,
        2.,
    );
    if !near {
        m.round(RUBBERY, BLACK, &side(0.014), z, 2.746, 0.337, 0.772, 0.023, 2.);
        m.round(GLAZE, SMOKE, &side(0.017), z, 2.746, 0.287, 0.713, 0.012, 2.);
        return;
    }
    let inside = side_at(s * 1.349);
    m.ring_with(
        RUBBERY,
        BLACK,
        &side(0.014),
        z,
        2.746,
        0.349,
        0.791,
        0.023,
        0.034,
        &side(-0.018),
        0.012,
        3.,
    );
    m.ring_with(
        indoor(0.31),
        MASK,
        &inside,
        z,
        2.746,
        0.349,
        0.791,
        0.023,
        0.034,
        &side(-0.018),
        0.012,
        3.,
    );

    let chrome = side(0.043);
    for v in [z - 0.325, z + 0.325] {
        m.rod(STEEL, SILVER, chrome(v, 1.45), chrome(v, 2.88), 0.015, 7., 0.015, true);
    }
    m.box_(IRON, BLACK, chrome(z, 3.271), [0.078, 0.033, 0.721]);
    m.box_(STEEL, SILVER, chrome(z, 1.303), [0.07, 0.042, 0.496]);
    m.round(IRON, rgb(0x711828), &side(0.025), z + 0.166, 2.119, 0.232, 0.213, 0.015, 2.);
    m.rod(
        STEEL,
        LIP,
        chrome(z + 0.062, 2.132),
        chrome(z + 0.24, 2.132),
        0.019,
        7.,
        0.019,
        true,
    );
    let joint = side(0.013);
    m.tube(
        IRON,
        GREASE,
        &[joint(-7.77, 2.39), joint(-7.77, 3.2), joint(-7.14, 3.2)],
        0.005,
        5.,
        false,
    );
    for i in 0..4 {
        m.rod(
            STEEL,
            FRAME,
            joint(-7.77, 2.47 + i as f64 * 0.22),
            side(0.02)(-7.77, 2.47 + i as f64 * 0.22),
            0.011,
            6.,
            0.011,
            true,
        );
    }
    // 승무원용 사다리.
    for d in SIDES {
        m.rod(
            STEEL,
            FRAME,
            [s * 1.41, 0.57, z + 0.21 * d],
            [s * 1.41, 0.91, z + 0.21 * d],
            0.014,
            6.,
            0.014,
            true,
        );
    }
    for y in [0.58, 0.754] {
        m.box_(STEEL, FRAME, [s * 1.411, y, z], [0.09, 0.022, 0.43]);
    }
}

fn shell(m: &CoachMesh, glass: &CoachMesh, car: Coach, s: f64, near: bool) {
    let (a, b, door) = (car.start(), car.end(), car.door());
    let (left, right) = (door - DOOR * 0.5, door + DOOR * 0.5);
    let at = |extra| side_at(s * (HALF + extra));
    let wall = at(0.);
    let sheet = |f, c, face: Surface, z0, y0, z1, y1| {
        if car.cab() && near {
            crew_sheet(m, f, c, face, z0, y0, z1, y1);
        } else {
            m.sheet(f, c, face, z0, y0, z1, y1, None);
        }
    };
    for (z0, z1) in [(a, left), (right, b)] {
        let mut cursor = z0;
        let fill = |cursor: f64, to: f64| {
            sheet(ENAMEL, MASK, &wall, cursor, SILL, to, HEAD);
        };
        for (lo, hi) in car.windows() {
            if lo < z0 || hi > z1 {
                continue;
            }
            fill(cursor, lo);
            pane(m, glass, at, (lo + hi) * 0.5, (SILL + HEAD) * 0.5, hi - lo, HEAD - SILL, near);
            cursor = hi;
        }
        fill(cursor, z1);
        sheet(ENAMEL, MASK, &wall, z0, 0.90, z1, SILL);
        sheet(ENAMEL, MASK, &wall, z0, HEAD, z1, BAND);
        sheet(ENAMEL, RED, &wall, z0, BAND, z1, 3.24);
        fluting(m, &at(0.003), z0, z1, car.cab() && z0 == a, near);
        if near {
            sheet(indoor(0.43), rgb(0xd5d4ca), &at(-0.117), z0, FLOOR, z1, SILL);
            sheet(indoor(0.43), LIP, &at(-0.117), z0, HEAD, z1, 3.24);
        }
    }
    if car.cab() {
        crew(m, s, near);
        // 프리셋의 글자 마크. 먼 모형(conventional.rs)과 같은 자리다.
        paint(m, Operator::Intercity, Slot::WordOnDark, &side_at(s * (HALF + 0.022)), -7.14, 1.489, -s * 0.66, 0.247);
    }
    // 어깨를 지붕까지 감는다. 전두부 맨 위의 검은 도색은 운전실 뒤에서 끝난다.
    let mut front = vec![];
    let mut roof = vec![];
    for &[y, x, _] in &PROFILE[10..] {
        let cut = if car.cab() { roof_cut(y) } else { a };
        if car.cab() {
            front.push(vec![[s * x, y, a], [s * x, y, cut]]);
        }
        roof.push(vec![[s * x, y, cut], [s * x, y, b]]);
    }
    let axis = |p: V| [0., 3.21, p[2]];
    if car.cab() {
        skin(m, ENAMEL, MASK, &front, axis);
    }
    skin(m, ENAMEL, RED, &roof, axis);
    // 문틀과 계단실. 닫힌 문짝과 상단 레일은 별도 마디.
    let jamb = at(0.005);
    for (z, dir) in [(left, -1.), (right, 1.)] {
        m.box_(RUBBERY, BLACK, jamb(z + dir * 0.024, 1.98), [0.053, 2.48, 0.048]);
        if near {
            m.box_(STEEL, SILVER, [s * 1.286, 1.98, z + dir * 0.04], [0.57, 2.43, 0.076]);
            let grab = |x, y| [s * x, y, z - dir * 0.047];
            m.tube(
                STEEL,
                LIP,
                &[grab(1.42, 1.435), grab(1.416, 1.475), grab(1.416, 2.351), grab(1.42, 2.387)],
                0.016,
                7.,
                false,
            );
        }
    }
    m.box_(IRON, rgb(0x71202d), jamb(door, 3.234), [0.091, 0.041, 1.115]);
    m.sheet(ENAMEL, RED, &wall, left, 3.215, right, 3.24, None);
    m.box_(IRON, GREASE, [s * 1.237, 0.544, door], [0.563, 0.327, 0.909]);
    if near {
        for j in 0..3 {
            let x = s * (1.47 - j as f64 * 0.19);
            let y = 0.799 + j as f64 * 0.18;
            m.box_(STEEL, SILVER, [x, y - 0.091, door], [0.19, 0.18, DOOR]);
            m.box_(STEEL, LIP, [x, y, door], [0.195, 0.021, DOOR]);
            for d in SIDES {
                m.box_(RUBBERY, FRAME, [x + d * 0.044, y + 0.013, door], [0.012, 0.005, 0.88]);
            }
        }
        m.box_(STEEL, LIP, [s * 1.34, 0.65, door + door.signum() * 0.783], [0.347, 0.321, 0.271]);
        m.ring(IRON, BLACK, &jamb, door + door.signum() * 0.764, 1.312, 0.173, 0.147, 0.012, 0.009);
    }
}

// Car::doors의 양의 z 이동을 항상 객실 쪽으로 돌린다. x축 180도 회전으로 좌우를
// 그대로 두고 문짝을 만들 때 y와 z를 역변환한다. 카드는 고정된 벽 쪽에 붙는다.
fn leaf(s: f64, reverse: bool, near: bool, powered: bool) -> Shapes {
    let (m, glass) = (mesh(), mesh());
    lighting(&m, powered);
    let at = |extra: f64| {
        move |z: f64, y: f64| {
            let x = s * (HALF + 0.009 + extra);
            if reverse { [x, 4. - y, -z] } else { [x, y, z] }
        }
    };
    let w = DOOR * 0.5;
    let panel = at(0.);
    for (a, b, bottom, top, color) in [
        (-w, w, 0.74, 0.9, FRAME),
        (-w, w, 1.89, 1.96, MASK),
        (-w, -0.202, 1.96, 2.686, MASK),
        (0.202, w, 1.96, 2.686, MASK),
        (-w, w, 2.686, BAND, MASK),
        (-w, w, BAND, 3.218, RED),
    ] {
        m.sheet(ENAMEL, color, &panel, a, bottom, b, top, None);
    }
    fluting(&m, &panel, -w, w, false, near);
    pane(&m, &glass, at, 0., 2.323, 0.404, 0.726, near);
    if near {
        for d in SIDES {
            m.quad(
                RUBBERY,
                BLACK,
                panel(d * w, 0.74),
                panel(d * w, 3.218),
                at(-0.047)(d * w, 3.218),
                at(-0.047)(d * w, 0.74),
                None,
                None,
                None,
            );
        }
        let inner = at(-0.047);
        for (a, b, lo, hi) in [
            (-w, w, 0.74, 1.96),
            (-w, -0.202, 1.96, 2.686),
            (0.202, w, 1.96, 2.686),
            (-w, w, 2.686, 3.218),
        ] {
            m.sheet(indoor(0.47), RED, &inner, a, lo, b, hi, None);
        }
        m.ring_with(RUBBERY, BLACK, &inner, 0., 2.323, 0.422, 0.748, 0.098, 0.049, &at(-0.024), 0.07, 3.);
        let sign = if reverse { -1. } else { 1. };
        m.sheet(IRON, BLACK, &at(0.003), 0.339 * sign, 1.138, 0.365 * sign, 1.255, None);
        m.round(STEEL, FRAME, &at(0.005), 0.239 * sign, 1.299, 0.047, 0.047, 0.022, 2.);
        m.round(STEEL, LIP, &at(0.008), 0.239 * sign, 1.299, 0.02, 0.02, 0.01, 2.);
    }
    Shapes::pack(m, glass, mesh())
}

const FRONT_GLASS: &str = "itx windscreen";
const INNER_GLASS: &str = "itx inner windscreen";
const SIDE_GLASS: &str = "itx cab side glass";
const CAB_LIGHT: &str = "itx cab light";
const ROOM_LIGHT: &str = "itx saloon light";
const MARKER: &str = "itx side marker";
const LAMP_X: f64 = 0.457;
const LAMP_WIDTH: f64 = 0.286;

// 객실 천장 중앙의 원형 매입등 사이에 두 칸씩 붙인 환기구가 반복된다.
// 창 피치와 등을 한 화면에서 비교한 간격이며 차종별 시공 치수는 미확인이다.
fn downlights(spec: Coach) -> impl Iterator<Item = f64> {
    (1..spec.rows() - 1).step_by(4).map(move |row| spec.row(row))
}

fn saloon_lights(m: &CoachMesh, spec: Coach) {
    let center = (spec.row(0) + spec.row(spec.rows() - 1)) * 0.5;
    let length = (spec.rows() - 1) as f64 * PITCH + 1.04;
    for s in SIDES {
        m.box_(
            indoor(1.73),
            rgb(0xfff8eb),
            [s * LAMP_X, 3.242, center],
            [LAMP_WIDTH, 0.033, length],
        );
    }
    for z in downlights(spec) {
        m.rod(indoor(1.42), rgb(0xfffcf4), [0., 3.183, z], [0., 3.198, z], 0.047, 10., 0.049, true);
    }
}

// 앞유리의 안팎은 같은 곡면을 반대 방향에서 본다. 쪽창과 승무원문 유리는 양면을 유지한다.
type Pane = std::sync::Arc<super::CoachGeometry>;
struct CabGlass {
    front: Pane,
    sides: Pane,
}
fn cab_glass() -> CabGlass {
    let (front, sides) = (mesh(), mesh());
    for s in SIDES {
        windscreen(&front, s, true);
        let pane = QUARTER.map(|[y, _, _]| quarter_row(s, y, 0.16));
        skin(&sides, GLAZE, SMOKE, &pane, |p| [0., p[1], JOIN]);
        sides.round(GLAZE, SMOKE, &side_at(s * (HALF - 0.018)), CREW_Z, 2.746, 0.281, 0.723, 0.012, 3.);
    }
    CabGlass {
        front: Pane::new(front.take().body),
        sides: Pane::new(sides.take().body),
    }
}
fn fixtures(model: &mut Model, car: &mut Car, spec: Coach, node: usize, switches: Lights, glass: &CabGlass) {
    let dark = BODY[car.turned as usize];
    let mut push = |geometry: Pane, material: Mat| {
        let mut draw = Draw::new(Shape::Coach(geometry), material);
        (draw.node, draw.visible, draw.receive_shadow) = (node, false, true);
        car.near.push(model.push(draw));
    };
    if spec.cab() {
        push(glass.sides.clone(), mat(SIDE_GLASS));
        push(glass.front.clone(), mat(INNER_GLASS));
        push(glass.front.clone(), mat(FRONT_GLASS));
        let lights = mesh();
        lighting(&lights, switches.cab);
        lights.box_(indoor(0.98), LIP, [0., 3.286, -8.432], [0.653, 0.027, 0.137]);
        push(
            std::sync::Arc::new(lights.take().body),
            if switches.cab { mat(CAB_LIGHT) } else { dark },
        );
    }
    let (lights, markers) = (mesh(), mesh());
    lighting(&lights, switches.saloon);
    lighting(&markers, switches.markers);
    saloon_lights(&lights, spec);
    for s in SIDES {
        lights.box_(indoor(1.47), LIP, [s * 1.297, 3.162, spec.door()], [0.271, 0.028, 0.157]);
        markers.rod(
            finish(0.2, 0., 1.12, 4.),
            RED,
            [s * 1.642, 3.223, 0.],
            [s * 1.647, 3.223, 0.],
            0.018,
            8.,
            0.018,
            true,
        );
    }
    push(
        std::sync::Arc::new(lights.take().body),
        if switches.saloon { mat(ROOM_LIGHT) } else { dark },
    );
    push(
        std::sync::Arc::new(markers.take().body),
        if switches.markers { mat(MARKER) } else { dark },
    );
}

const LABEL: Mat = mat("itx labels");
// 같은 줄의 차호·왼쪽 호차판·오른쪽 호차판·전광판을 분리해 반대쪽 화살표도 정방향으로 읽힌다.
fn seat_column(side: f64) -> f64 {
    if side < 0. { 119. } else { 211. }
}
fn glazing(kit: &Surfaces) {
    if !kit.has(WINDOW) {
        kit.set(
            "itx window",
            Material {
                vertex_colors: true,
                transparent: true,
                depth_write: false,
                opacity: 0.53,
                side: Side::Double,
                roughness: 0.103,
                metalness: 0.105,
                ..Material::standard()
            },
        );
    }
    // 승강장에서는 앞창에 지붕이 강하게 비치고, 실내가 밝으면 차양과 뒤 벽이 희미하게 보인다.
    // 불투명도는 사진을 참고한 추정치다. 투명 재질의 화면 반사 마스크는 광택 1에서만 켜진다.
    for (name, side, opacity, polish) in [
        (FRONT_GLASS, Side::Front, 0.72, 1.),
        (INNER_GLASS, Side::Back, 0.245, 0.80),
        (SIDE_GLASS, Side::Double, 0.245, 0.80),
    ] {
        if kit.has(mat(name)) {
            continue;
        }
        // set은 모든 면을 양면으로 바꾼다. 외측 착색이 운전석 시야에 겹치지 않게 한다.
        kit.set_apart(
            name,
            Material {
                vertex_colors: true,
                transparent: true,
                depth_write: false,
                force_single_pass: true,
                opacity,
                side,
                polish,
                env_map_intensity: 1.22,
                roughness: 0.06,
                metalness: 0.07,
                ..Material::standard()
            },
        );
    }
}

fn fittings(kit: &Surfaces) {
    glazing(kit);
    for (name, tint, brightness) in [(CAB_LIGHT, 0xfff2dc, 0.32), (ROOM_LIGHT, 0xfff8eb, 1.57), (MARKER, 0xff3324, 0.9)] {
        if !kit.has(mat(name)) {
            kit.set(
                name,
                Material {
                    vertex_colors: true,
                    emissive: color(tint),
                    emissive_intensity: brightness,
                    roughness: 0.26,
                    ..Material::standard()
                },
            );
        }
    }
    if kit.has(LABEL) {
        return;
    }
    // 전광판 윗줄 왼쪽은 호차, 오른쪽은 열번, 아랫줄은 행선이다.
    // 차종마다 공유하는 이 그림에는 호차만 적고, 열번과 행선 칸은 signs.rs가 열차마다 그린다.
    use super::{Align, Arc, Baseline, Font, LETTERS, canvas_map, color, hex};
    let atlas = |lit| {
        canvas_map(512., 512., |c, w, h| {
            c.clear_rect(0., 0., w, h);
            if lit {
                c.set_fill_style(hex(0x000000));
                c.fill_rect(0., 0., w, h);
            }
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            let write = |s: &str, x, y, size, tint| {
                c.set_fill_style(hex(tint));
                c.set_font(Font::new(LETTERS, 700, size));
                c.fill_text(s, x, y, None);
            };
            for (i, n) in [0, 1, 2, 3, 4, 9].into_iter().enumerate() {
                let y = i as f64 * 80.;
                let car = Coach { number: i + 1 };
                if !lit {
                    write(&format!("21060{n}"), 58., y + 40., 26., 0xf3f1e8);
                    for side in SIDES {
                        let x = seat_column(side) + 44.;
                        c.set_fill_style(hex(0x1b4591));
                        c.fill_rect(x - 42., y + 2., 84., 36.);
                        c.set_fill_style(hex(0xf7efdb));
                        c.fill_rect(x - 42., y + 40., 84., 38.);
                        write(&format!("{}호차", car.number), x, y + 15., 21., 0xffffff);
                        write("car number", x, y + 31., 10., 0xffffff);
                        write("좌석번호", x, y + 48., 13., 0x18335c);
                        write(&car.seat_range(side), x, y + 67., 18., 0x102d57);
                    }
                    c.set_fill_style(hex(0x171513));
                    c.fill_rect(307., y + 2., 201., 76.);
                }
                let green = 0x68eb68;
                c.set_stroke_style(hex(green));
                c.set_line_width(2.);
                c.begin_path();
                c.round_rect(315., y + 8., 34., 29., 2.);
                c.stroke();
                write(&car.number.to_string(), 332., y + 23., 27., 0xffb02a);
                write("호차", 381., y + 23., 27., green);
                c.set_fill_style(hex(if lit { 0x000000 } else { 0x080d10 }));
                for j in 0..39 {
                    c.fill_rect(311. + j as f64 * 5., y + 5., 0.85, 70.);
                }
                for j in 0..14 {
                    c.fill_rect(311., y + 5. + j as f64 * 5., 193., 0.85);
                }
            }
            if !lit {
                write("06", 245., 496., 29., 0xa5a6a7);
            }
        })
    };
    kit.set(
        "itx labels",
        Material {
            map: Some(Arc::new(atlas(false))),
            emissive_map: Some(Arc::new(atlas(true))),
            emissive: color(0xffffff),
            emissive_intensity: 1.4,
            side: Side::Double,
            roughness: 0.44,
            polygon_offset: Some([-1., -2.]),
            transparent: true,
            depth_write: false,
            ..Material::standard()
        },
    );
}

/// 전광판의 너비와 높이(m), 그 가운데의 앞뒤 자리와 높이.
const BOARD: [f64; 2] = [0.46, 0.185];
fn board_at(car: Coach) -> [f64; 2] {
    [car.door() - 1.842 * car.door().signum(), if car.collector() { 1.47 } else { 2.34 }]
}
/// 전광판에서 열차마다 다른 칸.
fn boards(car: Coach) -> CoachMesh {
    let text = mesh();
    let [panel, y] = board_at(car);
    for s in SIDES {
        let side = side_at(s * (HALF + 0.017));
        for cell in signs::Face::Itx.cells() {
            let [across, up, w, h] = signs::place(cell, BOARD);
            text.sticker(COATED, cell, &|u, h| side(panel - s * u, h), across, y + up, w, h);
        }
    }
    text
}

fn markings(m: &CoachMesh, text: &CoachMesh, car: Coach, s: f64, information: bool) {
    let d = car.door();
    let side = |extra| side_at(s * (HALF + extra));
    let label = |left, width, height, z, y, w, h, offset| {
        let uv = [left, (car.number - 1) as f64 * 80. + (80. - height) * 0.5, width, height].map(|v| v / 512.);
        text.sticker(COATED, uv, &|u, h| side(offset)(z - s * u, h), 0., y, w, h);
    };
    let [panel, panel_y] = board_at(car);
    m.round(RUBBERY, BLACK, &side(0.01), panel, panel_y, 0.541, 0.244, 0.027, 3.);
    m.ring(STEEL, FRAME, &side(0.013), panel, panel_y, 0.527, 0.233, 0.021, 0.013);
    let lead = signs::Face::Itx.lead();
    let uv = if information {
        signs::within([305., (car.number - 1) as f64 * 80., 205., 80.].map(|v| v / 512.), lead)
    } else {
        // 기존 캔버스의 비어 있는 여백을 가리키면 꺼진 흑색 표시기와 인쇄 차호만 남는다.
        [0.06, 0.954, 0.15, 0.032]
    };
    let [across, up, w, h] = signs::place(lead, BOARD);
    text.sticker(COATED, uv, &|u, h| side(0.017)(panel - s * u, h), across, panel_y + up, w, h);
    label(seat_column(s), 88., 80., d + 0.811 * d.signum(), 2.01, 0.202, 0.19, 0.013);
    label(0., 116., 46., 0., 1.356, 0.592, 0.181, 0.01);
    if car.cab() {
        text.sticker(
            COATED,
            [219., 480., 52., 32.].map(|v| v / 512.),
            &|u, y| nose(0.797 * s - u / 3.85, y, 0.022),
            0.,
            2.063,
            0.171,
            0.123,
        );
    }
    // 3등 측등과 작은 환기 그릴.
    m.box_(STEEL, FRAME, side(0.027)(0., 3.228), [0.05, 0.216, 0.101]);
    for i in 0..3 {
        let y = 3.153 + 0.07 * i as f64;
        m.rod(
            GLAZE,
            [RED, rgb(0xcc922e), rgb(0x9eafab)][i],
            side(0.047)(0., y),
            side(0.068)(0., y),
            0.023,
            8.,
            0.021,
            true,
        );
    }
    m.box_(STEEL, FRAME, side(0.014)(0.47, 3.219), [0.026, 0.137, 0.283]);
    for j in 0..5 {
        let y = 3.165 + 0.024 * j as f64;
        m.sheet(STEEL, SILVER, &side(0.029), 0.335, y, 0.608, y + 0.012, None);
    }
}

// 고정 좌석의 중앙 열은 양쪽 면이 온전하다. 방위는 부모 차량 마디에서 맞추고
// 의자 메시만 여섯 객차가 공유한다. 휠체어 자리, 짐칸과 승객은 차마다 다르다.
const BANK: std::ops::Range<usize> = 3..14;
// 남색 등판의 가운데는 비교적 평평하고 양옆은 머리 높이에서 앞으로 나온다.
// 높이는 좌판과 창턱에 대한 비례값이다. 좌석 열의 방향은 f, 통로 쪽은 -s다.
const SEAT_X: [f64; 2] = [0.598, 1.14];
const UPHOLSTERY: f64 = rgb(0x202444);
fn saloon_seat(m: &CoachMesh, x: f64, z: f64, f: f64, aisle: bool) {
    let decor = Decor::Saemaeul;
    let cloth = decor.material(Skin::Cloth, indoor(0.44));
    let plastic = indoor(0.34);
    let dark = rgb(0x191c2a);
    let at = |u, h, reach| [x + u, FLOOR + h, z + f * reach];
    let back = |u, h, d| at(u, h, d - 0.17 - (h - 0.40) * 0.27);
    let outline = |h, w: f64, wing| {
        [
            (-w, 0.018),
            (-w * 0.91, wing),
            (-0.186, 0.056),
            (0.186, 0.056),
            (w * 0.91, wing),
            (w, 0.018),
            (w, -0.035),
            (0.86 * w, -0.056),
            (-0.86 * w, -0.056),
            (-w, -0.035),
            (-w, 0.018),
        ]
        .into_iter()
        .map(|(u, d)| back(u, h, d))
        .collect::<Vec<_>>()
    };
    let rows = [
        // 마감 단면은 가운데를 잇는 삼각형이 겹치지 않도록 볼록하게 닫는다.
        outline(0.343, 0.236, 0.056),
        outline(0.61, 0.232, 0.063),
        outline(0.825, 0.228, 0.069),
        outline(1.03, 0.245, 0.113),
        outline(1.154, 0.245, 0.122),
        outline(1.195, 0.213, 0.056),
    ];
    skin(m, cloth, UPHOLSTERY, &rows, |p| back(0., p[1] - FLOOR, 0.));
    for (i, dir) in [(0, -f), (rows.len() - 1, f)] {
        let center = back(0., rows[i][0][1] - FLOOR, 0.);
        for pair in rows[i].windows(2) {
            let k = usize::from(dir < 0.);
            m.tri(cloth, UPHOLSTERY, center, pair[k], pair[1 - k]);
        }
    }
    // 공용 좌판과 같은 단면을 유지하면서 등판과 동일한 천으로 마감한다.
    m.housing(cloth, UPHOLSTERY, at(0., 0.40, 0.07), [0.48, 0.13, 0.48], 0.05, 'y', 2.);
    for j in 0..6 {
        let u = -0.165 + 0.066 * j as f64;
        let tone = if j % 3 == 1 { rgb(0x636879) } else { rgb(0xa72c38) };
        m.quad(
            cloth,
            tone,
            at(u - 0.018 * f, 0.4665, -0.091),
            at(u + 0.018 * f, 0.4665, 0.258),
            at(u + 0.024 * f, 0.4665, 0.258),
            at(u - 0.012 * f, 0.4665, -0.091),
            None,
            None,
            None,
        );
    }
    // 붉은색과 회색 가는 물결. 무늬는 등판의 평평한 폭 안으로 한정한다.
    let thread = decor.material(Skin::Cloth, indoor(0.48));
    for i in 0..7 {
        let h = 0.52 + i as f64 * 0.067;
        let (tone, dy) = if i % 2 == 0 {
            (rgb(0xa22a38), 0.025)
        } else {
            (rgb(0x64677f), -0.021)
        };
        let wave = [(-0.185, h - dy), (-0.062, h + dy * 0.13), (0.060, h - dy * 0.12), (0.185, h + dy)];
        for dir in SIDES {
            if dir < 0. && i < 3 {
                continue;
            }
            for p in wave.windows(2) {
                let a = usize::from(dir * f < 0.);
                let point = |j: usize, v| back(p[j].0, p[j].1 + v, dir * 0.0575);
                m.quad(
                    thread,
                    tone,
                    point(a, 0.),
                    point(1 - a, 0.),
                    point(1 - a, 0.006),
                    point(a, 0.006),
                    None,
                    None,
                    None,
                );
            }
        }
    }
    // 붉은 머리 쿠션과 그 위를 넘어 뒤로 접히는 무지 흰 덮개.
    m.housing(cloth, rgb(0x9d2331), back(0., 1.063, 0.078), [0.316, 0.148, 0.084], 0.038, 'z', 2.);
    let drape = |u| {
        [
            (0.899, 0.066),
            (0.991, 0.119),
            (1.134, 0.148),
            (1.193, 0.09),
            (1.201, 0.046),
            (1.194, -0.049),
            (1.188, -0.061),
            (1.018, -0.063),
        ]
        .map(|(h, d)| back(u, h, d))
    };
    let cover = decor.material(Skin::Cloth, indoor(0.58));
    m.loft(cover, rgb(0xe9e6de), &drape(0.118 * f), &drape(-0.118 * f), false);
    if aisle {
        let top = |h| back(-x.signum() * 0.168, h, -0.008);
        m.rod(plastic, dark, top(1.177), top(1.232), 0.034, 7., 0.018, true);
    }

    // 등뒤의 검은 잡지 주머니와 접힌 종이 윗단, 낮은 발받침.
    let rear = |u, h| back(u, h, -0.065);
    m.ring_with(
        plastic,
        dark,
        &|u, h| back(u, h, -0.052),
        0.,
        0.523,
        0.358,
        0.305,
        0.033,
        0.01,
        &rear,
        0.023,
        2.,
    );
    m.round(plastic, dark, &rear, 0., 0.523, 0.338, 0.285, 0.023, 2.);
    m.sheet(
        indoor(0.48),
        LIP,
        &|u, h| back(u, h, -0.063 - 0.06 * (h - 0.515)),
        -0.12,
        0.515,
        0.137,
        0.65,
        None,
    );
    let pocket = |u, h| back(u, h, -0.072 - (h - 0.38) * 0.121);
    m.ring_with(plastic, BLACK, &rear, 0., 0.481, 0.336, 0.191, 0.021, 0.01, &pocket, 0.011, 2.);
    m.round(plastic, BLACK, &pocket, 0., 0.481, 0.316, 0.171, 0.011, 2.);
    m.box_(plastic, FRAME, at(0., 0.17, -0.042), [0.126, 0.34, 0.295]);
    m.rod(plastic, FRAME, at(0., 0.312, -0.10), at(0., 0.137, -0.346), 0.026, 6., 0.019, true);
    m.rod(
        plastic,
        dark,
        at(-0.144, 0.137, -0.346),
        at(0.144, 0.137, -0.346),
        0.029,
        7.,
        0.029,
        true,
    );
}

fn seat_pair(m: &CoachMesh, s: f64, z: f64, f: f64) {
    for (k, x) in SEAT_X.into_iter().enumerate() {
        saloon_seat(m, x * s, z, f, k == 0);
    }
    // 두 좌석이 팔걸이 하나를 공유한다. 통로는 양쪽 합쳐 608 mm를 비운다.
    m.box_(
        indoor(0.35),
        FRAME,
        [s * 0.869, FLOOR + 0.301, z - f * 0.058],
        [1.081, 0.076, 0.152],
    );
    for (i, offset) in [0.333, 0.869, 1.405].into_iter().enumerate() {
        let p = |h, d| [s * offset, FLOOR + h, z + f * d];
        let tone = if i == 1 { rgb(0x545968) } else { rgb(0x22263a) };
        m.housing(indoor(0.4), tone, p(0.603, 0.048), [0.05, 0.069, 0.405], 0.027, 'x', 2.);
        m.box_(indoor(0.55), SILVER, p(0.637, 0.051), [0.034, 0.006, 0.351]);
        m.tube(
            indoor(0.33),
            BLACK,
            &[p(0.593, -0.113), p(0.474, -0.103), p(0.34, -0.049), p(0.307, 0.001)],
            0.022,
            6.,
            false,
        );
    }
}
fn seat_bank(powered: bool) -> Shapes {
    let m = mesh();
    lighting(&m, powered);
    for r in BANK {
        for s in SIDES {
            seat_pair(&m, s, (r as f64 - 8.) * PITCH, -1.);
        }
    }
    solid(m)
}
fn rack(m: &CoachMesh, s: f64, z: f64) {
    let lining = indoor(0.42);
    let x = s * 0.957;
    for d in SIDES {
        m.housing(lining, LIP, [x + d * 0.366, 1.706, z], [0.046, 1.082, 0.621], 0.115, 'x', 3.);
        m.box_(lining, SILVER, [x, 1.69, z + d * 0.272], [0.708, 0.042, 0.025]);
        m.box_(lining, SILVER, [x, 2.218, z + d * 0.209], [0.708, 0.036, 0.022]);
    }
    for k in -4..=4 {
        let x = x + 0.074 * k as f64;
        m.rod(STEEL, SILVER, [x, 1.689, z - 0.269], [x, 1.689, z + 0.269], 0.011, 6., 0.011, true);
    }
}

fn vestibule(m: &CoachMesh, car: Coach, first: f64, last: f64) {
    let panel = indoor(0.46);
    let trim = indoor(0.34);
    let natural = rgb(0xdcded9);
    let strip = rgb(0xfffae9);
    // 유리 미닫이문은 통행 상태로 양쪽 벽 뒤로 들어간 모습이다.
    for (z, f) in [(first, -1.), (last, 1.)] {
        for s in SIDES {
            m.box_(panel, natural, [s * 0.941, 2.211, z], [1.021, 2.114, 0.039]);
            m.box_(trim, SILVER, [s * 0.43, 2.055, z], [0.035, 1.791, 0.071]);
            m.box_(trim, SMOKE, [s * 0.568, 2.246, z - f * 0.026], [0.268, 1.252, 0.012]);
            for h in [1.88, 1.922, 1.964, 2.006] {
                m.box_(panel, LIP, [s * 0.566, h, z - f * 0.034], [0.267, 0.015, 0.008]);
            }
            m.box_(trim, FRAME, [s * 0.753, 2.19, z - f * 0.026], [0.057, 0.149, 0.018]);
            m.box_(indoor(0.92), LIP, [s * 0.753, 2.19, z - f * 0.037], [0.032, 0.108, 0.007]);
        }
        m.box_(panel, natural, [0., 3.108, z], [0.878, 0.343, 0.063]);
        m.box_(trim, BLACK, [0., 3.108, z], [0.376, 0.2275, 0.085]);
        m.box_(STEEL, SILVER, [0., FLOOR + 0.003, z], [0.852, 0.008, 0.099]);
    }
    // 연결 통로 천장 끝은 차체 끝판에서 15 mm 물려 두 면이 겹치지 않게 한다.
    let inset = car.end() - 0.015;
    for (a, b) in [(if car.cab() { -7.578 } else { -inset }, first), (last, inset)] {
        let center = (a + b) * 0.5;
        let length = b - a;
        m.box_(panel, natural, [0., 3.32, center], [2.876, 0.092, length]);
        m.box_(indoor(1.42), strip, [0., 3.259, center], [0.279, 0.025, length * 0.7]);
    }
    // 승강대와 닿는 구획. 선두·후미의 화장실과 수유실, 3호차의 넓은 화장실,
    // 3·4호차 사이의 승무원실과 자판기를 서로 다른 길이로 나눈다.
    let room = |s: f64, a: f64, b: f64, wide: bool| {
        let span = b - a;
        let z = (a + b) * 0.5;
        let x = s * 0.944;
        m.housing(
            panel,
            natural,
            [x, 2.202, z],
            [1.012, 2.088, span],
            if wide { 0.302 } else { 0.073 },
            'y',
            3.,
        );
        m.housing(
            trim,
            SILVER,
            [x, 1.23, z],
            [1.019, 0.133, span + 0.004],
            if wide { 0.302 } else { 0.073 },
            'y',
            3.,
        );
        let side = side_at(s * 0.435);
        m.ring_with(
            trim,
            FRAME,
            &side,
            z,
            2.143,
            if wide { 0.953 } else { 0.704 },
            1.897,
            0.046,
            0.014,
            &side,
            0.03,
            2.,
        );
        m.round(trim, MASK, &side, z, 2.575, 0.171, 0.141, 0.019, 2.);
        m.box_(STEEL, SILVER, [s * 0.408, 2.156, z + 0.272], [0.054, 0.034, 0.153]);
        m.box_(indoor(0.85), rgb(0x61c490), [s * 0.426, 2.694, z], [0.017, 0.039, 0.084]);
    };
    if car.cab() {
        for s in SIDES {
            room(s, 8.095, 9.884, false);
        }
    } else if car.number == 3 {
        room(-1., -9.293, -6.454, true);
        room(-1., 8.072, 10.931, false);
    } else if car.number == 4 {
        for s in SIDES {
            room(s, -10.952, -8.127, false);
        }
    }
    if matches!(car.number, 3 | 4) {
        let z = if car.number == 3 { 9.205 } else { 8.727 };
        m.housing(panel, LIP, [0.952, 2.084, z], [0.922, 1.842, 0.818], 0.043, 'y', 2.);
        let front = side_at(0.485);
        m.round(trim, BLACK, &front, z, 2.469, 0.676, 0.77, 0.059, 3.);
        for j in 0..3 {
            for k in 0..7 {
                m.box_(
                    indoor(0.65),
                    [RED, SILVER, SMOKE][(k + j) % 3],
                    [0.479, 2.252 + j as f64 * 0.217, z - 0.266 + k as f64 * 0.089],
                    [0.016, 0.141, 0.059],
                );
            }
        }
        m.round(trim, BLACK, &front, z, 1.462, 0.544, 0.215, 0.028, 2.);
    }
    let (s, row) = match car.number {
        1 => (-1., 14),
        3 => (-1., 1),
        _ => (if car.turned() { -1. } else { 1. }, if car.turned() { car.rows() - 1 } else { 0 }),
    };
    // 3호차의 휠체어 자리는 비워 두고 선반은 이웃한 서비스 구획으로 옮긴다.
    if car.number == 3 {
        rack(m, 1., -7.085);
    } else {
        rack(m, s, car.row(row));
    }
    for s in SIDES {
        let d = car.door();
        m.box_(STEEL, SILVER, [s * 0.998, 1.176, d], [0.052, 0.019, DOOR]);
        m.box_(panel, natural, [s * 1.297, 3.222, d], [0.47, 0.093, 1.053]);
    }
}

// 일반실 2+2 배열. 마주보는 편성에서도 의자는 같은 진행 방향이다.
fn ceiling(m: &CoachMesh, car: Coach, center: f64, len: f64) {
    // 좌우 긴 등과 선반 사이의 경사판을 중앙 공조 덕트에서 분리한다.
    let decor = Decor::Saemaeul;
    let trim = indoor(0.41);
    let metal = decor.material(Skin::Trim, trim);
    let panel = decor.material(Skin::Ceiling, indoor(0.48));
    let shelf = decor.material(Skin::Shelf, trim);
    let duct = decor.material(Skin::Ceiling, trim);
    let span = len - 0.116;
    m.box_(duct, rgb(0x686d78), [0., 3.241, center], [0.408, 0.068, span]);
    for s in SIDES {
        m.box_(metal, FRAME, [s * 0.211, 3.239, center], [0.016, 0.075, span]);
        m.box_(panel, LIP, [s * 0.266, 3.245, center], [0.098, 0.057, span]);
        m.box_(metal, SILVER, [s * 0.607, 3.243, center], [0.019, 0.069, span]);
        let lining = |d: f64| [[s * 0.616, 3.219, d], [s * 0.707, 3.189, d], [s * 0.862, 3.036, d]];
        let a = lining(center - s * span * 0.5);
        let b = lining(center + s * span * 0.5);
        // 등 옆의 좁은 띠에서 꺾인 뒤 선반까지 이어지는 넓은 판이 점차 어두워진다.
        m.quad(panel, LIP, a[0], a[1], b[1], b[0], None, None, None);
        decor.panel(m, Skin::Ceiling, indoor(0.48), LIP, [b[1], a[1], a[2], b[2]]);
        m.box_(shelf, FRAME, [s * 1.176, 2.934, center], [0.548, 0.021, span]);
    }
    for z in downlights(car) {
        m.rod(trim, SILVER, [0., 3.192, z], [0., 3.214, z], 0.065, 10., 0.07, true);
    }
    for row in (0..car.rows()).step_by(2) {
        let z = car.row(row);
        for s in SIDES {
            for j in 0..7 {
                let x = s * (0.017 + 0.022 * j as f64);
                m.sheet(
                    indoor(0.18),
                    BLACK,
                    &top_at(3.204),
                    x - 0.006,
                    z - 0.111,
                    x + 0.006,
                    z + 0.111,
                    None,
                );
            }
            m.box_(metal, SILVER, [s * 1.172, 2.917, z], [0.551, 0.021, 0.045]);
        }
    }
}

/// 객실 앞뒤 문의 z.
fn saloon_ends(car: Coach) -> (f64, f64) {
    (car.row(0) - 0.578, car.row(car.rows() - 1) + 0.578)
}
fn cabin(m: &CoachMesh, car: Coach) {
    let (first, last) = saloon_ends(car);
    let (len, center) = (last - first, (last + first) * 0.5);
    let f = if car.turned() { 1. } else { -1. };
    let decor = Decor::Saemaeul;
    let wall = decor.material(Skin::Wall, indoor(0.42));
    let shelf = decor.material(Skin::Shelf, indoor(0.46));
    let lip = decor.material(Skin::Trim, indoor(0.42));
    let lining = decor.material(Skin::Ceiling, indoor(0.38));
    m.box_(lining, LIP, [0., 3.322, center], [2.93, 0.1, len]);
    ceiling(m, car, center, len);
    let floor = top_at(FLOOR - 0.0005);
    for s in SIDES {
        // 통로 중앙의 반사가 좌석 아래로 갈수록 약해진다. 두 반쪽 모두 윗면을 향한다.
        let (a, b) = if s > 0. { (first, last) } else { (last, first) };
        let edge = s * 0.316;
        decor.panel(
            m,
            Skin::Floor,
            indoor(0.30),
            rgb(0x393e47),
            [floor(0., a), floor(0., b), floor(edge, b), floor(edge, a)],
        );
        // 수화물 선반과 간접 조명.
        m.box_(shelf, SILVER, [s * 1.174, 2.967, center], [0.537, 0.051, len]);
        m.box_(lip, LIP, [s * 0.891, 2.986, center], [0.061, 0.114, len]);

        let case = [s * 1.124, 3.089, center + s * 1.39];
        m.housing(
            indoor(0.33),
            if s > 0. { rgb(0x7b4133) } else { rgb(0x354559) },
            case,
            [0.389, 0.18, 0.584],
            0.044,
            'x',
            2.,
        );
        for (i, (lo, hi)) in car.windows().iter().copied().enumerate() {
            let at = side_at(s * (HALF - 0.101));
            let z = (lo + hi) * 0.5;
            let outlet = side_at(s * 1.447);
            m.sheet(indoor(0.43), LIP, &outlet, z - 0.059, 1.376, z + 0.059, 1.464, None);
            m.round(indoor(0.33), SILVER, &side_at(s * 1.441), z, 1.42, 0.061, 0.061, 0.029, 2.);
            for d in SIDES {
                m.round(
                    indoor(0.29),
                    FRAME,
                    &side_at(s * 1.437),
                    z + d * 0.011,
                    1.42,
                    0.009,
                    0.009,
                    0.004,
                    1.,
                );
            }
            let amount = if (i + car.number) % 5 == 2 { 0.363 } else { 0.096 };
            m.sheet(indoor(0.43), LIP, &at, lo, HEAD - amount, hi, HEAD, None);
            m.box_(indoor(0.36), SILVER, [s * 1.447, HEAD - amount, z], [0.039, 0.028, hi - lo]);
            for d in SIDES {
                let end = if d < 0. { lo } else { hi };
                m.box_(wall, LIP, [s * 1.491, 2.406, end + d * 0.057], [0.139, 0.972, 0.166]);
            }
            m.box_(wall, LIP, [s * 1.484, SILL, z], [0.139, 0.059, hi - lo]);
        }
        for row in 0..car.rows() {
            if !car.pair(row, s) {
                continue;
            }
            let z = car.row(row);
            if !BANK.contains(&row) {
                seat_pair(m, s, z, f);
            }
            if (row + car.number * 3 + (s > 0.) as usize * 5) % 8 == 2 {
                let coat = [rgb(0x3a5159), rgb(0x765441), rgb(0x6d6a67), rgb(0x755762)][(row + car.number) % 4];
                passenger(m, [s * 1.14, FLOOR, z], f, coat, rgb(0x211e1b));
            }
        }
    }
    vestibule(m, car, first, last);
    let entry = car.door() - car.door().signum() * 0.92;
    m.box_(indoor(0.46), LIP, [1.02, 2.126, entry], [0.883, 1.919, 0.173]);
    m.box_(indoor(0.33), BLACK, [1.076, 1.74, entry], [0.36, 0.734, 0.19]);
    m.rod(
        COATED,
        rgb(0xa52624),
        [1.071, 1.391, entry],
        [1.071, 1.92, entry],
        0.139,
        9.,
        0.118,
        true,
    );
}

// 측면에서 보이는 사다리꼴 댐퍼 받침과 반대쪽의 수직 포크. 대차 회전축을
// 상속하고, 바퀴에 딸려 돌지 않도록 축상과 같은 가지에 둔다.
fn damper_mounts(m: &CoachMesh, s: f64, z: f64) {
    for (a, half, color) in [(-0.49, 0.186, rgb(0x89857a)), (0.51, 0.068, FRAME)] {
        let h = 0.546 + a * 0.045;
        let side = |x| side_at(s * x);
        let mut outline = [
            [z + a - half, 0.877],
            [z + a + half, 0.877],
            [z + a + 0.039, h - 0.022],
            [z + a - 0.039, h - 0.022],
        ];
        if s < 0. {
            outline.reverse();
        }
        let plate = |x| outline.map(|[u, v]| side(x)(u, v));
        m.loft(IRON, color, &plate(1.264), &plate(1.303), true);
        m.fill(IRON, color, &side(1.303), &outline);
        outline.reverse();
        m.fill(IRON, color, &side(1.264), &outline);
        m.box_(IRON, FRAME, side(1.21)(z + a, 0.834), [0.187, 0.055, half * 1.93]);
        if a < 0. {
            m.round(RUBBERY, BLACK, &side(1.306), z + a, 0.803, 0.155, 0.068, 0.013, 2.);
        }
        m.rod(STEEL, GREASE, side(1.095)(z + a, h), side(1.314)(z + a, h), 0.056, 8., 0.056, true);
        m.rod(STEEL, SILVER, side(1.312)(z + a, h), side(1.329)(z + a, h), 0.026, 6., 0.026, true);
    }
}

// 일반형 2축 대차. 차축 간격 2.5 m와 차륜 지름 0.86 m는 사진 비례값.
// 관절 대차와 달리 두 대차가 각 차의 양끝에 따로 있다.
fn running_gear(m: &CoachMesh, z: f64, motor: bool, near: bool) {
    let r = RADIUS;
    for s in SIDES {
        m.box_(IRON, FRAME, [s * 1.047, 0.633, z], [0.189, 0.194, 3.025]);
        if near {
            m.rod(RUBBERY, GREASE, [s * 0.97, 0.732, z], [s * 0.97, 0.917, z], 0.266, 12., 0.267, true);
            for d in SIDES {
                m.rod(
                    STEEL,
                    FRAME,
                    [s * 1.158, 0.538, z + d * 0.594],
                    [s * 1.158, 0.831, z + d * 0.653],
                    0.061,
                    8.,
                    0.047,
                    true,
                );
            }
            let tube = |a: f64, b: f64, radius, c| {
                m.rod(
                    STEEL,
                    c,
                    [s * 1.239, 0.546 + a * 0.045, z + a],
                    [s * 1.239, 0.546 + b * 0.045, z + b],
                    radius,
                    8.,
                    radius,
                    true,
                );
            };
            tube(-0.49, 0.23, 0.059, rgb(0x767571));
            tube(0.23, 0.51, 0.029, SILVER);
            damper_mounts(m, s, z);
        }
    }
    for d in SIDES {
        let pos = z + d * AXLE;
        if near {
            if motor {
                m.rod(
                    IRON,
                    GREASE,
                    [-0.58, r, pos - d * 0.364],
                    [0.58, r, pos - d * 0.364],
                    0.277,
                    10.,
                    0.277,
                    true,
                );
            }
        }
        for s in SIDES {
            let wheel = |f, c, x, to, rad, n| {
                m.rod(f, c, [s * x, r, pos], [s * to, r, pos], rad, n, rad, true);
            };
            wheel(IRON, FRAME, 0.89, 1.205, 0.133, 8.);
            if !near {
                wheel(STEEL, GREASE, 0.696, 0.824, r, 10.);
                wheel(IRON, FRAME, 0.824, 0.883, 0.315, 8.);
                continue;
            }
            wheel(STEEL, rgb(0x62605d), 1.205, 1.234, 0.103, 12.);
            for i in 0..6 {
                let t = js::PI * i as f64 / 3.;
                let (h, at) = (r + 0.08 * js::cos(t), pos + 0.08 * js::sin(t));
                m.rod(IRON, GREASE, [s * 1.232, h, at], [s * 1.248, h, at], 0.014, 5., 0.014, true);
            }
            // 축상 스프링과 제동 슈, 센서 케이블.
            let coil: Vec<_> = (0..=27)
                .map(|i| {
                    let u = i as f64 / 27.;
                    [
                        s * 1.021 + 0.121 * js::sin(u * 6. * js::PI),
                        0.467 + u * 0.305,
                        pos - 0.288 * d + 0.121 * js::cos(u * 6. * js::PI),
                    ]
                })
                .collect();
            m.tube(IRON, GREASE, &coil, 0.018, 5., false);
            m.box_(IRON, PRIMER, [s * 0.905, 0.402, pos - d * 0.301], [0.126, 0.258, 0.107]);
            m.tube(
                RUBBERY,
                GREASE,
                &[
                    [s * 1.212, 0.452, pos + d * 0.081],
                    [s * 1.255, 0.385, pos + d * 0.153],
                    [s * 1.263, 0.299, pos + d * 0.192],
                    [s * 1.266, 0.268, pos + d * 0.253],
                    [s * 1.262, 0.276, pos + d * 0.322],
                    [s * 1.253, 0.333, pos + d * 0.373],
                    [s * 1.238, 0.51, pos + d * 0.408],
                    [s * 1.194, 0.635, pos + d * 0.334],
                    [s * 1.13, 0.689, pos + d * 0.215],
                ],
                0.014,
                6.,
                false,
            );
        }
    }
}

fn underside(m: &CoachMesh, car: Coach, near: bool) {
    let (a, b) = (car.start(), car.end());
    let center = (a + b) * 0.5;
    let d = car.door();
    m.box_(IRON, GREASE, [0., 0.895, center], [1.91, 0.252, b - a]);
    m.box_(indoor(0.3), rgb(0x555456), [0., 1.036, center], [1.988, 0.245, b - a]);
    for s in SIDES {
        for (lo, hi) in [(a, d - 0.47), (d + 0.47, b)] {
            m.box_(IRON, FRAME, [s * 1.265, 1.03, (lo + hi) * 0.5], [0.58, 0.257, hi - lo]);
            m.box_(RUBBERY, GREASE, [s * 1.439, 0.87, (lo + hi) * 0.5], [0.17, 0.06, hi - lo]);
        }
        if near {
            m.rod(
                IRON,
                FRAME,
                [s * 0.441, 0.779, -7.87],
                [s * 0.441, 0.779, 7.87],
                0.047,
                7.,
                0.047,
                true,
            );
        }
    }
    // 주 변환기와 축전지 함. 동력차만 중앙에 방열 그릴을 단다.
    for (i, (z, w)) in [
        (-5.31, 1.31),
        (-3.879, 1.415),
        (-1.677, 2.613),
        (0.703, 1.8),
        (2.44, 1.201),
        (4.679, 2.84),
    ]
    .into_iter()
    .enumerate()
    {
        let depth = if i == 2 && car.motor() { 2.793 } else { 2.419 };
        let h = if i % 2 == 0 { 0.53 } else { 0.409 };
        m.box_(
            IRON,
            if i % 2 == 0 { FRAME } else { GREASE },
            [0., 0.898 - h * 0.5, z],
            [depth, h, w],
        );
        if !near {
            continue;
        }
        for s in SIDES {
            let panel = side_at(s * (depth * 0.5 + 0.005));
            m.ring_with(
                IRON,
                GREASE,
                &panel,
                z,
                0.88 - h * 0.5,
                w - 0.11,
                h - 0.081,
                0.02,
                0.021,
                &panel,
                0.009,
                1.,
            );
            for k in SIDES {
                m.box_(
                    STEEL,
                    PRIMER,
                    panel(z + k * (w * 0.5 - 0.172), 0.88 - h * 0.5),
                    [0.033, 0.125, 0.047],
                );
            }
            if i == 2 && car.motor() {
                for k in 0..8 {
                    let y = 0.446 + k as f64 * 0.041;
                    m.sheet(IRON, BLACK, &panel, z - 0.761, y, z + 0.761, y + 0.021, None);
                }
            }
        }
    }
}

fn connection(m: &CoachMesh, d: f64, end: f64, near: bool) {
    let z = d * end;
    let face = flat_at(z);
    for (a, b, paint) in [(0.9, 1.74, SILVER), (1.74, 1.89, LIP), (1.89, BAND, MASK), (BAND, 3.24, RED)] {
        for side in SIDES {
            m.sheet(ENAMEL, paint, &face, side * 0.443, a, side * HALF, b, None);
        }
    }
    for pair in PROFILE[10..].windows(2) {
        let ([a, x, _], [b, y, _]) = (pair[0], pair[1]);
        m.quad(ENAMEL, RED, face(-x, a), face(x, a), face(y, b), face(-y, b), None, None, None);
    }
    let center = z + 0.125 * d;
    m.box_(indoor(0.39), SILVER, [0., FLOOR - 0.065, center], [1.998, 0.13, 0.25]);
    m.box_(indoor(0.35), MASK, [0., 3.218, center], [1.998, 0.202, 0.25]);
    for side in SIDES {
        m.box_(RUBBERY, BLACK, [side * 0.727, 2.144, center], [0.567, 2.338, 0.25]);
        if near {
            m.box_(indoor(0.29), FRAME, [side * 0.438, 2.144, center], [0.012, 1.977, 0.25]);
        }
    }
    m.box_(IRON, FRAME, [0., 0.736, z + 0.125 * d], [0.429, 0.267, 0.25]);
    if !near {
        return;
    }
    // 단면 고리만 놓으면 옆에서 검은 평판으로 보인다. 골에서 솟아 평평한
    // 마루를 거쳐 내려오는 세 면을 잇고 마지막 골은 차간 중앙면에 맞춘다.
    for i in 0..5 {
        let fold = |t: f64| flat_at(z + (0.05 * i as f64 + t) * d);
        let crest = rgb(0x35363a);
        for (a, b, margin, paint) in [(0.020, 0., 0.083, FRAME), (0.020, 0.030, 0., crest), (0.030, 0.050, 0.083, BLACK)] {
            m.ring_with(
                RUBBERY,
                paint,
                &fold(a),
                0.,
                2.144,
                2.156,
                2.417,
                0.168,
                margin,
                &fold(b),
                0.168 - margin,
                2.,
            );
        }
    }
    for s in SIDES {
        // 전기 점퍼와 공기 호스가 처진 모양. 중앙면에서 이웃 차와 만난다.
        for k in 0..2 {
            let x = s * (0.53 + k as f64 * 0.218);
            let path = [
                [x, 0.87, z - d * 0.193],
                [x, 0.673, z - d * 0.092],
                [x, 0.541, z + d * 0.065],
                [x, 0.501, z + d * 0.139],
                [x, 0.501, z + d * 0.250],
            ];
            m.tube(RUBBERY, BLACK, &path, 0.027, 6., false);
            m.rod(STEEL, PRIMER, path[1], path[2], 0.039, 8., 0.039, true);
        }
    }
}

// 측면에서 공조기 길이는 큰 창 피치의 약 3.1~3.3배. 제어차와 동력차 모두
// 중앙의 이음띠 양쪽에 낮은 작은 흡입구, 바깥쪽에 두 칸짜리 큰 그릴이 있다.
// 측벽보다 안쪽에 있는 장치라 길이와 둥근 끝 높이는 원근을 감안한 추정값이다.
const AC_CENTER: f64 = 0.52;
const AC_HALF: f64 = 3.18;
const AC_TOP: f64 = 4.20;
const AC_PROFILE: [[f64; 2]; 8] = [
    [0.014, 3.858],
    [0.014, AC_TOP],
    [2.48, AC_TOP],
    [2.69, 4.178],
    [2.88, 4.127],
    [3.028, 4.046],
    [3.131, 3.953],
    [AC_HALF, 3.858],
];

fn air_conditioner(m: &CoachMesh, near: bool) {
    m.box_(IRON, FRAME, [0., 3.836, AC_CENTER], [1.97, 0.087, AC_HALF * 2.]);
    m.box_(IRON, GREASE, [0., 4.016, AC_CENTER], [1.973, 0.338, 0.036]);
    for d in SIDES {
        let at = |x: f64| move |u, y| [x, y, AC_CENTER + u * d];
        let rim = |s| AC_PROFILE.map(|[u, y]| at(s * 0.994)(u, y));
        m.loft(IRON, SILVER, &rim(-d), &rim(d), true);
        for s in SIDES {
            let mut profile = AC_PROFILE;
            if s != d {
                profile.reverse();
            }
            m.fill(IRON, SILVER, &at(s * 0.994), &profile);
            // 줄마다 구멍의 세로 이음이 어긋난다. 먼 쪽에는 좌우 두 검은 윤곽만 남긴다.
            let slit = |c, a: f64, b: f64, y: f64, h: f64| {
                let (l, r) = if s == d { (b, a) } else { (a, b) };
                m.sheet(IRON, c, &at(s * 0.998), l, y, r, y + h, None);
            };
            if !near {
                slit(FRAME, 1.252, 2.46, 3.902, 0.239);
                slit(FRAME, 0.235, 0.633, 3.94, 0.08);
                continue;
            }
            for j in 0..8 {
                let y = 3.902 + j as f64 * 0.032;
                for u in [1.25, 1.87] {
                    let mut a = u;
                    let pitch = 0.102;
                    for k in 1..=6 {
                        let b = if k == 6 {
                            u + 0.60
                        } else {
                            u + pitch * k as f64 - 0.047 * (j % 2) as f64
                        };
                        slit(BLACK, a, b - 0.009, y, 0.021);
                        a = b;
                    }
                }
            }
            for j in 0..3 {
                for k in 0..3 {
                    let u = 0.235 + 0.135 * k as f64;
                    slit(FRAME, u, u + 0.121, 3.94 + j as f64 * 0.031, 0.02);
                }
            }
            for u in [0.083, 1.203, 2.479] {
                m.box_(STEEL, FRAME, at(s * 0.994)(u, 4.022), [0.016, 0.343, 0.012]);
            }
            m.box_(STEEL, FRAME, at(s * 0.994)(1.548, 3.887), [0.017, 0.014, 3.066]);
        }
        if near {
            // 상면의 원형 송풍구는 실사에서 가려져 있어 기존 추정 폭을 유지한다.
            let z = AC_CENTER + d * 1.735;
            let fan: Vec<_> = (0..20)
                .map(|i| {
                    let angle = i as f64 * js::PI / 10.;
                    [0.64 * js::cos(angle), z - 0.64 * js::sin(angle)]
                })
                .collect();
            m.fill(IRON, BLACK, &top_at(AC_TOP + 0.003), &fan);
            for j in -9..=9 {
                let x = j as f64 * 0.066;
                let r = (0.404 - x * x).sqrt();
                m.box_(STEEL, FRAME, [x, AC_TOP + 0.013, z], [0.018, 0.023, r * 2.]);
            }
            m.rod(
                IRON,
                SILVER,
                [0., AC_TOP + 0.022, z],
                [0., AC_TOP + 0.048, z],
                0.147,
                12.,
                0.147,
                true,
            );
            for u in [0.088, 1.206] {
                m.box_(STEEL, FRAME, at(0.)(u, AC_TOP), [1.994, 0.01, 0.012]);
            }
        }
    }
}

fn roof(m: &CoachMesh, car: Coach, near: bool) {
    air_conditioner(m, near);
    if car.cab() {
        for z in [-7.273, -6.59, 10.819] {
            m.rod(IRON, FRAME, [0., 3.814, z], [0., 3.91, z], 0.09, 9., 0.064, true);
            m.rod(IRON, SILVER, [0., 3.91, z], [0., 4.018, z], 0.025, 7., 0.009, true);
        }
        m.box_(IRON, FRAME, [0., 3.873, -5.711], [0.83, 0.109, 0.543]);
    }
    if !car.collector() {
        return;
    }
    // 2·5호차 운전실 가까운 쪽. 집전판은 공용 전차선 높이 4.6 m에 맞춘다.
    let z = COLLECTOR;
    // 가느다란 받침 위에 띄운 붉은 세 구간.
    // 집전판을 접을 때 끝의 뿔이 내려오는 자리는 비워 둔다.
    for s in SIDES {
        for u in [-1.346, 0., 1.346] {
            m.box_(IRON, rgb(0x9b3742), [s * 0.666, 3.945, z + u], [0.135, 0.091, 1.319]);
            for d in SIDES {
                let p = [s * 0.666, 3.858, z + u + d * 0.505];
                m.box_(IRON, FRAME, p, [0.098, 0.114, 0.062]);
                if near {
                    m.box_(IRON, GREASE, [p[0], 3.822, p[2]], [0.171, 0.024, 0.156]);
                    m.rod(
                        STEEL,
                        SILVER,
                        [s * 0.73, 3.945, p[2]],
                        [s * 0.741, 3.945, p[2]],
                        0.013,
                        6.,
                        0.013,
                        true,
                    );
                }
            }
        }
    }
    // 중거리도 집전기를 들어 올리므로 네 절연 지지대와 가로대는 남긴다.
    for s in SIDES {
        for d in SIDES {
            let p = |y| [s * 0.426, y, z + d * 0.611];
            if near {
                m.rod(IRON, FRAME, p(3.814), p(ROOT_Y), 0.042, 7., 0.042, true);
                for i in 0..4 {
                    let y = 3.851 + 0.041 * i as f64;
                    m.rod(COATED, PRIMER, p(y), p(y + 0.021), 0.079, 8., 0.038, true);
                }
            } else {
                m.box_(IRON, PRIMER, p(3.921), [0.103, 0.224, 0.103]);
            }
        }
        m.box_(IRON, FRAME, [s * 0.421, ROOT_Y, z], [0.051, 0.042, 1.421]);
        m.box_(IRON, FRAME, [0., ROOT_Y, z + s * 0.42], [0.884, 0.041, 0.047]);
    }
    let cabinet = [0., 4.016, -10.646];
    let size = [1.071, 0.29, 0.581];
    m.box_(IRON, FRAME, [0., 3.841, cabinet[2]], [0.944, 0.113, 0.451]);
    if near {
        m.housing(IRON, SILVER, cabinet, size, 0.059, 'y', 2.);
        for k in 0..4 {
            let x = if k % 2 == 0 { -0.626 } else { 0.626 };
            let at = if k < 2 { -10.971 } else { -7.477 };
            m.rod(IRON, FRAME, [x, 3.894, at], [x, 4.237, at], 0.045, 7., 0.035, true);
            for j in 0..5 {
                let y = 3.941 + 0.049 * j as f64;
                m.rod(COATED, rgb(0x652b29), [x, y, at], [x, y + 0.024, at], 0.077, 8., 0.043, true);
            }
            // 길게 늘어뜨린 선이 접힌 집전판을 뚫지 않도록 고정 구조물 안에서 끝낸다.
            // 사진에서 가린 배선의 실제 경로와 접속 기능은 재현 범위에서 제외한다.
            let bend = if k < 2 {
                [
                    [x * 0.87, 4.251, at + 0.144],
                    [x * 0.64, 4.21, cabinet[2]],
                    [x * 0.64, 4.15, cabinet[2]],
                ]
            } else {
                [
                    [x * 0.93, 4.243, at - 0.211],
                    [x * 0.76, 4.127, z + 0.75],
                    [x * 0.674, ROOT_Y, z + 0.611],
                ]
            };
            m.tube(STEEL, FRAME, &[[x, 4.218, at], bend[0], bend[1], bend[2]], 0.017, 6., false);
        }
    } else {
        m.box_(IRON, SILVER, cabinet, size);
    }
}

fn solid(m: CoachMesh) -> Shapes {
    Shapes::pack(m, mesh(), mesh())
}

/// 부모 차체가 이미 반전되어 있으므로 홈 위치와 운동축은 전부 그 마디의 국소 좌표다.
fn joint(model: &mut Model, car: &mut Car, parent: usize, part: Part, home: Matrix4, motion: Motion) -> usize {
    let node = model.node(parent, home);
    let joint = Joint { part, node, home, motion };
    if part == Part::Pantograph {
        model.nodes[node].local = joint.at(1.);
    }
    car.joints.push(joint);
    node
}
fn at([x, y, z]: V) -> Matrix4 {
    posed(v3(x, y, z), Euler::new(0., 0., 0.))
}

fn wheelset() -> Shapes {
    let m = mesh();
    m.rod(IRON, FRAME, [-0.743, 0., 0.], [0.743, 0., 0.], 0.087, 8., 0.087, true);
    for s in SIDES {
        let wheel = |c, x, to, r, n| m.rod(STEEL, c, [s * x, 0., 0.], [s * to, 0., 0.], r, n, r, true);
        wheel(GREASE, 0.696, 0.824, RADIUS, 24.);
        wheel(FRAME, 0.824, 0.883, 0.315, 16.);
        wheel(rgb(0x77736c), 0.680, 0.696, 0.453, 24.);
        wheel(PRIMER, 0.883, 0.89, 0.235, 14.);
        // 제동 디스크의 볼트는 축과 함께 돌고 축상·스프링과 케이블은 대차에 남는다.
        for i in 0..8 {
            let t = i as f64 * js::PI / 4.;
            let (y, z) = (0.189 * js::cos(t), 0.189 * js::sin(t));
            m.rod(IRON, GREASE, [s * 0.89, y, z], [s * 0.907, y, z], 0.017, 6., 0.016, true);
        }
    }
    solid(m)
}
// 전면 사진에서 날은 주차 중에도 거의 수직이다. 두 평행 지지대 끝에서 날을
// 반대로 돌린다. 실측 회전축 자료는 없어 유리 곡면과의 간격으로 각도를 정했다.
const SWEEP: f64 = 1.573;
const RETURN: f64 = -0.775 * SWEEP;
const HINGE: f64 = 2.792;
const PIVOT: f64 = 2.035;
const EDGE_GAP: f64 = 0.032;
const STRIP: [f64; 7] = [-0.273, -0.188, -0.094, 0., 0.094, 0.188, 0.273];
fn arm_tip() -> V {
    [0., HINGE - PIVOT, nose(0., HINGE, -0.026)[2] - EDGE_GAP - nose(0., PIVOT, 0.083)[2]]
}
fn rubber(h: f64) -> V {
    [0., h, h * (1.046 + 0.16 * h)]
}
fn blade() -> [Shapes; 2] {
    let arm = mesh();
    let [_, y, z] = arm_tip();
    for s in SIDES {
        let x = s * 0.022;
        arm.tube(
            IRON,
            BLACK,
            &[[x, 0., 0.], [x * 1.2, 0.104, 0.053], [x, y - 0.076, z - 0.122], [x, y, z - 0.027]],
            0.009,
            7.,
            false,
        );
        arm.rod(IRON, FRAME, [x, 0., -0.018], [x, 0., 0.022], 0.021, 10., 0.021, true);
        arm.rod(
            IRON,
            BLACK,
            [x, y - 0.007, z - 0.027],
            [x, y + 0.018, z - 0.03],
            0.016,
            8.,
            0.016,
            true,
        );
    }
    arm.rod(IRON, BLACK, [-0.039, y, z - 0.023], [0.039, y, z - 0.023], 0.014, 8., 0.014, true);
    let strip = mesh();
    strip.tube(RUBBERY, BLACK, &STRIP.map(rubber), 0.011, 7., false);
    let rail = |h| {
        let [x, y, z] = rubber(h);
        [x, y, z - 0.018]
    };
    strip.tube(IRON, FRAME, &STRIP.map(rail), 0.008, 6., false);
    for s in SIDES {
        strip.tube(
            IRON,
            BLACK,
            &[rail(s * 0.22), [0., s * 0.13, s * 0.135 - 0.036], rail(s * 0.061)],
            0.006,
            6.,
            false,
        );
        strip.rod(STEEL, FRAME, rail(s * 0.052), [0., 0., -0.022], 0.01, 7., 0.012, true);
    }
    [solid(arm), solid(strip)]
}
fn wiper(model: &mut Model, car: &mut Car, mut parent: usize, shapes: &[Shapes; 2]) {
    let axes = [(nose(0., PIVOT, 0.083), -0.32f64, SWEEP), (arm_tip(), -0.46, RETURN)];
    for ((point, y, amount), shape) in axes.into_iter().zip(shapes) {
        let z = (1. - y * y).sqrt();
        let rest = *Matrix4::new().make_rotation_axis(v3(0., y, z), -amount * 0.5);
        let home = *Matrix4::new().multiply_matrices(at(point), rest);
        parent = joint(model, car, parent, Part::Wiper, home, Motion::Turn([0., y, z], amount));
        attach(model, &mut car.near, shape, parent, car.turned);
    }
}

const ARM: f64 = 1.10;
const ROOT_Y: f64 = 4.034;
const WIRE: f64 = 4.60;
const SHOE: f64 = 0.10;
fn collector_parts() -> [Shapes; 3] {
    let (low, high, shoe) = (mesh(), mesh(), mesh());
    low.rod(STEEL, FRAME, [0., 0., 0.], [0., 0., ARM], 0.047, 10., 0.037, true);
    low.rod(STEEL, FRAME, [-0.217, 0., 0.], [0.217, 0., 0.], 0.061, 8., 0.061, true);
    low.rod(STEEL, FRAME, [0.107, 0., 0.], [0.05, -0.044, ARM], 0.017, 7., 0.017, true);
    high.rod(IRON, FRAME, [-0.108, 0., 0.], [0.108, 0., 0.], 0.043, 8., 0.043, true);
    for s in SIDES {
        high.rod(STEEL, FRAME, [s * 0.078, 0., 0.], [s * 0.266, 0., -ARM], 0.024, 7., 0.019, true);
        let h = SHOE - 0.018;
        let z = s * 0.19;
        shoe.rod(IRON, GREASE, [-0.516, h, z], [0.516, h, z], 0.018, 8., 0.018, true);
        shoe.rod(IRON, FRAME, [s * 0.268, 0., -0.197], [s * 0.268, 0., 0.197], 0.018, 7., 0.018, true);
        for d in SIDES {
            shoe.rod(IRON, FRAME, [d * 0.268, 0., z], [d * 0.268, h, z], 0.013, 6., 0.013, true);
            shoe.tube(
                STEEL,
                SILVER,
                &[
                    [d * 0.516, h, z],
                    [d * 0.67, h - 0.017, z],
                    [d * 0.782, h - 0.073, z],
                    [d * 0.835, h - 0.174, z],
                ],
                0.014,
                7.,
                false,
            );
        }
    }
    shoe.rod(IRON, FRAME, [-0.31, 0., 0.], [0.31, 0., 0.], 0.019, 7., 0.019, true);
    [solid(low), solid(high), solid(shoe)]
}
fn collector(model: &mut Model, car: &mut Car, mut parent: usize, arms: &[Shapes; 3]) {
    // 어깨와 팔꿈치 각을 −θ, +2θ, −θ로 묶어 이동 중에도 습판은 수평으로 유지된다.
    let start = 0.043;
    let full = ((WIRE - SHOE - ROOT_Y) / (2. * ARM)).asin();
    let changes = [([0., ROOT_Y, COLLECTOR - 0.42], -1.), ([0., 0., ARM], 2.), ([0., 0., -ARM], -1.)];
    for (([x, y, z], factor), shape) in changes.into_iter().zip(arms) {
        let home = posed(v3(x, y, z), Euler::new(factor * start, 0., 0.));
        let motion = Motion::Turn([1., 0., 0.], factor * (full - start));
        parent = joint(model, car, parent, Part::Pantograph, home, motion);
        attach(model, &mut car.near, shape, parent, car.turned);
        attach(model, &mut car.middle, shape, parent, car.turned);
    }
}
fn tread() -> Shapes {
    let m = mesh();
    m.box_(STEEL, SILVER, [0., 0., 0.], [0.212, 0.022, 0.861]);
    for row in -3..=3 {
        let x = row as f64 * 0.028;
        for col in -9..=9 {
            let z = col as f64 * 0.042;
            m.sheet(IRON, FRAME, &top_at(0.012), x - 0.006, z - 0.006, x + 0.006, z + 0.006, None);
        }
    }
    solid(m)
}

// 두 운전실은 온전한 앞머리와 계기판 형상을 함께 쓴다. 차호와 호차 표시는
// 개별 객차에 남기고 실제 전조등/후미등 선택은 attach의 방향별 재질에 맡긴다.
fn cab_shell(near: bool, lights: Lights) -> Shapes {
    let (body, glass) = (mesh(), mesh());
    lighting(&body, lights.cab);
    face(&body, &glass, near, lights);
    Shapes::pack(body, glass, mesh())
}

fn coach(car: Coach, near: bool, lights: Lights) -> Shapes {
    let (body, glass, text) = (mesh(), mesh(), mesh());
    lighting(&body, lights.saloon);
    if !car.cab() {
        connection(&body, -1., car.end(), near);
    }
    connection(&body, 1., car.end(), near);
    for s in SIDES {
        shell(&body, &glass, car, s, near);
        if near {
            markings(&body, &text, car, s, lights.information);
        }
    }
    body.outdoors();
    if near {
        cabin(&body, car);
        body.indoors();
    }
    underside(&body, car, near);
    roof(&body, car, near);
    body.outdoors();
    Shapes::pack(body, glass, text)
}

fn attach(model: &mut Model, list: &mut Vec<usize>, shapes: &Shapes, node: usize, tail: bool) {
    let paint = BODY[tail as usize];
    for (g, material) in [(&shapes.body, paint), (&shapes.glass, WINDOW), (&shapes.text, LABEL)] {
        if g.indices.is_empty() {
            continue;
        }
        let mut draw = Draw::new(Shape::Coach(g.clone()), material);
        (draw.node, draw.visible, draw.receive_shadow) = (node, false, true);
        draw.cast_shadow = material == paint;
        list.push(model.push(draw));
    }
}

pub(super) fn make(kit: &Surfaces) -> Detail {
    make_with_lights(kit, RUNNING)
}

pub(super) fn make_with_lights(kit: &Surfaces, lights: Lights) -> Detail {
    make_with_controls(kit, lights).0
}

/// 첫 값은 0부터 센 차량 번호다. 마디 변환은 차체 기준으로 home에 motion을 곱한다.
pub(super) fn make_with_controls(kit: &Surfaces, lights: Lights) -> (Detail, Vec<Control>) {
    fittings(kit);
    super::cheongchun::guide::furnish(kit, lights.information);
    signs::furnish(kit);
    consist(lights)
}

fn consist(lights: Lights) -> (Detail, Vec<Control>) {
    let [cab, mid_cab] = [true, false].map(|near| cab_shell(near, lights));
    let glass = cab_glass();
    let devices = cab_controls(lights.cab);
    let mut controls = Vec::with_capacity(devices.len() * 2);
    let mut model = Model::default();
    // 기존 먼 모형과 동일한 마디 1..6을 먼저 만든 뒤 뒤집힘과 출입문을 자식으로 잇는다.
    for _ in 0..6 {
        model.node(0, Matrix4::new());
    }
    let leaves = [false, true].map(|reverse| SIDES.map(|s| [true, false].map(|near| leaf(s, reverse, near, lights.saloon))));
    let seats = seat_bank(lights.saloon);
    let wheel = wheelset();
    let arms = collector_parts();
    let blade = blade();
    let step = tread();
    let trucks = [false, true].map(|motor| {
        [true, false].map(|near| {
            let m = mesh();
            running_gear(&m, 0., motor, near);
            solid(m)
        })
    });
    let mut cars = Vec::with_capacity(6);
    for number in 1..=6 {
        let spec = Coach { number };
        let turned = spec.turned();
        let mut car = Car { turned, ..Car::default() };
        let node = if turned {
            model.node(number, posed(v3(0., 0., 0.), Euler::new(0., js::PI, 0.)))
        } else {
            number
        };
        attach(&mut model, &mut car.near, &coach(spec, true, lights), node, turned);
        signs::fit(&mut model, [&mut car.near], boards(spec), node, lights.information);
        attach(&mut model, &mut car.middle, &coach(spec, false, lights), node, turned);
        if spec.cab() {
            attach(&mut model, &mut car.near, &cab, node, turned);
            attach(&mut model, &mut car.middle, &mid_cab, node, turned);
        }
        fixtures(&mut model, &mut car, spec, node, lights, &glass);
        let (first, last) = saloon_ends(spec);
        super::cheongchun::guide::install_saemaeul(&mut model, &mut car, node, number, [[first, 1.], [last, -1.]]);
        let bank = model.node(number, at([0., 0., spec.row(8) * if turned { -1. } else { 1. }]));
        attach(&mut model, &mut car.near, &seats, bank, turned);
        // 차축은 대차 좌표를 상속한다. 대차를 돌려도 윤축은 올바른 위치에서 자전한다.
        for pivot in CARS[number - 1].bogies {
            let base = joint(
                &mut model,
                &mut car,
                node,
                Part::Bogie,
                at([0., 0., pivot]),
                Motion::Turn([0., 1., 0.], 1.),
            );
            let [near, mid] = &trucks[spec.motor() as usize];
            attach(&mut model, &mut car.near, near, base, turned);
            attach(&mut model, &mut car.middle, mid, base, turned);
            for pos in [-AXLE, AXLE] {
                let turn = Motion::Turn([1., 0., 0.], if turned { 1. } else { -1. });
                let n = joint(&mut model, &mut car, base, Part::Wheels, at([0., RADIUS, pos]), turn);
                attach(&mut model, &mut car.near, &wheel, n, turned);
            }
        }
        if spec.cab() {
            wiper(&mut model, &mut car, node, &blade);
            for (name, home, motion, shape) in &devices {
                let n = model.node(node, *home);
                attach(&mut model, &mut car.near, shape, n, turned);
                controls.push((number - 1, *name, n, *home, *motion));
            }
        }
        if spec.collector() {
            collector(&mut model, &mut car, node, &arms);
        }
        let d = spec.door();
        for (side, s) in SIDES.into_iter().enumerate() {
            let n = joint(
                &mut model,
                &mut car,
                node,
                Part::Door(side),
                at([s * 1.395, 0.651, d]),
                Motion::Slide([s * 0.174, 0., 0.]),
            );
            attach(&mut model, &mut car.near, &step, n, turned);
        }
        let reverse = d > 0.;
        let home = if reverse {
            posed(v3(0., 4., d), Euler::new(js::PI, 0., 0.))
        } else {
            posed(v3(0., 0., d), Euler::new(0., 0., 0.))
        };
        car.leaves = Some([0, 1].map(|slot| {
            let hinge = model.node(node, home);
            let [near, mid] = &leaves[reverse as usize][slot];
            // 서로 다른 그리기 번호를 써야 한 단계의 숨김이 다른 단계를 덮어쓰지 않는다.
            attach(&mut model, &mut car.near, near, hinge, turned);
            attach(&mut model, &mut car.middle, mid, hinge, turned);
            (hinge, home)
        }));
        cars.push(car);
    }
    (Detail { model, cars }, controls)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::HashMap, sync::Arc};

    #[test]
    fn seat_pairs_leave_the_aisle_and_share_one_middle_rest() {
        for side in SIDES {
            let pair = |f| {
                let m = mesh();
                seat_pair(&m, side, 0., f);
                m.take().body
            };
            for f in SIDES {
                let seats = pair(f);
                let mut handles = [false; 3];
                for vertex in &seats.vertices {
                    let [x, y, z] = vertex.position.map(f64::from);
                    let x = x * side;
                    assert!(x > ROOMS[0].floors[0].x[1] && x < 1.436 && (FLOOR - 1e-5..FLOOR + 1.24).contains(&y));
                    assert!(z.abs() < PITCH * 0.5);
                    for (i, center) in [0.333, 0.869, 1.405].into_iter().enumerate() {
                        if (x - center).abs() < 0.025 && (y - FLOOR - 0.640).abs() < 1e-5 && z * f > 0.20 {
                            handles[i] = true;
                        }
                    }
                }
                assert_eq!(handles, [true; 3]);
                for (h, sign) in [(0.343, -1.), (1.195, 1.)] {
                    let mut caps = 0;
                    for tri in seats.indices.chunks_exact(3) {
                        let vertices = [0, 1, 2].map(|i| seats.vertices[tri[i] as usize].position.map(f64::from));
                        if vertices.iter().all(|p| (p[1] - FLOOR - h).abs() < 1e-5) {
                            let [a, b, c] = vertices;
                            let up = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]);
                            assert!(up * sign > 1e-6);
                            caps += 1;
                        }
                    }
                    assert_eq!(caps, 20);
                }
                // 발받침은 앞 좌석의 뒤, 흰 머리 덮개는 두 좌석 모두 등판 위에 놓인다.
                for center in SEAT_X {
                    let at = |h: f64, reach: f64| {
                        seats.vertices.iter().any(|v| {
                            let [x, y, z] = v.position.map(f64::from);
                            (x * side - center).abs() < 0.15 && (y - FLOOR - h).abs() < 1e-5 && (z * f - reach).abs() < 1e-5
                        })
                    };
                    assert!(at(0.137, -0.346));
                    assert!(at(1.201, 0.046 - 0.17 - (1.201 - 0.4) * 0.27));
                }
                assert!(seats.indices.len() / 3 < 1600);
            }
        }
    }

    #[test]
    fn ceiling_and_lights_match_every_saloon() {
        for number in 1..=6 {
            let spec = Coach { number };
            let fixture = |powered| {
                let m = mesh();
                lighting(&m, powered);
                saloon_lights(&m, spec);
                m.take().body
            };
            let on = fixture(true);
            let off = fixture(false);
            assert_eq!(on.indices, off.indices);
            assert_eq!(on.indices.len() / 3, 24 + 40 * downlights(spec).count());
            assert_eq!(on.vertices.len(), off.vertices.len());
            for (a, b) in on.vertices.iter().zip(&off.vertices) {
                assert_eq!(a.position, b.position);
                assert!(a.finish[2] > 0 && b.finish[2] == 0);
                let [x, y, z] = a.position.map(f64::from);
                assert!(z > spec.row(0) - 0.53 && z < spec.row(spec.rows() - 1) + 0.53);
                assert!(y < 3.272 && y > 3.18);
                if x.abs() > 0.1 {
                    assert!(((x.abs() - LAMP_X).abs() - LAMP_WIDTH * 0.5).abs() < 1e-5);
                } else {
                    assert!(downlights(spec).any(|p| (p - z).abs() < 0.055));
                }
            }
        }
    }

    #[test]
    fn roof_outline_survives_lod_and_stays_clear_of_the_collector() {
        use crate::train::intercity::{cross, minus};
        for near in [true, false] {
            let m = mesh();
            air_conditioner(&m, near);
            let g = m.take().body;
            assert!(g.indices.len() / 3 <= if near { 1800 } else { 100 });
            for tri in g.indices.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|i| g.vertices[tri[i] as usize].position.map(f64::from));
                let n = cross(minus(b, a), minus(c, a));
                assert!(n.iter().map(|x| x * x).sum::<f64>() > 1e-15, "{a:?} {b:?} {c:?}");
            }
            for s in SIDES {
                for d in SIDES {
                    for [u, h] in AC_PROFILE {
                        assert!(g.vertices.iter().any(|p| {
                            let [x, y, z] = p.position.map(f64::from);
                            (s * x - 0.994).abs() < 1e-5 && (y - h).abs() < 1e-5 && (z - AC_CENTER - d * u).abs() < 1e-5
                        }));
                    }
                }
            }
            assert!(g.vertices.iter().all(|p| {
                let [x, y, z] = p.position.map(f64::from);
                x.abs() < 1.01 && y > 3.79 && y < 4.25 && (z - AC_CENTER).abs() < AC_HALF + 1e-5 && z > COLLECTOR + 2.1
            }));
        }
    }

    #[test]
    fn seat_plates_face_the_saloon_on_both_sides() {
        assert_eq!(Coach { number: 5 }.seat_range(-1.), "19D←1C");
        assert_eq!(Coach { number: 6 }.seat_range(-1.), "15D←1C");
        assert!(Coach { number: 3 }.seat_range(-1.).ends_with("B→1A"));
        for number in 1..=6 {
            let car = Coach { number };
            for s in SIDES {
                let signs = |on| {
                    let text = mesh();
                    markings(&mesh(), &text, car, s, on);
                    text.take().body.vertices
                };
                let on = signs(true);
                let off = signs(false);
                // 전광판만 꺼지고 좌석 안내와 옆 번호는 같은 면에 남는다.
                assert_ne!(on[0].uv, off[0].uv);
                assert_eq!(&on[4..], &off[4..]);
                let plate = &on[4..8];
                assert_eq!(f64::from(plate[0].uv[0]) * 512., seat_column(s));
                assert!(plate.iter().all(|v| v.position[1] > 1.89));
                let right = f64::from(plate[1].position[2] - plate[0].position[2]);
                let arrow = if car.seat_range(s).contains('→') { right } else { -right };
                assert!(arrow * car.door() < 0.);
                assert!(on[8].uv[0] < plate[0].uv[0] && plate[1].uv[0] < on[0].uv[0]);
            }
        }
    }

    #[test]
    fn cab_glass_keeps_visibility_and_roof_paint_does_not_double_back() {
        let kit = Surfaces::default();
        glazing(&kit);
        for (name, side, opacity, polish) in [
            (FRONT_GLASS, Side::Front, 0.72, 1.),
            (INNER_GLASS, Side::Back, 0.245, 0.80),
            (SIDE_GLASS, Side::Double, 0.245, 0.80),
        ] {
            let m = kit.material(mat(name));
            assert_eq!((m.side, m.opacity, m.polish), (side, opacity, polish));
            assert!(m.transparent && !m.depth_write && m.vertex_colors && m.force_single_pass);
            assert_eq!((m.env_map_intensity, m.roughness, m.metalness), (1.22, 0.06, 0.07));
        }
        assert_eq!(kit.material(WINDOW).opacity, 0.53);
        assert_eq!(roof_cut(3.24), SHOULDER_CUT);
        let mut last = -7.63;
        for &[y, _, _] in &PROFILE[10..] {
            let cut = roof_cut(y);
            assert!(cut > last && cut < -6.91);
            last = cut;
        }
    }

    #[test]
    fn openings_seats_and_formation() {
        let lengths = crate::train::intercity::intercity_lengths(super::super::IntercityKind::Itx);
        assert_eq!(lengths.len(), 6);
        assert_eq!(lengths.iter().sum::<f64>(), 143.);
        for (i, len) in lengths.iter().enumerate() {
            let car = Coach { number: i + 1 };
            assert_eq!(*len, 2. * car.half());
            let windows = car.windows();
            assert_eq!(windows.len(), [8, 10, 7, 8, 10, 8][i]);
            assert!(windows.windows(2).all(|w| w[0].1 < w[1].0));
            for (lo, hi) in windows {
                assert!(lo > car.start() && hi < car.end());
                assert!(hi < car.door() - DOOR / 2. || lo > car.door() + DOOR / 2.);
            }
            let count: usize = (0..car.rows()).map(|r| SIDES.iter().filter(|s| car.pair(r, **s)).count() * 2).sum();
            assert_eq!(count, [58, 74, 46, 62, 74, 58][i]);
        }
    }

    // 가림 여부를 최종 차체 삼각형에서 검사한다. 승무원문 창은 벽 두께의
    // 중간을 조준해 실내와 외부 양쪽의 두꺼운 창틀을 모두 통과해야 한다.
    fn crosses(mesh: &super::super::CoachGeometry, eye: V, aim: V, limit: f64) -> bool {
        use crate::train::intercity::{cross, minus};
        let dot = |a: V, b: V| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let direction = minus(aim, eye);
        mesh.indices.chunks_exact(3).any(|tri| {
            let point = |k: usize| mesh.vertices[tri[k] as usize].position.map(f64::from);
            let (a, b, c) = (point(0), point(1), point(2));
            if (0..3).any(|k| {
                let end = eye[k] + direction[k] * limit;
                a[k].max(b[k]).max(c[k]) < eye[k].min(end) || a[k].min(b[k]).min(c[k]) > eye[k].max(end)
            }) {
                return false;
            }
            let (u, v) = (minus(b, a), minus(c, a));
            let p = cross(direction, v);
            let denom = dot(u, p);
            if denom.abs() < 1e-10 {
                return false;
            }
            let s = minus(eye, a);
            let q = cross(s, u);
            let (i, j, t) = (dot(s, p) / denom, dot(direction, q) / denom, dot(v, q) / denom);
            i >= -1e-8 && j >= -1e-8 && i + j <= 1. + 1e-8 && (0.001..limit).contains(&t)
        })
    }

    fn check_cab_views(body: &Shapes, cab: &Shapes, glass: &CabGlass) {
        // 완성된 운전실 내장의 상단 정점과 같은 높이·폭의 전두부 외판을 대조한다.
        let mut checked = [false; 2];
        for v in &cab.body.vertices {
            let [x, y, z] = v.position.map(f64::from);
            if v.finish[3] != 1 || y < 3.24 || z >= JOIN {
                continue;
            }
            let (mut lo, mut hi) = (0., 1.);
            for _ in 0..20 {
                let u = (lo + hi) * 0.5;
                if nose(u, y, 0.)[0] < x.abs() {
                    lo = u;
                } else {
                    hi = u;
                }
            }
            let gap = z - nose(hi, y, 0.)[2];
            assert!(gap > 0.045, "cab trim {x} {y} {z}, shell gap {gap}");
            if x.abs() > 1.2 && (y - CAB_CEILING).abs() < 0.001 {
                checked[usize::from(x > 0.)] = true;
            }
        }
        assert_eq!(checked, [true; 2]);
        for eye in CAB.eyes {
            for panel in CAB.screens {
                let center = along(panel.corners[0], panel.corners[2], 0.5);
                assert!(!crosses(&cab.body, eye, center, 0.98), "{} center obscured", panel.name);
            }
            assert!(!crosses(&cab.body, eye, GAUGE, 0.963));
            for s in SIDES {
                let side = [[s * 1.48, 2.631, -9.466], [s * 1.45, 2.83, -9.327], [s * 1.454, 2.743, CREW_Z]];
                let front = [
                    nose(s * 0.13, 2.34, -0.026),
                    nose(s * 0.28, 2.593, -0.026),
                    nose(s * 0.15, 2.895, -0.026),
                ];
                for (aims, pane, other) in [(side, &glass.sides, &glass.front), (front, &glass.front, &glass.sides)] {
                    for aim in aims {
                        assert!(
                            crosses(pane, eye, aim, 1.28) && !crosses(other, eye, aim, 1.28),
                            "glazing {eye:?} to {aim:?}"
                        );
                        assert!(
                            !crosses(&body.body, eye, aim, 1.28) && !crosses(&cab.body, eye, aim, 1.28),
                            "blocked between {eye:?} and {aim:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn switches_do_not_affect_other_lights_or_geometry() {
        // 실내등과 정보판은 공통 전원을 공유하지 않는다. 한 번에 한 스위치만 끈다.
        let car = Coach { number: 1 };
        let baseline = coach(car, true, RUNNING);
        let cab_baseline = cab_shell(true, RUNNING);
        let glass = cab_glass();
        check_cab_views(&baseline, &cab_baseline, &glass);
        let options = [
            Lights { front: false, ..RUNNING },
            Lights { tail: false, ..RUNNING },
            Lights { markers: false, ..RUNNING },
            Lights { saloon: false, ..RUNNING },
            Lights { cab: false, ..RUNNING },
            Lights {
                information: false,
                ..RUNNING
            },
            RUNNING,
        ];
        for (off, lights) in options.into_iter().enumerate() {
            let near = coach(car, true, lights);
            let mid = coach(car, false, lights);
            let [cab, mid_cab] = [true, false].map(|near| cab_shell(near, lights));
            for (a, b) in [
                (&baseline.body, &near.body),
                (&cab_baseline.body, &cab.body),
                (&cab_baseline.glass, &cab.glass),
                (&baseline.text, &near.text),
                (&baseline.glass, &near.glass),
            ] {
                assert_eq!(a.indices.len(), b.indices.len());
                assert_eq!(a.vertices.len(), b.vertices.len());
                assert!(a.vertices.iter().zip(&b.vertices).all(|(p, q)| p.position == q.position));
            }
            let emits = |g: &super::super::CoachGeometry, k: u8| g.vertices.iter().any(|v| v.finish[3] == k && v.finish[2] > 0);
            for g in [&cab.body, &mid_cab.body] {
                assert_eq!(emits(g, 2), off != 0);
                assert_eq!(emits(g, 3), off != 1);
            }
            // 승객 창의 중거리 대체색과 문창, 운전대의 버튼 발광.
            assert_eq!(emits(&mid.body, 30), off != 3);
            assert_eq!(emits(&leaf(-1., true, false, lights.saloon).body, 30), off != 3);
            assert_eq!(emits(&cab.body, 4), off != 4);
            // 운전대 점등만 검사한다. 다른 화면의 신호와는 독립된 밝기다.
            assert!(cab.body.vertices.iter().filter(|v| v.finish[3] == 4).all(|v| v.finish[2] == 25));
            // 정보 화면이 끄는 것은 점등판뿐이다. 호차판과 차호 UV는 변하지 않는다.
            assert_eq!(near.text.vertices[0].uv == baseline.text.vertices[0].uv, off != 5);
            assert_eq!(near.text.vertices[4].uv, baseline.text.vertices[4].uv);
            let mut model = Model::default();
            let mut state = Car::default();
            fixtures(&mut model, &mut state, car, 0, lights, &glass);
            assert_eq!(state.near.len(), 6);
            for (name, k) in [(MARKER, 2), (ROOM_LIGHT, 3), (CAB_LIGHT, 4)] {
                assert_eq!(model.draws.iter().any(|d| d.material == mat(name)), off != k);
            }
        }
    }

    #[test]
    fn driving_dimensions_and_aisles() {
        let lengths = crate::train::intercity::intercity_lengths(super::super::IntercityKind::Itx);
        rig::check(&RIG, &lengths);
        // 견인력이 선형인 한 구간에서 출력은 2차식이다. 꼭짓점과 양 끝의 최댓값을 검사한다.
        for pair in TRACTION.windows(2) {
            let ([a, x], [b, y]) = (pair[0], pair[1]);
            let slope = (y - x) / (b - a);
            let peak = if slope < 0. { clamp((a - x / slope) * 0.5, a, b) } else { b };
            assert!(rig::read(TRACTION, peak) * peak / 3.6 <= SPEC.power.value);
        }
        assert_eq!(SPEC.cars.iter().map(|c| usize::from(c.driven)).sum::<usize>(), 12);
        assert_eq!(ROOMS.len(), CARS.len());
        for room in ROOMS {
            let car = Coach { number: room.car + 1 };
            let plan = CARS[room.car];
            assert_eq!(plan.turned, car.turned());
            assert_eq!(plan.floor, FLOOR);
            assert_eq!(plan.driven > 0, car.motor());
            assert_eq!(room.floors.len(), if car.cab() { 10 } else { 8 });
            assert_eq!(room.floors[1].z, [car.door() - DOOR * 0.5, car.door() + DOOR * 0.5]);
            assert!(
                room.floors
                    .iter()
                    .all(|f| f.x[0] >= -HALF && f.x[1] <= HALF && f.z[0] >= plan.faces[0] && f.z[1] <= plan.faces[1])
            );
            for row in BANK {
                assert!(SIDES.into_iter().all(|s| car.pair(row, s)));
            }
        }
        assert_eq!(CAB.screens.len(), 4);
        assert!(CAB.eyes[0][0] < 0. && CAB.eyes[1][0] == 0.);
        for (i, screen) in CAB.screens.iter().enumerate() {
            let [a, b, c, d] = screen.corners;
            assert!(a[0] < b[0] && b[1] > c[1] && c[0] > d[0] && d[1] < a[1]);
            assert!(screen.corners.iter().all(|p| p[2] < CAB.eyes[0][2] && p[1] < CAB.eyes[0][1]));
            assert!(CAB.screens[..i].iter().all(|other| other.name != screen.name));
        }
    }

    fn check_shared_cabs(set: &Detail) {
        use crate::train::intercity::{cross, minus};
        let model = &set.model;
        let [first, last] = [0, 5].map(|i| {
            let car = &set.cars[i];
            let labeled = car.near.iter().map(|&d| &model.draws[d]).find(|d| d.material == LABEL).unwrap();
            let Shape::Coach(labels) = &labeled.shape else { panic!() };
            let mut cab = Vec::new();
            for list in [&car.near, &car.middle] {
                let (draw, body) = list
                    .iter()
                    .find_map(|&d| {
                        let draw = &model.draws[d];
                        let Shape::Coach(g) = &draw.shape else { return None };
                        g.vertices.iter().any(|v| v.finish[3] == 2).then_some((draw, g))
                    })
                    .unwrap();
                assert!(body.vertices.iter().any(|v| v.finish[3] == 3));
                assert_eq!(draw.material, BODY[usize::from(i == 5)]);
                assert_eq!(draw.node, labeled.node);
                let axis = model.world(draw.node).elements[10];
                assert!((axis - if i == 5 { -1. } else { 1. }).abs() < 1e-9);
                cab.push(body);
            }
            let [outer, inner, sides] = [FRONT_GLASS, INNER_GLASS, SIDE_GLASS].map(|name| {
                let mut draws = car.near.iter().map(|&d| &model.draws[d]).filter(|d| d.material == mat(name));
                let draw = draws.next().unwrap();
                assert!(draws.next().is_none());
                assert_eq!(draw.node, labeled.node);
                let Shape::Coach(g) = &draw.shape else { panic!() };
                g
            });
            assert!(Arc::ptr_eq(outer, inner) && !Arc::ptr_eq(outer, sides));
            assert_eq!(outer.indices.len(), 2 * (CAB_EDGES.len() - 1) * 10 * 6);
            assert_eq!(sides.indices.len(), 2 * ((QUARTER.len() - 1) * 3 * 2 + 14) * 3);
            // 후미의 π 회전까지 반영해 양쪽 눈 위치에서는 모든 삼각형의 뒷면만 보이는지 검사한다.
            let e = model.world(labeled.node).elements;
            let world = |[x, y, z]: V| [0, 1, 2].map(|k| e[k] * x + e[k + 4] * y + e[k + 8] * z + e[k + 12]);
            let eyes = CAB.eyes.map(world);
            let platform = world([-2.6, 2.2, -14.5]);
            for tri in outer.indices.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|k| world(outer.vertices[tri[k] as usize].position.map(f64::from)));
                let n = cross(minus(b, a), minus(c, a));
                let facing = |eye: V| (0..3).map(|k| n[k] * (eye[k] - a[k])).sum::<f64>();
                assert!(eyes.into_iter().all(|eye| facing(eye) < 0.));
                assert!(facing(platform) > 0.);
            }
            (labels, cab, outer, sides)
        });
        assert!(!Arc::ptr_eq(first.0, last.0));
        assert_ne!(first.0.vertices[4].uv, last.0.vertices[4].uv);
        for k in 0..2 {
            assert!(Arc::ptr_eq(first.1[k], last.1[k]));
        }
        assert!(Arc::ptr_eq(first.2, last.2));
        assert!(Arc::ptr_eq(first.3, last.3));
    }

    fn check_controls(set: &Detail, controls: &[Control]) {
        assert_eq!(controls.len(), 62);
        let mut nodes = std::collections::HashSet::new();
        let mut seen = std::collections::HashSet::new();
        let mut shapes = HashMap::new();
        for &(i, name, node, home, motion) in controls {
            assert!(matches!(i, 0 | 5) && nodes.insert(node) && seen.insert((i, name)));
            assert_eq!(set.model.nodes[node].local.elements, home.elements);
            let parent = set.model.nodes[node].parent.unwrap();
            let car = &set.cars[i];
            assert_eq!(
                if car.turned {
                    set.model.nodes[parent].parent.unwrap()
                } else {
                    parent
                },
                i + 1
            );
            assert!(!car.joints.iter().any(|j| j.node == node));
            let draw = car.near.iter().map(|&d| &set.model.draws[d]).find(|d| d.node == node).unwrap();
            let Shape::Coach(g) = &draw.shape else { panic!() };
            assert!(!g.indices.is_empty());
            let shared = shapes.entry(name).or_insert(Arc::as_ptr(g));
            assert_eq!(*shared, Arc::as_ptr(g));
            let mut amounts = vec![0., 0.5, 1.];
            if name == "reverser" {
                amounts.push(-1.);
            }
            for t in amounts {
                let mut shift = Matrix4::new();
                match motion {
                    Motion::Turn([x, y, z], angle) => {
                        shift.make_rotation_axis(v3(x, y, z), angle * t);
                    }
                    Motion::Slide([x, y, z]) => {
                        shift.make_translation(x * t, y * t, z * t);
                    }
                }
                let pose = *Matrix4::new().multiply_matrices(home, shift);
                assert_eq!(pose.elements == home.elements, t == 0.);
                let e = pose.elements;
                // 차체 기준 시선을 가동 마디의 국소 좌표로 되돌린다.
                let local = |p: V| [0, 4, 8].map(|k| e[k] * (p[0] - e[12]) + e[k + 1] * (p[1] - e[13]) + e[k + 2] * (p[2] - e[14]));
                let eye = local(CAB.eyes[0]);
                if name == "seat" || name == "sunshade" || name.starts_with("crew_handle_") {
                    for s in SIDES {
                        for ray in [[s * 1.454, 2.743, CREW_Z], [s * 1.48, 2.631, -9.466], nose(s * 0.18, 2.895, -0.026)] {
                            assert!(!crosses(g, eye, local(ray), 1.28), "{name} obstructs driver's view at {t}");
                        }
                    }
                    if t == 0. && name == "seat" {
                        // 보조 중앙 시점에서 왼쪽 뒤 승무원문을 직접 보면 머리받침이 시선을 가린다.
                        assert!(crosses(g, local(CAB.eyes[1]), local([-1.454, 2.743, CREW_Z]), 1.28));
                    }
                }
                for panel in CAB.screens {
                    let center = along(panel.corners[0], panel.corners[2], 0.5);
                    assert!(!crosses(g, eye, local(center), 0.98), "{name} blocks {} at {t}", panel.name);
                }
                if name.starts_with("crew_handle_") {
                    let parent_x = set.model.world(parent).elements[0];
                    assert_eq!(e[12] * parent_x < 0., (name == "crew_handle_left") != car.turned);
                }
                if name.starts_with("pressure_") {
                    let x = -js::sin(SCALE) * pose.elements[0] + js::cos(SCALE) * pose.elements[4];
                    assert!((x - js::sin((2. * t - 1.) * SCALE)).abs() < 1e-9);
                }
                for v in &g.vertices {
                    let [u, v, w] = v.position.map(f64::from);
                    let e = pose.elements;
                    let [x, y, z] = [0, 1, 2].map(|k| e[k] * u + e[k + 4] * v + e[k + 8] * w + e[k + 12]);
                    if name == "sunshade" {
                        assert!(x.abs() < 0.89 && y > 2.89 && y < 3.19 && z < -9.65);
                    } else if name.starts_with("crew_handle_") {
                        assert!(x.abs() < 1.33 && x.abs() > 1.265 && (1.98..2.16).contains(&y) && (z - CREW_Z).abs() < 0.155);
                        assert_eq!(x < 0., name == "crew_handle_left");
                    } else if name == "seat" {
                        assert!(y > CAB_FLOOR && y < 2.8 && z > -9.61 && z < -8.72);
                        assert!(z > -9.355 + 0.105 || y < CAB.eyes[0][1] - 0.46);
                    } else {
                        assert!(
                            x.abs() < 1.26 && y > 1.884 && y < 2.183 && z > -10.32 && z < -9.61,
                            "{name} {x} {y} {z}"
                        );
                    }
                }
            }
        }
        for car in [0, 5] {
            for name in [
                "pressure_main",
                "pressure_brake",
                "throttle",
                "brake",
                "reverser",
                "seat",
                "button_1",
                "button_2",
                "button_3",
                "button_4",
                "button_5",
                "button_6",
            ]
            .into_iter()
            .chain(TOGGLES)
            .chain(DESK_KEYS.map(|(name, _)| name))
            .chain(["crew_handle_left", "crew_handle_right", "sunshade"])
            {
                assert!(seen.contains(&(car, name)), "{car} {name}");
            }
        }
    }

    fn check_wiper(car: &Car, model: &Model) {
        let mut parts = car.joints.iter().filter(|j| j.part == Part::Wiper);
        let arm = parts.next().unwrap();
        let blade = parts.next().unwrap();
        assert_eq!(model.nodes[blade.node].parent, Some(arm.node));
        for i in 0..=16 {
            let t = i as f64 / 16.;
            let e = Matrix4::new().multiply_matrices(arm.at(t), blade.at(t)).elements;
            if i == 0 {
                assert!(e[12] > 0.62)
            }
            if i == 8 {
                assert!(e[12].abs() < 1e-9)
            }
            if i == 16 {
                assert!(e[12] < -0.62)
            }
            for [_, v, w] in STRIP.map(rubber) {
                let [x, y, z] = [0, 1, 2].map(|k| e[k + 4] * v + e[k + 8] * w + e[k + 12]);
                assert!((2.19..3.19).contains(&y) && x.abs() < nose(wind(y), y, -0.026)[0]);
                // 같은 높이와 좌우 위치의 유리 표면을 찾아 날 중심과의 z 간격을 잰다.
                let (mut lo, mut hi) = (0., wind(y));
                for _ in 0..20 {
                    let u = 0.5 * (lo + hi);
                    if nose(u, y, -0.026)[0] < x.abs() {
                        lo = u;
                    } else {
                        hi = u;
                    }
                }
                let gap = nose(0.5 * (lo + hi), y, -0.026)[2] - z;
                assert!((0.019..0.041).contains(&gap), "sweep {t}, gap {gap} at {x} {y}");
            }
        }
    }

    fn moving_parts(car: &Car, spec: Coach, model: &Model) {
        let count = |part| car.joints.iter().filter(|j| j.part == part).count();
        assert_eq!(count(Part::Wiper), 2 * usize::from(spec.cab()));
        if spec.cab() {
            check_wiper(car, model);
        }
        assert_eq!(count(Part::Wheels), 4);
        assert_eq!(count(Part::Bogie), 2);
        assert_eq!(count(Part::Pantograph), usize::from(spec.collector()) * 3);
        for k in 0..2 {
            assert_eq!(count(Part::Door(k)), 1);
            let step = car.joints.iter().find(|j| j.part == Part::Door(k)).unwrap();
            let e = step.at(1.).elements;
            assert!((e[12] - SIDES[k] * 1.569).abs() < 1e-9 && (e[14] - spec.door()).abs() < 1e-9);
        }
        for j in &car.joints {
            assert_ne!(j.at(0.).elements, j.at(1.).elements);
            assert!(j.at(0.5).elements.iter().all(|v| v.is_finite()));
            if j.part == Part::Wheels {
                assert!(
                    car.joints
                        .iter()
                        .any(|b| b.part == Part::Bogie && Some(b.node) == model.nodes[j.node].parent)
                );
            }
        }
        if spec.collector() {
            let mut last = 0.;
            for amount in [0., 0.25, 0.5, 0.75, 1.] {
                let mut xf = Matrix4::new();
                for j in car.joints.iter().filter(|j| j.part == Part::Pantograph) {
                    xf = *Matrix4::new().multiply_matrices(xf, j.at(amount));
                }
                let y = xf.elements[13] + SHOE;
                assert!(y > last && (xf.elements[5] - 1.).abs() < 1e-8);
                last = y;
            }
            assert!((last - WIRE).abs() < 1e-8);
        }
    }

    #[test]
    fn train_fits_and_leaves_slide_towards_cabin() {
        let (set, controls) = consist(RUNNING);
        check_shared_cabs(&set);
        check_controls(&set, &controls);
        assert_eq!(set.cars.len(), 6);
        let mut bytes = HashMap::new();
        for (i, car) in set.cars.iter().enumerate() {
            let spec = Coach { number: i + 1 };
            moving_parts(car, spec, &set.model);
            assert_eq!(set.model.nodes[i + 1].parent, Some(0));
            assert_eq!(car.turned, i >= 3);
            assert!(car.near.iter().all(|d| !car.middle.contains(d)));
            let shut = car.doors([0., 0.]).unwrap();
            for side in 0..2 {
                let slot = if spec.turned() { 1 - side } else { side };
                let mut open = [0.; 2];
                open[side] = 1.;
                let slide: HashMap<_, _> = car.opened(open).collect();
                assert_eq!(slide.len(), 4);
                let a = shut[slot].1.elements;
                let b = slide[&shut[slot].0].elements;
                assert!((a[14] - spec.door()).abs() < 1e-6);
                assert!((b[14] - a[14] + spec.door().signum() * 0.97).abs() < 1e-6);
                assert!((b[12] - a[12] - SIDES[slot] * 0.075).abs() < 1e-6);
                assert!(b[14].abs() + DOOR * 0.5 < spec.end());
                assert_eq!(shut[1 - slot].1.elements, slide[&shut[1 - slot].0].elements);
                // 후부 세 객차의 회전까지 적용해 편성 기준으로 문과 발판이 같은 쪽으로 나오는지 확인한다.
                let opened_x = |node: usize| {
                    let parent = set.model.nodes[node].parent.unwrap();
                    Matrix4::new().multiply_matrices(set.model.world(parent), slide[&node]).elements[12]
                };
                assert!((opened_x(shut[slot].0) - SIDES[side] * 0.075).abs() < 1e-9);
                for j in &car.joints {
                    if let Part::Door(k) = j.part {
                        let expected = if k == slot { 1.569 } else { -1.395 };
                        assert!((opened_x(j.node) - SIDES[side] * expected).abs() < 1e-9);
                    }
                }
            }
            for (list, limit) in [(&car.near, 170_000), (&car.middle, 9_000)] {
                let mut tris = 0;
                for &d in list {
                    let draw = &set.model.draws[d];
                    assert!(!draw.visible);
                    let Shape::Coach(g) = &draw.shape else { panic!() };
                    tris += g.indices.len() / 3;
                    bytes.insert(
                        Arc::as_ptr(g),
                        g.vertices.len() * std::mem::size_of::<crate::model::CoachVertex>() + g.indices.len() * 4,
                    );
                    assert!(g.vertices.iter().all(|v| v.position.iter().all(|n| n.is_finite())));
                    // 차륜 등은 회전축을 중심으로 만들므로 마디 변환을 적용한 실제 차체 좌표로 잰다.
                    let e = set.model.world(draw.node).elements;
                    for v in &g.vertices {
                        let [u, v, w] = v.position.map(f64::from);
                        let [x, y, z] = [0, 1, 2].map(|k| e[k] * u + e[k + 4] * v + e[k + 8] * w + e[k + 12]);
                        assert!(
                            y > -0.05 && y < 4.75 && x.abs() < 1.68 && z.abs() <= spec.half(),
                            "{i} draw {d}: {x} {y} {z}"
                        );
                    }
                }
                println!("{}호차 {tris} triangles", spec.number);
                assert!(tris < limit, "car {i} {tris}/{limit}");
            }
        }
        let total = bytes.values().sum::<usize>();
        println!("ITX {total} bytes");
        assert!(total < 40_000_000, "{total}");
    }
}
