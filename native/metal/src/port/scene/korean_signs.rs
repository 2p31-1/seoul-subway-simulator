//! Platform signs of the Seoul network (src/scene/koreanSigns.ts).
use super::sign_readings::readings;
use super::station_plaques::spread;
use crate::canvas::{hex, Align, Baseline, Font, Gradient, Ink, Join, Outline, Pen, Stack};
use crate::course::Platform;
use crate::identity::display_line;
use crate::js;
use crate::lines::{Line, Stop};
use std::sync::Arc;

const BLUE: Ink = hex(0x07559d);
const INK: Ink = hex(0x181f26);
const WHITE: Ink = hex(0xfcfcf8);
const YELLOW: Ink = hex(0xffd327);
// As printed on the window board (Commons: Namwirye station 821.jpg).
pub const NAMWIRYE_READING: &str = "南慰礼   ナムイレ";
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
fn station_reading(s: &Stop) -> &'static str {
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
        _ => &s.en,
    }
}
fn short_name(s: &Stop) -> String {
    if js::length(&s.name) == 2 {
        spread(&s.name, "  ")
    } else {
        s.name.clone()
    }
}
const CITY_HALL_201: &str = "市厅   シチョン";
// "Korail" and "Seoul" are the local faces preloaded by World. Prefer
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
        families!("Korail", "Korail Round Gothic", "Korail Round Gothic Bold"; "sans-serif")
    } else {
        families!("Seoul", "SeoulNamsan"; "sans-serif")
    }
}
/// The colour of a line, which its source gives as `#rrggbb`.
pub(super) fn hue(line: &Line) -> Ink {
    Ink::parse(&line.color).unwrap_or(Ink::BLACK)
}
// AREX's white train, aircraft and track pictogram on the blue disc.
// Photos: Hongik Univ. 20260829 and Terminal 2 20181120-175312.
pub fn airport_mark(p: &Pen, x: f64, y: f64, r: f64) {
    p.save();
    p.translate(x, y);
    p.scale(r / 100., r / 100.);
    p.set_fill_style(hex(0x159fda));
    p.begin_path();
    p.arc(0., 0., 100., 0., js::PI * 2.);
    p.fill();
    p.set_stroke_style(WHITE);
    p.set_line_width(7.);
    p.set_line_join(Join::Round);
    p.stroke_path(&Outline::svg(
        "M-36 20 Q-52 16 -42 -49 Q-39 -72 -21 -72 H21 Q39 -72 42 -49 Q52 16 36 20Z M-23 25L-51 72M23 25L51 72M-30 39H30M-42 58H42",
    ));
    p.set_fill_style(WHITE);
    p.fill_path(&Outline::svg(
        "M-4 -24V-51Q0 -62 4 -51V-24L31 -10V-4L4 -10V1L13 7H-13L-4 1V-10L-31 -4V-10Z M-46 2H46V22Q46 31 33 31H-33Q-46 31 -46 22Z",
    ));
    p.set_fill_style(hex(0x159fda));
    for u in [-29., 29.] {
        p.begin_path();
        p.arc(u, 15., 6., 0., js::PI * 2.);
        p.fill();
    }
    p.restore();
}
pub fn is_korail(line: &Line, code: &str, outside: bool) -> bool {
    // Seoul Metro operates the original core of Line 1, Jichuk and Sadang.
    // Seoul express trains use the separate surface platforms at 133.
    (line.code.starts_with("K1") && (!(address(code) >= 124. && address(code) <= 133.) || (code == "133" && outside)))
        || (line.code.starts_with("K3") && address(code) < 319.)
        || (line.code.starts_with("K4") && address(code) >= 435.)
        || display_line(&line.code).operator == "한국철도공사"
}
// The operator on a platform sign can differ from both the train operator
// and the line name. Incheon Transit covers Kkachiul through Seongnam.
pub struct Agency<'a> {
    pub ko: &'a str,
    pub en: &'a str,
}
pub fn sign_operator<'a>(line: &'a Line, code: &str, outside: bool) -> Agency<'a> {
    if is_korail(line, code, outside) {
        return Agency { ko: "한국철도공사", en: "KORAIL" };
    }
    if among(&line.code, "ab") || (line.code == "K7" && address(code) >= 751.) {
        return Agency { ko: "인천교통공사", en: "Incheon Transit Corporation" };
    }
    if among(&line.code, "12345678") {
        return Agency { ko: "서울교통공사", en: "Seoul Metro" };
    }
    let label = display_line(&line.code);
    Agency { ko: label.operator, en: label.operator_en }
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
    wangsimni: bool,
    arex: bool,
    airport: bool,
    hongik: bool,
    hongik_rail: bool,
    pub unseo: bool,
    geumjeong: bool,
    guro_station: bool,
    everline: Option<Ink>,
    seoul_metro: bool,
    pub directional: bool,
}
/// Violet, blue, sky, teal and green repeat along the line from Giheung.
const EVERLINE_HUES: [u32; 5] = [0x594a92, 0x3c69a8, 0x2683b3, 0x218d86, 0x3a9850];
pub fn korean_signs(line: &Arc<Line>, st: &Platform, links: &[Arc<Line>]) -> KoreanSigns {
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
    let suwon = line.code == "Kd" && s.code == "K245";
    let wangsimni = line.code == "Kd" && s.code == "K210";
    let arex = line.code == "Ke";
    let airport = arex && (s.code == "A10" || s.code == "A11");
    let hongik = arex && s.code == "A03";
    let hongik_rail = line.code == "Kc" && s.code == "K314";
    let unseo = arex && s.code == "A08";
    let geumjeong = line.code == "K4" && s.code == "443";
    let guro_station = rail && s.code == "141";
    let everline = (line.code == "Kk").then(|| hex(EVERLINE_HUES[(s.code[1..].parse::<usize>().unwrap() - 110) % 5]));
    let seoul_metro = sign_operator(line, &s.code, st.outside).ko == "서울교통공사";
    let directional = seoul_metro || kwangwoon || suwon || hongik_rail || (rail && st.outside) || airport || hongik || (arex && st.outside);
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
        wangsimni,
        arex,
        airport,
        hongik,
        hongik_rail,
        unseo,
        geumjeong,
        guro_station,
        everline,
        seoul_metro,
        directional,
    }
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
        p.save();
        p.translate(x, y);
        p.transform(1., 0., -0.21, 1., 0., 0.);
        p.set_font(Font { italic: true, ..Font::new(&["Arial"], 900, size) });
        p.set_fill_style(WHITE);
        p.set_text_align(Align::Center);
        p.fill_text("KORAIL", 0., 0., size * 4.5);
        p.restore();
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
    // Commons: 141 구로 Guro.JPG. The selected route determines whether
    // the southbound panel names Guil (142) or Gasan (P142).
    fn guro(&self, p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
        p.set_fill_style(hex(0x093f8d));
        p.fill_rect(0., 0., 1536., 320.);
        let caption = |p: &Pen, stop: &Stop, x: f64, main: bool| {
            let w = if main { 423. } else { 338. };
            let y = if main { 119. } else { 143. };
            p.set_fill_style(WHITE);
            p.fill_rect(x - w / 2., y, w, 3.);
            p.fill_rect(x + 19., y, 3., if main { 68. } else { 52. });
            self.badge(
                p,
                if main { x - 259. } else { x },
                if main { 78. } else { 46. },
                if main { 60. } else { 36. },
                &stop.code,
                hex(0x1378ab),
                WHITE,
            );
            self.label(
                p,
                if main { &self.spaced } else { &stop.name },
                x,
                if main { 68. } else { 113. },
                if main { 100. } else { 50. },
                w,
                WHITE,
                700,
            );
            if stop.code == "P142" {
                self.label(p, "Gasan Digital", x - 77., y + 15., 25., 174., WHITE, 500);
                self.label(p, "Complex", x - 77., y + 41., 25., 174., WHITE, 500);
                self.label(p, "加山디지털", x + 94., y + 15., 24., 135., WHITE, 500);
                self.label(p, "團地", x + 94., y + 41., 24., 135., WHITE, 500);
                return;
            }
            self.label(
                p,
                english(stop),
                x - w * 0.23,
                y + (if main { 38. } else { 30. }),
                if main { 58. } else { 33. },
                w * 0.51,
                WHITE,
                500,
            );
            self.label(
                p,
                readings(&stop.name).map_or("", word),
                x + w * 0.28,
                y + (if main { 38. } else { 30. }),
                if main { 58. } else { 30. },
                w * 0.41,
                WHITE,
                500,
            );
        };
        caption(p, &self.s, 768., true);
        if let Some(prev) = prev {
            caption(p, prev, 768. - side * 526., false);
        }
        if let Some(next) = next {
            caption(p, next, 768. + side * 526., false);
        }
        p.set_fill_style(YELLOW);
        p.fill_rect(67., 211., 1402., 23.);
        if next.is_some() {
            p.save();
            p.translate(768. + side * 701., 211.);
            p.scale(side, 1.);
            p.fill_path(&Outline::svg("M0 0L-58 57H-96L-39 0Z"));
            p.restore();
        }
        self.logo(p, 768., 279., 40.);
    }
    fn adjacent(&self, p: &Pen, current: Option<&Stop>, dir: f64, forward: bool) {
        let Some(current) = current else {
            return;
        };
        let x = 768. + dir * (if self.rail && !self.capsule { 563. } else { 581. });
        let hue = if self.modern || (self.rail && !self.capsule) || (self.capsule && self.metro) { WHITE } else { INK };
        if self.rail && !self.capsule {
            self.badge(p, x - dir * 148., 134., 43., &current.code, self.color, WHITE);
            self.label(p, &current.name, x, 108., 51., 187., hue, 700);
            self.label(p, english(current), x, 164., 28., 193., hue, 500);
        } else {
            let stripe = !self.nine && !self.capsule;
            self.label(p, &current.name, x, 138., 49., 215., if stripe { WHITE } else { hue }, 700);
            self.label(p, english(current), x, 188., 26., 224., if stripe { WHITE } else { hue }, 500);
        }
        if !forward {
            return;
        }
        p.save();
        p.translate(
            if self.rail && !self.capsule { 768. + dir * 711. } else { x + dir * 144. },
            if self.rail && !self.capsule { 229. } else { 159. },
        );
        p.scale(dir, 1.);
        p.set_fill_style(if self.rail && !self.capsule {
            YELLOW
        } else if self.nine {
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
        let down = !matches!(&*self.s.code, "Y110" | "Y111" | "Y124");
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
        if self.guro_station {
            return self.guro(p, side, prev, next);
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
        if self.wangsimni {
            // 20230401 수인분당선 왕십리역 역명판. Dark text on gold badges
            // and a turned-down end on the yellow blade under the next station.
            let gold = hex(0xffc328);
            p.set_fill_style(hex(0x16498c));
            p.fill_rect(0., 0., 1536., 320.);
            self.badge(p, 530., 71., 58., &self.s.code, gold, INK);
            self.label(p, &self.s.name, 796., 69., 92., 344., WHITE, 700);
            self.label(p, english(&self.s), 800., 142., 49., 389., WHITE, 700);
            self.label(p, self.extra, 800., 189., 32., 361., WHITE, 500);
            for (o, stop) in [(-side, prev), (side, next)] {
                let Some(stop) = stop else {
                    continue;
                };
                let x = 798. + o * 530.;
                let c = if same(stop, next) { WHITE } else { hex(0xa6b4c3) };
                self.badge(p, x - 137., 116., 39., &stop.code, gold, INK);
                self.label(p, &stop.name, x, 113., 49., 183., c, 700);
                self.label(p, english(stop), x, 157., 28., 213., c, 500);
                self.label(p, station_reading(stop), x, 190., 21., 193., c, 500);
            }
            p.set_fill_style(gold);
            p.fill_rect(49., 219., 1438., 20.);
            if next.is_some() {
                p.fill_rect(if side > 0. { 1467. } else { 49. }, 219., 20., 51.);
            }
            self.logo(p, 768., 278., 39.);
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
            p.set_fill_style(YELLOW);
            p.fill_rect(54., 219., 1428., 19.);
            self.badge(p, 521., 113., 75., &self.s.code, self.color, WHITE);
            self.label(p, &self.spaced, 838., 78., 94., 415., WHITE, 700);
            self.label(p, english(&self.s), 836., 152., 39., 452., WHITE, 700);
            self.label(p, self.extra, 836., 192., 28., 443., WHITE, 500);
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
    pub fn pillar(&self, p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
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
    pub fn exit(&self, p: &Pen, far: bool) {
        if let Some(tone) = self.everline {
            return self.everline_exit(p, tone);
        }
        // Kwangwoon (Commons: Seongbuk station exit sign.JPG) has an
        // arrow on yellow. Gangnam has a separate transfer sign before the stairs.
        let combined = !self.gangnam && !self.links.is_empty();
        if self.jayang {
            return self.jayang_exit(p, far);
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
            self.up(p, 81., 126., 74., WHITE);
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
        p.set_fill_style(YELLOW);
        p.fill_rect(0., 0., 1024., 256.);
        if !self.gangnam {
            p.set_fill_style(INK);
            p.fill_path(&Outline::svg("M78 211V93L25 146V106L92 39L159 106V146L106 93V211Z"));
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
    pub fn station_face(&self, p: &Pen) {
        if self.everline.is_some() {
            // Raised metal letters without a backing panel.
            let metal = hex(0xf0f0ea);
            self.label(p, &format!("{}역", self.s.name), 640., 100., 142., 1100., metal, 700);
            self.label(p, &format!("{}  {}", english(&self.s), station_reading(&self.s)), 640., 212., 56., 1000., metal, 600);
            return;
        }
        if self.jayang {
            // Blue cladding with raised lettering. Jayang Station 20260416.jpg.
            let navy = hex(0x172448);
            p.set_stroke_style(hex(0x232e5f));
            p.set_line_width(14.);
            p.begin_path();
            p.arc(64., 129., 44., 0., js::PI * 2.);
            p.stroke();
            p.begin_path();
            p.move_to(19., 139.);
            p.line_to(58., 131.);
            p.line_to(70., 117.);
            p.line_to(109., 111.);
            p.stroke();
            self.label(p, "서울교통공사", 255., 129., 47., 265., navy, 700);
            self.badge(p, 463., 127., 51., "7", hex(0x66761d), WHITE);
            self.label(p, "자 양 역", 714., 127., 104., 353., navy, 700);
            self.label(p, "(뚝섬한강공원)", 1076., 133., 54., 352., navy, 700);
            return;
        }
        p.set_fill_style(BLUE);
        p.fill_rect(0., 0., 1280., 256.);
        self.label(p, &format!("{}역", self.s.name), 640., 98., 155., 792., WHITE, 700);
        self.label(p, &format!("{} Station", english(&self.s)), 640., 212., 53., 781., WHITE, 500);
        self.logo(p, 131., 61., 54.);
    }
    pub fn platform(&self, p: &Pen, number: &str, next: Option<&Stop>, last: &Stop, dir: f64) {
        if self.airport || (self.arex && self.s.code == "A07") {
            // 202403 AREX Local Platform 1,2, Terminal 1, and A07 Geomam
            // Platform 2.JPG. These signs advertise the all-stop service.
            let towards_seoul = self.s.code == "A11" || dir < 0.;
            let hubs: &[(&str, &str)] = if towards_seoul {
                &[("김포공항", "Gimpo Int'l Airport"), ("홍대입구", "Hongik Univ."), ("서울역", "Seoul Station")]
            } else if self.airport {
                &[("인천공항 2터미널", "Incheon Int'l Airport Terminal 2")]
            } else {
                &[("운서", "Unseo"), ("공항화물청사", "Cargo Terminal"), ("인천공항", "Incheon Int'l Airport")]
            };
            p.set_fill_style(hex(0x252936));
            p.fill_rect(0., 0., 1280., 256.);
            let w = 887. / hubs.len() as f64;
            for (i, (ko, en)) in hubs.iter().enumerate() {
                let i = i as f64;
                let x = 22. + w * (i + 0.5);
                if i != 0. {
                    p.set_fill_style(hex(0xb2b7bd));
                    p.fill_rect(20. + w * i, 62., 3., 128.);
                }
                self.label(p, ko, x, 94., 60., w - 27., WHITE, 700);
                self.label(p, en, x, 169., 31., w - 23., WHITE, 500);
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
        p.set_fill_style(if self.rail { BLUE } else { INK });
        p.fill_rect(0., 0., 1280., 256.);
        p.set_fill_style(WHITE);
        p.fill_rect(0., 0., 188., 256.);
        self.label(p, number, 94., 127., 170., 149., INK, 700);
        self.badge(p, 292., 120., 75., transfers(&self.line.code).unwrap_or(display_line(&self.line.code).short), self.color, WHITE);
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
    // Fixed addresses stay on the panel when the service is express or turns
    // short. The screen-door header is viewed from inside the platform.
    fn metro_header(&self, p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
        let stripe = if among(&self.line.code, "5678") { 0. } else { 117. };
        let tone = if self.jayang { hex(0x697623) } else { self.color };
        p.set_fill_style(hex(0xf4f4f2));
        p.fill_rect(0., 0., 768., 128.);
        p.set_fill_style(tone);
        p.fill_rect(0., stripe, 768., 11.);
        let y = if stripe == 0. { 69. } else { 59. };
        self.badge(p, 274., y, if self.jayang { 22. } else { 20. }, &self.s.code, tone, WHITE);
        if self.jayang {
            self.label(p, &self.spaced, 347., y - 17., 34., 87., INK, 700);
            self.label(p, "(뚝섬한강공원)", 347., y + 18., 16., 98., INK, 700);
            self.label(p, "Jayang", 455., y - 16., 17., 95., INK, 500);
            self.label(p, "(Ttukseom Hangang Park)", 456., y + 3., 12., 110., INK, 500);
            self.label(p, self.extra, 451., y + 21., 11., 91., INK, 500);
        } else if js::length(&self.s.name) <= 3 {
            self.label(p, &self.spaced, 353., y + 2., 39., 105., INK, 700);
            self.label(p, english(&self.s), 459., y - 12., 19., 110., INK, 500);
            self.label(p, self.extra, 460., y + 13., 15., 113., INK, 500);
        } else {
            self.label(p, &self.s.name, 403., y - 15., 36., 208., INK, 700);
            self.label(p, english(&self.s), 403., y + 14., 17., 218., INK, 500);
            self.label(p, self.extra, 403., y + 34., 13., 218., INK, 500);
        }
        for (o, stop) in [(-side, prev), (side, next)] {
            let Some(stop) = stop else {
                continue;
            };
            let x = 384. + o * 275.;
            self.badge(p, x - 83., y, 15., &stop.code, tone, WHITE);
            self.label(p, &stop.name, x - 27., y, 23., 73., INK, 700);
            self.label(p, english(stop), x + 57., y - 9., 13., 84., INK, 500);
            self.label(p, station_reading(stop), x + 57., y + 10., 11., 85., INK, 500);
        }
        if next.is_some() {
            self.horizontal(p, if side > 0. { 536. } else { 231. }, y, side, 29., INK);
        }
    }
    fn rail_header(&self, p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
        p.set_fill_style(if self.oksu_rail { hex(0xb7dacb) } else { hex(0xe9e9e7) });
        p.fill_rect(0., 0., 768., 128.);
        p.set_fill_style(self.color);
        p.fill_rect(0., 116., 768., 12.);
        let caption = |p: &Pen, stop: &Stop, x: f64, large: bool| {
            let hue = if same(stop, prev) { hex(0x747878) } else { INK };
            self.badge(p, x + (if large { 92. } else { 70. }), 49., if large { 24. } else { 18. }, &stop.code, self.color, WHITE);
            self.label(p, &short_name(stop), x, 49., if large { 45. } else { 32. }, if large { 114. } else { 88. }, hue, 700);
            self.label(p, english(stop), x, 79., 17., 153., hue, 500);
            self.label(p, word(station_reading(stop)), x, 98., 14., 146., hue, 500);
        };
        caption(p, &self.s, 361., true);
        if let Some(prev) = prev {
            caption(p, prev, 361. - 230. * side, false);
        }
        if let Some(next) = next {
            caption(p, next, 361. + 230. * side, false);
            p.save();
            p.translate(384. + side * 344., 54.);
            p.scale(side, 1.);
            p.set_fill_style(hex(0xe3b324));
            p.fill_path(&Outline::svg("M-15 -13L14 0L-15 13Z"));
            p.restore();
        }
    }
    pub fn header(&self, p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
        if self.everline.is_some() {
            return self.everline_header(p, side, prev, next);
        }
        // Directional door lintels include the adjacent station numbers.
        // Keep the fare gates and exit arrows on the suspended signs.
        if self.hongik_rail {
            p.set_fill_style(hex(0x414851));
            p.fill_rect(0., 0., 768., 128.);
            p.set_fill_style(hex(0x43a5a1));
            p.fill_rect(0., 116., 768., 12.);
            self.badge(p, 282., 50., 22., &self.s.code, hex(0x43a5a1), WHITE);
            self.label(p, "홍대입구", 402., 39., 44., 173., WHITE, 700);
            self.label(p, "Hongik Univ.", 402., 81., 21., 178., WHITE, 500);
            for (station, o) in [(prev, -side), (next, side)] {
                let Some(station) = station else {
                    continue;
                };
                let x = 384. + o * 246.;
                let hue = if same(station, next) { WHITE } else { hex(0xb2b8bd) };
                self.badge(p, x - 55., 55., 15., &station.code, hex(0x43a5a1), WHITE);
                self.label(p, &station.name, x + 9., 41., 28., 96., hue, 700);
                self.label(p, english(station), x + 9., 75., 17., 103., hue, 500);
            }
            if next.is_some() {
                self.horizontal(p, 384. + side * 351., 55., side, 33., YELLOW);
            }
            return;
        }
        if self.airport || self.hongik || (self.arex && self.outside) {
            // Commons: 20250702 공항철도 계양역 스크린도어 and AREX-A11
            // 20181120-175300. The terminal boards put the two names on
            // either side of a single arrow. No unused third panel.
            let terminal = self.s.code == "A11";
            let blue = if self.airport { hex(0x1257ae) } else { hex(0x50a9d3) };
            let tone = if self.airport { hex(0x989b9f) } else { hex(0x7c8997) };
            p.set_fill_style(tone);
            p.fill_rect(0., 0., 768., 128.);
            if !self.airport && !self.hongik {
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
        if self.gangnam || self.kwangwoon || self.namwirye || self.suwon || self.geumjeong || self.guro_station {
            let right_badge =
                self.kwangwoon || (self.guro_station && prev.is_none_or(|s| s.code != "P142") && next.is_none_or(|s| s.code != "P142"));
            let stripe = if self.suwon {
                hex(0xe6a62d)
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
            self.badge(p, if right_badge { 481. } else { 290. }, 43., 25., &self.s.code, stripe, if self.suwon { INK } else { WHITE });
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
                    if self.suwon { INK } else { WHITE },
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
        if self.seoul_metro {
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
