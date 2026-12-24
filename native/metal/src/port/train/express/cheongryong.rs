//! KTX-청룡(EMU-320, 160000호대, 8량). 몸을 만드는 법은 eum.rs와 같고 앞머리의 윤곽, 도장, 량수와 제원이 다르다.
//!
//! 앞머리와 도장의 자리는 601호를 옆에서 찍은 사진의 길이 비로 읽었다. 5~10 cm의 오차가 있다.
use super::eum::{CAB, RUNNING, Coach, Stock, aisle, assemble, hall, plan};
use super::rig::{CarPlan, Curve, Floor, Rig, Room, Signal, Spec, guess, source};
use super::{Detail, Surfaces, mat};
use crate::train::util::rgb;

const fn middle(rows: usize, collector: bool, turned: bool) -> Coach {
    Coach { rows, pitch: 0.98, superior: false, cab: false, collector, turned }
}
const LONG: Stock = Stock {
    keys: ["cheongryong labels", "cheongryong desk"],
    labels: mat("cheongryong labels"),
    desk: mat("cheongryong desk"),
    dragon: true,
    blue: rgb(0x5f80b4),
    skirt: rgb(0x5a79aa),
    top: &[
        [0., 0.86], [0.003, 0.96], [0.012, 1.06], [0.04, 1.16], [0.09, 1.27], [0.2, 1.42], [0.37, 1.58], [0.6, 1.75], [0.85, 1.87], [1.09, 1.95], [1.5, 2.12], [2.0, 2.37], [2.5, 2.67], [3.05, 2.98], [3.6, 3.24], [4.15, 3.46],
        [4.84, 3.68], [5.53, 3.85], [6.2, 3.95], [6.9, 4.0],
    ],
    crease: &[
        [0., 0.82], [0.003, 0.90], [0.012, 0.98], [0.04, 1.07], [0.1, 1.17], [0.37, 1.36], [0.85, 1.60], [1.5, 1.85], [2.1, 2.04], [2.55, 2.20], [3.14, 2.50], [3.5, 2.68], [4.15, 2.98], [4.8, 3.17], [5.4, 3.26], [6.2, 3.29],
    ],
    black: [
        &[[2.2, 2.16], [6.2, 3.29]],
        &[[2.2, 2.16], [2.40, 2.16], [2.62, 2.17], [3.5, 2.22], [4.15, 2.32], [4.8, 2.41], [5.43, 2.49], [5.93, 2.51], [7.05, 2.48], [7.4, 2.40], [7.68, 2.31], [8.2, 2.08], [8.7, 1.82], [8.95, 1.65], [9.2, 1.63]],
    ],
    wave: &[[2.2, 0.], [2.42, 0.], [2.9, 0.022], [3.5, 0.03], [4.15, 0.06], [4.8, 0.09], [5.93, 0.12], [7.05, 0.13], [7.7, 0.19], [8.9, 0.25]],
    joints: [&[[2.34, 2.10], [3.36, 0.91]], &[[4.0, 1.0], [4.0, 1.19], [6.87, 3.21], [6.87, 3.68]]],
    quarter: [
        &[[3.29, 2.59], [3.4, 2.51], [3.6, 2.43], [3.86, 2.39], [4.12, 2.41], [4.5, 2.49], [4.86, 2.55]],
        &[[3.29, 2.61], [3.45, 2.68], [3.6, 2.74], [3.86, 2.83], [4.12, 2.92], [4.5, 3.04], [4.86, 3.12]],
    ],
    quarter_bar: 4.13,
    hood: 1.12,
    screen: [2.15, 3.66],
    brow: 4.90,
    crew: 8.27,
    hatches: [[2.02, 1.31, 0.55, 0.38], [1.58, 0.71, 0.56, 0.42]],
    cloth: [rgb(0x74777d), rgb(0x94837d)],
    shell: rgb(0xdad4c8),
    carpet: [rgb(0x9b8b70), rgb(0x65303c)],
    // 좌석 46·76·55·68·74·68·76·52
    cars: &[
        Coach { rows: 12, pitch: 1.06, superior: true, cab: true, collector: false, turned: false },
        middle(19, true, false),
        middle(14, false, false),
        middle(17, false, false),
        middle(19, false, true),
        middle(17, false, true),
        middle(19, true, true),
        Coach { rows: 13, pitch: 0.98, superior: false, cab: true, collector: false, turned: true },
    ],
};
pub(super) fn make(kit: &Surfaces) -> Detail {
    assemble(kit, &LONG, RUNNING)
}

const CARS: [CarPlan; 8] = [
    plan("우등실 제어차", LONG.cars[0]),
    plan("일반실 동력차(집전)", LONG.cars[1]),
    plan("일반실 동력차", LONG.cars[2]),
    plan("일반실 동력차", LONG.cars[3]),
    plan("일반실 동력차", LONG.cars[4]),
    plan("일반실 동력차", LONG.cars[5]),
    plan("일반실 동력차(집전)", LONG.cars[6]),
    plan("일반실 제어차", LONG.cars[7]),
];
const KORAIL: &str = "한국철도공사 KTX-청룡 차량 안내";
const WIKI: &str = "영문 위키백과 KTX-Cheongryong";
/// 303 kN으로 끌다가 9,120 kW에 닿은 뒤(108 km/h)에는 속도에 반비례한다.
const TRACTION: Curve = &[[0., 303.], [108., 303.], [130., 252.5], [160., 205.2], [200., 164.2], [240., 136.8], [280., 117.3], [320., 102.6], [352., 93.3]];
const BRAKING: Curve = &[[0., 0.75], [120., 0.75], [200., 0.62], [260., 0.50], [320., 0.40]];
const SPEC: Spec = Spec {
    name: "KTX-청룡",
    cars: &CARS,
    width: source(3.15, KORAIL),
    height: source(4.0, KORAIL),
    axle_base: guess(2.5, "옆 사진의 비율"),
    wheel: guess(0.86, "옆 사진의 비율"),
    weight: source(425., "한국철도공사. 영문 위키백과는 빈 차 436 t"),
    seats: source(515, KORAIL),
    top_speed: source(320., KORAIL),
    power: source(9_120., KORAIL),
    traction: guess(TRACTION, "기동 견인력 303 kN(영문 위키백과)과 출력에서 계산. 곡선의 모양은 추정"),
    braking: guess(BRAKING, "KTX-이음의 어림값을 320 km/h까지 늘린 것"),
    start_acceleration: source(2.0 / 3.6, WIKI),
    emergency_deceleration: guess(0.87, "300 km/h에서 제동 거리 4,000 m면 평균 0.87 m/s²"),
    electric_brake: source("회생과 저항", WIKI),
    supply: source("교류 25 kV 60 Hz", WIKI),
    signals: source(&[Signal::Ats, Signal::Atp, Signal::Tvm], WIKI),
    pantographs: source(2, "2호차와 7호차. 2024년 이후의 편성 사진"),
};
const END: &[Floor] = &[aisle([-4.40, 11.28]), hall([11.30, 12.74])];
const MID: &[Floor] = &[hall([-11.84, -10.40]), aisle([-10.40, 11.48])];
const ROOMS: [Room; 8] = [
    Room { car: 0, floors: END },
    Room { car: 1, floors: MID },
    Room { car: 2, floors: MID },
    Room { car: 3, floors: MID },
    Room { car: 4, floors: MID },
    Room { car: 5, floors: MID },
    Room { car: 6, floors: MID },
    Room { car: 7, floors: END },
];
pub const RIG: Rig = Rig { spec: &SPEC, cab: Some(&CAB), rooms: &ROOMS };
