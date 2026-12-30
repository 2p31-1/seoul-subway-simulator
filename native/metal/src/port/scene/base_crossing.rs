//! 서빙고에서 미군기지로 가는 군용선이 서빙고로를 건너는 건널목.
//!
//! 위성 사진에서 선로는 두 차도를 비스듬히 건너고, 그 자리에서 중앙분리대와 북쪽 연석이 끊겨 있다. 레일은 포장에
//! 묻혀 거의 보이지 않는다. 차단기와 경보기, 선로 앞의 정지선은 사진에서 찾지 못해 두지 않는다. x 768과 791에
//! 보이는 흰 줄은 횡단보도의 것일 수 있다. 지도에는 이 둘레에 신호도 횡단보도도 없고, 가장 가까운 신호는 340 m
//! 동쪽의 서빙고역 교차로다. 그래서 두지 않는다.
use super::geometry::Batch;
use super::road_grade::RoadGrade;
use super::gyeongwon_road::SEOBINGGO_RAMP;
use super::road_network::{Cell, Road, RoadId};
use super::street_finish::ASPHALT;
use super::road_traffic::{LaneGate, Rule, TrafficLane};
use crate::geom::{BoxGeometry, Geometry, Matrix4, Quaternion, Vector3, v3};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::{Mat, WEB_LOOK};
use std::sync::{Arc, LazyLock};

/// 건널목 앞뒤 선로의 가운데. scripts/seoul/base_spur.py의 곡선 위에 있다.
const TRACK: [[f64; 2]; 24] = [
    [690.9, 5150.2],
    [699.5, 5147.4],
    [708.0, 5144.2],
    [716.3, 5140.7],
    [724.4, 5136.9],
    [732.4, 5132.7],
    [740.3, 5128.2],
    [747.9, 5123.4],
    [755.4, 5118.4],
    [762.7, 5113.1],
    [769.8, 5107.5],
    [776.7, 5101.8],
    [783.5, 5095.8],
    [790.1, 5089.6],
    [796.5, 5083.3],
    [802.7, 5076.8],
    [808.8, 5070.1],
    [814.7, 5063.3],
    [820.4, 5056.3],
    [826.0, 5049.2],
    [831.3, 5041.9],
    [836.5, 5034.6],
    [841.6, 5027.1],
    [846.5, 5019.5],
];
/// 남쪽 보도 앞에서 북쪽 보도 너머까지.
const PATH: &[[f64; 2]] = TRACK.split_at(3).1.split_at(16).0;
/// 노반이 평평한 구간의 두 끝(`TRACK`의 번호). 건너는 차도가 모두 이 높이에 맞는다.
const FLAT: [usize; 2] = [4, 19];
const CELL: Cell = (3, 20);
/// 차도 밖의 포장과 연석이 끊기는 반너비. 사진의 분리대는 길을 따라 약 14 m, 연석은 약 12 m 끊겨 있다.
const OPEN: f64 = 4.3;
/// 차선이 끊기는 반너비, 추정.
const BARE: f64 = 2.;
/// 레일 사이의 반.
pub(super) const RAIL: f64 = 0.751;
/// 차도 밖으로 보도의 바깥 끝까지.
const WALK: f64 = 2.66;
/// 건널목에서 끊긴 연석과 보도의 끝이 포장까지 내려가는 길이. 사진에서는 끝의 모양을 알 수 없어 추정이다.
pub const FALL: f64 = 1.;
static UNIT: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(BoxGeometry(&[]).bound()));

