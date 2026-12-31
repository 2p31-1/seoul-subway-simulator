//! 1호선(K1 K1S K1D)과 광명셔틀이 함께 쓰는 선로.
//!
//! 줄기는 완행 하행이다. 연천~구로~인천은 K1, 구로~신창은 K1S의 기준 선형이고, 급행은
//! 거기서 옆으로 떨어진 선로를 달린다. 떨어진 거리는 역 구내에서는 구내 모형의 배치를,
//! 역 사이에서는 OSM에서 잰 표(data/line1-spread.txt)를 따른다.
use super::Shared;
use super::centre::{self, Beside, centre};
use super::south::Loops;
use crate::course::{Course, MARGIN, Platform, STEP, Track, TrackStop, elevation};
use crate::js;
use crate::lines::{Line, mix, smoothstep};
use crate::scene::land::Yards;
use crate::scene::daebang_platforms::island_span;
use crate::scene::guil::CENTRES;
use crate::scene::guro_junction::run_level;
use crate::scene::guro_yard::{guro_layout, guro_player, guro_station};
use crate::scene::gyeongin_station::get_gaebong;
use crate::scene::han::han_layout;
use crate::scene::turnout::{TIP, platform_reach};
use crate::scene::way::{far_siding_at, gap_at, siding_at};
use crate::scene::wide_yards::{LOOP_FADE, outer_loops};
use crate::scene::yeongdeungpo::{yeongdeungpo_layout, yeongdeungpo_sidings};
use crate::scene::yongsan_north_yard::yongsan_north_pairs;
use crate::seoul::lanes::mapped_spread;
use crate::seoul::network::{Legs, XY};
use crate::seoul::rail_map::{GYEONGBU_ENDS, beside_line_one, road_points};
use crate::seoul::service::Run;
use crate::seoul::trunk::{REFUGE, TAPER, beside_view};
use crate::seoul::daebang_profile::{NORTH, SOUTH, UNDERPASS_LEVEL};
use crate::warp::{Warp, own_share};
use std::collections::HashMap;
use std::sync::LazyLock;

/// 켠 계통. 한 줄에 하나.
pub const MOVED: &[&str] = &["K1", "K1S", "K1D"];
/// 각역 열차의 선로가 본선에서 갈라지는 역의 점열(seoul/map/roads.rs).
pub const ROADS: &[super::roads::Road] = &[
    // 배방의 완행은 가운데 본선의 2번과 3번에 선다. 자료의 점열은 바깥 대피선을 지난다. OSM 118173327,
    // 602604380, 118175657과 602483313, 602604373, 624231880.
    super::roads::Road {
        key: "K1S",
        at: "배방",
        down: &[
            [7027.24, 87294.17], [6847.51, 87386.87], [6688.14, 87465.89], [6659.27, 87480.63], [6529.79, 87546.51], [6422.83, 87601.27],
            [6383.54, 87621.], [6308.03, 87657.86],
            // OSM의 선분 위의 점. 꺾인 자리를 곡선이 안쪽으로 지나지 않게 한다.
            [6280., 87671.9], [6237., 87693.44], [6230.3, 87696.8], [6224., 87701.18],
        ],
        up: &[
            [7025.85, 87290.47], [6845.49, 87382.58], [6696.11, 87457.31], [6421.21, 87596.97], [6384.01, 87616.35], [6306.58, 87654.34],
        ],
    },
];
/// 줄기 위를 달리는 구간. 한 줄에 하나. 용산 북쪽의 급행 인상선은
/// 줄기와 다른 선로다. 서울 급행은 서울역(지상)을 떠나 지하 구간의 입구부터 줄기 옆을 달린다.
pub const SHARED: &[Shared] = &[
    Shared::new("K1", "K1", "연천", "인천").only(&["경원 급행", REFUGE]),
    Shared::new("K1", "K1", "연천", "남영").only(&["급행", "일반·급행선", "구로 착발"]).reach(160., NAMYEONG),
    // 동인천 남쪽의 급행 선로가 완행에 닿는 곳까지다.
    Shared::new("K1", "K1", "용산", "동인천").beside(fast).levels(fast_levels).only(&["급행", "일반·급행선"]).reach(EXPRESS_THROAT, 740.),
    // 개봉과 오류동 사이의 건넘선에서 완행 선로로 옮긴다.
    Shared::new("K1", "K1", "용산", "인천").beside(guro_local).levels(fast_levels).only(&["구로 착발"]).reach(EXPRESS_THROAT, 160.),
    Shared::new("K1S", "K1", "연천", "구로").beside(south).levels(south_levels).only(&["일반"]).reach(160., YARD).taper(OFF_YARD),
    Shared::new("K1S", "K1S", "연천", "신창").beside(rapid).only(&["급행", "경원 급행"]),
    Shared::new("K1S", "K1", "남영", "구로").beside(seoul_line).levels(main_levels).only(&["서울 급행"]).reach(PORTAL, 225.),
    // 5번 승강장에 서는 상행은 구내에서만 그 선로로 들어갔다가 본선으로 돌아온다.
    Shared::new("K1S", "K1", "남영", "구로").beside(calling_line).levels(main_levels).only(&[SEOUL_CALLING]).reach(PORTAL, 225.),
    Shared::new("K1S", "K1S", "가산디지털단지", "신창").beside(limited).levels(south_main_levels).only(&["서울 급행", SEOUL_CALLING]).reach(1466., 160.),
    // 병점의 남쪽에서 갈라진 뒤까지 표(SEODONGTAN)로 적고, 거기부터 자기 선형이다.
    Shared::new("K1D", "K1S", "의정부", "병점").beside(turnback).levels(seodongtan_levels).only(&["일반"]).reach(160., SPLIT).taper(40.),
    Shared::new("K1D", "K1S", "의정부", "남영").beside(turnback).only(&["일반·급행선", SOUTH_TURN]).reach(160., NAMYEONG),
    Shared::new("K1D", "K1", "용산", "구로").beside(fast).only(&["일반·급행선"]).reach(EXPRESS_THROAT, FORK),
    Shared::new("K1D", "K1S", "가산디지털단지", "병점").beside(turnback).levels(seodongtan_levels).only(&["일반·급행선"]).reach(1100., SPLIT).taper(40.),
    // 구로에서 떠나거나 끝나는 경부선 열차는 광명셔틀과 같은 9번과 5번에 서고, 셔틀의 선로로 완행 선로에 드나든다.
    Shared::new("K1D", "K1", "용산", "구로").beside(turning).only(&[SOUTH_TURN]).reach(EXPRESS_THROAT, YARD),
    Shared::new("K1D", "K1S", "구로", "병점").beside(turned_dongtan).levels(turned_dongtan_levels).only(&[SOUTH_TURN]).reach(5., SPLIT).tapers([6., 40.]),
    // 가지에 들어선 뒤에는 각역 열차의 선형이다. 저마다 다듬으면 떠난 역이 달라 굽은 곳에서 8 cm까지 어긋난다.
    Shared::new("K1D", "K1D", "서동탄", "서동탄").only(&["일반·급행선", SOUTH_TURN]).reach(SPUR, 160.).tapers([40., TAPER]),
    Shared::new("K1S", "K1", "용산", "구로").beside(turning).only(&[SOUTH_TURN, SOUTH_TURN_FAST]).reach(EXPRESS_THROAT, YARD),
    Shared::new("K1S", "K1S", "구로", "신창").beside(shuttle_south).levels(shuttle_levels).only(&[SOUTH_TURN]).reach(5., 160.).tapers([6., TAPER]),
    Shared::new("K1S", "K1S", "구로", "신창").beside(turned_rapid).levels(shuttle_levels).only(&[SOUTH_TURN_FAST]).reach(5., 160.).tapers([6., TAPER]),
    Shared::new("K1S", "K1", "연천", "남영").only(&["일반·급행선", SOUTH_TURN, SOUTH_TURN_FAST]).reach(160., NAMYEONG),
    Shared::new("K1S", "K1", "용산", "구로").beside(fast).only(&["일반·급행선"]).reach(EXPRESS_THROAT, FORK),
    Shared::new("K1S", "K1S", "가산디지털단지", "신창").only(&["일반·급행선"]).reach(1100., 160.),
];

/// 옮겨 서는 자리의 문 쪽(+1이 오른쪽)과 승강장 번호.
pub type Berth = (f64, u32);
/// 한 역에서 한 방향의 열차가 서는 자리. `siding`은 계통의 것과 다를 때만 있다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stance {
    pub name: &'static str,
    pub down: bool,
    pub berth: Berth,
    pub siding: Option<&'static str>,
}
/// 하행 시발 열차가 각역 열차의 선로가 아닌 선로에서 떠나는 역: 그 선로와 `Berth`. 줄기의 그 역
/// 하나만 따르고, 뻗는 거리는 그 선로가 본선에 닿는 곳까지다. 각역 열차의 선형과 승강장 모형은 그대로이다.
/// 의정부와 광운대의 2번은 하행의 오른쪽, 양주의 4번은 왼쪽의 대피선이다(OSM의 정차점과 역의 승강장 표).
static STARTS: [(Shared, Berth); 6] = [
    (Shared::new("K1", "K1", "의정부", "의정부").beside(uijeongbu_second).reach(300., 520.), (-1., 2)),
    (Shared::new("K1S", "K1S", "의정부", "의정부").beside(uijeongbu_second).reach(300., 520.), (-1., 2)),
    (Shared::new("K1D", "K1S", "의정부", "의정부").beside(uijeongbu_second).reach(300., 520.), (-1., 2)),
    (Shared::new("K1S", "K1S", "광운대", "광운대").beside(gwangun_second).reach(280., 350.), (-1., 2)),
    (Shared::new("K1", "K1", "양주", "양주").beside(yangju_fourth).reach(290., 360.), (1., 4)),
    (Shared::new("K1S", "K1S", "양주", "양주").beside(yangju_fourth).reach(290., 360.), (1., 4)),
];
/// 병점에서 신창 방면 각역 열차는 급행과 같은 2번에 선다(역의 승강장 표). 1번은 서동탄행과 급행을 먼저 보내는 열차의 것이다.
static BYEONGJEOM_LOCAL: Shared = Shared::new("K1S", "K1S", "병점", "병점").beside(byeongjeom_second).reach(532.5, 287.5);
fn uijeongbu_second(c: &Course, d: f64) -> Pair {
    onto_loop(c, d, "110")
}
fn gwangun_second(c: &Course, d: f64) -> Pair {
    onto_loop(c, d, "119")
}
fn yangju_fourth(c: &Course, d: f64) -> Pair {
    onto_loop(c, d, "107")
}
fn byeongjeom_second(c: &Course, d: f64) -> Pair {
    onto_loop(c, d, "P157")
}
/// 수원에서 서는 자리. 상행은 8번, 하행은 2번이고, 뒤의 급행을 먼저 보내는 완행만 9번과 3번으로 비킨다(알려 준 것).
/// 지도에서 2번과 9번은 완행의 두 선로, 3번과 8번은 그 안쪽이다. 두 섬은 저마다 한 방향의 두 선로 사이에 있다.
const SUWON: &str = "수원";
fn at_suwon(down: bool, held: bool) -> Stance {
    let inner = down == held;
    let number = if down { 2 + u32::from(held) } else { 8 + u32::from(held) };
    Stance { name: SUWON, down, berth: (if inner { -1. } else { 1. }, number), siding: Some(if inner { "inner" } else { "outer" }) }
}
/// 그 자리로 드나드는 선로. 앞이 K1S, 뒤가 K1D의 것이다. 비키는 상행은 줄기의 선로 그대로라 줄이 없다.
static SUWON_ROADS: [Shared; 2] = [
    Shared::new("K1S", "K1S", SUWON, SUWON).beside(suwon_roads).reach(-NORTH_CROSS[1][0], CROSS[0][1]),
    Shared::new("K1D", "K1S", SUWON, SUWON).beside(suwon_roads).reach(-NORTH_CROSS[1][0], CROSS[0][1]),
];
static SUWON_HELD: [Shared; 2] = [
    Shared::new("K1S", "K1S", SUWON, SUWON).beside(suwon_held).reach(-SUWON_REFUGE[0], CROSS[1][1]),
    Shared::new("K1D", "K1S", SUWON, SUWON).beside(suwon_held).reach(-SUWON_REFUGE[0], CROSS[1][1]),
];
/// 오산, 평택, 성환의 상행과 병점의 상행에서 뒤의 급행을 먼저 보내는 완행이 비켜 서는 바깥 대피선과 그 자리. 비키지 않는 열차와
/// 급행은 줄기의 선로를 그대로 달린다. 시각표에 비키는 완행이 있는 쪽만 적었다. 뻗는 거리는 분기점보다 조금 길다.
/// 평택에서는 섬의 바깥이 1번과 8번이다. 오산과 성환도 같은 배치라 같은 번호로 보았고, 병점의 상행이 4번으로 비킨다는 것도 추정이다.
static HELD_ROADS: [(Shared, Stance); 6] = [
    (Shared::new("K1S", "K1S", "병점", "병점").beside(held_up).reach(570., 380.), held_stance("병점", false, 4)),
    (Shared::new("K1S", "K1S", "오산", "오산").beside(held_down).reach(420., 610.), held_stance("오산", true, 1)),
    (Shared::new("K1S", "K1S", "오산", "오산").beside(held_up).reach(420., 630.), held_stance("오산", false, 8)),
    (Shared::new("K1S", "K1S", "평택", "평택").beside(held_down).reach(430., 850.), held_stance("평택", true, 1)),
    (Shared::new("K1S", "K1S", "평택", "평택").beside(held_up).reach(630., 630.), held_stance("평택", false, 8)),
    (Shared::new("K1S", "K1S", "성환", "성환").beside(held_up).reach(440., 640.), held_stance("성환", false, 8)),
];
/// 섬이 본선과 대피선 사이에 있어 어느 방향이든 오른쪽 문을 연다.
const fn held_stance(name: &'static str, down: bool, number: u32) -> Stance {
    Stance { name, down, berth: (1., number), siding: Some("outer") }
}
fn held_down(c: &Course, d: f64) -> Pair {
    [held_loops(c, d).map_or(0., |[down, _]| down), gap_at(c, d)]
}
fn held_up(c: &Course, d: f64) -> Pair {
    [0., held_loops(c, d).map_or_else(|| gap_at(c, d), |[_, up]| up)]
}
/// 급행을 먼저 보내는 각역 열차만 들어가는 선로의 줄인가. 그 열차의 배경은 줄기의 땅에서 짓는다(`trunk::scenery`).
pub fn takes_refuge(row: &Shared) -> bool {
    HELD_ROADS.iter().map(|(road, _)| road).chain(&SUWON_HELD).any(|road| std::ptr::eq(road, row))
}
/// 그 가운데 줄기가 그리지 않아 지도의 측선과 이음(yard_joins.rs)이 레일을 놓는 것인가. 수원의 3번은 줄기가 그린다.
pub fn on_mapped_refuge(row: &Shared) -> bool {
    HELD_ROADS.iter().any(|(road, _)| std::ptr::eq(road, row))
}
/// 이 완행이 시각표에서 `name`에 서 있는 동안 뒤의 급행이 먼저 떠나는가.
fn held_at(name: &str, stops: &[&str], run: &Run) -> bool {
    let here = |c: &&crate::seoul::service::Call| stops.get(c.station as usize) == Some(&name);
    run.type_.starts_with("일반") && run.calls.iter().find(here).is_some_and(|c| c.pass_at.is_some_and(js::truthy))
}
/// 이 열차가 뒤의 급행을 먼저 보내려고 비켜 서는 자리. 역마다 하나이고, 비키지 않으면 없다. 줄기의 선로에 남는 병점 하행은 들지 않는다.
pub fn held_stances(key: &str, stops: &[&str], run: &Run) -> Vec<Stance> {
    let down = run.dir > 0.;
    let held = HELD_ROADS.iter().map(|(_, stance)| *stance).filter(|s| key == "K1S" && run.key == key && s.down == down && held_at(s.name, stops, run));
    held.chain((matches!(key, "K1S" | "K1D") && held_at(SUWON, stops, run)).then(|| at_suwon(down, true))).collect()
}
/// 이 열차가 한 역에서만 옮겨 서는 선로와, 역마다 서는 자리. 시간표 없이 달리는 열차는 `run`이 없다.
pub fn own_roads(key: &str, stops: &[&str], dir: f64, run: Option<&Run>) -> (Vec<&'static Shared>, Vec<Stance>) {
    let (mut rows, mut stances) = (vec![], vec![]);
    if let Some(run) = run.filter(|run| run.dir > 0.) {
        let first = run.calls.first().and_then(|c| stops.get(c.station as usize)).copied();
        let starts = STARTS.iter().filter(|(row, _)| row.key == key && first == Some(row.from));
        // 비키는 완행은 1번, 곧 줄기의 선로에 남고 급행이 2번으로 지나간다.
        let local = (key == "K1S" && run.type_.starts_with("일반") && !held_at("병점", stops, run)).then_some(&BYEONGJEOM_LOCAL);
        for (row, berth) in starts.map(|(row, berth)| (row, *berth)).chain(local.map(|row| (row, (-1., 2)))) {
            rows.push(row);
            stances.push(Stance { name: row.from, down: true, berth, siding: None });
        }
    }
    if let Some(run) = run.filter(|run| key == "K1S" && run.key == key) {
        for (row, stance) in HELD_ROADS.iter().filter(|(_, s)| s.down == (run.dir > 0.) && held_at(s.name, stops, run)) {
            rows.push(row);
            stances.push(*stance);
        }
    }
    if !matches!(key, "K1S" | "K1D") {
        return (rows, stances);
    }
    // 맞은편은 비키지 않는 열차의 자리로 둔다.
    let held = run.is_some_and(|run| held_at(SUWON, stops, run));
    let down = dir > 0.;
    stances.extend([true, false].map(|way| at_suwon(way, held && way == down)));
    // 서울 급행의 선로(`limited`)는 이미 그 자리를 지난다.
    if run.is_none_or(|run| run.type_ != "서울 급행") && (down || !held) {
        let table = if held { &SUWON_HELD } else { &SUWON_ROADS };
        rows.extend(table.iter().filter(|row| row.key == key));
    }
    (rows, stances)
}

/// 완행이 경원 급행을 먼저 보내는 역. 섬 바깥의 대피선에 선다. 군포에서는 완행이 늘 바깥에 서고, 그 남쪽의
/// 역들은 `own_roads`에 따로 적는다.
pub const DOBONGSAN: &str = "113";
/// 영등포에 서는 서울역행 급행. 7번 줄의 본선이 아니라 5번에 선다.
const SEOUL_CALLING: &str = "서울 급행 영등포 정차";
/// 구로에서 떠나거나 끝나는 경부선 열차.
pub const SOUTH_TURN: &str = "경부 구로 착발";
pub const SOUTH_TURN_FAST: &str = "경부 급행 구로 착발";
/// 구로에서 떠나는 하행이거나 구로에서 끝나는 상행이면 그 종별. 북쪽에서 와서 구로에서 끝나는 열차는 아니다.
pub fn south_turn(key: &str, stops: &[&str], run: &Run) -> Option<&'static str> {
    let end = if run.dir > 0. { run.calls.first() } else { run.calls.last() }?;
    if !matches!(key, "K1S" | "K1D") || run.calls.len() < 2 || stops.get(end.station as usize) != Some(&"구로") {
        return None;
    }
    match &*run.type_ {
        "일반" => Some(SOUTH_TURN),
        "급행" => Some(SOUTH_TURN_FAST),
        _ => None,
    }
}
/// 간격을 재는 식이 거리마다 찾는 역. 번호를 하나씩 견주어 찾는 일이 간격의 셈보다 길어 한 번만 찾는다.
struct Sought {
    /// 남영, 가산디지털단지, 금천구청, 수원의 거리.
    namyeong: Option<f64>,
    gasan: Option<f64>,
    geumcheon: Option<f64>,
    suwon: Option<f64>,
    /// 서울역(지상)의 번호.
    bay: Option<usize>,
}
fn sought(c: &Course) -> &Sought {
    let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).map(|s| s.d);
    c.shape.peek(|| Sought {
        namyeong: at("134"),
        gasan: at("P142"),
        geumcheon: at("P144"),
        suwon: at("P155"),
        bay: c.stations.iter().position(|s| at_seoul_bay(c, s)),
    })
}
/// 구로에서 떠나거나 끝나는 경부선 열차의 `Course`이면 그 승강장의 선로(guro_yard.rs의 번호).
pub fn turns_at_guro(c: &Course) -> Option<usize> {
    if !c.line.shared || !matches!(&*c.line.code, "K1S" | "K1D") {
        return None;
    }
    // 자리마다 묻는 값이라 한 번만 찾는다.
    struct Turn(Option<usize>);
    let find = || {
        let guro = c.track.stops.iter().find(|s| c.line.stops[s.i].code == "141");
        Turn(match guro.and_then(|s| s.platform.as_deref()) {
            Some("5") => Some(4),
            Some("9") => Some(8),
            _ => None,
        })
    };
    c.memo.peek(find).0
}
/// 달리는 선로를 정하는 종별. 같은 종별에서도 서는 역에 따라 선로가 다르다.
pub fn road_kind(key: &str, stops: &[&str], run: &Run) -> Option<&'static str> {
    let calls = |name: &str| run.calls.iter().any(|c| js::truthy(c.arr) && stops.get(c.station as usize) == Some(&name));
    (key == "K1S" && run.type_ == "서울 급행" && run.dir < 0. && calls("영등포")).then_some(SEOUL_CALLING)
}

/// 구로역 남쪽의 갈림(guro_junction.rs)이 끝나는 곳. 가산디지털단지까지 2566 m이다. 구로에서 돌아서는
/// 급행선 열차에게는 여기까지 급행 선로가 이어져 보인다.
const FORK: f64 = 1100.;
/// 하행 완행이 고가에서 다 내려와 본선과 같은 높이가 되는 곳. 가산디지털단지에서 북쪽으로 잰 거리.
const GASAN: f64 = 400.;

/// 수원역에서 남쪽으로 잰 건넘선의 두 끝. 상행은 OSM 625376933이 완행과 만나는 곳, 하행은
/// OSM 495578262이다.
const CROSS: [Pair; 2] = [[538., 618.], [948., 1038.]];
/// 북쪽에서 본선 하행이 완행 하행으로 건너는 자리. 서울 급행은 여기를 지나 2번에 선다. 지도의 건넘선은 -721~-676 m이고,
/// 분기기의 곡선이 되도록 양쪽으로 22 m씩 늘여 둥글렸다.
const SUWON_IN: Pair = [-743., -653.];
/// 완행 하행에서 3번으로 갈라지는 자리. 지도에서는 2번 선로를 -352 m에서 떠나 -207 m에서 3번에 닿는다.
const SUWON_REFUGE: Pair = [-352., -207.];
/// 전차선을 거는 자리가 토막 밖을 조금 본다. 그 앞에서도 갈라지기 전의 선로를 준다.
const SUWON_LEAD: f64 = 50.;
/// 북쪽에서 상행이 8번 선로를 떠나 완행 선로로 나왔다가 본선으로 건너는 자리.
///
/// 뒤의 것은 8번에서 나온 상행이 완행 상행에 붙는 자리다. 모든 상행이 지나므로 50 m이던 것을 100 m로 늘여, 가장 급한 곳의
/// 반지름이 235 m에서 515 m로 커졌다. 지도의 중심선과는 0.6 m 안에서 같다.
const NORTH_CROSS: [Pair; 2] = [[-582., -532.], [-402., -302.]];
/// 앞의 것에서 서울 급행의 상행이 지나는 길: 완행 상행에 접하는 호이고, 이 자리에서 이 반지름으로 갈라진다. 50 m 안에서 고르게 섞던
/// 때에는 본선이 다가오는 기울기에 섞는 몫이 더해져 반지름이 207 m까지 줄었다. 지도의 8번 줄은 여기서 400 m이다. 자리와 반지름은
/// 지도의 줄에서 0.42 m 안에 들고 본선의 기울기에 맞게 셈한 추정이다.
const NORTH_TURN: Pair = [-536., 450.];
/// 본선의 줄에서 그 호로 넘어가는 구간. 두 줄은 여기서 0.13 m 안에 있다.
const NORTH_ONTO: Pair = [NORTH_CROSS[0][0], -570.];
/// 옆에서 따로 달리는 계통: 병점 남쪽에서 갈라지는 서동탄 가지.
/// 광명셔틀은 영등포의 건넘선과 구로~가산디지털단지, 금천구청 남쪽에서 제 선로를 달린다.
pub const BESIDE: &[(&str, &[&str])] =
    &[("K1", &["Kc", "Kf", "KfG", "K7", "K1G"]), ("K7", &["K1"]), 
    // 줄기를 따르는 곳에서도 상행은 제 선형에서 옆 노선을 찾을 때가 있다.
    // K1은 서울 급행이 줄기를 떠난 남영 북쪽에서만 옆에 보인다(other_lines.rs의 drawn).
    ("K1S", &["K1D", "Kc", "Kf", "KfG", "K7", "K4", "K1G", "K1"]), ("K1D", &["K1S", "Kc", "Kf", "KfG", "K7", "K4", "K1G"]), ("K1G", &["K1S"])];
/// 영등포 5번을 떠난 한 선로가 본선 상행으로 가는 선로(CALL_IN)에서 갈라져 급행 하행에 닿기까지 옮겨 간 몫.
/// 영등포에서 하행으로 잰 거리이고 OSM 315166256에서 쟀다. 두 끝의 분기기는 둥글렸다.
const SHUTTLE_OUT: [Pair; 14] = [
    [538., 0.], [548., 0.008], [558., 0.045], [566., 0.1], [574., 0.16], [582., 0.23], [598., 0.37], [614., 0.51],
    [630., 0.67], [646., 0.825], [654., 0.9], [662., 0.955], [670., 0.988], [680., 1.],
];
/// 거기서 상행으로 건너가는 자리.
const SHUTTLE_CROSS: Pair = [688., 772.];
/// 광명셔틀. 영등포 5번에서 급행 선로로 나와 구로에서 9번과 5번 승강장 앞으로 갈라진다.
pub fn shuttle(c: &Course, d: f64) -> Pair {
    if let Some(g) = guro_layout(c, d).filter(|_| past_guro(c, d) > -700.) {
        return [g.positions[8], g.positions[4]];
    }
    let roads = fast(c, d);
    let Some(st) = c.stations.iter().find(|s| s.stop.code == "139") else { return roads };
    let t = (d - st.d) * c.dir;
    let [e, f] = SHUTTLE_CROSS;
    if t >= f {
        return roads;
    }
    let single = if t > CALL_ROAD[0] { calling_line(c, d)[1] } else { yeongdeungpo_layout(c, st, st.d + js::max(-474.9, js::min(474.9, d - st.d)))[4] };
    let down = mix(single, roads[0], along_table(&SHUTTLE_OUT, t));
    [down, mix(down, roads[1], smoothstep(e, f, t))]
}
/// 구로 북쪽에서 9번과 5번. 두 선로는 구내에서 급행의 하행과 상행에 합쳐진다.
fn turning(c: &Course, d: f64) -> Pair {
    guro_layout(c, d).map_or_else(|| fast(c, d), |g| [g.positions[8], g.positions[4]])
}
/// 구로를 떠나 셔틀의 선로가 완행 선로에 닿은 뒤로는 그 종별의 열차가 달리는 선로 그대로다.
fn turned_rapid(c: &Course, d: f64) -> Pair {
    if off_the_shuttle(c, d) { rapid(c, d) } else { shuttle_south(c, d) }
}
fn turned_dongtan(c: &Course, d: f64) -> Pair {
    if off_the_shuttle(c, d) { turnback(c, d) } else { shuttle_south(c, d) }
}
fn turned_dongtan_levels(c: &Course, d: f64) -> Option<Pair> {
    if off_the_shuttle(c, d) { seodongtan_levels(c, d) } else { shuttle_levels(c, d) }
}
fn off_the_shuttle(c: &Course, d: f64) -> bool {
    past_guro(c, d) >= SHUTTLE_DOWN[SHUTTLE_DOWN.len() - 1][0]
}
/// 구로 남쪽에서 신창 방면 하행까지 잰 광명셔틀의 하행(OSM 773670503, 1063621406, 311747037, 311725641)과
/// 상행(311747031, 311725637, 311725702). 하행은 1.63 km에서, 상행은 1.2 km에서 완행 선로에 들어간다.
/// 앞의 40 m는 구내 모형의 자리에서 잇는다.
const SHUTTLE_DOWN: [Pair; 60] = [
    [142., -46.], [182., -47.], [202., -47.9], [222., -49.2], [242., -50.9], [262., -52.9], [282., -55.3], [302., -58.1],
    [322., -60.94], [342., -63.5], [362., -65.73], [382., -67.4], [402., -68.4], [422., -68.6], [442., -68.2], [462., -67.],
    [482., -65.1], [502., -62.8], [522., -60.2], [542., -57.4], [562., -54.7], [582., -51.6], [602., -47.8], [622., -43.4],
    [642., -38.8], [662., -34.27], [682., -29.8], [702., -25.6], [722., -21.97], [742., -18.9], [762., -16.75], [782., -15.7],
    [802., -15.55], [822., -15.99], [842., -16.75], [862., -17.25], [882., -17.42], [902., -17.45], [922., -17.1], [942., -16.4],
    [962., -15.45], [982., -14.1], [1002., -12.5], [1022., -10.85], [1042., -9.3], [1062., -8.1], [1082., -7.28], [1102., -6.76],
    [1122., -6.5], [1142., -6.42], [1162., -6.42], [1482., -6.42], [1502., -6.3], [1516., -5.95], [1532., -5.], [1580., -1.55],
    [1592., -0.85], [1604., -0.34], [1616., -0.07], [1628., 0.],
];
const SHUTTLE_UP: [Pair; 54] = [
    [142., -15.6], [182., -15.53], [202., -15.48], [222., -15.56], [242., -15.77], [262., -16.09], [282., -16.54], [302., -17.09],
    [322., -17.67], [342., -18.1], [362., -18.5], [382., -18.98], [402., -19.35], [422., -19.45], [442., -19.19], [462., -18.63],
    [482., -17.88], [502., -17.26], [522., -16.95], [542., -16.82], [562., -16.45], [582., -15.81], [602., -14.9], [622., -13.8],
    [642., -12.88], [662., -12.19], [682., -11.37], [702., -10.3], [722., -8.83], [742., -7.01], [762., -5.02], [782., -2.95],
    [802., -0.83], [822., 1.29], [842., 3.35], [862., 5.2], [882., 6.81], [902., 8.25], [922., 9.75], [942., 11.32], [962., 12.78],
    [982., 14.1], [1002., 15.24], [1022., 16.2], [1042., 17.1], [1062., 17.85], [1082., 18.42], [1102., 18.92], [1122., 19.28],
    [1142., 19.5], [1157., 19.9], [1182., 21.58], [1202., 22.86], [1217., 23.2],
];
/// 신창 방면의 기준 선형에서 본 광명셔틀의 두 선로.
pub fn shuttle_south(c: &Course, d: f64) -> Pair {
    let past = past_guro(c, d);
    if past <= YARD {
        return guro_layout(c, d).map_or([0., gap_at(c, d)], |g| [g.positions[8], g.positions[4]]);
    }
    let up = gap_at(c, d);
    let ends = |table: &[Pair]| (past < table[table.len() - 1][0]).then(|| along_table(table, past));
    let joining = smoothstep(1182., 1217., past);
    [ends(&SHUTTLE_DOWN).unwrap_or(0.), ends(&SHUTTLE_UP).map_or(up, |x| mix(x, up, joining))]
}
/// 영등포~구로와 구로 남쪽의 갈림에서 그 두 선로를 `c`의 배치 좌표로. 앞에서는 급행 선로로 옮겨 가며 울타리와 기둥의
/// 자리를 가로지르고, 뒤에서는 모형(guro_junction.rs)이 그려 `neighbour_roads`에는 없다.
pub fn shuttle_axes(c: &Course, d: f64) -> Vec<f64> {
    if c.line.shared && c.line.code == "K1" && c.track.lane.is_none() {
        let leaves = |s: &Platform| s.stop.code == "139" && (d - s.d) * c.dir >= SHUTTLE_OUT[0][0];
        return if past_guro(c, d) < 0. && c.stations.iter().any(leaves) { shuttle(c, d).to_vec() } else { vec![] };
    }
    if !c.line.shared || !matches!(&*c.line.code, "K1S" | "K1D") {
        return vec![];
    }
    let (trunk, at) = c.track.lane.as_ref().map_or((c, d), |lane| (&*lane.course, lane.reference(d)));
    if !(YARD..1217.).contains(&past_guro(trunk, at)) {
        return vec![];
    }
    let (p, sign) = (c.frame(d), c.layout_sign(d));
    let from_here = |x: f64| {
        let q = trunk.place(at, x * trunk.layout_sign(at), 0.);
        p.flat((q.z - p.z) * p.dx - (q.x - p.x) * p.dz) * sign
    };
    shuttle_south(trunk, at).map(from_here).to_vec()
}
/// 그 높이. 하행은 옆 고가와 함께 경인선을 넘고, 상행은 그 고가 밑으로 내려간다. 추정.
pub fn shuttle_levels(c: &Course, d: f64) -> Option<Pair> {
    const DOWN: [[f64; 3]; 3] = [[YARD, 21.9, 0.], [510., 20.5, 0.], [808., 26.3, 0.]];
    const UP: [[f64; 3]; 6] = [[YARD, 21.9, 0.], [345., 26.3, 0.], [473., 26.3, 0.], [773., 19.2, 0.], [818., 19.2, 0.], [1123., 20.5, 0.]];
    let past = past_guro(c, d);
    let own = c.frame(d).y;
    (past < SHUTTLE_DOWN[SHUTTLE_DOWN.len() - 1][0]).then(|| {
        [mix(elevation(&DOWN, past), own, smoothstep(1000., 1400., past)), mix(elevation(&UP, past), own + c.beside(d), smoothstep(1123., 1217., past))]
    })
}
/// 회기의 1호선 레일. 경의중앙선 승강장과 나란히 같은 높이에 있고 대합실은 선로 위에 있다
/// (사진 25763, 3707). 값은 경의중앙선의 것이다.
pub const HOEGI: f64 = 28.6;
/// 광운대에서 신이문까지 1호선과 나란한 망우선의 레일 높이. 경춘선의 광운대 정차점(1호선의 것보다 73 m 남쪽)에서 잰 거리와
/// 1호선 표(line1_profile.rs)의 값이고, 2700 m에서 제 높이로 돌아간다.
pub const MANGU: &[(f64, f64)] = &[(877., 24.5), (1107., 24.5), (1463., 24.7), (1877., 21.9), (2388., 22.6)];

