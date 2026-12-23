//! 반대 방향의 선로를 기준 선형의 차선으로 만든다.
//!
//! 노선마다 하행 `Course` 하나를 기준으로 삼는다. 상행 열차는 자기 점열이 아니라
//! 기준 선형에서 `gap_at`만큼 떨어진 선로를 달리므로, 어느 쪽에서 보아도 두 선로,
//! 승강장, 터널 입구가 같은 자리에 있다. 지상과 지하에서 두 선로의 높이가 크게
//! 다른 곳(2단 승강장)만 상행의 높이를 따로 쓴다. docs/rail-map.md 참고.
use super::track_spacing::loop_station;
use crate::course::{Course, Track, TrackStop, elevation};
use crate::js;
use crate::lines::{Line, clamp, mix, smoothstep};
use crate::scene::way::gap_at;
use std::collections::HashMap;
use std::sync::Arc;

const STEP: f64 = 2.;
/// `Course`가 노선 밖으로 만드는 길이보다 조금 짧게 재고, 나머지는 곧게 잇는다.
const REACH: f64 = 490.;

/// 기준 선형 위의 한 차선.
pub struct Lane {
    /// 기준 선형.
    pub course: Arc<Course>,
    /// 차선을 달린 거리 순서로 `[달린 거리, 기준 거리, x, z, 높이]`.
    points: Vec<[f64; 5]>,
}
impl std::fmt::Debug for Lane {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Lane({} {})", self.course.line.code, self.points.len())
    }
}
impl PartialEq for Lane {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.course, &other.course) && self.points == other.points
    }
}
/// `list[i][key]`가 늘거나 줄기만 할 때, 값 `v`에서의 나머지 열. 양 끝 밖은 곧게 잇는다.
fn read(list: &[[f64; 5]], key: usize, v: f64) -> [f64; 5] {
    let up = list[1][key] > list[0][key];
    let i = list.partition_point(|p| if up { p[key] < v } else { p[key] > v }).clamp(1, list.len() - 1);
    let (a, b) = (list[i - 1], list[i]);
    let t = (v - a[key]) / (b[key] - a[key]);
    std::array::from_fn(|k| mix(a[k], b[k], t))
}
/// 응암순환처럼 한 선로를 한 방향으로만 쓰는 곳.
fn one_way(c: &Course, d: f64) -> bool {
    let s = c.before(d);
    c.line.code == "K6" && loop_station(&s.stop.code) && c.stations.get(s.index + 1).is_some_and(|n| loop_station(&n.stop.code))
}
impl Lane {
    /// 기준 선형의 반대 선로. `level`은 기준 거리에서 상행의 높이.
    fn opposite(course: Arc<Course>, level: impl Fn(f64) -> f64) -> Self {
        let c = &*course;
        let count = ((c.length + 2. * REACH) / STEP) as i64;
        let first = (REACH / STEP) as i64;
        let mut points: Vec<[f64; 5]> = vec![];
        for k in 0..=count {
            let d = c.length - (k - first) as f64 * STEP;
            let side = if one_way(c, d) { 0. } else { gap_at(c, d) * c.layout_sign(d) };
            let p = c.place(d, side, 0.);
            let own = level(d) - p.y;
            let y = p.y + own * smoothstep(0.3, 2.5, own.abs());
            let run = points.last().map_or(0., |q| q[0] + js::hypot(&[p.x - q[2], p.z - q[3]]));
            points.push([run, d, p.x, p.z, y]);
        }
        let start = points[first as usize][0];
        points.iter_mut().for_each(|p| p[0] -= start);
        Self { course, points }
    }
    /// 차선을 달린 거리에서의 기준 거리.
    pub fn reference(&self, d: f64) -> f64 {
        read(&self.points, 0, d)[1]
    }
    /// 기준 거리에서의 달린 거리.
    pub fn along(&self, d: f64) -> f64 {
        read(&self.points, 1, d)[0]
    }
    /// x, z와 레일 높이.
    pub fn at(&self, d: f64) -> [f64; 3] {
        let [.., x, z, y] = read(&self.points, 0, d);
        [x, z, y]
    }
}

