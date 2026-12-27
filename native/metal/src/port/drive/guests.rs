//! Intercity trains that share the road of the player, on the Jungang,
//! Gyeongchun and Gyeonggang lines. They keep to their timetable as long as
//! the way is free, stop behind other trains and pass them where they have a
//! road of their own or a local waits in the loop. docs/driving-signals.md
use super::signals::Shown;
use crate::course::Course;
use crate::lines::clamp;
use crate::scene::intercity::{ABREAST, Roads, gwangmyeong};
use crate::scene::intercity_ends;
use crate::scene::turnout::turnout_end;
use crate::seoul::intercity_schedule::{IntercityClock, IntercityKind, Path, ROWS, clock_of, intercity_paths, position_on_day};
use crate::seoul::service::Service;
use std::sync::Arc;

const STEP: f64 = 10.;
/// Free track behind and before a train that comes in from the other lines.
const ROOM: [f64; 2] = [900., 200.];
/// How far beyond the beginning of the road one may still come in, and how
/// far beyond it the timetable may have it by then.
const GATE: f64 = 1500.;
const LATE: f64 = 8000.;
/// A local waits this long for one that is on its way.
const EXPECT: f64 = 240.;
/// One that stands at a platform of its own goes first when it leaves within this time.
const GOES: f64 = 20.;
/// The road allows 150 km/h where the subway trains reach 110.
const FASTER: f64 = 150. / 110.;

/// What does not change during a trip.
#[derive(Debug)]
struct Plan {
    /// By their place in `intercity_paths`. Only those of this direction.
    paths: Vec<(usize, Path)>,
    /// From where to where each of them is on this road.
    reach: Vec<(f64, f64)>,
    /// Which of the two ways below each takes. The second is that of the Jungang trains that leave the
    /// mains for a platform at Cheongnyangni, where the others stay on them. Elsewhere both are the same.
    way: Vec<usize>,
    /// Where the shared road begins and ends.
    from: f64,
    to: f64,
    /// Whether the road is that of the player, every `STEP` metres from 0 on.
    shared: [Vec<bool>; 2],
    /// From where to where they have a road of their own, with the stop of
    /// the player's trains between.
    loops: [Vec<[f64; 3]>; 2],
    /// The same where the platforms are on the mains and a train that waits
    /// goes into the loop.
    refuges: Vec<[f64; 3]>,
    /// The stops where every one of them has a platform road of its own.
    own: [Vec<f64>; 2],
    /// The end of the course. A road of their own that reaches it does not join again.
    last: f64,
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
    /// The refuge where it goes past the player's train at a stand.
    beside: Option<usize>,
    /// The middle of the next train on its road.
    next: f64,
    /// Up to where the signals let it go.
    to: f64,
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
    now: f64,
    /// The first trains have come in, wherever they are.
    begun: bool,
}

