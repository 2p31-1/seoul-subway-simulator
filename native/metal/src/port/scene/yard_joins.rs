//! src/scene/yard-joins.ts
use super::ballast::{ballast, shoulder_stone};
use super::catenary::{aerial_down, strung};
use super::derailment::elevated;
use super::geometry::{BESIDE, Batch, Sweep, P};
use super::guro_yard::guro_layout;
use super::han::han_layout;
use super::mapped_roads::in_trough;
use super::rail_ground::{WallFoot, bank_foot};
use super::siding_map::{side_way, span_of, spans};
use super::suwon_mains;
use super::sidetrack_support::wire_fed;
use super::geumjeong_links::{eased, far_of, from_line_four, links};
use super::other_lines::mate_roads;
use super::tunnel_links::open_links;
use super::turnout::{HEAD_WIDTH, Scissors, diamond, junction, junction_among, rail_centre};
use super::verge::{VergeLand, verge_land};
use super::way::gap_at;
use super::wayside::{any_axis, road_axes};
use super::wide_yards::onto_refuge_road;
use super::yongsan_north_yard::yongsan_north_axes;
use crate::course::Course;
use crate::js;
use crate::lines::{mix, nearest, smoothstep};
use crate::material::{KeyMap, Mat, WEB_LOOK};
use super::land::Yards;
use super::off_tracks::{ROOM, tracks_about};
use super::other_lines::{along, along_within, nearest_on, other_roads};
use super::siding_forks::{LEVEL, RAIL, level_beside};
use crate::seoul::map::l1::{held_ends, held_road, meets_north_mains, near_refuge, open_roads};
use crate::seoul::trunk::beside_view;
use std::cell::RefCell;
use std::sync::{Arc, Mutex};

// Mapped sidings stop short of the player's formation, where the generic
// scenery would foul a passing train. Follow the map from the last piece that
// is drawn to the point where the siding joins a running road, or to where it
// moves clear again. The track is laid on the player's own centre line, so
// both ends meet.
#[derive(Clone, Debug, PartialEq)]
pub struct Join {
    /// Distance along the course and offset to the right of travel.
    pub points: Vec<[f64; 2]>,
    /// Height above the running rails at either end.
    pub rise: [f64; 2],
    pub side: f64,
    /// 선로들의 사이에 있어, 바깥 선로가 아니라 `side`의 반대쪽에서 가장 가까운 선로에 붙는지.
    pub between: bool,
    pub merges: bool,
    /// 두 끝이 그려진 측선에 이어지는지. 아니면 본선에 올라탄다.
    pub meets: [bool; 2],
    /// 이어지는 측선에 모두 전차선이 있는지. 전철화하지 않은 측선으로 드는 선로에는 전선이 없다.
    pub wired: bool,
    /// 다리 위에 놓이는 구간들.
    pub decks: Vec<[f64; 2]>,
}
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub x: f64,
    pub z: f64,
    pub u: f64,
    pub v: f64,
    pub y: f64,
    pub h: f64,
}
type Row = [f64; 4];
pub struct YardMap<'a> {
    pub yards: &'a Yards,
    /// The scenery piece of a mapped row, unless something else replaces it.
    pub shown: &'a dyn Fn(Row) -> Option<Piece>,
    /// Left out because of the player's own clearance, not for a model.
    pub fouls: &'a dyn Fn(Row) -> bool,
    /// 본선의 여유에 걸린 것이 숨긴 까닭인가. `fouls`는 다른 모형이 그려 숨긴 조각에서도 참일 수 있다.
    pub barred: &'a dyn Fn(Row) -> bool,
    /// 부본선의 레일 위라서 숨겼는가. 맞은편 본선도 부본선의 표에 들어 있다(loop_rows.rs).
    pub ridden: &'a dyn Fn(Row) -> bool,
}
impl YardMap<'_> {
    /// 한 칸의 지도 조각. 지도의 토막에 빠져 있는 짧은 다리도 잇는다.
    fn rows(&self, cell: (i32, i32)) -> impl Iterator<Item = Row> {
        let spans = if WEB_LOOK { &[][..] } else { spans(cell) };
        self.yards.get(&cell).into_iter().flat_map(|rows| rows.iter().copied()).chain(spans.iter().map(|s| s.row))
    }
}

