//! 본선을 같은 높이에서 건너는 도로. 경의중앙선 건널목에는 차단기와 포장이 있었지만 그 위의
//! 도로는 열차 자리에 막힌 길로 여겨 차까지 지워졌다. 차는 길 끝에서 사라졌고, 차단기는
//! 플레이어의 열차에만 내려왔다. 여기서 차가 건널 높이와 설 자리, 다른 열차의 접근을 정한다.
use super::gyeongwon_river::{Pose, crossing_pose, gyeongwon_crossings};
use super::road_network::Road;
use super::road_traffic::TrafficLane;
use super::way::gap_at;
use crate::course::Course;
use crate::js;
use std::sync::Arc;

/// 차단기가 있는 건널목의 선로 한가운데서 정지선까지. 차단기는 6 m쯤에 있다.
const STOP: f64 = 8.;

/// OSM에서 열차가 달리는 선로를 같은 높이로 건너는 도로의 점들(railway=level_crossing). 지도의
/// 도로와 만나는 것만 적었다. 자리는 절대 좌표라 어느 노선, 어느 방향에서도 같다.
/// 차단기 모형은 아직 없다. 포장은 보통 도로로 그린다.
const LEVEL: &[(&str, &[[f64; 2]])] = &[
    ("월롱 통일로", &[[-16681., -24668.], [-16682.2, -24654.7], [-16685., -24702.], [-16681.7, -24628.5]]),
    ("백마 고풍로43번길", &[[-16353., -10526.]]),
    ("문산 통일로 북행", &[[-16724.3, -32974.]]),
    ("문산 통일로 남행", &[[-16719.8, -32995.]]),
    ("임진강", &[[-20012., -35750.]]),
    ("임진강 말우물길", &[[-19286., -35634.]]),
    ("운천", &[[-19030., -35416.]]),
    ("운천 통일로2033번길", &[[-18436., -34873.]]),
    ("회기", &[[7268., -2811.]]),
];
/// 레일 머리에서 도로면까지.
const HEAD: f64 = -0.02;

/// 비스듬한 건널목은 길을 따라 길다. 건널목에서 이만큼 안의 도로 끝이 선로 자리에 들면 레일 높이에 맞춘다.
const SPREAD: f64 = 60.;

struct Level {
    nodes: &'static [[f64; 2]],
    d: f64,
    y: f64,
    /// 건널목 둘레 선로 한가운데의 자리와 도로면의 높이, 2차로 길의 포장이 레일에 닿는 반폭. 1 m마다.
    bed: Vec<[f64; 4]>,
}
struct Levels(Vec<Level>);
/// 이 노선이 땅 위에서 지나는 건널목.
fn levels(c: &Course) -> Arc<Levels> {
    c.memo.get(|| {
        let mut found: Vec<(f64, f64)> = vec![(9., 0.); LEVEL.len()];
        let mut d = 0.;
        while d < c.length {
            let p = c.frame(d);
            let q = gap_at(c, d) * 0.5 * c.layout_sign(d);
            let (x, z) = (p.x - p.dz * q, p.z + p.dx * q);
            for ((_, nodes), best) in LEVEL.iter().zip(&mut found) {
                let r = nodes.iter().map(|n| js::hypot(&[n[0] - x, n[1] - z])).fold(f64::INFINITY, js::min);
                if r < best.0 {
                    *best = (r, d);
                }
            }
            d += 1.;
        }
        let near = LEVEL.iter().zip(found).filter(|(_, (r, d))| *r < 9. && !c.tunnel(*d));
        let bed = |d: f64| {
            let p = c.frame(d);
            let gap = gap_at(c, d) * 0.5;
            let q = gap * c.layout_sign(d);
            [p.x - p.dz * q, p.z + p.dx * q, p.y + HEAD, js::abs(gap) + 4.4]
        };
        let around = |d: f64| js::upto(js::max(0., d - SPREAD), js::min(c.length, d + SPREAD), 1.).map(bed).collect();
        Levels(near.map(|((_, nodes), (_, d))| Level { nodes, d, y: c.frame(d).y + HEAD, bed: around(d) }).collect())
    })
}
/// 건널목 위에 놓인 도로의 끝이면 그 도로면의 높이.
pub fn level_node(c: &Course, x: f64, z: f64) -> Option<f64> {
    let levels = levels(c);
    let at = levels.0.iter().find(|l| l.nodes.iter().any(|n| js::hypot(&[n[0] - x, n[1] - z]) < 1.));
    at.map(|l| l.y).or_else(|| {
        let far = |p: &[f64; 4]| js::hypot(&[p[0] - x, p[1] - z]);
        let points = levels.0.iter().flat_map(|l| &l.bed);
        points.min_by(|a, b| far(a).total_cmp(&far(b))).filter(|p| far(p) < p[3]).map(|p| p[2])
    })
}

