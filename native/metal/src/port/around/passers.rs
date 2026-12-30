//! The other trains near a listener: one of the other direction, an express
//! that overtakes, and the nearest intercity train.
use super::{Screens, across, lateral, through};
use crate::course::Course;
use crate::geom::Vector3;
use crate::scene::intercity::{self, TrainId};
use crate::scene::traffic::{CarPose, Shown, Traffic};
use crate::scene::way::{gap_at, siding_at};
use crate::scene::world::view::View;

/// Another train, as it is heard at the listener's place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Passer {
    /// 1 at four metres from the middle of a long train in the open.
    pub level: f64,
    /// Metres a second, and the part of it towards the listener.
    pub speed: f64,
    pub closing: f64,
    /// Metres a second squared.
    pub gain: f64,
    /// How near the closest wheels are, from 0 to 1.
    pub beside: f64,
    /// -1 is left.
    pub pan: f64,
    /// Of one car, in metres.
    pub length: f64,
    /// The same rolling stock as the player's.
    pub alike: bool,
    /// How much of it comes through the glass of screen doors.
    pub wall: f64,
    /// How far its doors are open, from 0 to 1.
    pub doors: f64,
}

#[derive(Clone, Copy, PartialEq)]
enum Who {
    Opposing,
    Overtaking,
    Intercity(TrainId),
}
/// A car of a train at the last call, to tell how fast it goes.
#[derive(Clone, Copy)]
struct Seen {
    who: Who,
    car: usize,
    position: [f64; 3],
    velocity: [f64; 3],
    speed: f64,
    gain: f64,
}

/// Remembers where the trains were.
#[derive(Default)]
pub struct Neighbours {
    at: f64,
    seen: [Option<Seen>; 3],
    /// The listener, who may ride along.
    eye: Option<[f64; 3]>,
    velocity: [f64; 3],
}

/// Number, position and heading of a car.
type Car = (usize, [f64; 3], f64);

impl Neighbours {
    /// `elapsed` is the clock by which the trains move.
    pub fn hear(&mut self, c: &Course, view: &View, traffic: &Traffic, guests: &[intercity::Train], elapsed: f64, screens: Option<&Screens>) -> [Option<Passer>; 3] {
        let dt = elapsed - self.at;
        self.at = elapsed;
        let eye = view.eye.position;
        let here = [eye.x, eye.y, eye.z];
        if dt > 1e-4 {
            let there = self.eye.replace(here).unwrap_or(here);
            let moved: [f64; 3] = std::array::from_fn(|k| (here[k] - there[k]) / dt);
            // Not when the view changes to another place.
            self.velocity = if moved.iter().any(|v| v.abs() > 90.) { [0.; 3] } else { moved };
        }
        let own = |cars: &[CarPose]| -> Vec<Car> { cars.iter().map(|p| (p.car, p.position, p.rotation[1])).collect() };
        // In the train the mixer itself lets the one of the other direction pass.
        // Only while that stands are its doors heard from here.
        let (other, passing) = (&traffic.other, &traffic.passing);
        let opposing = if view.flying() || other.motion.speed < 1. { own(&other.cars) } else { vec![] };
        let open = |shown: &Shown| shown.motion.left.max(shown.motion.right);
        let near = |t: &&intercity::Train| {
            let far = |p: &[f64; 3]| (p[0] - eye.x).hypot(p[2] - eye.z);
            t.cars.iter().map(|p| far(&p.position)).fold(f64::INFINITY, f64::min)
        };
        let guest = guests.iter().filter(|t| !t.cars.is_empty()).min_by(|a, b| near(a).total_cmp(&near(b)));
        let long = c.length_of_car;
        let mut heard = [
            (Who::Opposing, opposing, long),
            (Who::Overtaking, own(&passing.cars), long),
            (Who::Opposing, vec![], long),
        ];
        if let Some(t) = guest {
            let lengths = t.kind.lengths();
            let mean = lengths.iter().sum::<f64>() / lengths.len() as f64;
            let cars = t.cars.iter().map(|p| (p.car, p.position, p.rotation[1])).collect();
            heard[2] = (Who::Intercity(t.id), cars, mean);
        }
        let through = through(c, view);
        let ear = screens.and_then(|s| Some((s, across(c, view, s)?)));
        std::array::from_fn(|i| {
            let (who, cars, length) = &heard[i];
            let seen = follow(self.seen[i].filter(|s| s.who == *who), *who, cars, dt);
            self.seen[i] = seen;
            let passer = listen(&seen?, cars, *length, [eye, view.eye.direction()], self.velocity);
            // Only the side of the platform opens.
            let doors = match i {
                0 => open(other),
                1 => open(passing),
                _ => guest.map_or(0., |t| t.doors[0].max(t.doors[1])),
            };
            let alike = passer.alike && (i != 0 || view.flying());
            let wall = ear.map_or(0., |(s, x)| s.wall(track(c, *who, cars, view, s), x, 0.));
            Some(Passer { level: passer.level * through, wall, doors, alike, ..passer })
        })
    }
}

