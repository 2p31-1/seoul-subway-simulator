//! 1호선(K1 K1S K1D)과 광명셔틀이 함께 쓰는 선로.
//!
//! 줄기는 완행 하행이다. 연천~구로~인천은 K1, 구로~신창은 K1S의 기준 선형이고, 급행은
//! 거기서 옆으로 떨어진 선로를 달린다. 떨어진 거리는 역 구내에서는 구내 모형의 배치를,
//! 역 사이에서는 OSM에서 잰 표(data/line1-spread.txt)를 따른다.
use super::Shared;
use crate::course::{Course, MARGIN, Platform, elevation};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::scene::daebang_platforms::island_span;
use crate::scene::guil::CENTRES;
use crate::scene::guro_yard::{guro_layout, guro_station};
use crate::scene::han::han_layout;
use crate::scene::turnout::platform_reach;
use crate::scene::way::{far_siding_at, gap_at, siding_at};
use crate::scene::yeongdeungpo::yeongdeungpo_layout;
use crate::scene::yongsan_north_yard::yongsan_north_pairs;
use crate::seoul::trunk::beside_view;
use crate::seoul::daebang_profile::{NORTH, SOUTH, UNDERPASS_LEVEL};
use std::sync::LazyLock;

/// 켠 계통. 한 줄에 하나.
pub const MOVED: &[&str] = &[];
/// 각역 열차의 선로가 본선에서 갈라지는 역의 점열(seoul/map/roads.rs).
pub const ROADS: &[super::roads::Road] = &[];
/// 줄기 위를 달리는 구간. 한 줄에 하나. 용산 북쪽의 급행 인상선과, 서울 급행이 달리는
/// 서울역(지상)~용산은 줄기와 다른 선로다.
pub const SHARED: &[Shared] = &[
    Shared::new("K1", "K1", "연천", "인천").only(&["경원 급행"]),
    Shared::new("K1", "K1", "연천", "남영").only(&["급행", "일반·급행선", "구로 착발"]).reach(160., NAMYEONG),
    Shared::new("K1", "K1", "용산", "동인천").beside(fast).levels(fast_levels).only(&["급행", "일반·급행선"]).reach(EXPRESS_THROAT, 160.),
    // 개봉과 오류동 사이의 건넘선에서 완행 선로로 옮긴다.
    Shared::new("K1", "K1", "용산", "개봉").beside(fast).levels(fast_levels).only(&["구로 착발"]).reach(EXPRESS_THROAT, 700.),
    Shared::new("K1", "K1", "오류동", "인천").only(&["구로 착발"]).reach(400., 160.),
    Shared::new("K1S", "K1", "연천", "구로").beside(south).levels(south_levels).only(&["일반"]).reach(160., YARD),
    Shared::new("K1S", "K1S", "연천", "신창").beside(rapid).only(&["급행", "경원 급행"]),
    Shared::new("K1S", "K1", "용산", "구로").beside(main_line).levels(main_levels).only(&["서울 급행"]).reach(MAIN_THROAT, YARD),
    Shared::new("K1S", "K1S", "가산디지털단지", "수원").beside(main_line).only(&["서울 급행"]).reach(1100., 450.),
    // 수원역 남쪽 1 km에서 완행 선로로 들어온다.
    Shared::new("K1S", "K1S", "세류", "신창").beside(rapid).only(&["서울 급행"]).reach(1600., 160.),
    Shared::new("K1D", "K1S", "의정부", "병점").beside(turnback).only(&["일반"]),
    Shared::new("K1D", "K1S", "의정부", "남영").beside(turnback).only(&["일반·급행선"]).reach(160., NAMYEONG),
    Shared::new("K1D", "K1", "용산", "구로").beside(fast).only(&["일반·급행선"]).reach(EXPRESS_THROAT, YARD),
    Shared::new("K1D", "K1S", "가산디지털단지", "병점").only(&["일반·급행선"]).reach(1100., 160.),
    Shared::new("K1S", "K1", "연천", "남영").only(&["일반·급행선"]).reach(160., NAMYEONG),
    Shared::new("K1S", "K1", "용산", "구로").beside(fast).only(&["일반·급행선"]).reach(EXPRESS_THROAT, YARD),
    Shared::new("K1S", "K1S", "가산디지털단지", "신창").only(&["일반·급행선"]).reach(1100., 160.),
];

