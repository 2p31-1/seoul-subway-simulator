//! Shapes for small street and trackside objects. An object is one mesh per
//! finish with its colours in the vertices, so any number of the same object
//! costs a few draws. Bent surfaces have continuous normals and boxes have
//! rounded edges that catch the light. Metres, +Y up, +Z the front.
use super::*;
use crate::geom::{Has, Vertex, color};
use crate::material::{Material, Surfaces, mat};
use crate::scene::street_finish::LED;
use std::collections::HashMap;

pub type P = [f64; 3];

/// Concrete, cast iron, cloth, weathered plastic.
pub const MATTE: Mat = mat("props-matte");
/// Powder coat, enamel, new plastic.
pub const GLOSSY: Mat = mat("props-glossy");
/// Bare galvanised or stainless steel.
pub const METAL: Mat = mat("props-metal");
/// Lit faces of lamps, seen by day as pale lenses.
pub const LENS: Mat = mat("props-lens");
/// Leaves of clipped shrubs. `stained` draws them matte where the kit has no leaves.
pub const LEAFY: Mat = crate::scene::clipped_leaves::NEEDLES;
pub const FINISHES: [Mat; 4] = [MATTE, GLOSSY, METAL, LENS];
const PARTS: [Mat; 5] = [MATTE, GLOSSY, METAL, LENS, LEAFY];

pub fn finishes(kit: &Surfaces) {
    if kit.has(LENS) {
        return;
    }
    let base = |roughness, metalness| Material { vertex_colors: true, roughness, metalness, ..Material::standard() };
    kit.set("props-matte", base(0.86, 0.));
    kit.set("props-glossy", Material { polish: 0.10, ..base(0.36, 0.04) });
    kit.set("props-metal", Material { polish: 0.14, ..base(0.36, 0.72) });
    super::weathered::copies(kit);
    // Last, since it tells that all are there.
    kit.set("props-lens", base(0.18, 0.));
}

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: P, b: P) -> P {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn unit(a: P) -> P {
    let l = dot(a, a).sqrt();
    if l > 1e-12 { a.map(|v| v / l) } else { [0., 1., 0.] }
}

/// Average the normals of faces that meet at a point at less than `limit`
/// (cosine). Every triangle must have its own three vertices.
/// `apart` keeps surfaces of a different colour or finish separate.
pub fn soften(vertices: &mut [Vertex], limit: f64, apart: impl Fn(usize) -> u64) {
    let key = |v: &Vertex| v.position.map(|c| (c as f64 * 2e3).round() as i64);
    let faces: Vec<P> = vertices
        .chunks_exact(3)
        .map(|t| {
            let [a, b, c] = [0, 1, 2].map(|i| t[i].position.map(f64::from));
            // Weighted by area.
            cross(sub(b, a), sub(c, a))
        })
        .collect();
    let mut meet: HashMap<([i64; 3], u64), Vec<usize>> = HashMap::new();
    for (i, v) in vertices.iter().enumerate() {
        meet.entry((key(v), apart(i))).or_default().push(i / 3);
    }
    let normals: Vec<P> = vertices
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let own = unit(faces[i / 3]);
            let mut sum = [0.; 3];
            for &f in &meet[&(key(v), apart(i))] {
                if dot(unit(faces[f]), own) > limit {
                    (0..3).for_each(|k| sum[k] += faces[f][k]);
                }
            }
            if dot(sum, sum) > 0. { unit(sum) } else { own }
        })
        .collect();
    for (v, n) in vertices.iter_mut().zip(normals) {
        v.normal = n.map(|c| c as f32);
    }
}

/// A growing object. Coordinates pass through `turn` and `shift`, so a part
/// can be drawn upright and laid down afterwards.
#[derive(Default)]
pub struct Form {
    /// Triangles of each finish, without shared vertices.
    parts: [Vec<Vertex>; 5],
}

