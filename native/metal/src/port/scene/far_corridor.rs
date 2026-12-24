//! `src/scene/far-corridor.ts`: roads, sidings and the running line beyond
//! the detailed scene, as ribbons of four vertices a section.
//!
//! The web repacks three buffers whenever the camera enters another 250 m
//! cell. Here every piece is a `Strip` built on its own from nothing but its
//! key, so pieces can be made on any thread and kept for as long as they are
//! `wanted`. Their vertices, one after the other, are the web's buffers.
use super::bridges::spans;
use super::far_bridges::han_bridge_models;
use super::guro_junction::{Junction, guro_bounds, guro_upper_road, layout as guro_junction_layout};
use super::guro_yard::guro_layout;
use super::gyeongwon_yard::gyeongwon_extra;
use super::han::{han_layout, han_siding};
use super::han_crossings::far_bridge_deck;
use super::land::{Cell, Land};
use super::materials::LightMode;
use super::rail_ground::{Decks, rail_decks};
use super::road_grade::{Grade, RoadGrade};
use super::road_network::{Road, RoadId, RoadNetwork};
use super::way::{gap_at, siding_at};
use super::yeongdeungpo::yeongdeungpo_layout;
use super::yongsan_north_yard::yongsan_north_axes;
use crate::seoul::map::l1::open_roads;
use crate::course::Course;
use crate::geom::{Extra, Geometry, Vertex};
use crate::js;
use crate::material::{Mat, Material, Param, Program, Side, Surfaces, mat};
use crate::seoul::track_spacing::shared_route;
use std::sync::Arc;

pub const CORRIDOR: Mat = mat("seoul-distant-corridor");
/// The shader reads `sectionData`: lateral metres, half-width (negative
/// gauge for rail), road chainage and signed lane count. Positive counts
/// have a yellow divider.
pub fn corridor_material(kit: &Surfaces) {
    let name = "seoul-distant-corridor";
    let light = vec![("corridorLight", Param::from(1.))];
    kit.set(name, Material { side: Side::Double, ..Material::basic().with_program(Program(name), light) });
}
pub fn corridor_light(kit: &Surfaces, mode: LightMode) {
    let light = match mode {
        LightMode::Night => 0.18,
        LightMode::Dusk => 0.55,
        LightMode::Day => 1.,
    };
    kit.edit(CORRIDOR, false, |m| m.set_param("corridorLight", light));
}

/// A point of a ribbon and the unit vector to its right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Section {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub rx: f64,
    pub rz: f64,
}
pub type Extent = [f64; 2];
fn section(x: f64, y: f64, z: f64, rx: f64, rz: f64) -> Section {
    Section { x, y, z, rx, rz }
}

