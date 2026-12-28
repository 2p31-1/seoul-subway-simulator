//! `src/scene/catenary-types.ts`.
use super::catenary::{ORIGIN, numbered_at, span};
use super::gyeongbu_masts::{self, drop_posts, laced_portals};
use super::turnout::platform_reach;
use crate::course::Course;
use crate::js;
use crate::material::WEB_LOOK;

// SR 도시철도 시스템 일반 §7.2.1.2.1
// (https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=188) distinguishes
// steel tube, H-section and built-up steel masts, beams and drop supports.
// The video times below identify sample locations. Intervening spans and
// related corridors use the same families as an approximation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SupportType {
    Low,
    Urban,
    HanBank,
    Lattice,
    Crossbeam,
    Gyeongin,
    Concrete,
    Tube,
    Airport,
}
impl SupportType {
    /// The string the web uses for this family.
    pub fn name(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Urban => "urban",
            Self::HanBank => "han-bank",
            Self::Lattice => "lattice",
            Self::Crossbeam => "crossbeam",
            Self::Gyeongin => "gyeongin",
            Self::Concrete => "concrete",
            Self::Tube => "tube",
            Self::Airport => "airport",
        }
    }
}

/// `Number(code)` of a station code: digits, or NaN for `P144-1` and `K250`.
pub(super) fn number(code: &str) -> f64 {
    if code.is_empty() { 0. } else { code.parse().unwrap_or(f64::NAN) }
}
/// `/^K[set]/.test(code)`.
pub(super) fn k_line(code: &str, set: &str) -> bool {
    code.strip_prefix('K').and_then(|rest| rest.chars().next()).is_some_and(|c| set.contains(c))
}

