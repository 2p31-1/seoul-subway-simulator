//! 8200호대 전기 기관차와 72석 일반실. 레일면은 y=0, 진행 방향은 -z.
//! 길이와 창·좌석 피치는 공개 제원과 일반형 객차 도면, 도장 경계·하부 기기는 사진 근사.
use super::parts::{self, COATED, FRONT, IRON, RUBBERY, STEEL, TAIL, finish, indoor};
use super::rig::{CarPlan, Curve, Floor, Joint, Motion, Part, Proof, Room, Screen, Signal, guess, source};
use super::*;
use crate::train::geometry::{Finish, V, flat_at, side_at, top_at};
use crate::train::util::rgb;

const IVORY: f64 = rgb(0xecece5);
const RED: f64 = rgb(0xd33735);
const BLUE: f64 = rgb(0x185398);
const GREY: f64 = rgb(0xb0b1af);
const DARK: f64 = rgb(0x202326);
const CAST: f64 = rgb(0x514e49);
const GRIME: f64 = rgb(0x695448);
const PANE: f64 = rgb(0x203844);
const PAINT: Finish = finish(0.32, 0.09, 0., 0.);
const WINDOW_NAME: &str = "mugunghwa window";
const WINDSHIELD: &str = "mugunghwa windshield";
const LABEL_NAME: &str = "mugunghwa labels";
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

const fn display(name: &'static str, x: f64, y: f64, z: f64, w: f64, h: f64) -> Screen {
    let point = [x - w / 2., y + h / 2., z - h * 0.16];
    let bottom = [x + w / 2., y - h / 2., z + h * 0.16];
    Screen { name, corners: [point, [bottom[0], point[1], point[2]], bottom, [point[0], bottom[1], bottom[2]]] }
}
const CAB: rig::Cab = rig::Cab {
    eyes: [[-0.62, 3.14, -7.36], [0., 3.14, -7.36]],
    floor: CAB_FLOOR,
    screens: &[
        display("견인·제동력", -0.827, 2.661, -8.421, 0.164, 0.164),
        display("속도계", -0.628, 2.661, -8.421, 0.164, 0.164),
        display("차내 신호", -0.389, 2.653, -8.421, 0.209, 0.127),
        display("열차 정보", -0.044, 2.64, -8.391, 0.239, 0.166),
    ],
    proof: Proof::Guess("8280호 시운전 사진(OTKCRK190027 그림 67)과 8200호대 제어대 비교 자료에서 비율 추정"),
};

const fn floor(x: [f64; 2], z: [f64; 2], h: f64) -> Floor {
    Floor { x, z, y: [h; 2] }
}
const fn corridor(z: [f64; 2], half: f64) -> Floor {
    floor([-half, half], z, FLOOR)
}
const fn vestibule_floor(end: f64, side: f64, k: usize) -> Floor {
    let x = 1.436 - k as f64 * 0.269;
    floor([side * x - 0.135, side * x + 0.135], [end * DOOR - 0.436, end * DOOR + 0.436], FLOOR - (2 - k) as f64 * 0.216)
}
const fn saloon_floors() -> [Floor; 17] {
    let mut v = [corridor([-7.646, 10.35], 0.258); 17];
    v[1] = corridor([-10.39, -7.646], 0.355);
    v[2] = corridor([-11.502, -10.39], 0.761);
    v[3] = corridor([10.35, 10.39], 0.355);
    v[4] = corridor([10.39, 11.502], 0.761);
    let mut i = 0;
    while i < 12 {
        v[i + 5] = vestibule_floor(SIDES[i / 6], SIDES[(i / 3) % 2], i % 3);
        i += 1;
    }
    v
}
const FLOORS: [Floor; 17] = saloon_floors();
const CAB_FLOORS: [Floor; 4] = [
    floor([-1.407, 1.407], [-7.026, -5.985], CAB_FLOOR),
    floor([-0.283, 0.283], [-7.85, -7.026], CAB_FLOOR),
    floor([-1.407, 1.407], [5.985, 7.026], CAB_FLOOR),
    floor([-0.283, 0.283], [7.026, 7.85], CAB_FLOOR),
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
const RUNNING: Lights = Lights { front: true, tail: true, markers: true, saloon: true, cab: true, information: true };

fn unlit(f: Finish) -> Finish {
    let [rough, metal, _, part] = f.v;
    if part == 1. || part == 30. { finish(rough, metal, 0., 0.) } else { f }
}

struct Shell {
    lights: Lights,
    near: bool,
    body: CoachMesh,
    window: CoachMesh,
    text: CoachMesh,
}
impl Shell {
    fn new(near: bool) -> Self {
        Self { lights: RUNNING, near, body: mesh(), window: mesh(), text: mesh() }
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
        write("일반열차", 384., 50., 52., 0x183f70);
        for n in 1..=6 {
            write(&n.to_string(), 40. + 80. * (n - 1) as f64, 136., 64., 0x1a2030);
        }
        write("1–36", 128., 216., 58., 0x151820);
        write("37–72", 384., 216., 58., 0x151820);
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

fn wiper(s: f64, d: f64) -> Shapes {
    let m = mesh();
    // 전면창 경사에 맞춘 회전면에서 암과 고무날을 한 벌로 둔다.
    let p = |x: f64, y: f64| [s * x, y, -d * 0.61 * y];
    for a in [-0.047, 0.047] {
        m.rod(IRON, DARK, p(a, 0.), p(a - 0.076, 0.471), 0.011, 7., 0.01, true);
    }
    m.rod(STEEL, CAST, p(-0.057, 0.), p(0.057, 0.), 0.018, 7., 0.018, true);
    m.rod(IRON, DARK, p(-0.138, 0.471), p(-0.011, 0.471), 0.014, 7., 0.014, true);
    m.rod(RUBBERY, DARK, p(-0.096, 0.823), p(-0.036, 0.143), 0.019, 8., 0.019, true);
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

const HANDLES: [f64; 4] = [-1.088, -0.290, -0.126, -1.247];
const PRESSURE: [f64; 2] = [-1.177, -1.019];
const SEAT: V = [-0.62, 1.96, -7.42];
const TILT: f64 = 0.32;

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
        let h = [0.143, 0.135, 0.098, 0.071][i];
        let w = [0.146, 0.114, 0.081, 0.056][i];
        let color = [DARK, rgb(0x903f31), rgb(0x565e61), rgb(0xddd6bf)][i];
        m.rod(STEEL, CAST, [-0.023, 0., 0.], [0.023, 0., 0.], 0.024, 10., 0.024, true);
        m.rod(STEEL, GREY, [0., 0., 0.], [0., h, h * 0.31], 0.014, 10., 0.011, true);
        m.housing(dim, color, [0., h, h * 0.31], [w, 0.046, 0.052], 0.021, 'x', 3.);
        for a in SIDES {
            m.rod(dim, CAST, [a * w * 0.48, h, h * 0.31], [a * w * 0.53, h, h * 0.31], 0.017, 9., 0.017, true);
        }
        let turn = [-0.79, -0.69, -0.63, -0.58][i];
        pair(names, [HANDLES[i], 2.567, -8.128], Motion::Turn([1., 0., 0.], turn), m);
    }

    // 계기판 법선에 맞춘 바늘은 회전해도 눈금과의 간격이 일정하다.
    let q = TILT.hypot(1.);
    let axis = [0., TILT / q, 1. / q];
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
            [PRESSURE[i - 2], 2.66, -8.408]
        };
        let angle = if i == 0 { 0. } else { -2.325_f64 };
        let r = if i < 2 { 0.064 } else { 0.048 };
        let p = |u: f64, v: f64| {
            let x = u * angle.cos() + v * angle.sin();
            let y = (v * angle.cos() - u * angle.sin()) / q;
            [x, y, -TILT * y]
        };
        let red = if i < 2 { rgb(0xff5332) } else { DARK };
        let lit = if on && i < 2 { indoor(0.91) } else { COATED };
        m.tri(lit, red, p(-0.003, -0.012), p(0., r), p(0.003, -0.012));
        m.rod(dim, CAST, [0.; 3], [0., axis[1] * 0.004, axis[2] * 0.004], 0.007, 12., 0.006, true);
        pair(names, center, Motion::Turn(axis, if i == 0 { -2.325 } else { -4.65 }), m);
    }
    for (i, names) in [["wiper_switch", "rear_wiper_switch"], ["headlight_switch", "rear_headlight_switch"]].into_iter().enumerate() {
        let m = mesh();
        m.rod(STEEL, GREY, [0.; 3], [0., 0.034, 0.012], 0.006, 8., 0.005, true);
        m.housing(dim, if i == 0 { DARK } else { IVORY }, [0., 0.043, 0.015], [0.021, 0.026, 0.024], 0.007, 'x', 2.);
        pair(names, [0.014 + 0.061 * i as f64, 2.535, -8.148], Motion::Turn([1., 0., 0.], -0.71), m);
    }
    let button = mesh();
    button.rod(dim, RED, [0.; 3], [0., 0.028, 0.], 0.046, 12., 0.043, true);
    pair(["alert", "rear_alert"], [0.184, 2.557, -8.172], Motion::Slide([0., -0.012, 0.]), button);
    let seat = mesh();
    if !on {
        seat.surface.set(Some(unlit));
    }
    operator_seat(&seat);
    pair(["seat", "rear_seat"], SEAT, Motion::Slide([0., 0., 0.115]), seat);
}

