//! src/scene/solids.ts and shells.ts: triangles of the scenery around one
//! place, to stand on and to bump into. They are the ones on screen, so a
//! stair or a doorway needs no second model.
use crate::geom::{Geometry, Matrix4, Sphere};
use crate::js;
use crate::material::{Mat, mat};
use crate::model::{Instance, Model, Shape, Topology};
use std::sync::Arc;

/// Painted light and leaves. Nobody stands on them.
const AIRY: [Mat; 13] = [
    super::flora::WEEDS,
    mat("reflection"),
    mat("shadow"),
    mat("Grove shade"),
    mat("Seoul contact"),
    mat("Seoul foliage"),
    super::avenue_trees::LEAVES,
    super::avenue_trees::TWIGS,
    super::avenue_trees::NEEDLES,
    mat("gate-arm"),
    mat("glint"),
    mat("Floor mirror"),
    // The glow of the lamps on the pavement.
    mat("Street lighting"),
];

#[derive(Clone, Debug)]
enum Places {
    World,
    One(Box<Matrix4>),
    /// The first three rows of the columns of each matrix.
    Many(Arc<[[[f32; 3]; 4]]>),
}
/// One mesh and where its copies stand.
#[derive(Clone, Debug)]
pub struct Shell {
    geometry: Arc<Geometry>,
    places: Places,
    sphere: Sphere,
}
/// The meshes of a finished model that bear or stop a person.
pub fn shells(model: &Model) -> Vec<Shell> {
    let mut out = vec![];
    for d in &model.draws {
        let Shape::Standard(geometry) = &d.shape else { continue };
        // The groups of a mesh share its geometry.
        let airy = AIRY.contains(&d.material) || super::clipped_leaves::ALL.contains(&d.material);
        if d.topology != Topology::Triangles || d.group.is_some_and(|g| g > 0) || airy {
            continue;
        }
        let world = model.world(d.node);
        let still = world == Matrix4::new();
        let places = if d.instances.is_empty() {
            if still { Places::World } else { Places::One(Box::new(world)) }
        } else {
            let place = |i: &Instance| {
                if still { i.columns } else { Instance::new(&*Matrix4::new().multiply_matrices(world, i.matrix()), [0.; 3]).columns }
            };
            Places::Many(d.instances.iter().map(place).collect())
        };
        out.push(Shell { geometry: geometry.clone(), places, sphere: geometry.sphere.unwrap_or_else(|| geometry.bounding_sphere()) });
    }
    out
}

/// Half the side of the square looked after, and how far the eye may move
/// before it is gathered anew.
const REACH: f64 = 6.;
const SLACK: f64 = 3.;
const CELLS: usize = 12;
const BELOW: f64 = 9.;
const ABOVE: f64 = 14.;

type Cells = [Vec<u32>; CELLS * CELLS];
#[derive(Clone, Debug)]
pub struct Solids {
    corners: Vec<[f64; 9]>,
    /// Triangles of each cell: those that bear or cover, and all of them.
    level: Box<Cells>,
    grid: Box<Cells>,
    x: f64,
    y: f64,
    z: f64,
    stamp: Option<u64>,
    /// The search a triangle was last looked at in.
    seen: Vec<u32>,
    search: u32,
}
impl Default for Solids {
    fn default() -> Self {
        let cells = || Box::new(std::array::from_fn(|_| vec![]));
        Self { corners: vec![], level: cells(), grid: cells(), x: f64::INFINITY, y: 0., z: 0., stamp: None, seen: vec![], search: 0 }
    }
}
/// The nearest thing: its distance and the place it touches. Zero distance:
/// the point is inside.
pub type Touch = (f64, f64, f64);

