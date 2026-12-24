//! 응암순환. 6호선 열차는 응암에서 고리를 한 방향으로 돌아 응암의 건너편 승강장으로
//! 들어온다. 고리에서는 어느 열차나 같은 쪽으로 달리므로, 신내에서 오는 열차도 신내행의
//! 기준 선형을 앞으로 따라간다. docs/rail-map.md의 "응암순환" 참고.
use super::network::{Database, Legs, XY};
use super::track_spacing::RunningSection;
use super::trunk::On;
use crate::course::{Course, Track, TrackStop};
use crate::js;
use std::collections::HashMap;
use std::f64::consts::FRAC_PI_2;
use std::sync::Arc;

/// 고리에서 나와 신내로 가는 선로와, 고리로 들어가는 선로에서 승강장의 가운데.
/// 자료의 정차점은 서로 42 m 어긋나 있다. 두 선로에 수직인 한 줄 위로 옮겼다.
const LEAVING: XY = [-5523., -3619.];
const ENTERING: XY = [-5512.64, -3616.6];
/// 고리의 구간 수. 응암에서 응암까지.
const LOOP: usize = 6;

/// 고리로 들어가는 선로에서 새로 그린 점들로 바꾸는 자료의 점 수.
const ENTRY_CUT: usize = 7;

