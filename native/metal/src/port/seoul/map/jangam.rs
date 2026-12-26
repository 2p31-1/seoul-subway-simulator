//! 장암의 임시 승강장. 2026년 10월 2일부터 30일까지 문을 닫고 선로를 옮겨 10월 31일 첫차부터 쓴다
//! (https://www.redaily.co.kr/news/articleView.html?idxno=17494,
//! https://www.korearailroad.kr/news/articleView.html?idxno=211713).
//!
//! OSM에는 옛 선로만 있어 자리는 추정이다. 옛 선로에서 차량기지 쪽으로 가장 멀리 13.6 m 떨어지는 반지름
//! 633 m의 활로 놓았다. 공사 중으로 적힌 선로(way 1426208966)와 옛 정차점의 남쪽 61 m에서 1.2 m, 정차점에서
//! 0.6 m, 북쪽 40 m에서 0.3 m 차이가 난다. 그 북쪽에서는 그 선로가 옥정 쪽으로 가므로, 육교에서 찍은 사진
//! 44959의 침목과 레일 간격으로 잰 거리(정차점에서 88 m에 7.9 m, 101 m에 5.7 m)를 따랐다.
use crate::seoul::network::{Legs, XY};

/// 정차점에서 본선까지. 정차점은 옛 자리보다 10 m 북쪽이다. 멈춘 열차의 앞머리가 육교 너머 15 m쯤에
/// 있는 것(44959)에서 잰 추정이다.
const ROAD: [XY; 13] = [
    [6632.41, -14908.75],
    [6625.98, -14901.04],
    [6618.42, -14891.66],
    [6611.05, -14882.14],
    [6603.85, -14872.48],
    [6596.84, -14862.67],
    [6590.00, -14852.72],
    [6583.34, -14842.63],
    [6576.86, -14832.40],
    [6570.55, -14822.02],
    [6564.43, -14811.50],
    [6558.48, -14800.85],
    [6556.06, -14796.36],
];
/// 옛 선로와 다시 만나는 점(OSM 321131946).
const JOIN: XY = [6538.5, -14766.0];
/// 정차점 너머에서 옛 유치선 자리를 지나 차량기지로 가는 선로(OSM 818047784)까지.
const BEYOND: [XY; 22] = [
    [6638.96, -14916.36],
    [6646.99, -14925.36],
    [6655.20, -14934.22],
    [6663.59, -14942.94],
    [6672.16, -14951.52],
    [6680.90, -14959.95],
    [6689.83, -14968.24],
    [6698.93, -14976.39],
    [6707.43, -14983.74],
    [6718.49, -14994.17],
    [6729.04, -15005.02],
    [6742.16, -15020.23],
    [6754.58, -15035.87],
    [6763.40, -15046.81],
    [6783.69, -15079.91],
    [6802.76, -15113.09],
    [6827.58, -15159.64],
    [6848.37, -15203.37],
    [6859.80, -15228.39],
    [6892.01, -15295.22],
    [6902.72, -15319.01],
    [6910.69, -15338.71],
];
/// 두 방향이 한 선로를 쓰므로 같은 점을 놓는다.
pub fn lay(forward: &mut Legs, back: &mut Legs) {
    let laid = |leg: &[XY]| {
        let far = |p: &XY| (p[0] - JOIN[0]).hypot(p[1] - JOIN[1]);
        let join = leg.iter().position(|p| far(p) < 0.5).expect("the road at Jangam has moved");
        ROAD.into_iter().chain(leg[join..].iter().copied()).collect::<Vec<_>>()
    };
    let first = forward.first_mut().expect("no leg after Jangam");
    *first = laid(first);
    let last = back.last_mut().expect("no leg into Jangam");
    last.reverse();
    *last = laid(last);
    last.reverse();
}
/// 정차점 너머의 선로를 점열에 잇는다. 나가는 열차에는 거리가 음수인 점이 앞에 붙는다.
pub fn extend(path: &mut Vec<[f64; 3]>, down: bool) {
    let end = if down { path[0] } else { path[path.len() - 1] };
    let way = if down { -1. } else { 1. };
    let (mut at, mut tail) = (end, vec![]);
    for [x, z] in BEYOND {
        at = [x, z, at[2] + way * (x - at[0]).hypot(z - at[1])];
        tail.push(at);
    }
    if down {
        tail.reverse();
        path.splice(..0, tail);
    } else {
        path.extend(tail);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::Database;

    /// 출발하는 열차는 오른쪽, 들어오는 열차는 왼쪽 문이 열린다(안전문 띠, 사진 5655, 6827, 6835). 두 방향이 한
    /// 선로에 서고, 그 선로는 정차점 너머에서 옛 유치선으로 이어진다.
    #[test]
    fn the_new_platform_at_jangam_lies_towards_the_depot() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
        for c in db.trunk("K7") {
            let st = c.stations.iter().find(|s| s.stop.code == "709").unwrap();
            assert_eq!(c.door_side(st), c.dir, "{}", c.dir);
            let away = |[x, z]: XY| {
                let near = |d: f64| c.frame(d);
                (-1000..=1000)
                    .map(|i| near(st.d + f64::from(i) * 0.5))
                    .map(|p| (p.x - x).hypot(p.z - z))
                    .fold(f64::INFINITY, f64::min)
            };
            for p in ROAD.iter().chain(&BEYOND[..14]).chain([&JOIN]) {
                assert!(away(*p) < 0.7, "{} {p:?} {:.2}", c.dir, away(*p));
            }
            // 옛 정차점.
            let old = away([6636.6, -14892.6]);
            println!("{} 옛 선로에서 {old:.1} m", c.dir);
            assert!((12.5..14.5).contains(&old));
            // 승강장과 그 앞뒤에서 급하게 꺾이지 않는다.
            let tight = (-100..=90).map(|i| c.curvature(st.d + f64::from(i) * 2.).abs()).fold(0., f64::max);
            println!("{} 가장 급한 반지름 {:.0} m", c.dir, 1. / tight);
            assert!(tight < 1. / 150.);
        }
    }
}
