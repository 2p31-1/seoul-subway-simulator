//! SRT로 다니던 KTX-산천 120000호대와 130000호대. 뼈대는 sancheon.rs와 같고 도장, 앞의 통풍 살, 객실이 다르다.
//!
//! 2026년 9월에 코레일과 SR이 합쳐진 뒤로 이름은 KTX-산천이고, 상아색과 자주색 도장은 그대로다.
//! 객실은 에스알이 주문한 130000호대(덮개가 달린 선반, 자주색 천, 누런 등)다. 차호는 303을 쓴다.
use super::rig::{Curve, Rig, Signal, Spec, guess, source};
use super::sancheon::{BRAKING, CAB, CARS, KORAIL, Look, ROOMS, TRACTION, WIKI, assemble, distant};
use super::{Detail, Model, Surfaces, mat};
use crate::train::util::rgb;

const LOOK: Look = Look {
    srt: true,
    print: mat("srt print"),
    number: "303",
    seats: "14D → 1A",
    cloth: [rgb(0xaea596), rgb(0x86113c)],
    weave: [1., 9.],
    trim: [rgb(0x4b3138), rgb(0x763c55)],
    rest: rgb(0xece6dc),
    wall: rgb(0xd8ccb6),
    carpet: rgb(0x4a3c36),
};
const PULL: Curve = TRACTION;
const SPEC: Spec = Spec {
    name: "KTX-산천 (SRT 도장)",
    cars: &CARS,
    width: source(2.970, WIKI),
    height: source(4.062, WIKI),
    axle_base: source(3.0, WIKI),
    wheel: guess(0.92, "같은 계열 차량의 값과 사진의 비율"),
    weight: source(406., KORAIL),
    seats: source(410, KORAIL),
    top_speed: source(305., KORAIL),
    power: source(8_800., KORAIL),
    traction: guess(PULL, "기동 견인력 210 kN과 출력 8,800 kW에서 계산. 곡선의 모양은 추정"),
    braking: guess(BRAKING, "300 km/h에서 비상 제동 거리 3,300 m인 것보다 약하게 어림"),
    start_acceleration: source(0.45, KORAIL),
    emergency_deceleration: source(1.06, WIKI),
    electric_brake: source("회생과 발전", WIKI),
    supply: source("교류 25 kV 60 Hz", KORAIL),
    signals: source(&[Signal::Ats, Signal::Atp, Signal::Tvm], KORAIL),
    pantographs: guess(2, "동력차마다 하나. 사진"),
};
pub const RIG: Rig = Rig { spec: &SPEC, cab: Some(&CAB), rooms: &ROOMS };

pub(super) fn far(kit: &Surfaces) -> Model {
    distant(kit, &LOOK)
}
pub(super) fn make(kit: &Surfaces) -> Detail {
    assemble(kit, &LOOK)
}

#[cfg(test)]
mod tests {
    #[test]
    fn srt_fits() {
        super::super::sancheon::tests::fits(&super::LOOK);
    }
}
