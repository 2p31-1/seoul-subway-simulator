//! Takes triangles out of a mesh where nobody could tell. An edge at a time
//! is folded onto one of its ends (Garland and Heckbert, Surface
//! Simplification Using Quadric Error Metrics, 1997), so what is left are
//! vertices of the mesh itself with all they carry: bones, colours, light.
//!
//! That takes seconds for all of the pieces, so the lists of triangles are
//! baked into `thin.bin`. `scripts/passengers/thin.sh` writes it anew.
use super::faces::HEADS;
use super::portrait::LAYERS;
use super::rig::{BONES, V3, cross, dot, length, scale, sub, unit};
use super::wardrobe::{LODS, PIECES, Piece};
use crate::geom::{Extra, ExtraData, Geometry};
use std::cmp::Reverse;
use std::sync::Arc;
use std::collections::{BTreeMap, BinaryHeap, HashMap};

/// The sum of squared distances to planes.
#[derive(Clone, Copy, Default)]
struct Quadric {
    /// xx, xy, xz, yy, yz, zz, then x, y, z, then 1.
    of: [f64; 10],
    weight: f64,
}
impl Quadric {
    fn plane(n: V3, at: V3, weight: f64) -> Self {
        let d = -dot(n, at);
        let of = [n[0] * n[0], n[0] * n[1], n[0] * n[2], n[1] * n[1], n[1] * n[2], n[2] * n[2], n[0] * d, n[1] * d, n[2] * d, d * d];
        Self { of: of.map(|v| v * weight), weight }
    }
    fn add(&mut self, o: &Self) {
        self.of.iter_mut().zip(o.of).for_each(|(a, b)| *a += b);
        self.weight += o.weight;
    }
    /// How far a point is from the planes, in metres.
    fn off(&self, [x, y, z]: V3) -> f64 {
        let q = &self.of;
        let sum = q[0] * x * x + q[3] * y * y + q[5] * z * z + 2. * (q[1] * x * y + q[2] * x * z + q[4] * y * z + q[6] * x + q[7] * y + q[8] * z) + q[9];
        (sum.max(0.) / self.weight.max(1e-18)).sqrt()
    }
}

/// How the surface looks at a point: everything of the vertices but where
/// they are.
struct Look {
    normal: V3,
    colour: V3,
    uv: [f64; 2],
    /// Light on the skin or the run of the hair.
    mark: [f64; 4],
    bones: [f64; BONES],
}
fn look(g: &Geometry, shares: &[(u32, f64)]) -> Look {
    let mut out = Look { normal: [0.; 3], colour: [0.; 3], uv: [0.; 2], mark: [0.; 4], bones: [0.; BONES] };
    let sum = |to: &mut [f64], row: &[f32], k: f64| to.iter_mut().zip(row).for_each(|(a, b)| *a += k * f64::from(*b));
    for (i, k) in shares.iter().map(|(i, k)| (*i as usize, *k)) {
        let v = &g.vertices[i];
        sum(&mut out.normal, &v.normal, k);
        sum(&mut out.colour, &v.color, k);
        sum(&mut out.uv, &v.uv, k);
        let mut bones = [0; 3];
        for e in &g.extra {
            let ExtraData::F32(rows) = &e.data else { continue };
            let row = &rows[i * e.size..][..e.size];
            match e.name {
                "riderMark" => sum(&mut out.mark, row, k),
                "riderBones" => bones = [row[0], row[1], row[2]].map(|b| b as usize),
                "riderWeights" => bones.iter().zip(row).for_each(|(b, w)| out.bones[*b] += k * f64::from(*w)),
                _ => {}
            }
        }
    }
    out
}
fn gap(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f64>().sqrt()
}
/// The difference between two looks over a stretch of `wide` metres, as so
/// many metres out of place. `scale` is the size of the picture. The shares
/// are guesses that hold up side by side with the whole mesh.
fn differs(a: &Look, b: &Look, wide: f64, scale: f64) -> f64 {
    // A share of the wrong bone moves cloth as far as it is from the joint,
    // when that bends, however short the stretch is.
    let bent = 0.02 * gap(&a.bones, &b.bones);
    let shade = 0.25 * gap(&unit(a.normal), &unit(b.normal)) + 0.35 * gap(&a.colour, &b.colour) + 0.15 * gap(&a.mark, &b.mark) + 0.15 * gap(&a.bones, &b.bones);
    shade * wide + bent + 0.6 * scale * gap(&a.uv, &b.uv)
}
/// Shares of the corners in the point of a triangle next to `at`.
fn within([a, b, c]: [V3; 3], at: V3) -> (f64, [f64; 3]) {
    let (u, v, p) = (sub(b, a), sub(c, a), sub(at, a));
    let (uu, uv, vv, pu, pv) = (dot(u, u), dot(u, v), dot(v, v), dot(p, u), dot(p, v));
    let d = (uu * vv - uv * uv).max(1e-24);
    let (y, z) = ((vv * pu - uv * pv) / d, (uu * pv - uv * pu) / d);
    let raw = [1. - y - z, y, z];
    let held = raw.map(|v| v.max(0.));
    let all: f64 = held.iter().sum();
    (raw.into_iter().fold(f64::MAX, f64::min), held.map(|v| v / all))
}

