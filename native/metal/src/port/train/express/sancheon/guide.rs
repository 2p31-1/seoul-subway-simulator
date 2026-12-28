//! 고속열차 객실의 안내 화면과 비상창 표지, 산천과 SRT의 문 위 그림 표지.
//!
//! 화면: 천장의 모니터는 현재 속도, 현재 위치, 도착역을 보인다(한국철도학회 2010, CFKO201035738819310).
//! 2025년 5월부터 도착 안내는 이전 역, 이번 역, 다음 역의 차례이고 오른쪽에 바늘 시계가 있다
//! (한국어 위키백과 '한국고속철도'). 색, 글자 크기와 안내 문구는 추정이다. 광고와 영상은 넣지 않는다.
//!
//! 비상창: 한 객차에 넷, 6호차만 여섯(https://info.korail.com/infoeng/contents.do?key=1272).
//! 사진 srg-01·02·39에서 양쪽 끝 창 위에 두 장씩 나란히 붙어 있다. 6호차의 가운데 창과
//! 끝 객차의 자리는 추정이다. KTX도 같은 표에서 넷이다. 이음과 청룡은 청룡 사진 chr-g3의
//! 희고 검은 그림판과 초록 표지이고, 수는 KTX와 같다고 보았다(추정). https://sonicrailgarden.sakura.ne.jp/seat_korail-140000ktxsancheon.html
use super::*;
use crate::canvas::{Pen, canvas_map};
use crate::seoul::intercity_schedule::{IntercityClock, Path, ROWS, Row};

pub(in crate::train::express) const SCREEN: Mat = mat("express guide screen");
const SIGNS: Mat = mat("express guide signs");
const PAGE: UV = [640., 376.];
const ART: UV = [1024., 512.];
pub(in crate::train::express) const GLOW: f64 = 1.3;
/// 화면의 크기(m). 19인치 화면에 맞춘 값이다.
const PANEL: UV = [0.46, 0.27];
const SMALL: UV = [0.38, 0.223];
/// 천장과 문 위 화면의 가운데 높이. 산천은 가운데 천장이 낮아(3.22 m) 윗변이 가리지 않게 내린다.
pub(super) const fn hung(srt: bool) -> f64 {
    if srt { 3.11 } else { 3.05 }
}

