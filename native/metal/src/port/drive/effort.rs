//! From the handle to the wheels. A command does nothing at first: contactors,
//! relays and air take their time (공주시간), and then the force changes no
//! faster than the jerk limit allows. docs/driving-response.md
use crate::seoul::dynamics::{rolling, slew, traction};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Seconds without any effect after a command, and how fast the force then
/// changes in m/s² per second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lag {
    pub dead: f64,
    pub jerk: f64,
}
const fn lag(dead: f64, jerk: f64) -> Lag {
    Lag { dead, jerk }
}
/// How the equipment of a kind of train answers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Response {
    /// Power on, and off.
    pub power: Lag,
    pub cut: Lag,
    /// Service brake on, and off.
    pub brake: Lag,
    pub release: Lag,
    pub emergency: Lag,
    /// Extra dead time where power gives way to the brake or the brake to power.
    pub turn: f64,
}
/// Inverter trains with electric brake and electric command of the air brake.
/// Nothing in ordinary service changes faster than the jerk limit of the
/// Seoul trains, 0.8 m/s³. The dead times are estimates.
pub const INVERTER: Response = Response {
    power: lag(0.4, 0.8),
    cut: lag(0.2, 0.8),
    brake: lag(0.5, 0.8),
    release: lag(0.6, 0.8),
    emergency: lag(0.3, 2.0),
    turn: 0.3,
};
/// Short trains of light lines, with short air pipes.
pub const LIGHT: Response = Response { power: lag(0.3, 0.8), brake: lag(0.4, 0.8), turn: 0.2, ..INVERTER };
/// VAL 208 on rubber tyres.
pub const VAL: Response =
    Response { power: lag(0.3, 0.65), cut: lag(0.2, 0.65), brake: lag(0.4, 0.65), release: lag(0.6, 0.65), ..LIGHT };
/// The maglev brakes with its linear motors and with hydraulic shoes.
pub const MAGLEV: Response = LIGHT;

fn inverter() -> Response {
    INVERTER
}
/// By the line, as `Line::code`.
pub fn response(code: &str) -> Response {
    match code.get(..2) {
        Some("Kp") => MAGLEV,
        Some("Kj") => VAL,
        Some("Kb" | "Kk" | "Kl" | "Kn") => LIGHT,
        _ => INVERTER,
    }
}

/// Above nought a share of the tractive effort, below it m/s² of braking.
type Order = f64;
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Effort {
    #[serde(skip, default = "inverter")]
    pub kind: Response,
    /// m/s², without the resistance of the train and the gradient.
    force: f64,
    felt: Order,
    rapid: bool,
    asked: Order,
    rush: bool,
    clock: f64,
    /// When each order takes effect.
    next: VecDeque<(f64, Order, bool)>,
}
/// What the train will do before an order given now takes effect.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ahead {
    pub speed: f64,
    pub way: f64,
    pub force: f64,
}

