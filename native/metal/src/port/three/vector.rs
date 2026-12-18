use super::{BufferAttribute, Color, Euler, Matrix3, Matrix4, Quaternion, clamp};
use crate::js;

macro_rules! vector {
    ($name:ident { $($f:ident $i:literal),+ }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Default)]
        pub struct $name { $(pub $f: f64),+ }
        impl $name {
            pub const fn new($($f: f64),+) -> Self { Self { $($f),+ } }
            pub fn set(&mut self, $($f: f64),+) -> &mut Self { $(self.$f = $f;)+ self }
            pub fn set_scalar(&mut self, s: f64) -> &mut Self { $(self.$f = s;)+ self }
            $(paste_setter!{$f})+
            pub fn set_component(&mut self, index: usize, value: f64) -> &mut Self {
                match index { $($i => self.$f = value,)+ _ => panic!("index is out of range: {index}") }
                self
            }
            pub fn get_component(&self, index: usize) -> f64 {
                match index { $($i => self.$f,)+ _ => panic!("index is out of range: {index}") }
            }
            pub fn copy(&mut self, v: Self) -> &mut Self { *self = v; self }
            pub fn add(&mut self, v: Self) -> &mut Self { $(self.$f += v.$f;)+ self }
            pub fn add_scalar(&mut self, s: f64) -> &mut Self { $(self.$f += s;)+ self }
            pub fn add_vectors(&mut self, a: Self, b: Self) -> &mut Self { $(self.$f = a.$f + b.$f;)+ self }
            pub fn add_scaled_vector(&mut self, v: Self, s: f64) -> &mut Self { $(self.$f += v.$f * s;)+ self }
            pub fn sub(&mut self, v: Self) -> &mut Self { $(self.$f -= v.$f;)+ self }
            pub fn sub_scalar(&mut self, s: f64) -> &mut Self { $(self.$f -= s;)+ self }
            pub fn sub_vectors(&mut self, a: Self, b: Self) -> &mut Self { $(self.$f = a.$f - b.$f;)+ self }
            pub fn multiply(&mut self, v: Self) -> &mut Self { $(self.$f *= v.$f;)+ self }
            pub fn multiply_scalar(&mut self, s: f64) -> &mut Self { $(self.$f *= s;)+ self }
            pub fn divide(&mut self, v: Self) -> &mut Self { $(self.$f /= v.$f;)+ self }
            pub fn divide_scalar(&mut self, s: f64) -> &mut Self { self.multiply_scalar(1. / s) }
            pub fn min(&mut self, v: Self) -> &mut Self { $(self.$f = js::min(self.$f, v.$f);)+ self }
            pub fn max(&mut self, v: Self) -> &mut Self { $(self.$f = js::max(self.$f, v.$f);)+ self }
            pub fn clamp(&mut self, min: Self, max: Self) -> &mut Self { $(self.$f = clamp(self.$f, min.$f, max.$f);)+ self }
            pub fn clamp_scalar(&mut self, lo: f64, hi: f64) -> &mut Self { $(self.$f = clamp(self.$f, lo, hi);)+ self }
            pub fn clamp_length(&mut self, min: f64, max: f64) -> &mut Self {
                let length = self.length();
                self.divide_scalar(js::or(length, 1.)).multiply_scalar(clamp(length, min, max))
            }
            pub fn floor(&mut self) -> &mut Self { $(self.$f = self.$f.floor();)+ self }
            pub fn ceil(&mut self) -> &mut Self { $(self.$f = self.$f.ceil();)+ self }
            pub fn round(&mut self) -> &mut Self { $(self.$f = js::round(self.$f);)+ self }
            pub fn negate(&mut self) -> &mut Self { $(self.$f = -self.$f;)+ self }
            // `.reduce` keeps the left-to-right order of the original sums.
            pub fn dot(&self, v: Self) -> f64 { [$(self.$f * v.$f),+].into_iter().reduce(|a, b| a + b).unwrap() }
            pub fn length_sq(&self) -> f64 { self.dot(*self) }
            pub fn length(&self) -> f64 { self.length_sq().sqrt() }
            pub fn manhattan_length(&self) -> f64 { [$(self.$f.abs()),+].into_iter().reduce(|a, b| a + b).unwrap() }
            pub fn normalize(&mut self) -> &mut Self { let n = self.length(); self.divide_scalar(js::or(n, 1.)) }
            pub fn set_length(&mut self, length: f64) -> &mut Self { self.normalize().multiply_scalar(length) }
            pub fn lerp(&mut self, v: Self, t: f64) -> &mut Self { $(self.$f += (v.$f - self.$f) * t;)+ self }
            pub fn lerp_vectors(&mut self, a: Self, b: Self, t: f64) -> &mut Self { $(self.$f = a.$f + (b.$f - a.$f) * t;)+ self }
            pub fn distance_to(&self, v: Self) -> f64 { self.distance_to_squared(v).sqrt() }
            pub fn distance_to_squared(&self, v: Self) -> f64 {
                let d = *Self::default().sub_vectors(*self, v);
                d.dot(d)
            }
            pub fn equals(&self, v: Self) -> bool { *self == v }
            pub fn from_array(&mut self, a: &[f64], offset: usize) -> &mut Self { $(self.$f = a[offset + $i];)+ self }
            pub fn to_array(&self) -> Vec<f64> { vec![$(self.$f),+] }
        }
    };
}
macro_rules! paste_setter {
    (x) => { pub fn set_x(&mut self, v: f64) -> &mut Self { self.x = v; self } };
    (y) => { pub fn set_y(&mut self, v: f64) -> &mut Self { self.y = v; self } };
    (z) => { pub fn set_z(&mut self, v: f64) -> &mut Self { self.z = v; self } };
    (w) => { pub fn set_w(&mut self, v: f64) -> &mut Self { self.w = v; self } };
}
vector!(Vector2 { x 0, y 1 });
vector!(Vector3 { x 0, y 1, z 2 });
vector!(Vector4 { x 0, y 1, z 2, w 3 });

