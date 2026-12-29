//! 땅보다 높이 놓인 보도의 바깥 비탈.
//!
//! 도로는 둘레의 높은 땅에 맞추고 땅의 격자는 32 m라서, 보도의 바깥 가장자리가
//! 땅보다 0.4~2 m 높은 곳이 많다. 그대로 두면 보도의 옆면이 벽처럼 보인다.
use super::geometry::Batch;
use super::land::Cell;
use crate::geom::{Extra, Geometry, Has, Matrix4, Vector3, Vertex, v3};
use crate::js;
use crate::material::mat;
use crate::model::{Draw, Model};
use std::collections::BTreeMap;

/// 비탈의 기울기. 높이 1에 바깥으로 이만큼 나간다. 자리가 좁으면 뒤의 것을 쓴다.
const RUNS: [f64; 3] = [2., 1.2, 0.6];
/// 이보다 높으면 비탈이 길가를 너무 차지한다. 옹벽으로 남긴다.
const MOST: f64 = 2.4;
/// 이보다 낮은 턱은 그대로 둔다.
const LEAST: f64 = 0.06;
/// 비탈의 끝을 땅속으로 묻는 깊이.
const SUNK: f64 = 0.05;
/// 이보다 낮은 비탈은 둘레의 땅과 같은 색이다.
const LEVEL: f64 = 1.2;
const STEP: f64 = 4.;

/// 보도 한 토막의 바깥 가장자리.
pub struct Brink<'a> {
    /// 길을 따라 `t`, 옆으로 `q`인 점에서 도로면보다 `y` 높은 자리.
    pub at: &'a dyn Fn(f64, f64, f64) -> Vector3,
    /// 보도 바깥 가장자리의 `q`.
    pub edge: f64,
    pub sign: f64,
    /// 가장자리의 윗면. 도로면에서 잰다.
    pub top: f64,
    pub ground: &'a dyn Fn(f64, f64) -> f64,
    /// 비탈을 놓을 수 없는 자리: 다른 도로, 선로, 물, 출구, 출구 앞의 물건.
    pub taken: &'a dyn Fn(f64, f64) -> bool,
}
/// 출구 앞에 세운 물건의 자리인가. 비탈은 `STEP`마다 재므로 그 사이에 있는 물건도 피할 만큼 넓게 본다.
pub fn stood(x: f64, z: f64) -> bool {
    super::props::placing::taken(x, z, STEP * 0.65)
}
/// 보도 윗면.
pub const TOP: f64 = 0.135;

/// 위와 아래 가장자리의 점. 놓을 수 없거나 필요 없으면 없다.
fn slope(side: &Brink, t: f64) -> Option<[Vector3; 2]> {
    RUNS.into_iter().find_map(|run| slope_of(side, t, run))
}
fn slope_of(side: &Brink, t: f64, run: f64) -> Option<[Vector3; 2]> {
    let top = (side.at)(t, side.edge, side.top);
    let mut drop = top.y - (side.ground)(top.x, top.z);
    if drop.is_nan() || drop < LEAST {
        return None;
    }
    // 땅도 기울어 있으니 비탈의 끝이 닿는 곳을 몇 번 다시 잰다.
    let mut foot = top;
    for _ in 0..4 {
        if !(LEAST..=MOST).contains(&drop) {
            return None;
        }
        foot = (side.at)(t, side.edge + side.sign * drop * run, side.top);
        foot.y = (side.ground)(foot.x, foot.z) - SUNK;
        drop = top.y - foot.y;
    }
    let half = |k: f64| (top.x + (foot.x - top.x) * k, top.z + (foot.z - top.z) * k);
    let free = [0.35, 1.].into_iter().map(half).all(|(x, z)| !(side.taken)(x, z));
    (free && foot.y.is_finite()).then_some([top, foot])
}

/// 두 자리 사이의 면. 위에서 보이는 쪽이 앞이다.
fn face(sign: f64, [a, p]: [Vector3; 2], [c, q]: [Vector3; 2]) -> [Vector3; 4] {
    if sign > 0. { [c, a, p, q] } else { [a, c, q, p] }
}

