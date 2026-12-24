//! src/scene/wreck-body.ts: bends the sheet metal of a car once, when the
//! blow falls. Long panels are cut into smaller ones first, or a crease could
//! not run through them. A broken car is also parted at a ragged line. Shape
//! and finish stay those of the intact car, so its paint, windows and seats
//! can be recognised in the tear.
use super::derailment::Damage;
use crate::js;
use crate::lines::smoothstep;
use crate::model::{CoachGeometry, CoachVertex};
use crate::train::geometry::sphere;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub length: f64,
    pub width: f64,
    pub height: f64,
}
/// The whole car, or the part in front of the tear, or the one behind it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Whole,
    Front,
    Rear,
}
type P = [f64; 3];

fn mixer(n: i32) -> f64 {
    let mut n = n;
    for _ in 0..2 {
        n = (n ^ (n as u32 >> 16) as i32).wrapping_mul(0x45d9f3b);
    }
    (n ^ (n as u32 >> 16) as i32) as u32 as f64 / 4294967296.
}
fn unit(x: f64) -> f64 {
    js::min(1., js::max(0., x))
}
struct Dent {
    z: f64,
    y: f64,
    side: f64,
    depth: f64,
}
impl Dent {
    fn near(&self, y: f64, z: f64) -> f64 {
        js::exp(-((z - self.z) * (z - self.z) / 1.9 + (y - self.y) * (y - self.y) / 0.9))
    }
}
fn reach(crush: f64) -> f64 {
    1.5 + 2.3 * crush
}

/// Where the metal goes: a point of the intact car to one of the wreck.
pub struct Crumple {
    pub tear: f64,
    pub shape: Shape,
    damage: Damage,
    torn: bool,
    phase: f64,
    dents: Vec<Dent>,
}
impl Crumple {
    pub fn new(shape: Shape, damage: Damage, car: usize, torn: bool) -> Self {
        let car = car as i32;
        let Damage { force, side, .. } = damage;
        let dent = |i: i32| {
            let s = if i % 2 == 1 { -side } else { side };
            Dent {
                z: (mixer(car * 53 + i * 7) - 0.5) * shape.length * 0.82,
                y: 1.25 + 1.3 * mixer(car * 59 + i * 11),
                side: s,
                depth: (0.10 + 0.34 * force) * if s == side { 1. } else { 0.45 },
            }
        };
        Self {
            tear: (mixer(car * 31 + 5) - 0.5) * 1.1,
            shape,
            damage,
            torn,
            phase: mixer(car * 97 + 13) * 6.2,
            dents: if force > 0.2 { (0..4).map(dent).collect() } else { vec![] },
        }
    }
    /// How badly the metal at a point is bent, from 0 to 1.
    pub fn strain(&self, [x, y, z]: P) -> f64 {
        let Damage { front, rear, force, .. } = self.damage;
        let half = self.shape.length / 2.;
        let mut out = front * unit(1. - (z + half) / reach(front));
        out = js::max(out, rear * unit(1. - (half - z) / reach(rear)));
        for dent in &self.dents {
            if x * dent.side > 0. {
                out = js::max(out, 2. * dent.depth * dent.near(y, z));
            }
        }
        if self.torn {
            out = js::max(out, (0.7 + 0.3 * force) * unit(1. - (z - self.tear).abs() / 2.1));
        }
        out
    }
    pub fn place(&self, [x, y, z]: P, part: Part) -> P {
        let Damage { front, rear, short, side, .. } = self.damage;
        let Shape { length, width, height } = self.shape;
        let phase = self.phase;
        let half = length / 2.;
        let skin = smoothstep(0.4, 1.25, y);
        // Creases run across the panels, not along them.
        let a = js::sin(4.1 * z + 1.7 * y + phase) * js::cos(2.9 * y - 1.3 * z + phase * 2.1);
        let b = js::sin(5.3 * y + 2.2 * x + phase * 1.7) * js::cos(3.7 * z + phase);
        let c = js::sin(7.9 * z - 3.1 * y + phase * 0.6);
        let (mut u, mut v, mut w) = (x, y, z);
        for (crush, sign) in [(front, 1.), (rear, -1.)] {
            if crush <= 0.02 {
                continue;
            }
            let t = unit(1. - (half + sign * z) / reach(crush));
            if t == 0. {
                continue;
            }
            let push = (short * 0.5 + 0.62 * crush) * t * t;
            w += sign * push * (0.45 + 0.55 * skin);
            let fold = crush * t * (0.35 + 0.65 * skin);
            u += fold * (0.24 * a + 0.07 * c) - side * 0.2 * crush * t * skin * if sign > 0. { 1. } else { -1. };
            v += fold * (0.19 * b + 0.05 * c) - crush * 0.26 * t * t * skin * (y / height);
            w += fold * 0.15 * b;
        }
        for dent in &self.dents {
            let edge = smoothstep(width / 2. - 0.75, width / 2. - 0.08, x * dent.side);
            if edge != 0. {
                u -= dent.side * edge * dent.depth * dent.near(y, z) * (1. + 0.35 * c);
            }
        }
        if self.torn && part != Part::Whole {
            let q = (z - self.tear).abs();
            let t = unit(1. - q / 1.7);
            if t != 0. {
                let sign = if part == Part::Front { -1. } else { 1. };
                let sheet = js::max(
                    smoothstep(width / 2. - 0.4, width / 2. - 0.05, x.abs()),
                    smoothstep(height - 0.6, height - 0.15, y),
                );
                // Ragged edges, with the outer sheets peeled off the frame.
                let rag = 0.5 * js::sin(6.1 * y + 3.3 * x + phase) + 0.32 * js::sin(13.7 * y - 9.1 * x + phase * 3.);
                w += sign * t * t * (0.42 + 0.55 * rag) * (0.4 + 0.6 * skin);
                u += js::sign(x) * sheet * t * t * t * (0.34 + 0.3 * a);
                v += t * t * (0.13 * b + 0.1 * sheet * a) - t * t * t * 0.22 * smoothstep(height * 0.62, height, y);
            }
        }
        [u, v, w]
    }
}

