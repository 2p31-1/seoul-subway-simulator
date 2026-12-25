//! What the train announces (src/seoul/announcement-scripts.ts).
//!
//! In-game abridgements. Order and line exceptions follow sections 3.2–14 of
//! https://www.namu.moe/w/안내방송/열차/대한민국/도시철도
//! Trains, exits and onward connections come from the simulated journey.
//! GTX-A follows section 6.1.1 of the page on all Korean trains. Pledges,
//! advertisements and jingles are left out. Optional remarks and alternate
//! station names are examples, not an inventory of current recordings.
use super::drive_state::DriveState;
use super::network::boardable;
use super::stock::seoul_label;
use crate::lines::Stop;
use crate::operators::{self, Operator, with_object};
use std::borrow::Cow;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Occasion {
    Close,
    Depart,
    Approach,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bulletin {
    /// Empty when there is nothing to say.
    pub ko: String,
    pub en: String,
    /// Play the transfer music first.
    pub transfer: bool,
    /// On a KORAIL train, which has its own music.
    pub korail: bool,
}

type Pair = (Cow<'static, str>, Cow<'static, str>);
const NOTHING: Pair = fixed("", "");
const fn fixed(ko: &'static str, en: &'static str) -> Pair {
    (Cow::Borrowed(ko), Cow::Borrowed(en))
}
fn pair(ko: String, en: String) -> Pair {
    (ko.into(), en.into())
}

fn with_station(name: &str) -> String {
    if name.ends_with('역') { name.into() } else { format!("{name}역") }
}
/// Expand map abbreviations before both the destination and stop scripts
/// reach an English synthesizer. Some engines spell out “Nat'l” literally.
fn english_name(name: &str) -> String {
    let name = name.replace("Int'l", "International").replace("Int’l", "International");
    let name = name.replace("Nat'l", "National").replace("Nat’l", "National");
    let name = name.replacen("Incheon Airport Terminal", "Incheon International Airport Terminal", 1);
    // Signs print "Jongno 3(sam)-ga". Say "Jongno sam-ga".
    let name = match (name.find('('), name.find(")-ga")) {
        (Some(open), Some(close)) if open < close => {
            let street = name[..open].trim_end_matches(|c: char| c.is_ascii_digit());
            format!("{street}{}{}", &name[open + 1..close], &name[close + 1..])
        }
        _ => name,
    };
    let mut out = String::with_capacity(name.len() + 8);
    let mut rest = name.as_str();
    while let Some(at) = rest.find("Univ.") {
        let after = &rest[at + 5..];
        out += &rest[..at];
        out += if after.chars().next().is_none_or(char::is_whitespace) { "University" } else { "Univ." };
        rest = after;
    }
    (out + rest).replace('·', ", ")
}
fn alias(base: &str, name: &str) -> Option<(&'static str, &'static str)> {
    Some(match (base, name) {
        ("K1", "역곡") => ("가톨릭대", "Catholic University"),
        ("K1", "부천") => ("부천대", "Bucheon University"),
        ("K1", "소사") => ("서울신대", "Seoul Theological University"),
        ("K1", "신창") => ("순천향대", "Soonchunhyang University"),
        ("K1", "쌍용") => ("나사렛대", "Korea Nazarene University"),
        ("Kf", "별내") => ("삼육대학교", "Sahmyook University"),
        ("K4", "총신대입구") => ("이수", "Isu"),
        ("K2", "성수") => ("무신사", "MUSINSA"),
        ("K5", "강동") => ("강동성심병원", "Kangdong Sacred Heart Hospital"),
        ("Kl", "북한산우이") => ("도선사입구", "Doseonsa"),
        ("Kn", "대방") => ("성애병원", "Seongae Hospital"),
        _ => return None,
    })
}

/// The journey with what every script asks about it.
struct Script<'a> {
    sim: &'a DriveState<'a>,
    key: &'a str,
    /// The line without its branch, such as `K1` of `K1S`.
    base: &'a str,
    /// Digit or letter of the line.
    line: char,
    korail: bool,
}

