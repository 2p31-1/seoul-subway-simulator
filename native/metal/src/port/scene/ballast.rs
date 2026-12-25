//! `src/scene/ballast.ts`.
use super::geometry::{Batch, P3, PI, ProfilePoint, Sweep, WHITE, random, tint};
use super::turnout::{Axis, rail_centre};
use crate::course::{Course, Frame};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, Material, Program, Surfaces, WEB_LOOK, mat};
use crate::model::{Draw, Instance, Model, Range, Reach};
use crate::texture::{Filter, Format, Texture};
use std::cell::OnceCell;
use std::sync::{Arc, LazyLock};

// A common PC sleeper and spring clip, based on the Korea National Railway
// track materials gallery (https://www.kr.or.kr/sub/info.do?m=05040301).
// The mould and wear are estimates, not a survey of individual sleepers.
const TIE_PITCH: f64 = 0.625;
/// `T.MathUtils.smoothstep`, whose steps differ from the one in lines.ts.
fn smoothstep(x: f64, min: f64, max: f64) -> f64 {
    if x <= min {
        return 0.;
    }
    if x >= max {
        return 1.;
    }
    let x = (x - min) / (max - min);
    x * x * (3. - 2. * x)
}
// Jeongok to Yeoncheon, cab view at 8650 / 8810 / 8970 s in vVKWyFbRGKY.
// The pale shoulders fade into older stone south of Jeongok. This is a
// colour estimate, not the surveyed extent of a track renewal.
fn pale_stone(c: &Course, d: f64) -> f64 {
    if c.line.train.code != "K1" || c.stations.is_empty() {
        return 0.;
    }
    let n = c.stations.len();
    let st = if c.stations[0].stop.code == "100-3" {
        c.stations.get(1)
    } else if c.stations[n - 1].stop.code == "100-3" {
        n.checked_sub(2).map(|i| &c.stations[i])
    } else {
        None
    };
    st.map_or(0., |st| 1. - smoothstep((d - st.d) * c.dir, 0., 1800.))
}
fn concrete_mould() -> Geometry {
    // Retain box UVs and separate face normals, taper the sides, recess the
    // waist and leave flat seats either side of it for the rail pads.
    let mut shape = BoxGeometry(&[1., 1., 1., 8., 1., 1.]);
    for v in &mut shape.vertices {
        if v.position[1] < 0. {
            continue;
        }
        let x = v.position[0] as f64;
        let k = js::round(x.abs() * 8.) as usize;
        v.position = [
            (js::sign(x) * [0., 0.12, 0.218, 0.402, 0.497][k]) as f32,
            [0.32, 0.32, 0.5, 0.5, 0.4][k],
            (v.position[2] as f64 * if k < 2 { 0.72 } else { 0.86 }) as f32,
        ];
    }
    shape.compute_vertex_normals().bound()
}
// Cast-in cylindrical shoulder. The middle leg runs down the barrel, the
// heel seats on the concrete and the toe bears on a pale insulating block.
fn clip_seat() -> Geometry {
    let mut shoulder = BoxGeometry(&[1., 1., 1., 4., 1., 1.]);
    for v in &mut shoulder.vertices {
        if v.position[1] > 0. {
            let x = v.position[0] as f64;
            v.position[1] = (0.5 - 1.55 * (x * x)) as f32;
        }
    }
    let shoulder = shoulder.compute_vertex_normals().scale(0.051, 0.05, 0.071).translate(0.102, -0.136, 0.);
    let toe = BoxGeometry(&[0.041, 0.015, 0.104]).translate(0.058, -0.124, 0.);
    let count = shoulder.vertices.len();
    let mut assembly = merge_geometries(&[shoulder, toe]);
    let (iron, insulator) = (color(0x654331), color(0xd4c499));
    for (i, v) in assembly.vertices.iter_mut().enumerate() {
        *v = v.with_color(if i < count { iron } else { insulator }.to_array());
    }
    assembly.has.color = true;
    assembly.bound()
}
fn spring(segments: usize, radial: usize) -> Geometry {
    let points = [
        [0.102, -0.131, -0.041],
        [0.102, -0.131, 0.043],
        [0.128, -0.118, 0.061],
        [0.147, -0.141, 0.027],
        [0.146, -0.151, 0.002],
        [0.135, -0.117, -0.043],
        [0.099, -0.093, -0.061],
        [0.065, -0.101, -0.047],
        [0.054, -0.108, -0.02],
        [0.054, -0.108, 0.028],
    ];
    let path = CatmullRomCurve3::new(points.map(|[x, y, z]| v3(x, y, z)).to_vec());
    TubeGeometry(&path, segments, 0.010, radial, false).bound()
}
/// Shapes shared by every stretch of track.
struct Shapes {
    tie: Arc<Geometry>,
    bearer: Arc<Geometry>,
    seat: Arc<Geometry>,
    spring: Arc<Geometry>,
    distant_spring: Arc<Geometry>,
    stone: Arc<Geometry>,
    crushed: Arc<Geometry>,
    /// Around `seat`, `distant_spring`, `spring`, `stone` and `crushed`.
    around: [Sphere; 5],
    /// Linear colours of the loose parts, which come by the thousand.
    iron: Color,
    painted: Color,
    stones: [Color; 3],
}
static SHAPES: LazyLock<Shapes> = LazyLock::new(|| {
    let [seat, distant_spring, spring] = [clip_seat(), spring(8, 3), spring(16, 5)].map(Arc::new);
    let [stone, crushed] = [OctahedronGeometry(1., 0), IcosahedronGeometry(1., 0)].map(|g| Arc::new(g.bound()));
    let around = [&seat, &distant_spring, &spring, &stone, &crushed].map(|g| g.sphere.unwrap_or_else(|| g.bounding_sphere()));
    Shapes {
        around,
        tie: Arc::new(concrete_mould()),
        bearer: Arc::new(BoxGeometry(&[]).bound()),
        seat,
        spring,
        distant_spring,
        stone,
        crushed,
        iron: color(0x674533),
        painted: color(0x385341),
        stones: [color(0x796454), color(0x908e89), color(0x635e58)],
    }
});
/// `concreteTie`.
pub fn concrete_tie() -> &'static Arc<Geometry> {
    &SHAPES.tie
}

