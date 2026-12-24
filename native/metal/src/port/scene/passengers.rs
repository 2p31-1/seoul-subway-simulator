//! src/scene/passengers.ts
mod commuter;
mod figure;
pub use commuter::commuter;

use super::boarding::{Alighting, Boarding, Motion, Phase, Rider, SeatedRider, Walker, exit_walk, platform_lane, terminal_queue};
use super::platform_access::platform_exits;
use crate::js::{self, round};
use crate::geom::{Matrix4, Sphere, Vector3, v3};
use crate::material::{Mat, Material, Side, Surfaces, mat};
use crate::model::{Draw, Instance, Model, ModelId, SceneSink};
use crate::simulation::ARRIVAL_WINDOW;
use crate::train::airport_interior::AIRPORT_BENCH;
use crate::train::line5::line_five_bench;
use crate::train::saloon_profile::{
    SeatKind, has_long_bench, light_rail_profile, moulded_seat, saloon_profile, seat_kind,
};
use crate::train::seated_load::{Person, Stock, priority_plan, seat_density, seat_plan};
use seoul_math::{atan2, cos, hypot, sin};
use std::f64::consts::PI;

/// All riders share one rough, vertex-coloured material.
const RIDERS: Mat = mat("riders");

fn ease(n: f64) -> f64 {
    let q = n.clamp(0., 1.);
    q * q * (3. - 2. * q)
}
fn angle(a: f64, b: f64, q: f64) -> f64 {
    a + atan2(sin(b - a), cos(b - a)) * ease(q)
}

/// One car of the player's train.
#[derive(Clone, Copy)]
pub struct Carriage {
    pub world: Matrix4,
    /// Heading, the y of its rotation.
    pub yaw: f64,
}
impl Carriage {
    fn to_world(&self, mut v: Vector3) -> Vector3 {
        *v.apply_matrix4(self.world)
    }
}
/// The parts of `Train` that carry the riders.
#[derive(Clone, Copy)]
pub struct Coaches<'a> {
    pub cars: &'a [Carriage],
    pub doors: &'a [f64],
    pub width: f64,
    pub floor: f64,
    pub length: f64,
}

/// Where a group of riders is, and so what its matrices are relative to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// On foot between the car and the platform exits, in world space.
    Walking,
    /// On a bench, in the space of the car.
    Seated,
    /// At a door, in the space of the car.
    Standing,
}
/// Instances of one outfit and place.
#[derive(Clone, Debug)]
pub struct Group {
    pub outfit: usize,
    pub place: Place,
    pub instances: Vec<Instance>,
    /// Four morph weights for each instance: stride, left, right and sit.
    pub weights: Vec<f32>,
    /// Written again since the last `sync`.
    changed: bool,
    /// Made when the first rider appears.
    model: Option<ModelId>,
}
/// A draw with room for everyone in a group, under a node of its own.
fn group_model(outfit: usize, place: Place, coach: &Coaches) -> Model {
        let seated = place == Place::Seated;
        let mut draw = Draw::new(commuter(outfit, seated), RIDERS);
        draw.instances = vec![Instance { columns: [[0.; 3]; 4], color: [1.; 3] }; ROOM];
        if !seated {
            draw.morph_weights = vec![0.; ROOM * 4];
        }
        draw.receive_shadow = true;
        // In a car nobody leaves its walls; on foot they can be anywhere.
        draw.culled = place != Place::Walking;
        let half = v3(coach.width / 2., 1.5, coach.length / 2.);
        draw.sphere = draw.culled.then(|| Sphere::new(v3(0., coach.floor + 1., 0.), half.length()));
        let mut model = Model::default();
        draw.node = model.node(0, Matrix4::new());
        model.push(draw);
        model
}