impl<'a> Script<'a> {
    fn new(sim: &'a DriveState<'a>) -> Self {
        let key = sim.plan.line.code.as_str();
        let base = key.get(..2).unwrap_or(key);
        let line = key.strip_prefix('K').and_then(|k| k.chars().next()).unwrap_or(' ');
        let mut script = Self { sim, key, base, line, korail: false };
        script.korail = script.is_korail();
        script
    }
    /// Prefer the scheduled operator on shared lines. The selectable 51xx
    /// vehicles are former KORAIL 5000-series units, not Seoul Metro stock.
    fn is_korail(&self) -> bool {
        if !matches!(self.line, '1' | '3' | '4') {
            return matches!(self.line, 'c' | 'd' | 'f' | 'h' | 'i');
        }
        if let Some(train) = &self.sim.plan.train
            && let Some((operator, digits)) = train.number.split_at_checked(1)
            && !digits.is_empty()
            && digits.bytes().all(|b| b.is_ascii_digit())
            && let "K" | "k" | "S" | "s" = operator
        {
            return operator.eq_ignore_ascii_case("K");
        }
        match self.sim.plan.line.train.series.as_str() {
            "" => self.line == '1',
            series => matches!(series, "311000" | "312000" | "319000" | "341000" | "5000"),
        }
    }
    fn service(&self) -> &'a str {
        self.sim.plan.train.as_ref().map_or("", |t| &t.type_)
    }
    fn express(&self) -> bool {
        let service = self.service();
        self.key == "K9X" || !service.starts_with("일반") && (service.contains("급행") || service.contains("특급"))
    }
    fn stop(&self, at: usize) -> &'a Stop {
        &self.sim.platform(at).stop
    }
    fn target(&self) -> &'a Stop {
        self.stop(self.sim.target)
    }
    fn down(&self) -> bool {
        self.sim.course.dir == 1.
    }
    /// The last stop of the train. Line 2 goes on around the circle.
    fn terminal(&self) -> bool {
        self.sim.target == self.sim.last && self.key != "K2"
    }

    /// Only name the other service before the fork, never after the merge.
    fn connection(&self) -> Option<(&'static str, &'static str)> {
        let (key, name) = (self.key, self.target().name.as_str());
        if self.terminal() {
            return None;
        }
        if self.down() {
            match (self.line, name) {
                ('1', "구로") if key == "K1" => return Some(("수원", "Suwon")),
                ('1', "구로") => return Some(("인천", "Incheon")),
                ('1', "금천구청") if key == "K1G" => return Some(("수원", "Suwon")),
                ('1', "금천구청") => return Some(("광명", "Gwangmyeong")),
                ('1', "병점") if key == "K1D" => return Some(("천안", "Cheonan")),
                ('1', "병점") => return Some(("서동탄", "Seodongtan")),
                ('5', "강동") if key == "K5M" => return Some(("하남검단산", "Hanam Geomdansan")),
                ('5', "강동") => return Some(("마천", "Macheon")),
                ('c', "가좌") if key == "KcS" => return Some(("용산", "Yongsan")),
                ('c', "가좌") => return Some(("서울역", "Seoul Station")),
                ('6', "응암") if key == "K6" => return Some(("역촌, 불광", "Yeokchon or Bulgwang")),
                _ => {}
            }
        }
        match (key, name) {
            ("K2", "성수") => Some(("신설동", "Sinseol-dong")),
            ("K2", "신도림") => Some(("까치산", "Kkachisan")),
            _ => None,
        }
    }

    /// Said before the destination at the first station.
    fn greeting(&self) -> Cow<'static, str> {
        let (before, who, after) = match self.line {
            _ if self.korail => return "고객 여러분, 안녕하십니까? ".into(),
            '1'..='8' => ("오늘도 ", Operator::City, " 이용해 주셔서 감사합니다. "),
            '9' => ("고객 여러분 안녕하십니까? 오늘도 저희 ", Operator::Nine, " 이용해 주셔서 고맙습니다. "),
            'e' => ("오늘도 ", Operator::Airport, " 이용해 주셔서 고맙습니다. "),
            'o' => return "오늘도 GTX-A를 이용해 주셔서 감사합니다. ".into(),
            'a' => ("승객 여러분, 오늘도 ", Operator::Incheon, " 이용해 주셔서 감사합니다. "),
            'b' => ("오늘도 ", Operator::Incheon, " 이용해 주셔서 감사합니다. "),
            _ => return "".into(),
        };
        format!("{before}{}{after}", with_object(operators::ko(who))).into()
    }
    /// `A, B를 경유하는 `, only of what still lies ahead.
    fn via(&self) -> String {
        let sim = self.sim;
        let names: &[&str] = match self.line {
            'm' if self.down() => return "김포한강신도시, 사우, 고촌을 경유하는 ".into(),
            'm' => return "고촌, 사우(김포시청), 김포한강신도시를 경유하는 ".into(),
            'a' => &["인천시청", "부평", "계양"],
            'b' => &["인천시청", "주안", "석남", "검암"],
            _ => return String::new(),
        };
        let at = |name: &str| sim.course.stations.iter().position(|p| p.stop.name == name);
        let mut ahead: Vec<_> = names
            .iter()
            .filter_map(|&name| Some((at(name)?, name)))
            .filter(|(at, _)| (sim.current + 1..sim.last).contains(at))
            .collect();
        ahead.sort();
        if ahead.is_empty() {
            return String::new();
        }
        let names: Vec<_> = ahead.into_iter().map(|a| a.1).collect();
        // Each of them ends in a consonant.
        format!("{}을 경유하는 ", names.join(", "))
    }
    /// `A, B역에만 정차하며, C역부터 D역까지는 모든 역에 정차합니다.` for the
    /// stops after the first, or None if the train skips none.
    fn served(&self) -> Option<String> {
        let sim = self.sim;
        let ahead: Vec<usize> = sim.calls.iter().copied().filter(|&at| at > sim.current).collect();
        // The end of the line where it stops everywhere, of three or more.
        let mut all = ahead.len().checked_sub(1)?;
        while all > 0 && ahead[all - 1] + 1 == ahead[all] {
            all -= 1;
        }
        if ahead.len() - all < 3 {
            all = ahead.len();
        }
        if all == 0 {
            return None;
        }
        let name = |at: usize| self.stop(at).name.as_str();
        let mut out = String::new();
        for &at in &ahead[..all - 1] {
            out += name(at);
            out += ", ";
        }
        out += &with_station(name(ahead[all - 1]));
        out += "에만 정차";
        out += &if all < ahead.len() {
            let (from, to) = (with_station(name(ahead[all])), with_station(name(*ahead.last()?)));
            format!("하며, {from}부터 {to}까지는 모든 역에 정차합니다.")
        } else {
            "합니다.".into()
        };
        Some(out)
    }
    /// Whether a voice can read both languages before the next message is
    /// due, about 25 s before the next stop.
    fn fits(&self, ko: &str, en: &str) -> bool {
        let at = |i: usize| self.sim.platform(i).d;
        let room = (at(self.sim.target) - at(self.sim.current)) / 15. - 25.;
        ko.chars().count() as f64 / 7. + en.chars().count() as f64 / 15. <= room
    }

    fn departure(&self, brief: bool) -> Pair {
        let sim = self.sim;
        let first = sim.current == sim.calls[0];
        let short = self.destination_of(brief, first);
        if !first || brief || short.0.is_empty() {
            return short;
        }
        let hello = self.greeting();
        if self.korail
            && self.express()
            && let Some(stops) = self.served()
        {
            let (last, next) = (self.stop(sim.last), self.target());
            let (name, dest) = (&last.name, english_name(&last.en));
            let special = if self.service().contains("특급") { "특급" } else { "급행" };
            let ko = format!(
                "{hello}우리 열차는 {name}, {name} 가는 {special} 열차로, {stops} 다음 정차할 역은 {}입니다.",
                with_station(&next.name)
            );
            let en = format!(
                "This {} train is bound for {dest}, {dest}. The train skips some stations. Please check your destination. The next stop is {}. Thank you.",
                self.express_name(),
                english_name(&next.en)
            );
            if self.fits(&ko, &en) {
                return pair(ko, en);
            }
        }
        let ko = format!("{hello}{}", short.0);
        if self.fits(&ko, &short.1) { (ko.into(), short.1) } else { short }
    }
    fn express_name(&self) -> &'static str {
        match self.line {
            _ if self.service().contains("특급") => "limited express",
            'f' => "rapid",
            _ => "express",
        }
    }
    fn destination_of(&self, brief: bool, first: bool) -> Pair {
        let (sim, korail) = (self.sim, self.korail);
        let fast = self.express();
        let last = self.stop(sim.last);
        let (name, dest) = (&last.name, english_name(&last.en));
        let next = self.target();
        if fast && korail {
            let ko = if self.service().contains("특급") { "특급" } else { "급행" };
            return pair(
                format!("우리 열차는 {name} 가는 {ko} 열차로, 다음 정차 역은 {}입니다.", with_station(&next.name)),
                format!("This {} train is bound for {dest}. The next stop is {}.", self.express_name(), english_name(&next.en)),
            );
        }
        if self.line == 'j' {
            let (ko, en) = if next.name == "회룡" && !brief {
                ("1호선 열차로 갈아타실 수 있는 ", " Customers taking the train on Line 1, please use the station transfer.")
            } else {
                ("", "")
            };
            return pair(
                format!("다음 역은 {ko}{}입니다.", with_station(&next.name)),
                format!("The next stop is {}.{en}", english_name(&next.en)),
            );
        }
        if self.line == 'k' && !brief {
            return pair(
                format!("손잡이를 꼭 잡아주시기 바랍니다. 다음 역은 {}입니다.", with_station(&next.name)),
                format!("Please hold your handle firmly while standing. The next stop is {} station.", english_name(&next.en)),
            );
        }
        // The southern part of GTX-A names the next station and its doors.
        if self.line == 'o' && !first && !brief && !northern(&next.name) {
            let left = sim.course.door_side(&sim.platform(sim.target).track) < 0.;
            let (ko, en) = if left { ("왼쪽", "left") } else { ("오른쪽", "right") };
            return pair(
                format!("다음 역은 {}, {}입니다. 내리실 문은 {ko}입니다.", next.name, with_station(&next.name)),
                format!("The next station is {}. The doors are on your {en}.", gtx_name(next)),
            );
        }
        // Trains around the circle of Line 2 say nothing.
        if !first || self.key == "K2" {
            return NOTHING;
        }
        if self.line == 'e' {
            let direct = sim.plan.line.train.code == "KeX" || self.service() == "직통";
            let (ko, en) = if direct { ("직통", "express") } else { ("일반", "all-stop") };
            return pair(format!("이 열차는 {name}행 {ko}열차입니다."), format!("This train is an {en} train bound for {dest}. Thank you."));
        }
        let repeat = !brief && (korail || matches!(self.line, '1'..='9' | 'a' | 'b' | 'm' | 'o'));
        let mut names = if repeat { format!("{name}, {name}") } else { name.to_string() };
        if self.key == "Kg" && name == "광교" && !brief {
            names += ", 경기대";
        }
        let station = if self.line == 'g' { " Station." } else { "." };
        let en = if repeat { format!("{dest}, {dest}{station}") } else { format!("{dest}{station}") };
        if self.line == '9' {
            let (grade, kind) = if fast { ("급행", "express") } else { ("일반", "all-stop") };
            return pair(
                format!("이 열차는 {names}행 {grade} 열차입니다."),
                format!("This is the {kind} train bound for {en} Thank you for using {}.", operators::en(Operator::Nine)),
            );
        }
        if self.key == "K6" && sim.course.dir < 0. && name == "응암" {
            return fixed("우리 열차는 응암순환, 응암순환 열차입니다.", "This train is bound for Eungam Loop, Eungam Loop. Thank you.");
        }
        // No English on GTX-A.
        if self.line == 'o' {
            return pair(format!("우리 열차는 {names}행 열차입니다."), String::new());
        }
        // KORAIL says “가는 열차”, the others “행 열차”.
        let ko = if korail { format!("{names} 가는 ") } else { format!("{names}행 ") };
        let aboard = if self.line == 'g' && name == "신사" { " Please get on the train." } else { "" };
        let thanks = if korail || matches!(self.line, '1'..='8' | 'a' | 'b' | 'g') { " Thank you." } else { "" };
        let our = if korail || matches!(self.line, '1'..='8') { "우리" } else { "이" };
        let bound = if matches!(self.line, 'a' | 'b' | 'l' | 'm') { "for" } else { "bound for" };
        let via = if brief { String::new() } else { self.via() };
        pair(format!("{our} 열차는 {via}{ko}열차입니다."), format!("This train is {bound} {en}{aboard}{thanks}"))
    }

    fn closing(&self, brief: bool) -> Pair {
        if self.line == 'j' {
            return fixed("안전문이 닫힙니다.", "");
        }
        if brief || self.korail {
            return fixed("출입문 닫습니다.", "");
        }
        match self.line {
            'e' => fixed("열차가 곧 출발합니다. 출입문 닫습니다.", "Train is ready to depart. The doors are closing."),
            'k' => fixed("출입문이 닫힙니다. 물러서 주시기 바랍니다.", "The doors are closing. Please stand clear."),
            'n' => fixed("열차 곧 출발합니다. 출입문 닫습니다. 출입문 닫습니다.", ""),
            'o' => fixed("출입문이 닫힙니다. 문에서 물러나 주시기 바랍니다. 출입문이 닫힙니다.", ""),
            '9' if self.sim.plan.line.train.number.parse::<f64>().is_ok_and(|n| n <= 9036.) => {
                fixed("열차 출입문 닫습니다. 출입문 닫습니다.", "The doors are closing.")
            }
            '1'..='9' | 'a' | 'b' | 'l' => fixed("출입문 닫습니다. 출입문 닫습니다.", ""),
            _ => fixed("출입문이 닫힙니다.", ""),
        }
    }

    /// Some 5–8 stations retain direction-first guidance. The converse
    /// applies to selected Line 1 and 4 recordings revised since December
    /// 2024.
    fn transfer_first(&self, name: &str) -> bool {
        match self.base {
            "K1" => matches!(name, "회기" | "청량리" | "서울역" | "부평"),
            "K4" => matches!(name, "창동" | "삼각지"),
            "K5" => !matches!(name, "까치산" | "신길" | "여의도" | "을지로4가" | "청구" | "군자" | "올림픽공원"),
            "K6" => !matches!(name, "불광" | "디지털미디어시티"),
            "K7" => !matches!(name, "온수" | "대림" | "보라매" | "이수" | "논현" | "도봉산" | "군자" | "노원"),
            "K8" => !matches!(name, "구리" | "잠실" | "석촌"),
            base => base == "Kl",
        }
    }
    fn terminal_door(&self, name: &str) -> bool {
        match self.line {
            _ if self.korail => false,
            '9' => false,
            '8' => !matches!(name, "별내" | "모란"),
            '1'..='4' => matches!(name, "신설동" | "독립문" | "약수" | "압구정" | "도곡"),
            _ => true,
        }
    }
    fn station_name(&self, stop: &Stop) -> (String, String) {
        let (name, en) = (stop.name.as_str(), english_name(&stop.en));
        let other_operator = self.line == '1' && !self.korail || self.line == '4' && self.korail;
        let alt = if other_operator { None } else { alias(self.base, name) };
        let ko = if matches!(self.line, 'j' | 'p') {
            with_station(name)
        } else if self.line == '1' && name == "서울역" {
            "서울역, 지하 서울역".into()
        } else {
            format!("{name}, {}", with_station(alt.map_or(name, |a| a.0)))
        };
        if matches!(self.line, 'k' | 'g') {
            return (ko, en + " Station");
        }
        if self.line == 'o' {
            return (ko, gtx_name(stop));
        }
        if name == "서울역" {
            return (ko, "Seoul, Seoul Station".into());
        }
        let en = match (alt, self.line) {
            (Some(alt), _) => format!("{en}, {}", alt.1),
            (None, 'j' | 'n' | 'p') => en,
            (None, _) => format!("{en}, {en}"),
        };
        (ko, en)
    }

    fn destination(&self, stop: &Stop, lead: &str, left: bool) -> (String, String) {
        let (korail, terminal, name) = (self.korail, self.terminal(), stop.name.as_str());
        let (station, english) = self.station_name(stop);
        let last = korail || matches!(self.line, '5'..='8' | 'l' | 'm') && name != "별내" || matches!(name, "동묘앞" | "양주");
        let north = self.line == 'o' && northern(name);
        // Other words where one changes or leaves.
        let change = north && (terminal || stop.transfers.as_ref().is_some_and(|t| !t.is_empty()));
        let description = if terminal && north {
            String::new()
        } else if terminal {
            let train = match self.line {
                _ if korail => "우리 열차의 ",
                '1'..='8' | 'o' => "우리 열차의 ",
                'l' => "",
                'k' if name.starts_with("전대") => "",
                _ => "이 열차의 ",
            };
            format!("{train}{}", if last { "마지막 역인 " } else { "종착역인 " })
        } else {
            lead.into()
        };
        let mut ko = format!("이번 역은 {description}{station}입니다.");
        let arriving = match self.line {
            'k' => "Now arriving at",
            'o' if !change => "This station is",
            _ => "This stop is",
        };
        let mut en = format!("{arriving} {english}.");
        if korail {
            let number = spelled(&stop.code);
            if !terminal && self.line == 'i' && suin_branch(&stop.code) {
                en = format!("This station number is {number}, {english}.");
            } else {
                en += &format!(" The station number is {number}.");
            }
        }
        if terminal && !north {
            let short = korail || self.line == '9' || !last && self.line != '4' && self.line != 'e';
            en += if short { " The last station." } else { " This is the last station." };
        }
        if self.line != 'j' && (!terminal || self.terminal_door(name)) {
            ko += if left { " 내리실 문은 왼쪽입니다." } else { " 내리실 문은 오른쪽입니다." };
            en += match self.line {
                _ if change => " The doors will open on your ",
                '9' | 'k' => " You may exit on the ",
                'a' | 'b' | 'm' => " The exit doors are on your ",
                _ => " The doors are on your ",
            };
            en += if left { "left." } else { "right." };
        }
        (ko, en)
    }

    fn approach(&self, rate: f64) -> (String, String, bool) {
        let (sim, korail) = (self.sim, self.korail);
        let stop = self.target();
        let name = stop.name.as_str();
        let terminal = self.terminal();
        let left = sim.course.door_side(&sim.platform(sim.target).track) < 0.;
        let brief = rate >= 2.;
        let branch = self.connection();
        let lines = stop.transfers.iter().flatten().map(|code| line_name(code, brief));
        let (mut services, mut english): (Vec<Cow<str>>, Vec<Cow<str>>) = lines.unzip();
        // Intercity trains at KORAIL stations, announced in a sentence of their own.
        let (mut trains, mut trains_en): (Vec<&str>, Vec<&str>) = (vec![], vec![]);
        if korail {
            if matches!(
                name,
                "서울역" | "용산" | "영등포" | "청량리" | "수원" | "광명" | "아산" | "평택지제" | "수서" | "상봉" | "행신"
            ) {
                // SRT, which ran from Suseo, became KTX on 1 September 2026.
                trains.push("KTX");
                trains_en.push("K T X");
            }
            if matches!(name, "평택" | "천안" | "온양온천" | "안양") || self.line == 'c' && name == "양평" {
                trains.push("일반열차");
                trains_en.push("other rail services");
            }
        }
        let transfer = !services.is_empty() || !trains.is_empty() || branch.is_some();
        // A grade change alone on Line 9 carries no cross-line transfer music.
        let nine = self.line == '9';
        let fast = nine && self.express();
        let airport = name == "김포공항";
        let change = nine && boardable("K9X", name) && if terminal { fast && airport } else { !airport || self.down() };
        let grade = if fast { "일반열차" } else { "급행열차" };
        if change {
            let of = if services.is_empty() { "" } else { " of Line number 9" };
            english.push(format!("the {} train{of}", if fast { "all-stop" } else { "express" }).into());
        }
        if brief {
            services.extend(trains.iter().map(|&t| Cow::from(t)));
            english.extend(trains_en.iter().map(|&t| Cow::from(t)));
            // Keep the exit even at a terminus in fast mode and fallback captions.
            let (side, exit) = if left { ("왼쪽", "left") } else { ("오른쪽", "right") };
            let (last, end) = if terminal { ("종착역, ", "Last stop, ") } else { ("", "") };
            let doors = if rate >= 4. { "" } else { "내리실 문은 " };
            let mut ko = format!("{last}{}입니다. {doors}{side}입니다.", with_station(name));
            let mut en = format!("{end}{}. Exit {exit}.", english_name(&stop.en));
            if change {
                services.insert(0, grade.into());
            }
            if let Some(branch) = branch {
                services.push(format!("{} 방면", branch.0).into());
                english.push(format!("trains for {}", branch.1).into());
            }
            if !services.is_empty() {
                ko += &format!(" {} 환승입니다.", services.join(", "));
                en += &format!(" Transfer to {}.", join_english(&english));
            }
            return (ko, en, transfer);
        }
        let route = services.join(", ");
        let early = !korail && !terminal && !route.is_empty() && self.transfer_first(name);
        let lead: Cow<str> = if early {
            format!("{route} 열차로 갈아타실 수 있는 ").into()
        } else if !korail && matches!((self.base, name), ("K2", "잠실새내") | ("K5", "여의나루") | ("K7", "자양")) {
            "한강버스를 이용하실 수 있는 ".into()
        } else {
            "".into()
        };
        let (mut ko, mut en) = self.destination(stop, &lead, left);
        // GTX-A names no transfers at a terminus.
        let north = self.line == 'o' && northern(name);
        let gtx = self.line == 'o' && terminal;
        if !route.is_empty() && !early && !gtx || change {
            let closed = ["선", "인", "철"].iter().any(|end| route.ends_with(end));
            let particle = if closed { "으로" } else { "로" };
            if korail {
                ko += &format!(" {route}{particle} 갈아타실 고객께서는 이번 역에서 내리시기 바랍니다.");
            } else if nine {
                let toward = if terminal { "개화 방면 " } else { "" };
                let local = format!("{toward}9호선 {grade}");
                ko += &if change && !route.is_empty() {
                    format!(" 계속해서 이번 역에서 {local}를 이용하실 고객과 {route}{particle} 환승하실 고객께서는 열차를 갈아타시기 바랍니다.")
                } else if change {
                    format!(" 계속해서 {local}를 이용하실 고객께서는 이번 역에서 열차를 갈아타시기 바랍니다.")
                } else {
                    format!(" {route}{particle} 환승하실 고객께서는 이번 역에서 열차를 갈아타시기 바랍니다.")
                };
            } else if north {
                ko += &format!(" {route}{particle} 갈아타실 분은 이번 역에서 하차하시기 바랍니다.");
            } else if self.line == 'o' {
                ko += &format!(" {route} 열차를 이용하실 고객께서는 이번 역에서 갈아타시기 바랍니다.");
            } else if self.line == 'e' {
                let object = if closed { "을" } else { "를" };
                ko += &format!(" {route}{object} 이용하실 고객께서는 이번 역에서 갈아타시기 바랍니다.");
            } else if self.line == '5' && name == "까치산" {
                ko += " 양천구청, 신도림 방면은 2호선 지선 열차로 갈아타시기 바랍니다.";
            } else {
                ko += &match direction(self.base, name) {
                    Some(direction) => format!(" {direction} 방면은 {route}{particle} 갈아타시기 바랍니다."),
                    None => format!(" 이번 역에서 {route}{particle} 갈아타시기 바랍니다."),
                };
            }
        }
        if let Some(first) = trains.first() {
            let fast = *first == "KTX";
            ko += &format!(" {}{}를 이용하실 고객께서는 이번 역에서 내리시기 바랍니다.", if fast { "빠르고 편안한 " } else { "" }, trains.join("와 "));
        }
        if !english.is_empty() && !gtx {
            en += &format!(" You can transfer to {}.{}", join_english(&english), if north { " Thank you." } else { "" });
        }
        if let Some(first) = trains_en.first() {
            let also = if english.is_empty() { "" } else { "also " };
            let fast = if *first == "K T X" { "the fast and convenient " } else { "" };
            let list: Vec<Cow<str>> = trains_en.iter().map(|&t| t.into()).collect();
            en += &format!(" You can {also}transfer to {fast}{}.", join_english(&list));
        }
        if let Some((toward, english)) = branch {
            if matches!(self.line, '1' | 'c' | '6') {
                let extra = match (self.key, name) {
                    ("K1", "구로") => "서동탄, 신창, ",
                    ("K1D", "병점") => "신창, ",
                    _ => "",
                };
                ko += &format!(" {extra}{toward} 방면으로 가실 고객께서는 이번 역에서 열차를 갈아타시기 바랍니다.");
            } else {
                let others = if name == "성수" { "1호선이나 우이신설선을 이용하실 고객께서는 " } else { "" };
                ko += &format!(" {others}{toward}행 열차로 갈아타시기 바랍니다.");
            }
            if name == "성수" {
                en += " Take the Line number 2 branch to Sinseol-dong for Line number 1 or the Ui–Sinseol Line.";
            } else {
                en += &format!(" You can transfer for {english}.");
            }
        }
        // A passing station has no arrival message of its own. At the preceding
        // call preview the next *scheduled* stop, even on an irregular express.
        if korail
            && !terminal
            && self.express()
            && let Some(&next) = sim.calls.iter().find(|&&at| at > sim.target)
            && next > sim.target + 1
        {
            let next = self.stop(next);
            ko += &format!(" 다음 정차역은 {}입니다.", with_station(&next.name));
            en += &format!(" The next stop is {}.", english_name(&next.en));
        }
        if self.line == 'k' || korail && self.line == '4' && name == "충무로" {
            ko += " 내리실 때 승강장과 열차 사이를 조심하십시오.";
            en += " Please watch your step.";
        }
        if terminal {
            if self.line == 'c' && name == "문산" && self.key != "KcN" {
                ko += " 임진강행 열차는 운행 시간을 확인해 주십시오.";
            }
            if self.line == 'd' && name == "고색" && self.down() {
                ko += " 인천 방면은 이번 역에서 열차를 갈아타십시오.";
                en += " Please change here for Incheon.";
            }
            let (bye, bye_en) = match self.line {
                _ if korail => ("".into(), " Thank you.".into()),
                _ if north => (
                    " 내리실 때는 두고 내리는 물건이 없는지 다시 한 번 살펴보시기 바랍니다.".into(),
                    " Please ensure you take all your belongings with you when you leave the train.".into(),
                ),
                line => farewell(line),
            };
            ko += &bye;
            en += &bye_en;
        }
        (ko, en, transfer)
    }
}