pub fn line_one_sleeper(b: &Batch, d: f64, x: f64, extra: f64, g: f64) {
    let roll = b.frame(d).roll * b.course.layout_sign(d);
    let (sin, cos) = (js::sin(roll), js::cos(roll));
    let seed = random(js::imul(js::to_int32(js::round(d / TIE_PITCH)), 8039081) as f64);
    let concrete = tint(0x978f83, 0.72 + 0.26 * seed.next() + 0.074 * js::cos(d * 0.34) + 0.17 * pale_stone(&b.course, d));
    let flip = seed.next() < 0.5;
    // A single flat bearer spans both roads while a turnout opens.
    let shape = if js::truthy(extra) { &SHAPES.bearer } else { concrete_tie() };
    b.place_r(
        shape,
        Mat::SLEEPER,
        d,
        x + extra * 0.5 * cos + 0.251 * sin,
        extra * 0.5 * sin - 0.251 * cos,
        2.47 + extra.abs(),
        0.18,
        0.26,
        concrete,
        if flip { PI } else { 0. },
        0.,
        if flip { -roll } else { roll },
    );
    // The bearer also carries the rails of the road that branches off.
    let second = (!WEB_LOOK && extra.abs() > 0.3).then_some(extra);
    for centre in std::iter::once(0.).chain(second).flat_map(|road| [road - g, road + g]) {
        let (u, v) = (x + centre * cos + 0.155 * sin, centre * sin - 0.155 * cos);
        b.box_r(Mat::RUBBER, d, u, v, 0.169, 0.012, 0.193, 0x382e26, 0., 0., roll);
    }
}

