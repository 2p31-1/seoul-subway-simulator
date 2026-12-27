//! 고가와 나란한 냇물: 부용천에서 군자교까지 이어지는 중랑천, 회룡천, 우이천, 신갈천과 도림천.
//!
//! 자리와 너비는 OSM의 물가에서 뽑는다(`scripts/seoul/streams.py`). 땅의 격자는 32 m라 이 물길이
//! 나오지 않으므로, 땅을 물길만큼 오려 내고 바닥과 둔치와 옹벽을 따로 놓는다. 물 높이는 둑에서
//! 정한 깊이만큼 낮춘 값이다. 깊이와 둔치의 모양은 사진에서 어림했다: 도림천 51932 51944 45840,
//! 부용천 44739 46008 46012, 회룡천 41811 41812, 신갈천 45109 45120.
use super::geometry::Batch;
use super::pits::{Pit, cut};
use super::rail_ground::bank_surface;
use super::rivers::STREAM;
use super::riverside::{RiverCover, stream_level, texel};
use super::stations::lot::{RED_BLOCK, paved};
use super::street_finish::street_materials;
use crate::geom::{Geometry, Vector3, Vertex, v3};
use crate::js;
use crate::material::{KeyMap, Mat};
use crate::model::Draw;
use crate::seoul::city::unzip;
use serde::Deserialize;
use std::sync::LazyLock;

/// 가운데의 자리, 물의 절반 너비, 왼쪽과 오른쪽 둑의 끝, 도로 다리 밑(1)이나 덮인 광장(2)인가.
type Row = (f64, f64, f64, f64, f64, u8);
#[derive(Deserialize)]
struct Course {
    /// 둑에서 물까지.
    depth: f64,
    walled: u8,
    rows: Vec<Row>,
    /// 끝에서 드는 물. 없으면 굴로 들어간다.
    into: Option<String>,
}
static COURSES: LazyLock<Vec<Course>> = LazyLock::new(|| {
    let file = "data/seoul-streams.bin";
    let read = || serde_json::from_slice(&unzip(file)?).map_err(|e| e.to_string());
    read().unwrap_or_else(|e: String| {
        eprintln!("{file}: {e}");
        vec![]
    })
});

/// 중랑천 가의 땅은 적어도 이만큼 물보다 높다. 표고가 물낯이나 둔치를 읽은 자리가 있다.
const LEVEE: f64 = 1.2;
/// 물 높이를 `stream_level`로 정하는 하류의 단면. 가운데와 절반 너비를 128 m 칸마다 둔다.
static LOWER: LazyLock<KeyMap<Key, Vec<[f64; 3]>>> = LazyLock::new(|| {
    let mut out: KeyMap<Key, Vec<[f64; 3]>> = KeyMap::default();
    let courses = COURSES.iter().filter(|c| c.into.as_deref() == Some("중랑천"));
    for &(x, z, half, ..) in courses.flat_map(|c| &c.rows).filter(|r| lower(r.1)) {
        let k = |q: f64| (q / 128.).floor() as i32;
        for (i, j) in (-1..=1).flat_map(|i| (-1..=1).map(move |j| (i, j))) {
            out.entry((k(x) + i, k(z) + j)).or_default().push([x, z, half]);
        }
    }
    out
});
fn lower(z: f64) -> bool {
    z > -16480.
}
/// `levee`가 땅을 돋우는 격자점이 이 자리나 그 32 m 칸의 모서리에 있을 수 있는가.
pub fn has_levee(x: f64, z: f64) -> bool {
    let cell = |q: f64| (q / 128.).floor() as i32;
    (5800. ..9200.).contains(&x) && [-32., 32.].iter().any(|a| [-32., 32.].iter().any(|b| LOWER.contains_key(&(cell(x + a), cell(z + b)))))
}
/// 중랑천 가의 땅이 내려가지 않는 높이. 땅의 격자 한 칸 밖까지다.
pub fn levee(x: f64, z: f64) -> Option<f64> {
    let rows = LOWER.get(&((x / 128.).floor() as i32, (z / 128.).floor() as i32))?;
    rows.iter().any(|[u, v, half]| js::hypot(&[x - u, z - v]) < half + 62.).then(|| stream_level(z) + LEVEE)
}