/// `new T.Vector2(x, y)`.
pub const fn v2(x: f64, y: f64) -> Vector2 {
    Vector2::new(x, y)
}
/// `new T.Vector3(x, y, z)`.
pub const fn v3(x: f64, y: f64, z: f64) -> Vector3 {
    Vector3::new(x, y, z)
}

impl Vector2 {
    pub fn cross(&self, v: Self) -> f64 {
        self.x * v.y - self.y * v.x
    }
    pub fn angle(&self) -> f64 {
        js::atan2(-self.y, -self.x) + js::PI
    }
    pub fn rotate_around(&mut self, center: Self, angle: f64) -> &mut Self {
        let (c, s) = (js::cos(angle), js::sin(angle));
        let (x, y) = (self.x - center.x, self.y - center.y);
        self.x = x * c - y * s + center.x;
        self.y = x * s + y * c + center.y;
        self
    }
    pub fn apply_matrix3(&mut self, m: Matrix3) -> &mut Self {
        let (x, y) = (self.x, self.y);
        let e = m.elements;
        self.x = e[0] * x + e[3] * y + e[6];
        self.y = e[1] * x + e[4] * y + e[7];
        self
    }
    pub fn from_buffer_attribute(&mut self, a: &BufferAttribute, i: usize) -> &mut Self {
        self.x = a.get_x(i);
        self.y = a.get_y(i);
        self
    }
}

