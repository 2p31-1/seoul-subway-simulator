//! Builds one piece of a person straight into the vertex arrays the renderer
//! uploads, with the bones that carry each vertex and the zone that colours
//! it. Pieces are modelled on the resting figure of `rig`.
use super::rig::{self, BONES, REST, Zone, arm, leg};
use crate::geom::{Extra, Geometry, Has, Vertex};
use seoul_math::{cos, pow, sin};
use std::f64::consts::PI;

pub type Point = [f64; 3];
/// Position and brightness of one vertex.
pub type Sample = [f64; 4];

/// The bones that share out the vertices of a part, by where they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grip {
    /// One bone carries it all.
    Bone(usize),
    /// Pelvis to head, the shoulders and the hem over the thighs.
    Trunk,
    /// The same but for the front of a long coat, which is open below and
    /// lies on the thigh of its side alone.
    Flap(usize),
    /// Of a side, 0 for the left.
    Arm(usize),
    /// As far as the wrist, whatever the hand does.
    Sleeve(usize),
    Leg(usize),
    /// Where the sleeve of a side is set into the trunk, so many thousandths
    /// with the sleeve.
    Shoulder(usize, u16),
    /// A trouser leg, which leaves the foot free.
    Shank(usize),
}
/// A long coat is not closed below this height.
pub const VENT: f64 = 0.80;
/// Up to three bones and their shares.
pub type Share = ([u8; 3], [f32; 3]);

/// Along a chain of bones the share passes from one to the next around the
/// joint between them, over the given half width.
fn chain(p: Point, bones: &[usize], widths: &[f64], out: &mut [f64; BONES]) {
    let mut rest = 1.;
    for (i, w) in widths.iter().enumerate() {
        let (a, b) = (bones[i], bones[i + 1]);
        let next = bones.get(i + 2).copied();
        let into = unit(sub(REST[b], REST[a]));
        let dir = unit(rig::add(into, next.map_or(into, |n| unit(sub(REST[n], REST[b])))));
        let t = rig::ease(rig::dot(sub(p, REST[b]), dir) / w * 0.5 + 0.5);
        out[a] += rest * (1. - t);
        rest *= t;
    }
    out[bones[widths.len()]] += rest;
}
impl Grip {
    fn share(self, p: Point) -> Share {
        let mut all = [0.; BONES];
        match self {
            Self::Bone(b) => all[b] = 1.,
            Self::Arm(s) => {
                let bones = [arm(s, 0), arm(s, 1), arm(s, 2), arm(s, 3), arm(s, 4)];
                chain(p, &bones, &[0.055, 0.045, 0.018, 0.014], &mut all);
            }
            Self::Sleeve(s) => chain(p, &[arm(s, 0), arm(s, 1), arm(s, 2)], &[0.055, 0.045], &mut all),
            Self::Shoulder(s, part) => {
                let part = f64::from(part) / 1000.;
                for (grip, share) in [(Self::Trunk, 1. - part), (Self::Sleeve(s), part)] {
                    let (bones, shares) = grip.share(p);
                    bones.iter().zip(shares).for_each(|(b, k)| all[usize::from(*b)] += share * f64::from(k));
                }
            }
            Self::Leg(s) => {
                let bones = [rig::PELVIS, leg(s, 0), leg(s, 1), leg(s, 2), leg(s, 3)];
                chain(p, &bones, &[0.075, 0.06, 0.03, 0.02], &mut all);
            }
            Self::Shank(s) => chain(p, &[rig::PELVIS, leg(s, 0), leg(s, 1)], &[0.075, 0.06], &mut all),
            Self::Trunk | Self::Flap(_) => {
                let bones = [rig::PELVIS, rig::SPINE, rig::CHEST, rig::NECK, rig::HEAD];
                chain(p, &bones, &[0.06, 0.07, 0.045, 0.04], &mut all);
                let s = usize::from(p[0] < 0.);
                let out = p[0].abs();
                // Cloth over the shoulder gives way to a raised arm.
                let up = rig::ease((p[1] - 1.16) / 0.16) * rig::ease((out - 0.05) / 0.09) * all[rig::CHEST];
                let far = 0.55 * rig::ease((out - 0.125) / 0.06);
                all[rig::CHEST] -= up;
                all[arm(s, 0)] += up * (1. - far);
                all[arm(s, 1)] += up * far;
                // The hem rides on the thighs.
                // All of a long one does, or it would sink into a lap.
                let low = (0.8 * rig::ease((0.945 - p[1]) / 0.13) + 0.2 * rig::ease((0.86 - p[1]) / 0.12)) * all[rig::PELVIS];
                let mut left = rig::ease(p[0] / 0.16 + 0.5);
                if let Self::Flap(side) = self {
                    let free = rig::ease((VENT + 0.02 - p[1]) / 0.10) * rig::ease(p[2] / 0.07);
                    left += free * ([1., 0.][side] - left);
                }
                all[rig::PELVIS] -= low;
                all[leg(0, 0)] += low * left;
                all[leg(1, 0)] += low * (1. - left);
            }
        }
        let order = heaviest(&all);
        let sum: f64 = order.iter().map(|i| all[*i]).sum();
        ([0, 1, 2].map(|i| order[i] as u8), [0, 1, 2].map(|i| (all[order[i]] / sum) as f32))
    }
}