/// 물길을 가로지른 한 자리.
struct Cut {
    x: f64,
    z: f64,
    left: [f64; 2],
    half: f64,
    /// 둑의 끝. 왼쪽, 오른쪽.
    out: [f64; 2],
    stage: f64,
    /// 도로 다리나 광장의 밑.
    covered: bool,
    /// 둑에서 둑까지 덮어 사람이 다니는 광장이다.
    lid: bool,
    /// 가운데에서 둑의 끝까지, 왼쪽과 오른쪽.
    rows: [[Vector3; ROWS]; 2],
}
const ROWS: usize = 6;
/// 물에서 둑의 끝까지 적어도 이만큼은 남긴다.
const FREEBOARD: f64 = 1.3;
const SIDES: [f64; 2] = [1., -1.];
impl Cut {
    fn at(&self, side: usize, r: f64, y: f64) -> Vector3 {
        let r = r * SIDES[side];
        v3(self.x + self.left[0] * r, y, self.z + self.left[1] * r)
    }
    /// 다른 물이 드는 쪽에는 둑이 없다.
    fn mouth(&self, side: usize) -> bool {
        self.out[side] - self.half < 0.5
    }
    fn shape(&mut self, walled: bool, joined: bool, ground: &dyn Fn(f64, f64) -> f64) {
        let (s, w) = (self.stage, self.half);
        for side in 0..2 {
            let out = self.out[side];
            let edge = self.at(side, out, 0.);
            let edge = ground(edge.x, edge.z);
            let mut rows = if walled {
                [[0., s - 0.7], [w - 3.6, s - 0.6], [w - 3.2, s + 0.45], [w - 1.4, s + 0.5], [w - 0.02, s + 0.6], [w, edge]]
            } else if self.mouth(side) {
                let low = s - 0.5;
                [[0., s - 0.8], [w - 1.8, s - 0.7], [w - 0.3, low], [w - 0.2, low], [w - 0.1, low], [out, low]]
            } else {
                let room = out - w;
                [
                    [0., s - 0.8],
                    [w - 1.8, s - 0.7],
                    [w + 0.6 * js::min(1., room / 2.), s + 0.3],
                    [w + js::min(3.5, 0.4 * room), s + 0.8],
                    [w + js::min(10., 0.6 * room), s + 1.2],
                    [out, edge],
                ]
            };
            if joined && !walled {
                rows[2..5].iter_mut().for_each(|r| r[1] = js::min(r[1], js::max(edge, s - 0.6)));
            }
            self.rows[side] = rows.map(|[r, y]| self.at(side, r, y));
        }
    }
}
struct Reach {
    walled: bool,
    cuts: Vec<Cut>,
    /// 굴의 어귀가 서는 끝.
    caps: [bool; 2],
}

/// 흐르는 쪽으로 높아지지 않게 고른다. 이어지는 자리끼리 평균을 낸다.
fn downhill(levels: &[f64]) -> Vec<f64> {
    let mut pools: Vec<(f64, usize)> = vec![];
    for &y in levels {
        pools.push((y, 1));
        while let [.., a, b] = pools[..] {
            if a.0 >= b.0 {
                break;
            }
            pools.truncate(pools.len() - 2);
            let n = a.1 + b.1;
            pools.push(((a.0 * a.1 as f64 + b.0 * b.1 as f64) / n as f64, n));
        }
    }
    pools.into_iter().flat_map(|(y, n)| std::iter::repeat_n(y, n)).collect()
}
fn averaged(levels: &[f64], reach: usize) -> Vec<f64> {
    let window = |i: usize| &levels[i.saturating_sub(reach)..(i + reach + 1).min(levels.len())];
    (0..levels.len()).map(|i| window(i).iter().sum::<f64>() / window(i).len() as f64).collect()
}