/// 줄기에서 본 다른 선로의 좌우 거리. `[하행, 상행]`
type Pair = [f64; 2];

/// 구로의 구내 배치(guro_yard.rs)가 끝나는 곳. 역 중심에서 남쪽으로 잰 거리.
const YARD: f64 = 145.;
/// 그 배치가 시작하는 곳(신도림 북쪽).
const YARD_NORTH: f64 = -1740.;
/// 대방과 신길에서 급행 두 선로의 간격(daebang_platforms.rs).
const PITCH: f64 = 4.3;
/// 용산에서 북쪽으로 잰 거리. 급행은 600 m에서 완행과 만나고(yongsan_north_yard.rs), 거기부터
/// 완행 선로를 달린다. 본선의 표는 1100 m까지다.
const EXPRESS_THROAT: f64 = 720.;
const MAIN_THROAT: f64 = 1000.;
/// 남영에서 남쪽으로 잰 거리. 용산까지 1477 m이므로 위의 구간과 겹친다.
const NAMYEONG: f64 = 820.;
/// 거기서 OSM의 자리로 옮겨 가는 길이. 추정.
const FAN: f64 = 160.;

/// 경인선과 용산~구로의 급행 선로.
pub fn fast(c: &Course, d: f64) -> Pair {
    beside(c, d, 0)
}
/// 경부 본선. 서울 급행이 달린다.
pub fn main_line(c: &Course, d: f64) -> Pair {
    beside(c, d, 1)
}
/// 구로부터 경부선으로 가는 완행. 구로역 북쪽의 분기기에서 경인선과 갈라진다.
pub fn south(c: &Course, d: f64) -> Pair {
    let own = || [0., gap_at(c, d)];
    guro_layout(c, js::min(d, yard_end(c))).filter(|_| past_guro(c, d) < YARD + 400.).map_or_else(own, |g| [g.positions[2], g.positions[0]])
}
/// K1S의 급행. 병점에서는 완행이 서는 섬의 반대쪽 선로에 선다.
pub fn rapid(c: &Course, d: f64) -> Pair {
    // 세류 쪽 분기기부터 세마 쪽 분기기까지. OSM에서 잰 자리.
    const LOOP: [f64; 4] = [-550., -300., 75., 250.];
    onto_loop(c, d, "P157", LOOP)
}
/// K1D는 광운대에서 가운데 선로에 선다.
pub fn turnback(c: &Course, d: f64) -> Pair {
    const LOOP: [f64; 4] = [-175., -50., 125., 250.];
    onto_loop(c, d, "119", LOOP)
}
fn onto_loop(c: &Course, d: f64, code: &str, [a, b, e, f]: [f64; 4]) -> Pair {
    let gap = gap_at(c, d);
    let st = c.nearest(d);
    let t = (d - st.d) * c.dir;
    if st.stop.code != code || t <= a || t >= f {
        return [0., gap];
    }
    [siding_at(c, d) * smoothstep(a, b, t) * (1. - smoothstep(e, f, t)), gap]
}
fn past_guro(c: &Course, d: f64) -> f64 {
    guro_station(c).map_or(f64::NEG_INFINITY, |g| (d - g) * c.dir)
}
fn yard_end(c: &Course) -> f64 {
    guro_station(c).map_or(f64::INFINITY, |g| g + YARD * c.dir)
}
fn beside(c: &Course, d: f64, which: usize) -> Pair {
    // 용산 북쪽의 분기(yongsan_north_yard.rs).
    if let Some(north) = yongsan_north_pairs(c, d) {
        return north[which];
    }
    // 한강 양쪽의 구내 여섯 선로: 급행, 완행, 본선의 하행과 상행.
    if let Some(han) = han_layout(c, d) {
        let at = [0, 4][which];
        return [han.positions[at], han.positions[at + 1]];
    }
    let yard = |d: f64| guro_layout(c, d).map(|g| [[7, 5], [10, 9]][which].map(|i| g.positions[i]));
    if let Some(yard) = yard(d) {
        return yard;
    }
    let st = c.nearest(d);
    // 영등포의 3·4번이 급행, 6~8번이 본선이다.
    if at_yeongdeungpo(st, d) {
        let p = yeongdeungpo_layout(c, st, d);
        return [[3, 2], [7, 6]][which].map(|i| p[i]);
    }
    if let Some(s) = six(c, d) {
        let own = [s[2 * which], s[2 * which + 1]];
        // 대방과 신길의 가운데 섬은 OSM의 두 선로 사이보다 넓다.
        let Some(span) = island_span(c, st).filter(|_| which == 0) else { return own };
        let near = 1. - smoothstep(109., 235., js::abs(d - st.d));
        return [mix(own[0], -span - PITCH, near), mix(own[1], -span, near)];
    }
    // 구로를 지나면 경인 급행은 완행 밑을 비껴 구일에서 다시 나란해진다.
    let past = past_guro(c, d);
    if past > YARD && st.stop.code == "141" {
        let yard = yard(yard_end(c)).expect("the yard ends here");
        let out = four(c, d).filter(|_| which == 0).map_or(yard, |r| [r[0], r[1]]);
        let f = smoothstep(YARD, YARD + FAN, past);
        return [0, 1].map(|i| mix(yard[i], out[i], f));
    }
    // 네 선로 구간의 안쪽 둘. 경인선은 급행, 경부선은 본선이다.
    let inner = siding_at(c, d);
    let own = [inner, far_siding_at(c, d)];
    if st.stop.code != "142" {
        return own;
    }
    // 구일의 네 선로는 guil.rs가 실제 자리에 짓는다. 개봉 쪽에서 다른 역의 배치로 잇는다.
    let out = open(c, d);
    let there = four(c, d).map_or(own, |r| [0, 1].map(|i| mix(CENTRES[i + 1], r[i], out)));
    let f = smoothstep(500., 855., (d - st.d) * c.dir);
    [0, 1].map(|i| mix(there[i], own[i], f))
}

