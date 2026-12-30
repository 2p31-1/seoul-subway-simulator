//! src/seoul/network.ts
use super::gyeongin_platforms::gyeongin_platform;
use super::gyeongin_profile::fit_gyeongin_profile;
use super::line1_profile::fit_surface_profile;
use super::daebang_profile::fit_daebang;
use super::guro_profile::{fit_guro_profile, guro_alignment, guro_local};
use super::map::l1::{SOUTH_TURN, SOUTH_TURN_FAST, Stance, own_roads, road_kind, south_turn};
use super::lanes::share_track;
use super::rail_curves::join_express_leg;
use super::rail_map::{fit_roads, grade_roads, over_roads};
use super::seongsu::{MARKER, Roads, seongsu_profile};
use super::service::{Booking, Call, Run, apply_booking};
use super::stock::{seoul_label, stock};
use super::trunk::{REFUGE, join_trunks, over_trunks};
use super::track_spacing::{JUNGNANG_FORK, fit_sections, loop_station};
use super::yongsan_profile::{align_ramp, yongsan_profile};
use crate::scene::lane_station::Guests;
use crate::scene::other_lines::Others;
use crate::course::{Course, HanCrossing, Track, TrackStop, Tracks};
use crate::js::hypot;
use crate::lines::{Dir, Journey, Line, Network, Point, Stop, smoothstep};
use crate::train::fleet::get_train_spec;
use serde::de::{Deserializer, MapAccess, Visitor};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, OnceLock, Weak};

pub type XY = [f64; 2];
/// The path between each pair of neighbouring stops.
pub type Legs = Vec<Vec<XY>>;
/// The legs that differ from the local roads, and the first they replace.
pub type Alignment = [(usize, Legs); 2];
#[derive(Clone, Debug, Deserialize)]
pub struct Label {
    pub code: String,
    pub name: String,
    pub en: String,
}
/// One line of `native/assets/data/seoul.json`.
#[derive(Clone, Debug, Deserialize)]
pub struct Route {
    pub stops: Vec<Label>,
    pub forward: Legs,
    pub back: Legs,
    pub sections: Option<Vec<String>>,
    pub fast: Option<Alignment>,
    pub limited: Option<Alignment>,
    pub north: Option<Alignment>,
    pub south: Option<Alignment>,
}
pub struct Database {
    /// In the order of the file.
    routes: Vec<(String, Route)>,
    /// K2 and K2S in directions 1 and -1, for the junction at Seongsu.
    seongsu: OnceLock<[Arc<Course>; 4]>,
    /// The local trains of the lines whose rails others share, by code.
    trunks: Kept<[Arc<Course>; 2]>,
    /// 다른 열차가 옆 선로를 재는 급행의 선형. 하나를 만드는 데 몇 초가 걸려 한 번만 만든다.
    expresses: Kept<Arc<Course>>,
}
/// 이름마다 한 번만 만드는 값. 만드는 동안 다른 이름은 막지 않고, 같은 이름을 찾는 스레드만 기다린다.
struct Kept<T>(Mutex<HashMap<String, Arc<OnceLock<T>>>>);
impl<T> Default for Kept<T> {
    fn default() -> Self {
        Self(Mutex::default())
    }
}
impl<T: Clone> Kept<T> {
    fn get(&self, key: &str, make: impl FnOnce() -> T) -> T {
        let slot = self.0.lock().unwrap().entry(key.into()).or_default().clone();
        slot.get_or_init(make).clone()
    }
}
impl Database {
    /// `json` is the contents of `native/assets/data/seoul.json`.
    pub fn read(json: &[u8]) -> serde_json::Result<Arc<Self>> {
        struct InOrder(Vec<(String, Route)>);
        impl<'de> Deserialize<'de> for InOrder {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                struct Entries;
                impl<'de> Visitor<'de> for Entries {
                    type Value = InOrder;
                    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                        f.write_str("routes by code")
                    }
                    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<InOrder, A::Error> {
                        let mut list = vec![];
                        while let Some(entry) = map.next_entry()? {
                            list.push(entry);
                        }
                        Ok(InOrder(list))
                    }
                }
                d.deserialize_map(Entries)
            }
        }
        let InOrder(routes) = serde_json::from_slice(json)?;
        Ok(Arc::new(Self { routes, seongsu: OnceLock::new(), trunks: Kept::default(), expresses: Kept::default() }))
    }
    pub fn route(&self, key: &str) -> &Route {
        &self.routes.iter().find(|r| r.0 == key).unwrap_or_else(|| panic!("no route {key}")).1
    }
    /// Both directions of the line that others share the rails of (seoul/trunk.rs).
    pub fn trunk(self: &Arc<Self>, key: &str) -> [Arc<Course>; 2] {
        // 줄기가 다른 줄기 위를 달리기도 하지만 서로 물고 돌지는 않는다.
        self.trunks.get(key, || {
            let laid = depart(self, key, 0, 1., None, None, true, true);
            [1., -1.].map(|dir| laid.course(dir))
        })
    }
    fn seongsu(self: &Arc<Self>) -> [Arc<Course>; 4] {
        let build = || {
            let pair = |key: &str| {
                let laid = depart(self, key, 0, 1., None, None, super::map::on(key), false);
                [1., -1.].map(|dir| laid.course(dir))
            };
            let ([a, b], [c, d]) = (pair("K2"), pair("K2S"));
            [a, b, c, d]
        };
        self.seongsu.get_or_init(build).clone()
    }
}

static PORTALS: LazyLock<HashMap<String, Vec<f64>>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../data/portals.json")).expect("tunnel portals"));
/// The Sinjeong branch passes below the two roads of the loop beyond Sindorim
/// (OSM way 1212976943, tagged a layer below them). How far from the stop it is at its lowest,
/// and by how much. Both are estimates.
pub const SINJEONG_DIVE: [f64; 2] = [290., 6.5];
/// The published rail level there.
const SINDORIM_RAIL: f64 = -0.72;
/// Low points of a tunnel under a valley, from scripts/seoul/tunnel-dips.mjs.
static VALLEYS: LazyLock<HashMap<String, Vec<[f64; 2]>>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../data/tunnel-dips.json")).expect("tunnel dips"));
/// The land beside open cuts between two stations, from scripts/seoul/surface-levels.mjs.
static SURFACES: LazyLock<HashMap<String, Vec<[f64; 2]>>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../data/surface-levels.json")).expect("surface levels"));
/// Forward and reverse by service and station code. See docs/seoul-platform-numbers.md.
static PLATFORM_NUMBERS: LazyLock<HashMap<String, [Option<u32>; 2]>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../data/platform-numbers.json")).expect("station platform numbers")
});
/// The platform of the trains one way at a station, where the table has it.
pub fn platform_number(key: &str, code: &str, down: bool) -> Option<u32> {
    PLATFORM_NUMBERS.get(&format!("{key} {code}"))?[if down { 0 } else { 1 }]
}
/// Platforms outside two or more through roads, as at Dongtan.
fn through_section(section: &str) -> bool {
    let middle = section.strip_prefix("PR").and_then(|s| s.strip_suffix("RP"));
    middle.is_some_and(|roads| !roads.is_empty() && roads.bytes().all(|b| b == b'T'))
}
/// Ground, published rail height, and 1 for an island or 0 for side platforms.
static HEIGHTS: LazyLock<HashMap<String, Vec<f64>>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../data/height.json")).expect("station heights"));
/// The published rail level of a station. The key is the number of the line and the name.
pub fn published_rail(station: &str) -> Option<f64> {
    HEIGHTS.get(station)?.get(1).copied()
}
// The Gyeongwon line follows the river bank, including three grade crossings.
// Estimated rail levels from the surrounding bare terrain and filmed roads.
// At Oksu allow for the lower deck beneath the separate Line 3 bridge.
fn gyeongwon_level(code: &str) -> Option<f64> {
    Some(match code {
        "K111" => 18.9,
        "K112" => 20.8,
        "K113" => 17.9,
        "K114" => 16.1,
        "K115" => 16.6,
        "K116" => 22.3,
        _ => return None,
    })
}
/// The U Line passes over Line 1 at Hoeryong, where its platforms span the
/// tracks, and again between Heungseon and Uijeongbu Jungang. Extra height of
/// the viaduct leaves 7.5 m between the rails, an estimate for wires and deck.
/// Incheon Line 2 crosses over the airport line 83 m before Geomam (OSM layer 2,
/// photo 46867). The frames of the feeders there reach 8.25 m above the rails and
/// the deck reaches 1.56 m below its own, over four tracks that it crosses while it
/// still climbs. An estimate too. The platforms then lie 14.6 m over the street;
/// in photo 27909 they look 15 to 17 m high.
/// The hall of Incheon Nonhyeon hangs over two carriageways, level with the
/// pavements beside them (photo 25256). Measured there against a car, its underside is
/// some 5.2 m over the street, an estimate. The rails are 5.16 m above that underside.
fn viaduct(key: &str, code: &str) -> f64 {
    match code {
        "I207" if key == "Kb" => 7.,
        "K262" if key == "Kd" => 3.,
        "U111" if key.starts_with("Kj") => 5.5,
        "U117" if key.starts_with("Kj") => 6.,
        _ => 0.,
    }
}
/// Code, title, and the station a new player starts from.
pub const ROUTES: [(&str, &str, &str); 38] = [
    ("K1", "경원·경인선  /  연천 ↔ 인천", "서울역"),
    ("K1S", "경원·경부·장항선  /  연천 ↔ 신창", "용산"),
    ("K1D", "서동탄 지선  /  의정부 ↔ 서동탄", "병점"),
    ("K1G", "광명 셔틀  /  영등포 ↔ 광명", "영등포"),
    ("K2", "을지로순환선", "강남"),
    ("K2S", "성수 지선  /  성수 ↔ 신설동", "성수"),
    ("K2D", "신정 지선  /  신도림 ↔ 까치산", "신도림"),
    ("K3", "대화 ↔ 오금", "옥수"),
    ("K4", "진접 ↔ 오이도", "이촌"),
    ("K5", "본선  /  방화 ↔ 하남검단산", "여의도"),
    ("K5M", "마천 지선  /  방화 ↔ 마천", "강동"),
    ("K6", "응암순환 ↔ 신내", "응암"),
    ("K7", "장암 ↔ 석남", "자양"),
    ("K8", "별내 ↔ 모란", "별내"),
    ("K9", "일반  /  개화 ↔ 중앙보훈병원", "김포공항"),
    ("K9X", "급행  /  김포공항 ↔ 중앙보훈병원", "김포공항"),
    ("Ka", "검단호수공원 ↔ 송도달빛축제공원", "계양"),
    ("Kb", "검단오류 ↔ 운연", "검암"),
    ("Kc", "문산 ↔ 지평", "용산"),
    ("Kd", "청량리 ↔ 인천", "수원"),
    ("Ke", "서울역 ↔ 인천공항2터미널", "검암"),
    ("Kf", "청량리 ↔ 춘천", "가평"),
    ("Kg", "신사 ↔ 광교", "강남"),
    ("Kh", "판교 ↔ 여주", "판교"),
    ("Ki", "일산 ↔ 원시", "일산"),
    ("Kj", "발곡 ↔ 탑석", "발곡"),
    ("Kk", "기흥 ↔ 전대·에버랜드", "기흥"),
    ("Kl", "북한산우이 ↔ 신설동", "북한산우이"),
    ("Km", "양촌 ↔ 김포공항", "양촌"),
    ("Kn", "샛강 ↔ 관악산", "샛강"),
    ("KjD", "발곡 ↔ 차량기지임시승강장", "탑석"),
    ("Kp", "관광  /  인천공항1터미널 ↔ 용유", "인천공항1터미널"),
    ("Ko", "운정중앙 ↔ 서울역", "운정중앙"),
    ("KcS", "경의선  /  문산 ↔ 서울역", "문산"),
    ("KcN", "문산 ↔ 임진강", "문산"),
    ("KcD", "임진강 ↔ 도라산 · 체험", "임진강"),
    ("KfG", "망우선  /  광운대 ↔ 춘천", "광운대"),
    ("KoS", "수서 ↔ 동탄", "수서"),
];
#[rustfmt::skip]
const EXPRESS: [&str; 16] = [
    "김포공항", "마곡나루", "가양", "염창", "당산", "여의도", "노량진", "동작", "고속터미널", "신논현", "선정릉", "봉은사",
    "종합운동장", "석촌", "올림픽공원", "중앙보훈병원",
];
pub fn boardable(key: &str, name: &str) -> bool {
    key != "K9X" || EXPRESS.contains(&name)
}
#[rustfmt::skip]
const ISLANDS: [&str; 29] = [
    "석계", "서울역", "종각", "종로3가", "종로5가", "청량리", "용산", "구로", "병점", "수원", "인천", "천안", "신창", "강남", "신도림",
    "성수", "대화", "구파발", "고속터미널", "동작", "사당", "김포공항", "여의도", "신논현", "올림픽공원", "연천", "응암", "신내", "모란",
];

