//! 열차의 선로와 비스듬히 엇갈리는 선로의 레일과 침목.
//!
//! 단면은 달리는 열차의 선로에 직각이다. 거기에 궤간을 그대로 놓으면 θ만큼 비스듬한 선로의 레일 사이는 cos θ만큼
//! 좁아지고 침목도 그 선로에 직각이 아니다. 대방 지하도의 경부 본선은 완행과 15도로 엇갈려 5 cm쯤 좁았다.
//!
//! 기울기와 궤간은 땅 위에서 잰다. 배치를 중심선으로 옮기는 곳(warp.rs)에서는 완행과 급행 사이의 섬이 땅에서 셋의
//! 하나로 좁아지기도 하는데, 그 밑을 지나는 본선을 배치의 좌표로 놓으면 레일 사이도 함께 좁아졌다(대방에서 0.6 m).
use super::ballast::leaning_sleeper;
use super::geometry::Batch;
use super::turnout::Axis;
use crate::course::Frame;
use crate::js;
use crate::lines::smoothstep;

/// 이 기울기(1 m에 옆으로 가는 거리)까지는 고치지 않는다. 분기기의 곁선로는 1/8보다 완만하고, 그 텅레일과
/// 크로싱은 단면의 궤간으로 놓인다.
const PLAIN: f64 = 0.1;
/// 이 기울기부터 다 고친다.
const FULL: f64 = 0.16;
/// 기울기를 재는 앞뒤의 거리.
const REACH: f64 = 0.5;
/// 선로의 가운데에서 레일 머리의 바깥 면까지.
const HEADS: f64 = 0.785;
/// 두 레일의 사이가 땅에서 이만큼 넘게 달라지면 레일마다 따로 놓는다.
const SQUEEZED: f64 = 0.01;