/// 영등포의 구내 모형이 선로를 모두 그리는 구간.
fn at_yeongdeungpo(st: &Platform, d: f64) -> bool {
    st.stop.code == "139" && js::abs(d - st.d) < 475.
}
/// 줄기의 배치를 이 열차에서 본 것. 열차가 달리는 선로가 0이 된다. 줄기를 따르지 않는
/// 곳과 줄기 자신은 None이다.
pub fn seen<const N: usize>(c: &Course, d: f64, on_trunk: &dyn Fn(&Course, f64) -> Option<[f64; N]>) -> Option<[f64; N]> {
    if let Some(lane) = &c.track.lane {
        let (map, d) = (&lane.course, lane.reference(d));
        let gap = gap_at(map, d);
        return Some(on_trunk(map, d)?.map(|x| gap - x));
    }
    let (trunk, at, own) = beside_view(c, d)?;
    Some(on_trunk(trunk, at)?.map(|x| x - own))
}
/// 이 열차가 따르는 경원·경인선 줄기(K1). 한 지도를 쓰지 않으면 None이다.
pub fn trunk_of(c: &Course) -> Option<&Course> {
    if let Some(lane) = &c.track.lane {
        return trunk_of(&lane.course);
    }
    if c.line.code == "K1" && reference(c) && c.track.trunks.is_empty() {
        return Some(c);
    }
    c.track.trunks.iter().find_map(|on| trunk_of(&on.course))
}
/// 구내 모형이 없는 노량진~신도림에서 줄기가 함께 그리는 선로: 급행 하행·상행, 본선 하행·상행.
/// 이 열차에서 본 좌우 거리와, 이 열차의 레일에서 잰 높이다.
pub fn open_roads(c: &Course, d: f64) -> Option<[[f64; 2]; 4]> {
    let x = open_axes(c, d)?;
    let y = c.frame(d).y;
    let levels = open_levels(c, d)?;
    Some(std::array::from_fn(|i| [x[i], levels[i] - y]))
}
fn open_axes(c: &Course, d: f64) -> Option<[f64; 4]> {
    if let Some(x) = seen(c, d, &open_axes) {
        return Some(x);
    }
    let [[a, b], [e, f]] = in_the_open(c, d).then(|| [fast(c, d), main_line(c, d)])?;
    Some([a, b, e, f])
}
fn open_levels(c: &Course, d: f64) -> Option<[f64; 4]> {
    if let Some(lane) = &c.track.lane {
        return open_levels(&lane.course, lane.reference(d));
    }
    if let Some((trunk, at, _)) = beside_view(c, d) {
        return open_levels(trunk, at);
    }
    let y = c.frame(d).y;
    let [a, b] = main_levels(c, d).unwrap_or([y; 2]);
    Some([y, y, a, b])
}
fn in_the_open(c: &Course, d: f64) -> bool {
    open_ends(c).is_some_and(|[a, b]| d > a && d < b) && !at_yeongdeungpo(c.nearest(d), d)
}
/// 한강 구내 모형의 끝과 구로 구내 모형의 시작.
fn open_ends(c: &Course) -> Option<[f64; 2]> {
    let han = c.track.han.as_ref().filter(|_| c.line.code == "K1" && reference(c))?;
    Some([han.noryangjin + 460., guro_station(c)? + YARD_NORTH])
}
/// 줄기의 구간을 나누는 자리.
pub fn open_limits(c: &Course) -> Vec<f64> {
    open_ends(c).map_or(vec![], Vec::from)
}

