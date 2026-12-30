//! Where the signals of `rail_signals` stand. Everything is worked out on the course
//! that both directions share (`Course::map`), and the signals beside a station on
//! the line that owns the roads. A train then finds the same signals at the same
//! places whichever way and on whichever line it runs.
//!
//! Heights and sides are those of the railway construction rules: left of the road,
//! lowest lamp 4.2 m up on main roads, 3.3 m on loops, repeaters visible for 200 m.
//! No distance is from a survey.
use super::models::{above, half, width};
use super::{Kind, Mount, Plate, Site, Watch, plan_head};
use crate::course::{Course, Platform};
use crate::js;
use crate::scene::catenary::from_mast;
use crate::scene::guro_junction::guro_beside;
use crate::scene::hanyang_yard::hanyang_side;
use crate::scene::lane_station::drawn_reach;
use crate::scene::nine_loop::loop_roads;
use crate::scene::off_tracks::{aside, touches, tracks_across};
use crate::scene::oryu_yard::oryu_axes;
use crate::scene::signal_traffic::gyeongin_road;
use crate::scene::stations::neighbour::neighbour_roads;
use crate::scene::turnout::turnouts;
use crate::scene::verge::{VergeLand, same_land, verge_land};
use crate::scene::way::{gap_at, outer_axis, siding_at};
use crate::scene::wayside::{cross_section, deck_post, drawn_beside, lens_count, post_position, road_axes};
use crate::scene::wayside_plan::{Control, MarkerKind, Signal, SignalRole, WaysidePlan, WaysideSite};
use crate::scene::yard_joins::{crosses_mains, join_offset, joins_beside, joins_between};
use crate::scene::yongsan_north_yard::yongsan_north_axes;
use crate::seoul::map::l1::shuttle_axes;
use crate::seoul::trunk::{Home, beside_view};
use crate::seoul::turnouts::turnouts_between;
use std::sync::{Arc, Mutex, RwLock};

#[cfg(test)]
mod clear;
#[cfg(test)]
mod measure;
mod more;
mod sight;
pub mod table;
pub(crate) mod wall;
#[cfg(test)]
mod tests;
mod yard;

/// A head and the road it is for, in the layout of the same course.
#[derive(Clone, Debug)]
pub(crate) struct Placed {
    pub site: Site,
    pub road: f64,
    /// Of a route indicator, the way that goes straight on.
    pub straight: Option<u8>,
}
/// Distances and offsets of the boards and signals that `wayside.rs` sets up.
pub(crate) type Posts = Vec<[f64; 2]>;

/// A point that a way passes, and whether it takes the curved road there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passed {
    /// The tip of the blades, on the course of `Course::map`.
    pub toe: f64,
    pub curved: bool,
}
/// The ways that part beyond a signal, from the left as its driver sees them. The
/// numbers of the ways are checked against the points of the simulation by these.
#[derive(Clone, Debug, PartialEq)]
pub struct Fan {
    /// The signal, on the course of `Course::map`.
    pub at: f64,
    pub reverse: bool,
    pub station: usize,
    /// The way of the trains of this line.
    pub own: u8,
    pub ways: Vec<Vec<Passed>>,
}
impl Fan {
    /// The way that takes no curved road, or else that of this line.
    pub fn straight(&self) -> u8 {
        self.ways.iter().position(|w| w.iter().all(|p| !p.curved)).map_or(self.own, |i| i as u8)
    }
}

