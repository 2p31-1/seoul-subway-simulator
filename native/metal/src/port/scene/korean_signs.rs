//! Platform signs of the Seoul network (src/scene/koreanSigns.ts).
use super::platform_finish::{Lintel, door_finish, lintel};
use super::sign_readings::{readings, strip_reading};
use super::station_plaques::spread;
use super::stations::cheongnyangni::cheongnyangni;
use super::stations::door_heads::door_head;
use super::stations::houses::station_house;
use super::stations::kcw_goyang::plain_exit;
use super::stations::kcw_survey::{amber_exit, plain_lintel};
use super::stations::line34_boards::{paint_way_out, way_out};
use crate::canvas::{hex, Align, Baseline, Font, Gradient, Ink, Outline, Pen, Stack};
use crate::course::Platform;
use crate::identity::display_line;
use crate::js;
use crate::lines::{Line, Stop};
use crate::material::WEB_LOOK;
use crate::operators::{self, Operator, Slot};
use crate::seoul::line1_boards::{Board, BoardLook, Ground, board_english};
use std::sync::Arc;

const BLUE: Ink = hex(0x07559d);
const INK: Ink = hex(0x181f26);
const WHITE: Ink = hex(0xfcfcf8);
const YELLOW: Ink = hex(0xffd327);
// As printed on the window board (Commons: Namwirye station 821.jpg).
pub const NAMWIRYE_READING: &str = "南慰礼   ナムィレ";
// The space and size available inside a transfer rondel differ from a map key.
// Keep the pair of short names together, particularly at Oksu and Wangsimni.
fn transfers(code: &str) -> Option<&'static str> {
    Some(match code {
        "Kc" => "경의중앙",
        "Kd" => "수인분당",
        "Ke" => "공항철도",
        "Kf" => "경춘",
        "Kg" => "신분당",
        "Kh" => "경강",
        "Ki" => "서해",
        "Kl" => "우이신설",
        "Kn" => "신림",
        "Ka" => "인천1",
        "Kb" => "인천2",
        "Ko" => "GTX-A",
        _ => return None,
    })
}
/// `stop === next`: the same station object.
pub(super) fn same(stop: &Stop, other: Option<&Stop>) -> bool {
    other.is_some_and(|s| std::ptr::eq(stop, s))
}
/// `text.split(' ')[0]`
pub(super) fn word(text: &str) -> &str {
    text.split(' ').next().unwrap()
}
/// `+code`: NaN when the station code has letters or a suffix.
pub(super) fn address(code: &str) -> f64 {
    if code.bytes().all(|c| c.is_ascii_digit()) {
        code.parse().unwrap_or(0.)
    } else {
        f64::NAN
    }
}
pub(super) fn station_reading(s: &Stop) -> &'static str {
    if let Some(strip) = strip_reading(&s.code) {
        return strip;
    }
    // The third line carries the second name too (990, 34054).
    if s.code == "G106" {
        return "沙隅(金浦市厅)   サウ(キンポ市庁)";
    }
    // Some AREX stops share the same characters across the two columns.
    let value = readings(&s.name).unwrap_or_default();
    let mut parts = value.split_whitespace();
    match (parts.next(), parts.next()) {
        (Some(a), Some(b)) if a == b => a,
        _ => value,
    }
}
// The network uses numeric shorthand. On the station sign the number
// is followed by its Korean reading and the street suffix.
fn english(s: &Stop) -> &str {
    match &*s.name {
        "을지로입구" => "Euljiro 1(il)-ga",
        "을지로3가" => "Euljiro 3(sam)-ga",
        "을지로4가" => "Euljiro 4(sa)-ga",
        "종로3가" => "Jongno 3(sam)-ga",
        "종로5가" => "Jongno 5(o)-ga",
        "동대문역사문화공원" => "Dongdaemun History & Culture Park",
        "홍대입구" => "Hongik Univ.",
        "인천공항2터미널" => "Incheon Int'l Airport Terminal 2",
        "사우" if s.code == "G106" => "Sau(Gimpo City Hall)",
        _ => &s.en,
    }
}
/// Names on the platform boards that could be read on photographs, for one
/// direction of a line: `up` follows the order of its stops. The nearest name
/// comes first, also where the board has its arrow at the right and runs the
/// other way. Danggogae on two boards of the Ansan section is Buramsan now.
pub(super) fn read_board(line: &str, code: &str, up: bool) -> Option<&'static [&'static str]> {
    let line = if line.starts_with("K5") { "K5" } else { line };
    let names: &'static [&'static str] = match (line, code, up) {
        // 4508.
        ("K2", "202", false) => &["시청", "홍대입구", "당산", "신도림"],
        // 4506.
        ("K2", "207", false) => &["신당", "동대문역사문화공원", "충정로", "신도림"],
        // 4760.
        ("K2", "208", false) => &["을지로3가", "시청", "신촌"],
        // 4715.
        ("K2", "211", false) => &["왕십리", "동대문역사문화공원", "을지로3가", "시청"],
        // 4718, 4524, 4525, 5321.
        ("K2", "212" | "213" | "214" | "215", false) => &["성수", "왕십리", "을지로3가", "시청"],
        // 29777.
        ("K2", "217", false) => &["잠실", "건대입구", "성수", "왕십리", "신당", "동대문역사문화공원"],
        // 4647, 4607, 4606.
        ("K2", "218" | "219" | "221", false) => &["잠실", "성수", "왕십리", "을지로3가"],
        // 4604, 4603.
        ("K2", "224" | "225", false) => &["교대", "잠실", "성수", "왕십리"],
        // 4571.
        ("K2", "228", false) => &["사당", "교대", "잠실", "성수"],
        // 4516, 29732.
        ("K2", "231", false) => &["신림", "사당", "교대", "강남", "선릉", "잠실"],
        // 37131.
        ("K2", "235", false) => &["신도림", "대림", "사당", "교대", "강남", "선릉", "잠실"],
        // 4686.
        ("K2", "240", false) => &["신도림", "사당", "교대", "선릉"],
        // 4559, 4708.
        ("K2", "241" | "242", false) => &["영등포구청", "신도림", "사당", "교대"],
        // 29701.
        ("K2", "243", false) => &["이대", "신촌", "합정", "영등포구청", "신도림", "대림", "사당", "교대"],
        // 4714.
        ("K2S", "211", true) => &["용답", "신답", "용두", "신설동"],
        // 4712.
        ("K2S", "211-2", true) => &["신설동", "청량리", "소요산", "서울역"],
        // 4711.
        ("K2S", "211-3", true) => &["신설동"],
        // 4702.
        ("K2D", "234", true) => &["도림천", "양천구청", "신정네거리", "까치산"],
        // 4703.
        ("K2D", "234-1", true) => &["양천구청", "신정네거리", "까치산"],
        // 4704.
        ("K2D", "234-2", true) => &["신정네거리", "까치산"],
        // 4705.
        ("K2D", "234-3", true) => &["까치산"],
        // 7413.
        ("Kd", "K209", true) => &["왕십리", "선릉", "수원"],
        // 30496.
        ("Kd", "K210", true) => &["선릉", "기흥", "수원", "인천"],
        // 5320.
        ("Kd", "K211", true) => &["강남구청", "수원", "인천"],
        // 5542, 5545.
        ("Kd", "K213", true) => &["선정릉", "죽전", "망포"],
        ("Kd", "K213", false) => &["압구정로데오", "서울숲", "왕십리"],
        // 4410.
        ("Kd", "K214", true) => &["선릉", "수원", "인천"],
        // 4953.
        ("Kd", "K215", true) => &["모란", "기흥", "수원", "인천"],
        // 25921.
        ("Kd", "K225", false) => &["복정", "수서", "도곡", "선릉"],
        // 5756.
        ("Kd", "K231", true) => &["오리", "죽전", "보정"],
        // 4632, 6054.
        ("Kd", "K227", true) => &["서현", "기흥", "수원", "인천"],
        // 4754.
        ("Kd", "K229", true) => &["정자", "기흥", "수원", "인천"],
        // 4631, 4629, 4628.
        ("Kd", "K230" | "K235" | "K236", true) => &["기흥", "수원", "인천"],
        // 4752.
        ("Kd", "K233", true) => &["기흥", "망포", "수원", "인천"],
        // 4630.
        ("Kd", "K234", true) => &["구성", "기흥", "수원", "인천"],
        // 4458.
        ("Kd", "K237", true) => &["상갈", "망포", "수원", "인천"],
        // 4626, 6057.
        ("Kd", "K238", true) => &["망포", "수원", "인천"],
        // 4625, 6058.
        ("Kd", "K239", true) => &["영통", "망포", "수원", "인천"],
        // 4624.
        ("Kd", "K240", true) => &["망포", "수원", "오이도", "인천"],
        // 4623.
        ("Kd", "K241", true) => &["매탄권선", "수원", "오이도", "인천"],
        // 4554.
        ("Kd", "K242", true) => &["수원시청", "오이도", "인천"],
        // 4553, 6061.
        ("Kd", "K243", true) => &["매교", "수원", "오이도", "인천"],
        // 4551.
        ("Kd", "K244", true) => &["수원", "오이도", "인천"],
        // 6185.
        ("Kd", "K254", true) => &["안산", "인천"],
        // 6183.
        ("Kd", "K255", true) => &["신길온천", "오이도", "인천"],
        // 6182.
        ("Kd", "K256", true) => &["정왕", "오이도", "인천"],
        // 7406.
        ("Kd", "K260", true) => &["소래포구", "인천"],
        // 5842, the row of this line.
        ("Kd", "K254", false) => &["수원", "왕십리", "청량리"],
        // 985.
        ("Kd", "K256", false) => &["안산", "서울역", "불암산", "왕십리"],
        // 6181.
        ("Kd", "K257", true) => &["오이도", "원인재", "인천"],
        // 416.
        ("Ko", "X106", false) => &["연신내", "대곡", "킨텍스", "운정중앙"],
        // 4436.
        ("Kg", "D13", true) => &["광교"],
        // 4574, 4457, 38495, 38487, 6140, 38480.
        ("Kn", "S402" | "S404" | "S405" | "S406" | "S407", true) => &["신림", "관악산(서울대)"],
        // 4573.
        // 41910.
        ("Kn", "S404", false) => &["대방", "샛강"],
        // 6943.
        ("Kn", "S409", true) => &["관악산(서울대)"],
        // 107, 45356, 108 and 6936. At Sillim only the hall says so (23542).
        ("Kn", "S406" | "S407" | "S408", false) => &["보라매", "샛강"],
        ("Kn", "S403", true) => &["보라매", "관악산(서울대)"],
        // 4572, 2277.
        ("Kn", "S408", true) => &["서원", "관악산(서울대)"],
        // 4546.
        ("K5", "514", true) => &["까치산", "왕십리", "천호", "하남검단산", "마천"],
        // 4540.
        ("K5", "524", true) => &["신길", "여의도", "하남검단산", "마천"],
        // 4431.
        ("K5", "534", true) => &["왕십리", "하남검단산", "마천"],
        // 4510.
        ("K5", "538", true) => &["왕십리", "군자", "하남검단산", "마천"],
        // 30419.
        ("K5", "543", true) => &["하남검단산", "마천"],
        // 29938.
        ("Kd", "K245", false) => &["매교", "선릉", "왕십리(청량리)"],
        // 6191.
        ("Kd", "K246", false) => &["수원", "수서", "왕십리"],
        // 6190.
        ("Kd", "K247", false) => &["고색", "수원", "왕십리"],
        // 6189.
        ("Kd", "K248", false) => &["오목천", "수원", "왕십리"],
        // 6188.
        ("Kd", "K249", false) => &["어천", "수원", "왕십리"],
        // 6187.
        ("Kd", "K250", false) => &["야목", "수원", "왕십리"],
        // 6209.
        ("Kd", "K251", false) => &["사리", "수원", "왕십리"],
        // 6186.
        ("Kd", "K253", false) => &["중앙", "불암산", "왕십리"],
        // 4622.
        ("Kd", "K258", false) => &["정왕", "왕십리", "불암산"],
        // 4620.
        ("Kd", "K259", false) => &["오이도", "수원", "왕십리"],
        // 30136.
        ("Kd", "K260", false) => &["달월", "왕십리"],
        // 4619.
        ("Kd", "K261", false) => &["월곶", "수원", "왕십리"],
        // 30131.
        ("Kd", "K262", false) => &["소래포구", "수원", "왕십리"],
        // 4618.
        ("Kd", "K263", false) => &["인천논현", "수원", "왕십리"],
        // 30128.
        ("Kd", "K264", false) => &["호구포", "수원", "왕십리"],
        // 4298.
        ("Kd", "K265", false) => &["남동인더스파크", "수원", "왕십리"],
        // 4617.
        ("Kd", "K266", false) => &["원인재", "수원", "왕십리"],
        // 30123.
        ("Kd", "K267", false) => &["연수", "수원", "왕십리"],
        // 4616.
        ("Kd", "K269", false) => &["송도", "오이도", "수원", "왕십리"],
        // 4614.
        ("Kd", "K270", false) => &["인하대", "수원", "왕십리"],
        // 4613.
        ("Kd", "K271", false) => &["숭의", "오이도", "수원", "왕십리"],
        // 38459, 38452, 38446.
        ("Kn", "S409" | "S410" | "S411", false) => &["신림", "샛강"],
        // 4432.
        ("K5", "534", false) => &["광화문", "김포공항", "방화"],
        // 30419.
        ("K5", "543", false) => &["김포공항", "방화"],
        // 6180.
        ("K5", "554", false) => &["상일동", "강동", "천호", "김포공항", "방화", "마천"],
        // 6179.
        ("K5", "555", false) => &["강일", "천호", "방화"],
        // 6178.
        ("K5", "556", false) => &["미사", "천호", "김포공항", "마천", "방화"],
        // 6177.
        ("K5", "557", false) => &["하남풍산", "천호", "김포공항", "방화", "마천"],
        _ => return None,
    };
    Some(names)
}
/// How bright the board over the platform is drawn. The dark ones shine. The white ones of
/// Line 2 are plain panels, a pale grey under the lamps of the ceiling (4603, 4686, 4702,
/// 4571), and drawn as bright as the dark ones they drown their own thin letters. The
/// value is an estimate.
pub fn board_light(line: &str, code: &str, up: bool) -> f64 {
    let white = line.starts_with("K2") && !dark_board(code) && (way_back(code).is_some() || read_board(line, code, up).is_some());
    if white && !WEB_LOOK { 0.7 } else { 1.23 }
}
/// Two stations of Line 2 have dark boards (4508, 29777).
fn dark_board(code: &str) -> bool {
    matches!(code, "202" | "217")
}
/// English of the names on `read_board` that are not stops of the line itself.
fn far_name(name: &str) -> &'static str {
    match name {
        "왕십리(청량리)" => "Wangsimni (Cheongnyangni)",
        "관악산(서울대)" => "Gwanaksan(Seoul National Univ.)",
        "불암산" => "Buramsan",
        "청량리" => "Cheongnyangni",
        "소요산" => "Soyosan",
        "서울역" => "Seoul Station",
        "마천" => "Macheon",
        "하남검단산" => "Hanam Geomdansan",
        _ => "",
    }
}
/// Boards of last stations, where trains turn back. In the order of the board.
fn way_back(code: &str) -> Option<&'static [(&'static str, &'static str)]> {
    let names: &'static [(&'static str, &'static str)] = match code {
        // 6176.
        "558" => &[("하남시청", "Hanam City Hall"), ("마천", "Macheon"), ("김포공항", "Gimpo Int'l Airport"), ("방화", "Banghwa")],
        // 4725, 5846.
        "P555" => &[("강동", "Gangdong"), ("왕십리", "Wangsimni"), ("김포공항", "Gimpo Int'l Airport"), ("방화", "Banghwa")],
        // 4765.
        "211-4" => &[("성수", "Seongsu"), ("잠실", "Jamsil"), ("종합운동장", "Sports Complex"), ("왕십리", "Wangsimni")],
        // 4707.
        "234-4" => &[("양천구청", "Yangcheon-gu Office"), ("신도림", "Sindorim")],
        // 383, 4351.
        "K272" => &[("수원", "Suwon"), ("왕십리", "Wangsimni")],
        // 4575.
        "S401" => &[("대방", "Daebang"), ("관악산(서울대)", "Gwanaksan(Seoul National Univ.)")],
        // 4463.
        "G109" => &[("양촌", "Yangchon"), ("사우(김포시청)", "Sau(Gimpo City Hall)"), ("고촌", "Gochon")],
        _ => return None,
    };
    Some(names)
}
fn short_name(s: &Stop) -> String {
    // The signs of the Goldline carry the second name (#990, #5255, #34052).
    if s.code == "G106" {
        "사우(김포시청)".into()
    } else if js::length(&s.name) == 2 {
        spread(&s.name, "  ")
    } else {
        s.name.clone()
    }
}
const CITY_HALL_201: &str = "市厅   シチョン";
// "Rail" and "Seoul" are the local faces preloaded by World. Prefer
// Hangul-capable system fonts before the bundled Japanese glyphs.
macro_rules! families {
    ($($name:literal),*) => {
        &["Apple SD Gothic Neo", "Malgun Gothic", "Noto Sans KR", "Noto Sans CJK KR", "NanumGothic", $($name),*]
    };
    ($($first:literal),*; $($name:literal),*) => {
        &[$($first,)* "Apple SD Gothic Neo", "Malgun Gothic", "Noto Sans KR", "Noto Sans CJK KR", "NanumGothic", $($name),*]
    };
}
/// The fonts for a text on a sign of KORAIL (`rail`) or of the city.
pub fn station_font(rail: bool, t: &str) -> Stack {
    if t.chars().any(|c| matches!(c, '一'..='龥' | 'ァ'..='ヶ')) {
        families!("Noto Sans JP Variable", "sans-serif")
    } else if rail {
        families!("Rail"; "sans-serif")
    } else {
        families!("Seoul", "SeoulNamsan"; "sans-serif")
    }
}
/// The colour of a line, which its source gives as `#rrggbb`.
pub(super) fn hue(line: &Line) -> Ink {
    Ink::parse(&line.color).unwrap_or(Ink::BLACK)
}
/// The mark of the airport railway, or an aircraft on a disc in its blue.
pub fn airport_mark(p: &Pen, x: f64, y: f64, r: f64) {
    if operators::symbol(p, Operator::Airport, Slot::SymbolOnDark, [x - r, y - r, 2. * r, 2. * r]) {
        return;
    }
    p.save();
    p.translate(x, y);
    p.scale(r / 100., r / 100.);
    p.set_fill_style(hex(0x159fda));
    p.begin_path();
    p.arc(0., 0., 100., 0., js::PI * 2.);
    p.fill();
    p.set_fill_style(WHITE);
    p.fill_path(&Outline::svg("M-7 -18V-52Q0 -72 7 -52V-18L62 18V30L7 12V42L24 56V65L0 58L-24 65V56L-7 42V12L-62 30V18Z"));
    p.restore();
}
pub fn is_korail(line: &Line, code: &str, outside: bool) -> bool {
    // Seoul Metro operates the original core of Line 1, Jichuk and Sadang.
    // Seoul express trains use the separate surface platforms at 133.
    (line.code.starts_with("K1") && (!(address(code) >= 124. && address(code) <= 133.) || (code == "133" && outside)))
        || (line.code.starts_with("K3") && address(code) < 319.)
        || (line.code.starts_with("K4") && address(code) >= 435.)
        || Operator::of_line(&line.code) == Some(Operator::Rail)
}
// The operator on a platform sign can differ from both the train operator
// and the line name. Incheon Transit covers Kkachiul through Seongnam.
pub struct Agency {
    pub ko: &'static str,
    pub en: &'static str,
}
pub fn station_operator(line: &Line, code: &str, outside: bool) -> Option<Operator> {
    if is_korail(line, code, outside) {
        return Some(Operator::Rail);
    }
    if among(&line.code, "ab") || (line.code == "K7" && address(code) >= 751.) {
        return Some(Operator::Incheon);
    }
    if among(&line.code, "12345678") {
        return Some(Operator::City);
    }
    Operator::of_line(&line.code)
}
pub fn sign_operator(line: &Line, code: &str, outside: bool) -> Agency {
    let book = operators::book();
    station_operator(line, code, outside).map_or(Agency { ko: "", en: "" }, |who| Agency { ko: book.get(who).ko, en: book.get(who).en })
}
/// `/^K[set]/.test(code)`
pub(super) fn among(code: &str, set: &str) -> bool {
    code.strip_prefix('K').and_then(|c| c.chars().next()).is_some_and(|c| set.contains(c))
}
/// What `koreanSigns()` closes over. The drawing functions are methods.
#[derive(Clone)]
pub struct KoreanSigns {
    line: Arc<Line>,
    color: Ink,
    s: Stop,
    siding: Option<String>,
    outside: bool,
    links: Vec<Arc<Line>>,
    extra: &'static str,
    spaced: String,
    rail: bool,
    nine: bool,
    modern: bool,
    metro: bool,
    capsule: bool,
    gangnam: bool,
    namwirye: bool,
    jayang: bool,
    city_hall: bool,
    oksu3: bool,
    oksu_rail: bool,
    kwangwoon: bool,
    suwon: bool,
    arex: bool,
    maglev: bool,
    gold: bool,
    airport: bool,
    hongik: bool,
    hongik_rail: bool,
    pub unseo: bool,
    geumjeong: bool,
    guro_station: bool,
    everline: Option<Ink>,
    uline: bool,
    /// A concourse below the tracks.
    low: bool,
    seoul_metro: bool,
    city_doors: bool,
    /// Names printed straight onto the lintel of the screen doors.
    pub flush: Option<Lintel>,
    /// Korail stations whose door heads carry the names without a plate.
    north_rail: bool,
    pub directional: bool,
}
/// Suin buildings with separate metal letters on the wall.
pub(super) fn plain_face(code: &str) -> bool {
    matches!(code, "K248" | "K249" | "K250" | "K264" | "K266" | "K267") || ("K260"..="K263").contains(&code)
}
/// Surface stations of the Suin section with a blue board above the way in.
pub(super) fn suin_gate(code: &str) -> bool {
    plain_face(code) || matches!(code, "K233" | "K259")
}
/// Those with a name pylon in the forecourt.
pub(super) fn pylons(code: &str) -> bool {
    matches!(code, "K248" | "K259" | "K263" | "K267")
}
/// Halls of the Gyeonggang Line with letters on a roof frame or on the wall,
/// a blue board over the doors and a name pylon by the road.
pub(super) fn ky_face(code: &str) -> bool {
    matches!(code, "K412" | "K413" | "K415" | "K416" | "K417" | "K418" | "K419" | "K420")
}
/// Round plates on the columns between the tracks, photographed at Seolleung,
/// Suseo, Taepyeong, Moran, Imae, Sunae, Jeongja, Migeum and Ori.
pub(super) fn discs(code: &str) -> bool {
    matches!(code, "K215" | "K221" | "K224" | "K225" | "K227" | "K229" | "K230" | "K231" | "K232")
}
/// Violet, blue, sky, teal and green repeat along the line from Giheung.
const EVERLINE_HUES: [u32; 5] = [0x594a92, 0x3c69a8, 0x2683b3, 0x218d86, 0x3a9850];
pub fn everline_hue(code: &str) -> u32 {
    EVERLINE_HUES[(code[1..].parse::<usize>().unwrap() - 110) % 5]
}
/// Platforms of Line 1 rebuilt by 2021 in pale stone with steel lintels.
pub fn renewed(code: &str) -> bool {
    matches!(code, "126" | "128" | "129")
}
/// Hanging signs of the Line 1 tunnel name fixed hubs, whatever the service.
/// Read at Jonggak (#62, #4611), Jegi-dong (#5237), Dongmyo (#25647), Jongno
/// 5-ga (#4433, #27843) and Seoul Station (#25566).
fn line1_hubs(code: &str, dir: f64) -> Option<Vec<(&'static str, &'static str)>> {
    let n = code.parse::<u32>().ok().filter(|n| (125..=133).contains(n))?;
    let names: &[&str] = match n {
        129.. if dir < 0. => &["동대문", "청량리", "광운대", "연천"],
        _ if dir < 0. => &["청량리", "광운대", "연천"],
        133 => &["용산", "신길", "신도림", "천안", "인천"],
        129 => &["종로3가", "시청", "서울역", "신도림", "인천", "신창"],
        127 => &["동대문", "서울역", "신도림", "인천", "천안"],
        125 => &["서울역", "용산", "신도림", "신창", "인천"],
        _ => &["서울역", "신도림", "신창", "인천"],
    };
    let english = |name: &str| match name {
        "종로3가" => "Jongno 3(sam)-ga",
        "시청" => "City Hall",
        "서울역" => "Seoul Station",
        "용산" => "Yongsan",
        "신길" => "Singil",
        "신도림" => "Sindorim",
        "인천" => "Incheon",
        "천안" => "Cheonan",
        "신창" => "Sinchang",
        "동대문" => "Dongdaemun",
        "청량리" => "Cheongnyangni",
        "광운대" => "Kwangwoon Univ.",
        _ => "Yeoncheon",
    };
    Some(names.iter().map(|&name| (name, english(name))).collect())
}
/// Seongsu prints the names in white straight on its bare metal head.
fn bare_head(line: &Line, s: &Stop) -> bool {
    line.code.starts_with("K2") && s.code == "211"
}
/// `low` marks a concourse below the tracks, whose exit boards point down.
pub fn korean_signs(line: &Arc<Line>, st: &Platform, links: &[Arc<Line>], low: bool) -> KoreanSigns {
    let s = &st.stop;
    let rail = is_korail(line, &s.code, st.outside);
    let nine = line.code.starts_with("K9");
    let modern = nine && address(&s.code) >= 931.;
    let metro = among(&line.code, "1234");
    let capsule = (metro && !rail) || (line.code.starts_with("Kd") && !st.outside);
    let gangnam = line.code == "K2" && s.code == "222";
    let namwirye = line.code == "K8" && s.code == "821";
    let jayang = line.code == "K7" && s.code == "728";
    let city_hall = line.code == "K2" && s.code == "201";
    let oksu3 = line.code == "K3" && s.code == "335";
    let oksu_rail = line.code == "Kc" && s.code == "K114";
    let extra = if namwirye {
        NAMWIRYE_READING
    } else if city_hall {
        CITY_HALL_201
    } else {
        station_reading(s)
    };
    let spaced = short_name(s);
    let kwangwoon = rail && s.code == "119";
    // Door heads below ground on the Suin–Bundang line share one enamel strip.
    let suwon = matches!(&*line.code, "Kd" | "Kh") && !st.outside;
    let arex = line.code == "Ke";
    let maglev = line.code == "Kp";
    let gold = line.code == "Km";
    let airport = arex && (s.code == "A10" || s.code == "A11");
    let hongik = arex && s.code == "A03";
    let hongik_rail = line.code.starts_with("Kc") && matches!(&*s.code, "K311" | "K312" | "K313" | "K314" | "K315");
    let unseo = arex && s.code == "A08";
    let geumjeong = line.code == "K4" && s.code == "443";
    let guro_station = rail && s.code == "141";
    let everline = (line.code == "Kk").then(|| hex(everline_hue(&s.code)));
    let seoul_metro = station_operator(line, &s.code, st.outside) == Some(Operator::City);
    // Beyond Onsu another operator runs the stations, but the grey door heads
    // carry the same small white names (#18797, #6654, #302, #18790, #4846).
    let city_doors = seoul_metro || line.code == "K7";
    let uline = line.code.starts_with("Kj") && s.code.starts_with('U');
    let special = gangnam || kwangwoon || namwirye || suwon || geumjeong || guro_station || hongik_rail;
    let banded = door_head(&line.code, &s.code).is_some_and(|head| head.band.is_some());
    let printed = city_doors && (!jayang || !WEB_LOOK) && !special && !bare_head(line, s) && !banded;
    // Korail prints the names on the door heads themselves, on the surface and below it:
    // Line 1 (#3882, #4976, #1049, #5259), Line 3 (#4867), Line 4 (#20133, #7409, #983),
    // the Suin-Bundang (#5106, #30119) and Gyeonggang (#660) lines, besides the
    // Gyeongui-Jungang and Gyeongchun lines.
    let north_rail = rail && !oksu_rail && !hongik_rail && among(&line.code, "134cdfh");
    let directional = uline || north_rail || city_doors || kwangwoon || suwon || hongik_rail || (rail && st.outside) || arex || maglev || gold;
    let flush = if north_rail { Some(Lintel::Pale) } else { lintel(&line.code, &s.code).filter(|_| printed) };
    KoreanSigns {
        line: line.clone(),
        color: hue(line),
        s: s.clone(),
        siding: st.siding.clone(),
        outside: st.outside,
        links: links.to_vec(),
        extra,
        spaced,
        rail,
        nine,
        modern,
        metro,
        capsule,
        gangnam,
        namwirye,
        jayang,
        city_hall,
        oksu3,
        oksu_rail,
        kwangwoon,
        suwon,
        arex,
        maglev,
        gold,
        airport,
        hongik,
        hongik_rail,
        unseo,
        geumjeong,
        guro_station,
        everline,
        uline,
        low,
        seoul_metro,
        city_doors,
        flush,
        north_rail,
        directional,
    }
}
/// The hanging boards of the airport railway that were photographed, in the
/// order they are read. Elsewhere the board is made up from the hubs ahead.
/// Only Terminal 1 (#413) has the service and platform number on the board;
/// the others have the names and the mark of the line alone.
fn airport_hubs(code: &str, towards_seoul: bool) -> Option<&'static [(&'static str, &'static str)]> {
    const SEOUL: (&str, &str) = ("서울역", "Seoul Station");
    const GONGDEOK: (&str, &str) = ("공덕", "Gongdeok");
    const HONGIK: (&str, &str) = ("홍대입구", "Hongik Univ.");
    const DMC: (&str, &str) = ("디지털미디어시티", "Digital Media City");
    const GIMPO: (&str, &str) = ("김포공항", "Gimpo Int'l Airport");
    const GYEYANG: (&str, &str) = ("계양", "Gyeyang");
    const GEOMAM: (&str, &str) = ("검암", "Geomam");
    const CHEONGNA: (&str, &str) = ("청라국제도시", "Cheongna Int'l City");
    const UNSEO: (&str, &str) = ("운서", "Unseo");
    const AIRPORT: (&str, &str) = ("인천국제공항", "Incheon Int'l Airport");
    Some(match (code, towards_seoul) {
        // #4415, #972, #4348
        ("A03", false) => &[AIRPORT, GEOMAM, GYEYANG, GIMPO, DMC],
        ("A042", false) => &[GIMPO, GYEYANG, GEOMAM, AIRPORT],
        ("A06", false) => &[AIRPORT, UNSEO, CHEONGNA, GEOMAM],
        // #6408, #973, #413, #526
        ("A042", true) => &[SEOUL, HONGIK],
        ("A06", true) => &[GIMPO, HONGIK, GONGDEOK, SEOUL],
        ("A10", true) => &[GEOMAM, GIMPO, HONGIK, SEOUL],
        ("A11", true) => &[SEOUL, HONGIK, GIMPO],
        // #44808: the same names as the board made up for Geomam.
        ("A072", false) => &[UNSEO, ("공항화물청사", "Cargo Terminal"), AIRPORT],
        _ => return None,
    })
}
impl KoreanSigns {
    fn label(&self, p: &Pen, t: &str, x: f64, y: f64, size: f64, w: f64, c: Ink, weight: u16) {
        p.set_font(Font::new(station_font(self.rail, t), weight, size));
        p.set_fill_style(c);
        p.set_text_align(Align::Center);
        p.set_text_baseline(Baseline::Middle);
        p.fill_text(t, x, y, w);
    }
    fn badge(&self, p: &Pen, x: f64, y: f64, r: f64, value: &str, tint: Ink, letter: Ink) {
        p.set_fill_style(tint);
        p.begin_path();
        p.arc(x, y, r, 0., js::PI * 2.);
        p.fill();
        p.set_stroke_style(WHITE);
        p.set_line_width(r * 0.067);
        p.stroke();
        self.label(p, value, x, y + 1., r * (if js::length(value) < 3 { 1.19 } else { 0.81 }), r * 1.69, letter, 700);
    }
    fn transfer(&self, p: &Pen, l: &Line, x: f64, y: f64, r: f64) {
        self.badge(p, x, y, r, transfers(&l.code).unwrap_or(display_line(&l.code).short), hue(l), WHITE);
    }
    fn horizontal(&self, p: &Pen, x: f64, y: f64, side: f64, length: f64, hue: Ink) {
        p.save();
        p.translate(x, y);
        p.scale(side * length / 50., length / 50.);
        p.set_fill_style(hue);
        p.fill_path(&Outline::svg("M-25 -2H17L0 -19L3 -22L25 0L3 22L0 19L17 2H-25Z"));
        p.restore();
    }
    fn up(&self, p: &Pen, x: f64, y: f64, r: f64, hue: Ink) {
        p.save();
        p.translate(x, y);
        p.scale(r / 52., r / 52.);
        p.set_fill_style(hue);
        p.fill_path(&Outline::svg("M-5 52V-32L-40 3V-11L0-51L40-11V3L5-32V52Z"));
        p.restore();
    }
    fn logo(&self, p: &Pen, x: f64, y: f64, size: f64) {
        operators::word(p, Operator::Rail, Slot::WordOnDark, [x - size * 2., y - size * 0.52, size * 4., size * 1.04], WHITE);
    }
    // Commons: Oksu Station (Gyeongui Jungang Line) 20220430 004.jpg.
    // The old enamel uses hollow numbered rings and an unbroken yellow blade.
    fn oksu_enamel(&self, p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
        p.set_fill_style(hex(0x074396));
        p.fill_rect(0., 0., 920., 320.);
        p.set_stroke_style(hex(0xf2f2e8));
        p.set_line_width(3.);
        p.stroke_rect(2., 2., 916., 316.);
        let ring = |p: &Pen, value: &str, x: f64, y: f64, r: f64| {
            p.begin_path();
            p.arc(x, y, r, 0., js::PI * 2.);
            p.set_line_width(1.9);
            p.set_stroke_style(WHITE);
            p.stroke();
            self.label(p, value, x, y, js::round(r * 0.65), 1.71 * r, WHITE, 500);
        };
        ring(p, &self.s.code, 253., 118., 41.);
        self.label(p, "옥   수", 461., 121., 130., 312., WHITE, 700);
        self.label(p, english(&self.s), 354., 198., 57., 160., WHITE, 700);
        self.label(p, "玉  水", 564., 198., 47., 140., WHITE, 700);
        for (o, stop) in [(-side, prev), (side, next)] {
            let Some(stop) = stop else {
                continue;
            };
            let x = 460. + o * 360.;
            ring(p, &stop.code, x, 125., 23.);
            self.label(p, &short_name(stop), x, 177., 37., 93., WHITE, 700);
            self.label(p, english(stop), x - 19., 211., 16., 70., WHITE, 500);
            self.label(p, word(station_reading(stop)), x + 37., 211., 13., 37., WHITE, 500);
        }
        p.save();
        p.translate(460., 235.);
        p.scale(side, 1.);
        p.set_fill_style(YELLOW);
        p.fill_path(&Outline::svg("M-456 0H403L372 36H347L368 13H-456Z"));
        p.restore();
        self.logo(p, 460., 288., 46.);
    }
    // The long window rail at Oksu has a pale teal transfer strip above
    // the orange directional panel (20220430 001 and 20221228 002).
    fn oksu_wall(&self, p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
        let orange = hex(0xdf601c);
        p.set_fill_style(hex(0x66b8af));
        p.fill_rect(0., 63., 1536., 45.);
        p.set_fill_style(orange);
        p.fill_rect(0., 108., 1536., 77.);
        for (o, stop) in [(-side, prev), (side, next)] {
            let Some(stop) = stop else {
                continue;
            };
            let x = 768. + o * 565.;
            p.set_fill_style(WHITE);
            p.begin_path();
            p.arc(x - 137., 146., 22., 0., js::PI * 2.);
            p.fill();
            self.label(p, &stop.code, x - 137., 146., 21., 38., orange, 700);
            self.label(p, &short_name(stop), x - 58., 148., 41., 102., WHITE, 700);
            self.label(p, english(stop), x + 55., 131., 21., 117., WHITE, 500);
            self.label(p, station_reading(stop), x + 53., 161., 17., 123., WHITE, 500);
            if same(stop, next) {
                self.horizontal(p, x + 145., 146., side, 36., WHITE);
            }
        }
        p.set_fill_style(hex(0xa1d3c6));
        p.fill_rect(1187., 63., 316., 45.);
        self.horizontal(p, 1211., 86., -1., 31., INK);
        self.label(p, "갈아타는 곳", 1312., 86., 27., 150., INK, 700);
        self.label(p, "Transfer", 1443., 86., 19., 97., INK, 500);
        p.set_fill_style(hex(0xf9f8fb));
        p.set_stroke_style(hex(0xcc6614));
        p.set_line_width(17.);
        p.begin_path();
        p.round_rect(373., 32., 790., 192., 96.);
        p.fill();
        p.stroke();
        self.badge(p, 457., 128., 51., "335", orange, WHITE);
        self.label(p, &self.spaced, 795., 100., 62., 284., INK, 700);
        self.label(p, english(&self.s), 795., 150., 31., 242., INK, 500);
        self.label(p, self.extra, 795., 188., 26., 261., INK, 500);
    }
    fn adjacent(&self, p: &Pen, current: Option<&Stop>, dir: f64, forward: bool) {
        let Some(current) = current else {
            return;
        };
        let x = 768. + dir * (if self.rail && !self.capsule { 563. } else { 581. });
        let hue = if self.modern || (self.rail && !self.capsule) || (self.capsule && self.metro) { WHITE } else { INK };
        if self.rail && !self.capsule {
            let shade = if forward { hue } else { hex(0x8ba4cd) };
            p.set_stroke_style(shade);
            p.set_line_width(4.);
            p.begin_path();
            p.arc(x - dir * 148., 134., 41., 0., js::PI * 2.);
            p.stroke();
            let size = if js::length(&current.code) < 3 { 49. } else { 34. };
            self.label(p, &current.code, x - dir * 148., 135., size, 70., shade, 700);
            self.label(p, &current.name, x, 108., 51., 187., shade, 700);
            self.label(p, english(current), x, 164., 28., 193., shade, 500);
            return;
        }
        let stripe = !self.nine && !self.capsule;
        self.label(p, &current.name, x, 138., 49., 215., if stripe { WHITE } else { hue }, 700);
        self.label(p, english(current), x, 188., 26., 224., if stripe { WHITE } else { hue }, 500);
        if !forward {
            return;
        }
        p.save();
        p.translate(x + dir * 144., 159.);
        p.scale(dir, 1.);
        p.set_fill_style(if self.nine {
            self.color
        } else if self.capsule && !self.metro {
            INK
        } else {
            WHITE
        });
        p.fill_path(&Outline::svg("M-32 -38 L12 0 L-32 38 L-7 38 L37 0 L-7 -38 Z"));
        p.restore();
    }
    // Dark blade with the station's own colour in the middle. Both arrows
    // point the way the train leaves. Commons, Yongin EverLine signs.
    fn everline_board(&self, p: &Pen, tone: Ink, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
        let (s, dark) = (&self.s, hex(0x23243a));
        p.set_fill_style(hex(0x33344c));
        p.fill_rect(0., 0., 1536., 320.);
        p.set_fill_style(tone);
        p.fill_rect(418., 0., 700., 320.);
        self.label(p, &s.name, 768., 118., if js::length(&s.name) > 5 { 84. } else { 112. }, 470., WHITE, 700);
        self.label(p, english(s), 768., 218., 40., 470., WHITE, 500);
        self.label(p, station_reading(s), 768., 270., 27., 300., WHITE, 500);
        for (o, stop) in [(-side, prev), (side, next)] {
            let Some(stop) = stop else { continue };
            let x = 768. + o * 556.;
            self.label(p, &stop.name, x, 112., 62., 290., WHITE, 700);
            self.label(p, english(stop), x, 190., 33., 290., WHITE, 500);
            self.label(p, station_reading(stop), x, 238., 25., 280., WHITE, 500);
        }
        for x in [482., 1054.] {
            p.set_fill_style(if (x < 768.) == (side < 0.) { dark } else { tone });
            p.set_stroke_style(dark);
            p.set_line_width(7.);
            p.begin_path();
            p.round_rect(x - 54., 106., 108., 108., 14.);
            p.fill();
            p.stroke();
            if next.is_some() {
                self.horizontal(p, x, 160., side, 78., WHITE);
            }
        }
    }
    fn everline_exit(&self, p: &Pen, tone: Ink) {
        let down = !matches!(&*self.s.code, "Y111" | "Y124");
        p.set_fill_style(tone);
        p.fill_rect(0., 0., 1024., 256.);
        p.save();
        p.translate(118., 128.);
        if down {
            p.rotate(js::PI);
        }
        self.up(p, 0., 0., 76., WHITE);
        p.restore();
        self.label(p, "나가는 곳", 430., 112., 106., 420., WHITE, 700);
        self.label(p, "Exit", 760., 86., 54., 180., WHITE, 500);
        self.label(p, "出口", 760., 152., 46., 180., WHITE, 500);
    }
    fn everline_header(&self, p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
        p.set_fill_style(hex(0xeef0ed));
        p.fill_rect(0., 0., 768., 128.);
        p.set_fill_style(hex(0x64b445));
        p.fill_rect(0., 112., 768., 16.);
        p.set_fill_style(hex(0x23272a));
        p.fill_rect(278., 26., 212., 56.);
        self.label(p, "용인경전철", 384., 55., 32., 190., hex(0xe2574b), 600);
        for (station, o) in [(prev, -side), (next, side)] {
            let Some(station) = station else { continue };
            let ahead = same(station, next);
            let x = 384. + o * if ahead { 218. } else { 228. };
            let hue = if ahead { INK } else { hex(0x8a8f8d) };
            self.label(p, &station.name, x - 22., 43., if ahead { 40. } else { 32. }, 142., hue, 700);
            self.label(p, english(station), x - 22., 80., 18., 142., hue, 500);
            self.badge(p, x + 79., 54., 24., &station.code, hex(0x4fa73c), WHITE);
        }
        if next.is_some() {
            self.horizontal(p, 384. + side * 350., 54., side, 37., INK);
        }
    }
    pub fn board(&self, p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
        if let Some(tone) = self.everline {
            return self.everline_board(p, tone, side, prev, next);
        }
        if self.oksu_rail {
            return self.oksu_enamel(p, side, prev, next);
        }
        if self.oksu3 {
            return self.oksu_wall(p, side, prev, next);
        }
        if self.maglev {
            // A pale lozenge in a navy frame, without the neighbouring stops.
            let (navy, name) = (hex(0x1c3f78), &self.s.name);
            p.clear_rect(0., 0., 1536., 320.);
            p.begin_path();
            p.round_rect(14., 14., 1508., 292., 146.);
            p.set_fill_style(hex(0xece9e2));
            p.fill();
            p.set_line_width(26.);
            p.set_stroke_style(hex(0x1f4c86));
            p.stroke();
            self.label(p, name, 520., 164., 142., js::min(700., js::length(name) as f64 * 150.), navy, 700);
            self.label(p, english(&self.s), 1130., 124., 64., 520., navy, 500);
            self.label(p, word(station_reading(&self.s)), 1130., 204., 58., 480., navy, 500);
            return;
        }
        if self.airport {
            // The same charcoal wayfinding as the column at Terminal 2, fitted
            // to the horizontal recess above the doors and on the track wall.
            let t = if self.s.code == "A10" { "1" } else { "2" };
            let to = if next.is_some() { side } else { -side };
            p.set_fill_style(hex(0x29323f));
            p.fill_rect(0., 0., 1536., 320.);
            airport_mark(p, 158., 158., 111.);
            self.label(p, &format!("인천공항 {}터미널", t), 615., 88., 74., 575., WHITE, 700);
            self.label(p, &format!("Incheon Int'l Airport Terminal {}", t), 614., 172., 43., 569., WHITE, 500);
            self.label(p, &format!("仁川国際空港 {}ターミナル   仁川国际机场 {}号航站楼", t, t), 614., 231., 30., 568., WHITE, 500);
            p.set_fill_style(WHITE);
            p.fill_rect(935., 32., 4., 256.);
            let stop = next.or(prev);
            let Some(stop) = stop else {
                return;
            };
            let x = 1233. - to * 60.;
            let t2 = stop.code == "A11";
            self.horizontal(p, 1233. + to * 211., 162., to, 94., WHITE);
            self.label(p, &stop.name, x, if t2 { 131. } else { 83. }, 48., 357., WHITE, 700);
            self.label(p, english(stop), x, if t2 { 196. } else { 137. }, 27., 358., WHITE, 500);
            if !t2 {
                self.label(p, "서울역", x, 210., 46., 349., WHITE, 700);
                self.label(p, "Seoul Station  ソウル駅  首尔站", x, 262., 25., 350., WHITE, 500);
            }
            return;
        }
        if self.unseo {
            // A08 Unseo Station Sign.JPG predates Yeongjong. Use the current
            // route's adjacent stations inside the older window-mounted shell.
            p.set_fill_style(hex(0x172f46));
            p.begin_path();
            p.round_rect(0., 0., 1536., 320., 160.);
            p.fill();
            self.badge(p, 540., 147., 68., &self.s.code, hex(0x13689c), WHITE);
            self.label(p, &self.spaced, 803., 108., 104., 326., WHITE, 700);
            self.label(p, english(&self.s), 744., 224., 56., 221., hex(0xf7d99a), 700);
            self.label(p, "雲西", 926., 224., 47., 113., hex(0xf7d99a), 700);
            for (o, stop) in [(-side, prev), (side, next)] {
                let Some(stop) = stop else {
                    continue;
                };
                let x = 768. + o * 490.;
                self.label(p, &stop.name, x, 105., 45., 246., WHITE, 700);
                self.label(p, if stop.code == "A09" { "Cargo Terminal" } else { english(stop) }, x, 159., 28., 241., WHITE, 500);
                self.label(p, word(station_reading(stop)), x, 201., 23., 219., WHITE, 500);
                if same(stop, next) {
                    self.horizontal(p, 768. + o * 667., 154., o, 75., WHITE);
                }
            }
            return;
        }
        p.set_fill_style(if self.rail && !self.capsule {
            BLUE
        } else if self.modern {
            hex(0x22262b)
        } else {
            WHITE
        });
        p.fill_rect(0., 0., 1536., 320.);
        if self.rail && !self.capsule {
            // The blade turns down in a slanted hook under the next station.
            p.set_fill_style(hex(0xf3b01f));
            p.save();
            p.translate(768., 0.);
            p.scale(side, 1.);
            p.fill_path(&Outline::svg(if next.is_some() { "M-714 219H714L672 270H640L666 238H-714Z" } else { "M-714 219H714V238H-714Z" }));
            p.restore();
            self.badge(p, 521., 113., 75., &self.s.code, self.color, WHITE);
            if let Some(college) = super::stations::kh_survey::college(&self.line.code, &self.s.code) {
                self.label(p, &self.spaced, 838., 50., 76., 415., WHITE, 700);
                self.label(p, college, 838., 117., 50., 415., WHITE, 700);
                self.label(p, english(&self.s), 836., 164., 33., 452., WHITE, 700);
                self.label(p, self.extra, 836., 197., 24., 443., WHITE, 500);
            } else {
                self.label(p, &self.spaced, 838., 78., 94., 415., WHITE, 700);
                self.label(p, english(&self.s), 836., 152., 39., 452., WHITE, 700);
                self.label(p, self.extra, 836., 192., 28., 443., WHITE, 500);
            }
            self.logo(p, 768., 281., 40.);
        } else if self.nine {
            let hue = if self.modern { WHITE } else { INK };
            p.set_fill_style(self.color);
            p.fill_rect(0., 281., 1536., 18.);
            self.badge(p, 481., 154., 81., &self.s.code, self.color, WHITE);
            self.label(p, &self.s.name, 823., 93., 105., 493., hue, 700);
            self.label(p, english(&self.s), 823., 180., 46., 495., hue, 500);
            self.label(p, self.extra, 823., 234., 34., 495., hue, 500);
            if matches!(self.siding.as_deref(), Some("inner" | "outer")) {
                self.label(
                    p,
                    if self.siding.as_deref() == Some("inner") { "급행 Express" } else { "일반 Local" },
                    1354.,
                    248.,
                    32.,
                    266.,
                    hue,
                    700,
                );
            }
        } else if self.capsule {
            p.set_fill_style(self.color);
            p.fill_rect(0., 76., 1536., 164.);
            p.begin_path();
            p.round_rect(328., 14., 880., 292., 146.);
            p.set_fill_style(WHITE);
            p.fill();
            p.set_line_width(27.);
            p.set_stroke_style(self.color);
            p.stroke();
            self.badge(p, 487., 160., 106., &self.s.code, self.color, WHITE);
            if self.s.name == "잠실" || self.s.name == "삼성" {
                self.label(p, &self.spaced, 778., 106., 93., 240., INK, 700);
                self.label(p, if self.s.name == "잠실" { "(송파구청)" } else { "(무역센터)" }, 1017., 121., 39., 190., INK, 700);
            } else {
                self.label(p, &self.spaced, 865., 104., 96., 470., INK, 700);
            }
            self.label(p, english(&self.s), 865., 189., 43., 473., INK, 700);
            self.label(p, self.extra, 865., 242., 32., 467., INK, 500);
        } else {
            p.set_fill_style(self.color);
            p.fill_rect(0., 86., 1536., 141.);
            p.set_fill_style(WHITE);
            p.fill_path(&Outline::svg("M355 80L434 257H1102L1181 80Z"));
            p.set_fill_style(self.color);
            p.begin_path();
            p.round_rect(651., -69., 234., 158., 67.);
            p.fill();
            self.badge(p, 768., 54., 47., &self.s.code, self.color, WHITE);
            self.label(p, &self.s.name, 768., 162., 99., 545., INK, 700);
            self.label(p, english(&self.s), 768., 242., 43., 575., INK, 700);
            self.label(p, self.extra, 768., 294., 29., 598., INK, 500);
        }
        self.adjacent(p, prev, -side, false);
        self.adjacent(p, next, side, true);
    }
    // City Hall photograph, mediahub.seoul.go.kr/archives/2007663.
    // Jayang uses the lower dotted station diagram too, with the line number
    // beside the name to leave room for the two park aliases.
    fn column_diagram(&self, p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
        p.set_fill_style(hex(0xfcfbf9));
        p.fill_rect(0., 0., 384., 512.);
        p.set_stroke_style(if self.jayang { hex(0x292a2c) } else { self.color });
        p.set_line_width(if self.jayang { 9. } else { 15. });
        p.stroke_rect(4., 4., 376., 504.);
        if self.jayang {
            self.badge(p, 78., 87., 38., "728", hex(0x6b7621), WHITE);
            self.label(p, &self.spaced, 225., 89., 81., 186., INK, 700);
            self.label(p, "(뚝섬한강공원)", 193., 178., 43., 292., INK, 700);
            self.label(p, "Jayang", 193., 232., 34., 246., INK, 500);
            self.label(p, "(Ttukseom Hangang Park)", 193., 264., 22., 306., INK, 500);
            self.label(p, self.extra, 193., 300., 22., 254., INK, 500);
        } else {
            self.badge(p, 192., 85., 59., &self.s.code, self.color, WHITE);
            self.label(p, &self.spaced, 192., 194., 88., 272., INK, 700);
            self.label(p, english(&self.s), 192., 263., 42., 286., INK, 500);
            self.label(p, self.extra, 192., 302., 31., 300., INK, 500);
        }
        p.set_stroke_style(hex(0x4e5054));
        p.set_line_width(2.6);
        p.set_line_dash(&[3., 2.]);
        p.begin_path();
        p.move_to(38., 351.);
        p.line_to(346., 351.);
        p.stroke();
        p.set_line_dash(&[]);
        p.begin_path();
        p.arc(192., 351., 9., 0., js::PI * 2.);
        p.set_fill_style(WHITE);
        p.fill();
        p.stroke();
        if next.is_some() {
            self.horizontal(p, 192. + side * 156., 351., side, 27., INK);
        }
        for (o, stop) in [(-side, prev), (side, next)] {
            let Some(stop) = stop else {
                continue;
            };
            let x = 192. + o * 86.;
            let hue = if same(stop, next) { INK } else { hex(0x747778) };
            p.set_fill_style(hue);
            p.begin_path();
            p.arc(x, 351., 5., 0., js::PI * 2.);
            p.fill();
            if self.city_hall {
                self.badge(p, x, 351., 18., &stop.code, self.color, WHITE);
            }
            self.label(p, &stop.name, x, 402., 34., 156., hue, 700);
            self.label(p, english(stop), x, 441., 18., 159., hue, 500);
            let sub = if stop.name == "청담" {
                "清潭   チョンダム"
            } else if stop.name == "건대입구" {
                "建国大学   コンデイック"
            } else {
                station_reading(stop)
            };
            self.label(p, sub, x, 465., 14., 158., hue, 500);
        }
    }
    /// Amber plate with an upright name over a charcoal foot. The plate is
    /// four times as tall as it is wide.
    fn uline_pillar(&self, p: &Pen) {
        let amber = hex(0xe39a21);
        // Traditional characters under the English, 33260.
        let hoeryong = !WEB_LOOK && self.s.code == "U111";
        p.save();
        p.scale(384. / 280., 512. / 1024.);
        p.set_fill_style(amber);
        p.fill_rect(0., 0., 280., 650.);
        p.set_fill_style(hex(0x2e3032));
        p.fill_rect(0., 650., 280., 374.);
        let size = js::min(150., 560. / js::length(&self.s.name) as f64);
        let chars: Vec<String> = self.s.name.chars().map(String::from).collect();
        let half = (chars.len() as f64 - 1.) / 2.;
        for (i, c) in chars.iter().enumerate() {
            self.label(p, c, 140., 325. + (i as f64 - half) * size * 1.12, size, 190., INK, 700);
        }
        self.label(p, english(&self.s), 140., if hoeryong { 698. } else { 715. }, 40., 250., hex(0xc9cbcc), 500);
        if hoeryong {
            self.label(p, "回龍", 140., 743., 36., 160., hex(0xc9cbcc), 500);
        }
        p.set_fill_style(amber);
        p.begin_path();
        p.arc(140., 870., 98., 0., js::PI * 2.);
        p.fill();
        let [first, last] = operators::halves(operators::ko(Operator::Uijeongbu));
        if last.is_empty() {
            self.label(p, first, 140., 859., 46., 172., INK, 700);
        } else {
            self.label(p, first, 140., 834., 46., 160., INK, 700);
            self.label(p, last, 140., 884., 46., 160., INK, 700);
        }
        let [first, last] = operators::halves(operators::en(Operator::Uijeongbu));
        self.label(p, first, 140., 921., 19., 140., INK, 500);
        self.label(p, last, 140., 941., 19., 116., INK, 500);
        p.restore();
    }
    /// Amber over charcoal. The concourse lies below the platforms.
    fn uline_exit(&self, p: &Pen) {
        p.set_fill_style(hex(0xe39a21));
        p.fill_rect(0., 0., 1024., 180.);
        p.set_fill_style(hex(0x35322f));
        p.fill_rect(0., 180., 1024., 76.);
        p.set_fill_style(WHITE);
        p.set_stroke_style(INK);
        p.set_line_width(6.);
        p.begin_path();
        p.round_rect(236., 20., 140., 140., 22.);
        p.fill();
        p.stroke();
        p.save();
        p.translate(306., 90.);
        p.scale(1., -1.);
        self.up(p, 0., 0., 50., INK);
        p.restore();
        self.label(p, "나가는 곳", 590., 72., 78., 370., INK, 700);
        self.label(p, "Exit | 出口", 520., 138., 36., 240., INK, 500);
        self.label(p, "엘리베이터  Elevator", 290., 219., 34., 400., WHITE, 700);
        self.label(p, "화장실  Toilet", 750., 219., 34., 330., WHITE, 700);
    }
    /// Dark lettering straight on the white door head.
    fn uline_header(&self, p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
        fn short(stop: &Stop) -> &str {
            match &*stop.code {
                "U113" => "의정부",
                "U114" => "시청",
                "U117" => "중앙",
                _ => &stop.name,
            }
        }
        p.set_fill_style(hex(0xf3f4f3));
        p.fill_rect(0., 0., 768., 128.);
        self.label(p, short(&self.s), 384., 46., 48., 230., INK, 700);
        self.label(p, english(&self.s), 384., 91., 20., 200., INK, 500);
        for (stop, x) in [(prev, 384. - side * 220.), (next, 384. + side * 220.)] {
            let Some(stop) = stop else { continue };
            self.label(p, short(stop), x, 50., 38., 200., INK, 500);
            self.label(p, english(stop), x, 91., 18., 200., INK, 500);
        }
        if next.is_some() {
            self.horizontal(p, 384. + side * 346., 50., side, 38., INK);
        }
    }
    /// Ui-Sinseol: black board with a yellow field for the way out.
    fn ui_exit(&self, p: &Pen) {
        let yellow = hex(0xf2c51d);
        p.set_fill_style(hex(0x1d1e20));
        p.fill_rect(0., 0., 1024., 256.);
        p.set_fill_style(yellow);
        p.fill_rect(26., 40., 560., 176.);
        self.label(p, "나가는 곳", 246., 106., 72., 300., INK, 700);
        self.label(p, "Exit   出口", 246., 174., 40., 300., INK, 500);
        self.up(p, 484., 128., 88., INK);
        if !self.links.is_empty() {
            self.label(p, "갈아타는 곳", 800., 128., 52., 360., WHITE, 700);
            return;
        }
        for (t, x) in [("1", 690.), ("2", 820.)] {
            p.set_stroke_style(yellow);
            p.set_line_width(6.);
            p.stroke_rect(x, 82., 92., 92.);
            self.label(p, t, x + 46., 130., 66., 80., yellow, 700);
        }
    }
    /// Grey names either side of the station on the charcoal fascia, with a
    /// small arrival screen (Samyang Sageori and Bukhansan Ui photographs).
    fn ui_header(&self, p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
        p.set_fill_style(hex(0x3b4045));
        p.fill_rect(0., 0., 768., 128.);
        let left = if side > 0. { 196. } else { 432. };
        p.set_fill_style(hex(0x14171a));
        p.fill_rect(left, 14., 140., 86.);
        p.set_fill_style(hex(0x7fd06a));
        p.fill_rect(left, 92., 140., 4.);
        let screen = left + 70.;
        let centre = if side > 0. { 452. } else { 316. };
        if let Some(next) = next {
            let stops = &self.line.stops;
            let at = |code: &str| stops.iter().position(|u| u.code == code);
            let last = if at(&next.code) > at(&self.s.code) { &stops[stops.len() - 1] } else { &stops[0] };
            self.label(p, &format!("{}행", last.name), screen, 42., 24., 126., hex(0x9be27f), 700);
            self.label(p, &format!("다음 {}", next.name), screen, 70., 17., 126., hex(0xe8d36a), 500);
        }
        self.label(p, &self.s.name, centre, 46., 38., 200., hex(0xeef0ee), 700);
        self.label(p, english(&self.s), centre, 82., 19., 200., hex(0xd3d6d5), 500);
        for (station, x) in [(prev, 384. - side * 286.), (next, 384. + side * 286.)] {
            let Some(station) = station else { continue };
            let hue = if same(station, next) { hex(0xd3d6d5) } else { hex(0x93989b) };
            self.label(p, &station.name, x, 49., 26., 120., hue, 700);
            self.label(p, english(station), x, 78., 14., 126., hue, 500);
        }
        p.set_fill_style(self.color);
        for x in [384. - side * 212., 384. + side * 182.] {
            p.save();
            p.translate(x, 54.);
            p.scale(side, 1.);
            p.fill_path(&Outline::svg("M-8 -11L9 0L-8 11Z"));
            p.restore();
        }
    }
    /// Tall board on the pavement: code, train mark, upright name, romanized
    /// name down the right side. Kangnam Univ. to Jeondae·Everland, 2021 to 2026.
    fn everline_pylon(&self, p: &Pen, tone: Ink) {
        let panel = |c: Ink, x: f64, y: f64, w: f64, h: f64, r: f64| {
            p.set_fill_style(c);
            p.begin_path();
            p.round_rect(x, y, w, h, r);
            p.fill();
        };
        p.set_fill_style(tone);
        p.fill_rect(0., 0., 160., 1080.);
        self.label(p, &self.s.code, 80., 40., 34., 130., WHITE, 600);
        panel(WHITE, 42., 66., 76., 76., 14.);
        panel(tone, 58., 78., 44., 40., 8.);
        p.set_fill_style(WHITE);
        p.fill_rect(64., 86., 32., 15.);
        p.set_fill_style(tone);
        p.fill_rect(56., 122., 48., 6.);
        let word: Vec<String> = self.s.name.replacen('·', "", 1).chars().map(String::from).collect();
        let step = js::min(112., 560. / word.len() as f64);
        for (i, letter) in word.iter().enumerate() {
            self.label(p, letter, 66., 212. + step * i as f64, step * 0.9, 104., WHITE, 700);
        }
        p.save();
        p.translate(134., 166.);
        p.rotate(js::PI / 2.);
        p.set_font(Font::new(station_font(self.rail, "A"), 600, 30.));
        p.set_fill_style(WHITE);
        p.set_text_align(Align::Left);
        p.set_text_baseline(Baseline::Middle);
        p.fill_text(english(&self.s), 0., 0., 560.);
        p.restore();
        self.label(p, "출구", 80., 1010., 42., 140., WHITE, 600);
    }
    /// White lightboxes, and charcoal ones where the platform was rebuilt.
    /// Both leave out the platform number.
    fn line1_board(&self, p: &Pen, hubs: &[(&str, &str)]) {
        let lit = !renewed(&self.s.code) && self.s.code != "132";
        let hue = if lit { INK } else { WHITE };
        p.set_fill_style(hex(if lit { 0x2a2c30 } else { 0x2c2e33 }));
        p.fill_rect(0., 0., 1280., 256.);
        if lit {
            p.set_fill_style(hex(0xf5f5f3));
            p.fill_rect(12., 12., 1256., 232.);
            p.set_fill_style(hex(0x8b8d90));
            p.fill_rect(236., 12., 3., 232.);
        }
        self.badge(p, 126., 128., if lit { 84. } else { 72. }, "1", hex(if lit { 0x25408f } else { 0x2f7fc4 }), WHITE);
        let w = 1000. / hubs.len() as f64;
        for (i, (name, en)) in hubs.iter().enumerate() {
            let i = i as f64;
            let x = 258. + w * (i + 0.5);
            if i > 0. && lit {
                self.label(p, "·", 258. + w * i, 102., 66., 20., hue, 700);
            }
            self.label(p, name, x, 102., 62., w - 26., hue, 700);
            self.label(p, en, x, 176., 29., w - 24., hue, 500);
        }
    }
    pub fn pillar(&self, p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
        if self.uline {
            return self.uline_pillar(p);
        }
        if self.city_hall || self.jayang {
            return self.column_diagram(p, side, prev, next);
        }
        if self.oksu_rail {
            // KRIC, 2026-02-27, photograph 124. A vertical station panel
            // and a separate notice below it, mounted on a steel column.
            p.set_fill_style(hex(0x13386e));
            p.fill_rect(0., 0., 288., 1024.);
            self.label(p, "옥", 144., 151., 168., 188., WHITE, 700);
            self.label(p, "수", 144., 562., 168., 188., WHITE, 700);
            self.label(p, "Oksu", 144., 736., 91., 224., WHITE, 700);
            self.label(p, "玉 水", 144., 844., 77., 223., WHITE, 700);
            self.logo(p, 144., 948., 53.);
            return;
        }
        if self.oksu3 {
            p.set_fill_style(hex(0x203438));
            p.fill_rect(0., 0., 256., 512.);
            self.up(p, 128., 112., 79., WHITE);
            self.badge(p, 128., 285., 85., "경의중앙", hex(0x5facae), WHITE);
            self.label(p, "갈아타는 곳", 128., 415., 38., 228., WHITE, 700);
            self.label(p, "Transfer   换乘   乗換", 128., 464., 20., 230., WHITE, 500);
            return;
        }
        let dark = (self.rail && !self.capsule) || self.modern;
        let hue = if dark { WHITE } else { INK };
        p.set_fill_style(if self.rail && !self.capsule {
            BLUE
        } else if self.modern {
            INK
        } else {
            WHITE
        });
        p.fill_rect(0., 0., 384., 512.);
        p.set_stroke_style(if self.rail && !self.capsule { WHITE } else { self.color });
        p.set_line_width(9.);
        p.stroke_rect(9., 9., 366., 494.);
        self.badge(p, 192., 126., 84., &self.s.code, self.color, WHITE);
        self.label(p, &self.spaced, 192., 286., 89., 327., hue, 700);
        self.label(p, english(&self.s), 192., 375., 47., 339., hue, 700);
        self.label(p, self.extra, 192., 441., 31., 336., hue, 500);
    }
    // Dobongsan, photographs 832, 41190 and 41455: a long white board in a
    // dark frame. Drawn at twice the height for a face eight times as wide.
    fn dobongsan_exit(&self, p: &Pen) {
        p.save();
        p.scale(1., 2.);
        p.set_fill_style(hex(0x23262b));
        p.fill_rect(0., 0., 1024., 128.);
        p.set_fill_style(hex(0xf4f3ee));
        p.fill_rect(6., 8., 1012., 112.);
        self.up(p, 52., 64., 34., INK);
        for (n, ko, en, x, y) in [
            ("1", "도봉산입구", "Dobongsan Mt.", 112., 38.),
            ("2", "서울창포원", "Iris Garden", 112., 90.),
            ("3", "환승센터", "Transfer Center", 300., 64.),
        ] {
            p.set_fill_style(YELLOW);
            p.fill_rect(x - 14., y - 14., 28., 28.);
            self.label(p, n, x, y + 1., 22., 24., INK, 700);
            self.label(p, ko, x + 88., y - 6., 24., 136., INK, 700);
            self.label(p, en, x + 88., y + 14., 12., 136., INK, 500);
        }
        p.set_fill_style(YELLOW);
        p.fill_rect(470., 8., 196., 112.);
        self.label(p, "나가는 곳", 568., 49., 42., 176., INK, 600);
        self.label(p, "Exit   出口", 568., 92., 22., 160., INK, 500);
        self.label(p, "갈아타는 곳", 768., 49., 38., 172., INK, 700);
        self.label(p, "Transfer  换乘  乗換", 768., 90., 18., 172., INK, 500);
        self.badge(p, 908., 64., 34., "1", hex(0x1f4f9e), WHITE);
        p.set_stroke_style(INK);
        p.set_line_width(9.);
        p.begin_path();
        p.arc(976., 54., 17., js::PI, 0.);
        p.line_to(993., 84.);
        p.stroke();
        p.set_fill_style(INK);
        p.fill_path(&Outline::svg("M944 54H974L959 80Z"));
        p.restore();
    }
    /// Blue strip on the columns of the Gyeongui-Jungang and Gyeongchun lines:
    /// #34080, #34082, #33363, #25299 and #33470.
    pub fn upright(&self, p: &Pen) {
        p.set_fill_style(hex(0x1a4aa5));
        p.fill_rect(0., 0., 256., 848.);
        let word: Vec<String> = self.s.name.chars().filter(|&c| c != ' ').map(String::from).collect();
        let n = word.len() as f64;
        let step = js::min(172., 540. / n);
        let (first, wide) = if n < 3. { (160., 1.35) } else { (112., 1.) };
        for (i, letter) in word.iter().enumerate() {
            self.label(p, letter, 128., first + i as f64 * step * wide, js::min(150., step * 0.95), 190., WHITE, 700);
        }
        self.label(p, english(&self.s), 128., 612., 44., 232., WHITE, 500);
        self.label(p, station_reading(&self.s).split(' ').next().unwrap(), 128., 680., 40., 200., WHITE, 500);
        self.logo(p, 128., 776., 42.);
    }
    /// Sangbong, photograph 20166: a white board with a coloured field for
    /// each of the lines on the surface.
    fn sangbong_exit(&self, p: &Pen) {
        p.set_fill_style(hex(0xf3f4f2));
        p.fill_rect(0., 0., 1024., 256.);
        self.label(p, "출구", 84., 98., 76., 140., INK, 600);
        self.label(p, "Exit  出口", 84., 174., 34., 140., INK, 500);
        for (n, x) in [("1", 206.), ("8", 328.)] {
            p.set_fill_style(hex(0xf5b52e));
            p.fill_rect(x - 36., 82., 72., 92.);
            self.label(p, n, x, 130., 76., 60., INK, 700);
        }
        self.label(p, "…", 267., 128., 40., 40., INK, 700);
        let lines = [
            (0x2f6db0, "서울역", "강릉", "KTX"),
            (0x4fb39b, "문산", "용문", "경의중앙"),
            (0x1f8f74, "망우", "춘천", "경춘선"),
        ];
        for (i, (color, to, from, name)) in lines.into_iter().enumerate() {
            let x = 384. + i as f64 * 178.;
            p.set_fill_style(hex(color));
            p.fill_rect(x, 8., 176., 240.);
            self.label(p, to, x + 44., 78., 44., 78., WHITE, 700);
            self.label(p, from, x + 44., 176., 44., 78., WHITE, 700);
            self.badge(p, x + 128., 128., 43., name, WHITE, hex(color));
        }
        self.up(p, 974., 128., 42., INK);
    }
    /// Byeollae (photograph 6610) and Seongnam (21113) share the board with
    /// the way to the other line, exit numbers and an arrow.
    fn shared_exit(&self, p: &Pen, west: bool) {
        let field = if west { 14. } else { 438. };
        let hue = hex(if west { 0xf2d21e } else { 0xf0a02c });
        let word = if west { 724. } else { 266. };
        p.set_fill_style(hex(0x2b2a2c));
        p.fill_rect(0., 0., 1024., 256.);
        p.set_fill_style(hue);
        p.fill_rect(field, 20., 300., 216.);
        self.label(p, "나가는 곳", field + 150., 102., 70., 280., INK, 700);
        self.label(p, "Exit   出口", field + 150., 184., 40., 240., INK, 500);
        let numbers: &[&str] = if west { &["1", "2", "3", "4", "7", "8"] } else { &["6", "7"] };
        for (i, n) in numbers.iter().enumerate() {
            let (x, y) = if west {
                (352. + (i % 3) as f64 * 50., 92. + (i / 3) as f64 * 72.)
            } else {
                (796. + i as f64 * 62., 128.)
            };
            p.set_fill_style(hue);
            p.fill_rect(x - 21., y - 28., 42., 56.);
            self.label(p, n, x, y + 2., 44., 34., INK, 700);
        }
        self.label(p, "갈아타는 곳", word, 100., 62., 270., WHITE, 700);
        self.label(p, "Transfer  换乘", word, 178., 34., 250., WHITE, 500);
        self.transfer(p, &self.links[0], if west { 940. } else { 68. }, 128., 58.);
        self.up(p, if west { 536. } else { 952. }, 128., 60., WHITE);
    }
    /// Amber boards of the Gyeonggang line (photographs 680, 6028, 19704,
    /// 19707, 19724 and 30662), lemon at Seongnam and Chowol (6904 and 673).
    /// Only Sindundoyechon leaves upwards in the open.
    fn gyeonggang_exit(&self, p: &Pen) {
        let code = &*self.s.code;
        let board = hex(match code {
            "K410" => 0xe9e73a,
            "K414" => 0xf7dd2e,
            _ => 0xefb02c,
        });
        let numbers: &[&str] = match code {
            "K415" | "K420" => &["1", "2"],
            "K418" => &["1"],
            _ => &[],
        };
        p.set_fill_style(board);
        p.fill_rect(0., 0., 1024., 256.);
        p.save();
        p.translate(104., 128.);
        if matches!(code, "K412" | "K413" | "K415" | "K417" | "K418" | "K419" | "K420") {
            p.scale(1., -1.);
        }
        p.set_fill_style(INK);
        p.fill_path(&Outline::svg("M-9 88V-46L-46 -9V-36L0 -84L46 -36V-9L9 -46V88Z"));
        p.restore();
        for (i, n) in numbers.iter().enumerate() {
            let x = i as f64 * 104.;
            p.set_fill_style(INK);
            p.fill_rect(196. + x, 78., 86., 100.);
            self.label(p, n, 239. + x, 130., 72., 70., board, 600);
        }
        let x = if numbers.is_empty() { 580. } else { 690. };
        self.label(p, "나가는 곳", x, 104., 100., 430., INK, 600);
        self.label(p, "Way out   出口", x, 196., 44., 330., INK, 500);
    }
    // Commons: 20200704 뚝섬유원지역(장암방면). The opposite concourse
    // has the river exits. Landmark wording on that side is approximate.
    fn jayang_exit(&self, p: &Pen, park: bool) {
        p.set_fill_style(hex(0x20212b));
        p.fill_rect(0., 0., 1024., 256.);
        p.set_fill_style(hex(0xffbd27));
        p.fill_rect(7., 8., 520., 240.);
        self.label(p, "나가는 곳", 264., 80., 92., 365., INK, 700);
        self.label(p, "Way Out   出 口", 264., 189., 61., 370., INK, 600);
        p.set_fill_style(WHITE);
        p.fill_rect(529., 8., 308., 240.);
        p.fill_rect(839., 8., 178., 240.);
        let locations = if park {
            [("2", "뚝섬한강공원", "Ttukseom Hangang Park"), ("3", "한강플플", "Hangang Play Play")]
        } else {
            [("1", "자양3동", "Jayang 3(sam)-dong"), ("4", "자양4동", "Jayang 4(sa)-dong")]
        };
        for (i, (n, ko, en)) in locations.iter().enumerate() {
            let i = i as f64;
            p.set_stroke_style(INK);
            p.set_line_width(3.);
            p.begin_path();
            p.arc(566., 60. + 110. * i, 20., 0., js::PI * 2.);
            p.stroke();
            self.label(p, n, 566., 61. + i * 110., 29., 31., INK, 700);
            self.label(p, ko, 691., 60. + i * 110., 44., 199., INK, 700);
            self.label(p, en, 706., 105. + i * 110., 27., 234., INK, 500);
        }
        p.save();
        p.translate(927., 128.);
        p.scale(if park { -1. } else { 1. }, 1.);
        p.set_fill_style(INK);
        p.fill_path(&Outline::svg("M-62-16H8L-32-60H9L64 0L9 60H-32L8 16H-62Z"));
        p.restore();
    }
    // Gimpo Goldline: black cases with a yellow exit panel, and the line's
    // white rondel on the signs to the trains.
    fn gold_case(&self, p: &Pen, w: f64) {
        p.set_fill_style(hex(0x1d1f22));
        p.fill_rect(0., 0., w, 256.);
    }
    fn gold_header(&self, p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
        // The words stand on the white door head itself, over its golden line.
        let tone = hex(0xa98a2c);
        let long = js::length(&self.s.name) > 3 || self.s.code == "G106";
        self.badge(p, if long { 262. } else { 306. }, 38., 21., &self.s.code, tone, WHITE);
        self.label(p, &self.spaced, if long { 378. } else { 392. }, 38., 40., 190., INK, 700);
        self.label(p, english(&self.s), 384., 78., 20., 250., INK, 500);
        self.label(p, self.extra, 384., 104., 16., 250., INK, 500);
        for (o, stop) in [(-side, prev), (side, next)] {
            let Some(stop) = stop else { continue };
            let x = 384. + o * 262.;
            let ahead = same(stop, next);
            let hue = if ahead { INK } else { hex(0xa4a6a6) };
            self.label(p, &short_name(stop), x, 44., 27., 130., hue, 700);
            self.label(p, english(stop), x, 74., 14., 150., hue, 500);
            self.label(p, station_reading(stop), x, 94., 11., 150., hue, 500);
            if ahead {
                self.horizontal(p, 384. + o * 166., 50., o, 30., tone);
            }
        }
    }
    pub fn exit(&self, p: &Pen, far: bool) {
        if self.gold {
            self.gold_case(p, 1024.);
            self.up(p, 92., 128., 78., WHITE);
            p.set_fill_style(YELLOW);
            p.fill_rect(212., 14., 512., 228.);
            self.label(p, "나가는 곳", 404., 128., 84., 300., INK, 600);
            self.label(p, "Exit", 650., 94., 48., 110., INK, 500);
            self.label(p, "出口", 650., 166., 42., 110., INK, 500);
            self.up(p, 936., 128., 78., WHITE);
            return;
        }
        if let Some(tone) = self.everline {
            return self.everline_exit(p, tone);
        }
        // Kwangwoon (Commons: Seongbuk station exit sign.JPG) has an
        // arrow on yellow. Gangnam has a separate transfer sign before the stairs.
        if super::stations::kh_survey::exit(p, &self.line.code, &self.s.code) {
            return;
        }
        if super::stations::kce_survey::exit(p, &self.line.code, &self.s.code) {
            return;
        }
        let combined = !self.gangnam && !self.links.is_empty() && !plain_exit(&self.line.code, &self.s.code);
        if self.uline {
            return self.uline_exit(p);
        }
        if self.line.code == "Kl" {
            return self.ui_exit(p);
        }
        if self.jayang {
            return self.jayang_exit(p, far);
        }
        if self.line.code == "K7" && self.s.code == "710" {
            return self.dobongsan_exit(p);
        }
        if self.line.code == "K7" && self.s.code == "720" {
            return self.sangbong_exit(p);
        }
        let west = self.line.code == "K7" && self.s.code == "761";
        if !self.links.is_empty() && (west || self.line.code == "K8" && self.s.code == "804") {
            return self.shared_exit(p, west);
        }
        // Namwirye, 6318: an orange field on a dark board. The extensions
        // of Lines 7 and 8 use the same kind.
        let code = address(&self.s.code);
        if self.line.code == "K7" && code >= 751. || self.line.code == "K8" && (code <= 809. || self.s.code == "821") {
            p.set_fill_style(hex(0x2b2a2c));
            p.fill_rect(0., 0., 1024., 256.);
            p.set_fill_style(hex(0xf0a02c));
            p.fill_rect(14., 20., 640., 216.);
            self.label(p, "나가는 곳", 250., 128., 96., 420., INK, 700);
            self.label(p, "Exit", 560., 98., 52., 170., INK, 500);
            self.label(p, "出口", 560., 164., 42., 170., INK, 500);
            if self.namwirye {
                for (n, x) in ["1", "2", "3", "4", "5"].into_iter().zip([36., 72., 108., 144., 180.]) {
                    p.set_fill_style(hex(0xf0a02c));
                    p.fill_rect(640. + x, 104., 30., 48.);
                    self.label(p, n, 655. + x, 129., 34., 26., INK, 700);
                }
            }
            self.up(p, 890., 128., 66., WHITE);
            return;
        }
        if self.hongik {
            // 20260829 인천국제공항철도 홍대입구역 승강장.
            p.set_fill_style(hex(0x414b51));
            p.fill_rect(0., 0., 1024., 256.);
            self.up(p, 63., 127., 61., WHITE);
            self.up(p, 961., 127., 61., WHITE);
            self.badge(p, 179., 127., 61., "경의중앙", hex(0x67b1a9), WHITE);
            self.badge(p, 845., 127., 61., "2", hex(0x168946), WHITE);
            for x in [324., 700.] {
                self.label(p, "갈아타는 곳", x, 102., 30., 141., WHITE, 700);
                self.label(p, "Transfer", x, 147., 21., 136., WHITE, 500);
            }
            self.label(p, "나가는 곳", 512., 103., 43., 201., YELLOW, 700);
            self.label(p, "Exit   出口", 512., 157., 29., 193., YELLOW, 500);
            return;
        }
        if self.oksu3 || self.oksu_rail {
            p.set_fill_style(if self.oksu_rail { hex(0x0d5596) } else { hex(0xf7f5ef) });
            p.fill_rect(0., 0., 1024., 256.);
            p.set_stroke_style(hex(0x292c30));
            p.set_line_width(11.);
            p.stroke_rect(4., 4., 1016., 248.);
            let hue = if self.oksu_rail { WHITE } else { INK };
            if self.oksu3 {
                p.set_fill_style(hex(0x7bc8b1));
                p.fill_rect(453., 14., 94., 228.);
                self.label(p, "경의", 500., 101., 38., 84., INK, 700);
                self.label(p, "중앙", 500., 149., 38., 84., INK, 700);
                self.badge(p, 639., 127., 78., "경의중앙", hex(0x66b7ae), WHITE);
                self.up(p, 793., 125., 69., INK);
                p.set_fill_style(YELLOW);
                p.fill_rect(20., 32., 230., 190.);
                self.label(p, "나가는 곳", 135., 101., 50., 208., INK, 700);
                self.label(p, "Exit  出口", 135., 166., 38., 208., INK, 500);
                self.label(p, "갈아타는 곳", 352., 107., 37., 191., hue, 700);
                self.label(p, "Transfer", 352., 155., 27., 191., hue, 500);
            } else {
                self.up(p, 94., 126., 76., hue);
                self.badge(p, 244., 125., 77., "3", hex(0xe86b1b), WHITE);
                self.label(p, "갈아타는 곳", 498., 95., 65., 308., hue, 700);
                self.label(p, "Transfer   换乘   乗換", 498., 162., 31., 312., hue, 500);
                p.set_fill_style(YELLOW);
                p.fill_rect(677., 32., 211., 190.);
                self.label(p, "나가는 곳", 782., 102., 48., 198., INK, 700);
                self.label(p, "Exit  出口", 782., 167., 38., 197., INK, 500);
            }
            // Staircase pictogram at the end of the lightbox.
            let x = if self.oksu3 { 927. } else { 962. };
            p.save();
            p.translate(x, 124.);
            p.scale(if self.oksu3 { -1.03 } else { 0.78 }, 1.);
            p.set_fill_style(hue);
            p.fill_path(&Outline::svg("M-64 57V37H-22V5H12V-27H43V-57H63V-6H31V26H-2V57Z"));
            p.restore();
            return;
        }
        if self.seoul_metro && combined {
            // Seoul Institute, 2016-CR-06-02, pp. 17–18. At a transfer the
            // dark portion and the coloured route symbols have their own space.
            p.set_fill_style(hex(0x24272c));
            p.fill_rect(0., 0., 1024., 256.);
            self.up(p, 81., 126., if self.low { -74. } else { 74. }, WHITE);
            p.set_fill_style(YELLOW);
            p.fill_rect(142., 15., 369., 226.);
            self.label(p, "나가는 곳", 326., 95., 78., 334., INK, 600);
            self.label(p, "Exit     出口", 326., 179., 45., 308., INK, 500);
            let routes = &self.links[..self.links.len().min(4)];
            let step = js::min(104., 433. / routes.len() as f64);
            self.label(p, "갈아타는 곳", 762., 51., 62., 368., WHITE, 700);
            self.label(p, "Transfer   换乘   乗換", 762., 107., 33., 379., WHITE, 500);
            for (i, l) in routes.iter().enumerate() {
                let i = i as f64;
                self.transfer(p, l, 762. + (i - (routes.len() as f64 - 1.) / 2.) * step, 184., step * 0.48);
            }
            return;
        }
        if self.arex {
            // Every airport railway platform but Hongik Univ.: yellow letters and a stair symbol on charcoal.
            p.set_fill_style(hex(0x26282b));
            p.fill_rect(0., 0., 1024., 256.);
            self.label(p, "나가는 곳", 430., 128., 104., 470., YELLOW, 600);
            self.label(p, "Way Out", 742., 96., 46., 170., YELLOW, 500);
            self.label(p, "出口", 742., 160., 42., 170., YELLOW, 500);
            p.set_stroke_style(WHITE);
            p.set_line_width(17.);
            p.stroke_path(&Outline::svg("M78 196H112V160H146V124H180V88H214"));
            return;
        }
        if !combined && way_out(&self.line, &self.s.code) {
            return paint_way_out(p, &self.s.name, self.low);
        }
        if self.line.code == "Kh" && !combined {
            return self.gyeonggang_exit(p);
        }
        // Amber on the maglev, with the arrow up although the stairs go down: 466 and 6440.
        p.set_fill_style(if self.maglev {
            hex(0xefa71f)
        } else if amber_exit(&self.line.code, &self.s.code) {
            hex(0xeb9d22)
        } else {
            YELLOW
        });
        p.fill_rect(0., 0., 1024., 256.);
        if !self.gangnam {
            p.save();
            if self.low && !self.maglev {
                p.translate(0., 250.);
                p.scale(1., -1.);
            }
            p.set_fill_style(INK);
            p.fill_path(&Outline::svg("M78 211V93L25 146V106L92 39L159 106V146L106 93V211Z"));
            p.restore();
        }
        self.label(
            p,
            "나가는 곳",
            if combined {
                374.
            } else if self.gangnam {
                393.
            } else {
                482.
            },
            130.,
            if combined { 103. } else { 152. },
            if combined { 397. } else { 588. },
            INK,
            600,
        );
        let x = if combined { 651. } else { 895. };
        self.label(p, "Exit", x, 89., if combined { 61. } else { 90. }, if combined { 121. } else { 209. }, INK, 500);
        self.label(p, "出口", x, 169., if combined { 47. } else { 69. }, if combined { 117. } else { 198. }, INK, 500);
        if !combined {
            return;
        }
        p.set_fill_style(if self.rail { BLUE } else { hex(0x1e2328) });
        p.fill_rect(733., 0., 291., 256.);
        self.label(p, "갈아타는 곳", 878., 49., 48., 262., WHITE, 700);
        self.label(p, "Transfer", 878., 101., 34., 260., WHITE, 500);
        let routes = &self.links[..self.links.len().min(4)];
        let step = js::min(114., 269. / routes.len() as f64);
        for (i, l) in routes.iter().enumerate() {
            let i = i as f64;
            self.transfer(p, l, 878. + (i - (routes.len() as f64 - 1.) / 2.) * step, 185., step * 0.46);
        }
    }
    // 20260808 2호선 강남역 내선순환 승강장.jpg. The transfer passage
    // lies towards Yeoksam, independently of the direction of travel.
    pub fn gangnam_guide(&self, p: &Pen, dir: f64, stairs_side: f64) {
        p.set_fill_style(hex(0x202229));
        p.fill_rect(0., 0., 1280., 256.);
        p.set_fill_style(WHITE);
        p.fill_path(&Outline::svg(if dir > 0. {
            "M118 116V90A36 36 0 0 0 46 90V159L18 131V159L56 197L94 159V131L66 159V90A16 16 0 0 1 98 90V116Z"
        } else {
            "M55 206V89L17 127V98L65 50L113 98V127L75 89V206Z"
        }));
        let transfer = self.links.iter().find(|l| l.code == "Kg");
        self.badge(p, 202., 128., 68., "신분당", transfer.map_or(hex(0xb81c42), |l| hue(l)), WHITE);
        self.label(p, "갈아타는 곳", 435., 97., 60., 299., WHITE, 700);
        self.label(p, "Transfer  换乘  乗り換え", 435., 166., 32., 299., WHITE, 500);
        p.set_fill_style(YELLOW);
        p.fill_rect(609., 13., 333., 230.);
        self.label(p, "나가는 곳", 776., 98., 68., 298., INK, 600);
        self.label(p, "Exit      出口", 776., 176., 42., 294., INK, 500);
        for (i, n) in ["1", "12"].into_iter().enumerate() {
            let i = i as f64;
            let x = 997. + i * 105.;
            p.set_fill_style(YELLOW);
            p.fill_rect(x - 30., 97., 60., 62.);
            self.label(p, n, x, 129., 46., 55., INK, 700);
        }
        self.label(p, "…", 1050., 128., 36., 37., WHITE, 700);
        p.save();
        p.translate(1201., 128.);
        p.scale(stairs_side, 1.);
        p.set_fill_style(WHITE);
        p.fill_path(&Outline::svg("M-61 66V48H-27V20H6V-8H39V-36H58V10H24V38H-9V66Z M-62 -4L-18 -48H-51V-67H14V-2H-5V-35L-49 9Z"));
        p.restore();
    }
    /// Bokjeong, photographs 305 and 25029: the board over the stairs down to
    /// the Suin-Bundang Line, in four panels framed in black.
    pub fn transfer_down(&self, p: &Pen) {
        let arrow = |hue: Ink| {
            p.set_fill_style(hue);
            p.fill_path(&Outline::svg("M94 48H122V142L154 112V150L108 202L62 150V112L94 142Z"));
        };
        if self.s.code == "811" {
            // Cheonho, photographs 41448 to 41450: a dark board to Line 5.
            p.set_fill_style(hex(0x24262b));
            p.fill_rect(0., 0., 1536., 256.);
            arrow(WHITE);
            self.badge(p, 290., 126., 76., "5", hex(0x8b50a4), WHITE);
            self.label(p, "하남검단산 · 마천", 640., 92., 66., 500., WHITE, 700);
            self.label(p, "Hanam Geomdansan · Macheon", 640., 176., 34., 500., WHITE, 500);
            self.label(p, "갈아타는 곳", 1210., 92., 96., 520., WHITE, 700);
            self.label(p, "Transfer  换乘  乗り換え", 1210., 182., 48., 540., WHITE, 500);
            return;
        }
        let orange = hex(0xe9a23a);
        p.set_fill_style(hex(0x22252a));
        p.fill_rect(0., 0., 1536., 256.);
        for (x, w, c) in [(10., 196., hex(0xd3ccbe)), (210., 206., hex(0xeef0f2)), (420., 214., orange), (638., 888., hex(0xeef0f2))] {
            p.set_fill_style(c);
            p.fill_rect(x, 10., w, 232.);
        }
        arrow(INK);
        p.set_fill_style(orange);
        p.begin_path();
        p.arc(313., 126., 80., 0., js::PI * 2.);
        p.fill();
        self.label(p, "수인·분당", 313., 112., 44., 152., INK, 700);
        self.label(p, "Suin-Bundang", 313., 152., 23., 134., INK, 600);
        self.label(p, "청량리", 514., 54., 54., 160., INK, 700);
        self.label(p, "Cheongnyangni", 527., 97., 25., 170., INK, 500);
        self.label(p, "인천", 496., 154., 54., 120., INK, 700);
        self.label(p, "Incheon", 496., 200., 27., 110., INK, 500);
        self.label(p, "갈아타는 곳", 1082., 92., 96., 520., INK, 700);
        self.label(p, "Transfer  换乘  乗り換え", 1082., 182., 52., 560., INK, 500);
    }
    pub fn station_face(&self, p: &Pen) {
        if self.everline.is_some() {
            // Raised metal letters without a backing panel.
            let metal = hex(0xf0f0ea);
            self.label(p, &format!("{}역", self.s.name), 640., 100., 142., 1100., metal, 700);
            self.label(p, &format!("{}  {}", english(&self.s), station_reading(&self.s)), 640., 212., 56., 1000., metal, 600);
            return;
        }
        if cheongnyangni(&self.line.code, &self.s.code) {
            // Blue letters on the green glass (21490, 21603).
            let blue = hex(0x3f7fc4);
            self.label(p, &format!("{}역", self.s.name), 640., 96., 150., 1200., blue, 700);
            self.label(p, &format!("{} Station", english(&self.s)), 640., 214., 58., 1100., blue, 600);
            return;
        }
        if self.line.code == "Kd" && plain_face(&self.s.code) {
            // Raised navy letters on the panels or glass, without a board.
            let navy = hex(if matches!(&*self.s.code, "K260" | "K261") { 0x3c6fbe } else { 0x2a3a75 });
            let size = if js::length(&self.s.name) > 5 { 120. } else { 155. };
            self.label(p, &format!("{}역", self.s.name), 640., 98., size, 1200., navy, 700);
            self.label(p, &format!("{} Station", english(&self.s)), 640., 212., 50., 1000., navy, 600);
            return;
        }
        if self.line.code == "Kh" && ky_face(&self.s.code) {
            // Photographs 18851, 19308, 19310, 19315, 19793 and 19797.
            if super::stations::kh_survey::face(p, &self.line.code, &self.s) {
                return;
            }
            let navy = hex(0x234a86);
            let size = if js::length(&self.s.name) > 4 { 146. } else { 165. };
            self.label(p, &format!("{}역", self.s.name), 640., 94., size, 1240., navy, 700);
            self.label(p, &format!("{} Station", english(&self.s)), 640., 214., 56., 1100., navy, 600);
            return;
        }
        if self.jayang {
            // Blue cladding with raised lettering. Jayang Station 20260416.jpg.
            let navy = hex(0x172448);
            let marked = operators::symbol(p, Operator::City, Slot::Symbol, [19., 84., 90., 90.]);
            self.label(p, operators::ko(Operator::City), if marked { 255. } else { 205. }, 129., 47., if marked { 265. } else { 340. }, navy, 700);
            self.badge(p, 463., 127., 51., "7", hex(0x66761d), WHITE);
            self.label(p, "자 양 역", 714., 127., 104., 353., navy, 700);
            self.label(p, "(뚝섬한강공원)", 1076., 133., 54., 352., navy, 700);
            return;
        }
        // Separate blue letters stand on the airport railway headhouses.
        if self.maglev || self.arex {
            let (hue, y, size, small) = if self.maglev { (hex(0x3b9bd6), 92., 142., 62.) } else { (hex(0x1f5fa8), 88., 150., 60.) };
            self.label(p, &format!("{}역", self.s.name), 640., y, size, 1240., hue, 700);
            self.label(p, &format!("{} Station", english(&self.s)), 640., 206., small, 1240., hue, 600);
            return;
        }
        if station_house(&self.line.code, &self.s.code) {
            // Separate blue letters on the wall or glass, white on the louvres of
            // Dorasan. Some stations have a blue panel and Yangjeong a green one.
            let panel = match &*self.s.code {
                "K333" => Some(0x2468b4),
                "K320" | "K331" => Some(0x2f6cb8),
                "K125" => Some(0x2c7a68),
                "K317" => Some(0x2560c0),
                "K337" => Some(0x5a7fd0),
                "K336" => Some(0x2357a5),
                "K123" => Some(0x4f8fd6),
                "K126" | "K319" => Some(0x2f68b4),
                _ => None,
            };
            // Yongmun has white letters on grey louvres (19035).
            let louvres = self.s.code == "K338" || !crate::material::WEB_LOOK && self.s.code == "K137";
            let ink = if panel.is_some() || louvres { WHITE } else { hex(0x2453a8) };
            let wide = if panel.is_some() { 620. } else { 900. };
            if let Some(panel) = panel {
                p.set_fill_style(hex(panel));
                p.fill_rect(290., 0., 700., 256.);
            }
            if !crate::material::WEB_LOOK && self.s.code == "K338" {
                // Three rows at Dorasan (24806, 24802).
                self.label(p, "도라산역", 640., 58., 112., wide, ink, 700);
                self.label(p, "都羅山驛", 640., 154., 74., wide, ink, 700);
                self.label(p, "Dorasan Station", 640., 224., 56., wide, ink, 600);
                return;
            }
            self.label(p, &format!("{}역", self.s.name), 640., 92., 150., wide, ink, 700);
            self.label(p, &format!("{} Station", english(&self.s)), 640., 212., 60., wide, ink, 600);
            return;
        }
        p.set_fill_style(BLUE);
        p.fill_rect(0., 0., 1280., 256.);
        self.label(p, &format!("{}역", self.s.name), 640., 98., 155., 792., WHITE, 700);
        self.label(p, &format!("{} Station", english(&self.s)), 640., 212., 53., 781., WHITE, 500);
        self.logo(p, 131., 61., 54.);
    }
    /// Board above the entrances of the Suin section, 2016 to 2023 photographs.
    pub fn suin_gate(&self, p: &Pen) {
        let kyeong = self.line.code == "Kh";
        p.set_fill_style(hex(if kyeong { 0x1a4fc0 } else { 0x1c5fb4 }));
        p.fill_rect(0., 0., 1280., 160.);
        if kyeong {
            // White ring with the code over the line name (19316, 27287 and 32995).
            p.set_stroke_style(WHITE);
            p.set_line_width(5.);
            p.begin_path();
            p.arc(104., 80., 52., 0., js::PI * 2.);
            p.stroke();
            self.label(p, &self.s.code, 104., 60., 27., 80., WHITE, 600);
            self.label(p, "경강선", 104., 95., 28., 86., WHITE, 600);
        } else {
            p.set_fill_style(hex(0xf3b72c));
            p.begin_path();
            p.arc(104., 80., 49., 0., js::PI * 2.);
            p.fill();
            self.label(p, &self.s.code, 104., 80., 34., 88., hex(0x26334d), 700);
        }
        self.label(p, &self.s.name, 470., 82., 96., 560., WHITE, 700);
        self.label(p, english(&self.s), 930., 54., 42., 330., WHITE, 500);
        self.label(p, station_reading(&self.s), 930., 110., 38., 330., WHITE, 500);
        self.label(p, "출입구", 1186., 80., 36., 130., WHITE, 600);
    }
    /// Amber ring with the station inside, and the station on the reader's left
    /// on a small plate below it. The rest of the texture is cut away.
    pub fn disc(&self, p: &Pen, left: Option<&Stop>) {
        let round = |x: f64, y: f64, r: f64, tone: Ink| {
            p.set_fill_style(tone);
            p.begin_path();
            p.arc(x, y, r, 0., js::PI * 2.);
            p.fill();
        };
        let yellow = hex(0xf0b61c);
        p.clear_rect(0., 0., 256., 352.);
        round(128., 126., 124., hex(0xc98a1e));
        round(128., 126., 90., WHITE);
        round(128., 72., 29., yellow);
        self.label(p, &self.s.code, 128., 73., 25., 54., INK, 700);
        let name = &*self.s.name;
        let wide = if name.chars().count() < 4 { spread(name, "  ") } else { name.to_string() };
        self.label(p, &wide, 128., 130., 41., 150., INK, 700);
        self.label(p, english(&self.s), 128., 162., 20., 140., INK, 600);
        self.label(p, station_reading(&self.s), 128., 185., 18., 120., INK, 600);
        let Some(left) = left else { return };
        p.set_fill_style(hex(0x24292c));
        p.fill_rect(19., 294., 218., 54.);
        p.set_fill_style(WHITE);
        p.fill_rect(24., 299., 208., 44.);
        self.label(p, "←", 46., 320., 38., 40., INK, 800);
        round(91., 321., 20., yellow);
        self.label(p, &left.code, 91., 322., 16., 38., INK, 700);
        self.label(p, &short_name(left), 171., 314., 24., 108., INK, 700);
        self.label(p, english(left), 171., 334., 13., 108., INK, 600);
    }
    /// Upright name on the pylon in the forecourt.
    pub fn pylon(&self, p: &Pen) {
        if let Some(tone) = self.everline {
            return self.everline_pylon(p, tone);
        }
        p.set_fill_style(hex(0x1c69b8));
        p.fill_rect(0., 0., 256., 1080.);
        let word: Vec<String> = self.s.name.chars().chain(['역']).map(String::from).collect();
        let count = word.len() as f64;
        let step = js::min(188., 680. / count);
        for (i, letter) in word.iter().enumerate() {
            self.label(p, letter, 128., 150. + step * i as f64, step * 0.92, 220., WHITE, 700);
        }
        let y = 150. + step * count;
        self.label(p, english(&self.s), 128., y + 18., 50., 226., WHITE, 600);
        self.label(p, "Station", 128., y + 78., 46., 226., WHITE, 600);
        self.label(p, station_reading(&self.s), 128., y + 142., 42., 226., WHITE, 500);
    }
    // Airport maglev, photographed 2016 to 2023: blue boards over the street
    // stairs, and a blue sign with the coming stops and an arrow above the platform.
    pub fn entrance(&self, p: &Pen) {
        p.set_fill_style(hex(0x2b7dcd));
        p.fill_rect(0., 0., 1280., 256.);
        self.label(p, &format!("{}역", self.s.name), 400., 128., 130., 640., WHITE, 700);
        self.label(p, &format!("{} Station", english(&self.s)), 930., 128., 54., 360., WHITE, 500);
    }
    /// The interchange stops ahead of an underground airport railway platform.
    fn ahead(&self, seoul_bound: bool) -> Vec<&Stop> {
        if !self.arex || self.outside || self.airport {
            return vec![];
        }
        let stops = &self.line.stops;
        let find = |code: &str| stops.iter().position(|s| s.code == code);
        let here = find(&self.s.code);
        let hubs = if seoul_bound { ["A05", "A03", "A01"] } else { ["A05", "A07", "A10"] };
        let backwards = (stops[0].code == "A01") == seoul_bound;
        hubs.into_iter().filter_map(find).filter(|i| if backwards { Some(*i) < here } else { Some(*i) > here }).map(|i| &stops[i]).collect()
    }
    /// Boards over the platforms of Line 1. The arrow points to the track, so
    /// each face has its own print: `to` = 1 right, -1 left, 0 without an arrow.
    pub fn guide(&self, p: &Pen, look: BoardLook, Board { names, number }: &Board, to: f64) {
        let ground = hex(match look.ground {
            Ground::Blue => 0x1c50a0,
            Ground::Light => 0x1a6fb6,
            Ground::Navy => 0x1e2550,
            Ground::Black => 0x1f2226,
        });
        p.set_fill_style(hex(0xa9adb0));
        p.fill_rect(0., 0., 1024., 208.);
        p.set_fill_style(ground);
        p.fill_rect(7., 7., 1010., 194.);
        // Lay the board out from the arrow inwards, then mirror the positions.
        let s = if to < 0. { -1. } else { 1. };
        let at = |u: f64| 512. + s * (512. - u);
        let mut u = 30.;
        if to != 0. {
            self.horizontal(p, at(u + 62.), 104., s, 124., WHITE);
            u += 146.;
        }
        if let Some(number) = number {
            if look.boxed {
                p.set_stroke_style(WHITE);
                p.set_line_width(5.);
                p.begin_path();
                p.round_rect(at(u + 50.) - 46., 48., 92., 112., 12.);
                p.stroke();
            }
            self.label(p, number, at(u + 50.), 106., if look.boxed { 88. } else { 138. }, 88., WHITE, 700);
            u += 116.;
        }
        if look.roundel {
            p.set_fill_style(if matches!(look.ground, Ground::Navy | Ground::Black) { hex(0x2c78bd) } else { ground });
            p.begin_path();
            p.arc(at(u + 52.), 104., 46., 0., js::PI * 2.);
            p.fill();
            p.set_stroke_style(WHITE);
            p.set_line_width(4.);
            p.stroke();
            self.label(p, "1호선", at(u + 52.), 95., 31., 80., WHITE, 700);
            self.label(p, "Line 1", at(u + 52.), 125., 18., 60., WHITE, 500);
            u += 118.;
        }
        // The names keep their order whichever way the arrow points.
        let mut list = names.clone();
        if to > 0. {
            list.reverse();
        }
        let width = 994. - u;
        let count: Vec<f64> = list.iter().map(|t| js::max(2.6, js::length(t) as f64) + 0.7).collect();
        let sum = count.iter().fold(0., |a, b| a + b);
        let size = js::min(66., width / sum);
        let mut v = u + js::max(0., js::min(18., width - sum * size));
        for (i, (t, count)) in list.iter().zip(count).enumerate() {
            let w = count * size;
            let x = at(v + w / 2.);
            self.label(p, t, x, 84., size, w - size * 0.2, WHITE, 700);
            self.label(p, board_english(t), x, 143., js::min(27., size * 0.5), w - 8., WHITE, 500);
            v += w;
            if look.dots && i < list.len() - 1 {
                self.label(p, "·", at(v), 84., size, size * 0.4, WHITE, 700);
            }
        }
    }
    /// Gaebong (#18970), Oryu-dong (#18971), Onsu (#26100) and Wolgye (#25644).
    /// Banghak (#18464) and Baebang (#19100, #31538) have loose blue letters.
    /// Ssangyong (#19116) has blue letters on white louvres.
    pub fn roof_name(&self, p: &Pen) {
        let code = &*self.s.code;
        let (name, english) = (format!("{}역", self.s.name), format!("{} Station", english(&self.s)));
        if code == "P171" {
            let blue = hex(0x2a4678);
            self.label(p, &format!("{}(나사렛대)역", self.s.name), 384., 116., 124., 760., blue, 700);
            self.label(p, "Ssangyong (Korea Nazarene Univ.) Station", 384., 216., 46., 760., blue, 600);
            return;
        }
        if matches!(code, "115" | "P174") {
            let (blue, banghak) = (hex(0x2650a0), code == "115");
            self.label(p, &name, 384., if banghak { 84. } else { 100. }, 150., 700., blue, 700);
            if banghak {
                self.label(p, "(도봉구청)", 384., 182., 50., 500., blue, 700);
            }
            self.label(p, &english, 384., if banghak { 244. } else { 222. }, 52., 680., blue, 600);
            return;
        }
        p.set_fill_style(hex(0xd9dcdc));
        p.fill_rect(0., 0., 768., 288.);
        // Uijeongbu (#18963) and Jemulpo (#24556) have blue letters on white louvres.
        let bare = matches!(code, "110" | "158");
        let ink = if bare { hex(0x2b4f9c) } else { WHITE };
        if bare {
            p.set_fill_style(hex(0xc3c8ca));
            for i in 0..12 {
                p.fill_rect(0., 12. + i as f64 * 24., 768., 5.);
            }
        } else {
            p.set_fill_style(hex(0x1b5fae));
            p.fill_rect(9., 9., 750., 270.);
        }
        self.label(p, &name, 384., 112., if bare { 176. } else { 148. }, 700., ink, 700);
        self.label(p, &english, 384., 221., if bare { 56. } else { 44. }, 650., ink, if bare { 700 } else { 500 });
    }
    /// Soyosan (#25122), Dongam (#24546) and Seokgye (#28298). The numbers of
    /// the exits are left out.
    pub fn line1_entrance(&self, p: &Pen) {
        p.set_fill_style(hex(0x1c50a0));
        p.fill_rect(0., 0., 1200., 140.);
        p.set_stroke_style(WHITE);
        p.set_line_width(4.);
        p.begin_path();
        p.arc(270., 70., 44., 0., js::PI * 2.);
        p.stroke();
        self.label(p, &self.s.code, 270., 72., if js::length(&self.s.code) > 3 { 27. } else { 38. }, 76., WHITE, 700);
        self.label(p, &self.s.name, 470., 72., 82., 270., WHITE, 700);
        self.label(p, english(&self.s), 760., 76., 44., 280., WHITE, 500);
        self.label(p, "출입구", 1080., 58., 36., 170., WHITE, 700);
        self.label(p, "Entrance", 1080., 98., 22., 170., WHITE, 500);
    }
    /// One slim black board of the Ui-Sinseol Line says where to board, with
    /// the arrow towards the doors: on the left in 964, on the right on its
    /// other face (965).
    fn ui_platform(&self, p: &Pen, next: Option<&Stop>, last: &Stop, right: bool) {
        p.set_fill_style(hex(0x232427));
        p.fill_rect(0., 0., 1280., 256.);
        p.save();
        p.scale(0.62, 1.);
        let at = |x: f64| if right { 2064. - x } else { x };
        self.horizontal(p, at(112.), 128., if right { 1. } else { -1. }, 118., WHITE);
        self.badge(p, at(272.), 128., 74., "UI", hex(0x8fc31f), WHITE);
        let stops = match next.filter(|next| next.name != last.name) {
            Some(next) if right => vec![next, last],
            Some(next) => vec![last, next],
            None => vec![last],
        };
        let w = if stops.len() > 1 { 345. } else { 520. };
        let start = if right { at(390. + w * stops.len() as f64) } else { 390. };
        for (i, stop) in stops.into_iter().enumerate() {
            let x = start + w * (i as f64 + 0.5);
            if i > 0 {
                p.set_fill_style(WHITE);
                p.fill_rect(start + w * i as f64 - 3., 62., 6., 128.);
            }
            self.label(p, &stop.name, x, 96., 92., w - 44., WHITE, 600);
            self.label(p, english(stop), x, 182., 46., w - 44., WHITE, 500);
        }
        let tracks = if right { 610. } else { 1740. };
        self.label(p, "타는 곳", if right { 300. } else { 1420. }, 130., 124., 380., WHITE, 600);
        self.label(p, "Tracks", tracks, 92., 62., 200., WHITE, 500);
        self.label(p, "乘车 のりば", tracks, 174., 42., 200., WHITE, 500);
        p.restore();
    }
    /// Names side by side, each over its English, from `left` to `right`.
    fn name_row(&self, p: &Pen, names: &[(&str, &str)], [left, right]: [f64; 2], ink: Ink, dots: bool) {
        // Longer names take a wider share of the board.
        let share: Vec<f64> = names.iter().map(|(ko, _)| js::max(2.4, js::length(ko) as f64) + 0.9).collect();
        let unit = js::min(92., (right - left) / share.iter().sum::<f64>());
        let size = js::min(68., unit * 1.2);
        let mut at = left;
        for (i, (ko, en)) in names.iter().enumerate() {
            let w = share[i] * unit;
            let x = at + w / 2.;
            if dots && i != 0 {
                self.label(p, "·", at, 98., size * 0.9, unit * 0.3, ink, 700);
            }
            at += w;
            // Dark letters on a white panel are heavier than the font at hand (4686, 4571).
            // From the far end of a platform thin ones would fade into it.
            let heavy = dots && ink != WHITE;
            for (text, y, size, room, weight) in [(ko, 98., size, w - unit * 0.35, 700), (en, 170., js::max(24., size * 0.5), w - unit * 0.25, 500)] {
                self.label(p, text, x, y, size, room, ink, weight);
                if heavy {
                    p.set_stroke_style(ink);
                    p.set_line_width(size * 0.07);
                    p.stroke_text(text, x, y, room);
                }
            }
        }
    }
    /// Names of a platform board as photographed, the nearest one first.
    fn names_read(&self, dir: f64) -> Option<Vec<(&str, &str)>> {
        way_back(&self.s.code).filter(|_| !WEB_LOOK).map(|names| names.to_vec()).or_else(|| {
            let names = read_board(&self.line.code, &self.s.code, dir > 0.).filter(|_| !WEB_LOOK)?;
            let own = |name: &str| self.line.stops.iter().find(|stop| stop.name == name);
            Some(names.iter().map(|&name| (name, own(name).map_or(far_name(name), english))).collect())
        })
    }
    /// Boards hung across the platform on the Suin-Bundang Line (5542, 4629, 4626,
    /// 6182, 4616, 383), the Shinbundang Line (4513, 5587) and GTX-A (416, 6301).
    /// The arrow at the end next to the train, on the reader's left where `to` is
    /// -1, then the number and the line, then the names from the nearest one on.
    pub fn way_board(&self, p: &Pen, number: &str, next: Option<&Stop>, last: &Stop, dir: f64, to: f64) {
        let at = |x: f64| if to < 0. { x } else { 1280. - x };
        let bundang = self.line.code == "Kd";
        // Trains end here at platform 1 of Incheon (5769).
        let names: Vec<(&str, &str)> = if bundang && self.s.code == "K272" && dir > 0. {
            vec![("당역종착", "Terminal station")]
        } else {
            self.names_read(dir).unwrap_or_else(|| next.filter(|n| n.name != last.name).into_iter().chain([last]).map(|s| (&*s.name, english(s))).collect())
        };
        let short = transfers(self.line.code.get(..2).unwrap_or_default()).unwrap_or_default();
        p.set_fill_style(if bundang { BLUE } else { hex(if self.line.code == "Kg" { 0x1f1c1c } else { 0x333a46 }) });
        p.fill_rect(0., 0., 1280., 256.);
        self.horizontal(p, at(98.), 128., to, 124., WHITE);
        if self.line.code == "Kg" {
            p.set_fill_style(self.color);
            p.fill_rect(at(198.) - 4., 0., 8., 256.);
            self.badge(p, at(306.), 128., 90., short, self.color, WHITE);
            // The far end above the next stop.
            let rows = names.len().min(2);
            let shown = names.last().into_iter().chain(names.first().filter(|_| rows == 2));
            for (i, (ko, en)) in shown.enumerate() {
                let y = if rows == 2 { 74. + i as f64 * 108. } else { 128. };
                let [wide, side] = [js::length(ko) as f64 * 82., js::length(en) as f64 * 21.];
                self.label(p, ko, at(420. + wide / 2.), y, 86., wide, WHITE, 700);
                self.label(p, en, at(442. + wide + side / 2.), y, 42., side, WHITE, 500);
            }
            return;
        }
        let start = if bundang {
            self.label(p, number, at(222.), 131., 158., 120., WHITE, 600);
            self.badge(p, at(366.), 128., 78., short, self.color, INK);
            472.
        } else {
            self.badge(p, at(262.), 128., 88., short, self.color, WHITE);
            380.
        };
        // The nearest name stays beside the arrow, so the row runs the other way.
        let room = 1250. - start;
        let share: f64 = names.iter().map(|(ko, _)| js::max(2.4, js::length(ko) as f64) + 0.9).sum();
        let taken = js::min(92. * share, room);
        if to < 0. {
            self.name_row(p, &names, [start, start + taken], WHITE, !bundang);
        } else {
            let names: Vec<_> = names.into_iter().rev().collect();
            self.name_row(p, &names, [1280. - start - taken, 1280. - start], WHITE, !bundang);
        }
    }
    pub fn platform(&self, p: &Pen, number: &str, next: Option<&Stop>, last: &Stop, dir: f64, mirror: bool) {
        let back = way_back(&self.s.code).filter(|_| !WEB_LOOK);
        let read = self.names_read(dir);
        // Dots stand between the names on Line 2 and on some boards of Line 5.
        let dots = self.line.code.starts_with("K2") || matches!(&*self.s.code, "524" | "534" | "538");
        if self.line.code == "Kl" {
            // Sinseol-dong names Bomun and Bukhansan Ui (30508).
            let stop = |code: &str| self.line.stops.iter().find(|s| s.code == code);
            if !WEB_LOOK && self.s.code == "S122" && next.is_none()
                && let (Some(near), Some(end)) = (stop("S121"), stop("S110"))
            {
                return self.ui_platform(p, Some(near), end, mirror);
            }
            return self.ui_platform(p, next, last, mirror);
        }
        // The next stop, then the terminus.
        let coming: Vec<&Stop> = next.filter(|n| n.name != last.name).into_iter().chain([last]).collect();
        if self.gold {
            self.gold_case(p, 1280.);
            // With the arrow on the left everything moves to the other side of it.
            let shift = if mirror { 268. } else { 0. };
            self.label(p, "타는 곳", 196. + shift, 128., 92., 300., WHITE, 600);
            self.label(p, "Tracks", 420. + shift, 96., 44., 130., WHITE, 500);
            self.label(p, "乘车  のりば", 420. + shift, 162., 26., 140., WHITE, 500);
            for (i, (ko, en)) in back.unwrap_or_default().iter().enumerate() {
                let x = 580. + shift + i as f64 * 150.;
                self.label(p, ko, x, 98., 58., 136., WHITE, 700);
                self.label(p, en, x, 166., 26., 136., WHITE, 500);
            }
            for (i, stop) in coming.iter().enumerate().filter(|_| back.is_none()) {
                let x = shift + if coming.len() > 1 { 640. + i as f64 * 230. } else { 760. };
                let ko = if stop.code == "G106" { short_name(stop) } else { stop.name.clone() };
                self.label(p, &ko, x, 98., 58., 210., WHITE, 700);
                self.label(p, english(stop), x, 166., 26., 210., WHITE, 500);
            }
            self.badge(p, if mirror { 230. } else { 1040. }, 128., 72., operators::badge(Operator::Gimpo), WHITE, INK);
            self.horizontal(p, if mirror { 84. } else { 1190. }, 128., if mirror { -1. } else { 1. }, 110., WHITE);
            return;
        }
        if self.maglev {
            // Lit blue board with the far end of the line only, and no arrow at the
            // terminus itself: photos 1, 6257, 6509, 6514 and 43819.
            let (airport, end) = (last.code == "101", last.code == self.s.code);
            let x = if end {
                640.
            } else if mirror {
                760.
            } else {
                480.
            };
            p.set_fill_style(hex(0x1f5fd0));
            p.fill_rect(0., 0., 1280., 256.);
            let name = if airport { "인천국제공항" } else { &*last.name };
            self.label(p, &format!("{name}{}", if end { "(종착역)" } else { "" }), x, 84., 104., 820., WHITE, 700);
            p.set_fill_style(WHITE);
            p.fill_rect(x - 390., 146., 780., 4.);
            p.fill_rect(x + 150., 146., 4., 72.);
            let name = if airport { "Incheon International Airport" } else { english(last) };
            self.label(p, &format!("{name}{}", if end { " Terminal Station" } else { "" }), x - 122., 192., 46., 510., WHITE, 500);
            let name = if airport { "仁川國際空港" } else { "龍遊" };
            self.label(p, &format!("{name}{}", if end { "終着驛" } else { "" }), x + 272., 192., 44., 222., WHITE, 500);
            if !end {
                self.horizontal(p, if mirror { 150. } else { 1130. }, 128., if mirror { -1. } else { 1. }, 190., WHITE);
            }
            return;
        }
        let ahead = self.ahead(self.s.code == "A11" || dir < 0.);
        let photographed = if self.arex { airport_hubs(&self.s.code, self.s.code == "A11" || dir < 0.) } else { None };
        if self.airport || !ahead.is_empty() || photographed.is_some() || (self.arex && self.s.code == "A07") {
            // 202403 AREX Local Platform 1,2, Terminal 1, and A07 Geomam
            // Platform 2.JPG. These signs advertise the all-stop service.
            let towards_seoul = self.s.code == "A11" || dir < 0.;
            let ahead: Vec<_> = ahead.iter().map(|s| (&*s.name, english(s))).collect();
            let hubs: &[(&str, &str)] = if let Some(photographed) = photographed {
                photographed
            } else if !ahead.is_empty() {
                &ahead
            } else if towards_seoul {
                &[("김포공항", "Gimpo Int'l Airport"), ("홍대입구", "Hongik Univ."), ("서울역", "Seoul Station")]
            } else if self.airport {
                &[("인천공항 2터미널", "Incheon Int'l Airport Terminal 2")]
            } else {
                &[("운서", "Unseo"), ("공항화물청사", "Cargo Terminal"), ("인천공항", "Incheon Int'l Airport")]
            };
            p.set_fill_style(hex(0x252936));
            p.fill_rect(0., 0., 1280., 256.);
            let bare = photographed.is_some() && self.s.code != "A10";
            // The end of the board with the mark: #4415, #6408 and #44808 at the left.
            let at_left = matches!((&*self.s.code, towards_seoul), ("A03", false) | ("A042", true) | ("A072", false));
            let (from, span) = match (bare, at_left) {
                (false, _) => (20., 887.),
                (true, true) => (200., 1060.),
                (true, false) => (20., 1060.),
            };
            let w = span / hubs.len() as f64;
            for (i, (ko, en)) in hubs.iter().enumerate() {
                let i = i as f64;
                let x = from + 2. + w * (i + 0.5);
                if i != 0. {
                    p.set_fill_style(hex(0xb2b7bd));
                    p.fill_rect(from + w * i, 62., 3., 128.);
                }
                self.label(p, ko, x, 94., 60., w - 27., WHITE, 700);
                self.label(p, en, x, 169., 31., w - 23., WHITE, 500);
            }
            if bare {
                airport_mark(p, if at_left { 110. } else { 1170. }, 128., 72.);
                return;
            }
            self.badge(p, 1010., 128., 87., "일반열차", hex(0x10539a), WHITE);
            p.set_stroke_style(WHITE);
            p.set_line_width(5.);
            p.stroke_rect(1125., 54., 124., 123.);
            self.label(p, number, 1187., 115., 103., 104., WHITE, 700);
            self.label(p, "타는 곳", 1188., 204., 26., 142., WHITE, 700);
            return;
        }
        if self.jayang || self.oksu3 {
            p.set_fill_style(hex(0x22252c));
            p.fill_rect(0., 0., 1280., 256.);
            p.set_fill_style(WHITE);
            p.fill_rect(10., 10., 1260., 236.);
            let at_left = self.jayang;
            let x = if at_left { 137. } else { 1143. };
            let center = if at_left { 757. } else { 523. };
            self.badge(
                p,
                x,
                128.,
                101.,
                if self.jayang { "7" } else { "3" },
                if self.jayang { hex(0x697623) } else { hex(0xe46719) },
                WHITE,
            );
            // Fixed wayfinding lists interchange hubs rather than the selected
            // train's short-working destination. Reverse for the other platform.
            let (ko, en) = if self.jayang {
                if dir == 1. {
                    ("청담 · 고속터미널 · 가산디지털단지 · 석남", "Cheongdam · Express Bus Terminal · Gasan Digital Complex · Seongnam")
                } else {
                    ("건대입구 · 상봉 · 노원 · 장암", "Konkuk Univ. · Sangbong · Nowon · Jangam")
                }
            } else if dir == 1. {
                ("압구정 · 교대 · 수서 · 오금", "Apgujeong · Seoul Nat'l Univ. of Education · Suseo · Ogeum")
            } else {
                ("금호 · 충무로 · 종로3가 · 대화", "Geumho · Chungmuro · Jongno 3(sam)-ga · Daehwa")
            };
            self.label(p, ko, center, 97., 75., 937., INK, 700);
            self.label(p, &format!("For {en}"), center, 180., 41., 942., INK, 500);
            return;
        }
        if self.oksu_rail {
            p.set_fill_style(hex(0x0f4d8b));
            p.fill_rect(0., 0., 1280., 256.);
            let hubs = if dir == 1. {
                ["응봉 · 왕십리 · 청량리", "Eungbong · Wangsimni · Cheongnyangni"]
            } else {
                ["한남 · 이촌 · 용산", "Hannam · Ichon · Yongsan"]
            };
            self.label(p, hubs[0], 467., 92., 81., 849., WHITE, 700);
            self.label(p, hubs[1], 467., 176., 42., 849., WHITE, 500);
            p.set_stroke_style(WHITE);
            p.set_line_width(5.);
            p.stroke_rect(933., 56., 130., 144.);
            self.label(p, number, 998., 131., 103., 114., WHITE, 700);
            self.horizontal(p, 1171., 128., 1., 127., WHITE);
            return;
        }
        if let Some(names) = read.as_deref().filter(|_| self.line.code.starts_with("K2")) {
            // The badge and the names alone, dark on white (4603, 4686, 4702,
            // 4715).
            let (ground, ink) = if dark_board(&self.s.code) { (hex(0x27282d), WHITE) } else { (hex(0xecedea), hex(0x232528)) };
            p.set_fill_style(ground);
            p.fill_rect(0., 0., 1280., 256.);
            self.badge(p, 121., 126., 87., "2", self.color, WHITE);
            return self.name_row(p, names, [232., 1264.], ink, dots);
        }
        if self.line.code == "K2" {
            // Jamsil, Seoul Institute 2016-CR-06-02, p. 29. Show the upcoming
            // interchange hubs on the circular line, even for a short working.
            let around = &self.line.stops[..self.line.stops.len() - 1];
            let n = around.len() as f64;
            let hubs = [
                "시청",
                "왕십리",
                "성수",
                "건대입구",
                "잠실",
                "삼성",
                "선릉",
                "강남",
                "교대",
                "사당",
                "신림",
                "신도림",
                "당산",
                "홍대입구",
                "충정로",
            ];
            // -1 when missing, as findIndex has it.
            let index = around.iter().position(|stop| stop.code == self.s.code).map_or(-1., |i| i as f64);
            let mut stops: Vec<&Stop> = Vec::new();
            let mut i = 1.;
            while i < n && stops.len() < 4 {
                let stop = &around[((index + i * dir + n) % n) as usize];
                if hubs.contains(&&*stop.name) {
                    stops.push(stop);
                }
                i += 1.;
            }
            p.set_fill_style(hex(0x27282d));
            p.fill_rect(0., 0., 1280., 256.);
            self.badge(p, 121., 126., 87., "2", self.color, WHITE);
            self.label(p, if dir > 0. { "내선순환" } else { "외선순환" }, 343., 96., 55., 218., WHITE, 700);
            self.label(p, if dir > 0. { "Inner Circle" } else { "Outer Circle" }, 343., 160., 30., 211., WHITE, 500);
            p.set_fill_style(WHITE);
            p.fill_rect(477., 42., 4., 172.);
            for (i, stop) in stops.iter().enumerate() {
                let i = i as f64;
                let x = 590. + i * 193.;
                self.label(p, &stop.name, x, 88., 48., 174., WHITE, 700);
                self.label(p, english(stop), x, 148., 24., 175., WHITE, 500);
                self.label(p, word(station_reading(stop)), x, 185., 26., 173., WHITE, 500);
            }
            return;
        }
        if matches!(&*self.line.code, "K7" | "K8") {
            return self.hub_board(p, dir);
        }
        if super::stations::k6_end::hanger(p, &self.line, &self.s, last) {
            return;
        }
        if self.line.code == "Ki" {
            return self.seohae_board(p, next, last);
        }
        if self.line.code.starts_with("K1") && !self.rail
            && let Some(hubs) = line1_hubs(&self.s.code, dir)
        {
            return self.line1_board(p, &hubs);
        }
        p.set_fill_style(if self.rail { BLUE } else { INK });
        p.fill_rect(0., 0., 1280., 256.);
        p.set_fill_style(WHITE);
        p.fill_rect(0., 0., 188., 256.);
        self.label(p, number, 94., 127., 170., 149., INK, 700);
        self.badge(p, 292., 120., 75., transfers(&self.line.code).unwrap_or(display_line(&self.line.code).short), self.color, WHITE);
        if let Some(names) = read.as_deref() {
            self.name_row(p, names, [392., 1260.], WHITE, dots);
            p.set_fill_style(if self.rail { YELLOW } else { self.color });
            p.fill_rect(188., 243., 1092., 13.);
            return;
        }
        let via = next.filter(|n| n.name != last.name);
        self.label(
            p,
            &format!("{}{} 방면", via.map_or(String::new(), |n| format!("{} · ", n.name)), last.name),
            816.,
            84.,
            74.,
            826.,
            WHITE,
            700,
        );
        self.label(
            p,
            &format!("For {}{}", via.map_or(String::new(), |n| format!("{} & ", english(n))), english(last)),
            816.,
            176.,
            41.,
            827.,
            WHITE,
            500,
        );
        p.set_fill_style(if self.rail { YELLOW } else { self.color });
        p.fill_rect(188., 243., 1092., 13.);
    }
    /// Hanging boards of Lines 7 and 8 list the main stops ahead beside the
    /// line badge. Dobongsan keeps the older white board with its yellow exit.
    /// The terminus names itself.
    fn hub_board(&self, p: &Pen, dir: f64) {
        const SEVEN: &[&str] = &[
            "도봉산", "노원", "태릉입구", "상봉", "군자", "건대입구", "고속터미널", "이수", "대림", "가산디지털단지", "온수", "부평구청",
        ];
        const EIGHT: &[&str] = &["별내", "구리", "천호", "잠실", "석촌", "가락시장", "복정"];
        let seven = self.line.code == "K7";
        let hubs = if seven { SEVEN } else { EIGHT };
        let all = &self.line.stops;
        let Some(index) = all.iter().position(|stop| stop.code == self.s.code) else { return };
        // Both ends of Line 8 name the way back: 4371 (Byeollae), 5698 (Moran).
        let end = index == if dir > 0. { all.len() - 1 } else { 0 };
        let dir = if !WEB_LOOK && !seven && end { -dir } else { dir };
        let ahead: Vec<&Stop> = if dir > 0. { all[index + 1..].iter().collect() } else { all[..index].iter().rev().collect() };
        let (end, between) = ahead.split_last().map_or((&all[index], &[][..]), |(&end, between)| (end, between));
        let main: Vec<&Stop> = between.iter().copied().filter(|stop| hubs.contains(&&*stop.name)).collect();
        let mut stops: Vec<&Stop> = match main.len() {
            0..3 => between.iter().take(3).copied().collect(),
            3 | 4 => main,
            n => [0., 1., 2., 3.].map(|i| main[js::round(i * (n as f64 - 1.) / 3.) as usize]).into(),
        };
        // Boards that could be read on photographs: 41204, 25405, 20170, 2998.
        let read: &[&str] = match (&*self.s.code, dir > 0.) {
            ("712", true) => &["태릉입구", "고속터미널"],
            ("731", false) => &["건대입구", "군자", "노원"],
            ("732", true) => &["고속터미널", "대림", "가산디지털단지"],
            ("738", false) => &["이수", "군자", "태릉입구"],
            _ => &[],
        };
        if !read.is_empty() {
            stops = between.iter().copied().filter(|stop| read.contains(&&*stop.name)).collect();
        }
        stops.push(end);
        let short = display_line(&self.line.code).short;
        if self.s.code == "710" {
            p.set_fill_style(hex(0xf3f3f0));
            p.fill_rect(0., 0., 1280., 256.);
            self.up(p, 82., 128., 58., INK);
            p.set_fill_style(YELLOW);
            p.fill_rect(164., 0., 420., 256.);
            self.label(p, "나가는 곳", 374., 98., 82., 350., INK, 700);
            self.label(p, "Way Out      出口", 374., 184., 36., 330., INK, 500);
            self.label(p, &end.name, 846., 100., 84., 330., INK, 700);
            self.label(p, english(end), 846., 184., 40., 330., INK, 500);
            self.badge(p, 1166., 128., 82., short, self.color, WHITE);
            return;
        }
        p.set_fill_style(hex(0x2b2a2c));
        p.fill_rect(0., 0., 1280., 256.);
        // The Bucheon and Byeollae extensions name the next stop and the
        // terminus beside a plain "tracks" title.
        let code = address(&self.s.code);
        if if seven { code >= 751. } else { code <= 809. } {
            // Seongnam, photographs 1303 and 6350: trains end at this platform.
            if self.s.code == "761" && ahead.is_empty() {
                self.label(p, "종 착 역", 540., 128., 104., 380., WHITE, 700);
                self.label(p, "Last station", 862., 100., 48., 250., WHITE, 500);
                self.label(p, "終着驛", 862., 162., 38., 250., WHITE, 500);
                return;
            }
            self.badge(p, 112., 128., 70., short, self.color, WHITE);
            // Byeollae has Guri, not the next stop (4371).
            let guri = between.iter().copied().find(|stop| !WEB_LOOK && self.s.code == "804" && stop.name == "구리");
            let names = if between.is_empty() { vec![end] } else { vec![guri.unwrap_or(ahead[0]), end] };
            let w = 560. / names.len() as f64;
            for (i, stop) in names.into_iter().enumerate() {
                let x = 212. + w * (i as f64 + 0.5);
                self.label(p, &stop.name, x, 102., 72., w - 24., WHITE, 700);
                self.label(p, english(stop), x, 172., 32., w - 24., WHITE, 500);
            }
            self.label(p, "타는 곳", 930., 128., 88., 270., WHITE, 700);
            self.label(p, "Tracks", 1160., 98., 46., 180., WHITE, 500);
            self.label(p, "乘车  のりば", 1160., 160., 32., 190., WHITE, 500);
            return;
        }
        // Most platforms still have the white board with a coloured end.
        // Dark ones were photographed at the stations listed here.
        let dark = matches!(&*self.s.code, "709" | "713" | "717" | "811" | "815" | "817" | "821");
        let tone = if dark { WHITE } else { INK };
        if dark {
            self.badge(p, 112., 128., 76., short, self.color, WHITE);
        } else {
            p.set_fill_style(hex(0xf1f1ee));
            p.fill_rect(0., 0., 1280., 256.);
            p.set_fill_style(self.color);
            p.fill_rect(0., 0., 204., 256.);
            self.badge(p, 102., 128., 80., short, WHITE, self.color);
        }
        // Longer names take a wider share of the board.
        let share: Vec<f64> = stops.iter().map(|stop| js::max(2.4, js::length(&stop.name) as f64) + 0.9).collect();
        let unit = 1040. / share.iter().fold(0., |sum, v| sum + v);
        let mut left = 212.;
        for (i, stop) in stops.into_iter().enumerate() {
            let w = share[i] * unit;
            let x = left + w / 2.;
            if i != 0 {
                self.label(p, "·", left, 98., 60., 24., tone, 700);
            }
            left += w;
            self.label(p, &stop.name, x, 100., 68., w - 26., tone, 700);
            self.label(p, english(stop), x, 172., 34., w - 22., tone, 500);
        }
    }
    /// Seohae Line hangers in Commons views of Choji, Seonbu and Dalmi: navy
    /// panels with the line roundel, the next stop and the end of the line.
    fn seohae_board(&self, p: &Pen, next: Option<&Stop>, last: &Stop) {
        p.set_fill_style(hex(0x1c2550));
        p.fill_rect(0., 0., 1280., 256.);
        self.badge(p, 150., 126., 88., transfers(&self.line.code).unwrap_or(display_line(&self.line.code).short), self.color, WHITE);
        let Some(next) = next else {
            self.label(p, "내리는 곳", 740., 100., 104., 820., WHITE, 700);
            self.label(p, "Arrivals", 740., 192., 46., 820., WHITE, 500);
            return;
        };
        let names = if next.name == last.name { vec![(next, 740.)] } else { vec![(next, 500.), (last, 970.)] };
        for (stop, x) in names {
            self.label(p, &stop.name, x, 100., 104., 440., WHITE, 700);
            self.label(p, english(stop), x, 192., 46., 440., WHITE, 500);
        }
    }
    // White names on a slate band, over every platform door of Line 6 and the
    // later doors of Line 5. Line 6 has no roundels, only a small orange mark.
    fn slate_header(&self, p: &Pen, ground: Option<u32>, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
        let six = self.line.code == "K6";
        let faint = hex(0xb4b8be);
        if let Some(ground) = ground {
            p.set_fill_style(hex(ground));
            p.fill_rect(0., 0., 768., 128.);
        }
        let caption = |stop: &Stop, x: f64, big: bool, hue: Ink| {
            let (size, width) = if big { (35., 150.) } else { (23., 84.) };
            let half = js::min(width, stop.name.chars().count() as f64 * size * 0.96) / 2.;
            let y = if big { 54. } else { 58. };
            if !six {
                self.badge(p, x - half - if big { 28. } else { 17. }, y, if big { 21. } else { 13. }, &stop.code, self.color, WHITE);
            }
            self.label(p, &stop.name, x, y, size, width, hue, 700);
            let reading = station_reading(stop);
            if six {
                if big {
                    self.label(p, &stop.code, x + half + 17., 44., 14., 30., hue, 500);
                    if let Some((second, _)) = super::stations::k6_survey::head_name(&self.line.code, &stop.code) {
                        let wide = js::min(76., (js::length(second) as f64 + 0.7) * 11.);
                        self.label(p, &format!("({second})"), x + half + 5. + wide / 2., 61., 11., wide, hue, 500);
                    }
                    self.label(p, &super::stations::k6_survey::head_english(&self.line.code, &stop.code, english(stop)), x, 82., 17., 190., hue, 500);
                    self.label(p, word(reading), x, 101., 13., 140., hue, 500);
                } else {
                    self.label(p, english(stop), x, 77., 12., 96., hue, 500);
                    self.label(p, word(reading), x, 91., 10., 90., hue, 500);
                }
            } else if big {
                self.label(p, english(stop), x + half + 48., 46., 14., 84., hue, 500);
                self.label(p, reading, x + half + 48., 64., 11., 84., hue, 500);
            } else {
                self.label(p, english(stop), x + half + 38., 53., 10., 62., hue, 500);
                self.label(p, reading, x + half + 38., 65., 8., 62., hue, 500);
            }
        };
        let (away, shift) = if six { (250., 0.) } else { (285., 16.) };
        caption(&self.s, if six { 384. } else { 372. }, true, WHITE);
        if let Some(prev) = prev {
            caption(prev, 384. - side * away - shift, false, faint);
        }
        let Some(next) = next else { return };
        caption(next, 384. + side * away - shift, false, WHITE);
        if !six {
            return self.horizontal(p, 384. + side * if side > 0. { 152. } else { 140. }, 57., side, 25., WHITE);
        }
        p.save();
        p.translate(384. + side * 186., 58.);
        p.scale(side, 1.);
        p.set_fill_style(hex(0xeba03a));
        p.fill_path(&Outline::svg("M-8 -9L8 0L-8 9Z"));
        p.restore();
    }
    // Fixed addresses stay on the panel when the service is express or turns
    // short. The screen-door header is viewed from inside the platform.
    fn metro_header(&self, p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
        let strip = door_head(&self.line.code, &self.s.code);
        if let Some(band) = strip.and_then(|strip| strip.band) {
            return self.slate_header(p, Some(band), side, prev, next);
        }
        if !WEB_LOOK && self.flush == Some(Lintel::Grey) {
            // Roundels and an arrow between the names where they have been renewed
            // (5582, 4969, 5640, 5852, 5781, 4862, 5614, 5501, 5538, 6654, 1300,
            // 4857, 5121, 5680). Isu still had the first names in August 2026 (837).
            let renewed = match &*self.line.code {
                "K7" => matches!(&*self.s.code, "732" | "735" | "742" | "746" | "752" | "756" | "757" | "758" | "759" | "760" | "761"),
                "K8" => matches!(&*self.s.code, "810" | "815" | "824"),
                _ => false,
            };
            if renewed {
                return self.slate_header(p, None, side, prev, next);
            }
            return self.grey_header(p, side, prev, next);
        }
        // Plates from the first years that still hung there in 2025 and 2026 (5454,
        // 5456, 5460, 2459, 5908, 5873, 7384). Yongmasan and Hak-dong have new names.
        if !WEB_LOOK && self.line.code == "K7" && matches!(&*self.s.code, "710" | "712" | "713" | "717" | "719" | "725" | "730") {
            return self.plate_header(p, side, prev, next);
        }
        let stripe = if among(&self.line.code, "5678") { 0. } else { 117. };
        // Dark olive roundels on the white heads (5491, 5189, 5188, 5186, 5285, 5284).
        let white_head = !WEB_LOOK && self.line.code == "K7" && ("711".."732").contains(&&*self.s.code);
        let tone = if self.jayang {
            hex(0x697623)
        } else if white_head {
            hex(0x5b6b38)
        } else {
            self.color
        };
        // Names are printed straight onto the lintel, which carries its own stripe.
        // Seongsu prints them in white on its bare metal head, and so do the grey
        // heads of the later screens.
        let bare = bare_head(&self.line, &self.s);
        let plain = bare || self.flush == Some(Lintel::Grey) || door_finish(&self.line.code, &self.s.code).is_some_and(|d| d.plain);
        let hue = if plain { WHITE } else { INK };
        if self.flush.is_none() {
            p.set_fill_style(hex(if bare {
                0x74787b
            } else if plain {
                0x62676c
            } else {
                0xf4f4f2
            }));
            p.fill_rect(0., 0., 768., 128.);
            if !plain && strip.is_none_or(|strip| strip.stripe) {
                p.set_fill_style(tone);
                p.fill_rect(0., stripe, 768., 11.);
            }
        }
        let y = if stripe == 0. { 69. } else { 59. };
        self.badge(p, 274., y, if self.jayang { 22. } else { 20. }, &self.s.code, tone, WHITE);
        if self.jayang {
            self.label(p, &self.spaced, 347., y - 17., 34., 87., INK, 700);
            self.label(p, "(뚝섬한강공원)", 347., y + 18., 16., 98., INK, 700);
            self.label(p, "Jayang", 455., y - 16., 17., 95., hue, 500);
            self.label(p, "(Ttukseom Hangang Park)", 456., y + 3., 12., 110., hue, 500);
            self.label(p, self.extra, 451., y + 21., 11., 91., hue, 500);
        } else if js::length(&self.s.name) <= 3 {
            self.label(p, &self.spaced, 353., y + 2., 39., 105., hue, 700);
            self.label(p, english(&self.s), 459., y - 12., 19., 110., hue, 500);
            self.label(p, self.extra, 460., y + 13., 15., 113., hue, 500);
        } else {
            self.label(p, &self.s.name, 403., y - 15., 36., 208., hue, 700);
            self.label(p, english(&self.s), 403., y + 14., 17., 218., hue, 500);
            self.label(p, self.extra, 403., y + 34., 13., 218., hue, 500);
        }
        for (o, stop) in [(-side, prev), (side, next)] {
            let Some(stop) = stop else {
                continue;
            };
            let x = 384. + o * 275.;
            self.badge(p, x - 83., y, 15., &stop.code, tone, WHITE);
            self.label(p, &stop.name, x - 27., y, 23., 73., hue, 700);
            self.label(p, english(stop), x + 57., y - 9., 13., 84., hue, 500);
            self.label(p, station_reading(stop), x + 57., y + 10., 11., 85., hue, 500);
        }
        if next.is_some() {
            self.horizontal(p, if side > 0. { 536. } else { 231. }, y, side, 29., hue);
        }
    }
    /// A grey plate on the white heads of Dobongsan and some stations after it: dark roundels, black names
    /// with the readings below, and the arrow at the end beyond the next stop
    /// (5454, 5455, 6825, 5876).
    fn plate_header(&self, p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
        p.set_fill_style(hex(match &*self.s.code {
            "710" => 0xcccbc4,
            // The plate at Madeul is as white as the head.
            "712" => 0xe9e9e6,
            _ => 0xd6d4cb,
        }));
        p.fill_rect(14., 14., 740., 96.);
        let olive = hex(0x5b6349);
        let entry = |stop: &Stop, x: f64, big: bool| {
            let (r, size, room) = if big { (25., 43., 132.) } else { (18., 28., 92.) };
            let half = js::min(room, js::length(&stop.name) as f64 * size) / 2.;
            self.badge(p, x - half - r - 6., 54., r, &stop.code, olive, WHITE);
            self.label(p, &stop.name, x, 50., size, room, INK, 700);
            self.label(p, english(stop), x - half * 0.4, if big { 84. } else { 77. }, if big { 14. } else { 11. }, room * 0.7, INK, 600);
            self.label(p, station_reading(stop), x + half * 0.85, if big { 84. } else { 77. }, if big { 11. } else { 8.5 }, room * 0.7, INK, 500);
        };
        // The three names sit off the middle to leave the arrow its place.
        let middle = 384. - side * 24.;
        entry(&self.s, middle + 14., true);
        for (o, stop) in [(-side, prev), (side, next)] {
            if let Some(stop) = stop {
                entry(stop, middle + o * 228. + 14., false);
            }
        }
        if next.is_some() {
            self.horizontal(p, 384. + side * 332., 54., side, 44., INK);
        }
    }
    /// White names on the bare grey heads of Lines 7 and 8: the number stands
    /// beside the name, the reading on a dark plate and a small yellow arrow
    /// points to the next stop (347, 52961, 20174).
    fn grey_header(&self, p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
        let plate = |x: f64, y: f64, w: f64, h: f64| {
            p.set_fill_style(hex(0x42484c));
            p.fill_rect(x - w / 2., y - h / 2., w, h);
        };
        let name = &self.s.name;
        let wide = js::min(js::length(name) as f64 * 44., 236.);
        self.label(p, name, 384., 30., 46., wide, WHITE, 700);
        self.label(p, &self.s.code, 384. + wide / 2. + 24., 40., 21., 44., WHITE, 500);
        self.label(p, english(&self.s), 384., 69., 23., 250., WHITE, 500);
        plate(384., 102., 210., 26.);
        self.label(p, self.extra, 384., 103., 18., 200., WHITE, 500);
        for (o, stop) in [(-side, prev), (side, next)] {
            let Some(stop) = stop else { continue };
            let x = 384. + o * 275.;
            self.label(p, &stop.name, x, 56., 25., 140., WHITE, 700);
            self.label(p, english(stop), x, 79., 13., 140., WHITE, 500);
            plate(x, 101., 132., 19.);
            self.label(p, station_reading(stop), x, 102., 12., 124., WHITE, 500);
        }
        if next.is_some() {
            p.save();
            p.translate(384. + side * 184., 56.);
            p.scale(side, 1.);
            p.set_fill_style(hex(0xe3a92e));
            p.fill_path(&Outline::svg("M-8 -10L9 0L-8 10Z"));
            p.restore();
        }
    }
    fn rail_header(&self, p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
        // The names are printed straight onto the door head (4853, 4957, 5293, 7425).
        // A red pilot lamp sits under the station and an arrow beyond the next stop.
        let north = self.north_rail;
        let (centre, lead) = if north { (384., -side) } else { (361., 1.) };
        if north {
            if !plain_lintel(&self.line.code, &self.s.code) {
                p.set_fill_style(hex(0xc23531));
                p.begin_path();
                p.round_rect(centre - 46., 113., 92., 11., 5.);
                p.fill();
            }
        } else {
            p.set_fill_style(if self.oksu_rail { hex(0xb7dacb) } else { hex(0xe9e9e7) });
            p.fill_rect(0., 0., 768., 128.);
            p.set_fill_style(self.color);
            p.fill_rect(0., 116., 768., 12.);
        }
        let caption = |p: &Pen, stop: &Stop, x: f64, large: bool| {
            let hue = if same(stop, prev) { hex(if north { 0x868b8b } else { 0x747878 }) } else { INK };
            let digits = if self.line.code == "Kd" { INK } else { WHITE };
            self.badge(p, x + lead * (if large { 92. } else { 70. }), 49., if large { 24. } else { 18. }, &stop.code, self.color, digits);
            self.label(p, &short_name(stop), x, 49., if large { 45. } else { 32. }, if large { 114. } else { 88. }, hue, 700);
            self.label(p, english(stop), x, 79., 17., 153., hue, 500);
            self.label(p, word(station_reading(stop)), x, 98., 14., 146., hue, 500);
        };
        caption(p, &self.s, centre, true);
        if let Some(prev) = prev {
            caption(p, prev, centre - 230. * side, false);
        }
        if let Some(next) = next {
            caption(p, next, centre + 230. * side, false);
            // Older heads end in a yellow triangle (#4829, #4827, #2774, #3800, #983, #5063).
            let old = matches!((&*self.line.code, &*self.s.code), ("K4", "440" | "443"))
                || self.line.code.starts_with("K1") && matches!(&*self.s.code, "120" | "143" | "146" | "148" | "151" | "152" | "P147" | "P149");
            if north && !old {
                return self.horizontal(p, centre + 314. * side, 49., side, 34., INK);
            }
            p.save();
            p.translate(if north { centre + 314. * side } else { 384. + side * 344. }, if north { 49. } else { 54. });
            p.scale(side, 1.);
            p.set_fill_style(hex(0xe3b324));
            p.fill_path(&Outline::svg("M-15 -13L14 0L-15 13Z"));
            p.restore();
        }
    }
    /// Shinbundang and GTX-A print the names straight onto the pale door head,
    /// with an arrow to the next stop and a red lamp in the middle.
    fn printed_header(&self, p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
        let gtx = self.line.code.starts_with("Ko");
        p.set_fill_style(hex(if gtx { 0xdddcd8 } else { 0xeceeed }));
        p.fill_rect(0., 0., 768., 128.);
        let caption = |stop: &Stop, x: f64, main: bool, c: Ink| {
            let pick = |large: f64, small: f64| if main { large } else { small };
            let long = js::length(&stop.name) > 4;
            if gtx {
                self.badge(p, x - pick(62., 54.) - if long { 16. } else { 0. }, pick(40., 44.), pick(22., 15.), &stop.code, self.color, WHITE);
            } else {
                self.label(p, &stop.code, x - if long { pick(104., 72.) } else { pick(66., 46.) }, pick(26., 34.), pick(14., 11.), 40., c, 500);
            }
            let at = x + if gtx { pick(22., 14.) } else { 0. };
            let name = if js::length(&stop.name) == 2 && !gtx { spread(&stop.name, " ") } else { stop.name.to_string() };
            self.label(p, &name, at, pick(38., 44.), pick(42., 25.), pick(178., 118.), c, 700);
            self.label(p, english(stop), at, pick(72., 68.), pick(17., 13.), pick(170., 128.), c, 500);
            self.label(p, station_reading(stop), at, pick(92., 85.), pick(13., 10.), pick(160., 120.), c, 500);
        };
        caption(&self.s, 384., true, INK);
        if let Some(prev) = prev {
            caption(prev, 384. - side * 238., false, hex(0x74787b));
        }
        if let Some(next) = next {
            caption(next, 384. + side * 238., false, if gtx { INK } else { hex(0x2f5fae) });
            self.horizontal(p, 384. + side * 132., 46., side, 30., if gtx { INK } else { hex(0xc8313a) });
        } else if !crate::material::WEB_LOOK && !gtx && prev.is_some() {
            // The arrow stays at the last stop of the Shinbundang Line (47024).
            self.horizontal(p, 384. + side * 132., 46., side, 30., hex(0xc8313a));
        }
        p.set_fill_style(hex(if gtx { 0xc22a35 } else { 0xe0512f }));
        p.begin_path();
        p.round_rect(384. - 44., 109., 88., 11., 5.);
        p.fill();
    }
    /// Incheon Line 2 (#7992), and Incheon Line 1 and the Seohae Line below
    /// ground: three stations on a pale sheet stuck to the cover over the
    /// doors. Hoods of 1999 carry the station numbers (#589, #1973), those of
    /// 2009 an orange pointer (#2173), and the sheets renewed in 2025 thin
    /// arrows (#975, #977, #980).
    /// Printed straight on the head, without a ground (#955, #513, #7102, #29140,
    /// #18810, #20178, #128, #1974).
    fn incheon_header(&self, p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
        let n = if self.line.code == "Ki" { 0 } else { self.s.code.get(1..).and_then(|n| n.parse::<u32>().ok()).unwrap_or(0) };
        let bare = n > 132 || n != 0 && (n < 110 || n == 120);
        let head = super::stations::ki_south::head(&self.line.code, &self.s.code, side, next);
        let grey = hex(0x868c90);
        if let Some(tone) = super::stations::ki_south::stripe(&self.line.code, &self.s.code) {
            p.set_fill_style(hex(tone));
            p.fill_rect(0., 117., 768., 11.);
        }
        let caption = |stop: &Stop, x: f64, size: f64, c: Ink, main: bool| {
            let length = js::length(&stop.name) as f64;
            let pick = |large: f64, small: f64| if main { large } else { small };
            let wide = pick(170., 112.);
            let at = x + if bare { 0. } else { head.turn * pick(26., 15.) };
            if !bare {
                let half = if length > 4. { wide / 2. } else { length * size * 0.5 };
                self.badge(p, at - head.turn * (half + pick(34., 22.)), pick(50., 54.), pick(27., 15.), &stop.code, self.color, WHITE);
            }
            self.label(p, &stop.name, at, pick(42., 48.), size, wide, c, 700);
            self.label(p, english(stop), at, pick(75., 73.), pick(16., 12.), wide, c, 500);
            if bare || super::stations::ki_south::three_rows(&self.line.code) {
                self.label(p, station_reading(stop), at, pick(96., 89.), pick(13., 10.), wide, c, 500);
            }
        };
        caption(&self.s, 384., 40., INK, true);
        if head.bar {
            p.set_fill_style(hex(0xcf3339));
            p.fill_rect(384. + head.turn * 26. - 62., 106., 124., 8.);
        }
        if n > 200 {
            let length = js::length(&self.s.name) as f64;
            self.label(p, &self.s.code, 384. - if length > 4. { 104. } else { length * 20. + 22. }, 24., 15., 40., self.color, 500);
        }
        if let Some(prev) = prev {
            caption(prev, 384. - side * 250., 24., grey, false);
        }
        let Some(next) = next else { return };
        caption(next, 384. + side * 250., if n > 200 { 36. } else { 27. }, if n > 132 { INK } else { hex(0x3d4448) }, false);
        if n > 132 {
            p.save();
            p.translate(384. + side * 152., 48.);
            p.scale(side, 1.);
            p.set_fill_style(hex(0xe5982c));
            p.fill_path(&Outline::svg("M-9 -9L10 0L-9 9Z"));
            p.restore();
        } else if bare {
            self.horizontal(p, 384. + side * 142., 54., side, 34., INK);
            if prev.is_some() {
                self.horizontal(p, 384. - side * 146., 56., side, 26., grey);
            }
        } else {
            self.horizontal(p, 384. + side * head.arrow, 54., side, 30., INK);
        }
    }
    /// Printed on the pale head itself, round a small display over the door: the last
    /// stop in grey, this one and the next, to the right whichever way the train runs
    /// (5636, 5466, 6959, 6965, 23988). At Sillim they run to the left on both sides
    /// (5045, 6929). The picture on the display is an estimate.
    fn sillim_header(&self, p: &Pen, prev: Option<&Stop>, next: Option<&Stop>) {
        let island = self.s.code == "S408";
        p.set_fill_style(hex(0xf0f1ee));
        p.fill_rect(0., 0., 1152., 128.);
        p.set_fill_style(hex(0x15181c));
        p.fill_rect(481., 10., 190., 107.);
        p.set_fill_style(hex(0x3f8fd0));
        p.fill_rect(486., 15., 50., 22.);
        p.set_fill_style(hex(0xdfe6ee));
        p.fill_rect(486., 39., 50., 56.);
        let at = |stop: &Stop| self.line.stops.iter().position(|s| s.code == stop.code);
        let end = match (at(&self.s), next.and_then(at)) {
            (Some(i), Some(j)) if j > i => self.line.stops.last(),
            (Some(_), Some(_)) => self.line.stops.first(),
            _ => None,
        };
        if let Some(end) = end {
            self.label(p, &format!("{} 방면", end.name), 603., 48., 25., 126., YELLOW, 700);
            self.label(p, &format!("For {}", english(end)), 603., 82., 16., 126., WHITE, 500);
        }
        let (navy, faded) = (hex(0x2c3a80), hex(0xa9acad));
        // Badge and names from `x` on, or up to it. Gives the other edge. What is in brackets
        // is smaller (6974, 5047).
        let place = |stop: &Stop, x: f64, back: bool, size: f64, ink: Ink, tint: Ink| {
            let full = super::stations::kx_sillim::full_name(stop);
            let (name, more) = full.split_at(full.find('(').unwrap_or(full.len()));
            let main = name.chars().count() as f64 * size * 0.96;
            let rest = more.chars().count() as f64 * size * 0.36;
            let wide = js::max(main + rest, js::min(170., js::length(english(stop)) as f64 * size * 0.26));
            let r = size * 0.42;
            let whole = 2. * r + 8. + wide;
            let left = if back { x - whole } else { x };
            self.badge(p, left + r, 48., r, &stop.code, tint, WHITE);
            let from = left + 2. * r + 8.;
            let start = from + (wide - main - rest) / 2.;
            self.label(p, name, start + main / 2., 46., size, main, ink, 700);
            if !more.is_empty() {
                self.label(p, more, start + main + rest / 2., 50., size * 0.55, rest, ink, 600);
            }
            let mid = from + wide / 2.;
            self.label(p, english(stop), mid, 46. + size * 0.82, size * 0.5, wide, ink, 500);
            self.label(p, readings(&stop.name).unwrap_or_default(), mid, 46. + size * 1.35, size * 0.36, wide, ink, 500);
            if back { left } else { left + whole }
        };
        let way = if island { -1. } else { 1. };
        let wedge = |x: f64, ink: Ink| {
            p.set_fill_style(ink);
            p.begin_path();
            p.move_to(x - 6. * way, 46.);
            p.line_to(x + 7. * way, 56.);
            p.line_to(x - 6. * way, 66.);
            p.fill();
        };
        // This station and the next lie on one side of the display, the last on the other.
        let (near, far) = if island { (469., 683.) } else { (683., 469.) };
        let edge = place(&self.s, near, island, 36., INK, navy);
        if let Some(next) = next {
            wedge(edge + way * 15., navy);
            place(next, edge + way * 30., island, 23., INK, navy);
        }
        if let Some(prev) = prev {
            wedge(far - way * 8., faded);
            place(prev, far - way * 26., !island, 23., faded, hex(0x8f98b4));
        }
    }
    pub fn header(&self, p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
        if matches!(&*self.line.code, "Ka" | "Ki") && !self.outside || self.line.code == "Kb" || super::stations::ki_south::stripe(&self.line.code, &self.s.code).is_some() {
            return self.incheon_header(p, side, prev, next);
        }
        if self.everline.is_some() {
            return self.everline_header(p, side, prev, next);
        }
        if self.gold {
            return self.gold_header(p, side, prev, next);
        }
        if self.line.code == "Kg" || self.line.code.starts_with("Ko") {
            return self.printed_header(p, side, prev, next);
        }
        if self.line.code == "Kn" && !WEB_LOOK {
            return self.sillim_header(p, prev, next);
        }
        if self.maglev {
            p.set_fill_style(hex(0xb9bfc4));
            p.fill_rect(0., 0., 768., 128.);
            p.set_fill_style(hex(0xd2d6d9));
            for y in js::upto(4., 128., 12.) {
                p.fill_rect(0., y, 768., 5.);
            }
            p.set_fill_style(hex(0x3da5d6));
            p.fill_rect(60., 22., 648., 84.);
            self.label(p, &self.s.name, 330., 51., 38., 210., WHITE, 700);
            self.label(p, english(&self.s), 330., 84., 17., 210., WHITE, 500);
            let Some(to) = next.or(prev) else { return };
            self.label(p, &to.name, 384. + side * 165., 52., 27., 140., WHITE, 700);
            self.label(p, english(to), 384. + side * 165., 82., 14., 150., WHITE, 500);
            self.horizontal(p, 384. + side * 286., 64., if next.is_some() { side } else { -side }, 42., WHITE);
            return;
        }
        if self.uline {
            return self.uline_header(p, side, prev, next);
        }
        // Sinnae prints its own name alone, in white on the dark door head.
        if self.line.code == "K6" && self.s.code == "648" {
            p.set_fill_style(hex(0x4b504c));
            p.fill_rect(0., 0., 768., 128.);
            self.badge(p, 232., 64., 34., &self.s.code, self.color, WHITE);
            self.label(p, &self.s.name, 346., 64., 66., 150., WHITE, 700);
            self.label(p, &self.s.en, 508., 44., 34., 150., WHITE, 500);
            self.label(p, super::sign_readings::reading(&self.s.name), 508., 88., 27., 150., WHITE, 500);
            return;
        }
        if self.line.code == "Kl" {
            return self.ui_header(p, side, prev, next);
        }
        // Directional door lintels include the adjacent station numbers.
        // Keep the fare gates and exit arrows on the suspended signs.
        if self.hongik_rail {
            p.set_fill_style(hex(0x74716f));
            p.fill_rect(0., 0., 768., 128.);
            p.set_fill_style(hex(0x43a5a1));
            p.fill_rect(0., 116., 768., 12.);
            self.badge(p, 282., 50., 22., &self.s.code, hex(0x43a5a1), WHITE);
            self.label(p, &self.s.name, 402., 39., 44., 173., WHITE, 700);
            self.label(p, english(&self.s), 402., 81., 21., 178., WHITE, 500);
            for (station, o) in [(prev, -side), (next, side)] {
                let Some(station) = station else {
                    continue;
                };
                let x = 384. + o * 246.;
                let hue = if same(station, next) { WHITE } else { hex(0xa5a29f) };
                self.badge(p, x - 55., 55., 15., &station.code, hex(0x43a5a1), WHITE);
                self.label(p, &station.name, x + 9., 41., 28., 96., hue, 700);
                self.label(p, english(station), x + 9., 75., 17., 103., hue, 500);
            }
            if next.is_some() {
                self.horizontal(p, 384. + side * 351., 55., side, 33., YELLOW);
            }
            return;
        }
        if self.arex {
            // Commons: 20250702 공항철도 계양역 스크린도어 and AREX-A11
            // 20181120-175300. The terminal boards put the two names on
            // either side of a single arrow. No unused third panel.
            let terminal = self.s.code == "A11";
            let blue = if self.airport { hex(0x1257ae) } else { hex(0x50a9d3) };
            // Below ground the names stand on the grey head itself, in white between
            // two dark neighbours (#3622, #6152, #5475, #4167).
            if self.outside {
                p.set_fill_style(hex(0x7c8997));
                p.fill_rect(0., 0., 768., 128.);
                p.set_fill_style(hex(0x57badf));
                p.fill_rect(0., 114., 768., 14.);
            }
            let caption = |p: &Pen, station: &Stop, x: f64, main: bool| {
                let t = if station.code == "A10" {
                    Some("1")
                } else if station.code == "A11" {
                    Some("2")
                } else {
                    None
                };
                let ko = t.map_or_else(|| station.name.clone(), |t| format!("인천공항 {t}터미널"));
                let ko = ko.as_str();
                let en = t.map_or_else(|| english(station).to_owned(), |t| format!("Incheon Int'l Airport Terminal {t}"));
                let en = en.as_str();
                let sub = t.map_or_else(
                    || station_reading(station).to_owned(),
                    |t| format!("仁川国際空港 {t}ターミナル   仁川国际机场 {t}号航站楼"),
                );
                let sub = sub.as_str();
                let c = if main { WHITE } else { hex(0x141c25) };
                if terminal {
                    let right = x > 384.;
                    self.badge(p, x + (if right { 137. } else { -137. }), 62., 31., &station.code, blue, WHITE);
                    self.label(p, ko, x + (if right { -37. } else { 37. }), 36., 34., 242., c, 700);
                    self.label(p, en, x + (if right { -37. } else { 37. }), 72., 22., 242., c, 500);
                    self.label(p, sub, x + (if right { -37. } else { 37. }), 98., 13., 242., c, 500);
                } else if self.airport {
                    let w = if main { 163. } else { 146. };
                    self.badge(p, x - (if main { 95. } else { 91. }), 59., if main { 24. } else { 20. }, &station.code, blue, WHITE);
                    self.label(p, ko, x + 22., 34., if main { 28. } else { 23. }, w, c, 700);
                    self.label(p, en, x + 22., 66., 17., w, c, 500);
                    self.label(p, sub, x + 22., 90., 12., w, c, 500);
                } else if main && js::length(ko) > 3 {
                    self.badge(p, x - 102., 60., 25., &station.code, blue, WHITE);
                    self.label(p, ko, x + 15., 30., 30., 169., c, 700);
                    self.label(p, en, x + 15., 65., 19., 171., c, 500);
                    self.label(p, word(sub), x + 15., 90., 15., 168., c, 500);
                } else {
                    self.badge(p, x - (if main { 102. } else { 80. }), 60., if main { 25. } else { 20. }, &station.code, blue, WHITE);
                    self.label(
                        p,
                        ko,
                        x - (if main { 24. } else { 0. }),
                        if main { 60. } else { 46. },
                        if main { 36. } else { 27. },
                        if main { 87. } else { 113. },
                        c,
                        700,
                    );
                    if main {
                        self.label(p, en, x + 66., 47., 18., 86., c, 700);
                        self.label(p, word(sub), x + 66., 73., 16., 85., c, 700);
                    } else {
                        self.label(p, en, x, 76., 15., 116., c, 500);
                    }
                }
            };
            let to = if next.is_some() { side } else { -side };
            if terminal {
                caption(p, &self.s, 384. - to * 195., true);
                let destination = next.or(prev);
                if let Some(destination) = destination {
                    caption(p, destination, 384. + to * 195., false);
                }
                self.horizontal(p, 384., 63., to, 44., INK);
            } else {
                caption(p, &self.s, 384., true);
                let gap = if self.airport { 258. } else { 241. };
                if let Some(prev) = prev {
                    caption(p, prev, 384. - side * gap, false);
                }
                if let Some(next) = next {
                    caption(p, next, 384. + side * gap, false);
                }
                if next.is_some() {
                    self.horizontal(p, 384. + side * (if self.airport { 131. } else { 359. }), 59., side, 25., INK);
                }
            }
            return;
        }
        // The two Guro branches have different lintels (Commons,
        // Korail-141-Guro-station-sign-20191023-175124 and -175142).
        // Suwon and Geumjeong use left badges on their light grey fascias.
        if self.north_rail {
            return self.rail_header(p, side, prev, next);
        }
        if self.gangnam || self.kwangwoon || self.namwirye || self.suwon || self.geumjeong || self.guro_station {
            let right_badge =
                self.kwangwoon || (self.guro_station && prev.is_none_or(|s| s.code != "P142") && next.is_none_or(|s| s.code != "P142"));
            let blue = self.line.code == "Kh";
            let digits = if self.suwon && !blue { INK } else { WHITE };
            let stripe = if self.suwon {
                hex(if blue { 0x2c62b4 } else { 0xe6a62d })
            } else if self.geumjeong {
                hex(0x52abc8)
            } else {
                self.color
            };
            p.set_fill_style(if self.gangnam { hex(0xf2f3f1) } else { hex(0xe7e8e3) });
            p.fill_rect(0., 0., 768., 128.);
            if !self.namwirye {
                p.set_fill_style(stripe);
                p.fill_rect(0., 116., 768., 12.);
            }
            self.badge(p, if right_badge { 481. } else { 290. }, 43., 25., &self.s.code, stripe, digits);
            let middle = if right_badge { 371. } else { 408. };
            self.label(p, &self.s.name, middle, 33., 46., 146., INK, 700);
            self.label(p, if self.kwangwoon { "Kwangwoon Univ." } else { english(&self.s) }, middle, 72., 21., 170., INK, 700);
            self.label(p, self.extra, middle, 96., 16., 175., INK, 500);
            for (station, o) in [(prev, -side), (next, side)] {
                let Some(station) = station else {
                    continue;
                };
                let x = 384. + o * 249.;
                let hue = if same(station, next) { INK } else { hex(0x61656b) };
                self.badge(
                    p,
                    x + (if right_badge { 63. } else { -63. }),
                    53.,
                    18.,
                    &station.code,
                    stripe,
                    digits,
                );
                self.label(p, &station.name, x, 48., 30., 86., hue, 700);
                self.label(p, english(station), x, 76., 17., 126., hue, 600);
                self.label(p, readings(&station.name).unwrap_or_default(), x, 96., 13., 134., hue, 500);
            }
            if next.is_some() {
                p.save();
                p.translate(384. + side * 355., 53.);
                p.scale(side, 1.);
                p.set_fill_style(if self.geumjeong { hex(0xdca339) } else { INK });
                p.fill_path(&Outline::svg(if self.geumjeong {
                    "M-15 -13L14 0L-15 13Z"
                } else {
                    "M-17 -3H6L-5 -15H4L19 0L4 15H-5L6 3H-17Z"
                }));
                p.restore();
            }
            return;
        }
        if self.city_doors {
            return self.metro_header(p, side, prev, next);
        }
        if self.directional {
            return self.rail_header(p, side, prev, next);
        }
        p.set_fill_style(if self.rail { hex(0xe7e8e3) } else { INK });
        p.fill_rect(0., 0., 768., 128.);
        if self.rail {
            p.set_fill_style(BLUE);
            p.fill_rect(0., 118., 768., 10.);
        }
        self.badge(p, 84., 64., 53., &self.s.code, self.color, WHITE);
        self.label(p, &self.s.name, 301., 66., 73., 278., if self.rail { INK } else { WHITE }, 700);
        self.label(p, english(&self.s), 596., 64., 45., 270., if self.rail { INK } else { WHITE }, 500);
    }
}
// Original square poster artwork for the paired wall frames. The route
// diagram has its own wide frame on the platform side of the columns.
pub fn poster(p: &Pen, id: usize) {
    let c = |p: &Pen, x: f64, y: f64, r: f64, color: Ink| {
        p.set_fill_style(color);
        p.begin_path();
        p.arc(x, y, r, 0., js::PI * 2.);
        p.fill();
    };
    let copy = |p: &Pen, t: &str, x: f64, y: f64, size: f64, col: Ink, w: f64| {
        p.set_font(Font::new(station_font(false, t), 800, size));
        p.set_text_align(Align::Center);
        p.set_text_baseline(Baseline::Middle);
        p.set_fill_style(col);
        p.fill_text(t, x, y, w);
    };
    let fill = |p: &Pen, x: f64, y: f64, w: f64, h: f64, col: Ink| {
        p.set_fill_style(col);
        p.fill_rect(x, y, w, h);
    };
    if id == 0 || id == 2 {
        let sea = id == 0;
        let mut g = Gradient::linear(0., 0., 0., 346.);
        g.add_color_stop(0., if sea { hex(0x90e1e7) } else { hex(0xffd4e3) });
        g.add_color_stop(1., if sea { hex(0xfff5c3) } else { hex(0xffbb76) });
        p.set_fill_style(g);
        p.fill_rect(0., 0., 512., 512.);
        c(p, 354., 265., 67., hex(0xfff4d0));
        copy(p, if sea { "바다로 가는 전철" } else { "이번 주말엔" }, 256., 63., 46., INK, 459.);
        copy(p, if sea { "오이도" } else { "한강 산책" }, 256., 154., 96., if sea { hex(0x084074) } else { hex(0x962a56) }, 459.);
        for i in (0..3).map(f64::from) {
            let y = 296. + i * 27.;
            p.set_fill_style(if sea {
                [hex(0x4abfc5), hex(0x028da6), hex(0x086992)][i as usize]
            } else {
                [hex(0xbb7087), hex(0x81446a), hex(0x492e54)][i as usize]
            });
            p.begin_path();
            p.move_to(0., 512.);
            let mut x = 0.;
            while x <= 512. {
                p.line_to(x, y + js::sin(x * 0.016 + i * 4.) * 18. + js::cos(x * 0.026 + i) * 12.);
                x += 4.;
            }
            p.line_to(512., 512.);
            p.fill();
        }
        if sea {
            fill(p, 120., 236., 6., 103., WHITE);
            p.set_fill_style(WHITE);
            p.fill_path(&Outline::svg("M132 233L182 323H132Z M111 257V321H82Z M70 332H201L177 352H88Z"));
        } else {
            fill(p, 367., 230., 8., 63., INK);
            fill(p, 370., 192., 2., 57., INK);
            fill(p, 360., 231., 23., 14., INK);
            fill(p, 0., 310., 512., 10., INK);
            for i in (0..6).map(f64::from) {
                fill(p, 32. + 91. * i, 319., 16., 41., INK);
            }
        }
        copy(p, if sea { "4호선 · 수인분당선" } else { "여의나루역에서 만나요" }, 256., 410., 36., WHITE, 459.);
        copy(p, "수 도 권   전 철   여 행", 256., 465., 22., WHITE, 459.);
    } else {
        let safety = id == 1;
        let bg = if safety { hex(0xffc637) } else { hex(0x21386c) };
        let fg = if safety { INK } else { WHITE };
        fill(p, 0., 0., 512., 512., bg);
        for i in (0..14).map(f64::from) {
            fill(p, i * 39., 0., 22., 16., fg);
        }
        copy(p, if safety { "출입문이 닫힐 때" } else { "책 한 권으로" }, 256., 83., 46., fg, 459.);
        copy(p, if safety { "잠깐!" } else { "떠나는 여행" }, 256., 168., 84., fg, 459.);
        if safety {
            for x in [149., 268.] {
                fill(p, x, 228., 95., 153., WHITE);
                fill(p, x + 14., 241., 67., 72., hex(0x3e5a6c));
            }
            c(p, 256., 326., 62., hex(0xde3c29));
            copy(p, "!", 256., 331., 99., WHITE, 459.);
        } else {
            c(p, 256., 305., 105., hex(0x407ab1));
            p.set_fill_style(WHITE);
            p.fill_path(&Outline::svg("M118 246Q199 239 251 273V386Q200 353 118 359Z M394 246Q313 239 261 273V386Q312 353 394 359Z"));
            fill(p, 340., 246., 18., 47., hex(0xe05846));
        }
        copy(p, if safety { "다음 열차를 이용해 주세요" } else { "우리 동네 도서관" }, 256., 458., 35., fg, 459.);
    }
}