/// GTX-A between 운정중앙 and 서울역 has other scripts than south of it.
fn northern(name: &str) -> bool {
    matches!(name, "운정중앙" | "킨텍스" | "대곡" | "창릉" | "연신내" | "서울역")
}
fn gtx_name(stop: &Stop) -> String {
    let en = english_name(&stop.en);
    match en.strip_suffix(" Station") {
        Some(short) => format!("{short}, {en}"),
        None => format!("{en}, {en} station"),
    }
}

/// The closing words at a terminus. KORAIL dropped the reminder about
/// belongings. Lines without a source keep a short generic reminder.
fn farewell(line: char) -> (Cow<'static, str>, Cow<'static, str>) {
    macro_rules! with {
        ($tail:literal) => {
            concat!(" Please make sure you have all your belongings with you when you leave the train.", $tail)
        };
    }
    let (ko, en) = match line {
        '1'..='8' => (" 내리실 때에는 차 안에 두고 내리는 물건이 없는지 다시 한번 살펴보시기 바랍니다. 안녕히 가십시오. 고맙습니다.", with!(" Thank you.")),
        '9' => (
            " 내리실 때에는 차 안에 두고 내리는 물건이 없는지 다시 한 번 살펴보시기 바랍니다. 오늘도 저희 {name} 이용해 주셔서 고맙습니다. 안녕히 가십시오.",
            with!(" Thank you for using {name}."),
        ),
        'e' => (" 내리실 때는 두고 내리는 물건이 없는지 다시 한번 살펴보시기 바랍니다. 안녕히 가십시오.", " Thank you."),
        'g' => (" 내리실 때에는 잊으신 물건이 없는지 다시 한번 확인해 주시기 바랍니다. 감사합니다.", " Please remember to bring your belongings with you. Thank you."),
        'l' => (" 내리실 때에는 두고 내리는 물건이 없는지 다시 한번 확인하시기 바랍니다. 오늘도 우리 우이신설선을 이용해 주셔서 고맙습니다. 안녕히 가십시오.", ""),
        'n' => (
            " 내리실 때에는 차 안에 두고 내리는 물건이 없는지 다시 한번 살펴보시기 바랍니다. 오늘도 저희 신림선을 이용하여 주셔서 감사합니다. 안녕히 가십시오.",
            " When you get off, please check again if there is anything left behind in the car. Thank you.",
        ),
        'a' | 'b' => (" 내리실 때에는 차 안에 물건을 두고 내리지 않도록 다시 한번 살펴보시기 바랍니다. 오늘도 {name} 이용해 주셔서 감사합니다. 안녕히 가십시오.", " Thank you."),
        'm' => (" 내리실 때에는 차 안에 두고 내리는 물건이 없는지 다시 한 번 살펴보시기 바랍니다. 오늘도 {name} 이용해 주셔서 대단히 고맙습니다. 안녕히 가십시오.", " Thank you."),
        'o' => (" 내리실 때는 두고 내리는 물건이 없는지 다시 한 번 살펴보시기 바랍니다. 오늘도 GTX-A를 이용해주셔서 고맙습니다. 안녕히 가십시오.", with!(" Thank you.")),
        _ => (" 내리실 때 소지품을 확인해 주십시오. 고맙습니다.", " Please check your belongings. Thank you."),
    };
    let who = match line {
        '9' => Operator::Nine,
        'm' => Operator::Gimpo,
        _ => Operator::Incheon,
    };
    (ko.replace("{name}", &with_object(operators::ko(who))).into(), en.replace("{name}", operators::en(Operator::Nine)).into())
}

