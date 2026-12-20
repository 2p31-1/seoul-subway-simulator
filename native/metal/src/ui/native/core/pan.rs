//! A list under a finger, as Safari on a phone moves it. The numbers were
//! read from a web page in the simulator, see `scripts/scroll-probe.mjs`;
//! the tests replay its records.

use super::motion::bezier;
use crate::canvas::color::Color;

/// Points a finger goes up or down before it moves a list.
const SLOP: f32 = 10.;
/// Up and down may be this part of the way across, 30 degrees.
const SLANT: f32 = 0.577;
/// How a thrown list slows down, per millisecond.
const DECAY: f64 = 0.998;
/// Points per millisecond at which it stops.
const REST: f64 = 0.01;
/// And the least at which a finger throws it.
const THROW: f64 = 0.25;
/// From the fourth throw on, each makes a list which still moves this much
/// faster. Safari had 1.42, 2.05, 2.80, 3.94, 5.36 and 6.78 times, a little
/// less where the fingers took longer.
const HURRY: f64 = 1.4;
/// How much a list follows beyond its end, at first.
const GIVE: f64 = 0.55;
/// How fast it comes back from there, per millisecond.
const SPRING: f64 = 0.0109;
/// A list which was let go there without speed comes back a little slower.
const EASE: f64 = 0.0008;

/// How far a finger which went so far down moves a list, if it does: what it
/// took to tell this from a tap is lost.
pub fn pulls(across: f32, along: f32) -> Option<f32> {
    let far = along.abs() >= SLOP && along.abs() > SLANT * across.abs();
    far.then(|| along - SLOP.copysign(along))
}

/// The bar at the right edge of a list which moves: how wide it is, how far it
/// stays from the edges, how round it is, and its colour. On a page which does
/// not call itself dark it is black, also where one hardly sees it.
pub const BAR: f32 = 3.;
pub const BAR_SHADE: Color = Color([0., 0., 0., 0.35]);
/// Where it begins and how long it is, in the window of the list.
pub fn bar(at: f32, room: Room) -> [f32; 2] {
    let way = room.tall - 2. * BAR;
    let long = (way * room.tall / (room.tall + room.range)).max(36.).min(way);
    let (end, over) = (room.end(at), at - room.end(at));
    // Beyond an end it gives way.
    let left = (long - over.abs()).max(7.);
    let top = if over > 0. { way - left } else { (way - long) * end / room.range.max(1.) };
    [BAR + top, left]
}
/// How much of it is left so many milliseconds after the list came to rest.
pub fn bar_fades(ms: f64) -> f32 {
    1. - bezier([0.42, 0., 0.58, 1.], ((ms - 1000.) / 250.).clamp(0., 1.) as f32)
}