// ---------------------------------------------------------------- 화면에 적는 것
/// 한 정차역의 이름과 시각(자정부터의 초).
type Stop = (&'static str, f64);
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Notice {
    /// 열차 번호. 비었으면 운행 전의 화면이다.
    number: &'static str,
    line: &'static str,
    /// 이전 역, 이번 역, 다음 역.
    stops: [Option<Stop>; 3],
    standing: bool,
    /// 이번 역에 닿기까지 2분이 남지 않았다.
    arriving: bool,
    kmh: i32,
    minute: i32,
    page: usize,
    /// ITX의 화면은 아래의 검은 띠에 이번 역과 행선지를 번갈아 적는다.
    band: Option<Band>,
    /// 자료로 알 수 있는 종착역.
    bound: Option<&'static str>,
}
/// 정차역에서 이만큼(m) 안이면 그 역에 있는 것으로 본다.
const AT_STOP: f64 = 30.;
/// 시각표의 시각 뒤로 문을 닫고 떠나기까지(s). `intercity_position`의 가장 긴 정차와 같다.
const DWELL: f64 = 15.;
fn row(path: &Path) -> Option<&'static Row> {
    let called = |r: &&Row| path.calls.iter().any(|c| !c.pass && r.stops.iter().any(|s| s.1 == c.time));
    ROWS.iter().filter(|r| r.number == path.number && r.days.0 & path.days.0 != 0).find(called)
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Band {
    /// 노란 '이번역 : ', 초록 '용산'과 '용 산 행'(사진 R0, C15).
    Cheongchun,
    /// 역 이름만, 그리고 '서울행'(사진 g20, f05, i04).
    Saemaeul,
}
impl Band {
    fn of(row: &Row) -> Option<Self> {
        match row.type_ {
            "ITX-청춘" => Some(Self::Cheongchun),
            "ITX-새마을" => Some(Self::Saemaeul),
            _ => None,
        }
    }
    /// 노랑과 초록 글자.
    fn words(self, page: usize, stop: &str, bound: Option<&str>) -> [String; 2] {
        match (self, bound.filter(|_| page == 2)) {
            (Self::Cheongchun, None) => ["이번역 : ".into(), stop.into()],
            (Self::Cheongchun, Some(end)) => [String::new(), end.chars().chain(['행']).map(String::from).collect::<Vec<_>>().join(" ")],
            (Self::Saemaeul, None) => [String::new(), stop.into()],
            (Self::Saemaeul, Some(end)) => [String::new(), format!("{end}행")],
        }
    }
}
/// 자료에는 수도권 둘레의 역만 있다. 끝까지 있는 것은 ITX-청춘과, 서울로 오는(짝수) 열차다.
fn bound(row: &'static Row) -> Option<&'static str> {
    let inward = row.number.ends_with(['0', '2', '4', '6', '8']);
    row.stops.last().filter(|_| row.type_ == "ITX-청춘" || inward).map(|s| s.0)
}
impl Notice {
    /// `at`은 노선에서의 자리(m), `speed`는 m/s다.
    pub fn new(path: &Path, clock: IntercityClock, at: f64, speed: f64) -> Self {
        let Some(row) = row(path) else { return Self::default() };
        // 자정을 넘겨 달리는 열차는 전날의 시각표를 따른다.
        let late = path.calls.first().is_some_and(|c| clock.time < c.time - 80.);
        let time = clock.time + if late { 86400. } else { 0. };
        // 신호에 걸려 늦은 열차는 시각이 지나도 아직 그 역에 닿지 않았다.
        let beyond = |stop: &Stop| path.calls.iter().find(|c| !c.pass && c.time == stop.1).map(|c| (at - c.at) * path.forward);
        let kmh = (speed * 3.6).round() as i32;
        let stands = |s: &Stop| kmh == 0 && beyond(s).is_some_and(|d| d.abs() < AT_STOP);
        let ahead = |s: &Stop| stands(s) || beyond(s).map_or(time <= s.1 + DWELL, |d| d < 0.);
        let last = row.stops.len() - 1;
        let i = row.stops.iter().position(ahead).unwrap_or(last);
        let standing = stands(&row.stops[i]);
        Self {
            number: row.number,
            line: row.line,
            stops: [i.checked_sub(1).map(|k| row.stops[k]), Some(row.stops[i]), row.stops.get(i + 1).copied()],
            standing,
            arriving: !standing && row.stops[i].1 - time <= 120.,
            kmh,
            minute: (time / 60.).floor() as i32 % 1440,
            page: (time / 8.).floor() as usize % 3,
            band: Band::of(row),
            bound: bound(row),
        }
    }
    fn words(&self) -> String {
        let name = self.stops[1].map_or("", |s| s.0);
        // 이름이 이미 `역`으로 끝나면 겹쳐 적지 않는다.
        let station = if name.ends_with('역') { name.to_owned() } else { format!("{name}역") };
        match (self.standing, self.arriving, self.page) {
            _ if self.number.is_empty() => "열차 이용 안내".into(),
            (true, _, 0 | 1) => format!("이번 역은 {station}입니다."),
            (true, ..) => "타고 내리실 때 발밑을 살펴 주시기 바랍니다.".into(),
            (_, true, 0 | 1) => format!("잠시 후 {station}에 도착합니다."),
            (_, true, _) => "두고 내리는 물건이 없는지 살펴 주시기 바랍니다.".into(),
            (.., 0) => "객실에서는 휴대전화를 진동으로 바꿔 주시기 바랍니다.".into(),
            (.., 1) => "통화는 객실 밖 통로에서 해 주시기 바랍니다.".into(),
            _ => "비상창의 자리는 창 위의 초록 표지로 알 수 있습니다.".into(),
        }
    }
    fn paint(&self) -> crate::texture::Texture {
        canvas_map(PAGE[0], PAGE[1], |c, w, h| {
            let ink = Ink(c);
            ink.block(0xe9f0f6, [0., 0., w, h], 0.);
            ink.block(0x173a6b, [0., 0., w, 62.], 0.);
            if let Some(band) = self.band {
                ink.block(0x050606, [0., 306., w, 70.], 0.);
                let [label, name] = band.words(self.page, self.stops[1].map_or("", |s| s.0), self.bound);
                c.set_font(Font::new(LETTERS, 700, 50.));
                let [a, b] = [&label, &name].map(|t| c.measure_text(t).width);
                c.set_text_align(Align::Left);
                ink.text(&label, [(w - a - b) / 2., 343.], 50., 700, 0xf3ea2a, w);
                ink.text(&name, [(w - a - b) / 2. + a, 343.], 50., 700, 0x35e86c, w);
            } else {
                ink.block(0x173a6b, [0., 306., w, 70.], 0.);
                c.set_text_align(Align::Center);
                ink.text(&self.words(), [w / 2., 342.], 27., 600, 0xffffff, w - 30.);
            }
            if self.number.is_empty() {
                return;
            }
            c.set_text_align(Align::Left);
            ink.text(&format!("제{}열차  {}", self.number, self.line), [22., 32.], 27., 600, 0xffffff, 380.);
            c.set_text_align(Align::Right);
            let speed = match (self.band, self.bound) {
                (Some(_), end) => end.map_or(String::new(), |name| format!("{name}행")),
                _ if self.standing => "정차 중".into(),
                _ => format!("{} km/h", self.kmh),
            };
            ink.text(&speed, [w - 22., 32.], 33., 700, 0xffe27a, 210.);
            c.set_text_align(Align::Center);
            // 세 역을 잇는 줄. 지나온 쪽은 흐리다.
            let xs = [82., 246., 410.];
            for (k, stop) in self.stops.iter().enumerate() {
                let Some((name, time)) = stop else { continue };
                let (x, this) = (xs[k], k == 1);
                if k > 0 && self.stops[k - 1].is_some() {
                    ink.block(if this { 0x9db0c4 } else { 0x2f6fb5 }, [xs[k - 1], 151., x - xs[k - 1], 10.], 0.);
                }
                let color = if k == 0 { 0x7d8b99 } else { 0x16263a };
                ink.text(["이전 역", "이번 역", "다음 역"][k], [x, 100.], 23., 600, if this { 0xc8402c } else { 0x5b6a7a }, 150.);
                ink.text(name, [x, 212.], if this { 44. } else { 31. }, 700, color, if this { 176. } else { 138. });
                ink.text(&clock_text((time / 60.) as i32), [x, 262.], if this { 31. } else { 25. }, 600, color, 130.);
            }
            for k in (0..3).filter(|k| self.stops[*k].is_some()) {
                ink.disc([xs[k], 156.], if k == 1 { 17. } else { 12. }, if k == 0 { 0x9db0c4 } else { 0x173a6b });
                ink.disc([xs[k], 156.], if k == 1 { 9. } else { 6. }, if k == 1 { 0xff6b4a } else { 0xffffff });
            }
            // 바늘 시계와 지금 시각
            let o = [566., 158.];
            ink.disc(o, 58., 0x173a6b);
            ink.disc(o, 53., 0xffffff);
            for k in 0..12 {
                let r = if k % 3 == 0 { 38. } else { 44. };
                ink.hand(o, k as f64 / 12., [r, 49.], 3., 0x26323f);
            }
            let minutes = self.minute as f64;
            ink.hand(o, minutes / 720., [-5., 27.], 6., 0x16263a);
            ink.hand(o, minutes / 60., [-7., 41.], 4., 0x16263a);
            ink.disc(o, 5., 0xc8402c);
            ink.text(&clock_text(self.minute), [o[0], 262.], 31., 700, 0x16263a, 120.);
        })
    }
}
fn clock_text(minute: i32) -> String {
    format!("{:02}:{:02}", minute / 60 % 24, minute % 60)
}
pub(in crate::train::express) struct Ink<'a>(pub &'a Pen);
impl Ink<'_> {
    pub fn block(&self, color: u32, [x, y, w, h]: [f64; 4], r: f64) {
        self.0.set_fill_style(hex(color));
        self.0.begin_path();
        self.0.round_rect(x, y, w, h, r);
        self.0.fill();
    }
    pub fn disc(&self, [x, y]: UV, r: f64, color: u32) {
        self.0.set_fill_style(hex(color));
        self.0.begin_path();
        self.0.arc(x, y, r, 0., TAU);
        self.0.fill();
    }
    pub fn line(&self, color: u32, width: f64, points: &[UV]) {
        self.0.set_stroke_style(hex(color));
        self.0.set_line_width(width);
        self.0.begin_path();
        for (i, [x, y]) in points.iter().enumerate() {
            if i == 0 { self.0.move_to(*x, *y) } else { self.0.line_to(*x, *y) }
        }
        self.0.stroke();
    }
    pub fn area(&self, color: u32, points: &[UV]) {
        self.0.set_fill_style(hex(color));
        self.0.begin_path();
        for (i, [x, y]) in points.iter().enumerate() {
            if i == 0 { self.0.move_to(*x, *y) } else { self.0.line_to(*x, *y) }
        }
        self.0.close_path();
        self.0.fill();
    }
    /// 시계의 `turn`바퀴 쪽으로 난 줄.
    fn hand(&self, [x, y]: UV, turn: f64, [a, b]: UV, width: f64, color: u32) {
        let (s, c) = (js::sin(turn * TAU), js::cos(turn * TAU));
        self.line(color, width, &[[x + s * a, y - c * a], [x + s * b, y - c * b]]);
    }
    pub fn text(&self, s: &str, [x, y]: UV, size: f64, weight: u16, color: u32, most: f64) {
        self.0.set_text_baseline(Baseline::Middle);
        self.0.set_fill_style(hex(color));
        self.0.set_font(Font::new(LETTERS, weight, size));
        self.0.fill_text(s, x, y, most);
    }
}