pub fn support_type(c: &Course, d: f64) -> SupportType {
    use SupportType::*;
    let line = c.line.code.as_str();
    if line.is_empty() {
        return Low;
    }
    if let Some(h) = &c.track.han {
        let south = (d - h.south) * c.dir;
        // Noryangjin curve, 11Lu96qJOYE 352–358 s. Photograph 26717 shows the frames
        // of the feeders above the beam from the platform.
        // Separate portals over the running pairs. The truss and the station
        // footbridge need a lower feeder than the uncovered approach.
        if south > 0. && (h.noryangjin - d) * c.dir > 184. {
            return HanBank;
        }
        if south <= 0. && (d - h.north) * c.dir >= 0. {
            return Low;
        }
    }
    let st = c.nearest(d);
    let id = st.stop.code.as_str();
    let open = js::abs(d - st.d) > platform_reach(c, st, d - st.d) + 20.;
    let n = number(id);
    if line.starts_with("K1") {
        if !open {
            return Low;
        }
        // Gyeongin: overhead truss (45581, 27750). Gyeongbu: multiple feeder
        // frames over the four tracks (26864, 52853, 20280).
        // 세마와 오산대 사이의 다리 밑에서도 `laced_portals`처럼 낮은 전주가 선다.
        if (id.starts_with("P14") || id.starts_with("P15")) && st.track.parallel && !gyeongbu_masts::under_road(c, d) {
            return Crossbeam;
        }
        if laced_portals(c, d) || gyeongbu_masts::seoul_portals(c, d) {
            return Crossbeam;
        }
        if n >= 142. && n <= 161. {
            return Gyeongin;
        }
        // Gyeongwon: lattice poles south of Ganeung (26459). The other stations and
        // the round masts further south are estimates.
        if n >= 107. && n <= 112. {
            return Lattice;
        }
        // 탕정(45401, 45403)은 선로마다 격자 외기둥이고, 배방(538, 5298)은 승강장 옆만 보여 그 밖은 양옆 역에서 짐작했다.
        // Janghang line: laced masts at Asan (26867) and Onyangoncheon (26868), and
        // trusses on round tubes at Sinchang (26870, 26871), up to half way to the next station.
        if LACED && !WEB_LOOK && matches!(id, "P172" | "P173" | "P174" | "P176") && !under_road(c, d) {
            return Lattice;
        }
        if LACED && !WEB_LOOK && id == "P177" {
            return Tube;
        }
        // Laced masts at Bosan (19542), Dobong (21184, 21303), Banghak (27050), Wolgye (26745) and
        // Sinimun (27190).
        if LACED && !WEB_LOOK && matches!(id, "102" | "114" | "115" | "118" | "121") && !under_road(c, d) {
            return Lattice;
        }
        if n >= 113. && n <= 123. || id.starts_with('P') {
            return Concrete;
        }
        return Low;
    }
    // The Ansan corridor is shared by Lines 4 and Suin–Bundang.
    // Xb9Mz3hb3k0 1570 s, Rtw5IQgPVdw 560/805 s, y1SC3C0GhiI 1180 s.
    if line == "K4" && n >= 443. || line == "Kd" && number(id.get(1..).unwrap_or("")) >= 251. {
        return match suburban(c, d) {
            _ if !open => Low,
            Some(kind) if LACED && !WEB_LOOK => kind,
            _ => Concrete,
        };
    }
    // 야목(28726, 26342)은 둥근 강관, 죽전(24893, 28194)은 격자 기둥이다. 어천은 야목과 같다고 짐작했다. 대곡(27526)과
    // 능곡(18733)의 서해선도 둥근 강관이다.
    if let Some(kind) = suburban(c, d).filter(|_| LACED && !WEB_LOOK && open && !under_road(c, d)) {
        return kind;
    }
    // Laced masts past the platforms of Cheongnyangni (26873, 26874, 24149), Sangbong (41773, 41774,
    // 41778) and Gaehwa (3243). The photographs do not reach the middle of the way to the next stations.
    let laced = match line.get(..2) {
        Some("Kc" | "Kf") => matches!(id, "K117" | "K120"),
        Some("Kd") => id == "K209",
        Some("K9") => id == "901",
        _ => false,
    };
    if LACED && !WEB_LOOK && open && laced && !under_road(c, d) {
        return Lattice;
    }
    // 인천1호선 계양(41303, 43313)은 빔 위의 틀 둘이 급전선을 들고, 기둥은 `solid_columns`다. 귤현(25234)은 격자 기둥이고
    // 급전선의 자리는 그 사진에 보이지 않는다.
    if LACED && !WEB_LOOK && open && line == "Ka" && matches!(id, "I110" | "I111") {
        return Lattice;
    }
    if open && tube_portal(c, d) {
        return Tube;
    }
    // Trusses on round columns over the wider stations of the Gyeongui line
    // (27025, 27568, 43380 and 26731).
    let jungang = line.starts_with("Kc") && open;
    if jungang && k_number(id).is_some_and(|n| (316..=339).contains(&n)) {
        return Tube;
    }
    if k_line(line, "ci") && open && st.track.siding.is_some() {
        return Crossbeam;
    }
    // Jungang line beyond Hoegi: plain grey tubes beside each
    // road (photographs 25100, 1970 and 33550). The stretches
    // between the photographed stations are taken to be the same.
    if jungang && k_number(id).is_some_and(|n| (118..=129).contains(&n)) {
        return Tube;
    }
    if k_line(line, "fh") && open {
        return Tube;
    }
    // Riverside section, Yongsan to Eungbong. Laced steel poles on the cab
    // window of Xh5pBU8MKYw at 3:46–8:20. Round poles in between are not split out.
    if matches!(line, "Kc" | "KcS") && open && matches!(id, "K111" | "K112" | "K113" | "K114" | "K115") {
        return Lattice;
    }
    // AREX Susaek. JE5gdh1exTA 25–85 s shows round poles alongside the
    // barrier. Cap arms and the larger junction portal are interpolated.
    if line == "Ke" && open && !c.track.water.iter().flatten().any(|&[a, z]| a <= d && d <= z) {
        return Airport;
    }
    // 신내의 역 밖은 선로 하나 옆에 밝은 회색의 강재 외기둥이 선다(45529, 45530, 45527, 2019년).
    if !WEB_LOOK && line == "K6" && id == "648" && open {
        return Tube;
    }
    // Namwirye, the open stretch of Line 8: laced masts and beams with square
    // feeder frames on top (photographs 43440, 43472 and 7935).
    if !WEB_LOOK && line == "K8" && open {
        return Lattice;
    }
    // 건대입구(28012), 강변(27345), 당산철교(27748), 동호대교(28045), 상계(21516)에서는 격자 기둥이 선로마다 따로 선다.
    if LACED && !WEB_LOOK && open && single_stretch(c, d) && !under_road(c, d) {
        return Lattice;
    }
    if LACED && !WEB_LOOK && open && raised_feeders(c, d) && !under_road(c, d) {
        return Lattice;
    }
    // Elevated Line 2 and Seoul Metro Line 3, gPu-4oOsXZc 80 s and
    // -9OR7YaHIpM 82 s. A shallow lattice span above the pair.
    if k_line(line, "2347") {
        return Urban;
    }
    Low
}

