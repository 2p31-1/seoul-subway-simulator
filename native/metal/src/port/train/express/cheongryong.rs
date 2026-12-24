//! KTX-청룡(EMU-320, 160000호대, 8량). 몸을 만드는 법은 eum.rs와 같고 앞머리의 윤곽, 도장, 량수와 제원이 다르다.
//!
//! 앞머리와 도장의 자리는 601호를 옆에서 찍은 사진에서 원근을 풀어 읽었다(eum.rs의 머리말). 오차는 5 cm 안팎이다.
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
    blue: rgb(0x81a3be),
    skirt: rgb(0x7b9cb6),
    top: &[
        [0., 1.09], [0.003, 1.11], [0.012, 1.13], [0.05, 1.16], [0.15, 1.225], [0.26, 1.334], [0.36, 1.439], [0.47, 1.531], [0.57, 1.622], [0.68, 1.70], [0.79, 1.78], [0.89, 1.857], [0.95, 1.89], [1.10, 1.91],
        [1.31, 1.955], [1.49, 2.079], [1.70, 2.213], [1.98, 2.35], [2.83, 2.82], [3.25, 3.03], [3.74, 3.27], [4.09, 3.41], [4.65, 3.62], [5.22, 3.78], [5.78, 3.90], [6.34, 3.97], [7.04, 4.0],
    ],
    crease: &[
        [0., 1.06], [0.003, 1.07], [0.012, 1.08], [0.04, 1.09], [0.1, 1.10], [0.35, 1.13], [0.73, 1.186], [1.07, 1.306], [1.4, 1.447], [1.72, 1.593], [2.11, 1.815], [2.49, 2.015], [2.63, 2.075], [2.93, 2.242],
        [3.31, 2.441], [3.56, 2.56], [4.06, 2.804], [4.56, 2.972], [5.06, 3.085], [5.44, 3.135], [5.81, 3.145],
    ],
    black: [
        &[[2.2, 2.05], [5.81, 3.145]],
        &[
            [2.2, 2.05], [2.63, 2.058], [3.18, 2.097], [3.56, 2.128], [4.06, 2.183], [4.56, 2.258], [5.06, 2.339], [5.55, 2.401], [6.05, 2.425], [6.43, 2.432], [6.80, 2.413], [7.17, 2.357], [7.42, 2.307], [7.67, 2.238],
            [8.2, 1.98], [8.7, 1.66], [8.95, 1.53], [9.2, 1.48],
        ],
    ],
    wave: &[[2.2, 0.], [2.63, 0.], [3.18, 0.032], [3.56, 0.034], [4.06, 0.066], [4.56, 0.075], [5.06, 0.088], [5.55, 0.106], [6.05, 0.118], [6.43, 0.125], [6.80, 0.143], [7.17, 0.156], [7.67, 0.174], [8.9, 0.225]],
    joints: [&[[2.56, 2.045], [3.44, 0.889]], &[[4.08, 1.0], [4.08, 1.16], [6.87, 3.065], [6.87, 3.68]]],
    quarter: [
        &[[3.46, 2.44], [3.62, 2.366], [3.81, 2.296], [3.97, 2.271], [4.18, 2.271], [4.43, 2.314], [4.90, 2.414]],
        &[[3.46, 2.455], [3.69, 2.565], [4.06, 2.73], [4.43, 2.855], [4.90, 2.97]],
    ],
    quarter_bar: 4.17,
    hood: 1.25,
    screen: [2.27, 3.78],
    brow: 5.13,
    crew: 8.16,
    hatches: [[2.18, 1.311, 0.62, 0.376], [1.70, 0.705, 0.62, 0.456]],
    cloth: [rgb(0x74777d), rgb(0x94837d)],
    shell: rgb(0xd0ccc0),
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
