//! `src/scene/powerlines.ts`.
use super::clearance::Clearance;
use super::geometry::Batch;
use super::land::Land;
use crate::course::Course;
use crate::js;
use crate::geom::{CylinderGeometry, Geometry, Matrix4, Vector3, v3};
use crate::material::{KeyMap, Mat, Surfaces};
use crate::model::{Model, ModelId, SceneSink};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock};

// See scripts/seoul/powerlines.py. Only type 0 poles are inferred from roads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Support(pub f64, pub f64, pub f64, pub f64, pub f64, pub f64);
impl Support {
    fn x(&self) -> f64 {
        self.0
    }
    fn z(&self) -> f64 {
        self.1
    }
    fn heading(&self) -> f64 {
        self.2
    }
    fn kind(&self) -> f64 {
        self.3
    }
    /// Decimetres.
    fn height(&self) -> f64 {
        self.4
    }
    fn circuits(&self) -> f64 {
        self.5
    }
}
type Span = (usize, usize);
#[derive(Debug, Default)]
pub struct Cell {
    pub supports: Vec<usize>,
    pub spans: Vec<Span>,
}
#[derive(Debug, Default)]
pub struct Data {
    pub nodes: Vec<Support>,
    pub grids: [KeyMap<i64, Cell>; 2],
}
pub fn key(i: f64, j: f64) -> i64 {
    (i * 8192. + j) as i64
}
/// A number and the index after it. Up to 15 digits over a power of ten
/// round once, in the division, so the result is the one of `JSON.parse`.
fn decimal(bytes: &[u8], mut i: usize) -> Option<(f64, usize)> {
    let negative = bytes[i] == b'-';
    i += usize::from(negative);
    let (mut digits, mut count, mut places) = (0u64, 0, None);
    while let Some(b @ (b'0'..=b'9' | b'.')) = bytes.get(i) {
        if *b == b'.' {
            places = Some(0);
        } else {
            digits = digits * 10 + u64::from(b - b'0');
            count += 1;
            places = places.map(|n| n + 1);
            if count > 15 {
                return None;
            }
        }
        i += 1;
    }
    const TEN: [f64; 16] = [1., 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15];
    let value = digits as f64 / TEN[places.unwrap_or(0)];
    (count > 0).then_some((if negative { -value } else { value }, i))
}
impl Data {
    /// The text of `seoul-power.bin` once unzipped: `[nodes, spans]`, two
    /// lists of rows of short decimal numbers. None if it is anything else.
    pub fn read(text: &str) -> Option<Self> {
        let (mut nodes, mut spans) = (vec![], vec![]);
        let mut row = ([0.; 6], 0);
        // Which list is open and how many brackets are.
        let (mut list, mut depth) = (0, 0);
        let bytes = text.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            match bytes[i] {
                b'[' => depth += 1,
                b']' => {
                    match (depth, list, row.1) {
                        (3, 0, 6) => {
                            let [x, z, heading, kind, height, circuits] = row.0;
                            nodes.push(Support(x, z, heading, kind, height, circuits));
                        }
                        (3, 1, 2) => spans.push((row.0[0] as usize, row.0[1] as usize)),
                        (2, ..) => list += 1,
                        (1, 2, 0) => {}
                        _ => return None,
                    }
                    row.1 = 0;
                    depth -= 1;
                }
                b',' | b' ' | b'\n' => {}
                b'-' | b'0'..=b'9' => {
                    let (value, end) = decimal(bytes, i)?;
                    *row.0.get_mut(row.1)? = value;
                    row.1 += 1;
                    i = end;
                    continue;
                }
                _ => return None,
            }
            i += 1;
        }
        let known = |s: &Span| s.0 < nodes.len() && s.1 < nodes.len();
        (list == 2 && depth == 0 && spans.iter().all(known)).then(|| Self::index(nodes, &spans))
    }
    pub fn index(nodes: Vec<Support>, spans: &[Span]) -> Self {
        let mut grids = [KeyMap::default(), KeyMap::default()];
        fn cell(grids: &mut [KeyMap<i64, Cell>; 2], x: f64, z: f64, kind: f64) -> &mut Cell {
            grids[usize::from(kind >= 2.)].entry(key(js::floor(x / 250.), js::floor(z / 250.))).or_default()
        }
        for (i, p) in nodes.iter().enumerate() {
            cell(&mut grids, p.x(), p.z(), p.kind()).supports.push(i);
        }
        for &(i, j) in spans {
            let (a, b) = (&nodes[i], &nodes[j]);
            let (x, z) = ((a.x() + b.x()) / 2., (a.z() + b.z()) / 2.);
            cell(&mut grids, x, z, js::max(a.kind(), b.kind())).spans.push((i, j));
        }
        Self { nodes, grids }
    }
}