/// 도로 한 토막이 건너는 건널목.
#[derive(Clone, Copy, Debug)]
pub struct RailCrossing {
    /// `crossing_poses`의 차례.
    pub site: usize,
    /// 토막의 시작에서 선로 한가운데까지. 토막 밖일 수도 있다.
    pub at: f64,
    /// 거기서 정지선까지.
    pub stop: f64,
    /// 양 끝의 도로면. 포장을 건널목이 스스로 까는 곳에만 쓴다.
    pub level: [f64; 2],
}
/// 차가 다니는 폭의 도로만 본다. 나란한 길과 다리는 아니다.
pub fn rail_crossing(c: &Course, r: &Road) -> Option<RailCrossing> {
    if r.bridge || r.width < 6. {
        return None;
    }
    let length = r.length();
    let (dx, dz) = ((r.u - r.x) / length, (r.v - r.z) / length);
    // 두 선로의 가운데에서 이 길까지: 길을 따라간 거리, 옆으로 벗어난 거리, 선로와 이루는 각의 코사인.
    let meet = |d: f64| {
        let f = c.frame(d);
        let q = gap_at(c, d) * 0.5 * c.layout_sign(d);
        let (x, z) = (f.x - f.dz * q - r.x, f.z + f.dx * q - r.z);
        (f.y, x * dx + z * dz, js::abs(z * dx - x * dz), js::abs(f.dx * dx + f.dz * dz))
    };
    let sites = gyeongwon_crossings(c);
    let barrier = sites.0.iter().enumerate().find_map(|(site, p)| {
        let (y, at, aside, along) = meet(p.d);
        if p.service || aside > 3. || at < -STOP || at > length + STOP || along > 0.75 {
            return None;
        }
        // 이음매가 있는 끝은 포장과 같은 높이, 선로 사이의 끝은 레일 머리.
        let level = [[r.x, r.z], [r.u, r.v]].map(|[x, z]| {
            let joint = p.joints.iter().find(|j| js::hypot(&[j[0] - x, j[1] - z]) < 1.);
            y + joint.map_or(HEAD, |j| j[2])
        });
        Some(RailCrossing { site, at, stop: STOP, level })
    });
    barrier.or_else(|| {
        levels(c).0.iter().enumerate().find_map(|(i, l)| {
            let (y, at, aside, along) = meet(l.d);
            // 비스듬할수록 멀리 선다. 가장 바깥 차로의 차도 선로 중심에서 4.5 m 떨어진다. 길이
            // 건널목에서 꺾이고 `l.d`가 한가운데서 몇 m 어긋나므로 2 m를 더 둔다. 월롱 통일로에서는
            // 38 m로도 맨 앞 차가 열차 자리에 섰다.
            let across = js::max(0.25, js::sqrt(1. - along * along));
            let stop = js::min(52., (gap_at(c, l.d).abs() * 0.5 + 6.5 + r.width * 0.5 * along) / across);
            let close = aside < 6. && at > -stop && at < length + stop;
            close.then_some(RailCrossing { site: sites.0.len() + i, at, stop, level: [y + HEAD; 2] })
        })
    })
}
/// 건널목에 닿는 길인가. 차가 다니지 않는 좁은 길도 센다.
pub fn at_crossing(c: &Course, r: &Road) -> bool {
    gyeongwon_crossings(c).0.iter().any(|p| {
        let f = c.frame(p.d);
        let ends = [[r.x, r.z], [r.u, r.v], [(r.x + r.u) / 2., (r.z + r.v) / 2.]];
        ends.iter().any(|[x, z]| js::hypot(&[x - f.x, z - f.z]) < 30.)
    })
}
/// 이 자리의 차가 건널목 위에 있는가. 차는 열차가 오기 전에 비킨다.
pub fn on_crossing(c: &Course, x: f64, z: f64) -> bool {
    let near = |d: f64, r: f64| js::hypot(&[c.frame(d).x - x, c.frame(d).z - z]) < r;
    gyeongwon_crossings(c).0.iter().any(|p| near(p.d, 12.)) || levels(c).0.iter().any(|l| near(l.d, if l.nodes.len() > 1 { 45. } else { 15. }))
}
/// 이 토막에 있는 정지선. `lanes`는 이 토막의 차로이다.
pub fn stop_for_trains(lanes: &mut [TrafficLane], crossing: &RailCrossing) {
    for lane in lanes {
        let centre = (lane.offset + crossing.at) * lane.sign;
        lane.track = Some([centre - crossing.stop, centre + crossing.stop]);
        let at = crossing.at - lane.sign * crossing.stop;
        if (0. ..lane.length).contains(&at) {
            lane.stop = Some(lane.offset + at);
            lane.rail = Some((crossing.site, crossing.stop * 2.));
        }
    }
}