/// How a surface is painted: `mark` is the half-width or minus the gauge.
#[derive(Clone, Copy)]
struct Paint {
    mark: f64,
    chain: [f64; 2],
    lanes: f64,
}
fn rail(width: f64) -> Paint {
    Paint { mark: -width, chain: [0.; 2], lanes: 0. }
}
/// Four vertices per quad, in the order 0 1 2, 2 1 3.
#[derive(Clone, Debug, Default)]
pub struct Ribbons {
    vertices: Vec<Vertex>,
    sections: Vec<f32>,
}
impl Ribbons {
    fn corner(&mut self, p: &Section, q: f64, y: f64, data: [f64; 4]) {
        let position = [(p.x + q * p.rx) as f32, y as f32, (p.z + q * p.rz) as f32];
        self.vertices.push(Vertex { position, ..Vertex::default() });
        self.sections.extend(data.map(|v| v as f32));
    }
    fn surface(&mut self, a: &Section, b: &Section, r: f64, paint: Paint) {
        for (p, chain) in [a, b].into_iter().zip(paint.chain) {
            self.corner(p, -r, p.y, [-r, paint.mark, chain, paint.lanes]);
            self.corner(p, r, p.y, [r, paint.mark, chain, paint.lanes]);
        }
    }
    fn shoulders(&mut self, land: &dyn Land, a: &Section, b: &Section, r: f64, deck: bool) {
        let data = [if deck { 1. } else { -1. }, 0., 0., 0.];
        for sign in [-1., 1.] {
            for p in [a, b] {
                let q = sign * r;
                let (toe, foot) = if deck {
                    (q, p.y - 1.15)
                } else {
                    let toe = q + sign * if r < 3. { 1.25 } else { 0.46 };
                    (toe, js::min(p.y - 0.32, land.ground(p.x + toe * p.rx, p.z + toe * p.rz) - 0.6))
                };
                self.corner(p, q, p.y, data);
                self.corner(p, toe, foot, data);
            }
        }
    }
    fn pier(&mut self, land: &dyn Land, p: &Section, checked: bool) {
        let foot = land.ground(p.x, p.z) - 1.;
        if p.y - foot < 1.4 || !checked && !land.rail_pier_clear(p.x, p.z, 1.3, false) {
            return;
        }
        for q in [*p, section(p.x, p.y, p.z, p.rz, -p.rx)] {
            for side in [-1., 1.] {
                self.corner(&q, side, p.y - 0.1, [1., 0., 0., 0.]);
                self.corner(&q, side, foot, [1., 0., 0., 0.]);
            }
        }
    }
    fn finish(self) -> Option<Geometry> {
        if self.vertices.is_empty() {
            return None;
        }
        let quads = (0..self.vertices.len() as u32).step_by(4);
        let out = Geometry {
            indices: quads.flat_map(|j| [j, j + 1, j + 2, j + 2, j + 1, j + 3]).collect(),
            vertices: self.vertices,
            extra: vec![Extra::f32("sectionData", 4, self.sections)],
            ..Geometry::default()
        };
        Some(out.bound())
    }
}

// Keep the same split points as the operating line. In particular do not
// bridge across short tunnel portals between two open surface sections.
pub fn open_cuts(c: &Course, a: f64, b: f64) -> Vec<[f64; 2]> {
    let zones = &c.track.zones;
    let mut cuts = vec![a];
    cuts.extend(zones.iter().map(|z| z[0]).filter(|d| a < *d && *d < b));
    cuts.push(b);
    let mut runs = vec![];
    for pair in cuts.windows(2) {
        let (p, q) = (pair[0], pair[1]);
        if q - p < 0.0001 {
            continue;
        }
        if zones.iter().rfind(|z| z[0] <= (p + q) / 2.).unwrap_or(&zones[0])[1] == 0. {
            runs.push([p, q]);
        }
    }
    runs
}

fn distinct(mut axes: Vec<f64>, branches: &[f64]) -> Vec<f64> {
    for x in branches {
        if axes.iter().all(|q| (x - q).abs() > 0.03) {
            axes.push(*x);
        }
    }
    axes
}

pub fn corridor_axes(c: &Course, d: f64) -> Vec<f64> {
    if let Some(north) = yongsan_north_axes(c, d) {
        return distinct(vec![0., 3.86], &north);
    }
    // Keep indices 0 and 1 on the same two through roads in either
    // direction even as the Han crossing fans out to six distinct axes.
    if let Some(han) = han_layout(c, d) {
        let mut branches = han.positions.to_vec();
        branches.extend(han_siding(c, d));
        return distinct(vec![0., han.gap], &branches);
    }
    if shared_route(c, d, 0.) {
        return vec![0.];
    }
    if c.line.code.starts_with("K1") {
        if let Some(guro) = guro_layout(c, d) {
            return distinct(vec![0., guro.gap], &guro.positions);
        }
        let s = c.nearest(d);
        // `Number(s.platform)`, where a missing platform is NaN.
        let numbered = s.platform.as_deref().and_then(|p| p.trim().parse::<f64>().ok()).is_some_and(js::truthy);
        if s.stop.code == "139" && (s.d - d).abs() < 475. && numbered {
            return distinct(vec![0.], &yeongdeungpo_layout(c, s, d));
        }
    }
    let gap = gap_at(c, d);
    let side = siding_at(c, d);
    let axes = if side.abs() > 0.03 { vec![0., gap, side, gap - side] } else { vec![0., gap] };
    let mut others = gyeongwon_extra(c, d);
    others.extend(open_roads(c, d).into_iter().flatten().filter(|r| r[1].abs() < 0.5).map(|[x, _]| x));
    distinct(axes, &others)
}

