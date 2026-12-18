use super::{Matrix4, Vector3, clamp};
use crate::js;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Order {
    #[default]
    XYZ,
    YXZ,
    ZXY,
    ZYX,
    YZX,
    XZY,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Euler {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub order: Order,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quaternion {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
}
impl Default for Quaternion {
    fn default() -> Self {
        Self::new(0., 0., 0., 1.)
    }
}

impl Euler {
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z, order: Order::XYZ }
    }
    pub const fn ordered(x: f64, y: f64, z: f64, order: Order) -> Self {
        Self { x, y, z, order }
    }
    pub fn set(&mut self, x: f64, y: f64, z: f64) -> &mut Self {
        (self.x, self.y, self.z) = (x, y, z);
        self
    }
    pub fn set_from_rotation_matrix(&mut self, m: Matrix4, order: Order) -> &mut Self {
        let e = m.elements;
        let (m11, m12, m13) = (e[0], e[4], e[8]);
        let (m21, m22, m23) = (e[1], e[5], e[9]);
        let (m31, m32, m33) = (e[2], e[6], e[10]);
        let atan2 = js::atan2;
        match order {
            Order::XYZ => {
                self.y = js::asin(clamp(m13, -1., 1.));
                if m13.abs() < 0.9999999 {
                    self.x = atan2(-m23, m33);
                    self.z = atan2(-m12, m11);
                } else {
                    self.x = atan2(m32, m22);
                    self.z = 0.;
                }
            }
            Order::YXZ => {
                self.x = js::asin(-clamp(m23, -1., 1.));
                if m23.abs() < 0.9999999 {
                    self.y = atan2(m13, m33);
                    self.z = atan2(m21, m22);
                } else {
                    self.y = atan2(-m31, m11);
                    self.z = 0.;
                }
            }
            Order::ZXY => {
                self.x = js::asin(clamp(m32, -1., 1.));
                if m32.abs() < 0.9999999 {
                    self.y = atan2(-m31, m33);
                    self.z = atan2(-m12, m22);
                } else {
                    self.y = 0.;
                    self.z = atan2(m21, m11);
                }
            }
            Order::ZYX => {
                self.y = js::asin(-clamp(m31, -1., 1.));
                if m31.abs() < 0.9999999 {
                    self.x = atan2(m32, m33);
                    self.z = atan2(m21, m11);
                } else {
                    self.x = 0.;
                    self.z = atan2(-m12, m22);
                }
            }
            Order::YZX => {
                self.z = js::asin(clamp(m21, -1., 1.));
                if m21.abs() < 0.9999999 {
                    self.x = atan2(-m23, m22);
                    self.y = atan2(-m31, m11);
                } else {
                    self.x = 0.;
                    self.y = atan2(m13, m33);
                }
            }
            Order::XZY => {
                self.z = js::asin(-clamp(m12, -1., 1.));
                if m12.abs() < 0.9999999 {
                    self.x = atan2(m32, m22);
                    self.y = atan2(m13, m11);
                } else {
                    self.x = atan2(-m23, m33);
                    self.y = 0.;
                }
            }
        }
        self.order = order;
        self
    }
    pub fn set_from_quaternion(&mut self, q: Quaternion, order: Order) -> &mut Self {
        self.set_from_rotation_matrix(*Matrix4::default().make_rotation_from_quaternion(q), order)
    }
}

