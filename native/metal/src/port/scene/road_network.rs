//! The roads of the map and the changes each line makes to them: the
//! `Roads` record and its rows in `src/scene/road-grade.ts`.
use super::road_lanes::relane;
use super::road_survey::survey;
use super::underpass::buried;
use crate::js;
use crate::material::KeyMap;
use crate::seoul::pack::{BLOCK, Streets};
use rayon::prelude::*;
use std::ops::Range;
use std::sync::{Arc, OnceLock};

/// One road segment between two map nodes, at most about 48 m long. See
/// scripts/seoul/roads.py for the columns this comes from.
#[derive(Clone, Debug, Default)]
pub struct Road {
    pub x: f64,
    pub z: f64,
    pub u: f64,
    pub v: f64,
    pub width: f64,
    pub bridge: bool,
    pub freeway: bool,
    /// A median lies on the left of this one-way carriageway.
    pub divided: bool,
    /// Whether the row carries the columns from `salt` on. Plain lanes and
    /// paths of the map do not, and never carry traffic.
    pub chained: bool,
    pub forward: f64,
    pub back: f64,
    /// Number of the chain, and the distance along it in decimetres.
    pub salt: f64,
    pub chain: f64,
    /// Above zero at a marked pedestrian crossing.
    pub crossing: f64,
    /// Turns at both ends in signed centiradians.
    pub begin: f64,
    pub end: f64,
    /// Approach and deck lifts at both ends in decimetres.
    pub lift: [f64; 2],
    /// Junction setbacks and the crossing, in decimetres.
    pub start: f64,
    pub stop: f64,
    pub centre: f64,
    pub speed: f64,
    /// Three bits per forward lane.
    pub turns: f64,
    pub bus_lane: f64,
    pub name: Option<Arc<str>>,
    pub english: Option<Arc<str>>,
    pub kind: RoadKind,
    /// 차로를 고치며 옮긴 도로가 지도에 있던 두 끝과 폭.
    pub mapped: Option<Box<([f64; 4], f64)>>,
    /// 폭이 6 m 이상이던 길을 옆 선로 때문에 그보다 좁혔다. 차로와 보도는 그대로 있다.
    pub squeezed: bool,
}
/// What the overlays of a line or campus know about their own roads.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum RoadKind {
    #[default]
    Mapped,
    /// Longitudinal shift per metre across the way at each end, if joined.
    Campus { steps: bool, start: Option<f64>, end: Option<f64> },
    /// 철길 밑의 지하차도. 그 굴의 두 어귀.
    Under { mouths: [[f64; 2]; 2] },
    /// Ends at a metro bridge deck.
    DeckEnd { x: f64, z: f64, y: f64 },
    /// A ramp with surveyed levels at both ends.
    Ramp { level: [f64; 2], supported: bool },
    /// An overpass drawn with its own parapets.
    Viaduct,
}
impl Road {
    pub fn length(&self) -> f64 {
        js::hypot(&[self.u - self.x, self.v - self.z])
    }
    /// 차로와 보도가 있는 길인가. 6 m보다 좁은 길은 골목이지만, 옆 선로 때문에 좁혀진 길은 아니다.
    pub fn is_street(&self) -> bool {
        self.width >= 6. || self.squeezed
    }
    /// 지도 자료에 적힌 두 끝. 다른 표가 이 좌표로 도로를 찾는다.
    pub fn map_ends(&self) -> [f64; 4] {
        self.mapped.as_deref().map_or([self.x, self.z, self.u, self.v], |(ends, _)| *ends)
    }
    /// 차로를 고치며 옆으로 물러난 연석의 가장 먼 거리.
    pub fn drawn_in(&self) -> f64 {
        self.mapped.as_deref().map_or(0., |([x, z, u, v], width)| {
            let moved = js::max(js::hypot(&[self.x - x, self.z - z]), js::hypot(&[self.u - u, self.v - v]));
            moved + js::max(0., (width - self.width) / 2.)
        })
    }
    pub fn is_campus(&self) -> bool {
        matches!(self.kind, RoadKind::Campus { .. })
    }
    /// The 250 m cell of the midpoint.
    pub fn cell(&self) -> Cell {
        (((self.x + self.u) / 500.).floor() as i32, ((self.z + self.v) / 500.).floor() as i32)
    }
}

