//! src/scene/platform-screens.ts
use super::board_sizes::{board_size, korail_board, Kind};
use super::korean_signs::station_font;
use crate::canvas::{css, hex, rgba, Align, Baseline, Font, Gradient, Ink, Pen};
use crate::course::{Course, Platform};
use crate::js;
use crate::material::WEB_LOOK;
use crate::lines::{Dir, Line, Stop};
use crate::operators::{self, Operator, Slot};
use crate::train::passenger_art::{campaign, rect};
use crate::train::saloon_profile::saloon_profile;
use crate::train::seated_load::{seat_density, seat_tier, Stock};
use std::sync::Arc;

const WHITE: Ink = hex(0xf5f7ff);
const YELLOW: Ink = hex(0xffeb58);
const DARK: Ink = hex(0x080b13);
const BLUE: Ink = hex(0x147ac6);
const LIME: Ink = hex(0xc5ef52);
const ORANGE: Ink = hex(0xff992e);
const RED: Ink = hex(0xff4d32);

/// UTC parts of a `Date`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Calendar {
    pub year: f64,
    /// 1 to 12.
    pub month: f64,
    pub day: f64,
    /// 0 is Sunday.
    pub weekday: usize,
}
impl Calendar {
    /// `new Date(ms)`.
    pub fn new(ms: f64) -> Self {
        let days = (ms / 86400000.).floor();
        // Days to a Gregorian date, with the year starting in March.
        let z = days as i64 + 719468;
        let era = z.div_euclid(146097);
        let doe = z.rem_euclid(146097);
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = yoe + era * 400 + (month <= 2) as i64;
        Self {
            year: year as f64,
            month: month as f64,
            day: day as f64,
            weekday: (days as i64 + 4).rem_euclid(7) as usize,
        }
    }
    fn letter(&self) -> &'static str {
        ["일", "월", "화", "수", "목", "금", "토"][self.weekday]
    }
}

