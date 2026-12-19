//! Ported scene code in place of web modules. While the web scene still
//! supplies the rest, every packet says which 60 m chunks must be present
//! (`native`, see docs/metal-parity/host.md). This keeps the models in the
//! renderer in step with that list. It goes away with the web scene, when
//! `seoul_port::scene::world` decides by itself.
use seoul_port::course::Course;
use seoul_port::material::Surfaces;
use seoul_port::model::SceneSink;
use seoul_port::scene::gyeongwon_river::CrossingMotion;
use seoul_port::scene::street_finish::street_materials;
use seoul_port::scene::signal_traffic::{Estimates, SignalState};
use seoul_port::scene::way::track_section;
use seoul_port::scene::wayside::Lamps;
use seoul_port::scene::world::pieces::Pieces;
use seoul_port::scene::world::stream::SECTION;
use seoul_port::seoul::network::{Database, departure};
use seoul_port::seoul::service::{Booking, Service, read_runs, runs_file};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// The field `native` of a packet.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Wanted {
    pub modules: Vec<String>,
    /// Chunk numbers in the order the web added them.
    #[serde(default)]
    pub track: Vec<i64>,
    /// Indices of the stations that are complete.
    #[serde(default)]
    pub stations: Vec<i64>,
    pub signal: Signal,
    /// Present when the trip is new.
    #[serde(default)]
    pub trip: Option<Trip>,
}
/// What signals and crossings read of the simulation.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Signal {
    pub position: f64,
    pub elapsed: f64,
    pub service_time: f64,
    pub last: usize,
    pub current: usize,
    pub stopped: bool,
    pub closed: bool,
    pub departure_time: Option<f64>,
}
/// What the web passed to `departure` of network.ts.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Trip {
    pub key: String,
    pub index: usize,
    pub dir: f64,
    #[serde(default)]
    pub vehicle: Option<String>,
    #[serde(default)]
    pub booking: Option<Booked>,
}
/// A train of the timetable: `runs[run]` of the file for that day.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct Booked {
    pub day: f64,
    pub run: usize,
    /// Which call of the run the trip starts from.
    pub at: usize,
}

/// The parts of a chunk that move.
#[derive(Default)]
struct Moving {
    lamps: Option<Lamps>,
    crossing: Option<CrossingMotion>,
}
struct Ported {
    course: Arc<Course>,
    service: Option<Arc<Service>>,
    kit: Arc<Surfaces>,
    sections: Pieces<i64>,
    /// Filled by the worker threads before the model comes out.
    moving: Arc<Mutex<HashMap<i64, Moving>>>,
    asked: Vec<i64>,
    estimates: Estimates,
}

pub struct Swap {
    data: PathBuf,
    database: Option<Arc<Database>>,
    trip: Option<Ported>,
}

impl Swap {
    /// `public` is the folder the web scene reads its files from.
    pub fn new(public: &Path) -> Self {
        Self { data: public.join("data"), database: None, trip: None }
    }

    /// Bring the renderer in step with a packet it has just taken in.
    /// `surfaces` hands it the materials of a new trip. `wait` blocks until
    /// every chunk is there, for the first frame and for captures.
    /// Returns how many chunks are still being built.
    pub fn follow<S: SceneSink>(
        &mut self,
        packet: &[u8],
        sink: &mut S,
        surfaces: impl FnOnce(&mut S, Arc<Surfaces>),
        wait: bool,
    ) -> Result<usize, String> {
        let wanted = wanted(packet)?;
        if self.open(wanted.as_ref(), sink)? {
            surfaces(sink, self.trip.as_ref().unwrap().kit.clone());
        }
        Ok(self.apply(wanted.as_ref(), sink, wait))
    }

    /// Prepare a new trip if the packet brings one, and drop the last one.
    fn open(&mut self, wanted: Option<&Wanted>, sink: &mut dyn SceneSink) -> Result<bool, String> {
        let new = wanted.map(|w| w.trip.as_ref());
        if let Some(None) = new {
            return Ok(false);
        }
        if let Some(mut old) = self.trip.take() {
            old.sections.dispose(sink);
        }
        let Some(Some(trip)) = new else { return Ok(false) };
        self.trip = Some(self.start(trip)?);
        Ok(true)
    }

    fn file(&self, name: &str) -> Result<Vec<u8>, String> {
        let path = self.data.join(name);
        std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
    }

