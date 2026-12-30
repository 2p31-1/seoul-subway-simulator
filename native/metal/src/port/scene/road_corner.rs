//! 교차로의 모퉁이. 두 도로의 가장자리가 만나는 각진 모서리를 둥근 연석과 보도로 바꾼다. 반지름은 도로
//! 폭에 따라 정한 추정값이고, 옆 모퉁이까지의 거리가 모자라면 줄인다.
use super::campus::TRIANGLE;
use super::geometry::Batch;
use super::road_bank::{self, Banks, Brink};
use super::road_meet::{Meets, Way};
use super::siding_crossing::OPEN;
use super::street_finish::{ASPHALT, SIDEWALK};
use super::subway_entrances::{Entrance, entrances_near};
use crate::geom::*;
use crate::material::Mat;
use std::collections::HashMap;
use std::f64::consts::FRAC_PI_2;
use std::sync::{Arc, LazyLock, RwLock};

/// 도로 가장자리에서 모서리부터 둥근 부분이 시작하는 거리(m).
const SIZES: [f64; 7] = [12., 10., 8., 6., 4.5, 3., 2.];
/// 연석의 폭.
const KERB: f64 = 0.24;
const STEPS: usize = 8;
/// 두 길의 사잇각이 직각보다 좁은 쪽에서는 모퉁이의 보도가 곧은 보도와 겹친다. 두 면이 다투지 않게 이만큼 낮게 깐다.
const LAID: f64 = 0.004;
/// 도로면에서 보도 옆면의 밑까지.
const FOOT: f64 = -0.5;

