//! What is heard besides the train: rain, wind, the town, and a station with
//! one's own steps in it. The web game has none of it. Everything but the
//! people of the station is synthesised; the levels are estimates, see
//! docs/seoul-audio.md.
use super::bank::{Bank, Mix, Sample};
use super::gate::Gates;
use super::passer::Neighbour;
use super::screen::Screen;
use super::space::{Room, Space};
use super::{BLOCK, TAU, ramp, random, sin, smooth, unit};
pub(crate) use seoul_port::around::Around;

/// Rain on a roof, on the window, in the open, the town and the wind.
const ROOF: f64 = 0.05;
const DROP: f64 = 0.055;
const OPEN: f64 = 0.05;
const TOWN: f64 = 0.05;
const WIND: f64 = 0.16;
const HALL: f64 = 0.16;
const STEP: f64 = 0.16;

/// One pole.
#[derive(Clone, Copy, Default)]
struct Pole {
    k: f64,
    y: f64,
}
impl Pole {
    fn new(rate: f64, hz: f64) -> Self {
        Self { k: 1. - (-TAU * hz / rate).exp(), y: 0. }
    }
    fn low(&mut self, x: f64) -> f64 {
        self.y += self.k * (x - self.y);
        self.y
    }
    fn high(&mut self, x: f64) -> f64 {
        x - self.low(x)
    }
}

/// A single drop: a short ring of whatever it strikes.
#[derive(Clone, Copy, Default)]
struct Drop {
    level: f64,
    phase: f64,
    step: f64,
    pan: f64,
}

/// The filters of one ear.
struct Ear {
    /// The roof sheet passes what is between these two.
    sheet: [Pole; 2],
    open: [Pole; 2],
    town: [Pole; 2],
    wind: [Pole; 2],
    scuff: [Pole; 2],
}

pub(super) struct Surroundings {
    rate: f64,
    seed: i32,
    goal: Around,
    /// The goal, smoothed.
    now: [f64; 9],
    ears: [Ear; 2],
    drops: [Drop; 12],
    /// Slow changes of the wind and of the traffic, from -1 to 1.
    swell: [Pole; 2],
    people: Option<Sample>,
    /// Fraction of a stride, side of the foot, and seconds since it fell.
    stride: f64,
    foot: f64,
    since: f64,
    weight: f64,
    space: Space,
    time: f64,
    /// As in `Around::passers`.
    passers: [Neighbour; 3],
    /// Before the player's own train.
    screen: Screen,
    gates: Gates,
}

impl Surroundings {
    /// `code`, `key` and `contact` as in `Mixer::new`.
    pub fn new(rate: f64, code: &str, key: &str, contact: f64) -> Self {
        let band = |low, high| [Pole::new(rate, low), Pole::new(rate, high)];
        let ear = || Ear {
            sheet: band(260., 1500.),
            open: band(900., 7500.),
            town: band(45., 260.),
            wind: band(60., 420.),
            scuff: band(700., 4200.),
        };
        Self {
            rate,
            seed: 51_787,
            goal: Around::default(),
            now: [0.; 9],
            ears: [ear(), ear()],
            drops: [Drop::default(); 12],
            // These see one value for each block.
            swell: [0.35, 0.12].map(|hz| Pole::new(rate / BLOCK as f64, hz)),
            people: None,
            stride: 0.,
            foot: 1.,
            since: f64::INFINITY,
            weight: 0.,
            space: Space::new(rate),
            time: 0.,
            passers: [7919, 15_013, 40_127].map(|seed| Neighbour::new(rate, code, key, contact, seed)),
            screen: Screen::new(rate),
            gates: Gates::new(rate),
        }
    }

    pub fn set(&mut self, goal: Around) {
        self.gates.set(goal.gate, self.goal.gate);
        self.goal = goal;
    }

