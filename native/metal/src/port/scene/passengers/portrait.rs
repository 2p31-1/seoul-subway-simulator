//! Heads with photographed skin, eyes, lashes and hair for people close to
//! the eye. Each layer is a mesh on the resting figure of `rig` with a
//! picture of its own; `rider.rs` of the renderer shades them.
use super::cast::{CLOSE, SHADOW};
use super::faces;
use super::hats;
use super::light;
use super::figure::{Grip, share_of};
use super::wardrobe::LODS;
use super::rig::{self, V3, add, cross, dot, scale, sub, unit};
use crate::geom::{Extra, ExtraData, Geometry, lerp as mix};
use crate::material::{Mat, Material, Param, Program, Side, Surfaces, mat};
use crate::texture::Texture;
#[cfg(test)]
use rayon::prelude::*;
#[cfg(test)]
use seoul_math::{cos, sin};
use std::collections::HashMap;
#[cfg(test)]
use std::f64::consts::PI;
use std::sync::{Arc, LazyLock, Mutex};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Skin,
    Eyes,
    Lashes,
    Brows,
    Hair,
}
pub const LAYERS: [Layer; 5] = [Layer::Skin, Layer::Eyes, Layer::Lashes, Layer::Brows, Layer::Hair];
/// A layer as it is stored, before it knows of the others.
pub struct Sheet {
    pub layer: Layer,
    /// With `riderBones` and `riderWeights`.
    pub mesh: Geometry,
    /// One of `faces::picture`.
    pub picture: usize,
    /// The linear colour of the picture on the whole, which the colours of a
    /// person replace.
    pub mean: [f64; 3],
}
pub struct Head {
    pub woman: bool,
    pub senior: bool,
    pub sheets: Vec<Sheet>,
    /// Its hair is pressed down under this one of `hats`.
    pub hat: Option<usize>,
}
/// The middle of the skull. The scalp is pushed towards it, so that it stays
/// this deep under the hair and does not come through where both are drawn
/// with fewer triangles.
const SKULL: V3 = [0., 1.58, 0.];
const SINK: f64 = 0.018;
/// One draw of a layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Coat {
    pub material: Mat,
    pub shadow: Option<Mat>,
    /// It is seen at this many of the distances, from the nearest on.
    pub reach: usize,
}

/// Bare skin without a picture, for the hands.
pub(super) const BARE_SKIN: Mat = mat("riders-skin");
/// Gives a hand what the shader of the skin reads at each vertex.
pub(super) fn skin_of(mut g: Geometry, open: &[u8]) -> Geometry {
    assert_eq!(open.len(), g.vertices.len());
    let marks = open.iter().flat_map(|o| [f32::from(*o) / 255., 0., 0.10, 0.]).collect();
    g.extra.push(Extra::f32("riderMark", 4, marks));
    g
}
/// How open each vertex of a hand is.
#[cfg(test)]
pub(super) fn light_on(g: &Geometry) -> Vec<u8> {
    let around = Around::new([g]);
    let open = g.vertices.iter().map(|v| {
        let (p, n) = (point(v.position), unit(point(v.normal)));
        light::byte(around.open(add(p, scale(n, 3e-4)), n, 0.022))
    });
    open.collect()
}

/// A head as it is before its light is known.
pub(super) fn raw(i: usize) -> Head {
    let mut head = faces::head(hats::bare(i));
    head.tuck();
    if let Some(hat) = i.checked_sub(faces::BARE) {
        head.cover(hat);
    } else {
        head.comb(i);
    }
    head
}
static MODELLED: Mutex<Option<Arc<Vec<Head>>>> = Mutex::new(None);
/// Every head with its meshes, which take 42 MB. `cast` copies them into its own, and nobody
/// needs these after `release`. Asked for again, they are made again.
pub(super) fn modelled() -> Arc<Vec<Head>> {
    let make = |i| {
        let mut head = raw(i);
        head.mark(light::head(i));
        head
    };
    // On one thread: others of the pool may be waiting for this.
    MODELLED.lock().unwrap().get_or_insert_with(|| Arc::new((0..faces::HEADS).map(make).collect())).clone()
}
pub(super) fn release() {
    // What is known of them stays.
    heads();
    MODELLED.lock().unwrap().take();
}
/// A head without its meshes.
pub struct Kind {
    pub woman: bool,
    pub senior: bool,
    /// Its hair reaches the back.
    pub long: bool,
    sheets: Vec<Shade>,
}
/// Of a `Sheet`.
struct Shade {
    layer: Layer,
    picture: usize,
    mean: [f64; 3],
}
pub fn heads() -> &'static [Kind] {
    static HEADS: LazyLock<Vec<Kind>> = LazyLock::new(|| {
        let shade = |s: &Sheet| Shade { layer: s.layer, picture: s.picture, mean: s.mean };
        let kind = |h: &Head| Kind { woman: h.woman, senior: h.senior, long: h.long(), sheets: h.sheets.iter().map(shade).collect() };
        modelled().iter().map(kind).collect()
    });
    &HEADS
}

