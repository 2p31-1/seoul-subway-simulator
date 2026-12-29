//! What the scene code hands to the renderer: flat lists of draws whose
//! buffers can be copied to the GPU as they are.
use crate::geom::{Box3, Extra, Geometry, Matrix4, Sphere, Vector3, v3};
use crate::js;
use crate::material::Mat;
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

/// One instance as the GPU reads it: the first three rows of the columns of
/// the model matrix, then the linear colour.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Instance {
    pub columns: [[f32; 3]; 4],
    pub color: [f32; 3],
}
impl Instance {
    pub fn new(m: &Matrix4, color: [f64; 3]) -> Self {
        let e = &m.elements;
        Self {
            columns: std::array::from_fn(|c| std::array::from_fn(|r| e[c * 4 + r] as f32)),
            color: color.map(|v| v as f32),
        }
    }
    pub fn matrix(&self) -> Matrix4 {
        let mut m = Matrix4::new();
        for (c, column) in self.columns.iter().enumerate() {
            for (r, v) in column.iter().enumerate() {
                m.elements[c * 4 + r] = *v as f64;
            }
        }
        m
    }
}

#[inline(always)]
fn wide(v: &[f32; 3]) -> Vector3 {
    v3(v[0] as f64, v[1] as f64, v[2] as f64)
}

