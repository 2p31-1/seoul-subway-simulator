use super::{
    Box3, BufferAttribute, BufferGeometry, Color, Euler, InstancedBufferAttribute, Material, Matrix4, Order, PerspectiveCamera, Quaternion,
    Sphere, Texture, Vector2, Vector3, v3,
};
use std::any::Any;
use std::cell::{Cell, Ref, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};

/// Any object of the scene tree: a shared handle. Plain fields are cells:
/// `mesh.position.set(v3(0., 1., 0.))`, `mesh.visible.set(false)`.
/// Rotation and quaternion follow each other, so they have setters.
#[derive(Clone)]
pub struct Object3D(Rc<Node>);
pub struct Node {
    pub id: u32,
    pub name: RefCell<String>,
    pub kind: Kind,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Object3D>>,
    pub up: Cell<Vector3>,
    pub position: Cell<Vector3>,
    rotation: Cell<Euler>,
    quaternion: Cell<Quaternion>,
    pub scale: Cell<Vector3>,
    pub matrix: Cell<Matrix4>,
    pub matrix_world: Cell<Matrix4>,
    pub matrix_auto_update: Cell<bool>,
    pub matrix_world_auto_update: Cell<bool>,
    pub matrix_world_needs_update: Cell<bool>,
    /// `layers.mask`.
    pub layers: Cell<u32>,
    pub visible: Cell<bool>,
    pub cast_shadow: Cell<bool>,
    pub receive_shadow: Cell<bool>,
    pub frustum_culled: Cell<bool>,
    pub render_order: Cell<f64>,
    pub custom_depth_material: RefCell<Option<Material>>,
    pub user_data: RefCell<HashMap<String, Rc<dyn Any>>>,
    pub disposed: Cell<bool>,
}
impl std::ops::Deref for Object3D {
    type Target = Node;
    fn deref(&self) -> &Node {
        &self.0
    }
}
impl PartialEq for Object3D {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
impl std::fmt::Debug for Object3D {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}#{} {:?}", self.type_name(), self.id, self.name.borrow())
    }
}