/// The triangles left when no fold moves the surface further than each of
/// `limits`, in metres and rising. Every list is over the vertices of `g`.
pub fn thinned(g: &Geometry, limits: &[f64]) -> Vec<Vec<u32>> {
    Folding::new(g).run(limits)
}

struct Folding<'a> {
    g: &'a Geometry,
    /// Which place each vertex is at: those split by a seam share one.
    place: Vec<u32>,
    at: Vec<V3>,
    triangles: Vec<[u32; 3]>,
    alive: Vec<bool>,
    /// Triangles around each place.
    around: Vec<Vec<u32>>,
    quadrics: Vec<Quadric>,
    /// What folding has changed in looks near a place so far.
    changed: Vec<f64>,
    gone: Vec<bool>,
    /// Counts up whenever something around a place changes.
    turn: Vec<u32>,
}
impl<'a> Folding<'a> {
    fn new(g: &'a Geometry) -> Self {
        let mut known: HashMap<[u32; 3], u32> = HashMap::new();
        let mut at = vec![];
        let place: Vec<u32> = g
            .vertices
            .iter()
            .map(|v| {
                *known.entry(v.position.map(|x| (x + 0.).to_bits())).or_insert_with(|| {
                    at.push(v.position.map(f64::from));
                    at.len() as u32 - 1
                })
            })
            .collect();
        let whole = |t: &[u32; 3]| {
            let [a, b, c] = t.map(|i| place[i as usize]);
            a != b && b != c && a != c
        };
        let triangles: Vec<[u32; 3]> = g.indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).filter(whole).collect();
        let n = at.len();
        let mut out = Self {
            alive: vec![true; triangles.len()],
            around: vec![vec![]; n],
            quadrics: vec![Quadric::default(); n],
            changed: vec![0.; n],
            gone: vec![false; n],
            turn: vec![0; n],
            g,
            place,
            at,
            triangles,
        };
        for (i, t) in out.triangles.iter().enumerate() {
            let p = t.map(|v| out.place[v as usize]);
            let [a, b, c] = p.map(|v| out.at[v as usize]);
            let n = cross(sub(b, a), sub(c, a));
            let twice = length(n);
            p.iter().for_each(|v| out.around[*v as usize].push(i as u32));
            if twice > 1e-14 {
                let q = Quadric::plane(scale(n, 1. / twice), a, twice);
                p.iter().for_each(|v| out.quadrics[*v as usize].add(&q));
            }
        }
        // An open edge, or one where the picture jumps, holds its line.
        for (i, t) in out.triangles.iter().enumerate() {
            let p = t.map(|v| out.place[v as usize]);
            for k in 0..3 {
                let (a, b) = (p[k], p[(k + 1) % 3]);
                if out.joined(a, b, i as u32, [t[k], t[(k + 1) % 3]]) {
                    continue;
                }
                let [s, e, o] = [a, b, p[(k + 2) % 3]].map(|v| out.at[v as usize]);
                let along = sub(e, s);
                let n = cross(along, cross(along, sub(o, s)));
                if length(n) > 1e-18 {
                    let q = Quadric::plane(unit(n), s, dot(along, along) * 2.);
                    out.quadrics[a as usize].add(&q);
                    out.quadrics[b as usize].add(&q);
                }
            }
        }
        out
    }
    /// Whether another triangle goes on over an edge with the same vertices.
    fn joined(&self, a: u32, b: u32, own: u32, [va, vb]: [u32; 2]) -> bool {
        self.around[a as usize].iter().any(|t| {
            let t = (*t != own && self.alive[*t as usize]).then(|| self.triangles[*t as usize]);
            t.is_some_and(|t| t.contains(&va) && t.contains(&vb)) && a != b
        })
    }
    fn places(&self, t: u32) -> [u32; 3] {
        self.triangles[t as usize].map(|v| self.place[v as usize])
    }
    /// Places next to one, and whether the edge there is an open one.
    fn ring(&self, a: u32) -> BTreeMap<u32, usize> {
        let mut ring = BTreeMap::new();
        for t in &self.around[a as usize] {
            for v in self.places(*t).into_iter().filter(|v| *v != a) {
                *ring.entry(v).or_insert(0) += 1;
            }
        }
        ring
    }
    /// What folding `a` onto `b` does: how far it moves anything and which
    /// vertex takes the place of each at `a`. Nothing if it may not be done.
    fn fold(&self, a: u32, b: u32, ring: &BTreeMap<u32, usize>) -> Option<(f64, Vec<(u32, u32)>)> {
        let (from, to) = (self.at[a as usize], self.at[b as usize]);
        let around = &self.around[a as usize];
        // The rim of a sheet only moves along itself.
        if ring.values().any(|n| *n == 1) && ring[&b] != 1 || ring.values().any(|n| *n > 2) {
            return None;
        }
        let mut swaps: Vec<(u32, u32)> = vec![];
        for t in around {
            let t = self.triangles[*t as usize];
            let mine = *t.iter().find(|v| self.place[**v as usize] == a).unwrap();
            if let Some(other) = t.iter().find(|v| self.place[**v as usize] == b) {
                match swaps.iter().find(|s| s.0 == mine) {
                    Some(s) if s.1 != *other => return None,
                    Some(_) => {}
                    None => swaps.push((mine, *other)),
                }
            }
        }
        for t in around {
            let own = self.triangles[*t as usize];
            let mine = *own.iter().find(|v| self.place[**v as usize] == a).unwrap();
            // A side of a seam that does not reach there stays.
            if !swaps.iter().any(|s| s.0 == mine) {
                return None;
            }
            let p = self.places(*t);
            if p.contains(&b) {
                continue;
            }
            let normal = |at: V3| {
                let [x, y, z] = p.map(|v| if v == a { at } else { self.at[v as usize] });
                cross(sub(y, x), sub(z, x))
            };
            let (before, after) = (normal(from), normal(to));
            let (x, y) = (length(before), length(after));
            // Neither turned over nor drawn out to a splinter.
            if y < 1e-12 || dot(before, after) < 0.5 * x * y {
                return None;
            }
        }
        // Two sheets must not be sewn together: every place next to both
        // makes a triangle with them.
        let shared = around.iter().filter(|t| self.places(**t).contains(&b)).count();
        let near = self.around[b as usize].iter().flat_map(|t| self.places(*t)).filter(|v| *v != a && *v != b);
        let mut common: Vec<u32> = near.filter(|v| ring.contains_key(v)).collect();
        common.sort_unstable();
        common.dedup();
        if common.len() > shared {
            return None;
        }
        let mut q = self.quadrics[a as usize];
        q.add(&self.quadrics[b as usize]);
        Some((q.off(to).max(self.changed[a as usize] + self.change(a, b, &swaps)), swaps))
    }
    /// How different the surface will look where `a` was.
    fn change(&self, a: u32, b: u32, swaps: &[(u32, u32)]) -> f64 {
        let (from, to) = (self.at[a as usize], self.at[b as usize]);
        let apart = length(sub(from, to));
        let one = |(mine, other): &(u32, u32)| {
            // The new triangle that covers the place, on this side of a seam.
            let mut best: Option<(f64, [(u32, f64); 3], f64, f64)> = None;
            for t in &self.around[a as usize] {
                let own = self.triangles[*t as usize];
                if !own.contains(mine) || self.places(*t).contains(&b) {
                    continue;
                }
                let new = own.map(|v| if v == *mine { *other } else { v });
                let at = new.map(|v| if v == *other { to } else { self.at[self.place[v as usize] as usize] });
                let (inside, shares) = within(at, from);
                if best.as_ref().is_none_or(|b| inside > b.0) {
                    let uv = |v: u32| self.g.vertices[v as usize].uv.map(f64::from);
                    let turn = gap(&uv(new[0]), &uv(new[1])) + gap(&uv(new[1]), &uv(new[2]));
                    let long = length(sub(at[0], at[1])) + length(sub(at[1], at[2]));
                    let scale = if turn > 1e-9 { long / turn } else { 0. };
                    best = Some((inside, std::array::from_fn(|i| (new[i], shares[i])), scale, long));
                }
            }
            let own = look(self.g, &[(*mine, 1.)]);
            match best {
                Some((_, shares, scale, long)) => {
                    let new = look(self.g, &shares);
                    // A shade that is quite wrong here is so all over the new triangle: the dark
                    // edge turned in under a hem would run far up the skirt.
                    let stain = (gap(&own.colour, &new.colour) - 0.12).max(0.) * 0.10 * long;
                    differs(&own, &new, apart, scale) + stain
                }
                None => differs(&own, &look(self.g, &[(*other, 1.)]), apart, 0.),
            }
        };
        swaps.iter().map(one).fold(0., f64::max)
    }
    /// The best fold at a place.
    fn best(&self, a: u32) -> Option<(f64, u32)> {
        let ring = self.ring(a);
        let folds = ring.keys().filter_map(|b| self.fold(a, *b, &ring).map(|(cost, _)| (cost, *b)));
        folds.min_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)))
    }
    fn run(mut self, limits: &[f64]) -> Vec<Vec<u32>> {
        // Whole hundredths of a micrometre, for an order without ties.
        let key = |cost: f64| (cost * 1e8) as u64;
        let mut heap = BinaryHeap::new();
        for a in 0..self.at.len() as u32 {
            if let Some((cost, b)) = self.best(a) {
                heap.push(Reverse((key(cost), a, b, 0)));
            }
        }
        let mut out = vec![];
        for limit in limits {
            while let Some(Reverse((cost, a, b, turn))) = heap.peek().copied() {
                if cost > key(*limit) {
                    break;
                }
                heap.pop();
                if self.gone[a as usize] || self.turn[a as usize] != turn {
                    continue;
                }
                let ring = self.ring(a);
                let Some((_, swaps)) = self.fold(a, b, &ring) else { continue };
                let change = self.changed[a as usize] + self.change(a, b, &swaps);
                let (mut kept, own) = (vec![], std::mem::take(&mut self.around[a as usize]));
                for t in own {
                    if self.places(t).contains(&b) {
                        self.alive[t as usize] = false;
                        continue;
                    }
                    let place = &self.place;
                    let mine = self.triangles[t as usize].iter_mut().find(|v| place[**v as usize] == a).unwrap();
                    *mine = swaps.iter().find(|s| s.0 == *mine).unwrap().1;
                    kept.push(t);
                }
                self.gone[a as usize] = true;
                let q = self.quadrics[a as usize];
                self.quadrics[b as usize].add(&q);
                self.changed[b as usize] = self.changed[b as usize].max(change);
                self.around[b as usize].extend(kept);
                // Everything next to the change is weighed again.
                for v in ring.keys() {
                    let alive = &self.alive;
                    self.around[*v as usize].retain(|t| alive[*t as usize]);
                }
                for v in ring.keys() {
                    self.turn[*v as usize] += 1;
                    if let Some((c, to)) = self.best(*v) {
                        heap.push(Reverse((key(c), *v, to, self.turn[*v as usize])));
                    }
                }
            }
            out.push(self.triangles.iter().zip(&self.alive).filter(|(_, alive)| **alive).flat_map(|(t, _)| *t).collect());
        }
        out
    }
}

