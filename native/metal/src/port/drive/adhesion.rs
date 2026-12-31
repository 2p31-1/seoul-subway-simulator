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

/// Cut back to regain rolling contact, then stay just below the last peak
/// before probing again. Only the 0.2 s cut comes from a running test.
const CUT: f64 = 0.2;
const FOLLOW: f64 = 1.4;

/// The wheels of one car.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wheels {
    pub motor: bool,
    /// Equal unit masses until the train's load is available.
    tonnes: f64,
    /// 0 dry, 1 wet.
    pub wet: f64,
    /// Rim speed over that of the train: spinning above 0, sliding below.
    pub creep: f64,
    /// Signed effort at incipient slip, estimated here by the contact model.
    peak: f64,
    /// Seconds left in the torque cut and the following hold.
    recovery: f64,
}

impl Wheels {
    fn contact(&mut self, asked: f64, limit: f64, v: f64, dt: f64) -> f64 {
        let mass = SPIN_MASS[usize::from(self.motor)];
        if self.peak * asked <= 0. {
            self.recovery = 0.;
        } else if self.creep == 0. && asked.abs() <= limit {
            // With a sustainable order, go straight to the final ramp.
            self.recovery = self.recovery.min(CUT);
        }
        let cutting = self.recovery > FOLLOW;
        let wheel = if self.recovery > 0. {
            let reserve = if asked < 0. { 0.92 } else { 0.95 };
            let held = reserve * self.peak.abs().min(limit);
            // Taper the cut with the excess speed. A release in one step
            // would jerk the car as the tyre came back into rolling contact.
            let correction = if cutting { mass * self.creep.abs() / (CUT / 3.) } else { 0. };
            let ramp = (1. - self.recovery / CUT).max(0.);
            let cap = (mix(held, limit, ramp) - correction).max(0.);
            // If still slipping on very poor rail, finish the cut first.
            let floor = if cutting && self.creep != 0. { FOLLOW + dt } else { 0. };
            self.recovery = (self.recovery - dt).max(floor);
            asked.clamp(-cap, cap)
        } else {
            asked
        };
        if self.creep == 0. && (wheel.abs() <= limit || dt <= 0.) {
            return wheel.clamp(-limit, limit);
        }

        let way = if self.creep == 0. { wheel.signum() } else { self.creep.signum() };
        let sliding = way * limit * (1. - 0.3 * (self.creep.abs() / 4.).min(1.));
        let next = self.creep + (wheel - sliding) / mass * dt;
        if next * way <= 0. {
            // Use sliding friction only up to the instant of re-adhesion.
            let part = self.creep / (self.creep - next);
            self.creep = 0.;
            return mix(wheel.clamp(-limit, limit), sliding, part);
        }
        self.creep = next.max(-v);
        // Intervene sooner under braking to avoid locking a wheel.
        if !cutting && asked * way > 0. && (self.creep >= 0.56 || self.creep <= -0.15) {
            self.peak = sliding;
            self.recovery = CUT + FOLLOW;
        }
        sliding
    }
}

/// Recent passages of this train only. Remember 1.28 km without growing the
/// cache during a drive. Tag each slot so reversing or wrapping cannot turn an
/// unrelated piece of rail into a cleared one.
const CELL: f64 = 5.;
const CELLS: usize = 256;

#[derive(Clone, Debug, Default)]
struct SnowTrail(Vec<(i64, f64)>);

impl SnowTrail {
    fn new(weather: Weather) -> Self {
        if weather == Weather::Snow { Self(vec![(i64::MIN, 0.); CELLS]) } else { Self::default() }
    }
    fn cell(d: f64) -> i64 {
        (d / CELL).floor() as i64
    }
    fn leave(&mut self, from: f64, to: f64, fallen: f64) {
        let cell = Self::cell(from);
        if cell != Self::cell(to) {
            self.0[cell.rem_euclid(CELLS as i64) as usize] = (cell, fallen);
        }
    }
    fn grip(&self, d: f64, fallen: f64, base: f64) -> f64 {
        if self.0.is_empty() {
            return base;
        }
        let cell = Self::cell(d);
        let (here, when) = self.0[cell.rem_euclid(CELLS as i64) as usize];
        if here != cell {
            return base;
        }
        // One pass displaces only part of the snow. Another 2 mm covers
        // the rail again. Both the gain and the depth are estimates.
        let clear = clamp(1. - (fallen - when) / 0.2, 0., 1.);
        mix(base, 0.60, 0.25 * clear)
    }
}

