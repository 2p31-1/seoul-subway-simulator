//! Ground in front of a station: paving, low steps, a glazed way in, shops,
//! beds and the board with the number of the exit.
//!
//! Shared by stations of any line. `Yard` puts everything in metres along the
//! front (`t`) and away from its wall (`o`), so that a caller never handles the
//! direction of the course or the side of the track. Colours and patterns come
//! from photographs of the stations of Line 4 in docs/seoul-line34-platforms.md.
//! Sizes are estimates.
use super::forecourt::street;
use super::platform_furniture::vending_pair;
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css, hex};
use crate::geom::{Geometry, IcosahedronGeometry, Matrix4, Vector3, v3};
use crate::js;
use crate::lines::Stop;
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::*;
use crate::scene::seoul_facades::{CROWNS, FOLIAGE, tree};
use crate::scene::sign_readings::readings;
use crate::scene::verge::{grass_clump, verge_land};
use std::sync::{Arc, LazyLock};

const STEP: Mat = mat("Station yard granite");
/// Surfaces of a lit hall. They keep their colour whatever the sun does.
const LIT: Mat = mat("Station yard hall");
const DEPTHS: Mat = mat("Station yard hall end");
const SHELVES: Mat = mat("Station yard shelves");
static GLOBE: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(IcosahedronGeometry(1., 2).bound()));

/// Height of one low step.
const RISE: f64 = 0.15;
const TREAD: f64 = 0.36;
/// The paving lies this much above the terrain.
const LIFT: f64 = 0.1;
/// Clear strip that leaves room for the pavement of a road.
const ROADSIDE: f64 = 1.9;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Paving {
    /// Red clay brick in stretcher bond: Jungang.
    Brick,
    /// Red brick with squares of grey block: Ansan.
    Squares,
    /// Red, pink and ochre blocks in loose patches: Gojan.
    Patches,
    /// Grey slabs: Sangnoksu.
    Slabs,
    /// Pale ochre and grey blocks: Jeongwang.
    Ochre,
    /// Small grey blocks: Singiloncheon.
    Blocks,
}
impl Paving {
    fn name(self) -> &'static str {
        match self {
            Paving::Brick => "Station yard brick",
            Paving::Squares => "Station yard squares",
            Paving::Patches => "Station yard patches",
            Paving::Slabs => "Station yard slabs",
            Paving::Ochre => "Station yard ochre",
            Paving::Blocks => "Station yard blocks",
        }
    }
    /// Length and width of one block, and the joint colour.
    fn block(self) -> (f64, f64, u32) {
        match self {
            Paving::Slabs => (0.5, 0.5, 0x77777a),
            Paving::Ochre => (0.25, 0.25, 0x8d8475),
            Paving::Blocks => (0.2, 0.1, 0x727270),
            _ => (0.2, 0.1, 0x73574c),
        }
    }
    fn tones(self) -> &'static [u32] {
        match self {
            Paving::Brick | Paving::Squares => &[0x876a60, 0x7d6057, 0x917366, 0x866b63, 0x785b53, 0x8f7469],
            Paving::Patches => &[0x8b665c, 0x946e62, 0x825d54, 0x907066],
            Paving::Slabs => &[0x9b9c9d, 0x94969a, 0xa3a3a2, 0x8e9093],
            Paving::Ochre => &[0xb9ab92, 0xb2a38b, 0xc1b49d, 0xaea393],
            Paving::Blocks => &[0x969693, 0x8c8d8b, 0xa09f9b, 0x92908d],
        }
    }
    fn draw(self, p: &Pen, size: f64) {
        let (long, wide, joint) = self.block();
        let m = size / SPAN;
        p.set_fill_style(hex(joint));
        p.fill_rect(0., 0., size, size);
        let rng = random(4480. + long * 100. + self.tones()[0] as f64 % 97.);
        let (rows, columns) = (js::round(SPAN / wide), js::round(SPAN / long));
        let grey = [0x8f8c87, 0x85837d, 0x99958f];
        let patch: Vec<f64> = (0..64).map(|_| rng.next()).collect();
        for j in js::range(0., rows) {
            // Every other course starts half a block further on.
            let shift = if long > wide && j % 2. == 1. { 0.5 } else { 0. };
            for i in js::range(-1., columns) {
                let (x, y) = ((i + shift) * long, j * wide);
                let (u, v) = ((x + long / 2. + SPAN) % SPAN, y + wide / 2.);
                let mut tones = self.tones();
                if self == Paving::Squares {
                    // A grey ring two metres wide round a small red field.
                    let far = js::max(js::abs(u - SPAN / 2.), js::abs(v - SPAN / 2.));
                    if far < 1. && far > 0.55 {
                        tones = &grey;
                    }
                } else if self == Paving::Patches {
                    let k = patch[(js::floor(u) + js::floor(v * 2.) * 4.) as usize % 64];
                    if k > 0.78 {
                        tones = &[0xa79380, 0xb09c88];
                    } else if k > 0.56 {
                        tones = &[0x9f847b, 0x987c73];
                    }
                } else if self == Paving::Ochre && js::floor(u / 2.) % 2. == 0. && u % 2. < 0.25 {
                    tones = &grey;
                }
                let tone = tones[js::floor(rng.next() * tones.len() as f64) as usize];
                p.set_fill_style(hex(tone));
                p.fill_rect(x * m + 0.8, y * m + 0.8, long * m - 1.6, wide * m - 1.6);
            }
        }
        // Dust and stains, so that the squares do not look freshly laid.
        for _ in 0..2600 {
            p.set_fill_style(css(if rng.next() > 0.5 { "#ffffff16" } else { "#00000020" }));
            let r = 1. + rng.next() * 5.;
            p.fill_rect(rng.next() * size, rng.next() * size, r, r * 0.7);
        }
    }
}
/// Metres of ground on one picture of the paving.
const SPAN: f64 = 4.;