/// Vertices of a coach, packed by train/geometry.rs.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CoachVertex {
    pub position: [f32; 3],
    pub uv: [f32; 2],
    /// Normalised. 넷째 수는 셰이더가 읽지 않는다. 하늘 밑에 드러난 면이면 `OUTSIDE`다.
    pub normal: [i16; 4],
    /// Normalised; the fourth number is padding.
    pub color: [u8; 4],
    /// `railFinish`, as integers.
    pub finish: [u8; 4],
    /// `railSlide`, normalised.
    pub slide: [i16; 2],
}
impl CoachVertex {
    const OUTSIDE: i16 = 1;
    /// 밝기 칸이 이보다 크면 등이나 등이 비추는 실내의 면이다.
    const UNLIT: u8 = 4;
    /// 하늘 밑에 드러난 면으로 적는다. 스스로 빛나는 면과 실내의 면은 그대로 둔다.
    pub fn expose(&mut self) {
        if self.finish[2] <= Self::UNLIT {
            self.normal[3] = Self::OUTSIDE;
        }
    }
    pub fn outside(&self) -> bool {
        self.normal[3] == Self::OUTSIDE
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CoachGeometry {
    pub vertices: Vec<CoachVertex>,
    pub indices: Vec<u32>,
    pub sphere: Sphere,
    /// The windscreen wipers among the vertices.
    pub wipers: Vec<Wiper>,
    /// Doors to the next car among them.
    pub leaves: Vec<Leaf>,
}
impl CoachGeometry {
    /// 차 안의 삼각형을 앞에, 하늘 밑의 것을 뒤에 모은 차례와 뒤쪽이 시작하는 자리.
    /// 두 무리 안의 차례는 그대로다.
    pub fn parted(&self) -> (Cow<'_, [u32]>, usize) {
        let outside = |t: &[u32]| t.iter().all(|i| self.vertices[*i as usize].outside());
        let count = self.indices.chunks_exact(3).filter(|t| outside(t)).count() * 3;
        let first = self.indices.len() - count;
        if count == 0 || first == 0 {
            return (Cow::Borrowed(&self.indices), first);
        }
        let mut list = Vec::with_capacity(self.indices.len());
        for side in [false, true] {
            self.indices.chunks_exact(3).filter(|t| outside(t) == side).for_each(|t| list.extend_from_slice(t));
        }
        (Cow::Owned(list), first)
    }
}
/// A door between two cars, as it stands closed.
#[derive(Clone, Debug, PartialEq)]
pub struct Leaf {
    /// The end of the car it is at, as the sign of z.
    pub end: f64,
    /// Metres along x to its pocket.
    pub slide: f64,
    pub vertices: std::ops::Range<usize>,
}
/// A wiper as it is parked. Where it may go follows from the glass.
#[derive(Clone, Debug, PartialEq)]
pub struct Wiper {
    /// From the spindle to the blade: one arm, or the two parallel links that
    /// keep the blade upright.
    pub links: Vec<[[f64; 3]; 2]>,
    pub blade: [[f64; 3]; 2],
    pub vertices: std::ops::Range<usize>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Standard(Arc<Geometry>),
    Coach(Arc<CoachGeometry>),
}
impl Shape {
    pub fn bounding_box(&self) -> Box3 {
        match self {
            Self::Standard(g) => g.bounding_box(),
            Self::Coach(g) => {
                let points: Vec<Vector3> = g.vertices.iter().map(|v| v3(v.position[0] as f64, v.position[1] as f64, v.position[2] as f64)).collect();
                *Box3::default().set_from_points(&points)
            }
        }
    }
}
impl From<Arc<Geometry>> for Shape {
    fn from(g: Arc<Geometry>) -> Self {
        Self::Standard(g)
    }
}
impl From<Geometry> for Shape {
    fn from(g: Geometry) -> Self {
        Self::Standard(Arc::new(g))
    }
}

/// Shown only while the camera is between `near` and `far` of a point.
/// `far` shrinks by the share `hysteresis` while the draw is hidden.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Range {
    pub center: Vector3,
    pub near: f64,
    pub far: f64,
    pub hysteresis: f64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topology {
    Triangles,
    Points,
    Lines,
}

/// One draw call. Draws keep the order in which the web adds its meshes,
/// which settles ties when transparent ones are sorted.
#[derive(Clone, Debug, PartialEq)]
pub struct Draw {
    pub shape: Shape,
    pub material: Mat,
    /// The copy of the material with vertex colours.
    pub vertex_colors: bool,
    /// `customDepthMaterial`, for the shadow of a surface its shader moves.
    pub depth: Option<Mat>,
    /// Empty for a single object placed by its node.
    pub instances: Vec<Instance>,
    /// Attributes per instance that only a special shader reads.
    pub instance_extra: Vec<Extra>,
    /// Weights of the morph targets, for each instance in turn.
    pub morph_weights: Vec<f32>,
    /// Matrices of the bones and colours of each instance in turn, as many
    /// texels for each. See `scene::passengers::rig`.
    pub poses: Vec<[f32; 4]>,
    /// Around all instances, for culling.
    pub sphere: Option<Sphere>,
    /// Index into `Model::nodes`.
    pub node: usize,
    /// Only this group of the geometry.
    pub group: Option<usize>,
    pub topology: Topology,
    pub cast_shadow: bool,
    pub receive_shadow: bool,
    pub culled: bool,
    pub order: f64,
    /// Camera layers as a bit mask.
    pub layers: u32,
    pub range: Option<Range>,
    pub visible: bool,
    /// 역의 등이 비추는 안과, 밤하늘이 비추는 겉. 없으면 모두 모형을 따른다. `stations::night_shell`이 적는다.
    pub night: Option<Arc<NightParts>>,
}
impl Draw {
    pub fn new(shape: impl Into<Shape>, material: Mat) -> Self {
        Self {
            shape: shape.into(),
            material,
            vertex_colors: false,
            depth: None,
            instances: vec![],
            instance_extra: vec![],
            morph_weights: vec![],
            poses: vec![],
            sphere: None,
            node: 0,
            group: None,
            topology: Topology::Triangles,
            cast_shadow: false,
            receive_shadow: false,
            culled: true,
            order: 0.,
            layers: 1,
            range: None,
            visible: true,
            night: None,
        }
    }
    /// An instanced draw with its culling sphere.
    pub fn instanced(shape: &Arc<Geometry>, material: Mat, instances: Vec<Instance>) -> Self {
        let mut out = Self::new(shape.clone(), material);
        out.instances = instances;
        out.bound();
        out
    }
    /// `InstancedMesh.computeBoundingSphere`.
    pub fn bound(&mut self) {
        let base = match &self.shape {
            Shape::Standard(g) => g.sphere.unwrap_or_else(|| g.bounding_sphere()),
            Shape::Coach(g) => g.sphere,
        };
        let mut sphere = Sphere::default();
        for i in &self.instances {
            Reach::new(base, i).cover(&mut sphere, &i.columns[3]);
        }
        self.sphere = Some(sphere);
    }
}

/// The sphere around one instance, all but its place. Instances that differ
/// only in their last column share it.
#[derive(Clone, Copy, Debug)]
pub struct Reach {
    center: Vector3,
    radius: f64,
}
impl Reach {
    #[inline]
    pub fn new(base: Sphere, i: &Instance) -> Self {
        let [x, y, z, _] = &i.columns;
        let (x, y, z) = (wide(x), wide(y), wide(z));
        let (u, v, w) = (base.center.x, base.center.y, base.center.z);
        // `Sphere::apply_matrix4` for a matrix without perspective.
        Self {
            center: v3(x.x * u + y.x * v + z.x * w, x.y * u + y.y * v + z.y * w, x.z * u + y.z * v + z.z * w),
            radius: base.radius * js::max(js::max(x.length_sq(), y.length_sq()), z.length_sq()).sqrt(),
        }
    }
    /// Grow `sphere` to hold the instance at `place`.
    #[inline]
    pub fn cover(&self, sphere: &mut Sphere, place: &[f32; 3]) {
        let t = wide(place);
        let part = Sphere::new(v3(self.center.x + t.x, self.center.y + t.y, self.center.z + t.z), self.radius);
        // Parts well inside the sphere of those before them leave it as
        // it is. The micrometre covers the rounding of `union`.
        let room = sphere.radius - part.radius - 1e-6;
        if part.radius >= 0. && room > 0. && part.center.distance_to_squared(sphere.center) < room * room {
            return;
        }
        sphere.union(part);
    }
}

/// A placement shared by draws that move together.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub parent: Option<usize>,
    pub local: Matrix4,
    pub visible: bool,
}
/// A chunk of track, a station, a car: everything that comes and goes as
/// one. Node 0 stands still at the origin of the world.
#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub nodes: Vec<Node>,
    pub draws: Vec<Draw>,
    /// Signs to release with `Surfaces::drop_sign` when the model goes.
    pub signs: Vec<Mat>,
    /// 지붕 밑이나 차 안의 것. 밤에도 등이 비추므로 하늘의 빛으로 바꾸지 않는다.
    pub sheltered: bool,
}
impl Default for Model {
    fn default() -> Self {
        Self { nodes: vec![Node { parent: None, local: Matrix4::new(), visible: true }], draws: vec![], signs: vec![], sheltered: false }
    }
}
impl Model {
    pub fn under_roof(mut self) -> Self {
        self.sheltered = true;
        self
    }
    /// 고른 그리기의 차체를 모두 하늘 밑에 드러난 것으로 적는다. 함께 쓰는 모양은 계속 함께 쓴다.
    pub fn expose(&mut self, chosen: impl Fn(usize, &Draw) -> bool) {
        let mut done: HashMap<*const CoachGeometry, Arc<CoachGeometry>> = HashMap::new();
        for (i, draw) in self.draws.iter_mut().enumerate() {
            if !chosen(i, draw) {
                continue;
            }
            let Shape::Coach(shape) = &mut draw.shape else { continue };
            let made = done.entry(Arc::as_ptr(shape)).or_insert_with(|| {
                let mut made = CoachGeometry::clone(shape);
                made.vertices.iter_mut().for_each(CoachVertex::expose);
                Arc::new(made)
            });
            *shape = made.clone();
        }
    }
    pub fn node(&mut self, parent: usize, local: Matrix4) -> usize {
        self.nodes.push(Node { parent: Some(parent), local, visible: true });
        self.nodes.len() - 1
    }
    /// Returns the index of the draw, for later updates.
    pub fn push(&mut self, draw: Draw) -> usize {
        self.draws.push(draw);
        self.draws.len() - 1
    }
    /// Add another model under a node.
    pub fn append(&mut self, parent: usize, other: Model) {
        let (nodes, at) = (self.nodes.len(), other.nodes);
        // The root of the other model becomes the given node.
        let map = |i: usize| if i == 0 { parent } else { nodes + i - 1 };
        for n in at.into_iter().skip(1) {
            self.nodes.push(Node { parent: n.parent.map(map), ..n });
        }
        self.signs.extend(other.signs);
        self.draws.extend(other.draws.into_iter().map(|d| Draw { node: map(d.node), ..d }));
    }
    pub fn world(&self, node: usize) -> Matrix4 {
        let n = &self.nodes[node];
        match n.parent {
            None => n.local,
            Some(p) => *Matrix4::new().multiply_matrices(self.world(p), n.local),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ModelId(pub u64);
/// Implemented by the renderer. Models are built on worker threads and
/// handed over whole; later calls change them in place.
///
/// In a frame of driving only a handful of material values and instance
/// buffers change. The calls keep those apart from anything that makes new
/// buffers, pipelines or draw lists: only `insert` and `remove` do that,
/// and `Surfaces::changed` says which materials are new in structure.
/// Some triangles of an instanced draw, for some of its instances: both from
/// the first to the one after the last, the triangles as places in the list of
/// indices.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub indices: [u32; 2],
    pub instances: [u32; 2],
}

/// 밤에 다른 빛을 받는 두 무리. 합치면 그리기 전체다.
#[derive(Clone, Debug, PartialEq)]
pub struct NightParts {
    /// 역의 등이 비추는 것.
    pub inside: Vec<Part>,
    /// 밤하늘이 비추는 것.
    pub outside: Vec<Part>,
    /// 눈이 높이 오르면 밤하늘의 빛으로 옮겨 가는 것.
    pub rising: Vec<Rising>,
    /// 비치는 것이라 색인의 차례대로 그린다.
    pub ordered: bool,
}

/// 밑에서도 같은 면이 보여, 눈의 높이로 받을 빛을 정하는 것. 눈이 `from`보다 낮으면 역의 등만 받고,
/// `to`까지 오르는 동안 등의 몫이 `least`로 고르게 줄어든다.
#[derive(Clone, Debug, PartialEq)]
pub struct Rising {
    pub parts: Vec<Part>,
    pub from: f64,
    pub to: f64,
    pub least: f64,
}
impl Rising {
    /// 눈의 높이가 `eye`일 때 역의 등을 받는 몫.
    pub fn lamps(&self, eye: f64) -> f64 {
        let t = ((eye - self.from) / (self.to - self.from)).clamp(0., 1.);
        1. - (1. - self.least) * t * t * (3. - 2. * t)
    }
}

pub trait SceneSink {
    /// A new scene with its table of materials, before any `insert`. What
    /// is left of the last scene goes.
    fn begin(&mut self, _kit: &std::sync::Arc<crate::material::Surfaces>) {}
    /// The model is moved in, so its buffers can go straight to the GPU.
    fn insert(&mut self, model: Model) -> ModelId;
    fn remove(&mut self, id: ModelId);
    fn set_transform(&mut self, id: ModelId, node: usize, local: &Matrix4);
    fn set_node_visible(&mut self, id: ModelId, node: usize, visible: bool);
    /// 밤에 그 마디 아래의 겉면이 역의 등을 받는 몫. 0이면 밤하늘만, 1이면 등만 받는다.
    fn set_node_shade(&mut self, _id: ModelId, _node: usize, _share: f64) {}
    fn set_draw_visible(&mut self, id: ModelId, draw: usize, visible: bool);
    /// `castShadow` and `receiveShadow` of a draw already shown. The default
    /// body only serves the recorders in tests that never get the call.
    fn set_draw_shadow(&mut self, _id: ModelId, _draw: usize, _cast: bool, _receive: bool) {
        unimplemented!("set_draw_shadow")
    }
    /// Overwrite vertices of a coach from `first` on. Every draw with the same
    /// shape shows them.
    fn write_vertices(&mut self, _id: ModelId, _draw: usize, _first: usize, _vertices: &[CoachVertex]) {}
    /// Overwrite instances from `first` on.
    fn write_instances(&mut self, id: ModelId, draw: usize, first: usize, instances: &[Instance]);
    /// Whether the renderer follows things from one frame to the next, and
    /// wants [`SceneSink::name_instances`].
    fn follows(&self) -> bool {
        false
    }
    /// Who the instances are that `write_instances` is about to bring, all of
    /// them from the first on. Only for lists that change their order.
    fn name_instances(&mut self, _id: ModelId, _draw: usize, _who: &[u64]) {}
    /// Draw only the first `count` instances.
    fn set_instance_count(&mut self, id: ModelId, draw: usize, count: usize);
    fn write_morph_weights(&mut self, id: ModelId, draw: usize, weights: &[f32]);
    /// Overwrite the poses of the first instances. Recorders in tests may
    /// leave them out.
    fn write_poses(&mut self, _id: ModelId, _draw: usize, _poses: &[[f32; 4]]) {}
    /// From now on a draw shows only `seen`, and casts the shadows of
    /// `thrown`. Many shapes in one geometry cost hardly more than one this
    /// way. Recorders in tests may leave them out.
    fn set_parts(&mut self, _id: ModelId, _draw: usize, _seen: &[Part], _thrown: &[Part]) {}
    /// Replace part of a canvas texture: x, y, width and height from the
    /// top left, and tightly packed RGBA8 rows.
    fn write_texture(&mut self, texture: u64, rect: [u32; 4], pixels: &[u8]);
    /// Textures of this frame which are still being drawn. The renderer asks
    /// for them when it has recorded everything else.
    fn write_late(&mut self, late: std::sync::Arc<dyn LateTextures>) {
        _ = late.finish(&mut |texture, rect, pixels| self.write_texture(texture, rect, pixels));
    }
}

/// Parts of textures drawn on another thread while the frame is made.
pub trait LateTextures: Send + Sync {
    /// Wait for what belongs to this frame and pass it to `write`, which
    /// takes the arguments of `SceneSink::write_texture`. False if some of it
    /// took too long and has to go with a later frame.
    fn finish(&self, write: &mut dyn FnMut(u64, [u32; 4], &[u8])) -> bool;
}

/// Skipping the parts inside the sphere must not change a bit of it.
#[test]
fn bound_is_the_union_of_every_part() {
    use crate::geom::{Color, Euler, IcosahedronGeometry, Quaternion};
    use crate::scene::geometry::random;
    let shape = Arc::new(IcosahedronGeometry(1., 0).translate(0.3, -0.2, 0.1).bound());
    for round in 0..400 {
        let r = random(round as f64 * 77.);
        // From a cluster to a chunk far from the origin.
        let (far, spread) = ([0., 1e3, 2e5][round % 3], [0.01, 1., 60.][round / 3 % 3]);
        let place = || far + (r.next() - 0.5) * spread;
        let parts: Vec<_> = (0..300)
            .map(|_| {
                let at = v3(place(), place() * 0.1, place());
                let turn = *Quaternion::default().set_from_euler(Euler::new(r.next() * 6., r.next() * 6., r.next()));
                let size = v3(r.next() * 0.1, r.next() * spread * 0.02, r.next());
                Instance::new(Matrix4::new().compose(at, turn, size), Color::default().to_array())
            })
            .collect();
        let mut plain = Sphere::default();
        parts.iter().for_each(|i| drop(plain.union(*shape.sphere.unwrap().apply_matrix4(i.matrix()))));
        assert_eq!(Draw::instanced(&shape, Mat::BASE, parts).sphere, Some(plain), "round {round}");
    }
}

#[cfg(test)]
mod outside {
    use super::*;

    fn corner(x: f32, glow: u8) -> CoachVertex {
        CoachVertex { position: [x, 0., 0.], uv: [0.; 2], normal: [0; 4], color: [255; 4], finish: [0, 0, glow, 0], slide: [0; 2] }
    }
    /// 삼각형마다 정점 셋.
    fn shape(glows: &[u8]) -> CoachGeometry {
        let vertices: Vec<_> = glows.iter().enumerate().flat_map(|(k, glow)| [k as f32; 3].map(|x| corner(x, *glow))).collect();
        CoachGeometry { indices: (0..vertices.len() as u32).collect(), vertices, ..Default::default() }
    }

    #[test]
    fn faces_part_without_losing_their_order() {
        let mut g = shape(&[0; 5]);
        assert_eq!(g.parted().1, 15);
        for k in [0, 1, 2, 9, 10, 11] {
            g.vertices[k].expose();
        }
        // 한 모서리만 적힌 삼각형은 차 안의 것이다.
        g.vertices[6].expose();
        let (list, first) = g.parted();
        assert_eq!((&list[..], first), (&[3, 4, 5, 6, 7, 8, 12, 13, 14, 0, 1, 2, 9, 10, 11][..], 9));
        g.vertices.iter_mut().for_each(CoachVertex::expose);
        assert_eq!(g.parted().1, 0);
        assert_eq!(&g.parted().0[..], &g.indices[..]);
    }
    #[test]
    fn a_model_keeps_shared_shapes_and_lamps() {
        let shared = Arc::new(shape(&[0, 5, 255]));
        let mut model = Model::default();
        for _ in 0..3 {
            model.push(Draw::new(Shape::Coach(shared.clone()), Mat(0)));
        }
        model.expose(|i, _| i < 2);
        let at = |i: usize| match &model.draws[i].shape {
            Shape::Coach(g) => g,
            _ => panic!(),
        };
        assert!(Arc::ptr_eq(at(0), at(1)) && Arc::ptr_eq(at(2), &shared));
        assert_eq!((at(0).parted().1, at(2).parted().1), (6, 9));
    }
}