/// `Number(text)` of plain digits.
fn number(text: &str) -> f64 {
    if text.is_empty() {
        0.
    } else {
        text.parse().unwrap_or(f64::NAN)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OtherTrain {
    pub where_: String,
    pub due: f64,
    pub express: bool,
}
#[derive(Clone, Debug)]
pub struct Following {
    pub stop: Stop,
    pub dwell: bool,
    pub marker: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Edge {
    pub name: String,
    pub time: String,
}
/// Missing text is empty and missing minutes are 0, which the web treats
/// alike.
#[derive(Clone, Debug, Default)]
pub struct BoardDisplay {
    pub page: f64,
    pub dest: String,
    pub status: String,
    pub marker: Option<f64>,
    pub now: String,
    pub type_: String,
    pub express: bool,
    pub second: String,
    pub due: String,
    pub minutes: f64,
    pub next_minutes: f64,
    pub arriving: bool,
    pub here: bool,
    pub previous: bool,
    pub next: Option<Stop>,
    pub number: String,
    pub other_train: Option<OtherTrain>,
    pub following: Option<Following>,
    pub date: Option<Calendar>,
    pub first: Option<Edge>,
    pub last: Option<Edge>,
}

// Platform equipment belongs to the station, independent of the train's
// operator. A site-specific exception wins over a corridor-level reference.
pub fn board_style(line: &str, station: &str, korail: bool, outside: bool) -> &'static str {
    if korail_board(line, korail, outside) {
        if board_size(line, station, korail, outside).kind == Kind::Single {
            return "panel";
        }
        if line.starts_with("Kc") {
            return "gyeongui";
        }
        return "rail";
    }
    if line.starts_with("K1") {
        return "cityHall";
    }
    if line.starts_with("K2") || line.starts_with("K3") || line.starts_with("K4") {
        return "metro";
    }
    if ["K5", "K6", "K7", "K8"].iter().any(|k| line.starts_with(k)) {
        return "smrt";
    }
    if line.starts_with("K9") {
        return "nine";
    }
    if line == "Ke" {
        return "arex";
    }
    if line == "Ka" {
        return "incheon";
    }
    if !WEB_LOOK && line == "Kk" {
        return "ever";
    }
    return "regional";
}
/// `text` with the rail fonts.
fn rail_text(p: &Pen, s: &str, x: f64, y: f64, size: f64, color: Ink, width: f64) {
    text_in(p, s, x, y, size, color, width, true);
}
fn text(p: &Pen, s: &str, x: f64, y: f64, size: f64, color: Ink, width: f64) {
    text_in(p, s, x, y, size, color, width, false);
}
#[allow(clippy::too_many_arguments)]
fn text_in(p: &Pen, s: &str, x: f64, y: f64, size: f64, color: Ink, width: f64, rail: bool) {
    p.set_font(Font::new(station_font(rail, s), 700, size));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_fill_style(color);
    p.fill_text(s, x, y, width);
}
// Avoid squeezing long English names such as Seoul Nat'l Univ. of Education
// onto one line in the train strip and the second-arrival column.
fn label(p: &Pen, s: &str, x: f64, y: f64, size: f64, color: Ink, width: f64) {
    let letters: Vec<u16> = s.encode_utf16().collect();
    let mid = js::length(s) as f64 / 2.;
    let mut split = 0.;
    if js::length(s) as f64 * size > width * 2.5 {
        for i in js::upto(1., js::length(s) as f64 - 1., 1.) {
            if letters[i as usize] == 32 && js::abs(i - mid) < js::abs(split - mid) {
                split = i;
            }
        }
    }
    if !js::truthy(split) {
        return text(p, s, x, y, size, color, width);
    }
    let height = js::round(size * 0.78);
    text(
        p,
        &String::from_utf16_lossy(&letters[..split as usize]),
        x,
        y - height * 0.54,
        height,
        color,
        width,
    );
    text(
        p,
        &String::from_utf16_lossy(&letters[split as usize + 1..]),
        x,
        y + height * 0.54,
        height,
        color,
        width,
    );
}
fn calendar(d: Calendar) -> String {
    let pad = |n: f64| format!("{n:02}");
    format!("{}년 {}월 {}일({}요일)", js::string(d.year), pad(d.month), pad(d.day), d.letter())
}
// Dot pitch stays fixed in the 1280×360 source texture. Leave a DARK
// substrate visible when the mip levels merge the lamps into a single line.
fn matrix(p: &Pen) {
    p.set_fill_style(rgba(14., 11., 10., 122. / 255.));
    for i in js::upto(0., 1280., 6.) {
        p.fill_rect(i, 0., 1.6, 360.);
    }
    for j in js::upto(0., 360., 6.) {
        p.fill_rect(0., j, 1280., 1.6);
    }
}
/// Hour and minute, on every other pair of pages while no train is near.
/// Korail lamps show only the time then (386 Maseok, 280 Gwanak, 282 Myeonghak,
/// 3029 Neunggok, 32689 Oksu). How often it alternates is an estimate.
fn idle_clock(d: &BoardDisplay) -> Option<(&str, &str)> {
    let idle = !d.here && !d.arriving && (d.marker.is_none() || d.minutes > 3.);
    if !idle || js::floor(d.page / 2.) % 2. == 0. {
        return None;
    }
    let (hour, minute) = d.now.split_once(':')?;
    // 32689 has "7", without a zero in front.
    Some((hour.strip_prefix('0').unwrap_or(hour), minute.get(..2)?))
}
/// "17" as "1 7".
fn wide(digits: &str) -> String {
    digits.chars().map(String::from).collect::<Vec<_>>().join(" ")
}
pub struct PlatformScreen {
    pub style: &'static str,
    /// One panel, without a second for advertising.
    single: bool,
    /// Colour of the line.
    ink: Ink,
    line: Arc<Line>,
    dir: Dir,
    st: Platform,
    stops: Vec<Stop>,
}
impl PlatformScreen {
    pub fn new(course: &Arc<Course>, st: &Platform, korail: bool) -> Self {
        Self {
            style: board_style(&course.line.code, &st.stop.code, korail, st.outside),
            single: board_size(&course.line.code, &st.stop.code, korail, st.outside).kind == Kind::Single,
            ink: css(&course.line.color),
            line: course.line.clone(),
            dir: course.dir,
            st: st.clone(),
            stops: course.stations.iter().map(|s| s.stop.clone()).collect(),
        }
    }
    /// The screen of the same station for trains the other way.
    pub fn facing(course: &Arc<Course>, st: &Platform, korail: bool) -> Self {
        let mut screen = Self::new(course, &Platform { index: course.stations.len() - 1 - st.index, ..st.clone() }, korail);
        screen.dir = -course.dir;
        screen.stops.reverse();
        screen
    }
    fn station(&self, mut index: f64) -> Option<&Stop> {
        if index < 0. && self.line.code == "K2" {
            index += self.stops.len() as f64 - 1.;
        }
        if index < 0. {
            None
        } else {
            self.stops.get(index as usize)
        }
    }
    // Train positions advance in travel order. The rightmost dot always
    // denotes the platform where the display is mounted, including on a loop.
    fn location(&self, p: &Pen, d: &BoardDisplay) {
        let Self { st, stops, style, .. } = self;
        let index = st.index as f64;
        let en = d.page % 2. == 1.;
        let count = if self.line.code == "K2" {
            js::min(4., stops.len() as f64 - 1.)
        } else {
            js::min(4., index + 1.)
        };
        // Leave room for full-width labels at both ends and the centre bezel
        // on the left-hand side of the Incheon information screen.
        let step = if count == 1. { 0. } else { 484. / (count - 1.) };
        let start = index - count + 1.;
        let at = |i: f64| 562. - (index - i) * step;
        let rail = *style == "panel";
        let bar = self.ink;
        rect(p, 8., 291., 624., 14., bar, 0.);
        for i in js::through(start, index, 1.) {
            let x = at(i);
            let s = self.station(i).unwrap();
            let here = i == index;
            let color = if here { YELLOW } else { WHITE };
            if i > start {
                text(p, "› › ›", x - step * 0.5, 297., 19., WHITE, 61.);
            }
            rect(p, x - 11., 287., 22., 22., color, 11.);
            rect(p, x - 6., 292., 12., 12., DARK, 6.);
            if rail {
                rect(p, x - 60., 313., 120., 35., hex(0xf9f9f9), 17.);
            }
            if en && !rail {
                label(p, &s.en, x, 332., 21., color, 126.);
            } else {
                text_in(
                    p,
                    if en { &s.en } else { &s.name },
                    x,
                    332.,
                    if en { 21. } else { 26. },
                    if rail { DARK } else { color },
                    if rail { 111. } else { 126. },
                    rail,
                );
            }
        }
        let train = |marker: Option<f64>| {
            let Some(marker) = marker else { return };
            if marker < start || marker > index {
                return;
            }
            let x = at(marker);
            rect(p, x - 24., 251., 48., 35., WHITE, 8.);
            rect(p, x - 20., 255., 40., 17., hex(0x30435f), 4.);
            rect(p, x - 15., 276., 7., 5., hex(0xed402f), 2.);
            rect(p, x + 8., 276., 7., 5., hex(0xed402f), 2.);
            rect(p, x - 22., 269., 44., 4., bar, 0.);
        };
        train(d.following.as_ref().map(|f| f.marker));
        train(d.marker);
    }
    // Noryangjin (v0KckTcCLvc) has three rows and a RED class indicator.
    // The Gyeongui display at Daegok (JwcSvj4leN8) has two and a car count.
    fn korail(&self, p: &Pen, d: &BoardDisplay) {
        let en = d.page % 2. == 1.;
        let tr = |english, ko| if en { english } else { ko };
        let two = self.style == "gyeongui";
        let BoardDisplay {
            dest,
            status,
            type_,
            express,
            next,
            ..
        } = d;
        let express = *express;
        let n = self.line.train.count;
        let destination = if en {
            dest.strip_prefix("For ").unwrap_or(dest)
        } else if express {
            dest.strip_suffix("행").unwrap_or(dest)
        } else {
            dest
        };
        let detail = if two && js::truthy(n) && !express {
            if en {
                format!("{} cars", js::string(n))
            } else {
                format!("{}량", js::string(n))
            }
        } else if express {
            type_.clone()
        } else {
            String::new()
        };
        rect(p, 0., 0., 1280., 360., hex(0x1d1b19), 0.);
        if let Some((hour, minute)) = idle_clock(d) {
            rail_text(p, "현재시간", 320., 105., 100., LIME, 410.);
            // The digits stand wide apart, as on 386 and 32689.
            let (hour, minute) = (wide(hour), wide(minute));
            for (words, x, size, color) in [(&*hour, 378., 176., ORANGE), ("시", 589., 96., RED), (&*minute, 797., 176., ORANGE), ("분", 1005., 96., RED)] {
                rail_text(p, words, x, if size < 100. { 258. } else { 242. }, size, color, 250.);
            }
            matrix(p);
            return;
        }
        let y = if two { 97. } else { 67. };
        rail_text(p, tr("This train", "이번열차"), 271., y, if two { 98. } else { 91. }, LIME, 455.);
        rail_text(p, ":", 524., y, 94., LIME, 56.);
        rail_text(
            p,
            destination,
            if !detail.is_empty() { 777. } else { 899. },
            y,
            if two { 104. } else { 99. },
            ORANGE,
            if !detail.is_empty() { 396. } else { 656. },
        );
        if !detail.is_empty() {
            rail_text(p, &detail, 1114., y, 90., if express { RED } else { ORANGE }, 217.);
        }
        if two {
            rail_text(
                p,
                if d.arriving && !en {
                    "열차가 잠시후 도착합니다"
                } else {
                    status
                },
                640.,
                257.,
                101.,
                if d.arriving { ORANGE } else { LIME },
                1188.,
            );
        } else if let (Some(next), true) = (next, d.here) {
            rail_text(p, tr("Next stop", "다음에 정차하는 역은"), 640., 181., 92., LIME, 1170.);
            rail_text(
                p,
                &if en {
                    next.en.clone()
                } else {
                    format!("{} 역입니다", next.name)
                },
                640.,
                295.,
                90.,
                ORANGE,
                1150.,
            );
        } else {
            rail_text(p, status, 640., 181., 91., if d.arriving { RED } else { ORANGE }, 1196.);
            rail_text(
                p,
                tr("Stand behind the line", "안전선 안쪽에 서 주십시오"),
                640.,
                293.,
                82.,
                LIME,
                1170.,
            );
        }
        matrix(p);
    }
    // Three physical labels below the lamps at Dangsan (4KSvxBgVurQ).
    // The two-service page follows Gimpo Airport (HjhOA91p3OI).
    fn nine(&self, p: &Pen, d: &BoardDisplay) {
        let st = &self.st;
        let en = d.page % 2. == 1.;
        let tr = |english, ko| if en { english } else { ko };
        let type_ = if en && !d.express { "All Stop" } else { &d.type_ };
        let n = self.line.train.count;
        let cars = if js::truthy(n) {
            if en {
                format!("{} cars", js::string(n))
            } else {
                format!("{}량", js::string(n))
            }
        } else {
            String::new()
        };
        let number = if d.number.contains(|c: char| c.is_ascii_digit()) {
            format!(" ({})", d.number)
        } else {
            String::new()
        };
        rect(p, 0., 0., 1280., 360., hex(0x151510), 0.);
        if let (Some(other), false, false) = (&d.other_train, d.arriving, d.here) {
            let type2 = if other.express {
                tr("Express", "급행")
            } else {
                tr("All Stop", "일반")
            };
            let service = |y: f64, label: &str, kind: &str, destination: &str, ink: Ink| {
                text(p, label, 347., y, 48., ink, 473.);
                text(p, kind, 928., y, 48., ink, 444.);
                text(
                    p,
                    destination.strip_prefix("For ").unwrap_or(destination),
                    640.,
                    y + 63.,
                    67.,
                    LIME,
                    1160.,
                );
            };
            service(
                36.,
                tr("This train", "이번열차"),
                type_,
                &d.dest,
                if d.express { RED } else { ORANGE },
            );
            service(
                171.,
                tr("Next train", "다음열차"),
                type2,
                &other.where_,
                if other.express { RED } else { ORANGE },
            );
        } else {
            text(
                p,
                if en {
                    "This train"
                } else if d.arriving {
                    "지금"
                } else {
                    "이번열차"
                },
                246.,
                53.,
                77.,
                LIME,
                440.,
            );
            text(p, &d.dest, 812., 53., 83., ORANGE, 688.);
            text(
                p,
                &format!("{} {}{}{}", cars, type_, tr("", "열차"), number),
                640.,
                145.,
                79.,
                if d.express { RED } else { LIME },
                1160.,
            );
            text(p, &d.status, 640., 232., 75., ORANGE, 1150.);
        }
        if let Some(marker) = d.marker.filter(|m| *m >= (st.index as f64) - 2. && *m <= (st.index as f64)) {
            let x = 1090. + (marker - (st.index as f64)) * 450.;
            rect(p, x - 52., 276., 104., 19., if d.express { RED } else { LIME }, 8.);
        }
        matrix(p);
        rect(p, 0., 300., 1280., 60., hex(0x191a1d), 0.);
        for i in js::through(-2., 0., 1.) {
            let stop = self.station((st.index as f64) + i);
            if let Some(stop) = stop {
                text(p, if en { &stop.en } else { &stop.name }, 1090. + i * 450., 333., 40., WHITE, 347.);
            }
        }
    }
    // City Hall (HLrVqSnOB0o) and Sinseol-dong (0apTCWFVgrY).
    fn city_hall(&self, p: &Pen, d: &BoardDisplay) {
        let st = &self.st;
        let en = d.page % 2. == 1.;
        let tr = |english, ko| if en { english } else { ko };
        let next = self.station((st.index as f64) + 1.);
        rect(p, 0., 0., 640., 57., hex(0xf3f5fb), 0.);
        rect(p, 148., -24., 322., 81., self.ink, 40.);
        text(p, operators::ko(Operator::City), 76., 28., 19., hex(0x144785), 128.);
        text(p, &st.stop.name, 308., 18., 22., WHITE, 248.);
        text(p, &st.stop.en, 308., 42., 17., WHITE, 245.);
        if let Some(next) = next {
            text(
                p,
                &if en {
                    format!("To {}", next.en)
                } else {
                    format!("{} 방면", next.name)
                },
                554.,
                28.,
                21.,
                hex(0x143857),
                135.,
            );
        }
        if !d.type_.is_empty() {
            rect(p, 66., 79., 91., 43., if d.express { hex(0xd43435) } else { hex(0x12accf) }, 21.);
            text(p, &d.type_, 111., 102., 26., WHITE, 81.);
        }
        let subject = !en && (d.arriving || d.status == "전역 출발");
        text(p, &d.dest, 321., 102., 48., YELLOW, 295.);
        if subject {
            text(p, "열차가", 540., 102., 41., WHITE, 136.);
        }
        let state = if en {
            &*d.status
        } else if d.arriving {
            "곧 도착합니다."
        } else if d.status == "전역 출발" {
            "전역을 출발하였습니다."
        } else {
            &*d.status
        };
        text(p, state, 316., if d.other_train.is_some() { 163. } else { 185. }, 46., WHITE, 578.);
        if let Some(other) = &d.other_train {
            rect(
                p,
                51.,
                203.,
                76.,
                34.,
                if other.express { hex(0xd43435) } else { hex(0x12accf) },
                17.,
            );
            text(
                p,
                if other.express {
                    tr("Exp.", "급행")
                } else {
                    tr("Local", "일반")
                },
                89.,
                221.,
                21.,
                WHITE,
                71.,
            );
            text(p, &other.where_, 231., 221., 31., YELLOW, 192.);
            text(
                p,
                &if en {
                    format!("{} min", js::string(other.due))
                } else {
                    format!("{}분 후 도착 예정", js::string(other.due))
                },
                461.,
                221.,
                29.,
                WHITE,
                249.,
            );
        }
    }
    // The 2025 platform sequence at Sadang (JyC70rPgBvA, 0:38–2:08)
    // alternates a paired list and a large location alert.
    fn metro(&self, p: &Pen, d: &BoardDisplay) {
        let st = &self.st;
        let en = d.page % 2. == 1.;
        let tr = |english, ko| if en { english } else { ko };
        let line = &self.line;
        let BoardDisplay {
            dest,
            second,
            status,
            now,
            due,
            type_,
            express,
            ..
        } = d;
        let marked = operators::symbol(p, Operator::City, Slot::SymbolOnDark, [25., 13., 38., 36.]);
        text(p, operators::ko(Operator::City), if marked { 122. } else { 90. }, 32., 17., WHITE, 108.);
        text(p, now, 320., 32., 32., WHITE, 135.);
        if let Some(date) = d.date {
            text(p, &calendar(date), 511., 32., 16., WHITE, 207.);
        } else {
            text(
                p,
                &format!("{} {}", st.stop.code, if en { &st.stop.en } else { &st.stop.name }),
                516.,
                32.,
                19.,
                WHITE,
                195.,
            );
        }
        let badge = *express;
        let y = if !second.is_empty() { 105. } else { 111. };
        if !type_.is_empty() && badge {
            rect(p, 28., y - 23., 94., 46., hex(0xd43435), 21.);
            text(p, type_, 75., y + 1., 27., WHITE, 85.);
        }
        // Seoul Metro's February 2026 photo of Dongdaemun History & Culture
        // Park shows two train locations and a two-line loop direction label.
        let direction = |value: &str, x: f64, y: f64, w: f64, size: f64| {
            if !en && line.code == "K2" && value.ends_with(" 방면") {
                text(
                    p,
                    &format!("{}역", value.strip_suffix(" 방면").unwrap()),
                    x,
                    y - 16.,
                    34.,
                    YELLOW,
                    w,
                );
                text(p, "방향", x, y + 19., 29., YELLOW, w);
            } else if en {
                label(p, value, x, y, size, YELLOW, w);
            } else {
                text(p, value, x, y, size, YELLOW, w);
            }
        };
        if !second.is_empty() {
            direction(dest, if badge { 220. } else { 148. }, y, if badge { 178. } else { 266. }, 43.);
            text(p, status, 464., y, 39., WHITE, 285.);
            direction(second, 148., 200., 256., 39.);
            if let Some(Following { stop, dwell, .. }) = &d.following {
                let dwell = *dwell;
                label(
                    p,
                    &if en { stop.en.clone() } else { format!("{}역", stop.name) },
                    388.,
                    200.,
                    39.,
                    WHITE,
                    191.,
                );
                text(
                    p,
                    &if en {
                        if dwell { "Arrived" } else { "Left" }
                    } else {
                        if dwell { "도착" } else { "출발" }
                    },
                    554.,
                    200.,
                    36.,
                    WHITE,
                    123.,
                );
            } else {
                text(p, due, 359., 200., 39., WHITE, 126.);
                text(p, tr("Scheduled", "도착 예정"), 522., 200., 34., WHITE, 169.);
            }
        } else {
            let heading = if !en && line.code == "K2" {
                dest.strip_suffix(" 방면").map_or(dest.clone(), |d| format!("{d}역 방향"))
            } else {
                dest.clone()
            };
            let state = if en {
                status
            } else if d.arriving {
                "열차 접근 중"
            } else if d.here {
                "당역 도착"
            } else {
                status
            };
            text(
                p,
                &heading,
                if badge { 367. } else { 316. },
                y,
                57.,
                YELLOW,
                if badge { 451. } else { 579. },
            );
            text(p, state, 316., 194., 53., WHITE, 584.);
        }
    }
    // Hanam Pungsan (8TEJ7PzVwC8) and Samsan Gymnasium
    // (mg9111g59R4, 0:04, 0:19, 0:46, 0:53). The Bucheon/Incheon section
    // retains the same screen family with a different operating logo.
    fn smrt(&self, p: &Pen, d: &BoardDisplay) {
        let en = d.page % 2. == 1.;
        let tr = |english, ko| if en { english } else { ko };
        let first_last = d
            .first
            .as_ref()
            .zip(d.last.as_ref())
            .filter(|_| d.page == 2. && !d.here && !d.arriving);
        let ict = self.line.code == "K7" && number(&self.st.stop.code) >= 751.;
        let mut glow = Gradient::linear(0., 0., 0., 226.);
        glow.add_color_stop(0., hex(0x064a9f));
        glow.add_color_stop(0.6, hex(0x03132c));
        glow.add_color_stop(1., hex(0x05080c));
        p.set_fill_style(&glow);
        p.fill_rect(0., 0., 640., 226.);
        text(p, operators::ko(if ict { Operator::Incheon } else { Operator::City }), 98., 30., 19., WHITE, 162.);
        text(p, &d.now, 558., 30., 30., WHITE, 118.);
        if let Some((first, last)) = first_last {
            text(p, "우리역 첫차, 막차", 320., 30., 23., WHITE, 252.);
            for (i, row) in [(0., first), (1., last)] {
                let y = 105. + i * 91.;
                text(p, if i != 0. { "막차" } else { "첫차" }, 94., y, 37., YELLOW, 147.);
                text(p, &row.name, 293., y, 46., WHITE, 235.);
                text(p, &row.time, 518., y, 51., hex(0x32abff), 175.);
            }
            return;
        }
        if d.previous && d.page == 6. {
            text(p, &d.dest, 237., 100., 52., YELLOW, 294.);
            text(p, "열차가", 474., 100., 43., WHITE, 157.);
            text(p, "전역을 출발하였습니다", 320., 194., 46., WHITE, 557.);
            return;
        }
        let clock = js::truthy(d.minutes) && d.page == 4.;
        if clock {
            text(p, "이번열차", 117., 102., 33., WHITE, 165.);
            text(p, &d.dest, 399., 102., 50., YELLOW, 364.);
            text(p, "지금시각", 159., 194., 38., WHITE, 209.);
            text(p, &d.now, 426., 194., 58., hex(0x32abff), 307.);
            return;
        }
        let eta = |minutes: f64, x: f64, y: f64, ink: Ink| {
            text(p, &js::string(minutes), x, y, 65., ink, 89.);
            text(p, tr("min", "분후"), x + 80., y - 14., 21., WHITE, 82.);
            text(p, tr("until arrival", "도착예정"), x + 80., y + 12., 20., WHITE, 89.);
        };
        text(p, tr("This train", "이번열차"), 102., 102., 33., WHITE, 161.);
        label(
            p,
            &d.dest,
            if js::truthy(d.minutes) { 298. } else { 394. },
            102.,
            50.,
            YELLOW,
            if js::truthy(d.minutes) { 207. } else { 382. },
        );
        if js::truthy(d.minutes) {
            eta(d.minutes, 473., 102., hex(0x29b3ef));
        }
        if !d.second.is_empty() && js::truthy(d.next_minutes) && !d.here {
            text(p, tr("Next train", "다음열차"), 102., 194., 33., WHITE, 161.);
            label(p, &d.second, 302., 194., 44., WHITE, 226.);
            eta(d.next_minutes, 473., 194., WHITE);
        } else {
            text(p, &d.status, 316., 194., 47., WHITE, 575.);
        }
    }
    // At Digital Media City (IpFz8itDdLM) the opposing directions share
    // the right display, separated by the clock. Do not invent other services.
    fn airport(&self, p: &Pen, d: &BoardDisplay) {
        let en = d.page % 2. == 1.;
        let tr = |english, ko| if en { english } else { ko };
        let out = self.dir == 1.;
        let row = &self.stops;
        let now = &d.now;
        rect(p, 0., 0., 640., 360., hex(0x050607), 0.);
        rect(p, 0., 0., 640., 68., hex(0xeafbff), 0.);
        rect(p, 261., 0., 118., 222., hex(0x0055ab), 0.);
        text(p, operators::ko(Operator::Airport), 320., 32., 28., WHITE, 102.);
        text(p, now, 320., 140., 35., WHITE, 106.);
        for side in [-1., 1.] {
            let x = 320. + side * 186.;
            let ours = out == (side == 1.);
            let end = if ours { row.last().unwrap() } else { &row[0] };
            text(
                p,
                &if en {
                    format!("To {}", end.en)
                } else {
                    format!("{} 방면", end.name)
                },
                x,
                34.,
                33.,
                hex(0x034978),
                229.,
            );
            if ours {
                text(p, &d.dest, x, 112., 36., hex(0x75e870), 228.);
                text(p, &d.status, x, 174., 30., if d.arriving { YELLOW } else { WHITE }, 227.);
            } else if let Some(other) = &d.other_train {
                text(p, &other.where_, x, 112., 34., hex(0x75e870), 231.);
                let eta = other.due;
                text(
                    p,
                    &if eta == 0. {
                        tr("Now boarding", "정차 중").to_string()
                    } else if en {
                        format!("{} min", js::string(eta))
                    } else {
                        format!("{}분 후 도착예정", js::string(eta))
                    },
                    x,
                    174.,
                    30.,
                    WHITE,
                    226.,
                );
            } else {
                text(p, "—", x, 143., 36., hex(0xb6c2c7), 218.);
            }
        }
        rect(p, 0., 222., 640., 138., WHITE, 0.);
        rect(p, 0., 267., 640., 10., hex(0x009ad5), 0.);
        for i in js::through(-2., 2., 1.) {
            let x = 320. + 122. * i;
            let at = (self.st.index as f64) + (if out { i } else { -i });
            let Some(s) = row.get(at as usize).filter(|_| at >= 0.) else {
                continue;
            };
            rect(p, x - 14., 258., 28., 28., hex(0x0866ac), 14.);
            if i != 0. {
                rect(p, x - 7., 265., 14., 14., WHITE, 7.);
                text(p, if en { &s.en } else { &s.name }, x, 319., 22., DARK, 112.);
            } else {
                rect(p, 263., 232., 114., 112., hex(0x0055ab), 55.);
                text(p, &s.name, x, 279., 22., WHITE, 98.);
                text(p, &s.en, x, 303., 16., WHITE, 98.);
            }
        }
    }
    // Gyesan (bzDLLeqS6kA): paired screens, clock column inside the
    // information display, current train in YELLOW and RED minutes below.
    fn incheon(&self, p: &Pen, d: &BoardDisplay) {
        let en = d.page % 2. == 1.;
        let tr = |english, ko| if en { english } else { ko };
        rect(p, 0., 0., 640., 360., hex(0x12141e), 0.);
        rect(p, 149., 14., 2., 220., hex(0xa8b0bd), 0.);
        rect(p, 154., 142., 469., 2., hex(0xa8b0bd), 0.);
        text(p, operators::ko(Operator::Incheon), 80., 46., 18., WHITE, 119.);
        if let Some(date) = d.date {
            text(
                p,
                &format!("{}월 {}일", js::string(date.month), js::string(date.day)),
                80.,
                111.,
                23.,
                WHITE,
                117.,
            );
            text(p, &format!("{}요일", date.letter()), 80., 144., 24., WHITE, 117.);
        }
        text(p, &d.now, 80., 199., 38., WHITE, 117.);
        text(p, tr("This train", "이번열차"), 251., 38., 24., WHITE, 156.);
        text(p, &d.dest, 386., 97., 44., YELLOW, 427.);
        if js::truthy(d.minutes) {
            text(p, tr("Arriving", "도착 예정"), 273., 195., 34., WHITE, 195.);
            text(p, &js::string(d.minutes), 455., 195., 67., hex(0xff5575), 99.);
            text(p, tr("min", "분 후"), 560., 195., 31., WHITE, 104.);
        } else {
            text(p, &d.status, 386., 195., 37., WHITE, 430.);
        }
    }
    // Bokjeong (8qo5o6WC-P8) uses a separate destination, subject
    // and departure line above the WHITE station labels.
    fn panel(&self, p: &Pen, d: &BoardDisplay) {
        let en = d.page % 2. == 1.;
        let tr = |english, ko| if en { english } else { ko };
        let green = hex(0x93fdaf);
        operators::word(p, Operator::Rail, Slot::WordOnDark, [17., 9., 150., 30.], hex(0x3ac7ee));
        rail_text(p, tr("This train", "이번열차"), 132., 77., 42., green, 201.);
        rail_text(p, ":", 266., 77., 42., green, 40.);
        rail_text(p, &d.dest, 444., 77., 46., WHITE, 283.);
        if !en && d.previous {
            rail_text(p, &d.dest, 226., 142., 46., WHITE, 277.);
            rail_text(p, "열차가", 453., 142., 43., green, 161.);
            rail_text(p, "전 역을", 130., 207., 46., ORANGE, 201.);
            rail_text(p, "출발하였습니다", 421., 207., 47., green, 344.);
        } else {
            rail_text(p, &d.status, 318., 174., 51., green, 570.);
        }
    }
    fn regional(&self, p: &Pen, d: &BoardDisplay) {
        let st = &self.st;
        let en = d.page % 2. == 1.;
        if !WEB_LOOK && self.line.code.starts_with("Ko") {
            // Blue head with the way of the trains, then the end of this one (121, 416, 7362).
            rect(p, 0., 0., 640., 360., hex(0x0c1838), 0.);
            rect(p, 0., 0., 640., 62., hex(0x1f7fd0), 0.);
            text(p, "GTX-A", 66., 35., 30., WHITE, 104.);
            text(p, &d.now, 574., 34., 30., WHITE, 112.);
            let last = d.dest.strip_suffix('행').filter(|_| !en);
            text(p, &last.map_or_else(|| d.dest.clone(), |to| format!("{to}방면안내")), 320., 34., 36., WHITE, 370.);
            if let Some(to) = last {
                text(p, "이번열차 :", 190., 122., 46., YELLOW, 240.);
                text(p, &format!("{to} 행"), 446., 122., 46., WHITE, 260.);
            } else {
                text(p, &d.dest, 320., 122., 48., WHITE, 560.);
            }
            text(p, &d.status, 320., 200., 46., WHITE, 570.);
            return;
        }
        rect(p, 0., 0., 640., 62., self.ink, 0.);
        text(p, &st.stop.code, 73., 35., 32., WHITE, 107.);
        text(p, if en { &st.stop.en } else { &st.stop.name }, 312., 34., 39., WHITE, 332.);
        text(p, &d.now, 546., 34., 32., WHITE, 130.);
        if !d.type_.is_empty() {
            rect(p, 40., 89., 104., 54., if d.express { hex(0xd43435) } else { BLUE }, 22.);
            text(p, &d.type_, 92., 117., 31., WHITE, 94.);
        }
        text(p, &d.dest, 375., 117., 58., YELLOW, 436.);
        text(p, &d.status, 318., 198., 49., WHITE, 570.);
    }
    /// Two rows of green and red dots without a picture (31347, 18833).
    fn ever(&self, p: &Pen, d: &BoardDisplay) {
        rect(p, 0., 0., 1280., 360., hex(0x17191b), 0.);
        if !d.here && !d.arriving && (d.marker.is_none() || d.minutes > 3.) {
            // Between trains (18833, 18842, 18845).
            let green = hex(0x9bd32a);
            text(p, "Trains arrive every", 640., 110., 120., green, 1160.);
            text(p, "6", 135., 255., 120., hex(0xe8324a), 100.);
            text(p, "minutes.", 410., 255., 120., green, 600.);
            return;
        }
        let en = d.page % 2. == 1.;
        text(p, if en { "This train" } else { "이번열차" }, 330., 110., 130., hex(0x9bd32a), 560.);
        // The name alone (31347).
        let dest = d.dest.strip_suffix("행").or_else(|| d.dest.strip_prefix("For ")).unwrap_or(&d.dest);
        text(p, dest, 700., 255., 130., hex(0xe8324a), 1080.);
    }
    // Line 1, Sinseol-dong (0apTCWFVgrY). The 10 → 1 panel uses the
    // game's occupied-seat model, shared with the passengers and Line 9.
    // There is no source of crowding data for a following train.
    fn load(&self, p: &Pen, d: &BoardDisplay) -> bool {
        let train = &self.line.train;
        if train.doors.is_empty() || d.now.is_empty() {
            return false;
        }
        let Some(plan) = saloon_profile(train) else { return false };
        let spec = Stock {
            code: &train.code,
            number: &train.number,
        };
        let en = d.page % 2. == 1.;
        let tr = |english, ko| if en { english } else { ko };
        let step = 562. / train.count;
        let (hour, minute) = d.now.split_once(':').unwrap_or((&d.now, ""));
        let (hour, minute) = (number(hour), number(minute));
        let stop = &self.st.stop;
        let density = seat_density(
            hour + js::or(minute, 0.) / 60.,
            &stop.name,
            stop.transfers.as_ref().map_or(0., |t| t.len() as f64),
        );
        let banks = 2. * (train.doors.len() as f64 - 1.);
        if !js::truthy(banks) {
            return false;
        }
        rect(p, 0., 0., 640., 308., hex(0x06080d), 0.);
        p.save();
        if self.st.stop.code == "126" {
            let mut glow = Gradient::linear(0., 0., 0., 308.);
            glow.add_color_stop(0., hex(0x1088ee));
            glow.add_color_stop(1., hex(0x04103b));
            p.set_fill_style(&glow);
            p.fill_rect(10., 0., 92., 308.);
            if let Some(date) = d.date {
                text(
                    p,
                    &format!("{}.{}", js::string(date.month), js::string(date.day)),
                    56.,
                    23.,
                    19.,
                    WHITE,
                    80.,
                );
            }
            text(p, &d.now, 56., 56., 27., WHITE, 84.);
            text(p, "1호선", 56., 126., 21., WHITE, 79.);
            text(p, &self.st.stop.name, 56., 165., 23., WHITE, 79.);
            text(p, &self.st.stop.en, 56., 188., 16., WHITE, 79.);
            text(p, operators::ko(Operator::City), 56., 282., 15., WHITE, 79.);
            p.translate(102., 0.);
            p.scale(538. / 640., 1.);
        }
        text(p, tr("This train", "이번 열차"), 113., 61., 33., WHITE, 159.);
        text(p, &d.dest, 304., 61., 36., YELLOW, 205.);
        text(p, tr("Occupancy", "혼잡도"), 511., 61., 33., WHITE, 184.);
        for k in js::upto(0., train.count, 1.) {
            let car = train.count - k - 1.;
            let tier = seat_tier(car, density, plan.count, banks, spec);
            let x = 39. + step * k;
            rect(
                p,
                x,
                112.,
                step - 3.,
                64.,
                [hex(0x24d0ed), hex(0x8fe57b), hex(0xff7461)][tier as usize],
                3.,
            );
            text(p, &js::string(car + 1.), x + (step - 3.) / 2., 146., 29., DARK, step - 9.);
        }
        text(
            p,
            tr("Estimated from occupied seats", "좌석 이용 현황 기준"),
            320.,
            216.,
            21.,
            WHITE,
            535.,
        );
        for i in js::upto(0., 3., 1.) {
            let x = 110. + 166. * i;
            rect(p, x, 250., 26., 24., [hex(0x24d0ed), hex(0x8fe57b), hex(0xff7461)][i as usize], 3.);
            text(
                p,
                (if en {
                    ["Light", "Normal", "Busy"]
                } else {
                    ["여유", "보통", "혼잡"]
                })[i as usize],
                x + 77.,
                264.,
                23.,
                WHITE,
                86.,
            );
        }
        p.restore();
        return true;
    }
    fn notice(&self, p: &Pen, d: &BoardDisplay) {
        let en = d.page % 2. == 1.;
        let tr = |english, ko| if en { english } else { ko };
        let load = self.style == "cityHall" && self.load(p, d);
        if !load {
            campaign(p, js::floor(d.page / 2.) + (self.st.index as f64), 640., 308.);
        }
        rect(p, 0., 308., 640., 52., hex(0xad160e), 0.);
        let loop_ = self.line.code == "K2" && !en && d.dest.ends_with(" 방면");
        let w = if loop_ { 153. } else { 94. };
        rect(p, 0., 308., w, 52., hex(0xe8edf8), 0.);
        text(
            p,
            if loop_ { &d.dest } else { tr("Notice", "알림") },
            w / 2.,
            334.,
            24.,
            hex(0xad160e),
            w - 16.,
        );
        let notice = if self.style == "metro" && (d.here || d.arriving) {
            &*d.status
        } else {
            tr("Please stand behind the yellow line", "안전선 안쪽에서 기다려 주시기 바랍니다")
        };
        text(p, notice, 320. + w / 2., 334., 24., YELLOW, 610. - w);
    }
    pub fn draw(&self, p: &Pen, d: &BoardDisplay) {
        let kind = self.style;
        p.save();
        rect(p, 0., 0., 1280., 360., DARK, 0.);
        if kind == "rail" || kind == "gyeongui" {
            self.korail(p, d);
        } else if kind == "nine" {
            self.nine(p, d);
        } else if kind == "ever" {
            self.ever(p, d);
        } else if self.single {
            // The texture atlas uses the same 1280 pixels as the twin sets.
            // The housing and visible screen are half as wide in the world.
            p.scale(2., 1.);
            match kind {
                "panel" => self.panel(p, d),
                "metro" => self.metro(p, d),
                "regional" => self.regional(p, d),
                _ => self.smrt(p, d),
            }
            self.location(p, d);
        } else {
            let swapped = kind == "arex" || kind == "incheon" || (kind == "cityHall" && self.st.stop.code == "132");
            p.save();
            if swapped {
                p.translate(640., 0.);
            }
            if kind == "arex" {
                self.airport(p, d);
            } else {
                if kind == "smrt" {
                    self.smrt(p, d);
                } else if kind == "incheon" {
                    self.incheon(p, d);
                } else if kind == "cityHall" {
                    self.city_hall(p, d);
                } else if kind == "metro" {
                    self.metro(p, d);
                } else {
                    self.regional(p, d);
                }
                self.location(p, d);
            }
            p.restore();
            if !swapped {
                p.translate(640., 0.);
            }
            self.notice(p, d);
            rect(p, if swapped { 631. } else { -9. }, 0., 18., 360., hex(0x14171b), 0.);
        }
        p.restore();
    }
}

#[cfg(test)]
mod clock_tests {
    use super::*;

    #[test]
    fn korail_lamps_show_the_time_between_trains() {
        let far = |page: f64| BoardDisplay { page, now: "07:39".into(), minutes: 9., marker: Some(2.), ..BoardDisplay::default() };
        assert_eq!(idle_clock(&far(0.)), None);
        assert_eq!(idle_clock(&far(2.)), Some(("7", "39")));
        assert_eq!(idle_clock(&BoardDisplay { minutes: 2., ..far(2.) }), None);
        assert_eq!(idle_clock(&BoardDisplay { arriving: true, ..far(2.) }), None);
        assert_eq!(idle_clock(&BoardDisplay { here: true, ..far(2.) }), None);
        assert_eq!(idle_clock(&BoardDisplay { now: String::new(), ..far(2.) }), None);
        assert_eq!(idle_clock(&BoardDisplay { marker: None, minutes: 0., now: "17:46".into(), ..far(3.) }), Some(("17", "46")));
    }
}
