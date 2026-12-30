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
use super::shop_hours::{Trade, timer_off};
use super::shop_map::shops_at;
use super::stations::arex_hall_cheongna::cheongna_site;
use super::stations::exit_walk::exit_walks;
use super::stations::guil_house::{guil_house, guil_tile};
use super::stations::line2_exits::stairs_front;
use super::stations::line2_sindorim::{garden_front, garden_tile};
use super::stations::street_lifts::street_lifts;
use super::stations::line34_town::{has_line34_landmark, line34_landmarks};
use super::stations::line78_town::{has_landmark, line78_landmarks};
use super::stations::sky_dome::{dome_tile, sky_dome};
use super::stations::town::named_row;
use super::street_finish::Streets;
use super::stations::hall_stands::plain_halls;
use super::subway_entrances::{clear_entrances, has_entrance, subway_entrances};
use super::town::{self, Town};
use super::world::pieces::{Shown, discard};
use crate::course::Course;
use crate::js;
use crate::material::Surfaces;
use crate::model::{Model, SceneSink};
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

/// A record of whole numbers, as nearly all of the 358,910 are, in 28 bytes instead of 96.
struct Row {
    place: [i32; 2],
    /// Width, length, yaw, height, kind, floors and number.
    rest: [i16; 7],
    /// One more than the numbers of the outline, or 0 without one.
    count: u16,
    /// Where they start in those of the tile.
    first: u32,
}
/// The buildings of one tile. `row` gives them back bit for bit.
struct Tile {
    rows: Box<[Row]>,
    outlines: Box<[i16]>,
    /// Those with other numbers, by their place in `rows`.
    odd: Box<[(u32, SeoulBlock)]>,
}
/// The same number as an integer, if it is one that fits. -0 is not.
fn whole<T: TryFrom<i64>>(v: f64) -> Option<T> {
    let n = v as i64;
    if (n as f64).to_bits() == v.to_bits() { T::try_from(n).ok() } else { None }
}
impl Tile {
    fn new(blocks: Vec<SeoulBlock>) -> Self {
        let (mut rows, mut outlines, mut odd) = (Vec::with_capacity(blocks.len()), vec![], vec![]);
        for b in blocks {
            let pack = |first: usize| {
                let mut rest = [0i16; 7];
                for (to, v) in rest.iter_mut().zip([b.w, b.l, b.yaw, b.h, b.kind, b.floors, b.number]) {
                    *to = whole(v)?;
                }
                let outline: Vec<i16> = b.outline.iter().flatten().map(|v| whole(*v)).collect::<Option<_>>()?;
                let count = if b.outline.is_some() { u16::try_from(outline.len() + 1).ok()? } else { 0 };
                Some((Row { place: [whole(b.x)?, whole(b.z)?], rest, count, first: first as u32 }, outline))
            };
            if let Some((row, outline)) = pack(outlines.len()) {
                rows.push(row);
                outlines.extend(outline);
            } else {
                odd.push((rows.len() as u32, b));
                rows.push(Row { place: [0; 2], rest: [0; 7], count: 0, first: 0 });
            }
        }
        Self { rows: rows.into(), outlines: outlines.into(), odd: odd.into() }
    }
    fn row(&self, i: usize) -> SeoulBlock {
        if let Ok(k) = self.odd.binary_search_by_key(&(i as u32), |o| o.0) {
            return self.odd[k].1.clone();
        }
        let Row { place, rest, count, first } = &self.rows[i];
        let ([x, z], [w, l, yaw, h, kind, floors, number]) = (place.map(f64::from), rest.map(f64::from));
        let outline = (*count > 0).then(|| self.outlines[*first as usize..][..usize::from(*count) - 1].iter().map(|v| f64::from(*v)).collect());
        SeoulBlock { x, z, w, l, yaw, h, kind, floors, number, outline }
    }
    fn all(&self) -> impl Iterator<Item = SeoulBlock> + '_ {
        (0..self.rows.len()).map(|i| self.row(i))
    }
}
/// Every mapped building by tile. The same for all lines.
pub struct Blocks {
    tiles: HashMap<Key, Tile>,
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
            if river_bus_footprint(b.x, b.z) || seoul_icon(b.x, b.z, false) || terminal_site(b.x, b.z) || cheongna_site(b.x, b.z) {
                continue;
            }
            if !plain_halls() {
                clear_entrances(&mut b);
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
        let tiles = tiles.into_iter().map(|(k, rows)| (k, Tile::new(rows))).collect();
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
    /// Whether a mapped building stands within `gap` metres of a point.
    fn near(&self, x: f64, z: f64, gap: f64) -> bool {
        let (u, v) = key(x, z);
        let spots = [[0., 0.], [gap, 0.], [-gap, 0.], [0., gap], [0., -gap]];
        (u - 1..=u + 1).flat_map(|i| (v - 1..=v + 1).map(move |j| (i, j))).filter_map(|k| self.tiles.get(&k)).flat_map(Tile::all).any(|row| {
            (row.x - x).abs().max((row.z - z).abs()) < (row.w + row.l) * 0.5 + gap + 2.
                && spots.iter().any(|s| inside_building(&row, x + s[0], z + s[1]))
        })
    }
    fn tile(&self, k: Key) -> Vec<SeoulBlock> {
        self.tiles.get(&k).map_or(vec![], |t| t.all().collect())
    }
}

/// Whether a tree at a point would grow through the wall of a mapped building.
/// Buildings are cut back to 0.65 m from the carriageway, closer than the trees.
pub fn beside_building(x: f64, z: f64, gap: f64) -> bool {
    static BLOCKS: OnceLock<Option<Arc<Blocks>>> = OnceLock::new();
    BLOCKS.get_or_init(|| Blocks::load().ok()).as_ref().is_some_and(|b| b.near(x, z, gap))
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
    fn footprint(&self, k: Key, i: usize) -> SeoulBlock {
        let rows = &self.blocks.tiles[&k];
        let tile = self.fitted[&k].get_or_init(|| rows.rows.iter().map(|_| OnceLock::new()).collect());
        let mut row = rows.row(i);
        if let Some(outline) = tile[i].get_or_init(|| fit_building(&row, &self.roads)) {
            row.outline = Some(outline.clone());
        }
        row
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
            Some(rise) if !town::masked(&self.clearance, x, z, ground) && !self.land.hollow(x, z) => self.town.level(key(x, z), &*self.land, x, z).unwrap_or(ground) + rise,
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
    /// Whether a record keeps clear of the railway over a floor at `low`.
    /// Stations have models of their own in place of the boxes of the records.
    /// 건물의 외곽을 도로에서 물릴 때 지하차도는 빼므로(`fit_building`), 둑의 밖으로 나온 굴의 길을 막고 선 건물은 여기서 뺀다
    /// (용산 북쪽의 새창로).
    fn stands(&self, row: &SeoulBlock, low: f64) -> bool {
        let SeoulBlock { x, z, w, l, yaw, .. } = *row;
        let floor = self.land.ground(x, z);
        low <= floor && !self.land.on_track(x, z, w, l, yaw * 0.001) && !self.land.across_bore(floor, &|px, pz| inside_building(row, px, pz))
    }
    /// The same from afar, so that nothing disappears on the way there.
    fn stands_afar(&self, row: &SeoulBlock) -> bool {
        self.stands(row, (self.clearance)(row.x, row.z, row.w + 0.2, row.l + 0.23, row.yaw * 0.001))
    }
    /// 가게가 있어, 영업시간이 바뀌면 다시 짓는 칸.
    fn trades(&self, k: Key) -> bool {
        self.blocks.tiles.get(&k).is_some_and(|t| t.all().any(|b| !shops_at(b.x, b.z).is_empty()))
    }
    /// 1층일 수 있는 가게가 있는 칸.
    fn trades_below(&self, k: Key) -> bool {
        self.blocks.tiles.get(&k).is_some_and(|t| t.all().any(|b| shops_at(b.x, b.z).iter().any(|p| p.floor < 2.)))
    }
    /// 칸의 가게가 따르는 시각. 위층 가게만 있는 칸은 한두 집뿐이라 칸마다 정한 때까지 간판을 모두 켜 둔다.
    fn hours_at(&self, k: Key, trade: Option<Trade>) -> Option<Trade> {
        let seed = f64::from((k.0.wrapping_mul(7919) ^ k.1.wrapping_mul(46187)) as u32);
        trade.filter(|now| timer_off(seed, *now) || self.trades_below(k))
    }
    /// One detailed tile with its shops, stairwells and trees, for a viewer
    /// in the cell `near` of the roads.
    pub fn tile(&self, k: Key, mode: LightMode, near: Cell) -> Model {
        self.tile_at(k, mode, near, None)
    }
    /// `tile`과 같되 가게가 영업시간을 따른다. 시각이 없으면 `mode`가 정한다.
    pub fn tile_at(&self, k: Key, mode: LightMode, near: Cell, trade: Option<Trade>) -> Model {
        let mut b = self.blocks("Seoul tile", near);
        b.trade = self.hours_at(k, trade);
        let land = &*self.land;
        let floor = &self.clearance;
        for (i, row) in self.blocks.tile(k).iter().enumerate() {
            let SeoulBlock { x, z, w, l, yaw, .. } = *row;
            let datum = land.ground(x, z);
            let low = floor(x, z, w + 0.2, l + 0.23, yaw * 0.001);
            if self.stands(row, low) {
                b.building(&self.footprint(k, i), datum, mode, Some(land), low);
                b.courtyard(row, land, floor);
            }
        }
        if let Some(plot) = self.town.plot(k) {
            town::draw(&mut b, &plot, land, floor, mode);
        }
        super::stations::plaza::plaza(&b.batch, land, floor, k, self.park);
        subway_entrances(&b.batch, land, k);
        let middle = |i: i32| (f64::from(i) + 0.5) * 176.;
        let (roof, road) = (|x: f64, z: f64| self.roof(x, z), self.streets(street_cell(middle(k.0), middle(k.1))));
        street_lifts(&b.batch, land, k, &roof, &road);
        exit_walks(&b.batch, land, k, &roof, &road);
        stairs_front(&b.batch, land, k, &roof, &road);
        line78_landmarks(&b.batch, land, k, mode);
        line34_landmarks(&b.batch, land, floor, k, mode);
        if guil_tile(k) {
            guil_house(&b.batch, land);
        }
        if garden_tile(k) {
            garden_front(&b.batch, land);
        }
        if dome_tile(k) {
            sky_dome(&b.batch, land);
        }
        if k == (-39, 20) {
            b.dangsan_street(land);
        }
        // The nearest tile with a building, so that it is asked for.
        if k == (-38, 18) {
            super::props::placing::yanghwa_parking(&b.batch);
        }
        if k == super::stations::airport_mall::CORNER {
            super::stations::airport_mall::airport_corner(&b.batch);
        }
        if k == (47, -21) {
            super::props::placing::jungnang_paths(&b.batch);
        }
        if k == super::props::placing::WATER_TOWERS {
            super::props::placing::water_towers(&b.batch, &|x, z| land.ground(x, z));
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
                if dome_tile(k) {
                    sky_dome(&b.batch, land);
                }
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
                    if self.stands_afar(&rows[n]) {
                        b.building(&self.footprint(k, n), land.ground(x, z), mode, None, NO);
                    }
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
                        if self.stands_afar(row) {
                            b.building(row, land.ground(row.x, row.z), mode, None, NO);
                        }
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
            Job::Tile(k, mode, near, trade) => Piece::Tile(self.tile_at(k, mode, near, trade)),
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
    /// With the cell of the roads the viewer is in, and the hours of the shops.
    Tile(Key, LightMode, Cell, Option<Trade>),
    /// The bits of the viewer's x and z.
    Horizon([u64; 2], LightMode),
}
impl std::hash::Hash for Job {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        match *self {
            Self::Tile(k, mode, near, trade) => (k, mode as u8, near, trade).hash(h),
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
    /// 가게의 영업시간. 빛을 직접 고르면 없다.
    pub trade: Option<Trade>,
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

/// 칸을 지은 때의 빛과 영업시간.
type Hour = (LightMode, Option<Trade>);
/// 화면에 있는 칸.
struct Built {
    hour: Hour,
    /// 간판의 그림을 함께 붙들어, 그 그림을 쓰는 끝 모델이 사라질 때 놓는다.
    shown: Shown,
}

pub struct Skyline {
    pub city: Arc<City>,
    distant: DistantCity,
    icons: SeoulIcons,
    built: HashMap<Key, Built>,
    /// Tiles on their way, by the mode and the hours they are built for.
    asked: HashMap<Key, Hour>,
    horizon: Option<[Shown; 3]>,
    /// The centre of the horizon on screen.
    origin: (f64, f64),
    /// Tile and mode the horizon was last asked for, and that request.
    far: Option<(Key, LightMode)>,
    pending: Option<Job>,
    last: Option<(Key, Hour, bool)>,
    shown: [bool; 3],
    bark: Option<bool>,
}
impl Skyline {
    pub fn new(city: Arc<City>, towers: &Towers) -> Self {
        let mut distant = DistantCity::default();
        // In the order of the files, which decides between walls in one plane.
        for row in city.blocks.order.iter().flat_map(|k| city.blocks.tile(*k)) {
            if row.h >= 22. && !seoul_icon(row.x, row.z, true) {
                distant.add(&row, false);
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
        let View { x, z, active, mode, trade, .. } = view;
        let hour = (mode, trade);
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
        if self.last == Some((here, hour, active)) {
            return jobs;
        }
        self.last = Some((here, hour, active));
        let need: HashSet<Key> = if active {
            (here.0 - 3..=here.0 + 3).flat_map(|a| (here.1 - 3..=here.1 + 3).map(move |b| (a, b))).collect()
        } else {
            HashSet::new()
        };
        for (_, old) in self.built.extract_if(|k, _| !need.contains(k)) {
            old.shown.remove(kit, sink);
        }
        // 가게가 없는 칸은 영업시간이 바뀌어도 그대로 쓴다.
        for (k, b) in &mut self.built {
            if b.hour != hour && b.hour.0 == mode && !city.trades(*k) {
                b.hour = hour;
            }
        }
        self.asked.retain(|k, _| need.contains(k));
        let mut missing: Vec<Key> = need
            .into_iter()
            .filter(|k| self.built.get(k).is_none_or(|b| b.hour != hour))
            .filter(|k| self.asked.get(k).is_none_or(|a| *a != hour && (a.0 != mode || city.trades(*k))))
            .filter(|k| !city.blocks.tile(*k).is_empty() || has_entrance(*k) || has_landmark(*k) || has_line34_landmark(*k) || guil_tile(*k) || dome_tile(*k) || city.town.has(*k) || super::stations::plaza::has(*k))
            .collect();
        missing.sort_by_key(|k| ((k.0 - here.0).abs().max((k.1 - here.1).abs()), *k));
        for k in missing {
            self.asked.insert(k, hour);
            jobs.push(Job::Tile(k, mode, street_cell(x, z), trade));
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
        if let Some(parts) = &self.horizon {
            for i in 0..3 {
                if self.shown[i] != shown[i] {
                    sink.set_node_visible(parts[i].id, 0, shown[i]);
                }
            }
        }
        self.shown = shown;
    }
    /// Put a finished piece on screen, unless the viewer has moved on.
    pub fn accept(&mut self, sink: &mut dyn SceneSink, job: Job, piece: Piece) {
        match (job, piece) {
            (Job::Tile(k, mode, _, trade), Piece::Tile(model)) => {
                let hour = (mode, trade);
                if self.asked.get(&k) != Some(&hour) {
                    return discard(&self.city.kit, &model);
                }
                self.asked.remove(&k);
                // 새 칸이 먼저 붙들므로 같은 그림은 다시 그리지 않는다.
                let shown = Shown::new(model, sink);
                if let Some(old) = self.built.insert(k, Built { hour, shown }) {
                    old.shown.remove(&self.city.kit, sink);
                }
            }
            (Job::Horizon([x, z], _), Piece::Horizon(h)) => {
                let models = [h.blocks, h.roads, h.parked];
                if self.pending != Some(job) {
                    return models.iter().for_each(|m| discard(&self.city.kit, m));
                }
                self.pending = None;
                let parts = models.map(|m| Shown::new(m, sink));
                for (part, shown) in parts.iter().zip(self.shown) {
                    if !shown {
                        sink.set_node_visible(part.id, 0, false);
                    }
                }
                for old in self.horizon.replace(parts).into_iter().flatten() {
                    old.remove(&self.city.kit, sink);
                }
                self.origin = (f64::from_bits(x), f64::from_bits(z));
            }
            _ => unreachable!("a piece of another kind"),
        }
    }
    pub fn dispose(&mut self, sink: &mut dyn SceneSink) {
        self.icons.dispose(sink);
        self.distant.dispose(sink);
        for (_, old) in self.built.drain() {
            old.shown.remove(&self.city.kit, sink);
        }
        for old in self.horizon.take().into_iter().flatten() {
            old.remove(&self.city.kit, sink);
        }
        (self.far, self.last, self.pending) = (None, None, None);
        self.asked.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::{Material, WEB_LOOK, mat};
    use crate::scene::shop_hours::testing::{DECEMBER, JUNE, at};
    use crate::scene::shop_map::load_shop_map;
    use crate::scene::storefronts::testing::{Ground, batch};
    use crate::scene::world::stage::Stage;

    fn city(rows: Vec<SeoulBlock>) -> City {
        let b = batch();
        City::new(
            b.course.clone(),
            b.kit.clone(),
            Arc::new(Ground::new(true)),
            Box::new(|_, _, _, _, _| f64::NEG_INFINITY),
            Arc::new(RoadNetwork::default()),
            Arc::new(Blocks::new(rows)),
            Box::new(|_, _, _, _| ()),
            |_, _, _, _, _, _, _| (),
        )
    }
    /// 위층 가게만 있는 칸도 다시 짓는다. 22시까지는 시각이 없는 것과 같고, 그 뒤 칸마다 흩어져 05시에는 모두 영업시간을 따른다.
    #[test]
    fn tiles_with_shops_upstairs_only_close_too() {
        if WEB_LOOK {
            return;
        }
        load_shop_map(&crate::seoul::city::read("data/seoul-shops.bin").unwrap()).unwrap();
        let mut rows = load_seoul_buildings().unwrap();
        rows.retain(|b| !shops_at(b.x, b.z).is_empty());
        let city = city(rows);
        // 칸에 담은 자리로는 가게를 찾지 못하는 건물뿐인 칸은 앱도 다시 짓지 않는다.
        let shops: Vec<Key> = city.blocks.order.iter().copied().filter(|k| city.trades(*k)).collect();
        assert!(shops.len() * 10 > city.blocks.order.len() * 9, "{} {}", shops.len(), city.blocks.order.len());
        let (upstairs, street): (Vec<Key>, Vec<Key>) = shops.into_iter().partition(|k| !city.trades_below(*k));
        assert!(!upstairs.is_empty() && upstairs.len() * 20 < street.len(), "{} {}", upstairs.len(), street.len());
        for day in [JUNE, DECEMBER] {
            let follow = |hour: f64| upstairs.iter().filter(|k| city.hours_at(**k, Some(at(day, hour))).is_some()).count();
            assert!([12., 20., 22.].iter().all(|hour| follow(*hour) == 0));
            assert!(0 < follow(23.) && follow(23.) < follow(24.5) && follow(24.5) < upstairs.len());
            assert_eq!(follow(5.), upstairs.len());
            for hour in [12., 22., 5.] {
                let now = Some(at(day, hour));
                assert!(street.iter().all(|k| city.hours_at(*k, now) == now));
            }
        }
        assert!(upstairs.iter().all(|k| city.trades(*k) && city.hours_at(*k, None).is_none()));
        assert!(!city.trades((100_000, 0)));
    }

    /// 여러 칸이 나눠 쓰는 그림은 칸을 다시 짓거나 한 칸만 사라질 때 남고, 끝 모델과 함께 놓인다.
    #[test]
    fn signs_go_with_the_last_model_that_shows_them() {
        let city = city(vec![]);
        let (course, kit) = (city.course.clone(), city.kit.clone());
        let (mut sky, mut stage) = (Skyline::new(Arc::new(city), &Towers::default()), Stage::default());
        const SHARED: &str = "나눠 쓰는 간판";
        const OWN: &str = "한 칸의 간판";
        const LATE: &str = "늦은 칸의 간판";
        let has = |name: &str| kit.has(mat(name));
        let model = |names: &[&str]| {
            let b = Batch::new(&course, &kit, "");
            for name in names {
                if !b.kit.has(mat(name)) {
                    b.kit.set(name, Material::basic());
                }
                b.own_sign(mat(name));
            }
            b.finish()
        };
        let job = |k: Key, mode: LightMode| Job::Tile(k, mode, (0, 0), None);
        for (k, mode, names) in [
            ((0, 0), LightMode::Day, &[SHARED, OWN][..]),
            ((1, 0), LightMode::Day, &[SHARED][..]),
            ((0, 0), LightMode::Night, &[SHARED, OWN][..]),
        ] {
            sky.asked.insert(k, (mode, None));
            sky.accept(&mut stage, job(k, mode), Piece::Tile(model(names)));
            assert!(has(SHARED) && has(OWN), "{k:?} {mode:?}");
        }
        // 기다리지 않는 칸은 제 것만 놓는다.
        sky.accept(&mut stage, job((2, 0), LightMode::Night), Piece::Tile(model(&[SHARED, LATE])));
        assert!(has(SHARED) && !has(LATE));
        sky.built.remove(&(0, 0)).unwrap().shown.remove(&kit, &mut stage);
        assert!(has(SHARED) && !has(OWN));
        // 먼 풍경도 붙든다.
        let far = Job::Horizon([0; 2], LightMode::Night);
        let horizon = || Piece::Horizon(Horizon { blocks: model(&[SHARED]), roads: Model::default(), parked: Model::default() });
        sky.accept(&mut stage, far, horizon());
        sky.pending = Some(far);
        sky.accept(&mut stage, far, horizon());
        sky.built.remove(&(1, 0)).unwrap().shown.remove(&kit, &mut stage);
        assert!(has(SHARED));
        sky.dispose(&mut stage);
        assert!(!has(SHARED) && stage.is_empty());
    }

    #[test]
    fn a_tile_gives_its_buildings_back() {
        let all = load_seoul_buildings().unwrap();
        let tile = Tile::new(all.clone());
        assert!(tile.odd.is_empty());
        assert!(tile.all().eq(all));
        let plain = SeoulBlock { x: 3., z: -4., w: 5., ..SeoulBlock::default() };
        let odd = [
            SeoulBlock { yaw: 0.5, ..plain.clone() },
            plain.clone(),
            SeoulBlock { outline: Some(vec![]), ..plain.clone() },
            SeoulBlock { outline: Some(vec![1., 2.25]), ..plain.clone() },
            SeoulBlock { outline: Some(vec![-7., 40000.]), ..plain.clone() },
            SeoulBlock { outline: Some(vec![-7., 9.]), ..plain },
        ];
        let tile = Tile::new(odd.to_vec());
        assert_eq!(tile.odd.len(), 3);
        assert!(tile.all().eq(odd));
    }
}
