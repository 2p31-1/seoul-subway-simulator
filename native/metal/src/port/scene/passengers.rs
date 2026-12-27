//! The people on the train and those who board and leave it. When and where
//! comes from src/scene/passengers.ts, the bodies and what they do from the
//! modules here.
mod act;
mod cast;
#[cfg(test)]
mod commuter;
mod crowd;
mod faces;
mod figure;
mod gait;
mod ground;
pub mod glow;
mod hall;
mod hand;
mod fringe;
mod hats;
mod island;
mod laps;
mod light;
mod load;
mod look;
pub mod others;
mod portrait;
mod rig;
pub mod settled;
#[allow(dead_code)]
#[path = "props/people/portrait.rs"]
mod shapes;
mod surface_detail;
#[allow(dead_code)]
#[path = "props/people/cc0.rs"]
mod tailored;
mod thin;
mod trip;
mod wardrobe;
pub use act::{seated, standing, step, strolling};
pub use cast::{Cast, Lamps};
#[cfg(test)]
pub use commuter::commuter;
pub use gait::{Marks, Spot, walk};
pub use hall::gate_lines;
pub use look::{Habit, Look, look};
pub use wardrobe::Piece;

use super::boarding::{Alighting, Boarding, Motion, Phase, Pose, Rider, SeatedRider, Walker, platform_lane, terminal_queue};
use super::way::platform_road;
use super::concourse::station_hall;
use super::platform_access::platform_exits;
use crate::course::Platform;
use crate::geom::{Matrix4, Sphere, Vector3, v3};
use crate::js::{hypot, round};
use crate::material::Surfaces;
use crate::model::{ModelId, SceneSink};
use crate::simulation::ARRIVAL_WINDOW;
use crate::train::airport_interior::AIRPORT_BENCH;
use crate::train::express_interior::{PLACES, ROWS, row, rows};
use crate::train::line5::line_five_bench;
use crate::train::saloon_profile::{
    SeatKind, has_long_bench, light_rail_profile, moulded_seat, saloon_profile, seat_kind,
};
use crate::train::shell::car_space;
use crate::train::straps::straps;
use crate::train::fleet::{TrainSpec, door_of, is_turned};
use crate::train::seated_load::{Person, Stock, priority_plan, seat_density, seat_plan};
use crowd::Crowd;
use gait::Route;
#[cfg(test)]
use rig::ease;
use rig::{Stance, V3};
use std::collections::HashMap;
use std::f64::consts::PI;
use trip::{Outside, Trip, along};

/// One car of the player's train.
#[derive(Clone, Copy)]
pub struct Carriage {
    pub world: Matrix4,
    /// Heading, the y of its rotation.
    pub yaw: f64,
}
impl Carriage {
    fn to_world(&self, x: f64, y: f64, z: f64) -> V3 {
        let v = *v3(x, y, z).apply_matrix4(self.world);
        [v.x, v.y, v.z]
    }
}
/// Where somebody in the car stands by a door: across and along the car,
/// which way they face there, and the strap they hold, in their own space.
#[derive(Clone, Copy)]
struct Post {
    x: f64,
    z: f64,
    yaw: f64,
    strap: Option<V3>,
}
impl Post {
    /// Beside the door at `dz`, 1 or -1 `away` from it along the car, below one of the `straps` over the bench on
    /// the side they face if there is one within reach.
    fn new(r: &Rider, l: &Look, straps: &[V3], floor: f64, dz: f64, away: f64) -> Self {
        let side = if r.id % 2 == 1 { 1. } else { -1. };
        let free = Self { x: 0.03, z: dz + away * 0.74, yaw: side * 1.4, strap: None };
        if !act::holds_on(l) {
            return free;
        }
        // Facing a side, the left is towards the front on the right one.
        let below = straps.iter().filter(|s| s[0] * side > 0.).filter_map(|s| {
            let [left, ahead] = act::below(l, s[1] - floor)?;
            let at = [s[0] - side * ahead, s[2] + side * left];
            Some((at, [left, s[1] - floor, ahead], (at[1] - dz - away * 0.62).abs()))
        });
        match below.min_by(|a, b| a.2.total_cmp(&b.2)) {
            Some(([x, z], bar, off)) if off < 0.22 => Self { x, z, yaw: side * PI / 2., strap: Some(bar) },
            _ => free,
        }
    }
    fn stance(&self, l: &Look, now: f64, ride: f64) -> Stance {
        match self.strap {
            Some(bar) => act::strapped(l, now, ride, bar),
            None => act::standing(l, now, ride),
        }
    }
}
/// The straps of a car in the space its riders are placed in.
fn straps_of(spec: &TrainSpec, car: usize, rear: bool) -> Vec<V3> {
    let turned = if rear { -1. } else { 1. };
    straps(spec, &car_space(spec, car == 0 || rear)).into_iter().map(|[x, y, z]| [turned * x, y, turned * z]).collect()
}
/// The parts of `Train` that carry the riders.
#[derive(Clone, Copy)]
pub struct Coaches<'a> {
    pub cars: &'a [Carriage],
    /// Of a leading car.
    pub doors: &'a [f64],
    pub width: f64,
    pub floor: f64,
    pub length: f64,
    /// How bright the lamps are, 0 to 1.
    pub power: f64,
    /// Over the platform, and how far they are switched on.
    pub fittings: Option<(&'a glow::Fittings, f64)>,
}
impl Coaches<'_> {
    /// How the lamps of the cars fall on somebody `at` a place in the world,
    /// facing `yaw`. Whoever steps out leaves their light within the doorway.
    fn lamps(&self, at: V3, yaw: f64) -> Lamps {
        /// From the inner face of the doors to where nothing of it is left.
        const DOORWAY: [f64; 2] = [0.30, 0.25];
        let half = self.width / 2.;
        self.cars
            .iter()
            .find_map(|car| {
                let o = car.world.elements;
                let gap = rig::sub(at, [o[12], o[13], o[14]]);
                // Near enough for a car on a curve or a slope.
                let on = |k: usize| (0..3).map(|i| gap[i] * o[4 * k + i]).sum::<f64>();
                let [x, y, z] = [on(0), on(1), on(2)];
                if z.abs() > self.length / 2. || (y - self.floor).abs() > 0.6 || x.abs() > half + DOORWAY[1] {
                    return None;
                }
                let inside = 1. - ((x.abs() - half + DOORWAY[0]) / (DOORWAY[0] + DOORWAY[1])).clamp(0., 1.);
                Some(Lamps { inside, x, yaw: yaw - car.yaw, power: self.power, ..Lamps::default() })
            })
            .unwrap_or_default()
    }
    /// The same with the light of the fittings over the platform.
    fn light(&self, at: V3, yaw: f64) -> Lamps {
        let glow = self.fittings.map_or(glow::Glow::default(), |(f, lit)| f.on(at, lit));
        Lamps { glow, ..self.lamps(at, yaw) }
    }
    /// The middle of a door in the space of its carriage.
    fn door(&self, coach: usize, k: usize) -> f64 {
        door_of(self.doors, is_turned(coach, self.cars.len()), k)
    }
}

