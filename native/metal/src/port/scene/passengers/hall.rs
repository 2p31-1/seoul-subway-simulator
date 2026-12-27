//! People in the ticket halls: some at the machines and the maps, the others
//! on their way between the street and the platforms. Where they may go comes
//! from `hall_places`; how many there are and what they do is an estimate.
//!
//! Whoever sets out has a whole way before them that nobody else crosses at
//! the time, so nobody has to stop or to step aside on it.
use super::act;
use super::gait::{Marks, Route, Spot, Walk, walk};
use super::look::{Dice, Habit, Look};
use super::rig::{Stance, V3, add, ease, heading, length, mix, scale, sub};
use super::wardrobe::is_pack;
use crate::course::{Course, Platform};
use crate::geom::Vector3;
use crate::scene::boarding::platform_lane;
use crate::scene::concourse::{Flight, Hall, RISER, gate_span};
use crate::scene::hall_places::{Deed, Places, hall_places};
use crate::scene::platform_access::PlatformExit;
use crate::scene::way::platform_road;
use seoul_math::{cos, sin};

/// Going along the stairs to the platform, and along those of the exits.
const TREAD: f64 = 0.292;
const OUT_TREAD: f64 = 0.3;
/// From one narrow gate to the next, as `gate_row` sets them.
const GATE: f64 = 0.92;
/// Of the wide gate at the end of the row.
const WIDE: f64 = 1.36;
/// Between two people, from middle to middle.
const APART: f64 = 0.56;
/// Everybody on foot sets out on one of these moments, and is looked up at them.
const TICK: f64 = 0.5;
/// Most people in a hall.
const MOST: usize = 40;
/// So long before the hall is first seen people have been walking there.
const BEFORE: f64 = 110.;

