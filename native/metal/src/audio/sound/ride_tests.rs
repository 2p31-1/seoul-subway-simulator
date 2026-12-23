//! Rides of the ported simulation, rendered to memory without any web code
//! in between, against the web's simulation and mixer.
use std::sync::Arc;
use super::*;
use crate::audio::rail::{
    Camera, Cause, as_web,
    parity::{compare, floats, web_output},
};
use seoul_port::{
    course::Course,
    lines::Journey,
    seoul::network::{Database, departure},
    simulation::{Mode, Phase},
};
use std::sync::OnceLock;

fn database() -> &'static Arc<Database> {
    static DATA: OnceLock<Arc<Database>> = OnceLock::new();
    DATA.get_or_init(|| {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../public/data/seoul.json");
        Database::read(&std::fs::read(file).unwrap()).unwrap()
    })
}

fn trip(key: &str, station: &str, vehicle: Option<&str>) -> Simulation {
    let db = database();
    let stops = &db.route(key).stops;
    let at = stops.iter().position(|s| s.name == station).unwrap();
    let (plan, tracks): (Journey, _) = departure(db, key, at, 1., None, vehicle);
    let course = Arc::new(Course::new(&plan.line, 1., &tracks));
    Simulation::new(course, Arc::new(plan), Mode::Drive).unwrap()
}

/// `cruise` of scripts/audio-parity.mjs.
fn cruise(sim: &mut Simulation, kmh: f64, notch: i32, ahead: f64) {
    sim.phase = Phase::Driving;
    sim.doors = 0.;
    sim.buzzer = 0.;
    sim.position += ahead;
    sim.speed = kmh / 3.6;
    sim.notch = notch;
}

struct Ride {
    sound: Sound,
    sim: Simulation,
    events: Vec<(f64, Event)>,
    captions: Vec<(f64, String)>,
    now: f64,
    tick: u32,
}

impl Ride {
    fn new(sim: Simulation, speech: Speech) -> Self {
        let mut sound = Sound::offline();
        sound.speech = speech;
        sound.depart(&sim.plan.line, 0.);
        Self {
            sound,
            sim,
            events: Vec::new(),
            captions: Vec::new(),
            now: 0.,
            tick: 0,
        }
    }
    fn step(&mut self, hearing: &Hearing) {
        let t = f64::from(self.tick) / 60.;
        if !hearing.paused {
            self.sim.step((t - self.now) * hearing.rate);
        }
        self.now = t;
        self.tick += 1;
        let events = std::mem::take(&mut self.sim.events);
        self.events.extend(events.iter().map(|e| (t, e.0)));
        for event in events {
            self.sound.event(event, &self.sim, t);
        }
        self.sound.mix(&self.sim, hearing, t);
        let caption = self.sound.caption_text();
        if self.captions.last().map_or("", |c| c.1.as_str()) != caption {
            self.captions.push((t, caption));
        }
        self.sound.advance(1. / 60.);
    }
}

fn hearing(listener: Camera) -> Hearing {
    Hearing {
        listener,
        paused: false,
        volume: 0.74,
        rate: 1.,
        car: 0,
        passing: f64::INFINITY,
        after: 0.,
        quiet: false,
    }
}

type Script = fn(&mut Simulation, f64, &mut Hearing);