/// The mesh with these of its triangles and no vertex that they do not use.
pub fn with(g: &Geometry, indices: &[u32]) -> Geometry {
    let mut to = vec![u32::MAX; g.vertices.len()];
    let mut used = vec![];
    let indices = indices
        .iter()
        .map(|i| {
            let slot = &mut to[*i as usize];
            if *slot == u32::MAX {
                *slot = used.len() as u32;
                used.push(*i as usize);
            }
            *slot
        })
        .collect();
    let extra = g.extra.iter().map(|e| {
        let ExtraData::F32(rows) = &e.data else { unreachable!("people carry floats") };
        let mut own = Vec::with_capacity(used.len() * e.size);
        used.iter().for_each(|i| own.extend_from_slice(&rows[i * e.size..][..e.size]));
        Extra::f32(e.name, e.size, own)
    });
    Geometry { vertices: used.iter().map(|i| g.vertices[*i]).collect(), indices, has: g.has, extra: extra.collect(), ..Geometry::default() }
}
/// How far the surface of a mesh may be out of place at each distance of
/// `Cast`, in metres: no more than some half a pixel of a tall screen.
#[cfg(test)]
const LIMITS: [f64; LODS] = [0.0003, 0.0005, 0.0008, 0.0013, 0.0022, 0.0035, 0.0055, 0.0085, 0.012];
const BAKED: &[u8] = include_bytes!("thin.bin");
/// The pieces of `wardrobe`, then the layers of each head.
const MESHES: usize = PIECES + HEADS * LAYERS.len();

