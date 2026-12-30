//! 본선을 같은 높이에서 건너는 도로. 경의중앙선 건널목에는 차단기와 포장이 있었지만 그 위의
//! 도로는 열차 자리에 막힌 길로 여겨 차까지 지워졌다. 차는 길 끝에서 사라졌고, 차단기는
//! 플레이어의 열차에만 내려왔다. 여기서 차가 건널 높이와 설 자리, 다른 열차의 접근을 정한다.
use super::gyeongwon_river::{Pose, crossing_pose, gyeongwon_crossings};
use super::road_network::Road;
use super::road_traffic::TrafficLane;
use super::way::gap_at;
use crate::course::Course;
use crate::js;
use crate::lines::nearest;
use crate::material::WEB_LOOK;
use std::sync::Arc;

/// 차단기가 있는 건널목의 선로 한가운데서 정지선까지. 차단기는 6 m쯤에 있다.
const STOP: f64 = 8.;

/// OSM에서 열차가 달리는 선로를 같은 높이로 건너는 도로의 점들(railway=level_crossing). 지도의
/// 도로와 만나는 것만 적었다. 월롱의 통일로 한쪽도 그렇게 적혀 있지만 뺐다. 9 m 옆의 반대쪽은 다리이고, 한
/// 큰길의 두 차도가 다리와 건널목으로 갈릴 수는 없다고 보았다(추정, cut_roads.rs의 TONGIL). 자리는 절대 좌표라 어느 노선, 어느 방향에서도 같다.
/// 차단기 모형은 백마에만 있다(props/placing/crossing_motion.rs). 포장은 보통 도로로 그린다.
const LEVEL: &[(&str, &[[f64; 2]])] = &[
    ("백마 고풍로43번길", &[[-16353., -10526.]]),
    ("문산 통일로 북행", &[[-16724.3, -32974.]]),
    ("문산 통일로 남행", &[[-16719.8, -32995.]]),
    ("임진강", &[[-20012., -35750.]]),
    ("임진강 말우물길", &[[-19286., -35634.]]),
    ("운천", &[[-19030., -35416.]]),
    ("운천 통일로2033번길", &[[-18436., -34873.]]),
    ("회기", &[[7268., -2811.]]),
];
/// 건널목에서 20 m 안에 있는 도로의 다음 점. 여기까지 레일 높이로 둔다. 건널목의 점에서 바로 내려가면 가까운
/// 선로 앞에서 포장이 자갈과 케이블 트로프 밑으로 묻힌다. 백마의 사진(41255, 27186)에서는 아스팔트가 레일
/// 머리까지 평평하게 이어진다. 다른 세 곳은 같은 꼴이라 함께 둔 것이고 사진으로 확인하지 않았다.
/// 문산의 두 길은 선로를 20도쯤으로 비스듬히 건너, 다음 점까지 25~30 m를 가는 동안에도 레일 위에 있다. 거기서
/// 땅의 높이로 돌아가면 아스팔트가 레일을 덮는다.
const APPROACH: &[(&str, [f64; 2])] = &[
    ("백마 고풍로43번길", [-16341., -10533.]),
    ("백마 고풍로43번길", [-16367., -10515.]),
    ("임진강", [-20014., -35731.]),
    ("임진강 말우물길", [-19275., -35648.]),
    ("운천 통일로2033번길", [-18424., -34885.]),
    ("문산 통일로 북행", [-16729.2, -33004.]),
    ("문산 통일로 북행", [-16721.5, -32947.9]),
    ("문산 통일로 남행", [-16715.8, -32968.]),
    ("문산 통일로 남행", [-16723.9, -33020.]),
];
/// 레일 머리에서 도로면까지. 포장을 건널목이 스스로 까는 곳.
const HEAD: f64 = -0.02;
/// 보통 도로가 건너는 곳. 길은 토막마다 곧고 겹친 끝은 1 cm쯤 솟을 수 있어, 2 cm로는 문산에서 레일이
/// 3 m쯤 덮였다. 추정.
const PAVED: f64 = -0.04;

/// 비스듬한 건널목은 길을 따라 길다. 건널목에서 이만큼 안의 도로 끝이 선로 자리에 들면 레일 높이에 맞춘다.
const SPREAD: f64 = 60.;

