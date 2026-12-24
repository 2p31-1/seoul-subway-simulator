//! Intercity trains that share the road of the player, as on the Jungang
//! line from Cheongnyangni to Mangu. They keep to their timetable as long as
//! the way is free, stop behind other trains and pass them where they have a
//! road of their own. docs/driving-signals.md
use super::signals::Shown;
use crate::course::Course;
use crate::lines::clamp;
use crate::scene::intercity::{Roads, gwangmyeong};
use crate::seoul::intercity_schedule::{IntercityClock, Path, ROWS, clock_of, intercity_paths, position_on_day};
use crate::seoul::service::Service;
use std::sync::Arc;

const STEP: f64 = 10.;
/// Free track behind and before a train that comes in from the other lines.
const ROOM: [f64; 2] = [900., 200.];

/// What does not change during a trip.
#[derive(Debug)]
struct Plan {
    /// By their place in `intercity_paths`. Only those of this direction.
    paths: Vec<(usize, Path)>,
    /// Where the shared road begins and ends.
    from: f64,
    to: f64,
    /// Whether the road is that of the player, every `STEP` metres from 0 on.
    shared: Vec<bool>,
    /// From where to where they have a road of their own, with the stop of
    /// the player's trains between.
    loops: Vec<[f64; 3]>,
    /// The day, or without a timetable the clock at the start.
    day: Option<f64>,
    wall: Option<f64>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Guest {
    path: usize,
    half: f64,
    at: f64,
    was: f64,
    v: f64,
    /// The call it makes next, and when it leaves if it stands there.
    call: usize,
    leave: Option<f64>,
    /// Held there by a test or an incident until this time.
    held: f64,
}
/// Where a train is: its middle, half its length and whether it stands at or
/// before its stop.
#[derive(Clone, Copy, Debug)]
pub(super) struct Body {
    pub at: f64,
    pub half: f64,
}
#[derive(Clone, Debug)]
pub(super) struct Guests {
    plan: Arc<Plan>,
    on: Vec<Guest>,
    done: Vec<usize>,
}

impl Guests {
    /// None where intercity trains have roads of their own.
    pub fn new(c: &Course, service: Option<&Service>, wall: f64) -> Option<Self> {
        let roads = Roads::new(c);
        let (from, to) = roads.corridor(c)?;
        let paths: Vec<(usize, Path)> =
            intercity_paths(c, &ROWS, gwangmyeong(c)).into_iter().enumerate().filter(|(_, p)| p.forward > 0.).collect();
        let first = &paths.first()?.1;
        let shared: Vec<bool> = (0..=(c.length / STEP) as usize)
            .map(|i| i as f64 * STEP)
            .map(|d| d >= from && d <= to && roads.axis(c, first, d).is_some_and(|x| x.abs() < 3.6))
            .collect();
        let mut loops: Vec<[f64; 3]> = vec![];
        for (i, s) in shared.iter().enumerate() {
            let d = i as f64 * STEP;
            if d < from || d > to || *s {
                continue;
            }
            match loops.last_mut().filter(|l| d - l[1] < STEP * 1.5) {
                Some(l) => l[1] = d,
                None => loops.push([d, d, 0.]),
            }
        }
        for l in &mut loops {
            l[2] = c.nearest((l[0] + l[1]) / 2.).d;
        }
        let plan = Plan { paths, from, to, shared, loops, day: service.and_then(|s| s.day), wall: service.is_none().then_some(wall) };
        Some(Self { plan: Arc::new(plan), on: vec![], done: vec![] })
    }
    fn clock(&self, time: f64) -> IntercityClock {
        clock_of(self.plan.wall.is_none().then_some(self.plan.day), time + self.plan.wall.unwrap_or(0.))
    }
    fn shared(&self, d: f64) -> bool {
        d >= 0. && self.plan.shared.get((d / STEP).round() as usize) == Some(&true)
    }
    /// The first place from `from` to `to` where both roads are one.
    fn first(&self, from: f64, to: f64) -> Option<f64> {
        if from > to {
            return None;
        }
        let count = ((to - from) / STEP).ceil() as usize;
        (0..=count).map(|i| (from + i as f64 * STEP).min(to)).find(|d| self.shared(*d))
    }
    /// Where an intercity train first stands in the way of `train`.
    pub fn rear(&self, train: Body) -> Option<f64> {
        let ahead = self.on.iter().filter(|g| g.at + g.half > train.at + train.half);
        ahead.filter_map(|g| self.first((g.at - g.half).max(train.at - train.half), g.at + g.half)).min_by(f64::total_cmp)
    }
    /// Speed of the train whose rear is next.
    pub fn speed(&self, train: Body) -> f64 {
        let ahead = self.on.iter().filter(|g| g.at + g.half > train.at + train.half);
        ahead.min_by(|a, b| a.at.total_cmp(&b.at)).map_or(0., |g| g.v)
    }
    /// Whether a train at its stop `stop` has to let one pass that is already
    /// on the road beside.
    pub fn passes(&self, stop: f64) -> bool {
        let here = self.plan.loops.iter().filter(|l| l[2] == stop);
        here.into_iter().any(|l| self.on.iter().any(|g| g.at + g.half > l[0] && g.at - g.half < l[1]))
    }
    /// Whether one is on the shared road or comes to it between two places.
    pub fn between(&self, a: f64, z: f64) -> bool {
        self.on.iter().any(|g| g.at + g.half > a && g.at - g.half < z)
    }

