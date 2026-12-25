//! Grip between wheel and rail in rain and snow. docs/driving-weather.md has
//! the sources. Efforts are accelerations of the train in m/s², speeds m/s.
use super::fall::Fall;
use crate::course::Course;
use crate::lines::{clamp, mix};
use crate::scene::bridges::covered_cheongdam;
use crate::seoul::brake_blend::is_motor;
use crate::seoul::environment::Weather;
use std::sync::Arc;

const G: f64 = 9.806;
/// Tyres, or a train without wheels.
const NO_RAIL: [&str; 3] = ["Kj", "Kn", "Kp"];
/// Linear motors pull at the plate between the rails, not through the wheels.
const LINEAR: [&str; 2] = ["Kb", "Kk"];

/// The planning formula for Korean electric multiple units (J. Korea
/// Academia-Industrial 16-11, 2015, eq. 3). It is meant to be safe, so dry
/// rail gives more.
fn planned(v: f64) -> f64 {
    let kmh = v * 3.6;
    0.245 * (1. + 0.05 * kmh) / (1. + 0.1 * kmh)
}
/// Shares of that figure. Estimates, chosen so that wet rail and leaves come
/// out within what was measured on trains (0.05 to 0.2 and 0.025 to 0.1).
const DRY: f64 = 1.4;
/// Washed rail in light and in very heavy rain.
const WASHED: [f64; 2] = [0.65, 0.55];
/// The first rain and drizzle mix with the dust and grease on the rail.
const GREASY: f64 = 0.4;
/// The first flakes, and 3 cm an hour.
const SNOW: [f64; 2] = [0.55, 0.45];
const ICE: f64 = 0.28;
/// What wet leaves leave of the grip.
const LEAVES: f64 = 0.75;
/// Rail differs from place to place, by up to this share.
const PATCHY: f64 = 0.14;
/// Metres under a roof after which a wet wheel is dry again. An estimate.
const DRYING: f64 = 150.;
/// Rotating mass against the mass of the car, of the same paper.
const SPIN_MASS: [f64; 2] = [0.06, 0.14];

/// The wheels of one car.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wheels {
    pub motor: bool,
    /// 0 dry, 1 wet.
    pub wet: f64,
    /// Rim speed over that of the train: spinning above 0, sliding below.
    pub creep: f64,
    /// Share of the effort that the slip control has taken away.
    held: f64,
    releasing: bool,
}

#[derive(Clone, Debug)]
pub struct Adhesion {
    fall: Fall,
    pub cars: Vec<Wheels>,
    /// mm of rain or cm of snow since it began.
    pub fallen: f64,
    /// What the wheels are asked for, as opposed to what the train does.
    pub(crate) asked: f64,
    share: f64,
    linear: bool,
    leaves: bool,
    /// Seconds for which the air brake spares the motor cars after a slide.
    even: f64,
    /// Where the roofs were last looked at.
    seen: f64,
    /// The next place without a roof, from every ten metres on.
    open: Arc<[f64]>,
}

fn roofed(c: &Course, d: f64) -> bool {
    let st = c.nearest(d);
    c.tunnel(d) || (d - st.d).abs() < st.half || covered_cheongdam(c, d)
}

