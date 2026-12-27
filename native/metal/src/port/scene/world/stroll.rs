//! Walking inside the train. Where there is room is read off the model of
//! the interior, so seats, poles and partitions are where they are seen.
//! Everything is in the space of one car: x to the right, z to the back.
use crate::geom::{Matrix4, Vector3, v3};
use crate::model::{Model, Shape};
use std::collections::VecDeque;

type P = [f64; 2];

/// Metres of a cell of the plan.
const CELL: f64 = 0.025;
/// Half the width of a person who squeezes past the seats.
const GIRTH: f64 = 0.17;
/// What stands in the way: above a step or a cushion's edge, below the
/// straps.
const LOW: f64 = 0.14;
const HIGH: f64 = 1.5;
/// How high cushions are.
const CUSHION: [f64; 2] = [0.34, 0.56];
/// Metres per second, an unhurried walk in a moving train.
pub const PACE: f64 = 1.35;
/// The eye of somebody who stands in the cab, over its floor. What is as high
/// as the eye, and a little higher, is in the way there.
pub const UPRIGHT: f64 = 1.58;
const BROW: f64 = 0.08;
/// Somebody in a hurry is so many times as fast.
pub const HURRY: f64 = 1.8;
/// Half of somebody who squeezes past the seat of the driver sideways.
const SLENDER: f64 = 0.08;
/// What is empty around the eye in the cab, whatever part of a cell it is in.
pub const BERTH: f64 = SLENDER - CELL;
/// Corners between two things are no place to walk about in.
const NOOK: f64 = 0.1;
/// Metres from the seat to where one stands up.
const STEP: f64 = 1.2;
/// Nobody gets closer to somebody else.
const ELBOW: f64 = 0.32;

