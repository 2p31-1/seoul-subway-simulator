//! 4호선, 수인분당선, 9호선, 공항철도(K4 Kd K9 K9X Ke).
use super::Shared;
use crate::course::Course;

/// 켠 계통. 한 줄에 하나.
pub const MOVED: &[&str] = &[];
/// 줄기 위를 달리는 구간. 한 줄에 하나.
pub const SHARED: &[Shared] = &[];

/// 반대 선로까지의 거리.
pub fn fit_gap(_: &Course, _: f64, own: f64) -> f64 {
    own
}
/// 대피선까지의 거리.
pub fn fit_siding(_: &Course, _: f64, own: f64) -> f64 {
    own
}