/// The scenarios of scripts/audio-parity.mjs, once more in Rust.
#[test]
fn a_ported_ride_sounds_like_the_web() {
    let cruising = |key, station, vehicle, kmh, notch, ahead| {
        let mut sim = trip(key, station, vehicle);
        cruise(&mut sim, kmh, notch, ahead);
        sim
    };
    let scenarios: [(&str, Simulation, Camera, Script); 8] = [
        (
            "k3-oksu-power",
            trip("K3", "옥수", None),
            Camera::Cab,
            |sim, t, _| {
                if t == 0. {
                    sim.use_door();
                }
                if t >= 4.6 {
                    sim.set_notch(if sim.velocity() < 60. { 5 } else { 0 });
                }
            },
        ),
        (
            "k1-312025-brake",
            cruising("K1", "용산", Some("312025"), 60., -5, 300.),
            Camera::Passenger,
            |_, _, h| h.car = 1,
        ),
        (
            "k4-rates",
            trip("K4", "사당", None),
            Camera::Window,
            |sim, t, h| {
                if t == 0. || t == 3. {
                    sim.use_door();
                }
                h.rate = if t < 0.6 {
                    1.
                } else if t < 1. {
                    2.
                } else {
                    4.
                };
                h.paused = t > 4.2 && t < 4.6;
            },
        ),
        (
            "k2-crossing",
            cruising("K2", "강남", None, 54., 0, 350.),
            Camera::Passenger,
            |sim, t, h| {
                use Camera::*;
                h.listener = [Passenger, Window, Cab, Front, Exterior][((t / 2.) as usize).min(4)];
                h.car = if t < 4. { 3 } else { 0 };
                h.passing = (170. - 38. * t).abs();
                if t == 7. {
                    sim.set_notch(-9);
                }
            },
        ),
        (
            "k1-regen-cutout",
            cruising("K1", "서울역", Some("312014"), 42., -6, 300.),
            Camera::Cab,
            |sim, t, _| {
                if t == 2. {
                    sim.toggle_regen();
                }
            },
        ),
        (
            "derail-overspeed",
            cruising("K1", "용산", None, 90., 0, 400.),
            Camera::Cab,
            |sim, t, _| {
                if t == 0.5 {
                    sim.derail(Cause::Overspeed, 0, 1.);
                }
            },
        ),
        (
            "derail-collision",
            cruising("K1", "용산", None, 90., 0, 400.),
            Camera::Cab,
            |sim, t, _| {
                if t == 0.5 {
                    sim.derail(Cause::Collision, 1, -1.);
                }
            },
        ),
        (
            "derail-buffer",
            cruising("K1", "용산", None, 90., 0, 400.),
            Camera::Cab,
            |sim, t, _| {
                if t == 0.5 {
                    sim.derail(Cause::Buffer, 2, 1.);
                }
            },
        ),
    ];
    let dir = web_output("ride", &scenarios.each_ref().map(|s| s.0));
    for (name, sim, camera, script) in scenarios {
        let web = floats(&std::fs::read(dir.join(format!("{name}.f32"))).unwrap());
        // Without voices. Only music could join the train.
        let mut ride = as_web(|| Ride::new(sim, Speech::default()));
        let mut h = hearing(camera);
        while ride.sound.samples().len() < web.len() {
            let t = f64::from(ride.tick) / 60.;
            script(&mut ride.sim, t, &mut h);
            ride.step(&h);
        }
        // Transfer music before an interchange is not part of the mixer.
        let approach = ride.events.iter().find(|e| e.1 == Event::Approach);
        let end = approach.map_or(web.len(), |e| (e.0 * 48000.) as usize / BLOCK * BLOCK * 2);
        let end = end.min(web.len());
        let (peak, bands, level) = compare(&web[..end], &ride.sound.samples()[..end]);
        println!(
            "{name}: {:.1} s, max |delta| {peak:.2e}, worst band {bands:.4} dB, RMS {level:.3}",
            end as f64 / 96e3
        );
        assert!(
            end > 96000 * 4 && level > 0.003 && peak < 3e-5 && bands < 0.01,
            "{name}"
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}

/// A whole leg with a tone in place of the voices.
#[test]
fn a_ported_ride_announces_its_stops() {
    let mut ride = Ride::new(trip("K3", "잠원", None), Speech::canned(5.));
    ride.sim.mode = Mode::Ride;
    let h = hearing(Camera::Cab);
    while ride.tick < 60 * 200 && !ride.events.iter().any(|e| e.1 == Event::Arrival) {
        ride.step(&h);
    }
    let at = |name| ride.events.iter().find(|e| e.1 == name).unwrap().0;
    let heard = |from: f64, to: f64| {
        let i = |t: f64| (t * 48000.) as usize * 2;
        let part = &ride.sound.samples()[i(from)..i(to)];
        (part.iter().map(|&x| f64::from(x).powi(2)).sum::<f64>() / part.len() as f64).sqrt()
    };
    let approach = at(Event::Approach);
    // Music, then five seconds of Korean and after a pause of English.
    assert!(ride.captions.is_empty());
    assert!(heard(approach + 0.5, approach + 3.) > 0.02);
    for voice in [approach + 3.5, approach + 3.4 + 5.3] {
        assert!(heard(voice, voice + 4.5) > 0.3, "{voice}");
    }
    assert!(heard(approach + 14., approach + 15.) < 0.2);
}

/// Without a voice the same text is shown.
#[test]
fn a_ride_without_voices_shows_captions() {
    let mut ride = Ride::new(trip("K3", "옥수", None), Speech::default());
    let mut h = hearing(Camera::Cab);
    for tick in 0..60 * 12 {
        if tick == 60 {
            ride.sim.use_door();
        }
        h.paused = tick > 60 * 3;
        ride.step(&h);
    }
    let shown: Vec<_> = ride.captions.iter().map(|c| c.1.as_str()).collect();
    assert_eq!(shown, ["출입문 닫습니다.\nDoors closing.", ""]);
    // The wait for a voice, as in a browser without any.
    assert!(
        (ride.captions[0].0 - 1.9).abs() < 0.05,
        "{:?}",
        ride.captions
    );
}

/// iOS may take minutes to list its voices. The ride goes on without them
/// and speaks from the moment they are there.
#[test]
fn voices_may_come_after_the_departure() {
    let mut late = Speech::canned(2.);
    late.late = true;
    let mut ride = Ride::new(trip("K3", "옥수", None), late);
    let h = hearing(Camera::Cab);
    let mut lines = Vec::new();
    for tick in 0..60 * 12 {
        if tick == 60 {
            ride.sim.use_door();
        }
        // Half a second into the wait of the first line.
        ride.sound.speech.late = tick < 90;
        ride.step(&h);
        let at = f64::from(tick) / 60.;
        lines.extend(ride.sound.news.iter().map(|n| (at, n.1)));
    }
    assert!(ride.captions.is_empty(), "{:?}", ride.captions);
    let begun = lines.iter().find(|l| l.1 == Progress::Start).unwrap().0;
    assert!((begun - 1.5).abs() < 0.1, "{lines:?}");
    // The switch for captions follows the last list, not an earlier one.
    assert_eq!(ride.sound.voiced(), Some(true));
    ride.sound.voiced = Some((0, false));
    assert_eq!(ride.sound.voiced(), Some(true));
}