impl Vector3 {
    pub fn cross(&mut self, v: Self) -> &mut Self {
        self.cross_vectors(*self, v)
    }
    pub fn cross_vectors(&mut self, a: Self, b: Self) -> &mut Self {
        self.x = a.y * b.z - a.z * b.y;
        self.y = a.z * b.x - a.x * b.z;
        self.z = a.x * b.y - a.y * b.x;
        self
    }
    pub fn multiply_vectors(&mut self, a: Self, b: Self) -> &mut Self {
        self.set(a.x * b.x, a.y * b.y, a.z * b.z)
    }
    pub fn apply_euler(&mut self, e: Euler) -> &mut Self {
        self.apply_quaternion(*Quaternion::default().set_from_euler(e))
    }
    pub fn apply_axis_angle(&mut self, axis: Self, angle: f64) -> &mut Self {
        self.apply_quaternion(*Quaternion::default().set_from_axis_angle(axis, angle))
    }
    pub fn apply_matrix3(&mut self, m: Matrix3) -> &mut Self {
        let Self { x, y, z } = *self;
        let e = m.elements;
        self.x = e[0] * x + e[3] * y + e[6] * z;
        self.y = e[1] * x + e[4] * y + e[7] * z;
        self.z = e[2] * x + e[5] * y + e[8] * z;
        self
    }
    pub fn apply_normal_matrix(&mut self, m: Matrix3) -> &mut Self {
        self.apply_matrix3(m).normalize()
    }
    pub fn apply_matrix4(&mut self, m: Matrix4) -> &mut Self {
        let Self { x, y, z } = *self;
        let e = m.elements;
        let w = 1. / (e[3] * x + e[7] * y + e[11] * z + e[15]);
        self.x = (e[0] * x + e[4] * y + e[8] * z + e[12]) * w;
        self.y = (e[1] * x + e[5] * y + e[9] * z + e[13]) * w;
        self.z = (e[2] * x + e[6] * y + e[10] * z + e[14]) * w;
        self
    }
    pub fn apply_quaternion(&mut self, q: Quaternion) -> &mut Self {
        let Self { x: vx, y: vy, z: vz } = *self;
        let Quaternion { x: qx, y: qy, z: qz, w: qw } = q;
        let tx = 2. * (qy * vz - qz * vy);
        let ty = 2. * (qz * vx - qx * vz);
        let tz = 2. * (qx * vy - qy * vx);
        self.x = vx + qw * tx + qy * tz - qz * ty;
        self.y = vy + qw * ty + qz * tx - qx * tz;
        self.z = vz + qw * tz + qx * ty - qy * tx;
        self
    }
    pub fn transform_direction(&mut self, m: Matrix4) -> &mut Self {
        let Self { x, y, z } = *self;
        let e = m.elements;
        self.x = e[0] * x + e[4] * y + e[8] * z;
        self.y = e[1] * x + e[5] * y + e[9] * z;
        self.z = e[2] * x + e[6] * y + e[10] * z;
        self.normalize()
    }
    pub fn project_on_vector(&mut self, v: Self) -> &mut Self {
        let denominator = v.length_sq();
        if denominator == 0. {
            return self.set(0., 0., 0.);
        }
        let scalar = v.dot(*self) / denominator;
        self.copy(v).multiply_scalar(scalar)
    }
    pub fn project_on_plane(&mut self, normal: Self) -> &mut Self {
        let v = *self.clone().project_on_vector(normal);
        self.sub(v)
    }
    pub fn reflect(&mut self, normal: Self) -> &mut Self {
        let v = *normal.clone().multiply_scalar(2. * self.dot(normal));
        self.sub(v)
    }
    pub fn angle_to(&self, v: Self) -> f64 {
        let denominator = (self.length_sq() * v.length_sq()).sqrt();
        if denominator == 0. {
            return js::PI / 2.;
        }
        js::acos(clamp(self.dot(v) / denominator, -1., 1.))
    }
    pub fn set_from_spherical_coords(&mut self, radius: f64, phi: f64, theta: f64) -> &mut Self {
        let flat = js::sin(phi) * radius;
        self.x = flat * js::sin(theta);
        self.y = js::cos(phi) * radius;
        self.z = flat * js::cos(theta);
        self
    }
    pub fn set_from_matrix_position(&mut self, m: Matrix4) -> &mut Self {
        self.from_array(&m.elements, 12)
    }
    pub fn set_from_matrix_scale(&mut self, m: Matrix4) -> &mut Self {
        let n = [0, 1, 2].map(|i| Self::default().set_from_matrix_column(m, i).length());
        self.set(n[0], n[1], n[2])
    }
    pub fn set_from_matrix_column(&mut self, m: Matrix4, index: usize) -> &mut Self {
        self.from_array(&m.elements, index * 4)
    }
    pub fn set_from_color(&mut self, c: Color) -> &mut Self {
        self.set(c.r, c.g, c.b)
    }
    pub fn from_buffer_attribute(&mut self, a: &BufferAttribute, i: usize) -> &mut Self {
        *self = a.get_xyz(i);
        self
    }
}

impl Vector4 {
    pub fn apply_matrix4(&mut self, m: Matrix4) -> &mut Self {
        let Self { x, y, z, w } = *self;
        let e = m.elements;
        self.x = e[0] * x + e[4] * y + e[8] * z + e[12] * w;
        self.y = e[1] * x + e[5] * y + e[9] * z + e[13] * w;
        self.z = e[2] * x + e[6] * y + e[10] * z + e[14] * w;
        self.w = e[3] * x + e[7] * y + e[11] * z + e[15] * w;
        self
    }
}