fn name(head: usize, layer: Layer, kind: &str) -> String {
    format!("riders-{head}-{layer:?}{kind}")
}
impl Layer {
    /// Hair is drawn twice: first its solid middle, which hides what is
    /// behind it, then the soft edges over that. Neither needs sorting.
    pub fn coats(self, head: usize) -> Vec<Coat> {
        let coat = |kind: &str, shadow| Coat { material: mat(&name(head, self, kind)), shadow, reach: LODS };
        match self {
            Self::Skin => vec![coat("", Some(SHADOW))],
            Self::Eyes | Self::Lashes | Self::Brows => vec![coat("", None)],
            Self::Hair => vec![coat("", Some(mat(&name(head, self, "-depth")))), Coat { reach: CLOSE, ..coat("-soft", None) }],
        }
    }
    /// Lashes are thinner than a dot of the screen before long.
    pub fn seen(self, lod: usize) -> bool {
        self != Self::Lashes || lod < CLOSE
    }
}

pub fn set_material(kit: &Surfaces) {
    let plain = vec![("mean", Param::Numbers(vec![1.; 3]))];
    kit.set("riders-skin", Material { vertex_colors: true, ..Material::standard() }.with_program(Program("rider-skin"), plain));
    kit.edit(BARE_SKIN, false, |m| m.side = Side::Front);
    // Several heads share a picture.
    let mut pictures: HashMap<usize, Arc<Texture>> = HashMap::new();
    for (i, head) in heads().iter().enumerate() {
        for s in &head.sheets {
            let picture = pictures.entry(s.picture).or_insert_with(|| Arc::new(Texture { anisotropy: 8., ..Texture::baked(faces::picture(s.picture)) })).clone();
            let mean = vec![("mean", Param::Numbers(s.mean.to_vec()))];
            let base = Material { vertex_colors: true, map: Some(picture.clone()), ..Material::standard() };
            let set = |kind: &str, side: Side, m: Material| {
                kit.set(&name(i, s.layer, kind), m);
                // Materials of the kit are two-sided unless told otherwise.
                kit.edit(mat(&name(i, s.layer, kind)), false, |m| {
                    m.side = side;
                    m.force_single_pass = side == Side::Double;
                });
            };
            match s.layer {
                Layer::Skin => {
                    // Pores and lips from the shades of the picture.
                    let m = Material { bump_map: Some(picture.clone()), bump_scale: 0.9, ..base };
                    set("", Side::Front, m.with_program(Program("rider-skin"), mean));
                }
                Layer::Eyes => set("", Side::Front, base.with_program(Program("rider-eye"), vec![])),
                Layer::Lashes | Layer::Brows | Layer::Hair => {
                    // Bare lashes are thinner than the painted ones of the pictures.
                    let opacity = match s.layer {
                        Layer::Lashes => 0.55,
                        Layer::Brows => 0.80,
                        _ => 1.,
                    };
                    let soft = Material { opacity, transparent: true, depth_write: false, alpha_test: 0.02, ..base.clone() };
                    let hair = |m: Material| m.with_program(Program("rider-hair"), mean.clone());
                    if s.layer != Layer::Hair {
                        set("", Side::Double, hair(soft));
                        continue;
                    }
                    set("", Side::Double, hair(Material { alpha_test: 0.6, ..base }));
                    set("-soft", Side::Double, hair(soft));
                    let depth = Material { map: Some(picture.clone()), alpha_test: 0.5, ..Material::depth() };
                    set("-depth", Side::Double, depth.with_program(Program("rider-depth"), vec![]));
                }
            }
        }
    }
}

