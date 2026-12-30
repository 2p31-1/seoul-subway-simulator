//! 8200호대 전기 기관차와 72석 일반실. 레일면은 y=0, 진행 방향은 -z.
//! 길이와 창·좌석 피치는 공개 제원과 일반형 객차 도면, 도장 경계·하부 기기는 사진 근사.
use super::finishes::{Stock as Decor, Surface as Skin};
use super::parts::{self, COATED, FRONT, IRON, RUBBERY, STEEL, TAIL, finish, indoor};
use super::rig::{CarPlan, Curve, Floor, Joint, Motion, Part, Proof, Room, Screen, Signal, guess, source};
use super::*;
use crate::train::geometry::{Finish, V, flat_at, side_at, tint, top_at};
use crate::operators::{Slot, paint};
use crate::train::conventional::lettering;
use crate::train::util::rgb;

mod desk;
mod far;
mod saloon;
mod shell;

pub(super) fn far(kit: &Surfaces) -> Model {
    far::make(kit)
}

const IVORY: f64 = rgb(0xecece5);
const RED: f64 = rgb(0xe0403c);
const BLUE: f64 = rgb(0x225ca2);
const GREY: f64 = rgb(0xb0b1af);
const DARK: f64 = rgb(0x202326);
const CAST: f64 = rgb(0x514e49);
const GRIME: f64 = rgb(0x695448);
const PANE: f64 = rgb(0x203844);
const PAINT: Finish = finish(0.32, 0.09, 0., 0.);
const WINDOW_NAME: &str = "mugunghwa window";
const WINDSHIELD: &str = "mugunghwa windshield";
const LABEL_NAME: &str = "mugunghwa labels";
/// 간단한 모형의 승강문 창. 비스듬히 보면 승강대의 흰 벽이 창을 채운다.
const DOOR_PANE: Finish = parts::far_pane(0.6, 0.18, 2. / 32., 30.);
/// 간단한 모형의 맨 뒤 문의 창. 똑바로 뒤에서 보면 긴 통로뿐이라 (4, 8, 23)으로 거의 검고, 비스듬히 보면 안쪽 벽이 차올라 밝다.
/// `front`가 거의 0(바이트로 1)이면 셰이더가 이 창으로 알고 각도로 섞는다. `side`는 27도에서 그린 그림을 낮과 밤에 재어 정했다.
const TAIL_PANE: Finish = parts::far_pane(0.004, 0.20, 2. / 32., 30.);
/// 객실의 등을 껐을 때의 같은 창. 뒤에서 비추는 전조등이 거울처럼 비치지 않게 거친 면으로 둔다.
const DARK_TAIL_PANE: Finish = finish(0.38, 0.06, 0., 0.);
const AISLE: f64 = rgb(0x05080c);
const DOOR: f64 = 10.97;
const END: f64 = 11.515;
const PITCH: f64 = 1.93;
const FIRST: f64 = -6.38;

const CAB_FLOOR: f64 = 1.928;
const FLOOR: f64 = 1.195;
const ENGINE: CarPlan = CarPlan {
    name: "8200호대 전기기관차",
    faces: [-9.79, 9.79],
    bogies: [-4.95, 4.95],
    shared: [false; 2],
    driven: 4,
    floor: CAB_FLOOR,
    turned: false,
};
const TRAILER: CarPlan =
    CarPlan { name: "일반실 72석", faces: [-11.75, 11.75], bogies: [-7.95, 7.95], shared: [false; 2], driven: 0, floor: FLOOR, turned: false };
const CARS: [CarPlan; 7] = [ENGINE, TRAILER, TRAILER, TRAILER, TRAILER, TRAILER, CarPlan { name: "끝 객차", ..TRAILER }];

// 게임에서 쓸 근사 곡선으로 실제 운전 자료가 아니다. 기동 320 kN, 정격 5200 kW의 상한을 사용했다.
const TRACTION: Curve = &[
    [0., 320.],
    [58.5, 320.],
    [70., 267.4],
    [80., 234.],
    [90., 208.],
    [100., 187.2],
    [110., 170.1],
    [120., 156.],
    [130., 144.],
    [140., 133.7],
    [150., 124.8],
];
const BRAKING: Curve = &[[0., 0.68], [40., 0.68], [80., 0.65], [120., 0.60], [150., 0.56]];
const COMPARE: &str = "8200호대와 8500호대 사양 비교표, 전원·성능·제동방식";
const DIMENSIONS: &str = "공개특허 KR20140056656A의 8100·8200 제원";
const COACH_PLAN: &str = "철도차량 형식도 1997년 장대형 무궁화호 일반실";
const SPEC: rig::Spec = rig::Spec {
    name: "무궁화호",
    cars: &CARS,
    width: source(3.2, COACH_PLAN),
    height: source(4.47, "국토교통 기술자료 OTKCRK180652, 8200호대 접은 상태 전고"),
    axle_base: source(3., COMPARE),
    wheel: source(1.25, DIMENSIONS),
    weight: guess(328., "기관차 88 t + 72석 일반실 6량을 40 t씩 가정"),
    seats: source(432, "장대형 일반실 72석 도면 기준 6량"),
    top_speed: source(150., COMPARE),
    power: source(5200., DIMENSIONS),
    traction: guess(TRACTION, "기동 견인력과 연속 정격을 이은 게임용 근사"),
    braking: guess(BRAKING, "객차 모드 비상 제동 거리에서 환산한 감속도보다 낮게 둔 게임용 값"),
    start_acceleration: guess(0.97, "게임용 평지 빈 차 추정. (320 kN − 328 t × 0.0056 kN/t) / 328 t"),
    emergency_deceleration: guess(0.87, "150 km/h, 1000 m 기준 등감속 환산"),
    electric_brake: source("회생제동(최대 216 kN), 전기지령 공기제동 병용", COMPARE),
    supply: source("교류 25 kV 60 Hz", COMPARE),
    signals: guess(&[Signal::Ats, Signal::Atp], "기기 배치도 ATS와 교육용 자료 ATP, 8224호 개조 상태 미확인"),
    pantographs: source(2, "8200호대 지붕 기기 배치도와 8273호 사진"),
};

// 2011년 공개된 8200호대 운전석 전경과 계기 확대 사진 기준.
// 운전자 왼쪽부터 열차 정보, 원형 계기 둘, 차내 신호, 위아래 압력계 순서다.
const PANEL_EDGES: [f64; 4] = [-1.317, -0.866, -0.374, 0.326];
const fn panel_slope(x: f64) -> f64 {
    if x < PANEL_EDGES[1] {
        0.40
    } else if x > PANEL_EDGES[2] {
        -0.34
    } else {
        0.
    }
}
const fn panel_depth(x: f64, y: f64) -> f64 {
    let edge = if x < PANEL_EDGES[1] { PANEL_EDGES[1] } else { PANEL_EDGES[2] };
    8.446 + TILT * (y - 2.65) + panel_slope(x) * (x - edge)
}
const fn display(name: &'static str, x: f64, y: f64, w: f64, h: f64) -> Screen {
    const fn point(x: f64, y: f64) -> V {
        [x, y, -panel_depth(x, y) + 0.022]
    }
    let (l, r, t, b) = (x - w / 2., x + w / 2., y + h / 2., y - h / 2.);
    Screen { name, corners: [point(l, t), point(r, t), point(r, b), point(l, b)] }
}
const CAB: rig::Cab = rig::Cab {
    eyes: [[-0.62, 3.14, -7.36], [0., 3.14, -7.36]],
    floor: CAB_FLOOR,
    screens: &[
        display("견인·제동력", -0.738, 2.675, 0.14, 0.14),
        display("속도계", -0.502, 2.675, 0.14, 0.14),
        display("차내 신호", -0.187, 2.655, 0.232, 0.168),
        display("열차 정보", -1.059, 2.655, 0.232, 0.168),
    ],
    proof: Proof::Guess("8280호 시운전 사진(OTKCRK190027 그림 67)과 2011년 8200호대 운전실·MMI·ATP 근접 사진에서 비율 추정"),
};

const fn floor(x: [f64; 2], z: [f64; 2], h: f64) -> Floor {
    Floor { x, z, y: [h; 2] }
}
const fn corridor(z: [f64; 2], half: f64) -> Floor {
    floor([-half, half], z, FLOOR)
}
// 문 아랫단과 승강대의 폭을 같이 줄여 첫 발판이 닫힌 문을 뚫지 않게 한다.
const STEP_EDGES: [f64; 4] = [1.509, 1.301, 1.032, 0.761];
const fn vestibule_floor(end: f64, side: f64, k: usize) -> Floor {
    let x = if side < 0. { [-STEP_EDGES[k], -STEP_EDGES[k + 1]] } else { [STEP_EDGES[k + 1], STEP_EDGES[k]] };
    floor(x, [end * DOOR - 0.395, end * DOOR + 0.395], FLOOR - (2 - k) as f64 * 0.216)
}
const fn saloon_floors() -> [Floor; 17] {
    let mut v = [corridor([-7.646, 10.35], 0.258); 17];
    // 양쪽 가로 통로는 칸막이 끝에서 넓어지고, 고정 끝문 안쪽에서 멈춘다.
    v[1] = corridor([-10.465, -7.646], 0.355);
    v[2] = corridor([-11.43, -10.465], STEP_EDGES[3]);
    v[3] = corridor([10.35, 10.465], 0.355);
    v[4] = corridor([10.465, 11.43], STEP_EDGES[3]);
    let mut i = 0;
    while i < 12 {
        v[i + 5] = vestibule_floor(SIDES[i / 6], SIDES[(i / 3) % 2], i % 3);
        i += 1;
    }
    v
}
const FLOORS: [Floor; 17] = saloon_floors();
// 머리받침을 끝까지 뒤로 밀었을 때에도 중앙 통로와 후벽 쪽 횡통로를 비워 둔다.
const AISLE_END: f64 = 6.92;
const CAB_FLOORS: [Floor; 4] = [
    floor([-1.275, 1.275], [-AISLE_END, -6.112], CAB_FLOOR),
    floor([-0.283, 0.283], [-7.85, -AISLE_END], CAB_FLOOR),
    floor([-1.275, 1.275], [6.112, AISLE_END], CAB_FLOOR),
    floor([-0.283, 0.283], [AISLE_END, 7.85], CAB_FLOOR),
];
const ROOMS: [Room; 7] = {
    let mut rooms = [Room { car: 0, floors: &FLOORS }; 7];
    rooms[0].floors = &CAB_FLOORS;
    let mut i = 1;
    while i < 7 {
        rooms[i].car = i;
        i += 1;
    }
    rooms
};
pub const RIG: rig::Rig = rig::Rig { spec: &SPEC, cab: Some(&CAB), rooms: &ROOMS };

fn mesh() -> CoachMesh {
    CoachMesh::new(false, false, false)
}

/// 독립 점등 기준. 시각표에 연결하기 전에는 주행 상태로 만든다.
/// 외부 행선판은 끼우는 인쇄판이고, 표시기 전원은 객실 안내기에만 걸린다.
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

fn unlit(f: Finish) -> Finish {
    let [rough, metal, _, part] = f.v;
    if part == 30. {
        finish(0.09, 0., 0., 0.)
    } else if part == 1. {
        finish(rough, metal, 0., 0.)
    } else {
        f
    }
}

struct Shell {
    lights: Lights,
    near: bool,
    // 예비 원경은 외판 한 장만 쓴다. 중경부터 앞창 너머로 운전실이 보인다.
    cab_interior: bool,
    body: CoachMesh,
    window: CoachMesh,
    text: CoachMesh,
}
impl Shell {
    fn new(near: bool) -> Self {
        Self { lights: RUNNING, near, cab_interior: near, body: mesh(), window: mesh(), text: mesh() }
    }
    fn pack(self) -> Shapes {
        Shapes::pack(self.body, self.window, self.text)
    }
    // 중간 거리에는 유리 뒤에 객실을 만들지 않는다.
    fn pane(&self) -> &CoachMesh {
        if self.near { &self.window } else { &self.body }
    }
}

fn surfaces(kit: &Surfaces) {
    // 전면창은 운전석에서 외부 선로가 보이도록 짙은 객차창과 분리한다.
    for (name, opacity) in [(WINDOW_NAME, 0.56), (WINDSHIELD, 0.30)] {
        if kit.has(mat(name)) {
            continue;
        }
        kit.set(
            name,
            Material {
                side: Side::Double,
                transparent: true,
                depth_write: false,
                opacity,
                roughness: 0.095,
                metalness: 0.15,
                vertex_colors: true,
                ..Material::standard()
            },
        );
    }
    if kit.has(mat(LABEL_NAME)) {
        return;
    }
    let labels = canvas_map(512., 256., |c, w, h| {
        c.clear_rect(0., 0., w, h);
        c.set_text_align(Align::Center);
        c.set_text_baseline(Baseline::Middle);
        let write = |text: &str, x: f64, y: f64, px: f64, col: u32| {
            c.set_font(Font::new(LETTERS, 700, px));
            c.set_fill_style(hex(col));
            c.fill_text(text, x, y, None);
        };
        write("8224", 128., 52., 94., 0x1d2331);
        // 객차의 행선표.
        write("일반열차", 384., 50., 52., 0x183f70);
        for n in 1..=6 {
            write(&n.to_string(), 40. + 80. * (n - 1) as f64, 136., 64., 0x1a2030);
        }
        for (x, seats) in [(128., "1–36"), (384., "37–72")] {
            write(seats, x, 199., 44., 0x151820);
            write("좌석번호", x, 237., 28., 0x151820);
        }
    });
    kit.set(
        LABEL_NAME,
        Material {
            map: Some(Arc::new(labels)),
            side: Side::Double,
            transparent: true,
            depth_write: false,
            roughness: 0.44,
            polygon_offset: Some([-1., -2.]),
            ..Material::standard()
        },
    );
}

fn label(x: f64, y: f64, w: f64, h: f64) -> Rect {
    [x / 512., y / 256., w / 512., h / 256.]
}

/// 관절 좌표는 바로 위 마디 기준이다. 집전기는 주행 때 뒤쪽 한 대만 올린다.
fn joint(model: &mut Model, car: &mut Car, parent: usize, part: Part, origin: V, motion: Motion) -> usize {
    let home = *Matrix4::new().make_translation(origin[0], origin[1], origin[2]);
    let mut j = Joint { part, node: 0, home, motion };
    let local = if part == Part::Pantograph { j.at(1.) } else { home };
    j.node = model.node(parent, local);
    car.joints.push(j);
    j.node
}

// 축에서 본 양끝의 가로·높이와 암 회전면에서 유리 쪽으로 들어가는 거리(m).
// 차창 중앙으로 갈수록 유리가 조금 앞으로 나오므로 위 끝의 오프셋을 작게 둔다.
const BLADE_ENDS: [V; 2] = [[-0.036, 0.306, 0.040], [-0.096, 0.812, 0.037]];
const BLADE_RADIUS: f64 = 0.011;
fn wiper_origin(s: f64, d: f64) -> V {
    [s * 0.882, 2.692, d * (cab_nose(2.692) + 0.043)]
}
fn wiper_blade(s: f64, d: f64) -> [V; 2] {
    BLADE_ENDS.map(|[x, y, inset]| {
        let n = inset / 0.61_f64.hypot(1.);
        [s * x, y - 0.61 * n, -d * (0.61 * y + n)]
    })
}

fn wiper(s: f64, d: f64) -> Shapes {
    let m = mesh();
    // 전면창 경사에 맞춘 회전면에서 암과 고무날을 한 벌로 둔다.
    let p = |x: f64, y: f64| [s * x, y, -d * 0.61 * y];
    for a in [-0.047, 0.047] {
        m.rod(IRON, DARK, p(a, 0.), p(a - 0.076, 0.471), 0.011, 7., 0.01, true);
    }
    m.rod(STEEL, CAST, p(-0.057, 0.), p(0.057, 0.), 0.018, 7., 0.018, true);
    m.rod(IRON, DARK, p(-0.138, 0.471), p(-0.011, 0.471), 0.014, 7., 0.014, true);
    let [low, high] = wiper_blade(s, d);
    let clip = crate::train::geometry::along(low, high, (0.471 - BLADE_ENDS[0][1]) / (BLADE_ENDS[1][1] - BLADE_ENDS[0][1]));
    m.rod(IRON, CAST, [clip[0], 0.471, -d * 0.61 * 0.471], clip, 0.013, 8., 0.009, true);
    m.rod(RUBBERY, DARK, high, low, BLADE_RADIUS, 8., BLADE_RADIUS, true);
    Shapes::pack(m, mesh(), mesh())
}

const PIVOT: V = [0., 4.10, 5.66];
const ARM: V = [0., 0.071, -1.13];
const LINK: V = [0., 0.071, 1.13];
fn collector(k: usize) -> Shapes {
    let m = mesh();
    match k {
        0 => {
            m.rod(STEEL, CAST, [0.; 3], ARM, 0.048, 10., 0.041, true);
            m.rod(IRON, DARK, [0.109, 0., 0.], [0.09, 0.056, -1.11], 0.019, 7., 0.019, true);
        }
        1 => {
            for s in SIDES {
                m.rod(STEEL, CAST, [s * 0.035, 0., 0.], [s * 0.247, LINK[1], LINK[2]], 0.025, 8., 0.019, true);
            }
            m.rod(STEEL, CAST, [-0.108, 0., 0.], [0.108, 0., 0.], 0.057, 9., 0.057, true);
        }
        _ => {
            m.rod(STEEL, CAST, [-0.336, 0., 0.], [0.336, 0., 0.], 0.021, 7., 0.021, true);
            for a in SIDES {
                let z = a * 0.184;
                m.rod(IRON, DARK, [-0.537, 0.082, z], [0.537, 0.082, z], 0.018, 8., 0.018, true);
                m.rod(IRON, CAST, [a * 0.267, 0., -0.198], [a * 0.267, 0., 0.198], 0.021, 8., 0.021, true);
                for s in SIDES {
                    m.rod(IRON, CAST, [s * 0.263, 0., z], [s * 0.263, 0.073, z], 0.018, 7., 0.018, true);
                    m.tube(
                        STEEL,
                        GREY,
                        &[[s * 0.537, 0.082, z], [s * 0.683, 0.06, z], [s * 0.782, -0.014, z], [s * 0.851, -0.101, z]],
                        0.016,
                        7.,
                        false,
                    );
                }
            }
        }
    }
    Shapes::pack(m, mesh(), mesh())
}

struct Truck {
    frame: [Shapes; 2],
    wheels: [Shapes; 2],
    radius: f64,
    half: f64,
}
impl Truck {
    fn new(spacing: f64, r: f64) -> Self {
        let frame = [true, false].map(|near| {
            let shell = Shell::new(near);
            bogie(&shell, 0., spacing, r);
            shell.pack()
        });
        let wheels = [true, false].map(|near| {
            let m = mesh();
            wheel_pair(&m, near, 0., 0., r);
            Shapes::pack(m, mesh(), mesh())
        });
        Self { frame, wheels, radius: r, half: spacing / 2. }
    }
}