// Yards with a model of their own bring all their roads together.
pub(super) fn modelled(c: &Course, d: f64) -> bool {
    let st = c.nearest(d);
    // 광명셔틀이 금천구청 남쪽에서 달리는 지도의 선로 옆에도 측선이 붙는다. 셔틀이 비탈로 내려간 데부터는 이음을 그리지 않는다.
    in_trough(c, d)
        || han_layout(c, d).is_some()
        || yongsan_north_axes(c, d).is_some()
        || guro_layout(c, d).is_some()
        || c.line.code.starts_with("K1") && st.stop.code == "139" && (d - st.d).abs() < 500.
}
// The running road nearest to a siding on this side.
fn outermost(roads: Vec<f64>, side: f64) -> f64 {
    if side < 0. { js::min_of(roads) } else { js::max_of(roads) }
}
fn edge_road(c: &Course, d: f64, side: f64) -> f64 {
    outermost(road_axes(c, d, false), side)
}
/// `x`에 가장 가까운 선로.
fn nearest_road(roads: Vec<f64>, x: f64) -> f64 {
    roads.into_iter().reduce(|a, b| if js::abs(b - x) < js::abs(a - x) { b } else { a }).unwrap_or(f64::NAN)
}
/// 선로들 사이의 측선까지 보이고 잇는 자리인가. 가산디지털단지 남쪽의 경부선만 살펴보았다.
pub(super) fn yards_between(c: &Course, d: f64) -> bool {
    let from = || c.stations.iter().find(|s| s.stop.code == "P142");
    !WEB_LOOK && c.line.shared && c.line.code.starts_with("K1") && from().is_some_and(|st| (d - st.d) * c.dir > 0.)
}
/// 지도의 한쪽 끝에서만 찾아지는 측선도 잇는 자리인가. 전 구간에서 이런 자리는 여섯인데 광운대, 용산, 오류동의 것은 옆 노선과 다른
/// 모형이 그리므로, 비는 것을 확인한 의정부 남쪽(OSM 455657960)과 가산디지털단지 남쪽만 본다.
fn one_way_yards(c: &Course, d: f64) -> bool {
    let uijeongbu = || {
        let st = c.nearest(d);
        st.stop.code == "110" && (400. ..560.).contains(&((d - st.d) * c.dir))
    };
    yards_between(c, d) || !WEB_LOOK && c.line.shared && c.line.code.starts_with("K1") && uijeongbu()
}
/// 광운대와 석계 사이에서 1호선 옆을 달리는 망우선의 선로(`other_lines::axis`의 번호).
fn mangu_beside(c: &Course, d: f64) -> Option<usize> {
    if WEB_LOOK || !c.line.shared || !c.line.code.starts_with("K1") || !matches!(&*c.nearest(d).stop.code, "119" | "120") {
        return None;
    }
    let mangu = |i: usize| super::other_lines::line_code(c, i) == Some("KfG");
    other_roads(c).find(|(i, [a, z])| mangu(*i) && (*a..=*z).contains(&d)).map(|(i, _)| i)
}
/// 이음이 1호선이 아니라 망우선에 붙으면 그 선로. 광운대의 건넘선(OSM 425371596)이 그렇다.
pub(super) fn onto_mangu(c: &Course, j: &Join) -> Option<usize> {
    /// 붙는 끝은 그 선로 위에 꼭 놓는다.
    const ON: f64 = 0.01;
    if j.between || !j.merges || j.meets == [false; 2] {
        return None;
    }
    let [d, x] = if j.meets[0] { j.points[j.points.len() - 1] } else { j.points[0] };
    mangu_beside(c, d).filter(|i| js::abs(super::other_lines::axis(c, *i, d) - x) < ON)
}
/// 석계에서 망우선을 떠나 1호선 하행으로 가는 가지(OSM 425371618)가 시작하는 망우선의 칸. 뒤의 것이 갈라지는 마디다. 망우선 위의 칸은
/// 그 노선이 그리느라 숨어 있어, 그려진 측선의 끝에서는 이 가지를 찾지 못한다.
const FROM_MANGU: [[f64; 2]; 2] = [[7605.9, -5877.6], [7609.5, -5866.6]];
/// 이음이 `FROM_MANGU`에서 망우선을 떠나면 그 선로. `meets`가 참인 끝이 망우선 위에 있다.
pub(super) fn leaves_mangu(c: &Course, j: &Join) -> Option<usize> {
    const ON: f64 = 0.01;
    if j.between || !j.merges || j.meets[0] == j.meets[1] {
        return None;
    }
    let [d, x] = if j.meets[0] { j.points[0] } else { j.points[j.points.len() - 1] };
    let i = mangu_beside(c, d).filter(|i| js::abs(super::other_lines::axis(c, *i, d) - x) < ON)?;
    let [_, [u, v]] = FROM_MANGU;
    (js::abs(project(c, u, v, d).d - d) < 0.5).then_some(i)
}
/// `row`가 `FROM_MANGU`의 칸이면 갈라지는 마디와 거기서 본선까지의 이음. 망우선 쪽의 끝은 그 선로의 자리와 높이에 놓는다. 지도의
/// 마디는 망우선의 중심선에서 0.26 m 옆이다.
fn from_mangu(c: &Course, map: &YardMap, row: Row, near: f64, roads: &dyn Fn(f64) -> Vec<f64>) -> Option<([f64; 2], Result<Join, &'static str>)> {
    /// 지도의 자리는 0.1 m로 적혀 있다.
    const SAME: f64 = 0.05;
    let [x, z, u, v] = row;
    let [before, node] = FROM_MANGU;
    let at = |p: [f64; 2], q: [f64; 2]| js::abs(p[0] - q[0]) < SAME && js::abs(p[1] - q[1]) < SAME;
    let end = at([x, z], before) && at([u, v], node);
    if !end && !(at([u, v], before) && at([x, z], node)) {
        return None;
    }
    let spot = project(c, node[0], node[1], near);
    let i = mangu_beside(c, spot.d)?;
    let y = spot.y + super::other_lines::rise(c, i, spot.d) - 0.58;
    let found = follow(c, map, row, &Piece { x, z, u, v, y, h: y }, end, false, near, roads);
    let found = found.and_then(|mut join| {
        if !join.merges {
            return Err("본선에 붙지 않음");
        }
        let k = if join.meets[0] { 0 } else { join.points.len() - 1 };
        join.points[k][1] = super::other_lines::axis(c, i, join.points[k][0]);
        Ok(join)
    });
    Some((node, found))
}
/// 두 본선을 잇는 지도의 건넘선을 그리는 자리: 노선과, 지도에서 그 건넘선의 가운데와 두 끝의 마디. 두 본선이 11.6 m보다 가까우면 그 사이의 조각은 모두
/// 어느 한쪽의 여유(5.8 m)에 걸려 숨고, 이음은 그려진 조각에서 시작하므로 거기에는 아무것도 놓이지 않는다. 여기에는
/// `lone_crossover`의 조건에 들지 않지만 따로 살펴본 것만 적는다. 상봉의 서쪽에서 경춘선의 상행과 하행을 잇는 것 하나다.
const CROSSED: [(&str, [f64; 2], [[f64; 2]; 2]); 1] = [("Kf", [9397.5, -3414.2], [[9342.7, -3401.], [9452.4, -3427.4]])];
/// `d`가 그런 자리인가.
fn crossed_at(c: &Course, d: f64) -> bool {
    near_any(c, d, &CROSSED.map(|(line, at, _)| (line, at)))
}
/// 두 건넘선이 두 본선 사이에서 X로 엇갈리는(가위 모양) 자리 가운데 살펴본 것: 노선과, 지도에서 두 건넘선이 만나는 점. 여기서는 두 건넘선이
/// 저마다 `lone_crossover`의 조건에 들고 서로 짝일 때만(`mate_of`) 둘을 함께 그린다. 상록수의 반월 쪽 하나다: 네 끝이 모두 분기기의
/// 마디이고 본선에서 0.2 m 안이며, 다음 분기기까지 40 m, 고가까지 220 m 떨어져 있다.
const SCISSORS: [(&str, [f64; 2]); 1] = [("K4", [-9549.5, 29238.6])];
fn scissors_at(c: &Course, d: f64) -> bool {
    near_any(c, d, &SCISSORS)
}
/// `d`가 적어 둔 자리의 하나에 가까운가. 상봉의 건넘선은 두 끝이 가운데에서 57 m다. 그 서쪽에서 망우선이 하행에 붙는 분기기(OSM 404546098,
/// 87 m)까지 들어가면 망우선을 건넘선으로 안다.
fn near_any(c: &Course, d: f64, sites: &[(&str, [f64; 2])]) -> bool {
    const REACH: f64 = 75.;
    let near = |[x, z]: [f64; 2]| {
        let p = c.frame(d);
        js::hypot(&[p.x - x, p.z - z]) < REACH
    };
    !WEB_LOOK && c.line.shared && sites.iter().any(|(line, at)| c.line.code == *line && near(*at))
}
/// 옆 노선이 이 장면에서도 스스로 그리는 `CROSSED`의 건넘선에 든 조각인가. 이 노선의 여유는 옆 노선의 본선을 모르므로, 두면 두 본선
/// 사이의 조각만 배경의 측선으로 남아 양쪽이 끊기고, 이음은 그려진 조각을 만나 놓이지 않는다. 상봉의 경의중앙선 장면이 그랬다.
pub fn crossed_beside(c: &Course, row: Row) -> bool {
    /// 건넘선의 마디가 두 끝을 이은 곧은 선에서 벗어나는 거리. 상봉에서는 1 m 안이다.
    const OFF: f64 = 1.5;
    /// 가운데에서 이음의 두 끝까지. 마디까지는 57 m이고 이음은 거기서 10 m 더 간다.
    const HALF: f64 = 67.;
    let inside = |[[x, z], [u, v]]: [[f64; 2]; 2]| {
        let long = js::hypot(&[u - x, v - z]);
        let (dx, dz) = ((u - x) / long, (v - z) / long);
        [[row[0], row[1]], [row[2], row[3]]].into_iter().all(|[p, q]| {
            let (run, off) = ((p - x) * dx + (q - z) * dz, (q - z) * dx - (p - x) * dz);
            (-OFF..=long + OFF).contains(&run) && js::abs(off) < OFF
        })
    };
    if WEB_LOOK || !c.line.shared {
        return false;
    }
    let home = c.track.lane.as_ref().map_or(c, |lane| &lane.course);
    CROSSED.iter().filter(|(line, _, ends)| c.line.code != *line && inside(*ends)).any(|(line, [x, z], _)| {
        along(home).iter().filter(|o| o.course.line.code == *line).any(|o| {
            let Some(d) = nearest_on(&o.course, *x, *z) else { return false };
            o.spans.iter().any(|[_, [u, v]]| js::min(*u, *v) < d - HALF && js::max(*u, *v) > d + HALF)
        })
    })
}
/// 두 끝이 모두 본선에 올라타는, `across_mains`의 이음인가. 달리는 선로에서 맞은편 본선으로 간다.
pub fn crosses_mains(j: &Join) -> bool {
    j.between && j.merges && j.meets == [false; 2]
}
/// `a`에서 `z`까지에 그런 건넘선이 있는가.
pub(super) fn mains_crossed(c: &Course, a: f64, z: f64) -> bool {
    (crossed_at(c, a) || crossed_at(c, z)) && joins_between(c, a, z).iter().any(crosses_mains)
}
/// `row`가 달리는 선로의 분기기에서 맞은편 본선 쪽으로 떠나는 칸이면, 거기서 맞은편 본선까지 지도를 따라간 이음. 도중의 조각이 하나라도
/// 그려지면 다른 이음의 몫이므로 놓지 않는다. 전선은 달지 않는다(두정과 신내의 건넘선도 그렇다).
fn across_mains(c: &Course, map: &YardMap, row: Row, near: f64) -> Option<([f64; 2], Result<Join, &'static str>)> {
    let (marked, paired) = (crossed_at(c, near), scissors_at(c, near));
    if !marked && !paired && !plain_line(c, near) {
        return None;
    }
    let walk = walk_across(c, map, row, near, marked)?;
    if !marked && !(if paired { scissors(c, map, &walk) } else { lone_crossover(c, map, &walk, None) }) {
        return None;
    }
    let side = js::sign(gap_at(c, near));
    let points = eased(&walk.nodes, &|_| Some(0.), &|d| Some(gap_at(c, d)))?;
    Some((walk.start, Ok(Join { points, rise: [0.; 2], side, between: true, merges: true, meets: [false; 2], wired: false, decks: vec![] })))
}
/// `walk`가 짝과 X로 엇갈리고, 둘이 저마다 상대만 빼면 홀로 건너는 건넘선인가.
fn scissors(c: &Course, map: &YardMap, walk: &Walk) -> bool {
    mate_of(c, map, walk).is_some_and(|mate| lone_crossover(c, map, walk, Some(&mate)) && lone_crossover(c, map, &mate, Some(walk)))
}
/// 달리는 선로의 분기기에서 맞은편 본선까지 지도를 따라간 길.
struct Walk {
    /// 떠나는 분기기의 마디.
    start: [f64; 2],
    /// 지나는 마디마다 노선의 거리와 옆 자리.
    nodes: Vec<[f64; 2]>,
    legs: Vec<Row>,
}
impl Walk {
    fn ends(&self) -> [[f64; 2]; 2] {
        [self.nodes[0], self.nodes[self.nodes.len() - 1]]
    }
}
/// `walk`와 X로 엇갈리는 건넘선: `walk`가 닿는 데의 맞은편에서 달리는 선로를 떠나, `walk`가 떠난 데의 맞은편에 닿는다. 그런 것이
/// 하나뿐일 때만 낸다.
fn mate_of(c: &Course, map: &YardMap, walk: &Walk) -> Option<Walk> {
    /// 마주 보는 두 분기기의 마디가 노선을 따라 어긋날 수 있는 거리. 지도의 가위 모양에서는 1.5 m 안이다(셈).
    const SQUARE: f64 = 5.;
    let [[from, _], [to, _]] = walk.ends();
    let p = c.frame(to);
    let cells = |q: f64| ((q - 30.) / 250.).floor() as i32..=((q + 30.) / 250.).floor() as i32;
    let rows = cells(p.x).flat_map(|i| cells(p.z).map(move |j| (i, j))).flat_map(|cell| map.rows(cell)).filter(|r| !walk.legs.contains(r));
    let mut found: Vec<Walk> = vec![];
    for other in rows.filter_map(|row| walk_across(c, map, row, to, false)) {
        let [[start, _], [end, _]] = other.ends();
        // 한 조각이 지도에 두 번 있기도 하다.
        if js::abs(start - to) < SQUARE && js::abs(end - from) < SQUARE && !found.iter().any(|w| w.nodes == other.nodes) {
            found.push(other);
        }
    }
    if found.len() == 1 { found.pop() } else { None }
}
/// `row`가 달리는 선로에서 맞은편 본선 쪽으로 떠나는 칸이면, 거기서 맞은편 본선에 닿을 때까지 지도를 따라간다. `marked`(`CROSSED`)가
/// 아니면 두 끝이 모두 분기기의 마디여야 한다.
fn walk_across(c: &Course, map: &YardMap, row: Row, near: f64, marked: bool) -> Option<Walk> {
    /// 지도의 마디가 본선 위인 거리. 상봉에서 지도와 중심선은 0.09 m와 0.23 m 어긋난다.
    const ON: f64 = 0.4;
    /// 첫 칸이 본선에서 멀어지는 거리. 본선을 따라가는 칸은 0.2 m 안에서 오간다.
    const PARTS: f64 = 0.3;
    /// 분기기에서는 곧은 쪽으로 간다.
    const STRAIGHT: f64 = 0.97;
    let hidden = |r: Row| (map.shown)(r).is_none() && (marked || (map.fouls)(r));
    let side = js::sign(gap_at(c, near));
    let spot = |[x, z]: [f64; 2], near: f64| {
        let p = project(c, x, z, near);
        [p.d, p.x]
    };
    let (first, second) = ([row[0], row[1]], [row[2], row[3]]);
    let (start, mut at) = [(first, second), (second, first)].into_iter().find(|(p, q)| {
        let (p, q) = (spot(*p, near), spot(*q, near));
        js::abs(p[1]) < ON && (q[1] - p[1]) * side > PARTS
    })?;
    if !marked && !(forks(map, start) && hidden(row)) {
        return None;
    }
    let (mut from, mut before) = (row, start);
    let mut nodes = vec![spot(start, near), spot(at, near)];
    let mut legs_taken = vec![row];
    loop {
        let [d, x] = nodes[nodes.len() - 1];
        if marked && !crossed_at(c, d) || nodes.len() > 24 {
            return None;
        }
        if js::abs(x - gap_at(c, d)) < ON {
            break;
        }
        let way = |p: [f64; 2], q: [f64; 2]| {
            let long = js::hypot(&[q[0] - p[0], q[1] - p[1]]);
            [(q[0] - p[0]) / long, (q[1] - p[1]) / long]
        };
        let ahead = way(before, at);
        let legs = except(around(map, at[0], at[1]), from).into_iter().filter(|r| hidden(*r)).map(|r| {
            let to = if [r[0], r[1]] == at { [r[2], r[3]] } else { [r[0], r[1]] };
            let [u, v] = way(at, to);
            (u * ahead[0] + v * ahead[1], r, to)
        });
        let (_, next, to) = legs.filter(|leg| leg.0 > STRAIGHT).reduce(|a, b| if b.0 > a.0 { b } else { a })?;
        (from, before, at) = (next, at, to);
        nodes.push(spot(at, d));
        legs_taken.push(next);
    }
    (marked || forks(map, at)).then_some(Walk { start, nodes, legs: legs_taken })
}
/// 지도에서 선로가 갈라지는 마디인가. 본선을 그은 점들의 흔들림을 분기기로 알지 않게 한다.
fn forks(map: &YardMap, [x, z]: [f64; 2]) -> bool {
    let mut legs: Vec<Row> = vec![];
    for r in around(map, x, z) {
        if !legs.contains(&r) {
            legs.push(r);
        }
    }
    legs.len() > 2
}
/// 표에 없는 건넘선도 `lone_crossover`가 저절로 고르는 데인가. 1호선은 창동까지의 경원선만이다. 월계부터는 광운대의 구내와 망우선이
/// 가깝고, 서울역부터는 구내의 모형이 많다. 줄기를 함께 달리는 다른 계통은 줄기가 그리므로 적지 않는다.
fn plain_line(c: &Course, d: f64) -> bool {
    /// 살펴보지 않았거나 확신이 없는 역. 다른 노선과 구내를 나누어 쓰는 데, 따로 만든 모형이 있는 데, 지도와 중심선이 0.35 m 넘게
    /// 어긋난 데다.
    const NOT_YET: [&str; 30] = [
        "K318", "K317", "K316", "K315", "K110", "K111", "K112", "K113", "K114", "K115", "K116", "K117", "K118", "K119", "K120", "K121",
        "K124", "K209", "K210", "K251", "K252", "K253", "K254", "K255", "K256", "K257", "K258", "K267", "K412", "K420",
    ];
    if WEB_LOOK || !c.line.shared {
        return false;
    }
    let code = &*c.nearest(d).stop.code;
    match &*c.line.code {
        "K1" => code.get(..3).and_then(|n| n.parse::<u32>().ok()).is_some_and(|n| n < 117),
        "Kc" | "Kf" | "Kd" | "Ke" | "Kh" => !NOT_YET.contains(&code),
        _ => false,
    }
}
/// `walk`가 땅 위의 두 본선만 있는 데서 홀로 건너는 건넘선인가. 하나라도 어긋나면 그리지 않는다. 가위 모양이면 짝(`mate`)의 조각과 두
/// 끝은 세지 않는다.
fn lone_crossover(c: &Course, map: &YardMap, walk: &Walk, mate: Option<&Walk>) -> bool {
    /// 두 본선의 사이. 좁으면 두 크로싱이 겹치고, 넓으면 그 사이에 기둥이나 배수로가 놓일 수 있다. 위의 값은 추정이다.
    const GAP: [f64; 2] = [3.9, 6.6];
    /// 가장 급한 분기기는 8번이다. 지도의 점이 0.1 m로 적힌 몫을 더했다.
    const STEEP: f64 = 1. / 7.3;
    /// 두 분기기의 텅레일 앞까지 잰 길이.
    const LONG: [f64; 2] = [45., 130.];
    const FLAT: f64 = 0.02;
    /// 승강장의 끝에서 떨어지는 거리. 추정이다.
    const PLATFORM: f64 = 5.;
    /// 본선 위의 다음 분기기까지. 이음은 마디에서 10 m 앞부터 벌어지므로, 이보다 가까우면 두 텅레일이 겹친다.
    const TOES: f64 = 21.;
    /// 다음 분기기가 이 건넘선과 등을 맞대고 바깥의 측선으로 갈라질 때(`turns_away`). 역의 대피선은 지도의 마디보다 곡선의 반(loops.rs
    /// `eased`, 이런 역에서 13 m까지)만큼 앞에서 휘기 시작하지만, 두 텅레일의 끝은 저마다 3 m쯤 안에 있어 겹치지 않는다.
    const BACKS: f64 = 18.;
    /// 이만큼 가까우면 그 본선이고, `ROOM`보다 멀면 건넘선과 상관없는 선로다.
    const SAME: f64 = 0.6;
    const ROOM: f64 = 3.2;
    /// 갈라진 레일이 본선의 레일을 벗어나는 거리(loop_rows.rs `NEAR`)보다 조금 넓다. 두 끝이 한 본선에서 이 안인 조각은 그 본선을 탄다.
    const RIDES: f64 = 1.7;
    let (nodes, legs) = (&walk.nodes, &walk.legs);
    let ends: Vec<[f64; 2]> = [Some(walk), mate].into_iter().flatten().flat_map(Walk::ends).collect();
    let paired = |r: &Row| mate.is_some_and(|m| m.legs.contains(r));
    let last = nodes.len() - 1;
    let way = js::sign(nodes[last][0] - nodes[0][0]);
    let across = |i: usize| if i == 0 { 0. } else if i == last { gap_at(c, nodes[last][0]) } else { nodes[i][1] };
    let gentle = |i: usize| {
        let run = (nodes[i][0] - nodes[i - 1][0]) * way;
        run > 0.5 && js::abs(across(i) - across(i - 1)) <= STEEP * run
    };
    let [first, end] = [js::min(nodes[0][0], nodes[last][0]), js::max(nodes[0][0], nodes[last][0])];
    let (from, to) = (first - 10., end + 10.);
    if !(LONG[0]..=LONG[1]).contains(&(to - from)) || from < 0. || to > c.length || !(1..=last).all(gentle) {
        return false;
    }
    // 두 본선의 사이나 바로 옆에 있는 선로인가.
    let beside = |x: f64, gap: f64| {
        let off = js::min(js::abs(x), js::abs(x - gap));
        off > SAME && (off < ROOM || x * gap > 0. && js::abs(x) < js::abs(gap))
    };
    let clear = |d: f64| {
        let (gap, st) = (gap_at(c, d), c.nearest(d));
        (GAP[0]..=GAP[1]).contains(&js::abs(gap))
            && js::abs(c.beside(d)) < FLAT
            && !c.tunnel(d)
            && !elevated(c, d)
            && !modelled(c, d)
            && (st.absent || js::abs(d - st.d) > super::turnout::platform_reach(c, st, d - st.d) + PLATFORM)
            && !road_axes(c, d, false).into_iter().any(|x| beside(x, gap))
    };
    if !js::through(from, to, 2.).chain([to]).all(clear) {
        return false;
    }
    // 한 본선을 타는 조각 말고는 두 본선 때문에 숨은 것이어야 한다. 다른 모형이 그려서 숨었으면 두 벌이 된다. 맞은편 본선에 붙는 조각은
    // 그 본선을 부본선으로 알아 "대피선 위"로 숨고, 끝이 본선에서 1.9 m인 조각은(야목) 본선의 여유에 걸려 숨는다. 위에서 두 본선 말고는
    // 옆에 선로가 없다고 보았으므로 그 부본선은 맞은편 본선이다. 두 끝이 저마다 다른 본선에 가까운 조각은 타는 것이 아니다(신원, 대성리).
    let near = |x: f64, z: f64| {
        let at = project(c, x, z, (from + to) / 2.);
        [at.x, at.x - gap_at(c, at.d)].map(|x| js::abs(x) < RIDES)
    };
    let rides = |r: &Row| {
        let (p, q) = (near(r[0], r[1]), near(r[2], r[3]));
        p[0] && q[0] || p[1] && q[1]
    };
    if !legs.iter().all(|r| rides(r) || (map.barred)(*r) || (map.ridden)(*r)) {
        return false;
    }
    // 공항철도의 건넘선은 계양, 검암, 영종에서 표로 그린다(tunnel_links.rs `AREX`).
    if open_links(c).iter().any(|link| link.low < to && link.high > from) {
        return false;
    }
    // 앱이 그리든 숨기든, 지도에 다른 선로가 끼어들면 가위 모양이거나 구내의 목이다.
    let middle = c.frame((from + to) / 2.);
    let reach = to - from;
    let cells = |q: f64| ((q - reach) / 250.).floor() as i32..=((q + reach) / 250.).floor() as i32;
    let mut others = cells(middle.x).flat_map(|i| cells(middle.z).map(move |j| (i, j))).flat_map(|cell| map.rows(cell)).filter(|r| !legs.contains(r) && !paired(r));
    !others.any(|[x, z, u, v]| {
        [[x, z], [(x + u) / 2., (z + v) / 2.], [u, v]].into_iter().enumerate().any(|(k, p)| {
            if js::hypot(&[p[0] - middle.x, p[1] - middle.z]) > reach {
                return false;
            }
            let at = project(c, p[0], p[1], (from + to) / 2.);
            let gap = gap_at(c, at.d);
            // 두 본선에 난 다른 분기기. 건넘선 자신과 짝의 두 끝은 뺀다.
            let toe = || {
                let own = ends.iter().any(|n| js::abs(n[0] - at.d) < 0.5 && js::abs(n[1] - at.x) < 0.5);
                let near = |room: f64| (first - room..end + room).contains(&at.d);
                let on_main = js::min(js::abs(at.x), js::abs(at.x - gap)) < 2. * SAME;
                if k == 1 || own || !on_main || !near(TOES) || !forks(map, p) {
                    return false;
                }
                near(BACKS) || !turns_away(c, map, p, &at, if at.d < first { -1. } else { 1. })
            };
            (from..to).contains(&at.d) && beside(at.x, gap) || toe()
        })
    })
}
/// 본선 위의 마디 `p`에서 갈라지는 선로가 모두 `away` 쪽으로 가면서 두 본선의 바깥으로 벌어지는가. 반대쪽으로 되돌아오거나 두 본선의
/// 사이로 드는 칸이 하나라도 있으면(다른 건넘선의 끝) 아니다.
fn turns_away(c: &Course, map: &YardMap, p: [f64; 2], at: &Spot, away: f64) -> bool {
    /// 본선을 따라가는 칸은 이 안에서 오간다. `across_mains`의 `PARTS`와 같다.
    const PARTS: f64 = 0.3;
    let gap = gap_at(c, at.d);
    let opposite = js::abs(at.x - gap) < js::abs(at.x);
    let out = if opposite { js::sign(gap) } else { -js::sign(gap) };
    let legs = around(map, p[0], p[1]).into_iter().map(|r| {
        let to = if [r[0], r[1]] == p { [r[2], r[3]] } else { [r[0], r[1]] };
        let q = project(c, to[0], to[1], at.d);
        [(q.d - at.d) * away, (q.x - if opposite { gap_at(c, q.d) } else { 0. }) * out]
    });
    let mut parts = legs.filter(|[_, x]| js::abs(*x) > PARTS).peekable();
    parts.peek().is_some() && parts.all(|[run, x]| run > 0. && x > 0.)
}
/// 이음이 붙는 선로. 수원의 두 이음은 바깥 선로가 아니라 급행의 선로에서 갈라진다.
fn own_road(c: &Course, j: &Join, d: f64) -> f64 {
    if let Some(i) = onto_mangu(c, j) {
        return super::other_lines::axis(c, i, d);
    }
    if crosses_mains(j) {
        return 0.;
    }
    if j.between {
        /// 텅레일에서 곡선이 선로를 이만큼 넘을 수 있다.
        const OVER: f64 = 0.3;
        let (x, roads) = (join_offset(j, d), road_axes(c, d, false));
        let behind: Vec<f64> = roads.iter().copied().filter(|r| (x - r) * j.side > -OVER).collect();
        return nearest_road(if behind.is_empty() { roads } else { behind }, x);
    }
    suwon_mains::road(c, j, d).unwrap_or_else(|| edge_road(c, d, j.side))
}
fn around(map: &YardMap, x: f64, z: f64) -> Vec<Row> {
    let cells = |q: f64| ((q - 10.) / 250.).floor() as i32..=((q + 10.) / 250.).floor() as i32;
    let mut out = vec![];
    for i in cells(x) {
        for j in cells(z) {
            out.extend(map.rows((i, j)).filter(|r| r[0] == x && r[1] == z || r[2] == x && r[3] == z));
        }
    }
    out
}
// The other pieces at a node. A piece can be in the map twice.
fn except(mut list: Vec<Row>, row: Row) -> Vec<Row> {
    if let Some(at) = list.iter().position(|r| *r == row) {
        list.remove(at);
    }
    list
}
pub struct Spot {
    pub d: f64,
    pub x: f64,
    pub y: f64,
}
pub fn project(c: &Course, x: f64, z: f64, mut d: f64) -> Spot {
    for _ in 0..5 {
        let p = c.frame(d);
        d += (x - p.x) * p.dx + (z - p.z) * p.dz;
    }
    let p = c.frame(d);
    Spot { d, x: p.flat((z - p.z) * p.dx - (x - p.x) * p.dz) * c.layout_sign(d), y: p.y }
}

