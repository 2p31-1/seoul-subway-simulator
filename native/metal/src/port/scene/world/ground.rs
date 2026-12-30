//! The streaming half of seoul-land.ts: terrain, streets, fields, distant
//! decks and roads, and power lines around the viewer. `Grounds` builds one
//! plot on any thread, `GroundStream` decides which plots are on screen.
use super::build::Builder;
use super::pieces::{Shown, discard};
use super::work::{Job, Key, Piece, Rank};
use crate::geom::{Geometry, Matrix4, color, merge_geometries, rgb, v2};
use crate::material::{Mat, Material, Param, Program, Side, Surfaces, WEB_LOOK, mat};
use crate::model::{Draw, Model, SceneSink};
use crate::scene::depots::fence::{fence_material, fences};
use crate::scene::depots::{hall::halls, stabled, stabled_material};
use crate::scene::far_corridor::{CORRIDOR, CorridorView, FarCorridor, Strip, corridor_level, corridor_light, corridor_material, corridor_reach};
use crate::scene::far_land::{FarLand, Hills, decode_hills};
use crate::scene::farmland::{Lot, farm_structures, jeongok_lots};
use crate::scene::fields::land_mask;
use crate::scene::geometry::{Batch, OnStreet, random};
use crate::scene::korean_stalls::korean_stalls;
use crate::scene::land::{Cell, Land};
use crate::scene::materials::LightMode;
use crate::scene::dumugae::dumugae;
use crate::scene::cheonggye::cheonggye_banks;
use crate::scene::crags;
use crate::scene::oksu_park::oksu_park;
use crate::scene::stations::iris_garden::iris_garden;
use crate::scene::powerlines;
use crate::scene::props::placing::CrossingBarriers;
use crate::scene::road_bank::{terrain_cells, terrain_name};
use crate::scene::road_features::load_road_features;
use crate::scene::road_grade::Clear;
use crate::scene::road_models::fleet_material;
use crate::scene::road_traffic::{RoadTraffic, TrafficLane};
use crate::scene::seoul_facades::{FOLIAGE, SeoulBlock, load_seoul_trees};
use crate::scene::seoul_land::{LandData, SeoulLand};
use crate::scene::seoul_land_planting::{Crown, Planting, distant_forest};
use crate::scene::seoul_landmarks::pavement;
use crate::scene::seoul_roads::{RoadTile, StreetSource};
use crate::scene::shop_map::load_shop_map;
use crate::scene::street_finish::{StreetSigns, Streets};
use crate::scene::street_walkers::Walker;
use crate::seoul::city::{read, unzip};
use crate::seoul::environment::{Preferences, Quality, Weather};
use crate::seoul::pack::Power;
use crate::texture::Texture;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex, RwLock};

const SIZE: f64 = 4096.;
const NO: f64 = f64::NEG_INFINITY;
const SUPPORT: Mat = mat("Seoul ground support");
const FAR: Mat = mat("seoul-distant-terrain");

/// A part of the surroundings that comes and goes as one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Plot {
    /// 4 km of textured terrain.
    Terrain(Cell),
    /// The streets, side tracks and fields of 250 m.
    Street(Cell),
    /// The road bridges beyond the streets.
    Spans,
    /// 4 km of the hills beyond the terrain.
    Far(Cell),
    /// The bare rock of one mountain.
    Crags(u8),
    /// Distant roads, yards or track, as `LAYERS`.
    Layer(u8),
    /// The poles or, if true, towers of 250 m.
    Power(i64, bool),
}
const LAYERS: u8 = 3;
/// What a plot is built from, apart from its key.
pub enum Order {
    Plain,
    /// The streets on screen when this one was asked for, itself included.
    Street(Arc<HashSet<Cell>>),
    Spans(Cell, bool),
    Layer(Vec<Strip>),
}
pub struct StreetPiece {
    street: Model,
    fields: Model,
    pavement: Model,
    fixtures: Model,
    lanes: Vec<Arc<TrafficLane>>,
    walkers: Vec<Walker>,
    /// Holds the labels on the shared sheet.
    signs: StreetSigns,
    barriers: Option<CrossingBarriers>,
}
pub enum BuiltPlot {
    Model(Model),
    Street(Box<StreetPiece>),
}
impl BuiltPlot {
    /// What a person walks on. The fields are only planted.
    pub fn solid(&self) -> Vec<&Model> {
        match self {
            Self::Model(m) => vec![m],
            Self::Street(s) => vec![&s.street, &s.pavement, &s.fixtures],
        }
    }
}