/// A place along the line from which the parts beside each road are measured.
/// Worked out once for all the roads of a fan.
#[derive(Clone, Copy)]
struct Spot {
    d: f64,
    at: [f64; 3],
    /// `Frame::dx` and `dz`.
    along: [f64; 2],
    sign: f64,
    sin: f64,
    cos: f64,
}
impl Spot {
    fn new(b: &Batch, d: f64, p: &Frame, roll: f64) -> Self {
        let (sin, cos) = if roll == 0. { (roll, 1.) } else { js::sin_cos(roll) };
        Self { d, at: [p.x, p.y, p.z], along: [p.dx, p.dz], sign: b.course.layout_sign(d), sin, cos }
    }
    /// `Batch::coord` seen from `center`.
    fn seen(&self, center: Vector3, x: f64, y: f64) -> [f32; 3] {
        let x = x * self.sign;
        let [px, py, pz] = self.at;
        let [dx, dz] = self.along;
        [(px - dz * x - center.x) as f32, (py + y - center.y) as f32, (pz + dx * x - center.z) as f32]
    }
}
/// The clips and cast shoulders of one sleeper, all but their places.
#[derive(Clone, Copy)]
struct Fastening {
    spot: Spot,
    /// Seat and clip, for each side of the left and then the right rail.
    parts: [[Instance; 2]; 4],
    /// Of seat and clip, for the left and the right side of either rail.
    reach: [[Reach; 2]; 2],
}
/// The wear follows from the number of the sleeper, so parallel roads share it.
fn fastenings(b: &Batch, a: f64, z: f64, player: bool, mut each: impl FnMut(&Fastening)) {
    for i in sleepers(a, z) {
        let d = i as f64 * TIE_PITCH;
        let p = b.frame(d);
        let seed = random(js::imul(i as i32, 73191) as f64);
        let green_share = 0.15 + 0.49 * pale_stone(&b.course, d);
        // A half turn about the banked normal mirrors the opposite clip.
        let turns = [-1., 1.].map(|clip| {
            let yaw = p.yaw + if clip > 0. { 0. } else { PI };
            let turn = *Quaternion::default().set_from_euler(Euler::ordered(0., yaw, clip * p.roll, Order::YXZ));
            *Matrix4::new().compose(v3(0., 0., 0.), turn, v3(1., 1., 1.))
        });
        let bases = [SHAPES.around[0], SHAPES.around[1 + player as usize]];
        let reach = turns.each_ref().map(|turn| bases.map(|base| Reach::new(base, &Instance::new(turn, [0.; 3]))));
        let parts = std::array::from_fn(|k| {
            let green = seed.next() < green_share;
            let seat = Instance::new(&turns[k % 2], tint(WHITE, 0.44 + seed.next() * 0.38).to_array());
            let iron = tint(if green { SHAPES.painted } else { SHAPES.iron }, 0.61 + seed.next() * 0.51);
            [seat, Instance::new(&turns[k % 2], iron.to_array())]
        });
        each(&Fastening { spot: Spot::new(b, d, &p, p.roll), parts, reach });
    }
}
fn sleepers(a: f64, z: f64) -> std::ops::Range<i64> {
    (a / TIE_PITCH).ceil() as i64..((z - 1e-5) / TIE_PITCH).ceil() as i64
}
/// A loose fragment, all but its place.
#[derive(Clone, Copy)]
struct Stone {
    spot: Spot,
    /// Offset from the axis, and the part of it the cant takes back.
    x: f64,
    lean: f64,
    y: f64,
    part: Instance,
    reach: Reach,
}
fn stones(b: &Batch, a: f64, z: f64, dense: bool, pale: f64, dim: f64, mut each: impl FnMut(&Stone)) {
    let [count, in_crib, between_rails] = if dense { DENSE } else { SPARSE };
    for i in (a / TIE_PITCH).floor() as i64..(z / TIE_PITCH).ceil() as i64 {
        let seed = random(js::imul(i as i32, 3176891) as f64);
        let centre = i as f64 * TIE_PITCH;
        for j in 0..count {
            let side = if seed.next() < 0.5 { -1. } else { 1. };
            let crib = j < in_crib;
            let x = side
                * if j < between_rails {
                    seed.next() * 0.57
                } else if crib {
                    0.91 + seed.next() * 0.31
                } else {
                    1.27 + seed.next() * 0.36
                };
            let d = centre + if crib { 0.163 + seed.next() * 0.299 } else { seed.next() * TIE_PITCH };
            // Approximate the 22.4–63 mm grading in KRCS A015 07. Bias the
            // visible layer towards mid-sized chips, with part of each buried.
            let radius = 0.0112 + 0.0101 * (seed.next() + seed.next());
            let color = if seed.next() < 0.16 {
                SHAPES.stones[0]
            } else if seed.next() < 0.43 {
                SHAPES.stones[1]
            } else {
                SHAPES.stones[2]
            };
            let light = dim * (0.77 + seed.next() * 0.57) * (1. + pale * 0.48);
            let turn = Euler::new(seed.next() * 0.7, seed.next() * PI, seed.next() * 0.8);
            if d < a || d >= z {
                continue;
            }
            let p = b.frame(d);
            let spot = Spot::new(b, d, &p, p.roll * b.course.layout_sign(d));
            let y = surface_height(x.abs()) - radius * 0.23;
            let q = *Quaternion::default().set_from_euler(turn);
            let m = *Matrix4::new().compose(v3(0., 0., 0.), q, v3(radius, radius * 0.72, radius * 0.86));
            let part = Instance::new(&m, tint(color, light).to_array());
            let reach = Reach::new(SHAPES.around[3 + dense as usize], &part);
            each(&Stone { spot, x: x * spot.cos, lean: y * spot.sin, y: y * spot.cos + x * spot.sin, part, reach });
        }
    }
}
/// Small parts placed relative to a centre and drawn only near it.
struct Layer {
    center: Vector3,
    far: f64,
    model: Model,
}
impl Layer {
    fn new(center: Vector3, far: f64) -> Self {
        let mut model = Model::default();
        model.node(0, *Matrix4::new().make_translation(center.x, center.y, center.z));
        Self { center, far, model }
    }
    /// `sphere` holds all the instances.
    fn add(&mut self, shape: &Arc<Geometry>, instances: Vec<Instance>, sphere: Sphere, vertex_colors: bool) {
        if instances.is_empty() {
            return;
        }
        let range = Range { center: self.center, near: 0., far: self.far, hysteresis: 0.1 };
        let draw = Draw { instances, sphere: Some(sphere), ..Draw::new(shape.clone(), Mat::BASE) };
        self.model.push(Draw { node: 1, vertex_colors, receive_shadow: true, range: Some(range), ..draw });
    }
}