/// Joins which leave the drawn sidings in one 250 m tile.
pub fn yard_joins(c: &Course, map: &YardMap, i: i32, j: i32, near: f64) -> Vec<Join> {
    loose_ends(c, map, i, j, near).into_iter().filter_map(|(_, join)| join.ok()).collect()
}
/// `x`에서 17 m 안에 달리는 선로가 있는가. 거의 언제나 앞의 두 선로이므로, 찾으면 나머지는 재지 않는다.
fn by_a_road(c: &Course, d: f64, x: f64) -> bool {
    let far = |axis: f64| (axis - x).abs() > 17.;
    any_axis(c, d, |axis| !far(axis))
}
/// 그려진 측선이 지도에서는 이어지는데 멈추는 끝마다, 본선에 붙이는 `Join`이나 붙이지 못한 까닭.
pub fn loose_ends(c: &Course, map: &YardMap, i: i32, j: i32, near: f64) -> Vec<([f64; 2], Result<Join, &'static str>)> {
    let roads = |d: f64| road_axes(c, d, false);
    let mut out = vec![];
    for row in map.rows((i, j)) {
        let mid = project(c, (row[0] + row[2]) / 2., (row[1] + row[3]) / 2., near);
        if mid.d < 0. || mid.d > c.length || !by_a_road(c, mid.d, mid.x) {
            continue;
        }
        let Some(piece) = (map.shown)(row) else {
            out.extend(from_mangu(c, map, row, mid.d, &roads));
            out.extend(across_mains(c, map, row, mid.d));
            continue;
        };
        for end in [false, true] {
            let (x, z) = if end { (piece.u, piece.v) } else { (piece.x, piece.z) };
            let node = map_node(c, row, &piece, end);
            let others = except(around(map, node[0], node[1]), row);
            if others.is_empty() {
                continue;
            }
            let ends = !others.iter().any(|r| (map.shown)(*r).is_some()) || leads_on(c, map, row, node, &others, mid.d);
            if ends || branches_off(c, map, row, node, &others, mid.d) {
                out.push(([x, z], follow(c, map, row, &piece, end, false, mid.d, &roads)));
            }
            if ends {
                // 평택 북쪽의 상행 대피선은 측선이 이어지는 마디에서 뒤쪽으로 갈라져 본선에 붙는다.
                if let Ok(join) = follow(c, map, row, &piece, end, true, mid.d, &roads) {
                    out.push(([x, z], Ok(join)));
                }
            }
        }
    }
    out
}
/// 그린 조각의 한쪽 끝에서 이웃을 찾을 지도의 마디. 대피선의 조각은 끝을 열차의 자리로 옮겨 그리므로(wide_yards.rs
/// `onto_refuge_road`), 그린 자리로는 이웃을 찾지 못해 본선으로 가는 이음이 빠진다. 넓은 구내에 맞추어 옮긴 끝은 그린 자리를 쓴다.
fn map_node(c: &Course, row: Row, piece: &Piece, end: bool) -> [f64; 2] {
    /// 땅의 선형과 이 선형에서 따로 셈한 같은 자리의 차이.
    const SAME: f64 = 0.05;
    let of = |[x, z, u, v]: Row| if end { [u, v] } else { [x, z] };
    let (drawn, node) = (of([piece.x, piece.z, piece.u, piece.v]), of(row));
    if WEB_LOOK || drawn == node {
        return drawn;
    }
    let moved = of(onto_refuge_road(c, row));
    if js::hypot(&[moved[0] - drawn[0], moved[1] - drawn[1]]) < SAME { node } else { drawn }
}
/// 두 측선이 모여 대피선이 되는 분기기에서, 앞으로 가는 조각만 가려졌는가. 그려진 측선끼리는 이어지지만 대피선은 거기서 끊긴다.
/// 서동탄의 장면에서 병점 남쪽의 174 m 마디가 그렇다. 모이는 측선 가운데 하나만 참이다.
fn leads_on(c: &Course, map: &YardMap, row: Row, at: [f64; 2], others: &[Row], near: f64) -> bool {
    let node = project(c, at[0], at[1], near);
    if WEB_LOOK || near_refuge(c, node.d, node.x).is_none() {
        return false;
    }
    let way = |r: &Row| {
        let [x, z] = if [r[0], r[1]] == at { [r[2], r[3]] } else { [r[0], r[1]] };
        js::sign(project(c, x, z, node.d).d - node.d)
    };
    let back = way(&row);
    let (shown, hidden): (Vec<&Row>, Vec<&Row>) = others.iter().partition(|r| (map.shown)(**r).is_some());
    // 전선이 있는 측선에서 잇는다.
    let rank = |r: &Row| (!wire_fed(*r), *r);
    shown.iter().all(|r| way(r) == back && rank(&row) <= rank(r)) && hidden.iter().any(|r| way(r) == -back && (map.fouls)(**r))
}
/// 서울역부터 구로까지는 구내의 모형들이 본선 옆의 선로를 저마다 그린다. 거기의 빈 가지는 살펴보지 않았다.
const OWN_YARDS: [&str; 9] = ["133", "134", "135", "136", "137", "138", "139", "140", "141"];
/// 그려진 측선에서 본선으로 가는 가지만 가려진 분기기인가. 곧은 쪽이나 옆에서 모이는 측선이 보여 끝으로 세지 않으면 가지가 통째로
/// 빈다(인천 OSM 231020831, 의왕 493442100). 한 마디로 모이는 측선 가운데 하나만 참이다. 줄기의 선로 위에 놓인 조각과 다른
/// 모형이 그리는 조각은 여기서 시작하면 두 벌이 되므로 뺀다.
fn branches_off(c: &Course, map: &YardMap, row: Row, at: [f64; 2], others: &[Row], near: f64) -> bool {
    /// 분기기에서 갈라진 레일이 상대 선로의 레일을 벗어나는 거리(loop_rows.rs `NEAR`).
    const RIDES: f64 = 1.65;
    let line_one = c.line.shared && c.line.code.starts_with("K1");
    let node = project(c, at[0], at[1], near);
    if WEB_LOOK || !line_one || OWN_YARDS.contains(&&*c.nearest(node.d).stop.code) || !side_way(row) {
        return false;
    }
    let way = |r: &Row| {
        let [x, z] = if [r[0], r[1]] == at { [r[2], r[3]] } else { [r[0], r[1]] };
        js::sign(project(c, x, z, node.d).d - node.d)
    };
    let ahead = -way(&row);
    // 전선이 있는 측선에서 잇는다.
    let rank = |r: &Row| (!wire_fed(*r), *r);
    let first = || others.iter().filter(|r| way(r) != ahead && side_way(**r) && (map.shown)(**r).is_some()).all(|r| rank(&row) <= rank(r));
    let ridden = |r: &Row| {
        let mid = project(c, (r[0] + r[2]) / 2., (r[1] + r[3]) / 2., node.d);
        js::abs(nearest_road(road_axes(c, mid.d, false), mid.x) - mid.x) < RIDES
    };
    others.iter().any(|r| way(r) == ahead && (map.barred)(*r) && !ridden(r)) && first()
}
/// 본선에 막힌 조각의 끝을 본선 쪽의 선로가 넘겨받는지. 넘겨받지 않으면 측선이 거기서 끝난다.
/// 이 노선에서 먼 끝과 따로 만든 구내는 가리지 못하므로 넘겨받는 것으로 본다.
pub fn led_on(c: &Course, map: &YardMap, row: [f64; 4], end: bool, roads: &dyn Fn(f64) -> Vec<f64>) -> bool {
    let Some(piece) = (map.shown)(row) else { return true };
    let (x, z) = if end { (row[2], row[3]) } else { (row[0], row[1]) };
    if suwon_mains::meets(x, z) || meets_north_mains(x, z) {
        return true;
    }
    let Some([d, own]) = on_course(c, x, z) else { return true };
    if !roads(d).into_iter().any(|q| (q - own).abs() <= 17.) {
        return true;
    }
    match follow(c, map, row, &piece, end, false, d, roads) {
        Ok(join) => join.wired,
        Err(why) => why == "반대쪽 끝에서 이음" || why.starts_with("따로 만든 구내"),
    }
}
/// 노선을 따라 60 m마다의 거리와 자리.
struct Marks(Vec<[f64; 3]>);
fn marks(c: &Course) -> &[[f64; 3]] {
    let make = |d: f64| {
        let p = c.frame(d);
        [d, p.x, p.z]
    };
    &c.memo.peek(|| Marks(js::through(0., c.length, 60.).map(make).collect())).0
}
/// 지도의 한 점에서 노선의 거리와 옆으로 떨어진 거리. 노선에서 멀면 없다.
pub(super) fn on_course(c: &Course, x: f64, z: f64) -> Option<[f64; 2]> {
    let (away, near) = nearest(marks(c).iter(), |m| [m[1] - x, m[2] - z])?;
    (away <= 80.).then(|| beside(c, x, z, near[0]))
}
/// 노선의 거리가 `near`에 가까운 점의 거리와 옆으로 떨어진 거리.
pub(super) fn beside(c: &Course, x: f64, z: f64, near: f64) -> [f64; 2] {
    let spot = project(c, x, z, near);
    [spot.d, spot.x]
}
/// 급행을 먼저 보내는 완행이 드나드는 대피선이면, 본선으로 가는 이음의 마디를 그 열차가 달리는 자리로 바꾼 것. 지도의 마디와
/// 16 m 텅레일로 이으면 첨단에서 열차가 레일에서 0.4~0.8 m 벗어난다. 첨단도 장내신호기가 재는 자리(`held_ends`)가 된다.
fn onto_refuge(c: &Course, points: &[[f64; 2]], side: f64, heading: f64, roads: &dyn Fn(f64) -> Vec<f64>) -> Option<Vec<[f64; 2]>> {
    /// 이보다 가까운 마디가 이어지는 데부터 같은 선로로 본다.
    const CLOSE: f64 = 0.6;
    /// 마디를 노선의 거리로 고르게 놓는다. 한 대피선으로 모이는 두 이음이 같은 마디를 지나야 `own_part`가 하나만 그린다.
    const STEP: f64 = 4.;
    let ([blade, _], nodes) = points.split_last()?;
    let (st, up) = (c.nearest(*blade), side > 0.);
    if WEB_LOOK || (blade - st.d) * heading <= 0. || beside_view(c, *blade).is_some() {
        return None;
    }
    let [toe, _] = held_ends(c, st, heading, up, 1.7)?;
    let off = |p: &[f64; 2]| held_road(c, p[0], up).map_or(f64::INFINITY, |x| p[1] - x);
    let first = nodes.len() - nodes.iter().rev().take_while(|p| js::abs(off(p)) < CLOSE).count();
    let start = nodes.get(first)?;
    let mut out = nodes[..=first].to_vec();
    let mut n = js::ceil((start[0] * heading + STEP / 2.) / STEP);
    while (toe * heading - n * STEP) > STEP / 2. {
        let d = n * STEP * heading;
        out.push([d, held_road(c, d, up)?]);
        n += 1.;
    }
    out.push([toe, outermost(roads(toe), side)]);
    Some(out)
}
const STEP_UP: &str = "본선과 높이가 다름";
/// 본선과 이만큼까지 높이가 다른 끝은 비탈을 따지지 않고 잇는다.
const FLUSH: f64 = 1.6;
/// `trace`가 찾은 길. `FLUSH`보다 높이가 다른 끝은 레일이 측선의
/// 비탈 안에서 이어질 때만 잇는다. 고가의 밑이나 위를 지나는 측선은 잇지 않는다.
#[allow(clippy::too_many_arguments)]
fn follow(c: &Course, map: &YardMap, row: Row, piece: &Piece, end: bool, turned: bool, near: f64, roads: &dyn Fn(f64) -> Vec<f64>) -> Result<Join, &'static str> {
    /// 이만큼 다르면 한 선로가 다른 선로의 위를 건넌다(clearance.rs `HEADROOM`).
    const OVER: f64 = 5.;
    let (x, z, level) = if end { (piece.u, piece.v, piece.h) } else { (piece.x, piece.z, piece.y) };
    let lift = js::abs(level + 0.58 - project(c, x, z, near).y);
    // 다른 노선에서는 이 길로 이어질 자리를 살펴보지 않아 1호선에만 둔다.
    let most = if WEB_LOOK || !c.line.shared || !c.line.code.starts_with("K1") { FLUSH } else { OVER };
    if lift > most {
        return Err(STEP_UP);
    }
    let found = trace(c, map, row, piece, end, turned, near, roads);
    // 전선이 끝나는지는 까닭으로 가리므로(`led_on`), 높이가 다른 끝의 다른 까닭은 전과 같이 높이로 적는다.
    found.map_err(|why| if lift <= FLUSH || why.starts_with("반대쪽 끝에서") { why } else { STEP_UP })
}
/// 두 끝 사이에서 레일의 비탈이 배경 측선의 한도(`SidetrackLevels`의 8 %)를 넘지 않는가.
fn gentle([first, last]: [f64; 2], rail: &dyn Fn(f64) -> f64) -> bool {
    const STEEP: f64 = 0.08;
    let steps = js::max(1., js::ceil((last - first) / 2.));
    let step = (last - first) / steps;
    js::through(1., steps, 1.).all(|k| js::abs(rail(first + step * k) - rail(first + step * (k - 1.))) <= STEEP * step)
}
/// 본선이 지도보다 이음 쪽으로 치우친 자리에서 이음의 마디 `[d, x]`를 그만큼 바깥으로 옮긴 옆 자리. `road`는 이음의 `side` 반대쪽에 있는
/// 본선이다. 본선은 곧은 선과 원으로 맞춘 중심선을 따르고 이음은 지도의 마디를 지나므로, 중심선이 지도에서 벗어난 데서는 둘이 다가간다.
/// 천안의 상행은 지도보다 2.0 m 바깥이라 4.5 m 옆의 측선(OSM 624255511)과 2.5 m로 70 m를 달렸다. 지도의 두 선로가 본디 가까운
/// 자리는 옮기지 않는다.
fn off_leaning_road(c: &Course, map: &YardMap, [d, x]: [f64; 2], road: f64, side: f64) -> f64 {
    /// 측선이 그려지기 시작하는 거리(seoul_land.rs `runs_beside`). 여기까지만 벌리므로 두 끝은 측선에 이어진 채 남는다.
    const CONTACT: f64 = 3.55;
    /// 중심선의 보통 오차는 두고, 이만큼부터 모두 되돌린다.
    const LEAN: [f64; 2] = [0.2, 0.4];
    /// 지도의 같은 본선으로 볼 거리.
    const SAME: f64 = 2.5;
    const REACH: f64 = 40.;
    let gap = (x - road) * side;
    if gap >= CONTACT {
        return x;
    }
    let p = c.place(d, x * c.layout_sign(d), 0.);
    let cells = |q: f64| ((q - REACH) / 250.).floor() as i32..=((q + REACH) / 250.).floor() as i32;
    let rows = cells(p.x).flat_map(|i| cells(p.z).map(move |j| (i, j))).flat_map(|cell| map.rows(cell));
    let rows = rows.filter(|r| js::hypot(&[(r[0] + r[2]) / 2. - p.x, (r[1] + r[3]) / 2. - p.z]) < REACH);
    // 이 단면을 지나는 지도의 선로.
    let across = rows.filter_map(|r| {
        let (a, b) = (project(c, r[0], r[1], d), project(c, r[2], r[3], d));
        ((a.d <= d) != (b.d <= d)).then(|| (r, mix(a.x, b.x, (d - a.d) / (b.d - a.d))))
    });
    let (mut main, mut next) = (f64::NAN, f64::INFINITY);
    for (r, q) in across {
        let out = (q - x) * side;
        if out > 0.5 {
            next = js::min(next, out);
        } else if out < -1.7 && js::abs(q - road) < SAME && !side_way(r) && (main.is_nan() || js::abs(q - road) < js::abs(main - road)) {
            main = q;
        }
    }
    if main.is_nan() {
        return x;
    }
    let lean = (road - main) * side;
    // 바깥의 다음 선로에도 그보다 다가가지 않는다.
    let by = js::min(js::min(lean * smoothstep(LEAN[0], LEAN[1], lean), CONTACT - gap), next - CONTACT);
    x + side * js::max(by, 0.)
}
/// 조각의 한쪽 끝에서 지도를 따라, 본선에 붙는 자리나 다시 그려지는 자리까지 간다. `turned`면 그 끝에서 뒤로 갈라져
/// 완행의 대피선으로 본선에 붙는 길만 찾는다.
#[allow(clippy::too_many_arguments)]
fn trace(c: &Course, map: &YardMap, row: Row, piece: &Piece, end: bool, turned: bool, near: f64, roads: &dyn Fn(f64) -> Vec<f64>) -> Result<Join, &'static str> {
    let (x, z, level) = if end { (piece.u, piece.v, piece.h) } else { (piece.x, piece.z, piece.y) };
    let start = project(c, x, z, near);
    if modelled(c, start.d) {
        return Err("따로 만든 구내");
    }
    let here = roads(start.d);
    let first = here.iter().copied().fold(here[0], |p, q| if (q - start.x).abs() < (p - start.x).abs() { q } else { p });
    let side = js::sign(start.x - first);
    let back = if end { project(c, piece.x, piece.z, near) } else { project(c, piece.u, piece.v, near) };
    let heading = js::sign(start.d - back.d) * if turned { -1. } else { 1. };
    /// 선로들 사이에서는 두 선로의 열차가 닿지 않을 만큼 떨어진 끝만 잇는다. 더 가까이에서 시작하는 측선(두정)은 줄기가 그 분기기를
    /// 그려, 이으면 두 벌이 된다.
    const CLEAR: f64 = 3.5;
    let between = here.iter().any(|q| (q - first) * side > 0.5);
    let joins_there = || !turned && yards_between(c, start.d) && side_way(row) && js::abs(start.x - first) > CLEAR;
    if side == 0. || heading == 0. || between && !joins_there() {
        return Err("본선 사이");
    }
    // A siding outside of every road is joined at the edge, one between them to the nearest.
    let road_by = |d: f64, x: f64| if between { nearest_road(roads(d), x) } else { outermost(roads(d), side) };
    let outside = |d: f64, x: f64| {
        let off = x - road_by(d, x);
        if between { js::abs(off) } else { off * side }
    };
    // 측선에서 망우선으로 가는 건넘선은 1호선까지 오지 않는다. 지도에서 두 선로가 만나는 분기기의 마디면 망우선의 자리를 낸다.
    let mangu = |d: f64| mangu_beside(c, d).filter(|i| js::abs(super::other_lines::rise(c, *i, d)) < LEVEL).map(|i| super::other_lines::axis(c, i, d));
    let crossing = !between && !side_way(row) && mangu(start.d).is_some_and(|x| js::abs(start.x - x) > 1.7);
    let lands = |r: Row, to: [f64; 2], p: &Spot| {
        let x = mangu(p.d).filter(|x| crossing && js::abs(p.x - x) < 1.)?;
        let rest: Vec<Row> = around(map, to[0], to[1]).into_iter().filter(|q| *q != r).collect();
        rest.iter().any(|q| *q != rest[0]).then_some(x)
    };
    // 선로들 사이에서는 처음에 가까운 선로가 아니라 맞은편 선로에 붙기도 한다.
    let mut facing = side;
    let (mut points, mut decks) = (vec![[start.d, start.x]], vec![]);
    let (mut from, mut at, mut rise, mut merges, mut done) = (row, map_node(c, row, piece, end), 0., false, false);
    let mut wired = WEB_LOOK || wire_fed(row);
    // 지나온 조각과, 저마다 들어선 마디.
    let mut legs: Vec<(Row, [f64; 2])> = vec![];
    for _ in 0..24 {
        if done {
            break;
        }
        let [d0, x0] = points[points.len() - 1];
        let last = d0;
        let next = except(around(map, at[0], at[1]), from)
            .into_iter()
            .filter(|r| (map.fouls)(*r))
            .map(|r| {
                let to = if r[0] == at[0] && r[1] == at[1] { [r[2], r[3]] } else { [r[0], r[1]] };
                (r, to, project(c, to[0], to[1], last))
            })
            .filter(|(_, _, p)| (p.d - last) * heading > 0.5);
        // At a switch take the leg towards the running road.
        let off = |p: &Spot| outside(p.d, p.x);
        let next = next.reduce(|a, b| if off(&b.2) < off(&a.2) { b } else { a });
        if modelled(c, last) {
            return Err("따로 만든 구내에 듦");
        }
        let Some((r, to, p)) = next else {
            return Err(if points.len() == 1 { "다음 조각을 다른 까닭으로 숨김" } else { "따라가다 끊김" });
        };
        if !WEB_LOOK && span_of(r).is_some() {
            decks.push([js::min(d0, p.d), js::max(d0, p.d)]);
        }
        // Beside a platform the running road itself can swing out to meet it.
        let steps = ((p.d - d0).abs() / 2.).ceil();
        let across = |d: f64| x0 + (p.x - x0) * (d - d0) / (p.d - d0);
        let meet = js::through(1., steps, 1.)
            .find(|k| outside(d0 + (p.d - d0) * k / steps, x0 + (p.x - x0) * k / steps) < 1.7)
            .map(|k| d0 + (p.d - d0) * k / steps)
            // 붙을 본선이 텅레일의 끝까지 이어져야 한다. 남영 북쪽의 경부 본선처럼 그 앞에서 배경 선로로 넘어가면, 이음이
            // 14 m 옆의 완행을 본선으로 알고 비스듬히 가로질렀다. 그런 측선은 다시 그려지는 칸까지 지도를 따라간다.
            .filter(|meet| {
                let own = road_by(*meet, across(*meet));
                js::abs(road_by(meet + 16. * heading, own) - own) < if between { 2. } else { 6. }
            });
        if let Some(meet) = meet {
            // The last metre and a half closes at the angle of a turnout.
            let blade = meet + 16. * heading;
            if modelled(c, blade) {
                return Err("따로 만든 구내에 듦");
            }
            let own = road_by(meet, across(meet));
            if between {
                facing = if across(meet) < own { -1. } else { 1. };
            }
            points.push([blade, road_by(blade, own)]);
            merges = true;
            done = true;
        } else if let Some(x) = lands(r, to, &p) {
            points.push([p.d, x]);
            merges = true;
            done = true;
        } else {
            points.push([p.d, p.x]);
            let again = except(around(map, to[0], to[1]), r).into_iter().find_map(|q| Some((q, (map.shown)(q)?)));
            if let Some((q, again)) = again {
                wired &= WEB_LOOK || wire_fed(q);
                rise = (if q[0] == to[0] && q[1] == to[1] { again.y } else { again.h }) + 0.58 - p.y;
                done = true;
            }
        }
        legs.push((r, at));
        from = r;
        at = to;
    }
    if !done {
        return Err("너무 김");
    }
    // 대피선의 측선은 열차가 달리는 자리에 옮겨 그리므로(wide_yards.rs `onto_refuge_road`), 거기에 이어지는 마디도 그 자리다.
    let on_map = points.len() - usize::from(merges);
    for p in points[..on_map].iter_mut().filter(|_| !WEB_LOOK) {
        p[1] = near_refuge(c, p[0], p[1]).unwrap_or(p[1]);
    }
    // 두 끝이 모두 측선에 이어지는 이음만 본다. 본선에 붙는 이음은 분기기라 가까운 것이 맞다.
    if !WEB_LOOK && !merges && !between && c.line.shared && c.line.code.starts_with("K1") {
        let last = points.len() - 1;
        for p in points[..last].iter_mut().skip(1).filter(|p| near_refuge(c, p[0], p[1]).is_none()) {
            p[1] = off_leaning_road(c, map, *p, road_by(p[0], p[1]), side);
        }
    }
    match (merges && !between).then(|| onto_refuge(c, &points, side, heading, roads)).flatten() {
        Some(refuge) => points = refuge,
        None if turned => return Err("대피선이 아님"),
        None => {}
    }
    let lift = level + 0.58 - start.y;
    if heading < 0. {
        points.reverse();
    }
    let meets = if heading < 0. { [!merges, true] } else { [true, !merges] };
    let join = Join { points, rise: if heading < 0. { [rise, lift] } else { [lift, rise] }, side: facing, between, merges, meets, wired, decks };
    if js::abs(lift) > FLUSH && !WEB_LOOK && !gentle(span(&join), &|d| c.frame(d).y + rise_at(c, &join, d)) {
        return Err(STEP_UP);
    }
    // 먼 끝에서 거꾸로 걸어도 이 조각들을 지나는가. 도중의 분기기에서 본선에 더 가까운 가지로 가면 이 가지는 여기서만 찾는다
    // (금천구청 OSM 315014327, 의왕 476901609). 먼 끝의 분기기에서 벌써 다른 가지로 가기도 한다(의정부 OSM 455657960). 함께 지나는
    // 마디까지는 `own_part`가 하나만 그린다.
    let found_from_there = || {
        (1..=legs.len()).rev().all(|k| {
            let (before, node) = (legs[k - 1].0, legs.get(k).map_or(at, |leg| leg.1));
            let here = project(c, node[0], node[1], start.d).d;
            let left = |q: &Row| legs.get(k).is_none_or(|leg| leg.0 != *q) && (map.fouls)(*q);
            let back = around(map, node[0], node[1]).into_iter().filter(left).filter_map(|q| {
                let [x, z] = if [q[0], q[1]] == node { [q[2], q[3]] } else { [q[0], q[1]] };
                let p = project(c, x, z, here);
                ((here - p.d) * heading > 0.5).then(|| (q, outside(p.d, p.x)))
            });
            back.reduce(|a, b| if b.1 < a.1 { b } else { a }).is_some_and(|(q, _)| q == before)
        })
    };
    // 다른 모형이 그리는 가지까지 잇지 않게, 살펴본 구간에서 본선의 여유에 걸린 측선만 본다.
    let only_here = || one_way_yards(c, start.d) && side_way(row) && legs.first().is_some_and(|(r, _)| (map.barred)(*r)) && !found_from_there();
    // Two ends of the same stretch find each other. Keep the first.
    if !merges && heading < 0. && !only_here() {
        return Err(if wired { "반대쪽 끝에서 이음" } else { "반대쪽 끝에서 전선 없이 이음" });
    }
    Ok(join)
}