/// Lines with signals beside the track that belong to the national railway.
pub(crate) fn korail(c: &Course) -> bool {
    matches!(c.line.code.get(..2), Some("K1" | "K4" | "Kc" | "Kd" | "Kf" | "Kh" | "Ki"))
}
fn top(kind: Kind, mount: Mount, low: f64) -> f64 {
    low + above(kind, mount)
}
/// Every road in a cross section, whichever line it belongs to.
pub(crate) fn rails(c: &Course, d: f64) -> Vec<f64> {
    let mut out = road_axes(c, d, true);
    out.extend(loop_roads(c, d));
    // The freight roads of Oryu-dong and the outer ones of Hanyang Univ. at Ansan.
    out.extend(oryu_axes(c, d));
    out.extend([-1., 1.].into_iter().filter(|s| hanyang_side(c, d, *s) != 0.).map(|s| outer_axis(c, d, s)));
    if c.line.shared {
        out.extend(neighbour_roads(c, d - 0.1, d + 0.1).iter().map(|r| r.axis(c, d)));
        out.extend(joins_beside(c, d));
        out.extend(shuttle_axes(c, d));
        out.extend(fork_roads(c, d, 0.));
        out.extend(yongsan_north_axes(c, d).into_iter().flatten());
    }
    out
}
/// The roads of the fork south of Guro that pass near the height `up` over the player's rails.
fn fork_roads(c: &Course, d: f64, up: f64) -> Vec<f64> {
    guro_beside(c, d).into_iter().filter(|[_, y]| (y - up).abs() < 5.).map(|[x, _]| x).collect()
}
/// Rails of the opposite road above those of this one.
pub(super) fn level(c: &Course, d: f64, road: f64) -> f64 {
    if (road - gap_at(c, d)).abs() < 0.5 && road != 0. { c.beside(d) } else { 0. }
}
/// The place of a post left of a road, clear of the trains on all of them. The same
/// room as in `post_position`, for a head `half` to either side and `height` up. Between the road and
/// a side track that the land draws it moves as `aside` has it.
pub(crate) fn fit(c: &Course, d: f64, axis: f64, dir: f64, half: f64, height: f64, rails: &[f64]) -> Option<f64> {
    let s = -dir;
    let train = &c.line.train;
    let lean = -height * js::sin(c.frame(d).roll) * c.layout_sign(d);
    let overhang = c.curvature(d).abs() * js::pow(train.length, 2.) * 0.066;
    let clearance = |side: f64| js::max(1.7, train.width * 0.5 + js::max(0., lean * side) + overhang + 0.045);
    let nearest = rails.iter().map(|x| (x - axis) * s).filter(|x| *x > 0.04).fold(f64::INFINITY, js::min);
    let min = clearance(s) + half;
    let max = js::min(js::max(if c.tunnel(d) { 2.36 } else { 2.26 }, min), nearest - clearance(-s) - half);
    // The walls of a tunnel are 2.94 m from the road.
    if min > max || c.tunnel(d) && min + half > 2.8 {
        return None;
    }
    let known: Vec<f64> = rails.iter().copied().chain([axis]).collect();
    Some(aside(c, d, axis + s * js::min(max, js::max(2.168, min)), &known, half, height))
}
/// Whether a row of masts is close, on the grid of the course that draws them.
pub(crate) fn mast(c: &Course, d: f64) -> bool {
    if let Some(lane) = &c.track.lane {
        return mast(&lane.course, lane.reference(d));
    }
    if let Some((trunk, at, _)) = beside_view(c, d) {
        return mast(trunk, at);
    }
    from_mast(c, d) < 1.2
}
/// Whether nothing else stands there: masts, platforms, boards and signals.
fn free(c: &Course, d: f64, x: f64, posts: &[[f64; 2]]) -> bool {
    !mast(c, d) && open(c, d, x, posts)
}
/// `free`에서 전주만 뺀 것.
fn open(c: &Course, d: f64, x: f64, posts: &[[f64; 2]]) -> bool {
    let st = c.nearest(d);
    (d - st.d).abs() >= drawn_reach(c, st, d - st.d) + 1.2
        && !posts.iter().any(|p| (p[0] - d).abs() < 1.4 && (p[1] - x).abs() < 0.9)
}
/// 이 노선의 전주가 설 만큼 이 노선의 선로에 가까운가. `mast`는 거리만 보므로, 옆 노선의 먼 선로에 선 신호기는 이것으로 가린다.
/// 바깥 선로에서 10 m는 추정이다.
fn by_own_roads(c: &Course, d: f64, x: f64) -> bool {
    const REACH: f64 = 10.;
    let roads: Vec<f64> = road_axes(c, d, false).into_iter().filter(|x| x.is_finite()).collect();
    roads.iter().any(|road| x > road - REACH) && roads.iter().any(|road| x < road + REACH)
}

/// The signals of the block plan that `wayside.rs` draws.
fn planned(c: &Course) -> Vec<Signal> {
    let plan = WaysidePlan::of(c);
    let signals = plan.sites.iter().filter_map(|s| if let WaysideSite::Signal(h) = s { Some(*h) } else { None });
    let lit = |h: &Signal| matches!(h.role, SignalRole::Home | SignalRole::Departure | SignalRole::Block);
    let open = |h: &Signal| {
        let st = c.nearest(h.d);
        (st.d - h.d).abs() >= drawn_reach(c, st, h.d - st.d) + 1.2
    };
    signals.filter(lit).filter(open).collect()
}
/// The same with the places of their posts.
fn mains(c: &Course) -> Vec<(Signal, f64)> {
    let place = |h: Signal| {
        let d = h.d;
        if plan_head::applies(c, &h) {
            return plan_head::place(c, &h, false).map(|p| (h, p.x));
        }
        let tunnel = c.tunnel(d);
        let low = tunnel || h.control == Control::Mixed;
        post_position(c, d, h.reverse, if tunnel { 0.27 } else { 0.231 }, if low { 2.74 } else { 3.8 }, false).map(|x| (h, x))
    };
    let list = planned(c);
    crate::spread::few(list.len(), |i| place(list[i])).into_iter().flatten().collect()
}
/// 한 선로의 것을 장면, 구내, 빌려 쓰는 신호기가 저마다 묻는다.
fn plan_posts(c: &Course) -> Arc<Posts> {
    keep(&c.memo.get(Planted::default).0, [verge_land(c), None], || plant(c))
}
/// 계획에 든 신호기의 기둥. 표지는 들지 않는다.
fn plan_heads(c: &Course) -> Posts {
    let mut out: Posts = mains(c).iter().map(|(h, x)| [h.d, *x]).collect();
    // The second heads where the Gyeongin Line has four roads.
    let four = |d: f64| siding_at(c, d).abs() >= 4.14 && [false, true].iter().all(|express| gyeongin_road(c, d, *express).is_some());
    for h in planned(c).iter().filter(|h| plan_head::applies(c, h) && four(h.d)) {
        out.extend(plan_head::place(c, h, true).map(|p| [h.d, p.x]));
    }
    out
}
fn plant(c: &Course) -> Posts {
    let mut out = plan_heads(c);
    for site in &WaysidePlan::of(c).sites {
        let WaysideSite::Marker(m) = site else { continue };
        let d = m.post.unwrap_or(m.d);
        if let Some(at) = deck_post(c, d) {
            out.push(at);
            continue;
        }
        let margin = if matches!(m.kind, MarkerKind::Metres { .. }) { 0.124 } else { 0.345 };
        out.extend(post_position(c, d, false, margin, 2.12, false).map(|x| [d, x]));
    }
    out
}
/// 상행의 거리와 옆 거리로 적은 자리를 기준 선형의 것으로.
fn turned<'a>(map: &'a Course, up: &'a Course, list: &'a [[f64; 2]]) -> impl Iterator<Item = [f64; 2]> + 'a {
    list.iter().map(move |&[d, x]| {
        let p = up.place(d, x * up.layout_sign(d), 0.);
        let (d, x) = cross_section(map, p.x, p.z, map.length - d);
        [d, x]
    })
}
/// 두 방향의 계획에 든 신호기만 기준 선형에서. 표지는 들지 않는다.
fn all_heads(map: &Course) -> Posts {
    let mut out = plan_heads(map);
    if let Some(up) = map.track.facing.as_ref().map(|facing| &*facing.0) {
        out.extend(turned(map, up, &plan_heads(up)));
    }
    out
}
/// Those that a train of either direction sees, on the shared course.
fn all_posts(map: &Course) -> Posts {
    let up = map.track.facing.as_ref().map(|facing| &*facing.0);
    let roads: Vec<&Course> = std::iter::once(map).chain(up).collect();
    let both = crate::spread::long(roads.len(), |k| plan_posts(roads[k]));
    let mut out = Posts::clone(&both[0]);
    if let (Some(up), Some(back)) = (up, both.get(1)) {
        out.extend(turned(map, up, back));
    }
    out
}