/// 이 파일의 역 표는 모두 정차점(승강장 가운데)에서 잰다. 자료의 역 점은 승강장 끝이라 28~164 m 다르다.
/// 의정부와 광운대는 본선 두 선로가 역 앞에서 벌어진다. 역에서 잰 거리와 상행까지의 간격이다.
/// 승강장 사이는 가운데 값 하나로 곧게 두고, 그 밖은 OSM을 40 m마다 읽었다.
const UIJEONGBU_UP: [Pair; 20] = [
    [-440., 4.3], [-360., 4.3], [-280., 4.3], [-240., 5.3], [-200., 8.2], [-160., 12.3], [-125., 16.1], [-110., 16.9], [-90., 16.9],
    [90., 16.9], [140., 16.9], [200., 16.1], [240., 14.9], [320., 12.1], [360., 10.7], [400., 9.2], [440., 7.4], [480., 5.6], [520., 4.6],
    [600., 4.7],
];
const GWANGUN_UP: [Pair; 17] = [
    [-520., 4.2], [-440., 4.9], [-400., 5.6], [-360., 6.7], [-320., 7.8], [-280., 10.], [-240., 12.5], [-200., 13.2], [-130., 14.7],
    [-90., 14.8], [90., 14.8], [280., 14.7], [320., 13.], [360., 9.3], [400., 5.8], [440., 4.9], [520., 5.2],
];
/// 회룡과 석계의 승강장 밖. 승강장 사이는 역 모형의 간격이다. 회룡의 섬은 실제로 북쪽이 넓어(16 m)
/// 승강장 북쪽 끝에서 3 m쯤 다르다.
const HOERYONG_UP: [Pair; 18] = [
    [-600., 4.4], [-560., 4.6], [-520., 5.2], [-480., 6.6], [-440., 8.2], [-400., 9.9], [-360., 12.], [-320., 14.1], [-280., 14.9], [-240., 15.4],
    [-200., 15.1], [-155., 12.2], [-110., 9.27], [110., 9.27], [155., 6.7], [200., 4.6], [240., 4.2], [320., 4.3],
];
const SEOKGYE_UP: [Pair; 11] = [
    [-300., 4.2], [-240., 4.3], [-200., 5.2], [-160., 8.3], [-110., 12.38], [110., 12.38], [160., 10.9], [200., 10.5], [280., 10.6], [320., 10.2],
    [360., 9.9],
];
/// 의정부 2번 앞의 셋째 선로. 상행과 4 m 떨어지게 OSM에서 최대 1.3 m 옮겼다. 북쪽 끝은
/// OSM에서 상행에 닿지만 모형은 하행에 잇는다.
const UIJEONGBU: [Pair; 18] = [
    [-290., 0.], [-240., 1.3], [-200., 4.2], [-160., 8.3], [-125., 12.], [-110., 12.8], [-90., 12.8], [90., 12.8], [140., 12.8],
    [200., 12.], [240., 10.8], [280., 9.4], [320., 8.1], [360., 6.6], [400., 4.6], [440., 2.6], [480., 0.6], [510., 0.],
];
/// 단선 구간으로 드나드는 역의 상행. 정차점에서 잰 OSM의 값이고, 0에서 두 선로가 하나가 된다.
/// 단선이 시작하는 자리는 `loop_end`에 있다. 창동은 실제로 5.7에서 7.8 m로 벌어지는 사이를 승강장
/// 옆에서 가운데 값 하나로 두었다. 분기 곡선은 반지름 200 m보다 급하지 않게 둥글렸고, 그러느라 OSM에서 전곡은 1.0 m,
/// 연천은 1.6 m까지 벗어난다. 소요산의 남쪽은 8 m로 나란하다가 1:10으로 곧게 모인다.
const YEONCHEON_UP: [Pair; 19] = [
    [60., 12.38], [105., 12.38], [112.9, 12.25], [120.9, 11.88], [128.8, 11.24], [136.8, 10.37], [144.7, 9.44], [152.6, 8.51], [160.6, 7.58], [168.5, 6.65],
    [176.5, 5.73], [184.4, 4.8], [192.4, 3.87], [200.3, 2.94], [208.2, 2.01], [216.2, 1.14], [224.1, 0.5], [232.1, 0.13], [240., 0.],
];
const JEONGOK_UP: [Pair; 19] = [
    [60., 12.38], [105., 12.38], [112.9, 12.25], [120.9, 11.88], [128.8, 11.24], [136.8, 10.37], [144.7, 9.44], [152.6, 8.51], [160.6, 7.58], [168.5, 6.65],
    [176.5, 5.73], [184.4, 4.8], [192.4, 3.87], [200.3, 2.94], [208.2, 2.01], [216.2, 1.14], [224.1, 0.5], [232.1, 0.13], [240., 0.],
];
const CHEONGSAN_UP: [Pair; 20] = [
    [-459., 0.], [-451.1, 0.1], [-443.1, 0.42], [-435.2, 0.94], [-427.3, 1.63], [-419.4, 2.32], [-411.4, 3.01], [-403.5, 3.7], [-395.6, 4.39], [-387.6, 5.08],
    [-379.7, 5.77], [-371.8, 6.46], [-363.9, 6.98], [-355.9, 7.3], [-348., 7.4], [-296., 7.1], [-236., 7.], [-176., 6.2], [-130., 4.3], [-60., 4.3],
];
const SOYOSAN_UP: [Pair; 37] = [
    [-235., 0.], [-223., 0.2], [-203., 1.1], [-183., 2.2], [-163., 3.], [-125., 3.72], [105., 3.72], [119., 3.86], [133., 4.24], [147., 4.68],
    [159., 5.04], [173., 5.43], [187., 5.77], [201., 5.99], [215., 6.07],
    [236., 6.1], [251., 6.15], [266., 6.28], [281., 6.49], [296., 6.76], [311., 7.05], [326., 7.34], [341., 7.61], [356., 7.82],
    [371., 7.95], [386., 8.], [396., 7.83], [406., 7.33], [416., 6.5], [426., 5.5], [436., 4.5], [446., 3.5], [456., 2.5],
    [466., 1.5], [476., 0.67], [486., 0.17], [496., 0.],
];
/// 남영의 섬은 OSM에서 남쪽으로 갈수록 넓어진다(10.3~11.8 m). 곧은 승강장이라 가운데 값 하나로 둔다. 표준 폭
/// 12.38 m로는 상행이 바로 옆의 경부 본선에 2.3 m까지 붙는다. 땅에 놓을 때 상행과 승강장 끝을 중심선으로 옮긴다(`yard_places`).
const NAMYEONG_UP: [Pair; 14] = [
    [-331., 6.9], [-301., 7.35], [-271., 7.9], [-241., 8.9], [-211., 9.9], [-181., 10.6], [-151., 10.9], [-105., 10.9], [105., 10.9], [151., 10.7],
    [179., 9.93], [209., 8.93], [239., 7.83], [299., 6.04],
];
const DONGDUCHEON_UP: [Pair; 7] = [[-480., 0.], [-461., 0.6], [-441., 2.1], [-421., 3.7], [-401., 4.3], [-341., 4.4], [-281., 4.9]];
const CHANGDONG_UP: [Pair; 11] = [
    [-244., 4.6], [-204., 4.7], [-164., 5.3], [-125., 6.4], [-105., 6.6], [105., 6.6], [125., 7.6], [156., 7.5], [196., 5.8], [236., 4.9],
    [276., 4.4],
];
/// 대피선이 단선에 닿는 자리. 역에서 잰 거리이고 `down`은 하행의 앞쪽이다.
pub fn loop_end(name: &str, down: bool) -> Option<f64> {
    Some(match (name, down) {
        ("연천", true) => 240.,
        ("전곡", true) => 240.,
        ("청산", false) => 459.,
        ("소요산", false) => 235.,
        ("소요산", true) => 496.,
        ("동두천", false) => 480.,
        _ => return None,
    })
}
fn up_table(code: &str) -> Option<&'static [Pair]> {
    match code {
        "100-3" => Some(&YEONCHEON_UP),
        "100-2" => Some(&JEONGOK_UP),
        "100-1" => Some(&CHEONGSAN_UP),
        "134" => Some(&NAMYEONG_UP),
        "100" => Some(&SOYOSAN_UP),
        "101" => Some(&DONGDUCHEON_UP),
        "116" => Some(&CHANGDONG_UP),
        "110" => Some(&UIJEONGBU_UP),
        "111" => Some(&HOERYONG_UP),
        "119" => Some(&GWANGUN_UP),
        "120" => Some(&SEOKGYE_UP),
        "P157" => Some(&BYEONGJEOM_UP),
        "P157-1" => Some(&SEODONGTAN_ISLAND),
        "P168" => Some(&DUJEONG_UP),
        _ => None,
    }
}
/// 자료(line1-spread.txt)의 네 선로 구간 밖에서 네 선로로 갈라졌다 모이는 역. 역에서 하행으로 잰
/// 거리와 가운데 하행, 가운데 상행, 완행 상행. OSM을 50 m마다 읽고, 가운데 두 선로의 간격만 4 m로
/// 넓혔다. 두 끝에서는 완행에 닿는다. 동인천은 남쪽만 있다.
const DONGINCHEON: [[f64; 4]; 16] = [
    [40., 11.4, 15.4, 25.], [80., 11.4, 15.4, 24.8], [120., 10.3, 14.3, 23.3], [160., 7.3, 11.8, 19.5], [200., 6.4, 11.2, 18.],
    [240., 6., 10.8, 17.1], [288., 5.5, 10.2, 15.9], [338., 5.1, 9.7, 14.9], [388., 4.6, 9.1, 13.7], [438., 4.5, 8.9, 13.4], [538., 4.3, 8.7, 13.],
    [588., 4.3, 8.9, 13.6], [638., 2.6, 9.6, 12.6], [688., 0., 8., 8.], [738., 0., 4.6, 4.6], [788., 0., 4.2, 4.2],
];
/// 두 끝의 목은 10 m마다 중심선(data/centrelines.txt)에서 쟀다. 50 m 간격으로는 북쪽의 분기점이 60 m 늦어, 땅으로 옮길 때
/// 대피선이 20 m 만에 4 m를 비켰다. 지도에서 한 선로를 함께 쓰는 곳은 표의 값도 같다(`together`).
/// 북쪽: 상행과 상행 쪽 대피선이 -378~-362 m의 OSM 624334393을 함께 쓴다. 그 북쪽의 분기기는 반지름 400 m쯤으로 둥글렸다.
/// 남쪽: 두 대피선이 +218 m에서 624255508로 모이고, +261 m에서 상행(624334433, 624334428)에 합쳐진다. 하행 쪽은 바로 거기서
/// 624334431로 갈라져 +348 m에서 하행에 닿는다. 상행 쪽은 그 뒤로 상행이다. 중심선 `l1 천안-up`은 +261 m부터 이 건넘선과
/// 624334430을 지그재그로 지나므로 거기서는 쓰지 않는다.
const CHEONAN: [[f64; 4]; 58] = [
    [-560., 0., 4.83, 4.83], [-550., 0.1, 4.87, 4.77], [-540., 0.45, 5.14, 4.67], [-530., 1.02, 5.74, 4.56], [-520., 1.57, 6.39, 4.44],
    [-510., 2.1, 7.07, 4.31], [-500., 2.58, 7.73, 4.19], [-490., 3.03, 8.34, 4.09], [-480., 3.42, 8.87, 4.02],
    [-470., 3.79, 9.29, 4.03], [-460., 4.13, 9.58, 4.17], [-450., 4.43, 9.77, 4.47], [-440., 4.72, 9.88, 5.02],
    [-430., 4.99, 9.96, 5.78], [-420., 5.28, 10.02, 6.75], [-410., 5.59, 10.12, 7.8], [-400., 5.93, 10.3, 8.83],
    [-390., 6.31, 10.33, 9.72], [-380., 6.74, 10.55, 10.43], [-370., 7.22, 11.03, 11.03], [-360., 7.75, 11.69, 11.69],
    [-350., 8.32, 12.33, 12.58], [-340., 8.93, 12.95, 13.74], [-330., 9.57, 13.59, 15.09], [-320., 10.21, 14.25, 16.51],
    [-310., 10.85, 14.89, 17.93], [-300., 11.46, 15.5, 19.24], [-290., 12.03, 16.07, 20.46],
    [-235., 14.2, 18.2, 27.9], [-185., 13.9, 17.9, 32.1],
    [-135., 13.8, 18.2, 31.9], [-85., 14., 18.5, 32.3], [-35., 14.1, 19., 32.1], [15., 14.6, 19.8, 32.1], [65., 15., 20.2, 32.1],
    [115., 15.4, 20.2, 29.9], [165., 12.14, 15.7, 21.2], [175., 12.15, 15.03, 20.1], [185., 12.23, 14.4, 19.05],
    [195., 12.2, 13.7, 17.97],
    [210., 11.69, 12.37, 15.91], [220., 10.96, 11.21, 14.12], [230., 9.99, 10.02, 12.13], [240., 8.87, 8.87, 10.09],
    [250., 7.67, 7.67, 8.18], [260., 6.48, 6.57, 6.57], [270., 5.38, 5.38, 5.38], [280., 4.41, 4.62, 4.62], [290., 3.55, 4.2, 4.2],
    [300., 2.8, 4.03, 4.03], [310., 2.13, 4.03, 4.03], [320., 1.55, 4.1, 4.1], [330., 1.04, 4.21, 4.21], [340., 0.6, 4.33, 4.33],
    [350., 0.27, 4.47, 4.47], [360., 0.07, 4.6, 4.6], [370., 0., 4.74, 4.74], [410., 0., 5.16, 5.16],
];
/// 북쪽 목은 10 m마다 중심선에서 쟀다.
const ASAN: [[f64; 4]; 25] = [
    [-316., 0., 4.1, 4.1], [-281., 0., 3.96, 3.96], [-271., 0.12, 4.11, 4.21], [-261., 0.37, 4.32, 4.7], [-251., 0.72, 4.59, 5.49],
    [-241., 1.15, 4.92, 6.57], [-231., 1.65, 5.3, 7.9], [-221., 2.2, 5.82, 9.42], [-211., 2.78, 6.38, 11.07],
    [-201., 3.38, 6.97, 12.82], [-166., 6.1, 10.1, 19.8], [-116., 11.3, 15.3, 29.4], [-66., 15.9, 19.9, 34.7], [-16., 16.2, 20.2, 35.2],
    [34., 16.4, 20.4, 35.6], [84., 16.7, 20.7, 36.1], [134., 16.9, 20.9, 36.2], [184., 16., 20., 34.9], [234., 14.3, 18.3, 32.1],
    [284., 12.4, 16.4, 26.7], [334., 8.3, 12.3, 19.9], [384., 4.1, 8.1, 12.9], [434., 1.1, 5.1, 6.9], [469., 0., 4.1, 4.1],
    [504., 0., 4.1, 4.1],
];
fn split(code: &str) -> Option<&'static [[f64; 4]]> {
    match code {
        "160" => Some(&DONGINCHEON),
        "P169" => Some(&CHEONAN),
        "P172" => Some(&ASAN),
        _ => None,
    }
}

/// 명학과 세류의 남쪽, 군포와 세마의 북쪽에서 대피선으로 그리는 본선의 길이.
const MAINS: f64 = 300.;
/// 셋째 선로의 자리: 역에서 하행으로 잰 거리와 완행 하행까지의 거리. OSM 625354989, 780908615,
/// 625354988, 625354987과 625373250에서 쟀다.
const GWANGUN: [Pair; 10] = [
    [-266., 0.], [-206., 3.6], [-156., 7.9], [-116., 9.6], [-106., 9.6], [110., 9.6], [194., 10.2], [244., 8.5], [294., 3.7], [344., 0.],
];
/// 남쪽 분기기로 모이는 +207~+248 m는 중심선에서 잰 값이다. 두 선로가 1.3 m 떨어진 데서 배치와 중심선이 0.1 m만 달라도 1번의 안쪽
/// 레일이 2번을 따라가 궤간이 0.04 m 좁아졌다.
const BYEONGJEOM: [Pair; 18] = [
    [-527.5, 0.], [-472.5, 3.6], [-392.5, 3.7], [-352.5, 4.], [-312.5, 4.8], [-272.5, 5.5], [-232.5, 6.7], [-192.5, 8.3], [-152.5, 9.4],
    [-105., 9.4], [105., 9.4], [127.5, 9.2], [167.5, 7.3], [207.5, 4.4], [227.5, 2.6], [247.5, 1.1], [267.5, 0.2],
    [279.5, 0.],
];
/// 군포의 바깥 대피선. 승강장이 없고, 완행이 서 있는 동안 급행이 지나간다. 역에서 하행으로 잰 거리와 옆 완행까지의
/// 거리다. OSM 496138765와 1201388183이 본선에서 갈라지는 점(-269, 335 m)과 각(3.2°, 3.9°)에 맞췄다. 승강장 옆은 하행이 2.9 m, 상행이 북쪽 끝에서
/// 2.5 m로 그려져 있어 두 열차가 닿으므로 4.1 m로 벌린다(추정). 상행의 가운데부터 남쪽은 지도의 간격이다.
const GUNPO: [Pair; 8] = [[-287., 0.], [-251., -0.95], [-212., -3.15], [-176., -4.1], [250., -4.1], [288., -3.2], [318., -1.2], [352., 0.]];
const GUNPO_UP: [Pair; 11] = [
    [-287., 0.], [-240., 0.65], [-190., 2.1], [-150., 3.4], [-112., 4.1], [-26., 4.1], [84., 4.9], [139., 5.8], [214., 4.], [290., 1.3],
    [352., 0.],
];
/// 두정의 상행. 역에서 하행으로 잰 거리와 하행까지의 거리를 두 선로의 중심선(data/centrelines.txt)에서 20 m마다 쟀다.
/// 승강장을 나온 상행은 경부1선의 바깥을 따라 하행에서 101 m까지 멀어졌다가 돌아온다(OSM 571156274, 624255521). 그 사이에
/// 하행이 고가로 본선을 넘으므로 상행은 본선과 엇갈리지 않는다. 승강장 옆은 역 모형의 간격이고, 그 값은 `SEODONGTAN_ISLAND`처럼
/// 승강장의 끝(105 m)보다 한 표본 바깥까지다. -80 m와 +90 m부터 휘게 두면 상행이 곧은 가장자리로 0.3 m 들어왔다. 두 끝에서
/// -180 m와 +200 m까지는 매끄럽게 잇는 값이고, 땅에 놓는 자리는 어디서나 중심선이다.
#[rustfmt::skip]
const DUJEONG_UP: [Pair; 75] = [
    [-420., 30.86], [-400., 30.48], [-380., 30.13], [-360., 29.79], [-340., 29.09], [-320., 28.35], [-300., 27.82], [-280., 27.76],
    [-260., 27.7], [-240., 28.47], [-220., 30.04], [-200., 31.89], [-180., 34.], [-160., 36.31], [-140., 38.62], [-130., 39.68], [-120., 40.37],
    [-107., 40.7], [107., 40.7], [120., 40.53], [130., 40.16], [140., 39.6], [160., 38.38], [180., 37.16], [200., 35.94], [220., 35.34],
    [240., 34.74], [260., 34.14], [280., 33.54], [300., 33.05], [320., 32.81], [340., 32.7], [360., 33.57], [380., 36.05], [400., 39.62],
    [420., 43.26], [440., 46.91], [460., 51.97], [480., 57.12], [500., 63.12], [520., 68.87], [540., 74.61], [560., 79.89], [580., 84.75],
    [600., 88.95], [620., 92.86], [640., 96.77], [660., 98.68], [680., 99.85], [700., 100.66], [720., 101.26], [740., 101.14],
    [760., 100.41], [780., 99.24], [800., 97.23], [820., 94.77], [840., 90.62], [860., 85.71], [880., 81.47], [900., 76.29], [920., 71.08],
    [940., 65.9], [960., 60.94], [980., 55.89], [1000., 50.83], [1020., 45.77], [1040., 40.55], [1060., 35.33], [1080., 29.95],
    [1100., 24.89], [1140., 15.26], [1180., 8.08], [1220., 4.83], [1260., 4.11], [1340., 4.1],
];
/// 두정의 하행 쪽과 상행 쪽 대피선이 옆 완행에서 떨어진 거리(OSM 624334370, 770547913, 624334359와 571156272). 하행 쪽은 완행에서
/// 갈라져 완행으로 돌아온다. 상행 쪽은 북쪽에서만 완행에 닿고 남쪽은 경부1선의 상행으로 이어지므로, `DUJEONG_SOUTH`부터는
/// 배경 선로가 이어받는다. 승강장 옆은 섬의 너비다. 지도의 대피선은 경부1선의 상행과 4.5 m 떨어져 나란하고 북쪽 목에서만
/// 3.2 m까지 다가간다. 섬이 지도보다 넓어 두 끝에서 본선 쪽으로 밀리므로, 목에서도 3.5 m는 떨어지게 0.2~0.4 m 물렸다.
/// 상행 쪽은 `DUJEONG_UP`에서 빼는 거리다. 두 표를 함께 고쳐야 대피선이 땅에서 제자리에 남는다.
#[rustfmt::skip]
const DUJEONG_LOOPS: [&[Pair]; 2] = [
    &[
        [-641., 0.], [-621., 0.9], [-593., 3.3], [-565., 6.2], [-545., 8.1], [-521., 9.4], [-490., 9.64], [-362., 9.64], [-213., 9.6],
        [-160., 10.7], [-120., 12.], [-95., 12.23], [110., 12.23], [140., 11.7], [173., 10.4], [191., 8.7], [209., 6.4], [235., 3.1], [253., 0.9],
        [266., 0.],
    ],
    &[
        [-262., 0.], [-240., 0.9], [-220., 2.5], [-200., 4.35], [-180., 6.35], [-158., 8.65], [-140., 10.45], [-120., 12.05], [-107., 12.23],
        [107., 12.23], [125., 12.15], [140., 11.6], [160., 9.9], [200., 7.7], [260., 6.3], [300., 5.5],
    ],
];
/// 두정의 구내가 끝나고 상행이 저만의 노반으로 떠나는 자리와, 다시 하행 옆에 닿는 자리. 역에서 하행으로 잰 거리다.
const DUJEONG_SOUTH: Pair = [300., 1190.];
/// 상행 쪽 대피선의 표를 그 끝 너머로 읽는 거리. 끝의 단면과 바로 뒤의 표본 둘이 끝값을 읽는다. 배경 선로가 여유에 걸려도
/// 이어받는 14 m(`loop_rows::after_passing`)보다 짧아야 한다.
const DUJEONG_PAST: f64 = 4.;
/// 두 선로가 저마다의 노반에 놓이는 두정 남쪽인가.
pub fn own_decks(c: &Course, d: f64) -> bool {
    let (c, d) = under(c, d).unwrap_or_else(|| c.track.lane.as_ref().map_or((c, d), |lane| (&*lane.course, lane.reference(d))));
    decks_part(c).is_some_and(|[from, to]| d > from && d < to)
}
/// 그 구간의 두 끝. 기준 선형의 거리다.
pub fn decks_part(c: &Course) -> Option<[f64; 2]> {
    let st = c.stations.iter().find(|s| s.stop.code == "P168").filter(|_| c.line.code == "K1S" && reference(c))?;
    Some(DUJEONG_SOUTH.map(|t| st.d + t))
}
/// 병점 상행. 승강장은 곧게 짓는데 OSM은 북쪽 끝이 1.7 m 가깝다.
const BYEONGJEOM_UP: [Pair; 19] = [
    [-552.5, 16.3], [-512.5, 17.6], [-472.5, 20.2], [-432.5, 19.9], [-392.5, 19.5], [-352.5, 19.4], [-312.5, 20.1], [-272.5, 20.9],
    [-232.5, 22.2], [-192.5, 24.], [-152.5, 25.2], [-105., 25.2], [105., 25.2], [127.5, 24.9], [167.5, 23.9], [207.5, 21.4], [247.5, 17.8],
    [287.5, 16.], [367.5, 15.4],
];

/// 병점에서 서동탄으로 갈라지는 두 선로: 역에서 잰 거리, 하행과 상행의 좌우 거리. 상행의
/// 승강장 앞은 OSM에서 11.5 m 더 바깥의 선로지만 모형은 신창에서 오는 열차와 한 선로에 세운다.
/// 상행은 275 m부터만 이 표를 쓰고, 그 앞은 `seodongtan_link`의 길이다.
const SEODONGTAN: [[f64; 3]; 7] = [
    [172.5, 0., 32.], [207.5, -1.6, 27.1], [247.5, -4.1, 22.2], [287.5, -4.7, 20.5], [327.5, -5.4, 20.9], [367.5, -5.2, 24.],
    [407.5, -5.3, 27.7],
];
const SPLIT: f64 = 367.5;
/// 3번에서 서동탄 상행으로 가는 길. OSM에서는 145 m에서 본선을 떠나 217 m에서 4번의 선로와 합치고, 232 m에서 본선으로 가는
/// 대피선과 갈라진다. 두 선로가 평면으로 엇갈리는 곳은 없다. 차례로 본선을 떠나는 곳, 본선과 4번의 선로 사이를 곧게 가는 구간,
/// 대피선과 한 선로인 구간, 표에 닿는 곳. 지도의 마디는 분기기의 각이 꺾여 있어 앞뒤로 늘렸다. 하행의 굽음까지 더해 8 m의 현으로
/// 재면 가장 급한 데가 본선을 떠나는 곳에서 R 200 m, 대피선에 합치는 곳에서 R 175 m쯤이다. 140 m에서 떠나면 앞의 것이 R 130 m다.
const LINK: [f64; 6] = [132., 170., 178., 230., 231., 275.];
/// 대피선과 한 선로로 달린 서동탄 상행이 거기서 갈라지기 시작하는 곳. 병점에서 잰 거리.
pub const LINK_PARTS: f64 = LINK[4];
/// 그 곧은 구간에서 하행까지. OSM은 25.2~25.3 m다.
const LINK_ROAD: f64 = 25.3;
/// 서동탄에서 북쪽으로 잰 가지의 길이. 병점에서 500 m쯤까지다.
const SPUR: f64 = 1700.;
/// 거기부터 서동탄 하행에서 잰 상행까지의 거리(OSM 476268644, 476268643). 상행은 경부선의 서쪽으로
/// 나가 다섯 선로를 가로지른 뒤 하행 옆으로 온다. 0점은 병점이고, 끝에서는 표준 간격에 이어진다.
const SEODONGTAN_UP: [Pair; 17] = [
    [327.5, 26.7], [367.5, 29.1], [407.5, 33.2], [447.5, 37.4], [487.5, 42.4], [527.5, 45.2], [567.5, 44.9], [607.5, 44.], [647.5, 43.],
    [687.5, 40.2], [727.5, 35.2], [767.5, 30.], [807.5, 24.4], [847.5, 16.9], [887.5, 9.2], [927.5, 5.1], [967.5, 4.],
];
/// 서동탄 상행이 경부선 밑으로 내려갔다 올라오는 구간과, 그 가운데의 굴(OSM 476268643의 양 끝).
/// 병점에서 잰 거리.
pub const DIVE: [f64; 2] = [287.5, 957.5];
pub const BORE: [f64; 2] = [561.5, 681.5];
/// 서동탄 하행의 레일에서 상행의 레일까지. 상행은 병점에서 596~658 m에 경부선 네 선로 밑을 지난다.
/// 깊이는 굴의 높이 5.6 m에 경부선 노반의 두께를 더한 추정이다. 588~618 m에서 평평하고, 거기서부터
/// 하행과 5 m까지 가까워지는 958 m까지 28‰로 오른다. 하행이 오르는 동안 상행도 오르므로 658 m에서도
/// 6.7 m 아래다. 비탈의 길이는 기울기가 30‰를 넘지 않게 정한 추정이다.
pub fn dive(t: f64) -> f64 {
    const FLOOR: f64 = 18.15;
    let [near, .., far] = BESIDE_GYEONGBU;
    let points = [[near.0, near.1, 0.], [BESIDE_GYEONGBU[1].0, BESIDE_GYEONGBU[1].1, 0.], [far.0, far.1, 0.], [SEODONGTAN_STOP.0, SEODONGTAN_STOP.1, 0.]];
    let down = |t: f64| elevation(&points, js::max(near.0, t));
    let up = [[DIVE[0], near.1, 0.], [587.5, FLOOR, 0.], [617.5, FLOOR, 0.], [DIVE[1], down(DIVE[1]), 0.]];
    if t > DIVE[0] && t < DIVE[1] { elevation(&up, t) - down(t) } else { 0. }
}
/// 서동탄역까지의 거리와 하행 레일의 높이(line1_profile.rs).
const SEODONGTAN_STOP: (f64, f64) = (2170.5, 27.5);
/// 서동탄 앞의 단선(OSM 625380184). 서동탄의 정차점에서 북쪽으로 잰 두 끝이다.
pub const SEODONGTAN_LONE: [f64; 2] = [733., 424.];
/// 자료의 두 방향은 모두 섬의 서쪽 선로(OSM 838518598)로 들어간다. 열차의 오른쪽에 섬이 보이는 영상(t-geiZME6lo
/// 336초)에 맞춰 하행은 섬의 동쪽 선로(625380188)로 보낸다. 그 열차가 동쪽 선로에 섰다는 것은 추정이다. 분기기의
/// 마디(6171.6, 40882.3)는 앞뒤 12 m로 나눠 꺾임을 던다. 끝점은 자료의 끝점과 나란한 자리다.
pub fn into_seodongtan(leg: &mut Vec<[f64; 2]>) {
    const FORK: [f64; 2] = [6171.6, 40882.3];
    const EAST: [[f64; 2]; 9] = [
        [6161.61, 40875.65], [6182.15, 40888.01], [6204.5, 40900.1], [6219.01, 40908.67], [6300.94, 40959.35], [6374.23, 40993.51],
        [6401.68, 41006.71], [6426.1, 41021.06], [6534.83, 41090.06],
    ];
    let at = leg.iter().position(|p| js::hypot(&[p[0] - FORK[0], p[1] - FORK[1]]) < 0.5).expect("the fork at Seodongtan");
    leg.truncate(at);
    leg.extend(EAST);
}
/// 서동탄 하행에서 잰 상행. 북쪽의 건넘선(OSM 625380193)에서 하행과 하나가 되었다가 섬의 북쪽에서 다시 갈라진다.
/// 두 선로는 승강장 옆에서 12~16 m로 벌어지는데, 곧은 승강장이라 가운데 값 하나로 둔다. 상행은 OSM에서 2.6 m까지 벗어난다.
/// 가운데 값은 승강장의 끝(105 m)보다 한 표본(2 m) 바깥부터다. 그보다 안에서 휘기 시작하면 상행의 선로가 곧은 가장자리에서 벗어난다.
#[rustfmt::skip]
const SEODONGTAN_ISLAND: [Pair; 37] = [
    [-870., 4.3], [-850., 4.4], [-830., 4.4], [-815., 4.2], [-803., 3.6], [-793., 2.75], [-783., 1.95], [-773., 1.2], [-763., 0.6], [-753., 0.2],
    [-743., 0.03], [-733., 0.], [-424., 0.], [-414., 0.2], [-404., 0.9], [-394., 1.8], [-384., 2.7], [-374., 3.4], [-360., 4.04], [-340., 4.57],
    [-320., 5.1], [-300., 5.63], [-280., 6.15], [-260., 6.7], [-240., 7.5], [-220., 8.35], [-200., 9.15], [-180., 10.15], [-160., 11.46], [-150., 12.2],
    [-140., 12.93], [-130., 13.62], [-124., 14.02], [-118., 14.35], [-112., 14.55], [-107., 14.6], [160., 14.6],
];
fn from_byeongjeom(c: &Course, d: f64) -> Option<f64> {
    c.stations.iter().find(|s| s.stop.code == "P157").map(|s| (d - s.d) * c.dir)
}
/// 서동탄 가지가 경부선의 줄기를 떠난 뒤인가. 줄기의 본선을 달리는 장거리 열차는 여기로 들어오지 않는다.
pub fn on_spur(c: &Course, d: f64) -> bool {
    // 열차의 앞뒤를 재는 간격만큼 먼저 끝낸다.
    const LEAD: f64 = 6.;
    let (home, at) = c.track.lane.as_ref().map_or((c, d), |lane| (&*lane.course, lane.reference(d)));
    c.line.shared && home.line.code == "K1D" && from_byeongjeom(home, at).is_some_and(|t| t > SPLIT - LEAD)
}
/// 반대 선로의 높이에 더하는 값.
pub fn fit_rise(c: &Course, d: f64) -> f64 {
    from_byeongjeom(c, d).filter(|_| c.line.code == "K1D").map_or(0., dive)
}
/// 병점의 줄기를 함께 달리는 동안의 높이. 상행만 내려가기 시작한다.
fn seodongtan_levels(c: &Course, d: f64) -> Option<Pair> {
    let down = from_byeongjeom(c, d).map(dive).filter(|y| *y != 0.)?;
    let y = c.frame(d).y;
    Some([y, y + down])
}
/// 구로의 갈림을 지난 신창 하행이 고가에서 내려오는 동안 상행과 본선이 땅 위에 남는 구간. 끝에서는
/// 높이차가 0.3 m다. 서동탄행은 그 줄기를 달리고, 광명셔틀의 하행도 그 옆에서 함께 내려온다. 기준 선형의 거리다.
pub fn climb_ends(c: &Course) -> Option<[f64; 2]> {
    if !matches!(&*c.line.code, "K1S" | "K1D" | "K1G") || !reference(c) {
        return None;
    }
    Some([guro_station(c)? + FORK, gasan(c)? - GASAN - 35.])
}
/// 그 앞부분의 고가(OSM 311725666, 광명셔틀은 311747037)가 끝나는 곳. 신창 하행을 따라 구로에서 1457 m다.
/// 콘크리트 거더와 둥근 교각이 선 트인 고가이고(영상 7IZCumA9B_c 201~210초), 그 뒤는 비탈이다.
pub fn viaduct_end(c: &Course) -> Option<f64> {
    let [a, z] = climb_ends(c)?;
    let end = along(c, [-8664.8, 8266.9], a + 1457. - FORK);
    (a..z).contains(&end).then_some(end)
}
pub fn on_viaduct(c: &Course, d: f64) -> bool {
    viaduct_end(c).is_some_and(|end| d < end) && climbs(c, d)
}
pub fn climbs(c: &Course, d: f64) -> bool {
    let (c, d) = c.track.lane.as_ref().map_or((c, d), |lane| (&*lane.course, lane.reference(d)));
    climb_ends(c).is_some_and(|[a, z]| (a..z).contains(&d))
}
/// 구로 남쪽의 갈림을 지난 뒤의 광명셔틀 상행인가. 하행이 신창행 고가 옆과 비탈을 달리는 동안에도 두 방향은
/// 하행에서 지은 같은 장면을 본다.
pub fn past_the_fork(c: &Course, d: f64) -> bool {
    let Some(lane) = c.track.lane.as_ref().filter(|_| c.line.shared && (c.line.code == "K1G" || turns_at_guro(c).is_some())) else { return false };
    let (c, d) = (&*lane.course, lane.reference(d));
    // 구내 모형이 끝나는 곳을 품은 조각부터.
    past_guro(c, d) >= FORK - 60. && gasan(c).is_some_and(|at| d < at)
}
/// 상행이 저만의 길로 내려가 있는 곳인가.
pub fn dives(c: &Course, d: f64) -> bool {
    let at = c.track.lane.as_ref().map_or(d, |lane| lane.reference(d));
    dive_ends(c).is_some_and(|[a, .., z]| at > js::min(a, z) && at < js::max(a, z))
}
/// 그 길과 굴의 양 끝. 기준 선형의 거리다.
pub fn dive_ends(c: &Course) -> Option<[f64; 4]> {
    let c = c.track.lane.as_ref().map_or(c, |lane| &lane.course);
    let st = c.stations.iter().find(|s| s.stop.code == "P157").filter(|_| c.line.code == "K1D")?;
    Some([DIVE[0], BORE[0], BORE[1], DIVE[1]].map(|t| st.d + t * c.dir))
}
/// 서동탄 하행은 경부선 옆을 떠날 때까지 경부선과 같은 높이로 달린다. 신창 계통의 높이표가 그
/// 자리에서 내는 값이다. 병점에서 잰 거리.
const BESIDE_GYEONGBU: [(f64, f64); 3] = [(367.5, 24.8), (557.5, 24.62), (727.5, 25.85)];
/// 회기에서 청량리 쪽으로 잰 거리와 레일 높이. 지상의 경원선으로 가는 선로가 갈라지는 마디(OSM 405047381과
/// 405403207)까지는 1호선도 경의중앙선과 같은 높이이고, 거기서부터 굴로 내려간다.
const BESIDE_GYEONGWON: [(f64, f64); 6] = [(200., 28.15), (300., 27.68), (400., 27.22), (500., 26.76), (600., 26.3), (702.7, 25.82)];
pub fn fit_profile(key: &str, dir: f64, stops: &[(&str, f64)], profile: &mut Vec<[f64; 3]>) {
    // 경의중앙선과 경춘선도 회기를 지나지만 갈라진 뒤에 내려가지 않는다.
    if let Some((_, stop)) = stops.iter().find(|s| s.0 == "회기").filter(|_| key.starts_with("K1")) {
        profile.extend(BESIDE_GYEONGWON.map(|(t, y)| [stop + dir * t, y, 0.]));
        profile.sort_by(|a, b| a[0].total_cmp(&b[0]));
    }
    // 서울역(지상)에서 떠나는 서울 급행. 줄기를 떠난 뒤에도 `main_levels`와 같은 비탈로 서울역에 오른다. 정차역 목록은
    // 어느 열차나 같으므로 서울역의 높이로 가린다.
    let level = |name: &str| {
        let at = stops.iter().find(|s| s.0 == name)?.1;
        profile.iter().find(|p| p[0] == at).map(|p| p[1])
    };
    let mains = key == "K1S" && level("서울역").zip(level("남영")).is_some_and(|(seoul, namyeong)| seoul > namyeong);
    if let Some((_, at)) = stops.iter().find(|s| s.0 == "남영").filter(|_| mains) {
        if let Some(level) = profile.iter().find(|p| p[0] == *at).map(|p| p[1]) {
            profile.push([at - dir * LEVEL_NORTH, level, 0.]);
            profile.sort_by(|a, b| a[0].total_cmp(&b[0]));
        }
        return;
    }
    // 완행도 건넘선과 셋째 선로가 이어지는 데까지는 본선과 같은 높이다. 거기서 1,406 m의 굴 어귀(OSM)까지 고르게
    // 내려간다. 남영을 떠나는 상행의 영상(p3wff0ANmMo)에서 111초(1,030 m쯤)의 왼쪽은 풀이고 120초(1,190 m쯤)에야 벽이
    // 선다. 거리는 건넘선과 굴 어귀 사이를 고르게 나눈 추정이고, 높이도 거기에 맞춘 추정이다.
    if let Some((_, at)) = stops.iter().find(|s| s.0 == "남영") {
        if let Some(level) = profile.iter().find(|p| p[0] == *at).map(|p| p[1]) {
            profile.extend([(LEVEL_NORTH, 0.), (1190., 2.8)].map(|(t, down)| [at - dir * t, level - down, 0.]));
            profile.sort_by(|a, b| a[0].total_cmp(&b[0]));
        }
    }
    let Some((_, stop)) = stops.iter().find(|s| s.0 == "병점").filter(|_| key == "K1D") else { return };
    profile.extend(BESIDE_GYEONGBU.map(|(t, y)| [stop + dir * t, y, 0.]));
    profile.sort_by(|a, b| a[0].total_cmp(&b[0]));
}
/// 서동탄 가지에서 줄기를 떠난 뒤 상행까지의 거리.
fn seodongtan_gap(c: &Course, d: f64, own: f64) -> Option<f64> {
    if c.line.code != "K1D" {
        return None;
    }
    let st = c.stations.iter().find(|s| s.stop.code == "P157")?;
    let t = (d - st.d) * c.dir;
    let [from, to] = [SEODONGTAN_UP[0][0], SEODONGTAN_UP[SEODONGTAN_UP.len() - 1][0]];
    (t > from && t < to).then(|| mix(along_table(&SEODONGTAN_UP, t), own, smoothstep(to - 40., to, t)))
}

/// 줄기에서 본 다른 선로의 좌우 거리. `[하행, 상행]`
pub type Pair = [f64; 2];