/// `false` gives the masts past Cheongnyangni, Sangbong and Gaehwa, and those from Asan to
/// Sinchang, the kind of the rest of the way.
const LACED: bool = true;
/// Middles of the road bridges and the footbridge over the lines beside the stations with laced
/// masts, in the metres of the street map: two at Hoegi's side of Cheongnyangni, one towards
/// Wangsimni, and two between Onyangoncheon and Baebang. 그 뒤는 어천과 야목 둘레의 길과 고속선 열, 죽전의 보도교 둘,
/// 동호대교 남쪽의 고가 둘, 성수지선의 철교와 길과 보도교, 도봉산의 보도교다. 수인선이 넘는 것인지 밑으로 지나는 것인지 가리지 않고 모두 넣었다.
#[rustfmt::skip]
const ROADS_OVER: [[f64; 2]; 23] = [
    [6281., -1756.], [6535., -2157.], [5602., -639.], [3589., 87572.], [4128., 87906.],
    [-8307., 33831.], [-8101., 34003.], [-7065., 34631.], [-4903., 35437.], [-4650., 35483.], [-3558., 35683.], [-2404., 36048.],
    [-2390., 36051.], [-10906., 31564.], [-10757., 30849.], [11443., 26776.], [11444., 26708.], [4257., 4069.], [4434., 4272.],
    [5656., -732.], [6147., -356.], [6626., 1467.], [6130., -13550.],
];
/// Such a deck may lie as low as 6.85 m over the rails, under the 7.5 m of the laced masts. Two
/// spans either way keep the kind of mast from before, so that the feeder is down in time.
fn under_road(c: &Course, d: f64) -> bool {
    let p = c.frame(d);
    ROADS_OVER.iter().any(|[x, z]| js::hypot(&[p.x - x, p.z - z]) < 70.)
}