fn paving(b: &Batch, kind: Paving) -> Mat {
    let key = mat(kind.name());
    if !b.kit.has(key) {
        let map = canvas_map(1024., 1024., |p, w, _| kind.draw(p, w));
        b.kit.set(kind.name(), Material { map: Some(Arc::new(map.repeating())), roughness: 0.88, ..Material::standard() });
    }
    key
}
fn granite(b: &Batch) -> Mat {
    if !b.kit.has(STEP) {
        let map = canvas_map(512., 512., |p, w, h| {
            p.set_fill_style(css("#cbc8c1"));
            p.fill_rect(0., 0., w, h);
            let rng = random(4481.);
            for _ in 0..9000 {
                p.set_fill_style(css(["#8f8d8855", "#f3f1ec66", "#6f6d6a44"][js::floor(rng.next() * 3.) as usize]));
                p.fill_rect(rng.next() * w, rng.next() * h, 2., 2.);
            }
            // Slabs one metre long.
            p.set_fill_style(css("#8a8781"));
            for i in [0., 0.5] {
                p.fill_rect(i * w, 0., 2.5, h);
            }
        });
        b.kit.set("Station yard granite", Material { map: Some(Arc::new(map.repeating())), roughness: 0.8, ..Material::standard() });
    }
    STEP
}
fn hall_materials(b: &Batch) {
    if b.kit.has(LIT) {
        return;
    }
    b.kit.set("Station yard hall", Material { vertex_colors: true, ..Material::basic() });
    let end = canvas_map(512., 256., draw_hall);
    b.kit.sign("Station yard hall end", &Arc::new(end), 0.85);
    let shelves = canvas_map(512., 256., draw_shelves);
    b.kit.sign("Station yard shelves", &Arc::new(shelves), 0.9);
}
/// Far end of the hall: ticket gates under a blue guide sign, a stair beyond.
fn draw_hall(p: &Pen, w: f64, h: f64) {
    p.set_fill_style(css("#8d8b83"));
    p.fill_rect(0., 0., w, h);
    p.set_fill_style(css("#a9a69c"));
    p.fill_rect(0., 0., w, h * 0.3);
    for i in 0..5 {
        p.set_fill_style(css("#f2f3ea"));
        p.fill_rect(18. + i as f64 * 102., 12., 70., 7.);
    }
    p.set_fill_style(css("#4d5150"));
    p.fill_rect(w * 0.18, h * 0.36, w * 0.64, h * 0.5);
    p.set_fill_style(css("#c9c7bb"));
    p.fill_rect(w * 0.36, h * 0.42, w * 0.2, h * 0.42);
    for i in 0..9 {
        p.set_fill_style(css(if i % 2 == 0 { "#8f8c84" } else { "#6f6d68" }));
        p.fill_rect(w * 0.36, h * (0.6 + i as f64 * 0.027), w * 0.2, h * 0.027);
    }
    p.set_fill_style(css("#235fae"));
    p.fill_rect(w * 0.27, h * 0.26, w * 0.46, h * 0.09);
    p.set_fill_style(css("#e9eef2"));
    for (x, l) in [(0.3, 0.1), (0.44, 0.06), (0.6, 0.1)] {
        p.fill_rect(w * x, h * 0.285, w * l, h * 0.035);
    }
    // Machines on one side, a notice on the other.
    p.set_fill_style(css("#d9d6c9"));
    p.fill_rect(w * 0.03, h * 0.45, w * 0.1, h * 0.41);
    p.set_fill_style(css("#3b6f9f"));
    p.fill_rect(w * 0.045, h * 0.5, w * 0.07, h * 0.12);
    p.set_fill_style(css("#e6e2d2"));
    p.fill_rect(w * 0.87, h * 0.42, w * 0.09, h * 0.24);
    p.set_fill_style(css("#7c7a73"));
    p.fill_rect(0., h * 0.86, w, h * 0.14);
    // Gates.
    for i in 0..7 {
        let x = w * (0.2 + i as f64 * 0.095);
        p.set_fill_style(css("#b9bdbd"));
        p.fill_rect(x, h * 0.68, 13., h * 0.2);
        p.set_fill_style(css(if i % 3 == 0 { "#d5523f" } else { "#59a35c" }));
        p.fill_rect(x + 3., h * 0.7, 7., 5.);
    }
}
/// Shelves of a small shop behind its window. Nothing on them can be read.
fn draw_shelves(p: &Pen, w: f64, h: f64) {
    p.set_fill_style(css("#d8cdb4"));
    p.fill_rect(0., 0., w, h);
    p.set_fill_style(css("#fbf5e2"));
    for i in 0..4 {
        p.fill_rect(20. + i as f64 * 126., 10., 88., 8.);
    }
    let rng = random(4482.);
    let tones = ["#a7543d", "#c79a4a", "#6f8a57", "#56718f", "#8b6f58", "#cdbfa4", "#b9714a", "#75695f"];
    for j in 0..4 {
        let y = h * (0.2 + j as f64 * 0.16);
        let mut x = 14.;
        while x < w - 20. {
            let l = 8. + rng.next() * 16.;
            let t = h * (0.06 + rng.next() * 0.06);
            p.set_fill_style(css(tones[js::floor(rng.next() * 8.) as usize]));
            p.fill_rect(x, y + h * 0.13 - t, l, t);
            x += l + 2.;
        }
        p.set_fill_style(css("#7d6c55"));
        p.fill_rect(8., y + h * 0.13, w - 16., 4.);
    }
    p.set_fill_style(css("#75624c"));
    p.fill_rect(0., h * 0.86, w, h * 0.14);
}