#[derive(Clone, Copy)]
struct Lane {
    at: Section,
    offset: f64,
}
fn cross(c: &Course, d: f64) -> Vec<Lane> {
    let (p, side) = (c.frame(d), c.layout_sign(d));
    corridor_axes(c, d)
        .into_iter()
        .map(|x| Lane {
            at: section(p.x - x * p.dz * side, p.y - 0.19, p.z + x * p.dx * side, -p.dz, p.dx),
            offset: x,
        })
        .collect()
}

// A yard branch may begin or end between two samples. Match the
// continuing roads by their lateral position, and only merge a taper
// into a nearby road. A stub ending beside a platform stops there.
fn connect(prev: &[Lane], next: &[Lane], draw: &mut dyn FnMut(&Section, &Section)) {
    draw(&prev[0].at, &next[0].at);
    if prev.len() > 1 || next.len() > 1 {
        draw(&prev.get(1).unwrap_or(&prev[0]).at, &next.get(1).unwrap_or(&next[0]).at);
    }
    if prev.len() <= 2 && next.len() <= 2 {
        return;
    }
    if prev.len() == next.len() && prev.iter().zip(next).all(|(p, q)| (p.offset - q.offset).abs() < 2.5) {
        for (p, q) in prev.iter().zip(next).skip(2) {
            draw(&p.at, &q.at);
        }
        return;
    }
    let nearest = |r: &[Lane], p: &Lane| {
        r.iter().copied().reduce(|a, b| if (p.offset - a.offset).abs() < (p.offset - b.offset).abs() { a } else { b }).unwrap()
    };
    let mut matched = vec![];
    for p in prev.iter().skip(2) {
        let q = nearest(next, p);
        if (p.offset - q.offset).abs() > 2.5 {
            continue;
        }
        draw(&p.at, &q.at);
        matched.push(q.offset);
    }
    for q in next.iter().skip(2) {
        if matched.contains(&q.offset) {
            continue;
        }
        let p = nearest(prev, q);
        if (p.offset - q.offset).abs() <= 2.5 {
            draw(&p.at, &q.at);
        }
    }
}

fn straight(x: f64, z: f64, y: f64, u: f64, v: f64, h: f64, overlap: f64) -> [Section; 2] {
    let length = js::hypot(&[u - x, v - z]);
    let (dx, dz, dy) = ((u - x) / length, (v - z) / length, (h - y) / length);
    [
        section(x - overlap * dx, y - overlap * dy, z - overlap * dz, -dz, dx),
        section(u + overlap * dx, h + overlap * dy, v + overlap * dz, -dz, dx),
    ]
}

/// Who draws the structure under the rails of a crossing. Rivers owns the
/// detailed one, FarBridges supplies entire silhouettes outside that range,
/// and other crossings keep a simple deck.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Support {
    Near,
    Separate,
    Deck,
}
struct Crossing {
    a: f64,
    b: f64,
    dedicated: bool,
}

/// One piece of a layer. Equal keys build equal geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Strip {
    /// Motorways and arterials, main roads or lanes of a cell, as 0, 1, 2.
    Street(Cell, u8),
    Yard(Cell),
    /// 60 m of the line from a distance, given by its bits. The supports of
    /// the crossings it touches take two bits each.
    Track(u64, u64),
}
/// What decides which pieces are wanted. Nothing is shown in a tunnel.
#[derive(Clone, Copy, Debug)]
pub struct CorridorView {
    pub x: f64,
    pub z: f64,
    pub low: bool,
    /// The detailed track, which the distant line continues at both ends.
    pub extent: Option<Extent>,
    pub distance: Option<f64>,
    pub bridge_models: bool,
}
pub fn corridor_reach(low: bool) -> i32 {
    if low { 9 } else { 12 }
}