const OUTFITS: usize = 10;
/// Riders drawn at most per group.
const ROOM: usize = 64;
/// Ten groups for each place, in the order of `Place`.
struct Crowd(Vec<Group>);
/// Weights of the morph targets, from the gait.
#[derive(Clone, Copy, Default)]
struct Gait {
    stride: f64,
    lift: f64,
    sit: f64,
}
impl Crowd {
    fn new() -> Self {
        let group = |place| {
            move |outfit| Group { outfit, place, instances: vec![], weights: vec![], changed: false, model: None }
        };
        Self([Place::Walking, Place::Seated, Place::Standing].into_iter().flat_map(|p| (0..OUTFITS).map(group(p))).collect())
    }
    fn add(&mut self, point: Vector3, rider: Rider, place: Place, yaw: f64, gait: Gait) {
        let group = &mut self.0[place as usize * OUTFITS + rider.id];
        if group.instances.len() >= ROOM {
            return;
        }
        // Scale by (.98, height, 1), turn about the vertical and move.
        let (y, w) = (sin(yaw / 2.), cos(yaw / 2.));
        let (yy, wy) = (y * (y + y), w * (y + y));
        let columns = [
            [(1. - yy) * 0.98, 0., -wy * 0.98],
            [0., rider.height, 0.],
            [wy, 0., 1. - yy],
            [point.x, point.y, point.z],
        ];
        group.instances.push(Instance { columns: columns.map(|c| c.map(|v| v as f32)), color: [1.; 3] });
        if place != Place::Seated {
            let weights = [gait.stride, (-gait.lift).max(0.), gait.lift.max(0.), gait.sit];
            group.weights.extend(weights.map(|v| v as f32));
        }
    }
}

/// What the seated and standing riders depend on; they are laid out again
/// when it changes.
#[derive(Clone, Copy, PartialEq)]
enum Token {
    Off,
    On { car: usize, station: usize, near: bool, aligned: bool, density: f64, inside: bool, eye: [f64; 2], end_time: f64 },
}

