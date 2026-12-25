//! src/scene/boarding.ts
use crate::course::{Course, Platform};
use crate::js::sign;
use crate::scene::geometry::{Random, random};
use crate::scene::platform_access::PlatformExit;
use seoul_math::{atan2, cos, hypot, sin};
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rider {
    /// 8 and over are elderly. Also settles the lane and the pace.
    pub id: usize,
    pub height: f64,
    /// Who it is: see `passengers::look`.
    pub who: u32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeatedRider {
    pub rider: Rider,
    pub side: f64,
    pub z: f64,
    /// Across the car, and the end of it that the seat faces, for seats in rows.
    /// The others are along the walls.
    pub row: Option<[f64; 2]>,
}

/// One seated rider's way off at the terminal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Alighting {
    pub rider: SeatedRider,
    pub door: usize,
    pub rise: f64,
    pub aisle: f64,
    pub walk: f64,
    pub at_door: f64,
    pub start: f64,
    pub pace: f64,
    pub done: bool,
}

/// Schedule each door independently, allowing the nearest riders to clear
/// the aisle before people from further down the bench enter their lane.
pub fn terminal_queue(seats: &[SeatedRider], doors: &[f64]) -> Vec<Alighting> {
    let mut clear = vec![2.25; doors.len()];
    let mut list: Vec<(SeatedRider, usize, f64)> = seats
        .iter()
        .map(|&rider| {
            let mut door = 0;
            for j in 1..doors.len() {
                if (doors[j] - rider.z).abs() < (doors[door] - rider.z).abs() {
                    door = j;
                }
            }
            (rider, door, (doors[door] - rider.z).abs())
        })
        .collect();
    list.sort_by(|a, b| a.2.total_cmp(&b.2));
    list.into_iter()
        .map(|(rider, door, distance)| {
            let id = rider.rider.id;
            let senior = id >= 8;
            let (rise, pace) = if senior { (1.24, 0.92) } else { (0.86, 1.2) };
            let (walk, aisle) = (distance / pace, 0.98 / pace);
            let duration = rise + aisle + walk;
            let at_door = f64::max(clear[door], duration + 0.14 + (id % 4) as f64 * 0.09);
            clear[door] = at_door + (if senior { 1.23 } else { 0.96 });
            Alighting { rider, door, rise, aisle, walk, at_door, start: at_door - duration, pace, done: false }
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exchange {
    pub aboard: Option<Rider>,
    pub leaving: bool,
    pub entering: Option<Rider>,
    pub waiting: Option<Rider>,
    pub lane: f64,
    pub delay: f64,
    pub out: f64,
    pub into: f64,
}

pub(super) fn unit(v: f64) -> f64 {
    v.clamp(0., 1.)
}
/// Divisor that skips a stretch of no length.
fn nonzero(v: f64) -> f64 {
    if v == 0. { 1. } else { v }
}
fn rider(rng: &Random, who: u32) -> Rider {
    Rider { id: (8. * rng.next()).floor() as usize, height: 0.93 + rng.next() * 0.11, who }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Walker {
    pub rider: Rider,
    /// Index in `course.stations`.
    pub station: usize,
    pub offset: f64,
    pub door: usize,
    pub start: f64,
}

pub fn platform_lane(exits: &[PlatformExit], edge: f64, id: usize) -> f64 {
    // Pass between the doors and any stair sidewall, even on narrow islands.
    let mut x = edge + 1.74 + 0.16 * ((id % 3) as f64 - 1.);
    for e in exits {
        x = f64::min(x, f64::min(e.x.abs(), e.end_x.abs()) - e.width / 2. - 0.34);
    }
    f64::max(edge + 0.75, x)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub d: f64,
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub stride: f64,
    pub lift: f64,
}

/// Where the feet of a walker come down on the way out, as distances for
/// `exit_walk` at `pace`, and that pace. One tread for each step on stairs.
pub fn exit_marks(exits: &[PlatformExit], d: f64, x: f64, id: usize, step: f64) -> Option<(Vec<f64>, f64)> {
    let (e, approach, run, pace) = exit_way(exits, d, x, id)?;
    // A short step before the first tread.
    let short = if e.steps == 0. { 0. } else { 0.6 * step };
    let n = ((approach - short) / step).round().max(1.);
    let mut marks: Vec<f64> = (0..=n as usize).map(|k| (approach - short) * k as f64 / n).collect();
    if short > 0. {
        marks.push(approach);
    }
    if e.steps == 0. {
        let n = (run / step).round().max(1.);
        marks.extend((1..=n as usize).map(|k| approach + run * k as f64 / n));
        return Some((marks, pace));
    }
    // Well onto each tread, where it is level. Landings take more steps.
    let climb = |r: f64| approach + run * r / 0.68;
    let mut last = 0.;
    for j in 0..e.steps as usize {
        let (mut a, mut b) = (last, 1.);
        for _ in 0..30 {
            let m = (a + b) / 2.;
            if tread(e, m).0 < j as f64 + 0.7 { a = m } else { b = m }
        }
        let gap = (b - last) * run;
        let n = (gap / step).ceil().max(1.) as usize;
        marks.extend((1..=n).map(|k| climb(last + (b - last) * k as f64 / n as f64)));
        last = b;
    }
    Some((marks, pace))
}
fn exit_way(exits: &[PlatformExit], d: f64, x: f64, id: usize) -> Option<(&PlatformExit, f64, f64, f64)> {
    let away = |e: &PlatformExit| hypot(&[e.d - d, e.x - x]);
    let e = exits.iter().reduce(|best, e| if away(e) < away(best) { e } else { best })?;
    let dir = if e.end_d < e.d { -1. } else { 1. };
    let lane = (id as f64 % 3. - 1.) * f64::min(0.46, f64::max(0., e.width * 0.5 - 0.36));
    let approach = (e.d - dir * 1.3 - d).abs() + (e.x + lane - x).abs() + 1.3;
    Some((e, approach, hypot(&[e.end_d - e.d, e.end_x - e.x, e.end_y - e.y]), 1.16 + 0.048 * (id as f64 % 6.)))
}
/// Treads behind somebody a share of the way along a stair, and how much of
/// a landing.
fn tread(e: &PlatformExit, r: f64) -> (f64, f64) {
    // The common underpass has a landing after 19 steps. Jayang has two
    // landings. Keep the feet level while crossing each horizontal slab.
    let span = (e.end_d - e.d).abs();
    let rest = if e.end_y >= e.y {
        0.
    } else if e.steps == 38. && (span - 13.3).abs() < 0.02 {
        1.14
    } else if e.steps == 42. {
        0.99
    } else {
        0.
    };
    let flights = if rest == 0.99 { 3. } else { 2. };
    let treads = span - rest * (flights - 1.);
    let mut landing = 0.;
    if rest != 0. {
        let mut j = 1.;
        while j < flights {
            landing += f64::max(0., f64::min(rest, r * span - treads * j / flights - rest * (j - 1.)));
            j += 1.;
        }
    }
    (if rest != 0. { (r * span - landing) * e.steps / treads } else { r * e.steps }, landing)
}

/// Distances increase towards the train's front. Stay on the platform side
/// of the queue until clear of the railings, then turn into the stair mouth.
/// Nothing without an exit, or once the walker is gone.
pub fn exit_walk(exits: &[PlatformExit], d: f64, x: f64, id: usize, seconds: f64) -> Option<Pose> {
    let away = |e: &PlatformExit| hypot(&[e.d - d, e.x - x]);
    let e = exits.iter().reduce(|best, e| if away(e) < away(best) { e } else { best })?;
    let idf = id as f64;
    let dir = if e.end_d < e.d { -1. } else { 1. };
    let lane = (idf % 3. - 1.) * f64::min(0.46, f64::max(0., e.width * 0.5 - 0.36));
    let (entry, turn) = (e.d - dir * 1.3, e.x + lane);
    let (along, across) = ((entry - d).abs(), (turn - x).abs());
    let approach = along + across + 1.3;
    let run = hypot(&[e.end_d - e.d, e.end_x - e.x, e.end_y - e.y]);
    let pace = 1.16 + 0.048 * (idf % 6.);
    let walk = f64::max(0., seconds) * pace;
    let on_stairs = walk >= approach;
    let stepped = e.steps != 0.;
    let climb = (walk - approach) * (if stepped { 0.68 } else { 1. });
    if climb >= run {
        return None;
    }
    let plan = |distance: f64| {
        let a = unit(distance / nonzero(along));
        let b = unit((distance - along) / nonzero(across));
        let c = unit((distance - along - across) / 1.3);
        let r = unit((distance - approach) / nonzero(run));
        (
            d + (entry - d) * a + dir * 1.3 * c + (e.end_d - e.d) * r,
            x + (turn - x) * b + (e.end_x - e.x) * r,
        )
    };
    let travel = if on_stairs { approach + climb } else { walk };
    let radius = 0.34f64.min(travel).min(approach + run - travel);
    let (before, after, here) = (plan(travel - radius), plan(travel + radius), plan(travel));
    let turn_angle = atan2(after.1 - before.1, before.0 - after.0);
    let initial = sign(x) * PI / 2.;
    let yaw = initial
        + atan2(sin(turn_angle - initial), cos(turn_angle - initial)) * unit(walk / 0.58);
    let r = if on_stairs { climb / run } else { 0. };
    let (step, landing) = tread(e, r);
    let rise = if stepped { (step.floor() + unit((step % 1.) * 2.)) / e.steps } else { r };
    let cycle = (f64::min(walk, approach) / 0.55
        + (if stepped { step + landing / 0.55 } else { f64::max(0., climb) / 0.55 }))
        * PI;
    let climbing = on_stairs && stepped;
    Some(Pose {
        d: if on_stairs { here.0 } else { (before.0 + here.0 * 2. + after.0) / 4. },
        x: if on_stairs { here.1 } else { (before.1 + here.1 * 2. + after.1) / 4. },
        y: e.y + (e.end_y - e.y) * rise,
        yaw,
        stride: sin(cycle) * (if climbing { 0.57 } else { 1. }),
        lift: cos(cycle) * (if climbing { 1.65 } else { 1. }),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Open,
    Closing,
    Closed,
    Driving,
    /// Every other stage, such as a stop before the doors open.
    Stopped,
    End,
}

/// The state of the train that moves people at its doors, from `Simulation`.
#[derive(Clone, Copy, Debug)]
pub struct Doorway {
    pub elapsed: f64,
    pub stage: f64,
    pub phase: Phase,
    /// 1 when fully open.
    pub doors: f64,
    pub speed: f64,
    pub position: f64,
    /// Indices in `course.stations`; `last` is `final`.
    pub current: usize,
    pub last: usize,
}
/// What the riders follow in `Simulation`.
#[derive(Clone, Copy)]
pub struct Motion<'a> {
    pub doorway: Doorway,
    pub target: usize,
    pub course: &'a Course,
    /// Seconds of the day in service time: `serviceTime` with a service,
    /// else `environmentStart/1000+9*3600+elapsed`.
    pub clock: f64,
}
impl std::ops::Deref for Motion<'_> {
    type Target = Doorway;
    fn deref(&self) -> &Doorway {
        &self.doorway
    }
}

/// One standing place per doorway. Terminal seats use a separate queue.
/// Demand is illustrative, with more turnover at interchanges, not live
/// passenger data.
#[derive(Default)]
pub struct Boarding {
    pub doors: Vec<Exchange>,
    pub walkers: Vec<Walker>,
    clock: f64,
    station: Option<usize>,
    time: f64,
    offset: f64,
    revision: i64,
}
impl Boarding {
    fn prepare(&mut self, st: &Platform, count: usize, density: f64, terminal: bool) {
        let next = random(st.i as f64 * 15731. + 8963.);
        let transfer = st.stop.transfers.as_ref().is_some_and(|t| !t.is_empty());
        let load = f64::min(0.97, density + (if transfer { 0.18 } else { 0.06 }));
        let old = std::mem::take(&mut self.doors);
        // Three to a door, numbered along the train, and others at each
        // station. Seats have the numbers below.
        let who = |door: usize, k: u32| 100_000 + (st.i as u32 % 997) * 300 + (door as u32 * 3 + k) % 300;
        self.doors = (0..count)
            .map(|i| {
                let aboard = match old.get(i) {
                    Some(prev) if prev.into == 1. => prev.entering,
                    Some(prev) if prev.out == 1. => None,
                    Some(prev) => prev.aboard,
                    None => (next.next() < density).then(|| rider(&next, who(i, 0))),
                };
                let leaving = aboard.is_some() && (terminal || next.next() < (if transfer { 0.81 } else { 0.49 }));
                let boards = !terminal && (aboard.is_none() || leaving) && next.next() < load;
                let entering = boards.then(|| rider(&next, who(i, 1)));
                let waiting = (!terminal && next.next() < density * 0.78).then(|| rider(&next, who(i, 2)));
                let lane = if next.next() < 0.5 { -1. } else { 1. };
                Exchange { aboard, leaving, entering, waiting, lane, delay: next.next() * 0.46, out: 0., into: 0. }
            })
            .collect();
        self.station = Some(st.index);
        self.offset = 0.;
        self.time = 0.;
    }
    /// Returns a number that changes whenever somebody has moved.
    pub fn update(&mut self, s: &Doorway, st: &Platform, count: usize, density: f64, end_time: f64) -> i64 {
        let now = s.elapsed + end_time;
        if !self.walkers.is_empty() && now != self.clock {
            self.revision += 1;
            if now - self.walkers[0].start >= 180. {
                self.walkers.retain(|w| now - w.start < 180.);
            }
        }
        self.clock = now;
        if self.station != Some(st.index) || self.doors.len() != count {
            self.prepare(st, count, density, s.last == st.index);
        }
        if s.current != st.index {
            return self.revision;
        }
        let open = matches!(s.phase, Phase::Open | Phase::End) && s.doors == 1. && s.speed == 0.;
        let closing = s.phase == Phase::Closing;
        let closed = matches!(s.phase, Phase::Closed | Phase::Driving);
        // The timetable freezes when the final doors open. The scene keeps
        // its own elapsed seconds to let the last riders walk off the train.
        if open {
            self.time = self.offset + (if s.phase == Phase::End { end_time } else { s.stage });
        } else if (closing || closed) && self.time > 0. {
            self.offset = self.time;
        } else {
            return self.revision;
        }
        // The warning leaves 1.48 s before the panels slide. Finish only
        // walkers already in motion, even if frames skip the whole warning.
        let t = self.time
            + (if closed {
                2.5
            } else if closing {
                f64::min(1., s.stage / 1.4) * 2.5
            } else {
                0.
            });
        for (door, d) in self.doors.iter_mut().enumerate() {
            let (out, into) = (d.out, d.into);
            if d.leaving && (open || out > 0.) {
                d.out = f64::max(out, unit((t - d.delay) / 2.4));
            }
            if d.entering.is_some() && (open || into > 0.) {
                d.into = f64::max(into, unit((t - d.delay - (if d.leaving { 1.95 } else { 0.12 })) / 2.5));
            }
            if let Some(rider) = d.aboard
                && out < 1.
                && d.out == 1.
            {
                let start = now - (if open { f64::max(0., t - d.delay - 2.4) } else { 0. });
                self.walkers.push(Walker { rider, station: st.index, offset: s.position - st.d, door, start });
            }
            if out != d.out || into != d.into {
                self.revision += 1;
            }
        }
        if closed {
            self.time = 0.;
        }
        self.revision
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::course::TrackStop;
    use crate::lines::Stop;
    use crate::oracle::{Value, check};

    pub fn exit(v: &Value) -> PlatformExit {
        let [d, x, y, end_d, end_x, end_y, width, steps] = v.nums().try_into().unwrap();
        PlatformExit { d, x, y, end_d, end_x, end_y, width, steps }
    }
    pub fn phase(v: &Value) -> Phase {
        match v.text() {
            "open" => Phase::Open,
            "closing" => Phase::Closing,
            "closed" => Phase::Closed,
            "driving" => Phase::Driving,
            "end" => Phase::End,
            _ => Phase::Stopped,
        }
    }
    fn id(v: &Value) -> usize {
        v.num() as usize
    }
    fn walks(n: usize, row: &Value) -> Value {
        let exits: Vec<_> = row["list"].list().iter().map(exit).collect();
        let (d, who) = (row["d"].num(), id(&row["id"]));
        let x = (if n % 2 == 1 { -1. } else { 1. }) * platform_lane(&exits, row["edge"].num(), who);
        let pose = |k: usize| {
            let p = exit_walk(&exits, d, x, who, (k * k) as f64 * 0.21 - 0.1);
            p.map(|p| [p.d, p.x, p.y, p.yaw, p.stride, p.lift])
        };
        Value::object([("x", x.into()), ("poses", (0..24).map(pose).collect::<Vec<_>>().into())])
    }
    fn queue(_: usize, row: &Value) -> Value {
        let seat = |s: &Value| {
            let s = s.nums();
            SeatedRider { rider: Rider { id: s[0] as usize, height: s[1], who: 0 }, side: s[2], z: s[3], row: None }
        };
        let seats: Vec<_> = row["seats"].list().iter().map(seat).collect();
        let list = terminal_queue(&seats, &row["doors"].nums());
        let numbers = |q: &Alighting| {
            let who = q.rider.rider.id as f64;
            [who, q.rider.z, q.door as f64, q.rise, q.aisle, q.walk, q.at_door, q.start, q.pace]
        };
        list.iter().map(numbers).collect::<Vec<_>>().into()
    }
    /// Three stations in a row, with one list of exchanges after each step.
    fn exchanges(_: usize, row: &Value) -> Value {
        let station = |(index, s): (usize, &Value)| Platform {
            track: TrackStop { i: id(&s[0]), d: s[1].num(), ..TrackStop::default() },
            stop: Stop { transfers: s[2].bool().then(|| vec!["x".into()]), ..Stop::default() },
            index,
            edge: 1.7,
            half: 99.,
            outside: false,
        };
        let platforms: Vec<_> = row["stations"].list().iter().enumerate().map(station).collect();
        let mut flow = Boarding::default();
        let step = |step: &Value| {
            let at = |name: &str| step[name].num();
            let s = Doorway {
                elapsed: at("elapsed"),
                stage: at("stage"),
                phase: phase(&step["phase"]),
                doors: at("doors"),
                speed: at("speed"),
                position: at("position"),
                current: id(&step["current"]),
                last: 2,
            };
            let st = &platforms[id(&step["at"])];
            let revision = flow.update(&s, st, id(&step["count"]), at("density"), at("end"));
            let person = |r: Option<Rider>| Value::from(r.map(|r| [r.id as f64, r.height]));
            let state = flow.doors.iter().map(|d| {
                let [a, b, c] = [d.aboard, d.entering, d.waiting].map(person);
                Value::from([a, d.leaving.into(), b, c, d.lane.into(), d.delay.into(), d.out.into(), d.into.into()])
            });
            let walkers = flow.walkers.iter().map(|w| {
                Value::from([w.rider.id as f64, w.rider.height, w.station as f64, w.offset, w.door as f64, w.start])
            });
            let (state, walkers) = (state.collect(), walkers.collect());
            let parts = [("revision", (revision as f64).into()), ("state", Value::List(state))];
            let [a, b] = parts;
            Value::object([a, b, ("walkers", Value::List(walkers))])
        };
        Value::List(row["steps"].list().iter().map(step).collect())
    }
    #[test]
    fn same_as_web() {
        check("scene/boarding", |case, input| {
            let port = match case {
                "exits" => walks,
                "queues" => queue,
                "doors" => exchanges,
                _ => panic!("{case}"),
            };
            Value::List(input.list().iter().enumerate().map(|(n, row)| port(n, row)).collect())
        });
    }
}