/// Across the track, where the nearest car is. One that is still to come, or
/// gone, will be or was on its own track beside the platform.
fn track(c: &Course, who: Who, cars: &[Car], view: &View, screens: &Screens) -> f64 {
    let d = if view.flying() { view.flight.distance } else { view.eye_distance };
    let eye = view.eye.position;
    let far = |p: &[f64; 3]| (p[0] - eye.x).hypot(p[2] - eye.z);
    let Some(p) = cars.iter().map(|c| c.1).min_by(|a, b| far(a).total_cmp(&far(b))) else { return 0. };
    let here = c.frame(d);
    let at = d + (p[0] - here.x) * here.dx + (p[2] - here.z) * here.dz;
    match who {
        Who::Opposing if !screens.beside(at) => gap_at(c, d),
        Who::Overtaking if !screens.beside(at) => siding_at(c, d),
        _ => lateral(c, at, [p[0], p[2]]),
    }
}

fn follow(last: Option<Seen>, who: Who, cars: &[Car], dt: f64) -> Option<Seen> {
    let &(car, position, _) = cars.first()?;
    let fresh = Seen { who, car, position, velocity: [0.; 3], speed: 0., gain: 0. };
    let Some(last) = last else { return Some(fresh) };
    // Another car may be the first one in sight now.
    let same = cars.iter().find(|c| c.0 == last.car);
    if dt.abs() < 1e-4 {
        return Some(last);
    }
    let Some((_, now, _)) = same.filter(|_| dt > 0.) else {
        return Some(Seen { velocity: last.velocity, speed: last.speed, gain: last.gain, ..fresh });
    };
    let velocity: [f64; 3] = std::array::from_fn(|k| (now[k] - last.position[k]) / dt);
    let speed = velocity.iter().map(|v| v * v).sum::<f64>().sqrt();
    // The next one of the timetable, in the place of the last.
    if speed > 90. {
        return Some(fresh);
    }
    let gain = if last.speed == 0. && speed > 2. { 0. } else { ((speed - last.speed) / dt).clamp(-3., 3.) };
    let gain = last.gain + (1. - (-3. * dt).exp()) * (gain - last.gain);
    Some(Seen { car, position, velocity, speed, gain, who })
}