/// Edge of the square `ballast_texels` in pixels.
const BALLAST_SIZE: usize = 512;
// Seamless crushed stone. The nearest two jittered cell centres describe
// an angular grain and its joints. All lengths below are in texture pixels.
/// RGBA colour (sRGB) and normal map, row by row.
pub fn ballast_texels() -> [Vec<u8>; 2] {
    const SIZE: usize = BALLAST_SIZE;
    const GRID: i32 = 32;
    let pitch = SIZE as f64 / GRID as f64;
    let seed = random(7361.);
    struct Cell {
        x: f64,
        y: f64,
        tone: f64,
        rust: f64,
        angle: f64,
    }
    let cells: Vec<Cell> = (0..GRID * GRID)
        .map(|_| Cell {
            x: seed.next(),
            y: seed.next(),
            tone: 83. + seed.next() * 63. + seed.next() * 37.,
            rust: js::pow(seed.next(), 6.),
            angle: seed.next() * 6.28,
        })
        .collect();
    // Drawn by lot in the order of the pixels, so that the rows can be
    // worked out side by side.
    let grain: Vec<f64> = (0..SIZE * SIZE).map(|_| seed.next()).collect();
    let mut pixels = vec![0u8; SIZE * SIZE * 4];
    let mut normals = vec![0u8; SIZE * SIZE * 4];
    // Uint8Array truncates; nothing here is negative.
    let byte = |v: f64| js::to_int32(v) as u8;
    let cells = &cells;
    let row = |y: usize, pixels: &mut [u8], normals: &mut [u8], grain: &[f64]| {
        for x in 0..SIZE {
            let (a, b) = (x as f64 / pitch, y as f64 / pitch);
            let i = x * 4;
            let (mut closest, mut next) = (f64::INFINITY, f64::INFINITY);
            let (mut c, mut dx, mut dy) = (&cells[0], 0., 0.);
            let (row, column) = (b.floor() as i32 - 1, a.floor() as i32 - 1);
            for r in (row..).take_while(|r| *r as f64 <= b + 1.) {
                for q in (column..).take_while(|q| *q as f64 <= a + 1.) {
                    let point = &cells[(((r + GRID) % GRID) * GRID + (q + GRID) % GRID) as usize];
                    let (u, v) = (a - q as f64 - point.x, b - r as f64 - point.y);
                    let rr = u * u + v * v;
                    if rr < closest {
                        next = closest;
                        closest = rr;
                        (c, dx, dy) = (point, u, v);
                    } else if rr < next {
                        next = rr;
                    }
                }
            }
            let edge = js::min(1., (next - closest) * 5.);
            let facet = ((js::atan2(dy, dx) + c.angle) * 0.83).floor() / 0.83 - c.angle;
            let (nx, ny) = (js::cos(facet), js::sin(facet));
            let shade = (c.tone + (grain[x] - 0.5) * 43.) * (1. + 0.13 * ny - 0.08 * nx) * (0.55 + 0.45 * edge);
            pixels[i] = byte(js::min(255., shade * (1. + c.rust * 0.19)));
            pixels[i + 1] = byte(js::min(255., shade * (0.98 - c.rust * 0.13)));
            pixels[i + 2] = byte(js::min(255., shade * (0.98 - c.rust * 0.3)));
            normals[i] = byte(128. + nx * 68.);
            normals[i + 1] = byte(128. + ny * 68.);
            normals[i + 2] = 228;
            normals[i + 3] = 255;
            pixels[i + 3] = 255;
        }
    };
    // Plain threads: a thread of a shared pool could pick up work that waits
    // for this very texture.
    const BAND: usize = SIZE / 8;
    std::thread::scope(|s| {
        let bands = pixels.chunks_mut(BAND * SIZE * 4).zip(normals.chunks_mut(BAND * SIZE * 4));
        for (k, ((pixels, normals), grain)) in bands.zip(grain.chunks(BAND * SIZE)).enumerate() {
            let row = &row;
            s.spawn(move || {
                let rows = pixels.chunks_mut(SIZE * 4).zip(normals.chunks_mut(SIZE * 4));
                for (y, ((pixels, normals), grain)) in rows.zip(grain.chunks(SIZE)).enumerate() {
                    row(k * BAND + y, pixels, normals, grain);
                }
            });
        }
    });
    [pixels, normals]
}
pub(super) const BALLAST: Mat = mat("ballast");
/// Worked out once, whichever thread or scene asks first.
static CRUSHED_STONE: LazyLock<Material> = LazyLock::new(|| {
    let [map, normal_map] = ballast_texels().map(|bytes| Texture {
        min: Filter::LinearMipLinear,
        mag: Filter::Linear,
        mipmaps: true,
        anisotropy: 8.,
        ..Texture::pixels(bytes, BALLAST_SIZE as u32, BALLAST_SIZE as u32, Format::Rgba8).repeating()
    });
    Material {
        map: Some(Arc::new(Texture { srgb: true, ..map })),
        normal_map: Some(Arc::new(normal_map)),
        roughness: 0.94,
        ..Material::standard()
    }
});
pub fn ballast(kit: &Surfaces) -> Mat {
    if !kit.has(BALLAST) {
        kit.set("ballast", CRUSHED_STONE.clone());
    }
    BALLAST
}