fn reversed<T, U>(list: &[T], each: impl Fn(&T) -> U) -> Vec<U> {
    list.iter().rev().map(each).collect()
}
/// `pair[1]`을 `pair[0]`이 만드는 기준 선형의 차선으로 바꾼다. 역의 성격(승강장
/// 번호, 문이 열리는 쪽, 대피선)은 상행의 것을 두고, 자리와 높이는 기준을 따른다.
pub fn share_track(line: &Arc<Line>, pair: &mut [Track; 2]) {
    let [down, up] = &*pair;
    if down.stops.len() != up.stops.len() || down.stops.iter().zip(up.stops.iter().rev()).any(|(a, b)| a.i != b.i) {
        return;
    }
    let shared = Arc::new(down.clone());
    let tracks = HashMap::from([(line.code.clone(), [shared.clone(), shared])]);
    let course = Arc::new(Course::new(line, 1., &tracks));
    // 상행이 재던 거리. 역과 역 사이는 비례로 옮긴다.
    let old = |d: f64| {
        let i = down.stops.partition_point(|s| s.d < d).clamp(1, down.stops.len() - 1);
        let n = up.stops.len();
        let ([a, b], [u, v]) = ([down.stops[i - 1].d, down.stops[i].d], [up.stops[n - i].d, up.stops[n - 1 - i].d]);
        u + clamp((d - a) / (b - a), 0., 1.) * (v - u)
    };
    let lane = Lane::opposite(course, |d| elevation(&up.profile, old(d)));
    let to = |d: f64| lane.along(d);
    let span = |&[a, b]: &[f64; 2]| [to(b), to(a)];
    let point = |&[d, y]: &[f64; 2]| [to(d), y];
    let stops: Vec<TrackStop> = up
        .stops
        .iter()
        .zip(down.stops.iter().rev())
        .map(|(own, at)| TrackStop {
            d: if at.d == lane.course.length { 0. } else { to(at.d) },
            span: at.span,
            platform_length: at.platform_length,
            reach: at.reach,
            ground: at.ground,
            rail_z: at.rail_z,
            platform_depth: at.platform_depth,
            elevation_source: at.elevation_source.clone(),
            ..own.clone()
        })
        .collect();
    let length = stops.last().unwrap().d;
    let mut path = vec![];
    for d in js::through(0., (length / STEP).floor(), 1.).map(|i| i * STEP).filter(|d| length - d > 0.5).chain([length]) {
        let [x, z, _] = lane.at(d);
        path.push([x, z, d]);
    }
    let zones = down.zones.iter().enumerate().rev().map(|(i, z)| {
        let from = down.zones.get(i + 1).map_or(0., |next| to(next[0]));
        [from, z[1], z[2]]
    });
    let track = Track {
        path,
        stops,
        zones: zones.collect(),
        profile: reversed(&down.profile, |p| [to(p[0]), p[1], p[2]]),
        surface: reversed(&down.surface, |leg| reversed(leg, point)),
        water: down.water.as_ref().map(|w| reversed(w, span)),
        ground: down.ground.as_ref().map(|g| reversed(g, point)),
        field: reversed(&down.field, point),
        sections: down.sections.as_ref().map(|s| {
            reversed(s, |s| super::track_spacing::RunningSection { metres: s.metres, single: s.single.as_ref().map(span) })
        }),
        change_at: down.change_at.map(to),
        han: down.han.as_ref().map(|h| crate::course::HanCrossing {
            north: to(h.north),
            south: to(h.south),
            yongsan: to(h.yongsan),
            noryangjin: to(h.noryangjin),
            road: h.road.clone(),
        }),
        rails: down.rails.as_ref().map(|r| super::rail_map::Rails { from: to(r.to), to: to(r.from), level: reversed(&r.level, point) }),
        ..up.clone()
    };
    pair[1] = Track { lane: Some(Arc::new(lane)), ..track };
}