/// 구로의 구내 배치(guro_yard.rs)가 끝나는 곳. 역 중심에서 남쪽으로 잰 거리.
pub const YARD: f64 = 145.;
/// 그 배치가 시작하는 곳(신도림 북쪽).
const YARD_NORTH: f64 = -1740.;
/// 대방과 신길에서 급행 두 선로의 간격(daebang_platforms.rs).
const PITCH: f64 = 4.3;
/// 용산에서 북쪽으로 잰 거리. 급행은 470 m에서 완행과 만나고(yongsan_north_yard.rs), 거기부터
/// 완행 선로를 달린다. 본선의 표는 1100 m까지다.
const EXPRESS_THROAT: f64 = 720.;
/// 남영에서 1호선 지하 구간의 입구까지. 그 남쪽에서는 1호선의 장면도 옆에 나란한 경부 본선을 제 선로로 그린다.
pub const PORTAL: f64 = 950.;
/// 그 북쪽 끝에 걸친 X자 건넘선(OSM 380059557, 428893916)이 본선에서 갈라지는 마디. 건넘선은 배경 선로로 남는다.
const SCISSORS: f64 = 909.3;
/// 남영에서 북쪽으로 잰 거리. 완행의 건넘선(OSM 309151505, 834~913 m)과 상행에서 갈라지는 두 선로(496108972는 836 m,
/// 309151503은 925 m)가 여기까지 완행 바로 옆에 있으므로 완행과 본선의 높이가 같다.
const LEVEL_NORTH: f64 = 1040.;
/// 남영 북쪽 760~975 m, 건넘선과 측선이 갈라지는 구내의 장면 좌표(z). 남영을 서지 않는 급행에는 그 역이 없을 수 있어
/// 자리로 정한다. 그림에서 땅이 팬 자리를 덮는 범위다.
const NORTH_FLAT: Pair = [1850., 2065.];
/// 그 구내의 땅이 닿는 북쪽 끝(z). 완행은 남영에서 `LEVEL_NORTH`를 지나 내려가므로, 그 너머의 땅까지 구내의 높이로 두면
/// 흙이 내려간 레일 위로 올라온다.
pub const FLAT_END: f64 = NAMYEONG_Z - LEVEL_NORTH;
/// `d`가 그 구내인가. 선로들이 한 높이로 나란하므로 땅도 용산 구내처럼 평평하다.
pub fn flat_north(c: &Course, d: f64) -> bool {
    if !c.line.shared || !matches!(c.line.code.as_str(), "K1" | "K1S" | "K1D") {
        return false;
    }
    let p = c.frame(d);
    p.z > NORTH_FLAT[0] && p.z < NORTH_FLAT[1] && js::abs(p.x + 595.) < 40.
}
/// 완행 상행에서 갈라지는 그 두 선로가 본선이나 완행의 여유를 벗어날 때까지의 마디(OSM). 장면 좌표다.
const LEADS: [&[[f64; 2]]; 2] = [
    &[[-590.9, 1989.], [-593.1, 1963.], [-595.2, 1935.], [-597.7, 1902.], [-598.9, 1874.]],
    &[[-590.8, 1900.], [-592.9, 1868.], [-595.2, 1832.], [-595.5, 1823.], [-594.9, 1791.], [-594.6, 1775.]],
];
/// 서울 급행의 장면에서, 급행의 두 길 바로 옆이라 여유에 걸리지만 실제로 있는 선로의 마디(OSM): 상행 본선, X자
/// 건넘선에서 급행이 달리지 않는 갈래, 완행 상행에서 갈라진 선로의 북쪽. 줄기의 북쪽 끝에서 급행의 길을 벗어날 때까지다.
const BESIDE_BAY: [&[[f64; 2]]; 3] = [
    &[[-607.3, 1885.5], [-607.6, 1870.1], [-607.8, 1854.7], [-608.1, 1839.3], [-608.3, 1824.3], [-608.5, 1809.3], [-608.7, 1794.4], [-608.8, 1780.2], [-608.9, 1766.1]],
    &[[-603.1, 1916.3], [-604.2, 1898.8], [-605.4, 1881.4], [-606.3, 1867.3], [-607.2, 1853.3], [-608.1, 1839.3]],
    &[[-598.9, 1874.2], [-599.3, 1857.7], [-599.2, 1842.1], [-599., 1826.4], [-599.2, 1812.], [-599.3, 1797.7], [-598.9, 1787.6], [-598.6, 1777.6]],
];
/// 남영 북쪽에서 서쪽 본선의 바깥을 4 m쯤 떨어져 달리는 선로의 마디(OSM). z 2345.5부터 남쪽은 고가 모형의 KTX 연결선이다.
const WEST_ROAD: &[[f64; 2]] = &[
    [-615.1, 2099.8], [-614.4, 2237.], [-614.3, 2269.5], [-614.1, 2309.6], [-613.3, 2345.5], [-613.1, 2511.4], [-613.5, 2676.7], [-613.3, 2708.3], [-613., 2797.],
];
/// 남영 북쪽(z 2057~2396)에서 두 본선 사이의 선로와 서쪽 본선 바깥의 선로로 드나드는 갈래의 마디(OSM). 차례로 하행의 두 건넘선
/// (428889989, 428889996), 상행의 건넘선(380059560), 상행이 가운데 선로와 갈라지는 자리부터의 가운데 선로(428893917), 상행과 서쪽
/// 선로를 잇는 두 건넘선(428889991, 380059555)이다. 본선의 여유에 걸려, 가운데 선로에는 끝 칸 둘만 동강으로 남고 북쪽 85 m가 비었다.
/// 첫 마디가 본선에 닿는 끝이다.
const MIDDLE_ROADS: [&[[f64; 2]]; 6] = [
    &[[-601.9, 2219.8], [-606.3, 2125.3]],
    &[[-600.4, 2395.6], [-603.3, 2345.6], [-605.3, 2311.8], [-605.7, 2303.6]],
    &[[-610.3, 2204.], [-605.8, 2285.1]],
    &[[-606.5, 2056.7], [-606.3, 2125.3]],
    &[[-610.9, 2156.7], [-614.4, 2237.]],
    &[[-609.8, 2322.2], [-610.9, 2309.9], [-614.3, 2269.5]],
];
/// 그 가운데 선로의 다음 칸(OSM 428893917). 두 본선에서 3.4 m쯤이라 `between_mains`의 간격에 2 cm 모자란다.
const MIDDLE_NEXT: &[[f64; 2]] = &[[-606.3, 2125.3], [-606.2, 2141.7]];
/// 용산 북쪽 구내 모형의 끝(yongsan_north_yard.rs). 그 앞에서 표의 값으로 옮긴다.
const NORTH_YARD: Pair = [-1250., -1100.];
/// 그 구내에서 완행 두 선로의 간격(OSM 308993740, 317153983). 용산에서 하행으로 잰 거리다. 구내 모형이 놓는 선로와
/// 같은 점에서 쟀고, 한강 구간의 표(scene/han.rs `NORTH_GAP`)가 시작하는 자리까지다.
#[rustfmt::skip]
const NORTH_YARD_GAP: [Pair; 20] = [
    [-1100., 5.51], [-1080., 5.04], [-1060., 4.56], [-1040., 4.23], [-1020., 4.28], [-1000., 4.46], [-980., 4.42], [-960., 4.23], [-940., 4.09],
    [-920., 4.14], [-900., 4.27], [-880., 4.39], [-860., 4.62], [-820., 4.74], [-800., 4.94], [-780., 5.2], [-760., 5.11], [-740., 4.97],
    [-710., 4.7], [-650., 4.7],
];
/// 남영에서 남쪽으로 잰 거리. 용산까지 1477 m이므로 위의 구간과 겹친다.
const NAMYEONG: f64 = 820.;
/// 거기서 OSM의 자리로 옮겨 가는 길이. 추정.
const FAN: f64 = 160.;

/// 경인선과 용산~구로의 급행 선로.
pub fn fast(c: &Course, d: f64) -> Pair {
    beside(c, d, 0)
}
/// 구로에서 떠나거나 끝나는 완행. 개봉까지 급행 선로를 달리고 그 남쪽의 건넘선(gyeongin_station.rs)에서
/// 완행 선로로 옮긴다.
pub fn guro_local(c: &Course, d: f64) -> Pair {
    let over = get_gaebong(c).map_or(0., |plan| plan.turn(d));
    if over == 1. {
        return [0., gap_at(c, d)];
    }
    let [down, up] = fast(c, d);
    [mix(down, 0., over), mix(up, gap_at(c, d), over)]
}
/// 구로 남쪽에서 K1의 하행부터 경부 본선의 하행과 상행까지(OSM 772081521, 589960561). 서울 급행의 자료는
/// 구로에서 K1의 자리에서 시작하므로, 제자리에 돌아온 뒤까지 이 표를 따른다.
const MAINS_SOUTH: [[Pair; 17]; 2] = [
    [
        [145., -51.1], [160., -51.35], [175., -51.9], [190., -52.8], [205., -54.2], [225., -56.5], [245., -59.3], [265., -62.2],
        [285., -65.9], [305., -70.6], [325., -75.7], [345., -81.8], [365., -88.8], [385., -97.5], [405., -108.2],
        [425., -121.6], [445., -139.8],
    ],
    [
        [145., -46.3], [160., -46.85], [175., -47.5], [190., -48.45], [205., -49.7], [225., -51.5], [245., -54.2], [265., -57.6],
        [285., -61.5], [305., -66.2], [325., -71.4], [345., -77.6], [365., -84.7], [385., -93.5], [405., -104.2],
        [425., -117.3], [445., -135.5],
    ],
];
/// 경부 본선. 서울 급행이 달린다.
pub fn main_line(c: &Course, d: f64) -> Pair {
    let past = past_guro(c, d);
    if c.line.code == "K1" && past > YARD && c.nearest(d).stop.code == "141" {
        return MAINS_SOUTH.map(|table| along_table(&table, past));
    }
    beside(c, d, 1)
}
/// 서울역(지상)에 드나드는 서울 급행의 두 선로. 상행은 X자 건넘선으로 하행의 본선에 옮겨 타고, 거기부터 서울역까지는
/// 두 방향이 한 선로를 쓴다(OSM의 두 운행 관계가 같은 길을 지난다).
fn seoul_line(c: &Course, d: f64) -> Pair {
    let [down, up] = main_line(c, d);
    [down, down + merged(c, d, up - down).unwrap_or(up - down)]
}
/// 그 건넘선(OSM 428893916)의 마디의 z와, 거기서 하행 본선까지의 거리. 북쪽 끝에서는 두 선로가 한 점에 모이고,
/// 남쪽 끝에서는 상행 본선에 닿는다. 장면마다 배경 선로로 놓이는 칸과 같은 마디다.
const MERGE: [Pair; 6] = [[1839., 0.], [1853.1, 0.68], [1867.2, 1.38], [1881.4, 2.09], [1898.8, 2.9], [1916.3, f64::NAN]];
/// 같은 갈래의 마디(지도의 x, z). 1호선의 완행 장면에서는 이것도 배경 선로로 놓인다.
const MERGE_ROAD: &[[f64; 2]] = &[[-603.6, 1839.], [-604.2, 1853.1], [-604.8, 1867.2], [-605.4, 1881.4], [-606.1, 1898.8], [-606.8, 1916.3]];
/// 마디의 꺾인 자리를 둥글리는 길이. 텅레일이 벌어지는 자리이고, 지도의 꺾은선에서 3 cm 안이다.
const MERGE_EASE: f64 = 4.;
/// 그 마디들까지의 거리. 남영을 지나는 하행 선형이면 줄기든 서울 급행이든 같은 점에서 잰다.
fn merge_at(c: &Course) -> Option<[f64; 6]> {
    struct Found(Option<[f64; 6]>);
    let find = || {
        let namyeong = c.stations.iter().find(|s| s.stop.code == "134").filter(|_| c.dir > 0.)?;
        // 남영에서 이 마디들까지는 선로가 거의 남북으로 곧다.
        Some(MERGE.map(|[z, _]| along(c, [toward_seoul(z), z], namyeong.d - (NAMYEONG_Z - z))))
    };
    c.memo.peek(|| Found(find())).0
}
/// 남영의 정차점의 z.
const NAMYEONG_Z: f64 = 2825.;
/// 서울역(지상)에서 떠나는 서울 급행의 하행 선형인가. 두 방향이 승강장 선로 하나를 쓴다.
pub fn from_seoul(c: &Course) -> bool {
    c.dir > 0. && seoul_bay(c).is_some()
}
/// 하행 본선에서 그 상행까지의 거리. `open`은 두 본선의 간격이고, 건넘선의 남쪽에서는 None이다.
fn merged(c: &Course, d: f64, open: f64) -> Option<f64> {
    let at = merge_at(c)?;
    if d >= at[5] + MERGE_EASE / 2. {
        return None;
    }
    // 마디 앞뒤의 비탈이 `MERGE_EASE`에 걸쳐 바뀌는 꺾은선.
    let bend = |at: f64| {
        let t = js::max(0., js::min(1., (d - at) / MERGE_EASE + 0.5));
        if d >= at + MERGE_EASE / 2. { d - at } else { MERGE_EASE / 2. * t * t }
    };
    let far = |i: usize| if i == 5 { open } else { MERGE[i][1] };
    let (mut out, mut before) = (0., 0.);
    for i in 0..6 {
        let slope = if i == 5 { 0. } else { (far(i + 1) - far(i)) / (at[i + 1] - at[i]) };
        out += (slope - before) * bend(at[i]);
        before = slope;
    }
    Some(out)
}
/// 서울역(지상) 2번 승강장의 북쪽 끝에서 남영 북쪽의 하행 본선까지, 두 방향의 서울 급행이 함께 달리는 선로의
/// 마디(OSM). z, 지도의 x, 레일의 x다. 지도의 좌표는 0.1 m로 반올림한 꺾은선이라, 마디에서 0.21 m 안을 지나고
/// 반지름이 220 m보다 큰 곡선으로 고르게 폈다. 급행의 선형과 어느 장면의 배경 선로나 이 곡선 하나를 쓴다.
#[rustfmt::skip]
const BAY: [[f64; 3]; 45] = [
    [1333.9, -573., -573.014], [1339.6, -573., -572.984], [1349.2, -572.9, -572.903], [1365.8, -572.7, -572.683], [1382.4, -572.4, -572.424],
    [1399., -572.2, -572.197], [1415.6, -572., -571.998], [1432.2, -571.8, -571.781], [1448.8, -571.5, -571.529], [1465.5, -571.3, -571.269],
    [1482.2, -571., -571.02], [1498.9, -570.8, -570.808], [1515.5, -570.6, -570.603], [1533., -570.3, -570.302], [1550.5, -570., -569.915],
    [1568., -569.7, -569.757], [1582.4, -570.1, -570.217], [1595.6, -571.5, -571.29], [1608.2, -572.8, -572.909], [1619.7, -574.9, -574.913],
    [1635.4, -578.3, -578.349], [1649.4, -581.8, -581.773], [1663.5, -585.3, -585.155], [1673.2, -587.3, -587.319], [1682.9, -589.3, -589.362],
    [1683.9, -589.5, -589.568], [1697.1, -592.2, -592.187], [1707., -594., -594.01], [1716.8, -595.7, -595.643], [1733.6, -598., -597.966],
    [1751.5, -599.8, -599.879], [1763.7, -600.9, -600.962], [1775.9, -602., -601.849], [1788.7, -602.5, -602.519], [1801.4, -602.9, -602.971],
    [1814.1, -603.3, -603.29], [1826.6, -603.5, -603.49], [1839., -603.6, -603.563], [1852.8, -603.5, -603.518], [1866.5, -603.4, -603.417],
    [1883.1, -603.3, -603.306], [1899.7, -603.2, -603.2], [1916.3, -603.1, -603.04], [1932.9, -602.8, -602.859], [1951.8, -602.8, -602.801],
];
/// 1·2번 섬의 가운데(OSM). 급행이 서는 자리로 본 것은 추정이다.
const BAY_STOP: f64 = 1441.7;
/// 끝의 자갈 무더기가 시작하는 z. 레일은 그 밑으로 2.3 m 더 들어가 OSM의 선로 끝(1333.9)에서 끝난다.
const BAY_END: f64 = 1336.2;
/// 끝 너머의 헛선로를 굴로 치는 자리까지 정차점에서의 거리. 역사 밑이라 땅과 건물을 헛선로가 깎지 않는다.
pub const BAY_BACK: f64 = BAY_STOP - 1305.;
/// 서울 급행이 드나드는 서울역(지상)의 승강장. 두 방향이 선로 하나를 쓴다.
pub fn seoul_bay(c: &Course) -> Option<&Platform> {
    if c.line.code != "K1S" {
        return None;
    }
    sought(c).bay.map(|i| &c.stations[i])
}
pub fn at_seoul_bay(c: &Course, s: &Platform) -> bool {
    c.line.shared && c.line.code == "K1S" && s.stop.code == "133" && s.layout.as_deref() == Some("stacked")
}
/// 급행의 선로가 끝난 자리와 시청 사이의 헛선로인가. 그려지지 않으므로 땅을 깎거나 덮지 않는다.
pub fn past_bay(c: &Course, d: f64) -> bool {
    let Some(s) = seoul_bay(c) else { return false };
    let back = (s.d - d) * c.dir;
    let before = c.stations.iter().map(|o| (s.d - o.d) * c.dir).filter(|t| *t > 1.).fold(f64::INFINITY, js::min);
    back > BAY_STOP - BAY[0][0] + 12. && back < before
}
/// 그 선로의 북쪽 끝과, 거기서 선로 밖을 향한 방향.
pub fn bay_end(c: &Course) -> Option<[f64; 2]> {
    let out = -c.dir;
    seoul_bay(c).map(|s| [s.d + out * (BAY_STOP - BAY_END), out])
}
/// 그 선로가 `z`에서 지나는 x. 표의 밖은 끝의 기울기로 곧게 늘인다.
pub fn toward_seoul(z: f64) -> f64 {
    let last = BAY.len() - 1;
    let slope = |k: usize| {
        let (p, q) = (BAY[k.saturating_sub(1)], BAY[js::min((k + 1) as f64, last as f64) as usize]);
        (q[2] - p[2]) / (q[0] - p[0])
    };
    if z <= BAY[0][0] {
        // 끝의 두 마디 사이는 반올림에 흔들린다. 승강장의 기울기를 쓴다.
        return BAY[0][2] + (z - BAY[0][0]) * (BAY[8][2] - BAY[0][2]) / (BAY[8][0] - BAY[0][0]);
    }
    if z >= BAY[last][0] {
        return BAY[last][2] + (z - BAY[last][0]) * slope(last);
    }
    let i = BAY.partition_point(|p| p[0] <= z);
    let ([a, _, p], [b, _, q]) = (BAY[i - 1], BAY[i]);
    let (run, u) = (b - a, (z - a) / (b - a));
    let (u2, u3) = (u * u, u * u * u);
    p * (2. * u3 - 3. * u2 + 1.) + slope(i - 1) * run * (u3 - 2. * u2 + u) + q * (3. * u2 - 2. * u3) + slope(i) * run * (u3 - u2)
}
/// 서울 급행의 자료는 지상의 승강장이 아니라 지하의 1호선 정차점(z 1240.4와 971.4)에서 시작하고 끝난다. 서는 자리를
/// 2번 승강장의 가운데로 옮긴다. 열차가 다니지 않는 그 북쪽은 승강장의 방향으로 곧게 늘여, 지하의 1호선과 겹치지
/// 않게 한다.
pub fn from_the_bay(names: &[&str], forward: &mut Legs, back: &mut Legs) {
    let Some(i) = names.iter().position(|n| *n == "서울역").filter(|&i| i > 0 && i < forward.len()) else { return };
    let node = |p: &XY| js::hypot(&[p[0] + 570.6, p[1] - 1515.5]) < 1.;
    let j = names.len() - 1 - i;
    if !forward[i].get(1).is_some_and(node) || !back[j - 1].iter().rev().nth(1).is_some_and(node) {
        return;
    }
    let point = |z: f64| [toward_seoul(z), z];
    let platform: Vec<XY> = [BAY_STOP, 1460., 1490.].map(point).to_vec();
    let beyond: Vec<XY> = [730., 930., 1130., 1330., 1380., BAY_STOP].map(point).to_vec();
    forward[i].splice(..1, platform.iter().copied());
    let last = back[j - 1].len() - 1;
    back[j - 1].splice(last.., platform.iter().rev().copied());
    // 시청을 나온 200 m는 1호선의 것이다.
    let near = |p: &XY| p[1] < 200.;
    forward[i - 1].retain(near);
    forward[i - 1].extend(&beyond);
    back[j].retain(near);
    back[j].splice(..0, beyond.iter().rev().copied());
}
/// 고르게 다듬은 급행의 하행을 그 곡선에 놓는다. 승강장의 북쪽 끝에서 100 m에 걸쳐 제 선형으로 돌아가고, 남쪽은
/// 줄기가 이어받는다.
pub fn hold_bay(line: &Line, track: &Track, x: &mut [f64], z: &[f64]) {
    let bay = |s: &TrackStop| line.stops[s.i].code == "133" && s.layout.as_deref() == Some("stacked");
    if !line.shared || line.code != "K1S" || !track.stops.iter().any(bay) {
        return;
    }
    for (x, &z) in x.iter_mut().zip(z) {
        if z > BAY[0][0] - 100. && z < BAY[BAY.len() - 1][0] {
            let to = toward_seoul(z);
            if js::abs(*x - to) < 6. {
                *x = mix(*x, to, smoothstep(BAY[0][0] - 100., BAY[0][0], z));
            }
        }
    }
}
/// 경부선, 경인선, 경원선의 완행 하행을 제 중심선에 놓는다. 연천~회기와 남영~인천은 `K1`, 구로의 갈림을 지난 뒤는 `K1S`의 기준 선형이다. 표본마다
/// 옆으로만 옮기므로 거리로 적은 것은 그대로다.
pub fn hold_centre(line: &Line, track: &Track, x: &mut [f64], z: &mut [f64]) {
    /// 구로 앞에서 경인선 완행이 경부2선을 떠나는 자리와, 신창 방면이 구로의 구내를 나온 자리.
    const LEAVES: f64 = -260.;
    const APART: f64 = 300.;
    const EASE: f64 = 200.;
    /// 중심선의 두 끝에서 옮겨 오는 길이.
    const END: f64 = 100.;
    let at = |code: &str| track.stops.iter().find(|s| line.stops[s.i].code == code).map(|s| s.d);
    let Some(guro) = at("141").filter(|_| line.shared) else { return };
    let (from, to) = match line.code.as_str() {
        "K1" => (at("134").unwrap_or(guro), guro + LEAVES),
        "K1S" => {
            // 서울 급행은 구로의 구내에서 경부1선으로 나온다. 가산 앞에서 줄기에 닿기까지는 완행의 중심선에 놓지 않는다.
            let limited = track.trunks.iter().filter(|on| on.course.line.code == "K1S").find_map(|on| on.start_of("서울 급행"));
            (limited.unwrap_or(guro + APART), f64::INFINITY)
        }
        _ => return,
    };
    // 연천 너머에서는 그 중심선이 시작하는 자리(223 m)까지 온전히 따라가 지도의 선로에 넘긴다(terminal_yards.rs). 곧은 연장에서
    // 옮겨 오면 본선이 130 m부터 지도의 선로를 떠났다.
    let past_yeoncheon = !crate::material::WEB_LOOK && at("100-3").is_some();
    let (xs, zs) = (x.to_vec(), z.to_vec());
    let mut hold = |line: &str, name: &str, weight: &dyn Fn(f64) -> f64| {
        let road = centre(line, name);
        let whole = past_yeoncheon && line == "gyeongwon";
        // 중심선에 처음 닿은 표본과 그 자리.
        let mut first = None;
        let mut last: Option<f64> = None;
        for i in 3..xs.len() - 3 {
            let w = weight(i as f64 * STEP - MARGIN);
            if w == 0. {
                last = None;
                continue;
            }
            let at = [xs[i], zs[i]];
            let (u, v) = (xs[i + 3] - xs[i - 3], zs[i + 3] - zs[i - 3]);
            let run = js::hypot(&[u, v]);
            let way = [u / run, v / run];
            let Some((s, off)) = centre::across(road, last.map_or_else(|| road.nearest(at), |s| s + STEP), at, way) else {
                // 중심선이 시작하기 전이면 더 가 보고, 끝났으면 그만둔다.
                if last.is_none() {
                    continue;
                }
                break;
            };
            last = Some(s);
            first = first.or(Some((i, s)));
            let w = w * smoothstep(0., END, if whole { road.length() - s } else { js::min(s, road.length() - s) });
            x[i] -= way[1] * off * w;
            z[i] += way[0] * off * w;
        }
        // 중심선이 시작하기 전은 그 방향으로 곧게 늘인다.
        if let Some((n, s)) = first.filter(|_| whole) {
            let p = road.at(s);
            for i in 0..n {
                let run = (n - i) as f64 * STEP;
                (x[i], z[i]) = (p.x - p.dx * run, p.z - p.dz * run);
            }
        }
    };
    // 병점에서는 완행이 본선을 떠나 1번에 선다. 갈라지기 전과 다시 만난 뒤의 두 선은 같은 way다.
    let aside = at("P157").filter(|_| line.code == "K1S").map(|st| BYEONGJEOM_ROAD.map(|t| st + t));
    let aside = |d: f64| aside.map_or(0., |[a, z]| smoothstep(0., 60., js::min(d - a, z - d)));
    hold("gyeongbu", "main2-down", &|d| smoothstep(0., EASE, js::min(d - from, to - d)) * (1. - aside(d)));
    hold("gyeongbu", "byeongjeom-1", &aside);
    // 경원선은 연천부터 굴에 들기 전까지다.
    if line.code == "K1" {
        hold("gyeongwon", "down", &|_| 1.);
    }
    // 경부2선을 떠난 뒤의 경인선 완행 하행. 인천의 승강장 앞에서 끝난다.
    if let Some(incheon) = at("161").filter(|_| line.code == "K1") {
        hold("gyeongin", "local-down", &|d| smoothstep(to - EASE, to, d) * smoothstep(0., END, incheon - 120. - d));
    }
}
/// 지도의 꺾은선으로 적힌 그 선로를 곡선의 짧은 칸으로 바꾼다. 거기서 갈라지는 선로의 끝점도 함께 옮겨 이어 둔다.
pub fn bend_bay(mut yards: Yards) -> Yards {
    const PIECE: f64 = 4.;
    let node = |x: f64, z: f64| BAY.iter().position(|p| js::abs(p[0] - z) < 0.06 && js::abs(p[1] - x) < 0.06);
    let (from, to) = ((BAY[0][0] / 250.).floor() as i32, (BAY[BAY.len() - 1][0] / 250.).floor() as i32);
    for cell in (from..=to).map(|k| (-3, k)) {
        let Some(rows) = yards.get_mut(&cell) else { continue };
        let mut out: Vec<[f64; 4]> = Vec::with_capacity(rows.len());
        for &[x, z, u, v] in &**rows {
            let (a, b) = (node(x, z), node(u, v));
            let on = |k: Option<usize>, x: f64, z: f64| k.map_or([x, z], |k| [toward_seoul(BAY[k][0]), BAY[k][0]]);
            let ([x, z], [u, v]) = (on(a, x, z), on(b, u, v));
            if a.zip(b).is_none_or(|(a, b)| a.abs_diff(b) != 1) {
                out.push([x, z, u, v]);
                continue;
            }
            let n = js::max(1., ((v - z).abs() / PIECE).ceil());
            let point = |k: f64| {
                let z = if k == n { v } else { z + (v - z) * k / n };
                [toward_seoul(z), z]
            };
            for k in js::range(0., n) {
                let ([a, b], [e, f]) = (point(k), point(k + 1.));
                out.push([a, b, e, f]);
            }
        }
        *rows = out.into();
    }
    yards
}
/// 서울 급행이 서울역(지상)을 떠나 두 방향의 선로가 갈라지는 자리까지의 거리. 하행의 선형에서 잰다.
pub fn seoul_parting(path: &[[f64; 2]]) -> f64 {
    let ([z, _], mut best, mut run) = (MERGE[0], (f64::INFINITY, 0.), 0.);
    let x = toward_seoul(z);
    for w in path.windows(2) {
        let (dx, dz) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
        let length = js::hypot(&[dx, dz]);
        let t = js::max(0., js::min(1., ((x - w[0][0]) * dx + (z - w[0][1]) * dz) / js::max(length * length, 1e-9)));
        let far = js::hypot(&[w[0][0] + dx * t - x, w[0][1] + dz * t - z]);
        if far < best.0 {
            best = (far, run + length * t);
        }
        run += length;
    }
    best.1
}
/// 영등포에서 하행으로 잰 거리와, 서울역행 본선에서 5번으로 가는 선로가 거기서 벌어진 몫. 구내 배치의 끝(475 m)이 1이다.
/// OSM 315166250과 783577233에서 쟀고, 673 m의 분기기는 둥글렸다. 신길 쪽에서는 배치의 5번 줄이 스스로 본선에 합쳐진다.
const CALL_IN: [Pair; 14] = [
    [475., 1.], [493., 0.916], [513., 0.832], [533., 0.745], [553., 0.661], [582., 0.543], [602., 0.46], [613., 0.424],
    [623., 0.383], [633., 0.308], [653., 0.152], [665., 0.067], [673., 0.029], [690., 0.],
];
/// 영등포에 서는 서울 급행. 상행이 신도림 쪽에서 본선을 떠나 5번에 서고, 신길 쪽에서 돌아온다.
fn calling_line(c: &Course, d: f64) -> Pair {
    let [down, up] = seoul_line(c, d);
    let Some(st) = c.stations.iter().find(|s| s.stop.code == "139") else { return [down, up] };
    let t = (d - st.d) * c.dir;
    if t <= -475. || t >= CALL_IN[CALL_IN.len() - 1][0] {
        return [down, up];
    }
    let yard = yeongdeungpo_layout(c, st, st.d + js::max(-474.9, js::min(474.9, d - st.d)));
    [down, up + (yard[4] - yard[6]) * along_table(&CALL_IN, t)]
}
/// 연결 선로를 그리는 구간. 구내 모형의 끝부터, 본선의 레일에서 4 cm 벌어지는 텅레일의 끝까지다.
const CALL_ROAD: Pair = [475., 685.];
/// 줄기에서 그 구간의 두 끝.
fn calling_ends(c: &Course) -> Option<Pair> {
    if !c.line.shared || c.line.code != "K1" || !reference(c) {
        return None;
    }
    let st = c.stations.iter().find(|s| s.stop.code == "139")?;
    Some(CALL_ROAD.map(|t| st.d + t))
}
/// 그 연결 선로. 완행의 장면이 본선과 함께 그리므로 어느 열차에서나 보인다. 이 열차에서 본 좌우 거리다.
pub fn calling_road(c: &Course, d: f64) -> Option<f64> {
    // 경부선 계통의 상행은 그 하행을 거쳐 줄기에 이르므로 두 번 옮겨 본다.
    fn axis(c: &Course, d: f64) -> Option<[f64; 1]> {
        seen(c, d, &axis).or_else(|| calling_ends(c).filter(|[a, z]| d > *a && d < *z).map(|_| [calling_line(c, d)[1]]))
    }
    axis(c, d).map(|[x]| x)
}
/// 영등포의 구내 모형이 끝나는 곳에서 측선 둘이 본선에 붙기까지. 영등포에서 하행으로 잰 거리와, 모형의 끝(475 m)에서
/// 벌어져 있던 간격이 남은 몫이다. 둘 다 지도의 측선에서 쟀고 두 끝의 분기기는 둥글렸다. 연결 선로와 가까워 지도의
/// 측선으로는 그려지지 않는다. 끝은 텅레일이 이웃 선로의 레일에서 4 cm쯤 벌어지는 자리다.
/// 4번과 5번 사이의 측선은 광명셔틀이 급행 하행으로 가는 선로에 붙는다. 그 뒤로는 그 선로와 함께 간다.
const MIDDLE_OUT: [Pair; 14] = [
    [465., 1.04], [475., 1.], [494., 0.895], [509., 0.834], [524., 0.763], [539., 0.7], [553., 0.58], [567., 0.489],
    [580., 0.345], [594., 0.19], [607., 0.07], [619., 0.015], [630., 0.], [676., 0.],
];
/// 6번은 본선 상행에 붙는다.
const SIXTH_OUT: [Pair; 11] = [
    [465., 1.085], [475., 1.], [488., 0.818], [503., 0.657], [521., 0.503], [539., 0.348], [557., 0.194], [568., 0.1],
    [578., 0.04], [586., 0.012], [594., 0.],
];
/// 그 둘을 그리는 구간. 앞이 4번과 5번 사이의 측선이다.
const YARD_LINKS: [Pair; 2] = [[475., 676.], [475., 588.]];
/// 줄기에서 그 구간들의 두 끝.
fn yard_link_ends(c: &Course) -> Option<[Pair; 2]> {
    let [from, _] = calling_ends(c)?;
    Some(YARD_LINKS.map(|ends| ends.map(|t| from + t - CALL_ROAD[0])))
}
fn yard_link(c: &Course, d: f64, which: usize) -> Option<f64> {
    if let Some([x]) = seen(c, d, &|c, d| yard_link(c, d, which).map(|x| [x])) {
        return Some(x);
    }
    let [a, z] = yard_link_ends(c)?[which];
    if d <= a || d >= z {
        return None;
    }
    let (st, t) = (c.nearest(a), d - a + CALL_ROAD[0]);
    let end = a - 0.1;
    let yard = yeongdeungpo_layout(c, st, end);
    if which == 1 {
        return Some(seoul_line(c, d)[1] + (yard[5] - yard[6]) * along_table(&SIXTH_OUT, t));
    }
    let between = |x: &f64| (x - yard[3]) * (x - yard[4]) < 0.;
    let siding = yeongdeungpo_sidings(c, st, end).into_iter().find(between)?;
    Some(shuttle(c, d)[0] + (siding - yard[4]) * along_table(&MIDDLE_OUT, t))
}
/// 그 두 측선. `calling_road`처럼 어느 열차에서나 보인다.
pub fn yard_links(c: &Course, d: f64) -> [Option<f64>; 2] {
    [0, 1].map(|which| yard_link(c, d, which))
}
/// 줄기가 그리는 선로들을 잇는 건넘선. 두정 북쪽의 넷(OSM 624334377, 624334374, 932866835, 1205424182)과, 천안의 두 시저스에서
/// 본선이나 대피선이 아닌 다리 하나씩(북쪽 624334415, 남쪽 624334430)이다. 뒤의 셋은 병점 남쪽에서 완행과 경부1선의 본선을 잇는다.
/// 역과, 거기서 하행으로 잰 두 끝, 그 끝에서 붙는
/// 선로다. 통째로 본선의 여유 안이라 지도의 측선으로는 그려지지 않는다. 선로의 번호는 `crossed_road`의 것이다.
const CROSSOVERS: [(&str, Pair, [usize; 2]); 9] = [
    ("P168", [-980., -884.1], [1, 2]),
    ("P168", [-884.5, -808.6], [1, 0]),
    ("P168", [-639.4, -546.4], [2, 3]),
    ("P168", [-640.1, -544.9], [1, 4]),
    ("P169", [-442.7, -377.2], [5, 4]),
    ("P169", [268.2, 348.3], [0, 3]),
    ("P157", [411.5, 470.5], [0, 1]),
    ("P157", [425., 477.8], [3, 2]),
    ("P157", [514.5, 558.5], [2, 1]),
];
/// 6호선 신내의 봉화산 쪽에서 두 본선을 잇는 건넘선(OSM 769802931). 적는 꼴은 `CROSSOVERS`와 같고, 6호선에서만 쓴다. 지도의 두 끝은
/// 역에서 -255.2 m의 하행과 -211.3 m의 상행이다. 앱의 상행은 두 본선의 사이를 고르게 다듬은 것이라 그 마디보다 0.4 m쯤 바깥에 있어,
/// 상행 쪽 끝은 지도의 건넘선을 그대로 늘여 앱의 상행에 닿는 자리로 옮겼다(셈한 값). 이렇게 두면 지도의 선에서 0.1 m쯤 벗어난다.
const SINNAE: [(&str, Pair, [usize; 2]); 1] = [("648", [-255.2, -203.], [0, 3])];
/// 이 노선의 줄기가 그리는 건넘선들.
fn crossover_rows(c: &Course) -> &'static [(&'static str, Pair, [usize; 2])] {
    if c.line.code == "K6" { &SINNAE } else { &CROSSOVERS }
}
/// 두정의 하행 쪽 대피선에서 지도의 측선으로 나가는 두 갈래(북쪽 OSM 624334366, 남쪽 770547913). 본선의 여유 안이라 지도의 첫 칸은
/// 그려지지 않고 측선이 대피선의 1.0 m와 1.7 m 옆에서 시작하므로, 거기까지를 줄기가 그린다. 두정에서 하행으로 잰 두 끝과, 배경의
/// 칸이 시작하는 마디, 그 측선이 곧게 가는 다음 마디다. 번호는 `CROSSOVERS`의 뒤를 잇는다. 텅레일이 시작하는 자리는 추정이다.
/// 지도의 분기점은 -521 m와 +173 m의 꺾인 점이고, 거기서 휘기 시작하면 남쪽은 반지름이 50 m쯤이다. 이 값으로는 440 m보다 완만하다.
const DUJEONG_LEADS: [(Pair, [Pair; 2]); 2] = [
    ([-530.5, -506.46], [[15071.4, 80728.1], [15075.4, 80773.1]]),
    ([157., 189.14], [[15130.9, 81419.7], [15135.5, 81482.9]]),
];
/// 그 갈래가 끝나는 마디에서 다음 마디까지에 놓인 배경의 칸인가. 줄기는 갈래를 그 마디까지만 그린다.
pub fn past_dujeong_lead([x, z, u, v]: [f64; 4]) -> bool {
    /// 지도의 점은 0.1 m로 반올림되어 있다.
    const NEAR: f64 = 0.1;
    DUJEONG_LEADS.iter().any(|(_, [a, b])| {
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let long = js::hypot(&[dx, dz]);
        let on = |x: f64, z: f64| {
            let (p, q) = (x - a[0], z - a[1]);
            let along = (p * dx + q * dz) / long;
            along > -NEAR && along < long + NEAR && js::abs(q * dx - p * dz) / long < NEAR
        };
        on(x, z) && on(u, v)
    })
}
/// 그 갈래가 지나는 배경의 칸인가. 갈래가 끝나는 마디에서 대피선 쪽으로 놓인 칸이고, 그 자리는 줄기가 그린다.
pub fn under_dujeong_lead([x, z, u, v]: [f64; 4]) -> bool {
    /// 지도의 점은 0.1 m로 반올림되어 있다.
    const NEAR: f64 = 0.1;
    DUJEONG_LEADS.iter().any(|(_, [a, b])| {
        let at = |x: f64, z: f64| js::hypot(&[x - a[0], z - a[1]]) < NEAR;
        let behind = |x: f64, z: f64| (x - a[0]) * (b[0] - a[0]) + (z - a[1]) * (b[1] - a[1]) < 0.;
        at(x, z) && behind(u, v) || at(u, v) && behind(x, z)
    })
}
/// 줄기가 그 선로들 말고 따로 그리는 건넘선과 갈래의 수.
const CROSSED_ROADS: usize = CROSSOVERS.len() + DUJEONG_LEADS.len();
/// 천안의 시저스에서 나머지 세 다리는 줄기의 선로다(북쪽 624334401, 624334398, 624334418, 남쪽 624334428, 624334429, 624334431).
/// 그것들끼리 갈라지는 분기기: 두 선로가 아직 한자리에 있는 거리, 벌어지는 쪽, 곧은 선로와 갈라지는 선로. 남쪽의 624334431이
/// 하행에 붙는 것은 대피선의 끝이라 `turnouts`에 이미 있다.
/// 뒤의 둘은 시저스의 바깥이다. -464 m에서 하행 쪽 대피선(624334424)이 상행과 함께 쓰던 624334410을 떠나 하행으로 가고, +218 m에서
/// 두 대피선(624255510, 624255509)이 624255508로 모인다. 앱의 두 선로는 레일이 붙은 채로 +227 m까지 온다. 하행 쪽이 더 곧다.
const CHEONAN_FORKS: [(f64, f64, [usize; 2]); 5] =
    [(-452., 1., [4, 3]), (-374., -1., [5, 3]), (271., 1., [3, 4]), (-461., -1., [3, 4]), (230., -1., [4, 5])];
