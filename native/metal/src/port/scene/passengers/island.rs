//! Travellers on the islands for the trains out of town: platforms 7 and 8 of Cheongnyangni, where
//! those of the Jungang and Gangneung Lines call, and 6 to 9 of Yeongdeungpo with those of the
//! Gyeongbu Line. They come down from the station, wait at the edge or on a bench, let the others
//! off and get in. When the trains come is in the timetable. How many people there are,
//! how early they come and who has a case is an estimate.
//!
//! Somebody is added only if they can walk their whole way without meeting anybody else.
//!
//! Places on an island are given as the distance from the stop, towards Yongmun or Sindorim, and
//! that from the middle, towards platform 8 or, at Yeongdeungpo, 6 and 8.
use super::act;
use super::gait::{Marks, Route, Spot, walk};
use super::hall::{Seen, near, round};
use super::load;
use super::look::{Dice, Look};
use super::rig::{V3, heading, length, mix, sub};
use crate::course::Course;
use crate::geom::Vector3;
use crate::scene::boarding::Motion;
use crate::scene::cheongnyangni_yard::Yard;
use crate::scene::intercity::{Roads, gwangmyeong};
use crate::scene::yeongdeungpo::yeongdeungpo_layout;
use crate::seoul::intercity_schedule::{IntercityKind, Path, ROWS, intercity_paths, stands_at};
use crate::train::{express, intercity::IntercityKind as Stock};
use std::collections::{HashSet, VecDeque};

/// What differs between the islands.
#[derive(Debug)]
struct Site {
    station: &'static str,
    /// At Yeongdeungpo, the roads on both sides, counted from 0.
    roads: Option<[usize; 2]>,
    /// The floor over the rails.
    floor: f64,
    /// The pair of escalators or the stairs up from its foot. Up on the right and down on the left
    /// of somebody who looks up.
    foot: f64,
    run: f64,
    treads: usize,
    top: f64,
    /// Clear of the posts before them.
    clear: f64,
    /// Where people walk along, between those at the edge and the things in the middle.
    lane: f64,
    /// How far they stand from the edge, short of the tactile strip.
    back: f64,
    /// Doors out here are not used.
    ends: [f64; 2],
    benches: bool,
}
/// As in stations/cheongnyangni_mainline.rs.
const CHEONGNYANGNI: Site = Site {
    station: "K117",
    roads: None,
    floor: 0.55,
    foot: -7.8,
    run: 14.4,
    treads: 36,
    top: 7.62,
    clear: -10.7,
    lane: 1.92,
    back: 1.5,
    ends: [-150., 107.],
    benches: true,
};
/// As in yeongdeungpo.rs. The platforms begin 76 m before the stop, and railings stand at the
/// inner edges from 78 m after it on.
const fn yeongdeungpo(roads: [usize; 2]) -> Site {
    Site {
        station: "139",
        roads: Some(roads),
        floor: 0.5,
        foot: -30.155,
        run: 0.31 * 43.,
        treads: 43,
        top: 8.12,
        clear: -33.,
        lane: 1.75,
        back: 1.4,
        ends: [-72., 74.],
        benches: false,
    }
}
const COUNT: usize = 3;
static SITES: [Site; COUNT] = [CHEONGNYANGNI, yeongdeungpo([5, 6]), yeongdeungpo([7, 8])];
/// The columns with the benches at Cheongnyangni.
const COLUMNS: [f64; 2] = [9., 14.17];
/// Half of that island, and from the face of a platform at Yeongdeungpo to its road.
const HALF: f64 = 4.45;
const FACE: f64 = 1.73;
const RAMP: f64 = 0.55;
/// Between the middles of two people.
const APART: f64 = 0.56;
/// Everybody sets out on one of these moments.
const TICK: f64 = 0.5;
/// How long before the doors open the first ones come.
const EARLY: f64 = 14. * 60.;
/// The doors are open so long after the stop, and begin to shut so long before the start.
const OPEN: f64 = 3.6;
const SHUT: f64 = 5.;
/// Getting up from a bench.
const RISING: f64 = 1.4;
/// Further away nobody is told from a post.
const SEEN: f64 = 230.;
const MOST: usize = 60;