const STEEL: u32 = 0x777975;
const EDGE: u32 = 0x858880;
const CONCRETE: u32 = 0xaaa69b;
const CAP: u32 = 0xb6bab9;
const INSULATOR: u32 = 0x655745;
struct Shapes {
    tapered: Arc<Geometry>,
    cylinder: Arc<Geometry>,
    stripes: Arc<Geometry>,
}
static SHAPES: LazyLock<Shapes> = LazyLock::new(|| {
    let share = |g: Geometry| Arc::new(g.bound());
    Shapes {
        tapered: share(CylinderGeometry(&[0.112, 0.198, 1., 9.])),
        cylinder: share(CylinderGeometry(&[1., 1., 1., 10.])),
        stripes: share(stripes()),
    }
});
// Half-wrap roadside reflectors, with the two diagonal stripes in one instance.
// https://www.hankyung.com/article/202304030523Y
fn stripes() -> Geometry {
    let mut g = CylinderGeometry(&[0.196, 0.196, 0.46, 12., 3., 1., -js::PI / 2., js::PI]);
    // Omit the middle row of faces, leaving the black backing visible.
    let y = |i: u32| g.vertices[i as usize].position[1] as f64;
    g.indices = g.indices.chunks(3).filter(|t| js::abs(y(t[0]) + y(t[1]) + y(t[2])) > 0.2).flatten().copied().collect();
    for v in &mut g.vertices {
        v.position[1] = (v.position[1] as f64 + v.position[0] as f64 * 0.86) as f32;
    }
    g
}
fn shaped(b: &Batch, point: Vector3, r: f64, height: f64, color: u32, shape: &Arc<Geometry>) {
    let matrix = *Matrix4::new().make_scale(r, height, r).set_position(point.x, point.y, point.z);
    b.add(shape, Mat::BASE, &matrix, color);
}
fn circle(b: &Batch, point: Vector3, r: f64, height: f64, color: u32) {
    shaped(b, point, r, height, color, &SHAPES.cylinder);
}

/// Places a point `q` metres across, `h` of the height up and `s` along.
#[derive(Clone, Copy)]
struct Local {
    x: f64,
    y: f64,
    z: f64,
    dx: f64,
    dz: f64,
    height: f64,
}
impl Local {
    fn new(p: &Support, land: &dyn Land) -> Self {
        let (x, z) = (p.x(), p.z());
        let y = land.ground(x, z);
        let (dx, dz) = (js::cos(p.heading() * 0.001), js::sin(p.heading() * 0.001));
        Self { x, y, z, dx, dz, height: p.height() }
    }
    fn at3(&self, q: f64, h: f64, s: f64) -> Vector3 {
        v3(
            self.x + self.dx * s - self.dz * q,
            self.y + h * self.height * 0.1,
            self.z + self.dz * s + self.dx * q,
        )
    }
    fn at(&self, q: f64, h: f64) -> Vector3 {
        self.at3(q, h, 0.)
    }
}

