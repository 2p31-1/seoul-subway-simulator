//! `MathUtils`, `Box3`, `Sphere` and `Plane`.
use super::{BufferAttribute, Matrix4, Object3D, Vector3, v3};
use crate::js;

pub const DEG2RAD: f64 = js::PI / 180.;
pub const RAD2DEG: f64 = 180. / js::PI;

/// Also `clamp` of lines.ts, whose operands come in the same order.
pub fn clamp(value: f64, min: f64, max: f64) -> f64 {
    js::max(min, js::min(max, value))
}
pub fn euclidean_modulo(n: f64, m: f64) -> f64 {
    ((n % m) + m) % m
}
pub fn map_linear(x: f64, a1: f64, a2: f64, b1: f64, b2: f64) -> f64 {
    b1 + (x - a1) * (b2 - b1) / (a2 - a1)
}
/// `MathUtils.lerp`, which is not written like `mix` of lines.ts.
pub fn lerp(x: f64, y: f64, t: f64) -> f64 {
    (1. - t) * x + t * y
}
pub fn damp(x: f64, y: f64, lambda: f64, dt: f64) -> f64 {
    lerp(x, y, 1. - js::exp(-lambda * dt))
}
pub fn deg_to_rad(v: f64) -> f64 {
    v * DEG2RAD
}
pub fn rad_to_deg(v: f64) -> f64 {
    v * RAD2DEG
}
/// `MathUtils.seededRandom(s)`: one value for a seed.
pub fn seeded_random(seed: f64) -> f64 {
    let seed = seed + 0x6D2B79F5u32 as f64;
    let t = js::to_int32(seed);
    // The first shift and xor see the 32-bit value, as `t ^ t >>> 15` does.
    let mut t = (t ^ ((t as u32) >> 15) as i32).wrapping_mul(t | 1);
    t ^= t.wrapping_add((t ^ ((t as u32) >> 7) as i32).wrapping_mul(t | 61));
    ((t ^ ((t as u32) >> 14) as i32) as u32) as f64 / 4294967296.
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Box3 {
    pub min: Vector3,
    pub max: Vector3,
}
impl Default for Box3 {
    fn default() -> Self {
        let i = f64::INFINITY;
        Self { min: v3(i, i, i), max: v3(-i, -i, -i) }
    }
}
impl Box3 {
    pub const fn new(min: Vector3, max: Vector3) -> Self {
        Self { min, max }
    }
    pub fn make_empty(&mut self) -> &mut Self {
        *self = Self::default();
        self
    }
    pub fn is_empty(&self) -> bool {
        self.max.x < self.min.x || self.max.y < self.min.y || self.max.z < self.min.z
    }
    pub fn set_from_buffer_attribute(&mut self, a: &BufferAttribute) -> &mut Self {
        self.make_empty();
        for i in 0..a.count() {
            self.expand_by_point(a.get_xyz(i));
        }
        self
    }
    pub fn set_from_points(&mut self, points: &[Vector3]) -> &mut Self {
        self.make_empty();
        for p in points {
            self.expand_by_point(*p);
        }
        self
    }
    pub fn set_from_center_and_size(&mut self, center: Vector3, size: Vector3) -> &mut Self {
        let half = *size.clone().multiply_scalar(0.5);
        self.min = *center.clone().sub(half);
        self.max = *center.clone().add(half);
        self
    }
    pub fn set_from_object(&mut self, object: &Object3D) -> &mut Self {
        self.make_empty();
        self.expand_by_object(object)
    }
    pub fn expand_by_object(&mut self, object: &Object3D) -> &mut Self {
        object.update_world_matrix(false, false);
        if let Some(b) = object.bounding_box() {
            let b = *b.clone().apply_matrix4(object.matrix_world.get());
            self.union(b);
        }
        for child in object.children().iter() {
            self.expand_by_object(child);
        }
        self
    }
    pub fn get_center(&self) -> Vector3 {
        if self.is_empty() {
            return Vector3::default();
        }
        *Vector3::default().add_vectors(self.min, self.max).multiply_scalar(0.5)
    }
    pub fn get_size(&self) -> Vector3 {
        if self.is_empty() {
            return Vector3::default();
        }
        *Vector3::default().sub_vectors(self.max, self.min)
    }
    pub fn expand_by_point(&mut self, p: Vector3) -> &mut Self {
        self.min.min(p);
        self.max.max(p);
        self
    }
    pub fn expand_by_scalar(&mut self, s: f64) -> &mut Self {
        self.min.add_scalar(-s);
        self.max.add_scalar(s);
        self
    }
    pub fn contains_point(&self, p: Vector3) -> bool {
        p.x >= self.min.x && p.x <= self.max.x && p.y >= self.min.y && p.y <= self.max.y && p.z >= self.min.z && p.z <= self.max.z
    }
    pub fn intersects_box(&self, b: Self) -> bool {
        b.max.x >= self.min.x
            && b.min.x <= self.max.x
            && b.max.y >= self.min.y
            && b.min.y <= self.max.y
            && b.max.z >= self.min.z
            && b.min.z <= self.max.z
    }
    pub fn clamp_point(&self, p: Vector3) -> Vector3 {
        *p.clone().clamp(self.min, self.max)
    }
    pub fn distance_to_point(&self, p: Vector3) -> f64 {
        self.clamp_point(p).distance_to(p)
    }
    pub fn intersects_sphere(&self, s: Sphere) -> bool {
        self.clamp_point(s.center).distance_to_squared(s.center) <= s.radius * s.radius
    }
    pub fn union(&mut self, b: Self) -> &mut Self {
        self.min.min(b.min);
        self.max.max(b.max);
        self
    }
    pub fn intersect(&mut self, b: Self) -> &mut Self {
        self.min.max(b.min);
        self.max.min(b.max);
        if self.is_empty() {
            self.make_empty();
        }
        self
    }
    pub fn translate(&mut self, v: Vector3) -> &mut Self {
        self.min.add(v);
        self.max.add(v);
        self
    }
    pub fn apply_matrix4(&mut self, m: Matrix4) -> &mut Self {
        if self.is_empty() {
            return self;
        }
        let (a, b) = (self.min, self.max);
        let points: [Vector3; 8] = std::array::from_fn(|i| {
            let pick = |bit, lo, hi| if i & bit == 0 { lo } else { hi };
            *v3(pick(4, a.x, b.x), pick(2, a.y, b.y), pick(1, a.z, b.z)).apply_matrix4(m)
        });
        self.set_from_points(&points)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sphere {
    pub center: Vector3,
    pub radius: f64,
}
impl Default for Sphere {
    fn default() -> Self {
        Self { center: Vector3::default(), radius: -1. }
    }
}
impl Sphere {
    pub const fn new(center: Vector3, radius: f64) -> Self {
        Self { center, radius }
    }
    pub fn is_empty(&self) -> bool {
        self.radius < 0.
    }
    pub fn contains_point(&self, p: Vector3) -> bool {
        p.distance_to_squared(self.center) <= self.radius * self.radius
    }
    pub fn intersects_sphere(&self, s: Self) -> bool {
        let sum = self.radius + s.radius;
        s.center.distance_to_squared(self.center) <= sum * sum
    }
    pub fn set_from_points(&mut self, points: &[Vector3]) -> &mut Self {
        self.center = Box3::default().set_from_points(points).get_center();
        let far = points.iter().fold(0., |far, p| js::max(far, self.center.distance_to_squared(*p)));
        self.radius = far.sqrt();
        self
    }
    pub fn apply_matrix4(&mut self, m: Matrix4) -> &mut Self {
        self.center.apply_matrix4(m);
        self.radius *= m.get_max_scale_on_axis();
        self
    }
    pub fn expand_by_point(&mut self, p: Vector3) -> &mut Self {
        if self.is_empty() {
            *self = Self::new(p, 0.);
            return self;
        }
        let v = *p.clone().sub(self.center);
        let sq = v.length_sq();
        if sq > self.radius * self.radius {
            let length = sq.sqrt();
            let delta = (length - self.radius) * 0.5;
            self.center.add_scaled_vector(v, delta / length);
            self.radius += delta;
        }
        self
    }
    pub fn union(&mut self, s: Self) -> &mut Self {
        if s.is_empty() {
            return self;
        }
        if self.is_empty() {
            *self = s;
            return self;
        }
        if self.center.equals(s.center) {
            self.radius = js::max(self.radius, s.radius);
        } else {
            let v = *s.center.clone().sub(self.center).set_length(s.radius);
            self.expand_by_point(*s.center.clone().add(v));
            self.expand_by_point(*s.center.clone().sub(v));
        }
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plane {
    pub normal: Vector3,
    pub constant: f64,
}
impl Default for Plane {
    fn default() -> Self {
        Self { normal: v3(1., 0., 0.), constant: 0. }
    }
}
impl Plane {
    pub const fn new(normal: Vector3, constant: f64) -> Self {
        Self { normal, constant }
    }
    pub fn set_from_normal_and_coplanar_point(&mut self, normal: Vector3, p: Vector3) -> &mut Self {
        self.normal = normal;
        self.constant = -p.dot(normal);
        self
    }
    pub fn distance_to_point(&self, p: Vector3) -> f64 {
        self.normal.dot(p) + self.constant
    }
    pub fn normalize(&mut self) -> &mut Self {
        let inverse = 1. / self.normal.length();
        self.normal.multiply_scalar(inverse);
        self.constant *= inverse;
        self
    }
    pub fn apply_matrix4(&mut self, m: Matrix4) -> &mut Self {
        let normal_matrix = *super::Matrix3::default().get_normal_matrix(m);
        let reference = *self.normal.clone().multiply_scalar(-self.constant).apply_matrix4(m);
        self.normal.apply_matrix3(normal_matrix).normalize();
        self.constant = -reference.dot(self.normal);
        self
    }
}