pub enum Kind {
    Object,
    Group,
    Scene(Scene),
    Mesh(Mesh),
    Instanced(Mesh, Instances),
    Points(Mesh),
    Line(Mesh),
    LineSegments(Mesh),
    Sprite(Mesh),
    Lod(Lod),
    Light(Light),
    Camera(PerspectiveCamera),
}
#[derive(Default)]
pub struct Scene {
    pub background: RefCell<Option<Background>>,
    pub background_intensity: Cell<f64>,
    pub background_blurriness: Cell<f64>,
    pub background_rotation: Cell<Euler>,
    pub environment: RefCell<Option<Texture>>,
    pub environment_intensity: Cell<f64>,
    pub environment_rotation: Cell<Euler>,
    /// Colour and density of `FogExp2`.
    pub fog: Cell<Option<(Color, f64)>>,
}
#[derive(Clone)]
pub enum Background {
    Color(Color),
    Texture(Texture),
}
pub struct Mesh {
    pub geometry: RefCell<BufferGeometry>,
    /// One material, or the list for the groups of the geometry.
    pub materials: RefCell<Vec<Material>>,
    /// Whether `material` is an array.
    pub multi: Cell<bool>,
    pub morph_target_influences: RefCell<Option<Vec<f64>>>,
}
pub struct Instances {
    pub matrix: RefCell<BufferAttribute>,
    pub color: RefCell<Option<BufferAttribute>>,
    pub count: Cell<usize>,
    pub bounding_box: Cell<Option<Box3>>,
    pub bounding_sphere: Cell<Option<Sphere>>,
    /// Width, and the rows of `morphTexture`.
    pub morph: RefCell<Option<(usize, Vec<f32>)>>,
    pub morph_version: Cell<u32>,
}
#[derive(Default)]
pub struct Lod {
    pub levels: RefCell<Vec<LodLevel>>,
    pub auto_update: Cell<bool>,
    pub current: Cell<usize>,
}
#[derive(Clone)]
pub struct LodLevel {
    pub distance: f64,
    pub hysteresis: f64,
    pub object: Object3D,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightKind {
    Ambient,
    Hemisphere,
    Directional,
    Spot,
    Point,
}
pub struct Light {
    pub kind: LightKind,
    pub color: Cell<Color>,
    pub ground_color: Cell<Color>,
    pub intensity: Cell<f64>,
    pub distance: Cell<f64>,
    pub decay: Cell<f64>,
    pub angle: Cell<f64>,
    pub penumbra: Cell<f64>,
    pub target: Option<Object3D>,
    pub shadow: LightShadow,
}
#[derive(Default)]
pub struct LightShadow {
    pub map_size: Cell<Vector2>,
    pub bias: Cell<f64>,
    pub normal_bias: Cell<f64>,
    pub radius: Cell<f64>,
    /// left, right, top, bottom, near, far
    pub camera: Cell<[f64; 6]>,
}

thread_local!(static NEXT: Cell<u32> = const { Cell::new(0) });

/// `new T.Object3D()`.
#[allow(non_snake_case)]
pub fn Object3D() -> Object3D {
    Object3D::new(Kind::Object)
}
/// `new T.Group()`.
#[allow(non_snake_case)]
pub fn Group() -> Object3D {
    Object3D::new(Kind::Group)
}
/// `new T.Scene()`.
#[allow(non_snake_case)]
pub fn Scene() -> Object3D {
    Object3D::new(Kind::Scene(Scene {
        background_intensity: Cell::new(1.),
        environment_intensity: Cell::new(1.),
        ..Scene::default()
    }))
}
fn mesh_of(geometry: &BufferGeometry, materials: Vec<Material>, multi: bool) -> Mesh {
    let targets = geometry.morph_attributes.borrow().first().map(|m| vec![0.; m.1.len()]);
    Mesh {
        geometry: RefCell::new(geometry.clone()),
        materials: RefCell::new(materials),
        multi: Cell::new(multi),
        morph_target_influences: RefCell::new(targets),
    }
}
/// `new T.Mesh(geometry, material)`.
#[allow(non_snake_case)]
pub fn Mesh(geometry: &BufferGeometry, material: &Material) -> Object3D {
    Object3D::new(Kind::Mesh(mesh_of(geometry, vec![material.clone()], false)))
}
/// `new T.Mesh(geometry, [material, …])`.
#[allow(non_snake_case)]
pub fn MultiMesh(geometry: &BufferGeometry, materials: &[Material]) -> Object3D {
    Object3D::new(Kind::Mesh(mesh_of(geometry, materials.to_vec(), true)))
}
/// `new T.Points(geometry, material)`.
#[allow(non_snake_case)]
pub fn Points(geometry: &BufferGeometry, material: &Material) -> Object3D {
    Object3D::new(Kind::Points(mesh_of(geometry, vec![material.clone()], false)))
}
/// `new T.InstancedMesh(geometry, material, count)`.
#[allow(non_snake_case)]
pub fn InstancedMesh(geometry: &BufferGeometry, material: &Material, count: usize) -> Object3D {
    InstancedMultiMesh(geometry, std::slice::from_ref(material), count, false)
}
#[allow(non_snake_case)]
pub fn InstancedMultiMesh(geometry: &BufferGeometry, materials: &[Material], count: usize, multi: bool) -> Object3D {
    let identity = Matrix4::new().elements.map(|e| e as f32);
    Object3D::new(Kind::Instanced(
        mesh_of(geometry, materials.to_vec(), multi),
        Instances {
            matrix: RefCell::new(InstancedBufferAttribute(identity.repeat(count), 16)),
            color: RefCell::default(),
            count: Cell::new(count),
            bounding_box: Cell::default(),
            bounding_sphere: Cell::default(),
            morph: RefCell::default(),
            morph_version: Cell::new(0),
        },
    ))
}
/// `new T.LOD()`.
#[allow(non_snake_case)]
pub fn LOD() -> Object3D {
    Object3D::new(Kind::Lod(Lod { auto_update: Cell::new(true), ..Lod::default() }))
}
fn light(kind: LightKind, color: Color, intensity: f64) -> Light {
    let aimed = matches!(kind, LightKind::Directional | LightKind::Spot);
    Light {
        kind,
        color: Cell::new(color),
        ground_color: Cell::new(super::rgb(0., 0., 0.)),
        intensity: Cell::new(intensity),
        distance: Cell::new(0.),
        decay: Cell::new(0.),
        angle: Cell::new(0.),
        penumbra: Cell::new(0.),
        target: aimed.then(Object3D),
        shadow: LightShadow {
            map_size: Cell::new(Vector2::new(512., 512.)),
            radius: Cell::new(1.),
            camera: Cell::new([-5., 5., 5., -5., 0.5, 500.]),
            ..LightShadow::default()
        },
    }
}
#[allow(non_snake_case)]
pub fn HemisphereLight(sky: Color, ground: Color, intensity: f64) -> Object3D {
    let l = light(LightKind::Hemisphere, sky, intensity);
    l.ground_color.set(ground);
    let out = Object3D::new(Kind::Light(l));
    out.position.set(v3(0., 1., 0.));
    out.update_matrix();
    out
}
#[allow(non_snake_case)]
pub fn DirectionalLight(color: Color, intensity: f64) -> Object3D {
    let out = Object3D::new(Kind::Light(light(LightKind::Directional, color, intensity)));
    out.position.set(v3(0., 1., 0.));
    out.update_matrix();
    out
}
#[allow(non_snake_case)]
pub fn SpotLight(color: Color, intensity: f64, distance: f64, angle: f64, penumbra: f64, decay: f64) -> Object3D {
    let l = light(LightKind::Spot, color, intensity);
    l.distance.set(distance);
    l.angle.set(angle);
    l.penumbra.set(penumbra);
    l.decay.set(decay);
    let out = Object3D::new(Kind::Light(l));
    out.position.set(v3(0., 1., 0.));
    out.update_matrix();
    out
}
#[allow(non_snake_case)]
pub fn PointLight(color: Color, intensity: f64, distance: f64, decay: f64) -> Object3D {
    let l = light(LightKind::Point, color, intensity);
    l.distance.set(distance);
    l.decay.set(decay);
    Object3D::new(Kind::Light(l))
}

impl Object3D {
    pub fn new(kind: Kind) -> Self {
        let id = NEXT.get();
        NEXT.set(id + 1);
        Self(Rc::new(Node {
            id,
            name: RefCell::default(),
            kind,
            parent: RefCell::default(),
            children: RefCell::default(),
            up: Cell::new(v3(0., 1., 0.)),
            position: Cell::default(),
            rotation: Cell::default(),
            quaternion: Cell::default(),
            scale: Cell::new(v3(1., 1., 1.)),
            matrix: Cell::default(),
            matrix_world: Cell::default(),
            matrix_auto_update: Cell::new(true),
            matrix_world_auto_update: Cell::new(true),
            matrix_world_needs_update: Cell::new(false),
            layers: Cell::new(1),
            visible: Cell::new(true),
            cast_shadow: Cell::new(false),
            receive_shadow: Cell::new(false),
            frustum_culled: Cell::new(true),
            render_order: Cell::new(0.),
            custom_depth_material: RefCell::default(),
            user_data: RefCell::default(),
            disposed: Cell::new(false),
        }))
    }
    pub fn type_name(&self) -> &'static str {
        match &self.kind {
            Kind::Object => "Object3D",
            Kind::Group => "Group",
            Kind::Scene(_) => "Scene",
            // InstancedMesh leaves `type` alone.
            Kind::Mesh(_) | Kind::Instanced(..) => "Mesh",
            Kind::Points(_) => "Points",
            Kind::Line(_) => "Line",
            Kind::LineSegments(_) => "LineSegments",
            Kind::Sprite(_) => "Sprite",
            Kind::Lod(_) => "LOD",
            Kind::Light(l) => match l.kind {
                LightKind::Ambient => "AmbientLight",
                LightKind::Hemisphere => "HemisphereLight",
                LightKind::Directional => "DirectionalLight",
                LightKind::Spot => "SpotLight",
                LightKind::Point => "PointLight",
            },
            Kind::Camera(_) => "PerspectiveCamera",
        }
    }
    pub fn set_name(&self, name: &str) -> &Self {
        *self.name.borrow_mut() = name.into();
        self
    }