/// A place on a way, and the number of treads from there to the next.
#[derive(Clone, Copy, Debug)]
struct Place {
    at: V3,
    treads: usize,
    /// How far from the middle people keep.
    aside: f64,
}
/// From the platform out to the street.
struct Lane {
    places: Vec<Place>,
    /// The one before the gates, where a way for each gate goes in.
    gate: usize,
    /// Number of the flight.
    flight: usize,
}
/// How far apart on the ground.
fn flat(a: V3, b: V3) -> f64 {
    length([a[0] - b[0], 0., a[2] - b[2]])
}
/// Stairs between the platform and the hall.
struct Stair {
    /// In front of its first tread, and above its last.
    foot: V3,
    head: V3,
    width: f64,
    /// Height of the ceiling of the platform.
    under: f64,
}
impl Stair {
    /// Whether one looks up or down along it from `eye`.
    fn shows(&self, eye: V3) -> bool {
        let run = [self.head[0] - self.foot[0], self.head[2] - self.foot[2]];
        let long = (run[0] * run[0] + run[1] * run[1]).sqrt();
        let [u, v] = run.map(|r| r / long);
        let from = [eye[0] - self.foot[0], eye[2] - self.foot[2]];
        let (on, off) = (from[0] * u + from[1] * v, from[0] * v - from[1] * u);
        off.abs() < self.width / 2. + 1. && on > -25. && on < long + 9.
    }
}
/// Somebody who stays.
struct Stand {
    at: V3,
    yaw: f64,
    deed: Deed,
}
/// What does not change while a hall stands.
struct Floor {
    y: f64,
    middle: V3,
    lanes: Vec<Lane>,
    stairs: Vec<Stair>,
    /// Middle of every gate on both sides of the housings, the wide one last.
    gates: Vec<[V3; 2]>,
    stands: Vec<Stand>,
}
/// From the foot of a flight along the platform, past its furniture. An express
/// that goes past can have the road of the local before the edge.
pub(super) fn landing(c: &Course, st: &Platform, exits: &[PlatformExit], e: &PlatformExit) -> [V3; 3] {
    let dir = if e.end_d < e.d { -1. } else { 1. };
    let edge = st.edge + platform_road(c, st, st.d).abs();
    let beside = e.x.signum() * platform_lane(exits, edge, 1);
    [(1.1, e.x), (2.4, beside), (7.5, beside)].map(|(back, x)| {
        let p = c.place(e.d - dir * back, x, e.y);
        [p.x, p.y, p.z]
    })
}
impl Floor {
    fn new(c: &Course, st: &Platform, hall: &Hall, exits: &[PlatformExit]) -> Option<Self> {
        let places = hall_places(c, st, hall).filter(|_| hall.climb() >= 0.)?;
        // Onto the platform, along the lane that leads past its furniture.
        let onto = |foot: V3| {
            let near = exits.iter().filter(|e| e.steps > 0.).map(|e| {
                let p = c.place(e.d, e.x, e.y);
                (e, flat([p.x, p.y, p.z], foot))
            });
            let Some((e, _)) = near.min_by(|a, b| a.1.total_cmp(&b.1)).filter(|e| e.1 < 1.) else { return vec![] };
            landing(c, st, exits, e).to_vec()
        };
        let world = |d: f64, x: f64, y: f64| {
            let p = hall.place(c, d, x, y);
            [p.x, p.y, p.z]
        };
        Self::plan(hall, &places, gate_span(c, st, hall), &world, &onto)
    }
    /// `world` puts a distance along the hall, one to the right and a height
    /// into the world. `onto` leads on from the foot of a flight.
    fn plan(hall: &Hall, places: &Places, [start, end]: [f64; 2], world: &dyn Fn(f64, f64, f64) -> V3, onto: &dyn Fn(V3) -> Vec<V3>) -> Option<Self> {
        let climb = hall.climb();
        let narrow = ((end - start - WIDE) / GATE).round().max(0.) as usize;
        let lane = end - WIDE / 2.;
        let through = |x: f64| [places.gate - 1.1, places.gate + 1.1].map(|d| world(d, x, hall.y));
        let gates = (0..narrow).map(|i| through(start + (i as f64 + 0.5) * GATE)).chain([through(lane)]).collect();

        let mut stairs = vec![];
        let mut ends = vec![];
        for &Flight { d, x, width, low, count } in &hall.flights {
            let long = count * TREAD;
            let foot = d - TREAD / 2.;
            let level = hall.y - count * RISER;
            let turned = hall.rear.map(|rear| rear[0] + hall.well[1] - foot);
            for (from, dir) in [Some((foot, 1.)), turned.map(|from| (from, -1.))].into_iter().flatten() {
                ends.push(([from, from + dir * long], level));
                stairs.push(Stair { foot: world(from, x, level), head: world(from + dir * long, x, hall.y), width, under: world(from, x, level + low * RISER)[1] });
            }
        }
        let run = hall.mouth_run();
        let mut lanes = vec![];
        for way in &places.ways {
            let first = world(way.line[0][0], way.line[0][1], hall.y);
            let flight = (0..stairs.len()).min_by(|&i, &j| flat(stairs[i].head, first).total_cmp(&flat(stairs[j].head, first)))?;
            let stair = &stairs[flight];
            // Up the stairs or on one escalator, not over the rail between them.
            let ([low, high], level) = ends[flight];
            let (foot, head) = (world(low, way.line[0][1], level), world(high, way.line[0][1], hall.y));
            let place = |at: V3| Place { at, treads: 0, aside: 0.3 };
            let mut points: Vec<Place> = onto(stair.foot).into_iter().rev().map(|at| Place { aside: 0.2, ..place(at) }).collect();
            if let Some(last) = points.last_mut() {
                last.at = add(last.at, sub(foot, stair.foot));
            }
            points.push(Place { treads: (hall.flights[flight % hall.flights.len()].count) as usize, ..place(foot) });
            points.push(place(head));
            let mut gate = 0;
            for leg in way.line.windows(2) {
                let [[d, x], [to, y]] = [leg[0], leg[1]];
                if (d - (places.gate - 0.9)).abs() < 1e-6 {
                    // The two places at the wide gate make room for any.
                    gate = points.len();
                    continue;
                }
                if (d - (places.gate + 0.9)).abs() < 1e-6 {
                    continue;
                }
                // The hall bends with the track.
                let across = (to - (places.gate - 0.9)).abs() < 1e-6;
                let n = if across { 1 } else { (((to - d).abs() / 2.).ceil() as usize).max(1) };
                points.extend((0..n).map(|k| k as f64 / n as f64).map(|q| place(world(d + (to - d) * q, x + (y - x) * q, hall.y))));
            }
            let x = way.line[way.line.len() - 1][1];
            points.push(place(world(hall.z - 0.8, x, hall.y)));
            points.push(Place { treads: climb as usize, ..place(world(hall.z + 0.6, x, hall.y)) });
            let top = hall.y + climb * RISER;
            points.push(place(world(hall.z + 0.6 + climb * OUT_TREAD, x, top)));
            // Behind the wall at the end of the landing.
            points.push(place(world(hall.z + run + 0.7, x, top)));
            lanes.push(Lane { places: points, gate, flight });
        }
        let stands = places.stands.iter().map(|s| {
            let [at, to] = [s.at, s.to].map(|[d, x]| world(d, x, hall.y));
            Stand { at, yaw: heading(sub(to, at)), deed: s.deed }
        });
        let middle = world((hall.a + hall.z) / 2., (hall.left + hall.right) / 2., hall.y);
        Some(Self { y: middle[1], middle, lanes, stairs, gates, stands: stands.collect() })
    }
    /// The way out along one of the lanes through one of the gates, or back.
    /// `nth` keeps those who stay on the platform apart.
    fn path(&self, lane: usize, gate: usize, out: bool, step: f64, nth: u32) -> Path {
        let lane = &self.lanes[lane];
        let mut points = lane.places.clone();
        // There is just room for one in a narrow gate, and for two in the other.
        let aside = if gate + 1 == self.gates.len() { 0.2 } else { 0. };
        let through = self.gates[gate].map(|at| Place { at, treads: 0, aside });
        points.splice(lane.gate..lane.gate, through);
        if points[0].treads == 0 {
            let away = sub(points[0].at, points[1].at);
            points[0].at = add(points[0].at, scale(away, f64::from(nth % 6) * 0.8 / length(away)));
        }
        if !out {
            points.reverse();
            // Treads are counted from the place before them.
            for i in 0..points.len() - 1 {
                points[i].treads = points[i + 1].treads;
            }
        }
        Path::new(&points, step)
    }
}
/// On the flat and over stairs, with a step on every tread.
struct Path {
    route: Route,
    /// Distance, height, and the treads from there to the next.
    levels: Vec<(f64, f64, usize)>,
    marks: Vec<f64>,
}
impl Path {
    fn new(points: &[Place], step: f64) -> Self {
        let flat = |v: V3| [v[0], 0., v[2]];
        let ahead = |i: usize| {
            let v = flat(sub(points[i + 1].at, points[i].at));
            scale(v, 1. / length(v).max(1e-9))
        };
        let last = points.len() - 1;
        // Everybody keeps to the right.
        let right = |v: V3| [-v[2], 0., v[0]];
        let placed: Vec<V3> = (0..=last)
            .map(|i| {
                let (a, b) = (right(ahead(i.max(1) - 1)), right(ahead(i.min(last - 1))));
                let share = 1. + a[0] * b[0] + a[2] * b[2];
                add(flat(points[i].at), scale(add(a, b), points[i].aside / share.max(0.5)))
            })
            .collect();
        let mut along = 0.;
        let mut levels = vec![];
        for (i, p) in points.iter().enumerate() {
            if i > 0 {
                along += length(sub(placed[i], placed[i - 1]));
            }
            levels.push((along, p.at[1], p.treads));
        }
        let mut marks = vec![0.];
        // As many even steps as it takes to `to`.
        let even = |marks: &mut Vec<f64>, to: f64| {
            let from = marks[marks.len() - 1];
            if to - from > 0.08 {
                let n = ((to - from) / step - 0.15).ceil().max(1.);
                marks.extend((1..=n as usize).map(|k| from + (to - from) * k as f64 / n));
            }
        };
        for w in levels.windows(2).filter(|w| w[0].2 > 0) {
            let (from, to, n) = (w[0].0, w[1].0, w[0].2);
            even(&mut marks, from - 0.14);
            marks.extend((0..n).map(|i| from + (to - from) * (i as f64 + 0.5) / n as f64));
        }
        even(&mut marks, along);
        Self { route: Route::new(placed), levels, marks }
    }
    fn height(&self, d: f64) -> f64 {
        let i = self.levels[1..].iter().position(|l| d < l.0).unwrap_or(self.levels.len() - 2);
        let ((from, low, treads), (to, high, _)) = (self.levels[i], self.levels[i + 1]);
        let q = ((d - from) / (to - from).max(1e-9)).clamp(0., 1.);
        if treads == 0 {
            return low + (high - low) * q;
        }
        let n = treads as f64;
        // The lower edge of a tread belongs to it, whichever way one goes.
        let up = if high > low { (q * n).floor() + 1. } else { ((1. - q) * n).floor() + 1. };
        low.min(high) + (high - low).abs() * up.min(n) / n
    }
    fn at(&self, d: f64) -> Spot {
        let mut spot = self.route.at(d);
        spot.at[1] = self.height(d);
        spot
    }
    fn beats(&self) -> f64 {
        Marks::List(&self.marks).beats()
    }
    fn body(&self, beats: f64) -> V3 {
        self.at(Marks::List(&self.marks).body(beats)).at
    }
}