/// A mesh as it is drawn from further away. `i` counts pieces, then layers.
/// The file has four letters, where each list ends, and the lists: for each
/// mesh one for every distance, three vertices of the whole mesh for each
/// triangle.
fn baked(i: usize, lod: usize) -> Vec<u32> {
    let (name, rest) = BAKED.split_at(4);
    assert_eq!(name, b"SRT1");
    let (ends, all) = rest.split_at(MESHES * LODS * 4);
    let end = |k: usize| u32::from_le_bytes(ends[k * 4..][..4].try_into().unwrap()) as usize * 2;
    let k = i * LODS + lod;
    let list = &all[if k == 0 { 0 } else { end(k - 1) }..end(k)];
    list.chunks_exact(2).map(|v| u32::from(u16::from_le_bytes([v[0], v[1]]))).collect()
}
pub fn piece(p: Piece, lod: usize) -> Geometry {
    with(&p.whole(), &baked(p.index(), lod))
}
/// Many meshes in one geometry, so that one draw shows them all. Each keeps
/// its vertices once, and a list of triangles for every distance.
pub struct Rack {
    pub mesh: Arc<Geometry>,
    /// The first mesh, and where the triangles of each are.
    pub(super) first: usize,
    pub(super) lists: Vec<[[u32; 2]; LODS]>,
}
impl Rack {
    /// Meshes that follow each other in the file, `step` apart. A layer that a
    /// head does not have takes no room.
    pub fn new<'a>(first: usize, step: usize, wholes: impl IntoIterator<Item = Option<&'a Geometry>>) -> Self {
        let wholes: Vec<_> = wholes.into_iter().collect();
        let some = || wholes.iter().flatten();
        let mut mesh = Geometry { has: some().next().expect("a rack with something in it").has, ..Geometry::default() };
        mesh.vertices.reserve_exact(some().map(|g| g.vertices.len()).sum());
        let lists: Vec<Vec<Vec<u32>>> = (0..wholes.len()).map(|k| (0..LODS).map(|lod| baked(first + k * step, lod)).collect()).collect();
        mesh.indices.reserve_exact(lists.iter().flatten().map(Vec::len).sum());
        let mut ends = vec![[[0; 2]; LODS]; wholes.len() * step];
        for (k, whole) in wholes.iter().enumerate() {
            let Some(whole) = whole else { continue };
            let base = mesh.vertices.len() as u32;
            for (lod, list) in lists[k].iter().enumerate() {
                // The last triangles of something small, as an eyebrow, stay
                // however far away it is.
                if list.is_empty() && lod > 0 {
                    ends[k * step][lod] = ends[k * step][lod - 1];
                    continue;
                }
                let from = mesh.indices.len() as u32;
                mesh.indices.extend(list.iter().map(|v| base + v));
                ends[k * step][lod] = [from, mesh.indices.len() as u32];
            }
            mesh.vertices.extend_from_slice(&whole.vertices);
            super::surface_detail::apply(first + k * step, whole, &mut mesh.vertices[base as usize..]);
        }
        mesh.extra = (0..some().next().unwrap().extra.len())
            .map(|k| {
                let mut all = Vec::with_capacity(mesh.vertices.len() * some().next().unwrap().extra[k].size);
                for g in some() {
                    let ExtraData::F32(rows) = &g.extra[k].data else { unreachable!("people carry floats") };
                    all.extend_from_slice(rows);
                }
                let e = &some().next().unwrap().extra[k];
                Extra::f32(e.name, e.size, all)
            })
            .collect();
        assert!(some().all(|g| g.has == mesh.has && g.extra.iter().map(|e| (e.name, e.size)).eq(mesh.extra.iter().map(|e| (e.name, e.size)))));
        Self { mesh: Arc::new(mesh.bound()), first, lists: ends }
    }
    /// The first index of a mesh at some distance, and the one after its last.
    pub fn list(&self, mesh: usize, lod: usize) -> [u32; 2] {
        self.lists[mesh - self.first][lod]
    }
}

