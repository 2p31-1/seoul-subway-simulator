//! 지하 출구에서 땅 밑으로 내려가는 실제 계단.
//!
//! 예전에는 땅과 보도가 출구 밑을 그대로 지나가고, 판 하나(`stairwell.rs`)의 셰이더가 계단을 그렸다.
//! 여기서는 땅과 보도에 구멍을 내고 디딤판, 챌판, 벽 타일, 손잡이, 천장과 등을 세운다.
//! 멀리서는 그 판이 구멍을 덮는다.
//!
//! 모양의 근거는 백석 1·2, 불광 9, 대청 4, 경찰병원 1번 출구의 사진이다. 계단은 한 번 내려가 계단참을 지나
//! 다시 내려가고, 벽에는 네모 타일과 스테인리스 손잡이, 걸레받이가 있고, 정면 보에는 역명판이,
//! 짙은 천장에는 가로로 놓인 등이 있다. 치수는 사진으로 어림한 값이다.
use super::geometry::Batch;
use super::materials::LightMode;
use super::stations::line2_mouths::lining as wall_tint;
use super::stairwell::{ESCALATOR_WELL, STAIRWELL, stairwell_materials};
use super::stations::exit_form::{Lane, Site, exit_form, glazed, lanes, pole_place};
use super::exit_shape::{Shape, exit_shape};
use super::stations::hall_stands::plain_halls;
use super::subway_entrances::{Entrance, Entry, entrances_near};
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css, hex};
use crate::geom::{Color, Euler, Geometry, Has, Matrix4, Order, Quaternion, Vector3, Vertex, rgb, v3};
use crate::js;
use crate::material::{Mat, Material, Surfaces, mat};
use crate::model::{Draw, Instance, Range};
use std::sync::Arc;

/// 문턱에서 첫 디딤판까지.
const START: f64 = 0.76;
const TREAD: f64 = 0.3;
const RISER: f64 = 0.166;
/// 계단참의 위와 아래에 있는 단.
const FLIGHTS: [f64; 2] = [18., 12.];
/// 계단참의 깊이. 마지막 디딤판을 빼고 잰다.
const REST: f64 = 1.2;
/// 첫 디딤판에서 끝 벽까지.
const END: f64 = 13.2;
/// 에스컬레이터는 30도로 내려간다. 문턱에서 기울기가 시작하는 곳까지는 `escalator_heads`와 같다.
const BRINK: f64 = 2.15;
const STEEP: f64 = 0.5774;
/// 디딤판 끝을 이은 선에서 천장까지.
const HEADROOM: f64 = 2.1;
/// 디딤판 위에 비워 두는 높이.
const CLEAR: f64 = 2.;
/// 정면 보의 두께. 천장의 밑면은 문턱에서 적어도 이만큼 낮다.
const LINTEL: f64 = 0.3;
/// 길이 4.6 m의 출구에서는 보에 닿을 때까지 계단이 2.16 m만 내려가, 보가 0.3 m이면 디딤에서 1.86 m에 걸린다.
/// 그런 출구의 보는 얇다. 두께는 추정이다.
const THIN: f64 = 0.15;
/// 이보다 멀면 판이 구멍을 덮는다.
const NEAR: f64 = 45.;

const TILES: Mat = mat("Stairwell tiles");
pub(super) const STONE: Mat = mat("Stairwell stone");
const METAL: Mat = mat("Stairwell steel");
pub(super) const LAMPS: Mat = mat("Stairwell lamps");

/// 벽 안쪽까지의 반 폭.
fn half(e: &Entrance) -> f64 {
    e.width / 2. - 0.245
}
/// 이 모양의 출구에 구멍을 낼 수 있는가. 자리는 `SeoulLand`가 따로 본다.
pub fn digs(e: &Entrance) -> bool {
    let lean = matches!(exit_shape(e).shape, Shape::Lean(_));
    !(plain_halls() || e.above || e.roof == "wall" || lean || exit_form(e).round) && deep_enough(e)
}
/// 보에서 디딤판 끝을 이은 선까지 적어도 이만큼은 빈다. 디딤판은 그 선보다 한 단까지 더 낮다.
const LEAST: f64 = 1.83;
/// 짧은 출구에서는 정면 보에 닿기 전에 계단이 사람 키만큼 내려가지 못한다. 거기에는 판을 그대로 둔다(한티 3).
fn deep_enough(e: &Entrance) -> bool {
    let list = lanes(e.width, exit_form(e).mouth.unwrap_or("s"));
    let back = e.length - 0.21;
    e.length > 3.5 && list.iter().all(|l| ceiling(&list, back, back) - line(l, back) > LEAST)
}
/// 땅과 보도에서 비우는 자리.
/// `far`: `behind`가 잰 구멍의 뒤끝.
pub fn outline(e: &Entrance, far: f64) -> [[f64; 2]; 4] {
    let (s, c) = js::sin_cos(e.yaw);
    let (u, near, far) = (e.width / 2. - 0.12, -e.length / 2. + START - 0.15, far - e.length / 2.);
    [[-u, near], [u, near], [u, far], [-u, far]].map(|[u, v]| [e.x + c * u + s * v, e.z - s * u + c * v])
}

/// 표지 기둥이 보도에서 차지하는 네모. 점자 띠는 여기서 끊긴다.
pub fn pole(e: &Entrance) -> Option<[[f64; 2]; 4]> {
    // 기둥의 반폭 0.235 m에 틈을 더한 것.
    const HALF: f64 = 0.29;
    exit_shape(e).pole?;
    let [u, v] = pole_place(e)?;
    let (s, c) = js::sin_cos(e.yaw);
    Some([[-HALF, -HALF], [HALF, -HALF], [HALF, HALF], [-HALF, HALF]].map(|[i, j]| [e.x + c * (u + i) + s * (v + j), e.z - s * (u + i) + c * (v + j)]))
}