    // --- the parts of one kind; they panic on another ---
    /// Geometry and material of a mesh, instanced mesh, points or line.
    pub fn mesh(&self) -> &Mesh {
        self.try_mesh().unwrap_or_else(|| panic!("{self:?} is not a mesh"))
    }
    pub fn try_mesh(&self) -> Option<&Mesh> {
        match &self.kind {
            Kind::Mesh(m)
            | Kind::Instanced(m, _)
            | Kind::Points(m)
            | Kind::Line(m)
            | Kind::LineSegments(m)
            | Kind::Sprite(m) => Some(m),
            _ => None,
        }
    }
    /// `isMesh`.
    pub fn is_mesh(&self) -> bool {
        matches!(self.kind, Kind::Mesh(_) | Kind::Instanced(..))
    }
    pub fn instances(&self) -> &Instances {
        self.try_instances().unwrap_or_else(|| panic!("{self:?} is not instanced"))
    }
    pub fn try_instances(&self) -> Option<&Instances> {
        if let Kind::Instanced(_, i) = &self.kind { Some(i) } else { None }
    }
    pub fn lod(&self) -> &Lod {
        let Kind::Lod(l) = &self.kind else { panic!("{self:?} is not a LOD") };
        l
    }
    pub fn light(&self) -> &Light {
        let Kind::Light(l) = &self.kind else { panic!("{self:?} is not a light") };
        l
    }
    pub fn scene(&self) -> &Scene {
        let Kind::Scene(s) = &self.kind else { panic!("{self:?} is not a scene") };
        s
    }
    pub fn camera(&self) -> &PerspectiveCamera {
        let Kind::Camera(c) = &self.kind else { panic!("{self:?} is not a camera") };
        c
    }
    pub fn geometry(&self) -> BufferGeometry {
        self.mesh().geometry.borrow().clone()
    }
    pub fn set_geometry(&self, geometry: &BufferGeometry) {
        *self.mesh().geometry.borrow_mut() = geometry.clone();
    }
    /// The single material.
    pub fn material(&self) -> Material {
        self.mesh().materials.borrow()[0].clone()
    }
    pub fn set_material(&self, material: &Material) {
        let m = self.mesh();
        *m.materials.borrow_mut() = vec![material.clone()];
        m.multi.set(false);
    }

