//! Builds one figure straight into the vertex arrays the renderer uploads.
//! Every transform rounds the stored numbers to f32, as the web's does, so
//! the steps may not be folded into one matrix.
use crate::geom::{Geometry, Has, Vertex};
use seoul_math::{cos, pow, sin};
use std::f64::consts::PI;

pub type Point = [f64; 3];
/// Position and brightness of one vertex.
pub type Sample = [f64; 4];

/// The geometry of one outfit and pose, as far as it is built.
#[derive(Default)]
pub struct Figure {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
}

/// Column-major.
type Linear = [f64; 9];
const IDENTITY: Linear = [1., 0., 0., 0., 1., 0., 0., 0., 1.];

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn length(v: Point) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}
fn unit(v: Point) -> Point {
    let n = length(v);
    let k = 1. / (if n == 0. { 1. } else { n });
    v.map(|x| x * k)
}
fn store(v: Point) -> [f32; 3] {
    v.map(|x| x as f32)
}
fn load(v: [f32; 3]) -> Point {
    v.map(|x| x as f64)
}
fn apply(m: &Linear, [x, y, z]: Point) -> Point {
    [0, 1, 2].map(|i| m[i] * x + m[3 + i] * y + m[6 + i] * z)
}
/// Inverse transpose.
fn normal_matrix([n11, n21, n31, n12, n22, n32, n13, n23, n33]: Linear) -> Linear {
    let t11 = n33 * n22 - n32 * n23;
    let t12 = n32 * n13 - n33 * n12;
    let t13 = n23 * n12 - n22 * n13;
    let d = 1. / (n11 * t11 + n21 * t12 + n31 * t13);
    [
        t11 * d,
        t12 * d,
        t13 * d,
        (n31 * n23 - n33 * n21) * d,
        (n33 * n11 - n31 * n13) * d,
        (n21 * n13 - n23 * n11) * d,
        (n32 * n21 - n31 * n22) * d,
        (n31 * n12 - n32 * n11) * d,
        (n22 * n11 - n21 * n12) * d,
    ]
}
/// The turn from straight up to the unit vector `to`.
fn from_up(to: Point) -> Linear {
    let r = to[1] + 1.;
    let q = if r < 1e-8 { [0., 0., 1., 0.] } else { [to[2], 0., -to[0], r] };
    let n = 1. / (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    let [x, y, z, w] = q.map(|v| v * n);
    let (x2, y2, z2) = (x + x, y + y, z + z);
    let (xx, xy, xz) = (x * x2, x * y2, x * z2);
    let (yy, yz, zz) = (y * y2, y * z2, z * z2);
    let (wx, wy, wz) = (w * x2, w * y2, w * z2);
    [1. - (yy + zz), xy + wz, xz - wy, xy - wz, 1. - (xx + zz), yz + wx, xz + wy, yz - wx, 1. - (xx + yy)]
}
/// Linear colour of a 0xrrggbb number.
fn linear(hex: u32) -> Point {
    [16, 8, 0].map(|shift| {
        let c = (hex >> shift & 255) as f64 / 255.;
        if c < 0.04045 { c * 0.0773993808 } else { pow(c * 0.9478672986 + 0.0521327014, 2.4) }
    })
}

/// The vertices from here to the end, still open to transforms.
pub struct Part<'a> {
    figure: &'a mut Figure,
    start: usize,
}
impl Part<'_> {
    fn transform(self, m: Linear, t: Point) -> Self {
        let normal = normal_matrix(m);
        for v in &mut self.figure.vertices[self.start..] {
            let [x, y, z] = apply(&m, load(v.position));
            v.position = store([x + t[0], y + t[1], z + t[2]]);
            v.normal = store(unit(apply(&normal, load(v.normal))));
        }
        self
    }
    pub fn scale(self, x: f64, y: f64, z: f64) -> Self {
        self.transform([x, 0., 0., 0., y, 0., 0., 0., z], [0.; 3])
    }
    pub fn rotate_x(self, angle: f64) -> Self {
        let (c, s) = (cos(angle), sin(angle));
        self.transform([1., 0., 0., 0., c, s, 0., -s, c], [0.; 3])
    }
    pub fn rotate_y(self, angle: f64) -> Self {
        let (c, s) = (cos(angle), sin(angle));
        self.transform([c, 0., -s, 0., 1., 0., s, 0., c], [0.; 3])
    }
    /// Turns straight up into the unit vector `to`.
    pub fn aim(self, to: Point) -> Self {
        self.transform(from_up(to), [0.; 3])
    }
    pub fn translate(self, x: f64, y: f64, z: f64) -> Self {
        self.transform(IDENTITY, [x, y, z])
    }
    /// Multiplies the stored colour of vertex `i` of this part.
    pub fn tint(&mut self, i: usize, k: Point) {
        let c = &mut self.figure.vertices[self.start + i].color;
        *c = std::array::from_fn(|j| (c[j] as f64 * k[j]) as f32);
    }
    pub fn paint(&mut self, i: usize, rgb: Point) {
        self.figure.vertices[self.start + i].color = store(rgb);
    }
}

