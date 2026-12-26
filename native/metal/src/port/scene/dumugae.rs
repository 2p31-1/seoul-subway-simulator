//! 두무개다리: the stacked Seobinggo-ro between Hannam and Oksu, on the hill
//! side of the Gyeongui-Jungang tracks.
//!
//! From the summary of the 2017 inspection by the city
//! (https://opengov.seoul.go.kr/public/14410138): a concrete rigid frame of
//! 1,064 m, 9.9 m wide with two lanes to a level and 4.5 m of headroom below.
//! Spans 1-15 and 50-59 are closed boxes, 16-49 stand on arches in units of
//! 148, 4 × 120 and 148 m with a joint between the units. Parapets are 1 m
//! high. The river side carries a net over the parapet, the hill side a green
//! noise barrier on spans 1-39 and 49-59. Behind the arches a retaining wall
//! printed with field stone holds the slope, with a drain at its foot. The
//! road runs towards Oksu inside and towards Hannam on top.
//!
//! Estimates: the outline of the arches, the breadth of the piers, the height
//! of the net and of the panes. The inspection has them only in close-ups. The
//! end boxes are drawn 56 and some 20 m long, because the mapped roads lie
//! side by side beyond that.
use super::acoustic_wall::{Kind, Look, Reach, acoustic_wall};
use super::geometry::*;
use super::land::Land;
use super::road_network::{Cell, Road};
use super::street_finish::{LED, MARKING};
use crate::canvas::{canvas_map, hex};
use crate::course::Frame;
use crate::geom::*;
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::{Mat, Material, mat};
use crate::texture::{Filter, Format, Texture};
use std::borrow::Cow;
use std::sync::{Arc, LazyLock};

const STONE: Mat = mat("Dumugae field stone");
const NET: Mat = mat("Dumugae net");
const POOLS: Mat = mat("Street lighting");

/// Middle of both roadways from Hannam to Oksu, metres on the map. It lies
/// between the two roads as `gyeongwon_road` stacks them, some 11 m from the
/// tracks. East of its end the upper road leaves the lower one.
pub const AXIS: [[f64; 2]; 12] = [
    [2981.4, 3862.7],
    [2995.4, 3839.6],
    [3006.5, 3818.3],
    [3017.6, 3795.9],
    [3028.9, 3773.6],
    [3040.2, 3751.3],
    [3051.4, 3729.],
    [3073.6, 3684.1],
    [3118.1, 3594.5],
    [3162.7, 3505.],
    [3206.9, 3415.3],
    [3363.3, 3096.6],
];
const HALF: f64 = 4.95;
const WALL: f64 = 0.6;
/// Underside of the slab over the lower roadway, and its depth.
const SOFFIT: f64 = 5.15;
const PARAPET: f64 = 1.;
const NET_HEIGHT: f64 = 1.8;
/// Where the arches begin along `AXIS`, and the spans of each unit.
const ARCHES: f64 = 56.;
const UNITS_OF_SPANS: [(f64, usize); 6] = [(148., 7), (120., 5), (120., 5), (120., 5), (120., 5), (148., 7)];
/// Half the breadth of a pier, and of the pair of piers at a joint.
const PIER: f64 = 1.5;
const JOINT_PIER: f64 = 2.2;
/// The kerb along the foot of an opening and the height where its arch springs.
const KERB: f64 = 0.55;
const SPRING: f64 = 1.5;
/// From the middle of the road to the face of the retaining wall.
const REVETMENT: f64 = 7.4;
const PALE: u32 = 0xb6b9b6;
const LIGHT: u32 = 0xc2c6c3;
/// The photograph behind `Mat::CEMENT` averages a dark brown. The frame is a
/// pale grey in the inspection, inside and out.
const PLASTER: f64 = 1.7;

/// The louvres are a flat leaf green in the inspection, dustier in daylight.
static BARRIER: Look = Look {
    foot: 0.,
    bands: Cow::Borrowed(&[(0.52, 0x809c76, Kind::Louver), (1.04, 0x809c76, Kind::Louver), (2.04, 0xbfc8c6, Kind::Clear)]),
    post: 0x8d9391,
    bay: 2.,
    lean: None,
    accent: None,
    dusty: true,
};