// The outer rings can reach beyond RoadGrade's solved graph. Continue
// at shared nodes and keep the original approach lift in the DEM fallback.
pub fn distant_profile(land: &dyn Land, grade: &RoadGrade, id: RoadId, road: &Road) -> Grade {
    grade.known(id).unwrap_or_else(|| {
        let level = |x: f64, z: f64, lift: f64| {
            grade.known_height(x, z).unwrap_or_else(|| land.ground(x, z) + 0.14 + lift * 0.1)
        };
        Grade {
            a: level(road.x, road.z, road.lift[0]),
            b: level(road.u, road.v, road.lift[1]),
            upper: false,
            overpass: false,
            roof: f64::NEG_INFINITY,
        }
    })
}

pub struct FarCorridor {
    course: Arc<Course>,
    roads: Arc<RoadNetwork>,
    grade: Arc<RoadGrade>,
    rivers: Vec<Crossing>,
    decks: Arc<Decks>,
    fork: Option<Junction>,
    /// Ends of bridges, where a section must not run on.
    abutments: Vec<f64>,
}
impl FarCorridor {
    pub fn new(course: &Arc<Course>, roads: &Arc<RoadNetwork>, grade: &Arc<RoadGrade>) -> Self {
        let water = spans(course);
        let models = han_bridge_models(course, &water);
        let dedicated = |a: f64| models.iter().any(|(_, m)| m.a == a);
        let rivers: Vec<_> = water.iter().map(|s| Crossing { a: s.a, b: s.b, dedicated: dedicated(s.a) }).collect();
        assert!(rivers.len() <= 32, "two bits a crossing in the key of a strip");
        let decks = rail_decks(course);
        let fork = guro_bounds(course);
        let abutments = rivers.iter().flat_map(|s| [s.a, s.b]);
        let abutments = abutments.chain(decks.iter().flat_map(|s| [s.a, s.z]));
        let abutments = abutments.chain(fork.iter().flat_map(|f| [f.a, f.b])).collect();
        Self { course: course.clone(), roads: roads.clone(), grade: grade.clone(), rivers, decks, fork, abutments }
    }

    /// The pieces of the distant roads around a cell: only the 5 × 5 cells in
    /// the middle are fully modelled.
    pub fn streets(&self, view: &CorridorView) -> impl Iterator<Item = Strip> + use<> {
        let low = view.low;
        rings(view, corridor_reach(low)).flat_map(move |(cell, r)| {
            let layers = if r <= if low { 4 } else { 6 } {
                3
            } else if r <= if low { 6 } else { 9 } {
                2
            } else {
                1
            };
            (0..layers).map(move |level| Strip::Street(cell, level))
        })
    }
    pub fn yards(&self, view: &CorridorView) -> impl Iterator<Item = Strip> + use<> {
        rings(view, if view.low { 7 } else { 10 }).map(|(cell, _)| Strip::Yard(cell))
    }
    /// The line on both sides of the detailed track.
    pub fn track(&self, view: &CorridorView) -> Vec<Strip> {
        let Some([a, b]) = view.extent else { return vec![] };
        let range = if view.low { 2100. } else { 2880. };
        let [start, end] = self.line();
        let pieces = js::upto(a - range, a, 60.).chain(js::upto(b, b + range, 60.));
        pieces
            .filter(|d| !(d + 60. <= start || *d >= end))
            .map(|d| {
                let touched = self.rivers.iter().enumerate().filter(|(_, r)| d < r.b && d + 60. > r.a);
                let supports = touched.map(|(i, r)| (self.support(r, view) as u64) << (2 * i));
                Strip::Track(d.to_bits(), supports.fold(0, |all, s| all | s))
            })
            .collect()
    }
    fn line(&self) -> Extent {
        let (first, last) = (&self.course.stations[0], self.course.stations.last().unwrap());
        [first.d - first.half, last.d + last.half]
    }
    fn support(&self, r: &Crossing, view: &CorridorView) -> Support {
        if view.distance.is_none_or(|d| r.a < d + 2160. && r.b > d - 2160.) {
            Support::Near
        } else if r.dedicated && view.bridge_models {
            Support::Separate
        } else {
            Support::Deck
        }
    }