/// 안양천을 건너는 네 선로 가운데 인천행 완행만 위층으로 오른다(guro_profile.rs).
/// 급행 두 선로는 상행 완행과 같은 높이다.
pub fn fast_levels(c: &Course, d: f64) -> Option<Pair> {
    let rise = c.beside(d);
    (rise != 0.).then(|| [c.frame(d).y + rise; 2])
}
/// 구로를 지난 경부선 완행은 경인선 위로 오른다. 값은 guro_profile.rs의 것.
fn south_levels(c: &Course, d: f64) -> Option<Pair> {
    let past = past_guro(c, d);
    let from = c.frame(yard_end(c)).y;
    (past > YARD).then(|| [elevation(&[[YARD, from, 0.], [345., 26.3, 0.], [600., 26.3, 0.]], past); 2])
}
/// 경부 본선은 대방의 북쪽에서 완행과 급행 밑을 지나 동쪽으로 옮긴다(daebang_profile.rs).
fn main_levels(c: &Course, d: f64) -> Option<Pair> {
    let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).map(|s| s.d);
    let (noryangjin, daebang, singil) = (at("136")?, at("137")?, at("138")?);
    let from = noryangjin + 460.;
    if d <= from || d >= singil {
        return None;
    }
    let mouth = js::min(along(c, NORTH, daebang), along(c, SOUTH, daebang)) - 20.;
    let level = |d: f64| c.frame(d).y;
    let profile = [[from, level(from), 0.], [mouth, UNDERPASS_LEVEL, 0.], [daebang, UNDERPASS_LEVEL, 0.], [singil, level(singil), 0.]];
    Some([elevation(&profile, d); 2])
}

/// 이 선형에서 점에 가장 가까운 거리. `d`는 어림한 자리다.
fn along(c: &Course, [x, z]: [f64; 2], mut d: f64) -> f64 {
    for _ in 0..12 {
        let p = c.frame(d);
        let run = (x - p.x) * p.dx + (z - p.z) * p.dz;
        d += run;
        if js::abs(run) < 0.01 {
            break;
        }
    }
    d
}

