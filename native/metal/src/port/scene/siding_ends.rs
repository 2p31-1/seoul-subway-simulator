//! 지도의 유치선이 막다른 곳에 놓는 차막이.
use crate::geom::v3;
use crate::js;
use crate::scene::geometry::Batch;

/// 막힌 끝의 자리와 선로가 들어가는 쪽(OSM의 선 끝점). 용산 북서쪽의 380059548,
/// 428889983, 645613231, 645613232, 망우 기지의 634883972, 634883989, 1458136285.
const ENDS: [[f64; 4]; 7] = [
    [-855.2, 3582.1, -0.282, 0.959],
    [-844.6, 3604.2, -0.335, 0.942],
    [-859.8, 3581.0, -0.289, 0.957],
    [-844.3, 3570.8, -0.339, 0.941],
    [9592.5, -3477.8, 0.899, -0.437],
    [9643.6, -3484.7, 0.904, -0.428],
    [10026.2, -3688.1, -0.906, 0.423],
];
/// 250 m 칸 안의 차막이. `level`은 그려진 유치선의 레일 높이이고, 선로가 없으면 놓지 않는다.
/// 모양은 `trackside_kr`의 세 가지이고, 어느 끝에 어느 것이 있는지는 추정이다.
pub fn siding_ends(b: &Batch, (i, j): (i32, i32), level: impl Fn(f64, f64) -> Option<f64>) {
    let here = |p: &&[f64; 4]| ((p[0] / 250.).floor() as i32, (p[1] / 250.).floor() as i32) == (i, j);
    for &[x, z, u, v] in ENDS.iter().filter(here) {
        let Some(rail) = level(x + u * 2., z + v * 2.) else { continue };
        let yaw = js::atan2(u, v);
        super::props::placing::siding_stop(b, v3(x + u * 1.56, rail, z + v * 1.56), yaw);
    }
}
