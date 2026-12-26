//! `src/scene/cityscape.ts`: which buildings exist around the viewer.
//!
//! `City` is the fixed part, shared by the threads that build: the records,
//! the ground and the railway clearance. `Skyline` follows the viewer,
//! names what has to be built as `Job`s and puts finished models into the
//! scene. The Tokyo half of the web module has no counterpart here.
use super::building_clearance::{fit_building, inside_building};
use super::distant_city::{self, DistantCity};
use super::geometry::{Batch, OnStreet};
use super::infill::load_seoul_buildings;
use super::land::{Cell, Land, Towers};
use super::materials::LightMode;
use super::gwangmyeong_yard::terminal_site;
use super::riverbus::river_bus_footprint;
use super::road_network::RoadNetwork;
use super::seoul_facades::{BARK, SeoulBlock, SeoulBlocks, dangsan_infill, seoul_roof_height};
use super::seoul_icons::{SeoulIcons, seoul_icon};
use super::seoul_landmarks::{noryangjin_market, on_horizon};
use super::stations::street_lifts::street_lifts;
use super::stations::line78_town::line78_landmarks;
use super::stations::town::named_row;
use super::street_finish::Streets;
use super::subway_entrances::{has_entrance, subway_entrances};
use super::town::{self, Town};
use crate::course::Course;
use crate::js;
use crate::material::Surfaces;
use crate::model::{Model, ModelId, SceneSink};
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock};

pub const TILE: f64 = 176.;
type Key = (i32, i32);
fn key(x: f64, z: f64) -> Key {
    ((x / TILE).floor() as i32, (z / TILE).floor() as i32)
}
/// The 250 m cell of the streets.
fn street_cell(x: f64, z: f64) -> Cell {
    ((x / 250.).floor() as i32, (z / 250.).floor() as i32)
}

/// Every mapped building by tile. The same for all lines.
pub struct Blocks {
    tiles: HashMap<Key, Vec<SeoulBlock>>,
    /// The keys of `tiles` as they first appear in the records.
    order: Vec<Key>,
    /// Places in `tiles` of those seen from beyond 12 tiles.
    skyline: HashMap<Key, Vec<u32>>,
}
impl Blocks {
    pub fn new(rows: Vec<SeoulBlock>) -> Self {
        let (mut tiles, mut skyline) = (HashMap::<Key, Vec<SeoulBlock>>::new(), HashMap::<Key, Vec<u32>>::new());
        let mut order = vec![];
        for mut b in rows {
            dangsan_infill(&mut b);
            named_row(&mut b);
            if river_bus_footprint(b.x, b.z) || seoul_icon(b.x, b.z, false) || terminal_site(b.x, b.z) {
                continue;
            }
            let k = key(b.x, b.z);
            let tile = tiles.entry(k).or_default();
            if tile.is_empty() {
                order.push(k);
            }
            if on_horizon(b.x, b.z, b.h) || seoul_icon(b.x, b.z, true) {
                skyline.entry(k).or_default().push(tile.len() as u32);
            }
            tile.push(b);
        }
        Self { tiles, order, skyline }
    }
    /// Read once and kept while any line uses them.
    pub fn load() -> Result<Arc<Self>, String> {
        static KEPT: Mutex<std::sync::Weak<Blocks>> = Mutex::new(std::sync::Weak::new());
        let mut kept = KEPT.lock().unwrap();
        if let Some(blocks) = kept.upgrade() {
            return Ok(blocks);
        }
        let blocks = Arc::new(Self::new(load_seoul_buildings()?));
        *kept = Arc::downgrade(&blocks);
        Ok(blocks)
    }
    fn tile(&self, k: Key) -> &[SeoulBlock] {
        self.tiles.get(&k).map_or(&[], Vec::as_slice)
    }
}