    /// The sound of the player's train, as it comes through screen doors.
    pub fn behind(&mut self, sound: [&mut [f32]; 2]) {
        self.screen.pass(sound, self.goal.wall);
    }

    /// How much the track rings under the train.
    pub fn bridge(&self) -> f64 {
        self.now[8]
    }

    /// `cab`: how much the listener sits behind the windscreen. `pace`: how
    /// fast the simulation runs.
    pub fn render(&mut self, [left, right]: [&mut [f32]; 2], bank: &Bank, silent: bool, [speed, cab, pace]: [f64; 3]) {
        let n = left.len();
        let dt = n as f64 / self.rate;
        let g = self.goal;
        let away = f64::from(g.away);
        let volume = if silent { 0. } else { 1.12 * unit(g.volume) };
        // Walls come between a listener and the rain within a step or two.
        let glide = 1. - (-dt * 5.).exp();
        let goals = [volume, away, g.rain, g.roof, g.sky, g.hall, g.walls, g.wind, g.bridge];
        for (i, (now, goal)) in self.now.iter_mut().zip(goals).enumerate() {
            *now = smooth(*now, goal, if i == 0 { 1. - (-dt * 60.).exp() } else { glide });
        }
        let [volume, away, rain, roof, sky, hall, walls, wind, _] = self.now;
        let walking = g.pace > 0.3;
        let heard = rain + sky + hall + wind > 1e-4 || walking || self.since < 0.5 || self.gates.heard();
        let trains = self.passers.iter().zip(&g.passers).any(|(p, goal)| p.heard(goal.as_ref()));
        if volume < 1e-5 && !silent {
            self.gates.skip(dt * pace);
        }
        if volume < 1e-5 || !(heard || trains) {
            return;
        }
        self.time += dt;
        let (mut l, mut r) = ([0_f32; BLOCK], [0_f32; BLOCK]);
        let (l, r) = (&mut l[..n], &mut r[..n]);

        // Inside, or below a canopy, the sheet above drums. A saloon has
        // insulation under it and lets little through.
        let inside = 1. - away;
        let sheet = rain * ROOF * (inside + 0.9 * away * roof);
        let open = rain * OPEN * away * (1. - 0.62 * roof);
        // The train runs into the rain: more of it strikes the front.
        let pane = rain * inside * (0.35 + 0.65 * cab) * (1. - 0.8 * roof);
        // Harder rain has more drops: its power goes with their number.
        let falling = rain * (34. * pane * (1. + cab * speed / 9.) + 26. * rain * away);
        let chance = falling / self.rate;
        let gust = self.swell[0].low(random(&mut self.seed)) * 4.;
        let traffic = self.swell[1].low(random(&mut self.seed)) * 7.;
        // The more of it lies there, the more it swallows.
        let hush = 0.45_f64.powf(g.snow);
        // Between the walls of a street, not up in the air.
        let town = TOWN * sky * hush * (1. - 0.7 * unit(wind / 25.)) * (1. + 0.45 * traffic.clamp(-1., 1.));
        let blow = WIND * unit(wind / 32.).powf(1.4) * (1. + 0.5 * gust.clamp(-1., 1.));

        let step = if walking { cadence(g.pace) / self.rate } else { 0. };
        // Who runs comes down on the whole foot.
        let roll = 0.055 - 0.03 * unit((g.pace - 1.5) / 3.5);
        // Stone and tiles knock. Asphalt, earth and snow do not.
        let hard = hall.max(walls);
        let crunch = unit(g.snow) * away * (1. - hard);
        let splash = away * unit(rain) * (1. - hard);
        for i in 0..n {
            let noise = [random(&mut self.seed), random(&mut self.seed)];
            if random(&mut self.seed).abs() < chance {
                let slot = (0..self.drops.len())
                    .min_by(|a, b| self.drops[*a].level.total_cmp(&self.drops[*b].level))
                    .unwrap_or(0);
                let pitch = 0.5 + 0.5 * random(&mut self.seed);
                self.drops[slot] = Drop {
                    level: DROP * (0.25 + 0.75 * random(&mut self.seed).powi(2)) * if g.away { 0.3 } else { 1.1 },
                    phase: 0.,
                    step: (650. + 2300. * pitch * pitch) / self.rate,
                    pan: 0.7 * random(&mut self.seed),
                };
            }
            let mut dropped = [0.; 2];
            for drop in &mut self.drops {
                if drop.level > 1e-5 {
                    let x = drop.level * sin(drop.phase);
                    drop.phase += drop.step;
                    drop.level *= 1. - 210. / self.rate;
                    dropped[0] += x * (1. - drop.pan);
                    dropped[1] += x * (1. + drop.pan);
                }
            }
            self.stride += step;
            if self.stride >= 1. {
                self.stride -= 1.;
                self.foot = -self.foot;
                self.since = 0.;
                self.weight = (0.72 + 0.09 * g.pace) * (1. + 0.16 * random(&mut self.seed));
            }
            // The heel, then the sole a little later.
            let t = self.since;
            let (mut heel, mut sole) = (0., 0.);
            if t < 0.5 {
                self.since += 1. / self.rate;
                let edge = ramp(0., 0.002, t);
                heel = edge
                    * ((0.55 + 0.2 * hard) * sin(92. * t) * (-48. * t).exp()
                        + 0.34 * hard * sin(1130. * t) * (-190. * t).exp());
                let late = t - roll;
                let scrape = |t: f64, fade: f64| if t > 0. { ramp(0., 0.006, t) * (-fade * t).exp() } else { 0. };
                sole = 0.5 * edge * (-150. * t).exp()
                    + (0.34 + 0.3 * splash) * scrape(late, 38.)
                    + 1.1 * crunch * scrape(t, 17.);
            }
            for (k, out) in [&mut *l, &mut *r].into_iter().enumerate() {
                let ear = &mut self.ears[k];
                let pass = |p: &mut [Pole; 2], x: f64| {
                    let x = p[0].high(x);
                    p[1].low(x)
                };
                let side = 1. + 0.16 * self.foot * if k == 0 { -1. } else { 1. };
                let x = noise[k];
                let sum = sheet * pass(&mut ear.sheet, x)
                    + open * pass(&mut ear.open, x)
                    + town * pass(&mut ear.town, x) * 3.
                    + blow * pass(&mut ear.wind, x) * 2.
                    + dropped[k]
                    + STEP * self.weight * side * (heel + sole * pass(&mut ear.scuff, x));
                out[i] = sum as f32;
            }
        }
        // The same recording as on the platform beside the train, elsewhere
        // in it and lower, as it comes through passages.
        let people = self.people.get_or_insert_with(|| Sample::looping(bank.region("platform")));
        let ratio = bank.hz / self.rate;
        people.mix(bank, [&mut *l, &mut *r], self.time, ratio, Mix(HALL * hall, 0.94, 0.));
        for (passer, goal) in self.passers.iter_mut().zip(&g.passers) {
            if passer.heard(goal.as_ref()) {
                passer.render([&mut *l, &mut *r], bank, goal.as_ref(), away);
            }
        }
        self.gates.render([&mut *l, &mut *r], pace);
        let room = Room { tunnel: 0.75 * walls, narrow: 0., platform: hall, outside: 1. };
        self.space.echo([&mut *l, &mut *r], &room);
        self.space.finish([&mut *l, &mut *r], [1., 0.], volume);
        for (out, x) in left.iter_mut().zip(l).chain(right.iter_mut().zip(r)) {
            *out += *x;
        }
    }
}

/// Steps in a second at so many metres in one. Beyond a brisk walk people
/// take longer steps rather than many more: about three when running.
fn cadence(pace: f64) -> f64 {
    let walk = pace.min(1.5);
    walk / (0.5 + 0.17 * walk) + 0.24 * (pace - walk)
}