/// 승강장 가운데에서 나란히 뻗는 거리.
const STRAIGHT: f64 = 88.;
/// 고리로 들어가는 선로의 첫머리. 자료는 승강장 가운데부터 휘지만 사진(28475)의 승강장은
/// 양쪽이 곧고 나란하다. 승강장 끝까지 나오는 선로와 나란히 뻗은 뒤 휘어 `to`로 간다.
/// 반지름은 자료의 곡선(약 140 m)에 가깝게 잡은 추정이다.
fn entry(to: XY) -> Vec<XY> {
    const RADIUS: f64 = 120.;
    // 나오는 선로가 승강장에 들어오는 방향의 반대. 승강장의 축이다.
    let axis = js::atan2(-3856.8 - LEAVING[1], -5467.5 - LEAVING[0]);
    let at = |[x, z]: XY, angle: f64, far: f64| [x + js::cos(angle) * far, z + js::sin(angle) * far];
    let bend = at(ENTERING, axis, STRAIGHT);
    let centre = at(bend, axis + FRAC_PI_2, RADIUS);
    let (dx, dz) = (to[0] - centre[0], to[1] - centre[1]);
    let last = js::atan2(dz, dx) - js::acos(RADIUS / js::hypot(&[dx, dz]));
    let first = axis - FRAC_PI_2;
    let arc = (1..=6).map(|i| at(centre, first + (last - first) * i as f64 / 6., RADIUS));
    [ENTERING, at(ENTERING, axis, STRAIGHT / 2.), bend].into_iter().chain(arc).collect()
}
/// 두 정차점을 승강장 가운데로 옮긴 하행과 상행의 점열.
pub fn centred(forward: &Legs, back: &Legs) -> (Legs, Legs) {
    let (mut forward, mut back) = (forward.clone(), back.clone());
    *forward[LOOP - 1].last_mut().expect("no leg") = LEAVING;
    forward[LOOP].insert(0, LEAVING);
    let head = entry(forward[0][ENTRY_CUT]);
    forward[0].splice(..ENTRY_CUT, head);
    *back.last_mut().and_then(|leg| leg.last_mut()).expect("no leg") = ENTERING;
    (forward, back)
}
fn moved(list: &[[f64; 2]], by: f64) -> Vec<[f64; 2]> {
    list.iter().map(|[d, y]| [d + by, *y]).collect()
}
/// 응암을 떠나 고리를 도는 열차의 선로. 승강장 끝까지는 신내에서 오는 열차가 달리는
/// 차선을 따라, 두 번 서는 응암이 한 역이 되게 한다.
pub fn entered(db: &Arc<Database>) -> Track {
    let [down, up] = db.trunk("K6");
    let there = &up.stations[up.stations.len() - 1 - LOOP];
    let mut track = (*down.track).clone();
    track.trunks = vec![On::whole(up.clone(), f64::NEG_INFINITY, STRAIGHT, there.d)];
    track.stops[0].edge = Some(there.edge);
    // 승강장이 끝난 뒤부터 한 선로다.
    for [from, _] in track.sections.iter_mut().flatten().filter_map(|s| s.single.as_mut()) {
        *from = from.max(STRAIGHT);
    }
    track
}
/// 신내에서 와서 고리를 도는 열차의 선로. 응암까지는 신내행 선형의 차선을, 고리에서는
/// 그 선형을 달린다. `own`은 이 열차의 역과 승강장이다.
pub fn returning(db: &Arc<Database>, own: &Track) -> Track {
    let [down, up] = db.trunk("K6");
    // 두 자료의 경계. 상행의 순서로 고리에 들어가기 앞의 응암이다.
    let n = up.stations.len() - 1 - LOOP;
    let (at, end) = (up.stations[n].d, down.stations[LOOP].d);
    let (first, second) = (&up.track, &down.track);
    let before = |d: f64| d <= at + 1e-6;
    let inside = |d: f64| d > 1e-6 && d <= end + 1e-6;
    let stop = |(i, own): (usize, &TrackStop)| {
        let (there, by) = if i <= n { (&up.stations[i], 0.) } else { (&down.stations[i - n], at) };
        let t = &there.track;
        TrackStop {
            d: there.d + by,
            span: t.span,
            platform_length: t.platform_length,
            reach: t.reach,
            edge: Some(there.edge),
            ground: t.ground,
            rail_z: t.rail_z,
            platform_depth: t.platform_depth,
            elevation_source: t.elevation_source.clone(),
            // 새절의 셋째 선로는 하행 자료에만 있어, 합친 선형에서 옮겨 적은 것을 쓴다.
            siding: t.siding.clone(),
            isle: t.isle,
            ..own.clone()
        }
    };
    let join = |list: fn(&Track) -> Vec<[f64; 3]>| -> Vec<[f64; 3]> {
        let shifted = list(second).into_iter().filter(|p| inside(p[0])).map(|p| [p[0] + at, p[1], p[2]]);
        list(first).into_iter().filter(|p| before(p[0])).chain(shifted).collect()
    };
    let tail = second.path.iter().filter(|p| inside(p[2])).map(|p| [p[0], p[1], p[2] + at]);
    // 땅속에서 이으므로 같은 구간을 두 번 적지 않는다.
    let last = first.zones.iter().filter(|z| z[0] < at).last().map(|z| z[1]);
    let zones = second.zones.iter().filter(|z| z[0] < end).map(|z| [z[0] + at, z[1], z[2]]);
    let zones = zones.enumerate().filter(|(i, z)| *i > 0 || Some(z[1]) != last).map(|(_, z)| z);
    let section = |s: &RunningSection| RunningSection { metres: s.metres, single: s.single.map(|[a, z]| [a + at, z + at]) };
    let sections = first.sections.as_ref().zip(second.sections.as_ref());
    let land = first.ground.as_ref().zip(second.ground.as_ref());
    let ground = land.map(|(a, b)| {
        let a = a.iter().filter(|p| before(p[0])).copied();
        a.chain(b.iter().filter(|p| inside(p[0])).map(|[d, y]| [d + at, *y])).collect()
    });
    let entered = Arc::new(entered(db));
    let tracks = HashMap::from([(down.line.code.clone(), [entered.clone(), entered])]);
    let circle = Arc::new(Course::new(&down.line, 1., &tracks));
    let water = |t: &Track, by: f64, from: f64, to: f64| -> Vec<[f64; 2]> {
        t.water.iter().flatten().filter(|w| w[0] >= from && w[1] <= to).map(|[a, z]| [a + by, z + by]).collect()
    };
    Track {
        path: first.path.iter().filter(|p| before(p[2])).copied().chain(tail).collect(),
        stops: own.stops.iter().enumerate().map(stop).collect(),
        zones: first.zones.iter().filter(|z| z[0] < at).copied().chain(zones).collect(),
        profile: join(|t| t.profile.clone()),
        surface: first.surface.iter().take(n).cloned().chain(second.surface.iter().take(LOOP).map(|leg| moved(leg, at))).collect(),
        ground,
        water: Some([water(first, 0., f64::NEG_INFINITY, at), water(second, at, 0., end)].concat()),
        sections: sections.map(|(a, b)| a.iter().take(n).cloned().chain(b.iter().take(LOOP).map(section)).collect()),
        // 응암에 처음 설 때는 앞의 것을 따른다.
        trunks: vec![On::whole(up.clone(), f64::NEG_INFINITY, at + STRAIGHT, 0.), On::whole(circle, at + STRAIGHT, f64::INFINITY, -at)],
        ..own.clone()
    }
}
/// 신내에서 오는 열차가 응암까지 달리는 차선의 `Course`. 거리와 역의 차례가 `c`와 같다.
pub fn approach(c: &Course, d: f64) -> Option<&Arc<Course>> {
    let on = c.track.trunks.first().filter(|_| c.line.code == "K6" && c.dir < 0.)?;
    (d <= on.end() + 1e-6).then_some(&on.course)
}
