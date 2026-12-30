//! ITX-마음 전기 동차 220000호대. 네 량 한 편성. 레일 위가 y=0, 운전실 쪽이 -z.
//! 수치는 한국철도공사 차량 소개, 편성 안내도 및 공개 제원의 교집합을 우선했다.
//! 차체 단면과 기기 배치는 사진에 맞춰 복원한 근삿값이며 제작사 도면은 아니다.
use super::parts::*;
use super::rig::{self, Cab, CarPlan, Floor, Joint, Motion, Part, Room, Screen, Signal, Spec, guess, source};
use super::{BODY, Car, Detail, Draw, Euler, Mat, Material, Matrix4, Model, Shape, Shapes, Side, Surfaces, mat, posed, signs, v3};
use crate::js;
use crate::operators::{Operator, Slot, paint};
use crate::train::geometry::{CoachMesh, Finish, SIDES, V, flat_at, linear, mix, side_at, top_at};
use crate::train::intercity::{cross, minus, normalize};
use crate::train::util::rgb;

const KORAIL: &str = "https://info.korail.com/info/contents.do?key=2732";
const ENG: &str = "https://info.korail.com/infoeng/contents.do?key=2811";
const PUBLIC: &str = "ITX-마음/차량 공개 제원표, 220000호대";
const HALF: f64 = 1.575;
const FLOOR: f64 = 1.16;
const ROOF: f64 = 3.85;
const JOIN: f64 = -8.62;
const WHEEL: f64 = 0.86;
const AXLES: f64 = 2.50;
const DOOR: f64 = 0.94;
const PITCH: f64 = 0.98;
const ROWS: [usize; 4] = [14, 19, 18, 16];
const FIRST: [f64; 4] = [-6.56, -8.78, -8.29, -6.56];
// 공식 전장 96.7 m, 차량 길이 24.6 m를 양 선두차에 적용해 중간차 연결면 거리를 역산.
pub(super) const LENGTHS: [f64; 4] = [24.6, 23.75, 23.75, 24.6];

const fn plan(i: usize, name: &'static str) -> CarPlan {
    let half = LENGTHS[i] * 0.5;
    let motor = i == 1 || i == 2;
    CarPlan {
        name,
        faces: [-half, half],
        // 앞머리 돌출 때문에 선두차의 두 회전 중심은 대칭이 아니다.
        bogies: if motor { [-8.42, 8.42] } else { [-7.79, 8.68] },
        shared: [false; 2],
        driven: if motor { 4 } else { 0 },
        floor: FLOOR,
        turned: i >= 2,
    }
}

const SPEC: Spec = Spec {
    name: "ITX-마음 220000호대",
    cars: &[plan(0, "Tc1"), plan(1, "M′1"), plan(2, "M′2"), plan(3, "Tc2")],
    width: source(2. * HALF, KORAIL),
    height: source(ROOF, PUBLIC),
    axle_base: guess(AXLES, "측면 대차 사진의 차륜 약 2.9배"),
    wheel: guess(WHEEL, "유사 150 km/h급 간선 전기 동차의 차륜 신품"),
    weight: source(205., KORAIL),
    seats: source(264, KORAIL),
    top_speed: source(150., ENG),
    power: source(2680. * 0.745699872, KORAIL),
    traction: guess(
        &[
            [0., 145.],
            [40., 145.],
            [48., 144.],
            [55., 126.],
            [65., 107.],
            [75., 92.],
            [90., 77.],
            [105., 66.],
            [120., 58.],
            [135., 51.],
            [150., 45.5],
        ],
        "공차 205 t × 기동가속도에 주행저항 가산, 고속은 공칭 출력의 약 96%",
    ),
    braking: guess(
        &[[0., 0.78], [15., 0.83], [90., 0.83], [120., 0.81], [150., 0.79]],
        "상용 3 km/h/s 기준으로 저속 전공 전환과 고속 감쇄 추정",
    ),
    start_acceleration: source(2.5 / 3.6, PUBLIC),
    emergency_deceleration: source(4. / 3.6, PUBLIC),
    electric_brake: source("회생 제동과 전기 지령식 공기 제동 병용", PUBLIC),
    supply: source("교류 25 kV 60 Hz", PUBLIC),
    signals: source(&[Signal::Ats, Signal::Atp], PUBLIC),
    pantographs: guess(2, "중간차 지붕 애자와 집전판 사진, 한 틀 상승"),
};

const fn display(name: &'static str, x: f64, w: f64) -> Screen {
    let a = x - w * 0.5;
    let b = x + w * 0.5;
    Screen {
        name,
        corners: [[a, 2.245, -10.608], [b, 2.245, -10.608], [b, 2.025, -10.528], [a, 2.025, -10.528]],
    }
}

const CAB: Cab = Cab {
    eyes: [[-0.48, 2.532, -9.72], [0., 2.532, -9.72]],
    screens: &[
        display("기기 상태", -0.933, 0.269),
        display("열차 종합 정보", -0.613, 0.306),
        display("속도·차상 신호", -0.271, 0.312),
        display("차내 감시", 0.489, 0.292),
    ],
    floor: FLOOR,
    proof: rig::Proof::Guess("2024.9 운전실 사진의 계기 배열. 화면 용도 일부, 창과 운전대 간 거리·시점은 추정"),
};
const fn floor(x: f64, z0: f64, z1: f64) -> Floor {
    Floor {
        x: [-x, x],
        z: [z0, z1],
        y: [FLOOR; 2],
    }
}
const fn walkway(i: usize) -> [Floor; 4] {
    let end = LENGTHS[i] * 0.5;
    let d = door(i);
    let a = if cab(i) { -9.42 } else { -end };
    let b = end;
    let vestibule = if d > 0. { d - 0.59 } else { -end + 0.29 };
    [
        floor(0.256, a, b),
        floor(0.414, vestibule, d + 0.60),
        floor(1.50, d - 0.444, d + 0.444),
        floor(0.423, if d > 0. { d + 0.54 } else { 9.64 }, end),
    ]
}
const ROOMS: [Room; 4] = [
    Room {
        car: 0,
        floors: &walkway(0),
    },
    Room {
        car: 1,
        floors: &walkway(1),
    },
    Room {
        car: 2,
        floors: &walkway(2),
    },
    Room {
        car: 3,
        floors: &walkway(3),
    },
];
pub const RIG: rig::Rig = rig::Rig {
    spec: &SPEC,
    cab: Some(&CAB),
    rooms: &ROOMS,
};

/// 앞유리 위 표지등과 양쪽의 가느다란 전조등을 각각 켤 수 있다.
/// 편성 양 끝의 방향은 공용 차체 재질이 판정한다.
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

fn supply(m: &CoachMesh, on: bool) {
    fn unlit(f: Finish) -> Finish {
        let [rough, metal, _, part] = f.v;
        if part == 30. {
            finish(0.12, 0., 0., 0.)
        } else if part == 1. || part == 35. {
            finish(rough, metal, 0., 0.)
        } else {
            f
        }
    }
    m.surface.set(if on { None } else { Some(unlit) });
}
const RED: f64 = rgb(0xd5233f);
const LIP: f64 = rgb(0xe1e2df);
const NAVY: f64 = rgb(0x344053);
const MASK: f64 = rgb(0x3a4251);
const SEAL: f64 = rgb(0x151721);
const GLASS_TINT: f64 = rgb(0x334655);
const ALLOY: f64 = rgb(0x9da4af);
const OIL: f64 = rgb(0x343234);
const RUST: f64 = rgb(0x6f4c35);
const FRAME: f64 = rgb(0x4c5056);
const PANE: Mat = mat("maeum glass");
const CAB_PANE: Mat = mat("maeum windshield");
const LABEL: Mat = mat("maeum numbers");
const PAINT: Finish = finish(0.245, 0.164, 0., 0.);
const GLINT: Finish = finish(0.082, 0.15, 0., 0.);
/// 무궁화의 창에서 유리의 투과율만큼 키운 추정이다.
const DISTANT: Finish = far_pane(0.75, 0.023, 0.85, 30.);
/// 먼 운전실의 유리. 객실만큼 밝지 않고 어두운 내장만 옅게 비친다.
const DISTANT_CAB: Finish = finish(0.12, 0., 0.85, 35.);
const TRIM: Finish = indoor(0.43);
// 운전실 창 안으로 보이는 그늘진 칸막이. 전면 유리와 차광막, 계기 조도는 별도로 유지한다.
const CAB_LINING: Finish = indoor(0.135);
const CAB_WALL: f64 = rgb(0x777d80);
const CAB_BACK: f64 = -7.361;
const SILVER_Y: f64 = 1.566;
const RED_Y: f64 = 1.69;
const SILL: f64 = 1.86;
const HEAD: f64 = 2.83;
const COVE: f64 = 3.32;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Range {
    Near,
    Mid,
    Far,
}
use Range::{Far, Mid, Near};

fn mesh() -> CoachMesh {
    CoachMesh::new(false, false, false)
}
const fn cab(i: usize) -> bool {
    i == 0 || i == 3
}
const fn end(i: usize) -> f64 {
    LENGTHS[i] * 0.5 - 0.255
}
const fn start(i: usize) -> f64 {
    if cab(i) { JOIN } else { -end(i) }
}
const fn door(i: usize) -> f64 {
    let d = end(i) - 1.024;
    if i == 1 { -d } else { d }
}
fn row(i: usize, j: usize) -> f64 {
    FIRST[i] + PITCH * j as f64
}
fn pair(i: usize, j: usize, s: f64) -> bool {
    !((i == 1 && j == 0 && s > 0.) || (i == 3 && j + 1 == ROWS[i] && s < 0.))
}
fn windows(i: usize) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    let mut j = 0;
    while j < ROWS[i] {
        let single = i == 1 && j == 0;
        let w = if single { 0.389 } else { 0.81 };
        let c = row(i, j) + if single { 0. } else { 0.5 * PITCH };
        out.push([c - w, c + w]);
        j += if single { 1 } else { 2 };
    }
    out
}

// 수평 단면: 높이, 반폭, 전단 z, 짙은 회색과 적색 경계 및 유리 바깥선(1=측면).
// 하부 연결기 덮개는 수직에 가깝고, 앞유리부터 지붕까지 경사가 점차 커진다.
const LINES: &[[f64; 5]] = &[
    [0.46, 1.187, -11.92, 0.279, 0.],
    [0.53, 1.311, -12.099, 0.264, 0.],
    [0.66, 1.411, -12.205, 0.252, 0.],
    [0.87, 1.49, -12.264, 0.242, 0.],
    [1.16, 1.54, -12.261, 0.234, 0.],
    [1.414, 1.566, -12.204, 0.231, 0.],
    [1.60, HALF, -12.109, 0.237, 0.],
    [1.78, HALF, -11.977, 0.261, 0.],
    [1.94, HALF, -11.841, 0.297, 0.],
    [2.134, HALF, -11.66, 0.35, 0.],
    [2.23, HALF, -11.57, 0.407, 0.26],
    [2.281, HALF, -11.52, 0.486, 0.368],
    [2.384, HALF, -11.415, 0.632, 0.463],
    [2.49, HALF, -11.30, 0.738, 0.51],
    [2.616, HALF, -11.16, 0.783, 0.53],
    [3.13, HALF, -10.555, 0.85, 0.55],
    [3.24, HALF, -10.41, 0.873, 0.54],
    [3.32, HALF, -10.30, 0.884, 0.499],
    [3.39, 1.565, -10.187, 0.90, 0.42],
    [3.446, 1.553, -10.089, 0.925, 0.295],
    [3.49, 1.538, -9.994, 0.939, 0.],
    [3.61, 1.486, -9.731, 0.969, 0.],
    [3.706, 1.38, -9.488, 0.984, 0.],
    [3.79, 1.193, -9.202, 0.991, 0.],
    [3.832, 0.879, -8.972, 0.997, 0.],
    [ROOF, 0.001, JOIN - 0.01, 0.999, 0.],
];
fn section(y: f64) -> [f64; 5] {
    let idx = LINES.partition_point(|r| r[0] < y).clamp(1, LINES.len() - 1);
    let a = LINES[idx - 1];
    let b = LINES[idx];
    std::array::from_fn(|k| mix(a[k], b[k], (y - a[0]) / (b[0] - a[0])))
}
// 스테인리스 껍질의 큰 모서리 반경과 덮개 평탄부를 서로 다르게 굽힌다.
fn front(s: f64, u: f64, y: f64, d: f64) -> V {
    let [_, w, z, ..] = section(y);
    let a = u * js::PI * 0.5;
    let t = 1. - js::cos(a).max(0.).powf(0.58);
    [s * (w + d) * js::sin(a), y, mix(z, JOIN, t * t) - d * js::cos(a)]
}

// 차체 단면을 따라 만든 비대칭 창틀. 옆 쐐기창은 평면 그림이 아니라 양쪽에 구멍을 내고
// 외판 → 몰딩 → 유리 → 내장재를 잇는다. 사진에서 가려지는 턱의 두께는 추정값이다.
const GASKET: f64 = 0.061;
const CAB_OPACITY: f64 = 0.219;
const QUARTER: [[f64; 3]; 7] = [
    [2.49, -9.353, -8.769],
    [2.531, -9.337, -8.755],
    [2.616, -9.371, -8.683],
    [2.688, -9.327, -8.68],
    [3.048, -8.838, -8.68],
    [3.097, -8.767, -8.7],
    [3.13, -8.751, -8.693],
];
// 위의 front에서 u에 대응하는 z식을 풀어서 프레임부터 차체까지 이음매를 일치시킨다.
fn azimuth(y: f64, z: f64) -> f64 {
    let tip = section(y)[2];
    let q = ((z - tip) / (JOIN - tip)).clamp(0., 1.);
    (1. - q.sqrt()).powf(1. / 0.58).acos() * 2. / js::PI
}

// 앞유리 실링부터 쐐기창의 실내 테, 승무원문 내벽까지 이은 내피.
// 외판만 양면으로 보이던 앞모서리와 창 가장자리를 닫되 창 구멍은 그대로 둔다.
fn cab_liner(m: &CoachMesh, s: f64, rim: &[V]) {
    let n = rim.len() / 2;
    let mut rows = Vec::new();
    let mut add = |y: f64, i: usize| {
        let [_, w, _, _, u] = section(y);
        let mut lip = front(s, u - GASKET, y, 0.);
        lip[2] += 0.05;
        let edge = |[x, _, z]: V| [x, y, z];
        rows.push([
            lip,
            front(s, 0.64, y, -0.115),
            edge(rim[i]),
            edge(rim[2 * n - 1 - i]),
            [s * (w - 0.115), y, JOIN],
        ]);
    };
    let lower = &LINES[11..14];
    for r in lower {
        add(r[0], 0);
    }
    for (i, p) in rim[..n].iter().enumerate() {
        add(p[1], i);
    }
    for r in &LINES[15..19] {
        add(r[0], n - 1);
    }
    let panel = |rows: &[[V; 5]], a: usize, b: usize| {
        let grid = rows.iter().map(|r| r[a..=b].to_vec()).collect::<Vec<_>>();
        skin(m, CAB_LINING, CAB_WALL, &grid, |p| [s * HALF, p[1], p[2]]);
    };
    panel(&rows, 0, 2);
    panel(&rows, 3, 4);
    panel(&rows[..=lower.len()], 2, 3);
    panel(&rows[lower.len() + n - 1..], 2, 3);
}

fn quarter_window(m: &CoachMesh, g: &CoachMesh, s: f64) {
    let at = |y: f64, z: f64| front(s, azimuth(y, z), y, 0.);
    let seal = |[y, a, b]: [f64; 3], edge: usize, depth: f64, shrink: f64| {
        let y = mix(y, 2.733, shrink);
        let z = mix([a, b][edge], -8.956, shrink);
        let [x, h, d] = at(y, z);
        [x - s * depth, h, d]
    };
    for edge in 0..2 {
        let grid: Vec<Vec<V>> = QUARTER
            .iter()
            .map(|&[y, a, b]| {
                let origin = if edge == 0 { section(y)[3] } else { 1. };
                let limit = azimuth(y, [a, b][edge]);
                let n = if edge == 0 { 14 } else { 2 };
                (0..=n).map(|j| front(s, mix(origin, limit, j as f64 / n as f64), y, 0.)).collect()
            })
            .collect();
        skin(m, PAINT, RED, &grid, |p| [0., p[1], JOIN]);
    }
    // 유리는 삼각창 안에서 양쪽 테두리보다 24 mm 들어가 있다.
    for (k, pair) in QUARTER.windows(2).enumerate() {
        let [a, b] = [pair[0], pair[1]];
        if k == 0 || k == QUARTER.len() - 2 {
            m.quad(
                PAINT,
                RED,
                at(a[0], a[1]),
                at(a[0], a[2]),
                at(b[0], b[2]),
                at(b[0], b[1]),
                None,
                None,
                None,
            );
        } else {
            let panel = |r, e| seal(r, e, 0.024, 0.136);
            g.quad(
                GLINT,
                GLASS_TINT,
                panel(a, 0),
                panel(a, 1),
                panel(b, 1),
                panel(b, 0),
                None,
                None,
                None,
            );
        }
    }
    let ring = |depth: f64, shrink: f64| {
        let points = &QUARTER[1..6];
        points
            .iter()
            .map(|&r| seal(r, 0, depth, shrink))
            .chain(points.iter().rev().map(|&r| seal(r, 1, depth, shrink)))
            .collect::<Vec<_>>()
    };
    let outer = ring(0., 0.);
    let ridge = ring(-0.004, 0.044);
    let inner = ring(0.024, 0.136);
    let finish = ring(0.122, 0.095);
    for j in 0..outer.len() {
        let k = (j + 1) % outer.len();
        for (outside, inside, f, c) in [
            (&outer, &ridge, RUBBERY, SEAL),
            (&ridge, &inner, RUBBERY, rgb(0x1d2127)),
            (&inner, &finish, CAB_LINING, FRAME),
        ] {
            m.quad(f, c, outside[j], outside[k], inside[k], inside[j], None, None, None);
        }
    }
    m.tube(CAB_LINING, FRAME, &finish, 0.021, 7., true);
    cab_liner(m, s, &finish);
}