/// The ways beyond a home or starting signal of the shared course, read from the
/// facing points on the road of the trains it is for.
fn fan(map: &Arc<Course>, h: &Signal) -> Option<Fan> {
    let c = if h.reverse { &map.track.facing.as_ref()?.0 } else { map };
    let own = |d: f64| if h.reverse { map.length - d } else { d };
    let st = &c.stations[if h.reverse { c.stations.len() - 1 - h.station } else { h.station }];
    let from = own(h.d);
    let to = if h.role == SignalRole::Home { st.d - st.half } else { from + js::min(700., (h.end - h.d).abs()) };
    // 두 본선을 잇는 건넘선으로 가는 열차는 없다. 그 분기기는 진로로 세지 않는다. 크로싱은 두 선로가 1.5 m 벌어진 데다.
    let unused = |frog: f64, side: f64| joins_between(c, frog - 1., frog + 1.).iter().any(|j| crosses_mains(j) && (1.2..1.8).contains(&(join_offset(j, frog) * side)));
    let points = turnouts_between(c, from, to).into_iter().filter(|t| t.toe > from && t.toe < to && t.frog > t.toe);
    let points: Vec<_> = points.filter(|t| !unused(t.frog, t.side)).collect();
    // Up to the last point of a way, the trains of this line pass the same ones.
    let way = |leaves: Option<usize>| -> Vec<Passed> {
        let last = leaves.unwrap_or(points.len().saturating_sub(1));
        let passed = points.iter().take(last + 1).enumerate();
        passed.map(|(i, t)| Passed { toe: own(t.toe), curved: (t.turn != 0.) != (leaves == Some(i)) }).collect()
    };
    let left = |i: &usize| points[*i].side * c.layout_sign(points[*i].toe) < 0.;
    let lefts: Vec<usize> = (0..points.len()).filter(left).collect();
    let rights = (0..points.len()).rev().filter(|i| !left(i));
    let ways: Vec<_> = lefts.iter().map(|i| way(Some(*i))).chain([way(None)]).chain(rights.map(|i| way(Some(i)))).collect();
    Some(Fan { at: h.d, reverse: h.reverse, station: h.station, own: lefts.len() as u8, ways })
}
fn parting(map: &Arc<Course>, h: &Signal) -> Option<Fan> {
    if !matches!(h.role, SignalRole::Home | SignalRole::Departure) || map.tunnel(h.d) {
        return None;
    }
    table::row(&map.line.code, &map.stations[h.station].stop.name)?;
    fan(map, h).filter(|f| f.ways.len() > 1)
}
/// Where a head hangs under one of `plan_head`, whose road it follows. It is wider and
/// may stand a little farther out. The narrow head on the ground has nothing under it.
fn hung(c: &Course, h: &Signal, kind: Kind, low: f64) -> Option<f64> {
    let own = plan_head::place(c, h, false).filter(|p| p.tall)?;
    // Narrower and lower than the head that the post has room for.
    if matches!(kind, Kind::Shunt { .. }) {
        return Some(own.x);
    }
    let [axis, up] = if h.reverse { plan_head::back_road(c, h.d) } else { [0.; 2] };
    let all = if h.reverse { plan_head::roads(c, h.d, up) } else { rails(c, h.d) };
    // On the side of the head, which is right of its road where another leaves no room on the left.
    let room = fit(c, h.d, axis, -js::sign(own.x - axis), width(kind, Mount::Shared), top(kind, Mount::Shared, low), &all)?;
    if (room - own.x).abs() < 0.12 {
        return Some(room);
    }
    // 측선에 밀려 옮겨 선 기둥에서는 더 넓은 판도 그 기둥을 따른다. 어느 선로의 열차에든 닿으면 달지 않는다.
    let half = width(kind, Mount::Shared);
    let free = |x: &f64| (x - own.x).abs() >= c.line.train.width * 0.5 + 0.02 + half;
    let pushed = !tracks_across(c, h.d, own.x, 3.).is_empty();
    (pushed && all.iter().all(free) && !touches(c, h.d, own.x, half)).then_some(own.x)
}
/// What photographs show on the post of the signal.
pub(super) fn known(map: &Course, h: &Signal) -> Option<&'static table::Post> {
    let way = if h.reverse { -map.dir } else { map.dir };
    let post = table::post(&map.line.code, &map.stations.get(h.station)?.stop.name, way, true)?;
    (h.role == SignalRole::Departure && plan_head::applies(map, h)).then_some(post)
}
/// The lamps of a signal of the plan in the open: as many as were seen on it, or else those
/// of its equipment.
pub fn lamps(map: &Course, h: &Signal) -> usize {
    known(map, h).map_or_else(|| lens_count(h, false), |p| p.lamps as usize)
}
/// Whether a shunting signal hangs on it, with everything else that was seen.
fn laden(map: &Course, h: &Signal) -> bool {
    known(map, h).is_some_and(|p| p.shunt)
}
/// The route indicator of a signal: the ways, its kind and its place.
fn indicator(map: &Arc<Course>, h: &Signal) -> Option<(Fan, Kind, f64)> {
    if !plan_head::applies(map, h) {
        return None;
    }
    let (fan, kind) = if let Some(post) = known(map, h) {
        // As it was seen, however many ways the points of the map give.
        let kind = post.route?;
        // Without the course of the trains the other way nobody knows its points.
        let alone = || Fan { at: h.d, reverse: h.reverse, station: h.station, own: 0, ways: vec![vec![]] };
        (fan(map, h).unwrap_or_else(alone), kind)
    } else {
        let fan = parting(map, h)?;
        let kind = if fan.ways.len() > 3 { Kind::RouteText } else { Kind::RouteRows };
        (fan, kind)
    };
    let low = plan_head::hang(plan_head::MAIN, &[kind])[0];
    Some((fan, kind, hung(map, h, kind, low)?))
}
/// The ways beyond every signal that has a route indicator.
pub fn fans(c: &Arc<Course>) -> Vec<Fan> {
    let map = c.map();
    if !korail(&map) {
        return vec![];
    }
    mains(&map).iter().filter_map(|(h, _)| indicator(&map, h)).map(|(fan, ..)| fan).collect()
}