/// A door of a train at a stand: how far along, and the edges of its treads from the axis of the
/// road with their heights.
#[derive(Clone, Copy, Debug)]
struct Door {
    t: f64,
    /// Which way the saloon is.
    inward: f64,
    treads: [[f64; 2]; 3],
}
/// Of a train that has its middle at the stop and runs towards larger distances or, with -1, away
/// from them. There are no people for the KTX.
fn doors(kind: IntercityKind, forward: f64) -> Vec<Door> {
    let (stock, treads) = match kind {
        // The two folding steps of `eum.rs`, and the steps inside of `mugunghwa.rs`.
        IntercityKind::Eum => (Stock::Eum, [[1.79, 0.68], [1.60, 0.97], [1.42, 1.25]]),
        IntercityKind::Mugunghwa => (Stock::Mugunghwa, [[1.509, 0.763], [1.301, 0.979], [1.032, 1.195]]),
        IntercityKind::Itx => (Stock::Itx, [[1.565, 0.81], [1.375, 0.99], [1.185, 1.17]]),
        _ => return vec![],
    };
    let Some(rig) = express::rig(stock) else { return vec![] };
    let cars = rig.spec.cars;
    let half = cars.iter().map(|c| c.length()).sum::<f64>() / 2.;
    let mut out: Vec<Door> = vec![];
    for room in rig.rooms {
        let car = &cars[room.car];
        let before: f64 = cars[..room.car].iter().map(|c| c.length()).sum();
        // Only a vestibule is as wide as this.
        for floor in room.floors.iter().filter(|f| f.x[0] < -1.3) {
            let behind = (floor.z[0] + floor.z[1]) / 2. * if car.turned { -1. } else { 1. };
            let t = forward * (half - before - car.length() / 2. - behind);
            // The floor of a vestibule may be in two parts.
            if out.iter().all(|d| (d.t - t).abs() > 0.5) {
                out.push(Door { t, inward: (behind * forward).signum(), treads });
            }
        }
    }
    out
}