/// 땅의 칸. 비탈은 그 칸의 땅과 같은 재질과 좌표를 써서 색이 이어진다.
const SIZE: f64 = 4096.;
pub fn terrain_name((i, j): Cell) -> String {
    format!("Seoul terrain {i},{j}")
}
/// 250 m 칸의 비탈이 닿을 수 있는 땅의 칸.
pub fn terrain_cells((i, j): Cell) -> Vec<Cell> {
    let of = |n: i32| {
        let edge = f64::from(n) * 250.;
        ((edge - 100.) / SIZE).floor() as i32..=((edge + 350.) / SIZE).floor() as i32
    };
    of(i).flat_map(|a| of(j).map(move |b| (a, b))).collect()
}

/// 한 칸의 비탈들.
#[derive(Default)]
pub struct Banks {
    parts: BTreeMap<Cell, Geometry>,
}
impl Banks {
    /// 땅의 셰이더는 가파른 면을 풀로 칠한다. 낮은 비탈은 `level`로 평지처럼 칠해 둘레와 잇는다.
    fn triangle(&mut self, points: [Vector3; 3], level: bool) {
        let [a, b, c] = points;
        let up = v3(0., 1., 0.);
        let normal = if level { up } else { *Vector3::default().cross_vectors(*b.clone().sub(a), *c.clone().sub(a)).normalize() };
        let cell = ((points[0].x / SIZE).floor() as i32, (points[0].z / SIZE).floor() as i32);
        let (x, z) = ((f64::from(cell.0) + 0.5) * SIZE, (f64::from(cell.1) + 0.5) * SIZE);
        let part = self.parts.entry(cell).or_insert_with(|| Geometry { has: Has { normal: true, uv: true, color: false }, ..Geometry::default() });
        for p in points {
            let (u, v) = (p.x - x, p.z - z);
            part.indices.push(part.vertices.len() as u32);
            part.vertices.push(Vertex::at([u, p.y, v], [u / SIZE + 0.5, 0.5 - v / SIZE]).with_normal([normal.x, normal.y, normal.z]));
        }
    }
    /// 땅의 그물이 비어 있는 자리를 땅과 같은 겉면으로 메운다. 네 점은 둘레를 따라 이어진다.
    pub fn lay(&mut self, [a, b, c, d]: [Vector3; 4]) {
        for [p, q, r] in [[a, b, c], [a, c, d]] {
            let up = (q.z - p.z) * (r.x - p.x) - (q.x - p.x) * (r.z - p.z);
            if js::abs(up) > 1e-3 {
                self.triangle(if up > 0. { [p, q, r] } else { [p, r, q] }, false);
            }
        }
    }
    /// 놓인 세모의 모든 꼭짓점.
    #[cfg(test)]
    pub fn points(&self) -> Vec<Vector3> {
        let own = |(cell, part): (&Cell, &Geometry)| {
            let [x, z] = [cell.0, cell.1].map(|k| (f64::from(k) + 0.5) * SIZE);
            part.vertices.iter().map(|v| v.p()).map(|p| v3(p.x + x, p.y, p.z + z)).collect::<Vec<_>>()
        };
        self.parts.iter().flat_map(own).collect()
    }
    /// `low`에서 `high`까지 비탈을 놓는다.
    pub fn add(&mut self, side: &Brink, low: f64, high: f64) {
        let n = js::max(1., js::ceil((high - low) / STEP));
        let points: Vec<_> = js::range_to(0., n).map(|i| slope(side, low + (high - low) * i / n)).collect();
        // 비탈이 끝나는 자리의 빈 옆구리. `ahead`면 길의 앞쪽 끝이다. 길을 따라서도 비스듬히 내려간다.
        // 곧게 세우면 땅의 무늬가 세로로 늘어난다. 자리가 없을 때만 세운다.
        let mut close = |[top, foot]: [Vector3; 2], t: f64, ahead: bool| {
            let run = js::hypot(&[foot.x - top.x, foot.z - top.z]);
            let end = t + if ahead { run } else { -run };
            let mut under = (side.at)(end, side.edge, 0.);
            under.y = (side.ground)(under.x, under.z) - SUNK;
            let near = (side.at)(end, side.edge + side.sign * 0.3, 0.);
            if (side.taken)(near.x, near.z) || under.y.is_nan() || under.y > top.y {
                under = v3(top.x, foot.y, top.z);
            }
            self.triangle(if ahead == (side.sign > 0.) { [top, foot, under] } else { [top, under, foot] }, top.y - foot.y < LEVEL);
        };
        for (i, point) in points.iter().enumerate() {
            let Some(point) = *point else { continue };
            for (ahead, next) in [(false, i.checked_sub(1)), (true, Some(i + 1))] {
                if next.and_then(|n| points.get(n)).is_none_or(Option::is_none) {
                    close(point, low + (high - low) * i as f64 / n, ahead);
                }
            }
        }
        for pair in points.windows(2) {
            let [Some(near), Some(far)] = pair else { continue };
            let [a, b, c, d] = face(side.sign, *near, *far);
            let level = near[0].y - near[1].y < LEVEL && far[0].y - far[1].y < LEVEL;
            self.triangle([a, b, c], level);
            self.triangle([a, c, d], level);
        }
    }
    pub fn place(self, b: &Batch) {
        for ((i, j), mut part) in self.parts {
            let key = mat(&terrain_name((i, j)));
            // 땅의 셰이더가 터널 입구를 뚫는 데 쓰는 값. 비탈에는 없다.
            part.extra.push(Extra::f32("tunnelFrame", 3, vec![0.; part.vertices.len() * 3]));
            let mut out = Model::default();
            let at = v3((f64::from(i) + 0.5) * SIZE, 0., (f64::from(j) + 0.5) * SIZE);
            let node = out.node(0, *Matrix4::new().make_translation(at.x, at.y, at.z));
            out.push(Draw { node, receive_shadow: true, ..Draw::new(part.bound(), key) });
            b.own_sign(key);
            b.append(out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn side<'a>(sign: f64, at: &'a dyn Fn(f64, f64, f64) -> Vector3, ground: &'a dyn Fn(f64, f64) -> f64, taken: &'a dyn Fn(f64, f64) -> bool) -> Brink<'a> {
        Brink { at, edge: sign * 6., sign, top: TOP, ground, taken }
    }

    #[test]
    fn slope_ends_in_the_ground() {
        let at = |t: f64, q: f64, y: f64| v3(-q, 10. + y, t);
        for (sign, lean) in [(1., 0.), (-1., 0.), (1., 0.1), (-1., -0.1)] {
            let ground = |x: f64, _: f64| 9. + lean * (x.abs() - 6.);
            let [top, foot] = slope(&side(sign, &at, &ground, &|_, _| false), 3.).unwrap();
            assert!((top.y - 10.135).abs() < 1e-9);
            assert!((foot.y + SUNK - ground(foot.x, 0.)).abs() < 1e-9);
            let run = (foot.x - top.x).abs();
            assert!(foot.x * top.x > 0. && foot.x.abs() > top.x.abs(), "바깥으로 나간다");
            assert!((run / (top.y - foot.y) - RUNS[0]).abs() < 0.1, "기울기 {run}");
        }
    }

    #[test]
    fn slope_leaves_walls_and_other_places_alone() {
        let at = |t: f64, q: f64, y: f64| v3(-q, 10. + y, t);
        let none = |ground: f64, taken: bool| slope(&side(1., &at, &|_, _| ground, &|_, _| taken), 0.).is_none();
        assert!(none(10.13, false), "턱이 없다");
        assert!(none(7., false), "너무 높다");
        assert!(none(f64::NAN, false), "땅이 없다");
        assert!(none(9.5, true), "다른 것이 있다");
        assert!(!none(9.5, false));
    }

    #[test]
    fn faces_look_up() {
        for sign in [1., -1.] {
            let at = |t: f64, q: f64, y: f64| v3(-q, 10. + y, t);
            let row = |t: f64| slope(&side(sign, &at, &|_, _| 9., &|_, _| false), t).unwrap();
            let [a, c, _, p] = face(sign, row(0.), row(4.));
            let (u, v) = (*c.clone().sub(a), *p.clone().sub(a));
            assert!(u.z * v.x - u.x * v.z > 0., "{sign}");
        }
    }

    #[test]
    fn laid_ground_looks_up() {
        let [a, b, c, d] = [v3(0., 1., 0.), v3(2., 1., 0.), v3(2., 1.2, 2.), v3(0., 1.2, 2.)];
        for quad in [[a, b, c, d], [d, c, b, a]] {
            let mut banks = Banks::default();
            banks.lay(quad);
            let part = banks.parts.values().next().unwrap();
            assert_eq!(part.indices.len(), 6);
            for t in part.vertices.chunks(3) {
                let [p, q, r] = [0, 1, 2].map(|k| t[k].p());
                assert!((q.z - p.z) * (r.x - p.x) - (q.x - p.x) * (r.z - p.z) > 0.);
            }
        }
    }

    #[test]
    fn narrow_places_get_a_steeper_slope() {
        let at = |t: f64, q: f64, y: f64| v3(-q, 10. + y, t);
        let [top, foot] = slope(&side(1., &at, &|_, _| 9., &|x, _| x < -7.6), 0.).unwrap();
        let run = (foot.x - top.x).abs();
        assert!(foot.x >= -7.6 && run > 0.5, "{run}");
    }

    /// 시흥시청역 2번 출구의 자전거와 개롱역 4번 출구의 등 옆을 여러 방향으로 지나는 보도.
    #[test]
    fn banks_leave_the_things_before_the_exits_alone() {
        use crate::scene::props::placing::taken;
        let covers = |banks: &Banks, x: f64, z: f64| {
            banks.parts.iter().any(|((i, j), part)| {
                let (u, v) = (x - (f64::from(*i) + 0.5) * SIZE, z - (f64::from(*j) + 0.5) * SIZE);
                part.indices.chunks(3).any(|t| {
                    let [a, b, c] = [0, 1, 2].map(|k| part.vertices[t[k] as usize].p());
                    let turn = |a: Vector3, b: Vector3| (b.x - a.x) * (v - a.z) - (b.z - a.z) * (u - a.x);
                    let turns = [turn(a, b), turn(b, c), turn(c, a)];
                    turns.iter().all(|t| *t > 0.01) || turns.iter().all(|t| *t < -0.01)
                })
            })
        };
        let mut hidden = 0;
        for (x, z) in [(-15202.59, 20448.63), (13801.81, 7516.99)] {
            let grid = (-20..=20).flat_map(|i| (-20..=20).map(move |j| (x + f64::from(i) * 0.2, z + f64::from(j) * 0.2)));
            let things: Vec<_> = grid.filter(|(x, z)| taken(*x, *z, 0.)).collect();
            assert!(!things.is_empty(), "{x} {z}");
            for turn in 0..12 {
                let (s, c) = js::sin_cos(f64::from(turn) * 0.5236);
                for (near, from) in [(0.4, 10.), (0.4, 11.3), (1.5, 10.), (1.5, 12.1), (3., 11.3)] {
                    // 보도의 가장자리는 물건의 가운데에서 `near`만큼 떨어져 있다.
                    let at = |t: f64, q: f64, y: f64| v3(x + s * (t - from) - c * (q - 6. - near), 10. + y, z + c * (t - from) + s * (q - 6. - near));
                    let count = |taken: &dyn Fn(f64, f64) -> bool| {
                        let mut banks = Banks::default();
                        banks.add(&side(1., &at, &|_, _| 8.5, taken), 0., 24.);
                        things.iter().filter(|(x, z)| covers(&banks, *x, *z)).count()
                    };
                    assert_eq!(count(&stood), 0, "{x} {z}: {turn} {near} {from}");
                    hidden += count(&|_, _| false);
                }
            }
        }
        assert!(hidden > 0, "비탈이 닿는 자리다");
    }

    #[test]
    fn banks_are_closed_at_both_ends() {
        for sign in [1., -1.] {
            let at = |t: f64, q: f64, y: f64| v3(-q, 10. + y, t);
            let mut banks = Banks::default();
            banks.add(&side(sign, &at, &|_, _| 9., &|_, _| false), 0., 4.);
            let part = banks.parts.values().next().unwrap();
            // 옆구리 둘과 비탈의 세모 둘.
            assert_eq!(part.indices.len(), 12);
            let p = |i: usize| part.vertices[part.indices[i] as usize].p();
            let ends: Vec<_> = (0..2).map(|k| {
                let (a, b, c) = (p(3 * k), p(3 * k + 1), p(3 * k + 2));
                let normal = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
                (a.z, normal)
            }).collect();
            for (z, normal) in ends {
                assert!(normal * (z - ends_middle(part)) > 0., "{sign}: 바깥을 본다");
            }
        }
    }
    fn ends_middle(part: &Geometry) -> f64 {
        let all = || part.vertices.iter().map(|v| v.p().z);
        (all().fold(f64::INFINITY, f64::min) + all().fold(f64::NEG_INFINITY, f64::max)) / 2.
    }
}