/// 차량 번호(0부터), 조작부 이름, 마디, 기준 자세, 기준 자세에 적용할 국소 운동.
/// 공용 Part의 문과 와이퍼 마디는 여기에 중복 등록하지 않는다.
pub(super) type CabControl = (usize, &'static str, usize, Matrix4, Motion);

const HANDLES: [f64; 4] = [-1.165, -0.438, -0.319, -1.031];
const GRIP_HEIGHT: [f64; 4] = [0.117, 0.111, 0.095, 0.068];
const HANDLE_PIVOT: [f64; 2] = [2.54, 8.104];
const PRESSURE_X: f64 = 0.022;
const PRESSURE_Y: [f64; 2] = [2.706, 2.588];
const SEAT: V = [-0.62, 1.96, -7.42];
const TILT: f64 = 0.32;
const DIAL_SWEEP: f64 = 4.65;
const SEAT_SLIDE: f64 = 0.115;
const BLINDS: [f64; 2] = [0.185, 0.235];
const fn hood_edge(x: f64) -> f64 {
    panel_depth(x, 2.65) - 0.058
}
const HOOD_BOTTOM: f64 = 2.786;

/// 경사와 좌우 꺾임을 동시에 고려한 면 법선과 정규직교 기저.
fn dial_axis(x: f64) -> V {
    let slope = panel_slope(x);
    let q = TILT.hypot(1.).hypot(slope);
    [slope / q, TILT / q, 1. / q]
}

fn dial_point(x: f64, angle: f64, across: f64, radial: f64) -> V {
    let (sin, cos) = angle.sin_cos();
    let slope = panel_slope(x);
    let a = slope.hypot(1.);
    let u = (across * cos + radial * sin) / a;
    let v = (radial * cos - across * sin) / (a * a.hypot(TILT));
    [u - v * slope * TILT, v * a * a, -u * slope - v * TILT]
}

fn cab_half(y: f64) -> f64 {
    1.5 - (y - CAB_SHOULDER).max(0.) * 0.5
}

fn cab_nose(y: f64) -> f64 {
    9.38 - (y - 2.38).max(0.) * 0.61
}

fn cab_edge(y: f64) -> f64 {
    8.70 - (y - 2.38).max(0.) * 0.55
}

fn operator_seat(m: &CoachMesh) {
    let cloth = rgb(0x344761);
    let dim = indoor(0.37);
    m.housing(IRON, CAST, [0., 0.021, 0.], [0.38, 0.042, 0.389], 0.024, 'y', 2.);
    m.rod(IRON, CAST, [0., 0.039, 0.], [0., 0.352, 0.], 0.084, 12., 0.059, true);
    for i in 0..7 {
        let y = 0.071 + 0.035 * i as f64;
        m.rod(RUBBERY, DARK, [0., y, 0.], [0., y + 0.021, 0.], 0.091, 12., 0.084, true);
    }
    m.housing(dim, cloth, [0., 0.399, 0.], [0.518, 0.114, 0.505], 0.044, 'y', 3.);
    m.housing(dim, cloth, [0., 0.744, 0.238], [0.501, 0.689, 0.129], 0.063, 'z', 3.);
    m.housing(dim, cloth, [0., 1.128, 0.269], [0.362, 0.177, 0.14], 0.051, 'z', 3.);
    for s in SIDES {
        m.housing(dim, rgb(0x2a3748), [s * 0.208, 0.735, 0.169], [0.073, 0.542, 0.081], 0.032, 'y', 3.);
        m.housing(dim, DARK, [s * 0.276, 0.567, 0.052], [0.065, 0.066, 0.369], 0.019, 'x', 2.);
        m.box_(dim, CAST, [s * 0.276, 0.487, 0.187], [0.037, 0.164, 0.046]);
    }
}

/// 두 운전실은 반 바퀴 돌려 이은 같은 부품이다. 회전축과 손잡이 길이는 사진 비율 추정이다.
fn cab_mechanisms(on: bool, mut attach: impl FnMut(&'static str, Matrix4, Motion, &Shapes)) {
    let mut pair = |names: [&'static str; 2], [x, y, z]: V, motion: Motion, m: CoachMesh| {
        let shape = Shapes::pack(m, mesh(), mesh());
        for (k, d) in SIDES.into_iter().enumerate() {
            let home = posed(v3(-d * x, y, -d * z), Euler::new(0., if k == 0 { 0. } else { js::PI }, 0.));
            attach(names[k], home, motion, &shape);
        }
    };
    let dim = if on { indoor(0.37) } else { COATED };
    for (i, names) in
        [["throttle", "rear_throttle"], ["brake", "rear_brake"], ["independent_brake", "rear_independent_brake"], ["reverser", "rear_reverser"]]
            .into_iter()
            .enumerate()
    {
        let m = mesh();
        let h = GRIP_HEIGHT[i];
        let stem = |v: f64| [0., v, v * 0.31];
        let grip = |v: f64| [0., h + v, h * 0.31];
        m.rod(STEEL, CAST, [-0.023, 0., 0.], [0.023, 0., 0.], 0.024, 10., 0.024, true);
        m.rod(STEEL, if i == 3 { GREY } else { DARK }, stem(0.), stem(h), 0.011, 10., 0.009, true);
        // 기부 주름관, 끝으로 갈수록 벌어지는 그립, 구형 그립을 구분한다.
        if i == 3 {
            for j in 0..4 {
                let v = 0.013 + j as f64 * 0.007;
                m.rod(RUBBERY, DARK, stem(v), stem(v + 0.006), 0.023, 10., 0.019, true);
            }
            m.rod(dim, DARK, grip(-0.017), grip(0.017), 0.016, 12., 0.021, true);
        } else if i == 2 {
            for j in 0..7 {
                let lat = |k: i32| (k as f64 / 7. - 0.5) * js::PI;
                let point = |k| grip(0.023 * lat(k).sin());
                let r = |k| 0.023 * lat(k).cos().max(0.01);
                m.rod(dim, DARK, point(j), point(j + 1), r(j), 12., r(j + 1), false);
            }
        } else {
            m.rod(dim, DARK, grip(-0.018), grip(0.014), 0.012, 12., 0.027, true);
            m.rod(dim, DARK, grip(0.014), grip(0.019), 0.027, 12., 0.022, true);
        }
        let turn = [-0.79, -0.69, -0.63, -0.58][i];
        pair(names, [HANDLES[i], HANDLE_PIVOT[0], -HANDLE_PIVOT[1]], Motion::Turn([1., 0., 0.], turn), m);
    }

    // 계기판 법선에 맞춘 바늘은 회전해도 눈금과의 간격이 일정하다.
    for (i, names) in
        [["effort", "rear_effort"], ["speed", "rear_speed"], ["pressure_main", "rear_pressure_main"], ["pressure_brake", "rear_pressure_brake"]]
            .into_iter()
            .enumerate()
    {
        let m = mesh();
        let center = if i < 2 {
            let [a, _, c, _] = CAB.screens[i].corners;
            [(a[0] + c[0]) / 2., (a[1] + c[1]) / 2., (a[2] + c[2]) / 2. + 0.005]
        } else {
            let y = PRESSURE_Y[i - 2];
            [PRESSURE_X, y, -panel_depth(PRESSURE_X, y) + 0.034]
        };
        let angle = if i == 0 { 0. } else { -DIAL_SWEEP * 0.5 };
        let axis = dial_axis(center[0]);
        let r = if i < 2 { 0.055 } else { 0.037 };
        let p = |u, v| dial_point(center[0], angle, u, v);
        let red = if i < 2 { DARK } else { rgb(0xe96243) };
        let lit = if on && i >= 2 { indoor(0.77) } else { COATED };
        m.tri(lit, red, p(-0.003, -0.012), p(0., r), p(0.003, -0.012));
        m.rod(dim, CAST, [0.; 3], axis.map(|v| v * 0.004), 0.007, 12., 0.006, true);
        pair(names, center, Motion::Turn(axis, if i == 0 { -DIAL_SWEEP * 0.5 } else { -DIAL_SWEEP }), m);
    }
    for (i, names) in [["wiper_switch", "rear_wiper_switch"], ["headlight_switch", "rear_headlight_switch"]].into_iter().enumerate() {
        let m = mesh();
        m.rod(STEEL, GREY, [0.; 3], [0., 0.034, 0.012], 0.006, 8., 0.005, true);
        m.housing(dim, if i == 0 { DARK } else { IVORY }, [0., 0.043, 0.015], [0.021, 0.026, 0.024], 0.007, 'x', 2.);
        pair(names, [0.014 + 0.061 * i as f64, 2.535, -8.118], Motion::Turn([1., 0., 0.], -0.71), m);
    }
    let button = mesh();
    button.rod(dim, RED, [0.; 3], [0., 0.028, 0.], 0.046, 12., 0.043, true);
    pair(["alert", "rear_alert"], [0.184, 2.557, -8.118], Motion::Slide([0., -0.012, 0.]), button);
    let seat = mesh();
    if !on {
        seat.surface.set(Some(unlit));
    }
    operator_seat(&seat);
    pair(["seat", "rear_seat"], SEAT, Motion::Slide([0., 0., SEAT_SLIDE]), seat);
}

pub(super) fn make_with_controls(kit: &Surfaces, lights: Lights) -> (Detail, Vec<CabControl>) {
    surfaces(kit);
    let mut controls = Vec::with_capacity(24);
    let mut model = Model::default();
    // 차량 마디 1~7을 먼저 확보한다. 가까움과 중간 거리의 문짝은 서로 다른 draw를 쓴다.
    for _ in 0..7 {
        model.node(0, Matrix4::new());
    }
    let partition = shell::front_partition();
    let people = [0, 1, 2].map(|v| riders(lights.saloon, v));
    let engines = [true, false].map(|near| locomotive(near, lights));
    let coaches = [true, false].map(|near| coach(near, lights));
    let ends = [false, true].map(|tail| [true, false].map(|near| end_wall(near, tail, lights)));
    let leaves = SIDES.map(|e| SIDES.map(|s| [true, false].map(|near| leaf(near, s, e))));
    let trucks = [Truck::new(SPEC.axle_base.value, SPEC.wheel.value * 0.5), Truck::new(2.10, 0.43)];
    let mut cars = Vec::with_capacity(7);
    for i in 0..7 {
        let node = i + 1;
        let mut car = Car::default();
        let add = |model: &mut Model, car: &mut Car, node, k: usize, shapes: &Shapes| {
            let list = if k == 0 { &mut car.near } else { &mut car.middle };
            for (g, material) in [
                (&shapes.body, BODY[(i == 6) as usize]),
                (&shapes.glass, mat(if i == 0 { WINDSHIELD } else { WINDOW_NAME })),
                (&shapes.text, mat(LABEL_NAME)),
            ] {
                if g.indices.is_empty() {
                    continue;
                }
                let mut draw = Draw::new(Shape::Coach(g.clone()), material);
                (draw.node, draw.visible, draw.receive_shadow) = (node, false, true);
                draw.cast_shadow = Arc::ptr_eq(g, &shapes.body);
                list.push(model.push(draw));
            }
        };
        let truck = &trucks[(i != 0) as usize];
        for z in SPEC.cars[i].bogies {
            let bogie = joint(&mut model, &mut car, node, Part::Bogie, [0., 0., z], Motion::Turn([0., 1., 0.], 1.));
            for k in 0..2 {
                add(&mut model, &mut car, bogie, k, &truck.frame[k]);
            }
            for d in SIDES {
                let axis = joint(&mut model, &mut car, bogie, Part::Wheels, [0., truck.radius, d * truck.half], Motion::Turn([1., 0., 0.], -1.));
                for k in 0..2 {
                    add(&mut model, &mut car, axis, k, &truck.wheels[k]);
                }
            }
        }
        if i == 0 {
            cab_mechanisms(lights.cab, |name, home, motion, shape| {
                let moving = model.node(node, home);
                add(&mut model, &mut car, moving, 0, shape);
                controls.push((i, name, moving, home, motion));
            });
            // 회전면의 법선은 창의 경사에서 계산한다.
            let q = (1. + 0.61_f64.powi(2)).sqrt();
            for d in SIDES {
                for s in SIDES {
                    let origin = wiper_origin(s, d);
                    let w = joint(&mut model, &mut car, node, Part::Wiper, origin, Motion::Turn([0., 0.61 / q, d / q], s * d * 0.853));
                    let blade = wiper(s, d);
                    for lod in 0..2 {
                        add(&mut model, &mut car, w, lod, &blade);
                    }
                }
            }
            // 같은 길이의 두 링크가 반대로 돌아 습판의 높이만 달라진다.
            let theta = (0.2 / ARM[1].hypot(ARM[2])).asin() - ARM[1].atan2(-ARM[2]);
            let mut parent = node;
            for (k, (offset, angle)) in [(PIVOT, theta), (ARM, -2. * theta), (LINK, theta)].into_iter().enumerate() {
                parent = joint(&mut model, &mut car, parent, Part::Pantograph, offset, Motion::Turn([1., 0., 0.], angle));
                let link = collector(k);
                for lod in 0..2 {
                    add(&mut model, &mut car, parent, lod, &link);
                }
            }
            for (k, shape) in engines.iter().enumerate() {
                add(&mut model, &mut car, node, k, shape);
            }
        } else {
            if i == 1 {
                add(&mut model, &mut car, node, 0, &partition);
            }
            add(&mut model, &mut car, node, 0, &people[(i - 1) % 3]);
            for (k, shape) in coaches.iter().enumerate() {
                add(&mut model, &mut car, node, k, shape);
                add(&mut model, &mut car, node, k, &ends[(i == 6) as usize][k]);
            }
            let number = |s: f64, e: f64| {
                let t = mesh();
                let rect = label((i - 1) as f64 * 80., 96., 80., 80.);
                t.sticker(COATED, rect, &|u, y| [s * (coach_half(y) + 0.018), y, DOOR * e - s * u], 0., 1.605, 0.138, 0.138);
                Shapes::pack(mesh(), mesh(), t)
            };
            // 앞쪽 출입문은 공용 제어기, 뒤쪽 출입문은 반대 방향으로 미는 별도 마디다.
            let hinges = SIDES.map(|_| (model.node(node, Matrix4::new()), Matrix4::new()));
            for (k, s) in SIDES.into_iter().enumerate() {
                let rear = joint(&mut model, &mut car, node, Part::Door(k), [0.; 3], Motion::Slide([s * 0.075, 0., -0.97]));
                for (end, hinge) in [hinges[k].0, rear].into_iter().enumerate() {
                    for lod in 0..2 {
                        add(&mut model, &mut car, hinge, lod, &leaves[end][k][lod]);
                    }
                    add(&mut model, &mut car, hinge, 0, &number(s, SIDES[end]));
                }
            }
            car.rear_plug = true;
            car.leaves = Some(hinges);
        }
        cars.push(car);
    }
    (Detail { model, cars }, controls)
}

fn wheel_pair(m: &CoachMesh, near: bool, y: f64, z: f64, r: f64) {
    if near {
        m.rod(IRON, CAST, [-1., y, z], [1., y, z], 0.11, 12., 0.11, true);
    }
    for s in SIDES {
        let disk = |f, c, x: f64, w: f64, r, n| m.rod(f, c, [s * x, y, z], [s * (x + w), y, z], r, n, r, true);
        disk(STEEL, rgb(0x95928b), 0.7, 0.13, r, if near { 28. } else { 12. });
        if near {
            disk(IRON, CAST, 0.68, 0.026, r + 0.024, 28.);
            disk(IRON, GRIME, 0.83, 0.011, r - 0.045, 24.);
            disk(IRON, DARK, 0.841, 0.013, r - 0.103, 24.);
            disk(STEEL, CAST, 0.854, 0.20, 0.145, 18.);
            for k in 0..8 {
                let a = k as f64 * js::PI / 4.;
                m.box_(STEEL, CAST, [s * 0.859, y + (r - 0.157) * a.cos(), z + (r - 0.157) * a.sin()], [0.015, 0.034, 0.034]);
            }
        }
    }
}

/// 8200호대는 축거 3 m, 차륜 지름 1.25 m. 객차와 발전차는 짧은 비동력 대차.
fn bogie(shell: &Shell, z: f64, spacing: f64, r: f64) {
    let m = &shell.body;
    let powered = r > 0.5;
    let y = r + 0.11;
    m.box_(IRON, DARK, [0., y, z], [1.94, 0.28, spacing + 0.36]);
    for s in SIDES {
        shell::suspension(m, shell.near, s, z, spacing, r);
        let x = s * 1.035;
        m.box_(IRON, CAST, [x, y, z], [0.24, 0.235, spacing + 0.58]);
        if shell.near {
            m.box_(STEEL, CAST, [x, y + 0.13, z], [0.31, 0.038, spacing + 0.65]);
            m.box_(IRON, GRIME, [x, y - 0.13, z], [0.29, 0.039, spacing + 0.59]);
            // 2차 현가와 사선 댐퍼
            for d in SIDES {
                let p = z + d * spacing * 0.125;
                let top = if powered { 1.16 } else { 1.02 };
                m.rod(RUBBERY, DARK, [x, y + 0.14, p], [x, top, p], 0.154, 12., 0.145, true);
                for k in 0..5 {
                    let h = y + 0.14 + (top - y - 0.17) * k as f64 / 4.;
                    m.rod(IRON, CAST, [x, h, p], [x, h + 0.023, p], 0.173, 12., 0.167, true);
                }
                m.rod(STEEL, GREY, [x * 1.19, y, p], [x * 1.19, top, p + d * 0.28], 0.03, 8., 0.03, true);
                m.rod(IRON, GRIME, [x * 1.19, y, p], [x * 1.19, (y + top) * 0.5, p + d * 0.14], 0.057, 8., 0.057, true);
            }
        }
    }
    for d in SIDES {
        let p = z + d * spacing / 2.;
        if shell.near {
            if powered {
                m.rod(IRON, CAST, [-0.57, 0.58, p - d * 0.46], [0.57, 0.58, p - d * 0.46], 0.345, 16., 0.345, true);
            }
        }
        for s in SIDES {
            if !shell.near {
                continue;
            }
            m.rod(IRON, DARK, [s * 1.075, r, p], [s * 1.231, r, p], 0.156, 16., 0.156, true);
            m.rod(IRON, GRIME, [s * 1.231, r, p], [s * 1.271, r, p], 0.109, 16., 0.109, true);
            for k in 0..6 {
                let theta = k as f64 * js::PI / 3.;
                let q = [1.285 * s, r + 0.075 * theta.cos(), p + 0.075 * theta.sin()];
                m.box_(STEEL, CAST, q, [0.028; 3]);
            }
            // 축상 스프링과 바깥쪽 제륜자
            for sign in SIDES {
                let a = p + sign * 0.21;
                m.rod(RUBBERY, DARK, [s * 1.109, r - 0.10, a], [s * 1.109, r + 0.26, a], 0.07, 8., 0.07, true);
                for k in 0..6 {
                    let h = r - 0.08 + 0.055 * k as f64;
                    m.rod(IRON, CAST, [s * 1.109, h, a], [s * 1.109, h + 0.028, a], 0.106, 9., 0.106, true);
                }
            }
            let brake = p + d * (r + 0.06);
            m.box_(IRON, GRIME, [s * 0.77, r, brake], [0.18, 0.30, 0.085]);
            m.rod(IRON, CAST, [s * 0.85, r - 0.09, brake], [s * 1.05, y + 0.08, p + d * 0.23], 0.042, 7., 0.042, true);
        }
    }
}

fn equipment(shell: &Shell, span: f64) {
    let m = &shell.body;
    let h = if span < 2.5 { 0.66 } else { 0.58 };
    for (j, f) in [-0.75, -0.25, 0.25, 0.75].into_iter().enumerate() {
        let z = span * f;
        let depth = span * 0.455;
        if j == 1 {
            for s in SIDES {
                m.rod(IRON, CAST, [s * 0.79, h, z - depth / 2.], [s * 0.79, h, z + depth / 2.], 0.26, 12., 0.26, true);
                if shell.near {
                    for d in SIDES {
                        let p = z + d * depth * 0.31;
                        m.rod(STEEL, GRIME, [s * 0.79, h, p], [s * 0.79, h, p + 0.035], 0.276, 12., 0.276, true);
                        m.box_(IRON, CAST, [s * 1.023, h + 0.22, p], [0.055, 0.51, 0.035]);
                    }
                }
            }
            continue;
        }
        let x = if j == 3 { 0.93 } else { 1.14 };
        m.box_(IRON, CAST, [0., h + 0.085, z], [x * 2., 0.72, depth]);
        if !shell.near {
            continue;
        }
        for s in SIDES {
            let face = side_at(s * (x + 0.004));
            m.ring(STEEL, GRIME, &face, z, h + 0.09, depth * 0.92, 0.63, 0.035, 0.024);
            for k in 0..9 {
                let u = z + (k as f64 - 4.) * depth * 0.065;
                m.sheet(IRON, DARK, &face, u - 0.008, h - 0.10, u + 0.008, h + 0.27, None);
            }
            m.box_(STEEL, GREY, [s * (x + 0.015), h + 0.29, z + depth * 0.37], [0.03, 0.048, 0.14]);
        }
    }
}

// 레일면에서 연결기 중심까지는 약 880 mm.
// 8200호대 공기관은 매단 모양이 호기마다 다르다. 정면에서 왼쪽은 바깥으로,
// 오른쪽은 중앙으로 휘고 오른쪽 소켓에만 가는 U자 배선이 있는 예를 따른다.
// 각 열은 y, |z|, 왼쪽 |x|, 오른쪽 |x|. 마지막 구간은 금속 마구리다.
const BRAKE_HOSE: [[f64; 4]; 8] = [
    [0.992, 9.557, 0.451, 0.451],
    [0.907, 9.620, 0.442, 0.429],
    [0.793, 9.674, 0.417, 0.387],
    [0.665, 9.703, 0.402, 0.335],
    [0.528, 9.716, 0.438, 0.269],
    [0.397, 9.719, 0.526, 0.181],
    [0.304, 9.717, 0.638, 0.072],
    [0.262, 9.716, 0.701, 0.011],
];

fn engine_coupler(m: &CoachMesh, d: f64) {
    let at = |x: f64, y, z: f64| [d * x, y, d * z];
    // 연결기 뒤 완충판과 상하 턱, 한쪽 턱에 물린 너클과 세로 핀.
    m.housing(IRON, CAST, at(0., 0.889, 9.428), [0.782, 0.456, 0.103], 0.061, 'z', 3.);
    m.housing(IRON, DARK, at(0., 0.882, 9.485), [0.557, 0.303, 0.084], 0.038, 'z', 3.);
    m.housing(IRON, CAST, at(0., 0.887, 9.568), [0.330, 0.287, 0.165], 0.049, 'z', 3.);
    for y in [0.761, 1.009] {
        m.housing(IRON, GRIME, at(0.021, y, 9.654), [0.293, 0.067, 0.207], 0.050, 'y', 2.);
    }
    m.rod(STEEL, CAST, at(0.106, 0.702, 9.671), at(0.106, 1.067, 9.671), 0.059, 12., 0.059, true);
    m.housing(IRON, GRIME, at(-0.108, 0.877, 9.688), [0.169, 0.303, 0.181], 0.069, 'y', 3.);
    m.housing(STEEL, CAST, at(-0.047, 0.877, 9.746), [0.177, 0.203, 0.085], 0.032, 'y', 3.);
    m.box_(IRON, DARK, at(0.027, 0.88, 9.663), [0.084, 0.155, 0.033]);

    for s in SIDES {
        let side = |x: f64, y, z| at(s * x, y, z);
        let hose = BRAKE_HOSE.map(|[y, z, left, right]| side(if s < 0. { left } else { right }, y, z));
        m.housing(IRON, CAST, side(0.479, 1.039, 9.413), [0.175, 0.190, 0.091], 0.019, 'z', 2.);
        m.rod(IRON, DARK, side(0.476, 1.079, 9.446), hose[0], 0.081, 12., 0.063, true);
        m.rod(STEEL, GREY, side(0.457, 1.019, 9.519), hose[0], 0.076, 10., 0.070, true);
        m.rod(STEEL, GREY, side(0.512, 1.012, 9.521), side(0.593, 0.908, 9.532), 0.013, 7., 0.010, true);
        m.tube(RUBBERY, DARK, &hose[..7], 0.041, 10., false);
        m.rod(STEEL, GREY, hose[0], hose[1], 0.054, 10., 0.046, true);
        m.rod(STEEL, CAST, hose[6], hose[7], 0.057, 10., 0.050, true);
        // 전면 하단의 탈착식 덮개 위쪽을 따라 이어지는 가는 굽은 관.
        m.tube(
            STEEL,
            CAST,
            &[side(0.247, 1.278, 9.506), side(0.234, 1.200, 9.527), side(0.196, 1.174, 9.535), side(0., 1.174, 9.535)],
            0.012,
            7.,
            false,
        );
        m.tube(
            STEEL,
            CAST,
            &[side(0.727, 1.271, 9.498), side(1.152, 1.271, 9.498), side(1.194, 1.243, 9.473), side(1.194, 0.824, 9.342)],
            0.016,
            8.,
            false,
        );
        for x in [0.848, 1.059] {
            m.rod(IRON, CAST, side(x, 0.962, 9.416), side(x, 0.962, 9.541), 0.097, 12., 0.084, true);
            m.rod(STEEL, CAST, side(x, 0.962, 9.532), side(x, 0.962, 9.555), 0.092, 12., 0.088, true);
            m.rod(RUBBERY, DARK, side(x, 0.962, 9.555), side(x, 0.962, 9.563), 0.068, 12., 0.066, true);
            m.box_(IRON, CAST, side(x, 1.058, 9.528), [0.073, 0.03, 0.077]);
            if s > 0. {
                let cable = |u: f64, y, z| side(x + u, y, z);
                m.rod(IRON, GREY, cable(0., 0.962, 9.558), cable(0., 0.84, 9.624), 0.053, 10., 0.046, true);
                m.tube(
                    RUBBERY,
                    DARK,
                    &[
                        cable(0., 0.84, 9.624),
                        cable(0.022, 0.666, 9.649),
                        cable(0.033, 0.445, 9.668),
                        cable(0.016, 0.339, 9.675),
                        cable(-0.03, 0.303, 9.672),
                        cable(-0.084, 0.327, 9.652),
                        cable(-0.125, 0.475, 9.604),
                        cable(-0.080, 0.701, 9.398),
                    ],
                    0.018,
                    8.,
                    false,
                );
            }
        }
    }
}

fn coupling(shell: &Shell, d: f64, z: f64, engine: bool) {
    let m = &shell.body;
    let p = |x, y, a: f64| [x, y, d * (z - a)];
    if engine && shell.near {
        engine_coupler(m, d);
        return;
    }
    m.box_(IRON, DARK, p(0., 0.88, 0.35), [0.275, 0.22, 0.68]);
    m.box_(IRON, CAST, p(0., 0.88, 0.125), [0.355, 0.32, 0.245]);
    if !shell.near {
        return;
    }
    m.box_(IRON, GRIME, p(-0.15, 0.89, 0.065), [0.094, 0.35, 0.13]);
    m.box_(IRON, DARK, p(0.05, 0.875, 0.007), [0.146, 0.15, 0.012]);
    m.rod(STEEL, GRIME, p(-0.088, 0.675, 0.14), p(-0.088, 1.069, 0.14), 0.055, 10., 0.055, true);
    let b = 0.23;
    for s in SIDES {
        for (i, x) in [0.43, 0.86, 1.035].into_iter().enumerate() {
            let point = |a: f64, y, u| p(s * (x + a), y, u);
            let h = 0.95;
            let r = if i == 0 { 0.041 } else { 0.026 };
            m.box_(IRON, CAST, point(0., h, b), [0.115, 0.143, 0.086]);
            m.rod(STEEL, GREY, point(0., h, b), point(0., h - 0.09, b * 0.6), r * 1.45, 9., r * 1.45, true);
            let v = 0.28 + i as f64 * 0.057;
            m.tube(
                RUBBERY,
                DARK,
                &[
                    point(0., h - 0.09, b * 0.6),
                    point(0.045, 0.61, 0.12),
                    point(0.04, v + 0.07, 0.10),
                    point(-0.05, v, 0.11),
                    point(-0.17, v + 0.025, 0.15),
                    point(-0.25, 0.49, 0.18),
                    point(-0.245, 0.77, b),
                ],
                r,
                8.,
                false,
            );
        }
    }
}

/// 액자형 2연 전조등과 그 가운데 위쪽의 단독등. 뒤 운전실은 객차와 맞닿아 소등한다.
fn lamp(shell: &Shell, p: V, d: f64, r: f64, lit: Option<Finish>, lens: f64) {
    lamp_mesh(&shell.body, shell.near, p, d, r, lit, lens);
}

fn lamp_mesh(m: &CoachMesh, detailed: bool, p: V, d: f64, r: f64, lit: Option<Finish>, lens: f64) {
    let [x, y, z] = p;
    let at = |u| [x, y, z + d * u];
    let n = if detailed { 20. } else { 8. };
    m.rod(STEEL, GREY, at(0.), at(0.024), r, n, r * 0.95, true);
    if detailed {
        m.rod(RUBBERY, DARK, at(0.024), at(0.028), r * 0.86, n, r * 0.86, true);
        m.rod(STEEL, IVORY, at(0.028), at(0.032), r * 0.77, n, r * 0.77, true);
    }
    m.rod(lit.unwrap_or(COATED), lens, at(0.024), at(0.041), r * 0.68, n, r * 0.59, true);
    if detailed && r > 0.1 {
        // M10에서 보이는 반사경의 작은 원형 구획. 실제 광원 수나 광도는 추정하지 않는다.
        let cell = |u, v| [x + u, y + v, z + d * 0.042];
        for k in 0..8 {
            let a = k as f64 * js::PI * 0.25;
            m.round(
                lit.unwrap_or(STEEL),
                if lit.is_some() { IVORY } else { CAST },
                &cell,
                r * 0.392 * a.cos(),
                r * 0.392 * a.sin(),
                0.022,
                0.022,
                0.011,
                2.,
            );
        }
    }
}

/// 제어대의 두 원형 계기와 오른쪽 표시기. 화면 내용은 점등 예시로 운전값과 연동하지 않는다.
fn instrument(m: &CoachMesh, screen: &Screen, i: usize, d: f64, on: bool) {
    let [[left, top, back], _, [right, bottom, front], _] = screen.corners;
    let (x, y, z) = ((left + right) * 0.5, (top + bottom) * 0.5, -(back + front) * 0.5);
    let (w, h) = (right - left, top - bottom);
    let at = |u: f64, v: f64, depth: f64| [-d * (x + u), y + v, d * (z + TILT * v + panel_slope(x) * u - depth)];
    let layer = |dep| move |u, v| at(u, v, dep);
    m.ring_with(indoor(0.16), DARK, &layer(-0.023), 0., 0., w + 0.044, h + 0.044, 0.015, 0.008, &layer(-0.003), 0.009, 3.);
    m.round(indoor(0.16), DARK, &layer(-0.003), 0., 0., w + 0.028, h + 0.028, 0.009, 3.);
    if i < 2 {
        let r = w * 0.5;
        let dial = |depth| move |u, v: f64| at(u, v / TILT.hypot(1.), depth);
        m.ring_with(STEEL, CAST, &dial(0.005), 0., 0., w, w, r, 0.007, &dial(0.), r - 0.007, 9.);
        m.round(indoor(0.68), rgb(0xe7e4d8), &dial(0.), 0., 0., w - 0.013, w - 0.013, r - 0.0065, 9.);
        for k in 0..41 {
            let a = (k as f64 / 40. - 0.5) * DIAL_SWEEP;
            let polar = |r| {
                let [u, v, _] = dial_point(x, a, 0., r);
                at(u, v, 0.001)
            };
            let thick = if k % 5 == 0 { 0.0013 } else { 0.00071 };
            let from = if k % 5 == 0 { 0.043 } else { 0.052 };
            m.rod(COATED, DARK, polar(from), polar(0.058), thick, 4., thick, false);
        }
    } else {
        desk::lcd(m, i, d, on);
    }
}

const CAB_SHOULDER: f64 = 3.28;
const WINDSHIELD_TOP: f64 = 3.63;
const LINING_TOP: f64 = 3.705;

/// 옆벽·뒤벽은 지붕 어깨에 맞춰 꺾는다. 유리 안팎의 창틀은 같은 열린 영역을 공유한다.
fn cab_lining(m: &CoachMesh, d: f64, trim: f64, near: bool) {
    let at = |x: f64, y, l: f64| [-d * x, y, d * l];
    let dim = indoor(0.37);
    let deep = indoor(0.24);
    let rubber = rgb(0x25292b);
    let frame = rgb(0x555e65);
    let front = |x, y| at(x, y, cab_nose(y) - 0.099);
    let glass = |x: f64, y| at(x, y, cab_nose(y) - 0.029 - 0.01 * x * x);

    for (a, b) in [(CAB_FLOOR, 2.38), (2.38, 2.65), (2.65, CAB_SHOULDER), (CAB_SHOULDER, WINDSHIELD_TOP), (WINDSHIELD_TOP, LINING_TOP)] {
        let back = |s: f64, y| at(s * (cab_half(y) - 0.052), y, 5.964);
        m.quad(dim, trim, back(-1., a), back(1., a), back(1., b), back(-1., b), None, None, None);
        for s in SIDES {
            let wall = |l, y| at(s * (cab_half(y) - 0.054), y, l);
            let corner = |y| wall(cab_edge(y) - 0.086, y);
            let window = near && a == 2.65;
            let start = if window { 7.78 } else { 5.96 };
            if window {
                m.sheet(dim, trim, &wall, 5.96, a, 7.11, b, None);
                m.ring_with(deep, rubber, &wall, 7.445, 2.965, 0.67, 0.63, 0.001, 0.042, &|l, y| at(s * 1.466, y, l), 0.056, 4.);
                m.housing(dim, frame, at(s * 1.401, 2.649, 7.445), [0.117, 0.053, 0.797], 0.019, 'y', 3.);
            }
            m.quad(dim, trim, wall(start, a), corner(a), corner(b), wall(start, b), None, None, None);
            // 외판과 똑같이 아래 앞쪽에서 위 옆쪽으로 대각선을 잇고 면의 방향만 바꾼다.
            m.quad(dim, trim, front(s * 1.18, a), front(s * 1.18, b), corner(b), corner(a), None, None, None);
        }
    }
    m.sheet(deep, frame, &front, -1.18, 2.39, 1.18, 2.78, None);
    m.sheet(dim, trim, &front, -1.18, WINDSHIELD_TOP, 1.18, LINING_TOP, None);
    m.sheet(dim, frame, &front, -0.036, 2.78, 0.036, 3.63, None);
    m.fill(dim, trim, &|x, l| at(x, 3.7025, l), &[[-1.236, 5.962], [1.236, 5.962], [1.236, 7.89], [1.18, 8.478], [-1.18, 8.478], [-1.236, 7.89]]);
    // 검은 창대와 앞창 기둥. 유리 아래에서 앞머리 속 기기가 보이지 않도록 닫는다.
    m.quad(deep, rubber, at(-1.18, 2.49, 8.729), at(1.18, 2.49, 8.729), front(1.18, 2.764), front(-1.18, 2.764), None, None, None);
    m.sheet(dim, frame, &|x, y| at(x, y, cab_nose(y) - 0.117), -0.058, 2.78, 0.058, 3.625, None);
    for (k, s) in SIDES.into_iter().enumerate() {
        let x = s * 0.607;
        m.ring_with(deep, rubber, &front, x, 3.205, 1.146, 0.85, 0.002, 0.041, &glass, 0.018, 3.);
        if near {
            m.rod(dim, DARK, front(s * 1.159, 2.781), front(s * 1.159, 3.576), 0.022, 8., 0.022, true);
        }
        // 8280호에서 보이는 양쪽 독립 차광막과 아래 고정바. 차양은 앞유리와 같은 경사다.
        let top = 3.552;
        let bottom = top - BLINDS[k];
        let cloth = |u, y| at(u, y, cab_nose(y) - 0.161);
        if near {
            m.rod(deep, DARK, cloth(x - 0.546, top), cloth(x + 0.546, top), 0.039, 12., 0.039, true);
        } else {
            m.box_(deep, DARK, cloth(x, top), [1.092, 0.078, 0.078]);
        }
        m.sheet(indoor(0.48), rgb(0xe2d3a2), &cloth, x - 0.528, bottom, x + 0.528, top, None);
        if near {
            m.housing(dim, rubber, cloth(x, bottom), [1.079, 0.022, 0.023], 0.006, 'x', 2.);
            m.rod(dim, DARK, front(s * 0.056, 2.793), front(s * 0.056, 3.592), 0.015, 8., 0.015, true);
        } else {
            m.box_(dim, rubber, cloth(x, bottom), [1.079, 0.022, 0.023]);
        }
    }
}

fn driver(shell: &Shell, d: f64) {
    let m = &shell.body;
    let at = |x: f64, y, l: f64| [-d * x, y, d * l];
    let dim = indoor(0.37);
    let trim = rgb(0x76828a);
    let panel = rgb(0x242b31);
    // 양 운전실의 운전사 쪽과 보조석 쪽을 진행 방향에 맞춘다.
    m.box_(dim, CAST, at(0., CAB.floor - 0.045, 7.321), [2.96, 0.09, 2.812]);
    cab_lining(m, d, trim, shell.near);
    m.box_(dim, DARK, at(0., 2.805, 5.987), [0.716, 1.752, 0.053]);
    m.box_(dim, GREY, at(0., 2.805, 6.021), [0.675, 1.709, 0.021]);
    m.box_(dim, PANE, at(0., 3.059, 6.038), [0.365, 0.553, 0.019]);
    m.box_(STEEL, CAST, at(0.245, 2.719, 6.054), [0.129, 0.035, 0.034]);
    m.box_(indoor(if d < 0. { 0.82 } else { 0.16 }), IVORY, at(0., 3.694, 6.769), [0.662, 0.028, 0.203]);
    m.box_(dim, trim, at(0., 3.689, 8.272), [2.354, 0.163, 0.178]);
    m.box_(dim, rgb(0xe5d8a8), at(0., 3.673, 8.178), [0.249, 0.087, 0.012]);
    if !shell.near {
        // 앞창에 비치는 두 등받이와 머리받침만 남긴다. 가동 의자는 기존 근경 마디에만 있다.
        let cloth = rgb(0x344761);
        let [x, y, z] = SEAT;
        m.box_(dim, cloth, at(x, y + 0.744, -z - 0.238), [0.501, 0.689, 0.129]);
        m.box_(dim, cloth, at(x, y + 1.128, -z - 0.269), [0.362, 0.177, 0.14]);
        m.box_(dim, cloth, at(0.83, 2.705, 7.182), [0.501, 0.689, 0.129]);
        m.box_(dim, cloth, at(0.83, 3.081, 7.155), [0.36, 0.177, 0.14]);
        return;
    }
    shell.text.sticker(COATED, label(0., 0., 256., 96.), &|x, y| at(x, y, 8.17), 0., 3.673, 0.217, 0.075);
    for s in SIDES {
        m.box_(dim, DARK, at(1.406 * s, 2.658, 6.496), [0.052, 1.376, 0.758]);
        m.box_(dim, trim, at(1.374 * s, 2.658, 6.496), [0.018, 1.314, 0.714]);
        m.box_(STEEL, CAST, at(1.342 * s, 2.655, 6.704), [0.061, 0.038, 0.181]);
        m.box_(dim, trim, at(1.415 * s, 3.286, 7.469), [0.078, 0.058, 0.867]);
        // 운전석 본체는 좌석 마디에 놓고 여기에는 고정 레일과 보조석만 둔다.
        if s < 0. {
            for a in SIDES {
                m.box_(STEEL, CAST, at(SEAT[0] + a * 0.141, 1.944, 7.372), [0.044, 0.032, 0.594]);
            }
            continue;
        }
        let x = 0.83;
        let cloth = rgb(0x344761);
        m.rod(IRON, CAST, at(x, CAB.floor, 7.42), at(x, 2.312, 7.42), 0.096, 12., 0.064, true);
        m.housing(dim, cloth, at(x, 2.359, 7.42), [0.518, 0.114, 0.505], 0.044, 'y', 3.);
        m.housing(dim, cloth, at(x, 2.705, 7.182), [0.501, 0.689, 0.129], 0.063, 'z', 3.);
        m.housing(dim, cloth, at(x, 3.081, 7.155), [0.36, 0.177, 0.14], 0.051, 'z', 3.);
        for a in SIDES {
            m.box_(dim, DARK, at(x + a * 0.276, 2.527, 7.369), [0.051, 0.066, 0.369]);
            m.box_(dim, CAST, at(x + a * 0.276, 2.446, 7.233), [0.037, 0.164, 0.046]);
        }
    }
    // 운전석 왼쪽 측창 앞의 위치 안내 단말과 보조제어기. 단말에는 화면 내용을 넣지 않는다.
    let device = |l: f64| move |u: f64, v: f64| at(-1.256 + 0.66 * u + 0.75 * l, 3.155 + v, 8.031 + 0.75 * u - 0.66 * l);
    m.rod(IRON, DARK, at(-1.448, 3.155, 7.948), device(-0.027)(0., 0.), 0.026, 9., 0.023, true);
    m.round(dim, DARK, &device(-0.031), 0., 0., 0.299, 0.187, 0.014, 3.);
    m.ring_with(dim, DARK, &device(-0.031), 0., 0., 0.299, 0.187, 0.014, 0.006, &device(0.), 0.009, 3.);
    m.round(dim, DARK, &device(0.), 0., 0., 0.287, 0.175, 0.009, 3.);
    m.sheet(dim, PANE, &device(0.002), -0.118, -0.064, 0.093, 0.064, None);
    for k in 0..5 {
        m.round(dim, CAST, &device(0.004), 0.115, -0.051 + 0.026 * k as f64, 0.021, 0.014, 0.003, 2.);
    }
    m.tube(RUBBERY, DARK, &[device(-0.018)(-0.059, -0.084), at(-1.348, 2.899, 7.931), at(-1.424, 2.839, 7.904)], 0.006, 6., false);
    m.housing(dim, DARK, at(-1.427, 2.801, 7.904), [0.044, 0.184, 0.159], 0.011, 'x', 2.);
    for y in [2.755, 2.842] {
        m.rod(dim, CAST, at(-1.41, y, 7.904), at(-1.392, y, 7.904), 0.03, 11., 0.029, true);
        m.rod(dim, DARK, at(-1.392, y, 7.904), at(-1.367, y, 7.904), 0.018, 10., 0.022, true);
    }
    m.housing(dim, panel, at(0., 2.439, 8.395), [2.71, 0.145, 0.78], 0.061, 'y', 5.);
    for x in [-1.169, 0.094, 1.138] {
        m.box_(dim, panel, at(x, 2.16, 8.401), [0.285, 0.459, 0.59]);
    }
    // 중앙 원형 계기는 정면, 양쪽 표시기는 운전자를 향해 꺾는다.
    let dash = |x, y| at(x, y, panel_depth(x, y));
    let hood = |x| {
        let l = hood_edge(x);
        let b = HOOD_BOTTOM;
        [at(x, b, l + 0.009), at(x, b + 0.009, l), at(x, b + 0.026, l), at(x, b + 0.036, l + 0.009), at(x, b + 0.036, 8.689), at(x, b, 8.689)]
    };
    for pair in PANEL_EDGES.windows(2) {
        m.sheet(dim, panel, &dash, pair[0], 2.51, pair[1], 2.803, None);
        m.loft(dim, DARK, &hood(pair[0]), &hood(pair[1]), true);
    }
    for x in [PANEL_EDGES[0], PANEL_EDGES[3]] {
        m.quad(dim, DARK, dash(x, 2.51), dash(x, 2.803), at(x, 2.803, 8.682), at(x, 2.51, 8.723), None, None, None);
        let side = hood(x);
        for k in 1..side.len() - 1 {
            m.tri(dim, DARK, side[0], side[k], side[k + 1]);
        }
    }
    m.sheet(dim, DARK, &|x, y| at(x, y, 8.723 - 0.14 * (y - 2.51)), PANEL_EDGES[0], 2.51, PANEL_EDGES[3], 2.803, None);
    for (i, screen) in CAB.screens.iter().enumerate() {
        instrument(m, screen, i, d, shell.lights.cab && d < 0.);
    }
    for y in PRESSURE_Y {
        let x = PRESSURE_X;
        let dial = |depth: f64| {
            move |u, v| {
                let [a, b, c] = dial_point(x, 0., u, v);
                at(x + a, y + b, panel_depth(x, y) - depth - c)
            }
        };
        m.ring_with(dim, DARK, &dial(0.), 0., 0., 0.11, 0.11, 0.055, 0.012, &dial(0.028), 0.043, 7.);
        m.round(dim, rgb(0x141b1e), &dial(0.028), 0., 0., 0.087, 0.087, 0.0435, 7.);
        for k in 0..21 {
            let a = (k as f64 / 20. - 0.5) * DIAL_SWEEP;
            let p = |r: f64| dial(0.030)(r * a.sin(), r * a.cos());
            m.rod(indoor(0.58), IVORY, p(if k % 5 == 0 { 0.029 } else { 0.034 }), p(0.039), 0.0009, 4., 0.0009, false);
        }
    }
    for (i, x) in HANDLES.into_iter().enumerate() {
        let width = [0.104, 0.102, 0.097, 0.081][i];
        m.housing(dim, CAST, at(x, 2.524, 8.121), [width, 0.026, 0.155], 0.011, 'y', 2.);
        m.box_(dim, DARK, at(x, 2.539, 8.121), [0.038, 0.004, 0.132]);
        for k in 0..7 {
            m.box_(dim, GREY, at(x - width * 0.342, 2.539, 8.064 + 0.019 * k as f64), [0.013, 0.003, 0.005]);
        }
    }
    for x in [0.014, 0.075] {
        m.rod(dim, DARK, at(x, 2.508, 8.118), at(x, 2.535, 8.118), 0.018, 8., 0.016, true);
    }
    // 중앙 계기 아래의 작은 스위치와 오른쪽 검은 조작판. 개별 기능·개수는 사진 근사.
    for i in 0..7 {
        let x = -0.799 + 0.059 * i as f64;
        for k in 0..2 {
            let y = 2.545 + 0.027 * k as f64;
            let l = panel_depth(x, y);
            m.rod(dim, DARK, at(x, y, l), at(x, y, l - 0.014), 0.011, 8., 0.009, true);
        }
        if i < 5 {
            m.housing(dim, DARK, at(x, 2.524, 8.16), [0.031, 0.028, 0.044], 0.005, 'y', 1.);
        }
    }
    for k in 0..3 {
        let x = 0.128 + 0.058 * k as f64;
        for j in 0..3 {
            let y = 2.607 + 0.055 * j as f64;
            let l = panel_depth(x, y);
            m.rod(dim, CAST, at(x, y, l), at(x, y, l - 0.018), 0.015, 8., 0.011, true);
            m.rod(dim, DARK, at(x, y, l - 0.018), at(x, y + 0.01, l - 0.033), 0.007, 8., 0.006, true);
        }
    }
    m.rod(dim, DARK, at(0.184, 2.5, 8.118), at(0.184, 2.557, 8.118), 0.037, 10., 0.035, true);

    for x in [-0.815, -0.53] {
        m.box_(dim, DARK, at(x, 1.971, 8.128), [0.159, 0.071, 0.213]);
    }
    desk::detail(shell, d);
}

// 지붕이 안으로 좁아지는 구간은 네 모서리가 한 평면에 놓이지 않는다.
// 창 윗변과 천장 끝에서 내장과 외판을 함께 나눠 삼각면 중간의 관통을 막는다.
fn cab(shell: &Shell, d: f64) {
    let m = &shell.body;
    let (nose, edge, half) = (cab_nose, cab_edge, cab_half);
    let face = |x, y| [x, y, d * nose(y)];
    let forward = d < 0.;
    let lit = (forward && shell.lights.front).then_some(FRONT);
    shell::panels(m, d);
    shell::caps(m, d);
    m.sheet(COATED, DARK, &face, -0.036, 2.78, 0.036, 3.63, None);
    m.box_(IRON, DARK, [0., 0.905, d * 9.392], [0.902, 0.527, 0.033]);
    m.box_(COATED, GREY, [0., 3.652, d * (nose(3.652) + 0.019)], [2.346, 0.052, 0.124]);
    m.box_(RUBBERY, DARK, [0., 3.615, d * (nose(3.615) + 0.016)], [2.345, 0.022, 0.058]);
    m.box_(STEEL, CAST, [0., 1.275, d * 9.438], [2.32, 0.061, 0.142]);
    m.box_(COATED, RED, [0., 2.55, d * (nose(2.55) + 0.03)], [0.327, 0.28, 0.130]);
    lamp(shell, [0., 2.555, d * (nose(2.55) + 0.092)], d, 0.115, lit, rgb(0xfff3dc));
    // 배장기의 경사진 판과 하단 볼트 자리
    m.quad(IRON, CAST, [-1.14, 0.45, d * 9.25], [1.14, 0.45, d * 9.25], [1.24, 0.108, d * 9.62], [-1.24, 0.108, d * 9.62], None, None, None);
    m.box_(IRON, GRIME, [0., 0.104, d * 9.602], [2.47, 0.039, 0.095]);
    m.box_(IRON, DARK, [0., 0.515, d * 8.22], [2.91, 0.13, 0.944]);
    let number = label(0., 0., 256., 96.);
    if shell.near {
        shell.text.sticker(COATED, number, &|x, y| [d * x, y, d * 9.388], 0., 1.642, 0.61, 0.224);
    }
    if shell.cab_interior {
        m.outdoors();
        driver(shell, d);
        m.indoors();
    }
    for s in SIDES {
        let sx = |x: f64| s * x;
        m.box_(IRON, DARK, [sx(0.976), 0.881, d * 9.392], [0.465, 0.524, 0.056]);
        m.box_(PAINT, rgb(0xac2025), [sx(0.878), 1.615, d * 9.405], [0.54, 0.299, 0.054]);
        lamp(
            shell,
            [sx(0.754), 1.615, d * 9.43],
            d,
            0.112,
            (forward && shell.lights.markers).then_some(FRONT),
            if forward { rgb(0xfff5e5) } else { GREY },
        );
        lamp(shell, [sx(1.002), 1.615, d * 9.43], d, 0.112, None, rgb(0x793738));
        shell::windshield(shell, s, d);
        let wall = |z, y| [sx(half(y)), y, d * z];
        let section = |a, b, c, l: f64, u: f64| {
            m.quad(PAINT, c, wall(l, a), wall(edge(a), a), wall(edge(b), b), wall(u, b), None, None, None);
        };
        section(1.32, 2.38, IVORY, 0., 0.);
        section(2.38, 2.65, RED, 8.017, 7.91);
        section(2.65, 3.28, RED, 7.91, 7.78);
        section(3.28, 3.86, RED, 6.92, 7.21);
        // 흰 옆판, 운전실의 작은 옆창, 파란 지붕 어깨
        m.quad(PAINT, IVORY, wall(0., 2.38), wall(8.017, 2.38), wall(7.91, 2.65), wall(0., 2.65), None, None, None);
        m.sheet(PAINT, IVORY, &wall, 0., 2.65, 7.11, 3.28, None);
        m.tri(PAINT, IVORY, wall(7.78, 2.65), wall(7.91, 2.65), wall(7.78, 3.28));
        m.quad(PAINT, BLUE, wall(0., 3.28), wall(6.92, 3.28), wall(7.21, 3.86), wall(0., 3.86), None, None, None);
        m.sheet(PAINT, BLUE, &wall, 0., 0.978, 6.88, 1.32, None);
        m.fill(PAINT, BLUE, &wall, &[[6.88, 0.978], [7.85, 0.45], [8.70, 0.45], [8.70, 1.32], [6.88, 1.32]]);
        m.ring_with(PAINT, IVORY, &wall, 7.445, 2.965, 0.67, 0.63, 0.001, 0.006, &wall, 0.082, 3.);
        m.ring_with(RUBBERY, DARK, &wall, 7.445, 2.965, 0.658, 0.618, 0.082, 0.035, &|z, y| [sx(1.472), y, d * z], 0.056, 3.);
        shell.pane().sheet(COATED, PANE, &|z, y| [sx(1.472), y, d * z], 7.14, 2.68, 7.75, 3.25, None);
        let side = side_at(sx(1.51));
        m.sheet(IRON, DARK, &side, d * 6.15, 1.079, d * 6.84, 3.26, None);
        m.sheet(PAINT, IVORY, &side_at(sx(1.517)), d * 6.172, 1.105, d * 6.818, 3.242, None);
        m.box_(IRON, DARK, [sx(1.528), 1.066, d * 6.492], [0.059, 0.153, 0.686]);
        // 기계실 흡기 그릴
        let slope = |z, y| [sx(half(y) + 0.013), y, d * z];
        m.sheet(IRON, DARK, &slope, 4.71, 3.33, 5.75, 3.818, None);
        if !shell.near {
            continue;
        }
        // 붉은 등함 가장자리의 얇은 밝은 테두리와 네 점 체결부.
        m.housing(STEEL, GREY, [sx(0.878), 1.615, d * 9.389], [0.579, 0.334, 0.042], 0.023, 'z', 2.);
        for a in SIDES {
            for b in SIDES {
                let p = |z| [sx(0.878 + a * 0.248), 1.615 + b * 0.129, d * z];
                m.rod(IRON, GREY, p(9.431), p(9.438), 0.008, 6., 0.008, true);
            }
        }
        for x in [0.242, 0.682, 1.038] {
            m.rod(STEEL, GREY, [sx(x), 1.275, d * 9.507], [sx(x), 1.275, d * 9.524], 0.024, 6., 0.024, true);
        }
        // 앞창 아래 양쪽 수평 손잡이는 닦개 축 아래쪽에 붙는다.
        let rail = |x, l| [sx(x), 2.591, d * (nose(2.591) + l)];
        m.tube(
            STEEL,
            CAST,
            &[rail(0.771, 0.), rail(0.771, 0.028), rail(0.791, 0.047), rail(1.046, 0.047), rail(1.066, 0.028), rail(1.066, 0.)],
            0.011,
            7.,
            false,
        );
        shell::grab(m, s, d);
        m.box_(IRON, GREY, [sx(0.407), 2.425, d * 9.383], [0.074, 0.127, 0.092]);
        for k in 0..8 {
            let y = 3.363 + k as f64 * 0.057;
            m.sheet(STEEL, CAST, &|z, y| [sx(half(y) + 0.023), y, d * z], 4.73, y, 5.73, y + 0.014, None);
        }
        for z in [6.088, 6.903] {
            m.tube(
                STEEL,
                GREY,
                &[[sx(1.51), 1.103, d * z], [sx(1.58), 1.159, d * z], [sx(1.58), 2.801, d * z], [sx(1.51), 2.845, d * z]],
                0.017,
                8.,
                false,
            );
        }
        // 승무원용 발판 사이로 대차가 보인다. 측판 안쪽으로는 차축함을 비운다.
        for a in SIDES {
            m.box_(STEEL, GRIME, [sx(1.434), 0.714, d * (6.49 + a * 0.246)], [0.192, 0.686, 0.018]);
        }
        for y in [0.39, 0.715, 1.029] {
            m.box_(STEEL, CAST, [sx(1.434), y, d * 6.49], [0.195, 0.037, 0.48]);
            for x in [1.384, 1.43, 1.476, 1.522] {
                m.box_(STEEL, GREY, [sx(x), y + 0.021, d * 6.49], [0.008, 0.006, 0.459]);
            }
        }
        let hatch = |x| [sx(x), 1.097, d * 7.367];
        m.rod(IRON, DARK, hatch(1.495), hatch(1.513), 0.123, 20., 0.123, true);
        m.rod(PAINT, BLUE, hatch(1.513), hatch(1.52), 0.108, 20., 0.108, true);
        m.box_(IRON, GREY, hatch(1.524), [0.012, 0.018, 0.087]);
        m.box_(STEEL, GREY, [sx(1.547), 2.088, d * 6.71], [0.056, 0.04, 0.133]);
        m.box_(PAINT, RED, [sx(1.509), 3.314, d * 7.392], [0.064, 0.032, 1.022]);
        m.box_(STEEL, GRIME, [sx(1.534), 1.313, d * 6.495], [0.044, 0.125, 0.645]);
        for z in [0.675, 2.89, 5.56] {
            m.box_(IRON, rgb(0xc7c8c1), [sx(1.502), 2.276, d * z], [0.004, 1.942, 0.006]);
            m.box_(IRON, DARK, [sx(1.506), 1.207, d * z], [0.013, 0.123, 0.08]);
        }
    }
    coupling(shell, d, 9.79, true);
}

fn locomotive(near: bool, lights: Lights) -> Shapes {
    let shell = Shell { lights, cab_interior: true, ..Shell::new(near) };
    locomotive_shell(&shell);
    shell.body.outdoors();
    shell.pack()
}

fn locomotive_shell(shell: &Shell) {
    let (near, lights) = (shell.near, shell.lights);
    if !lights.cab {
        shell.body.surface.set(Some(unlit));
    }
    let m = &shell.body;
    let half = cab_edge(3.86);
    m.box_(IRON, CAST, [0., 1.221, 0.], [2.95, 0.14, 15.15]);
    m.sheet(IRON, GREY, &top_at(3.86), -1.21, -half, 1.21, half, None);
    // 하단 파란 치마판을 양끝의 배장기까지 잇는다.
    for d in SIDES {
        cab(shell, d);
        for x in SIDES {
            m.box_(IRON, DARK, [x * 1.391, 1.035, d * 3.39], [0.206, 0.104, 6.83]);
            m.box_(COATED, GREY, [x * 0.935, 3.897, d * 4.71], [0.18, 0.074, 4.08]);
            for a in SIDES {
                let u = x * (0.45 + a * 0.067);
                let pipe = |z| [u, 3.954, d * z];
                if near {
                    // 운전실 지붕의 기적 두 쌍. 관의 앞쪽만 벌어지며 안쪽은 어둡다.
                    let r = if x == d { 0.063 } else { 0.046 };
                    m.rod(IRON, CAST, pipe(7.48), pipe(7.841), 0.034, 10., 0.032, true);
                    m.rod(IRON, CAST, pipe(7.841), pipe(7.993), 0.032, 14., r, true);
                    m.rod(STEEL, GREY, pipe(7.993), pipe(8.008), r, 14., r, true);
                    m.rod(IRON, DARK, pipe(8.008), pipe(8.010), r - 0.007, 14., r - 0.007, true);
                } else {
                    m.rod(IRON, DARK, pipe(7.48), pipe(7.969), 0.031, 10., 0.059, true);
                }
            }
            m.box_(IRON, CAST, [x * 0.45, 3.892, d * 7.646], [0.232, 0.065, 0.076]);
        }
    }
    equipment(shell, 2.31);
    // 프리셋의 글자 마크. 없으면 도장만 남는다. 먼 모형도 이 외판을 쓴다.
    for s in SIDES {
        paint(m, lettering(), Slot::Word, &|u, y| [s * 1.512, y, -s * u], 0., 2.35, 3.2, 0.74);
    }
    if near {
        for s in SIDES {
            let side = |u, y| [s * 1.509, y, -s * u];
            shell.text.sticker(COATED, label(0., 0., 256., 96.), &side, 0., 1.925, 0.371, 0.139);
        }
    }
    for (z, w) in [(-2.31, 1.05), (0., 2.81), (2.31, 1.05)] {
        m.box_(IRON, CAST, [0., 3.935, z], [1.36, 0.152, w]);
        if near {
            for k in 0..11 {
                let a = (k as f64 - 5.) * w * 0.085 + z;
                m.box_(STEEL, GREY, [0., 4.018, a], [1.28, 0.018, 0.031]);
            }
        }
    }
    // 앞쪽 집전기는 접고 뒤쪽만 전차선에 닿게 한다.
    if near {
        // 하부 암의 원점에 고정축을 놓아 지지틀과 평행 링크를 함께 받친다.
        let axle = |x| [x, PIVOT[1], PIVOT[2]];
        m.rod(IRON, CAST, [-0.42, 4.077, PIVOT[2]], [0.42, 4.077, PIVOT[2]], 0.033, 9., 0.033, true);
        m.rod(STEEL, GREY, axle(-0.183), axle(0.183), 0.044, 10., 0.044, true);
        for s in SIDES {
            m.rod(IRON, DARK, axle(s * 0.137), axle(s * 0.169), 0.063, 10., 0.063, true);
            m.rod(STEEL, CAST, [s * 0.42, 4.077, 4.485], [s * 0.42, 4.077, 5.996], 0.029, 8., 0.029, true);
            m.rod(IRON, CAST, [-0.42, 4.082, 5.24 + s * 0.558], [0.42, 4.082, 5.24 + s * 0.558], 0.025, 8., 0.025, true);
            for z in [4.62, 5.86] {
                m.rod(IRON, CAST, [s * 0.42, 3.86, z], [s * 0.42, 4.077, z], 0.044, 8., 0.044, true);
                for k in 0..4 {
                    let h = 3.885 + 0.046 * k as f64;
                    m.rod(COATED, rgb(0x713622), [s * 0.42, h, z], [s * 0.42, h + 0.026, z], 0.084, 10., 0.047, true);
                }
            }
        }
    }
    shell::pantograph_supports(m, near);
    m.box_(IRON, CAST, [0., 4.042, -5.24], [1.09, 0.088, 1.71]);
    for s in SIDES {
        m.rod(IRON, DARK, [s * 0.22, 4.05, -5.88], [s * 0.04, 4.186, -4.12], 0.033, 8., 0.04, true);
        m.rod(STEEL, DARK, [s * 0.04, 4.186, -4.12], [s * 0.23, 4.285, -5.56], 0.025, 8., 0.022, true);
        m.box_(STEEL, DARK, [0., 4.31, -5.56 + s * 0.14], [1.46, 0.031, 0.055]);
        m.box_(STEEL, GREY, [s * 0.22, 4.29, -5.56], [0.053, 0.033, 0.36]);
        if near {
            for a in SIDES {
                let tip = |x, y| [a * x, y, -5.56 + s * 0.14];
                m.tube(STEEL, GREY, &[tip(0.706, 4.31), tip(0.778, 4.287), tip(0.836, 4.215), tip(0.891, 4.118)], 0.016, 7., false);
            }
        }
    }
    if near {
        for (i, z) in [-5.86, -4.62, -3.41, -1.74, 1.42, 3.45].into_iter().enumerate() {
            let base = if i < 2 { 3.86 } else { 3.94 };
            for s in SIDES {
                let x = s * 0.46;
                let h = if i < 2 { 4.02 } else { 4.291 };
                m.rod(IRON, CAST, [x, 3.86, z], [x, h, z], 0.057, 8., 0.057, true);
                for k in 0..6 {
                    let y = base + (h - base) * k as f64 / 6.;
                    m.rod(COATED, rgb(0x733c29), [x, y, z], [x, y + 0.023, z], 0.096, 10., 0.063, true);
                }
            }
        }
        for s in SIDES {
            m.tube(
                STEEL,
                GRIME,
                &[[s * 0.46, 4.133, -4.62], [s * 0.46, 4.305, -3.41], [s * 0.46, 4.305, 3.45], [s * 0.42, 4.1, 4.61]],
                0.016,
                7.,
                false,
            );
            m.rod(IRON, DARK, [s * 0.69, 3.86, s * 7.13], [s * 0.69, 4.449, s * 7.13], 0.021, 8., 0.01, true);
        }
    }
}

/// 차체와 지붕의 둥근 접합부. 윗면은 중앙으로 갈수록 완만해진다.
fn crown(m: &CoachMesh, end: f64, x: f64) {
    let arc = [[x, 3.24], [x - 0.013, 3.361], [x - 0.052, 3.461], [x - 0.13, 3.537], [x - 0.268, 3.598], [0.78, 3.668], [0., 3.693]];
    for s in SIDES {
        let row = |z| arc.map(|[u, y]| [u * s, y, z]);
        if end == END {
            // H9의 문 위 청색 도장이 빗물받이까지 올라가고 중앙은 밝은 띠로 남는다.
            let skirt = |z| [row(z)[0], row(z)[1]];
            m.loft(PAINT, IVORY, &skirt(-10.51), &skirt(10.51), false);
            for d in SIDES {
                m.loft(PAINT, BLUE, &skirt(d * 10.51), &skirt(d * end), false);
            }
            m.loft(COATED, rgb(0xcacac6), &row(-end)[1..], &row(end)[1..], false);
        } else {
            m.loft(COATED, rgb(0xcacac6), &row(-end), &row(end), false);
        }
        for d in SIDES {
            let mut cap = vec![[0., 3.24]];
            cap.extend(arc.map(|[u, y]| [u * s, y]));
            m.fill(COATED, IVORY, &flat_at(d * end), &cap);
        }
        m.box_(STEEL, GREY, [s * (x - 0.007), 3.35, 0.], [0.028, 0.052, 2. * end]);
    }
}

fn cooler(shell: &Shell, z: f64, length: f64) {
    let m = &shell.body;
    let row = |w: f64, h: f64, l: f64| [[-w, h, z - l], [w, h, z - l], [w, h, z + l], [-w, h, z + l]];
    let base = row(0.91, 3.637, length / 2.);
    let rim = row(0.866, 3.741, length / 2. - 0.035);
    let top = row(0.768, 4.138, length / 2. - 0.376);
    m.loft(IRON, CAST, &base, &rim, true);
    m.loft(COATED, rgb(0xd2d1cc), &rim, &top, true);
    m.sheet(COATED, rgb(0xbdbcba), &top_at(4.138), -0.768, top[0][2], 0.768, top[2][2], None);
    for s in SIDES {
        let side = |p, y| [s * (0.872 - (y - 3.741) * 0.247), y, p];
        for d in SIDES {
            let p = z + d * length * 0.258;
            m.sheet(IRON, DARK, &side, p - 0.23, 3.832, p + 0.23, 4.062, None);
            if !shell.near {
                continue;
            }
            for k in 0..4 {
                let y = 3.873 + k as f64 * 0.05;
                m.sheet(IRON, CAST, &|p, y| [s * (0.877 - (y - 3.741) * 0.247), y, p], p - 0.23, y, p + 0.23, y + 0.016, None);
            }
        }
        if !shell.near {
            continue;
        }
        let p = z + s * length * 0.18;
        m.rod(IRON, DARK, [0., 4.139, p], [0., 4.151, p], 0.477, 24., 0.477, true);
        m.rod(STEEL, GREY, [0., 4.151, p], [0., 4.164, p], 0.106, 12., 0.106, true);
        for k in 0..13 {
            let x = (k as f64 - 6.) * 0.072;
            let span = (0.227 - x * x).sqrt();
            m.box_(IRON, GREY, [x, 4.169, p], [0.017, 0.011, 2. * span]);
        }
        m.box_(IRON, CAST, [0., 4.145, z + s * 0.013], [1.53, 0.017, 0.016]);
    }
}

/// 테와 유리를 바깥부터 차례로 이어 붙인다. 판을 겹치면 4~5 mm 차이가 깊이 버퍼의 눈금보다 작아 60 m부터 뒤판이 비쳐 나온다.
/// 둘레는 모두 같은 수의 점이고, 마지막 것은 속까지 채운다. 층마다 정점을 나눠 써 겹친 판보다 메모리가 적다.
fn inlay<const N: usize>(m: &CoachMesh, layers: [(Finish, f64, Vec<V>); N]) {
    use crate::train::geometry::linear;
    use crate::train::intercity::{cross, minus, normalize};
    for (k, (finish, color, outer)) in layers.iter().enumerate() {
        let n = outer.len();
        let mut points: Vec<V> = Vec::with_capacity(2 * n);
        // 네모의 모서리처럼 겹친 점은 하나만 둔다.
        let mut place = |p: V| {
            points.iter().position(|q| *q == p).unwrap_or_else(|| {
                points.push(p);
                points.len() - 1
            }) as u32
        };
        let a: Vec<u32> = outer.iter().map(|p| place(*p)).collect();
        let mut faces = Vec::with_capacity(6 * n);
        if let Some((_, _, inner)) = layers.get(k + 1) {
            assert_eq!(inner.len(), n);
            let b: Vec<u32> = inner.iter().map(|p| place(*p)).collect();
            for i in 0..n {
                let j = (i + 1) % n;
                if a[i] != a[j] {
                    faces.extend([a[i], a[j], b[j]]);
                }
                faces.extend([a[i], b[j], b[i]]);
            }
        } else {
            for i in 1..n - 1 {
                faces.extend([a[0], a[i], a[i + 1]]);
            }
        }
        let normal = normalize(cross(minus(outer[n / 3], outer[0]), minus(outer[2 * n / 3], outer[0])));
        let light = linear(*color);
        m.moulded(*finish, points.into_iter().map(|p| [p, normal, light]), &faces);
    }
}

/// 유리 자리에는 판을 대지 않고 외판과 내장 사이를 고무 테두리로 잇는다.
fn side_window(shell: &Shell, s: f64, z: f64, y: f64, w: f64, h: f64, matte: bool) {
    let m = &shell.body;
    let face = side_at(1.60 * s);
    let r = if matte { 0.079 } else { 0.056 };
    if shell.near {
        let seat = side_at(1.548 * s);
        // 사각 외판에서 둥근 고무틀까지 도색을 이어 네 모서리에 검은 직각이 남지 않는다.
        let rim = side_at(1.609 * s);
        m.ring_with(PAINT, RED, &face, z, y, w, h, 0.002, 0.006, &face, r + 0.022, 4.);
        m.ring_with(STEEL, CAST, &face, z, y, w - 0.012, h - 0.012, r + 0.022, 0.009, &rim, r + 0.016, 4.);
        m.ring_with(RUBBERY, DARK, &rim, z, y, w - 0.03, h - 0.03, r + 0.016, 0.021, &seat, r, 4.);
        m.ring_with(indoor(0.35), GREY, &seat, z, y, w - 0.072, h - 0.072, r, 0.015, &side_at(s * 1.487), r - 0.016, 4.);
        if matte {
            m.round(COATED, GREY, &seat, z, y, w - 0.067, h - 0.067, r, 4.);
        } else {
            shell.window.round(COATED, PANE, &seat, z, y, w - 0.067, h - 0.067, r, 4.);
        }
    } else {
        let edge = |x: f64, less: f64, r: f64| -> Vec<V> {
            crate::train::geometry::rounded(z, y, w - less, h - less, r, 2.).into_iter().map(|[z, y]| [s * x, y, z]).collect()
        };
        let (glass, tone) = if matte { (COATED, GREY) } else { (parts::far_pane(0.65, 0.02, 1., 30.), rgb(0x556063)) };
        inlay(m, [(PAINT, RED, edge(1.60, 0., 0.)), (RUBBERY, DARK, edge(1.60, 0.012, r + 0.022)), (glass, tone, edge(1.609, 0.087, r))]);
    }
}

// 객차 흰 옆판과 승강문이 만나는 지점부터 문턱까지 한 단면을 공유한다.
fn coach_half(y: f64) -> f64 {
    1.6 - 0.046 * (1.89 - y).max(0.) - 0.055 * (1.014 - y).max(0.)
}

fn coach_side(shell: &Shell, s: f64) {
    let m = &shell.body;
    let side = side_at(s * 1.60);
    let stripe = |c, z0, z1, y0, y1| m.sheet(PAINT, c, &side, z0, y0, z1, y1, None);
    let outer = |z, y| [s * coach_half(y), y, z];
    m.sheet(PAINT, IVORY, &outer, -10.51, 1.014, 10.51, 1.89, None);
    stripe(RED, -10.51, 10.51, 1.89, 1.995);
    stripe(RED, -10.51, 10.51, 2.765, 3.04);
    stripe(BLUE, -END, END, 3.04, 3.24);
    let mut edge = -10.51;
    if s < 0. {
        let (a, b) = (-10.145, -9.445);
        stripe(RED, edge, a, 1.995, 2.765);
        stripe(RED, a, b, 1.995, 2.49);
        stripe(RED, a, b, 2.711, 2.765);
        side_window(shell, s, (a + b) / 2., 2.6005, b - a, 0.221, true);
        edge = b;
    }
    for i in 0..9 {
        let z = FIRST + i as f64 * PITCH;
        stripe(RED, edge, z - 0.83, 1.995, 2.765);
        side_window(shell, s, z, 2.38, 1.66, 0.77, false);
        edge = z + 0.83;
    }
    stripe(RED, edge, 10.51, 1.995, 2.765);
    for e in SIDES {
        let z = DOOR * e;
        stripe(BLUE, e * 10.51, e * 10.546, 1.89, 3.04);
        stripe(BLUE, e * 11.394, e * END, 1.89, 3.04);
        for (a, b) in [(0.51, 1.014), (1.014, 1.89), (1.89, 3.04)] {
            if b <= 1.89 {
                m.sheet(PAINT, IVORY, &outer, e * 10.51, a, e * 10.546, b, None);
                m.sheet(PAINT, IVORY, &outer, e * 11.394, a, e * END, b, None);
            }
            for q in SIDES {
                let jamb = |y| outer(z + q * 0.424, y);
                let reveal = |y| [s * 1.477, y, z + q * 0.399];
                m.quad(RUBBERY, DARK, jamb(a), jamb(b), reveal(b), reveal(a), None, None, None);
            }
        }
        for y in [0.51, 3.04] {
            let inside = y + if y < 1. { 0.025 } else { -0.025 };
            m.quad(
                RUBBERY,
                DARK,
                outer(z - 0.424, y),
                outer(z + 0.424, y),
                [s * 1.477, inside, z + 0.399],
                [s * 1.477, inside, z - 0.399],
                None,
                None,
                None,
            );
        }
        m.box_(IRON, DARK, [s * 1.552, 0.467, z], [0.204, 0.062, 0.848]);
        m.box_(STEEL, GREY, [s * 1.607, 0.499, z], [0.094, 0.012, 0.792]);
        shell::door_light(m, shell.near, s, z);
        if shell.near {
            m.box_(STEEL, GREY, [s * 1.613, 3.058, z], [0.044, 0.041, 0.934]);
            m.tube(
                STEEL,
                GREY,
                &[
                    [s * (coach_half(1.332) - 0.004), 1.332, e * 11.445],
                    [s * 1.655, 1.37, e * 11.445],
                    [s * 1.655, 2.51, e * 11.445],
                    [s * 1.596, 2.55, e * 11.445],
                ],
                0.013,
                8.,
                false,
            );
        }
    }
    if !shell.near {
        return;
    }
    shell::coach_trim(m, s);
    // 음각 환기 격자, 행선표 꽂이. 운행 구간을 임의로 특정하지 않는다.
    m.box_(STEEL, CAST, [s * 1.604, 1.714, 1.34], [0.022, 0.215, 0.716]);
    m.box_(COATED, IVORY, [s * 1.617, 1.714, 1.34], [0.009, 0.187, 0.68]);
    m.box_(PAINT, RED, [s * 1.624, 1.714, 1.34 + s * 0.253], [0.008, 0.187, 0.167]);
    shell.text.sticker(COATED, label(256., 0., 256., 96.), &|u, y| [s * 1.627, y, 1.34 - s * (u + 0.081)], 0., 1.714, 0.462, 0.178);
    m.box_(STEEL, CAST, [s * 1.59, 1.439, 1.221], [0.029, 0.19, 0.417]);
    for i in 0..4 {
        m.box_(STEEL, GREY, [s * 1.607, 1.389 + i as f64 * 0.035, 1.221], [0.014, 0.018, 0.366]);
    }
}

fn door(shell: &Shell, s: f64, end: f64) {
    let m = &shell.body;
    let z = DOOR * end;
    let face = |l: f64, y: f64| [s * (coach_half(y) + 0.009), y, l];
    let seam = |f, c, a, b, y0, y1| m.sheet(f, c, &face, z + a, y0, z + b, y1, None);
    seam(STEEL, rgb(0x9ea19f), -0.41, 0.41, 0.517, 1.014);
    seam(STEEL, rgb(0xbfc1c0), -0.41, 0.41, 1.014, 1.89);
    seam(PAINT, BLUE, -0.41, 0.41, 1.89, 1.968);
    seam(PAINT, BLUE, -0.41, 0.41, 2.713, 3.03);
    for k in SIDES {
        seam(PAINT, BLUE, k * 0.41, k * 0.238, 1.968, 2.713);
        for (a, b) in [(0.517, 1.014), (1.014, 1.89), (1.89, 3.03)] {
            let lip = |u, y| [s * (coach_half(y) + 0.012), y, z + k * u];
            m.sheet(RUBBERY, DARK, &lip, 0.401, a, 0.412, b, None);
        }
    }
    m.ring_with(PAINT, BLUE, &face, z, 2.3405, 0.476, 0.745, 0.003, 0.006, &face, 0.105, 4.);
    m.ring_with(RUBBERY, DARK, &face, z, 2.3405, 0.464, 0.733, 0.105, 0.032, &side_at(s * 1.569), 0.074, 4.);
    shell.pane().round(if shell.near { COATED } else { DOOR_PANE }, PANE, &side_at(s * 1.569), z, 2.3405, 0.412, 0.68, 0.076, 3.);
    if !shell.near {
        return;
    }
    let h = z + end * 0.255;
    m.box_(IRON, CAST, [s * 1.598, 1.564, h], [0.018, 0.233, 0.166]);
    m.box_(STEEL, GREY, [s * 1.612, 1.564, h], [0.015, 0.208, 0.14]);
    m.box_(STEEL, DARK, [s * 1.621, 1.564, h - end * 0.041], [0.005, 0.144, 0.024]);
    let plate = |l, y| [s * (coach_half(y) + 0.014), y, l];
    m.round(STEEL, GREY, &plate, z, 1.605, 0.172, 0.172, 0.009, 2.);
    m.round(COATED, IVORY, &|l, y| [s * (coach_half(y) + 0.016), y, l], z, 1.605, 0.149, 0.149, 0.005, 2.);
    m.sheet(COATED, IVORY, &plate, z - 0.143, 1.702, z + 0.143, 1.856, None);
    let seats = label(if end < 0. { 0. } else { 256. }, 176., 256., 80.);
    shell.text.sticker(COATED, seats, &|u, y| [s * (coach_half(y) + 0.018), y, z - s * u], 0., 1.779, 0.272, 0.146);
}
fn leaf(near: bool, s: f64, end: f64) -> Shapes {
    let shell = Shell::new(near);
    door(&shell, s, end);
    shell.pack()
}

/// 끝벽만 바꿔 객차 여섯 칸이 객실 메시를 공유한다.
fn gangway(shell: &Shell, d: f64, end: f64, width: f64, exposed: bool) {
    end_panel(shell, d, end, width, exposed, shell.near);
}

fn end_panel(shell: &Shell, d: f64, end: f64, width: f64, exposed: bool, detailed_tail: bool) {
    let m = &shell.body;
    let face = |p: f64| flat_at(d * (end + p));
    let wall = face(0.);
    m.sheet(COATED, IVORY, &wall, -width, 3.071, width, 3.24, None);
    let half = |y| if end == END { coach_half(y) } else { width };
    m.quad(COATED, IVORY, wall(-half(1.04), 1.04), wall(half(1.04), 1.04), wall(half(1.181), 1.181), wall(-half(1.181), 1.181), None, None, None);
    for s in SIDES {
        for (a, b) in [(1.181, 1.89), (1.89, 3.071)] {
            m.quad(COATED, IVORY, wall(s * 0.48, a), wall(s * half(a), a), wall(s * half(b), b), wall(s * 0.48, b), None, None, None);
        }
        let bottom = if end == END { half(0.51) } else { width - 0.116 };
        m.fill(
            COATED,
            IVORY,
            &wall,
            &[[s * (width - 0.27), 1.04], [s * half(1.04), 1.04], [s * half(1.014), 1.014], [s * bottom, 0.51], [s * (width - 0.227), 0.51]],
        );
        if shell.near && !exposed && end == END {
            // 이웃 승강문 사이의 끝벽에서 보이는 작은 점검 덮개와 테두리.
            for y in [1.306, 1.551] {
                m.round(STEEL, CAST, &face(0.006), s * 1.316, y, 0.184, 0.168, 0.014, 2.);
                m.round(COATED, IVORY, &face(0.012), s * 1.316, y, 0.164, 0.15, 0.009, 2.);
            }
        }
        if exposed {
            lamp_mesh(m, detailed_tail, [s * (width - 0.132), 3.137, d * end], d, 0.047, shell.lights.tail.then_some(TAIL), rgb(0xef331c));
            if shell.near {
                for y in [0.87, 1.135, 1.282] {
                    m.box_(STEEL, CAST, [s * (width - 0.181), y, d * (end + 0.006)], [0.073, 0.059, 0.013]);
                }
            }
        }
    }
    if exposed {
        m.ring_with(RUBBERY, DARK, &face(0.06), 0., 2.135, 1.098, 2.04, 0.17, 0.121, &face(-0.059), 0.112, 4.);
        m.ring(STEEL, GREY, &face(0.069), 0., 2.135, 1.115, 2.062, 0.197, 0.039);
        shell::tail(shell, d, end, detailed_tail);
        m.box_(STEEL, CAST, [0., 1.233, d * (end - 0.019)], [0.694, 0.067, 0.093]);
        if shell.near {
            for s in SIDES {
                for k in 0..7 {
                    m.box_(STEEL, CAST, [s * 0.49, 1.36 + 0.254 * k as f64, d * (end + 0.071)], [0.071, 0.054, 0.031]);
                }
            }
        }
    } else {
        let n = if shell.near { 5 } else { 1 };
        for k in 0..n {
            let u = 0.233 * k as f64 / n as f64;
            let peak = face(u + 0.089 / n as f64);
            for v in [u, u + 0.233 / n as f64] {
                m.ring_with(RUBBERY, if u == v { CAST } else { DARK }, &peak, 0., 2.123, 1.284, 2.226, 0.146, 0.068, &face(v), 0.117, 2.);
            }
        }
        if shell.near && end == END {
            shell::passage(m, d);
        } else {
            m.sheet(RUBBERY, DARK, &face(-0.021), -0.502, 1.147, 0.502, 3.09, None);
        }
    }
    coupling(shell, d, end + 0.235, false);
}

fn end_wall(near: bool, tail: bool, lights: Lights) -> Shapes {
    let shell = Shell { lights, ..Shell::new(near) };
    // 후미등 지름은 55 mm 남짓이다. 전환 전후에 렌즈와 두 겹의 테가 차지하는 면을 일치시킨다.
    // 예비 원경과 별도 발전차는 기존 gangway를 쓴다.
    end_panel(&shell, 1., END, 1.6, tail, true);
    shell.body.outdoors();
    shell.pack()
}

// 끝벽의 아래쪽은 계단에 맞춰 잘려 있어서 승강대 양 옆판이 바깥에서도 보인다.
fn step_guard(m: &CoachMesh, s: f64, z: f64) {
    let x = s * 1.13;
    let outer = (z - z.signum() * DOOR).signum();
    let steel_top = 1.064;
    let top = 3.082;
    let lining = indoor(0.38);
    let paint = rgb(0xbabec3);
    if z.abs() > DOOR {
        // 객차 끝벽 쪽은 45.5 mm 뒤에 밝은 판을 한 번 더 그리면 멀리서 흰 점으로 비친다.
        // 보이는 다섯 면은 box_와 같은 정점·순서로 두고 끝벽이 덮는 뒷면만 생략한다.
        let ring = |p| [[x - 0.366, steel_top, p], [x + 0.366, steel_top, p], [x + 0.366, top, p], [x - 0.366, top, p]];
        let [a, b, c, d] = ring(z - 0.0295);
        let [e, f, g, h] = ring(z + 0.0295);
        let front = if z > 0. { [a, d, c, b] } else { [e, f, g, h] };
        for [p, q, r, t] in [front, [a, e, h, d], [b, c, g, f], [a, b, f, e], [d, h, g, c]] {
            m.quad(lining, paint, p, q, r, t, None, None, None);
        }
    } else {
        m.box_(lining, paint, [x, (steel_top + top) * 0.5, z], [0.732, top - steel_top, 0.059]);
    }
    // 발판 하부틀 안에는 계단을 향한 내장만 있다. 밝은 뒷면까지 만들면 먼 곳에서
    // 바깥 철판과 깊이가 섞인다. 안에서 보이는 면과 문에서의 거리는 그대로 둔다.
    let face = flat_at(z - outer * 0.0295);
    m.sheet(lining, paint, &face, x + outer * 0.366, 0.542, x - outer * 0.366, steel_top, None);
}

fn vestibule(m: &CoachMesh, d: f64) {
    // 옆문 안쪽 3단 발판. 문 마디를 움직이면 실제로 드러나는 공간이다.
    m.box_(indoor(0.41), rgb(0x889693), [0., 1.148, d * 10.996], [1.525, 0.094, 1.012]);
    for s in SIDES {
        for k in 0..3 {
            let h = 0.548 + k as f64 * 0.216;
            let x = s * (STEP_EDGES[k] + STEP_EDGES[k + 1]) * 0.5;
            m.box_(indoor(0.44), rgb(0x77858b), [x, h + 0.109, d * DOOR], [STEP_EDGES[k] - STEP_EDGES[k + 1], 0.214, 0.79]);
            m.box_(STEEL, rgb(0xd6c794), [s * (STEP_EDGES[k] - 0.023), h + 0.216, d * DOOR], [0.045, 0.021, 0.788]);
        }
        for z in [DOOR - 0.47, DOOR + 0.47] {
            step_guard(m, s, z * d);
            m.tube(
                STEEL,
                GREY,
                &[
                    [s * 1.42, 1.472, z * d],
                    [s * 1.42, 1.472, (z + (DOOR - z) * 0.143) * d],
                    [s * 0.823, 1.966, (z + (DOOR - z) * 0.143) * d],
                    [s * 0.823, 1.966, z * d],
                ],
                0.023,
                7.,
                false,
            );
        }
    }
    m.box_(indoor(1.8), IVORY, [0., 3.085, d * DOOR], [0.921, 0.052, 0.22]);
}

// 일반실의 등판과 그물 수납망은 좌석을 뒤에서 볼 때 드러난다.
// 72석 기준 피치와 착석 원점은 고정한다. 굴곡, 손잡이, 무늬와 망 간격은 사진 근사.
fn coach_seat(m: &CoachMesh, [x, y, z]: V) {
    let blue = rgb(0x263669);
    let fabric = Decor::Mugunghwa.material(Skin::Cloth, indoor(0.44));
    let plastic = indoor(0.42);
    let grey = rgb(0xbabbb7);
    let lean = |h: f64| z + 0.17 + (h - 0.4) * 0.27;
    let point = |u: f64, h, offset: f64| [x + u, y + h, lean(h) + offset];
    parts::seat_cushion(m, [x, y, z], -1., blue, 0.531);
    m.box_(indoor(0.32), rgb(0x73787a), [x, y + 0.17, z], [0.097, 0.34, 0.32]);
    m.box_(plastic, grey, [x, y + 0.327, z + 0.033], [0.542, 0.043, 0.325]);

    // 앞쪽의 양 옆구리가 가운데보다 조금 더 앞으로 솟는다.
    let outline = |w: f64| {
        [[-w, 0.049], [w, 0.049], [w, -0.046], [w - 0.026, -0.093], [w - 0.077, -0.073], [-w + 0.077, -0.073], [-w + 0.026, -0.093], [-w, -0.046]]
    };
    let mut last = outline(0.235).map(|[u, l]| point(u, 0.34, l));
    // 양 끝 단면은 비볼록이므로 같은 폭의 앞/뒤 꼭짓점을 짝지어 닫는다.
    let cap = |row: [V; 8], top: bool| {
        for [a, b, c, d] in [[0, 1, 4, 5], [1, 2, 3, 4], [5, 6, 7, 0]] {
            let [i, j, k, l] = if top { [a, b, c, d] } else { [d, c, b, a] };
            m.quad(fabric, blue, row[i], row[j], row[k], row[l], None, None, None);
        }
    };
    cap(last, false);
    for (h, w) in [(0.7, 0.248), (1.088, 0.248), (1.15, 0.237), (1.179, 0.209)] {
        let next = outline(w).map(|[u, l]| point(u, h, l));
        m.loft(fabric, blue, &last, &next, true);
        last = next;
    }
    cap(last, true);

    // 앞면에만 흰 덮개가 걸려 있다. 직물 무늬는 짧은 가로·세로 실로 단순화한다.
    let towel = Decor::Mugunghwa.material(Skin::Cloth, indoor(0.55));
    let head = |u, h| point(u, h, -0.078);
    m.sheet(towel, IVORY, &head, 0.126, 0.931, -0.126, 1.181, None);
    m.quad(towel, IVORY, head(-0.126, 1.181), point(-0.126, 1.181, 0.024), point(0.126, 1.181, 0.024), head(0.126, 1.181), None, None, None);
    for row in 0..8 {
        let h = 0.512 + row as f64 * 0.081;
        for k in 0..5 {
            let u = (k as f64 - 2.) * 0.067 + 0.006 * (row % 2) as f64;
            if h > 0.92 && u.abs() <= 0.126 {
                continue;
            }
            let (c, w, l) = if (k + row) % 3 == 0 { (rgb(0xadaac3), 0.004, 0.015) } else { (rgb(0xa3495b), 0.013, 0.007) };
            m.sheet(fabric, c, &|u, h| point(u, h, -0.075), u + w * 0.5, h, u - w * 0.5, h + l, None);
        }
    }

    let root = |u, h| point(u, h, 0.046);
    let rim = |u, h| point(u, h, 0.082);
    let recess = |u, h| point(u, h, 0.059);
    m.ring_with(plastic, grey, &root, 0., 0.751, 0.457, 0.811, 0.05, 0.009, &rim, 0.041, 2.);
    m.ring_with(plastic, grey, &rim, 0., 0.751, 0.439, 0.793, 0.041, 0.039, &rim, 0.009, 2.);
    m.ring_with(plastic, grey, &rim, 0., 0.751, 0.361, 0.715, 0.009, 0.009, &recess, 0.008, 2.);
    m.round(plastic, rgb(0x969a9b), &recess, 0., 0.751, 0.343, 0.697, 0.008, 2.);
    m.sheet(plastic, grey, &rim, -0.18, 1.003, 0.18, 1.105, None);
    m.quad(plastic, grey, recess(-0.172, 1.003), recess(0.172, 1.003), rim(0.18, 1.003), rim(-0.18, 1.003), None, None, None);
    for s in SIDES {
        for k in 0..4 {
            let u = s * (0.037 + k as f64 * 0.038);
            let edge = |a: f64, h| point(u + a, h, 0.091);
            m.quad(plastic, IVORY, rim(u - 0.007, 1.008), edge(0., 1.008), edge(0., 1.103), rim(u - 0.007, 1.103), None, None, None);
            m.quad(plastic, grey, edge(0., 1.008), rim(u + 0.007, 1.008), rim(u + 0.007, 1.103), edge(0., 1.103), None, None, None);
        }
    }
    let handle = |u, h| [x + u, y + h, lean(1.15) + 0.045];
    m.tube(
        plastic,
        CAST,
        &[handle(-0.10, 1.144), handle(-0.092, 1.186), handle(-0.064, 1.219), handle(0.064, 1.219), handle(0.092, 1.186), handle(0.10, 1.144)],
        0.012,
        7.,
        false,
    );

    // 두 겹의 대각선 띠를 직사각형 안에서 잘라 망눈을 만든다.
    for s in SIDES {
        let net = |u: f64, h| point(s * u, h, 0.072 + s * 0.001);
        for k in -3..8 {
            let start = -0.166 + k as f64 * 0.0415;
            let low = (-0.166 - start).max(0.);
            let high = (0.166 - start).min(0.155);
            let strand = |a: f64, t: f64| net(start + t + a, 0.425 + t * 1.18);
            m.quad(plastic, CAST, strand(-0.002, low), strand(0.002, low), strand(0.002, high), strand(-0.002, high), None, None, None);
        }
        let side = |u, h| point(s * u, h, 0.075);
        m.sheet(plastic, grey, &side, 0.164, 0.424, 0.18, 0.609, None);
        m.rod(plastic, grey, point(s * 0.164, 0.35, 0.029), [x + s * 0.164, y + 0.214, z + 0.33], 0.013, 6., 0.013, true);
    }
    m.box_(plastic, grey, point(0., 0.425, 0.069), [0.343, 0.016, 0.024]);
    m.rod(plastic, DARK, point(-0.184, 0.608, 0.073), point(0.184, 0.608, 0.073), 0.007, 6., 0.007, true);
    m.rod(plastic, DARK, [x - 0.175, y + 0.214, z + 0.33], [x + 0.175, y + 0.214, z + 0.33], 0.021, 9., 0.021, true);
}

fn seat_pair(m: &CoachMesh, side: f64, z: f64) {
    for x in SEAT_X {
        coach_seat(m, [side * x, FLOOR, z]);
    }
    // 두 자리 사이의 팔걸이는 하나다. 바깥 팔걸이는 통로와 내장판 안쪽에 놓는다.
    let plastic = indoor(0.44);
    let ivory = rgb(0xddd2b9);
    for u in [0.291, 0.8355, 1.381] {
        let x = side * u;
        m.box_(plastic, ivory, [x, FLOOR + 0.375, z - 0.031], [0.047, 0.118, 0.367]);
        m.box_(plastic, ivory, [x, FLOOR + 0.506, z + 0.088], [0.047, 0.152, 0.129]);
        m.box_(plastic, ivory, [x, FLOOR + 0.601, z - 0.044], [0.054, 0.049, 0.436]);
        m.box_(plastic, CAST, [x, FLOOR + 0.633, z - 0.044], [0.053, 0.017, 0.433]);
    }
}

const SEAT_X: [f64; 2] = [0.558, 1.113];
const SEAT_PITCH: f64 = PITCH * 0.5;

// 일반실의 형광등 두 줄 사이에 마주 보는 사각 송풍구와 긴 흡기망이 있다.
fn ceiling_bay(m: &CoachMesh, side: f64, z: f64) {
    let trim = indoor(0.38);
    let steel = rgb(0x9b9991);
    let lamp = side * 0.768;
    m.box_(trim, steel, [lamp, 3.101, z], [0.171, 0.018, 1.818]);
    m.box_(indoor(1.91), IVORY, [lamp, 3.088, z], [0.137, 0.014, 1.781]);
    let duct = side * 0.306;
    m.box_(trim, steel, [duct, 3.1, z], [0.224, 0.019, 0.781]);
    let inset = indoor(0.21);
    for d in SIDES {
        let x = duct + d * 0.04;
        m.sheet(inset, DARK, &top_at(3.089), x - 0.034, z - 0.148, x + 0.034, z + 0.148, None);
        for k in -6..=6 {
            let p = z + k as f64 * 0.022;
            m.sheet(trim, steel, &top_at(3.087), x - 0.034, p - 0.002, x + 0.034, p + 0.002, None);
        }
        let outlet = z + d * 0.266;
        m.sheet(inset, DARK, &top_at(3.089), duct - 0.094, outlet - 0.094, duct + 0.094, outlet + 0.094, None);
        for k in 0..4 {
            let w = 0.183 - k as f64 * 0.039;
            let corners = |r: f64, h| [[duct - r, h, outlet - r], [duct + r, h, outlet - r], [duct + r, h, outlet + r], [duct - r, h, outlet + r]];
            m.loft(trim, steel, &corners(w * 0.5, 3.088), &corners(w * 0.5 - 0.01, 3.077), true);
        }
    }
}

// M18·M19의 통로 중앙과 두 형광등 옆이 가장 밝다. 기존 상자의 옆면과 바깥면은
// 그대로 닫고 객실 쪽 한 면만 나눈다. 바닥과 승강대가 만나는 높이는 양쪽 모두 FLOOR다.
fn saloon_planes(m: &CoachMesh, ivory: f64) {
    let decor = Decor::Mugunghwa;
    let end = 10.49;
    let slab = |skin, old, tint, half: f64, bottom, top| {
        let ring = |y| [[-half, y, -end], [half, y, -end], [half, y, end], [-half, y, end]];
        let (low, high) = (ring(bottom), ring(top));
        let finish = decor.material(skin, old);
        m.loft(finish, tint, &high, &low, true);
        let [a, b, c, d] = if skin == Skin::Floor { low } else { [high[0], high[3], high[2], high[1]] };
        m.quad(finish, tint, a, b, c, d, None, None, None);
    };
    let floor = indoor(0.39);
    let ceiling = indoor(0.47);
    let green = rgb(0x6c8684);
    let (deck, roof, soffit) = (1.512, 1.561, 3.108);
    // 두 형광등 사이는 가운데에 이음이 없는 판이다.
    m.sheet(decor.material(Skin::Ceiling, ceiling), ivory, &top_at(soffit), -0.768, -end, 0.768, end, None);
    slab(Skin::Floor, floor, green, deck, FLOOR - 0.128, FLOOR);
    slab(Skin::Ceiling, ceiling, ivory, roof, soffit, soffit + 0.096);
    for s in SIDES {
        // 반대편은 x와 z를 함께 반전해 윗면은 +Y, 아랫면은 -Y를 향한다.
        let at = |x: f64, y, z: f64| [s * x, y, s * z];
        let aisle = |x| [at(x, FLOOR, -end), at(x, FLOOR, end)];
        let [a, b] = aisle(0.);
        let [d, c] = aisle(deck);
        decor.panel(m, Skin::Floor, floor, green, [a, b, c, d]);
        let line = |x| [at(x, soffit, -end), at(x, soffit, end)];
        let [a, b] = line(0.768);
        let [e, f] = line(roof);
        decor.panel(m, Skin::Ceiling, ceiling, ivory, [b, a, e, f]);
    }
}

fn saloon(m: &CoachMesh, window: &CoachMesh, information: bool) {
    let ivory = rgb(0xe3dcc8);
    saloon_planes(m, ivory);

    // 좁은 측창은 화장실 쪽에만 있다. 통로를 남기고 양쪽에 칸막이를 둔다.
    for s in SIDES {
        let x = s * 0.438;
        let steel = indoor(0.39);
        m.box_(steel, ivory, [x, 2.154, -9.083], [0.057, 1.918, 2.627]);
        m.box_(steel, GREY, [x - s * 0.038, 2.142, -9.207], [0.029, 1.839, 0.731]);
        m.box_(steel, CAST, [x - s * 0.066, 2.016, -8.93], [0.031, 0.192, 0.038]);
        m.rod(steel, PANE, [x - s * 0.050, 2.458, -9.207], [x - s * 0.062, 2.458, -9.207], 0.119, 16., 0.119, true);
        m.box_(steel, ivory, [s * 0.961, 2.156, -10.389], [1.062, 1.924, 0.036]);
        // 양 끝 창가의 콘센트 위치는 동형 개조차를 가정했다.
        for z in [-7.254, 9.927] {
            m.box_(steel, IVORY, [s * 1.421, 1.897, z], [0.031, 0.101, 0.191]);
            for u in [-0.043, 0.043] {
                m.rod(steel, CAST, [s * 1.398, 1.897, z + u], [s * 1.409, 1.897, z + u], 0.032, 10., 0.032, true);
            }
        }
    }

    let decor = Decor::Mugunghwa;
    let wall = decor.material(Skin::Wall, indoor(0.42));
    let shelf = decor.material(Skin::Shelf, indoor(0.42));
    let lip = decor.material(Skin::Trim, indoor(0.43));
    let lining = decor.material(Skin::Ceiling, indoor(0.44));
    for s in SIDES {
        vestibule(m, s);
        m.box_(wall, ivory, [s * 1.486, 1.585, 1.348], [0.102, 0.785, 18.10]);
        m.box_(wall, ivory, [s * 1.49, 2.96, 1.348], [0.095, 0.375, 18.10]);
        m.box_(shelf, GREY, [s * 1.162, 2.796, 1.348], [0.599, 0.054, 17.568]);
        m.box_(lip, RED, [s * 0.866, 2.831, 1.348], [0.027, 0.039, 17.568]);
        m.rod(lip, GREY, [s * 0.866, 2.862, -7.436], [s * 0.866, 2.862, 10.132], 0.014, 8., 0.014, true);
        let inside = |p, d: f64| [[1.246, 3.108], [1.334, 3.091], [1.402, 3.043], [1.444, 2.942]].map(|[x, y]| [s * (x - d), y - d, p]);
        let shoulder = |p| inside(p, 0.);
        m.loft(lining, ivory, &shoulder(-7.702), &shoulder(10.398), false);
        // 천장과 둥근 어깨의 판은 창 한 칸마다 가로로 이어진다. M18, M19
        for k in 1..9 {
            let z = FIRST + (k as f64 - 0.5) * PITCH;
            let joint = tint(ivory, 0.55);
            m.loft(lining, joint, &inside(z - 0.003, 0.002), &inside(z + 0.003, 0.002), false);
            let [a, b] = if s < 0. { [-1.246, 0.] } else { [0., 1.246] };
            m.sheet(lining, joint, &top_at(3.106), a, z - 0.003, b, z + 0.003, None);
        }
        for k in 0..9 {
            let z = FIRST + k as f64 * PITCH;
            ceiling_bay(m, s, z);
        }
        for row in 0..18 {
            let z = FIRST - PITCH * 0.25 + row as f64 * SEAT_PITCH;
            seat_pair(m, s, z);
        }
    }
    saloon::detail(m, window, information);
}

// 큰 좌석·객실 형상은 여섯 량이 공유하고 승객과 소형 짐만 세 조합을 교대로 쓴다.
fn riders(lit: bool, variant: usize) -> Shapes {
    let m = mesh();
    if !lit {
        m.surface.set(Some(unlit));
    }
    saloon::variation(&m, variant);
    for s in SIDES {
        for row in 0..18 {
            let z = FIRST - PITCH * 0.25 + row as f64 * SEAT_PITCH;
            for (col, x) in SEAT_X.into_iter().enumerate() {
                let at = [s * x, FLOOR, z];
                // 2+2 배치에서 창가와 통로를 번갈아 비운다.
                let i = (row * 3 + col * 5 + variant * 3 + if s > 0. { 4 } else { 0 }) % 11;
                if i < 2 {
                    let coat = [0x506076, 0x8b554a, 0x667163, 0x644f61, 0xa58b70, 0x324c59];
                    parts::passenger(&m, at, -1., rgb(coat[variant * 2 + i]), DARK);
                }
            }
        }
    }
    Shapes::pack(m, mesh(), mesh())
}

// 관통문 아래 양옆의 계단은 안쪽 내장과 바깥 철판이 구분된다.
// 끝면의 호스 뒤와 발판 밑을 잇는 판을 기존 발판 하부틀과 같은 재질로 접는다.
// 손잡이·설주·발판이나 안쪽 벽의 조명은 건드리지 않는다.
fn step_well(m: &CoachMesh, s: f64, d: f64) {
    let tray = |z: f64| {
        let p = |x: f64, y: f64| [s * x, y, d * (DOOR + z)];
        [p(0.72, 0.506), p(1.5, 0.506), p(1.5, 1.064), p(0.72, 1.064)]
    };
    let fold = |mut p: [V; 4]| {
        if s * d < 0. {
            p.reverse();
        }
        let [a, b, c, d] = p;
        m.quad(IRON, DARK, a, b, c, d, None, None, None);
    };
    let a = tray(-0.53);
    let b = tray(0.53);
    fold([a[3], a[2], a[1], a[0]]);
    fold(b);
    fold([a[0], a[1], b[1], b[0]]);
    fold([a[0], b[0], b[3], a[3]]);
}

fn coach(near: bool, lights: Lights) -> Shapes {
    let shell = Shell { lights, ..Shell::new(near) };
    for end in SIDES {
        for side in SIDES {
            step_well(&shell.body, side, end);
        }
    }
    coach_shell(&shell);
    if !near {
        // 객차 여섯 칸이 공유한다. 예비 원경은 기존 외판만, 근경은 vestibule에서 한 번만 그린다.
        for end in SIDES {
            for side in SIDES {
                for z in [DOOR - 0.47, DOOR + 0.47] {
                    step_guard(&shell.body, side, z * end);
                }
            }
        }
    }
    shell.pack()
}

fn coach_shell(shell: &Shell) {
    let (near, lights) = (shell.near, shell.lights);
    if !lights.saloon {
        shell.body.surface.set(Some(unlit));
    }
    crown(&shell.body, END, 1.6);
    for s in SIDES {
        coach_side(shell, s);
        paint(&shell.body, lettering(), Slot::Word, &|x, y| [s * (coach_half(y) + 0.012), y, s * (7.55 - x)], 0., 1.46, 1.62, 0.38);
    }
    for z in [-4.673, 1.346, 7.365] {
        cooler(shell, z, 4.385);
    }
    gangway(shell, -1., END, 1.6, false);
    shell.body.box_(IRON, CAST, [0., 1.025, 0.], [3.093, 0.128, 20.98]);
    equipment(shell, 5.853);
    shell.body.outdoors();
    if near {
        saloon(&shell.body, &shell.window, lights.information);
    }
}

/// 객차 전원을 별도 공급하는 17.97 m 발전차. 발전차를 편성한 운행표가 생길 때만 연결한다.
/// 스테인리스 골판 띠와 중앙의 차광 그릴 3개, 냉방기 하나가 일반 객차와 다르다.
#[allow(dead_code)]
pub(super) fn generator(near: bool) -> Shapes {
    let shell = Shell::new(near);
    let m = &shell.body;
    let end = 8.75;
    let x = 1.5;
    crown(m, end, x);
    cooler(&shell, 5.02, 2.46);
    m.box_(IRON, CAST, [0., 1.037, 0.], [2.819, 0.12, 17.49]);
    equipment(&shell, 3.26);
    for s in SIDES {
        bogie(&shell, s * 5.70, 2.50, 0.43);
        for d in SIDES {
            wheel_pair(m, near, 0.43, s * 5.70 + d * 1.25, 0.43);
        }
        gangway(&shell, s, end, x, s > 0.);
        let wall = side_at(s * x);
        let panel = side_at(s * 1.514);
        m.sheet(PAINT, IVORY, &wall, -end, 1.015, end, 1.202, None);
        m.sheet(STEEL, rgb(0x827d76), &wall, -end, 1.202, end, 1.917, None);
        m.sheet(PAINT, rgb(0xb74140), &wall, -end, 1.917, end, 3.09, None);
        m.sheet(PAINT, BLUE, &wall, -end, 3.09, end, 3.24, None);
        m.sheet(PAINT, IVORY, &wall, -3.51, 0.627, 3.51, 1.015, None);
        if near {
            for k in 0..8 {
                let y = 1.236 + k as f64 * 0.087;
                m.box_(STEEL, CAST, [s * 1.505, y, 0.], [0.013, 0.016, 17.492]);
            }
        }
        for d in SIDES {
            let z = d * 7.17;
            m.sheet(RUBBERY, DARK, &panel, z - 0.48, 1.026, z + 0.48, 3.101, None);
            m.sheet(PAINT, rgb(0xbc4644), &side_at(s * 1.522), z - 0.451, 1.912, z + 0.451, 3.071, None);
            m.sheet(STEEL, rgb(0x847e77), &side_at(s * 1.523), z - 0.451, 1.086, z + 0.451, 1.912, None);
            m.round(RUBBERY, DARK, &side_at(s * 1.532), z, 2.525, 0.476, 0.795, 0.079, 3.);
            m.round(COATED, PANE, &side_at(s * 1.537), z, 2.525, 0.411, 0.73, 0.067, 3.);
            if near {
                for a in SIDES {
                    let q = z + a * 0.528;
                    m.tube(
                        STEEL,
                        GREY,
                        &[[s * 1.522, 0.986, q], [s * 1.586, 1.044, q], [s * 1.586, 2.127, q], [s * 1.522, 2.19, q]],
                        0.018,
                        8.,
                        false,
                    );
                }
                m.box_(IRON, CAST, [s * 1.431, 1.088, z], [0.29, 0.034, 0.86]);
            }
        }
        for (z, vent) in [(-4.491, true), (-2.33, true), (0.275, false), (1.54, true), (2.89, false), (4.82, false)] {
            m.round(RUBBERY, DARK, &panel, z, 2.429, 0.819, 0.809, 0.094, 3.);
            if vent {
                if near {
                    for k in 0..12 {
                        let y = 2.105 + k as f64 * 0.059;
                        m.box_(STEEL, CAST, [s * 1.531, y, z], [0.036, 0.023, 0.709]);
                    }
                }
            } else {
                m.round(COATED, PANE, &side_at(s * 1.525), z, 2.429, 0.734, 0.728, 0.078, 3.);
                m.box_(STEEL, GREY, [s * 1.533, 2.55, z], [0.014, 0.024, 0.741]);
            }
        }
    }
    for z in [-4.08, 0.421] {
        m.box_(IRON, CAST, [0., 3.734, z], [2.042, 0.312, 2.697]);
        m.box_(IRON, DARK, [0., 3.915, z], [1.876, 0.072, 2.462]);
        if near {
            for k in 0..26 {
                m.box_(STEEL, CAST, [0., 3.958, z + (k as f64 - 12.5) * 0.089], [1.787, 0.025, 0.029]);
            }
            m.rod(IRON, DARK, [0., 3.918, z + 1.043], [0., 4.016, z + 1.043], 0.149, 18., 0.149, true);
        }
    }
    shell.pack()
}

#[cfg(test)]
mod tests {
    use super::rig::{Motion, Part};
    use super::*;

    #[test]
    fn rear_marker_faces_match_in_both_levels_with_the_lights_on_and_off() {
        use crate::train::geometry::finish_bytes;
        // 면이 덮는 영역부터 법선·실외 표식·색까지 같은지 본다. 실제 밝기 검사는 별도다.
        let marker = |shape: &Shapes, s: f64| {
            let g = &shape.body;
            g.indices
                .iter()
                .map(|&i| g.vertices[i as usize])
                .filter(|v| {
                    let [x, y, z] = v.position.map(f64::from);
                    (x - s * 1.468).abs() < 0.048 && (y - 3.137).abs() < 0.048 && z > END - 0.001
                })
                .collect::<Vec<_>>()
        };
        let cold = Shell::new(false);
        gangway(&cold, 1., END, 1.6, true);
        let cold = cold.pack();
        for tail in [true, false] {
            let lights = Lights { tail, ..RUNNING };
            let near = end_wall(true, true, lights);
            let middle = end_wall(false, true, lights);
            let joint = end_wall(false, false, lights);
            for s in SIDES {
                let a = marker(&near, s);
                let b = marker(&middle, s);
                assert_eq!(a.len(), 4 * 20 * 4 * 3);
                assert!(a == b, "tail={tail}, side={s}");
                let lens = a.iter().filter(|v| v.finish == finish_bytes(TAIL)).count();
                assert_eq!(lens, if tail { 20 * 4 * 3 } else { 0 });
                assert!(marker(&joint, s).is_empty());
                assert_eq!(marker(&cold, s).len(), 2 * 8 * 4 * 3);
            }
        }
    }

    #[test]
    fn engine_coupler_clears_pilot_on_both_ends() {
        for d in SIDES {
            let shell = Shell::new(true);
            coupling(&shell, d, 9.79, true);
            let shapes = shell.pack();
            let mut tips = [false; 2];
            let mut cables = [false; 2];
            let mut claw = false;
            for v in &shapes.body.vertices {
                let [x, y, z] = v.position.map(f64::from);
                let (u, p) = (d * x, d * z);
                assert!((9.32..=9.79).contains(&p) && u.abs() < 1.23 && y > 0.2, "{u} {y} {p}");
                claw |= p > 9.78 && (0.79..0.98).contains(&y);
                // 경사판의 연장면보다 바깥에 있어야 한다. 평면 부등식이므로 삼각형 내부에도 성립한다.
                let pilot = 9.25 + (0.45 - y) * (9.62 - 9.25) / (0.45 - 0.108);
                assert!(p - pilot > 0.09, "{u} {y} {p} pilot={pilot}");
                if y < 0.35 {
                    if (-0.77..-0.54).contains(&u) {
                        tips[0] = true;
                    } else if u.abs() < 0.20 {
                        tips[1] = true;
                    } else {
                        assert!(u > 0.66 && u < 1.13);
                        cables[(u > 0.933) as usize] = true;
                    }
                }
            }
            assert!(claw && tips == [true, true] && cables == [true, true]);
        }
    }

    #[test]
    fn step_well_shields_the_lining_below_the_end_sill() {
        use crate::train::geometry::finish_bytes;
        let cases = |shapes: &Shapes| {
            shapes
                .body
                .vertices
                .iter()
                .copied()
                .filter(|v| {
                    let [x, y, z] = v.position.map(f64::from).map(f64::abs);
                    ((x - 1.11).abs() - 0.39).abs() < 1e-5 && ((y - 0.785).abs() - 0.279).abs() < 1e-5 && ((z - DOOR).abs() - 0.53).abs() < 1e-5
                })
                .collect::<Vec<_>>()
        };
        let cold = Shell::new(false);
        coach_shell(&cold);
        assert!(cases(&cold.pack()).is_empty());
        let near = cases(&coach(true, RUNNING));
        assert_eq!(near.len(), 4 * 4 * 4);
        for saloon in [true, false] {
            assert!(near == cases(&coach(false, Lights { saloon, ..RUNNING })));
        }
        for end in SIDES {
            for side in SIDES {
                let mut counts = [0; 4];
                for v in &near {
                    let [x, y, z] = v.position.map(f64::from);
                    if end * z < 0. || side * x < 0. {
                        continue;
                    }
                    assert!(v.outside() && v.finish == finish_bytes(IRON));
                    let [nx, ny, nz, _] = v.normal.map(f64::from);
                    if side * nx < -32000. {
                        counts[0] += 1;
                        assert!(x.abs() < STEP_EDGES[3]);
                    } else if ny < -32000. {
                        counts[1] += 1;
                        assert!(y < 0.517);
                    } else {
                        let outer = z.abs() > DOOR;
                        let sign = if outer { 1. } else { -1. };
                        counts[2 + outer as usize] += 1;
                        assert!(end * sign * nz > 32000.);
                        // 막음판은 문과 계단보다 바깥에 있고 끝벽 아래 열린 구간을 덮는다.
                        let dz = (z.abs() - DOOR).abs() - 0.47 - 0.059 / 2.;
                        assert!(dz > 0.03 && z.abs() < END - 0.01);
                        // 판에서 옆으로 30도, 위아래로 5도까지 보아도 안쪽 벽이 비치지 않는다.
                        let across = if x.abs() < 1. { 0.764 - x.abs() } else { x.abs() - 1.373 };
                        let vertical = if y < 0.8 { 0.542 - y } else { y - 1.04 };
                        assert!(across > 0.578 * dz && vertical > 0.088 * dz);
                    }
                }
                assert_eq!(counts, [4; 4]);
            }
        }
    }

    #[test]
    fn lower_lining_faces_the_steps_and_has_no_second_backing() {
        for near in [true, false] {
            let shapes = coach(near, RUNNING);
            let g = &shapes.body;
            for end in SIDES {
                for side in SIDES {
                    for lip in SIDES {
                        let mut count = 0;
                        for t in g.indices.chunks_exact(3) {
                            let tri = [0_usize, 1, 2].map(|i| g.vertices[t[i] as usize]);
                            let on_panel = tri.iter().any(|v| v.position[1] < 1.063)
                                && tri.iter().all(|v| {
                                    let [x, y, z] = v.position.map(f64::from);
                                    (0.763..1.497).contains(&(side * x))
                                        && (0.541..1.065).contains(&y)
                                        && (0.44..0.5).contains(&(lip * (end * z - DOOR)))
                                        && v.finish[2] > 4
                                });
                            if !on_panel {
                                continue;
                            }
                            count += 1;
                            for v in tri {
                                let [x, _, z] = v.position.map(f64::from);
                                let dz = lip * (end * z - DOOR);
                                assert!((dz - 0.4405).abs() < 1e-5 && 0.53 - dz > 0.089);
                                assert!(f64::from(v.normal[2]) * lip * end < -32000.);
                                assert!(((side * x - 1.13).abs() - 0.366).abs() < 1e-5);
                            }
                        }
                        assert_eq!(count, 2);
                    }
                }
            }
        }
    }

    #[test]
    fn end_lining_keeps_five_faces_and_clears_the_end_wall() {
        for end in SIDES {
            for side in SIDES {
                let z = end * (DOOR + 0.47);
                let panel = mesh();
                step_guard(&panel, side, z);
                let panel = Shapes::pack(panel, mesh(), mesh()).body;
                let old = mesh();
                old.box_(indoor(0.38), rgb(0xbabec3), [side * 1.13, 2.073, z], [0.732, 2.018, 0.059]);
                let old = Shapes::pack(old, mesh(), mesh()).body;
                // 3계단과 통로에서 보는 다섯 면의 정점·색·법선·삼각 분할을 모두 비교한다.
                let visible =
                    old.indices.iter().map(|&i| old.vertices[i as usize]).filter(|v| end * f64::from(v.normal[2]) < 32000.).collect::<Vec<_>>();
                let kept = panel.indices.iter().map(|&i| panel.vertices[i as usize]).collect::<Vec<_>>();
                assert_eq!(visible.len(), 30);
                assert_eq!(kept.len(), 36);
                assert_eq!(&kept[..30], visible.as_slice());
                let mut front = 0;
                for v in kept {
                    let [x, y, p] = v.position.map(f64::from);
                    let nz = end * f64::from(v.normal[2]);
                    assert!(nz <= 0.);
                    let depth = END - end * p;
                    if nz < -32000. {
                        assert!((depth - 0.1045).abs() < 1e-5);
                        front += 1;
                    }
                    if y > 1.06 {
                        // 끝벽 유효 범위. 좌우 30도, 위아래 5도 사선까지 강판이 내장을 가린다.
                        assert!(side * x - 0.48 > depth * 0.578 && coach_half(y) - side * x > depth * 0.578);
                        assert!(y - 1.04 > depth * 0.088 && 3.24 - y > depth * 0.088);
                    }
                }
                assert_eq!(front, 12);
            }
        }
    }

    #[test]
    fn step_guards_keep_their_shape_and_light_at_both_ends() {
        let guards = |shapes: &Shapes| {
            let g = &shapes.body;
            g.indices
                .iter()
                .map(|&i| g.vertices[i as usize])
                .filter(|v| {
                    let [x, y, z] = v.position.map(f64::from).map(f64::abs);
                    ((x - 1.13).abs() - 0.366).abs() < 1e-5
                        && [0.542, 1.064, 3.082].into_iter().any(|h| (y - h).abs() < 1e-5)
                        && (((z - DOOR).abs() - 0.47).abs() - 0.0295).abs() < 1e-5
                })
                .collect::<Vec<_>>()
        };
        let cold = Shell::new(false);
        coach_shell(&cold);
        assert!(guards(&cold.pack()).is_empty());
        for saloon in [true, false] {
            let lights = Lights { saloon, ..RUNNING };
            let a = guards(&coach(true, lights));
            let b = guards(&coach(false, lights));
            // 윗판 중 끝벽 쪽 네 곳은 다섯 면, 객실 쪽은 여섯 면이다. 아래는 계단을 향한 한 면이다.
            assert_eq!(a.len(), 4 * (30 + 36) + 8 * 6);
            assert!(a == b && a.iter().all(|v| (v.finish[2] > 4) == saloon));
            for v in &a {
                let [x, y, z] = v.position.map(f64::from);
                assert!(x.abs() + 0.01 < coach_half(y));
                assert!((z.abs() - DOOR).abs() > 0.43 && z.abs() < END - 0.04);
            }
        }
    }

    #[test]
    fn rear_gangway_has_one_pane_and_the_same_outer_reveal_at_both_levels() {
        use crate::train::geometry::finish_bytes;
        let border = |shapes: &Shapes| {
            let g = &shapes.body;
            g.indices
                .chunks_exact(3)
                .filter_map(|t| {
                    let tri = [0_usize, 1, 2].map(|k| g.vertices[t[k] as usize]);
                    // 문틀에서 유리까지 바깥의 두 고리. 유리는 조명에 따라 재질이 다르므로 따로 확인한다.
                    let on = |p: f64| tri.iter().any(|v| (f64::from(v.position[2]) - END + p).abs() < 1e-5);
                    (on(0.054) && (on(0.055) || on(0.065))).then_some(tri)
                })
                .collect::<Vec<_>>()
        };
        for saloon in [true, false] {
            let lights = Lights { saloon, ..RUNNING };
            let near = end_wall(true, true, lights);
            let middle = end_wall(false, true, lights);
            let edges = border(&near);
            assert_eq!(edges.len(), 2 * 2 * 20);
            assert!(edges == border(&middle));
            let pane = finish_bytes(if saloon { TAIL_PANE } else { DARK_TAIL_PANE });
            // 소등 유리와 외판은 거칠기·금속성까지 같으므로 통로 색도 함께 확인한다.
            let dark = crate::train::geometry::linear(AISLE).map(|c| (c * 255.).round() as u8);
            let glass = middle.body.vertices.iter().filter(|v| v.finish == pane && v.color[..3] == dark).collect::<Vec<_>>();
            assert!(middle.glass.indices.is_empty() && !near.glass.indices.is_empty());
            assert_eq!(glass.len(), 20);
            for v in glass {
                assert!((f64::from(v.position[2]) - END + 0.065).abs() < 1e-5);
                assert!(near.glass.vertices.iter().any(|p| p.position == v.position));
            }
        }
    }

    #[test]
    fn coach_seat_pairs_keep_the_aisle_and_row_clear() {
        for s in SIDES {
            let shell = Shell::new(true);
            seat_pair(&shell.body, s, 0.);
            let shapes = shell.pack();
            let mut front = f64::INFINITY;
            let mut back = f64::NEG_INFINITY;
            let mut handles = [false; 2];
            let mut footrests = [false; 2];
            for v in &shapes.body.vertices {
                let [x, y, z] = v.position.map(f64::from);
                let (u, h) = (s * x, y - FLOOR);
                assert!((0.258..1.435).contains(&u) && (-0.00001..1.25).contains(&h), "{x} {h} {z}");
                front = front.min(z);
                back = back.max(z);
                let col = (u > 0.8355) as usize;
                handles[col] |= h > 1.21 && z > 0.39;
                footrests[col] |= (0.18..0.24).contains(&h) && z > 0.31;
            }
            assert!(handles == [true, true] && footrests == [true, true]);
            assert!(SEAT_PITCH + front - back > 0.18);
            let first = FIRST - PITCH * 0.25;
            assert!(first + front > -7.646 && first + 17. * SEAT_PITCH + back < 10.35);
            assert!(shapes.body.indices.len() / 3 < 1800);
        }
    }

    #[test]
    fn generator_fits_drawing() {
        for near in [true, false] {
            let g = generator(near);
            let bounds = Shape::Coach(g.body.clone()).bounding_box();
            let triangles = g.body.indices.len() / 3;
            println!("발전차 near={near} 삼각형 {triangles} {bounds:?}");
            assert!(triangles < if near { 170_000 } else { 9_000 });
            assert!(bounds.min.z >= -8.986 && bounds.max.z <= 8.986);
            assert!(bounds.min.x >= -1.61 && bounds.max.x <= 1.61);
            assert!(bounds.min.y > -0.05 && bounds.max.y < 4.20);
        }
    }

    fn car_local(set: &Detail, i: usize, mut node: usize) -> Matrix4 {
        let mut world = Matrix4::new();
        while node != i + 1 {
            let n = &set.model.nodes[node];
            world = *Matrix4::new().multiply_matrices(n.local, world);
            node = n.parent.expect("차체 마디 누락");
        }
        world
    }

    #[test]
    fn rig_respects_lengths_cab_and_aisles() {
        let lengths = crate::train::intercity::intercity_lengths(IntercityKind::Mugunghwa);
        rig::check(&RIG, &lengths);
        let cab = RIG.cab.unwrap();
        assert_eq!(cab.floor, CARS[0].floor);
        assert!(cab.eyes[0][0] < 0. && cab.eyes[1][0] == 0.);
        for (i, screen) in cab.screens.iter().enumerate() {
            assert!(!screen.name.is_empty());
            assert!(!cab.screens[..i].iter().any(|s| s.name == screen.name));
            let [a, b, c, d] = screen.corners;
            assert!(a[0] < b[0] && b[1] > c[1] && c[0] > d[0] && d[1] < a[1]);
            assert!(screen.corners.iter().all(|p| p[2] < cab.eyes[0][2] && p[1] > cab.floor && p[1] < 2.78));
        }
        assert_eq!(SPEC.seats.value, 6 * 18 * 4);
        assert_eq!(RIG.rooms.len(), lengths.len());
        for row in RIG.rooms {
            let half = lengths[row.car] * 0.5;
            for floor in row.floors {
                assert!(floor.x[0] > -1.6 && floor.x[1] < 1.6 && floor.z[0] >= -half && floor.z[1] <= half);
            }
            if row.car == 0 {
                continue;
            }
            for side in row.floors[5..].chunks_exact(3) {
                for segment in side.windows(2) {
                    assert!((segment[1].y[0] - segment[0].y[0] - 0.216).abs() < 1e-6);
                }
                assert!((side[2].y[0] - FLOOR).abs() < 1e-6);
            }
        }
    }
    #[test]
    fn vestibule_steps_clear_tapered_doors() {
        for end in SIDES {
            for side in SIDES {
                let mut edge = 0.761;
                for k in (0..3).rev() {
                    let floor = vestibule_floor(end, side, k);
                    let [a, b] = floor.x.map(f64::abs);
                    assert_eq!(edge, a.min(b));
                    edge = a.max(b);
                    assert!(edge + 0.01 < coach_half(floor.y[0] - 0.216) + 0.009);
                    assert!(floor.z.iter().all(|l| (l - end * DOOR).abs() < 0.399));
                }
                let shapes = leaf(true, side, end);
                for v in &shapes.body.vertices {
                    let [x, y, _] = v.position.map(f64::from);
                    if y < FLOOR {
                        assert!((x * side - coach_half(y)).abs() < 0.013 && y > 0.505);
                    }
                }
            }
        }
    }

    // 외판 삼각형의 YZ 투영을 경계로 내장 삼각형을 잘라낸다. 두 면 사이의 X 방향
    // 차이는 겹치는 다각형에서 선형이므로 꼭짓점과 변의 교점만으로 최댓값을 얻는다.
    fn max_overhang(skin: [V; 3], trim: [V; 3]) -> Option<(f64, V)> {
        let [a, b, c] = skin;
        let area = |p: V, q: V, r: V| (q[1] - p[1]) * (r[2] - p[2]) - (q[2] - p[2]) * (r[1] - p[1]);
        let det = area(a, b, c);
        assert!(det.abs() > 1e-8);
        let mut poly = trim.to_vec();
        for (p, q) in [(a, b), (b, c), (c, a)] {
            let distance = |v| det.signum() * area(p, q, v);
            let mut prev = *poly.last()?;
            let mut before = distance(prev);
            let mut next = Vec::with_capacity(poly.len() + 1);
            for v in poly {
                let now = distance(v);
                if (before < 0.) != (now < 0.) {
                    next.push(crate::train::geometry::along(prev, v, before / (before - now)));
                }
                if now >= 0. {
                    next.push(v);
                }
                prev = v;
                before = now;
            }
            poly = next;
        }
        poly.into_iter()
            .map(|v| {
                let x = (a[0] * area(b, c, v) + b[0] * area(c, a, v) + c[0] * area(a, b, v)) / det;
                ((v[0] - x) * a[0].signum(), v)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
    }

    #[test]
    fn windshield_lining_clears_each_panel_triangle() {
        fn triangles(shapes: &Shapes) -> impl Iterator<Item = [V; 3]> + '_ {
            shapes.body.indices.chunks_exact(3).map(move |idx| [0, 1, 2].map(|k| shapes.body.vertices[idx[k] as usize].position.map(f64::from)))
        }
        for d in SIDES {
            let skin = Shell::new(true);
            let inside = Shell::new(true);
            shell::panels(&skin.body, d);
            driver(&inside, d);
            let (outside, inside) = (skin.pack(), inside.pack());
            for s in SIDES {
                // 종전 내장판에서 외판 대각선과 교차하던 변과 사진 판독 때의 높이를 재현한다.
                let old = [[s * 1.446, 3.28, d * 8.119], [s * 1.18, 3.28, d * 8.732], [s * 1.18, 3.705, d * 8.47275]];
                let sample = crate::train::geometry::along(old[0], old[2], (3.5 - 3.28) / (3.705 - 3.28));
                let mut at_sample = f64::NEG_INFINITY;
                let mut before = (f64::NEG_INFINITY, [0.; 3]);
                let mut peak = (f64::NEG_INFINITY, [0.; 3]);
                let mut covered = [false; 3];
                // 과거 대조 수치는 당시의 단일 사면 기준이다. 실제 관통 검사는 새 외피의 모든 면으로 한다.
                let original = Shell::new(true);
                for (a, b) in [(CAB_SHOULDER, WINDSHIELD_TOP), (WINDSHIELD_TOP, LINING_TOP), (LINING_TOP, 3.86)] {
                    let nose = |y| [s * 1.18, y, d * cab_nose(y)];
                    let corner = |y| [s * cab_half(y), y, d * cab_edge(y)];
                    original.body.quad(PAINT, RED, nose(a), corner(a), corner(b), nose(b), None, None, None);
                }
                for outer in triangles(&original.pack()) {
                    if let Some((dx, p)) = max_overhang(outer, old) {
                        if dx > before.0 {
                            before = (dx, p);
                        }
                    }
                    if let Some((dx, _)) = max_overhang(outer, [sample; 3]) {
                        at_sample = at_sample.max(dx);
                    }
                }
                for outer in triangles(&outside) {
                    if !outer.iter().any(|p| s * p[0] > 1.18) || outer.iter().any(|p| p[1] < CAB_SHOULDER - 1e-5) {
                        continue;
                    }
                    let y0 = outer.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
                    let band = if y0 < WINDSHIELD_TOP - 1e-5 {
                        0
                    } else if y0 < LINING_TOP - 1e-5 {
                        1
                    } else {
                        2
                    };
                    for inner in triangles(&inside) {
                        if inner.iter().all(|p| p[1] < y0) || inner.iter().all(|p| d * p[2] < 7.8) || inner.iter().all(|p| s * p[0] < 1.16) {
                            continue;
                        }
                        if let Some((dx, p)) = max_overhang(outer, inner) {
                            covered[band] = true;
                            if dx > peak.0 {
                                peak = (dx, p);
                            }
                        }
                    }
                }
                assert!((at_sample - 0.029804).abs() < 0.00001 && (before.0 - 0.032440).abs() < 0.00001);
                for (p, target) in before.1.into_iter().zip([1.305464, 3.504540, 8.305897]) {
                    assert!((p.abs() - target).abs() < 1e-5);
                }
                assert!(covered.into_iter().all(|ok| ok));
                assert!(peak.0.is_finite() && peak.0 < -0.005, "운전실 {d} 측면 {s} 외판과 내장 간격 부족 {peak:?}");
                println!("운전실 {d} 측면 {s} 최대 돌출 {:.6} m → {:.6} m at {:?}", before.0, peak.0, peak.1);
            }
        }
    }

    #[test]
    fn cab_trim_inside_body_and_view_clear_of_hood() {
        for d in SIDES {
            let shell = Shell::new(true);
            driver(&shell, d);
            let shapes = shell.pack();
            for vertex in &shapes.body.vertices {
                let [x, y, z] = vertex.position.map(f64::from);
                let u = ((z.abs() - cab_edge(y)) / (cab_nose(y) - cab_edge(y))).max(0.);
                let limit = cab_half(y) * (1. - u) + 1.18 * u;
                assert!(u < 1. && x.abs() < limit, "운전실 내장 돌출 {x} {y} {z}");
            }
        }
        let [x, y, z] = CAB.eyes[0];
        assert!((x + 0.607).abs() < 0.1 && y > 2.821 && y < 3.552 - BLINDS[0] - 0.011);
        for screen in CAB.screens {
            for corner in screen.corners {
                let [u, v, w] = corner;
                assert!((w + panel_depth(u, v) - 0.022).abs() < 1e-8);
                // 휘어진 챙의 각 면은 직선이다. 꼭짓점으로 가는 광선과 해당 면의 교점도 검사한다.
                for edge in PANEL_EDGES.windows(2) {
                    let slope = panel_slope((edge[0] + edge[1]) * 0.5);
                    let t = (hood_edge(edge[0]) + slope * (x - edge[0]) + z) / (z - w - slope * (u - x));
                    let sx = x + t * (u - x);
                    if (0. ..=1.).contains(&t) && (edge[0]..=edge[1]).contains(&sx) {
                        assert!(y + t * (v - y) < HOOD_BOTTOM - 0.01, "{} 윗변", screen.name);
                    }
                }
            }
        }
    }

    // 41개 눈금에서 실제 회전 행렬로 바늘 끝과 고정 눈금의 각도·평면을 대조한다.
    fn check_needle(name: &str, home: Matrix4, axis: V, sweep: f64) {
        let x = if name.starts_with("rear_") { -home.elements[12] } else { home.elements[12] };
        let effort = name.ends_with("effort");
        let start = if effort { 0. } else { -0.5 * DIAL_SWEEP };
        let radius = if name.contains("pressure_") { 0.037 } else { 0.055 };
        let [a, b, c] = dial_point(x, start, 0., radius);
        for k in 0..=40 {
            let t = k as f64 / 40.;
            let amount = if effort { 2. * t - 1. } else { t };
            let mut rot = Matrix4::new();
            rot.make_rotation_axis(v3(axis[0], axis[1], axis[2]), sweep * amount);
            let expected = dial_point(x, (t - 0.5) * DIAL_SWEEP, 0., radius);
            let e = rot.elements;
            for j in 0..3 {
                let p = e[j] * a + e[j + 4] * b + e[j + 8] * c;
                assert!((p - expected[j]).abs() < 1e-8, "{name} {k}");
            }
        }
    }

    fn check_controls(set: &Detail, controls: &[CabControl]) {
        let engine = &set.cars[0];
        assert_eq!(controls.len(), 24);
        for (index, &(id, name, node, home, motion)) in controls.iter().enumerate() {
            assert_eq!(id, 0);
            assert_eq!(set.model.nodes[node].parent, Some(1));
            assert_eq!(set.model.nodes[node].local.elements, home.elements);
            assert!(controls[..index].iter().all(|p| p.1 != name && p.2 != node));
            assert!(engine.near.iter().any(|d| set.model.draws[*d].node == node));
            assert!(engine.middle.iter().all(|d| set.model.draws[*d].node != node));
            assert!(engine.joints().iter().all(|j| j.node != node));
            match motion {
                Motion::Turn(axis, angle) => {
                    assert!((axis.map(|x| x * x).iter().sum::<f64>() - 1.).abs() < 1e-9);
                    assert!(angle.is_finite() && angle != 0.);
                    if name.ends_with("speed") || name.contains("pressure_") || name.ends_with("effort") {
                        // 축이 계기판에 수직이어야 바늘이 유리 뒤로 파고들지 않는다.
                        assert!((axis[1] - axis[2] * TILT).abs() < 1e-9);
                        check_needle(name, home, axis, angle);
                    }
                }
                Motion::Slide(v) => {
                    assert!(v.iter().all(|u| u.is_finite()) && v.iter().any(|u| *u != 0.));
                    if name.ends_with("seat") {
                        for draw in engine.near.iter().map(|d| &set.model.draws[*d]).filter(|d| d.node == node) {
                            let Shape::Coach(g) = &draw.shape else { panic!() };
                            for point in &g.vertices {
                                let [x, _, z] = point.position.map(f64::from);
                                assert!(SEAT[2] + z + v[2] < -AISLE_END && SEAT[0] + x < CAB_FLOORS[1].x[0]);
                            }
                        }
                    }
                }
            }
        }
        for pair in controls.chunks_exact(2) {
            let (a, b) = (&pair[0], &pair[1]);
            assert_eq!(b.1.strip_prefix("rear_"), Some(a.1));
            assert_eq!(a.4, b.4);
            assert_eq!(a.3.elements[13], b.3.elements[13]);
            for k in [12, 14] {
                assert!((a.3.elements[k] + b.3.elements[k]).abs() < 1e-8);
            }
        }
        for d in SIDES {
            let mut centres = 0;
            for j in engine.joints().iter().filter(|j| j.part == Part::Wiper && j.home.elements[14] * d > 0.) {
                centres += 1;
                let s = j.home.elements[12].signum();
                let closed = j.home.elements;
                let [low, high] = wiper_blade(s, d);
                let q = 0.61_f64.hypot(1.);
                for k in 0..=80 {
                    let e = j.at(k as f64 / 80.).elements;
                    for sample in 0..=12 {
                        let t = sample as f64 / 12.;
                        let [u, v, w] = crate::train::geometry::along(low, high, t);
                        let [x, y, z] = [0, 1, 2].map(|k| e[k] * u + e[k + 4] * v + e[k + 8] * w + e[k + 12]);
                        assert!(x * s > 0. && x.abs() < 1.18 && (2.78..3.63).contains(&y));
                        let inset = BLADE_ENDS[0][2] + t * (BLADE_ENDS[1][2] - BLADE_ENDS[0][2]);
                        assert!((z - closed[14] + d * (0.61 * (y - closed[13]) + q * inset)).abs() < 1e-7);
                        // 안쪽 개구부는 1.064×0.768m, 모서리 반경 18mm. 고무날 반경과 10mm 여유까지 확인한다.
                        let dx = (x.abs() - 0.607).abs() - (0.532 - 0.018);
                        let dy = (y - 3.205).abs() - (0.384 - 0.018);
                        let edge = dx.max(0.).hypot(dy.max(0.)) + dx.max(dy).min(0.) - 0.018;
                        assert!(edge + BLADE_RADIUS < -0.010, "닦개와 창틀 {k} {sample}");
                        let [lo, hi] = shell::span(x.abs());
                        let slope = (shell::recess(hi) - shell::recess(lo)) / (hi - lo);
                        let pane = cab_nose(y) - shell::recess(lo) - slope * (x.abs() - lo);
                        let gap = (d * z - pane) / q.hypot(slope) - BLADE_RADIUS;
                        assert!((0.0005..0.009).contains(&gap), "닦개와 유리 {k} {sample} {gap}");
                    }
                }
            }
            assert_eq!(centres, 2);
        }
    }
    fn check_moving_parts(set: &Detail, i: usize, car: &Car) {
        let count = |part| car.joints().iter().filter(|j| j.part == part).count();
        assert_eq!(count(Part::Bogie), 2);
        assert_eq!(count(Part::Wheels), 4);
        assert_eq!(count(Part::Wiper), if i == 0 { 4 } else { 0 });
        assert_eq!(count(Part::Pantograph), if i == 0 { 3 } else { 0 });
        for j in car.joints() {
            if matches!(j.part, Part::Wiper | Part::Pantograph) {
                for list in [&car.near, &car.middle] {
                    assert!(list.iter().any(|&draw| set.model.draws[draw].node == j.node));
                }
            }
            assert!(j.at(1.).elements.iter().all(|v| v.is_finite()));
            assert_eq!(j.at(0.).elements, j.home.elements);
            assert_ne!(j.at(1.).elements, j.home.elements);
            if let Part::Door(k) = j.part {
                let open = j.at(1.).elements;
                assert!((open[12] - SIDES[k] * 0.075).abs() < 1e-6 && (open[14] + 0.97).abs() < 1e-6);
            }
        }
        if i == 0 {
            let head = car.joints().iter().rfind(|j| j.part == Part::Pantograph).unwrap();
            let up = car_local(set, i, head.node);
            assert!((up.elements[13] + 0.10 - 4.60).abs() < 1e-6);
            assert!((up.elements[14] - PIVOT[2]).abs() < 1e-6);
        } else {
            assert_eq!(count(Part::Door(0)), 1);
            assert_eq!(count(Part::Door(1)), 1);
        }
    }

    /// 화면의 톤 곡선과 sRGB. `x`는 장면의 밝기에 노출을 곱한 값이다.
    fn screen(x: f64) -> f64 {
        let y = ((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14)).clamp(0., 1.);
        255. * if y <= 0.0031308 { 12.92 * y } else { 1.055 * y.powf(1. / 2.4) - 0.055 }
    }

    /// 맨 뒤 문의 창은 두 모형에서 같은 밝기다. 가까운 쪽은 그린 그림에서 잰 화면값(G)이다. 똑바로 뒤에서는 낮과 밤 모두 8,
    /// 27도에서는 낮 98, 밤 143. 낮 .57, 밤 1.01은 노출이다. 우리 전조등은 거친 면에서 정면으로 되비쳐도 검게 남는다.
    #[test]
    fn the_rear_door_window_keeps_its_light_when_the_level_changes() {
        use crate::train::geometry::finish_bytes;
        let want = finish_bytes(TAIL_PANE);
        assert!(want[1] == 1 && want[0] > 0 && want[2] > 0 && want[2] <= 4);
        let glow = |slope: f64| f64::from(want[0]) / 255. * ((slope - 0.04) / 0.55).clamp(0., 1.);
        // GGX: 45 m 뒤의 전조등이 정면으로 되비칠 때. 거칠기는 셰이더의 .5.
        let glare = |rough: f64| {
            let alpha = rough * rough;
            0.25 * 0.04 / (js::PI * alpha * alpha) * 40. / 45_f64.powf(1.6)
        };
        for (slope, exposure, lamp, near) in [(0., 0.57, 0., 8.), (0., 1.01, glare(0.5), 8.), (0.51, 0.57, 0., 98.), (0.51, 1.01, 0., 143.)] {
            let step = screen(exposure * (glow(slope) + lamp)) - near;
            assert!(step.abs() < 10., "{slope} {exposure}: {step}");
        }
        assert!(screen(1.01 * glare(0.12)) > 200.);
        for (saloon, finish) in [(true, want), (false, finish_bytes(DARK_TAIL_PANE))] {
            let g = end_wall(false, true, Lights { saloon, ..RUNNING }).body;
            let dark = crate::train::geometry::linear(AISLE).map(|c| (c * 255.).round() as u8);
            let panes: Vec<_> = g.vertices.iter().filter(|v| v.finish == finish && v.color[..3] == dark).collect();
            assert_eq!(panes.len(), 20);
            for v in panes {
                let [x, y, _] = v.position.map(f64::from);
                assert!(x.abs() < 0.2 && (y - 2.465).abs() < 0.36);
            }
        }
    }

    /// 간단한 모형의 창에는 유리 뒤에 다른 판이 없다. 겹친 판은 멀리서 깊이가 섞여 검은 세모와 줄로 비쳐 나온다.
    #[test]
    fn nothing_lies_behind_a_distant_window() {
        let plates = |shapes: &Shapes, axis: usize, at: &dyn Fn(f64) -> bool, [u, v]: [f64; 2]| {
            let g = &shapes.body;
            let other = 2 - axis;
            let hit = |t: &[u32]| {
                let p = [0, 1, 2].map(|k| g.vertices[t[k] as usize].position.map(f64::from));
                let side = |i: usize| {
                    let (a, b) = (p[i], p[(i + 1) % 3]);
                    (b[other] - a[other]) * (v - a[1]) - (b[1] - a[1]) * (u - a[other])
                };
                let s = [side(0), side(1), side(2)];
                p.iter().all(|q| at(q[axis])) && (s.iter().all(|k| *k > 0.) || s.iter().all(|k| *k < 0.))
            };
            g.indices.chunks_exact(3).filter(|t| hit(t)).count()
        };
        let (car, rear) = (coach(false, RUNNING), end_wall(false, true, RUNNING));
        for s in SIDES {
            for i in 0..9 {
                let z = FIRST + i as f64 * PITCH;
                for (dz, y) in [(0.013, 2.391), (-0.61, 2.17), (0.57, 2.62)] {
                    assert_eq!(plates(&car, 0, &|x| (1.55..1.65).contains(&(s * x)), [z + dz, y]), 1, "{s} {i}");
                }
            }
        }
        for (x, y) in [(0.013, 2.471), (-0.11, 2.23), (0.12, 2.69), (0.31, 1.6)] {
            assert_eq!(plates(&rear, 2, &|z| (11.40..11.51).contains(&z), [x, y]), 1, "{x} {y}");
        }
    }

    /// 우리 전조등(높이 2.6 m, 눈은 2.5 m)이 맨 뒤 문의 유리에 비치지 않는다. 곧은 유리에서는 창이 통째로 희게 탔다.
    #[test]
    fn our_headlight_does_not_glare_in_the_rear_door() {
        let kit = Surfaces::default();
        surfaces(&kit);
        let glass = kit.material(mat(WINDOW_NAME));
        let alpha = glass.roughness.powi(2);
        // 정면의 반짝임: GGX의 분포, 가림의 몫 1/4, 정면 반사 0.04, 밤의 전조등 40/거리^1.6.
        let glare = |tilt: f64, y: f64, d: f64| {
            let off = (2.55 - y) / d - tilt;
            let peak = alpha * alpha / (js::PI * (off * off + alpha * alpha).powi(2));
            peak * 0.25 * 0.04 * glass.opacity * 40. / d.powf(1.6)
        };
        let g = end_wall(true, true, RUNNING).glass;
        assert!(!g.vertices.is_empty());
        for v in &g.vertices {
            let n = v.normal.map(|c| f64::from(c) / 32767.);
            assert!(n[2] > 0.99);
            for d in 8..100 {
                let seen = glare(n[1], f64::from(v.position[1]), f64::from(d));
                assert!(seen < 0.02, "{d} m: {seen}");
            }
        }
        assert!(glare(0., 2.5, 43.) > 1.);
    }

    #[test]
    fn mugunghwa_consist_and_geometry() {
        let kit = Surfaces::default();
        let (set, controls) = make_with_controls(&kit, RUNNING);
        assert!(kit.material(mat(WINDSHIELD)).opacity < kit.material(mat(WINDOW_NAME)).opacity);
        check_controls(&set, &controls);
        let lengths = [19.58, 23.50, 23.50, 23.50, 23.50, 23.50, 23.50];
        assert_eq!(set.cars.len(), lengths.len());
        let mut seen = std::collections::HashMap::new();
        for (i, car) in set.cars.iter().enumerate() {
            check_moving_parts(&set, i, car);
            assert_eq!(car.leaves.is_some(), i > 0);
            assert!(car.near.iter().all(|d| !car.middle.contains(d)));
            if i > 0 {
                let closed = car.doors([0., 0.]).unwrap();
                let open = car.doors([1., 0.]).unwrap();
                assert!(open[0].1.elements[12] < 0.);
                assert!((open[0].1.elements[14] - 0.97).abs() < 1e-6);
                assert_eq!(closed[1].1.elements, open[1].1.elements);
            }
            for (list, limit) in [(&car.near, 170_000), (&car.middle, 9_000)] {
                let mut triangles = 0;
                for d in list {
                    let draw = &set.model.draws[*d];
                    let Shape::Coach(g) = &draw.shape else { panic!() };
                    assert!(!draw.visible);
                    triangles += g.indices.len() / 3;
                    seen.insert(Arc::as_ptr(g), g.vertices.len() * 40 + g.indices.len() * 4);
                    let e = car_local(&set, i, draw.node).elements;
                    let half = lengths[i] * 0.5 + 0.005;
                    for v in &g.vertices {
                        let [x, y, z] = v.position.map(f64::from);
                        let [u, h, p] = [0, 1, 2].map(|k| e[k] * x + e[k + 4] * y + e[k + 8] * z + e[k + 12]);
                        assert!(h > -0.05 && h < 4.75 && u.abs() <= 1.68 && p.abs() < half, "{i} {u} {h} {p}");
                    }
                }
                println!("무궁화호 {i} 삼각형 {triangles}/{limit}");
                assert!(triangles > 0 && triangles < limit);
            }
        }
        let bytes: usize = seen.values().sum();
        println!("무궁화호 중복 제외 메시 {bytes} B, 512×256 RGBA 1장");
        assert!(bytes < 40_000_000);

        // 중경만 남겨도 기관차의 앞창은 양끝 모두 한 번, 같은 유리 재질로 그린다.
        let simple = set.for_traffic().middle_only();
        let mut panes = simple.cars[0].middle.iter().map(|&i| &simple.model.draws[i]).filter(|draw| draw.material == mat(WINDSHIELD));
        let glass = panes.next().unwrap();
        assert_eq!(glass.node, 1);
        assert!(panes.next().is_none());
        assert!(kit.material(glass.material).transparent);
    }
}
