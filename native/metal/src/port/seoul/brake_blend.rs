//! src/seoul/brake-blend.ts
use crate::lines::clamp;
use crate::train::fleet::TrainSpec;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarBrake {
    pub motor: bool,
    pub bc: f64,
    pub mr: f64,
    pub regen: f64,
}

/// Representative formations in lead-to-rear order. Not fleet telemetry.
/// `None` when every car is motored.
fn formation(train: &TrainSpec) -> Option<&'static [u8]> {
    match train.count as usize {
        10 if train.code == "K4" => Some(b"TMMTMMTMMT"),
        10 => Some(b"TMMTMTTMMT"),
        8 => Some(b"TMMTTMMT"),
        6 => Some(b"TMMTMT"),
        4 => Some(b"TMMT"),
        _ => None,
    }
}

/// Whether the car `i` has traction motors.
pub fn is_motor(train: &TrainSpec, i: usize) -> bool {
    formation(train).is_none_or(|roles| roles[i] == b'M')
}

/// The compressors stand on the ends, and in the middle of ten cars.
pub fn compressor_car(count: usize, i: usize) -> bool {
    i == 0 || i == count - 1 || count == 10 && i == 5
}

/// Normalised braking effort; both air pressures are in kPa.
#[derive(Clone, Debug)]
pub struct BrakeBlend {
    pub cars: Vec<CarBrake>,
    pub cut_out: bool,
    pub regen: f64,
    pub air: f64,
    /// One governor starts and stops all compressors of the train. They
    /// stand still without the overhead supply.
    pub compressor: bool,
    motor_share: f64,
    pub(crate) charging: bool,
}
impl BrakeBlend {
    pub fn new(train: &TrainSpec) -> Self {
        let roles = formation(train);
        let cars: Vec<CarBrake> = (0..train.count as usize)
            .map(|i| CarBrake { motor: roles.is_none_or(|r| r[i] == b'M'), bc: 0., mr: 900., regen: 0. })
            .collect();
        let motor_share = cars.iter().filter(|c| c.motor).count() as f64 / cars.len() as f64;
        Self { cars, cut_out: false, regen: 0., air: 0., compressor: false, motor_share, charging: false }
    }

    /// `demand` 1 is the full service brake. The emergency brake reaches 440 kPa.
    pub fn update(&mut self, dt: f64, demand: f64, kmh: f64, emergency: bool, supplied: bool) {
        // KSR2014A097 gives an example of fading from 11 to 4 km/h.
        // Motor cars take a share of the trailers' effort before air fills in.
        let fade = if self.cut_out || !supplied || emergency { 0. } else { clamp((kmh - 4.) / 7., 0., 1.) };
        let share = self.motor_share;
        let electric = (demand * 0.8 / share).min(1.) * fade;
        let regen = electric * share;
        let air = demand - regen;
        self.compressor = self.charging && supplied;
        if !self.charging && regen == self.regen && air == self.air {
            return;
        }
        self.regen = regen;
        self.air = air;
        let motor_air = (demand - electric).max(0.);
        let trailer_air = if share == 1. { 0. } else { (air - motor_air * share) / (1. - share) };
        let mut lowest = 900f64;
        for car in &mut self.cars {
            let pressure = 360. * if car.motor { motor_air } else { trailer_air };
            let draw = (pressure - car.bc).max(0.) * 0.1;
            car.bc = pressure;
            car.regen = if car.motor { electric } else { 0. };
            car.mr = clamp(car.mr - draw + if self.charging && supplied { dt * 3. } else { 0. }, 810., 900.);
            lowest = lowest.min(car.mr);
        }
        self.charging = lowest < if self.charging { 900. } else { 850. };
        self.compressor = self.charging && supplied;
    }
}