/// Place of a front. `x` is its wall, `s` points away from the track.
pub struct Yard<'a> {
    pub b: &'a Batch,
    pub d: f64,
    /// Direction in which `t` grows along the course.
    pub dir: f64,
    pub x: f64,
    pub s: f64,
}
impl Yard<'_> {
    fn at(&self, t: f64) -> f64 {
        self.d + t * self.dir
    }
    fn out(&self, o: f64) -> f64 {
        self.x + self.s * o
    }
    /// Top of the paving there, measured from the rail.
    pub fn ground(&self, t: f64, o: f64) -> f64 {
        street(self.b, self.at(t), self.out(o)) + LIFT
    }
    fn point(&self, t: f64, o: f64, y: f64) -> Vector3 {
        self.b.coord(self.at(t), self.out(o), y)
    }
    fn block(&self, key: Mat, t: f64, o: f64, y: f64, along: f64, tall: f64, deep: f64, color: u32) {
        self.b.box_(key, self.at(t), self.out(o), y, deep, tall, along, color);
    }
    fn facing(&self) -> f64 {
        self.s * HALF
    }
    /// How far the yard reaches at `t` before a carriageway or a side track.
    pub fn reach(&self, t: f64, from: f64, to: f64) -> f64 {
        let Some(land) = verge_land(&self.b.course) else { return from };
        let free = |o: f64| {
            let p = self.point(t, o, 0.);
            land.rail_pier_clear.as_ref().is_none_or(|clear| clear(p.x, p.z, ROADSIDE))
        };
        let mut good = from;
        // Under the building the test would meet the station's own tracks.
        for o in js::upto(js::max(from, 0.6), to, 1.2).into_iter().chain([to]) {
            if free(o) {
                good = o;
                continue;
            }
            let mut bad = o;
            for _ in 0..5 {
                let m = (good + bad) / 2.;
                if free(m) { good = m } else { bad = m }
            }
            break;
        }
        good
    }
    /// Paves the ground from `t0` to `t1` and from `from` out to a road, or to
    /// `to` where there is none. A granite kerb closes the outer edge.
    pub fn pave(&self, t0: f64, t1: f64, from: f64, to: f64, kind: Paving) {
        if verge_land(&self.b.course).is_none_or(|land| land.ground.is_none()) {
            return;
        }
        let key = paving(self.b, kind);
        let stone = granite(self.b);
        let n = js::max(1., js::round((t1 - t0) / 2.));
        let cut = |i: f64| t0 + (t1 - t0) * i / n;
        let ends: Vec<f64> = js::range_to(0., n).map(|i| self.reach(cut(i), from, to)).collect();
        for i in js::range(0., n) {
            let (a, z) = (cut(i), cut(i + 1.));
            let (mut p, mut q) = (ends[i as usize], ends[i as usize + 1]);
            // Across a corner the nearer end counts.
            if js::abs(p - q) > 2.5 {
                p = js::min(p, q);
                q = p;
            }
            if js::min(p, q) < from + 0.5 {
                continue;
            }
            let m = js::max(1., js::ceil((js::max(p, q) - from) / 2.));
            let spot = |t: f64, end: f64, j: f64| {
                let o = from + (end - from) * j / m;
                (self.point(t, o, self.ground(t, o)), [t / SPAN, o / SPAN])
            };
            for j in js::range(0., m) {
                self.b.quad_uv(key, [spot(a, p, j), spot(z, q, j), spot(z, q, j + 1.), spot(a, p, j + 1.)], WHITE);
            }
            self.kerb(stone, (a, p), (z, q));
        }
    }
    fn kerb(&self, stone: Mat, (a, p): (f64, f64), (z, q): (f64, f64)) {
        let edge = |t: f64, o: f64, h: f64| self.point(t, o, self.ground(t, o) + h);
        let b = self.b;
        for (from, to) in [((-0.22, -0.02), (-0.22, 0.05)), ((-0.22, 0.05), (0., 0.05)), ((0., 0.05), (0., -0.5))] {
            b.quad(stone, edge(a, p + from.0, from.1), edge(z, q + from.0, from.1), edge(z, q + to.0, to.1), edge(a, p + to.0, to.1), 0xd9d6cf, 2.);
        }
    }
    /// Yellow guide line of ribbed blocks over the paving, from `(t, o)` to `(t, o)`.
    pub fn guide(&self, from: (f64, f64), to: (f64, f64)) {
        let (dt, dq) = (to.0 - from.0, to.1 - from.1);
        let long = js::hypot(&[dt, dq]);
        let (u, v) = (dt / long, dq / long);
        let n = js::ceil(long / 1.5);
        let spot = |i: f64, k: f64| {
            let (t, o) = (from.0 + dt * i / n - v * k, from.1 + dq * i / n + u * k);
            self.point(t, o, self.ground(t, o) + 0.025)
        };
        for i in js::range(0., n) {
            self.b.quad(Mat::RIBS, spot(i, -0.15), spot(i, 0.15), spot(i + 1., 0.15), spot(i + 1., -0.15), 0xf0cc9c, 0.3);
        }
        self.studs(to.0, to.1, 0.6, 0.6);
    }
    /// Studded warning blocks, `along` by `deep` metres.
    pub fn studs(&self, t: f64, o: f64, along: f64, deep: f64) {
        let p = |u: f64, v: f64| {
            let (t, o) = (t + u * along / 2., o + v * deep / 2.);
            self.point(t, o, self.ground(t, o) + 0.03)
        };
        self.b.quad(Mat::BUMPS, p(-1., -1.), p(1., -1.), p(1., 1.), p(-1., 1.), 0xf0cc9c, 0.3);
    }
    /// A stone block with its texture in metres. `y0` and `y1` are its foot and top.
    fn stone(&self, t: [f64; 2], o: [f64; 2], y0: f64, y1: f64, color: u32) {
        let (key, b) = (granite(self.b), self.b);
        let p = |i: usize, j: usize, y: f64| self.point(t[i], o[j], y);
        b.quad(key, p(0, 0, y1), p(1, 0, y1), p(1, 1, y1), p(0, 1, y1), color, 2.);
        let side = tint(color, 0.8);
        b.quad(key, p(0, 1, y0), p(1, 1, y0), p(1, 1, y1), p(0, 1, y1), side, 2.);
        for i in [0, 1] {
            b.quad(key, p(i, 0, y0), p(i, 1, y0), p(i, 1, y1), p(i, 0, y1), side, 2.);
        }
    }
    /// Landing in front of a door with low steps on its three open sides.
    /// `top` is the level of the landing; the steps end on the paving.
    pub fn steps(&self, t: f64, width: f64, from: f64, to: f64, top: f64) {
        let low = js::min(self.ground(t - width / 2., to + 1.), self.ground(t + width / 2., to + 1.));
        let n = js::max(1., js::min(6., js::round((top - low) / RISE)));
        for i in js::range(0., n) {
            let more = i * TREAD;
            let half = width / 2. + more;
            self.stone([t - half, t + half], [from, to + more], low - 0.6, top - i * RISE, 0xe4e1da);
        }
    }
    /// Slope beside the steps along the wall, from `top` at `t` down over `run`
    /// metres (negative towards falling `t`), with a steel railing.
    pub fn ramp(&self, t: f64, run: f64, from: f64, width: f64, top: f64) {
        let (b, key) = (self.b, granite(self.b));
        let low = self.ground(t + run, from + width / 2.) - 0.02;
        let p = |q: f64, o: f64, h: f64| self.point(t + run * q, from + o, top + (low - top) * q + h);
        b.quad(key, p(0., 0., 0.), p(1., 0., 0.), p(1., width, 0.), p(0., width, 0.), 0xd2cfc8, 2.);
        b.quad(key, p(0., width, -1.2), p(1., width, -1.2), p(1., width, 0.), p(0., width, 0.), 0xb5b2ab, 2.);
        for h in [0.6, 0.9] {
            b.rod(Mat::STEEL, p(0., width - 0.06, h), p(1., width - 0.06, h), 0.025, 0xc3c7c7, 0.);
        }
        for q in js::range_to(0., 3.) {
            b.rod(Mat::STEEL, p(q / 3., width - 0.06, 0.), p(q / 3., width - 0.06, 0.9), 0.025, 0xc3c7c7, 0.);
        }
    }
    /// A lit hall behind the way in. The wall must be left open there.
    /// `floor` and `tall` are the level and height of the opening. With `doors`
    /// it is glazed between steel frames and one pair of leaves stands open.
    pub fn hall(&self, t: f64, width: f64, o: f64, floor: f64, tall: f64, deep: f64, doors: bool) {
        let b = self.b;
        hall_materials(b);
        let p = |k: f64, q: f64, h: f64| self.point(t + k * width / 2., o - q * deep, floor + h * tall);
        // Three lengths, darker further in.
        let shade = [1., 0.86, 0.72];
        for (i, k) in shade.into_iter().enumerate() {
            let (a, z) = (i as f64 / 3., (i + 1) as f64 / 3.);
            b.quad(LIT, p(-1., a, 0.), p(1., a, 0.), p(1., z, 0.), p(-1., z, 0.), tint(0x8f8b83, k), 1.);
            b.quad(LIT, p(-1., a, 1.), p(1., a, 1.), p(1., z, 1.), p(-1., z, 1.), tint(0xa9a9a2, k), 1.);
            for side in [-1., 1.] {
                b.quad(LIT, p(side, a, 0.), p(side, z, 0.), p(side, z, 1.), p(side, a, 1.), tint(0xa39d90, k), 1.);
            }
            // Two rows of lamps in the ceiling.
            let m = (a + z) / 2.;
            for u in [-0.45, 0.45] {
                let lamp = |v: f64, q: f64| self.point(t + (u * width / 2.) + v, o - m * deep + q, floor + tall - 0.02);
                b.quad(LIT, lamp(-0.6, -0.12), lamp(0.6, -0.12), lamp(0.6, 0.12), lamp(-0.6, 0.12), 0xfbfaf0, 1.);
            }
        }
        b.face(DEPTHS, self.at(t), self.out(o - deep), floor + tall / 2., width, tall, self.facing(), WHITE, 0.);
        // A lit advertisement on one side wall and a blue sign across the hall.
        self.block(LIT, t + width / 2. - 0.05, o - deep * 0.45, floor + 1.45, 0.08, 1.3, 1.9, 0xd8d2b4);
        self.block(LIT, t + width / 2. - 0.1, o - deep * 0.45, floor + 1.5, 0.02, 0.8, 1.5, 0x7ba0ad);
        self.block(LIT, t, o - deep * 0.3, floor + tall - 0.42, js::min(3.2, width * 0.5), 0.36, 0.1, 0x2563b0);
        let frame = 0xb4b8b8;
        for k in [-1., 1.] {
            self.block(Mat::STEEL, t + k * (width / 2. - 0.05), o - 0.04, floor + tall / 2., 0.1, tall, 0.14, frame);
        }
        self.block(Mat::STEEL, t, o - 0.04, floor + tall - 0.05, width, 0.1, 0.14, frame);
        if !doors {
            return;
        }
        let head = js::min(2.35, tall - 0.4);
        let gap = js::min(2.6, width * 0.5);
        self.block(Mat::STEEL, t, o - 0.04, floor + head, width, 0.08, 0.12, frame);
        self.block(Mat::GLASS, t, o - 0.04, floor + (head + tall) / 2., width - 0.1, tall - head - 0.1, 0.02, 0xb9cccd);
        let side = (width - gap) / 2.;
        for k in [-1., 1.] {
            let middle = t + k * (gap + side) / 2.;
            self.block(Mat::GLASS, middle, o - 0.04, floor + head / 2., side - 0.08, head - 0.1, 0.02, 0xb9cccd);
            self.block(Mat::PAINT, middle, o - 0.02, floor + 1.12, side - 0.1, 0.07, 0.012, 0x3f8a5f);
            self.block(Mat::STEEL, middle, o - 0.04, floor + 0.05, side, 0.1, 0.1, frame);
            let n = js::max(1., js::round(side / 1.2));
            for i in js::range_to(0., n) {
                self.block(Mat::STEEL, t + k * (gap / 2. + side * i / n), o - 0.04, floor + tall / 2., 0.06, tall, 0.1, frame);
            }
            // The leaf stands open into the yard.
            let hinge = t + k * (gap / 2. - 0.04);
            let leaf = gap / 2. - 0.1;
            self.block(Mat::GLASS, hinge, o + leaf / 2., floor + head / 2., 0.02, head - 0.16, leaf, 0xb9cccd);
            self.block(Mat::PAINT, hinge, o + leaf / 2., floor + 1.12, 0.03, 0.07, leaf, 0x3f8a5f);
            for h in [0.06, head - 0.08] {
                self.block(Mat::STEEL, hinge, o + leaf / 2., floor + h, 0.05, 0.1, leaf, frame);
            }
            self.block(Mat::STEEL, hinge, o + leaf, floor + head / 2., 0.05, head - 0.04, 0.05, frame);
            self.block(Mat::CHROME, hinge - k * 0.05, o + leaf - 0.14, floor + 1.05, 0.03, 0.5, 0.03, 0xdadcdc);
        }
    }
    /// Lit window of a small shop under a plain coloured board without a name.
    pub fn shop(&self, t: f64, width: f64, o: f64, floor: f64, tall: f64, color: u32) {
        let b = self.b;
        hall_materials(b);
        let board = 0.62;
        let window = tall - board - 0.35;
        b.face(SHELVES, self.at(t), self.out(o + 0.04), floor + 0.35 + window / 2., width - 0.1, window, self.facing(), WHITE, 0.);
        self.block(Mat::GLASS, t, o + 0.12, floor + 0.35 + window / 2., width - 0.1, window, 0.02, 0xb9cccd);
        self.block(Mat::PAINT, t, o + 0.08, floor + 0.1, width, 0.5, 0.16, 0x66625d);
        self.block(Mat::PAINT, t, o + 0.16, floor + tall - board / 2., width + 0.1, board, 0.32, color);
        self.block(Mat::LIGHT, t, o + 0.325, floor + tall - board / 2., width * 0.5, 0.09, 0.02, 0xf4efe0);
        let n = js::max(2., js::round(width / 1.1));
        for i in js::range_to(0., n) {
            self.block(Mat::STEEL, t + (i / n - 0.5) * (width - 0.06), o + 0.12, floor + 0.35 + window / 2., 0.06, window, 0.08, 0x9ba0a0);
        }
        self.block(Mat::STEEL, t, o + 0.12, floor + 0.35 + window * 0.72, width, 0.05, 0.08, 0x9ba0a0);
    }
    /// Snack and drink machines with their backs to the wall.
    pub fn vending(&self, t: f64, o: f64, floor: f64) {
        vending_pair(self.b, self.at(t), self.out(o + 0.45), self.s, floor, true, 1.);
    }
    /// Planted bed inside a low granite border. `seed` changes the shrubs.
    pub fn bed(&self, t0: f64, t1: f64, from: f64, to: f64, seed: f64) {
        let b = self.b;
        let to = js::min(js::min(self.reach(t0, from, to), self.reach(t1, from, to)), self.reach((t0 + t1) / 2., from, to));
        if to - from < 1.2 {
            return;
        }
        let top = |t: f64, o: f64| self.ground(t, o);
        let (n, m) = (js::ceil((t1 - t0) / 2.), js::ceil((to - from) / 2.));
        let soil = |i: f64, j: f64| {
            let (t, o) = (t0 + (t1 - t0) * i / n, from + (to - from) * j / m);
            self.point(t, o, top(t, o) + 0.2)
        };
        for i in js::range(0., n) {
            for j in js::range(0., m) {
                b.quad(Mat::CEMENT, soil(i, j), soil(i + 1., j), soil(i + 1., j + 1.), soil(i, j + 1.), 0x6f6148, 2.);
            }
        }
        for (a, z) in [((t0, from), (t1, from)), ((t1, from), (t1, to)), ((t1, to), (t0, to)), ((t0, to), (t0, from))] {
            let long = js::hypot(&[z.0 - a.0, z.1 - a.1]);
            let parts = js::ceil(long / 2.);
            for i in js::range(0., parts) {
                let mix = |k: f64| (a.0 + (z.0 - a.0) * k / parts, a.1 + (z.1 - a.1) * k / parts);
                let ((u, v), (w, x)) = (mix(i), mix(i + 1.));
                let (t, o) = ((u + w) / 2., (v + x) / 2.);
                let (along, deep) = (js::max(0.2, js::abs(w - u) - 0.01), js::max(0.2, js::abs(x - v) - 0.01));
                let y = top(t, o);
                self.stone([t - along / 2., t + along / 2.], [o - deep / 2., o + deep / 2.], y - 0.4, y + 0.32, 0xd9d6cf);
            }
        }
        if !b.kit.has(FOLIAGE) {
            return;
        }
        let rng = random(seed);
        let count = js::ceil((t1 - t0) * (to - from) * 0.42);
        for _ in js::range(0., count) {
            let t = t0 + 0.6 + rng.next() * (t1 - t0 - 1.2);
            let o = from + 0.6 + rng.next() * (to - from - 1.2);
            let y = top(t, o) + 0.18;
            if rng.next() < 0.4 {
                grass_clump(b, self.at(t), self.out(o), y, 0.4 + rng.next() * 0.35, &rng);
                continue;
            }
            // Round clipped shrubs, now and then one that has turned brown.
            let (wide, tall) = (0.8 + rng.next() * 0.8, 0.6 + rng.next() * 0.6);
            let p = self.point(t, o, y - 0.08);
            let mut matrix = Matrix4::new();
            matrix.make_rotation_y(rng.next() * PI);
            matrix.scale(v3(wide, tall, wide));
            matrix.set_position(p.x, p.y, p.z);
            let tone = if rng.next() < 0.16 {
                0x9a6a45
            } else if crate::material::WEB_LOOK {
                0x7d9a5a
            } else {
                // Bluish enough to count as evergreen (`season.rs`).
                0x748e7a
            };
            b.add(&CROWNS[2], FOLIAGE, &matrix, tint(tone, 0.55 + rng.next() * 0.35));
        }
        let trees = js::round((t1 - t0) / 7.);
        for i in js::range(0., trees) {
            let (t, o) = (t0 + (t1 - t0) * (i + 0.5) / trees, from + (to - from) * (0.35 + rng.next() * 0.3));
            let p = self.point(t, o, top(t, o) + 0.1);
            tree(b, p.x, p.y, p.z, 4.6 + rng.next() * 1.6, &rng, 2.6 + rng.next(), false);
        }
    }
    /// Lamp post with two globes on a cross arm.
    pub fn lamp(&self, t: f64, o: f64) {
        if self.reach(t, 0., o + 0.4) < o {
            return;
        }
        let (b, y) = (self.b, self.ground(t, o));
        let (d, x) = (self.at(t), self.out(o));
        let (dark, pale) = (0x3d4241, 0xf5f1e2);
        b.pole(Mat::PAINT, d, x, y + 0.25, 0.12, 0.6, dark);
        b.pole(Mat::PAINT, d, x, y + 1.9, 0.05, 3.8, dark);
        b.rod(Mat::PAINT, self.point(t - 0.42, o, y + 3.55), self.point(t + 0.42, o, y + 3.55), 0.03, dark, 0.);
        for k in [-0.42, 0.42] {
            let p = self.point(t + k, o, y + 3.82);
            let mut matrix = Matrix4::new();
            matrix.scale(v3(0.2, 0.2, 0.2));
            matrix.set_position(p.x, p.y, p.z);
            b.add(&GLOBE, Mat::LIGHT, &matrix, pale);
            b.pole(Mat::PAINT, self.at(t + k), x, y + 3.6, 0.07, 0.1, dark);
        }
    }
    /// Flat roof of translucent panes on a steel grid, `width` along the front and
    /// from `from` to `to` away from it. Round posts carry it at `height` above the
    /// ground of the doors. It ends before a road (#46516, #46517).
    pub fn glass_roof(&self, t: f64, width: f64, from: f64, to: f64, height: f64) {
        const STEEL: u32 = 0x6d7270;
        let half = width / 2.;
        let end = [-half, 0., half].into_iter().map(|q| self.reach(t + q, from, to)).fold(to, js::min);
        if end - from < 2.5 {
            return;
        }
        let y = self.ground(t, from) + height;
        let (mid, deep) = ((from + end) / 2., end - from);
        self.block(mat("dangsan-skylight"), t, mid, y + 0.1, width - 0.1, 0.03, deep - 0.1, 0xe4ecec);
        let (n, m) = (js::round(width / 1.5), js::round(deep / 1.5));
        for i in js::range_to(0., n) {
            let main = i == 0. || i == n;
            self.block(Mat::PAINT, t - half + width * i / n, mid, y, if main { 0.16 } else { 0.07 }, if main { 0.34 } else { 0.14 }, deep, STEEL);
        }
        for i in js::range_to(0., m) {
            let main = i == 0. || i == m;
            self.block(Mat::PAINT, t, from + deep * i / m, y, width, if main { 0.34 } else { 0.14 }, if main { 0.16 } else { 0.07 }, STEEL);
        }
        for k in [-1., 1.] {
            for o in [from + 0.6, end - 0.9] {
                let u = t + k * (half - 0.7);
                let g = self.ground(u, o);
                self.b.pole(Mat::PAINT, self.at(u), self.out(o), (g + y - 0.1) / 2., 0.16, y - 0.1 - g, 0xa9adab);
            }
        }
    }
    /// Stone bollards along the outer edge of the yard.
    pub fn bollards(&self, t0: f64, t1: f64, every: f64, to: f64) {
        for t in js::through(t0, t1, every) {
            let end = self.reach(t, 0., to);
            // Only where a road ends the yard.
            if end > to - 0.1 || end < 1.5 {
                continue;
            }
            let o = end - 0.55;
            self.b.pole(Mat::CEMENT, self.at(t), self.out(o), self.ground(t, o) + 0.28, 0.14, 0.76, 0xcfccc4);
        }
    }
}