/// 그 시저스에서 두 다리가 평면으로 엇갈리는 자리와 두 선로.
const DIAMONDS: [(f64, [usize; 2]); 2] = [(-408., [CROSSOVER + 4, 3]), (311., [CROSSOVER + 5, 4])];
/// `crossed_at`의 번호 가운데 건넘선의 첫째.
pub const CROSSOVER: usize = 6;
/// 완행 하행, 경부1선 하행과 상행, 완행 상행, 하행 쪽 대피선, 상행 쪽 대피선.
fn crossed_road(c: &Course, d: f64, which: usize) -> Option<f64> {
    match which {
        0 => Some(0.),
        3 => Some(gap_at(c, d)),
        4 => Some(siding_at(c, d)),
        5 => Some(far_siding_at(c, d)),
        k => passing_mains(c, d).map(|mains| mains[k - 1]),
    }
}
/// 땅 위의 곧은 선이 `d`의 직각 방향에서 지나는 좌우 거리. 두 점의 밖으로도 이어 본다.
fn on_map_line(c: &Course, d: f64, line: [Pair; 2]) -> f64 {
    let f = c.frame(d);
    let [[a, x], [b, y]] = line.map(|[u, v]| [(u - f.x) * f.dx + (v - f.z) * f.dz, (v - f.z) * f.dx - (u - f.x) * f.dz]);
    f.flat(mix(x, y, a / (a - b))) * c.layout_sign(d)
}
/// `DUJEONG_LEADS`의 한 갈래. 대피선의 방향으로 떠나 측선의 방향으로 마디에 닿는 삼차 곡선이다.
fn lead_table(c: &Course, ([from, to], line): (Pair, [Pair; 2])) -> Option<Vec<Pair>> {
    let st = c.stations.iter().find(|s| s.stop.code == "P168")?;
    let (from, to) = (st.d + from, st.d + to);
    // 측선의 칸이 시작하는 마디와 꼭 만나도록, 끝은 마디의 직각 방향으로 맞춘다.
    let to = js::through(1., 5., 1.).fold(to, |d, _| {
        let f = c.frame(d);
        d + (line[0][0] - f.x) * f.dx + (line[0][1] - f.z) * f.dz
    });
    let slope = |x: &dyn Fn(f64) -> f64, d: f64| (x(d + 1.) - x(d - 1.)) / 2.;
    let (own, map) = (|d: f64| siding_at(c, d), |d: f64| on_map_line(c, d, line));
    let (long, start, end) = (to - from, own(from), map(to));
    let (leave, meet) = (slope(&own, from) * long, slope(&map, to) * long);
    let steps = js::ceil(long);
    let points = js::through(0., steps, 1.).map(|i| {
        let (k, v) = (i / steps, 1. - i / steps);
        [mix(from, to, k), start * v * v * (1. + 2. * k) + leave * k * v * v + end * k * k * (3. - 2. * k) - meet * k * k * v]
    });
    let points: Vec<Pair> = points.collect();
    let head = points.iter().take_while(|[d, x]| js::abs(x - own(*d)) < TIP).count().saturating_sub(1);
    Some(points.get(head..)?.to_vec())
}
/// 건넘선과 갈래마다 줄기의 거리와 좌우 거리. 두 끝은 텅레일이 시작하는 자리다. 더 벌어진 데서 시작하면 기본 레일이 거기서 어긋난다.
fn crossover_tables(c: &Course) -> Option<&[Vec<Pair>; CROSSED_ROADS]> {
    /// 지도의 꺾인 점을 앞뒤 이만큼씩 고르게 휜다. 가장 급한 곳이 반지름 260 m쯤이다. 신내의 것은 300 m쯤이다. 추정.
    const EASE: f64 = 10.;
    /// 병점의 셋은 짧아 더 급하게 꺾인다. 이만큼 휘면 가장 급한 곳이 반지름 245 m쯤이다. 추정.
    const BYEONGJEOM_EASE: f64 = 12.;
    const PITCH: f64 = 2.;
    struct Crossovers([Vec<Pair>; CROSSED_ROADS]);
    if !matches!(&*c.line.code, "K1S" | "K6") || !reference(c) {
        return None;
    }
    let make = |(code, [from, to], [first, last]): (&str, Pair, [usize; 2])| -> Option<Vec<Pair>> {
        let st = c.stations.iter().find(|s| s.stop.code == code)?;
        let (from, to) = (st.d + from, st.d + to);
        let ease = if code == "P157" { BYEONGJEOM_EASE } else { EASE };
        let spot = |d: f64, road: usize| Some(c.place(d, crossed_road(c, d, road)? * c.layout_sign(d), 0.));
        let (p, q) = (spot(from, first)?, spot(to, last)?);
        // 두 끝 사이는 지도처럼 땅 위에서 곧다. 완행이 굽어, 옆 거리를 고르게 나누면 0.9 m까지 어긋난다.
        let raw = |d: f64| {
            if d <= from {
                return crossed_road(c, d, first);
            }
            if d >= to {
                return crossed_road(c, d, last);
            }
            let f = c.frame(d);
            let [[a, x], [b, y]] = [&p, &q].map(|e| [(e.x - f.x) * f.dx + (e.z - f.z) * f.dz, (e.z - f.z) * f.dx - (e.x - f.x) * f.dz]);
            Some(f.flat(mix(x, y, a / (a - b))) * c.layout_sign(d))
        };
        let steps = js::ceil((to - from + 2. * ease) / PITCH);
        let mut points: Vec<Pair> = vec![];
        for i in js::through(0., steps, 1.) {
            let d = mix(from - ease, to + ease, i / steps);
            let near: Vec<f64> = js::through(-ease, ease, PITCH).map(|u| raw(d + u)).collect::<Option<_>>()?;
            points.push([d, near.iter().sum::<f64>() / near.len() as f64]);
        }
        let rides = |[d, x]: &Pair, road: usize| crossed_road(c, *d, road).is_none_or(|own| js::abs(x - own) < TIP);
        let head = points.iter().take_while(|p| rides(p, first)).count().saturating_sub(1);
        let tail = points.iter().rev().take_while(|p| rides(p, last)).count().saturating_sub(1);
        Some(points.get(head..points.len() - tail)?.to_vec())
    };
    let all = || {
        let mut tables = crossover_rows(c).iter().copied().map(&make).chain(DUJEONG_LEADS.into_iter().map(|lead| lead_table(c, lead)));
        std::array::from_fn(|_| tables.next().flatten().unwrap_or_default())
    };
    Some(&c.memo.peek(|| Crossovers(all())).0)
}
fn crossover(c: &Course, d: f64, which: usize) -> Option<f64> {
    if let Some([x]) = seen(c, d, &|c, d| crossover(c, d, which).map(|x| [x])) {
        return Some(x);
    }
    let table = &crossover_tables(c)?[which];
    let (from, to) = (table.first()?[0], table.last()?[0]);
    (d > from && d < to).then(|| along_table(table, d))
}
/// 그 건넘선들과 갈래들. `yard_links`처럼 어느 열차에서나 보이고, 본선과 함께 그린다. 1호선 밖에서는 신내의 하나뿐이다.
pub fn crossovers(c: &Course, d: f64) -> [Option<f64>; CROSSED_ROADS] {
    if !c.line.shared || !(c.line.code.starts_with("K1") || c.line.code == "K6") {
        return [None; CROSSED_ROADS];
    }
    std::array::from_fn(|which| crossover(c, d, which))
}
/// 신내의 건넘선이 지나는 데와 그 앞뒤인가. 6호선에서는 여기서만 1호선 줄기처럼 두 본선과 건넘선이 침목을 나눈다. 앞뒤의 몫은
/// 낮춘 침목이 제 높이로 돌아오는 10 m(way.rs의 `lowered_by`)보다 길고, 건넘선은 그 두 배보다 길어 세 자리만 보면 된다.
pub fn sinnae_crossover(c: &Course, d: f64) -> bool {
    const REACH: f64 = 12.;
    c.line.code == "K6" && [0., -REACH, REACH].into_iter().any(|u| crossovers(c, d + u).iter().any(Option::is_some))
}
/// 줄기에서 `which`번째 선로의 좌우 거리. `CROSSOVER`부터는 건넘선이고, 그 두 끝 밖에서는 거기서 붙는 선로다. 그 뒤의 갈래는
/// 대피선에서 떠나, 끝을 지나면 배경이 그리는 측선의 자리다. 크로싱은 거기에 있다.
pub fn crossed_at(c: &Course, d: f64, which: usize) -> f64 {
    let road = |which: usize| crossed_road(c, d, which).unwrap_or(f64::NAN);
    let Some(i) = which.checked_sub(CROSSOVER) else { return road(which) };
    crossover(c, d, i).unwrap_or_else(|| {
        let past = crossover_tables(c).and_then(|tables| tables[i].last()).is_some_and(|p| d >= p[0]);
        match i.checked_sub(CROSSOVERS.len()) {
            Some(lead) if past => on_map_line(c, d, DUJEONG_LEADS[lead].1),
            Some(_) => road(4),
            None => crossover_rows(c).get(i).map_or(f64::NAN, |row| road(row.2[usize::from(past)])),
        }
    })
}
/// 줄기의 천안역. 기준 선형에서만 답한다.
fn scissors_station(c: &Course) -> Option<&Platform> {
    crossover_tables(c)?;
    c.stations.iter().find(|s| s.stop.code == "P169")
}
/// 건넘선의 두 끝과 천안의 시저스, 그 앞뒤에 있는 분기기: 텅레일 쪽의 거리, 벌어지는 쪽(하행이면 1), 곧은 선로와 갈라지는 선로의
/// 번호(`crossed_at`). 장면을 짓는 기준 선형에서만 답한다.
pub fn crossing_toes(c: &Course) -> Vec<(f64, f64, [usize; 2])> {
    let mut out = vec![];
    for (i, table) in crossover_tables(c).into_iter().flatten().enumerate() {
        let (Some(first), Some(last)) = (table.first(), table.last()) else { continue };
        // 갈래의 먼 끝은 배경의 측선으로 이어질 뿐 분기기가 아니다.
        let Some((.., [from, to])) = crossover_rows(c).get(i).copied() else {
            out.push((first[0], 1., [4, CROSSOVER + i]));
            continue;
        };
        out.extend([(first[0], 1., [from, CROSSOVER + i]), (last[0], -1., [to, CROSSOVER + i])]);
    }
    out.extend(scissors_station(c).into_iter().flat_map(|st| CHEONAN_FORKS.map(|(t, way, roads)| (st.d + t, way, roads))));
    out
}
/// 천안의 시저스에서 두 선로가 평면으로 엇갈리는 자리와 그 번호.
pub fn crossing_diamonds(c: &Course) -> Vec<(f64, [usize; 2])> {
    scissors_station(c).into_iter().flat_map(|st| DIAMONDS.map(|(t, roads)| (st.d + t, roads))).collect()
}
/// 구로부터 경부선으로 가는 완행. 구로역 북쪽의 분기기에서 경인선과 갈라진다.
pub fn south(c: &Course, d: f64) -> Pair {
    let own = || [0., gap_at(c, d)];
    guro_layout(c, js::min(d, yard_end(c))).filter(|_| past_guro(c, d) < YARD + 400.).map_or_else(own, |g| [g.positions[2], g.positions[0]])
}
/// K1S의 급행. 병점에서는 완행이 서는 섬의 반대쪽 선로에 서고, 군포에서는 바깥 대피선으로 완행을 앞지른다.
/// 군포의 건넘선은 북쪽이 본선에서 완행으로, 남쪽이 완행에서 본선으로 가는 것이라 앞지르는 데 쓰지 못한다.
pub fn rapid(c: &Course, d: f64) -> Pair {
    loops(c, d).unwrap_or_else(|| onto_loop(c, d, "P157"))
}
/// 군포의 바깥 대피선 [하행, 상행]. 줄기가 그린다.
fn loops(c: &Course, d: f64) -> Option<Pair> {
    let t = gunpo(c, d).filter(|t| *t > GUNPO[0][0] && *t < GUNPO[7][0])?;
    Some([along_table(&GUNPO, t), gap_at(c, d) + along_table(&GUNPO_UP, t)])
}
/// 군포가 가장 가까운 역인 곳에서, 군포에서 하행으로 잰 거리.
fn gunpo(c: &Course, d: f64) -> Option<f64> {
    if c.line.code != "K1S" || !reference(c) {
        return None;
    }
    let st = c.nearest(d);
    (st.stop.code == "P150").then_some(d - st.d)
}
/// 급행을 먼저 보내는 완행만 들어가는 바깥 대피선이 완행의 본선에서 떨어진 거리. OSM을 10 m마다 잰 표다
/// (scripts/seoul/held-loops.py). 지도의 측선으로 이미 그려져 있는 선로다.
static HELD: LazyLock<HashMap<&'static str, Loops>> = LazyLock::new(|| Loops::table(include_str!("../../data/l1-held.txt")));
/// 그 표마다 거리의 0점이 되는 하행 본선의 자리.
static HELD_ZERO: [(&str, [f64; 2]); 4] =
    [("P157", [4886.3, 39874.89]), ("P160", [7847.1, 46754.03]), ("P165", [9531.14, 63876.44]), ("P166", [13171.22, 72118.25])];
