//! 땅보다 높이 놓인 보도의 바깥 비탈.
//!
//! 도로는 둘레의 높은 땅에 맞추고 땅의 격자는 32 m라서, 보도의 바깥 가장자리가
//! 땅보다 0.4~2 m 높은 곳이 많다. 그대로 두면 보도의 옆면이 벽처럼 보인다.
use super::geometry::Batch;
use super::street_finish::SIDEWALK;
use crate::geom::Vector3;
use crate::js;
use crate::material::Mat;

/// 비탈의 기울기. 높이 1에 바깥으로 이만큼 나간다.
const RUN: f64 = 2.;
/// 이보다 높으면 비탈이 길가를 너무 차지한다. 옹벽으로 남긴다.
const MOST: f64 = 2.4;
/// 이보다 낮은 턱은 그대로 둔다.
const LEAST: f64 = 0.06;
/// 비탈의 끝을 땅속으로 묻는 깊이.
const SUNK: f64 = 0.05;
/// 포장한 비탈로 볼 높이. 그 위는 흙이다.
const PAVED: f64 = 0.75;
const STEP: f64 = 4.;

/// 보도 한 토막의 바깥 가장자리.
pub struct Brink<'a> {
    /// 길을 따라 `t`, 옆으로 `q`인 점에서 도로면보다 `y` 높은 자리.
    pub at: &'a dyn Fn(f64, f64, f64) -> Vector3,
    /// 보도 바깥 가장자리의 `q`.
    pub edge: f64,
    pub sign: f64,
    pub ground: &'a dyn Fn(f64, f64) -> f64,
    /// 비탈을 놓을 수 없는 자리: 다른 도로, 선로, 물, 출구.
    pub taken: &'a dyn Fn(f64, f64) -> bool,
}
/// 보도 윗면.
const TOP: f64 = 0.135;

/// 위와 아래 가장자리의 점. 놓을 수 없거나 필요 없으면 없다.
fn slope(side: &Brink, t: f64) -> Option<[Vector3; 2]> {
    let top = (side.at)(t, side.edge, TOP);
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
        foot = (side.at)(t, side.edge + side.sign * drop * RUN, TOP);
        foot.y = (side.ground)(foot.x, foot.z) - SUNK;
        drop = top.y - foot.y;
    }
    let half = |k: f64| (top.x + (foot.x - top.x) * k, top.z + (foot.z - top.z) * k);
    let free = [0.35, 1.].into_iter().map(half).all(|(x, z)| !(side.taken)(x, z));
    (free && foot.y.is_finite()).then_some([top, foot])
}

/// 두 자리 사이의 면. 위에서 보이는 쪽이 앞이다.
fn face(sign: f64, [a, p]: [Vector3; 2], [c, q]: [Vector3; 2]) -> [Vector3; 4] {
    if sign > 0. { [a, c, q, p] } else { [c, a, p, q] }
}
/// `low`에서 `high`까지 비탈을 놓는다.
pub fn bank(b: &Batch, side: &Brink, low: f64, high: f64) {
    let n = js::max(1., js::ceil((high - low) / STEP));
    let points: Vec<_> = js::range_to(0., n).map(|i| slope(side, low + (high - low) * i / n)).collect();
    let tall = points.iter().flatten().map(|[top, foot]| top.y - foot.y).fold(0., js::max);
    let (mat, color) = if tall < PAVED { (SIDEWALK, 0xe4e2dc) } else { (Mat::BASE, 0x6d6f5b) };
    for pair in points.windows(2) {
        let [Some([a, p]), Some([c, q])] = pair else { continue };
        let [a, c, q, p] = face(side.sign, [*a, *p], [*c, *q]);
        b.quad(mat, a, c, q, p, color, 1.2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::v3;

    fn side<'a>(sign: f64, at: &'a dyn Fn(f64, f64, f64) -> Vector3, ground: &'a dyn Fn(f64, f64) -> f64, taken: &'a dyn Fn(f64, f64) -> bool) -> Brink<'a> {
        Brink { at, edge: sign * 6., sign, ground, taken }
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
            assert!((run / (top.y - foot.y) - RUN).abs() < 0.1, "기울기 {run}");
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
}