    /// `trains` are the others on the road, `block` gives the place to stop
    /// at behind a tail.
    pub fn step(&mut self, c: &Course, now: f64, dt: f64, trains: &[Body], block: impl Fn(f64) -> f64) {
        let plan = self.plan.clone();
        let clock = self.clock(now);
        for i in 0..self.on.len() {
            let mut g = self.on[i];
            let (index, path) = &plan.paths[g.path];
            debug_assert!(*index >= g.path);
            let end = self.free(g, trains, &block);
            let planned = position_on_day(&path.calls, 1., path.days, clock);
            let later = IntercityClock { time: clock.time + 1., ..clock };
            let pace = match planned.zip(position_on_day(&path.calls, 1., path.days, later)) {
                Some((a, b)) => b - a + 0.06 * (a - g.at),
                None => f64::INFINITY,
            };
            let fastest = c.limit(g.at).max(60.) / 3.6;
            let mut wanted = clamp(pace, 2., fastest).min((1.2 * (end - 3. - g.at - g.half).max(0.)).sqrt());
            let call = path.calls.get(g.call);
            if let Some(q) = call.filter(|q| !q.pass) {
                wanted = wanted.min((1.2 * (q.at - g.at).max(0.)).sqrt());
            }
            if g.leave.is_some_and(|t| now < t) || now < g.held {
                wanted = 0.;
            }
            g.was = g.at;
            g.v = (g.v + clamp((wanted - g.v) * 2., -1.1, 0.5) * dt).max(0.);
            g.at += g.v * dt;
            if let Some(q) = call {
                let there = q.at - g.at < 1.5;
                if there && !q.pass && g.leave.is_none() && g.v < 1.5 {
                    (g.v, g.leave) = (0., Some(clamp(now + q.time + 15. - clock.time, now + 25., now + 120.)));
                } else if there && (q.pass || g.leave.is_some_and(|t| now >= t)) {
                    (g.call, g.leave) = (g.call + 1, None);
                }
            }
            self.on[i] = g;
        }
        let done = &mut self.done;
        self.on.retain(|g| {
            let stays = g.at < plan.to;
            if !stays {
                done.push(g.path);
            }
            stays
        });
        if now.rem_euclid(1.) < dt {
            self.enter(clock, trains);
        }
    }
    /// Trains that come in where the timetable has them, if there is room.
    fn enter(&mut self, clock: IntercityClock, trains: &[Body]) {
        let plan = self.plan.clone();
        for (i, (_, path)) in plan.paths.iter().enumerate() {
            if self.done.contains(&i) || self.on.iter().any(|g| g.path == i) {
                continue;
            }
            let Some(at) = position_on_day(&path.calls, 1., path.days, clock).filter(|at| *at >= plan.from && *at < plan.to) else { continue };
            let half = path.kind.lengths().iter().sum::<f64>() / 2.;
            let guests = self.on.iter().map(|g| Body { at: g.at, half: g.half });
            let free = trains.iter().copied().chain(guests).all(|b| {
                let apart = (b.at - at).abs() - b.half - half;
                apart > if b.at < at { ROOM[0] } else { ROOM[1] }
            });
            if free {
                let later = position_on_day(&path.calls, 1., path.days, IntercityClock { time: clock.time + 1., ..clock });
                let call = path.calls.iter().position(|q| q.at > at - 1.).unwrap_or(path.calls.len());
                let v = clamp(later.map_or(0., |b| b - at), 0., 25.);
                self.on.push(Guest { path: i, half, at, was: at, v, call, leave: None, held: 0. });
            }
        }
    }
    /// Up to where the front may go.
    fn free(&self, g: Guest, trains: &[Body], block: impl Fn(f64) -> f64) -> f64 {
        let (front, rear) = (g.at + g.half, g.at - g.half);
        let mut end = f64::INFINITY;
        for b in trains.iter().filter(|b| b.at + b.half > front || b.at > g.at) {
            if let Some(d) = self.first((b.at - b.half).max(rear), b.at + b.half) {
                end = end.min(block(d));
            }
        }
        for o in self.on.iter().filter(|o| o.at > g.at) {
            end = end.min(block(o.at - o.half));
        }
        // Whoever has left the platform first goes first where the roads join.
        for l in self.plan.loops.iter().filter(|l| front <= l[1]) {
            if trains.iter().any(|b| b.at > l[2] + 2. && b.at - b.half < l[1]) {
                end = end.min(l[1] - 20.);
            }
        }
        end
    }
    /// The trains by their place in `intercity_paths`, `f` of the way from
    /// the tick before to the last.
    pub fn trains(&self, f: f64) -> impl Iterator<Item = (usize, f64)> + '_ {
        self.on.iter().map(move |g| (self.plan.paths[g.path].0, g.was + (g.at - g.was) * f))
    }
    /// Those on the road of the player, for the signals beside it.
    pub fn shown(&self, f: f64) -> impl Iterator<Item = Shown> + '_ {
        self.on.iter().filter(|g| self.first(g.at - g.half, g.at + g.half).is_some()).map(move |g| Shown {
            id: usize::MAX,
            express: true,
            at: g.was + (g.at - g.was) * f,
            v: g.v,
            station: 0,
            standing: None,
            aside: false,
        })
    }
    pub fn governs(&self, at: f64) -> bool {
        at >= self.plan.from && at <= self.plan.to
    }
    /// Let one stand with its rear at `rear`. False outside the shared road.
    pub fn park(&mut self, rear: f64, until: f64) -> bool {
        let Some((i, (_, path))) = self.plan.paths.iter().enumerate().next() else { return false };
        let half = path.kind.lengths().iter().sum::<f64>() / 2.;
        let at = rear + half;
        if self.first(rear, rear + STEP).is_none() || at >= self.plan.to {
            return false;
        }
        self.on.retain(|g| (g.at - at).abs() > g.half + half + 200. && g.path != i);
        self.on.push(Guest { path: i, half, at, was: at, v: 0., call: path.calls.len(), leave: None, held: until });
        true
    }
    /// One in the place of another train or of another intercity train.
    pub fn overlap_of(&self, train: Body) -> Option<f64> {
        let hit = |g: &Guest| {
            let (a, z) = ((g.at - g.half).max(train.at - train.half), (g.at + g.half).min(train.at + train.half));
            (z - a > 1. && self.first(a, z).is_some()).then_some(g.at)
        };
        self.on.iter().find_map(hit)
    }
}
