//! `src/scene/road-grade.ts`, and the road network it grades.
use super::cheongdam::cheongdam_road;
use super::clearance::Clearance;
use super::gyeongwon_road::gyeongwon_overpass;
use super::han_crossings::{dongho_approach, hallim_level, han_deck_floor};
use super::magok::banghwa_deck;
use super::oksu_bank::oksu_road_level;
use super::road_survey::survey;
use super::seoul_bridges::metro_deck_level;
use super::ttukseom::ttukseom_road_level;
use crate::course::Course;
use crate::js::{self, Num};
use rayon::prelude::*;
use std::collections::{HashMap, HashSet, VecDeque};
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

/// The DEM is coarser than a carriageway. Account for the high side of a
/// hillside and river-bank cuts. Use an isotropic sample at shared nodes so
/// even across a change of heading the next segment starts at the same Y.
fn road_level(ground: &Ground, x: f64, z: f64, width: f64, c: &Course) -> f64 {
    let y = ground(x, z);
    if width < 6. {
        return y + 0.16;
    }
    let r = width * 0.56 + 2.2;
    let high = [ground(x - r, z), ground(x + r, z), ground(x, z - r), ground(x, z + r)].into_iter().fold(y, js::max);
    let level = js::min(y + 3.4, high) + 0.29;
    if level >= 6.21 {
        return level;
    }
    // Only raise roads in a rendered river rectangle. Reclaimed land in
    // Incheon can be below the Han waterline without touching any river.
    for [start, end] in c.track.water.iter().flatten().copied() {
        let p = c.frame((start + end) / 2.);
        let (dx, dz) = (x - p.x, z - p.z);
        if js::abs(dx * p.dx + dz * p.dz) < (end - start) / 2. + 550. && js::abs(dz * p.dx - dx * p.dz) < 1800. {
            return js::max(level, js::min(js::min(6.21, c.frame(start).y - 2.34), c.frame(end).y - 2.34));
        }
    }
    level
}

/// OSM 315423463/1506939316 (Ichon-ro) and 315423445 (Noryangjin-ro
/// 17-gil). The DEM contains the rail cut. The generic 3.8 m lift leaves
/// gaps when the centre segments are rejected by railway clearance.
/// Estimate a shared deck height above the portals and taper to road grade
/// using the existing ramp weights at each node, even across tile borders.
pub fn han_overpass(c: &Course, x: f64, z: f64, lift: f64) -> Option<f64> {
    // The road curves around the west corner of Yeongdeungpo station.
    // The ordinary 3.8 m uplift would send cars through the low islands.
    // Follow the two approach spans out to where the divided roads meet.
    if js::truthy(lift) && (-6639. ..=-6163.).contains(&x) && (5625. ..=5762.).contains(&z) && c.line.code.starts_with("K1") {
        let level = 25.9 - 0.052 * js::max(js::max(0., x + 6236.), -6457. - x);
        if level > 19.2 {
            return Some(level);
        }
    }
    let h = c.track.han.as_ref()?;
    if !js::truthy(lift) {
        return None;
    }
    // Start the descent beyond the outer running tracks, while still
    // on the long approach spans. Horizontal distances are map estimates.
    let dir = c.dir as f64;
    if (-1840. ..=-1680.).contains(&x) && (4522. ..=4658.).contains(&z) {
        return Some(c.frame(h.north - dir * 177.).y + 9.6 - 0.14 * js::max(js::max(0., -1808. - x), x + 1751.));
    }
    if (-3018. ..=-2787.).contains(&x) && (5603. ..=5737.).contains(&z) {
        return Some(c.frame(h.south + dir * 350.).y + 9.6 - 0.14 * js::max(js::max(0., -2960. - x), x + 2891.));
    }
    None
}