pub struct Passengers {
    crowd: Crowd,
    boarding: Boarding,
    /// Riders on their way off at the terminal, by car in order of visit.
    unloading: Vec<(usize, Vec<Alighting>)>,
    seat_load: Option<f64>,
    load_time: f64,
    last: Option<Token>,
    last_movement: i64,
}
impl Default for Passengers {
    fn default() -> Self {
        Self {
            crowd: Crowd::new(),
            boarding: Boarding::default(),
            unloading: Vec::new(),
            seat_load: None,
            load_time: 0.,
            last: None,
            last_movement: -1,
        }
    }
}
impl Passengers {
    /// Everyone in view. Seated and standing riders belong to the car given
    /// to the last `update`.
    pub fn groups(&self) -> impl Iterator<Item = &Group> {
        self.crowd.0.iter().filter(|g| !g.instances.is_empty())
    }
    /// Where those in the car sit and stand, as x and z in its space.
    pub fn places(&self) -> Vec<[f64; 2]> {
        let aboard = self.groups().filter(|g| g.place != Place::Walking).flat_map(|g| &g.instances);
        aboard.map(|i| [f64::from(i.columns[3][0]), f64::from(i.columns[3][2])]).collect()
    }
    /// The material all riders share.
    pub fn set_material(kit: &Surfaces) {
        kit.set("riders", Material { vertex_colors: true, roughness: 0.88, ..Material::standard() });
        // Materials of the kit are two-sided, this one is not.
        kit.edit(RIDERS, false, |m| {
            m.side = Side::Front;
            m.force_single_pass = false;
        });
    }
    /// Builds every model ahead of time, for a worker thread: about 30 ms.
    pub fn prepare() {
        for id in 0..OUTFITS {
            commuter(id, true);
            commuter(id, false);
        }
    }
    /// Hands the groups to the renderer. `car` is the one given to the last
    /// `update`.
    pub fn sync(&mut self, t: &Coaches, car: usize, sink: &mut dyn SceneSink) {
        for g in &mut self.crowd.0 {
            if g.model.is_none() && g.instances.is_empty() {
                continue;
            }
            let id = *g.model.get_or_insert_with(|| sink.insert(group_model(g.outfit, g.place, t)));
            if std::mem::take(&mut g.changed) {
                sink.write_instances(id, 0, 0, &g.instances);
                sink.write_morph_weights(id, 0, &g.weights);
                sink.set_instance_count(id, 0, g.instances.len());
            }
            if g.place != Place::Walking && !g.instances.is_empty() {
                sink.set_transform(id, 1, &t.cars[car].world);
            }
        }
    }
    /// The models of those in the car. Whoever hides the train has to hide
    /// them too, as the web does for the reflections of a station.
    pub fn aboard(&self) -> impl Iterator<Item = ModelId> {
        self.crowd.0.iter().filter(|g| g.place != Place::Walking).filter_map(|g| g.model)
    }
    pub fn dispose(&mut self, sink: &mut dyn SceneSink) {
        for g in &mut self.crowd.0 {
            if let Some(id) = g.model.take() {
                sink.remove(id);
            }
        }
    }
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
        let now = s.elapsed;
        let change = (now - self.load_time).max(0.) * 0.068;
        self.load_time = now;
        let density = match self.seat_load {
            None => load,
            Some(old) => (old + change).min((old - change).max(load)),
        };
        self.seat_load = Some(density);
        let movement = self.boarding.update(s, st, t.cars.len() * t.doors.len(), load, end_time);
                // Seated instances inherit the bogie yaw, body roll and vertical movement.
        // Rebuild their matrices only on a change of seat, view or station.
        let local = *eye.clone().apply_matrix4(*t.cars[car].world.clone().invert());
        let inside = local.x.abs() < t.width / 2. && local.z.abs() < t.length / 2.;
        let (ex, ez) = if inside { (round(local.x * 10.), round(local.z * 10.)) } else { (0., 0.) };
        let token = if enabled {
            Token::On {
                car,
                station: st.index,
                near,
                aligned,
                density: round(density * 1000.),
                inside,
                eye: [ex, ez],
                end_time: if terminal { end_time } else { -1. },
            }
        } else {
            Token::Off
        };
        let rebuild = self.last != Some(token);
        if !rebuild && self.last_movement == movement {
            return;
        }
        self.last = Some(token);
        self.last_movement = movement;
        for g in &mut self.crowd.0 {
            if rebuild || g.place != Place::Seated {
                g.instances.clear();
                g.weights.clear();
                g.changed = true;
            }
        }
        if !enabled {
            return;
        }
        let rear = car > 0 && car == t.cars.len() - 1;
        let layout = rebuild && !self.unloading.iter().any(|u| u.0 == car);
        let seated = if layout { seat_riders(t, s, car, rear, density) } else { vec![] };
        let sign = c.door_side(st);
        let access = platform_exits(c, st);
        let crowd = &mut self.crowd;
        let sit = |crowd: &mut Crowd, r: &SeatedRider| {
            let point = v3(r.side * (t.width / 2. - 0.398), t.floor, r.z);
            if !inside || hypot(&[point.x - ex * 0.1, r.z - ez * 0.1]) > 0.62 {
                crowd.add(point, r.rider, Place::Seated, -r.side * PI / 2., Gait::default());
            }
        };
        if !terminal {
            for r in &seated {
                sit(crowd, r);
            }
        } else {
            if layout {
                self.unloading.push((car, terminal_queue(&seated, t.doors)));
            }
            for (coach, queue) in &mut self.unloading {
                let coach = *coach;
                for q in queue {
                    if q.done {
                        continue;
                    }
                    let (r, age) = (q.rider, end_time - q.start);
                    if age <= 0. {
                        if car == coach {
                            sit(crowd, &r);
                        }
                        continue;
                    }
                    let (dz, start_x) = (t.doors[q.door], r.side * (t.width / 2. - 0.398));
                    let x = sign * platform_lane(&access, st.edge, r.rider.id);
                    let exit = end_time - q.at_door;
                    let outside = x.abs() / q.pace;
                    if exit >= outside {
                        q.done = true;
                        self.boarding.walkers.push(Walker {
                            station: st.index,
                            offset: marker - st.d,
                            door: coach * t.doors.len() + q.door,
                            rider: r.rider,
                            start: now + q.at_door + outside,
                        });
                        continue;
                    }
                    let body = &t.cars[coach];
                    let stand = ease(age / q.rise);
                    let cross = ease((age - q.rise) / q.aisle);
                    let along = (1. + exit / (if q.walk == 0. { 0.001 } else { q.walk })).clamp(0., 1.);
                    let aisle_yaw = if dz > r.z { 0. } else { PI };
                    let heading = angle(-r.side * PI / 2., aisle_yaw, (cross - 0.48) * 2.);
                    let yaw = angle(heading, sign * PI / 2., 1. + exit / 0.38);
                    let step = f64::max(0., age - q.rise) * q.pace * PI / 0.53;
                    let (stride, lift) = (sin(step), cos(step) * ease((age - q.rise) * 4.));
                    let mut point;
                    if exit < 0. {
                        let lateral = start_x * (1. - cross) + r.side * 0.2 * cross * (1. - along);
                        point = body.to_world(v3(lateral, t.floor, r.z + (dz - r.z) * along));
                    } else {
                        let distance = c.shift(c.car(marker, coach as f64), -dz);
                        let p = c.place(distance, x, t.floor - 0.026);
                        let reach = q.pace * exit;
                        point = body.to_world(v3(sign * f64::min(t.width / 2., reach), t.floor, dz));
                        point.lerp(
                            v3(p.x, p.y, p.z),
                            f64::max(0., (reach - t.width / 2.) / (x.abs() - t.width / 2.)),
                        );
                    }
                    if inside && coach == car && hypot(&[point.x - eye.x, point.z - eye.z]) < 0.48 {
                        continue;
                    }
                    point.y += 0.014 * stride * stride;
                    let gait = Gait { stride, lift, sit: 1. - stand };
                    crowd.add(point, r.rider, Place::Walking, body.yaw + yaw, gait);
                }
            }
        }
        for (i, d) in self.boarding.doors.iter().enumerate() {
            let (coach, dz) = (i / t.doors.len(), t.doors[i % t.doors.len()]);
            let distance = c.shift(c.car(marker, coach as f64), -dz);
            let slot = dz + (if dz < 0. { -1. } else { 1. }) * 0.74;
            // q goes from the standing place through the centre of the door
            // to the platform. Keep the queue clear of the outward path.
            let mut show = |person: Rider, mut q: f64, lane: f64, leaving: bool| {
                // Interpolating between separated doorways would put riders in the
                // track bed. Keep unfinished walkers at their point of departure.
                if !aligned && q > 0. && q < 1. {
                    q = if leaving { 0. } else { 1. };
                }
                let turned = (if person.id % 2 == 1 { 1. } else { -1. }) * 1.4;
                if q == 0. {
                    if coach == car && (!inside || hypot(&[0.03 - ex * 0.1, slot - ez * 0.1]) > 0.56) {
                        crowd.add(v3(0.03, t.floor, slot), person, Place::Standing, turned, Gait::default());
                    }
                    return;
                }
                if !near {
                    return;
                }
                let x = if leaving { platform_lane(&access, st.edge, person.id) } else { st.edge + 1.04 };
                let p = c.place(distance + lane * 1.03, sign * x, t.floor - 0.026);
                let way = if leaving { 1. } else { -1. };
                let mut yaw = p.yaw + sign * way * (PI / 2. + lane * 0.64);
                let (mut stride, mut lift) = (0., 0.);
                let mut point = v3(p.x, p.y, p.z);
                if q != 1. {
                    let destination = point;
                    let body = &t.cars[coach];
                    let f = q * q * (3. - 2. * q);
                    let (a, b) = (f64::min(1., f * 2.), f64::max(0., f * 2. - 1.));
                    point = body.to_world(v3(
                        sign * a * t.width / 2.,
                        t.floor,
                        dz + (slot - dz) * ((1. - a) * (1. - a)),
                    ));
                    // Move away from the centreline only after clearing the screen doors.
                    point.lerp(destination, b);
                    let step = (if leaving { q } else { 1. - q }) * PI * 5.;
                    stride = sin(step);
                    lift = cos(step) * 1f64.min(10. * q).min(10. * (1. - q));
                    point.y += 0.014 * stride * stride;
                    let heading =
                        sign * way * (PI / 2. + js::sign(slot - dz) * (1. - a) * 0.66 + lane * b * 0.64);
                    let delta = turned - heading;
                    yaw = body.yaw
                        + heading
                        + atan2(sin(delta), cos(delta)) * f64::max(0., 1. - 5. * q);
                    if inside && coach == car && hypot(&[eye.x - point.x, eye.z - point.z]) < 0.35 {
                        return;
                    }
                }
                crowd.add(point, person, Place::Walking, yaw, Gait { stride, lift, sit: 0. });
            };
            if let Some(aboard) = d.aboard
                && d.out < 1.
            {
                show(aboard, d.out, 0., true);
            }
            if let Some(entering) = d.entering {
                show(entering, 1. - d.into, d.lane, false);
            }
            if let Some(waiting) = d.waiting {
                show(waiting, 1., -d.lane, false);
            }
        }
        let walkers = &mut self.boarding.walkers;
        for i in (0..walkers.len()).rev() {
            let Walker { rider, station, offset, door, start } = walkers[i];
            let station = &c.stations[station];
            if (station.d - s.position).abs() > station.half + c.half_train + 220. {
                walkers.remove(i);
                continue;
            }
            let coach = (door / t.doors.len()) as f64;
            let distance = c.shift(c.car(station.d + offset, coach), -t.doors[door % t.doors.len()]);
            let other;
            let exits = if station.index == st.index {
                &access
            } else {
                other = platform_exits(c, station);
                &other
            };
            let side = c.door_side(station);
            let x = side * platform_lane(exits, station.edge, rider.id);
            let pose = exit_walk(exits, distance, x, rider.id, s.elapsed + end_time - start);
            if pose.is_none() && !exits.is_empty() {
                walkers.remove(i);
                continue;
            }
            let (d, x, y) = pose.map_or((distance, x, t.floor - 0.026), |p| (p.d, p.x, p.y));
            let p = c.place(d, x, y);
            let (turn, stride, lift) = pose.map_or((side * PI / 2., 0., 0.), |p| (p.yaw, p.stride, p.lift));
            let point = v3(p.x, p.y + 0.014 * (stride * stride), p.z);
            crowd.add(point, rider, Place::Walking, p.yaw + turn, Gait { stride, lift, sit: 0. });
        }
    }
}