/// The car the player is in or one next to it, as seen from the former.
struct Neighbour {
    coach: usize,
    /// From its space to that of the player's car, and by how much it is turned there.
    across: Matrix4,
    yaw: f64,
}
impl Neighbour {
    fn new(cars: &[Carriage], car: usize, coach: usize) -> Self {
        let mut across = *cars[car].world.clone().invert();
        across.multiply(cars[coach].world);
        Self { coach, across, yaw: cars[coach].yaw - cars[car].yaw }
    }
    /// The car itself and those at its ends.
    fn all(cars: &[Carriage], car: usize) -> Vec<Self> {
        (car.saturating_sub(1)..cars.len().min(car + 2)).map(|coach| Self::new(cars, car, coach)).collect()
    }
}
/// Whether `eye` in a car may see somebody `at` a place in the next one through
/// the end between them.
fn through_the_end(eye: V3, at: V3, length: f64) -> bool {
    /// Half the widest way through, 0.556 m, and some more.
    const OPEN: f64 = 0.8;
    /// How far feet and elbows reach from the hips.
    const LIMBS: f64 = 0.65;
    let wall = at[2].signum() * length / 2.;
    let part = ((wall - eye[2]) / (at[2] - eye[2])).clamp(0., 1.);
    (eye[0] + (at[0] - eye[0]) * part).abs() < OPEN + LIMBS * part
}

/// From outside people are seen in the cars within so many metres.
const SEEN: f64 = 100.;
/// Those further off than the next car are looked after so often, in seconds.
const NOW_AND_THEN: f64 = 0.2;
/// When the cars further off were last looked after, and which those are.
#[derive(Clone, PartialEq)]
struct Beyond {
    since: f64,
    movement: i64,
    /// In the space of this one.
    car: usize,
    coaches: Vec<usize>,
}

/// Seconds `Boarding` gives somebody to leave through a door.
const LEAVE: f64 = 2.4;
/// From the wall to the hips of somebody on a bench.
const BENCH: f64 = 0.398;
fn senior(r: &Rider) -> bool {
    r.id >= 8
}

/// Some who sit side by side know each other.
fn in_talk(seated: &[SeatedRider], crowd: u32) -> HashMap<u32, f64> {
    let mut out = HashMap::new();
    let mut list: Vec<&SeatedRider> = seated.iter().collect();
    list.sort_by(|a, b| a.side.total_cmp(&b.side).then(a.z.total_cmp(&b.z)));
    let mut rest = &list[..];
    while let [a, b, ..] = rest {
        let close = a.side == b.side && b.z - a.z < 0.6 && senior(&a.rider) == senior(&b.rider);
        // Where the second one is from the first, 1 for the left.
        let to = match (a.row, b.row) {
            (Some([x, end]), Some([next, _])) => ((next - x) * end).signum(),
            _ => a.side,
        };
        let talk = close && look::Dice::new((a.rider.who + crowd) as u64 ^ 0x7a1c).next() < 0.13;
        if talk {
            out.insert(a.rider.who, to);
            out.insert(b.rider.who, -to);
        }
        rest = &rest[if talk { 2 } else { 1 }..];
    }
    out
}

/// What decides who sits where.
#[derive(Clone, Copy, PartialEq)]
struct Seating {
    car: usize,
    density: f64,
}
/// Nothing moves while this stays the same.
#[derive(Clone, Copy, PartialEq)]
struct Moment {
    now: f64,
    car: usize,
    movement: i64,
    enabled: bool,
    power: f64,
    lit: f64,
    eye: [f64; 3],
}