/// 구멍이 출구 안에서 끝날 때의 뒤끝.
fn rear(e: &Entrance) -> f64 {
    e.length - 0.08
}
/// 보도판의 두께와 천장 위에 남길 틈.
const SLAB: f64 = 0.65;
const SPARE: f64 = 0.12;
/// 문턱에서 구멍의 뒤끝까지. 출구 뒤의 땅이나 보도가 문턱보다 낮으면 계단의 천장 밑으로 들어온다.
/// 그런 곳에서는 그것이 천장 위로 나올 때까지 구멍을 뒤로 늘리고, `lid`가 그 위를 닫는다.
/// `level`은 문턱의 높이, `ground`와 `paving`은 세계 좌표에서 본 땅과 보도의 높이다.
pub fn behind(e: &Entrance, level: f64, ground: &dyn Fn(f64, f64) -> f64, paving: &dyn Fn(f64, f64) -> f64) -> f64 {
    const STEP: f64 = 0.15;
    let (s, c) = js::sin_cos(e.yaw);
    let list = lanes(e.width, exit_form(e).mouth.unwrap_or("s"));
    let back = e.length - 0.21;
    let low = |v: f64| {
        [-0.5, 0., 0.5].into_iter().any(|k| {
            let (u, v0) = (k * e.width, v - e.length / 2.);
            let (x, z) = (e.x + c * u + s * v0, e.z - s * u + c * v0);
            let walk = paving(x, z);
            let bottom = js::min(ground(x, z), if walk.is_finite() { walk - SLAB } else { f64::INFINITY });
            bottom - level < ceiling(&list, back, v) + SPARE
        })
    };
    let mut far = rear(e);
    while far < START + END && low(far) {
        far = js::min(START + END, far + STEP);
    }
    far
}

/// 계단의 디딤판 끝을 이은 선. `v`는 문턱에서 안쪽으로 잰다.
fn stairs_line(v: f64) -> f64 {
    let v = v - START;
    let slope = RISER / TREAD;
    let first = FLIGHTS[0] * TREAD;
    -js::min(js::max(0., v), first) * slope - js::min(js::max(0., v - first - REST), FLIGHTS[1] * TREAD) * slope
}
fn deepest() -> f64 {
    (FLIGHTS[0] + FLIGHTS[1]) * RISER
}
fn escalator_line(v: f64) -> f64 {
    js::max(-deepest(), -js::max(0., v - BRINK) * STEEP)
}
/// 이 칸의 디딤판 끝을 이은 선. 문턱에서 잰다. 실제 디딤판은 이 선이나 그 한 단 아래에 있다.
pub fn line(lane: &Lane, v: f64) -> f64 {
    if lane.lift { escalator_line(v) } else { stairs_line(v) }
}
/// 천장의 밑면. `back`은 정면 보의 자리다.
fn ceiling(list: &[Lane], back: f64, v: f64) -> f64 {
    let highest = |v: f64| list.iter().map(|l| line(l, v)).fold(f64::NEG_INFINITY, js::max);
    let lintel = if highest(back) - RISER + CLEAR > -LINTEL { THIN } else { LINTEL };
    js::min(-lintel, highest(js::max(v, back)) + HEADROOM)
}
/// 문턱에서 계단의 끝 벽까지. 등을 맞댄 출구의 계단은 땅 밑에서 서로를 뚫고 지나갔다(삼각지 7과 8, 종각 5와 6). 그런 자리는
/// 제 문턱에서 더 가까운 출구의 것이고, 다른 출구는 그 앞의 디딤에서 벽으로 막는다. 두 문턱의 높이는 같다고 본다.
pub fn last(e: &Entrance) -> f64 {
    const LAST: f64 = START + END;
    const STEP: f64 = 0.1;
    /// 두 끝 벽 사이에 남기는 흙의 절반.
    const EARTH: f64 = 0.15;
    // 이 깊이에서 계단이 차지하는 높이: 디딤판 밑에서 천장이나 문턱까지.
    let body = |e: &Entrance, list: &[Lane], v: f64| {
        let back = e.length - 0.21;
        let top = if v < back { 0. } else { ceiling(list, back, v) };
        [js::min_of(list.iter().map(|l| line(l, v))) - 0.45, top]
    };
    let lanes_of = |e: &Entrance| lanes(e.width, exit_form(e).mouth.unwrap_or("s"));
    let others = entrances_near(e.x, e.z).filter(|o| {
        let far = js::hypot(&[o.x - e.x, o.z - e.z]);
        far > 0.01 && far < 30. && digs(o)
    });
    let others: Vec<(&Entry, Vec<Lane>)> = others.map(|o| (o, lanes_of(o))).collect();
    if others.is_empty() {
        return LAST;
    }
    let list = lanes_of(e);
    let (s, c) = js::sin_cos(e.yaw);
    for v in js::upto(e.length, LAST, STEP) {
        let [low, high] = body(e, &list, v);
        let met = [-0.5, -0.25, 0., 0.25, 0.5].into_iter().any(|k| {
            let (u, w) = (k * e.width, v - e.length / 2.);
            let (x, z) = (e.x + c * u + s * w, e.z - s * u + c * w);
            others.iter().any(|(o, list)| {
                let ((s, c), dx, dz) = (js::sin_cos(o.yaw), x - o.x, z - o.z);
                let (u, w) = (c * dx - s * dz, s * dx + c * dz + o.length / 2.);
                if js::abs(u) >= o.width / 2. || w <= START || w > v {
                    return false;
                }
                let [under, over] = body(o, list, w);
                low < over && under < high
            })
        });
        if met {
            // 디딤판을 중간에서 자르지 않는다.
            return START + js::floor((v - EARTH - START) / TREAD) * TREAD;
        }
    }
    LAST
}
/// 문턱에서 `v` 들어간 곳에서 비어 있어야 하는 높이: 디딤판 바로 위에서 문턱이나 천장까지. 문턱에서 잰다.
pub fn room(e: &Entry, v: f64) -> Option<[f64; 2]> {
    let list = lanes(e.width, exit_form(e).mouth.unwrap_or("s"));
    let back = e.length - 0.21;
    let low = list.iter().map(|l| line(l, v)).fold(f64::NEG_INFINITY, js::max) + 0.1;
    let high = if v < back { 0. } else { ceiling(&list, back, v) };
    (v > START && v < START + END && high - low > 0.1).then_some([low, high - 0.03])
}
/// 바깥의 빛이 닿는 몫. 깊이와, 지붕 밑으로 들어간 거리로 어두워진다.
fn daylight(h: f64, covered: f64) -> f64 {
    js::max(0.1, js::exp(0.17 * js::min(h, 0.) - 0.34 * js::max(covered, 0.)))
}

