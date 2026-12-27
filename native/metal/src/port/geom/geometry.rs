use super::{Box3, Matrix3, Matrix4, Quaternion, Sphere, Vector3, v3};
use crate::js;
use std::borrow::Cow;
use std::sync::Arc;

/// One vertex as the GPU reads it. Parts a shape does not have are zero,
/// and colour is white; `Geometry::has` tells them apart.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub color: [f32; 3],
}
impl Default for Vertex {
    fn default() -> Self {
        Self { position: [0.; 3], normal: [0.; 3], uv: [0.; 2], color: [1.; 3] }
    }
}
fn single(v: [f64; 3]) -> [f32; 3] {
    v.map(|x| x as f32)
}
fn double(v: [f32; 3]) -> Vector3 {
    v3(v[0] as f64, v[1] as f64, v[2] as f64)
}
/// The cross product of two edges of a triangle, in f64.
#[inline(always)]
fn face(a: &Vertex, b: &Vertex, c: &Vertex) -> [f64; 3] {
    let edge = |p: &Vertex| [0, 1, 2].map(|k| p.position[k] as f64 - b.position[k] as f64);
    let (u, v) = (edge(c), edge(a));
    [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
}
#[inline(always)]
fn plus(sum: [f32; 3], n: [f64; 3]) -> [f32; 3] {
    [(sum[0] as f64 + n[0]) as f32, (sum[1] as f64 + n[1]) as f32, (sum[2] as f64 + n[2]) as f32]
}
impl Vertex {
    /// Position and texture coordinates from f64, stored as f32.
    pub fn at(position: [f64; 3], uv: [f64; 2]) -> Self {
        Self { position: single(position), uv: uv.map(|x| x as f32), ..Self::default() }
    }
    pub fn with_normal(mut self, n: [f64; 3]) -> Self {
        self.normal = single(n);
        self
    }
    pub fn with_color(mut self, c: [f64; 3]) -> Self {
        self.color = single(c);
        self
    }
    /// Position in f64 for further arithmetic.
    pub fn p(&self) -> Vector3 {
        double(self.position)
    }
    pub fn n(&self) -> Vector3 {
        double(self.normal)
    }
    pub fn set_p(&mut self, v: Vector3) {
        self.position = single([v.x, v.y, v.z]);
    }
    pub fn set_n(&mut self, v: Vector3) {
        self.normal = single([v.x, v.y, v.z]);
    }
}

/// Which vertex attributes the shape really has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Has {
    pub normal: bool,
    pub uv: bool,
    pub color: bool,
}
/// A run of indices drawn with one material of a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Group {
    pub start: usize,
    pub count: usize,
    pub material_index: usize,
}
/// An attribute only a special shader reads, in a buffer of its own.
#[derive(Clone, Debug, PartialEq)]
pub struct Extra {
    /// The name in the web shader.
    pub name: &'static str,
    /// Numbers per vertex, or per instance on a draw.
    pub size: usize,
    pub data: ExtraData,
    /// Integers read as 0..1 or -1..1.
    pub normalized: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub enum ExtraData {
    F32(Vec<f32>),
    U8(Vec<u8>),
    I16(Vec<i16>),
}
impl Extra {
    pub fn f32(name: &'static str, size: usize, data: Vec<f32>) -> Self {
        Self { name, size, data: ExtraData::F32(data), normalized: false }
    }
    pub fn bytes(&self) -> &[u8] {
        match &self.data {
            ExtraData::F32(v) => bytemuck::cast_slice(v),
            ExtraData::U8(v) => v,
            ExtraData::I16(v) => bytemuck::cast_slice(v),
        }
    }
}

/// Vertices that are made each time they are wanted, so that none stay in memory
/// once they are on the GPU.
#[derive(Clone)]
pub struct Later {
    pub make: Arc<dyn Fn() -> Geometry + Send + Sync>,
    pub triangles: usize,
}
impl std::fmt::Debug for Later {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Later({})", self.triangles)
    }
}
impl PartialEq for Later {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.make, &other.make)
    }
}