/// The bed of a side track: a unit box laid along its rails. The stone of the
/// main track, in metres of the map so that it neither stretches with the box
/// nor breaks where two of them meet.
pub fn yard_stone(kit: &Surfaces) -> Mat {
    const YARD: Mat = mat("yard-ballast");
    if !kit.has(YARD) {
        kit.set("yard-ballast", CRUSHED_STONE.clone().with_program(Program("seoul-yard-ballast"), vec![]));
    }
    YARD
}

// Main track, in metres. The grain size is independent of the rail batch
// length. Darken the ballast next to sleeper ends and under the rail feet,
// leaving the less contaminated stone on the shoulders a little lighter.
#[rustfmt::skip]
const BED_PROFILE: [ProfilePoint; 19] = [
    P3(-1.93, -0.414, 0.46), P3(-1.67, -0.343, 0.84), P3(-1.43, -0.233, 1.08), P3(-1.26, -0.206, 1.12),
    P3(-1.08, -0.209, 0.94), P3(-0.89, -0.219, 0.78), P3(-0.75, -0.236, 0.54), P3(-0.59, -0.217, 0.77),
    P3(-0.36, -0.213, 0.95), P3(0., -0.21, 0.89), P3(0.36, -0.213, 0.95), P3(0.59, -0.217, 0.77),
    P3(0.75, -0.236, 0.54), P3(0.89, -0.219, 0.78), P3(1.08, -0.209, 0.94), P3(1.26, -0.206, 1.12),
    P3(1.43, -0.233, 1.08), P3(1.67, -0.343, 0.84), P3(1.93, -0.414, 0.46),
];
// Keep UVs local even 100 km into a run. At a reset the shader has
// completed exactly 25 texture repeats and 166 sleeper intervals.
const WEATHER_PERIOD: f64 = 166. * TIE_PITCH;
const TILE: f64 = WEATHER_PERIOD / 25.;
const TRACK_BALLAST: Mat = mat("track-ballast");
fn track_stone(kit: &Surfaces) -> Mat {
    if !kit.has(TRACK_BALLAST) {
        let texture = |label: &str, anisotropy: f64, srgb: bool| {
            let file = Texture::file(&format!("materials/gravel_floor_02_{label}.jpg")).repeating();
            Some(Arc::new(Texture { anisotropy, srgb, ..file }))
        };
        let material = Material {
            map: texture("Diffuse", 8., true),
            normal_map: texture("nor_gl", 4., false),
            normal_scale: v2(0.96, 0.96),
            roughness: 0.94,
            ..Material::standard()
        };
        kit.set("track-ballast", material);
        // The bed, its stains and the shadows of the sleepers are worked
        // out in the shader of the copy with vertex colours.
        kit.edit(TRACK_BALLAST, true, |m| m.program = Some(Program("seoul-ballast")));
    }
    TRACK_BALLAST
}

fn surface_height(x: f64) -> f64 {
    for i in 10..BED_PROFILE.len() {
        let [right, y, _] = BED_PROFILE[i];
        if x > right {
            continue;
        }
        let [left, h, _] = BED_PROFILE[i - 1];
        return h + (y - h) * (x - left) / (right - left);
    }
    BED_PROFILE[BED_PROFILE.len() - 1][1]
}