// Crossarm profile and bracing reference. Four-circuit silhouette at Sampyeong-ri
// https://www.ohmynews.com/NWS_Web/View/img_pg.aspx?CNTN_CD=IE002262110
// https://www.thebell.co.kr/front/newsview.asp?code=0401&key=202509170918408480107778
// https://www.youtube.com/watch?v=7Wf_mAEagv8&t=408s
fn levels(p: &Support) -> &'static [f64] {
    if p.circuits() >= 4. { &[0.49, 0.577, 0.664, 0.751, 0.838, 0.925] } else { &[0.566, 0.728, 0.89] }
}
fn width(p: &Support, j: usize) -> f64 {
    p.height()
        * 0.1
        * if p.circuits() >= 4. {
            [0.117, 0.128, 0.117, 0.102, 0.113, 0.102][j]
        } else if j % 2 != 0 {
            0.171
        } else {
            0.147
        }
}
/// Height of an arm at the tower body, as a share of the tower.
fn arm(p: &Support) -> f64 {
    if p.circuits() >= 4. { 0.039 } else { 0.062 }
}
const SIDES: [f64; 2] = [-1., 1.];
fn lattice(batch: &Batch, p: &Support, at: &Local, land: &dyn Land) {
    let h = p.height() * 0.1;
    let rod = |batch: &Batch, a: Vector3, b: Vector3, r: f64, c: u32| batch.rod(Mat::BASE, a, b, r * 0.5, c, r);
    let taper = if p.circuits() >= 4. { 0.072 } else { 0.089 };
    let r = |y: f64| h * (0.025 + taper * js::max(0., 1. - y / 0.65));
    let corner = |u: f64, v: f64, y: f64| at.at3(r(y) * u, y, r(y) * v);
    let bands = [0., 0.09, 0.18, 0.26, 0.34, 0.416, 0.49, 0.57, 0.65, 0.731, 0.814, 0.891, 0.954, 1.];
    for i in 1..bands.len() {
        let (y, z) = (bands[i - 1], bands[i]);
        for s in SIDES {
            for t in SIDES {
                let (a, b) = (corner(s, t, y), corner(s, t, z));
                rod(batch, a, b, 0.176, EDGE);
                if i == 1 {
                    // The four foundations may be several metres apart in elevation.
                    let floor = land.ground(a.x, a.z);
                    let (top, bottom) = (js::max(floor + 0.46, a.y + 0.45), js::min(floor - 0.9, a.y - 0.12));
                    circle(batch, v3(a.x, (top + bottom) / 2., a.z), 0.59, top - bottom, CONCRETE);
                }
                // Each corner owns the two diagonal members that rise toward
                // its neighbours. Top ties are shared by the adjacent panels.
                for (u, v) in [(s, -t), (-s, t)] {
                    rod(batch, a, corner(u, v, z), 0.085, STEEL);
                    if s + t > u + v {
                        rod(batch, b, corner(u, v, z), 0.102, STEEL);
                    }
                }
            }
        }
    }
    for (j, &y) in levels(p).iter().enumerate() {
        for s in SIDES {
            let (q, d) = (s * width(p, j), arm(p));
            let tip = at.at(q, y);
            for t in SIDES {
                rod(batch, corner(s, t, y), tip, 0.124, EDGE);
                rod(batch, corner(s, t, y + d), tip, 0.101, STEEL);
            }
            let mid = at.at((q + r(y) * s) * 0.5, y);
            rod(batch, at.at(q * 0.77, y + d * 0.3), mid, 0.091, STEEL);
            rod(batch, mid, at.at(s * r(y), y + d), 0.078, STEEL);
            let drop = h * d * 0.84;
            circle(batch, at.at(q, y - d * 0.42), 0.118, drop, INSULATOR);
            for i in 0..4 {
                circle(batch, at.at(q, y - (i as f64 + 0.5) * d * 0.21), 0.159, 0.13, 0x889d90);
            }
        }
    }
    for s in SIDES {
        let peak = at.at(s * h * 0.079, 1.);
        for t in SIDES {
            rod(batch, corner(s, t, 1.), peak, 0.109, STEEL);
            rod(batch, corner(s, t, 0.927), peak, 0.098, STEEL);
        }
    }
}

