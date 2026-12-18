use super::{Euler, Order, Quaternion, Vector3, v3};
use crate::js;

/// Column-major, like `elements` in three.js.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Matrix3 {
    pub elements: [f64; 9],
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Matrix4 {
    pub elements: [f64; 16],
}
impl Default for Matrix3 {
    fn default() -> Self {
        Self { elements: [1., 0., 0., 0., 1., 0., 0., 0., 1.] }
    }
}
impl Default for Matrix4 {
    fn default() -> Self {
        Self::new()
    }
}

impl Matrix3 {
    /// Arguments in row-major order.
    #[rustfmt::skip]
    #[allow(clippy::too_many_arguments)]
    pub fn set(&mut self, n11: f64, n12: f64, n13: f64, n21: f64, n22: f64, n23: f64, n31: f64, n32: f64, n33: f64) -> &mut Self {
        self.elements = [n11, n21, n31, n12, n22, n32, n13, n23, n33];
        self
    }
    pub fn set_from_matrix4(&mut self, m: Matrix4) -> &mut Self {
        let e = m.elements;
        self.set(e[0], e[4], e[8], e[1], e[5], e[9], e[2], e[6], e[10])
    }
    pub fn invert(&mut self) -> &mut Self {
        let [n11, n21, n31, n12, n22, n32, n13, n23, n33] = self.elements;
        let t11 = n33 * n22 - n32 * n23;
        let t12 = n32 * n13 - n33 * n12;
        let t13 = n23 * n12 - n22 * n13;
        let det = n11 * t11 + n21 * t12 + n31 * t13;
        if det == 0. {
            self.elements = [0.; 9];
            return self;
        }
        let d = 1. / det;
        self.elements = [
            t11 * d,
            (n31 * n23 - n33 * n21) * d,
            (n32 * n21 - n31 * n22) * d,
            t12 * d,
            (n33 * n11 - n31 * n13) * d,
            (n31 * n12 - n32 * n11) * d,
            t13 * d,
            (n21 * n13 - n23 * n11) * d,
            (n22 * n11 - n21 * n12) * d,
        ];
        self
    }
    pub fn transpose(&mut self) -> &mut Self {
        self.elements.swap(1, 3);
        self.elements.swap(2, 6);
        self.elements.swap(5, 7);
        self
    }
    pub fn get_normal_matrix(&mut self, m: Matrix4) -> &mut Self {
        self.set_from_matrix4(m).invert().transpose()
    }
    #[allow(clippy::too_many_arguments)]
    pub fn set_uv_transform(&mut self, tx: f64, ty: f64, sx: f64, sy: f64, rotation: f64, cx: f64, cy: f64) -> &mut Self {
        let (c, s) = (js::cos(rotation), js::sin(rotation));
        self.set(
            sx * c,
            sx * s,
            -sx * (c * cx + s * cy) + cx + tx,
            -sy * s,
            sy * c,
            -sy * (-s * cx + c * cy) + cy + ty,
            0.,
            0.,
            1.,
        )
    }
}