const CUTS: [f64; 7] = [0.32, 0.68, 1.08, 1.55, 2.1, 2.8, 3.6];
const LEVELS: [f64; 8] = [0.8, 1.25, 1.65, 2.05, 2.45, 2.85, 3.25, 3.6];
const LANES: [f64; 5] = [-1.1, -0.55, 0., 0.55, 1.1];

/// A corner before the metal is bent. The normal and the colour are in the
/// steps of the packed vertex.
#[derive(Clone, Copy)]
struct Corner {
    at: P,
    normal: P,
    tint: P,
    uv: [f64; 2],
    origin: u32,
}
struct Cutter<'a> {
    crumple: &'a Crumple,
    part: Part,
    corners: Vec<Corner>,
    edges: HashMap<(u32, u32), u32>,
    index: Vec<u32>,
    kinds: [(usize, f64, &'a [f64]); 3],
}
/// Convex, with few corners.
type Face = Vec<u32>;
impl Cutter<'_> {
    fn between(&mut self, a: u32, b: u32, t: f64) -> u32 {
        // The neighbour comes along the edge from its other end.
        let next = self.corners.len() as u32;
        let n = *self.edges.entry((a.min(b), a.max(b))).or_insert(next);
        if n == next {
            let (p, q) = (self.corners[a as usize], self.corners[b as usize]);
            let mix = |a: P, b: P| std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t);
            self.corners.push(Corner {
                at: mix(p.at, q.at),
                normal: mix(p.normal, q.normal),
                tint: mix(p.tint, q.tint),
                uv: std::array::from_fn(|k| p.uv[k] + (q.uv[k] - p.uv[k]) * t),
                origin: p.origin,
            });
        }
        n
    }
    /// The least and the greatest distance beyond a plane.
    fn extent(&self, axis: usize, at: f64, face: &Face) -> (f64, f64) {
        face.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
            let h = self.corners[*v as usize].at[axis] - at;
            (js::min(lo, h), js::max(hi, h))
        })
    }
    fn centre(&self, axis: usize, face: &[u32]) -> f64 {
        face.iter().fold(0., |sum, v| sum + self.corners[*v as usize].at[axis]) / face.len() as f64
    }
    /// First across the car, then the large panels where the metal is bent.
    fn cut(&mut self, face: Face, mut kind: usize, mut n: usize) {
        while kind < 3 {
            let (axis, least, list) = self.kinds[kind];
            let (lo, hi) = self.extent(axis, 0., &face);
            let bent = |s: &Self| s.crumple.strain([0, 1, 2].map(|k| s.centre(k, &face))) > 0.1;
            if hi - lo >= least && (kind == 0 || bent(self)) {
                while n < list.len() {
                    let at = list[n];
                    n += 1;
                    let (lo, hi) = self.extent(axis, at, &face);
                    if lo > -0.015 || hi < 0.015 {
                        continue;
                    }
                    let (mut below, mut above) = (Face::new(), Face::new());
                    for k in 0..face.len() {
                        let (a, b) = (face[k], face[(k + 1) % face.len()]);
                        let height = |v: u32| self.corners[v as usize].at[axis] - at;
                        let (u, v) = (height(a), height(b));
                        if u > 0. { above.push(a) } else { below.push(a) }
                        if (u > 0.) != (v > 0.) {
                            let p = self.between(a, b, u / (u - v));
                            below.push(p);
                            above.push(p);
                        }
                    }
                    self.cut(below, kind, n);
                    self.cut(above, kind, n);
                    return;
                }
            }
            kind += 1;
            n = 0;
        }
        if self.part != Part::Whole && (self.part == Part::Front) == (self.centre(2, &face) > self.crumple.tear) {
            return;
        }
        for k in 1..face.len().max(1) - 1 {
            self.index.extend([face[0], face[k], face[k + 1]]);
        }
    }
}