    /// The geometry of one piece in world coordinates, unless it is empty.
    pub fn build(&self, land: &dyn Land, strip: Strip) -> Option<Geometry> {
        let mut out = Ribbons::default();
        match strip {
            Strip::Street(cell, level) => {
                for id in self.roads.corrected(cell) {
                    self.road(land, &mut out, level, id);
                }
            }
            Strip::Yard(cell) => {
                for t in land.background_tracks(cell) {
                    let [p, q] = straight(t.x, t.z, t.y + 0.37, t.u, t.v, t.h + 0.37, 0.07);
                    out.surface(&p, &q, 1.81, rail(1.435));
                    out.shoulders(land, &p, &q, 1.81, false);
                }
            }
            Strip::Track(d, supports) => {
                let ([start, end], d) = (self.line(), f64::from_bits(d));
                self.slice(land, &mut out, js::max(d, start), js::min(d + 60., end), supports);
            }
        }
        out.finish()
    }

    // The two legs curve independently and cross on different levels.
    // Use the same five-metre world-space chords and midpoint ownership
    // as the detailed junction, including the non-monotonic triangle.
    fn guro(&self, land: &dyn Land, out: &mut Ribbons, a: f64, b: f64, width: f64) {
        let Some(j) = &self.fork else { return };
        let plan = guro_junction_layout(&self.course, j);
        let fork = if a >= j.b || b <= j.a { &[][..] } else { &plan.roads };
        for road in fork.iter().chain(&plan.beyond).filter(|road| road.id != j.player) {
            for (i, pair) in road.nodes.windows(2).enumerate() {
                let (u, v) = (&pair[0], &pair[1]);
                let t = (u.t + v.t) * 0.5;
                let d = j.start + self.course.dir * t;
                if d < a || d >= b {
                    continue;
                }
                let [p, q] = straight(u.p.x, u.p.z, u.p.y - 0.19, v.p.x, v.p.z, v.p.y - 0.19, 0.04);
                let deck = guro_upper_road(road.id, t);
                out.surface(&p, &q, 1.87, rail(width));
                out.shoulders(land, &p, &q, 1.87, deck);
                if deck && (i + 1) % 6 == 0 && plan.clear(u.p, 10., u.p.y - 1.7, 1.48, road.id) {
                    out.pier(land, &p, true);
                }
            }
        }
    }
    fn slice(&self, land: &dyn Land, out: &mut Ribbons, a: f64, b: f64, supports: u64) {
        let c = &*self.course;
        let width = js::or(c.line.train.gauge, 1.435);
        for [start, end] in open_cuts(c, a, b) {
            self.guro(land, out, start, end, width);
            let mut prev = cross(c, start);
            let mut d = start;
            while d < end {
                let mut finish = js::min(d + 10., end);
                for cut in &self.abutments {
                    if *cut > d && *cut < finish {
                        finish = *cut;
                    }
                }
                let mid = (d + finish) / 2.;
                let next = cross(c, finish);
                let fork = self.fork.as_ref().filter(|f| mid >= f.a && mid < f.b);
                let river = self.rivers.iter().position(|s| s.a <= mid && mid < s.b);
                let river = river.map(|i| match supports >> (2 * i) & 3 {
                    0 => Support::Near,
                    1 => Support::Separate,
                    _ => Support::Deck,
                });
                let deck = match fork {
                    Some(f) => guro_upper_road(f.player, (mid - f.start) * c.dir),
                    None => river == Some(Support::Deck) || self.decks.iter().any(|s| s.a <= mid && mid < s.z),
                };
                let mut draw = |p: &Section, q: &Section| {
                    out.surface(p, q, 1.87, rail(width));
                    if river != Some(Support::Near) {
                        out.shoulders(land, p, q, 1.87, deck);
                        if deck && (d / 30.).floor() != (finish / 30.).floor() {
                            out.pier(land, q, false);
                        }
                    }
                };
                if fork.is_some() {
                    draw(&prev[0].at, &next[0].at);
                } else if river != Some(Support::Separate) {
                    connect(&prev, &next, &mut draw);
                }
                prev = next;
                d = finish;
            }
        }
    }
    // Use the original OSM axes, common height solution and exact footprint
    // cuts of the detailed streets.
    fn road(&self, land: &dyn Land, out: &mut Ribbons, level: u8, id: RoadId) {
        let road = &self.roads[id];
        let &Road { x, z, u, v, width: w, bridge, freeway, forward, back, .. } = road;
        let own = if freeway || w >= 10. {
            0
        } else if w >= 6. || bridge {
            1
        } else {
            2
        };
        // The large bridges remain owned by the dedicated Han models
        // or the medium-distance deck pass. Never draw a duplicate slab.
        if level != own || bridge && w >= 7. || far_bridge_deck(road, &self.course) {
            return;
        }
        let length = road.length();
        if length < 1. {
            return;
        }
        let grade = distant_profile(land, &self.grade, id, road);
        let Grade { a, b, roof, overpass, .. } = grade;
        let (cx, cz) = ((x + u) / 2., (z + v) / 2.);
        if !bridge && !freeway && (a + b) / 2. < 6.3 && land.water(cx, cz) || grade.blocked() {
            return;
        }
        let overlap = if w < 6. {
            0.9
        } else {
            let bend = js::max(js::tan(road.begin * 0.005).abs(), js::tan(road.end * 0.005).abs());
            0.21 + w * 0.5 * js::min(0.46, bend)
        };
        let overlap = js::min(0.35 * length, overlap);
        let [mut p, mut q] = straight(x, z, a, u, v, b, overlap);
        let paved = w / 2. + if !freeway && !bridge && w >= 6. { 0.79 } else { 0. };
        let chain = road.chain * 0.1;
        let period = if freeway { 12. } else { 8. };
        let lanes = if forward != 0. && back != 0. { forward + back } else { -(forward + back) };
        let (mid, ground) = ((a + b) / 2., land.ground(cx, cz));
        let raised = bridge || mid - ground > 3.25;
        let mut strip = |start: &Section, end: &Section, from: f64, to: f64| {
            let chain = [(chain + from) / period, (chain + to) / period];
            out.surface(start, end, paved, Paint { mark: w / 2., chain, lanes });
            out.shoulders(land, start, end, paved, raised);
        };
        // On an unsurveyed crest the straight chord can disappear into the
        // terrain. Keep both end nodes and only use spare grade for the lift.
        let rate = if freeway {
            0.055
        } else if w >= 6. {
            0.085
        } else {
            0.115
        };
        let rise = js::min(ground + 0.15 - mid, (length * rate - (a - b).abs()) * 0.5);
        let open = roof == f64::NEG_INFINITY;
        if !raised && open && rise > 0.12 {
            let top = section(cx, mid + rise, cz, p.rx, p.rz);
            p.y -= rise * 2. * overlap / length;
            q.y -= rise * 2. * overlap / length;
            strip(&p, &top, -overlap, length / 2.);
            strip(&top, &q, length / 2., length + overlap);
        } else {
            strip(&p, &q, -overlap, length + overlap);
        }
        if raised && length > 12. && !overpass && open {
            out.pier(land, &section(cx, mid, cz, p.rx, p.rz), true);
        }
    }
}
/// The cells out to `reach`, without the modelled ones, with their ring.
fn rings(view: &CorridorView, reach: i32) -> impl Iterator<Item = (Cell, i32)> + use<> {
    let (u, v) = ((view.x / 250.).floor() as i32, (view.z / 250.).floor() as i32);
    (u - reach..=u + reach)
        .flat_map(move |i| (v - reach..=v + reach).map(move |j| ((i, j), (i - u).abs().max((j - v).abs()))))
        .filter(|(_, r)| *r > 2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check};
    use crate::scene::clearance::Clearance;
    use crate::scene::land::{SideTrack, Surface};
    use crate::oracle::joined;
    use crate::scene::road_network::tests::network;
    use rayon::prelude::*;

    /// The same made-up land as scripts/port/cases/scene/roads.mjs and far-corridor.mjs.
    struct Plain;
    fn ground(x: f64, z: f64) -> f64 {
        14. + (x / 64.).floor() % 7. * 0.83 + (z / 96.).floor() % 5. * 1.17 + 0.001 * (x % 64.)
    }
    impl Surface for Plain {
        fn ground(&self, x: f64, z: f64) -> f64 {
            ground(x, z)
        }
    }
    impl Land for Plain {
        fn water(&self, x: f64, z: f64) -> bool {
            (x / 32.).floor() % 11. == 0. && (z / 32.).floor() % 7. == 0.
        }
        fn rail_pier_clear(&self, x: f64, _: f64, radius: f64, _: bool) -> bool {
            ((x + radius) / 37.).floor() % 4. != 1.
        }
        fn background_tracks(&self, (i, j): Cell) -> Vec<SideTrack> {
            if (i + j) % 3 != 0 {
                return vec![];
            }
            let track = |n: f64| {
                let (x, z) = (i as f64 * 250. + 40. + n * 31., j as f64 * 250. + 60.);
                let (u, v) = (x + 9. + n, z + 14.);
                SideTrack { x, z, u, v, y: ground(x, z) + n * 0.4, h: ground(u, v) + 0.2 }
            };
            vec![track(0.), track(1.)]
        }
    }
    /// The pieces, one after the other, as the buffers of a web layer.
    fn layer(far: &FarCorridor, strips: Vec<Strip>) -> Value {
        let pieces: Vec<_> = strips.par_iter().filter_map(|s| far.build(&Plain, *s)).collect();
        let (mut data, mut index, mut first) = (vec![], vec![], 0);
        for g in &pieces {
            let crate::geom::ExtraData::F32(sections) = &g.extra[0].data else { panic!() };
            for (v, s) in g.vertices.iter().zip(sections.chunks(4)) {
                data.extend(v.position);
                data.extend(s);
            }
            index.extend(g.indices.iter().map(|i| (i + first) as i64));
            first += g.vertices.len() as u32;
        }
        if data.is_empty() { Value::Null } else { Value::object([("data", data.into()), ("index", Value::Int(index))]) }
    }

    #[test]
    fn same_as_web() {
        let roads = network();
        check("scene/far-corridor", |_, input| {
            let c = joined(input);
            let envelope = Clearance::new(&c);
            let clearance = Arc::new(move |x: f64, z: f64, w: f64, l: f64, turn: f64| envelope.floor(x, z, w, l, turn));
            let grade = Arc::new(RoadGrade::new(c.clone(), Arc::new(ground), clearance, roads.clone()));
            let far = FarCorridor::new(&c, &roads, &grade);
            let (mut views, mut next) = (vec![], 0.);
            let count = input["views"].list().len();
            let fork = guro_bounds(&c).is_some();
            for (n, v) in input["views"].list().iter().enumerate() {
                let v = v.nums();
                let known = |x: f64| (!x.is_nan()).then_some(x);
                let view = CorridorView {
                    x: v[0],
                    z: v[1],
                    low: v[2] != 0.,
                    bridge_models: v[3] != 0.,
                    distance: known(v[4]),
                    extent: known(v[5]).map(|a| [a, v[6]]),
                };
                let town = n as f64 * 2600. >= next && !(fork && n + 1 == count);
                if town {
                    next = n as f64 * 2600. + 9000.;
                }
                let only = |strips: Vec<Strip>| if town { layer(&far, strips) } else { Value::Null };
                let (streets, yards) = (far.streets(&view).collect(), far.yards(&view).collect());
                views.push(Value::List(vec![only(streets), only(yards), layer(&far, far.track(&view))]));
            }
            let axes: Vec<Vec<f64>> = js::upto(0., c.length, 97.).map(|d| corridor_axes(&c, d)).collect();
            let cuts = js::upto(0., c.length, 1300.).flat_map(|d| open_cuts(&c, d, d + 1300.)).flatten().collect();
            Value::object([("axes", axes.into()), ("cuts", Value::F64(cuts)), ("views", Value::List(views))])
        });
    }
}
