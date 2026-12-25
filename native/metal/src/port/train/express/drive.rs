//! 운전 모형에 넘길 제원 표. 차종마다 적은 `rig::Spec`에서 단위를 바꾸고, 거기에 없는 값은 어림해 근거와 함께 채운다.
use super::rig::{Curve, Fact, Proof, Signal, guess, read};
use crate::train::intercity::IntercityKind;

/// 차 하나. 관절 대차의 축은 이웃한 두 차에 하나씩 나눠 센다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Car {
    /// m
    pub length: f64,
    pub axles: u8,
    pub driven_axles: u8,
    /// 빈 차의 무게(t).
    pub mass: f64,
}
/// 속도는 km/h, 가속과 감속은 km/h/s, 무게는 t, 힘은 kN, 출력은 kW다. 편성 전체의 값이다.
#[derive(Clone, Debug)]
pub struct Drive {
    pub name: &'static str,
    pub max_speed: Fact<f64>,
    /// 평지에서 빈 차의 기동 가속도.
    pub accel: Fact<f64>,
    pub brake: Fact<f64>,
    pub emergency: Fact<f64>,
    pub mass: Fact<f64>,
    /// 좌석이 다 찬 승객의 무게. 서서 가는 손님은 넣지 않았다.
    pub payload: Fact<f64>,
    pub power: Fact<f64>,
    pub traction: Fact<f64>,
    pub traction_curve: Fact<Curve>,
    /// 전기 제동력. `blend`보다 느리면 공기 제동으로 넘어간다.
    pub electric_curve: Fact<Vec<[f64; 2]>>,
    /// 주행저항 `A + B v + C v²`의 세 수.
    pub resistance: Fact<[f64; 3]>,
    pub cars: Fact<Vec<Car>>,
    pub blend: Fact<f64>,
    pub regen: Fact<bool>,
    /// 역행 단과 제동 단의 수.
    pub notches: Fact<[u8; 2]>,
    pub cruise: Fact<bool>,
    pub supply: Fact<&'static str>,
    pub safety: Fact<&'static [Signal]>,
}

fn map<T, U>(f: Fact<T>, to: impl Fn(T) -> U) -> Fact<U> {
    Fact { value: to(f.value), proof: f.proof }
}
fn guessed<T>(value: T, from: &'static str) -> Fact<T> {
    Fact { value, proof: Proof::Guess(from) }
}

