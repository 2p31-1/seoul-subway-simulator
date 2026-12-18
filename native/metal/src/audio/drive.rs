//! What the web Simulation and acousticFrame (src/audio.ts) tell the mixer,
//! derived from the native simulation. It closes its doors in one step, so
//! the web's 3.6 s door cycle runs on the audio clock instead.
use super::{
    engine::Command,
    rail::{Camera, Event, Frame, Mixer, Train},
};
use crate::{Drive, Route, View, announcement, sim::STOP_TOLERANCE};

/// Seconds from the closing command to the mechanical lock.
const LOCK: f64 = 3.6;
const BUZZER: f64 = 0.8;

/// Events of the trip with the index of the stop they concern.
#[derive(Default)]
pub(crate) struct Journey {
    route: Option<(String, i32)>,
    previous: f64,
    doors: bool,
    notch: i32,
    /// Where the train last left a platform, while it is running.
    running: Option<f64>,
    stop: usize,
    announced: Option<usize>,
}

impl Journey {
    /// True when the train was placed on another route or position.
    pub(crate) fn moved(&self, d: &Drive, r: &Route) -> bool {
        self.route
            .as_ref()
            .is_none_or(|(code, dir)| *code != r.code || *dir != r.dir)
            || (self.previous - d.position).abs() > 15.
    }

    pub(crate) fn standing(&self) -> bool {
        self.running.is_none()
    }

    pub(crate) fn step(&mut self, d: &Drive, r: &Route) -> Vec<(Event, usize)> {
        let mut events = Vec::new();
        let at = r
            .stops
            .iter()
            .position(|s| s.serve && (f64::from(s.d) - d.position).abs() <= STOP_TOLERANCE)
            .filter(|_| d.speed == 0.);
        if self.moved(d, r) {
            *self = Self {
                route: Some((r.code.clone(), r.dir)),
                doors: d.doors,
                notch: d.notch,
                running: at.is_none().then_some(d.position),
                stop: at.unwrap_or_else(|| r.nearest_departure(d.position)),
                ..Self::default()
            };
        }
        self.previous = d.position;
        if d.notch <= -9 && self.notch > -9 {
            events.push((Event::Brake, self.stop));
        }
        self.notch = d.notch;
        if let (Some(start), Some(i)) = (self.running, at)
            && d.notch <= 0
        {
            self.running = None;
            self.stop = i;
            if (d.position - start).abs() > STOP_TOLERANCE {
                events.push((Event::Arrival, i));
            }
        }
        if d.doors != self.doors {
            self.doors = d.doors;
            let event = if d.doors { Event::Unlock } else { Event::Close };
            events.push((event, self.stop));
        }
        if self.running.is_none() && !d.doors && (d.speed > 0. || d.notch > 0 && d.traction_ready())
        {
            self.running = Some(d.position);
            self.announced = None;
            events.push((Event::Depart, self.stop));
        }
        if self.running.is_some() && d.speed > 0.5 && d.reverser > 0 {
            let next = r
                .stops
                .iter()
                .position(|s| s.serve && f64::from(s.d) > d.position + STOP_TOLERANCE);
            if let Some(i) = next.filter(|&i| self.announced != Some(i)) {
                // Leave time for the interchange motif, both languages and
                // door side.
                let lead = if announcement::interchange(r, i) {
                    30.
                } else {
                    21.
                };
                if f64::from(r.stops[i].d) - d.position < (d.speed * lead).max(95.) {
                    self.announced = Some(i);
                    events.push((Event::Approach, i));
                }
            }
        }
        events
    }
}

// Port of src/seoul/brake-blend.ts: normalised effort and cylinder pressures
// in kPa of a representative formation, in lead-to-rear order.
struct Blend {
    motors: Vec<bool>,
    cylinder: Vec<f64>,
    share: f64,
    regen: f64,
    air: f64,
}

impl Blend {
    fn new(code: &str, cars: usize) -> Self {
        let roles = match cars {
            10 if code == "K4" => "TMMTMMTMMT",
            10 => "TMMTMTTMMT",
            8 => "TMMTTMMT",
            6 => "TMMTMT",
            4 => "TMMT",
            _ => "",
        };
        let mut motors: Vec<_> = roles.bytes().map(|b| b == b'M').collect();
        motors.resize(cars, true);
        Self {
            share: motors.iter().filter(|m| **m).count() as f64 / cars as f64,
            cylinder: vec![0.; cars],
            motors,
            regen: 0.,
            air: 0.,
        }
    }

    fn update(&mut self, demand: f64, kmh: f64, emergency: bool) {
        // KSR2014A097 gives an example of fading from 11 to 4 km/h.
        // Motor cars take a share of the trailers' effort before air fills in.
        let fade = if emergency {
            0.
        } else {
            ((kmh - 4.) / 7.).clamp(0., 1.)
        };
        let electric = (demand * 0.8 / self.share).min(1.) * fade;
        self.regen = electric * self.share;
        self.air = demand - self.regen;
        let motor = (demand - electric).max(0.);
        let trailer = if self.share == 1. {
            0.
        } else {
            (self.air - motor * self.share) / (1. - self.share)
        };
        for (cylinder, is_motor) in self.cylinder.iter_mut().zip(&self.motors) {
            *cylinder = if emergency {
                440.
            } else {
                360. * if *is_motor { motor } else { trailer }
            };
        }
    }
}