/// The fixed part, shared by the threads that build.
pub struct Grounds {
    pub land: Arc<SeoulLand>,
    pub kit: Arc<Surfaces>,
    source: StreetSource,
    hills: Arc<Hills>,
    corridor: FarCorridor,
    power: Arc<Power>,
    hamlet: Vec<Lot>,
    /// Distant trees and strips are kept while they are in sight.
    crowns: Mutex<HashMap<Cell, Arc<Vec<Crown>>>>,
    strips: [Mutex<HashMap<Strip, Option<Arc<Geometry>>>>; LAYERS as usize],
    /// The streets on screen, for the buildings beside them.
    streets: Arc<RwLock<Streets>>,
    /// Minute of the day in Seoul, for the trains in the depots. A plot keeps
    /// those it was built with, so none vanish in view.
    minute: AtomicU32,
}
impl Grounds {
    /// Reads the files every line shares, each once.
    pub fn load_files() -> Result<(Arc<LandData>, Arc<Hills>, Arc<Power>), String> {
        std::thread::scope(|s| {
            let hills = s.spawn(|| decode_hills(&unzip("data/seoul-hills.bin")?));
            let power = s.spawn(Power::open);
            let features = s.spawn(|| load_road_features(&unzip("data/seoul-road-features.bin")?).map_err(|e| e.to_string()));
            let shops = s.spawn(|| load_shop_map(&read("data/seoul-shops.bin")?));
            let land = LandData::load()?;
            features.join().unwrap()?;
            shops.join().unwrap()?;
            Ok((land, Arc::new(hills.join().unwrap()?), Arc::new(power.join().unwrap())))
        })
    }
    pub fn new(land: &Arc<SeoulLand>, kit: &Arc<Surfaces>, hills: Arc<Hills>, power: Arc<Power>) -> Arc<Self> {
        load_seoul_trees(kit);
        // Stations and estates park cars only when the material is there, and
        // they are built on other threads before the first car drives.
        fleet_material(kit);
        stabled_material(kit);
        fence_material(kit);
        corridor_material(kit);
        // `excludeTunnel`: the hill stays whole, only what reaches into the
        // tunnel is cut away.
        let plain = Material { color: color(0x68665b), ..Material::standard() };
        kit.set("Seoul ground support", plain.with_program(Program("seoul-tunnel-cut"), vec![]));
        front(kit, SUPPORT);
        let hillside = Material { vertex_colors: true, ..Material::lambert() };
        kit.set("seoul-distant-terrain", hillside.with_program(Program("seoul-distant-terrain"), vec![("townLight", Param::from(0.))]));
        front(kit, FAR);
        let envelope = land.envelope.clone();
        let clearance: Arc<Clear> = Arc::new(move |x, z, w, l, yaw| envelope.floor(x, z, w, l, yaw));
        let segments = |cell: Cell| land.roads.cell(cell).map(|id| &land.roads[id]).map(|r| [r.x, r.z, r.u, r.v, r.width]);
        Arc::new(Self {
            source: StreetSource {
                course: land.course.clone(),
                kit: kit.clone(),
                land: land.clone(),
                clearance,
                grade: land.grade.clone(),
            },
            hills,
            corridor: FarCorridor::new(&land.course, &land.roads, &land.grade),
            power,
            hamlet: jeongok_lots(&land.cover.cover, segments),
            crowns: Mutex::default(),
            strips: Default::default(),
            streets: Arc::new(RwLock::new(Streets { roads: land.roads.clone(), tiles: Arc::default() })),
            land: land.clone(),
            kit: kit.clone(),
            minute: AtomicU32::new(12 * 60),
        })
    }
    /// Seconds of the day in Seoul.
    pub fn set_clock(&self, seconds: f64) {
        self.minute.store((seconds / 60.).rem_euclid(1440.) as u32, Relaxed);
    }
    /// `onStreet` for the streets on screen at the time of the question.
    pub fn on_street(&self) -> OnStreet {
        let streets = self.streets.clone();
        Arc::new(move |x, z, gap| streets.read().unwrap().contains(x, z, gap))
    }
    /// `onStreet` for the streets on screen now, whenever it is asked.
    pub fn streets_now(&self) -> OnStreet {
        self.streets.read().unwrap().check()
    }
    pub fn clearance(&self) -> Arc<Clear> {
        self.source.clearance.clone()
    }
    fn planting(&self) -> Planting<'_> {
        let land = &*self.land;
        Planting {
            course: &land.course,
            land,
            cover: &land.cover.cover,
            envelope: &land.envelope,
            water: &land.data.water,
            woodland: &land.data.woodland,
            hamlet: &self.hamlet,
        }
    }

    pub fn build(&self, plot: Plot, order: Order) -> BuiltPlot {
        match (plot, order) {
            (Plot::Street(cell), Order::Street(tiles)) => BuiltPlot::Street(Box::new(self.street(cell, tiles))),
            (Plot::Spans, Order::Spans(cell, low)) => BuiltPlot::Model(self.land.bridge_spans(&self.kit, cell, low)),
            (Plot::Layer(i), Order::Layer(strips)) => BuiltPlot::Model(self.layer(i, &strips)),
            (Plot::Terrain(cell), _) => BuiltPlot::Model(self.terrain(cell)),
            (Plot::Far(cell), _) => BuiltPlot::Model(self.far(cell)),
            (Plot::Crags(i), _) => BuiltPlot::Model(self.crags(i)),
            (Plot::Power(k, high), _) => {
                let land = &*self.land;
                let site = powerlines::Site { course: &land.course, kit: &self.kit, land, clearance: &land.envelope };
                let tile = &self.power.grids[usize::from(high)][&k];
                BuiltPlot::Model(powerlines::build(site, &self.power, tile, high))
            }
            _ => unreachable!("a plot without its order"),
        }
    }
    /// 땅의 재질. 보도의 비탈도 같은 것을 쓴다.
    fn skin(&self, (i, j): Cell) -> Mat {
        static GRAIN: Mutex<Option<Arc<Texture>>> = Mutex::new(None);
        let grain = GRAIN.lock().unwrap().get_or_insert_with(|| {
            let map = Texture::file("materials/sparse_grass_diff_1k.jpg").repeating();
            Arc::new(Texture { anisotropy: 4., ..map })
        }).clone();
        let mask = Arc::new(land_mask(&self.land.cover.shore, (i, j)));
        // 386 pixels cover 4 km and one more on every side.
        let photo = Texture {
            srgb: true,
            anisotropy: 8.,
            offset: v2(1. / 386., 1. / 386.),
            repeat: v2(384. / 386., 384. / 386.),
            ..Texture::file(&format!("data/satellite/{i}_{j}.webp"))
        };
        let skin = Material { color: rgb(0.61, 0.61, 0.61), map: Some(Arc::new(photo)), ..Material::standard() };
        let params = vec![("landUse", Param::Texture(mask)), ("groundCover", Param::Texture(grain)), ("season", Param::from(vec![0.; 4]))];
        let name = terrain_name((i, j));
        let key = self.kit.set(&name, skin.with_program(Program("seoul-terrain"), params));
        front(&self.kit, key);
        key
    }
    fn terrain(&self, (i, j): Cell) -> Model {
        let key = self.skin((i, j));
        self.kit.own_sign(key);
        let mut out = Model::default();
        let at = *Matrix4::new().make_translation((i as f64 + 0.5) * SIZE, 0., (j as f64 + 0.5) * SIZE);
        let node = out.node(0, at);
        let shape = Arc::new(self.land.surface.mesh((i, j)).bound());
        for material in [key, SUPPORT] {
            out.push(Draw { node, receive_shadow: true, ..Draw::new(shape.clone(), material) });
        }
        out.signs.push(key);
        let streams = Batch::new(&self.land.course, &self.kit, "Streams");
        self.land.surface.streams.draw(&streams, &|x, z| ((x / SIZE).floor() as i32, (z / SIZE).floor() as i32) == (i, j));
        out.append(0, streams.finish());
        out
    }
    fn street(&self, cell: Cell, tiles: Arc<HashSet<Cell>>) -> StreetPiece {
        let (land, kit) = (&*self.land, &self.kit);
        let (i, j) = cell;
        let streets = Streets { roads: land.roads.clone(), tiles };
        let batch = |name| {
            let mut b = Batch::new(&land.course, kit, name);
            b.streets = Some(streets.check());
            b
        };
        let b = batch("Street");
        let seed = random((i * 7821 + j * 1309) as f64);
        land.sidetracks(&b, cell);
        // The web has none to compare with.
        if !WEB_LOOK {
            let minute = self.minute.load(Relaxed).into();
            halls(&b, land, cell);
            fences(&b, land, cell);
            stabled(&b, land, cell, minute);
        }
        for cell in terrain_cells(cell) {
            if !kit.has(mat(&terrain_name(cell))) {
                self.skin(cell);
            }
        }
        let mut tile = RoadTile::new(&self.source, &b, cell, &streets);
        let barriers = CrossingBarriers::attach(&land.course, &mut tile.street);
        korean_stalls(&b, land, i as f64, j as f64);
        let banks = batch("Fields");
        let planting = self.planting();
        planting.grove(&banks, cell, &seed);
        let clear = |x: f64, z: f64, r: f64| {
            !banks.on_street(x, z, r) && !land.on_track(x, z, 2. * r, 2. * r, 0.) && land.envelope.floor(x, z, 2. * r, 2. * r, 0.) == NO
        };
        farm_structures(&banks, &land.cover.cover, cell, |x, z| pavement(land, x, z), clear);
        oksu_park(&banks, land, i, j);
        dumugae(&banks, land, cell);
        iris_garden(&banks, land, i, j, &land.envelope);
        if !WEB_LOOK {
            cheonggye_banks(&banks, land, cell);
        }
        planting.bunds(&banks, cell, &seed);
        StreetPiece {
            street: b.finish(),
            fields: banks.finish(),
            pavement: tile.pavement,
            fixtures: tile.street,
            lanes: tile.traffic,
            walkers: tile.walkers,
            signs: tile.signs,
            barriers,
        }
    }
    fn far(&self, (i, j): Cell) -> Model {
        let mut out = Model::default();
        let node = out.node(0, *Matrix4::new().make_translation(i as f64 * SIZE, 0., j as f64 * SIZE));
        out.push(Draw { node, ..Draw::new(self.far_land().tile((i, j)).bound(), FAR) });
        out
    }
    fn crags(&self, i: u8) -> Model {
        let mut out = Model::default();
        let [x, z] = crags::origin(i);
        let node = out.node(0, *Matrix4::new().make_translation(x, 0., z));
        out.push(Draw { node, ..Draw::new(crags::build(i, &*self.land), FAR) });
        out
    }
    fn far_land(&self) -> FarLand<'_, SeoulLand> {
        let land = &*self.land;
        FarLand {
            course: &land.course,
            ground: land,
            raster: &land.data.raster,
            cover: &land.cover.cover,
            hills: &self.hills,
            water: &land.data.water,
        }
    }
    /// One layer of the corridor: the strips in sight as a single mesh.
    fn layer(&self, i: u8, strips: &[Strip]) -> Model {
        let mut kept = std::mem::take(&mut *self.strips[i as usize].lock().unwrap());
        let next: HashMap<Strip, Option<Arc<Geometry>>> = strips
            .iter()
            .map(|s| (*s, kept.remove(s).unwrap_or_else(|| self.corridor.build(&*self.land, *s).map(Arc::new))))
            .collect();
        let list: Vec<Geometry> = strips.iter().filter_map(|s| next[s].as_deref().cloned()).collect();
        *self.strips[i as usize].lock().unwrap() = next;
        let mut out = Model::default();
        if !list.is_empty() {
            out.push(Draw { culled: false, ..Draw::new(merge_geometries(&list), CORRIDOR) });
        }
        out
    }
    /// `SeoulLand.skyline`: what stands between the streets and the haze.
    pub fn skyline(&self, b: &Batch, x: f64, z: f64, tower: &mut dyn FnMut(&SeoulBlock)) {
        let land = &*self.land;
        let planting = self.planting();
        for lot in planting.houses(x, z) {
            let &Lot { x, z, w, l, yaw, h, kind } = lot;
            tower(&SeoulBlock { x, z, w, l, yaw, h, kind: kind as f64, ..SeoulBlock::default() });
            planting.garden(b, lot);
        }
        let (u, v) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
        // Only the entering row of 250 m cells needs new terrain and road
        // tests. Cells beyond the skyline are discarded as the camera moves.
        let mut crowns = std::mem::take(&mut *self.crowns.lock().unwrap());
        let mut visible = HashMap::new();
        for i in u - 9..=u + 9 {
            for j in v - 9..=v + 9 {
                if (i - u).abs().max((j - v).abs()) > 2 {
                    let list = crowns.remove(&(i, j)).unwrap_or_else(|| Arc::new(planting.crowns((i, j))));
                    distant_forest(b, &list);
                    visible.insert((i, j), list);
                }
                for &[x, z, w, l, yaw, h] in land.background_towers((i, j)) {
                    tower(&SeoulBlock { x, z, w, l, yaw, h, ..SeoulBlock::default() });
                }
            }
        }
        *self.crowns.lock().unwrap() = visible;
    }
}