/// Every bogie is a source of its own.
fn listen(seen: &Seen, cars: &[Car], length: f64, [eye, facing]: [Vector3; 2], own: [f64; 3]) -> Passer {
    let past: [f64; 3] = std::array::from_fn(|k| seen.velocity[k] - own[k]);
    let right = {
        let l = facing.x.hypot(facing.z).max(1e-6);
        [-facing.z / l, facing.x / l]
    };
    let (mut power, mut side, mut closing, mut nearest) = (0., 0., 0., f64::INFINITY);
    for (_, p, yaw) in cars {
        for along in [-0.34 * length, 0.34 * length] {
            let to = [p[0] + along * yaw.sin() - eye.x, p[1] - eye.y, p[2] + along * yaw.cos() - eye.z];
            let r = to.iter().map(|v| v * v).sum::<f64>();
            let (share, far) = (1. / (r + 9.), r.sqrt().max(1.));
            power += share;
            side += share * (to[0] * right[0] + to[2] * right[1]) / far;
            closing -= share * to.iter().zip(past).map(|(a, v)| a * v).sum::<f64>() / far;
            nearest = far.min(nearest);
        }
    }
    Passer {
        level: (power / 0.063).sqrt().min(1.2),
        speed: seen.speed,
        closing: closing / power,
        gain: seen.gain,
        beside: ((26. - nearest) / 16.).clamp(0., 1.),
        pan: 0.7 * side / power,
        length,
        alike: !matches!(seen.who, Who::Intercity(_)),
        wall: 0.,
        doors: 0.,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::v3;

    /// Ten cars pass at 20 m/s, four metres to the right of a listener who
    /// looks along the track.
    #[test]
    fn a_train_comes_and_goes() {
        let (eye, facing) = (v3(0., 1.6, 0.), v3(0., 0., 1.));
        let mut seen = None;
        let mut rows = vec![];
        for tick in 0..600 {
            let head = 300. - tick as f64;
            let cars: Vec<Car> = (0..10).map(|i| (i, [-4., 0., head + 20. * i as f64], 0.)).collect();
            seen = follow(seen, Who::Overtaking, &cars, 0.05);
            rows.push((head, listen(&seen.unwrap(), &cars, 20., [eye, facing], [0.; 3])));
        }
        let at = |head: f64| rows.iter().find(|r| r.0 == head).unwrap().1;
        let (before, beside, after) = (at(200.), at(-90.), at(-290.));
        println!("{before:?}\n{beside:?}\n{after:?}");
        assert!((beside.speed - 20.).abs() < 1e-6 && beside.gain.abs() < 1e-6);
        assert!((0.9..1.15).contains(&beside.level) && beside.beside == 1. && beside.pan > 0.3);
        assert!(before.level < 0.15 && before.closing > 19. && before.beside == 0.);
        assert!(after.level < 0.35 && after.closing < -19.);
        // The next train takes its place without a rush.
        let far = [(0, [-4., 0., 900.], 0.)];
        assert_eq!(follow(seen, Who::Overtaking, &far, 0.05).unwrap().speed, 0.);
    }

    /// Timetabled trips in the front car, from the first station on.
    #[test]
    fn expresses_and_intercity_trains_pass_on_real_trips() {
        use crate::scene::world::view::Mode;
        use crate::seoul::network::{Database, departure};
        use crate::seoul::service::{Booking, read_runs, runs_file};
        use crate::simulation::{self, Simulation};
        use std::sync::Arc;
        let file = |name: &str| crate::seoul::city::read(&format!("data/{name}")).unwrap();
        let db = Database::read(&file("seoul.json")).unwrap();
        // The line, which of the trains, and how fast it may go by.
        for (key, slot, speeds) in [("K9", 1, 12. ..19.), ("K1S", 2, 10. ..60.)] {
            let runs = read_runs(&file(&runs_file(key, 0.)), key).unwrap();
            let passed = |calls: &[crate::seoul::service::Call]| calls.iter().filter(|c| c.pass_at.is_some_and(|t| t != 0.)).count();
            // By day, when the intercity trains run.
            let run = runs.iter().filter(|r| (36_000. ..50_000.).contains(&r.calls[0].dep)).max_by_key(|r| (passed(&r.calls), r.calls.len())).unwrap().clone();
            println!("{key} {} {} stops, passed at {}", run.number, run.calls.len(), passed(&run.calls));
            let index = run.calls[0].station as usize;
            let dir = run.dir;
            let booking = Booking { run, day: 0., at: 0, runs: runs.clone() };
            let (plan, tracks) = departure(&db, key, index, dir, Some(&booking), None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let mut sim = Simulation::new(c.clone(), Arc::new(plan), simulation::Mode::Ride).unwrap();
            let mut view = View::new(&c, Mode::Cab, 1.6);
            let mut traffic = Traffic::new(&c, sim.position, 0., None);
            let mut intercity = intercity::IntercityTraffic::new(&c);
            let mut neighbours = Neighbours::default();
            let (mut best, mut jump, mut before, mut heard) = (Passer::default(), 0_f64, 0., 0);
            for _ in 0..4000 * 20 {
                sim.step(0.05);
                sim.events.clear();
                traffic.update(&c, sim.plan.service.as_deref(), sim.position, sim.elapsed, None, None);
                if let Some(list) = &mut intercity {
                    list.update(&sim.state(), &[], None);
                }
                let p = c.frame(sim.position + c.half_train - 2.);
                view.eye.position = v3(p.x, p.y + 2.5, p.z);
                let guests = intercity.as_ref().map_or(&[][..], |list| list.trains());
                let passer = neighbours.hear(&c, &view, &traffic, guests, sim.elapsed, None)[slot];
                let level = passer.map_or(0., |p| p.level);
                jump = jump.max((level - before).abs());
                before = level;
                heard += usize::from(level > 0.3);
                if let Some(p) = passer.filter(|p| p.level > best.level) {
                    best = p;
                }
            }
            println!("{key}: {:.1} s heard, largest step {jump:.2}, {best:?}", heard as f64 / 20.);
            assert!(best.level > 0.5 && heard > 100, "{key}");
            assert!(speeds.contains(&best.speed), "{key} {}", best.speed);
            // One stands beside the listener and opens its doors.
            let at = view.eye.position;
            let pose = intercity::CarPose { car: 0, position: [at.x + 4., at.y, at.z], rotation: [0.; 3] };
            let guest = intercity::Train { id: intercity::TrainId::Road(0), kind: crate::seoul::intercity_schedule::IntercityKind::Ktx, cars: vec![pose], doors: [0., 0.4], edge: None };
            let all = neighbours.hear(&c, &view, &traffic, &[guest], sim.elapsed + 0.05, None);
            assert!(all[2].is_some_and(|p| p.doors == 0.4));
            // So does the train of the other direction, but not one that runs.
            let pose = CarPose { car: 0, wire: c.line.train.wire, position: [at.x + 4., at.y, at.z], rotation: [0.; 3] };
            traffic.other = Shown { cars: vec![pose], updated: true, ..Shown::default() };
            traffic.other.motion.right = 0.3;
            let hear = |n: &mut Neighbours, t: &Traffic, at| n.hear(&c, &view, t, &[], at, None)[0];
            assert!(hear(&mut neighbours, &traffic, sim.elapsed + 0.1).is_some_and(|p| p.doors == 0.3 && p.level > 0.1 && !p.alike));
            traffic.other.motion.speed = 30.;
            assert!(hear(&mut neighbours, &traffic, sim.elapsed + 0.15).is_none());
        }
    }
}