impl Guests {
    /// None where intercity trains have roads of their own.
    pub fn new(c: &Course, service: Option<&Service>, wall: f64) -> Option<Self> {
        let roads = Roads::new(c);
        let paths: Vec<(usize, Path)> =
            intercity_paths(c, &ROWS, gwangmyeong(c)).into_iter().enumerate().filter(|(_, p)| p.forward > 0.).collect();
        let reach: Vec<(f64, f64)> = paths.iter().map(|(_, p)| roads.corridor(c, p)).collect::<Option<_>>()?;
        let from = reach.iter().map(|r| r.0).min_by(f64::total_cmp)?;
        let to = reach.iter().map(|r| r.1).max_by(f64::total_cmp)?;
        // Those to Chuncheon run on the whole of it, and so do those that call at Dongtan.
        let whole = |p: &&(usize, Path)| p.1.kind == IntercityKind::Cheongchun || roads.calls_at_dongtan(&p.1);
        let first = paths.iter().find(whole).or(paths.first())?;
        let way: Vec<usize> = paths.iter().map(|(_, p)| usize::from(roads.loops(c, p))).collect();
        let of = |k: usize| paths.iter().zip(&way).filter(move |(_, w)| **w == k).map(|(p, _)| p);
        // Those to Chuncheon leave the Jungang Line at Jungnang. The trains that begin at Cheongnyangni
        // have the rest of it.
        let rest = of(0).find(|p| &*c.line.code == "Kc" && p.1.kind != IntercityKind::Cheongchun);
        let along = |samples: &[&(usize, Path)]| -> Vec<bool> {
            let reach: Vec<_> = samples.iter().filter_map(|p| Some((&p.1, roads.corridor(c, &p.1)?))).collect();
            let at = |d: f64| reach.iter().any(|(p, (a, z))| d >= *a && d <= *z && roads.axis(c, p, d).is_some_and(|x| x.abs() < ABREAST));
            (0..=(c.length / STEP) as usize).map(|i| at(i as f64 * STEP)).collect()
        };
        let mains = along(&[Some(first), rest].into_iter().flatten().collect::<Vec<_>>());
        let beside = of(1).next().map_or_else(|| mains.clone(), |p| along(&[p]));
        let shared = [mains, beside];
        let loops = shared.each_ref().map(|shared| {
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
            loops
        });
        let own = |code: &str| intercity_ends::own_road(code) || c.line.code == "KoS" && code == "X111";
        let own: Vec<f64> = c.stations.iter().filter(|s| c.line.shared && own(&s.stop.code)).map(|s| s.d).collect();
        let cheongnyangni = c.stations.iter().filter(|s| &*c.line.code == "Kc" && s.stop.code == "K117").map(|s| s.d);
        let own = [own.clone(), own.into_iter().chain(cheongnyangni).collect()];
        let refuges = c.stations.iter().filter(|s| s.siding.as_deref() == Some("inner") && s.d > from && s.d < to && !own[0].contains(&s.d));
        let refuges = refuges.map(|s| [turnout_end(c, s, -1.), turnout_end(c, s, 1.), s.d]).collect();
        let plan = Plan { paths, reach, way, from, to, shared, loops, refuges, own, last: c.length, day: service.and_then(|s| s.day), wall: service.is_none().then_some(wall) };
        Some(Self { plan: Arc::new(plan), on: vec![], done: vec![], now: 0., begun: false })
    }
    fn clock(&self, time: f64) -> IntercityClock {
        clock_of(self.plan.wall.is_none().then_some(self.plan.day), time + self.plan.wall.unwrap_or(0.))
    }
    fn shared(&self, way: usize, d: f64) -> bool {
        d >= 0. && self.plan.shared[way].get((d / STEP).round() as usize) == Some(&true)
    }
    /// The first place from `from` to `to` where both roads are one.
    fn first(&self, way: usize, from: f64, to: f64) -> Option<f64> {
        if from > to {
            return None;
        }
        let count = ((to - from) / STEP).ceil() as usize;
        (0..=count).map(|i| (from + i as f64 * STEP).min(to)).find(|d| self.shared(way, *d))
    }
    /// The same for a train that may be on the side road.
    fn meets(&self, g: &Guest, from: f64, to: f64) -> Option<f64> {
        let way = self.plan.way[g.path];
        let Some([a, z, _]) = g.beside.map(|i| self.plan.refuges[i]) else { return self.first(way, from, to) };
        self.first(way, from, to.min(a)).or_else(|| self.first(way, from.max(z), to))
    }
    /// Where an intercity train first stands in the way of `train`.
    pub fn rear(&self, train: Body) -> Option<f64> {
        let ahead = self.on.iter().filter(|g| g.at + g.half > train.at + train.half);
        ahead.filter_map(|g| self.meets(g, (g.at - g.half).max(train.at - train.half), g.at + g.half)).min_by(f64::total_cmp)
    }
    /// Speed of the train whose rear is next.
    pub fn speed(&self, train: Body) -> f64 {
        let ahead = self.on.iter().filter(|g| g.at + g.half > train.at + train.half);
        ahead.min_by(|a, b| a.at.total_cmp(&b.at)).map_or(0., |g| g.v)
    }
    /// Whether a train at its stop `stop` has to let one pass that is beside
    /// it or could no longer stop before the points. One that `waits` there
    /// by its timetable also lets those go first that are on their way.
    pub fn passes(&self, stop: f64, waits: bool) -> bool {
        self.on.iter().any(|g| {
            let way = self.plan.way[g.path];
            if self.plan.own[way].contains(&stop) && self.stays(g, stop) {
                return false;
            }
            let refuges = self.plan.refuges.iter().filter(|_| waits);
            self.plan.loops[way].iter().chain(refuges).filter(|l| l[2] == stop).any(|l| {
                let sight = (g.v * g.v / 1.2 + 100.).max(if waits { EXPECT * g.v.max(5.) } else { 0. });
                // Behind another train it cannot come past.
                g.at + g.half + sight > l[0] && g.at - g.half < l[1] && (g.at > stop || g.next > stop - 50.)
            })
        })
    }
    /// Whether one has yet to come to its own platform at `stop` or to stand there for a while.
    fn stays(&self, g: &Guest, stop: f64) -> bool {
        let calls = &self.plan.paths[g.path].1.calls;
        let last = calls.iter().rposition(|q| !q.pass && (q.at - stop).abs() < 1.);
        last.is_some_and(|i| g.call < i || g.call == i && g.leave.is_none_or(|t| t - self.now > GOES))
    }
    /// Whether one stands where a train would begin its run or comes up behind it.
    pub fn takes(&self, train: Body) -> bool {
        const CLEAR: f64 = 600.;
        self.on.iter().any(|g| {
            let near = g.at + g.half > train.at - train.half - CLEAR && g.at - g.half < train.at + 3. * train.half;
            near && self.meets(g, train.at - train.half, train.at + train.half).is_some()
        })
    }
    /// Whether one is on the shared road or comes to it between two places.
    pub fn between(&self, a: f64, z: f64) -> bool {
        self.on.iter().any(|g| g.at + g.half > a && g.at - g.half < z)
    }