/// 안산선, 수인분당선, 서해선의 역 둘레에서 사진으로 본 기둥의 꼴. 446~454의 가운데 넷(447, 448, 453, 454)과 달월, 인천논현,
/// 연수는 양옆의 역에서 짐작했다. 안산선은 2013년까지의 사진에서는 격자였고 2020년 뒤의 사진에서는 강관이다.
fn suburban(c: &Course, d: f64) -> Option<SupportType> {
    use SupportType::{Lattice, Tube};
    let id = c.nearest(d).stop.code.as_str();
    match &*c.line.code {
        "K4" => match number(id) as i32 {
            443..=445 | 455 | 456 => Some(Lattice),
            446..=454 => Some(Tube),
            _ => None,
        },
        "Kd" => match k_number(id)? {
            233 | 257 | 258 => Some(Lattice),
            248 | 249 | 251..=256 | 259..=267 => Some(Tube),
            _ => None,
        },
        "Ki" if matches!(id, "S11" | "S12") => Some(Tube),
        _ => None,
    }
}
/// 승강장 옆의 문형이 네모 살 기둥이 아닌 곳. 급전선의 높이는 그대로다. 한남(19666), 응봉(26740), 상봉(28843), 인천(27324)은
/// 배방(538), 개화(39367, 7343)는 격자, 개봉(26752), 동인천(244), 동두천(25642), 전곡(28756), 평내호평(52879), 가평(26912), 경강선(19801, 682)은 둥근 강관이다.
pub(super) fn platform_columns(c: &Course, d: f64) -> Option<SupportType> {
    if WEB_LOOK {
        return None;
    }
    if drop_posts(c, d) || &*c.line.code == "Kh" {
        return Some(SupportType::Tube);
    }
    match &*c.nearest(d).stop.code {
        "K113" | "K115" | "K120" | "161" | "P174" | "901" => Some(SupportType::Lattice),
        "143" | "160" | "101" | "100-2" | "P128" | "P134" => Some(SupportType::Tube),
        _ => suburban(c, d),
    }
}
/// 두 선로를 문형 하나가 건너는 역 둘레: 보산(19542), 가능(26459), 창동(25908), 월계(26745), 석계(26464), 신이문(27190),
/// 회기(25953, 21560), 응봉(28832), 양정(28033), 청평(18913), 굴봉산(27263), 남춘천(26914). 회기는 세 노선이 같다.
pub(super) fn pair_portals(c: &Course, d: f64) -> bool {
    !WEB_LOOK && (daegok_mains(c, d)
        || matches!(
            &*c.nearest(d).stop.code,
            "102" | "109" | "116" | "118" | "120" | "121" | "123" | "K115" | "K118" | "K125" | "P132" | "P135" | "P139"
        ))
}
/// 대곡 승강장 밖에서 가운데 두 본선을 건너는 문형. 둥근 기둥에 강관 한 가닥이 걸린다(44190). 승강장 옆은 트러스다(24872).
/// 어느 쪽 끝을 찍은 것인지 몰라 두 쪽을 같게 두었다.
fn daegok_mains(c: &Course, d: f64) -> bool {
    let st = c.nearest(d);
    c.line.code.starts_with("Kc") && st.stop.code == "K322" && js::abs(d - st.d) > platform_reach(c, st, d - st.d) + 20.
}
/// 전주가 살을 엮은 것이 아니라 속 찬 H형강인 역 둘레: 세마(52912, 52853), 평택(25519), 직산(18860, 34323), 계양(41303,
/// 43313), 서빙고(19663), 창동(25908), 석계(26464), 회기(25953). 평택은 확실하지 않다. 역 사이가 같은지는 모른다.
pub(super) fn solid_columns(c: &Course, d: f64) -> bool {
    !WEB_LOOK && matches!(&*c.nearest(d).stop.code, "P158" | "P165" | "P167" | "I110" | "K112" | "116" | "120" | "123" | "K118")
}
/// 2, 3, 4호선에서 두 선로의 바깥에 전주가 하나씩 서는 구간. 역과 역 사이까지 같다는 것은 짐작이다.
fn single_stretch(c: &Course, d: f64) -> bool {
    let st = c.nearest(d);
    let toward = |code: &str| c.stations.iter().any(|s| s.stop.code == code && (s.d - st.d) * (d - st.d) > 0. && js::abs(s.d - st.d) < 3500.);
    match (&*c.line.code, &*st.stop.code) {
        ("K2", "212" | "213" | "214" | "215") | ("K4", "409" | "410" | "411" | "412") => true,
        ("K2", "237") => toward("238"),
        ("K2", "238") => toward("237"),
        ("K3", "335") => toward("336"),
        ("K3", "336") => toward("335"),
        _ => false,
    }
}
/// 급전선을 빔 위의 틀에 매단 문형이 서는 역 둘레: 용답(26597), 신답(138), 신대방(27397), 지축(55385), 동작(47223),
/// 도봉산(28240). 승강장 옆은 지붕과의 간격을 확인하지 못해 넣지 않는다. 옆 역까지의 가운데에서 바뀌는 것은 짐작이다.
fn raised_feeders(c: &Course, d: f64) -> bool {
    let line = c.line.code.get(..2).unwrap_or("");
    matches!((line, &*c.nearest(d).stop.code), ("K2", "211-1" | "211-2" | "231") | ("K3", "319") | ("K4", "431") | ("K7", "710"))
}
/// 두 선로의 급전선이 내린 기둥 위의 좁은 틀 하나에 함께 걸리는 곳. 지축(55385)의 틀은 약 1.3 m다. 도봉산(28240)과
/// 동작(47223)에서는 선로마다 틀이 하나씩이다.
pub(super) fn feeders_together(c: &Course, d: f64) -> bool {
    LACED && !WEB_LOOK && matches!(c.line.code.get(..2), Some("K2" | "K3")) && raised_feeders(c, d)
}
/// 문형인데도 팔이 양쪽 기둥에서 나오는 곳: 당산(177)과 동작(47223).
pub(super) fn arms_from_masts(c: &Course, d: f64) -> bool {
    !WEB_LOOK && matches!((&*c.line.code, &*c.nearest(d).stop.code), ("K2", "237" | "238") | ("K4", "431"))
}
/// 그 구간의 전주가 단독주인지. 당산철교에서는 다섯에 하나쯤 문형이 섞인다(27748). 몇 번째인지는 모른다.
pub(super) fn single_masts(c: &Course, d: f64) -> bool {
    if WEB_LOOK || !single_stretch(c, d) || under_road(c, d) {
        return false;
    }
    let mixed = matches!(&*c.nearest(d).stop.code, "237" | "238");
    !(mixed && js::round((numbered_at(c, d) - ORIGIN) / span(c)) % 5. == 0.)
}