// Street-side references for the transformer connections, telecom enclosures
// and loops. The equipment mix and dimensions are illustrative.
// https://news.nate.com/view/20180302n01573
// https://unsplash.com/photos/cTKLYZ2nCbg
// https://kidd.co.kr/news/188159 and https://unsplash.com/photos/Vmm26ZxgQas
const CENTER_PHASE: f64 = -0.25;
const PHASES: [f64; 3] = [-1., CENTER_PHASE, 1.];
const JACKET: u32 = 0x27282a;
fn distribution(batch: &Batch, p: &Support, at: &Local) {
    let h = p.height() * 0.1;
    let rod = |batch: &Batch, a: Vector3, b: Vector3, w: f64, color: u32| batch.rod(Mat::BASE, a, b, w * 0.5, color, w);
    let kind = js::abs(js::round(p.x() * 67. + p.z() * 123.));
    let side = if kind % 2. != 0. { 1. } else { -1. };
    let yaw = -p.heading() * 0.001;
    let block = |batch: &Batch, v: Vector3, l: f64, height: f64, w: f64, color: u32| {
        batch.block(Mat::BASE, v.x, v.y, v.z, l, height, w, color, yaw)
    };
    shaped(batch, at.at(0., 0.46), 1., h * 1.08, CONCRETE, &SHAPES.tapered);
    for (y, r) in [(0.97, 0.14), (0.78, 0.157), (0.61, 0.166), (0.51, 0.171)] {
        circle(batch, at.at(0., y), r, 0.087, STEEL);
    }
    if kind % 3. != 0. {
        let center = at.at(0., 1.36 / h);
        circle(batch, center, 0.193, 0.88, JACKET);
        let turn = yaw + if side < 0. { js::PI } else { 0. };
        let matrix = *Matrix4::new().make_rotation_y(turn).set_position(center.x, center.y, center.z);
        batch.add(&SHAPES.stripes, Mat::BASE, &matrix, 0xf3b523);
    }
    block(batch, at.at(0.185 * side, 2.55 / h), 0.17, 0.31, 0.024, 0xe4e4de);
    block(batch, at.at(0.199 * side, 2.63 / h), 0.155, 0.057, 0.014, 0x286596);
    rod(batch, at.at(-1.15, 0.96), at.at(1.15, 0.96), 0.109, STEEL);
    for s in SIDES {
        rod(batch, at.at(s * 0.86, 0.96), at.at(0., 0.885), 0.065, STEEL);
        rod(batch, at.at(0., 0.58), at.at(s * 0.38, 0.58), 0.068, STEEL);
    }
    for q in PHASES {
        circle(batch, at.at(q, 0.975), 0.067, 0.32, INSULATOR);
        circle(batch, at.at(q, 0.984), 0.086, 0.077, CAP);
    }
    if kind % 4. == 1. {
        // A service enclosure under the messenger with a slack loop and downlead.
        block(batch, at.at(0.28, 0.533), 0.38, 0.47, 0.24, 0xb3b7b3);
        block(batch, at.at(0.284, 0.553), 0.4, 0.045, 0.26, STEEL);
        rod(batch, at.at(0.32, 0.578), at.at(0.32, 0.55), 0.052, JACKET);
        rod(batch, at.at(0.32, 0.515), at.at(0.182, 0.496), 0.037, JACKET);
        rod(batch, at.at(0.182, 0.496), at.at(0.196, 0.014), 0.037, JACKET);
        let coil = |i: i32| {
            let angle = i as f64 * js::PI / 5.;
            at.at3(0.32, 0.552 + 0.304 * js::cos(angle) / h, 0.42 + 0.304 * js::sin(angle))
        };
        for i in 0..10 {
            rod(batch, coil(i), coil(i + 1), 0.039, JACKET);
        }
    }
    if kind % 5. == 1. {
        for s in SIDES {
            let q = 0.485 * s;
            circle(batch, at.at(q, 0.749), 0.277, 0.798, CAP);
            for y in [0.718, 0.752, 0.781] {
                circle(batch, at.at(q, y), 0.295, 0.058, STEEL);
            }
            circle(batch, at.at(q, 0.797), 0.056, 0.26, INSULATOR);
            rod(batch, at.at(s, 0.992), at.at3(s * 0.82, 0.91, 0.21), 0.026, JACKET);
            rod(batch, at.at3(s * 0.82, 0.91, 0.21), at.at(q, 0.806), 0.026, JACKET);
            rod(batch, at.at(0., 0.74), at.at(q, 0.74), 0.182, STEEL);
            let bends = [
                at.at(q, 0.806), at.at(q * 1.57, 0.813), at.at(q * 1.86, 0.783),
                at.at(q * 2., 0.704), at.at(q * 1.32, 0.656), at.at(0., 0.647),
            ];
            for pair in bends.windows(2) {
                rod(batch, pair[0], pair[1], 0.029, 0x292927);
            }
        }
    }
}

