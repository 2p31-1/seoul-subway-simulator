//! 지도의 유치선이 막다른 곳에 놓는 차막이.
use crate::js;
use crate::material::Mat;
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
/// 모양과 크기는 추정이다.
pub fn siding_ends(b: &Batch, (i, j): (i32, i32), level: impl Fn(f64, f64) -> Option<f64>) {
    let here = |p: &&[f64; 4]| ((p[0] / 250.).floor() as i32, (p[1] / 250.).floor() as i32) == (i, j);
    for &[x, z, u, v] in ENDS.iter().filter(here) {
        let Some(rail) = level(x + u * 2., z + v * 2.) else { continue };
        let yaw = js::atan2(u, v);
        let put = |key: Mat, along: f64, side: f64, y: f64, [w, h, l]: [f64; 3], color: u32| {
            b.block(key, x + u * along + v * side, rail + y, z + v * along - u * side, w, h, l, color, yaw);
        };
        put(Mat::CEMENT, 0.9, 0., -0.2, [2.5, 0.36, 1.6], 0x898a86);
        for side in [-0.75, 0.75] {
            put(Mat::STEEL, 1.3, side, 0.5, [0.22, 1., 0.24], 0x55595b);
            put(Mat::STEEL, 0.6, side, 0.25, [0.18, 0.5, 1.2], 0x4b4f50);
        }
        put(Mat::PAINT, 1.46, 0., 1.02, [2.3, 0.4, 0.2], 0xd2a036);
    }
}