/// Fragments of one sleeper interval: all, between the sleepers, and of
/// those between the rails.
const DENSE: [usize; 3] = [24, 14, 8];
const SPARSE: [usize; 3] = [9, 5, 3];

// A sparse layer of angular fragments breaks the straight edge of the
// textured shoulder. All fragments in a streamed batch share one mesh.
pub fn track_bed(b: &Batch, a: f64, z: f64, axis: Axis, player: bool, dim: f64) {
    let pale = bed_surface(b, a, z, axis, dim);
    let detail = b.course.line.train.gauge > 0.;
    if !player && !detail || a == z {
        return;
    }
    // Nearby parallel roads retain the same stone palette and rail hardware.
    // Only the number of loose fragments and viewing distance change.
    let dense = player && detail;
    let mut road = Road::new(b, a, z, axis, player);
    road.chips.reserve_exact((((z - a) / TIE_PITCH) as usize + 2) * if dense { DENSE } else { SPARSE }[0]);
    stones(b, a, z, dense, pale, dim, |s| road.stone(s, axis(s.spot.d)));
    if detail {
        road.clips.reserve_exact(sleepers(a, z).count() * 4);
        road.seats.reserve_exact(sleepers(a, z).count() * 4);
        fastenings(b, a, z, player, |f| road.fasten(f, axis(f.spot.d)));
    }
    b.append(road.finish(dense));
}
/// Several roads over the same stretch. Their loose parts differ only in
/// where they lie, so they are drawn by lot once. `R` is the position of
/// every road at one distance.
pub struct TrackBeds<'a, R> {
    batch: &'a Batch,
    a: f64,
    z: f64,
    dim: f64,
    roads: &'a dyn Fn(f64) -> R,
    parts: OnceCell<(Vec<(Stone, R)>, Vec<(Fastening, R)>)>,
}
impl<'a, R> TrackBeds<'a, R> {
    pub fn new(batch: &'a Batch, a: f64, z: f64, dim: f64, roads: &'a dyn Fn(f64) -> R) -> Self {
        Self { batch, a, z, dim, roads, parts: OnceCell::new() }
    }
    /// `track_bed(b, a, z, axis, false, dim)`, where `one` picks the axis
    /// out of all the roads.
    pub fn lay(&self, axis: Axis, one: impl Fn(&R) -> f64) {
        let Self { batch: b, a, z, dim, roads, .. } = *self;
        let pale = bed_surface(b, a, z, axis, dim);
        if b.course.line.train.gauge <= 0. || a == z {
            return;
        }
        let (loose, fixed) = self.parts.get_or_init(|| {
            let ties = ((z - a) / TIE_PITCH) as usize + 2;
            let mut loose = Vec::with_capacity(ties * SPARSE[0]);
            let mut fixed = Vec::with_capacity(ties);
            stones(b, a, z, false, pale, dim, |s| loose.push((*s, roads(s.spot.d))));
            fastenings(b, a, z, false, |f| fixed.push((*f, roads(f.spot.d))));
            (loose, fixed)
        });
        let mut road = Road::new(b, a, z, axis, false);
        road.chips.reserve_exact(loose.len());
        road.clips.reserve_exact(fixed.len() * 4);
        road.seats.reserve_exact(fixed.len() * 4);
        loose.iter().for_each(|(s, at)| road.stone(s, one(at)));
        fixed.iter().for_each(|(f, at)| road.fasten(f, one(at)));
        b.append(road.finish(false));
    }
}
/// The loose parts beside one road.
struct Road {
    player: bool,
    rail: f64,
    layer: Layer,
    chips: Vec<Instance>,
    clips: Vec<Instance>,
    seats: Vec<Instance>,
    /// Around the chips, clips and seats.
    spheres: [Sphere; 3],
}
impl Road {
    fn new(b: &Batch, a: f64, z: f64, axis: Axis, player: bool) -> Self {
        let center = b.coord((a + z) / 2., axis((a + z) / 2.), 0.);
        let layer = Layer::new(center, if player { 82. } else { 54. });
        let rail = rail_centre(b.course.line.train.gauge);
        Self { player, rail, layer, chips: vec![], clips: vec![], seats: vec![], spheres: [Sphere::default(); 3] }
    }
    /// The player's own road already has the parts there.
    fn taken(&self, position: f64) -> bool {
        !self.player && position.abs() < 2.47
    }
    fn stone(&mut self, s: &Stone, position: f64) {
        if self.taken(position) {
            return;
        }
        let mut part = s.part;
        part.columns[3] = s.spot.seen(self.layer.center, position + s.x - s.lean, s.y);
        s.reach.cover(&mut self.spheres[0], &part.columns[3]);
        self.chips.push(part);
    }
    fn fasten(&mut self, f: &Fastening, position: f64) {
        let shared = self.taken(position);
        if shared && WEB_LOOK {
            return;
        }
        for (k, [mut seat, mut clip]) in f.parts.into_iter().enumerate() {
            let centre = if k < 2 { -self.rail } else { self.rail };
            let Spot { sign, sin, cos, .. } = f.spot;
            let at = f.spot.seen(self.layer.center, position + centre * cos, centre * sign * sin);
            (seat.columns[3], clip.columns[3]) = (at, at);
            // Beside the player's road only the rails it does not have.
            if shared && ((position + centre).abs() - self.rail).abs() < 0.3 {
                continue;
            }
            let [seat_reach, clip_reach] = &f.reach[k % 2];
            clip_reach.cover(&mut self.spheres[1], &at);
            seat_reach.cover(&mut self.spheres[2], &at);
            self.seats.push(seat);
            self.clips.push(clip);
        }
    }
    fn finish(self, dense: bool) -> Model {
        let Self { mut layer, player, chips, clips, seats, spheres, .. } = self;
        layer.add(if dense { &SHAPES.crushed } else { &SHAPES.stone }, chips, spheres[0], false);
        // The thin loops disappear into the cast shoulders at a distance. Keep
        // them in the same near-field LOD as the loose stones, out of shadow maps.
        layer.add(if player { &SHAPES.spring } else { &SHAPES.distant_spring }, clips, spheres[1], false);
        layer.add(&SHAPES.seat, seats, spheres[2], true);
        layer.model
    }
}
/// The swept bed under one road. Returns how pale its stone is.
fn bed_surface(b: &Batch, a: f64, z: f64, axis: Axis, dim: f64) -> f64 {
    let origin = (a / WEATHER_PERIOD).floor() * WEATHER_PERIOD;
    let pale = pale_stone(&b.course, (a + z) / 2.);
    // The Gyeongin four-track section (vVKWyFbRGKY, 2155–2405 s) has a
    // common dusty grey-brown fill. Reserve lighter stone for the north.
    let tone = *Color::of(0xa99f92).lerp(Color::of(0xc3bfb8), pale);
    let profile = if js::truthy(pale) {
        BED_PROFILE.map(|[x, y, k]| [x, y, k * (1. + pale * (0.08 + 0.30 * smoothstep(x.abs(), 0.87, 1.31)))])
    } else {
        BED_PROFILE
    };
    b.sweep_with(
        track_stone(&b.kit),
        a,
        z,
        &profile,
        tone,
        TILE,
        1.65,
        Sweep { shift: Some(axis), lum: Some(&|_, _, _| dim), banked: true, uv_origin: origin, ..Sweep::default() },
    );
    if !WEB_LOOK && z > a {
        let bed = Bed::new(a, z, axis, *tone.clone().multiply_scalar(dim * (1. + 0.08 * pale)), origin);
        let before = b.beds.borrow().clone();
        for other in &before {
            bed.show_through(b, other);
            other.show_through(b, &bed);
        }
        b.beds.borrow_mut().push(bed);
    }
    pale
}