pub fn power_sag(distance: f64, high: bool) -> f64 {
    js::min(if high { 12.5 } else { 1.25 }, distance * if high { 0.027 } else { 0.016 })
}
fn lowest(p: &Support) -> f64 {
    levels(p)[0] - arm(p) * 0.84
}
fn cables(batch: &Batch, a: &Support, b: &Support, start: &Local, end: &Local, clearance: &Clearance, land: &dyn Land) {
    let length = js::hypot(&[a.x() - b.x(), a.z() - b.z()]);
    let high = a.kind() >= 2. && b.kind() >= 2.;
    let bundle = a.kind() >= 3. && b.kind() >= 3.;
    let count = if high { js::max(6., js::ceil(length / 37.)) } else { 4. };
    let mut sag = power_sag(length, high);
    let angle = -js::atan2(b.x() - a.x(), b.z() - a.z());
    if high {
        // Check short sections separately so an elevated crossing constrains sag
        // only at its own position on the span. Include the outer conductors.
        let (first, last) = (start.at(0., lowest(a)), end.at(0., lowest(b)));
        let w = js::max(a.height(), b.height()) * 0.035 + 1.;
        let section = length / count;
        let mut i = 0.;
        while i < count {
            let t = (i + 0.5) / count;
            let (x, z) = (a.x() + (b.x() - a.x()) * t, a.z() + (b.z() - a.z()) * t);
            let floor = js::max(land.ground(x, z) + 4., clearance.floor(x, z, w, section, angle) + 3.5);
            let margin = first.y + (last.y - first.y) * t
                - js::abs(last.y - first.y) / (2. * count)
                - floor
                - if bundle { 0.38 } else { 0. };
            if margin < 0. {
                return;
            }
            let peak = js::max(i / count, js::min(0.5, (i + 1.) / count));
            sag = js::min(sag, margin / (4. * peak * (1. - peak)));
            i += 1.;
        }
    } else {
        let (x, z) = ((a.x() + b.x()) / 2., (a.z() + b.z()) / 2.);
        if clearance.floor(x, z, 3.1, length, angle) != f64::NEG_INFINITY || land.on_track(x, z, 3.1, length, angle) {
            return;
        }
    }
    let flip = if js::cos((a.heading() - b.heading()) * 0.001) < 0. { -1. } else { 1. };
    let wire = |batch: &Batch, first: Vector3, last: Vector3, w: f64, dip: f64| {
        let (mut current, mut previous) = (Vector3::default(), first);
        let mut i = 1.;
        while i <= count {
            let t = i / count;
            current.lerp_vectors(first, last, t);
            current.y -= 4. * t * (1. - t) * sag * dip;
            batch.rod(Mat::BASE, previous, current, w * 0.5, 0x343637, w);
            previous = current;
            i += 1.;
        }
    };
    if !high {
        for q in PHASES {
            let far = if q == CENTER_PHASE { q } else { q * flip };
            wire(batch, start.at(q, 0.992), end.at(far, 0.992), 0.029, 1.);
        }
        for s in SIDES {
            let (w, dip) = if s == 1. { (0.068, 1.23) } else { (0.041, 0.81) };
            wire(batch, start.at(s * 0.32, 0.578), end.at(s * 0.32 * flip, 0.578), w, dip);
        }
        wire(batch, start.at(0., 0.652), end.at(0., 0.652), 0.043, 0.87);
        return;
    }
    for s in SIDES {
        let (levels_a, levels_b) = (levels(a), levels(b));
        for j in 0..levels_a.len().min(levels_b.len()) {
            let p = start.at(s * width(a, j), levels_a[j] - arm(a) * 0.84);
            let q = end.at(s * flip * width(b, j), levels_b[j] - arm(b) * 0.84);
            // Two visible strands stand in for a bundle on larger towers.
            if bundle {
                let (pa, qa) = (v3(p.x, p.y - 0.38, p.z), v3(q.x, q.y - 0.38, q.z));
                wire(batch, p, q, 0.057, 1.);
                wire(batch, pa, qa, 0.057, 1.);
                for (u, v) in [(p, pa), (q, qa)] {
                    batch.rod(Mat::BASE, u, v, 0.04, STEEL, 0.08);
                }
            } else {
                wire(batch, p, q, 0.071, 1.);
            }
        }
        let (p, q) = (start.at(s * a.height() * 0.0079, 1.), end.at(s * flip * b.height() * 0.0079, 1.));
        wire(batch, p, q, 0.047, 0.77);
    }
}