#[derive(Clone, Debug)]
pub struct Adhesion {
    fall: Fall,
    pub cars: Vec<Wheels>,
    /// mm of rain or cm of snow since it began.
    pub fallen: f64,
    trail: SnowTrail,
    share: f64,
    total: f64,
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
    c.tunnel(d) || st.away(d) < 0. || covered_cheongdam(c, d)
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
            (0..train.count as usize).map(|i| Wheels { motor: is_motor(train, i), tonnes: 1., ..Default::default() }).collect();
        let total = cars.len() as f64;
        let share = cars.iter().filter(|w| w.motor).count() as f64 / total;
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
        let trail = SnowTrail::new(fall.weather);
        let mut out = Self { fall, cars, fallen, trail, share, total, linear: LINEAR.contains(&&*train.code), leaves, even: 0., seen: f64::NAN, open: open.into() };
        out.look(c, position, f64::INFINITY);
        Some(out)
    }
    /// The controller works per tonne of each car. Only the split of the
    /// command and the sum at the drawbar need the masses themselves.
    pub(crate) fn set_load(&mut self, tonnes: &[f64]) {
        if tonnes.len() != self.cars.len() || tonnes.iter().any(|t| !t.is_finite() || *t <= 0.) {
            return;
        }
        let total: f64 = tonnes.iter().sum();
        let powered: f64 = self.cars.iter().zip(tonnes).filter(|(w, _)| w.motor).map(|(_, t)| *t).sum();
        if !total.is_finite() || powered <= 0. {
            return;
        }
        self.share = powered / total;
        self.total = total;
        for (w, &mass) in self.cars.iter_mut().zip(tonnes) {
            w.tonnes = mass;
        }
    }
    pub fn fall(&self) -> Fall {
        self.fall
    }
    pub(crate) fn set_amount(&mut self, amount: f64) {
        self.fall.amount = amount;
    }
    /// Wet the wheels in the open and dry them under a roof.
    fn look(&mut self, c: &Course, position: f64, moved: f64) {
        for (i, w) in self.cars.iter_mut().enumerate() {
            let d = c.car(position, i as f64);
            if !self.trail.0.is_empty() && moved <= CELL && w.wet == 1. {
                self.trail.leave(c.car(self.seen, i as f64), d, self.fallen);
            }
            w.wet = if roofed(c, d) { (w.wet - moved / DRYING).max(0.) } else { 1. };
        }
        self.seen = position;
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
        self.even = 0.;
        for w in &mut self.cars {
            (w.creep, w.peak, w.recovery) = (0., 0., 0.);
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
        self.transmit(|i| c.car(position, i as f64), v, effort, service, emergency, dt)
    }
    fn transmit(&mut self, at: impl Fn(usize) -> f64, v: f64, effort: f64, service: f64, emergency: bool, dt: f64) -> [f64; 2] {
        if self.linear && !emergency {
            return [effort, 0.];
        }
        let left = self.share_left();
        self.even = (self.even - dt).max(0.);
        // As in brake_blend.rs: the motors take a share of the trailers' brake.
        let brake = (-effort).max(0.);
        let electric = (brake * 0.8 / self.share).min(service) * clamp((v * 3.6 - 4.) / 7., 0., 1.);
        let motor = if emergency || self.even > 0. { brake } else { brake.max(electric) };
        let trailer = if self.share == 1. { 0. } else { ((brake - motor * self.share) / (1. - self.share)).max(0.) };
        let base = planned(v) * G;
        let (mut total, mut dragged) = (0., 0f64);
        for (i, w) in self.cars.iter_mut().enumerate() {
            let asked = match (effort > 0., w.motor) {
                (true, true) => effort / self.share,
                (true, false) => 0.,
                (false, true) => -motor,
                (false, false) => -trailer,
            };
            let d = at(i);
            let place = 1. + PATCHY * (0.6 * (d / 23.).sin() + 0.4 * (d / 7.3).sin());
            let local = self.trail.grip(d, self.fallen, left);
            let limit = base * mix(DRY, local, w.wet) * place;
            total += w.contact(asked, limit, v, dt) * w.tonnes;
            if w.creep < -0.15 {
                self.even = 5.;
            }
            if v > 0.5 && -w.creep > 0.7 * v {
                dragged = dragged.max(v * dt);
            }
        }
        [total / self.total, dragged]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drive::effort::{Effort, INVERTER};
    use crate::seoul::dynamics::Ratings;

    const DT: f64 = 1. / 60.;

    #[test]
    fn traction_and_slide_protection_use_most_of_the_available_force() {
        for (motor, order) in [(true, 5. / 3.), (true, -3.5 / 3.6), (false, -1.31)] {
            for limit in [0.375, 0.5, 0.8] {
                let mut car = Wheels { motor, ..Default::default() };
                let (mut sum, mut peak, mut trips) = (0., 0f64, 0);
                for _ in 0..1800 {
                    let was = car.recovery;
                    let actual = car.contact(order, limit, 15., DT);
                    assert!(actual * order > 0. && actual.abs() <= limit + 1e-12);
                    sum += actual.abs();
                    peak = peak.max(car.creep.abs());
                    trips += usize::from(car.recovery > was);
                }
                let use_ratio = sum / (1800. * limit);
                println!("motor={motor} demand={order:.3} limit={limit:.3} use={use_ratio:.4} peak={peak:.3} trips={trips}");
                assert!((0.85..=0.95).contains(&use_ratio));
                assert!(trips > 10 && peak < if order > 0. { 0.8 } else { 0.55 });
            }
        }
    }

    #[test]
    fn easing_from_p5_to_a_sustainable_notch_stops_spin_and_improves_acceleration() {
        // Per motor car with half the mass on powered axles. Hold adhesion
        // fixed so both orders see the very same rail and starting slip.
        for (notch, limit) in [(4, 1.4), (3, 1.04)] {
            let mut full = Wheels { motor: true, ..Default::default() };
            let p5 = Ratings::default().traction(7.) * 2.;
            for _ in 0..120 {
                full.contact(p5, limit, 7., DT);
                if full.recovery > 0. {
                    break;
                }
            }
            assert!(full.creep >= 0.56);
            let mut eased = full;
            let (mut high, mut lower) = (0., 0.);
            for i in 0..480 {
                high += full.contact(p5, limit, 7., DT);
                lower += eased.contact(p5 * f64::from(notch) / 5., limit, 7., DT);
                if i >= 30 {
                    assert_eq!(eased.creep, 0.);
                }
            }
            println!("limit={limit} P5={:.4} P{notch}={:.4} m/s²", high / 960., lower / 960.);
            assert!(lower >= high);
        }
    }

    #[test]
    fn snow_remembers_only_the_rail_crossed_and_refills_in_both_directions() {
        let mut trail = SnowTrail::new(Weather::Snow);
        let untouched = ICE;
        let grip = |t: &SnowTrail, d, snow| t.grip(d, snow, untouched);
        trail.leave(2., 3., 1.);
        assert_eq!(grip(&trail, 2., 1.), untouched);
        trail.leave(3., 5., 1.);
        let fresh = grip(&trail, 2., 1.);
        let refilling = grip(&trail, 2., 1.1);
        assert!(fresh > refilling && refilling > untouched);
        assert_eq!(grip(&trail, 2., 1.21), untouched);
        assert_eq!(grip(&trail, 5., 1.), untouched);
        trail.leave(5., 3., 2.);
        assert_eq!(grip(&trail, 5., 2.), fresh);
        let span = CELL * CELLS as f64;
        assert_eq!(grip(&trail, span + 5., 2.), untouched);
        for i in 1..=10 * CELLS {
            trail.leave(i as f64 * CELL, (i + 1) as f64 * CELL, 2.);
        }
        assert_eq!(grip(&trail, 5., 2.), untouched);
        assert_eq!(trail.0.len(), CELLS);
        assert_eq!(grip(&SnowTrail::new(Weather::Snow), 5., 2.), untouched);
        assert!(SnowTrail::new(Weather::Rain).0.is_empty());
    }

    /// Equal-mass 5M5T reference, flat unroofed rail. No timetable, signals,
    /// stops or automatic control. Both the controller and orders are real.
    fn flat(weather: Weather, amount: f64, fallen: f64) -> Adhesion {
        let cars = b"TMMTMTTMMT".iter().map(|&kind| Wheels { motor: kind == b'M', tonnes: 1., wet: 1., ..Default::default() }).collect();
        Adhesion {
            fall: Fall { weather, amount }, cars, fallen, share: 0.5, total: 10., trail: SnowTrail::new(weather),
            linear: false, leaves: false, even: 0., seen: 0., open: Vec::new().into(),
        }
    }

    #[test]
    fn gentle_power_and_rest_do_not_leave_a_false_slip() {
        let mut rail = flat(Weather::Snow, 50., 6.);
        for _ in 0..120 {
            rail.transmit(|_| 0., 5., 1. / 6., 1., false, DT);
            assert_eq!(rail.rim_speed(5.), 5.);
        }
        for _ in 0..6 {
            rail.transmit(|_| 0., 5., 5. / 6., 1., false, DT);
        }
        assert!(rail.slipping()[0] > 0.);
        rail.rest();
        assert_eq!(rail.rim_speed(0.), 0.);
        assert!(rail.cars.iter().all(|w| w.creep == 0. && w.recovery == 0.));
        assert_eq!(rail.transmit(|_| 0., 0., 0., 1., false, DT), [0., 0.]);
    }

    #[test]
    fn level_p5_to_forty_and_eighty() {
        for (weather, amount, fallen, by40, by80) in [
            (Weather::Clear, 0., 0., 15., 37.),
            (Weather::Rain, 25., 1.5, 26., 57.),
            (Weather::Rain, 25., 0., 40., 90.),
            (Weather::Snow, 25., 2., 31., 69.),
            (Weather::Snow, 50., 6., 35., 77.),
            (Weather::Snow, 100., 16., 51., 110.),
        ] {
            let mut rail = flat(weather, amount, fallen);
            let train = Ratings::default();
            let mut command = Effort::new(INVERTER, 0.);
            let (mut x, mut v, mut t, mut forty) = (0f64, 0., 0., 0.);
            let (mut slip, mut last, mut jerk) = (0., 0., 0f64);
            let at = |pos: f64, i: usize| pos + 90. - i as f64 * 20.;
            while v * 3.6 < 80. && t < 150. {
                let power = train.traction(v);
                let prev = command.force();
                command.ask(power, power, false);
                let demand = command.step(power, DT);
                assert!((demand - prev).abs() <= DT * INVERTER.power.jerk + 1e-10);
                rail.pass(DT);
                if weather == Weather::Snow && (x - rail.seen).abs() >= 2. {
                    for i in 0..10 {
                        rail.trail.leave(at(rail.seen, i), at(x, i), rail.fallen);
                    }
                    rail.seen = x;
                }
                let force = if amount == 0. { demand } else { rail.transmit(|i| at(x, i), v, demand, train.service(), false, DT)[0] };
                if rail.slipping()[0] > 0. {
                    slip += DT;
                }
                jerk = jerk.max((force - last).abs() / DT);
                last = force;
                let next = (v + (force - train.resistance(v)) * DT).max(0.);
                x += (v + next) * 0.5 * DT;
                v = next;
                t += DT;
                if v * 3.6 >= 40. && forty == 0. {
                    forty = t;
                }
            }
            println!("{weather:?} {amount} initial={fallen} 40={forty:.2}s 80={t:.2}s any_spin={:.1}% contact_jerk={jerk:.3}", 100. * slip / t);
            assert!(v.is_finite() && v * 3.6 >= 80. && (14.0..by40).contains(&forty) && (36.0..by80).contains(&t));
            assert!(slip < 0.55 * t && jerk < 2.5);
        }
    }

    #[test]
    fn powered_mass_and_each_cars_own_contact_limit_set_the_force() {
        let mut rail = flat(Weather::Rain, 25., 1.5);
        let tare = [33., 40., 42., 27.5, 42., 32., 27.5, 40., 42., 33.];
        rail.set_load(&tare);
        assert_eq!(rail.share, 206. / 359.);
        assert!((rail.power(15.) - 0.9 * 206. / 359. * rail.least(15.)).abs() < 1e-12);
        // Only the third car, with 42 tonnes on its powered axles, is wet.
        for (i, car) in rail.cars.iter_mut().enumerate() {
            car.wet = if i == 2 { 1. } else { 0. };
        }
        let order = 5. / 6.;
        let limit = planned(15.) * G * 0.645;
        let expected = order * 164. / 206. + limit * 42. / 359.;
        let actual = rail.transmit(|_| 0., 15., order, 1., false, DT)[0];
        assert!((actual - expected).abs() < 1e-12);
        assert!(rail.cars[2].creep > 0. && rail.cars[1].creep == 0.);

        rail.rest();
        let mut full = tare;
        for (i, tonnes) in full.iter_mut().enumerate() {
            *tonnes += 0.065 * if i == 0 || i == 9 { 148. } else { 160. };
        }
        rail.set_load(&full);
        assert!((rail.share - 258. / 461.44).abs() < 1e-12);
        assert!((rail.transmit(|_| 0., 15., -0.5, 1., false, DT)[0] + 0.5).abs() < 1e-12);
        assert_eq!(rail.slipping(), [0., 0.]);
    }

    #[test]
    fn a_missing_or_bad_load_cannot_partially_replace_the_last_good_one() {
        let mut rail = flat(Weather::Snow, 25., 2.);
        rail.set_load(&[35.; 10]);
        rail.set_load(&[]);
        rail.set_load(&[42.; 6]);
        for bad in [0., -1., f64::INFINITY, f64::NAN, f64::MAX] {
            let mut wrong = [42.; 10];
            wrong[0] = bad;
            wrong[9] = bad;
            rail.set_load(&wrong);
            assert!(rail.cars.iter().all(|w| w.tonnes == 35.));
            assert_eq!((rail.total, rail.share), (350., 0.5));
        }
        for car in &mut rail.cars {
            car.motor = true;
        }
        rail.set_load(&[24.; 10]);
        assert_eq!(rail.share, 1.);
        assert!((rail.transmit(|_| 0., 5., -0.3, 1., false, DT)[0] + 0.3).abs() < 1e-12);
    }
}
