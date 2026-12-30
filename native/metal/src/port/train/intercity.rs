//! src/train/intercity.ts
#![allow(non_snake_case)]
use crate::train::util::*;
use crate::js;
use crate::geom::{Euler, Matrix4, v3};
use crate::material::{Material, Program, Surfaces, mat};
use crate::operators::{Operator, Slot, paint};
use crate::model::{CoachGeometry, Draw, Model, Shape};
use crate::train::index::posed;
use std::sync::Arc;
use crate::train::geometry::*;
use crate::train::conventional;

/// Background stock. Railhead datum, -Z forward. No coach-specific textures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IntercityKind {
    Ktx,
    Sancheon,
    Eum,
    Cheongryong,
    Mugunghwa,
    Itx,
    /// The former SRT sets, the same body as the Sancheon.
    Srt,
    Cheongchun,
    Maeum,
}
/// One body shared by every car that looks the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CarModel {
    Power { san: bool },
    Trailer { san: bool, end: bool, premium: bool },
    /// A Jacobs bogie belongs to the front of each trailer in its local
    /// orientation. The two reversed half-sets meet at one extra shared bogie.
    Centre { san: bool },
    Emu { dragon: bool, cab: bool, pickup: bool, turned: bool },
    Locomotive,
    Coach,
    Tail,
    ItxCab,
    ItxPower,
    ItxCoach,
}
impl CarModel {
    /// Only the body part is filled: glazing is opaque and there is no atlas.
    pub fn build(self) -> CoachGeometry {
        self.build_at(None)
    }
    pub(super) fn build_at(self, wire: Option<f64>) -> CoachGeometry {
        // Forward lamps are distinguished from other lit surfaces.
        let m = &CoachMesh::new(false, false, false);
        m.surface.set(Some(|f| {
            if f == MONITOR {
                INTERIOR_LIGHT
            } else if f == WINDOW {
                GLAZING
            } else {
                f
            }
        }));
        match self {
            Self::Power { san } => power_car(m, san),
            Self::Trailer { san, end, premium } => trailer(m, san, end, premium),
            Self::Centre { san } => {
                trailer(m, san, false, false);
                m.bogie(9.35)
            }
            Self::Emu { dragon, cab, pickup, turned } => super::emu_ktx::car(m, dragon, cab, pickup, turned, wire),
            Self::Locomotive => conventional::locomotive(m),
            Self::Coach => conventional::coach(m),
            Self::Tail => conventional::tail(m),
            Self::ItxCab => conventional::itx_cab(m),
            Self::ItxPower => conventional::itx_power(m),
            Self::ItxCoach => conventional::itx_coach(m),
        }
        m.take().body
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IntercityCar {
    pub length: f64,
    pub model: CarModel,
    /// Turned round, with red tail lamps.
    pub reverse: bool,
}

/// A whole set. Car `i` hangs on node `i + 1`; its length is in the list.
pub fn make_intercity(kit: &Surfaces, kind: IntercityKind) -> (Model, Vec<f64>) {
    for (name, program) in [("intercity", "intercity"), ("intercity rear", "intercity-rear")] {
        if !kit.has(mat(name)) {
            let paint = Material { vertex_colors: true, ..Material::standard() };
            kit.set(name, paint.with_program(Program(program), vec![]));
        }
    }
    // 먼 모형은 겉뿐이다. 창의 불빛은 밝기가 있어 그대로 남는다.
    if let Some(mut model) = super::express::make_far(kit, kind) {
        model.expose(|_, _| true);
        return (model, intercity_lengths(kind));
    }
    let cars = intercity_cars(kind);
    let mut shapes: Vec<(CarModel, Arc<CoachGeometry>)> = vec![];
    let mut model = Model::default();
    for _ in &cars {
        model.node(0, Matrix4::new());
    }
    for (i, car) in cars.iter().enumerate() {
        let shape = match shapes.iter().find(|s| s.0 == car.model) {
            Some(s) => s.1.clone(),
            None => {
                shapes.push((car.model, Arc::new(car.model.build())));
                shapes.last().unwrap().1.clone()
            }
        };
        let mut draw = Draw::new(Shape::Coach(shape), if car.reverse { mat("intercity rear") } else { mat("intercity") });
        draw.node = if car.reverse { model.node(i + 1, posed(v3(0., 0., 0.), Euler::new(0., js::PI, 0.))) } else { i + 1 };
        draw.receive_shadow = true;
        model.push(draw);
    }
    model.expose(|_, _| true);
    (model, cars.iter().map(|c| c.length).collect())
}

const CHASSIS: f64 = rgb(0x32383c);
const TYRE: f64 = rgb(0x484849);

pub trait Railcar {
/// `bottom` is .96 by default.
fn body(&self, z0: f64, z1: f64, width: f64, height: f64, color: f64, bottom: f64);
fn bogie(&self, z: f64);
/// The web's defaults are `dir = 1`, `base = 3.65`.
fn pantograph(&self, z: f64, dir: f64, base: f64);
}
impl Railcar for CoachMesh {
fn body(&self, z0: f64, z1: f64, width: f64, height: f64, color: f64, bottom: f64) {
let h = width / 2.;
let cross = [[-h + 0.16, bottom], [h - 0.16, bottom], [h, bottom + 0.24], [h, height - 0.46], [h - 0.09, height - 0.235], [h - 0.29, height - 0.078], [h - 0.65, height - 0.02], [0., height], [0.65 - h, height - 0.02], [0.29 - h, height - 0.078], [0.09 - h, height - 0.235], [-h, height - 0.46], [-h, bottom + 0.24]];
let ring = |z: f64| cross.iter().copied().map(|[x, y]| [x, y, z]).collect::<Vec<_>>();
self.loft(PAINT, color, &ring(z0), &ring(z1), true);
for z in [z0, z1] {
self.fill(PAINT, color, &flat_at(z), &cross);
}
}
fn bogie(&self, z: f64) {
self.box_(RUBBER, CHASSIS, [0., 0.646, z], [2.29, 0.4, 2.64]);
for d in SIDES {
let axle = z + d * 1.05;
for s in SIDES {
self.rod(ALLOY, TYRE, [s * 0.684, 0.43, axle], [s * 0.817, 0.43, axle], 0.43, 12., 0.43, true);
self.box_(TRIM, rgb(0x51565a), [s * 1.179, 0.487, axle], [0.19, 0.233, 0.354]);
}
}
for s in SIDES {
self.box_(ALLOY, rgb(0x43484b), [s * 1.154, 0.604, z], [0.107, 0.207, 2.39]);
self.box_(RUBBER, rgb(0x282c31), [s * 1.068, 0.843, z], [0.375, 0.296, 0.691]);
}
}
fn pantograph(&self, z: f64, dir: f64, base: f64) {
let point = |x: f64, y: f64, d: f64| [x, y, z + dir * d];
// Match the contact wire in scene/catenary.ts on the game's shared
// corridors. This is the model railhead datum, not a surveyed wire height.
let wire = 4.6;
let low = base + 0.2;
let hinge = wire - 0.064;
let knee = (low + hinge) * 0.5;
self.box_(TRIM, rgb(0x50555a), point(0., base + 0.054, 0.), [1.41, 0.108, 1.72]);
for s in SIDES {
self.rod(RUBBER, rgb(0x5b4234), point(s * 0.394, base + 0.079, -0.45), point(s * 0.394, low, -0.45), 0.09, 6., 0.09, true);
self.rod(TRIM, CHASSIS, point(s * 0.394, low, -0.45), point(s * 0.14, knee, 0.85), 0.044, 5., 0.044, true);
self.rod(TRIM, CHASSIS, point(s * 0.14, knee, 0.85), point(s * 0.34, hinge, -0.23), 0.031, 5., 0.031, true);
self.box_(TRIM, CHASSIS, point(s * 0.34, hinge + 0.01, -0.23), [0.04, 0.045, 0.372]);
self.box_(RAIL, TYRE, point(0., wire - 0.019, s * 0.165 - 0.23), [1.588, 0.038, 0.053]);
}
}

}

const GLAZING: Finish = Finish::new([0.18, 0.24, 0.025, 0.]);
const INTERIOR_LIGHT: Finish = Finish::new([0.4, 0.03, 1.5, 0.]);
/// 먼 객실의 창. 낮에는 `INTERIOR_LIGHT`와 똑같이 보이고, 밤과 굴에서는 셰이더(shaders/look.rs의 `ROOM`)가
/// 0.02 단위의 `level`로 밝힌다. 가까운 두 단계의 창과 평균이 비슷하게 골라, 단계가 바뀔 때 등이 켜지는 것처럼
/// 보이지 않게 한다. 0.02에서 0.16까지다.
pub(super) const fn saloon(level: f64) -> Finish {
Finish::new([0.4, 0.03, (51. + level / 0.02) / 32., 0.])
}

// KORAIL consist totals, 388 m and 201 m. The 18.7 m articulated pitch and
// 22.7 m power car leave 21.7 m for each end trailer (model allocation).
// https://info.korail.com/info/contents.do?key=847
// https://www.codil.or.kr/filebank/original/MA/OTKCMA160154/OTKCMA160154.pdf#page=95
fn express(san: bool) -> Vec<IntercityCar> {
    let middle = if san { 6. } else { 16. };
    let car = |length, model, reverse| IntercityCar { length, model, reverse };
    let (power, end) = (CarModel::Power { san }, CarModel::Trailer { san, end: true, premium: false });
    let trailers = js::range(0., middle).map(|i| {
        let model = if i == middle / 2. - 1. {
            CarModel::Centre { san }
        } else {
            CarModel::Trailer { san, end: false, premium: if san { i == 1. } else { i < 3. } }
        };
        car(18.7, model, i >= middle / 2.)
    });
    [car(22.7, power, false), car(21.7, end, false)]
        .into_iter()
        .chain(trailers)
        .chain([car(21.7, end, true), car(22.7, power, true)])
        .collect()
}
/// The cars of a set in order, from the leading end.
pub fn intercity_cars(kind: IntercityKind) -> Vec<IntercityCar> {
    match kind {
        IntercityKind::Ktx => express(false),
        IntercityKind::Sancheon => express(true),
        IntercityKind::Eum => super::emu_ktx::formation(false),
        IntercityKind::Cheongryong => super::emu_ktx::formation(true),
        IntercityKind::Mugunghwa => conventional::mugunghwa(),
        IntercityKind::Itx => conventional::itx(),
        IntercityKind::Srt => express(true),
        // These have a distant model of their own in train/express.
        IntercityKind::Cheongchun | IntercityKind::Maeum => vec![],
    }
}
pub fn intercity_lengths(kind: IntercityKind) -> Vec<f64> {
    match super::express::rig(kind) {
        Some(rig) => rig.spec.cars.iter().map(|car| car.length()).collect(),
        None => intercity_cars(kind).iter().map(|car| car.length).collect(),
    }
}

const WHITE: f64 = rgb(0xe0e3e4);
const AZURE: f64 = rgb(0x224aa5);
const INDIGO: f64 = rgb(0x3c468d);
const BAND: f64 = rgb(0x1c3b71);
const GREY: f64 = rgb(0x7e868c);
const GLASS: f64 = rgb(0x1f3543);

// Power car sections from tip to power room, measured from the railhead.
// Contours, livery breaks and window positions are visual approximations.
// https://info.korail.com/info/contents.do?key=1503
// https://info.korail.com/info/contents.do?key=1504
// https://commons.wikimedia.org/wiki/File:KTX_Engine.JPG
// https://commons.wikimedia.org/wiki/File:KTX-I_2019-12-01.jpg
// Rear views show one marker per housing. The outer KTX-I bulb and
// upper Sancheon bulb use led, the other forward bulbs use light.
// https://commons.wikimedia.org/wiki/File:Korail_ktx_sancheon_17.jpg
// https://info.korail.com/crosseditor_u/binary/images/000001/KTX_SANCHEON.jpg
// type Section=[distance:number,half:number,bottom:number,top:number,belt:number]

const ORIGINAL: [[f64; 5]; 15] = [[0., 0.22, 1.06, 1.237, 1.12], [0.165, 0.638, 0.862, 1.404, 1.1], [0.475, 0.875, 0.663, 1.605, 1.085], [0.9, 1.029, 0.518, 1.862, 1.078], [1.38, 1.137, 0.385, 2.128, 1.077], [1.91, 1.234, 0.336, 2.354, 1.079], [2.62, 1.326, 0.32, 2.603, 1.084], [3.48, 1.38, 0.341, 2.825, 1.103], [4.08, 1.405, 0.68, 2.932, 1.135], [4.32, 1.405, 0.951, 2.973, 1.15], [5.2, 1.405, 0.96, 3.55, 1.15], [5.72, 1.405, 0.96, 3.852, 1.15], [6.21, 1.405, 0.96, 4.005, 1.15], [6.79, 1.405, 0.96, 4.06, 1.15], [7.82, 1.405, 0.96, 4.06, 1.15]];

const SANCHEON: [[f64; 5]; 14] = [[0., 0.18, 1.03, 1.573, 1.183], [0.117, 0.625, 0.808, 1.799, 1.148], [0.43, 0.939, 0.513, 2.051, 1.139], [0.88, 1.136, 0.355, 2.348, 1.118], [1.29, 1.251, 0.29, 2.584, 1.106], [1.823, 1.362, 0.272, 2.837, 1.097], [2.32, 1.417, 0.311, 2.97, 1.114], [2.72, 1.453, 0.405, 3.036, 1.129], [3.61, 1.479, 0.958, 3.559, 1.158], [4.45, 1.485, 0.96, 3.919, 1.173], [5.04, 1.485, 0.96, 3.99, 1.179], [5.69, 1.485, 0.96, 4.01, 1.18], [6.99, 1.485, 0.96, 4.01, 1.18], [7.82, 1.485, 0.96, 4.01, 1.18]];

pub(super) fn minus(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub(super) fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
/// three's `Vector3.normalize`.
pub(super) fn normalize(v: V) -> V {
    let k = 1. / js::or(js::sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]), 1.);
    v.map(|c| c * k)
}

const TIP: f64 = -11.35;

fn nose(m: &CoachMesh, san: bool) {
let rows: &[[f64; 5]] = if san { &SANCHEON } else { &ORIGINAL };
let hood = if san { INDIGO } else { AZURE };
let paint_start = if san { 1.823 } else { 1.38 };
let glass_start = if san { 2.72 } else { 4.32 };
let glass_end = if san { 4.45 } else { 5.72 };
for s in SIDES {
let rings = rows.iter().copied().map(|[d, w, b, t, l]| {
let span = t - l;
let roof = if d >= glass_start { t - (if san { 2.811 } else { 2.793 }) } else { js::min(span * 0.72, js::max(0.28, t - 2.7)) };
let at = |x: f64, y: f64| [s * x * w, y, TIP + d];
vec![at(0., b), at(0.72, b), at(0.914, b + (l - b) * 0.26), at(0.989, l), at(1., l + js::min(0.086, span * 0.18)), at(1., t - roof), at(0.987, t - roof * 0.71), at(0.933, t - roof * 0.39), at(0.829, t - roof * 0.169), at(0.647, t - roof * 0.052), at(0.352, t - roof * 0.01), at(0., t)]
}).collect::<Vec<_>>();
let surface = |i: f64, k: f64, lift: f64| {
let p = rings[i as usize][js::floor(k) as usize];
let q = rings[i as usize][js::ceil(k) as usize];
let t = k - js::floor(k);
[mix(p[0], q[0], t) + s * lift * 0.4, mix(p[1], q[1], t) + lift, p[2] - lift * 0.15]
};
// Follow the shaped bonnet and windscreen rather than a flat front plate.
let band_edge = |d: f64| {
if d < paint_start {
return 11.;
}
if san {
return if d < 2.32 { 8. } else if d < 2.72 { 6. } else { 5. };
}
if d < 1.91 {
return 10.32;
}
if d < 2.62 {
return 10.17;
}
if d < 3.48 {
return 9.73;
}
if d < 4.08 {
return 8.65;
}
if d <= 4.32 { 6.9 } else { 5. }
};
let normals = rings.iter().enumerate().map(|(i, ring)| { let i = i as f64; ring.iter().copied().enumerate().map(|(j, p)| { let j = j as f64; {
let near = |i: f64, j: f64| at(&rings, i).and_then(|l| at(l, j)).copied().unwrap_or(p);
let a = minus(near(i, j + 1.), near(i, j - 1.));
let b = minus(near(i + 1., j), near(i - 1., j));
let mut v = normalize(cross(a, b)).map(|c| c * s);
if j == 0. || j == 11. {
v[0] = 0.;
}
v
} }).collect::<Vec<_>>() }).collect::<Vec<_>>();
let normal = |i: f64, k: f64| along(normals[i as usize][js::floor(k) as usize], normals[i as usize][js::ceil(k) as usize], k - js::floor(k));
for i in js::range(1., rings.len() as f64) {
let prev = rows[(i - 1.) as usize][0];
let d = rows[i as usize][0];
let post = prev >= glass_end;
let e0 = band_edge(prev);
let e1 = band_edge(d);
let head = if !san && (post || prev >= glass_start) { rgb(0x686e74) } else { hood };
let panel = |finish: Finish, c: f64, a: f64, b: f64, u: f64, v: f64, lift: f64, x: f64, y: f64| {
let at = |d: f64, k: f64| along(surface(i - 1., k, lift), surface(i, k, lift), d);
let n = |d: f64, k: f64| along(normal(i - 1., k), normal(i, k), d);
let p = at(x, a);
let q = at(x, b);
let r = at(y, v);
let t = at(y, u);
if s > 0. {
m.quad(finish, c, p, q, r, t, None, Some(&[n(x, a), n(x, b), n(y, v), n(y, u)]), None);
} else {
m.quad(finish, c, q, p, t, r, None, Some(&[n(x, b), n(x, a), n(y, u), n(y, v)]), None);
}
};
// Split the row wherever the paint boundary crosses a longitudinal
// seam. This keeps even a wide change in the bonnet stripe continuous.
let mut cuts = vec![0., 1.];
for j in js::range(6., 11.) {
let t = (j - e0) / (e1 - e0);
if t > 0. && t < 1. {
cuts.push(t);
}
}
cuts.sort_by(f64::total_cmp);
for j in js::range(0., 11.) {
if j < 5. {
let color = if j < 2. { rgb(0x60676c) } else if j == 2. { GREY } else if j == 3. { if san { rgb(0xaeb8bf) } else { AZURE } } else { WHITE };
panel(PAINT, color, j, j + 1., j, j + 1., 0., 0., 1.);
continue;
}
let edge = |t: f64| js::max(j, js::min(j + 1., mix(e0, e1, t)));
for q in js::range(1., cuts.len() as f64) {
let a = cuts[(q - 1.) as usize];
let b = cuts[q as usize];
let u = edge(a);
let v = edge(b);
if u > j || v > j {
panel(PAINT, WHITE, j, u, j, v, 0., a, b);
}
if u < j + 1. || v < j + 1. {
panel(PAINT, head, u, j + 1., v, j + 1., 0., a, b);
}
}
}
if prev >= glass_start && d <= glass_end {
for k in js::range(8., 11.) {
let end = if k == 10. && !san { 10.923 } else { k + 1. };
panel(WINDOW, rgb(0x19252d), k, end, k, end, 0.018, 0., 1.);
panel(WINDOW, if k == 8. { rgb(0x263642) } else { rgb(0x354d5a) }, if k == 8. { 8.26 } else { k }, end, if k == 8. { 8.32 } else { k }, end, 0.023, 0., 1.);
}
}
if prev >= glass_start && d <= (if san { 5.69 } else { 6.79 }) {
let leading = prev == glass_start;
let last = d == (if san { 5.69 } else { 6.79 });
for k in js::range_to(5., 6.) {
let lo = if k == 5. { 5.22 } else { 6. };
let hi = if k == 5. { 6. } else { 6.927 };
panel(RUBBER, rgb(0x263038), lo, if leading { lo } else { hi }, lo, hi, 0.023, if leading { 0.39 } else { 0. }, 1.);
if !leading {
panel(WINDOW, GLASS, lo + 0.036, hi - 0.069, lo + 0.036, hi - (if last { 0.14 } else { 0.069 }), 0.035, 0., 1.);
}
}
if !leading {
m.rod(TRIM, CHASSIS, surface(i - 1., 5.268, 0.029), surface(i - 1., 7.02, 0.029), 0.035, 5., 0.035, true);
}
}
}
let first = &rings[0];
let front = [0., 0., -1.];
for j in js::range(0., 11.) {
let shade = if j < 2. { rgb(0x60676c) } else if j == 2. { GREY } else if j == 3. { if san { rgb(0xaeb8bf) } else { AZURE } } else { WHITE };
let a = if s > 0. { j + 1. } else { j };
let b = if s > 0. { j } else { j + 1. };
m.quad(PAINT, shade, first[a as usize], first[b as usize], [0., first[b as usize][1], TIP], [0., first[a as usize][1], TIP], None, Some(&[normals[0][a as usize], normals[0][b as usize], front, front]), None);
}
let wind = rows.iter().position(|r| r[0] == glass_start).unwrap() as f64;
m.rod(TRIM, CHASSIS, surface(wind, 8., 0.027), surface(wind, 11., 0.027), 0.029, 5., 0.029, true);
m.rod(TRIM, TYRE, surface(wind, 10.17, 0.041), surface(wind + 1., 9.056, 0.042), 0.017, 5., 0.017, true);
// Each lamp is set in a tapered dark recess above the removable nose cap.
let row = if san { 2. } else { 3. };
let point = |k: f64, v: f64| {
let a = surface(row, k, 0.024);
let b = surface(row + 1., k, 0.024);
let c = surface(row + 2., k, 0.024);
if v < 0.5 { along(a, b, v * 2.) } else { along(b, c, v * 2. - 1.) }
};
let outer = |v: f64| { if san { 7.24 - v * 1.32 } else { 7.261 - v * 0.62 } };
let inner = |v: f64| { if san { 9.11 - v * 1.49 } else { 10.193 - v * 0.97 } };
let patch = |v: f64, u: f64| point(mix(outer(v), inner(v), u), v);
for a in js::range(0., 6.) {
for b in js::range(0., 8.) {
let at = |i: f64, j: f64| patch(0.067 + 0.838 * i / 6., 0.5 + (j / 8. - 0.5) * (1. - (if san { 0.22 } else { 0.73 }) * js::pow((i - 3.) / 3., 4.)));
m.quad(WINDOW, rgb(0x17242b), at(a, b), at(a + 1., b), at(a + 1., b + 1.), at(a, b + 1.), None, None, None);
}
}
for t in [0.36, 0.655] {
let p = patch(if san { t } else { 0.493 }, if san { 0.5 } else { t });
let end = [p[0] + s * 0.012, p[1] + 0.021, p[2] - 0.027];
m.rod(RAIL, GREY, p, end, 0.092, 8., 0.092, true);
m.rod(if (t > 0.5) == san { LED } else { LIGHT }, rgb(0xfff3cf), end, [end[0] + s * 0.008, end[1] + 0.012, end[2] - 0.011], 0.066, 8., 0.066, true);
}
if !san {
for q in js::range(0., 5.) {
let k = 10.417 + q * 0.125;
m.rod(RUBBER, CHASSIS, point(k, 0.125), point(k, 0.668), 0.015, 4., 0.015, true);
}
}
if san {
for i in js::range(0., 5.) {
for j in js::range(0., 3.) {
let v = 0.17 + i * 0.108;
let k = inner(v) + 0.22 + j * 0.205;
m.quad(RUBBER, CHASSIS, point(k, v), point(k + 0.098, v), point(k + 0.098, v + 0.05), point(k, v + 0.05), None, None, None);
}
}
}
m.tube(TRIM, rgb(0x58606a), &[4., 5., 6., 7., 8., 9., 10., 11.].into_iter().map(|k| surface(row, k, 0.009)).collect::<Vec<_>>(), 0.009, 4., false);
// Project each access cover onto the tapered flank, including the
// skirt below the horizontal waist seam.
let flank = |d: f64, y: f64| {
let i = rows.iter().position(|r| r[0] >= d).unwrap() as f64;
let t = (d - rows[(i - 1.) as usize][0]) / (rows[i as usize][0] - rows[(i - 1.) as usize][0]);
let at = |j: f64| along(rings[(i - 1.) as usize][j as usize], rings[i as usize][j as usize], t);
let mut j = 1.;
while j < 10. && at(j + 1.)[1] < y { j += 1.; }
let a = at(j);
let b = at(j + 1.);
[mix(a[0], b[0], (y - a[1]) / (b[1] - a[1])) + s * 0.012, y, TIP + d]
};
let hatch = |d: f64, y: f64, w: f64, h: f64| {
m.ring_with(TRIM, rgb(0x454b52), &flank, d, y, w, h, 0.105, 0.016, &flank, 0.089, 2.);
for v in SIDES {
m.sheet(TRIM, rgb(0x404851), &flank, d - w * 0.43, y + v * h * 0.31, d - w * 0.28, y + v * h * 0.31 + 0.03, None);
}
};
hatch(if san { 2.36 } else { 3.19 }, if san { 2.07 } else { 1.89 }, 1.08, if san { 1.11 } else { 1.01 });
hatch(if san { 1.57 } else { 1.92 }, if san { 0.819 } else { 1.416 }, 0.616, 0.351);
hatch(if san { 3.98 } else { 4.53 }, 1.715, 0.31, 0.327);
let marker = side_at(s * (if san { 1.49 } else { 1.413 }));
m.ring(TRIM, rgb(0x9d9d9e), &marker, TIP + 7.29, 2.027, 0.711, 1.796, 0.044, 0.018);
m.box_(TRIM, TYRE, [s * (if san { 1.497 } else { 1.42 }), 2.055, TIP + 7.553], [0.012, 0.212, 0.028]);
}
}

/// `z`는 가운데의 자리, `k`는 크기다. 배경 모형은 -5.401과 1을 쓴다.
pub(in crate::train) fn emblem(m: &CoachMesh, s: f64, w: f64, z: f64, k: f64) {
paint(m, Operator::HighSpeed, Slot::Word, &side_at(s * (w + 0.023)), z, 1.975 + 0.225 * k, -s * 1.5 * k, 0.56 * k);
}

fn power_car(m: &CoachMesh, san: bool) {
let w = if san { 1.485 } else { 1.405 };
let height = if san { 4.01 } else { 4.06 };
nose(m, san);
let start = TIP + 7.82;
let end = 11.23;
m.body(start, end, w * 2., height, WHITE, 0.96);
m.bogie(-5.71);
m.bogie(8.51);
m.box_(TRIM, GREY, [0., 0.726, 1.423], [w * 1.88, 0.614, 10.39]);
m.box_(RUBBER, CHASSIS, [0., 2.25, 11.263], [2.49, 2.52, 0.162]);
m.pantograph(5.44, 1., height);
for s in SIDES {
let pane = |d: f64| side_at(s * (w + d));
let side = pane(0.009);
m.sheet(PAINT, if san { rgb(0xb1bcc4) } else { AZURE }, &side, start, 1.156, end, 1.244, None);
m.sheet(PAINT, if san { INDIGO } else { rgb(0xcad1d7) }, &side, 8.983, 1.258, end, 3.531, None);
m.sheet(ALLOY, if san { rgb(0xd6dce1) } else { rgb(0x626262) }, &pane(0.017), start + 0.127, 1.732, 9.315, 2.955, None);
if !san {
for i in js::range(0., 10.) {
m.sheet(TRIM, rgb(0x535255), &pane(0.022), start + 0.127, 1.765 + i * 0.117, 9.304, 1.792 + i * 0.117, None);
}
m.sheet(PAINT, AZURE, &pane(0.01), start, 3.182, end, 3.261, None);
}
let vent = |z: f64, y: f64| [s * (w - 0.33 * (y - height + 0.46) + 0.017), y, z];
for [a, b] in [[start + 0.063, 2.617], [7.375, end - 0.16]] {
m.sheet(RUBBER, rgb(0x242d36), &vent, a, height - 0.46, b, height - 0.052, None);
for z in js::upto(a + 0.145, b, 0.286) {
m.sheet(ALLOY, GREY, &vent, z, height - 0.46, z + 0.048, height - 0.052, None);
}
}
emblem(m, s, w, -5.401, 1.);
}
}

fn trailer(m: &CoachMesh, san: bool, end: bool, special: bool) {
let half = if end { 10.85 } else { 9.35 };
let w = if san { 1.485 } else { 1.405 };
let start = -half + 0.15;
let stop = half - 0.15;
m.body(start, stop, w * 2., 3.72, WHITE, 0.88);
m.box_(ALLOY, GREY, [0., 0.711, 0.], [w * 2. - 0.15, 0.439, 2. * half - 3.3]);
m.box_(RUBBER, CHASSIS, [0., 2.237, half - 0.04], [2.386, 2.65, 0.2]);
m.box_(RUBBER, CHASSIS, [0., 2.237, -half + 0.04], [2.386, 2.65, 0.2]);
m.bogie(if end { -half + 2.92 } else { -half });
for s in SIDES {
let at = |offset: f64| side_at(s * (w + offset));
let door = start + (if end { 4.746 } else { 1.219 });
m.sheet(PAINT, if san { GLASS } else { BAND }, &at(0.005), if end { door - 0.389 } else { start }, 1.866, stop, 2.651, None);
m.sheet(PAINT, if san { rgb(0xabb8c0) } else { AZURE }, &at(0.005), start, 1.157, stop, 1.218, None);
if end {
// The early set's motorised trailer has a ventilated equipment bay.
if san {
let S = at(0.009);
m.quad(PAINT, INDIGO, S(start, 1.238), S(start + 1.798, 1.238), S(start + 1.151, 3.245), S(start, 3.245), None, None, None);
} else {
for j in js::range(0., 3.) {
let z = start + 0.864 + j * 1.17;
m.sheet(ALLOY, rgb(0x818991), &at(0.009), z - 0.486, 1.482, z + 0.486, 2.858, None);
for n in js::range(0., 6.) {
m.sheet(TRIM, rgb(0x606568), &at(0.017), z - 0.47, 1.53 + n * 0.236, z + 0.47, 1.578 + n * 0.236, None);
}
}
}
}
let n = if end { 7. } else if special { 9. } else { 11. };
let a = door + 0.641;
let pitch = (stop - 0.93 - a) / n;
for j in js::range(0., n) {
let z = a + (j + 0.5) * pitch;
let tint = if j % 3. == 1. { rgb(0x626a68) } else { rgb(0x465965) };
m.round(saloon(if j % 3. == 1. { 0.08 } else { 0.10 }), tint, &at(0.014), z, 2.251, pitch - 0.16, 0.674, 0.06, 2.);
m.sheet(saloon(0.16), rgb(0x989d90), &at(0.019), z - pitch * 0.43, 2.473, z + pitch * 0.43, 2.503, None);
for q in SIDES {
let x = z + q * pitch * 0.238;
m.sheet(WINDOW, rgb(0x384a54), &at(0.023), x - 0.111, 1.918, x + 0.111, if j % 4. == 0. { 2.237 } else { 2.121 }, None);
}
}
m.sheet(PAINT, if san { INDIGO } else if special { rgb(0xb63242) } else { rgb(0x09808a) }, &at(0.019), door - 0.463, 1.126, door + 0.463, 3.258, None);
m.ring_with(TRIM, rgb(0x303b44), &at(0.025), door, 2.192, 0.93, 2.129, 0.042, 0.032, &at(0.025), 0.023, 2.);
m.round(WINDOW, GLASS, &at(0.026), door, 2.263, 0.306, 0.58, 0.06, 2.);
m.sheet(RAIL, WHITE, &at(0.028), door + 0.28, 1.793, door + 0.322, 2.122, None);
m.sheet(MONITOR, rgb(0xde922b), &at(0.029), door - 0.181, 2.826, door + 0.181, 2.905, None);
m.box_(RAIL, GREY, [s * (w - 0.052), 1.087, door], [0.153, 0.064, 1.026]);
m.box_(RUBBER, CHASSIS, [s * (w - 0.081), 2.205, stop + 0.085], [0.093, 2.058, 0.169]);
}
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 먼 객실의 창만 밤에 밝아지는 마감이고, 낮의 셰이더가 읽는 밝기의 칸(40 초과 60 이하)은 전과 같다.
    #[test]
    fn far_windows_carry_their_level_at_night() {
        let glow = |level: f64| crate::train::geometry::finish_bytes(saloon(level))[2];
        assert_eq!([0.02, 0.08, 0.10, 0.12, 0.14, 0.16].map(glow), [52, 55, 56, 57, 58, 59]);
        let own = |f: Finish| crate::train::geometry::finish_bytes(f);
        assert_eq!(own(saloon(0.1))[..2], own(INTERIOR_LIGHT)[..2]);
        assert_eq!(own(INTERIOR_LIGHT)[2], 48);
        for (kind, lit) in [(IntercityKind::Ktx, 18), (IntercityKind::Eum, 6), (IntercityKind::Cheongryong, 8), (IntercityKind::Itx, 6)] {
            let (model, _) = make_intercity(&Surfaces::default(), kind);
            let mut cars = 0;
            for draw in &model.draws {
                let Shape::Coach(g) = &draw.shape else { panic!() };
                if draw.material != mat("intercity") && draw.material != mat("intercity rear") {
                    continue;
                }
                let panes: Vec<_> = g.vertices.iter().filter(|v| (52..60).contains(&v.finish[2])).collect();
                // 창은 객실의 높이에만 있다. 붉은 후미등과 행선기는 섞이지 않는다.
                assert!(panes.iter().all(|v| (1.7..3.).contains(&v.position[1]) && v.finish[3] == 0), "{kind:?}");
                cars += usize::from(!panes.is_empty());
            }
            assert_eq!(cars, lit, "{kind:?}");
        }
    }
}