/// Triangles near a place.
#[cfg(test)]
struct Around {
    cells: HashMap<[i32; 3], Vec<u32>>,
    triangles: Vec<[V3; 3]>,
}
const CELL: f64 = 0.02;
fn cell(p: V3) -> [i32; 3] {
    p.map(|v| (v / CELL).floor() as i32)
}
fn point(p: [f32; 3]) -> V3 {
    p.map(f64::from)
}
#[cfg(test)]
impl Around {
    fn new<'a>(meshes: impl IntoIterator<Item = &'a Geometry>) -> Self {
        let mut out = Self { cells: HashMap::new(), triangles: vec![] };
        for g in meshes {
            for t in g.indices.chunks_exact(3) {
                let t = [t[0], t[1], t[2]].map(|i| point(g.vertices[i as usize].position));
                let low = cell([0, 1, 2].map(|k| t[0][k].min(t[1][k]).min(t[2][k])));
                let high = cell([0, 1, 2].map(|k| t[0][k].max(t[1][k]).max(t[2][k])));
                for x in low[0]..=high[0] {
                    for y in low[1]..=high[1] {
                        for z in low[2]..=high[2] {
                            out.cells.entry([x, y, z]).or_default().push(out.triangles.len() as u32);
                        }
                    }
                }
                out.triangles.push(t);
            }
        }
        out
    }
    fn near(&self, p: V3, reach: f64) -> Vec<[V3; 3]> {
        let (low, high) = (cell(p.map(|v| v - reach)), cell(p.map(|v| v + reach)));
        let mut found: Vec<u32> = vec![];
        for x in low[0]..=high[0] {
            for y in low[1]..=high[1] {
                for z in low[2]..=high[2] {
                    found.extend(self.cells.get(&[x, y, z]).into_iter().flatten());
                }
            }
        }
        found.sort_unstable();
        found.dedup();
        found.into_iter().map(|i| self.triangles[i as usize]).collect()
    }
    /// The share of light from around `n` that gets to `p`, with what is
    /// further than `reach` left out.
    fn open(&self, p: V3, n: V3, reach: f64) -> f64 {
        const RAYS: usize = 48;
        // Each with a ball around it. Nothing behind the surface or out of reach
        // can be hit, and of the rest most rays miss even the ball. The slack
        // is far more than what rounding could do.
        const SLACK: f64 = 1e-7;
        let near: Vec<_> = self
            .near(p, reach)
            .into_iter()
            .filter_map(|t| {
                let from = t.map(|v| sub(v, p));
                let middle = scale(add(add(from[0], from[1]), from[2]), 1. / 3.);
                let ball = from.iter().map(|v| rig::length(sub(*v, middle))).fold(0., f64::max) + SLACK;
                let ahead = from.iter().any(|v| dot(*v, n) > -SLACK);
                (ahead && rig::length(middle) - ball < reach).then_some((t, middle, ball * ball))
            })
            .collect();
        let side = unit(cross(n, if n[1].abs() < 0.9 { [0., 1., 0.] } else { [1., 0., 0.] }));
        let up = cross(n, side);
        let free = (0..RAYS).map(|i| {
            // Even over the cosine, turned by the golden angle.
            let (r, a) = (((i as f64 + 0.5) / RAYS as f64).sqrt(), i as f64 * PI * (3. - 5f64.sqrt()));
            let ray = add(scale(n, (1. - r * r).sqrt()), add(scale(side, r * cos(a)), scale(up, r * sin(a))));
            let beside = |middle: V3| {
                let along = dot(middle, ray);
                dot(middle, middle) - along * along
            };
            let hit = near.iter().filter(|(_, middle, ball)| beside(*middle) <= *ball).filter_map(|(t, ..)| meet(p, ray, t)).fold(reach, f64::min);
            (hit / reach).powi(2)
        });
        free.sum::<f64>() / RAYS as f64
    }
}
/// How far below the hair of a man the clipped stubble ends. An estimate.
#[cfg(test)]
const CLIPPED: f64 = 0.042;
/// How far a place is from a triangle, by the nearest of a grid of points on it.
#[cfg(test)]
fn beside(p: V3, [a, b, c]: &[V3; 3]) -> f64 {
    const STEPS: usize = 6;
    let on = |i: usize, j: usize| {
        let (u, v) = (i as f64 / STEPS as f64, j as f64 / STEPS as f64);
        add(scale(*a, 1. - u - v), add(scale(*b, u), scale(*c, v)))
    };
    let all = (0..=STEPS).flat_map(|i| (0..=STEPS - i).map(move |j| (i, j)));
    all.map(|(i, j)| rig::length(sub(on(i, j), p))).fold(f64::MAX, f64::min)
}
/// How far along the ray it meets the triangle.
pub fn meet(p: V3, ray: V3, [a, b, c]: &[V3; 3]) -> Option<f64> {
    let (u, v) = (sub(*b, *a), sub(*c, *a));
    let h = cross(ray, v);
    let d = dot(u, h);
    if d.abs() < 1e-14 {
        return None;
    }
    let s = sub(p, *a);
    let x = dot(s, h) / d;
    let q = cross(s, u);
    let y = dot(ray, q) / d;
    let far = dot(v, q) / d;
    (x >= 0. && y >= 0. && x + y <= 1. && far > 4e-4).then_some(far)
}