/// Vertices and indices ready for upload. Transforming methods take and
/// return the value: `BoxGeometry(&[1., 2., 3.]).translate(0., 1., 0.)`.
/// Share a finished one as `Arc<Geometry>`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Geometry {
    pub vertices: Vec<Vertex>,
    /// Empty when the vertices are drawn in order.
    pub indices: Vec<u32>,
    pub has: Has,
    pub extra: Vec<Extra>,
    pub groups: Vec<Group>,
    /// Displacements or positions of the morph targets.
    pub morphs: Vec<Vec<[f32; 3]>>,
    pub morphs_relative: bool,
    /// Set by `bound`.
    pub sphere: Option<Sphere>,
    /// Then `vertices` and `indices` are empty and `whole` has them. Such a shape
    /// carries its sphere, and is only placed, never changed or merged.
    pub later: Option<Later>,
}

impl Geometry {
    /// With its vertices, also when they are only made on demand.
    pub fn whole(&self) -> Cow<'_, Self> {
        self.later.as_ref().map_or(Cow::Borrowed(self), |l| Cow::Owned((l.make)()))
    }
    /// Flat lists as the three.js constructors collect them.
    pub(super) fn solid(indices: &[usize], p: &[f64], n: &[f64], uv: &[f64]) -> Self {
        Self::from_lists(indices, p, Some(n), Some(uv), None)
    }
    pub fn from_lists(indices: &[usize], p: &[f64], n: Option<&[f64]>, uv: Option<&[f64]>, c: Option<&[f64]>) -> Self {
        let vertices = (0..p.len() / 3)
            .map(|i| {
                let three = |a: &[f64]| [a[i * 3] as f32, a[i * 3 + 1] as f32, a[i * 3 + 2] as f32];
                Vertex {
                    position: three(p),
                    normal: n.map_or([0.; 3], three),
                    uv: uv.map_or([0.; 2], |a| [a[i * 2] as f32, a[i * 2 + 1] as f32]),
                    color: c.map_or([1.; 3], three),
                }
            })
            .collect();
        Self {
            vertices,
            indices: indices.iter().map(|i| *i as u32).collect(),
            has: Has { normal: n.is_some(), uv: uv.is_some(), color: c.is_some() },
            ..Self::default()
        }
    }
    pub fn add_group(&mut self, start: usize, count: usize, material_index: usize) {
        self.groups.push(Group { start, count, material_index });
    }
    /// Number of triangles drawn.
    pub fn triangles(&self) -> usize {
        if let Some(l) = &self.later {
            return l.triangles;
        }
        if self.indices.is_empty() { self.vertices.len() / 3 } else { self.indices.len() / 3 }
    }

    /// `applyMatrix4`: each stored f32 is transformed in f64 and stored again.
    pub fn apply_matrix4(mut self, m: Matrix4) -> Self {
        let normal = *Matrix3::default().get_normal_matrix(m);
        for v in &mut self.vertices {
            v.set_p(*v.p().apply_matrix4(m));
            if self.has.normal {
                v.set_n(*v.n().apply_normal_matrix(normal));
            }
        }
        if self.sphere.is_some() {
            return self.bound();
        }
        self
    }
    pub fn apply_quaternion(self, q: Quaternion) -> Self {
        self.apply_matrix4(*Matrix4::new().make_rotation_from_quaternion(q))
    }
    pub fn rotate_x(self, angle: f64) -> Self {
        self.apply_matrix4(*Matrix4::new().make_rotation_x(angle))
    }
    pub fn rotate_y(self, angle: f64) -> Self {
        self.apply_matrix4(*Matrix4::new().make_rotation_y(angle))
    }
    pub fn rotate_z(self, angle: f64) -> Self {
        self.apply_matrix4(*Matrix4::new().make_rotation_z(angle))
    }
    pub fn translate(self, x: f64, y: f64, z: f64) -> Self {
        self.apply_matrix4(*Matrix4::new().make_translation(x, y, z))
    }
    pub fn scale(self, x: f64, y: f64, z: f64) -> Self {
        self.apply_matrix4(*Matrix4::new().make_scale(x, y, z))
    }
    pub fn center(self) -> Self {
        let offset = *self.bounding_box().get_center().negate();
        self.translate(offset.x, offset.y, offset.z)
    }
    /// Change every position: `g.map(|p| p.y += 1.)`. The value is stored
    /// as f32 after each call, as `setXYZ` does.
    pub fn map(mut self, change: impl Fn(&mut Vector3)) -> Self {
        for v in &mut self.vertices {
            let mut p = v.p();
            change(&mut p);
            v.set_p(p);
        }
        self
    }

    /// The box over the base and every morph target.
    pub fn bounding_box(&self) -> Box3 {
        if self.later.is_some() {
            return self.whole().bounding_box();
        }
        // Widening to f64 keeps the order of f32 values, so the vertices
        // are compared as stored.
        let (mut lo, mut hi) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
        for v in &self.vertices {
            for k in 0..3 {
                lo[k] = lo[k].min(v.position[k]);
                hi[k] = hi[k].max(v.position[k]);
            }
        }
        let mut b = Box3::new(double(lo), double(hi));
        for morph in &self.morphs {
            let mut m = Box3::default();
            for p in morph {
                m.expand_by_point(double(*p));
            }
            if self.morphs_relative {
                b.expand_by_point(*b.min.clone().add(m.min));
                b.expand_by_point(*b.max.clone().add(m.max));
            } else {
                b.expand_by_point(m.min);
                b.expand_by_point(m.max);
            }
        }
        b
    }
    /// `computeBoundingSphere`.
    pub fn bounding_sphere(&self) -> Sphere {
        if self.later.is_some() {
            return self.whole().bounding_sphere();
        }
        let center = self.bounding_box().get_center();
        let mut far = 0f64;
        for v in &self.vertices {
            let d = center.distance_to_squared(v.p());
            if d > far {
                far = d;
            }
        }
        for morph in &self.morphs {
            for (i, p) in morph.iter().enumerate() {
                let mut p = double(*p);
                if self.morphs_relative {
                    p.add(self.vertices[i].p());
                }
                far = js::max(far, center.distance_to_squared(p));
            }
        }
        Sphere::new(center, far.sqrt())
    }
    /// Compute and keep the bounding sphere.
    pub fn bound(mut self) -> Self {
        self.sphere = Some(self.bounding_sphere());
        self
    }
    /// `computeVertexNormals`. The running sums are f32, as in three.js.
    pub fn compute_vertex_normals(mut self) -> Self {
        for v in &mut self.vertices {
            v.normal = [0.; 3];
        }
        self.has.normal = true;
        if self.indices.is_empty() {
            for i in (0..self.vertices.len() / 3 * 3).step_by(3) {
                let corners = &mut self.vertices[i..i + 3];
                let n = face(&corners[0], &corners[1], &corners[2]);
                for v in corners {
                    v.normal = single(n);
                }
            }
        } else {
            let vertices = &mut self.vertices[..];
            for t in self.indices.chunks_exact(3) {
                let (a, b, c) = (t[0] as usize, t[1] as usize, t[2] as usize);
                let n = face(&vertices[a], &vertices[b], &vertices[c]);
                // All three are read before any is written, so a triangle
                // using a vertex twice adds to it once.
                let (na, nb, nc) = (plus(vertices[a].normal, n), plus(vertices[b].normal, n), plus(vertices[c].normal, n));
                vertices[a].normal = na;
                vertices[b].normal = nb;
                vertices[c].normal = nc;
            }
        }
        self.normalize_normals()
    }
    pub fn normalize_normals(mut self) -> Self {
        for v in &mut self.vertices {
            v.set_n(*v.n().normalize());
        }
        self
    }
    /// Repeat shared vertices so each triangle has its own.
    pub fn to_non_indexed(&self) -> Self {
        if self.indices.is_empty() {
            return self.clone();
        }
        let order = || self.indices.iter().map(|i| *i as usize);
        fn pick<T: Copy>(list: &[T], size: usize, order: impl Iterator<Item = usize>) -> Vec<T> {
            order.flat_map(|i| list[i * size..(i + 1) * size].iter().copied()).collect()
        }
        Self {
            vertices: order().map(|i| self.vertices[i]).collect(),
            indices: vec![],
            extra: self
                .extra
                .iter()
                .map(|e| Extra {
                    data: match &e.data {
                        ExtraData::F32(v) => ExtraData::F32(pick(v, e.size, order())),
                        ExtraData::U8(v) => ExtraData::U8(pick(v, e.size, order())),
                        ExtraData::I16(v) => ExtraData::I16(pick(v, e.size, order())),
                    },
                    ..*e
                })
                .collect(),
            morphs: self.morphs.iter().map(|m| order().map(|i| m[i]).collect()).collect(),
            sphere: None,
            has: self.has,
            groups: self.groups.clone(),
            morphs_relative: self.morphs_relative,
            later: None,
        }
    }
}

