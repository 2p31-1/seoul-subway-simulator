//! src/scene/geometry.ts
use crate::course::{Course, Frame};
use crate::js::{self, Map, Num};
use crate::memo::Memo;
use crate::scene::materials::Surfaces;
use crate::three::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub use crate::js::PI;
pub const HALF: f64 = PI / 2.;
/// Lateral, height and brightness. Leaving out the brightness means 1.
pub type ProfilePoint = [f64; 3];
/// `[x, y]`
#[allow(non_snake_case)]
pub const fn P(x: f64, y: f64) -> ProfilePoint {
    [x, y, 1.]
}
/// `[x, y, brightness]`
#[allow(non_snake_case)]
pub const fn P3(x: f64, y: f64, k: f64) -> ProfilePoint {
    [x, y, k]
}
/// The default colour.
pub const WHITE: Color = rgb(1., 1., 1.);

/// The shared unit shapes of geometry.ts.
pub struct Units {
    pub unit_box: BufferGeometry,
    pub tube: BufferGeometry,
    pub pillar: BufferGeometry,
    pub plane: BufferGeometry,
}
thread_local!(static UNITS: Rc<Units> = Rc::new(Units {
    unit_box: BoxGeometry(&[]),
    tube: CylinderGeometry(&[0.5, 0.5, 1., 10., 1.]),
    pillar: CylinderGeometry(&[0.5, 0.5, 1., 28., 1.]),
    plane: PlaneGeometry(&[]),
}));
pub fn units() -> Rc<Units> {
    UNITS.with(Rc::clone)
}

/// `random(seed)`. Call `next()` where the web calls the closure.
#[derive(Clone, Debug)]
pub struct Random(Cell<i32>);
pub fn random(seed: f64) -> Random {
    Random(Cell::new(js::to_int32(seed)))
}
impl Random {
    pub fn next(&self) -> f64 {
        let n = self.0.get().wrapping_mul(1664525).wrapping_add(1013904223);
        self.0.set(n);
        n as u32 as f64 / 4294967296.
    }
}

pub fn tint<'a>(s: impl Into<Shade<'a>>, b: f64) -> Color {
    *color(s).multiply_scalar(b)
}
pub fn coord(p: &Frame, x: f64, y: f64) -> Vector3 {
    v3(p.x - p.dz * x, p.y + y, p.z + p.dx * x)
}

#[derive(Default)]
struct Buffer {
    p: Vec<f64>,
    uv: Vec<f64>,
    c: Vec<f64>,
    i: Vec<usize>,
}
struct Collection {
    shape: BufferGeometry,
    material: Material,
    instances: Vec<(Matrix4, Color)>,
}

/// The rarely used arguments of `sweep`, in their original order. They may
/// call the batch again: nothing is borrowed while they run.
#[derive(Default)]
pub struct Sweep<'a> {
    /// Lateral shift at a distance.
    pub shift: Option<&'a dyn Fn(f64) -> f64>,
    /// Brightness at (d, x, y).
    pub lum: Option<&'a dyn Fn(f64, f64, f64) -> f64>,
    pub banked: bool,
    /// Width factor at a distance.
    pub stretch: Option<&'a dyn Fn(f64) -> f64>,
    pub uv_origin: f64,
    /// Height at (d, x, y), in place of the profile's.
    pub height: Option<&'a dyn Fn(f64, f64, f64) -> f64>,
}
/// The arguments of one `box` call, for a batch that listens to them.
#[derive(Clone, Debug)]
pub struct BoxCall<'a> {
    pub key: &'a str,
    pub d: f64,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub l: f64,
    pub color: Color,
    pub ry: f64,
    pub rx: f64,
    pub rz: f64,
}
pub type OnBox = Rc<dyn Fn(&Batch, &BoxCall)>;