struct Level {
    name: &'static str,
    nodes: &'static [[f64; 2]],
    d: f64,
    y: f64,
    /// 건널목 둘레 선로 한가운데의 자리와 도로면의 높이, 2차로 길의 포장이 레일에 닿는 반폭. 1 m마다.
    bed: Vec<[f64; 4]>,
    /// 이 건널목이 높이를 정하는 도로의 끝이 모두 드는 네모: 서, 북, 동, 남.
    around: [f64; 4],
}
struct Levels(Vec<Level>);
/// 건널목의 점과 그 앞의 점은 1 m, 선로의 점은 포장의 반폭 안에서만 답한다. 그 거리에 1 cm를 더해 감싼다.
fn around(name: &str, nodes: &[[f64; 2]], bed: &[[f64; 4]]) -> [f64; 4] {
    let r = bed.iter().map(|p| p[3]).fold(1., js::max) + 0.01;
    let before = APPROACH.iter().filter(|(of, _)| *of == name).map(|(_, p)| *p);
    let points = bed.iter().map(|p| [p[0], p[1]]).chain(nodes.iter().copied()).chain(before);
    points.fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |[a, b, u, v], [x, z]| {
        [js::min(a, x - r), js::min(b, z - r), js::max(u, x + r), js::max(v, z + r)]
    })
}
/// 이 노선이 땅 위에서 지나는 건널목.
fn levels(c: &Course) -> Arc<Levels> {
    c.memo.get(|| find_levels(c))
}
fn find_levels(c: &Course) -> Levels {
    let mut found: Vec<(f64, f64)> = vec![(9., 0.); LEVEL.len()];
    let mut d = 0.;
    while d < c.length {
        let p = c.frame(d);
        // 두 선로의 가운데가 이 선로에서 1 km 가까이 떨어진 곳은 없으므로, 그보다 먼 건널목에는 9 m 안에 들지 못한다.
        let far = |n: &[f64; 2]| js::abs(n[0] - p.x) > 1000. || js::abs(n[1] - p.z) > 1000.;
        if LEVEL.iter().all(|(_, nodes)| nodes.iter().all(far)) {
            d += 1.;
            continue;
        }
        let q = gap_at(c, d) * 0.5 * c.layout_sign(d);
        let (x, z) = (p.x - p.dz * p.onto(q), p.z + p.dx * p.onto(q));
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
        [p.x - p.dz * p.onto(q), p.z + p.dx * p.onto(q), p.y + PAVED, js::abs(gap) + 4.4]
    };
    let level = |d: f64| -> Vec<[f64; 4]> { js::upto(js::max(0., d - SPREAD), js::min(c.length, d + SPREAD), 1.).map(bed).collect() };
    let made = near.map(|((name, nodes), (_, d))| {
        let bed = level(d);
        Level { name, nodes, d, y: c.frame(d).y + PAVED, around: around(name, nodes, &bed), bed }
    });
    Levels(made.collect())
}
/// 길 가운데에서 울타리와 벽을 비울 거리, 추정. 선로와 거의 나란히 건너는 길은 넓게 비운다.
fn open_half(name: &str) -> f64 {
    match name {
        "문산 통일로 북행" | "문산 통일로 남행" => 35.,
        _ => 10.,
    }
}
#[cfg(test)]
thread_local! {
    /// 어느 모습으로 빌드했든 건널목을 비우거나 비우지 않는다.
    pub(crate) static OPENED: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}