impl Head {
    /// Its hair reaches the back.
    fn long(&self) -> bool {
        self.mesh(Layer::Hair).is_some_and(|g| g.vertices.iter().any(|v| v.position[1] < 1.3))
    }
    pub(super) fn mesh(&self, layer: Layer) -> Option<&Geometry> {
        self.sheets.iter().find(|s| s.layer == layer).map(|s| &s.mesh)
    }
    /// Makes the foot of the neck fill every collar: shoulders are drawn in to
    /// it and a thin throat is let out.
    pub(super) fn tuck(&mut self) {
        /// Half the depth of the neck in the collar.
        const DEEP: f64 = 0.054;
        const BACK: f64 = -0.012;
        let Some(skin) = self.sheets.iter_mut().find(|s| s.layer == Layer::Skin).map(|s| &mut s.mesh) else { return };
        for v in &mut skin.vertices {
            let [x, y, z] = point(v.position);
            // Half the breadth, less towards the jaw.
            let wide = mix(0.062, 0.051, rig::ease((y - 1.436) / 0.046));
            let (dx, dz) = (x / wide, (z - BACK) / DEEP);
            let out = (dx * dx + dz * dz).sqrt().max(1e-6);
            // The chin hangs lower than the nape begins.
            let front = rig::ease((z - 0.015) / 0.025);
            let free = rig::ease((y - mix(1.488, 1.452, front)) / mix(0.034, 0.016, front));
            let fill = rig::ease((mix(1.468, 1.476, front) - y) / 0.036);
            let to = if out > 1. { mix(1., out, free) } else { mix(out, 1., fill) };
            let k = to / out;
            // The skin ends on the shoulders. Folded down along the neck, that
            // edge stays inside the collar.
            let down = 2. * (out - to).max(0.) * DEEP;
            v.position = [x * k, y - down, (z - BACK) * k + BACK].map(|v| v as f32);
            // What was a shoulder now stands upright.
            let side = unit([x / wide.powi(2), 0., (z - BACK) / DEEP.powi(2)]);
            let turned = rig::ease((k - 1.).abs() / 0.30);
            let n = unit(point(v.normal));
            v.normal = unit(add(scale(n, 1. - turned), scale(side, turned))).map(|v| v as f32);
        }
        // It bends with the cloth around it.
        let shares: Vec<_> = skin.vertices.iter().map(|v| share_of(Grip::Trunk, point(v.position))).collect();
        for extra in &mut skin.extra {
            let ExtraData::F32(rows) = &mut extra.data else { continue };
            match extra.name {
                "riderBones" => rows.chunks_exact_mut(4).zip(&shares).for_each(|(row, (b, _))| (0..3).for_each(|i| row[i] = f32::from(b[i]))),
                "riderWeights" => rows.chunks_exact_mut(3).zip(&shares).for_each(|(row, (_, w))| row.copy_from_slice(w)),
                _ => {}
            }
        }
    }
    #[cfg(test)]
    /// Gives each vertex the least cover of those it shares a face with.
    fn shrink(g: &Geometry, rows: &mut [[f64; 5]], k: usize) {
        let key = |i: u32| g.vertices[i as usize].position.map(f32::to_bits);
        let mut least: HashMap<[u32; 3], f64> = HashMap::new();
        for t in g.indices.chunks_exact(3) {
            let low = t.iter().map(|i| rows[*i as usize][k]).fold(1., f64::min);
            for i in t {
                let v = least.entry(key(*i)).or_insert(1.);
                *v = v.min(low);
            }
        }
        for (i, row) in rows.iter_mut().enumerate() {
            row[k] = least.get(&key(i as u32)).map_or(0., |v| v.min(row[k]));
        }
    }
    /// Which way the hair runs at each vertex: along the height of the
    /// picture, evened out between all faces that meet there.
    fn strands(g: &Geometry) -> Vec<V3> {
        let key = |i: u32| cell(point(g.vertices[i as usize].position).map(|v| v * 50.));
        let mut sums: HashMap<[i32; 3], V3> = HashMap::new();
        for t in g.indices.chunks_exact(3) {
            let v = [t[0], t[1], t[2]].map(|i| &g.vertices[i as usize]);
            let (a, b) = (sub(point(v[1].position), point(v[0].position)), sub(point(v[2].position), point(v[0].position)));
            let u = |i: usize| f64::from(v[i].uv[0] - v[0].uv[0]);
            let w = |i: usize| f64::from(v[i].uv[1] - v[0].uv[1]);
            let d = u(1) * w(2) - u(2) * w(1);
            let up = sub(scale(b, u(1)), scale(a, u(2)));
            // Roots are above the tips.
            let sign = if up[1] > 0. { 1. } else { -1. };
            if d != 0. && rig::length(up) > 1e-12 {
                let area = rig::length(cross(a, b));
                let up = scale(unit(up), sign * area);
                t.iter().for_each(|i| {
                    let sum = sums.entry(key(*i)).or_default();
                    *sum = add(*sum, up);
                });
            }
        }
        (0..g.vertices.len() as u32).map(|i| sums.get(&key(i)).map_or([0., 1., 0.], |v| unit(*v))).collect()
    }
    /// Works out how open each vertex is and, on the skin, how wet, how thin,
    /// how covered by hair and how far it is to give way to it. Sheet after sheet, as `mark` reads it.
    #[cfg(test)]
    pub(super) fn light(&self) -> Vec<u8> {
        let get = |l: Layer| self.mesh(l);
        let skin = Around::new(get(Layer::Skin));
        let hair = Around::new(get(Layer::Hair));
        let eyes: Vec<V3> = get(Layer::Eyes).map_or(vec![], |g| g.vertices.iter().map(|v| point(v.position)).collect());
        let hat = self.hat.map(|i| Around::new([&hats::mesh(i)]));
        // Under a peak or a brim there is less light.
        let shade = |on: V3, n: V3| hat.as_ref().map_or(1., |h| 0.25 + 0.75 * h.open(on, n, 0.09));
        let mut out = vec![];
        for s in &self.sheets {
            // Out of the surface a little, so it does not meet itself.
            let place = |v: &crate::geom::Vertex| {
                let (p, n) = (point(v.position), unit(point(v.normal)));
                (p, n, add(p, scale(n, 3e-4)))
            };
            let vertices = &s.mesh.vertices;
            match s.layer {
                Layer::Skin => {
                    let mut rows: Vec<[f64; 5]> = vertices
                        .par_iter()
                        .map(|v| {
                            let (p, n, on) = place(v);
                            let open = skin.open(on, n, 0.035);
                            let hood = hair.open(on, n, 0.05);
                            let wet = eyes.iter().map(|e| rig::length(sub(*e, p))).fold(1., f64::min);
                            let wet = 1. - rig::ease((wet - 0.0006) / 0.0014);
                            let head = sub(p, rig::REST[rig::HEAD]);
                            let ear = rig::ease((head[0].abs() - 0.071) / 0.008) * rig::ease((0.06 - head[2]) / 0.02);
                            let covered = rig::ease((0.24 - hood) / 0.18);
                            // From the crown to the nape any hair above will
                            // do, on the brow only what hides it for good:
                            // a fringe has gaps.
                            let away = unit(sub(p, SKULL));
                            let crown = rig::ease((away[1] - 0.72) / 0.08);
                            // Hair that lies in the scalp by a little counts
                            // as above it, but for the line on the brow.
                            let dip = 0.005 * (1. - rig::ease((p[2] - 0.03) / 0.02) * (1. - crown));
                            let from = sub(p, scale(away, dip));
                            let above = hair.near(p, 0.03).iter().filter_map(|t| meet(from, away, t)).fold(1., f64::min) - dip;
                            let covered = if above < 0.9 { covered.max(crown) } else { covered };
                            let brow = rig::ease((p[2] - 0.05) / 0.02) * (1. - crown);
                            let under = ((SINK - above) / SINK).clamp(0., 1.) * mix(1., covered, brow);
                            [open * (0.50 + 0.50 * hood) * shade(on, n), wet, ear, covered, under]
                        })
                        .collect();
                    // The colour of the hair must not run out over the skin
                    // beside it, so only what is well inside keeps it.
                    for _ in 0..2 {
                        Self::shrink(&s.mesh, &mut rows, 3);
                    }
                    Self::shrink(&s.mesh, &mut rows, 4);
                    if !self.woman {
                        // Cut shorter and shorter down to the nape.
                        rows.par_iter_mut().zip(vertices).for_each(|(row, v)| {
                            let (p, ..) = place(v);
                            let behind = rig::ease((0.045 - (p[2] - rig::REST[rig::HEAD][2])) / 0.03) * (1. - row[2]);
                            if behind > 0. {
                                let far = hair.near(p, CLIPPED).iter().map(|t| beside(p, t)).fold(CLIPPED, f64::min);
                                row[3] = row[3].max(0.90 * behind * (1. - far / CLIPPED));
                            }
                        });
                    }
                    out.extend(rows.into_iter().flatten().map(light::byte));
                }
                Layer::Eyes => out.par_extend(vertices.par_iter().map(|v| {
                    let (_, n, on) = place(v);
                    light::byte(skin.open(on, n, 0.012) * shade(on, n))
                })),
                Layer::Lashes | Layer::Brows => {}
                // Both sides of a lock are seen, the open one counts.
                Layer::Hair => out.par_extend(vertices.par_iter().map(|v| {
                    let (p, ..) = place(v);
                    let away = unit(sub(p, [0., 1.56, 0.]));
                    let own = 0.22 + 0.78 * hair.open(add(p, scale(away, 1e-3)), away, 0.03);
                    light::byte(own * shade(add(p, scale(away, 1e-3)), away))
                })),
            }
        }
        out
    }
    /// Gives each vertex what the shaders read: the baked light, and of hair
    /// which way it runs.
    fn mark(&mut self, mut light: &[u8]) {
        for s in &mut self.sheets {
            let mut shares = |each: usize| {
                let (own, rest) = light.split_at(s.mesh.vertices.len() * each);
                light = rest;
                own.iter().map(|b| f32::from(*b) / 255.)
            };
            let along = |g: &Geometry| Self::strands(g).into_iter().map(|v| v.map(|v| v as f32));
            let marks: Vec<f32> = match s.layer {
                Layer::Skin => {
                    let rows: Vec<f32> = shares(5).collect();
                    for (v, row) in s.mesh.vertices.iter_mut().zip(rows.chunks_exact(5)) {
                        let p = point(v.position);
                        let away = unit(sub(p, SKULL));
                        v.position = sub(p, scale(away, SINK * f64::from(row[4]))).map(|v| v as f32);
                    }
                    rows.chunks_exact(5).flat_map(|row| [row[0], row[1], row[2], row[3]]).collect()
                }
                Layer::Eyes => shares(1).flat_map(|open| [open, 1., 0., 0.]).collect(),
                Layer::Lashes | Layer::Brows => along(&s.mesh).flat_map(|[x, y, z]| [1., x, y, z]).collect(),
                Layer::Hair => shares(1).zip(along(&s.mesh)).flat_map(|(open, [x, y, z])| [open, x, y, z]).collect(),
            };
            s.mesh.extra.push(Extra::f32("riderMark", 4, marks));
        }
        assert!(light.is_empty(), "the light is of another head");
    }
}
/// What the glasses of somebody have to fit.
pub struct Fit {
    /// The middle of the left eye.
    pub eye: V3,
    /// The ears of men reach lower.
    pub woman: bool,
    skin: Vec<[V3; 3]>,
    /// The lowest point of the skin.
    low: f64,
    /// The triangles of the skin that touch each `BAND` of height above that, in their order.
    bands: Vec<Vec<u32>>,
}
/// About as high as a triangle of the skin. An estimate.
const BAND: f64 = 0.004;
impl Fit {
    pub fn new(head: usize) -> Self {
        let heads = modelled();
        let get = |layer| heads[head].mesh(layer).expect("every head has skin and eyes");
        let eyes: Vec<V3> = get(Layer::Eyes).vertices.iter().map(|v| point(v.position)).filter(|p| p[0] > 0.).collect();
        let skin = get(Layer::Skin);
        let skin: Vec<[V3; 3]> = skin.indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]].map(|i| point(skin.vertices[i as usize].position))).collect();
        fn span<'a>(points: impl Iterator<Item = &'a V3>) -> (f64, f64) {
            points.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), p| (low.min(p[1]), high.max(p[1])))
        }
        let (low, high) = span(skin.iter().flatten());
        let mut out = Self {
            woman: heads[head].woman,
            eye: scale(eyes.iter().fold([0.; 3], |a, b| add(a, *b)), 1. / eyes.len() as f64),
            low,
            bands: vec![vec![]; ((high - low) / BAND) as usize + 1],
            skin: vec![],
        };
        for (i, t) in skin.iter().enumerate() {
            let (from, to) = span(t.iter());
            for band in out.band(from)..=out.band(to) {
                out.bands[band].push(i as u32);
            }
        }
        out.skin = skin;
        out
    }
    /// Never lower for a higher `y`, so what a triangle spans is in the bands from its lowest point to its highest.
    fn band(&self, y: f64) -> usize {
        (((y - self.low) / BAND) as usize).min(self.bands.len() - 1)
    }
    /// How far the skin reaches from `from` along `ray`.
    pub fn reach(&self, from: V3, ray: V3) -> Option<f64> {
        // Every ray here is level, so it meets only what is as high as it.
        if ray[1] == 0. {
            let level = self.bands[self.band(from[1])].iter().map(|i| &self.skin[*i as usize]);
            return Self::furthest(level, from, ray);
        }
        Self::furthest(self.skin.iter(), from, ray)
    }
    fn furthest<'a>(skin: impl Iterator<Item = &'a [V3; 3]>, from: V3, ray: V3) -> Option<f64> {
        // Most rays run along an axis, and most of the skin is beside them.
        let across = |k: &usize| ray[*k] == 0.;
        let beside = |t: &&[V3; 3]| (0..3).filter(across).all(|k| t.iter().any(|p| p[k] <= from[k]) && t.iter().any(|p| p[k] >= from[k]));
        skin.filter(beside).filter_map(|t| meet(from, ray, t)).reduce(f64::max)
    }
}