/// 몫이 가장 큰 뼈 셋을 큰 것부터. 같으면 번호가 앞선 것이 먼저라, 순서를 지키는 정렬의 앞 셋과 같다.
fn heaviest(all: &[f64; BONES]) -> [usize; 3] {
    let more = |a: usize, b: usize| all[a].total_cmp(&all[b]).is_gt();
    let mut top = [0; 3];
    for i in 0..BONES {
        // 이미 든 것 가운데 `i`보다 작은 것만 뒤로 민다.
        let mut at = i.min(3);
        while at > 0 && more(i, top[at - 1]) {
            if at < 3 {
                top[at] = top[at - 1];
            }
            at -= 1;
        }
        if at < 3 {
            top[at] = i;
        }
    }
    top
}

/// The bones of a vertex from elsewhere.
pub fn share_of(grip: Grip, p: Point) -> Share {
    grip.share(p)
}

/// One piece, as far as it is built.
pub struct Figure {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
    /// What each vertex was made as.
    marks: Vec<(Zone, Grip)>,
    now: (Zone, Grip),
}
impl Default for Figure {
    fn default() -> Self {
        Self { vertices: vec![], indices: vec![], marks: vec![], now: (Zone::Fixed, Grip::Trunk) }
    }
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
    /// Takes the axes to three directions square to each other.
    pub fn frame(self, x: Point, y: Point, z: Point) -> Self {
        self.transform([x[0], x[1], x[2], y[0], y[1], y[2], z[0], z[1], z[2]], [0.; 3])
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
    /// Gives vertex `i` bones of its own.
    pub fn grip(&mut self, i: usize, grip: Grip) {
        self.figure.mark();
        self.figure.marks[self.start + i].1 = grip;
    }
    /// Turns the normal of vertex `i` so far towards the unit vector `to`.
    pub fn face(&mut self, i: usize, to: Point, share: f64) {
        let n = &mut self.figure.vertices[self.start + i].normal;
        let own = load(*n);
        *n = store(unit(std::array::from_fn(|k| own[k] * (1. - share) + to[k] * share)));
    }
    pub fn paint(&mut self, i: usize, rgb: Point) {
        self.figure.vertices[self.start + i].color = store(rgb);
    }
}

impl Figure {
    pub fn vertices(&self) -> usize {
        self.vertices.len()
    }
    /// What the parts from here on are. Only `Zone::Fixed` keeps a colour of
    /// its own; the others are shaded white.
    pub fn next(&mut self, zone: Zone, grip: Grip) -> &mut Self {
        self.mark();
        self.now = (zone, grip);
        self
    }
    fn mark(&mut self) {
        self.marks.resize(self.vertices.len(), self.now);
    }
    pub fn build(mut self) -> Geometry {
        self.mark();
        let shares: Vec<Share> = self.vertices.iter().zip(&self.marks).map(|(v, m)| m.1.share(load(v.position))).collect();
        let zones: Vec<u8> = self.marks.iter().map(|m| m.0 as u8).collect();
        dressed(self.vertices, self.indices, &shares, &zones)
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
        const RIM: usize = 36;
        let start = self.vertices();
        let (radius, tube) = (0.025, 0.0011);
        for j in 0..=4 {
            let v = 0. + j as f64 / 4. * (PI * 2.);
            for i in 0..=RIM {
                let u = i as f64 / RIM as f64 * (PI * 2.);
                let p = [(radius + tube * cos(v)) * cos(u), (radius + tube * cos(v)) * sin(u), tube * sin(v)];
                self.vertex(p, unit(sub(p, [radius * cos(u), radius * sin(u), 0.])));
            }
        }
        for j in 1..=4 {
            for i in 1..=RIM {
                let (a, b) = ((RIM + 1) * j + i - 1, (RIM + 1) * (j - 1) + i - 1);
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
    #[cfg_attr(not(test), allow(dead_code))]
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

/// A mesh with the attributes the shader of the riders reads.
fn dressed(vertices: Vec<Vertex>, indices: Vec<u32>, shares: &[Share], zones: &[u8]) -> Geometry {
    let bones = shares.iter().zip(zones).flat_map(|(s, z)| [s.0[0], s.0[1], s.0[2], *z].map(f32::from)).collect();
    let weights = shares.iter().flat_map(|s| s.1).collect();
    let extra = vec![Extra::f32("riderBones", 4, bones), Extra::f32("riderWeights", 3, weights)];
    let has = Has { normal: true, uv: false, color: true };
    Geometry { vertices, indices, has, extra, ..Geometry::default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(all: &[f64; BONES]) -> [usize; 3] {
        let mut order: Vec<usize> = (0..BONES).collect();
        order.sort_by(|a, b| all[*b].total_cmp(&all[*a]));
        [order[0], order[1], order[2]]
    }
    #[test]
    fn the_heaviest_bones_are_the_first_of_all_sorted() {
        // 같은 몫과 0, -0, 음수가 자주 섞이게 한다.
        const SHARES: [f64; 8] = [0., 0., -0., 1., 0.5, 0.25, -1e-17, 1e-17];
        let mut seed = 1u64;
        let mut next = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) as usize
        };
        for n in 0..40_000 {
            let all = std::array::from_fn(|_| if n % 2 == 0 { SHARES[next() % 8] } else { next() as f64 / 1e9 });
            assert_eq!(heaviest(&all), sorted(&all), "{all:?}");
        }
        for b in 0..BONES {
            let mut all = [0.; BONES];
            all[b] = 1.;
            assert_eq!(heaviest(&all), sorted(&all));
        }
        assert_eq!(heaviest(&[0.; BONES]), [0, 1, 2]);
    }
}