fn valid(p: &Support, land: &dyn Land, clearance: &Clearance) -> bool {
    let (x, z, kind) = (p.x(), p.z(), p.kind());
    if kind < 2. && land.water(x, z) {
        return false;
    }
    let width = if kind < 2. { 3.2 } else { p.height() * 0.023 };
    clearance.floor(x, z, width, width, 0.) == f64::NEG_INFINITY && !land.on_track(x, z, width, width, 0.)
}
/// What a tile is built from. Shared by the threads that build them.
#[derive(Clone, Copy)]
pub struct Site<'a> {
    pub course: &'a Arc<Course>,
    pub kit: &'a Arc<Surfaces>,
    pub land: &'a dyn Land,
    pub clearance: &'a Clearance,
}
/// The poles or towers of one 250 m cell and the spans centred in it.
pub fn build(site: Site, nodes: &[Support], block: &Cell, high: bool) -> Model {
    let Site { land, clearance, .. } = site;
    let b = Batch::new(site.course, site.kit, if high { "Transmission towers" } else { "Street distribution lines" });
    for &i in &block.supports {
        let p = &nodes[i];
        if !valid(p, land, clearance) {
            continue;
        }
        let at = Local::new(p, land);
        if high {
            lattice(&b, p, &at, land);
        } else {
            distribution(&b, p, &at);
        }
    }
    for &(i, j) in &block.spans {
        let (a, d) = (&nodes[i], &nodes[j]);
        if !valid(a, land, clearance) || !valid(d, land, clearance) {
            continue;
        }
        cables(&b, a, d, &Local::new(a, land), &Local::new(d, land), clearance, land);
    }
    let mut model = b.finish();
    for draw in &mut model.draws {
        draw.cast_shadow = false;
        draw.receive_shadow = false;
    }
    model
}

/// Streams the poles and towers around the train into the scene.
pub struct PowerLines {
    data: Arc<Data>,
    last: Option<(i64, bool)>,
    tiles: HashMap<i64, ModelId>,
}
impl PowerLines {
    pub fn new(data: Arc<Data>) -> Self {
        Self { data, last: None, tiles: HashMap::new() }
    }
    pub fn update(&mut self, x: f64, z: f64, active: bool, site: Site, scene: &mut dyn SceneSink) {
        let (u, v) = (js::floor(x / 250.), js::floor(z / 250.));
        let token = (key(u, v), active);
        if self.last == Some(token) {
            return;
        }
        self.last = Some(token);
        for &id in self.tiles.values() {
            scene.set_node_visible(id, 0, active);
        }
        if !active {
            return;
        }
        let mut keep = HashSet::new();
        for (index, grid) in self.data.grids.iter().enumerate() {
            let radius = if index == 1 { 6 } else { 1 };
            for i in -radius..=radius {
                for j in -radius..=radius {
                    let k = key(u + i as f64, v + j as f64);
                    let Some(tile) = grid.get(&k) else { continue };
                    let id = k * 2 + index as i64;
                    keep.insert(id);
                    self.tiles.entry(id).or_insert_with(|| scene.insert(build(site, &self.data.nodes, tile, index == 1)));
                }
            }
        }
        self.tiles.retain(|id, model| {
            let stays = keep.contains(id);
            if !stays {
                scene.remove(*model);
            }
            stays
        });
    }
    pub fn dispose(&mut self, scene: &mut dyn SceneSink) {
        for (_, model) in self.tiles.drain() {
            scene.remove(model);
        }
        self.last = None;
    }
}

#[cfg(test)]
mod tests {
    use super::super::land::Surface;
    use super::*;
    use crate::model::{Instance, Model};
    use crate::oracle::{Value, check, course, model};