#[derive(Clone)]
struct Point {
    local: bool,
    base: f64,
    cap: f64,
    fixed: Option<f64>,
    floor: f64,
    y: f64,
    /// Level over a shallow tunnel mouth, which replaces the ceiling.
    portal: Option<f64>,
}
impl Default for Point {
    fn default() -> Self {
        Self {
            local: true,
            base: f64::NEG_INFINITY,
            cap: f64::INFINITY,
            fixed: None,
            floor: f64::NEG_INFINITY,
            y: f64::NEG_INFINITY,
            portal: None,
        }
    }
}
/// The levels of a road before its neighbours are considered, and the
/// limits it puts on its two ends.
struct Edge {
    initial: Grade,
    ends: [Point; 2],
    /// Level difference the road can climb over its length.
    drop: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grade {
    pub a: f64,
    pub b: f64,
    pub upper: bool,
    pub overpass: bool,
    pub roof: f64,
}
impl Grade {
    /// Whether the span would cross the clearance of the trains.
    pub fn blocked(&self) -> bool {
        self.roof > js::min(self.a, self.b) - 0.7 && self.roof < js::max(self.a, self.b) + 9.1 - 1e-6
    }
}

/// The terrain before roads are cut into it, at (x, z).
pub type Ground = dyn Fn(f64, f64) -> f64 + Send + Sync;

const BLOCK: f64 = 1024.;
const NODES: usize = 32;
/// Ceilings for the 32 m terrain vertices of one 1024 m block.
type Cuts = Box<[f64; NODES * NODES]>;
/// Road levels of one line, solved when it is made. Reading is free of
/// locks, so tiles can be built on several threads.
pub struct RoadGrade {
    pub course: Arc<Course>,
    pub clearance: Arc<Clearance>,
    pub roads: Arc<RoadNetwork>,
    ground: Arc<Ground>,
    heights: HashMap<(Num, Num), f64>,
    solved: HashMap<RoadId, Grade>,
    cuts: HashMap<Cell, OnceLock<Cuts>>,
}
impl RoadGrade {
    pub fn new(course: Arc<Course>, ground: Arc<Ground>, clearance: Arc<Clearance>, roads: Arc<RoadNetwork>) -> Self {
        let mut grade = Self { course, clearance, roads, ground, heights: HashMap::new(), solved: HashMap::new(), cuts: HashMap::new() };
        grade.solve();
        grade
    }
    /// The levels of one road alone.
    fn edge(&self, r: &Road) -> Edge {
        let &Road { x, z, u, v, width: w, bridge, freeway, .. } = r;
        let c = &*self.course;
        let length = r.length();
        let mut roof = self.clearance.floor((x + u) / 2., (z + v) / 2., w, length, -js::atan2(u - x, v - z));
        let banghwa = if c.line.code == "Ke" { banghwa_deck(r) } else { None };
        let (mut upper, mut deck) = (false, 0);
        let mut ends = [Point::default(), Point::default()];
        let mut initial = |i: usize, x: f64, z: f64| {
            let lift = r.lift[i];
            let level = road_level(&*self.ground, x, z, w, c);
            let han = han_overpass(c, x, z, lift);
            let boxed = cheongdam_road(c, r, x, z, level + 0.1 * lift);
            deck += han.is_some() as u32;
            upper |= boxed.is_some() && i == 0;
            let local = boxed.unwrap_or_else(|| match han {
                None => level + 0.1 * lift,
                Some(han) => level + (han - level) * lift / 38.,
            });
            let y = if bridge { js::max(local, han_deck_floor(c, r, x, z).unwrap_or(local)) } else { local };
            let metro = metro_deck_level(c, r, x, z)
                .or_else(|| dongho_approach(c, r, x, z))
                .or_else(|| oksu_road_level(c, r, x, z))
                .or_else(|| ttukseom_road_level(c, r, x, z));
            if metro.is_some() {
                roof = f64::NEG_INFINITY;
            }
            let fixed = metro.or_else(|| hallim_level(r, x, z)).or_else(|| match &banghwa {
                Some(b) => Some(if i != 0 { b.end } else { b.y }),
                None if (3950. ..=4780.).contains(&z) => boxed,
                None => None,
            });
            let p = &mut ends[i];
            if let Some(fixed) = fixed {
                p.cap = fixed;
                p.fixed = Some(fixed);
            }
            if (bridge || han.is_some()) && lift == 38. {
                p.floor = y;
            }
            p.base = fixed.unwrap_or(y);
            y
        };
        let (a, b) = (initial(0, x, z), initial(1, u, v));
        let gw = gyeongwon_overpass(c, r);
        let overpass = bridge && (deck == 2 || gw);
        if roof != f64::NEG_INFINITY {
            // The wide street and its side roads east of Sinnae run over a
            // shallow tunnel. The low DEM south of the portal would otherwise
            // put the approach on the wrong side of the vault. Allow roughly
            // 12 m above rail level for the bore, soil cover and roadway slab.
            // OSM 1227652835 west of Maseok's east portal. In November 2025
            // the lane ran across the field above the bore, open to the sky.
            // https://map.kakao.com/?panoid=1202946488&pan=354.6&map_attribute=ROADVIEW
            let gyeongchun = c.line.code.starts_with("Kf");
            let maseok = gyeongchun && x == 31118. && z == -10086. && u == 31119. && v == -10112.;
            if maseok || gyeongchun && (11310. ..=11460.).contains(&x) && (-6188. ..=-6020.).contains(&z) {
                for p in &mut ends {
                    p.portal = Some(roof + if maseok { 4. } else { 5.65 });
                }
            } else if !gw && roof >= js::max(a, b) + if bridge && !overpass && !upper { 5.5 } else { 9.1 } {
                // A road under a viaduct must not be promoted onto the tracks.
                for p in &mut ends {
                    p.cap = js::min(p.cap, roof - 9.1);
                }
            } else if bridge || js::min(a, b) >= roof {
                let floor = roof + if overpass || upper { 1.88 } else { 0.86 };
                for p in &mut ends {
                    p.floor = js::max(p.floor, floor);
                }
            }
        }
        if w >= 6. || bridge || roof != f64::NEG_INFINITY {
            ends.iter_mut().for_each(|p| p.local = false);
        }
        // Ease the climb where the narrow field lane levels off at the T.
        let crest = w == 5. && (31100. ..=31135.).contains(&x) && (-10140. ..=-10025.).contains(&z) && c.line.code.starts_with("Kf");
        let rate = if freeway {
            0.055
        } else if bridge || w >= 12. || crest {
            0.07
        } else if w >= 6. {
            0.085
        } else {
            0.115
        };
        Edge { initial: Grade { a, b, upper, overpass, roof }, ends, drop: length * rate }
    }
    /// The roads near the line, each once, in a fixed order: bridges far
    /// from the track first, then the cells along it.
    fn nearby(&self) -> Vec<RoadId> {
        let (c, roads) = (&*self.course, &*self.roads);
        let mut cells: Vec<Cell> = vec![];
        let mut bridges: Vec<Cell> = vec![];
        if c.length > 0. {
            // Only 5x5 cells are rendered at street level. Include a one-cell
            // margin for camera offsets and ramps beyond the visible boundary.
            let (mut near, mut far) = (HashSet::new(), HashSet::new());
            let mut last = None;
            for step in 0..=(c.length / 50.) as usize {
                let d = step as f64 * 50.;
                if c.tunnel(d) {
                    continue;
                }
                let p = c.frame(d);
                let here = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
                if last.replace(here) == Some(here) {
                    continue;
                }
                let mut around = |r: i32, seen: &mut HashSet<Cell>, list: &mut Vec<Cell>| {
                    for i in here.0 - r..=here.0 + r {
                        for j in here.1 - r..=here.1 + r {
                            if seen.insert((i, j)) {
                                list.push((i, j));
                            }
                        }
                    }
                };
                around(3, &mut near, &mut cells);
                around(9, &mut far, &mut bridges);
            }
            bridges.retain(|cell| !near.contains(cell));
        } else {
            cells.extend(roads.cells());
            cells.sort_unstable();
        }
        let far = bridges.into_iter().flat_map(|cell| roads.cell(cell)).filter(|id| roads[*id].bridge && roads[*id].width >= 7.);
        let near = cells.into_iter().flat_map(|cell| roads.corrected(cell)).filter(|id| !roads[*id].is_campus());
        far.chain(near).collect()
    }
    fn solve(&mut self) {
        let ids = self.nearby();
        let edges: Vec<Edge> = ids.par_iter().map(|id| self.edge(&self.roads[*id])).collect();
        let mut names: HashMap<(Num, Num), u32> = HashMap::with_capacity(ids.len() * 2);
        let mut points: Vec<Point> = vec![];
        let mut ends: Vec<[u32; 2]> = Vec::with_capacity(ids.len());
        for (id, edge) in ids.iter().zip(&edges) {
            let r = &self.roads[*id];
            ends.push([0, 1].map(|i| {
                let at = if i == 0 { (Num(r.x), Num(r.z)) } else { (Num(r.u), Num(r.v)) };
                *names.entry(at).or_insert_with(|| {
                    points.push(Point::default());
                    points.len() as u32 - 1
                })
            }));
            let [first, last] = ends[ends.len() - 1].map(|i| i as usize);
            for (i, e) in [first, last].into_iter().zip(&edge.ends) {
                let p = &mut points[i];
                p.local &= e.local;
                p.base = js::max(p.base, e.base);
                p.floor = js::max(p.floor, e.floor);
                if e.fixed.is_some() {
                    p.fixed = e.fixed;
                }
                p.cap = js::min(p.cap, e.cap);
            }
            if edge.ends[0].portal.is_some() {
                // Both ends share the level of the portal.
                for (i, e) in [first, last].into_iter().zip(&edge.ends) {
                    let top = js::max(points[i].fixed.unwrap_or(f64::NEG_INFINITY), e.portal.unwrap());
                    points[i].fixed = Some(top);
                    points[i].cap = top;
                }
            }
        }
        // Neighbours of a point in the order of the roads.
        let links = Links::new(points.len(), &ends, &edges);
        // Solve the two grade envelopes across the connected roads. Carry
        // ceilings down from underpasses first, then extend each climb from
        // the high end so it can never displace that ceiling further away.
        for p in &mut points {
            // Local streets contour the hillside. A full arterial fill here
            // creates a false viaduct across every low point in a village.
            p.cap = js::min(p.cap, js::max(js::max(3., p.base), p.floor) + if p.local { 0.5 } else { 11. });
        }
        links.spread(|to, from, drop| {
            let limit = points[from].cap + drop;
            let lower = points[to].cap > limit;
            if lower {
                points[to].cap = limit;
            }
            lower
        });
        for p in &mut points {
            p.y = p.fixed.unwrap_or_else(|| js::min(p.cap, js::max(p.base, p.floor)));
        }
        links.spread(|to, from, drop| {
            let limit = points[from].y - drop;
            let higher = points[to].fixed.is_none() && points[to].y < limit;
            if higher {
                points[to].y = limit;
            }
            higher
        });
        // Ease slope changes at shared nodes. Move at most halfway to a
        // feasible neighbour average so that moving both ends together
        // cannot exceed the grade limit. Keep surveyed deck anchors fixed.
        let eased: Vec<f64> = (0..points.len())
            .into_par_iter()
            .map(|i| {
                let p = &points[i];
                let near = links.of(i);
                if p.fixed.is_some() || near.len() < 2 {
                    return p.y;
                }
                let (mut lo, mut hi, mut sum, mut weight) = (p.floor, p.cap, 0., 0.);
                for &(to, drop) in near {
                    let y = points[to as usize].y;
                    lo = js::max(lo, y - drop);
                    hi = js::min(hi, y + drop);
                    let w = 1. / js::max(0.05, drop);
                    sum += w * y;
                    weight += w;
                }
                if lo < hi { 0.5 * (p.y + js::min(hi, js::max(lo, sum / weight))) } else { p.y }
            })
            .collect();
        for ((id, edge), [first, last]) in ids.iter().zip(&edges).zip(ends) {
            self.solved.insert(*id, Grade { a: eased[first as usize], b: eased[last as usize], ..edge.initial });
        }
        self.heights = names.into_iter().map(|(at, i)| (at, eased[i as usize])).collect();
        // Every block a solved road can reach.
        let mut blocks = HashSet::new();
        for id in &ids {
            let (i, j) = self.roads[*id].cell();
            for x in [i as f64 * 250. - 96., i as f64 * 250. + 346.] {
                for z in [j as f64 * 250. - 96., j as f64 * 250. + 346.] {
                    blocks.insert(((x / BLOCK).floor() as i32, (z / BLOCK).floor() as i32));
                }
            }
        }
        self.cuts = blocks.into_iter().map(|b| (b, OnceLock::new())).collect();
    }
    /// The levels of a road before the network is solved.
    pub fn original(&self, road: &Road) -> Grade {
        self.edge(road).initial
    }
    /// The levels of a road near the line.
    pub fn known(&self, id: RoadId) -> Option<Grade> {
        self.solved.get(&self.roads.correct(id)).copied()
    }
    pub fn known_height(&self, x: f64, z: f64) -> Option<f64> {
        self.heights.get(&(Num(x), Num(z))).copied()
    }
    /// The levels of any road. Beyond the solved cells it meets the solved
    /// network where they share a node.
    pub fn profile(&self, id: RoadId) -> Grade {
        self.known(id).unwrap_or_else(|| {
            let r = &self.roads[id];
            let g = self.original(r);
            Grade { a: self.known_height(r.x, r.z).unwrap_or(g.a), b: self.known_height(r.u, r.v).unwrap_or(g.b), ..g }
        })
    }
    /// A tilted road over the 32 m terrain triangles may intersect the
    /// high side even with both endpoints above the sampled DEM. Cut only
    /// the triangles touched by the lanes and never lift terrain to a deck.
    fn block(&self, u: i32, v: i32) -> Cuts {
        let mut cuts: Cuts = Box::new([f64::INFINITY; NODES * NODES]);
        let (left, top) = (u * NODES as i32, v * NODES as i32);
        // Include roads in the adjoining cell.
        let cells = |n: i32| {
            let edge = n as f64 * BLOCK;
            ((edge - 96.) / 250.).floor() as i32..=((edge + 1120.) / 250.).floor() as i32
        };
        for id in cells(u).flat_map(|i| cells(v).map(move |j| (i, j))).flat_map(|cell| self.roads.corrected(cell)) {
            let Some(grade) = self.solved.get(&id) else { continue };
            if grade.blocked() {
                continue;
            }
            let &Road { x, z, u, v, width: w, .. } = &self.roads[id];
            let (dx, dz) = (u - x, v - z);
            let len = js::hypot(&[dx, dz]);
            if len < 1. {
                continue;
            }
            let (slope, count) = ((grade.b - grade.a) / (len * len), 2 * (len / 16.).ceil() as usize);
            for n in 0..=count {
                for side in [-1., 0., 1.] {
                    let (t, r) = (n as f64 / count as f64, side * w * 0.5 / len);
                    let (px, pz) = (x + t * dx - r * dz, z + t * dz + r * dx);
                    let (i, j) = ((px / 32.).floor() as i32, (pz / 32.).floor() as i32);
                    for k in i..=i + 1 {
                        for l in j..=j + 1 {
                            let (a, b) = ((k - left) as usize, (l - top) as usize);
                            if a < NODES && b < NODES {
                                let cap = grade.a + ((k as f64 * 32. - x) * dx + (l as f64 * 32. - z) * dz) * slope - 0.12;
                                let cut = &mut cuts[a * NODES + b];
                                if cap < *cut {
                                    *cut = cap;
                                }
                            }
                        }
                    }
                }
            }
        }
        cuts
    }
    /// The terrain level at a 32 m vertex, lowered under the roads.
    pub fn cut(&self, x: f64, z: f64, base: f64) -> f64 {
        let mut base = base;
        // Restore the field flattened by the coarse portal cut. Follow the
        // lane's maximum grade to either side, keeping the mouth exposed.
        // The same road ceiling as elsewhere trims the 32 m triangles.
        if js::abs(x - 31119.) < 180. && js::abs(z + 10100.) < 180. && self.course.line.code.starts_with("Kf") {
            let field = 95.5 - 0.13 * js::max(0., js::hypot(&[x - 31119., z + 10100.]) - 30.);
            let (dx, dz) = (x - 31167., z + 10131.);
            let (across, inside) = (js::abs(0.588 * dx + 0.809 * dz), 0.588 * dz - 0.809 * dx);
            let mouth = 76. + 0.84 * js::max(0., js::max(across, inside) - 12.);
            base = js::max(base, js::min(field, mouth));
        }
        let (i, j) = ((x / 32.) as i32, (z / 32.) as i32);
        let vertex = i as f64 * 32. == x && j as f64 * 32. == z;
        let (u, v) = (i.div_euclid(NODES as i32), j.div_euclid(NODES as i32));
        let carved = match self.cuts.get(&(u, v)) {
            Some(block) if vertex => {
                let (a, b) = (i.rem_euclid(NODES as i32) as usize, j.rem_euclid(NODES as i32) as usize);
                js::min(base, block.get_or_init(|| self.block(u, v))[a * NODES + b])
            }
            _ => base,
        };
        // Do not extend the adjacent hillside's street grade below the
        // six level Oksu apron vertices. It cuts a false trench up to 4 m
        // deep through the steps and through Hallimmal-gil itself.
        if (3456. ..=3520.).contains(&x) && (2688. ..=2752.).contains(&z) {
            let line = &*self.course.line.code;
            if x <= 3488. && (line == "K3" || line == "Kc") {
                return js::min(base, 13.14);
            }
            // The Line 3 cut reaches the east end of the street in two cells.
            if x == 3520. && z >= 2720. && line == "K3" {
                return js::max(carved, 12.45);
            }
        }
        carved
    }
}

/// The neighbours of every point in one array.
struct Links {
    first: Vec<u32>,
    links: Vec<(u32, f64)>,
}
impl Links {
    fn new(points: usize, ends: &[[u32; 2]], edges: &[Edge]) -> Self {
        let mut first = vec![0u32; points + 1];
        for i in ends.iter().flatten() {
            first[*i as usize + 1] += 1;
        }
        for i in 0..points {
            first[i + 1] += first[i];
        }
        let mut next = first.clone();
        let mut links = vec![(0, 0.); ends.len() * 2];
        for ([a, b], edge) in ends.iter().zip(edges) {
            for (from, to) in [(a, b), (b, a)] {
                links[next[*from as usize] as usize] = (*to, edge.drop);
                next[*from as usize] += 1;
            }
        }
        Self { first, links }
    }
    fn of(&self, i: usize) -> &[(u32, f64)] {
        &self.links[self.first[i] as usize..self.first[i + 1] as usize]
    }
    /// Visit every point, and again those that `relax(to, from, drop)` moved.
    fn spread(&self, mut relax: impl FnMut(usize, usize, f64) -> bool) {
        let n = self.first.len() - 1;
        let mut queue: VecDeque<u32> = (0..n as u32).collect();
        let mut queued = vec![true; n];
        while let Some(from) = queue.pop_front() {
            queued[from as usize] = false;
            for &(to, drop) in self.of(from as usize) {
                if relax(to as usize, from as usize, drop) && !std::mem::replace(&mut queued[to as usize], true) {
                    queue.push_back(to);
                }
            }
        }
    }
}
