//! 장내와 출발신호기를 역 앞뒤의 분기기에 맞춰 세우는 자리. docs/driving-signals.md
//!
//! 철도건설공사 시방서(신호편): 장내신호기는 처음 만나는 대향 분기기의 첨단에서
//! 100 m 이상, 배향이면 접촉한계에서 60 m 이상 바깥에 세운다.
use super::geumjeong_links;
use super::guro_yard::guro_entry;
use super::gyeongin_station::get_gaebong;
use super::oryu_yard::oryu_entry;
use super::points::blades;
use super::lane_station::drawn_reach;
use super::turnout::{Road, Turnout, crossing_turnouts, turnouts};
use super::yard_joins::on_course;
use crate::course::{Course, Platform};
use crate::js;
use crate::scene::way::gap_at;
use crate::seoul::map::l1::{entry_toe, held_ends};
use crate::seoul::seongsu::east_entry;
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
/// 성수지선의 하행이 용답과 신답 앞에서 처음 만나는 분기기. 지도의 첨단과, 등진 것이면 거기서 접촉한계까지의 거리다. 용답의 것은
/// 상행에서 건너오는 건넘선이고 그 안쪽에 군자기지로 가는 선로 셋이, 신답의 것은 기지에서 나오는 선로와 건넘선이 붙는다.
const BRANCH: [(&str, [f64; 2], Option<f64>); 2] = [("211-1", [6652.9, 1210.7], Some(35.)), ("211-2", [6186.7, -264.1], None)];
fn branch_points(c: &Course, st: &Platform, dir: f64) -> Option<Points> {
    let (_, [x, z], back) = *BRANCH.iter().find(|(code, ..)| *code == st.stop.code)?;
    let [toe, _] = on_course(c, x, z)?;
    Some(Points { facing: back.is_none(), toe, foul: toe - dir * back.unwrap_or(0.) })
}
/// 역에 드는 열차가 처음 만나는, 구내가 따로 놓아 `turnouts`에 없는 분기기. 나란한 선로들의 장내신호기는 한자리에 서도록
/// 가장 먼저 만나는 것으로 센다.
fn yard_points(c: &Course, st: &Platform, dir: f64, reverse: bool) -> Option<Points> {
    let up = reverse == (c.dir > 0.);
    let facing = |toe: f64| Points { facing: true, toe, foul: toe };
    match (&*st.stop.code, up) {
        ("141", false) => guro_entry(c).map(facing),
        // 개봉과 오류동 사이에서 급행의 선로가 완행의 선로로 건너는 자리.
        ("144", false) => get_gaebong(c).map(|g| facing(g.start)),
        ("144", true) if c.line.code == "K1" && beside_view(c, st.d).is_none() => oryu_entry(c).map(facing),
        ("211", true) => east_entry(c).map(|run| facing(st.d - dir * run)),
        ("211-1" | "211-2", false) if c.line.code == "K2S" => branch_points(c, st, dir),
        _ => match geumjeong_links::entry(c, st, dir, up, FOUL) {
            Some(p) => Some(Points { facing: p.facing, toe: p.toe, foul: p.foul }),
            None => entry_toe(c, st, up).map(|run| facing(st.d - dir * run)),
        },
    }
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
    // 두정과 천안의 건넘선도 그 역의 구내다. 두정의 것은 승강장에서 700 m쯤까지 있다. 병점 상행의 장내신호기는 남쪽 건넘선의
    // 바깥으로 나가는데, 그 자리는 분기기에서 정한 추정이다. 서동탄 상행은 그 건넘선을 지나지 않지만 같은 거리에 세운다. 제가
    // 대피선에 합치는 자리(+231 m)의 접촉한계에서 60 m를 떼어도 그 안쪽이다.
    let drawn = own.chain(crossing_turnouts(c).iter().filter(|t| near(t, f64::INFINITY))).filter_map(|t| Points::new(c, t, dir));
    let yard = (side != dir).then(|| yard_points(c, st, dir, reverse)).flatten();
    drawn.chain(loops.then(|| held_points(c, st, side, dir, reverse)).flatten()).chain(yard).collect()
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
    // 줄기에 닿기 전의 자리는 위에서 셈하지 못한다. 상행이 제 분기기로 따로 셈하면, 두 선로가 겹친 단선에서
    // 분기기가 어느 선로의 것인지 방향마다 달리 읽혀 상봉 앞 망우선의 장내신호기가 25 m쯤 갈린다. 기준 선형에서 셈한다.
    if let Some(lane) = c.track.lane.as_ref().filter(|_| c.line.shared) {
        let (map, at) = (&*lane.course, lane.reference(t.d));
        let there = map.nearest(at);
        let before = there.index.checked_add_signed(dir as isize).and_then(|i| map.stations.get(i));
        if let Some(before) = before.filter(|_| (there.d - at).abs() < 5.) {
            return t.d - (home_past(map, before, there, !reverse, at - (now - t.d), loops) - at);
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
        for st in map.stations.iter().filter(|s| matches!(&*s.stop.code, "P157" | "P168" | "P169")) {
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
    /// 병점 상행의 장내신호기는 신창에서 오는 열차와 서동탄에서 오는 열차가 역에서 같은 거리에 두고, 서동탄의 것은 가지가 줄기에서
    /// 갈라지는 자리와 대피선에 합치는 접촉한계의 60 m보다 바깥이다. 건넘선을 세지 않으면 서동탄의 것이 +163 m로 들어와 합류의
    /// 안쪽에 선다. 신호기가 전철주를 피해 옮겨 서는 4.2 m는 뺀다.
    #[test]
    fn the_up_home_signals_of_byeongjeom_stand_outside_the_branch() {
        use crate::seoul::map::l1::{LINK_PARTS, held_road};
        const MAST: f64 = 4.2;
        const PARTS: f64 = 367.5;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut found = vec![];
        for key in ["K1S", "K1D"] {
            let [map, back] = db.trunk(key);
            for (c, reverse) in [(&map, true), (&back, false)] {
                let st = c.stations.iter().find(|s| s.stop.code == "P157").unwrap();
                let home = heads(c, st.index, reverse, SignalRole::Home);
                assert_eq!(home.len(), 1, "{key} {reverse}");
                found.push((key, reverse, (home[0] - st.d) * if reverse { 1. } else { -1. }));
            }
        }
        // 서동탄 상행과 대피선이 `FOUL`만큼 벌어지는 곳.
        let [branch, _] = db.trunk("K1D");
        let stop = branch.stations.iter().find(|s| s.stop.code == "P157").unwrap().d;
        let apart = |t: f64| {
            let (trunk, at, [_, up]) = trunk_roads(&branch, stop + t)?;
            Some(js::abs(up - held_road(trunk, at, true)?))
        };
        let foul = js::through(LINK_PARTS, PARTS, 1.).find(|t| apart(*t).is_some_and(|x| x >= FOUL)).expect("합류의 접촉한계");
        println!("{found:.1?}, 합류의 접촉한계 {foul:+.1} m");
        for (key, reverse, t) in &found {
            assert!(*t > PARTS && *t >= foul + TRAILING - MAST, "{key} {reverse}: {t:+.1} m");
            assert!(js::abs(t - found[0].2) <= 2. * MAST, "{key} {reverse}: {t:+.1} m, 신창 {:+.1} m", found[0].2);
        }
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
        let (mut bad, mut seen) = (vec![], vec![]);
        for st in &map.stations {
            for (reverse, dir) in [(false, 1.), (true, -1.)] {
                let Some(enter) = held_points(&map, st, -dir, dir, reverse) else { continue };
                let leave = held_points(&map, st, dir, dir, reverse).unwrap();
                seen.push(format!("{} {dir:+}", st.stop.name));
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
        // 성환의 하행 대피선에는 시각표에서 비키는 열차가 없지만, 지도에 분기기가 있어 신호기는 똑같이 그 바깥에 선다.
        assert_eq!(seen, ["병점 -1", "오산 +1", "오산 -1", "평택 +1", "평택 -1", "성환 +1", "성환 -1"]);
        assert!(bad.is_empty(), "{bad:#?}");
    }
    /// 구내가 따로 놓는 분기기도 장내신호기의 안쪽에 있다. 값은 선로의 표와 지도에서 읽은 첨단에 100 m를 더한 것이고, 4호선
    /// 금정은 등진 분기기의 접촉한계에서 60 m다. 신호기가 전철주를 피해 옮겨 서는 4.2 m는 뺀다.
    #[test]
    fn the_points_of_the_yards_lie_inside_the_home_signals() {
        const MAST: f64 = 4.2;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut bad = vec![];
        // 노선, 역, 상행인가, 역에서 장내신호기까지.
        for (key, code, up, least) in [
            ("K1", "141", false, 372.),
            ("K1", "144", false, 500.),
            ("K1", "144", true, 358.),
            ("K1S", "P149", false, 480.),
            ("K1S", "P149", true, 400.),
            ("K1S", "P150", false, 387.),
            ("K1S", "P150", true, 452.),
            ("K1S", "P155", false, 843.),
            ("K1S", "P155", true, 718.),
            ("K4", "443", true, 270.),
        ] {
            let [map, _] = db.trunk(key);
            let st = map.stations.iter().find(|s| s.stop.code == code).unwrap();
            let home = heads(&map, st.index, up, SignalRole::Home);
            println!("{key} {} {}: {:.1?}", st.stop.name, if up { "상행" } else { "하행" }, home.iter().map(|d| js::abs(d - st.d)).collect::<Vec<_>>());
            if home.len() != 1 || js::abs(home[0] - st.d) < least - MAST {
                bad.push(format!("{key} {} {up}: {home:.1?}", st.stop.name));
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
    /// 2호선 신도림의 바깥 선로가 대림 쪽에서 갈라지는 분기기도 그렇다.
    #[test]
    fn the_loop_of_sindorim_lies_inside_the_home_signal() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [map, _] = db.trunk("K2");
        let st = map.stations.iter().find(|s| s.stop.code == "234").unwrap();
        let points = beside(&map, st, -1., 1., false, true);
        let home = heads(&map, st.index, false, SignalRole::Home);
        println!("첨단 {:.1?}, 장내 {:.1?}", points.iter().map(|p| p.toe - st.d).collect::<Vec<_>>(), home.iter().map(|d| d - st.d).collect::<Vec<_>>());
        assert!(!points.is_empty() && home.len() == 1 && points.iter().all(|p| home[0] < p.toe));
    }
    /// 2호선 성수의 건대입구 쪽 건넘선도 장내신호기의 안쪽에 있다. 건넘선의 끝은 구내가 놓은 선로에서 읽는다.
    #[test]
    fn the_yard_of_seongsu_lies_inside_the_home_signal() {
        use crate::seoul::seongsu::yard_cell;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [map, _] = db.trunk("K2");
        let st = map.stations.iter().find(|s| s.stop.code == "211").unwrap();
        let cell = yard_cell(&map, st.d + 120., st.d + 300.).unwrap();
        let links = &cell.yard.as_ref().unwrap().links;
        let far = links.iter().map(|l| cell.start + cell.sign * 5. * (l.i + l.path.len() - 1) as f64).fold(st.d, js::max);
        let home = heads(&map, st.index, true, SignalRole::Home);
        println!("건넘선의 끝 {:.1}, 장내 {:.1?}", far - st.d, home.iter().map(|d| d - st.d).collect::<Vec<_>>());
        // 구내의 5 m 눈금과 전철주를 피하는 4.2 m를 뺀다.
        assert!(far - st.d > 200. && home.len() == 1 && home[0] - far > 93.);
    }
    /// 성수지선의 하행이 용답과 신답 앞에서 만나는 지도의 분기기는 모두 장내신호기의 안쪽에 있다.
    #[test]
    fn the_leads_of_the_depot_lie_inside_the_home_signals() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [map, _] = db.trunk("K2S");
        let leads: [(&str, &[[f64; 2]]); 2] = [
            ("211-1", &[[6652.9, 1210.7], [6651.5, 1187.4], [6641.3, 1050.4], [6639.3, 1030.8], [6565.6, 759.], [6553.9, 726.4]]),
            ("211-2", &[[6186.7, -264.1], [6170.5, -310.2]]),
        ];
        for (code, toes) in leads {
            let st = map.stations.iter().find(|s| s.stop.code == code).unwrap();
            let home = heads(&map, st.index, false, SignalRole::Home);
            println!("{} 장내 {:.1?}", st.stop.name, home.iter().map(|d| d - st.d).collect::<Vec<_>>());
            assert_eq!(home.len(), 1, "{code}");
            for [x, z] in toes {
                let [toe, off] = on_course(&map, *x, *z).unwrap();
                println!("  첨단 {:+.1}, 옆으로 {off:.2}", toe - st.d);
                assert!(js::abs(off) < 1. && toe < st.d && toe - home[0] > 90., "{code} {:.1}: 장내 {:.1}", toe - st.d, home[0] - st.d);
            }
        }
    }
    /// 그 역들과 군포, 수원에서 줄기의 열차, 비켜 선 완행, 급행이 보는 장내신호기는 두 방향 모두 한자리이다.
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
        for code in ["P150", "P155", "P157", "P160", "P165", "P166"] {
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
