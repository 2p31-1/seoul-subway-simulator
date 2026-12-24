//! 나머지 계통.
use super::Shared;
use crate::course::Course;
use crate::scene::way::{gap_at, siding_at};
use crate::seoul::lanes::mapped_spread;

/// 켠 계통. 한 줄에 하나.
pub const MOVED: &[&str] = &[
    "K3", //
    "Kb", //
    "Kk", //
    "Kl", //
    "Km", //
    "Kn", //
    "Ko", //
    "KoS", //
    "Kp", //
];
/// 줄기 위를 달리는 구간. 한 줄에 하나.
pub const SHARED: &[Shared] = &[
    // 하행은 강동을 지나 270 m에서 갈라진다(OSM 641231859, 641231870). 상행은 강동에서 셋째 선로에 선다.
    Shared::new("K5M", "K5", "방화", "강동").beside(macheon).reach(160., 250.),
    // 발곡~탑석이 모두 같은 선로다. 임시승강장까지 이어지는 쪽이 줄기라 탑석 너머의 선로도 맞는다.
    Shared::new("Kj", "KjD", "발곡", "탑석"),
];
/// 마천에서 오는 열차는 강동에서 섬식 승강장 너머의 셋째 선로(OSM 641231853)로 들어온다.
fn macheon(c: &Course, d: f64) -> [f64; 2] {
    let gap = gap_at(c, d);
    [0., if c.nearest(d).stop.name == "강동" { gap - siding_at(c, d) } else { gap }]
}

/// 반대 선로까지의 거리. 지상과 고가의 역 사이는 OSM에서 잰 값이다.
pub fn fit_gap(c: &Course, d: f64, own: f64) -> f64 {
    mapped_spread(c, d, own)
}
/// 대피선까지의 거리.
pub fn fit_siding(_: &Course, _: f64, own: f64) -> f64 {
    own
}