impl Form {
    fn part(&mut self, finish: Mat) -> &mut Vec<Vertex> {
        let i = PARTS.iter().position(|&m| m == finish).expect("a finish of this module");
        &mut self.parts[i]
    }
    pub fn triangle(&mut self, finish: Mat, tint: u32, t: [P; 3]) {
        let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
        if dot(n, n) < 1e-18 {
            return;
        }
        let c = color(tint);
        let list = self.part(finish);
        for p in t {
            list.push(Vertex::at(p, [0., 0.]).with_color([c.r, c.g, c.b]));
        }
    }
    /// Counter-clockwise from the outside.
    pub fn quad(&mut self, finish: Mat, tint: u32, [a, b, c, d]: [P; 4]) {
        self.triangle(finish, tint, [a, b, c]);
        self.triangle(finish, tint, [a, c, d]);
    }
    /// Rings of the same number of points, from one end to the other, seen
    /// counter-clockwise from the end. Closed with a fan at both ends.
    pub fn loft(&mut self, finish: Mat, tint: u32, rings: &[Vec<P>], caps: [bool; 2]) {
        for pair in rings.windows(2) {
            let n = pair[0].len();
            for i in 0..n {
                let j = (i + 1) % n;
                self.quad(finish, tint, [pair[0][i], pair[0][j], pair[1][j], pair[1][i]]);
            }
        }
        for (ring, last, open) in [(&rings[0], false, !caps[0]), (&rings[rings.len() - 1], true, !caps[1])] {
            if open {
                continue;
            }
            for i in 1..ring.len() - 1 {
                let t = if last { [ring[0], ring[i], ring[i + 1]] } else { [ring[0], ring[i + 1], ring[i]] };
                self.triangle(finish, tint, t);
            }
        }
    }
    /// A box with bevelled edges, `size` across and `at` its centre.
    pub fn block(&mut self, finish: Mat, tint: u32, at: P, size: P, edge: f64) {
        let r = edge.min(size[0].min(size[1]).min(size[2]) * 0.45);
        self.tapered(finish, tint, at, size, [size[0], size[2]], r);
    }
    /// As `block`, with another width and depth at the top.
    pub fn tapered(&mut self, finish: Mat, tint: u32, at: P, size: P, top: [f64; 2], edge: f64) {
        let ring = |w: f64, d: f64, y: f64, r: f64| -> Vec<P> {
            let (a, b) = (w / 2., d / 2.);
            let corner = [(a, b - r), (a, r - b), (a - r, -b), (r - a, -b), (-a, r - b), (-a, b - r), (r - a, b), (a - r, b)];
            if r <= 0. {
                return [(a, b), (a, -b), (-a, -b), (-a, b)].map(|(x, z)| [at[0] + x, at[1] + y, at[2] + z]).to_vec();
            }
            corner.map(|(x, z)| [at[0] + x, at[1] + y, at[2] + z]).to_vec()
        };
        let (h, r) = (size[1] / 2., edge.max(0.));
        if r <= 0. {
            self.loft(finish, tint, &[ring(size[0], size[2], -h, 0.), ring(top[0], top[1], h, 0.)], [true; 2]);
            return;
        }
        let k = 2. * r;
        let rings = [
            ring(size[0] - k, size[2] - k, -h, r * 0.4),
            ring(size[0], size[2], -h + r, r),
            ring(top[0], top[1], h - r, r),
            ring(top[0] - k, top[1] - k, h, r * 0.4),
        ];
        self.loft(finish, tint, &rings, [true; 2]);
    }
    /// A body of revolution about a vertical axis through `at`, from the
    /// foot up as (radius, height).
    pub fn turned(&mut self, finish: Mat, tint: u32, at: P, profile: &[(f64, f64)], sides: usize) {
        self.oval(finish, tint, at, profile, sides, 1.);
    }
    /// `turned` with the depth scaled by `flat`.
    pub fn oval(&mut self, finish: Mat, tint: u32, at: P, profile: &[(f64, f64)], sides: usize, flat: f64) {
        let rings: Vec<Vec<P>> = profile
            .iter()
            .map(|&(r, y)| {
                (0..sides)
                    .map(|i| {
                        let (s, c) = js::sin_cos(i as f64 / sides as f64 * js::PI * 2.);
                        [at[0] + s * r, at[1] + y, at[2] + c * r * flat]
                    })
                    .collect()
            })
            .collect();
        self.loft(finish, tint, &rings, [profile[0].0 > 1e-6, profile[profile.len() - 1].0 > 1e-6]);
    }
    /// A round bar along a path. Radii at both ends.
    pub fn tube(&mut self, finish: Mat, tint: u32, path: &[P], radius: [f64; 2], sides: usize) {
        self.bar(finish, tint, path, radius, sides, [true; 2]);
    }
    /// `tube` without its ends, for one that ends inside of other things. A path
    /// back to its start makes a ring without a seam.
    pub fn pipe(&mut self, finish: Mat, tint: u32, path: &[P], radius: [f64; 2], sides: usize) {
        self.bar(finish, tint, path, radius, sides, [false; 2]);
    }
    fn bar(&mut self, finish: Mat, tint: u32, path: &[P], radius: [f64; 2], sides: usize, caps: [bool; 2]) {
        let n = path.len();
        let round = !caps[0] && sub(path[n - 1], path[0]).iter().all(|v| v.abs() < 1e-6);
        // The ends of a ring lean like its other joints.
        let (before, after) = if round { (n - 2, 1) } else { (0, n - 1) };
        let mut side = [0.; 3];
        let rings: Vec<Vec<P>> = (0..n)
            .map(|i| {
                let next = if i + 1 < n { i + 1 } else { after };
                let along = unit(sub(path[next], path[if i > 0 { i - 1 } else { before }]));
                // Carry the frame along, so that the tube does not twist.
                let start = if i > 0 {
                    side
                } else if along[1].abs() > 0.9 {
                    [1., 0., 0.]
                } else {
                    [0., 1., 0.]
                };
                let d = dot(start, along);
                side = unit([start[0] - along[0] * d, start[1] - along[1] * d, start[2] - along[2] * d]);
                let up = cross(along, side);
                let r = radius[0] + (radius[1] - radius[0]) * i as f64 / (n - 1) as f64;
                (0..sides)
                    .map(|k| {
                        let (s, c) = js::sin_cos(k as f64 / sides as f64 * js::PI * 2.);
                        std::array::from_fn(|j| path[i][j] + (side[j] * c + up[j] * s) * r)
                    })
                    .collect()
            })
            .collect();
        self.loft(finish, tint, &rings, caps);
    }
    /// A disc or a rod between two points.
    pub fn rod(&mut self, finish: Mat, tint: u32, a: P, b: P, radius: f64, sides: usize) {
        self.tube(finish, tint, &[a, b], [radius; 2], sides);
    }
    /// A flat outline in the XY plane, counter-clockwise from +Z and convex,
    /// pulled `depth` back from its front face at `z`.
    pub fn slab(&mut self, finish: Mat, tint: u32, outline: &[[f64; 2]], z: f64, depth: f64) {
        let ring = |z| outline.iter().map(|&[x, y]| [x, y, z]).collect::<Vec<_>>();
        self.loft(finish, tint, &[ring(z - depth), ring(z)], [true; 2]);
    }
    /// Change the points added by `draw`.
    pub fn moved(&mut self, change: impl Fn(P) -> P, draw: impl FnOnce(&mut Self)) {
        let mut part = Self::default();
        draw(&mut part);
        for (list, new) in self.parts.iter_mut().zip(part.parts) {
            list.extend(new.into_iter().map(|mut v| {
                v.position = change(v.position.map(f64::from)).map(|c| c as f32);
                v
            }));
        }
    }
    pub fn at(&mut self, shift: P, yaw: f64, draw: impl FnOnce(&mut Self)) {
        let (s, c) = js::sin_cos(yaw);
        self.moved(|[x, y, z]| [shift[0] + c * x + s * z, shift[1] + y, shift[2] - s * x + c * z], draw);
    }
    pub fn done(self) -> Made {
        let has = Has { normal: true, uv: true, color: true };
        let mut out = vec![];
        for (finish, mut vertices) in PARTS.into_iter().zip(self.parts) {
            if vertices.is_empty() {
                continue;
            }
            let shades: Vec<u64> = vertices
                .iter()
                .map(|v| v.color.iter().fold(0, |h, c| h * 1021 + (*c as f64 * 1020.) as u64))
                .collect();
            // Less than 50° is a bend, more is an edge.
            soften(&mut vertices, 0.643, |i| shades[i]);
            out.push((finish, Arc::new(Geometry { vertices, has, ..Geometry::default() }.bound())));
        }
        Made(out)
    }
}