/// The platform state anchors the tunnel tags near each end of the leg.
/// `line` is the first two letters of the code.
fn open_air(line: &str, code: &str, name: &str) -> bool {
    let digits = code.bytes().take_while(u8::is_ascii_digit).count();
    let n: i32 = code[..digits].parse().unwrap_or(-1);
    match line {
        "K1" => !(124..=133).contains(&n) && code != "P144-1",
        "K2" => {
            (209..=215).contains(&n) && code != "211-3" && code != "211-4" || (231..=233).contains(&n) && !code.contains('-') || n == 237
        }
        "K3" => matches!(n, 314 | 316 | 319 | 335),
        "K4" => (409..=412).contains(&n) || n == 431 || n >= 443,
        "K6" => n == 648,
        "K7" => matches!(n, 709 | 710 | 728),
        "K8" => n == 821,
        "K9" => n == 901,
        "Ka" => matches!(name, "계양" | "귤현"),
        "Kb" => matches!(name, "검단오류" | "왕길" | "검바위" | "검암" | "인천대공원"),
        "Kc" => !matches!(name, "홍대입구" | "가좌" | "서강대" | "공덕" | "효창공원앞"),
        "Kd" => {
            let outer = code.strip_prefix("K2").filter(|n| n.len() == 2).and_then(|n| n.parse::<u32>().ok());
            matches!(name, "청량리" | "왕십리" | "죽전") || outer.is_some_and(|n| (48..=67).contains(&n))
        }
        "Ke" => matches!(name, "계양" | "검암" | "청라국제도시" | "영종" | "운서"),
        "Kp" | "Kf" | "Kj" | "Kk" => true,
        "Kh" => !matches!(name, "판교" | "성남" | "이매" | "초월"),
        "Ki" => matches!(name, "일산" | "풍산" | "백마" | "곡산" | "대곡" | "능곡"),
        "Kg" => name == "광교",
        "Km" => name == "양촌",
        _ => false,
    }
}
/// Fractions of the leg over water.
fn crossing(from: &str, to: &str) -> Option<[f64; 2]> {
    Some(match (from, to) {
        ("용산", "노량진") => [0.309, 0.72],
        ("강변", "잠실나루") => [0.19, 0.78],
        ("당산", "합정") => [0.17, 0.71],
        ("운길산", "양수") => [0.21, 0.74],
        // OSM ways 634647642 / 273311554 and 634647657 / 591313380 include
        // the dry approach. Allow for spans() extending each end by 20.4 m
        // and stop short of the nearer tunnel mouth on the reverse track.
        ("가평", "굴봉산") => [0.083, 0.424],
        ("옥수", "압구정") => [0.08, 0.64],
        ("이촌", "동작") => [0.39, 0.89],
        ("자양", "청담") => [0.07, 0.45],
        _ => return None,
    })
}
fn last<T: Copy>(list: &[T]) -> T {
    *list.last().expect("empty path")
}
/// 정차 노드가 승강장 끝에 있는 종점과, 거기서 승강장의 가운데까지의 거리.
/// 두 방향의 노드 사이의 절반이다. 신창, 신설동, 오이도는 OSM 승강장의 가운데와 7 m 안에서 맞는다.
// Seongnam has no mapped platform (OSM nodes 8754538368 and 8754538369). The middle
// lies within 4 m of that of exits 4 to 7.
// 성수의 99 m는 추정이다. 앞머리 너머로 승강장이 이어지는 사진과 어긋나지 않지만, 몇 m인지는 모른다.
const TERMINAL_CENTRES: [(&str, &str, f64); 6] = [
    ("K1S", "신창", 104.9),
    ("K2S", "성수", MARKER),
    ("K2S", "신설동", 97.6),
    ("K4", "진접", 129.7),
    ("K4", "오이도", 95.9),
    ("K7", "석남", 98.6),
];
fn terminal_centre(key: &str, name: &str) -> Option<f64> {
    TERMINAL_CENTRES.iter().find(|t| t.0 == key && t.1 == name).map(|t| t.2)
}
/// OSM의 정차점이 실제 승강장의 가운데에서 벗어난 역과, 옮길 거리(m, 하행의 진행 방향이 +).
/// 김포공항은 9호선 도면(A-102, 정거장 중심 X11)에서 5호선 선로가 중심의 서쪽 126 m를 지나는데 지도의
/// 정차점에서는 14 m다. 이렇게 옮기면 도면의 거리표(STA)로 셈한 다른 역의 어긋남이 출구 무리의 가운데와
/// 맞는다(가양 -105와 -107 m, 염창 -58과 -78, 여의도 23과 22). 공항시장은 그 거리표의 값이다.
/// 증미(908)는 거리표가 -98, 출구가 -17 m로 서로 달라 지도의 정차점에 둔다.
const RECENTRED: [(&str, &str, f64); 5] =
    [("K9", "902", 112.), ("K9", "903", 59.), ("K9", "907", -105.), ("K9", "910", -58.), ("Ke", "A05", -112.)];
fn recentred(key: &str, code: &str) -> Option<f64> {
    let source = if key == "K9X" { "K9" } else { key };
    RECENTRED.iter().find(|t| t.0 == source && t.1 == code).map(|t| t.2)
}
/// 들어오는 열차의 선로를 끝에서 `m`만큼 자른다.
fn stop_short(leg: &mut Vec<XY>, mut m: f64) {
    loop {
        let n = leg.len();
        let ([x, z], [u, v]) = (leg[n - 1], leg[n - 2]);
        let run = hypot(&[u - x, v - z]);
        if run > m || n == 2 {
            leg[n - 1] = [x + (u - x) * m / run, z + (v - z) * m / run];
            return;
        }
        m -= run;
        leg.pop();
    }
}
/// 나가는 열차의 선로를 앞으로 `m`만큼 곧게 늘인다.
fn start_back(leg: &mut Vec<XY>, m: f64) {
    let ([x, z], [u, v]) = (leg[0], leg[1]);
    let run = hypot(&[x - u, z - v]);
    leg.insert(0, [x + (x - u) * m / run, z + (z - v) * m / run]);
}
fn trace(legs: &Legs) -> (Vec<Point>, Vec<f64>) {
    let mut path: Vec<Point> = Vec::with_capacity(legs.iter().map(Vec::len).sum());
    let mut distances = vec![0.];
    let mut d = 0.;
    for leg in legs {
        for [x, z] in leg {
            if let Some(p) = path.last() {
                let gap = hypot(&[x - p[0], z - p[1]]);
                if gap < 0.01 {
                    continue;
                }
                d += gap;
            }
            path.push([*x, *z, d]);
        }
        distances.push(d);
    }
    (path, distances)
}
// On a closed line the selected departure is also a through platform.
// Cut the same polyline at its projected centre, retaining every bend and
// the original survey markers used for portal fractions on the two legs.
fn centre_loop(path: &mut Vec<Point>, distances: &mut [f64], markers: &mut [f64]) {
    let shift = distances[0];
    let length = *markers.last().unwrap();
    distances[0] = 0.;
    if shift.abs() < 1e-6 {
        return;
    }
    let cut = if shift < 0. { length + shift } else { shift };
    let j = path.partition_point(|p| p[2] < cut);
    let ([x, z, a], [u, v, b]) = (path[j - 1], path[j]);
    let t = (cut - a) / (b - a);
    let (cx, cz) = (x + (u - x) * t, z + (v - z) * t);
    path.pop();
    path.rotate_left(j);
    for p in path.iter_mut() {
        p[2] += if p[2] < cut { length - cut } else { -cut };
    }
    path.retain(|p| p[2] > 1e-6 && p[2] < length - 1e-6);
    path.insert(0, [cx, cz, 0.]);
    path.push([cx, cz, length]);
    let last = distances.len() - 1;
    for d in &mut distances[1..last] {
        *d -= shift;
    }
    for m in markers {
        *m -= shift;
    }
}
/// The station relation follows the outside platform roads. For a booked
/// non-stop run, splice in the inner Jungang mains between the same switches
/// (OSM 405047359/361). Keep the map pin and the source database unchanged.
/// `j` is the place of Jungnang among the stops.
fn jungnang_main(legs: &Legs, j: usize, dir: Dir) -> Legs {
    let down = dir == 1.;
    let main: [XY; 6] = if down {
        [[8530.4, -3174.4], [8566.6, -3184.5], [8683.5, -3216.4], [8786.3, -3244.6], [8828.1, -3255.5], [8872., -3266.4]]
    } else {
        [[8873.2, -3262.4], [8829.6, -3251.5], [8787.6, -3239.8], [8684.8, -3212.1], [8567.9, -3180.4], [8531.4, -3170.8]]
    };
    let mid = if down { 2 } else { 3 };
    let (west, east) = if down { (8505., 8914.5) } else { (8506.3, 8915.5) };
    let before = legs[j - 1].iter().copied().filter(|p| if down { p[0] <= west } else { p[0] >= east });
    let after = legs[j].iter().copied().filter(|p| if down { p[0] >= east } else { p[0] <= west });
    let mut result = legs.clone();
    result[j - 1] = before.chain(main[..=mid].iter().copied()).collect();
    result[j] = main[mid..].iter().copied().chain(after).collect();
    result
}
/// `code` as a number between `from` and `to`, after `prefix`.
fn numbered(code: &str, prefix: &str, from: u32, to: u32) -> bool {
    let n = code.strip_prefix(prefix).filter(|n| n.len() == 3).and_then(|n| n.parse::<u32>().ok());
    n.is_some_and(|n| (from..=to).contains(&n))
}

