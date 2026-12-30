//! What a person can stand on and bump into: the triangles of the models
//! near the feet. The renderer has only copies on the GPU. The track and
//! the stations leave their shells here as they arrive. Streets, buildings
//! and bridges are far more, and are built once more around whoever walks
//! or flies there.
use super::build::Builder;
use super::ground::{GroundStream, Order, Plot};
use super::stream::SECTION;
use super::work::{Job, Key, Workshop};
use crate::course::Course;
#[cfg(any(test, feature = "oracle"))]
use crate::model::Model;
use crate::scene::bridges::spans;
use crate::scene::cityscape::{self, TILE};
use crate::scene::land::Cell;
use crate::scene::materials::LightMode;
use crate::scene::solids::{Shell, shells};
use std::collections::HashMap;
use std::sync::Arc;

/// Metres of a street, and how far the parts of a street and of a building
/// reach out of their cell.
const BLOCK: f64 = 250.;
const STREETS: f64 = 60.;
const TOWN: f64 = 70.;
/// Asked for this much earlier than needed.
const AHEAD: f64 = 60.;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Near {
    Street(Cell),
    Town(Cell),
    /// Index into `spans(course)`.
    Bridge(usize),
}
type Shells = Vec<Shell>;
/// A station, and what is over its stairs.
#[derive(Default)]
struct Stop {
    body: Shells,
    /// The lining of the stairs, as long as the hall is closed.
    shaft: Shells,
    hall: Shells,
    open: bool,
    /// Nothing is missing for somebody on foot.
    furnished: bool,
}
pub struct Footing {
    course: Arc<Course>,
    workshop: Arc<Workshop>,
    sections: HashMap<i64, Shells>,
    /// 엇갈려 지나는 다른 노선의 고가.
    viaduct: Shells,
    stations: HashMap<usize, Stop>,
    near: HashMap<Near, Shells>,
    /// Open while there is a person.
    work: Option<Builder<Near, (Key, Job), Shells>>,
    /// There is a town around, and not only a tunnel.
    active: bool,
    stamp: u64,
    /// Put in the way by a test.
    #[cfg(any(test, feature = "oracle"))]
    barrier: Shells,
}
fn cells(size: f64, x: f64, z: f64, reach: f64) -> impl Iterator<Item = Cell> {
    let at = move |v: f64| ((v - reach) / size).floor() as i32..=((v + reach) / size).floor() as i32;
    at(x).flat_map(move |i| at(z).map(move |j| (i, j)))
}
impl Footing {
    pub fn new(workshop: Arc<Workshop>) -> Self {
        Self {
            course: workshop.course.clone(),
            workshop,
            sections: HashMap::new(),
            viaduct: vec![],
            stations: HashMap::new(),
            near: HashMap::new(),
            work: None,
            active: false,
            stamp: 0,
            #[cfg(any(test, feature = "oracle"))]
            barrier: vec![],
        }
    }
    pub fn stamp(&self) -> u64 {
        self.stamp
    }
    #[cfg(any(test, feature = "oracle"))]
    pub fn block(&mut self, model: Option<&Model>) {
        self.stamp += 1;
        self.barrier = model.map_or(vec![], shells);
    }
    pub fn section(&mut self, i: i64, shells: Option<Shells>) {
        self.stamp += 1;
        match shells {
            Some(shells) => self.sections.insert(i, shells),
            None => self.sections.remove(&i),
        };
    }
    pub fn viaduct(&mut self, shells: Shells) {
        self.stamp += 1;
        self.viaduct = shells;
    }
    /// The doors of a station are closed when it arrives. Nobody boards, so
    /// they stay so here. `furnished` unless there is a shaft: then a hall may
    /// be missing. See `visit`.
    pub fn station(&mut self, i: usize, body: Shells, shaft: Shells, furnished: bool) {
        self.stamp += 1;
        let stop = Stop { body, shaft, furnished, ..Stop::default() };
        self.stations.insert(i, stop);
    }
    pub fn hall(&mut self, i: usize, shells: Vec<Shell>) {
        if let Some(stop) = self.stations.get_mut(&i) {
            stop.hall = shells;
        }
    }
    /// Whether the ticket hall is shown, and whether that is all there is.
    pub fn visit(&mut self, i: usize, open: bool, furnished: bool) {
        if let Some(stop) = self.stations.get_mut(&i) {
            self.stamp += u64::from(stop.open != open);
            (stop.open, stop.furnished) = (open, furnished);
        }
    }
    pub fn drop_station(&mut self, i: usize) {
        self.stamp += 1;
        self.stations.remove(&i);
    }
    fn town(&self, d: f64, x: f64, z: f64, ahead: f64) -> Vec<Near> {
        let bridges = spans(&self.course);
        let crossed = bridges.iter().enumerate().filter(|(_, s)| d > s.a - 60. - ahead && d < s.b + 60. + ahead);
        let mut out: Vec<Near> = crossed.map(|(i, _)| Near::Bridge(i)).collect();
        if self.active {
            out.extend(cells(BLOCK, x, z, STREETS + ahead).map(Near::Street));
            out.extend(cells(TILE, x, z, TOWN + ahead).map(Near::Town));
        }
        out
    }
    /// Follow a person at a place. With `wait` everything is there
    /// afterwards.
    pub fn follow(&mut self, d: f64, x: f64, z: f64, active: bool, wait: bool, ground: &GroundStream) {
        self.active = active;
        let wanted = self.town(d, x, z, AHEAD);
        let workshop = &self.workshop;
        let work = self.work.get_or_insert_with(|| {
            let workshop = workshop.clone();
            Builder::new(2, move |_, (key, job)| {
                let piece = workshop.make(key, job);
                let out = piece.models().into_iter().flat_map(shells).collect();
                piece.discard(&workshop.kit);
                out
            })
        });
        let before = self.near.len();
        self.near.retain(|k, _| wanted.contains(k));
        let mut changed = self.near.len() != before;
        for near in wanted {
            if self.near.contains_key(&near) {
                continue;
            }
            let job = match near {
                Near::Street(cell) => (Key::Plot(Plot::Street(cell)), Job::Plot(Order::Street(ground.tiles_now()))),
                Near::Town(k) => {
                    let street = ((x / BLOCK).floor() as i32, (z / BLOCK).floor() as i32);
                    (Key::Town(cityscape::Job::Tile(k, LightMode::Day, street, None)), Job::Plain)
                }
                Near::Bridge(i) => (Key::Bridge(i), Job::Beside(ground.streets_now())),
            };
            work.request(near, 0, job);
        }
        while let Some((near, shells)) = if wait { work.wait() } else { work.poll() } {
            self.near.insert(near, shells);
            changed = true;
        }
        work.take_discarded();
        self.stamp += u64::from(changed);
    }
    /// Nobody is on foot or in the air any more.
    pub fn leave(&mut self) {
        if self.work.take().is_some() {
            self.near.clear();
            self.stamp += 1;
        }
    }
    /// Everything within reach of a person's feet has been built.
    pub fn ready(&self, d: f64, x: f64, z: f64) -> bool {
        let c = &*self.course;
        self.work.is_some()
            && (d < 0. || d >= c.length || self.sections.contains_key(&((d / SECTION).floor() as i64)))
            && c.stations.iter().all(|st| (st.d - d).abs() >= st.half + 40. || self.stations.get(&st.index).is_some_and(|stop| stop.furnished))
            && self.town(d, x, z, 0.).iter().all(|k| self.near.contains_key(k))
    }
    pub fn shells(&self, d: f64, x: f64, z: f64, each: &mut dyn FnMut(&Shell)) {
        #[cfg(any(test, feature = "oracle"))]
        self.barrier.iter().for_each(&mut *each);
        let track = self.sections.iter().filter(|(i, _)| ((**i as f64 + 0.5) * SECTION - d).abs() < 90.);
        track.for_each(|(_, s)| s.iter().for_each(&mut *each));
        self.viaduct.iter().for_each(&mut *each);
        for stop in self.stations.values() {
            stop.body.iter().chain(if stop.open { &stop.hall } else { &stop.shaft }).for_each(&mut *each);
        }
        for k in self.town(d, x, z, 0.) {
            self.near.get(&k).into_iter().flatten().for_each(&mut *each);
        }
    }
}