/// 줄기에서 본 그 대피선 [하행, 상행]. 대피선이 없는 쪽과 분기점 밖에서는 완행의 선로다.
fn held_loops(c: &Course, d: f64) -> Option<Pair> {
    if c.line.code != "K1S" || !reference(c) {
        return None;
    }
    let st = c.nearest(d);
    let (code, [x, z]) = HELD_ZERO.iter().find(|(code, _)| *code == st.stop.code)?;
    let p = c.frame(st.d);
    let t = d - st.d + (p.x - x) * p.dx + (p.z - z) * p.dz;
    // 승강장 옆에서는 지도의 측선도 섬의 가장자리에 맞춰 곧게 옮겨 그린다(wide_yards.rs의 `four_row`).
    let hall = outer_loops(c, st);
    let away = smoothstep(LOOP_FADE[0], LOOP_FADE[1], js::abs(d - st.d));
    let [down, up] = [0, 1].map(|road| {
        let own = HELD[code].read(t, road);
        hall.map_or(own, |hall| mix(hall[road], own, away))
    });
    Some([-down, gap_at(c, d) + up])
}
/// 줄기에서 `x`만큼 떨어진 자리가 그 대피선인가.
pub fn on_held_loop(trunk: &Course, d: f64, x: f64) -> bool {
    held_loops(trunk, d).is_some_and(|roads| roads.iter().any(|road| js::abs(road - x) < 0.05))
}
/// 줄기에서 본 하행(`up`이면 상행)의 그 대피선.
pub fn held_road(trunk: &Course, d: f64, up: bool) -> Option<f64> {
    held_loops(trunk, d).map(|roads| roads[usize::from(up)])
}
/// 이 열차에서 본 좌우 거리 `x`가 그 대피선의 하나에서 0.6 m 안이면, 완행이 달리는 그 대피선의 자리.
pub fn near_refuge(c: &Course, d: f64, x: f64) -> Option<f64> {
    fn roads(c: &Course, d: f64) -> Option<Pair> {
        seen(c, d, &roads).or_else(|| held_loops(c, d))
    }
    roads(c, d)?.into_iter().find(|road| js::abs(road - x) < 0.6)
}
/// 줄기의 역 `st`에서 `side` 쪽(하행으로 가는 쪽이 +1)으로 나갈 때 그 대피선이 본선에 다 붙는 첨단과, 두 선로가 `foul`보다
/// 가까워지는 자리. `up`은 상행의 대피선이다. 그 방향에 대피선이 없는 역과 줄기가 아닌 선형에서는 없다.
pub fn held_ends(c: &Course, st: &Platform, side: f64, up: bool, foul: f64) -> Option<[f64; 2]> {
    // 가장 긴 평택의 남쪽이 830 m쯤이다.
    const LONGEST: f64 = 900.;
    let apart = |d: f64| held_loops(c, d).map(|roads| js::abs(roads[usize::from(up)] - if up { gap_at(c, d) } else { 0. }));
    apart(st.d).filter(|x| *x > foul)?;
    let end = |near: f64| js::through(0., LONGEST, 1.).map(|u| st.d + side * u).find(|d| apart(*d).is_none_or(|x| x < near));
    Some([end(TIP)?, end(foul)?])
}
/// 줄기의 역에 들어가는 열차가 처음 만나는, `turnouts`에 없는 분기기의 첨단. 역에서 열차가 오는 쪽으로 잰 거리다. 군포에서는
/// 급행이 바깥 대피선으로 갈라지는 자리이고, 수원에서는 하행이 서울 급행의 건넘선, 상행이 8번으로 갈라지는 자리다.
pub fn entry_toe(c: &Course, st: &Platform, up: bool) -> Option<f64> {
    if c.line.code != "K1S" || !reference(c) {
        return None;
    }
    match (st.stop.code.as_str(), up) {
        ("P150", false) => Some(-GUNPO[0][0]),
        ("P150", true) => Some(GUNPO_UP[GUNPO_UP.len() - 1][0]),
        ("P155", false) => Some(-SUWON_IN[0]),
        ("P155", true) => Some(CROSS[0][1]),
        _ => None,
    }
}
/// 병점의 3번에서 섬 너머 4번까지. 두 선로 사이가 섬 하나다.
pub fn fourth_at_byeongjeom(c: &Course, st: &Platform) -> Option<f64> {
    (st.stop.code == "P157").then(|| held_loops(c, st.d)).flatten().map(|[_, up]| up - gap_at(c, st.d))
}
/// 이 방향의 그 대피선과 완행 선로. 병점의 하행은 줄기에 남는 완행을 급행이 2번으로 지나가므로 여기에 들지 않는다.
fn held_and_local(c: &Course, d: f64) -> Option<Pair> {
    fn roads(c: &Course, d: f64) -> Option<[f64; 4]> {
        seen(c, d, &roads).or_else(|| held_loops(c, d).map(|[down, up]| [down, up, 0., gap_at(c, d)]))
    }
    let down = c.dir > 0.;
    let code = &*c.nearest(d).stop.code;
    if !HELD_ZERO.iter().any(|(held, _)| *held == code) || down && matches!(code, "P157" | "P166") {
        return None;
    }
    let [loop_down, loop_up, local_down, local_up] = roads(c, d)?;
    Some(if down { [loop_down, local_down] } else { [loop_up, local_up] })
}
/// 군포에서 나란히 선 다른 열차의 좌우 거리. 완행에서는 바깥 대피선의 급행이고, 급행에서는 승강장의 완행이다.
/// 대피선이 끝난 곳에서는 두 열차가 한 선로를 달린다. 완행만 바깥으로 비키는 오산과 평택 같은 역에서도 서로의 자리다.
pub fn passed_at(c: &Course, d: f64) -> Option<f64> {
    let [outer, local] = outer_and_local(c, d).or_else(|| held_and_local(c, d))?;
    Some(if js::abs(outer) > js::abs(local) { outer } else { local })
}
/// 맞은편에서 비켜 선 열차(`held_stances`)의 선로를 이 열차에서 본 좌우 거리. 그 역이 가장 가까운 동안만 묻는다. 갈라지는 곳의
/// 밖에서는 완행의 선로다. `gap_at`은 비키지 않는 열차의 자리(수원의 2번과 8번)라 비켜 선 열차에는 맞지 않는다.
pub fn refuge_across(c: &Course, d: f64, stance: &Stance) -> Option<f64> {
    fn suwon(c: &Course, d: f64) -> Option<Pair> {
        (c.line.code == "K1S" && reference(c) && c.nearest(d).stop.code == "P155").then(|| [suwon_held(c, d)[0], gap_at(c, d)])
    }
    fn roads(c: &Course, d: f64) -> Option<Pair> {
        seen(c, d, &roads).or_else(|| held_loops(c, d)).or_else(|| suwon(c, d))
    }
    roads(c, d).map(|[down, up]| if stance.down { down } else { up })
}
/// 군포의 하행·상행 대피선과 완행 하행·상행.
fn loops_and_locals(c: &Course, d: f64) -> Option<[f64; 4]> {
    seen(c, d, &loops_and_locals).or_else(|| gunpo(c, d).map(|t| [along_table(&GUNPO, t), gap_at(c, d) + along_table(&GUNPO_UP, t), 0., gap_at(c, d)]))
}
/// 이 방향의 대피선과 완행 선로.
fn outer_and_local(c: &Course, d: f64) -> Option<Pair> {
    let [down, up, local_down, local_up] = loops_and_locals(c, d)?;
    Some(if c.dir > 0. { [down, local_down] } else { [up, local_up] })
}
/// 대피선이 있는 곳에서 완행의 하행과 상행.
pub fn locals(c: &Course, d: f64) -> Option<Pair> {
    loops_and_locals(c, d).filter(|_| on_loops(c, d)).map(|[_, _, down, up]| [down, up])
}
/// 달리는 선로에서 승강장이 붙은 선로까지. 바깥 대피선을 달릴 때만 0이 아니다.
pub fn platform_road(c: &Course, d: f64) -> f64 {
    outer_and_local(c, d).filter(|[outer, local]| js::abs(*outer) < js::abs(*local)).map_or(0., |[_, local]| local)
}
/// 이 자리의 `open_roads` 앞의 둘이 대피선이고 뒤의 둘은 줄기가 옆 선로로 그리는 본선인가.
pub fn on_loops(c: &Course, d: f64) -> bool {
    if let Some(lane) = &c.track.lane {
        return on_loops(&lane.course, lane.reference(d));
    }
    if let Some((trunk, at, _)) = beside_view(c, d) {
        return on_loops(trunk, at);
    }
    loops(c, d).is_some()
}
/// 서울 급행. 하행은 수원의 북쪽 건넘선에서 완행 선로로 들어와 2번에 서고, 상행은 남쪽 건넘선에서 8번에 들어가
/// 북쪽에서 본선으로 나간다.
pub fn limited(c: &Course, d: f64) -> Pair {
    let past = past_suwon(c, d);
    if past > CROSS[1][1] {
        return rapid(c, d);
    }
    // 호가 시작하는 자리의 남쪽에서는 완행 상행의 자리 그대로다. 멀리서는 쓰이지 않으므로 길이를 막아 둔다.
    let before = js::min(js::max(0., NORTH_TURN[0] - past), 100.);
    let to = [0., gap_at(c, d) - before * before / (2. * NORTH_TURN[1])];
    let mains = ridden_mains(c, d).unwrap_or_else(|| main_line(c, d));
    let [out, back] = [NORTH_ONTO, NORTH_CROSS[1]].map(|[from, to]| smoothstep(from, to, past));
    let up = js::max(out * (1. - back), smoothstep(CROSS[0][0], CROSS[0][1], past));
    [mix(mains[0], to[0], smoothstep(SUWON_IN[0], SUWON_IN[1], past)), mix(mains[1], to[1], up)]
}
/// 서울 급행이 지나는 상행과, 그 맞은편의 본선 하행. 본선 하행은 남쪽 건넘선에서 완행 선로에 닿는다.
fn opposite_mains(c: &Course, d: f64) -> Pair {
    let past = past_suwon(c, d);
    let [ridden, up] = limited(c, d);
    if past <= SUWON_IN[0] || past > CROSS[1][1] {
        return [ridden, up];
    }
    [mix(main_line(c, d)[0], 0., smoothstep(CROSS[1][0], CROSS[1][1], past)), up]
}
/// 수원에서 비키지 않는 열차의 두 선로: 2번과 8번.
fn suwon_roads(c: &Course, d: f64) -> Pair {
    let past = past_suwon(c, d);
    let away = js::max(1. - smoothstep(NORTH_CROSS[1][0], NORTH_CROSS[1][1], past), smoothstep(CROSS[0][0], CROSS[0][1], past));
    [0., mix(main_line(c, d)[1], gap_at(c, d), away)]
}
/// 3번에서 급행을 먼저 보내는 하행. 남쪽에서는 하행 건넘선으로 완행 선로에 돌아온다.
fn suwon_held(c: &Course, d: f64) -> Pair {
    let past = past_suwon(c, d);
    let on = smoothstep(SUWON_REFUGE[0], SUWON_REFUGE[1], past) * (1. - smoothstep(CROSS[1][0], CROSS[1][1], past));
    [main_line(c, d)[0] * on, suwon_roads(c, d)[1]]
}
/// 수원의 승강장 둘레에서 비키지 않는 열차의 두 선로. 이 열차에서 본 좌우 거리다.
fn beside_at_suwon(c: &Course, d: f64) -> Option<Pair> {
    let near = |c: &Course| c.line.code == "K1S" && reference(c) && (NORTH_CROSS[1][0]..CROSS[0][1]).contains(&past_suwon(c, d));
    seen(c, d, &beside_at_suwon).or_else(|| near(c).then(|| suwon_roads(c, d)))
}
/// 서울 급행도 완행의 자리에 서는 수원의 구내인가. `down`은 그 열차의 방향이다. 여기서는 급행이 완행의 옆 선로에 있지 않다.
pub fn joined_at_suwon(c: &Course, d: f64, down: bool) -> bool {
    let past = past_suwon(c, d);
    matches!(c.line.code.as_str(), "K1S" | "K1D") && past > (if down { SUWON_IN[1] } else { NORTH_CROSS[0][1] }) && past < CROSS[1][1]
}
/// 수원의 앞뒤에서 서울 급행과 완행이 한 선로를 쓰는 구간. 열차가 가는 쪽으로 정차 위치에서 잰다. 하행은 북쪽 건넘선에서
/// 한 선로에 모이고, 상행은 북쪽 건넘선에서 갈라진다. 남쪽은 어차피 한 선로라 승강장 바로 밖까지만 적는다.
pub fn shared_at_suwon(down: bool) -> Pair {
    if down { [SUWON_IN[0], 400.] } else { [-400., -NORTH_CROSS[0][0] + 70.] }
}
fn past_suwon(c: &Course, d: f64) -> f64 {
    sought(c).suwon.map_or(f64::NEG_INFINITY, |s| (d - s) * c.dir)
}
/// 그 건넘선들을 달리는 두 길. 줄기가 함께 그린다. 하행의 자리에는 북쪽부터 급행이 2번으로 드는 건넘선, 완행이 3번으로
/// 비키는 선로, 3번에서 돌아오는 건넘선을 차례로 적고, 그 사이는 본선이다.
fn links(c: &Course, d: f64) -> Option<Pair> {
    if c.line.code != "K1S" || !reference(c) {
        return None;
    }
    let past = past_suwon(c, d);
    let within = |[from, to]: Pair| past > from && past < to;
    let aside = within([SUWON_REFUGE[0] - SUWON_LEAD, SUWON_REFUGE[1]]);
    if !(within(SUWON_IN) || aside || [NORTH_CROSS, CROSS].iter().any(|[a, b]| within([a[0], b[1]]))) {
        return None;
    }
    let [down, up] = opposite_mains(c, d);
    Some([if within(SUWON_IN) { limited(c, d)[0] } else if aside { suwon_held(c, d)[0] } else { down }, up])
}
/// 그 구간들의 끝. 역에서 하행으로 잰 거리다.
fn link_ends() -> impl Iterator<Item = f64> {
    let [a, b] = [NORTH_CROSS.concat(), CROSS.concat()];
    a.into_iter().chain(b).chain(SUWON_IN).chain([SUWON_REFUGE[0] - SUWON_LEAD]).chain(SUWON_REFUGE)
}
/// K1D는 광운대에서 가운데 선로에 선다.
pub fn turnback(c: &Course, d: f64) -> Pair {
    let [down, up] = onto_loop(c, d, "119");
    let st = c.nearest(d);
    let t = (d - st.d) * c.dir;
    if st.stop.code != "P157" || t <= LINK[0] {
        return [down, up];
    }
    let own = |k: usize, t: f64| along_table(&SEODONGTAN.map(|r| [r[0], r[k]]), t);
    let down = if t > SEODONGTAN[0][0] { own(1, t) } else { down };
    [down, seodongtan_link(t, &|t| gap_at(c, st.d + t * c.dir), &|t| held_road(c, st.d + t * c.dir, true), &|t| own(2, t))]
}
/// 병점에서 `t`만큼 남쪽의 서동탄 상행. `main`은 본선, `refuge`는 4번의 선로와 거기서 본선으로 가는 대피선, `own`은 표의 값이다.
fn seodongtan_link(t: f64, main: &dyn Fn(f64) -> f64, refuge: &dyn Fn(f64) -> Option<f64>, own: &dyn Fn(f64) -> f64) -> f64 {
    let [leave, straight, bend, on, off, table] = LINK;
    let middle = |_: f64| LINK_ROAD;
    // 대피선이 없는 선형에서는 표를 그대로 쓴다.
    let shared = |t: f64| refuge(t).unwrap_or_else(|| own(t));
    match t {
        t if t < leave => main(t),
        t if t < straight => eased(t, [leave, straight], [main, &middle]),
        t if t < bend => LINK_ROAD,
        t if t < on => eased(t, [bend, on], [&middle, &shared]),
        t if t < off => shared(t),
        t if t < table => eased(t, [off, table], [&shared, own]),
        t => own(t),
    }
}
/// 두 선로 사이를 두 끝의 자리와 방향이 이어지게 옮겨 가는 길.
fn eased(t: f64, [a, z]: Pair, [from, to]: [&dyn Fn(f64) -> f64; 2]) -> f64 {
    let (run, u) = (z - a, (t - a) / (z - a));
    let slope = |road: &dyn Fn(f64) -> f64, at: f64| (road(at + 1.) - road(at - 1.)) / 2. * run;
    let (u2, u3) = (u * u, u * u * u);
    from(a) * (2. * u3 - 3. * u2 + 1.) + slope(from, a) * (u3 - 2. * u2 + u) + to(z) * (3. * u2 - 2. * u3) + slope(to, z) * (u3 - u2)
}
fn onto_loop(c: &Course, d: f64, code: &str) -> Pair {
    [if c.nearest(d).stop.code == code { siding_at(c, d) } else { 0. }, gap_at(c, d)]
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
        let out = past_yongsan(c, d).filter(|_| which == 1).map_or(1., |s| smoothstep(NORTH_YARD[0], NORTH_YARD[1], s));
        let table = if out < 1. { namyeong(c, d) } else { None };
        return table.map_or(north[which], |t| [0, 1].map(|i| mix(t[i], north[which][i], out)));
    }
    if let Some(mains) = south_mains(c, d).or_else(|| passing_mains(c, d)).filter(|_| which == 1) {
        return mains;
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
        if which == 1 && mains_below(c, d) {
            // 중심선에서 잰 자리다. 옆의 급행을 따라 옮겨지지 않게 배치의 좌표로 되돌려 둔다.
            let (p, sign) = (c.frame(d), c.layout_sign(d));
            return own.map(|x| p.flat(x * sign) * sign);
        }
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
    // 구로 쪽에서는 급행 하행이 승강장 끝을 나오자마자 완행 밑을 비껴 지난다. 배치가 늦게 따라가면 두 선로가 한 선로로 겹쳐
    // 급히 꺾이므로, 승강장 밖의 첫 표본 한 칸에서 제 중심선으로 바꾼다. 땅 위의 자리는 그 앞뒤가 모두 중심선이라 이어진다.
    let reach = platform_reach(c, st, d - st.d);
    let first = if c.dir > 0. { (st.d - reach + MARGIN) % STEP } else { 0. };
    let out = js::max(open(c, d), js::max(0., js::min(1., ((st.d - d) * c.dir - reach - first) / STEP)));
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
        let (map, at) = (&lane.course, lane.reference(d));
        let gap = gap_at(map, at);
        let near = on_trunk(map, at)?.map(|x| gap - x);
        return Some(std::array::from_fn(|i| across(c, d, near[i], (map, at), &|at| Some(on_trunk(map, at)?[i]))));
    }
    let (trunk, at, own) = beside_view(c, d)?;
    Some(on_trunk(trunk, at)?.map(|x| x - own))
}
/// 상행의 수직선이 기준 선형의 옆 선로와 만나는 자리. 간격이 바뀌는 곳에서는 상행과 기준 선형의 방향이
/// 달라, 멀리 있고 비스듬한 선로일수록 간격의 차 `near`에서 벗어난다. 2 cm까지는 `near`를 쓴다.
fn across(c: &Course, d: f64, near: f64, (map, from): (&Course, f64), road: &dyn Fn(f64) -> Option<f64>) -> f64 {
    let (p, r) = (c.frame(d), map.frame(from));
    if js::abs(near * (p.dx * r.dz - p.dz * r.dx)) < 0.02 {
        return near;
    }
    let (mut at, mut out) = (from, near);
    for _ in 0..8 {
        let Some(x) = road(at) else { return out };
        let q = map.place(at, x * map.layout_sign(at), 0.);
        out = p.flat((q.z - p.z) * p.dx - (q.x - p.x) * p.dz) * c.layout_sign(d);
        // `p`의 수직선까지 남은 거리. 기준 선형은 상행과 반대쪽으로 달릴 수 있다.
        let left = ((q.x - p.x) * p.dx + (q.z - p.z) * p.dz) * (p.dx * r.dx + p.dz * r.dz).signum();
        at -= left;
        if js::abs(left) < 1e-3 {
            break;
        }
    }
    out
}
/// 줄기가 그리지 않는, 열차가 다니지 않는 길. 용산에서 떠나고 용산에 닿는 급행의 노선은 북쪽으로도
/// 이어져 있지만, 그 선로는 470 m 앞에서 끝나고 완행으로 건너는 분기기는 OSM에 없다.
pub fn unused(trunk: &Course, d: f64, own: f64) -> bool {
    let north = yongsan_north_pairs(trunk, d).filter(|_| trunk.line.code == "K1");
    north.is_some_and(|[express, _]| express.iter().any(|x| js::abs(x - own) < 0.05))
}
/// 이 열차가 따르는 경원·경인선 줄기(K1). 한 지도를 쓰지 않으면 None이다.
pub fn trunk_of(c: &Course) -> Option<&Course> {
    if let Some(lane) = &c.track.lane {
        return trunk_of(&lane.course);
    }
    if c.line.code == "K1" && reference(c) && c.track.trunks.iter().all(|on| on.one_stop()) {
        return Some(c);
    }
    c.track.trunks.iter().find_map(|on| trunk_of(&on.course))
}
fn past_yongsan(c: &Course, d: f64) -> Option<f64> {
    c.track.han.as_ref().filter(|_| c.line.code == "K1" && reference(c)).map(|h| (d - h.yongsan) * c.dir)
}
/// 지하 구간의 입구부터 용산의 구내 모형까지, 남영을 지나는 경부 본선이 완행 옆을 달리는 구간.
fn north_ends(c: &Course) -> Option<Pair> {
    let from = c.stations.iter().find(|s| s.stop.code == "134")?.d - PORTAL;
    Some([from, c.track.han.as_ref().filter(|_| past_yongsan(c, from).is_some())?.yongsan + NORTH_YARD[1]])
}
fn north_mains(c: &Course, d: f64) -> Option<Pair> {
    north_ends(c).filter(|[a, b]| d > *a && d < *b).map(|_| main_line(c, d))
}
/// 줄기가 그리는 경부 본선이 서울역 쪽에서 끝나는 자리: 두 선로의 가운데, 서울역 쪽 방향, 레일 높이.
/// 거기서부터는 지도의 배경 선로가 잇는다.
pub fn north_end(c: &Course) -> Option<([f64; 2], [f64; 2], f64)> {
    if !c.line.shared || !matches!(c.line.code.as_str(), "K1" | "K1S" | "K1D") {
        return None;
    }
    // 줄기에서 구한다. 상행의 길이로 재면 역에서 이만큼 떨어진 자리가 그 구간의 밖으로 1 m 넘게 벗어난다.
    let c = trunk_of(c)?;
    let d = north_ends(c)?[0] + 1.;
    let [.., [a, y], [b, _]] = open_roads(c, d)?;
    let (p, f) = (c.place(d, (a + b) / 2. * c.layout_sign(d), y), c.frame(d));
    Some(([p.x, p.z], [-f.dx, -f.dz], p.y))
}
/// 그 끝에서 서울역 쪽으로 `t`만큼 간 자리의 경부 본선의 높이. 거기를 달리는 서울 급행의 것과 같다.
pub fn north_end_level(c: &Course, t: f64) -> Option<f64> {
    let ([_, z], [_, dz], _) = north_end(c)?;
    let c = trunk_of(c)?;
    Some(level_to_seoul(c, c.stations.iter().find(|s| s.stop.code == "134")?.d, z + t * dz))
}
/// 그 끝을 이어받는 배경 선로의 한 칸. 끝에 걸친 칸은 거기서 자르고, 본선에 닿는 끝은 본선의 축에 맞춘다. 본선의
/// 여유 안에 있어도 그려야 하는 칸만 돌려준다. 그 남쪽에서는 `MIDDLE_ROADS`의 칸이 그렇다. 본선 위에서 시작하는 X자 건넘선은
/// 자르지 않고 통째로 둔다. 서울 급행의 장면에서는 급행이 달리는 갈래를 장면이 그리므로, `BESIDE_BAY`와 `MIDDLE_ROADS`의 칸만
/// 돌려준다.
pub fn from_north_end(c: &Course, row: [f64; 4]) -> Option<[f64; 4]> {
    // 칸의 반과 열차의 폭보다 먼 칸은 여유에 걸리지 않는다. 1호선의 두 선로는 14 m 옆이다.
    const REACH: f64 = 25.;
    const ASIDE: f64 = 10.;
    struct End(Option<([f64; 2], [f64; 2], f64)>);
    let rides = c.track.han.as_ref().is_some_and(|h| h.road == "main");
    let find = || {
        End(north_end(c).and_then(|(p, dir, _)| {
            let trunk = trunk_of(c)?;
            let [.., [a, _], [b, _]] = open_roads(trunk, north_ends(trunk)?[0] + 1.)?;
            Some((p, dir, js::abs(b - a) / 2.))
        }))
    };
    let ([x, z], [dx, dz], half) = c.memo.peek(find).0?;
    if on_leads(&LEADS, row) {
        return Some(from_the_up_road(c, row));
    }
    if let Some(row) = middle_road(c, row) {
        return Some(row);
    }
    if rides && !on_leads(&BESIDE_BAY, row) {
        return None;
    }
    // 끝에서 북쪽으로 `t`, 옆으로 `q`.
    let to = |x0: f64, z0: f64| [(x0 - x) * dx + (z0 - z) * dz, (z0 - z) * dx - (x0 - x) * dz];
    let from = |[t, q]: [f64; 2]| [x + t * dx - q * dz, z + t * dz + q * dx];
    let ends = [to(row[0], row[1]), to(row[2], row[3])];
    let (near, far) = if ends[0][0] < ends[1][0] { (0, 1) } else { (1, 0) };
    let ([t, q], [u, v]) = (ends[near], ends[far]);
    // 본선은 여기서 조금 굽는다. 건넘선의 끝은 그 자리의 본선에 맞춘다.
    let snap = |x0: f64, z0: f64| -> Option<[f64; 2]> {
        let trunk = trunk_of(c)?;
        let d = along(trunk, [x0, z0], north_ends(trunk)?[0] + 1. - t);
        let on = |x: f64| {
            let p = trunk.place(d, x * trunk.layout_sign(d), 0.);
            [p.x, p.z]
        };
        north_mains(trunk, d)?.map(on).into_iter().find(|p| js::hypot(&[p[0] - x0, p[1] - z0]) < 0.8)
    };
    let crosses = js::abs(v - q) > 0.03 * (u - t) && t > SCISSORS - PORTAL - 2. && t < 0.;
    if crosses && js::abs(q) < half + 0.8 && js::abs(v) < half + 0.8 {
        let mut out = [from(ends[0]), from(ends[1])];
        let [x0, z0] = out[near];
        out[near] = snap(x0, z0).unwrap_or([x0, z0]);
        let [[a, b], [e, f]] = out;
        return Some([a, b, e, f]);
    }
    if u < 0.5 || !rides && (t > REACH || js::abs(q) > ASIDE || js::abs(v) > ASIDE) {
        return None;
    }
    let mut start = if t < 0. { [0., mix(q, v, -t / (u - t))] } else { [t, q] };
    if let Some(axis) = [-half, half].into_iter().find(|a| start[0] < 1. && js::abs(a - start[1]) < 0.8) {
        start = [0., axis];
    }
    let mut out = [from(ends[0]), from(ends[1])];
    out[near] = from(start);
    let [[a, b], [e, f]] = out;
    Some([a, b, e, f])
}
/// `LEADS`의 첫 칸은 완행 상행의 축에서 시작한다. 지도의 마디는 장면의 상행에서 0.3 m쯤 비켜 있어, 그대로 두면 분기의
/// 레일이 상행의 레일 옆에서 뭉툭하게 시작한다.
fn from_the_up_road(c: &Course, mut row: [f64; 4]) -> [f64; 4] {
    struct Starts([Option<[f64; 2]>; 2]);
    let find = || {
        Starts(LEADS.map(|lead| {
            let [x, z] = lead[0];
            let trunk = trunk_of(c)?;
            let namyeong = trunk.stations.iter().find(|s| s.stop.code == "134")?.d;
            let d = along(trunk, [x, z], namyeong - (NAMYEONG_Z - z));
            let p = trunk.place(d, gap_at(trunk, d) * trunk.layout_sign(d), 0.);
            (js::hypot(&[p.x - x, p.z - z]) < 0.8).then_some([p.x, p.z])
        }))
    };
    let starts = c.memo.peek(find).0;
    for i in [0, 2] {
        for (lead, start) in LEADS.iter().zip(starts) {
            // 마디의 점은 소수 첫째 자리로 적었다.
            if let Some([x, z]) = start.filter(|_| js::hypot(&[row[i] - lead[0][0], row[i + 1] - lead[0][1]]) < 0.6) {
                (row[i], row[i + 1]) = (x, z);
            }
        }
    }
    row
}
/// `MIDDLE_ROADS`마다, 본선에 닿는 첫 마디를 장면의 본선까지 옮기는 거리. 장면의 본선은 지도에서 0.1~0.9 m 비켜 있다.
fn middle_shifts(c: &Course) -> &[[f64; 2]; 6] {
    struct Shifts([[f64; 2]; 6]);
    let shift = |road: &[[f64; 2]]| {
        let [x, z] = road[0];
        let trunk = trunk_of(c)?;
        let namyeong = trunk.stations.iter().find(|s| s.stop.code == "134")?.d;
        let d = along(trunk, [x, z], namyeong - (NAMYEONG_Z - z));
        let on = |q: f64| {
            let p = trunk.place(d, q * trunk.layout_sign(d), 0.);
            [p.x - x, p.z - z]
        };
        north_mains(trunk, d)?.map(on).into_iter().find(|p| js::hypot(p) < 1.2)
    };
    &c.memo.peek(|| Shifts(MIDDLE_ROADS.map(|road| shift(road).unwrap_or([0.; 2])))).0
}
/// 이 선로의 마디나 칸의 끝을 `shift`에서 나누어 옮긴 자리. 본선에서 통째로 옮기고 반대쪽 끝에서는 그대로 두어, 한 자리에서 꺾이지 않는다.
fn middle_place(road: &[[f64; 2]], shift: [f64; 2], [x, z]: [f64; 2]) -> [f64; 2] {
    let (near, far) = (road[0][1], road[road.len() - 1][1]);
    let left = (far - z) / (far - near);
    [x + shift[0] * left, z + shift[1] * left]
}
/// `MIDDLE_ROADS`의 한 칸이면 그 칸을 놓을 자리. 끝을 저마다의 자리만으로 옮기므로 이어진 칸은 옮긴 뒤에도 이어진다.
fn middle_road(c: &Course, row: [f64; 4]) -> Option<[f64; 4]> {
    /// 칸의 끝은 0.1 m로 적혀 있다. 나란히 갈라지는 옆 선로의 칸은 이보다 멀다.
    const ON: f64 = 0.12;
    let on = |road: &[[f64; 2]], [x, z]: [f64; 2]| {
        road.windows(2).any(|w| {
            let ([a, b], [u, v]) = (w[0], w[1]);
            let t = (z - b) / (v - b);
            (-0.01..=1.01).contains(&t) && js::abs(mix(a, u, t) - x) < ON
        })
    };
    let ends = [[row[0], row[1]], [row[2], row[3]]];
    let which = MIDDLE_ROADS.iter().position(|road| ends.iter().all(|p| on(road, *p)))?;
    let [[x, z], [u, v]] = ends.map(|p| middle_place(MIDDLE_ROADS[which], middle_shifts(c)[which], p));
    Some([x, z, u, v])
}
/// 배경 선로가 `MIDDLE_ROADS`의 갈래로 본선에 닿는 지도의 마디인가.
pub fn meets_north_mains(x: f64, z: f64) -> bool {
    MIDDLE_ROADS.iter().any(|road| js::hypot(&[road[0][0] - x, road[0][1] - z]) < 0.05)
}
/// 남영 북쪽의 건넘선 둘레와 서쪽 본선 곁에서 `d`의 단면을 지나는 배경 선로들(`LEADS`, `BESIDE_BAY`, `WEST_ROAD`,
/// `MIDDLE_ROADS`)의 좌우 거리. 장면의 선로가 아니라 다른 표에는 없으므로, 전차선 기둥이 이 선로 위에 서지 않게 따로 본다.
pub fn bay_roads(c: &Course, d: f64) -> Vec<f64> {
    roads_by_the_bay(c, d, None)
}
/// `bay_roads`에 X자 건넘선의 다른 갈래까지 더한 것. 급행의 장면에서는 달리는 선로 자신이기도 하다. 본선의 자갈이 이 선로들의 침목을
/// 덮지 않게 한다.
pub fn roads_across_the_mains(c: &Course, d: f64) -> Vec<f64> {
    roads_by_the_bay(c, d, Some(MERGE_ROAD))
}
fn roads_by_the_bay(c: &Course, d: f64, more: Option<&[[f64; 2]]>) -> Vec<f64> {
    let p = c.frame(d);
    // `MIDDLE_ROADS`의 북쪽 끝부터 `WEST_ROAD`의 남쪽 끝까지.
    let west = (2056. ..WEST_ROAD[WEST_ROAD.len() - 1][1]).contains(&p.z);
    if !c.line.shared || !c.line.code.starts_with("K1") || !(1766. ..1990.).contains(&p.z) && !west || !(-625. ..-575.).contains(&p.x) {
        return vec![];
    }
    let along = |[x, z]: [f64; 2]| (x - p.x) * p.dx + (z - p.z) * p.dz;
    let across = |[x, z]: [f64; 2]| p.flat((z - p.z) * p.dx - (x - p.x) * p.dz) * c.layout_sign(d);
    let cut = |w: &[[f64; 2]]| {
        let (u, v) = (along(w[0]), along(w[1]));
        (u * v <= 0. && u != v).then(|| mix(across(w[0]), across(w[1]), u / (u - v)))
    };
    let fixed = LEADS.into_iter().chain(BESIDE_BAY).chain([WEST_ROAD]).chain(more).filter_map(|lead| lead.windows(2).find_map(cut));
    if !west {
        return fixed.collect();
    }
    let middle = MIDDLE_ROADS.into_iter().zip(middle_shifts(c)).filter_map(|(road, shift)| {
        road.windows(2).find_map(|w| cut(&[middle_place(road, *shift, w[0]), middle_place(road, *shift, w[1])]))
    });
    fixed.chain(middle).collect()
}
/// 완행 상행에서 갈라지는 두 선로의 한 칸인가.
pub fn leaves_the_up_road(row: [f64; 4]) -> bool {
    on_leads(&LEADS, row)
}
/// 지도의 한 칸이 이 선로들 위에 있는가. 본선이나 급행의 길에 가까워 여유에 걸린다.
fn on_leads(leads: &[&[[f64; 2]]], row: [f64; 4]) -> bool {
    let on = |lead: &[[f64; 2]], [x, z]: [f64; 2]| {
        lead.windows(2).any(|w| {
            let ([a, b], [u, v]) = (w[0], w[1]);
            let t = (z - b) / (v - b);
            (-0.1..=1.1).contains(&t) && js::abs(mix(a, u, t) - x) < 0.6
        })
    };
    leads.iter().any(|lead| on(lead, [row[0], row[1]]) && on(lead, [row[2], row[3]]))
}
/// 남영을 지나는 경부 본선의 하행과 상행 사이를 나란히 달리는 배경 선로의 한 칸(OSM 428893917, 380059565). 두 본선과
/// 4 m쯤 떨어져 있어 본선의 여유 안이지만 실제로 있는 선로다(사진 19243). 본선으로 갈라져 드는 칸은 해당하지 않는다.
/// 서쪽 본선의 바깥을 4 m쯤 떨어져 달리는 선로(OSM, 남영 북쪽 480~690 m)도 같다. 고가 모형의 KTX 연결선을 이어받는다. 그
/// 북쪽 끝 칸은 본선에서 5.3 m에서 6.3 m로 벌어져 한쪽만 여유에 걸리므로, 간격으로 가리지 않고 마디(`WEST_ROAD`)로 가린다. 가운데 선로의 `MIDDLE_NEXT`도 그렇다.
pub fn between_mains(c: &Course, [x, z, u, v]: [f64; 4]) -> bool {
    const STEP: f64 = 5.;
    // 열차 둘이 스치지 않는 간격.
    const APART: f64 = 3.4;
    // 열차의 여유에 걸리는 가장 먼 간격보다 조금 멀다.
    const BESIDE: f64 = 6.;
    /// 자리와 방향, 거기서 옆으로 잰 두 본선.
    struct Mains(Vec<[f64; 6]>);
    if !c.line.shared || !matches!(c.line.code.as_str(), "K1" | "K1S" | "K1D") {
        return false;
    }
    if on_leads(&[WEST_ROAD, MIDDLE_NEXT], [x, z, u, v]) {
        return true;
    }
    let make = || {
        let row = |t: &Course, d: f64| {
            let (p, [a, b]) = (t.frame(d), north_mains(t, d)?.map(|x| x * t.layout_sign(d)));
            Some([p.x, p.z, p.dx, p.dz, js::min(a, b), js::max(a, b)])
        };
        let ends = trunk_of(c).and_then(|t| Some((t, north_ends(t)?)));
        Mains(ends.map_or(vec![], |(t, [a, b])| js::through(a + 1., b - 1., STEP).filter_map(|d| row(t, d)).collect()))
    };
    let mains = &c.memo.peek(make).0;
    let inside = |x: f64, z: f64| {
        mains.iter().any(|[p, q, dx, dz, low, high]| {
            let (along, across) = ((x - p) * dx + (z - q) * dz, (z - q) * dx - (x - p) * dz);
            js::abs(along) <= STEP / 2. + 0.1 && (across > low + APART && across < high - APART || across > high + APART && across < high + BESIDE)
        })
    };
    [0., 0.5, 1.].into_iter().all(|t| inside(x + (u - x) * t, z + (v - z) * t))
}
/// 구로의 갈림을 지나 하행 완행이 고가에서 내려오는 동안 그 옆 아래를 달리는 경부 본선.
/// 가산디지털단지부터는 네 선로가 같은 높이라 대피선으로 그린다.
fn south_mains(c: &Course, d: f64) -> Option<Pair> {
    ridden_mains(c, d).filter(|_| past_guro(c, d) >= FORK)
}
/// 그 본선과, 서울 급행이 구로의 갈림에서 이 줄기로 옮겨 오는 앞의 `TAPER`까지.
fn ridden_mains(c: &Course, d: f64) -> Option<Pair> {
    if c.line.code != "K1S" || !reference(c) || past_guro(c, d) < FORK - TAPER || d >= gasan(c)? - GASAN {
        return None;
    }
    four(c, d).map(|[down, up, _]| [down, up])
}
/// 병점은 셋째 선로만 있는 역으로, 금정은 4호선과 섬을 나누는 역으로 짓는다. 그 앞뒤에서도 본선은
/// 끊기지 않고 완행 두 선로 사이를 지나간다.
pub fn passing_mains(c: &Course, d: f64) -> Option<Pair> {
    if !passing(c).iter().flatten().any(|[from, to]| d > *from && d < *to) {
        return None;
    }
    let st = c.nearest(d);
    if st.stop.code == "P168" {
        // 자료(line1-spread.txt)는 역의 앞에서 끝난다.
        return Some(MAIN.map(|road| on_centre(c, d, road, 0.)));
    }
    let [down, up, _] = four(c, d)?;
    if st.stop.code != "P149" {
        return Some([down, up]);
    }
    // 금정의 승강장 옆에서는 세 간격이 같다(geumjeong.rs). OSM의 값과 0.4 m 안에서 같다.
    let (pitch, f) = (gap_at(c, st.d) / 3., open(c, d));
    Some([mix(pitch, down, f), mix(2. * pitch, up, f)])
}
/// 1호선 기준 선형에서 금정을 지나는 경부 본선의 하행과 상행. 명학과 군포 사이에만 있다.
pub fn gyeongbu_mains(c: &Course, d: f64) -> Option<Pair> {
    passing(c)[0].filter(|[from, to]| d > *from && d < *to).and_then(|_| passing_mains(c, d))
}
/// 그 구간들: 명학~군포, 세류~세마, 직산~두정. 두정의 남쪽에서는 본선이 완행을 떠나 배경 선로가 이어받는다.
fn passing(c: &Course) -> [Option<Pair>; 3] {
    if c.line.code != "K1S" || !reference(c) {
        return [None; 3];
    }
    struct Passing([Option<Pair>; 3]);
    let find = || {
        let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).map(|s| s.d);
        let between = |[a, b]: [&str; 2]| Some([at(a)? + MAINS, at(b)? - MAINS]);
        let [geumjeong, byeongjeom] = [["P148", "P150"], ["P156", "P158"]].map(between);
        let dujeong = at("P167").zip(at("P168")).map(|(from, to)| [from + MAINS, to + DUJEONG_SOUTH[0]]);
        Passing([geumjeong, byeongjeom, dujeong])
    };
    c.shape.peek(find).0
}
fn gasan(c: &Course) -> Option<f64> {
    sought(c).gasan
}
/// 그 구간의 본선 높이. guro_junction.rs가 그리는 선로와 같다.
fn south_main_levels(c: &Course, d: f64) -> Option<Pair> {
    ridden_mains(c, d).and_then(|_| run_level(9., past_guro(c, d))).map(|y| [y; 2])
}
/// 옆 선로의 끝을 역에서 하행의 뒤와 앞으로 잰 거리. 가산디지털단지, 명학, 군포, 세류, 세마, 직산은 분기기 없이
/// 위의 본선에 이어지고, 광운대와 병점은 셋째 선로가 갈라지는 OSM의 분기기다.
fn siding_ends(code: &str) -> [Option<f64>; 2] {
    match code {
        "P142" => [Some(GASAN), None],
        "P148" | "P156" | "P167" => [None, Some(MAINS)],
        "P168" => [Some(641.), Some(DUJEONG_SOUTH[0])],
        "P150" | "P158" => [Some(MAINS), None],
        "110" => [Some(-UIJEONGBU[0][0]), Some(UIJEONGBU[UIJEONGBU.len() - 1][0])],
        "119" => [Some(-GWANGUN[0][0]), Some(GWANGUN[GWANGUN.len() - 1][0])],
        "160" => [None, Some(688.)],
        "P169" => [Some(560.), Some(370.)],
        "P172" => [Some(281.), Some(469.)],
        "P157" => [Some(-BYEONGJEOM[0][0]), Some(BYEONGJEOM[BYEONGJEOM.len() - 1][0])],
        _ => [None; 2],
    }
}
/// 가운데 두 본선에 서고 섬 바깥에 대피선이 있는 역(동두천~양주, 도봉산, 창동, 배방~신창)에서 대피선이 본선에서
/// 떨어진 거리. OSM을 10 m마다 잰 표다(scripts/seoul/south-loops.py).
static LOOPS: LazyLock<HashMap<&'static str, Loops>> = LazyLock::new(|| Loops::table(include_str!("../../data/l1-loops.txt")));
/// 표마다 `[앞, 뒤]`의 `[하행, 상행]` 대피선이 본선에 닿는 거리.
static TOES: LazyLock<HashMap<&'static str, [Pair; 2]>> = LazyLock::new(|| {
    let toe = |loops: &Loops, side: f64, road: usize| {
        let apart = |t: &f64| loops.read(side * t, road) > 0.05;
        js::through(0., loops.end(side), 10.).filter(apart).last().map_or(0., |t| t + 10.)
    };
    LOOPS.iter().map(|(code, loops)| (*code, [-1., 1.].map(|side| [0, 1].map(|road| toe(loops, side, road))))).collect()
});
/// 분기점이 승강장 끝에서 이보다 가까우면 두 곡선이 겹친다. 추정.
const SHORT_LEAD: f64 = 195.;
/// 승강장 끝에서 이만큼 가는 동안 표의 기울기에 이른다. 추정.
const BEND: f64 = 40.;
fn loops_of(st: &Platform) -> Option<&'static Loops> {
    LOOPS.get(st.stop.code.as_str()).filter(|_| st.siding.as_deref() == Some("inner"))
}
/// 승강장 옆은 역 모형처럼 두 섬의 너비를 같게 두고(잰 값의 평균), 승강장 끝에서 60 m에 걸쳐 잰 값으로 옮겨 간다.
/// 분기점이 가까운 쪽에서는 그러면 대피선이 바깥으로 부풀었다가 급히 돌아온다(신창 앞에서 반지름 68 m). 거기서는
/// 승강장 끝에 남은 차이를 분기점까지 고르게 푼다.
fn refuge(c: &Course, d: f64, up: bool) -> Option<f64> {
    let st = c.nearest(d);
    if st.stop.code == "P168" && c.line.code == "K1S" {
        // 두 섬의 바깥에 완행이 서므로 대피선은 완행의 안쪽에 있다.
        let t = (d - st.d) * c.dir;
        // 상행 쪽의 표는 0으로 끝나지 않는다. 끝값을 그대로 두면 줄기가 그리지 않는 대피선이 천안과의 가운데까지 이어지는 것으로
        // 보여, 거기 있는 경부1선의 상행과 대피선을 배경 선로에서도 숨겼다.
        if up && t > DUJEONG_SOUTH[0] + DUJEONG_PAST {
            return Some(0.);
        }
        return Some(-along_table(DUJEONG_LOOPS[usize::from(up)], t));
    }
    let loops = loops_of(st)?;
    let (t, road, hall) = ((d - st.d) * c.dir, usize::from(up), loops.hall(st.half));
    let reach = platform_reach(c, st, d - st.d);
    let away = js::abs(t) - reach;
    let long = TOES[st.stop.code.as_str()][usize::from(t > 0.)][road] - reach;
    if away <= 0. || !(BEND..SHORT_LEAD).contains(&long) {
        return Some(mix(hall, loops.read(t, road), smoothstep(5., 65., away)));
    }
    let steep = long / (long - BEND / 2.);
    let run = match away {
        _ if away < BEND => steep * away * away / (2. * BEND),
        _ if away < long => steep * (away - BEND / 2.),
        _ => away,
    };
    let read = |run: f64| loops.read(js::sign(t) * (reach + run), road);
    Some(read(run) + (hall - read(0.)) * (1. - smoothstep(0., long, away)))
}
/// 대피선이 있는 배방~신창에서 `[하행 쪽, 상행 쪽]` 대피선의 배치를 옮길 거리와, 땅에 놓을 때(warp.rs) 그쪽 본선보다 더 옮길 나머지.
///
/// 표의 분기점은 중심선의 것보다 승강장에서 멀다. 그 차이를 땅에 놓을 때 옮기면, 두 선로가 0.5~1.7 m 떨어진 목에서 본선의 안쪽
/// 레일이 대피선을 따라가 궤간이 1.23 m까지 좁아졌다(온양온천, 신창). 배치에서 두 선로의 레일이 이미 엇갈려 있어 옮기는 폭을
/// 바꾸어서는 풀리지 않는다. 그래서 목에서는 땅에 놓을 자리를 그대로 배치로 삼는다. 옮길 것이 없으므로 레일, 텅레일, 크로싱,
/// 가드레일, 침목, 체결구가 모두 제 모양대로 놓인다. 승강장 옆의 배치는 역 모형의 것 그대로다.
fn settled(c: &Course, d: f64) -> Option<[Pair; 2]> {
    if crate::material::WEB_LOOK || c.line.code != "K1S" || !reference(c) {
        return None;
    }
    let st = c.nearest(d);
    loops_of(st)?;
    let Settled { from, by, to } = c.memo.peek(|| Settled::of(c));
    let to = read_rows(to, *from, d);
    let beside = js::abs(d - st.d) <= platform_reach(c, st, d - st.d);
    let by = if beside { [0.; 2] } else { read_rows(by, *from, d) };
    Some([by, [to[0] - by[0], to[1] - by[1]]])
}
/// 줄기의 표본 `from`부터 적은 값을 거리 `d`에서 읽는다. 적지 않은 곳은 0이다.
fn read_rows(rows: &[Pair], from: usize, d: f64) -> Pair {
    let at = (d + MARGIN) / STEP - from as f64;
    if at < 0. {
        return [0.; 2];
    }
    let i = at as usize;
    let [p, q] = [i, i + 1].map(|i| rows.get(i).copied().unwrap_or_default());
    [0, 1].map(|side| mix(p[side], q[side], at - i as f64))
}
/// 표본마다 두 대피선의 배치를 표에서 옮길 거리와, 땅에 놓을 자리까지의 거리. 저마다 그쪽 본선에서 잰다.
struct Settled {
    from: usize,
    by: Vec<Pair>,
    to: Vec<Pair>,
}
impl Settled {
    fn of(c: &Course) -> Self {
        /// 두 선로가 이보다 가까우면 레일이 겹친다. 거기서부터는 배치가 땅의 자리다. 레일 두 가닥의 폭 1.74 m에 여유를 둔 값이다.
        const NECK: f64 = 2.;
        /// 목이 멀어도 이만큼 가는 동안에는 다 옮긴다. 추정.
        const LONG: f64 = 120.;
        let first = c.stations.iter().position(|s| loops_of(s).is_some()).unwrap_or(0);
        let from = js::max(0., js::floor((c.stations[first.saturating_sub(1)].d + MARGIN) / STEP)) as usize;
        let at = |i: usize| (from + i) as f64 * STEP - MARGIN;
        let places: Vec<[Pair; 2]> = (from..c.samples()).map(|i| loop_places(c, i as f64 * STEP - MARGIN)).collect();
        let ground: Vec<Pair> = places.iter().map(|p| p.map(|[_, to]| to)).collect();
        let to: Vec<Pair> = places.iter().map(|p| p.map(|[x, to]| to - x)).collect();
        let mut by = to.clone();
        for st in c.stations.iter().filter(|s| loops_of(s).is_some()) {
            for (way, road) in [(-1., 0), (-1., 1), (1., 0), (1., 1)] {
                let reach = platform_reach(c, st, way);
                let near = |u: &f64| js::abs(read_rows(&ground, from, st.d + way * (reach + u))[road]) >= NECK;
                let long = js::through(STEP, LONG, STEP).take_while(near).last().unwrap_or(STEP);
                // 승강장 끝에서 배치가 땅의 자리에서 벗어난 거리와 기울기를 이어받아 목에서 0으로 끝나는 3차 곡선. 정한 거리에 풀면
                // 신창 앞에서 배치의 반지름이 94 m까지 줄었다.
                let off = |u: f64| -read_rows(&to, from, st.d + way * (reach + u))[road];
                let (start, slope) = (off(0.), (off(0.) - off(-STEP)) / STEP * long);
                let left = |t: f64| start * (1. + t * t * (2. * t - 3.)) + slope * t * (1. - t) * (1. - t);
                for (i, by) in by.iter_mut().enumerate() {
                    let away = (at(i) - st.d) * way - reach;
                    // 승강장 안쪽의 첫 표본도 푼다. 남겨 두면 끝을 막 벗어난 자리가 그 표본과 섞여 배치가 거기서 뛴다.
                    if away > -STEP && away < long {
                        by[road] += left(away / long);
                    }
                }
            }
        }
        Self { from, by, to }
    }
}
/// `d`에서 두 대피선(하행 쪽, 상행 쪽)의 `[표의 자리, 땅에 놓을 자리]`. 저마다 그쪽 본선에서 잰다.
fn loop_places(c: &Course, d: f64) -> [Pair; 2] {
    /// 중심선이 분기점 바로 앞에서 끝나는 곳(배방)에서는 이만큼 앞에서부터 표의 자리로 돌아온다.
    const ENDS: f64 = 60.;
    let st = c.nearest(d);
    let (Some(_), Some(down), Some(up)) = (loops_of(st), refuge(c, d, false), refuge(c, d, true)) else { return [[0.; 2]; 2] };
    let gap = gap_at(c, d);
    let laid = [-down, gap + up];
    // `shifts`의 상행과 같은 값이다.
    let up = Some(on_centre(c, d, LOCAL_UP, gap) - gap).filter(|by| js::abs(*by) < 8.).unwrap_or(0.);
    let (own, room) = (super::pairs::loops(c, d), super::pairs::loop_room(c, d));
    let mains = [[0.; 2], [gap, up]];
    let other = [[gap, gap + up], [0.; 2]];
    let beside = js::abs(d - st.d) <= platform_reach(c, st, d - st.d);
    [0, 1].map(|side| {
        let [main, with] = mains[side];
        let own = own[side].map(|own| super::pairs::clear(own, laid[side], other[side]));
        let by = super::pairs::aside_rounded(laid[side], mains[side], own) - with;
        let x = laid[side] - main;
        [x, x + if beside { by } else { by * smoothstep(0., ENDS, room[side]) }]
    })
}
/// 표에 적힌 그대로의 두 대피선(하행 쪽, 상행 쪽)을 기준 선형에서 잰 좌우 거리. 장면의 대피선은 승강장 둘레에서
/// 이 자리를 몇 m 벗어나지만, 지도의 그 선로를 대신한다.
pub fn loops_on_the_map(c: &Course, d: f64) -> [Option<f64>; 2] {
    let st = c.nearest(d);
    let Some(loops) = loops_of(st).filter(|_| reference(c)) else { return [None; 2] };
    let [down, up] = [0, 1].map(|road| Some(loops.read((d - st.d) * c.dir, road)).filter(|x| *x > 0.05));
    [down.map(|x| -x), up.map(|x| gap_at(c, d) + x)]
}
/// 상행과 하행의 대피선을 따로 잰 역인가. 한쪽이 본선에 닿은 뒤에도 다른 쪽은 더 이어진다.
pub fn measured_loops(c: &Course, d: f64) -> bool {
    reference(c) && refuge(c, d, true).is_some()
}
/// 대피선이 분기기 없이 본선에 이어지는 끝점인가. 역의 식은 거기서 이미 0이라, 그대로 두면 첫 단면만 완행
/// 선로에 놓여 레일이 선로를 가로지른다.
fn meets_mains(c: &Course, d: f64) -> bool {
    let st = c.nearest(d);
    let end = siding_ends(&st.stop.code)[usize::from((d - st.d) * c.dir > 0.)];
    end.is_some_and(|end| js::abs(js::abs(d - st.d) - end) < 1e-3) && joined(c, d)
}
pub fn fit_turnout(c: &Course, st: &Platform, side: f64, own: f64) -> f64 {
    let shared = c.track.lane.is_some() || c.track.rise.is_some();
    let loops = loops_of(st);
    let end = loops.map(|l| l.end(side * c.dir)).or(siding_ends(&st.stop.code)[usize::from(side * c.dir > 0.)]).filter(|_| shared);
    end.map_or(own, |run| st.d + side * run)
}
/// 구내 모형이 없는 곳에서 줄기가 함께 그리는 선로: 급행 하행·상행, 본선 하행·상행.
/// 노량진~신도림, 구로~가산디지털단지, 수원 남쪽의 건넘선이다. 뒤의 두 곳에서는 급행 자리에 완행을, 군포에서는
/// 바깥 대피선을 적는다. 이 열차에서 본 좌우 거리와, 이 열차의 레일에서 잰 높이다.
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
    let pairs = in_the_open(c, d).then(|| [fast(c, d), main_line(c, d)]);
    let mains = || passing_mains(c, d).unwrap_or_else(|| [siding_at(c, d), far_siding_at(c, d)]);
    let pairs = pairs.or_else(|| loops(c, d).map(|out| [out, mains()]));
    let [[a, b], [e, f]] = pairs.or_else(|| Some([[0., gap_at(c, d)], south_mains(c, d).or_else(|| passing_mains(c, d)).or_else(|| links(c, d)).or_else(|| north_mains(c, d))?]))?;
    Some([a, b, e, f])
}
/// `open_roads`의 `i`번째 선로의 높이. 그 구간의 끝점에서는 바로 안쪽의 높이다. 끝점을 0으로 보면 레일과
/// 전차선의 마지막 토막이 열차의 레일 높이로 꺾인다.
pub fn open_level(c: &Course, d: f64, i: usize) -> f64 {
    [0., -0.01, 0.01].into_iter().find_map(|off| open_roads(c, d + off)).map_or(0., |r| r[i][1])
}
/// 줄기의 두 선로(완행 하행·상행)를 이 열차에서 본 좌우 거리와 높이. 줄기를 타는 열차에게는 제 두 선로다.
pub fn trunk_pair(c: &Course, d: f64) -> [[f64; 2]; 2] {
    fn axes(c: &Course, d: f64) -> Option<Pair> {
        seen(c, d, &axes).or_else(|| Some([0., gap_at(c, d)]))
    }
    fn levels(c: &Course, d: f64) -> Pair {
        if let Some(lane) = &c.track.lane {
            return levels(&lane.course, lane.reference(d));
        }
        if let Some((trunk, at, _)) = beside_view(c, d) {
            return levels(trunk, at);
        }
        let y = c.frame(d).y;
        [y, y + c.beside(d)]
    }
    let (x, y, own) = (axes(c, d).unwrap_or_default(), levels(c, d), c.frame(d).y);
    [[x[0], y[0] - own], [x[1], y[1] - own]]
}
/// 서울 급행이 본선을 달리는 동안 옆을 달리는 다른 열차의 선로: 이 열차에서 본 좌우 거리와 높이. `rapid`는 용산~구로의
/// 급행 선로를 달리는 열차이고 나머지는 완행 선로를 달린다. `against`는 마주 오는 열차다. 1호선이 땅속에 있거나 급행이
/// 줄기를 따르지 않는 곳에서는 None이다.
pub fn beside_the_limited(c: &Course, d: f64, rapid: bool, against: bool) -> Option<[f64; 2]> {
    fn quick(c: &Course, d: f64) -> Option<Pair> {
        seen(c, d, &quick).or_else(|| (c.line.code == "K1" && c.dir > 0.).then(|| fast(c, d)))
    }
    let (trunk, at) = under(c, d)?;
    if trunk.tunnel(at) {
        return None;
    }
    let i = usize::from((c.dir > 0.) == against);
    if rapid {
        return Some([quick(c, d)?[i], open_level(c, d, i)]);
    }
    let [x, y] = trunk_pair(c, d)[i];
    Some([beside_at_suwon(c, d).map_or(x, |roads| roads[i]), y])
}
/// 경부 본선을 달리는 서울 급행인가. 제 계통의 완행을 줄기로 삼는다.
pub fn is_limited(c: &Course) -> bool {
    let map = c.track.lane.as_ref().map_or(c, |lane| &*lane.course);
    map.line.code == "K1S" && map.track.trunks.iter().any(|on| !on.one_stop() && on.course.line.code == "K1S")
}
/// 서울 급행처럼 줄기의 완행 선로를 벗어나 본선을 달리는 열차에서 본 맞은편 본선. 완행 선로에 있으면 None이다.
pub fn facing_main(c: &Course, d: f64) -> Option<f64> {
    fn mains(c: &Course, d: f64) -> Option<Pair> {
        seen(c, d, &mains).or_else(|| (c.line.code == "K1S" && reference(c)).then(|| opposite_mains(c, d)))
    }
    let (pair, own) = (mains(c, d)?, usize::from(c.dir < 0.));
    (js::abs(pair[own]) < 1. && js::abs(trunk_pair(c, d)[own][0]) > 3.).then_some(pair[1 - own])
}
/// 이 열차가 따르는 줄기와 거기서의 거리.
pub fn under(c: &Course, d: f64) -> Option<(&Course, f64)> {
    let (map, at) = c.track.lane.as_ref().map_or((c, d), |lane| (&*lane.course, lane.reference(d)));
    beside_view(map, at).map(|(trunk, at, _)| (&**trunk, at))
}
fn open_levels(c: &Course, d: f64) -> Option<[f64; 4]> {
    if let Some(lane) = &c.track.lane {
        return open_levels(&lane.course, lane.reference(d));
    }
    if let Some((trunk, at, _)) = beside_view(c, d) {
        return open_levels(trunk, at);
    }
    let y = c.frame(d).y;
    if let Some([a, b]) = south_main_levels(c, d) {
        return Some([y, y + c.beside(d), a, b]);
    }
    if north_mains(c, d).is_some() {
        // 남영부터는 완행과 같은 높이다.
        let [a, b] = main_levels(c, d).unwrap_or([y; 2]);
        return Some([y, y + c.beside(d), a, b]);
    }
    if passing_mains(c, d).or_else(|| links(c, d)).or_else(|| loops(c, d)).is_some() {
        return Some([y, y + c.beside(d), y, y + c.beside(d)]);
    }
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
/// 줄기가 옆 선로를 함께 그리는 구간의 끝. 선로 토막을 여기서 나눈다. 줄기를 달리는 계통은 줄기의 끝을 제 거리로 옮겨
/// 받는다. 나누지 않으면 토막의 가운데가 구간 밖일 때 옆 선로가 토막째 빠져, 이어받는 배경 선로와의 사이가 30 m까지 빈다.
pub fn open_limits(c: &Course) -> Vec<f64> {
    if let Some(lane) = &c.track.lane {
        return open_limits(&lane.course).into_iter().map(|d| lane.course.length - d).collect();
    }
    let mut out = own_limits(c);
    if c.line.code.starts_with("K1") {
        for on in c.track.trunks.iter().filter(|on| on.course.line.code.starts_with("K1")) {
            out.extend(open_limits(&on.course).into_iter().map(|d| d - on.at(0.)).filter(|d| (on.start()..=on.end()).contains(d)));
        }
    }
    out
}
fn own_limits(c: &Course) -> Vec<f64> {
    if c.line.code != "K1S" || !reference(c) {
        let links = yard_link_ends(c).into_iter().flatten().flatten();
        return [open_ends(c), north_ends(c), calling_ends(c)].into_iter().flatten().flatten().chain(links).chain(crossover_ends(c)).collect();
    }
    let suwon = c.stations.iter().find(|s| s.stop.code == "P155").map(|s| s.d);
    let mut out: Vec<f64> = suwon.into_iter().flat_map(|at| link_ends().map(move |d| at + d)).collect();
    // 서울 급행이 줄기에 닿는 자리. 여기서 나누지 않으면 줄기의 본선을 그리던 레일이 급행의 선로로 튄다.
    if let Some(on) = c.track.trunks.iter().find(|on| on.course.line.code == "K1").filter(|_| from_seoul(c)) {
        out.push(on.start());
        out.extend(north_ends(&on.course).map(|[from, _]| from - on.at(0.)));
    }
    out.extend(guro_station(c).map(|at| at + FORK));
    out.extend(gasan(c).map(|at| at - GASAN));
    out.extend(passing(c).into_iter().flatten().flatten());
    let gunpo = c.stations.iter().find(|s| s.stop.code == "P150").map(|s| s.d);
    out.extend(gunpo.into_iter().flat_map(|at| [GUNPO[0][0], GUNPO[7][0]].map(|t| at + t)));
    out.extend(crossover_ends(c));
    out
}
/// 건넘선과 갈래마다 표의 두 끝.
fn crossover_ends(c: &Course) -> impl Iterator<Item = f64> + '_ {
    crossover_tables(c).into_iter().flatten().flat_map(|table| [table.first(), table.last()]).flatten().map(|p| p[0])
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
/// 서울역(지상) 승강장 선로의 높이. 다른 지상역처럼 땅의 높이(height.json)에 6.5 m를 더한 추정이다.
pub const SEOUL_LEVEL: f64 = 27.5;
/// 경부 본선은 대방의 북쪽에서 완행과 급행 밑을 지나 동쪽으로 옮긴다(daebang_profile.rs).
fn main_levels(c: &Course, d: f64) -> Option<Pair> {
    if let Some(y) = Some(past_guro(c, d)).filter(|past| *past > YARD).and_then(|past| run_level(9., past)) {
        return Some([y; 2]);
    }
    let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).map(|s| s.d);
    let (noryangjin, daebang, singil) = (at("136")?, at("137")?, at("138")?);
    // 서울역(지상)에서 남영까지 내려온다. 두 역 사이의 높이는 추정이다.
    let namyeong = at("134")?;
    if d < namyeong {
        // 굴로 내려가는 1호선은 급행과 다른 길이로 달린다. 이 단면에서 하행 본선이 지나는 자리의 z로 옮겨 읽는다.
        let z = c.place(d, down_to_seoul(c, d, 0.) * c.layout_sign(d), 0.).z;
        return Some([level_to_seoul(c, namyeong, z); 2]);
    }
    let from = noryangjin + 460.;
    if d <= from || d >= singil {
        return None;
    }
    let mouth = js::min(along(c, NORTH, daebang), along(c, SOUTH, daebang)) - 20.;
    let level = |d: f64| c.frame(d).y;
    let profile = [[from, level(from), 0.], [mouth, UNDERPASS_LEVEL, 0.], [daebang, UNDERPASS_LEVEL, 0.], [singil, level(singil), 0.]];
    Some([elevation(&profile, d); 2])
}