/// `land.skyline`: the bridges and the towers the records do not have.
pub type Background = Box<dyn Fn(&Batch, f64, f64, &mut dyn FnMut(&SeoulBlock)) + Send + Sync>;
/// `Clearance::floor(x, z, w, l, angle)`: the roof of a railway below, or -∞.
pub type Clear = Box<dyn Fn(f64, f64, f64, f64, f64) -> f64 + Send + Sync>;
/// `traffic.park(batch, x, y, z, yaw, color, suv)`.
pub type Parking = fn(&Batch, f64, f64, f64, f64, u32, bool);
/// The outlines of one tile after `fit_building`, each on first use. None
/// for the many that keep their shape.
type Fitted = Box<[OnceLock<Option<Vec<f64>>>]>;

pub struct City {
    pub course: Arc<Course>,
    pub kit: Arc<Surfaces>,
    pub land: Arc<dyn Land>,
    pub clearance: Clear,
    pub roads: Arc<RoadNetwork>,
    pub blocks: Arc<Blocks>,
    pub background: Background,
    pub park: Parking,
    fitted: HashMap<Key, OnceLock<Fitted>>,
    /// Quarters the records leave empty.
    town: Town,
}
impl City {
    pub fn new(
        course: Arc<Course>, kit: Arc<Surfaces>, land: Arc<dyn Land>, clearance: Clear, roads: Arc<RoadNetwork>,
        blocks: Arc<Blocks>, background: Background, park: Parking,
    ) -> Self {
        let fitted = blocks.tiles.keys().map(|k| (*k, OnceLock::new())).collect();
        Self { course, kit, land, clearance, roads, blocks, background, park, fitted, town: Town::default() }
    }
    pub fn with_town(self, town: Town) -> Self {
        Self { town, ..self }
    }
    /// A record with its outline cut back from the roads.
    fn footprint(&self, k: Key, i: usize) -> Cow<'_, SeoulBlock> {
        let rows = self.blocks.tile(k);
        let tile = self.fitted[&k].get_or_init(|| rows.iter().map(|_| OnceLock::new()).collect());
        let row = &rows[i];
        match tile[i].get_or_init(|| fit_building(row, &self.roads)) {
            None => Cow::Borrowed(row),
            Some(outline) => Cow::Owned(SeoulBlock { outline: Some(outline.clone()), ..*row }),
        }
    }
    /// The highest roof over a point, or -∞.
    pub fn roof(&self, x: f64, z: f64) -> f64 {
        let mut top = f64::NEG_INFINITY;
        let (u, v) = key(x, z);
        for i in u - 1..=u + 1 {
            for j in v - 1..=v + 1 {
                for (n, row) in self.blocks.tile((i, j)).iter().enumerate() {
                    if inside_building(row, x, z) && inside_building(&self.footprint((i, j), n), x, z) {
                        top = js::max(top, self.land.ground(row.x, row.z) + seoul_roof_height(row, x, z));
                    }
                }
                let town = self.town.plot((i, j));
                for row in town.iter().flat_map(|t| &t.homes).map(|h| &h.row).filter(|r| inside_building(r, x, z)) {
                    top = js::max(top, self.land.ground(row.x, row.z) + row.h);
                }
            }
        }
        top
    }
    /// The top of what the quarters lay on the terrain at a point, or -∞.
    pub fn covering(&self, x: f64, z: f64) -> f64 {
        let ground = self.land.ground(x, z);
        match self.town.cover(key(x, z), x, z) {
            Some(rise) if !town::masked(&self.clearance, x, z, ground) => ground + rise,
            _ => f64::NEG_INFINITY,
        }
    }
    /// `onStreet` for a viewer in a cell of the roads. The web lays the 5x5
    /// streets around the viewer before it builds anything here, so the
    /// answer does not depend on which of them have arrived.
    fn streets(&self, (u, v): Cell) -> OnStreet {
        let tiles = (u - 2..=u + 2).flat_map(|i| (v - 2..=v + 2).map(move |j| (i, j))).collect();
        Streets { roads: self.roads.clone(), tiles: Arc::new(tiles) }.check()
    }
    fn blocks(&self, name: &'static str, near: Cell) -> SeoulBlocks {
        let mut b = SeoulBlocks::new(&self.course, &self.kit, name);
        b.batch.streets = Some(self.streets(near));
        b
    }
    /// One detailed tile with its shops, stairwells and trees, for a viewer
    /// in the cell `near` of the roads.
    pub fn tile(&self, k: Key, mode: LightMode, near: Cell) -> Model {
        let mut b = self.blocks("Seoul tile", near);
        let land = &*self.land;
        let floor = &self.clearance;
        for (i, row) in self.blocks.tile(k).iter().enumerate() {
            let SeoulBlock { x, z, w, l, yaw, .. } = *row;
            let datum = land.ground(x, z);
            let low = floor(x, z, w + 0.2, l + 0.23, yaw * 0.001);
            if low <= datum && !land.on_track(x, z, w, l, yaw * 0.001) {
                b.building(&self.footprint(k, i), datum, mode, Some(land), low);
                b.courtyard(row, land, floor);
            }
        }
        if let Some(plot) = self.town.plot(k) {
            town::draw(&mut b, &plot, land, floor, mode);
        }
        subway_entrances(&b.batch, land, k);
        street_lifts(&b.batch, land, k);
        line78_landmarks(&b.batch, land, k, mode);
        if k == (-39, 20) {
            b.dangsan_street(land);
        }
        // The nearest tile with a building, so that it is asked for.
        if k == (-38, 18) {
            super::props::placing::yanghwa_parking(&b.batch);
        }
        if k == (47, -21) {
            super::props::placing::jungnang_paths(&b.batch);
        }
        if k == (371, -202) {
            super::props::placing::chuncheon_square(&b.batch);
        }
        if k == (-77, 158) {
            super::props::placing::gojan_railway_park(&b.batch);
        }
        if k == (34, -55) {
            super::props::placing::changdong_island(&b.batch);
        }
        super::props::placing::under_between(&b.batch, k);
        b.finish()
    }
    /// Everything between the detailed tiles and the haze.
    pub fn horizon(&self, cx: f64, cz: f64, mode: LightMode) -> Horizon {
        const NO: f64 = f64::NEG_INFINITY;
        let near = street_cell(cx, cz);
        let mut b = self.blocks("Seoul skyline", near);
        let roads = self.blocks("Distant road bridges", near).batch;
        let parked = self.blocks("Parked cars", near).batch;
        let land = &*self.land;
        let mut towers = vec![];
        (self.background)(&b.batch, cx, cz, &mut |row| {
            let SeoulBlock { x, z, w, l, .. } = *row;
            if river_bus_footprint(x, z) || seoul_icon(x, z, js::hypot(&[cx - x, cz - z]) >= 3200.) {
                return;
            }
            if self.blocks.tile(key(x, z)).iter().any(|v| v.x == x && v.z == z && v.w == w && v.l == l) {
                return;
            }
            let outline = fit_building(row, &self.roads).or_else(|| row.outline.clone());
            towers.push(SeoulBlock { outline, ..*row });
        });
        for row in &towers {
            b.building(row, land.ground(row.x, row.z), mode, None, NO);
        }
        // The same footprint can be close to another line but distant from
        // this camera. Keep a cheap silhouette until the detailed block loads.
        let (u, v) = key(cx, cz);
        // The IFC towers and Parc.1 are 2.5–3 km from the north bank.
        // Stream their real footprints out to the camera's haze boundary.
        for i in -20i32..=20 {
            for j in -20i32..=20 {
                let range = i.abs().max(j.abs());
                if range <= 3 {
                    continue;
                }
                let k = (u + i, v + j);
                let rows = self.blocks.tile(k);
                let mut place = |n: usize| {
                    let SeoulBlock { x, z, w, l, h, .. } = rows[n];
                    // Retain low shopfronts on the first two rings outside the
                    // detailed tiles, then reduce density as projected area falls.
                    if h < 14. && range > 5 && w * l < if range > 8 { 530. } else { 240. } {
                        return;
                    }
                    if seoul_icon(x, z, true) {
                        if js::hypot(&[cx - x, cz - z]) >= 3200. {
                            return;
                        }
                    } else if h < 32. && i * i + j * j > 144 {
                        return;
                    }
                    b.building(&self.footprint(k, n), land.ground(x, z), mode, None, NO);
                };
                if range > 12 {
                    self.blocks.skyline.get(&k).into_iter().flatten().for_each(|n| place(*n as usize));
                } else {
                    (0..rows.len()).for_each(place);
                    // The same limits as for the buildings of the records.
                    let town = self.town.plot(k);
                    for row in town.iter().flat_map(|t| &t.homes).map(|h| &h.row) {
                        let small = row.w * row.l < if range > 8 { 530. } else { 240. };
                        if row.h < 14. && range > 5 && small || row.h < 32. && i * i + j * j > 144 {
                            continue;
                        }
                        b.building(row, land.ground(row.x, row.z), mode, None, NO);
                    }
                }
            }
        }
        if js::hypot(&[-3337. - cx, 5122. - cz]) < 3200. {
            b.tower63(land.ground(-3337., 5122.), mode);
        }
        if js::hypot(&[cx + 3558., cz - 5695.]) < 2400. {
            noryangjin_market(&b.batch, land.ground(-3558., 5695.), mode);
        }
        if js::hypot(&[-1820. - cx, 4554. - cz]) < 1300. {
            b.ichon(land, &self.clearance, &roads, &parked, &self.park);
        }
        let mut blocks = b.finish();
        for draw in &mut blocks.draws {
            (draw.cast_shadow, draw.receive_shadow) = (false, false);
        }
        Horizon { blocks, roads: roads.finish(), parked: parked.finish() }
    }
    pub fn make(&self, job: Job) -> Piece {
        match job {
            Job::Tile(k, mode, near) => Piece::Tile(self.tile(k, mode, near)),
            Job::Horizon([x, z], mode) => Piece::Horizon(self.horizon(f64::from_bits(x), f64::from_bits(z), mode)),
        }
    }
}
pub struct Horizon {
    pub blocks: Model,
    pub roads: Model,
    pub parked: Model,
}