/// The finished meshes of one object.
pub struct Made(Vec<(Mat, Arc<Geometry>)>);

impl Made {
    pub fn put(&self, b: &Batch, p: Vector3, yaw: f64) {
        self.scaled(b, p, yaw, v3(1., 1., 1.), 0xffffff);
    }
    /// `put` with its lenses lit whenever the street lamps are. `glass` is
    /// their colour, as the material of the lamps has none from the mesh.
    pub fn lit(&self, b: &Batch, p: Vector3, yaw: f64, glass: u32) {
        finishes(&b.kit);
        for (finish, shape) in &self.0 {
            let (key, tint) = if *finish == LENS && b.kit.has(LED) { (LED, glass) } else { (*finish, 0xffffff) };
            b.solid(shape, key, p.x, p.y, p.z, 1., 1., 1., tint, yaw);
        }
    }
    /// Upright, all of it in one other material that takes the colours of the
    /// mesh.
    pub fn clad(&self, b: &Batch, p: Vector3, yaw: f64, key: Mat) {
        self.clad_as(b, p, yaw, key, 1., 0xffffff);
    }
    /// `clad` with the height `tall` times that of the mesh and a `tint` over its colours.
    pub fn clad_as(&self, b: &Batch, p: Vector3, yaw: f64, key: Mat, tall: f64, tint: u32) {
        finishes(&b.kit);
        for (_, shape) in &self.0 {
            b.solid(shape, key, p.x, p.y, p.z, 1., tall, 1., tint, yaw);
        }
    }
    /// Upright under a roof, where the weather does not reach.
    pub fn sheltered(&self, b: &Batch, p: Vector3, yaw: f64, tint: u32) {
        finishes(&b.kit);
        for (finish, shape) in &self.0 {
            b.solid(shape, super::weathered::dry(*finish), p.x, p.y, p.z, 1., 1., 1., tint, yaw);
        }
    }
    /// `sheltered` in any pose.
    pub fn sheltered_at(&self, b: &Batch, pose: &Matrix4, tint: u32) {
        finishes(&b.kit);
        for (finish, shape) in &self.0 {
            b.add(shape, super::weathered::dry(*finish), pose, tint);
        }
    }
    /// The same in any pose.
    pub fn set(&self, b: &Batch, pose: &Matrix4) {
        self.stained(b, pose, 0xffffff);
    }
    /// `set` with a `tint` over the colours in the mesh.
    pub fn stained(&self, b: &Batch, pose: &Matrix4, tint: u32) {
        finishes(&b.kit);
        for (finish, shape) in &self.0 {
            let bare = *finish == LEAFY && !b.kit.has(LEAFY);
            b.add(shape, if bare { MATTE } else { *finish }, pose, tint);
        }
    }
    /// `tint` multiplies the colours in the mesh.
    pub fn scaled(&self, b: &Batch, p: Vector3, yaw: f64, size: Vector3, tint: u32) {
        finishes(&b.kit);
        for (finish, shape) in &self.0 {
            b.solid(shape, *finish, p.x, p.y, p.z, size.x, size.y, size.z, tint, yaw);
        }
    }
    /// Whether a draw shows a part of this object.
    pub fn has(&self, shape: &Arc<Geometry>) -> bool {
        self.0.iter().any(|(_, g)| Arc::ptr_eq(g, shape))
    }
    /// Whether this is the first of its parts, to count objects by.
    pub fn first(&self, shape: &Arc<Geometry>) -> bool {
        self.0.first().is_some_and(|(_, g)| Arc::ptr_eq(g, shape))
    }
    pub fn triangles(&self) -> usize {
        self.0.iter().map(|(_, g)| g.triangles()).sum()
    }
    /// Lowest and highest corner.
    pub fn bounds(&self) -> [P; 2] {
        let mut out = [[f64::MAX; 3], [f64::MIN; 3]];
        for v in self.0.iter().flat_map(|(_, g)| &g.vertices) {
            for i in 0..3 {
                out[0][i] = out[0][i].min(v.position[i] as f64);
                out[1][i] = out[1][i].max(v.position[i] as f64);
            }
        }
        out
    }
}