fn draw_tiles(c: &Pen, _: f64, _: f64) {
    let rng = super::geometry::random(4711.);
    c.set_fill_style(css("#8f8d88"));
    c.fill_rect(0., 0., 256., 256.);
    for i in 0..4 {
        for j in 0..4 {
            let v = 226 + (rng.next() * 18.) as u32;
            c.set_fill_style(hex(v << 16 | v << 8 | v));
            c.fill_rect(f64::from(i) * 64. + 1., f64::from(j) * 64. + 1., 62., 62.);
        }
    }
}
/// 등이 켜진 지하라서 밤에도 벽이 아주 어두워지지 않는다. 그 몫은 어림이다.
pub(super) fn materials(kit: &Surfaces) {
    stairwell_materials(kit);
    if kit.has(LAMPS) {
        return;
    }
    let map = Arc::new(canvas_map(256., 256., draw_tiles).repeating());
    let glow = |k: f64| rgb(k, k * 0.98, k * 0.92);
    kit.set("Stairwell tiles", Material { map: Some(map.clone()), emissive_map: Some(map), emissive: glow(0.045), roughness: 0.42, ..Material::standard() });
    kit.set("Stairwell stone", Material { emissive: glow(0.016), roughness: 0.84, ..Material::standard() });
    kit.set("Stairwell steel", Material { emissive: glow(0.012), roughness: 0.38, metalness: 0.55, ..Material::standard() });
    kit.set("Stairwell lamps", Material { color: rgb(1.5, 1.52, 1.46), ..Material::basic() });
}

/// 때마다의 세기. 그 사이는 `evening_lights`가 잇는다.
pub fn stairwell_level(mode: LightMode) -> f64 {
    match mode {
        LightMode::Night => 2.6,
        LightMode::Dusk => 1.6,
        LightMode::Day => 1.,
    }
}
/// 밤에는 계단 안의 등이 벽과 바닥을 밝힌다(오금 출구의 밤 사진). 세기는 어림이다.
pub fn stairwell_lighting(kit: &Surfaces, night: f64) {
    // 계단이 나중에 지어져도 맞도록 재질을 먼저 만든다. 같은 값은 다시 쓰지 않는다.
    materials(kit);
    for key in [TILES, STONE, METAL] {
        if kit.vertex_material(key).emissive_intensity != night {
            kit.edit(key, true, |m| m.emissive_intensity = night);
        }
    }
}

/// 정점마다 색이 다른 면을 모은다.
pub(super) struct Sheet(pub(super) Geometry);
impl Sheet {
    pub(super) fn new() -> Self {
        Self(Geometry { has: Has { normal: true, uv: true, color: true }, ..Geometry::default() })
    }
    pub(super) fn quad(&mut self, corners: [(Vector3, [f64; 2], f64); 4], tint: Color) {
        let i = self.0.vertices.len() as u32;
        for (p, uv, k) in corners {
            self.0.vertices.push(Vertex::at([p.x, p.y, p.z], uv).with_color([tint.r * k, tint.g * k, tint.b * k]));
        }
        self.0.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }
}

struct Well<'a> {
    point: &'a dyn Fn(f64, f64, f64) -> Vector3,
    front: f64,
    /// 정면 보까지의 깊이.
    back: f64,
}
impl Well<'_> {
    fn light(&self, h: f64, v: f64) -> f64 {
        daylight(h, v - self.back)
    }
    fn at(&self, u: f64, h: f64, v: f64) -> Vector3 {
        (self.point)(u, h, self.front + v)
    }
    /// 폭을 따라 놓인 면. `a`와 `b`는 (높이, 깊이)다.
    fn across(&self, to: &mut Sheet, [l, r]: [f64; 2], a: [f64; 2], b: [f64; 2], tint: Color, k: f64) {
        // 벽에 가까운 가장자리는 조금 어둡다.
        let (n, wide) = (4, r - l);
        for i in 0..n {
            let [p, q] = [i, i + 1].map(|i| l + wide * f64::from(i) / f64::from(n));
            let edge = |u: f64| k * (0.78 + 0.22 * js::min(1., js::min(u - l, r - u) / 0.4));
            let corner = |u: f64, [h, v]: [f64; 2]| (self.at(u, h, v), [u / 0.8, (v - h) / 0.8], edge(u) * self.light(h, v));
            to.quad([corner(p, a), corner(q, a), corner(q, b), corner(p, b)], tint);
        }
    }
    /// 길이를 따라 선 면. `u`에 서고 `low`에서 `high`까지다.
    fn along(&self, to: &mut Sheet, u: f64, [from, end]: [f64; 2], low: &dyn Fn(f64) -> f64, high: &dyn Fn(f64) -> f64, tint: Color) {
        let n = js::ceil((end - from) / 0.6);
        const ROWS: i32 = 3;
        for i in js::range(0., n) {
            let [p, q] = [i, i + 1.].map(|i| from + (end - from) * i / n);
            for j in 0..ROWS {
                let corner = |v: f64, j: i32| {
                    let h = low(v) + (high(v) - low(v)) * f64::from(j) / f64::from(ROWS);
                    (self.at(u, h, v), [v / 0.8, h / 0.8], self.light(h, v))
                };
                to.quad([corner(p, j), corner(q, j), corner(q, j + 1), corner(p, j + 1)], tint);
            }
        }
    }
    /// 네모난 봉.
    fn bar(&self, to: &mut Sheet, path: &[[f64; 3]], r: f64, tint: Color) {
        for pair in path.windows(2) {
            let ([u, h, v], [u1, h1, v1]) = (pair[0], pair[1]);
            let run = js::max(js::hypot(&[h1 - h, v1 - v]), 0.001);
            // 봉에 수직인 두 방향.
            let (a, b) = ([r, 0., 0.], [0., r * (v1 - v) / run, -r * (h1 - h) / run]);
            let sideways = js::abs(u1 - u) > run;
            let (a, b) = if sideways { ([0., r, 0.], [0., 0., r]) } else { (a, b) };
            let round = [[1., 1.], [1., -1.], [-1., -1.], [-1., 1.]].map(|[m, n]: [f64; 2]| [0, 1, 2].map(|k| (a[k] * m + b[k] * n) * 0.78));
            for i in 0..4 {
                let (p, q) = (round[i], round[(i + 1) % 4]);
                let near = |o: [f64; 3]| (self.at(u + o[0], h + o[1], v + o[2]), [0., 0.], self.light(h, v));
                let far = |o: [f64; 3]| (self.at(u1 + o[0], h1 + o[1], v1 + o[2]), [1., 0.], self.light(h1, v1));
                to.quad([near(p), near(q), far(q), far(p)], tint);
            }
        }
    }
}

