//! KTX-청룡(EMU-320, 160000호대, 8량). 몸을 만드는 법은 eum.rs와 같고 앞머리의 윤곽, 도장, 량수와 제원이 다르다.
//!
//! 앞머리와 도장의 자리는 601호를 옆에서 찍은 사진에서 원근을 풀어 읽었다(eum.rs의 머리말). 오차는 5 cm 안팎이다.
use super::eum::{CAB, CAB_FLOORS as END, MID_FLOORS as MID, RUNNING, Coach, Layout, Stock, build, plan};
use super::rig::{CarPlan, Curve, Rig, Room, Signal, Spec, guess, source};
use super::{Detail, Surfaces, mat};
use crate::train::emu_ktx::dimensions::{DRAGON_NOSE, REAR_WINDOWS};
use crate::train::util::rgb;

const fn middle(layout: Layout, collector: bool, turned: bool) -> Coach {
    Coach { layout, superior: false, cab: false, collector, turned }
}
pub(super) const LONG: Stock = Stock {
    keys: ["cheongryong labels", "cheongryong desk"],
    labels: mat("cheongryong labels"),
    desk: mat("cheongryong desk"),
    dragon: true,
    blue: DRAGON_NOSE.blue,
    skirt: DRAGON_NOSE.skirt,
    top: DRAGON_NOSE.top,
    crease: DRAGON_NOSE.crease,
    black: DRAGON_NOSE.black,
    wave: DRAGON_NOSE.wave,
    joints: [&[[2.56, 2.045], [3.44, 0.889]], &[[4.08, 1.0], [4.08, 1.16], [6.87, 3.065], [6.87, 3.68]]],
    quarter: DRAGON_NOSE.quarter,
    quarter_bar: 4.17,
    hood: DRAGON_NOSE.hood,
    screen: DRAGON_NOSE.screen,
    brow: DRAGON_NOSE.brow,
    crew: DRAGON_NOSE.crew,
    hatches: DRAGON_NOSE.hatches,
    cloth: [rgb(0x6e6c6a), rgb(0x94837d)],
    shell: rgb(0xd0ccc0),
    carpet: [rgb(0x9b8b70), rgb(0x65303c)],
    // 좌석 46·76·55·68·74·68·76·52. 2호차는 좌석도 19열 모두 2+2로 합계 515명에 맞춘다.
    cars: &[
        Coach { layout: Layout::LastCd, superior: true, cab: true, collector: false, turned: false },
        middle(Layout::Full(19), true, false),
        middle(Layout::Accessible, false, false),
        middle(Layout::Full(17), false, false),
        middle(Layout::FirstAb(19), false, true),
        middle(Layout::Full(17), false, true),
        middle(Layout::Full(19), true, true),
        Coach { layout: Layout::Full(REAR_WINDOWS), superior: false, cab: true, collector: false, turned: true },
    ],
};
#[cfg(test)]
pub(super) fn make(kit: &Surfaces) -> Detail {
    make_with_controls(kit).0
}
pub(super) fn make_with_controls(kit: &Surfaces) -> (Detail, Vec<super::Control>) {
    build(kit, &LONG, RUNNING)
}

const CARS: [CarPlan; 8] = [
    plan("우등실 제어차", &LONG, 0),
    plan("일반실 동력차(집전)", &LONG, 1),
    plan("일반실 동력차", &LONG, 2),
    plan("일반실 동력차", &LONG, 3),
    plan("일반실 동력차", &LONG, 4),
    plan("일반실 동력차", &LONG, 5),
    plan("일반실 동력차(집전)", &LONG, 6),
    plan("일반실 제어차", &LONG, 7),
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