/// Offset of a join at d, on a smooth curve through the mapped points.
pub fn join_offset(join: &Join, d: f64) -> f64 {
    let p = &join.points;
    let n = p.len();
    if d <= p[0][0] {
        return p[0][1];
    }
    if d >= p[n - 1][0] {
        return p[n - 1][1];
    }
    let mut j = 1;
    while p[j][0] < d {
        j += 1;
    }
    let ([a, x], [z, y]) = (p[j - 1], p[j]);
    let slope = |i: usize| (p[i][1] - p[i - 1][1]) / (p[i][0] - p[i - 1][0]);
    let tangent = |i: usize| {
        if i == 0 {
            slope(1)
        } else if i == n - 1 {
            slope(n - 1)
        } else {
            (slope(i) + slope(i + 1)) / 2.
        }
    };
    let u = (d - a) / (z - a);
    let v = 1. - u;
    x + (y - x) * u * u * (3. - 2. * u) + (z - a) * u * v * (v * tangent(j - 1) - u * tangent(j))
}
fn span(j: &Join) -> [f64; 2] {
    [j.points[0][0], j.points[j.points.len() - 1][0]]
}
/// `all`의 `k`번째 이음이 스스로 그리는 구간. 이음은 측선의 끝마다 본선까지 따로 찾으므로, 지도에서 한 선로로 모인 측선들은
/// 그 마디부터 같은 길을 저마다 지난다. 모두 그리면 앞의 꺾임에 따라 곡선이 0.2 m까지 달라 레일이 두 벌이 된다(천안 북쪽의
/// OSM 624334406). 모인 뒤는 전선이 있는 것, 그다음 긴 것 하나만 그린다.
pub fn own_part(all: &[Join], k: usize) -> [f64; 2] {
    /// 같은 마디로 볼 거리.
    const SAME: f64 = 0.05;
    let join = &all[k];
    let rank = |j: &Join| (j.wired, span(j)[1] - span(j)[0], span(j)[0]);
    let same = |p: &[f64; 2], q: &[f64; 2]| js::abs(p[0] - q[0]) < SAME && js::abs(p[1] - q[1]) < SAME;
    let [mut from, mut to] = span(join);
    for o in all.iter().filter(|o| o.side == join.side && rank(o) > rank(join)) {
        let (p, q) = (&join.points, &o.points);
        let head = p.iter().zip(q).take_while(|(a, b)| same(a, b)).count();
        let tail = p.iter().rev().zip(q.iter().rev()).take_while(|(a, b)| same(a, b)).count();
        // 마디 하나만 같으면 거기서 만날 뿐이고, 함께 지나는 구간은 없다.
        if head > 1 {
            from = js::max(from, p[head - 1][0]);
        }
        if tail > 1 {
            to = js::min(to, p[p.len() - tail][0]);
        }
    }
    [from, to]
}

// Where the 2 km from reach on comes closest to the middle of a tile. The
// answers must not depend on which section asks first.
fn closest(c: &Course, i: i32, j: i32, reach: i32) -> f64 {
    let (mut best, mut at) = (f64::INFINITY, 0.);
    for n in 0..=33 {
        let d = js::min(c.length, reach as f64 * 2000. + n as f64 * 60.);
        let p = c.frame(d);
        let (dx, dz) = (p.x - i as f64 * 250. - 125., p.z - j as f64 * 250. - 125.);
        let r = dx * dx + dz * dz;
        if r < best {
            best = r;
            at = d;
        }
    }
    at
}
/// The course by its length, and the tile.
type Tile = (u64, i32, i32, i32);
/// 한 땅에서 찾은 이음들. 줄기와 옆 노선의 선형은 여러 장면이 함께 쓰는데, 숨기는 측선은 장면마다 다르다. 앞 장면의 이음이
/// 남으면 레일이 두 벌이 되거나 빈다. 땅을 쥐고 있으므로 다른 땅이 같은 주소에 놓이지 않는다.
#[derive(Default)]
struct Found {
    land: Option<Arc<VergeLand>>,
    tiles: Arc<TileWork>,
}
impl Found {
    fn on(&self, land: &Arc<VergeLand>) -> bool {
        self.land.as_ref().is_some_and(|l| Arc::ptr_eq(l, land))
    }
}
#[derive(Default)]
struct Tiles(Mutex<Found>);
impl Tiles {
    fn for_land(&self, land: &Arc<VergeLand>) -> Arc<TileWork> {
        let mut found = self.0.lock().unwrap();
        if !found.on(land) {
            *found = Found { land: Some(land.clone()), tiles: Arc::default() };
        }
        found.tiles.clone()
    }
}
/// 땅이 바뀌어도 먼저 시작한 일은 그때의 칸 묶음에만 결과를 남긴다.
#[derive(Default)]
struct TileWork {
    found: Mutex<KeyMap<Tile, Arc<Vec<Join>>>>,
    /// 어느 스레드든 셈하기 시작한 칸.
    begun: Mutex<std::collections::HashSet<Tile>>,
}

/// `a`~`z`의 앞뒤 330 m까지 60 m마다 선형이 지나는 칸과 그 둘레의 칸. 처음 닿는 차례다.
fn tiles_along(c: &Course, a: f64, z: f64) -> Vec<Tile> {
    let marks = marks(c);
    let mut seen: Vec<Tile> = vec![];
    let mut last = None;
    let mut n = ((a - 330.) / 60.).floor();
    while n * 60. <= z + 330. {
        let (d, at) = (n * 60., n as usize);
        n += 1.;
        if d < 0. || d > c.length || c.tunnel(d) {
            continue;
        }
        let [_, x, y] = marks[at];
        // A line can come back to the same tile. Distances tell them apart.
        let here = ((x / 250.).floor() as i32, (y / 250.).floor() as i32, (d / 2000.).floor() as i32);
        // 앞의 자리와 같은 칸이면 둘레의 칸도 모두 이미 있다.
        if last.replace(here) == Some(here) {
            continue;
        }
        let (u, v, reach) = here;
        for i in u - 1..=u + 1 {
            for j in v - 1..=v + 1 {
                let id = (c.length.to_bits(), i, j, reach);
                if !seen.contains(&id) {
                    seen.push(id);
                }
            }
        }
    }
    seen
}