/// 건널목과 그 앞을 비우는가. 웹과 견줄 때는 아니다.
pub fn opened() -> bool {
    #[cfg(test)]
    let open = OPENED.get().unwrap_or(!WEB_LOOK);
    #[cfg(not(test))]
    let open = !WEB_LOOK;
    open
}
/// 선로변의 것이 비켜야 하는 건널목: 자리와 `open_half`. 웹과 견줄 때는 없다.
pub fn level_openings(c: &Course) -> Vec<[f64; 2]> {
    if opened() { levels(c).0.iter().map(|l| [l.d, open_half(l.name)]).collect() } else { vec![] }
}
/// 건널목 둘레의 땅은 선로와 같은 높이다. 사진 41255, 27186, 46462, 2505, 42716의 백마에는 철망뿐이고 벽이 없다.
/// 땅의 자료가 거칠어 조금 높게 나와도 절토의 옹벽을 세우지 않는다. 거리와 높이는 추정.
pub fn flat_at_level(c: &Course, d: f64, upper: f64) -> bool {
    upper < 1.5 && level_openings(c).iter().any(|[at, _]| js::abs(d - at) < 150.)
}
/// 길을 곧게 건너는 건널목의 차도와 보도 반폭에 기둥의 발을 더한 것. 추정.
const KERB: f64 = 7.;
/// `d`에 세울 전차선 기둥의 자리. 30 m마다 세우면 차도 한가운데 설 수 있어 길의 가까운 가장자리로 옮긴다.
/// 비스듬히 건너는 길은 길어서 옮기지 않는다.
pub fn off_the_road(c: &Course, d: f64) -> f64 {
    let road = level_openings(c).into_iter().find(|[at, half]| *half <= 10. && js::abs(d - at) < KERB);
    road.map_or(d, |[at, _]| if d < at { at - KERB } else { at + KERB })
}
/// `a`에서 `z`까지에서 건널목의 길을 뺀 나머지.
pub fn beside_levels(c: &Course, a: f64, z: f64) -> Vec<(f64, f64)> {
    let mut out = vec![(a, z)];
    for [d, half] in level_openings(c) {
        let cut = |(p, q): (f64, f64)| [(p, js::min(q, d - half)), (js::max(p, d + half), q)].into_iter().filter(|(u, v)| v - u > 0.01);
        out = out.into_iter().flat_map(cut).collect();
    }
    out
}
/// 이 노선이 지나는 건널목의 이름, 지도의 점들, 자리.
#[cfg(test)]
pub(super) fn level_sites(c: &Course) -> Vec<(&'static str, &'static [[f64; 2]], f64)> {
    levels(c).0.iter().map(|l| (l.name, l.nodes, l.d)).collect()
}
/// 건널목 위에 놓인 도로의 끝이면 그 도로면의 높이.
pub fn level_node(c: &Course, x: f64, z: f64) -> Option<f64> {
    let levels = c.memo.peek(|| find_levels(c));
    // 온 도시의 도로 끝을 묻는데 거의 모두 건널목에서 멀다.
    let away = |l: &Level| x < l.around[0] || z < l.around[1] || x > l.around[2] || z > l.around[3];
    if levels.0.iter().all(away) {
        return None;
    }
    let close = |n: &[f64; 2]| js::abs(n[0] - x) < 1. && js::abs(n[1] - z) < 1. && js::hypot(&[n[0] - x, n[1] - z]) < 1.;
    let before = |l: &&Level| !WEB_LOOK && APPROACH.iter().any(|(name, n)| *name == l.name && close(n));
    let off = |p: &&[f64; 4]| [p[0] - x, p[1] - z];
    let at = levels.0.iter().find(|l| l.nodes.iter().any(close)).map(|l| l.y);
    // 앞뒤의 점은 바로 옆 선로의 높이라, 비탈진 선로도 길과 나란히 오르내린다.
    let beside = || nearest(levels.0.iter().find(before)?.bed.iter(), off).map(|(_, p)| p[2]);
    at.or_else(beside).or_else(|| {
        let points = levels.0.iter().flat_map(|l| &l.bed);
        nearest(points, off).filter(|(far, p)| *far < p[3]).map(|(_, p)| p[2])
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
/// 차가 다니는 도로만 본다. 나란한 길과 다리는 아니다.
pub fn rail_crossing(c: &Course, r: &Road) -> Option<RailCrossing> {
    if r.bridge || !r.is_street() {
        return None;
    }
    let length = r.length();
    let (dx, dz) = ((r.u - r.x) / length, (r.v - r.z) / length);
    // 두 선로의 가운데에서 이 길까지: 길을 따라간 거리, 옆으로 벗어난 거리, 선로와 이루는 각의 코사인.
    let meet = |d: f64| {
        let f = c.frame(d);
        let q = gap_at(c, d) * 0.5 * c.layout_sign(d);
        let (x, z) = (f.x - f.dz * f.onto(q) - r.x, f.z + f.dx * f.onto(q) - r.z);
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
            // 건널목에서 꺾이고 `l.d`가 한가운데서 몇 m 어긋나므로 2 m를 더 둔다.
            let across = js::max(0.25, js::sqrt(1. - along * along));
            let stop = js::min(52., (gap_at(c, l.d).abs() * 0.5 + 6.5 + r.width * 0.5 * along) / across);
            let close = aside < 6. && at > -stop && at < length + stop;
            close.then_some(RailCrossing { site: sites.0.len() + i, at, stop, level: [y + PAVED; 2] })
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
        lane.track = Some((crossing.site, [centre - crossing.stop, centre + crossing.stop]));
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
    use crate::material::{Mat, Surfaces};
    use crate::model::Shape;
    use crate::scene::cut_sides::concrete;
    use crate::scene::gyeongui::footbridge_at;
    use crate::scene::way::{outer_axis, track_section};
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    /// 지어진 선로 구간에서 백마 건널목의 길 위, 선로 옆 2.4~12 m, 레일 위 0.4~3.5 m에 있는 벽과
    /// 울타리의 점과, 문산 쪽 `back` m 앞의 가장 높은 벽.
    fn beside_baengma(c: &Arc<Course>, back: f64) -> (usize, f64) {
        let [x, z] = LEVEL[0].1[0];
        let at = levels(c).0.iter().find(|l| l.nodes == LEVEL[0].1).unwrap().d;
        let kit = Surfaces::open();
        // 건널목이나 벽 둘레의 점: 선로를 따라, 옆으로, 레일 위로.
        let points = |d: f64, x: f64, z: f64, concrete: bool| -> Vec<[f64; 3]> {
            let f = c.frame(d);
            let k = js::floor(d / 60.);
            let built = [k - 1., k, k + 1.].map(|k| track_section(c, &kit, k * 60., (k + 1.) * 60.).model);
            let sweeps = built.iter().flat_map(|m| &m.draws).filter(|d| d.instances.is_empty() && (!concrete || d.material == Mat::CEMENT));
            let shapes = sweeps.filter_map(|d| if let Shape::Standard(g) = &d.shape { Some(g.clone()) } else { None });
            // 길 위에서는 상자로 놓은 벽도 본다. 기둥처럼 짧은 것은 아니다. 옹벽의 높이를 잴 때는 뽑아 만든 벽만 본다.
            let boxes = built.iter().flat_map(|m| &m.draws).filter(|_| !concrete).flat_map(|d| &d.instances);
            let long = boxes.map(|i| i.columns.map(|c| c.map(f64::from))).filter(|m| [m[0], m[2]].iter().any(|v| js::hypot(&[v[0], v[2]]) > 2.));
            let corners = long.flat_map(|m| {
                (0..8).map(move |k| {
                    let half = |axis: usize| if k >> axis & 1 == 0 { -0.5 } else { 0.5 };
                    std::array::from_fn(|r| m[3][r] + (0..3).map(|axis| m[axis][r] * half(axis)).sum::<f64>())
                })
            });
            shapes
                .flat_map(|g| g.vertices.iter().map(|v| v.position.map(f64::from)).collect::<Vec<_>>())
                .chain(corners)
                .map(|[u, y, v]| [(u - x) * f.dx + (v - z) * f.dz, (v - z) * f.dx - (u - x) * f.dz, y - f.y])
                .collect()
        };
        let road = points(at, x, z, false).into_iter().filter(|[s, q, y]| js::abs(*s) < 5. && (2.4..12.).contains(&js::abs(*q)) && (0.4..3.5).contains(y)).count();
        let d = at - c.dir * back;
        let f = c.frame(d);
        let wall = points(d, f.x, f.z, true).into_iter().filter(|[s, q, y]| js::abs(*s) < 3. && (5. ..14.).contains(&js::abs(*q)) && *y < 6.2);
        (road, wall.map(|p| p[2]).fold(0., js::max))
    }
    /// `back` m 앞의 바깥 선로에서 2.4~3.4 m, 레일 위 0.4~4.5 m에 있는 콘크리트의 점. 땅을 받치는 낮은
    /// 옹벽은 앱에서는 훑어 만들고 웹과 견줄 때는 복제한 상자라 둘 다 본다. 절토의 옹벽은 더 멀다.
    fn walls_before_baengma(c: &Arc<Course>, back: f64) -> usize {
        let d = levels(c).0.iter().find(|l| l.nodes == LEVEL[0].1).unwrap().d - c.dir * back;
        let (f, k, kit) = (c.frame(d), js::floor(d / 60.0_f64), Surfaces::open());
        let built = [k - 1.0_f64, k, k + 1.0_f64].map(|k| track_section(c, &kit, k * 60.0_f64, (k + 1.0_f64) * 60.0_f64).model);
        let [left, right] = [-1.0_f64, 1.0_f64].map(|side| outer_axis(c, d, side));
        let near = |[u, y, v]: &[f64; 3]| {
            let along = (u - f.x) * f.dx + (v - f.z) * f.dz;
            let x = f.flat((v - f.z) * f.dx - (u - f.x) * f.dz) * c.layout_sign(d);
            js::abs(along) < 5.0_f64 && (2.4_f64..3.4_f64).contains(&js::max(left - x, x - right)) && (0.4_f64..4.5_f64).contains(&(y - f.y))
        };
        concrete(&built).iter().flatten().filter(|p| near(p)).count()
    }
    #[test]
    fn nothing_stands_across_the_road_at_baengma() {
        let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for line in ["Kc", "KcS", "Ki"] {
            for dir in [1., -1.] {
                let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let at = levels(&c).0.iter().find(|l| l.nodes == LEVEL[0].1).unwrap().d;
                println!("{line} {dir:+}: 레일 높이 {:?}", [-300., -150., 0., 150.].map(|u| js::round(c.frame(at + dir * u).y * 100.) / 100.));
                // 비우지 않으면 벽이 길을 막는다. 이 시험이 벽을 볼 수 있다는 뜻이다.
                OPENED.set(Some(false));
                assert!(beside_baengma(&c, 260.).0 > 0, "{line} {dir}");
                // 절토의 옹벽은 건널목의 앞과 위와 뒤, 승강장 앞까지 섰다.
                const PLACES: [f64; 6] = [900.0_f64, 560.0_f64, 300.0_f64, 100.0_f64, 0.0_f64, -150.0_f64];
                let shut = PLACES.map(|back| walls_before_baengma(&c, back));
                assert!(shut.iter().all(|n| *n > 0), "{line} {dir} {shut:?}");
                OPENED.set(Some(true));
                let (road, far) = beside_baengma(&c, 800.);
                assert_eq!(road, 0, "{line} {dir}");
                assert_eq!(PLACES.map(|back| walls_before_baengma(&c, back)), [0; 6], "{line} {dir}");
                // 멀리서는 높은 벽이 그대로 서고, 끝은 낮아졌다가 없어진다.
                assert!(far > 5.5, "{line} {dir} {far}");
                let [half, low, none, bridge] = [675., 602., 570., 455.].map(|back| beside_baengma(&c, back).1);
                assert!(far > half && half > low && low > 0.3 && low < 2. && none < 0.3, "{line} {dir} {half} {low} {none}");
                // 육교는 벽 없이 자기 다리로 서고, 두 방향에서 건널목까지의 거리가 같다.
                if let Some(d) = footbridge_at(&c) {
                    let at = levels(&c).0.iter().find(|l| l.nodes == LEVEL[0].1).unwrap().d;
                    assert!(bridge < 0.3 && js::abs((at - d) * dir - 455.) < 0.01, "{line} {dir} {bridge} {d}");
                } else {
                    assert_eq!(line, "Ki");
                }
            }
        }
        OPENED.set(None);
    }

    /// 옆 선로에서 떼어 놓는 표가 건널목의 점과 그 앞의 점을 옮기지 않는다. 문산에서는 건너는 그 선로를 나란한 선로로
    /// 보고 앞뒤 토막을 2 m 밀고 5.6 m로 좁혀, 점이 `APPROACH`와 어긋나고 연석과 보도가 사라졌다.
    #[test]
    fn the_table_beside_the_yards_leaves_the_crossings_alone() {
        let table: Vec<[f64; 10]> = serde_json::from_str(include_str!("../data/yard-roads.json")).unwrap();
        let nodes: Vec<[f64; 2]> = LEVEL.iter().flat_map(|(_, n)| n.iter().copied()).chain(APPROACH.iter().map(|(_, n)| *n)).collect();
        for [x, z, u, v, x1, z1, u1, v1, width, _] in table {
            for ([x, z], [x1, z1]) in [([x, z], [x1, z1]), ([u, v], [u1, v1])] {
                // 이름이 같은 다른 길의 끝까지 보지 않게 바로 그 점만 고른다.
                if nodes.iter().any(|n| js::hypot(&[n[0] - x, n[1] - z]) < 0.2) {
                    assert!(js::hypot(&[x1 - x, z1 - z]) < 0.2 && width >= 6., "({x}, {z}) → ({x1}, {z1}), 폭 {width}");
                }
            }
        }
    }

    /// 백마에서 포장은 두 선로와 그 바깥의 트로프(선로에서 2.9 m)까지 자갈 위에 있다.
    /// 문산의 두 길은 레일 위를 지나는 동안 레일 머리보다 높지 않다.
    #[test]
    fn the_pavement_leaves_the_rails_free_at_munsan() {
        let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { db.route("KcN").stops.len() - 1 };
            let (plan, tracks) = departure(&db, "KcN", start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let all = levels(&c);
            let mut seen = 0;
            for l in all.0.iter().filter(|l| l.name.starts_with("문산")) {
                let [x, z] = l.nodes[0];
                for (_, n) in APPROACH.iter().filter(|(name, _)| *name == l.name) {
                    let (from, to) = (level_node(&c, x, z).unwrap(), level_node(&c, n[0], n[1]).unwrap());
                    let length = js::hypot(&[n[0] - x, n[1] - z]);
                    for t in js::upto(0., length, 1.) {
                        let (u, v) = (x + (n[0] - x) * t / length, z + (n[1] - z) * t / length);
                        let far = |p: &[f64; 4]| js::hypot(&[p[0] - u, p[1] - v]);
                        let bed = l.bed.iter().min_by(|a, b| far(a).total_cmp(&far(b))).unwrap();
                        // 차도의 반폭과 레일까지.
                        if far(bed) < 4.3 {
                            let over = from + (to - from) * t / length - bed[2] + PAVED;
                            assert!((-0.08..-0.024).contains(&over), "{dir} {} {t} {over}", l.name);
                            seen += 1;
                        }
                    }
                }
            }
            assert!(seen > 30, "{dir} {seen}");
        }
    }
    /// 네모로 먼저 거른 답이 건널목의 점을 모두 훑은 답과 비트까지 같다.
    #[test]
    fn far_road_ends_are_passed_over_without_a_change() {
        let slow = |levels: &Levels, x: f64, z: f64| {
            let close = |n: &[f64; 2]| js::abs(n[0] - x) < 1. && js::abs(n[1] - z) < 1. && js::hypot(&[n[0] - x, n[1] - z]) < 1.;
            let before = |l: &&Level| !WEB_LOOK && APPROACH.iter().any(|(name, n)| *name == l.name && close(n));
            let off = |p: &&[f64; 4]| [p[0] - x, p[1] - z];
            let at = levels.0.iter().find(|l| l.nodes.iter().any(close)).map(|l| l.y);
            let beside = || nearest(levels.0.iter().find(before)?.bed.iter(), off).map(|(_, p)| p[2]);
            at.or_else(beside).or_else(|| nearest(levels.0.iter().flat_map(|l| &l.bed), off).filter(|(far, p)| *far < p[3]).map(|(_, p)| p[2]))
        };
        let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for line in ["K1", "Kc", "KcN"] {
            for dir in [1., -1.] {
                let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let all = levels(&c);
                let same = |x: f64, z: f64| {
                    let (new, old) = (level_node(&c, x, z), slow(&all, x, z));
                    assert_eq!(new.map(f64::to_bits), old.map(f64::to_bits), "{line} {dir} {x} {z}");
                    usize::from(new.is_some())
                };
                let mut found = 0;
                for l in &all.0 {
                    let [a, b, u, v] = l.around;
                    for x in js::through(a - 9., u + 9., 2.3) {
                        found += js::through(b - 9., v + 9., 2.3).map(|z| same(x, z)).sum::<usize>();
                    }
                    let points = l.nodes.iter().chain(APPROACH.iter().filter(|p| p.0 == l.name).map(|p| &p.1)).copied();
                    for [x, z] in points.chain(l.bed.iter().map(|p| [p[0], p[1]])) {
                        for r in [0., 0.999, 1., 1.001, 4.39, 4.41, 6., 7.] {
                            found += [[r, 0.], [-r, 0.], [0., r], [0., -r]].map(|[p, q]| same(x + p, z + q)).iter().sum::<usize>();
                        }
                    }
                }
                assert_eq!(found > 0, !all.0.is_empty(), "{line} {dir}");
                assert!(line == "K1" || found > 100, "{line} {dir} {found}");
                assert_eq!(same(0., 0.) + same(f64::NAN, 0.) + same(90000., 90000.), 0);
            }
        }
    }
    /// 전차선 기둥이 곧게 건너는 길에 서지 않고, 길 밖의 기둥은 제자리에 있다.
    #[test]
    fn no_mast_stands_in_the_road_at_baengma() {
        let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { db.route("Kc").stops.len() - 1 };
            let (plan, tracks) = departure(&db, "Kc", start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let d = levels(&c).0.iter().find(|l| l.nodes == LEVEL[0].1).unwrap().d;
            for t in js::upto(-20., 20., 0.5) {
                let mast = off_the_road(&c, d + t);
                if !WEB_LOOK {
                    assert!(js::abs(mast - d) >= KERB - 1e-6, "{dir} {t}");
                }
                assert!(js::abs(t) < KERB || mast == d + t, "{dir} {t}");
            }
        }
    }
    #[test]
    fn the_pavement_covers_the_bed_at_baengma() {
        let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for line in ["Kc", "KcS"] {
            for dir in [1., -1.] {
                let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let l = &levels(&c).0;
                let l = l.iter().find(|l| l.nodes == LEVEL[0].1).unwrap();
                let f = c.frame(l.d);
                let gap = gap_at(&c, l.d) * c.layout_sign(l.d);
                let across = |[x, z]: [f64; 2]| f.flat((z - f.z) * f.dx - (x - f.x) * f.dz);
                let mut sides = [f64::INFINITY, f64::NEG_INFINITY];
                for (_, n) in APPROACH.iter().filter(|(name, _)| *name == l.name) {
                    let y = level_node(&c, n[0], n[1]).unwrap();
                    assert!(js::abs(y - l.y) < 0.1, "{line} {dir} {y} {}", l.y);
                    sides = [js::min(sides[0], across(*n)), js::max(sides[1], across(*n))];
                }
                println!("{line} {dir:+}: 선로 0과 {gap:.2}, 평평한 길 {sides:.2?}");
                assert!(sides[0] < js::min(0., gap) - 2.9 && sides[1] > js::max(0., gap) + 2.9, "{line} {dir} {gap} {sides:?}");
            }
        }
    }

    /// 벽이 건널목 앞에서 끝나도 풍산과 백마 사이의 육교는 한 번만 서 있다.
    #[test]
    fn the_footbridge_before_baengma_stands_once() {
        let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for line in ["Kc", "KcS"] {
            for dir in [1., -1.] {
                let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let d = footbridge_at(&c).unwrap();
                let f = c.frame(d);
                let kit = Surfaces::open();
                let k = js::floor(d / 60.);
                let built = [k - 1., k, k + 1.].map(|k| track_section(&c, &kit, k * 60., (k + 1.) * 60.).model);
                let boxes = built.iter().flat_map(|m| &m.draws).filter(|d| d.material == Mat::CEMENT).flat_map(|d| &d.instances);
                // 다리판은 선로를 19 m 가로지르고 레일에서 7.57 m 위에 있다.
                let decks = boxes.map(|i| i.columns.map(|c| c.map(f64::from))).filter(|m| {
                    let [u, y, v] = [m[3][0] - f.x, m[3][1] - f.y, m[3][2] - f.z];
                    let long = m[..3].iter().any(|v| js::abs(js::hypot(&[v[0], v[1], v[2]]) - 19.) < 0.1);
                    long && js::abs(y - 7.57) < 0.3 && js::hypot(&[u, v]) < 6.
                });
                assert_eq!(decks.count(), 1, "{line} {dir}");
            }
        }
    }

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