    // --- transform ---
    pub fn rotation(&self) -> Euler {
        self.rotation.get()
    }
    pub fn quaternion(&self) -> Quaternion {
        self.quaternion.get()
    }
    pub fn set_euler(&self, e: Euler) -> &Self {
        self.rotation.set(e);
        self.quaternion.set(*Quaternion::default().set_from_euler(e));
        self
    }
    /// `rotation.set(x, y, z)`, keeping the order.
    pub fn set_rotation(&self, x: f64, y: f64, z: f64) -> &Self {
        self.set_euler(Euler::ordered(x, y, z, self.rotation.get().order))
    }
    /// `rotation.set(x, y, z, order)`.
    pub fn set_rotation_order(&self, x: f64, y: f64, z: f64, order: Order) -> &Self {
        self.set_euler(Euler::ordered(x, y, z, order))
    }
    pub fn set_rotation_x(&self, x: f64) -> &Self {
        self.set_euler(Euler { x, ..self.rotation.get() })
    }
    pub fn set_rotation_y(&self, y: f64) -> &Self {
        self.set_euler(Euler { y, ..self.rotation.get() })
    }
    pub fn set_rotation_z(&self, z: f64) -> &Self {
        self.set_euler(Euler { z, ..self.rotation.get() })
    }
    pub fn set_quaternion(&self, q: Quaternion) -> &Self {
        self.quaternion.set(q);
        let order = self.rotation.get().order;
        self.rotation.set(*Euler::default().set_from_quaternion(q, order));
        self
    }
    pub fn set_position(&self, x: f64, y: f64, z: f64) -> &Self {
        self.position.set(v3(x, y, z));
        self
    }
    pub fn set_scale(&self, x: f64, y: f64, z: f64) -> &Self {
        self.scale.set(v3(x, y, z));
        self
    }
    pub fn rotate_on_axis(&self, axis: Vector3, angle: f64) -> &Self {
        let turn = *Quaternion::default().set_from_axis_angle(axis, angle);
        self.set_quaternion(*self.quaternion().multiply(turn))
    }
    pub fn rotate_x(&self, angle: f64) -> &Self {
        self.rotate_on_axis(v3(1., 0., 0.), angle)
    }
    pub fn rotate_y(&self, angle: f64) -> &Self {
        self.rotate_on_axis(v3(0., 1., 0.), angle)
    }
    pub fn rotate_z(&self, angle: f64) -> &Self {
        self.rotate_on_axis(v3(0., 0., 1.), angle)
    }
    pub fn translate_on_axis(&self, axis: Vector3, distance: f64) -> &Self {
        let step = *axis.clone().apply_quaternion(self.quaternion()).multiply_scalar(distance);
        self.position.set(*self.position.get().add(step));
        self
    }
    pub fn translate_x(&self, d: f64) -> &Self {
        self.translate_on_axis(v3(1., 0., 0.), d)
    }
    pub fn translate_y(&self, d: f64) -> &Self {
        self.translate_on_axis(v3(0., 1., 0.), d)
    }
    pub fn translate_z(&self, d: f64) -> &Self {
        self.translate_on_axis(v3(0., 0., 1.), d)
    }
    pub fn apply_matrix4(&self, m: Matrix4) {
        if self.matrix_auto_update.get() {
            self.update_matrix();
        }
        self.matrix.set(*self.matrix.get().premultiply(m));
        let (position, q, scale) = self.matrix.get().decompose();
        self.position.set(position);
        self.set_quaternion(q);
        self.scale.set(scale);
    }
    pub fn look_at(&self, target: Vector3) {
        self.update_world_matrix(true, false);
        let position = *Vector3::default().set_from_matrix_position(self.matrix_world.get());
        let up = self.up.get();
        let mut m = Matrix4::new();
        if matches!(self.kind, Kind::Camera(_) | Kind::Light(_)) {
            m.look_at(position, target, up);
        } else {
            m.look_at(target, position, up);
        }
        self.set_quaternion(*Quaternion::default().set_from_rotation_matrix(m));
        if let Some(parent) = self.parent() {
            m.extract_rotation(parent.matrix_world.get());
            let q = *Quaternion::default().set_from_rotation_matrix(m).invert();
            self.set_quaternion(*self.quaternion().premultiply(q));
        }
    }
    pub fn update_matrix(&self) {
        self.matrix.set(*Matrix4::new().compose(self.position.get(), self.quaternion(), self.scale.get()));
        self.matrix_world_needs_update.set(true);
    }
    fn refresh_world(&self, force: bool) -> bool {
        if self.matrix_auto_update.get() {
            self.update_matrix();
        }
        if !self.matrix_world_needs_update.get() && !force {
            return force;
        }
        if self.matrix_world_auto_update.get() {
            let world = match self.parent() {
                None => self.matrix.get(),
                Some(p) => *Matrix4::new().multiply_matrices(p.matrix_world.get(), self.matrix.get()),
            };
            self.matrix_world.set(world);
        }
        self.matrix_world_needs_update.set(false);
        true
    }
    /// Cameras keep the inverse of their world matrix as well.
    fn refresh_camera(&self) {
        if let Kind::Camera(c) = &self.kind {
            c.matrix_world_inverse.set(c.view(self.matrix_world.get()));
        }
    }
    pub fn update_matrix_world(&self, force: bool) {
        let force = self.refresh_world(force);
        for child in self.children.borrow().iter() {
            child.update_matrix_world(force);
        }
        self.refresh_camera();
    }
    pub fn update_world_matrix(&self, parents: bool, children: bool) {
        self.update_world(parents, children, false);
    }
    fn update_world(&self, parents: bool, children: bool, force: bool) {
        if parents && let Some(p) = self.parent() {
            p.update_world(true, false, false);
        }
        let force = self.refresh_world(force);
        if children {
            for child in self.children.borrow().iter() {
                child.update_world(false, true, force);
            }
        }
        self.refresh_camera();
    }
    pub fn local_to_world(&self, mut v: Vector3) -> Vector3 {
        self.update_world_matrix(true, false);
        *v.apply_matrix4(self.matrix_world.get())
    }
    pub fn world_to_local(&self, mut v: Vector3) -> Vector3 {
        self.update_world_matrix(true, false);
        *v.apply_matrix4(*self.matrix_world.get().invert())
    }
    pub fn get_world_position(&self) -> Vector3 {
        self.update_world_matrix(true, false);
        *Vector3::default().set_from_matrix_position(self.matrix_world.get())
    }
    pub fn get_world_quaternion(&self) -> Quaternion {
        self.update_world_matrix(true, false);
        self.matrix_world.get().decompose().1
    }
    /// Cameras look along their negative z axis.
    pub fn get_world_direction(&self) -> Vector3 {
        self.update_world_matrix(true, false);
        let e = self.matrix_world.get().elements;
        let mut v = *v3(e[8], e[9], e[10]).normalize();
        if matches!(self.kind, Kind::Camera(_)) {
            v.negate();
        }
        v
    }