/// 맨 앞의 8200호대는 객차 전원을 공급할 수 있다. 기존 시각표의 7량에는 발전차를 더하지 않는다.
pub(super) fn make(kit: &Surfaces) -> Detail {
    make_with_lights(kit, RUNNING)
}
pub(super) fn make_with_lights(kit: &Surfaces, lights: Lights) -> Detail {
    make_with_controls(kit, lights).0
}
pub(super) fn make_with_controls(kit: &Surfaces, lights: Lights) -> (Detail, Vec<CabControl>) {
    surfaces(kit);
    let mut controls = Vec::with_capacity(24);
    let mut model = Model::default();
    // 차량 마디 1~7을 먼저 확보한다. 가까움과 중간 거리의 문짝은 서로 다른 draw를 쓴다.
    for _ in 0..7 {
        model.node(0, Matrix4::new());
    }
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
                    let origin = [s * 0.882, 2.692, d * (9.38 - 0.61 * (2.692 - 2.38) + 0.043)];
                    let w = joint(&mut model, &mut car, node, Part::Wiper, origin, Motion::Turn([0., 0.61 / q, d / q], s * d * 0.853));
                    add(&mut model, &mut car, w, 0, &wiper(s, d));
                }
            }
            // 같은 길이의 두 링크가 반대로 돌아 습판의 높이만 달라진다.
            let theta = (0.2 / ARM[1].hypot(ARM[2])).asin() - ARM[1].atan2(-ARM[2]);
            let mut parent = node;
            for (k, (offset, angle)) in [(PIVOT, theta), (ARM, -2. * theta), (LINK, theta)].into_iter().enumerate() {
                parent = joint(&mut model, &mut car, parent, Part::Pantograph, offset, Motion::Turn([1., 0., 0.], angle));
                add(&mut model, &mut car, parent, 0, &collector(k));
            }
            for (k, shape) in engines.iter().enumerate() {
                add(&mut model, &mut car, node, k, shape);
            }
        } else {
            for (k, shape) in coaches.iter().enumerate() {
                add(&mut model, &mut car, node, k, shape);
                add(&mut model, &mut car, node, k, &ends[(i == 6) as usize][k]);
            }
            let number = |s: f64, e: f64| {
                let t = mesh();
                let rect = label((i - 1) as f64 * 80., 96., 80., 80.);
                t.sticker(COATED, rect, &|u, y| [s * 1.616, y, DOOR * e - s * u], 0., 1.605, 0.138, 0.138);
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
        disk(STEEL, rgb(0x95928b), 0.7, 0.13, r, if near { 28. } else { 10. });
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

/// 880 mm 높이의 연결기와 양쪽의 공기관, 제어선. z의 절대값은 연결면까지의 거리.
fn coupling(shell: &Shell, d: f64, z: f64, engine: bool) {
    let m = &shell.body;
    let p = |x, y, a: f64| [x, y, d * (z - a)];
    m.box_(IRON, DARK, p(0., 0.88, 0.35), [0.275, 0.22, 0.68]);
    m.box_(IRON, CAST, p(0., 0.88, 0.125), [0.355, 0.32, 0.245]);
    if !shell.near {
        return;
    }
    m.box_(IRON, GRIME, p(-0.15, 0.89, 0.065), [0.094, 0.35, 0.13]);
    m.box_(IRON, DARK, p(0.05, 0.875, 0.007), [0.146, 0.15, 0.012]);
    m.rod(STEEL, GRIME, p(-0.088, 0.675, 0.14), p(-0.088, 1.069, 0.14), 0.055, 10., 0.055, true);
    let b = if engine { 0.405 } else { 0.23 };
    for s in SIDES {
        for (i, x) in [0.43, 0.86, 1.035].into_iter().enumerate() {
            let point = |a: f64, y, u| p(s * (x + a), y, u);
            let h = if engine { 1.085 } else { 0.95 };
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
    let [x, y, z] = p;
    let m = &shell.body;
    let at = |u| [x, y, z + d * u];
    let n = if shell.near { 20. } else { 8. };
    m.rod(STEEL, GREY, at(0.), at(0.024), r, n, r * 0.95, true);
    if shell.near {
        m.rod(RUBBERY, DARK, at(0.024), at(0.028), r * 0.86, n, r * 0.86, true);
        m.rod(STEEL, IVORY, at(0.028), at(0.032), r * 0.77, n, r * 0.77, true);
    }
    m.rod(lit.unwrap_or(COATED), lens, at(0.024), at(0.041), r * 0.68, n, r * 0.59, true);
}

/// 제어대의 두 원형 계기와 오른쪽 표시기. 화면 내용은 점등 예시로 운전값과 연동하지 않는다.
fn instrument(m: &CoachMesh, screen: &Screen, i: usize, d: f64, on: bool) {
    let [[left, top, back], _, [right, bottom, front], _] = screen.corners;
    let (x, y, z) = ((left + right) * 0.5, (top + bottom) * 0.5, -(back + front) * 0.5);
    let (w, h) = (right - left, top - bottom);
    let at = |u: f64, v: f64, depth: f64| [-d * (x + u), y + v, d * (z + 0.32 * v - depth)];
    let layer = |dep| move |u, v| at(u, v, dep);
    let bezel = layer(0.);
    let lit = if on { finish(0.34, 0., 1.2, 4.) } else { COATED };
    m.round(indoor(0.16), DARK, &layer(-0.003), 0., 0., w + 0.026, h + 0.026, 0.014, 3.);
    if i < 2 {
        let r = w * 0.49;
        m.ring_with(STEEL, CAST, &layer(0.005), 0., 0., w, h, r, 0.008, &bezel, r - 0.008, 9.);
        m.round(indoor(0.41), rgb(0x10191b), &bezel, 0., 0., w - 0.015, h - 0.015, r - 0.008, 9.);
        for k in 0..41 {
            let a = (k as f64 / 40. - 0.5) * 4.65;
            let polar = |l: f64| at(a.sin() * l, a.cos() * l, 0.001);
            let thick = if k % 5 == 0 { 0.0015 } else { 0.00078 };
            let from = if k % 5 == 0 { 0.052 } else { 0.061 };
            m.rod(lit, if i == 0 && k < 20 { rgb(0xe9a438) } else { IVORY }, polar(from), polar(0.068), thick, 4., thick, false);
        }
    } else {
        let content = layer(0.002);
        m.sheet(indoor(0.62), rgb(0x142938), &bezel, -w / 2., -h / 2., w / 2., h / 2., None);
        if i == 2 {
            for row in 0..3 {
                for col in 0..5 {
                    let x = (col as f64 - 2.) * 0.039;
                    let y = (row as f64 - 1.) * 0.038;
                    let c = match (row, col) {
                        (1, 2) => rgb(0x34c673),
                        (0, 0) => rgb(0xeaad33),
                        _ => rgb(0x343f41),
                    };
                    m.round(lit, c, &content, x, y, 0.033, 0.031, 0.003, 1.);
                }
            }
        } else {
            m.sheet(lit, rgb(0x309daa), &content, -0.113, 0.054, 0.113, 0.075, None);
            for row in 0..6 {
                let y = 0.032 - 0.014 * row as f64;
                m.sheet(lit, GREY, &content, -0.105, y, -0.042 + 0.012 * (row % 3) as f64, y + 0.004, None);
                m.sheet(lit, rgb(0x78d0a8), &content, 0.034, y, 0.066 + 0.009 * (row % 4) as f64, y + 0.005, None);
            }
            for col in 0..7 {
                let x = (col as f64 - 3.) * 0.033;
                m.sheet(lit, rgb(0x3a7485), &content, x - 0.013, -0.076, x + 0.013, -0.057, None);
            }
        }
    }
}

fn driver(shell: &Shell, d: f64) {
    let m = &shell.body;
    let at = |x: f64, y, l: f64| [-d * x, y, d * l];
    let dim = indoor(0.37);
    let trim = rgb(0x76828a);
    let panel = rgb(0x333d43);
    // 양 운전실의 운전사 쪽과 보조석 쪽을 진행 방향에 맞춘다.
    m.box_(dim, CAST, at(0., CAB.floor - 0.045, 7.381), [2.96, 0.09, 2.93]);
    m.box_(dim, trim, at(0., 2.825, 5.923), [2.96, 1.827, 0.083]);
    m.box_(dim, trim, at(0., 3.732, 7.106), [2.425, 0.059, 2.362]);
    m.box_(dim, DARK, at(0., 2.805, 5.987), [0.716, 1.752, 0.053]);
    m.box_(dim, GREY, at(0., 2.805, 6.021), [0.675, 1.709, 0.021]);
    m.box_(dim, PANE, at(0., 3.059, 6.038), [0.365, 0.553, 0.019]);
    m.box_(STEEL, CAST, at(0.245, 2.719, 6.054), [0.129, 0.035, 0.034]);
    m.box_(indoor(if d < 0. { 0.82 } else { 0.16 }), IVORY, at(0., 3.694, 6.769), [0.662, 0.028, 0.203]);
    m.box_(dim, trim, at(0., 3.689, 8.272), [2.438, 0.163, 0.178]);
    m.box_(dim, rgb(0xe5d8a8), at(0., 3.673, 8.178), [0.249, 0.087, 0.012]);
    shell.text.sticker(COATED, label(0., 0., 256., 96.), &|x, y| at(x, y, 8.17), 0., 3.673, 0.217, 0.075);
    for s in SIDES {
        let x = s * 0.609;
        let drop = if s < 0. { 0.086 } else { 0.206 };
        // 전면창 독립 롤스크린과 창틀.
        m.rod(indoor(0.25), DARK, at(x - 0.554, 3.561, 8.532), at(x + 0.554, 3.561, 8.532), 0.039, 10., 0.039, true);
        m.box_(indoor(0.48), rgb(0xe6d6a4), at(x, 3.55 - drop * 0.5, 8.511), [1.076, drop, 0.011]);
        m.box_(dim, DARK, at(x, 3.55 - drop, 8.511), [1.101, 0.021, 0.021]);
        m.box_(dim, trim, at(1.456 * s, 2.277, 7.078), [0.059, 0.674, 2.154]);
        m.box_(dim, trim, at(1.456 * s, 2.799, 6.524), [0.064, 1.734, 1.073]);
        m.box_(dim, DARK, at(1.406 * s, 2.718, 6.496), [0.052, 1.495, 0.758]);
        m.box_(dim, trim, at(1.374 * s, 2.718, 6.496), [0.018, 1.432, 0.714]);
        m.box_(STEEL, CAST, at(1.342 * s, 2.655, 6.704), [0.061, 0.038, 0.181]);
        m.box_(dim, trim, at(1.415 * s, 3.286, 7.469), [0.078, 0.058, 0.867]);
        m.rod(dim, DARK, at(s * 1.168, 2.778, 9.041), at(s * 1.168, 3.58, 8.535), 0.035, 8., 0.035, true);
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
    m.rod(dim, DARK, at(0., 2.78, 9.005), at(0., 3.633, 8.497), 0.044, 10., 0.044, true);
    m.box_(dim, panel, at(0., 2.439, 8.395), [2.71, 0.145, 0.78]);
    for x in [-1.169, 0.094, 1.138] {
        m.box_(dim, panel, at(x, 2.16, 8.401), [0.285, 0.459, 0.59]);
    }
    // 계기판 윗변을 앞으로 눕힌다. 기기의 면 좌표와 CAB.screens가 같은 위치다.
    let dash = |x, y| at(x, y, 8.439 + (y - 2.65) * 0.32);
    m.sheet(dim, panel, &dash, -1.317, 2.51, 0.264, 2.803, None);
    m.box_(dim, DARK, at(-0.526, 2.801, 8.435), [1.585, 0.045, 0.153]);
    for (i, screen) in CAB.screens.iter().enumerate() {
        instrument(m, screen, i, d, shell.lights.cab && d < 0.);
    }
    for x in PRESSURE {
        let face = |u, y| at(u, y, 8.421 + 0.32 * (y - 2.65));
        m.round(dim, DARK, &face, x, 2.66, 0.145, 0.145, 0.072, 6.);
        m.round(indoor(0.53), IVORY, &|u, y| at(u, y, 8.414 + 0.32 * (y - 2.65)), x, 2.66, 0.12, 0.12, 0.059, 6.);
        for k in 0..21 {
            let a = (k as f64 / 20. - 0.5) * 4.65;
            let p = |r: f64| {
                let y = r * a.cos();
                at(x + r * a.sin(), 2.66 + y, 8.413 + TILT * y)
            };
            m.rod(dim, DARK, p(if k % 5 == 0 { 0.041 } else { 0.047 }), p(0.054), 0.0012, 4., 0.0012, false);
        }
    }
    for (i, x) in HANDLES.into_iter().enumerate() {
        let width = [0.146, 0.11, 0.097, 0.081][i];
        m.housing(dim, CAST, at(x, 2.538, 8.136), [width, 0.051, 0.186], 0.011, 'y', 2.);
        m.box_(dim, DARK, at(x, 2.565, 8.136), [0.038, 0.004, 0.159]);
        for k in 0..7 {
            m.box_(dim, GREY, at(x - width * 0.342, 2.565, 8.068 + 0.022 * k as f64), [0.013, 0.003, 0.005]);
        }
    }
    for x in [0.014, 0.075] {
        m.rod(dim, DARK, at(x, 2.508, 8.148), at(x, 2.535, 8.148), 0.018, 8., 0.016, true);
    }
    for i in 0..8 {
        for k in 0..2 {
            let x = -0.88 + 0.064 * i as f64;
            let z = 8.11 + 0.082 * k as f64;
            m.box_(dim, DARK, at(x, 2.522, z), [0.047, 0.026, 0.047]);
            let c = match (i, k) {
                (1, 0) => rgb(0x38b580),
                (0, 1) => rgb(0xffaa27),
                _ => GREY,
            };
            m.box_(indoor(0.52), c, at(x, 2.544, z), [0.032, 0.019, 0.032]);
        }
    }
    m.rod(dim, DARK, at(0.184, 2.5, 8.172), at(0.184, 2.557, 8.172), 0.037, 10., 0.035, true);

    for x in [-0.815, -0.53] {
        m.box_(dim, DARK, at(x, 1.971, 8.128), [0.159, 0.071, 0.213]);
    }
}
fn cab(shell: &Shell, d: f64) {
    let m = &shell.body;
    let nose = |y: f64| 9.38 - (y - 2.38).max(0.) * 0.61;
    let edge = |y: f64| 8.70 - (y - 2.38).max(0.) * 0.55;
    let half = |y: f64| 1.5 - (y - 3.28).max(0.) * 0.5;
    let face = |x, y| [x, y, d * nose(y)];
    let glazing = |x: f64, y| [x, y, d * (nose(y) - 0.025 + 0.01 * (1. - x * x))];
    let forward = d < 0.;
    let lit = (forward && shell.lights.front).then_some(FRONT);
    // 3개의 면이 꺾여 만나는 앞머리. 옆 모따기와 창은 따로 남긴다.
    for (a, b, c) in [(0.45, 1.32, BLUE), (1.32, 2.38, IVORY), (2.38, 2.78, RED), (2.78, 3.28, RED), (3.28, 3.63, RED), (3.63, 3.86, GREY)] {
        if !(2.78..3.63).contains(&a) {
            m.sheet(PAINT, c, &face, -1.18, a, 1.18, b, None);
        }
        for s in SIDES {
            let corner = |y| [s * half(y), y, d * edge(y)];
            m.quad(PAINT, c, face(s * 1.18, a), corner(a), corner(b), face(s * 1.18, b), None, None, None);
        }
    }
    m.sheet(COATED, DARK, &face, -0.036, 2.78, 0.036, 3.63, None);
    m.box_(IRON, DARK, [0., 0.905, d * 9.392], [0.902, 0.527, 0.033]);
    m.box_(COATED, GREY, [0., 3.652, d * (nose(3.652) + 0.019)], [2.391, 0.052, 0.124]);
    m.box_(RUBBERY, DARK, [0., 3.615, d * (nose(3.615) + 0.016)], [2.345, 0.022, 0.058]);
    m.box_(STEEL, CAST, [0., 1.275, d * 9.438], [2.32, 0.061, 0.142]);
    m.box_(COATED, RED, [0., 2.55, d * (nose(2.55) + 0.03)], [0.327, 0.28, 0.130]);
    lamp(shell, [0., 2.555, d * (nose(2.55) + 0.098)], d, 0.115, lit, rgb(0xfff3dc));
    // 배장기의 경사진 판과 하단 볼트 자리
    m.quad(IRON, CAST, [-1.14, 0.45, d * 9.25], [1.14, 0.45, d * 9.25], [1.24, 0.108, d * 9.62], [-1.24, 0.108, d * 9.62], None, None, None);
    m.box_(IRON, GRIME, [0., 0.104, d * 9.602], [2.47, 0.039, 0.095]);
    m.box_(IRON, DARK, [0., 0.515, d * 8.41], [2.91, 0.13, 1.275]);
    let number = label(0., 0., 256., 96.);
    if shell.near {
        shell.text.sticker(COATED, number, &|x, y| [d * x, y, d * 9.388], 0., 1.642, 0.61, 0.224);
        shell.text.sticker(COATED, label(256., 0., 256., 96.), &|x, y| [d * x, y, d * 9.388], 0., 2.095, 1.23, 0.405);
        driver(shell, d);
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
        m.ring_with(RUBBERY, DARK, &face, sx(0.607), 3.205, 1.146, 0.85, 0.002, 0.041, &glazing, 0.018, 2.);
        shell.pane().sheet(COATED, PANE, &glazing, sx(0.06), 2.81, sx(1.15), 3.60, None);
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
        m.ring_with(RUBBERY, DARK, &wall, 7.445, 2.965, 0.67, 0.63, 0.001, 0.041, &|z, y| [sx(1.472), y, d * z], 0.056, 3.);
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
        for x in [0.848, 1.059] {
            m.rod(IRON, CAST, [sx(x), 0.962, d * 9.416], [sx(x), 0.962, d * 9.541], 0.097, 12., 0.084, true);
            m.rod(RUBBERY, DARK, [sx(x), 0.962, d * 9.541], [sx(x), 0.962, d * 9.55], 0.065, 12., 0.065, true);
        }
        for x in [0.242, 0.682, 1.038] {
            m.rod(STEEL, GREY, [sx(x), 1.275, d * 9.507], [sx(x), 1.275, d * 9.524], 0.024, 6., 0.024, true);
        }
        let handle = |y| [sx(1.265), y, d * 9.212];
        m.tube(STEEL, GREY, &[handle(1.736), [sx(1.292), 1.761, d * 9.239], [sx(1.292), 2.012, d * 9.239], handle(2.037)], 0.011, 7., false);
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
        for y in [0.39, 0.715, 1.029] {
            m.box_(STEEL, CAST, [sx(1.434), y, d * 6.49], [0.195, 0.037, 0.48]);
        }
        m.box_(STEEL, GREY, [sx(1.547), 2.088, d * 6.71], [0.056, 0.04, 0.133]);
        m.box_(PAINT, RED, [sx(1.509), 3.314, d * 7.392], [0.064, 0.032, 1.022]);
        m.box_(STEEL, GRIME, [sx(1.534), 1.313, d * 6.495], [0.044, 0.125, 0.645]);
        for z in [0.675, 2.89, 5.56] {
            m.box_(IRON, rgb(0xc7c8c1), [sx(1.502), 2.276, d * z], [0.004, 1.942, 0.006]);
            m.box_(IRON, DARK, [sx(1.506), 1.207, d * z], [0.013, 0.123, 0.08]);
        }
        // 축과 두 갈래 암이 따로 보이는 유리 닦개.
        m.rod(STEEL, CAST, [sx(0.882), 2.692, d * nose(2.692)], [sx(0.882), 2.692, d * (nose(2.692) + 0.045)], 0.031, 9., 0.031, true);
    }
    coupling(shell, d, 9.79, true);
}

fn locomotive(near: bool, lights: Lights) -> Shapes {
    let shell = Shell { lights, ..Shell::new(near) };
    if !lights.cab {
        shell.body.surface.set(Some(unlit));
    }
    let m = &shell.body;
    let half = 9.38 - (3.86 - 2.38) * 0.61;
    m.box_(IRON, CAST, [0., 1.221, 0.], [2.95, 0.14, 15.15]);
    m.sheet(IRON, GREY, &top_at(3.86), -1.21, -half, 1.21, half, None);
    // 하단 파란 치마판을 양끝의 배장기까지 잇는다.
    for d in SIDES {
        cab(&shell, d);
        for x in SIDES {
            m.box_(IRON, DARK, [x * 1.391, 1.035, d * 3.39], [0.206, 0.104, 6.83]);
            m.box_(COATED, GREY, [x * 0.935, 3.897, d * 4.71], [0.18, 0.074, 4.08]);
            for a in SIDES {
                let u = x * (0.45 + a * 0.067);
                m.rod(IRON, DARK, [u, 3.954, d * 7.48], [u, 3.954, d * 7.969], 0.031, 10., 0.059, true);
            }
            m.box_(IRON, CAST, [x * 0.45, 3.892, d * 7.646], [0.232, 0.065, 0.076]);
        }
    }
    equipment(&shell, 2.31);
    if near {
        for s in SIDES {
            let side = |u, y| [s * 1.509, y, -s * u];
            shell.text.sticker(COATED, label(256., 0., 256., 96.), &side, 0., 2.343, 2.125, 0.736);
            shell.text.sticker(COATED, label(0., 0., 256., 96.), &side, 0., 1.925, 0.371, 0.139);
        }
    }
    for (z, w) in [(-2.31, 1.05), (0., 2.81), (2.31, 1.05)] {
        m.box_(IRON, CAST, [0., 3.935, z], [1.36, 0.149, w]);
        if near {
            for k in 0..11 {
                let a = (k as f64 - 5.) * w * 0.085 + z;
                m.box_(STEEL, GREY, [0., 4.018, a], [1.28, 0.018, 0.031]);
            }
        }
    }
    // 앞쪽 집전기는 접고 뒤쪽만 전차선에 닿게 한다.
    if near {
        for s in SIDES {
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
    } else {
        m.rod(IRON, DARK, [0., 3.95, 5.72], [0., 4.28, 4.45], 0.051, 6., 0.045, true);
        m.rod(IRON, DARK, [0., 4.28, 4.45], [0., 4.57, 5.56], 0.043, 6., 0.038, true);
        m.box_(IRON, DARK, [0., 4.58, 5.56], [1.42, 0.039, 0.08]);
    }
    m.box_(IRON, CAST, [0., 4.042, -5.24], [1.09, 0.088, 1.71]);
    for s in SIDES {
        m.rod(IRON, DARK, [s * 0.22, 4.05, -5.88], [s * 0.04, 4.186, -4.12], 0.033, 8., 0.04, true);
        m.rod(STEEL, DARK, [s * 0.04, 4.186, -4.12], [s * 0.23, 4.285, -5.56], 0.025, 8., 0.022, true);
        m.box_(STEEL, DARK, [0., 4.31, -5.56 + s * 0.14], [1.46, 0.031, 0.055]);
        m.box_(STEEL, GREY, [s * 0.22, 4.29, -5.56], [0.053, 0.033, 0.36]);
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
    shell.pack()
}

/// 차체와 지붕의 둥근 접합부. 윗면은 중앙으로 갈수록 완만해진다.
fn crown(m: &CoachMesh, end: f64, x: f64) {
    let arc = [[x, 3.24], [x - 0.013, 3.361], [x - 0.052, 3.461], [x - 0.13, 3.537], [x - 0.268, 3.598], [0.78, 3.668], [0., 3.693]];
    for s in SIDES {
        let row = |z| arc.map(|[u, y]| [u * s, y, z]);
        m.loft(COATED, rgb(0xcacac6), &row(-end), &row(end), false);
        for d in SIDES {
            let mut cap = vec![[0., 3.24]];
            cap.extend(arc.map(|[u, y]| [u * s, y]));
            m.fill(COATED, IVORY, &flat_at(d * end), &cap);
        }
        m.box_(STEEL, GREY, [s * (x + 0.008), 3.35, 0.], [0.028, 0.052, 2. * end]);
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

/// 유리 자리에는 판을 대지 않고 외판과 내장 사이를 고무 테두리로 잇는다.
fn side_window(shell: &Shell, s: f64, z: f64, y: f64, w: f64, h: f64, matte: bool) {
    let m = &shell.body;
    let face = side_at(1.60 * s);
    let r = if matte { 0.09 } else { 0.056 };
    if shell.near {
        let seat = side_at(1.548 * s);
        m.ring_with(RUBBERY, DARK, &face, z, y, w, h, 0.002, 0.036, &seat, r, 4.);
        m.ring_with(STEEL, CAST, &side_at(1.609 * s), z, y, w - 0.008, h - 0.008, r, 0.011, &face, r - 0.008, 4.);
        m.ring_with(indoor(0.35), GREY, &seat, z, y, w - 0.072, h - 0.072, r, 0.015, &side_at(s * 1.487), r - 0.016, 4.);
        if matte {
            m.round(COATED, GREY, &seat, z, y, w - 0.067, h - 0.067, r, 4.);
        } else {
            shell.window.round(COATED, PANE, &seat, z, y, w - 0.067, h - 0.067, r, 4.);
        }
    } else {
        m.sheet(RUBBERY, DARK, &face, z - w / 2., y - h / 2., z + w / 2., y + h / 2., None);
        m.round(
            if matte { COATED } else { finish(0.09, 0., 1., 30.) },
            if matte { GREY } else { rgb(0x556063) },
            &side_at(1.609 * s),
            z,
            y,
            w - 0.087,
            h - 0.087,
            r,
            2.,
        );
    }
}

fn coach_side(shell: &Shell, s: f64) {
    let m = &shell.body;
    let side = side_at(s * 1.60);
    let stripe = |c, z0, z1, y0, y1| m.sheet(PAINT, c, &side, z0, y0, z1, y1, None);
    let lower = |slope: f64, c, z0, z1| {
        let wall = |z, y| [s * (1.6 - slope * (1.89 - y)), y, z];
        m.sheet(PAINT, c, &wall, z0, 1.014, z1, 1.89, None);
    };
    lower(0.046, IVORY, -10.51, 10.51);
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
        stripe(IVORY, e * 10.51, e * 10.546, 0.51, 1.89);
        stripe(IVORY, e * 11.394, e * END, 0.51, 1.89);
        m.ring_with(RUBBERY, DARK, &side, z, 1.775, 0.848, 2.53, 0.003, 0.025, &side_at(s * 1.477), 0.023, 2.);
        m.box_(STEEL, CAST, [s * 1.57, 0.483, z], [0.162, 0.055, 0.835]);
        if shell.near {
            m.box_(STEEL, GREY, [s * 1.613, 3.043, z], [0.044, 0.041, 0.934]);
            m.rod(IRON, DARK, [s * 1.599, 3.156, z], [s * 1.64, 3.156, z], 0.052, 12., 0.042, true);
            m.rod(COATED, rgb(0xb76821), [s * 1.64, 3.156, z], [s * 1.65, 3.156, z], 0.033, 12., 0.028, true);
            m.tube(
                STEEL,
                GREY,
                &[[s * 1.61, 1.332, e * 11.445], [s * 1.655, 1.37, e * 11.445], [s * 1.655, 2.51, e * 11.445], [s * 1.61, 2.55, e * 11.445]],
                0.013,
                8.,
                false,
            );
        }
    }
    if !shell.near {
        return;
    }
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
    let face = side_at(s * 1.609);
    let seam = |f, c, a, b, y0, y1| m.sheet(f, c, &face, z + a, y0, z + b, y1, None);
    seam(STEEL, rgb(0xbfc1c0), -0.41, 0.41, 0.517, 1.89);
    seam(PAINT, BLUE, -0.41, 0.41, 1.89, 1.968);
    seam(PAINT, BLUE, -0.41, 0.41, 2.713, 3.03);
    for k in SIDES {
        seam(PAINT, BLUE, k * 0.41, k * 0.238, 1.968, 2.713);
        m.box_(RUBBERY, DARK, [s * 1.583, 1.773, z + k * 0.407], [0.059, 2.514, 0.01]);
    }
    m.ring_with(RUBBERY, DARK, &face, z, 2.3405, 0.476, 0.745, 0.003, 0.038, &side_at(s * 1.569), 0.074, 3.);
    shell.pane().round(COATED, PANE, &side_at(s * 1.569), z, 2.3405, 0.412, 0.68, 0.076, 3.);
    if !shell.near {
        return;
    }
    let h = z + end * 0.255;
    m.box_(IRON, CAST, [s * 1.615, 1.564, h], [0.018, 0.233, 0.166]);
    m.box_(STEEL, GREY, [s * 1.629, 1.564, h], [0.015, 0.208, 0.14]);
    m.box_(STEEL, DARK, [s * 1.638, 1.564, h - end * 0.041], [0.005, 0.144, 0.024]);
    m.box_(STEEL, IVORY, [s * 1.612, 1.605, z], [0.006, 0.149, 0.149]);
    let seats = label(if end < 0. { 0. } else { 256. }, 176., 256., 80.);
    shell.text.sticker(COATED, seats, &|u, y| [s * 1.616, y, z - s * u], 0., 1.773, 0.277, 0.091);
}
fn leaf(near: bool, s: f64, end: f64) -> Shapes {
    let shell = Shell::new(near);
    door(&shell, s, end);
    shell.pack()
}

/// 끝벽만 바꿔 객차 여섯 칸이 객실 메시를 공유한다.
fn gangway(shell: &Shell, d: f64, end: f64, width: f64, exposed: bool) {
    let m = &shell.body;
    let face = |p: f64| flat_at(d * (end + p));
    let wall = face(0.);
    m.sheet(COATED, IVORY, &wall, -width, 3.071, width, 3.24, None);
    m.sheet(COATED, IVORY, &wall, -width, 1.04, width, 1.181, None);
    for s in SIDES {
        m.sheet(COATED, IVORY, &wall, s * 0.48, 1.181, s * width, 3.071, None);
        m.fill(COATED, IVORY, &wall, &[[s * (width - 0.27), 1.04], [s * width, 1.04], [s * (width - 0.116), 0.53], [s * (width - 0.227), 0.53]]);
        if exposed {
            lamp(shell, [s * (width - 0.132), 3.137, d * end], d, 0.047, shell.lights.tail.then_some(TAIL), rgb(0xef331c));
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
        m.round(STEEL, rgb(0xbebebb), &face(-0.055), 0., 2.134, 0.847, 1.814, 0.132, 4.);
        m.round(RUBBERY, DARK, &face(-0.05), 0., 2.465, 0.452, 0.769, 0.094, 4.);
        m.round(COATED, PANE, &face(-0.045), 0., 2.465, 0.398, 0.718, 0.088, 4.);
        m.box_(STEEL, CAST, [0., 1.233, d * (end - 0.019)], [0.694, 0.067, 0.093]);
        if shell.near {
            for s in SIDES {
                for k in 0..7 {
                    m.box_(STEEL, CAST, [s * 0.49, 1.36 + 0.254 * k as f64, d * (end + 0.071)], [0.071, 0.054, 0.031]);
                }
            }
            m.box_(STEEL, CAST, [-0.317, 2.014, d * (end - 0.026)], [0.037, 0.187, 0.063]);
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
        m.sheet(RUBBERY, DARK, &face(-0.021), -0.502, 1.147, 0.502, 3.09, None);
    }
    coupling(shell, d, end + 0.235, false);
}

fn end_wall(near: bool, tail: bool, lights: Lights) -> Shapes {
    let shell = Shell { lights, ..Shell::new(near) };
    gangway(&shell, 1., END, 1.6, tail);
    shell.pack()
}

fn vestibule(m: &CoachMesh, d: f64) {
    // 옆문 안쪽 3단 발판. 문 마디를 움직이면 실제로 드러나는 공간이다.
    m.box_(indoor(0.41), rgb(0x889693), [0., 1.148, d * 10.946], [1.525, 0.094, 1.112]);
    for s in SIDES {
        for k in 0..3 {
            let h = 0.548 + k as f64 * 0.216;
            let x = s * (1.436 - k as f64 * 0.269);
            m.box_(indoor(0.44), rgb(0x77858b), [x, h + 0.109, d * DOOR], [0.27, 0.214, 0.872]);
            m.box_(STEEL, rgb(0xd6c794), [x + s * 0.118, h + 0.216, d * DOOR], [0.045, 0.021, 0.869]);
        }
        for z in [DOOR - 0.47, DOOR + 0.47] {
            m.box_(indoor(0.38), rgb(0xbabec3), [s * 1.154, 1.812, z * d], [0.79, 2.54, 0.059]);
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

fn saloon(m: &CoachMesh, information: bool) {
    let blue = rgb(0x263669);
    let ivory = rgb(0xe3dcc8);
    m.box_(indoor(0.39), rgb(0x6c8684), [0., 1.131, 0.], [3.024, 0.128, 20.98]);
    m.box_(indoor(0.47), ivory, [0., 3.156, 0.], [3.122, 0.096, 20.98]);

    // 좁은 측창은 화장실 쪽에만 있다. 통로를 남기고 양쪽에 칸막이를 둔다.
    for s in SIDES {
        let x = s * 0.438;
        let steel = indoor(0.39);
        m.box_(steel, ivory, [x, 2.154, -9.083], [0.057, 1.918, 2.627]);
        m.box_(steel, GREY, [x - s * 0.038, 2.142, -9.207], [0.029, 1.839, 0.731]);
        m.box_(steel, CAST, [x - s * 0.076, 2.016, -8.93], [0.057, 0.192, 0.038]);
        m.rod(steel, PANE, [x - s * 0.049, 2.458, -9.207], [x - s * 0.061, 2.458, -9.207], 0.119, 16., 0.119, true);
        m.box_(steel, ivory, [s * 0.961, 2.156, -10.389], [1.062, 1.924, 0.036]);
        // 양 끝 창가의 콘센트 위치는 동형 개조차를 가정했다.
        for z in [-7.254, 9.927] {
            m.box_(steel, IVORY, [s * 1.421, 1.897, z], [0.031, 0.101, 0.191]);
            for u in [-0.043, 0.043] {
                m.rod(steel, CAST, [s * 1.398, 1.897, z + u], [s * 1.409, 1.897, z + u], 0.032, 10., 0.032, true);
            }
        }
    }

    for z in [-7.716_f64, 10.43] {
        let sign = |x, y| [x, y, z - z.signum() * 0.136];
        m.box_(indoor(0.29), DARK, [0., 2.905, z - z.signum() * 0.091], [0.596, 0.184, 0.081]);
        let f = if information { finish(0.35, 0., 1.14, 4.) } else { RUBBERY };
        m.sheet(f, if information { rgb(0x183f51) } else { DARK }, &sign, -0.272, 2.831, 0.272, 2.979, None);
        if information {
            let line = |x, y| [x, y, z - z.signum() * 0.139];
            m.sheet(f, rgb(0x8fc8dc), &line, -0.223, 2.899, 0.221, 2.91, None);
            for k in 0..7 {
                m.round(f, if k == 2 { rgb(0xfab148) } else { IVORY }, &line, (k as f64 - 3.) * 0.074, 2.905, 0.032, 0.032, 0.016, 3.);
            }
        }
        m.box_(indoor(0.43), ivory, [0., 2.182, z], [3.087, 1.989, 0.058]);
        m.box_(indoor(0.38), GREY, [0., 2.159, z], [0.807, 1.918, 0.11]);
        m.box_(indoor(0.19), PANE, [0., 2.417, z], [0.485, 0.698, 0.121]);
    }
    for s in SIDES {
        vestibule(m, s);
        m.box_(indoor(0.42), ivory, [s * 1.486, 1.585, 1.348], [0.102, 0.785, 18.10]);
        m.box_(indoor(0.42), ivory, [s * 1.49, 2.96, 1.348], [0.095, 0.375, 18.10]);
        m.box_(indoor(0.42), GREY, [s * 1.162, 2.796, 1.348], [0.599, 0.054, 18.10]);
        m.box_(indoor(0.43), RED, [s * 0.866, 2.831, 1.348], [0.027, 0.039, 18.10]);
        for k in 0..9 {
            let z = FIRST + k as f64 * PITCH;
            m.box_(indoor(1.91), IVORY, [s * 0.768, 3.104, z], [0.137, 0.021, 1.781]);
            m.box_(indoor(0.27), CAST, [s * 0.306, 3.101, z], [0.178, 0.019, 0.678]);
            for d in SIDES {
                m.box_(indoor(0.44), rgb(0xb7a98e), [s * 1.434, 2.368, z + d * 0.783], [0.06, 0.778, 0.128]);
            }
            if (k + (s > 0.) as usize) % 4 == 1 {
                m.housing(indoor(0.29), if k == 1 { BLUE } else { CAST }, [s * 1.133, 2.941, z], [0.389, 0.225, 0.526], 0.043, 'z', 2.);
                m.box_(indoor(0.35), GRIME, [s * 0.935, 2.94, z], [0.021, 0.214, 0.057]);
            }
        }
        for row in 0..18 {
            let z = FIRST - PITCH * 0.25 + row as f64 * 0.965;
            for (col, x) in [0.558, 1.113].into_iter().enumerate() {
                let at = [s * x, FLOOR, z];
                parts::seat(m, at, -1., blue, 0.531);
                m.tube(
                    IRON,
                    DARK,
                    &[
                        [s * x - 0.10, 2.37, z + 0.38],
                        [s * x - 0.066, 2.418, z + 0.38],
                        [s * x + 0.066, 2.418, z + 0.38],
                        [s * x + 0.1, 2.37, z + 0.38],
                    ],
                    0.012,
                    6.,
                    false,
                );
                // 2+2 배치에서 창가와 통로를 번갈아 비운다.
                let i = (row * 3 + col * 5 + if s > 0. { 4 } else { 0 }) % 11;
                if i < 2 {
                    parts::passenger(m, at, -1., if i == 0 { rgb(0x506076) } else { rgb(0x8b554a) }, DARK);
                }
            }
        }
    }
}

fn coach(near: bool, lights: Lights) -> Shapes {
    let shell = Shell { lights, ..Shell::new(near) };
    if !lights.saloon {
        shell.body.surface.set(Some(unlit));
    }
    crown(&shell.body, END, 1.6);
    for s in SIDES {
        coach_side(&shell, s);
    }
    for z in [-4.673, 1.346, 7.365] {
        cooler(&shell, z, 4.385);
    }
    gangway(&shell, -1., END, 1.6, false);
    shell.body.box_(IRON, CAST, [0., 1.025, 0.], [3.093, 0.128, 20.98]);
    equipment(&shell, 5.853);
    if near {
        saloon(&shell.body, lights.information);
    }
    shell.pack()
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
    use super::rig::{CarPlan, Curve, Floor, Joint, Motion, Part, Proof, Room, Screen, Signal, guess, source};
    use super::*;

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
                    }
                }
                Motion::Slide(v) => assert!(v.iter().all(|u| u.is_finite()) && v.iter().any(|u| *u != 0.)),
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
                for t in [0., 0.25, 0.5, 0.75, 1.] {
                    let e = j.at(t).elements;
                    let [u, v, w] = [-s * 0.096, 0.823, -d * 0.823 * 0.61];
                    let [x, y, z] = [0, 1, 2].map(|k| e[k] * u + e[k + 4] * v + e[k + 8] * w + e[k + 12]);
                    assert!(x * s > 0. && x.abs() < 1.18 && (2.78..3.63).contains(&y));
                    assert!((z - closed[14] + d * 0.61 * (y - closed[13])).abs() < 1e-7);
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
    }
}
