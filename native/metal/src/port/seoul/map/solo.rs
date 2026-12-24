//! 나머지 계통.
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