/// 이 둘레의 길인가.
pub fn near(x: f64, z: f64) -> bool {
    !WEB_LOOK && js::hypot(&[x - 783., z - 5095.]) < 90.
}
/// 선로와 같은 높이로 건너는 차도인가. 위성 사진에서 두 차도와 합쳐지는 램프 모두 평지다. 이 길은 측선 위로 들지 않는다.
pub fn at_grade(r: &Road) -> bool {
    !r.bridge && (r.width >= 14. || r.salt == SEOBINGGO_RAMP) && near((r.x + r.u) / 2., (r.z + r.v) / 2.)
}
/// 건널목의 노반. 비탈진 선로가 평평한 차도에 묻히거나 솟지 않게 건널목에서는 한 높이로 놓고, 그 앞뒤에서 본래의
/// 높이 `natural`로 돌아간다. 높이는 추정이다.
pub fn bed(x: f64, z: f64, natural: &dyn Fn(f64, f64) -> f64) -> f64 {
    if WEB_LOOK || js::hypot(&[x - 770., z - 5090.]) > 120. {
        return natural(x, z);
    }
    let (mut gone, mut at, mut marks) = (0., None, [0.; TRACK.len()]);
    for (i, w) in TRACK.windows(2).enumerate() {
        let ([a, b], [u, v]) = (w[0], w[1]);
        let (dx, dz) = (u - a, v - b);
        let long = js::hypot(&[dx, dz]);
        let t = (((x - a) * dx + (z - b) * dz) / (long * long)).clamp(0., 1.);
        if js::hypot(&[a + dx * t - x, b + dz * t - z]) < 0.4 {
            at = Some(gone + t * long);
        }
        gone += long;
        marks[i + 1] = gone;
    }
    let Some(s) = at else { return natural(x, z) };
    let [from, to] = FLAT;
    let flat = (natural(TRACK[from][0], TRACK[from][1]) + natural(TRACK[to][0], TRACK[to][1])) / 2.;
    let share = smoothstep(0., marks[from], s) * (1. - smoothstep(marks[to], gone, s));
    mix(natural(x, z), flat, share)
}
/// 이 자리에서 연석(`edge`)이나 차선을 끊는가.
pub fn over(x: f64, z: f64, edge: bool) -> bool {
    within(x, z, if edge { OPEN } else { BARE })
}
/// 선로의 가운데에서 `room` 안인가.
fn within(x: f64, z: f64, room: f64) -> bool {
    PATH.windows(2).any(|w| {
        let ([a, b], [u, v]) = (w[0], w[1]);
        let (dx, dz) = (u - a, v - b);
        let t = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
        js::hypot(&[a + dx * t - x, b + dz * t - z]) < room
    })
}
/// 차가 서지 않는 반너비. 레일에서 3 m에 궤간의 반을 더했다.
const HOLD: f64 = 3. + RAIL;
/// 차로의 한가운데에서 앞뒤로 이만큼까지 살펴본다. 비스듬한 선로가 토막의 끝에 걸릴 때 앞 토막에서 서게 한다.
const AHEAD: f64 = 20.;
/// 이 건널목의 이름. 차의 흐름은 비워 둘 교차로로 다룬다.
const NAME: u64 = u64::MAX - 319981385;
/// 차로에서 비워 둘 구간의 들어서는 끝과 나가는 끝. 앞이 막히면 차는 그 앞에서 기다린다. 정지선은 긋지 않는다.
pub fn keep_clear(lane: &TrafficLane) -> Option<LaneGate> {
    let foul = |t: f64| {
        [-0.95, 0., 0.95].iter().any(|side| {
            let q = lane.q + side;
            within(lane.x + lane.dx * t - lane.dz * q, lane.z + lane.dz * t + lane.dx * q, HOLD)
        })
    };
    let steps: Vec<f64> = js::through(-AHEAD, lane.length + AHEAD, 0.5).filter(|t| foul(*t)).collect();
    let (low, high) = (*steps.first()? - 0.5, *steps.last()? + 0.5);
    if high < 0. || low > lane.length {
        return None;
    }
    let (stop, clear) = if lane.sign > 0. { (low, high) } else { (high, low) };
    Some(LaneGate { stop, clear, rule: Rule::Major, axis: 0, junction: Some(NAME), site: None })
}
/// `from`에서 `to`까지 누인 상자의 자리. `size`는 너비와 두께이고 윗면이 두 점에 닿는다.
fn along(from: Vector3, to: Vector3, aside: f64, [wide, thick]: [f64; 2]) -> Matrix4 {
    let mut way = v3(to.x - from.x, to.y - from.y, to.z - from.z);
    let long = way.length();
    way.normalize();
    let flat = js::hypot(&[way.x, way.z]);
    let across = v3(way.z / flat, 0., -way.x / flat);
    let up = *v3(0., 0., 0.).cross_vectors(way, across);
    let turn = *Quaternion::default().set_from_rotation_matrix(*Matrix4::new().make_basis(across, up, way));
    let mut p = v3((from.x + to.x) / 2., (from.y + to.y) / 2., (from.z + to.z) / 2.);
    p.add_scaled_vector(across, aside).add_scaled_vector(up, -thick / 2.);
    *Matrix4::new().compose(p, turn, v3(wide, thick, long + 0.02))
}
/// 끊긴 연석이나 보도의 끝 `high`에서 포장의 `low`까지 내려가는 조각. 두 점은 윗면의 가운데다.
pub fn fall(high: Vector3, low: Vector3, size: [f64; 2]) -> Matrix4 {
    along(high, low, 0., size)
}
/// 포장에 묻힌 레일 안쪽의 플랜지 홈. 포장보다 어두운 띠로 보인다. 두 점은 도로면에 있다.
pub(super) fn flange(street: &Batch, ends: [Vector3; 2], aside: f64) {
    let [from, to] = ends.map(|p| v3(p.x, p.y + 0.008, p.z));
    street.add(&UNIT, Mat::RUBBER, &along(from, to, aside, [0.066, 0.02]), 0x2b2a28);
}
/// 포장 위로 드러나는 레일의 머리.
pub(super) fn railhead(street: &Batch, ends: [Vector3; 2], aside: f64) {
    let [from, to] = ends.map(|p| v3(p.x, p.y + 0.014, p.z));
    street.add(&UNIT, Mat::CHROME, &along(from, to, aside, [0.069, 0.02]), 0xb09a84);
}
/// 차도 사이의 포장과 레일. 도로를 모두 놓은 칸에 한 번 놓는다. 끊긴 보도의 자리는 seoul_roads.rs가 길을 따라 포장한다.
pub fn base_crossing(pavement: &Batch, street: &Batch, grade: &RoadGrade, cell: Cell) {
    if WEB_LOOK || cell != CELL {
        return;
    }
    let roads = &*grade.roads;
    let ids: Vec<RoadId> = [CELL, (CELL.0 - 1, CELL.1)]
        .into_iter()
        .flat_map(|cell| roads.corrected(cell))
        .filter(|id| {
            let r = &roads[*id];
            r.length() > 1. && at_grade(r)
        })
        .collect();
    let surface = |x: f64, z: f64| {
        let tops = ids.iter().filter_map(|id| {
            let r = &roads[*id];
            let (dx, dz) = ((r.u - r.x) / r.length(), (r.v - r.z) / r.length());
            let (t, q) = ((x - r.x) * dx + (z - r.z) * dz, (z - r.z) * dx - (x - r.x) * dz);
            let g = grade.profile(*id);
            ((0. ..=r.length()).contains(&t) && js::abs(q) <= r.width / 2.).then(|| mix(g.a, g.b, t / r.length()))
        });
        tops.reduce(js::max)
    };
    // 1.5 m쯤마다의 자리와 그 밑 차도의 높이.
    let mut line: Vec<([f64; 2], Option<f64>)> = vec![];
    for w in PATH.windows(2) {
        let steps = js::ceil(js::hypot(&[w[1][0] - w[0][0], w[1][1] - w[0][1]]) / 1.5);
        line.extend(js::range(0., steps).map(|i| [mix(w[0][0], w[1][0], i / steps), mix(w[0][1], w[1][1], i / steps)]).map(|p| (p, surface(p[0], p[1]))));
    }
    let end = PATH[PATH.len() - 1];
    line.push((end, surface(end[0], end[1])));
    // 차도 밖의 높이는 앞뒤의 차도를 곧게 잇는다.
    let known: Vec<(usize, f64)> = line.iter().enumerate().filter_map(|(i, p)| Some((i, p.1?))).collect();
    if known.is_empty() {
        return;
    }
    let level = |i: usize| {
        let before = known.iter().rev().find(|k| k.0 <= i);
        let after = known.iter().find(|k| k.0 >= i);
        match (before, after) {
            (Some(a), Some(b)) if a.0 != b.0 => mix(a.1, b.1, (i - a.0) as f64 / (b.0 - a.0) as f64),
            (Some(a), _) | (None, Some(a)) => a.1,
            (None, None) => 0.,
        }
    };
    // 차도에서 보도의 너비 안쪽에 있는가.
    let walked = |[x, z]: [f64; 2]| {
        ids.iter().any(|id| {
            let r = &roads[*id];
            let (dx, dz) = ((r.u - r.x) / r.length(), (r.v - r.z) / r.length());
            let (t, q) = ((x - r.x) * dx + (z - r.z) * dz, (z - r.z) * dx - (x - r.x) * dz);
            (0. ..=r.length()).contains(&t) && js::abs(q) <= r.width / 2. + WALK
        })
    };
    let point = |i: usize, up: f64| v3(line[i].0[0], level(i) + up, line[i].0[1]);
    for i in 0..line.len() - 1 {
        let inner = i >= known[0].0 && i < known[known.len() - 1].0;
        if inner && (line[i].1.is_none() || line[i + 1].1.is_none()) {
            pavement.add(&UNIT, ASPHALT, &along(point(i, 0.004), point(i + 1, 0.004), 0., [OPEN * 2., 0.9]), 0xd8d8d4);
        }
        // 맨 바깥 보도까지만 포장이 있다. 그 밖은 자갈 선로다.
        let paved = inner || [i, i + 1].iter().any(|n| walked(line[*n].0));
        for side in [-1., 1.] {
            let ends = [point(i, 0.), point(i + 1, 0.)];
            if paved {
                flange(street, ends, side * (RAIL - 0.068));
            }
            railhead(street, ends, side * RAIL);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 건널목의 선로와 배경 선로가 같은 자리에 있다.
    #[test]
    fn the_crossing_lies_on_the_spur() {
        let yards = crate::seoul::pack::yards();
        for [x, z] in TRACK {
            let away = yards.values().flatten().map(|&[a, b, u, v]| {
                let (dx, dz) = (u - a, v - b);
                let t = (((x - a) * dx + (z - b) * dz) / js::or(dx * dx + dz * dz, 1.)).clamp(0., 1.);
                js::hypot(&[a + dx * t - x, b + dz * t - z])
            });
            let away = away.fold(f64::INFINITY, js::min);
            assert!(away < 0.12, "{x} {z}: {away:.2} m");
        }
    }

    /// 옆 선로에서 떼어 놓는 표가 건널목 둘레의 차도를 옮기지 않는다. 선로를 바로잡기 전의 자리로 만든 줄이 남아
    /// 동쪽으로 가는 차도가 남쪽으로 8 m 꺾이고, 그 이음매에 세모난 구멍이 나 포장의 옆면이 들린 경계석처럼 보였다.
    #[test]
    fn the_roads_of_the_crossing_stay_where_the_map_has_them() {
        let table: Vec<[f64; 10]> = serde_json::from_str(include_str!("../data/yard-roads.json")).unwrap();
        let moved: Vec<_> = table.iter().filter(|r| near((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.)).collect();
        assert!(moved.is_empty(), "{moved:?}");
    }

    /// 내려가는 조각의 윗면이 두 점을 잇는다.
    #[test]
    fn a_kerb_comes_down_to_the_pavement() {
        let (high, low) = (v3(5., 2.2, -3.), v3(5.8, 2., -2.4));
        let m = fall(high, low, [0.2, 0.24]);
        for (z, p) in [(-0.5, high), (0.5, low)] {
            let top = *v3(0., 0.5, z).apply_matrix4(m);
            assert!(js::hypot(&[top.x - p.x, top.y - p.y, top.z - p.z]) < 0.02, "{top:?} {p:?}");
        }
    }
}
