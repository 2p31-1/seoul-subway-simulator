//! 장내와 출발신호기를 역 앞뒤의 분기기에 맞춰 세우는 자리. docs/driving-signals.md
//!
//! 철도건설공사 시방서(신호편): 장내신호기는 처음 만나는 대향 분기기의 첨단에서
//! 100 m 이상, 배향이면 접촉한계에서 60 m 이상 바깥에 세운다.
use super::points::blades;
use super::lane_station::drawn_reach;
use super::turnout::{Road, Turnout, crossing_turnouts, turnouts};
use crate::course::{Course, Platform};
use crate::js;
use crate::scene::way::gap_at;
use crate::seoul::map::l1::held_ends;
use crate::seoul::trunk::{beside_view, trunk_roads};

const FACING: f64 = 100.;
const TRAILING: f64 = 60.;
/// 두 선로가 이만큼 벌어져야 열차가 나란히 설 수 있다. 시방서에 수치가 없어 구내의 값을 쓴다. 추정.
const FOUL: f64 = 3.55;
/// 승강장에서 이보다 먼 분기기는 그 역의 것이 아니다.
const FAR: f64 = 700.;
/// 굴 어귀에서 떼어 두는 거리와, 굴을 피하려고 분기기에 더 다가설 수 있는 거리. 추정.
const MOUTH: f64 = 15.;
const NEARER: f64 = 60.;

/// 그린 승강장의 끝. 긴 열차가 서는 노선과 함께 쓰는 승강장은 이 노선의 열차보다 길다.
fn edge(c: &Course, st: &Platform, side: f64) -> f64 {
    st.d + side * drawn_reach(c, st, side)
}