/// 출구의 바닥판. 구멍의 둘레만 막는다.
pub fn rim(e: &Entrance, s: &Site, skirt: f64, tint: u32) {
    // 뒤쪽 받침은 정면 보까지만 내려간다. 그 밑은 계단이다.
    let low = js::min(skirt, beam(e));
    let (w, front, back) = (e.width, -e.length / 2., e.length / 2.);
    let side = 0.235;
    (s.block)(Mat::BASE, 0., -skirt / 2., front + START / 2., w, skirt, START, tint);
    (s.block)(Mat::BASE, 0., -low / 2., back - 0.1, w, low, 0.2, tint);
    if low < skirt {
        for u in [-1., 1.] {
            (s.block)(Mat::BASE, u * (w - side) / 2., -skirt / 2., back - 0.1, side, skirt, 0.2, tint);
        }
    }
    for u in [-1., 1.] {
        (s.block)(Mat::BASE, u * (w - side) / 2., -skirt / 2., (front + START + back - 0.2) / 2., side, skirt, e.length - START - 0.2, tint);
    }
}

/// 문턱에서 정면 보의 밑까지.
pub fn beam(e: &Entrance) -> f64 {
    let back = e.length - 0.21;
    -ceiling(&lanes(e.width, exit_form(e).mouth.unwrap_or("s")), back, back)
}
/// 출구 뒤로 이어진 계단의 천장 밑면. 문턱에서 잰다. `u`와 `v`는 출구의 자리에서 본 점이고, `far`는 `behind`가 잰 구멍의
/// 뒤끝이다. 계단의 벽 밖이나 구멍 밖에는 없다.
pub fn roof(e: &Entrance, far: f64, u: f64, v: f64) -> Option<f64> {
    let (back, v) = (e.length - 0.21, v + e.length / 2.);
    (v > back && v < far && js::abs(u) < e.width / 2. + 0.01).then(|| ceiling(&lanes(e.width, exit_form(e).mouth.unwrap_or("s")), back, v))
}
/// 출구 앞바닥의 바깥 가장자리를 계단의 벽에서 나눈다. 조각마다 두 끝이 `from`에서 `to`까지의 어디인지와, 거기서 옆면이 내려갈 수
/// 있는 가장 낮은 높이를 준다. 땅까지 내린 옆면이 계단의 천장 밑으로 늘어져 보였다(동대문 4). 높이는 문턱에서 잰다.
pub fn edge_over(e: &Entrance, far: Option<f64>, from: [f64; 2], to: [f64; 2]) -> Vec<[[f64; 2]; 2]> {
    /// 천장의 면과 겹치지 않는 틈.
    const OVER: f64 = 0.02;
    let Some(far) = far else { return vec![[[0., f64::NEG_INFINITY], [1., f64::NEG_INFINITY]]] };
    let at = |t: f64| [0, 1].map(|k| from[k] + (to[k] - from[k]) * t);
    let wide = to[0] - from[0];
    let mut cuts = vec![0., 1.];
    if js::abs(wide) > 1e-6 {
        cuts.extend([-0.5, 0.5].map(|k| (k * e.width - from[0]) / wide).into_iter().filter(|t| *t > 1e-3 && *t < 1. - 1e-3));
    }
    cuts.sort_by(f64::total_cmp);
    let piece = |ts: &[f64]| {
        let [u, v] = at((ts[0] + ts[1]) / 2.);
        let inside = roof(e, far, u, v).is_some();
        [ts[0], ts[1]].map(|t| {
            let [u, v] = at(t);
            [t, roof(e, far, u, v).filter(|_| inside).map_or(f64::NEG_INFINITY, |h| h + OVER)]
        })
    };
    cuts.windows(2).map(piece).collect()
}
/// 출구 뒤로 늘린 구멍을 덮는 콘크리트. 윗면은 보도나 땅에 맞추되 천장보다 낮아지지 않는다.
/// `surface`는 출구의 자리에서 본, 문턱에서 잰 땅이나 보도의 높이다.
pub fn lid(e: &Entrance, s: &Site, far: f64, surface: &dyn Fn(f64, f64) -> f64, tint: u32) {
    let run = far - rear(e);
    if run < 0.01 {
        return;
    }
    let list = lanes(e.width, exit_form(e).mouth.unwrap_or("s"));
    let (back, side) = (e.length - 0.21, 0.235);
    let n = js::ceil(run / 0.3);
    for i in js::range(0., n) {
        let [p, q] = [i, i + 1.].map(|i| rear(e) + run * i / n);
        let v = (p + q) / 2. - e.length / 2.;
        let levels = [-0.5, 0., 0.5].map(|k| surface(k * e.width, v));
        let bottom = ceiling(&list, back, p) + 0.01;
        let top = levels.into_iter().fold(bottom + 0.1, js::max);
        (s.block)(Mat::BASE, 0., (top + bottom) / 2., v, e.width, top - bottom, q - p, tint);
        let foot = levels.into_iter().fold(bottom, js::min) - 0.3;
        for u in [-1., 1.] {
            (s.block)(Mat::BASE, u * (e.width - side) / 2., (bottom + foot) / 2., v, side, bottom - foot, q - p, tint);
        }
    }
}