/// `S27-1` as `S 2 7 dash 1`.
fn spelled(code: &str) -> String {
    let mut out = String::with_capacity(code.len() * 2 + 8);
    for (i, part) in code.split('-').enumerate() {
        if i > 0 {
            out += " dash ";
        }
        for (j, c) in part.chars().enumerate() {
            if j > 0 {
                out.push(' ');
            }
            out.push(c);
        }
    }
    out
}
/// S17 to S27.
fn suin_branch(code: &str) -> bool {
    matches!(code.as_bytes(), [b'S', b'1', b'7'..=b'9'] | [b'S', b'2', b'0'..=b'7'])
}
fn join_english(names: &[Cow<str>]) -> String {
    match names {
        [most @ .., last] if !most.is_empty() => format!("{} or {last}", most.join(", ")),
        _ => names.concat(),
    }
}
fn line_name(code: &str, brief: bool) -> Pair {
    let label = seoul_label(code);
    let (name, en) = (label.name, label.en);
    let number = if brief { "Line " } else { "Line number " };
    if let Some(n) = en.strip_prefix("Line ") {
        return (name.into(), format!("{number}{n}").into());
    }
    if en.starts_with("Incheon ") {
        let line: String = name.chars().skip(2).collect();
        let n = en.chars().next_back().unwrap_or_default();
        return pair(format!("인천 지하철 {line}"), format!("Incheon {number}{n}"));
    }
    (name.into(), if name.ends_with('선') { format!("the {en} Line").into() } else { en.into() })
}
/// Selected direction examples only. Avoid guessing branches where the
/// announced destinations are not known or several routes are offered.
fn direction(base: &str, name: &str) -> Option<&'static str> {
    Some(match (base, name) {
        ("K1", "용산") => "문산, 왕십리, 덕소, 용문",
        ("K1", "시청") => "신촌, 성수",
        ("K1", "신도림") => "신촌, 잠실, 까치산",
        ("K2", "교대") => "대화, 구파발, 오금",
        ("K2", "사당") => "진접, 오이도",
        ("K2", "잠실") => "별내, 가락시장, 모란",
        ("K3", "교대") => "잠실, 사당, 신도림",
        ("K4", "사당") => "잠실, 신도림",
        ("K4", "금정") => "천안, 구로, 청량리",
        ("K5", "신길") => "천안, 인천, 의정부",
        ("K5", "군자") => "석남, 장암",
        ("K6", "불광") => "대화, 오금",
        ("K7", "노원") => "진접, 오이도",
        ("K7", "이수") => "진접, 오이도",
        ("K7", "온수") => "인천, 의정부",
        ("K8", "잠실") => "성수, 신도림",
        ("K8", "구리") => "문산, 용문",
        ("K8", "석촌") => "개화, 중앙보훈병원",
        ("Kn", "샛강") => "개화, 중앙보훈병원",
        ("Kn", "신림") => "잠실, 신도림",
        ("Kn", "보라매") => "석남, 장암",
        _ => return None,
    })
}