struct Walker {
    look: Look,
    path: Path,
    start: f64,
    /// Steps in a second.
    pace: f64,
    out: bool,
    flight: usize,
    /// Where the walk passes the ceiling of the platform, in steps.
    under: f64,
    /// Where they are at each `TICK` since the start.
    trail: Vec<V3>,
    /// The side on which the player is passed, while that is near.
    side: Option<f64>,
}
impl Walker {
    fn new(look: Look, path: Path, start: f64, out: bool, flight: usize, under: f64) -> Self {
        let pace = look.speed / act::step(&look);
        let n = (path.beats() / pace / TICK).ceil() as usize;
        let trail = (0..=n).map(|k| path.body(k as f64 * TICK * pace)).collect();
        // Going down the last tread above it, going up the first.
        let k = path.marks.iter().filter(|m| if out { path.height(**m) < under - 0.01 } else { path.height(**m) > under - 0.01 }).count();
        Self { under: k as f64, look, path, start, pace, out, flight, trail, side: None }
    }
    fn beats(&self, now: f64) -> f64 {
        ((now - self.start) * self.pace).clamp(0., self.path.beats())
    }
    fn arrived(&self, now: f64) -> bool {
        (now - self.start) * self.pace >= self.path.beats()
    }
    /// Whether two ways come too close at one time. Who has got to the street
    /// is gone, but on the platform some stay.
    fn meets(&self, o: &Self, stay: bool) -> bool {
        let at = |w: &Self, t: f64| {
            let k = ((t - w.start) / TICK).round() as usize;
            w.trail.get(k).or(w.trail.last().filter(|_| stay && !w.out)).copied()
        };
        let end = |w: &Self| w.start + w.trail.len() as f64 * TICK;
        let from = self.start.max(o.start);
        let n = ((end(self).max(end(o)) - from) / TICK).max(0.) as usize;
        let gap = |k: usize| {
            let t = from + k as f64 * TICK;
            Some(sub(at(self, t)?, at(o, t)?))
        };
        (0..n).any(|k| match (gap(k), gap(k + 1)) {
            (Some(a), Some(b)) => {
                // They pass each other between two moments.
                let by = [b[0] - a[0], b[2] - a[2]];
                let q = -(a[0] * by[0] + a[2] * by[1]) / (by[0] * by[0] + by[1] * by[1]).max(1e-9);
                near(mix(a, b, q.clamp(0., 1.)), [0.; 3], APART)
            }
            _ => false,
        })
    }
}
pub(super) fn near(a: V3, b: V3, reach: f64) -> bool {
    let v = sub(a, b);
    v[1].abs() < 1.6 && v[0] * v[0] + v[2] * v[2] < reach * reach
}
/// Round somebody who stands in the way, on the side already nearer.
pub(super) fn round(at: V3, yaw: f64, eye: V3, side: &mut Option<f64>) -> V3 {
    const ROOM: f64 = 0.62;
    let by = sub(eye, at);
    if !(0.4..2.2).contains(&by[1]) {
        *side = None;
        return at;
    }
    let (s, c) = (sin(yaw), cos(yaw));
    let (ahead, left) = (by[0] * s + by[2] * c, by[0] * c - by[2] * s);
    let share = ease((1.9 - ahead.abs()) / 1.3);
    if share == 0. || left.abs() > 1.6 {
        *side = None;
        return at;
    }
    let to = *side.get_or_insert(if left > 0. { -1. } else { 1. });
    let off = to * share * (ROOM + to * left).max(0.);
    add(at, [off * c, 0., -off * s])
}