/// 멀리서 구멍을 덮는 판과 가까이에서 보이는 계단.
pub fn stair_pit(b: &Batch, e: &Entrance, s: &Site, list: &[Lane]) {
    materials(&b.kit);
    let center = (s.point)(0., 0., 0.);
    far(b, e, s, list, center);
    let (half, back, lining) = (half(e), e.length - 0.21, Color::of(wall_tint(e)));
    let well = Well { point: s.point, front: -e.length / 2., back };
    let end = last(e);
    let (mut tiles, mut stone, mut metal, mut lamps) = (Sheet::new(), Sheet::new(), Sheet::new(), Sheet::new());
    let [granite, nosing, dark, skirting] = [0x9f9d97, 0xe4e1d8, 0x4d4c49, 0x5b5a57].map(Color::of);
    let roof = |v: f64| ceiling(list, back, v);
    let top = |v: f64| if v < back - 0.01 { 0. } else { roof(v) };
    // 칸은 +u에서 -u로 놓여 있다. 벽 쪽 칸은 벽까지 채운다.
    let edges = |(i, l): (usize, &Lane)| {
        let low = if i + 1 == list.len() { -half } else { l.u - l.width / 2. };
        [low, if i == 0 { half } else { l.u + l.width / 2. }]
    };
    let lanes: Vec<(&Lane, [f64; 2])> = list.iter().enumerate().map(|(i, l)| (l, edges((i, l)))).collect();
    for side in [-1., 1.] {
        let u = side * half;
        let Some((lane, _)) = lanes.iter().find(|(_, r)| js::abs(r[usize::from(side > 0.)] - u) < 0.001) else { continue };
        let floor = |v: f64| line(lane, v);
        let bottom = |v: f64| floor(v) - 0.45;
        well.along(&mut tiles, u, [START - 0.02, back], &bottom, &|_| 0., lining);
        well.along(&mut tiles, u, [back, end], &bottom, &roof, lining);
        well.along(&mut stone, u - side * 0.012, [START, end], &bottom, &|v| floor(v) + 0.17, skirting);
        // 손잡이. 계단참에서는 평평하게 꺾인다.
        let bends: Vec<f64> = if lane.lift { vec![] } else { [START, START + FLIGHTS[0] * TREAD, START + FLIGHTS[0] * TREAD + REST, START + END - 3.0].into_iter().filter(|v| *v < end - 0.31).chain([end - 0.3]).collect() };
        let u = u - side * 0.075;
        let path: Vec<_> = bends.iter().map(|v| [u, floor(*v) + 0.86, *v]).collect();
        well.bar(&mut metal, &path, 0.021, Color::of(0xc4c8c8));
        for v in js::upto(START + 0.35, end - 0.4, 1.35).filter(|_| !lane.lift) {
            let h = floor(v) + 0.84;
            well.bar(&mut metal, &[[u, h, v], [u + side * 0.075, h - 0.05, v]], 0.01, Color::of(0xb4b8b8));
        }
    }
    // 문턱보다 높은 안벽도 같은 타일이다. 낮은 유리 난간 밑은 갓돌까지만 오른다.
    let height = if e.wall == "glass" { 0.3 } else { 0.98 };
    for side in [-1., 1.] {
        well.along(&mut tiles, side * (e.width / 2. - 0.254), [0.7, e.length - 0.225], &|_| 0., &|_| height, lining);
    }
    let behind = e.length - 0.225;
    well.across(&mut tiles, [-half, half], [0.95, behind], [0., behind], lining, 1.);
    for (lane, [l, r]) in &lanes {
        let wide = [*l, *r];
        if lane.lift {
            escalator(&well, &mut stone, &mut metal, lane, wide, end, glazed(e));
            continue;
        }
        let mut v = START;
        let mut h = 0.;
        for (flight, count) in FLIGHTS.into_iter().enumerate() {
            for i in js::range(0., count) {
                if v > end - 0.01 {
                    break;
                }
                let last = i + 1. == count;
                let deep = match (last, flight) {
                    (false, _) => TREAD,
                    (true, 0) => TREAD + REST,
                    _ => end - v,
                };
                let deep = js::min(deep, end - v);
                well.across(&mut stone, wide, [h, v], [h - RISER, v], granite, 0.62);
                h -= RISER;
                // 챌판 바로 앞은 윗단의 그늘이 진다.
                well.across(&mut stone, wide, [h, v], [h, v + 0.07], granite, 0.8);
                well.across(&mut stone, wide, [h, v + 0.07], [h, v + deep], granite, 1.);
                if !last {
                    well.across(&mut stone, [wide[0] + 0.06, wide[1] - 0.06], [h + 0.003, v + deep - 0.075], [h + 0.003, v + deep - 0.03], nosing, 1.);
                }
                v += deep;
            }
        }
    }
    for pair in lanes.windows(2) {
        let ((a, ra), (z, _)) = (&pair[0], &pair[1]);
        let u = ra[0];
        if a.lift != z.lift {
            let low = |v: f64| js::min(line(a, v), line(z, v)) - 0.4;
            let high = |v: f64| js::max(line(a, v), line(z, v)) + 0.02;
            well.along(&mut stone, u, [START, end], &low, &high, Color::of(0x8b8d8d));
        } else if !a.lift {
            let floor = |v: f64| stairs_line(v);
            let foot = js::min(START + END - 3.0, end - 0.3);
            let bends = [START + 2., START + FLIGHTS[0] * TREAD, START + FLIGHTS[0] * TREAD + REST].into_iter().filter(|v| *v < foot - 0.01).chain([foot]);
            let bends: Vec<f64> = bends.collect();
            for rise in [0.9, 0.62] {
                let path: Vec<_> = bends.iter().map(|v| [u, floor(*v) + rise, *v]).collect();
                well.bar(&mut metal, &path, 0.024, Color::of(0xc4c8c8));
            }
            for v in js::upto(START + 2., foot, 1.5) {
                well.bar(&mut metal, &[[u, floor(v) - 0.15, v], [u + 0.001, floor(v) + 0.9, v]], 0.02, Color::of(0xb4b8b8));
            }
        }
    }
    // 정면 보, 천장, 등, 끝 벽.
    let all = [-half, half];
    well.across(&mut tiles, all, [0., back], [roof(back), back], lining, 1.);
    let n = js::ceil((end - back) / 0.6);
    for i in js::range(0., n) {
        let [p, q] = [i, i + 1.].map(|i| back + (end - back) * i / n);
        well.across(&mut stone, all, [roof(p), p], [roof(q), q], dark, 1.);
    }
    let reach = js::min(0.62, half * 0.55);
    for v in js::upto(back + 0.7, end - 0.5, 1.7) {
        let corner = |u: f64, v: f64| (well.at(u, roof(v) - 0.012, v), [0., 0.], 1.);
        lamps.quad([corner(-reach, v), corner(reach, v), corner(reach, v + 0.09), corner(-reach, v + 0.09)], rgb(1., 1., 1.));
    }
    let deep = -deepest() - 0.1;
    well.across(&mut tiles, all, [roof(end), end], [deep, end], lining, 0.7);
    for (key, sheet) in [(TILES, tiles), (STONE, stone), (METAL, metal), (LAMPS, lamps)] {
        b.kit.vertex_material(key);
        let mut draw = Draw::new(sheet.0.compute_vertex_normals().bound(), key);
        (draw.vertex_colors, draw.receive_shadow, draw.cast_shadow) = (true, key != LAMPS, key == TILES || key == STONE);
        b.push_within(draw, Range { center, near: 0., far: NEAR, hysteresis: 0. });
    }
    name_board(b, e, s, back, roof(back));
}

