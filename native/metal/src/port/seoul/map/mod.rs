//! 계통마다 적는 한 지도의 자료. 옮긴 계통(`MOVED`)과 다른 계통의 선로를 함께 쓰는
//! 구간(`SHARED`)을 구간을 맡은 파일에 한 줄씩 적는다. 읽는 코드는 seoul/trunk.rs에 있다.
//! docs/rail-map.md의 "줄기" 참고.
use super::trunk::{Shared, siding};
use super::network::Legs;
use crate::course::{Course, MARGIN, Platform, STEP, Track, TrackStop};
use crate::lines::Line;
use super::rail_map::GATE;
use crate::js;
use crate::scene::turnout::{far_turnout_end, turnout_end};
use crate::warp::Warp;
use std::sync::{Arc, LazyLock};
pub mod centre;
pub mod east;
pub mod jangam;
pub mod jungnang;
pub mod l1;
mod loops;
pub mod pairs;
pub mod roads;
pub mod sinnae;
mod solo;
pub use solo::{BALGOK_FORK, balgok_cross, LAID_FROM_GANGDONG, PARTY_WALL, Lead, beside_nose, decks_meet, in_nose, lead_below, leads, leaves_trunk, level_lead, leaving_by, nose, nose_turnout, outer_end, part_ends, party, party_ends, past_nose, steady_gap, third_end, walled_mains, walls_of_gtx, widened};
mod south;
mod spread;
pub mod terminal_yards;
pub mod through;

/// 광명셔틀과 8호선.
const MOVED: &[&str] = &[
    "K8", "K1G", //
];
/// 광명셔틀은 영등포부터 구로 구내까지 1호선 급행 옆을, 거기서 금천구청까지 신창 방면의 옆을 달리다가
/// 그 완행 선로에 들어간다. 금천구청 남쪽은 지도의 선로(rail-map.json)다. 구로에서는 8·6번이 아니라
/// 9·5번 앞에, 다른 열차보다 63 m 남쪽에 선다. 뻗는 거리는 그 정차점에서 잰다.
const SHUTTLE: &[Shared] = &[
    Shared::new("K1G", "K1", "영등포", "구로").beside(l1::shuttle).reach(160., l1::YARD - SHUTTLE_STOP),
    Shared::new("K1G", "K1S", "구로", "금천구청").beside(l1::shuttle_south).levels(l1::shuttle_levels).reach(5., GATE + PARTING).taper(6.),
];
/// 지도의 선로가 시작되는 `GATE`에서 건넘선이 갈라지는 곳까지(m). 셔틀을 따로 다듬은 선은 갈라지기 앞에서 반대쪽으로
/// 6 cm 불룩하므로, 두 선이 다시 만나는 여기까지 완행 선로를 그대로 달린다.
const PARTING: f64 = 11.;
/// 광명셔틀이 구로에서 다른 열차보다 남쪽에 서는 거리(m).
pub const SHUTTLE_STOP: f64 = 63.;
/// 상행과 하행이 한 기준 선형의 차선으로 달리는 계통.
pub fn moved(key: &str) -> bool {
    [MOVED, l1::MOVED, east::MOVED, south::MOVED, solo::MOVED].iter().any(|list| list.contains(&key))
}
/// 상행과 하행이 한 기준 선형의 차선으로 달리는지. docs/rail-map.md 참고. 옮기지 않은
/// 계통은 이 폴더의 자료를 쓰지 않으므로, 검사를 마친 계통부터 하나씩 켤 수 있다.
/// `LANES=1`은 모든 계통을, `LANES=K3,K8`은 적은 계통만 옮기고 `LANES=0`은 옮기지 않는다.
///
/// 이 답은 **타는** 열차의 것이다. 장면과 자료를 짓는 코드는 `Line::shared`를 본다. 켠 노선의 장면은
/// 옆 노선이 켜졌든 꺼졌든 새 자료로 짓는다.
pub fn on(key: &str) -> bool {
    static LANES: LazyLock<Option<String>> = LazyLock::new(|| std::env::var("LANES").ok());
    match LANES.as_deref() {
        None => moved(key),
        Some("1") => true,
        Some(list) => list.split(',').any(|l| l == key),
    }
}
/// 표를 고치지 않고 구간을 시험한다. 적은 계통은 표의 줄을 쓰지 않는다. `;`로 잇는다.
/// `SHARED="K1S,K1,연천,구로;K1,K1,용산,구로,siding,300,250,급행+특급"`
/// (계통, 줄기, 첫 역, 끝 역, main 또는 siding, 앞과 뒤로 더 가는 m, 종별)
static TRIED: LazyLock<Vec<Shared>> = LazyLock::new(|| {
    let Ok(text) = std::env::var("SHARED") else { return vec![] };
    let text: &'static str = text.leak();
    let row = |row: &'static str| {
        let part: Vec<&'static str> = row.split(',').map(str::trim).collect();
        let [key, on, from, to, rest @ ..] = &part[..] else { panic!("SHARED: {row}") };
        let mut out = Shared::new(key, on, from, to);
        match rest.first() {
            None | Some(&"main") => {}
            Some(&"siding") => out.roads = siding,
            Some(other) => panic!("SHARED: no road {other}"),
        }
        for (i, reach) in out.reach.iter_mut().enumerate() {
            if let Some(metres) = rest.get(1 + i) {
                *reach = metres.parse().unwrap_or_else(|_| panic!("SHARED: {row}"));
            }
        }
        if let Some(kinds) = rest.get(3) {
            out.kinds = kinds.split('+').collect::<Vec<_>>().leak();
        }
        out
    };
    text.split(';').filter(|row| !row.trim().is_empty()).map(row).collect()
});
pub fn shared(key: &str) -> impl Iterator<Item = &'static Shared> {
    let tried = TRIED.iter().any(|s| s.key == key);
    let table = [SHUTTLE, l1::SHARED, east::SHARED, south::SHARED, solo::SHARED].into_iter().flatten();
    table.filter(move |_| !tried).chain(TRIED.iter()).filter(move |s| s.key == key)
}