    // --- tree ---
    pub fn parent(&self) -> Option<Object3D> {
        self.parent.borrow().upgrade().map(Object3D)
    }
    pub fn children(&self) -> Ref<'_, Vec<Object3D>> {
        self.children.borrow()
    }
    pub fn add(&self, child: &Object3D) -> &Self {
        assert!(self != child, "an object cannot be its own child");
        child.remove_from_parent();
        *child.parent.borrow_mut() = Rc::downgrade(&self.0);
        self.children.borrow_mut().push(child.clone());
        self
    }
    pub fn remove(&self, child: &Object3D) -> &Self {
        let at = self.children.borrow().iter().position(|c| c == child);
        if let Some(i) = at {
            *child.parent.borrow_mut() = Weak::new();
            self.children.borrow_mut().remove(i);
        }
        self
    }
    pub fn remove_from_parent(&self) -> &Self {
        if let Some(p) = self.parent() {
            p.remove(self);
        }
        self
    }
    pub fn clear(&self) -> &Self {
        for child in self.children.take() {
            *child.parent.borrow_mut() = Weak::new();
        }
        self
    }
    /// Move a child here without changing where it stands in the world.
    pub fn attach(&self, child: &Object3D) -> &Self {
        self.update_world_matrix(true, false);
        let mut m = *self.matrix_world.get().invert();
        if let Some(p) = child.parent() {
            p.update_world_matrix(true, false);
            m.multiply(p.matrix_world.get());
        }
        child.apply_matrix4(m);
        self.add(child);
        child.update_world_matrix(false, true);
        self
    }
    pub fn traverse(&self, call: &mut dyn FnMut(&Object3D)) {
        call(self);
        // The list is copied so the callback may change the tree.
        for child in self.children.borrow().clone() {
            child.traverse(call);
        }
    }
    pub fn traverse_visible(&self, call: &mut dyn FnMut(&Object3D)) {
        if !self.visible.get() {
            return;
        }
        call(self);
        for child in self.children.borrow().clone() {
            child.traverse_visible(call);
        }
    }
    pub fn get_object_by_name(&self, name: &str) -> Option<Object3D> {
        if *self.name.borrow() == name {
            return Some(self.clone());
        }
        self.children.borrow().iter().find_map(|c| c.get_object_by_name(name))
    }

    // --- instanced meshes ---
    pub fn set_matrix_at(&self, i: usize, m: &Matrix4) {
        let a = self.instances().matrix.borrow();
        let mut a = a.f32_mut();
        for (slot, e) in a.iter_mut().skip(i * 16).zip(m.elements) {
            *slot = e as f32;
        }
    }
    pub fn get_matrix_at(&self, i: usize) -> Matrix4 {
        let a = self.instances().matrix.borrow();
        let a = a.f32();
        Matrix4 { elements: std::array::from_fn(|k| a[i * 16 + k] as f64) }
    }
    pub fn set_color_at(&self, i: usize, c: Color) {
        let inst = self.instances();
        let room = inst.matrix.borrow().count();
        let mut color = inst.color.borrow_mut();
        let a = color.get_or_insert_with(|| InstancedBufferAttribute(vec![1f32; room * 3], 3));
        a.set_xyz(i, c.r, c.g, c.b);
    }
    pub fn get_color_at(&self, i: usize) -> Color {
        match &*self.instances().color.borrow() {
            None => Color::default(),
            Some(a) => super::rgb(a.get_x(i), a.get_y(i), a.get_z(i)),
        }
    }
    /// `instanceMatrix.needsUpdate = true`.
    pub fn matrices_changed(&self) {
        self.instances().matrix.borrow().needs_update();
    }
    /// `instanceColor!.needsUpdate = true`.
    pub fn colors_changed(&self) {
        if let Some(a) = &*self.instances().color.borrow() {
            a.needs_update();
        }
    }
    /// `setMorphAt(i, {morphTargetInfluences})`.
    pub fn set_morph_at(&self, i: usize, influences: &[f64]) {
        let inst = self.instances();
        let width = influences.len() + 1;
        let mut morph = inst.morph.borrow_mut();
        let (_, rows) = morph.get_or_insert_with(|| (width, vec![0.; width * inst.count.get()]));
        let sum = influences.iter().fold(0., |a, b| a + b);
        let relative = self.mesh().geometry.borrow().morph_targets_relative.get();
        let row = &mut rows[i * width..(i + 1) * width];
        row[0] = if relative { 1. } else { 1. - sum } as f32;
        for (slot, v) in row[1..].iter_mut().zip(influences) {
            *slot = *v as f32;
        }
    }
    /// `morphTexture!.needsUpdate = true`.
    pub fn morphs_changed(&self) {
        let v = &self.instances().morph_version;
        v.set(v.get() + 1);
    }
    /// For an instanced mesh: the sphere around all instances.
    pub fn compute_bounding_sphere(&self) -> Sphere {
        let g = self.geometry();
        let base = g.bounding_sphere.get().unwrap_or_else(|| g.compute_bounding_sphere());
        let inst = self.instances();
        let mut sphere = Sphere::default();
        for i in 0..inst.count.get() {
            sphere.union(*base.clone().apply_matrix4(self.get_matrix_at(i)));
        }
        inst.bounding_sphere.set(Some(sphere));
        sphere
    }
    /// For an instanced mesh: the box around all instances.
    pub fn compute_bounding_box(&self) -> Box3 {
        let g = self.geometry();
        let base = g.bounding_box.get().unwrap_or_else(|| g.compute_bounding_box());
        let inst = self.instances();
        let mut b = Box3::default();
        for i in 0..inst.count.get() {
            b.union(*base.clone().apply_matrix4(self.get_matrix_at(i)));
        }
        inst.bounding_box.set(Some(b));
        b
    }
    /// The local box of what this object draws, for `Box3::set_from_object`.
    pub(super) fn bounding_box(&self) -> Option<Box3> {
        self.try_mesh()?;
        if let Some(i) = self.try_instances() {
            return Some(i.bounding_box.get().unwrap_or_else(|| self.compute_bounding_box()));
        }
        let g = self.geometry();
        Some(g.bounding_box.get().unwrap_or_else(|| g.compute_bounding_box()))
    }

    // --- LOD ---
    pub fn add_level(&self, object: &Object3D, distance: f64, hysteresis: f64) -> &Self {
        let distance = distance.abs();
        let mut levels = self.lod().levels.borrow_mut();
        let at = levels.iter().position(|l| distance < l.distance).unwrap_or(levels.len());
        levels.insert(at, LodLevel { distance, hysteresis, object: object.clone() });
        drop(levels);
        self.add(object)
    }
    /// `lod.update(camera)`.
    pub fn update_lod(&self, camera: &Object3D) {
        let lod = self.lod();
        let levels = lod.levels.borrow();
        if levels.len() < 2 {
            return;
        }
        let eye = *Vector3::default().set_from_matrix_position(camera.matrix_world.get());
        let here = *Vector3::default().set_from_matrix_position(self.matrix_world.get());
        let distance = eye.distance_to(here) / camera.camera().zoom.get();
        levels[0].object.visible.set(true);
        let mut i = 1;
        while i < levels.len() {
            let mut limit = levels[i].distance;
            if levels[i].object.visible.get() {
                limit -= limit * levels[i].hysteresis;
            }
            if distance < limit {
                break;
            }
            levels[i - 1].object.visible.set(false);
            levels[i].object.visible.set(true);
            i += 1;
        }
        lod.current.set(i - 1);
        for level in &levels[i..] {
            level.object.visible.set(false);
        }
    }

    /// JavaScript's `.clone()` of an object, group or mesh with its
    /// children. Geometry and material stay shared.
    pub fn dup(&self) -> Self {
        let copy = |m: &Mesh| Mesh {
            geometry: m.geometry.clone(),
            materials: m.materials.clone(),
            multi: m.multi.clone(),
            morph_target_influences: m.morph_target_influences.clone(),
        };
        let out = Self::new(match &self.kind {
            Kind::Object => Kind::Object,
            Kind::Group => Kind::Group,
            Kind::Mesh(m) => Kind::Mesh(copy(m)),
            Kind::Points(m) => Kind::Points(copy(m)),
            Kind::Line(m) => Kind::Line(copy(m)),
            Kind::LineSegments(m) => Kind::LineSegments(copy(m)),
            Kind::Sprite(m) => Kind::Sprite(copy(m)),
            Kind::Instanced(m, i) => Kind::Instanced(
                copy(m),
                Instances {
                    matrix: RefCell::new(i.matrix.borrow().dup()),
                    color: RefCell::new(i.color.borrow().as_ref().map(BufferAttribute::dup)),
                    count: i.count.clone(),
                    bounding_box: i.bounding_box.clone(),
                    bounding_sphere: i.bounding_sphere.clone(),
                    morph: i.morph.clone(),
                    morph_version: Cell::new(0),
                },
            ),
            _ => panic!("dup of {self:?} is not needed by the web code"),
        });
        *out.name.borrow_mut() = self.name.borrow().clone();
        out.up.set(self.up.get());
        out.position.set(self.position.get());
        out.rotation.set(Euler { order: self.rotation.get().order, ..Euler::default() });
        out.set_quaternion(self.quaternion());
        out.scale.set(self.scale.get());
        out.matrix.set(self.matrix.get());
        out.matrix_world.set(self.matrix_world.get());
        out.matrix_auto_update.set(self.matrix_auto_update.get());
        out.matrix_world_auto_update.set(self.matrix_world_auto_update.get());
        out.matrix_world_needs_update.set(self.matrix_world_needs_update.get());
        out.layers.set(self.layers.get());
        out.visible.set(self.visible.get());
        out.cast_shadow.set(self.cast_shadow.get());
        out.receive_shadow.set(self.receive_shadow.get());
        out.frustum_culled.set(self.frustum_culled.get());
        out.render_order.set(self.render_order.get());
        *out.user_data.borrow_mut() = self.user_data.borrow().clone();
        for child in self.children.borrow().iter() {
            out.add(&child.dup());
        }
        out
    }
    pub fn dispose(&self) {
        self.disposed.set(true);
    }
}