fn escalator(well: &Well, stone: &mut Sheet, metal: &mut Sheet, lane: &Lane, wide: [f64; 2], end: f64, clear: bool) {
    const STEP: f64 = 0.4;
    let [plate, tread, riser, yellow, deck, rubber] = [0x8d908f, 0x5a5d5e, 0x3a3c3e, 0xd9b033, 0x9da09f, 0x17181a].map(Color::of);
    well.across(stone, wide, [0., START], [0., BRINK], plate, 1.);
    let [l, r] = [lane.u - lane.width / 2., lane.u + lane.width / 2.];
    let steps = js::ceil(deepest() / (STEP * STEEP));
    let foot = BRINK + steps * STEP;
    let inner = [l + 0.28, r - 0.28];
    for i in js::range(0., steps) {
        let (v, h) = (BRINK + i * STEP, -i * STEP * STEEP);
        if v > end - 0.1 {
            break;
        }
        let far = js::min(v + STEP, end);
        let low = js::max(h - STEP * STEEP, -deepest());
        well.across(stone, inner, [h, v], [low, v], riser, 0.9);
        well.across(stone, inner, [low, v], [low, far], tread, 1.);
        well.across(stone, inner, [low + 0.003, far - 0.045], [low + 0.003, far - 0.01], yellow, 1.);
    }
    if foot < end - 0.01 {
        well.across(stone, wide, [-deepest(), foot], [-deepest(), end], plate, 1.);
    }
    // 옆 덮개와 검은 손잡이. 문턱의 것은 `escalator_heads`가 그린다.
    for side in [-1., 1.] {
        let u = lane.u + side * (lane.width / 2. - 0.16);
        let ends = [BRINK, js::min(foot, end)];
        let [a, z] = ends.map(|v| escalator_line(v) + 0.2);
        for u in [u - 0.125, u + 0.125] {
            well.along(stone, u, ends, &|v| escalator_line(v) - 0.35, &|v| escalator_line(v) + 0.2, deck);
        }
        well.across(metal, [u - 0.125, u + 0.125], [a, ends[0]], [z, ends[1]], deck, 1.);
        // 덮개와 손잡이 사이의 짙은 강철 옆판. 문턱 위로는 나오지 않는다.
        let top = |v: f64| js::min(-0.01, escalator_line(v) + 0.88);
        for u in [u - 0.035, u + 0.035].into_iter().filter(|_| !clear) {
            well.along(metal, u, [BRINK + 0.36, js::min(foot, end)], &|v| js::min(-0.01, escalator_line(v) + 0.2), &top, Color::of(0x6f7577));
        }
        let rail = [BRINK + 1.55, js::min(foot, end)].map(|v| [u, escalator_line(v) + 0.93, v]);
        well.bar(metal, &rail, 0.036, rubber);
        well.along(metal, u, [BRINK + 1.55, js::min(foot, end)], &|v| escalator_line(v) + 0.84, &|v| escalator_line(v) + 0.9, deck);
    }
}