/// 보도의 폭.
pub fn footway(width: f64) -> f64 {
    if width >= 10. { 2.56 } else { 1.64 }
}
/// 굽은 이음매에서 옆자리 `q`(오른쪽이 양수)의 띠가 이웃 토막의 띠와 만나려면 끝을 토막 밖으로 내밀 거리. 굽은
/// 안쪽에서는 음수다. `turn`은 다음 토막으로 돌아가는 각이고 오른쪽으로 돌면 양수다. 두 끝에서 식이 같다.
pub fn miter(turn: f64, q: f64) -> f64 {
    /// 연석이 접히도록 꺾인 곳에서 내미는 한도.
    const MOST: f64 = 3.;
    (-q * (turn / 2.).tan()).clamp(-MOST, MOST)
}
/// 굽은 이음매에서 `sign`쪽 보도의 끝을 토막 밖으로 내밀 거리. 굽은 길의 바깥쪽에서는 이웃 토막의 보도까지
/// 늘이고, 안쪽에서는 엇갈려 튀어나오는 끝을 자른다.
pub fn walk_past(turn: f64, sign: f64, width: f64, length: f64) -> f64 {
    let (edge, side) = (sign * width * 0.5, footway(width));
    let out = miter(turn, edge + sign * (side + 0.1));
    if out > 0. { out } else { miter(turn, edge + sign * side * 0.5).max(-length * 0.45) }
}
/// 옆길과 모퉁이 사이에 남은 구간에 깔 보도. `past`는 이웃과 맞춘 토막의 두 끝이다. `held`인 끝은 꺾인 마디의 보도로
/// 이어지므로(road_elbow.rs) 짧아도 버리지 않는다.
pub fn walk_run([lo, hi]: [f64; 2], length: f64, [first, last]: [f64; 2], held: [bool; 2]) -> Option<[f64; 2]> {
    let on = held[0] && lo <= 0. || held[1] && hi >= length;
    let (lo, hi) = (if lo <= 0. { first } else { lo.max(first) }, if hi >= length { last } else { hi.min(last) });
    let long = hi - lo;
    // 양쪽이 끊긴 짧은 조각은 보도로 보이지 않는다.
    let scrap = long < 0.03 || !on && (long < 4. && lo > 0.1 && hi < length - 0.1 || long < 2.5 && long < length * 0.4);
    (!scrap).then_some([lo, hi])
}
/// 석계역 7번 출구 앞에서 둥근 모퉁이와 길이 꺾이는 마디 사이에 남는 1.4 m의 보도. 짧다고 버리면 그 자리만 1.6 m 낮은
/// 땅이 드러나고, 앞바닥과 두 보도와 차도에 둘러싸여 걷던 사람이 떨어진다. `ends`는 토막의 두 끝이다.
/// 그리는 쪽에서만 쓴다. `Land::paving`에도 알리면 땅보다 1 m 넘게 높은 보도라서 출구 옆의 보행 바닥이 그 앞에서 끊겨
/// (`exit_walk`의 `way`) 옆에 새 구멍이 난다.
pub fn seokgye_walk([x, z, u, v]: [f64; 4], sign: f64, [lo, hi]: [f64; 2], length: f64, [_, last]: [f64; 2]) -> Option<[f64; 2]> {
    let here = (x - 7694.).hypot(z + 5355.) < 0.5 && (u - 7688.).hypot(v + 5373.) < 0.5;
    (here && sign > 0. && lo > 15. && hi >= length && last - lo > 0.03).then_some([lo, last])
}
/// 둥근 모퉁이가 대신하는 연석의 구간: 오른쪽과 왼쪽. 옆길이 덮는 구간(`Meets::openings`)은 옆길을 0.3 m씩 좁혀
/// 재므로, 모서리에서 옆길 쪽으로도 조금 더 끊어 둘 사이에 연석과 점자 블록의 조각이 남지 않게 한다.
pub fn rounded<'a>(w: &Way, found: impl Iterator<Item = &'a Corner>) -> [Vec<[f64; 2]>; 2] {
    const BEYOND: f64 = 0.8;
    let mut out = [vec![], vec![]];
    for c in found {
        let [s, q] = w.local(c.at);
        for [dx, dz] in c.arms {
            let along = dx * w.dx + dz * w.dz;
            let end = q + (dz * w.dx - dx * w.dz) * c.size;
            if along.abs() > 0.9 && (q.abs() - w.width / 2.).abs() < 0.4 && (end.abs() - w.width / 2.).abs() < 0.8 && (c.level[0] - w.level(s)).abs() < 1.6 {
                let (from, to) = (s - along.signum() * BEYOND, s + along * c.size);
                out[usize::from(q < 0.)].push([from.min(to), from.max(to)]);
            }
        }
    }
    out
}
/// 모서리 하나. 두 가장자리의 방향은 모서리에서 멀어지는 쪽이다.
#[derive(Clone, Copy, Debug)]
pub struct Corner {
    pub at: [f64; 2],
    pub arms: [[f64; 2]; 2],
    pub size: f64,
    /// 모서리와 두 끝의 도로면.
    pub level: [f64; 3],
    /// 두 도로의 보도 폭.
    pub side: [f64; 2],
    /// 두 팔의 끝에서 곧은 보도와의 사이를 메우는가(`wedge`).
    pub fill: [bool; 2],
}
impl Corner {
    /// 모퉁이의 아스팔트와 연석에서 `gap` 안쪽인가.
    pub fn covers(&self, [x, z]: [f64; 2], gap: f64) -> bool {
        const N: usize = 8;
        (0..N).map(|i| (i as f64 / N as f64 * std::f64::consts::TAU).sin_cos()).any(|(s, c)| inside(self.at, self.arms, self.size, [x + s * gap, z + c * gap])) || inside(self.at, self.arms, self.size, [x, z])
    }
    /// 모서리를 원점, 두 팔의 길이를 1로 본 자리.
    fn local(&self, [x, z]: [f64; 2]) -> [f64; 2] {
        let [p, q] = self.arms;
        let (x, z, area) = (x - self.at[0], z - self.at[1], (p[0] * q[1] - p[1] * q[0]) * self.size);
        [(x * q[1] - z * q[0]) / area, (z * p[0] - x * p[1]) / area]
    }
    fn ground(&self, [a, b]: [f64; 2]) -> f64 {
        self.level[0] + (self.level[1] - self.level[0]) * a + (self.level[2] - self.level[0]) * b
    }
    /// `local`의 거꾸로.
    fn spot(&self, [a, b]: [f64; 2]) -> [f64; 2] {
        [0, 1].map(|k| self.at[k] + (self.arms[0][k] * a + self.arms[1][k] * b) * self.size)
    }
    /// 보도 밑의 도로면. 호를 따라서만 오르내리고 바깥으로는 평평하다. 곧은 보도도 옆으로 평평하므로 두 팔의 끝에서
    /// 높이가 같다. `ground`를 그대로 쓰면 바깥쪽 끝이 다른 길의 비탈만큼 어긋난다.
    fn under(&self, [a, b]: [f64; 2]) -> f64 {
        let (s, c) = (1. - a).max(0.).atan2((1. - b).max(0.)).sin_cos();
        self.ground([1. - s, 1. - c])
    }
    /// 두 길이 직각보다 벌어져 만나면 둥근 보도의 끝은 비스듬하고 곧은 보도의 끝은 직각이라, `k`째 팔의 끝에서 그 사이가
    /// 쐐기꼴로 빈다. 그 세모: 팔의 끝, 둥근 보도의 바깥 끝, 곧은 보도의 바깥 끝. 위에서 보이는 쪽이 앞이다.
    fn wedge(&self, k: usize) -> Option<[[f64; 2]; 3]> {
        let [p, q] = self.arms;
        let (cos, sin) = (p[0] * q[0] + p[1] * q[1], (p[0] * q[1] - p[1] * q[0]).abs());
        let wide = self.side[k] + 0.1;
        let (along, out) = (-cos / sin * wide / self.size, wide / sin / self.size);
        let on = |x: f64, y: f64| if k == 0 { [1. + x, y] } else { [y, 1. + x] };
        let [end, near, far] = [on(0., 0.), on(0., share(wide, self.size)), on(along, out)];
        (cos < -0.002).then(|| if k == 0 { [end, near, far] } else { [end, far, near] })
    }
    /// 메우는 쐐기와 그 밑의 도로면.
    fn wedges(&self) -> impl Iterator<Item = ([[f64; 2]; 3], f64)> + '_ {
        (0..2).filter(move |k| self.fill[*k]).filter_map(move |k| Some((self.wedge(k)?, self.level[k + 1])))
    }
    /// 이 점에 모퉁이의 보도가 깔렸으면 그 밑의 도로면. `shapes`의 띠와 같은 자리다.
    pub fn walk(&self, at: [f64; 2]) -> Option<f64> {
        let [a, b] = self.local(at);
        if a < 0. || b < 0. {
            return None;
        }
        let [one, two] = self.side.map(|w| 1. - share(w + 0.1, self.size));
        // 첫 팔 쪽의 폭은 둘째 팔을 따라, 둘째 팔 쪽의 폭은 첫 팔을 따라 잰다.
        let beyond = ((1. - a) / two).hypot((1. - b) / one) >= 1.;
        if a <= 1. && b <= 1. && beyond && !inside(self.at, self.arms, self.size, at) {
            return Some(self.under([a, b]));
        }
        let turn = |[p, q]: [f64; 2], [u, v]: [f64; 2]| (v - q) * (a - p) - (u - p) * (b - q);
        self.wedges().find(|([p, q, r], _)| turn(*p, *q) >= 0. && turn(*q, *r) >= 0. && turn(*r, *p) >= 0.).map(|w| w.1)
    }
    /// 모퉁이의 둘레: 두 팔과 보도의 바깥 가장자리.
    fn outline(&self) -> Vec<[[f64; 2]; 2]> {
        let arms = [[1., 0.], [0., 1.]].map(|end| [self.at, self.spot(end)]);
        arms.into_iter().chain(self.rim().into_iter().map(|line| line.map(|[x, z, _]| [x, z]))).collect()
    }
    /// 보도의 바깥 가장자리를 따라가는 선분들. x, z와 도로면이다.
    pub fn rim(&self) -> Vec<[[f64; 3]; 2]> {
        let [one, two] = self.side.map(|w| share(w + 0.1, self.size));
        let point = |i: usize| {
            let ([a, b], [s, c]) = arc(i * STEPS / 4);
            let at = [a + s * two, b + c * one];
            let [x, z] = self.spot(at);
            [x, z, self.under(at)]
        };
        let round = (0..4).map(|i| [point(i), point(i + 1)]);
        let ends = self.wedges().map(|([_, p, q], y)| [p, q].map(|p| self.spot(p)).map(|[x, z]| [x, z, y]));
        round.chain(ends).collect()
    }
}
/// 팔 길이가 짧으면 보도의 바깥은 호의 중심에서 멈춘다.
fn share(width: f64, size: f64) -> f64 {
    (width / size).min(0.98)
}
/// 이 토막의 가장자리가 다른 토막의 가장자리와 만나는 모서리. 한 모서리는 번호가 작은 토막이 맡는다.
pub fn corners(meets: &Meets, way: u32, others: impl Iterator<Item = u32>) -> Vec<Corner> {
    let r = &meets.ways[way as usize];
    let mut out = vec![];
    let kerbed = |w: &Way| w.main && !w.bridge && !w.freeway;
    if !kerbed(r) {
        return out;
    }
    for i in others {
        let o = &meets.ways[i as usize];
        if !kerbed(o) || o.id <= r.id || r.sine(o) < 0.5 {
            continue;
        }
        for (u, v) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)] {
            // 나뉜 도로의 왼쪽은 가운데 띠다.
            if !(r.divided && u < 0. || o.divided && v < 0.) {
                out.extend(corner(meets, r, o, u, v));
            }
        }
    }
    out
}
/// `r`의 `u`쪽 가장자리와 `o`의 `v`쪽 가장자리.
fn corner(meets: &Meets, r: &Way, o: &Way, u: f64, v: f64) -> Option<Corner> {
    let (a, b) = (r.at(0., u * r.width / 2.), o.at(0., v * o.width / 2.));
    let det = r.dx * o.dz - r.dz * o.dx;
    let (x, z) = (b[0] - a[0], b[1] - a[1]);
    let (s, t) = ((x * o.dz - z * o.dx) / det, (x * r.dz - z * r.dx) / det);
    if !(0. ..r.length).contains(&s) || !(0. ..o.length).contains(&t) {
        return None;
    }
    let own = [r.level(s), o.level(t)];
    if (own[0] - own[1]).abs() > 0.8 {
        return None;
    }
    let at = r.at(s, u * r.width / 2.);
    // 바깥쪽 법선은 (-dz, dx)의 `u`배와 `v`배이다. 두 길은 서로의 바깥으로 뻗는다.
    let along = |w: &Way, n: [f64; 2]| if w.dx * n[0] + w.dz * n[1] > 0. { [w.dx, w.dz] } else { [-w.dx, -w.dz] };
    let normal = |w: &Way, k: f64| [-w.dz * k, w.dx * k];
    let (nr, no) = (normal(r, u), normal(o, v));
    let (p, q) = (along(r, no), along(o, nr));
    let point = |p: [f64; 2], k: f64, n: [f64; 2], m: f64| [at[0] + p[0] * k + n[0] * m, at[1] + p[1] * k + n[1] * m];
    let y = (own[0] + own[1]) / 2.;
    let least = r.width.min(o.width);
    let wanted = if least >= 14. {
        10.
    } else if least >= 10. {
        8.
    } else {
        6.
    };
    // 두 길의 가장자리가 그만큼 뻗고, 그 사이가 빈 땅이어야 한다.
    let fits = |size: f64| {
        [0.35, 0.7, 1.05].iter().all(|k| {
            let d = size * k;
            meets.paved(point(p, d, nr, -0.4), y) && !meets.paved(point(p, d, nr, 0.4), y) && meets.paved(point(q, d, no, -0.4), y) && !meets.paved(point(q, d, no, 0.4), y)
        }) && !meets.paved(point(p, size * 0.5, q, size * 0.5), y)
    };
    // 지하 출구의 계단과 앞바닥까지 아스팔트가 파고들면 더 작게 돈다(청구 3번).
    let doors: Vec<_> = entrances_near(at[0], at[1]).filter(|e| (e.x - at[0]).hypot(e.z - at[1]) < 30.).flat_map(court).collect();
    let free = |size: f64| !doors.iter().any(|d| inside(at, [p, q], size, *d));
    let slope = |w: &Way, d: [f64; 2]| (w.b - w.a) / w.length * if w.dx * d[0] + w.dz * d[1] > 0. { 1. } else { -1. };
    let shape = |size: f64| {
        // 두 길의 높이는 모서리에서 조금 다르다. 팔의 끝에서는 그 길의 높이라야 곧은 보도와 턱이 없다.
        let level = [y, own[0] + slope(r, p) * size, own[1] + slope(o, q) * size];
        let mut corner = Corner { at, arms: [p, q], size, level, side: [footway(r.width), footway(o.width)], fill: [false; 2] };
        // 면이 위를 보게 두 팔의 차례를 맞춘다.
        if p[0] * q[1] - p[1] * q[0] < 0. {
            corner.arms.swap(0, 1);
            corner.level.swap(1, 2);
            corner.side.swap(0, 1);
        }
        // 다른 길의 차도가 지나는 자리는 메우지 않는다. 세모의 안쪽 네 점에서 본다.
        const SPOTS: [[f64; 3]; 4] = [[0.1, 0.45, 0.45], [0.02, 0.94, 0.04], [0.02, 0.04, 0.94], [0.4, 0.3, 0.3]];
        corner.fill = [0, 1].map(|k| {
            corner.wedge(k).is_some_and(|w| {
                let on = |s: &[f64; 3]| corner.spot([0, 1].map(|n| w[0][n] * s[0] + w[1][n] * s[1] + w[2][n] * s[2]));
                SPOTS.iter().all(|s| !meets.paved(on(s), y))
            })
        });
        corner
    };
    // 측선이 건너는 길에서는 모퉁이의 연석과 보도가 레일을 덮지 않게 더 작게 돌거나 두지 않는다. 모퉁이가 없으면 곧은
    // 연석과 보도가 `OPEN`에서 끊긴다(siding_crossing.rs). 송탄 남쪽에서 측선 옆의 길이 선로 앞의 길에 붙는 두 자리가 그랬다.
    let sizes = SIZES.into_iter().filter(|s| *s <= wanted && fits(*s) && free(*s));
    // 모서리의 높이는 건너는 자리의 도로면보다 비탈만큼 낮을 수 있어, 측선에 가까운 팔의 높이와 견준다.
    let level = |c: &Corner, at: [f64; 2]| c.ground(c.local(at).map(|v| v.clamp(0., 1.)));
    sizes.map(shape).find(|c| !meets.by_siding(&c.outline(), &|at| level(c, at), OPEN))
}