/// `key`의 역에 함께 서는 다른 노선의 각역 열차. 같은 노선의 다른 운행은 빼고, 역은 따로 두고
/// 선로만 함께 쓰는 구간도 뺀다.
/// 서울역행 전철은 같은 노선이지만 행신과 강매에서 섬의 안쪽 면에 서므로, 안전문의 정차 화면과
/// 발판이 어느 방향을 타든 함께 있도록 넣는다.
pub fn guests(key: &str) -> impl Iterator<Item = &'static Shared> {
    let table = [l1::SHARED, east::SHARED, south::SHARED, solo::SHARED].into_iter().flatten();
    table.filter(move |s| s.on == key && (s.key[..2] != key[..2] || s.key == "KcS") && !s.between() && (s.kinds.is_empty() || s.kinds.contains(&"일반")))
}

/// 줄기 자신의 간격을 OSM에서 잰 값으로 고치는 자리. `own`은 지금의 식이 낸 값이고,
/// 고칠 것이 없으면 그대로 돌려준다. 계통을 맡은 파일이 답한다.
pub fn fit_gap(c: &Course, d: f64, own: f64) -> f64 {
    let fitted = match c.line.code.as_str() {
        _ if !c.line.shared => own,
        "K1" | "K1S" | "K1D" => l1::fit_gap(c, d, own),
        "Kc" | "KcS" | "KcD" | "KcN" | "Kf" | "KfG" | "Ki" => east::fit_gap(c, d, own),
        "K4" | "Kd" | "K9" | "K9X" | "Ke" => south::fit_gap(c, d, own),
        _ => solo::fit_gap(c, d, own),
    };
    terminal_yards::fit_tail(c, d, fitted)
}
/// 상행이 하행의 정차점보다 얼마나 뒤에(하행의 앞쪽으로) 서는가. 음수는 그만큼 앞이다. 두 승강장이 어긋난 인천과,
/// 긴 승강장의 저마다 앞머리 쪽에 서는 광명(OSM의 두 stop_position)에만 있다.
pub fn set_back(line: &Line, i: usize) -> f64 {
    match (line.code.as_str(), line.stops[i].code.as_str()) {
        ("K1", "161") => crate::scene::incheon_terminal::OFFSET,
        ("K1G", "P144-1") => {
            let [down, up] = crate::scene::gwangmyeong::STOPS;
            -(down + up)
        }
        _ => 0.,
    }
}
/// 열차가 통과선에서 벗어나 승강장 쪽 대피선으로 옮겨 가는 거리. 진행 방향의 오른쪽이 +다.
/// 거리 `d`와 점열은 곧게 나가는 통과선의 것이다.
pub fn aside(line: &Line, track: &Track, half: &dyn Fn(&TrackStop) -> f64, d: f64) -> f64 {
    match line.code.as_str() {
        _ if !line.shared => 0.,
        "K9" => south::aside(line, track, half, d),
        "KoS" => solo::aside(line, track, half, d),
        "Kg" | "Km" => terminal_yards::aside(line, track, d),
        "K1S" | "K1D" | "Kc" | "K6" | "Kf" => terminal_yards::lead(line, track, d),
        _ => 0.,
    }
}
pub fn fit_siding(c: &Course, d: f64, own: f64) -> f64 {
    match c.line.code.as_str() {
        _ if !c.line.shared => own,
        "K1" | "K1S" | "K1D" => l1::fit_siding(c, d, own),
        "Kc" | "KcS" | "KcD" | "KcN" | "Kf" | "KfG" | "Ki" => east::fit_siding(c, d, own),
        "K4" | "Kd" | "K9" | "K9X" | "Ke" => south::fit_siding(c, d, own),
        _ => solo::fit_siding(c, d, own),
    }
}