/// 다른 열차의 칸들: x, z와 가는 방향.
pub type Cars = Vec<[f64; 4]>;
/// 칸의 자리와 회전에서. 열차는 회전한 -z 쪽으로 간다.
pub fn car([x, _, z]: [f64; 3], [_, yaw, _]: [f64; 3]) -> [f64; 4] {
    [x, z, -js::sin(yaw), -js::cos(yaw)]
}
/// 건널목 앞의 열차 하나: 가운데가 건널목까지 남은 거리와 길이의 반.
fn approach(x: f64, z: f64, cars: &[[f64; 4]]) -> Option<[f64; 2]> {
    let (mut near, mut far) = (f64::INFINITY, f64::NEG_INFINITY);
    for &[a, b, dx, dz] in cars {
        let (along, aside) = ((x - a) * dx + (z - b) * dz, (z - b) * dx - (x - a) * dz);
        if js::abs(aside) < 120. {
            (near, far) = (js::min(near, along), js::max(far, along));
        }
    }
    (near <= far).then(|| [(near + far) * 0.5, (far - near) * 0.5 + 10.])
}
/// 건널목마다 차단기의 각도와 경보등. 어느 열차든 오면 내려온다.
pub fn crossing_poses(c: &Course, position: f64, time: f64, others: impl FnOnce() -> Vec<Cars>) -> Vec<Pose> {
    let (sites, levels) = (gyeongwon_crossings(c), levels(c));
    if sites.0.is_empty() && levels.0.is_empty() {
        return vec![];
    }
    let others = others();
    let poses = sites.0.iter().map(|p| p.d).chain(levels.0.iter().map(|l| l.d)).map(|d| {
        let f = c.frame(d);
        let own = crossing_pose(d - position, c.half_train, time);
        others.iter().filter_map(|cars| approach(f.x, f.z, cars)).fold(own, |pose, [distance, half]| {
            let other = crossing_pose(distance, half, time);
            Pose { angle: js::min(pose.angle, other.angle), blink: js::max(pose.blink, other.blink) }
        })
    });
    poses.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_train_closes_the_crossing_from_either_side() {
        // 200 m 앞에서 다가오는 네 칸, 지나간 네 칸.
        let cars = |from: f64, way: f64| -> Cars { (0..4).map(|i| [0., from + f64::from(i) * 20. * from.signum(), 0., way]).collect() };
        for (cars, closed) in [(cars(200., -1.), true), (cars(-200., 1.), true), (cars(200., 1.), false), (cars(-200., -1.), false)] {
            let [distance, half] = approach(0., 0., &cars).unwrap();
            assert_eq!(crossing_pose(distance, half, 0.).blink >= 0., closed, "{distance} {half}");
        }
    }
}