impl Effort {
    pub fn new(kind: Response, force: f64) -> Self {
        let mut new = Self { kind, force: 0., felt: 0., rapid: false, asked: 0., rush: false, clock: 0., next: VecDeque::new() };
        new.set(force, f64::INFINITY);
        new
    }
    /// Of a saved trip, for the equipment is not saved.
    pub(crate) fn of(self, kind: Response) -> Self {
        Self { kind, ..self }
    }
    /// m/s² at the wheels, above nought with power.
    pub fn force(&self) -> f64 {
        self.force
    }
    /// What was asked for last.
    pub fn asked(&self, power: f64) -> f64 {
        if self.asked > 0. { self.asked * power } else { self.asked }
    }
    /// The emergency brake has taken hold.
    pub fn rapid(&self) -> bool {
        self.rapid
    }
    fn order(force: f64, power: f64) -> Order {
        if force > 0. { force / power } else { force }
    }
    /// At once, for what is not done by the equipment of the train.
    pub fn set(&mut self, force: f64, power: f64) {
        self.next.clear();
        self.force = force;
        (self.felt, self.asked) = (Self::order(force, power), Self::order(force, power));
        (self.rapid, self.rush) = (false, false);
    }
    /// The supply is gone.
    pub fn lose_power(&mut self) {
        self.next.retain(|n| n.1 <= 0.);
        (self.force, self.felt, self.asked) = (self.force.min(0.), self.felt.min(0.), self.asked.min(0.));
    }
    fn dead(&self, to: Order, rush: bool) -> f64 {
        let (k, from) = (&self.kind, self.asked);
        if rush {
            return k.emergency.dead;
        }
        match (from > 0., to > 0.) {
            (true, true) => if to < from { k.cut.dead } else { k.power.dead },
            (true, false) if to < 0. => k.brake.dead + k.turn,
            (true, false) => k.cut.dead,
            (false, true) if from < 0. => k.release.dead.max(k.power.dead) + k.turn,
            (false, true) => k.power.dead,
            (false, false) => if to < from { k.brake.dead } else { k.release.dead },
        }
    }
    /// `force` in m/s² is asked for from now on. `power` is the full tractive
    /// effort at this speed.
    pub fn ask(&mut self, force: f64, power: f64, rush: bool) {
        let to = Self::order(force, power);
        if (to - self.asked).abs() < 1e-9 && rush == self.rush {
            return;
        }
        let mut due = self.clock + self.dead(to, rush);
        if !rush {
            // What changes the order on its way to the brake or to power does
            // not get there before it.
            let turned = |n: &&(f64, Order, bool)| n.1 * to > 0. && self.felt * to <= 0.;
            if let Some(first) = self.next.iter().find(turned) {
                due = due.max(first.0);
            }
        }
        while self.next.back().is_some_and(|n| n.0 > due) {
            self.next.pop_back();
        }
        self.next.push_back((due, to, rush));
        (self.asked, self.rush) = (to, rush);
    }
    fn jerk(&self, force: f64, goal: f64, rapid: bool) -> f64 {
        let k = &self.kind;
        match (goal > force, force > 0.) {
            _ if rapid => k.emergency.jerk,
            (true, false) if force < 0. => k.release.jerk,
            (true, _) => k.power.jerk,
            (false, true) => k.cut.jerk,
            (false, false) => k.brake.jerk,
        }
    }
    fn moved(&self, force: f64, felt: Order, rapid: bool, power: f64, dt: f64) -> f64 {
        let goal = if felt > 0. { felt * power } else { felt };
        // Not across nought in one step: the two sides have their own pace.
        let goal = if force * goal < 0. { 0. } else { goal };
        slew(force, goal, dt, self.jerk(force, goal, rapid))
    }
    /// The force after `dt` seconds more.
    pub fn step(&mut self, power: f64, dt: f64) -> f64 {
        self.clock += dt;
        while let Some(&(_, felt, rapid)) = self.next.front().filter(|n| n.0 <= self.clock) {
            (self.felt, self.rapid) = (felt, rapid);
            self.next.pop_front();
        }
        self.force = self.moved(self.force, self.felt, self.rapid, power, dt);
        self.force
    }
    /// Where the train will be, seen from now, once a brake order given now
    /// begins to work. `rating` as in `traction`, `grade` in the way it goes.
    pub fn ahead(&self, speed: f64, grade: f64, rating: f64) -> Ahead {
        const STEP: f64 = 0.05;
        let mut now = Ahead { speed, way: 0., force: self.force };
        let (mut felt, mut rapid) = (self.felt, self.rapid);
        let mut next = self.next.iter().peekable();
        let steps = (self.lead() / STEP).ceil() as usize;
        for i in 1..=steps {
            while let Some((_, to, rush)) = next.next_if(|n| n.0 <= self.clock + i as f64 * STEP) {
                (felt, rapid) = (*to, *rush);
            }
            now.force = self.moved(now.force, felt, rapid, traction(now.speed, rating), STEP);
            let v = (now.speed + (now.force + rolling(now.speed, grade)) * STEP).max(0.);
            now.way += (now.speed + v) * 0.5 * STEP;
            now.speed = v;
        }
        now
    }
    /// Seconds until a brake order given now begins to work.
    pub fn lead(&self) -> f64 {
        self.dead(-1., false)
    }
    /// Seconds in which the force goes from here to there.
    pub fn build(&self, from: f64, to: f64) -> f64 {
        let k = &self.kind;
        if to < from {
            (from.max(0.) - to.max(0.)) / k.cut.jerk + (from.min(0.) - to.min(0.)) / k.brake.jerk
        } else {
            (to.min(0.) - from.min(0.)) / k.release.jerk + (to.max(0.) - from.max(0.)) / k.power.jerk
        }
    }
    /// The speed at which the train goes on once it neither gains nor loses,
    /// from a moment told by `ahead`.
    pub fn settles(&self, at: &Ahead, grade: f64) -> f64 {
        let gain = at.force + rolling(at.speed, grade);
        let time = self.build(at.force, at.force - gain);
        at.speed + gain * time / 2.
    }
}
impl Response {
    /// Seconds by which the brake is late as a whole: the dead time and half
    /// of the time in which it reaches `rate`.
    pub fn late(&self, rate: f64) -> f64 {
        self.brake.dead + rate / self.brake.jerk / 2.
    }
    pub fn late_emergency(&self) -> f64 {
        self.emergency.dead + 1.31 / self.emergency.jerk / 2.
    }
}
/// The speed from which a train stops within `way` metres at `rate` m/s²
/// when the brake is `late` seconds late.
pub fn stops_within(way: f64, rate: f64, late: f64) -> f64 {
    let t = rate * late;
    (t * t + 2. * rate * way.max(0.)).sqrt() - t
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::dynamics::resistance;

    const DT: f64 = 1. / 60.;
    /// Seconds until the force changes and until it has reached `goal`.
    fn answer(e: &mut Effort, force: f64, rush: bool) -> [f64; 2] {
        let from = e.force();
        let (mut first, mut time) = (None, 0.);
        while (e.force() - force).abs() > 1e-6 {
            e.ask(force, 1., rush);
            e.step(1., DT);
            time += DT;
            if (e.force() - from).abs() > 1e-4 {
                first.get_or_insert(time);
            }
            assert!(time < 20.);
        }
        [first.unwrap(), time]
    }
    #[test]
    fn nothing_happens_at_first_and_then_the_force_builds_up() {
        for kind in [INVERTER, LIGHT, VAL] {
            let mut e = Effort::new(kind, 0.);
            for (force, rush, dead, jerk) in [
                (0.8, false, kind.power.dead, kind.power.jerk),
                (0., false, kind.cut.dead, kind.cut.jerk),
                (-0.9, false, kind.brake.dead, kind.brake.jerk),
                (0., false, kind.release.dead, kind.release.jerk),
                (-1.31, true, kind.emergency.dead, kind.emergency.jerk),
            ] {
                let change = (force - e.force()).abs();
                let [first, all] = answer(&mut e, force, rush);
                assert!((first - dead).abs() < 0.04, "{force}: {first:.2} s for {dead}");
                assert!((all - dead - change / jerk).abs() < 0.06, "{force}: {all:.2} s");
            }
        }
    }
    #[test]
    fn from_power_to_the_brake_takes_longer() {
        let mut e = Effort::new(INVERTER, 0.);
        answer(&mut e, 0.8, false);
        let [first, _] = answer(&mut e, -0.8, false);
        assert!((first - INVERTER.brake.dead - INVERTER.turn).abs() < 0.04, "{first}");
    }
    #[test]
    fn more_brake_does_not_overtake_the_first_order() {
        let mut e = Effort::new(INVERTER, 0.);
        answer(&mut e, 0.8, false);
        for i in 0..200 {
            e.ask(-0.01 * f64::from(i + 1).min(60.), 1., false);
            let f = e.step(1., DT);
            assert!(f == 0.8 || f64::from(i + 2) * DT >= INVERTER.brake.dead + INVERTER.turn, "{i} {f}");
        }
        assert!((e.force() + 0.6).abs() < 1e-9);
    }
    #[test]
    fn an_order_taken_back_in_time_is_hardly_felt() {
        let mut e = Effort::new(INVERTER, 0.);
        e.ask(-0.9, 1., false);
        e.step(1., 0.05);
        e.ask(0., 1., false);
        // The brake lets go a little more slowly than it takes hold.
        for _ in 0..120 {
            assert!(e.step(1., DT) > -0.2);
        }
        assert_eq!(e.force(), 0.);
    }
    #[test]
    fn what_is_told_ahead_comes_true() {
        let mut e = Effort::new(INVERTER, 0.);
        let (mut v, mut d) = (15., 0.);
        for i in 0..600 {
            e.ask([0.5, -0.6, 0., -0.3, 0.7][i / 120], 1., false);
            if i % 50 == 7 {
                let told = e.ahead(v, 0.004, 3.);
                let (mut f, mut u, mut x) = (e.clone(), v, 0.);
                for _ in 0..(e.lead() / DT).round() as usize {
                    let a = f.step(traction(u, 3.), DT) + rolling(u, 0.004);
                    x += u * DT;
                    u += a * DT;
                }
                assert!((told.speed - u).abs() < 0.06 && (told.way - x).abs() < 0.12, "{i}: {told:?} {u} {x}");
            }
            v += (e.step(traction(v, 3.), DT) + rolling(v, 0.004)) * DT;
            d += v * DT;
        }
        assert!(d > 0. && resistance(v) > 0.);
    }
    #[test]
    fn a_late_brake_needs_a_lower_speed() {
        assert!((stops_within(100., 0.7, 0.) - 140f64.sqrt()).abs() < 1e-9);
        let v = stops_within(100., 0.7, 1.);
        assert!((v + v * v / 1.4 - 100.).abs() < 1e-9);
        assert_eq!(stops_within(0., 0.7, 1.), 0.);
    }
}