pub struct Passengers {
    /// In the car and in those next to it, in the space of the car.
    aboard: Cast,
    /// In the cars further off, as seen from outside, in the space of one.
    beyond: Cast,
    looked: Option<Beyond>,
    /// The car whose space the others are in: that of the player, or the one
    /// next to an eye outside.
    car: usize,
    /// Between the car and the platform exits, in the world.
    afoot: Cast,
    /// Who has each of the numbers below on this trip.
    crowd: Crowd,
    /// Ways of those walking, by who they are, and whether they still are.
    trips: HashMap<u32, (Trip, bool)>,
    /// In the ticket hall of the station.
    gathering: hall::Gathering,
    /// At the platforms of the trains out of town at Cheongnyangni.
    island: island::Island,
    /// The day of the timetable, if there is one.
    service: Option<Option<f64>>,
    boarding: Boarding,
    /// In the same cars.
    seats: Vec<(Seating, Vec<SeatedRider>)>,
    /// Of every car.
    straps: Vec<Vec<V3>>,
    /// Those who talk with the one beside them, and on which side that is.
    talking: HashMap<u32, f64>,
    /// Riders on their way off at the terminal, by car in order of visit.
    unloading: Vec<(usize, Vec<Alighting>)>,
    seat_load: Option<f64>,
    load_time: f64,
    last: Option<Moment>,
    changed: bool,
    /// The same for those further off.
    renewed: bool,
}
impl Default for Passengers {
    fn default() -> Self {
        Self {
            aboard: Cast::new(false),
            beyond: Cast::new(false),
            looked: None,
            car: 0,
            afoot: Cast::new(true),
            crowd: Crowd::default(),
            trips: HashMap::new(),
            gathering: hall::Gathering::default(),
            island: island::Island::default(),
            service: None,
            boarding: Boarding::default(),
            seats: Vec::new(),
            straps: Vec::new(),
            talking: HashMap::new(),
            unloading: Vec::new(),
            seat_load: None,
            load_time: 0.,
            last: None,
            changed: false,
            renewed: false,
        }
    }
}
/// Everything needed to put somebody on foot in the scene.
struct Street<'a> {
    cast: &'a mut Cast,
    coaches: &'a Coaches<'a>,
    /// What the lamps of the platform far from the eye leave dark.
    fill: surface_detail::PlatformFill,
    trips: &'a mut HashMap<u32, (Trip, bool)>,
    eye: V3,
    /// Nobody walks through the player in the car.
    inside: bool,
    now: f64,
}
impl Street<'_> {
    fn put(&mut self, l: &Look, s: &Stance, at: V3, yaw: f64, clear: f64) {
        self.rest(l, s, at, yaw, clear, false);
    }
    /// `lap` as for `Cast::add`.
    fn rest(&mut self, l: &Look, s: &Stance, at: V3, yaw: f64, clear: f64, lap: bool) {
        let gap = rig::sub(at, self.eye);
        if self.inside && (gap[0] * gap[0] + gap[2] * gap[2]).sqrt() < clear {
            return;
        }
        let far = rig::length(rig::add(gap, [0., 1., 0.]));
        let base = self.cast.base().elements;
        self.cast.add(l, s, rig::sub(at, [base[12], base[13], base[14]]), yaw, far, lap, self.fill.light(self.coaches.light(at, yaw), at, self.eye));
    }
    fn trip(&mut self, who: u32, make: impl FnOnce() -> Trip) -> &Trip {
        let entry = self.trips.entry(who).or_insert_with(|| (make(), true));
        entry.1 = true;
        &entry.0
    }
    /// Somebody after so many steps, standing at either end.
    fn stroll(&mut self, l: &Look, w: &gait::Walk, beats: f64, all: f64, clear: f64) {
        let mut s = strolling(l, w, self.now);
        let going = (beats / 0.7).min(all - beats).clamp(0., 1.);
        if going < 1. {
            s = act::blend(&act::standing(l, self.now, 0.), &s, going);
        }
        self.put(l, &s, w.body.at, w.body.yaw, clear);
    }
}
impl Passengers {
    /// The material all people share.
    pub fn set_material(kit: &Surfaces) {
        cast::set_material(kit);
    }
    /// Builds every mesh ahead of time, for a worker thread.
    pub fn prepare() {
        Cast::prepare();
    }
    /// Hands everybody to the renderer.
    pub fn sync(&mut self, t: &Coaches, sink: &mut dyn SceneSink) {
        let world = |car: usize| t.cars[car.min(t.cars.len() - 1)].world;
        self.aboard.carry(world(self.car));
        self.beyond.carry(world(self.looked.as_ref().map_or(self.car, |b| b.car)));
        if std::mem::take(&mut self.renewed) {
            self.beyond.sync(sink);
        }
        self.beyond.place(sink);
        if std::mem::take(&mut self.changed) {
            self.aboard.sync(sink);
            self.afoot.sync(sink);
            self.afoot.place(sink);
        }
        self.aboard.place(sink);
    }
    /// Where people sit and stand in the car and those next to it, as x and z
    /// in its space.
    pub fn places(&self) -> Vec<[f64; 2]> {
        self.aboard.places().map(|at| [at[0], at[2]]).collect()
    }
    /// The models of those in the car. Whoever hides the train has to hide
    /// them too, as the web does for the reflections of a station.
    pub fn aboard(&self) -> impl Iterator<Item = ModelId> {
        self.aboard.models().chain(self.beyond.models())
    }
    /// The height of the view, in degrees: people seen through a long lens
    /// are drawn as finely as if they were near.
    pub fn look_through(&mut self, fov: f64) {
        if self.aboard.look_through(fov) | self.beyond.look_through(fov) | self.afoot.look_through(fov) {
            self.last = None;
            self.looked = None;
        }
    }
    pub fn dispose(&mut self, sink: &mut dyn SceneSink) {
        self.aboard.dispose(sink);
        self.beyond.dispose(sink);
        self.afoot.dispose(sink);
    }
    /// Which day of the timetable it is, if the train runs to one.
    pub fn keep_to(&mut self, service: Option<Option<f64>>) {
        self.service = service;
    }
    /// `car` is that of the player, if there is one in the train.
    pub fn update(&mut self, t: &Coaches, s: &Motion, car: usize, eye: Vector3, enabled: bool, end_time: f64) {
        let c = s.course;
        let st = c.nearest(s.position);
        let hour = s.clock / 3600.;
        // The Seoul express bypasses all nine Guro platform faces.
        let bypass = st.stop.code == "141" && c.track.han.as_ref().is_some_and(|h| h.road == "main") || st.absent;
        let near = !bypass && (st.d - s.position).abs() < st.half + c.half_train + 85.;
        // Door positions follow the actual stop, including short stops and overruns.
        let aligned = s.current == st.index && (s.position - st.d).abs() <= ARRIVAL_WINDOW && s.speed == 0.;
        let marker = if aligned { s.position } else { st.d };
        let terminal = aligned && s.phase == Phase::End && s.doors == 1. && s.last == st.index;
        let stop = &c.stations[if s.phase == Phase::Driving { s.target } else { s.current }].stop;
        let load = seat_density(hour, &stop.name, stop.transfers.as_ref().map_or(0, Vec::len) as f64);
        if self.seat_load.is_none() || s.elapsed < self.load_time {
            // Another trip, with other people.
            let start = ((s.clock - s.elapsed) / 60.).round() as i64;
            self.crowd = Crowd::new(&c.line.code, [c.dir as i64, s.current as i64, start]);
            self.seats.clear();
            self.straps.clear();
            self.trips.clear();
            self.gathering.clear();
            self.island.clear();
            self.last = None;
        }
        let change = (s.elapsed - self.load_time).max(0.) * 0.068;
        self.load_time = s.elapsed;
        let density = match self.seat_load {
            None => load,
            Some(old) => (old + change).min((old - change).max(load)),
        };
        self.seat_load = Some(density);
        self.boarding.go_round(c, st);
        let movement = self.boarding.update(s, st, t.cars.len() * t.doors.len(), load, end_time);
        if c.line.train.code == "KeX"
            && let Some(door) = self.boarding.doors.last_mut()
        {
            // Only luggage goes through this one.
            (door.aboard, door.entering, door.waiting, door.leaving) = (None, None, None, false);
        }
        let now = s.elapsed + end_time;
        // How far the eye is from the middle of a car, and whether it is in it.
        let gap = |i: usize| eye.distance_to(*Vector3::default().set_from_matrix_position(t.cars[i].world));
        let local_to = |i: usize| *eye.clone().apply_matrix4(*t.cars[i].world.clone().invert());
        let within = |p: &Vector3| p.x.abs() < t.width / 2. && p.z.abs() < t.length / 2.;
        let car = if within(&local_to(car)) { car } else { (0..t.cars.len()).min_by(|&a, &b| gap(a).total_cmp(&gap(b))).unwrap_or(car) };
        self.car = car;
        let moment = Moment { now, car, movement, enabled, power: t.power, lit: t.fittings.map_or(0., |f| f.1), eye: [eye.x, eye.y, eye.z] };
        if self.last == Some(moment) {
            return;
        }
        self.last = Some(moment);
        self.changed = true;
        let half = v3(t.width / 2., 1.5, t.length / 2.);
        self.aboard.bounds(Sphere::new(v3(0., t.floor + 1., 0.), half.length() + t.length));
        self.aboard.begin(t.cars[car].world);
        self.afoot.begin(Cast::around(eye));
        if !enabled {
            self.trips.clear();
            self.renewed = self.looked.take().is_some();
            self.beyond.begin(t.cars[car].world);
            return;
        }
        self.trips.values_mut().for_each(|t| t.1 = false);

        let local = local_to(car);
        let inside = within(&local);
        let near_by = Neighbour::all(t.cars, car);
        let far_off: Vec<usize> = (0..t.cars.len()).filter(|i| !inside && i.abs_diff(car) > 1 && gap(*i) < SEEN).collect();
        let rear = |coach: usize| coach > 0 && coach == t.cars.len() - 1;
        let seating = |coach: usize| Seating { car: coach, density: round(density * 1000.) };
        // Those further off come last.
        let coaches = || near_by.iter().map(|n| n.coach).chain(far_off.iter().copied());
        if !self.seats.iter().map(|s| s.0).eq(coaches().map(seating)) {
            self.seats = coaches().map(|i| (seating(i), seat_riders(&s.course.line.train, i, rear(i), density))).collect();
            self.talking = self.seats.iter().flat_map(|s| in_talk(&s.1, self.crowd.seed())).collect();
            // Who they are must not depend on whom one sees first.
            for r in self.seats.iter().flat_map(|s| &s.1) {
                self.crowd.person(r.rider.who, senior(&r.rider), t.doors.len());
            }
        }
        if self.straps.is_empty() {
            self.straps = (0..t.cars.len()).map(|coach| straps_of(&s.course.line.train, coach, rear(coach))).collect();
        }
        // How much the floor shakes under those standing.
        let ride = (s.speed.abs() / 14.).min(1.);
        let aboard = &mut self.aboard;
        // In the car, unless the player is in the same place, or in the next
        // one if they can be seen there.
        let mut carry = |coach: usize, at: V3, yaw: f64, clear: f64, pose: &dyn Fn() -> (Look, Stance, bool)| {
            let Some(n) = near_by.iter().find(|n| n.coach == coach) else { return };
            let own = coach == car;
            let (at, yaw) = if own {
                (at, yaw)
            } else {
                let v = *v3(at[0], at[1], at[2]).apply_matrix4(n.across);
                ([v.x, v.y, v.z], yaw + n.yaw)
            };
            let eye = [local.x, local.y, local.z];
            if inside && !own && !through_the_end(eye, at, t.length) {
                return;
            }
            let gap = rig::sub(at, eye);
            if !inside || !own || (gap[0] * gap[0] + gap[2] * gap[2]).sqrt() > clear {
                let (l, s, lap) = pose();
                aboard.add(&l, &s, at, yaw, rig::length(rig::add(gap, [0., 1., 0.])), lap, Lamps { inside: 1., x: at[0], yaw, power: t.power, ..Lamps::default() });
            }
        };
        let crowd = std::cell::RefCell::new(&mut self.crowd);
        let known = |r: &Rider| crowd.borrow_mut().person(r.who, senior(r), t.doors.len());
        // Across the car, and which way somebody there faces.
        let place_of = |r: &SeatedRider| seat_place(r, t.width);
        let mut sit = |coach: usize, r: &SeatedRider| {
            let (x, yaw) = place_of(r);
            carry(coach, [x, t.floor, r.z], yaw, 0.62, &|| {
                let l = known(&r.rider);
                let lap = l.bag.is_some();
                let pose = match self.talking.get(&r.rider.who) {
                    Some(to) => act::chatting(&Look { habit: Habit::Idle, ..l.clone() }, now, lap, *to),
                    None => act::seated(&l, now, lap),
                };
                (l, pose, lap)
            });
        };
        let sign = c.door_side(st);
        let access = platform_exits(c, st);
        let ground = |p: &Pose| {
            let at = c.place(p.d, p.x, p.y);
            Spot { at: [at.x, at.y, at.z], yaw: at.yaw + p.yaw }
        };
        let platform = t.floor - 0.026;
        let place = |d: f64, x: f64| {
            let p = c.place(d, x, platform);
            [p.x, p.y, p.z]
        };
        let mut street = Street {
            cast: &mut self.afoot,
            coaches: t,
            // The lamps of a platform in a tunnel are on day and night.
            fill: surface_detail::PlatformFill::new(c, st, true),
            trips: &mut self.trips,
            eye: [eye.x, eye.y, eye.z],
            inside,
            now,
        };
        // Chainage of a door while the train stands at its marker.
        let chainage = |coach: usize, dz: f64| c.shift(c.car(marker, coach as f64), -dz);

        let close_by = &self.seats[..near_by.len()];
        if !terminal {
            // A car already emptied at the terminal stays empty.
            for (seating, seated) in close_by.iter().filter(|s| !self.unloading.iter().any(|u| u.0 == s.0.car)) {
                seated.iter().for_each(|r| sit(seating.car, r));
            }
        } else {
            for (seating, seated) in close_by {
                if !self.unloading.iter().any(|u| u.0 == seating.car) {
                    let doors: Vec<f64> = (0..t.doors.len()).map(|k| t.door(seating.car, k)).collect();
                    self.unloading.push((seating.car, terminal_queue(seated, &doors)));
                }
            }
            for (coach, queue) in &mut self.unloading {
                let coach = *coach;
                for q in queue.iter_mut().filter(|q| !q.done) {
                    let (r, age) = (q.rider, end_time - q.start);
                    if age <= 0. {
                        sit(coach, &r);
                        continue;
                    }
                    let l = known(&r.rider);
                    let body = &t.cars[coach];
                    let (seat, yaw) = place_of(&r);
                    let facing = body.yaw + yaw;
                    if age < q.rise {
                        let at = body.to_world(seat, t.floor, r.z);
                        street.put(&l, &act::rising(&l, now, age / q.rise), at, facing, 0.48);
                        continue;
                    }
                    let dz = t.door(coach, q.door);
                    let d = chainage(coach, dz);
                    let x = sign * platform_lane(&access, st.edge, r.rider.id);
                    let lasts = q.at_door - q.start - q.rise + x.abs() / q.pace;
                    // From here on one of the walkers, who are drawn below.
                    if age - q.rise >= lasts {
                        q.done = true;
                        self.boarding.walkers.push(Walker {
                            station: st.index,
                            offset: marker - st.d,
                            door: coach * t.doors.len() + q.door,
                            rider: r.rider,
                            start: now - (age - q.rise - lasts),
                        });
                        continue;
                    }
                    let trip = street.trip(r.rider.who, || {
                        let aisle = r.side * if r.row.is_some() { 0.1 } else { 0.2 };
                        // Up from the seat, straight ahead.
                        let up = [seat + yaw.sin() * act::RISE, r.z + yaw.cos() * act::RISE];
                        let near = dz - (dz - r.z).clamp(-0.4, 0.4);
                        let mut points = vec![
                            body.to_world(up[0], t.floor, up[1]),
                            // Between the rows there is only one way out.
                            body.to_world(aisle, t.floor, if r.row.is_some() { up[1] } else { r.z + (dz - r.z).clamp(-0.5, 0.5) }),
                        ];
                        if (dz - r.z).abs() > 0.9 {
                            points.push(body.to_world(aisle, t.floor, near));
                        }
                        points.extend([body.to_world(sign * t.width / 2., t.floor, dz), place(d, x)]);
                        let mut way = Route::new(points);
                        way.first = Some(facing);
                        let mut trip = Trip::outside(way, act::step(&l), &access, Outside { d, x, id: r.rider.id });
                        trip.handed = trip.lead();
                        trip
                    });
                    // As fast as it takes to be there in time.
                    let pace = trip.lead() / along(1., lasts);
                    let beats = trip.after(along(pace, age - q.rise));
                    let all = trip.beats();
                    let w = trip.walk(&l.build, beats, &access, &ground);
                    street.stroll(&l, &w, beats, all, 0.48);
                }
            }
        }
        let last_door = self.boarding.doors.len().max(1) - 1;
        // Where a door is in its car, and on which side of it one stands:
        // towards the end of the car, but the wall of a cab is close to the
        // first and the last door of the train.
        let doorway = |i: usize| {
            let dz = t.door(i / t.doors.len(), i % t.doors.len());
            (dz, if (dz < 0.) == (i == 0 || i == last_door) { 1. } else { -1. })
        };
        for (i, d) in self.boarding.doors.iter().enumerate() {
            let coach = i / t.doors.len();
            let (dz, away) = doorway(i);
            let (body, distance) = (&t.cars[coach], chainage(coach, dz));
            let post = |r: &Rider, l: &Look| Post::new(r, l, &self.straps[coach], t.floor, dz, away);
            let mut stand = |r: &Rider| {
                if coach.abs_diff(car) > 1 {
                    return;
                }
                let l = known(r);
                let post = post(r, &l);
                carry(coach, [post.x, t.floor, post.z], post.yaw, 0.56, &|| (l.clone(), post.stance(&l, now, ride), false));
            };
            // Between separated doorways people would walk in the track bed.
            // Keep those not done yet at their point of departure.
            if let Some(r) = &d.aboard
                && d.out < 1.
            {
                if d.out == 0. || !aligned {
                    stand(r);
                } else if near {
                    let l = known(r);
                    let x = sign * platform_lane(&access, st.edge, r.id);
                    let trip = street.trip(r.who, || {
                        let mut trip = leave(body, t, &post(r, &l), dz, sign, place(distance, x), &l, |way, step| {
                            Trip::outside(way, step, &access, Outside { d: distance, x, id: r.id })
                        });
                        trip.handed = along(trip.pace, LEAVE);
                        trip
                    });
                    let (beats, all) = (trip.after(along(trip.pace, d.out * LEAVE)), trip.beats());
                    let w = trip.walk(&l.build, beats, &access, &ground);
                    street.stroll(&l, &w, beats, all, 0.35);
                }
            }
            // Those who wait face the train from beside the doors.
            let queue = |lane: f64| {
                let at = distance + lane * 1.03;
                // An express can have the road of the local between itself and them.
                let p = c.place(at, sign * (st.edge + 1.04) + platform_road(c, st, at) * c.layout_sign(at), platform);
                ([p.x, p.y, p.z], p.yaw - sign * (PI / 2. + lane * 0.64))
            };
            if let Some(r) = &d.entering {
                if d.into == 1. {
                    stand(r);
                } else if near {
                    let l = known(r);
                    let (from, facing) = queue(d.lane);
                    if d.into == 0. || !aligned {
                        street.put(&l, &act::standing(&l, now, 0.), from, facing, 0.);
                    } else {
                        let trip = street.trip(r.who, || {
                            let to = post(r, &l);
                            let mut way = Route::new(vec![
                                from,
                                place(distance + d.lane * 0.40, sign * (st.edge + 0.22)),
                                body.to_world(sign * (t.width / 2. - 0.25), t.floor, dz),
                                body.to_world(to.x, t.floor, to.z),
                            ]);
                            way.first = Some(facing);
                            way.last = Some(body.yaw + to.yaw);
                            Trip::new(way, act::step(&l) * 1.1)
                        });
                        let all = trip.beats();
                        let beats = d.into * all;
                        let w = trip.walk(&l.build, beats, &access, &ground);
                        street.stroll(&l, &w, beats, all, 0.35);
                    }
                }
            }
            if let Some(r) = &d.waiting
                && near
            {
                let l = known(r);
                let (at, yaw) = queue(-d.lane);
                street.put(&l, &act::standing(&l, now, 0.), at, yaw, 0.);
            }
        }
        // From afar nobody sees each breath they take.
        let look = Beyond { since: now, movement, car, coaches: far_off };
        let due = self.looked.as_ref().is_none_or(|b| (now - b.since).abs() >= NOW_AND_THEN || Beyond { since: now, ..b.clone() } != look);
        if due && (!look.coaches.is_empty() || !self.beyond.is_empty()) {
            self.beyond.bounds(Sphere::new(v3(0., t.floor + 1., 0.), SEEN + t.length));
            self.beyond.begin(t.cars[car].world);
            let beyond = &mut self.beyond;
            let mut far = |n: &Neighbour, at: V3, yaw: f64, l: &Look, s: &Stance, lap: bool| {
                let v = *v3(at[0], at[1], at[2]).apply_matrix4(n.across);
                let off = v3(v.x, v.y + 1., v.z).distance_to(local);
                beyond.add(l, s, [v.x, v.y, v.z], yaw + n.yaw, off, lap, Lamps { inside: 1., x: at[0], yaw, power: t.power, ..Lamps::default() });
            };
            for (seating, seated) in &self.seats[near_by.len()..] {
                if self.unloading.iter().any(|u| u.0 == seating.car) {
                    continue;
                }
                let n = Neighbour::new(t.cars, car, seating.car);
                // At the terminal they go in turn as in the cars near by.
                let gone: Vec<u32> = if terminal { terminal_queue(seated, t.doors).iter().filter(|q| end_time > q.start).map(|q| q.rider.rider.who).collect() } else { vec![] };
                for r in seated.iter().filter(|r| !gone.contains(&r.rider.who)) {
                    let (l, (x, yaw)) = (known(&r.rider), place_of(r));
                    let lap = l.bag.is_some();
                    far(&n, [x, t.floor, r.z], yaw, &l, &act::seated(&l, now, lap), lap);
                }
            }
            for (i, d) in self.boarding.doors.iter().enumerate() {
                let coach = i / t.doors.len();
                if !look.coaches.contains(&coach) {
                    continue;
                }
                let n = Neighbour::new(t.cars, car, coach);
                let (dz, away) = doorway(i);
                let stays = d.aboard.filter(|_| d.out == 0. || d.out < 1. && !aligned);
                for r in stays.iter().chain(d.entering.iter().filter(|_| d.into == 1.)) {
                    let l = known(r);
                    let post = Post::new(r, &l, &self.straps[coach], t.floor, dz, away);
                    far(&n, [post.x, t.floor, post.z], post.yaw, &l, &post.stance(&l, now, ride), false);
                }
            }
            self.renewed = true;
            self.looked = Some(look);
        }
        // Nobody is out there twice, whatever the doors remember. Those who
        // have left through one are only here.
        let mut met: Vec<u32> = self.boarding.doors.iter().flat_map(|d| [d.aboard.filter(|_| d.out < 1.), d.entering, d.waiting]).flatten().map(|r| r.who).collect();
        self.boarding.walkers.retain(|w| {
            if met.contains(&w.rider.who) {
                return false;
            }
            met.push(w.rider.who);
            let station = &c.stations[w.station];
            if (station.d - s.position).abs() > station.half + c.half_train + 220. {
                return false;
            }
            let other;
            let exits = if station.index == st.index {
                &access
            } else {
                other = platform_exits(c, station);
                &other
            };
            let l = known(&w.rider);
            let trip = street.trip(w.rider.who, || {
                // Its beginning was not seen. Straight out of the door.
                let coach = w.door / t.doors.len();
                let dz = t.door(coach, w.door % t.doors.len());
                let d = c.shift(c.car(station.d + w.offset, coach as f64), -dz);
                let x = c.door_side(station) * platform_lane(exits, station.edge, w.rider.id);
                let way = Route::new(vec![place(d, x * 0.3), place(d, x)]);
                let mut trip = Trip::outside(way, act::step(&l), exits, Outside { d, x, id: w.rider.id });
                trip.handed = trip.lead();
                trip
            });
            let way = trip.handed + trip.pace * (now - w.start).max(0.);
            if trip.gone(way) {
                return false;
            }
            let (beats, all) = (trip.after(way), trip.beats());
            let walked = trip.walk(&l.build, beats, exits, &ground);
            street.stroll(&l, &walked, beats, all, 0.35);
            true
        });
        // Nobody else is in the same place there.
        // The hall is that of the station round the eye: whoever has got off
        // is still there when the train has left.
        let off = |s: &Platform| {
            let mid = c.place(s.d, 0., 0.);
            hypot(&[eye.x - mid.x, eye.z - mid.z])
        };
        let here = if inside { st } else { c.stations.iter().min_by(|a, b| off(a).total_cmp(&off(b))).unwrap_or(st) };
        match station_hall(c, here).filter(|_| !here.absent && off(here) < here.half + 90.) {
            Some(hall) => {
                let mut passer = |nth: u32| crowd.borrow_mut().passer(nth);
                let seed = crowd.borrow().seed();
                let exits = if here.index == st.index { access.clone() } else { platform_exits(c, here) };
                self.gathering.update(c, here, &hall, &exits, eye, now, load, seed, &mut passer, &mut |l, s| {
                    street.put(l, &s.stance, s.at, s.yaw, 0.35);
                });
            }
            None => self.gathering.clear(),
        }
        let seed = crowd.borrow().seed();
        self.island.update(s, self.service, eye, load, seed, &mut |nth| crowd.borrow_mut().traveller(nth), &mut |l, s, lap| {
            street.rest(l, &s.stance, s.at, s.yaw, 0.35, lap);
        });
        self.trips.retain(|_, t| t.1);
    }
}
/// The way out of a door for somebody who stood beside it.
#[allow(clippy::too_many_arguments)]
fn leave(
    body: &Carriage, t: &Coaches, from: &Post, dz: f64, sign: f64, to: V3, l: &Look,
    make: impl FnOnce(Route, f64) -> Trip,
) -> Trip {
    let mut way = Route::new(vec![
        body.to_world(from.x, t.floor, from.z),
        body.to_world(sign * 0.62, t.floor, dz + (from.z - dz) * 0.15),
        body.to_world(sign * t.width / 2., t.floor, dz),
        to,
    ]);
    way.first = Some(body.yaw + from.yaw);
    make(way, act::step(l))
}

