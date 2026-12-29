//! 역의 모형에서 하늘을 보는 겉면을 가른다. 밤에 그 면은 역의 등이 아니라 밤하늘의 빛을 받는다.
//!
//! 위에서 내려다본 높이표를 만들어 면마다 위가 트였는지 본다. 위를 보는 면은 제 자리가, 선 면은 바로
//! 앞이 트여야 겉이다. 지붕 없는 승강장은 승강장의 등이 비추므로 사람 키 위까지 안으로 둔다.
//! 높이와 거리의 기준은 모두 추정이다.
use crate::geom::Geometry;
use crate::material::{Lighting, Mat, Surfaces};
use crate::model::{Draw, Instance, Model, NightParts, Part, Shape, Topology};
use crate::scene::geometry::{Batch, UNITS};
use crate::scene::open_concrete::skyward;
use crate::scene::open_station::Apron;
use std::collections::BTreeMap;
use std::sync::Arc;

type V = [f64; 3];

/// 높이표의 칸. 역이 아주 넓으면 칸을 키워 `CELLS`를 넘지 않는다.
const STEP: f64 = 0.5;
const CELLS: f64 = 2e6;
/// 역의 가운데에서 이보다 먼 것은 보지 않는다.
const FAR: f64 = 450.;
/// 같은 면으로 보는 높이의 차이.
const SAME: f64 = 0.008;
/// 승강장 바닥에서 이 높이까지는 승강장의 등이 비춘다.
const HEAD: f64 = 2.8;
/// 이 아래에서 지붕 밑에 매달린 것은 겉이 아니다.
const LOW_ROOF: f64 = 5.;
/// 난간이 없는 쪽에서 승강장의 등이 닿는 거리.
const BESIDE: f64 = 4.;
/// 이보다 가는 것은 아래를 가리지 않는다.
const THIN: f64 = 0.2;
/// 한 그리기에서 따로 그리는 상자 면의 조합. 나머지는 그 일부만 겉으로 둔다.
const KINDS: usize = 6;
/// 비치는 지붕은 차례를 바꿀 수 없으므로, 안팎이 이보다 여러 번 갈리면 나누지 않는다.
const TURNS: usize = 48;
/// 겉의 넓이가 이보다 작은 그리기는 나누지 않는다.
const LEAST: f64 = 2.;

/// 등이 비추는 승강장이 놓인 곳.
#[derive(Clone, Debug, Default)]
pub struct LitDecks {
    /// 땅 위의 역인가. 아니면 아무것도 가르지 않는다.
    open: bool,
    middle: V,
    /// 바닥의 높이에 놓은 승강장의 조각.
    floors: Vec<[V; 4]>,
    /// 레일의 높이에 놓은 역 구내. 표에 없는 승강장을 높이로 찾는다.
    yard: Vec<[V; 4]>,
}
impl LitDecks {
    pub fn new(b: &Batch, open: bool, d: f64, aprons: &[Apron], [a, z]: [f64; 2], floor: f64) -> Self {
        let at = |d: f64, x: f64, y: f64| {
            let p = b.coord(d, x, y);
            [p.x, p.y, p.z]
        };
        let mut out = Self { open, middle: at(d, 0., floor), ..Self::default() };
        if !open {
            return out;
        }
        let strip = |[from, to]: [f64; 2], [l, r]: [f64; 2], y: f64| -> Vec<[V; 4]> {
            let n = ((to - from) / 4.).ceil().max(1.) as usize;
            let row = |i: usize| from + (to - from) * i as f64 / n as f64;
            (0..n).map(|i| [at(row(i), l, y), at(row(i), r, y), at(row(i + 1), r, y), at(row(i + 1), l, y)]).collect()
        };
        for p in aprons.iter().filter(|_| z > a) {
            let l = p.left - if p.fence < 0. { 0. } else { BESIDE };
            let r = p.right + if p.fence > 0. { 0. } else { BESIDE };
            out.floors.extend(strip([a, z], [l, r], floor));
        }
        out.yard = strip([d - 260., d + 260.], [-75., 75.], 0.);
        out
    }
    /// 나란히 선 다른 노선의 승강장을 더한다.
    pub fn join(&mut self, other: Self) {
        self.floors.extend(other.floors);
        self.yard.extend(other.yard);
    }
}