/// `turned`: the geometry faces the back of the car. `glass`: panes shatter.
/// None if nothing of it is on this side of the tear.
pub fn wreck_geometry(source: &CoachGeometry, crumple: &Crumple, part: Part, turned: bool, glass: bool) -> Option<CoachGeometry> {
    let s = if turned { -1. } else { 1. };
    let half = crumple.shape.length / 2.;
    let mut planes = vec![];
    if part != Part::Whole {
        planes.push(crumple.tear);
        planes.extend([0.3, 0.65, 1.1, 1.65].map(|d| crumple.tear + if part == Part::Front { -d } else { d }));
    }
    planes.extend(CUTS.iter().flat_map(|d| [d - half, half - d]));
    planes.extend(js::upto(-half + 4.6, half - 4.5, 1.3));
    let mut c = Cutter {
        crumple,
        part,
        corners: Vec::with_capacity(source.vertices.len() * 2),
        edges: HashMap::new(),
        index: Vec::with_capacity(source.indices.len() * 2),
        kinds: [(2, 0.03, &planes), (1, 0.6, &LEVELS), (0, 0.8, &LANES)],
    };
    // Vertices are taken over when a triangle that stays uses them.
    let mut used = vec![u32::MAX; source.vertices.len()];
    for t in source.indices.as_chunks::<3>().0 {
        if part != Part::Whole {
            let z = t.map(|i| source.vertices[i as usize].position[2] as f64 * s - crumple.tear);
            if if part == Part::Front { z.iter().all(|z| *z >= 0.) } else { z.iter().all(|z| *z <= 0.) } {
                continue;
            }
        }
        let face = t.map(|i| {
            let n = &mut used[i as usize];
            if *n == u32::MAX {
                *n = c.corners.len() as u32;
                let v = &source.vertices[i as usize];
                let [x, y, z] = v.position.map(f64::from);
                let [a, b, d, _] = v.normal.map(f64::from);
                let [r, g, u, _] = v.color.map(f64::from);
                c.corners.push(Corner {
                    at: [x * s, y, z * s],
                    normal: [a * s, b, d * s],
                    tint: [r, g, u],
                    uv: v.uv.map(f64::from),
                    origin: i,
                });
            }
            *n
        });
        c.cut(face.to_vec(), 0, 0);
    }
    let Cutter { corners, mut index, .. } = c;
    if glass {
        let mut kept = vec![];
        for (n, t) in index.as_chunks::<3>().0.iter().enumerate() {
            let [a, b, c] = t.map(|i| corners[i as usize].at);
            let at: P = std::array::from_fn(|k| (a[k] + b[k] + c[k]) / 3.);
            let strain = crumple.strain(at);
            let [x, _, z] = at;
            let pane = js::to_int32(js::round(z / 1.4) * 31.)
                + if x > 0. { 7 } else { 0 }
                + if x.abs() < 1.2 { 3 } else { 0 }
                + 2000;
            // A broken pane leaves some shards in its frame.
            if !(mixer(pane) < strain * 1.6 + 0.12 && mixer(n as i32 * 21 + pane) < 0.86) {
                kept.extend(t);
            }
        }
        index = kept;
    }
    if index.is_empty() {
        return None;
    }
    // Close the gaps in the numbering left by the parts that went.
    let mut place = vec![u32::MAX; corners.len()];
    let mut order = vec![];
    for i in &mut index {
        let n = &mut place[*i as usize];
        if *n == u32::MAX {
            *n = order.len() as u32;
            order.push(*i);
        }
        *i = *n;
    }
    const STEP: f64 = 0.02;
    let vertices: Vec<CoachVertex> = order.iter().map(|&j| {
        let v = &corners[j as usize];
        let old = &source.vertices[v.origin as usize];
        let [x, y, z] = v.at;
        let o = crumple.place(v.at, part);
        let mut n = v.normal;
        let strain = crumple.strain(v.at);
        if strain > 0.01 {
            // Columns of the derivative. Normals follow its cofactors.
            let slope = |p: P| {
                let q = crumple.place(p, part);
                [0, 1, 2].map(|k| (q[k] - o[k]) / STEP)
            };
            let [ax, ay, az] = slope([x + STEP, y, z]);
            let [bx, by, bz] = slope([x, y + STEP, z]);
            let [cx, cy, cz] = slope([x, y, z + STEP]);
            let [nx, ny, nz] = n;
            let to = [
                nx * (by * cz - bz * cy) + ny * (cy * az - cz * ay) + nz * (ay * bz - az * by),
                nx * (bz * cx - bx * cz) + ny * (cz * ax - cx * az) + nz * (az * bx - ax * bz),
                nx * (bx * cy - by * cx) + ny * (cx * ay - cy * ax) + nz * (ax * by - ay * bx),
            ];
            let size = (to[0] * to[0] + to[1] * to[1] + to[2] * to[2]).sqrt();
            if size > 0. {
                n = to.map(|v| v / size * 32767.);
            }
        }
        // Scraped paint and ballast dust.
        let grime = if glass { 1. } else { 1. - 0.5 * unit(strain) * (0.45 + 0.55 * mixer(j as i32 * 3 + 1)) };
        let [r, g, b] = v.tint.map(|c| js::round(c * grime) as u8);
        CoachVertex {
            position: [(o[0] * s) as f32, o[1] as f32, (o[2] * s) as f32],
            uv: v.uv.map(|u| u as f32),
            normal: [js::round(n[0] * s) as i16, js::round(n[1]) as i16, js::round(n[2] * s) as i16, old.normal[3]],
            color: [r, g, b, old.color[3]],
            finish: old.finish,
            slide: old.slide,
        }
    }).collect();
    Some(CoachGeometry { sphere: sphere(&vertices), vertices, indices: index, ..Default::default() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check};

    #[test]
    fn cars_are_bent_and_torn_like_on_the_web() {
        check("scene/wreck-body", |_, input| {
            let source = |v: &Value| {
                let (p, n, c, f, s, u) =
                    (v["position"].nums(), v["normal"].nums(), v["color"].nums(), v["finish"].nums(), v["slide"].nums(), v["uv"].nums());
                let vertices = (0..p.len() / 3).map(|i| CoachVertex {
                    position: std::array::from_fn(|k| p[i * 3 + k] as f32),
                    uv: std::array::from_fn(|k| u[i * 2 + k] as f32),
                    normal: std::array::from_fn(|k| if k < 3 { n[i * 3 + k] as i16 } else { 0 }),
                    color: std::array::from_fn(|k| if k < 3 { c[i * 3 + k] as u8 } else { 0 }),
                    finish: std::array::from_fn(|k| f[i * 4 + k] as u8),
                    slide: std::array::from_fn(|k| s[i * 2 + k] as i16),
                });
                CoachGeometry { vertices: vertices.collect(), indices: v["index"].nums().into_iter().map(|i| i as u32).collect(), ..Default::default() }
            };
            let mut meshes = vec![];
            for m in input["meshes"].list() {
                meshes.push((source(m), m["turned"].bool(), m["glass"].bool()));
            }
            let size = input["shape"].nums();
            let shape = Shape { length: size[0], width: size[1], height: size[2] };
            let mut out = vec![];
            for (car, d) in input["damage"].list().iter().enumerate() {
                let n = d["values"].nums();
                let damage = Damage { front: n[0], rear: n[1], short: n[2], side: n[3], force: n[4] };
                let torn = d["torn"].bool();
                let crumple = Crumple::new(shape, damage, car, torn);
                for part in if torn { &[Part::Front, Part::Rear][..] } else { &[Part::Whole] } {
                    for (g, turned, glass) in &meshes {
                        let Some(g) = wreck_geometry(g, &crumple, *part, *turned, *glass) else {
                            out.push(Value::Null);
                            continue;
                        };
                        let all = |pick: &dyn Fn(&CoachVertex) -> Vec<f64>| Value::F64(g.vertices.iter().flat_map(pick).collect());
                        out.push(Value::object([
                            ("position", Value::F32(g.vertices.iter().flat_map(|v| v.position).collect())),
                            ("uv", Value::F32(g.vertices.iter().flat_map(|v| v.uv).collect())),
                            ("rest", all(&|v| {
                                let [a, b, c, _] = v.normal.map(f64::from);
                                let [r, g, u, _] = v.color.map(f64::from);
                                let [f, h, i, j] = v.finish.map(f64::from);
                                vec![a, b, c, r, g, u, f, h, i, j, v.slide[0].into(), v.slide[1].into()]
                            })),
                            ("index", Value::Int(g.indices.iter().map(|i| *i as i64).collect())),
                            ("sphere", Value::F64(vec![g.sphere.center.x, g.sphere.center.y, g.sphere.center.z, g.sphere.radius])),
                        ]));
                    }
                }
            }
            Value::List(out)
        });
    }
}
