//! 본선을 같은 높이에서 건너는 도로. 경의중앙선 건널목에는 차단기와 포장이 있었지만 그 위의
//! 도로는 열차 자리에 막힌 길로 여겨 차까지 지워졌다. 차는 길 끝에서 사라졌고, 차단기는
//! 플레이어의 열차에만 내려왔다. 여기서 차가 건널 높이와 설 자리, 다른 열차의 접근을 정한다.
use super::gyeongwon_river::{Pose, crossing_pose, gyeongwon_crossings};
use super::road_network::Road;
use super::road_traffic::TrafficLane;
use crate::course::Course;
use crate::js;

/// 선로 한가운데서 정지선까지. 차단기는 6 m쯤에 있다.
pub const STOP: f64 = 8.;
/// 정지선에서 건널목을 다 빠져나간 자리까지.
pub const CLEAR: f64 = STOP * 2.;

/// 도로 한 토막이 건너는 건널목.
#[derive(Clone, Copy, Debug)]
pub struct RailCrossing {
    /// `gyeongwon_crossings`의 차례.
    pub site: usize,
    /// 토막의 시작에서 선로 한가운데까지. 토막 밖일 수도 있다.
    pub at: f64,
    /// 양 끝의 도로면.
    pub level: [f64; 2],
}
/// 차가 다니는 폭의 도로만 본다. 나란한 길과 다리는 아니다.
pub fn rail_crossing(c: &Course, r: &Road) -> Option<RailCrossing> {
    if c.line.code != "Kc" || r.bridge || r.width < 6. {
        return None;
    }
    let length = r.length();
    let (dx, dz) = ((r.u - r.x) / length, (r.v - r.z) / length);
    gyeongwon_crossings(c).0.iter().enumerate().find_map(|(site, p)| {
        // 두 선로의 가운데.
        let f = c.frame(p.d);
        let q = super::way::gap_at(c, p.d) * 0.5 * c.layout_sign(p.d);
        let (x, z) = (f.x - f.dz * q, f.z + f.dx * q);
        let at = (x - r.x) * dx + (z - r.z) * dz;
        let aside = (z - r.z) * dx - (x - r.x) * dz;
        if p.service || js::abs(aside) > 3. || at < -STOP || at > length + STOP || js::abs(f.dx * dx + f.dz * dz) > 0.75 {
            return None;
        }
        // 이음매가 있는 끝은 포장과 같은 높이, 선로 사이의 끝은 레일 머리.
        let level = [[r.x, r.z], [r.u, r.v]].map(|[x, z]| {
            let joint = p.joints.iter().find(|j| js::hypot(&[j[0] - x, j[1] - z]) < 1.);
            f.y + joint.map_or(-0.02, |j| j[2])
        });
        Some(RailCrossing { site, at, level })
    })
}
/// 이 토막에 있는 정지선. `lanes`는 이 토막의 차로이다.
pub fn stop_for_trains(lanes: &mut [TrafficLane], crossing: &RailCrossing) {
    for lane in lanes {
        let at = crossing.at - lane.sign * STOP;
        if (0. ..lane.length).contains(&at) {
            lane.stop = Some(lane.offset + at);
            lane.rail = Some(crossing.site);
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
pub fn crossing_poses(c: &Course, position: f64, time: f64, others: &[Cars]) -> Vec<Pose> {
    if c.line.code != "Kc" {
        return vec![];
    }
    let sites = gyeongwon_crossings(c);
    let poses = sites.0.iter().map(|p| {
        let f = c.frame(p.d);
        let own = crossing_pose(p.d - position, c.half_train, time);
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
