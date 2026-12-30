//! `src/scene/ballast.ts`.
use super::guro_junction::{mate_bed, own_bed};
use super::rail_ground::{before_stairs, stairs_along};
use super::geometry::{Batch, P3, PI, ProfilePoint, Sweep, WHITE, random, tint};
use super::turnout::{Axis, rail_centre};
use crate::course::{Course, Frame};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, Material, Program, Surfaces, WEB_LOOK, mat};
use crate::seoul::map::l1::crossovers;
use crate::model::{Draw, Instance, Model, Range, Reach};
use crate::texture::Texture;
use crate::warp::Warp;
use crate::scene::rail_signals::places::rails;
pub use section::BED_TONE;
use section::*;
use heap::{HEAPS, KINDS};
use std::cell::OnceCell;
use std::sync::{Arc, LazyLock};

pub mod beside;
mod heap;
mod section;

// A common PC sleeper and spring clip, based on the Korea National Railway
// track materials gallery (https://www.kr.or.kr/sub/info.do?m=05040301).
// The mould and wear are estimates, not a survey of individual sleepers.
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
// Pale stone around Jeongok and Yeoncheon (28714, 28753). Between the two and
// where it fades into older stone south of Jeongok is an estimate.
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
    /// Around `seat`, `distant_spring` and `spring`.
    around: [Sphere; 3],
    /// Linear colours of the loose parts, which come by the thousand.
    iron: Color,
    painted: Color,
}
static SHAPES: LazyLock<Shapes> = LazyLock::new(|| {
    let [seat, distant_spring, spring] = [clip_seat(), spring(8, 3), spring(16, 5)].map(Arc::new);
    let around = [&seat, &distant_spring, &spring].map(|g| g.sphere.unwrap_or_else(|| g.bounding_sphere()));
    Shapes {
        around,
        tie: Arc::new(concrete_mould()),
        bearer: Arc::new(BoxGeometry(&[]).bound()),
        seat,
        spring,
        distant_spring,
        iron: color(0x674533),
        painted: color(0x385341),
    }
});
/// `concreteTie`.
pub fn concrete_tie() -> &'static Arc<Geometry> {
    &SHAPES.tie
}

pub fn line_one_sleeper(b: &Batch, d: f64, x: f64, extra: f64, g: f64) {
    leaning_sleeper(b, d, x, extra, g, 0., &|q| x + q);
}
/// 열차의 선로와 비스듬한 선로의 침목. `lean`은 1 m에 옆으로 가는 거리다(askew.rs). `seat`는 가운데에서 잰 거리를 배치의
/// 자리로 바꾼다.
pub fn leaning_sleeper(b: &Batch, d: f64, x: f64, extra: f64, g: f64, lean: f64, seat: &dyn Fn(f64) -> f64) {
    let (turn, long) = (-js::atan(lean), super::askew::widening(lean));
    let roll = b.frame(d).roll * b.course.layout_sign(d);
    let (sin, cos) = (js::sin(roll), js::cos(roll));
    tie_body(b, d, x, extra, turn, roll, 0.);
    // The bearer also carries the rails of the road that branches off.
    let second = (!WEB_LOOK && extra.abs() > 0.3).then_some(extra);
    for centre in std::iter::once(0.).chain(second).flat_map(|road| [road - g, road + g]) {
        let (u, v) = (seat(centre / long * cos) + 0.155 * sin, centre * sin - 0.155 * cos);
        b.box_r(Mat::RUBBER, d - lean * centre / long, u, v, 0.169, 0.012, 0.193, 0x382e26, turn, 0., roll);
    }
}
/// 여러 선로의 레일이 놓이는 침목에서 레일 하나의 발. 옆 자리와 높이이고, 높이는 놓는 배치의 레일 머리에서 잰다.
pub type RailFoot = [f64; 2];
/// 여러 선로의 레일이 놓이는 침목. 기울기는 놓는 선로의 캔트 그대로이고 `low`만큼 낮다. 받침은 레일마다 그 바로 밑에 놓는다.
///
/// `packed`이면 침목이 낮아졌거나 캔트가 다른 만큼 빈 틈을 두꺼운 받침으로 괸다. 그 꼴은 추정이다. 아니면 보통 받침이다.
pub fn shared_sleeper(b: &Batch, d: f64, x: f64, extra: f64, low: f64, feet: &[RailFoot], packed: bool) {
    /// 보통 받침의 두께와 너비의 반, 침목에 닿을 듯한 레일 밑의 가장 얇은 받침.
    const PAD: f64 = 0.012;
    const HALF: f64 = 0.0845;
    const THIN: f64 = 0.004;
    /// 이보다 가까운 두 레일은 받침 하나에 놓인다. 앞에 적힌 레일의 것이다.
    const SAME: f64 = 0.1;
    /// 레일 발의 너비의 반.
    const FOOT: f64 = 0.07;
    let roll = b.frame(d).roll * b.course.layout_sign(d);
    tie_body(b, d, x, extra, 0., roll, low);
    let (left, right) = (x + js::min(extra, 0.) - 1.235, x + js::max(extra, 0.) + 1.235);
    let slope = js::sin(roll) / js::cos(roll);
    // 자리, 받침의 밑면과 윗면.
    let mut pads: Vec<[f64; 3]> = vec![];
    for &[at, foot] in feet {
        // 침목 끝에 발만 걸친 레일도 걸친 만큼 받친다.
        if at + FOOT <= left || at - FOOT >= right || pads.iter().any(|p| js::abs(p[0] - at) < SAME) {
            continue;
        }
        let under = (at - x) * slope - 0.161 - low;
        pads.push([at, under, if packed { js::max(under + THIN, foot) } else { under + PAD }]);
    }
    for &[at, under, top] in &pads {
        // 0.1~0.15 m 옆의 낮거나 같은 레일의 발은 덮지 않는다.
        let (mut lo, mut hi) = (js::max(left, at - HALF), js::min(right, at + HALF));
        for p in pads.iter().filter(|p| p[2] <= top + 1e-4) {
            if p[0] < at {
                lo = js::max(lo, p[0] + FOOT);
            } else if p[0] > at {
                hi = js::min(hi, p[0] - FOOT);
            }
        }
        if hi - lo < 0.005 {
            continue;
        }
        let middle = (lo + hi) / 2.;
        b.box_r(Mat::RUBBER, d, middle, (under + top) / 2. + (middle - at) * slope, hi - lo, top - under, 0.193, 0x382e26, 0., 0., roll);
    }
}
/// 침목의 몸통. `low`만큼 낮게 놓는다.
fn tie_body(b: &Batch, d: f64, x: f64, extra: f64, turn: f64, roll: f64, low: f64) {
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
        extra * 0.5 * sin - 0.251 * cos - low,
        2.47 + extra.abs(),
        0.18,
        0.26,
        concrete,
        turn + if flip { PI } else { 0. },
        0.,
        if flip { -roll } else { roll },
    );
}