/// A shared handle; every method takes `&self`.
#[derive(Clone)]
pub struct Batch(Rc<Inner>);
pub struct Inner {
    pub course: Rc<Course>,
    pub kit: Surfaces,
    pub group: Object3D,
    /// For `WeakMap<Batch, …>`.
    pub memo: Memo,
    /// Runs in place of `box` in a subclass that overrides it, which then
    /// calls `base_box` for `super.box`.
    pub on_box: RefCell<Option<OnBox>>,
    frames: RefCell<std::collections::HashMap<Num, Frame>>,
    collections: RefCell<Map<(u32, String), Collection>>,
    meshes: RefCell<Map<String, Buffer>>,
    own_geometry: RefCell<Vec<BufferGeometry>>,
    instances: RefCell<Vec<Object3D>>,
    translation: Cell<f64>,
    signs: RefCell<js::Set<String>>,
}
impl std::ops::Deref for Batch {
    type Target = Inner;
    fn deref(&self) -> &Inner {
        &self.0
    }
}
impl PartialEq for Batch {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

#[allow(clippy::too_many_arguments)]
impl Batch {
    pub fn new(course: &Rc<Course>, kit: &Surfaces, name: &str) -> Self {
        let group = Group();
        group.set_name(name);
        Self(Rc::new(Inner {
            course: course.clone(),
            kit: kit.clone(),
            group,
            memo: Memo::default(),
            on_box: RefCell::default(),
            frames: RefCell::default(),
            collections: RefCell::default(),
            meshes: RefCell::default(),
            own_geometry: RefCell::default(),
            instances: RefCell::default(),
            translation: Cell::new(0.),
            signs: RefCell::default(),
        }))
    }
    pub fn own_sign(&self, key: &str) {
        if self.signs.borrow_mut().add(key.into()) {
            self.kit.own_sign(key);
        }
    }
    pub fn frame(&self, d: f64) -> Frame {
        if let Some(p) = self.frames.borrow().get(&Num(d)) {
            return *p;
        }
        let p = self.course.frame(d);
        self.frames.borrow_mut().insert(Num(d), p);
        p
    }
    pub fn coord(&self, d: f64, x: f64, y: f64) -> Vector3 {
        coord(&self.frame(d), x * self.course.layout_sign(d), y)
    }
    /// d = distance along track, x = right, y = railhead height.
    pub fn place<'a>(
        &self, shape: &BufferGeometry, material: &str, d: f64, x: f64, y: f64, w: f64, h: f64, length: f64,
        color: impl Into<Shade<'a>>,
    ) {
        self.place_r(shape, material, d, x, y, w, h, length, color, 0., 0., 0.);
    }
    /// `place` with the angles `ry, rx, rz`.
    pub fn place_r<'a>(
        &self, shape: &BufferGeometry, material: &str, d: f64, x: f64, y: f64, w: f64, h: f64, length: f64,
        color: impl Into<Shade<'a>>, ry: f64, rx: f64, rz: f64,
    ) {
        let p = self.frame(d);
        let side = self.course.layout_sign(d);
        let (x, ry, rz) = (x * side, ry * side, rz * side);
        let q = *Quaternion::default().set_from_euler(Euler::ordered(rx, p.yaw + ry, rz, Order::YXZ));
        let m = *Matrix4::new().compose(v3(p.x - p.dz * x, p.y + y, p.z + p.dx * x), q, v3(w, h, length));
        self.add(shape, material, &m, color);
    }
    pub fn add<'a>(&self, shape: &BufferGeometry, key: &str, matrix: &Matrix4, color: impl Into<Shade<'a>>) {
        // Narrow tunnel columns and fence posts share the original finish.
        // Split the pier batch before looking up the instanced mesh.
        let e = &matrix.elements;
        let pier = key == "column" && self.course.line.code.starts_with('K') && js::hypot(&e[..3]) >= 0.8;
        let key = if pier { "seoul-pier" } else { key };
        let color = Color::of(color);
        self.collections
            .borrow_mut()
            .entry((shape.id, key.into()), || Collection {
                shape: shape.clone(),
                material: self.kit.material(key),
                instances: vec![],
            })
            .instances
            .push((*matrix, color));
    }
    /// `box(key, d, x, y, w, h, l, c)`. Pass `WHITE` for the default colour.
    pub fn box_<'a>(&self, key: &str, d: f64, x: f64, y: f64, w: f64, h: f64, l: f64, c: impl Into<Shade<'a>>) {
        self.box_r(key, d, x, y, w, h, l, c, 0., 0., 0.);
    }
    /// `box` with the angles `ry, rx, rz`.
    pub fn box_r<'a>(
        &self, key: &str, d: f64, x: f64, y: f64, w: f64, h: f64, l: f64, c: impl Into<Shade<'a>>, ry: f64, rx: f64, rz: f64,
    ) {
        let call = BoxCall { key, d, x, y, w, h, l, color: Color::of(c), ry, rx, rz };
        let hook = self.on_box.borrow().clone();
        match hook {
            Some(hook) => hook(self, &call),
            None => self.base_box(&call),
        }
    }
    /// The unchanged `box`, for `on_box`.
    pub fn base_box(&self, c: &BoxCall) {
        self.place_r(&units().unit_box, c.key, c.d, c.x, c.y, c.w, c.h, c.l, c.color, c.ry, c.rx, c.rz);
    }
    /// World coordinates, turned by `yaw` about the vertical.
    pub fn block<'a>(
        &self, key: &str, x: f64, y: f64, z: f64, w: f64, h: f64, l: f64, c: impl Into<Shade<'a>>, yaw: f64,
    ) {
        // The shared helper object of the web keeps the order of `place`.
        let q = *Quaternion::default().set_from_euler(Euler::ordered(0., yaw, 0., Order::YXZ));
        self.add(&units().unit_box, key, Matrix4::new().compose(v3(x, y, z), q, v3(w, h, l)), c);
    }
    pub fn pole<'a>(&self, key: &str, d: f64, x: f64, y: f64, r: f64, h: f64, c: impl Into<Shade<'a>>) {
        let u = units();
        self.place(if r > 0.16 { &u.pillar } else { &u.tube }, key, d, x, y, r * 2., h, r * 2., c);
    }
    pub fn face<'a>(
        &self, key: &str, d: f64, x: f64, y: f64, w: f64, h: f64, yaw: f64, c: impl Into<Shade<'a>>, rx: f64,
    ) {
        self.place_r(&units().plane, key, d, x, y, w, h, 1., c, yaw, rx, 0.);
    }
    /// Round when `width` is 0, else a flat bar.
    pub fn rod<'a>(&self, key: &str, a: Vector3, b: Vector3, r: f64, color: impl Into<Shade<'a>>, width: f64) {
        let mut axis = *b.clone().sub(a);
        let len = axis.length();
        if len < 0.00001 {
            return;
        }
        let q = *Quaternion::default().set_from_unit_vectors(v3(0., 1., 0.), *axis.normalize());
        let middle = *a.clone().add(b).multiply_scalar(0.5);
        let flat = js::truthy(width);
        let m = *Matrix4::new().compose(middle, q, v3(if flat { width } else { 2. * r }, len, 2. * r));
        let u = units();
        self.add(if flat { &u.unit_box } else { &u.tube }, key, &m, color);
    }
    pub fn pipe<'a>(&self, key: &str, start: f64, end: f64, x: f64, y: f64, r: f64, color: impl Into<Shade<'a>>) {
        self.rod(key, self.coord(start, x, y), self.coord(end, x, y), r, color, 0.);
    }
    /// World-space corners in perimeter order, with U along AB and V along AD.
    pub fn quad<'a>(&self, key: &str, a: Vector3, b: Vector3, c: Vector3, d: Vector3, color: impl Into<Shade<'a>>, tile: f64) {
        let rgb = Color::of(color);
        let u = a.distance_to(b) / tile;
        let v = a.distance_to(d) / tile;
        let mut meshes = self.meshes.borrow_mut();
        let buf = meshes.entry(key.into(), Buffer::default);
        let i = buf.p.len() / 3;
        for p in [a, b, c, d] {
            buf.p.extend([p.x, p.y, p.z]);
            buf.c.extend([rgb.r, rgb.g, rgb.b]);
        }
        buf.uv.extend([0., 0., u, 0., u, v, 0., v]);
        buf.i.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }
    /// Sweep a profile through a curve. UVs in metres keep texture detail
    /// constant. Web defaults: white, tile 1, step 3.2.
    pub fn sweep<'a>(&self, key: &str, a: f64, b: f64, points: &[ProfilePoint], color: impl Into<Shade<'a>>, tile: f64, step: f64) {
        self.sweep_with(key, a, b, points, color, tile, step, Sweep::default());
    }
    pub fn sweep_with<'a>(
        &self, key: &str, a: f64, b: f64, points: &[ProfilePoint], color: impl Into<Shade<'a>>, tile: f64, step: f64, o: Sweep,
    ) {
        if b <= a + 0.0001 {
            return;
        }
        // The order of the meshes follows the first call for a key.
        self.meshes.borrow_mut().entry(key.into(), Buffer::default);
        let rgb = Color::of(color);
        let parts = ((b - a) / step).ceil();
        let span = points.len();
        let mut diffs = vec![0.; span];
        for j in 1..span {
            diffs[j] = diffs[j - 1] + js::hypot(&[points[j][0] - points[j - 1][0], points[j][1] - points[j - 1][1]]);
        }
        let mut out = Buffer::default();
        for i in 0..=parts as usize {
            let d = a + (b - a) * i as f64 / parts;
            let p = self.frame(d);
            let offset = o.shift.map_or(0., |f| f(d));
            let width = o.stretch.map_or(1., |f| f(d));
            let (sine, cosine) = if o.banked { (js::sin(p.roll), js::cos(p.roll)) } else { (0., 1.) };
            for j in 0..span {
                let [xx, h, k] = points[j];
                let y = o.height.map_or(h, |f| f(d, xx, h));
                let sign = self.course.layout_sign(d);
                let x = (xx * width * cosine + offset) * sign - y * sine;
                let index = out.p.len() / 3;
                let brightness = k * o.lum.map_or(1., |f| f(d, x, y));
                out.p.extend([p.x - p.dz * x, p.y + y * cosine + xx * sign * sine, p.z + p.dx * x]);
                out.c.extend([rgb.r * brightness, rgb.g * brightness, rgb.b * brightness]);
                out.uv.extend([diffs[j] / tile, (d - o.uv_origin) / tile]);
                // Vertical winding also works for the inside of arches with DoubleSide.
                if i > 0 && j > 0 {
                    out.i.extend([index - span - 1, index - span, index, index - span - 1, index, index - 1]);
                }
            }
        }
        let mut meshes = self.meshes.borrow_mut();
        let buf = meshes.get_mut(key).unwrap();
        let first = buf.p.len() / 3;
        buf.p.append(&mut out.p);
        buf.c.append(&mut out.c);
        buf.uv.append(&mut out.uv);
        buf.i.extend(out.i.iter().map(|i| i + first));
    }
    pub fn finish(&self) -> &Self {
        for Collection { shape, material, instances } in self.collections.take().values() {
            let mesh = InstancedMesh(shape, material, instances.len());
            mesh.receive_shadow.set(material.is_standard());
            mesh.cast_shadow.set(mesh.receive_shadow.get() && !material.get(|m| m.transparent));
            for (i, (m, c)) in instances.iter().enumerate() {
                mesh.set_matrix_at(i, m);
                mesh.set_color_at(i, *c);
            }
            mesh.compute_bounding_sphere();
            self.instances.borrow_mut().push(mesh.clone());
            self.group.add(&mesh);
        }
        for (key, b) in self.meshes.take().iter() {
            let geom = BufferGeometry::new()
                .set_attribute("position", Float32BufferAttribute(&b.p, 3))
                .set_attribute("uv", Float32BufferAttribute(&b.uv, 2))
                .set_attribute("color", Float32BufferAttribute(&b.c, 3))
                .set_index(&b.i);
            geom.compute_vertex_normals();
            geom.compute_bounding_sphere();
            let mesh = Mesh(&geom, &self.kit.vertex_material(key));
            mesh.receive_shadow.set(true);
            self.own_geometry.borrow_mut().push(geom);
            self.group.add(&mesh);
        }
        self.frames.borrow_mut().clear();
        self
    }
    /// Translate all of a gate's leaves along their local Z axes.
    pub fn slide(&self, distance: f64) {
        let delta = distance - self.translation.get();
        if delta.abs() < 0.00001 {
            return;
        }
        self.translation.set(distance);
        for mesh in self.instances.borrow().iter() {
            let attribute = mesh.instances().matrix.borrow();
            let mut values = attribute.array_mut();
            for j in (0..values.len()).step_by(16) {
                let k = delta / js::hypot(&[values.get(j + 8), values.get(j + 10)]);
                let (x, z) = (values.get(j + 12) - k * values.get(j + 8), values.get(j + 14) - k * values.get(j + 10));
                values.set(j + 12, x);
                values.set(j + 14, z);
            }
            drop(values);
            attribute.needs_update();
        }
    }
    pub fn dispose(&self) {
        self.group.remove_from_parent();
        for key in self.signs.take().keys() {
            self.kit.drop_sign(key);
        }
        self.instances.borrow().iter().for_each(|m| m.dispose());
        self.own_geometry.borrow().iter().for_each(|g| g.dispose());
        self.group.clear();
    }
}