const CELL: f64 = 32.;
type Key = (i32, i32);
fn key(x: f64, z: f64) -> Key {
    ((x / CELL).floor() as i32, (z / CELL).floor() as i32)
}
/// 도림천을 덮은 구로디지털단지역 광장의 둘레. 32 m 격자의 모서리가 열린 물길에 떨어져, 이어서 재면
/// 평평한 광장이 기운 것으로 나온다.
pub fn on_guro_plaza(x: f64, z: f64) -> bool {
    !crate::material::WEB_LOOK && (-6683. ..=-6632.).contains(&x) && (8970. ..=8999.).contains(&z)
}
/// 한 지도의 모든 냇물.
#[derive(Default)]
pub struct Streams {
    reaches: Vec<Reach>,
    /// 단면 둘 사이의 조각이 닿는 칸.
    cells: KeyMap<Key, Vec<(usize, usize)>>,
    /// 물이 만나는 곳에서 두 물길 사이에 남은 땅의 옆면.
    corners: Vec<[Vector3; 4]>,
}
/// 물길에서 본 자리.
struct Spot {
    walled: bool,
    /// 가운데에서 떨어진 거리.
    away: f64,
    half: f64,
    /// 둔치의 바깥 끝.
    terrace: f64,
    stage: f64,
}
impl Streams {
    /// `ground`는 물길을 오려 내기 전의 땅이다.
    pub fn new(ground: impl Fn(f64, f64) -> f64) -> Self {
        Self::over(&COURSES, &ground)
    }
    fn over(courses: &[Course], ground: &dyn Fn(f64, f64) -> f64) -> Self {
        let mut out = Self::default();
        for course in courses.iter().filter(|c| c.rows.len() > 2) {
            let mut cuts: Vec<Cut> = (0..course.rows.len())
                .map(|i| {
                    let (p, q) = (&course.rows[i.saturating_sub(1)], &course.rows[(i + 1).min(course.rows.len() - 1)]);
                    let l = js::hypot(&[q.0 - p.0, q.1 - p.1]);
                    let &(x, z, half, a, b, covered) = &course.rows[i];
                    let left = [(q.1 - p.1) / l, (p.0 - q.0) / l];
                    Cut { x, z, left, half, out: [a, b], stage: 0., covered: covered > 0, lid: covered == 2, rows: Default::default() }
                })
                .collect();
            let level = |c: &Cut, side: usize| {
                let p = c.at(side, js::max(c.out[side], c.half + 2.), 0.);
                ground(p.x, p.z)
            };
            // 이미 낮춘 하류의 땅에서는 재지 않는다.
            let river = course.into.as_deref() == Some("중랑천");
            let joined = |c: &Cut| river && lower(c.z);
            let banks: Vec<f64> = cuts
                .iter()
                .map(|c| if joined(c) { stream_level(c.z) } else { js::min(level(c, 0), level(c, 1)) - course.depth })
                .collect();
            let mut stages = averaged(&downhill(&averaged(&banks, 6)), 4);
            // 둑이 깊이보다 많이 꺼진 곳에서도 물은 둑 밑에 있다. 그 아래로는 더 높아지지 않는다.
            let mut top = f64::INFINITY;
            for (y, bank) in stages.iter_mut().zip(&banks) {
                top = js::min(top, js::min(*y, bank + course.depth - FREEBOARD));
                *y = top;
            }
            // 드는 물과 높이를 맞춘다.
            let end = cuts.last().map(|c| [c.x, c.z]).unwrap();
            let main = course.into.as_ref().and_then(|_| if river { Some(stream_level(end[1])) } else { out.nearest(end) });
            if let Some(main) = main {
                let n = stages.len();
                for (i, y) in stages.iter_mut().enumerate() {
                    let near = 1. - js::min(1., (n - 1 - i) as f64 / 14.);
                    *y = js::max(*y, main) * (1. - near) + main * near;
                }
            }
            for (c, stage) in cuts.iter_mut().zip(stages) {
                c.stage = stage;
                let low = joined(c);
                c.shape(course.walled == 1, low, ground);
            }
            let at = out.reaches.len();
            for (i, pair) in cuts.windows(2).enumerate() {
                let points = || pair.iter().flat_map(|c| c.rows.iter().map(|r| r[ROWS - 1]));
                let reach = |f: fn(&Vector3) -> f64| (js::min_of(points().map(|p| f(&p))) - 12., js::max_of(points().map(|p| f(&p))) + 12.);
                let ((x0, x1), (z0, z1)) = (reach(|p| p.x), reach(|p| p.z));
                let (a, b) = (key(x0, z0), key(x1, z1));
                for k in (a.0..=b.0).flat_map(|u| (a.1..=b.1).map(move |v| (u, v))) {
                    out.cells.entry(k).or_default().push((at, i));
                }
            }
            out.reaches.push(Reach { walled: course.walled == 1, cuts, caps: [true, course.into.is_none()] });
        }
        out.corners = out.corners(ground);
        out
    }
    /// 둑을 튼 단면과 다른 물에 드는 끝에서, 바로 밖이 물길이 아닌 자리에 땅까지 면을 세운다.
    fn corners(&self, ground: &dyn Fn(f64, f64) -> f64) -> Vec<[Vector3; 4]> {
        let mut edges: Vec<([Vector3; 2], [f64; 2])> = vec![];
        for reach in &self.reaches {
            for pair in reach.cuts.windows(2) {
                for side in (0..2).filter(|side| !reach.walled && pair.iter().any(|c| c.mouth(*side))) {
                    let k = SIDES[side] * 0.2;
                    edges.push(([0, 1].map(|i| pair[i].rows[side][ROWS - 1]), pair[0].left.map(|v| v * k)));
                }
            }
            if let Some(c) = reach.cuts.last().filter(|_| !reach.caps[1]) {
                let ahead = [-c.left[1] * 0.2, c.left[0] * 0.2];
                edges.extend(c.rows.iter().flat_map(|r| r.windows(2)).map(|r| ([r[0], r[1]], ahead)));
            }
        }
        let mut out = vec![];
        for ([a, b], [u, v]) in edges {
            let n = js::max(1., js::ceil(js::hypot(&[b.x - a.x, b.z - a.z]) / 0.5));
            let at = |k: f64| v3(a.x + (b.x - a.x) * k, a.y + (b.y - a.y) * k, a.z + (b.z - a.z) * k);
            for i in js::range(0., n) {
                let (p, q) = (at(i / n), at((i + 1.) / n));
                if [p, q].iter().all(|p| self.bed(p.x + u, p.z + v).is_some()) {
                    continue;
                }
                let up = |p: Vector3| v3(p.x, js::max(p.y, ground(p.x, p.z)), p.z);
                if js::max(up(p).y - p.y, up(q).y - q.y) > 0.02 {
                    out.push([p, q, up(q), up(p)]);
                }
            }
        }
        out
    }
    fn nearest(&self, [x, z]: [f64; 2]) -> Option<f64> {
        let all = self.reaches.iter().flat_map(|r| &r.cuts);
        all.min_by(|a, b| js::hypot(&[a.x - x, a.z - z]).total_cmp(&js::hypot(&[b.x - x, b.z - z]))).map(|c| c.stage)
    }
    fn pairs(&self, x: f64, z: f64) -> impl Iterator<Item = (&Reach, &Cut, &Cut)> {
        self.cells.get(&key(x, z)).into_iter().flatten().map(|&(r, i)| {
            let reach = &self.reaches[r];
            (reach, &reach.cuts[i], &reach.cuts[i + 1])
        })
    }
    /// 바닥과 둔치, 또는 덮은 광장의 높이. 물길 밖에는 없다. 그려 놓은 면과 같다.
    pub fn bed(&self, x: f64, z: f64) -> Option<f64> {
        let mut best: Option<f64> = None;
        for (_, p, q) in self.pairs(x, z) {
            if p.lid && q.lid {
                let [a, b, c, d] = lid(p, q);
                if let Some(y) = height([a, b, c], x, z).or_else(|| height([a, c, d], x, z)) {
                    return Some(y);
                }
                continue;
            }
            for side in 0..2 {
                for i in 1..ROWS {
                    let (a, b, c, d) = (p.rows[side][i - 1], q.rows[side][i - 1], q.rows[side][i], p.rows[side][i]);
                    for t in [[a, b, c], [a, c, d]] {
                        if let Some(y) = height(t, x, z) {
                            best = Some(best.map_or(y, |b| js::min(b, y)));
                        }
                    }
                }
            }
        }
        best
    }
    fn on_lid(&self, x: f64, z: f64) -> bool {
        self.pairs(x, z).filter(|(_, p, q)| p.lid && q.lid).any(|(_, p, q)| {
            let [a, b, c, d] = lid(p, q);
            height([a, b, c], x, z).or_else(|| height([a, c, d], x, z)).is_some()
        })
    }
    fn spot(&self, x: f64, z: f64) -> Option<Spot> {
        let mut best: Option<Spot> = None;
        for (reach, p, q) in self.pairs(x, z) {
            let (u, v) = (q.x - p.x, q.z - p.z);
            let t = (((x - p.x) * u + (z - p.z) * v) / (u * u + v * v)).clamp(0., 1.);
            let (dx, dz) = (x - p.x - u * t, z - p.z - v * t);
            let away = js::hypot(&[dx, dz]);
            if best.as_ref().is_some_and(|b| b.away <= away) {
                continue;
            }
            let side = usize::from(dx * p.left[0] + dz * p.left[1] < 0.);
            let half = p.half + (q.half - p.half) * t;
            let room = js::min(p.out[side] - p.half, q.out[side] - q.half);
            let terrace = half + js::min(10., 0.6 * room);
            best = Some(Spot { walled: reach.walled, away, half, terrace, stage: p.stage + (q.stage - p.stage) * t });
        }
        best
    }
    /// 물낯의 높이. 물 위가 아니면 -∞이다.
    pub fn level(&self, x: f64, z: f64) -> f64 {
        let wet = |s: &Spot| s.away < s.half - if s.walled { 3.3 } else { 0. };
        self.spot(x, z).filter(wet).map_or(f64::NEG_INFINITY, |s| s.stage)
    }
    /// 나무는 물과 둔치 길을 비켜 바깥 비탈부터 선다.
    /// 덮은 광장에는 나무가 서지 않지만 좌판처럼 땅에 놓는 것(`radius`가 0.1 m 아래)은 놓인다.
    pub fn planting_clear(&self, x: f64, z: f64, radius: f64) -> bool {
        radius < 0.1 && self.on_lid(x, z) || self.spot(x, z).is_none_or(|s| s.away > radius + if s.walled { s.half + 1. } else { s.terrace })
    }
    /// 땅의 한 칸에서 물길을 오려 낸다. 메시의 가운데가 `(ox, oz)`이다.
    pub fn cut(&self, geometry: &mut Geometry, [ox, oz]: [f64; 2], size: f64) {
        let mut pits = vec![];
        for pair in self.reaches.iter().flat_map(|r| r.cuts.windows(2)) {
            let (p, q) = (&pair[0], &pair[1]);
            if js::abs(p.x - ox) > size / 2. + 80. || js::abs(p.z - oz) > size / 2. + 80. {
                continue;
            }
            for side in 0..2 {
                let (a, b) = (p.rows[side][ROWS - 1], q.rows[side][ROWS - 1]);
                pits.push([[p.x, p.z], [q.x, q.z], [b.x, b.z], [a.x, a.z]]);
            }
        }
        // 칸 전체를 조각마다 훑지 않게, 가까운 조각끼리 묶어 둘레의 세모만 자른다.
        for near in pits.chunks(24) {
            let bound = |k: usize| near.iter().flatten().fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], p| [js::min(a, p[k]), js::max(b, p[k])]);
            let (x, z) = (bound(0), bound(1));
            let source = std::mem::take(&mut geometry.indices);
            let mut rest: Vec<u32> = vec![];
            for t in source.as_chunks::<3>().0 {
                let at = |k: usize, o: f64| t.map(|i| o + f64::from(geometry.vertices[i as usize].position[k]));
                let apart = |v: [f64; 3], [a, b]: [f64; 2]| v.iter().all(|v| *v <= a) || v.iter().all(|v| *v >= b);
                let far = apart(at(0, ox), x) || apart(at(2, oz), z);
                if far { rest.extend(t) } else { geometry.indices.extend(t) }
            }
            if !geometry.indices.is_empty() {
                let holes: Vec<_> = near.iter().map(|p| Pit::over(*p)).collect();
                cut(geometry, &holes, [ox, oz]);
            }
            geometry.indices.extend(rest);
        }
    }
    /// 땅 한 칸에 드는 바닥, 둔치, 옹벽과 물.
    pub fn draw(&self, b: &Batch, inside: &dyn Fn(f64, f64) -> bool) {
        street_materials(&b.kit);
        let mut water = Geometry::default();
        for reach in &self.reaches {
            for (i, pair) in reach.cuts.windows(2).enumerate() {
                let (p, q) = (&pair[0], &pair[1]);
                if !inside((p.x + q.x) / 2., (p.z + q.z) / 2.) {
                    continue;
                }
                for side in 0..2 {
                    strip(b, reach.walled, p, q, side);
                    if reach.walled && !(p.covered || q.covered) {
                        parapet(b, p, q, side, i);
                    }
                }
                if p.lid && q.lid {
                    let [a, d, c, e] = lid(p, q);
                    let (key, color) = RED_BLOCK;
                    paved(b, key, [a, d, c], color);
                    paved(b, key, [a, c, e], color);
                } else if p.lid != q.lid {
                    lid_edge(b, if p.lid { p } else { q }, if p.lid { 1. } else { -1. });
                }
                // 물의 가장자리는 비탈 밑으로 조금 들어간다.
                let k = water.vertices.len() as u32;
                for c in [p, q] {
                    let half = c.half + if reach.walled { -3.25 } else { 0.3 };
                    for side in 0..2 {
                        let v = c.at(side, half, c.stage);
                        water.vertices.push(Vertex::at([v.x, v.y, v.z], [0.; 2]));
                    }
                }
                water.indices.extend([k, k + 1, k + 2, k + 1, k + 3, k + 2]);
            }
            let ends = [(reach.cuts.first(), 1.), (reach.cuts.last(), -1.)];
            for ((c, along), cap) in ends.into_iter().zip(reach.caps) {
                if let Some(c) = c.filter(|c| cap && inside(c.x, c.z)) {
                    portal(b, c, along);
                }
            }
        }
        for &[p, q, r, s] in self.corners.iter().filter(|c| inside(c[0].x, c[0].z)) {
            b.quad(Mat::CEMENT, p, q, r, s, 0x9b978a, 3.);
            b.quad(Mat::CEMENT, q, p, s, r, 0x9b978a, 3.);
        }
        if !water.indices.is_empty() {
            b.push(Draw::new(water.compute_vertex_normals().bound(), STREAM));
        }
    }
}
/// 광장의 윗면. 두 둑의 끝을 잇고, 위에서 보이게 돈다.
fn lid(p: &Cut, q: &Cut) -> [Vector3; 4] {
    let edge = |c: &Cut, side: usize| c.rows[side][ROWS - 1];
    [edge(p, 1), edge(q, 1), edge(q, 0), edge(p, 0)]
}
/// 광장이 끝나는 곳의 보와 난간. `along`은 물이 열린 쪽이 하류면 1이다.
fn lid_edge(b: &Batch, c: &Cut, along: f64) {
    let [l, r] = [0, 1].map(|side| c.rows[side][ROWS - 1]);
    let up = |p: Vector3, y: f64| v3(p.x, p.y + y, p.z);
    let (a, d) = if along > 0. { (r, l) } else { (l, r) };
    b.quad(Mat::CEMENT, up(a, -0.9), up(d, -0.9), up(d, 0.), up(a, 0.), 0x9b978c, 3.);
    b.quad(Mat::CEMENT, up(d, -0.9), up(a, -0.9), up(a, 0.), up(d, 0.), 0x8a867c, 3.);
    for y in [0.15, 0.62, 1.1] {
        b.rod(Mat::STEEL, up(l, y), up(r, y), 0.03, 0x7f8a86, 0.);
    }
    let n = js::ceil(js::hypot(&[r.x - l.x, r.z - l.z]) / 1.6);
    for i in js::through(0., n, 1.) {
        let k = i / n;
        let p = v3(l.x + (r.x - l.x) * k, l.y + (r.y - l.y) * k, l.z + (r.z - l.z) * k);
        b.rod(Mat::STEEL, p, up(p, 1.1), 0.035, 0x7f8a86, 0.);
    }
}
/// 세모 안이면 그 자리의 높이.
fn height([a, b, c]: [Vector3; 3], x: f64, z: f64) -> Option<f64> {
    let area = (b.x - a.x) * (c.z - a.z) - (c.x - a.x) * (b.z - a.z);
    if js::abs(area) < 1e-9 {
        return None;
    }
    let u = ((x - a.x) * (c.z - a.z) - (c.x - a.x) * (z - a.z)) / area;
    let v = ((b.x - a.x) * (z - a.z) - (x - a.x) * (b.z - a.z)) / area;
    (u >= -1e-9 && v >= -1e-9 && u + v <= 1. + 1e-9).then(|| a.y + u * (b.y - a.y) + v * (c.y - a.y))
}
/// 윗면이나 물 쪽이 보이게 도는 네모. `p`에서 `q`로 흐르고 `near`가 물에 가깝다.
fn face(b: &Batch, key: Mat, side: usize, [near, far]: [[Vector3; 2]; 2], color: u32, tile: f64) {
    if side == 0 {
        b.quad(key, near[0], near[1], far[1], far[0], color, tile);
    } else {
        b.quad(key, far[0], far[1], near[1], near[0], color, tile);
    }
}
fn strip(b: &Batch, walled: bool, p: &Cut, q: &Cut, side: usize) {
    let grass = bank_surface(b);
    let (a, c) = (&p.rows[side], &q.rows[side]);
    for i in 1..ROWS {
        let lean = (a[i].y - a[i - 1].y) / js::max(0.05, js::hypot(&[a[i].x - a[i - 1].x, a[i].z - a[i - 1].z]));
        let (key, color, tile) = match (walled, i) {
            (true, 1) => (Mat::CEMENT, 0x5d5a4e, 3.),
            (true, 5) => (Mat::CEMENT, 0x8f8b80, 3.),
            (true, _) => (Mat::CEMENT, 0x9b978a, 3.),
            (_, 1) => (Mat::STONE, 0x6d6a5a, 3.),
            // 풀이 물가까지 내려온다(44739, 46008).
            (_, 2) => (grass, 0x8f9a72, 5.),
            // 비탈이라고 할 수 없게 가파른 곳만 쌓아 올린 벽이다.
            (_, 5) if lean > 1.7 => (Mat::CEMENT, 0x9b978a, 3.),
            (_, 3) => (grass, 0xd9e6b4, 9.),
            _ => (grass, 0xf0f4e2, 14.),
        };
        face(b, key, side, [[a[i - 1], c[i - 1]], [a[i], c[i]]], color, tile);
    }
    // 땅과 맞닿는 곳의 틈을 밑에서 막는다.
    let under = |c: &Cut| c.at(side, c.out[side] + 0.9, c.rows[side][ROWS - 1].y - 0.3);
    face(b, if walled { Mat::CEMENT } else { grass }, side, [[a[ROWS - 1], c[ROWS - 1]], [under(p), under(q)]], 0xd0d0c0, 6.);
}
/// 옹벽 위의 낮은 콘크리트 벽과 군데군데 덮은 덩굴.
fn parapet(b: &Batch, p: &Cut, q: &Cut, side: usize, i: usize) {
    const HIGH: f64 = 0.75;
    const THICK: f64 = 0.3;
    let at = |c: &Cut, r: f64, up: f64| c.at(side, c.half + r, c.rows[side][ROWS - 1].y + up);
    let line = |r: f64, up: f64| [at(p, r, up), at(q, r, up)];
    let ivy = !(i * 7 + side * 5).is_multiple_of(4);
    face(b, Mat::CEMENT, side, [line(0., 0.), line(0., HIGH)], 0xa39f94, 3.);
    face(b, Mat::CEMENT, side, [line(0., HIGH), line(THICK, HIGH)], 0xb2aea3, 3.);
    face(b, Mat::CEMENT, side, [line(THICK, HIGH), line(THICK, -0.3)], 0xa39f94, 3.);
    if ivy {
        // 벽의 윗머리와 물 쪽으로 늘어진 잎.
        let grass = bank_surface(b);
        let hang = 0.35 + 0.2 * js::sin(i as f64 * 1.7);
        face(b, grass, side, [line(-0.07, HIGH - hang), line(-0.1, HIGH + 0.1)], 0x9fb56c, 3.);
        face(b, grass, side, [line(-0.1, HIGH + 0.1), line(THICK + 0.08, HIGH + 0.12)], 0xb4c781, 3.);
        face(b, grass, side, [line(THICK + 0.08, HIGH + 0.12), line(THICK + 0.06, 0.25)], 0x9fb56c, 3.);
    }
}
/// 물길이 굴로 드는 콘크리트 벽. `along`은 물길이 있는 쪽이 하류면 1이다.
fn portal(b: &Batch, c: &Cut, along: f64) {
    let flow = [-c.left[1] * along, c.left[0] * along];
    let ahead = |p: Vector3, d: f64| v3(p.x + flow[0] * d, p.y, p.z + flow[1] * d);
    let top = js::max(c.rows[0][ROWS - 1].y, c.rows[1][ROWS - 1].y) + 0.1;
    // 왼쪽 끝에서 오른쪽 끝으로.
    let foot: Vec<Vector3> = c.rows[0].iter().rev().chain(&c.rows[1][1..]).copied().collect();
    let wall = |key: Mat, a: Vector3, d: Vector3, low: [f64; 2], high: f64, color: u32| {
        let up = |p: Vector3, y: f64| v3(p.x, y, p.z);
        let [a0, d0, d1, a1] = [up(a, low[0]), up(d, low[1]), up(d, high), up(a, high)];
        if along > 0. { b.quad(key, d0, a0, a1, d1, color, 3.) } else { b.quad(key, a0, d0, d1, a1, color, 3.) }
    };
    for pair in foot.windows(2) {
        wall(Mat::CEMENT, pair[0], pair[1], [pair[0].y - 0.2, pair[1].y - 0.2], top, 0x9b978c);
    }
    let half = c.half * 0.7;
    let [a, d] = [0, 1].map(|side| ahead(c.at(side, half, 0.), 0.04));
    let roof = js::min(c.stage + 2.6, top - 0.6);
    if roof > c.stage + 0.3 {
        wall(Mat::BASE, a, d, [c.stage - 0.6; 2], roof, 0x0b0c0c);
    }
}
/// 위성 지표는 이 물길을 웅덩이로 끊어 읽는다. 물은 따로 그리므로 둘레의 물 칸을 풀밭으로 바꾼다.
/// 둑 안을 논으로 읽은 칸도 풀밭이다. 그대로 두면 논두렁이 물 위에 놓인다.
/// `keep`은 이 물길이 드는 큰 물처럼 물로 남길 자리다.
pub fn dry(out: &mut RiverCover, keep: impl Fn(f64, f64) -> bool) {
    for course in COURSES.iter() {
        for &(x, z, half, a, b, _) in course.rows.iter().step_by(2) {
            let bank = js::max(a, b) + 12.;
            let reach = js::ceil(js::max(half + 28., bank) / 16.);
            for i in js::through(-reach, reach, 1.) {
                for j in js::through(-reach, reach, 1.) {
                    let [u, v] = [x + i * 16., z + j * 16.].map(|q| (q / 16.).floor() * 16. + 8.);
                    let (key, id) = texel(u, v);
                    let field = js::hypot(&[u - x, v - z]) < bank;
                    let far = js::max(js::abs(i), js::abs(j)) > js::ceil((half + 28.) / 16.);
                    let wrong = |kind: u8| kind == 1 && !far || kind == 3 && field;
                    if !keep(u, v) && out.cover.tile(key).is_some_and(|t| wrong(t[id])) {
                        let kind = if course.walled == 1 { 0 } else { 4 };
                        out.cover.tile_mut(key).unwrap()[id] = kind;
                        out.shore.tile_mut(key).unwrap()[id] = kind;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::PlaneGeometry;
    use crate::scene::clearance::Clearance;
    use crate::scene::land::Surface;
    use crate::scene::seoul_land::SeoulLand;

    fn hill(x: f64, z: f64) -> f64 {
        60. - (x - 7000.) * 0.001 + js::sin(z * 0.01) * 0.6
    }
    #[test]
    fn water_never_climbs() {
        assert_eq!(downhill(&[5., 3., 4., 2.]), [5., 3.5, 3.5, 2.]);
        let streams = Streams::new(hill);
        assert!(streams.reaches.len() >= 6, "자료가 없다");
        for reach in &streams.reaches {
            for (i, pair) in reach.cuts.windows(2).enumerate() {
                assert!(pair[1].stage <= pair[0].stage + 1e-6 || !reach.caps[1], "{i}");
            }
        }
    }
    /// 단면이 엇갈리면 구멍이 남거나 면이 뒤집힌다.
    #[test]
    fn faces_look_up_and_meet_the_land() {
        let streams = Streams::new(hill);
        for reach in &streams.reaches {
            for pair in reach.cuts.windows(2) {
                for side in 0..2 {
                    let (a, c) = (&pair[0].rows[side], &pair[1].rows[side]);
                    for i in 1..ROWS {
                        for t in [[a[i - 1], c[i - 1], c[i]], [a[i - 1], c[i], a[i]]] {
                            let n = (t[1].z - t[0].z) * (t[2].x - t[0].x) - (t[1].x - t[0].x) * (t[2].z - t[0].z);
                            assert!(n * SIDES[side] > -1e-6, "{} {}: {n}", t[0].x, t[0].z);
                        }
                    }
                    let edge = a[ROWS - 1];
                    if !pair[0].mouth(side) {
                        assert!((edge.y - hill(edge.x, edge.z)).abs() < 1e-9 || edge.z > -16480.);
                    }
                }
            }
        }
    }
    #[test]
    fn the_bed_lies_under_the_water() {
        let streams = Streams::new(hill);
        for reach in &streams.reaches {
            // 맨 끝 단면에서는 조금만 비켜도 물길의 밖이다.
            for c in reach.cuts[..reach.cuts.len() - 1].iter().skip(1).step_by(5).filter(|c| !c.lid) {
                let bed = streams.bed(c.x + 0.01, c.z + 0.01).unwrap();
                let level = streams.level(c.x, c.z);
                assert!((level - c.stage).abs() < 0.5 && (0.2..1.6).contains(&(level - bed)), "{} {}: {bed} {level}", c.x, c.z);
                assert!(!streams.planting_clear(c.x, c.z, 1.));
            }
        }
        assert_eq!(streams.bed(0., 0.), None);
    }
    #[test]
    fn the_land_opens_only_over_the_stream() {
        let streams = Streams::new(hill);
        let at = |g: &Geometry, i: u32| [0, 2].map(|k| f64::from(g.vertices[i as usize].position[k]));
        let area = |g: &Geometry| {
            let size = |t: &[u32; 3]| {
                let [a, b, c] = t.map(|i| at(g, i));
                js::abs((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])) / 2.
            };
            g.indices.as_chunks::<3>().0.iter().map(size).sum::<f64>()
        };
        // 새말역 앞.
        let middle = [7584., -20300.];
        let mut g = PlaneGeometry(&[512., 512., 16., 16.]).rotate_x(-js::PI / 2.);
        let whole = area(&g);
        streams.cut(&mut g, middle, 512.);
        let gone = whole - area(&g);
        assert!((15000. ..35000.).contains(&gone), "{gone}");
        for t in g.indices.as_chunks::<3>().0 {
            let p = t.map(|i| at(&g, i));
            let (x, z) = ((p[0][0] + p[1][0] + p[2][0]) / 3. + middle[0], (p[0][1] + p[1][1] + p[2][1]) / 3. + middle[1]);
            let size = js::abs((p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[2][0] - p[0][0]) * (p[1][1] - p[0][1]));
            assert!(size < 0.05 || streams.bed(x, z).is_none(), "{x} {z}");
        }
    }
    /// 군자교에서 두 물낯의 높이가 같고, 그 위로는 물길 가의 땅이 물보다 높다.
    #[test]
    fn the_lower_river_runs_on_to_the_bridge() {
        use crate::scene::riverside::JOIN;
        let streams = Streams::new(|x, z| js::max(5., levee(x, z).unwrap_or(5.)));
        let end = streams.reaches[0].cuts.last().unwrap();
        assert!(js::abs(end.z - JOIN) < 12. && js::abs(end.stage - stream_level(end.z)) < 0.05, "{} {}", end.z, end.stage);
        for c in streams.reaches[0].cuts.iter().filter(|c| c.z > -16000.) {
            for side in (0..2).filter(|side| !c.mouth(*side)) {
                let rim = c.rows[side][ROWS - 1];
                assert!(rim.y - c.stage > 0.9, "{} {}: {}", c.x, c.z, rim.y - c.stage);
            }
        }
    }
    /// 노선마다 깎인 진짜 땅에서 잰다. 땅의 메시가 둑의 끝에 닿고, 물이 둑을 넘지 않고,
    /// 덮은 광장은 거리의 높이에 있어야 한다.
    #[test]
    fn real_land_meets_the_banks() {
        use crate::course::Course;
        use crate::scene::world::ground::Grounds;
        use crate::seoul::network::{Database, departure, seoul_network};
        use std::sync::Arc;
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
        crate::seoul::city::set_source_dir(root);
        let db = Database::read(&std::fs::read(format!("{root}/data/seoul.json")).unwrap()).unwrap();
        let net = seoul_network(&db);
        let (data, ..) = Grounds::load_files().unwrap();
        for code in ["Kj", "K2", "K1", "KfG", "Kk"] {
            let line = net.iter().find(|l| l.code == code).unwrap();
            let (plan, tracks) = departure(&db, &line.code, 0, 1., None, None);
            let c = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
            let land = SeoulLand::new(&c, &data, &Arc::new(Clearance::new(&c)));
            let streams = &land.surface.streams;
            let mut spots: KeyMap<Key, Vec<[f64; 2]>> = KeyMap::default();
            let (mut wet, mut lids) = (vec![], 0);
            for cut in streams.reaches.iter().flat_map(|r| &r.cuts) {
                for side in 0..2 {
                    let rim = cut.rows[side][ROWS - 1];
                    // 하류의 둑은 `levee`가 받치고, 땅의 격자 사이에서 조금 낮아진다.
                    let least = if lower(cut.z) { LEVEE - 0.4 } else { FREEBOARD - 0.05 };
                    if !cut.mouth(side) && rim.y - cut.stage < least {
                        wet.push(format!("{:.0} {:.0}: {:.2}", cut.x, cut.z, rim.y - cut.stage));
                    }
                    if cut.lid {
                        lids += 1;
                        assert!((land.ground(cut.x, cut.z) - rim.y).abs() < 1., "{} {}", cut.x, cut.z);
                    }
                    let p = cut.at(side, cut.out[side] + 0.5, 0.);
                    if streams.bed(p.x, p.z).is_none() && !land.surface.open(p.x, p.z) {
                        spots.entry(((p.x / 4096.).floor() as i32, (p.z / 4096.).floor() as i32)).or_default().push([p.x, p.z]);
                    }
                }
            }
            assert!(lids > 0 && wet.is_empty(), "{code}: {wet:#?}");
            let (mut seen, mut bad) = (0, vec![]);
            for (key, spots) in spots.iter().filter(|(k, _)| data.raster.contains_key(*k)) {
                let mesh = land.surface.mesh(*key);
                let [ox, oz] = [key.0, key.1].map(|k| (f64::from(k) + 0.5) * 4096.);
                let near: Vec<[Vector3; 3]> = mesh.indices.as_chunks::<3>().0.iter().map(|t| t.map(|i| mesh.vertices[i as usize].p())).collect();
                let mut index: KeyMap<Key, Vec<usize>> = KeyMap::default();
                for (n, t) in near.iter().enumerate() {
                    let bound = |f: fn(&Vector3) -> f64| (js::min_of(t.iter().map(f)), js::max_of(t.iter().map(f)));
                    let ((x0, x1), (z0, z1)) = (bound(|p| p.x), bound(|p| p.z));
                    let (a, b) = (super::key(x0, z0), super::key(x1, z1));
                    for k in (a.0..=b.0).flat_map(|u| (a.1..=b.1).map(move |v| (u, v))) {
                        index.entry(k).or_default().push(n);
                    }
                }
                for [x, z] in spots {
                    let (u, v) = (x - ox, z - oz);
                    let Some(y) = index.get(&super::key(u, v)).into_iter().flatten().find_map(|&n| height(near[n], u, v)) else { continue };
                    seen += 1;
                    if (y - land.surface.land(*x, *z)).abs() > 0.1 {
                        bad.push(format!("{x:.0} {z:.0}: {y:.2}"));
                    }
                }
            }
            println!("{code}: 둑 {seen}곳");
            assert!(seen > 200 && bad.is_empty(), "{code}: {bad:#?}");
        }
    }
}
