//! 운전할 수 있는 열차에 필요한 자료의 자리: 제원, 굽은 선로에 놓는 치수, 운전실, 걷는 자리, 움직이는 마디.
//! 차종마다 자기 파일에 `SPEC`, `CAB`, `ROOMS` 상수를 두고 `mod.rs`의 `rig`에 한 줄을 더한다.
//! 좌표는 모두 그 차의 것이다(m, 앞이 -z, 오른쪽이 +x, 레일면이 0).
use crate::geom::{Matrix4, v3};
use crate::train::geometry::V;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Proof {
    /// 공개된 자료의 값. 어디의 자료인지 적는다.
    Source(&'static str),
    /// 추정한 값. 무엇에서 어림했는지 적는다.
    Guess(&'static str),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fact<T> {
    pub value: T,
    pub proof: Proof,
}
/// 출처 글은 코드와 시험에만 두고 앱 실행 파일에는 담지 않는다.
const fn kept(from: &'static str) -> &'static str {
    if cfg!(test) { from } else { "" }
}
pub const fn source<T: Copy>(value: T, from: &'static str) -> Fact<T> {
    Fact { value, proof: Proof::Source(kept(from)) }
}
pub const fn guess<T: Copy>(value: T, from: &'static str) -> Fact<T> {
    Fact { value, proof: Proof::Guess(kept(from)) }
}

/// 한 차를 굽은 선로에 놓는 치수. 돌려 이은 차도 돌리기 전의 좌표로 적는다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarPlan {
    pub name: &'static str,
    /// 앞뒤 연결면의 z.
    pub faces: [f64; 2],
    /// 앞뒤 대차(회전 중심)의 z. 관절 대차는 연결면에 있고 이웃 차와 하나를 함께 쓴다.
    pub bogies: [f64; 2],
    pub shared: [bool; 2],
    /// 전동기가 있는 축의 수.
    pub driven: u8,
    /// 객실이나 운전실 바닥의 높이.
    pub floor: f64,
    pub turned: bool,
}
impl CarPlan {
    pub const fn length(&self) -> f64 {
        self.faces[1] - self.faces[0]
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signal {
    Ats,
    Atp,
    Tvm,
}
/// 속도(km/h)와 값의 꺾은선.
pub type Curve = &'static [[f64; 2]];
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub name: &'static str,
    pub cars: &'static [CarPlan],
    pub width: Fact<f64>,
    pub height: Fact<f64>,
    pub axle_base: Fact<f64>,
    pub wheel: Fact<f64>,
    /// 빈 차의 무게(t)와 좌석 수.
    pub weight: Fact<f64>,
    pub seats: Fact<u32>,
    /// 영업 최고 속도(km/h)와 출력(kW).
    pub top_speed: Fact<f64>,
    pub power: Fact<f64>,
    /// 편성 전체의 견인력(kN)과 상용 제동의 감속도(m/s²).
    pub traction: Fact<Curve>,
    pub braking: Fact<Curve>,
    pub start_acceleration: Fact<f64>,
    pub emergency_deceleration: Fact<f64>,
    /// 전기 제동의 방식.
    pub electric_brake: Fact<&'static str>,
    pub supply: Fact<&'static str>,
    pub signals: Fact<&'static [Signal]>,
    pub pantographs: Fact<u8>,
}
/// 꺾은선에서 읽는다. 양 끝 밖에서는 끝의 값이다.
pub fn read(curve: Curve, at: f64) -> f64 {
    let k = curve.partition_point(|p| p[0] <= at);
    match (k.checked_sub(1).map(|i| curve[i]), curve.get(k)) {
        (Some([a, p]), Some([b, q])) => p + (q - p) * (at - a) / (b - a),
        (Some([_, p]), None) => p,
        (None, Some([_, q])) => *q,
        (None, None) => 0.,
    }
}

/// 운전실에서 나중에 그림을 그릴 화면. 네 모서리는 운전사가 볼 때 왼쪽 위에서 시계 방향이다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screen {
    pub name: &'static str,
    pub corners: [V; 4],
}
#[derive(Clone, Copy, Debug)]
pub struct Cab {
    /// 앉은 운전사의 눈. 운전대가 왼쪽이면 그 자리, 다음이 가운데다.
    pub eyes: [V; 2],
    pub screens: &'static [Screen],
    pub floor: f64,
    pub proof: Proof,
}
/// 걸을 수 있는 네모난 바닥. `y`는 앞과 뒤의 높이라 비탈이면 다르다. 계단은 단마다 하나씩 적는다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Floor {
    pub x: [f64; 2],
    pub z: [f64; 2],
    pub y: [f64; 2],
}
#[derive(Clone, Copy, Debug)]
pub struct Room {
    /// 편성에서의 차례(앞에서부터 0).
    pub car: usize,
    pub floors: &'static [Floor],
}
/// 한 차종의 자료.
#[derive(Clone, Copy, Debug)]
pub struct Rig {
    pub spec: &'static Spec,
    pub cab: Option<&'static Cab>,
    pub rooms: &'static [Room],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// 1이면 다 편 것이다.
    Pantograph,
    /// 0에서 1까지가 한쪽으로 닦는 길이다.
    Wiper,
    /// 값이 굴러간 각(rad)이다.
    Wheels,
    /// 값이 차체에 대해 돈 각(rad)이다.
    Bogie,
    /// 차의 왼쪽(0), 오른쪽(1) 문. 양 끝에 문이 있는 차의 둘째 문에도 쓴다.
    Door(usize),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    /// 마디의 원점을 지나는 축과, 값이 1일 때의 각.
    Turn(V, f64),
    /// 값이 1일 때 옮겨 가는 거리.
    Slide(V),
}
/// 움직이는 마디. `home`은 값이 0일 때의 자리다.
#[derive(Clone, Copy, Debug)]
pub struct Joint {
    pub part: Part,
    pub node: usize,
    pub home: Matrix4,
    pub motion: Motion,
}
impl Motion {
    /// 기준 자세에서 마디 자체의 축을 따라 움직인다. 입력의 범위와 단위는 마디마다 다르다.
    pub fn at(self, home: Matrix4, amount: f64) -> Matrix4 {
        let mut local = Matrix4::new();
        match self {
            Motion::Turn([x, y, z], angle) => local.make_rotation_axis(v3(x, y, z), angle * amount),
            Motion::Slide([x, y, z]) => local.make_translation(x * amount, y * amount, z * amount),
        };
        *Matrix4::new().multiply_matrices(home, local)
    }
}
impl Joint {
    pub fn at(&self, amount: f64) -> Matrix4 {
        self.motion.at(self.home, amount)
    }
}

#[cfg(test)]
pub(super) fn check(rig: &Rig, lengths: &[f64]) {
    let spec = rig.spec;
    assert_eq!(spec.cars.len(), lengths.len(), "{} 량수", spec.name);
    for (i, (car, length)) in spec.cars.iter().zip(lengths).enumerate() {
        assert!((car.length() - length).abs() < 1e-6, "{} {i} 길이", spec.name);
        assert!(car.bogies[0] < car.bogies[1], "{} {i} 대차", spec.name);
        for k in 0..2 {
            assert!(!car.shared[k] || (car.bogies[k] - car.faces[k]).abs() < 1e-6, "{} {i} 관절", spec.name);
        }
    }
    for curve in [spec.traction.value, spec.braking.value] {
        assert!(curve.windows(2).all(|w| w[0][0] < w[1][0]) && curve.iter().all(|p| p[1] >= 0.));
    }
    // 견인력과 속도의 곱이 출력을 넘지 않는다.
    for v in 1..=spec.top_speed.value as usize {
        let v = v as f64;
        assert!(read(spec.traction.value, v) * v / 3.6 < spec.power.value * 1.03, "{} {v} km/h", spec.name);
    }
    for room in rig.rooms {
        assert!(room.car < lengths.len() && !room.floors.is_empty());
        for f in room.floors {
            assert!(f.x[0] < f.x[1] && f.z[0] < f.z[1]);
        }
    }
}