/// What the timetable says about the train, as far as it selects the roads.
struct Working<'a> {
    fast: bool,
    kind: Option<&'a str>,
    pass_jungnang: bool,
    /// Stops whose place comes from the trunk, on the way down.
    fixed: Vec<bool>,
    /// Stations where this train lets an express pass, on the loop outside the mains.
    waits: Vec<String>,
    /// Stations where this train is on a road of its own, the side of its doors there and the platform.
    stances: Vec<Stance>,
}
fn track(line: &Line, dir: Dir, legs: &Legs, sections: &HashMap<&str, &str>, working: &Working) -> Track {
    let &Working { fast, kind, pass_jungnang, ref fixed, ref waits, ref stances } = working;
    let key = line.code.as_str();
    // Lines not on the shared map yet keep the layout they had.
    let on = line.shared;
    let down = dir == 1.;
    let labels: Vec<&Stop> = if down { line.stops.iter().collect() } else { line.stops.iter().rev().collect() };
    let (k1, kc, kh, ke) = (key.starts_with("K1"), key == "Kc", key == "Kh", key == "Ke");
    let nine = key.starts_with("K9");
    let seoul_express = kind == Some("서울 급행");
    // The Yongsan–Guro shuttle is listed under all three branches. A
    // Cheongnyangni express also stops here, but on the local pair (D).
    let gyeongin_road = fast && key == "K1" || matches!(kind, Some("일반·급행선" | SOUTH_TURN | SOUTH_TURN_FAST));
    let find = |code: &str| labels.iter().position(|s| s.code == code);
    let mut legs = std::borrow::Cow::Borrowed(legs);
    if pass_jungnang {
        let i = find("K119").expect("no Jungnang");
        // A trunk already says where its mains lie (seoul/map/east.rs).
        if !(down && fixed[i]) {
            legs = std::borrow::Cow::Owned(jungnang_main(&legs, i, dir));
        }
    }
    // Before the chainage, so that a train measures the same on the points of a trunk.
    if kc {
        legs.to_mut().iter_mut().flatten().for_each(|[x, z]| align_ramp(x, z));
    }
    if key == "K1D" && on && down && line.stops.last().is_some_and(|s| s.code == "P157-1") {
        super::map::l1::into_seodongtan(legs.to_mut().last_mut().expect("no legs"));
    }
    let (mut path, mut distances) = trace(&legs);
    // At Yeoju the mapped stop nodes are 78 m apart, each at the leading cab of
    // a four-car train in the middle of the island (OSM 628199084 and 628199087).
    // Both trains stop there, 40.9 m short of the node of the arriving one.
    // Moving the first point changes chainage for every subsequent point.
    if kh {
        let n = path.len();
        let (end, inner) = if down { (n - 1, path[n - 2]) } else { (0, path[1]) };
        let shift = if down { 40.9 } else { -37.1 };
        let [x, z, _] = path[end];
        let fraction = shift / hypot(&[inner[0] - x, inner[1] - z]);
        path[end][0] += fraction * (inner[0] - x);
        path[end][1] += fraction * (inner[1] - z);
        for p in &mut path[if down { n - 1 } else { 1 }..] {
            p[2] -= shift;
        }
        let first = if down { distances.len() - 1 } else { 1 };
        for d in &mut distances[first..] {
            *d -= shift;
        }
    }
    let mut markers = distances.clone();
    // The survey fractions of the last leg are those between the nodes.
    if kh {
        if down {
            *markers.last_mut().expect("no stops") += 40.9;
        } else {
            markers[0] = 37.1;
        }
    }
    if on {
        if let Some(m) = terminal_centre(key, &labels[0].name) {
            markers[0] += m;
        }
        if let Some(m) = terminal_centre(key, &labels[labels.len() - 1].name) {
            *markers.last_mut().expect("no stops") += m;
        }
    }
    // A stop_position at the leading end of a train is not the centre of
    // its platform. Project the shared map pin back onto each physical rail,
    // restricting the search window so a neighbouring line cannot win.
    if key != "K6" {
        let first = if key == "K2" { 0 } else { 1 };
        for index in (first..labels.len() - 1).filter(|&i| !(down && fixed[i])) {
            let stop = labels[index];
            let lap = if index == 0 { markers[markers.len() - 1] } else { 0. };
            let previous = if index == 0 { markers[markers.len() - 2] - lap } else { distances[index - 1] };
            let target = distances[index];
            let mut best = f64::INFINITY;
            for w in path.windows(2) {
                let ([x, z, a], [u, v, b]) = (w[0], w[1]);
                // At the loop seam the approaching rail has negative chainage.
                let wrap = if a > lap / 2. { lap } else { 0. };
                if b - wrap < target - 235. || a - wrap > target + 235. {
                    continue;
                }
                let t = (((stop.x - x) * (u - x) + (stop.y - z) * (v - z)) / ((b - a) * (b - a))).min(1.).max(0.);
                let error = hypot(&[x + (u - x) * t - stop.x, z + (v - z) * t - stop.y]);
                let projected = a + t * (b - a) - wrap;
                if error < best
                    && error < 45.
                    && (projected - target).abs() < 216.
                    && projected - previous > 320.
                    && markers[index + 1] - projected > 320.
                {
                    best = error;
                    distances[index] = projected;
                }
            }
        }
    }
    // Places where the middle between the mapped stop nodes is not that of the
    // platforms. The island of platforms 2 and 3 at Haengsin and Gangmae is one for
    // both pairs, so its trains stop abreast of those for Yongsan. The mapped nodes
    // lie 4.1 and 0.3 m apart. At Cheonan platforms 5 and 8 (OSM 624352464 and
    // 624352475) are centred 63 m south of the nodes. Trains of ten cars fit the mapped
    // platforms of Hwaseo (494331226, 494331224) only 16 to 29 m south of them, and those of
    // Byeongjeom (476267020, 624413028) 28 to 37 m: both stop at the middle of that. At Osan
    // College (624401434, 624401433) the platforms are 205 m long and centred 10.3 m south of
    // the nodes. The map is the only evidence for the four, so they are estimates.
    const HWASEO: XY = [1040.8, 31308.5];
    const BYEONGJEOM: XY = [4895.1, 39871.3];
    const OSAN_COLLEGE: XY = [7522.4, 44023.2];
    let abreast: &[(&str, XY)] = match key {
        "KcS" if on => &[("K316", [-6871.06, -1273.2]), ("K318", [-9690.92, -4080.])],
        "K1S" => &[("P154", HWASEO), ("P157", BYEONGJEOM), ("P159", OSAN_COLLEGE), ("P169", [14891.9, 83867.1])],
        "K1D" => &[("P154", HWASEO), ("P157", BYEONGJEOM)],
        _ => &[],
    };
    for &(code, [x, z]) in abreast {
        let index = find(code).expect("a stop with a place of its own");
        let near = path.windows(2).filter_map(|w| {
            let ([p, q, a], [u, v, b]) = (w[0], w[1]);
            let t = (((x - p) * (u - p) + (z - q) * (v - q)) / ((b - a) * (b - a))).clamp(0., 1.);
            let away = hypot(&[p + (u - p) * t - x, q + (v - q) * t - z]);
            (away < 45.).then_some((away, a + t * (b - a)))
        });
        distances[index] = near.min_by(|p, q| p.0.total_cmp(&q.0)).expect("a road beside that place").1;
    }
    if key == "K2" {
        centre_loop(&mut path, &mut distances, &mut markers);
    }
    if on && key == "K7" && labels[if down { 0 } else { labels.len() - 1 }].code == "709" {
        super::map::jangam::extend(&mut path, down);
    }
    if on && key == "K6" && labels[if down { labels.len() - 1 } else { 0 }].code == "648" {
        super::map::sinnae::extend(&mut path, down);
    }
    if key == "K1G"
        && let Some(sindorim) = find("140")
        && sindorim > 0
        && sindorim < distances.len() - 1
    {
        distances[sindorim] += if down && fixed[sindorim] { 0. } else { 85. * dir };
    }
    if key == "K1G"
        && let Some(guro) = find("141").filter(|&i| down && fixed[i])
    {
        distances[guro] += super::map::SHUTTLE_STOP;
    }
    // Heights and water along a leg were read as fractions between the mapped stops.
    let mut surveyed = distances.clone();
    // 종점을 승강장의 가운데로 옮긴 만큼 되돌린다. 그대로 두면 신창 앞의 땅 높이가 굴 어귀에서 62 m 밀려, 옹벽이 땅보다 높이 선다.
    if on {
        if let Some(m) = terminal_centre(key, &labels[0].name) {
            surveyed[0] += m;
        }
        if let Some(m) = terminal_centre(key, &labels[labels.len() - 1].name) {
            *surveyed.last_mut().expect("no stops") += m;
        }
    }
    if on {
        for i in (0..labels.len()).filter(|&i| !(down && fixed[i])) {
            distances[i] += recentred(key, &labels[i].code).map_or(0., |m| m * dir);
        }
    }
    // A mountain tunnel on Gyeongchun or Gyeonggang is still a mainline
    // section. Keep the same rolling stock cap and curve advisory as outside.
    // The Shinbundang Line is a tunnel but for 700 m, so its 90 km/h is that of the tunnel.
    let tunnel_limit = if matches!(key.as_bytes()[1], b'o' | b'e' | b'f' | b'g' | b'h') { line.max } else { line.max.min(80.) };
    let mut zones: Vec<[f64; 3]> = vec![];
    let mut profile: Vec<[f64; 3]> = vec![];
    let mut water: Vec<[f64; 2]> = vec![];
    let mut surface: Vec<Vec<[f64; 2]>> = vec![];
    let mut han = None;
    let is_outside =
        |s: &&Stop| key == "KcS" && s.name == "가좌" || seoul_express && s.name == "서울역" || open_air(&key[..2], &s.code, &s.name);
    let outside: Vec<bool> = labels.iter().map(is_outside).collect();
    let half_train = line.train.length * line.train.count / 2.;
    let mut stops: Vec<TrackStop> = Vec::with_capacity(labels.len());
    for (j, label) in labels.iter().enumerate() {
        let (name, code) = (label.name.as_str(), label.code.as_str());
        let d = distances[j];
        let i = if down { j } else { labels.len() - 1 - j };
        let height = HEIGHTS.get(&format!("{}{name}", &key[1..2])).unwrap_or_else(|| panic!("no height for {key} {name}"));
        let (terrain, recorded, shape) = (height[0], height.get(1).copied(), height.get(2));
        // The station pin is on top of the department store. Sample the open
        // yard on either side for the tracks underneath the concourse.
        let ydp = k1 && code == "139";
        let river = if kc { gyeongwon_level(code) } else { None };
        let on_river = |c: &str| river.is_some() && code == c;
        let oksu = on_river("K114");
        let ground = match river {
            _ if ydp => 15.5,
            _ if oksu => 10.5,
            // The street above Line 3's platforms. The height sampled at the pin of the
            // Bundang line is that of the hill to the south.
            _ if on && key == "Kd" && code == "K221" => 13.1,
            Some(river) => terrain.min(river - 1.2),
            None => terrain,
        };
        let rail = if seoul_express && name == "서울역" || key == "Kd" && name == "청량리" && !on { None } else { recorded };
        let sig = sections.get(code).map_or("", |s| s.trim_matches('T'));
        let gyeongin = key == "K1" && numbered(code, "", 142, 160);
        // Four roads as far as Dujeong, but for the junction at Byeongjeom. At Dujeong itself the
        // mains pass between the islands and the refuge roads end at turnouts of their own.
        let parallel = gyeongin || k1 && (numbered(code, "P", 142, 156) || on && numbered(code, "P", 158, 167));
        // Normalise each cross section relative to the player's road. The
        // local and fast trains may use opposite faces of the same island.
        // South of Byeongjeom the expresses keep to the local roads (OSM route relations).
        // Those of the Suin-Bundang Line have no roads of their own.
        // On the shared map those from the surface station of Seoul have the inner
        // pair as far as Suwon, where they stand on the roads of the others.
        let limited = on && seoul_express && numbered(code, "P", 142, 154);
        let inner = fast && !(on && key == "Kd") && (gyeongin || limited || !parallel && !(on && k1 && numbered(code, "P", 157, 177)));
        // Three roads at two platforms. A middle road between two islands
        // turns trains back. At Gangdong the trains from Hanam and Macheon use
        // the two faces of one island, trains to Jangam the near face at
        // Gwangmyeongsageori, and trains to Sinnae the far face at Saejeol.
        // The platforms opposite stand against the wall.
        let second = ["K5", "K6", "K7"].iter().any(|line| key.starts_with(line));
        // Suseo is the same towards Daehwa, with the third road behind the island.
        let mixed = second && matches!(name, "강동" | "광명사거리" | "새절") || key == "K3" && name == "수서";
        let isle = mixed && dir == if name == "새절" { 1. } else { -1. };
        // Three roads and two islands at International Business District. The doors of the trains
        // for Central Park open on the right (#4816, #6119, #29146), so these use the middle road
        // and leave the third behind the island on their right. That those for Songdo Moonlight
        // Festival Park keep to the outer road is an estimate, as no photograph shows it. OSM has
        // two roads 14 m apart: one island.
        let business = key == "Ka" && code == "I138";
        let mut siding = if business && !down {
            Some("behind")
        } else if second && sig == "RPRPR" || key == "Ka" && code == "I112" {
            Some("middle")
        } else if isle {
            Some(if key == "K5M" || name == "새절" { "beside" } else { "behind" })
        } else if sig == "XLPLX" || name == "군포" && !on || key == "K3" && name == "지축" && sig == "RRPRR" {
            Some("flank")
        } else if sig == "PLXXLP" || through_section(sig) || gyeongin && name == "구일" {
            Some(if inner { "bypass" } else { "through" })
        } else if gyeongin
            || sig.contains("SPRRPS")
            || sig == "RPRRPR"
            || sig == "RPSSPR"
            || sig.contains("LPXXPL")
            || sig.len() > 4 && sig.starts_with("SP") && sig.ends_with("PS")
            || name == "수원" && k1
        {
            Some(if inner { "inner" } else { "outer" })
        } else {
            None
        };
        // Gonjiam and Bubal use the centre pair, with a platform and an
        // outer siding on each side. Yeoju has one shared island.
        if kh && matches!(name, "곤지암" | "부발") {
            siding = Some("inner");
        }
        // The booked OSM ways on these lines are 3 to 9 m apart, so trains keep to
        // the middle pair and the outer faces are loops. At Handaeap the
        // two directions really are two islands apart. At Wangsimni they share
        // one island, and the other belongs to Kc.
        let middle_pair = matches!(key, "Kd" | "Kg");
        if middle_pair && siding == Some("outer") && code != "K251" {
            siding = if code == "K210" { None } else { Some("inner") };
        }
        // OSM 416550385/386: Seobinggo's booked tracks use the inner faces.
        // At Wangsimni 848399340 serves Kc. The next island belongs to Kd.
        let (seobinggo, wangsimni) = (on_river("K112"), on_river("K116"));
        if seobinggo {
            siding = Some("inner");
        }
        if wangsimni {
            siding = None;
        }
        // Gyeongui, Jungang and Gyeongchun trains call on the mains between two
        // islands. Only the refuge loops run round the outside (signs 2 and 3).
        let kcf = key.starts_with("Kc") || key.starts_with("Kf");
        if kcf && sig.contains("SPRRPS") {
            siding = Some("inner");
        }
        // Trains for Seoul Station keep to the middle pair here (sign 2 at Haengsin).
        if key == "KcS" && matches!(name, "행신" | "강매") {
            siding = Some("inner");
        }
        // Susaek: that pair has a platform on each outer side and no refuge
        // tracks (OSM 847197055 and 847197053).
        if key == "KcS" && name == "수색" && on {
            siding = None;
        }
        // Both directions share one face-to-face island at Hoegi, beside Line 1's.
        if kcf && name == "회기" {
            siding = None;
        }
        if key == "K2" && name == "성수" {
            siding = Some("inner");
        }
        // Three platforms and four roads at Sindorim. The loop has the island in
        // the middle, the branch and the trains from the depot the outer roads.
        if on && key == "K2" && name == "신도림" {
            siding = Some("flank");
        }
        // Jiksan and Dujeong: the Gyeongbu main runs between two islands.
        // Every train, express or not, stops at their outer faces.
        if key == "K1S" && matches!(name, "직산" | "두정") {
            siding = Some("outer");
        }
        // Line 4 calls at the inner pair of the double islands, platforms 2 and
        // 3. The booked ways are 3 to 5 m apart. Oido, where trains turn back,
        // keeps the outer roads. See docs/seoul-line34-platforms.md.
        if on && key == "K4" && code == "456" {
            siding = Some("outer");
        }
        // Commuter trains of the airport line use the inner pair, platforms 2
        // and 3. At Geomam the outer face was for the KTX.
        if on && ke && matches!(code, "A04" | "A07" | "A072") {
            siding = Some("inner");
        }
        // Line Seohae uses platforms 2 and 3 at Daegok, between those of Kc. At Baengma
        // and Neunggok it keeps to the two mains in the middle as well (OSM), and at Wonjong,
        // where the strips over the screen doors of both directions point left (402, 2882, 4914).
        if on && key == "Ki" && matches!(name, "대곡" | "백마" | "능곡" | "원종") {
            siding = Some("inner");
        }
        if key == "K4" && matches!(name, "산본" | "상록수" | "한대앞" | "안산" | "신길온천") {
            siding = Some("inner");
        }
        // Cheonan: Line 1 has platforms 5 and 8, the outer faces of two islands
        // 32 m apart. The Janghang line uses the inner faces.
        if key == "K1S" && name == "천안" {
            siding = Some("outer");
        }
        // Gunpo has two islands, and the local trains use their outer faces,
        // platforms 4 and 1 (four platforms on OSM and photographs).
        if on && k1 && name == "군포" {
            siding = Some(if inner { "inner" } else { "outer" });
        }
        // Osan, Seojeongni, Pyeongtaek and Seonghwan: the booked roads are the
        // inner faces of the high islands, with low ones for the Gyeongbu line
        // in between. Hwaseo has two Gyeongbu roads around a disused platform.
        if key == "K1S" && matches!(code, "P160" | "P163" | "P165" | "P166") || k1 && code == "P154" {
            siding = Some("through");
        }
        // Two islands north of Changdong. The booked OSM ways are 4 to 7 m apart,
        // so trains use the middle pair, platforms 2 and 3. The outer faces belong
        // to loops. Uijeongbu differs: its main roads are platform 1, the outer
        // face for Incheon, and platform 3, the inner face for Soyosan.
        // Baebang, Onyangoncheon and Sinchang: the same layout, with doors on
        // platforms 2 and 3 only.
        if k1 && matches!(code, "101" | "103" | "104" | "105" | "107" | "113" | "116")
            || key == "K1S" && matches!(code, "P174" | "P176" | "P177")
        {
            siding = Some("inner");
        }
        // Asan: Line 1 has platforms 1 and 4, the outer faces of two islands. The
        // Janghang line uses the inner faces.
        if key == "K1S" && code == "P172" {
            siding = Some("outer");
        }
        // A third road at the second face of the island for trains to Seoul, or to
        // Cheonan. The other direction has only its own road (OSM cross sections).
        let lone = on && k1 && matches!(name, "의정부" | "광운대" | "병점");
        if lone {
            siding = down.then_some("beside");
        } else if k1 && name == "의정부" {
            siding = Some(if down { "outer" } else { "inner" });
        }
        // Hoegi: Line 1 has an island of its own, west of the Gyeongui–Jungang one.
        if k1 && name == "회기" {
            siding = None;
        }
        // The Gyeongbu mains pass these stations away from the platforms of Line 1.
        if seoul_express && matches!(name, "남영" | "용산" | "노량진" | "신도림" | "구로" | "금정" | "화서") && on {
            siding = Some("bypass");
        }
        let jungnang = code == "K119";
        if jungnang {
            siding = Some(if pass_jungnang { "bypass" } else { "through" });
        }
        let jangam = key == "K7" && code == "709";
        // One road ends at one platform inside the depot hall at Sinnae.
        let sinnae = key == "K6" && code == "648";
        // The branch platform at Kkachisan has one road, towards that of Line 5.
        let kkachisan = on && key == "K2D" && code == "234-4";
        // One road and one platform on its north side (#29543, #4934, #31404).
        let uncheon = key == "KcN" && code == "K336";
        // Trains turn back on road 4, with the island on its north side (OSM
        // 623678728). Its other face has a railing (photograph 6006).
        let jipyeong = on && key == "Kc" && code == "K138";
        // The Gyeongchun and Suin–Bundang trains turn back on the two faces of
        // one island at Cheongnyangni, platforms 2 and 1 (OSM 623814227).
        let turnback = on && (key == "Kf" && code == "K117" || key == "Kd" && code == "K209");
        let dobongsan = key == "K7" && code == "710";
        let terminal = ke && matches!(code, "A10" | "A11");
        // At Gimpo Airport the two operators share an island on each level.
        // B3 serves central Seoul and B4 serves Gaehwa and Incheon Airport.
        let gimpo = nine && code == "902" || ke && code == "A05";
        let upper = if nine { down } else { !down };
        // Phases 1 and 2 of Line 9 were built for eight cars. Station drawings
        // (KONEPS 20240909598, file 15: A-411, 501, 711 and 803) dimension
        // 165 m, centred on the stop. Phase 3 is fitted out for six cars only.
        // Gaehwa's platform is offset from its stop, see platform_reach. Both
        // operators' gates at Gimpo Airport run from X00 to X22, 22 bays of
        // 7.5 m (A-102 and A-103).
        // The Gyeonggang line was built for six cars but runs four: cab video
        // y1SC3C0GhiI shows some 40 m of platform ahead of the stopped train at
        // Chowol. Take the open stations' mapped 144 m. Shinbundang's first
        // section has eight-car platforms for its six-car trains. Cab video
        // te6Zs1Dt26g (276, 408, 546 and 1119 s) shows about a car's length of
        // them ahead. Those from Migeum on end with the train.
        let eight_cars = gimpo
            || nine && code.parse::<u32>().is_ok_and(|n| (903..=930).contains(&n))
            || key == "Kg" && matches!(code, "D07" | "D08" | "D09" | "D11");
        let eungbong = on_river("K115");
        // The four-car shuttle calls at the platforms of ten-car trains. At
        // Guro it stops towards one end, see fit_guro_profile.
        let shuttle = key == "K1G" && !matches!(code, "139" | "141" | "P144-1");
        let platform_length = if seobinggo {
            Some(206.)
        } else if wangsimni {
            Some(230.)
        } else if eungbong {
            Some(240.)
        } else if oksu {
            Some(220.)
        } else if eight_cars {
            Some(165.)
        } else if shuttle {
            Some(210.)
        } else if kh && !outside[j] {
            Some(144.)
        } else if on && key == "Ki" && name == "능곡" {
            // The islands of the four-car trains are as long as the platforms of
            // the Gyeongui Line beside them, about 177 m (OSM 1382978272 and others).
            Some(170.)
        } else {
            None
        };
        // Yangpyeong and Yongmun: the metro has the outer two of four islands. Those between,
        // beside the through roads, belong to the expresses (split_side.rs).
        let beyond = on && key == "Kc" && matches!(code, "K135" | "K137");
        if beyond {
            siding = Some("through");
        }
        // Mangu: the trains back have a loop beside their through road, those out stand on
        // their main (seoul/map/through.rs, split_side.rs).
        let mangu = on && key == "Kc" && code == "K121";
        if mangu {
            siding = Some("through");
        }
        // The expresses that go past Jungnang go past these two as well, on the straight roads.
        // The one out at Mangu has the platform beside it.
        if on && key == "Kc" && pass_jungnang && !(mangu && down) && super::map::east::PASSED.contains(&code) {
            siding = Some("bypass");
        }
        // Dongtan: both platforms lie between the GTX, which has the outer roads, and the
        // high-speed roads in the middle, so the doors open towards the other track
        // (scene/stations/dongtan.rs). The strips over the screen doors name Seongnam on the
        // right where the trains leave and on the left where they end, and trains keep left:
        // https://m.blog.naver.com/digmon2001/223415114981
        let dongtan = on && key == "KoS" && code == "X111";
        if jangam || sinnae || kkachisan || uncheon || jipyeong || turnback || dobongsan || terminal || gimpo {
            siding = None;
        }
        if siding == Some("inner") && waits.iter().any(|w| w == name) {
            siding = Some("outer");
        }
        // 시발 열차와 병점의 각역 열차, 수원의 모든 열차(seoul/map/l1.rs의 `own_roads`).
        let stance = stances.iter().find(|s| on && s.down == down && s.name == name);
        siding = stance.and_then(|s| s.siding).or(siding);
        // Yongsan 3/4 and 5/6 face outwards from their respective track
        // pairs. Platforms 2–3 and 4–5 share islands, 6 has its own side.
        let yongsan = name == "용산" && k1 && !seoul_express;
        // The Jungang pair and the through road run between platform 1, against
        // the wall, and platform 2 (OSM 624089661 and 624089662).
        let riverside = key == "Kc" && code == "K110";
        // Only Line 1 has an island at Cheongnyangni.
        let cheongnyangni = kcf && name == "청량리";
        // Platforms 2 and 3 share one wide deck there. The other pair of
        // tracks and the side platform beyond are in stations/neighbour.rs.
        let aero_dmc = matches!(key, "Kc" | "KcS") && matches!(name, "한국항공대" | "디지털미디어시티");
        // Line 6 turns back over a one-way loop. Its five stations have one
        // track and one platform, on the left only at Bulgwang and Dokbawi.
        let looped = key == "K6" && loop_station(code);
        let left_doors = looped && matches!(code, "612" | "613");
        // Kwangwoon University: trains for Seoul share the island 2/3 (OSM
        // 624711397 and 425545580). Those from Seoul stop at side platform 1.
        // Hankuk Univ. of Foreign Studies has the same plan (#26741, #790).
        let gwangun = matches!(name, "광운대" | "외대앞") && k1 && dir == 1.;
        // Trains arrive at platform 4 on their left and leave from 2, on the island
        // between the two roads (split_side.rs).
        let chuncheon = on && key.starts_with("Kf") && code == "P140";
        // Sinjung-dong and Bucheon City Hall lie between two bores that run far
        // apart (docs/seoul-line7-tunnels.md). Both directions open their doors on
        // the left, onto an island with rooms down its middle.
        let apart = key == "K7" && matches!(code, "754" | "755");
        // Both directions of the Sinjeong branch use platform 3, beyond the road of
        // the loop for Mullae.
        let sinjeong = key == "K2D" && name == "신도림";
        // Both ways of the Seoul express use the road at platform 2 of the surface station
        // (the route relations of OSM share their ways as far as the scissors, map/l1.rs).
        let seoul_bay = on && seoul_express && name == "서울역";
        let shared_edge = on && sinjeong || seoul_bay;
        // Trains turn back at platform 1 of Balgok, on the road of the arrivals (map/solo.rs).
        let balgok = on && key == "Kj" && code == "U110";
        let island = if jangam
            || kkachisan
            || jipyeong
            || turnback
            || riverside
            || sinjeong
            || seoul_bay
            || balgok
            || dobongsan
            || yongsan
            || cheongnyangni
            || looped
            || siding == Some("behind")
            || mixed && !isle
            || lone && !down
            || nine && code == "925"
            || (chuncheon || beyond) && down
            || beyond && code == "K135"
        {
            // PRRPS: Sinnonhyeon's third track lies behind the Gaehwa-bound platform.
            false
        } else if gwangun
            || chuncheon
            || beyond
            || dongtan
            || key == "KcS" && name == "가좌"
            || wangsimni
            || key == "Kd" && code == "K210"
            || terminal
            || kh && name == "여주"
            || key == "Kk" && name == "기흥"
            || k1 && matches!(name, "남영" | "용산" | "회기")
        {
            true
        } else if let Some(siding) = siding {
            matches!(siding, "outer" | "flank" | "middle" | "beside")
        } else if let Some(shape) = shape {
            *shape == 1.
        } else {
            matches!(sig, "RPR" | "LPL" | "RPPR")
                || sig != "PRRP"
                    && match key {
                        "Kp" => code == "101",
                        "Km" => name == "구래",
                        "Ka" if matches!(code, "I116" | "I129" | "I132" | "I138") => true,
                        _ => ISLANDS.contains(&name),
                    }
        };
        let tunnel = !outside[j];
        let limit = |tunnel: bool| if tunnel { tunnel_limit } else { line.max };
        let flag = |tunnel: bool| if tunnel { 1. } else { 0. };
        let next = labels.get(j + 1).copied();
        if j == 0 {
            zones.push([0., flag(tunnel), limit(tunnel)]);
        }
        // Whether this leg joins two stations, in either direction.
        let between = |a: &str, b: &str| next.is_some_and(|n| name == a && n.name == b || name == b && n.name == a);
        if let Some(next) = next {
            let gap = distances[j + 1] - d;
            let (f, r) = (crossing(name, &next.name), crossing(&next.name, name));
            if k1 && between("용산", "노량진") {
                // OSM bridge endpoints. Platform stop_position nodes sit at opposite
                // ends of the platforms so fixed interstation fractions miss by >300 m.
                let (from, to) = if down { (d, distances[j + 1]) } else { (distances[j + 1], d) };
                let nearest = |x: f64, z: f64| {
                    let (mut best, mut at) = (f64::INFINITY, 0.);
                    for [u, v, s] in &path {
                        if *s < d || *s > d + gap {
                            continue;
                        }
                        let r = (u - x) * (u - x) + (v - z) * (v - z);
                        if r < best {
                            best = r;
                            at = *s;
                        }
                    }
                    at
                };
                let (north, south) = (nearest(-1908., 4695.), nearest(-2640., 5530.));
                let x = path.iter().find(|p| p[2] == north).expect("no north abutment")[0];
                // The service label alone cannot distinguish the Gyeongbu and
                // Gyeongin expresses. Read which of the six rails the path uses.
                // The points of a shared road no longer lie at the abutment.
                let known = on;
                let road = if known && seoul_express || !known && x < -1915. {
                    "main"
                } else if known && gyeongin_road || !known && x > -1903. {
                    "express"
                } else {
                    "local"
                };
                han = Some(HanCrossing { north, south, yongsan: from, noryangjin: to, road: road.into() });
                water.push([north.min(south), north.max(south)]);
            } else if let Some([a, b]) = f.or(r.map(|r| [1. - r[1], 1. - r[0]])) {
                let (d, gap) = (surveyed[j], surveyed[j + 1] - surveyed[j]);
                water.push([d + gap * a, d + gap * b]);
            }
            // Use the original leg endpoints for the survey fractions. Moving
            // a train's stop to the platform centre must not move tunnel mouths.
            let source = if key == "K9X" { "K9" } else { key };
            let mut marks = PORTALS.get(&format!("{source} {code} {}", next.code)).cloned();
            // The Choweol tunnel tag ends at the station building, before
            // the covered platforms. Cab views 8604 to 8606 show daylight right behind
            // the eastern end of the platforms, about 75 m from the stop.
            if let Some(marks) = marks.as_mut().filter(|_| kh) {
                if name == "초월" {
                    if next.name == "경기광주" {
                        marks.splice(..2, [1.]);
                    } else {
                        marks.splice(..1, [1., 0.0054]);
                    }
                }
                if next.name == "초월" {
                    if name == "경기광주" {
                        marks.pop();
                    } else {
                        marks.push(0.9742);
                    }
                }
            }
            // The bores beside Sinchon reach the platform ends on the road to Seoul
            // Station. Daylight is kept along the platforms, as on the other road.
            if let Some(marks) = marks.as_mut().filter(|_| key == "KcS") {
                if code == "P314" && marks[0] == 1. {
                    marks.splice(..1, [0., 0.]);
                }
                if next.code == "P314" && marks.len() % 2 == 0 {
                    marks.pop();
                }
            }
            let end = !outside[j + 1];
            let usable = |m: &Vec<f64>| m[0] == flag(tunnel) && (tunnel ^ ((m.len() - 1) % 2 == 1)) == end;
            if let Some(marks) = marks.filter(usable) {
                let clearance = half_train + 18.;
                let mut retained: Vec<f64> = vec![];
                for u in &marks[1..] {
                    let p = markers[j] + (markers[j + 1] - markers[j]) * u;
                    let x = (d + clearance).max(p).min(d + gap - clearance);
                    if retained.last().is_some_and(|last| x - last < 68.) {
                        retained.pop();
                    } else {
                        retained.push(x);
                    }
                }
                let mut state = tunnel;
                for p in retained {
                    state = !state;
                    zones.push([p, flag(state), limit(state)]);
                }
            } else if tunnel != end {
                let ratio = match (f.or(r), outside[j]) {
                    (None, _) => 0.5,
                    (_, true) => 0.73,
                    (_, false) => 0.27,
                };
                // 서울 급행의 선로는 승강장의 북쪽 끝에서 끝나고, 그 너머의 헛선로는 굴로 친다(map/l1.rs).
                let bay = on && seoul_express && between("시청", "서울역");
                let back = super::map::l1::BAY_BACK;
                let at = if !bay { d + gap * ratio } else if down { distances[j + 1] - back } else { d + back };
                zones.push([at, flag(end), limit(end)]);
            }
        }
        let gwangmyeong = key == "K1G" && code == "P144-1";
        let altitude = if seoul_bay {
            super::map::l1::SEOUL_LEVEL
        } else if gimpo {
            ground - if upper { 29.9 } else { 36.8 }
        } else if ydp {
            16.
        } else if let Some(level) = rail.or(river) {
            level
        } else {
            ground
                + if gwangmyeong {
                    -13.
                } else if name == "초월" {
                    -4.8
                } else if outside[j] {
                    6.5 + viaduct(key, code)
                } else if key.as_bytes()[1] == b'o' {
                    -45.
                } else {
                    // Underground stations lie 17 m down. Jangja Lake Park has a hall
                    // above its platforms, and the ground there leaves no room for it
                    // at 17. The depth is an estimate.
                    // Shinbundang's platforms at Migeum are below those of the
                    // Bundang line, 26 m down (Ajunews, 25 April 2018).
                    match (key, code) {
                        ("K8", "808") => -19.,
                        ("Kg", "D13") => -26.,
                        // The Seohae Line boards 83 m below the street at Gimpo Airport
                        // (Goyang Sinmun, 2023; itwiki.kr has 85 m), under Lines 5 and 9,
                        // the airport railroad and the Gimpo Goldline.
                        ("Ki", "S13") if on => -83.,
                        // It crosses under Line 7 at Bucheon Stadium. An estimate.
                        ("Ki", "S15") if on => -27.,
                        // At Incheon City Hall Line 2 (fourth basement) passes below Line 1
                        // (second basement), which needs room for its hall under the
                        // street. The metres are estimates.
                        ("Ka", "I124") => -23.,
                        ("Kb", "I221") => -39.,
                        // Both roads reach this level within the grade limit from
                        // the lower storey at Gimpo Airport. Estimated.
                        ("K9" | "K9X", "903") if on => -20.,
                        // Where two lines cross, the storeys are published (station
                        // articles on itwiki.kr) and the metres are estimates that keep
                        // one tunnel clear of the other. Line 9 lies right under Line 3
                        // at Express Bus Terminal and two storeys under Line 2 at Sports
                        // Complex. At Seonjeongneung it is two storeys above the Bundang line.
                        ("K9" | "K9X", "923") if on => -28.,
                        ("K9" | "K9X", "927") if on => -15.,
                        ("K9" | "K9X", "930") if on => -25.,
                        ("Kd", "K214") if on => -23.5,
                        // Two storeys below Line 3 at Suseo, and below its tunnel on
                        // the way there from Daemosan.
                        ("Kd", "K220") if on => -27.,
                        ("Kd", "K221") if on => -19.5,
                        // Bokjeong's Bundang platform lies one storey below that of
                        // Line 8, with a single flight between.
                        ("Kd", "K222") if on => -23.,
                        // The Gimpo line is on the fourth basement at Gimpo Airport and
                        // passes below Line 5 on the way there (itwiki.kr). At
                        // Bupyeong-gu Office Line 7 lies under Incheon Line 1, and at
                        // Seongnam it is 43 m below the street (namu.wiki). The metres
                        // of the first two are estimates.
                        ("Km", "G109") if on => -27.,
                        ("K7", "759") if on => -24.,
                        ("K7", "761") if on => -43.,
                        // Seoul Station's platform is 51.9 m down (press reports). The
                        // airport line is the lowest of the lines at each of the others.
                        ("Ke", "A01") if on => -53.,
                        ("Ke", "A02") if on => -39.,
                        ("Ke", "A03") if on => -29.,
                        ("Ke", "A04") if on => -22.,
                        ("Ke", "A042") if on => -24.5,
                        _ => -17.,
                    }
                }
        };
        let half = match platform_length {
            Some(length) => length / 2. + 4.,
            None if ydp => 400.,
            None if gwangmyeong => 300.,
            None if jungnang => 105.,
            None => half_train + 9.,
        };
        profile.push([d, altitude, half]);
        if let Some(next) = next {
            let far = distances[j + 1];
            let codes = |a: &str, b: &str| code == a && next.code == b || code == b && next.code == a;
            if kc && codes("K110", "K111") {
                // The Baekbin crossing (nodes 4077492290 and 4077486488) sits
                // below Hangang-daero, rather than up on the station embankment.
                profile.push([if code == "K110" { d + 648. } else { far - 655. }, 17.4, 12.]);
            }
            // Both routes occupy the same deck up to the Mangwoo crossover
            // (OSM 404546101). The intermediate rail height is an estimate.
            if codes("K119", "K120") {
                profile.push([if jungnang { d + JUNGNANG_FORK } else { far - JUNGNANG_FORK }, 30.3, 0.]);
            }
            if ke {
                // Heights are estimates. Distances are measured from the same station
                // on either track. spans() adds another 20.4 m at each abutment.
                let mut approach = |station: &str, start: f64, end: f64, levels: &[(f64, f64)]| {
                    let forward = name == station;
                    let at = |u: f64| if forward { d + u } else { far + -u };
                    let (a, b) = (at(start + 20.4), at(end - 20.4));
                    water.push([a.min(b), a.max(b)]);
                    let point = |(u, y): &(f64, f64)| [at(*u), *y, 0.];
                    if forward {
                        profile.extend(levels.iter().map(point));
                    } else {
                        profile.extend(levels.iter().rev().map(point));
                    }
                };
                if between("마곡나루", "디지털미디어시티") {
                    // OSM 484898237 / 484898240. The south portal is 382 m past
                    // the abutment. Leave the short covered section at Susaek intact.
                    let levels =
                        [(1016., 7.), (1400., 16.), (1870., 22.), (2600., 22.), (3800., 19.), (5150., 18.), (5810., 13.), (6850., 8.)];
                    approach("마곡나루", 1397., 3801., &levels);
                }
                if between("청라국제도시", "영종") {
                    approach("청라국제도시", 1670., 6090., &[(1670., 21.), (3650., 39.), (4200., 39.), (6090., 24.)]);
                }
            }
            // The Mangu line keeps to the street from Gwangun University to the
            // Jungnangcheon embankment, then runs above the roofs to Sangbong (window
            // view DRWXtPhUCZU 00:30–06:30). Heights are estimates from those views
            // and the 64 m DEM. Distances are from Gwangun University.
            if key == "KfG" && between("광운대", "상봉") {
                let levels = [[1350., 24.9], [2350., 24.2], [2760., 28.3], [3450., 29.4]];
                if name == "광운대" {
                    profile.extend(levels.map(|[u, y]| [d + u, y, 0.]));
                } else {
                    profile.extend(levels.iter().rev().map(|[u, y]| [far - u, *y, 0.]));
                }
            }
            // Approximate low points between the published station elevations.
            let mut dip = |y: f64| profile.push([(d + far) / 2., y, 0.]);
            if key == "K8" && between("장자호수공원", "암사역사공원") {
                dip(-22.);
            }
            if key.starts_with("K5") {
                if between("마포", "여의나루") {
                    dip(-30.);
                }
                if between("천호", "광나루") {
                    dip(-24.);
                }
            }
            // Line 9 climbs over Line 7, which it crosses 411 m past Express Bus
            // Terminal. An estimate.
            if on && key.starts_with("K9") && between("고속터미널", "사평") {
                profile.push([if name == "고속터미널" { d + 405. } else { far - 405. }, -2.2, 0.]);
            }
            if on && key == "K2D" && between("신도림", "도림천") {
                let [run, fall] = SINJEONG_DIVE;
                profile.push([if name == "신도림" { d + run } else { far - run }, SINDORIM_RAIL - fall, 0.]);
            }
            let source = if key == "K9X" { "K9" } else { key };
            let leg = format!("{source} {code} {}", next.code);
            // On both sides of Suseo the Bundang line is already below the valleys.
            let deep = on && key == "Kd" && [code, &next.code].contains(&"K221");
            // The Seohae Line has only the mouth of its tunnel after Neunggok to clear. From
            // there it falls straight to Gimpo Airport, below every valley and the Han.
            let mouth = |u: f64| if name == "능곡" { u < 0.2 } else { next.name == "능곡" && u > 0.8 };
            let sunk = on && key == "Ki" && ["S13", "S15"].iter().any(|s| code == *s || next.code == *s);
            for [u, y] in VALLEYS.get(&leg).into_iter().flatten().filter(|[u, _]| !deep && (!sunk || mouth(*u))) {
                profile.push([surveyed[j] + (surveyed[j + 1] - surveyed[j]) * u, *y, 0.]);
            }
            let (d, far) = (surveyed[j], surveyed[j + 1]);
            surface.extend(SURFACES.get(&leg).map(|l| l.iter().map(|[u, y]| [d + (far - d) * u, *y]).collect::<Vec<_>>()));
        }
        let pick = |a: u32, b: u32| if down { a } else { b };
        let mut stop = TrackStop {
            i,
            d,
            src: i as f64,
            platform_length,
            ground: Some(ground),
            platform_depth: Some(ground - altitude),
            ..Default::default()
        };
        let turned = |inner: bool| if inner { -1. } else { 1. };
        // Geumjeong shares a platform by direction: Line 4 outside, Line 1
        // inside. Seoul expresses use the centre bypass, without these faces.
        if name == "금정" && !seoul_express {
            let outer = key == "K4";
            stop.parallel = parallel;
            stop.rail_z = rail;
            stop.side = if outer { 1. } else { -1. };
            stop.layout = Some("twin".into());
            stop.width = Some(7.5);
            stop.platform = Some(if outer { pick(4, 1) } else { pick(3, 2) }.to_string());
            stops.push(stop);
            continue;
        }
        if nine && code == "907" {
            stop.siding = siding.map(Into::into);
            stop.side = turned(inner);
            stop.layout = Some("twin".into());
            stop.width = Some(6.15);
            stop.platform = Some(pick(2, 1).to_string());
            stops.push(stop);
            continue;
        }
        if gimpo {
            stop.side = if nine { -dir } else { dir };
            stop.layout = Some("stacked".into());
            stop.level = Some(if upper { "B3" } else { "B4" }.into());
            stop.width = Some(18.);
            stop.platform = Some(pick(2, 1).to_string());
            stops.push(stop);
            continue;
        }
        let gyeongin_fast = name == "노량진" && k1 && gyeongin_road;
        let sindorim = k1 && code == "140" && !seoul_express;
        let inner_pair = gyeongin_road || key == "K1G";
        let signed = PLATFORM_NUMBERS.get(&format!("{key} {code}")).and_then(|pair| pair[if down { 0 } else { 1 }]);
        // The Gyeongin expresses have roads of their own past these two (29813, 32029, 41161).
        let express = !crate::material::WEB_LOOK && gyeongin_road && matches!(code, "137" | "138");
        let signed = if express { Some(pick(1, 2)) } else { signed };
        // Neunggok counts the four of the Seohae Line between its own pairs (33344, 41457).
        let signed = if !crate::material::WEB_LOOK && !down && code == "K321" { Some(7) } else { signed };
        // 2호선의 성수와 신도림은 내선순환이 1번, 외선순환이 2번이다. 승강장 번호판과 갈 곳의 방향으로 읽었다
        // (성수 10739, 10740, 47592, 신도림 52945). 차선을 켜기 전에도 같다.
        let signed =
            if !crate::material::WEB_LOOK && key == "K2" && matches!(code, "211" | "234") { Some(pick(1, 2)) } else { signed };
        let platform = if sindorim {
            if inner_pair { pick(4, 3) } else { pick(2, 1) }
        } else if ydp {
            // OSM 623814229/228, side platforms 1 and 2, approximately 210 × 4.4 m.
            if key == "K1G" {
                5
            } else if seoul_express {
                pick(8, 5)
            } else if gyeongin_road {
                pick(4, 3)
            } else {
                pick(2, 1)
            }
        } else if gwangmyeong {
            pick(5, 6)
        } else if seoul_bay {
            2
        } else if shared_edge {
            3
        } else if jangam || sinnae || kkachisan || uncheon || balgok {
            1
        } else if jipyeong {
            4
        } else if jungnang || terminal && code == "A10" {
            pick(1, 2)
        } else if kh && name == "부발" {
            pick(3, 2)
        } else if name == "노량진" && k1 {
            if gyeongin_fast { pick(1, 2) } else { pick(4, 5) }
        } else if name == "용산" && k1 {
            if gyeongin_road { pick(3, 4) } else { pick(5, 6) }
        } else if let Some(number) = signed.filter(|_| key == "Kc") {
            number
        } else if river.is_some() || name == "용산" && kc || name == "남영" {
            pick(1, 2)
        } else if key == "K1S" && seoul_express && matches!(code, "P144" | "P153") {
            pick(2, 3)
        } else if !crate::material::WEB_LOOK && key == "K1S" && seoul_express && matches!(code, "P147" | "P150" | "P152") {
            // The expresses use the inner roads. Partly known from written accounts only.
            if code == "P152" { pick(2, 3) } else { pick(3, 2) }
        } else if on && k1 && code == "P155" && !down {
            // 줄기의 상행은 완행의 선로, 9번이다. 열차는 `stances`가 8번에 세운다.
            9
        } else {
            signed.unwrap_or_else(|| pick(2, 1))
        };
        stop.siding = siding.map(Into::into);
        stop.parallel = parallel;
        stop.rail_z = rail;
        stop.platform = Some(platform.to_string());
        stop.side = if sindorim {
            turned(!down && !inner_pair)
        } else if ydp {
            if key == "K1G" { dir } else { -1. }
        } else if uncheon || balgok || jangam && !on {
            dir
        } else if jangam || sinnae || kkachisan || shared_edge || jipyeong || turnback {
            -dir
        } else {
            turned(!(left_doors || island || gyeongin_fast && !down))
        };
        // 광운대의 K1D와 병점의 K1S 급행은 하행 승강장 선로 오른쪽의 셋째 선로(2번)를 달려, 문이 왼쪽의 섬으로
        // 열린다.
        let express = matches!(kind, Some("급행" | "서울 급행" | "경원 급행" | SOUTH_TURN_FAST));
        if on && down && (key == "K1D" && name == "광운대" || key == "K1S" && name == "병점" && express) {
            stop.side = -1.;
        }
        if let Some(&Stance { berth: (side, number), .. }) = stance {
            stop.side = side;
            stop.platform = Some(number.to_string());
        }
        stop.layout = Some(
            if jangam || sinnae || kkachisan || shared_edge || balgok || uncheon || jipyeong || turnback || looped {
                "stacked"
            } else if island {
                "island"
            } else {
                "side"
            }
            .into(),
        );
        // Behind the columns there is room for the escalators and a second aisle
        // (photographs of these nine stations). Estimated from the 1.3 m columns.
        let wide_shin = key == "Kg" && matches!(code, "D07" | "D08" | "D09" | "D10" | "D11" | "D14" | "D15" | "D16" | "D17");
        stop.width = Some(if oksu {
            7.1
        } else if key == "K3" && name == "옥수" {
            4.1
        } else if seobinggo {
            6.5
        } else if eungbong {
            5.1
        } else if river.is_some() && name == "한남" {
            4.1
        } else if jangam {
            // The platform of 2026 is wider. Estimated from the height of its gates (6832, 6833).
            if on { 4.2 } else { 3.2 }
        } else if jipyeong {
            5.7
        } else if seoul_bay {
            // 섬은 6.2~7.1 m이고 남쪽으로 좁아진다(OSM 458512502).
            6.1
        } else if turnback {
            // Between the two roads, 12.5 m apart (map/east.rs).
            9.2
        } else if riverside {
            5.
        } else if sinnae {
            4.4
        } else if looped {
            5.
        } else if jungnang {
            4.4
        } else if yongsan {
            8.7
        } else if key.starts_with("Kf") && matches!(name, "상봉" | "춘천") {
            10.8
        } else if kcf && name == "회기" {
            9.3
        } else if key == "KcS" && name == "가좌" {
            7.5
        } else if cheongnyangni || aero_dmc {
            7.7
        } else if beyond {
            if code == "K135" { 7.7 } else { 6.4 }
        } else if mangu {
            if down { 7.5 } else { 5.8 }
        } else if dongtan {
            crate::scene::split_side::DONGTAN_DECK
        } else if key == "Kc" && name == "지평" {
            6.2
        } else if key == "K3" && matches!(name, "충무로" | "교대") || key == "K4" && name == "사당" || apart {
            11.4
        } else if key == "Kp" && island {
            10.
        } else if on && key == "K6" && code == "610" {
            // The tracks are 10.6 m apart (OSM).
            7.7
        } else if on && key == "K1D" && code == "P157-1" {
            // The tracks are 14.6 m apart on average (OSM), and the gap is this and 3.38 m.
            11.22
        } else if key == "Kk" && name == "기흥" {
            // The tracks are 10.8 m apart (OSM).
            7.9
        } else if key == "K1S" && matches!(code, "P169" | "P172") {
            11.4
        } else if key == "K1S" && matches!(code, "P160" | "P163" | "P165" | "P166") {
            8.
        } else if ke && code == "A072" {
            7.
        } else if ke && matches!(code, "A02" | "A03" | "A09") {
            7.5
        } else if business {
            // Leaves the 14 m between the roads of OSM.
            10.8
        } else if island || siding == Some("behind") || (middle_pair || k1 && !gyeongin) && siding == Some("inner") {
            9.
        } else if wide_shin {
            7.7
        } else if nine && matches!(code, "903" | "904" | "912") {
            6.4
        } else if nine && code == "909" {
            6.6
        } else if nine && matches!(code, "915" | "917") {
            6.8
        } else if nine && matches!(code, "927" | "929" | "930") {
            7.2
        } else {
            5.8
        });
        if key == "K1" {
            gyeongin_platform(&mut stop, code, dir, fast, kind == Some("구로 착발"));
        }
        stops.push(stop);
    }
    if key == "K2" || key == "K2S" {
        let at: Vec<f64> = stops.iter().map(|s| s.d).collect();
        let labels: Vec<Stop> = labels.iter().map(|s| (*s).clone()).collect();
        seongsu_profile(&mut profile, &at, &labels, dir, key == "K2S", on);
    }
    if kc {
        let names: Vec<&str> = labels.iter().map(|s| s.name.as_str()).collect();
        yongsan_profile(&mut profile, &names, &distances, None);
    }
    if k1 {
        fit_daebang(line, dir, &mut stops, &mut profile, &mut zones, &path, seoul_express);
        fit_guro_profile(line, dir, &mut stops, &mut profile, fast, kind);
    }
    if key == "K1" {
        fit_gyeongin_profile(line, &mut stops, &mut profile);
    }
    let named: Vec<(&str, f64)> = labels.iter().map(|s| s.name.as_str()).zip(distances.iter().copied()).collect();
    if on {
        super::map::fit_profile(key, dir, &named, &mut profile);
    }
    let steep = super::map::steep(key, &named).filter(|_| on);
    let ground = fit_surface_profile(line, &mut stops, &mut profile);
    let rails = fit_roads(key, dir, &path, &mut profile, &mut zones);
    // Bound the slope of the eased curve, excluding both flat platform halves.
    // Clamp only the estimate used for rendering, retaining published railZ.
    let main_line = matches!(key.as_bytes()[1], b'1' | b'c'..=b'i' | b'o');
    // 인천 2호선은 검바위~아시아드경기장이 55‰로 국내에서 가장 가파르다(나무위키, 공식 자료는 찾지 못함).
    let cap = if key == "Kb" { 0.05498 } else if main_line || key == "K4" { 0.02998 } else { 0.03498 };
    let bound = |a: [f64; 3], b: &mut [f64; 3]| {
        let run = (b[0] - a[0]).abs() - b[2] - a[2];
        let within = |[from, to]: [f64; 2]| [a[0], b[0]].iter().all(|d| (from..=to).contains(d));
        let cap = steep.filter(|s| within(s.0)).map_or(cap, |s| s.1);
        let rise = cap * (run - (run * 0.145).min(70.));
        b[1] = b[1].min(a[1] + rise);
    };
    for i in 1..profile.len() {
        bound(profile[i - 1], &mut profile[i]);
    }
    for i in (0..profile.len() - 1).rev() {
        bound(profile[i + 1], &mut profile[i]);
    }
    if let Some(rails) = &rails {
        grade_roads(key, dir, rails, &mut profile);
    }
    for s in &mut stops {
        let altitude = profile.iter().rfind(|p| p[0] == s.d).expect("no level at a station")[1];
        s.platform_depth = Some(s.ground.unwrap() - altitude);
    }
    let fourth = key == "K4";
    let opposite = if main_line || fourth && !down { 1. } else { -1. };
    let change_at = fourth.then(|| {
        let crossing = labels.iter().position(|s| s.name == "남태령").expect("no Namtaeryeong");
        (distances[crossing] + distances[crossing.wrapping_add_signed(dir as isize)]) / 2.
    });
    Track {
        path: path.into(),
        stops,
        zones,
        profile,
        rails,
        surface,
        water: Some(water),
        ground,
        opposite: Some(opposite),
        change_at,
        han,
        ..Default::default()
    }
}