/// 자기 선로로 옆을 나란히 달리는 다른 계통.
pub fn beside(key: &str) -> &'static [&'static str] {
    east::BESIDE.iter().chain(l1::BESIDE).chain(south::BESIDE).chain(solo::BESIDE).find(|row| row.0 == key).map_or(&[], |row| row.1)
}
/// `other`의 선로가 `key`의 장면에서 높이 지날 때 그 축대와 상판도 옆 선로와 함께 그리는가.
pub fn carries(key: &str, other: &str) -> bool {
    matches!((key, other), ("K4", "Kd") | ("Kd", "K4") | ("K1S" | "K1D", "K4"))
}
/// 레일 높이표를 고치는 자리. `stops`는 역의 이름과 거리, `profile`은 [거리, 높이, 평평한
/// 반길이]이고 거리 순서다. 기울기 제한은 이 뒤에 걸린다.
pub fn fit_profile(key: &str, dir: f64, stops: &[(&str, f64)], profile: &mut Vec<[f64; 3]>) {
    east::fit_profile(key, dir, stops, profile);
    south::fit_profile(key, stops, profile);
    l1::fit_profile(key, dir, stops, profile);
    solo::fit_profile(key, dir, stops, profile);
    terminal_yards::fit_profile(key, dir, stops, profile);
}
/// 보통의 한도보다 급한 비탈을 두는 구간의 두 끝과 그 한도.
pub fn steep(key: &str, stops: &[(&str, f64)]) -> Option<([f64; 2], f64)> {
    south::steep(key, stops)
}
/// 안쪽 상행 선로까지의 거리. `own`은 네 선로가 좌우 대칭일 때의 값이다.
pub fn fit_far(c: &Course, d: f64, own: f64) -> f64 {
    match c.line.code.as_str() {
        _ if !c.line.shared => own,
        "K1" | "K1S" | "K1D" => l1::fit_far(c, d, own),
        "K4" | "Kd" | "K9" | "K9X" | "Ke" => south::fit_far(c, d, own),
        _ if uneven(&c.line) => east::fit_far(c, d, own),
        _ => own,
    }
}
/// 안쪽 상행 선로를 따로 적는 계통인지.
pub fn has_far(line: &Line) -> bool {
    line.shared && matches!(line.code.as_str(), "K1" | "K1S" | "K1D" | "K1G" | "K4" | "Kd" | "K9" | "K9X" | "Ke") || uneven(line)
}
/// 상행과 하행의 대피선이 서로 다른 자리에서 갈라지는 계통인지. 한쪽이 이미 본선에
/// 닿은 곳에도 다른 쪽이 남아 있다.
pub fn uneven(line: &Line) -> bool {
    line.shared && matches!(line.code.as_str(), "Kc" | "KcS" | "KcD" | "KcN" | "Kf" | "KfG" | "Ki")
}
/// 두 선로가 저마다의 노반이나 고가를 갖는 곳인가.
pub fn own_decks(c: &Course, d: f64) -> bool {
    c.line.shared && (solo::own_decks(c, d) || south::own_decks(c, d) || l1::own_decks(c, d) || climbs(c, d) || l1::dives(c, d))
}
/// 하행만 고가로 오르고 상행은 땅에 남는 곳인가. 그 끝에서 노반의 조각을 나눈다.
pub fn climbs(c: &Course, d: f64) -> bool {
    c.line.shared && (east::climbs(c, d) || l1::climbs(c, d))
}
pub fn climb_ends(c: &Course) -> Option<[f64; 2]> {
    east::climb_ends(c).or_else(|| l1::climb_ends(c)).filter(|_| c.line.shared)
}
/// 상행만 옹벽 사이로 내려가 다른 선로들의 밑을 지나는 곳인가.
pub fn dives(c: &Course, d: f64) -> bool {
    c.line.shared && l1::dives(c, d)
}
pub fn dive_ends(c: &Course) -> Option<[f64; 4]> {
    l1::dive_ends(c).filter(|_| c.line.shared)
}
/// 줄기의 안쪽에 다른 계통의 두 선로가 분기기 너머까지 이어지는 곳인가. 그 양 끝에서 조각을 나눈다.
pub fn inner_roads(c: &Course, d: f64) -> bool {
    c.line.shared && east::inner_roads(c, d)
}
pub fn inner_toes(c: &Course) -> Vec<f64> {
    if c.line.shared { east::inner_toes(c) } else { vec![] }
}
pub fn inner_ends(c: &Course) -> Vec<f64> {
    if c.line.shared { east::inner_ends(c) } else { vec![] }
}
/// 두 선로가 멀리 떨어진 저마다의 굴로 드는 곳인가.
pub fn own_bores(c: &Course, d: f64) -> bool {
    c.line.shared && (south::own_bores(c, d) || solo::own_bores(c, d))
}
/// 한 상자 굴이 그 두 굴로 갈라지는 거리와, 거기서 옆 굴까지의 거리.
pub fn bores_part(c: &Course) -> Vec<(f64, f64)> {
    if !c.line.shared {
        return vec![];
    }
    let own = south::bores_part(c).map(|d| (d, crate::scene::way::gap_at(c, d)));
    own.into_iter().chain(solo::bores_part(c)).collect()
}
/// 반대 선로의 높이에 더하는 값.
pub fn fit_rise(c: &Course, d: f64) -> f64 {
    match &*c.line.code {
        "K4" if c.line.shared => south::fit_rise(c, d),
        "K1D" if c.line.shared => l1::fit_rise(c, d),
        "K5M" if c.line.shared => solo::fit_rise(c, d),
        _ => 0.,
    }
}
/// 각역 열차의 선로가 본선에서 갈라지는 역. 맡은 파일이 `ROADS`에 점열을 적으면 기준
/// 선형이 그 선로를 지난다. 곧은 통과선은 그 기준에서 잰 `fit_siding`이 놓는다.
pub fn fit_legs(key: &str, names: &[&str], forward: &mut Legs, back: &mut Legs) {
    let rows = match key {
        "K1" | "K1S" | "K1D" => l1::ROADS,
        "Kc" | "KcS" | "KcD" | "KcN" | "Kf" | "KfG" | "Ki" => east::ROADS,
        "K4" | "Kd" | "K9" | "K9X" | "Ke" => south::ROADS,
        _ => solo::ROADS,
    };
    if key == "Kc" && names.last() == Some(&"지평") {
        east::to_jipyeong(forward.last_mut().expect("no legs"));
    }
    if key == "Kf" {
        east::from_cheongnyangni(forward, back);
    }
    if key == "K2D" && names.first() == Some(&"신도림") {
        solo::from_sindorim(forward, back);
    }
    if key == "K5M"
        && let Some(i) = names.windows(2).position(|w| w == ["강동", "둔촌동"])
    {
        solo::from_gangdong(&mut forward[i]);
    }
    if key == "Kd" && names.first() == Some(&"청량리") {
        east::suin_from_cheongnyangni(forward, back);
    }
    if key == "K7" && names.first() == Some(&"장암") {
        jangam::lay(forward, back);
    }
    if key == "KoS" {
        solo::to_dongtan(forward.last_mut().expect("no legs"));
    }
    roads::over(rows, key, names, forward, back);
    if key == "Kc" {
        through::over(names, forward, back);
    }
    if key == "K1S" || key == "K1D" {
        l1::to_seoksu(names, forward);
        l1::from_the_bay(names, forward, back);
    }
}
/// 대피선 분기기의 끝. `side`는 역에서 본 앞뒤이고, `own`은 승강장 끝에서 잰 지금의 식이다.
/// `fit_siding`이 0이 되는 자리와 같아야 분기기가 선로 위에 놓인다.
pub fn fit_turnout(c: &Course, st: &Platform, side: f64, own: f64) -> f64 {
    if let Some(toe) = refuge_toe(c, st, side, turnout_end) {
        return toe;
    }
    match c.line.code.as_str() {
        _ if !c.line.shared => own,
        "K4" | "Kd" | "K9" | "K9X" | "Ke" => south::fit_turnout(c, st, side, own),
        "K1" | "K1S" | "K1D" => l1::fit_turnout(c, st, side, own),
        "K2" | "K3" | "K5" | "K5M" | "Kh" | "KoS" => solo::fit_turnout(c, st, side, own),
        _ if uneven(&c.line) => east::fit_turnout(c, st, side, own, false),
        _ => own,
    }
}
/// 대피선에 선 열차가 지나는 분기기는 본선을 달리는 열차가 아는 자리다.
fn refuge_toe(c: &Course, st: &Platform, side: f64, end: fn(&Course, &Platform, f64) -> f64) -> Option<f64> {
    let (trunk, at) = super::trunk::refuge(c, st.d)?;
    let way = if c.track.lane.is_some() { -side } else { side };
    Some(st.d + side * js::abs(end(trunk, trunk.nearest(at), way) - at))
}
/// 반대 선로의 대피선이 갈라지는 자리. `own`은 `fit_turnout`이 낸 값이다.
pub fn fit_far_turnout(c: &Course, st: &Platform, side: f64, own: f64) -> f64 {
    if let Some(toe) = refuge_toe(c, st, side, far_turnout_end) {
        return toe;
    }
    if uneven(&c.line) { east::fit_turnout(c, st, side, own, true) } else { own }
}
/// 기준 선형의 표본마다, 배치의 선로들을 지도의 중심선으로 옮기는 셈(warp.rs). 옮길 것이 없는 노선은 None.
/// `c`는 짓는 중의 기준 선형이다. 옆 노선은 이 선형 위를 달리기도 하므로 여기서 물으면 끝없이 서로를 짓는다.
pub fn warps(c: &Course) -> Option<Arc<[Warp]>> {
    let at = |i: usize| i as f64 * STEP - MARGIN;
    let own = |i: usize| {
        // 줄기를 타는 곳에서는 줄기의 것을 쓴다(course.rs의 warps).
        if crate::seoul::trunk::shares(c, at(i)) {
            return None;
        }
        let sign = c.layout_sign(at(i));
        let mut roads = l1::own_places(c, at(i)).or_else(|| pairs::places(c, at(i)))?;
        roads.iter_mut().flatten().for_each(|x| *x *= sign);
        Some(if l1::crosses(c, at(i)) { Warp::crossing(&mut roads) } else { Warp::new(&mut roads) })
    };
    let out: Vec<Warp> = crate::spread::map(c.samples(), |i| own(i).unwrap_or_default());
    out.iter().any(Warp::moves).then(|| out.into())
}