/// Everyone in the pairs of seats of the airport express.
fn row_riders(car: usize, rear: bool, density: f64) -> Vec<SeatedRider> {
    let turned = if rear { -1. } else { 1. };
    let mut next = seat_plan(car as f64, density, PLACES.len() as f64, 4. * ROWS as f64, None);
    let mut who = car as u32 * 200;
    let mut seated = vec![];
    for side in [-1., 1.] {
        for end in [-1., 1.] {
            for k in 0..ROWS {
                for x in PLACES {
                    who += 1;
                    let Some(person) = next.next(rows(end, rear).contains(&k)) else { continue };
                    // There are no seats kept for the old, who sit among the others.
                    let old = who % 7 == 3;
                    let id = person.style as usize % if old { 2 } else { 8 } + if old { 8 } else { 0 };
                    let height = person.height * if old { 0.976 } else { 1. };
                    seated.push(SeatedRider {
                        rider: Rider { id, height, who },
                        side: turned * side,
                        z: turned * row(end, k),
                        row: Some([turned * side * x, turned * end]),
                    });
                }
            }
        }
    }
    seated
}

/// Across the car, and which way somebody on that seat faces.
fn seat_place(r: &SeatedRider, width: f64) -> (f64, f64) {
    match r.row {
        Some([x, end]) => (x, if end > 0. { 0. } else { PI }),
        None => (r.side * (width / 2. - BENCH), -r.side * PI / 2.),
    }
}
/// Everyone on a seat of the car, in the order the seats are visited.
fn seat_riders(spec: &TrainSpec, car: usize, rear: bool, density: f64) -> Vec<SeatedRider> {
    let stock = Some(Stock { code: &spec.code, number: &spec.number });
    let code = spec.code.as_str();
    let saloon = saloon_profile(spec);
    let bench = if code == "Ke" {
        Some((AIRPORT_BENCH.count, AIRPORT_BENCH.pitch))
    } else {
        saloon
            .map(|p| (p.count, p.pitch))
            .or_else(|| light_rail_profile(code).map(|p| (p.count, p.pitch)))
    };
    if code == "KeX" {
        return row_riders(car, rear, density);
    }
    // Leave a gap at the player's seat and at the vertical handrails.
    let orientation = if rear { -1. } else { 1. };
    let seats = bench.map_or(6., |b| b.0);
    let banks = (if code == "Kj" || code == "Kp" { 1. } else { 2. }) * (spec.doors.len() as f64 - 1.);
    let mut next_seat = seat_plan(car as f64, density, seats, banks, stock);
    let mut next_priority = (code == "Kg").then(|| priority_plan(car as f64, density, seats, banks, stock));
    let mut seated = vec![];
    // Seats next to each other have numbers in a row, taken or not.
    let mut seat = car as u32 * 200;
    let mut number = || {
        seat += 1;
        seat
    };
    let senior = |person: Person, side: f64, z: f64, who: u32| SeatedRider {
        rider: Rider { id: 8 + person.style as usize % 2, height: person.height * 0.976, who },
        side: orientation * side,
        z: orientation * z,
        row: None,
    };

    for sign in [-1., 1.] {
        for j in 1..spec.doors.len() {
            let edge = spec.door_width * 0.5 + 0.088;
            let (a, b) = (spec.doors[j - 1] + edge, spec.doors[j] - edge);
            let mid = (a + b) / 2.;
            if !has_long_bench(code, sign, mid, false) {
                continue;
            }
            let five = (code == "K5").then(|| line_five_bench(a, b, 1.));
            let count = match (&five, bench) {
                (Some(five), _) => five.len() as f64,
                (None, Some((count, _))) => count,
                (None, None) => f64::min(6., ((b - a) / 0.438).floor()),
            };
            let pitch = bench.map_or((b - a) / count, |b| b.1);
            for k in 0..count as usize {
                let who = number();
                let place = k as f64;
                let z = match &five {
                    Some(five) => (five[k].from + five[k].to) / 2.,
                    None if code == "K3" => moulded_seat(spec, sign, mid, place, false).z,
                    None => mid + (place - (count - 1.) / 2.) * pitch,
                };
                let kind = seat_kind(spec, sign, mid, place, false);
                let priority = next_priority.as_mut().and_then(|next| next.next(kind == SeatKind::Priority));
                let occupant =
                    next_seat.next(kind == SeatKind::Regular && (bench.is_some() || five.is_some() || z.abs() >= 0.31));
                if let Some(priority) = priority {
                    seated.push(senior(priority, sign, z, who));
                }
                let Some(occupant) = occupant else { continue };
                let id = (occupant.style as usize + (if sign > 0. { 2 } else { 0 }) + k) % 8;
                seated.push(SeatedRider {
                    rider: Rider { id, height: occupant.height, who },
                    side: orientation * sign,
                    z: orientation * z,
                    row: None,
                });
            }
        }
    }
    if saloon.is_some() || code == "K5" || code == "Ke" {
        let five = code == "K5";
        let edge = spec.door_width * 0.5 + (if five { 0.111 } else { 0.088 });
        let cab = car == 0 || rear;
        let mut next_senior = priority_plan(car as f64, density, 3., if cab { 2. } else { 4. }, None);
        for side in [-1., 1.] {
            for end in if cab { &[1.][..] } else { &[-1., 1.][..] } {
                let end: f64 = *end;
                if code == "Ke" && (if cab { side < 0. } else { end != -side }) {
                    continue;
                }
                if side < 0.
                    && end > 0.
                    && (five || code == "K3" && car % 3 == 0 || code == "Ko" && (car < 2 || car + 2 >= spec.count as usize))
                {
                    continue;
                }
                let a = if end > 0. {
                    spec.doors[spec.doors.len() - 1] + edge
                } else {
                    -spec.length / 2. + (if five { 0.386 } else { 0.406 })
                };
                let b = if end > 0. {
                    spec.length / 2. - (if five { 0.386 } else { 0.356 })
                } else {
                    spec.doors[0] - edge
                };
                let mid = if code == "Ke" { end * 8.735 } else { (a + b) / 2. };
                let count = if code == "Kb" && side < 0. { 2 } else { 3 };
                for k in 0..3 {
                    let who = number();
                    let Some(occupant) = next_senior.next(k < count) else { continue };
                    let z = mid + (k as f64 - (count as f64 - 1.) / 2.) * bench.map_or(0.48, |b| b.1);
                    seated.push(senior(occupant, side, z, who));
                }
            }
        }
    }
    seated
}

#[cfg(test)]
mod tests;