/// Signals from here on are seen in time without a repeater. Est.: the operating rules
/// ask this of the repeater itself and 600 m of a home or starting signal. No repeater
/// here is known to exist, so only the worst views get one.
const SIGHT: f64 = 200.;

/// Repeaters, route indicators and calling-on lamps of the block plan's signals.
fn accompany(map: &Arc<Course>, posts: &[[f64; 2]]) -> Vec<Placed> {
    let mains = mains(map);
    let mut out: Vec<Placed> = vec![];
    for (h, x) in &mains {
        if !matches!(h.control, Control::Ats | Control::Atp) || plan_head::other_operator(map, h.d) {
            continue;
        }
        let dir = if h.reverse { -1. } else { 1. };
        let back = |d: f64| if h.reverse { plan_head::back_road(map, d) } else { [0.; 2] };
        let road = |d: f64| back(d)[0];
        let around = |d: f64| if h.reverse { plan_head::roads(map, d, back(d)[1]) } else { rails(map, d) };
        let site = |d: f64, x: f64, kind: Kind, mount: Mount, low: f64, control: Watch| {
            let ([axis, up], tunnel) = (back(d), map.tunnel(d));
            let base = up + if tunnel { 0.253 } else { -0.27 };
            Placed { site: Site { d, x, dir, kind, mount, base, low: up + low, top: 0., ladder: -1., plate: None, control }, road: axis, straight: None }
        };
        let row = table::row(&map.line.code, &map.stations[h.station].stop.name);
        let calling = h.role == SignalRole::Home && row.is_some_and(|r| r.calling) && !map.tunnel(h.d);
        let route = indicator(map, h);
        // The route indicator first.
        let kinds: Vec<Kind> = route.iter().map(|r| r.1).chain(calling.then_some(Kind::Calling)).collect();
        let lows = plan_head::hang(plan_head::MAIN, &kinds);
        if let Some((fan, kind, x)) = route {
            let ways = fan.ways.len() as u8;
            let mut p = site(h.d, x, kind, Mount::Shared, lows[0], Watch::Way { at: h.d, own: fan.own, ways });
            p.straight = Some(fan.straight());
            if kind == Kind::RouteText {
                // The road at the platform, or else the number of the way from the left.
                let named = map.stations[h.station].platform.clone().filter(|_| h.role == SignalRole::Home);
                p.site.plate = Some(Plate { text: named.unwrap_or_else(|| (fan.own + 1).to_string()), dark: true });
            }
            out.push(p);
        }
        if calling
            && let Some(low) = lows.last().copied()
            && let Some(x) = hung(map, h, Kind::Calling, low)
        {
            out.push(site(h.d, x, Kind::Calling, Mount::Shared, low, Watch::With { at: h.d }));
        }
        let below = Kind::Shunt { low: false, route: false };
        if laden(map, h)
            && let Some(x) = hung(map, h, below, 0.)
        {
            out.push(site(h.d, x, below, Mount::Shared, plan_head::shunt(plan_head::MAIN), Watch::With { at: h.d }));
        }
        // Three lamps by themselves left of the post at Geumjeong, a little before it. Est.:
        // how far, and that the lowest lamp is 0.25 m up. They stay at danger.
        if known(map, h).is_some_and(|p| p.aside) {
            let (kind, mount, low) = (Kind::Shunt { low: true, route: true }, Mount::Ground, 0.25);
            out.extend((1..=6).find_map(|i| {
                let d = h.d - dir * 2. * i as f64;
                let x = fit(map, d, road(d), dir, width(kind, mount), top(kind, mount, low), &around(d))?;
                free(map, d, x, posts).then(|| site(d, x, kind, mount, low, Watch::Rest))
            }));
        }
        // A repeater where the signal comes into view too late. It stands about where
        // that is, and not before the signal behind.
        let far = sight::seen(map, h.d, *x, dir, SIGHT);
        if far >= SIGHT {
            continue;
        }
        let before = mains.iter().filter(|(o, _)| o.reverse == h.reverse).map(|(o, _)| (h.d - o.d) * dir).filter(|r| *r > 1.);
        let limit = js::min(300., before.fold(f64::INFINITY, js::min) - 30.);
        let mut best: Option<(f64, Placed)> = None;
        for run in js::through(js::max(far, 100.), limit, 10.) {
            let d = h.d - dir * run;
            if d < 0. || d > map.length || plan_head::other_operator(map, d) {
                break;
            }
            // 굴 어귀에 걸치면 벽에 반만 붙고, 2 m마다 읽는 굴의 표본이 두 방향에서 달라 한쪽에서만 보인다(마석과
            // 대성리 사이). 어귀에서 표본 하나 안쪽에는 세우지 않고 다음 자리를 본다.
            if map.tunnel(d - 3.) != map.tunnel(d + 3.) {
                continue;
            }
            // Low ones of the special kind in tunnels.
            let low = if map.tunnel(d) { 2. } else { 4.2 };
            let Some(x) = fit(map, d, road(d), dir, width(Kind::Repeater, Mount::Post), top(Kind::Repeater, Mount::Post, low), &around(d)) else { continue };
            if !free(map, d, x, posts) {
                continue;
            }
            let view = sight::seen(map, d, x, dir, SIGHT);
            if best.as_ref().is_none_or(|b| view > b.0) {
                let mut p = site(d, x, Kind::Repeater, Mount::Post, low, Watch::With { at: h.d });
                if let Some(wall) = wall::wall(map, d, h.reverse, low) {
                    p.site.mount = Mount::Wall;
                    p.site.top = (wall - x).abs();
                }
                best = Some((view, p));
            }
            if view >= SIGHT {
                break;
            }
        }
        // One that is itself out of sight helps nobody.
        out.extend(best.filter(|b| b.0 >= 100.).map(|b| b.1));
    }
    out
}