/// The current ride as the mixer hears it.
#[derive(Default)]
pub(super) struct Ride {
    journey: Journey,
    blend: Option<Blend>,
}

impl Ride {
    pub(super) fn step(&mut self, d: &Drive, r: &Route, volume: f64) -> Vec<Command> {
        let mut commands = Vec::new();
        let start = self.journey.moved(d, r);
        if start {
            let (code, number) = announcement::train(r);
            let mut mixer = Mixer::new(
                f64::from(super::RATE),
                &Train {
                    code,
                    number,
                    length: f64::from(r.car_length),
                },
            );
            // The app redraws a standing train about once a second.
            mixer.patience = 3.;
            commands.push(Command::Ride(Some(Box::new(mixer))));
            self.blend = Some(Blend::new(code, r.cars));
        }
        let events = self.journey.step(d, r);
        let blend = self.blend.get_or_insert_with(|| Blend::new("", r.cars));
        let manual = (f64::from(-d.notch) / 8.).clamp(0., 1.);
        let emergency = d.notch <= -9;
        let demand = if emergency {
            1.
        } else if self.journey.standing() {
            manual.max(0.28)
        } else {
            manual
        };
        blend.update(demand, d.speed * 3.6, emergency);
        let at = d.elapsed;
        commands.push(Command::Frame(Frame {
            drive: !self.journey.standing(),
            ..frame(d, r, blend, volume)
        }));
        // Placed at a closed door: only the buzzer is still due.
        if start && self.journey.standing() && !d.doors && d.buzzer > 0. {
            commands.push(Command::Event(Event::Buzzer, at + d.buzzer - BUZZER, 1.));
        }
        for (event, stop) in events {
            let side = f64::from(r.stops[stop].side);
            commands.push(Command::Event(event, at, side));
            match event {
                Event::Unlock => commands.push(Command::Doors(true, at)),
                Event::Close => {
                    commands.push(Command::Doors(false, at));
                    commands.push(Command::Event(Event::Buzzer, at + LOCK, side));
                }
                _ => (),
            }
        }
        commands
    }
}

fn frame(d: &Drive, r: &Route, blend: &Blend, volume: f64) -> Frame {
    let camera = match d.view {
        View::Cab => Camera::Cab,
        View::Front => Camera::Front,
        View::Saloon => Camera::Passenger,
        View::Chase | View::Drone | View::Platform => Camera::Exterior,
    };
    // The native saloon and cab are both in the leading car.
    let car = 0;
    let (length, half) = (
        f64::from(r.car_length),
        f64::from(r.car_length) * r.cars as f64 / 2.,
    );
    let place = place(r, d.position, car, camera);
    // A detached camera hears the nearest car fade with distance.
    let audible = if matches!(d.view, View::Drone | View::Platform) {
        let eye = d.camera(r).0;
        let nearest = (0..r.cars)
            .map(|i| {
                let centre = d.position + half - length * (i as f64 + 0.5);
                r.sample(centre as f32).p.distance_squared(eye)
            })
            .fold(f32::INFINITY, f32::min);
        (25. / f64::from(nearest + 1.).sqrt()).min(1.)
    } else {
        1.
    };
    let paused = d.paused || d.menu || d.help;
    Frame {
        at: d.elapsed,
        speed: d.speed,
        camera,
        half,
        rate: 1.,
        paused,
        volume: if d.muted { 0. } else { volume * audible },
        power: f64::from(d.notch.max(0)) / 5.,
        regen: blend.regen,
        air: blend.air,
        car,
        motor: blend.motors[car],
        cylinder: blend.cylinder[car],
        doors: f64::from(d.doors),
        notch: d.notch,
        ..place
    }
}

// The simulation tracks the centre of the whole formation. Position acoustic
// changes at the selected car, particularly when passing a tunnel portal.
fn place(r: &Route, position: f64, car: usize, camera: Camera) -> Frame {
    let length = f64::from(r.car_length);
    let half = length * r.cars as f64 / 2.;
    let centre = position + half - length * (car as f64 + 0.5);
    let ear = centre
        + if matches!(camera, Camera::Cab | Camera::Front) {
            length * 0.4
        } else {
            0.
        };
    let nearest = r
        .stops
        .iter()
        .min_by(|a, b| {
            let gap = |d: f32| (f64::from(d) - ear).abs();
            gap(a.d).total_cmp(&gap(b.d))
        })
        .expect("a route has stops");
    let clearance = (ear - f64::from(nearest.d)).abs() - f64::from(nearest.length) / 2.;
    let curve = |d| curvature(r, centre + d);
    Frame {
        position: centre,
        ear_offset: ear - position,
        station: ((25. - clearance) / 36.).clamp(0., 1.),
        clearance,
        tunnel: r.sample(ear as f32).tunnel,
        curve: (curve(-5.) + 2. * curve(0.) + curve(5.)) * 0.25,
        side: f64::from(nearest.side),
        ..Frame::default()
    }
}

// Heading change per metre, positive to the left, over the web Course's
// fourteen-step baseline of 28 m.
fn curvature(r: &Route, d: f64) -> f64 {
    let heading = |d: f64| {
        let f = r.sample(d as f32).f;
        f64::from(-f.x).atan2(f64::from(-f.z))
    };
    let turn = heading(d + 14.) - heading(d - 14.);
    let full = std::f64::consts::TAU;
    (turn - (turn / full).round() * full) / 28.
}

#[cfg(test)]
mod tests;