static ALONG: LazyLock<Vec<f64>> = LazyLock::new(|| {
    let mut at = 0.;
    let mut out = vec![0.];
    for w in AXIS.windows(2) {
        at += js::hypot(&[w[1][0] - w[0][0], w[1][1] - w[0][1]]);
        out.push(at);
    }
    out
});
pub fn length() -> f64 {
    ALONG[AXIS.len() - 1]
}
/// `t` metres from the Hannam end. The river is on the right. Heights are
/// those of the map.
pub fn axis(t: f64) -> Frame {
    let i = ALONG.partition_point(|a| *a <= t).clamp(1, AXIS.len() - 1);
    let f = (t - ALONG[i - 1]) / (ALONG[i] - ALONG[i - 1]);
    let heading = |k: usize| {
        let (a, b) = (AXIS[k.saturating_sub(1)], AXIS[(k + 1).min(AXIS.len() - 1)]);
        let l = js::hypot(&[b[0] - a[0], b[1] - a[1]]);
        [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
    };
    let (p, q) = (heading(i - 1), heading(i));
    let g = js::min(1., js::max(0., f));
    let (dx, dz) = (mix(p[0], q[0], g), mix(p[1], q[1], g));
    let l = js::hypot(&[dx, dz]);
    let (dx, dz) = (dx / l, dz / l);
    Frame {
        x: mix(AXIS[i - 1][0], AXIS[i][0], f),
        z: mix(AXIS[i - 1][1], AXIS[i][1], f),
        dx,
        dz,
        yaw: js::atan2(-dx, -dz),
        ..Frame::default()
    }
}
/// The lower and the upper roadway. The two decks lie 6.05 m apart. The levels
/// are the ones the roads use, estimates like every height along here.
fn levels(t: f64) -> [f64; 2] {
    let x = axis(t).x;
    let lower = 17.95 - 2.1 * smoothstep(2700., 2980., x) - 2.5 * smoothstep(3270., 3360., x) - 1.12 * smoothstep(3400., 3480., x);
    [lower, lower + (1.4 + 4.65 * smoothstep(2905., 2992., x)) * (1. - smoothstep(3369., 3480., x))]
}
/// Whether a stretch of the upper road lies on this structure, which then
/// brings its own supports.
pub fn on_dumugae(road: &Road) -> bool {
    let (x, z) = ((road.x + road.u) / 2., (road.z + road.v) / 2.);
    (road.salt == 5232. || road.salt == 1077.) && x > AXIS[0][0] - 8. && x < AXIS[AXIS.len() - 1][0] + 2. && z > 3030.
}

/// One span: its ends, whether it is an arch, and whether a joint of the
/// structure lies at either end.
#[derive(Clone, Copy, Debug)]
struct Span {
    from: f64,
    to: f64,
    arch: bool,
    joint: [bool; 2],
    /// Number in the inspection.
    number: usize,
}
static SPANS: LazyLock<Vec<Span>> = LazyLock::new(|| {
    let mut out = vec![];
    // The last spans of the first box, 12 m each.
    let n = js::round(ARCHES / 12.) as usize;
    for i in 0..n {
        let at = |k: usize| ARCHES * k as f64 / n as f64;
        out.push(Span { from: at(i), to: at(i + 1), arch: false, joint: [false, i + 1 == n], number: 16 - n + i });
    }
    let (mut from, mut number) = (ARCHES, 16);
    for (long, spans) in UNITS_OF_SPANS {
        let step = long / spans as f64;
        for i in 0..spans {
            out.push(Span { from, to: from + step, arch: true, joint: [i == 0, i + 1 == spans], number });
            (from, number) = (from + step, number + 1);
        }
    }
    let n = js::round((length() - from) / 10.8) as usize;
    for i in 0..n {
        let at = |k: usize| mix(from, length(), k as f64 / n as f64);
        out.push(Span { from: at(i), to: at(i + 1), arch: false, joint: [i == 0, false], number: number + i });
    }
    out
});

/// Cast field stone in panels, with a raised frame around each panel.
fn stone(b: &Batch) -> Mat {
    if !b.kit.has(STONE) {
        let map = canvas_map(512., 512., |c, w, h| {
            c.set_fill_style(hex(0x75736b));
            c.fill_rect(0., 0., w, h);
            let rng = random(2743.);
            for row in 0..8 {
                let (y, tall) = (row as f64 * h / 8., h / 8.);
                let mut x = 0.;
                while x < w - 1. {
                    let mut long = 44. + js::floor(rng.next() * 4.) * 17.;
                    if w - x - long < 44. {
                        long = w - x;
                    }
                    let block = |x: f64, y: f64, w: f64, h: f64| {
                        let k = 186. + rng.next() * 46.;
                        let (r, g, l) = (k as u32, (k - 3.) as u32, (k - 13.) as u32);
                        c.set_fill_style(hex(r << 16 | g << 8 | l));
                        // Clipped corners read as rounded boulders.
                        c.fill_rect(x + 3., y + 6., w - 6., h - 12.);
                        c.fill_rect(x + 7., y + 3., w - 14., h - 6.);
                        for _ in 0..7 {
                            let (p, q) = (rng.next() * (w - 20.), rng.next() * (h - 16.));
                            c.set_fill_style(hex(if rng.next() < 0.5 { 0xa5a196 } else { 0xe3dfd2 }));
                            c.fill_rect(x + 7. + p, y + 6. + q, 3. + rng.next() * 5., 2.);
                        }
                    };
                    if long > 70. && rng.next() < 0.45 {
                        let cut = tall * (0.42 + rng.next() * 0.16);
                        block(x, y, long, cut);
                        block(x, y + cut, long, tall - cut);
                    } else {
                        block(x, y, long, tall);
                    }
                    x += long;
                }
            }
            c.set_fill_style(hex(0xc3c0b6));
            c.fill_rect(0., 0., 9., h);
            c.fill_rect(0., 0., w, 9.);
        });
        let map = Texture { anisotropy: 8., ..map.repeating() };
        b.kit.set("Dumugae field stone", Material { map: Some(Arc::new(map)), roughness: 0.95, ..Material::standard() });
    }
    STONE
}
fn net(b: &Batch) -> Mat {
    if !b.kit.has(NET) {
        const SIZE: i32 = 64;
        let wire = |i: i32, j: i32| (i + j) % 16 < 2 || (i - j + SIZE) % 16 < 2;
        let rgba = (0..SIZE * SIZE).flat_map(|n| [255, 255, 255, if wire(n / SIZE, n % SIZE) { 170 } else { 0 }]).collect();
        let map = Texture {
            mag: Filter::Linear,
            min: Filter::LinearMipLinear,
            mipmaps: true,
            ..Texture::pixels(rgba, SIZE as u32, SIZE as u32, Format::Rgba8).repeating()
        };
        b.kit.set("Dumugae net", Material { map: Some(Arc::new(map)), transparent: true, depth_write: false, roughness: 0.8, ..Material::standard() });
    }
    NET
}
/// Height of the arch over the road, `u` from -1 to 1 across the opening.
fn arch(u: f64) -> f64 {
    let k = js::max(0., 1. - js::pow(js::abs(u), 2.4));
    SPRING + (SOFFIT - 0.35 - SPRING) * js::pow(k, 1. / 2.4)
}
/// Rain below the parapet and damp above the ground.
fn stain(t: f64, up: f64) -> f64 {
    let run = js::max(0., js::sin(t * 1.7) * js::sin(t * 0.61 + 1.) + 0.4 * js::sin(t * 4.9));
    1. - 0.2 * run * js::exp(-js::max(0., 7.05 - up) * 0.6) - 0.22 * js::exp(-js::max(0., up) * 1.4)
}

struct Builder<'a> {
    b: &'a Batch,
    land: &'a dyn Land,
}
impl Builder<'_> {
    fn ground(&self, t: f64, x: f64) -> f64 {
        let p = self.b.coord(t, x, 0.);
        self.land.ground(p.x, p.z)
    }
    /// Sweep with heights over the lower roadway.
    fn lay(&self, key: Mat, [p, q]: [f64; 2], line: &[ProfilePoint], color: u32, tile: f64, step: f64) {
        let height = |t: f64, _: f64, y: f64| y + levels(t)[0];
        let lum = |_: f64, _: f64, _: f64| if key == Mat::CEMENT { PLASTER } else { 1. };
        self.b.sweep_with(key, p, q, line, color, tile, step, Sweep { height: Some(&height), lum: Some(&lum), ..Sweep::default() });
    }
    /// A face of the wall between two heights, cut off below by `edge`.
    fn face(&self, [p, q]: [f64; 2], x: f64, [low, high]: [f64; 2], color: u32, edge: Option<&dyn Fn(f64) -> f64>) {
        let rows = js::ceil((high - low) / 0.75);
        let line: Vec<_> = js::range_to(0., rows).map(|i| P(x, low + (high - low) * i / rows)).collect();
        let cut = |t: f64, y: f64| edge.map_or(y, |e| js::max(y, e(t)));
        let height = |t: f64, _: f64, y: f64| cut(t, y) + levels(t)[0];
        let lum = |t: f64, _: f64, y: f64| PLASTER * stain(t, y - levels(t)[0]);
        let o = Sweep { height: Some(&height), lum: Some(&lum), ..Sweep::default() };
        self.b.sweep_with(Mat::CEMENT, p, q, &line, color, 3.6, if edge.is_some() { 0.5 } else { 1.5 }, o);
    }
    /// A flat face across the road, `x` from `p` to `q`.
    fn across(&self, t: f64, [p, q]: [f64; 2], [low, high]: [f64; 2], color: u32) {
        let y = levels(t)[0];
        let at = |x: f64, h: f64| self.b.coord(t, x, y + h);
        self.b.quad(Mat::CEMENT, at(p, low), at(q, low), at(q, high), at(p, high), tint(color, PLASTER), 3.6);
    }
    fn span(&self, s: &Span) {
        let Span { from, to, .. } = *s;
        let mid = (from + to) / 2.;
        let deck = levels(mid)[1] - levels(mid)[0];
        for side in [-1., 1.] {
            let (out, inn) = (side * HALF, side * (HALF - WALL));
            let foot = js::min(-1.2, self.ground(mid, side * (HALF + 0.6)) - levels(mid)[0] - 0.8);
            if s.arch {
                let near = [from + if s.joint[0] { JOINT_PIER } else { PIER }, to - if s.joint[1] { JOINT_PIER } else { PIER }];
                let (centre, half) = ((near[0] + near[1]) / 2., (near[1] - near[0]) / 2.);
                let edge = |t: f64| arch((t - centre) / half);
                for (x, low) in [(out, foot), (inn, -0.1)] {
                    let color = if x == out { PALE } else { LIGHT };
                    self.face([from, near[0]], x, [low, deck], color, None);
                    self.face([near[1], to], x, [low, deck], color, None);
                    self.face(near, x, [SPRING, deck], color, Some(&edge));
                }
                // The underside of the arch and the jambs below it.
                let height = |t: f64, _: f64, _: f64| edge(t) + levels(t)[0];
                let bright = |_: f64, _: f64, _: f64| PLASTER;
                let o = Sweep { height: Some(&height), lum: Some(&bright), ..Sweep::default() };
                self.b.sweep_with(Mat::CEMENT, near[0], near[1], &[P(inn, 0.), P(out, 0.)], 0xa9a79e, 3.6, 0.5, o);
                for t in near {
                    self.across(t, [inn, out], [KERB, SPRING], 0xb2b0a6);
                }
                self.face(near, out, [foot, KERB], 0x74746e, None);
                self.lay(Mat::CEMENT, near, &[P(out, KERB), P(inn, KERB), P(inn, -0.1)], 0x504f4b, 3., 3.);
            } else {
                self.face([from, to], out, [foot, deck], PALE, None);
                self.face([from, to], inn, [-0.1, SOFFIT], LIGHT, None);
            }
        }
        // The slab, haunched along both walls, and the tray under it.
        let inn = HALF - WALL;
        let soffit = [P3(-inn, SOFFIT - 0.4, 0.86), P(-inn + 1.1, SOFFIT), P(inn - 1.1, SOFFIT), P3(inn, SOFFIT - 0.4, 0.86)];
        self.lay(Mat::CEMENT, [from, to], &soffit, 0xb4b5ad, 3.6, 3.);
        self.lay(Mat::CEMENT, [from, to], &[P(-HALF, deck - 0.09), P(HALF, deck - 0.09)], 0x5c5c5e, 3.6, 3.);
        // Beside the pavement, which is narrower than the box.
        self.lay(Mat::CEMENT, [from, to], &[P(-inn, -0.09), P(inn, -0.09)], 0x565552, 3.6, 3.);
        let tray = [P(-inn + 0.02, 4.5), P(-inn + 0.2, 4.5), P(-inn + 0.2, 4.62), P(-inn + 0.02, 4.62)];
        self.lay(Mat::STEEL, [from, to], &tray, 0x5d605e, 2., 3.);
        self.lamps(s);
        self.joints(s);
    }
    /// Sodium floodlights under the tray, on the hill side.
    fn lamps(&self, s: &Span) {
        let b = self.b;
        let inn = HALF - WALL;
        let n = js::max(1., js::round((s.to - s.from) / 8.));
        for i in js::range(0., n) {
            let t = mix(s.from, s.to, (i + 0.5) / n);
            let y = levels(t)[0];
            b.box_(Mat::STEEL, t, -inn + 0.2, y + 4.32, 0.3, 0.26, 0.5, 0x4d4f4e);
            if b.kit.has(LED) {
                b.box_r(LED, t, -inn + 0.33, y + 4.25, 0.03, 0.2, 0.42, 0xffa64e, 0., 0., 0.5);
                if b.kit.has(POOLS) {
                    let p = b.coord(t, -0.6, y + 0.07);
                    b.add(&MARKING, POOLS, Matrix4::new().make_scale(12., 1., 12.).set_position(p.x, p.y, p.z), 0xff9d48);
                }
            }
        }
    }
    /// Cover plates over the gaps between the units.
    fn joints(&self, s: &Span) {
        if !s.joint[1] {
            return;
        }
        let (b, t) = (self.b, s.to);
        let [low, high] = levels(t);
        for side in [-1., 1.] {
            let x = side * (HALF + 0.004);
            b.box_(Mat::BASE, t, x, (low + high) / 2. - 0.2, 0.02, high - low + 0.8, 0.05, 0x33332f);
            b.box_(Mat::STEEL, t, side * (HALF - WALL - 0.02), low + 2.6, 0.03, 4.6, 0.22, 0x6f6c60);
        }
        b.box_(Mat::STEEL, t, 0., low + SOFFIT - 0.02, (HALF - WALL) * 2. - 2.2, 0.03, 0.28, 0x86806b);
    }
    /// Parapets with a safety shape towards the road, and what stands on them.
    fn edges(&self, s: &Span) {
        let b = self.b;
        let deck = levels((s.from + s.to) / 2.);
        let deck = deck[1] - deck[0];
        let ends = [s.from, s.to];
        for side in [-1., 1.] {
            let x = |v: f64| side * (HALF - v);
            let rain = |t: f64, _: f64, y: f64| {
                let up = y - levels(t)[0] - deck;
                PLASTER - 0.45 * js::max(0., js::sin(t * 2.3) * js::sin(t * 0.7) + 0.3 * js::sin(t * 6.1)) * js::exp(-(PARAPET - up) * 1.6)
            };
            let height = |t: f64, _: f64, y: f64| y + levels(t)[1];
            let line = [P(x(0.), -0.02), P(x(0.), PARAPET), P(x(0.25), PARAPET), P(x(0.31), 0.36), P(x(0.45), 0.12), P(x(0.45), -0.09)];
            let o = Sweep { height: Some(&height), lum: Some(&rain), ..Sweep::default() };
            b.sweep_with(Mat::CEMENT, s.from, s.to, &line, 0x9b988d, 3.2, 1., o);
        }
        if (1..=39).contains(&s.number) || s.number >= 49 {
            let level = |t: f64| levels(t)[1] + PARAPET;
            let reach = Reach { first: s.from, last: s.to, step: [false; 2] };
            acoustic_wall(b, &BARRIER, reach, ends, -1., &|_| -(HALF - 0.13), &level);
        }
        if s.number <= 56 {
            let height = |t: f64, _: f64, y: f64| y + levels(t)[1] + PARAPET;
            let o = || Sweep { height: Some(&height), ..Sweep::default() };
            let x = HALF - 0.13;
            b.sweep_with(net(b), s.from, s.to, &[P(x, 0.06), P(x, NET_HEIGHT)], 0x6f7672, 0.4, 3., o());
            for y in [0.08, NET_HEIGHT] {
                let r = 0.028;
                let bar = [P(x - r, y - r), P(x + r, y - r), P(x + r, y + r), P(x - r, y + r), P(x - r, y - r)];
                b.sweep_with(Mat::STEEL, s.from, s.to, &bar, 0x4c504e, 1., 3., o());
            }
            let n = js::max(1., js::round((s.to - s.from) / 2.));
            for i in js::range(0., n) {
                let t = mix(s.from, s.to, i / n);
                let y = levels(t)[1] + PARAPET;
                b.box_(Mat::STEEL, t, x, y + NET_HEIGHT / 2., 0.07, NET_HEIGHT, 0.07, 0x4c504e);
                b.box_(Mat::STEEL, t, x, y + 0.01, 0.22, 0.02, 0.24, 0x4c504e);
            }
        }
    }
    /// The slope behind the arches: a drain and a wall of printed stone under
    /// a plain band. It stops a metre over the upper road.
    fn revetment(&self, s: &Span) {
        let top = |t: f64| {
            let [low, high] = levels(t);
            js::min(high + 0.6, js::max(low + 1.9, self.ground(t, -REVETMENT - 3.2) + 0.5))
        };
        let ends = [s.from, s.to].map(top);
        let edge = |t: f64| mix(ends[0], ends[1], (t - s.from) / (s.to - s.from));
        let band = 0.75;
        let low = js::min(-0.9, self.ground((s.from + s.to) / 2., -REVETMENT - 0.4) - levels((s.from + s.to) / 2.)[0] - 0.5);
        // Hung from the band, so that the stones keep their size on a low wall.
        let tall = js::max(ends[0], ends[1]) - band - levels(s.from)[0] - low;
        let hung = |t: f64, _: f64, y: f64| js::max(levels(t)[0] + low, edge(t) - band - (tall - y));
        let cap = |t: f64, _: f64, y: f64| edge(t) - band + y;
        let along = [s.from, s.to];
        let sheet = |key: Mat, line: &[ProfilePoint], color: u32, tile: f64, height: &dyn Fn(f64, f64, f64) -> f64| {
            self.b.sweep_with(key, along[0], along[1], line, color, tile, 3., Sweep { height: Some(height), ..Sweep::default() });
        };
        sheet(stone(self.b), &[P(-REVETMENT, 0.), P(-REVETMENT, tall)], 0xd8d4c6, 4.1, &hung);
        let x = -REVETMENT + 0.05;
        sheet(Mat::CEMENT, &[P(x - 0.05, 0.), P(x, 0.), P(x, band), P(x - 0.45, band)], 0xb5b1a6, 2.6, &cap);
        let drain = [P(-HALF, -0.3), P(-HALF - 0.9, -0.3), P(-HALF - 0.9, -0.75), P(-HALF - 1.4, -0.75), P(-HALF - 1.4, -0.3), P(-REVETMENT, -0.3)];
        self.lay(Mat::CEMENT, [s.from, s.to], &drain, 0x68675f, 2.4, 3.);
        self.b.box_(Mat::CEMENT, s.from, -REVETMENT + 0.04, (levels(s.from)[0] + low + ends[0]) / 2., 0.14, ends[0] - levels(s.from)[0] - low, 0.36, 0xb1ada2);
    }
    /// The end of a box, closed around the lower roadway.
    fn portal(&self, t: f64) {
        let [low, high] = levels(t);
        let deck = high - low;
        for side in [-1., 1.] {
            self.across(t, [side * (HALF - WALL), side * HALF], [-1.2, deck], LIGHT);
        }
        self.across(t, [-HALF, HALF], [SOFFIT, deck], LIGHT);
    }
}
/// The spans whose middle lies in a street tile. It belongs to the map, so
/// every line that passes sees the same one.
pub fn dumugae(b: &Batch, land: &dyn Land, (i, j): Cell) {
    let (x, z) = (i as f64 * 250., j as f64 * 250.);
    if x > 3400. || x + 250. < 2980. || z > 3870. || z + 250. < 3030. {
        return;
    }
    let here = |t: f64| {
        let p = axis(t);
        (x..x + 250.).contains(&p.x) && (z..z + 250.).contains(&p.z)
    };
    b.on_axis(axis, || {
        let builder = Builder { b, land };
        for s in SPANS.iter().filter(|s| here((s.from + s.to) / 2.)) {
            builder.span(s);
            builder.edges(s);
            if s.arch {
                builder.revetment(s);
            }
        }
        for t in [0., length()] {
            if here(t) {
                builder.portal(t);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dumugae_has_the_spans_of_the_inspection() {
        let arches: Vec<_> = SPANS.iter().filter(|s| s.arch).collect();
        assert_eq!((arches[0].number, arches[arches.len() - 1].number, arches.len()), (16, 49, 34));
        assert!((arches[33].to - arches[0].from - 776.).abs() < 1e-6);
        // Expansion joints as listed: S16, S23, S28, S33, S38, S43 and S50.
        let joints: Vec<_> = SPANS.iter().filter(|s| s.joint[0]).map(|s| s.number).collect();
        assert_eq!(joints, [16, 23, 28, 33, 38, 43, 50]);
        assert!(SPANS.windows(2).all(|w| (w[0].to - w[1].from).abs() < 1e-6 && w[0].to > w[0].from));
        assert!((SPANS[SPANS.len() - 1].to - length()).abs() < 1e-6);
    }
    #[test]
    fn a_bus_fits_under_dumugae() {
        for i in 0..=90 {
            let [low, high] = levels(length() * f64::from(i) / 90.);
            assert!(high - low > SOFFIT + 0.3, "{i}: {low} {high}");
        }
        assert!(arch(0.) >= 4.5 && arch(1.) == SPRING);
    }
}