/// A place on a way, and the treads from there to the next: how far along each begins and how
/// high it is in the world.
struct Place {
    at: V3,
    treads: Vec<[f64; 2]>,
}
struct Way {
    route: Route,
    /// From where on the ground is so high, and how much it rises in a metre.
    levels: Vec<[f64; 3]>,
    marks: Vec<f64>,
}
impl Way {
    fn new(places: &[Place], step: f64) -> Self {
        let flat: Vec<V3> = places.iter().map(|p| [p.at[0], 0., p.at[2]]).collect();
        let (mut levels, mut marks) = (vec![], vec![0.]);
        // As many even steps as it takes.
        let even = |marks: &mut Vec<f64>, to: f64| {
            let from = marks[marks.len() - 1];
            if to - from > 0.08 {
                let n = ((to - from) / step - 0.15).ceil().max(1.);
                marks.extend((1..=n as usize).map(|k| from + (to - from) * k as f64 / n));
            }
        };
        let mut from = 0.;
        for (i, p) in places[..places.len() - 1].iter().enumerate() {
            let long = length(sub(flat[i + 1], flat[i]));
            if let Some(first) = p.treads.first() {
                even(&mut marks, from + first[0] * long - 0.14);
                for (k, [at, high]) in p.treads.iter().enumerate() {
                    let next = p.treads.get(k + 1).map_or(1., |t| t[0]);
                    levels.push([from + at * long, *high, 0.]);
                    marks.push(from + long * (at + next) / 2.);
                }
            } else if long > 0. {
                levels.push([from, p.at[1], (places[i + 1].at[1] - p.at[1]) / long]);
            }
            from += long;
        }
        even(&mut marks, from);
        levels.push([from, places[places.len() - 1].at[1], 0.]);
        Self { route: Route::new(flat), levels, marks }
    }
    fn at(&self, d: f64) -> Spot {
        let mut spot = self.route.at(d);
        let [from, high, slope] = self.levels[self.levels.partition_point(|l| l[0] <= d.max(0.)).max(1) - 1];
        spot.at[1] = high + (d.max(0.) - from).max(0.) * slope;
        spot
    }
    fn beats(&self) -> f64 {
        Marks::List(&self.marks).beats()
    }
}
/// A walk that sets out at a time.
struct Leg {
    way: Way,
    start: f64,
    /// Steps in a second.
    pace: f64,
    /// Where they are at each `TICK` since the start.
    trail: Vec<V3>,
    /// The side on which the player is passed, while that is near.
    side: Option<f64>,
}
impl Leg {
    fn new(way: Way, start: f64, l: &Look) -> Self {
        let pace = l.speed / act::step(l);
        let n = (way.beats() / pace / TICK).ceil() as usize;
        let trail = (0..=n).map(|k| way.at(Marks::List(&way.marks).body((k as f64 * TICK * pace).min(way.beats()))).at).collect();
        Self { way, start, pace, trail, side: None }
    }
    /// When it is over, on one of the moments.
    fn end(&self) -> f64 {
        self.start + (self.trail.len() - 1) as f64 * TICK
    }
    fn on(&self, time: f64) -> Option<V3> {
        let k = ((time - self.start) / TICK).round();
        if k < 0. { None } else { self.trail.get(k as usize).copied() }
    }
}
/// Where somebody waits.
#[derive(Clone, Copy, Debug)]
struct Rest {
    at: V3,
    yaw: f64,
    bench: bool,
}
struct Member {
    look: Look,
    /// From the escalator to where they wait. Whoever gets off has none.
    come: Option<(Leg, Rest)>,
    go: Leg,
}
impl Member {
    fn at(&self, time: f64) -> Option<V3> {
        if time >= self.go.start {
            return self.go.on(time);
        }
        let (leg, _) = self.come.as_ref()?;
        if time < leg.start { None } else { leg.on(time).or(leg.trail.last().copied()) }
    }
    /// When they are on their feet.
    fn walks(&self) -> impl Iterator<Item = [f64; 2]> + '_ {
        self.come.iter().map(|c| &c.0).chain([&self.go]).map(|l| [l.start, l.end()])
    }
    fn meets(&self, o: &Self) -> bool {
        let close = |[from, to]: [f64; 2]| {
            let n = ((to - from) / TICK).round() as usize;
            (0..n).any(|k| {
                let gap = |k: usize| {
                    let t = from + k as f64 * TICK;
                    Some(sub(self.at(t)?, o.at(t)?))
                };
                let (Some(a), Some(b)) = (gap(k), gap(k + 1)) else { return false };
                // They pass each other between two moments.
                let by = [b[0] - a[0], b[2] - a[2]];
                let q = -(a[0] * by[0] + a[2] * by[1]) / (by[0] * by[0] + by[1] * by[1]).max(1e-9);
                near(mix(a, b, q.clamp(0., 1.)), [0.; 3], APART)
            })
        };
        self.walks().chain(o.walks()).any(close)
    }
}