/// The floor of one kind of car.
#[derive(Clone, Debug)]
pub struct Plan {
    half: P,
    size: [usize; 2],
    /// Whether another car follows in front and at the back.
    ends: [bool; 2],
    /// The middle of a person may be here.
    free: Vec<bool>,
    cushion: Vec<bool>,
}
impl Plan {
    /// `from` is a place where somebody can stand.
    pub fn new(model: &Model, [width, length]: P, floor: f64, ends: [bool; 2], from: P) -> Self {
        let mut out = Self::empty([width, length], ends);
        let solid = out.solid(model, [floor + LOW, floor + HIGH], floor, f64::INFINITY);
        out.free = out.grown(&solid, GIRTH);
        for (way, _) in [-1., 1.].into_iter().zip(ends).filter(|(_, open)| *open) {
            out.open(way);
        }
        out.keep_connected(from);
        out
    }
    /// The floor of the cab, which ends at `back`, for somebody who gets up
    /// from the seat with the eye at `eye`. None if there is nowhere to stand.
    pub fn cab(model: &Model, size: P, floor: f64, back: f64, eye: P) -> Option<Self> {
        Self::cab_for(model, size, floor, back, eye, SLENDER)
    }
    fn cab_for(model: &Model, size: P, floor: f64, back: f64, eye: P, girth: f64) -> Option<Self> {
        let mut out = Self::empty(size, [false; 2]);
        let solid = out.solid(model, [floor + LOW, floor + UPRIGHT + BROW], floor, back + 0.5);
        out.free = out.grown(&solid, girth);
        out.cushion.fill(false);
        for i in 0..out.free.len() {
            out.free[i] &= out.middle(i)[1] < back - girth;
        }
        // The seat may cut the floor in two. The larger part within a step.
        let all = out.free.clone();
        let mut left = all.clone();
        let mut best: Option<(f64, Vec<bool>)> = None;
        while let Some(first) = left.iter().position(|c| *c) {
            out.free.clone_from(&all);
            out.keep_connected(out.middle(first));
            left.iter_mut().zip(&out.free).for_each(|(l, taken)| *l &= !taken);
            let near = out.stand(eye);
            let far = (near[0] - eye[0]).hypot(near[1] - eye[1]);
            let area = out.area();
            if area >= NOOK && far < STEP && best.as_ref().is_none_or(|b| area > b.0) {
                best = Some((area, out.free.clone()));
            }
        }
        out.free = best?.1;
        Some(out)
    }
    fn empty([width, length]: P, ends: [bool; 2]) -> Self {
        let size = [width, length].map(|v| (v / CELL).ceil() as usize);
        Self { half: [width / 2., length / 2.], size, ends, free: vec![], cushion: vec![false; size[0] * size[1]] }
    }
    /// What stands on the floor between two levels, in front of `back`. Finds
    /// the cushions too.
    fn solid(&mut self, model: &Model, levels: [f64; 2], floor: f64, back: f64) -> Vec<bool> {
        let size = self.size;
        let out = self;
        let mut solid = vec![false; size[0] * size[1]];
        for draw in &model.draws {
            let mut place = Matrix4::new();
            // Node 1 is the car itself.
            let mut node = Some(draw.node);
            while let Some(n) = node.filter(|n| *n > 1) {
                place.premultiply(model.nodes[n].local);
                node = model.nodes[n].parent;
            }
            let corners: Vec<Vector3> = match &draw.shape {
                Shape::Coach(g) => g.vertices.iter().map(|v| v.position).map(|p| corner(p, &place)).collect(),
                Shape::Standard(g) => g.vertices.iter().map(|v| v.position).map(|p| corner(p, &place)).collect(),
            };
            let indices = match &draw.shape {
                Shape::Coach(g) => &g.indices,
                Shape::Standard(g) => &g.indices,
            };
            for t in indices.chunks_exact(3) {
                let t = [t[0], t[1], t[2]].map(|i| corners[i as usize]);
                if t.iter().all(|p| p.z > back) {
                    continue;
                }
                out.mark(&mut solid, t, levels);
                let level = t.iter().all(|p| (floor + CUSHION[0]..floor + CUSHION[1]).contains(&p.y));
                if level && steep(t) < 0.45 {
                    let mut cushion = std::mem::take(&mut out.cushion);
                    out.mark(&mut cushion, t, [f64::NEG_INFINITY, f64::INFINITY]);
                    out.cushion = cushion;
                }
            }
        }
        solid
    }
    fn at(&self, p: P) -> Option<usize> {
        let (x, z) = ((p[0] + self.half[0]) / CELL, (p[1] + self.half[1]) / CELL);
        let inside = x >= 0. && z >= 0. && x < self.size[0] as f64 && z < self.size[1] as f64;
        inside.then(|| z as usize * self.size[0] + x as usize)
    }
    fn middle(&self, i: usize) -> P {
        let [x, z] = [i % self.size[0], i / self.size[0]].map(|v| (v as f64 + 0.5) * CELL);
        [x - self.half[0], z - self.half[1]]
    }
    /// The shadow on the floor of the part of a triangle between two levels.
    fn mark(&self, cells: &mut [bool], t: [Vector3; 3], [low, high]: [f64; 2]) {
        let shape = clip(&clip(&t, |p| p.y - low), |p| high - p.y);
        if shape.len() < 2 {
            return;
        }
        let mut put = |x: f64, z: f64| {
            if let Some(i) = self.at([x, z]) {
                cells[i] = true;
            }
        };
        for (k, a) in shape.iter().enumerate() {
            let b = shape[(k + 1) % shape.len()];
            let n = ((b.x - a.x).abs().max((b.z - a.z).abs()) / (CELL * 0.8)).ceil().max(1.);
            for i in 0..n as usize {
                let u = i as f64 / n;
                put(a.x + (b.x - a.x) * u, a.z + (b.z - a.z) * u);
            }
        }
        // What the outline goes round.
        let row = |v: f64| ((v + self.half[1]) / CELL - 0.5).clamp(0., self.size[1] as f64);
        let (from, to) = shape.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p.z), b.max(p.z)));
        for z in row(from).ceil() as usize..row(to).ceil() as usize {
            let z = (z as f64 + 0.5) * CELL - self.half[1];
            let mut span = (f64::INFINITY, f64::NEG_INFINITY);
            for (k, a) in shape.iter().enumerate() {
                let b = shape[(k + 1) % shape.len()];
                if (a.z <= z) != (b.z <= z) {
                    let x = a.x + (b.x - a.x) * (z - a.z) / (b.z - a.z);
                    span = (span.0.min(x), span.1.max(x));
                }
            }
            let mut x = span.0.max(-self.half[0]);
            while x < span.1.min(self.half[0]) {
                put(x, z);
                x += CELL;
            }
        }
    }
    /// Free cells, with room for a body around each.
    fn grown(&self, solid: &[bool], girth: f64) -> Vec<bool> {
        let [w, h] = self.size;
        let mut free = vec![true; solid.len()];
        let r = (girth / CELL).ceil() as isize;
        let ring: Vec<(isize, isize)> = (-r..=r)
            .flat_map(|z| (-r..=r).map(move |x| (x, z)))
            .filter(|(x, z)| ((x * x + z * z) as f64).sqrt() * CELL <= girth)
            .collect();
        for i in (0..solid.len()).filter(|i| solid[*i]) {
            let (x, z) = ((i % w) as isize, (i / w) as isize);
            for (dx, dz) in &ring {
                let (x, z) = (x + dx, z + dz);
                if x >= 0 && z >= 0 && x < w as isize && z < h as isize {
                    free[z as usize * w + x as usize] = false;
                }
            }
        }
        let edge = (girth / CELL) as usize;
        for (i, cell) in free.iter_mut().enumerate() {
            *cell &= (edge..w - edge).contains(&(i % w));
        }
        free
    }
    /// The way through the end of the car, also where the model has a door.
    fn open(&mut self, way: f64) {
        let mut z = self.half[1] - CELL / 2.;
        while z > self.half[1] - 2.4 {
            let clear = [-0.1, 0., 0.1].iter().all(|x| self.at([*x, way * z]).is_some_and(|i| self.free[i]));
            if clear && z < self.half[1] - 0.5 {
                break;
            }
            for k in -4..=4 {
                if let Some(i) = self.at([f64::from(k) * CELL, way * z]) {
                    self.free[i] = true;
                }
            }
            z -= CELL;
        }
    }
    /// Leave only what can be walked to.
    fn keep_connected(&mut self, from: P) {
        let mut seen = vec![false; self.free.len()];
        let mut next = VecDeque::new();
        if let Some(start) = self.nearest(from) {
            seen[start] = true;
            next.push_back(start);
        }
        let [w, h] = self.size;
        while let Some(i) = next.pop_front() {
            let (x, z) = (i % w, i / w);
            let sides = [(x > 0).then(|| i - 1), (x + 1 < w).then(|| i + 1), (z > 0).then(|| i - w), (z + 1 < h).then(|| i + w)];
            for j in sides.into_iter().flatten() {
                if self.free[j] && !seen[j] {
                    seen[j] = true;
                    next.push_back(j);
                }
            }
        }
        self.free = seen;
    }
    fn nearest(&self, p: P) -> Option<usize> {
        let far = |i: &usize| {
            let q = self.middle(*i);
            (q[0] - p[0]).hypot(q[1] - p[1])
        };
        (0..self.free.len()).filter(|i| self.free[*i]).min_by(|a, b| far(a).total_cmp(&far(b)))
    }
    pub fn free(&self, p: P) -> bool {
        // Beyond an end is the next car, which has its own plan.
        let beyond = p[1].abs() >= self.half[1] && self.ends[usize::from(p[1] > 0.)];
        beyond && p[0].abs() < 0.12 || self.at(p).is_some_and(|i| self.free[i])
    }
    /// The place to stand nearest to a point.
    pub fn stand(&self, p: P) -> P {
        if self.free(p) { p } else { self.nearest(p).map_or(p, |i| self.middle(i)) }
    }
    /// One step, sliding along what is in the way. `others` are the people
    /// in the car.
    pub fn step(&self, from: P, by: P, others: &[P]) -> P {
        let long = by[0].hypot(by[1]);
        let pieces = (long / (CELL * 0.9)).ceil().max(1.);
        let mut at = from;
        for _ in 0..pieces as usize {
            let (x, z) = (by[0] / pieces, by[1] / pieces);
            let next = [0_f64, 0.35, -0.35, 0.75, -0.75, 1.15, -1.15].into_iter().find_map(|turn| {
                let (s, c) = turn.sin_cos();
                let to = [at[0] + (x * c - z * s) * c, at[1] + (x * s + z * c) * c];
                let clear = |o: &P| {
                    let far = |p: P| (p[0] - o[0]).hypot(p[1] - o[1]);
                    // Whoever is too close already may still walk away.
                    far(to) >= ELBOW || far(to) > far(at)
                };
                (self.free(to) && others.iter().all(clear)).then_some(to)
            });
            let Some(next) = next else { break };
            at = next;
        }
        at
    }
    /// The nearest empty cushion within reach, with the side it is on.
    pub fn seat(&self, from: P, others: &[P]) -> Option<P> {
        let soft = |p: P| self.at(p).is_some_and(|i| self.cushion[i]);
        let mut best: Option<(f64, P)> = None;
        for side in [-1., 1.] {
            let x = side * (self.half[0] - 0.432);
            let mut z = from[1] - 1.6;
            while z < from[1] + 1.6 {
                let room = [-0.18, 0., 0.18].iter().all(|k| soft([x, z + k]) && soft([x + side * 0.08, z + k]));
                let far = (x - from[0]).hypot(z - from[1]);
                let taken = others.iter().any(|o| (o[0] - x).hypot(o[1] - z) < 0.42);
                if room && !taken && best.is_none_or(|b| far < b.0) {
                    best = Some((far, [x, z]));
                }
                z += CELL;
            }
        }
        best.map(|b| b.1)
    }
    /// Square metres to walk on.
    pub fn area(&self) -> f64 {
        self.free.iter().filter(|c| **c).count() as f64 * CELL * CELL
    }
}
fn corner(p: [f32; 3], place: &Matrix4) -> Vector3 {
    *v3(f64::from(p[0]), f64::from(p[1]), f64::from(p[2])).apply_matrix4(*place)
}
/// How far a triangle leans from the level, 0 to 1.
fn steep([a, b, c]: [Vector3; 3]) -> f64 {
    let (u, v) = ([b.x - a.x, b.y - a.y, b.z - a.z], [c.x - a.x, c.y - a.y, c.z - a.z]);
    let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    1. - n[1].abs() / (n[0].hypot(n[1]).hypot(n[2])).max(1e-12)
}
/// The part of an outline on the good side of a level.
fn clip(shape: &[Vector3], side: impl Fn(&Vector3) -> f64) -> Vec<Vector3> {
    let mut out = Vec::with_capacity(shape.len() + 1);
    for (k, a) in shape.iter().enumerate() {
        let b = &shape[(k + 1) % shape.len()];
        let (p, q) = (side(a), side(b));
        if p >= 0. {
            out.push(*a);
        }
        if (p >= 0.) != (q >= 0.) {
            let u = p / (p - q);
            out.push(v3(a.x + (b.x - a.x) * u, a.y + (b.y - a.y) * u, a.z + (b.z - a.z) * u));
        }
    }
    out
}

#[cfg(test)]
#[path = "stroll/tests.rs"]
mod tests;
