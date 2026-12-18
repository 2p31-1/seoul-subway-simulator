//! src/scene/far-corridor.ts
use super::bridges::spans;
use super::far_bridges::han_bridge_models;
use super::guro_junction::{self, guro_bounds, guro_junction_layout, guro_upper_road};
use super::guro_yard::guro_layout;
use super::gyeongwon_yard::gyeongwon_extra;
use super::han::{han_layout, han_siding};
use super::han_crossings::far_bridge_deck;
use super::land::Land;
use super::materials::LightMode;
use super::rail_ground::{Deck, rail_decks};
use super::road_grade::{Cell as Tile, Grade, RoadGrade, Roads, Row, corrected};
use super::seoul_landmarks::SKYLINE_FOG;
use super::way::{gap_at, siding_at};
use super::yeongdeungpo::yeongdeungpo_layout;
use super::yongsan_north_yard::yongsan_north_axes;
use crate::course::Course;
use crate::js::{self, Map, Num};
use crate::seoul::track_spacing::shared_route;
use crate::three::{self as T, BufferAttribute, BufferGeometry, Material, Object3D, Uniform};
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

// Four vertices share the carriageway, edge lines and lane paint. The
// fields are lateral metres, half-width (negative gauge for rail), road
// chainage and signed lane count. Positive counts have a yellow divider.
const PAINT: &str = "
  float lateral=abs(corridor.x);
  float width=corridor.y;
  float pixel=max(.01,fwidth(corridor.x));
  vec3 surface;
  vec3 lamps=vec3(0.);
  if(width>0.){
    float laneCount=max(1.,abs(corridor.w));
    float pitch=(2.*width-.62)/laneCount;
    float edge=abs(lateral-width+.31);
    float lane=abs(fract((corridor.x+width-.31)/pitch+.5)-.5)*pitch;
    float dash=step(fract(corridor.z),.45);
    float broken=mix(dash,.45,smoothstep(.2,.65,fwidth(corridor.z)));
    float line=max(1.-smoothstep(.02,.085+pixel*.59,edge),
      (1.-smoothstep(.02,.085+pixel*.59,lane))*broken);
    vec3 colour=vec3(.52,.51,.47);
    if(corridor.w>1.&&lateral<.25*pitch){
      line=1.-smoothstep(.02,.085+pixel*.59,lateral);
      colour=vec3(.52,.34,.046);
    }
    surface=vec3(.151,.167,.185);
    if(lateral>width)surface=vec3(.36,.345,.30);
    else if(width>=3.)surface+=colour*line*min(1.,.22/pixel);
    if(width>=3.&&corridorLight<1.){
      // Approximate the pools of light along the outside pavement.
      // Chainage is in dash periods, so the 4-period rhythm extends
      // across adjacent OSM segments and material tile boundaries.
      float along=fract(.25*corridor.z)-.5;
      float curb=corridor.x-width+.74;
      float pool=exp2(-56.*along*along-.064*curb*curb);
      float point=exp2(-950.*along*along-1.4*curb*curb);
      lamps=vec3(.106,.077,.048)*(pool+1.35*point*min(1.,1.8/pixel))*(1.-corridorLight);
    }
  }else if(width<0.){
    float rail=1.-smoothstep(.05,.10+pixel*.55,abs(lateral+(width-.067)*.5));
    surface=mix(vec3(.19,.155,.126),vec3(.098,.076,.062),smoothstep(1.08,1.86,lateral));
    surface-=vec3(.12,.099,.076)*rail*min(1.,.32/pixel);
  }else{
    surface=corridor.x>0.?vec3(.13,.119,.099):vec3(.106,.112,.072);
  }
  diffuseColor.rgb=surface*corridorLight+lamps;
";