impl Figure {
    pub fn vertices(&self) -> usize {
        self.vertices.len()
    }
    pub fn build(self) -> Geometry {
        let has = Has { normal: true, uv: false, color: true };
        Geometry { vertices: self.vertices, indices: self.indices, has, ..Geometry::default() }
    }
    /// The part that starts at a vertex.
    pub fn from(&mut self, start: usize) -> Part<'_> {
        Part { figure: self, start }
    }
    fn vertex(&mut self, position: Point, normal: Point) {
        self.vertices.push(Vertex { position: store(position), normal: store(normal), ..Vertex::default() });
    }
    fn triangles(&mut self, start: usize, list: impl IntoIterator<Item = usize>) {
        self.indices.extend(list.into_iter().map(|i| (start + i) as u32));
    }
    /// Closes a part that began at `start` in one colour.
    fn finish(&mut self, start: usize, color: u32) -> Part<'_> {
        let color = store(linear(color));
        self.vertices[start..].iter_mut().for_each(|v| v.color = color);
        self.from(start)
    }
    /// Unit sphere with 9 by 6 segments.
    fn ball(&mut self, color: u32) -> Part<'_> {
        let start = self.vertices();
        for iy in 0..=6 {
            let y = cos(iy as f64 / 6. * PI);
            let ring = (1. - y * y).sqrt();
            for ix in 0..=9 {
                let phi = ix as f64 / 9. * (PI * 2.);
                let p = [-ring * cos(phi), y, ring * sin(phi)];
                self.vertex(p, unit(p));
            }
        }
        for iy in 0..6 {
            for ix in 0..9 {
                let b = iy * 10 + ix;
                let (a, c) = (b + 1, b + 10);
                if iy != 0 {
                    self.triangles(start, [a, b, c + 1]);
                }
                if iy != 5 {
                    self.triangles(start, [b, c, c + 1]);
                }
            }
        }
        self.finish(start, color)
    }
    pub fn oval(&mut self, color: u32, [x, y, z]: Point, w: f64, h: f64, d: f64, angle: f64) {
        self.ball(color).scale(w / 2., h / 2., d / 2.).rotate_x(angle).translate(x, y, z);
    }
    pub fn panel(&mut self, color: u32, [x, y, z]: Point, w: f64, h: f64, d: f64, angle: f64) {
        let start = self.vertices();
        let size = [w / 2., h / 2., d / 2.];
        // Axes across, down and out, with the sign of each.
        for (u, v, out, su, sv, so) in [
            (2, 1, 0, -1., -1., 1.),
            (2, 1, 0, 1., -1., -1.),
            (0, 2, 1, 1., 1., 1.),
            (0, 2, 1, 1., -1., -1.),
            (0, 1, 2, 1., -1., 1.),
            (0, 1, 2, -1., -1., -1.),
        ] {
            let first = self.vertices() - start;
            for (x, y) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                let (mut p, mut n) = ([0.; 3], [0.; 3]);
                p[u] = x * size[u] * su;
                p[v] = y * size[v] * sv;
                p[out] = size[out] * so;
                n[out] = so;
                self.vertex(p, n);
            }
            self.triangles(start, [0, 2, 1, 2, 3, 1].map(|i| first + i));
        }
        self.finish(start, color).rotate_x(angle).translate(x, y, z);
    }
    /// A capped rod with six sides, `r` wide at the start and `s` at the end.
    pub fn limb(&mut self, color: u32, from: Point, to: Point, r: f64, s: f64) {
        let start = self.vertices();
        let delta = sub(to, from);
        let height = length(delta);
        let half = height / 2.;
        let slope = (r - s) / height;
        let side = |x: usize| {
            let theta = x as f64 / 6. * (PI * 2.);
            (sin(theta), cos(theta))
        };
        for (radius, y) in [(0. * (r - s) + s, -0. * height + half), (1. * (r - s) + s, -height + half)] {
            for x in 0..=6 {
                let (sine, cosine) = side(x);
                self.vertex([radius * sine, y, radius * cosine], unit([sine, slope, cosine]));
            }
        }
        for x in 0..6 {
            self.triangles(start, [x, x + 7, x + 1, x + 7, x + 8, x + 1]);
        }
        for (radius, sign) in [(s, 1.), (r, -1.)] {
            let first = self.vertices() - start;
            for _ in 0..6 {
                self.vertex([0., half * sign, 0.], [0., sign, 0.]);
            }
            for x in 0..=6 {
                let (sine, cosine) = side(x);
                self.vertex([radius * sine, half * sign, radius * cosine], [0., sign, 0.]);
            }
            for x in 0..6 {
                let (c, i) = (first + x, first + 6 + x);
                self.triangles(start, if sign > 0. { [i, i + 1, c] } else { [i + 1, i, c] });
            }
        }
        let mid = [0, 1, 2].map(|i| from[i] + (to[i] - from[i]) * 0.5);
        self.finish(start, color).aim(unit(delta)).translate(mid[0], mid[1], mid[2]);
    }
    /// The rim of one spectacle lens.
    pub fn rim(&mut self, color: u32) -> Part<'_> {
        let start = self.vertices();
        let (radius, tube) = (0.025, 0.0018);
        for j in 0..=4 {
            let v = 0. + j as f64 / 4. * (PI * 2.);
            for i in 0..=15 {
                let u = i as f64 / 15. * (PI * 2.);
                let p = [(radius + tube * cos(v)) * cos(u), (radius + tube * cos(v)) * sin(u), tube * sin(v)];
                self.vertex(p, unit(sub(p, [radius * cos(u), radius * sin(u), 0.])));
            }
        }
        for j in 1..=4 {
            for i in 1..=15 {
                let (a, b) = (16 * j + i - 1, 16 * (j - 1) + i - 1);
                self.triangles(start, [a, b, a + 1, b, b + 1, a + 1]);
            }
        }
        self.finish(start, color)
    }
    /// Rows run from bottom to top. Occlusion is baked into the colours.
    pub fn surface(
        &mut self,
        color: u32,
        rows: usize,
        cols: usize,
        wrap: bool,
        mut sample: impl FnMut(usize, usize) -> Sample,
    ) -> Part<'_> {
        let start = self.vertices();
        let first = self.indices.len();
        let rgb = linear(color);
        for r in 0..rows {
            for n in 0..cols {
                let [x, y, z, k] = sample(r, n);
                let color = store(rgb.map(|c| c * k));
                self.vertices.push(Vertex { position: store([x, y, z]), color, ..Vertex::default() });
                let (i, j) = (r * cols + n, r * cols + (n + 1) % cols);
                if r > 0 && (wrap || n < cols - 1) {
                    self.triangles(start, [i - cols, j - cols, j, j, i, i - cols]);
                }
            }
        }
        self.smooth(start, first);
        self.from(start)
    }
    /// Normals averaged over the triangles from index `first`, weighted by
    /// area. The sums are kept in f32.
    fn smooth(&mut self, start: usize, first: usize) {
        for t in self.indices[first..].chunks_exact(3) {
            let at = [t[0], t[1], t[2]].map(|i| i as usize);
            let [a, b, c] = at.map(|i| load(self.vertices[i].position));
            let (u, v) = (sub(c, b), sub(a, b));
            let face = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            for i in at {
                let n = load(self.vertices[i].normal);
                self.vertices[i].normal = store([n[0] + face[0], n[1] + face[1], n[2] + face[2]]);
            }
        }
        for v in &mut self.vertices[start..] {
            v.normal = store(unit(load(v.normal)));
        }
    }
    /// Sweep compressed and flared cloth sections between joint centres.
    /// Rings are position, radius, brightness and fold; the folds break the
    /// silhouette at flexion creases.
    pub fn fabric(&mut self, color: u32, from: Point, to: Point, rings: &[[f64; 4]]) {
        let axis = sub(to, from);
        let len = length(axis);
        self.surface(color, rings.len(), 10, true, |r, n| {
            let [t, w, k, fold] = rings[r];
            let a = 2. * PI * n as f64 / 10.;
            let (sine, cosine) = (sin(a), cos(a));
            [w * sine, len * t + fold * cosine, w * cosine, k * (0.91 + 0.09 * sin(3. * a + r as f64 * 0.24))]
        })
        .aim(unit(axis))
        .translate(from[0], from[1], from[2]);
    }
}