/// The three digits of a code such as `K118`.
fn k_number(id: &str) -> Option<u32> {
    id.strip_prefix('K').filter(|n| n.len() == 3)?.parse().ok()
}
/// Jungang line from Dosim to Jipyeong: one steel tube spans the roads instead
/// of a truss (photographs 25830, 427, 28750, 25296 and 1970, Dosim itself is
/// an assumption). So it does at Korea Aerospace University (27187), Neunggok
/// (27940, 41497), Ilsan (46879) and Uncheon (31404). 서해선의 능곡도 같다(18733).
pub fn tube_portal(c: &Course, d: f64) -> bool {
    if !WEB_LOOK && &*c.line.code == "Ki" && c.nearest(d).stop.code == "S12" {
        return true;
    }
    if !WEB_LOOK && daegok_mains(c, d) {
        return true;
    }
    c.line.code.starts_with("Kc") && k_number(&c.nearest(d).stop.code).is_some_and(|n| matches!(n, 127..=138 | 318 | 321 | 326 | 336))
}

pub fn feeder_height(kind: SupportType) -> f64 {
    use SupportType::*;
    match kind {
        Crossbeam | HanBank => 7.67,
        Lattice | Concrete | Tube | Airport => 7.48,
        _ => 6.02,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    /// The masts on the open line beside three stations are of the photographed kind for the
    /// trains of both directions, and hold the feeder as high as those of the next stations.
    #[test]
    fn the_janghang_line_has_steel_masts_where_they_were_seen() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1.0_f64, -1.0_f64] {
            let (plan, tracks) = departure(&data, "K1S", 0, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            for (code, seen) in [("P172", SupportType::Lattice), ("P173", SupportType::Lattice), ("P176", SupportType::Lattice), ("P177", SupportType::Tube)] {
                let st = c.stations.iter().find(|s| s.stop.code == code).unwrap();
                let want = if WEB_LOOK { SupportType::Concrete } else { seen };
                let kinds: Vec<_> = (0_i32..80)
                    .map(|i| st.d + f64::from(i - 40) * 25.)
                    .filter(|d| *d > 0. && *d < c.length && c.nearest(*d).stop.code == code)
                    .filter(|d| !under_road(&c, *d))
                    .map(|d| support_type(&c, d))
                    .filter(|k| *k != SupportType::Low)
                    .collect();
                assert!(!kinds.is_empty() && kinds.iter().all(|k| *k == want), "{dir} {code} {kinds:?}");
                assert_eq!(feeder_height(want), feeder_height(SupportType::Concrete));
            }
        }
    }

    /// Past the platforms of three stations every line that calls there has laced masts, for the
    /// trains of both directions, and the next stations keep theirs.
    #[test]
    fn laced_masts_stand_past_the_platforms_where_they_were_seen() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for (line, codes, next) in [
            ("Kc", &["K117", "K120"][..], "K118"),
            ("Kf", &["K117", "K120"], "K118"),
            ("Kd", &["K209"], "K210"),
            ("K9", &["901"], "902"),
            ("Ka", &["I110", "I111"], "I109"),
            ("K1", &["102"], "103"),
            ("K1", &["114", "115", "118", "121"], "113"),
        ] {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0. { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let laced = |code: &str| -> Vec<bool> {
                    let st = c.stations.iter().find(|s| s.stop.code == code).unwrap();
                    (0_i32..160)
                        .map(|i| st.d + f64::from(i - 80) * 25.)
                        .filter(|d| *d > 0. && *d < c.length && c.nearest(*d).stop.code == code)
                        .filter(|d| js::abs(d - st.d) > platform_reach(&c, st, d - st.d) + 20.)
                        .filter(|d| !under_road(&c, *d))
                        .map(|d| support_type(&c, d) == SupportType::Lattice)
                        .collect()
                };
                for code in codes {
                    let found = laced(code);
                    assert!(!found.is_empty() && found.iter().all(|k| *k != WEB_LOOK), "{line} {dir} {code} {found:?}");
                }
                assert!(laced(next).iter().all(|k| !k), "{line} {dir} {next}");
            }
        }
    }

    /// 사진으로 본 역 둘레의 꼴. 두 방향이 같다.
    #[test]
    fn suburban_and_viaduct_masts_are_of_the_kinds_in_the_photographs() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for (line, code, kind) in [
            ("K4", "443", SupportType::Lattice),
            ("K4", "450", SupportType::Tube),
            ("K4", "455", SupportType::Lattice),
            ("K4", "410", SupportType::Lattice),
            ("Kd", "K233", SupportType::Lattice),
            ("Kd", "K249", SupportType::Tube),
            ("Kd", "K264", SupportType::Tube),
            ("K2", "214", SupportType::Lattice),
            ("K2", "231", SupportType::Lattice),
            ("K2S", "211-1", SupportType::Lattice),
            ("K3", "319", SupportType::Lattice),
            ("K4", "431", SupportType::Lattice),
            ("K7", "710", SupportType::Lattice),
        ] {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0. || line == "K2" { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let st = c.stations.iter().find(|s| s.stop.code == code).unwrap();
                let kinds: Vec<_> = (0_i32..160)
                    .map(|i| st.d + f64::from(i - 80) * 25.)
                    .filter(|d| *d > 0. && *d < c.length && c.nearest(*d).stop.code == code && !c.tunnel(*d))
                    .filter(|d| js::abs(d - st.d) > platform_reach(&c, st, d - st.d) + 20. && !under_road(&c, *d))
                    .map(|d| support_type(&c, d))
                    .collect();
                assert!(!kinds.is_empty() && kinds.iter().all(|k| *k == kind), "{line} {dir} {code} {kinds:?}");
            }
        }
    }

    /// The masts on both sides of a road over the line are of the kind from before.
    #[test]
    fn no_laced_masts_stand_under_the_roads_over_the_line() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for (line, roads, before) in [
            ("Kc", &ROADS_OVER[..3], SupportType::Low),
            ("Kd", &ROADS_OVER[2..3], SupportType::Low),
            ("Kf", &ROADS_OVER[..2], SupportType::Tube),
            ("K1S", &ROADS_OVER[3..5], SupportType::Concrete),
        ] {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0. { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                for [x, z] in roads {
                    let away = |d: f64| js::hypot(&[c.frame(d).x - x, c.frame(d).z - z]);
                    let marks = (0_i32..(c.length / 5.) as i32).map(|i| f64::from(i) * 5.);
                    let at = marks.min_by(|a, b| away(*a).total_cmp(&away(*b))).unwrap();
                    assert!(away(at) < 30., "{line} {dir} {x} {z} {}", away(at));
                    for d in [at - 30., at, at + 30.] {
                        let kind = support_type(&c, d);
                        assert!(kind == before || kind == SupportType::Low, "{line} {dir} {x} {z} {kind:?}");
                    }
                }
            }
        }
    }
}