/// The posts of `table::POSTS` with a shunting signal on the roads of this line, as the lines beside it see
/// them: the signal of the plan and then what hangs on its post. Nobody there knows the
/// trains, so all of it is at danger.
fn lent(map: &Arc<Course>) -> Vec<(String, Placed)> {
    let hosts: Vec<Signal> = planned(map).into_iter().filter(|h| laden(map, h)).collect();
    if hosts.is_empty() {
        return vec![];
    }
    let hung = accompany(map, &all_posts(map));
    let mut out = vec![];
    for h in &hosts {
        let Some(at) = plan_head::place(map, h, false).filter(|at| at.tall) else { continue };
        let own = plan_head::site(map, h, at, lamps(map, h), plan_head::MAIN);
        let dir = own.dir;
        let main = Placed { site: own, road: if h.reverse { gap_at(map, h.d) } else { 0. }, straight: None };
        let below = hung.iter().filter(|p| p.site.mount == Mount::Shared && p.site.d == h.d && p.site.dir == dir).cloned();
        let name = &map.stations[h.station].stop.name;
        out.extend(std::iter::once(main).chain(below).map(|mut p| {
            p.site.control = Watch::Rest;
            p.straight = None;
            (name.to_string(), p)
        }));
    }
    out
}
/// Whether `under` is the indicator on the post of `host`, both from `lent`. No other
/// indicator with letters is at rest.
pub(super) fn lends(host: &Site, under: &Site) -> bool {
    host.mount == Mount::Post
        && matches!(host.kind, Kind::Main { .. })
        && (under.kind, under.mount) == (Kind::RouteText, Mount::Shared)
        && [host.control, under.control] == [Watch::Rest; 2]
        && (host.d - under.d).abs() < 0.01
        && host.dir == under.dir
}

