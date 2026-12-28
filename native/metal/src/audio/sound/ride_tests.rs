//! Rides of the simulation, rendered to memory.
use std::sync::Arc;
use super::*;
use crate::audio::rail::Camera;
use seoul_port::{
    course::Course,
    lines::Journey,
    seoul::network::{Database, departure},
    simulation::Mode,
};
use std::sync::OnceLock;

fn database() -> &'static Arc<Database> {
    static DATA: OnceLock<Arc<Database>> = OnceLock::new();
    DATA.get_or_init(|| {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/seoul.json");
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
        chosen: 0.74,
        rate: 1.,
        car: 0,
        passing: f64::INFINITY,
        after: 0.,
        quiet: false,
    }
}

type Script = fn(&mut Simulation, f64, &mut Hearing);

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

/// Outside the train the same line is not written either, and it is there
/// again when one is back.
#[test]
fn captions_are_shown_in_the_train() {
    use seoul_port::around::Around;
    let mut ride = Ride::new(trip("K3", "옥수", None), Speech::default());
    let h = hearing(Camera::Cab);
    for tick in 0..60 * 4 {
        if tick == 60 {
            ride.sim.use_door();
        }
        // The caption comes after 1.9 s, see above.
        let address = if (150..180).contains(&tick) { 0.1 } else { 1. };
        ride.sound.around(Around { address, ..Around::default() });
        ride.step(&h);
    }
    let shown: Vec<_> = ride.captions.iter().map(|c| (c.0, !c.1.is_empty())).collect();
    assert!(matches!(shown[..], [(a, true), (b, false), (c, true), ..] if a < 2.1 && b == 2.5 && c == 3.), "{shown:?}");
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