/// Something to build on another thread with `City::make`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    /// With the cell of the roads the viewer is in.
    Tile(Key, LightMode, Cell),
    /// The bits of the viewer's x and z.
    Horizon([u64; 2], LightMode),
}
impl std::hash::Hash for Job {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        match *self {
            Self::Tile(k, mode, near) => (k, mode as u8, near).hash(h),
            Self::Horizon(at, mode) => (at, mode as u8).hash(h),
        }
    }
}
pub enum Piece {
    Tile(Model),
    Horizon(Horizon),
}

/// The viewer and the settings the city depends on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub x: f64,
    pub z: f64,
    /// False deep inside a tunnel.
    pub active: bool,
    pub mode: LightMode,
    pub clear: bool,
    pub low: bool,
    pub terrain: bool,
    pub roads: bool,
    pub cars: bool,
}
/// `active` of the web for a viewer on the train.
pub fn near_daylight(c: &Course, d: f64) -> bool {
    !c.tunnel(d) || !c.tunnel(d + 335.) || !c.tunnel(d - 335.)
}

pub struct Skyline {
    pub city: Arc<City>,
    distant: DistantCity,
    icons: SeoulIcons,
    built: HashMap<Key, (LightMode, ModelId)>,
    /// Tiles on their way, by the mode they are built for.
    asked: HashMap<Key, LightMode>,
    horizon: Option<[ModelId; 3]>,
    /// The centre of the horizon on screen.
    origin: (f64, f64),
    /// Tile and mode the horizon was last asked for, and that request.
    far: Option<(Key, LightMode)>,
    pending: Option<Job>,
    last: Option<(Key, LightMode, bool)>,
    shown: [bool; 3],
    bark: Option<bool>,
}
impl Skyline {
    pub fn new(city: Arc<City>, towers: &Towers) -> Self {
        let mut distant = DistantCity::default();
        // In the order of the files, which decides between walls in one plane.
        for row in city.blocks.order.iter().flat_map(|k| city.blocks.tile(*k)) {
            if row.h >= 22. && !seoul_icon(row.x, row.z, true) {
                distant.add(row, false);
            }
        }
        for &[x, z, w, l, yaw, h] in towers.values().flatten() {
            if h < 22. || seoul_icon(x, z, true) || river_bus_footprint(x, z) {
                continue;
            }
            if city.blocks.tile(key(x, z)).iter().any(|r| r.x == x && r.z == z) {
                continue;
            }
            distant.add(&SeoulBlock { x, z, w, l, yaw, h, ..SeoulBlock::default() }, true);
        }
        Self {
            city,
            distant,
            icons: SeoulIcons::default(),
            built: HashMap::new(),
            asked: HashMap::new(),
            horizon: None,
            origin: (0., 0.),
            far: None,
            pending: None,
            last: None,
            shown: [true; 3],
            bark: None,
        }
    }
    /// Move the viewer. Returns what to build; hand each result to `accept`.
    pub fn update(&mut self, sink: &mut dyn SceneSink, view: View) -> Vec<Job> {
        let View { x, z, active, mode, .. } = view;
        let city = self.city.clone();
        let kit = &city.kit;
        let here = key(x, z);
        let mut jobs = vec![];
        if self.bark != Some(view.terrain) && kit.has(BARK) {
            self.bark = Some(view.terrain);
            kit.edit(BARK, false, |m| m.visible = view.terrain);
        }
        if active && self.far != Some((here, mode)) {
            self.far = Some((here, mode));
            let job = Job::Horizon([x.to_bits(), z.to_bits()], mode);
            self.pending = Some(job);
            jobs.push(job);
            if self.horizon.is_none() {
                self.origin = (x, z);
            }
        }
        self.far_parts(sink, view);
        self.show(sink, [active, active && view.roads, active && view.cars]);
        if self.last == Some((here, mode, active)) {
            return jobs;
        }
        self.last = Some((here, mode, active));
        let need: HashSet<Key> = if active {
            (here.0 - 3..=here.0 + 3).flat_map(|a| (here.1 - 3..=here.1 + 3).map(move |b| (a, b))).collect()
        } else {
            HashSet::new()
        };
        self.built.retain(|k, (_, id)| {
            let keep = need.contains(k);
            if !keep {
                sink.remove(*id);
            }
            keep
        });
        self.asked.retain(|k, _| need.contains(k));
        let mut missing: Vec<Key> = need
            .into_iter()
            .filter(|k| self.built.get(k).is_none_or(|b| b.0 != mode) && self.asked.get(k) != Some(&mode))
            .filter(|k| !city.blocks.tile(*k).is_empty() || has_entrance(*k) || city.town.has(*k))
            .collect();
        missing.sort_by_key(|k| ((k.0 - here.0).abs().max((k.1 - here.1).abs()), *k));
        for k in missing {
            self.asked.insert(k, mode);
            jobs.push(Job::Tile(k, mode, street_cell(x, z)));
        }
        jobs
    }
    fn far_parts(&mut self, sink: &mut dyn SceneSink, view: View) {
        let city = self.city.clone();
        let (x, z) = self.origin;
        let (i, j) = key(view.x, view.z);
        self.icons.update(sink, &city.kit, &|x, z| city.land.ground(x, z), x, z, view.mode, view.active);
        let at = distant_city::View { x, z, mode: view.mode, visible: view.active && view.clear, low: view.low };
        let detailed = |u: f64, v: f64, h: f64, background: bool| {
            if background {
                let cell = |v: f64| (v / 250.).floor();
                return js::max((cell(u) - cell(x)).abs(), (cell(v) - cell(z)).abs()) <= 9.;
            }
            let (a, b) = key(u, v);
            let (dx, dz) = (a - i, b - j);
            let r = dx.abs().max(dz.abs());
            r <= 12 && (h >= 32. || dx * dx + dz * dz <= 144) || r <= 20 && on_horizon(u, v, h)
        };
        self.distant.update(sink, &city.kit, at, &|x, z| city.land.road_base(x, z), &detailed);
    }
    /// Visibility of the horizon, the distant bridges and the parked cars.
    fn show(&mut self, sink: &mut dyn SceneSink, shown: [bool; 3]) {
        if let Some(ids) = self.horizon {
            for i in 0..3 {
                if self.shown[i] != shown[i] {
                    sink.set_node_visible(ids[i], 0, shown[i]);
                }
            }
        }
        self.shown = shown;
    }
    /// Put a finished piece on screen, unless the viewer has moved on.
    pub fn accept(&mut self, sink: &mut dyn SceneSink, job: Job, piece: Piece) {
        match (job, piece) {
            (Job::Tile(k, mode, _), Piece::Tile(model)) => {
                if self.asked.get(&k) != Some(&mode) {
                    return;
                }
                self.asked.remove(&k);
                let id = sink.insert(model);
                if let Some((_, old)) = self.built.insert(k, (mode, id)) {
                    sink.remove(old);
                }
            }
            (Job::Horizon([x, z], _), Piece::Horizon(h)) => {
                if self.pending != Some(job) {
                    return;
                }
                self.pending = None;
                let ids = [h.blocks, h.roads, h.parked].map(|m| sink.insert(m));
                for (id, shown) in ids.into_iter().zip(self.shown) {
                    if !shown {
                        sink.set_node_visible(id, 0, false);
                    }
                }
                for id in self.horizon.replace(ids).into_iter().flatten() {
                    sink.remove(id);
                }
                self.origin = (f64::from_bits(x), f64::from_bits(z));
            }
            _ => unreachable!("a piece of another kind"),
        }
    }
    pub fn dispose(&mut self, sink: &mut dyn SceneSink) {
        self.icons.dispose(sink);
        self.distant.dispose(sink);
        for (_, id) in self.built.drain().map(|b| b.1) {
            sink.remove(id);
        }
        for id in self.horizon.take().into_iter().flatten() {
            sink.remove(id);
        }
        (self.far, self.last, self.pending) = (None, None, None);
        self.asked.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Matrix4;
    use crate::model::{Instance, Shape};
    use crate::oracle::{Value, check, course};
    use crate::scene::road_network::tests::network;
    use crate::scene::seoul_facades::{
        load_seoul_trees,
        tests::{Ground, covered, merged, mode, park},
    };
    use crate::scene::shop_map::load_shop_map;

    /// Keeps models as the renderer would.
    #[derive(Default)]
    struct Stage {
        models: HashMap<u64, Model>,
        next: u64,
    }
    impl SceneSink for Stage {
        fn insert(&mut self, model: Model) -> ModelId {
            self.next += 1;
            self.models.insert(self.next, model);
            ModelId(self.next)
        }
        fn remove(&mut self, id: ModelId) {
            self.models.remove(&id.0).expect("removed twice");
        }
        fn set_transform(&mut self, _: ModelId, _: usize, _: &Matrix4) {}
        fn set_node_visible(&mut self, id: ModelId, node: usize, visible: bool) {
            self.models.get_mut(&id.0).unwrap().nodes[node].visible = visible;
        }
        fn set_draw_visible(&mut self, id: ModelId, draw: usize, visible: bool) {
            self.models.get_mut(&id.0).unwrap().draws[draw].visible = visible;
        }
        fn write_instances(&mut self, id: ModelId, draw: usize, first: usize, instances: &[Instance]) {
            let list = &mut self.models.get_mut(&id.0).unwrap().draws[draw].instances;
            let end = first + instances.len();
            if list.len() < end {
                list.resize(end, instances[0]);
            }
            list[first..end].copy_from_slice(instances);
        }
        fn set_instance_count(&mut self, id: ModelId, draw: usize, count: usize) {
            self.models.get_mut(&id.0).unwrap().draws[draw].instances.truncate(count);
        }
        fn write_morph_weights(&mut self, _: ModelId, _: usize, _: &[f32]) {}
        fn write_texture(&mut self, _: u64, _: [u32; 4], _: &[u8]) {}
    }
    fn towers() -> Towers {
        crate::seoul::pack::towers()
    }
    fn packed(name: &str) -> Vec<u8> {
        std::fs::read(format!("{}/../../../assets/data/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
    }

    #[test]
    fn same_as_web() {
        crate::seoul::city::set_source(|file| std::fs::read(format!("{}/../../../assets/{file}", env!("CARGO_MANIFEST_DIR"))).ok());
        load_shop_map(&packed("seoul-shops.bin")).unwrap();
        let blocks = Blocks::load().unwrap();
        let towers = Arc::new(towers());
        check("scene/city", |_, input| {
            let (course, kit, mode) = (course(input), Surfaces::open(), mode(input));
            load_seoul_trees(&kit);
            let far = towers.clone();
            let background: Background = Box::new(move |b, x, z, tower| {
                b.block(crate::material::Mat::STEEL, x, 1., z, 2., 3., 4., 0x123456, 0.5);
                for &[a, c, w, l, yaw, h] in far.values().flatten() {
                    if js::hypot(&[a - x, c - z]) < 1500. {
                        tower(&SeoulBlock { x: a, z: c, w, l, yaw, h, ..SeoulBlock::default() });
                    }
                }
            });
            let city = City::new(course, kit.clone(), Arc::new(Ground), Box::new(covered), network(), blocks.clone(), background, park);
            let mut stage = Stage::default();
            let mut skyline = Skyline::new(Arc::new(city), &towers);
            let eyes = input["eyes"].list().iter().map(Value::nums);
            let views = eyes.map(|eye| {
                let (x, z) = (eye[0], eye[1]);
                let view = View { x, z, active: true, mode, clear: true, low: input["low"].bool(), terrain: true, roads: true, cars: true };
                let jobs = skyline.update(&mut stage, view);
                let began = std::time::Instant::now();
                use rayon::prelude::*;
                let pieces: Vec<_> = jobs.into_par_iter().map(|job| (job, skyline.city.make(job), began.elapsed())).collect();
                let count = pieces.len();
                for (job, piece, at) in pieces {
                    if matches!(job, Job::Horizon(..)) {
                        println!("{count} pieces in {:?}, horizon after {at:?}", began.elapsed());
                    }
                    skyline.accept(&mut stage, job, piece);
                }
                // A second look places the far parts around the new horizon.
                assert!(skyline.update(&mut stage, view).is_empty());
                let model = |id: ModelId| &stage.models[&id.0];
                let mut tiles: Vec<(String, Value)> = skyline
                    .built
                    .iter()
                    .filter(|t| !model(t.1.1).draws.is_empty())
                    .map(|(k, t)| (format!("{},{}", k.0, k.1), merged(model(t.1), &kit)))
                    .collect();
                tiles.sort_by(|a, b| a.0.cmp(&b.0));
                let [horizon, roads, parked] = skyline.horizon.unwrap().map(|id| merged(model(id), &kit));
                let find = |name: &str| {
                    let key = crate::material::mat(name);
                    stage.models.values().find(|m| m.draws.first().is_some_and(|d| d.material == key))
                };
                let rows = &find("distant-seoul").unwrap().draws[0].instances;
                let icons = find("seoul-icons").map_or(0, |m| {
                    m.draws.iter().filter(|d| d.visible).map(|d| if let Shape::Standard(g) = &d.shape { g.indices.len() } else { 0 }).sum()
                });
                let roof = |i: i32| skyline.city.roof(x + (i % 20 - 10) as f64 * 37., z + (i / 20 - 10) as f64 * 41.);
                Value::object([
                    ("tiles", Value::Object(tiles)),
                    ("horizon", horizon),
                    ("roads", roads),
                    ("parked", parked),
                    ("distant", Value::F32(bytemuck::cast_slice(rows).to_vec())),
                    ("icons", icons.into()),
                    ("roofs", (0..400).map(roof).collect::<Vec<f64>>().into()),
                ])
            });
            let out = Value::List(views.collect());
            skyline.dispose(&mut stage);
            assert!(stage.models.is_empty(), "models left behind");
            out
        });
    }

    /// Time this thread has really worked, whatever else the machine does.
    #[derive(Clone, Copy)]
    struct Cpu(u64);
    impl Cpu {
        fn now() -> Self {
            unsafe extern "C" {
                fn clock_gettime_nsec_np(clock: u32) -> u64;
            }
            const THREAD_CPUTIME: u32 = 16;
            Self(unsafe { clock_gettime_nsec_np(THREAD_CPUTIME) })
        }
        fn elapsed(self) -> std::time::Duration {
            std::time::Duration::from_nanos(Self::now().0 - self.0)
        }
    }
    /// `cargo test -p seoul-port --release -- --ignored --nocapture cost_of_the_city`
    #[test]
    #[ignore = "a measurement, not a check"]
    fn cost_of_the_city() {
        crate::seoul::city::set_source(|file| std::fs::read(format!("{}/../../../assets/{file}", env!("CARGO_MANIFEST_DIR"))).ok());
        load_shop_map(&packed("seoul-shops.bin")).unwrap();
        let t = Cpu::now();
        let text = crate::seoul::city::unzip("./data/seoul-buildings.bin").unwrap();
        println!("records unpacked {:?}", t.elapsed());
        let t = Cpu::now();
        let rows = crate::scene::infill::parse_blocks(&text).unwrap();
        println!("records read {:?}", t.elapsed());
        let t = Cpu::now();
        Blocks::new(rows);
        println!("records sorted {:?}", t.elapsed());
        let blocks = Blocks::load().unwrap();
        let t = Cpu::now();
        let network = network();
        println!("roads {:?}", t.elapsed());
        let line = crate::oracle::web("scene/geometry");
        let (course, kit, towers) = (course(&line["straight"]["input"]), Surfaces::open(), towers());
        load_seoul_trees(&kit);
        let city = City::new(course, kit, Arc::new(Ground), Box::new(covered), network, blocks, Box::new(|_, _, _, _| ()), park);
        let t = Cpu::now();
        let skyline = Skyline::new(Arc::new(city), &towers);
        println!("index of distant towers {:?}", t.elapsed());
        let (city, night) = (&skyline.city, LightMode::Night);
        let t = Cpu::now();
        city.kit.material(super::super::seoul_facades::seoul_facade(&city.kit, night));
        println!("window sheets {:?}", t.elapsed());
        for pass in ["first", "again"] {
            for (name, x, z) in [("ichon", -1700., 4600.), ("campus", 5790., 1100.), ("yeouido", -3900., 4700.)] {
                let (i, j) = key(x, z);
                let mut times: Vec<(f64, usize)> = vec![];
                for a in i - 3..=i + 3 {
                    for b in j - 3..=j + 3 {
                        let t = Cpu::now();
                        let model = city.tile((a, b), night, street_cell(x, z));
                        let n = model.draws.iter().map(|d| d.instances.len()).sum();
                        times.push((t.elapsed().as_secs_f64() * 1e3, n));
                    }
                }
                times.sort_by(|a, b| a.0.total_cmp(&b.0));
                let total: f64 = times.iter().map(|t| t.0).sum();
                let t = Cpu::now();
                let h = city.horizon(x, z, night);
                let far = t.elapsed();
                let vertices: usize = h.blocks.draws.iter().map(|d| if let Shape::Standard(g) = &d.shape { g.vertices.len() } else { 0 }).sum();
                let t = Cpu::now();
                let n = skyline.distant.select(x, z, false, &|_, _| 20., &|_, _, _, _| false).len();
                println!(
                    "{pass} {name}: 49 tiles {total:.1} ms, median {:.2}, worst {:.2} ({} parts); horizon {far:?}, {vertices} vertices; {n} distant in {:?}",
                    times[24].0, times[48].0, times[48].1, t.elapsed()
                );
            }
        }
    }
}