    /// `trains` are the others on the road, `block` gives the place to stop
    /// at behind a tail. `waits` is the stop where the player's train stands
    /// to let others pass. It is not among `trains` then.
    pub fn step(&mut self, c: &Course, now: f64, dt: f64, trains: &[Body], waits: Option<f64>, block: impl Fn(f64) -> f64) {
        let plan = self.plan.clone();
        let clock = self.clock(now);
        self.now = now;
        for i in 0..self.on.len() {
            let mut g = self.on[i];
            let (index, path) = &plan.paths[g.path];
            debug_assert!(*index >= g.path);
            let (front, rear) = (g.at + g.half, g.at - g.half);
            if g.beside.is_some_and(|i| rear > plan.refuges[i][1]) {
                g.beside = None;
            }
            // The loop is drawn for one train. The player's stands on the main road.
            let refuge = plan.refuges.iter().position(|l| waits == Some(l[2]) && front < l[2] && front + g.v * g.v / 1.2 + 100. > l[0]);
            g.beside = g.beside.or(refuge);
            g.next = trains.iter().filter(|b| b.at > g.at).map(|b| b.at).fold(f64::INFINITY, f64::min);
            let end = self.free(g, trains, &block);
            g.to = end;
            let planned = position_on_day(&path.calls, 1., path.days, clock);
            let later = IntercityClock { time: clock.time + 1., ..clock };
            let pace = match planned.zip(position_on_day(&path.calls, 1., path.days, later)) {
                Some((a, b)) => b - a + 0.06 * (a - g.at),
                None => f64::INFINITY,
            };
            let fastest = c.limit(g.at).max(60.) * FASTER / 3.6;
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
                    // The second of two calls at one place is the end of a long stand.
                    let most = if g.call > 0 && path.calls[g.call - 1].at == q.at { 300. } else { 120. };
                    (g.v, g.leave) = (0., Some(clamp(now + q.time + 15. - clock.time, now + 25., now + most)));
                } else if there && (q.pass || g.leave.is_some_and(|t| now >= t)) {
                    (g.call, g.leave) = (g.call + 1, None);
                }
            }
            self.on[i] = g;
        }
        let done = &mut self.done;
        self.on.retain(|g| {
            let stays = g.at < plan.reach[g.path].1;
            if !stays {
                done.push(g.path);
            }
            stays
        });
        if now.rem_euclid(1.) < dt {
            self.enter(c, clock, trains, waits, &block);
        }
    }
    /// Trains that come in where the timetable has them, if there is room.
    fn enter(&mut self, c: &Course, clock: IntercityClock, trains: &[Body], waits: Option<f64>, block: impl Fn(f64) -> f64) {
        let plan = self.plan.clone();
        let begun = std::mem::replace(&mut self.begun, true);
        for (i, (_, path)) in plan.paths.iter().enumerate() {
            if self.done.contains(&i) || self.on.iter().any(|g| g.path == i) {
                continue;
            }
            let (from, to) = plan.reach[i];
            let Some(due) = position_on_day(&path.calls, 1., path.days, clock).filter(|at| *at >= from && *at < to) else { continue };
            // Once the trip has begun they come in where the road begins and nowhere else.
            if begun && due > from + LATE {
                self.done.push(i);
                continue;
            }
            let at = if begun && due > from + GATE { from } else { due };
            let half = path.kind.lengths().iter().sum::<f64>() / 2.;
            let guests = self.on.iter().map(|g| Body { at: g.at, half: g.half });
            // On a road of its own the others are not in its way.
            let alone = self.first(plan.way[i], at - half, at + half).is_none();
            let free = trains.iter().copied().filter(|_| !alone).chain(guests).all(|b| {
                let apart = (b.at - at).abs() - b.half - half;
                apart > if b.at < at { ROOM[0] } else { ROOM[1] }
            });
            if free {
                let later = position_on_day(&path.calls, 1., path.days, IntercityClock { time: clock.time + 1., ..clock });
                let call = path.calls.iter().position(|q| q.at > at - 1.).unwrap_or(path.calls.len());
                let v = clamp(later.map_or(0., |b| b - due), 0., c.limit(at).max(60.) * FASTER / 3.6);
                let beside = plan.refuges.iter().position(|l| waits == Some(l[2]) && at + half > l[0] && at - half < l[1]);
                let mut g = Guest { path: i, half, at, was: at, v, call, leave: None, held: 0., beside, next: f64::INFINITY, to: at + half };
                let end = self.free(g, trains, &block).min(path.calls.get(call).filter(|q| !q.pass).map_or(f64::INFINITY, |q| q.at + half));
                g.v = v.min((end - at - half).max(0.).sqrt());
                self.on.push(g);
            }
        }
    }
    /// Up to where the front may go.
    fn free(&self, g: Guest, trains: &[Body], block: impl Fn(f64) -> f64) -> f64 {
        let (front, rear) = (g.at + g.half, g.at - g.half);
        let mut end = f64::INFINITY;
        for b in trains.iter().filter(|b| b.at + b.half > front || b.at > g.at) {
            if let Some(d) = self.meets(&g, (b.at - b.half).max(rear), b.at + b.half) {
                end = end.min(block(d));
            }
        }
        for o in self.on.iter().filter(|o| o.at > g.at) {
            end = end.min(block(o.at - o.half));
        }
        // Whoever has left the platform first goes first where the roads join.
        for l in self.plan.loops[self.plan.way[g.path]].iter().chain(g.beside.map(|i| &self.plan.refuges[i])).filter(|l| front <= l[1] && l[1] < self.plan.last - 1.5 * STEP) {
            if trains.iter().any(|b| b.at > l[2] + 2. && b.at - b.half < l[1]) {
                end = end.min(l[1] - 20.);
            }
        }
        end
    }
    /// The trains by their place in `intercity_paths`, `f` of the way from
    /// the tick before to the last, and from where to where on the side road.
    pub fn trains(&self, f: f64) -> impl Iterator<Item = (usize, f64, Option<[f64; 2]>)> + '_ {
        let side = move |g: &Guest| g.beside.map(|i| self.plan.refuges[i]).map(|[a, z, _]| [a, z]);
        self.on.iter().map(move |g| (self.plan.paths[g.path].0, g.was + (g.at - g.was) * f, side(g)))
    }
    /// Front, rear, how far the signals let it go and whether it takes the
    /// road beside that of the player between `a` and `z`.
    pub fn takers(&self, a: f64, z: f64) -> impl Iterator<Item = (f64, f64, f64, bool)> + '_ {
        let over = move |l: &[f64; 3]| l[0] - 30. < z && l[1] + 30. > a;
        self.on.iter().map(move |g| {
            let side = self.plan.loops[self.plan.way[g.path]].iter().any(over) || g.beside.is_some_and(|i| over(&self.plan.refuges[i]));
            (g.at + g.half, g.at - g.half, g.to, side)
        })
    }
    /// Those on the road of the player, for the signals beside it.
    pub fn shown(&self, f: f64) -> impl Iterator<Item = Shown> + '_ {
        self.on.iter().filter(|g| self.meets(g, g.at - g.half, g.at + g.half).is_some()).map(move |g| Shown {
            id: usize::MAX,
            express: true,
            at: g.was + (g.at - g.was) * f,
            v: g.v,
            station: 0,
            standing: None,
            aside: false,
        })
    }
    /// Whether one, by its place in `intercity_paths`, comes under the signals at `at`.
    pub fn governs(&self, path: usize, at: f64) -> bool {
        let i = self.plan.paths.iter().position(|p| p.0 == path);
        i.is_some_and(|i| at >= self.plan.reach[i].0 && at <= self.plan.reach[i].1)
    }
    /// The next one ahead: its place in `intercity_paths`, middle, half its
    /// length, speed and the time at which it leaves.
    pub fn next(&self, train: Body) -> Option<(usize, Body, f64, Option<f64>)> {
        let ahead = self.on.iter().filter(|g| g.at > train.at && self.meets(g, g.at - g.half, g.at + g.half).is_some());
        let g = ahead.min_by(|a, b| a.at.total_cmp(&b.at))?;
        Some((self.plan.paths[g.path].0, Body { at: g.at, half: g.half }, g.v, g.leave))
    }
    /// The one that passes a stop next and how many seconds from `now`, no
    /// more than `most`. Those not yet on this road are taken to be in time.
    pub fn due(&self, stop: f64, now: f64, most: f64) -> Option<(usize, f64)> {
        let clock = self.clock(now);
        let when = |(i, (index, path)): (usize, &(usize, Path))| {
            let on = self.on.iter().find(|g| g.path == i);
            if self.done.contains(&i) || on.is_some_and(|g| g.at > stop) {
                return None;
            }
            let at = |t: f64| position_on_day(&path.calls, 1., path.days, IntercityClock { time: clock.time + t, ..clock });
            let late = on.and_then(|g| Some((at(0.)? - g.at) / g.v.max(20.))).unwrap_or(0.).max(0.);
            // It is beyond the stop at the first of these and was not before.
            let steps = (0..=(most / 10.) as usize).map(|k| k as f64 * 10.);
            let t = steps.into_iter().find(|t| at(*t).is_some_and(|d| d > stop + 1.))?;
            (t > 0. || on.is_some()).then_some((*index, t + late))
        };
        self.plan.paths.iter().enumerate().filter_map(when).min_by(|a, b| a.1.total_cmp(&b.1))
    }
    /// Let one stand with its rear at `rear`. False outside the shared road.
    pub fn park(&mut self, rear: f64, until: f64) -> bool {
        let Some((i, (_, path))) = self.plan.paths.iter().enumerate().next() else { return false };
        let half = path.kind.lengths().iter().sum::<f64>() / 2.;
        let at = rear + half;
        if self.first(self.plan.way[i], rear, rear + STEP).is_none() || at >= self.plan.to {
            return false;
        }
        self.on.retain(|g| (g.at - at).abs() > g.half + half + 200. && g.path != i);
        self.on.push(Guest { path: i, half, at, was: at, v: 0., call: path.calls.len(), leave: None, held: until, beside: None, next: f64::INFINITY, to: at + half });
        true
    }
    /// One in the place of another train or of another intercity train.
    pub fn overlap_of(&self, train: Body) -> Option<f64> {
        let hit = |g: &Guest| {
            let (a, z) = ((g.at - g.half).max(train.at - train.half), (g.at + g.half).min(train.at + train.half));
            (z - a > 1. && self.meets(g, a, z).is_some()).then_some(g.at)
        };
        self.on.iter().find_map(hit)
    }
}