/// `rate` is the speed of the game. Announcements shorten from 2.
pub fn bulletin(occasion: Occasion, sim: &DriveState, rate: f64) -> Bulletin {
    let script = Script::new(sim);
    let korail = script.korail;
    let (ko, en) = match occasion {
        Occasion::Approach => {
            let (ko, en, transfer) = script.approach(rate);
            return Bulletin { ko, en, transfer, korail };
        }
        Occasion::Close => script.closing(rate >= 2.),
        Occasion::Depart => script.departure(rate >= 2.),
    };
    Bulletin { ko: ko.into(), en: en.into(), transfer: false, korail }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lines::{Journey, Vehicle};
    use crate::oracle::{Value, check, course};

    #[test]
    fn same_as_web() {
        check("seoul/announcement_scripts", |_, input| {
            let course = course(input);
            let said = |ask: &Value| -> Value {
                let at = |i: usize| ask[i].num() as usize;
                let calls: Vec<usize> = ask[2].nums().into_iter().map(|i| i as usize).collect();
                let text = |v: &Value| v.some().map(|v| v.text().to_owned());
                let plan = Journey {
                    service: None,
                    line: course.line.clone(),
                    start: 0,
                    dir: course.dir,
                    stop_indices: None,
                    train: text(&ask[6]).map(|type_| Vehicle {
                        type_,
                        number: text(&ask[7]).unwrap(),
                        ..Default::default()
                    }),
                };
                let sim = DriveState {
                    course: &course,
                    plan: &plan,
                    calls: &calls,
                    current: at(3),
                    target: at(4),
                    last: at(5),
                    position: 0.,
                    speed: 0.,
                    elapsed: 0.,
                    environment_start: 0.,
                    stopped: false,
                    driving: true,
                    ato: false,
                    derail_risk: 0.,
                    terminal_signal: None,
                };
                let occasion = match ask[0].text() {
                    "close" => Occasion::Close,
                    "depart" => Occasion::Depart,
                    _ => Occasion::Approach,
                };
                let mut b = bulletin(occasion, &sim, ask[1].num());
                // The records are older than the end of the name SRT.
                if matches!(course.stations[sim.target].stop.name.as_str(), "수서" | "평택지제") {
                    b.ko = b.ko.replace("KTX", "SRT");
                    b.en = b.en.replace("K T X", "S R T");
                }
                Value::List(vec![b.ko.into(), b.en.into(), b.transfer.into(), b.korail.into()])
            };
            Value::List(input["asked"].list().iter().map(said).collect())
        });
    }
}