fn minus(a: V, b: V) -> V {
    std::array::from_fn(|k| a[k] - b[k])
}
fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn length(a: V) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
/// 길이를 1로 맞춘다. 넓이 없는 면이면 없다.
fn unit(a: V) -> Option<V> {
    let l = length(a);
    (l > 1e-9).then(|| a.map(|v| v / l))
}
fn columns(i: &Instance) -> [V; 4] {
    i.columns.map(|c| c.map(f64::from))
}
fn placed(m: &[V; 4], p: V) -> V {
    std::array::from_fn(|k| m[0][k] * p[0] + m[1][k] * p[1] + m[2][k] * p[2] + m[3][k])
}
fn corner(g: &Geometry, n: usize) -> V {
    let v = g.indices.get(n).map_or(n, |i| *i as usize);
    g.vertices[v].position.map(f64::from)
}
fn corners(g: &Geometry) -> usize {
    if g.indices.is_empty() { g.vertices.len() } else { g.indices.len() }
}
fn extent(g: &Geometry) -> [V; 2] {
    let b = g.bounding_box();
    [[b.min.x, b.min.y, b.min.z], [b.max.x, b.max.y, b.max.z]]
}

/// 위에서 본 높이표.
struct Layers {
    from: [f64; 2],
    step: f64,
    size: [usize; 2],
    /// 칸마다 가장 높은 면과 그다음 면.
    top: Vec<f32>,
    next: Vec<f32>,
    /// 등이 비추는 승강장 바닥의 높이. 승강장이 아니면 NaN이다.
    deck: Vec<f32>,
}
impl Layers {
    fn new(model: &Model, decks: &LitDecks) -> Option<Self> {
        let (mut low, mut high) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        covers(model, |t| {
            for p in t {
                for (k, v) in [p[0], p[2]].into_iter().enumerate() {
                    low[k] = low[k].min(v);
                    high[k] = high[k].max(v);
                }
            }
        });
        for (k, v) in [decks.middle[0], decks.middle[2]].into_iter().enumerate() {
            low[k] = low[k].max(v - FAR) - BESIDE - 1.;
            high[k] = high[k].min(v + FAR) + BESIDE + 1.;
        }
        let (w, h) = (high[0] - low[0], high[1] - low[1]);
        if !(w > 0. && h > 0. && w.is_finite() && h.is_finite()) {
            return None;
        }
        let step = STEP.max((w * h / CELLS).sqrt());
        let size = [w, h].map(|v| (v / step).ceil() as usize);
        let empty = || vec![f32::NEG_INFINITY; size[0] * size[1]];
        let mut out = Self { from: low, step, size, top: empty(), next: empty(), deck: vec![f32::NAN; size[0] * size[1]] };
        covers(model, |t| out.lay(t));
        out.find_decks(decks);
        Some(out)
    }
    fn centre(&self, c: usize) -> [f64; 2] {
        let (i, j) = (c % self.size[0], c / self.size[0]);
        [self.from[0] + (i as f64 + 0.5) * self.step, self.from[1] + (j as f64 + 0.5) * self.step]
    }
    fn cell(&self, [x, z]: [f64; 2]) -> Option<usize> {
        let (i, j) = ((x - self.from[0]) / self.step, (z - self.from[1]) / self.step);
        (i >= 0. && j >= 0. && i < self.size[0] as f64 && j < self.size[1] as f64).then(|| j as usize * self.size[0] + i as usize)
    }
    /// 삼각형이 가운데를 덮는 칸과 거기서의 높이.
    fn under(&self, [a, b, c]: [V; 3], mut each: impl FnMut(usize, f64)) {
        let det = (b[0] - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (b[2] - a[2]);
        if det.abs() < 1e-6 {
            return;
        }
        let span = |k: usize, axis: usize| {
            let (low, high) = (a[k].min(b[k]).min(c[k]), a[k].max(b[k]).max(c[k]));
            let at = |v: f64| (v - self.from[axis]) / self.step - 0.5;
            let first = at(low).ceil().max(0.) as usize;
            let last = (at(high).floor() + 1.).clamp(0., self.size[axis] as f64) as usize;
            first..last
        };
        for j in span(2, 1) {
            let z = self.from[1] + (j as f64 + 0.5) * self.step;
            for i in span(0, 0) {
                let x = self.from[0] + (i as f64 + 0.5) * self.step;
                let u = ((x - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (z - a[2])) / det;
                let v = ((b[0] - a[0]) * (z - a[2]) - (x - a[0]) * (b[2] - a[2])) / det;
                if u >= -1e-6 && v >= -1e-6 && u + v <= 1. + 1e-6 {
                    each(j * self.size[0] + i, a[1] + u * (b[1] - a[1]) + v * (c[1] - a[1]));
                }
            }
        }
    }
    fn lay(&mut self, t: [V; 3]) {
        let mut found = vec![];
        self.under(t, |c, y| found.push((c, y as f32)));
        for (c, y) in found {
            let (top, next) = (&mut self.top[c], &mut self.next[c]);
            if y > *top + SAME as f32 {
                *next = *top;
                *top = y;
            } else if y >= *top - SAME as f32 {
                *top = top.max(y);
            } else {
                *next = next.max(y);
            }
        }
    }
    fn find_decks(&mut self, decks: &LitDecks) {
        let quads = |list: &[[V; 4]]| list.iter().flat_map(|q| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]).collect::<Vec<_>>();
        // 레일보다 승강장만큼 높고 위가 트인 넓은 바닥은 표에 없어도 승강장이다. 용산의 긴 승강장 끝이 그렇다.
        let mut raised = vec![false; self.top.len()];
        for t in quads(&decks.yard) {
            self.under(t, |c, rail| {
                let up = f64::from(self.top[c]) - rail;
                raised[c] |= (0.3..1.6).contains(&up);
            });
        }
        let [w, h] = self.size;
        let near = move |c: usize, r: usize| {
            let (i, j) = (c % w, c / w);
            (j.saturating_sub(r)..(j + r + 1).min(h)).flat_map(move |v| (i.saturating_sub(r)..(i + r + 1).min(w)).map(move |u| v * w + u))
        };
        for c in (0..raised.len()).filter(|c| raised[*c]) {
            if near(c, 1).filter(|n| raised[*n]).count() >= 7 {
                let y = self.top[c];
                near(c, 2).for_each(|n| self.deck[n] = y);
            }
        }
        let mut found = vec![];
        for t in quads(&decks.floors) {
            self.under(t, |c, y| found.push((c, y as f32)));
        }
        found.into_iter().for_each(|(c, y)| self.deck[c] = y);
    }
    fn top(&self, at: [f64; 2]) -> f64 {
        self.cell(at).map_or(f64::NEG_INFINITY, |c| f64::from(self.top[c]))
    }
    fn deck(&self, at: [f64; 2]) -> Option<f64> {
        self.cell(at).map(|c| f64::from(self.deck[c])).filter(|y| !y.is_nan())
    }
    /// 승강장 위에 간판보다 넓은 지붕이 있는가.
    fn roofed(&self, [x, z]: [f64; 2], floor: f64) -> bool {
        let sides: [f64; 5] = [-2., -1., 0., 1., 2.];
        let over = sides.iter().flat_map(|u| sides.map(|v| [x + u, z + v])).filter(|p| self.top(*p) >= floor + HEAD);
        over.count() >= 5
    }
    /// 점 `p`를 지나고 `n`에 수직인 면이 그 칸의 가운데에서 갖는 높이.
    fn level(&self, p: V, n: V) -> Option<(usize, f64)> {
        let c = self.cell([p[0], p[2]])?;
        let [x, z] = self.centre(c);
        Some((c, p[1] - (n[0] * (x - p[0]) + n[2] * (z - p[2])) / n[1]))
    }
    /// 위를 보는 면의 한 점이 하늘을 보는가.
    fn sees_up(&self, p: V, n: V, slack: f64) -> bool {
        let Some((c, y)) = self.level(p, n) else { return true };
        if f64::from(self.top[c]) > y + slack {
            return false;
        }
        self.deck([p[0], p[2]]).is_none_or(|floor| y >= floor + HEAD && self.roofed([p[0], p[2]], floor))
    }
    /// 그 면 바로 밑에 다른 면이 있어 뒤쪽이 보이지 않는가.
    fn lined(&self, p: V, n: V) -> bool {
        self.level(p, n).is_some_and(|(c, y)| (y - 1.2..y - SAME * 1.5).contains(&f64::from(self.next[c])))
    }
    /// `n` 쪽을 보고 선 면의 한 점이 트인 곳을 보는가.
    fn sees_out(&self, p: V, n: V) -> bool {
        let l = n[0].hypot(n[2]);
        let at = |r: f64| [p[0] + n[0] / l * r, p[2] + n[2] / l * r];
        let free = |r: f64| self.top(at(r)) <= p[1] + 0.05;
        let near = self.step * 0.7;
        match self.deck(at(near)).filter(|floor| p[1] > floor - 2.) {
            Some(floor) if p[1] < floor + HEAD => false,
            Some(floor) => {
                let hung = p[1] < floor + LOW_ROOF && p[1] < self.top(at(-0.3)) - 0.6;
                free(near) && !hung && self.roofed(at(-0.3), floor)
            }
            // 처마 밑의 벽도 겉이다.
            None => free(near) || free(1.3),
        }
    }
    /// 상자의 여섯 면 가운데 겉인 것. 면의 차례는 색인의 차례와 같다.
    fn box_faces(&self, m: &[V; 4], slack: f64) -> (u8, f64) {
        let (mut mask, mut below, mut shut, mut area) = (0_u8, 0_u8, false, 0_f64);
        for k in 0..6_usize {
            let (axis, way) = (k / 2, if k % 2 == 0 { 1. } else { -1. });
            let Some(n) = unit(m[axis].map(|v| v * way)) else { continue };
            if n[1] < -0.3 {
                below |= 1_u8 << k;
                continue;
            }
            let (u, v) = (m[(axis + 1) % 3], m[(axis + 2) % 3]);
            let [a, b] = [u, v].map(|s| (length(s) / 2.).ceil().clamp(1., 12.) as usize);
            let mut seen = 0;
            for i in 0..a {
                for j in 0..b {
                    let (s, t) = ((i as f64 + 0.5) / a as f64 - 0.5, (j as f64 + 0.5) / b as f64 - 0.5);
                    let p: V = std::array::from_fn(|c| m[3][c] + m[axis][c] * way * 0.5 + u[c] * s + v[c] * t);
                    seen += usize::from(if n[1] >= 0.3 { self.sees_up(p, n, slack) } else { self.sees_out(p, n) });
                }
            }
            if enough(seen, a * b, n[1]) {
                mask |= 1_u8 << k;
                area += length(u) * length(v);
            } else {
                shut = true;
            }
        }
        // 지붕에 놓인 것의 밑면은 보이지 않으므로 함께 그려 그리기를 줄인다.
        if mask != 0 && !shut && self.rests(m) {
            mask |= below;
        }
        (mask, area)
    }
    /// 밑면이 다른 면에 닿아 있는가. 가운데와 네 귀 쪽을 모두 본다.
    fn rests(&self, m: &[V; 4]) -> bool {
        let half = (0..3).map(|k| m[k][1].abs() / 2.).sum::<f64>();
        let (low, high) = (m[3][1] - half, m[3][1] + half);
        let spots = [[0., 0., 0.], [-0.3, -0.3, -0.3], [0.3, -0.3, 0.3], [-0.3, -0.3, 0.3], [0.3, -0.3, -0.3]];
        spots.into_iter().all(|s| {
            let p = placed(m, s);
            self.cell([p[0], p[2]]).is_some_and(|c| {
                let [top, next] = [self.top[c], self.next[c]].map(f64::from);
                // 높이표에는 저 자신의 윗면도 있다.
                let under = if top >= high - SAME { next } else { top };
                (low - 0.1..low + 0.1).contains(&under)
            })
        })
    }
    /// 상자가 아닌 것은 네 둘레와 위가 모두 트인 곳에 섰을 때만 통째로 겉이다.
    fn stands_out(&self, [low, high]: [V; 2]) -> bool {
        let (x, z) = ((low[0] + high[0]) / 2., (low[2] + high[2]) / 2.);
        let r = self.step * 0.7;
        let around = [[low[0] - r, z], [high[0] + r, z], [x, low[2] - r], [x, high[2] + r]];
        self.top([x, z]) <= high[1] + 0.05
            && around.into_iter().all(|p| {
                self.top(p) <= low[1] + 0.3 && self.deck(p).is_none_or(|floor| low[1] >= floor + HEAD && self.roofed(p, floor))
            })
    }
}
/// 위를 보는 넓은 면은 그 위에 놓인 것들에 얼마쯤 가려진다.
fn enough(seen: usize, all: usize, up: f64) -> bool {
    seen as f64 >= all as f64 * if up.abs() >= 0.3 { 0.4 } else { 0.6 }
}

/// 아래를 가리는 삼각형. 유리도 지붕이므로 센다.
fn covers(model: &Model, mut each: impl FnMut([V; 3])) {
    for d in &model.draws {
        let near = d.range.is_none_or(|r| r.near == 0.);
        let Shape::Standard(g) = &d.shape else { continue };
        if !near || !plain(d) || g.later.is_some() || d.material == Mat::SHADOW {
            continue;
        }
        let boxed = Arc::ptr_eq(g, &UNITS.unit_box);
        let whole = |m: Option<&[V; 4]>, each: &mut dyn FnMut([V; 3])| {
            for n in 0..corners(g) / 3 {
                // 상자의 밑면은 세지 않는다. 세면 저 자신이 받치는 것으로 보인다.
                let face = n / 2;
                if boxed && m.and_then(|m| unit(m[face / 2])).is_some_and(|v| if face % 2 == 0 { v[1] < -0.3 } else { v[1] > 0.3 }) {
                    continue;
                }
                each([0, 1, 2].map(|k| corner(g, 3 * n + k)).map(|p| m.map_or(p, |m| placed(m, p))));
            }
        };
        if d.instances.is_empty() {
            whole(None, &mut each);
            continue;
        }
        // 잘게 나뉜 모형은 지붕이 아니라 물건이다.
        if corners(g) > 900 {
            continue;
        }
        let [low, high] = extent(g);
        for m in d.instances.iter().map(columns) {
            let mut size: V = std::array::from_fn(|k| length(m[k]) * (high[k] - low[k]));
            size.sort_by(f64::total_cmp);
            if size[1] >= THIN {
                whole(Some(&m), &mut each);
            }
        }
    }
}
/// 제자리에 서서 늘 보이는 삼각형.
fn plain(d: &Draw) -> bool {
    d.topology == Topology::Triangles && d.visible && d.node == 0 && d.layers & 1 != 0 && d.poses.is_empty() && d.morph_weights.is_empty()
}

/// 넓은 조합 `KINDS`개만 남기고, 나머지는 남은 것 가운데 자기 안에 드는 가장 큰 것으로 줄인다.
fn settle(masks: &mut [u8], areas: &[f64]) {
    let mut sums: BTreeMap<u8, f64> = BTreeMap::new();
    for (m, a) in masks.iter().zip(areas).filter(|(m, _)| **m != 0) {
        *sums.entry(*m).or_default() += a;
    }
    let mut order: Vec<(u8, f64)> = sums.into_iter().collect();
    order.sort_by(|a, b| b.1.total_cmp(&a.1));
    let kept: Vec<u8> = order.iter().take(KINDS).map(|k| k.0).collect();
    for m in masks {
        if !kept.contains(m) {
            *m = kept.iter().copied().filter(|k| k & !*m == 0).max_by_key(|k| k.count_ones()).unwrap_or(0);
        }
    }
}
/// 조합의 차례로 놓인 인스턴스를 안과 겉의 구간으로 적는다.
fn runs(masks: &[u8], count: u32, boxed: bool) -> [Vec<Part>; 2] {
    let mut out = [vec![], vec![]];
    let mut from = 0;
    for group in masks.chunk_by(|a, b| a == b) {
        let (mask, to) = (group[0], from + group.len() as u32);
        for (side, list) in out.iter_mut().enumerate() {
            let own = |k: u32| u8::from(mask >> k & 1 == 1) == side as u8;
            if !boxed {
                if own(0) {
                    list.push(Part { indices: [0, count], instances: [from, to] });
                }
                continue;
            }
            let mut k = 0;
            while k < 6 {
                let first = k;
                while k < 6 && own(k) {
                    k += 1;
                }
                if k > first {
                    list.push(Part { indices: [first * 6, k * 6], instances: [from, to] });
                }
                k += 1;
            }
        }
        from = to;
    }
    out
}

fn part_instances(l: &Layers, d: &mut Draw, g: &Geometry, slack: f64) {
    let boxed = std::ptr::eq(g, &*UNITS.unit_box);
    let [low, high] = extent(g);
    let judge = |i: &Instance| {
        let m = columns(i);
        if boxed {
            return l.box_faces(&m, slack);
        }
        let mut span = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
        for n in 0..8 {
            let p = placed(&m, std::array::from_fn(|k| if n >> k & 1 == 0 { low[k] } else { high[k] }));
            span = [std::array::from_fn(|k| span[0][k].min(p[k])), std::array::from_fn(|k| span[1][k].max(p[k]))];
        }
        let [w, h, t] = minus(span[1], span[0]);
        if l.stands_out(span) { (63, 2. * (w + t) * h + w * t) } else { (0, 0.) }
    };
    let (mut masks, areas): (Vec<u8>, Vec<f64>) = d.instances.iter().map(judge).unzip();
    if areas.iter().sum::<f64>() < LEAST {
        return;
    }
    settle(&mut masks, &areas);
    let mut order: Vec<usize> = (0..masks.len()).collect();
    order.sort_by_key(|i| masks[*i]);
    d.instances = order.iter().map(|i| d.instances[*i]).collect();
    let masks: Vec<u8> = order.iter().map(|i| masks[*i]).collect();
    let [inside, outside] = runs(&masks, corners(g) as u32, boxed);
    d.night = Some(Arc::new(NightParts { inside, outside, above: f64::NEG_INFINITY }));
}

/// 한 장으로 이은 면은 양쪽에서 보인다. 뒤쪽이 역 안에서 보이는 것은 안으로 둔다. 비치는 지붕(`clear`)은
/// 차례를 그대로 두고, 눈이 그 위에 있을 때만 나누게 한다.
fn part_mesh(l: &Layers, d: &mut Draw, high: f64, slack: f64, clear: bool) {
    let Shape::Standard(shape) = &mut d.shape else { return };
    let Some(g) = Arc::get_mut(shape).filter(|g| g.groups.is_empty() && !g.indices.is_empty()) else { return };
    let tri = |n: usize| [0, 1, 2].map(|k| corner(g, 3 * n + k));
    let normal = |t: &[V; 3]| cross(minus(t[1], t[0]), minus(t[2], t[0]));
    let shares = |a: usize, b: usize| g.indices[3 * a..3 * a + 3].iter().filter(|i| g.indices[3 * b..3 * b + 3].contains(i)).count() >= 2;
    let count = g.indices.len() / 3;
    // 같은 쪽이 이어지는 구간과 겉의 가장 높은 곳.
    let mut stretches: Vec<(bool, [usize; 2])> = vec![];
    let mut crest = f64::NEG_INFINITY;
    let (mut n, mut area) = (0, 0.);
    while n < count {
        let first = tri(n);
        let mut faces = 1;
        let mut outside = false;
        if let Some(up) = unit(normal(&first)) {
            // 네모의 두 삼각형은 함께 정해 비스듬한 금이 가지 않게 한다.
            if n + 1 < count && shares(n, n + 1) && unit(normal(&tri(n + 1))).is_some_and(|v| v[0] * up[0] + v[1] * up[1] + v[2] * up[2] > 0.9) {
                faces = 2;
            }
            let (mut seen, mut all, mut size) = (0, 0, 0.);
            for t in (n..n + faces).map(tri) {
                let across = normal(&t);
                size += length(across) / 2.;
                let long = (0..3).map(|k| length(minus(t[(k + 1) % 3], t[k]))).fold(0., f64::max);
                let parts = (long / 2.).ceil().clamp(1., 6.) as usize;
                for (i, j) in (0..parts).flat_map(|i| (0..parts - i).map(move |j| (i, j))) {
                    let [u, v] = [i, j].map(|k| (k as f64 + 1. / 3.) / parts as f64);
                    let p: V = std::array::from_fn(|k| t[0][k] + u * (t[1][k] - t[0][k]) + v * (t[2][k] - t[0][k]));
                    all += 1;
                    seen += usize::from(if up[1].abs() >= 0.3 {
                        l.sees_up(p, across, slack) && (clear || p[1] < high || l.lined(p, across))
                    } else {
                        !clear && l.sees_out(p, across) && l.sees_out(p, across.map(|v| -v))
                    });
                }
            }
            outside = enough(seen, all, up[1]);
            if outside {
                area += size;
                crest = (n..n + faces).flat_map(tri).map(|p| p[1]).fold(crest, f64::max);
            }
        }
        let end = 3 * (n + faces);
        match stretches.last_mut() {
            Some(last) if last.0 == outside => last.1[1] = end,
            _ => stretches.push((outside, [3 * n, end])),
        }
        n += faces;
    }
    if area < LEAST {
        return;
    }
    let of = |side: bool| stretches.iter().filter(move |s| s.0 == side).map(|s| s.1);
    let part = |[from, to]: [usize; 2]| Part { indices: [from as u32, to as u32], instances: [0, 1] };
    let night = if clear {
        if stretches.len() > TURNS {
            return;
        }
        NightParts { inside: of(false).map(part).collect(), outside: of(true).map(part).collect(), above: crest }
    } else {
        let whole = g.indices.len();
        let list: Vec<u32> = of(false).chain(of(true)).flat_map(|[from, to]| g.indices[from..to].iter().copied()).collect();
        let first = of(false).map(|[from, to]| to - from).sum::<usize>();
        g.indices = list;
        let one = |from: usize, to: usize| if to > from { vec![part([from, to])] } else { vec![] };
        NightParts { inside: one(0, first), outside: one(first, whole), above: f64::NEG_INFINITY }
    };
    d.night = Some(Arc::new(night));
}

/// 역의 모형을 가른다. 인스턴스와 색인의 차례만 바꾸므로 자료는 늘지 않는다.
pub fn part_night(model: &mut Model, kit: &Surfaces, decks: &LitDecks) {
    if crate::material::WEB_LOOK || !decks.open {
        return;
    }
    let Some(l) = Layers::new(model, decks) else { return };
    for d in &mut model.draws {
        if !plain(d) || d.group.is_some() || !d.instance_extra.is_empty() || skyward(d.material) {
            continue;
        }
        // 비치는 것은 차례가 그림을 바꾸므로 한 장으로 이은 면만 나누고, 빛을 받지 않는 것은 나눌 까닭이 없다.
        let m = kit.material(d.material);
        if m.lighting != Lighting::Standard || m.transparent && !d.instances.is_empty() {
            continue;
        }
        // 멀리서만 보이는 꼴은 가까운 꼴과 높이가 조금 다르다.
        let slack = if d.range.is_some_and(|r| r.near > 0.) { 0.3 } else { SAME };
        if d.instances.is_empty() {
            part_mesh(&l, d, decks.middle[1] + 2., slack, m.transparent);
        } else if let Shape::Standard(g) = &d.shape
            && g.later.is_none()
        {
            let g = g.clone();
            part_instances(&l, d, &g, slack);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Material;
    use crate::scene::geometry::P;
    use crate::scene::storefronts::testing::batch;

    /// 바닥이 1.1 m인 섬식 승강장. 지붕은 가운데 40 m에만 있다.
    fn decks(b: &Batch) -> LitDecks {
        LitDecks::new(b, true, 500., &[Apron { left: 2., right: 10., fence: 0. }], [400., 600.], 1.1)
    }
    fn part(indices: [u32; 2], instances: [u32; 2]) -> Part {
        Part { indices, instances }
    }

    /// 지붕 판은 밑면만 안으로 남고, 그 밑의 의자와 지붕 없는 끝의 표지는 그대로 안이다.
    #[test]
    fn only_the_upper_side_of_a_canopy_is_outside() {
        let b = batch();
        b.box_(Mat::BASE, 500., 6., 5., 8., 0.2, 40., 0xffffff_u32);
        b.box_(Mat::BASE, 500., 6., 1.4, 0.5, 0.5, 2., 0xffffff_u32);
        b.box_(Mat::BASE, 560., 6., 4.5, 0.2, 0.6, 1.5, 0xffffff_u32);
        let (decks, kit) = (decks(&b), b.kit.clone());
        let mut model = b.finish();
        part_night(&mut model, &kit, &decks);
        let d = &model.draws[0];
        let NightParts { inside, outside, above } = &**d.night.as_ref().expect("갈리지 않음");
        assert!(*above == f64::NEG_INFINITY);
        assert_eq!(inside[..], [part([0, 36], [0, 2]), part([18, 24], [2, 3])]);
        assert_eq!(outside[..], [part([0, 18], [2, 3]), part([24, 36], [2, 3])]);
        // 지붕이 맨 뒤로 갔다.
        assert!((f64::from(d.instances[2].columns[3][1]) - 5.).abs() < 1e-4);
    }

    /// 두 겹으로 이은 지붕은 위의 겹만 겉이고, 한 겹은 밑에서도 보이므로 안이다.
    #[test]
    fn a_single_sheet_stays_with_the_lamps() {
        for lined in [true, false] {
            let b = batch();
            b.sweep(Mat::BASE, 480., 520., &[P(2., 5.14), P(10., 5.14)], 0xffffff_u32, 1., 3.2);
            if lined {
                b.sweep(Mat::BASE, 480., 520., &[P(2., 5.), P(10., 5.)], 0xffffff_u32, 1., 3.2);
            }
            let (decks, kit) = (decks(&b), b.kit.clone());
            let mut model = b.finish();
            part_night(&mut model, &kit, &decks);
            let d = &model.draws[0];
            assert_eq!(d.night.is_some(), lined);
            let (Some(night), Shape::Standard(g)) = (&d.night, &d.shape) else { continue };
            let half = g.indices.len() as u32 / 2;
            assert_eq!(night.outside[..], [part([half, 2 * half], [0, 1])]);
            assert!(g.indices[half as usize..].iter().all(|i| (g.vertices[*i as usize].position[1] - 5.14).abs() < 1e-3));
        }
    }

    /// 비치는 지붕은 그리는 차례를 바꾸지 않고, 눈이 그 위로 올라가야 나뉜다.
    #[test]
    fn a_clear_roof_keeps_its_order() {
        let b = batch();
        let key = b.kit.set("night-shell-test", Material { transparent: true, opacity: 0.6, ..Material::standard() });
        for y in [5.14, 5.] {
            b.sweep(key, 480., 520., &[P(2., y), P(10., y)], 0xffffff_u32, 1., 3.2);
        }
        let (decks, kit) = (decks(&b), b.kit.clone());
        let mut model = b.finish();
        let Shape::Standard(before) = model.draws[0].shape.clone() else { panic!("다른 형상") };
        let old = before.indices.clone();
        drop(before);
        part_night(&mut model, &kit, &decks);
        let d = &model.draws[0];
        let Shape::Standard(after) = &d.shape else { panic!("다른 형상") };
        assert_eq!(old, after.indices);
        let (night, half) = (d.night.as_ref().expect("갈리지 않음"), old.len() as u32 / 2);
        assert_eq!(night.outside[..], [part([0, half], [0, 1])]);
        assert_eq!(night.inside[..], [part([half, 2 * half], [0, 1])]);
        assert!((night.above - 5.14).abs() < 1e-3);
    }

    /// 굴속의 역은 손대지 않는다.
    #[test]
    fn stations_below_the_ground_stay_whole() {
        let b = batch();
        b.box_(Mat::BASE, 500., 6., 5., 8., 0.2, 40., 0xffffff_u32);
        let decks = LitDecks::new(&b, false, 500., &[], [400., 600.], 1.1);
        let kit = b.kit.clone();
        let mut model = b.finish();
        part_night(&mut model, &kit, &decks);
        assert!(model.draws.iter().all(|d| d.night.is_none()));
    }

    /// 조합이 많아도 그리기는 늘지 않고, 안이던 면이 겉으로 바뀌지 않는다.
    #[test]
    fn rare_faces_fall_back_to_the_lamps() {
        let old: Vec<u8> = (0..64).collect();
        let areas: Vec<f64> = old.iter().map(|m| f64::from(m.count_ones())).collect();
        let mut new = old.clone();
        settle(&mut new, &areas);
        assert!(new.iter().zip(&old).all(|(n, o)| n & !o == 0));
        let mut kinds: Vec<u8> = new.into_iter().filter(|m| *m != 0).collect();
        kinds.sort_unstable();
        kinds.dedup();
        assert!(kinds.len() <= KINDS && kinds.contains(&63));
    }
}