// The detailed ballast uses the normal track fog, which is stronger
// than skyline haze. Keep that optical depth near the handoff and
// fade into the terrain shader so remote yards don't turn silver.
const CORRIDOR_FOG: [&str; 2] = ["
  #if defined(USE_FOG) && defined(FOG_EXP2)
    vec3 railColour=gl_FragColor.rgb;
  #endif
  ", "
  #if defined(USE_FOG) && defined(FOG_EXP2)
    if(corridor.y<0.&&vFogDepth<1600.){
      float depth=min(vFogDepth,750.)*fogDensity;
      vec3 local=mix(railColour,fogColor,1.-exp(-depth*depth));
      gl_FragColor.rgb=mix(local,gl_FragColor.rgb,smoothstep(700.,1600.,vFogDepth));
    }
  #endif
"];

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

// Four vertices per quad. The index buffer is immutable between tile
// changes, and a camera move in the same tile does not touch the GPU.
#[derive(Clone, Debug, Default)]
pub struct Ribbons {
    pub data: Vec<f64>,
}
impl Ribbons {
    fn corner(&mut self, p: &Section, q: f64, y: f64, u: f64, v: f64, chain: f64, lanes: f64) {
        self.data.extend([p.x + q * p.rx, y, p.z + q * p.rz, u, v, chain, lanes]);
    }
    fn surface(&mut self, a: &Section, b: &Section, r: f64, mark: f64, lo: f64, hi: f64, lanes: f64) {
        self.corner(a, -r, a.y, -r, mark, lo, lanes);
        self.corner(a, r, a.y, r, mark, lo, lanes);
        self.corner(b, -r, b.y, -r, mark, hi, lanes);
        self.corner(b, r, b.y, r, mark, hi, lanes);
    }
    fn shoulders(&mut self, land: &dyn Land, a: &Section, b: &Section, r: f64, deck: bool) {
        for sign in [-1., 1.] {
            for p in [a, b] {
                let q = sign * r;
                let toe = if deck { q } else { q + sign * if r < 3. { 1.25 } else { 0.46 } };
                let foot = if deck {
                    p.y - 1.15
                } else {
                    js::min(p.y - 0.32, land.ground(p.x + toe * p.rx, p.z + toe * p.rz) - 0.6)
                };
                let mark = if deck { 1. } else { -1. };
                self.corner(p, q, p.y, mark, 0., 0., 0.);
                self.corner(p, toe, foot, mark, 0., 0., 0.);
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
                self.corner(&q, side, p.y - 0.1, 1., 0., 0., 0.);
                self.corner(&q, side, foot, 1., 0., 0., 0.);
            }
        }
    }
}

struct Layer {
    mesh: Object3D,
    /// The interleaved position attribute, for the buffer behind it.
    buffer: RefCell<Option<BufferAttribute>>,
}
impl Layer {
    fn new(scene: &Object3D, material: &Material, name: &str) -> Self {
        let mesh = T::Mesh(&BufferGeometry::new(), material);
        mesh.set_name(name);
        mesh.frustum_culled.set(false);
        mesh.visible.set(false);
        scene.add(&mesh);
        Self { mesh, buffer: RefCell::default() }
    }
    fn show(&self, value: bool) {
        // Infinite until the first upload.
        self.mesh.visible.set(value && self.mesh.geometry().draw_range.get().1 != Some(0));
    }
    fn upload(&self, parts: &[Rc<Ribbons>]) {
        let count: usize = parts.iter().map(|p| p.data.len()).sum();
        let mut buffer = self.buffer.borrow_mut();
        if count > 0 && buffer.as_ref().is_none_or(|b| b.array().len() < count) {
            let capacity = js::pow(2., js::log2(count as f64 / 28.).ceil()) as usize;
            let quads = (0..capacity).map(|i| i * 4);
            let faces = quads.flat_map(|j| [j, j + 1, j + 2, j + 2, j + 1, j + 3]);
            let faces: T::TypedArray = if capacity * 4 > 65535 {
                T::TypedArray::U32(faces.map(|i| i as u32).collect())
            } else {
                T::TypedArray::U16(faces.map(|i| i as u16).collect())
            };
            self.mesh.geometry().dispose();
            let data = T::InterleavedBuffer(vec![0f32; capacity * 28], 7);
            data.dynamic.set(true);
            let position = T::InterleavedBufferAttribute(&data, 3, 0, false);
            let g = BufferGeometry::new()
                .set_attribute("position", position.clone())
                .set_attribute("sectionData", T::InterleavedBufferAttribute(&data, 4, 3, false))
                .set_index_attribute(Some(BufferAttribute::new(faces, 1)));
            self.mesh.set_geometry(&g);
            *buffer = Some(position);
        }
        if count > 0 && let Some(buffer) = &*buffer {
            let mut array = buffer.f32_mut();
            for (slot, v) in array.iter_mut().zip(parts.iter().flat_map(|p| &p.data)) {
                *slot = *v as f32;
            }
            drop(array);
            buffer.clear_update_ranges();
            buffer.add_update_range(0, count);
            buffer.needs_update();
        }
        self.mesh.geometry().set_draw_range(0, (count * 6 / 28) as f64);
    }
    fn dispose(&self) {
        self.mesh.remove_from_parent();
        self.mesh.geometry().dispose();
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
        let mut branches = han.positions;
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
    distinct(axes, &gyeongwon_extra(c, d))
}

#[derive(Clone, Copy)]
struct Axis {
    at: Section,
    offset: f64,
}
fn cross(c: &Course, d: f64) -> Vec<Axis> {
    let (p, side) = (c.frame(d), c.layout_sign(d));
    corridor_axes(c, d)
        .into_iter()
        .map(|x| Axis {
            at: section(p.x - x * p.dz * side, p.y - 0.19, p.z + x * p.dx * side, -p.dz, p.dx),
            offset: x,
        })
        .collect()
}

// A yard branch may begin or end between two samples. Match the
// continuing roads by their lateral position, and only merge a taper
// into a nearby road. A stub ending beside a platform stops there.
fn connect(prev: &[Axis], next: &[Axis], draw: &mut dyn FnMut(&Section, &Section)) {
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
    let nearest = |r: &[Axis], p: &Axis| {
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
    support: Cell<Support>,
}
struct RailStrip {
    c: Rc<Course>,
    rivers: Vec<Crossing>,
    generation: Cell<u32>,
    decks: Rc<Vec<Deck>>,
    fork: Option<guro_junction::Junction>,
    abutments: Vec<f64>,
    cache: RefCell<Map<Num, Rc<Ribbons>>>,
}
impl RailStrip {
    fn new(c: &Rc<Course>) -> Self {
        let water = spans(c);
        let models = han_bridge_models(c, &water);
        let rivers: Vec<Crossing> = water
            .iter()
            .map(|s| Crossing {
                a: s.a,
                b: s.b,
                dedicated: models.iter().any(|(_, m)| m.a == s.a && m.b == s.b),
                support: Cell::new(Support::Near),
            })
            .collect();
        let decks = rail_decks(c);
        let fork = guro_bounds(c);
        let mut abutments: Vec<f64> = rivers.iter().flat_map(|s| [s.a, s.b]).collect();
        abutments.extend(decks.iter().flat_map(|s| [s.a, s.z]));
        if let Some(fork) = &fork {
            abutments.extend([fork.a, fork.b]);
        }
        Self { c: c.clone(), rivers, generation: Cell::new(0), decks, fork, abutments, cache: RefCell::default() }
    }
    // Rivers owns the detailed structure, FarBridges supplies entire
    // silhouettes outside that range. Other crossings keep a simple deck.
    // Invalidate just the slices that overlap a changing bridge.
    fn select_bridges(&self, d: Option<f64>, models: bool) -> u32 {
        for r in &self.rivers {
            let support = if d.is_none_or(|d| r.a < d + 2160. && r.b > d - 2160.) {
                Support::Near
            } else if r.dedicated && models {
                Support::Separate
            } else {
                Support::Deck
            };
            if r.support.replace(support) == support {
                continue;
            }
            let mut cache = self.cache.borrow_mut();
            let stale: Vec<Num> = cache.keys().filter(|k| k.0 < r.b && k.0 + 60. > r.a).copied().collect();
            for key in stale {
                cache.delete(&key);
            }
            self.generation.set(self.generation.get() + 1);
        }
        self.generation.get()
    }
    // The two legs curve independently and cross on different levels.
    // Use the same five-metre world-space chords and midpoint ownership
    // as the detailed junction, including the non-monotonic triangle.
    fn guro(&self, land: &dyn Land, out: &mut Ribbons, a: f64, b: f64, width: f64) {
        let Some(j) = &self.fork else { return };
        if a >= j.b || b <= j.a {
            return;
        }
        let plan = guro_junction_layout(&self.c, j);
        for road in &plan.roads {
            let id = road.id;
            if id == j.player {
                continue;
            }
            for i in 1..road.nodes.len() {
                let (u, v) = (&road.nodes[i - 1], &road.nodes[i]);
                let t = (u.t + v.t) * 0.5;
                let d = j.start + self.c.dir * t;
                if d < a || d >= b {
                    continue;
                }
                let [p, q] = straight(u.p.x, u.p.z, u.p.y - 0.19, v.p.x, v.p.z, v.p.y - 0.19, 0.04);
                let deck = guro_upper_road(id, t);
                out.surface(&p, &q, 1.87, -width, 0., 0., 0.);
                out.shoulders(land, &p, &q, 1.87, deck);
                if deck && i % 6 == 0 && plan.clear(u.p, 10., u.p.y - 1.7, 1.48, Some(id)) {
                    out.pier(land, &p, true);
                }
            }
        }
    }
    fn slice(&self, land: &dyn Land, a: f64, b: f64) -> Ribbons {
        let mut out = Ribbons::default();
        let c = &*self.c;
        let width = js::or(c.line.train.gauge, 1.435);
        for [start, end] in open_cuts(c, a, b) {
            self.guro(land, &mut out, start, end, width);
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
                let river = self.rivers.iter().find(|s| s.a <= mid && mid < s.b).map(|s| s.support.get());
                let deck = match fork {
                    Some(f) => guro_upper_road(f.player, (mid - f.start) * c.dir),
                    None => river == Some(Support::Deck) || self.decks.iter().any(|s| s.a <= mid && mid < s.z),
                };
                let mut draw = |p: &Section, q: &Section| {
                    out.surface(p, q, 1.87, -width, 0., 0., 0.);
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
        out
    }
    fn bands(&self, land: &dyn Land, [a, b]: Extent, low: bool) -> Vec<Rc<Ribbons>> {
        let c = &*self.c;
        let mut chunks = vec![];
        let mut keep: Map<Num, Rc<Ribbons>> = Map::new();
        let range = if low { 2100. } else { 2880. };
        let (first, last) = (&c.stations[0], &c.stations[c.stations.len() - 1]);
        let start = first.d - first.half;
        let end = last.d + last.half;
        for [lo, hi] in [[a - range, a], [b, b + range]] {
            let mut d = lo;
            while d < hi {
                if !(d + 60. <= start || d >= end) {
                    let old = self.cache.borrow().get(&Num(d)).cloned();
                    let part =
                        old.unwrap_or_else(|| Rc::new(self.slice(land, js::max(d, start), js::min(d + 60., end))));
                    if !part.data.is_empty() {
                        chunks.push(part.clone());
                    }
                    keep.set(Num(d), part);
                }
                d += 60.;
            }
        }
        *self.cache.borrow_mut() = keep;
        chunks
    }
}

pub fn corridor_reach(low: bool) -> i32 {
    if low { 9 } else { 12 }
}

// The outer rings can reach beyond RoadGrade's solved graph. Continue
// at shared nodes and keep the original approach lift in the DEM fallback.
pub fn distant_profile(land: &dyn Land, grade: &RoadGrade, row: &Row) -> Grade {
    if let Some(known) = grade.known(row) {
        return known;
    }
    let [x, z, u, v] = row.head();
    let level = |x: f64, z: f64, i: usize| {
        grade.known_height(x, z).unwrap_or_else(|| land.ground(x, z) + 0.14 + row.or(i, 0.) * 0.1)
    };
    Grade { a: level(x, z, 14), b: level(u, v, 15), upper: false, overpass: false, roof: f64::NEG_INFINITY }
}

// Only 5×5 road cells are fully modelled. Use their original OSM axes,
// common height solution and exact footprint cuts for the outer rings.
// A cached cell is reused when the camera advances to the next street.
#[derive(Default)]
struct RoadCell {
    road: Vec<Rc<Ribbons>>,
    yard: Option<Rc<Ribbons>>,
}
struct Streets {
    c: Rc<Course>,
    roads: Roads,
    grade: Rc<RoadGrade>,
    cache: RefCell<Map<Tile, RoadCell>>,
}
impl Streets {
    fn cell(&self, land: &dyn Land, i: i32, j: i32, layers: usize, yards: bool) -> RoadCell {
        let mut result = self.cache.borrow_mut().delete(&(i, j)).unwrap_or_default();
        let old = result.road.len();
        if old < layers {
            let mut fresh = vec![Ribbons::default(); layers - old];
            if let Some(rows) = self.roads.get(i, j) {
                for row in corrected(rows).iter() {
                    self.draw_road(land, row, old, &mut fresh);
                }
            }
            result.road.extend(fresh.into_iter().map(Rc::new));
        }
        if yards && result.yard.is_none() {
            let mut yard = Ribbons::default();
            for t in land.background_tracks(i, j) {
                let [p, q] = straight(t.x, t.z, t.y + 0.37, t.u, t.v, t.h + 0.37, 0.07);
                yard.surface(&p, &q, 1.81, -1.435, 0., 0., 0.);
                yard.shoulders(land, &p, &q, 1.81, false);
            }
            result.yard = Some(Rc::new(yard));
        }
        result
    }
    /// One row of the loop in the web's `cell`, into the layers from `old` on.
    fn draw_road(&self, land: &dyn Land, row: &Row, old: usize, fresh: &mut [Ribbons]) {
        let [x, z, u, v, w, bridge, forward, back, freeway] = row.head();
        let (bridge, freeway) = (js::truthy(bridge), js::truthy(freeway));
        let level = if freeway || w >= 10. {
            0
        } else if w >= 6. || bridge {
            1
        } else {
            2
        };
        if level < old || level >= old + fresh.len() {
            return;
        }
        // The large bridges remain owned by the dedicated Han models
        // or the medium-distance deck pass. Never draw a duplicate slab.
        if bridge && w >= 7. || far_bridge_deck(row, &self.c) {
            return;
        }
        let length = js::hypot(&[u - x, v - z]);
        if length < 1. {
            return;
        }
        let Grade { a, b, roof, overpass, .. } = distant_profile(land, &self.grade, row);
        let (cx, cz) = ((x + u) / 2., (z + v) / 2.);
        if !bridge && !freeway && (a + b) / 2. < 6.3 && land.water(cx, cz) {
            return;
        }
        if roof > js::min(a, b) - 0.7 && roof < js::max(a, b) + 9.1 - 1e-6 {
            return;
        }
        let bend = |i: usize| js::tan(row.or(i, 0.) * 0.005).abs();
        let overlap =
            js::min(0.35 * length, if w < 6. { 0.9 } else { 0.21 + w * 0.5 * js::min(0.46, js::max(bend(12), bend(13))) });
        let [mut p, mut q] = straight(x, z, a, u, v, b, overlap);
        let draw = &mut fresh[level - old];
        let paved = w / 2. + if !freeway && !bridge && w >= 6. { 0.79 } else { 0. };
        let chain = row.or(10, 0.) * 0.1;
        let period = if freeway { 12. } else { 8. };
        let lanes = if js::truthy(forward) && js::truthy(back) {
            forward + back
        } else {
            -js::or(js::or(forward, back), 0.)
        };
        let (mid, ground) = ((a + b) / 2., land.ground(cx, cz));
        let raised = bridge || mid - ground > 3.25;
        let mut strip = |start: &Section, end: &Section, from: f64, to: f64| {
            draw.surface(start, end, paved, w / 2., (chain + from) / period, (chain + to) / period, lanes);
            draw.shoulders(land, start, end, paved, raised);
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
        if !raised && roof == f64::NEG_INFINITY && rise > 0.12 {
            let top = section(cx, mid + rise, cz, p.rx, p.rz);
            p.y -= rise * 2. * overlap / length;
            q.y -= rise * 2. * overlap / length;
            strip(&p, &top, -overlap, length / 2.);
            strip(&top, &q, length / 2., length + overlap);
        } else {
            strip(&p, &q, -overlap, length + overlap);
        }
        if raised && length > 12. && !overpass && roof == f64::NEG_INFINITY {
            draw.pier(land, &section(cx, mid, cz, p.rx, p.rz), true);
        }
    }
    fn bands(&self, land: &dyn Land, u: i32, v: i32, low: bool) -> [Vec<Rc<Ribbons>>; 2] {
        let (mut roads, mut yards) = (vec![], vec![]);
        let mut keep: Map<Tile, RoadCell> = Map::new();
        let reach = corridor_reach(low);
        for i in u - reach..=u + reach {
            for j in v - reach..=v + reach {
                let r = (i - u).abs().max((j - v).abs());
                if r <= 2 {
                    continue;
                }
                let layers = if r <= if low { 4 } else { 6 } {
                    3
                } else if r <= if low { 6 } else { 9 } {
                    2
                } else {
                    1
                };
                let draw_yards = r <= if low { 7 } else { 10 };
                let cell = self.cell(land, i, j, layers, draw_yards);
                roads.extend(cell.road[..layers].iter().cloned());
                if draw_yards {
                    yards.extend(cell.yard.clone());
                }
                keep.set((i, j), cell);
            }
        }
        *self.cache.borrow_mut() = keep;
        [roads, yards]
    }
}

/// The optional arguments at the end of the web's `update`.
#[derive(Clone, Copy, Debug)]
pub struct CorridorView {
    pub extent: Option<Extent>,
    pub distance: Option<f64>,
    pub bridge_models: bool,
}
pub struct FarCorridor {
    pub material: Material,
    light: Uniform,
    street: Layer,
    yard: Layer,
    track: Layer,
    streets: Streets,
    rail: RailStrip,
    tile: Cell<Option<(i32, i32, bool)>>,
    line: Cell<Option<(Extent, bool, u32)>>,
    /// SeoulLand owns this object, so the way back is weak.
    land: Weak<dyn Land>,
}
impl FarCorridor {
    pub fn new(scene: &Object3D, c: &Rc<Course>, land: &Weak<dyn Land>, roads: &Roads, grade: &Rc<RoadGrade>) -> Self {
        let material = T::MeshBasicMaterial(|m| m.side = T::Side::Double);
        let light = Uniform::new(1.);
        let layer = |name: &str| Layer::new(scene, &material, name);
        let (street, yard, track) = (layer("Distant streets"), layer("Distant sidings"), layer("Distant track"));
        material.set_program_key("seoul-distant-corridor");
        let lamp = light.clone();
        material.on_before_compile(move |shader| {
            shader.set_uniform("corridorLight", &lamp);
            shader.vertex_shader = "attribute vec4 sectionData; varying vec4 corridor;\n".to_string()
                + &shader.vertex_shader.replacen(
                    "#include <begin_vertex>",
                    "#include <begin_vertex>\ncorridor=sectionData;",
                    1,
                );
            let fog = CORRIDOR_FOG[0].to_string() + SKYLINE_FOG + CORRIDOR_FOG[1];
            shader.fragment_shader = "uniform float corridorLight; varying vec4 corridor;\n".to_string()
                + &shader
                    .fragment_shader
                    .replacen("#include <map_fragment>", &format!("{{{PAINT}}}"), 1)
                    .replacen("#include <fog_fragment>", &fog, 1);
        });
        let streets =
            Streets { c: c.clone(), roads: roads.clone(), grade: grade.clone(), cache: RefCell::default() };
        Self {
            material,
            light,
            street,
            yard,
            track,
            streets,
            rail: RailStrip::new(c),
            tile: Cell::default(),
            line: Cell::default(),
            land: land.clone(),
        }
    }
    /// The web's `distance` defaults to none and `bridge_models` to `roads`.
    pub fn update(&self, x: f64, z: f64, active: bool, roads: bool, low: bool, mode: LightMode, view: CorridorView) {
        self.light.set(match mode {
            LightMode::Night => 0.18,
            LightMode::Dusk => 0.55,
            _ => 1.,
        });
        if active {
            let land = self.land.upgrade().expect("the land outlives its corridor");
            let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
            if self.tile.get() != Some((i, j, low)) {
                let [roads, yards] = self.streets.bands(&*land, i, j, low);
                self.street.upload(&roads);
                self.yard.upload(&yards);
                self.tile.set(Some((i, j, low)));
            }
            let generation = self.rail.select_bridges(view.distance, view.bridge_models);
            if let Some(extent) = view.extent {
                let line = (extent, low, generation);
                if self.line.get() != Some(line) {
                    self.track.upload(&self.rail.bands(&*land, extent, low));
                    self.line.set(Some(line));
                }
            }
        }
        self.street.show(active && roads);
        self.yard.show(active);
        self.track.show(active && view.extent.is_some());
    }
    pub fn dispose(&self) {
        self.street.dispose();
        self.yard.dispose();
        self.track.dispose();
        self.material.dispose();
    }
}