/// Finds a point of `from` on `to`, near the distance `hint`.
fn locate(from: &Course, to: &Course, d: f64, x: f64, hint: f64) -> Option<(f64, f64)> {
    let p = from.place(d, x * from.layout_sign(d), 0.);
    let (at, q) = cross_section(to, p.x, p.z, hint);
    if !(-200. ..=to.length + 200.).contains(&at) || from.tunnel(d) != to.tunnel(at) {
        return None;
    }
    let r = to.place(at, q * to.layout_sign(at), 0.);
    (js::hypot(&[r.x - p.x, r.z - p.z]) < 0.2).then_some((at, q))
}
/// The same head seen from another course.
fn carry(from: &Course, to: &Course, p: &Placed, hint: f64) -> Option<Placed> {
    let (d, x) = locate(from, to, p.site.d, p.site.x, hint)?;
    let (_, road) = locate(from, to, p.site.d, p.road, d)?;
    let (f, t) = (from.frame(p.site.d), to.frame(d));
    let way = js::sign(f.dx * t.dx + f.dz * t.dz);
    let up = f.y - t.y;
    // On a wall `top` is no height.
    let top = p.site.top + if p.site.mount == Mount::Wall { 0. } else { up };
    let mut site = Site { d, x, dir: p.site.dir * way, base: p.site.base + up, low: p.site.low + up, top, ..p.site.clone() };
    // The plan of the other course may have moved its signal a few metres for a mast.
    let same = |at: f64| -> Option<f64> {
        let near = locate(from, to, at, p.road, hint + (at - p.site.d) * way)?.0;
        let plan = WaysidePlan::of(to);
        let own = plan.sites_in(near - 15., near + 15.).iter().filter_map(|s| match s {
            WaysideSite::Signal(h) if h.reverse == (site.dir < 0.) => Some(h.d),
            _ => None,
        });
        own.min_by(|a, b| (a - near).abs().total_cmp(&(b - near).abs()))
    };
    let control = match site.control {
        Watch::With { at } => Watch::With { at: same(at)? },
        Watch::Way { at, own, ways } => Watch::Way { at: same(at)?, own, ways },
        Watch::Plan { at } => Watch::Plan { at: same(at)? },
        Watch::Rest => Watch::Rest,
    };
    site.control = control;
    // It hangs under the head of the other course and at its height.
    if site.mount == Mount::Shared
        && let Watch::With { at } | Watch::Way { at, .. } = control
    {
        site.d = at;
        let plan = WaysidePlan::of(to);
        let head = plan.sites_in(at - 0.01, at + 0.01).iter().find_map(|s| match s {
            WaysideSite::Signal(h) if h.reverse == (site.dir < 0.) && plan_head::applies(to, h) => Some(*h),
            _ => None,
        });
        let h = head?;
        let was = level(from, p.site.d, p.road);
        let now = if h.reverse { plan_head::back_road(to, at)[1] } else { 0. };
        site.x = hung(to, &h, site.kind, p.site.low - was)?;
        site.base = p.site.base - was + now;
        site.low = p.site.low - was + now;
    }
    Some(Placed { site, road, straight: p.straight })
}

/// The same for a head beside a station that both lines call at.
fn bring(line: &Course, c: &Course, name: &str, p: &Placed) -> Option<Placed> {
    let own = |c: &Course| c.stations.iter().find(|s| s.stop.name == name).map(|s| s.d);
    let (there, here) = (own(line)?, own(c)?);
    let (f, t) = (line.frame(there), c.frame(here));
    // The stations of two lines can lie apart.
    if js::hypot(&[f.x - t.x, f.z - t.z]) > 400. {
        return None;
    }
    let way = js::sign(f.dx * t.dx + f.dz * t.dz);
    carry(line, c, p, here + (p.site.d - there) * way)
}

/// How far a post that another line lends has to go to stand beyond the platform here:
/// along the road, and the post and the road across. The trains of that line can be
/// shorter than those of this one at the same island, and so is the platform it knows.
fn beyond(c: &Course, p: &Placed) -> Option<[f64; 3]> {
    const STEP: f64 = 1.4;
    let (st, site) = (c.nearest(p.site.d), &p.site);
    let run = site.d - st.d;
    let (side, reach) = (js::sign(run), drawn_reach(c, st, run) + 1.2);
    if run.abs() >= reach {
        return Some([0.; 3]);
    }
    let (mut d, mut road, mut best) = (site.d, p.road, None);
    // As far out as the signals of the block plan, if there is room.
    while (d + side * STEP - st.d).abs() <= reach + 24.8 {
        d += side * STEP;
        let all = rails(c, d);
        let Some(next) = all.iter().copied().min_by(|a, b| (a - road).abs().total_cmp(&(b - road).abs())) else { break };
        if (next - road).abs() > 0.9 {
            break;
        }
        road = next;
        if (d - st.d).abs() >= reach
            && !mast(c, d)
            && let Some(x) = fit(c, d, road, site.dir, half(site), top(site.kind, site.mount, site.low), &all)
        {
            best = Some([d - site.d, x - site.x, road - p.road]);
        }
    }
    best
}

/// The land of a course and that of its `Course::map`.
type Lands = [Option<Arc<VergeLand>>; 2];
type Kept<T> = Mutex<Option<(Lands, Arc<T>)>>;
/// Kept with a course until other land is there. The mapped sidings are only known with the
/// land, and those that are hidden differ from scene to scene.
fn keep<T>(slot: &Kept<T>, land: Lands, make: impl FnOnce() -> T) -> Arc<T> {
    let mut slot = slot.lock().unwrap();
    if let Some((_, known)) = slot.as_ref().filter(|(known, _)| known.iter().zip(&land).all(|(a, b)| same_land(a, b))) {
        return known.clone();
    }
    let made = Arc::new(make());
    *slot = Some((land, made.clone()));
    made
}
#[derive(Default)]
struct Planted(Kept<Posts>);
#[derive(Default)]
struct Yard(Kept<Vec<(String, Placed)>>);
#[derive(Default)]
struct Sites(Kept<Vec<Placed>>);
/// Read for every picture, so it is not behind the lock of the slow work.
#[derive(Default)]
struct Straight(RwLock<Vec<(f64, f64, u8)>>);