/// 한 열차의 화면. 같은 차종이 둘 보여도 저마다 제 운행을 보인다.
pub struct Live {
    key: Mat,
    shown: Notice,
    /// 속도를 잰 때와 자리.
    since: Option<UV>,
    speed: f64,
}
/// 속도를 다시 재고 숫자를 바꾸는 사이(s).
const EVERY: f64 = 2.;
impl Live {
    /// 화면이 있는 차종이면 그 화면에 제 재질을 준다.
    pub fn new(kit: &Surfaces, name: &str, model: &mut Model) -> Option<Self> {
        let mut screens = model.draws.iter_mut().filter(|d| d.material == SCREEN).peekable();
        screens.peek()?;
        let key = kit.set(&format!("express guide {name}"), screen(&Notice::default()));
        kit.own_sign(key);
        screens.for_each(|d| d.material = key);
        Some(Self { key, shown: Notice::default(), since: None, speed: 0. })
    }
    pub fn update(&mut self, kit: &Surfaces, path: &Path, clock: IntercityClock, at: f64, elapsed: f64) {
        match self.since {
            Some([then, _]) if (0. ..EVERY).contains(&(elapsed - then)) => return,
            // 시각을 건너뛴 뒤에는 자리의 차가 속도가 아니다.
            Some([then, from]) if (0. ..EVERY * 5.).contains(&(elapsed - then)) => self.speed = (at - from).abs() / (elapsed - then),
            _ => self.speed = travelled(path, clock),
        }
        self.since = Some([elapsed, at]);
        let now = Notice::new(path, clock, at, self.speed);
        if now != self.shown {
            let next = screen(&now);
            kit.edit(self.key, false, |m| (m.map, m.emissive_map) = (next.map, next.emissive_map));
            self.shown = now;
        }
    }
    pub fn remove(self, kit: &Surfaces) {
        kit.drop_sign(self.key);
    }
}
/// 아직 두 자리를 재지 못했을 때 시각표에서 얻는 속도(m/s).
fn travelled(path: &Path, clock: IntercityClock) -> f64 {
    let at = |time| crate::seoul::intercity_schedule::position_on_day(&path.calls, path.forward, path.days, IntercityClock { time, ..clock });
    at(clock.time - 1.).zip(at(clock.time)).map_or(0., |(a, b)| (b - a).abs())
}
fn screen(notice: &Notice) -> Material {
    let page = Arc::new(notice.paint());
    Material {
        map: Some(page.clone()),
        color: color(0x101010),
        emissive: color(0xffffff),
        emissive_intensity: GLOW,
        emissive_map: Some(page),
        roughness: 0.3,
        ..Material::standard()
    }
}
/// 달리는 열차가 없는 개발용 그림에 운행 중의 화면을 띄운다.
pub fn preview(kit: &Surfaces, number: &str, time: f64, kmh: i32) {
    let Some(row) = ROWS.iter().find(|r| r.number == number) else { return };
    let i = row.stops.iter().position(|s| time <= s.1).unwrap_or(row.stops.len() - 1);
    let stops = [i.checked_sub(1).map(|k| row.stops[k]), Some(row.stops[i]), row.stops.get(i + 1).copied()];
    let notice = Notice { number: row.number, line: row.line, stops, standing: kmh == 0, arriving: row.stops[i].1 - time <= 120., kmh, minute: (time / 60.) as i32, page: 0, band: Band::of(row), bound: bound(row) };
    kit.set("express guide screen", screen(&notice));
}