pub fn drive(kind: IntercityKind) -> Option<Drive> {
    let spec = super::rig(kind)?.spec;
    let hauled = kind == IntercityKind::Mugunghwa;
    let fast = spec.top_speed.value > 200.;
    let mass = spec.weight.value;
    let length: f64 = spec.cars.iter().map(|c| c.length()).sum();
    let axles = |i: usize| spec.cars[i].shared.iter().map(|s| if *s { 1u8 } else { 2 }).sum::<u8>();
    let (all, driven) = (0..spec.cars.len()).fold((0., 0.), |(a, d), i| (a + axles(i) as f64, d + spec.cars[i].driven as f64));
    // 구동축에 실린 무게. 나머지 무게는 다른 축에 고르게 나눈다.
    let load = match kind {
        IntercityKind::Ktx | IntercityKind::Sancheon | IntercityKind::Srt => 17.,
        IntercityKind::Mugunghwa => 22.,
        _ => mass / all * 1.08,
    };
    let rest = if all > driven { (mass - load * driven) / (all - driven) } else { 0. };
    let car = |i: usize| {
        let c = &spec.cars[i];
        let (n, d) = (axles(i) as f64, c.driven as f64);
        Car { length: c.length(), axles: axles(i), driven_axles: c.driven, mass: load * d + rest * (n - d) }
    };
    // 구르는 저항은 무게에, 공기 저항은 편성의 길이에 비례하게 둔다.
    let drag = if fast { 2.35e-6 * length } else { 6.0e-6 * length } + if hauled { 2.0e-4 } else { 0. };
    let resistance = [mass * 0.0056, mass * 7.4e-5, drag];
    // 전기 제동은 기동 견인력의 여덟 할에서 시작해 정격 출력을 넘지 않는다.
    let (pull, power) = (read(spec.traction.value, 0.), spec.power.value);
    let most = if hauled { 216. } else { pull * 0.8 };
    let electric = (0..=(spec.top_speed.value / 10.).ceil() as usize).map(|k| k as f64 * 10.).map(|v| [v, if v == 0. { most } else { most.min(power * 3.6 / v) }]);
    let brakes = spec.electric_brake.value;
    Some(Drive {
        name: spec.name,
        max_speed: spec.top_speed,
        accel: map(spec.start_acceleration, |a| a * 3.6),
        brake: map(spec.braking, |c| c.iter().map(|p| p[1]).fold(0., f64::max) * 3.6),
        emergency: map(spec.emergency_deceleration, |a| a * 3.6),
        mass: spec.weight,
        payload: guessed(spec.seats.value as f64 * 0.075, "좌석마다 75 kg"),
        power: spec.power,
        traction: map(spec.traction, |c| read(c, 0.)),
        traction_curve: spec.traction,
        electric_curve: guessed(electric.collect(), "기동 견인력의 80%와 정격 출력 가운데 작은 값. 8200호대만 공개된 최대 216 kN"),
        resistance: guessed(resistance, "무게와 편성 길이에 비례하게 둔 게임용 식"),
        cars: guessed((0..spec.cars.len()).map(car).collect(), "편성 무게를 구동축과 다른 축으로 나눔"),
        blend: guess(if hauled { 20. } else { 8. }, "공개된 값을 찾지 못함"),
        regen: Fact { value: brakes.contains("회생"), proof: spec.electric_brake.proof },
        notches: guess(if hauled { [8, 7] } else { [4, 7] }, "공개된 값을 찾지 못함. 게임의 단 수"),
        cruise: guess(!hauled, "공개된 값을 찾지 못함"),
        supply: spec.supply,
        safety: spec.signals,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_train_can_be_driven_at_its_top_speed() {
        use IntercityKind::*;
        let mut found = 0;
        for kind in [Ktx, Sancheon, Eum, Cheongryong, Mugunghwa, Itx, Srt, Cheongchun, Maeum] {
            let Some(d) = drive(kind) else { continue };
            found += 1;
            let cars = &d.cars.value;
            let sum: f64 = cars.iter().map(|c| c.mass).sum();
            assert!((sum - d.mass.value).abs() < 1e-6 && cars.iter().all(|c| c.mass > 15.), "{} {cars:?}", d.name);
            let v = d.max_speed.value;
            let [a, b, c] = d.resistance.value;
            let (pull, drag) = (read(d.traction_curve.value, v), a + b * v + c * v * v);
            println!("{}: {v} km/h에서 견인 {pull:.0} kN, 저항 {drag:.0} kN", d.name);
            assert!(pull > drag, "{}", d.name);
            // 구동축의 무게로 기동 견인력을 낼 수 있다(점착 계수 0.40 아래).
            let load: f64 = cars.iter().filter(|c| c.driven_axles > 0).map(|c| c.mass * c.driven_axles as f64 / c.axles as f64).sum();
            assert!(d.traction.value / (load * 9.81) < 0.40, "{} {}", d.name, d.traction.value / (load * 9.81));
            assert!(d.emergency.value > 0. && d.brake.value > 0. && d.accel.value > 0.);
            assert!(d.electric_curve.value.iter().all(|[v, f]| f * v / 3.6 <= d.power.value + 1e-6));
        }
        assert!(found >= 5);
        let ktx = drive(Ktx).unwrap();
        assert_eq!(ktx.cars.value.iter().map(|c| c.axles as u32).sum::<u32>(), 46);
        assert_eq!(ktx.cars.value.iter().map(|c| c.driven_axles as u32).sum::<u32>(), 12);
    }
}
