//! 중랑천 이화교의 파란 강판 거더. 경춘선 광운대~상봉의 오른쪽 창에서 하류 쪽으로 보인다
//! (DRWXtPhUCZU 5:00~5:15). 자리는 seoul-streets.bin의 두 줄기(6841, 7200)이고,
//! 거더의 높이는 영상 속 비율로 어림했다.
use super::road_network::Road;

pub fn blue_span(road: &Road) -> bool {
    let &Road { x, u, z, bridge, salt, .. } = road;
    bridge && (salt == 6841. || salt == 7200.) && x.min(u) > 8240. && x.max(u) < 8475. && (-3960. ..-3925.).contains(&z)
}
/// `strip` lays a box along the road: offset, height, width, depth, colour, start and end.
pub fn blue_girders(width: f64, [lo, hi]: [f64; 2], strip: &dyn Fn(f64, f64, f64, f64, u32, f64, f64)) {
    for q in [-0.5, 0.5] {
        strip(q * (width + 0.1), -0.3, 0.36, 0.6, 0xc6c8c4, lo, hi);
        strip(q * (width - 0.3), -1.45, 0.3, 1.7, 0x2f67ad, lo, hi);
        strip(q * (width - 0.3), -2.34, 0.7, 0.1, 0x2a5b99, lo, hi);
    }
}