// ---------------------------------------------------------------- 표지의 그림
const fn spot(x: f64, y: f64, w: f64, h: f64) -> Rect {
    [x / ART[0], y / ART[1], w / ART[0], h / ART[1]]
}
const EXIT: Rect = spot(4., 4., 192., 240.);
const BREAK: Rect = spot(204., 4., 300., 240.);
const CAPTION: Rect = spot(516., 196., 300., 56.);
const HAMMER: Rect = spot(828., 172., 64., 80.);
/// 이음과 청룡의 희고 검은 그림판과 망치의 검은 바탕.
const PALE: Rect = spot(4., 260., 480., 168.);
const PALE_HAMMER: Rect = spot(496., 260., 176., 168.);
fn picture(k: usize) -> Rect {
    spot(516. + 63. * k as f64, 4., 60., 60.)
}
fn digit(car: usize) -> Rect {
    spot(516. + 63. * (car - 1) as f64, 72., 60., 84.)
}
const GREEN: u32 = 0x2f9a45;
const WHITE: u32 = 0xf6f8f2;
const RED: u32 = 0xc4202c;
fn art() -> crate::texture::Texture {
    canvas_map(ART[0], ART[1], |c, w, h| {
        c.clear_rect(0., 0., w, h);
        c.set_text_align(Align::Center);
        let ink = Ink(c);
        // 달려 나가는 사람과 아래 화살표
        ink.block(GREEN, [4., 4., 192., 240.], 8.);
        ink.block(WHITE, [88., 56., 76., 150.], 0.);
        runner(&ink, [120., 74.], 1.);
        ink.line(WHITE, 11., &[[50., 96.], [50., 146.]]);
        ink.line(WHITE, 11., &[[28., 126.], [50., 150.], [72., 126.]]);
        // 유리 깨는 방법: 망치로 모서리를 치고, 깨진 유리를 민다.
        ink.block(GREEN, [204., 4., 300., 240.], 8.);
        ink.text("비상창 유리깨는 방법", [354., 46.], 30., 700, WHITE, 270.);
        ink.text("How to break the emergency window", [354., 78.], 15., 500, WHITE, 270.);
        ink.block(WHITE, [222., 104., 140., 122.], 4.);
        ink.area(GREEN, &[[230., 112.], [292., 112.], [292., 158.], [230., 214.]]);
        ink.line(RED, 15., &[[312., 132.], [342., 192.]]);
        ink.line(RED, 21., &[[292., 142.], [332., 120.]]);
        ink.block(WHITE, [372., 112., 118., 108.], 10.);
        ink.block(GREEN, [386., 126., 90., 78.], 4.);
        ink.block(RED, [416., 170., 34., 48.], 8.);
        for k in 0..4 {
            ink.line(RED, 7., &[[420. + 8.6 * k as f64, 176.], [420. + 8.6 * k as f64, 148.]]);
        }
        // 문 위의 그림 표지: 금연, 남, 여, 앞쪽, 전화, 비상구, 짐, 휠체어
        for k in 0..8 {
            let (x, y) = (516. + 63. * k as f64, 4.);
            let at = |u: f64, v: f64| [x + u, y + v];
            ink.block(if k == 5 { GREEN } else { 0x24272b }, [x, y, 60., 60.], 5.);
            match k {
                0 => {
                    ink.block(WHITE, [x + 13., y + 27., 30., 6.], 0.);
                    c.set_stroke_style(hex(0xd8362e));
                    c.set_line_width(5.);
                    c.begin_path();
                    c.arc(x + 30., y + 30., 22., 0., TAU);
                    c.stroke();
                    ink.line(0xd8362e, 5., &[at(15., 15.), at(45., 45.)]);
                }
                1 | 2 => {
                    ink.disc(at(30., 14.), 6.5, WHITE);
                    if k == 1 {
                        ink.block(WHITE, [x + 20., y + 23., 20., 18.], 3.);
                    } else {
                        ink.area(WHITE, &[at(25., 23.), at(35., 23.), at(44., 43.), at(16., 43.)]);
                    }
                    ink.line(WHITE, 6., &[at(26., 38.), at(26., 54.)]);
                    ink.line(WHITE, 6., &[at(34., 38.), at(34., 54.)]);
                }
                3 => {
                    ink.line(WHITE, 7., &[at(30., 14.), at(30., 49.)]);
                    ink.line(WHITE, 7., &[at(15., 28.), at(30., 12.), at(45., 28.)]);
                }
                4 => {
                    ink.block(WHITE, [x + 21., y + 10., 18., 40.], 4.);
                    ink.block(0x24272b, [x + 24., y + 15., 12., 21.], 0.);
                }
                5 => {
                    ink.block(WHITE, [x + 17., y + 8., 27., 46.], 0.);
                    runner(&ink, at(29., 14.), 0.32);
                }
                6 => {
                    ink.block(WHITE, [x + 10., y + 22., 40., 28.], 4.);
                    ink.line(WHITE, 4., &[at(23., 22.), at(23., 13.), at(37., 13.), at(37., 22.)]);
                }
                _ => {
                    ink.disc(at(25., 11.), 5., WHITE);
                    ink.line(WHITE, 5., &[at(25., 18.), at(26., 33.), at(38., 33.), at(45., 48.)]);
                    c.set_stroke_style(hex(WHITE));
                    c.set_line_width(4.);
                    c.begin_path();
                    c.arc(x + 27., y + 39., 13., 0.4, 4.3);
                    c.stroke();
                }
            }
            let car = k + 1;
            ink.block(0x17181a, [x, 72., 60., 84.], 3.);
            ink.text(&car.to_string(), [x + 30., 116.], 78., 700, 0xff3a2c, 56.);
        }
        ink.block(0x1d1e20, [4., 260., 480., 168.], 6.);
        ink.text("비상창 유리깨는 방법", [244., 279.], 27., 700, WHITE, 440.);
        for x in [12., 248.] {
            ink.block(0xefe9da, [x, 298., 228., 122.], 8.);
        }
        ink.line(0x1d1e20, 5., &[[30., 408.], [30., 322.], [118., 322.]]);
        ink.line(RED, 12., &[[148., 334.], [184., 392.]]);
        ink.line(RED, 18., &[[128., 344.], [168., 322.]]);
        ink.line(0x1d1e20, 6., &[[276., 318.], [294., 338.]]);
        ink.line(0x1d1e20, 6., &[[448., 318.], [430., 338.]]);
        ink.area(0x1d1e20, &[[306., 344.], [418., 344.], [432., 404.], [386., 404.], [362., 372.], [338., 404.], [292., 404.]]);
        ink.block(0x17181a, [496., 260., 176., 168.], 30.);
        ink.disc([584., 336.], 50., 0xc9485a);
        ink.text("EMERGENCY WINDOW", [666., 211.], 24., 600, 0x23272a, 290.);
        ink.text("비 상 창 문", [666., 239.], 24., 600, 0x23272a, 290.);
        // 창에 붙은 비상 망치의 붉은 덮개
        c.set_fill_style(hex(RED));
        c.begin_path();
        c.ellipse(860., 212., 30., 37., 0., 0., TAU);
        c.fill();
        ink.line(0x8c1520, 6., &[[850., 196.], [872., 230.]]);
        ink.line(0x8c1520, 10., &[[842., 206.], [860., 192.]]);
    })
}
/// 왼쪽으로 나가는 사람. 머리의 자리와 크기를 받는다.
fn runner(ink: &Ink, [x, y]: UV, k: f64) {
    let at = |u: f64, v: f64| [x + u * k, y + v * k];
    ink.disc(at(0., 0.), 10. * k, GREEN);
    ink.line(GREEN, 19. * k, &[at(8., 18.), at(12., 56.)]);
    ink.line(GREEN, 9. * k, &[at(6., 20.), at(-16., 34.), at(-32., 26.)]);
    ink.line(GREEN, 9. * k, &[at(10., 20.), at(30., 30.), at(34., 48.)]);
    ink.line(GREEN, 11. * k, &[at(12., 54.), at(0., 84.), at(-12., 118.)]);
    ink.line(GREEN, 11. * k, &[at(12., 54.), at(26., 84.), at(44., 92.)]);
}
pub(in crate::train::express) fn furnish(kit: &Surfaces) {
    if !kit.has(SCREEN) {
        kit.set("express guide screen", screen(&Notice::default()));
    }
    if !kit.has(SIGNS) {
        let map = Arc::new(art());
        // 객실의 다른 면처럼 실내등을 받은 만큼 스스로 밝다.
        let signs = Material {
            map: Some(map.clone()),
            color: color(0x909090),
            emissive: color(0xffffff),
            emissive_intensity: 0.6,
            emissive_map: Some(map),
            transparent: true,
            depth_write: false,
            roughness: 0.5,
            polygon_offset: Some([-1., -2.]),
            ..Material::standard()
        };
        kit.set("express guide signs", signs);
    }
}

