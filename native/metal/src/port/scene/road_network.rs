//! The roads of the map and the changes each line makes to them: the
//! `Roads` record and its rows in `src/scene/road-grade.ts`.
use super::road_survey::survey;
use crate::js;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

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
}
/// What the overlays of a line or campus know about their own roads.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum RoadKind {
    #[default]
    Mapped,
    /// Longitudinal shift per metre across the way at each end, if joined.
    Campus { steps: bool, start: Option<f64>, end: Option<f64> },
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

/// The road map of the whole city, shared by every line.
#[derive(Debug, Default)]
pub struct RoadMap {
    roads: Vec<Road>,
    cells: HashMap<Cell, Range<RoadId>>,
}
impl RoadMap {
    /// The first half of `seoul-streets.bin`, decompressed and parsed.
    pub fn new(cells: impl IntoIterator<Item = (Cell, Vec<Road>)>) -> Self {
        let mut map = Self::default();
        for (cell, roads) in cells {
            let first = map.roads.len() as RoadId;
            map.roads.extend(roads);
            map.cells.insert(cell, first..map.roads.len() as RoadId);
        }
        map
    }
    pub fn cells(&self) -> impl Iterator<Item = Cell> {
        self.cells.keys().copied()
    }
}
/// The roads of one line: the shared map and the changes its bridges,
/// ramps and campuses make. Two roads are the same road when their ids are.
#[derive(Clone, Debug, Default)]
pub struct RoadNetwork {
    map: Arc<RoadMap>,
    added: Vec<Road>,
    changed: HashMap<Cell, Vec<RoadId>>,
    /// Local corrections of the survey, filled by `finish`.
    surveyed: HashMap<RoadId, RoadId>,
}
impl std::ops::Index<RoadId> for RoadNetwork {
    type Output = Road;
    fn index(&self, id: RoadId) -> &Road {
        let n = self.map.roads.len();
        self.map.roads.get(id as usize).unwrap_or_else(|| &self.added[id as usize - n])
    }
}
impl RoadNetwork {
    pub fn new(map: Arc<RoadMap>) -> Self {
        Self { map, ..Self::default() }
    }
    /// One more than the largest id.
    pub fn len(&self) -> usize {
        self.map.roads.len() + self.added.len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// The roads of a cell as the map has them, in its order.
    pub fn cell(&self, cell: Cell) -> impl ExactSizeIterator<Item = RoadId> + Clone + '_ {
        let changed = self.changed.get(&cell);
        let range = if changed.is_some() { 0..0 } else { self.map.cells.get(&cell).cloned().unwrap_or(0..0) };
        CellRoads { changed: changed.map_or(&[][..], Vec::as_slice).iter(), range }
    }
    /// The same with the corrections of the survey: what is drawn.
    pub fn corrected(&self, cell: Cell) -> impl ExactSizeIterator<Item = RoadId> + Clone + '_ {
        self.cell(cell).map(|id| self.correct(id))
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
        &mut self.added[id as usize - self.map.roads.len()]
    }
    pub fn set_cell(&mut self, cell: Cell, roads: Vec<RoadId>) {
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
    /// Apply the survey. Call once, after the overlays.
    pub fn finish(mut self) -> Arc<Self> {
        let fixes: Vec<_> = self.cells().flat_map(|c| self.cell(c)).filter_map(|id| survey(&self[id]).map(|road| (id, road))).collect();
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