/// Printed board over an exit: number of the station, its name with English and
/// Hanja close behind, then the boxed number of the exit. Eight times as wide as
/// it is high (#25678, #26206). An empty `exit` leaves the box out.
pub fn exit_board(b: &Batch, line: &str, stop: &Stop, exit: &str) -> Mat {
    let id = format!("Seoul station porch {line}{}{exit}", stop.code);
    let key = mat(&id);
    if !b.kit.has(key) {
        let map = canvas_map(1024., 128., |p, w, h| draw_board(p, w, h, line, stop, exit));
        b.kit.sign(&id, &Arc::new(map), 0.92);
    }
    b.own_sign(key);
    key
}
/// Seoul Metro's narrow dark band with the name of the station and the yellow
/// number of the exit on a box above it (#28447, #28448). `y` is the middle of the
/// band, `wide` its length.
#[allow(clippy::too_many_arguments)]
pub fn exit_strip(b: &Batch, line: &str, stop: &Stop, exit: &str, d: f64, x: f64, y: f64, yaw: f64, wide: f64) {
    let font = |px: f64| Font::new(&["Seoul", "Malgun Gothic", "sans-serif"], 700, px);
    let id = format!("Seoul exit band {line}{}", stop.code);
    let band = mat(&id);
    if !b.kit.has(band) {
        let map = canvas_map(1024., 64., |p, w, h| {
            p.set_fill_style(css("#45403d"));
            p.fill_rect(0., 0., w, h);
            p.set_text_baseline(Baseline::Middle);
            p.set_fill_style(css("#f1f0ea"));
            p.set_font(font(38.));
            p.set_text_align(Align::Right);
            p.fill_text(&stop.name, w / 2. - 8., h / 2. + 2., 300.);
            p.set_font(font(23.));
            p.set_text_align(Align::Left);
            p.fill_text(&stop.en, w / 2. + 8., h / 2. + 2., 300.);
        });
        b.kit.sign(&id, &Arc::new(map), 0.88);
    }
    let id = format!("Seoul exit box {exit}");
    let number = mat(&id);
    if !b.kit.has(number) {
        let map = canvas_map(256., 64., |p, w, h| {
            p.set_fill_style(css("#1d1c1b"));
            p.fill_rect(0., 0., w, h);
            p.set_text_baseline(Baseline::Middle);
            p.set_text_align(Align::Center);
            p.set_fill_style(css("#f3c631"));
            p.begin_path();
            p.arc(42., h / 2., 24., 0., 7.);
            p.fill();
            p.set_font(font(42.));
            p.fill_text("출입구", 158., h / 2. + 2., 170.);
            p.set_fill_style(css("#1d1c1b"));
            p.set_font(font(40.));
            p.fill_text(exit, 42., h / 2. + 2., 36.);
        });
        b.kit.sign(&id, &Arc::new(map), 0.95);
    }
    b.own_sign(band);
    b.own_sign(number);
    b.face(band, d, x, y, wide, wide / 16., yaw, WHITE, 0.);
    b.face(number, d, x, y + wide / 32. + 0.22, 1.5, 0.375, yaw, WHITE, 0.);
}
/// Black letters of the station name straight on a white beam, `wide` metres of it.
pub fn beam_name(b: &Batch, stop: &Stop, d: f64, x: f64, y: f64, yaw: f64, wide: f64) {
    let id = format!("Seoul beam name {}", stop.code);
    let key = mat(&id);
    if !b.kit.has(key) {
        let map = canvas_map(512., 128., |p, w, h| {
            p.set_fill_style(css("#f3f2ee"));
            p.fill_rect(0., 0., w, h);
            p.set_text_align(Align::Center);
            p.set_text_baseline(Baseline::Middle);
            p.set_fill_style(css("#26282a"));
            p.set_font(Font::new(&["Seoul", "Malgun Gothic", "sans-serif"], 700, 104.));
            p.fill_text(&format!("{}역", stop.name), w / 2., h / 2. + 4., w - 20.);
        });
        b.kit.sign(&id, &Arc::new(map), 0.88);
    }
    b.own_sign(key);
    b.face(key, d, x, y, wide, wide / 4., yaw, WHITE, 0.);
}
fn draw_board(p: &Pen, w: f64, h: f64, line: &str, stop: &Stop, exit: &str) {
    let font = |px: f64| Font::new(&["Seoul", "Malgun Gothic", "sans-serif"], 700, px);
    let white = || css("#f6f8f8");
    let m = h / 2.;
    p.set_fill_style(css("#2467b5"));
    p.fill_rect(0., 0., w, h);
    p.set_text_baseline(Baseline::Middle);
    p.set_fill_style(css(if line == "K3" { "#ef7c1c" } else { "#6cc0e6" }));
    p.begin_path();
    p.arc(76., m, 42., 0., 7.);
    p.fill();
    p.set_fill_style(white());
    p.set_text_align(Align::Center);
    p.set_font(font(36.));
    p.fill_text(&stop.code, 76., m + 2., 74.);
    // The letters stand apart, as on the boards of the railway company.
    let count = stop.name.chars().count() as f64;
    let pitch = if count < 4. { 100. } else { js::min(84., 380. / count) };
    p.set_font(font(js::min(90., pitch * 1.02)));
    for (i, letter) in stop.name.chars().enumerate() {
        p.fill_text(letter.encode_utf8(&mut [0; 4]), 142. + pitch * (i as f64 + 0.5), m + 3., None);
    }
    p.set_text_align(Align::Left);
    let next = 142. + pitch * count + 14.;
    let right = if exit.is_empty() { w - 170. } else { w - 270. };
    p.set_font(font(35.));
    p.fill_text(&stop.en, next, m - 20., js::max(60., right - next - 14.));
    // The readings give Hanja first, then kana.
    if let Some(hanja) = readings(&stop.name).and_then(|text| text.split_whitespace().next()).filter(|text| text.chars().all(|c| c >= '\u{4e00}')) {
        p.set_font(font(29.));
        p.fill_text(hanja, next, m + 24., js::max(60., right - next - 14.));
    }
    if !exit.is_empty() {
        p.set_stroke_style(white());
        p.set_line_width(4.);
        p.stroke_rect(right, m - 34., 68., 68.);
        p.set_text_align(Align::Center);
        p.set_font(font(56.));
        p.fill_text(exit, right + 34., m + 3., None);
        p.set_text_align(Align::Left);
    }
    let last = if exit.is_empty() { right } else { right + 82. };
    p.set_font(font(38.));
    p.fill_text("출입구", last, m - 16., 160.);
    p.set_font(font(21.));
    p.fill_text("Entrance / Exit", last, m + 24., 160.);
}
