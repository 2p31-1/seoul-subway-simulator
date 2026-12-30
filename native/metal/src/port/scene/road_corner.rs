//! 교차로의 모퉁이. 두 도로의 가장자리가 만나는 각진 모서리를 둥근 연석과 보도로 바꾼다. 반지름은 도로
//! 폭에 따라 정한 추정값이고, 옆 모퉁이까지의 거리가 모자라면 줄인다.
use super::geometry::Batch;
use super::road_bank::{self, Banks, Brink};
use super::road_meet::{Meets, Way};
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
/// 옆길과 모퉁이 사이에 남은 구간에 깔 보도. `past`는 이웃과 맞춘 토막의 두 끝이다.
pub fn walk_run([lo, hi]: [f64; 2], length: f64, [first, last]: [f64; 2]) -> Option<[f64; 2]> {
    let (lo, hi) = (if lo <= 0. { first } else { lo.max(first) }, if hi >= length { last } else { hi.min(last) });
    let long = hi - lo;
    // 양쪽이 끊긴 짧은 조각은 보도로 보이지 않는다.
    let scrap = long < 0.03 || long < 4. && lo > 0.1 && hi < length - 0.1 || long < 2.5 && long < length * 0.4;
    (!scrap).then_some([lo, hi])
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
    /// 이 점에 모퉁이의 보도가 깔렸으면 그 밑의 도로면. `shapes`의 띠와 같은 자리다.
    pub fn walk(&self, at: [f64; 2]) -> Option<f64> {
        let [a, b] = self.local(at);
        let [one, two] = self.side.map(|w| 1. - share(w + 0.1, self.size));
        // 첫 팔 쪽의 폭은 둘째 팔을 따라, 둘째 팔 쪽의 폭은 첫 팔을 따라 잰다.
        let beyond = ((1. - a) / two).hypot((1. - b) / one) >= 1.;
        ((0. ..=1.).contains(&a) && (0. ..=1.).contains(&b) && beyond && !inside(self.at, self.arms, self.size, at)).then(|| self.ground([a, b]))
    }
    /// 보도의 바깥 가장자리를 따라가는 선분들. x, z와 도로면이다.
    pub fn rim(&self) -> [[[f64; 3]; 2]; 4] {
        let [one, two] = self.side.map(|w| share(w + 0.1, self.size));
        let point = |i: usize| {
            let ([a, b], [s, c]) = arc(i * STEPS / 4);
            let (a, b) = (a + s * two, b + c * one);
            let on = |k: usize| self.at[k] + (self.arms[0][k] * a + self.arms[1][k] * b) * self.size;
            [on(0), on(1), self.ground([a, b])]
        };
        std::array::from_fn(|i| [point(i), point(i + 1)])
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
    let y = [r.level(s), o.level(t)];
    if (y[0] - y[1]).abs() > 0.8 {
        return None;
    }
    let at = r.at(s, u * r.width / 2.);
    // 바깥쪽 법선은 (-dz, dx)의 `u`배와 `v`배이다. 두 길은 서로의 바깥으로 뻗는다.
    let along = |w: &Way, n: [f64; 2]| if w.dx * n[0] + w.dz * n[1] > 0. { [w.dx, w.dz] } else { [-w.dx, -w.dz] };
    let normal = |w: &Way, k: f64| [-w.dz * k, w.dx * k];
    let (nr, no) = (normal(r, u), normal(o, v));
    let (p, q) = (along(r, no), along(o, nr));
    let point = |p: [f64; 2], k: f64, n: [f64; 2], m: f64| [at[0] + p[0] * k + n[0] * m, at[1] + p[1] * k + n[1] * m];
    let y = (y[0] + y[1]) / 2.;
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
    let size = SIZES.into_iter().filter(|s| *s <= wanted).find(|s| fits(*s) && free(*s))?;
    let slope = |w: &Way, d: [f64; 2]| (w.b - w.a) / w.length * if w.dx * d[0] + w.dz * d[1] > 0. { 1. } else { -1. };
    let level = [y, y + slope(r, p) * size, y + slope(o, q) * size];
    let mut corner = Corner { at, arms: [p, q], size, level, side: [footway(r.width), footway(o.width)] };
    // 면이 위를 보게 두 팔의 차례를 맞춘다.
    if p[0] * q[1] - p[1] * q[0] < 0. {
        corner.arms.swap(0, 1);
        corner.level.swap(1, 2);
        corner.side.swap(0, 1);
    }
    Some(corner)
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
        walk: ring(kerb, side.map(|w| share(w + 0.1, size)), 0.135, -0.5),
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
/// 지하 출구의 계단 구멍을 비운 보도. 구멍이 닿지 않으면 없다.
fn walk_around(walk: &Geometry, c: &Corner, wells: &[[[f64; 2]; 4]]) -> Option<Arc<Geometry>> {
    let ([p, q], size) = (c.arms, c.size);
    let area = p[0] * q[1] - p[1] * q[0];
    let holes = wells.iter().map(|well| {
        well.map(|[x, z]| {
            let (x, z) = ((x - c.at[0]) / size, (z - c.at[1]) / size);
            [(x * q[1] - z * q[0]) / area, (z * p[0] - x * p[1]) / area]
        })
    });
    let near = |hole: &[[f64; 2]; 4]| (0..2).all(|k| hole.iter().any(|p| p[k] < 1.3) && hole.iter().any(|p| p[k] > -0.3));
    let holes: Vec<_> = holes.filter(near).collect();
    if holes.is_empty() {
        return None;
    }
    let faces = walk.vertices.as_chunks::<3>().0.iter().map(|t| [0, 1, 2].map(|i| t[i].position.map(f64::from)));
    let cut = |faces: Vec<[[f64; 3]; 3]>, hole| faces.into_iter().flat_map(|f| outside(f, hole)).collect();
    Some(flat(&holes.iter().fold(faces.collect(), cut)))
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
    street.add(walk_around(&shapes.walk, c, wells).as_ref().unwrap_or(&shapes.walk), SIDEWALK, &at(0.), tone);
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
    use crate::scene::road_meet::tests::divided;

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