/// 표의 한 줄. 줄기의 거리와, 거기서 잰 다른 선로의 좌우 거리.
struct Row<const N: usize> {
    d: f64,
    at: [f64; N],
}
/// 자료의 한 묶음: 이름, 첫 역 번호, 점.
struct Part {
    name: &'static str,
    code: &'static str,
    rows: Vec<Vec<f64>>,
}
static DATA: LazyLock<Vec<Part>> = LazyLock::new(|| {
    let mut parts: Vec<Part> = vec![];
    for line in include_str!("../../data/line1-spread.txt").lines().filter(|l| !l.starts_with('#')) {
        if let Some(name) = line.strip_prefix("@ ") {
            let (name, code) = name.split_once(' ').expect("a part without its station");
            parts.push(Part { name, code, rows: vec![] });
        } else {
            let row = line.split(' ').map(|v| v.parse().expect("a number")).collect();
            parts.last_mut().expect("a row before its part").rows.push(row);
        }
    }
    parts
});
/// 절대 좌표로 적은 점을 이 선형의 거리로 옮긴다. 점은 선로 위에 있고 하행 순서다.
fn project<const N: usize>(c: &Course, name: &str) -> Vec<Row<N>> {
    let mut out: Vec<Row<N>> = vec![];
    for part in DATA.iter().filter(|p| p.name == name) {
        let Some(st) = c.stations.iter().find(|s| s.stop.code == part.code) else { continue };
        let mut d = out.last().map_or(st.d, |r| js::max(r.d, st.d - 260.));
        for row in &part.rows {
            d = along(c, [row[0], row[1]], d);
            if out.last().is_none_or(|r| d > r.d + 5.) {
                out.push(Row { d, at: std::array::from_fn(|i| row[i + 2]) });
            }
        }
    }
    out
}
/// 이웃한 네 점을 지나는 매끄러운 값. 자료의 양 끝 밖에서는 None.
fn read<const N: usize>(rows: &[Row<N>], d: f64) -> Option<[f64; N]> {
    let i = rows.partition_point(|r| r.d <= d);
    if i == 0 || i == rows.len() {
        return None;
    }
    let (a, b) = (&rows[i - 1], &rows[i]);
    let run = b.d - a.d;
    let t = (d - a.d) / run;
    let slope = |k: usize, j: usize| {
        let (p, q) = (&rows[k.saturating_sub(1)], &rows[(k + 1).min(rows.len() - 1)]);
        (q.at[j] - p.at[j]) / (q.d - p.d) * run
    };
    Some(std::array::from_fn(|j| {
        let (t2, t3) = (t * t, t * t * t);
        a.at[j] * (2. * t3 - 3. * t2 + 1.) + slope(i - 1, j) * (t3 - 2. * t2 + t) + b.at[j] * (3. * t2 - 2. * t3) + slope(i, j) * (t3 - t2)
    }))
}
/// 용산~구로의 급행 하행·상행, 본선 하행·상행, 완행 상행.
pub fn six(c: &Course, d: f64) -> Option<[f64; 5]> {
    if c.line.code != "K1" {
        return None;
    }
    struct Six(Vec<Row<5>>);
    read(&c.memo.peek(|| Six(project(c, "6"))).0, d)
}
/// 네 선로 구간의 가운데 하행, 가운데 상행, 완행 상행.
fn four(c: &Course, d: f64) -> Option<[f64; 3]> {
    struct Four(Vec<Row<3>>);
    let table = || Four(if matches!(c.line.code.as_str(), "K1" | "K1S") { project(c, &c.line.code) } else { vec![] });
    read(&c.memo.peek(table).0, d)
}
/// 역의 배치는 승강장 폭으로 정해지므로 그대로 두고, 승강장을 벗어나면서 OSM의 간격으로
/// 옮겨 간다. 0이면 역의 배치, 1이면 OSM이다.
fn open(c: &Course, d: f64) -> f64 {
    let st = c.nearest(d);
    let out = js::abs(d - st.d) - platform_reach(c, st, d - st.d);
    smoothstep(24., 164., out)
}
/// 줄기의 하행 선형만 고친다. 반대 방향은 그 차선이다.
pub fn reference(c: &Course) -> bool {
    c.dir > 0. && c.track.lane.is_none() && c.track.rise.is_some()
}
/// 이 자리의 양쪽 역이 네 선로로 이어지는가. 아니면 옆 선로는 역 밖의 분기기에서 끝난다.
fn joined(c: &Course, d: f64) -> bool {
    let st = c.nearest(d);
    let next = if d > st.d { c.stations.get(st.index + 1) } else { st.index.checked_sub(1).map(|i| &c.stations[i]) };
    st.parallel && next.is_none_or(|n| n.parallel && n.siding.is_some())
}
/// 셋째 선로가 하행 승강장에만 있는 역. OSM에서 잰 셋째 선로와 상행까지의 거리.
/// 의정부 2번, 광운대 2번, 병점 2번(급행) 앞의 선로다.
fn third(st: &Platform) -> Option<Pair> {
    if st.siding.as_deref() != Some("beside") {
        return None;
    }
    match st.stop.code.as_str() {
        "110" => Some([13.8, 17.9]),
        "119" => Some([9.8, 14.8]),
        "P157" => Some([9.7, 25.3]),
        _ => None,
    }
}
/// 모형이 승강장 폭으로 정한 셋째 선로의 자리(way.rs의 `own_siding`)를 잰 값으로 늘인다.
fn third_road(st: &Platform, own: f64) -> Option<f64> {
    let [siding, _] = third(st)?;
    let width = js::min(js::max(js::or(st.width.unwrap_or(0.), 8.), 7.4), 11.4);
    Some(own * siding / (4.15 + width - 0.92))
}
/// 구일역의 `i`번째 선로 자리.
fn at_guil(c: &Course, d: f64, i: usize) -> Option<f64> {
    (c.line.code == "K1" && c.nearest(d).stop.code == "142").then_some(CENTRES[i])
}
/// 반대 선로까지의 거리. `own`은 역의 폭과 표준 간격으로 정한 값이다.
pub fn fit_gap(c: &Course, d: f64, own: f64) -> f64 {
    if !reference(c) || d < -MARGIN {
        return own;
    }
    let own = at_guil(c, d, 3).unwrap_or(own);
    // `own`은 표준 간격에 셋째 선로의 거리를 더한 값이다.
    let own = third(c.nearest(d)).map_or(own, |[siding, up]| {
        let x = siding_at(c, d);
        own + (up - siding - (own - x)) * x / siding
    });
    four(c, d).map_or(own, |[_, _, up]| mix(own, up, open(c, d)))
}
/// 네 선로 구간의 안쪽 하행까지의 거리.
pub fn fit_siding(c: &Course, d: f64, own: f64) -> f64 {
    if own == 0. || !reference(c) {
        return own;
    }
    if let Some(third) = third_road(c.nearest(d), own) {
        return third;
    }
    if !joined(c, d) {
        return own;
    }
    let own = at_guil(c, d, 1).unwrap_or(own);
    four(c, d).map_or(own, |[down, _, _]| mix(own, down, open(c, d)))
}