/// A layer of a head with every triangle of it.
#[cfg(test)]
pub fn whole(head: usize, layer: Layer) -> Option<&'static Geometry> {
    static ALL: LazyLock<Arc<Vec<Head>>> = LazyLock::new(modelled);
    ALL[head].mesh(layer)
}
/// The bands leave out nothing that a level ray meets.
#[test]
fn a_level_ray_finds_the_same_skin_in_its_band() {
    for head in 0..faces::HEADS {
        let fit = Fit::new(head);
        let mut met = 0;
        let mut check = |from: V3, ray: V3| {
            let (found, all) = (fit.reach(from, ray), Fit::furthest(fit.skin.iter(), from, ray));
            assert_eq!(found.map(f64::to_bits), all.map(f64::to_bits), "head {head}: {from:?} {ray:?}");
            met += usize::from(found.is_some());
        };
        // From below the chin to above the crown, some of it past the skin.
        for i in -40..=40 {
            let y = fit.eye[1] + f64::from(i) * 0.0047;
            for k in -4..=4 {
                let a = f64::from(k) * 0.28;
                check([0., y, 0.020], [sin(a), 0., cos(a)]);
                check([f64::from(k) * 0.011, y, 0.], [0., 0., 1.]);
                check([0., y, f64::from(k) * 0.02], [if k < 0 { -1. } else { 1. }, 0., 0.]);
            }
        }
        // Right at the points of the skin, where a band could end.
        for t in fit.skin.iter().step_by(97) {
            check([0., t[0][1], 0.020], [0., 0., 1.]);
        }
        assert!(met > 500, "head {head}: {met}");
    }
}