/// Everyone on a seat of the car, in the order the seats are visited.
fn seat_riders(t: &Coaches, s: &Motion, car: usize, rear: bool, density: f64) -> Vec<SeatedRider> {
    let spec = &s.course.line.train;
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
    // Leave a gap at the player's seat and at the vertical handrails.
    let orientation = if rear { -1. } else { 1. };
    let seats = bench.map_or(6., |b| b.0);
    let banks = (if code == "Kj" || code == "Kp" { 1. } else { 2. }) * (t.doors.len() as f64 - 1.);
    let mut next_seat = seat_plan(car as f64, density, seats, banks, stock);
    let mut next_priority = (code == "Kg").then(|| priority_plan(car as f64, density, seats, banks, stock));
    let mut seated = vec![];
    let senior = |person: Person, side: f64, z: f64| SeatedRider {
        rider: Rider { id: 8 + person.style as usize % 2, height: person.height * 0.976 },
        side: orientation * side,
        z: orientation * z,
    };
    for sign in [-1., 1.] {
        for j in 1..t.doors.len() {
            let edge = spec.door_width * 0.5 + 0.088;
            let (a, b) = (t.doors[j - 1] + edge, t.doors[j] - edge);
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
                    seated.push(senior(priority, sign, z));
                }
                let Some(occupant) = occupant else { continue };
                let id = (occupant.style as usize + (if sign > 0. { 2 } else { 0 }) + k) % 8;
                seated.push(SeatedRider {
                    rider: Rider { id, height: occupant.height },
                    side: orientation * sign,
                    z: orientation * z,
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
                    && (five || code == "K3" && car % 3 == 0 || code == "Ko" && (car < 2 || car + 2 >= t.cars.len()))
                {
                    continue;
                }
                let a = if end > 0. {
                    t.doors[t.doors.len() - 1] + edge
                } else {
                    -t.length / 2. + (if five { 0.386 } else { 0.406 })
                };
                let b = if end > 0. {
                    t.length / 2. - (if five { 0.386 } else { 0.356 })
                } else {
                    t.doors[0] - edge
                };
                let mid = if code == "Ke" { end * 8.735 } else { (a + b) / 2. };
                let count = if code == "Kb" && side < 0. { 2 } else { 3 };
                for k in 0..3 {
                    let Some(occupant) = next_senior.next(k < count) else { continue };
                    let z = mid + (k as f64 - (count as f64 - 1.) / 2.) * bench.map_or(0.48, |b| b.1);
                    seated.push(senior(occupant, side, z));
                }
            }
        }
    }
    seated
}

#[cfg(test)]
mod tests;