/// A place along the line from which the parts beside each road are measured.
/// Worked out once for all the roads of a fan.
#[derive(Clone, Copy)]
struct Spot {
    d: f64,
    at: [f64; 3],
    /// `Frame::dx` and `dz`.
    along: [f64; 2],
    warp: Warp,
    sign: f64,
    sin: f64,
    cos: f64,
    /// 침목을 제 선로에 직각으로 놓는 비스듬한 선로가 1 m에 옆으로 가는 거리. 아니면 0이다.
    lean: f64,
}
impl Spot {
    fn new(b: &Batch, d: f64, p: &Frame, roll: f64) -> Self {
        let (sin, cos) = if roll == 0. { (roll, 1.) } else { js::sin_cos(roll) };
        Self { d, at: [p.x, p.y, p.z], along: [p.dx, p.dz], warp: p.warp, sign: b.course.layout_sign(d), sin, cos, lean: 0. }
    }
    /// 배치의 `x`에서 땅 위로 `q`만큼 떨어진 자리, 배치의 좌표로.
    fn beside(&self, x: f64, q: f64) -> f64 {
        self.warp.flat(self.warp.onto(x * self.sign) + q * self.sign) * self.sign
    }
    /// `Batch::coord` seen from `center`.
    fn seen(&self, center: Vector3, x: f64, y: f64) -> [f32; 3] {
        let x = self.warp.onto(x * self.sign);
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
/// 침목 한 칸의 돌무더기 하나. 자리는 선로마다 다르다.
#[derive(Clone, Copy)]
struct Heap {
    spot: Spot,
    /// 침목의 번호.
    i: i64,
    color: Color,
    flip: bool,
}
fn heaps(b: &Batch, a: f64, z: f64, tone: Color, mut each: impl FnMut(&Heap)) {
    for i in (a / TIE_PITCH - 0.5).ceil() as i64..(z / TIE_PITCH - 0.5).ceil() as i64 {
        let d = (i as f64 + 0.5) * TIE_PITCH;
        let seed = random(js::imul(i as i32, 3176891) as f64);
        let light = 0.98 + 0.04 * seed.next();
        let p = b.frame(d);
        let spot = Spot::new(b, d, &p, p.roll * b.course.layout_sign(d));
        each(&Heap { spot, i, color: *tone.clone().multiply_scalar(light * (1. - 0.16 * stopped(&b.course, d))), flip: seed.next() < 0.5 });
    }
}
impl Heap {
    /// `side`가 1이면 모형의 x가 선로의 오른쪽, -1이면 왼쪽을 본다.
    fn placed(&self, center: Vector3, position: f64, side: f64, width: f64) -> Instance {
        let Spot { sign, sin, cos, along: [dx, dz], lean, .. } = self.spot;
        // 그 선로의 오른쪽. 비스듬한 선로에서는 침목과 함께 돈다.
        let long = super::askew::widening(lean);
        let [u, v] = [(-dz * sign - lean * dx) / long, (dx * sign - lean * dz) / long];
        let across = v3(u * cos * side, sin * side, v * cos * side);
        let up = v3(-u * sin, cos, -v * sin);
        let along = *v3(0., 0., 0.).cross_vectors(across, up);
        let column = |v: Vector3| [v.x as f32, v.y as f32, v.z as f32];
        let mut out = Instance::new(&Matrix4::new(), self.color.to_array());
        // 가로축의 원점을 침목 끝에 둔다. 세로 간격과 마루의 높이는 바꾸지 않는다.
        let mut at = self.spot.seen(center, position, 0.);
        let mut cross = column(across);
        for i in 0..3 {
            at[i] += cross[i] * ((1. - width) * TOE_START) as f32;
            cross[i] *= width as f32;
        }
        out.columns = [cross, column(up), column(along), at];
        out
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
    /// 발치의 돌까지 포함한 구가 감쇠 끝을 벗어난 뒤에야 묶음을 뺀다.
    /// 칸이 띄엄띄엄 있거나 선로가 휜 곳에서도 앞쪽 칸이 먼저 사라지지 않는다.
    fn heap(&mut self, shape: &Arc<Geometry>, instances: Vec<Instance>) {
        if instances.is_empty() {
            return;
        }
        let draw = Draw::instanced(shape, HEAP, instances);
        let sphere = draw.sphere.unwrap();
        let center = *sphere.center.clone().add(self.center);
        let range = Range { center, near: 0., far: GRAIN_END + sphere.radius, hysteresis: 0. };
        self.model.push(Draw { node: 1, vertex_colors: true, receive_shadow: true, range: Some(range), ..draw });
    }
}

/// 돌무더기. 걷는 사람은 이것이 아니라 밑의 바닥을 밟는다.
pub(super) const HEAP: Mat = mat("ballast-heap");
/// 낱돌은 같은 바닥의 무늬와 법선 지도를 공유한다. 정점 색을 쓰는 사본에만 낱돌 프로그램을 붙인다.
fn heap_stone(kit: &Surfaces) -> Mat {
    if !kit.has(HEAP) {
        kit.set("ballast-heap", kit.material(track_stone(kit)).plain_copy());
        kit.edit(HEAP, true, |m| {
            // 세 면은 모두 윗면이다. 뒤집힌 아랫면에 한 번 더 그늘이 지지 않게 한다.
            m.side = crate::material::Side::Front;
            m.program = Some(Program("seoul-ballast-grain"));
        });
    }
    HEAP
}

/// 달리는 중에도 다시 만들지 않고 낱돌 전용 재질만 숨긴다. 바닥과 체결구는 손대지 않는다.
pub(super) fn show_grains(kit: &Surfaces, on: bool) {
    let key = heap_stone(kit);
    if kit.vertex_material(key).visible != on {
        kit.edit(key, true, |m| m.visible = on);
    }
}

pub(super) const BALLAST: Mat = mat("ballast");
/// 선로 사이와 구내의 넓은 자갈 바닥. 본선과 같은 사진을 쓴다. 부르는 쪽은 무늬 한 장을 1.5~1.8 m로 깔므로
/// 사진을 늘려 돌의 크기를 맞춘다. 3/8이라야 무늬를 마흔 장마다 새로 세는 곳에서 이어진다.
pub fn ballast(kit: &Surfaces) -> Mat {
    if !kit.has(BALLAST) {
        lay(kit, Color::of(BED_TONE));
    }
    BALLAST
}
/// 넓은 자갈 바닥을 그 노선의 돌 색으로 만든다. 장면을 열 때 한 번 부른다.
pub(super) fn ballast_of(kit: &Surfaces, c: &Course) {
    lay(kit, line_tone(c));
    // 구간을 만드는 여러 스레드가 나중에 재질을 등록하며 설정을 덮지 않도록 한다.
    heap_stone(kit);
}
fn lay(kit: &Surfaces, tone: Color) {
    let wide = |t: Option<Arc<Texture>>| t.map(|t| Arc::new(Texture { repeat: v2(0.375, 0.375), ..t.copy() }));
    let stone = gravel();
    // 부르는 쪽이 준 색을 덜어 내고 본선의 색을 입힌다.
    let (asked, want) = (Color::of(FLOOR_ASKED), tone);
    let color = Color { r: want.r / asked.r * FLOOR, g: want.g / asked.g * FLOOR, b: want.b / asked.b * FLOOR };
    kit.set("ballast", Material { map: wide(stone.map.clone()), normal_map: wide(stone.normal_map.clone()), color, ..stone });
    crevices(kit, BALLAST, "seoul-floor-ballast");
}

/// 돌 틈의 그늘을 셰이더에서 넣는다. 정점의 색을 쓰는 사본은 셰이더를 물려받지 않아 따로 고친다.
fn crevices(kit: &Surfaces, key: Mat, program: &'static str) {
    for vertex in [false, true] {
        kit.edit(key, vertex, |m| m.program = Some(Program(program)));
    }
}

/// 본선의 어깨와 둑 윗면의 자갈과 그 색. 바탕 그림 `stone`은 붉은 갈색이라, 회색 노반의 양옆에 갈색 띠가
/// 놓인 것처럼 보였다. 여주역 앞의 사진 60997과 60999에서는 어깨가 노반과 같은 돌이다.
pub fn shoulder_stone(kit: &Surfaces, before: u32) -> (Mat, u32) {
    if WEB_LOOK {
        return (Mat::STONE, before);
    }
    if !kit.has(SHOULDER) {
        kit.set("rail-shoulder", kit.material(ballast(kit)).plain_copy());
        crevices(kit, SHOULDER, "seoul-shoulder-ballast");
    }
    (SHOULDER, 0xb9b2a4)
}
/// 구내의 바닥과 재질을 나눈다. 굴 어귀를 비우는 곳과 시험이 둑의 흙을 재질로 가려내기 때문이다.
pub const SHOULDER: Mat = mat("rail-shoulder");
/// 옆 선로의 둑(`siding_slopes.rs`). 돌은 옆 선로의 노반과 같다.
pub const SLOPE: Mat = mat("yard-slope");
pub fn slope_stone(kit: &Surfaces) -> Mat {
    if !kit.has(SLOPE) {
        kit.set("yard-slope", gravel().with_program(Program("seoul-yard-ballast"), vec![]));
    }
    SLOPE
}
/// 비와 눈이 덮는 몫. `weather.rs`의 표와 같은 차례다.
pub const COVER: [(Mat, bool, f64, [f64; 2]); 3] = [(SHOULDER, true, 0.79, [1., 1.]), (SLOPE, false, 0.8, [1., 1.]), (HEAP, true, 0.81, [1., 1.])];

/// 옆 선로의 노반. 선로를 따라 늘인 상자다. 본선과 같은 자갈 사진을 지도의 미터로 깔아, 돌의
/// 크기가 본선과 같고 상자가 맞닿는 곳에서 무늬가 끊기지 않는다.
pub fn yard_stone(kit: &Surfaces) -> Mat {
    const YARD: Mat = mat("yard-ballast");
    if !kit.has(YARD) {
        kit.set("yard-ballast", gravel().with_program(Program("seoul-yard-ballast"), vec![]));
    }
    YARD
}

/// 선로 한쪽의 어깨. 옆 선로가 가까우면 둔덕을 눕혀 긴 침목과 그 레일을 덮지 않고, 나란한 두 선로 사이는 메운다.
#[derive(Clone)]
struct Shoulder {
    a: f64,
    step: f64,
    /// 둔덕이 선 몫.
    share: Vec<f64>,
    form: Form,
    /// 이어지지 않을 때의 꼴.
    alone: Form,
    /// 다리나 고가 위.
    high: bool,
    /// 옆 선로가 배치보다 가까이 놓여 두 침목 끝 사이를 메우는 몫과, 땅에서 잰 두 선로의 사이. 그런 데가 없으면 비어 있다.
    fill: Vec<f64>,
    gap: Vec<f64>,
}
impl Shoulder {
    /// 왼쪽과 오른쪽.
    fn both(b: &Batch, a: f64, z: f64, axis: Axis) -> [Self; 2] {
        let c = &*b.course;
        let n = js::max(1., js::ceil((z - a) / 2.5));
        let step = (z - a) / n;
        // 왼쪽과 오른쪽 선로까지 땅에서 잰 거리와 배치의 거리.
        let gaps: Vec<[[f64; 2]; 2]> = (0..=n as usize)
            .map(|i| {
                let d = a + i as f64 * step;
                // 배치의 자리를 선로마다의 중심선으로 옮긴 뒤 땅 위의 간격을 잰다.
                let (frame, sign) = (c.frame(d), c.layout_sign(d));
                let ground = |x: f64| frame.onto(x * sign) * sign;
                let own = ground(axis(d));
                let mut out = [[f64::INFINITY; 2]; 2];
                // 구일의 고가 밑을 지나는 선로는 어깨에 닿지 않는다.
                // `rails`의 급행은 승강장 옆에서 그려진 자리와 1 m쯤 다르므로, 가장 가까운 선로의 높이를 읽는다.
                let roads = crate::scene::guil::guil_limits(c).filter(|g| (g.a..g.b).contains(&d)).and_then(|_| crate::scene::guil::gyeongin_axes(c, d));
                let level = |x: f64| roads.and_then(|r| r.into_iter().min_by(|p, q| (p.x - x).abs().total_cmp(&(q.x - x).abs()))).map_or(0., |q| q.y);
                let height = level(axis(d));
                // 남영 북쪽에서 본선을 건너는 배경 선로. 본선의 어깨가 그 침목을 덮지 않는다. 0.3 m 안은 지도가 어긋난 같은 선로다.
                let across = crate::seoul::map::l1::roads_across_the_mains(c, d).into_iter();
                let across = across.filter(|x| (0.3..BESIDE_TIES[1]).contains(&(ground(*x) - own).abs()));
                for x in rails(c, d).into_iter().chain(across) {
                    let gap = ground(x) - own;
                    if gap.abs() > 0.05 && (level(x) - height).abs() < 1. {
                        let side = (gap > 0.) as usize;
                        if gap.abs() < out[side][0] {
                            out[side] = [gap.abs(), (x - axis(d)).abs()];
                        }
                    }
                }
                out
            })
            .collect();
        // 2호선의 고가는 자갈이 양쪽 벽의 턱 사이에 갇혀 낮게 이어진다(신대방 26143, 구로디지털단지 27415, 27439).
        let alone = if c.tunnel((a + z) / 2.) || c.line.code.starts_with("K2") { Form::Flat } else { Form::Mound };
        // 맞은편 선로가 다른 높이로 지나면 메우지 않는다.
        let level = [a, z].iter().all(|d| c.beside(*d).abs() < 0.05);
        // 건넘선의 옆 선로는 이 자갈을 이웃으로 보지 않아 제 자갈을 이어 주지 않는다. 이어진 단면의 끝이 옆 침목의 끝에 닿지 않을 만큼
        // 벌어져야 잇는다. 두정에서 3.76 m 떨어진 하행의 침목 끝을 9 mm 덮었다.
        let middle = (a + z) / 2.;
        let crossing = !WEB_LOOK && crossovers(c, middle).into_iter().flatten().any(|y| (y - axis(middle)).abs() < 1e-6);
        let least = if crossing { JOINED + TOE_START } else { BESIDE_TIES[1] };
        [0, 1].map(|side| {
            let share = |g: f64| smoothstep(g, BESIDE_TIES[0], BESIDE_TIES[1]);
            let fill = |g: f64| smoothstep(g, SEAM[0], SEAM[1]) * (1. - share(g));
            // 배치대로 놓인 곳의 단면은 그대로 둔다.
            let squeezed = !WEB_LOOK && gaps.iter().any(|g| fill(g[side][0]) > 0. && g[side][1] > g[side][0] + 0.05);
            let every = |f: &dyn Fn(f64) -> f64| if squeezed { gaps.iter().map(|g| f(g[side][0])).collect() } else { vec![] };
            Self {
                a,
                step,
                share: gaps.iter().map(|g| share(g[side][0])).collect(),
                form: if level && gaps.iter().all(|g| g[side][0] > least && g[side][0] < PAIR) { Form::Joined } else { alone },
                alone,
                high: c.frame((a + z) / 2.).y - c.surface_level((a + z) / 2.) > HIGH,
                fill: every(&fill),
                gap: every(&|g| js::min(g, PAIR)),
            }
        })
    }
    fn at(&self, d: f64) -> f64 {
        self.read(&self.share, d)
    }
    fn read(&self, list: &[f64], d: f64) -> f64 {
        let t = ((d - self.a) / self.step).clamp(0., (list.len() - 1) as f64);
        let i = (t as usize).min(list.len() - 2);
        list[i] + (list[i + 1] - list[i]) * (t - i as f64)
    }
    /// 선로에서 배치로 `x` 떨어진 절점이 땅에서 `there`에 놓일 때, 단면을 읽을 자리와 거기서 더 낮출 높이. `tilt`는 바깥으로 1 m에
    /// 캔트로 오르는 높이다.
    ///
    /// 분기 앞에서 배치가 땅보다 넓게 벌어져 있으면 두 침목 끝 사이가 눌린다. 평내호평에서는 배치의 3.9 m가 2.6 m로 줄어, 0.8 m에 걸쳐
    /// 내려가는 두 비탈이 몇 cm 안에 떨어져 좁고 깊은 틈이 남았다. 거기서는 땅에서 잰 자리의 높이를 읽는다.
    fn squeezed(&self, d: f64, x: f64, there: f64, tilt: f64) -> [f64; 2] {
        if self.fill.is_empty() || there >= x {
            return [x, 0.];
        }
        let (fill, gap) = (self.read(&self.fill, d), self.read(&self.gap, d));
        let e = x + (there - x) * fill;
        // 캔트로 바깥이 높으면 옆 선로의 침목은 이 선로의 면보다 그만큼 낮다. 제 침목을 벗어나면서 낮은 면으로 내려가야 그 침목을 덮지
        // 않는다. 반대쪽에서는 옆 선로의 자갈이 이 선로의 면으로 내려온다. 메우기 시작하는 데서는 높이보다 먼저 내린다.
        [e, (x - e) * tilt + js::min(1., 3. * fill) * js::max(0., gap * tilt)]
    }

    /// 분기에서 둔덕을 눕힌 구간에는 마루의 그늘을 그리지 않는다.
    fn relief(&self) -> f64 {
        if self.form == Form::Mound {
            self.share.iter().copied().fold(1., f64::min)
        } else {
            0.
        }
    }

    /// 도원 25512·양수 20088의 바깥 어깨는 덮개처럼 반듯하게 끝나지 않는다.
    /// 거리와 쪽으로 폭을 정해 묶음 끝이나 낱돌의 거리 단계가 바뀌어도 이어진다.
    /// 마루의 이동은 좌우 약 25 mm 이내로 추정했다. 높이와 제한된 폭은 유지한다.
    fn open_width(&self, d: f64, side: f64, clipped: bool) -> Option<f64> {
        if clipped || self.high || self.form != Form::Mound || self.at(d) < 1. {
            return None;
        }
        Some(1. + 0.056 * js::sin(d * 0.67 + side * 1.2) + 0.026 * js::sin(d * 1.71 - side * 0.73))
    }
}
/// 한 선로의 자갈이 넘지 말아야 할 옆 선로와 긴 침목의 윗면.
///
/// 긴 침목은 놓는 선로의 캔트로 통째로 기울고, 거기 함께 놓인 선로의 자갈은 제 레일의 높이에 놓인다. 캔트가 있는 곳에서 두 면은
/// 벌어진 만큼 어긋나, 병점 남쪽과 천안에서 자갈이 긴 침목의 낮은 쪽을 6 cm까지 덮었다.
#[derive(Clone)]
struct Under {
    /// 첫 침목의 번호와, 침목 자리마다 이 선로의 자갈에 닿는 침목들.
    first: i64,
    ties: Vec<Vec<super::way::TieTop>>,
}
impl Under {
    /// 바닥의 단면 사이. 이 안에 있는 침목은 모두 본다.
    const REACH: f64 = 1.65;
    /// 자갈을 침목 윗면보다 낮추는 깊이. `Bed::show_through`의 띠가 바닥보다 1 cm 높다.
    const BELOW: f64 = 0.014;
    /// 이만큼 안에 모인 두 선로는 침목 하나에 놓인다. `way.rs`의 `SAME_ROAD`와 같다.
    const MERGED: f64 = 0.02;
    fn new(b: &Batch, a: f64, z: f64, axis: Axis) -> Self {
        let (first, last) = (((a - Self::REACH) / TIE_PITCH).floor() as i64, ((z + Self::REACH) / TIE_PITCH).ceil() as i64);
        let ties = (first..=last).map(|i| {
            let d = i as f64 * TIE_PITCH;
            let own = axis(js::max(a, js::min(z, d)));
            let mut ties = super::way::tie_tops(b, d).to_vec();
            // 분기의 끝에서 두 선로가 거의 한자리에 모이면 침목은 앞의 선로만 놓는다. 그 침목은 캔트로 기울었는데 `Batch::raised`로 그리는
            // 뒤 선로의 자갈은 평평해, 수원에서 침목의 낮은 끝을 3 cm까지 덮었다.
            let borrowed = |t: &super::way::TieTop| {
                let at = js::max(a, js::min(z, d));
                let p = b.frame(at);
                let cant = js::sin(p.roll * b.course.layout_sign(at));
                (t.level - (p.y - b.course.frame(at).y)).abs() < 0.06 && (t.slope - cant).abs() > 1e-4
            };
            ties.retain(|t| {
                let [lo, hi] = t.ends();
                // 제 침목 하나에 놓인 곳은 단면이 이미 맞다. 나란한 보통 복선의 침목 끝도 건드리지 않는다.
                // 건넘선을 받치느라 낮춘 침목은 제 선로와 옆 선로의 자갈이 모두 본다.
                let single = t.long.abs() < 0.001 && t.low.abs() < 1e-4;
                let apart = (t.start - own).abs();
                let merged = !WEB_LOOK && single && apart > 1e-6 && apart <= Self::MERGED && borrowed(t);
                (merged || !(single && (apart < 0.3 || apart > BESIDE_TIES[0]))) && lo < own + JOINED && hi > own - JOINED
            });
            ties
        });
        Self { first, ties: ties.collect() }
    }
    /// 선로의 자리가 `own`인 곳에서, 그 가운데에서 `x`만큼 옆의 단면이 넘지 않을 높이. 침목이 없으면 무한대다.
    fn limit(&self, b: &Batch, d: f64, own: f64, x: f64) -> f64 {
        self.lowest(b, d, own, x, false)
    }
    /// `limit`과 같다. `shoulder`이면 제 선로만 받치는 낮춘 침목을 빼고 본다. 그 침목은 제 자갈을 침목의 끝까지만 낮추므로,
    /// 바깥의 둔덕과 거기 놓이는 돌은 그대로다.
    fn lowest(&self, b: &Batch, d: f64, own: f64, x: f64, shoulder: bool) -> f64 {
        /// 단면의 이웃한 두 절점 사이. 침목 끝을 넘어 이만큼까지 낮춘다.
        const KNOT: f64 = 0.4;
        /// 제 침목의 끝(1.235 m)에 있는 절점까지.
        const TIP: f64 = 0.01;
        /// 이보다 다른 높이의 침목은 이 자갈에 닿지 않는다.
        const APART: f64 = 0.1;
        let at = |d: f64| d / TIE_PITCH - self.first as f64;
        let from = js::max(0., at(d - Self::REACH).ceil()) as usize;
        let to = js::max(0., at(d + Self::REACH).floor() + 1.) as usize;
        let near = self.ties.get(from..to.min(self.ties.len())).unwrap_or(&[]);
        if near.iter().all(Vec::is_empty) {
            return f64::INFINITY;
        }
        let frame = b.frame(d);
        let (level, cant) = (frame.y - b.course.frame(d).y, js::sin(frame.roll * b.course.layout_sign(d)));
        let over = near.iter().flatten().filter(|t| {
            let [lo, hi] = t.ends();
            let apart = (t.start - own).abs();
            let single = t.long.abs() < 0.001 && apart < 0.3;
            // 조금 비켜 놓인 침목도 끝의 절점까지는 듣는다.
            let past = if single { TIP + js::min(apart, Self::MERGED) } else { KNOT };
            !(single && shoulder) && (lo - past..hi + past).contains(&(own + x)) && (t.level - level).abs() < APART
        });
        let tops = over.map(|t| t.level - level + t.at(own + x));
        tops.fold(f64::INFINITY, f64::min) - x * cant - Self::BELOW
    }
}
/// 열차가 서는 자리인 몫. 기름과 쇳가루로 어둡다. 얼마나 어두운지는 추정이다.
fn stopped(c: &Course, d: f64) -> f64 {
    if c.stations.is_empty() {
        return 0.;
    }
    let st = c.nearest(d);
    1. - smoothstep((d - st.d).abs(), js::max(0., st.half - 12.), st.half + 25.)
}
/// 노선의 돌. 1호선과 3호선은 회색에 붉은 갈색이 섞이고(52853, 52898, 55385), 경춘선은 푸른 기가 도는 회색이다(18913).
/// 경의중앙선은 백마(52876)에서, 2호선은 용답(26597)에서 갈색 기가 적은 회색이다.
/// 경강선은 여주역의 사진(27565, 60997, 60999)에서 회백색이다. 나머지 노선은 1호선과 같게 본 추정이다.
fn line_tone(c: &Course) -> Color {
    Color::of(match c.line.code.get(..2).unwrap_or("") {
                "Kf" | "Kc" => GREY,
        "K2" => DARK_GREY,
        "Kh" => WHITISH,
        _ => BROWNISH,
    })
}
// Keep UVs local even 100 km into a run. At a reset the shader has
// completed exactly 25 texture repeats and 166 sleeper intervals.
const WEATHER_PERIOD: f64 = 166. * TIE_PITCH;
const TILE: f64 = WEATHER_PERIOD / 25.;
const TRACK_BALLAST: Mat = mat("track-ballast");
/// 본선의 자갈 사진. 한 장이 `TILE`만 한 땅이다.
fn gravel() -> Material {
    let texture = |label: &str, anisotropy: f64, srgb: bool| {
        let file = Texture::file(&format!("materials/gravel_floor_02_{label}.jpg")).repeating();
        Some(Arc::new(Texture { anisotropy, srgb, ..file }))
    };
    Material {
        map: texture("Diffuse", 8., true),
        normal_map: texture("nor_gl", 4., false),
        normal_scale: v2(0.96, 0.96),
        roughness: 0.94,
        ..Material::standard()
    }
}
fn track_stone(kit: &Surfaces) -> Mat {
    if !kit.has(TRACK_BALLAST) {
        kit.set("track-ballast", gravel());
        // The bed, its stains and the shadows of the sleepers are worked
        // out in the shader of the copy with vertex colours.
        kit.edit(TRACK_BALLAST, true, |m| m.program = Some(Program("seoul-ballast")));
    }
    TRACK_BALLAST
}

// A single set of instanced stones follows the swept bed on both tracks.
pub fn track_bed(b: &Batch, a: f64, z: f64, axis: Axis, player: bool, dim: f64) {
    let ground = bed_surface(b, a, z, axis, dim, if player { own_bed(&b.course, a, z) } else { mate_bed(&b.course, a, z, axis) }, None);
    let detail = b.course.line.train.gauge > 0.;
    if !player && !detail || a == z {
        return;
    }
    let mut road = Road::new(b, a, z, axis, player, &ground);
    heaps(b, a, z, ground.stone, |h| road.heap(b, h, axis(h.spot.d)));
    if detail {
        road.clips.reserve_exact(sleepers(a, z).count() * 4);
        road.seats.reserve_exact(sleepers(a, z).count() * 4);
        fastenings(b, a, z, player, |f| road.fasten(f, axis(f.spot.d), false));
    }
    b.append(road.finish(b));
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
    parts: OnceCell<(Vec<(Heap, R)>, Vec<(Fastening, R)>)>,
}
impl<'a, R> TrackBeds<'a, R> {
    pub fn new(batch: &'a Batch, a: f64, z: f64, dim: f64, roads: &'a dyn Fn(f64) -> R) -> Self {
        Self { batch, a, z, dim, roads, parts: OnceCell::new() }
    }
    /// `track_bed(b, a, z, axis, false, dim)`, where `one` picks the axis
    /// out of all the roads.
    pub fn lay(&self, axis: Axis, one: impl Fn(&R) -> f64) {
        self.lay_with(axis, one, false, false);
    }
    /// `lay`와 같지만 체결구를 땅에서 잰 궤간에 놓는다. 레일을 `askew::rail`로 놓는 선로에 쓴다.
    pub fn lay_true(&self, axis: Axis, one: impl Fn(&R) -> f64) {
        self.lay_with(axis, one, true, false);
    }
    /// 침목을 `askew::sleeper`나 `askew::true_sleeper`로 제 선로에 직각으로 놓는 선로의 자갈. 침목 밑의 그늘과 침목 사이의 돌,
    /// 체결구가 침목과 함께 돌고, 자갈의 너비와 레일 밑의 녹은 그 선로에 직각으로 잰 것이 된다. 다른 선로의 긴 침목에 놓이는 곳에는 쓰지
    /// 않는다. `on_ground`는 `lay_true`처럼 체결구를 땅에서 잰 궤간에 놓는가이다.
    pub fn lay_askew(&self, axis: Axis, one: impl Fn(&R) -> f64, on_ground: bool) {
        self.lay_with(axis, one, on_ground, true);
    }
    fn lay_with(&self, axis: Axis, one: impl Fn(&R) -> f64, on_ground: bool, leaning: bool) {
        let Self { batch: b, a, z, dim, roads, .. } = *self;
        let laid = |d: f64| super::askew::on_ground(b, axis, d);
        let lean = |d: f64| if leaning { super::askew::lean(&laid, a, z, d) } else { 0. };
        let ground = bed_surface(b, a, z, axis, dim, None, if leaning { Some(&lean) } else { None });
        if b.course.line.train.gauge <= 0. || a == z {
            return;
        }
        let (loose, fixed) = self.parts.get_or_init(|| {
            let ties = ((z - a) / TIE_PITCH) as usize + 2;
            let mut loose = Vec::with_capacity(ties);
            let mut fixed = Vec::with_capacity(ties);
            heaps(b, a, z, ground.stone, |h| loose.push((*h, roads(h.spot.d))));
            fastenings(b, a, z, false, |f| fixed.push((*f, roads(f.spot.d))));
            (loose, fixed)
        });
        let mut road = Road::new(b, a, z, axis, false, &ground);
        road.clips.reserve_exact(fixed.len() * 4);
        road.seats.reserve_exact(fixed.len() * 4);
        let turned = |spot: &Spot| Spot { lean: lean(spot.d), ..*spot };
        loose.iter().for_each(|(h, at)| road.heap(b, &Heap { spot: turned(&h.spot), ..*h }, one(at)));
        fixed.iter().for_each(|(f, at)| road.fasten(&Fastening { spot: turned(&f.spot), ..*f }, one(at), on_ground));
        b.append(road.finish(b));
    }
}
/// 놓기 전의 `part`를 위에서 보아 돌린다. `Batch::place_r`의 `ry`와 같은 쪽이고, 도는 각의 cos과 sin을 받는다.
fn turn_about(part: &mut Instance, cos: f64, sin: f64) {
    for column in &mut part.columns[..3] {
        let [x, y, z] = column.map(f64::from);
        *column = [(x * cos + z * sin) as f32, y as f32, (z * cos - x * sin) as f32];
    }
}
/// The loose parts beside one road.
struct Road {
    player: bool,
    /// 덮개 계단의 가까이를 지나는가.
    by_stairs: bool,
    rail: f64,
    layer: Layer,
    /// 침목 사이의 무더기, 왼쪽과 오른쪽 어깨의 무더기.
    cribs: Vec<(Heap, f64)>,
    sides: [Vec<(Heap, f64)>; 2],
    shoulders: [Shoulder; 2],
    /// 자갈이 닿을 수 있는 폭.
    reach: Option<[f64; 2]>,
    under: Option<Arc<Under>>,
    clips: Vec<Instance>,
    seats: Vec<Instance>,
    /// Around the clips and seats.
    spheres: [Sphere; 2],
}
impl Road {
    fn new(b: &Batch, a: f64, z: f64, axis: Axis, player: bool, ground: &Ground) -> Self {
        let center = b.coord((a + z) / 2., axis((a + z) / 2.), 0.);
        let layer = Layer::new(center, if player { 82. } else { 54. });
        let rail = rail_centre(b.course.line.train.gauge);
        Self {
            player,
            by_stairs: ground.by_stairs,
            rail,
            layer,
            cribs: vec![],
            sides: [vec![], vec![]],
            shoulders: ground.shoulders.clone(),
            reach: ground.reach,
            under: ground.under.clone(),
            clips: vec![],
            seats: vec![],
            spheres: [Sphere::default(); 2],
        }
    }
    /// The player's own road already has the parts there.
    fn taken(&self, position: f64) -> bool {
        !self.player && position.abs() < 2.47
    }
    fn heap(&mut self, b: &Batch, h: &Heap, position: f64) {
        if self.taken(position) {
            return;
        }
        // 바닥을 긴 침목 밑으로 낮춘 곳에서는 돌도 따라 내린다.
        let (mut h, mut beside) = (*h, *h);
        if let Some(under) = &self.under {
            let sunk = |shoulder: bool| {
                let deep = [-1.24, -0.75, 0., 0.75, 1.24].map(|x: f64| surface_height(x.abs()) - under.lowest(b, h.spot.d, position, x, shoulder));
                js::max(0., js::max_of(deep))
            };
            let [crib, shoulder] = [sunk(false), sunk(true)];
            h.spot.at[1] -= crib;
            beside.spot.at[1] -= shoulder;
        }
        let h = &h;
        self.cribs.push((*h, position));
        for side in 0..2 {
            // 벽이나 낮은 옆 선로 앞에서 잘리는 어깨에는 돌을 놓지 않는다.
            let room = self.reach.is_none_or(|r| r[side] > 2.05);
            // 계단 앞의 담에서 잘리는 어깨도 그렇다.
            let out = [-1., 1.][side];
            let room = room && !(self.by_stairs && before_stairs(&b.course, h.spot.d, out, position + out * SLOPE_TOP) < 2.12 - SLOPE_TOP);
            if room && self.shoulders[side].at(h.spot.d) > 0.9 {
                self.sides[side].push((beside, position));
            }
        }
    }
    fn fasten(&mut self, f: &Fastening, position: f64, on_ground: bool) {
        let shared = self.taken(position);
        if shared && WEB_LOOK {
            return;
        }
        for (k, [mut seat, mut clip]) in f.parts.into_iter().enumerate() {
            let centre = if k < 2 { -self.rail } else { self.rail };
            let Spot { sign, sin, cos, lean, along: [dx, dz], .. } = f.spot;
            // 비스듬한 침목에서는 한쪽 레일이 앞에, 다른 쪽이 뒤에 있다. 자리는 `leaning_sleeper`의 받침과 같다.
            let long = super::askew::widening(lean);
            let q = centre / long * cos;
            let across = if on_ground { f.spot.beside(position, q) } else { position + q };
            let mut at = f.spot.seen(self.layer.center, across, centre * sign * sin);
            let mut reach = f.reach[k % 2];
            if lean != 0. {
                let ahead = -lean * centre / long;
                (at[0], at[2]) = (at[0] + (dx * ahead) as f32, at[2] + (dz * ahead) as f32);
                for part in [&mut seat, &mut clip] {
                    turn_about(part, 1. / long, -lean * sign / long);
                }
                reach = [Reach::new(SHAPES.around[0], &seat), Reach::new(SHAPES.around[1 + self.player as usize], &clip)];
            }
            (seat.columns[3], clip.columns[3]) = (at, at);
            // Beside the player's road only the rails it does not have.
            if shared && ((position + centre).abs() - self.rail).abs() < 0.3 {
                continue;
            }
            let [seat_reach, clip_reach] = &reach;
            clip_reach.cover(&mut self.spheres[0], &at);
            seat_reach.cover(&mut self.spheres[1], &at);
            self.seats.push(seat);
            self.clips.push(clip);
        }
    }
    fn finish(self, b: &Batch) -> Model {
        let Self { mut layer, player, cribs, sides, shoulders, reach, clips, seats, spheres, .. } = self;
        heap_stone(&b.kit);
        let shape = |heaps: &'static heap::Heaps, side: usize| match shoulders[side].form {
            Form::Mound if shoulders[side].high => &heaps.held,
            Form::Mound => &heaps.shoulder,
            Form::Joined => &heaps.joined,
            Form::Flat => &heaps.flat,
        };
        let place = |center: Vector3, list: &[(Heap, f64)], side: Option<usize>| -> Vec<Instance> {
            list.iter().map(|(h, x)| {
                if let Some(i) = side {
                    let sign = [-1., 1.][i];
                    let width = shoulders[i].open_width(h.spot.d, sign, reach.is_some()).unwrap_or(1.);
                    h.placed(center, *x, sign, width)
                } else {
                    h.placed(center, *x, if h.flip { -1. } else { 1. }, 1.)
                }
            }).collect()
        };
        let mut bunches = vec![];
        for bunch in cribs.chunk_by(|p, q| p.0.i.div_euclid(BUNCH) == q.0.i.div_euclid(BUNCH)) {
            let h = &bunch[bunch.len() / 2].0;
            let id = h.i.div_euclid(BUNCH);
            let at = h.spot.at;
            let origin = v3(at[0], at[1], at[2]);
            let [x, y, z] = h.spot.seen(origin, bunch[bunch.len() / 2].1, 0.).map(f64::from);
            let mut part = Layer::new(*v3(x, y, z).add(origin), GRAIN_END);
            let heaps = &HEAPS[id.rem_euclid(KINDS as i64) as usize];
            part.heap(&heaps.crib, place(part.center, bunch, None));
            for side in 0..2 {
                let own: Vec<_> = sides[side].iter().filter(|p| p.0.i.div_euclid(BUNCH) == id).copied().collect();
                part.heap(shape(heaps, side), place(part.center, &own, Some(side)));
            }
            bunches.push(part.model);
        }
        // 체결구와 받침은 낱돌의 표시와 무관하게 기존 거리를 유지한다.
        layer.add(if player { &SHAPES.spring } else { &SHAPES.distant_spring }, clips, spheres[0], false);
        layer.add(&SHAPES.seat, seats, spheres[1], true);
        let mut out = layer.model;
        for part in bunches {
            out.append(0, part);
        }
        out
    }
}
/// 한 선로의 바닥을 깐 결과. 그 위에 놓을 돌이 쓴다.
struct Ground {
    /// 덮개 계단의 가까이를 지나는가.
    by_stairs: bool,
    /// 돌 모형의 바탕색.
    stone: Color,
    shoulders: [Shoulder; 2],
    reach: Option<[f64; 2]>,
    under: Option<Arc<Under>>,
}
/// The swept bed under one road. `lean`은 `TrackBeds::lay_askew`의 선로가 비스듬한 만큼이다.
fn bed_surface(b: &Batch, a: f64, z: f64, axis: Axis, dim: f64, reach: Option<[f64; 2]>, lean: Option<Axis>) -> Ground {
    let origin = (a / WEATHER_PERIOD).floor() * WEATHER_PERIOD;
    let pale = pale_stone(&b.course, (a + z) / 2.);
    let tone = *line_tone(&b.course).lerp(Color::of(0xc3bfb8), pale);
    let mut shoulders = Shoulder::both(b, a, z, axis);
    if reach.is_some() {
        shoulders.iter_mut().for_each(|s| s.form = s.alone);
    }
    let rigid = crate::seoul::map::l1::crosses(&b.course, (a + z) / 2.) || crate::seoul::map::l1::crowded(&b.course, a, z);
    // 벽에 잘리는 바닥, 제 선로와 함께만 옮기는 바닥, 비스듬한 선로의 바닥은 눌리지 않거나 다른 식으로 놓인다.
    if reach.is_some() || rigid || lean.is_some() {
        shoulders.iter_mut().for_each(|s| s.fill.clear());
    }
    // 구로와 구일의 바닥은 제 모형이 폭과 침목을 정한다.
    let under = reach.is_none().then(|| Arc::new(Under::new(b, a, z, axis)));
    let limit = |d: f64, own: f64, x: f64| under.as_ref().map_or(f64::INFINITY, |u| u.limit(b, d, own, x));
    let relief = shoulders.each_ref().map(Shoulder::relief);
    let profile = BED_PROFILE.map(|[x, y, k]| {
        // 돌 모형이 사라지는 거리에서도 골과 마루의 명암을 남긴다. 레일 밑과 벽에 잘리는 면은 보존한다.
        let side = usize::from(x > 0.);
        let k = if x.abs() >= TOE_START && shoulders[side].form == Form::Joined {
            joined_light(x)
        } else if x.abs() >= TOE_START
            && relief[side] > 0.
            && reach.is_none_or(|r| r[side] > 2.05)
        {
            k + (mound_light(x) - k) * relief[side]
        } else {
            k
        };
        [
            x,
            y,
            k * (1. + pale * (0.08 + 0.30 * smoothstep(x.abs(), 0.87, 1.31))),
        ]
    });
    let profile = reach.map_or(profile, |[left, right]| {
        profile.map(|[x, y, k]| {
            let end = js::max(-left, js::min(right, x));
            if end == x { [x, y, k] } else { [end, surface_height(end.abs()), k] }
        })
    });
    // 이어진 쪽은 옆 선로의 자갈과 엇갈리는 데까지 편다.
    let mut profile = profile.to_vec();
    let end = joined_light(JOINED) * (1. + pale * 0.38);
    if shoulders[0].form == Form::Joined {
        profile.insert(0, P3(-JOINED, -0.414, end));
    }
    if shoulders[1].form == Form::Joined {
        profile.push(P3(JOINED, -0.414, end));
    }
    // 눌린 쪽도 두 선로의 가운데까지 닿게 편다. 배치의 4.3 m가 2.7 m로 줄면 2.04 m의 끝이 가운데에 1 cm 못 미친다.
    let foot = surface_light(JOINED) * (1. + pale * 0.38);
    if !shoulders[0].fill.is_empty() {
        profile.insert(0, P3(-JOINED, -0.414, foot));
    }
    if !shoulders[1].fill.is_empty() {
        profile.push(P3(JOINED, -0.414, foot));
    }
    let squeezed = |d: f64, x: f64| {
        let (side, way) = (&shoulders[usize::from(x > 0.)], x.signum());
        if x.abs() <= TOE_START || side.fill.is_empty() {
            return [x.abs(), 0.];
        }
        let (p, sign, own) = (b.frame(d), b.layout_sign(d), axis(d));
        let ground = |q: f64| p.onto(q * sign) * sign;
        side.squeezed(d, x.abs(), (ground(own + x) - ground(own)) * way, js::sin(p.roll) * sign * way)
    };
    let shape = |d: f64, x: f64, y: f64| {
        if x.abs() <= TOE_START {
            return y;
        }
        let side = &shoulders[(x > 0.) as usize];
        // 낱돌이 사라진 뒤에도 같은 폭의 비탈이 남도록 늘이기 전의 높이를 읽는다.
        // 고정된 마루 절점은 유지하고 그 바깥의 비탈만 움직인다.
        if x.abs() > 1.54 && let Some(width) = side.open_width(d, x.signum(), reach.is_some()) {
            return heap_height(TOE_START + (x.abs() - TOE_START) / width, 1., Form::Mound);
        }
        let [from, sunk] = squeezed(d, x);
        // 메우지 않는 데서는 늘인 끝을 바닥에 묻는다.
        let buried = if side.fill.is_empty() || x.abs() < JOINED { 0. } else { 0.1 * (1. - side.read(&side.fill, d)) };
        // 흙과 만나는 가장자리는 들쭉날쭉하다.
        let edge = if side.form == Form::Joined { 0. } else { smoothstep(from, 1.65, 2.) * 0.03 * (js::sin(d * 1.9 + x) + js::sin(d * 0.73 + 2. * x)) };
        heap_height(from, side.at(d), side.form) + edge - sunk - buried
    };
    let height = |d: f64, x: f64, y: f64| js::min(shape(d, x, y), limit(d, axis(d), x));
    // 역에 선 열차의 밑은 가운데가 기름에 젖어 어둡다.
    let oiled = [a, z].iter().any(|d| stopped(&b.course, *d) > 0.);
    // 눌린 쪽은 밝기도 높이를 읽은 자리의 것이다. 비탈 끝의 그늘을 두면 메운 데가 도로 검은 줄이 된다.
    let evened = |d: f64, x: f64, y: f64| {
        if shoulders.iter().all(|s| s.fill.is_empty()) {
            return 1.;
        }
        let (sine, cosine) = js::sin_cos(b.frame(d).roll);
        let own = ((x + y * sine) * b.layout_sign(d) - axis(d)) / cosine;
        let [from, _] = squeezed(d, own);
        let more = surface_light(from) / surface_light(own.abs());
        more + (1. - more) * relief[usize::from(own > 0.)]
    };
    let lum = |d: f64, x: f64, y: f64| dim * evened(d, x, y) * if oiled { 1. - 0.16 * stopped(&b.course, d) } else { 1. };
    // 단면은 열차의 선로에 직각이라 비스듬한 선로의 자갈은 그만큼 넓혀야 제 너비다. 레일 밑의 녹도 넓힌 레일(`leaning_rail`) 밑에 온다.
    let wide = |d: f64| lean.map_or(1., |lean| super::askew::widening(lean(d)));
    let stretch: Option<Axis> = if lean.is_some() { Some(&wide) } else { None };
    // 월계 3번의 계단 앞에서는 노반을 받치는 담(rail_ground.rs) 속에서 끝난다.
    let by_stairs = stairs_along(&b.course, a, z);
    let ends = |d: f64, x: f64| {
        if x.abs() <= SLOPE_TOP {
            return x;
        }
        let side = x.signum();
        side * js::min(x.abs(), SLOPE_TOP + INTO_WALL + before_stairs(&b.course, d, side, axis(d) + side * SLOPE_TOP))
    };
    let cut: Option<&dyn Fn(f64, f64) -> f64> = if by_stairs { Some(&ends) } else { None };
    b.sweep_with(
        track_stone(&b.kit),
        a,
        z,
        &profile,
        tone,
        TILE,
        // 담의 모서리를 자갈의 긴 면이 질러 나가지 않게 한다.
        if by_stairs { 0.5 } else { 1.65 },
        // 이어진 왼쪽이 넓어진 만큼 무늬와 침목 그늘의 자리를 되돌린다.
        Sweep {
            shift: Some(axis),
            height: Some(&height),
            lum: Some(&lum),
            banked: true,
            rigid,
            uv_origin: origin,
            u_start: ACROSS - run_to_middle(&profile),
            stretch,
            skew: lean,
            cut,
            ..Sweep::default()
        },
    );
    if z > a {
        let bed = Bed::new(a, z, axis, &|d| b.frame(d).y, *tone.clone().multiply_scalar(dim * (1. + 0.08 * pale)), origin).leaning(lean).canted(&|d| js::sin(b.frame(d).roll) * b.layout_sign(d));
        let before = b.beds.borrow().clone();
        for other in &before {
            bed.show_through(b, other, &limit);
            other.show_through(b, &bed, &limit);
        }
        b.beds.borrow_mut().push(bed);
    }
    let stone = *tone.clone().multiply_scalar(dim * (1. + 0.30 * pale));
    Ground { stone, shoulders, reach, under, by_stairs }
}
/// 노반의 비탈이 시작되는 자리(`rail_ground::SHOULDER`)와, 계단 앞의 담 속으로 자갈이 들어가는 깊이.
const SLOPE_TOP: f64 = 1.72;
const INTO_WALL: f64 = 0.04;
/// 셰이더가 선로의 가운데로 보는 무늬의 자리(m).
const ACROSS: f64 = 1.96815;
/// 단면의 왼쪽 끝에서 가운데까지 단면을 따라 잰 길이.
fn run_to_middle(profile: &[ProfilePoint]) -> f64 {
    profile.windows(2).filter(|w| w[1][0] <= 1e-6).map(|w| js::hypot(&[w[1][0] - w[0][0], w[1][1] - w[0][1]])).sum()
}

/// Where the ballast of one road lies.
#[derive(Clone)]
pub(super) struct Bed {
    a: f64,
    z: f64,
    /// Offsets of the road, `STEP` metres apart.
    at: Arc<[f64]>,
    /// Heights of its frame at the same places. A road can pass over another one.
    level: Arc<[f64]>,
    /// 같은 자리에서 이 선로가 비스듬한 만큼(`TrackBeds::lay_askew`). 나머지 선로에서는 비어 있다.
    lean: Arc<[f64]>,
    /// 같은 자리에서 제 자갈이 1 m 옆으로 가며 오르는 높이. `Batch::raised`로 그린 바닥은 평평하다. 비어 있으면 평평하다.
    cant: Arc<[f64]>,
    tone: Color,
    origin: f64,
}
/// 겹친 두 바닥 가운데 높은 쪽의 면. `x`는 레일 밑 띠를 까는 선로에서, `gap`은 덮는 선로에서 그 선로까지다. 기울기는 차례로 띠의
/// 선로, 덮는 선로, 지금 그리는 배치의 것이고, 높이는 그 배치의 기운 면에서 잰다.
fn higher(x: f64, gap: f64, [own, over, drawn]: [f64; 3]) -> f64 {
    js::max(surface_height(x.abs()) + x * (own - drawn), surface_height((x + gap).abs()) + (x + gap) * over - x * drawn)
}
const STEP: f64 = 0.5;
/// Beds further apart in height than this do not touch.
const APART: f64 = 0.15;
impl Bed {
    fn new(a: f64, z: f64, axis: Axis, level: Axis, tone: Color, origin: f64) -> Self {
        let n = ((z - a) / STEP).ceil() as usize;
        let every = |f: Axis| -> Arc<[f64]> { (0..=n).map(|i| f(js::min(z, a + i as f64 * STEP))).collect() };
        Self { a, z, at: every(axis), level: every(level), lean: Arc::default(), cant: Arc::default(), tone, origin }
    }
    fn leaning(self, lean: Option<Axis>) -> Self {
        let Some(lean) = lean else { return self };
        let every = (0..self.at.len()).map(|i| lean(js::min(self.z, self.a + i as f64 * STEP))).collect();
        Self { lean: every, ..self }
    }
    fn canted(self, cant: Axis) -> Self {
        let every = (0..self.at.len()).map(|i| cant(js::min(self.z, self.a + i as f64 * STEP))).collect();
        Self { cant: every, ..self }
    }
    fn slope(&self, d: f64) -> f64 {
        if self.cant.is_empty() { 0. } else { self.between(&self.cant, d) }
    }
    fn between(&self, list: &[f64], d: f64) -> f64 {
        let t = ((d - self.a) / STEP).clamp(0., (list.len() - 1) as f64);
        let i = (t as usize).min(list.len().saturating_sub(2));
        list[i] + (list[i + 1] - list[i]) * (t - i as f64)
    }
    fn offset(&self, d: f64) -> f64 {
        self.between(&self.at, d)
    }
    fn height(&self, d: f64) -> f64 {
        self.between(&self.level, d)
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
                gap.abs() > 0.1 && js::abs(self.height(d) - over.height(d)) < APART && surface_height((gap + s * RAIL).abs()) > surface_height(RAIL) - 0.012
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
    /// `limit`은 긴 침목이 기운 곳에서 자갈이 넘지 않을 높이다.
    fn show_through(&self, b: &Batch, over: &Bed, limit: &dyn Fn(f64, f64, f64) -> f64) {
        for s in [-1., 1.] {
            for [a, z] in self.hidden(over, s) {
                let shift = |d: f64| self.offset(d);
                let lean = |d: f64| if self.lean.is_empty() { 0. } else { self.between(&self.lean, d) };
                let wide = |d: f64| super::askew::widening(lean(d));
                let height = |d: f64, x: f64, lift: f64| {
                    let gap = self.offset(d) - over.offset(d);
                    let cant = js::sin(b.frame(d).roll) * b.layout_sign(d);
                    // 평평하게 놓인 건넘선도 기운 것으로 보면, 천안에서 띠가 침목 위로 1 cm 솟는다.
                    let slopes = if WEB_LOOK { [cant; 3] } else { [self.slope(d), over.slope(d), cant] };
                    let top = higher(x, gap, slopes);
                    js::min(top, limit(d, self.offset(d), x)) + lift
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
                    Sweep { shift: Some(&shift), height: Some(&height), banked: true, uv_origin: self.origin, u_start: ACROSS + s * RAIL - 0.36, stretch: Some(&wide), skew: Some(&lean), ..Sweep::default() },
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switching_grains_leaves_the_bed_and_weather_alone() {
        let kit = Surfaces::default();
        show_grains(&kit, false);
        let hidden = kit.vertex_material(HEAP);
        let bed = kit.vertex_material(TRACK_BALLAST);
        assert!(!hidden.visible && bed.visible);
        assert_eq!(crate::material::program_key(&hidden), "seoul-ballast-grain");
        assert_eq!(hidden.roughness, bed.roughness);
        assert!(Arc::ptr_eq(hidden.map.as_ref().unwrap(), bed.map.as_ref().unwrap()));
        assert!(Arc::ptr_eq(hidden.normal_map.as_ref().unwrap(), bed.normal_map.as_ref().unwrap()));
        let (_, revision) = kit.changed(0);
        show_grains(&kit, false);
        assert!(kit.changed(revision).0.is_empty());
        kit.edit(HEAP, true, |m| m.weather = Some(0.81));
        heap_stone(&kit);
        assert!(!kit.vertex_material(HEAP).visible);
        let (_, revision) = kit.changed(revision);
        show_grains(&kit, true);
        assert_eq!(kit.changed(revision).0, vec![(HEAP, crate::material::Change::Structure)]);
        assert!(!hidden.visible && kit.vertex_material(HEAP).visible);
        assert_eq!(kit.vertex_material(HEAP).weather, Some(0.81));
        show_grains(&kit, false);
        assert!(Arc::ptr_eq(&bed, &kit.vertex_material(TRACK_BALLAST)));
        assert!(!kit.vertex_material(HEAP).visible);
    }

    #[test]
    fn grains_and_track_use_the_same_actual_rain_and_snow_cover() {
        use crate::material::Param;
        use crate::scene::weather::{GROUND_COVER, WeatherEffects};

        let (_, _, bed) = GROUND_COVER.into_iter().find(|&(key, copy, _)| key == TRACK_BALLAST && copy).unwrap();
        let (_, _, stones, scale) = COVER.into_iter().find(|&(key, copy, ..)| key == HEAP && copy).unwrap();
        assert_eq!(bed, 0.81);
        assert_eq!((stones, scale), (bed, [1.; 2]));

        // 숨긴 채 비가 오기 시작한 뒤 다시 켜도 바닥과 같은 강수량을 받아야 한다.
        let kit = Surfaces::default();
        let mut last = None;
        for (on, ground) in [(false, [0.7, 0.]), (true, [0.7, 0.]), (true, [0., 0.45]), (true, [0., 0.])] {
            show_grains(&kit, on);
            let effects = WeatherEffects { ground, ..Default::default() };
            last = effects.cover_ground(&kit, std::iter::empty(), last);
            assert!(last.is_some());
            let precipitation = ("precipitation", Param::Numbers(ground.to_vec()));
            for (key, visible) in [(HEAP, on), (TRACK_BALLAST, true)] {
                let material = kit.vertex_material(key);
                assert_eq!(material.visible, visible);
                assert_eq!(material.weather, Some(bed));
                assert!(material.params.contains(&precipitation), "{key:?} {ground:?}");
            }
        }
    }

    #[test]
    fn a_whole_bunch_covers_every_grain_past_a_hundred_metres() {
        let center = v3(173., -1., 240.);
        let mut layer = Layer::new(center, GRAIN_END);
        let shape = &HEAPS[0].shoulder;
        // 휘고 중간이 빈 측선 묶음. 가운데 칸이 한쪽 끝에 치우쳐 있다.
        let places = [(-3., -27.), (0., 0.), (0.2, 1.25)];
        let instances = places.map(|(x, z)| Instance::new(Matrix4::new().make_translation(x, 0., z), [1.; 3]));
        layer.heap(shape, instances.to_vec());
        assert_eq!(layer.model.draws.len(), 1);
        let draw = &layer.model.draws[0];
        assert_eq!(draw.material, HEAP);
        assert!(draw.vertex_colors && draw.receive_shadow);
        let range = draw.range.unwrap();
        assert_eq!((range.near, range.hysteresis), (0., 0.));
        for (x, z) in places {
            for v in &shape.vertices {
                let [u, y, w] = v.position.map(f64::from);
                let at = v3(center.x + x + u, center.y + y, center.z + z + w);
                let reach = range.far - at.distance_to_squared(range.center).sqrt();
                assert!(reach >= 116. - 1e-5, "{reach}");
            }
        }
    }

    #[test]
    fn open_shoulders_vary_outwards_from_the_sleeper_ends() {
        let mut shoulder = Shoulder {
            a: 0.,
            step: 2.5,
            share: vec![1.; 51],
            form: Form::Mound,
            alone: Form::Mound,
            high: false,
            fill: vec![],
            gap: vec![],
        };
        let mut heap = Heap {
            spot: Spot {
                d: 0.,
                at: [0.; 3],
                along: [0., -1.],
                warp: Warp::default(),
                sign: 1.,
                sin: 0.,
                cos: 1.,
                lean: 0.,
            },
            i: 0,
            color: Color::of(0xffffff),
            flip: false,
        };
        let mut different = false;
        for sign in [-1., 1.] {
            let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
            let mut last = None::<f64>;
            for i in 0..200 {
                let d = (i as f64 + 0.5) * TIE_PITCH;
                heap.spot.d = d;
                let width = shoulder.open_width(d, sign, false).unwrap();
                let m = heap.placed(v3(0., 0., 0.), 0., sign, width);
                let at = |x: f64| sign * (m.columns[3][0] as f64 + x * m.columns[0][0] as f64);
                assert!((at(1.24) - 1.24).abs() < 1e-6);
                assert!((at(1.54) - 1.54).abs() < 0.025);
                let toe = at(1.93);
                assert!(last.is_none_or(|x| (x - toe).abs() < 0.036));
                last = Some(toe);
                low = low.min(toe);
                high = high.max(toe);
                different |= (width - shoulder.open_width(d, -sign, false).unwrap()).abs() > 0.05;
            }
            assert!(high - low > 0.09);
        }
        assert!(different);
        assert!(shoulder.open_width(0., 1., true).is_none());
        shoulder.high = true;
        assert!(shoulder.open_width(0., 1., false).is_none());
        shoulder.high = false;
        shoulder.share[0] = 0.95;
        assert!(shoulder.open_width(0., 1., false).is_none());
        for form in [Form::Joined, Form::Flat] {
            shoulder.form = form;
            assert!(shoulder.open_width(10., 1., false).is_none());
        }
    }

    #[test]
    fn a_joined_bed_has_no_dark_stripe_at_the_mound_foot() {
        for pair in HEAP_PROFILE.windows(2) {
            let [a, b] = [pair[0][0], pair[1][0]].map(joined_light);
            assert!((a - b).abs() < 0.08);
        }
        assert_eq!(joined_light(1.93), joined_light(-1.93));
        assert!(joined_light(1.93) > 1.);
        assert!(joined_light(1.93) > joined_light(2.04));
        assert!(joined_light(2.04) > joined_light(JOINED));
    }

    #[test]
    fn only_raised_shoulders_get_a_crest_shadow() {
        let mut side = Shoulder {
            a: 0.,
            step: 2.5,
            share: vec![1., 1., 1.],
            form: Form::Mound,
            alone: Form::Mound,
            high: false,
            fill: vec![],
            gap: vec![],
        };
        for high in [false, true] {
            side.high = high;
            assert_eq!(side.relief(), 1.);
        }
        side.share[1] = 0.;
        assert_eq!(side.relief(), 0.);
        side.share[1] = 0.5;
        assert_eq!(side.relief(), 0.5);
        side.share[1] = 1.;
        for form in [Form::Flat, Form::Joined] {
            side.form = form;
            assert_eq!(side.relief(), 0.);
        }
        for i in 0..=240 {
            let x = f64::from(i) / 100.;
            assert_eq!(mound_light(x), mound_light(-x));
            assert!((0.70..=1.12).contains(&mound_light(x)));
        }
        assert_eq!(mound_light(RAIL), 1.);
        assert!(mound_light(1.24) < mound_light(1.38));
        assert!(mound_light(1.54) > mound_light(1.38));
        assert!(mound_light(1.54) > mound_light(1.70));
        assert!(mound_light(1.82) < mound_light(2.04));
    }

    /// 배치의 사이가 땅에서 줄어드는 분기 앞. 두 침목 끝 사이가 침목 윗면 바로 밑까지 차고, 어느 쪽 침목 위로도 솟지 않는다.
    #[test]
    fn a_squeezed_seam_is_filled_up_to_the_tie_ends() {
        for (apart, there) in [(3.9, 2.6), (3.55, 2.34), (4.3, 2.7)] {
            let warp = Warp::new(&mut [[0., 0.], [apart, there]]);
            let mut side = Shoulder { a: 0., step: 2.5, share: vec![0.; 3], form: Form::Mound, alone: Form::Mound, high: false, fill: vec![], gap: vec![] };
            // 단면의 절점마다 땅의 자리와, 제 레일에서 잰 높이.
            let laid = |side: &Shoulder, tilt: f64| -> Vec<[f64; 2]> {
                let knots = [1.24, 1.38, 1.54, 1.70, 1.93, 2.04, JOINED];
                let place = |x: f64| {
                    let u = warp.onto(x);
                    let [from, sunk] = side.squeezed(2.5, x, u, tilt);
                    [u, heap_height(from, side.at(2.5), side.form) - sunk + x * tilt]
                };
                knots.map(place).to_vec()
            };
            let lowest = |line: &[[f64; 2]]| line.iter().filter(|p| p[0] < there / 2.).map(|p| p[1]).fold(0., f64::min);
            assert!(lowest(&laid(&side, 0.)) < -0.33, "{apart}: 고치기 전의 틈이 없다");
            (side.fill, side.gap) = (vec![1.; 3], vec![there; 3]);
            let line = laid(&side, 0.);
            assert!(lowest(&line) > -0.21, "{apart}: {line:?}");
            assert!(line[line.len() - 1][0] > there / 2., "{apart}: 두 자갈이 만나지 않는다 {line:?}");
            for tilt in [-0.06, 0., 0.06] {
                for [u, y] in laid(&side, tilt) {
                    // 침목 끝의 윗면. 가운데를 넘으면 옆 선로의 것이다.
                    let own = if u > there / 2. { u - there } else { u };
                    let tie = own * tilt - 0.179;
                    assert!(y < tie, "{apart} {tilt}: {u:.3} m에서 {y:.3}, 침목 {tie:.3}");
                }
            }
        }
        // 옆 선로가 배치대로 놓이거나 더 벌어진 데서는 읽는 자리가 그대로다.
        let side = Shoulder { a: 0., step: 2.5, share: vec![0.; 3], form: Form::Mound, alone: Form::Mound, high: false, fill: vec![1.; 3], gap: vec![2.6; 3] };
        assert_eq!(side.squeezed(2.5, 1.7, 1.7, 0.05), [1.7, 0.]);
        assert_eq!(side.squeezed(2.5, 1.7, 1.8, 0.05), [1.7, 0.]);
    }

    /// 캔트로 기운 선로의 레일 밑 띠가, 침목을 함께 쓰는 평평한 건넘선의 바닥 위로 올라오는 높이. 천안 -416~-414 m의 두 선로다.
    #[test]
    fn a_band_over_a_level_crossover_stays_below_the_shared_tie() {
        // 긴 침목의 윗면은 기운 배치에서 어디나 -0.161 m이고, 띠의 가운데는 바닥보다 1 cm 높다.
        let over_tie = |gap: f64, slopes: [f64; 3]| {
            let band = (-36..=36).map(|i| -RAIL + f64::from(i) / 100.);
            band.map(|x| higher(x, gap, slopes) + 0.01 + 0.161).fold(f64::NEG_INFINITY, f64::max)
        };
        for (gap, cant) in [(1.6, 0.0186), (1.64, 0.0185), (1.67, 0.0184), (1.71, 0.0183)] {
            assert!(over_tie(gap, [cant; 3]) > 0.002, "{gap}: 고치기 전의 솟음이 없다");
            assert!(over_tie(gap, [cant, 0., cant]) < 0., "{gap}: {:.4}", over_tie(gap, [cant, 0., cant]));
        }
        // 캔트가 같은 두 바닥에서는 지금까지의 높이다.
        for i in -40..=40 {
            let (x, gap, cant) = (f64::from(i) * 0.05, 1.7, 0.05);
            let known = js::max(surface_height(x.abs()), surface_height((x + gap).abs()) + gap * cant);
            assert!((higher(x, gap, [cant; 3]) - known).abs() < 1e-12);
        }
    }

    #[test]
    fn four_rails_have_four_dark_bands() {
        // The offset grows from none to 4 m, as at a turnout.
        let open = |d: f64| 4. * smoothstep(d, 10., 110.);
        let (main, branch) = (Bed::new(0., 120., &|_| 0., &|_| 0., Color::of(0xffffff), 0.), Bed::new(0., 120., &open, &|_| 0., Color::of(0xffffff), 0.));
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
        let far = Bed::new(0., 120., &|_| 4., &|_| 0., Color::of(0xffffff), 0.);
        assert!([-1., 1.].iter().all(|s| main.hidden(&far, *s).is_empty() && far.hidden(&main, *s).is_empty()));
        // A road that crosses overhead buries nothing.
        let above = Bed::new(0., 120., &open, &|_| 6., Color::of(0xffffff), 0.);
        assert!([-1., 1.].iter().all(|s| main.hidden(&above, *s).is_empty() && above.hidden(&main, *s).is_empty()));
    }
}