/// Where the ballast of one road lies.
#[derive(Clone)]
pub(super) struct Bed {
    a: f64,
    z: f64,
    /// Offsets of the road, `STEP` metres apart.
    at: Arc<[f64]>,
    tone: Color,
    origin: f64,
}
const STEP: f64 = 0.5;
/// The rails in the shading of the bed, from its axis.
const RAIL: f64 = 0.751;
impl Bed {
    fn new(a: f64, z: f64, axis: Axis, tone: Color, origin: f64) -> Self {
        let n = ((z - a) / STEP).ceil() as usize;
        Self { a, z, at: (0..=n).map(|i| axis(js::min(z, a + i as f64 * STEP))).collect(), tone, origin }
    }
    fn offset(&self, d: f64) -> f64 {
        let t = ((d - self.a) / STEP).clamp(0., (self.at.len() - 1) as f64);
        let i = (t as usize).min(self.at.len().saturating_sub(2));
        self.at[i] + (self.at[i + 1] - self.at[i]) * (t - i as f64)
    }
    /// The stretches where the ballast of `over` hides the dark stone under
    /// the rail on side `s`, which lies in a shallow trough.
    fn hidden(&self, over: &Bed, s: f64) -> Vec<[f64; 2]> {
        let (a, z) = (js::max(self.a, over.a), js::min(self.z, over.z));
        let mut out: Vec<[f64; 2]> = vec![];
        let mut d = a;
        while d < z - 0.01 {
            let e = js::min(z, d + STEP);
            let there = |d: f64| {
                let gap = self.offset(d) - over.offset(d);
                gap.abs() > 0.1 && surface_height((gap + s * RAIL).abs()) > surface_height(RAIL) - 0.012
            };
            if there(d) || there(e) {
                match out.last_mut() {
                    Some(last) if last[1] == d => last[1] = e,
                    _ => out.push([d, e]),
                }
            }
            d = e;
        }
        out
    }
    /// Two roads part at a turnout and their beds overlap. The higher stone of
    /// one then buries the trough under the inner rail of the other, and only
    /// the outer two of the four dark bands were left. Lay the buried ones on top.
    fn show_through(&self, b: &Batch, over: &Bed) {
        for s in [-1., 1.] {
            for [a, z] in self.hidden(over, s) {
                let shift = |d: f64| self.offset(d);
                let height = |d: f64, x: f64, lift: f64| {
                    let gap = self.offset(d) - over.offset(d);
                    let cant = js::sin(b.frame(d).roll) * b.layout_sign(d);
                    js::max(surface_height(x.abs()), surface_height((x + gap).abs()) + gap * cant) + lift
                };
                let band = [(-0.36, -0.008, 0.93), (-0.22, 0.004, 0.82), (-0.09, 0.009, 0.62), (0., 0.01, 0.54), (0.09, 0.009, 0.62), (0.22, 0.004, 0.82), (0.36, -0.008, 0.93)];
                b.sweep_with(
                    TRACK_BALLAST,
                    a,
                    z,
                    &band.map(|(x, lift, k)| P3(s * RAIL + x, lift, k)),
                    self.tone,
                    TILE,
                    STEP,
                    Sweep { shift: Some(&shift), height: Some(&height), banked: true, uv_origin: self.origin, u_start: 1.96815 + s * RAIL - 0.36, ..Sweep::default() },
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_rails_have_four_dark_bands() {
        // The offset grows from none to 4 m, as at a turnout.
        let open = |d: f64| 4. * smoothstep(d, 10., 110.);
        let (main, branch) = (Bed::new(0., 120., &|_| 0., Color::of(0xffffff), 0.), Bed::new(0., 120., &open, Color::of(0xffffff), 0.));
        let shown = |bed: &Bed, over: &Bed, s: f64, d: f64| {
            let gap = bed.offset(d) - over.offset(d);
            let buried = surface_height((gap + s * RAIL).abs()) > surface_height(RAIL) + 1e-9;
            !buried || bed.hidden(over, s).iter().any(|r| d >= r[0] && d <= r[1])
        };
        for i in 0..=480 {
            let d = f64::from(i) * 0.25;
            if open(d) < 0.12 {
                continue;
            }
            for s in [-1., 1.] {
                assert!(shown(&main, &branch, s, d) && shown(&branch, &main, s, d), "{d} m, 벌어진 폭 {:.2}, 쪽 {s}", open(d));
            }
        }
        // Only the inner rails are ever buried, and nothing is added once the beds part.
        let last = main.hidden(&branch, 1.).last().unwrap()[1];
        assert!(!main.hidden(&branch, 1.).is_empty() && open(last) < 2.6, "{last}");
        let far = Bed::new(0., 120., &|_| 4., Color::of(0xffffff), 0.);
        assert!([-1., 1.].iter().all(|s| main.hidden(&far, *s).is_empty() && far.hidden(&main, *s).is_empty()));
    }
    use crate::oracle::{Value, check, course};
    use crate::scene::{rail_ground::bank_surface, verge::barriers, way::track_section};

    #[test]
    fn own_materials_equal_the_web() {
        check("scene/ballast", |_, input| {
            let (c, kit) = (course(input), Surfaces::open());
            ballast(&kit);
            bank_surface(&Batch::new(&c, &kit, ""));
            for k in input["cells"].nums() {
                track_section(&c, &kit, k * 60., (k + 1.) * 60.);
            }
            let keys = input["keys"].list().iter().map(|k| mat(k.text()));
            let materials: Vec<Value> =
                keys.flat_map(|k| [(&*kit.material(k)).into(), (&*kit.vertex_material(k)).into()]).collect();
            let walls: Vec<_> = barriers(&c, 0., c.length).iter().map(|w| [w.a, w.z, w.first, w.last]).collect();
            Value::object([("walls", walls.into()), ("materials", materials.into())])
        });
    }
}