/// Whether the signals of the station are in the table and for this line to place.
fn places_at(map: &Arc<Course>, st: &Platform) -> bool {
    // The line whose rails it uses places them. 한 역에서만 선로를 옮긴 열차의 줄기는 같은 계통이라 `lines`에 따로 들지 않으므로,
    // 그 역의 것은 이 선형에서 놓는다. 그러지 않으면 수원의 옆 선로에 출발신호기가 하나도 없다.
    let shifted = || map.track.trunks.iter().any(|on| on.one_stop() && on.course.line.code == map.line.code && (on.start()..=on.end()).contains(&st.d));
    !st.absent && !map.tunnel(st.d) && table::row(&map.line.code, &st.stop.name).is_some() && (Home::own(map).on_trunk(st.d).is_none() || shifted())
}
/// `build`가 노선마다 처음 묻는 분기기를 미리 찾는다. 그 노선의 옆 노선이 모두 지어져야 하므로 오래 걸린다. 분기기는
/// 땅을 묻지 않으므로 땅보다 먼저 찾아도 같다. 땅을 묻는 자리(`plan_posts`)는 여기서 셈하지 않는다.
pub(crate) fn warm(map: &Arc<Course>) {
    if !korail(map) {
        return;
    }
    fn beside(c: &Course) -> &[Arc<Course>] {
        c.track.others.as_ref().map_or(&[], |others| others.courses())
    }
    // 1호선의 경부선은 `fork`에 있는데, 거기의 급행이 가장 늦게 지어진다. 같은 선형이 광명셔틀의 옆에도 있다.
    let shuttle = beside(map).iter().find(|o| map.line.code == "K1" && o.line.code == "K1G");
    let south = || shuttle.and_then(|o| beside(o).iter().find(|o| o.line.code == "K1S"));
    let find = |c: &Arc<Course>| {
        if Arc::ptr_eq(c, map) || c.stations.iter().any(|st| places_at(c, st)) {
            turnouts(c);
        }
    };
    let find = &find;
    std::thread::scope(|s| {
        for c in std::iter::once(map).chain(beside(map)).filter(|c| korail(c)) {
            let _ = std::thread::Builder::new().name("early".into()).stack_size(8 << 20).spawn_scoped(s, move || find(c));
        }
        if let Some(c) = south() {
            find(c);
        }
    });
}
/// The signals of the stations in the table whose roads belong to this line.
fn yards(map: &Arc<Course>) -> Arc<Vec<(String, Placed)>> {
    keep(&map.memo.get(Yard::default).0, [verge_land(map), None], || {
        let mut out = vec![];
        let mut posts: Option<Posts> = None;
        for st in &map.stations {
            if !places_at(map, st) {
                continue;
            }
            let posts = posts.get_or_insert_with(|| all_posts(map));
            out.extend(yard::station(map, st, posts).into_iter().map(|p| (st.stop.name.clone(), p)));
        }
        out
    })
}
/// An express of a line runs beside the local trains of the same one, which own the stations.
fn root(mut c: Arc<Course>) -> Arc<Course> {
    loop {
        let next = c.track.trunks.iter().find(|on| !on.one_stop() && on.course.line.code == c.line.code).map(|on| on.course.map());
        let Some(next) = next else { return c };
        c = next;
    }
}
/// The lines whose roads can be seen from this one: itself, those it runs over and those beside.
fn lines(map: &Arc<Course>) -> Vec<Arc<Course>> {
    let mut out: Vec<Arc<Course>> = vec![];
    let mut push = |c: Arc<Course>| {
        if korail(&c) && !out.iter().any(|o| o.line.code == c.line.code) {
            out.push(c);
        }
    };
    let beside = [&map.track.others, &map.track.fork];
    let beside = beside.into_iter().flatten().flat_map(|o| o.courses().iter().map(|c| c.map()));
    for c in std::iter::once(map.clone()).chain(beside) {
        // The trunk can itself run over another.
        let mut next = vec![c];
        while let Some(c) = next.pop() {
            let c = root(c);
            next.extend(c.track.trunks.iter().map(|on| on.course.map()).filter(|t| t.line.code != c.line.code));
            push(c);
        }
    }
    // The answers must not depend on where the player is.
    out.sort_by_key(|c| (c.line.code.len(), c.line.code.clone()));
    out
}
/// Whether the block plan has a signal of its own for the road at `x`.
fn own_road(c: &Course, d: f64, x: f64, dir: f64) -> bool {
    let road = if dir > 0. { 0. } else { plan_head::back_road(c, d)[0] };
    let extra = siding_at(c, d);
    let paired = gyeongin_road(c, d, true).is_some() && extra.abs() >= 4.14;
    let second = || plan_head::second_road(c, d, dir < 0.).map_or(road + dir * extra, |q| q[0]);
    (x - road).abs() < 1. || paired && (x - second()).abs() < 1.
}
fn build(c: &Arc<Course>) -> Vec<Placed> {
    if !korail(c) {
        return vec![];
    }
    let map = c.map();
    let lane = !Arc::ptr_eq(c, &map);
    let lines = lines(&map);
    // 노선마다 따로 셈하므로 나란히 한다. 역의 신호기는 노선에 남아 아래에서 읽는다.
    let mut ready = crate::spread::long(2 + lines.len(), |k| match k {
        0 => plan_posts(c),
        1 => Arc::new(all_posts(&map)),
        k => {
            yards(&lines[k - 2]);
            Arc::default()
        }
    });
    let around = ready.swap_remove(1);
    let posts = ready.swap_remove(0);
    let mut out: Vec<Placed> = vec![];
    let clear = |p: &Placed| {
        let room = c.line.train.width * 0.5 + 0.02 + half(&p.site);
        // A head of another line can stand on the lower roads of the fork, and the shuttle runs beside it.
        let below: Vec<f64> = if c.line.shared { fork_roads(c, p.site.d, p.site.base).into_iter().chain(shuttle_axes(c, p.site.d)).collect() } else { vec![] };
        plan_head::roads(c, p.site.d, p.site.base + 0.27).iter().chain(&drawn_beside(c, p.site.d)).chain(&below).all(|x| (x - p.site.x).abs() >= room)
    };
    for p in accompany(&map, &around) {
        let Some(p) = (if lane { carry(&map, c, &p, c.length - p.site.d) } else { Some(p) }) else { continue };
        // `accompany`가 기준 선형에서 두 방향의 기둥과 전주를 이미 피했다. 상행에서 다시 재면 두 선로의 방향이 조금 다른 곳에서
        // 몇 cm 차이로 한쪽에서만 빠진다.
        if clear(&p) {
            out.push(p);
        }
    }
    // Whether the head before stands here, for what hangs on its post.
    let mut host = false;
    // First the posts that a line beside this one knows better. The rules for the
    // stations then leave their roads alone. `free` is not asked: the masts and boards
    // of this course must not move a signal that the other one shows.
    for line in lines.iter().filter(|l| l.line.code != map.line.code && table::lends(&l.line.code, &map)) {
        let mut post: Option<f64> = None;
        let mut moved = None;
        for (name, p) in lent(line) {
            let hangs = p.site.mount == Mount::Shared;
            // What hangs on the post goes with it.
            let shifted = bring(line, &map, &name, &p).and_then(|mut p| {
                if !hangs {
                    moved = beyond(&map, &p);
                }
                let [along, across, road] = moved?;
                p.site.d += along;
                p.site.x += across;
                p.road += road;
                if lane { carry(&map, c, &p, c.length - p.site.d) } else { Some(p) }
            });
            let found = shifted.filter(|p| {
                clear(p) && rails(c, p.site.d).iter().any(|x| (x - p.road).abs() < 0.5) && !own_road(c, p.site.d, p.road, p.site.dir)
            });
            if !hangs {
                post = found.as_ref().map(|p| p.site.d);
            }
            // At the very distance of the post, so that they stay behind it in the list.
            if let (Some(d), Some(mut p)) = (post, found) {
                p.site.d = d;
                out.push(p);
            }
        }
    }
    for line in lines {
        let same = Arc::ptr_eq(&line, c);
        for (name, p) in yards(&line).iter() {
            let hangs = p.site.mount == Mount::Shared;
            if hangs && !host {
                continue;
            }
            host = false;
            let found = if same { Some(p.clone()) } else { bring(&line, c, name, p) };
            let Some(p) = found.filter(|p| p.site.x.abs() < 100.) else { continue };
            if hangs {
                if clear(&p) {
                    out.push(p);
                }
                continue;
            }
            let (d, main) = (p.site.d, matches!(p.site.kind, Kind::Main { .. }));
            // One of `table::beside` belongs to the post ahead of it.
            let low = p.site.kind == Kind::Shunt { low: true, route: false } && table::attends(&line.line.code, name, p.site.dir * c.dir);
            let with = |o: &Placed| low && matches!(o.site.kind, Kind::Main { .. }) && (0. ..17.).contains(&((o.site.d - d) * p.site.dir));
            // Another line can lay its rails to the same platform.
            let again = |o: &Placed| {
                if with(o) {
                    return false;
                }
                o.site.control == Watch::Rest && o.site.dir == p.site.dir && (o.road - p.road).abs() < 1.5 && (o.site.d - d).abs() < 60.
            };
            if main && own_road(c, d, p.road, p.site.dir)
                || out.iter().any(again)
                || out.iter().any(|o| (o.site.d - d).abs() < 1.2 && (o.site.x - p.site.x).abs() < 0.9)
                || !rails(c, d).iter().any(|x| (x - p.road).abs() < 0.5)
                || !clear(&p)
                || !open(c, d, p.site.x, &posts)
                // 옆 노선의 것은 제 전주를 `yard::station`에서 이미 피했다. 여기서는 이 노선의 전주 줄에 드는 것만 다시 본다.
                || mast(c, d) && (line.line.code == c.line.code || by_own_roads(c, d, p.site.x))
            {
                continue;
            }
            host = true;
            out.push(p);
        }
    }
    out.sort_by(|a, b| a.site.d.total_cmp(&b.site.d));
    out
}
/// 이 선로의 신호기 모두. 처음 물을 때 한 번 셈하고, 그동안 묻는 다른 스레드는 기다린다.
pub(crate) fn placed(c: &Arc<Course>) -> Arc<Vec<Placed>> {
    keep(&c.memo.get(Sites::default).0, [verge_land(c), verge_land(&c.map())], || {
        let all = build(c);
        let ways = all.iter().filter_map(|p| p.straight.map(|way| (p.site.d, p.site.dir, way)));
        *c.memo.get(Straight::default).0.write().unwrap() = ways.collect();
        all
    })
}
/// Which of the ways from the left goes straight on beyond the route indicator at `d`.
pub fn straight(c: &Course, d: f64, dir: f64) -> Option<u8> {
    let known = c.memo.peek(Straight::default).0.read().unwrap();
    known.iter().find(|k| (k.0 - d).abs() < 0.01 && k.1 == dir).map(|k| k.2)
}
/// The heads from `a` up to, but not including, `z`, in order of distance.
pub fn sites(c: &Arc<Course>, a: f64, z: f64) -> Vec<Site> {
    let all = placed(c);
    let from = all.partition_point(|p| p.site.d < a);
    all[from..].iter().take_while(|p| p.site.d < z).map(|p| p.site.clone()).collect()
}
