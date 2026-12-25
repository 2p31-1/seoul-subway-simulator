//! `src/scene/road-grade.ts`. The network itself is in road_network.rs.
use super::arex_road::gyeyang_overpass;
use super::cheongdam::cheongdam_road;
use super::gyeongwon_road::gyeongwon_overpass;
use super::han_crossings::{dongho_approach, hallim_level, han_deck_floor};
use super::magok::banghwa_deck;
use super::oksu_bank::oksu_road_level;
use super::rail_ground::project;
pub use super::road_network::*;
use super::road_layers::{STOREY, beneath, storeys, unjoined};
use super::road_over::{FLUSH, OVER, ROOF_END, ROOF_ROOM, SideTracks, under};
use super::road_rail::{at_crossing, level_node};
use super::seoul_bridges::metro_deck_level;
use super::stations::hall_stands::plain_halls;
use super::subway_entrances::to_entrance;
use super::teal_overpass::{TEAL_DEPTH, teal_span};
use super::ttukseom::ttukseom_road_level;
use crate::course::Course;
use crate::js;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, OnceLock};

/// The DEM is coarser than a carriageway. Account for the high side of a
/// hillside and river-bank cuts. Use an isotropic sample at shared nodes so
/// even across a change of heading the next segment starts at the same Y.
fn road_level(ground: &Ground, x: f64, z: f64, width: f64, c: &Course) -> f64 {
    let y = ground(x, z);
    // 출구는 땅 위에 서므로 그 둘레의 도로도 땅에 붙인다. 멀어지며 서서히 되돌린다.
    let ease = if plain_halls() { 0. } else { js::max(0., js::min(1., (140. - to_entrance(x, z)) / 80.)) };
    let toward = |far: f64, near: f64| far + (near - far) * ease;
    if width < 6. {
        return y + toward(0.16, 0.07);
    }
    let r = width * 0.56 + 2.2;
    let high = [ground(x - r, z), ground(x + r, z), ground(x, z - r), ground(x, z + r)].into_iter().fold(y, js::max);
    let level = js::min(y + toward(3.4, 1.), high) + toward(0.29, 0.13);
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
    /// A bridge over tracks that keep to the ground. The deck stays above
    /// them whatever ceiling its neighbours have.
    over: bool,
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
            over: false,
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
/// `Clearance::floor`: the top of the train clearance under a footprint
/// (x, z, width, length, rotation), -∞ when no track is near.
pub type Clear = dyn Fn(f64, f64, f64, f64, f64) -> f64 + Send + Sync;

/// A place where roads meet. -0 and 0 are the same.
type Node = (u64, u64);
fn node(x: f64, z: f64) -> Node {
    ((x + 0.).to_bits(), (z + 0.).to_bits())
}

/// 선로에서 옆으로 떨어진 거리. 오른쪽이 양수다. 60 m 안에 선로가 없으면 없다.
fn offset(c: &Course, x: f64, z: f64) -> Option<f64> {
    let (mut best, mut out) = (60., None);
    for pair in c.track.path.windows(2) {
        let ([a, b, _], [u, v, _]) = (pair[0], pair[1]);
        let (dx, dz) = (u - a, v - b);
        let square = js::or(dx * dx + dz * dz, 1.);
        let t = js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / square));
        let (p, q) = (x - a - dx * t, z - b - dz * t);
        let far = js::hypot(&[p, q]);
        if far < best {
            (best, out) = (far, Some(far * js::or(js::sign(dx * q - dz * p), 1.)));
        }
    }
    out
}

/// 길의 두 끝이나 가운데가 굴 위에 있는지.
fn over_bore(c: &Course, r: &Road) -> bool {
    [0., 0.5, 1.].iter().any(|t| project(c, r.x + (r.u - r.x) * t, r.z + (r.v - r.z) * t).is_some_and(|d| c.tunnel(d)))
}

