//! Local drawing planes and the shared round bar.
use super::{FRAC_PI_2, Mesh, SIDES, TAU, Vec3, v};

// Local orthonormal panel. Axes follow the rake of the desk, not the camera.
#[derive(Clone, Copy)]
pub(super) struct Plane {
    pub(super) o: Vec3,
    pub(super) r: Vec3,
    pub(super) u: Vec3,
    pub(super) n: Vec3,
}
impl Plane {
    pub(super) fn new(o: Vec3, r: Vec3, u: Vec3) -> Self {
        Self {
            o,
            r,
            u,
            n: r.cross(u),
        }
    }
    pub(super) fn at(self, x: f32, y: f32, z: f32) -> Vec3 {
        self.o + self.r * x + self.u * y + self.n * z
    }
    pub(super) fn rect(self, m: &mut Mesh, x: f32, y: f32, z: f32, w: f32, h: f32, c: u32) {
        let o = self.at(x, y, z);
        let a = self.r * w * 0.5;
        let b = self.u * h * 0.5;
        m.quad(o - a - b, o + a - b, o + a + b, o - a + b, c)
    }
    pub(super) fn block(
        self,
        m: &mut Mesh,
        x: f32,
        y: f32,
        z: f32,
        w: f32,
        h: f32,
        t: f32,
        c: u32,
    ) {
        m.cuboid(self.at(x, y, z), self.r, self.u, self.n, v(w, h, t), c)
    }
    pub(super) fn disc(self, m: &mut Mesh, x: f32, y: f32, z: f32, r: f32, c: u32, facets: usize) {
        let o = self.at(x, y, z);
        let edge = |i: usize| {
            let (s, b) = (TAU * i as f32 / facets as f32).sin_cos();
            o + self.r * (r * b) + self.u * (r * s)
        };
        for i in (0..facets).step_by(2) {
            m.quad(o, edge(i), edge(i + 1), edge(i + 2), c)
        }
    }
    // Join two concentric edges (radius, depth), leaving the centre open.
    pub(super) fn ring(
        self,
        m: &mut Mesh,
        x: f32,
        y: f32,
        outer: (f32, f32),
        inner: (f32, f32),
        c: u32,
        facets: usize,
    ) {
        let o = self.at(x, y, 0.);
        let edge = |i: usize| {
            let (s, t) = (TAU * i as f32 / facets as f32).sin_cos();
            let radial = self.r * t + self.u * s;
            let point = |(r, z)| o + radial * r + self.n * z;
            (point(outer), point(inner))
        };
        let mut prev = edge(0);
        for i in 1..=facets {
            let next = edge(i);
            m.quad(prev.0, next.0, next.1, prev.1, c);
            prev = next;
        }
    }
    // Filled rounded rectangle with circular corners in the panel plane.
    pub(super) fn plate(
        self,
        m: &mut Mesh,
        x: f32,
        y: f32,
        z: f32,
        w: f32,
        h: f32,
        r: f32,
        c: u32,
    ) {
        let rw = w * 0.5 - r;
        let rh = h * 0.5 - r;
        self.rect(m, x, y, z, w, rh * 2., c);
        for sy in SIDES {
            self.rect(m, x, y + sy * (rh + r * 0.5), z, 2. * rw, r, c);
            for sx in SIDES {
                let o = self.at(x + sx * rw, y + sy * rh, z);
                let edge = |i: i32| {
                    let (s, b) = (FRAC_PI_2 * i as f32 / 4.).sin_cos();
                    o + self.r * (b * r * sx) + self.u * (s * r * sy)
                };
                for i in [0, 2] {
                    m.quad(o, edge(i), edge(i + 1), edge(i + 2), c)
                }
            }
        }
    }
    pub(super) fn text(self, m: &mut Mesh, x: f32, y: f32, z: f32, h: f32, s: &str, c: u32) {
        let width = s
            .chars()
            .map(|ch| if ch.is_ascii() { 0.85 } else { 1.14 })
            .sum::<f32>()
            * h;
        crate::fonts::lettering(
            m,
            crate::fonts::Weight::Bold.face(),
            s,
            self.at(x, y, z),
            self.r,
            self.u,
            width,
            h,
            c,
            24.,
        );
    }
}

pub(super) fn tube(m: &mut Mesh, a: Vec3, b: Vec3, r: f32, c: u32, n: usize) {
    let axis = (b - a).normalize();
    let right = axis.any_orthonormal_vector();
    let up = axis.cross(right);
    let edge = |i: usize| {
        let (s, t) = (i as f32 * TAU / n as f32).sin_cos();
        r * (t * right + s * up)
    };
    for i in 0..n {
        let u = edge(i);
        let w = edge(i + 1);
        m.quad(a + u, a + w, b + w, b + u, c)
    }
    for i in (0..n).step_by(2) {
        let (u, w, z) = (edge(i), edge(i + 1), edge(i + 2));
        m.quad(a, a + z, a + w, a + u, c);
        m.quad(b, b + u, b + w, b + z, c);
    }
}
