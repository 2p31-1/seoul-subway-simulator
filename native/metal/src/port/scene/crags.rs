//! 도봉산, 북한산, 수락산과 불암산의 드러난 화강암. 64 m 표고에는 절벽이 없어 산이
//! 매끈하게만 보이므로, 이름난 봉우리는 6 m 격자로 따로 세우고 비탈에는 바위를 흩는다.
//! 재질은 먼 땅과 같아서 안개와 빛이 그대로 맞는다.
//!
//! 봉우리의 위치와 높이는 지도 값, 선인봉 둘레의 모양은 창포원에서 찍은 사진을 따랐다.
//! 나머지 봉우리의 너비와 흩은 바위의 자리는 어림이다.
use super::land::Surface;
use crate::geom::{Geometry, Has, Vertex};
use std::collections::HashMap;
use std::f64::consts::{FRAC_PI_2, PI};

// 선형 색.
const ROCK: [f64; 3] = [0.52, 0.47, 0.40];
const CRACK: [f64; 3] = [0.10, 0.095, 0.085];
const GREEN: [f64; 3] = [0.03, 0.045, 0.018];
/// 봉우리 격자의 간격.
const GRID: f64 = 6.;
/// 바위를 찾는 자리의 간격.
const STEP: f64 = 72.;
/// 먼 땅과 같은 거리까지 보인다.
const REACH: f64 = 12400.;

/// 봉우리 하나: x, z, 반너비 둘, 방향, 밑과 꼭대기의 높이, 그리고 거친 정도
/// (0은 매끈한 암벽, 1은 숲이 섞인 능선).
type Dome = [f64; 8];
struct Massif {
    /// 서, 동, 북, 남의 끝.
    span: [f64; 4],
    /// 바위가 나타나는 가장 낮은 높이.
    low: f64,
    domes: &'static [Dome],
}
const MASSIFS: [Massif; 4] = [
    // 도봉산
    Massif {
        span: [800., 4700., -16300., -11800.],
        low: 190.,
        domes: &[
            // 선인봉의 두 벽과 북쪽 어깨
            [3462., -14438., 82., 72., 0.28, 470., 676., 0.],
            [3452., -14512., 90., 68., 0.28, 470., 688., 0.08],
            [3425., -14585., 100., 66., 0.28, 480., 678., 0.55],
            [3385., -14665., 110., 85., 0.28, 500., 688., 0.85],
            [3395., -14470., 40., 34., 0.2, 600., 704., 0.3],
            // 만장봉
            [3384., -14528., 24., 20., 0.7, 600., 724., 0.1],
            [3372., -14572., 22., 17., 0.3, 600., 712., 0.2],
            // 자운봉과 신선대
            [3300., -14722., 62., 58., 0.3, 610., 740., 0.3],
            [3258., -14640., 40., 34., 0.3, 630., 722., 0.4],
            // 남쪽 안부와 작은 봉
            [3335., -14370., 110., 95., 0.28, 470., 612., 1.1],
            [3340., -14262., 62., 56., 0.3, 470., 622., 0.45],
            [3315., -14160., 90., 95., 0.5, 450., 592., 1.],
            // 포대능선
            [3340., -14770., 90., 80., 0.5, 520., 676., 0.95],
            [3392., -14812., 44., 34., 0.3, 530., 668., 0.25],
            [3385., -14900., 64., 70., 0.3, 500., 652., 0.9],
            [3432., -14918., 26., 24., 0.3, 510., 634., 0.2],
            [3420., -15010., 52., 60., 0.3, 470., 616., 0.8],
        ],
    },
    // 북한산: 인수봉, 백운대, 만경대, 노적봉
    Massif {
        span: [-2500., 3000., -11800., -8200.],
        low: 320.,
        domes: &[
            [215., -10640., 95., 120., 0.2, 460., 808., 0.],
            [170., -10560., 60., 70., 0.2, 560., 770., 0.4],
            [0., -10285., 110., 90., 0.3, 600., 834., 0.25],
            [-70., -10330., 90., 80., 0.2, 580., 806., 0.6],
            [225., -10125., 80., 110., 0.2, 480., 798., 0.55],
            [160., -10030., 90., 90., 0.2, 480., 760., 0.9],
            [-150., -9840., 100., 90., 0.4, 400., 714., 0.1],
        ],
    },
    // 수락산
    Massif {
        span: [7600., 10600., -16200., -12400.],
        low: 230.,
        domes: &[
            [9150., -14690., 70., 70., 0.2, 500., 636., 0.45],
            [9130., -14600., 70., 70., 0.2, 480., 616., 0.8],
            [9150., -14790., 70., 70., 0.2, 470., 610., 0.7],
            [9140., -13690., 60., 70., 0.2, 320., 436., 0.35],
        ],
    },
    // 불암산
    Massif {
        span: [9500., 11200., -12200., -9900.],
        low: 200.,
        domes: &[
            [10385., -10850., 95., 110., 0.1, 340., 506., 0.35],
            [10340., -10930., 90., 90., 0.1, 320., 474., 0.5],
            [10360., -10740., 90., 90., 0.1, 310., 462., 0.7],
        ],
    },
];

