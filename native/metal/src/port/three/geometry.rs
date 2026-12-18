use super::{BufferAttribute, Box3, Float32BufferAttribute, Matrix3, Matrix4, Quaternion, Sphere, TypedArray, Vector3};
use crate::js;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Group {
    pub start: usize,
    /// Infinite for a group that runs to the end.
    pub count: f64,
    pub material_index: usize,
}

/// `T.BufferGeometry`: a shared handle. Methods that change it return
/// another handle to the same geometry, so calls can be chained and kept.
#[derive(Clone, Debug)]
pub struct BufferGeometry(Rc<Inner>);
#[derive(Debug, Default)]
pub struct Inner {
    pub id: u32,
    pub name: RefCell<String>,
    index: RefCell<Option<BufferAttribute>>,
    attributes: RefCell<Vec<(String, BufferAttribute)>>,
    pub morph_attributes: RefCell<Vec<(String, Vec<BufferAttribute>)>>,
    pub morph_targets_relative: Cell<bool>,
    pub groups: RefCell<Vec<Group>>,
    pub bounding_box: Cell<Option<Box3>>,
    pub bounding_sphere: Cell<Option<Sphere>>,
    /// Start, and count when it is finite.
    pub draw_range: Cell<(usize, Option<usize>)>,
    /// `InstancedBufferGeometry`; infinite until set.
    pub instance_count: Cell<Option<f64>>,
    pub disposed: Cell<bool>,
}
impl std::ops::Deref for BufferGeometry {
    type Target = Inner;
    fn deref(&self) -> &Inner {
        &self.0
    }
}
thread_local!(static NEXT: Cell<u32> = const { Cell::new(0) });
impl Default for BufferGeometry {
    fn default() -> Self {
        Self::new()
    }
}
impl BufferGeometry {
    pub fn new() -> Self {
        let id = NEXT.get();
        NEXT.set(id + 1);
        Self(Rc::new(Inner { id, ..Inner::default() }))
    }
    /// `new T.InstancedBufferGeometry()`.
    pub fn instanced() -> Self {
        let out = Self::new();
        out.instance_count.set(Some(f64::INFINITY));
        out
    }
    /// The three float attributes most constructors end with.
    pub(super) fn solid(indices: &[usize], vertices: &[f64], normals: &[f64], uvs: &[f64]) -> Self {
        Self::new()
            .set_index(indices)
            .set_attribute("position", Float32BufferAttribute(vertices, 3))
            .set_attribute("normal", Float32BufferAttribute(normals, 3))
            .set_attribute("uv", Float32BufferAttribute(uvs, 2))
    }
    pub fn is(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
    pub fn index(&self) -> Option<BufferAttribute> {
        self.index.borrow().clone()
    }
    /// `setIndex(array)`: 16 bits unless an index needs 32.
    pub fn set_index(&self, index: &[usize]) -> Self {
        let wide = index.iter().any(|i| *i >= 65535);
        let array = if wide {
            TypedArray::U32(index.iter().map(|i| *i as u32).collect())
        } else {
            TypedArray::U16(index.iter().map(|i| *i as u16).collect())
        };
        self.set_index_attribute(Some(BufferAttribute::new(array, 1)))
    }
    /// `setIndex(attribute | null)`.
    pub fn set_index_attribute(&self, index: Option<BufferAttribute>) -> Self {
        *self.index.borrow_mut() = index;
        self.clone()
    }
    pub fn attributes(&self) -> Vec<(String, BufferAttribute)> {
        self.attributes.borrow().clone()
    }
    pub fn get_attribute(&self, name: &str) -> Option<BufferAttribute> {
        self.attributes.borrow().iter().find(|a| a.0 == name).map(|a| a.1.clone())
    }
    /// `geometry.attributes[name]`, which the code knows to be there.
    pub fn attribute(&self, name: &str) -> BufferAttribute {
        self.get_attribute(name).unwrap_or_else(|| panic!("no attribute {name}"))
    }
    pub fn set_attribute(&self, name: &str, attribute: BufferAttribute) -> Self {
        let mut list = self.attributes.borrow_mut();
        match list.iter_mut().find(|a| a.0 == name) {
            Some(slot) => slot.1 = attribute,
            None => list.push((name.into(), attribute)),
        }
        drop(list);
        self.clone()
    }
    pub fn delete_attribute(&self, name: &str) -> Self {
        self.attributes.borrow_mut().retain(|a| a.0 != name);
        self.clone()
    }
    pub fn add_group(&self, start: usize, count: usize, material_index: usize) {
        self.groups.borrow_mut().push(Group { start, count: count as f64, material_index });
    }
    pub fn clear_groups(&self) {
        self.groups.borrow_mut().clear();
    }
    pub fn set_draw_range(&self, start: usize, count: f64) {
        self.draw_range.set((start, count.is_finite().then_some(count as usize)));
    }
    pub fn apply_matrix4(&self, m: Matrix4) -> Self {
        if let Some(position) = self.get_attribute("position") {
            position.apply_matrix4(m).needs_update();
        }
        if let Some(normal) = self.get_attribute("normal") {
            normal.apply_normal_matrix(*Matrix3::default().get_normal_matrix(m)).needs_update();
        }
        if let Some(tangent) = self.get_attribute("tangent") {
            tangent.transform_direction(m).needs_update();
        }
        if self.bounding_box.get().is_some() {
            self.compute_bounding_box();
        }
        if self.bounding_sphere.get().is_some() {
            self.compute_bounding_sphere();
        }
        self.clone()
    }
    pub fn apply_quaternion(&self, q: Quaternion) -> Self {
        self.apply_matrix4(*Matrix4::new().make_rotation_from_quaternion(q))
    }
    pub fn rotate_x(&self, angle: f64) -> Self {
        self.apply_matrix4(*Matrix4::new().make_rotation_x(angle))
    }
    pub fn rotate_y(&self, angle: f64) -> Self {
        self.apply_matrix4(*Matrix4::new().make_rotation_y(angle))
    }
    pub fn rotate_z(&self, angle: f64) -> Self {
        self.apply_matrix4(*Matrix4::new().make_rotation_z(angle))
    }
    pub fn translate(&self, x: f64, y: f64, z: f64) -> Self {
        self.apply_matrix4(*Matrix4::new().make_translation(x, y, z))
    }
    pub fn scale(&self, x: f64, y: f64, z: f64) -> Self {
        self.apply_matrix4(*Matrix4::new().make_scale(x, y, z))
    }
    pub fn center(&self) -> Self {
        let offset = *self.compute_bounding_box().get_center().negate();
        self.translate(offset.x, offset.y, offset.z)
    }
    pub fn set_from_points(&self, points: &[Vector3]) -> Self {
        match self.get_attribute("position") {
            None => {
                let list: Vec<f64> = points.iter().flat_map(|p| [p.x, p.y, p.z]).collect();
                self.set_attribute("position", Float32BufferAttribute(&list, 3))
            }
            Some(position) => {
                for (i, p) in points.iter().enumerate().take(position.count()) {
                    position.set_xyz(i, p.x, p.y, p.z);
                }
                position.needs_update();
                self.clone()
            }
        }
    }
    fn morph_positions(&self) -> Vec<BufferAttribute> {
        self.morph_attributes.borrow().iter().find(|a| a.0 == "position").map_or(vec![], |a| a.1.clone())
    }
    /// The box over the base and every morph target.
    fn extent(&self, position: &BufferAttribute) -> Box3 {
        let mut b = *Box3::default().set_from_buffer_attribute(position);
        for morph in self.morph_positions() {
            let m = *Box3::default().set_from_buffer_attribute(&morph);
            if self.morph_targets_relative.get() {
                b.expand_by_point(*b.min.clone().add(m.min));
                b.expand_by_point(*b.max.clone().add(m.max));
            } else {
                b.expand_by_point(m.min);
                b.expand_by_point(m.max);
            }
        }
        b
    }
    pub fn compute_bounding_box(&self) -> Box3 {
        let b = self.get_attribute("position").map_or(Box3::default(), |p| self.extent(&p));
        self.bounding_box.set(Some(b));
        b
    }
    pub fn compute_bounding_sphere(&self) -> Sphere {
        let Some(position) = self.get_attribute("position") else {
            let sphere = self.bounding_sphere.get().unwrap_or_default();
            self.bounding_sphere.set(Some(sphere));
            return sphere;
        };
        let center = self.extent(&position).get_center();
        let mut far = 0.;
        for i in 0..position.count() {
            far = js::max(far, center.distance_to_squared(position.get_xyz(i)));
        }
        for morph in self.morph_positions() {
            for i in 0..morph.count() {
                let mut v = morph.get_xyz(i);
                if self.morph_targets_relative.get() {
                    v.add(position.get_xyz(i));
                }
                far = js::max(far, center.distance_to_squared(v));
            }
        }
        let sphere = Sphere::new(center, far.sqrt());
        self.bounding_sphere.set(Some(sphere));
        sphere
    }
    pub fn compute_vertex_normals(&self) -> Self {
        let Some(position) = self.get_attribute("position") else { return self.clone() };
        let n = position.count();
        let normal = match self.get_attribute("normal") {
            Some(a) if a.count() == n => {
                for i in 0..n {
                    a.set_xyz(i, 0., 0., 0.);
                }
                a
            }
            _ => {
                let a = BufferAttribute::new(vec![0f32; n * 3], 3);
                self.set_attribute("normal", a.clone());
                a
            }
        };
        let face = |a: usize, b: usize, c: usize| {
            let (pa, pb, pc) = (position.get_xyz(a), position.get_xyz(b), position.get_xyz(c));
            *pc.clone().sub(pb).cross(*pa.clone().sub(pb))
        };
        if let Some(index) = self.index() {
            for i in (0..index.count()).step_by(3) {
                let corner = [0, 1, 2].map(|k| index.get_x(i + k) as usize);
                let cb = face(corner[0], corner[1], corner[2]);
                // All three are read before any is written, so a triangle
                // using a vertex twice counts once, as in three.js.
                let sums = corner.map(|v| *normal.get_xyz(v).add(cb));
                for (v, s) in corner.into_iter().zip(sums) {
                    normal.set_xyz(v, s.x, s.y, s.z);
                }
            }
        } else {
            for i in (0..n).step_by(3) {
                let cb = face(i, i + 1, i + 2);
                for k in 0..3 {
                    normal.set_xyz(i + k, cb.x, cb.y, cb.z);
                }
            }
        }
        self.normalize_normals();
        normal.needs_update();
        self.clone()
    }
    pub fn normalize_normals(&self) {
        let normal = self.attribute("normal");
        for i in 0..normal.count() {
            let v = *normal.get_xyz(i).normalize();
            normal.set_xyz(i, v.x, v.y, v.z);
        }
    }
    pub fn to_non_indexed(&self) -> Self {
        let Some(index) = self.index() else { return self.clone() };
        let order: Vec<usize> = (0..index.count()).map(|i| index.get_x(i) as usize).collect();
        let convert = |a: &BufferAttribute| {
            let from = a.array();
            let mut to = from.zeros_like(order.len() * a.item_size);
            for (i, v) in order.iter().enumerate() {
                for j in 0..a.item_size {
                    to.set(i * a.item_size + j, from.get(v * a.data.stride + a.offset + j));
                }
            }
            BufferAttribute { normalized: a.normalized, ..BufferAttribute::new(to, a.item_size) }
        };
        let out = Self::new();
        for (name, a) in self.attributes.borrow().iter() {
            out.set_attribute(name, convert(a));
        }
        *out.morph_attributes.borrow_mut() =
            self.morph_attributes.borrow().iter().map(|(name, list)| (name.clone(), list.iter().map(convert).collect())).collect();
        out.morph_targets_relative.set(self.morph_targets_relative.get());
        *out.groups.borrow_mut() = self.groups.borrow().clone();
        out
    }
    /// JavaScript's `.clone()`, which copies every array.
    pub fn dup(&self) -> Self {
        let out = Self::new();
        *out.name.borrow_mut() = self.name.borrow().clone();
        out.set_index_attribute(self.index().map(|a| a.dup()));
        // Attributes that share an interleaved buffer keep sharing a copy.
        let mut buffers: Vec<(*const super::Buffer, Rc<super::Buffer>)> = vec![];
        for (name, a) in self.attributes.borrow().iter() {
            let copy = if a.interleaved {
                let key = Rc::as_ptr(&a.data);
                let data = match buffers.iter().find(|b| b.0 == key) {
                    Some(b) => b.1.clone(),
                    None => {
                        let data = super::InterleavedBuffer(a.array().clone(), a.data.stride);
                        data.dynamic.set(a.data.dynamic.get());
                        buffers.push((key, data.clone()));
                        data
                    }
                };
                BufferAttribute { data, ..a.clone() }
            } else {
                a.dup()
            };
            out.set_attribute(name, copy);
        }
        *out.morph_attributes.borrow_mut() = self
            .morph_attributes
            .borrow()
            .iter()
            .map(|(name, list)| (name.clone(), list.iter().map(BufferAttribute::dup).collect()))
            .collect();
        out.morph_targets_relative.set(self.morph_targets_relative.get());
        *out.groups.borrow_mut() = self.groups.borrow().clone();
        out.bounding_box.set(self.bounding_box.get());
        out.bounding_sphere.set(self.bounding_sphere.get());
        out.draw_range.set(self.draw_range.get());
        out.instance_count.set(self.instance_count.get());
        out
    }
    pub fn dispose(&self) {
        self.disposed.set(true);
    }
}