#[derive(Default)]
pub struct Gathering {
    floor: Option<Floor>,
    /// Station of the hall that was looked at last, and the treads of its
    /// exits, which are known later than the rest.
    key: Option<(usize, f64)>,
    standing: Vec<(usize, Look)>,
    walkers: Vec<Walker>,
    /// Those who come after these get the next number.
    met: u32,
    tick: Option<i64>,
    dice: Option<Dice>,
}
/// Someone to draw.
pub struct Seen {
    pub stance: Stance,
    pub at: V3,
    pub yaw: f64,
}
impl Gathering {
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    /// Everybody whom one may see from `eye`. `person` gives the look of a
    /// number, `busy` is how full the trains are, from 0 to 1.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self, c: &Course, st: &Platform, hall: &Hall, exits: &[PlatformExit], eye: Vector3, now: f64, busy: f64, seed: u32,
        person: &mut dyn FnMut(u32) -> Look, show: &mut dyn FnMut(&Look, Seen),
    ) {
        let key = (st.index, hall.climb());
        if self.key != Some(key) {
            self.clear();
            // Others than in the halls before it.
            self.met = st.index as u32 * 131;
            self.key = Some(key);
            self.floor = Floor::new(c, st, hall, exits);
        }
        self.live([eye.x, eye.y, eye.z], now, busy, u64::from(seed) ^ (st.index as u64) << 32, person, show);
    }
    fn live(&mut self, eye: V3, now: f64, busy: f64, seed: u64, person: &mut dyn FnMut(u32) -> Look, show: &mut dyn FnMut(&Look, Seen)) {
        let Some(floor) = &self.floor else { return };
        let last = (now / TICK).floor() as i64;
        // Time went back, or on without anybody here.
        if self.tick.is_none_or(|t| t > last || last - t > (BEFORE / TICK) as i64) {
            self.walkers.clear();
            self.tick = None;
        }
        let fresh = self.tick.is_none();
        let dice = self.dice.get_or_insert_with(|| Dice::new(seed));
        if fresh && self.standing.is_empty() {
            for (i, s) in floor.stands.iter().enumerate() {
                let often = match s.deed {
                    Deed::Ticket => 0.25 + 0.5 * busy,
                    Deed::Adjust => 0.2,
                    Deed::Read => 0.45,
                    Deed::Wait => 0.8,
                };
                if dice.next() < often {
                    let mut look = person(self.met);
                    self.met += 1;
                    if s.deed != Deed::Wait {
                        // The load changes hands, to where a bag on the shoulder hangs.
                        if look.habit == Habit::Watching && look.bag.is_some_and(|b| !is_pack(b)) {
                            look.load = None;
                        }
                        look.habit = Habit::Idle;
                    }
                    self.standing.push((i, look));
                }
            }
        }
        let upstairs = eye[1] > floor.y - 0.3;
        let shows = |flight: usize| floor.stairs[flight].shows(eye);
        // People in the hall for about a minute each.
        let often = (3. + 15. * busy) / 60. * TICK;
        for tick in self.tick.map_or(last - (BEFORE / TICK) as i64, |t| t + 1)..=last {
            let at = tick as f64 * TICK;
            self.walkers.retain(|w| !w.arrived(at) || !w.out && !fresh && shows(w.flight));
            if dice.next() >= often || self.walkers.len() + self.standing.len() >= MOST {
                continue;
            }
            // A few ways are tried before the next one waits for another moment.
            let look = person(self.met);
            for _ in 0..6 {
                let (lane, out) = (dice.pick(floor.lanes.len()), dice.next() < 0.5);
                let wide = look.senior || dice.next() < 0.2;
                let gate = floor.gates.len() - 1 - if wide { 0 } else { dice.pick(floor.gates.len()) };
                let flight = floor.lanes[lane].flight;
                let path = floor.path(lane, gate, out, act::step(&look), self.met);
                let mut w = Walker::new(look.clone(), path, at, out, flight, floor.stairs[flight].under);
                if out && !fresh && shows(flight) {
                    continue;
                }
                if out && !fresh && !upstairs {
                    // From above the ceiling, as nobody sees the stairs there.
                    w.start -= (w.under / w.pace / TICK).round() * TICK;
                }
                let blocked = floor.stands.iter().enumerate().any(|(i, s)| self.standing.iter().any(|o| o.0 == i) && w.trail.iter().any(|p| near(*p, s.at, APART)));
                if !blocked && !self.walkers.iter().any(|o| o.meets(&w, shows(flight))) {
                    self.walkers.push(w);
                    self.met += 1;
                    break;
                }
            }
        }
        self.tick = Some(last);
        // Those who are out of sight below go when they are due.
        self.walkers.retain(|w| {
            let below = !w.out && !upstairs && w.beats(now) > w.under;
            !(w.arrived(now) || below) || !w.out && shows(w.flight)
        });

        let far = sub(eye, floor.middle);
        if far[0] * far[0] + far[2] * far[2] > 90. * 90. || far[1] > 5. {
            return;
        }
        // From the platform one sees no further than up its stairs.
        let above = upstairs || (0..floor.stairs.len()).any(shows);
        if above {
            for (i, look) in &self.standing {
                let s = &floor.stands[*i];
                let stance = match s.deed {
                    Deed::Ticket | Deed::Adjust => act::pressing(look, now),
                    Deed::Read => act::looking_up(look, now),
                    Deed::Wait => act::standing(look, now, 0.),
                };
                show(look, Seen { stance, at: s.at, yaw: s.yaw });
            }
        }
        for w in &mut self.walkers {
            let (beats, all) = (w.beats(now), w.path.beats());
            let on: Walk = walk(&w.look.build, beats, &Marks::List(&w.path.marks), &|d| w.path.at(d));
            if !above && on.body.at[1] > floor.stairs[w.flight].under + 0.01 {
                continue;
            }
            let mut stance = act::strolling(&w.look, &on, now);
            let going = (beats / 0.7).min(all - beats).clamp(0., 1.);
            if going < 1. {
                stance = act::blend(&act::standing(&w.look, now, 0.), &stance, going);
            }
            let at = round(on.body.at, on.body.yaw, eye, &mut w.side);
            show(&w.look, Seen { stance, at, yaw: on.body.yaw });
        }
    }
    #[cfg(test)]
    pub fn count(&self) -> usize {
        self.walkers.len() + self.standing.len()
    }
}