struct Points {
    /// 열차가 가는 쪽으로 갈라진다.
    facing: bool,
    toe: f64,
    /// 두 선로가 `FOUL`만큼 벌어지는 곳.
    foul: f64,
}
impl Points {
    fn new(c: &Course, t: &Turnout, dir: f64) -> Option<Self> {
        let way = js::sign(t.end - t.start);
        let apart = |d: f64| t.branch.at(c, d) - t.main.at(c, d);
        if apart(t.end) == 0. {
            return None;
        }
        let toe = blades(c, t).map_or(t.start, |b| b[0].tip);
        let foul = js::through(0., 400., 2.).map(|u| t.start + way * u).find(|d| apart(*d).abs() >= FOUL).unwrap_or(t.end);
        Some(Self { facing: way == dir, toe, foul })
    }
    /// 이 분기기를 지키는 신호기는 이보다 앞에 선다.
    fn before(&self, dir: f64) -> f64 {
        if self.facing { self.toe - dir * FACING } else { self.foul - dir * TRAILING }
    }
}
/// 급행을 먼저 보내는 완행만 드는 바깥 대피선(오산, 평택, 성환, 병점)의 분기기. 줄기는 그 선로를 지도의 측선으로 그려
/// `turnouts`에 없다. 줄기의 다른 선로를 달리는 구간에서는 본선이 제 선로가 아니므로 줄기의 셈에만 넣는다.
fn held_points(c: &Course, st: &Platform, side: f64, dir: f64, reverse: bool) -> Option<Points> {
    if beside_view(c, st.d).is_some() {
        return None;
    }
    let [toe, foul] = held_ends(c, st, side, reverse, FOUL)?;
    Some(Points { facing: side != dir, toe, foul })
}
/// 역의 한쪽에서 한 방향의 열차가 지나는 분기기들. `loops`이면 바깥 대피선의 것도 센다.
fn beside(c: &Course, st: &Platform, side: f64, dir: f64, reverse: bool, loops: bool) -> Vec<Points> {
    let road = if reverse { Road::Gap } else { Road::Own };
    let edge = edge(c, st, side);
    let near = |t: &Turnout, far: f64| {
        let out = (t.start - edge) * side;
        out > 0. && out < far && c.nearest(t.start).index == st.index && (t.main == road || t.branch == road)
    };
    let own = turnouts(c).iter().filter(|t| near(t, FAR));
    // 두정과 천안의 건넘선도 그 역의 구내다. 두정의 것은 승강장에서 700 m쯤까지 있다.
    let drawn = own.chain(crossing_turnouts(c).iter().filter(|t| near(t, f64::INFINITY))).filter_map(|t| Points::new(c, t, dir));
    drawn.chain(loops.then(|| held_points(c, st, side, dir, reverse)).flatten()).collect()
}
/// 이 자리의 선로를 놓는 노선과 거기서의 거리, 그 노선이 반대로 달리면 -1.
fn layer(c: &Course, d: f64) -> (&Course, f64, f64) {
    if let Some(lane) = &c.track.lane {
        let (line, at, way) = layer(&lane.course, lane.reference(d));
        return (line, at, -way);
    }
    match beside_view(c, d) {
        // 줄기의 옆 선로를 달리는 열차의 분기기는 줄기의 것이 아니다.
        Some((trunk, at, 0.)) => layer(trunk, at),
        _ => (c, d, 1.),
    }
}
/// 역 `stop`에서는 줄기를 따르는 열차가 `d`에서는 줄기를 떠나 다른 데로 가는가(병점의 서동탄행). 한 역에서만 선로를 옮기는
/// 열차는 그 구간의 밖에서도 줄기의 본선을 달리므로 아니다.
fn leaves(c: &Course, stop: f64, d: f64) -> bool {
    if let Some(lane) = &c.track.lane {
        return leaves(&lane.course, lane.reference(stop), lane.reference(d));
    }
    let one_stop = c.track.trunks.iter().any(|on| on.one_stop() && stop >= on.start() && stop <= on.end());
    !one_stop && beside_view(c, stop).is_some() && beside_view(c, d).is_none()
}
/// 굴 안이나 어귀에는 되도록 세우지 않는다. 분기기에서 너무 가까워지지 않으면 역 쪽의 어귀를
/// 나온 자리로 옮긴다. 그런 자리가 없으면 그대로 둔다.
fn outside(c: &Course, d: f64, now: f64, dir: f64) -> f64 {
    let dark = |d: f64| [-MOUTH, 0., MOUTH].iter().any(|u| c.tunnel(d + u));
    if !dark(d) || dark(now) {
        return d;
    }
    js::through(0., NEARER, 2.).map(|u| d + dir * u).find(|x| !dark(*x) && (now - x) * dir > 0.).unwrap_or(d)
}
/// 역에서만 줄기의 옆 선로로 갈라져 서는 열차(한대앞과 오이도의 수인분당선, 오산에서 비키는 완행)가 만나는 장내신호기.
/// 분기기 앞에서는 줄기의 열차와 한 선로를 달리므로 줄기의 신호기를 함께 쓴다. 하행만 비켜 선 열차에서 본 맞은편 본선의
/// 신호기도 같다. 그 자리에서 아직 본선이 아니면 없다.
fn before_the_points(c: &Course, s: &Platform, t: &Platform, reverse: bool, now: f64) -> Option<f64> {
    if !c.line.shared || c.track.lane.is_some() {
        return None;
    }
    let dir = if reverse { -1. } else { 1. };
    let on_main = |d: f64| {
        let (trunk, at, roads) = trunk_roads(c, d)?;
        let main = if reverse { gap_at(trunk, at) } else { 0. };
        Some((trunk, at, js::abs(roads[usize::from(reverse)] - main) < 0.05))
    };
    let (trunk, at, _) = on_main(t.d)?;
    let there = trunk.nearest(at);
    let before = there.index.checked_add_signed(-dir as isize).and_then(|i| trunk.stations.get(i))?;
    let shift = at - t.d;
    if js::abs(there.d - at) >= 5. || js::abs(before.d - s.d - shift) >= 5. {
        return None;
    }
    let place = home(trunk, before, there, reverse, now + shift) - shift;
    let shared = match on_main(place) {
        Some((line, _, main)) => main && std::ptr::eq(&**line, &**trunk),
        None => !leaves(c, t.d, place),
    };
    shared.then_some(place)
}
/// `s`에서 `t`로 가는 열차가 만나는 장내신호기. `now`는 분기기를 보지 않은 자리다.
///
/// 한 선로를 쓰는 노선들이 같은 자리를 얻도록 선로를 놓는 노선에서 셈한다.
pub fn home(c: &Course, s: &Platform, t: &Platform, reverse: bool, now: f64) -> f64 {
    home_past(c, s, t, reverse, now, true)
}
/// `loops`가 아니면 바깥 대피선을 세지 않는다. 그 분기기에 닿기 전에 줄기를 떠나는 열차의 것이다.
fn home_past(c: &Course, s: &Platform, t: &Platform, reverse: bool, now: f64, loops: bool) -> f64 {
    let dir = if reverse { -1. } else { 1. };
    let (line, at, way) = layer(c, t.d);
    if c.line.shared && !std::ptr::eq(line, c) {
        let there = line.nearest(at);
        let before = there.index.checked_add_signed(-(dir * way) as isize).and_then(|i| line.stations.get(i));
        let same = std::ptr::eq(layer(c, now).0, line) && (there.d - at).abs() < 5.;
        if let Some(before) = before.filter(|_| same) {
            let place = |loops: bool| t.d + (home_past(line, before, there, reverse != (way < 0.), at + (now - t.d) * way, loops) - at) * way;
            let shared = place(loops);
            return if loops && leaves(c, t.d, shared) { place(false) } else { shared };
        }
    }
    if let Some(place) = before_the_points(c, s, t, reverse, now) {
        return place;
    }
    let first = |a: f64, b: f64| if (a - b) * dir < 0. { a } else { b };
    let place = beside(c, t, -dir, dir, reverse, loops).iter().map(|p| p.before(dir)).fold(now, first);
    let place = outside(c, place, now, dir);
    // 여기에 멈춘 열차의 꼬리가 앞 역의 승강장과 분기기를 벗어나야 한다.
    let ends = beside(c, s, dir, dir, reverse, loops);
    let clear = ends.iter().map(|p| if p.facing { p.toe } else { p.foul }).fold(edge(c, s, dir), |a, b| if (a - b) * dir > 0. { a } else { b });
    if (place - clear) * dir >= 2. * c.half_train + 8. { place } else { now }
}
/// `s`의 출발신호기. 합류하는 선로의 열차에 닿기 전에 선다.
pub fn starting(c: &Course, s: &Platform, reverse: bool, now: f64) -> f64 {
    let dir = if reverse { -1. } else { 1. };
    let place = beside(c, s, dir, dir, reverse, true).iter().map(|p| if p.facing { p.toe } else { p.foul }).fold(now, |a, b| if (a - b) * dir < 0. { a } else { b });
    // 승강장 안으로는 들이지 않는다.
    if (place - edge(c, s, dir)) * dir > 5. { place } else { now }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::wayside_plan::{SignalRole, WaysidePlan, WaysideSite};
    use crate::seoul::network::Database;

    /// 두정과 천안의 장내신호기는 완행의 두 선로에 붙는 건넘선보다 바깥에 선다. 신호기가 전철주를 피해 옮겨 서는 4.2 m는 뺀다.
    #[test]
    fn the_crossovers_of_line_one_lie_inside_the_home_signals() {
        const MAST: f64 = 4.2;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [map, _] = db.trunk("K1S");
        let plan = WaysidePlan::of(&map);
        let (mut bad, mut seen) = (vec![], 0);
        for st in map.stations.iter().filter(|s| matches!(&*s.stop.code, "P168" | "P169")) {
            for (reverse, dir) in [(false, 1.), (true, -1.)] {
                let homes = plan.sites.iter().filter_map(|s| match s {
                    WaysideSite::Signal(h) if h.role == SignalRole::Home && h.station == st.index && h.reverse == reverse => Some(h.d),
                    _ => None,
                });
                let homes: Vec<f64> = homes.collect();
                println!("{} {dir:+}: 장내 {:+.1?}", st.stop.name, homes.iter().map(|d| d - st.d).collect::<Vec<_>>());
                assert_eq!(homes.len(), 1, "{}", st.stop.name);
                let road = if reverse { Road::Gap } else { Road::Own };
                let inward = |t: &&Turnout| (t.start - st.d) * dir < 0. && map.nearest(t.start).index == st.index && (t.main == road || t.branch == road);
                for p in crossing_turnouts(&map).iter().filter(inward).filter_map(|t| Points::new(&map, t, dir)) {
                    seen += 1;
                    let past = (homes[0] - p.before(dir)) * dir;
                    if past > MAST {
                        bad.push(format!("{} {dir:+} {:+.1} m의 분기기: {past:.1} m 안쪽", st.stop.name, p.toe - st.d));
                    }
                }
            }
        }
        assert!(seen > 1 && bad.is_empty(), "{seen} {bad:#?}");
    }
    /// 그 방향의 장내신호기와 출발신호기.
    fn heads(c: &Course, station: usize, reverse: bool, role: SignalRole) -> Vec<f64> {
        let own = |s: &WaysideSite| match s {
            WaysideSite::Signal(h) if h.role == role && h.station == station && h.reverse == reverse => Some(h.d),
            _ => None,
        };
        WaysidePlan::of(c).sites.iter().filter_map(own).collect()
    }
    /// 급행을 먼저 보내는 완행이 드는 바깥 대피선에서, 장내신호기는 들어가는 첨단의 100 m 바깥에, 출발신호기는 합류하는
    /// 접촉한계의 안쪽에 선다. 신호기가 전철주를 피해 옮겨 서는 4.2 m는 뺀다.
    #[test]
    fn the_refuges_of_line_one_lie_inside_the_home_signals() {
        const MAST: f64 = 4.2;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [map, _] = db.trunk("K1S");
        let (mut bad, mut seen) = (vec![], 0);
        for st in &map.stations {
            for (reverse, dir) in [(false, 1.), (true, -1.)] {
                let Some(enter) = held_points(&map, st, -dir, dir, reverse) else { continue };
                let leave = held_points(&map, st, dir, dir, reverse).unwrap();
                seen += 1;
                let [home, start] = [SignalRole::Home, SignalRole::Departure].map(|role| heads(&map, st.index, reverse, role));
                println!("{} {dir:+}: 장내 {:+.1?}, 출발 {:+.1?}", st.stop.name, home.iter().map(|d| d - st.d).collect::<Vec<_>>(), start.iter().map(|d| d - st.d).collect::<Vec<_>>());
                assert_eq!((home.len(), start.len()), (1, 1), "{} {dir:+}", st.stop.name);
                assert!(enter.facing && !leave.facing, "{} {dir:+}", st.stop.name);
                let past = (home[0] - enter.before(dir)) * dir;
                if past > MAST {
                    bad.push(format!("{} {dir:+} {:+.1} m의 첨단: 장내가 {past:.1} m 안쪽", st.stop.name, enter.toe - st.d));
                }
                if (start[0] - leave.foul) * dir > 0. {
                    bad.push(format!("{} {dir:+}: 출발이 합류의 바깥", st.stop.name));
                }
            }
        }
        // 병점과 성환의 상행, 오산과 평택의 두 방향.
        assert!(seen == 6 && bad.is_empty(), "{seen} {bad:#?}");
    }
    /// 그 역들과 수원에서 줄기의 열차, 비켜 선 완행, 급행이 보는 장내신호기는 두 방향 모두 한자리이다.
    #[test]
    fn every_train_of_line_one_meets_the_same_home_signals_at_the_refuges() {
        use crate::seoul::map::l1::held_stances;
        use crate::seoul::network::make_departure;
        use crate::seoul::service::{Booking, read_runs, runs_file};
        use std::collections::HashSet;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [map, back] = db.trunk("K1S");
        let names: Vec<String> = db.route("K1S").stops.iter().map(|s| s.name.clone()).collect();
        let stops: Vec<&str> = names.iter().map(String::as_str).collect();
        // 하행 쪽의 것인가와 땅 위의 자리.
        let places = |c: &Course, code: &str| -> Vec<(bool, [f64; 2])> {
            let Some(st) = c.stations.iter().find(|s| s.stop.code == code) else { return vec![] };
            let at = |reverse: bool| {
                let road = move |d: f64| if reverse { gap_at(c, d) } else { 0. };
                heads(c, st.index, reverse, SignalRole::Home).into_iter().map(move |d| {
                    let p = c.place(d, road(d) * c.layout_sign(d), 0.);
                    ((c.dir > 0.) != reverse, [p.x, p.z])
                })
            };
            at(false).chain(at(true)).collect()
        };
        let mut trains = vec![("줄기의 상행".to_string(), back.clone())];
        let mut kinds: HashSet<String> = HashSet::new();
        for day in [0., 1.] {
            let runs = read_runs(&crate::seoul::city::read(&format!("data/{}", runs_file("K1S", day))).unwrap(), "K1S").unwrap();
            for run in runs.iter().filter(|r| r.key == "K1S") {
                let mut what: Vec<String> = held_stances("K1S", &stops, run).iter().map(|s| format!("{} 대피 {}", s.name, run.dir)).collect();
                if run.type_ == "급행" {
                    what.push(format!("급행 {}", run.dir));
                }
                what.retain(|w| kinds.insert(w.clone()));
                if what.is_empty() {
                    continue;
                }
                let booking = Booking { run: run.clone(), day, at: 0, runs: runs.clone() };
                let (plan, tracks) = make_departure(&db, "K1S", run.calls[0].station as usize, run.dir, Some(&booking), None, true);
                trains.push((format!("{what:?} {}", run.number), std::sync::Arc::new(Course::new(&plan.line, run.dir, &tracks))));
            }
        }
        println!("{kinds:?}");
        let (mut bad, mut seen) = (vec![], 0);
        for code in ["P155", "P157", "P160", "P165", "P166"] {
            let known = places(&map, code);
            assert_eq!(known.len(), 2, "{code}");
            for (what, c) in &trains {
                for (down, p) in places(c, code) {
                    let q = known.iter().find(|(way, _)| *way == down).unwrap().1;
                    seen += 1;
                    let off = js::hypot(&[p[0] - q[0], p[1] - q[1]]);
                    if off > 0.5 {
                        bad.push(format!("{code} {} {what}: {off:.1} m", if down { "하행" } else { "상행" }));
                    }
                }
            }
        }
        assert!(kinds.len() > 6 && seen > 60 && bad.is_empty(), "{seen} {bad:#?}");
    }
}