/// `Surfaces::set` makes every surface double-sided. The web keeps the
/// ground apart from its kit, and one-sided.
fn front(kit: &Surfaces, key: Mat) {
    kit.edit(key, false, |m| (m.side, m.force_single_pass) = (Side::Front, false));
}

struct Street {
    street: Shown,
    fields: Shown,
    pavement: Shown,
    fixtures: Shown,
    lanes: Vec<Arc<TrafficLane>>,
    walkers: Vec<Walker>,
    _signs: StreetSigns,
    barriers: Option<CrossingBarriers>,
    serial: u64,
}
/// As they were put in, like a `Map` of the web. The vehicles of the first
/// tile take their places first.
fn in_order(streets: &HashMap<Cell, Street>) -> impl Iterator<Item = &Street> {
    let mut tiles: Vec<&Street> = streets.values().collect();
    tiles.sort_by_key(|t| t.serial);
    tiles.into_iter()
}
/// How bright the lights of the towns on the distant land are.
pub fn town_level(mode: LightMode) -> f64 {
    match mode {
        LightMode::Night => 0.012,
        LightMode::Dusk => 0.006,
        LightMode::Day => 0.,
    }
}
pub fn town_light(kit: &Surfaces, light: f64) {
    // 같은 값은 다시 쓰지 않는다.
    if !kit.has(FAR) || !kit.material(FAR).params.contains(&("townLight", light.into())) {
        kit.edit(FAR, false, |m| m.set_param("townLight", light));
    }
}
/// The viewer and the settings the ground depends on.
#[derive(Clone, Copy)]
pub struct GroundView {
    pub x: f64,
    pub z: f64,
    /// False deep inside a tunnel.
    pub active: bool,
    /// 굴 속에 있고 어귀가 아직 멀어 거리의 차가 보이지 않는다.
    pub hidden: bool,
    pub time: f64,
    pub mode: LightMode,
    /// Start and end of the detailed track.
    pub extent: [f64; 2],
    pub distance: f64,
}
pub struct GroundStream {
    grounds: Arc<Grounds>,
    terrain: HashMap<Cell, Shown>,
    streets: HashMap<Cell, Street>,
    far: HashMap<Cell, Shown>,
    crags: HashMap<u8, Shown>,
    layers: [Option<Shown>; LAYERS as usize],
    power: HashMap<(i64, bool), Shown>,
    spans: Option<Shown>,
    traffic: RoadTraffic,
    /// The keys wanted, on screen or on their way.
    wanted: HashSet<Plot>,
    last: Option<(Cell, bool, i32)>,
    flags: [bool; 3],
    active: bool,
    far_last: Option<Option<Cell>>,
    far_shown: bool,
    layer_shown: [bool; LAYERS as usize],
    tile: Option<(Cell, bool)>,
    line: Vec<Strip>,
    power_last: Option<(i64, bool)>,
    light: Option<LightMode>,
    serials: u64,
    /// The tiles on screen have changed since the traffic last heard of them.
    changed: bool,
    /// The viewer came from elsewhere or out of the ground at once. No cars
    /// until every street around is there: they would turn up with each tile.
    cut: bool,
    /// `cut`이 굴 속에서 시작했다. 어귀에 닿으면 조각을 더 기다리지 않는다.
    dark: bool,
}
impl GroundStream {
    pub fn new(grounds: &Arc<Grounds>) -> Self {
        Self {
            grounds: grounds.clone(),
            terrain: HashMap::new(),
            streets: HashMap::new(),
            far: HashMap::new(),
            crags: HashMap::new(),
            layers: Default::default(),
            power: HashMap::new(),
            spans: None,
            traffic: RoadTraffic::new(),
            wanted: HashSet::new(),
            last: None,
            flags: [true; 3],
            active: true,
            far_last: None,
            far_shown: true,
            layer_shown: [true; LAYERS as usize],
            tile: None,
            line: vec![],
            power_last: None,
            light: None,
            serials: 0,
            changed: true,
            cut: true,
            dark: false,
        }
    }
    pub fn set_clock(&self, seconds: f64) {
        self.grounds.set_clock(seconds);
    }
    pub fn streets_now(&self) -> OnStreet {
        self.grounds.streets_now()
    }
    pub fn tiles_now(&self) -> Arc<HashSet<Cell>> {
        self.grounds.streets.read().unwrap().tiles.clone()
    }
    /// The materials of the textured terrain on screen.
    pub fn skins(&self) -> impl Iterator<Item = Mat> {
        self.terrain.values().flat_map(|t| t.signs())
    }
    /// The people on the sidewalks, tile by tile.
    pub fn walkers(&self) -> impl Iterator<Item = &[Walker]> {
        in_order(&self.streets).map(|t| &t.walkers[..]).filter(|w| !w.is_empty())
    }
    fn drop_plot(&mut self, plot: Plot, work: &mut Builder<Key, Job, Piece>, sink: &mut dyn SceneSink) {
        self.wanted.remove(&plot);
        if work.cancel(Key::Plot(plot)) {
            return;
        }
        let kit = &self.grounds.kit;
        let gone = match plot {
            Plot::Terrain(cell) => self.terrain.remove(&cell),
            Plot::Far(cell) => self.far.remove(&cell),
            Plot::Crags(i) => self.crags.remove(&i),
            Plot::Power(k, high) => self.power.remove(&(k, high)),
            Plot::Spans => self.spans.take(),
            Plot::Layer(i) => self.layers[i as usize].take(),
            Plot::Street(cell) => {
                if let Some(s) = self.streets.remove(&cell) {
                    self.changed = true;
                    [s.street, s.fields, s.pavement, s.fixtures].into_iter().for_each(|m| m.remove(kit, sink));
                }
                None
            }
        };
        if let Some(shown) = gone {
            shown.remove(kit, sink);
        }
    }
    /// Drop the plots that pass `old` but are not in `keep`, and ask for the
    /// ones that are missing.
    fn retain(&mut self, keep: &[Plot], old: impl Fn(&Plot) -> bool, rank: Rank, work: &mut Builder<Key, Job, Piece>, sink: &mut dyn SceneSink) {
        let gone: Vec<Plot> = self.wanted.iter().filter(|p| old(p) && !keep.contains(p)).copied().collect();
        for plot in gone {
            self.drop_plot(plot, work, sink);
        }
        for &plot in keep {
            if self.wanted.insert(plot) {
                work.request(Key::Plot(plot), rank as u8, Job::Plot(Order::Plain));
            }
        }
    }
    /// Move the viewer. New plots are asked of `work`; hand each result to
    /// `accept`.
    pub fn update(&mut self, view: &GroundView, prefs: &Preferences, work: &mut Builder<Key, Job, Piece>, sink: &mut dyn SceneSink) {
        let GroundView { x, z, active, mode, extent, distance, .. } = *view;
        let grounds = self.grounds.clone();
        let kit = &grounds.kit;
        let here = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
        let low = prefs.quality == Quality::Low;
        let clear = prefs.weather == Weather::Clear;
        let reach = corridor_reach(low || !clear);
        if self.last != Some((here, active, reach)) {
            // A train or a flight moves on by one tile at a time.
            if active && self.last.is_none_or(|((i, j), was, _)| !was || (i - here.0).abs().max((j - here.1).abs()) > 1) {
                (self.cut, self.dark) = (true, view.hidden);
            }
            self.last = Some((here, active, reach));
            self.stream(x, z, active, here, low || !clear, work, sink);
        }
        self.show([prefs.terrain, prefs.roads, prefs.cars], sink);

        // `FarCorridor.update`
        if self.light != Some(mode) {
            self.light = Some(mode);
            corridor_light(kit, corridor_level(mode));
            town_light(kit, town_level(mode));
        }
        let distant = active && clear;
        if distant {
            let at = CorridorView { x, z, low, extent: Some(extent), distance: Some(distance), bridge_models: prefs.roads };
            if self.tile != Some((here, low)) {
                self.tile = Some((here, low));
                self.ask_layer(0, grounds.corridor.streets(&at).collect(), work);
                self.ask_layer(1, grounds.corridor.yards(&at).collect(), work);
            }
            let line = grounds.corridor.track(&at);
            if self.line != line {
                self.line.clone_from(&line);
                self.ask_layer(2, line, work);
            }
        }
        for (i, shown) in [distant && (prefs.roads || prefs.cars), distant, distant].into_iter().enumerate() {
            if std::mem::replace(&mut self.layer_shown[i], shown) != shown
                && let Some(m) = &self.layers[i]
            {
                sink.set_node_visible(m.id, 0, shown);
            }
        }

        // `FarLand.update`
        let visible = active && prefs.terrain && clear;
        let token = visible.then_some(here);
        if self.far_last != Some(token) {
            self.far_last = Some(token);
            if visible {
                // A hill stays until the detailed tile in its place has arrived.
                let near = |k: Cell| self.terrain.contains_key(&k) || self.wanted.contains(&Plot::Terrain(k)) && !self.far.contains_key(&k);
                let keep: Vec<Plot> = grounds.far_land().wanted(x, z, near).into_iter().map(Plot::Far).chain(crags::near(x, z).map(Plot::Crags)).collect();
                self.retain(&keep, |p| matches!(p, Plot::Far(_) | Plot::Crags(_)), Rank::Distant, work, sink);
            }
            if self.far_shown != visible {
                self.far_shown = visible;
                self.far.values().chain(self.crags.values()).for_each(|m| sink.set_node_visible(m.id, 0, visible));
            }
        }

        // `PowerLines.update`
        let wires = active && prefs.terrain;
        let (u, v) = (here.0 as f64, here.1 as f64);
        let token = (powerlines::key(u, v), wires);
        if self.power_last != Some(token) {
            if self.power_last.is_none_or(|l| l.1 != wires) {
                self.power.values().for_each(|m| sink.set_node_visible(m.id, 0, wires));
            }
            self.power_last = Some(token);
            if wires {
                let mut keep = vec![];
                for (high, radius) in [(false, 1), (true, 6)] {
                    let grid = &grounds.power.grids[usize::from(high)];
                    for i in -radius..=radius {
                        for j in -radius..=radius {
                            let k = powerlines::key(u + i as f64, v + j as f64);
                            if grid.contains_key(&k) {
                                keep.push(Plot::Power(k, high));
                            }
                        }
                    }
                }
                self.retain(&keep, |p| matches!(p, Plot::Power(..)), Rank::Distant, work, sink);
            }
        }

    }
    /// Keep the traffic clear of the emergency services, which are `here` or
    /// about to come.
    pub fn close(&mut self, places: &[crate::scene::emergency::Responder], here: bool) {
        self.traffic.close(places.iter().map(|p| (crate::geom::v3(p.x, p.y, p.z), p.yaw)), here);
    }
    /// Which level crossings are closed for a train.
    pub fn shut(&mut self, sites: impl Iterator<Item = bool>) {
        self.traffic.shut.clear();
        self.traffic.shut.extend(sites);
    }
    /// Move the barriers and lamps of the level crossings on the streets.
    pub fn raise(&mut self, poses: &[crate::scene::gyeongwon_river::Pose], sink: &mut dyn SceneSink) {
        for s in self.streets.values_mut() {
            if let Some(barriers) = &mut s.barriers
                && let Some(pose) = poses.get(barriers.site)
            {
                for (draw, first, list) in barriers.update(*pose) {
                    sink.write_instances(s.fixtures.id, draw, first, list);
                }
            }
        }
    }
    /// The vehicles. Call it after the new tiles have been accepted: lanes
    /// fill with cars when the traffic first hears of them.
    pub fn drive(&mut self, view: &GroundView, prefs: &Preferences, sink: &mut dyn SceneSink) {
        let GroundView { x, z, active, time, mode, .. } = *view;
        // 굴에서 나오는 열차는 보이기 바로 앞에서, 온 조각에만이라도 차를 채운다. 다 온 장에 채우면 그때 이미 굴 밖일 수 있고,
        // 둘레의 차가 눈앞에 한꺼번에 나타난다. 나머지 조각의 길은 먼 쪽부터 찬다(`RoadFlow::rebuild`).
        let out = self.dark && !view.hidden;
        if self.cut && (out || self.wanted.iter().all(|p| !matches!(p, Plot::Street(cell) if !self.streets.contains_key(cell)))) {
            self.cut = false;
            self.changed = true;
            self.traffic.restart();
        }
        // 차가 없는 동안에도 신호등과 건너는 사람은 온 조각을 따라간다.
        let force = std::mem::take(&mut self.changed);
        let (kit, streets) = (&self.grounds.kit, &self.streets);
        let lanes = || in_order(streets).flat_map(|t| t.lanes.iter().cloned()).collect();
        self.traffic.update(sink, kit, x, z, time, active && prefs.cars && !self.cut, lanes, force, mode != LightMode::Day, prefs.roads);
    }
    fn ask_layer(&mut self, i: u8, strips: Vec<Strip>, work: &mut Builder<Key, Job, Piece>) {
        // The old mesh stays until the new one is there.
        let key = Key::Plot(Plot::Layer(i));
        work.cancel(key);
        work.request(key, Rank::Distant as u8, Job::Plot(Order::Layer(strips)));
    }
    fn stream(&mut self, x: f64, z: f64, active: bool, here: Cell, low: bool, work: &mut Builder<Key, Job, Piece>, sink: &mut dyn SceneSink) {
        let grounds = self.grounds.clone();
        let (u, v) = here;
        let terrain: Vec<Plot> = if active { grounds.land.tiles(x, z).map(Plot::Terrain).collect() } else { vec![] };
        self.retain(&terrain, |p| matches!(p, Plot::Terrain(_)), Rank::Terrain, work, sink);
        let cells: Vec<Cell> = if active { (u - 2..=u + 2).flat_map(|i| (v - 2..=v + 2).map(move |j| (i, j))).collect() } else { vec![] };
        // The web drops old tiles after it has built the new ones, so these
        // still see them.
        let mut present: HashSet<Cell> = self.wanted.iter().filter_map(|p| if let Plot::Street(c) = p { Some(*c) } else { None }).collect();
        let mut old: Vec<Cell> = present.iter().filter(|c| !cells.contains(c)).copied().collect();
        // As they came. The places their signs leave are taken in this order.
        old.sort_by_key(|c| (self.streets.get(c).map_or(u64::MAX, |s| s.serial), *c));
        for &cell in &cells {
            if self.wanted.insert(Plot::Street(cell)) {
                present.insert(cell);
                let order = Order::Street(Arc::new(present.clone()));
                work.request(Key::Plot(Plot::Street(cell)), Rank::Street as u8, Job::Plot(order));
            }
        }
        for cell in old {
            present.remove(&cell);
            self.drop_plot(Plot::Street(cell), work, sink);
        }
        grounds.streets.write().unwrap().tiles = Arc::new(present);
        if active {
            // The old decks stay until the new ones are there.
            work.cancel(Key::Plot(Plot::Spans));
            self.wanted.insert(Plot::Spans);
            work.request(Key::Plot(Plot::Spans), Rank::Street as u8, Job::Plot(Order::Spans(here, low)));
        } else {
            self.drop_plot(Plot::Spans, work, sink);
        }
        self.active = active;
    }
    /// The settings for terrain, street furniture and vehicles.
    fn show(&mut self, flags: [bool; 3], sink: &mut dyn SceneSink) {
        if self.flags == flags {
            return;
        }
        self.flags = flags;
        let [terrain, roads, cars] = flags;
        self.grounds.kit.edit(FOLIAGE, false, |m| m.visible = terrain);
        for s in self.streets.values() {
            s.show(flags, sink);
        }
        for m in self.terrain.values() {
            sink.set_draw_visible(m.id, 0, terrain);
            sink.set_draw_visible(m.id, 1, !terrain);
        }
        if let Some(m) = &self.spans {
            sink.set_node_visible(m.id, 0, roads || cars);
        }
    }
    pub fn accept(&mut self, plot: Plot, built: BuiltPlot, sink: &mut dyn SceneSink) {
        let [terrain, roads, cars] = self.flags;
        let kit = self.grounds.kit.clone();
        let model = match built {
            BuiltPlot::Model(model) => model,
            BuiltPlot::Street(piece) => {
                let Plot::Street(cell) = plot else { unreachable!("a street for another plot") };
                let StreetPiece { mut street, mut fields, mut pavement, mut fixtures, lanes, walkers, mut signs, barriers } = *piece;
                signs.claim([&mut pavement, &mut fixtures, &mut fields, &mut street]);
                let [pavement, fixtures, fields, street] = [pavement, fixtures, fields, street].map(|m| Shown::new(m, sink));
                let street = Street { street, fields, pavement, fixtures, lanes, walkers, _signs: signs, barriers, serial: self.serials };
                self.serials += 1;
                if self.flags != [true; 3] {
                    street.show(self.flags, sink);
                }
                self.streets.insert(cell, street);
                self.changed = true;
                return;
            }
        };
        if let Plot::Far(cell) = plot
            && self.terrain.contains_key(&cell)
        {
            // The detailed tile was quicker.
            self.wanted.remove(&plot);
            return;
        }
        let shown = Shown::new(model, sink);
        let id = shown.id;
        let old = match plot {
            Plot::Terrain(cell) => {
                sink.set_draw_visible(id, usize::from(terrain), false);
                // The hill that stood in its place must not cover it, not
                // even for this frame.
                if let Some(hill) = self.far.remove(&cell) {
                    self.wanted.remove(&Plot::Far(cell));
                    hill.remove(&kit, sink);
                }
                self.terrain.insert(cell, shown)
            }
            Plot::Far(cell) => {
                sink.set_node_visible(id, 0, self.far_shown && !self.terrain.contains_key(&cell));
                self.far.insert(cell, shown)
            }
            Plot::Crags(i) => {
                sink.set_node_visible(id, 0, self.far_shown);
                self.crags.insert(i, shown)
            }
            Plot::Power(k, high) => {
                sink.set_node_visible(id, 0, self.power_last.is_some_and(|l| l.1));
                self.power.insert((k, high), shown)
            }
            Plot::Spans => {
                sink.set_node_visible(id, 0, roads || cars);
                self.spans.replace(shown)
            }
            Plot::Layer(i) => {
                sink.set_node_visible(id, 0, self.layer_shown[i as usize]);
                self.layers[i as usize].replace(shown)
            }
            Plot::Street(_) => unreachable!("a street has its own piece"),
        };
        if let Some(old) = old {
            old.remove(&kit, sink);
        }
    }
    pub fn dispose(&mut self, sink: &mut dyn SceneSink) {
        let kit = self.grounds.kit.clone();
        self.traffic.remove(sink);
        for (_, s) in self.streets.drain() {
            [s.street, s.fields, s.pavement, s.fixtures].into_iter().for_each(|m| m.remove(&kit, sink));
        }
        let single = self.layers.iter_mut().filter_map(Option::take).chain(self.spans.take());
        let tiles = self.terrain.drain().map(|t| t.1).chain(self.far.drain().map(|t| t.1)).chain(self.crags.drain().map(|t| t.1));
        for m in single.chain(tiles).chain(self.power.drain().map(|t| t.1)) {
            m.remove(&kit, sink);
        }
    }
}
impl Street {
    fn show(&self, [terrain, roads, cars]: [bool; 3], sink: &mut dyn SceneSink) {
        sink.set_node_visible(self.fields.id, 0, terrain);
        sink.set_node_visible(self.fixtures.id, 0, roads);
        // Even with fixtures hidden, cars need a surface below their wheels.
        sink.set_node_visible(self.pavement.id, 0, roads || cars);
    }
}
/// Let go of what a plot built in vain holds.
pub fn discard_plot(kit: &Surfaces, built: &BuiltPlot) {
    match built {
        BuiltPlot::Model(m) => discard(kit, m),
        BuiltPlot::Street(s) => [&s.street, &s.fields, &s.pavement, &s.fixtures].into_iter().for_each(|m| discard(kit, m)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::scene::clearance::Clearance;
        use crate::course::Course;
    use crate::scene::street_finish::street_materials;
    use crate::scene::world::stage::Stage;
    use crate::seoul::network::{Database, departure, seoul_network};

    /// 고른 언덕은 먼 땅에서도 고른 높이다. 표고로 두면 가까운 땅으로 바뀔 때 공원로의 언덕이 27 m 꺼진다. 고른 자리가
    /// 없는 노선의 먼 땅은 표고를 그대로 쓴다.
    #[test]
    fn the_far_land_stands_on_the_levelled_ground() {
        use crate::scene::land::Surface;
        fn far<'a, G: Surface + ?Sized>(land: &'a SeoulLand, hills: &'a Hills, ground: &'a G) -> FarLand<'a, G> {
            let data = &land.data;
            FarLand { course: &land.course, ground, raster: &data.raster, cover: &land.cover.cover, hills, water: &data.water }
        }
        let (data, hills, _) = Grounds::load_files().unwrap();
        let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
        let lay = |code: &str| {
            let (plan, tracks) = departure(&db, code, 0, 1., None, None);
            let c = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
            SeoulLand::new(&c, &data, &Arc::new(Clearance::new(&c)))
        };
        // 공원로 네거리 동쪽 아파트 밑의 두 마디. 표고는 44 m와 29 m다.
        const HILL: [[f64; 2]; 2] = [[-7936., 6656.], [-7936., 6784.]];
        const TILE: Cell = (-2, 1);
        for code in ["K1", "K2"] {
            let land = lay(code);
            let tile = far(&land, &hills, &*land).tile(TILE);
            for [x, z] in HILL {
                let at = [x - f64::from(TILE.0) * SIZE, z - f64::from(TILE.1) * SIZE].map(|v| v as f32);
                let node = tile.vertices.iter().find(|v| [v.position[0], v.position[2]] == at).expect("먼 땅의 마디");
                let (y, near) = (f64::from(node.position[1]), land.road_base(x, z));
                println!("{code} ({x}, {z}) 먼 땅 {y:.2} m, 가까운 땅 {near:.2} m");
                assert!((y - near).abs() < 0.01, "{code} ({x}, {z}) 먼 땅 {y:.2} m, 가까운 땅 {near:.2} m");
            }
        }
        let land = lay("K3");
        // 고른 높이를 모르는 땅. 가장자리만 노선의 땅에서 읽는다.
        let plain = |x: f64, z: f64| land.uncut(x, z);
        let (own, raw) = (far(&land, &hills, &*land), far(&land, &hills, &plain));
        let p = land.course.frame(land.course.length / 2.);
        let keys = own.wanted(p.x, p.z, |_| false);
        assert!(keys.contains(&TILE), "{keys:?}");
        for key in keys {
            let bits = |g: Geometry| g.vertices.iter().map(|v| v.position.map(f32::to_bits)).collect::<Vec<_>>();
            assert!(bits(own.tile(key)) == bits(raw.tile(key)), "K3의 먼 땅이 달라짐 {key:?}");
        }
    }

    /// A hill and the textured tile in its place never share a frame, and
    /// every tile in sight is there as one of the two.
    #[test]
    fn hills_make_way_for_the_detailed_terrain() {
        let (data, hills, power) = Grounds::load_files().unwrap();
        let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let line = net.iter().find(|l| l.code == "K1").unwrap();
        let (plan, tracks) = departure(&db, "K1", 0, 1., None, None);
        let c = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
        assert_eq!(line.code, plan.line.code);
        let kit = Surfaces::open();
        street_materials(&kit);
        let land = SeoulLand::new(&c, &data, &Arc::new(Clearance::new(&c)));
        let grounds = Grounds::new(&land, &kit, hills, power);
        let mut ground = GroundStream::new(&grounds);
        let builder = grounds.clone();
        let mut work: Builder<Key, Job, Piece> = Builder::new(2, move |key, job| match (key, job) {
            (Key::Plot(plot), Job::Plot(order)) => Piece::Plot(builder.build(plot, order)),
            _ => unreachable!("only the ground asks"),
        });
        let (prefs, mut stage) = (Preferences::default(), Stage::default());
        let mut handed_over = 0;
        for step in 0..6 {
            let d = 1000. + step as f64 * 2800.;
            let p = c.frame(d);
            let view = GroundView { x: p.x, z: p.z, active: true, hidden: false, time: 0., mode: LightMode::Day, extent: [d - 300., d + 480.], distance: d };
            let hills: Vec<Cell> = ground.far.keys().copied().collect();
            ground.update(&view, &prefs, &mut work, &mut stage);
            while let Some((key, piece)) = work.wait() {
                let (Key::Plot(plot), Piece::Plot(built)) = (key, piece) else { unreachable!() };
                ground.accept(plot, built, &mut stage);
            }
            handed_over += hills.iter().filter(|k| ground.terrain.contains_key(k)).count();
            for cell in land.tiles(p.x, p.z) {
                assert!(ground.terrain.contains_key(&cell), "{d} m: no detailed tile {cell:?}");
                assert!(!ground.far.contains_key(&cell), "{d} m: a hill covers the detailed tile {cell:?}");
            }
            let far = grounds.far_land().wanted(p.x, p.z, |k| ground.terrain.contains_key(&k));
            assert!(far.iter().all(|k| ground.far.contains_key(k)), "{d} m: a hole on the horizon");
            assert_eq!(far.len(), ground.far.len(), "{d} m");
        }
        assert!(handed_over > 0, "the trip must cross into a tile that was a hill");
        ground.dispose(&mut stage);
        assert!(stage.is_empty());
    }

    /// 자리를 건너뛰거나 땅 위로 나온 뒤 거리의 조각이 하나씩 오는 동안에는 차가 없고, 다 온 장에 한꺼번에 나온다. 그 뒤에는
    /// 보이는 차가 생기거나 없어지지 않는다.
    #[test]
    fn cars_come_once_after_a_jump() {
        let (data, hills, power) = Grounds::load_files().unwrap();
        let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&db, "K1", 0, 1., None, None);
        let c = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
        let kit = Surfaces::open();
        street_materials(&kit);
        let land = SeoulLand::new(&c, &data, &Arc::new(Clearance::new(&c)));
        let grounds = Grounds::new(&land, &kit, hills, power);
        let mut ground = GroundStream::new(&grounds);
        let builder = grounds.clone();
        let mut work: Builder<Key, Job, Piece> = Builder::new(2, move |key, job| match (key, job) {
            (Key::Plot(plot), Job::Plot(order)) => Piece::Plot(builder.build(plot, order)),
            _ => unreachable!("only the ground asks"),
        });
        let (prefs, mut stage) = (Preferences::default(), Stage::default());
        let mut time = 500.;
        // 처음, 몇 km를 건너뜀, 땅속에 들었다 같은 자리로 나옴.
        let [here, there] = ["의정부", "방학"].map(|name| c.stations.iter().find(|s| s.stop.name == name).unwrap().d);
        for (d, active) in [(here, true), (there, true), (there, false), (there, true)] {
            let p = c.frame(d);
            let (mut partly, mut full) = (0, 0);
            let mut last: Option<HashMap<u64, [f64; 2]>> = None;
            let mut done = false;
            // 조각이 다 온 뒤로도 5초를 본다.
            while full < 50 {
                time += 0.1;
                let view = GroundView { x: p.x, z: p.z, active, hidden: false, time, mode: LightMode::Day, extent: [d - 300., d + 480.], distance: d };
                ground.update(&view, &prefs, &mut work, &mut stage);
                if !done {
                    match work.wait() {
                        Some((Key::Plot(plot), Piece::Plot(built))) => ground.accept(plot, built, &mut stage),
                        Some(_) => unreachable!(),
                        None => done = true,
                    }
                }
                ground.drive(&view, &prefs, &mut stage);
                let missing = ground.wanted.iter().any(|p| matches!(p, Plot::Street(cell) if !ground.streets.contains_key(cell)));
                assert_eq!(ground.cut, missing, "{d} m");
                if !active || missing {
                    partly += usize::from(missing);
                    full += usize::from(!missing);
                    continue;
                }
                full += 1;
                let now: HashMap<u64, [f64; 2]> = ground.traffic.drawn().collect();
                assert!(!now.is_empty(), "{d} m: 차가 없음");
                let far = |[x, z]: &[f64; 2]| (x - p.x).hypot(z - p.z) > 480.;
                if let Some(last) = &last {
                    assert!(last.iter().all(|(name, at)| now.contains_key(name) || far(at)), "{d} m: 없어짐");
                    assert!(now.iter().all(|(name, at)| last.contains_key(name) || far(at)), "{d} m: 생김");
                }
                last = Some(now);
            }
            assert!(!active || partly > 10, "{d} m: 조각이 하나씩 오지 않음 {partly}");
        }
        ground.dispose(&mut stage);
        assert!(stage.is_empty());
    }

    /// 거리의 조각이 다 오기 전에 굴에서 나와도, 나오는 장에 온 조각의 차가 있고 그 뒤로는 보이는 데서 생기거나 없어지지 않는다.
    #[test]
    fn cars_are_there_when_the_train_comes_out() {
        let (data, hills, power) = Grounds::load_files().unwrap();
        let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&db, "K1", 0, 1., None, None);
        let c = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
        let kit = Surfaces::open();
        street_materials(&kit);
        let land = SeoulLand::new(&c, &data, &Arc::new(Clearance::new(&c)));
        let grounds = Grounds::new(&land, &kit, hills, power);
        let mut ground = GroundStream::new(&grounds);
        let builder = grounds.clone();
        let mut work: Builder<Key, Job, Piece> = Builder::new(2, move |key, job| match (key, job) {
            (Key::Plot(plot), Job::Plot(order)) => Piece::Plot(builder.build(plot, order)),
            _ => unreachable!("only the ground asks"),
        });
        let (prefs, mut stage) = (Preferences::default(), Stage::default());
        let d = c.stations.iter().find(|s| s.stop.name == "방학").unwrap().d;
        let p = c.frame(d);
        // 스물다섯 가운데 열다섯이 왔을 때 나온다.
        const HERE: usize = 15;
        let (mut time, mut late, mut full) = (500., 0, 0);
        let mut last: Option<HashMap<u64, [f64; 2]>> = None;
        while full < 50 {
            time += 0.1;
            let hidden = ground.streets.len() < HERE;
            let view = GroundView { x: p.x, z: p.z, active: true, hidden, time, mode: LightMode::Day, extent: [d - 300., d + 480.], distance: d };
            ground.update(&view, &prefs, &mut work, &mut stage);
            ground.drive(&view, &prefs, &mut stage);
            assert_eq!(ground.cut, hidden);
            if !hidden {
                let missing = ground.wanted.iter().any(|p| matches!(p, Plot::Street(cell) if !ground.streets.contains_key(cell)));
                (late, full) = (late + usize::from(missing), full + usize::from(!missing));
                let now: HashMap<u64, [f64; 2]> = ground.traffic.drawn().collect();
                assert!(!now.is_empty(), "차가 없음");
                let far = |[x, z]: &[f64; 2]| (x - p.x).hypot(z - p.z) > 480.;
                if let Some(last) = &last {
                    assert!(last.iter().all(|(name, at)| now.contains_key(name) || far(at)), "없어짐");
                    assert!(now.iter().all(|(name, at)| last.contains_key(name) || far(at)), "생김");
                }
                last = Some(now);
            }
            match work.wait() {
                Some((Key::Plot(plot), Piece::Plot(built))) => ground.accept(plot, built, &mut stage),
                Some(_) => unreachable!(),
                None => (),
            }
        }
        assert!(late > 5, "조각이 나온 뒤에 오지 않음 {late}");
        ground.dispose(&mut stage);
        assert!(stage.is_empty());
    }
}