/// 멀리서 보이는 판. 예전부터 쓰던 셰이더가 계단을 그린다.
fn far(b: &Batch, e: &Entrance, s: &Site, list: &[Lane], center: Vector3) {
    let front = -e.length / 2.;
    let tint = Color::of(wall_tint(e)).to_array();
    let turn = *Quaternion::default().set_from_euler(Euler::ordered(0., e.yaw, 0., Order::YXZ));
    let mut panel = |key: Mat, u: f64, h: f64, v: f64, size: Vector3| {
        let m = *Matrix4::new().compose((s.point)(u, h, v), turn, size);
        let mut draw = Draw::instanced(&super::geometry::UNITS.unit_box, key, vec![Instance::new(&m, tint)]);
        draw.receive_shadow = true;
        b.push_within(draw, Range { center, near: NEAR, far: f64::INFINITY, hysteresis: 0. });
    };
    panel(STAIRWELL, 0., 0.015, 0.28, v3(e.width - 0.31, 0.03, e.length - 0.96));
    let (brink, back) = (front + BRINK, e.length / 2. - 0.2);
    for l in list.iter().filter(|l| l.lift) {
        panel(ESCALATOR_WELL, l.u, 0.036, (brink + back) / 2., v3(l.width - 0.06, 0.016, back - brink));
    }
}

/// 사진에서 바탕색을 읽은 역명판. 나머지는 불광 9번의 짙은 회색으로 둔다.
fn board_ground(e: &Entrance) -> u32 {
    match (e.station, e.exit) {
        _ if crate::material::WEB_LOOK => 0x34343a,
        // 31284, 32727.
        ("미금", "1") | ("대모산입구", "2") => 0x2454b4,
        // 44916.
        ("태릉입구", "8") => 0x34406e,
        // 25028, 29018.
        ("굴포천", "2") | ("부평구청", "6") => 0x85847c,
        _ => 0x34343a,
    }
}
/// 정면 보의 역명판. 불광 9번처럼 짙은 바탕에 역명과 출구 번호를 적는다.
fn name_board(b: &Batch, e: &Entrance, s: &Site, back: f64, low: f64) {
    if low > -0.36 {
        return;
    }
    let name = format!("Seoul exit lintel {}", e.node);
    let key = mat(&name);
    if !b.kit.has(key) {
        let map = canvas_map(640., 64., |p, w, h| {
            p.set_fill_style(hex(board_ground(e)));
            p.fill_rect(0., 0., w, h);
            p.set_text_align(Align::Center);
            p.set_text_baseline(Baseline::Middle);
            let title = |text: &str, x: f64, size: f64, width: f64, color: u32| {
                p.set_fill_style(hex(color));
                p.set_font(Font::new(&["Seoul", "Malgun Gothic", "sans-serif"], 700, size));
                p.fill_text(text, x, 34., width);
            };
            title(e.station, 250., 38., 230., 0xf4f3ec);
            title(e.en, 445., 17., 150., 0xf4f3ec);
            title(e.exit, 590., 40., 70., 0xf0b840);
        });
        b.kit.sign(&name, &Arc::new(map), 0.7);
    }
    b.own_sign(key);
    let width = js::min(2. * half(e) - 0.1, 2.9);
    let (v, h) = (back - e.length / 2. - 0.03, low + 0.17);
    (s.block)(Mat::RUBBER, 0., h, v + 0.012, width + 0.03, width / 10. + 0.03, 0.03, 0x2a2b2f);
    (s.block)(key, 0., h, v - 0.006, width, width / 10., 0.006, 0xffffff);
}

