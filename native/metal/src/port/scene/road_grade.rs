//! `src/scene/road-grade.ts`.
use super::cheongdam::cheongdam_road;
use super::clearance::Clearance;
use super::gyeongwon_road::gyeongwon_overpass;
use super::han_crossings::{dongho_approach, hallim_level, han_deck_floor};
use super::magok::banghwa_deck;
use super::oksu_bank::oksu_road_level;
use super::road_junction::Nodes;
use super::road_survey::survey_roads;
use super::seoul_bridges::metro_deck_level;
use super::seoul_land::Land;
use super::ttukseom::ttukseom_road_level;
use crate::course::Course;
use crate::js::{self, Map, Num, Set};
use std::cell::{self, OnceCell, RefCell};
use std::collections::{HashMap, HashSet, VecDeque};
use crate::memo::Memo;
use std::rc::{Rc, Weak};

/// One road segment. The web row is a plain array whose columns 22 and 23
/// are the Korean and English road names; here they are separate, and
/// those two numbers are NaN. Copies are handles to the same row, because
/// the web also looks rows up by identity (`is`, `key`).
#[derive(Clone, Debug)]
pub struct Row(Rc<RowData>);
#[derive(Debug, Default)]
pub struct RowData {
    pub n: Vec<f64>,
    pub name: String,
    pub english: String,
    /// Membership of `campusLinks` and of its stairs.
    pub campus_link: cell::Cell<bool>,
    pub campus_steps: cell::Cell<bool>,
    /// Start and end of `joins` in campus.ts.
    pub campus_join: cell::Cell<Option<(Option<f64>, Option<f64>)>>,
}
impl std::ops::Deref for Row {
    type Target = RowData;
    fn deref(&self) -> &RowData {
        &self.0
    }
}
/// So a row can be passed where only its numbers are read.
impl std::ops::Deref for RowData {
    type Target = [f64];
    fn deref(&self) -> &[f64] {
        &self.n
    }
}
impl From<RowData> for Row {
    fn from(data: RowData) -> Self {
        Self(Rc::new(data))
    }
}
impl From<Vec<f64>> for Row {
    fn from(n: Vec<f64>) -> Self {
        RowData { n, ..RowData::default() }.into()
    }
}
impl Row {
    pub fn is(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
    /// Identity, for maps keyed by the row. Keep the row alive with it.
    pub fn key(&self) -> usize {
        Rc::as_ptr(&self.0) as usize
    }
    /// `row.slice()`: another row, outside every identity set.
    pub fn slice(&self) -> RowData {
        RowData { n: self.n.clone(), name: self.name.clone(), english: self.english.clone(), ..RowData::default() }
    }
}
impl RowData {
    /// A column, or NaN for `undefined`, which compares and tests alike.
    pub fn at(&self, i: usize) -> f64 {
        self.n.get(i).copied().unwrap_or(f64::NAN)
    }
    /// `row[i] ?? missing`.
    pub fn or(&self, i: usize, missing: f64) -> f64 {
        let v = self.at(i);
        if v.is_nan() { missing } else { v }
    }
    /// The first columns, as in `const [x,z,u,v,...]=row`.
    pub fn head<const N: usize>(&self) -> [f64; N] {
        std::array::from_fn(|i| self.at(i))
    }
}

/// The `number[][]` of one 250 m cell, with what the web keeps about it in
/// weak maps.
#[derive(Clone, Debug)]
pub struct Rows(Rc<RowList>);
#[derive(Debug, Default)]
pub struct RowList {
    pub list: Vec<Row>,
    corrected: OnceCell<Option<Rows>>,
    pub(super) nodes: OnceCell<Nodes>,
}
impl std::ops::Deref for Rows {
    type Target = RowList;
    fn deref(&self) -> &RowList {
        &self.0
    }
}
impl std::ops::Deref for RowList {
    type Target = [Row];
    fn deref(&self) -> &[Row] {
        &self.list
    }
}
impl From<Vec<Row>> for Rows {
    fn from(list: Vec<Row>) -> Self {
        Self(Rc::new(RowList { list, ..RowList::default() }))
    }
}
impl Rows {
    pub fn is(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
pub fn corrected(rows: &Rows) -> &Rows {
    rows.corrected.get_or_init(|| survey_roads(rows).map(Rows::from)).as_ref().unwrap_or(rows)
}

/// `"i,j"`.
pub type Cell = (i32, i32);
/// `Record<string, number[][]>`: rows by cell, in the order of the file.
/// Changes make a new one: `let mut cells = roads.cells().clone()`, then
/// `Roads::new(cells)`, for the web's `{...roads}` and `Object.create`.
#[derive(Clone, Default)]
pub struct Roads(Rc<RoadMap>);
#[derive(Default)]
struct RoadMap {
    cells: Map<Cell, Rows>,
    memo: Memo,
}
impl Roads {
    pub fn new(cells: Map<Cell, Rows>) -> Self {
        Self(Rc::new(RoadMap { cells, memo: Memo::default() }))
    }
    pub fn is(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
    pub fn get(&self, i: i32, j: i32) -> Option<&Rows> {
        self.0.cells.get(&(i, j))
    }
    pub fn cells(&self) -> &Map<Cell, Rows> {
        &self.0.cells
    }
    pub fn memo(&self) -> &Memo {
        &self.0.memo
    }
}

/// The entry of a land in the web's `levels` weak map.
struct Level(Rc<RoadGrade>);

/// The DEM is coarser than a carriageway. Account for the high side of a
/// hillside and river-bank cuts. Use an isotropic sample at shared nodes so
/// even across a change of heading the next segment starts at the same Y.
fn road_level(land: &dyn Land, x: f64, z: f64, width: f64, c: &Course) -> f64 {
    // The default `road_base` is `ground`, for the web's `roadBase?.()`.
    let ground = |x: f64, z: f64| land.road_base(x, z);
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

struct Point {
    local: bool,
    base: f64,
    cap: f64,
    fixed: Option<f64>,
    floor: f64,
    y: f64,
    eased: f64,
    queued: bool,
    links: Vec<Link>,
}
#[derive(Clone, Copy)]
struct Link {
    to: usize,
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
struct Edge {
    first: usize,
    last: usize,
    initial: Grade,
    profile: Option<Grade>,
}

pub fn road_grade(c: &Rc<Course>, land: &Rc<dyn Land>, clearance: &Rc<Clearance>, roads: &Roads) -> Rc<RoadGrade> {
    if let Some(grade) = land.memo().peek::<Level>().map(|level| level.0.clone())
        && grade.roads.is(roads)
        && Rc::ptr_eq(&grade.c, c)
        && Rc::ptr_eq(&grade.clearance, clearance)
    {
        return grade;
    }
    let grade = Rc::new(RoadGrade::new(c.clone(), land, clearance.clone(), roads.clone()));
    land.memo().set(Level(grade.clone()));
    grade
}

pub struct RoadGrade {
    pub c: Rc<Course>,
    // The land owns its grade, so the way back is weak.
    land: Weak<dyn Land>,
    pub clearance: Rc<Clearance>,
    pub roads: Roads,
    ready: cell::Cell<bool>,
    cuts: RefCell<HashMap<Num, f64>>,
    names: RefCell<HashMap<(Num, Num), usize>>,
    /// In the order the web's `points` map iterates.
    points: RefCell<Vec<Point>>,
    edges: RefCell<Vec<Edge>>,
    /// The row is kept so its address cannot be used again.
    known: RefCell<HashMap<usize, (Row, usize)>>,
    cut_cells: RefCell<HashSet<Cell>>,
    shaped: RefCell<HashSet<Num>>,
}
impl RoadGrade {
    pub fn new(c: Rc<Course>, land: &Rc<dyn Land>, clearance: Rc<Clearance>, roads: Roads) -> Self {
        Self {
            c,
            land: Rc::downgrade(land),
            clearance,
            roads,
            ready: cell::Cell::default(),
            cuts: RefCell::default(),
            names: RefCell::default(),
            points: RefCell::default(),
            edges: RefCell::default(),
            known: RefCell::default(),
            cut_cells: RefCell::default(),
            shaped: RefCell::default(),
        }
    }
    fn node(&self, x: f64, z: f64) -> usize {
        *self.names.borrow_mut().entry((Num(x), Num(z))).or_insert_with(|| {
            let mut points = self.points.borrow_mut();
            points.push(Point {
                local: true,
                base: f64::NEG_INFINITY,
                cap: f64::INFINITY,
                fixed: None,
                floor: f64::NEG_INFINITY,
                y: f64::NEG_INFINITY,
                eased: 0.,
                queued: false,
                links: vec![],
            });
            points.len() - 1
        })
    }
    fn edge(&self, r: &Row) -> usize {
        if let Some((_, seen)) = self.known.borrow().get(&r.key()) {
            return *seen;
        }
        let [x, z, u, v, w, bridge, _, _, freeway] = r.head();
        let (bridge, freeway) = (js::truthy(bridge), js::truthy(freeway));
        let (c, land) = (&*self.c, self.land.upgrade().expect("the land outlives its roads"));
        let (first, last) = (self.node(x, z), self.node(u, v));
        let length = js::hypot(&[u - x, v - z]);
        let mut roof = self.clearance.floor((x + u) / 2., (z + v) / 2., w, length, -js::atan2(u - x, v - z));
        let banghwa = if c.line.code == "Ke" { banghwa_deck(r) } else { None };
        let (mut upper, mut deck) = (false, 0);
        let mut initial_level = |point: usize, i: usize, x: f64, z: f64| {
            let lift = r.or(14 + i, 0.);
            let level = road_level(&*land, x, z, w, c);
            let han = han_overpass(c, x, z, lift);
            let bx = cheongdam_road(c, r, x, z, level + 0.1 * lift);
            if han.is_some() {
                deck += 1;
            }
            if bx.is_some() && i == 0 {
                upper = true;
            }
            let local = bx.unwrap_or_else(|| match han {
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
                None if (3950. ..=4780.).contains(&z) => bx,
                None => None,
            });
            let p = &mut self.points.borrow_mut()[point];
            if let Some(fixed) = fixed {
                p.cap = js::min(p.cap, fixed);
                p.fixed = Some(fixed);
            }
            if (bridge || han.is_some()) && lift == 38. {
                p.floor = js::max(p.floor, y);
            }
            p.base = js::max(p.base, fixed.unwrap_or(y));
            y
        };
        let a = initial_level(first, 0, x, z);
        let b = initial_level(last, 1, u, v);
        let gw = gyeongwon_overpass(c, r);
        let overpass = bridge && (deck == 2 || gw);
        let mut points = self.points.borrow_mut();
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
                let top = roof + if maseok { 4. } else { 5.65 };
                for i in [first, last] {
                    points[i].fixed = Some(js::max(points[i].fixed.unwrap_or(f64::NEG_INFINITY), top));
                }
                for i in [first, last] {
                    points[i].cap = points[i].fixed.unwrap();
                }
            } else if !gw && roof >= js::max(a, b) + if bridge && !overpass && !upper { 5.5 } else { 9.1 } {
                // A road under a viaduct must not be promoted onto the tracks.
                for i in [first, last] {
                    points[i].cap = js::min(points[i].cap, roof - 9.1);
                }
            } else if bridge || js::min(a, b) >= roof {
                let floor = roof + if overpass || upper { 1.88 } else { 0.86 };
                for i in [first, last] {
                    points[i].floor = js::max(points[i].floor, floor);
                }
            }
        }
        if w >= 6. || bridge || roof != f64::NEG_INFINITY {
            points[first].local = false;
            points[last].local = false;
        }
        // Ease the climb where the narrow field lane levels off at the T.
        let crest = w == 5.
            && (31100. ..=31135.).contains(&x)
            && (-10140. ..=-10025.).contains(&z)
            && c.line.code.starts_with("Kf");
        let rate = if freeway {
            0.055
        } else if bridge || w >= 12. || crest {
            0.07
        } else if w >= 6. {
            0.085
        } else {
            0.115
        };
        let drop = length * rate;
        points[first].links.push(Link { to: last, drop });
        points[last].links.push(Link { to: first, drop });
        drop_ref(points);
        let mut edges = self.edges.borrow_mut();
        edges.push(Edge { first, last, initial: Grade { a, b, upper, overpass, roof }, profile: None });
        self.known.borrow_mut().insert(r.key(), (r.clone(), edges.len() - 1));
        edges.len() - 1
    }
    fn solve(&self) {
        if self.ready.replace(true) {
            return;
        }
        let c = &*self.c;
        let (mut cells, mut bridges) = (Set::new(), Set::new());
        if js::truthy(c.length) {
            // Only 5x5 cells are rendered at street level. Include a one-cell
            // margin for camera offsets and ramps beyond the visible boundary.
            let mut last = None;
            let mut d = 0.;
            while d <= c.length {
                let at = d;
                d += 50.;
                if c.tunnel(at) {
                    continue;
                }
                let p = c.frame(at);
                let (u, v) = (js::floor(p.x / 250.) as i32, js::floor(p.z / 250.) as i32);
                if last == Some((u, v)) {
                    continue;
                }
                last = Some((u, v));
                for i in u - 3..=u + 3 {
                    for j in v - 3..=v + 3 {
                        cells.add((i, j));
                    }
                }
                for i in u - 9..=u + 9 {
                    for j in v - 9..=v + 9 {
                        bridges.add((i, j));
                    }
                }
            }
        } else {
            for key in self.roads.cells().keys() {
                cells.add(*key);
            }
        }
        for key in bridges.keys() {
            if cells.has(key) {
                continue;
            }
            let Some(source) = self.roads.get(key.0, key.1) else { continue };
            for row in source.iter() {
                if js::truthy(row.at(5)) && row.at(4) >= 7. {
                    self.edge(row);
                }
            }
        }
        for key in cells.keys() {
            let Some(source) = self.roads.get(key.0, key.1) else { continue };
            let rows = corrected(source);
            for n in 0..rows.len() {
                if rows[n].campus_link.get() {
                    continue;
                }
                let edge = self.edge(&rows[n]);
                if !rows[n].is(&source[n]) {
                    self.known.borrow_mut().insert(source[n].key(), (source[n].clone(), edge));
                }
            }
        }
        // Solve the two grade envelopes across the connected roads. Carry
        // ceilings down from underpasses first, then extend each climb from
        // the high end so it can never displace that ceiling further away.
        let points = &mut *self.points.borrow_mut();
        let mut queue: VecDeque<usize> = (0..points.len()).collect();
        for p in points.iter_mut() {
            p.queued = true;
            // Local streets contour the hillside. A full arterial fill here
            // creates a false viaduct across every low point in a village.
            p.cap = js::min(p.cap, js::max(js::max(3., p.base), p.floor) + if p.local { 0.5 } else { 11. });
        }
        while let Some(n) = queue.pop_front() {
            points[n].queued = false;
            for k in 0..points[n].links.len() {
                let Link { to, drop } = points[n].links[k];
                let cap = points[n].cap;
                if points[to].cap > cap + drop {
                    points[to].cap = cap + drop;
                    if !points[to].queued {
                        queue.push_back(to);
                        points[to].queued = true;
                    }
                }
            }
        }
        for (i, p) in points.iter_mut().enumerate() {
            p.queued = true;
            p.y = p.fixed.unwrap_or_else(|| js::min(p.cap, js::max(p.base, p.floor)));
            queue.push_back(i);
        }
        while let Some(n) = queue.pop_front() {
            points[n].queued = false;
            for k in 0..points[n].links.len() {
                let Link { to, drop } = points[n].links[k];
                let y = points[n].y;
                if points[to].fixed.is_none() && points[to].y < y - drop {
                    points[to].y = y - drop;
                    if !points[to].queued {
                        queue.push_back(to);
                        points[to].queued = true;
                    }
                }
            }
        }
        // Ease slope changes at shared nodes. Move at most halfway to a
        // feasible neighbour average so that moving both ends together
        // cannot exceed the grade limit. Keep surveyed deck anchors fixed.
        for i in 0..points.len() {
            let p = &points[i];
            let mut eased = p.y;
            if p.fixed.is_none() && p.links.len() >= 2 {
                let (mut lo, mut hi, mut sum, mut weight) = (p.floor, p.cap, 0., 0.);
                for &Link { to, drop } in &p.links {
                    lo = js::max(lo, points[to].y - drop);
                    hi = js::min(hi, points[to].y + drop);
                    let w = 1. / js::max(0.05, drop);
                    sum += w * points[to].y;
                    weight += w;
                }
                if lo < hi {
                    eased = 0.5 * (p.y + js::min(hi, js::max(lo, sum / weight)));
                }
            }
            points[i].eased = eased;
        }
        for p in points.iter_mut() {
            p.y = p.eased;
        }
    }
    pub fn original(&self, row: &Row) -> Grade {
        let edge = self.edge(row);
        self.edges.borrow()[edge].initial
    }
    /// A tilted road over the 32 m terrain triangles may intersect the
    /// high side even with both endpoints above the sampled DEM. Cut only
    /// the triangles touched by the lanes and never lift terrain to a deck.
    fn cut_tile(&self, i: i32, j: i32) {
        if !self.cut_cells.borrow_mut().insert((i, j)) {
            return;
        }
        let Some(rows) = self.roads.get(i, j) else { return };
        for row in corrected(rows).iter() {
            if !self.known.borrow().contains_key(&row.key()) {
                continue;
            }
            let [x, z, u, v, w] = row.head();
            let Grade { a, b, roof, .. } = self.profile(row);
            if roof > js::min(a, b) - 0.7 && roof < js::max(a, b) + 9.1 - 1e-6 {
                continue;
            }
            let (dx, dz) = (u - x, v - z);
            let len = js::hypot(&[dx, dz]);
            if len < 1. {
                continue;
            }
            let (slope, count) = ((b - a) / (len * len), 2. * js::ceil(len / 16.));
            let mut cuts = self.cuts.borrow_mut();
            for n in 0..=count as usize {
                for side in [-1., 0., 1.] {
                    let (t, r) = (n as f64 / count, side * w * 0.5 / len);
                    let (px, pz) = (x + t * dx - r * dz, z + t * dz + r * dx);
                    let (i, j) = (js::floor(px / 32.), js::floor(pz / 32.));
                    for k in [i, i + 1.] {
                        for l in [j, j + 1.] {
                            let cap = a + ((k * 32. - x) * dx + (l * 32. - z) * dz) * slope - 0.12;
                            let cut = cuts.entry(Num(k * 65536. + l)).or_insert(f64::INFINITY);
                            if cap < *cut {
                                *cut = cap;
                            }
                        }
                    }
                }
            }
        }
    }
    pub fn cut(&self, x: f64, z: f64, base: f64) -> f64 {
        let mut base = base;
        let (u, v) = (js::floor(x / 1024.), js::floor(z / 1024.));
        let id = Num(u * 65536. + v);
        if !self.shaped.borrow().contains(&id) {
            self.solve();
            self.shaped.borrow_mut().insert(id);
            // Include roads in the adjoining cell before any shared 32 m
            // vertex is cached. Each road tile is carved once per course.
            for i in js::floor((u * 1024. - 96.) / 250.) as i32..=js::floor((u * 1024. + 1120.) / 250.) as i32 {
                for j in js::floor((v * 1024. - 96.) / 250.) as i32..=js::floor((v * 1024. + 1120.) / 250.) as i32 {
                    self.cut_tile(i, j);
                }
            }
        }
        // Restore the field flattened by the coarse portal cut. Follow the
        // lane's maximum grade to either side, keeping the mouth exposed.
        // The same road ceiling as elsewhere trims the 32 m triangles.
        if js::abs(x - 31119.) < 180. && js::abs(z + 10100.) < 180. && self.c.line.code.starts_with("Kf") {
            let field = 95.5 - 0.13 * js::max(0., js::hypot(&[x - 31119., z + 10100.]) - 30.);
            let (dx, dz) = (x - 31167., z + 10131.);
            let (across, inside) = (js::abs(0.588 * dx + 0.809 * dz), 0.588 * dz - 0.809 * dx);
            let mouth = 76. + 0.84 * js::max(0., js::max(across, inside) - 12.);
            base = js::max(base, js::min(field, mouth));
        }
        let carved = js::min(base, self.cuts.borrow().get(&Num(x / 32. * 65536. + z / 32.)).copied().unwrap_or(base));
        // Do not extend the adjacent hillside's street grade below the
        // six level Oksu apron vertices. It cuts a false trench up to 4 m
        // deep through the steps and through Hallimmal-gil itself.
        if (3456. ..=3520.).contains(&x) && (2688. ..=2752.).contains(&z) {
            let line = &*self.c.line.code;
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
    /// A distant row may be outside the solved tiles. Looking it up must
    /// never add a new edge to the already graded network.
    pub fn known_height(&self, x: f64, z: f64) -> Option<f64> {
        self.solve();
        let i = *self.names.borrow().get(&(Num(x), Num(z)))?;
        Some(self.points.borrow()[i].y).filter(|h| *h != f64::NEG_INFINITY)
    }
    pub fn known(&self, row: &Row) -> Option<Grade> {
        self.solve();
        let seen = self.known.borrow().contains_key(&row.key());
        seen.then(|| self.profile(row))
    }
    pub fn profile(&self, row: &Row) -> Grade {
        self.solve();
        let edge = self.edge(row);
        let e = &mut self.edges.borrow_mut()[edge];
        let points = self.points.borrow();
        *e.profile.get_or_insert_with(|| {
            let level = |i: usize, initial: f64| if points[i].y == f64::NEG_INFINITY { initial } else { points[i].y };
            Grade { a: level(e.first, e.initial.a), b: level(e.last, e.initial.b), ..e.initial }
        })
    }
}
fn drop_ref<T>(_: T) {}