/// Every triangle of a closed body faces outwards if its volume is positive.
#[cfg(test)]
pub(crate) fn volume(made: &Made) -> f64 {
    let at = |v: &Vertex| v.position.map(f64::from);
    made.0
        .iter()
        .flat_map(|(_, g)| g.vertices.chunks_exact(3))
        .map(|t| dot(at(&t[0]), cross(at(&t[1]), at(&t[2]))) / 6.)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solids_are_closed_and_face_outwards() {
        let made = |draw: &dyn Fn(&mut Form)| {
            let mut f = Form::default();
            draw(&mut f);
            f.done()
        };
        let boxed = made(&|f| f.block(MATTE, 0xffffff, [3., 1., 2.], [1., 2., 0.5], 0.));
        assert!((volume(&boxed) - 1.).abs() < 1e-5);
        let soft = made(&|f| f.block(MATTE, 0xffffff, [3., 1., 2.], [1., 2., 0.5], 0.02));
        assert!((0.97..1.).contains(&volume(&soft)));
        assert_eq!(soft.bounds()[1].map(|v| (v * 1e4).round()), [35000., 20000., 22500.]);
        let drum = made(&|f| f.turned(MATTE, 0xffffff, [0., 0., 0.], &[(1., 0.), (1., 1.)], 64));
        assert!((volume(&drum) - js::PI).abs() < 0.01);
        let rod = made(&|f| f.rod(MATTE, 0xffffff, [0., 1., 0.], [2., 1., 0.], 0.1, 32));
        assert!((volume(&rod) - 0.02 * js::PI).abs() < 0.001);
        let sheet = made(&|f| f.slab(MATTE, 0xffffff, &[[0., 0.], [1., 0.], [1., 1.], [0., 1.]], 0.5, 0.1));
        assert!((volume(&sheet) - 0.1).abs() < 1e-5);
    }
    #[test]
    fn a_pipe_lacks_its_ends_and_a_ring_its_seam() {
        let made = |path: &[P], open: bool| {
            let mut f = Form::default();
            if open { f.pipe(MATTE, 0xffffff, path, [0.1; 2], 16) } else { f.tube(MATTE, 0xffffff, path, [0.1; 2], 16) }
            f.done()
        };
        let bar = [[0., 1., 0.], [2., 1., 0.]];
        assert_eq!(made(&bar, false).triangles() - made(&bar, true).triangles(), 2 * (16 - 2));
        assert_eq!(made(&bar, false).bounds(), made(&bar, true).bounds());
        let ring: Vec<P> = (0..=32)
            .map(|i| {
                let (s, c) = js::sin_cos(f64::from(i) / 32. * 2. * js::PI);
                [10., c, 10. + s]
            })
            .collect();
        // A gap would spoil the volume this far from the origin.
        let ring = volume(&made(&ring, true));
        assert!((0.1905..0.192).contains(&ring), "{ring}");
    }
    #[test]
    fn a_bend_is_smooth_and_an_edge_stays_sharp() {
        let mut f = Form::default();
        f.turned(MATTE, 0xffffff, [0., 0., 0.], &[(1., 0.), (1., 1.)], 24);
        for v in &f.done().0[0].1.vertices {
            let [x, y, z] = v.normal.map(f64::from);
            // Either flat on the lid or straight out from the axis.
            let out = x * v.position[0] as f64 + z * v.position[2] as f64;
            assert!(y.abs() > 0.999 || out > 0.999, "{v:?}");
        }
    }
}