/// 네 선로 구간의 안쪽 상행까지의 거리.
pub fn fit_far(c: &Course, d: f64, own: f64) -> f64 {
    if !reference(c) || third(c.nearest(d)).is_some() || !joined(c, d) {
        return own;
    }
    let own = at_guil(c, d, 2).unwrap_or(own);
    four(c, d).map_or(own, |[_, inner, _]| mix(own, inner, open(c, d)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::Database;
    use std::collections::HashMap;

    /// 표는 절대 좌표이고, 나란한 두 선로는 차가 서로 닿지 않을 만큼 떨어져 있다.
    #[test]
    fn the_four_roads_keep_apart() {
        let mut parts: HashMap<&str, usize> = HashMap::new();
        for part in DATA.iter() {
            *parts.entry(part.name).or_default() += part.rows.len();
            // 구로~구일의 급행은 완행 밑을 비껴 지난다.
            for row in part.rows.iter().filter(|_| part.name != "6" && (part.name, part.code) != ("K1", "141")) {
                let [_, _, a, b, up] = row[..] else { panic!("{} {}", part.name, part.code) };
                assert!(a > 3.99 && b - a > 3.99 && up - b > 3.99, "{} {}: {row:?}", part.name, part.code);
            }
        }
        assert!(parts["K1"] > 400 && parts["K1S"] > 1500 && parts["6"] > 150, "{parts:?}");
    }
    #[test]
    fn the_curve_passes_through_the_points() {
        let rows = [0., 50., 110., 150.].map(|d| Row { d, at: [d * 0.1 + 4.] });
        for d in [0., 25., 50., 80., 149.] {
            assert!((read(&rows, d).unwrap()[0] - d * 0.1 - 4.).abs() < 1e-9, "{d}");
        }
        assert!(read(&rows, 151.).is_none() && read(&rows, -1.).is_none());
    }
    /// 줄기는 지상에서 OSM의 점마다 0.5 m 안을 지난다. 두 점 사이의 현이 아니라 점에서 잰다.
    #[test]
    fn the_trunk_follows_the_map() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut far: Vec<String> = vec![];
        for key in ["K1", "K1S"] {
            let [c, _] = db.trunk(key);
            let open = c.track.path.iter().filter(|p| p[2] > 0. && p[2] < c.length && !c.tunnel(p[2]));
            let mut count = 0;
            for &[x, z, d] in open {
                count += 1;
                let d = along(&c, [x, z], d);
                let p = c.frame(d);
                let away = js::hypot(&[x - p.x, z - p.z]);
                if away >= 0.5 {
                    let st = c.nearest(d);
                    far.push(format!("{key} {} {:+.0} m: {away:.2} m", st.stop.name, d - st.d));
                }
            }
            assert!(count > 500, "{key}: {count}");
        }
        assert!(far.is_empty(), "줄기가 OSM에서 떨어진 자리 {}곳 {far:#?}", far.len());
    }
    /// 네 선로 구간의 옆 선로가 OSM의 자리에서 얼마나 떨어졌는가. `--nocapture`로 구간마다
    /// 적는다. 승강장 옆은 섬의 폭으로 정하므로 값만 적는다.
    #[test]
    fn the_side_roads_are_measured() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for key in ["K1", "K1S"] {
            let [c, _] = db.trunk(key);
            let mut off: Vec<(&str, bool, [f64; 3])> = vec![];
            for part in DATA.iter().filter(|p| p.name == key && p.code != "141") {
                let mut d = c.stations.iter().find(|s| s.stop.code == part.code).unwrap().d;
                for row in &part.rows {
                    d = along(&c, [row[0], row[1]], d + 20.);
                    let now = [siding_at(&c, d), far_siding_at(&c, d), gap_at(&c, d)];
                    off.push((part.code, open(&c, d) == 1., std::array::from_fn(|i| js::abs(now[i] - row[i + 2]))));
                }
            }
            for part in off.chunk_by(|a, b| a.0 == b.0) {
                let most = |clear: bool, i: usize| js::max_of(part.iter().filter(|p| p.1 == clear).map(|p| p.2[i]).chain([0.]));
                let list = |clear| [0, 1, 2].map(|i| format!("{:.2}", most(clear, i))).join(" ");
                println!("{key} {} 역 사이 {} 역 {}", part[0].0, list(true), list(false));
                assert!([0, 1, 2].iter().all(|&i| most(true, i) < 0.5), "{key} {}: {}", part[0].0, list(true));
            }
        }
    }
    /// 노량진~신도림의 옆 선로는 구내 모형의 배치와 끊김 없이 이어지고 서로 닿지 않는다.
    #[test]
    fn the_open_roads_meet_the_yards() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, _] = db.trunk("K1");
        let [from, to] = open_ends(&c).expect("K1 is a trunk");
        let four = |d: f64| [fast(&c, d), main_line(&c, d)].concat();
        let mut bad: Vec<String> = vec![];
        let mut last = four(from - 200.);
        let mut d = from - 200.;
        while d < to + 400. {
            d += 1.;
            let now = four(d);
            let st = c.nearest(d);
            for (i, (p, q)) in last.iter().zip(&now).enumerate() {
                // 1 m에 0.35 m보다 급하게 비끼는 선로는 없다.
                if js::abs(p - q) > 0.35 {
                    bad.push(format!("{} {:+.0} m 선로 {i}: {p:.2} → {q:.2}", st.stop.name, d - st.d));
                }
            }
            let gap = gap_at(&c, d);
            let level = open_roads(&c, d).map_or(0., |r| r[2][1]);
            let mut all = [vec![0., gap], now[..2].to_vec(), if level > -4.6 { now[2..].to_vec() } else { vec![] }].concat();
            js::sort_by(&mut all, |a, b| a - b);
            if let Some(w) = all.windows(2).find(|w| w[1] - w[0] < 3.4) {
                bad.push(format!("{} {:+.0} m 간격 {:.2}", st.stop.name, d - st.d, w[1] - w[0]));
            }
            last = now;
        }
        assert!(bad.is_empty(), "{}곳 {:#?}", bad.len(), bad.iter().step_by(1 + bad.len() / 60).collect::<Vec<_>>());
    }
}