/// The ways through every gate, for the test that walks them: distance along
/// the hall and to the right.
pub fn gate_lines(c: &Course, st: &Platform, hall: &Hall) -> Vec<[[f64; 2]; 4]> {
    let Some(places) = hall_places(c, st, hall) else { return vec![] };
    let [start, end] = gate_span(c, st, hall);
    let lane = end - WIDE / 2.;
    let [before, after] = [-1., 1.].map(|s| {
        // The nearest places on the line that everybody follows.
        let on = places.ways.iter().flat_map(|w| &w.line).filter(|p| (p[1] - lane).abs() < 1e-6 && s * (p[0] - places.gate) > 1.);
        on.map(|p| p[0]).min_by(|a, b| (a - places.gate).abs().total_cmp(&(b - places.gate).abs())).unwrap_or(places.gate + s * 3.)
    });
    let narrow = ((end - start - WIDE) / GATE).round().max(0.) as usize;
    (0..narrow).map(|i| start + (i as f64 + 0.5) * GATE).map(|x| [[before, lane], [places.gate - 1.1, x], [places.gate + 1.1, x], [after, lane]]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::hall_places;
    use crate::scene::passengers::look::look;
    use std::collections::HashMap;

    /// A hall like that of Bongeunsa on a straight line.
    fn floor() -> Floor {
        let (left, right, gate, y) = (-8.85, 12.71, 32.67, 6.62);
        let flights: Vec<_> = [-7.58, 11.44].map(|x| Flight { d: 24.07 - 34.5 * TREAD, x, width: 2.2, low: 32., count: 35. }).into();
        let hall = Hall { y, a: -29.07, gate, z: 50.17, left, right, flights, well: [18., 24.07], rear: Some([-24.07, -18.]), mouths: [-2.17, 6.03], ..Hall::default() }.above();
        let mut ways = vec![];
        for x in [-7.58, 11.44] {
            for start in [vec![[24.52, x], [26.62, x], [26.62, 3.14]], vec![[-24.52, x], [-26.62, x], [-26.62, 1.93], [26.62, 1.93], [26.62, 3.14]]] {
                for mouth in hall.mouths {
                    let out = [[gate - 0.9, 3.14], [gate + 0.9, 3.14], [47.02, 3.14], [47.02, mouth], [49.37, mouth]];
                    ways.push(hall_places::Way { line: start.iter().copied().chain(out).collect(), room: 0.3 });
                }
            }
        }
        let stand = |at: [f64; 2], to: [f64; 2], deed| hall_places::Stand { at, to, deed };
        let stands = vec![
            stand([35.67, -7.6], [35.67, -8.85], Deed::Ticket), stand([36.59, -7.6], [36.59, -8.85], Deed::Ticket),
            stand([30.77, -7.75], [30.77, -8.85], Deed::Adjust), stand([28.27, 11.21], [28.27, 12.71], Deed::Read),
            stand([49.07, 1.93], [32.67, 1.93], Deed::Wait), stand([35.27, 4.92], [32.67, 3.14], Deed::Wait),
        ];
        let places = Places { gate, stands, ways };
        // Away from the middle of its flight, along the platform.
        let onto = |foot: V3| {
            let dir = foot[2].signum();
            let mid = foot[0] - 2. * (foot[0] - 1.93).signum();
            vec![[foot[0], foot[1], foot[2] - dir * 1.1], [mid, foot[1], foot[2] - dir * 2.4], [mid, foot[1], foot[2] - dir * 7.5]]
        };
        Floor::plan(&hall, &places, [-3.06, 3.82], &|d, x, y| [x, y, -d], &onto).unwrap()
    }
    type Shown = HashMap<u64, (V3, f64, Stance, f64)>;
    fn live(g: &mut Gathering, eye: V3, now: f64, busy: f64) -> Shown {
        let mut out = Shown::new();
        g.live(eye, now, busy, 7, &mut |n| look(n, false), &mut |l, s| {
            assert!(out.insert(l.phase.to_bits(), (s.at, s.yaw, s.stance, l.build.height)).is_none(), "the same person twice");
        });
        out
    }
    fn hall() -> Gathering {
        Gathering { floor: Some(floor()), key: Some((0, 0.)), ..Gathering::default() }
    }
    /// From the far end of the hall, where one sees all of it but the stairs.
    const FAR: V3 = [-7.4, 8.3, -46.];

    #[test]
    fn nobody_in_a_hall_walks_into_another() {
        let (mut most, mut all, mut quiet) = (0, 0, 0);
        for busy in [0.1, 0.9] {
            let mut g = hall();
            for i in 0..600 * 4 {
                let seen: Vec<_> = live(&mut g, FAR, 100. + f64::from(i) / 4., busy).into_values().collect();
                assert!(g.count() <= MOST);
                most = most.max(seen.len());
                if busy > 0.5 { all += seen.len() } else { quiet += seen.len() }
                for (i, a) in seen.iter().enumerate() {
                    // Not even between two of the moments that are compared.
                    for b in &seen[..i] {
                        assert!(!near(a.0, b.0, 0.48), "{:?} and {:?}", a.0, b.0);
                    }
                }
            }
        }
        println!("at most {most}, {:.1} on average and {:.1} when quiet", all as f64 / 2400., quiet as f64 / 2400.);
        assert!(most > 12 && all > 2 * quiet, "{most} at most, {all} and {quiet}");
    }
    /// Nobody jumps, or comes and goes in front of the eye.
    #[test]
    fn people_in_a_hall_come_and_go_unseen() {
        // In the hall, at the head of a flight, and in front of its foot.
        for (name, eye) in [("hall", FAR), ("head", [11.44, 8.3, -25.5]), ("foot", [9.4, 2.7, -9.])] {
            let mut g = hall();
            let mut last = Shown::new();
            for i in 0..150 * 30 {
                let now = live(&mut g, eye, 100. + f64::from(i) / 30., 0.8);
                for (who, p) in &now {
                    match last.get(who) {
                        Some(old) => {
                            let speed = flat(p.0, old.0) * 30.;
                            assert!(speed < 3.2, "{name}: {speed} m/s at {:?}", p.0);
                            let hips = (p.0[1] + p.2.hips[1] - old.0[1] - old.2.hips[1]).abs();
                            assert!(hips < 0.10, "{name}: hips {hips} at {:?}", p.0);
                        }
                        None if i > 0 => unseen(name, p.0),
                        None => {}
                    }
                }
                last.iter().filter(|p| !now.contains_key(p.0)).for_each(|p| unseen(name, p.1.0));
                last = now;
            }
        }
    }
    /// The places where somebody may appear.
    fn unseen(from: &str, at: V3) {
        let street = at[2] < -51.5;
        let flight = |x: f64, s: f64| (at[0] - x).abs() < 1.2 && at[2] * s < 0. && at[1] < 6.62;
        let good = match from {
            // On the platform, below the floor.
            "hall" => at[1] < 2.,
            // Not on the flight one looks down.
            "head" => at[1] < 2. && !(at[0] > 5. && at[2] < 0.),
            // Behind the ceiling of the platform but for the feet, on another flight.
            _ => at[1] > 6.149 - RISER - 0.01 && !flight(11.44, 1.),
        };
        assert!(street || good, "{from}: at {at:?}");
    }
    #[test]
    fn there_is_a_step_on_every_tread() {
        let floor = floor();
        for lane in 0..floor.lanes.len() {
            for (gate, out) in [(0, true), (6, false), (3, true)] {
                let path = floor.path(lane, gate, out, 0.7, 0);
                let gaps: Vec<f64> = path.marks.windows(2).map(|w| w[1] - w[0]).collect();
                assert!(gaps.iter().all(|g| (0.05..0.85).contains(g)), "{gaps:?}");
                let rises: Vec<f64> = path.marks.windows(2).map(|w| path.height(w[1]) - path.height(w[0])).collect();
                // Between the platform and the hall, without those of the exits.
                let below = |w: &&[f64]| path.height(w[0]).min(path.height(w[1])) < 6.61 && path.height(w[0]) != path.height(w[1]);
                assert_eq!(path.marks.windows(2).filter(below).count(), 35, "{rises:?}");
                assert!(rises.iter().all(|r| r.abs() < RISER + 1e-6), "{rises:?}");
                // Through the middle of the gate.
                let at = path.marks.iter().map(|m| path.at(*m).at).find(|p| (p[2] + 32.67).abs() < 0.45).unwrap();
                let middle = if gate == 6 { 3.14 } else { -3.06 + (gate as f64 + 0.5) * GATE };
                assert!((at[0] - middle).abs() < 0.22, "{at:?} beside {middle}");
            }
        }
    }
    /// Somebody in the way is passed at arm's length.
    #[test]
    fn people_walk_round_the_player() {
        let mut g = hall();
        // In the middle of the way to the exits, stepping aside at times.
        let mut closest = f64::MAX;
        for i in 0..200 * 30 {
            let eye = [3.14 + 0.2 * (f64::from(i) / 450.).sin(), 8.3, -41.];
            for p in live(&mut g, eye, 100. + f64::from(i) / 30., 0.9).into_values() {
                closest = closest.min(flat(p.0, eye));
            }
        }
        println!("{closest:.2} m from the player");
        assert!(closest > 0.5, "{closest}");
    }
}