fn windscreen(m: &CoachMesh, g: &CoachMesh, s: f64) {
    let rows = &LINES[11..19];
    let at = |r: [f64; 5], t: f64, d: f64| {
        let [x, y, z] = front(s, (r[4] - GASKET) * t, r[0], 0.);
        [x, y, z + d]
    };
    let n = 18;
    let glass = rows
        .iter()
        .map(|&r| (0..=n).map(|k| at(r, k as f64 / n as f64, 0.014)).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    skin(g, GLINT, rgb(0x526975), &glass, |p| [0., p[1], JOIN]);
    // 바깥 고무 테에서는 유리까지 14 mm, 운전실 안쪽은 실링과 복합재 덮개가 받친다.
    let perimeter = |depth| {
        let mut p = (0..=n).map(|k| at(rows[0], k as f64 / n as f64, depth)).collect::<Vec<_>>();
        p.extend(rows[1..].iter().map(|&r| at(r, 1., depth)));
        p.extend((0..n).rev().map(|k| at(rows[rows.len() - 1], k as f64 / n as f64, depth)));
        p
    };
    let lip = perimeter(0.);
    let inside = perimeter(0.05);
    for j in 1..lip.len() {
        m.quad(RUBBERY, SEAL, lip[j - 1], lip[j], inside[j], inside[j - 1], None, None, None);
    }
    m.tube(RUBBERY, SEAL, &inside, 0.012, 7., false);
    // 상단 실링과 천장 사이의 턱. 차광막 위로 지붕 안쪽 도장이 보이지 않도록 잇는다.
    let header = |[x, _, _]: V| [x, 3.245, -10.103];
    for p in inside[inside.len() - n - 1..].windows(2) {
        m.quad(CAB_LINING, FRAME, p[0], p[1], header(p[1]), header(p[0]), None, None, None);
    }
    let rail = rows
        .iter()
        .map(|&r| {
            let [x, y, z] = at(r, 1., 0.067);
            [x + s * 0.047, y, z]
        })
        .collect::<Vec<V>>();
    // 정면에서 드러나는 안쪽 테두리는 검은 실링이다. 위쪽 차광막은 밝은 색을 유지한다.
    m.tube(RUBBERY, SEAL, &rail, 0.038, 8., false);
}

// 실차의 흰 띠는 연결기 덮개 옆에서 좁아지고 승무원문 앞까지 넓어진다.
// 앞치마를 외판 위 한 장으로 덧대면 돌출한 빨간 차체가 그 한가운데를 뚫는다.
// 아래턱에서 높이 1.78 m까지는 한 단면을 빨강 / 남회색 / 흰 띠로 나눈다.
const SKIRT_BOTTOM: [f64; 5] = [0.46, 0.53, 0.66, 0.87, 1.066];
const SKIRT_TOP: [f64; 5] = [1.096, 1.16, 1.414, 1.60, 1.78];
fn apron_point(s: f64, y: f64, fraction: f64) -> V {
    let [_, w, _, mask, _] = section(y);
    let u = mix(mask, 1., fraction);
    let mut p = front(s, u, y, 0.);
    // 차체 직선부 바닥 옆과 만나는 마지막 세로선은 같은 반폭을 쓴다.
    let q = ((fraction - 2. / 3.) * 3.).clamp(0., 1.);
    p[0] += s * (HALF - w) * q.powi(4) * ((y - 0.53) / 0.406).clamp(0., 1.);
    p
}
fn apron_edges(t: f64) -> [f64; 2] {
    let u = mix(0.747, 1., t);
    let phase = |a: f64| (1. - js::cos(a * js::PI * 0.5).max(0.).powf(0.58)).powi(2);
    let q = ((phase(u) - phase(0.747)) / (phase(1.) - phase(0.747))).clamp(0., 1.);
    [mix(SKIRT_BOTTOM[4], SILVER_Y, q), mix(SKIRT_TOP[0], RED_Y, q)]
}
fn apron(m: &CoachMesh, s: f64, n: usize) {
    let width = n / 3;
    let axis = |p: V| [0., p[1], JOIN];
    let face: Vec<Vec<V>> = SKIRT_BOTTOM
        .into_iter()
        .chain(SKIRT_TOP)
        .map(|y| (0..=2 * width).map(|k| apron_point(s, y, k as f64 / n as f64)).collect())
        .collect();
    skin(m, PAINT, RED, &face, axis);
    let side = |upper: bool| {
        let levels = if upper { SKIRT_TOP } else { SKIRT_BOTTOM };
        levels
            .into_iter()
            .enumerate()
            .map(|(row, level)| {
                (0..=width)
                    .map(|k| {
                        let t = k as f64 / width as f64;
                        let [silver, red] = apron_edges(t);
                        let y = if upper {
                            mix(red, 1.78, (level - SKIRT_TOP[0]) / (1.78 - SKIRT_TOP[0]))
                        } else if row == 4 {
                            silver
                        } else if row == 3 {
                            mix(level, 0.951, t)
                        } else {
                            level
                        };
                        apron_point(s, y, (2. + t) / 3.)
                    })
                    .collect()
            })
            .collect::<Vec<Vec<V>>>()
    };
    let bottom = side(false);
    let top = side(true);
    skin(m, PAINT, NAVY, &bottom, axis);
    skin(m, PAINT, LIP, &[bottom[4].clone(), top[0].clone()], axis);
    skin(m, PAINT, RED, &top, axis);
}

fn paint_face(m: &CoachMesh, g: &CoachMesh, s: f64, range: Range) {
    let around = |p: V| [0., p[1], JOIN];
    let n = match range {
        Near => 18,
        Mid => 9,
        Far => 3,
    };
    let band =
        |target: &CoachMesh, f: Finish, paint: f64, rows: &[[f64; 5]], lo: fn([f64; 5]) -> f64, hi: fn([f64; 5]) -> f64, steps: usize| {
            let grid: Vec<Vec<V>> = rows
                .iter()
                .map(|r| {
                    (0..=steps)
                        .map(|j| front(s, mix(lo(*r), hi(*r), j as f64 / steps as f64), r[0], 0.))
                        .collect()
                })
                .collect();
            skin(target, f, paint, &grid, around);
        };
    let glass = &LINES[10..20];
    let mut nose = LINES[..4].to_vec();
    nose.extend([section(SKIRT_BOTTOM[4]), section(SKIRT_TOP[0])]);
    nose.extend_from_slice(&LINES[4..11]);
    band(m, PAINT, MASK, &nose, |_| 0., |r| r[3], n);
    band(m, PAINT, MASK, glass, |r| r[4], |r| r[3], n / 2);
    band(m, PAINT, MASK, &LINES[19..], |_| 0., |r| r[3], n);
    apron(m, s, n);
    if range == Near {
        band(m, PAINT, RED, &LINES[7..14], |r| r[3], |_| 1., n);
        quarter_window(m, g, s);
        band(m, PAINT, RED, &LINES[15..], |r| r[3], |_| 1., n);
    } else {
        band(m, PAINT, RED, &LINES[7..], |r| r[3], |_| 1., n);
    }
    // 봉합 고무와 실제로 뚫린 유리. 유리 가장자리의 검은 띠는 방풍 고무 안쪽에 남긴다.
    band(m, RUBBERY, SEAL, glass, |r| r[4] - GASKET, |r| r[4], 2);
    band(m, RUBBERY, SEAL, &glass[..2], |_| 0., |r| r[4] - GASKET, n);
    band(m, RUBBERY, SEAL, &glass[8..], |_| 0., |r| r[4] - GASKET, n);
    if range == Near {
        windscreen(m, g, s);
    } else {
        band(m, DISTANT_CAB, GLASS_TINT, &glass[1..9], |_| 0., |r| r[4] - GASKET, n);
    }
}

// 연결기 덮개, 점검구, 판넬의 이음선은 앞머리의 굴곡을 따른다.
fn seam(m: &CoachMesh, s: f64, points: &[[f64; 2]], r: f64) {
    let mut path = Vec::new();
    for p in points.windows(2) {
        for k in 0..5 {
            let u = k as f64 / 5.;
            path.push(front(s, mix(p[0][0], p[1][0], u), mix(p[0][1], p[1][1], u), 0.008));
        }
    }
    let [a, b] = points[points.len() - 1];
    path.push(front(s, a, b, 0.008));
    m.tube(RUBBERY, SEAL, &path, r, 5., false);
}
fn features(m: &CoachMesh, g: &CoachMesh, t: &CoachMesh, s: f64, range: Range, lights: Lights) {
    let near = range == Near;
    // 치켜 올라간 두 줄의 등. 위는 백색 6구이고 아래는 작은 적색 소자 12개다.
    for (f, c, y0, y1, n) in [
        (
            if lights.front { FRONT } else { GLINT },
            if lights.front { rgb(0xfff9e3) } else { FRAME },
            2.096,
            2.292,
            6,
        ),
        (
            if lights.tail { TAIL } else { GLINT },
            if lights.tail { rgb(0xff1623) } else { rgb(0x59222a) },
            1.989,
            2.135,
            12,
        ),
    ] {
        let light = |d: f64| {
            move |u: f64, h: f64| {
                let a = (u + 0.5).clamp(0., 1.);
                front(s, mix(0.416, 0.69, a), mix(y0, y1, a.sqrt() * 0.36 + a * 0.64) + h, d)
            }
        };
        if range == Far {
            m.sheet(f, c, &light(0.044), -0.5, -0.035, 0.5, 0.035, None);
            continue;
        }
        let edge = if n == 6 { 0.11 } else { 0.087 };
        let k = if near { 14 } else { 5 };
        for j in 0..k {
            let a = j as f64 / k as f64;
            let b = (j + 1) as f64 / k as f64;
            let strip = |material, tint, d, h: f64| {
                let at = light(d);
                let p = |x: f64| h * (0.23 + 0.77 * (js::PI * x).sin().powf(0.52)) * 0.5;
                m.quad(
                    material,
                    tint,
                    at(a - 0.5, p(a)),
                    at(b - 0.5, p(b)),
                    at(b - 0.5, -p(b)),
                    at(a - 0.5, -p(a)),
                    None,
                    None,
                    None,
                );
            };
            strip(PAINT, rgb(0xaf192e), 0.021, edge + 0.043);
            strip(GLINT, SEAL, 0.035, edge);
            if near {
                strip(finish(0.135, 0.12, 0., 0.), rgb(0x31282d), 0.04, edge * 0.66);
            } else {
                strip(f, c, 0.048, edge * 0.58);
            }
        }
        if near {
            for j in 0..n {
                let uv = 0.88 * ((j as f64 + 0.5) / n as f64 - 0.5);
                let r = if n == 6 { 0.024 } else { 0.012 };
                m.rod(
                    STEEL,
                    ALLOY,
                    light(0.042)(uv, 0.),
                    light(0.051)(uv, 0.),
                    r * 1.24,
                    9.,
                    r * 1.15,
                    true,
                );
                m.rod(f, c, light(0.051)(uv, 0.), light(0.058)(uv, 0.), r, 9., r * 0.84, true);
            }
            let film = light(0.067);
            for j in 0..10 {
                let a = j as f64 / 10. - 0.5;
                g.sheet(GLINT, ALLOY, &film, a, -edge * 0.43, a + 0.1, edge * 0.43, None);
            }
        }
    }
    if range == Far {
        return;
    }
    seam(
        m,
        s,
        &[
            [0., 1.772],
            [0.244, 1.756],
            [0.354, 1.699],
            [0.525, 1.635],
            [0.505, 1.254],
            [0.525, 0.764],
            [0.61, 0.508],
        ],
        0.011,
    );
    if s < 0. {
        seam(
            m,
            s,
            &[[0., 1.772], [0., 1.417], [0., 1.167], [0., 0.9], [0., 0.668], [0., 0.464]],
            0.006,
        );
    }
    seam(m, s, &[[0.505, 1.159], [0.732, 1.095], [0.975, 1.002]], 0.005);
    seam(
        m,
        s,
        &[
            [0.294, 1.777],
            [0.402, 1.717],
            [0.454, 1.742],
            [0.526, 1.689],
            [0.783, 2.326],
            [0.734, 2.456],
            [0.62, 2.365],
            [0.389, 2.178],
            [0.294, 1.777],
        ],
        0.005,
    );
    for j in 0..9 {
        let y = 1.887 + 0.016 * j as f64;
        m.sheet(
            RUBBERY,
            SEAL,
            &|u, h| front(s, u, h, 0.017),
            0.,
            y,
            0.139 + j as f64 * 0.009,
            y + 0.009,
            None,
        );
    }
    seam(
        m,
        s,
        &[[0., 1.821], [0.184, 1.818], [0.278, 2.123], [0.255, 2.166], [0., 2.157]],
        0.004,
    );
    // 상단 표지등 4구, 별도의 거치 틀.
    for (y, h, a, b, c) in [(3.518, 0.167, 0.169, 0.241, SEAL), (3.541, 0.127, 0.143, 0.195, FRAME)] {
        m.quad(
            GLINT,
            c,
            front(s, 0., y, 0.014),
            front(s, a, y, 0.014),
            front(s, b, y + h, 0.017),
            front(s, 0., y + h, 0.017),
            None,
            None,
            None,
        );
    }
    for u in [0.023, 0.066] {
        m.rod(
            if lights.markers { FRONT } else { GLINT },
            if lights.markers { LIP } else { FRAME },
            front(s, u, 3.602, 0.022),
            front(s, u, 3.602, 0.054),
            0.032,
            9.,
            0.029,
            true,
        );
    }
    if near {
        for (a, y) in [(0.31, 2.037), (0.37, 1.934)] {
            m.rod(STEEL, ALLOY, front(s, a, y, 0.016), front(s, a, y, 0.033), 0.023, 8., 0.02, true);
        }
    }
    let side = |x| side_at(s * x);
    if !near {
        m.fill(
            RUBBERY,
            SEAL,
            &side(1.583),
            &[
                [-9.359, 2.55],
                [-8.773, 2.529],
                [-8.67, 2.601],
                [-8.67, 3.092],
                [-8.735, 3.104],
                [-9.351, 2.668],
            ],
        );
        m.fill(
            DISTANT_CAB,
            GLASS_TINT,
            &side(1.589),
            &[[-9.307, 2.603], [-8.777, 2.577], [-8.725, 2.623], [-8.725, 3.048], [-9.307, 2.649]],
        );
    } else {
        t.sticker(
            COATED,
            [0., 0.875, 0.125, 0.125],
            &|u, h| side(1.596)(-8.92 - s * u, h),
            0.,
            2.427,
            0.161,
            0.113,
        );
    }
}

fn pane<F: Fn(f64, f64) -> V>(m: &CoachMesh, g: &CoachMesh, at: impl Fn(f64) -> F, z: f64, y: f64, w: f64, h: f64, range: Range) {
    // 승무원문 세로창만 좁은 모서리와 그늘진 운전실 마감이다.
    let crew = w <= 0.42;
    let r = if crew { 0.039 } else { 0.114 };
    if range == Near {
        m.ring_with(PAINT, RED, &at(0.), z, y, w, h, 0., 0.012, &at(0.002), r, 4.);
        m.ring_with(
            RUBBERY,
            SEAL,
            &at(0.002),
            z,
            y,
            w - 0.024,
            h - 0.024,
            r,
            0.034,
            &at(-0.02),
            r - 0.021,
            4.,
        );
        let (trim, color) = if crew { (CAB_LINING, FRAME) } else { (TRIM, rgb(0xbdbec0)) };
        m.ring_with(trim, color, &at(-0.115), z, y, w, h, 0., 0.046, &at(-0.023), r - 0.021, 4.);
        g.round(GLINT, GLASS_TINT, &at(-0.021), z, y, w - 0.092, h - 0.092, r - 0.021, 4.);
    } else if range == Mid {
        m.ring_with(RUBBERY, SEAL, &at(0.), z, y, w, h, 0., 0.036, &at(0.), r, 2.);
        m.round(if crew { DISTANT_CAB } else { DISTANT }, GLASS_TINT, &at(0.), z, y, w - 0.072, h - 0.072, r, 2.);
    } else {
        m.sheet(
            if crew { DISTANT_CAB } else { DISTANT },
            GLASS_TINT,
            &at(0.),
            z - w * 0.5,
            y - h * 0.5,
            z + w * 0.5,
            y + h * 0.5,
            None,
        );
    }
}

fn side(m: &CoachMesh, g: &CoachMesh, i: usize, s: f64, range: Range, lights: Lights) {
    let a = start(i);
    let b = end(i);
    let z = door(i);
    let at = |delta| side_at(s * (HALF + delta));
    let outside = at(0.);
    let near = range == Near;
    let flat = |lo, hi, y0: f64, y1: f64, c| {
        m.sheet(PAINT, c, &outside, lo, y0, hi, y1, None);
        if near && y1 > FLOOR && lo < hi {
            // 승무원문과 첫 객실 창 사이에도 칸막이 앞뒤로 다른 내장재가 이어진다.
            let split = if cab(i) { CAB_BACK.clamp(lo, hi) } else { lo };
            if lo < split {
                m.sheet(CAB_LINING, CAB_WALL, &at(-0.115), lo, y0.max(FLOOR), split, y1, None);
            }
            if split < hi {
                m.sheet(TRIM, rgb(0xe4e3df), &at(-0.115), split, y0.max(FLOOR), hi, y1, None);
            }
        }
    };
    let panels = |lo, hi| {
        flat(lo, hi, 0.951, SILVER_Y, NAVY);
        flat(lo, hi, SILVER_Y, RED_Y, LIP);
        flat(lo, hi, RED_Y, COVE, RED);
    };
    let (l, r) = (z - 0.5 * DOOR, z + 0.5 * DOOR);
    let (u, v) = if z > 0. { (a, l) } else { (r, b) };
    if z > 0. {
        panels(r, b);
    } else {
        panels(a, l);
    }
    let x = if cab(i) { JOIN + 0.999 } else { u };
    flat(x, v, 0.951, SILVER_Y, NAVY);
    flat(x, v, SILVER_Y, RED_Y, LIP);
    flat(x, v, RED_Y, SILL, RED);
    flat(x, v, HEAD, COVE, RED);
    let mut prev = x;
    for [lo, hi] in windows(i) {
        flat(prev, lo, SILL, HEAD, RED);
        pane(m, g, at, (lo + hi) * 0.5, (SILL + HEAD) * 0.5, hi - lo, HEAD - SILL, range);
        prev = hi;
    }
    flat(prev, v, SILL, HEAD, RED);
    if cab(i) {
        supply(m, lights.cab);
        // 좁은 승무원문과 수직 창. 계단 위 손잡이는 양쪽으로 대칭이다.
        let c = JOIN + 0.481;
        flat(a, x, 0.951, SILVER_Y, NAVY);
        flat(a, x, SILVER_Y, RED_Y, LIP);
        flat(a, x, RED_Y, 2.331, RED);
        flat(a, x, 3.085, COVE, RED);
        flat(a, c - 0.168, 2.331, 3.085, RED);
        flat(c + 0.168, x, 2.331, 3.085, RED);
        pane(m, g, at, c, 2.708, 0.336, 0.754, range);
        m.ring(RUBBERY, SEAL, &at(0.004), c, 2.166, 0.719, 2.023, 0.065, 0.013);
        if near {
            for d in SIDES {
                let w = c + 0.419 * d;
                m.tube(
                    STEEL,
                    ALLOY,
                    &[at(0.004)(w, 1.239), at(0.062)(w, 1.316), at(0.062)(w, 2.312), at(0.004)(w, 2.383)],
                    0.016,
                    8.,
                    false,
                );
            }
            m.box_(STEEL, SEAL, at(0.01)(c - 0.233, 1.976), [0.02, 0.133, 0.109]);
            m.box_(STEEL, ALLOY, at(0.034)(c - 0.217, 1.975), [0.036, 0.095, 0.026]);
            for j in 0..3 {
                m.box_(STEEL, FRAME, [s * 1.395, FLOOR - 0.208 - 0.24 * j as f64, c], [0.268, 0.048, 0.495]);
            }
            for d in SIDES {
                m.box_(IRON, FRAME, [s * 1.476, 0.792, c + d * 0.243], [0.063, 0.692, 0.038]);
            }
        }
    }
    supply(m, lights.saloon);
    if cab(i) {
        // 프리셋의 글자 마크. 승무원문 뒤의 짙은 띠에 있다(a02, c01, e11).
        paint(m, Operator::IntercityMaeum, Slot::WordOnDark, &at(0.012), -6.48, 1.2, -s * 1.08, 0.3);
    }
    flat(l, r, 0.951, FLOOR, NAVY);
    flat(l, r, 3.172, COVE, RED);
    if range != Far {
        if i == 0 && s < 0. {
            wheelchair_mark(m);
        }
        m.ring(
            RUBBERY,
            SEAL,
            &at(0.008),
            z,
            (3.172 + FLOOR) / 2.,
            DOOR + 0.042,
            3.172 - FLOOR + 0.048,
            0.066,
            0.023,
        );
        if near {
            for q in [l - 0.012, r + 0.012] {
                m.box_(TRIM, ALLOY, [s * 1.517, 2.169, q], [0.128, 2.013, 0.023]);
            }
        }
    }
    // 승강대 밑의 두 발판이 들어가는 치마판과 바깥 개폐 단추.
    if near {
        step_case(m, s, z);
        let p = z + z.signum() * 0.733;
        m.box_(PAINT, NAVY, at(0.013)(p, 1.603), [0.033, 0.183, 0.237]);
        m.box_(COATED, rgb(0xb7192c), at(0.031)(p - 0.05 * s, 1.616), [0.013, 0.096, 0.094]);
        for (y, c) in [(1.651, 0x55cf93), (1.581, 0xe23f3d)] {
            m.rod(
                GLINT,
                rgb(c),
                at(0.027)(p + s * 0.061, y),
                at(0.04)(p + s * 0.061, y),
                0.023,
                10.,
                0.021,
                true,
            );
        }
    } else if range == Mid {
        step_frame(m, s, z);
    } else {
        m.box_(PAINT, NAVY, [s * 1.483, 0.73, z], [0.17, 0.461, 1.329]);
        m.box_(IRON, SEAL, [s * 1.564, 0.721, z], [0.021, 0.389, 0.999]);
    }
}

// 높이, 수납 깊이, 돌출 이동량. 두 단의 독립적인 홈과 슬라이드가 같은 치수를 쓴다.
const STEPS: [(f64, f64, f64); 2] = [(0.825, 0.363, 0.304), (0.597, 0.59, 0.531)];
const STEP_SLOT: f64 = 0.476;
const STEP_CLEAR: f64 = 0.038;
const STEP_WIDTH: f64 = 0.913;
fn step_frame(m: &CoachMesh, s: f64, z: f64) {
    // 출입구의 바깥쪽을 향해 긴 단부, 대차 쪽은 비스듬한 모서리. 발판 앞을 막는 면은 두지 않는다.
    let d = z.signum();
    let at = |x: f64, h, u: f64| [s * x, h, z + d * u];
    let upper = STEPS[0].0;
    let lower = STEPS[1].0;
    for (a, b) in [
        (0.502, lower - STEP_CLEAR),
        (lower + STEP_CLEAR, upper - STEP_CLEAR),
        (upper + STEP_CLEAR, 0.951),
    ] {
        m.box_(PAINT, NAVY, at(1.485, (a + b) * 0.5, 0.), [0.176, b - a, 2. * STEP_SLOT]);
    }
    for t in SIDES {
        let edge = STEP_SLOT * t;
        let foot = if t < 0. { -0.559 } else { 0.907 };
        let top = if t < 0. { -0.888 } else { 1.024 };
        let flank = |x| [at(x, 0.502, edge), at(x, 0.502, foot), at(x, 0.951, top), at(x, 0.951, edge)];
        let (mut a, mut b) = (flank(1.573), flank(1.397));
        if s * d * t > 0. {
            a.reverse();
            b.reverse();
        }
        m.quad(PAINT, NAVY, a[0], a[1], a[2], a[3], None, None, None);
        m.quad(IRON, FRAME, b[3], b[2], b[1], b[0], None, None, None);
        m.loft(PAINT, NAVY, &b, &a, true);
    }
}

fn step_case(m: &CoachMesh, s: f64, z: f64) {
    step_frame(m, s, z);
    let at = |x: f64, h, u: f64| [s * x, h, z + z.signum() * u];
    for (h, _, _) in STEPS {
        m.box_(RUBBERY, SEAL, at(1.575, h + STEP_CLEAR + 0.005, 0.), [0.008, 0.01, 0.98]);
        for t in SIDES {
            m.rod(
                STEEL,
                ALLOY,
                at(1.571, h, t * 0.498),
                at(1.581, h, t * 0.498),
                0.009,
                6.,
                0.009,
                true,
            );
        }
    }
    m.box_(RUBBERY, SEAL, at(1.578, 1.052, 0.), [0.012, 0.039, 0.903]);
}

fn tread(m: &CoachMesh, s: f64, level: usize) {
    let depth = STEPS[level].1;
    let edge = 0.5 * depth;
    m.box_(STEEL, ALLOY, [0., 0., 0.], [depth, 0.044, STEP_WIDTH]);
    // 같은 출입구를 밖에서 볼 때 상단과 하단의 빗금 방향이 반대다. 비스듬히 찍힌 사진에서 길이와 피치를 추정.
    let band = if level == 0 { 0.157 } else { 0.226 };
    m.box_(
        RUBBERY,
        rgb(0x767675),
        [s * (edge - 0.012 - 0.5 * band), 0.022, 0.],
        [band, 0.003, 0.897],
    );
    for j in -3..=3 {
        let at = |u: f64, v: f64| {
            let offset = if level == 0 { 0.5 - u } else { u - 0.5 };
            [
                s * (edge - 0.013 - u * (band - 0.002)),
                0.024,
                s * (j as f64 * 0.118 + 0.104 * offset + v),
            ]
        };
        m.quad(
            COATED,
            rgb(0xefb44b),
            at(0., -0.029),
            at(1., -0.029),
            at(1., 0.029),
            at(0., 0.029),
            None,
            None,
            None,
        );
    }
    if level == 1 {
        m.box_(RUBBERY, FRAME, [s * (edge - 0.006), 0.015, 0.], [0.011, 0.019, 0.91]);
    }
}

// 문짝 자체의 +z 운동을 항상 객실 창 쪽으로 돌린다. 발판은 별도 마디를 쓴다.
fn leaf(s: f64, reverse: bool, range: Range, lights: Lights) -> Shapes {
    let (m, g) = (mesh(), mesh());
    supply(&m, lights.saloon);
    let at = |d: f64| {
        move |z: f64, y: f64| {
            let x = s * (HALF + 0.006 + d);
            if reverse { [x, 4. - y, -z] } else { [x, y, z] }
        }
    };
    let q = DOOR * 0.5;
    for (a, b, y, h, c) in [
        (-q, q, FLOOR, SILVER_Y, NAVY),
        (-q, q, SILVER_Y, RED_Y, LIP),
        (-q, q, RED_Y, 1.913, RED),
        (-q, -0.259, 1.913, 2.771, RED),
        (0.259, q, 1.913, 2.771, RED),
        (-q, q, 2.771, 3.172, RED),
    ] {
        m.sheet(PAINT, c, &at(0.), a, y, b, h, None);
        if range != Far {
            m.sheet(TRIM, LIP, &at(-0.054), a, y, b, h, None);
        }
    }
    pane(&m, &g, at, 0., 2.342, 0.518, 0.858, range);
    if range == Near {
        for d in SIDES {
            m.quad(
                RUBBERY,
                SEAL,
                at(0.)(q * d, FLOOR),
                at(0.)(q * d, 3.172),
                at(-0.054)(q * d, 3.172),
                at(-0.054)(q * d, FLOOR),
                None,
                None,
                None,
            );
        }
        let handle = if reverse { 0.339 } else { -0.339 };
        m.box_(STEEL, ALLOY, at(0.01)(handle, 1.992), [0.024, 0.166, 0.122]);
        m.round(RUBBERY, OIL, &at(0.024), handle, 1.992, 0.066, 0.101, 0.024, 3.);
        m.box_(STEEL, LIP, at(0.026)(handle, 1.992), [0.015, 0.078, 0.038]);
    }
    Shapes::pack(m, g, mesh())
}

// 문 앞에서 객실 안쪽으로 읽는 순서. 1호는 15A 휠체어 공간부터, 4호의 1A·B는 짐칸이라
// 첫 좌석을 1C로 추정한다. 판을 마주 보면 양측 출입문에서 양 끝의 순서도 뒤집힌다.
fn seat_range(i: usize, right: bool) -> String {
    let (near, far) = [("15A", "1A"), ("1A", "19D"), ("1A", "18D"), ("1C", "16D")][i];
    if right {
        format!("{near}→{far}")
    } else {
        format!("{far}←{near}")
    }
}

// 호차별 112 px 띠의 오른쪽을 상하로 나눈다. 왼쪽 화살표가 위, 오른쪽 화살표가 아래다.
fn seat_rect(i: usize, right: bool) -> [f64; 4] {
    [397., (i * 112 + usize::from(right) * 56 + 1) as f64, 114., 54.]
}

fn materials(kit: &Surfaces) {
    if kit.has(LABEL) {
        return;
    }
    kit.set(
        "maeum glass",
        Material {
            vertex_colors: true,
            transparent: true,
            depth_write: false,
            opacity: 0.493,
            side: Side::Double,
            roughness: 0.104,
            metalness: 0.10,
            ..Material::standard()
        },
    );
    kit.set(
        "maeum windshield",
        Material {
            vertex_colors: true,
            transparent: true,
            depth_write: false,
            opacity: CAB_OPACITY,
            side: Side::Double,
            roughness: 0.071,
            metalness: 0.063,
            ..Material::standard()
        },
    );
    use super::{Align, Arc, Baseline, Font, LETTERS, canvas_map, color, hex};
    let atlas = |on| {
        canvas_map(512., 512., |c, w, h| {
            c.clear_rect(0., 0., w, h);
            if on {
                c.set_fill_style(hex(0));
                c.fill_rect(0., 0., w, h);
            }
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            let write = |msg: &str, x, y, size, ink| {
                c.set_fill_style(hex(ink));
                c.set_font(Font::new(LETTERS, 600, size));
                c.fill_text(msg, x, y, None);
            };
            for (i, no) in ["220301", "220352", "220353", "220304"].into_iter().enumerate() {
                let y = i as f64 * 112.;
                if !on {
                    write(no, 274., y + 56., 52., 0xeff0ec);
                    for right in [false, true] {
                        let [x, top, w, _] = seat_rect(i, right);
                        write("좌석번호", x + w / 2., top + 13., 17., 0xeeeeea);
                        write(&seat_range(i, right), x + w / 2., top + 37., 23., 0xeeeeea);
                    }
                    c.set_fill_style(hex(0x141719));
                    c.fill_rect(0., y, 132., 110.);
                }
                // 공용 그림은 상단의 녹색 테두리와 황색 호차까지만 사용한다.
                let green = 0x43eda0;
                c.set_fill_style(hex(green));
                for x in [9., 56.] {
                    c.fill_rect(x, y + 14., 3., 26.);
                }
                for top in [14., 37.] {
                    c.fill_rect(9., y + top, 50., 3.);
                }
                write(&(i + 1).to_string(), 34., y + 27., 23., 0xffea69);
                write("Car", 92., y + 27., 28., green);
                // 점 사이의 어두운 격자.
                c.set_fill_style(hex(if on { 0 } else { 0x080b0e }));
                for j in 0..30 {
                    c.fill_rect(6. + 4. * j as f64, y + 8., 0.61, 96.);
                }
                for j in 0..24 {
                    c.fill_rect(6., y + 8. + 4. * j as f64, 120., 0.61);
                }
            }
            if !on {
                write("03", 32., 480., 48., 0xf7f3e9);
            }
        })
    };
    kit.set(
        "maeum numbers",
        Material {
            map: Some(Arc::new(atlas(false))),
            emissive_map: Some(Arc::new(atlas(true))),
            emissive: color(0xffffff),
            emissive_intensity: 1.4,
            side: Side::Double,
            roughness: 0.54,
            polygon_offset: Some([-1., -2.]),
            transparent: true,
            depth_write: false,
            ..Material::standard()
        },
    );
}
// 132×111 칸의 위 44줄은 호차, 아래 67줄은 열차마다 다른 번호와 종착지다.
const BOARD_SIZE: [f64; 2] = [0.317, 0.308];
const BOARD_Y: f64 = 2.308;
const CUT: f64 = 44. / 111.;
fn board_z(i: usize) -> f64 {
    let d = door(i);
    d + d.signum() * 0.741
}
fn service_boards(i: usize, information: bool) -> Option<CoachMesh> {
    if !information {
        return None;
    }
    let text = mesh();
    let [_, up, w, h] = signs::place([0., CUT, 1., 1. - CUT], BOARD_SIZE);
    let z = board_z(i);
    for s in SIDES {
        text.sticker(
            COATED,
            [0., 0., 1., 1.],
            &|u, y| [s * (HALF + 0.023), y, z - s * u],
            0.,
            BOARD_Y + up,
            w,
            h,
        );
    }
    Some(text)
}

// 1호차에서 1A←15A가 보이는 쪽의 흰 접근성 표지. 차체에 인쇄되어 행선기와 독립이다.
fn wheelchair_mark(m: &CoachMesh) {
    let white = rgb(0xf5f5f2);
    let at = |u: f64, v: f64| [-(HALF + 0.003), BOARD_Y + 0.265 + v, board_z(0) + u];
    // 바퀴의 오른쪽 위는 비워 둔다. 보는 사람의 오른쪽이 차체 국소 +z다.
    let rim = |k: i32, r: f64| {
        let a = (116. + 215. * f64::from(k) / 16.).to_radians();
        at(-0.044 + r * a.cos(), 0.093 + r * a.sin())
    };
    for k in 0..16 {
        m.quad(PAINT, white, rim(k, 0.084), rim(k + 1, 0.084), rim(k + 1, 0.061), rim(k, 0.061), None, None, None);
    }
    m.round(PAINT, white, &at, -0.044, 0.237, 0.055, 0.055, 0.026, 3.);
    m.sheet(PAINT, white, &at, -0.060, 0.096, -0.028, 0.198, None);
    m.sheet(PAINT, white, &at, -0.028, 0.155, 0.034, 0.178, None);
    for [a, b, c, d] in [
        [(-0.028, 0.096), (0.015, 0.096), (0.032, 0.122), (-0.028, 0.122)],
        [(0.015, 0.096), (0.055, 0.016), (0.079, 0.028), (0.032, 0.122)],
        [(0.079, 0.028), (0.109, 0.043), (0.098, 0.065), (0.068, 0.050)],
    ] {
        m.quad(PAINT, white, at(a.0, a.1), at(b.0, b.1), at(c.0, c.1), at(d.0, d.1), None, None, None);
    }
}

fn labels(m: &CoachMesh, t: &CoachMesh, i: usize, s: f64, information: bool) {
    let d = door(i);
    let z = board_z(i);
    let at = side_at(s * (HALF + 0.019));
    m.round(RUBBERY, SEAL, &at, z, BOARD_Y, 0.351, 0.372, 0.025, 3.);
    let sticker = |rect: [f64; 4], origin, y, width, height| {
        t.sticker(
            COATED,
            rect.map(|v| v / 512.),
            &|u, h| [s * (HALF + 0.023), h, origin - s * u],
            0.,
            y,
            width,
            height,
        );
    };
    let top = 112. * i as f64;
    if information {
        let [_, up, w, h] = signs::place([0., 0., 1., CUT], BOARD_SIZE);
        sticker([0., top, 132., 44.], z, BOARD_Y + up, w, h);
    }
    // 스티커 가로축 u는 국소 z에 -s 배율로 대응한다. 차 전체가 돌아가도 부호는 유지된다.
    let right = s * (z - d) > 0.;
    sticker(seat_rect(i, right), z, 1.992, 0.298, 0.15);
}

// 차번판과 상단의 세 등은 근경에만 있다. 중경의 행선기는 호차와 좌석 범위까지 붙인다.
fn near_labels(m: &CoachMesh, t: &CoachMesh, i: usize, s: f64, information: bool) {
    labels(m, t, i, s, information);
    let at = side_at(s * (HALF + 0.019));
    t.sticker(
        COATED,
        [141., 112. * i as f64, 253., 111.].map(|v| v / 512.),
        &|u, h| [s * (HALF + 0.023), h, -1.14 - s * u],
        0.,
        1.32,
        0.435,
        0.213,
    );
    m.box_(STEEL, FRAME, at(0., 3.209), [0.058, 0.124, 0.173]);
    for k in 0..3 {
        let z = 0.054 * (k as f64 - 1.);
        m.rod(
            GLINT,
            [RED, rgb(0xf2c94a), rgb(0x71ba9f)][k],
            [s * 1.62, 3.211, z],
            [s * 1.64, 3.211, z],
            0.021,
            9.,
            0.017,
            true,
        );
    }
}

// 차간 안전판은 맞은편과 엇갈린다. 3호차 쪽 위판은 호차 표시 옆, 아래판은 개폐 버튼 옆이다.
// 반대편 2호차의 두 판은 각각 그 아래에 놓인다. 다른 연결부의 높이 순서는 추정이다.
const GUARD_HEIGHT: f64 = 0.316;
const GUARD_INSET: f64 = 0.086;
const GUARD_REACH: f64 = 0.228;
fn guard_levels(i: usize) -> [f64; 2] {
    if i % 2 == 0 { [1.594, 2.475] } else { [1.213, 2.091] }
}
fn guards(m: &CoachMesh, i: usize, d: f64, s: f64) {
    let z = d * end(i);
    let at = |x, y, u| [s * (HALF + x), y, z + d * u];
    for (k, y) in guard_levels(i).into_iter().enumerate() {
        let (finish, color) = if k == 0 { (IRON, rgb(0x5e6870)) } else { (PAINT, RED) };
        // 고정쇠는 외판 위에, 고무 날개는 접힌 철판 안에 끼운다. 띠의 모서리와 같은 평면을 피한다.
        m.box_(finish, color, at(0.005, y, -0.5 * GUARD_INSET), [0.014, GUARD_HEIGHT, GUARD_INSET]);
        m.box_(finish, color, at(0.012, y, 0.036), [0.011, GUARD_HEIGHT - 0.004, 0.076]);
        m.rod(
            IRON,
            FRAME,
            at(0.009, y - 0.153, 0.),
            at(0.009, y + 0.153, 0.),
            0.011,
            7.,
            0.011,
            true,
        );
        m.box_(
            RUBBERY,
            rgb(0x35373e),
            at(0.001, y, 0.5 * (0.065 + GUARD_REACH)),
            [0.014, GUARD_HEIGHT - 0.011, GUARD_REACH - 0.065],
        );
        for offset in [-0.136, 0., 0.136] {
            for (x, u) in [(0.014, -0.069), (0.020, 0.058)] {
                m.round(
                    STEEL,
                    ALLOY,
                    &side_at(s * (HALF + x)),
                    z + d * u,
                    y + offset,
                    0.014,
                    0.014,
                    0.006,
                    2.,
                );
            }
        }
    }
}

fn gangway(m: &CoachMesh, i: usize, d: f64, range: Range) {
    let z = d * end(i);
    let at = flat_at(z);
    let depth = 0.255;
    let near = range == Near;
    for s in SIDES {
        m.sheet(PAINT, RED, &at, 0.493 * s, RED_Y, HALF * s, COVE, None);
        m.sheet(PAINT, NAVY, &at, 0.493 * s, 0.933, HALF * s, SILVER_Y, None);
        m.sheet(PAINT, LIP, &at, 0.493 * s, SILVER_Y, HALF * s, RED_Y, None);
        m.box_(
            RUBBERY,
            rgb(0x3c292d),
            [s * 0.553, 2.132, z + 0.5 * depth * d],
            [0.121, 1.956, depth],
        );
    }
    // 양쪽 어깨와 정확히 같은 윤곽으로 마감한다. 네모 두 장으로 막으면 모서리가 비어 보인다.
    for rows in LINES[17..].windows(2) {
        let (bottom, top) = (rows[0], rows[1]);
        m.quad(
            PAINT,
            MASK,
            at(-bottom[1], bottom[0]),
            at(bottom[1], bottom[0]),
            at(top[1], top[0]),
            at(-top[1], top[0]),
            None,
            None,
            None,
        );
    }
    m.sheet(PAINT, RED, &at, -0.493, 3.102, 0.493, COVE, None);
    m.box_(STEEL, FRAME, [0., FLOOR - 0.052, z + d * depth * 0.5], [1.164, 0.104, depth]);
    m.box_(RUBBERY, OIL, [0., 3.159, z + d * depth * 0.5], [1.346, 0.142, depth]);
    m.box_(IRON, FRAME, [0., 0.805, z + d * 0.083], [0.418, 0.216, 0.344]);
    if !near {
        return;
    }
    for s in SIDES {
        for k in 0..5 {
            let u = z + d * (0.026 + 0.05 * k as f64);
            m.box_(RUBBERY, rgb(0x622f3a), [s * 0.635, 2.148, u], [0.119, 2.1, 0.032]);
            if s > 0. {
                m.box_(RUBBERY, rgb(0x622f3a), [0., 3.18, u], [1.386, 0.143, 0.032]);
            }
        }
        // 승강장에서 보이는 바깥 주름막. 안쪽 통로의 고무막과 떨어져 실제 깊이가 생긴다.
        let fold = |k: usize, y: f64| [s * (if k % 2 == 0 { 1.249 } else { 1.294 }), y, z + d * depth * k as f64 / 10.];
        for k in 0..10 {
            m.quad(
                RUBBERY,
                if k % 2 == 0 { rgb(0x4c2a2f) } else { rgb(0x713c41) },
                fold(k, 1.023),
                fold(k + 1, 1.023),
                fold(k + 1, 3.389),
                fold(k, 3.389),
                None,
                None,
                None,
            );
        }
        let plate = flat_at(z + 0.006 * d);
        m.ring(IRON, FRAME, &plate, s * 1.403, 1.276, 0.226, 0.346, 0.021, 0.013);
        for y in [1.151, 1.401] {
            m.rod(
                STEEL,
                ALLOY,
                plate(s * 1.459, y),
                [s * 1.459, y, z + d * 0.015],
                0.012,
                8.,
                0.011,
                true,
            );
        }
        for (j, x) in [0.42, 0.736, 0.947].into_iter().enumerate() {
            let at = |u, y| [s * x, y, z + u * d];
            m.rod(STEEL, ALLOY, at(-0.12, 0.91), at(0.051, 0.91), 0.041, 7., 0.034, true);
            m.tube(
                RUBBERY,
                SEAL,
                &[
                    at(0.033, 0.91),
                    at(0.081, 0.743),
                    at(0.124, 0.597),
                    at(0.211, 0.484 + j as f64 * 0.02),
                    at(0.255, 0.484 + j as f64 * 0.02),
                ],
                0.019,
                7.,
                false,
            );
        }
        guards(m, i, d, s);
    }
}

fn roof(m: &CoachMesh, i: usize, range: Range) {
    let near = range == Near;
    let a = start(i);
    let b = end(i);
    for s in SIDES {
        let contour = |z| LINES[17..].iter().map(|r| [s * r[1], r[0], z]).collect::<Vec<V>>();
        skin(m, PAINT, MASK, &[contour(a), contour(b)], |p| [0., 3., p[2]]);
        if near {
            for x in [0.512, 0.601, 0.65, 0.71, 0.763] {
                m.box_(STEEL, FRAME, [s * x, 3.847, (a + b) * 0.5], [0.018, 0.013, b - a]);
            }
            for z in [a + 0.051, b - 0.051] {
                m.tube(STEEL, FRAME, &contour(z), 0.008, 6., false);
            }
        }
    }
    // 냉방기 양단 덮개, 팬 2개, 측면 열교환기와 실외기 격자.
    let vents = if cab(i) { [-5.62, 6.88] } else { [-4.32, 7.22] };
    for z in vents {
        if range == Far {
            m.box_(IRON, ALLOY, [0., 3.997, z], [1.808, 0.31, 3.994]);
            continue;
        }
        m.housing(
            IRON,
            rgb(0xbbbfc1),
            [0., 3.979, z],
            [1.894, 0.361, 3.998],
            0.162,
            'z',
            if near { 5. } else { 2. },
        );
        for s in SIDES {
            m.box_(IRON, FRAME, [s * 0.948, 3.976, z], [0.014, 0.196, 2.871]);
            if near {
                for j in 0..34 {
                    m.box_(
                        STEEL,
                        ALLOY,
                        [s * 0.962, 3.984, z - 1.401 + j as f64 * 0.085],
                        [0.013, 0.194, 0.022],
                    );
                }
                let w = z + s * 0.768;
                m.rod(RUBBERY, SEAL, [0., 4.15, w], [0., 4.172, w], 0.643, 25., 0.643, true);
                for k in -8..=8 {
                    let x = k as f64 * 0.074;
                    let r = (0.411 - x * x).sqrt();
                    m.box_(STEEL, ALLOY, [x, 4.187, w], [0.017, 0.021, 2. * r]);
                }
                m.rod(IRON, FRAME, [0., 4.172, w], [0., 4.208, w], 0.139, 12., 0.141, true);
            }
        }
    }
    if cab(i) {
        for x in [-0.478, 0., 0.478] {
            let z = if x == 0. { -8.27 } else { -7.889 };
            m.rod(STEEL, FRAME, [x, 3.839, z], [x, 3.903, z], 0.092, 8., 0.065, true);
            m.rod(STEEL, ALLOY, [x, 3.904, z], [x, 4.071, z], 0.031, 8., 0.014, true);
        }
    }
    let base = if cab(i) { 10.464 } else { -9.183 };
    m.box_(IRON, FRAME, [0., 3.893, base], [1.404, 0.12, 2.381]);
    if !near {
        return;
    }
    for s in SIDES {
        for d in SIDES {
            let (x, z) = (s * 0.499, base + 0.811 * d);
            m.rod(STEEL, FRAME, [x, 3.91, z], [x, 4.098, z], 0.037, 8., 0.036, true);
            for k in 0..4 {
                let y = 3.949 + 0.036 * k as f64;
                m.rod(COATED, rgb(0x6c332b), [x, y, z], [x, y + 0.021, z], 0.072, 8., 0.044, true);
            }
            m.tube(
                STEEL,
                rgb(0xa94334),
                &[[x, 4.094, z], [x, 4.123, z], [s * 0.472, 4.123, base]],
                0.018,
                6.,
                false,
            );
        }
        m.box_(IRON, ALLOY, [s * 0.822, 3.944, base], [0.186, 0.195, 1.141]);
    }
}

fn chassis(m: &CoachMesh, i: usize, range: Range) {
    let a = start(i);
    let b = end(i);
    let z = (a + b) * 0.5;
    m.box_(IRON, FRAME, [0., 1.04, z], [3.149, 0.19, b - a - 0.014]);
    if cab(i) {
        m.box_(IRON, OIL, [0., 1.021, -9.659], [2.568, 0.201, 2.09]);
    }
    for (j, (z, l)) in [(-5.05, 1.478), (-3.35, 1.536), (-1.33, 2.273), (1.552, 3.174), (4.745, 2.468)]
        .into_iter()
        .enumerate()
    {
        let h = if cab(i) { 0.518 } else { 0.596 };
        let y = 0.946 - 0.5 * h;
        m.box_(IRON, if j % 2 == 0 { FRAME } else { OIL }, [0., y, z], [2.685, h, l]);
        if range != Near {
            continue;
        }
        for s in SIDES {
            m.box_(IRON, rgb(0x56565a), [s * 1.366, y, z], [0.05, h * 0.847, l * 0.956]);
            let at = side_at(s * 1.395);
            m.ring(RUBBERY, OIL, &at, z, y, l * 0.924, h * 0.779, 0.037, 0.014);
            if j % 2 == 0 {
                for n in 0..7 {
                    let v = y - 0.136 + n as f64 * 0.047;
                    m.sheet(IRON, SEAL, &at, z - 0.327 * l, v, z + 0.327 * l, v + 0.027, None);
                }
            }
            for d in SIDES {
                m.box_(STEEL, ALLOY, [s * 1.401, y + 0.086, z + d * 0.391 * l], [0.031, 0.08, 0.036]);
                m.box_(IRON, RUST, [s * 1.363, y - h * 0.424, z + d * 0.323 * l], [0.012, 0.018, 0.155]);
            }
        }
    }
}

fn axle(near: bool) -> Shapes {
    let m = mesh();
    let r = WHEEL * 0.5;
    let n = if near { 24. } else { 9. };
    m.rod(IRON, OIL, [-1.06, 0., 0.], [1.06, 0., 0.], 0.086, n, 0.086, true);
    for s in SIDES {
        let disk = |f, c, x0: f64, x1: f64, r| {
            m.rod(f, c, [s * x0, 0., 0.], [s * x1, 0., 0.], r, n, r, true);
        };
        disk(STEEL, ALLOY, 0.687, 0.801, r);
        disk(IRON, OIL, 0.798, 0.813, r - 0.028);
        if near {
            disk(STEEL, FRAME, 0.666, 0.687, r + 0.024);
            disk(IRON, rgb(0x756659), 0.808, 0.825, r - 0.105);
            disk(STEEL, FRAME, 0.82, 0.852, 0.198);
            disk(IRON, OIL, 0.852, 0.874, 0.127);
            disk(IRON, OIL, 0.318, 0.387, 0.271);
            disk(STEEL, ALLOY, 0.386, 0.403, 0.289);
            for j in 0..8 {
                let a = j as f64 * js::PI * 0.25;
                let (y, z) = (a.sin() * 0.244, a.cos() * 0.244);
                m.rod(RUBBERY, OIL, [s * 0.822, y, z], [s * 0.832, y, z], 0.025, 6., 0.029, true);
            }
        }
    }
    Shapes::pack(m, mesh(), mesh())
}

// 차축 상자를 기준으로 본 세로 댐퍼와 가로 링크 끝의 투영 거리비 약 0.67.
// 양 끝의 지지 구조는 대칭으로 추정했다. 차체 고정 부품이나 차륜 회전 마디에 섞지 않는다.
const DAMPER_Z: f64 = 0.794;
const LINK_Z: f64 = 0.574;
fn suspension(m: &CoachMesh, s: f64) {
    let silver = rgb(0xada99e);
    let line = |z| [s * 1.307, 0.472, z];
    m.rod(STEEL, silver, line(-LINK_Z), line(0.127), 0.061, 10., 0.061, false);
    m.rod(IRON, OIL, line(0.121), line(0.134), 0.064, 10., 0.064, true);
    m.rod(STEEL, ALLOY, line(0.132), line(LINK_Z), 0.052, 10., 0.052, false);
    for d in SIDES {
        let at = |x, y, z| [s * x, y, d * z];
        // 외측 가로 링크의 양단을 수직 핀과 갈래쇠로 고정한다.
        let pin = |h| at(1.307, h, LINK_Z);
        m.rod(IRON, FRAME, pin(0.402), pin(0.541), 0.072, 10., 0.072, true);
        for y in [0.389, 0.554] {
            m.box_(IRON, FRAME, at(1.243, y, LINK_Z), [0.273, 0.032, 0.139]);
            m.rod(STEEL, ALLOY, pin(y - 0.024), pin(y + 0.024), 0.034, 6., 0.034, true);
        }
        m.box_(IRON, FRAME, at(1.161, 0.488, LINK_Z), [0.083, 0.229, 0.122]);
        // 세로 댐퍼의 하부 받침, 양쪽 볼트, 상부 캡과 고무 부싱.
        let axis = |y| at(1.313, y, DAMPER_Z);
        m.box_(IRON, FRAME, at(1.174, 0.629, DAMPER_Z), [0.11, 0.562, 0.156]);
        for (y, w) in [(0.35, 0.213), (0.915, 0.174)] {
            m.box_(STEEL, ALLOY, at(1.263, y, DAMPER_Z), [0.295, 0.031, w]);
            for t in SIDES {
                let bolt = |h| at(1.322, h, DAMPER_Z + 0.34 * w * t);
                m.rod(STEEL, FRAME, bolt(y - 0.021), bolt(y + 0.025), 0.017, 6., 0.017, true);
            }
        }
        for (y0, y1, r, paint) in [
            (0.364, 0.401, 0.047, OIL),
            (0.399, 0.562, 0.044, ALLOY),
            (0.557, 0.848, 0.055, silver),
            (0.844, 0.87, 0.059, FRAME),
            (0.868, 0.902, 0.04, OIL),
        ] {
            m.rod(IRON, paint, axis(y0), axis(y1), r, 9., r, true);
        }
        m.box_(IRON, OIL, at(1.182, 0.719, 0.98), [0.131, 0.339, 0.112]);
        m.box_(STEEL, ALLOY, at(1.25, 0.784, 0.98), [0.011, 0.194, 0.086]);
        m.box_(COATED, rgb(0xc06047), at(1.256, 0.792, 0.98), [0.003, 0.043, 0.08]);
    }
}

fn truck(motor: bool, near: bool) -> Shapes {
    let m = mesh();
    m.box_(IRON, OIL, [0., 0.634, 0.], [2.044, 0.236, 0.547]);
    for s in SIDES {
        m.box_(IRON, FRAME, [s * 1.04, 0.596, 0.], [0.223, 0.236, 3.131]);
        if !near {
            continue;
        }
        let center = s * 1.046;
        for (h, r) in [(0.735, 0.232), (0.781, 0.249), (0.83, 0.231), (0.879, 0.253)] {
            m.rod(RUBBERY, OIL, [center, h, 0.], [center, h + 0.054, 0.], r, 16., r, true);
        }
        suspension(&m, s);
        if motor {
            m.rod(
                IRON,
                FRAME,
                [-0.56, 0.52, s * 0.698],
                [0.56, 0.52, s * 0.698],
                0.238,
                14.,
                0.238,
                true,
            );
        }
        for d in SIDES {
            let z = d * AXLES * 0.5;
            let v = |x| [s * x, 0.43, z];
            m.rod(IRON, OIL, v(0.944), v(1.151), 0.192, 14., 0.184, true);
            m.rod(IRON, rgb(0x65594c), v(1.151), v(1.193), 0.151, 12., 0.141, true);
            m.rod(IRON, FRAME, v(1.193), v(1.214), 0.098, 10., 0.101, true);
            m.rod(STEEL, RUST, v(1.214), v(1.252), 0.054, 10., 0.051, true);
            for k in 0..6 {
                let a = js::PI * k as f64 / 3.;
                let y = 0.43 + 0.119 * a.cos();
                let w = z + 0.119 * a.sin();
                m.rod(STEEL, ALLOY, [s * 1.177, y, w], [s * 1.214, y, w], 0.016, 6., 0.016, true);
            }
            let coil: Vec<_> = (0..=42)
                .map(|k| {
                    let a = js::PI * k as f64 / 4.;
                    [s * 1.065 + 0.116 * a.cos(), 0.606 + k as f64 * 0.007, z + 0.116 * a.sin()]
                })
                .collect();
            m.tube(IRON, rgb(0x494441), &coil, 0.024, 6., false);
            for y in [0.601, 0.898] {
                m.rod(IRON, FRAME, [center, y, z], [center, y + 0.039, z], 0.153, 13., 0.156, true);
            }
            m.box_(IRON, rgb(0x605e59), [s * 0.893, 0.461, z + 0.418 * d], [0.173, 0.306, 0.125]);
            m.tube(
                RUBBERY,
                SEAL,
                &[
                    v(1.241),
                    [s * 1.316, 0.332, z],
                    [s * 1.273, 0.224, z - 0.229 * d],
                    [s * 1.203, 0.284, z - 0.593 * d],
                    [s * 1.158, 0.484, z - 0.693 * d],
                ],
                0.012,
                6.,
                false,
            );
        }
    }
    Shapes::pack(m, mesh(), mesh())
}

fn shell(i: usize, range: Range, lights: Lights, wind: &CoachMesh) -> Shapes {
    let (mut m, g, t) = (mesh(), mesh(), mesh());
    // 붙이는 글자 마크의 면을 줄인다.
    m.distant = range == Far;
    for s in SIDES {
        if cab(i) {
            supply(&m, lights.cab);
            paint_face(&m, wind, s, range);
            features(&m, &g, &t, s, range, lights);
        }
        supply(&m, lights.saloon);
        side(&m, &g, i, s, range, lights);
        match range {
            Near => near_labels(&m, &t, i, s, lights.information),
            Mid => labels(&m, &t, i, s, lights.information),
            Far => (),
        }
    }
    gangway(&m, i, 1., range);
    if !cab(i) {
        gangway(&m, i, -1., range);
    }
    roof(&m, i, range);
    chassis(&m, i, range);
    m.outdoors();
    if range == Near {
        interior(&m, &g, i, lights);
    } else if range == Mid {
        supply(&m, lights.saloon);
        middle_lobby(&m, i);
    }
    if range == Far {
        for z in SPEC.cars[i].bogies {
            m.box_(IRON, OIL, [0., 0.591, z], [2.097, 0.347, 3.226]);
            for d in SIDES {
                let a = z + d * AXLES * 0.5;
                m.rod(
                    RUBBERY,
                    OIL,
                    [-0.816, WHEEL * 0.5, a],
                    [0.816, WHEEL * 0.5, a],
                    WHEEL * 0.5,
                    8.,
                    WHEEL * 0.5,
                    true,
                );
            }
        }
        if !cab(i) {
            let y = if i == 2 { 4.529 } else { 4.216 };
            m.tube(
                IRON,
                FRAME,
                &[[0., 4.096, -9.386], [0., (4.096 + y) * 0.5, -8.24], [0., y, -9.386]],
                0.037,
                5.,
                false,
            );
            m.box_(IRON, OIL, [0., y + 0.04, -9.386], [1.556, 0.061, 0.267]);
        }
    }
    Shapes::pack(m, g, t)
}

fn attach(model: &mut Model, list: &mut Vec<usize>, shapes: &Shapes, node: usize, turned: bool, visible: bool) {
    let body = BODY[turned as usize];
    for (g, material) in [(&shapes.body, body), (&shapes.glass, PANE), (&shapes.text, LABEL)] {
        if g.indices.is_empty() {
            continue;
        }
        let mut draw = Draw::new(Shape::Coach(g.clone()), material);
        (draw.node, draw.visible, draw.receive_shadow) = (node, visible, true);
        draw.cast_shadow = material == body;
        list.push(model.push(draw));
    }
}

fn pose([x, y, z]: V, roll: f64) -> Matrix4 {
    posed(v3(x, y, z), Euler::new(roll, 0., 0.))
}
fn joint(model: &mut Model, car: &mut Car, parent: usize, part: Part, home: Matrix4, motion: Motion, amount: f64) -> usize {
    let mut hinge = Joint {
        part,
        node: 0,
        home,
        motion,
    };
    hinge.node = model.node(parent, hinge.at(amount));
    car.joints.push(hinge);
    hinge.node
}

// 아래에서 위로 네 지점의 블레이드 중심. 평평한 막대가 앞유리 쪽을 뚫고 들지 않도록
// 유리 단면과 회전 끝점에 맞춰 중간을 휘었다. 좌우 장치의 축은 공통 조인트가 관리한다.
const BLADE: [V; 4] = [
    [0.553, 0.107, 0.126],
    [0.564, 0.272, 0.311],
    [0.593, 0.508, 0.586],
    [0.631, 0.754, 0.875],
];
fn mechanism(model: &mut Model, car: &mut Car, node: usize, i: usize) {
    for (slot, s) in SIDES.into_iter().enumerate() {
        for (level, (y, depth, travel)) in STEPS.into_iter().enumerate() {
            let pivot = pose([s * (HALF - depth * 0.5), y, door(i)], 0.);
            let child = joint(model, car, node, Part::Door(slot), pivot, Motion::Slide([s * travel, 0., 0.]), 0.);
            let m = mesh();
            tread(&m, s, level);
            let step = Shapes::pack(m, mesh(), mesh());
            attach(model, &mut car.near, &step, child, car.turned, false);
            attach(model, &mut car.middle, &step, child, car.turned, false);
        }
        if cab(i) {
            let origin = front(s, 0.049, 2.196, 0.058);
            let child = joint(
                model,
                car,
                node,
                Part::Wiper,
                pose(origin, 0.),
                // 경사면의 법선 둘레로 돌되 양쪽 블레이드 끝은 중앙에서 겹치지 않는다.
                Motion::Turn([0., -0.75, 7.0_f64.sqrt() * 0.25], s * 0.52),
                0.,
            );
            let m = mesh();
            m.rod(IRON, SEAL, [0., 0., 0.], [0., 0.035, -0.039], 0.044, 9., 0.032, true);
            let p = |x, y, z| [s * x, y, z];
            for k in [0., 0.042] {
                m.tube(
                    STEEL,
                    SEAL,
                    &[
                        p(k, 0.022, -0.033),
                        p(0.239 + k, 0.112, 0.059),
                        p(0.513 + k, 0.226, 0.221),
                        p(0.564, 0.272, 0.265),
                    ],
                    0.012,
                    7.,
                    false,
                );
            }
            let strip = |d: f64| BLADE.map(|[x, y, z]| p(x, y, z + d));
            m.tube(RUBBERY, SEAL, &strip(0.015), 0.006, 6., false);
            m.tube(IRON, FRAME, &strip(0.), 0.013, 7., false);
            m.rod(STEEL, FRAME, p(0.564, 0.272, 0.312), p(0.564, 0.272, 0.263), 0.026, 9., 0.022, true);
            for [x, y, z] in BLADE {
                m.rod(TRIM, SEAL, p(x, y, z), p(x, y, z + 0.015), 0.011, 7., 0.009, true);
            }
            let blade = Shapes::pack(m, mesh(), mesh());
            attach(model, &mut car.near, &blade, child, car.turned, false);
            attach(model, &mut car.middle, &blade, child, car.turned, false);
        }
    }
    if !cab(i) {
        // 같은 길이의 두 링크를 ±a로 접고, 집전판은 두 각도의 합을 상쇄해 수평을 유지한다.
        const LINK: f64 = 1.158;
        let mut parent = node;
        for (j, (offset, ratio)) in [([0., 4.096, -9.386], -1.), ([0., 0., LINK], 2.), ([0., 0., -LINK], -1.)]
            .into_iter()
            .enumerate()
        {
            let home = pose(offset, ratio * 0.051);
            parent = joint(
                model,
                car,
                parent,
                Part::Pantograph,
                home,
                Motion::Turn([1., 0., 0.], ratio * 0.139),
                if i == 2 { 1. } else { 0. },
            );
            let m = mesh();
            if j == 2 {
                for s in SIDES {
                    let z = s * 0.114;
                    m.tube(
                        STEEL,
                        OIL,
                        &[[-0.931, -0.128, z], [-0.766, 0.018, z], [0.766, 0.018, z], [0.931, -0.128, z]],
                        0.021,
                        7.,
                        false,
                    );
                    m.box_(IRON, SEAL, [0., 0.048, z], [1.491, 0.036, 0.06]);
                    m.box_(STEEL, FRAME, [s * 0.361, 0., 0.], [0.038, 0.046, 0.322]);
                }
            } else {
                let z = if j == 0 { LINK } else { -LINK };
                for s in SIDES {
                    let (a, b) = if j == 0 { (0.281, 0.119) } else { (0.064, 0.361) };
                    m.rod(STEEL, FRAME, [s * a, 0., 0.], [s * b, 0., z], 0.026, 7., 0.021, true);
                }
                m.rod(STEEL, OIL, [-0.321, 0., 0.], [0.321, 0., 0.], 0.038, 7., 0.038, true);
            }
            let arm = Shapes::pack(m, mesh(), mesh());
            attach(model, &mut car.near, &arm, parent, car.turned, false);
            attach(model, &mut car.middle, &arm, parent, car.turned, false);
        }
    }
}

/// 편성의 차례, 조작부 이름, 마디 번호, 원위치, 값이 1일 때의 운동.
/// 기관실 부품은 차체의 고정된 제어 위치에서 0~1로 조작한다. 역전기와 좌석은 중립에서 ±1.
pub(super) type Control = (usize, &'static str, usize, Matrix4, Motion);

fn build(far: bool, lights: Lights) -> (Detail, Vec<Control>) {
    let mut controls = Vec::new();
    let mut model = Model::default();
    let mut cars = Vec::new();
    for _ in LENGTHS {
        model.node(0, Matrix4::new());
    }
    let wheels = if far { None } else { Some([axle(true), axle(false)]) };
    let trucks = if far {
        None
    } else {
        Some([false, true].map(|p| [truck(p, true), truck(p, false)]))
    };
    for (i, plan) in SPEC.cars.iter().enumerate() {
        let turned = plan.turned;
        let mut car = Car { turned, ..Car::default() };
        let node = if turned {
            model.node(i + 1, posed(v3(0., 0., 0.), Euler::new(0., js::PI, 0.)))
        } else {
            i + 1
        };
        if far {
            attach(&mut model, &mut car.near, &shell(i, Far, lights, &mesh()), node, turned, true);
        } else {
            let wind = mesh();
            attach(&mut model, &mut car.near, &shell(i, Near, lights, &wind), node, turned, false);
            if let Some(boards) = service_boards(i, lights.information) {
                let sides = super::Arc::new(boards.take().body);
                let mut draw = Draw::new(Shape::Coach(sides), signs::MAEUM);
                (draw.node, draw.visible, draw.receive_shadow, draw.cast_shadow) = (node, false, true, false);
                car.near.push(model.push(draw));
            }
            if cab(i) {
                let mut draw = Draw::new(Shape::Coach(super::Arc::new(wind.take().body)), CAB_PANE);
                (draw.node, draw.visible, draw.receive_shadow, draw.cast_shadow) = (node, false, false, false);
                car.near.push(model.push(draw));
            }
            attach(&mut model, &mut car.middle, &shell(i, Mid, lights, &mesh()), node, turned, false);
        }
        let d = door(i);
        let home = if d > 0. { pose([0., 4., d], js::PI) } else { pose([0., 0., d], 0.) };
        car.leaves = Some(SIDES.map(|s| {
            let child = model.node(node, home);
            if far {
                attach(&mut model, &mut car.near, &leaf(s, d > 0., Far, lights), child, turned, true);
            } else {
                attach(&mut model, &mut car.near, &leaf(s, d > 0., Near, lights), child, turned, false);
                attach(&mut model, &mut car.middle, &leaf(s, d > 0., Mid, lights), child, turned, false);
            }
            (child, home)
        }));
        if let (Some(w), Some(t)) = (&wheels, &trucks) {
            for &z in &plan.bogies {
                let frame = joint(
                    &mut model,
                    &mut car,
                    node,
                    Part::Bogie,
                    pose([0., 0., z], 0.),
                    Motion::Turn([0., 1., 0.], 1.),
                    0.,
                );
                let truck = &t[(!cab(i)) as usize];
                attach(&mut model, &mut car.near, &truck[0], frame, turned, false);
                attach(&mut model, &mut car.middle, &truck[1], frame, turned, false);
                for s in SIDES {
                    let hub = joint(
                        &mut model,
                        &mut car,
                        frame,
                        Part::Wheels,
                        pose([0., WHEEL * 0.5, s * AXLES * 0.5], 0.),
                        Motion::Turn([1., 0., 0.], if turned { -1. } else { 1. }),
                        0.,
                    );
                    attach(&mut model, &mut car.near, &w[0], hub, turned, false);
                    attach(&mut model, &mut car.middle, &w[1], hub, turned, false);
                }
            }
            mechanism(&mut model, &mut car, node, i);
            if cab(i) {
                controls.extend(cab_controls(&mut model, &mut car, node, i, lights));
            }
        }
        cars.push(car);
    }
    (Detail { model, cars }, controls)
}

pub(super) fn make(kit: &Surfaces) -> Detail {
    make_with_lights(kit, RUNNING)
}
pub(super) fn make_with_lights(kit: &Surfaces, lights: Lights) -> Detail {
    make_with_controls(kit, lights).0
}
pub(super) fn make_with_controls(kit: &Surfaces, lights: Lights) -> (Detail, Vec<Control>) {
    materials(kit);
    build(false, lights)
}
pub(super) fn far(kit: &Surfaces) -> Model {
    materials(kit);
    build(true, RUNNING).0.model
}

const SPEED_ZERO: f64 = -0.761 * js::PI;
const SPEED_SWEEP: f64 = -1.48 * js::PI;
const SPEED_LENGTH: f64 = 0.077;
fn speed_mount() -> (V, f64) {
    let [[left, top, zt], [right, _, _], [_, bottom, zb], _] = CAB.screens[2].corners;
    let origin = [mix(left, right, 0.489), mix(bottom, top, 0.477), mix(zb, zt, 0.477) + 0.009];
    (origin, ((zt - zb) / (top - bottom)).atan())
}

// 바늘이 회전하는 경사면에서 방사형 눈금을 만든다. 눈금은 기존대로 화면보다 z 방향 3 mm 앞이다.
fn speed_marks(m: &CoachMesh) {
    let ([x, y, z], pitch) = speed_mount();
    // 경사진 면의 법선으로 되돌려 중심축이 바늘과 일치하게 한다.
    let (sy, cy) = pitch.sin_cos();
    let depth = 0.006 * cy;
    for j in 0..=20 {
        let angle = SPEED_ZERO + SPEED_SWEEP * (j as f64 / 20.);
        let (sin, cos) = angle.sin_cos();
        let (inner, half) = if j % 5 == 0 { (0.080, 0.0025) } else { (0.085, 0.0015) };
        let at = |r: f64, side: f64| {
            let along = r * sin + side * cos;
            [x + r * cos - side * sin, y + along * cy + depth * sy, z + along * sy - depth * cy]
        };
        m.quad(
            indoor(1.208),
            LIP,
            at(inner, -half),
            at(0.090, -half),
            at(0.090, half),
            at(inner, half),
            None,
            None,
            None,
        );
    }
}

// 흰 원형계의 바늘 두 개는 차량 z 방향으로 5 mm 떨어져 있다. 각각의 회전축과
// 눈금 평면이 만나는 점에서 시작해 굵은 눈금도 가장자리 대신 중심을 맞춘다.
fn pressure_marks(m: &CoachMesh, brake: bool) {
    let (start, sweep, lift, steps) = if brake {
        (-0.678 * js::PI, -1.314 * js::PI, 0.024, 16)
    } else {
        (-0.761 * js::PI, -1.48 * js::PI, 0.019, 64)
    };
    let (_, pitch) = speed_mount();
    let (sy, cy) = pitch.sin_cos();
    let z = -10.528 - (2.133 - 2.025) * 0.08 / 0.22 + lift;
    for j in 0..=steps {
        let major = !brake && j % 4 == 0;
        let depth = (lift - if major { 0.014 } else { 0.015 }) * cy;
        let (s, c) = (start + sweep * (j as f64 / steps as f64)).sin_cos();
        let at = |r: f64, side: f64| {
            let along = r * s + side * c;
            [
                0.145 + r * c - side * s,
                2.133 + along * cy + depth * sy,
                z + along * sy - depth * cy,
            ]
        };
        if major {
            m.quad(
                TRIM,
                FRAME,
                at(0.074, -0.002),
                at(0.082, -0.002),
                at(0.082, 0.002),
                at(0.074, 0.002),
                None,
                None,
                None,
            );
        } else if brake {
            m.rod(TRIM, rgb(0xb54645), at(0.058, 0.), at(0.063, 0.), 0.0014, 4., 0.0014, false);
        } else {
            m.rod(TRIM, FRAME, at(0.077, 0.), at(0.082, 0.), 0.0009, 4., 0.0009, false);
        }
    }
}

// 운전실 사진의 왼쪽 녹색 상태판, 편성도, 원형 속도계와 오른쪽 별도 화면.
// 문자와 값은 나중에 게임에서 바꿀 수 있도록 CAB과 같은 네 모서리를 사용한다.
fn instruments(m: &CoachMesh) {
    let amber = rgb(0xf89a35);
    for (k, screen) in CAB.screens.iter().enumerate() {
        let [[a, top, z0], [b, _, _], [_, bottom, z1], _] = screen.corners;
        let at = |offset: f64| move |x: f64, y: f64| [mix(a, b, x), mix(bottom, top, y), mix(z1, z0, y) + offset];
        m.sheet(TRIM, SEAL, &at(-0.002), -0.048, -0.067, 1.048, 1.067, None);
        m.sheet(
            indoor(0.769),
            [rgb(0x183329), rgb(0x8a959f), rgb(0x153e6b), rgb(0x182e44)][k],
            &at(0.),
            0.,
            0.,
            1.,
            1.,
            None,
        );
        let lamp = |x, y, w, h, c| m.sheet(indoor(1.208), c, &at(0.003), x, y, x + w, y + h, None);
        if k == 2 {
            speed_marks(m);
            lamp(0.362, 0.186, 0.221, 0.075, rgb(0x2d86bc));
        } else if k == 1 {
            for j in 0..4 {
                let x = 0.074 + j as f64 * 0.22;
                lamp(x, 0.578, 0.198, 0.224, rgb(0x233544));
                lamp(x + 0.019, 0.612, 0.159, 0.063, rgb(0x6ee378));
                lamp(x, 0.184, 0.154, 0.272, rgb(0x506678));
            }
        } else {
            for j in 0..6 {
                let y = j as f64 * 0.149 + 0.062;
                lamp(0.068, y, 0.591, 0.029, if k == 0 { rgb(0x77cb95) } else { rgb(0x90bde1) });
                lamp(0.763, y, 0.155, 0.078, if j == 1 { amber } else { rgb(0x67c776) });
            }
        }
        for j in 0..7 {
            lamp(
                0.04 + 0.133 * j as f64,
                -0.231,
                0.088,
                0.084,
                if j % 3 == 0 { amber } else { rgb(0xecc552) },
            );
        }
    }
    let at = |d: f64| move |x: f64, y: f64| [x, y, -10.528 - (y - 2.025) * 0.08 / 0.22 + d];
    for (k, c) in [0xe6322f, 0xeec453, 0x61cf75].into_iter().enumerate() {
        m.round(
            indoor(1.301),
            rgb(c),
            &at(0.008),
            -0.049,
            2.071 + 0.061 * k as f64,
            0.039,
            0.039,
            0.019,
            3.,
        );
    }
    for (d, r, c) in [(0.005, 0.103, SEAL), (0.01, 0.088, LIP)] {
        m.round(TRIM, c, &at(d), 0.145, 2.133, 2. * r, 2. * r, r, 6.);
    }
    pressure_marks(m, false);
    pressure_marks(m, true);
    m.ring(STEEL, ALLOY, &at(0.014), 0.145, 2.133, 0.20, 0.20, 0.099, 0.007);
    for s in SIDES {
        for d in SIDES {
            m.round(
                STEEL,
                ALLOY,
                &at(0.014),
                0.145 + s * 0.094,
                2.133 + d * 0.094,
                0.009,
                0.009,
                0.004,
                2.,
            );
        }
    }
    // 실제 사진의 신호등 위 적색 렌즈와 황색 기능 키. 눈금 글씨는 미확인이다.
    m.ring(IRON, ALLOY, &at(0.011), -0.049, 2.259, 0.06, 0.06, 0.03, 0.006);
    m.round(GLINT, rgb(0x891b21), &at(0.012), -0.049, 2.259, 0.048, 0.048, 0.024, 4.);
    for screen in CAB.screens {
        let [[a, b, _], [c, _, _], _, _] = screen.corners;
        for j in 0..7 {
            let x = mix(a, c, 0.084 + 0.133 * j as f64);
            m.ring(STEEL, FRAME, &at(0.004), x, 1.984, (c - a) * 0.112, 0.028, 0.003, 0.003);
        }
        for x in [a - 0.007, c + 0.007] {
            for y in [b + 0.009, 2.014] {
                m.round(STEEL, ALLOY, &at(0.003), x, y, 0.008, 0.008, 0.004, 2.);
            }
        }
    }
}

// 철도산업정보센터 2024-09-09 동해선 시운전 정면 사진. 열차정보·속도계 아래의 조작판,
// 오른쪽으로 꺾인 스위치 판, 봉 손잡이와 가림막을 참고했다. 사진에 가려진 좌측 레버의
// 기능, 역전기 위치, 압력계의 지시 범위, 손잡이 각도와 의자 이동량은 추정값이다.
const LEVERS: [(&str, f64, f64, f64, f64); 3] = [
    ("throttle", 0.038, -10.281, 0.145, -0.514),
    ("reverser", -0.106, -10.336, 0.089, 0.534),
    ("brake", -0.929, -10.283, 0.133, 0.601),
];
const TOGGLES: [(&str, f64, f64); 3] = [
    ("headlamp_switch", 0.607, -10.335),
    ("wiper_switch", 0.699, -10.315),
    ("cab_light_switch", 0.791, -10.295),
];
const BUTTONS: [(&str, f64, f64, u32); 4] = [
    ("emergency_stop", 0.475, -10.346, 0xbe2732),
    ("acknowledge", 0.382, -10.241, 0x40ab87),
    ("door_left", 0.503, -10.213, 0xffbe2e),
    ("door_right", 0.624, -10.185, 0x42b98f),
];

fn desk_fittings(m: &CoachMesh) {
    let panel = rgb(0x7d8287);
    let ivory = rgb(0xd7d4c3);
    for (name, x, z, _, _) in LEVERS {
        let short = name == "reverser";
        let span = if short { 0.174 } else { 0.244 };
        m.housing(TRIM, panel, [x, 1.937, z], [0.124, 0.024, span + 0.041], 0.011, 'y', 2.);
        m.housing(TRIM, SEAL, [x, 1.952, z], [0.048, 0.009, span], 0.007, 'y', 2.);
        m.rod(STEEL, FRAME, [x - 0.043, 1.956, z], [x + 0.043, 1.956, z], 0.022, 10., 0.022, true);
        // 레버 홈의 양쪽 알루미늄 가이드와 중립 단의 주황색 인덱스.
        for d in SIDES {
            m.box_(STEEL, ALLOY, [x + d * 0.026, 1.954, z], [0.004, 0.006, span]);
            m.box_(TRIM, rgb(0xd58c33), [x + d * 0.037, 1.955, z], [0.018, 0.003, 0.004]);
        }
        let count = match name {
            "throttle" => 4,
            "brake" => 7,
            _ => 2,
        };
        for k in 0..=count {
            // 움직이는 봉의 끝점과 같은 부호, 같은 각도로 눈금을 배치한다.
            let a = k as f64 / count as f64;
            let offset = match name {
                "throttle" => -0.145 * (0.514 * a).sin(),
                "brake" => 0.133 * (0.601 * a).sin(),
                _ => 0.089 * ((2. * a - 1.) * 0.534).sin(),
            };
            m.box_(
                TRIM,
                if k == 0 { rgb(0xffb56f) } else { LIP },
                [x + 0.04, 1.951, z + offset],
                [0.019, 0.004, 0.004],
            );
        }
        for d in SIDES {
            for s in SIDES {
                let p = |y| [x + d * 0.051, y, z + s * (span * 0.5 + 0.009)];
                m.rod(STEEL, ALLOY, p(1.949), p(1.954), 0.0045, 6., 0.004, true);
            }
        }
    }
    // 600 mm 가량 돌출된 운전대 모서리와 오른쪽 날개 판의 벌어진 각.
    let edge = |x: f64| -10.126 + 0.197 * (x - 0.3).max(0.);
    let wing = |x, y| [x, y, edge(x)];
    m.quad(
        TRIM,
        panel,
        wing(0.304, 1.929),
        wing(1.133, 1.929),
        [1.133, 1.929, -10.432],
        [0.304, 1.929, -10.486],
        None,
        None,
        None,
    );
    m.quad(
        TRIM,
        FRAME,
        wing(0.304, 1.929),
        wing(1.133, 1.929),
        wing(1.133, 1.842),
        wing(0.304, 1.842),
        None,
        None,
        None,
    );
    m.tube(
        TRIM,
        SEAL,
        &[wing(-1.109, 1.915), wing(0.301, 1.915), wing(1.135, 1.915)],
        0.015,
        9.,
        false,
    );
    for (name, x, z, _) in BUTTONS {
        let r = if name == "emergency_stop" { 0.05 } else { 0.032 };
        m.rod(STEEL, ALLOY, [x, 1.926, z], [x, 1.943, z], r, 14., r, true);
        m.rod(TRIM, SEAL, [x, 1.942, z], [x, 1.946, z], r * 0.91, 14., r * 0.89, true);
        m.box_(TRIM, LIP, [x, 1.933, z + r + 0.017], [0.052, 0.004, 0.012]);
        if name == "emergency_stop" {
            // 금속 보호대가 눌리는 비상 버섯형 버튼과 간섭하지 않게 11 mm 이상 이격한다.
            for s in SIDES {
                let px = x + s * 0.059;
                m.tube(
                    STEEL,
                    ALLOY,
                    &[
                        [px, 1.933, z - 0.04],
                        [px, 2.003, z - 0.037],
                        [px, 2.009, z],
                        [px, 2.003, z + 0.037],
                        [px, 1.933, z + 0.04],
                    ],
                    0.006,
                    8.,
                    false,
                );
            }
        }
    }
    m.housing(TRIM, rgb(0x42464b), [0.704, 1.937, -10.321], [0.308, 0.014, 0.159], 0.007, 'y', 2.);
    for (_, x, z) in TOGGLES {
        m.rod(STEEL, ALLOY, [x, 1.944, z], [x, 1.953, z], 0.025, 10., 0.023, true);
        m.rod(TRIM, SEAL, [x, 1.953, z], [x, 1.962, z], 0.013, 9., 0.011, true);
        for s in SIDES {
            m.box_(STEEL, ALLOY, [x + s * 0.03, 1.948, z], [0.005, 0.006, 0.051]);
            m.rod(
                TRIM,
                SEAL,
                [x + s * 0.03, 1.949, z - 0.021],
                [x + s * 0.03, 1.953, z - 0.021],
                0.003,
                5.,
                0.003,
                true,
            );
        }
        m.box_(TRIM, LIP, [x, 1.947, z + 0.034], [0.029, 0.004, 0.012]);
    }
    m.tube(
        STEEL,
        ALLOY,
        &[
            [0.19, 1.932, -10.424],
            [0.19, 2.004, -10.417],
            [0.19, 2.012, -10.207],
            [0.19, 1.932, -10.189],
        ],
        0.012,
        9.,
        false,
    );
    // 중앙의 빈 운전시각표 고정판. 실물 사진 속 문서 내용은 재현하지 않는다.
    m.housing(TRIM, FRAME, [-0.496, 1.936, -10.307], [0.48, 0.02, 0.311], 0.009, 'y', 3.);
    m.box_(TRIM, ivory, [-0.495, 1.948, -10.302], [0.422, 0.005, 0.276]);
    m.box_(STEEL, ALLOY, [-0.495, 1.953, -10.442], [0.287, 0.013, 0.027]);
    for j in 0..7 {
        let x = -0.821 + j as f64 * 0.073;
        let z = -10.463;
        m.rod(TRIM, SEAL, [x, 1.926, z], [x, 1.943, z], 0.023, 10., 0.023, true);
        m.rod(
            indoor(0.736),
            [rgb(0x46b882), rgb(0xae4140), ivory][j % 3],
            [x, 1.942, z],
            [x, 1.951, z],
            0.018,
            9.,
            0.016,
            true,
        );
    }
    // 좌측 통화기와 짧은 나선 코드. 손이 닿는 책상 아래쪽에는 고무 페달과 받침.
    m.housing(TRIM, SEAL, [-1.102, 1.966, -10.298], [0.074, 0.062, 0.267], 0.03, 'z', 3.);
    for d in SIDES {
        let z = -10.298 + 0.098 * d;
        m.rod(TRIM, SEAL, [-1.102, 1.929, z], [-1.102, 1.975, z], 0.049, 12., 0.04, true);
    }
    let spiral = (0..=74)
        .map(|k| {
            let a = k as f64 * js::PI * 0.33;
            [-1.163 + 0.013 * a.cos(), 1.962 + 0.013 * a.sin(), -10.178 - k as f64 * 0.0037]
        })
        .collect::<Vec<_>>();
    m.tube(TRIM, SEAL, &spiral, 0.004, 4., false);
    m.box_(TRIM, SEAL, [-0.481, 1.191, -10.213], [0.648, 0.062, 0.408]);
    for d in SIDES {
        let x = -0.479 + 0.155 * d;
        m.quad(
            TRIM,
            FRAME,
            [x - 0.095, 1.215, -10.054],
            [x + 0.095, 1.215, -10.054],
            [x + 0.095, 1.342, -10.291],
            [x - 0.095, 1.342, -10.291],
            None,
            None,
            None,
        );
        for j in 0..5 {
            m.box_(
                TRIM,
                SEAL,
                [x, 1.249 + 0.019 * j as f64, -10.104 - 0.0355 * j as f64],
                [0.173, 0.012, 0.011],
            );
        }
    }
    for x in [-0.682, -0.278] {
        m.box_(STEEL, FRAME, [x, FLOOR + 0.025, -9.61], [0.074, 0.049, 0.679]);
        m.box_(STEEL, ALLOY, [x, FLOOR + 0.053, -9.61], [0.033, 0.009, 0.611]);
    }
    for s in SIDES {
        // 경사진 앞유리 곁 A기둥과 접히는 상단 차양의 안내선.
        m.tube(
            CAB_LINING,
            FRAME,
            &[
                [s * 1.063, 2.327, -10.961],
                [s * 1.167, 2.532, -10.876],
                [s * 1.211, 3.175, -10.237],
                [s * 1.169, 3.292, -10.053],
            ],
            0.043,
            8.,
            false,
        );
        m.tube(
            TRIM,
            SEAL,
            &[
                [s * 1.031, 2.341, -11.151],
                [s * 1.116, 2.506, -11.026],
                [s * 1.116, 3.146, -10.324],
            ],
            0.018,
            7.,
            false,
        );
        m.rod(
            STEEL,
            FRAME,
            [s * 1.029, 2.781, -10.287],
            [s * 1.029, 3.198, -10.287],
            0.006,
            6.,
            0.006,
            true,
        );
        // 불투명한 뒤벽이 양쪽 내장재와 천장까지 닿아 객실의 흰 끝판이 틈새로 비치지 않는다.
        m.box_(CAB_LINING, CAB_WALL, [s * 0.896, 2.196, CAB_BACK], [1.128, 2.072, 0.073]);
    }
    m.box_(CAB_LINING, rgb(0x666f73), [0., 2.135, -7.363], [0.664, 1.945, 0.071]);
    m.box_(CAB_LINING, FRAME, [0., 3.169, -7.363], [0.664, 0.125, 0.071]);
    m.ring(CAB_LINING, FRAME, &flat_at(-7.403), 0., 2.133, 0.684, 1.959, 0.037, 0.019);
    m.box_(STEEL, ALLOY, [0.263, 2.081, -7.438], [0.124, 0.023, 0.061]);
}

fn cab_controls(model: &mut Model, car: &mut Car, parent: usize, i: usize, lights: Lights) -> Vec<Control> {
    let mut controls = Vec::with_capacity(17);
    let lit_mesh = || {
        let m = mesh();
        supply(&m, lights.cab);
        m
    };
    let mut install = |name: &'static str, owner: usize, home: Matrix4, motion: Motion, m: CoachMesh| {
        let node = model.node(owner, home);
        attach(model, &mut car.near, &Shapes::pack(m, mesh(), mesh()), node, car.turned, false);
        controls.push((i, name, node, home, motion));
        node
    };
    let across = [1., 0., 0.];
    for (name, x, z, h, angle) in LEVERS {
        let m = lit_mesh();
        let short = name == "reverser";
        let steel = if short { ALLOY } else { SEAL };
        m.rod(STEEL, ALLOY, [0., 0., 0.], [0., h, 0.], 0.012, 10., 0.009, true);
        for k in 0..4 {
            let y = 0.009 + 0.008 * k as f64;
            let r = 0.022 - k as f64 * 0.002;
            m.rod(RUBBERY, SEAL, [0., y, 0.], [0., y + 0.006, 0.], r, 8., r * 0.72, true);
        }
        if short {
            m.rod(STEEL, ALLOY, [-0.033, h, 0.], [0.034, h, 0.], 0.017, 12., 0.017, true);
            for s in SIDES {
                m.rod(TRIM, FRAME, [s * 0.028, h, 0.], [s * 0.032, h, 0.], 0.018, 10., 0.018, true);
            }
        } else {
            m.rod(TRIM, steel, [0., h - 0.047, 0.], [0., h, 0.], 0.017, 10., 0.023, true);
            ellipsoid(&m, TRIM, steel, [0., h, 0.], [0.036, 0.028, 0.029], 6);
            for k in 0..3 {
                let y = h - 0.045 + k as f64 * 0.009;
                m.rod(RUBBERY, OIL, [0., y, 0.], [0., y + 0.004, 0.], 0.022, 10., 0.022, true);
            }
            m.rod(TRIM, FRAME, [0., h + 0.025, 0.], [0., h + 0.029, 0.], 0.014, 9., 0.012, true);
        }
        install(name, parent, pose([x, 1.96, z], 0.), Motion::Turn(across, angle), m);
    }
    for (name, x, z) in TOGGLES {
        let m = lit_mesh();
        m.rod(STEEL, ALLOY, [0., 0., 0.], [0., 0.029, 0.], 0.007, 7., 0.006, true);
        m.rod(TRIM, SEAL, [0., 0.028, 0.], [0., 0.054, 0.], 0.011, 9., 0.009, true);
        install(name, parent, pose([x, 1.96, z], -0.385), Motion::Turn(across, 0.77), m);
    }
    for (name, x, z, c) in BUTTONS {
        let m = lit_mesh();
        let stop = name == "emergency_stop";
        let r = if stop { 0.041 } else { 0.022 };
        if stop {
            m.rod(STEEL, FRAME, [0., -0.021, 0.], [0., 0.027, 0.], 0.019, 11., 0.022, true);
            m.rod(TRIM, rgb(c), [0., 0.024, 0.], [0., 0.055, 0.], r * 0.83, 14., r, true);
            m.rod(TRIM, rgb(c), [0., 0.055, 0.], [0., 0.059, 0.], r, 14., r * 0.81, true);
        } else {
            m.rod(indoor(0.834), rgb(c), [0., -0.006, 0.], [0., 0.013, 0.], r, 12., r, true);
        }
        install(
            name,
            parent,
            pose([x, 1.946, z], 0.),
            Motion::Slide([0., if stop { -0.022 } else { -0.009 }, 0.]),
            m,
        );
    }
    // 액정 위의 속도 바늘 한 개, 바로 오른쪽 압력계 한 판의 복침. 틸트는 화면 기울기와 같다.
    let (speed_center, pitch) = speed_mount();
    let z = -10.528 - (2.133 - 2.025) * 0.08 / 0.22;
    for (name, origin, length, c) in [
        ("speed", speed_center, SPEED_LENGTH, rgb(0xffbd4c)),
        ("pressure_main", [0.145, 2.133, z + 0.019], 0.071, SEAL),
        ("pressure_brake", [0.145, 2.133, z + 0.024], 0.062, RED),
    ] {
        let m = lit_mesh();
        let f = if name == "speed" { indoor(1.57) } else { TRIM };
        // 한 축의 두 바늘은 지시량이 같아도 바깥 눈금과 안쪽 붉은 눈금을 가리킨다.
        let (t, sweep) = match name {
            "speed" => (SPEED_ZERO, SPEED_SWEEP),
            "pressure_brake" => (-0.678 * js::PI, -1.314 * js::PI),
            _ => (-0.761 * js::PI, -1.48 * js::PI),
        };
        let at = |r: f64| [r * t.cos(), r * t.sin(), 0.];
        // 복침 회전면의 법선 거리는 4.699 mm다. 뿌리 둘의 반지름 합을 4.4 mm로 둔다.
        let root = if name == "speed" { 0.0032 } else { 0.0022 };
        m.rod(f, c, at(-0.012), at(length), root, 7., 0.0013, true);
        m.rod(STEEL, FRAME, [0., 0., -0.001], [0., 0., 0.002], 0.007, 10., 0.006, true);
        install(name, parent, pose(origin, pitch), Motion::Turn([0., 0., 1.], sweep), m);
    }

    // 의자 이동 레일과 등받이 각도. 회전축은 좌판 뒤 힌지에 고정해 좌판과 함께 움직인다.
    let chair = rgb(0xb6a68d);
    let m = lit_mesh();
    m.box_(IRON, FRAME, [0., 0.079, 0.], [0.452, 0.052, 0.337]);
    m.rod(IRON, SEAL, [0., 0.088, 0.], [0., 0.328, 0.], 0.113, 14., 0.094, true);
    for j in 0..6 {
        let y = 0.126 + j as f64 * 0.03;
        m.rod(RUBBERY, OIL, [0., y, 0.], [0., y + 0.019, 0.], 0.119, 12., 0.111, true);
    }
    m.housing(TRIM, chair, [0., 0.411, -0.019], [0.536, 0.143, 0.523], 0.066, 'y', 4.);
    m.housing(TRIM, rgb(0xc4b499), [0., 0.457, -0.035], [0.419, 0.081, 0.453], 0.039, 'y', 3.);
    for s in SIDES {
        m.housing(TRIM, SEAL, [s * 0.307, 0.662, 0.024], [0.084, 0.065, 0.422], 0.03, 'z', 4.);
        m.box_(TRIM, FRAME, [s * 0.306, 0.548, 0.182], [0.041, 0.232, 0.061]);
        m.rod(
            STEEL,
            ALLOY,
            [s * 0.252, 0.419, 0.212],
            [s * 0.338, 0.419, 0.212],
            0.034,
            11.,
            0.032,
            true,
        );
    }
    for s in SIDES {
        m.tube(
            TRIM,
            rgb(0x8c795d),
            &[[s * 0.19, 0.491, 0.154], [s * 0.196, 0.491, -0.192], [s * 0.171, 0.478, -0.242]],
            0.003,
            5.,
            false,
        );
        let x = s * 0.241;
        m.box_(TRIM, FRAME, [x, 0.328, -0.021], [0.041, 0.063, 0.166]);
        for k in 0..3 {
            let z = -0.079 + k as f64 * 0.057;
            m.rod(TRIM, SEAL, [x, 0.33, z], [x + s * 0.034, 0.33, z], 0.019, 9., 0.017, true);
        }
    }
    m.tube(
        STEEL,
        FRAME,
        &[
            [-0.167, 0.319, -0.146],
            [-0.167, 0.298, -0.288],
            [0.167, 0.298, -0.288],
            [0.167, 0.319, -0.146],
        ],
        0.008,
        8.,
        false,
    );
    let seat = install(
        "seat",
        parent,
        pose([CAB.eyes[0][0], FLOOR, CAB.eyes[0][2] + 0.096], 0.),
        Motion::Slide([0., 0., 0.154]),
        m,
    );
    let back = lit_mesh();
    let sections = [
        [0., 0.234, 0.056],
        [0.068, 0.261, 0.042],
        [0.372, 0.279, 0.058],
        [0.697, 0.269, 0.096],
        [0.829, 0.223, 0.103],
        [0.928, 0.203, 0.106],
        [1.017, 0.164, 0.109],
        [1.045, 0.109, 0.112],
    ];
    let rows = sections.map(|[h, w, z]| {
        [
            [-1., 0.],
            [-0.938, -0.065],
            [-0.756, -0.094],
            [-0.547, -0.062],
            [0., -0.048],
            [0.547, -0.062],
            [0.756, -0.094],
            [0.938, -0.065],
            [1., 0.],
            [0.928, 0.057],
            [0., 0.074],
            [-0.928, 0.057],
            [-1., 0.],
        ]
        .into_iter()
        .map(|[x, d]| [w * x, h, z + d])
        .collect::<Vec<V>>()
    });
    skin(&back, TRIM, chair, &rows, |p| [0., p[1], 0.071]);
    for s in SIDES {
        let seam = sections.map(|[h, w, z]| [s * w * 0.752, h, z - 0.095]);
        back.tube(TRIM, rgb(0x837765), &seam, 0.0035, 5., false);
    }
    back.housing(TRIM, chair, [0., 1.03, 0.107], [0.282, 0.045, 0.143], 0.02, 'y', 3.);
    back.housing(TRIM, rgb(0xb09d7e), [0., 0.898, 0.026], [0.319, 0.228, 0.089], 0.042, 'z', 4.);
    back.tube(
        TRIM,
        rgb(0x857358),
        &[
            [-0.204, 0.815, 0.027],
            [-0.152, 0.814, -0.003],
            [0., 0.813, -0.008],
            [0.152, 0.814, -0.003],
            [0.204, 0.815, 0.027],
        ],
        0.003,
        6.,
        false,
    );
    install("seat_back", seat, pose([0., 0.419, 0.212], 0.), Motion::Turn(across, 0.135), back);

    // 와이퍼는 이미 차체 마디에 있으므로 같은 축과 운동을 가리킨다.
    let mut wipers = car.joints().iter().filter(|j| j.part == Part::Wiper);
    for name in ["wiper_left", "wiper_right"] {
        if let Some(w) = wipers.next() {
            controls.push((i, name, w.node, w.home, w.motion));
        }
    }
    controls
}

// 시운전 사진과 측·정면 사진의 운전자 눈높이 위 흰 차광막, 창 아랫단의 곡면과
// 송풍 틈. 계기판 위에서 앞창 아래로 가며 낮아져 운전석 시야를 가로막지 않는다.
fn coaming(m: &CoachMesh) {
    let section = |q: f64| {
        let x = q * 1.178;
        let k = q * q;
        [
            [x, 2.314, -10.612],
            [x, 2.337, -10.677 + 0.031 * k],
            [x * 0.979, 2.315 - 0.025 * k, -10.944 + 0.115 * k],
            [x * 0.915, 2.279 - 0.066 * k, -11.301 + 0.181 * k],
            [x * 0.839, 2.237 - 0.051 * k, -11.444 + 0.189 * k],
        ]
    };
    for k in 0..30 {
        let (a, b) = (section(k as f64 / 15. - 1.), section((k + 1) as f64 / 15. - 1.));
        for j in 0..4 {
            m.quad(
                TRIM,
                if j == 0 || j == 3 { SEAL } else { rgb(0x43494f) },
                a[j],
                b[j],
                b[j + 1],
                a[j + 1],
                None,
                None,
                None,
            );
        }
    }
    for s in SIDES {
        for k in 0..17 {
            let x = s * (0.152 + 0.041 * k as f64);
            let k = (x / 1.16).powi(2);
            m.rod(
                TRIM,
                SEAL,
                [x, 2.334 - 0.014 * k, -10.801 + 0.051 * k],
                [x, 2.319 - 0.023 * k, -10.939 + 0.115 * k],
                0.005,
                5.,
                0.005,
                false,
            );
        }
        // 쐐기창 둘레는 cab_liner가 내측 테에 맞춰 닫고 아래쪽 팔걸이와 위 수납부만 돌출한다.
        m.box_(CAB_LINING, CAB_WALL, [s * 1.366, 1.828, -9.419], [0.161, 1.34, 1.582]);
        m.box_(CAB_LINING, CAB_WALL, [s * 1.39, 3.163, -9.011], [0.179, 0.095, 0.784]);
        m.box_(TRIM, FRAME, [s * 1.18, 3.123, -9.809], [0.166, 0.283, 0.894]);
        let a = |z: f64, y: f64| [s * 1.448, y, z];
        m.tube(
            CAB_LINING,
            FRAME,
            &[a(-9.376, 2.514), a(-9.347, 2.462), a(-8.733, 2.462), a(-8.662, 2.509)],
            0.026,
            7.,
            false,
        );
        m.box_(CAB_LINING, CAB_WALL, [s * 1.39, 2.806, -8.638], [0.173, 0.65, 0.056]);
        m.box_(TRIM, SEAL, [s * 1.292, 2.376, -8.995], [0.061, 0.045, 0.554]);
        m.rod(
            STEEL,
            ALLOY,
            [s * 1.293, 2.412, -9.176],
            [s * 1.293, 2.412, -8.782],
            0.013,
            8.,
            0.013,
            true,
        );

        // 차광막 롤러 구동부와 상부 고정물.
        m.housing(
            TRIM,
            rgb(0xc8c7bd),
            [s * 1.049, 3.188, -10.26],
            [0.071, 0.129, 0.165],
            0.021,
            'x',
            3.,
        );
        m.rod(
            IRON,
            FRAME,
            [s * 1.084, 3.19, -10.32],
            [s * 1.027, 3.19, -10.32],
            0.036,
            10.,
            0.032,
            true,
        );
        m.box_(TRIM, SEAL, [s * 0.543, 3.222, -10.236], [0.936, 0.025, 0.058]);
        m.box_(TRIM, rgb(0xd6d5cf), [s * 0.536, 3.233, -10.163], [0.92, 0.021, 0.119]);
        let light = |y| [s * 0.551, y, -9.808];
        m.rod(TRIM, FRAME, light(3.249), light(3.216), 0.087, 13., 0.071, true);
        m.rod(indoor(0.772), rgb(0xfff7df), light(3.217), light(3.211), 0.058, 13., 0.058, true);
    }
}

fn cab_room(m: &CoachMesh) {
    m.box_(TRIM, FRAME, [0., FLOOR - 0.041, -9.923], [2.773, 0.082, 2.636]);
    m.box_(TRIM, rgb(0x434954), [0., 1.532, -10.721], [2.423, 0.756, 0.64]);
    m.housing(TRIM, rgb(0x5a6169), [0., 1.862, -10.555], [2.466, 0.126, 0.883], 0.051, 'y', 3.);
    let at = |x: f64, y: f64| [x, y, -10.528 - (y - 2.025) * 0.08 / 0.22 - 0.012];
    m.sheet(TRIM, rgb(0x20242b), &at, -1.172, 1.914, 1.172, 2.307, None);
    coaming(m);
    instruments(m);
    desk_fittings(m);
    for s in SIDES {
        m.box_(CAB_LINING, FRAME, [s * 1.173, 3.197, -8.948], [0.307, 0.134, 0.719]);
        m.box_(indoor(0.831), rgb(0xfff9e8), [s * 0.827, 3.215, -9.231], [0.206, 0.037, 0.798]);
    }
    m.box_(CAB_LINING, FRAME, [0., 3.282, -9.434], [2.434, 0.074, 1.559]);
    // 승무원문 위쪽도 운전실 천장이다. 앞 천장과 맞물리고 반대쪽은 칸막이까지 닿는다.
    let start = JOIN - 0.05;
    m.box_(
        CAB_LINING,
        FRAME,
        [0., 3.253, (start + CAB_BACK) * 0.5],
        [2.951, 0.056, CAB_BACK - start],
    );
    m.rod(TRIM, LIP, [-1.06, 3.19, -10.319], [1.06, 3.19, -10.319], 0.053, 12., 0.053, true);
    m.box_(TRIM, rgb(0xabaeab), [0., 3.078, -10.305], [2.044, 0.218, 0.014]);
    m.box_(TRIM, SEAL, [0., 2.961, -10.304], [2.039, 0.018, 0.023]);
    m.housing(TRIM, SEAL, [0., 3.127, -10.382], [0.132, 0.138, 0.101], 0.017, 'z', 3.);
    m.rod(IRON, FRAME, [0., 3.127, -10.416], [0., 3.127, -10.465], 0.042, 12., 0.037, true);
    m.rod(GLINT, SEAL, [0., 3.127, -10.465], [0., 3.127, -10.473], 0.03, 12., 0.028, true);
}

fn partition(m: &CoachMesh, g: &CoachMesh, z: f64, solid: bool, lights: Lights) {
    for s in SIDES {
        m.box_(TRIM, LIP, [s * 0.959, 2.2, z], [1.005, 2.08, 0.081]);
        m.box_(TRIM, FRAME, [s * 0.447, 2.1, z], [0.028, 1.876, 0.087]);
    }
    m.box_(TRIM, LIP, [0., 3.136, z], [0.925, 0.211, 0.089]);
    m.box_(TRIM, SEAL, [0., 3.109, z], [0.691, 0.141, 0.102]);
    supply(m, lights.information);
    for d in SIDES {
        for j in 0..9 {
            m.box_(
                indoor(1.17),
                if lights.information { rgb(0x86efab) } else { SEAL },
                [-0.269 + j as f64 * 0.067, 3.11, z + d * 0.052],
                [0.044, 0.044, 0.006],
            );
        }
    }
    supply(m, lights.saloon);
    if solid {
        m.box_(TRIM, rgb(0xb9b9b8), [0., 2.102, z], [0.856, 1.883, 0.057]);
        m.box_(STEEL, FRAME, [0.327, 2.041, z], [0.102, 0.04, 0.16]);
    } else {
        g.sheet(GLINT, rgb(0xbfcbd0), &flat_at(z), -0.429, FLOOR, 0.429, 3.026, None);
        for y in [1.819, 1.927] {
            m.box_(TRIM, rgb(0xe6e7e2), [0., y, z], [0.844, 0.039, 0.009]);
        }
    }
}

fn racks(m: &CoachMesh, s: f64, z: f64) {
    for d in SIDES {
        m.box_(TRIM, LIP, [s * 0.923, 1.922, z + d * 0.326], [1.011, 1.521, 0.049]);
    }
    m.box_(STEEL, ALLOY, [s * 0.923, FLOOR + 0.026, z], [1.004, 0.048, 0.612]);
    for k in 0..8 {
        m.box_(
            STEEL,
            ALLOY,
            [s * 0.919, 1.882, z - 0.291 + k as f64 * 0.083],
            [1.002, 0.029, 0.024],
        );
    }
    m.box_(STEEL, ALLOY, [s * 0.424, 1.881, z], [0.029, 0.037, 0.643]);
    m.housing(TRIM, rgb(0x565d74), [s * 0.943, 1.418, z], [0.52, 0.466, 0.351], 0.052, 'x', 2.);
    m.box_(TRIM, SEAL, [s * 0.943, 1.651, z], [0.021, 0.031, 0.126]);
}

// 간편형도 열린 문 앞에서는 반대쪽 외판 대신 승강대 안이 보인다.
// 근경 옆막이 안쪽 경계(문 중심에서 0.527 m, 통로 중심에서 0.4975 m)를
// 유지해 좌우 문 사이와 차간 통로를 비운다. 객실 쪽은 첫 창 앞에서 끝낸다.
fn middle_lobby(m: &CoachMesh, i: usize) {
    let z = door(i);
    let endward = z.signum();
    let (end_run, seat_run) = (1., 1.35);
    let center = z + endward * (end_run - seat_run) * 0.5;
    let length = end_run + seat_run;
    let h = 3.172 - FLOOR;
    m.box_(TRIM, rgb(0x724747), [0., FLOOR - 0.016, center], [3.148, 0.032, length]);
    m.box_(TRIM, LIP, [0., 3.2, center], [3.148, 0.056, length]);
    for s in SIDES {
        for d in SIDES {
            let run = if d == endward { end_run } else { seat_run };
            let y = FLOOR + 0.5 * h;
            m.box_(TRIM, ALLOY, [s * 1.51, y, z + d * 0.5], [0.124, h, 0.059]);
            let post = [s * 0.979, y, z + d * (run + 0.527) * 0.5];
            m.box_(TRIM, LIP, post, [0.963, h, run - 0.527]);
        }
    }
}

fn lobby(m: &CoachMesh, i: usize) {
    let z = door(i);
    let sign = z.signum();
    let steel = rgb(0xadaeaf);
    m.box_(TRIM, rgb(0x724747), [0., FLOOR - 0.009, z], [3.077, 0.033, 1.595]);
    for s in SIDES {
        m.ring(STEEL, steel, &top_at(FLOOR + 0.009), s * 0.917, z, 1.065, 0.887, 0.034, 0.036);
        for d in SIDES {
            let w = z + d * 0.579;
            let at = |x, y| [s * x, y, w];
            m.box_(TRIM, LIP, at(0.979, 2.137), [0.963, 1.938, 0.104]);
            m.tube(
                STEEL,
                steel,
                &[
                    at(1.396, 1.407),
                    [s * 1.396, 1.449, w - d * 0.099],
                    [s * 1.396, 2.281, w - d * 0.099],
                    at(1.396, 2.349),
                ],
                0.021,
                8.,
                false,
            );
            m.rod(
                indoor(1.8),
                LIP,
                at(1.312, 1.272),
                [s * 1.312, 1.272, w - d * 0.063],
                0.044,
                10.,
                0.042,
                true,
            );
        }
        let q = z - sign * 0.479;
        m.box_(TRIM, ALLOY, [s * 1.21, 2.51, q], [0.118, 0.49, 0.045]);
        for j in 0..4 {
            m.rod(
                indoor(1.08),
                [0x4dc882, 0x515153, 0xd33e47, 0xedc057].map(rgb)[j],
                [s * 1.206, 2.353 + j as f64 * 0.096, q],
                [s * 1.206, 2.353 + j as f64 * 0.096, q + sign * 0.035],
                0.026,
                8.,
                0.026,
                true,
            );
        }
        if i != 0 {
            m.box_(TRIM, FRAME, [s * 0.806, 1.611, q], [0.442, 0.373, 0.145]);
            m.box_(TRIM, LIP, [s * 0.806, 1.611, q + sign * 0.073], [0.451, 0.282, 0.035]);
        }
        let p = [s * 0.692, 1.318, z + sign * 0.488];
        m.rod(TRIM, rgb(0xaf2826), p, [p[0], 1.694, p[2]], 0.072, 9., 0.078, true);
        m.box_(TRIM, SEAL, [p[0], 1.731, p[2]], [0.154, 0.042, 0.057]);
    }
    // 1호차 장애인 화장실, 2호차 자동판매기, 3호차 수유실, 4호차 남녀 화장실.
    let (lo, hi) = [(7.983, 10.226), (9.533, 11.526), (-11.526, -9.179), (8.842, 10.236)][i];
    let c = (lo + hi) * 0.5;
    for s in SIDES {
        let wall = if i == 0 && s < 0. { 0.761 } else { 0.506 };
        let x = 0.5 * (wall + 1.439);
        let tint = if i == 1 && s < 0. { rgb(0x284271) } else { rgb(0xe3e3df) };
        m.box_(TRIM, tint, [x * s, 2.153, c], [1.439 - wall, 1.982, hi - lo]);
        let at = |d: f64| side_at((wall - d) * s);
        if i == 1 && s < 0. {
            m.round(indoor(1.113), LIP, &at(0.021), c, 2.531, 0.932, 0.627, 0.073, 3.);
            for j in 0..5 {
                for k in 0..3 {
                    let y = 2.32 + k as f64 * 0.183;
                    let z = c - 0.339 + j as f64 * 0.136;
                    m.sheet(TRIM, [RED, MASK, rgb(0xecc455)][k], &at(0.032), z, y, z + 0.062, y + 0.112, None);
                }
            }
            m.round(TRIM, SEAL, &at(0.021), c, 1.613, 0.513, 0.218, 0.04, 2.);
        } else {
            m.ring(IRON, ALLOY, &at(0.004), c, 2.126, 0.917, 1.846, 0.047, 0.022);
            m.box_(STEEL, FRAME, at(0.034)(c + 0.354, 2.037), [0.047, 0.193, 0.032]);
            m.box_(TRIM, rgb(0x344b65), at(0.01)(c, 2.604), [0.019, 0.173, 0.163]);
            m.box_(indoor(0.907), rgb(0x66c375), at(0.017)(c, 2.878), [0.012, 0.047, 0.147]);
        }
    }
    match i {
        0 => {
            racks(m, 1., 7.28);
            m.ring(TRIM, ALLOY, &top_at(FLOOR + 0.008), -0.857, 7.268, 0.852, 1.214, 0.021, 0.033);
            m.box_(TRIM, LIP, [-0.69, 2.159, 8.867], [0.17, 0.419, 0.441]);
            m.box_(TRIM, RED, [-0.609, 2.159, 8.867], [0.017, 0.278, 0.261]);
        }
        1 => racks(m, 1., -8.78),
        2 => {
            for s in SIDES {
                racks(m, s, 9.229);
            }
        }
        _ => racks(m, -1., 8.136),
    }
}

fn seated(i: usize, j: usize, s: f64, k: usize) -> bool {
    // 1호차 14B는 비우고 바로 뒤 15A는 전동 휠체어 결박 공간으로 둔다.
    pair(i, j, s) && !(i == 0 && j == 13 && s < 0. && k == 0)
}

// 바닥 높이, 반폭, 천 앞면, 뒷판. 좌판 중심에서 승객이 보는 쪽을 +로 한다.
// 옆모습의 들어간 목과 앞으로 다시 나오는 머리 받침은 일반실 사진의 비례로 추정.
const PAD: [[f64; 4]; 10] = [
    [0.342, 0.228, -0.102, -0.215],
    [0.520, 0.239, -0.139, -0.273],
    [0.695, 0.229, -0.190, -0.326],
    [0.820, 0.210, -0.234, -0.364],
    [0.929, 0.210, -0.261, -0.393],
    [0.999, 0.232, -0.260, -0.414],
    [1.078, 0.242, -0.268, -0.427],
    [1.143, 0.235, -0.302, -0.424],
    [1.180, 0.219, -0.333, -0.412],
    [1.193, 0.192, -0.359, -0.398],
];
const CLOTH: f64 = rgb(0x5a5863);
const CAP_HALF: f64 = 0.114;

fn pad_at(h: f64, face: usize) -> f64 {
    let k = PAD.partition_point(|r| r[0] < h).clamp(1, PAD.len() - 1);
    let (lo, hi) = (PAD[k - 1], PAD[k]);
    mix(lo[face], hi[face], (h - lo[0]) / (hi[0] - lo[0]))
}

fn chair_back(m: &CoachMesh, x: f64, z: f64, f: f64, handle: Option<f64>) {
    let p = |u, h, d| [x + f * u, FLOOR + h, z + f * d];
    let rings = PAD.map(|[h, w, a, b]| {
        let mid = mix(a, b, 0.45);
        let bevel = (0.3 * (a - b)).min(0.017);
        [
            p(-w, h, mid),
            p(0.014 - w, h, a - 0.008),
            p(0.036 - w, h, a),
            p(w - 0.036, h, a),
            p(w - 0.014, h, a - 0.008),
            p(w, h, mid),
            p(w - 0.006, h, b + bevel),
            p(w - 0.025, h, b),
            p(0.025 - w, h, b),
            p(0.006 - w, h, b + bevel),
        ]
    });
    // 폭 방향 이음과 위아래 단면이 같은 정점을 쓰도록 한다.
    let n = rings[0].len();
    let last = rings.len() - 1;
    let mut faces = Vec::with_capacity(6 * (n * last + n - 2));
    let mut corners = Vec::with_capacity(n * (rings.len() + 2));
    let fabric = linear(CLOTH);
    let casing = linear(rgb(0x98999d));
    for (i, ring) in rings.iter().enumerate() {
        for j in 0..n {
            let k = (j + 1) % n;
            let across = minus(ring[k], ring[(j + n - 1) % n]);
            let along = minus(rings[(i + 1).min(last)][j], rings[i.saturating_sub(1)][j]);
            corners.push([ring[j], normalize(cross(across, along)), if j < 6 { fabric } else { casing }]);
            if i < last {
                let a = (i * n + j) as u32;
                let b = (i * n + k) as u32;
                let stride = n as u32;
                faces.extend([a, b, b + stride, a, b + stride, a + stride]);
            }
        }
    }
    for (i, y) in [(last, 1.), (0, -1.)] {
        let start = corners.len() as u32;
        corners.extend(rings[i].map(|at| [at, [0., y, 0.], fabric]));
        for j in 1..n as u32 - 1 {
            let a = start + j;
            faces.extend(if i == 0 { [start, a + 1, a] } else { [start, a, a + 1] });
        }
    }
    m.moulded(indoor(0.44), corners.into_iter(), &faces);
    // 흰 덮개는 앞에 길고, 꼭대기를 지나 뒤쪽 외피에 조금만 걸친다.
    let hem = |y, d| [p(-CAP_HALF, y, d), p(CAP_HALF, y, d)];
    let mut fold = Vec::with_capacity(11);
    let mut edge = |h: f64, d: f64, dy: f64, dz: f64| fold.push((hem(h, d), hem(h + dy, d + dz)));
    edge(0.965, pad_at(0.965, 2), 0., 0.003);
    for &[h, _, a, _] in &PAD[5..] {
        edge(h, a, 0., 0.003);
    }
    let [h, _, a, b] = PAD[last];
    edge(h, a, 0.003, 0.);
    edge(h, b, 0.003, 0.);
    edge(h, b, 0., -0.003);
    edge(PAD[last - 1][0], PAD[last - 1][3], 0., -0.003);
    edge(1.162, pad_at(1.162, 3), 0., -0.003);
    for pair in fold.windows(2) {
        let ((lo, outer), (hi, next)) = (pair[0], pair[1]);
        m.loft(indoor(0.58), rgb(0xeeeae6), &outer, &next, false);
        if lo == hi {
            // 꼭짓점을 돌 때 안쪽은 제자리다. 옆단의 넓이가 0인 삼각형을 만들지 않는다.
            m.tri(TRIM, LIP, lo[0], outer[0], next[0]);
            m.tri(TRIM, LIP, outer[1], lo[1], next[1]);
        } else {
            m.loft(TRIM, LIP, &[lo[0], outer[0]], &[hi[0], next[0]], false);
            m.loft(TRIM, LIP, &[outer[1], lo[1]], &[next[1], hi[1]], false);
        }
    }
    m.loft(TRIM, LIP, &fold[0].0, &fold[0].1, false);
    let (lo, outer) = fold.last().unwrap();
    m.loft(TRIM, LIP, outer, lo, false);
    if let Some(side) = handle {
        let grip = |dx: f64, h| p(f * side * 0.164 + dx, h, -0.375);
        m.tube(
            TRIM,
            SEAL,
            &[
                grip(-0.022, 1.17),
                grip(-0.02, 1.213),
                grip(0., 1.223),
                grip(0.02, 1.213),
                grip(0.022, 1.17),
            ],
            0.012,
            6.,
            false,
        );
    }
    // 바탕의 작은 황회색·적갈색 점은 앞면을 따라간다.
    let weave = |u: f64, h| p(u, h, pad_at(h, 2) + 0.0012);
    for j in 0..8 {
        let h = 0.493 + j as f64 * 0.061;
        for k in -3..=3 {
            let u = k as f64 * 0.05;
            let color = if (j + k) % 3 == 0 { 0x9a6666 } else { 0xb8ad91 };
            m.sheet(TRIM, rgb(color), &weave, u - 0.005, h, u + 0.005, h + 0.005, None);
        }
    }
    // 뒷판을 따라 붙는 오목한 사각 홈과 접힌 식탁. 아래·위 모서리도 등판의 기울기를 따른다.
    for (lo, hi, half, delta, color, raised) in [
        (0.495, 0.735, 0.182, 0.008, FRAME, true),
        (0.787, 1.127, 0.163, 0.001, rgb(0x484c56), false),
        (0.81, 1.037, 0.149, 0.007, rgb(0x737680), true),
        (0.82, 0.839, 0.108, 0.008, OIL, false),
    ] {
        let back = |h, d| [p(half, h, pad_at(h, 3) - d), p(-half, h, pad_at(h, 3) - d)];
        for pair in PAD.windows(2) {
            let a = pair[0][0].max(lo);
            let b = pair[1][0].min(hi);
            if a < b {
                let (u, v) = (back(a, delta), back(b, delta));
                m.loft(TRIM, color, &u, &v, false);
                if raised {
                    let (base, top) = (back(a, 0.), back(b, 0.));
                    m.loft(TRIM, FRAME, &[base[0], u[0]], &[top[0], v[0]], false);
                    m.loft(TRIM, FRAME, &[u[1], base[1]], &[v[1], top[1]], false);
                }
            }
        }
        if raised {
            m.loft(TRIM, FRAME, &back(lo, 0.), &back(lo, delta), false);
            m.loft(TRIM, FRAME, &back(hi, delta), &back(hi, 0.), false);
        }
    }
}

fn reading_lamps(m: &CoachMesh, s: f64, z: f64) {
    // 선반 밑에 나란한 두 등. 각 소켓 옆의 작은 누름단추는 켜진 테두리만 녹색이다.
    let rim = |[x, y, z]: V, r: f64| -> [V; 8] {
        std::array::from_fn(|j| {
            let a = j as f64 * js::PI / 4.;
            [x - r * a.sin(), y, z + r * a.cos()]
        })
    };
    let disk = |finish, color, points: &[V; 8]| {
        for i in 1..points.len() - 1 {
            m.tri(finish, color, points[0], points[i], points[i + 1]);
        }
    };
    for t in SIDES {
        let x = s * (1.113 + t * 0.063);
        m.box_(TRIM, ALLOY, [x, 2.849, z], [0.124, 0.035, 0.097]);
        let lamp = |y| [x - s * 0.022, y, z];
        let lens = rim(lamp(2.802), 0.022);
        let bezel = rim(lamp(2.813), 0.031);
        m.loft(TRIM, FRAME, &rim(lamp(2.832), 0.036), &bezel, true);
        m.loft(indoor(0.939), LIP, &bezel, &lens, true);
        disk(indoor(0.939), LIP, &lens);
        let button = |y| [x + s * 0.034, y, z + s * 0.017];
        let key = rim(button(2.824), 0.01);
        m.loft(indoor(0.97), rgb(0x64c894), &rim(button(2.832), 0.014), &key, true);
        disk(TRIM, FRAME, &key);
    }
}

fn saloon(m: &CoachMesh, i: usize, s: f64) {
    let f = if SPEC.cars[i].turned { 1. } else { -1. };
    let mut people = 0;
    for j in 0..ROWS[i] {
        let z = row(i, j);
        if !pair(i, j, s) {
            continue;
        }
        for (k, offset) in [0.607, 1.143].into_iter().enumerate() {
            if !seated(i, j, s, k) {
                continue;
            }
            let x = s * offset;
            seat_cushion(m, [x, FLOOR, z], f, CLOTH, 0.516);
            chair_back(m, x, z, f, (k == 0).then_some(-s));
            m.box_(indoor(0.32), rgb(0x73787a), [x, FLOOR + 0.17, z], [0.07, 0.34, 0.32]);
            let arm = x + if k == 0 { -s * 0.253 } else { s * 0.253 };
            m.box_(TRIM, ALLOY, [arm, FLOOR + 0.62, z + f * 0.024], [0.05, 0.047, 0.403]);
            m.box_(TRIM, CLOTH, [arm, FLOOR + 0.644, z + f * 0.028], [0.038, 0.005, 0.385]);
            m.box_(TRIM, ALLOY, [arm, FLOOR + 0.485, z - f * 0.08], [0.037, 0.235, 0.107]);
            if people < 4 && (j * 7 + i * 3 + k * 2 + (s > 0.) as usize) % 13 == 0 {
                let coat = [0x373e58, 0x753e38, 0x335252, 0x968780][(j + i) % 4];
                passenger(m, [x, FLOOR + 0.018, z], f, rgb(coat), rgb(0x281e1b));
                people += 1;
            }
        }
        let p = |v: f64, h: f64, d: f64| [s * 0.875 + v, FLOOR + h, z + f * d];
        m.box_(TRIM, FRAME, p(0., 0.534, -0.113), [0.096, 0.228, 0.123]);
        m.box_(TRIM, rgb(0x9b9d9f), p(0., 0.556, 0.164), [0.076, 0.176, 0.101]);
        m.box_(TRIM, ALLOY, p(0., 0.659, 0.01), [0.076, 0.033, 0.401]);
        m.box_(TRIM, CLOTH, p(0., 0.676, 0.012), [0.065, 0.006, 0.381]);
        for d in SIDES {
            m.box_(indoor(1.), rgb(0x7cdf82), p(0.016 * d, 0.618, 0.217), [0.021, 0.006, 0.008]);
            let y = 0.534 + 0.031 * d;
            m.rod(TRIM, SEAL, p(0., y, 0.212), p(0., y, 0.219), 0.026, 9., 0.026, true);
            for a in SIDES {
                m.box_(TRIM, LIP, p(a * 0.011, y, 0.221), [0.004, 0.004, 0.004]);
            }
        }
        reading_lamps(m, s, z);
    }
}

fn interior(m: &CoachMesh, g: &CoachMesh, i: usize, lights: Lights) {
    let (a, b) = (start(i), end(i));
    let center = (a + b) * 0.5;
    let len = b - a;
    // 끝벽과 동일 평면에 바닥·천장의 절단면이 겹치던 밝은 사선을 없앤다.
    m.box_(TRIM, rgb(0xa09989), [0., FLOOR - 0.016, center], [3.073, 0.032, len - 0.014]);
    let ceiling = if cab(i) { CAB_BACK } else { a };
    m.box_(TRIM, LIP, [0., 3.253, (ceiling + b) * 0.5], [2.951, 0.056, b - ceiling - 0.014]);
    let (first, last) = (row(i, 0) - 0.618, row(i, ROWS[i] - 1) + 0.609);
    let c = (first + last) * 0.5;
    let l = last - first;
    if cab(i) {
        supply(m, lights.cab);
        cab_room(m);
        supply(m, lights.saloon);
    }
    for s in SIDES {
        for (x, y, w, h, color, light) in [
            (1.076, 2.888, 0.679, 0.049, 0xbcdbda, 0.641),
            (0.751, 2.912, 0.052, 0.067, 0x83848a, 0.312),
            (1.133, 2.849, 0.402, 0.031, 0xf9fafb, 0.603),
            (0.517, 3.182, 0.369, 0.047, 0xfaf9f1, 1.248),
            (0.186, 3.194, 0.046, 0.047, 0x787b80, 0.481),
            (1.437, 1.829, 0.044, 0.046, 0xccc9c3, 0.418),
        ] {
            m.box_(indoor(light), rgb(color), [s * x, y, c], [w, h, l]);
        }
        for [a, b] in windows(i) {
            let z = (a + b) * 0.5;
            if b - a > 0.8 {
                m.box_(TRIM, ALLOY, [s * 1.527, (SILL + HEAD) * 0.5, z], [0.022, HEAD - SILL, 0.019]);
            }
            m.box_(TRIM, ALLOY, [s * 1.072, 2.914, z], [0.66, 0.012, 0.031]);
            m.box_(TRIM, FRAME, [s * 0.748, 2.908, z], [0.054, 0.048, 0.157]);
        }
        m.housing(
            TRIM,
            rgb(0x515a67),
            [s * 1.067, 3.016, c + 2.968 * s],
            [0.382, 0.194, 0.554],
            0.042,
            'z',
            3.,
        );
        saloon(m, i, s);
    }
    for j in 0..5 {
        let z = c + (j as f64 - 2.) * 2.918;
        m.box_(TRIM, FRAME, [0., 3.209, z], [0.247, 0.029, 0.382]);
        for k in 0..9 {
            m.box_(TRIM, ALLOY, [0., 3.189, z - 0.153 + k as f64 * 0.037], [0.215, 0.014, 0.011]);
        }
    }
    for s in SIDES {
        let z = c + s * l * 0.32;
        m.housing(TRIM, LIP, [0., 3.038, z], [0.612, 0.392, 0.151], 0.038, 'z', 3.);
        for d in SIDES {
            m.box_(TRIM, SEAL, [0., 3.011, z + 0.076 * d], [0.527, 0.291, 0.015]);
            supply(m, lights.information);
            m.box_(
                indoor(0.857),
                if lights.information { rgb(0x244e70) } else { SEAL },
                [0., 3.01, z + 0.088 * d],
                [0.498, 0.258, 0.011],
            );
            for k in 0..4 {
                m.box_(
                    indoor(1.16),
                    if lights.information { LIP } else { SEAL },
                    [-0.094 + 0.062 * k as f64, 3.003, z + 0.095 * d],
                    [0.041, 0.074, 0.01],
                );
            }
            supply(m, lights.saloon);
        }
    }
    partition(m, g, first, cab(i), lights);
    partition(
        m,
        g,
        if i == 0 {
            7.819
        } else if i == 2 {
            9.686
        } else {
            last
        },
        false,
        lights,
    );
    lobby(m, i);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::HashMap, sync::Arc};

    #[test]
    fn wheelchair_mark_stays_above_the_first_car_left_board() {
        let mut reference = Vec::new();
        for (i, plan) in SPEC.cars.iter().enumerate() {
            for s in SIDES {
                for range in [Near, Mid, Far] {
                    for on in [true, false] {
                        let m = mesh();
                        side(&m, &mesh(), i, s, range, Lights { information: on, saloon: on, ..RUNNING });
                        let body = m.take().body;
                        let mut mark = Vec::new();
                        for v in &body.vertices {
                            let [x, y, z] = v.position.map(f64::from);
                            if (x.abs() - HALF - 0.003).abs() < 1e-5 && (z - board_z(i)).abs() < 0.15 && (2.55..2.88).contains(&y) {
                                assert!(x < 0. && !plan.turned);
                                assert!(y > BOARD_Y + 0.186 && z > door(i) + DOOR / 2. + 0.021 && z < end(i) - GUARD_INSET);
                                assert_eq!(v.finish[2], 0);
                                mark.push(v.position);
                            }
                        }
                        if i == 0 && s < 0. && range != Far {
                            assert!(!mark.is_empty());
                            if reference.is_empty() {
                                reference = mark;
                            } else {
                                assert_eq!(mark, reference);
                            }
                        } else {
                            assert!(mark.is_empty());
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn seat_marks_follow_the_external_door_on_each_side() {
        // 차량 국소 좌표 -x, +x 순서. 안내기를 끈 뒤에도 인쇄된 좌석 범위는 남는다.
        let signs = [
            ["1A←15A", "15A→1A"],
            ["1A→19D", "19D←1A"],
            ["18D←1A", "1A→18D"],
            ["16D←1C", "1C→16D"],
        ];
        for (i, marks) in signs.into_iter().enumerate() {
            for (s, expected) in SIDES.into_iter().zip(marks) {
                for on in [false, true] {
                    let t = mesh();
                    near_labels(&mesh(), &t, i, s, on);
                    let printed = t.take().body;
                    assert_eq!(printed.vertices.len(), if on { 12 } else { 8 });
                    let card = printed
                        .vertices
                        .chunks_exact(4)
                        .find(|q| (q[0].position[1] - 2.067).abs() < 0.001)
                        .unwrap();
                    // 좌우 꼭짓점 중 실제 출입문에 더 가까운 모서리로 인쇄 방향을 판정한다.
                    let left = card[0].position[2] as f64;
                    let right = card[1].position[2] as f64;
                    let door_on_right = (door(i) - right).abs() < (door(i) - left).abs();
                    assert_eq!(seat_range(i, door_on_right), expected);
                    let top = 112. * i as f32 + if door_on_right { 57. } else { 1. };
                    assert_eq!(card[0].uv.map(|v| v * 512.), [397., 512. - top]);
                    assert_eq!(card[2].uv.map(|v| v * 512.), [511., 512. - top - 54.]);
                }
            }
        }
    }

    #[test]
    fn service_board_meets_the_car_number_on_both_sides() {
        for i in 0..LENGTHS.len() {
            assert!(service_boards(i, false).is_none());
            let signs = service_boards(i, true).unwrap().take().body;
            assert_eq!(signs.vertices.len(), 8);
            for (s, lower) in SIDES.into_iter().zip(signs.vertices.chunks_exact(4)) {
                let t = mesh();
                labels(&mesh(), &t, i, s, true);
                let cards = t.take().body;
                let top = &cards.vertices[..4];
                assert_eq!(top[3].position, lower[0].position);
                assert_eq!(top[2].position, lower[1].position);
                assert_eq!(lower[0].uv, [0., 1.]);
                assert_eq!(lower[2].uv, [1., 0.]);
                // 바깥에서 왼쪽에서 오른쪽으로 읽는 방향은 양측에서 서로 반대다.
                assert!((lower[0].position[2] - lower[1].position[2]) * s as f32 > 0.);
                let height = top[0].position[1] - lower[2].position[1];
                assert!((height - BOARD_SIZE[1] as f32).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn simple_traffic_keeps_the_frame_car_number_and_seats_with_the_service() {
        let set = build(false, RUNNING).0.for_traffic().middle_only();
        for (i, car) in set.cars.iter().enumerate() {
            let draws = || car.middle.iter().map(|&k| &set.model.draws[k]);
            let one = |material| {
                let mut matching = draws().filter(|d| d.material == material);
                let draw = matching.next().unwrap();
                assert!(matching.next().is_none());
                draw
            };
            let (labels, service) = (one(LABEL), one(signs::MAEUM));
            assert_eq!(labels.node, service.node);
            let (Shape::Coach(cards), Shape::Coach(signs)) = (&labels.shape, &service.shape) else { panic!() };
            assert_eq!((cards.vertices.len(), signs.vertices.len()), (16, 8));
            for (k, s) in SIDES.into_iter().enumerate() {
                let top = &cards.vertices[8 * k..8 * k + 4];
                let seat = &cards.vertices[8 * k + 4..8 * k + 8];
                let lower = &signs.vertices[4 * k..4 * k + 4];
                assert_eq!(top[3].position, lower[0].position);
                assert_eq!(top[2].position, lower[1].position);
                let [u, v, _, _] = seat_rect(i, s * (board_z(i) - door(i)) > 0.);
                assert_eq!(seat[0].uv, [(u / 512.) as f32, (1. - v / 512.) as f32]);
                assert!(draws().any(|d| {
                    if d.node != labels.node || d.material != BODY[usize::from(car.turned)] {
                        return false;
                    }
                    let Shape::Coach(g) = &d.shape else { return false };
                    g.vertices.iter().any(|p| {
                        let [x, y, z] = p.position.map(f64::from);
                        (x - s * (HALF + 0.019)).abs() < 1e-5 && (y - BOARD_Y - 0.186).abs() < 1e-5 && (z - board_z(i)).abs() < 0.176
                    })
                }), "{i} {s} 표시기 바탕 누락");

                let mut steps = car.joints().iter().filter(|j| j.part == Part::Door(k));
                for (y, _, travel) in STEPS {
                    let j = steps.next().unwrap();
                    let mut on_joint = draws().filter(|d| d.node == j.node);
                    let draw = on_joint.next().unwrap();
                    let Shape::Coach(step) = &draw.shape else { panic!() };
                    assert!(on_joint.next().is_none());
                    let tip = step.vertices.iter().map(|v| s * f64::from(v.position[0])).fold(0., f64::max);
                    for side in 0..2 {
                        for t in [0., 0.5, 1.] {
                            let mut open = [0.; 2];
                            open[side] = t;
                            let (_, pose) = car.opened(open).find(|(node, _)| *node == j.node).unwrap();
                            let amount = open[if car.turned { 1 - k } else { k }];
                            assert!((pose.elements[12] * s + tip - HALF - amount * travel).abs() < 1e-6);
                            assert_eq!([pose.elements[13], pose.elements[14]], [y, door(i)]);
                        }
                    }
                }
                assert!(steps.next().is_none());
            }
        }
    }

    #[test]
    fn six_lighting_circuits() {
        // 기본 주행 상태에서 한 회로씩 끄고 실제 메시의 발광값을 확인한다.
        // body의 방향 선택(전조·표지등/후미등)은 공용 렌더러가 한다.
        let switches = [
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
        for (off, lights) in switches.into_iter().enumerate() {
            let parts = shell(0, Near, lights, &mesh());
            let mut lit = [false; 6];
            for v in &parts.body.vertices {
                let [_, y, z] = v.position;
                let [_, _, glow, part] = v.finish;
                if glow == 0 {
                    continue;
                }
                match part {
                    2 if y > 3.5 => lit[2] = true,
                    2 => lit[0] = true,
                    3 => lit[1] = true,
                    1 if z < -8.95 => lit[4] = true,
                    1 if glow == 40 && y > 3.15 => lit[3] = true,
                    1 if glow == 37 && y > 2.9 => lit[5] = true,
                    _ => {}
                }
            }
            assert_eq!(lit, std::array::from_fn(|i| i != off), "차단 회로 {off}");
            let printed = &parts.text.vertices;
            assert!(!printed.is_empty());
            // 외부 안내 LED만 꺼지고 차번과 좌석 범위는 남는다.
            assert_eq!(
                printed.iter().any(|v| v.position[2] > 10. && v.position[1] > 2.3),
                lights.information
            );
            assert!(printed.iter().any(|v| v.position[1] < 1.5));
        }
        let dark = Lights {
            front: false,
            tail: false,
            markers: false,
            saloon: false,
            cab: false,
            information: false,
        };
        for level in [Near, Mid, Far] {
            let parts = shell(0, level, dark, &mesh());
            assert!(parts.body.vertices.iter().all(|v| v.finish[2] == 0));
            assert!(leaf(1., true, level, dark).body.vertices.iter().all(|v| v.finish[2] == 0));
        }
    }

    /// 먼 운전실의 유리와 객실의 창은 다른 갈래다. 가운데 차에는 운전실의 것이 없다.
    #[test]
    fn distant_cab_glass_is_apart_from_the_saloon() {
        for range in [Mid, Far] {
            for i in 0..3 {
                let g = shell(i, range, RUNNING, &mesh()).body;
                let count = |part: u8| g.vertices.iter().filter(|v| v.finish[3] == part).count();
                assert!(count(30) > 0);
                assert_eq!(count(35) > 0, cab(i), "{i}");
            }
        }
    }

    #[test]
    fn routes_through_each_car() {
        // 맞은편 안전판의 높이 범위가 겹치지 않고, 고정쇠가 표시기 또는 개폐 단추를 침범하지 않는다.
        for i in 0..3 {
            for y in guard_levels(i) {
                assert!(y - 0.5 * GUARD_HEIGHT > 0.951 && y + 0.5 * GUARD_HEIGHT < COVE);
                for other in guard_levels(i + 1) {
                    assert!((y - other).abs() > GUARD_HEIGHT + 0.05);
                }
            }
            let edge = end(i) - door(i).abs();
            assert!(edge - 0.741 - 0.351 / 2. > GUARD_INSET + 0.015);
            assert!(edge - 0.733 - 0.237 / 2. > GUARD_INSET);
            assert!(0.5 * LENGTHS[i] - end(i) > GUARD_REACH);
        }
        // 하단의 두 도장 경계가 역전되지 않고, 직선 외판과 만나는 반폭·띠 높이가 같다.
        for s in SIDES {
            let mut prev = [0.; 2];
            for k in 0..=18 {
                let edges = apron_edges(k as f64 / 18.);
                assert!(edges[0] < edges[1] && edges[0] > prev[0] && edges[1] > prev[1]);
                prev = edges;
            }
            for (edge, target) in prev.into_iter().zip([SILVER_Y, RED_Y]) {
                let [x, y, z] = apron_point(s, edge, 1.);
                assert!((s * x - HALF).abs() < 1e-6 && (y - target).abs() < 1e-6 && (z - JOIN).abs() < 1e-6);
            }
        }
        rig::check(&RIG, &LENGTHS);
        assert!((LENGTHS.iter().sum::<f64>() - 96.7).abs() < 1e-6);
        let mut capacity = 0;
        for (i, plan) in SPEC.cars.iter().enumerate() {
            assert_eq!(plan.turned, i >= 2);
            let half = LENGTHS[i] * 0.5;
            assert_eq!(plan.faces, [-half, half]);
            for z in plan.bogies {
                assert!(z.abs() + AXLES * 0.5 + WHEEL * 0.5 < half);
            }
            let windows = windows(i);
            assert_eq!(windows.len(), [7, 10, 9, 8][i]);
            assert!(windows.windows(2).all(|pair| pair[0][1] < pair[1][0]));
            for [a, b] in windows {
                assert!(a > start(i) && b < end(i) && a < b);
                assert!(b < door(i) - DOOR * 0.5 || a > door(i) + DOOR * 0.5);
            }
            let floors = RIG.rooms[i].floors;
            assert!(floors.iter().all(|f| f.z[0] >= -half && f.z[1] <= half && f.y == [FLOOR; 2]));
            assert!(
                floors
                    .iter()
                    .any(|f| f.z[0] < door(i) && f.z[1] > door(i) && f.x[0] < -1.4 && f.x[1] > 1.4)
            );
            let mut seats = 0;
            for j in 0..ROWS[i] {
                for s in SIDES {
                    for k in 0..2 {
                        seats += seated(i, j, s, k) as u32;
                    }
                }
            }
            // 전동휠체어 결박 공간 15A가 공사 좌석 정원에 포함된다.
            let places = seats + (i == 0) as u32;
            assert_eq!(places, [56, 74, 72, 62][i]);
            capacity += places;
        }
        assert_eq!(capacity, SPEC.seats.value);
        assert!(CAB.screens.windows(2).all(|w| w[0].corners[1][0] < w[1].corners[0][0]));
        for eye in CAB.eyes {
            assert!(eye[1] > 2.316 && eye[2] > -10.291 && eye[2] < -9.49);
        }
    }

    // 정점이 실제로 놓인 자리에 광선을 쏴, 유리는 통과하고 판금이나 계기판에는
    // 닿지 않는지 검사한다. 손잡이나 움직이는 와이퍼는 아래에서 따로 본다.
    fn first_hit(g: &crate::model::CoachGeometry, eye: V, dir: V) -> Option<usize> {
        let sub = |a: V, b: V| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        let dot = |a: V, b: V| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let cross = |a: V, b: V| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let point = |k: u32| g.vertices[k as usize].position.map(f64::from);
        let mut nearest = f64::INFINITY;
        let mut hit = None;
        for face in g.indices.chunks_exact(3) {
            let a = point(face[0]);
            let (ab, ac) = (sub(point(face[1]), a), sub(point(face[2]), a));
            let p = cross(dir, ac);
            let det = dot(ab, p);
            if det.abs() < 1e-10 {
                continue;
            }
            let offset = sub(eye, a);
            let u = dot(offset, p) / det;
            if !(-1e-7..=1.0000001).contains(&u) {
                continue;
            }
            let q = cross(offset, ab);
            let v = dot(dir, q) / det;
            let t = dot(ac, q) / det;
            if v >= -1e-7 && u + v <= 1.0000001 && t > 1e-6 && t < nearest {
                nearest = t;
                hit = Some(face[0] as usize);
            }
        }
        hit
    }
    fn ray_hits(g: &crate::model::CoachGeometry, eye: V, dir: V) -> bool {
        first_hit(g, eye, dir).is_some()
    }

    #[test]
    fn middle_lobby_keeps_two_passages_and_lined_sliding_doors() {
        for i in 0..4 {
            let z = door(i);
            let m = mesh();
            middle_lobby(&m, i);
            let walls = m.take().body;
            let shape = shell(i, Mid, RUNNING, &mesh()).body;
            for s in SIDES {
                for y in [1.22, 1.75, 2.45, 3.06] {
                    // 통로 중앙에서 길이 방향과 승하차 방향 모두 뚫려 있어야 한다.
                    assert!(!ray_hits(&walls, [0.423, y, z], [0., 0., s]));
                    assert!(!ray_hits(&shape, [0., y, z + 0.444 * s], [s, 0., 0.]));
                    // 옆에서 비스듬히 보면 안쪽 옆막이가 외판보다 먼저 보인다.
                    for d in SIDES {
                        let k = first_hit(&shape, [s * 1.7, y, z], [-s, 0., d * 0.4]).unwrap();
                        assert_eq!(shape.vertices[k].finish[3], 1);
                    }
                }
                let leaf = leaf(s, z > 0., Mid, RUNNING).body;
                for y in [1.42, 1.62, 1.81, 2.98] {
                    let y = if z > 0. { 4. - y } else { y };
                    let k = first_hit(&leaf, [0., y, 0.], [s, 0., 0.]).unwrap();
                    assert_eq!(leaf.vertices[k].finish[3], 1);
                    assert!((s * f64::from(leaf.vertices[k].position[0]) - (HALF - 0.048)).abs() < 1e-5);
                }
                let frame = mesh();
                side(&frame, &mesh(), i, s, Mid, RUNNING);
                let frame = frame.take().body;
                for (y, _, _) in STEPS {
                    assert!(!ray_hits(&frame, [s * 1.61, y, z], [-s, 0., 0.]));
                }
            }
        }
    }

    #[test]
    fn sliding_treads_have_open_slots_and_opposite_markings() {
        for s in SIDES {
            for z in [door(0), door(1), door(2)] {
                let m = mesh();
                step_case(&m, s, z);
                let cover = m.take().body;
                let blocked = |y, w: f64| ray_hits(&cover, [s * 1.61, y, z + w], [-s, 0., 0.]);
                assert!(blocked(0.71, 0.));
                for (level, (y, depth, travel)) in STEPS.into_iter().enumerate() {
                    assert!(blocked(y, -0.49) && blocked(y, 0.49));
                    let m = mesh();
                    tread(&m, s, level);
                    let tray = m.take().body;
                    for v in &tray.vertices {
                        let [x, h, w] = v.position.map(f64::from);
                        assert!(STEP_CLEAR - h.abs() > 0.013 && STEP_SLOT - w.abs() > 0.019);
                        // 가동 방향이 x 하나이므로 끝점뿐 아니라 이동 구간 전체에서 통과한다.
                        assert!(!blocked(y + h, w));
                        let tip = HALF - depth / 2. + s * x;
                        assert!(tip <= HALF + 1e-6 && tip + travel > HALF - 0.06);
                    }
                    let mut bands = 0;
                    for q in tray.vertices.chunks_exact(4) {
                        if q[0].color[0] < 200 || q[0].color[2] > 30 {
                            continue;
                        }
                        assert!(q.iter().all(|v| v.normal[1] > 32000));
                        let slope = s * f64::from(q[1].position[2] - q[0].position[2]);
                        assert!((slope - if level == 0 { -0.104 } else { 0.104 }).abs() < 1e-6);
                        bands += 1;
                    }
                    assert_eq!(bands, 7);
                }
            }
        }
    }

    #[test]
    fn dampers_attach_to_the_outer_frame() {
        for s in SIDES {
            let m = mesh();
            suspension(&m, s);
            let parts = m.take().body;
            assert!(parts.vertices.iter().all(|v| {
                let [x, y, z] = v.position.map(f64::from);
                s * x < 1.42 && y > 0.32 && y < 0.945 && z.abs() < AXLES * 0.5 - 0.156
            }));
            let outer = |h, z| {
                let k = first_hit(&parts, [s * HALF, h, z], [-s, 0., 0.]).unwrap();
                s * f64::from(parts.vertices[k].position[0])
            };
            for d in SIDES {
                for h in [0.382, 0.45, 0.71, 0.858, 0.88] {
                    assert!(outer(h, d * DAMPER_Z) > 1.25);
                }
                for u in [0., 0.25, 0.5, 0.75, 1.] {
                    assert!(outer(0.472, u * d * LINK_Z) > 1.24);
                }
            }
        }
    }

    #[test]
    fn seat_profile_and_task_lamps_face_the_passenger() {
        for f in SIDES {
            let m = mesh();
            let z = f * 8.78;
            chair_back(&m, 1.143, z, f, Some(-1.));
            let seat = m.take().body;
            let mut cover = 0;
            for v in &seat.vertices {
                let [x, y, w] = v.position.map(f64::from);
                let (u, h, d) = ((x - 1.143).abs(), y - FLOOR, f * (w - z));
                assert!(u < 0.25 && d > -PITCH + 0.31 && h < 1.24);
                if v.finish[2] == 19 {
                    assert!((u - CAP_HALF).abs() < 1e-6);
                    if h < 1.194 {
                        let gap = (d - pad_at(h, 2)).max(pad_at(h, 3) - d);
                        assert!((gap - 0.003).abs() < 2e-6);
                    } else {
                        assert!((h - 1.196).abs() < 1e-6);
                    }
                    cover += 1;
                }
            }
            assert!(cover >= 40);
            for face in seat.indices.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|j| seat.vertices[face[j] as usize].position.map(f64::from));
                let area = cross(minus(b, a), minus(c, a));
                let dot = face
                    .iter()
                    .map(|&i| {
                        let n = seat.vertices[i as usize].normal;
                        (0..3).map(|k| area[k] * f64::from(n[k])).sum::<f64>()
                    })
                    .sum::<f64>();
                assert!(dot > 0., "등판 삼각형 {face:?}");
            }
            for on in [true, false] {
                let m = mesh();
                supply(&m, on);
                reading_lamps(&m, f, z);
                let lights = m.take().body;
                for t in SIDES {
                    let x = f * (1.113 + 0.063 * t);
                    for (dx, dz, glow) in [(-0.022, 0., 30), (0.046, 0.019, 31)] {
                        let k = first_hit(&lights, [x + f * dx, 2.7, z + f * dz], [0., 1., 0.]).unwrap();
                        let v = &lights.vertices[k];
                        assert!(v.normal[1] < 0);
                        assert_eq!(v.finish[2], if on { glow } else { 0 });
                    }
                }
            }
        }
    }

    fn check_driver_view(detail: &Detail) {
        let car = &detail.cars[0];
        let body = |material: Mat| {
            let d = car
                .near
                .iter()
                .map(|&i| &detail.model.draws[i])
                .find(|d| d.node == 1 && d.material == material)
                .unwrap();
            let Shape::Coach(g) = &d.shape else { panic!() };
            g
        };
        let hull = body(BODY[0]);
        let glass = body(CAB_PANE);
        assert!(glass.vertices.iter().all(|v| v.finish[2] == 0));
        let sees = |eye, dir| {
            assert!(ray_hits(glass, eye, dir), "유리 없음 {eye:?} {dir:?}");
            assert!(!ray_hits(hull, eye, dir), "운전실 벽에 가림 {eye:?} {dir:?}");
        };
        for eye in CAB.eyes {
            for dir in [[0., 0., -1.], [0.15, 0.105, -1.], [-0.135, 0.076, -1.], [-eye[0], -eye[1], -20.]] {
                sees(eye, dir);
            }
        }
        let eye = CAB.eyes[0];
        sees(eye, [-1.561 - eye[0], 2.744 - eye[1], -8.936 - eye[2]]);
        assert!(!ray_hits(glass, eye, [-eye[0], -eye[1], -14.]));
        // 앞 사선에서 앞유리 중앙을 거쳐 반대쪽 쐐기창으로 나가는 광선. 이전에는 흰 내벽에 닿았다.
        let camera = [-5.5, 2.6, -19.];
        let [x, y, z] = front(1., 0.01, 2.616, 0.);
        sees(camera, [x - camera[0], y - camera[1], z + 0.014 - camera[2]]);
        // 전면 사선 55도 화각에서 안쪽 벽·상단 턱·두 창틀·천장에 먼저 닿아야 한다.
        // 적색 외판은 part 0, 객실 흰색 내장재는 glow 14, 운전실은 glow 4이다.
        let camera = [-2.6, 2.2, -14.5];
        for [dx, dy] in [
            [0.979064, 0.083748],
            [0.692798, 0.268333],
            [0.703021, 0.122423],
            [0.628860, 0.119202],
            [0.583660, 0.165720],
        ] {
            let dir = [dx, dy, 1.];
            assert!(ray_hits(glass, camera, dir));
            let j = first_hit(hull, camera, dir).unwrap();
            let [_, _, glow, part] = hull.vertices[j].finish;
            assert_eq!((glow, part), (4, 1), "운전실 내장재 누락 {dir:?}");
        }
        sees(camera, [0.735141, 0.100497, 1.]);
        for i in 0..4 {
            let n = detail.cars[i]
                .near
                .iter()
                .filter(|&&d| detail.model.draws[d].material == CAB_PANE)
                .count();
            assert_eq!(n, cab(i) as usize);
        }
    }

    // 실제 바늘 끝 중심과 각 눈금의 정점 중심을 가동 마디의 XY 평면에서 대조한다.
    fn check_dial_marks(detail: &Detail, &(car, name, node, home, motion): &Control) {
        let Motion::Turn(axis, sweep) = motion else { panic!() };
        assert_eq!(axis, [0., 0., 1.]);
        let marks = mesh();
        let (steps, length) = match name {
            "speed" => {
                speed_marks(&marks);
                (20usize, SPEED_LENGTH)
            }
            "pressure_main" => {
                pressure_marks(&marks, false);
                (64, 0.071)
            }
            "pressure_brake" => {
                pressure_marks(&marks, true);
                (16, 0.062)
            }
            _ => unreachable!(),
        };
        let draw = detail.cars[car]
            .near
            .iter()
            .map(|&k| &detail.model.draws[k])
            .find(|d| d.node == node)
            .unwrap();
        let Shape::Coach(needle) = &draw.shape else { panic!() };
        let [x, y, _] = needle
            .vertices
            .iter()
            .map(|v| v.position.map(f64::from))
            .find(|[x, y, z]| z.abs() < 1e-7 && (x.hypot(*y) - length).abs() < 1e-7)
            .unwrap();
        let scale = marks.take().body;
        let mut rest = scale.vertices.as_slice();
        let h = home.elements;
        for j in 0..=steps {
            // 직사각형 한 면 또는 사각봉 네 면. 안쪽 붉은 눈금의 중앙은 바늘 끝보다 1.5 mm 안이다.
            let (count, radius, dz) = match name {
                "speed" => (4, if j % 5 == 0 { 0.085 } else { 0.0875 }, 0.006),
                "pressure_main" if j % 4 == 0 => (4, 0.078, 0.005),
                "pressure_main" => (16, 0.0795, 0.004),
                _ => (16, 0.0605, 0.009),
            };
            let (tick, next) = rest.split_at(count);
            rest = next;
            let delta = [0, 1, 2].map(|k| tick.iter().map(|v| f64::from(v.position[k])).sum::<f64>() / count as f64 - h[12 + k]);
            let project = |offset: usize| (0..3).map(|i| delta[i] * h[offset + i]).sum::<f64>();
            let (u, v) = (project(0), project(4));
            let (s, c) = (sweep * (j as f64 / steps as f64)).sin_cos();
            let (a, b) = (x * c - y * s, x * s + y * c);
            assert!((u * a + v * b - length * radius).abs() < length * 1e-6, "{name} radius {j}");
            assert!((u * b - v * a).abs() < length * 1e-6, "{name} angle {j}");
            assert!((project(8) + dz * h[10]).abs() < 1e-6, "{name} depth {j}");
        }
        assert!(rest.is_empty());
    }

    fn validate_controls(detail: &Detail, controls: &[Control]) {
        let names = [
            "throttle",
            "brake",
            "reverser",
            "headlamp_switch",
            "wiper_switch",
            "cab_light_switch",
            "emergency_stop",
            "acknowledge",
            "door_left",
            "door_right",
            "speed",
            "pressure_main",
            "pressure_brake",
            "seat",
            "seat_back",
            "wiper_left",
            "wiper_right",
        ];
        assert_eq!(controls.len(), 2 * names.len());
        let mut nodes = std::collections::HashSet::new();
        for i in [0, 3] {
            let car = &detail.cars[i];
            let find = |name| controls.iter().find(|c| c.0 == i && c.1 == name).unwrap();
            for key in names {
                let &(_, name, node, home, motion) = find(key);
                assert!(nodes.insert(node), "중복 마디 {node}");
                assert!(car.near.iter().any(|d| detail.model.draws[*d].node == node));
                assert!(home.elements.iter().all(|n| n.is_finite()));
                if name.starts_with("wiper_") && name != "wiper_switch" {
                    let hinge = car.joints().iter().find(|j| j.node == node).unwrap();
                    assert_eq!((hinge.part, hinge.motion, hinge.home), (Part::Wiper, motion, home));
                    // 두 블레이드의 끝이 중앙선을 넘어 동시에 같은 위치에 놓이지 않는다.
                    let s = if name == "wiper_left" { -1. } else { 1. };
                    for tick in 0..=10 {
                        let e = hinge.at(tick as f64 / 10.).elements;
                        for [a, b, c] in BLADE {
                            let [x, y, z] = [0, 1, 2].map(|k| e[k] * s * a + e[k + 4] * b + e[k + 8] * c + e[k + 12]);
                            let u = (s * x / section(y)[1]).asin() * 2. / js::PI;
                            let gap = front(s, u, y, 0.)[2] + 0.014 - z;
                            assert!(s * x > 0.04 && (0.027..0.064).contains(&gap), "{name} {tick} {x} {gap}");
                        }
                    }
                } else {
                    assert!(!car.middle.iter().any(|d| detail.model.draws[*d].node == node));
                }
                match motion {
                    Motion::Turn(axis, radians) => {
                        assert!((axis.iter().map(|x| x * x).sum::<f64>() - 1.).abs() < 1e-6);
                        assert!(radians.abs() > 0.01 && radians.abs() < 2. * js::PI);
                    }
                    Motion::Slide(v) => assert!(v.iter().any(|v| v.abs() > 0.005)),
                }
            }
            assert_eq!(detail.model.nodes[find("seat_back").2].parent, Some(find("seat").2));
            let seat = find("seat").3.elements;
            assert!((CAB.eyes[0][0] - seat[12]).abs() < 1e-8);
            let seated_eye = CAB.eyes[0][1] - seat[13] - 0.498;
            assert!((0.84..0.90).contains(&seated_eye));
            for (name, x, z, h, angle) in LEVERS {
                let (_, _, _, home, motion) = *find(name);
                assert_eq!([home.elements[12], home.elements[14]], [x, z]);
                assert_eq!(motion, Motion::Turn([1., 0., 0.], angle));
                // 봉의 극단 위치도 계기판보다 운전사 쪽이고 손잡이는 판에서 충분히 뜬다.
                for travel in [-1., 0., 1.] {
                    assert!(z + h * (angle * travel).sin() > -10.47 && h * (angle * travel).cos() > 0.07);
                }
            }
            let speed = find("speed").3.elements;
            for name in ["speed", "pressure_main", "pressure_brake"] {
                check_dial_marks(detail, find(name));
            }
            let corners = CAB.screens[2].corners;
            assert!(speed[12] > corners[0][0] && speed[12] < corners[1][0]);
            assert!(speed[13] > corners[2][1] && speed[13] < corners[0][1]);
            let main = find("pressure_main").3.elements;
            let brake = find("pressure_brake").3.elements;
            assert_eq!(&main[12..14], &brake[12..14]);
            assert_eq!(&main[..12], &brake[..12]);
            let dz = brake[14] - main[14];
            assert!((dz - 0.005).abs() < 1e-9);
            assert!((dz * main[10] - 0.004699).abs() < 1e-6);
            // 두 마디 모두 로컬 Z축 회전이므로 모든 입력에서 바늘과 허브 전체의
            // 축 방향 범위가 불변이다. 양쪽 끝과 중심에서만 검사하면 중간 교차를 놓친다.
            let axial_range = |node: usize| {
                let mut lo = f64::INFINITY;
                let mut hi = f64::NEG_INFINITY;
                for draw in car.near.iter().map(|&k| &detail.model.draws[k]).filter(|d| d.node == node) {
                    let Shape::Coach(g) = &draw.shape else { panic!() };
                    for v in &g.vertices {
                        let z = f64::from(v.position[2]);
                        lo = lo.min(z);
                        hi = hi.max(z);
                    }
                }
                assert!(lo < 0. && hi > 0. && lo >= -0.00220001 && hi <= 0.00220001);
                (lo, hi)
            };
            let (_, main_front) = axial_range(find("pressure_main").2);
            let (brake_back, _) = axial_range(find("pressure_brake").2);
            assert!(dz * main[10] + brake_back - main_front > 0.0002989);
        }
    }

    #[test]
    fn formation_motion_and_budget() {
        let (close, controls) = build(false, RUNNING);
        validate_controls(&close, &controls);
        check_driver_view(&close);
        let (far, empty) = build(true, RUNNING);
        assert!(empty.is_empty());
        assert!(far.model.draws.iter().all(|d| d.material != signs::MAEUM));
        let mut bytes = HashMap::new();
        for (i, car) in close.cars.iter().enumerate() {
            let plan = SPEC.cars[i];
            assert_eq!(close.model.nodes[i + 1].parent, Some(0));
            assert_eq!(far.model.nodes[i + 1].parent, Some(0));
            assert_eq!(car.turned, plan.turned);
            assert_eq!(car.turned, far.cars[i].turned);
            assert!(car.near.iter().all(|d| !car.middle.contains(d)));
            let has = |part| car.joints().iter().filter(|j| j.part == part).count();
            assert_eq!(has(Part::Bogie), 2);
            assert_eq!(has(Part::Wheels), 4);
            assert_eq!(has(Part::Wiper), if cab(i) { 2 } else { 0 });
            assert_eq!(has(Part::Pantograph), if cab(i) { 0 } else { 3 });
            let mut bogies = Vec::new();
            for j in car.joints() {
                assert!(j.at(0.5).elements.iter().all(|v| v.is_finite()));
                assert_ne!(j.at(1.).elements, j.at(0.).elements);
                match j.part {
                    Part::Bogie => bogies.push(j.home.elements[14]),
                    Part::Wheels => {
                        let parent = close.model.nodes[j.node].parent.unwrap();
                        assert!(car.joints().iter().any(|p| p.part == Part::Bogie && p.node == parent));
                        assert_eq!(j.home.elements[14].abs(), 0.5 * AXLES);
                    }
                    _ => {}
                }
            }
            assert_eq!(bogies, plan.bogies);
            let shut = car.doors([0., 0.]).unwrap();
            for (slot, s) in SIDES.into_iter().enumerate() {
                assert_eq!(has(Part::Door(slot)), 2);
                let mut open = [0.; 2];
                open[if plan.turned { 1 - slot } else { slot }] = 1.;
                let moved = car.doors(open).unwrap();
                let a = shut[slot].1.elements;
                let b = moved[slot].1.elements;
                assert_eq!(a[14], door(i));
                assert_eq!(a, far.cars[i].doors([0., 0.]).unwrap()[slot].1.elements);
                assert!((b[14] - a[14] + door(i).signum() * 0.97).abs() < 1e-6);
                assert!((b[12] - a[12] - s * 0.075).abs() < 1e-6);
                assert_eq!(shut[1 - slot].1.elements, moved[1 - slot].1.elements);
            }
            for (model, list, limit, show) in [
                (&close.model, &car.near, 170_000, false),
                (&close.model, &car.middle, 9_000, false),
                (&far.model, &far.cars[i].near, 4_000, true),
            ] {
                let mut tris = 0;
                for &draw in list {
                    let d = &model.draws[draw];
                    assert_eq!(d.visible, show);
                    let Shape::Coach(g) = &d.shape else { panic!() };
                    assert!(g.vertices.iter().all(|v| v.position.iter().all(|p| p.is_finite())));
                    tris += g.indices.len() / 3;
                    bytes.insert(
                        Arc::as_ptr(g),
                        g.vertices.len() * std::mem::size_of::<crate::model::CoachVertex>() + 4 * g.indices.len(),
                    );
                }
                println!("ITX-마음 {}호차 {tris}/{limit} triangles", i + 1);
                assert!(tris > 0 && tris < limit, "{}호차 {tris}/{limit}", i + 1);
            }
        }
        let total = bytes.values().sum::<usize>();
        println!("ITX-마음 geometry {total} bytes");
        assert!(total < 40_000_000, "{total}");
    }
}