/// 이 자리에서 보일 만큼 가까운 산.
pub fn near(x: f64, z: f64) -> impl Iterator<Item = u8> {
    let gap = |q: f64, a: f64, b: f64| (a - q).max(q - b).max(0.);
    let far = move |m: &Massif| gap(x, m.span[0], m.span[1]).hypot(gap(z, m.span[2], m.span[3]));
    (0u8..).zip(&MASSIFS).filter(move |(_, m)| far(m) < REACH).map(|(i, _)| i)
}
/// 메시의 원점.
pub fn origin(i: u8) -> [f64; 2] {
    let s = MASSIFS[i as usize].span;
    [(s[0] + s[1]) / 2., (s[2] + s[3]) / 2.]
}
pub fn build(i: u8, land: &dyn Surface) -> Geometry {
    let massif = &MASSIFS[i as usize];
    let mesh = Geometry { has: Has { color: true, ..Has::default() }, ..Geometry::default() };
    let mut rock = Rock { land, origin: origin(i), mesh };
    rock.peaks(massif.domes);
    rock.scatter(massif);
    rock.mesh.compute_vertex_normals().bound()
}

/// 0에서 1 사이의 정해진 값.
fn hash(a: i32, b: i32, seed: i32) -> f64 {
    let n = a.wrapping_mul(374761393).wrapping_add(b.wrapping_mul(668265263)).wrapping_add(seed.wrapping_mul(1274126177)) as u32;
    let n = (n ^ n >> 13).wrapping_mul(1274126177);
    f64::from((n ^ n >> 16) & 0xffffff) / 16777215.
}
/// 부드러운 잡음. `wrap`이 0이 아니면 x가 그 간격으로 되풀이된다.
fn noise(x: f64, y: f64, seed: i32, wrap: i32) -> f64 {
    let (i, j) = (x.floor(), y.floor());
    let ease = |t: f64| t * t * (3. - 2. * t);
    let (u, v) = (ease(x - i), ease(y - j));
    let (i, j) = (i as i32, j as i32);
    let at = |a: i32, b: i32| hash(if wrap == 0 { a } else { a.rem_euclid(wrap) }, b, seed);
    (at(i, j) * (1. - u) + at(i + 1, j) * u) * (1. - v) + (at(i, j + 1) * (1. - u) + at(i + 1, j + 1) * u) * v
}
fn blend(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    [0, 1, 2].map(|k| a[k] * (1. - t) + b[k] * t)
}
/// 봉우리의 높이. 닿지 않는 곳은 없다.
fn dome(&[x, z, a, b, yaw, foot, top, wild]: &Dome, seed: i32, px: f64, pz: f64) -> Option<f64> {
    let (dx, dz) = (px - x, pz - z);
    if dx.hypot(dz) > a.max(b) * 1.5 {
        return None;
    }
    let (s, c) = yaw.sin_cos();
    let (u, v) = ((dx * c - dz * s) / a, (dx * s + dz * c) / b);
    // 세로로 갈라진 틈은 둘레를 따라 안으로 파인다.
    let turn = v.atan2(u) / (2. * PI) + 0.5;
    let rib = noise(turn * 14., 0.5, seed, 14);
    let fine = noise(turn * 36., 0.5, seed + 1, 36);
    let crack = (1. - (rib - 0.42).abs() / 0.07).max(0.);
    let rho = u.hypot(v) / (0.86 + 0.16 * rib + 0.08 * fine - 0.20 * crack);
    let w = wild.min(1.);
    match rho {
        r if r >= 1.25 => None,
        r if r > 1. => Some(foot - (r - 1.) * (top - foot) * 1.2),
        r => Some(foot + (top - foot) * (1. - r.powf(3. - 1.5 * w)).powf(0.6 + 0.45 * w)),
    }
}