/// A train that calls here.
struct Service {
    path: Path,
    /// On which side of the island it stands.
    side: f64,
    doors: Vec<Door>,
    /// It ends or begins here.
    last: bool,
    first: bool,
}
/// An island on a course.
struct Ground {
    site: &'static Site,
    stop: f64,
    services: Vec<Service>,
}
/// The middle of the island and half of what lies between its two roads.
fn section(site: &Site, c: &Course, d: f64) -> Option<[f64; 2]> {
    let [a, b] = match site.roads {
        Some(roads) => {
            let all = yeongdeungpo_layout(c, c.nearest(d), d);
            roads.map(|i| all[i])
        }
        None => {
            let yard = Yard::new(c)?;
            [yard.axis(c, d, true, 0.)?, yard.axis(c, d, false, 0.)?]
        }
    };
    Some([(a + b) / 2., (a - b).abs() / 2.])
}
impl Ground {
    fn new(site: &'static Site, c: &Course) -> Option<Self> {
        // Cheongnyangni has its island only where the lines share one map.
        let there = if site.roads.is_some() { c.line.code.starts_with("K1") } else { Yard::new(c).is_some() };
        let stop = c.stations.iter().find(|s| there && s.stop.code == site.station)?.d;
        let [middle, _] = section(site, c, stop)?;
        let roads = Roads::new(c);
        let here = |at: f64| (at - stop).abs() < 1.;
        let services = intercity_paths(c, &ROWS, gwangmyeong(c)).into_iter().filter(|p| p.kind != IntercityKind::Cheongchun && !(p.beside && site.roads.is_none())).filter_map(|path| {
            let call = path.calls.iter().position(|q| !q.pass && here(q.at))?;
            // Yeongdeungpo has two islands, and one of a road the player is on is not drawn.
            let away = (roads.axis(c, &path, stop)? - middle) * c.dir;
            if away.abs() > 8. {
                return None;
            }
            let (last, first) = (path.calls[call..].iter().all(|q| here(q.at)), call == 0);
            let mut doors = doors(path.kind, path.forward * c.dir);
            doors.retain(|d| site.ends[0] < d.t && d.t < site.ends[1]);
            Some(Service { side: away.signum(), doors, last, first, path })
        });
        Some(Self { site, stop, services: services.collect() })
    }
    fn section(&self, c: &Course, t: f64) -> [f64; 2] {
        section(self.site, c, self.stop + t * c.dir).unwrap_or([0., HALF + FACE])
    }
    fn world(&self, c: &Course, t: f64, q: f64, y: f64) -> V3 {
        let d = self.stop + t * c.dir;
        let p = c.place(d, (self.section(c, t)[0] + q * c.dir) * c.layout_sign(d), y);
        [p.x, p.y, p.z]
    }
    /// From the middle of the island to the road on a side.
    fn road(&self, c: &Course, t: f64) -> f64 {
        self.section(c, t)[1]
    }
    /// From the middle to the edge.
    fn half(&self, c: &Course, t: f64) -> f64 {
        if self.site.roads.is_some() { self.road(c, t) - FACE } else { HALF }
    }
    /// Where people stand.
    fn edge(&self, c: &Course, t: f64) -> f64 {
        self.half(c, t) - self.site.back
    }
    /// Along straight lines, in pieces short enough for the bend of the island.
    fn way(&self, c: &Course, points: Vec<([f64; 3], Vec<[f64; 2]>)>, step: f64) -> Way {
        let mut out: Vec<Place> = vec![];
        for (i, ([t, q, y], treads)) in points.iter().enumerate() {
            let n = match points.get(i + 1) {
                Some((to, _)) if treads.is_empty() => ((to[0] - t).abs() / 8.).ceil().max(1.) as usize,
                _ => 1,
            };
            let to = points.get(i + 1).map_or([*t, *q, *y], |p| p.0);
            for k in 0..n {
                let part = k as f64 / n as f64;
                let at = self.world(c, t + (to[0] - t) * part, q + (to[1] - q) * part, *y);
                // Treads are given over the rails too.
                out.push(Place { at, treads: treads.iter().map(|[from, high]| [*from, high - y + at[1]]).collect() });
            }
        }
        Way::new(&out, step)
    }
    /// Down from the station, and up to it.
    fn ramp(&self, up: bool) -> Vec<([f64; 3], Vec<[f64; 2]>)> {
        let Site { floor, foot, run, treads, top, clear, .. } = *self.site;
        let n = treads as f64;
        let high = |j: usize| floor + (top - floor) * (j + 1) as f64 / n;
        if up {
            let steps = (0..treads).map(|j| [j as f64 / n, high(j)]).collect();
            vec![([clear, RAMP, floor], vec![]), ([foot, RAMP, floor], steps), ([foot + run, RAMP, top], vec![]), ([foot + run + 1.6, RAMP, top], vec![])]
        } else {
            let steps = (0..treads).rev().map(|j| [(treads - 1 - j) as f64 / n, high(j)]).collect();
            vec![([foot + run + 1.6, -RAMP, top], vec![]), ([foot + run, -RAMP, top], steps), ([foot, -RAMP, floor], vec![]), ([clear, -RAMP, floor], vec![])]
        }
    }
    /// From the station to a place, `aside` from the middle of the lane.
    fn come(&self, c: &Course, [t, q]: [f64; 2], aside: f64, step: f64) -> Way {
        let side = q.signum();
        let Site { floor, clear, .. } = *self.site;
        let mut points = self.ramp(false);
        let lane = side * (self.site.lane + aside);
        points.push(([clear - 1.1 - side * 0.4, lane, floor], vec![]));
        // Turning off the lane a little before the place.
        let before = t - (t - clear).signum() * 0.7;
        if (before - clear).abs() > 1.8 && (before - clear) * (t - clear) > 0. {
            points.push(([before, lane, floor], vec![]));
        }
        points.push(([t, q, floor], vec![]));
        self.way(c, points, step)
    }
    /// From the vestibule out to the platform.
    fn steps(&self, c: &Course, door: &Door, side: f64) -> Vec<([f64; 3], Vec<[f64; 2]>)> {
        let floor = self.site.floor;
        let road = self.road(c, door.t);
        let [low, _, high] = door.treads;
        let inside = high[1];
        // The low platform ends short of the car.
        let edge = road - self.half(c, door.t);
        let (inner, outer) = (0.62, edge.max(low[0]) + 0.26);
        let part = |x: f64| (x - inner) / (outer - inner);
        // The floor of the car ends at the edge of its tread, and so on.
        let treads = vec![[0., inside], [part(high[0]), door.treads[1][1]], [part(door.treads[1][0]), low[1]], [part(low[0].max(edge)), floor]];
        vec![
            ([door.t + door.inward * 2.2, side * road, inside], vec![]),
            ([door.t + door.inward * 0.5, side * road, inside], vec![]),
            ([door.t, side * (road - inner), inside], treads),
            ([door.t, side * (road - outer), floor], vec![]),
        ]
    }
    fn leave(&self, c: &Course, door: &Door, side: f64, aside: f64, step: f64) -> Way {
        let Site { floor, clear, lane, .. } = *self.site;
        let mut points = self.steps(c, door, side);
        points.push(([door.t, side * (self.edge(c, door.t) + 0.2), floor], vec![]));
        let lane = side * (lane + aside);
        let on = door.t - (door.t - clear).signum() * 0.9;
        points.push(([on, lane, floor], vec![]));
        points.push(([clear - 1.1 + side * 0.4, lane, floor], vec![]));
        points.extend(self.ramp(true));
        self.way(c, points, step)
    }
    fn board(&self, c: &Course, from: [f64; 2], door: &Door, side: f64, step: f64) -> Way {
        let floor = self.site.floor;
        let edge = self.edge(c, door.t);
        let mut points = vec![([from[0], from[1], floor], vec![])];
        if from[1].abs() < 1. {
            // From a bench over to the edge.
            points.push(([door.t + (from[0] - door.t).signum() * 0.5, side * (edge - 0.3), floor], vec![]));
        }
        points.push(([door.t, side * (edge + 0.55), floor], vec![]));
        let mut steps = self.steps(c, door, side);
        steps.reverse();
        // Treads belong to the place before them.
        let down = std::mem::take(&mut steps[1].1);
        let ends: Vec<f64> = down.iter().skip(1).map(|t| t[0]).chain([1.]).collect();
        steps[0].1 = down.iter().zip(ends).rev().map(|(t, end)| [1. - end, t[1]]).collect();
        points.extend(steps);
        self.way(c, points, step)
    }
}