const BLOCK: f64 = 1024.;
const NODES: usize = 32;
/// Ceilings for the 32 m terrain vertices of one 1024 m block.
type Cuts = Box<[f64; NODES * NODES]>;
/// Road levels of one line, solved when it is made. Reading is free of
/// locks, so tiles can be built on several threads.
pub struct RoadGrade {
    pub course: Arc<Course>,
    pub clearance: Arc<Clear>,
    /// The side tracks of the map.
    pub tracks: SideTracks,
    pub roads: Arc<RoadNetwork>,
    /// Before the roads are cut into it.
    pub ground: Arc<Ground>,
    heights: HashMap<Node, f64>,
    solved: HashMap<RoadId, Grade>,
    cuts: HashMap<Cell, OnceLock<Cuts>>,
}
impl RoadGrade {
    pub fn new(course: Arc<Course>, ground: Arc<Ground>, clearance: Arc<Clear>, roads: Arc<RoadNetwork>) -> Self {
        Self::over(course, ground, clearance, SideTracks::default(), roads)
    }
    /// The same with the side tracks of the map, which the bridges span too.
    pub fn over(course: Arc<Course>, ground: Arc<Ground>, clearance: Arc<Clear>, tracks: SideTracks, roads: Arc<RoadNetwork>) -> Self {
        let mut grade = Self { course, clearance, tracks, roads, ground, heights: HashMap::new(), solved: HashMap::new(), cuts: HashMap::new() };
        grade.solve();
        grade
    }
    /// Whether the middle of the road runs across the line, not along it.
    fn crosses(&self, r: &Road) -> bool {
        let length = r.length();
        let (dx, dz) = ((r.u - r.x) / length, (r.v - r.z) / length);
        let near = |t: f64| (self.clearance)(r.x + dx * t, r.z + dz * t, 0.5, 0.5, 0.) != f64::NEG_INFINITY;
        // Look on past the ends: the map cuts streets into short pieces.
        let n = js::ceil(length / 2.);
        let inside = js::upto(0., n, 1.).any(|i| near(length * i / n));
        if !inside {
            return false;
        }
        if js::upto(-20., length + 20., 2.).filter(|t| near(*t)).count() <= 14 {
            return true;
        }
        // 비스듬히 건너는 길은 열차 자리 안에 오래 머문다. 앞뒤로 늘인 두 끝이 선로의
        // 서로 다른 쪽에 있으면 건너는 길이다(관악역 남쪽의 만안로).
        let side = |t: f64| offset(&self.course, r.x + dx * t, r.z + dz * t);
        let half = js::max(0., 80. - length / 2.);
        matches!((side(-half), side(length + half)), (Some(a), Some(b)) if a * b < 0. && js::min(js::abs(a), js::abs(b)) > 6.)
    }
    /// The levels of one road alone.
    fn edge(&self, r: &Road) -> Edge {
        let &Road { x, z, u, v, width: w, bridge, freeway, .. } = r;
        let c = &*self.course;
        let length = r.length();
        let mut roof = (self.clearance)((x + u) / 2., (z + v) / 2., w, length, -js::atan2(u - x, v - z));
        // Streets that really cross the line at grade.
        let level = if bridge { [None; 2] } else { [level_node(c, x, z), level_node(c, u, v)] };
        if level.iter().any(Option::is_some) {
            roof = f64::NEG_INFINITY;
        }
        let banghwa = if c.line.code == "Ke" {
            banghwa_deck(&[r.x, r.z, r.u, r.v, r.width, r.bridge as u32 as f64, r.forward, r.back, r.freeway as u32 as f64])
        } else {
            None
        };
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
        for (p, level) in ends.iter_mut().zip(level) {
            if let Some(y) = level {
                (p.fixed, p.cap, p.base, p.floor) = (Some(y), y, y, f64::NEG_INFINITY);
            }
        }
        let gyeyang = gyeyang_overpass(c, r);
        let gw = gyeyang || gyeongwon_overpass(c, r);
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
            // Line 1 and the Gyeongui and Jungang mains keep to the ground. A
            // road bridge there spans the tracks unless they stand on a tall
            // viaduct. The overpass beside Sinimun station is one of them.
            let level = gyeongchun || c.line.code.starts_with("Kc") || c.line.code.starts_with("K1");
            let headroom = match bridge && !overpass && !upper {
                true if level => 10.5,
                true => 5.5,
                false => 9.1,
            };
            let maseok = gyeongchun && x == 31118. && z == -10086. && u == 31119. && v == -10112.;
            if maseok || gyeongchun && (11310. ..=11460.).contains(&x) && (-6188. ..=-6020.).contains(&z) {
                for p in &mut ends {
                    p.portal = Some(roof + if maseok { 4. } else { 5.65 });
                }
            } else if !gw && !teal_span(r) && roof >= js::max(a, b) + headroom {
                // A road under a viaduct must not be promoted onto the tracks.
                for p in &mut ends {
                    p.cap = js::min(p.cap, roof - under(c));
                }
            } else if bridge || js::min(a, b) >= roof || js::min(a, b) >= roof - 4. && self.crosses(r) {
                let floor = roof
                    + if gyeyang {
                        4.2
                    } else if overpass || upper {
                        1.88
                    } else if teal_span(r) {
                        TEAL_DEPTH
                    } else {
                        0.86
                    };
                for p in &mut ends {
                    p.floor = js::max(p.floor, floor);
                    p.over = level && bridge;
                }
            } else if !at_crossing(c, r) && over_bore(c, r) {
                // 굴 어귀 바로 뒤에서는 열린 선로 때문에 땅이 레일 높이까지 깎여 있다.
                // 길은 굴 밑이 아니라 위를 지난다(구파발 북쪽의 진관3로). 어귀 옆의 낮은 길이
                // 끌어내리지 못하게 한다.
                for p in &mut ends {
                    (p.floor, p.over) = (js::max(p.floor, roof + 0.86), true);
                }
            } else if !at_crossing(c, r) && self.crosses(r) {
                // A street that meets the line below its rails goes under it.
                for p in &mut ends {
                    p.cap = js::min(p.cap, roof - under(c));
                }
            }
        }
        // Over another road, on the ground or on a bridge of its own.
        if bridge && ends.iter().all(|p| p.fixed.is_none()) {
            let up = storeys(r);
            let below = beneath(&self.roads, r).into_iter().map(|[x, z]| (self.ground)(x, z) + 0.29 + STOREY);
            let least = below.fold(f64::NEG_INFINITY, js::max);
            for (p, y) in ends.iter_mut().zip([a, b]) {
                p.floor = js::max(p.floor, js::max(least, if up > 0. { y + up * STOREY } else { least }));
            }
        }
        // The map leaves out tracks on viaducts and in tunnels, so a bridge
        // always passes over a side track. Surveyed decks keep their level.
        if bridge && ends.iter().all(|p| p.fixed.is_none()) {
            let bed = self.tracks.below((x + u) / 2., (z + v) / 2., w, length, -js::atan2(u - x, v - z));
            // Clear of the line of the player as well: below its viaduct, or
            // above both when little is missing.
            let level = match bed + OVER {
                y if roof == f64::NEG_INFINITY || y <= roof - under(c) || y >= roof + 0.86 => y,
                y if y >= roof - 3. && ends[0].cap == f64::INFINITY => roof + 0.86,
                _ => f64::NEG_INFINITY,
            };
            if bed != f64::NEG_INFINITY && level != f64::NEG_INFINITY {
                for p in &mut ends {
                    p.floor = js::max(p.floor, level);
                    p.over = true;
                }
            }
        }
        let below = self.tracks.cap(r);
        if let Some(cap) = below {
            for p in &mut ends {
                p.cap = js::min(p.cap, cap);
            }
        }
        // A street on the ground meets a side track at a level crossing.
        if below.is_none() && !bridge && roof == f64::NEG_INFINITY && ends.iter().all(|p| p.fixed.is_none()) {
            let bed = self.tracks.crossed(r);
            if bed != f64::NEG_INFINITY {
                for p in &mut ends {
                    (p.fixed, p.cap, p.base) = (Some(bed + FLUSH), bed + FLUSH, bed + FLUSH);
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
                let around = |r: i32, seen: &mut HashSet<Cell>, list: &mut Vec<Cell>| {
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
        let mut edges: Vec<Edge> = ids.par_iter().map(|id| self.edge(&self.roads[*id])).collect();
        let loose = unjoined(&self.roads, &ids);
        for (edge, drop) in edges.iter_mut().zip(level_junctions(&self.roads, &ids, &loose)) {
            edge.drop = js::min(edge.drop, js::max(drop, edge.drop - LOSS));
        }
        self.settle(&ids, &edges, &loose);
        // Ramps show only now where they lie low over a side track.
        let lifts: Vec<Option<f64>> = ids
            .par_iter()
            .zip(&edges)
            .map(|(id, edge)| {
                let g = self.solved[id];
                let free = edge.initial.roof == f64::NEG_INFINITY && edge.ends.iter().all(|p| p.fixed.is_none());
                free.then(|| self.tracks.lift(&self.roads[*id], (g.a + g.b) / 2.)).flatten()
            })
            .collect();
        let tilts: Vec<f64> = ids.iter().zip(&edges).map(|(id, edge)| self.tilt(&self.roads[*id], edge, self.solved[id])).collect();
        if lifts.iter().all(Option::is_none) && tilts.iter().all(|y| *y == 0.) {
            return;
        }
        for ((edge, lift), tilt) in edges.iter_mut().zip(lifts).zip(tilts) {
            if tilt > 0. {
                edge.ends.iter_mut().for_each(|p| p.cap -= tilt);
            }
            if let Some(y) = lift {
                for p in &mut edge.ends {
                    (p.floor, p.over) = (js::max(p.floor, y), true);
                }
            }
        }
        self.settle(&ids, &edges, &loose);
    }
    /// How much lower a sloping road under the line has to lie: the roof of a
    /// bus reaches past its axles, so on a slope one end of it stands higher.
    fn tilt(&self, r: &Road, edge: &Edge, g: Grade) -> f64 {
        let cap = edge.initial.roof - under(&self.course);
        let held = edge.ends.iter().all(|p| p.fixed.is_none() && p.cap == cap);
        let lean = (g.b - g.a).abs() / js::max(r.length(), 1.) * ROOF_END - ROOF_ROOM;
        match held && r.width >= 6. && js::max(g.a, g.b) > cap - lean {
            true => js::max(0., lean),
            false => 0.,
        }
    }
    /// `loose`: ends of roads that meet without sharing a node. They keep to
    /// one level like the rest of the junction.
    fn settle(&mut self, ids: &[RoadId], edges: &[Edge], loose: &[([(usize, usize); 2], f64)]) {
        let mut names: HashMap<Node, u32> = HashMap::with_capacity(ids.len() * 2);
        let mut points: Vec<Point> = vec![];
        let mut ends: Vec<[u32; 2]> = Vec::with_capacity(ids.len());
        for (id, edge) in ids.iter().zip(edges) {
            let r = &self.roads[*id];
            ends.push([0, 1].map(|i| {
                let at = if i == 0 { node(r.x, r.z) } else { node(r.u, r.v) };
                *names.entry(at).or_insert_with(|| {
                    points.push(Point::default());
                    points.len() as u32 - 1
                })
            }));
            let [first, last] = ends[ends.len() - 1].map(|i| i as usize);
            for (i, e) in [first, last].into_iter().zip(&edge.ends) {
                let p = &mut points[i];
                p.local &= e.local;
                p.over |= e.over;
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
        let mut pairs: Vec<([u32; 2], f64)> = ends.iter().zip(edges).map(|(e, edge)| (*e, edge.drop)).collect();
        pairs.extend(loose.iter().map(|(at, gap)| (at.map(|(n, end)| ends[n][end]), gap * 0.015)));
        let links = Links::new(points.len(), &pairs);
        // Solve the two grade envelopes across the connected roads. Carry
        // ceilings down from underpasses first, then extend each climb from
        // the high end so it can never displace that ceiling further away.
        for p in &mut points {
            // Local streets contour the hillside. A full arterial fill here
            // creates a false viaduct across every low point in a village.
            p.cap = js::min(p.cap, js::max(js::max(3., p.base), p.floor) + if p.local { 0.5 } else { 11. });
            if p.over {
                p.cap = js::max(p.cap, p.floor);
            }
        }
        links.spread(|to, from, drop| {
            let limit = points[from].cap + drop;
            let limit = if points[to].over { js::max(limit, points[to].floor) } else { limit };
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
                if lo < hi {
                    0.5 * (p.y + js::min(hi, js::max(lo, sum / weight)))
                } else {
                    p.y
                }
            })
            .collect();
        for ((id, edge), [first, last]) in ids.iter().zip(edges).zip(ends) {
            self.solved.insert(*id, Grade { a: eased[first as usize], b: eased[last as usize], ..edge.initial });
        }
        self.heights = names.into_iter().map(|(at, i)| (at, eased[i as usize])).collect();
        // Every block a solved road can reach.
        let mut blocks = HashSet::new();
        for id in ids {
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
        self.heights.get(&node(x, z)).copied()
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
    /// high side even with both endpoints above the sampled DEM. Lower the
    /// corners of a triangle no further than the road on it asks for, and
    /// never lift terrain to a deck. Carrying the slope of a short ramp on to
    /// corners 30 m away dug trenches of 3 to 4 m beside the streets.
    fn block(&self, u: i32, v: i32) -> Cuts {
        let mut cuts: Cuts = Box::new([f64::INFINITY; NODES * NODES]);
        let (left, top) = (u * NODES as i32, v * NODES as i32);
        // The terrain at the corners of the block and of the triangles around it.
        const WIDE: usize = NODES + 2;
        let mut levels = vec![f64::NAN; WIDE * WIDE];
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
            let r = &self.roads[id];
            let length = r.length();
            if length < 1. {
                continue;
            }
            for (px, pz, corners) in footprint(r, length) {
                let t = ((px - r.x) * (r.u - r.x) + (pz - r.z) * (r.v - r.z)) / (length * length);
                let y = grade.a + (grade.b - grade.a) * t - 0.12;
                let inside = |k: i32, l: i32| (0..NODES as i32).contains(&(k - left)) && (0..NODES as i32).contains(&(l - top));
                if !corners.iter().any(|&(k, l, part)| part > 0. && inside(k, l)) {
                    continue;
                }
                let base = corners.map(|(k, l, _)| {
                    // One corner lies in the block, so the others are at most one step away.
                    let level = &mut levels[(k - left + 1) as usize * WIDE + (l - top + 1) as usize];
                    if level.is_nan() {
                        *level = (self.ground)(k as f64 * 32., l as f64 * 32.);
                    }
                    *level
                });
                let over = base.iter().zip(&corners).map(|(b, c)| b * c.2).sum::<f64>() - y;
                let square = corners.iter().map(|c| c.2 * c.2).sum::<f64>();
                for (&(k, l, part), base) in corners.iter().zip(base) {
                    if part > 0. && inside(k, l) {
                        let cut = &mut cuts[(k - left) as usize * NODES + (l - top) as usize];
                        *cut = js::min(*cut, base - if over > 0. { over * part / square } else { over });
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

/// Beside the lanes the pavement needs room too.
/// 넓은 길과 만나는 토막이 그 길의 가장자리에서 어긋나도 되는 높이. 토막은 곧은 비탈이라
/// 가파르면 끝이 가로지르는 길 위로 판처럼 튀어나온다(회기역 앞 이문로).
const STEP_UP: f64 = 0.15;
/// 그러느라 교차로에 넘기는 높이의 한도.
const LOSS: f64 = 1.5;
/// 첫 끝이 다른 끝보다 `o`에 가까운가.
fn near_end(r: &Road, o: &Road) -> bool {
    let (x, z) = ((o.x + o.u) / 2., (o.z + o.v) / 2.);
    js::hypot(&[r.x - x, r.z - z]) < js::hypot(&[r.u - x, r.v - z])
}
/// 토막마다 교차로를 평평하게 두려면 넘지 말아야 할 높이차. 넓은 길과 만나지 않으면 ∞.
fn level_junctions(roads: &RoadNetwork, ids: &[RoadId], loose: &[([(usize, usize); 2], f64)]) -> Vec<f64> {
    let mut meets: HashMap<Node, Vec<usize>> = HashMap::new();
    for (n, id) in ids.iter().enumerate() {
        let r = &roads[*id];
        meets.entry(node(r.x, r.z)).or_default().push(n);
        meets.entry(node(r.u, r.v)).or_default().push(n);
    }
    let mut out = vec![f64::INFINITY; ids.len()];
    let mut join = |n: usize, m: usize| {
        let (r, o) = (&roads[ids[n]], &roads[ids[m]]);
        let (l, k) = (r.length(), o.length());
        if n == m || l < 1. || k < 1. || o.width < 10. || r.width < 6. {
            return;
        }
        let sine = js::abs((r.u - r.x) * (o.v - o.z) - (r.v - r.z) * (o.u - o.x)) / (l * k);
        if sine <= 0.6 {
            return;
        }
        // 비스듬히 만나면 이 길의 한쪽 가장자리가 더 멀리까지 겹친다.
        let reach = (o.width / 2. + r.width / 2. * js::sqrt(1. - js::min(1., sine * sine))) / sine;
        let ends = [node(o.x, o.z), node(o.u, o.v)];
        let begin = ends.contains(&node(r.x, r.z)) || !ends.contains(&node(r.u, r.v)) && near_end(r, o);
        // 토막이 짧으면 같은 길의 다음 토막까지 이어진다.
        let (mut at, mut from, mut left) = (n, begin, reach);
        for _ in 0..6 {
            let r = &roads[ids[at]];
            let l = r.length();
            out[at] = js::min(out[at], STEP_UP / reach * l);
            left -= l;
            let end = if from { node(r.u, r.v) } else { node(r.x, r.z) };
            let next = meets[&end].iter().copied().find(|k| *k != at && roads[ids[*k]].salt == r.salt && r.salt != 0.);
            let Some(next) = next.filter(|_| left > 1.) else { break };
            let o = &roads[ids[next]];
            (at, from) = (next, node(o.x, o.z) == end);
        }
    };
    for list in meets.values() {
        for &n in list {
            for &m in list {
                join(n, m);
            }
        }
    }
    for ([(n, _), (m, _)], _) in loose {
        join(*n, *m);
        join(*m, *n);
    }
    out
}

const FOOTWAY: f64 = 3.;
/// Where a road over the terrain can stand highest or lowest against it: both
/// are flat within a triangle, so these are the corners of the pieces that the
/// triangles cut the road into. Each comes with the corners of a triangle on
/// it, in steps of 32 m, and their shares of its level.
fn footprint(r: &Road, length: f64) -> Vec<(f64, f64, [(i32, i32, f64); 3])> {
    let (dx, dz) = ((r.u - r.x) / length, (r.v - r.z) / length);
    let half = r.width / 2. + FOOTWAY;
    // Reach a little past the ends, where the next piece turns away.
    let past = js::min(half * 0.3, 3.);
    let corner = |t: f64, q: f64| [(r.x + dx * t - dz * q) / 32., (r.z + dz * t + dx * q) / 32.];
    let ring = [corner(-past, -half), corner(length + past, -half), corner(length + past, half), corner(-past, half)];
    let mut points = vec![];
    for n in 0..4 {
        let (a, b) = (ring[n], ring[(n + 1) % 4]);
        points.push(a);
        // The edges of the triangles run along x, along z and along x + z.
        for [p, q] in [[a[0], b[0]], [a[1], b[1]], [a[0] + a[1], b[0] + b[1]]] {
            let (low, high) = (js::min(p, q), js::max(p, q));
            for k in low.ceil() as i32..=high.floor() as i32 {
                if high - low > 1e-9 {
                    let s = (k as f64 - p) / (q - p);
                    points.push([a[0] + (b[0] - a[0]) * s, a[1] + (b[1] - a[1]) * s]);
                }
            }
        }
    }
    let range = |i: usize| {
        let (low, high) = ring.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (js::min(a, p[i]), js::max(b, p[i])));
        low.ceil() as i32..=high.floor() as i32
    };
    for k in range(0) {
        for l in range(1) {
            let (x, z) = (k as f64 * 32. - r.x, l as f64 * 32. - r.z);
            let (t, q) = (x * dx + z * dz, z * dx - x * dz);
            if (-past..=length + past).contains(&t) && q.abs() <= half {
                points.push([k as f64, l as f64]);
            }
        }
    }
    points
        .into_iter()
        .map(|[x, z]| {
            let (i, j) = (x.floor(), z.floor());
            let (u, v) = (x - i, z - j);
            let (i, j) = (i as i32, j as i32);
            // The same diagonal as `Ground::coarse`.
            let corners = match u + v <= 1. {
                true => [(i, j, 1. - u - v), (i + 1, j, u), (i, j + 1, v)],
                false => [(i + 1, j + 1, u + v - 1.), (i + 1, j, 1. - v), (i, j + 1, 1. - u)],
            };
            (x * 32., z * 32., corners)
        })
        .collect()
}

/// The neighbours of every point in one array.
struct Links {
    first: Vec<u32>,
    links: Vec<(u32, f64)>,
}
impl Links {
    /// `pairs`: two points and the level difference allowed between them.
    fn new(points: usize, pairs: &[([u32; 2], f64)]) -> Self {
        let mut first = vec![0u32; points + 1];
        for i in pairs.iter().flat_map(|p| &p.0) {
            first[*i as usize + 1] += 1;
        }
        for i in 0..points {
            first[i + 1] += first[i];
        }
        let mut next = first.clone();
        let mut links = vec![(0, 0.); pairs.len() * 2];
        for ([a, b], drop) in pairs {
            for (from, to) in [(a, b), (b, a)] {
                links[next[*from as usize] as usize] = (*to, *drop);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{check, course, Value};
    use crate::scene::road_network::tests::network;

    /// The same surfaces as scripts/port/cases/scene/roads.mjs.
    pub fn ground(x: f64, z: f64) -> f64 {
        14. + (x / 64.).floor() % 7. * 0.83 + (z / 96.).floor() % 5. * 1.17 + 0.001 * (x % 64.)
    }
    fn floor(x: f64, z: f64) -> f64 {
        if (x / 170.).floor() % 5. == 1. {
            16. + (z / 210.).floor() % 4. * 3.1
        } else {
            f64::NEG_INFINITY
        }
    }

    /// The terrain stays under every street, and is not dug away beside it.
    #[test]
    fn terrain_is_cut_no_deeper_than_the_streets_ask() {
        // Two short ramps on a hillside, one of them turning.
        let hill = |x: f64, z: f64| 30. + 0.11 * x + 0.04 * z + 1.5 * js::sin(x / 23.) * js::sin(z / 31.);
        for turn in 0..24 {
            let angle = f64::from(turn) * js::PI / 12.;
            let (dx, dz) = (js::cos(angle), js::sin(angle));
            let r = Road { x: 41., z: 77., u: 41. + dx * 13., v: 77. + dz * 13., width: 7., ..Road::default() };
            let (a, b) = (hill(r.x, r.z) - 1., hill(r.u, r.v) - 1.4);
            let mut level: HashMap<(i32, i32), f64> = HashMap::new();
            let node = |k: i32, l: i32| hill(k as f64 * 32., l as f64 * 32.);
            for (x, z, corners) in footprint(&r, 13.) {
                let y = a + (b - a) * ((x - r.x) * dx + (z - r.z) * dz) / 13.;
                let over = corners.iter().map(|c| node(c.0, c.1) * c.2).sum::<f64>() - y;
                let square = corners.iter().map(|c| c.2 * c.2).sum::<f64>();
                for (k, l, part) in corners {
                    if part > 0. && over > 0. {
                        let y = level.entry((k, l)).or_insert_with(|| node(k, l));
                        *y = y.min(node(k, l) - over * part / square);
                    }
                }
            }
            for i in 0..=26 {
                for q in -6..=6 {
                    let (t, q) = (f64::from(i) * 0.5, f64::from(q));
                    let (x, z) = (r.x + dx * t - dz * q, r.z + dz * t + dx * q);
                    let (i, j) = ((x / 32.).floor(), (z / 32.).floor());
                    let (u, v) = (x / 32. - i, z / 32. - j);
                    let at = |k: i32, l: i32| level.get(&(i as i32 + k, j as i32 + l)).copied().unwrap_or(node(i as i32 + k, j as i32 + l));
                    let land = match u + v <= 1. {
                        true => (1. - u - v) * at(0, 0) + u * at(1, 0) + v * at(0, 1),
                        false => (u + v - 1.) * at(1, 1) + (1. - v) * at(1, 0) + (1. - u) * at(0, 1),
                    };
                    assert!(land <= a + (b - a) * t / 13. + 1e-6, "{turn}: 땅이 길 위로 {:.2} m", land - a - (b - a) * t / 13.);
                }
            }
            for ((k, l), y) in level {
                assert!(node(k, l) - y < 5., "{turn}: 땅을 {:.1} m 깎음", node(k, l) - y);
            }
        }
    }

    #[test]
    fn streets_lie_flat_where_they_cross_a_wide_one() {
        let mut roads = RoadNetwork::default();
        let road = |x: f64, z: f64, u: f64, v: f64, width: f64| Road { x, z, u, v, width, ..Road::default() };
        // 폭 20 m의 길, 그것과 만나는 길, 그 다음 토막, 좁은 골목.
        let rows = [road(10., 10., 50., 10., 20.), road(50., 10., 90., 10., 20.), road(50., 10., 50., 50., 12.), road(50., 50., 50., 90., 12.), road(90., 10., 90., 40., 6.)];
        let ids: Vec<RoadId> = rows.into_iter().map(|r| roads.push((0, 0), r)).collect();
        let drops = level_junctions(&roads, &ids, &[]);
        assert!((drops[2] - 0.6).abs() < 1e-9, "10 m에 0.15 m: {drops:?}");
        assert!(drops[3].is_infinite() && drops[4] < 1.);
        assert!((drops[0], drops[1]) != (f64::INFINITY, f64::INFINITY), "12 m 길도 넓다");
    }

    #[test]
    fn same_as_web() {
        let roads = network();
        check("scene/road-grade", |case, input| {
            let c = course(input);
            if case == "overpass" {
                let level = |p: &Value| han_overpass(&c, p[0].num(), p[1].num(), p[2].num()).into();
                return Value::List(input["points"].list().iter().map(level).collect());
            }
            let clearance = Arc::new(|x: f64, z: f64, _: f64, _: f64, _: f64| floor(x, z));
            let g = RoadGrade::new(c, Arc::new(ground), clearance, roads.clone());
            let (mut levels, mut cuts) = (vec![], vec![]);
            for cell in input["cells"].list() {
                let (i, j) = (cell[0].num() as i32, cell[1].num() as i32);
                for u in i * 8 - 20..i * 8 + 20 {
                    for v in j * 8 - 20..j * 8 + 20 {
                        let (x, z) = (u as f64 * 32., v as f64 * 32.);
                        cuts.push(g.cut(x, z, ground(x, z) + 4.));
                    }
                }
                for a in i - 2..=i + 2 {
                    for b in j - 2..=j + 2 {
                        for id in roads.corrected((a, b)) {
                            let (q, r) = (g.profile(id), &roads[id]);
                            let flag = |v: bool| v as u32 as f64;
                            let height = g.known_height(r.x, r.z).unwrap_or(f64::NAN);
                            levels.extend([q.a, q.b, flag(q.upper), flag(q.overpass), q.roof, height]);
                        }
                    }
                }
            }
            Value::object([("levels", Value::F64(levels)), ("cuts", Value::F64(cuts))])
        });
    }
}