fn rotate<T: Clone>(list: &[T], start: usize) -> Vec<T> {
    [&list[start..], &list[..start]].concat()
}
/// The stops and the paths of one departure, forward and back.
struct Prepared {
    stops: Vec<Label>,
    forward: Legs,
    back: Legs,
}
/// The alignment of a Yongsan–Guro shuttle listed under another branch.
/// OSM 16534787/8. This short working is the very same train as
/// on K1. Its B/A rails terminate at Guro, before the lines diverge.
fn guro_shuttle(db: &Database, base: &Route, legs: &Legs, back: bool) -> Legs {
    let at = |id: &str| base.stops.iter().position(|s| s.code == id).expect("no Yongsan–Guro section");
    let (y, g) = (at("135"), at("141"));
    let count = g - y;
    let fast = &db.route("K1").fast.as_ref().expect("no express roads")[back as usize].1;
    let shared = if back { &fast[fast.len() - count..] } else { &fast[..count] };
    let mut result = legs.clone();
    let first = if back { legs.len() - g } else { y };
    result.splice(first..first + count, shared.iter().cloned());
    // Guro's northbound marker is at the leading end of the train.
    // Retain the full platform behind it. Taper the unused continuation
    // to the selected branch only beyond the edge of the yard.
    let index = if back { legs.len() - g - 1 } else { g };
    let [x, z] = if back { last(&legs[index]) } else { legs[index][0] };
    let [u, v] = if back { shared[0][0] } else { last(&shared[count - 1]) };
    let lead = if back { &fast[fast.len() - count - 1] } else { &fast[count] };
    let end = lead.iter().copied().filter(|[a, b]| hypot(&[a - u, b - v]) < 240.);
    let beyond = legs[index].iter().copied().filter(|[a, b]| hypot(&[a - x, b - z]) >= 240.).map(|[a, b]| {
        let f = 1. - smoothstep(240., 720., hypot(&[a - x, b - z]));
        [a + f * (u - x), b + f * (v - z)]
    });
    if back {
        result[index] = beyond.chain(end).collect();
        result
    } else {
        result[index] = end.chain(beyond).collect();
        join_express_leg(&result, y)
    }
}
/// 서로 기대지 않는 선형을 나란히 만든다. 차례는 `list`의 차례 그대로다.
fn each<K: Sync>(list: &[K], make: impl Fn(&K) -> Arc<Course> + Sync) -> Vec<Arc<Course>> {
    let make = &make;
    std::thread::scope(|s| {
        let run = |key| std::thread::Builder::new().name("course".into()).stack_size(8 << 20).spawn_scoped(s, move || make(key));
        let jobs: Vec<_> = list.iter().map(|key| run(key).expect("no thread for a course")).collect();
        jobs.into_iter().map(|job| job.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    })
}
/// 경부 본선을 달리는 서울 급행의 하행 선형. 자리만 읽으므로 시각은 뜻이 없다.
pub(crate) fn seoul_express(db: &Arc<Database>, dir: Dir) -> Arc<Course> {
    express(db, "K1S", "서울 급행", &["서울역", "영등포", "안양", "수원", "천안"], dir)
}
/// 수원의 3번에서 급행을 먼저 보내는 하행 완행.
fn held_at_suwon(db: &Arc<Database>) -> Arc<Course> {
    db.expresses.get("수원 대피", || make_held_at_suwon(db))
}
fn make_held_at_suwon(db: &Arc<Database>) -> Arc<Course> {
    let stops = &db.route("K1S").stops;
    let at = stops.iter().position(|s| s.name == "수원").expect("수원이 없음");
    let calls = (at - 1..=at + 1).zip(1..).map(|(i, n)| {
        let time = 3600. * n as f64;
        Call { pass_at: (i == at).then_some(time + 120.), ..Call::new(i as f64, time, time + 300.) }
    });
    let run = Run { type_: "일반".into(), key: "K1S".into(), dir: 1., calls: calls.collect(), ..Run::default() };
    let booking = Booking { run: Arc::new(run), day: 0., at: 0, runs: Arc::default() };
    depart(db, "K1S", at - 1, 1., Some(&booking), None, true, false).course(1.)
}
/// The express to Dongincheon at the stations where it has a platform of its own.
const EXPRESS_CALLS: [&str; 5] = ["용산", "영등포", "신도림", "구로", "동인천"];
/// A train that calls at some of the stations. Only its roads and its calls
/// matter, so the times are arbitrary.
fn express(db: &Arc<Database>, key: &str, kind: &str, names: &[&str], dir: Dir) -> Arc<Course> {
    db.expresses.get(&format!("{key} {kind} {names:?} {dir}"), || make_express(db, key, kind, names, dir))
}
fn make_express(db: &Arc<Database>, key: &str, kind: &str, names: &[&str], dir: Dir) -> Arc<Course> {
    lay_express(db, key, kind, names, dir).course(dir)
}
fn lay_express(db: &Arc<Database>, key: &str, kind: &str, names: &[&str], dir: Dir) -> Departed {
    let stops = &db.route(key).stops;
    let mut at: Vec<usize> = names.iter().map(|name| stops.iter().position(|s| s.name == *name).expect("a call of the express")).collect();
    if dir < 0. {
        at.reverse();
    }
    let calls = at.iter().zip(1..).map(|(&i, n)| Call::new(i as f64, 3600. * n as f64, 3600. * n as f64 + 60.));
    let run = Run { type_: kind.into(), key: key.into(), dir, calls: calls.collect(), ..Run::default() };
    let booking = Booking { run: Arc::new(run), day: 0., at: 0, runs: Arc::default() };
    depart(db, key, at[0], dir, Some(&booking), None, true, false)
}
fn prepare(db: &Database, key: &str, start: usize, dir: Dir, booking: Option<&Booking>, shared: bool) -> Prepared {
    let base = db.route(if key == "K9X" { "K9" } else { key });
    let stops = &base.stops;
    if guro_local(booking) {
        let [forward, back] = guro_alignment(base);
        // The full course still includes the express lead at Yongsan.
        let first = base.fast.as_ref().expect("no express roads")[0].0;
        return Prepared { stops: stops.clone(), forward: join_express_leg(&forward, first), back };
    }
    let kind = booking.map(|b| b.run.type_.as_str()).filter(|t| !t.is_empty());
    let fast = key == "K9X" || kind.is_some_and(|t| t != "일반");
    let south = || key == "Kd" && booking.is_some_and(|b| b.run.calls.iter().any(|c| stops[c.station as usize].name == "오이도"));
    let alignment = match kind {
        Some("경원 급행") => &base.north,
        Some("서울 급행") => &base.limited,
        _ if south() => &base.south,
        _ => &base.fast,
    };
    let merge = |legs: &Legs, back: bool| {
        if kind == Some("일반·급행선") && (key == "K1D" || key == "K1S") {
            return guro_shuttle(db, base, legs, back);
        }
        let Some(alignment) = alignment else { return legs.clone() };
        let (first, express) = &alignment[back as usize];
        let mut result = legs.clone();
        result.splice(*first..first + express.len(), express.iter().cloned());
        join_express_leg(&result, *first)
    };
    // Local trains of Line 9 follow the through roads as well. Course moves them
    // onto the loops at their platforms (seoul/map/south.rs).
    let pair = || if fast || key == "K9" && shared { (merge(&base.forward, false), merge(&base.back, true)) } else { (base.forward.clone(), base.back.clone()) };
    if key == "K9X" {
        let (mut forward, mut back) = pair();
        forward.remove(0);
        back.pop();
        return Prepared { stops: stops[1..].to_vec(), forward, back };
    }
    if key == "K2" {
        let mut order = rotate(&stops[..stops.len() - 1], start);
        order.push(order[0].clone());
        let back = &base.back;
        return Prepared { stops: order, forward: rotate(&base.forward, start), back: rotate(back, back.len() - start) };
    }
    if key == "K6" {
        // A westbound train joins the one-way loop at Eungam. The simulator
        // indexes the return track in reverse, including the second Eungam visit.
        let (forward, back) = if shared {
            super::eungam::centred(&base.forward, &base.back)
        } else {
            (base.forward.clone(), base.back.clone())
        };
        let circle = &forward[..6];
        let reverse: Legs = circle.iter().rev().map(|leg| leg.iter().rev().copied().collect()).collect();
        if dir == 1. {
            return Prepared { stops: stops.clone(), forward: forward.clone(), back: [&back[..], &reverse].concat() };
        }
        let mut order = stops.clone();
        order[..7].reverse();
        return Prepared { stops: order, forward: [&reverse[..], &forward[6..]].concat(), back: [&back[..], circle].concat() };
    }
    let (mut forward, mut back) = pair();
    if key == "K1" && stops.last().is_some_and(|s| s.code == "161") {
        // Incheon. The inbound marker is at the leading cab, while the
        // outbound marker predates the platform 2 extension. Keep the two
        // terminal roads parallel using the last tangent of platform 1.
        let leg = forward.last_mut().expect("no legs");
        let ([x, z], [u, v]) = (last(leg), leg[leg.len() - 2]);
        let length = hypot(&[x - u, z - v]);
        let (dx, dz) = ((x - u) / length, (z - v) / length);
        *leg.last_mut().unwrap() = [x - dx * 100., z - dz * 100.];
        let [a, b] = back[0][0];
        back[0].insert(0, [a + dx * 80., b + dz * 80.]);
    }
    if shared {
        let names: Vec<&str> = stops.iter().map(|s| s.name.as_str()).collect();
        if let Some(m) = terminal_centre(key, names[0]) {
            start_back(&mut forward[0], m);
            stop_short(back.last_mut().expect("no legs"), m);
        }
        if let Some(m) = terminal_centre(key, names[names.len() - 1]) {
            stop_short(forward.last_mut().expect("no legs"), m);
            start_back(&mut back[0], m);
        }
        super::map::fit_legs(key, &names, &mut forward, &mut back);
    }
    over_roads(key, &mut forward, &mut back);
    Prepared { stops: stops.clone(), forward, back }
}
fn css_text(color: crate::canvas::Ink) -> String {
    let [r, g, b, _] = color.0.map(|v| (v * 255.).round() as u8);
    format!("#{r:02x}{g:02x}{b:02x}")
}
fn build_line(key: &str, route: &Prepared, shared: bool) -> Line {
    let label = seoul_label(key);
    let n = &key[..2];
    let train = get_train_spec(key, None);
    let (path, distances) = trace(&route.forward);
    let stop = |(i, s): (usize, &Label)| {
        let [x, y] = if i > 0 { last(&route.forward[i - 1]) } else { route.forward[0][0] };
        // Directional stop markers are often at opposite ends of a platform.
        // Centre the selectable map pin between them without moving either rail.
        let back = &route.back;
        let [u, v] = if i > 0 { back[back.len() - i][0] } else { last(&back[back.len() - 1]) };
        Stop {
            name: s.name.clone(),
            en: s.en.clone(),
            code: s.code.clone(),
            x: (x + u) / 2.,
            y: (y + v) / 2.,
            d: distances[i],
            id: None,
            transfers: None,
        }
    };
    let stops: Vec<Stop> = route.stops.iter().enumerate().map(stop).collect();
    let origin = ROUTES.iter().find(|r| r.0 == key).map_or("", |r| r.2);
    Line {
        code: key.into(),
        shared,
        name: label.name.into(),
        en: label.en.into(),
        operator: label.operator.into(),
        color: css_text(stock(n).expect("no rolling stock").color),
        ink: "#fff".into(),
        model: format!("{}{}", train.series, if n == "Kp" { "" } else { "호대" }),
        max: match key.as_bytes()[1] {
            b'o' => 180.,
            b'p' => 40.,
            b'e' | b'f' | b'h' => 110.,
            b'4' | b'g' => 90.,
            b'1' | b'c'..=b'i' => 100.,
            b'j' | b'l' => 70.,
            b'n' => 60.,
            _ => 80.,
        },
        drive: super::dynamics::Ratings::of(key),
        length: stops.last().map_or(0., |s| s.d),
        home: stops.iter().position(|s| s.name == origin).unwrap_or(0),
        train,
        stops,
        path,
    }
}
pub fn seoul_network(db: &Database) -> Network {
    ROUTES.iter().map(|(key, ..)| Arc::new(build_line(key, &prepare(db, key, 0, 1., None, super::map::on(key)), super::map::on(key)))).collect()
}
/// Names shared by physically separate stations must not link their lines.
/// Through services and branch variants share the same passenger line.
fn connect(db: &Database, line: &mut Line) {
    fn interchange(name: &str) -> &str {
        if name == "총신대입구" { "이수" } else { name }
    }
    let mut links: HashMap<&str, Vec<String>> = HashMap::new();
    for (key, route) in &db.routes {
        let code = &key[..2];
        if code == &line.code[..2] || code == "Kp" {
            continue;
        }
        for Label { name, .. } in &route.stops {
            if name == "양평" || name == "신촌" {
                continue;
            }
            let lines = links.entry(interchange(name)).or_default();
            if !lines.iter().any(|l| l == code) {
                lines.push(code.into());
            }
        }
    }
    for stop in &mut line.stops {
        stop.transfers = Some(links.get(interchange(&stop.name)).cloned().unwrap_or_default());
    }
}

/// 여정과 두 방향의 선로.
struct Departed {
    plan: Journey,
    tracks: Tracks,
    /// 선로를 놓으며 지은, 두 방향의 표본을 가진 선형(`share_track`).
    laid: Option<[Arc<Course>; 2]>,
}
impl Departed {
    /// `Course::new(&plan.line, dir, &tracks)`와 같은 선형. 이미 셈한 표본이 있으면 나눠 쓴다.
    fn course(&self, dir: Dir) -> Arc<Course> {
        let side = usize::from(dir < 0.);
        let line = &self.plan.line;
        Arc::new(match &self.laid {
            Some(laid) => laid[side].again(self.tracks[&line.code][side].clone()),
            None => Course::new(line, dir, &self.tracks),
        })
    }
}
/// The journey from a station and the tracks it runs on. `vehicle` is the
/// number of the leading car, for the lines with several kinds of train.
pub fn departure(
    db: &Arc<Database>,
    key: &str,
    index: usize,
    dir: Dir,
    booking: Option<&Booking>,
    vehicle: Option<&str>,
) -> (Journey, Tracks) {
    let Departed { plan, tracks, .. } = set_out(db, key, index, dir, booking, vehicle);
    (plan, tracks)
}
/// `departure`의 여정과, 그 열차가 달리는 선형.
pub fn departure_course(
    db: &Arc<Database>,
    key: &str,
    index: usize,
    dir: Dir,
    booking: Option<&Booking>,
    vehicle: Option<&str>,
) -> (Journey, Arc<Course>) {
    let out = set_out(db, key, index, dir, booking, vehicle);
    let course = out.course(out.plan.dir);
    (out.plan, course)
}
fn set_out(db: &Arc<Database>, key: &str, index: usize, dir: Dir, booking: Option<&Booking>, vehicle: Option<&str>) -> Departed {
    let mut out = depart(db, key, index, dir, booking, vehicle, super::map::on(key), false);
    if key == "K6" && dir == 1. && super::map::on(key) {
        out.tracks.get_mut(key).expect("no K6")[0] = Arc::new(super::eungam::entered(db));
        // 지어 둔 것과 다른 선로다.
        out.laid = None;
    }
    out
}
/// The local trains of a line as the others that share its rails see them.
pub fn departure_of(db: &Arc<Database>, key: &str) -> (Journey, Tracks) {
    let Departed { plan, tracks, .. } = depart(db, key, 0, 1., None, None, true, true);
    (plan, tracks)
}
/// Where a local train that calls on the inner mains takes the loop instead, to let
/// another train pass. Line 9 and the airport line have roads of their own for that.
fn refuges(key: &str, stops: &[Label], booking: Option<&Booking>) -> Vec<String> {
    // Line 1 has trains wait for others on the inner mains too, before the single track at Dongducheon.
    let k1 = key.starts_with("K1");
    let Some(b) = booking.filter(|b| (k1 || matches!(key, "K4" | "Kc" | "Kd" | "Kf" | "KfG")) && super::service::local(&b.run)) else { return vec![] };
    // Without a mark, a long stand is for an intercity train. The signals go by
    // the same two minutes.
    let last = b.run.calls.len() - 1;
    let long = |j: usize, c: &super::service::Call| j > 0 && j < last && c.arr > 0. && c.dep - c.arr >= 120.;
    let waits = b.run.calls.iter().enumerate().filter(|(j, c)| c.pass_at.is_some_and(crate::js::truthy) || long(*j, c));
    let stops = waits.filter_map(|(_, c)| stops.get(c.station as usize));
    stops.filter(|s| !k1 || s.code == super::map::l1::DOBONGSAN).map(|s| s.name.clone()).collect()
}
/// Without `shared`, each direction keeps the path of its own OSM ways.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn make_departure(
    db: &Arc<Database>,
    key: &str,
    index: usize,
    dir: Dir,
    booking: Option<&Booking>,
    vehicle: Option<&str>,
    shared: bool,
) -> (Journey, Tracks) {
    let Departed { plan, tracks, .. } = depart(db, key, index, dir, booking, vehicle, shared, false);
    (plan, tracks)
}
/// `trunk`: 다른 열차가 옆 선로를 재는 줄기 자신이다. 어느 역에서도 옮겨 서지 않는다.
#[allow(clippy::too_many_arguments)]
fn depart(
    db: &Arc<Database>,
    key: &str,
    index: usize,
    dir: Dir,
    booking: Option<&Booking>,
    vehicle: Option<&str>,
    shared: bool,
    trunk: bool,
) -> Departed {
    let booked = booking.map(|b| b.run.type_.as_str());
    let fast = booked.is_some_and(|t| t != "일반" && t != "경원 급행");
    let mut route = prepare(db, key, index, dir, booking, shared);
    let names: Vec<&str> = route.stops.iter().map(|s| s.name.as_str()).collect();
    let run = booking.filter(|_| shared).map(|b| &*b.run);
    let turn = run.and_then(|run| south_turn(key, &names, run));
    let kind = if guro_local(booking) { Some("구로 착발") } else { turn.or(booked) };
    // Some Gyeongui–Jungang expresses call at Jungnang. Use the actual
    // pass flag, not the service label, to select the platform or main.
    let passes = |c: &super::service::Call| c.arr == 0. && route.stops.get(c.station as usize).is_some_and(|s| s.code == "K119");
    let pass_jungnang = booking.is_some_and(|b| b.run.calls.iter().skip(1).any(passes));
    let road_kind = if pass_jungnang { Some("중랑 통과") } else { run.and_then(|run| road_kind(key, &names, run)).or(kind) };
    let waits = if shared { refuges(key, &route.stops, booking) } else { vec![] };
    // The other locals of Line 1 are on the trunk anyway, by a row of their own.
    let placed = key.starts_with("K1") && (key != "K1" || road_kind != Some("일반"));
    let road_kind = if waits.is_empty() || pass_jungnang || placed { road_kind } else { Some(REFUGE) };
    let (own, stances) = if shared && !trunk { own_roads(key, &names, dir, run) } else { Default::default() };
    let plans = if shared { over_trunks(db, key, road_kind, &route.stops, &waits, &own, &mut route.forward) } else { vec![] };
    let mut line = build_line(key, &route, shared);
    connect(db, &mut line);
    if key.starts_with("K1") {
        line.train = get_train_spec(key, vehicle);
        line.model = format!("{}호대 · {}", line.train.series, line.train.number);
    }
    if key == "Ke" && kind == Some("직통") {
        line.train = get_train_spec("KeX", None);
        line.model = "1000호대 직통".into();
    }
    let start = match key {
        "K2" if dir == 1. => 0,
        "K2" => line.stops.len() - 1,
        _ => index,
    };
    let served = |(i, s): (usize, &Stop)| EXPRESS.contains(&s.name.as_str()).then_some(i);
    let stop_indices = (key == "K9X").then(|| line.stops.iter().enumerate().filter_map(served).collect());
    let base = db.route(if key == "K9X" { "K9" } else { key });
    let signature = |i: usize| base.sections.as_ref().and_then(|s| s.get(i)).map_or("", String::as_str);
    let sections: HashMap<&str, &str> = base.stops.iter().enumerate().map(|(i, s)| (s.code.as_str(), signature(i))).collect();
    // Expresses of the Gyeongui-Jungang and Gyeongchun lines run on the local roads.
    let fixed = (0..route.stops.len()).map(|i| plans.iter().any(|p| p.holds(i))).collect();
    let working = Working { fast: fast && !(shared && (key.starts_with("Kc") || key.starts_with("Kf"))) || key == "K9X", kind, pass_jungnang, fixed, waits, stances };
    let mut pair =
        [track(&line, 1., &route.forward, &sections, &working), track(&line, -1., &route.back, &sections, &working)];
    fit_sections(&line, &route.forward, &route.back, &mut pair);
    let line = Arc::new(line);
    if key == "K2" || key == "K2S" {
        let db: Weak<Database> = Arc::downgrade(db);
        let roads = Roads::new(move || db.upgrade().expect("the network is gone").seongsu());
        pair[0].seongsu = Some(roads.clone());
        pair[1].seongsu = Some(roads);
    }
    let mut laid = None;
    if shared && key == "K6" && dir < 0. {
        pair[1] = super::eungam::returning(db, &pair[1]);
    } else if shared {
        join_trunks(plans, &mut pair[0]);
        let beside = super::map::beside(key);
        if !beside.is_empty() {
            let db = db.clone();
            pair[0].others = Some(Others::new(move || {
                each(&beside, |key| db.trunk(key)[0].clone())
            }));
        }
        // 강동을 지나 5호선의 상자에서 갈라지는 마천지선.
        if key == "K5" {
            let db = db.clone();
            pair[0].fork = Some(Others::new(move || vec![db.trunk("K5M")[0].clone()]));
        }
        // 검암에서 공항철도의 위를 건너는 인천2호선.
        if key == "Ke" {
            let db = db.clone();
            pair[0].crossed = Some(Others::new(move || vec![db.trunk("Kb")[0].clone()]));
        }
        // 흥선과 의정부중앙 사이에서 의정부 경전철의 밑을 지나는 1호선의 고가.
        if !crate::material::WEB_LOOK && matches!(key, "Kj" | "KjD") {
            let db = db.clone();
            pair[0].crossed = Some(Others::new(move || vec![db.trunk("K1")[0].clone()]));
        }
        // 거꾸로, 검암에서 인천2호선의 밑을 지나는 공항철도.
        if key == "Kb" {
            let db = db.clone();
            pair[0].beneath = Some(Others::new(move || vec![db.trunk("Ke")[0].clone()]));
        }
        // 신도림의 서쪽에서 2호선의 장면에 배경으로 보이는 1호선.
        if matches!(key, "K2" | "K2D") {
            let db = db.clone();
            pair[0].line_one = Some(Others::new(move || vec![db.trunk("K1")[0].clone()]));
        }
        if key == "K1" {
            let db = db.clone();
            pair[0].fork = Some(Others::new(move || {
                each(&["K1S", "", "K1G"], |key| if key.is_empty() { seoul_express(&db, 1.) } else { db.trunk(key)[0].clone() })
            }));
        }
        pair[0].guests = super::map::guests(key)
            .map(|row| {
                let db = db.clone();
                Guests { from: row.from, to: row.to, courses: Others::new(move || db.trunk(row.key).to_vec()) }
            })
            .collect();
        if key == "Kf" {
            // The Suin-Bundang trains at the other face of the island (scene/lane_station.rs).
            let db = db.clone();
            pair[0].guests.push(Guests { from: "청량리", to: "청량리", courses: Others::new(move || db.trunk("Kd").to_vec()) });
        }
        if key == "K1" {
            // Those bound for Seoul Station have platform 5 of Yeongdeungpo to themselves.
            let db = db.clone();
            let all = db.clone();
            pair[0].guests.push(Guests { from: "영등포", to: "영등포", courses: Others::new(move || vec![seoul_express(&all, -1.)]) });
            // The stop signs and monitors stand at every platform, whichever train the player is on.
            let all = db.clone();
            pair[0].guests.push(Guests { from: "구로", to: "구로", courses: Others::new(move || all.trunk("K1S").to_vec()) });
        }
        if key == "K1" {
            let db = db.clone();
            let courses = Others::new(move || each(&[1., -1.], |dir| express(&db, "K1", "급행", &EXPRESS_CALLS, *dir)));
            pair[0].guests.extend(EXPRESS_CALLS.map(|name| Guests { from: name, to: name, courses: courses.clone() }));
        }
        if key == "K1S" {
            let db = db.clone();
            // 줄기의 두 선로(2번과 9번) 말고도 3번과 8번에 열차가 선다.
            let courses = Others::new(move || each(&[true, false], |held| if *held { held_at_suwon(&db) } else { seoul_express(&db, -1.) }));
            pair[0].guests.push(Guests { from: "수원", to: "수원", courses });
        }
        if key == "Ke" {
            // The nonstop trains to the airport call at three of the stations.
            let db = db.clone();
            let courses = Others::new(move || {
                let nonstop = |dir: Dir| {
                    let stops = db.route("Ke").stops.iter().enumerate();
                    let at = stops.filter(|(_, s)| ["서울역", "인천공항1터미널", "인천공항2터미널"].contains(&s.name.as_str()));
                    let mut at: Vec<usize> = at.map(|(i, _)| i).collect();
                    if dir < 0. {
                        at.reverse();
                    }
                    // Only the calls matter here, so the times are arbitrary.
                    let calls = at.iter().enumerate().map(|(n, &i)| Call::new(i as f64, 3600. * (n + 1) as f64, 3600. * (n + 1) as f64 + 60.));
                    let run = Run { type_: "직통".into(), key: "Ke".into(), dir, calls: calls.collect(), ..Run::default() };
                    let booking = Booking { run: Arc::new(run), day: 0., at: 0, runs: Arc::default() };
                    depart(&db, "Ke", at[0], dir, Some(&booking), None, true, false).course(dir)
                };
                [1., -1.].map(nonstop).to_vec()
            });
            for [from, to] in [["서울역", "서울역"], ["인천공항1터미널", "인천공항2터미널"]] {
                pair[0].guests.push(Guests { from, to, courses: courses.clone() });
            }
        }
        laid = share_track(&line, &mut pair);
    }
    let mut plan = Journey { service: None, line, start, dir, stop_indices, train: None };
    if let Some(booking) = booking {
        apply_booking(&mut plan, &mut pair[if dir == 1. { 0 } else { 1 }], booking, index);
    }
    let tracks = HashMap::from([(key.to_string(), pair.map(Arc::new))]);
    Departed { plan, tracks, laid }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// 선로를 놓으며 지은 표본을 나눠 쓴 선형이 처음부터 지은 것과 비트까지 같다.
    #[test]
    fn a_course_on_laid_samples_is_the_one_built_anew() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let same = |out: &Departed, dir: Dir, what: &str| {
            let (kept, anew) = (out.course(dir), Course::new(&out.plan.line, dir, &out.tracks));
            kept.assert_same(&anew, &format!("{what} {dir}"));
            assert!(Arc::ptr_eq(&kept.track, &anew.track), "{what} {dir}");
        };
        for key in ["K1", "K1S", "K1G", "K2", "K4", "K6", "K9", "Kc", "Kd", "Ke"] {
            let out = depart(&db, key, 0, 1., None, None, true, true);
            assert!(out.laid.is_some(), "{key}");
            [1., -1.].iter().for_each(|dir| same(&out, *dir, key));
        }
        // 줄기 옆을 달리고 시각표가 붙은 급행.
        for dir in [1., -1.] {
            let out = lay_express(&db, "K1S", "서울 급행", &["서울역", "영등포", "안양", "수원", "천안"], dir);
            assert!(out.laid.is_some() && out.tracks["K1S"][usize::from(dir < 0.)].service.is_some());
            same(&out, dir, "서울 급행");
        }
        // 응암순환에 드는 열차는 다른 선로를 달리므로 새로 짓는다.
        for dir in [1., -1.] {
            let out = set_out(&db, "K6", 0, dir, None, None);
            assert!(out.laid.is_none(), "K6 {dir}");
            same(&out, dir, "K6");
        }
    }
    #[test]
    fn an_express_beside_the_line_is_built_once() {
        static MADE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let kept = Kept::<u32>::default();
        std::thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| {
                    // 만드는 동안 다른 이름을 찾아도 막히지 않는다.
                    let make = || kept.get("줄기", || 1) + MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    assert_eq!(kept.get("급행", make), 1);
                });
            }
        });
        assert_eq!(MADE.load(std::sync::atomic::Ordering::Relaxed), 1);
    }

    #[test]
    fn platform_numbers_follow_service_and_direction() {
        let db = Database::read(include_bytes!("../../../../assets/data/seoul.json")).unwrap();
        let neunggok = if crate::material::WEB_LOOK { "3" } else { "7" };
        for (key, checks) in [
            ("K4", &[("444", "2", "3"), ("448", "2", "3"), ("449", "3", "2"), ("453", "3", "2"), ("456", "1", "3")][..]),
            ("Kd", &[("K251", "4", "1"), ("K258", "2", "4"), ("K211", "1", "2"), ("K225", "1", "2"), ("K255", "3", "2")]),
            ("K1", &[("117", "2", "1"), ("119", "3", "1"), ("137", "3", "4"), ("144", "4", "1"), ("155", "4", "1")]),
            ("K1S", &[("P147", "4", "1"), ("P154", "1", "2"), ("P155", "2", "8"), ("P157", "2", "3"), ("P165", "2", "7"), ("P167", "1", "4")]),
            ("K1D", &[("P157", "1", "4")]),
            ("Kf", &[("K118", "3", "4"), ("K121", "6", "5")]),
            ("KfG", &[("K121", "6", "5")]),
            ("Kc", &[("K118", "3", "4"), ("K322", "1", "4"), ("K321", "2", neunggok)]),
            ("KcS", &[("K321", "2", neunggok)]),
            ("Ki", &[("S11", "2", "3"), ("S12", "4", "5")]),
            ("Ke", &[("A01", "2", "2"), ("A03", "1", "2"), ("A072", "1", "2")]),
        ] {
            let (plan, tracks) = departure(&db, key, 0, 1., None, None);
            for &(code, forward, reverse) in checks {
                for (side, number) in [forward, reverse].into_iter().enumerate() {
                    let stop = tracks[key][side].stops.iter().find(|s| plan.line.stops[s.i].code == code).unwrap();
                    assert_eq!(stop.platform.as_deref(), Some(number), "{key} {code} {side}");
                }
            }
        }
    }

    /// 화서와 병점에서는 열 량이 지도의 두 승강장에 다 들어온다. 앞뒤 여유는 가장 좁은 곳이 4.3 m다.
    #[test]
    fn ten_cars_fit_the_platforms_of_hwaseo_and_byeongjeom() {
        let db = Database::read(include_bytes!("../../../../assets/data/seoul.json")).unwrap();
        for key in ["K1S", "K1D"] {
            let (plan, tracks) = departure(&db, key, 0, 1., None, None);
            for dir in [1., -1.] {
                let c = Course::new(&plan.line, dir, &tracks);
                for (code, [x, z]) in [("P154", [1040.8, 31308.5]), ("P157", [4895.1, 39871.3])] {
                    let st = c.stations.iter().find(|s| s.stop.code == code).unwrap();
                    let p = c.frame(st.d);
                    let past = (x - p.x) * p.dx + (z - p.z) * p.dz;
                    assert!(past.abs() < 4.3, "{key} {code} {dir}: {past:.1} m from the middle");
                }
            }
        }
    }
    /// 오산대의 승강장은 205 m라 열 량의 앞뒤에 2.5 m씩만 남는다. 정차점은 지도의 두 승강장(OSM 624401434, 624401433)의 가운데이고,
    /// 선로 위 역사와 동쪽 정면은 땅의 제자리(역사의 가운데, 1번 출구)에 있다.
    #[test]
    fn ten_cars_fit_the_platforms_of_osan_college_and_its_hall_stays_in_place() {
        use crate::scene::stations::{gyeongin_halls::form_of, osandae_front::MIDDLE};
        let db = Database::read(include_bytes!("../../../../assets/data/seoul.json")).unwrap();
        let (plan, tracks) = departure(&db, "K1S", 0, 1., None, None);
        let hall = form_of("P159").unwrap().hall.as_ref().unwrap();
        for dir in [1., -1.] {
            let c = Course::new(&plan.line, dir, &tracks);
            let st = c.stations.iter().find(|s| s.stop.code == "P159").unwrap();
            // 정차점에서 신창 쪽으로 잰 거리.
            let p = c.frame(st.d);
            let along = |[x, z]: [f64; 2]| ((x - p.x) * p.dx + (z - p.z) * p.dz) * dir;
            for middle in [[7533.8, 44020.9], [7510.9, 44025.6]] {
                let past = along(middle);
                assert!(past.abs() < 2., "{dir}: {past:.1} m from the middle of a platform");
            }
            let off = along([7519., 44027.]) - (hall.from + hall.to) / 2.;
            assert!(off.abs() < 1.5, "{dir}: the hall stands {off:.1} m off");
            let off = along([7535.23, 44012.45]) - MIDDLE;
            assert!(off.abs() < 2.5, "{dir}: exit 1 is {off:.1} m from the middle of the front");
        }
    }
    /// 가능의 정차점은 두 방향의 정차 마디(169 m 떨어져 있다)의 가운데이고, 지도의 두 승강장(OSM 624679791, 624679793)의
    /// 가운데다. 정면의 1번 출구는 지도의 출구 앞에 있다. 하행의 마디에서 재면 둘 다 84 m 어긋난다.
    #[test]
    fn ten_cars_fit_the_platforms_of_ganeung_and_its_front_faces_exit_one() {
        let db = Database::read(include_bytes!("../../../../assets/data/seoul.json")).unwrap();
        for key in ["K1", "K1S"] {
            let (plan, tracks) = departure(&db, key, 0, 1., None, None);
            for dir in [1., -1.] {
                let c = Course::new(&plan.line, dir, &tracks);
                let st = c.stations.iter().find(|s| s.stop.code == "109").unwrap();
                // 정차점에서 서울 쪽으로 잰 거리.
                let along = |[x, z]: [f64; 2]| {
                    let mut d = st.d;
                    for _ in 0..8 {
                        let p = c.frame(d);
                        d += (x - p.x) * p.dx + (z - p.z) * p.dz;
                    }
                    (d - st.d) * dir
                };
                let past = along([5873.2, -20245.8]);
                assert!(past.abs() < 4.3, "{key} {dir}: {past:.1} m from the middle");
                let exit = along([5848.99, -20229.95]);
                let drawn = crate::scene::stations::ganeung_front::EXIT;
                assert!((exit - drawn).abs() < 1.5, "{key} {dir}: exit 1 at {exit:.1} m, drawn at {drawn}");
            }
        }
    }
    /// 천안의 정차점은 1호선 승강장(5·8번)의 가운데다. 두 방향에서 선로를 따라 잰다.
    #[test]
    fn line_one_stops_at_the_middle_of_the_platforms_at_cheonan() {
        let db = Database::read(include_bytes!("../../../../assets/data/seoul.json")).unwrap();
        let (plan, tracks) = departure(&db, "K1S", 0, 1., None, None);
        let [x, z] = [14891.9, 83867.1];
        for dir in [1., -1.] {
            let c = Course::new(&plan.line, dir, &tracks);
            let st = c.stations.iter().find(|s| s.stop.code == "P169").unwrap();
            let p = c.frame(st.d);
            let past = (x - p.x) * p.dx + (z - p.z) * p.dz;
            assert!(past.abs() < 6., "{dir}: {past:.1} m from the middle");
            // 짧은 쪽인 8번 승강장은 197 m라 200 m인 열 량의 차체는 다 들 수 없다. 모든 문이 그 안에서 열리는지는
            // `every_door_of_line_one_opens_within_the_platform`이 잰다.
        }
    }
    /// The Gyeongin expresses have platforms 1 and 2 at Daebang and Singil, the locals 3 and 4.
    #[test]
    fn gyeongin_expresses_have_their_own_numbers() {
        use crate::scene::concourse::platform_pair;
        use crate::seoul::city::read;
        use crate::seoul::service::{departures, local, read_runs, runs_file};
        let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let line = net.iter().find(|l| l.code == "K1").unwrap();
        let stop = |name: &str| line.stops.iter().position(|s| s.name == name).unwrap();
        let runs = read_runs(&read(&format!("data/{}", runs_file("K1", 0.))).unwrap(), "K1").unwrap();
        for (from, to, dir, own) in [("동인천", "용산", -1., 2), ("용산", "동인천", 1., 1)] {
            let (from, to) = (stop(from), stop(to) as f64);
            let all = departures(&runs, "K1", from, dir, 0.);
            let booking = all.iter().find(|b| !local(&b.run) && b.run.calls.last().unwrap().station == to).unwrap();
            let (plan, tracks) = departure(&db, "K1", from, dir, Some(booking), None);
            let c = crate::course::Course::new(&plan.line, plan.dir, &tracks);
            for code in ["137", "138"] {
                let Some(st) = c.stations.iter().find(|st| st.stop.code == code) else { continue };
                assert_eq!(platform_pair(&c, st), [Some(3 - own), Some(own)], "{code} {dir}");
            }
            assert!(c.stations.iter().any(|st| st.stop.code == "137"), "{dir}: no Daebang");
        }
    }

    #[test]
    fn line_two_numbers_seongsu_and_sindorim_from_the_inner_loop() {
        let db = Database::read(include_bytes!("../../../../assets/data/seoul.json")).unwrap();
        let numbers = if crate::material::WEB_LOOK { ["2", "1"] } else { ["1", "2"] };
        for (side, dir) in [1., -1.].into_iter().enumerate() {
            let (plan, tracks) = departure(&db, "K2", 0, dir, None, None);
            for code in ["211", "234"] {
                let stop = tracks["K2"][side].stops.iter().find(|s| plan.line.stops[s.i].code == code).unwrap();
                assert_eq!(stop.platform.as_deref(), Some(numbers[side]), "{code} {dir}");
            }
        }
    }

    #[test]
    fn line_two_loop_keeps_platforms_fixed() {
        let db = Database::read(include_bytes!("../../../../assets/data/seoul.json")).unwrap();
        let count = db.route("K2").stops.len() - 1;
        for dir in [1., -1.] {
            let (reference, rails) = departure(&db, "K2", 0, dir, None, None);
            let base = Course::new(&reference.line, dir, &rails);
            for start in 0..count {
                let (plan, tracks) = departure(&db, "K2", start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let origin = if dir == 1. { start } else { count - start };
                let centre = base.frame(base.stations[origin].d);
                for d in [0., c.length] {
                    let p = c.frame(d);
                    assert!((p.x - centre.x).hypot(p.z - centre.z) < 0.15, "{start} {dir}");
                    assert!((p.dx - centre.dx).hypot(p.dz - centre.dz) < 0.005, "{start} {dir}");
                }
                for i in 0..count {
                    let j = (origin + i) % count;
                    let gap = c.stations[i + 1].d - c.stations[i].d;
                    let expected = base.stations[j + 1].d - base.stations[j].d;
                    assert!((gap - expected).abs() < 1e-6, "{start} {dir} {i}");
                }
            }
        }
    }

}