    fn start(&mut self, trip: &Trip) -> Result<Ported, String> {
        if self.database.is_none() {
            let file = self.file("seoul.json")?;
            self.database = Some(Database::read(&file).map_err(|e| format!("seoul.json: {e}"))?);
        }
        let database = self.database.as_ref().unwrap();
        let booking = trip.booking.map(|b| -> Result<Booking, String> {
            let name = runs_file(&trip.key, b.day);
            let runs = read_runs(&self.file(&name)?, &trip.key).map_err(|e| format!("{name}: {e}"))?;
            let run = runs.get(b.run).ok_or("시각표에 없는 열차")?.clone();
            Ok(Booking { run, day: b.day, at: b.at, runs })
        });
        let booking = booking.transpose()?;
        let (plan, tracks) =
            departure(database, &trip.key, trip.index, trip.dir, booking.as_ref(), trip.vehicle.as_deref());
        let course = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
        let kit = Surfaces::open();
        // The city of the web scene makes these first; the verge asks for them.
        street_materials(&kit);
        let moving = Arc::<Mutex<HashMap<i64, Moving>>>::default();
        let make = {
            let (course, kit, moving) = (course.clone(), kit.clone(), moving.clone());
            move |i: i64| {
                let (a, z) = (i as f64 * SECTION, (i + 1) as f64 * SECTION);
                let mut made = track_section(&course, &kit, a, z);
                // The lamps and barriers find their draws in the finished model.
                let crossing = (course.line.code == "Kc")
                    .then(|| CrossingMotion::new(&course, a, z, &mut made.model))
                    .flatten();
                moving.lock().unwrap().insert(i, Moving { lamps: made.lamps, crossing });
                made.model
            }
        };
        let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
        let sections = Pieces::new(&kit, (cores / 2).clamp(1, 4), make);
        Ok(Ported { course, service: plan.service, kit, sections, moving, asked: vec![], estimates: Estimates::default() })
    }

    fn apply(&mut self, wanted: Option<&Wanted>, sink: &mut dyn SceneSink, wait: bool) -> usize {
        let (Some(wanted), Some(trip)) = (wanted, &mut self.trip) else { return 0 };
        let track: &[i64] = if wanted.modules.iter().any(|m| m == "track") { &wanted.track } else { &[] };
        let gone: Vec<i64> = trip.asked.iter().copied().filter(|i| !track.contains(i)).collect();
        let new: Vec<i64> = track.iter().copied().filter(|i| !trip.asked.contains(i)).collect();
        trip.sections.change(gone.iter().copied(), [], sink);
        {
            let mut moving = trip.moving.lock().unwrap();
            gone.iter().for_each(|i| drop(moving.remove(i)));
        }
        trip.sections.change([], new, sink);
        trip.sections.collect(wait, sink);
        trip.asked = track.to_vec();
        trip.animate(&wanted.signal, sink);
        trip.sections.pending()
    }
}

/// Only `native` is read; the renderer has its own parser for the rest.
fn wanted(packet: &[u8]) -> Result<Option<Wanted>, String> {
    #[derive(Deserialize)]
    struct Head {
        native: Option<Wanted>,
    }
    let size = packet.get(4..8).map_or(0, |n| u32::from_le_bytes(n.try_into().unwrap()) as usize);
    let text = packet.get(16..16 + size).ok_or("짧은 묶음")?;
    let head: Head = serde_json::from_slice(text).map_err(|e| format!("묶음의 native: {e}"))?;
    Ok(head.native)
}

impl Ported {
    /// `updateWayside` and `updateGyeongwonCrossings`.
    fn animate(&mut self, s: &Signal, sink: &mut dyn SceneSink) {
        let state = SignalState {
            course: &self.course,
            service: self.service.as_deref(),
            service_time: s.service_time,
            position: s.position,
            last: s.last,
            current: s.current,
            stopped: s.stopped,
            closed: s.closed,
            departure_time: s.departure_time,
            estimates: &self.estimates,
        };
        let mut moving = self.moving.lock().unwrap();
        for i in &self.asked {
            let (Some(id), Some(m)) = (self.sections.id(*i), moving.get_mut(i)) else { continue };
            if let Some(lamps) = &mut m.lamps
                && let Some(range) = lamps.update(&state)
            {
                sink.write_instances(id, lamps.draw, range.start, &lamps.instances[range]);
            }
            if let Some(crossing) = &mut m.crossing {
                crossing.update(s.position, s.elapsed, id, sink);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_field_of_a_packet() {
        let json = r#"{"version":1,"draw":[{"id":1}],"native":{"modules":["track"],"track":[-1,0],"stations":[3],
            "signal":{"position":1.5,"elapsed":3,"serviceTime":3,"last":20,"current":4,"stopped":true,"closed":true,"departureTime":null},
            "trip":{"key":"K1","index":4,"dir":-1,"vehicle":null,"booking":{"day":0,"run":12,"at":2}}}}"#;
        let packet = |json: &str| [b"SCN1", &(json.len() as u32).to_le_bytes()[..], &[0; 8], json.as_bytes()].concat();
        let w = wanted(&packet(json)).unwrap().unwrap();
        assert_eq!((w.track, w.signal.last), (vec![-1, 0], 20));
        assert_eq!(w.trip.unwrap().booking, Some(Booked { day: 0., run: 12, at: 2 }));
        assert_eq!(wanted(&packet(r#"{"native":null}"#)).unwrap(), None);
        assert!(wanted(&packet("{}")[..10]).is_err());
    }
}