/// 출구의 발자국과 그 앞바닥을 0.8 m 안쪽 간격으로 덮는 점들.
fn court(e: &Entrance) -> Vec<[f64; 2]> {
    let (s, c) = e.yaw.sin_cos();
    let (half, front, back) = (e.width / 2. + 0.3, -e.length / 2. - e.apron[2].min(2.4), e.length / 2.);
    let spread = |a: f64, b: f64| {
        let n = ((b - a) / 0.8).ceil().max(1.);
        (0..=n as usize).map(move |i| a + (b - a) * i as f64 / n)
    };
    let place = |u: f64, v: f64| [e.x + c * u + s * v, e.z - s * u + c * v];
    spread(-half, half).flat_map(|u| spread(front, back).map(move |v| (u, v))).map(|(u, v)| place(u, v)).collect()
}
/// 모서리와 호 사이의 아스팔트와 연석 위인가.
fn inside(at: [f64; 2], [p, q]: [[f64; 2]; 2], size: f64, [x, z]: [f64; 2]) -> bool {
    let (x, z, area) = (x - at[0], z - at[1], (p[0] * q[1] - p[1] * q[0]) * size);
    let (a, b) = ((x * q[1] - z * q[0]) / area, (z * p[0] - x * p[1]) / area);
    let edge = 1. - KERB / size;
    a >= 0. && b >= 0. && a <= 1. && b <= 1. && (1. - a).hypot(1. - b) > edge
}