/// Joins that touch the stretch from a to z. None before the land is loaded.
pub fn joins_between(c: &Course, a: f64, z: f64) -> Vec<Join> {
    joins_on(c, c, a, z)
}
/// The joins of `c` on the land of `home`. The courses of the lines beside are shared by every
/// ride, and the land last attached to them may be that of another one, or gone.
fn joins_on(home: &Course, c: &Course, a: f64, z: f64) -> Vec<Join> {
    let Some(land) = verge_land(home) else { return vec![] };
    let Some(find) = &land.joins else { return vec![] };
    let tiles = home.memo.peek(Tiles::default).for_land(&land);
    let make = |id: Tile| {
        let (_, i, j, reach) = id;
        let list = Arc::new(find(c, i, j, closest(c, i, j, reach)));
        tiles.found.lock().unwrap().insert(id, list.clone());
        list
    };
    let seen = tiles_along(c, a, z);
    // 가까운 자리를 함께 묻는 스레드가 같은 칸을 저마다 셈하지 않게, 아무도 시작하지 않은 칸부터 나눠 맡는다. 남이 셈하는
    // 중인 칸은 맨 뒤로 미루고, 그때도 끝나지 않았으면 기다리지 않고 셈한다. 기다리면 서로 물고 멈출 수 있다.
    let known = |id: &Tile| tiles.found.lock().unwrap().get(id).cloned();
    let mut lists: Vec<Option<Arc<Vec<Join>>>> = {
        let found = tiles.found.lock().unwrap();
        seen.iter().map(|id| found.get(id).cloned()).collect()
    };
    for (id, list) in seen.iter().zip(&mut lists).filter(|(_, list)| list.is_none()) {
        let free = tiles.begun.lock().unwrap().insert(*id);
        if free {
            *list = Some(make(*id));
        }
    }
    /// 두 타일에서 저마다 찾은 같은 이음의 마디가 어긋날 수 있는 거리보다 넉넉하고, 갈라진 두 측선의 끝보다는 가깝다.
    const SAME: f64 = 0.5;
    let mut out: Vec<Join> = vec![];
    for (id, list) in seen.into_iter().zip(lists) {
        let list = list.or_else(|| known(&id)).unwrap_or_else(|| make(id));
        for join in list.iter() {
            let [from, to] = span(join);
            // 한 분기기로 모이는 두 측선의 이음은 본선 쪽 끝도 마디의 수도 같을 수 있다(동두천 OSM 471514888, 471514890).
            let nodes = |o: &Join| o.points.iter().zip(&join.points).all(|(p, q)| js::abs(p[0] - q[0]) < SAME && js::abs(p[1] - q[1]) < SAME);
            let same = |o: &Join| {
                (o.points[0][0] - from).abs() < 0.01 && o.side == join.side && o.points.len() == join.points.len() && (WEB_LOOK || nodes(o))
            };
            if from < z && to > a && !out.iter().any(same) {
                out.push(join.clone());
            }
        }
    }
    out.extend(links(c).iter().chain(suwon_mains::leads(c)).filter(|j| span(j)[0] < z && span(j)[1] > a).cloned());
    out
}
/// 건넘선이 붙는 옆 노선의 선로나 맞은편 본선: 좌우 자리와 높이.
fn far_road(c: &Course, j: &Join, d: f64) -> Option<[f64; 2]> {
    if crosses_mains(j) {
        return Some([gap_at(c, d), c.beside(d)]);
    }
    Some(mate_roads(c, d)?[far_of(c, j)?])
}
/// Offsets of the joins at d, as far as the blades of the points.
pub fn join_axes(c: &Course, d: f64) -> Vec<f64> {
    axes_on(c, c, d)
}
fn axes_on(home: &Course, c: &Course, d: f64) -> Vec<f64> {
    let joins = joins_on(home, c, d, d + 0.01);
    // 맞은편 본선에 올라탄 건넘선은 그 본선이다.
    let landed = |j: &&Join| crosses_mains(j) && js::abs(join_offset(j, d) - gap_at(c, d)) <= 0.05;
    joins.iter().filter(|j| !landed(j)).map(|j| (join_offset(j, d), own_road(c, j, d))).filter(|(x, road)| (x - road).abs() > 0.05).map(|(x, _)| x).collect()
}
/// The same with the joins of the lines that run beside this one on the shared map.
pub fn joins_beside(c: &Course, d: f64) -> Vec<f64> {
    if !c.line.shared || c.tunnel(d) {
        return vec![];
    }
    let p = c.frame(d);
    let from_here = |o: &Course, u: f64, x: f64| {
        let q = o.place(u, x * o.layout_sign(u), 0.);
        p.flat((q.z - p.z) * p.dx - (q.x - p.x) * p.dz) * c.layout_sign(d)
    };
    let mut out = join_axes(c, d);
    for (o, [u, _]) in along_within(c, d, d + 0.02) {
        out.extend(axes_on(c, &o, u).into_iter().map(|x| from_here(&o, u, x)));
    }
    // The scene may be that of the reference course or of the trunk, with the joins of their own roads.
    let mut home = c.track.lane.as_ref().map(|lane| (&lane.course, lane.reference(d)));
    if home.is_none() {
        home = beside_view(c, d).map(|(trunk, at, _)| (trunk, at));
    }
    while let Some((o, u)) = home {
        out.extend(axes_on(c, o, u).into_iter().map(|x| from_here(o, u, x)));
        home = beside_view(o, u).map(|(trunk, at, _)| (trunk, at));
    }
    out
}
/// `joins_beside` in steps of 2 m, for things that stand close together.
pub fn joins_around(c: &Course, d: f64) -> Vec<f64> {
    type Seen = ((usize, u64, i64), Arc<VergeLand>, Vec<f64>);
    thread_local!(static LAST: RefCell<Option<Seen>> = const { RefCell::new(None) });
    let cell = (d / 2.).floor();
    let id = (std::ptr::from_ref(c) as usize, c.length.to_bits(), cell as i64);
    let Some(land) = verge_land(c) else { return joins_beside(c, cell * 2. + 1.) };
    if let Some(known) = LAST.with_borrow(|last| last.as_ref().filter(|l| l.0 == id && Arc::ptr_eq(&l.1, &land)).map(|l| l.2.clone())) {
        return known;
    }
    let found = joins_beside(c, cell * 2. + 1.);
    LAST.set(Some((id, land, found.clone())));
    found
}
/// 이음의 레일이 기준 선로의 레일보다 높은 만큼.
pub fn rise_at(c: &Course, j: &Join, d: f64) -> f64 {
    // 건넘선은 두 노선의 분기기에서 저마다의 레일 높이에 있고, 그 사이에서 오르내린다.
    if let Some([x, up]) = far_road(c, j, d) {
        const ROOM: f64 = 3.6;
        let (q, own) = (join_offset(j, d), own_road(c, j, d));
        let (near, far) = (js::abs(q - own), js::abs(q - x));
        return up * smoothstep(0., 1., (near - ROOM) / js::max(0.1, near + far - 2. * ROOM));
    }
    let [mut first, mut last] = span(j);
    // A siding is level with the running road before a train there could touch it.
    if j.merges && c.line.shared {
        const ROOM: f64 = 3.6;
        let clear = |d: f64| js::abs(join_offset(j, d) - own_road(c, j, d)) > ROOM;
        let long = last - first;
        let steps = js::ceil(long / 4.);
        let far = |k: f64| if j.rise[1] == 0. { first + long * k / steps } else { last - long * k / steps };
        let near = js::through(0., steps, 1.).find(|k| !clear(far(*k))).map_or(steps, |k| js::max(k, 1.));
        // 조금 낮은 측선이 본선에 가까워지기 직전에 다 오르느라 가팔라지면 한 칸 더 가서 오른다. 거기서 남는 높이 차는 4 cm가 안 되고,
        // 3.6 m 떨어진 두 선로의 침목은 아직 겹치지 않는다. 본선의 비탈 12 ‰를 더해 30 ‰ 안에 든다.
        const GENTLE: f64 = 0.017;
        let drop = js::abs(j.rise[1] - j.rise[0]);
        let steep = !WEB_LOOK && drop < 0.2 && 1.5 * drop > GENTLE * near * long / steps;
        let near = if steep { js::min(near + 1., steps) } else { near };
        if j.rise[1] == 0. { last = far(near) } else { first = far(near) }
    }
    mix(j.rise[0], j.rise[1], smoothstep(first, last, d))
}
/// Widen a row of masts to take in the joins, with their own wires where
/// they are clear of the running road.
pub fn with_joins(c: &Course, d: f64, rails: &mut Vec<f64>, left: &mut f64, right: &mut f64) {
    // Line 1 has portals of their own over its mains. A siding of the mains hangs from those only.
    let parted = c.line.shared && open_roads(c, d).is_some();
    let under = rails.clone();
    let mut lower = vec![];
    // 4호선의 기둥은 건넘선을 비켜 서고, 가까운 건넘선의 전선도 잡는다.
    for x in from_line_four(c, d) {
        let away = js::min_of(under.iter().map(|r| js::abs(x - r)));
        if away < 5.5 && x > *left - 2.2 && x < *right + 2.2 {
            if away > 1.5 {
                rails.push(x);
            }
            (*left, *right) = (js::min(*left, x - 2.5), js::max(*right, x + 2.5));
        }
    }
    for j in joins_between(c, d, d + 0.01) {
        if parted && !under.iter().any(|x| js::abs(x - own_road(c, &j, d)) < 0.1) {
            continue;
        }
        // 두 본선의 사이를 지나는 건넘선은 전선이 없고 바깥 기둥에도 걸리지 않는다.
        if crosses_mains(&j) {
            continue;
        }
        let x = join_offset(&j, d);
        // 다른 노선에 가까운 곳은 그 노선의 기둥이 잡는다.
        if far_road(c, &j, d).is_some_and(|[far, _]| js::abs(x - far) < 5.5) || onto_mangu(c, &j).is_some() {
            continue;
        }
        // A siding that climbs away has wires at its own height.
        let up = js::abs(rise_at(c, &j, d));
        if up > 0.4 {
            // 기둥은 비킨다. 텅레일에서는 아직 본선과 한 선로다.
            if !WEB_LOOK && up < OVERHEAD && js::abs(x - own_road(c, &j, d)) > 0.05 {
                lower.push((x, j.side));
            }
            continue;
        }
        if j.wired && (x - own_road(c, &j, d)).abs() > 1.5 {
            rails.push(x);
        }
        if j.side < 0. {
            *left = js::min(*left, x - 2.5);
        } else {
            *right = js::max(*right, x + 2.5);
        }
    }
    // 전선을 잡지 않는 이음까지 문형을 넓힐 까닭은 없다. 가까운 것부터, 기둥이 걸릴 때만 옮긴다.
    lower.sort_by(|p, q| (p.0 * p.1).total_cmp(&(q.0 * q.1)));
    for (x, side) in lower {
        let leg = if side < 0. { &mut *left } else { &mut *right };
        *leg = leg_beside(rails, x, *leg, side);
    }
}
/// 이보다 높거나 낮은 이음은 기둥의 위나 밑을 지난다. 열차의 높이에 여유를 더한 값이다.
const OVERHEAD: f64 = 5.;
/// `side` 쪽의 바깥 기둥 `leg`가, 전선을 받지 않고 지나는 이음 `x`를 비켜 설 자리. 이음과 문형의 선로 사이에 자리가 있으면 그
/// 가운데이고, 없으면 이음의 바깥이다.
fn leg_beside(rails: &[f64], x: f64, leg: f64, side: f64) -> f64 {
    /// 열차 너비의 반과 받침의 반은 1.93 m다(catenary.rs의 `off_roads`).
    const LEAST: f64 = 2.;
    if js::abs(leg - x) >= ROOM {
        return leg;
    }
    let inner = rails.iter().map(|r| (x - r) * side).filter(|t| *t > 0.05).fold(f64::INFINITY, js::min);
    if (x - leg) * side > 0. && inner.is_finite() && inner >= 2. * LEAST {
        return x - side * inner / 2.;
    }
    side * js::max(leg * side, x * side + 2.5)
}
/// Where walls and fences on one side make room for a join.
pub fn join_openings(c: &Course, a: f64, z: f64, side: f64) -> Vec<[f64; 2]> {
    let joins = joins_between(c, a, z);
    // 줄기의 선로들 사이에 있는 이음은 바깥의 담을 지나지 않는다.
    joins.iter().filter(|j| j.side == side && !j.between && suwon_mains::road(c, j, a).is_none()).map(span).map(|[p, q]| [js::max(a, p - 2.), js::min(z, q + 2.)]).collect()
}

