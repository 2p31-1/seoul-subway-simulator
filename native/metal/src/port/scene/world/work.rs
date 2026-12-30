//! Everything the scene builds on worker threads, in one queue.
use super::build::Builder;
use super::ground::{BuiltPlot, Grounds, Order, Plot, discard_plot};
use super::pieces::discard;
use crate::course::Course;
use crate::lines::Network;
use crate::material::Surfaces;
use crate::model::Model;
use crate::stages::{self, Stage as Step};
use crate::scene::bridges::spans;
use crate::scene::cityscape::{self, City};
use crate::scene::concourse::Upstairs;
use crate::scene::geometry::{Batch, OnStreet};
use crate::scene::gyeongwon_river::CrossingMotion;
use crate::scene::points::TongueMotion;
use crate::scene::land::Surface;
use crate::scene::magok::magok_bridge;
use crate::scene::seoul_bridges::seoul_bridge;
use crate::scene::seoul_facades::MIRROR_LAYER;
use crate::scene::solids::{Shell, shells};
use crate::scene::station::Station;
use crate::scene::stations::night_shell::part_night;
use crate::scene::way::{crossing_viaduct, track_beside};
use crate::scene::wayside::Lamps;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    /// 60 m of track.
    Section(i64),
    /// Index into `Course::stations`.
    Station(usize),
    /// The ticket hall of a station.
    Hall(usize),
    /// Index into `spans(course)`.
    Bridge(usize),
    /// 위나 밑을 엇갈려 지나는 다른 노선의 고가(scene/crossing_line.rs).
    Viaduct,
    Plot(Plot),
    Town(cityscape::Job),
}
/// What is built first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Rank {
    Track,
    Station,
    Terrain,
    Street,
    Town,
    Distant,
}
pub enum Job {
    Plain,
    /// Trees and signs keep clear of these roads.
    Beside(OnStreet),
    Plot(Order),
    Hall(Arc<Upstairs>),
}
impl Job {
    fn streets(self) -> Option<OnStreet> {
        if let Self::Beside(streets) = self { Some(streets) } else { None }
    }
}
pub enum Piece {
    Section(Section),
    /// With what there is to stand on, and what its stairs are lined with.
    Station(Box<(Station, [Vec<Shell>; 2])>),
    /// With what there is to stand on.
    Hall(Box<(Model, Vec<Shell>)>),
    Bridge(Model),
    /// With what there is to stand on.
    Viaduct(Box<(Model, Vec<Shell>)>),
    Plot(BuiltPlot),
    Town(cityscape::Piece),
}
pub struct Section {
    pub model: Model,
    pub shells: Vec<Shell>,
    pub lamps: Option<Lamps>,
    pub crossing: Option<CrossingMotion>,
    pub tongues: Option<TongueMotion>,
}
impl Piece {
    /// What a person can stand on or bump into.
    pub fn models(&self) -> Vec<&Model> {
        match self {
            Self::Section(s) => vec![&s.model],
            Self::Station(s) => s.0.models().collect(),
            Self::Hall(built) | Self::Viaduct(built) => vec![&built.0],
            Self::Bridge(m) | Self::Town(cityscape::Piece::Tile(m)) => vec![m],
            Self::Plot(p) => p.solid(),
            Self::Town(cityscape::Piece::Horizon(_)) => vec![],
        }
    }
    /// Let go of the signs of a piece built in vain. A station gives up its
    /// own when it is dropped for good, see `RailWorld`.
    pub fn discard(&self, kit: &Surfaces) {
        match self {
            Self::Section(s) => discard(kit, &s.model),
            Self::Station(s) => s.0.shaft.iter().chain([&s.0.model]).for_each(|m| discard(kit, m)),
            Self::Hall(built) | Self::Viaduct(built) => discard(kit, &built.0),
            Self::Bridge(m) => discard(kit, m),
            Self::Plot(p) => discard_plot(kit, p),
            Self::Town(cityscape::Piece::Tile(m)) => discard(kit, m),
            Self::Town(cityscape::Piece::Horizon(h)) => [&h.blocks, &h.roads, &h.parked].into_iter().for_each(|m| discard(kit, m)),
        }
    }
}