impl Solids {
    pub fn triangles(&self) -> usize {
        self.corners.len()
    }
    /// Whether `gather` has to be called for a person at a place. `stamp`
    /// changes whenever the shells do.
    pub fn stale(&self, x: f64, y: f64, z: f64, stamp: u64) -> bool {
        !(self.stamp == Some(stamp) && (x - self.x).abs() < SLACK && (y - self.y).abs() < SLACK && (z - self.z).abs() < SLACK)
    }
    /// Forget everything, for a new place. `add` the shells afterwards.
    pub fn clear(&mut self, x: f64, y: f64, z: f64, stamp: u64) {
        (self.x, self.y, self.z, self.stamp) = (x, y, z, Some(stamp));
        self.corners.clear();
        self.seen.clear();
        self.search = 0;
        self.grid.iter_mut().chain(self.level.iter_mut()).for_each(Vec::clear);
    }
    fn near(&self, x: f64, y: f64, z: f64, r: f64) -> bool {
        (x - self.x).abs() < REACH + r && (z - self.z).abs() < REACH + r && y + r > self.y - BELOW && y - r < self.y + ABOVE
    }
    pub fn add(&mut self, shell: &Shell) {
        let (g, c, radius) = (&*shell.geometry, shell.sphere.center, shell.sphere.radius);
        match &shell.places {
            Places::World => {
                if self.near(c.x, c.y, c.z, radius) {
                    self.mesh(g, |p| p);
                }
            }
            Places::One(m) => {
                let e = &m.elements;
                self.copy(g, std::array::from_fn(|c| std::array::from_fn(|r| e[c * 4 + r])), [c.x, c.y, c.z, radius]);
            }
            Places::Many(list) => {
                for m in list.iter() {
                    self.copy(g, m.map(|c| c.map(f64::from)), [c.x, c.y, c.z, radius]);
                }
            }
        }
    }
    fn copy(&mut self, g: &Geometry, m: [[f64; 3]; 4], [cx, cy, cz, radius]: [f64; 4]) {
        let [[a, b, c], [d, e, f], [g0, h, i], [u, v, w]] = m;
        let scale = js::max(js::max(a * a + b * b + c * c, d * d + e * e + f * f), g0 * g0 + h * h + i * i).sqrt();
        let to = |[x, y, z]: [f64; 3]| [a * x + d * y + g0 * z + u, b * x + e * y + h * z + v, c * x + f * y + i * z + w];
        let [x, y, z] = to([cx, cy, cz]);
        if self.near(x, y, z, radius * scale) {
            self.mesh(g, to);
        }
    }
    fn mesh(&mut self, g: &Geometry, to: impl Fn([f64; 3]) -> [f64; 3]) {
        let corner = |i: usize| to(g.vertices[i].position.map(f64::from));
        if g.indices.is_empty() {
            for i in (0..g.vertices.len() / 3 * 3).step_by(3) {
                self.triangle([corner(i), corner(i + 1), corner(i + 2)]);
            }
        } else {
            for t in g.indices.chunks_exact(3) {
                self.triangle([corner(t[0] as usize), corner(t[1] as usize), corner(t[2] as usize)]);
            }
        }
    }
    fn triangle(&mut self, [[a, b, c], [d, e, f], [g, h, i]]: [[f64; 3]; 3]) {
        let max = |a, b, c| js::max(js::max(a, b), c);
        let min = |a, b, c| js::min(js::min(a, b), c);
        if max(b, e, h) < self.y - BELOW || min(b, e, h) > self.y + ABOVE {
            return;
        }
        let (left, near, last) = (self.x - REACH, self.z - REACH, CELLS as f64 - 1.);
        let (x0, x1) = (js::max(0., (min(a, d, g) - left).floor()), js::min(last, (max(a, d, g) - left).floor()));
        let (z0, z1) = (js::max(0., (min(c, f, i) - near).floor()), js::min(last, (max(c, f, i) - near).floor()));
        if x0 > x1 || z0 > z1 {
            return;
        }
        let n = self.corners.len() as u32;
        self.corners.push([a, b, c, d, e, f, g, h, i]);
        self.seen.push(0);
        let flat = ((d - a) * (i - c) - (g - a) * (f - c)).abs() >= 1e-6;
        for x in x0 as usize..=x1 as usize {
            for z in z0 as usize..=z1 as usize {
                self.grid[x * CELLS + z].push(n);
                if flat {
                    self.level[x * CELLS + z].push(n);
                }
            }
        }
    }
    fn cell(&self, x: f64, z: f64) -> &[u32] {
        let (u, v) = ((x - self.x + REACH).floor(), (z - self.z + REACH).floor());
        let inside = |v: f64| (0. ..CELLS as f64).contains(&v);
        if inside(u) && inside(v) { &self.level[u as usize * CELLS + v as usize] } else { &[] }
    }
    /// Height of a triangle above a point, or NaN beside it.
    fn rise(&self, n: u32, x: f64, z: f64) -> f64 {
        let t = &self.corners[n as usize];
        let (ax, az, bx, bz, cx, cz) = (t[0] - x, t[2] - z, t[3] - x, t[5] - z, t[6] - x, t[8] - z);
        let (u, v, w) = (bx * cz - cx * bz, cx * az - ax * cz, ax * bz - bx * az);
        let area = u + v + w;
        if area == 0. || area.is_nan() || (if area > 0. { u < 0. || v < 0. || w < 0. } else { u > 0. || v > 0. || w > 0. }) {
            return f64::NAN;
        }
        (u * t[1] + v * t[4] + w * t[7]) / area
    }
    /// The highest surface at a point that is not above `top`.
    pub fn floor(&self, x: f64, z: f64, top: f64) -> f64 {
        let mut best = f64::NEG_INFINITY;
        for &n in self.cell(x, z) {
            let y = self.rise(n, x, z);
            if y <= top && y > best {
                best = y;
            }
        }
        best
    }
    /// The lowest surface at a point that is not below `from`.
    pub fn ceiling(&self, x: f64, z: f64, from: f64) -> f64 {
        let mut best = f64::INFINITY;
        for &n in self.cell(x, z) {
            let y = self.rise(n, x, z);
            if y >= from && y < best {
                best = y;
            }
        }
        best
    }
    /// Every triangle that `touch` would find on its own.
    #[cfg(any(test, feature = "oracle"))]
    pub fn touching(&self, x: f64, z: f64, lo: f64, hi: f64, r: f64) -> Vec<[f64; 9]> {
        let alone = |t: &&[f64; 9]| {
            let mut one = Self::default();
            one.clear(self.x, self.y, self.z, 0);
            one.triangle([[t[0], t[1], t[2]], [t[3], t[4], t[5]], [t[6], t[7], t[8]]]);
            one.touch(x, z, lo, hi, r).is_some()
        };
        self.corners.iter().filter(alone).copied().collect()
    }
    /// The nearest thing between two heights within `r` of a point.
    pub fn touch(&mut self, x: f64, z: f64, lo: f64, hi: f64, r: f64) -> Option<Touch> {
        let mut best = r * r;
        let mut hit = None;
        self.search += 1;
        let cells = |v: f64, middle: f64| {
            let (a, b) = ((v - r - middle + REACH).floor(), (v + r - middle + REACH).floor());
            js::max(0., a) as i64..=js::min(CELLS as f64 - 1., b) as i64
        };
        for u in cells(x, self.x) {
            for v in cells(z, self.z) {
                for &n in &self.grid[u as usize * CELLS + v as usize] {
                    if std::mem::replace(&mut self.seen[n as usize], self.search) == self.search {
                        continue;
                    }
                    let t = &self.corners[n as usize];
                    let (y0, y1, y2) = (t[1], t[4], t[7]);
                    if y0 <= lo && y1 <= lo && y2 <= lo || y0 >= hi && y1 >= hi && y2 >= hi {
                        continue;
                    }
                    let (left, right) = (js::min(js::min(t[0], t[3]), t[6]), js::max(js::max(t[0], t[3]), t[6]));
                    let (far, near) = (js::min(js::min(t[2], t[5]), t[8]), js::max(js::max(t[2], t[5]), t[8]));
                    if left > x + r || right < x - r || far > z + r || near < z - r {
                        continue;
                    }
                    // The part of the triangle between the two heights, seen
                    // from above.
                    let mut poly = [(0., 0.); 9];
                    let mut len = 0;
                    let mut push = |p| {
                        poly[len] = p;
                        len += 1;
                    };
                    for i in [0, 3, 6] {
                        let j = (i + 3) % 9;
                        let (ax, ay, az) = (t[i] - x, t[i + 1], t[i + 2] - z);
                        let (cx, cy, cz) = (t[j] - x, t[j + 1], t[j + 2] - z);
                        if ay >= lo && ay <= hi {
                            push((ax, az));
                        }
                        for y in if ay < cy { [lo, hi] } else { [hi, lo] } {
                            if (ay < y) != (cy < y) {
                                let k = (y - ay) / (cy - ay);
                                push((ax + (cx - ax) * k, az + (cz - az) * k));
                            }
                        }
                    }
                    let poly = &poly[..len];
                    let (mut left, mut right, mut area) = (false, false, 0.);
                    for (i, &(ax, az)) in poly.iter().enumerate() {
                        let to = poly[(i + 1) % len];
                        let (ex, ez) = (to.0 - ax, to.1 - az);
                        let cross = ax * ez - az * ex;
                        area += cross;
                        left |= cross > 0.;
                        right |= cross < 0.;
                        let long = ex * ex + ez * ez;
                        let k = if long > 0. { js::min(1., js::max(0., -(ax * ex + az * ez) / long)) } else { 0. };
                        let (qx, qz) = (ax + ex * k, az + ez * k);
                        let d = qx * qx + qz * qz;
                        if d < best {
                            best = d;
                            hit = Some((qx, qz));
                        }
                    }
                    if f64::abs(area) > 1e-6 && left != right {
                        return Some((0., x, z));
                    }
                }
            }
        }
        hit.map(|(bx, bz)| (best.sqrt(), x + bx, z + bz))
    }
}