/// Index of a 250 m cell.
pub type Cell = (i32, i32);
pub type RoadId = u32;

/// The road map of the whole city, shared by every line. Roads are unpacked
/// in blocks when they are first looked at: a ride passes few of them.
#[derive(Debug, Default)]
pub struct RoadMap {
    blocks: Vec<OnceLock<Box<[Road]>>>,
    packed: Option<Streets>,
    count: usize,
    cells: KeyMap<Cell, Range<RoadId>>,
    /// Corrections of the survey.
    surveyed: Vec<(RoadId, Road)>,
}
impl RoadMap {
    /// The map packed into the program.
    pub fn open() -> Self {
        let (packed, cells) = Streets::open();
        let cells = cells.into_iter().collect();
        let count = packed.count;
        // Blocks read for this are let go again.
        let surveyed = (0..count.div_ceil(BLOCK)).into_par_iter().flat_map_iter(|i| {
            let block = unpack(&packed, i);
            let fixes: Vec<_> = block.iter().enumerate().filter_map(|(n, r)| Some(((i * BLOCK + n) as RoadId, survey(r)?))).collect();
            fixes
        });
        let surveyed = surveyed.collect();
        Self { blocks: vec![OnceLock::new(); count.div_ceil(BLOCK)], packed: Some(packed), count, cells, surveyed }
    }
    pub fn new(cells: impl IntoIterator<Item = (Cell, Vec<Road>)>) -> Self {
        let (mut all, mut map) = (vec![], Self::default());
        for (cell, roads) in cells {
            let first = all.len() as RoadId;
            all.extend(roads);
            map.cells.insert(cell, first..all.len() as RoadId);
        }
        map.count = all.len();
        map.surveyed = all.iter().enumerate().filter_map(|(i, r)| Some((i as RoadId, survey(r)?))).collect();
        let mut rest = all.into_iter();
        while rest.len() > 0 {
            map.blocks.push(OnceLock::from(rest.by_ref().take(BLOCK).collect::<Box<[Road]>>()));
        }
        map
    }
    /// 고치기 전의 도로 모두.
    #[cfg(test)]
    pub fn raw(&self) -> Vec<Road> {
        let packed = self.packed.as_ref().expect("the packed map");
        (0..self.count.div_ceil(BLOCK)).flat_map(|i| packed.block(i)).collect()
    }
    /// The same map before anybody looked at it. What was unpacked goes with the old one.
    pub fn fresh(&self) -> Self {
        let blocks = if self.packed.is_some() { vec![OnceLock::new(); self.blocks.len()] } else { self.blocks.clone() };
        Self { blocks, packed: self.packed.clone(), count: self.count, cells: self.cells.clone(), surveyed: self.surveyed.clone() }
    }
    pub fn len(&self) -> usize {
        self.count
    }
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }
    pub fn cells(&self) -> impl Iterator<Item = Cell> {
        self.cells.keys().copied()
    }
    pub fn range(&self, cell: Cell) -> Range<RoadId> {
        self.cells.get(&cell).cloned().unwrap_or(0..0)
    }
}
/// 한 묶음의 도로를 풀고 차로를 고친다.
fn unpack(packed: &Streets, block: usize) -> Box<[Road]> {
    let mut roads = packed.block(block);
    roads.iter_mut().for_each(relane);
    roads
}
impl std::ops::Index<RoadId> for RoadMap {
    type Output = Road;
    fn index(&self, id: RoadId) -> &Road {
        let (block, n) = (id as usize / BLOCK, id as usize % BLOCK);
        let open = || unpack(self.packed.as_ref().expect("a packed block"), block);
        &self.blocks[block].get_or_init(open)[n]
    }
}
/// The bin of 40 m the web lists roads by.
fn bin(v: f64) -> f64 {
    (v / 40.).floor()
}
pub(super) fn slot(v: f64) -> i16 {
    bin(v) as i16
}
/// First and last bin that list the road, along x and along z.
pub(super) fn bins(road: &Road) -> [[f64; 2]; 2] {
    let r = road.width * 0.5 + 5.;
    [[road.x, road.u], [road.z, road.v]].map(|[a, b]| [bin(a.min(b) - r), bin(a.max(b) + r)])
}
/// 도로와, 그 도로가 적힐 40 m 칸의 처음과 끝. 12바이트다. 먼 도로를 자료를 읽지 않고 거른다.
#[derive(Clone, Copy, Debug)]
pub(super) struct Near {
    pub id: RoadId,
    low: [i16; 2],
    high: [i16; 2],
}
impl Near {
    fn new(id: RoadId, road: &Road) -> Self {
        // 넘치는 값은 두 끝에 머물러, 들어야 할 점을 빠뜨리지 않는다.
        let [[a, u], [b, v]] = bins(road).map(|pair| pair.map(|v| v as i16));
        Self { id, low: [a, b], high: [u, v] }
    }
    /// `at`은 점의 `slot`이다.
    pub fn holds(&self, at: [i16; 2]) -> bool {
        self.low[0] <= at[0] && at[0] <= self.high[0] && self.low[1] <= at[1] && at[1] <= self.high[1]
    }
}
/// 물은 칸마다 한 번 셈한 `Near`. 읽을 때는 잠그지 않는다. 값은 칸만으로 정해지므로 어느 스레드가 먼저 물어도 같다.
#[derive(Debug, Default)]
struct NearLists(OnceLock<Box<[NearSlot]>>);
type NearSlot = OnceLock<Box<NearList>>;
#[derive(Debug)]
struct NearList {
    cell: Cell,
    roads: Box<[Near]>,
    next: NearSlot,
}
/// 베낀 도로망은 고쳐질 수 있어 새로 셈한다.
impl Clone for NearLists {
    fn clone(&self) -> Self {
        Self::default()
    }
}
/// The roads of one line: the shared map and the changes its bridges,
/// ramps and campuses make. Two roads are the same road when their ids are.
#[derive(Clone, Debug, Default)]
pub struct RoadNetwork {
    map: Arc<RoadMap>,
    added: Vec<Road>,
    changed: KeyMap<Cell, Vec<RoadId>>,
    /// Local corrections of the survey, filled by `finish`.
    surveyed: KeyMap<RoadId, RoadId>,
    near: NearLists,
}
impl std::ops::Index<RoadId> for RoadNetwork {
    type Output = Road;
    fn index(&self, id: RoadId) -> &Road {
        match (id as usize).checked_sub(self.map.len()) {
            Some(i) => &self.added[i],
            None => &self.map[id],
        }
    }
}
impl RoadNetwork {
    pub fn new(map: Arc<RoadMap>) -> Self {
        Self { map, ..Self::default() }
    }
    /// One more than the largest id.
    pub fn len(&self) -> usize {
        self.map.len() + self.added.len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// The roads of a cell as the map has them, in its order.
    pub fn cell(&self, cell: Cell) -> impl ExactSizeIterator<Item = RoadId> + Clone + '_ {
        let changed = self.changed.get(&cell);
        let range = if changed.is_some() { 0..0 } else { self.map.range(cell) };
        CellRoads { changed: changed.map_or(&[][..], Vec::as_slice).iter(), range }
    }
    /// The same with the corrections of the survey: what is drawn.
    pub fn corrected(&self, cell: Cell) -> impl ExactSizeIterator<Item = RoadId> + Clone + '_ {
        self.cell(cell).map(|id| self.correct(id))
    }
    /// `corrected`에서 땅속의 지하차도를 뺀 도로가 저마다 닿는 40 m 칸.
    pub(super) fn near(&self, cell: Cell) -> &[Near] {
        const SLOTS: usize = 512;
        let slots = self.near.0.get_or_init(|| (0..SLOTS).map(|_| OnceLock::new()).collect());
        let mut at = &slots[(cell.0.wrapping_mul(31) ^ cell.1) as u32 as usize % SLOTS];
        loop {
            let list = at.get_or_init(|| {
                let roads = self.corrected(cell).map(|id| (id, &self[id])).filter(|(_, r)| !buried(r)).map(|(id, r)| Near::new(id, r)).collect();
                Box::new(NearList { cell, roads, next: OnceLock::new() })
            });
            if list.cell == cell {
                return &list.roads;
            }
            at = &list.next;
        }
    }
    pub fn correct(&self, id: RoadId) -> RoadId {
        self.surveyed.get(&id).copied().unwrap_or(id)
    }
    pub fn has_cell(&self, cell: Cell) -> bool {
        self.changed.contains_key(&cell) || self.map.cells.contains_key(&cell)
    }
    /// Every cell with a list, in no particular order.
    pub fn cells(&self) -> impl Iterator<Item = Cell> + '_ {
        self.map.cells().chain(self.changed.keys().copied().filter(|c| !self.map.cells.contains_key(c)))
    }
    /// A new road, to be listed by `set_cell` or `push`.
    pub fn add(&mut self, road: Road) -> RoadId {
        self.added.push(road);
        self.len() as RoadId - 1
    }
    /// A road made by `add`, not one of the shared map.
    pub fn added_mut(&mut self, id: RoadId) -> &mut Road {
        self.near = NearLists::default();
        &mut self.added[id as usize - self.map.len()]
    }
    pub fn set_cell(&mut self, cell: Cell, roads: Vec<RoadId>) {
        self.near = NearLists::default();
        self.changed.insert(cell, roads);
    }
    /// Add a road at the end of a cell.
    pub fn push(&mut self, cell: Cell, road: Road) -> RoadId {
        let id = self.add(road);
        let mut list: Vec<_> = self.cell(cell).collect();
        list.push(id);
        self.set_cell(cell, list);
        id
    }
    /// Change some roads of a cell. Nothing is copied when none change.
    pub fn edit(&mut self, cell: Cell, mut change: impl FnMut(&Road) -> Edit) {
        let before: Vec<_> = self.cell(cell).collect();
        let mut after = Vec::with_capacity(before.len());
        let mut changed = false;
        for id in before {
            match change(&self[id]) {
                Edit::Keep => after.push(id),
                Edit::Drop => changed = true,
                Edit::Replace(road) => {
                    changed = true;
                    after.push(self.add(*road));
                }
            }
        }
        if changed {
            self.set_cell(cell, after);
        }
    }
    /// The same roads over a fresh map: for reading the whole city once without
    /// keeping it, or for letting go of what was read.
    pub fn fresh(&self) -> Self {
        let Self { map, added, changed, surveyed, near } = self;
        Self { map: Arc::new(map.fresh()), added: added.clone(), changed: changed.clone(), surveyed: surveyed.clone(), near: near.clone() }
    }
    /// Apply the survey. Call once, after the overlays.
    pub fn finish(mut self) -> Arc<Self> {
        self.near = NearLists::default();
        let n = self.map.len();
        let own = self.added.iter().enumerate().filter_map(|(i, r)| Some(((n + i) as RoadId, survey(r)?)));
        let fixes: Vec<_> = self.map.surveyed.iter().cloned().chain(own).collect();
        for (id, road) in fixes {
            let fixed = self.add(road);
            self.surveyed.insert(id, fixed);
        }
        Arc::new(self)
    }
}
pub enum Edit {
    Keep,
    Drop,
    Replace(Box<Road>),
}
#[derive(Clone)]
struct CellRoads<'a> {
    changed: std::slice::Iter<'a, RoadId>,
    range: Range<RoadId>,
}
impl Iterator for CellRoads<'_> {
    type Item = RoadId;
    fn next(&mut self) -> Option<RoadId> {
        self.changed.next().copied().or_else(|| self.range.next())
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.changed.len() + self.range.len();
        (n, Some(n))
    }
}
impl ExactSizeIterator for CellRoads<'_> {}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use serde::de::{Deserialize, Deserializer, Error, IgnoredAny, MapAccess, SeqAccess, Visitor};
    use std::sync::LazyLock;

    /// A row of 9 to 25 columns as roads.py writes it.
    impl<'de> Deserialize<'de> for Road {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            struct Row;
            impl<'de> Visitor<'de> for Row {
                type Value = Road;
                fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                    f.write_str("a road row")
                }
                fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Road, A::Error> {
                    let mut n = [0f64; 22];
                    let mut columns = 0;
                    while columns < n.len() {
                        let Some(v) = seq.next_element()? else { break };
                        n[columns] = v;
                        columns += 1;
                    }
                    if columns < 9 {
                        return Err(A::Error::invalid_length(columns, &self));
                    }
                    let name = |text: Option<&str>| text.filter(|t| !t.is_empty()).map(Arc::from);
                    let (mut korean, mut english, mut divided) = (None, None, false);
                    if columns == n.len() {
                        korean = name(seq.next_element::<std::borrow::Cow<str>>()?.as_deref());
                        english = name(seq.next_element::<std::borrow::Cow<str>>()?.as_deref());
                        divided = seq.next_element::<f64>()?.is_some_and(|v| v != 0.);
                        while seq.next_element::<IgnoredAny>()?.is_some() {}
                    }
                    Ok(Road {
                        x: n[0],
                        z: n[1],
                        u: n[2],
                        v: n[3],
                        width: n[4],
                        bridge: n[5] != 0.,
                        forward: n[6],
                        back: n[7],
                        freeway: n[8] != 0.,
                        salt: n[9],
                        chain: n[10],
                        crossing: n[11],
                        begin: n[12],
                        end: n[13],
                        lift: [n[14], n[15]],
                        start: n[16],
                        stop: n[17],
                        centre: n[18],
                        speed: n[19],
                        turns: n[20],
                        bus_lane: n[21],
                        name: korean,
                        english,
                        divided,
                        chained: columns >= 12,
                        kind: RoadKind::Mapped,
                        mapped: None,
                        squeezed: false,
                    })
                }
            }
            d.deserialize_seq(Row)
        }
    }
    /// The first half of `seoul-streets.bin`: rows by `"i,j"`.
    impl<'de> Deserialize<'de> for RoadMap {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            struct Cells;
            impl<'de> Visitor<'de> for Cells {
                type Value = Vec<(Cell, Vec<Road>)>;
                fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                    f.write_str("road rows by cell")
                }
                fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                    let mut out = vec![];
                    while let Some(key) = map.next_key::<std::borrow::Cow<str>>()? {
                        let cell = key.split_once(',').and_then(|(i, j)| Some((i.parse().ok()?, j.parse().ok()?)));
                        let cell = cell.ok_or_else(|| A::Error::custom(format!("cell {key}")))?;
                        out.push((cell, map.next_value()?));
                    }
                    Ok(out)
                }
            }
            d.deserialize_map(Cells).map(RoadMap::new)
        }
    }

    /// Decompressed file of native/assets/data.
    pub fn data(name: &str) -> Vec<u8> {
        use std::io::Read;
        let path = format!("{}/../../../assets/data/{name}", env!("CARGO_MANIFEST_DIR"));
        let mut out = vec![];
        flate2::read::GzDecoder::new(std::fs::File::open(path).unwrap()).read_to_end(&mut out).unwrap();
        out
    }
    pub static MAP: LazyLock<Arc<RoadMap>> = LazyLock::new(|| Arc::new(RoadMap::open()));
    pub fn network() -> Arc<RoadNetwork> {
        RoadNetwork::new(MAP.clone()).finish()
    }
    /// The columns the web keeps in a row, in order.
    pub fn columns(r: &Road) -> Vec<f64> {
        let flag = |v: bool| v as u32 as f64;
        vec![
            r.x,
            r.z,
            r.u,
            r.v,
            r.width,
            flag(r.bridge),
            r.forward,
            r.back,
            flag(r.freeway),
            r.salt,
            r.chain,
            r.crossing,
            r.begin,
            r.end,
            r.lift[0],
            r.lift[1],
            r.start,
            r.stop,
            r.centre,
            r.speed,
            r.turns,
            r.bus_lane,
            flag(r.divided),
        ]
    }


    #[test]
    fn a_fresh_map_has_the_same_roads_and_keeps_none() {
        let seen = RoadMap::open();
        let ids = [0, 63, 64, seen.len() as RoadId / 2, seen.len() as RoadId - 1];
        let before = ids.map(|i| format!("{:?}", seen[i]));
        let fresh = seen.fresh();
        assert!(fresh.blocks.iter().all(|b| b.get().is_none()) && seen.blocks.iter().any(|b| b.get().is_some()));
        assert_eq!((fresh.len(), fresh.surveyed.len()), (seen.len(), seen.surveyed.len()));
        assert_eq!(ids.map(|i| format!("{:?}", fresh[i])), before);
    }
}