/// What the threads share.
pub struct Workshop {
    pub course: Arc<Course>,
    pub kit: Arc<Surfaces>,
    pub net: Arc<Network>,
    pub grounds: Arc<Grounds>,
    pub city: Arc<City>,
}
pub type Queue = Builder<Key, Job, Piece>;
impl Workshop {
    pub fn open(self: Arc<Self>, threads: usize) -> Queue {
        Builder::new(threads, move |key: Key, job| {
            let step = match key {
                Key::Section(_) | Key::Bridge(_) | Key::Viaduct => Step::Track,
                Key::Station(_) | Key::Hall(_) => Step::Station,
                Key::Plot(_) => Step::Terrain,
                Key::Town(_) => Step::Town,
            };
            stages::time(step, || self.make(key, job))
        })
    }
    pub fn make(&self, key: Key, job: Job) -> Piece {
        let piece = self.build(key, job);
        let draw = |m: &Model| self.kit.draw_maps(m);
        match &piece {
            Piece::Section(s) => draw(&s.model),
            Piece::Station(s) => s.0.models().for_each(draw),
            Piece::Hall(built) | Piece::Viaduct(built) => draw(&built.0),
            Piece::Bridge(m) => draw(m),
            _ => {}
        }
        piece
    }
    fn build(&self, key: Key, job: Job) -> Piece {
        let (c, kit) = (&self.course, &self.kit);
        match (key, job) {
            (Key::Section(i), job) => {
                let (a, z) = (i as f64 * super::stream::SECTION, (i + 1) as f64 * super::stream::SECTION);
                let mut s = track_beside(c, kit, a, z, job.streets());
                let crossing = (c.line.code == "Kc").then(|| CrossingMotion::new(c, a, z, &mut s.model)).flatten();
                let tongues = TongueMotion::of(c, a, z, &s.model);
                let shells = shells(&s.model);
                Piece::Section(Section { model: s.model, shells, lamps: s.lamps, crossing, tongues })
            }
            (Key::Station(i), job) => {
                let mut station = Station::beside(c, kit, &c.stations[i], &self.net, job.streets());
                let solid = station.models().skip(usize::from(station.shaft.is_some())).flat_map(shells).collect();
                let shaft = station.shaft.as_ref().map_or(vec![], shells);
                part_night(&mut station.model, kit, &station.decks);
                Piece::Station(Box::new((station, [solid, shaft])))
            }
            (Key::Hall(_), Job::Hall(upstairs)) => {
                let land = &self.grounds.land;
                let model = upstairs.build(c, kit, &|x, z| land.ground(x, z));
                let shells = shells(&model);
                Piece::Hall(Box::new((model, shells)))
            }
            (Key::Bridge(i), job) => {
                let mut span = spans(c)[i];
                // Both directions cross the same bridge.
                let map = c.map();
                let middle = map.length - (span.a + span.b) / 2.;
                let shared = c.track.lane.is_some() && c.beside((span.a + span.b) / 2.) == 0.;
                let same = spans(&map).iter().find(|s| shared && s.a < middle && middle < s.b).copied();
                let c = if same.is_some() { &map } else { c };
                span = same.unwrap_or(span);
                let mut b = Batch::new(c, kit, "River crossing");
                b.streets = job.streets();
                let magok = c.line.code == "Ke" && c.frame((span.a + span.b) / 2.).x > -25000.;
                let mut model = if magok { magok_bridge(b, span.a, span.b) } else { seoul_bridge(b, span.a, span.b) };
                model.draws.iter_mut().for_each(|d| d.layers |= MIRROR_LAYER);
                Piece::Bridge(model)
            }
            (Key::Viaduct, job) => {
                let map = crate::seoul::trunk::scenery(c).course;
                let whole = crate::scene::crossing_line::over(&map, f64::NEG_INFINITY, f64::INFINITY);
                let model = whole.map_or_else(Model::default, |(o, span)| crossing_viaduct(&map, kit, &o, span, job.streets()));
                let shells = shells(&model);
                Piece::Viaduct(Box::new((model, shells)))
            }
            (Key::Plot(plot), Job::Plot(order)) => Piece::Plot(self.grounds.build(plot, order)),
            (Key::Town(job), _) => Piece::Town(self.city.make(job)),
            _ => unreachable!("a plot or a hall without its order"),
        }
    }
}