/// 이음의 한 구간을 땅 위와 다리 위로 나눈다.
fn beds(decks: &[[f64; 2]], from: f64, to: f64) -> Vec<([f64; 2], bool)> {
    let mut cuts = vec![from, to];
    cuts.extend(decks.iter().flatten().filter(|d| **d > from && **d < to));
    cuts.sort_by(f64::total_cmp);
    let pieces = cuts.windows(2).filter(|w| w[1] - w[0] > 0.01);
    pieces.map(|w| ([w[0], w[1]], decks.iter().any(|[a, z]| (*a..=*z).contains(&((w[0] + w[1]) / 2.))))).collect()
}
/// 본선의 어깨 `near`에서 낮은 이음의 노반 `inner`까지를 비스듬히 메우는 흙이 시작하는 자리와 높이. 본선(`road`)과 이 이음(`own`)
/// 사이로 다른 이음(자리, 높이)이 지나면 그 노반의 바깥에서 시작한다. 본선에서부터 메우면 흙이 그 레일을 덮고, 시작하는 단면이
/// 상자처럼 가로막는다(완행이 높던 때의 천안 -628 m).
fn fill_from(near: f64, inner: f64, [road, own]: [f64; 2], side: f64, joins: &[[f64; 2]]) -> [f64; 2] {
    const BANK: f64 = 2.44;
    /// 이만큼 가까우면 한 선로다.
    const SAME: f64 = 0.05;
    let between = joins.iter().filter(|j| (j[0] - road) * side > SAME && (own - j[0]) * side > SAME);
    match between.max_by(|p, q| (p[0] * side).total_cmp(&(q[0] * side))) {
        Some(&[x, up]) => [side * js::max(near * side, js::min(inner * side, x * side + BANK)), up],
        None => [near, 0.],
    }
}
/// 침목의 반길이.
const TIE: f64 = 1.235;
/// 두 본선을 잇는 건넘선 `join`과 그 사이에서 X로 엇갈리는 다른 건넘선. 토막의 경계와 상관없이 같은 짝을 찾는다.
fn mate(c: &Course, join: &Join) -> Option<Join> {
    if !crosses_mains(join) {
        return None;
    }
    let [first, last] = span(join);
    joins_between(c, first, last).into_iter().find(|o| crosses_mains(o) && meeting(join, o).is_some())
}
/// 두 건넘선이 엇갈리는 자리. 함께 놓인 구간의 두 끝에서 앞뒤가 바뀌어 있지 않으면 엇갈리지 않는다.
fn meeting(j: &Join, o: &Join) -> Option<f64> {
    /// 두 끝에서는 두 건넘선이 저마다 다른 본선에 있다.
    const APART: f64 = 2.;
    let apart = |d: f64| join_offset(j, d) - join_offset(o, d);
    let (mut a, mut z) = (js::max(span(j)[0], span(o)[0]), js::min(span(j)[1], span(o)[1]));
    let (from, to) = (apart(a), apart(z));
    if z <= a || js::min(js::abs(from), js::abs(to)) < APART || from * to > 0. {
        return None;
    }
    for _ in 0..40 {
        let d = (a + z) / 2.;
        if apart(d) * from > 0. { a = d } else { z = d }
    }
    Some((a + z) / 2.)
}
/// 엇갈리는 두 건넘선 가운데 달리는 선로에서 시작하는 것을 먼저 놓는다. 다른 하나는 침목과 레일을 거기에 맞추어 비운다.
fn laid_first(j: &Join) -> bool {
    js::abs(j.points[0][1]) < 1.
}
/// 뒤에 놓는 건넘선의 노반과 자갈을 이만큼 낮추어, 앞의 것과 같은 높이에서 떨리지 않게 한다.
const SUNK: f64 = 0.015;
/// 크로싱에서 바퀴의 플랜지가 지나는 틈. 추정이다.
const FLANGE: f64 = 0.045;
/// 가운데에서 `q` 떨어진 레일을 끊을 자리인가. `away`는 이 선로에서 먼저 놓인 선로의 가운데까지다. 같은 쪽의 레일은 텅레일이나 무딘
/// 크로싱에서, 맞은편 레일은 뾰족한 크로싱에서 만난다. 같은 쪽 레일은 `flange`만큼 더 비운다.
fn met(away: f64, q: f64, flange: f64) -> bool {
    js::abs(away) < HEAD_WIDTH + flange || js::abs(away - 2. * q) < HEAD_WIDTH + FLANGE
}
/// 본선에 붙는 끝의 분기기: 갈라지기 시작하는 자리와, 크로싱을 지나 벌어진 자리. `road`는 본선의 자리다.
fn switch_of(join: &Join, road: &dyn Fn(f64) -> f64) -> Option<[f64; 2]> {
    if !join.merges {
        return None;
    }
    let [first, last] = span(join);
    let gap = |d: f64| js::abs(join_offset(join, d) - road(d));
    // 건넘선은 두 끝이 모두 선로에 올라탄다.
    let both = join.meets == [false; 2];
    let starts = if both { gap(first) < gap(last) } else { join.meets[1] };
    let (toe, dir) = if starts { (first, 1.) } else { (last, -1.) };
    let apart = |d: &f64| if both { gap(*d) > 1.7 } else { (join_offset(join, *d) - road(*d)) * join.side > 1.7 };
    let heel = js::through(1., js::min(60., last - first), 0.5).map(|u| toe + dir * u).find(apart)?;
    Some([toe, heel])
}
/// 지도의 측선이 까는 자갈 윗면의 반너비(sidetrack_support.rs `STONE_WIDTH`).
const BROAD: f64 = super::sidetrack_support::STONE_WIDTH / 2.;
/// 그 모서리의 높이.
const RAISED: f64 = -0.253;
/// 이음의 자갈색. `ballast`의 바탕(0xe0e0e0)을 곱하면 측선과 본선의 `BED_TONE`이 된다.
const STONE: u32 = 0xc1b6a7;
/// 이음의 자갈이 `d`에서 그 너비에 다다른 몫. 이어지는 끝에서 1이고 3 m 앞에서 0이다. 길이는 추정이다.
fn broadened(j: &Join, d: f64) -> f64 {
    const EASE: f64 = 3.;
    let [first, last] = span(j);
    let near = |meets: bool, away: f64| if meets { 1. - smoothstep(0., EASE, away) } else { 0. };
    js::max(near(j.meets[0], d - first), near(j.meets[1], last - d))
}
/// `q`의 선로에 놓을 침목에서, `roads`의 선로들이 이미 놓은 침목을 뺀 나머지.
fn left_bare(q: f64, roads: &[f64]) -> Option<[f64; 2]> {
    let [lo, hi] = roads.iter().fold([q - TIE, q + TIE], |[lo, hi], x| if *x < q { [js::max(lo, x + TIE), hi] } else { [lo, js::min(hi, x - TIE)] });
    (hi - lo > 0.12).then_some([lo, hi])
}
/// 이음과 한 선로를 쓰다가 갈라지는 다른 노선의 선로. 병점 남쪽에서 대피선으로 가는 이음의 서동탄 상행과 석계의 망우선이고, 그 노선의
/// 선로로 이미 그린다.
fn shared_road(c: &Course, join: &Join) -> Option<usize> {
    /// 이만큼 가까우면 한 선로다.
    const SAME: f64 = 0.03;
    if WEB_LOOK || !c.line.shared || !c.line.code.starts_with("K1") {
        return None;
    }
    if let Some(i) = leaves_mangu(c, join) {
        return Some(i);
    }
    let [first, last] = span(join);
    other_roads(c).filter(|(_, [u, v])| *u < last && *v > first).find_map(|(i, [u, v])| {
        let on = |d: &f64| {
            let x = join_offset(join, *d);
            js::abs(super::other_lines::axis(c, i, *d) - x) < SAME
                && js::abs(super::other_lines::rise(c, i, *d) - rise_at(c, join, *d)) < LEVEL
                && near_refuge(c, *d, x).is_some()
        };
        js::through(js::max(u, first), js::min(v, last), 1.).find(on).map(|_| i)
    })
}
/// `from`에서 `to`까지에서 `covered`인 데를 뺀 나머지. 토막의 경계와 상관없이 같은 자리에서 잘리도록 눈금을 노선의 거리로 센다.
fn uncovered(from: f64, to: f64, covered: &dyn Fn(f64) -> bool) -> Vec<[f64; 2]> {
    const STEP: f64 = 0.25;
    let mut out: Vec<[f64; 2]> = vec![];
    for n in js::range_to((from / STEP).floor(), (to / STEP).floor()) {
        let [u, v] = [js::max(from, n * STEP), js::min(to, (n + 1.) * STEP)];
        if v - u < 1e-6 || covered((n + 0.5) * STEP) {
            continue;
        }
        match out.last_mut() {
            Some(last) if last[1] == u => last[1] = v,
            _ => out.push([u, v]),
        }
    }
    out
}
/// 한 선로에서 `x`가 `road`를 떠나는 분기기 둘: 텅레일의 자리와, 크로싱을 지나 벌어진 자리.
fn parting_switches([first, last]: [f64; 2], x: &dyn Fn(f64) -> f64, road: &dyn Fn(f64) -> f64) -> Vec<[f64; 2]> {
    const SAME: f64 = 0.03;
    const APART: f64 = 1.7;
    let gap = |d: f64| js::abs(x(d) - road(d));
    let on: Vec<f64> = js::through(first, last, 0.5).filter(|d| gap(*d) < SAME).collect();
    let (Some(&north), Some(&south)) = (on.first(), on.last()) else { return vec![] };
    let heel = |toe: f64, dir: f64, room: f64| {
        let end = js::through(1., js::min(60., room), 0.5).map(|u| toe + dir * u).find(|d| gap(*d) > APART)?;
        Some([toe, end])
    };
    [heel(north, -1., north - first), heel(south, 1., last - south)].into_iter().flatten().collect()
}
/// 이음이 망우선(`road`)을 떠나는 분기기: 갈라지기 시작하는 자리와, 크로싱을 지나 벌어진 자리.
fn mangu_switch(join: &Join, road: &dyn Fn(f64) -> f64) -> Option<[f64; 2]> {
    const APART: f64 = 1.7;
    let [first, last] = span(join);
    let (toe, dir) = if join.meets[0] { (first, 1.) } else { (last, -1.) };
    let apart = |d: &f64| js::abs(join_offset(join, *d) - road(*d)) > APART;
    let heel = js::through(1., js::min(60., last - first), 0.5).map(|u| toe + dir * u).find(apart)?;
    Some([toe, heel])
}
pub fn draw_joins(b: &Batch, a: f64, z: f64) {
    let c = b.course.clone();
    let all = joins_between(&c, a, z);
    let parts: Vec<_> = (0..all.len()).map(|k| own_part(&all, k)).collect();
    for (k, (join, [open, shut])) in all.iter().cloned().zip(parts.iter().copied()).enumerate() {
        let [first, last] = span(&join);
        let (from, to) = (js::max(a, open), js::min(z, shut));
        if to - from < 0.05 {
            continue;
        }
        let g = rail_centre(c.line.train.gauge);
        let x = |d: f64| join_offset(&join, d);
        let rise = |d: f64| rise_at(&c, &join, d);
        let height = |d: f64, _x: f64, y: f64| y + rise(d);
        // 망우선을 떠나는 끝에는 이어지는 측선이 없어, 자갈이 넓어지거나 넘치지 않고 전선도 측선의 높이로 내려오지 않는다.
        let leaves = leaves_mangu(&c, &join);
        let meets = if leaves.is_some() { [false; 2] } else { join.meets };
        let broad = |d: f64| if leaves.is_some() { 0. } else { broadened(&join, d) };
        // 두 본선 사이에서 엇갈리는 건넘선과, 이것이 뒤에 놓일 때 먼저 놓인 그 건넘선.
        let crossing = mate(&c, &join);
        let prior = crossing.as_ref().filter(|_| !laid_first(&join));
        let sunk = if prior.is_some() { SUNK } else { 0. };
        // One bed as far as the running road, on a bank or wall down to the ground.
        // 측선에 이어지는 끝에서는 둑의 어깨도 측선의 노반만큼 좁아진다.
        let bank = |d: f64| 2.44 - (2.44 - BROAD) * broad(d);
        // 옆 노선의 분기기에서는 그 노반까지 자갈을 메운다.
        let edge = |d: f64| match far_road(&c, &join, d) {
            Some([far, _]) if (far - x(d)) * join.side < bank(d) + 2.44 => far - join.side * 1.6,
            _ => x(d) + join.side * bank(d),
        };
        let road = |d: f64| own_road(&c, &join, d);
        let near = |d: f64| road(d) + join.side * 1.6;
        // The bed goes up and down with the siding. A slope fills the room beside the running road.
        let falls = c.line.shared;
        let inner = |d: f64| if falls && (x(d) - near(d)) * join.side > 2.44 { x(d) - join.side * bank(d) } else { near(d) };
        let bed = |inner: &dyn Fn(f64) -> f64, outer: &dyn Fn(f64) -> f64, drop: &dyn Fn(f64, f64) -> f64| {
            let centre = |d: f64| (outer(d) + inner(d)) / 2.;
            let half = |d: f64| js::max(0.02, (outer(d) - inner(d)).abs() / 2.);
            let foot = bank_foot(b, &centre, Some(&half), 3.32);
            let bores = WallFoot::new(b, a, z);
            let sides = |d: f64| [-1., 1.].map(|x| [d, centre(d) + x * half(d)]);
            let (stone, tone) = shoulder_stone(&b.kit, 0x8b8069);
            let runs = beds(&join.decks, from, to).into_iter();
            for ([from, to], deck) in runs.flat_map(|([u, v], deck)| bores.parts(u, v, &sides).into_iter().map(move |(u, v)| ([u, v], deck))) {
                // 굴 위에서는 옆면이 지붕에서 멈춘다.
                let foot = bores.raised((from, to), &sides, [-0.53, 3.32], &foot);
                // 이음이 본선보다 낮으면 윗변도 내려가 있다. 밑이 그 위로 올라가면 옆면이 뒤집힌다.
                let level = |d: f64, x: f64, y: f64| if y == -3.32 { js::min(foot(d, x, y), -0.53 + drop(d, x)) } else { y + drop(d, x) };
                // 다리 위에서는 밑의 길을 막지 않게 바닥판만 놓는다. 두께는 추정이다.
                let low = if deck { -1.1 } else { -3.32 };
                b.sweep_with(
                    if deck { Mat::CEMENT } else { stone },
                    from,
                    to,
                    &[P(-1., low), P(-1., -0.53), P(1., -0.53), P(1., low)],
                    if deck { 0x99968c } else { tone },
                    1.54,
                    1.6,
                    Sweep { shift: Some(&centre), stretch: Some(&half), height: Some(&level), ..Sweep::default() },
                );
            }
        };
        bed(&inner, &edge, &|d, _| if falls { rise(d) - sunk } else { 0. });
        if falls && js::max_of(join.rise.iter().map(|r| r.abs())) > 0.05 {
            let fill = |d: f64| {
                let here = |o: &Join| !WEB_LOOK && o.side == join.side && (span(o)[0]..=span(o)[1]).contains(&d);
                let others = all.iter().enumerate().filter(|(i, o)| *i != k && here(o));
                let others: Vec<_> = others.map(|(_, o)| [join_offset(o, d), rise_at(&c, o, d)]).collect();
                fill_from(near(d), inner(d), [road(d), x(d)], join.side, &others)
            };
            bed(&|d| fill(d)[0], &inner, &|d, x| if x * join.side > 0. { rise(d) } else { fill(d)[1] });
        }
        let along = || Sweep { shift: Some(&x), height: Some(&height), ..Sweep::default() };
        // 지도의 측선은 자갈의 윗면이 더 넓다. 거기에 이어지는 끝에서는 어깨를 그 모서리까지 올려, 측선의 노반이
        // 잘린 단면으로 드러나지 않게 한다. 자갈의 무늬는 점들의 사이로 세므로, 점을 올린 자리에 적고 나머지에서
        // 내린다. 낮은 자리에 적으면 2 cm로 센 무늬가 0.2 m의 옆면에서 세로로 늘어난다.
        let slope = |x: f64| -0.56 + (2.13 - x) / (2.13 - 1.41) * (0.56 - 0.258);
        let (under, brink) = (slope(BROAD + 0.02), slope(BROAD));
        let stone = |d: f64, x: f64, y: f64| {
            let full = if js::abs(js::abs(x) - BROAD) < 1e-6 { mix(brink, y, broad(d)) } else { y };
            height(d, x, full) - if d < first || d > last { 0.015 } else { sunk }
        };
        // 이음은 달리는 선로에, 측선의 노반은 제 방향에 직각으로 끝난다. 비스듬한 만큼 바깥 모서리가 벌어지므로
        // 자갈을 측선의 노반 속으로 더 넣는다. 윗면은 겹쳐 떨리지 않게 조금 낮다.
        let lean = |at: f64, inward: f64| (x(at + inward * 0.5) - x(at)) / (inward * 0.5);
        let (head, tail) = (lean(first, 1.), lean(last, -1.));
        let run = |d: f64| if d < first { x(first) + head * (d - first) } else if d > last { x(last) + tail * (d - last) } else { x(d) };
        let past = |lean: f64| 0.05 + BROAD * js::abs(lean);
        let start = if meets[0] && from <= first { from - past(head) } else { from };
        let end = if meets[1] && to >= last { to + past(tail) } else { to };
        let profile = [
            P(-2.13, -0.56), P(-BROAD - 0.02, under), P(-BROAD, RAISED), P(-1.41, -0.258),
            P(1.41, -0.258), P(BROAD, RAISED), P(BROAD + 0.02, under), P(2.13, -0.56),
        ];
        let form = || Sweep { shift: Some(&run), height: Some(&stone), ..Sweep::default() };
        // 다른 노선과 한 선로인 데서는 그 노선이 자갈과 레일을 놓는다. 이음은 두 레일의 머리가 겹치지 않을 만큼 벌어진 데부터 놓는다.
        let shared = shared_road(&c, &join).filter(|_| !b.part);
        let other = |d: f64| {
            let i = shared.filter(|i| other_roads(&c).any(|(j, [u, v])| j == *i && (u..=v).contains(&d)));
            i.map_or(f64::INFINITY, |i| super::other_lines::axis(&c, i, d))
        };
        let free = |from: f64, to: f64, covered: &dyn Fn(f64) -> bool| if shared.is_some() { uncovered(from, to, covered) } else { vec![[from, to]] };
        // 넘친 몫은 따로 놓아, 이음의 끝에서 윗면이 꺾인다.
        for [u, v] in [vec![[start, from]], free(from, to, &|d| js::abs(other(d) - x(d)) < HEAD_WIDTH), vec![[to, end]]].concat() {
            if v - u > 0.001 {
                b.sweep_with(ballast(&b.kit), u, v, &profile, STONE, 1.8, 1.28, form());
            }
        }
        for q in [-g, g] {
            // 엇갈리는 건넘선과는 네 군데에서 만난다. 먼저 놓인 것의 레일은 이어지고, 이것의 레일을 끊는다.
            let runs = match prior {
                Some(o) => uncovered(from, to, &|d| met(join_offset(o, d) - x(d), q, FLANGE)),
                None => free(from, to, &|d| met(other(d) - x(d), q, 0.)),
            };
            let web = [
                P(q - 0.067, -0.163),
                P(q - 0.014, -0.14),
                P(q - 0.014, -0.018),
                P(q + 0.014, -0.018),
                P(q + 0.014, -0.14),
                P(q + 0.067, -0.163),
            ];
            let head = [P(q - 0.034, -0.019), P(q - 0.0335, 0.), P(q + 0.0335, 0.), P(q + 0.034, -0.019)];
            for [u, v] in runs {
                b.sweep_with(Mat::RAIL_WEB, u, v, &web, 0x724c36, 1., 1.25, along());
                b.sweep_with(Mat::CHROME, u, v, &head, 0xd7c9b5, 1., 1.25, along());
            }
        }
        // 같은 높이로 침목이 겹칠 만큼 가까운 옆 선로: 갈라지는 측선, 앞서 그린 이음, 병점의 대피선과 만나는 서동탄 상행, 석계의 망우선.
        let across = crosses_mains(&join);
        let link = WEB_LOOK || across || far_of(&c, &join).is_some();
        let sidings = if link { vec![] } else { tracks_about(&c, (from + to) / 2., x((from + to) / 2.), (to - from) / 2. + 8.) };
        let laid = |d: f64, q: f64| -> Vec<f64> {
            if across {
                // 맞은편 본선의 침목도 비킨다. 두 본선이 4.9 m보다 가까우면 양쪽을 함께 비켜야 한다.
                // 엇갈리는 건넘선이 먼저 놓였으면 그 침목도 비킨다.
                let before = prior.map(|o| join_offset(o, d));
                return [Some(gap_at(&c, d)), before].into_iter().flatten().filter(|x| js::abs(x - q) < 2. * TIE).collect();
            }
            if link {
                return vec![];
            }
            let (up, sign) = (rise(d), c.layout_sign(d));
            let (p, at) = (c.frame(d), c.place(d, q * sign, 0.));
            let mut roads: Vec<f64> =
                sidings.iter().filter_map(|s| level_beside(s, [at.x, at.z], [p.dx, p.dz], p.y + up - RAIL)).map(|away| q - away * sign).collect();
            let before = all[..k].iter().zip(&parts).filter(|(o, [u, v])| (*u..*v).contains(&d) && js::abs(rise_at(&c, o, d) - up) < LEVEL);
            roads.extend(before.map(|(o, _)| join_offset(o, d)));
            if leaves.is_some() || near_refuge(&c, d, q).is_some() {
                let level = |i: usize| js::abs(super::other_lines::rise(&c, i, d) - up) < LEVEL;
                let others = other_roads(&c).filter(|(i, [u, v])| (*u..=*v).contains(&d) && level(*i));
                roads.extend(others.map(|(i, _)| super::other_lines::axis(&c, i, d)));
            }
            roads.retain(|x| js::abs(x - q) < 2. * TIE);
            roads
        };
        let mut i = (from / 0.625).ceil();
        while i * 0.625 < to {
            let d = i * 0.625;
            i += 1.;
            let q = x(d);
            let off = (q - road(d)) * join.side;
            let mut beside = laid(d, q);
            if !beside.is_empty() {
                if off < 2. * TIE {
                    beside.push(road(d));
                }
                if let Some([lo, hi]) = left_bare(q, &beside) {
                    b.box_(Mat::SLEEPER, d, (lo + hi) / 2., -0.2445 + rise(d), hi - lo, 0.18, 0.26, 0x8c857a);
                }
                continue;
            }
            if off < 2. * TIE && join.merges && !WEB_LOOK {
                // 분기기에서는 본선의 침목이 옆 선로의 바깥 레일 밑까지 길다.
                if off > 0.12 {
                    b.box_(Mat::SLEEPER, d, road(d) + join.side * (TIE + off / 2.), -0.2445 + rise(d), off, 0.18, 0.26, 0x8c857a);
                }
                continue;
            }
            if off.abs() < 1.3 {
                continue;
            }
            // 옆 노선의 분기기에서도 그 침목이 이쪽 레일의 밑까지 길다.
            if let Some(far) = far_road(&c, &join, d).map(|[far, _]| (far - q) * join.side).filter(|far| *far < 2. * TIE) {
                if far > 0.12 {
                    b.box_(Mat::SLEEPER, d, q - join.side * (TIE - far / 2.), -0.2445 + rise(d), far, 0.18, 0.26, 0x8c857a);
                }
                continue;
            }
            // 엇갈리는 건넘선의 침목은 이 침목이 끝나는 데서 곧게 이어진다.
            let yaw = if crossing.is_some() { 0. } else { js::atan((x(d + 0.3) - x(d - 0.3)) / 0.6) };
            b.box_r(Mat::SLEEPER, d, q, -0.2445 + rise(d), 2.47, 0.18, 0.26, 0x8c857a, -yaw, 0., 0.);
        }
        let across_road = |d: f64| gap_at(&c, d);
        let their = |d: f64| crossing.as_ref().map_or(f64::NAN, |o| join_offset(o, d));
        let middle = crossing.as_ref().and_then(|o| meeting(&join, o));
        let among = middle.map(|middle| Scissors { mains: [&road, &across_road], links: [&x, &their], middle });
        if let Some([toe, heel]) = switch_of(&join, &road).filter(|[toe, _]| !WEB_LOOK && (a..z).contains(toe) && (open..=shut).contains(toe)) {
            junction_among(b, toe, heel, &road, &x, among.as_ref());
        }
        if let Some(middle) = middle.filter(|at| prior.is_some() && (a..z).contains(at)) {
            diamond(b, middle, &their, &x, among.as_ref());
        }
        if let Some(i) = leaves.filter(|_| !b.part) {
            let road = |d: f64| super::other_lines::axis(&c, i, d);
            if let Some([toe, heel]) = mangu_switch(&join, &road).filter(|[toe, _]| (a..z).contains(toe) && (open..=shut).contains(toe)) {
                b.raised((i, super::other_lines::rise), || junction(b, toe, heel, &road, &x));
            }
        } else if let Some(i) = shared {
            let road = |d: f64| super::other_lines::axis(&c, i, d);
            let ends = other_roads(&c).find(|(j, _)| *j == i).map(|(_, [u, v])| [js::max(u, first), js::min(v, last)]);
            let switches = ends.map_or(vec![], |ends| parting_switches(ends, &x, &road));
            for [toe, heel] in switches.into_iter().filter(|[toe, _]| (a..z).contains(toe) && (open..=shut).contains(toe)) {
                junction(b, toe, heel, &road, &x);
            }
        }
        if let Some(k) = far_of(&c, &join) {
            let far = |d: f64| far_road(&c, &join, d).map_or(f64::NAN, |[x, _]| x);
            if let Some([toe, heel]) = switch_of(&join, &far).filter(|[toe, _]| (a..z).contains(toe)) {
                b.raised((k, |c, k, d| mate_roads(c, d).map_or(0., |roads| roads[k][1])), || junction(b, toe, heel, &far, &x));
            }
        }
        if across {
            if let Some([toe, heel]) = switch_of(&join, &across_road).filter(|[toe, _]| (a..z).contains(toe)) {
                b.raised((BESIDE, |c, _, d| c.beside(d)), || junction_among(b, toe, heel, &across_road, &x, among.as_ref()));
            }
        }
        if !join.wired {
            continue;
        }
        // 측선에 이어지는 끝에서는 전선도 거기서 끝나, 측선의 전선이 시작하는 가운데로 온다.
        let own = |d: f64| if meets[0] && d < first - 1e-6 || meets[1] && d > last + 1e-6 { f64::NAN } else { x(d) };
        if js::max_of(join.rise.iter().map(|r| r.abs())) <= 0.4 {
            aerial_down(b, from, to, &own, [meets[0].then_some(first), meets[1].then_some(last)]);
        } else {
            let taut = |d: f64| strung(&c, d, &own);
            // 레일을 따라 오르내리다가 측선 앞 30 m에서 그 전선의 높이로 내려온다. 길이는 추정이다.
            let near = |d: f64| {
                let [p, q] = [(meets[0], d - first), (meets[1], last - d)].map(|(meets, away)| if meets { 1. - away / 30. } else { 0. });
                js::max(0., js::max(p, q))
            };
            let height = |d: f64, x: f64, y: f64| height(d, x, y) - 0.593 * near(d);
            for y in [5.19, 5.98] {
                b.sweep_with(Mat::STEEL, from, to, &[P(-0.02, y), P(0.02, y)], 0x443d34, 1., 3., Sweep { shift: Some(&taut), height: Some(&height), ..Sweep::default() });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::verge::set_verge_land;
    use crate::seoul::city;
    use crate::seoul::network::{Database, make_departure};
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// 줄기의 선형은 장면이 바뀌어도 그대로이고 땅만 새로 붙는다. 새 땅의 이음은 새 땅에서 찾고, 같은 땅에서는 한 번만 찾는다.
    #[test]
    fn joins_are_those_of_the_land_last_attached() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = make_departure(&data, "K1S", 0, 1., None, None, true);
        let c = Course::new(&plan.line, 1., &tracks);
        let at = c.stations.iter().find(|s| s.stop.name == "오산").unwrap().d + 1500.;
        assert!(!c.tunnel(at) && c.line.shared);
        // 이 장면의 땅이 본선에서 `x`만큼 옆에 놓는 이음 하나.
        let attach = |x: f64| -> Arc<AtomicUsize> {
            let asked = Arc::new(AtomicUsize::new(0));
            let count = asked.clone();
            let find = move |_: &Course, _: i32, _: i32, _: f64| {
                count.fetch_add(1, Ordering::Relaxed);
                let points = vec![[at - 40., x], [at, x], [at + 40., x]];
                vec![Join { points, rise: [0.; 2], side: 1., between: false, merges: false, meets: [true; 2], wired: false, decks: vec![] }]
            };
            set_verge_land(&c, VergeLand {
                planting_clear: Box::new(|_, _, _| true),
                ground: None,
                rail_pier_clear: None,
                under: None,
                water: None,
                roof_at: None,
                street: None,
                yard: None,
                joins: Some(Box::new(find)),
                bores: None,
            });
            asked
        };
        let found = || joins_between(&c, at - 1., at + 1.).iter().map(|j| join_offset(j, at)).collect::<Vec<_>>();
        let around = |x: f64| joins_around(&c, at).iter().any(|q| js::abs(q - x) < 1e-6);
        let first = attach(31.);
        assert_eq!(found(), [31.]);
        let asked = first.load(Ordering::Relaxed);
        assert_eq!(found(), [31.]);
        assert_eq!(first.load(Ordering::Relaxed), asked, "같은 땅에서 다시 찾는다");
        assert!(around(31.));
        let second = attach(37.);
        assert_eq!(found(), [37.], "앞 장면의 이음이 남았다");
        assert_eq!(second.load(Ordering::Relaxed), asked);
        assert!(around(37.) && !around(31.));
    }
    /// 한 분기기로 모이는 두 측선의 이음은 마디의 수가 같아도 둘 다 남고, 여러 타일에서 찾은 같은 이음은 하나만 남는다.
    #[test]
    fn two_sidings_from_one_switch_are_both_kept() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = make_departure(&data, "K1S", 0, 1., None, None, true);
        let c = Course::new(&plan.line, 1., &tracks);
        let at = c.stations.iter().find(|s| s.stop.name == "오산").unwrap().d + 1500.;
        let find = move |_: &Course, _: i32, _: i32, _: f64| {
            let to = |end: [f64; 2]| Join { points: vec![[at - 40., 34.], [at, 38.], end], rise: [0.; 2], side: 1., between: false, merges: true, meets: [false, true], wired: true, decks: vec![] };
            vec![to([at + 14., 39.4]), to([at + 15., 41.])]
        };
        set_verge_land(&c, VergeLand {
            planting_clear: Box::new(|_, _, _| true),
            ground: None,
            rail_pier_clear: None,
            under: None,
            water: None,
            roof_at: None,
            street: None,
            yard: None,
            joins: Some(Box::new(find)),
            bores: None,
        });
        let mut ends: Vec<f64> = joins_between(&c, at - 1., at + 1.).iter().map(|j| j.points[2][0] - at).collect();
        ends.sort_by(f64::total_cmp);
        assert_eq!(ends.len(), 2, "{ends:?}");
        assert!(js::abs(ends[0] - 14.) < 1e-6 && js::abs(ends[1] - 15.) < 1e-6, "{ends:?}");
    }

    /// 본선보다 2 m 낮은 이음의 옆에서도 기둥은 비켜 서고, 그 이음에 전선을 매달지는 않는다. 5 m 넘게 밑을 지나는 것은 비키지 않는다.
    #[test]
    fn masts_make_room_for_a_siding_that_runs_lower() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = make_departure(&data, "K1S", 0, 1., None, None, true);
        let c = Course::new(&plan.line, 1., &tracks);
        let at = c.stations.iter().find(|s| s.stop.name == "오산").unwrap().d + 1500.;
        let roads = road_axes(&c, at, false);
        for side in [-1., 1.] {
            let own = outermost(roads.clone(), side);
            // 본선에서 이음까지, 이음의 높이, 전과 뒤의 기둥이 본선에서 떨어진 거리.
            for (away, rise, leg, stands) in [
                (4.5, -2., 2.41, 2.25),
                (4.5, 2., 2.41, 2.25),
                (3.8, -2., 2.41, 6.3),
                (7., -2., 2.41, 2.41),
                (4.5, -6., 2.41, 2.41),
                (4.5, 0., 2.41, 7.),
            ] {
                let x = own + side * away;
                let find = move |_: &Course, _: i32, _: i32, _: f64| {
                    let points = vec![[at - 40., x], [at, x], [at + 40., x]];
                    vec![Join { points, rise: [rise; 2], side, between: false, merges: false, meets: [true; 2], wired: true, decks: vec![] }]
                };
                set_verge_land(&c, VergeLand {
                    planting_clear: Box::new(|_, _, _| true),
                    ground: None,
                    rail_pier_clear: None,
                    under: None,
                    water: None,
                    roof_at: None,
                    street: None,
                    yard: None,
                    joins: Some(Box::new(find)),
                    bores: None,
                });
                let far = own - side * 60.;
                let (mut rails, mut left, mut right) = (roads.clone(), js::min(far, own + side * leg), js::max(far, own + side * leg));
                with_joins(&c, at, &mut rails, &mut left, &mut right);
                let mast = if side < 0. { left } else { right };
                assert!(js::abs((mast - own) * side - stands) < 1e-6, "{side:+} {away} {rise}: {:.2}, {stands}이 아님", (mast - own) * side);
                assert_eq!(rails.len() > roads.len(), rise == 0., "{side:+} {away} {rise}: 전선");
            }
        }
    }
    /// 낮은 이음 둘이 나란하면, 안쪽 것과 본선의 사이에 선 기둥은 바깥쪽 것을 비킬 까닭이 없다(완행이 높던 때의 천안 -628~-616 m의 두 거리).
    #[test]
    fn a_mast_stays_before_two_lower_sidings() {
        let mut leg = 7.11;
        for x in [9., 12.2] {
            leg = leg_beside(&[0., 4.7], x, leg, 1.);
        }
        assert!(js::abs(leg - 6.85) < 1e-9, "{leg}");
        assert!(js::abs(leg_beside(&[0., 4.7], 9., 9.3, 1.) - 11.5) < 1e-9);
        assert!(js::abs(leg_beside(&[0., 4.7], -4.4, -2.41, -1.) + 2.2) < 1e-9);
    }

    /// 한 선로를 쓰다가 양쪽에서 갈라지면 분기기가 둘이고, 겹친 레일은 토막의 경계와 상관없이 같은 데서 빠진다.
    #[test]
    fn a_shared_road_has_a_switch_at_either_end() {
        let road = |_: f64| 0.;
        let x = |d: f64| (js::pow(js::max(0., 100. - d), 2.) - js::pow(js::max(0., d - 110.), 2.)) / 300.;
        let switches = parting_switches([0., 200.], &x, &road);
        assert_eq!(switches, [[97.5, 77.], [112.5, 133.]]);
        assert!(parting_switches([0., 60.], &x, &road).is_empty());
        let covered = |d: f64| js::abs(x(d)) < HEAD_WIDTH;
        let whole = uncovered(60., 180., &covered);
        assert_eq!(whole.len(), 2, "{whole:?}");
        assert!(whole.iter().flatten().all(|d| !covered(*d) || js::abs(js::abs(x(*d)) - HEAD_WIDTH) < 0.01), "{whole:?}");
        let halves = [uncovered(60., 90.1, &covered), uncovered(90.1, 180., &covered)].concat();
        assert_eq!([halves[0][0], halves[halves.len() - 2][1]], whole[0]);
        assert_eq!(halves[halves.len() - 1], whole[1]);
    }

    /// 낮은 이음과 본선 사이를 메우는 흙은 그 사이로 지나는 다른 이음의 레일을 덮지 않는다. 앞의 값은 천안 -628 m의 것이다.
    #[test]
    fn the_fill_beside_a_low_siding_spares_the_one_between() {
        for side in [-1., 1.] {
            let from = |others: &[[f64; 2]]| {
                let others: Vec<_> = others.iter().map(|[x, up]| [x * side, *up]).collect();
                let [x, up] = fill_from(6.26 * side, 10.35 * side, [4.66 * side, 12.79 * side], side, &others);
                [x * side, up]
            };
            for (x, up) in [(9.15, -2.8), (6.9, -2.8), (11., -0.6)] {
                let [start, level] = from(&[[x, up]]);
                assert!(start <= 10.35 + 1e-9 && level == up, "{side:+} {x}: {start} {level}");
                assert!(start >= js::min(10.35, x + 2.44) - 1e-9, "{side:+} {x}: 흙이 {start}에서 시작해 레일을 덮는다");
            }
            // 여럿이면 가장 바깥 것에서 시작한다.
            assert!(js::abs(from(&[[7.5, -1.], [5.5, -2.]])[0] - 9.94) < 1e-9);
            // 본선에 이미 올라탄 이음, 이 이음과 한 선로인 이음, 더 바깥의 이음은 상관없다.
            assert_eq!(from(&[]), [6.26, 0.]);
            for other in [[4.66, 0.], [12.79, -2.8], [16., -2.8]] {
                assert_eq!(from(&[other]), [6.26, 0.], "{side:+} {other:?}");
            }
        }
    }
    /// 물을 때마다 자리를 새로 재던 `tiles_along`.
    fn plain_tiles(c: &Course, a: f64, z: f64) -> Vec<Tile> {
        let mut seen: Vec<Tile> = vec![];
        let mut n = ((a - 330.) / 60.).floor();
        while n * 60. <= z + 330. {
            let d = n * 60.;
            n += 1.;
            if d < 0. || d > c.length || c.tunnel(d) {
                continue;
            }
            let p = c.frame(d);
            let (u, v) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
            for i in u - 1..=u + 1 {
                for j in v - 1..=v + 1 {
                    let id = (c.length.to_bits(), i, j, (d / 2000.).floor() as i32);
                    if !seen.contains(&id) {
                        seen.push(id);
                    }
                }
            }
        }
        seen
    }
    /// 적어 둔 자리에서 얻은 칸은 새로 잰 것과 차례까지 같고, 찾으면 그만두는 판정은 모든 선로를 잰 것과 같다.
    #[test]
    fn tiles_and_roads_are_those_of_the_whole_sum() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (mut tiles, mut by) = (0, [0; 2]);
        for key in ["K1", "K1S", "K1D", "K1G", "K4", "Kc", "Kf", "Ki"] {
            for c in &db.trunk(key) {
                for a in js::upto(-700., c.length + 700., 47.3) {
                    for long in [0.01, 200.] {
                        let found = tiles_along(c, a, a + long);
                        assert_eq!(found, plain_tiles(c, a, a + long), "{key} {} {a} {long}", c.dir);
                        tiles += found.len();
                    }
                }
                for d in js::upto(0., c.length, 131.) {
                    let roads = road_axes(c, d, false);
                    // 선로에서 꼭 17 m인 자리도 본다.
                    for x in js::through(-60., 60., 7.5).chain([-17., 17., roads[1] + 17., f64::NAN]) {
                        let plain = js::min_of(roads.iter().map(|q| (q - x).abs())) > 17.;
                        assert_eq!(by_a_road(c, d, x), !plain, "{key} {} {d} {x}", c.dir);
                        by[usize::from(plain)] += 1;
                    }
                }
            }
        }
        assert!(tiles > 0 && by.iter().all(|n| *n > 0), "{tiles} {by:?}");
    }

    /// 본선에 붙는 끝에서 갈라지기 시작하고, 두 레일이 엇갈리는 1.43 m를 지나서 끝난다.
    #[test]
    fn a_joining_siding_has_its_switch_at_the_running_road() {
        for (points, meets, toe) in [
            (vec![[0., -6.], [30., -3.], [46., 0.]], [true, false], 46.),
            (vec![[10., 4.3], [26., 6.], [60., 9.]], [false, true], 10.),
        ] {
            let road = if toe == 46. { 0. } else { 4.3 };
            let side = if toe == 46. { -1. } else { 1. };
            let mut join = Join { points, rise: [0., 0.], side, between: false, merges: true, meets, wired: false, decks: vec![] };
            let [start, end] = switch_of(&join, &|_| road).unwrap();
            assert_eq!(start, toe);
            assert!((join_offset(&join, end) - road).abs() > 1.5 && (end - start).abs() < 30., "{start} {end}");
            join.merges = false;
            assert!(switch_of(&join, &|_| road).is_none());
        }
    }

    /// 두 본선을 잇는 건넘선은 두 끝에 분기기가 하나씩 있고, 4.4 m 떨어진 두 본선 사이에서도 침목이 어느 쪽과도 겹치지 않는다.
    #[test]
    fn a_crossover_has_a_switch_on_either_main_and_spares_their_ties() {
        for side in [-1., 1.] {
            let far = 4.4 * side;
            let points = eased(&[[20., 0.], [80., far]], &|_| Some(0.), &|_| Some(far)).unwrap();
            let join = Join { points, rise: [0.; 2], side, between: true, merges: true, meets: [false; 2], wired: false, decks: vec![] };
            assert!(crosses_mains(&join));
            let ([near, _], [other, _]) = (switch_of(&join, &|_| 0.).unwrap(), switch_of(&join, &|_| far).unwrap());
            assert_eq!([near, other], [10., 90.]);
            for d in js::through(10., 90., 0.625) {
                let q = join_offset(&join, d);
                let mains: Vec<f64> = [0., far].into_iter().filter(|x| js::abs(x - q) < 2. * TIE).collect();
                let tie = left_bare(q, &mains);
                assert!(tie.is_none_or(|[lo, hi]| mains.iter().all(|x| hi <= x - TIE + 1e-9 || lo >= x + TIE - 1e-9)), "{side:+} {d}: {tie:?}");
                for rail in [q - 0.751, q + 0.751] {
                    let borne = tie.is_some_and(|[lo, hi]| (lo..=hi).contains(&rail)) || mains.iter().any(|x| js::abs(x - rail) <= TIE + 0.12);
                    assert!(borne, "{side:+} {d}: {rail:.2}");
                }
            }
        }
        let siding = Join { points: vec![[0., 5.], [40., 0.]], rise: [0.; 2], side: 1., between: true, merges: true, meets: [true, false], wired: true, decks: vec![] };
        assert!(!crosses_mains(&siding));
    }
    /// 가위 모양의 두 건넘선: 앞의 것은 달리는 선로에서, 뒤의 것은 맞은편 본선에서 시작하고 분기기가 1 m 어긋나 있다.
    fn scissors_of(far: f64, long: f64) -> [Join; 2] {
        [[[20., 0.], [20. + long, far]], [[21. + long, 0.], [21., far]]].map(|nodes| {
            let points = eased(&nodes, &|_| Some(0.), &|_| Some(far)).unwrap();
            Join { points, rise: [0.; 2], side: js::sign(far), between: true, merges: true, meets: [false; 2], wired: false, decks: vec![] }
        })
    }
    /// 두 건넘선이 X로 엇갈리는 데서, 뒤에 놓는 것의 레일은 네 군데에서만 끊기고 어디서도 앞의 것의 레일 머리와 겹치지 않는다. 침목은 두 본선과 두
    /// 건넘선의 어느 둘도 겹치지 않으면서 레일마다 밑에 있다. 네 끝은 두 본선에 닿는다.
    #[test]
    fn two_crossovers_cross_without_sharing_a_rail_or_a_tie() {
        const G: f64 = 0.751;
        for (far, long) in [(4.1, 60.), (4.3, 64.), (-4.3, 64.), (4.85, 51.), (-4.85, 51.), (5.2, 52.), (6.4, 64.)] {
            let name = format!("{far:+} m {long} m");
            let [a, z] = scissors_of(far, long);
            for j in [&a, &z] {
                let ends = [j.points[0][1], j.points[j.points.len() - 1][1]];
                assert!(ends == [0., far] || ends == [far, 0.], "{name}: {ends:?}");
                assert!(switch_of(j, &|_| 0.).is_some() && switch_of(j, &|_| far).is_some(), "{name}");
            }
            assert!(laid_first(&a) && !laid_first(&z), "{name}");
            let middle = meeting(&a, &z).unwrap();
            assert!(js::abs(middle - 20.5 - long / 2.) < 0.5 && js::abs(meeting(&z, &a).unwrap() - middle) < 1e-6, "{name}: {middle}");
            let (x, y) = (|d: f64| join_offset(&a, d), |d: f64| join_offset(&z, d));
            let [from, to] = span(&z);
            for q in [-G, G] {
                let runs = uncovered(from, to, &|d| met(x(d) - y(d), q, FLANGE));
                // 레일 하나는 무딘 크로싱과 뾰족한 크로싱에서 한 번씩 끊긴다.
                assert_eq!(runs.len(), 3, "{name} {q}: {runs:?}");
                assert!(runs.windows(2).all(|w| (0.5..2.5).contains(&(w[1][0] - w[0][1]))), "{name} {q}: {runs:?}");
                for d in runs.iter().flat_map(|[u, v]| js::through(*u, *v, 0.05)) {
                    let least = js::min_of([-G, G].into_iter().map(|p| js::abs(x(d) + p - y(d) - q)));
                    assert!(least > HEAD_WIDTH, "{name} {d:.2}: 두 레일의 가운데가 {least:.3} m");
                }
            }
            for d in js::through(from, to, 0.625) {
                let near = |q: f64, roads: &[f64]| -> Vec<f64> { roads.iter().copied().filter(|x| js::abs(x - q) < 2. * TIE).collect() };
                let mut ties = vec![[-TIE, TIE], [far - TIE, far + TIE]];
                ties.extend(left_bare(x(d), &near(x(d), &[0., far])));
                ties.extend(left_bare(y(d), &near(y(d), &[0., far, x(d)])));
                for (i, p) in ties.iter().enumerate() {
                    assert!(ties[..i].iter().all(|q| js::min(p[1], q[1]) - js::max(p[0], q[0]) < 1e-9), "{name} {d}: {ties:?}");
                }
                for rail in [x(d) - G, x(d) + G, y(d) - G, y(d) + G] {
                    assert!(ties.iter().any(|[u, v]| (u - 0.12..=v + 0.12).contains(&rail)), "{name} {d}: {rail:.2} {ties:?}");
                }
            }
        }
        // 나란히 이어지거나 끝만 가까운 두 건넘선은 가위 모양이 아니다.
        let [a, z] = scissors_of(4.3, 64.);
        let moved = |by: f64| Join { points: z.points.iter().map(|[d, x]| [d + by, *x]).collect(), ..z.clone() };
        assert!(meeting(&a, &a).is_none() && meeting(&a, &moved(75.)).is_none() && meeting(&a, &moved(200.)).is_none());
    }
    /// 지도에서 X로 엇갈리는 두 건넘선은 짝으로만 고른다. 한쪽이 없거나, 옆에 다른 선로가 있거나, 다음 분기기가 가까우면 고르지 않는다.
    /// 홀로 있는 건넘선은 전처럼 고른다. 자리는 경의중앙선의 땅 위 가운데 조건이 맞는 데를 찾아 쓰고, 지도의 칸은 지어낸 것이다.
    #[test]
    fn a_scissors_crossing_is_taken_as_a_pair_only() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = make_departure(&data, "Kc", 0, 1., None, None, true);
        let c = Course::new(&plan.line, 1., &tracks);
        const LONG: f64 = 64.;
        let plain = |from: &f64| {
            js::through(from - 60., from + 130., 5.).all(|d| {
                let (gap, st) = (gap_at(&c, d), c.nearest(d));
                let alone = road_axes(&c, d, false).into_iter().all(|x| js::min(js::abs(x), js::abs(x - gap)) < 0.1);
                (4.1..4.8).contains(&js::abs(gap)) && js::abs(c.beside(d)) < 0.02 && !c.tunnel(d) && !elevated(&c, d) && !modelled(&c, d) && js::abs(d - st.d) > 200. && alone
            })
        };
        let from = js::through(500., c.length - 500., 50.).find(plain).expect("조건이 맞는 데가 없다");
        // 노선의 거리와 옆 자리에 있는 지도의 마디.
        let node = |d: f64, x: f64| {
            let p = c.place(d, x * c.layout_sign(d), 0.);
            [p.x, p.z]
        };
        let line = |knots: &[[f64; 2]]| -> Vec<Row> {
            let nodes: Vec<[f64; 2]> = knots.iter().map(|[d, x]| node(*d, *x)).collect();
            nodes.windows(2).map(|w| [w[0][0], w[0][1], w[1][0], w[1][1]]).collect()
        };
        let main = |far: bool, at: [f64; 2]| {
            let road = |d: f64| [d, if far { gap_at(&c, d) } else { 0. }];
            line(&[from - 48., from - 32., from - 16., at[0], from + 16., from + 32., from + 48., at[1], from + 80., from + 96., from + 112.].map(road))
        };
        let link = |start: f64, end: f64| {
            line(&[0., 0.25, 0.5, 0.75, 1.].map(|t| {
                let d = mix(start, end, t);
                [d, gap_at(&c, d) * t]
            }))
        };
        let mains = [main(false, [from, from + LONG + 1.]), main(true, [from + 1., from + LONG])].concat();
        let (a, z) = (link(from, from + LONG), link(from + LONG + 1., from + 1.));
        // 두 본선의 가운데를 나란히 달리는 선로와, 건넘선의 8 m 앞에서 바깥으로 갈라지는 선로.
        let between = line(&[from + 24., from + 40.].map(|d| [d, gap_at(&c, d) / 2.]));
        let away = [line(&[[from - 8., 0.], [from - 24., -js::sign(gap_at(&c, from))]]), line(&[[from - 16., 0.], [from - 8., 0.], [from, 0.]])].concat();
        // `row`에서 떠난 건넘선을 짝으로, 또는 홀로 고르는가.
        let taken = |rows: &[Vec<Row>], row: Row| {
            let mut yards: HashMap<(i32, i32), Vec<Row>> = HashMap::new();
            for r in mains.iter().chain(rows.iter().flatten()) {
                yards.entry((((r[0] + r[2]) / 500.).floor() as i32, ((r[1] + r[3]) / 500.).floor() as i32)).or_default().push(*r);
            }
            let yards: Yards = yards.into_iter().map(|(cell, rows)| (cell, rows.into_boxed_slice())).collect();
            let map = YardMap { yards: &yards, shown: &|_| None, fouls: &|_| true, barred: &|_| true, ridden: &|_| false };
            let walk = walk_across(&c, &map, row, from + LONG / 2., false).expect("건넘선을 따라가지 못한다");
            assert_eq!(walk.legs.len(), 4);
            [scissors(&c, &map, &walk), lone_crossover(&c, &map, &walk, None)]
        };
        let both = [a.clone(), z.clone()];
        assert_eq!([taken(&both, a[0]), taken(&both, z[0])], [[true, false]; 2]);
        assert_eq!([taken(&both[..1], a[0]), taken(&both[1..], z[0])], [[false, true]; 2]);
        for more in [between, away] {
            let rows = [a.clone(), z.clone(), more];
            assert_eq!([taken(&rows, a[0]), taken(&rows, z[0])], [[false; 2]; 2]);
        }
    }
    /// 분기기에서 갈라진 선로의 침목은 옆 선로들의 침목이 끝난 데서 시작한다. 겹치지도, 레일 밑이 비지도 않는다.
    #[test]
    fn a_tie_fills_what_the_roads_beside_leave_bare() {
        assert_eq!(left_bare(6., &[]), Some([6. - TIE, 6. + TIE]));
        for (q, roads) in [(6., vec![4.8]), (6., vec![7.7]), (3.4, vec![1.5, 5.2]), (-2., vec![0.])] {
            let [lo, hi] = left_bare(q, &roads).unwrap();
            assert!(roads.iter().all(|x| hi <= x - TIE + 1e-9 || lo >= x + TIE - 1e-9), "{q} {roads:?}: {lo} {hi}");
            for rail in [q - 0.751, q + 0.751] {
                assert!((lo..=hi).contains(&rail) || roads.iter().any(|x| js::abs(x - rail) <= TIE), "{q} {roads:?}: {rail}");
            }
        }
        // 같은 선로이거나 두 선로의 침목이 이미 다 덮으면 놓지 않는다.
        assert_eq!(left_bare(3., &[3.]), None);
        assert_eq!(left_bare(3., &[1.8, 4.2]), None);
    }
    /// 한 선로로 모인 두 이음은 모이는 마디까지만 저마다 그리고, 그 뒤는 하나만 그린다. 빠지는 구간은 없다.
    #[test]
    fn sidings_that_come_together_are_drawn_once_from_there() {
        let join = |points: &[[f64; 2]], meets| Join { points: points.to_vec(), rise: [0.; 2], side: 1., between: false, merges: true, meets, wired: true, decks: vec![] };
        let long = join(&[[0., 12.], [40., 9.], [70., 8.], [100., 4.]], [true, false]);
        let short = join(&[[20., 14.], [40.01, 9.], [70., 8.01], [100., 4.]], [true, false]);
        let apart = join(&[[10., 20.], [60., 15.], [100., 4.]], [true, false]);
        let all = [short.clone(), long.clone(), apart];
        assert_eq!([0, 1, 2].map(|k| own_part(&all, k)), [[20., 40.01], [0., 100.], [10., 100.]]);
        // 본선에서 갈라져 나가는 쪽도 같다. 전선이 있는 것이 긴 것보다 먼저다.
        let back = |j: &Join| join(&j.points.iter().rev().map(|[d, x]| [-d, *x]).collect::<Vec<_>>(), [false, true]);
        let bare = Join { wired: false, ..back(&long) };
        assert_eq!([0, 1].map(|k| own_part(&[bare.clone(), back(&short)], k)), [[-40., 0.], [-100., -20.]]);
    }

    /// 본선보다 2.2 m 낮은 측선은 48 m에 걸쳐서는 오르지만 25 m에 걸쳐서는 오르지 못한다. 본선이 측선 쪽으로 내려오면 그만큼 완만하다.
    #[test]
    fn a_low_siding_climbs_no_steeper_than_the_yards() {
        let rail = |long: f64, fall: f64| move |d: f64| -2.2 * (1. - smoothstep(0., long, d)) - fall * d;
        assert!(gentle([0., 160.], &rail(48., 0.)));
        assert!(!gentle([0., 160.], &rail(25., 0.)));
        assert!(!gentle([0., 160.], &rail(36., 0.)) && gentle([0., 160.], &rail(36., 0.015)));
    }

    /// 측선에 이어지는 끝에서만 자갈이 넓어지고, 본선에 올라타는 끝은 그대로다.
    #[test]
    fn the_ballast_widens_only_where_a_siding_goes_on() {
        let join = Join { points: vec![[100., 0.], [140., 5.]], rise: [0.; 2], side: 1., between: false, merges: true, meets: [false, true], wired: false, decks: vec![] };
        assert_eq!([100., 120., 137.].map(|d| broadened(&join, d)), [0.; 3]);
        assert_eq!(broadened(&join, 140.), 1.);
        assert!((0.4..0.6).contains(&broadened(&join, 138.5)));
    }
}