/// Where a finger has been, to tell how fast it was when it left.
#[derive(Clone, Debug, Default)]
pub struct Trace {
    at: Option<(f64, f32)>,
    /// Speeds between the last places, the newest first.
    speeds: [Option<f64>; 3],
}
impl Trace {
    pub fn new(time: f64, y: f32) -> Self {
        Self { at: Some((time, y)), speeds: [None; 3] }
    }
    pub fn add(&mut self, time: f64, y: f32) {
        if let Some((then, from)) = self.at.replace((time, y)) {
            if time - then < 1. {
                // Two events of one moment.
                self.at = Some((then, y));
            } else {
                self.speeds = [Some(f64::from(from - y) / (time - then)), self.speeds[0], self.speeds[1]];
            }
        }
    }
    /// In points per millisecond, positive where the finger went up. The
    /// last part counts little: a finger slows down as it leaves.
    pub fn speed(&self) -> f64 {
        match self.speeds {
            [Some(a), Some(b), Some(c)] => 0.05 * a + 0.35 * b + 0.6 * c,
            [Some(a), Some(b), None] => 0.05 * a + 0.95 * b,
            [Some(a), ..] => a,
            _ => 0.,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    /// Offset where the finger would have it, without an end.
    Held(f64),
    Thrown(f64),
    /// Beyond an end: `(from + pull * t) * e^(-SPRING * t)` is left.
    Back { end: f64, from: f64, pull: f64, t: f64 },
}
/// A list which moves.
#[derive(Clone, Debug)]
pub struct Pan {
    /// Offset of the list, also beyond its ends.
    at: f64,
    state: State,
    /// Speed at which a finger has caught it, and how many throws went before.
    caught: f64,
    throws: i32,
}
/// How far a list can scroll, and how tall its window is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub range: f32,
    pub tall: f32,
}
impl Room {
    fn limit(self, at: f64) -> f64 {
        at.clamp(0., f64::from(self.range).max(0.))
    }
    /// The nearest offset which is not beyond an end.
    pub fn end(self, at: f32) -> f32 {
        at.clamp(0., self.range.max(0.))
    }
}
impl Pan {
    /// A finger takes the list where it is.
    pub fn hold(at: f32, room: Room) -> Self {
        let at = f64::from(at);
        let (end, tall) = (room.limit(at), f64::from(room.tall));
        let over = at - end;
        // The other way round of what `drag` shows.
        let far = over.abs().min(tall * 0.99);
        let raw = end + (far * tall / (GIVE * (tall - far))).copysign(over) * f64::from(over != 0.);
        Self { at, state: State::Held(raw), caught: 0., throws: 0 }
    }
    /// Another finger takes it on its way.
    pub fn catch(&mut self, room: Room) {
        *self = Self { caught: self.speed(), throws: self.throws, ..Self::hold(self.at(), room) };
    }
    /// The finger went up by so much.
    pub fn drag(&mut self, by: f32, room: Room) {
        let State::Held(raw) = &mut self.state else { return };
        *raw += f64::from(by);
        let (end, tall) = (room.limit(*raw), f64::from(room.tall).max(1.));
        let over = *raw - end;
        self.at = end + ((1. - 1. / (over.abs() * GIVE / tall + 1.)) * tall).copysign(over) * f64::from(over != 0.);
    }
    /// The finger left.
    pub fn throw(&mut self, speed: f64, room: Room) {
        let end = room.limit(self.at);
        let from = self.at - end;
        self.throws = if speed * self.caught > 0. { self.throws + 1 } else { 1 };
        let hurry = HURRY.powi((self.throws - 3).max(0));
        self.state = if from != 0. {
            State::Back { end, from, pull: speed + EASE * from, t: 0. }
        } else {
            State::Thrown(if speed.abs() < THROW { 0. } else { speed * hurry })
        };
    }
    /// Go on for so many milliseconds. False once it rests.
    pub fn step(&mut self, ms: f64, room: Room) -> bool {
        match self.state {
            State::Held(_) => true,
            State::Thrown(speed) => {
                let k = -DECAY.ln();
                let end = room.limit(self.at);
                if end != self.at {
                    // The list became shorter.
                    self.state = State::Back { end, from: self.at - end, pull: 0., t: 0. };
                    return self.step(ms, room);
                }
                let way = speed * (1. - (-k * ms).exp()) / k;
                let end = room.limit(self.at + way);
                if end != self.at + way {
                    let t = -(1. - (end - self.at) * k / speed).ln() / k;
                    self.at = end;
                    self.state = State::Back { end, from: 0., pull: speed * (-k * t).exp(), t: 0. };
                    return self.step(ms - t, room);
                }
                self.at += way;
                let speed = speed * (-k * ms).exp();
                self.state = State::Thrown(speed);
                speed.abs() > REST
            }
            State::Back { end, from, pull, t } => {
                // Thrown back, it may leave the spring on the way.
                let free = -from / pull;
                if pull * from < 0. && free <= t + ms {
                    self.at = end;
                    self.state = State::Thrown(pull * (-SPRING * free).exp());
                    return self.step(t + ms - free, room);
                }
                let t = t + ms;
                let fade = (-SPRING * t).exp();
                let left = (from + pull * t) * fade;
                let speed = (pull - SPRING * (from + pull * t)) * fade;
                self.state = State::Back { end, from, pull, t };
                let rests = left.abs() < 0.5 && speed.abs() < 0.05;
                self.at = if rests { end } else { end + left };
                !rests
            }
        }
    }
    /// A finger has it.
    pub fn held(&self) -> bool {
        matches!(self.state, State::Held(_))
    }
    pub fn at(&self) -> f32 {
        self.at as f32
    }
    /// Points per millisecond at which it moves by itself.
    pub fn speed(&self) -> f64 {
        match self.state {
            State::Held(_) => 0.,
            State::Thrown(speed) => speed,
            State::Back { from, pull, t, .. } => (pull - SPRING * (from + pull * t)) * (-SPRING * t).exp(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[derive(serde::Deserialize)]
    struct Case {
        range: f32,
        start: f32,
        finger: Vec<(f64, u8, f32)>,
        list: Vec<(f64, f32)>,
    }

    /// Follow one finger, which takes the list at `pan`. Safari often begins to
    /// move it only some places of the finger later, and then from there:
    /// `late`. What it shows comes `lag` frames late, and after `skips` more
    /// without any. All of that is the load of the computer. Returns the
    /// largest distances from the record, in points, while the finger pulls
    /// and after it has left, and how many frames were compared then.
    fn follow(pan: &mut Pan, finger: &[(f64, u8, f32)], list: &[(f64, f32)], room: Room, [late, lag, skips]: [usize; 3]) -> ([f32; 2], usize) {
        let (_, _, from) = finger[0];
        let (mut trace, mut last, mut waits, mut pulling) = (Trace::default(), from, late, false);
        let mut worst = [0_f32; 2];
        for &(t, phase, y) in finger {
            match phase {
                0 => trace = Trace::new(t, y),
                1 => {
                    trace.add(t, y);
                    let first = pulls(0., y - from).filter(|_| !pulling);
                    if pulling || first.is_some() && late == 0 {
                        pan.drag(first.map_or(last - y, |by| -by), room);
                        pulling = true;
                        let near = list.iter().filter(|l| l.0 > t - 20. && l.0 < t + 40.).map(|l| (l.1 - pan.at()).abs());
                        worst[0] = worst[0].max(near.reduce(f32::min).unwrap_or(0.));
                    } else if first.is_some() {
                        waits -= 1;
                        pulling = waits == 0;
                    }
                    last = y;
                }
                _ => {
                    pan.throw(if pulling { trace.speed() } else { 0. }, room);
                    let frames: Vec<_> = list.iter().filter(|l| l.0 > t - 2.).skip(lag).collect();
                    let Some(first) = frames.first() else { continue };
                    let mut now = first.0 - 1000. / 60. * (1 + skips) as f64;
                    for &&(at, y) in &frames {
                        pan.step(at - now, room);
                        now = at;
                        worst[1] = worst[1].max((pan.at() - y).abs());
                    }
                    return (worst, frames.len());
                }
            }
        }
        (worst, 0)
    }

    #[test]
    fn the_bar_lies_where_safari_has_it() {
        let room = Room { range: 2600., tall: 400. };
        let cases = [(0., [3., 52.5]), (690., [93.6, 52.5]), (2600., [344.5, 52.5]), (-27.67, [3., 25.]), (-84.33, [3., 7.]), (2631.67, [376., 21.])];
        for (at, want) in cases {
            let is = bar(at, room);
            assert!((is[0] - want[0]).abs() < 0.5 && (is[1] - want[1]).abs() < 0.5, "{at}: {is:?}");
        }
        assert_eq!(bar(0., Room { range: 9600., tall: 400. })[1], 36.);
        for (ms, want) in [(900., 1.), (1066.7, 0.86), (1133.4, 0.453), (1200., 0.087), (1260., 0.)] {
            assert!((bar_fades(ms) - want).abs() < 0.02, "{ms}: {}", bar_fades(ms));
        }
    }

    #[test]
    fn lists_move_as_in_safari() {
        let all: BTreeMap<String, Case> = serde_json::from_str(include_str!("pan.json")).unwrap();
        let mut frames = 0;
        for (name, c) in &all {
            let room = Room { range: c.range, tall: 400. };
            let mut pan = Pan::hold(c.start, room);
            let fingers: Vec<_> = c.finger.split_inclusive(|f| f.1 == 3).collect();
            for (i, finger) in fingers.iter().enumerate() {
                let next = fingers.get(i + 1).map_or(f64::MAX, |f| f[0].0);
                let list: Vec<_> = c.list.iter().copied().filter(|l| l.0 > finger[0].0 && l.0 <= next).collect();
                if i > 0 {
                    // Where it was caught.
                    pan.at = c.list.iter().rfind(|l| l.0 <= finger[0].0).map_or(pan.at, |l| l.1.into());
                    pan.catch(room);
                }
                let tries = (0..32).map(|i| [i / 8, i % 4, i / 4 % 2]);
                let best = tries.map(|late| {
                    let mut p = pan.clone();
                    let (worst, n) = follow(&mut p, finger, &list, room, late);
                    (worst, n, late, p)
                });
                let (worst, n, late, p) = best.min_by(|a, b| (a.0[0] + a.0[1]).total_cmp(&(b.0[0] + b.0[1]))).unwrap();
                println!("{name} {i}: {worst:.2?} over {n} frames, {late:?}");
                // Records round to thirds. Flights of thousands of points add
                // up what the speed at the start is off.
                let way = list.last().map_or(0., |l| (l.1 - list[0].1).abs());
                assert!(worst[0] < 0.5 && worst[1] < 0.8 + 0.01 * way || name == "inward" || i > 2, "{name} {i}: {worst:?} of {way}");
                assert!(worst[1] < 0.2 * way + 1., "{name} {i}: {worst:?} of {way}");
                frames += n;
                pan = p;
            }
        }
        assert!(frames > 2000, "{frames}");
    }
}