/// 도로를 따라 `t`, 가장자리에서 바깥으로 `q`인 자리에서 구멍이 차지하는 구간.
pub type Gap = ([f64; 2], [f64; 2]);
pub fn gaps(wells: impl Iterator<Item = [[f64; 2]; 4]>, place: impl Fn(f64, f64) -> [f64; 2]) -> Vec<Gap> {
    wells
        .map(|well| {
            let corners = well.map(|[x, z]| place(x, z));
            let range = |k: usize| corners.iter().fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], p| [js::min(a, p[k]), js::max(b, p[k])]);
            (range(0), range(1))
        })
        .collect()
}
/// 띠에서 구멍을 뺀 조각: 길을 따라 [처음, 끝], 옆으로 [처음, 끝].
pub fn around([lo, hi]: [f64; 2], [near, far]: [f64; 2], gaps: &[Gap]) -> Vec<Gap> {
    let met: Vec<&Gap> = gaps.iter().filter(|(t, q)| t[0] < hi && t[1] > lo && q[0] < far && q[1] > near).collect();
    let mut cuts: Vec<f64> = met.iter().flat_map(|g| g.0).filter(|t| *t > lo && *t < hi).chain([lo, hi]).collect();
    cuts.sort_by(f64::total_cmp);
    let mut out = vec![];
    for pair in cuts.windows(2) {
        let middle = (pair[0] + pair[1]) / 2.;
        let mut across: Vec<[f64; 2]> = met.iter().filter(|(t, _)| t[0] < middle && t[1] > middle).map(|g| g.1).collect();
        if pair[1] - pair[0] > 0.01 {
            out.extend(super::road_meet::rest(near, far, &mut across).into_iter().map(|q| ([pair[0], pair[1]], q)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_follows_the_steps() {
        assert_eq!(stairs_line(0.), 0.);
        let rest = START + FLIGHTS[0] * TREAD;
        assert!((stairs_line(rest) + 18. * RISER).abs() < 1e-9 && stairs_line(rest + REST) == stairs_line(rest));
        assert!((stairs_line(START + END) + deepest()).abs() < 1e-9);
        assert!((escalator_line(START + END) + deepest()).abs() < 1e-9);
    }

    #[test]
    fn people_do_not_hit_the_ceiling() {
        for e in crate::scene::subway_entrances::entrances().filter(|e| digs(e)) {
            let list = lanes(e.width, exit_form(e).mouth.unwrap_or("s"));
            let back = e.length - 0.21;
            let mut v = back;
            while v < START + END {
                let room = ceiling(&list, back, v) - list.iter().map(|l| line(l, v)).fold(f64::NEG_INFINITY, js::max);
                // 짧은 출구는 보 바로 밑이 낮다. 디딤판은 이 선보다 낮아 거기서 재면 2 m가 넘는다.
                assert!(room > LEAST, "{} {} {v:.1}: {room:.2}", e.station, e.exit);
                v += 0.3;
            }
        }
    }

    /// 디딤판 자리마다 그 위의 보와 천장까지 2 m가 빈다.
    #[test]
    fn two_metres_are_free_over_every_tread() {
        for e in crate::scene::subway_entrances::entrances().filter(|e| digs(e)) {
            let list = lanes(e.width, exit_form(e).mouth.unwrap_or("s"));
            let back = e.length - 0.21;
            for l in list.iter().filter(|l| !l.lift) {
                let (mut v, mut h) = (START, 0.);
                for (flight, count) in FLIGHTS.into_iter().enumerate() {
                    for i in 0..count as usize {
                        h -= RISER;
                        let end = v + TREAD + if flight == 0 && i + 1 == count as usize { REST } else { 0. };
                        // 천장은 안으로 갈수록 낮으므로 디딤판의 안쪽 끝에서 잰다.
                        if end > back {
                            let room = ceiling(&list, back, end) - h;
                            assert!(room > CLEAR - 1e-9, "{} {} {v:.1} {} m: {room:.2}", e.station, e.exit, l.width);
                        }
                        v = end;
                    }
                }
            }
        }
    }

    /// 땅 밑에서 만나는 두 계단은 서로의 앞에서 끝나고, 막힌 데 없는 계단은 끝까지 간다.
    #[test]
    fn stairs_of_two_exits_do_not_run_through_each_other() {
        let mut cut = 0;
        for e in crate::scene::subway_entrances::entrances().filter(|e| digs(e)) {
            let end = last(e);
            // 계단참까지는 어디서나 내려간다. 그보다 짧으면 어귀에서 벽이 보인다.
            assert!(end > START + FLIGHTS[0] * TREAD + REST && end <= START + END, "{} {} {end:.2}", e.station, e.exit);
            cut += usize::from(end < START + END);
        }
        // 지금 자료에서 셈한 값은 스물한 곳이다.
        assert!((2..60).contains(&cut), "{cut}");
        let of = |station: &str, exit: &str| last(crate::scene::subway_entrances::entrances().find(|e| e.station == station && e.exit == exit).unwrap());
        assert!(of("종각", "5") + of("종각", "6") < 23. && of("삼각지", "7") + of("삼각지", "8") < 20.6);
    }

    #[test]
    fn paving_goes_around_a_hole() {
        let whole = around([0., 10.], [0.1, 2.6], &[]);
        assert_eq!(whole, [([0., 10.], [0.1, 2.6])]);
        let cut = around([0., 10.], [0.1, 2.6], &[([3., 6.], [1., 4.])]);
        assert_eq!(cut, [([0., 3.], [0.1, 2.6]), ([3., 6.], [0.1, 1.]), ([6., 10.], [0.1, 2.6])]);
    }

    #[test]
    fn the_hole_lies_inside_the_entrance() {
        for e in crate::scene::subway_entrances::entrances().take(200) {
            let far = outline(e, rear(e)).iter().map(|[x, z]| js::hypot(&[x - e.x, z - e.z])).fold(0., js::max);
            assert!(far < js::hypot(&[e.width, e.length]) / 2.);
        }
    }
    /// 뒤의 낮은 땅까지 내린 앞바닥의 옆면은 계단의 폭에서만 천장 위에서 끝나고, 벽 밖에서는 땅까지 간다.
    #[test]
    fn the_edge_behind_an_exit_ends_over_the_ceiling() {
        for e in crate::scene::subway_entrances::entrances().filter(|e| digs(e)).take(200) {
            let list = lanes(e.width, exit_form(e).mouth.unwrap_or("s"));
            let far = rear(e) + 2.;
            let v = e.length / 2. + 0.8;
            let (from, to) = ([e.width / 2. + 2.4, v], [-e.width / 2. - 0.35, v]);
            let parts = edge_over(e, Some(far), from, to);
            assert!(parts.len() == 3 && parts[0][0][0] == 0. && parts[2][1][0] == 1., "{} {}", e.station, e.exit);
            assert!(parts.windows(2).all(|p| p[0][1][0] == p[1][0][0]));
            assert!([parts[0], parts[2]].as_flattened().iter().all(|p| p[1] == f64::NEG_INFINITY));
            let roof = ceiling(&list, e.length - 0.21, e.length + 0.8);
            assert!(parts[1].iter().all(|p| p[1] > roof && p[1] < roof + 0.05), "{} {}: {parts:?} {roof:.2}", e.station, e.exit);
            // 땅이 천장보다 높으면 구멍이 출구 안에서 끝나고 옆면은 그대로다.
            assert!(edge_over(e, Some(rear(e)), from, to).as_flattened().iter().all(|p| p[1] == f64::NEG_INFINITY));
        }
    }
    /// 뒤의 땅이 문턱보다 1.5 m 낮으면 천장이 그 밑으로 내려갈 때까지 구멍이 이어진다.
    #[test]
    fn the_hole_reaches_back_under_low_land() {
        let none = |_: f64, _: f64| f64::NEG_INFINITY;
        for e in crate::scene::subway_entrances::entrances().filter(|e| digs(e)).take(200) {
            assert_eq!(behind(e, 0., &|_, _| 0.7, &none), rear(e));
            let far = behind(e, 0., &|_, _| -1.5, &none);
            let list = lanes(e.width, exit_form(e).mouth.unwrap_or("s"));
            assert!(ceiling(&list, e.length - 0.21, far) < -1.5, "{} {} {far}", e.station, e.exit);
        }
    }
}