/// 남영에서 서울역(지상)까지, 급행의 선로가 `z`에서 지나는 높이. 어느 장면에서나 급행이 달리는 길이로 재야 비탈이 같다.
/// 서울역의 승강장은 평평하고, 서울 급행의 높이표(network.rs)와 같은 반길이를 둔다.
fn level_to_seoul(c: &Course, namyeong: f64, z: f64) -> f64 {
    let level = c.frame(namyeong).y;
    // 본선이 끝나는 PORTAL까지는 줄기의 거리가 급행의 거리와 같고, 거기서는 선로가 거의 남북으로 곧다.
    let knee = bay_run(c.frame(namyeong - PORTAL).z - (LEVEL_NORTH - PORTAL));
    elevation(&[[0., SEOUL_LEVEL, c.half_train + 9.], [knee, level, 0.], [knee + LEVEL_NORTH, level, 0.]], bay_run(z))
}
/// 승강장의 가운데에서 `z`까지 그 선로를 따라 잰 길이. 북쪽은 음수다.
fn bay_run(z: f64) -> f64 {
    const PIECE: f64 = 5.;
    static RUN: std::sync::LazyLock<Vec<f64>> = std::sync::LazyLock::new(|| {
        let mut out = vec![0.];
        let mut from = BAY_STOP;
        while from < BAY[BAY.len() - 1][0] {
            out.push(out[out.len() - 1] + js::hypot(&[toward_seoul(from + PIECE) - toward_seoul(from), PIECE]));
            from += PIECE;
        }
        out
    });
    let t = (z - BAY_STOP) / PIECE;
    let last = RUN.len() - 1;
    if t <= 0. {
        return t * PIECE;
    }
    if t >= last as f64 {
        return RUN[last] + (t - last as f64) * PIECE;
    }
    mix(RUN[t as usize], RUN[t as usize + 1], t.fract())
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
    // 떨어진 두 구간의 사이.
    if run > 200. {
        return None;
    }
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
    let table = read(&c.shape.peek(|| Six(project(c, "6"))).0, d)?;
    let own = [FAST[0], FAST[1], MAIN[0], MAIN[1], LOCAL_UP];
    Some(std::array::from_fn(|i| on_centre(c, d, own[i], table[i])))
}
/// 경부선 여섯 선로, 경인선 세 선로, 경원선 상행의 중심선(data/centrelines.txt).
const OWN_LINES: [(&str, &str); 12] = [
    ("gyeongbu", "main1-down"), ("gyeongbu", "main1-up"), ("gyeongbu", "main2-up"), ("gyeongbu", "main3-down"), ("gyeongbu", "main3-up"),
    ("gyeongbu", "main2-down"), ("gyeongin", "fast-down"), ("gyeongin", "fast-up"), ("gyeongin", "local-up"),
    ("gyeongwon", "up"), ("suwon", "fast-down"), ("suwon", "fast-up"),
];
const MAIN: [usize; 2] = [0, 1];
const LOCAL_UP: usize = 2;
const FAST: [usize; 2] = [3, 4];
const LOCAL_DOWN: usize = 5;
/// 경인선의 급행 하행·상행과 완행 상행. 영등포 남쪽에서 시작해 구로까지는 경부선의 선로와 같다.
const INCHEON_FAST: [usize; 2] = [6, 7];
const INCHEON_UP: usize = 8;
const GYEONGWON_UP: usize = 9;
/// 수원의 3번과 8번의 길. 비키는 완행이 3번에, 비키지 않는 상행이 8번에 선다(`at_suwon`). 상행은 건넘선으로 경부1선과 2선 사이를 옮겨 다닌다.
const SUWON_FAST: [usize; 2] = [10, 11];
/// 줄기에서 그 선로의 중심선까지 잰 거리. 중심선이 시작하고 끝나는 100 m(급행은 40 m)에서는 표의 값에서 옮겨 온다.
fn on_centre(c: &Course, d: f64, road: usize, table: f64) -> f64 {
    struct Roads([Beside; 12]);
    if !reference(c) {
        return table;
    }
    let of = |(line, road)| if line != "gyeongbu" && (line == "suwon") == (c.line.code == "K1") { Beside::default() } else { Beside::of(c, centre(line, road)) };
    let roads = &c.shape.peek(|| Roads(crate::spread::few(OWN_LINES.len(), |i| of(OWN_LINES[i])).try_into().unwrap_or_else(|_| unreachable!()))).0;
    // 급행 선로는 용산의 승강장 앞에서 시작하고 거기서부터 배치와 고르게 벌어진다. 길게 옮기면 그만큼 벗어난 채로 달린다.
    let ease = if FAST.contains(&road) { 40. } else { 100. };
    roads[road].at(d).map_or(table, |x| mix(table, x, smoothstep(0., ease, roads[road].room(d))))
}
/// 수원의 두 저상 승강장에 붙은 선로 4~7번. 이 열차에서 본 좌우 거리다. 가운데 둘이 본선의 하행과 상행이고,
/// 남쪽 목에서 급행 선로에 이어질 때까지 적혀 있다. 줄기에 놓이지 않은 열차는 None. 7번은 `beside_eighth`의 자리다.
pub fn suwon_yard(c: &Course, d: f64) -> Option<[f64; 4]> {
    // 서울 급행의 하행도 `reference`이지만 표는 완행의 선로에서 잰 값이다.
    if c.line.code == "K1S" && reference(c) && beside_view(c, d).is_none() {
        let [p, down, up, q] = suwon_rows(c, d)?;
        // 승강장 옆에서는 `own_places`가 두 본선을 중심선에 옮긴다.
        let [down, up] = [(MAIN[0], down), (MAIN[1], up)].map(|(road, x)| mix(x, on_centre(c, d, road, x), open(c, d)));
        return Some([p, down, up, beside_eighth(c, d, q)]);
    }
    seen(c, d, &suwon_yard)
}
/// 줄기에서 잰 그 네 선로의 표.
fn suwon_rows(c: &Course, d: f64) -> Option<[f64; 4]> {
    struct Yard(Vec<Row<4>>);
    read(&c.shape.peek(|| Yard(project(c, "S"))).0, d)
}
/// 땅의 `q`에 있는 7번을 배치에 두는 자리. 승강장 북쪽 끝에서 8번의 배치는 땅보다 3.4 m 안쪽이라 7번에 1.1 m까지 다가온다. 그러면
/// 배치에서 두 선로의 레일이 엇갈려 8번의 왼쪽 레일이 7번 옆에 남는다. 두 레일이 저마다 제 선로를 따를 만큼 띄우고, 땅에 놓을 때
/// 되돌린다(`own_places`). 땅에서도 그보다 가까운 남쪽 목에서는 그대로다.
fn beside_eighth(c: &Course, d: f64, q: f64) -> f64 {
    /// `Warp`가 레일의 바깥 면까지 옮기는 0.82 m가 두 선로 사이의 0.45가 되는 간격보다 조금 넓다.
    const ROOM: f64 = 1.85;
    let Some([_, eighth, _]) = four(c, d) else { return q };
    js::min(q, laid_beside(c, d)[1] - js::min(ROOM, eighth - q))
}
/// `suwon_yard`의 자료가 시작하기 전, 수원의 북쪽 300 m까지 본선의 하행과 상행.
pub fn suwon_mains(c: &Course, d: f64) -> Option<Pair> {
    if c.line.code != "K1S" || !reference(c) {
        return seen(c, d, &suwon_mains);
    }
    let north = c.stations.iter().find(|s| s.stop.code == "P155").is_some_and(|s| (-305. ..-150.).contains(&(d - s.d)));
    north.then(|| MAIN.map(|road| on_centre(c, d, road, 0.)))
}
/// 그보다 북쪽에서 화서까지 본선의 하행과 상행. 줄기의 안쪽 두 선로는 여기서 3번과 8번으로 옮겨 가므로 본선의 자리가 아니다.
/// 옆의 선로를 따라 옮겨지지 않게 중심선을 배치의 좌표로 되돌린다.
pub fn mains_to_suwon(c: &Course, d: f64) -> Option<Pair> {
    if c.line.code != "K1S" || !reference(c) {
        return seen(c, d, &mains_to_suwon);
    }
    let (p, sign) = (c.frame(d), c.layout_sign(d));
    let past = d - c.stations.iter().find(|s| s.stop.code == "P155")?.d;
    (-1200. ..-290.).contains(&past).then(|| MAIN.map(|road| p.flat(on_centre(c, d, road, 0.) * sign) * sign))
}
/// 남영 앞뒤의 경부 본선 하행과 상행.
fn namyeong(c: &Course, d: f64) -> Option<Pair> {
    struct North(Vec<Row<2>>);
    let rows = &c.shape.peek(|| North(project(c, "N"))).0;
    // 서울 급행은 자료가 시작하기 57 m 앞에서 줄기 옆으로 온다. 거기까지는 첫 값이다.
    let table = read(rows, js::max(d, rows.first()?.d))?;
    let [down, up] = MAIN.map(|i| on_centre(c, d, i, table[i]));
    // 상행의 중심선은 z 2,134 m의 건넘선에서 곧장 가 서울역의 서쪽 승강장으로 36 m까지 벌어진다. 줄기의 상행은 그 건넘선으로
    // 하행의 4 m 옆에 붙어 급행의 건넘선(`MERGE`)과 배경 선로에 이어지므로, 거기부터는 표를 따른다.
    let up = mix(table[1], up, smoothstep(2140., 2200., c.frame(d).z));
    // 자료의 상행은 건넘선으로 하행 본선에 옮겨 탄 급행의 길이다(`seoul_line`). 상행 본선은 그 북쪽에서도 4 m 옆에
    // 나란하다(OSM에서 z 1,900 m의 간격 3.9 m).
    let down = down_to_seoul(c, d, down);
    Some([down, js::max(up, down + 4.)])
}
/// 표는 완행의 하행에서 잰 거리인데, 고르게 다듬은 완행은 표를 잰 지도의 선에서 벗어난다. 배경 선로가 이어받는 북쪽 끝
/// 둘레에서는 하행 본선이 지나는 자리(`BAY`)에서 바로 잰다.
fn down_to_seoul(c: &Course, d: f64, table: f64) -> f64 {
    let p = c.frame(d);
    let w = 1. - smoothstep(1905., 1950., p.z);
    if w == 0. || p.z < BAY[0][0] || js::abs(p.x + 590.) > 60. || js::abs(p.dz) < 0.5 {
        return table;
    }
    let sign = c.layout_sign(d);
    let mut x = table;
    for _ in 0..6 {
        let (u, v) = (p.x - p.dz * x * sign, p.z + p.dx * x * sign);
        x += (u - toward_seoul(v)) / (p.dz * sign);
    }
    mix(table, x, w)
}
/// 수원 북쪽에서 급행의 하행과 상행이 본선을 떠나 3번과 8번으로 갈라지기 시작하는 자리. 역에서 하행으로 잰다. 지도의 분기점은
/// 상행이 -619~-615 m(OSM 495578246)이고, 그 앞의 곡선은 추정이다.
pub const SUWON_FORKS: Pair = [-480., -638.];
/// 갈라지기 전에는 본선 위에 있고, 갈라진 뒤에는 제 중심선으로 간다. 8번의 중심선은 갈라지기 150 m 앞부터 본선에서 0.14~0.62 m
/// 벗어나 있는데, 지도의 상행(OSM 770798672)은 본선의 중심선과 0.07 m 안에서 같다.
fn from_the_main(past: f64, i: usize, main: f64, own: f64) -> f64 {
    /// 8번이 본선을 떠나는 곡선의 반지름.
    const RADIUS: f64 = 400.;
    let to = [[-480., -440.], [-615., -580.]][i];
    if past >= to[1] {
        return own;
    }
    let out = if i == 1 { js::pow(js::max(0., past - SUWON_FORKS[1]), 2.) / (2. * RADIUS) } else { 0. };
    mix(main + out, own, smoothstep(to[0], to[1], past))
}
/// 네 선로 구간의 가운데 하행, 가운데 상행, 완행 상행.
pub fn four(c: &Course, d: f64) -> Option<[f64; 3]> {
    // 한 자리의 간격과 두 옆 선로가 저마다 묻는다.
    crate::recent::four(c.id, d, || four_centres(c, d))
}
fn four_centres(c: &Course, d: f64) -> Option<[f64; 3]> {
    struct Four(Vec<Row<3>>);
    // 서울 급행처럼 줄기를 떠나 달리는 열차의 반대 선로는 완행의 것이 아니다.
    let trunk = matches!(c.line.code.as_str(), "K1" | "K1S") && c.track.trunks.iter().all(|on| on.one_stop() || on.course.line.code != c.line.code);
    let table = || {
        let mut out = if trunk { project(c, &c.line.code) } else { vec![] };
        for st in c.stations.iter().filter(|_| trunk) {
            let rows = split(&st.stop.code).unwrap_or_default().iter();
            let rows = rows.map(|&[t, down, inner, up]| Row { d: st.d + t, at: [down, inner, up] });
            let last = out.last().map_or(f64::NEG_INFINITY, |r| r.d);
            out.extend(rows.filter(|r| r.d > last + 5.));
        }
        Four(out)
    };
    let row = read(&c.shape.peek(table).0, d)?;
    if c.line.code == "K1" {
        let own = [INCHEON_FAST[0], INCHEON_FAST[1], INCHEON_UP];
        return Some(std::array::from_fn(|i| on_centre(c, d, own[i], row[i])));
    }
    // 수원에서는 네 선로의 안쪽 둘이 본선이 아니라 승강장의 3번과 8번이다. 남쪽의 건넘선은 역에서 760 m에 있다.
    let past = sought(c).suwon.map_or(f64::INFINITY, |s| d - s);
    let away = js::abs(past);
    // 본선에서 3번으로 가는 선로를 지도는 15 m 만에 6 m를 비껴 뒤로 이어 놓아, 그 점을 따른 중심선은 반지름 52 m로 두 번
    // 꺾인다. 이 길을 지나는 열차는 없다. 거기서는 완만한 표를 쓴다.
    let bent = smoothstep(-640., -540., past) * (1. - smoothstep(-290., -205., past));
    let own = [MAIN[0], MAIN[1], LOCAL_UP];
    let w = smoothstep(800., 900., away);
    let out = std::array::from_fn(|i| {
        let main = on_centre(c, d, own[i], row[i]);
        let own = |i: usize| mix(on_centre(c, d, SUWON_FAST[i], row[i]), row[i], if i == 0 { bent } else { 0. });
        if i < 2 && w < 1. { mix(from_the_main(past, i, main, own(i)), main, w) } else { main }
    });
    Some(if c.nearest(d).stop.code == "P169" { together(out) } else { out })
}
/// 지도에서 한 선로를 함께 쓰는 곳에서는 두 자리를 꼭 같게 한다. 상행은 중심선에서, 대피선은 표에서 읽으므로 그대로 두면 몇 cm
/// 어긋나 레일이 두 벌로 보인다. 그보다 떨어진 분기기의 굽이는 그대로다.
fn together([down, inner, up]: [f64; 3]) -> [f64; 3] {
    let onto = |x: f64, road: f64| road + (x - road) * smoothstep(0.03, 0.15, js::abs(x - road));
    let down = onto(down, up);
    [down, onto(onto(inner, down), up), up]
}
/// 네 선로 역의 승강장 옆에서 `four`의 값. 승강장이 곧으므로 앞뒤 100 m의 가운데 값 하나로
/// 둔다. 역 모형은 두 섬의 너비가 같아서 두 쪽의 평균을 쓴다. 급행이 역 앞뒤에서 휘는
/// 것은 이 값과 역 밖의 값의 차이뿐이다.
fn hall(c: &Course, d: f64) -> Option<[f64; 3]> {
    struct Halls(Vec<Option<[f64; 3]>>);
    let middle = |mut v: Vec<f64>| {
        js::sort_by(&mut v, |a, b| a - b);
        v[v.len() / 2]
    };
    let make = |st: &Platform| {
        // 구일은 guil.rs가, 금정은 4호선과 함께 쓰는 승강장이 정한다.
        let own = matches!(st.stop.code.as_str(), "142" | "P149") || third(st).is_some();
        if own || !joined(c, st.d - 1.) || !joined(c, st.d + 1.) {
            return None;
        }
        let near: Vec<[f64; 3]> = js::through(-100., 100., 10.).map(|t| four(c, st.d + t)).collect::<Option<_>>()?;
        let at = |of: fn(&[f64; 3]) -> f64| middle(near.iter().map(of).collect());
        let island = (at(|r| r[0]) + at(|r| r[2] - r[1])) / 2.;
        let mains = at(|r| r[1] - r[0]);
        Some([island, island + mains, 2. * island + mains])
    };
    c.shape.peek(|| Halls(c.stations.iter().map(make).collect())).0[c.nearest(d).index]
}
/// 금천구청 남쪽에서 광명셔틀의 선로가 본선 사이를 비스듬히 지나는 구간. 역에서 잰 거리와 배치의 자리다. 자료(rail-map.json)의
/// 선로를 기준 선형에서 쟀다. 첫 줄은 완행의 하행을 떠난 하행 선로, 다음 두 줄은 경부 본선을 떠난 하행과 상행 선로다.
const SHUTTLE_BETWEEN: [&[Pair]; 3] = [
    &[[180., 2.32], [190., 2.81], [200., 3.32], [210., 3.85], [220., 4.39], [230., 4.92], [240., 5.45], [250., 5.95], [260., 6.44]],
    &[[496., 6.68], [506., 6.55], [516., 6.54], [526., 6.75], [536., 7.03], [546., 7.32]],
    &[[496., 12.09], [506., 11.96], [516., 11.88], [526., 11.87], [536., 11.92], [546., 12.04]],
];
/// 네 선로 역의 둘레와 용산~구로의 구내에서 선로마다 `[배치의 자리, 제 중심선의 자리]`. 배치는 역 모형과 구내 모형이 정하는
/// 값이고, 땅에 놓을 때 이 표로 중심선에 옮긴다(warp.rs). 그래서 승강장 앞뒤에서 급행만 S자로 비키지 않고 두 쪽이
/// 지도처럼 벌어진다.
pub fn own_places(c: &Course, d: f64) -> Option<Vec<[f64; 2]>> {
    if !reference(c) {
        return None;
    }
    let trunk = c.line.code == "K1";
    if trunk && let Some(yard) = yard_places(c, d) {
        return Some(yard);
    }
    if !trunk && c.line.code != "K1S" {
        return None;
    }
    if c.nearest(d).stop.code == "P157" {
        return byeongjeom_places(c, d);
    }
    if trunk && past_guro(c, d) < 0. {
        return gyeongwon_places(c, d);
    }
    // 수원에서는 급행이 서는 두 선로 사이에 본선과 저상 승강장의 선로가 더 있다. 이미 지도에서 잰 자리다.
    let yard = suwon_yard(c, d);
    // 7번의 배치의 자리와 땅의 자리. 줄기 옆을 달리는 열차에서는 배치의 자리 그대로 둔다.
    let seventh = yard.map(|[.., at]| [at, suwon_rows(c, d).filter(|_| beside_view(c, d).is_none()).map_or(at, |row| row[3])]);
    let yard = yard.into_iter().flat_map(|[p, down, up, _]| [[p; 2], [down, on_centre(c, d, MAIN[0], down)], [up, on_centre(c, d, MAIN[1], up)]]);
    let yard = yard.chain(seventh);
    let laid = laid_beside(c, d);
    let i = js::round((d + MARGIN) / STEP) as usize;
    let by = c.memo.peek(|| Shifts(shifts(c))).0.get(i).copied().unwrap_or_default();
    // 옆 선로가 완행에 합쳐지는 곳에서는 그 완행과 함께 옮긴다.
    let gap = laid[2];
    let [near, far] = [js::abs(laid[0]), js::abs(laid[1] - gap)];
    // 구일의 급행은 합쳐지지 않고 완행 밑을 비껴 지나므로 저마다 옮긴다.
    let least = if trunk && c.nearest(d).stop.code == "142" { 1. } else { 2.5 };
    let part = |far: f64| smoothstep(0.5, least, far);
    // 두 선로만 있는 천안~신창에서는 역의 대피선이다.
    let loops = if trunk { [None; 2] } else { super::pairs::loops(c, d) };
    let other = [[gap, gap + by[2]], [0.; 2]];
    let settled = if trunk { None } else { settled(c, d) };
    let beside = |side: usize, by: f64, main: [f64; 2]| {
        if let Some([_, rest]) = settled {
            return main[1] + rest[side];
        }
        loops[side].map_or(by, |own| super::pairs::aside_early(laid[side], main, Some(super::pairs::clear(own, laid[side], other[side]))))
    };
    // 수원의 승강장 끝에서는 배치의 8번이 7번에 가까워, `Warp`가 8번을 7번과 조금 함께 옮겨 제 중심선에서 0.09 m 벗어났다.
    // 그 몫만큼 더 옮겨 둔다.
    let seventh = seventh.filter(|[at, _]| laid[1] > *at);
    let whole = |by: f64| {
        let share = seventh.map_or(1., |[at, to]| own_share(laid[1] - at, laid[1] + by - to));
        // 두 선로가 한 선로로 모이는 데서는 함께 옮기는 것이 맞다.
        by / mix(1., share, smoothstep(0.5, 0.8, share))
    };
    let inner = [
        (near, laid[0], beside(0, by[0] * part(near), [0.; 2])),
        (far, laid[1], whole(beside(1, mix(by[2], by[1], part(far)), [gap, by[2]]))),
    ];
    let inner = inner.into_iter().filter(|(away, ..)| *away > 0.5).map(|(_, x, by)| [x, x + by]);
    let up = (gap > 0.5).then_some([gap, gap + by[2]]);
    let mut roads: Vec<[f64; 2]> = std::iter::once([0.; 2]).chain(inner).chain(up).chain(yard).collect();
    // 두정에서는 안쪽의 두 선로가 본선이라 상행 쪽 대피선이 여기에 없고, 상행과 본선이 옮겨 가는 사이의 비탈에 놓여 궤간이 1.24 m까지
    // 좁아졌다. 가운데는 놓이던 자리에 두고 두 레일을 함께 옮긴다. 하행 쪽 대피선의 둘레는 옮기지 않는다.
    if c.nearest(d).stop.code == "P168" && passing_mains(c, d).is_some() {
        let far = far_siding_at(c, d);
        if js::abs(far - gap) > 0.5 {
            let to = Warp::new(&mut roads.clone()).onto(far);
            roads.push([far, far + super::pairs::aside(far, [gap, by[2]], Some(to))]);
        }
    }
    // 금천구청 남쪽에서 광명셔틀의 선로는 저마다 다르게 옮기는 두 선로 사이에 있어, 두 레일이 따로 옮겨져 궤간이 0.04 m까지 좁아졌다.
    // 여기서도 가운데는 놓이던 자리에 두고 두 레일을 함께 옮긴다.
    let st = c.nearest(d);
    if st.stop.code == "P144" && beside_view(c, d).is_none() {
        let past = (d - st.d) * c.dir;
        let before = Warp::new(&mut roads.clone());
        let here = SHUTTLE_BETWEEN.iter().filter(|t| (t[0][0]..=t[t.len() - 1][0]).contains(&past));
        roads.extend(here.map(|t| along_table(t, past)).map(|x| [x, before.onto(x)]));
    }
    Some(roads)
}
/// 네 선로 구간에서 배치가 놓는 가운데 하행, 가운데 상행, 완행 상행.
pub fn laid_beside(c: &Course, d: f64) -> [f64; 3] {
    let inner = if c.line.code == "K1" { fast(c, d) } else { south_mains(c, d).or_else(|| passing_mains(c, d)).unwrap_or_else(|| [siding_at(c, d), far_siding_at(c, d)]) };
    [inner[0], inner[1], gap_at(c, d)]
}
/// 표본마다 그 세 선로를 제 중심선까지 옮길 거리.
struct Shifts(Vec<[f64; 3]>);
/// 역의 배치에서 선로마다 따로 잰다. 견줄 중심선이 없는 곳과, 배치와 지도가 다른 선로를 가리키는 곳은 비우고, 그 앞뒤에서
/// 천천히 옮긴다. 한 선로가 비었다고 다른 선로까지 비우거나 역 가운데에서 끊으면 선로가 꺾인다.
fn shifts(c: &Course) -> Vec<[f64; 3]> {
    /// 배치와 이보다 멀면 다른 선로를 가리키는 것이다. 상행의 바깥에는 헷갈릴 선로가 없고, 아산의 승강장 끝에서는 지도의
    /// 상행이 7.4 m 안쪽에 있다.
    const FAR: [f64; 3] = [6., 6., 8.];
    /// 비어 있는 곳에서 이만큼 떨어지면 온전히 옮긴다.
    const EASE: f64 = 120.;
    let trunk = c.line.code == "K1";
    let raw = |i: usize| -> [Option<f64>; 3] {
        let d = i as f64 * STEP - MARGIN;
        if d < 0. || d > c.length || trunk && past_guro(c, d) < YARD + FAN || c.nearest(d).stop.code == "P157" {
            return [None; 3];
        }
        let laid = laid_beside(c, d);
        let Some(own) = four(c, d) else {
            // 두 선로만 있는 직산 남쪽에서는 상행만 옮긴다. 거기까지의 자료에는 네 선로가 있다.
            let up = Some(on_centre(c, d, LOCAL_UP, laid[2])).filter(|_| !trunk && laid[2] > 0.5);
            return [None, None, up.map(|up| up - laid[2]).filter(|by| js::abs(*by) < FAR[2])];
        };
        std::array::from_fn(|k| Some(own[k] - laid[k]).filter(|by| js::abs(*by) < FAR[k]))
    };
    let rows: Vec<[Option<f64>; 3]> = crate::spread::map(c.samples(), raw);
    let mut out = vec![[0.; 3]; rows.len()];
    for k in 0..3 {
        let by = super::pairs::eased(&rows.iter().map(|r| r[k]).collect::<Vec<_>>(), [0., EASE]);
        out.iter_mut().zip(by).for_each(|(row, by)| row[k] = by);
    }
    out
}
/// 경원선의 두 선로와 역의 옆 선로. 옆 선로도 제 중심선에 놓고, 중심선이 없으면 그쪽 본선과 함께 옮긴다.
fn gyeongwon_places(c: &Course, d: f64) -> Option<Vec<[f64; 2]>> {
    let gap = gap_at(c, d);
    let up = on_centre(c, d, GYEONGWON_UP, gap);
    let apart = |x: &f64| js::abs(*x) > 0.5 && js::abs(*x - gap) > 0.5;
    let siding = Some(siding_at(c, d)).filter(apart);
    // 셋째 선로가 하나뿐인 역에서 반대쪽 값은 그것을 거울에 비춘 것이고, 거기에 선로는 없다.
    let far = Some(far_siding_at(c, d)).filter(apart).filter(|x| siding.is_none_or(|s| *x > s + 0.5) && third(c.nearest(d)).is_none());
    if up == gap && siding.is_none() && far.is_none() {
        return None;
    }
    let loops = super::pairs::loops(c, d);
    let other = [[gap, up], [0.; 2]];
    let beside = |x: f64, main: [f64; 2], side: usize| [x, x + super::pairs::aside(x, main, loops[side].map(|own| super::pairs::clear(own, x, other[side])))];
    let own = [Some([0.; 2]), Some([gap, up]), siding.map(|x| beside(x, [0.; 2], 0)), far.map(|x| beside(x, [gap, up - gap], 1))];
    Some(own.into_iter().flatten().collect())
}
/// 병점의 다섯 선로. 줄기는 완행이 서는 1번이고, 급행이 서는 2번이 경부2선의 하행 본선이다.
fn byeongjeom_places(c: &Course, d: f64) -> Option<Vec<[f64; 2]>> {
    const EASE: f64 = 60.;
    let t = d - c.nearest(d).d;
    let [from, to] = BYEONGJEOM_ROAD;
    let w = smoothstep(0., EASE, js::min(t - from, to - t));
    if w == 0. {
        return None;
    }
    let second = Some(siding_at(c, d)).filter(|x| *x > 0.).map(|x| (LOCAL_DOWN, x));
    let mains = passing_mains(c, d).into_iter().flat_map(|[down, up]| [(MAIN[0], down), (MAIN[1], up)]);
    let laid = std::iter::once((LOCAL_UP, gap_at(c, d))).chain(second).chain(mains);
    Some(std::iter::once([0.; 2]).chain(laid.map(|(road, x)| [x, mix(x, on_centre(c, d, road, x), w)])).collect())
}
/// 병점의 1번이 경부2선 하행에서 갈라지기 전부터 다시 만난 뒤까지. 역에서 하행으로 잰 거리다.
const BYEONGJEOM_ROAD: Pair = [-600., 330.];
/// 남영의 북쪽에서 구로 구내의 끝까지. 급행과 본선, 완행의 상행이다.
fn yard_places(c: &Course, d: f64) -> Option<Vec<[f64; 2]>> {
    const EASE: f64 = 100.;
    /// 구내 모형이 지도에서 가장 멀리 벗어난 곳은 노량진 남쪽의 8 m다.
    const FAR: f64 = 12.;
    /// 신길 앞에서 본선을 목록에 들이는 길이. 추정. 배치의 자리가 1.4 m쯤 달라지는 것을 여기에 나눈다.
    const JOIN: f64 = 40.;
    let namyeong = c.stations.iter().find(|s| s.stop.code == "134")?.d;
    // 남영의 배치는 간격이 한결같아, 그대로 두면 상행이 승강장 북쪽 끝에서 지도보다 0.56 m 본선 쪽에 놓인다. 표가 시작하는 자리는 지도의
    // 간격과 0.1 m 안에서 같으므로 거기서부터 옮긴다.
    let from = namyeong + NAMYEONG_UP[0][0];
    let (near, end) = (smoothstep(0., EASE, d - from), yard_end(c));
    // 경인선의 선로는 구내의 배치가 끝난 뒤 그 표로 옮겨 갈 때까지다. 거기서부터 배치가 곧 중심선이다.
    if near == 0. || d >= end + FAN {
        return None;
    }
    let w = near * smoothstep(0., EASE, end - d);
    // 경인선의 급행과 완행 상행은 구로 앞에서 경부선의 선로를 떠난다. 그 앞에서는 같은 선로라 경부선의 중심선에 둔다.
    let apart = smoothstep(-560., -460., past_guro(c, d));
    let ([a, b], [e, f]) = (fast(c, d), main_line(c, d));
    // 높이가 다른 본선은 완행 밑을 비스듬히 지나므로 함께 옮기지 않는다. 그 자리는 `beside`가 맞춘다.
    // 경계의 앞뒤 표본에서는 두 쪽이 같은 자리를 주도록 조금 더 적는다.
    // 신길에서는 본선이 아직 옆에 나란하고, 급행을 옮긴 몫이 그 배치의 자리를 민다. 한 표본에서 들이면 그 자리가 1.4 m 튀고, 줄기와
    // 표본이 어긋난 신창 방면에서는 열차가 제 레일에서 0.3 m 가까이 벗어난다. 그래서 조금씩 들인다.
    let listed = below_ends(c).filter(|[from, _]| d - 2. * STEP > *from).map_or(1., |[_, to]| {
        let end = to - 2. * STEP;
        smoothstep(end - JOIN, end, d)
    });
    let mains = if listed == 0. { [None; 2] } else { [Some((MAIN[0], e)), Some((MAIN[1], f))] };
    // 구로 앞에서 경인선 완행이 서쪽으로 갈라진다. 경부2선은 신창 방면의 두 선로다.
    let [down, up] = south(c, d);
    let laid = [(LOCAL_DOWN, down), (LOCAL_UP, up)].into_iter().chain(mains.into_iter().flatten());
    let laid = laid.filter(|(road, x)| *road != LOCAL_DOWN || *x != 0.);
    let own = laid.map(|(road, x)| [x, mix(x, on_centre(c, d, road, x), w)]);
    // 겹쳐 있던 선로가 갈라질 때 안쪽에 남는 것을 먼저 적는다(warp.rs).
    let gap = gap_at(c, d);
    let incheon = [(FAST[0], INCHEON_FAST[0], a), (FAST[1], INCHEON_FAST[1], b), (LOCAL_UP, INCHEON_UP, gap)];
    // 용산의 북쪽에는 급행 선로가 따로 없다. 그 배치는 완행과 같은 자리라, 적으면 완행이 옮겨 가지 못한다.
    let incheon = incheon.into_iter().filter(|&(from, _, x)| from == LOCAL_UP || js::abs(x) > 0.01 && js::abs(x - gap) > 0.01);
    let incheon = incheon.map(|(from, road, x)| [x, mix(x, mix(if apart < 1. { on_centre(c, d, from, x) } else { x }, on_centre(c, d, road, x), apart), near)]);
    // 경부3선의 상행은 구로의 6번으로 들어간다.
    let sixth = guro_layout(c, js::min(d, end)).filter(|_| past_guro(c, d) > -460.).map(|g| g.positions[6]).map(|x| [x, mix(x, on_centre(c, d, FAST[1], x), w)]);
    let mut roads: Vec<[f64; 2]> = std::iter::once([0.; 2]).chain(incheon.into_iter().chain(own).chain(sixth).filter(|[a, b]| js::abs(a - b) < FAR)).collect();
    if listed > 0. && listed < 1. {
        // 목록에 없을 때의 배치의 자리에서 시작한다. 땅의 자리는 내내 중심선이다.
        let main = |road: &[f64; 2]| road[0] == e || road[0] == f;
        let mut others: Vec<[f64; 2]> = roads.iter().copied().filter(|road| !main(road)).collect();
        let without = Warp::new(&mut others);
        for road in roads.iter_mut().filter(|road| main(road)) {
            road[0] = mix(without.flat(road[1]), road[0], listed);
        }
    }
    Some(roads)
}
/// 구로의 구내를 나온 신창 방면 완행이 줄기에서 제 선형으로 옮겨 가는 동안의 상행. 줄기의 간격과 제 표를 섞지 않고 중심선에서 잰다.
pub fn past_the_yard(c: &Course, d: f64, gap: f64) -> Option<f64> {
    let t = past_guro(c, d) - YARD;
    (c.line.code == "K1S" && reference(c) && t > 0. && t < TAPER).then(|| mix(gap, on_centre(c, d, LOCAL_UP, gap), smoothstep(0., OFF_YARD, t)))
}
/// 신창 방면 완행이 구로의 구내 배치를 나와 줄기를 떠나기까지의 길이.
const OFF_YARD: f64 = 40.;
/// 줄기를 떠난 자리에서는 배치의 간격이 한 번에 제 표의 값으로 바뀌고, 땅으로 옮기는 몫(warp.rs)은 표본 사이에서 천천히 바뀌어
/// 그 자리의 상행만 0.8 m 튀었다. 중심선의 값에서 이어 받아 100 m에 걸쳐 제 표로 옮긴다. 땅 위의 자리는 그대로 중심선이다.
fn after_the_yard(c: &Course, d: f64, own: f64) -> f64 {
    const RAMP: f64 = 100.;
    let t = past_guro(c, d) - YARD - OFF_YARD;
    if c.line.code != "K1S" || !(0. ..RAMP).contains(&t) {
        return own;
    }
    mix(on_centre(c, d, LOCAL_UP, own), own, smoothstep(0., RAMP, t))
}
/// 경부 본선이 완행과 다른 높이로 지나는 노량진~신길.
fn mains_below(c: &Course, d: f64) -> bool {
    below_ends(c).is_some_and(|[from, to]| d > from && d < to)
}
/// 그 구간의 두 끝.
fn below_ends(c: &Course) -> Option<Pair> {
    let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).map(|s| s.d);
    Some([at("136")? + 460., at("138")?])
}
/// 여기의 경부 본선이 땅으로 옮기는 목록(`yard_places`)에 없는가. 목록에 있는 선로는 두 레일이 함께 옮겨지지만, 없는 선로는
/// 옆의 급행과 승강장을 옮긴 몫 때문에 두 레일의 사이가 달라진다.
pub fn mains_unlisted(c: &Course, d: f64) -> bool {
    if let Some(lane) = &c.track.lane {
        return mains_unlisted(&lane.course, lane.reference(d));
    }
    if let Some((trunk, at, _)) = beside_view(c, d) {
        return mains_unlisted(trunk, at);
    }
    c.line.code == "K1" && reference(c) && mains_below(c, d)
}
/// 구일의 구로 쪽. 급행 하행이 고가의 완행 하행 밑을 비껴 지나, 승강장 끝에서 벌써 1 m까지 다가간다.
pub fn crosses(c: &Course, d: f64) -> bool {
    let st = c.nearest(d);
    reference(c) && c.line.code == "K1" && st.stop.code == "142" && d < st.d
}
/// `a`에서 `z`까지의 토막이 수원에서 8번의 배치가 7번에 가까운 데에 걸치는가. 레일은 제 선로를 따르지만(`beside_eighth`) 침목 끝
/// 밖의 자갈은 7번 쪽 비탈에 놓여, 땅에서 4~4.6 m 떨어진 7번의 침목 위까지 끌려가 0.1 m 솟았다.
pub fn crowded(c: &Course, a: f64, z: f64) -> bool {
    /// 역에서 하행으로 잰다. 이 밖에서는 자갈의 끝(2.04 m)도 제자리에서 0.12 m 안에 있다.
    const REACH: Pair = [-165., 70.];
    let st = c.nearest((a + z) / 2.);
    let [p, q] = [a, z].map(|d| (d - st.d) * c.dir);
    c.line.code.starts_with("K1") && st.stop.code == "P155" && js::min(p, q) < REACH[1] && js::max(p, q) > REACH[0]
}
/// 역의 배치는 승강장의 것이므로 곧게 두고, 승강장을 벗어나면서 OSM의 간격으로 옮겨 간다.
/// 0이면 역의 배치, 1이면 OSM이다.
fn open(c: &Course, d: f64) -> f64 {
    let st = c.nearest(d);
    let out = js::abs(d - st.d) - platform_reach(c, st, d - st.d);
    smoothstep(0., 70., out)
}
/// 줄기의 하행 선형만 고친다. 반대 방향은 그 차선이다.
pub fn reference(c: &Course) -> bool {
    c.dir > 0. && c.track.lane.is_none() && c.track.rise.is_some()
}
/// 이 자리의 양쪽 역이 네 선로로 이어지는가. 아니면 옆 선로는 역 밖의 분기기에서 끝난다.
fn joined(c: &Course, d: f64) -> bool {
    let st = c.nearest(d);
    let next = if d > st.d { c.stations.get(st.index + 1) } else { st.index.checked_sub(1).map(|i| &c.stations[i]) };
    // 가산디지털단지의 구로 쪽과 금정, 병점의 이웃은 `open_roads`의 본선에 이어진다.
    let on = matches!((st.stop.code.as_str(), d > st.d), ("P142" | "P150" | "P158", false) | ("P148" | "P156" | "P167", true));
    let table = match &*st.stop.code {
        "160" => d > st.d,
        code => split(code).is_some(),
    };
    table && four(c, d).is_some() || st.parallel && (on || next.is_none_or(|n| n.parallel && n.siding.is_some()))
}
/// 표의 점을 부드럽게 잇는다. 두 끝 밖은 끝의 값이다.
pub fn along_table(table: &[Pair], t: f64) -> f64 {
    let n = table.len();
    let i = table.partition_point(|p| p[0] <= t);
    if i == 0 || i == n {
        return table[i.min(n - 1)][1];
    }
    let slope = |k: usize| {
        // 두 끝에서는 완행 선로에 닿고, 값이 같은 두 점 사이는 곧다.
        if k == 0 || k == n - 1 || table[k][1] == table[k - 1][1] || table[k][1] == table[k + 1][1] { 0. } else { (table[k + 1][1] - table[k - 1][1]) / (table[k + 1][0] - table[k - 1][0]) }
    };
    let ([a, p], [b, q]) = (table[i - 1], table[i]);
    let (run, u) = (b - a, (t - a) / (b - a));
    let (u2, u3) = (u * u, u * u * u);
    p * (2. * u3 - 3. * u2 + 1.) + slope(i - 1) * run * (u3 - 2. * u2 + u) + q * (3. * u2 - 2. * u3) + slope(i) * run * (u3 - u2)
}
/// 셋째 선로가 하행 승강장에만 있는 역. OSM에서 잰 셋째 선로와 상행까지의 거리.
/// 의정부 2번, 광운대 2번, 병점 2번(급행) 앞의 선로다.
fn third(st: &Platform) -> Option<Pair> {
    if st.siding.as_deref() != Some("beside") {
        return None;
    }
    match st.stop.code.as_str() {
        "110" => Some([12.8, 16.9]),
        "119" => Some([9.8, 14.8]),
        "P157" => Some([9.4, 25.2]),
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
/// 두 선로만 있는 지상 구간의 간격은 상행 자료에서 잰다(seoul/lanes.rs의 `spreads`). 용산부터
/// 구로까지는 구내 모형이, 인천은 종점의 모형이 정한다.
fn two_roads(c: &Course, d: f64, own: f64) -> f64 {
    let north = past_yongsan(c, d);
    let yard = north.filter(|s| (NORTH_YARD[1]..NORTH_YARD_GAP[NORTH_YARD_GAP.len() - 1][0]).contains(s)).map_or(own, |s| along_table(&NORTH_YARD_GAP, s));
    let yards = match north {
        Some(past) => smoothstep(NORTH_YARD[1], NORTH_YARD[1] + 100., past),
        None => 1. - smoothstep(YARD, YARD + FAN, past_guro(c, d)),
    };
    if yards == 1. {
        return yard;
    }
    let mapped = mapped_spread(c, d, own);
    mix(if c.line.code == "K1" { on_centre(c, d, INCHEON_UP, mapped) } else { mapped }, yard, yards)
}
/// 금천구청의 남쪽 1.5 km. 광명셔틀이 갈라지는 곳이라 네 선로를 지도(rail-map.json)의 점으로 놓는다.
pub fn to_seoksu(names: &[&str], forward: &mut Legs) {
    let Some(i) = names.iter().position(|n| *n == "금천구청").filter(|&i| i < forward.len()) else { return };
    let st = forward[i][0];
    let far = |p: &[f64; 3]| (p[0] - st[0]).hypot(p[1] - st[1]);
    let points = road_points("gyeongbu-local-down").iter().filter(|p| p[1] > st[1] && far(p) > 75.);
    let road: Vec<XY> = points.map(|p| [p[0], p[1]]).collect();
    super::roads::along(&mut forward[i], &road);
}
/// 하행 완행과 본선 하행, 본선의 두 선로가 4 m보다 가까운 곳을 벌린다. OSM은 금천구청 남쪽에서 3 m로 적지만
/// 나란히 달리는 차의 폭이 3.1 m라 실제로는 그럴 수 없다. 꺾이지 않게 둥글게 넘어간다.
/// 광명셔틀은 간격이 4.14 m인 자리에서 본선 하행을 달리므로, 거기는 2 cm 안에서 지도의 자리에 둔다.
fn apart([a, b, up]: [f64; 3]) -> [f64; 3] {
    let least = |x: f64| (x + LEAST + js::hypot(&[x - LEAST, 0.15])) / 2.;
    let (middle, half) = ((a + b) / 2., least(b - a) / 2.);
    [least(middle - half), middle + half, up]
}
const LEAST: f64 = 4.;
/// 그 구간에서 하행 완행부터 나머지 세 선로까지의 거리와, 그 값을 얼마나 쓰는지.
fn past_geumcheon(c: &Course, d: f64) -> Option<([f64; 3], f64, f64)> {
    if c.line.code != "K1S" {
        return None;
    }
    let st = sought(c).geumcheon?;
    let [a, z] = GYEONGBU_ENDS;
    let x = apart(beside_line_one(c, d - st, d)?);
    Some((x, st + a, 1. - smoothstep(z - 120., z - 20., d - st)))
}
/// 승강장을 떠난 60 m에서 역의 간격을 지도의 간격으로 옮긴다.
fn on_the_map(c: &Course, d: f64, k: usize, own: f64) -> f64 {
    let Some((x, gate, w)) = past_geumcheon(c, d) else { return own };
    let there = mix(own, x[k], smoothstep(0., 60., d - gate));
    if w == 1. { there } else { mix(own, there, w) }
}
/// 반대 선로까지의 거리. `own`은 역의 폭과 표준 간격으로 정한 값이다.
pub fn fit_gap(c: &Course, d: f64, own: f64) -> f64 {
    // 서울역(지상)에서 남영까지의 서울 급행. 건넘선의 남쪽은 줄기의 두 본선이다.
    if from_seoul(c) && sought(c).namyeong.is_some_and(|s| d < s) {
        const MAINS: f64 = 4.;
        return merged(c, d, MAINS).unwrap_or(MAINS);
    }
    let spread = gap_of_table(c, d, own);
    if reference(c) { up_on_the_map(c, d, after_the_yard(c, d, spread)) } else { spread }
}
/// 상행 완행은 광명셔틀이 제 선로로 옮겨 가는 자리(GATE)에서 이미 지도 위에 있어야 두 노선의 레일이 같다.
/// 역의 간격과 7 cm쯤 다르므로 승강장 끝에서 그 자리까지 옮긴다.
fn up_on_the_map(c: &Course, d: f64, own: f64) -> f64 {
    const RAMP: f64 = 12.;
    if c.line.code != "K1S" {
        return own;
    }
    let Some(st) = sought(c).geumcheon else { return own };
    let gate = st + GYEONGBU_ENDS[0];
    if d <= gate - RAMP {
        return own;
    }
    let Some((x, _, w)) = past_geumcheon(c, js::max(d, gate)) else { return own };
    mix(own, x[2], w * smoothstep(-RAMP, 0., d - gate))
}
/// 구로의 구내 배치가 끝난 뒤에는 역의 간격으로 돌아가지 않고 그 끝에서 갈림의 간격으로 잇는다. 배치는 그 자리에서만 셈한다.
fn past_the_layout(c: &Course, d: f64, own: f64) -> f64 {
    if c.line.code != "K1" || c.nearest(d).stop.code != "141" || d <= yard_end(c) {
        return own;
    }
    guro_layout(c, js::min(d, yard_end(c))).map_or(own, |g| g.gap)
}
fn gap_of_table(c: &Course, d: f64, own: f64) -> f64 {
    if !reference(c) || d < -MARGIN {
        return own;
    }
    if let Some(gap) = seodongtan_gap(c, d, own) {
        return gap;
    }
    // 네 선로가 모인 뒤에는 역의 간격이 아니다.
    let own = at_guil(c, d, 3).or_else(|| hall(c, d).filter(|_| joined(c, d)).map(|h| h[2])).unwrap_or(own);
    let own = past_the_layout(c, d, own);
    // `own`은 표준 간격에 셋째 선로의 거리를 더한 값이다.
    let own = third(c.nearest(d)).map_or(own, |[siding, up]| {
        let x = siding_at(c, d);
        own + (up - siding - (own - x)) * x / siding
    });
    let st = c.nearest(d);
    let two = || {
        let beyond = two_roads(c, d, own);
        past_split(c, d).map_or(beyond, |(up, far)| mix(up, beyond, smoothstep(0., 60., far)))
    };
    let out = four(c, d).map_or_else(two, |[_, _, up]| mix(own, up, open(c, d)));
    if let Some(table) = up_table(&st.stop.code) {
        let (t, [from, to]) = ((d - st.d) * c.dir, [table[0][0], table[table.len() - 1][0]]);
        // 0으로 끝나는 표는 단선에 닿는 분기기에서 끝나므로 다른 값과 섞지 않는다.
        let end = |value: f64, far: f64| if value == 0. { f64::from(u8::from(far >= 0.)) } else { smoothstep(0., 40., far) };
        let inside = end(table[0][1], t - from) * end(table[table.len() - 1][1], to - t);
        let near = mix(out, along_table(table, t), inside);
        // 세류에서 병점으로 들 때는 네 선로의 자료(line1-spread.txt)가 역까지 있다. 승강장을 벗어나면 그 값으로 옮긴다.
        let measured = st.stop.code == "P157" && t < 0. && four(c, d).is_some();
        return if measured { mix(near, out, open(c, d)) } else { near };
    }
    // 본선의 두 선로는 4~6 m로 나란하다. 표는 완행의 것이다.
    let past = past_guro(c, d);
    if c.line.code != "K1S" || guro_player(c) != 2. || past < GURO_UP[0][0] || past > GURO_UP[GURO_UP.len() - 1][0] {
        return out;
    }
    mix(along_table(&GURO_UP, past), out, smoothstep(1122., 1182., past))
}
/// 네 선로로 갈라지는 역의 표(`split`)가 끝난 뒤의 상행 간격과 끝에서 떨어진 거리. 표 안의 상행은 `four`가 중심선에 옮긴 값이므로
/// 여기서도 옮긴다. 표의 끝값을 그대로 쓰면 아산 +504 m에서 상행이 한 번에 0.14 m 튀어 그 자리의 레일이 끊겼다.
fn past_split(c: &Course, d: f64) -> Option<(f64, f64)> {
    let st = c.nearest(d);
    let table = split(&st.stop.code).filter(|_| matches!(c.line.code.as_str(), "K1" | "K1S"))?;
    let (t, first, last) = ((d - st.d) * c.dir, table[0], table[table.len() - 1]);
    let up = |end: f64| on_centre(c, d, if c.line.code == "K1" { INCHEON_UP } else { LOCAL_UP }, end);
    if t >= last[0] {
        Some((up(last[3]), t - last[0]))
    } else if t < first[0] && first[1] == 0. {
        Some((up(first[3]), first[0] - t))
    } else {
        None
    }
}
/// 구로 남쪽의 갈림에서 경부 완행 하행부터 상행까지(OSM 335690423, 311725639, 783570015). 두 고가가 682 m에서
/// 6 m까지 다가섰다가 다시 벌어진다.
const GURO_UP: [Pair; 39] = [
    [142., 15.], [162., 15.6], [182., 16.1], [202., 16.5], [222., 16.7], [242., 16.9], [262., 16.9], [282., 16.5], [302., 15.9],
    [322., 15.4], [342., 15.], [362., 15.], [382., 14.6], [402., 13.7], [442., 13.], [482., 12.7], [522., 12.1], [542., 11.1],
    [562., 9.8], [582., 9.], [602., 8.5], [622., 7.8], [642., 7.2], [662., 6.6], [682., 6.2], [702., 6.2], [722., 6.6], [742., 7.2],
    [782., 9.], [822., 11.], [862., 12.6], [902., 13.2], [922., 14.1], [942., 15.9], [982., 19.3], [1022., 21.8], [1062., 22.8],
    [1102., 23.2], [1182., 23.2],
];
/// 네 선로 구간의 안쪽 하행까지의 거리.
pub fn fit_siding(c: &Course, d: f64, own: f64) -> f64 {
    let spread = siding_of_table(c, d, own);
    if reference(c) { on_the_map(c, d, 0, spread) } else { spread }
}
fn siding_of_table(c: &Course, d: f64, own: f64) -> f64 {
    if own == 0. && !meets_mains(c, d) || !reference(c) {
        return own;
    }
    if let Some(x) = refuge(c, d, false) {
        return settled(c, d).map_or(0., |[by, _]| by[0]) - x;
    }
    let st = c.nearest(d);
    let table: Option<&[Pair]> = match st.stop.code.as_str() {
        "110" => Some(&UIJEONGBU),
        "119" => Some(&GWANGUN),
        "P157" => Some(&BYEONGJEOM),
        _ => None,
    };
    if let Some(table) = table {
        return along_table(table, (d - st.d) * c.dir);
    }
    if let Some(third) = third_road(st, own) {
        return third;
    }
    if !joined(c, d) {
        return own;
    }
    let own = at_guil(c, d, 1).or_else(|| hall(c, d).map(|h| h[0])).unwrap_or(own);
    four(c, d).map_or(own, |[down, _, _]| mix(own, down, open(c, d)))
}

/// 네 선로 구간의 안쪽 상행까지의 거리.
pub fn fit_far(c: &Course, d: f64, own: f64) -> f64 {
    let spread = far_of_table(c, d, own);
    if reference(c) { on_the_map(c, d, 1, spread) } else { spread }
}
fn far_of_table(c: &Course, d: f64, own: f64) -> f64 {
    if let Some(x) = refuge(c, d, true).filter(|_| reference(c)) {
        return gap_at(c, d) + x + settled(c, d).map_or(0., |[by, _]| by[1]);
    }
    if !reference(c) || third(c.nearest(d)).is_some() || !joined(c, d) {
        return own;
    }
    let own = at_guil(c, d, 2).or_else(|| hall(c, d).map(|h| h[1])).unwrap_or(own);
    four(c, d).map_or(own, |[_, inner, _]| mix(own, inner, open(c, d)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::wayside::road_axes;
    use crate::seoul::network::Database;
    use crate::seoul::rail_curves::rounded;
    use std::collections::HashMap;

    /// 표는 절대 좌표이고, 나란한 두 선로는 차가 서로 닿지 않을 만큼 떨어져 있다.
    #[test]
    fn the_four_roads_keep_apart() {
        let mut parts: HashMap<&str, usize> = HashMap::new();
        for part in DATA.iter() {
            *parts.entry(part.name).or_default() += part.rows.len();
            // 구로~구일의 급행은 완행 밑을 비껴 지난다. 수원의 네 선로("S")는 남쪽 목의 분기기에서 서로 합쳐진다.
            for row in part.rows.iter().filter(|_| !matches!(part.name, "6" | "N" | "S") && (part.name, part.code) != ("K1", "141")) {
                let [_, _, a, b, up] = row[..] else { panic!("{} {}", part.name, part.code) };
                assert!(a > 3.99 && b - a > 3.99 && up - b > 3.99, "{} {}: {row:?}", part.name, part.code);
            }
        }
        assert!(parts["K1"] > 400 && parts["K1S"] > 1500 && parts["6"] > 150, "{parts:?}");
    }
    /// 구내의 배치를 먼저 셈하고 버리던 때와 값이 같다.
    #[test]
    fn the_layout_of_guro_is_asked_only_past_its_end() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for key in ["K1", "K1S"] {
            let [c, _] = db.trunk(key);
            let mut used = 0;
            for d in js::through(-300., c.length + 300., 3.) {
                let own = 4. + d * 1e-5;
                let past = c.line.code == "K1" && c.nearest(d).stop.code == "141" && d > yard_end(&c);
                let before = guro_layout(&c, js::min(d, yard_end(&c))).filter(|_| past).map_or(own, |g| g.gap);
                assert_eq!(before.to_bits(), past_the_layout(&c, d, own).to_bits(), "{key} {d}");
                used += usize::from(before != own);
            }
            assert_eq!(used > 0, key == "K1", "{key}: {used}");
        }
    }
    #[test]
    fn the_curve_passes_through_the_points() {
        let rows = [0., 50., 110., 150.].map(|d| Row { d, at: [d * 0.1 + 4.] });
        for d in [0., 25., 50., 80., 149.] {
            assert!((read(&rows, d).unwrap()[0] - d * 0.1 - 4.).abs() < 1e-9, "{d}");
        }
        assert!(read(&rows, 151.).is_none() && read(&rows, -1.).is_none());
    }
    /// 두정의 상행은 본선의 바깥으로 돌아 하행 옆으로 고르게 모인다. 10 m 사이에 방향이 몇 도씩 바뀌면 열차가 덜컹한다.
    #[test]
    fn the_up_road_goes_smoothly_round_the_mains_of_dujeong() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, _] = db.trunk("K1S");
        let st = c.stations.iter().find(|s| s.stop.code == "P168").unwrap().d;
        let bend = |t: i32| {
            // 배치의 값이 아니라 중심선에 옮긴 뒤 땅 위에서 놓이는 거리다.
            let gap = |t: i32| {
                let (p, sign) = (c.frame(st + f64::from(t)), c.layout_sign(st + f64::from(t)));
                p.onto(gap_at(&c, st + f64::from(t)) * sign) * sign
            };
            (gap(t - 5) - 2. * gap(t) + gap(t + 5)).abs()
        };
        let most = (100..1300).map(|t| (bend(t), t)).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
        assert!(most.0 < 0.2, "{} m: {:.2} m", most.1, most.0);
        // 역의 북쪽부터 상행이 하행에 돌아올 때까지 본선은 상행의 안쪽에 있고, 대피선은 본선에 닿지 않는다.
        // 배치에서는 상행의 표와 본선의 중심선이 0.4 m까지 어긋나 -390 m에서 3.7 m에 못 미치지만, 땅에서는 저마다 제 중심선에
        // 놓인다. 지도의 두 상행은 거기서 4.1 m 떨어져 있다. 열차가 달리는 땅 위의 거리로 잰다.
        let mut close = vec![];
        for t in js::through(-1500., 290., 10.) {
            let (p, sign) = (c.frame(st + t), c.layout_sign(st + t));
            let ground = |x: f64| p.onto(x * sign) * sign;
            let ([down, up], gap) = (passing_mains(&c, st + t).unwrap().map(ground), ground(gap_at(&c, st + t)));
            let [near, far] = [siding_at(&c, st + t), far_siding_at(&c, st + t)].map(ground);
            if !(down > 3.7 && up > down + 3.7 && gap > up + 3.7 && near < down - 3.3 && far > up + 3.5) {
                close.push(format!("{t} m: {near:.2} {down:.2} {up:.2} {far:.2} {gap:.2}"));
            }
        }
        assert!(close.is_empty(), "{close:#?}");
        assert!((gap_at(&c, st) - 40.7).abs() < 0.1 && (gap_at(&c, st + 700.) - 100.7).abs() < 0.1);
    }
    /// 역 모형의 상행 승강장은 역 가운데의 간격에 곧게 선다. 표의 상행이 승강장 끝보다 먼저 휘면 열차가 가장자리에 닿는다.
    /// 두정은 두 끝에서 0.35 m 들어왔다.
    #[test]
    fn the_tables_of_the_up_road_are_flat_beside_the_platforms() {
        let codes = ["100-3", "100-2", "100-1", "134", "100", "101", "116", "110", "111", "119", "120", "P157", "P157-1", "P168"];
        for code in codes {
            let table = up_table(code).unwrap();
            let far = js::through(-105., 105., 5.).map(|t| js::abs(along_table(table, t) - along_table(table, 0.))).fold(0., js::max);
            assert!(far < 0.05, "{code}: {far:.2} m");
        }
    }
    /// 네 선로로 갈라지는 역의 표가 끝나는 자리에서 상행이 튀지 않는다.
    #[test]
    fn the_up_road_runs_on_where_the_split_tables_end() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut seen = 0;
        for key in ["K1", "K1S"] {
            let [c, _] = db.trunk(key);
            for st in &c.stations {
                let Some(table) = split(&st.stop.code) else { continue };
                // 동인천의 표는 승강장 안에서 시작한다. 거기서는 역의 간격이 정한다.
                let first = table.first().filter(|r| r[1] == 0.);
                for t in first.into_iter().chain(table.last()).map(|r| r[0]) {
                    let [p, q] = [-0.01, 0.01].map(|off| gap_at(&c, st.d + t + off));
                    assert!(js::abs(p - q) < 0.01, "{key} {} {t:+} m: {p:.3} -> {q:.3}", st.stop.name);
                    seen += 1;
                }
            }
        }
        assert_eq!(seen, 5);
    }
    #[test]
    fn a_kink_becomes_the_curve_of_a_turnout() {
        // 100 m 변의 1:8 꺾임은 궤간의 1/4쯤 들어오고, 곧은 점과 촘촘한 완만한 곡선은 그대로다.
        let bend = |leg: f64, angle: f64| rounded([[-leg, 0.], [0., 0.], [leg * angle.cos(), leg * angle.sin()]]);
        let turnout = bend(100., (1f64 / 8.).atan());
        assert!((js::hypot(&turnout) - 1.435 / 4.).abs() < 0.01 && turnout[1] > 0., "{turnout:?}");
        assert_eq!(bend(100., 0.), [0., 0.]);
        assert!(js::hypot(&bend(20., 0.02)) < 0.06);
    }
    /// 줄기의 하행은 땅 위에서 제 중심선을 달린다. 중심선이 없는 곳에서는 OSM의 점마다 0.5 m 안을 지난다. 두 점 사이의
    /// 현이 아니라 점에서 재고, 꺾인 점은 `rounded`로 둥글린다.
    #[test]
    fn the_trunk_keeps_to_its_own_line() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let lines = [("gyeongwon", "down"), ("gyeongbu", "main2-down"), ("gyeongbu", "byeongjeom-1"), ("gyeongin", "local-down")].map(|(line, road)| centre(line, road));
        let mut far: Vec<String> = vec![];
        for key in ["K1", "K1S"] {
            let [c, _] = db.trunk(key);
            let open = c.track.path.windows(3).filter(|w| w[1][2] > 0. && w[1][2] < c.length && !c.tunnel(w[1][2]));
            let (mut own, mut bare) = (0, 0);
            for near in open {
                let d = near[1][2];
                let [x, z] = rounded(std::array::from_fn(|i| [near[i][0], near[i][1]]));
                let d = along(&c, [x, z], d);
                // 줄기를 타는 곳의 점열은 줄기의 것이라 줄기에서 잰다. 구로에서는 줄기의 옆 선로를 달린다.
                if beside_view(&c, d).is_some() {
                    continue;
                }
                let p = c.frame(d);
                let beside = lines.iter().filter_map(|road| centre::across(road, road.nearest([p.x, p.z]), [p.x, p.z], [p.dx, p.dz]));
                let least = beside.map(|(_, x)| js::abs(x)).filter(|x| *x < 3.).fold(f64::INFINITY, js::min);
                let (away, most) = if least < 3. { (least, 0.3) } else { (js::hypot(&[x - p.x, z - p.z]), 0.5) };
                *(if least < 3. { &mut own } else { &mut bare }) += 1;
                if away >= most {
                    let st = c.nearest(d);
                    far.push(format!("{key} {} {:+.0} m: {away:.2} m", st.stop.name, d - st.d));
                }
            }
            println!("{key}: 중심선에서 잰 점 {own}, 지도의 점에서 잰 점 {bare}");
            assert!(own > 400, "{key}: {own}");
        }
        assert!(far.is_empty(), "줄기가 벗어난 자리 {}곳 {far:#?}", far.len());
    }
    /// 네 선로 구간의 옆 선로와 상행이 역과 역 사이 어디서나 제 자리에서 0.3 m 안에 놓인다. 자리는 `four`가 중심선에서 잰
    /// 값이고, 중심선이 없는 곳에서는 OSM의 표다. 용산~구로는 구내의 시험이 본다.
    #[test]
    fn the_side_roads_keep_to_their_own_lines() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut bad: Vec<String> = vec![];
        for key in ["K1", "K1S"] {
            let [c, _] = db.trunk(key);
            let (mut seen, mut last) = (0, [f64::NEG_INFINITY; 3]);
            for d in js::through(0., c.length, 5.) {
                if beside_view(&c, d).is_some() || key == "K1" && past_guro(&c, d) < YARD + FAN || c.nearest(d).stop.code == "P157" {
                    continue;
                }
                let Some(own) = four(&c, d) else { continue };
                let (p, sign, laid) = (c.frame(d), c.layout_sign(d), laid_beside(&c, d));
                // 두 선로만 있는 천안~신창의 옆 선로는 역의 대피선이고, pairs.rs의 시험이 본다.
                let loops = if key == "K1S" { super::super::pairs::loops(&c, d) } else { [None; 2] };
                seen += 1;
                for (k, name) in ["가운데 하행", "가운데 상행", "상행"].into_iter().enumerate() {
                    // 완행에 합쳐진 뒤에는 그리는 선로가 없다.
                    if k == 0 && js::abs(laid[0]) < 0.5 || k == 1 && js::abs(laid[1] - laid[2]) < 0.5 || k < 2 && loops[k].is_some() {
                        continue;
                    }
                    let off = p.onto(laid[k] * sign) * sign - own[k];
                    if js::abs(off) > 0.3 {
                        if d - last[k] > 50. {
                            let st = c.nearest(d);
                            bad.push(format!("{key} {name} {} {:+.0} m부터 {off:+.2} m (배치 {:.2}, 지도 {:.2})", st.stop.name, d - st.d, laid[k], own[k]));
                        }
                        last[k] = d;
                    }
                }
            }
            println!("{key}: {seen}점");
            assert!(seen > 1000, "{key}: {seen}");
        }
        assert!(bad.is_empty(), "{}곳 {bad:#?}", bad.len());
    }
    /// 비키는 완행의 배경은 줄기의 땅이고, 비켜 서는 역의 밖에서는 두 선형이 같은 자리를 같은 거리로 지난다.
    #[test]
    fn a_local_that_is_overtaken_shares_the_land_of_the_trunk() {
        use crate::course::Course;
        use crate::seoul::network::make_departure;
        use crate::seoul::service::{Booking, read_runs, runs_file};
        use crate::seoul::trunk::{on_trunk, scenery};
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [trunk, _] = db.trunk("K1S");
        let names: Vec<String> = db.route("K1S").stops.iter().map(|s| s.name.clone()).collect();
        let stops: Vec<&str> = names.iter().map(String::as_str).collect();
        let mut seen = std::collections::HashSet::new();
        for day in [0., 1.] {
            let runs = read_runs(&crate::seoul::city::read(&format!("data/{}", runs_file("K1S", day))).unwrap(), "K1S").unwrap();
            // 구로에서 떠나고 끝나는 열차는 남쪽 내내 광명셔틀이나 완행의 줄기를 따라, 견줄 제 선형이 없다.
            for run in runs.iter().filter(|r| r.key == "K1S" && south_turn("K1S", &stops, r).is_none()) {
                let held = held_stances("K1S", &stops, run);
                // 수원에서 비키는 상행은 줄기의 선로에 남는다.
                let fresh = held.iter().filter(|s| s.down || s.name != SUWON).filter(|s| seen.insert((s.name, s.down))).count();
                if fresh == 0 {
                    continue;
                }
                let booking = Booking { run: run.clone(), day, at: 0, runs: runs.clone() };
                let (plan, tracks) = make_departure(&db, "K1S", run.calls[0].station as usize, run.dir, Some(&booking), None, true);
                let c = std::sync::Arc::new(Course::new(&plan.line, run.dir, &tracks));
                let (own, home) = (c.map(), scenery(&c));
                assert!(std::sync::Arc::ptr_eq(&home.course, &trunk), "{}: {home:?}", run.number);
                let mut count = 0;
                for d in js::through(0., c.length, 50.) {
                    let at = if run.dir > 0. { d } else { c.length - d };
                    if on_trunk(&own.track.trunks, at).is_some() {
                        continue;
                    }
                    let (p, q) = (own.frame(at), trunk.frame(home.reference(d)));
                    let off = js::hypot(&[p.x - q.x, p.z - q.z]);
                    assert!(off < 0.3, "{} {} {at:.0} m: {off:.2} m", run.number, own.nearest(at).stop.name);
                    count += 1;
                }
                assert!(count > 500, "{}: {count}", run.number);
            }
        }
        assert_eq!(seen.len(), HELD_ROADS.len() + 1, "{seen:?}");
    }
    /// 급행을 먼저 보내는 완행은 바깥 대피선에 서고, 드나드는 동안 지도의 측선 위를 달리며, 급행은 줄기를 달린다.
    #[test]
    fn the_locals_that_are_overtaken_stand_on_the_outer_loops() {
        use crate::course::Course;
        use crate::scene::wide_yards::wide_row;
        use crate::seoul::network::make_departure;
        use crate::seoul::service::{Booking, read_runs, runs_file};
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [trunk, back] = db.trunk("K1S");
        let names: Vec<String> = db.route("K1S").stops.iter().map(|s| s.name.clone()).collect();
        let stops: Vec<&str> = names.iter().map(String::as_str).collect();
        let yards = crate::seoul::pack::yards();
        let mut seen: HashMap<(&str, bool), usize> = HashMap::new();
        for day in [0., 1.] {
            let runs = read_runs(&crate::seoul::city::read(&format!("data/{}", runs_file("K1S", day))).unwrap(), "K1S").unwrap();
            for run in runs.iter().filter(|r| r.key == "K1S") {
                for (row, stance) in HELD_ROADS.iter().filter(|(_, s)| s.down == (run.dir > 0.) && held_at(s.name, &stops, run)) {
                    let count = seen.entry((stance.name, stance.down)).or_default();
                    *count += 1;
                    if *count > 1 {
                        continue;
                    }
                    let what = format!("{} {}", stance.name, run.number);
                    assert!(held_stances("K1S", &stops, run).contains(stance), "{what}");
                    let across = if stance.down { &back } else { &trunk };
                    let booking = Booking { run: run.clone(), day, at: 0, runs: runs.clone() };
                    let (plan, tracks) = make_departure(&db, "K1S", run.calls[0].station as usize, run.dir, Some(&booking), None, true);
                    let c = Course::new(&plan.line, run.dir, &tracks);
                    let st = c.stations.iter().find(|s| s.stop.name == stance.name).unwrap();
                    assert_eq!((st.side, st.platform.as_deref()), (stance.berth.0, Some(stance.berth.1.to_string().as_str())), "{what}");
                    let home = trunk.stations.iter().find(|s| s.stop.name == stance.name).unwrap().d;
                    let on_trunk = |t: f64| home + t;
                    let own = |t: f64| {
                        let [down, up] = held_loops(&trunk, on_trunk(t)).unwrap();
                        if stance.down { [down, 0.] } else { [up, gap_at(&trunk, on_trunk(t))] }
                    };
                    // 분기점은 줄이 뻗는 거리 안에 있다.
                    let ends = [-row.reach[0], row.reach[1]];
                    assert!(ends.iter().all(|t| own(*t)[0] == own(*t)[1]), "{what}");
                    let rows: Vec<[f64; 4]> = {
                        let p = trunk.frame(home);
                        let near = yards.values().flat_map(|r| r.iter()).copied().filter(|r| js::hypot(&[r[0] - p.x, r[1] - p.z]) < 900.);
                        near.filter_map(|r| wide_row(&trunk, r)).map(|(r, _)| r).collect()
                    };
                    let (mut bend, mut off_rails) = ((0., 0.), (0., 0.));
                    for t in js::through(ends[0], ends[1], 5.) {
                        let [road, main] = own(t);
                        let q = trunk.place(on_trunk(t), road * trunk.layout_sign(on_trunk(t)), 0.);
                        // 맞은편의 열차에서 보아도 그 자리다.
                        let e = if stance.down { back.length - on_trunk(t) } else { on_trunk(t) };
                        let r = across.place(e, refuge_across(across, e, stance).unwrap() * across.layout_sign(e), 0.);
                        assert!(js::hypot(&[r.x - q.x, r.z - q.z]) < 0.1, "{what} {t} m: 맞은편에서 {:.2} m", js::hypot(&[r.x - q.x, r.z - q.z]));
                        // 이 열차의 선형에서 같은 자리.
                        let mut d = st.d + t * run.dir;
                        for _ in 0..8 {
                            let p = c.frame(d);
                            d += (q.x - p.x) * p.dx + (q.z - p.z) * p.dz;
                        }
                        let p = c.frame(d);
                        let off = js::hypot(&[p.x - q.x, p.z - q.z]);
                        assert!(off < 0.1, "{what} {t} m: 대피선에서 {off:.2} m");
                        let [a, b] = [-5., 5.].map(|u| c.frame(d + u));
                        let turn = js::abs((p.x - a.x) * (b.z - p.z) - (p.z - a.z) * (b.x - p.x)) / 25.;
                        if turn > bend.0 {
                            bend = (turn, t);
                        }
                        let away = js::abs(road - main);
                        assert!(js::abs(t) > 105. || away > 9., "{what} {t} m: {away:.2} m");
                        // 본선 가까이에서는 지도의 조각 대신 이음을 그린다.
                        if away > 6. {
                            let rail = |[x, z, u, v]: &[f64; 4]| {
                                let (dx, dz) = (u - x, v - z);
                                let k = js::max(0., js::min(1., ((p.x - x) * dx + (p.z - z) * dz) / js::max(1e-9, dx * dx + dz * dz)));
                                js::hypot(&[x + dx * k - p.x, z + dz * k - p.z])
                            };
                            let near = rows.iter().map(rail).fold(f64::INFINITY, js::min);
                            if near > off_rails.0 {
                                off_rails = (near, t);
                            }
                        }
                    }
                    println!("{what}: 5 m에 {:.3} 꺾임({:.0} m), 지도의 측선에서 {:.2} m({:.0} m)", bend.0, bend.1, off_rails.0, off_rails.1);
                    assert!(bend.0 < 0.031, "{what}");
                    assert!(off_rails.0 < 0.8, "{what}");
                    // 대피선에서 본 옆 선로가 줄기의 선로이고, 줄기에서 본 비킨 열차가 대피선에 있다.
                    let [road, main] = own(0.);
                    let apart = js::abs(road - main);
                    let shown = [siding_at(&c, st.d), passed_at(&c, st.d).unwrap()];
                    assert!(shown.iter().all(|x| js::abs(js::abs(*x) - apart) < 0.1), "{what}: {shown:?} {apart:.2}");
                }
            }
        }
        println!("{seen:?}");
        assert_eq!(seen.len(), HELD_ROADS.len(), "{seen:?}");
    }
    /// 군포의 대피선은 양 끝에서 완행에 닿고, 승강장에 선 완행 옆을 닿지 않고 지난다.
    #[test]
    fn the_loops_of_gunpo_clear_the_local() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, _] = db.trunk("K1S");
        let at = c.stations.iter().find(|s| s.stop.code == "P150").unwrap().d;
        let mut last = [0.; 2];
        for t in -300_i32..=365 {
            let d = at + t as f64;
            let [down, up] = rapid(&c, d);
            let off = [-down, up - gap_at(&c, d)];
            for (i, (p, q)) in last.iter().zip(&off).enumerate() {
                assert!(js::abs(p - q) < 0.12, "{t} m 선로 {i}: {p:.2} → {q:.2}");
                assert!(t.abs() > 105 || *q > 3.9, "{t} m 선로 {i}: {q:.2}");
            }
            if let Some(r) = open_roads(&c, d).filter(|_| on_loops(&c, d)) {
                assert!(js::abs(r[0][0] - down) + js::abs(r[1][0] - up) < 1e-9 && r[2][0] > 4. && r[3][0] < gap_at(&c, d) - 3.4, "{t} m {r:?}");
            }
            let there = |own: usize| passed_at(&db.trunk("K1S")[own], if own == 0 { d } else { c.length - d }).unwrap();
            // 완행에서 본 급행. 상행은 왼쪽이 바깥이라 부호가 뒤집힌다.
            assert!(js::abs(there(0) - down) < 1e-9 && js::abs(js::abs(there(1)) - off[1]) < 0.1, "{t} m {:.2} {:.2} {off:?}", there(0), there(1));
            last = off;
        }
        assert!(last == [0.; 2]);
        // 본선은 대피선 모형이 시작하는 점에서도 제자리에 있다.
        let [from, on] = [0., 0.01].map(|t| [siding_at(&c, at - MAINS + t), far_siding_at(&c, at - MAINS + t)]);
        assert!((0..2).all(|i| js::abs(from[i] - on[i]) < 0.01), "{from:?} {on:?}");
    }
    /// 따로 잰 대피선은 상행과 하행 어느 쪽도 분기기에서 옆으로 뛰지 않는다.
    #[test]
    fn the_loops_leave_the_mains_without_a_step() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut bad = vec![];
        for key in ["K1", "K1S"] {
            for c in db.trunk(key) {
                for st in c.stations.iter().filter(|s| LOOPS.contains_key(s.stop.code.as_str()) && s.siding.as_deref() == Some("inner")) {
                    let roads = |d: f64| [siding_at(&c, d), far_siding_at(&c, d) - gap_at(&c, d)];
                    for t in js::through(-540., 540., 1.).map(|t| st.d + t).filter(|d| c.nearest(*d).index == st.index && c.nearest(*d + 1.).index == st.index) {
                        for (i, (p, q)) in roads(t).into_iter().zip(roads(t + 1.)).enumerate() {
                            if js::abs(p - q) > 0.35 {
                                bad.push(format!("{key} {} {} {:+.0} m 선로 {i}: {p:.2} → {q:.2}", c.dir, st.stop.name, t - st.d));
                            }
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{}곳 {bad:#?}", bad.len());
    }
    /// 땅 위의 대피선이 역 앞뒤의 목에서 지도에 없는 S자로 급히 비키지 않는다. 천안 북쪽은 반지름이 114 m였다.
    #[test]
    fn the_loops_south_of_cheonan_do_not_swerve_on_the_ground() {
        const LEAST: f64 = 250.;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, _] = db.trunk("K1S");
        let (mut bad, mut seen) = (vec![], 0);
        for st in c.stations.iter().filter(|s| matches!(s.stop.code.as_str(), "P169" | "P172" | "P174" | "P176" | "P177")) {
            let roads = |d: f64| [siding_at(&c, d), far_siding_at(&c, d)].map(|x| c.place(d, x * c.layout_sign(d), 0.));
            for t in js::through(-600., 600., 10.).filter(|t| js::abs(*t) > 110.) {
                let d = st.d + t;
                // 신창 뒤는 지도가 곧은 선으로 급히 꺾어 그렸다.
                if d < 20. || d > c.length - 20. || c.nearest(d).index != st.index || st.stop.code == "P177" && t > 0. {
                    continue;
                }
                let [p, q, r] = [d - 20., d, d + 20.].map(roads);
                for road in 0..2 {
                    let (a, b) = ([q[road].x - p[road].x, q[road].z - p[road].z], [r[road].x - q[road].x, r[road].z - q[road].z]);
                    let turn = js::abs((a[0] * b[1] - a[1] * b[0]) / (js::hypot(&a) * js::hypot(&b)));
                    seen += 1;
                    if turn > 20. / LEAST {
                        bad.push(format!("{} {t:+.0} m 선로 {road}: 반지름 {:.0} m", st.stop.name, 20. / turn));
                    }
                }
            }
        }
        assert!(seen > 500, "{seen}");
        assert!(bad.is_empty(), "{}곳 {bad:#?}", bad.len());
    }
    /// 천안의 대피선은 지도에서 다른 선로와 합쳐진 곳에서 그 선로와 꼭 같은 자리에 있고, 갈라진 곳에서도 지도를 따른다. 남쪽의
    /// 하행 쪽은 두 대피선이 모인 선로와 상행을 거쳐 하행에 닿는데, 따로 그릴 때에는 지도에서 3.4 m까지 벗어났다.
    #[test]
    fn the_loops_of_cheonan_share_one_track_where_the_map_does() {
        // OSM 624255510의 끝, 624255508, 624334431.
        const MAP: [[f64; 2]; 6] = [[14874.42, 84006.66], [14872.17, 84040.86], [14869.8, 84083.88], [14867.29, 84126.51], [14862.7, 84177.85], [14859.47, 84213.96]];
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, _] = db.trunk("K1S");
        let st = c.stations.iter().find(|s| s.stop.code == "P169").unwrap().d;
        let at = |t: f64| [siding_at(&c, st + t), far_siding_at(&c, st + t), gap_at(&c, st + t)].map(|x| c.place(st + t, x * c.layout_sign(st + t), 0.));
        let mut bad = vec![];
        // 두 대피선, 상행 쪽 대피선과 상행.
        for (from, to, i, j) in [(232., 250., 0, 1), (285., 365., 1, 2), (-374., -360., 1, 2)] {
            for t in js::through(from, to, 2.) {
                let roads = at(t);
                let off = js::hypot(&[roads[i].x - roads[j].x, roads[i].z - roads[j].z]);
                if off > 0.02 {
                    bad.push(format!("{t:+.0} m: 함께 쓰는 선로 {i}·{j}가 {off:.2} m 어긋남"));
                }
            }
        }
        for t in js::through(180., 340., 5.) {
            let [p, ..] = at(t);
            let off = MAP.windows(2).map(|w| {
                let ([a, b], [u, v]) = (w[0], w[1]);
                let (dx, dz) = (u - a, v - b);
                let k = js::max(0., js::min(1., ((p.x - a) * dx + (p.z - b) * dz) / (dx * dx + dz * dz)));
                js::hypot(&[a + dx * k - p.x, b + dz * k - p.z])
            });
            let off = off.fold(f64::INFINITY, js::min);
            if off > 0.5 {
                bad.push(format!("{t:+.0} m: 하행 쪽 대피선이 지도에서 {off:.2} m"));
            }
        }
        assert!(bad.is_empty(), "{}곳 {bad:#?}", bad.len());
    }
    /// 두정 북쪽의 건넘선 넷과 천안의 둘, 병점 남쪽의 셋은 두 끝에서 제 선로에 닿고, 지도의 자리에 있으며, 분기기로 달릴 만큼만 굽는다.
    #[test]
    fn the_crossovers_north_of_dujeong_join_their_roads() {
        const MAP: [[[f64; 2]; 2]; 9] = [
            [[14998.78, 80260.42], [15007.92, 80356.19]],
            [[15014.59, 80354.63], [15032.01, 80428.63]],
            [[15045.02, 80597.97], [15051.62, 80691.46]],
            [[15051.98, 80596.11], [15067.61, 80690.01]],
            [[14969.21, 83430.69], [14960.37, 83495.89]],
            [[14871.79, 84135.09], [14855.11, 84213.55]],
            [[5044.5, 40261.1], [5062.0, 40315.8]],
            [[5032.7, 40272.4], [5057.8, 40318.3]],
            [[5075.6, 40357.4], [5097.9, 40398.2]],
        ];
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, _] = db.trunk("K1S");
        let tables = crossover_tables(&c).unwrap();
        for (i, table) in tables.iter().take(CROSSOVERS.len()).enumerate() {
            assert!(table.len() > 30, "{i}: 점 {}", table.len());
            let (from, to) = (table[0][0], table[table.len() - 1][0]);
            for (d, road) in [(from, CROSSOVERS[i].2[0]), (to, CROSSOVERS[i].2[1])] {
                let off = js::abs(along_table(table, d) - crossed_road(&c, d, road).unwrap());
                assert!(off < 0.05, "{i} {d:.0}: 끝이 선로에서 {off:.3} m");
            }
            let at = |d: f64| c.place(d, along_table(table, d) * c.layout_sign(d), 0.);
            let [[a, b], [u, v]] = MAP[i];
            let long = js::hypot(&[u - a, v - b]);
            let (mut most, mut bend) = (0., 0.);
            for d in js::through(from + 8., to - 8., 2.) {
                let [p, q, r] = [at(d - 8.), at(d), at(d + 8.)];
                let along = ((q.x - a) * (u - a) + (q.z - b) * (v - b)) / long;
                if along > 0. && along < long {
                    most = js::max(most, js::abs((q.x - a) * (v - b) - (q.z - b) * (u - a)) / long);
                }
                let (s, t) = ([q.x - p.x, q.z - p.z], [r.x - q.x, r.z - q.z]);
                bend = js::max(bend, js::abs(s[0] * t[1] - s[1] * t[0]) / (js::hypot(&s) * js::hypot(&t)) / 8.);
            }
            println!("건넘선 {i}: {:.0} m, 지도에서 {most:.2} m, 가장 급한 곳 R {:.0} m", to - from, 1. / bend);
            assert!(most < 0.7 && bend < 1. / 200., "{i}: 지도에서 {most:.2} m, R {:.0}", 1. / bend);
        }
    }
    /// 신내의 건넘선(OSM 769802931)은 두 끝에서 6호선의 두 본선에 닿고, 지도의 두 마디를 이은 선 위에 있으며, 다른 노선에는 없다.
    #[test]
    fn the_crossover_before_sinnae_joins_the_mains() {
        const MAP: [Pair; 2] = [[10960.8, -5249.7], [11001.5, -5232.9]];
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, back] = db.trunk("K6");
        let st = c.stations.iter().find(|s| s.stop.code == "648").unwrap().d;
        let tables = crossover_tables(&c).unwrap();
        assert!(tables[0].len() > 30 && tables[1..].iter().all(Vec::is_empty), "{:?}", tables.each_ref().map(Vec::len));
        let table = &tables[0];
        let (from, to) = (table[0][0], table[table.len() - 1][0]);
        println!("신내에서 {:+.1} m부터 {:+.1} m까지", from - st, to - st);
        assert!(js::abs(from - st + 263.2) < 3. && js::abs(to - st + 193.) < 3., "{:+.1} {:+.1}", from - st, to - st);
        for (d, road) in [(from, 0.), (to, gap_at(&c, to))] {
            let off = js::abs(along_table(table, d) - road);
            assert!(off < 0.05, "{:+.1} m: 끝이 본선에서 {off:.3} m", d - st);
        }
        let [[a, b], [u, v]] = MAP;
        let long = js::hypot(&[u - a, v - b]);
        let mut most = 0.;
        for d in js::through(from + 1., to - 1., 1.) {
            let q = c.place(d, along_table(table, d) * c.layout_sign(d), 0.);
            let along = ((q.x - a) * (u - a) + (q.z - b) * (v - b)) / long;
            if along > 0. && along < long {
                most = js::max(most, js::abs((q.x - a) * (v - b) - (q.z - b) * (u - a)) / long);
            }
        }
        println!("지도에서 {most:.2} m");
        assert!(most < 0.3, "지도에서 {most:.2} m");
        // 상행 열차에서도 같은 자리에 있고, 두 끝 밖에는 없다.
        let middle = c.length - (from + to) / 2.;
        assert!(crossovers(&back, middle)[0].is_some_and(|x| x > 1. && x < gap_at(&back, middle) - 1.));
        assert!([from - 1., to + 1.].into_iter().all(|d| crossovers(&c, d).iter().all(Option::is_none)));
    }
    /// 수원 8번에서 북쪽으로 나간 상행은 완행이든 서울 급행이든 반지름 300 m보다 급하게 굽지 않고, 급행이 완행 상행에서 갈라지는
    /// 자리의 앞뒤에서 레일이 한 줄로 이어진다. 50 m 만에 옮겨 가던 데에서 완행은 287 m, 급행은 207 m였다.
    #[test]
    fn the_up_roads_north_of_suwon_bend_gently() {
        /// 지도의 본선이 8번 줄로 휘는 곳이 334 m이다(±10 m의 현). 거기에 여유를 둔 값이다.
        const TIGHT: f64 = 300.;
        const CHORD: f64 = 10.;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, _] = db.trunk("K1S");
        let at = c.stations.iter().find(|s| s.stop.code == "P155").unwrap().d;
        let mut bad = vec![];
        let roads: [(&str, f64, &dyn Fn(f64) -> f64); 2] =
            [("서울 급행", -700., &|d| limited(&c, d)[1]), ("완행", NORTH_CROSS[1][0], &|d| suwon_roads(&c, d)[1])];
        for (name, from, road) in roads {
            let mut worst = [0., 0.];
            for t in js::through(from, -150., 1.) {
                let [p, q, r] = [-CHORD, 0., CHORD].map(|u| c.place(at + t + u, road(at + t + u) * c.layout_sign(at + t + u), 0.));
                let (s, w) = ([q.x - p.x, q.z - p.z], [r.x - q.x, r.z - q.z]);
                let bend = js::abs(s[0] * w[1] - s[1] * w[0]) / (js::hypot(&s) * js::hypot(&w)) / CHORD;
                if bend > worst[0] {
                    worst = [bend, t];
                }
            }
            println!("{name}: 가장 급한 곳 {:+.0} m, R {:.0} m", worst[1], 1. / worst[0]);
            if worst[0] > 1. / TIGHT {
                bad.push(format!("{name} {:+.0} m: R {:.0} m", worst[1], 1. / worst[0]));
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
        for t in js::through(NORTH_TURN[0], NORTH_CROSS[1][0], 2.) {
            let off = js::abs(limited(&c, at + t)[1] - gap_at(&c, at + t));
            assert!(off < 1e-6, "{t:+.0} m: 완행 상행에서 {off:.3} m");
        }
    }
    /// 따로 잰 대피선은 분기기의 곡선보다 급하게 굽지 않는다. 표가 분기점을 짧게 적었을 때 신창 앞은 68 m였다.
    #[test]
    fn the_loops_bend_no_sharper_than_a_turnout() {
        const LEAST: f64 = 140.;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (mut bad, mut seen) = (vec![], 0);
        for key in ["K1", "K1S"] {
            for c in db.trunk(key).iter().filter(|c| reference(c)) {
                for st in c.stations.iter().filter(|s| loops_of(s).is_some()) {
                    seen += 1;
                    let roads = |d: f64| [siding_at(c, d), far_siding_at(c, d) - gap_at(c, d)];
                    for side in [-1., 1.] {
                        // 신창 뒤는 지도가 곧은 선으로 급히 꺾어 그린 곳이라, 그 모양을 그대로 쓴다.
                        if st.stop.code == "P177" && side > 0. {
                            continue;
                        }
                        let ends = js::through(st.half - 4., 540., 1.).map(|t| st.d + side * t);
                        for d in ends.filter(|d| c.nearest(d - 2.).index == st.index && c.nearest(d + 2.).index == st.index) {
                            let [p, q, r] = [d - 2., d, d + 2.].map(roads);
                            for road in 0..2 {
                                let radius = 4. / js::max(1e-9, js::abs(p[road] - 2. * q[road] + r[road]));
                                if radius < LEAST {
                                    bad.push(format!("{key} {} {:+.0} m 선로 {road}: {radius:.0} m", st.stop.name, d - st.d));
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(seen > 9, "{seen}");
        assert!(bad.is_empty(), "{}곳 {bad:#?}", bad.len());
    }
    /// 경부 본선이 남영 북쪽에서 끝나는 자리는 어느 열차에서 보든 같다.
    #[test]
    fn the_mains_end_at_one_place_north_of_namyeong() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let ends = ["K1", "K1S", "K1D"].map(|key| db.trunk(key).map(|c| north_end(&c).unwrap_or_else(|| panic!("{key} {}", c.dir))));
        let [([x, z], [dx, dz], y), _] = ends[0];
        for ([a, b], [da, db], h) in ends.concat() {
            assert!(js::hypot(&[a - x, b - z, h - y]) < 0.01 && da * dx + db * dz > 0.999, "{ends:?}");
        }
    }
    /// 회기에서 지상의 선로가 갈라지는 마디까지 1호선은 나란한 경의중앙선과 같은 높이로 달린다.
    #[test]
    fn the_line_keeps_level_with_the_gyeongwon_line_to_the_fork() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [other, _] = db.trunk("Kc");
        let at = |c: &Course| c.stations.iter().find(|s| s.stop.name == "회기").unwrap().d;
        for c in ["K1", "K1S", "K1D"].iter().flat_map(|key| db.trunk(key)) {
            let fork = along(&c, [6520.58, -2141.07], at(&c) + c.dir * 700.);
            let mut near = at(&other);
            // 견주는 것은 경의중앙선 하행 하나다. 1호선 상행은 섬식 승강장 너머에 있어 거기서 20 m 가까이 떨어진다.
            for t in js::through(0., js::abs(fork - at(&c)), 10.) {
                let p = c.frame(at(&c) + c.dir * t);
                near = along(&other, [p.x, p.z], near);
                let q = other.frame(near);
                println!("{} {} {t:.0} m: {:.2} {:.2}", c.line.code, c.dir, p.y, q.y);
                assert!(js::hypot(&[p.x - q.x, p.z - q.z]) < 25. && js::abs(p.y - q.y) < 0.12, "{} {} {t:.0} m: {:.2} {:.2}", c.line.code, c.dir, p.y, q.y);
            }
        }
    }
    /// 남영 북쪽에서 완행은 셋째 선로와 건넘선이 이어지는 데까지 경부 본선과 같은 높이로 달리고, 굴의 입구까지 내려간다.
    #[test]
    fn the_local_keeps_level_with_the_mains_north_of_namyeong() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for c in ["K1", "K1S", "K1D"].iter().flat_map(|key| db.trunk(key)) {
            let at = c.stations.iter().find(|s| s.stop.name == "남영").unwrap().d;
            let y = |t: f64| c.frame(at - c.dir * t).y;
            for t in js::through(0., LEVEL_NORTH, 5.) {
                assert!(js::abs(y(t) - y(0.)) < 0.05, "{} {} {t} m: {:.2} {:.2}", c.line.code, c.dir, y(t), y(0.));
            }
            let levels: Vec<String> = js::through(800., 1720., 40.).map(|t| format!("{t}: {:.2}", y(t) - y(0.))).collect();
            println!("{} {} {levels:?}", c.line.code, c.dir);
            let steepest = js::through(LEVEL_NORTH, 1600., 20.).map(|t| (y(t) - y(t + 20.)) / 20.).fold(0., f64::max);
            assert!(y(1030.) > y(0.) - 2.2 && y(1190.) < y(0.) - 2.5 && steepest < 0.025, "{} {}: {steepest:.4} {levels:?}", c.line.code, c.dir);
            assert!(js::through(LEVEL_NORTH + 10., 1500., 10.).into_iter().all(|t| y(t + 10.) < y(t)), "{} {}: {levels:?}", c.line.code, c.dir);
        }
    }
    /// 회기의 높이표는 1호선에만 걸린다. 경의중앙선과 경춘선은 굴로 내려가지 않는다.
    #[test]
    fn the_levels_of_hoegi_are_only_for_the_line() {
        let own = vec![[1000., 28.6, 80.], [2700., 26.9, 80.]];
        for dir in [1., -1.] {
            let fit = |key: &str| {
                let mut profile = own.clone();
                fit_profile(key, dir, &[("회기", if dir > 0. { 1000. } else { 2700. })], &mut profile);
                profile
            };
            for key in ["Kc", "KcN", "KcS", "Kf", "KfG"] {
                assert_eq!(fit(key), own, "{key} {dir}");
            }
            for key in ["K1", "K1S", "K1D"] {
                assert_eq!(fit(key).len(), own.len() + BESIDE_GYEONGWON.len(), "{key} {dir}");
            }
        }
    }
    /// 서울 급행은 남영 북쪽에서 줄기를 떠난 뒤에도 줄기가 그리던 본선의 높이로 서울역에 오르고, 이어받는 배경 선로를
    /// 제 앞에서 다시 자르지 않는다. 완행의 비탈로 내려가면 4 m 가까이 낮다.
    #[test]
    fn the_seoul_express_keeps_the_level_of_the_mains() {
        use crate::seoul::network::make_departure;
        use crate::seoul::service::{Booking, read_runs, runs_file};
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [trunk, _] = db.trunk("K1");
        let home = trunk.stations.iter().find(|s| s.stop.name == "남영").unwrap().d;
        // 본선의 높이표는 남영의 바로 북쪽부터 있다.
        let level = |t: f64| main_levels(&trunk, home - js::max(t, 0.01)).unwrap()[0];
        let runs = read_runs(&crate::seoul::city::read(&format!("data/{}", runs_file("K1S", 0.))).unwrap(), "K1S").unwrap();
        for dir in [1., -1.] {
            let run = runs.iter().find(|r| r.key == "K1S" && r.type_ == "서울 급행" && r.dir == dir).unwrap();
            let booking = Booking { run: run.clone(), day: 0., at: 0, runs: runs.clone() };
            let (plan, tracks) = make_departure(&db, "K1S", run.calls[0].station as usize, dir, Some(&booking), None, true);
            let c = Course::new(&plan.line, dir, &tracks);
            let at = c.stations.iter().find(|s| s.stop.name == "남영").unwrap().d;
            for t in js::through(0., PORTAL + 250., 10.) {
                // 줄기는 본선보다 굽어 같은 거리라도 같은 자리가 아니다. 그 자리에서 잰 줄기의 높이표와 견준다.
                let p = c.frame(at - dir * t);
                let there = level(home - along(&trunk, [p.x, p.z], home - t));
                assert!(js::abs(p.y - there) < 0.6, "{dir} {t} m: {:.2} {there:.2}", p.y);
            }
            let ([x, z], [dx, dz], _) = north_end(&c).unwrap();
            assert!(from_north_end(&c, [x - dx * 10., z - dz * 10., x + dx * 10., z + dz * 10.]).is_none(), "{dir}");
        }
    }
    /// 서울 급행의 선로는 서울역(지상)의 승강장 끝에서 끝난다. 상행 열차의 앞머리는 그 앞에 서고, 레일의 끝은 OSM의 선로
    /// 끝이다. 헛선로는 거기서부터 굴로 치고, 절연구간은 없다.
    #[test]
    fn the_seoul_express_ends_at_the_platform() {
        use crate::scene::buffer_stop::buffer_site;
        use crate::seoul::network::make_departure;
        use crate::seoul::service::{Booking, read_runs, runs_file};
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let runs = read_runs(&crate::seoul::city::read(&format!("data/{}", runs_file("K1S", 0.))).unwrap(), "K1S").unwrap();
        for dir in [1., -1.] {
            let run = runs.iter().find(|r| r.key == "K1S" && r.type_ == "서울 급행" && r.dir == dir).unwrap();
            let booking = Booking { run: run.clone(), day: 0., at: 0, runs: runs.clone() };
            let (plan, tracks) = make_departure(&db, "K1S", run.calls[0].station as usize, dir, Some(&booking), None, true);
            let c = Course::new(&plan.line, dir, &tracks);
            let st = seoul_bay(&c).unwrap();
            let site = buffer_site(&c).unwrap();
            assert_eq!(site.dir, -dir);
            let stop = c.frame(st.d);
            assert!(js::abs(stop.z - BAY_STOP) < 1., "{dir}: {:.1}", stop.z);
            let end = c.frame(site.face + site.dir * 2.3);
            assert!(js::hypot(&[end.x - BAY[0][1], end.z - BAY[0][0]]) < 1., "{dir}: {:.1} {:.1}", end.x, end.z);
            // 앞머리와 자갈 사이.
            let room = (site.face - st.d) * site.dir - c.half_train;
            assert!(room > 2., "{dir}: {room:.1}");
            assert!(!c.tunnel(site.face) && !c.tunnel(st.d) && c.tunnel(st.d + site.dir * (BAY_BACK + 5.)));
            assert!(crate::seoul::changeover::changeover_sections(&c).is_empty());
            // 승강장부터 남영 쪽으로 옹벽과 높은 땅이 없다. 땅이 레일을 덮던 자리다.
            for t in js::through(-90., 800., 10.) {
                let rise = crate::scene::cut_sides::land_rise(&c, st.d + dir * t);
                assert!(rise <= -0.8, "{dir} {t} m: {rise:.2}");
            }
        }
        // 지하의 1호선에는 없다.
        assert!(db.trunk("K1S").iter().all(|c| bay_end(c).is_none()));
    }
    /// 영등포에 서는 서울역행 급행은 5번에, 구로에서 떠나고 끝나는 경부선 열차는 9번과 5번에 선다. 번호가 아니라 레일의
    /// 자리로 본다. 서는 선로로 드나드는 길에 꺾임이나 턱이 없는지도 본다.
    #[test]
    fn trains_stand_on_the_road_of_their_platform() {
        use crate::seoul::network::make_departure;
        use crate::seoul::service::{Booking, read_runs, runs_file};
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [trunk, _] = db.trunk("K1");
        let mut seen: HashMap<String, usize> = HashMap::new();
        for (key, day) in [("K1S", 0.), ("K1S", 1.), ("K1D", 0.), ("K1D", 1.)] {
            let runs = read_runs(&crate::seoul::city::read(&format!("data/{}", runs_file(key, day))).unwrap(), key).unwrap();
            let stops = &db.route(key).stops;
            let names: Vec<&str> = stops.iter().map(|s| s.name.as_str()).collect();
            for run in runs.iter().filter(|r| r.key == key) {
                let turn = south_turn(key, &names, run);
                let Some(kind) = turn.or(road_kind(key, &names, run)) else { continue };
                let count = seen.entry(format!("{key} {kind} {}", run.dir)).or_default();
                *count += 1;
                if *count > 1 {
                    continue;
                }
                let booking = Booking { run: run.clone(), day, at: 0, runs: runs.clone() };
                let (plan, tracks) = make_departure(&db, key, run.calls[0].station as usize, run.dir, Some(&booking), None, true);
                let c = Course::new(&plan.line, run.dir, &tracks);
                let (name, road) = if turn.is_none() { ("영등포", 4) } else { ("구로", if run.dir > 0. { 8 } else { 4 }) };
                let st = c.stations.iter().find(|s| s.stop.name == name).unwrap();
                assert_eq!(st.platform.as_deref(), Some(["5", "9"][usize::from(road == 8)]), "{kind} {}", run.number);
                let home = trunk.stations.iter().find(|s| s.stop.name == name).unwrap();
                for t in [-90., 0., 90.] {
                    let p = c.frame(st.d + t);
                    let d = along(&trunk, [p.x, p.z], home.d);
                    let x = if turn.is_none() { yeongdeungpo_layout(&trunk, home, d)[road] } else { guro_layout(&trunk, d).unwrap().positions[road] };
                    let q = trunk.place(d, x * trunk.layout_sign(d), 0.);
                    assert!(js::hypot(&[p.x - q.x, p.z - q.z]) < 0.1 && js::abs(p.y - q.y) < 0.1, "{kind} {} {t} m: {:.2} m", run.number, js::hypot(&[p.x - q.x, p.z - q.z]));
                }
                // 영등포를 드나드는 동안 달리는 선로를 줄기가 모두 그린다.
                for t in js::through(-900., 900., 5.).into_iter().filter(|_| turn.is_none()) {
                    let p = c.frame(st.d + t);
                    let d = along(&trunk, [p.x, p.z], home.d);
                    let off = |x: f64| {
                        let q = trunk.place(d, x * trunk.layout_sign(d), 0.);
                        js::hypot(&[p.x - q.x, p.z - q.z])
                    };
                    let near = road_axes(&trunk, d, false).into_iter().map(off).fold(f64::INFINITY, js::min);
                    assert!(near < 0.1, "{kind} {} {t} m: 가장 가까운 선로가 {near:.2} m 옆에 있다", run.number);
                }
                for t in js::through(-2400., 2400., 2.) {
                    let d = st.d + t;
                    if d < 10. || d > c.length - 10. {
                        continue;
                    }
                    let [a, p, b] = [-5., 0., 5.].map(|u| c.frame(d + u));
                    let turn = js::abs((p.x - a.x) * (b.z - p.z) - (p.z - a.z) * (b.x - p.x)) / 25.;
                    // 5 m에 1.8도는 반지름 160 m이다.
                    assert!(turn < 0.031 && js::abs(b.y - a.y) < 0.36, "{kind} {} {t} m: 꺾임 {turn:.3}, 오름 {:.2}", run.number, b.y - a.y);
                }
            }
        }
        println!("{seen:?}");
        assert!(seen.len() == 7, "{seen:?}");
    }
    /// 수원에서 상행은 8번, 하행은 2번에 서고, 뒤의 급행이 앞서 가는 완행만 9번과 3번으로 비킨다. 번호, 문 쪽과 레일의
    /// 자리를 함께 본다. 시각표에 비키는 상행은 없어 하나를 만들어 본다. 다른 열차에서 보는 자리도 같은 네 선로에 견준다.
    #[test]
    fn trains_at_suwon_stand_where_the_timetable_puts_them() {
        use crate::scene::traffic::island_between;
        use crate::scene::way::{far_siding_at, siding_at};
        use crate::seoul::network::make_departure;
        use crate::seoul::service::{Booking, read_runs, runs_file};
        use std::sync::Arc;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [trunk, _] = db.trunk("K1S");
        let home = trunk.stations.iter().find(|s| s.stop.code == "P155").unwrap().d;
        let mut seen: HashMap<String, usize> = HashMap::new();
        for day in [0., 1.] {
            let read = |key: &str| read_runs(&crate::seoul::city::read(&format!("data/{}", runs_file(key, day))).unwrap(), key).unwrap();
            let lists = ["K1S", "K1D"].map(|key| (key, read(key)));
            let names = lists.each_ref().map(|(key, _)| db.route(key).stops.iter().map(|s| s.name.clone()).collect::<Vec<_>>());
            // 수원에 닿고 떠나는 시각.
            let here = |k: usize, run: &Run| run.calls.iter().find(|c| names[k].get(c.station as usize).is_some_and(|n| n == "수원")).map(|c| [js::or(c.arr, c.dep), js::or(c.dep, c.arr)]);
            let fast: Vec<(f64, [f64; 2])> = lists.iter().enumerate().flat_map(|(k, (key, runs))| {
                runs.iter().filter(move |r| r.key == *key && !r.type_.starts_with("일반")).filter_map(move |r| Some((r.dir, here(k, r)?)))
            }).collect();
            for (k, (key, runs)) in lists.iter().enumerate() {
                let stops: Vec<&str> = names[k].iter().map(|s| s.as_str()).collect();
                let mut trips: Vec<(Arc<Run>, bool)> = runs.iter().filter(|r| r.key == *key).filter_map(|r| {
                    let [a, z] = here(k, r)?;
                    let held = r.type_.starts_with("일반") && fast.iter().any(|(dir, [from, to])| *dir == r.dir && *from > a && *to < z);
                    Some((r.clone(), held))
                }).collect();
                if let Some((run, _)) = trips.iter().find(|(r, _)| day == 0. && r.dir < 0. && r.type_ == "일반").cloned() {
                    let mut run = (*run).clone();
                    let call = run.calls.iter_mut().find(|c| stops[c.station as usize] == "수원").unwrap();
                    (call.pass_at, call.dep) = (Some(call.arr + 180.), call.arr + 330.);
                    trips.push((Arc::new(run), true));
                }
                for (run, held) in trips {
                    let (rows, stances) = own_roads(key, &stops, run.dir, Some(&run));
                    let stance = stances.iter().find(|s| s.name == "수원" && s.down == (run.dir > 0.)).unwrap();
                    let (number, side) = match (run.dir > 0., held) {
                        (true, false) => (2, 1.),
                        (true, true) => (3, -1.),
                        (false, false) => (8, -1.),
                        (false, true) => (9, 1.),
                    };
                    assert_eq!(stance.berth, (side, number), "{key} {} {}", run.type_, run.number);
                    assert!(rows.iter().filter(|row| row.from == "수원").count() <= 1);
                    let count = seen.entry(format!("{key} {} {} {number}", run.type_, run.dir)).or_default();
                    *count += 1;
                    if *count > 1 {
                        continue;
                    }
                    let what = format!("{key} {} {} {number}번", run.type_, run.number);
                    let booking = Booking { run: run.clone(), day, at: 0, runs: runs.clone() };
                    let (plan, tracks) = make_departure(&db, key, run.calls[0].station as usize, run.dir, Some(&booking), None, true);
                    let c = Course::new(&plan.line, run.dir, &tracks);
                    let st = c.stations.iter().find(|s| s.stop.code == "P155").unwrap();
                    assert_eq!(st.platform.as_deref(), Some(number.to_string().as_str()), "{what}");
                    assert_eq!(st.side, side, "{what}");
                    // 섬 너머의 열차는 이쪽을 보고 문을 연다.
                    assert!(island_between(&c, st), "{what}");
                    let (own, down) = (number, run.dir > 0.);
                    let refuge = held_stances(key, &stops, &run);
                    assert_eq!(refuge.iter().any(|s| s.name == SUWON && s.berth.1 == own), held, "{what}: {refuge:?}");
                    for t in [-90., 0., 90.] {
                        let d = st.d + t;
                        // 이 열차에서 옆으로 `x`인 자리가 `number`번 선로에서 벗어난 거리.
                        let off = |x: f64, number: u32| {
                            let p = c.place(d, x * c.layout_sign(d), 0.);
                            let d = along(&trunk, [p.x, p.z], home);
                            let x = match number {
                                2 => 0.,
                                3 => siding_at(&trunk, d),
                                8 => far_siding_at(&trunk, d),
                                _ => gap_at(&trunk, d),
                            };
                            let q = trunk.place(d, x * trunk.layout_sign(d), 0.);
                            js::hypot(&[p.x - q.x, p.z - q.z])
                        };
                        // 같은 섬의 열차(앞지르는 급행이나 비켜 선 완행), 맞은편의 비키지 않는 열차와 비켜 선 열차.
                        let beside = match own {
                            2 => 3,
                            3 => 2,
                            8 => 9,
                            _ => 8,
                        };
                        let [plain, held] = if down { [8, 9] } else { [2, 3] };
                        let aside = refuge_across(&c, d, &at_suwon(!down, true)).unwrap();
                        for (x, number) in [(0., own), (siding_at(&c, d), beside), (gap_at(&c, d), plain), (aside, held)] {
                            assert!(off(x, number) < 0.1, "{what} {t} m: {number}번에서 {:.2} m", off(x, number));
                        }
                    }
                    let mut bend = (0., 0.);
                    for t in js::through(-1100., 1100., 5.) {
                        let d = st.d + t;
                        if d < 10. || d > c.length - 10. {
                            continue;
                        }
                        let [a, p, b] = [-5., 0., 5.].map(|u| c.frame(d + u));
                        let turn = js::abs((p.x - a.x) * (b.z - p.z) - (p.z - a.z) * (b.x - p.x)) / 25.;
                        if turn > bend.0 {
                            bend = (turn, t * run.dir);
                        }
                        // 드나드는 동안 달리는 선로를 줄기가 모두 그린다.
                        let at = along(&trunk, [p.x, p.z], home);
                        let off = |x: f64| {
                            let q = trunk.place(at, x * trunk.layout_sign(at), 0.);
                            js::hypot(&[p.x - q.x, p.z - q.z])
                        };
                        let near = road_axes(&trunk, at, false).into_iter().map(off).fold(f64::INFINITY, js::min);
                        assert!(near < 0.1, "{what} {t} m: 가장 가까운 선로가 {near:.2} m 옆에 있다");
                    }
                    println!("{what}: 5 m에 가장 많이 꺾인 곳 {:.3}, 역에서 하행으로 {:.0} m", bend.0, bend.1);
                    // 상행이 8번을 떠나는 건넘선은 전부터 50 m에 옮겨 가 이보다 급하다.
                    assert!(run.dir < 0. || bend.0 < 0.031, "{what}");
                }
            }
        }
        println!("{seen:?}");
        for part in ["K1S 일반 1 2", "K1S 일반 1 3", "K1S 일반 -1 8", "K1S 일반 -1 9", "K1D 일반 1 2", "K1D 일반 -1 8", "K1S 급행 1 2", "K1S 급행 -1 8", "K1S 서울 급행 1 2", "K1S 서울 급행 -1 8"] {
            assert!(seen.contains_key(part), "{part}: {seen:?}");
        }
    }
    /// 영등포의 구내 모형이 끝나는 자리의 안팎에서 본선 두 선로와, 신길 쪽에서 본선에 합쳐진 5번이 이어진다. 상행 본선은 신길 쪽
    /// 끝에서 0.18 m 튀었다.
    #[test]
    fn the_mains_do_not_step_where_the_yard_of_yeongdeungpo_ends() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, _] = db.trunk("K1");
        let d = c.stations.iter().find(|s| s.stop.code == "139").unwrap().d;
        for end in [-475., 475.] {
            let roads = |t: f64| {
                let ([a, b], [_, call]) = (main_line(&c, d + t), calling_line(&c, d + t));
                [a, b, call]
            };
            let (p, q) = (roads(end - 0.01), roads(end + 0.01));
            for (name, (p, q)) in ["본선 하행", "본선 상행", "5번에 서는 상행"].into_iter().zip(p.into_iter().zip(q)) {
                assert!((p - q).abs() < 0.02, "{end:+} m의 {name}: {p:.3} {q:.3}");
            }
        }
    }
    /// 노량진~신도림의 옆 선로는 구내 모형의 배치와 끊김 없이 이어지고 서로 닿지 않는다.
    #[test]
    fn the_open_roads_meet_the_yards() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, _] = db.trunk("K1");
        let [from, to] = open_ends(&c).expect("K1 is a trunk");
        // 배치의 좌표가 아니라 땅 위에서 놓이는 자리다.
        let on = |d: f64, x: f64| c.frame(d).onto(x * c.layout_sign(d)) * c.layout_sign(d);
        let four = |d: f64| [fast(&c, d), main_line(&c, d)].concat().into_iter().map(|x| on(d, x)).collect::<Vec<_>>();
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
            let gap = on(d, gap_at(&c, d));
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
    /// 서동탄의 섬은 하행의 자리에서 한 번 짓는다. 상행이 제 선로에서 본 가장자리의 두 끝도 거기다.
    #[test]
    fn the_island_of_seodongtan_is_straight_to_both_ends() {
        use crate::scene::turnout::platform_end;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [down, up] = db.trunk("K1D");
        let [a, b] = [&down, &up].map(|c| c.stations.iter().find(|s| s.stop.code == "P157-1").unwrap());
        for side in [-1., 1.] {
            let (d, e) = (platform_end(&down, a, side), platform_end(&up, b, -side));
            let p = down.place(d, (gap_at(&down, a.d) - a.side * a.edge) * down.layout_sign(d), 0.);
            let q = up.place(e, b.side * b.edge * up.layout_sign(e), 0.);
            let off = js::hypot(&[p.x - q.x, p.z - q.z]);
            assert!(off < 0.005, "{side:+}: {off:.4} m");
        }
    }
    /// 서동탄에서는 하행이 섬의 동쪽, 상행이 서쪽 선로에 서고, 그 앞의 단선에서는 두 방향이 한 선로를 달린다.
    #[test]
    fn seodongtan_has_its_island_between_the_two_roads() {
        // OSM 625380188의 두 마디, 838518598의 끝, 625380184의 두 마디.
        let east = [[6300.94, 40959.35], [6426.1, 41021.06]];
        let west = [6525.86, 41103.08];
        let lone = [[6102.85, 40836.53], [5999.83, 40796.58]];
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for c in db.trunk("K1D") {
            let st = c.stations.iter().find(|s| s.stop.code == "P157-1").unwrap();
            // 그 방향의 선로에서 벗어난 거리.
            let off = |[x, z]: [f64; 2]| {
                let mut d = st.d;
                for _ in 0..12 {
                    let p = c.frame(d);
                    d += (x - p.x) * p.dx + (z - p.z) * p.dz;
                }
                let p = c.frame(d);
                js::hypot(&[x - p.x, z - p.z])
            };
            for p in lone {
                assert!(off(p) < 0.5, "{} 단선 {p:?} {:.2}", c.dir, off(p));
            }
            if c.dir > 0. {
                for p in east {
                    assert!(off(p) < 0.5, "동쪽 선로 {p:?} {:.2}", off(p));
                }
            } else {
                assert!(off(west) < 1.5, "서쪽 선로 {:.2}", off(west));
            }
            // 문 앞은 섬의 가운데에 선로보다 가깝다.
            let far = |x: f64| {
                let p = c.place(st.d, x, 0.);
                js::hypot(&[p.x - 6530.4, p.z - 41096.6])
            };
            assert!(far(c.door_side(st) * st.edge) < far(0.) - 1., "{} 문이 섬의 반대쪽으로 열림", c.dir);
        }
    }
}