#[cfg(test)]
mod tests {
    use super::super::portrait::{self, Layer};
    use super::super::rig::add;
    use super::*;
    use rayon::prelude::*;

    /// `RIDER_THIN=<file>` stores what it finds instead.
    #[test]
    fn the_baked_triangles_are_those_of_the_meshes() {
        let pieces: Vec<_> = Piece::all().collect();
        let lists: Vec<Vec<Vec<u32>>> = (0..MESHES)
            .into_par_iter()
            .map(|i| match i.checked_sub(PIECES) {
                None => thinned(&pieces[i].whole(), &LIMITS),
                Some(k) => portrait::whole(k / LAYERS.len(), LAYERS[k % LAYERS.len()]).map_or(vec![vec![]; LODS], |g| thinned(g, &LIMITS)),
            })
            .collect();
        if let Ok(file) = std::env::var("RIDER_THIN") {
            let mut out = b"SRT1".to_vec();
            let mut end = 0u32;
            for l in lists.iter().flatten() {
                end += l.len() as u32;
                out.extend(end.to_le_bytes());
            }
            out.extend(lists.iter().flatten().flatten().flat_map(|v| u16::try_from(*v).unwrap().to_le_bytes()));
            return std::fs::write(file, out).unwrap();
        }
        let mut total = [0; LODS];
        for (i, fresh) in lists.iter().enumerate() {
            for (k, list) in fresh.iter().enumerate() {
                assert!(baked(i, k) == *list, "mesh {i} at distance {k}: run scripts/passengers/thin.sh");
                total[k] += list.len() / 3;
            }
        }
        println!("triangles of all meshes by distance: {total:?}");
    }
    #[test]
    fn nothing_is_gone_from_afar() {
        for (k, layer) in LAYERS.into_iter().enumerate() {
            let rack = Rack::new(PIECES + k, LAYERS.len(), (0..HEADS).map(|head| portrait::whole(head, layer)));
            for head in (0..HEADS).filter(|head| portrait::whole(*head, layer).is_some()) {
                for lod in 0..LODS {
                    let [from, to] = rack.list(PIECES + head * LAYERS.len() + k, lod);
                    assert!(from < to, "{layer:?} of {head} at {lod}");
                }
            }
        }
    }
    /// Looking at the crown from all around, skin that hair covers up close is
    /// covered from afar too.
    #[test]
    fn the_scalp_stays_under_the_hair() {
        let rays = 6000;
        let mut worst = vec![];
        for head in 0..HEADS {
            let of = |layer: usize, lod: Option<usize>| {
                let g = portrait::whole(head, LAYERS[layer]).unwrap();
                let list = lod.map_or(g.indices.clone(), |lod| baked(PIECES + head * LAYERS.len() + layer, lod));
                let at = |i: u32| g.vertices[i as usize].position.map(f64::from);
                list.chunks_exact(3).map(|t| [at(t[0]), at(t[1]), at(t[2])]).collect::<Vec<_>>()
            };
            let (skin, hair) = (0, LAYERS.iter().position(|l| *l == Layer::Hair).unwrap());
            // The depth of the skin and of the hair along each ray.
            let depths = |lod: Option<usize>| -> Vec<[f64; 2]> {
                // Every ray goes through one point, so it only meets a triangle
                // whose cone around that point it is in, ahead or behind.
                let sheets = [of(skin, lod), of(hair, lod)].map(|list| {
                    let cone = |t: &[V3; 3]| {
                        let to = t.map(|p| unit(sub(p, [0., 1.60, 0.])));
                        let axis = unit(add(add(to[0], to[1]), to[2]));
                        let least = to.iter().map(|d| dot(*d, axis)).fold(1., f64::min);
                        // A cone wider than that says nothing.
                        (axis, if least > 0.2 { least - 1e-6 } else { -1. })
                    };
                    list.into_iter().map(|t| (cone(&t), t)).collect::<Vec<_>>()
                });
                (0..rays)
                    .into_par_iter()
                    .map(|i| {
                        let y = (f64::from(i) + 0.5) / f64::from(rays);
                        let a = f64::from(i) * 2.399963;
                        let r = (1. - y * y).sqrt();
                        let out = [r * seoul_math::cos(a), y, r * seoul_math::sin(a)];
                        let from = [out[0] * 0.4, 1.60 + out[1] * 0.4, 0.4 * out[2]];
                        let ray = scale(out, -1.);
                        [0, 1].map(|k| {
                            let near = sheets[k].iter().filter(|((axis, least), _)| dot(*axis, out).abs() >= *least);
                            near.filter_map(|(_, t)| portrait::meet(from, ray, t)).fold(f64::MAX, f64::min)
                        })
                    })
                    .collect()
            };
            let near = depths(None);
            // The line of the hair over the brow moves a little, as any edge.
            let aside = |i: usize| {
                let y = (i as f64 + 0.5) / f64::from(rays);
                (1. - y * y).sqrt() * seoul_math::sin(i as f64 * 2.399963) * (0.4 - near[i][1]) < 0.05
            };
            for lod in [0, 2, 4, 6, 8] {
                let far = depths(Some(lod));
                let bare: Vec<usize> = (0..near.len()).filter(|i| aside(*i) && near[*i][1] < 0.4 && far[*i][0] < far[*i][1] && near[*i][1] < near[*i][0] - 0.0005).collect();
                worst.push((head, lod, bare.len()));
            }
        }
        println!("{worst:?}");
        // Out of 6000. The last steps begin at 7.6 m.
        assert!(worst.iter().all(|(_, lod, bare)| *bare < if *lod > 4 { 150 } else { 25 }), "{worst:?}");
    }
    /// A sheet of cloth with a fold in it loses all but its fold and its rim.
    #[test]
    fn flat_cloth_needs_few_triangles() {
        let n = 24;
        let vertices = (0..=n).flat_map(|j| (0..=n).map(move |i| (i, j))).map(|(i, j)| {
            let (x, y) = (f64::from(i) * 0.01, f64::from(j) * 0.01);
            crate::geom::Vertex { position: [x, y, (x - 0.12).abs()].map(|v| v as f32), normal: [0., 0., 1.], ..Default::default() }
        });
        let at = |i: i32, j: i32| (j * (n + 1) + i) as u32;
        let indices = (0..n).flat_map(|j| (0..n).flat_map(move |i| [at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]));
        let g = Geometry { vertices: vertices.collect(), indices: indices.collect(), ..Geometry::default() };
        let thin = with(&g, &thinned(&g, &[0.0002])[0]);
        assert!(thin.triangles() < 40, "{} triangles", thin.triangles());
        let area = |g: &Geometry| {
            let p = |i: u32| g.vertices[i as usize].position.map(f64::from);
            g.indices.chunks_exact(3).map(|t| 0.5 * length(cross(sub(p(t[1]), p(t[0])), sub(p(t[2]), p(t[0]))))).sum::<f64>()
        };
        assert!((area(&thin) / area(&g) - 1.).abs() < 0.002);
    }
}
