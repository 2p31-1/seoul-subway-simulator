//! Wheels spinning and sliding on wet rail, the valves which let go of them,
//! and the flats which sliding leaves. No recording was at hand: what sounds
//! when follows the physics of the ride, the levels are estimates. See
//! docs/seoul-audio.md.
use super::{TAU, random, sin, smooth, unit};
use seoul_port::around::Grip;

/// Rims rubbing on the rail, the growl under it, air let out of a brake
/// cylinder, and a flat striking the rail.
const RUB: f64 = 0.16;
const GROWL: f64 = 0.35;
const VENT: f64 = 0.2;
const FLAT: f64 = 0.36;
/// Metres of dragging which make most of a flat.
const WORN: f64 = 60.;
/// Slower rims than this do not count as slipping, in m/s.
const HOLDS: f64 = 0.15;

/// Noise between two frequencies, for one ear.
#[derive(Clone, Copy)]
struct Band {
    k: [f64; 2],
    y: [f64; 2],
}
impl Band {
    fn new(rate: f64, low: f64, high: f64) -> Self {
        Self { k: [low, high].map(|hz| 1. - (-TAU * hz / rate).exp()), y: [0.; 2] }
    }
    fn pass(&mut self, x: f64) -> f64 {
        self.y[0] += self.k[0] * (x - self.y[0]);
        self.y[1] += self.k[1] * (x - self.y[0] - self.y[1]);
        self.y[1]
    }
}

pub(super) struct Slip {
    rate: f64,
    seed: i32,
    goal: Grip,
    motor: f64,
    wheels: f64,
    /// How much of its torque the control has taken from slipping motors.
    released: f64,
    growing: bool,
    vent: f64,
    /// Seconds since the last valve opened.
    since: f64,
    /// Turns of two worn wheels, and seconds since each struck.
    turns: [f64; 2],
    struck: [f64; 2],
    rub: [Band; 2],
    growl: Band,
    hiss: [Band; 2],
    click: Band,
    beat: f64,
}

impl Slip {
    pub fn new(rate: f64) -> Self {
        let band = |low, high| Band::new(rate, low, high);
        Self {
            rate,
            seed: 66_403,
            goal: Grip::default(),
            motor: 0.,
            wheels: 0.,
            released: 0.,
            growing: false,
            vent: 0.,
            since: f64::INFINITY,
            turns: [0., 0.37],
            struck: [f64::INFINITY; 2],
            rub: [band(900., 5200.); 2],
            growl: band(70., 320.),
            hiss: [band(1900., 9000.); 2],
            click: band(350., 1500.),
            beat: 0.,
        }
    }

    /// Comes with every frame.
    pub fn set(&mut self, goal: Grip) {
        let (was, now) = (self.goal.wheels, goal.wheels);
        // Sliding wheels let go of their brake once they turn too slowly, and
        // take hold again when they have caught up.
        if now < -HOLDS && now < was - 0.02 {
            self.growing = true;
        } else if self.growing && now > was + 0.02 && self.since > 0.16 {
            self.growing = false;
            self.open(1.);
        } else if was < -HOLDS && now >= -HOLDS && self.since > 0.3 {
            self.growing = false;
            self.open(0.45);
        }
        self.goal = goal;
    }
    fn open(&mut self, level: f64) {
        self.vent = level;
        self.since = 0.;
    }
    /// The next block: how much faster the motors turn than the train runs,
    /// in m/s, and the share of the torque they keep.
    pub fn advance(&mut self, dt: f64) -> [f64; 2] {
        let falling = self.goal.motor.abs() < self.motor.abs() - 0.01 && self.motor.abs() > HOLDS;
        let glide = |s: f64| 1. - (-dt / s).exp();
        self.released = smooth(self.released, f64::from(falling), glide(0.08));
        self.motor = settle(smooth(self.motor, self.goal.motor, glide(0.05)));
        self.wheels = settle(smooth(self.wheels, self.goal.wheels, glide(0.05)));
        [self.motor, 1. - 0.7 * self.released]
    }

    /// `diameter` of the wheels in metres.
    pub fn render(&mut self, [left, right]: [&mut [f32]; 2], speed: f64, diameter: f64, [outside, cab]: [f64; 2]) {
        let inv = 1. / self.rate;
        let slip = self.wheels.abs();
        let worn = 1. - (-self.goal.flat / WORN).exp();
        let vented = self.vent > 1e-4;
        let falling = self.struck.iter().any(|t| *t < 0.3);
        if slip < HOLDS && worn < 0.01 && !vented && !falling {
            self.since += left.len() as f64 * inv;
            return;
        }
        // The floor keeps out more of the hiss than of the blows.
        let near = 0.45 + 0.55 * outside - 0.12 * cab;
        let rubbing = unit((slip - HOLDS) / 0.5) * (slip / 4.).sqrt().min(1.6) * near;
        // A rim that turns drums unevenly, a locked one only scrapes.
        let turning = (speed + self.wheels).max(0.) / (std::f64::consts::PI * diameter);
        // After TM859 of the ISVR: 20 dB louder at ten times the speed.
        let blow = FLAT * worn * (speed / 14.).min(2.) * (0.8 + 0.3 * outside);
        for (left, right) in left.iter_mut().zip(right) {
            let noise = [random(&mut self.seed), random(&mut self.seed)];
            self.beat = (self.beat + turning * inv).fract();
            let uneven = 1. + 0.35 * sin(self.beat) + 0.2 * sin(3. * self.beat);
            let growl = GROWL * self.growl.pass(noise[0]);
            self.since += inv;
            self.vent *= 1. - 9. * inv;
            let edge = unit(self.since / 0.006);
            let mut blows = 0.;
            for (i, (turn, age)) in self.turns.iter_mut().zip(&mut self.struck).enumerate() {
                *turn += turning * inv * if i == 0 { 1. } else { 1.004 };
                if *turn >= 1. {
                    *turn -= 1.;
                    *age = 0.;
                }
                if *age < 0.3 {
                    let t = *age;
                    *age += inv;
                    let body = 0.62 * sin(78. * t) * (-26. * t).exp() + 0.34 * sin(171. * t) * (-44. * t).exp() + 0.3 * sin(395. * t) * (-60. * t).exp();
                    let click = 6. * self.click.pass(noise[1]) * (-95. * t).exp();
                    blows += if i == 0 { 1. } else { 0.55 } * unit(t / 0.0015) * (body + click);
                }
            }
            let vent = VENT * near * self.vent * edge;
            let of = |k: usize, band: &mut Band, hiss: &mut Band| {
                rubbing * uneven * (RUB * band.pass(noise[k]) + growl) + vent * hiss.pass(noise[k]) + blow * blows
            };
            let [a, b] = &mut self.rub;
            let [c, d] = &mut self.hiss;
            *left = (f64::from(*left) + of(0, a, c)) as f32;
            *right = (f64::from(*right) + of(1, b, d)) as f32;
        }
    }
}
/// Wheels that roll do so exactly.
fn settle(x: f64) -> f64 {
    if x.abs() < 1e-4 { 0. } else { x }
}