/// Somebody to be added.
struct Wish {
    service: usize,
    /// From when to when their train stands here.
    stand: [f64; 2],
    door: usize,
    /// Which one at this door.
    nth: usize,
    off: bool,
}
#[derive(Default)]
struct Island {
    site: usize,
    /// The course it was last looked for on, and what was found there.
    ground: Option<((String, f64), Option<Ground>)>,
    members: Vec<Member>,
    wishes: VecDeque<Wish>,
    /// Trains whose people have been thought of.
    known: HashSet<(usize, i64)>,
    met: u32,
    last: Option<f64>,
}
impl Island {
    pub fn clear(&mut self) {
        let ground = self.ground.take();
        *self = Self { site: self.site, ground, ..Self::default() };
    }
    /// Everybody on the island. `person` gives the look of a number, `busy` is how full the trains
    /// are, from 0 to 1, and `service` the day of the timetable, if there is one.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self, s: &Motion, service: Option<Option<f64>>, eye: Vector3, busy: f64, seed: u32, person: &mut dyn FnMut(u32) -> Look,
        show: &mut dyn FnMut(&Look, Seen, bool),
    ) {
        let c = s.course;
        if self.ground.as_ref().is_none_or(|g| (&*g.0.0, g.0.1) != (&*c.line.code, c.dir)) {
            self.clear();
            self.ground = Some(((c.line.code.clone(), c.dir), Ground::new(&SITES[self.site], c)));
        }
        let Some((key, Some(ground))) = self.ground.take() else { return };
        // The trains are there while the player is so near (intercity.rs).
        let off = s.position - ground.stop;
        let eye = [eye.x, eye.y, eye.z];
        let away = || {
            let gap = sub(eye, ground.world(c, 0., 0., ground.site.floor));
            gap[0] * gap[0] + gap[2] * gap[2] > 400. * 400.
        };
        if off < -540. || off > 300. || away() {
            self.ground = Some((key, Some(ground)));
            self.clear();
            return;
        }
        self.live(c, &ground, service, s.clock, busy, u64::from(seed), person);
        for m in &mut self.members {
            let Some(at) = m.at(s.clock) else { continue };
            let gap = sub(eye, at);
            if gap[0] * gap[0] + gap[2] * gap[2] < SEEN * SEEN {
                m.show(s.clock, eye, show);
            }
        }
        self.ground = Some((key, Some(ground)));
    }
    #[allow(clippy::too_many_arguments)]
    fn live(&mut self, c: &Course, g: &Ground, service: Option<Option<f64>>, now: f64, busy: f64, seed: u64, person: &mut dyn FnMut(u32) -> Look) {
        // Time went back, or on without anybody here.
        if self.last.is_none_or(|t| now < t || now - t > 60.) {
            self.members.clear();
            self.wishes.clear();
            self.known.clear();
        }
        let fresh = self.known.is_empty() && self.members.is_empty();
        let due = fresh || self.last.is_none_or(|t| (t / 5.).floor() != (now / 5.).floor());
        self.last = Some(now);
        if due {
            let mut calls: Vec<(usize, [f64; 2])> = g.services.iter().enumerate().flat_map(|(i, s)| stands_at(&s.path, g.stop, service, now).into_iter().map(move |w| (i, w))).collect();
            calls.sort_by(|a, b| a.1[0].total_cmp(&b.1[0]));
            for (i, stand) in calls {
                if now > stand[1] + 90. || now < stand[0] + OPEN - EARLY || !self.known.insert((i, stand[0] as i64)) {
                    continue;
                }
                self.wishes.extend(wishes(&g.services[i], i, stand, busy, seed));
            }
        }
        self.members.retain(|m| now < m.go.end());
        // One at a time takes less than a frame.
        while let Some(w) = self.wishes.pop_front() {
            if self.members.len() < MOST {
                self.met += 1;
                // Nobody stands on two islands.
                let who = self.met * COUNT as u32 + self.site as u32;
                let mut look = person(who);
                let dice = Dice::new(seed ^ u64::from(who) << 32 ^ 0x15_1a4d);
                load::travel(&mut look, &dice);
                if let Some(m) = self.find(c, g, &w, &look, &dice).filter(|m| now < m.go.end()) {
                    // Nobody turns up in the middle of the platform.
                    if fresh || m.walks().next().is_some_and(|w| w[0] >= now) {
                        self.members.push(m);
                    }
                }
            }
            if !fresh {
                break;
            }
        }
    }
    /// A way for somebody that nobody else is on.
    fn find(&self, c: &Course, g: &Ground, w: &Wish, look: &Look, dice: &Dice) -> Option<Member> {
        let service = &g.services[w.service];
        let floor = g.site.floor;
        let (door, side, step) = (&service.doors[w.door], service.side, act::step(look));
        let tick = |t: f64| (t / TICK).ceil() * TICK;
        let [open, shut] = [w.stand[0] + OPEN, w.stand[1] - SHUT];
        let free = |m: &Member| !self.members.iter().any(|o| m.meets(o));
        if w.off {
            let start = tick(open + w.nth as f64 * 1.5);
            return (0..12).find_map(|k| {
                let way = g.leave(c, door, side, 0.24 * dice.next() - 0.12, step);
                let m = Member { look: look.clone(), come: None, go: Leg::new(way, start + k as f64 * TICK, look) };
                (free(&m) && m.go.start + 4. < shut).then_some(m)
            });
        }
        for k in 0..8 {
            // Beside the door, the first ones next to it. The others leave room to get off.
            let nth = (w.nth + k / 2) as f64;
            let away = if (w.nth + k) % 2 == 0 { 1. } else { -1. };
            let bench = g.site.benches && dice.next() < 0.3 && look.load.is_none_or(|l| !load::is_case(l.0));
            let (spot, rest) = if bench {
                let Some(t) = self.bench(g, c, door.t, dice) else { continue };
                let seat = g.world(c, t, 0., floor);
                ([t, side * act::RISE], Rest { at: seat, yaw: heading(sub(g.world(c, t, side, floor), seat)), bench })
            } else {
                let t = door.t + away * (1.05 + 0.86 * (nth / 2.).floor() + 0.1 * dice.next());
                let spot = [t, side * (g.edge(c, t) - 0.16 * dice.next())];
                let at = g.world(c, spot[0], spot[1], floor);
                let ahead = heading(sub(g.world(c, spot[0], spot[1] + side, floor), at));
                (spot, Rest { at, yaw: ahead + 0.5 * (dice.next() - 0.5), bench })
            };
            let mut way = g.come(c, spot, 0.24 * dice.next() - 0.12, step);
            way.route.last = Some(rest.yaw);
            let mut come = Leg::new(way, 0., look);
            let takes = come.end();
            // Most come in the last minutes, some while a train is still waiting to start.
            let latest = if service.first { shut - 45. } else { open - 20. };
            let there = latest - (latest - open + EARLY - takes - 5.).max(0.) * dice.next() * dice.next().sqrt();
            come.start = tick(there - takes);
            let mut m = Member { look: look.clone(), go: Leg::new(g.board(c, spot, door, side, step), 0., look), come: Some((come, rest)) };
            if let Some((come, rest)) = &m.come {
                m.go.way.route.first = Some(rest.yaw);
                m.go.start = tick((come.end() + 2. + if bench { 3. * RISING } else { 0. }).max(open + 1.));
            }
            // In turn, and before the doors shut.
            while m.go.start + 0.75 * (m.go.trail.len() - 1) as f64 * TICK < shut {
                if free(&m) {
                    return Some(m);
                }
                m.go.start += TICK;
            }
        }
        None
    }
    /// A free place on one of the benches near a door.
    fn bench(&self, g: &Ground, c: &Course, door: f64, dice: &Dice) -> Option<f64> {
        let k = ((door - COLUMNS[0] - 4.6) / COLUMNS[1]).round();
        // Every third column has a name board there (cheongnyangni_fittings.rs), and at the escalators there is none.
        let t = k * COLUMNS[1] + COLUMNS[0];
        if (k as i64).rem_euclid(3) == 0 || t > -12. && t < COLUMNS[0] {
            return None;
        }
        let t = t + 4.6 + [-0.58, 0., 0.58][dice.pick(3)];
        let seat = g.world(c, t, 0., g.site.floor);
        let taken = self.members.iter().filter_map(|m| m.come.as_ref()).any(|(_, r)| r.bench && near(r.at, seat, 0.5));
        (!taken).then_some(t)
    }
    #[cfg(test)]
    fn count(&self) -> usize {
        self.members.len()
    }
}
/// All of them.
pub struct Islands([Island; COUNT]);
impl Default for Islands {
    fn default() -> Self {
        Self(std::array::from_fn(|site| Island { site, ..Island::default() }))
    }
}
impl Islands {
    pub fn clear(&mut self) {
        self.0.iter_mut().for_each(Island::clear);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self, s: &Motion, service: Option<Option<f64>>, eye: Vector3, busy: f64, seed: u32, person: &mut dyn FnMut(u32) -> Look,
        show: &mut dyn FnMut(&Look, Seen, bool),
    ) {
        for island in &mut self.0 {
            island.update(s, service, eye, busy, seed, person, show);
        }
    }
}
/// Who gets off and on. Those who get off come first, for the others wait for them.
fn wishes(s: &Service, service: usize, stand: [f64; 2], busy: f64, seed: u64) -> Vec<Wish> {
    let dice = Dice::new(seed ^ (service as u64) << 24 ^ stand[0] as u64);
    let doors = s.doors.len();
    if doors == 0 {
        return vec![];
    }
    // The six doors of a KTX-Eum lead to a car each, the coaches have two.
    let cars = doors.min(6) as f64;
    let many = |share: f64, most: usize| ((cars * share * (0.45 + busy) * (0.8 + 0.4 * dice.next())).round() as usize).min(most * doors);
    let off = if s.first { 0 } else if s.last { many(3.4, 5) } else { many(1.3, 3) };
    let on = if s.last { 0 } else if s.first { many(2.6, 4) } else { many(1.9, 3) };
    let mut out = vec![];
    for (n, off) in [(off, true), (on, false)] {
        let from = dice.pick(doors);
        // A step without a factor in common with 6, 10 and 12 doors.
        out.extend((0..n).map(|i| Wish { service, stand, door: (from + i * 7) % doors, nth: i / doors, off }));
    }
    out
}
impl Member {
    fn show(&mut self, now: f64, eye: V3, show: &mut dyn FnMut(&Look, Seen, bool)) {
        let l = &self.look;
        let leg = match &mut self.come {
            Some((leg, rest)) if now < self.go.start => {
                let arrived = leg.start + leg.way.beats() / leg.pace;
                if now >= arrived {
                    if !rest.bench {
                        return show(l, Seen { stance: act::standing(l, now, 0.), at: rest.at, yaw: rest.yaw }, false);
                    }
                    let up = (1. - (now - arrived) / RISING).max(1. - (self.go.start - now) / RISING);
                    let lap = l.bag.is_some();
                    let (stance, lap) = if up > 0. { (act::rising(l, now, up.min(1.)), false) } else { (act::seated(l, now, lap), lap) };
                    return show(l, Seen { stance, at: rest.at, yaw: rest.yaw }, lap);
                }
                leg
            }
            _ => &mut self.go,
        };
        let all = leg.way.beats();
        let beats = ((now - leg.start) * leg.pace).clamp(0., all);
        let on = walk(&l.build, beats, &Marks::List(&leg.way.marks), &|d| leg.way.at(d));
        let mut stance = act::strolling(l, &on, now);
        let going = (beats / 0.7).min(all - beats).clamp(0., 1.);
        if going < 1. {
            stance = act::blend(&act::standing(l, now, 0.), &stance, going);
        }
        let at = round(on.body.at, on.body.yaw, eye, &mut leg.side);
        show(l, Seen { stance, at, yaw: on.body.yaw }, false);
    }
}

#[cfg(test)]
mod tests;