impl Adhesion {
    /// None where the weather does not matter. `began` when it has only just
    /// changed, else it has rained or snowed for a while.
    pub fn new(c: &Course, fall: Fall, position: f64, began: bool, leaves: bool) -> Option<Self> {
        let train = &c.line.train;
        if fall.rate() == 0. || !c.line.code.starts_with('K') || NO_RAIL.contains(&&*train.code) {
            return None;
        }
        let cars: Vec<Wheels> =
            (0..train.count as usize).map(|i| Wheels { motor: is_motor(train, i), ..Default::default() }).collect();
        let share = cars.iter().filter(|w| w.motor).count() as f64 / cars.len() as f64;
        let hours = if fall.weather == Weather::Snow { 2. } else { 0.5 };
        let fallen = if began { 0. } else { hours * fall.rate() };
        let mut next = f64::INFINITY;
        let mut open: Vec<f64> = (0..=(c.length / 10.) as usize)
            .rev()
            .map(|i| {
                let d = i as f64 * 10.;
                if !roofed(c, d) {
                    next = d;
                }
                next
            })
            .collect();
        open.reverse();
        let mut out = Self { fall, cars, fallen, asked: 0., share, linear: LINEAR.contains(&&*train.code), leaves, even: 0., seen: f64::NAN, open: open.into() };
        out.look(c, position, f64::INFINITY);
        Some(out)
    }
    pub fn fall(&self) -> Fall {
        self.fall
    }
    pub(crate) fn set_amount(&mut self, amount: f64) {
        self.fall.amount = amount;
    }
    /// Wet the wheels in the open and dry them under a roof.
    fn look(&mut self, c: &Course, position: f64, moved: f64) {
        self.seen = position;
        let count = self.cars.len() as f64;
        for (i, w) in self.cars.iter_mut().enumerate() {
            let d = position + (count / 2. - i as f64 - 0.5) * c.length_of_car;
            w.wet = if roofed(c, d) { (w.wet - moved / DRYING).max(0.) } else { 1. };
        }
    }
    /// Grip in the open against the planning formula.
    fn share_left(&self) -> f64 {
        let rate = self.fall.rate();
        if self.fall.weather == Weather::Snow {
            let snow = mix(SNOW[0], SNOW[1], clamp(rate / 3., 0., 1.));
            return mix(snow, ICE, clamp((rate - 3.) / 5., 0., 1.));
        }
        // It takes about a millimetre to wash the rail, and drizzle never does.
        let washed = clamp(self.fallen, 0., 1.) * clamp(rate, 0., 1.);
        mix(GREASY, mix(WASHED[0], WASHED[1], clamp(rate / 60., 0., 1.)), washed) * if self.leaves { LEAVES } else { 1. }
    }
    /// The effort at which wheels in the open let go, at worst.
    fn least(&self, v: f64) -> f64 {
        planned(v) * G * self.share_left() * (1. - PATCHY)
    }
    /// The braking a careful driver counts on between here and `ahead`.
    pub fn braking(&self, c: &Course, position: f64, ahead: f64, v: f64) -> f64 {
        let from = (position / 10.).max(0.) as usize;
        let roof = position >= ahead && roofed(c, position) || self.open.get(from).is_none_or(|open| *open > ahead);
        let dry = self.linear || roof && self.cars.iter().all(|w| w.wet == 0.);
        if dry {
            return f64::INFINITY;
        }
        // Downhill a part of the grip only holds the train back. Take the
        // steepest mean fall of the way that is left.
        let way = clamp(ahead - position, 0., 1000.) / 10.;
        let (mut sum, mut fall) = (0., 0f64);
        for i in 1..=10 {
            sum += c.grade(position + way * (10.5 - f64::from(i)));
            fall = fall.min(sum / f64::from(i));
        }
        (0.8 * self.least(v) + G * fall).max(0.06)
    }
    /// The most power that does not make the wheels spin.
    pub fn power(&self, v: f64) -> f64 {
        if self.linear || self.cars.iter().all(|w| w.wet == 0.) { f64::INFINITY } else { 0.9 * self.share * self.least(v) }
    }
    /// Rim speed of the first motor car, which the speedometer shows.
    pub fn rim_speed(&self, v: f64) -> f64 {
        (v + self.cars.iter().find(|w| w.motor).map_or(0., |w| w.creep)).max(0.)
    }
    /// Shares of the cars which spin and which slide.
    pub fn slipping(&self) -> [f64; 2] {
        let count = |test: fn(&Wheels) -> bool| self.cars.iter().filter(|w| test(w)).count() as f64 / self.cars.len() as f64;
        [count(|w| w.creep > 0.15), count(|w| w.creep < -0.15)]
    }
    /// At rest there is nothing to hold on to.
    pub(crate) fn rest(&mut self) {
        self.asked = 0.;
        self.even = 0.;
        for w in &mut self.cars {
            (w.creep, w.held, w.releasing) = (0., 0., false);
        }
    }
    pub(crate) fn pass(&mut self, dt: f64) {
        self.fallen += self.fall.rate() * dt / 3600.;
    }
    /// What the rail takes of an effort. `service` is the full service brake.
    /// The second value is how far locked wheels were dragged, in metres.
    pub(crate) fn hold(&mut self, c: &Course, position: f64, v: f64, effort: f64, service: f64, emergency: bool, dt: f64) -> [f64; 2] {
        let moved = (position - self.seen).abs();
        if moved >= 2. {
            self.look(c, position, moved);
        }
        if self.linear && !emergency {
            return [effort, 0.];
        }
        let (left, count) = (self.share_left(), self.cars.len() as f64);
        self.even = (self.even - dt).max(0.);
        // As in brake_blend.rs: the motors take a share of the trailers' brake.
        let brake = (-effort).max(0.);
        let electric = (brake * 0.8 / self.share).min(service) * clamp((v * 3.6 - 4.) / 7., 0., 1.);
        let motor = if emergency || self.even > 0. { brake } else { brake.max(electric) };
        let trailer = if self.share == 1. { 0. } else { ((brake - motor * self.share) / (1. - self.share)).max(0.) };
        let (mut total, mut dragged) = (0., 0f64);
        for (i, w) in self.cars.iter_mut().enumerate() {
            let asked = match (effort > 0., w.motor) {
                (true, true) => effort / self.share,
                (true, false) => 0.,
                (false, true) => -motor,
                (false, false) => -trailer,
            };
            let d = position - i as f64 * c.length_of_car;
            let place = 1. + PATCHY * (0.6 * (d / 23.).sin() + 0.4 * (d / 7.3).sin());
            // Sliding rubs less than rolling.
            let limit = planned(v) * G * mix(DRY, left, w.wet) * place * (1. - 0.3 * (w.creep.abs() / 4.).min(1.));
            let wheel = asked * (1. - w.held);
            if w.creep == 0. && wheel.abs() <= limit {
                w.held = (w.held - 0.35 * dt).max(0.);
                w.releasing = false;
                total += wheel;
                continue;
            }
            let way = if w.creep == 0. { wheel.signum() } else { w.creep.signum() };
            let spun = w.creep + (wheel - way * limit) / SPIN_MASS[usize::from(w.motor)] * dt;
            // Wheels that come back to the speed of the train roll again.
            w.creep = if spun * way <= 0. { 0. } else { spun.max(-v) };
            total += way * limit;
            if w.creep < -0.15 {
                self.even = 5.;
            }
            // The control lets go of a slip and takes hold again after it.
            let slip = w.creep.abs();
            w.releasing = slip > (0.08 * v).max(0.6) || w.releasing && slip > 0.1;
            w.held = if w.releasing { (w.held + 4. * dt).min(0.8) } else { (w.held - 0.35 * dt).max(0.) };
            if v > 0.5 && -w.creep > 0.7 * v {
                dragged = dragged.max(v * dt);
            }
        }
        [total / count, dragged]
    }
}