/// `a`에서 `z`까지 놓는 선로 `axis`의 `d`에서의 기울기 가운데 고칠 몫. 토막 밖은 묻지 않는다.
pub fn lean(axis: Axis, a: f64, z: f64, d: f64) -> f64 {
    let (p, q) = (js::max(a, d - REACH), js::min(z, d + REACH));
    if q - p < 0.01 {
        return 0.;
    }
    let lean = (axis(q) - axis(p)) / (q - p);
    if lean.is_finite() { lean * smoothstep(PLAIN, FULL, js::abs(lean)) } else { 0. }
}
/// 그 토막에 고칠 만큼 비스듬한 데가 있는가.
pub fn askew(axis: Axis, a: f64, z: f64) -> bool {
    // 셈의 끝자리 때문에 꼭 `PLAIN`만큼 기운 선로가 비스듬한 것으로 세이지 않게 한다.
    [a, (a + z) / 2., z].into_iter().any(|d| js::abs(lean(axis, a, z, d)) > 1e-6)
}
/// 배치의 자리 `x`가 땅에서 놓이는 옆 거리. `side`는 `layout_sign`이다.
fn onto(p: &Frame, side: f64, x: f64) -> f64 {
    p.onto(x * side) * side
}
/// `onto`의 반대.
fn flat(p: &Frame, side: f64, x: f64) -> f64 {
    p.flat(x * side) * side
}
/// 배치의 `x` 둘레에서 땅의 너비가 배치의 몇 배인가. 레일 머리의 너비에서 잰다.
fn scale(p: &Frame, side: f64, x: f64) -> f64 {
    const HALF: f64 = 0.034;
    js::max(0.1, (onto(p, side, x + HALF) - onto(p, side, x - HALF)) / (2. * HALF))
}
/// 선로 `axis`가 땅에서 놓이는 옆 거리.
pub fn on_ground(b: &Batch, axis: Axis, d: f64) -> f64 {
    onto(&b.frame(d), b.layout_sign(d), axis(d))
}
/// 선로 `axis`의 레일 사이가 배치를 옮기면서 달라지는 토막인가. 분기기처럼 완만한 곳은 전과 같이 놓는다. `unlisted`는 옮기는
/// 목록에 없는 본선이고, 나란히 달려도 달라진다(대방과 신길의 남쪽에서 1.86 m까지 벌어졌다).
pub fn squeezed(b: &Batch, axis: Axis, a: f64, z: f64, unlisted: bool) -> bool {
    let ground = |d: f64| on_ground(b, axis, d);
    js::through(a, z, 2.).any(|d| {
        let (p, side) = (b.frame(d), b.layout_sign(d));
        if !p.warp.moves() {
            return false;
        }
        let x = axis(d);
        let wide = onto(&p, side, x + HEADS) - onto(&p, side, x - HEADS);
        js::abs(wide - 2. * HEADS) > SQUEEZED && (unlisted || lean(&ground, a, z, d) != 0.)
    })
}
/// 그런 토막에서 가운데로부터 `q`인 레일 하나. 단면(가운데가 `q`에 있다)을 옮길 거리와 늘일 배수이고, 땅에 놓인 뒤에
/// 궤간과 머리의 너비가 맞는다.
pub fn rail(b: &Batch, axis: Axis, a: f64, z: f64, d: f64, q: f64) -> [f64; 2] {
    let ground = |d: f64| on_ground(b, axis, d);
    let wide = widening(lean(&ground, a, z, d));
    let (p, side) = (b.frame(d), b.layout_sign(d));
    let x = flat(&p, side, ground(d) + q * wide);
    let stretch = wide / scale(&p, side, x);
    [x - q * stretch, stretch]
}
/// 배치의 `x`에 있는 선로에서, 땅에서 `q`만큼 옆인 배치의 자리. `rail`이 곧은 선로의 레일을 놓는 자리와 같다.
pub fn beside_on_ground(b: &Batch, d: f64, x: f64, q: f64) -> f64 {
    let (p, side) = (b.frame(d), b.layout_sign(d));
    flat(&p, side, onto(&p, side, x) + q)
}
/// 단면에서 재는 궤간이 넓어지는 배수.
pub fn widening(lean: f64) -> f64 {
    js::hypot(&[1., lean])
}
/// `line_one_sleeper`를 그 선로에 직각으로 놓는다. `a`와 `z`는 그 선로를 놓는 토막이다.
pub fn sleeper(b: &Batch, a: f64, z: f64, d: f64, axis: Axis, g: f64) {
    let x = axis(d);
    leaning_sleeper(b, d, x, 0., g, lean(&|d| on_ground(b, axis, d), a, z, d), &|q| x + q);
}
/// `sleeper`와 같지만 레일 밑의 받침을 땅에서 잰 궤간에 놓는다. `rail`로 놓은 레일이 그 위에 온다.
pub fn true_sleeper(b: &Batch, a: f64, z: f64, d: f64, axis: Axis, g: f64) {
    let (p, side, x) = (b.frame(d), b.layout_sign(d), axis(d));
    let lean = lean(&|d| on_ground(b, axis, d), a, z, d);
    leaning_sleeper(b, d, x, 0., g, lean, &|q| flat(&p, side, onto(&p, side, x) + q));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::warp::Warp;

    /// 대방에서 완행과 급행 사이의 섬은 배치에서 11 m, 땅에서 7.4 m다. 그 밑을 지나는 본선의 두 레일은 어디에서나 제 궤간이다.
    #[test]
    fn a_road_under_a_squeezed_island_keeps_its_gauge() {
        for side in [1., -1.] {
            let mut roads = [[0., 0.], [-15.5, -11.4], [-11.3, -7.4], [4., 4.]].map(|r| r.map(|x: f64| x * side));
            let p = Frame { warp: Warp::new(&mut roads), ..Frame::default() };
            let mut narrow = f64::INFINITY;
            for i in 0..60 {
                let road = -0.2 * f64::from(i);
                let x = flat(&p, side, road);
                narrow = narrow.min(onto(&p, side, x + 0.751) - onto(&p, side, x - 0.751));
                let [l, r] = [-0.751, 0.751].map(|q| onto(&p, side, flat(&p, side, road + q)));
                assert!((r - l - 1.502).abs() < 1e-6 && (l + r - 2. * road).abs() < 1e-6, "{road}: {l} {r}");
            }
            assert!(narrow < 0.8, "{narrow}");
        }
    }

    /// 급행에서 12~30 m 떨어져 나란한 본선. 옮긴 몫이 풀리는 데라 배치의 궤간은 땅에서 벌어지고, 땅의 자리에 놓으면 그대로다.
    #[test]
    fn a_road_beyond_the_express_keeps_its_gauge() {
        for side in [1., -1.] {
            let mut roads = [[0., 0.], [-16.5, -11.], [-12.2, -7.], [4., 4.]].map(|r| r.map(|x: f64| x * side));
            let p = Frame { warp: Warp::new(&mut roads), ..Frame::default() };
            for road in [-26., -31.] {
                let x = flat(&p, side, road);
                assert!(onto(&p, side, x + 0.751) - onto(&p, side, x - 0.751) > 1.8, "{road}");
                let [l, r] = [-0.751, 0.751].map(|q| onto(&p, side, flat(&p, side, onto(&p, side, x) + q)));
                assert!((r - l - 1.502).abs() < 1e-6 && (l + r - 2. * road).abs() < 1e-6, "{road}: {l} {r}");
            }
        }
    }

    #[test]
    fn a_leaning_road_keeps_its_gauge() {
        for slope in [0.2, 0.28, 0.6, -0.28] {
            let axis = |d: f64| 3. + slope * d;
            for d in [0., 0.2, 30., 60.] {
                let lean = lean(&axis, 0., 60., d);
                let gauge = 1.502 * widening(lean) / 1f64.hypot(slope);
                assert!((gauge - 1.502).abs() < 1e-6, "기울기 {slope}, {d} m: {gauge}");
            }
            assert!(askew(&axis, 0., 60.));
        }
        // 분기기의 곁선로와 나란한 선로는 그대로 둔다.
        for slope in [0., 0.05, 0.1] {
            assert!(!askew(&|d| 4. + slope * d, 0., 60.), "{slope}");
        }
    }
}