impl Matrix4 {
    pub const fn new() -> Self {
        Self { elements: [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.] }
    }
    /// Rows in reading order.
    #[rustfmt::skip]
    fn rows(&mut self, r: [f64; 16]) -> &mut Self {
        self.elements = [
            r[0], r[4], r[8], r[12], r[1], r[5], r[9], r[13],
            r[2], r[6], r[10], r[14], r[3], r[7], r[11], r[15],
        ];
        self
    }
    /// `set(n11, n12, …)`: the sixteen values of the original call as an array.
    pub fn set(&mut self, rows: [f64; 16]) -> &mut Self {
        self.rows(rows)
    }
    pub fn identity(&mut self) -> &mut Self {
        *self = Self::new();
        self
    }
    pub fn copy(&mut self, m: Self) -> &mut Self {
        *self = m;
        self
    }
    pub fn copy_position(&mut self, m: Self) -> &mut Self {
        self.elements[12..15].copy_from_slice(&m.elements[12..15]);
        self
    }
    pub fn extract_basis(&self) -> [Vector3; 3] {
        if self.determinant_affine() == 0. {
            return [v3(1., 0., 0.), v3(0., 1., 0.), v3(0., 0., 1.)];
        }
        [0, 1, 2].map(|i| *Vector3::default().set_from_matrix_column(*self, i))
    }
    #[rustfmt::skip]
    pub fn make_basis(&mut self, x: Vector3, y: Vector3, z: Vector3) -> &mut Self {
        self.rows([
            x.x, y.x, z.x, 0.,
            x.y, y.y, z.y, 0.,
            x.z, y.z, z.z, 0.,
            0., 0., 0., 1.,
        ])
    }
    pub fn extract_rotation(&mut self, m: Self) -> &mut Self {
        if m.determinant_affine() == 0. {
            return self.identity();
        }
        let e = m.elements;
        self.identity();
        for i in 0..3 {
            let scale = 1. / Vector3::default().set_from_matrix_column(m, i).length();
            for j in 0..3 {
                self.elements[i * 4 + j] = e[i * 4 + j] * scale;
            }
        }
        self
    }
    pub fn make_rotation_from_euler(&mut self, r: Euler) -> &mut Self {
        let (a, b) = (js::cos(r.x), js::sin(r.x));
        let (c, d) = (js::cos(r.y), js::sin(r.y));
        let (e, f) = (js::cos(r.z), js::sin(r.z));
        self.identity();
        let te = &mut self.elements;
        match r.order {
            Order::XYZ => {
                let (ae, af, be, bf) = (a * e, a * f, b * e, b * f);
                te[0] = c * e;
                te[4] = -c * f;
                te[8] = d;
                te[1] = af + be * d;
                te[5] = ae - bf * d;
                te[9] = -b * c;
                te[2] = bf - ae * d;
                te[6] = be + af * d;
                te[10] = a * c;
            }
            Order::YXZ => {
                let (ce, cf, de, df) = (c * e, c * f, d * e, d * f);
                te[0] = ce + df * b;
                te[4] = de * b - cf;
                te[8] = a * d;
                te[1] = a * f;
                te[5] = a * e;
                te[9] = -b;
                te[2] = cf * b - de;
                te[6] = df + ce * b;
                te[10] = a * c;
            }
            Order::ZXY => {
                let (ce, cf, de, df) = (c * e, c * f, d * e, d * f);
                te[0] = ce - df * b;
                te[4] = -a * f;
                te[8] = de + cf * b;
                te[1] = cf + de * b;
                te[5] = a * e;
                te[9] = df - ce * b;
                te[2] = -a * d;
                te[6] = b;
                te[10] = a * c;
            }
            Order::ZYX => {
                let (ae, af, be, bf) = (a * e, a * f, b * e, b * f);
                te[0] = c * e;
                te[4] = be * d - af;
                te[8] = ae * d + bf;
                te[1] = c * f;
                te[5] = bf * d + ae;
                te[9] = af * d - be;
                te[2] = -d;
                te[6] = b * c;
                te[10] = a * c;
            }
            Order::YZX => {
                let (ac, ad, bc, bd) = (a * c, a * d, b * c, b * d);
                te[0] = c * e;
                te[4] = bd - ac * f;
                te[8] = bc * f + ad;
                te[1] = f;
                te[5] = a * e;
                te[9] = -b * e;
                te[2] = -d * e;
                te[6] = ad * f + bc;
                te[10] = ac - bd * f;
            }
            Order::XZY => {
                let (ac, ad, bc, bd) = (a * c, a * d, b * c, b * d);
                te[0] = c * e;
                te[4] = -f;
                te[8] = d * e;
                te[1] = ac * f + bd;
                te[5] = a * e;
                te[9] = ad * f - bc;
                te[2] = bc * f - ad;
                te[6] = b * e;
                te[10] = bd * f + ac;
            }
        }
        self
    }
    pub fn make_rotation_from_quaternion(&mut self, q: Quaternion) -> &mut Self {
        self.compose(Vector3::default(), q, v3(1., 1., 1.))
    }
    pub fn look_at(&mut self, eye: Vector3, target: Vector3, up: Vector3) -> &mut Self {
        let mut z = *eye.clone().sub(target);
        if z.length_sq() == 0. {
            z.z = 1.;
        }
        z.normalize();
        let mut x = *up.clone().cross(z);
        if x.length_sq() == 0. {
            if up.z.abs() == 1. {
                z.x += 0.0001;
            } else {
                z.z += 0.0001;
            }
            z.normalize();
            x = *up.clone().cross(z);
        }
        x.normalize();
        let y = *z.clone().cross(x);
        for (i, v) in [x, y, z].into_iter().enumerate() {
            self.elements[i * 4] = v.x;
            self.elements[i * 4 + 1] = v.y;
            self.elements[i * 4 + 2] = v.z;
        }
        self
    }
    pub fn multiply(&mut self, m: Self) -> &mut Self {
        self.multiply_matrices(*self, m)
    }
    pub fn premultiply(&mut self, m: Self) -> &mut Self {
        self.multiply_matrices(m, *self)
    }
    pub fn multiply_matrices(&mut self, a: Self, b: Self) -> &mut Self {
        let (a, b) = (a.elements, b.elements);
        for column in 0..4 {
            let k = column * 4;
            for row in 0..4 {
                self.elements[k + row] = a[row] * b[k] + a[4 + row] * b[k + 1] + a[8 + row] * b[k + 2] + a[12 + row] * b[k + 3];
            }
        }
        self
    }
    pub fn multiply_scalar(&mut self, s: f64) -> &mut Self {
        self.elements.iter_mut().for_each(|e| *e *= s);
        self
    }
    pub fn determinant_affine(&self) -> f64 {
        let e = self.elements;
        let (n11, n12, n13) = (e[0], e[4], e[8]);
        let (n21, n22, n23) = (e[1], e[5], e[9]);
        let (n31, n32, n33) = (e[2], e[6], e[10]);
        n11 * (n22 * n33 - n23 * n32) - n12 * (n21 * n33 - n23 * n31) + n13 * (n21 * n32 - n22 * n31)
    }
    #[rustfmt::skip]
    pub fn determinant(&self) -> f64 {
        let e = self.elements;
        let (n11, n12, n13, n14) = (e[0], e[4], e[8], e[12]);
        let (n21, n22, n23, n24) = (e[1], e[5], e[9], e[13]);
        let (n31, n32, n33, n34) = (e[2], e[6], e[10], e[14]);
        let (n41, n42, n43, n44) = (e[3], e[7], e[11], e[15]);
        let t11 = n23 * n34 - n24 * n33;
        let t12 = n22 * n34 - n24 * n32;
        let t13 = n22 * n33 - n23 * n32;
        let t21 = n21 * n34 - n24 * n31;
        let t22 = n21 * n33 - n23 * n31;
        let t23 = n21 * n32 - n22 * n31;
        n11 * (n42 * t11 - n43 * t12 + n44 * t13) - n12 * (n41 * t11 - n43 * t21 + n44 * t22)
            + n13 * (n41 * t12 - n42 * t21 + n44 * t23) - n14 * (n41 * t13 - n42 * t22 + n43 * t23)
    }
    pub fn transpose(&mut self) -> &mut Self {
        for (a, b) in [(1, 4), (2, 8), (6, 9), (3, 12), (7, 13), (11, 14)] {
            self.elements.swap(a, b);
        }
        self
    }
    pub fn set_position(&mut self, x: f64, y: f64, z: f64) -> &mut Self {
        self.elements[12..15].copy_from_slice(&[x, y, z]);
        self
    }
    pub fn invert(&mut self) -> &mut Self {
        let [n11, n21, n31, n41, n12, n22, n32, n42, n13, n23, n33, n43, n14, n24, n34, n44] = self.elements;
        let t1 = n11 * n22 - n21 * n12;
        let t2 = n11 * n32 - n31 * n12;
        let t3 = n11 * n42 - n41 * n12;
        let t4 = n21 * n32 - n31 * n22;
        let t5 = n21 * n42 - n41 * n22;
        let t6 = n31 * n42 - n41 * n32;
        let t7 = n13 * n24 - n23 * n14;
        let t8 = n13 * n34 - n33 * n14;
        let t9 = n13 * n44 - n43 * n14;
        let t10 = n23 * n34 - n33 * n24;
        let t11 = n23 * n44 - n43 * n24;
        let t12 = n33 * n44 - n43 * n34;
        let det = t1 * t12 - t2 * t11 + t3 * t10 + t4 * t9 - t5 * t8 + t6 * t7;
        if det == 0. {
            self.elements = [0.; 16];
            return self;
        }
        let d = 1. / det;
        self.elements = [
            (n22 * t12 - n32 * t11 + n42 * t10) * d,
            (n31 * t11 - n21 * t12 - n41 * t10) * d,
            (n24 * t6 - n34 * t5 + n44 * t4) * d,
            (n33 * t5 - n23 * t6 - n43 * t4) * d,
            (n32 * t9 - n12 * t12 - n42 * t8) * d,
            (n11 * t12 - n31 * t9 + n41 * t8) * d,
            (n34 * t3 - n14 * t6 - n44 * t2) * d,
            (n13 * t6 - n33 * t3 + n43 * t2) * d,
            (n12 * t11 - n22 * t9 + n42 * t7) * d,
            (n21 * t9 - n11 * t11 - n41 * t7) * d,
            (n14 * t5 - n24 * t3 + n44 * t1) * d,
            (n23 * t3 - n13 * t5 - n43 * t1) * d,
            (n22 * t8 - n12 * t10 - n32 * t7) * d,
            (n11 * t10 - n21 * t8 + n31 * t7) * d,
            (n24 * t2 - n14 * t4 - n34 * t1) * d,
            (n13 * t4 - n23 * t2 + n33 * t1) * d,
        ];
        self
    }
    pub fn scale(&mut self, v: Vector3) -> &mut Self {
        for i in 0..4 {
            self.elements[i] *= v.x;
            self.elements[4 + i] *= v.y;
            self.elements[8 + i] *= v.z;
        }
        self
    }
    pub fn get_max_scale_on_axis(&self) -> f64 {
        let e = self.elements;
        let sq = |i: usize| e[i] * e[i] + e[i + 1] * e[i + 1] + e[i + 2] * e[i + 2];
        js::max(js::max(sq(0), sq(4)), sq(8)).sqrt()
    }
    pub fn make_translation(&mut self, x: f64, y: f64, z: f64) -> &mut Self {
        self.identity().set_position(x, y, z)
    }
    #[rustfmt::skip]
    pub fn make_rotation_x(&mut self, theta: f64) -> &mut Self {
        let (c, s) = (js::cos(theta), js::sin(theta));
        self.rows([1., 0., 0., 0.,  0., c, -s, 0.,  0., s, c, 0.,  0., 0., 0., 1.])
    }
    #[rustfmt::skip]
    pub fn make_rotation_y(&mut self, theta: f64) -> &mut Self {
        let (c, s) = (js::cos(theta), js::sin(theta));
        self.rows([c, 0., s, 0.,  0., 1., 0., 0.,  -s, 0., c, 0.,  0., 0., 0., 1.])
    }
    #[rustfmt::skip]
    pub fn make_rotation_z(&mut self, theta: f64) -> &mut Self {
        let (c, s) = (js::cos(theta), js::sin(theta));
        self.rows([c, -s, 0., 0.,  s, c, 0., 0.,  0., 0., 1., 0.,  0., 0., 0., 1.])
    }
    #[rustfmt::skip]
    pub fn make_rotation_axis(&mut self, axis: Vector3, angle: f64) -> &mut Self {
        let (c, s) = (js::cos(angle), js::sin(angle));
        let t = 1. - c;
        let Vector3 { x, y, z } = axis;
        let (tx, ty) = (t * x, t * y);
        self.rows([
            tx * x + c, tx * y - s * z, tx * z + s * y, 0.,
            tx * y + s * z, ty * y + c, ty * z - s * x, 0.,
            tx * z - s * y, ty * z + s * x, t * z * z + c, 0.,
            0., 0., 0., 1.,
        ])
    }
    #[rustfmt::skip]
    pub fn make_scale(&mut self, x: f64, y: f64, z: f64) -> &mut Self {
        self.rows([x, 0., 0., 0.,  0., y, 0., 0.,  0., 0., z, 0.,  0., 0., 0., 1.])
    }
    pub fn compose(&mut self, position: Vector3, q: Quaternion, scale: Vector3) -> &mut Self {
        let Quaternion { x, y, z, w } = q;
        let (x2, y2, z2) = (x + x, y + y, z + z);
        let (xx, xy, xz) = (x * x2, x * y2, x * z2);
        let (yy, yz, zz) = (y * y2, y * z2, z * z2);
        let (wx, wy, wz) = (w * x2, w * y2, w * z2);
        let Vector3 { x: sx, y: sy, z: sz } = scale;
        self.elements = [
            (1. - (yy + zz)) * sx,
            (xy + wz) * sx,
            (xz - wy) * sx,
            0.,
            (xy - wz) * sy,
            (1. - (xx + zz)) * sy,
            (yz + wx) * sy,
            0.,
            (xz + wy) * sz,
            (yz - wx) * sz,
            (1. - (xx + yy)) * sz,
            0.,
            position.x,
            position.y,
            position.z,
            1.,
        ];
        self
    }
    /// Position, rotation and scale.
    pub fn decompose(&self) -> (Vector3, Quaternion, Vector3) {
        let position = *Vector3::default().set_from_matrix_position(*self);
        let det = self.determinant_affine();
        if det == 0. {
            return (position, Quaternion::default(), v3(1., 1., 1.));
        }
        let length = |i| Vector3::default().set_from_matrix_column(*self, i).length();
        let mut scale = v3(length(0), length(1), length(2));
        if det < 0. {
            scale.x = -scale.x;
        }
        let mut m = *self;
        for (i, s) in [scale.x, scale.y, scale.z].into_iter().enumerate() {
            let inverse = 1. / s;
            for e in &mut m.elements[i * 4..i * 4 + 3] {
                *e *= inverse;
            }
        }
        (position, *Quaternion::default().set_from_rotation_matrix(m), scale)
    }
    /// WebGL depth range, -1 to 1.
    #[rustfmt::skip]
    pub fn make_perspective(&mut self, left: f64, right: f64, top: f64, bottom: f64, near: f64, far: f64) -> &mut Self {
        let x = 2. * near / (right - left);
        let y = 2. * near / (top - bottom);
        let a = (right + left) / (right - left);
        let b = (top + bottom) / (top - bottom);
        let c = -(far + near) / (far - near);
        let d = (-2. * far * near) / (far - near);
        self.rows([x, 0., a, 0.,  0., y, b, 0.,  0., 0., c, d,  0., 0., -1., 0.])
    }
    #[rustfmt::skip]
    pub fn make_orthographic(&mut self, left: f64, right: f64, top: f64, bottom: f64, near: f64, far: f64) -> &mut Self {
        let x = 2. / (right - left);
        let y = 2. / (top - bottom);
        let a = -(right + left) / (right - left);
        let b = -(top + bottom) / (top - bottom);
        let c = -2. / (far - near);
        let d = -(far + near) / (far - near);
        self.rows([x, 0., 0., a,  0., y, 0., b,  0., 0., c, d,  0., 0., 0., 1.])
    }
    pub fn from_array(&mut self, a: &[f64], offset: usize) -> &mut Self {
        self.elements.copy_from_slice(&a[offset..offset + 16]);
        self
    }
}