/// 모서리를 원점, 두 팔을 x축과 z축의 1로 둔 모양. 호는 두 팔의 끝에서 가장자리에 닿는다.
struct Shapes {
    paving: Arc<Geometry>,
    kerb: Arc<Geometry>,
    walk: Arc<Geometry>,
}
fn arc(i: usize) -> ([f64; 2], [f64; 2]) {
    let (s, c) = (FRAC_PI_2 * i as f64 / STEPS as f64).sin_cos();
    ([1. - s, 1. - c], [s, c])
}
/// 셰이더는 음수 u를 보고 세계 좌표의 무늬를 쓴다.
fn flat(faces: &[[[f64; 3]; 3]]) -> Arc<Geometry> {
    let vertices = faces.iter().flatten().map(|p| Vertex::at(*p, [-1., 0.])).collect();
    Arc::new(Geometry { vertices, ..Geometry::default() }.compute_vertex_normals().bound())
}
/// 호에서 바깥으로 `from`부터 `to`까지의 띠. 윗면과 안쪽, 바깥쪽 옆면.
fn ring(from: [f64; 2], to: [f64; 2], top: f64, foot: f64) -> Arc<Geometry> {
    let point = |i: usize, out: [f64; 2], y: f64| {
        let ([x, z], [s, c]) = arc(i);
        // 첫 팔의 끝에서는 z쪽, 둘째 팔의 끝에서는 x쪽이 바깥이다.
        [x + s * out[1], y, z + c * out[0]]
    };
    let mut faces = vec![];
    let mut quad = |a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3]| faces.extend([[a, b, c], [a, c, d]]);
    for i in 0..STEPS {
        let [a, b] = [point(i, from, top), point(i + 1, from, top)];
        let [c, d] = [point(i, to, top), point(i + 1, to, top)];
        let low = |p: [f64; 3]| [p[0], foot, p[2]];
        quad(a, b, d, c);
        quad(low(a), low(b), b, a);
        quad(low(d), low(c), c, d);
    }
    flat(&faces)
}
fn shapes(size: f64, side: [f64; 2]) -> Arc<Shapes> {
    type Cache = HashMap<[u64; 3], Arc<Shapes>>;
    static CACHE: LazyLock<RwLock<Cache>> = LazyLock::new(RwLock::default);
    let key = [size, side[0], side[1]].map(f64::to_bits);
    if let Some(found) = CACHE.read().unwrap().get(&key) {
        return found.clone();
    }
    let kerb = [share(KERB, size); 2];
    let fan: Vec<_> = (0..STEPS)
        .map(|i| {
            let ([a, b], [c, d]) = (arc(i).0, arc(i + 1).0);
            [[0., 0., 0.], [c, 0., d], [a, 0., b]]
        })
        .collect();
    let made = Arc::new(Shapes {
        paving: flat(&fan),
        kerb: ring([0.; 2], kerb, 0.169, -0.25),
        walk: ring(kerb, side.map(|w| share(w + 0.1, size)), 0.135, FOOT),
    });
    CACHE.write().unwrap().entry(key).or_insert(made).clone()
}
/// 세모에서 볼록한 네모(위에서 봄)를 뺀 조각들. 높이는 모서리를 따라 잇는다.
fn outside(face: [[f64; 3]; 3], hole: &[[f64; 2]; 4]) -> Vec<[[f64; 3]; 3]> {
    let turn: f64 = (0..4).map(|i| (hole[i], hole[(i + 1) % 4])).map(|([a, b], [c, d])| a * d - c * b).sum();
    let mut left = face.to_vec();
    let mut out = vec![];
    for i in 0..4 {
        let ([a, b], [c, d]) = (hole[i], hole[(i + 1) % 4]);
        // 네모의 안쪽이 양수.
        let side = |p: &[f64; 3]| ((c - a) * (p[2] - b) - (d - b) * (p[0] - a)) * turn.signum();
        let half = |sign: f64| {
            let mut kept = vec![];
            for (k, p) in left.iter().enumerate() {
                let q = &left[(k + 1) % left.len()];
                let (u, v) = (side(p) * sign, side(q) * sign);
                if u >= 0. {
                    kept.push(*p);
                }
                if u * v < 0. {
                    kept.push(std::array::from_fn(|n| p[n] + (q[n] - p[n]) * u / (u - v)));
                }
            }
            kept
        };
        let (cut, rest) = (half(-1.), half(1.));
        out.extend((2..cut.len()).map(|k| [cut[0], cut[k - 1], cut[k]]));
        left = rest;
        if left.len() < 3 {
            break;
        }
    }
    out
}
/// 이 모퉁이에만 있는 보도의 세모들. 높이는 `Corner::ground`에서 잰다. 두 끝을 곧은 보도의 높이에 맞추고, 그 사이의 쐐기를
/// 메우고, 지하 출구의 계단 구멍을 비운다. 셋 다 필요 없으면 없다.
fn walk_faces(walk: &Geometry, c: &Corner, wells: &[[[f64; 2]; 4]]) -> Option<Vec<[[f64; 3]; 3]>> {
    /// 이보다 작은 높이 차는 고치지 않는다.
    const FLUSH: f64 = 0.003;
    let ([p, q], size) = (c.arms, c.size);
    let area = p[0] * q[1] - p[1] * q[0];
    let holes = wells.iter().map(|well| {
        well.map(|[x, z]| {
            let (x, z) = ((x - c.at[0]) / size, (z - c.at[1]) / size);
            [(x * q[1] - z * q[0]) / area, (z * p[0] - x * p[1]) / area]
        })
    });
    // 쐐기의 바깥 가장자리에는 둥근 보도처럼 옆면을 세운다. 땅이 보도보다 낮은 곳에서 윗면만 떠 보이지 않게 한다.
    let wedges: Vec<_> = c
        .wedges()
        .flat_map(|(w, y)| {
            let [top, low] = [road_bank::TOP, FOOT].map(|h| w.map(|[a, b]| [a, h + y - c.ground([a, b]), b]));
            [top, [low[1], low[2], top[2]], [low[1], top[2], top[1]]]
        })
        .collect();
    let far = wedges.iter().flatten().flat_map(|p| [p[0], p[2]]).fold(1., f64::max) + 0.3;
    let near = |hole: &[[f64; 2]; 4]| (0..2).all(|k| hole.iter().any(|p| p[k] < far) && hole.iter().any(|p| p[k] > -0.3));
    let holes: Vec<_> = holes.filter(near).collect();
    let rise = |[a, _, b]: [f64; 3]| c.under([a, b]) - c.ground([a, b]);
    let ring = || walk.vertices.as_chunks::<3>().0.iter().map(|t| [0, 1, 2].map(|i| t[i].position.map(f64::from)));
    if holes.is_empty() && wedges.is_empty() && ring().flatten().all(|p| rise(p).abs() < FLUSH) {
        return None;
    }
    // 걸음마다 윗면, 안쪽, 바깥쪽이 두 장씩이다(`ring`). 안쪽 옆면은 연석 속에 묻혀 있어 놓지 않는다.
    let seen = ring().enumerate().filter(|(i, _)| !matches!(i % 6, 2 | 3)).map(|(_, t)| t);
    let faces = seen.map(|t| t.map(|p| [p[0], p[1] + rise(p), p[2]])).chain(wedges).collect();
    let cut = |faces: Vec<[[f64; 3]; 3]>, hole| faces.into_iter().flat_map(|f| outside(f, hole)).collect();
    Some(holes.iter().fold(faces, cut))
}
/// 세모 한 장. 모퉁이마다 모양을 따로 만들면 그리는 횟수가 모퉁이 수만큼 늘어나므로, 한 세모를 늘여 놓는다.
pub(super) fn sheet(batch: &Batch, key: Mat, [a, b, c]: [Vector3; 3], tone: u32) {
    let (u, v) = (*b.clone().sub(a), *c.clone().sub(a));
    let mut normal = *Vector3::default().cross_vectors(u, v);
    if normal.length() < 1e-6 {
        return;
    }
    normal.normalize();
    // `TRIANGLE`의 꼭짓점은 원점, z축의 1, x축의 1이다.
    let m = *Matrix4::new().make_basis(v, normal, u).set_position(a.x, a.y, a.z);
    batch.add(&TRIANGLE, key, &m, tone);
}
/// `wells`: 둘레에 있는 지하 출구의 계단 구멍.
pub fn place(pavement: &Batch, street: &Batch, c: &Corner, wells: &[[[f64; 2]; 4]]) {
    let [p, q] = c.arms;
    let arm = |d: [f64; 2], y: f64| v3(d[0] * c.size, y - c.level[0], d[1] * c.size);
    let basis = *Matrix4::new().make_basis(arm(p, c.level[1]), v3(0., 1., 0.), arm(q, c.level[2]));
    let at = |y: f64| *basis.clone().set_position(c.at[0], c.level[0] + y, c.at[1]);
    let shapes = shapes(c.size, c.side);
    pavement.add(&shapes.paving, ASPHALT, &at(0.), 0xe6e6e5);
    street.add(&shapes.kerb, Mat::BASE, &at(0.), 0xc6c4bd);
    let tone = super::props::placing::paving(v3(c.at[0], 0., c.at[1])).blocks;
    match walk_faces(&shapes.walk, c, wells) {
        Some(faces) => {
            for face in faces {
                let place = |[a, y, b]: [f64; 3]| {
                    let [x, z] = c.spot([a, b]);
                    v3(x, c.ground([a, b]) + y - LAID, z)
                };
                sheet(street, SIDEWALK, face.map(place), tone);
            }
        }
        None => street.add(&shapes.walk, SIDEWALK, &at(-LAID), tone),
    }
}
/// 모퉁이 보도의 바깥 가장자리에서 땅까지 비탈을 놓는다. 곧은 보도의 바깥에 놓는 것과 같다(road_bank.rs).
pub fn bank(banks: &mut Banks, c: &Corner, ground: &dyn Fn(f64, f64) -> f64, taken: &dyn Fn(f64, f64) -> bool) {
    for [a, b] in c.rim() {
        let long = (b[0] - a[0]).hypot(b[1] - a[1]);
        if long < 0.02 {
            continue;
        }
        let (dx, dz) = ((b[0] - a[0]) / long, (b[1] - a[1]) / long);
        // 바깥은 두 길이 만나는 모서리의 반대쪽이다.
        let sign = ((b[1] - c.at[1]) * dx - (b[0] - c.at[0]) * dz).signum();
        let at = |t: f64, q: f64, y: f64| v3(a[0] + dx * t - dz * q, a[2] + (b[2] - a[2]) * (t / long).clamp(0., 1.) + y, a[1] + dz * t + dx * q);
        // 선분은 둥근 가장자리보다 조금 바깥을 지난다. 그 틈이 없게 보도 윗면의 바로 밑으로 물린다.
        banks.add(&Brink { at: &at, edge: -sign * 0.02 * c.size, sign, top: road_bank::TOP - 0.01, ground, taken }, 0., long);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::road_meet::tests::{divided, meets, with_sidings};

    /// 군용선 남쪽 건널목(6630, 53817)의 두 길. 옆길의 서쪽 모퉁이는 6 m로 돌면 레일을 덮어 두지 않고, 선로에서 먼 동쪽
    /// 모퉁이는 그대로다. 다리 밑이나 고가의 측선은 막지 않는다.
    #[test]
    fn a_corner_keeps_off_the_siding() {
        let roads = || {
            meets(&[
                [6616., 53818., 6631., 53817., 7., 1., 1.],
                [6631., 53817., 6637.6, 53815.8, 7., 1., 1.],
                [6637.6, 53815.8, 6650., 53817., 7., 1., 1.],
                [90000., 90000., 90030., 90000., 7., 1., 1.],
                [6624.4, 53775.9, 6637.6, 53815.8, 6., 1., 1.],
            ])
        };
        let siding = [[6632., 53823.5, 6630.5, 53817.4], [6630.5, 53817.4, 6627.9, 53809.9], [6627.9, 53809.9, 6622.8, 53794.4]];
        let found = |m: Meets| -> Vec<Corner> { (0..5).flat_map(|i| corners(&m, i, (0..5).filter(move |o| *o != i))).collect() };
        let before = found(roads());
        let near = |c: &Corner| siding.iter().any(|[a, b, u, v]| (0..=40).map(|i| f64::from(i) / 40.).any(|t| c.walk([a + (u - a) * t, b + (v - b) * t]).is_some()));
        assert!(before.len() == 2 && before.iter().filter(|c| near(c)).count() == 1, "{before:?}");
        let after = found(with_sidings(roads(), &siding, -0.6));
        assert!(after.len() == 1 && !near(&after[0]) && after[0].size == 6., "{after:?}");
        for bed in [-8., 6.] {
            assert_eq!(found(with_sidings(roads(), &siding, bed)).len(), 2, "{bed}");
        }
    }
    /// 모퉁이의 비탈이 보도의 바깥에서 시작해 땅에서 끝나고, 보도와 차도 위로 나오지 않는다.
    #[test]
    fn the_bank_of_a_corner_runs_out_to_the_ground() {
        let m = divided();
        let found: Vec<Corner> = (0..8).flat_map(|i| corners(&m, i, (0..8).filter(move |o| *o != i))).collect();
        assert_eq!(found.len(), 4);
        for c in &found {
            let mut banks = Banks::default();
            bank(&mut banks, c, &|_, _| -0.3, &|_, _| false);
            let points = banks.points();
            let (high, low) = points.iter().fold((f64::NEG_INFINITY, f64::INFINITY), |(h, l), p| (h.max(p.y), l.min(p.y)));
            assert!((high - road_bank::TOP + 0.01).abs() < 1e-6 && (-0.36..-0.3).contains(&low), "{low} {high}");
            // 아스팔트를 덮지 않는다.
            assert!(points.iter().all(|p| !c.covers([p.x, p.z], 0.)), "{c:?}");
        }
    }

    /// 굽은 이음매의 두 토막에서 늘이거나 줄인 끝이 한 점에서 만난다. 예전에는 부호가 뒤집혀 바깥쪽 보도가
    /// 벌어지고 안쪽 난간이 엇갈렸다(구로 남쪽의 굽은 고가).
    #[test]
    fn the_edges_of_a_bend_meet() {
        // 구로 남쪽 고가의 두 토막.
        let guro = [[-8570., 7186.], [-8590., 7206.], [-8603., 7226.]];
        let right = [[0., 0.], [30., 0.], [55., 14.]];
        for [a, b, c] in [guro, right, [guro[2], guro[1], guro[0]]] {
            let way = |p: [f64; 2], q: [f64; 2]| {
                let length = (q[0] - p[0]).hypot(q[1] - p[1]);
                (p, [(q[0] - p[0]) / length, (q[1] - p[1]) / length], length)
            };
            let at = |(p, d, _): ([f64; 2], [f64; 2], f64), t: f64, q: f64| [p[0] + d[0] * t - d[1] * q, p[1] + d[1] * t + d[0] * q];
            let (one, two) = (way(a, b), way(b, c));
            let turn = (one.1[0] * two.1[1] - one.1[1] * two.1[0]).asin();
            for q in [-6., -3.5, 3.5, 6.] {
                let (end, start) = (at(one, one.2 + miter(turn, q), q), at(two, -miter(turn, q), q));
                assert!((end[0] - start[0]).hypot(end[1] - start[1]) < 1e-9, "{q} {end:?} {start:?}");
            }
        }
    }
    /// 옆길과 마디 사이에 남은 짧은 보도는 마디에서 모퉁이로 이어질 때만 남는다.
    #[test]
    fn a_short_walk_stays_where_it_leads_round_the_bend() {
        let run = |held| walk_run([10.8, 12.2], 12.2, [0., 12.2], held);
        assert_eq!(run([false; 2]), None);
        assert_eq!(run([true, false]), None);
        assert_eq!(run([false, true]), Some([10.8, 12.2]));
        assert_eq!(walk_run([0., 0.02], 12.2, [0., 12.2], [true, false]), None);
    }
    /// 석계역 7번 출구 앞의 짧은 보도는 여느 규칙으로는 버려지지만 남는다. 다른 토막과 길의 건너편은 그대로다.
    #[test]
    fn the_short_walk_before_seokgye_seven_stays() {
        let (ends, length) = ([7694., -5355., 7688., -5373.], 18.97);
        let (run, past) = ([17.36, length], [0., 18.73]);
        assert_eq!(walk_run(run, length, past, [false; 2]), None);
        assert_eq!(seokgye_walk(ends, 1., run, length, past), Some([17.36, 18.73]));
        assert_eq!(seokgye_walk(ends, -1., run, length, past), None);
        assert_eq!(seokgye_walk(ends, 1., [0., 4.], length, past), None);
        assert_eq!(seokgye_walk([7688., -5373., 7685., -5384.], 1., run, length, past), None);
    }
    /// 비스듬히 만나는 두 비탈길의 네 모퉁이에서 둥근 보도와 곧은 보도 사이에 빈 쐐기도 턱도 없다. 예전에는 벌어진 쪽에
    /// 틈이 남고(건대입구 2번 출구 앞), 두 길의 높이 차의 절반이 턱으로 남았다.
    #[test]
    fn the_walk_of_a_corner_meets_the_straight_walks() {
        // 지하철 출구가 없는 먼 자리.
        const O: f64 = 90000.;
        let mut m = meets(&[[O - 40., O, O + 40., O, 7., 1., 1.], [O - 20., O - 34.64, O + 20., O + 34.64, 7., 1., 1.]]);
        (m.ways[0].a, m.ways[0].b, m.ways[1].a, m.ways[1].b) = (0., 2., 1.2, 0.4);
        let found = corners(&m, 0, 1..2);
        assert_eq!(found.len(), 4);
        let mut wedges = 0;
        for c in &found {
            for k in 0..2 {
                let (arm, other) = (c.arms[k], c.arms[1 - k]);
                let w = m.ways.iter().find(|w| (w.dx * arm[0] + w.dz * arm[1]).abs() > 0.99).unwrap();
                let cos = arm[0] * other[0] + arm[1] * other[1];
                let sin = (1. - cos * cos).sqrt();
                let own = w.level(w.local([0, 1].map(|n| c.at[n] + arm[n] * c.size))[0]);
                let check = |at: [f64; 2]| {
                    let y = c.walk(at);
                    assert!(y.is_some_and(|y| (y - own).abs() < 0.01), "{k} {at:?}: {y:?} {own}");
                };
                for q in [0.4, 0.8, 1.2, 1.6] {
                    // 둥근 보도의 끝을 따라서, 그리고 벌어진 쪽에서는 곧은 보도가 시작하는 선의 2 cm 앞에서.
                    check([0, 1].map(|n| c.at[n] + arm[n] * (c.size - 0.001) + other[n] * q));
                    if cos < 0. {
                        check([0, 1].map(|n| c.at[n] + arm[n] * (c.size - 0.02) + (other[n] - cos * arm[n]) / sin * q));
                    }
                }
                let Some([end, p, q]) = c.wedge(k) else { continue };
                wedges += 1;
                assert!(c.fill[k]);
                let faces = walk_faces(&shapes(c.size, c.side).walk, c, &[]).unwrap();
                for [a, b] in [p, q] {
                    let top = c.level[k + 1] + road_bank::TOP - c.ground([a, b]);
                    assert!(faces.iter().flatten().any(|v| (v[0] - a).hypot(v[2] - b) < 1e-6 && (v[1] - top).abs() < 1e-6), "{k} {a} {b}");
                }
                // 바깥 가장자리의 옆면은 두 장이고, 모서리의 반대쪽을 본다.
                let on = |v: &[f64; 3]| [p, q].iter().any(|[a, b]| (v[0] - a).hypot(v[2] - b) < 1e-6);
                let side: Vec<_> = faces.iter().filter(|t| t.iter().all(on)).collect();
                assert_eq!(side.len(), 2, "{k}");
                for t in side {
                    let [u, v] = [1, 2].map(|i| [0, 1, 2].map(|n| t[i][n] - t[0][n]));
                    let out = [u[1] * v[2] - u[2] * v[1], u[0] * v[1] - u[1] * v[0]];
                    assert!(out[0] * p[0] + out[1] * p[1] > out[0] * end[0] + out[1] * end[1], "{k} {out:?}");
                    let deep = t.iter().map(|v| v[1]).fold(f64::INFINITY, f64::min);
                    assert!(deep < -0.3, "{k} {deep}");
                }
            }
        }
        assert_eq!(wedges, 4);
    }
    /// 모서리와 호 사이만 아스팔트다.
    #[test]
    fn the_blacktop_of_a_corner_lies_outside_its_arc() {
        let at = |x: f64, z: f64| inside([5., 5.], [[1., 0.], [0., 1.]], 10., [5. + x, 5. + z]);
        assert!(at(0.5, 0.5) && at(9., 0.02) && at(2.5, 2.5));
        assert!(!at(4., 4.) && !at(-0.5, 0.5) && !at(11., 0.1) && !at(5., 2.));
    }
    #[test]
    fn four_round_corners() {
        let m = divided();
        let found: Vec<Corner> = (0..8).flat_map(|i| corners(&m, i, (0..8).filter(move |o| *o != i))).collect();
        assert_eq!(found.len(), 4, "{found:?}");
        for c in &found {
            // 바깥 네 귀퉁이.
            assert!((c.at[0].abs() - 11.175).abs() < 0.01 && (c.at[1].abs() - 7.5).abs() < 0.01, "{c:?}");
            assert!(c.arms.iter().all(|a| a[0] * c.at[0] + a[1] * c.at[1] > 0.), "{c:?}");
        }
    }
    #[test]
    fn the_walk_leaves_the_hole_open() {
        let area = |t: &[[f64; 3]; 3]| ((t[1][0] - t[0][0]) * (t[2][2] - t[0][2]) - (t[1][2] - t[0][2]) * (t[2][0] - t[0][0])) / 2.;
        let face = [[0., 1., 0.], [0., 1., 4.], [4., 5., 0.]];
        for hole in [[[0.5, 0.5], [1.5, 0.5], [1.5, 1.5], [0.5, 1.5]], [[0.5, 1.5], [1.5, 1.5], [1.5, 0.5], [0.5, 0.5]]] {
            let left = outside(face, &hole);
            let sum: f64 = left.iter().map(area).sum();
            assert!((sum - area(&face).signum() * 7.).abs() < 1e-9, "{sum}");
            // 뒤집힌 조각이 없고, 높이는 처음 면 위에 있다.
            assert!(left.iter().all(|t| area(t) * area(&face) >= 0. && t.iter().all(|p| (p[1] - 1. - p[0]).abs() < 1e-9)));
        }
        let far = [[9., 9.], [10., 9.], [10., 10.], [9., 10.]];
        assert!((outside(face, &far).iter().map(area).sum::<f64>().abs() - 8.).abs() < 1e-9);
    }
    #[test]
    fn the_pieces_face_up() {
        let s = shapes(8., [2.56, 1.64]);
        let up = |g: &Geometry| g.vertices.as_chunks::<3>().0.iter().all(|t| t[0].normal[1] > -0.01);
        assert!(up(&s.paving) && up(&s.kerb) && up(&s.walk));
        assert!(s.paving.vertices.iter().all(|v| v.normal[1] > 0.99));
        // 보도의 윗면이 연석에서 끊기지 않는다.
        let top = |g: &Geometry, y: f32| g.vertices.iter().filter(|v| v.position[1] == y).count();
        assert!(top(&s.kerb, 0.169) > 0 && top(&s.walk, 0.135) > 0);
    }
}
