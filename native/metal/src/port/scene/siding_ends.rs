//! 지도의 유치선이 막다른 곳에 놓는 차막이.
use super::props::placing::{heap_stop, siding_stop};
use super::siding_map::ends;
use crate::geom::v3;
use crate::js;
use crate::scene::geometry::Batch;

/// 자갈 더미의 길이 3.9 m에 끝까지 남기는 0.3 m를 더한 것.
const HEAP: f64 = 4.2;
/// 250 m 칸 안의 차막이. `level`은 그려진 유치선의 레일 높이이고, 선로가 없으면 놓지 않는다.
/// 지도에 차막이가 적힌 끝에는 `trackside_kr`의 세 가지를, 표시 없이 막힌 끝에는 자갈 더미를 둔다.
/// 어느 끝에 어느 것이 있는지는 추정이다. `bank`는 끝점과 바깥 방향, 레일의 높이를 받아 노반의 끝을 놓는다.
pub fn siding_ends(b: &Batch, cell: (i32, i32), level: impl Fn(f64, f64) -> Option<f64>, bank: impl Fn([f64; 2], [f64; 2], f64)) {
    for end in ends(cell) {
        let ([x, z], [u, v]) = (end.at, end.inward);
        let Some(rail) = level(x + u * 2., z + v * 2.) else { continue };
        let yaw = js::atan2(u, v);
        bank([x, z], [-u, -v], level(x + u * 0.05, z + v * 0.05).unwrap_or(rail));
        if end.stop {
            siding_stop(b, v3(x + u * 1.56, rail, z + v * 1.56), yaw);
        } else if let Some(rail) = level(x + u * HEAP, z + v * HEAP) {
            heap_stop(b, v3(x + u * HEAP, rail, z + v * HEAP), yaw);
        }
    }
}
