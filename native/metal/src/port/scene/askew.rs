//! 열차의 선로와 비스듬히 엇갈리는 선로의 레일과 침목.
//!
//! 단면은 달리는 열차의 선로에 직각이다. 거기에 궤간을 그대로 놓으면 θ만큼 비스듬한 선로의 레일 사이는 cos θ만큼
//! 좁아지고 침목도 그 선로에 직각이 아니다. 대방 지하도의 경부 본선은 완행과 15도로 엇갈려 5 cm쯤 좁았다.
use super::ballast::leaning_sleeper;
use super::geometry::Batch;
use super::turnout::Axis;
use crate::js;
use crate::lines::smoothstep;

/// 이 기울기(1 m에 옆으로 가는 거리)까지는 고치지 않는다. 분기기의 곁선로는 1/8보다 완만하고, 그 텅레일과
/// 크로싱은 단면의 궤간으로 놓인다.
const PLAIN: f64 = 0.1;
/// 이 기울기부터 다 고친다.
const FULL: f64 = 0.16;
/// 기울기를 재는 앞뒤의 거리.
const REACH: f64 = 0.5;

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
    [a, (a + z) / 2., z].into_iter().any(|d| lean(axis, a, z, d) != 0.)
}
/// 단면에서 재는 궤간이 넓어지는 배수.
pub fn widening(lean: f64) -> f64 {
    js::hypot(&[1., lean])
}
/// `line_one_sleeper`를 그 선로에 직각으로 놓는다. `a`와 `z`는 그 선로를 놓는 토막이다.
pub fn sleeper(b: &Batch, a: f64, z: f64, d: f64, axis: Axis, g: f64) {
    leaning_sleeper(b, d, axis(d), 0., g, lean(axis, a, z, d));
}

#[cfg(test)]
mod tests {
    use super::*;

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