#[derive(Clone, Copy)]
struct Node {
    x: f64,
    y: f64,
    z: f64,
    wild: f64,
    /// 땅 위로 드러난 자리.
    bare: bool,
}
struct Rock<'a> {
    land: &'a dyn Surface,
    origin: [f64; 2],
    mesh: Geometry,
}
impl Rock<'_> {
    fn vertex(&mut self, x: f64, y: f64, z: f64, color: [f64; 3]) -> u32 {
        self.mesh.vertices.push(Vertex::at([x - self.origin[0], y, z - self.origin[1]], [0.; 2]).with_color(color));
        self.mesh.vertices.len() as u32 - 1
    }
    /// 봉우리들을 한 장의 땅으로 잇는다.
    fn peaks(&mut self, domes: &[Dome]) {
        let reach = |d: &Dome| 1.4 * d[2].max(d[3]);
        let low = |k: usize| domes.iter().map(|d| d[k] - reach(d)).fold(f64::INFINITY, f64::min);
        let high = |k: usize| domes.iter().map(|d| d[k] + reach(d)).fold(f64::NEG_INFINITY, f64::max);
        let cell = |q: f64| (q / GRID).floor() as i32;
        let (i0, i1, j0, j1) = (cell(low(0)), cell(high(0)) + 1, cell(low(1)), cell(high(1)) + 1);
        let wide = (i1 - i0 + 1) as usize;
        let mut nodes = Vec::with_capacity(wide * (j1 - j0 + 1) as usize);
        for j in j0..=j1 {
            for i in i0..=i1 {
                nodes.push(self.node(domes, i, j));
            }
        }
        let index = |i: i32, j: i32| (j.clamp(j0, j1) - j0) as usize * wide + (i.clamp(i0, i1) - i0) as usize;
        let mut made: HashMap<usize, u32> = HashMap::new();
        for j in j0..j1 {
            for i in i0..i1 {
                let corners = [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)];
                if !corners.iter().any(|&(i, j)| nodes[index(i, j)].bare) {
                    continue;
                }
                let [a, b, c, d] = corners.map(|(i, j)| {
                    *made.entry(index(i, j)).or_insert_with(|| {
                        let n = nodes[index(i, j)];
                        let around = [(1, 0), (-1, 0), (0, 1), (0, -1)].map(|(u, v)| nodes[index(i + u, j + v)].y);
                        self.vertex(n.x, n.y, n.z, stone(&n, around, hash(i, j, 71)))
                    })
                });
                // 짧은 대각선으로 나누어 모서리가 톱니처럼 서지 않게 한다.
                let [p, q, r, s] = corners.map(|(i, j)| nodes[index(i, j)].y);
                let split = if (q - r).abs() < (p - s).abs() { [a, c, b, b, c, d] } else { [a, c, d, a, d, b] };
                self.mesh.indices.extend(split);
            }
        }
    }
    fn node(&self, domes: &[Dome], i: i32, j: i32) -> Node {
        let at = |k: i32, seed: i32| (f64::from(k) + 0.5 * (hash(i, j, seed) - 0.5)) * GRID;
        let (x, z) = (at(i, 51), at(j, 52));
        let ground = self.land.ground(x, z);
        let hit = (0..).zip(domes).filter_map(|(k, d)| Some((dome(d, k * 37 + 5, x, z)?, d[7])));
        let Some((mut y, wild)) = hit.max_by(|a, b| a.0.total_cmp(&b.0)) else {
            return Node { x, y: ground - 14., z, wild: 0., bare: false };
        };
        if y > ground - 25. {
            let rough = 34. * (noise(x / 34., z / 34., 61, 0) - 0.5) + 22. * (noise(x / 13., z / 13., 62, 0) - 0.5);
            y += (0.5 + wild) * rough;
        }
        Node { x, y: y.max(ground - 14.), z, wild, bare: y > ground - 2. }
    }
    /// 비탈의 바위. 높고 볼록하고 가파른 곳에 많고, 몇 개씩 모여 있다.
    fn scatter(&mut self, massif: &Massif) {
        let [x0, x1, z0, z1] = massif.span.map(|q| (q / STEP) as i32);
        for i in x0..x1 {
            for j in z0..z1 {
                let at = |k: i32, seed: i32| (f64::from(k) + 0.15 + 0.7 * hash(i, j, seed)) * STEP;
                let (x, z) = (at(i, 11), at(j, 12));
                let g = self.land.ground(x, z);
                if g < massif.low {
                    continue;
                }
                let [e, w, s, n] = [(64., 0.), (-64., 0.), (0., 64.), (0., -64.)].map(|(u, v)| self.land.ground(x + u, z + v));
                let slope = (e - w).hypot(s - n) / 128.;
                let bulge = g - (e + w + s + n) / 4.;
                let high = ((g - massif.low) / 350.).min(1.);
                let steep = if slope > 0.75 { 0.12 } else { 0. };
                let chance = 0.05 + 0.30 * high + 0.035 * bulge.clamp(-3., 10.) + steep;
                if hash(i, j, 13) > chance * (0.35 + 1.5 * noise(x / 420., z / 420., 31, 0)) {
                    continue;
                }
                for k in 0..=(4.5 * hash(i, j, 14)) as i32 {
                    let e = |q: i32| hash(i * 7 + k, j * 5 - k, 20 + q);
                    let off = |q: i32| if k == 0 { 0. } else { (e(q) - 0.5) * 64. };
                    let (x, z) = (x + off(0), z + off(1));
                    let a = (3.5 + 11. * e(2).powf(2.5)) * (1. + 0.6 * high);
                    let b = a * (0.5 + 0.45 * e(3));
                    let g = self.land.ground(x, z);
                    let half = [a * 1.25, b * 1.25];
                    self.boulder([x, z], half, e(4) * PI, [g - a * 1.1, g + a * (0.35 + 0.8 * e(5))], i * 31 + j * 17 + k);
                }
            }
        }
    }
    fn boulder(&mut self, [x, z]: [f64; 2], [a, b]: [f64; 2], yaw: f64, [foot, top]: [f64; 2], seed: i32) {
        const N: u32 = 7;
        const RINGS: u32 = 3;
        let base = self.mesh.vertices.len() as u32;
        let (s, c) = yaw.sin_cos();
        for k in 0..RINGS {
            let (up, r) = (f64::from(k) / f64::from(RINGS) * FRAC_PI_2).sin_cos();
            let r = r.powf(0.7);
            for m in 0..N {
                let f = f64::from(m) / f64::from(N);
                let grain = hash(m as i32, k as i32, seed);
                let rib = noise(f * 4., up * 2., seed + 1, 4);
                let wide = r * (0.62 + 0.45 * rib + 0.22 * grain);
                let y = foot + (top - foot) * (up - r * up * 0.30 * noise(f * 3., up * 2., seed + 2, 3));
                let (v, u) = (f * 2. * PI).sin_cos();
                let (u, v) = (u * a * wide, v * b * wide);
                let shade = 0.42 + 0.36 * grain + 0.28 * rib;
                self.vertex(x + u * c + v * s, y, z - u * s + v * c, ROCK.map(|q| q * shade));
            }
        }
        let tip = self.vertex(x, top, z, ROCK.map(|q| q * 0.75));
        for k in 0..RINGS {
            for m in 0..N {
                let (p, q) = (base + k * N + m, base + k * N + (m + 1) % N);
                if k + 1 < RINGS {
                    self.mesh.indices.extend([p, p + N, q, q, p + N, q + N]);
                } else {
                    self.mesh.indices.extend([p, tip, q]);
                }
            }
        }
    }
}
/// 가파른 면은 물 자국이 난 흰 바위, 틈은 어둡고, 턱에는 나무가 붙는다.
fn stone(n: &Node, [e, w, s, no]: [f64; 4], grain: f64) -> [f64; 3] {
    let (gx, gz) = ((e - w) / (2. * GRID), (s - no) / (2. * GRID));
    let slope = gx.hypot(gz);
    let hollow = (e + w + s + no) / 4. - n.y;
    let streak = noise((n.x * gz - n.z * gx) / (slope + 0.01) / 9., n.y / 90., 72, 0);
    let rock = ROCK.map(|q| q * (0.50 + 0.26 * grain + 0.62 * streak));
    let rock = blend(rock, CRACK, ((hollow - 0.5) / 4.).clamp(0., 1.) * 0.8);
    let ledge = (1. - slope.min(1.5)) * 0.8 + n.wild * 1.3 - 0.12;
    let patch = (noise(n.x / 15., (n.y + n.z) / 15., 73, 0) - 0.5) * 2.4 + (noise(n.x / 50., n.z / 50. + n.y / 40., 74, 0) - 0.5) * 1.4;
    blend(rock, GREEN, (ledge + patch).clamp(0., 1.))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mountains_come_with_the_far_land() {
        // 도봉산역에서는 네 산이 모두 보이고, 인천에서는 하나도 보이지 않는다.
        assert_eq!(near(6050., -13700.).collect::<Vec<_>>(), [0, 1, 2, 3]);
        assert_eq!(near(-30000., 10000.).count(), 0);
    }
    #[test]
    fn the_wall_of_seoninbong_stands_over_the_hill() {
        for i in 0..MASSIFS.len() as u8 {
            let mesh = build(i, &|_: f64, _: f64| 480.);
            assert!(mesh.vertices.len() > 1000);
            assert!(mesh.vertices.iter().all(|v| v.position.iter().chain(&v.color).chain(&v.normal).all(|q| q.is_finite())), "{i}");
            // 앞면이 바깥을 본다.
            let up = mesh.vertices.iter().filter(|v| v.normal[1] >= 0.).count();
            assert!(up * 10 > mesh.vertices.len() * 9, "{i}: {up} of {}", mesh.vertices.len());
        }
        let top = |i: u8| build(i, &|_: f64, _: f64| 480.).vertices.iter().map(|v| v.position[1]).fold(0., f32::max);
        assert!((725. ..765.).contains(&top(0)), "도봉산 {}", top(0));
        assert!((820. ..860.).contains(&top(1)), "북한산 {}", top(1));
    }
}