/// `mergeGeometries`: all must have the same attributes.
pub fn merge_geometries(list: &[Geometry]) -> Geometry {
    let first = &list[0];
    let mut out = Geometry {
        has: first.has,
        morphs: vec![vec![]; first.morphs.len()],
        morphs_relative: first.morphs_relative,
        extra: first.extra.iter().map(|e| Extra { data: ExtraData::F32(vec![]), ..*e }).collect(),
        ..Geometry::default()
    };
    for g in list {
        assert!(
            g.has == first.has && g.morphs.len() == first.morphs.len() && g.extra.len() == first.extra.len(),
            "geometries with different attributes"
        );
        let offset = out.vertices.len() as u32;
        out.vertices.extend(&g.vertices);
        out.indices.extend(g.indices.iter().map(|i| i + offset));
        for (a, b) in out.morphs.iter_mut().zip(&g.morphs) {
            a.extend(b);
        }
        for (a, b) in out.extra.iter_mut().zip(&g.extra) {
            match (&mut a.data, &b.data) {
                (ExtraData::F32(a), ExtraData::F32(b)) => a.extend(b),
                _ => panic!("only float attributes are merged"),
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The loops above against the vector arithmetic of three.js, which the
    /// web comparisons cover: same bits, zero signs included.
    #[test]
    fn quick_loops_keep_every_bit() {
        let mut seed = 7u32;
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f64 / 16777216.
        };
        for round in 0..200 {
            let place = |r: f64| if r < 0.1 { 0. } else if r < 0.2 { -0. } else { (r - 0.5) * 1e4 };
            let vertices: Vec<_> = (0..3 + round % 40).map(|_| Vertex::at([0; 3].map(|_| place(next())), [0.; 2])).collect();
            let n = vertices.len();
            let indices = if round % 3 == 0 { vec![] } else { (0..round * 3).map(|_| (next() * n as f64) as u32).collect() };
            let g = Geometry { vertices, indices, ..Geometry::default() };

            let mut b = Box3::default();
            for v in &g.vertices {
                b.expand_by_point(v.p());
            }
            let center = b.get_center();
            let far = g.vertices.iter().fold(0., |far, v| js::max(far, center.distance_to_squared(v.p())));
            let bits = |v: Vector3| [v.x, v.y, v.z].map(f64::to_bits);
            let (sphere, quick) = (g.bounding_sphere(), g.bounding_box());
            assert_eq!([bits(b.min), bits(b.max)], [bits(quick.min), bits(quick.max)]);
            assert_eq!((bits(center), far.sqrt().to_bits()), (bits(sphere.center), sphere.radius.to_bits()));

            // Without indices the cross product is stored, not added to 0.
            let stored = g.indices.is_empty();
            let mut sums = vec![[0f32; 3]; n];
            let corners: Vec<_> = if stored { (0..n as u32 / 3 * 3).collect() } else { g.indices.clone() };
            for t in corners.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|k| g.vertices[t[k] as usize].p());
                let cross = *c.clone().sub(b).cross(*a.clone().sub(b));
                let added = [0, 1, 2].map(|k| if stored { cross } else { *double(sums[t[k] as usize]).add(cross) });
                for k in 0..3 {
                    sums[t[k] as usize] = single([added[k].x, added[k].y, added[k].z]);
                }
            }
            let want: Vec<_> = sums.into_iter().map(|s| *double(s).normalize()).map(|v| single([v.x, v.y, v.z]).map(f32::to_bits)).collect();
            let got: Vec<_> = g.compute_vertex_normals().vertices.iter().map(|v| v.normal.map(f32::to_bits)).collect();
            assert_eq!(want, got);
        }
    }
}