    /// The slope of cases/scene/powerlines.mjs.
    struct Slope;
    impl Surface for Slope {
        fn ground(&self, x: f64, z: f64) -> f64 {
            0.054 * x + 0.017 * z + 3. * js::sin(x * 0.01)
        }
    }
    impl Land for Slope {
        fn water(&self, x: f64, z: f64) -> bool {
            (js::floor(x / 90.) + js::floor(z / 70.)) % 11. == 0.
        }
        fn on_track(&self, x: f64, _z: f64, w: f64, _l: f64, angle: f64) -> bool {
            js::abs(x % 400.) < 6. + w * 0.1 + angle * 0.01
        }
    }
    fn text() -> String {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../public/data/seoul-power.bin");
        std::io::read_to_string(flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap())).unwrap()
    }
    fn data() -> Data {
        Data::read(&text()).unwrap()
    }
    #[test]
    fn numbers_read_like_json() {
        let text = text();
        let (nodes, spans): (Vec<[f64; 6]>, Vec<Span>) = serde_json::from_str(&text).unwrap();
        let data = Data::read(&text).unwrap();
        assert_eq!(nodes.len(), data.nodes.len());
        for (a, p) in nodes.iter().zip(&data.nodes) {
            assert_eq!(a.map(f64::to_bits), [p.0, p.1, p.2, p.3, p.4, p.5].map(f64::to_bits));
        }
        let mut read: Vec<Span> = data.grids.iter().flat_map(|g| g.values()).flat_map(|c| c.spans.clone()).collect();
        let mut spans = spans;
        read.sort();
        spans.sort();
        assert_eq!(read, spans);
        for bad in ["", "[[],[]", "[[[1,2]],[]]", "[[[1,2,3,4,5,6]],[[0,1]]]", "[[],[],[[1,2]]]", "[[[1e3,2,3,4,5,6]],[]]"] {
            assert!(Data::read(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn same_as_web() {
        let (kit, data) = (Surfaces::open(), data());
        check("scene/powerlines", |case, input| {
            if case == "sag" {
                return [(40., false), (400., false), (300., true), (900., true)].map(|(d, high)| power_sag(d, high)).into();
            }
            let course = course(input);
            let clearance = Clearance::new(&course);
            let site = Site { course: &course, kit: &kit, land: &Slope, clearance: &clearance };
            let high = input["high"].bool();
            let grid = &data.grids[usize::from(high)];
            let tiles = input["cells"].nums().into_iter();
            Value::List(tiles.map(|k| model(&build(site, &data.nodes, &grid[&(k as i64)], high), &kit)).collect())
        });
    }

    #[derive(Default)]
    struct Shown(HashMap<u64, bool>, u64);
    impl SceneSink for Shown {
        fn insert(&mut self, _: Model) -> ModelId {
            self.1 += 1;
            self.0.insert(self.1, true);
            ModelId(self.1)
        }
        fn remove(&mut self, id: ModelId) {
            assert!(self.0.remove(&id.0).is_some());
        }
        fn set_node_visible(&mut self, id: ModelId, _: usize, visible: bool) {
            self.0.insert(id.0, visible);
        }
        fn set_transform(&mut self, _: ModelId, _: usize, _: &Matrix4) {}
        fn set_draw_visible(&mut self, _: ModelId, _: usize, _: bool) {}
        fn write_instances(&mut self, _: ModelId, _: usize, _: usize, _: &[Instance]) {}
        fn set_instance_count(&mut self, _: ModelId, _: usize, _: usize) {}
        fn write_morph_weights(&mut self, _: ModelId, _: usize, _: &[f32]) {}
        fn write_texture(&mut self, _: u64, _: [u32; 4], _: &[u8]) {}
    }
    #[test]
    fn tiles_follow_the_train() {
        let kit = Surfaces::open();
        let course = course(&crate::oracle::web("scene/powerlines")["street"]["input"]);
        let clearance = Clearance::default();
        let site = Site { course: &course, kit: &kit, land: &Slope, clearance: &clearance };
        let (mut lines, mut scene) = (PowerLines::new(Arc::new(data())), Shown::default());
        let p = course.frame(course.length / 2.);
        lines.update(p.x, p.z, true, site, &mut scene);
        let (first, made) = (scene.0.len(), scene.1);
        assert!(first > 0);
        // Nothing is rebuilt within the cell, hidden or shown again.
        lines.update(p.x, p.z, true, site, &mut scene);
        lines.update(p.x, p.z, false, site, &mut scene);
        assert!(scene.0.values().all(|shown| !shown));
        lines.update(p.x, p.z, true, site, &mut scene);
        assert!(scene.0.values().all(|shown| *shown) && scene.1 == made);
        lines.update(p.x + 250., p.z, true, site, &mut scene);
        assert!(scene.1 > made && scene.0.len() == lines.tiles.len());
        lines.dispose(&mut scene);
        assert!(scene.0.is_empty());
    }
}