// ---------------------------------------------------------------- 자리
/// 비상창의 가운데(z). 양옆이 같다.
fn emergency(kind: Kind, car: usize) -> Vec<f64> {
    let bays = kind.bays();
    let picks: &[usize] = if car == 6 { &[0, 3, 6] } else { &[0, 6] };
    picks.iter().map(|i| (bays[*i][0] + bays[*i][1]) / 2.).collect()
}
/// 창 위의 표지를 붙일 벽과 비상창.
pub(in crate::train::express) struct Wall<'a> {
    /// 그 높이에서 벽이 가운데에서 떨어진 거리.
    pub at: &'a dyn Fn(f64) -> f64,
    pub windows: Vec<f64>,
    /// 표지의 가운데 높이.
    pub y: f64,
    /// 망치 덮개의 x와 높이.
    pub hammer: UV,
    /// 유리 아래쪽 글자의 x와 높이.
    pub caption: UV,
    /// 이음과 청룡의 희고 검은 그림판이다.
    pub pale: bool,
}
fn exits(m: &CoachMesh, wall: &Wall) {
    for s in SIDES {
        for z in &wall.windows {
            // 벽을 보고 섰을 때 오른쪽이 u다.
            let put = |rect: Rect, x: &dyn Fn(f64) -> f64, [u, y]: UV, [w, h]: UV| {
                let at = |a: f64, b: f64| -> V { [s * x(y + b * h / 2.), y + b * h / 2., z + s * (u + a * w / 2.)] };
                m.card(finish(0.4, 0., 0., 0.), rect, at(-1., 1.), at(1., 1.), at(1., -1.), at(-1., -1.));
            };
            let face = |y: f64| (wall.at)(y) - 0.003;
            let ([hx, hy], [cx, cy]) = (wall.hammer, wall.caption);
            if wall.pale {
                put(PALE, &face, [-0.205, wall.y], [0.29, 0.1015]);
                put(EXIT, &face, [0.083, wall.y], [0.081, 0.1015]);
                put(PALE_HAMMER, &|_| hx, [-0.10, hy], [0.15, 0.143]);
            } else {
                put(EXIT, &face, [-0.090, wall.y], [0.088, 0.110]);
                put(BREAK, &face, [0.062, wall.y], [0.138, 0.110]);
                put(HAMMER, &|_| hx, [-0.110, hy], [0.062, 0.078]);
                put(CAPTION, &|_| cx, [0., cy], [0.30, 0.056]);
            }
        }
    }
}
fn signs(kind: Kind, car: usize, srt: bool) -> CoachMesh {
    let m = CoachMesh::new(false, false, false);
    let plain = finish(0.4, 0., 0., 0.);
    // SRT는 창 위의 긴 등이 벽 위쪽을 가린다.
    let y = if srt { 2.612 } else { 2.650 };
    // 망치는 말아 올린 가리개(1.405)보다 안쪽이다.
    exits(&m, &Wall { at: &|_| WALL, windows: emergency(kind, car), y, hammer: [1.396, 2.474], caption: [1.452, 1.965], pale: false });
    // 문 위의 그림 표지와 호차 번호. 화면의 양옆에 있다.
    for [z, d] in ends(kind) {
        let put = |rect: Rect, x: f64, w: f64| {
            let at = |a: f64, b: f64| -> V { [d * (x + a * w / 2.), 3.025 + b * 0.049, z + d * 0.082] };
            m.card(plain, rect, at(-1., 1.), at(1., 1.), at(1., -1.), at(-1., -1.));
        };
        for (k, x) in [-0.84, -0.73, -0.62, -0.51, 0.42, 0.58, 0.69, 0.80].into_iter().enumerate() {
            put(picture(k), x, 0.098);
        }
        put(digit(car), -0.38, 0.07);
    }
    m
}
/// 객실 앞뒤의 칸막이와 객실을 보는 쪽.
fn ends(kind: Kind) -> [UV; 2] {
    let [a, b] = kind.saloon();
    [[a, 1.], [b, -1.]]
}
/// 화면의 자리: 가운데, 보는 쪽(z), 크기.
pub(in crate::train::express) type Panel = (V, f64, UV);
fn panels(kind: Kind, srt: bool) -> Vec<Panel> {
    let mut list = vec![];
    for [z, d] in ends(kind) {
        list.push(([0., hung(srt), z + d * 0.112], d, PANEL));
        for s in SIDES {
            list.push(([s * 1.05, 2.19, z + d * 0.052], d, SMALL));
        }
    }
    let [a, b] = kind.saloon();
    for z in [(a + b) / 2. - 2.9, (a + b) / 2. + 2.9] {
        for d in SIDES {
            list.push(([0., hung(srt), z + d * 0.083], d, PANEL));
        }
    }
    list
}
pub(in crate::train::express) fn glasses(m: &CoachMesh, list: &[Panel]) {
    for ([x, y, z], d, [w, h]) in list {
        let at = |a: f64, b: f64| -> V { [x + d * a * w / 2., y + b * h / 2., *z] };
        m.card(finish(0.3, 0., 0., 0.), [0., 0., 1., 1.], at(-1., 1.), at(1., 1.), at(1., -1.), at(-1., -1.));
    }
}
/// 화면의 유리와 흰 테.
fn screens(kind: Kind, srt: bool) -> [CoachMesh; 2] {
    let [frame, glass] = [0, 1].map(|_| CoachMesh::new(false, false, false));
    let list = panels(kind, srt);
    glasses(&glass, &list);
    for ([x, y, z], d, [w, h]) in list {
        frame.ring(indoor(0.50), rgb(0xd9dad6), &flat_at(z + d * 0.003), x, y, w + 0.05, h + 0.05, 0.022, 0.026);
        // 켜져 있음을 알리는 작은 등
        let lamp = flat_at(z + d * 0.004);
        frame.sheet(display(1.8, 6.), rgb(0x64d27a), &lamp, x + w * 0.44 - 0.004, y - h / 2. - 0.016, x + w * 0.44 + 0.004, y - h / 2. - 0.010, None);
    }
    for [z, d] in ends(kind) {
        frame.housing(indoor(0.48), rgb(0xcfd0cc), [0., hung(srt), z + d * 0.066], [0.52, 0.33, 0.09], 0.02, 'z', 2.);
        for s in SIDES {
            frame.box_(indoor(0.40), rgb(0xb4b6b3), [s * 1.05, 2.19, z + d * 0.037], [0.43, 0.273, 0.028]);
        }
    }
    [frame, glass]
}
/// 객차 하나에 화면과 표지를 단다. 틀은 차체의 재질 `body`를 쓴다.
pub(super) fn install(model: &mut Model, car: &mut Car, node: usize, kind: Kind, number: usize, body: Mat, srt: bool) {
    let [frame, glass] = screens(kind, srt);
    hang(model, car, node, [(frame, body), (glass, SCREEN), (signs(kind, number, srt), SIGNS)]);
}
/// 틀이 이미 있는 차종에 화면과 비상창 표지만 단다.
pub(in crate::train::express) fn fit(model: &mut Model, car: &mut Car, node: usize, list: &[Panel], wall: &Wall) {
    let [glass, signs] = [0, 1].map(|_| CoachMesh::new(false, false, false));
    glasses(&glass, list);
    exits(&signs, wall);
    hang(model, car, node, [(glass, SCREEN), (signs, SIGNS)]);
}
pub(in crate::train::express) fn hang<const N: usize>(model: &mut Model, car: &mut Car, node: usize, parts: [(CoachMesh, Mat); N]) {
    for (mesh, material) in parts {
        let mut draw = Draw::new(Shape::Coach(Arc::new(mesh.take().body)), material);
        (draw.node, draw.visible) = (node, false);
        car.near.push(model.push(draw));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::intercity_schedule::{Call, IntercityKind};

    fn suwon_bound() -> (&'static Row, Path) {
        let row = ROWS.iter().find(|r| r.type_ == "KTX-산천" && r.stops.len() >= 3 && r.stops[0].1 > 3600.).unwrap();
        let calls = row.stops.iter().enumerate().map(|(i, s)| Call { at: 20_000. * i as f64, time: s.1, pass: false }).collect();
        let path = Path { number: row.number, kind: IntercityKind::Sancheon, days: row.days, calls, forward: 1., via_gm: false, stop_gm: false, beside: false };
        (row, path)
    }
    #[test]
    fn the_screen_follows_the_train() {
        let (row, path) = suwon_bound();
        let clock = |time| IntercityClock { day: 1, time };
        let names = |n: &Notice| n.stops.map(|s| s.map(|s| s.0));
        let [a, b, c] = [0, 1, 2].map(|i| row.stops[i]);
        let n = Notice::new(&path, clock(b.1 - 400.), 12_000., 60.);
        assert_eq!(names(&n), [Some(a.0), Some(b.0), Some(c.0)]);
        assert_eq!((n.kmh, n.standing, n.arriving), (216, false, false));
        let n = Notice::new(&path, clock(b.1 - 60.), 19_000., 30.);
        // 안내 문구는 8초마다 바뀐다. 세 장 가운데 둘이 역을 알린다.
        let pages = |n: &Notice| [0, 1, 2].map(|page| Notice { page, ..n.clone() }.words());
        assert!(n.arriving);
        assert_eq!(pages(&n).map(|w| w.contains(b.0)), [true, true, false]);
        // 시각이 지나도 닿기 전이면 이번 역이 그대로다.
        assert_eq!(names(&Notice::new(&path, clock(b.1 + 90.), 19_000., 0.))[1], Some(b.0));
        let n = Notice::new(&path, clock(b.1), 20_000., 0.);
        assert!(n.standing && names(&n)[1] == Some(b.0));
        assert_eq!(pages(&n).map(|w| w.starts_with("이번 역")), [true, true, false]);
        assert_eq!(names(&Notice::new(&path, clock(b.1 + 30.), 20_200., 20.))[..2], [Some(b.0), Some(c.0)]);
    }
    #[test]
    fn the_band_of_an_itx_names_the_stop_and_the_end() {
        let row = ROWS.iter().find(|r| r.type_ == "ITX-청춘" && r.stops[0].0 == "춘천").unwrap();
        let words = |row, page, stop| Band::of(row).unwrap().words(page, stop, bound(row));
        assert_eq!(words(row, 0, "가평"), ["이번역 : ", "가평"]);
        assert_eq!(words(row, 2, "가평"), ["", "용 산 행"]);
        for row in ROWS.iter().filter(|r| r.type_ == "ITX-새마을") {
            let end = row.stops.last().unwrap().0;
            let inward = ["서울역", "서울", "용산", "청량리", "행신"].contains(&end);
            assert_eq!(bound(row).is_some(), inward, "{} {end}", row.number);
            assert_eq!(words(row, 0, "평택"), ["", "평택"]);
            assert_eq!(words(row, 2, "평택")[1], if inward { format!("{end}행") } else { "평택".into() });
        }
    }
    #[test]
    fn each_train_has_a_screen_of_its_own() {
        let kit = Surfaces::default();
        let set = assemble(&kit, &LOOK);
        let (_, path) = suwon_bound();
        let [mut one, mut two] = [set.model.clone(), set.model.clone()];
        let mut live = Live::new(&kit, "1", &mut one).unwrap();
        let other = Live::new(&kit, "2", &mut two).unwrap();
        let map = |key| kit.material(key).map.as_ref().unwrap().id;
        let (before, still) = (map(live.key), map(other.key));
        let clock = |time| IntercityClock { day: 1, time };
        let from = path.calls[0].time + 300.;
        live.update(&kit, &path, clock(from), 5_000., 10.);
        let first = map(live.key);
        live.update(&kit, &path, clock(from + 1.), 5_050., 11.);
        assert_eq!(map(live.key), first);
        live.update(&kit, &path, clock(from + 2.), 5_100., 12.);
        assert!(first != before && map(live.key) != first && map(other.key) == still);
        assert_eq!(live.shown.kmh, 180);
        let key = live.key;
        live.remove(&kit);
        assert!(!kit.has(key) && kit.has(other.key));
    }
    /// 광명에 선 산천의 화면은 시각표와 같은 역을 가리킨다.
    #[test]
    fn a_train_at_gwangmyeong_shows_its_own_calls() {
        use crate::scene::intercity::{IntercityTraffic, intercity_clock};
        use crate::seoul::intercity_schedule::tests::{plan, state};
        let railway = crate::session::Railway::open().unwrap();
        let line = railway.line("K1G").unwrap();
        let index = line.stops.iter().position(|s| s.name == "광명").unwrap();
        let dir = if index > 0 { -1. } else { 1. };
        let pick = crate::session::Pick { key: "K1G".into(), index, dir, booking: None, vehicle: line.train.number.clone() };
        let prefs = crate::seoul::environment::Preferences::default();
        let Ok(game) = railway.depart(&pick, crate::simulation::Mode::Drive, prefs, 1_797_562_800_000., None) else { panic!() };
        let c = game.sim.course.clone();
        let plan = plan(&c, None);
        let gm = c.stations.iter().find(|s| s.stop.name == "광명").unwrap().d;
        let mut traffic = IntercityTraffic::new(&c).unwrap();
        let mut seen = 0;
        for t in (45_000..58_000).step_by(20) {
            let sim = state(&c, &plan, t as f64, gm);
            traffic.update(&sim, &[], None);
            for train in traffic.trains().iter().filter(|t| t.kind == IntercityKind::Sancheon && t.opened().is_some_and(|o| o.1 > 0.9)) {
                let (path, at) = traffic.run(train.id).unwrap();
                let n = Notice::new(path, intercity_clock(&sim), at, 0.);
                assert!(n.standing && n.stops[1].unwrap().0 == "광명", "{n:?}");
                seen += 1;
                let car = train.cars.iter().find(|p| p.car == 5).unwrap();
                let near = |d: f64| c.place(d, 0., 0.);
                let far = |d: f64| (near(d).x - car.position[0]).hypot(near(d).z - car.position[2]);
                let d = (-300..300).map(|k| gm + k as f64).min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap();
                let right = c.place(d, 1., 0.);
                let side = (right.x - near(d).x) * (car.position[0] - near(d).x) + (right.z - near(d).z) * (car.position[2] - near(d).z);
                println!("{t} {} 5호차: 역에서 {:.0} m, 오른쪽으로 {side:.2} m, 높이 {:.2}, 선로 {:.3} 차 {:?}", path.number, d - gm, car.position[1] - near(d).y, c.frame(d).yaw, car.rotation);
            }
        }
        assert!(seen > 0);
    }
    #[test]
    fn four_emergency_windows_a_car_and_six_in_the_sixth() {
        for car in 1..=8 {
            let kind = match car {
                1 | 8 => Kind::End,
                3 => Kind::First,
                _ => Kind::Middle,
            };
            let [a, b] = kind.saloon();
            let list = emergency(kind, car);
            assert_eq!(list.len() * 2, if car == 6 { 6 } else { 4 });
            assert!(list.iter().all(|z| *z - 0.6 > a && *z + 0.6 < b));
            for srt in [false, true] {
                let g = signs(kind, car, srt).take().body;
                let mut cards = 0;
                for v in &g.vertices {
                    let [x, y, z] = v.position.map(f64::from);
                    assert!(x.abs() < 1.462 && y < 3.09);
                    if (x.abs() - (WALL - 0.003)).abs() < 1e-5 {
                        // 창틀 위, 창마다 끊기는 벽등(SRT) 또는 독서등함(산천) 아래.
                        assert!(y > 2.555 && y < if srt { 2.680 } else { 2.734 });
                        assert!(list.iter().any(|centre| (z - centre).abs() < 0.14));
                        cards += 1;
                    }
                }
                assert_eq!(cards, 2 * list.len() * 2 * 4);
            }
        }
    }
    /// 문 위의 화면과 벽의 화면은 칸막이마다 셋, 천장에는 앞뒤로 넷이다. 의자보다 높고 통로에서 머리에 닿지 않는다.
    #[test]
    fn screens_clear_the_seats_and_the_aisle() {
        for (kind, srt) in [Kind::Middle, Kind::End, Kind::First].into_iter().flat_map(|k| [(k, false), (k, true)]) {
            let list = panels(kind, srt);
            assert_eq!(list.len(), 10);
            for ([x, y, _], _, [w, h]) in list {
                assert!(x.abs() + w / 2. + 0.026 < WALL);
                assert!(y - h / 2. > FLOOR + if x == 0. { 1.75 } else { 0.90 });
                if x == 0. {
                    // 화면의 바깥 테까지 천장 가운데 판 아래에 있다.
                    let ceiling = if srt { mix(3.280, 3.273, (w / 2. + 0.025) / 0.447) } else { 3.225 };
                    assert!(y + h / 2. + 0.025 < ceiling);
                }
            }
        }
    }
}