impl Quaternion {
    pub const fn new(x: f64, y: f64, z: f64, w: f64) -> Self {
        Self { x, y, z, w }
    }
    pub fn set(&mut self, x: f64, y: f64, z: f64, w: f64) -> &mut Self {
        *self = Self { x, y, z, w };
        self
    }
    pub fn copy(&mut self, q: Self) -> &mut Self {
        *self = q;
        self
    }
    pub fn identity(&mut self) -> &mut Self {
        self.set(0., 0., 0., 1.)
    }
    pub fn set_from_euler(&mut self, e: Euler) -> &mut Self {
        let (c1, c2, c3) = (js::cos(e.x / 2.), js::cos(e.y / 2.), js::cos(e.z / 2.));
        let (s1, s2, s3) = (js::sin(e.x / 2.), js::sin(e.y / 2.), js::sin(e.z / 2.));
        // Products are grouped left to right, so the two terms can be named.
        let (xa, xb) = (s1 * c2 * c3, c1 * s2 * s3);
        let (ya, yb) = (c1 * s2 * c3, s1 * c2 * s3);
        let (za, zb) = (c1 * c2 * s3, s1 * s2 * c3);
        let (wa, wb) = (c1 * c2 * c3, s1 * s2 * s3);
        *self = match e.order {
            Order::XYZ => Self::new(xa + xb, ya - yb, za + zb, wa - wb),
            Order::YXZ => Self::new(xa + xb, ya - yb, za - zb, wa + wb),
            Order::ZXY => Self::new(xa - xb, ya + yb, za + zb, wa - wb),
            Order::ZYX => Self::new(xa - xb, ya + yb, za - zb, wa + wb),
            Order::YZX => Self::new(xa + xb, ya + yb, za - zb, wa - wb),
            Order::XZY => Self::new(xa - xb, ya - yb, za + zb, wa + wb),
        };
        self
    }
    pub fn set_from_axis_angle(&mut self, axis: Vector3, angle: f64) -> &mut Self {
        let half = angle / 2.;
        let s = js::sin(half);
        self.set(axis.x * s, axis.y * s, axis.z * s, js::cos(half))
    }
    pub fn set_from_rotation_matrix(&mut self, m: Matrix4) -> &mut Self {
        let e = m.elements;
        let (m11, m12, m13) = (e[0], e[4], e[8]);
        let (m21, m22, m23) = (e[1], e[5], e[9]);
        let (m31, m32, m33) = (e[2], e[6], e[10]);
        let trace = m11 + m22 + m33;
        if trace > 0. {
            let s = 0.5 / (trace + 1.).sqrt();
            self.set((m32 - m23) * s, (m13 - m31) * s, (m21 - m12) * s, 0.25 / s)
        } else if m11 > m22 && m11 > m33 {
            let s = 2. * (1. + m11 - m22 - m33).sqrt();
            self.set(0.25 * s, (m12 + m21) / s, (m13 + m31) / s, (m32 - m23) / s)
        } else if m22 > m33 {
            let s = 2. * (1. + m22 - m11 - m33).sqrt();
            self.set((m12 + m21) / s, 0.25 * s, (m23 + m32) / s, (m13 - m31) / s)
        } else {
            let s = 2. * (1. + m33 - m11 - m22).sqrt();
            self.set((m13 + m31) / s, (m23 + m32) / s, 0.25 * s, (m21 - m12) / s)
        }
    }
    pub fn set_from_unit_vectors(&mut self, from: Vector3, to: Vector3) -> &mut Self {
        let r = from.dot(to) + 1.;
        if r < 1e-8 {
            if from.x.abs() > from.z.abs() {
                self.set(-from.y, from.x, 0., 0.);
            } else {
                self.set(0., -from.z, from.y, 0.);
            }
        } else {
            self.set(from.y * to.z - from.z * to.y, from.z * to.x - from.x * to.z, from.x * to.y - from.y * to.x, r);
        }
        self.normalize()
    }
    pub fn dot(&self, q: Self) -> f64 {
        self.x * q.x + self.y * q.y + self.z * q.z + self.w * q.w
    }
    pub fn angle_to(&self, q: Self) -> f64 {
        2. * js::acos(clamp(self.dot(q), -1., 1.).abs())
    }
    pub fn conjugate(&mut self) -> &mut Self {
        self.x *= -1.;
        self.y *= -1.;
        self.z *= -1.;
        self
    }
    pub fn invert(&mut self) -> &mut Self {
        self.conjugate()
    }
    pub fn length(&self) -> f64 {
        self.dot(*self).sqrt()
    }
    pub fn normalize(&mut self) -> &mut Self {
        let l = self.length();
        if l == 0. {
            return self.identity();
        }
        let l = 1. / l;
        self.set(self.x * l, self.y * l, self.z * l, self.w * l)
    }
    pub fn multiply(&mut self, q: Self) -> &mut Self {
        self.multiply_quaternions(*self, q)
    }
    pub fn premultiply(&mut self, q: Self) -> &mut Self {
        self.multiply_quaternions(q, *self)
    }
    pub fn multiply_quaternions(&mut self, a: Self, b: Self) -> &mut Self {
        self.set(
            a.x * b.w + a.w * b.x + a.y * b.z - a.z * b.y,
            a.y * b.w + a.w * b.y + a.z * b.x - a.x * b.z,
            a.z * b.w + a.w * b.z + a.x * b.y - a.y * b.x,
            a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z,
        )
    }
    pub fn slerp(&mut self, q: Self, t: f64) -> &mut Self {
        let Self { mut x, mut y, mut z, mut w } = q;
        let mut dot = self.dot(q);
        if dot < 0. {
            (x, y, z, w) = (-x, -y, -z, -w);
            dot = -dot;
        }
        let (mut s, mut t) = (1. - t, t);
        let small = dot >= 0.9995;
        if !small {
            let theta = js::acos(dot);
            let sin = js::sin(theta);
            s = js::sin(s * theta) / sin;
            t = js::sin(t * theta) / sin;
        }
        self.set(self.x * s + x * t, self.y * s + y * t, self.z * s + z * t, self.w * s + w * t);
        if small { self.normalize() } else { self }
    }
}
