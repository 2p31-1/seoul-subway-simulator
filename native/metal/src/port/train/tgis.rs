//! src/train/tgis.ts: train information monitors of the Seoul fleet. The
//! layouts follow photographs and cab films; docs/seoul-tgis.md lists each
//! train, its source and what is only an estimate. Every page is 512×340.
//! Equipment lamps have no simulated faults behind them.
use super::fleet::{TrainSpec, airport_car, metro_car};
use super::line5::line_five_collector;
use super::passenger_art::path;
pub use super::passenger_art::rect as rounded;
use crate::canvas::{Align, Baseline, Font, Ink, Pen, Stack, css};
use crate::js;
use crate::seoul::brake_blend::{BrakeBlend, compressor_car, is_motor};
use crate::seoul::changeover::{ChangeoverState, Notice, Power};
use std::borrow::Cow;

/// Height of the shared display texture, with a strip for the switch legends.
pub const DISPLAY_HEIGHT: f64 = 672.;
type Text = Cow<'static, str>;

/// What the driver's screens show.
#[derive(Clone, Copy)]
pub struct CabState<'a> {
    pub train: &'a TrainSpec,
    pub next: &'a str,
    pub destination: &'a str,
    pub number: &'a str,
    pub speed: f64,
    pub limit: f64,
    pub notch: f64,
    /// Whether the motors draw power, some time after the handle asks for it.
    pub drawing: bool,
    pub left: f64,
    pub right: f64,
    pub stopped: bool,
    pub remaining: f64,
    pub now: Option<f64>,
    pub ato: bool,
    pub brakes: Option<&'a BrakeBlend>,
    pub changeover: Option<&'a ChangeoverState>,
    pub signal: Option<&'static str>,
}
const WHITE: Ink = css("#f2f5f5");
const BLACK: Ink = css("#0b0c10");

/// `cabTime`: the time of day on a cab monitor.
pub fn cab_time(n: f64) -> String {
    let [h, m, s] = [n / 3600., n / 60. % 60., n % 60.].map(f64::floor);
    format!("{:02}:{:02}:{:02}", h % 24., m % 60., s % 60.)
}
pub fn handle(n: f64) -> Text {
    if n == -9. {
        "EB".into()
    } else if n < 0. {
        format!("B{}", -n).into()
    } else if n > 0. {
        format!("P{n}").into()
    } else {
        "N".into()
    }
}
/// `String(Math.round(v))`.
pub fn whole(v: f64) -> String {
    js::string(js::round(v))
}

const FACE: Stack = &["Rail", "Apple SD Gothic Neo", "Malgun Gothic", "Noto Sans KR", "sans-serif"];
#[allow(clippy::too_many_arguments)]
pub fn weighted(p: &Pen, s: impl AsRef<str>, x: f64, y: f64, size: f64, c: Ink, max: f64, align: Align, weight: u16) {
    p.set_font(Font::new(FACE, weight, size));
    p.set_text_align(align);
    p.set_text_baseline(Baseline::Middle);
    p.set_fill_style(c);
    p.fill_text(s.as_ref(), x, y, max);
}
pub fn text(p: &Pen, s: impl AsRef<str>, x: f64, y: f64, size: f64, c: Ink, max: f64) {
    weighted(p, s, x, y, size, c, max, Align::Center, 600);
}
pub fn text_left(p: &Pen, s: impl AsRef<str>, x: f64, y: f64, size: f64, c: Ink, max: f64) {
    weighted(p, s, x, y, size, c, max, Align::Left, 600);
}
pub fn text_right(p: &Pen, s: impl AsRef<str>, x: f64, y: f64, size: f64, c: Ink, max: f64) {
    weighted(p, s, x, y, size, c, max, Align::Right, 600);
}
/// The width a line of text may take unless the place is narrower.
pub const WIDE: f64 = 300.;
pub fn rect(p: &Pen, x: f64, y: f64, w: f64, h: f64, c: Ink) {
    rounded(p, x, y, w, h, c, 0.);
}
#[allow(clippy::too_many_arguments)]
pub fn boxed(p: &Pen, x: f64, y: f64, w: f64, h: f64, line: Ink, fill: Ink, t: f64) {
    rect(p, x, y, w, h, line);
    rect(p, x + t, y + t, w - 2. * t, h - 2. * t, fill);
}
#[allow(clippy::too_many_arguments)]
fn cell(p: &Pen, x: f64, y: f64, w: f64, h: f64, s: impl AsRef<str>, fill: Ink, c: Ink, size: f64) {
    rect(p, x, y, w, h, fill);
    text(p, s, x + w / 2., y + h / 2. + 1., size, c, w - 2.);
}
#[allow(clippy::too_many_arguments)]
fn framed(p: &Pen, x: f64, y: f64, w: f64, h: f64, s: impl AsRef<str>, line: Ink, fill: Ink, c: Ink, size: f64) {
    boxed(p, x, y, w, h, line, fill, 1.);
    text(p, s, x + w / 2., y + h / 2. + 1., size, c, w - 4.);
}
pub fn dot(p: &Pen, x: f64, y: f64, r: f64, c: Ink) {
    p.set_fill_style(c);
    p.begin_path();
    p.arc(x, y, r, 0., js::PI * 2.);
    p.fill();
}
#[allow(clippy::too_many_arguments)]
pub fn arc(p: &Pen, x: f64, y: f64, r: f64, c: Ink, width: f64, a: f64, b: f64) {
    p.set_stroke_style(c);
    p.set_line_width(width);
    p.begin_path();
    p.arc(x, y, r, a, b);
    p.stroke();
}
pub fn ring(p: &Pen, x: f64, y: f64, r: f64, c: Ink, width: f64) {
    arc(p, x, y, r, c, width, 0., js::PI * 2.);
}
pub fn line(p: &Pen, c: Ink, width: f64, points: &[[f64; 2]]) {
    p.set_stroke_style(c);
    p.set_line_width(width);
    p.begin_path();
    for [x, y] in points {
        p.line_to(*x, *y);
    }
    p.stroke();
}
fn across(p: &Pen, c: Ink, width: f64, [x, y]: [f64; 2], [u, v]: [f64; 2]) {
    line(p, c, width, &[[x, y], [u, v]]);
}
fn diamond(p: &Pen, x: f64, y: f64, r: f64, c: Ink) {
    path(p, c, &[x - r, y, x, y - r, x + r, y, x, y + r]);
}
pub fn round_rect(p: &Pen, x: f64, y: f64, w: f64, h: f64, corners: [f64; 4]) {
    p.begin_path();
    p.round_rect(x, y, w, h, corners);
}

// ---- What the pages say about the train ----

/// Percentages of the handle position. Eight brake steps, five of power.
pub fn powering(n: f64) -> f64 {
    if n > 0. { js::round(n / 5. * 100.) } else { 0. }
}
pub fn braking(n: f64) -> f64 {
    if n < 0. { js::min(100., js::round(-n / 8. * 100.)) } else { 0. }
}
fn opened(v: f64) -> bool {
    v > 0.01
}
fn cars(f: &TrainSpec) -> usize {
    f.count as usize
}
/// Position digits in the order of the consist.
pub fn car_digits(f: &TrainSpec) -> Vec<String> {
    let n = cars(f);
    if let Some(full) = car_numbers(f) {
        return full.iter().map(|s| s[1..2].to_owned()).collect();
    }
    (0..n)
        .map(|i| match f.code.as_str() {
            "KeX" => (i + 1).to_string(),
            "Ka" | "Kb" | "Kg" => if i > 0 { n - i } else { 0 }.to_string(),
            "K1" | "Kc" | "Kd" | "Kf" | "Kh" | "Ki" if i == n - 1 => "9".to_owned(),
            _ => i.to_string(),
        })
        .collect()
}
/// Four-digit numbers of the metropolitan sets, seen from the leading cab.
pub fn car_numbers(f: &TrainSpec) -> Option<Vec<String>> {
    if !matches!(f.code.as_bytes(), [b'K', b'2'..=b'9' | b'e']) {
        return None;
    }
    let last = cars(f) - 1;
    let name = |i: usize| {
        if f.code == "Ke" {
            return airport_car(&f.number, i as f64).to_owned();
        }
        let position = if f.number[1..].starts_with('0') { i } else { last - i };
        metro_car(f, i as f64).unwrap_or_else(|| format!("{}{position}{}", &f.number[..1], &f.number[2..]))
    };
    Some((0..=last).map(name).collect())
}
fn collector(f: &TrainSpec, i: usize) -> bool {
    f.wire > 0. && if f.code == "K5" { line_five_collector(&f.number, i as f64) } else { i % 3 == 1 && i < cars(f) - 1 }
}
/// Auxiliary converters stand beside the compressors.
fn auxiliary(n: usize, i: usize) -> bool {
    compressor_car(n, i)
}
/// Traction is cut in a dead section, and until the supply is selected again.
fn unpowered(s: &CabState) -> bool {
    s.changeover.is_some_and(|c| c.neutral || c.traction_blocked)
}
fn regen(s: &CabState, i: usize) -> f64 {
    s.brakes.and_then(|b| b.cars.get(i)).map_or(0., |c| c.regen)
}
fn pressure(s: &CabState, i: usize) -> f64 {
    s.brakes.and_then(|b| b.cars.get(i)).map_or(0., |c| c.bc)
}
fn reservoir(s: &CabState, i: usize) -> f64 {
    s.brakes.and_then(|b| b.cars.get(i)).map_or(900., |c| c.mr)
}
/// The real page only says "정상" here. While a brake acts the same cell gives
/// the electric share of a motor car, or the cylinder pressure in kPa.
fn inverter(s: &CabState, i: usize) -> Text {
    let regen = regen(s, i);
    if unpowered(s) {
        "OFF".into()
    } else if regen > 0. {
        format!("{}%", js::string(js::max(1., js::round(regen * 100.)))).into()
    } else {
        "정상".into()
    }
}
fn cylinder(s: &CabState, i: usize) -> Text {
    let bc = pressure(s, i);
    if bc >= 0.5 { whole(bc).into() } else { "정상".into() }
}
fn signalling(s: &CabState) -> &'static str {
    match s.changeover {
        Some(c) => c.signal.name(),
        None => s.signal.unwrap_or(match s.train.code.as_str() {
            "K2" => "ATP",
            "K1" | "Kc" | "Kd" | "Kf" | "Kh" => "ATS",
            "Ki" => "ATP",
            _ => "ATC",
        }),
    }
}
fn clock(s: &CabState) -> String {
    s.now.map(cab_time).unwrap_or_default()
}
fn percent(v: f64) -> String {
    format!("{} %", js::string(v))
}
fn or_dash(v: f64) -> String {
    if v != 0. { js::string(v) } else { "-".into() }
}
fn notice(s: &CabState) -> Option<String> {
    s.changeover.filter(|c| c.notice != Notice::None).map(|c| c.notice.to_string())
}
fn any_open(s: &CabState) -> bool {
    opened(s.left) || opened(s.right)
}
/// A motor car which draws or returns power.
fn live(s: &CabState, i: usize) -> bool {
    !unpowered(s) && (s.drawing || regen(s, i) > 0.)
}

#[derive(Clone, Copy)]
struct Look {
    panel: Ink,
    line: Ink,
    open: Ink,
    shut: Ink,
    ok: Ink,
    ink: Ink,
}
#[allow(clippy::too_many_arguments)]
fn doors(p: &Pen, k: &Look, s: &CabState, x: f64, y: f64, dx: f64, h: f64, side: f64, gap: f64) {
    let n = s.train.doors.len();
    for i in 0..cars(s.train) {
        let u = x + i as f64 * dx;
        let w = (dx - gap) / n as f64;
        rect(p, u, y, dx - gap, h, k.line);
        for j in 0..n {
            let edge = if j == n - 1 { 2. } else { 1. };
            rect(p, u + j as f64 * w + 1., y + 1., w - edge, h - 2., if opened(side) { k.open } else { k.shut });
        }
    }
}
fn pantographs(p: &Pen, s: &CabState, x: f64, y: f64, dx: f64, c: Ink, r: f64) {
    for i in (0..cars(s.train)).filter(|i| collector(s.train, *i)) {
        for d in [-1., 1.] {
            diamond(p, x + dx * (i as f64 + 0.5) + d * (r + 1.) - 1., y, r, c);
        }
    }
}
#[allow(clippy::too_many_arguments)]
fn wheels(p: &Pen, s: &CabState, x: f64, y: f64, dx: f64, plain: Ink, motor: Ink, r: f64) {
    for i in 0..cars(s.train) {
        for t in [0.2, 0.78] {
            dot(p, x + dx * (i as f64 + t), y, r, if is_motor(s.train, i) { motor } else { plain });
        }
    }
}
/// One row of equipment. Cars without a value stay blank.
#[allow(clippy::too_many_arguments)]
fn row(p: &Pen, k: &Look, s: &CabState, x: f64, y: f64, dx: f64, h: f64, size: f64, value: impl Fn(usize) -> Option<Text>) {
    for i in 0..cars(s.train) {
        let Some(v) = value(i) else { continue };
        let (u, w) = (x + i as f64 * dx, dx - 1.5);
        if v == "OFF" {
            framed(p, u, y, w, h, v, k.line, k.panel, WHITE, size);
        } else {
            cell(p, u, y, w, h, v, k.ok, k.ink, size);
        }
    }
}
fn fine(shown: bool) -> Option<Text> {
    shown.then(|| "정상".into())
}
/// Auxiliary supply: converters joined by the extension line and its contactors.
#[allow(clippy::too_many_arguments)]
fn supply(p: &Pen, k: &Look, s: &CabState, x: f64, y: f64, dx: f64, h: f64, size: f64) {
    let n = cars(s.train);
    let at: Vec<f64> = (0..n).filter(|i| auxiliary(n, *i)).map(|i| i as f64).collect();
    for pair in at.windows(2) {
        let a = x + pair[0] * dx + dx - 2.;
        let b = x + pair[1] * dx;
        let mid = (a + b) / 2.;
        across(p, WHITE, 1., [a, y + h / 2.], [b, y + h / 2.]);
        boxed(p, mid - 4., y + 1., 8., h - 2., WHITE, k.panel, 1.5);
    }
    row(p, k, s, x, y, dx, h, size, |i| fine(auxiliary(n, i)));
}
fn compressors(s: &CabState, i: usize, rest: &'static str) -> Option<Text> {
    auxiliary(cars(s.train), i).then(|| if s.brakes.is_some_and(|b| b.compressor) { "가동" } else { rest }.into())
}
fn legend(p: &Pen, k: &Look, x: f64, y: f64, size: f64) {
    text(p, "열림", x - 24., y, size, WHITE, WIDE);
    boxed(p, x - 10., y - 5., 8., 10., k.line, k.open, 1.);
    text(p, "닫힘", x + 16., y, size, WHITE, WIDE);
    boxed(p, x + 30., y - 5., 8., 10., k.line, k.shut, 1.);
}
#[allow(clippy::too_many_arguments)]
fn checks(p: &Pen, names: &[&str], first: bool, x: f64, y: f64, w: f64, dy: f64, size: f64) {
    for (i, name) in names.iter().enumerate() {
        let v = y + i as f64 * dy;
        text_left(p, name, x, v, size, WHITE, w - 20.);
        boxed(p, x + w - 16., v - 4.5, 13., 9., WHITE, if first && i == 0 { css("#ef4b45") } else { BLACK }, 1.5);
    }
}
/// Label and value pairs inside a header box.
#[derive(Clone, Copy)]
struct Pairs {
    x: f64,
    y: f64,
    w: f64,
    dy: f64,
    size: f64,
    label: Ink,
    value: Ink,
    cut: f64,
}
fn pairs(p: &Pen, a: Pairs, rows: &[(&str, &str)]) {
    for (i, (label, value)) in rows.iter().enumerate() {
        let y = a.y + i as f64 * a.dy;
        text_left(p, label, a.x, y, a.size, a.label, a.w * a.cut);
        text_right(p, value, a.x + a.w, y, a.size, a.value, a.w * (1. - a.cut) - 3.);
    }
}
const PLAIN: Pairs = Pairs { x: 0., y: 0., w: 0., dy: 0., size: 0., label: WHITE, value: WHITE, cut: 0.42 };
fn warning(s: &CabState) -> Ink {
    match s.changeover {
        Some(c) if c.neutral => css("#ffb63e"),
        Some(c) if c.traction_blocked => css("#ff6e5c"),
        _ => css("#ffda4b"),
    }
}

// ---- Lines 2 to 5: "D001 운전 정보" of the replacement stock ----
/// Set 288 (line 2) and set 316 (line 3).
pub fn metro_page(p: &Pen, s: &CabState) {
    let k = Look {
        panel: css("#0c1018"),
        line: css("#8c9cb4"),
        open: css("#79e279"),
        shut: css("#46526e"),
        ok: css("#79e279"),
        ink: css("#12301c"),
    };
    let teal = css("#6fc6c8");
    let f = s.train;
    let n = cars(f);
    rect(p, 0., 0., 512., 340., k.panel);
    for (x, w) in [(3., 69.), (73., 135.), (209., 164.), (374., 61.)] {
        boxed(p, x, 4., w, 52., teal, k.panel, 1.5);
    }
    text(p, whole(s.speed), 37., 26., 32., WHITE, 62.);
    text(p, "km/h", 56., 48., 10., WHITE, WIDE);
    let head = Pairs { x: 78., y: 14., w: 124., dy: 16., size: 11.5, ..PLAIN };
    pairs(p, head, &[("시       간 :", &clock(s)), ("열차번호 :", s.number), ("종 착 역 :", s.destination)]);
    let mode = if s.ato { "ATO".to_owned() } else { format!("{} 수동", signalling(s)) };
    let order = format!("P {} %   B {} %", js::string(powering(s.notch)), js::string(braking(s.notch)));
    pairs(p, Pairs { x: 214., w: 154., ..head }, &[("다 음 역 :", s.next), ("운전모드 :", &mode), ("역 행 / 제 동 :", &order)]);
    checks(p, &["비상", "보안", "주차", "화재"], s.notch == -9., 378., 11., 56., 12.7, 10.5);
    boxed(p, 437., 4., 72., 52., css("#a9b9dc"), k.panel, 3.);
    text(p, if s.stopped { "정차" } else { "운행" }, 473., 24., 17., css("#cfdcf5"), 62.);
    let limit = if s.limit != 0. { format!("제한 {}", js::string(s.limit)) } else { String::new() };
    text(p, limit, 473., 43., 12., css("#ffda4b"), 62.);
    text_left(p, "D001", 5., 62., 8.5, WHITE, 60.);
    text_left(p, "운전 정보", 5., 71., 9., WHITE, 60.);
    let x = 112.;
    let dx = 376. / n as f64;
    let names = car_numbers(f).unwrap_or_else(|| car_digits(f));
    pantographs(p, s, x, 63., dx, WHITE, 4.);
    let shell = css("#f0f2f2");
    for (i, name) in names.iter().enumerate() {
        let (u, w) = (x + i as f64 * dx, dx - 2.);
        if i == 0 {
            path(p, shell, &[u, 86., u, 79., u + 7., 70., u + w, 70., u + w, 86.]);
        } else if i == n - 1 {
            path(p, shell, &[u, 70., u + w - 7., 70., u + w, 79., u + w, 86., u, 86.]);
        } else {
            rect(p, u, 70., w, 16., shell);
        }
        text(p, name, u + w / 2., 79., 12., css("#1b2028"), w - 3.);
    }
    wheels(p, s, x, 90., dx, WHITE, css("#4fce74"), 2.5);
    doors(p, &k, s, x, 95., dx, 21., s.right, 3.);
    doors(p, &k, s, x, 136., dx, 21., s.left, 3.);
    let side = |name: &str, y: f64| text_right(p, name, 100., y, 11., WHITE, 92.);
    text_right(p, "PSD", 86., 81., 11., WHITE, 40.);
    boxed(p, 90., 75., 6., 12., k.line, k.shut, 1.);
    diamond(p, x - 8., 81., 3.5, css("#ffd838"));
    side("우측", 106.);
    side("출입문", 126.);
    side("좌측", 147.);
    side("ADBS", 166.);
    legend(p, &k, 293., 166., 11.);
    let brace = css("#d8d2bf");
    line(p, brace, 2., &[[48., 82.], [27., 82.], [27., 166.], [68., 166.]]);
    line(p, brace, 2., &[[48., 181.], [33., 181.], [33., 294.], [48., 294.]]);
    let y = |i: f64| 175. + 15.6 * i;
    let h = 14.;
    for (i, name) in
        ["ATP/ATO", "V V V F", "제동장치", "S I V", "H V A C", "주공기압축기", "화재경보", "객실인터폰"].into_iter().enumerate()
    {
        side(name, y(i as f64) + h / 2. + 1.);
    }
    let lilac = css("#a9b4e0");
    row(p, &k, s, x, y(0.), dx, h, 10.5, |i| fine(i == 0));
    rect(p, x + (n - 1) as f64 * dx, y(0.), dx - 1.5, h, lilac);
    row(p, &k, s, x, y(1.), dx, h, 10.5, |i| is_motor(f, i).then(|| inverter(s, i)));
    row(p, &k, s, x, y(2.), dx, h, 10.5, |i| Some(cylinder(s, i)));
    supply(p, &k, s, x, y(3.), dx, h, 10.5);
    row(p, &k, s, x, y(4.), dx, h, 10.5, |_| Some("25".into()));
    text(p, "℃", 500., y(4.) + h / 2., 10., WHITE, WIDE);
    row(p, &Look { ok: lilac, ..k }, s, x, y(5.), dx, h, 10.5, |i| compressors(s, i, "정지"));
    row(p, &k, s, x, y(6.), dx, h, 10.5, |_| fine(true));
    row(p, &k, s, x, y(7.), dx, h, 10.5, |_| fine(true));
    rect(p, 14., 302., 484., 7., css("#e8e3da"));
    for (u, name) in [(16., "고장정보"), (83., "상태정보"), (150., "출고전검사"), (362., "고압/제동"), (431., "서비스기기")] {
        framed(p, u, 313., 66., 24., name, css("#8fd3c0"), css("#23796c"), WHITE, 12.5);
    }
    if let Some(notice) = notice(s) {
        cell(p, 220., 313., 138., 24., notice, warning(s), BLACK, 12.5);
    }
}

// ---- Line 9 and the airport line: "D001 운전일반" ----
pub fn general_page(p: &Pen, s: &CabState, airport: bool) {
    let or = |a: &'static str, b: &'static str| if airport { css(a) } else { css(b) };
    let k = Look {
        panel: or("#1b1c1e", "#08090d"),
        line: css("#e6eaea"),
        open: or("#8fc93a", "#3fe06a"),
        shut: or("#1b1c1e", "#08090d"),
        ok: or("#8fc93a", "#3fdc62"),
        ink: css("#11331c"),
    };
    let cyan = css("#53b9c4");
    let f = s.train;
    let n = cars(f);
    let blue = or("#3b62b8", "#1d5fe6");
    rect(p, 0., 0., 512., 340., k.panel);
    for (x, w) in [(0., 80.), (80., 102.), (182., 117.), (299., 93.), (392., 51.), (443., 69.)] {
        boxed(p, x, 1., w, 46., cyan, k.panel, 1.);
    }
    rect(p, 1., 2., 78., 44., if s.ato || !airport { blue } else { k.panel });
    text(p, if s.ato { "자동" } else { "수동" }, 40., 25., 25., if airport { WHITE } else { css("#f8e58a") }, 72.);
    framed(p, 0., 47., 80., 20., if airport { "주 ATC" } else { "ATC 2" }, cyan, k.panel, WHITE, 12.);
    let head = Pairs { x: 84., y: 11., w: 94., dy: 13.5, size: 11.5, ..PLAIN };
    let value = if airport { css("#f4ee57") } else { WHITE };
    pairs(p, Pairs { value, ..head }, &[("시각:", &clock(s)), ("열차번호:", s.number), ("차량번호:", &f.number)]);
    pairs(p, Pairs { x: 186., w: 109., ..head }, &[("출입문:", "수동/수동"), ("종착역:", s.destination), ("다음역:", s.next)]);
    let limit = format!("{} km", or_dash(s.limit));
    let orders = [("역행:", &*percent(powering(s.notch))), ("제동:", &percent(braking(s.notch))), ("목표속도:", &limit)];
    pairs(p, Pairs { x: 303., w: 86., cut: 0.55, ..head }, &orders);
    checks(p, &["비상", "보안", "주차"], s.notch == -9., 396., 11., 47., 13.5, 11.);
    checks(p, &["강제완해", "연장급전", "승객경보"], false, 447., 11., 65., 13.5, 11.);
    framed(p, 443., 47., 69., 20., format!("{} km/h", whole(s.speed)), cyan, k.panel, WHITE, 12.);
    text_left(p, "D001 운전일반", 83., 55., 10.5, WHITE, 110.);
    let x = if airport { 130. } else { 150. };
    let long = if airport { 270. } else { 252. };
    let dx = long / n as f64;
    path(p, css("#f0dc3e"), &[x - 20., 79., x - 7., 71., x - 7., 87.]);
    pantographs(p, s, x, 64., dx, WHITE, 4.);
    p.set_fill_style(css("#f0f3f3"));
    round_rect(p, x, 70., n as f64 * dx, 18., [9., 9., 0., 0.]);
    p.fill();
    for (i, name) in car_digits(f).iter().enumerate() {
        let i = i as f64;
        if i > 0. {
            across(p, css("#1c1e22"), 1., [x + i * dx, 70.], [x + i * dx, 88.]);
        }
        text(p, name, x + (i + 0.5) * dx, 80., 14., css("#16181c"), dx - 3.);
    }
    wheels(p, s, x, 91., dx, WHITE, k.ok, 2.5);
    doors(p, &k, s, x, 96., dx, 19., s.left, 2.);
    doors(p, &k, s, x, 125., dx, 19., s.right, 2.);
    let right = x + n as f64 * dx + 20.;
    text(p, "좌측", right, 106., 12., WHITE, WIDE);
    text(p, "우측", right, 135., 12., WHITE, WIDE);
    text(p, "출입문(      )", x - 54., 121., 12., WHITE, 90.);
    text(p, "BS", x - 39., 121., 12., css("#e8403c"), WIDE);
    legend(p, &k, x + n as f64 * dx / 2. - 6., 153., 11.);
    let names = if airport {
        ["ADBS", "ATO", "C / I", "제동장치", "보조전원장치", "공기압축기", "승객경보", "화재경보"]
    } else {
        ["ADBS", "P S D", "A T O", "V V V F", "제동장치", "보조전원장치", "공기압축기", "화재경보"]
    };
    let y = |i: usize| 163. + (i as f64 - 1.) * if airport { 16.5 } else { 17.5 };
    let h = if airport { 14. } else { 15. };
    for (i, name) in names.into_iter().enumerate() {
        text_right(p, name, x - 14., if i > 0 { y(i) + h / 2. + 1. } else { 153. }, 11.5, WHITE, 110.);
    }
    // The airport page has no row for the platform doors.
    let from = if airport { 1 } else { 2 };
    if !airport {
        let fill = if s.stopped && any_open(s) { k.open } else { k.panel };
        for i in 0..n {
            boxed(p, x + i as f64 * dx, y(1) + 3., dx - 2., 9., WHITE, fill, 1.);
        }
    }
    row(p, &k, s, x, y(from), dx, h, 11., |i| match i {
        0 => Some(if s.ato { "정상" } else { "OFF" }.into()),
        _ => fine(i == n - 1),
    });
    row(p, &k, s, x, y(from + 1), dx, h, 11., |i| is_motor(f, i).then(|| inverter(s, i)));
    row(p, &k, s, x, y(from + 2), dx, h, 11., |i| Some(cylinder(s, i)));
    supply(p, &k, s, x, y(from + 3), dx, h, 11.);
    row(p, &k, s, x, y(from + 4), dx, h, 11., |i| compressors(s, i, "OFF").or_else(|| (!airport).then(|| "OFF".into())));
    if airport {
        for i in 0..n {
            boxed(p, x + i as f64 * dx, y(6), dx - 2., h, css("#7e8588"), k.panel, 1.);
        }
    }
    row(p, &k, s, x, y(7), dx, h, 11., |_| fine(true));
    if airport {
        let station = format!("{}{}", if s.stopped { "정차역  " } else { "다음역  " }, s.next);
        cell(p, 0., 281., 512., 20., station, css("#a4c93a"), css("#20260f"), 14.);
    } else {
        across(p, WHITE, 1.5, [4., 298.], [508., 298.]);
    }
    let (top, tall) = if airport { (303., 35.) } else { (308., 28.) };
    for (u, name) in GENERAL_KEYS {
        framed(p, u, top, 69., tall, name, css("#9fbcf0"), blue, WHITE, 12.5);
    }
}
pub const GENERAL_KEYS: [(f64, &str); 6] =
    [(0., "고장정보"), (70., "상태정보"), (140., "출고전검사"), (210., "검수모드"), (372., "고압/제동"), (442., "서비스기기")];

// ---- Lines 6 and 7: the colour panel of the first SMRT stock. Line 8 keeps
// the older amber one with the same arrangement. ----
pub fn rapid_page(p: &Pen, s: &CabState) {
    let k = Look {
        panel: css("#17131f"),
        line: css("#e9ecf0"),
        open: css("#4fe57a"),
        shut: css("#17131f"),
        ok: css("#56e07c"),
        ink: css("#0f3a1d"),
    };
    let blue = css("#3d5fd0");
    let yellow = css("#f3e34d");
    let f = s.train;
    let n = cars(f);
    rect(p, 0., 0., 512., 340., k.panel);
    line(p, WHITE, 1.5, &[[3., 2.], [3., 58.], [78., 58.], [78., 2.]]);
    across(p, WHITE, 1.5, [3., 42.], [78., 42.]);
    text(p, if s.ato { "A" } else { "M" }, 40., 22., 33., yellow, 60.);
    text(p, "주 ATC", 40., 51., 11., yellow, 60.);
    rect(p, 80., 2., 108., 42., blue);
    rect(p, 190., 2., 104., 42., blue);
    rect(p, 330., 2., 108., 42., blue);
    let head = Pairs { x: 84., y: 9., w: 100., dy: 13., size: 11.5, ..PLAIN };
    pairs(p, head, &[("시각:", &clock(s)), ("다음역:", s.next), ("종착역:", s.destination)]);
    let orders = [
        ("역행:", &*format!("{}%", js::to_fixed(powering(s.notch), 2))),
        ("제동:", &format!("{}%", js::to_fixed(braking(s.notch), 2))),
        ("주간제어:", &handle(s.notch)),
    ];
    pairs(p, Pairs { x: 194., w: 96., ..head }, &orders);
    for (i, name) in ["비상", "보안", "주차"].into_iter().enumerate() {
        let fill = if i == 0 && s.notch == -9. { css("#e8453f") } else { blue };
        framed(p, 296., 2. + i as f64 * 14., 32., 13., name, WHITE, fill, WHITE, 10.);
    }
    let state = [("속도:", &*format!("{} km/h", whole(s.speed))), ("ATC 코드:", &or_dash(s.limit)), ("열차번호:", s.number)];
    pairs(p, Pairs { x: 334., cut: 0.5, ..head }, &state);
    line(p, WHITE, 1.5, &[[440., 46.], [508., 46.], [508., 2.]]);
    text(p, format!("차량: {}", f.number), 472., 56., 11., yellow, 72.);
    text_left(p, "D001", 84., 54., 9.5, WHITE, 40.);
    text(p, "일반 화면", 134., 54., 12.5, WHITE, WIDE);
    let x = 116.;
    let dx = 304. / n as f64;
    diamond(p, x - 12., 79., 6., WHITE);
    pantographs(p, s, x, 64., dx, WHITE, 5.);
    p.set_fill_style(css("#f4f6f6"));
    round_rect(p, x, 70., n as f64 * dx - 3., 17., [9., 9., 0., 0.]);
    p.fill();
    for (i, name) in car_digits(f).iter().enumerate() {
        text(p, name, x + (i as f64 + 0.5) * dx - 1., 79., 13., css("#1b1a24"), dx - 6.);
    }
    wheels(p, s, x, 89., dx, css("#17131f"), css("#3aa860"), 2.);
    doors(p, &k, s, x, 94., dx, 20., s.right, 4.);
    doors(p, &k, s, x, 126., dx, 20., s.left, 4.);
    let left = |name: &str, y: f64| text_left(p, name, 8., y, 11.5, WHITE, 94.);
    left("출입문", 98.);
    text(p, "(오른쪽)", 84., 105., 11., WHITE, WIDE);
    left("DSBS", 116.);
    text(p, "(왼쪽)", 84., 137., 11., WHITE, WIDE);
    ring(p, 26., 132., 5.5, WHITE, 1.5);
    legend(p, &k, x + n as f64 * dx / 2., 156., 11.);
    for (i, name) in ["ATO", "TWC", "VVVF (SM)", "제동장치", "보조 전원장치", "공기압축기", "승객 경보"].into_iter().enumerate() {
        left(name, 170. + 18.6 * i as f64);
    }
    let h = 15.5;
    let at = |i: f64| 162. + 18.6 * i;
    let off = |i: f64| row(p, &k, s, x, at(i), dx, h, 10.5, |j| (j == n - 1).then(|| "OFF".into()));
    let first = if s.ato { k } else { Look { ok: css("#efd95a"), ..k } };
    row(p, &first, s, x, at(0.), dx, h, 10.5, |i| (i == 0).then(|| if s.ato { "정상" } else { "수동" }.into()));
    off(0.);
    row(p, &k, s, x, at(1.), dx, h, 10.5, |i| fine(i == 0));
    off(1.);
    row(p, &k, s, x, at(2.), dx, h, 10.5, |i| is_motor(f, i).then(|| inverter(s, i)));
    row(p, &k, s, x, at(3.), dx, h, 10.5, |i| Some(cylinder(s, i)));
    supply(p, &k, s, x, at(4.), dx, h, 10.5);
    row(p, &k, s, x, at(5.), dx, h, 10.5, |i| compressors(s, i, "OFF"));
    row(p, &k, s, x, at(6.), dx, h, 10.5, |_| Some("OFF".into()));
    cell(p, 434., 106., 74., 27., if s.stopped { "정차" } else { "운행" }, css("#56e07c"), css("#123c1d"), 15.);
    framed(p, 434., 134., 74., 27., "고압 정보", css("#9db0f0"), blue, WHITE, 12.);
    framed(p, 434., 162., 74., 27., "제동 정보", css("#9db0f0"), blue, WHITE, 12.);
    across(p, WHITE, 1.5, [4., 297.], [508., 297.]);
    for (u, name) in [(116., "검수 메뉴"), (199., "출고전 시험"), (282., "상태확인"), (402., "로그 오프")] {
        framed(p, u, 304., 82., 31., name, css("#c3cff7"), blue, WHITE, 13.);
    }
}
pub fn amber_page(p: &Pen, s: &CabState) {
    let back = css("#26262c");
    let amber = css("#f2c62e");
    let dim = css("#d9c98c");
    let ink = css("#3b2f0a");
    let f = s.train;
    let n = cars(f);
    rect(p, 0., 0., 512., 340., back);
    line(p, dim, 1.3, &[[84., 2.], [84., 72.], [2., 72.]]);
    across(p, dim, 1.3, [2., 56.], [84., 56.]);
    across(p, dim, 1.3, [84., 52.], [430., 52.]);
    line(p, dim, 1.3, &[[430., 2.], [430., 60.], [510., 60.]]);
    text(p, if s.ato { "A" } else { "M" }, 42., 30., 36., dim, 60.);
    text(p, "주 ATC", 42., 65., 11.5, amber, 70.);
    let head = Pairs { x: 92., y: 12., w: 152., dy: 14., size: 13., label: amber, value: dim, ..PLAIN };
    pairs(p, head, &[("시각:", &clock(s)), ("다음역:", s.next), ("종착역:", s.destination)]);
    let order = if s.notch != 0. { handle(s.notch) } else { "-".into() };
    pairs(p, Pairs { x: 268., ..head }, &[("요구량:", &order), ("ATC 코드:", &or_dash(s.limit)), ("열차번호:", s.number)]);
    text(p, if s.notch == -9. { "비상제동" } else { "" }, 470., 31., 15., amber, 74.);
    text(p, "D001", 102., 62., 10.5, dim, WIDE);
    text(p, "일반 화면", 150., 62., 13., amber, WIDE);
    let x = 106.;
    let dx = 330. / n as f64;
    let y = 82.;
    path(
        p,
        amber,
        &[x - 22., y + 8., x - 14., y + 2., x - 14., y + 6., x - 7., y + 6., x - 7., y + 10., x - 14., y + 10., x - 14., y + 14.],
    );
    let end = x + n as f64 * dx;
    line(p, dim, 1.3, &[[x, y + 17.], [x + 9., y], [end - 9., y], [end, y + 17.], [x, y + 17.]]);
    pantographs(p, s, x, y - 7., dx, amber, 6.);
    for (i, name) in car_digits(f).iter().enumerate() {
        let i = i as f64;
        if i > 0. {
            across(p, dim, 1.3, [x + i * dx, y], [x + i * dx, y + 17.]);
        }
        text(p, name, x + (i + 0.5) * dx, y + 9., 12., dim, WIDE);
    }
    for i in 0..n {
        for t in [0.16, 0.84] {
            let u = x + dx * (i as f64 + t);
            if is_motor(f, i) {
                dot(p, u, y + 20., 2.4, amber);
            } else {
                ring(p, u, y + 20., 2.2, dim, 1.);
            }
        }
    }
    let u = |i: usize| x + (i as f64 + 0.5) * dx - 16.;
    for (row, side) in [s.right, s.left].into_iter().enumerate() {
        for i in 0..n {
            let (a, b) = (u(i), 107. + row as f64 * 22.);
            boxed(p, a, b, 33., 17., dim, if opened(side) { amber } else { back }, 1.3);
            if !opened(side) {
                for j in [1., 2., 3.] {
                    across(p, dim, 1.3, [a + j * 8.2, b], [a + j * 8.2, b + 17.]);
                }
            }
        }
    }
    text_left(p, "객실출입문", 8., 115., 13., amber, 80.);
    text_left(p, "(DSBS)", 22., 133., 12., dim, 70.);
    boxed(p, 451., 95., 7., 14., dim, amber, 1.);
    text(p, ": 열림", 482., 103., 12., amber, WIDE);
    boxed(p, 451., 114., 7., 14., dim, back, 1.);
    text(p, ": 닫힘", 482., 122., 12., amber, WIDE);
    for (i, name) in ["ATO", "TWC", "VVVF", "제동장치", "SIV", "COMP  MAIN"].into_iter().enumerate() {
        let (size, c) = if i == 3 { (13., amber) } else { (12., dim) };
        text_left(p, name, 8., 163. + 20. * i as f64, size, c, 88.);
    }
    let mark = |i: usize, j: f64, value: &str| {
        if value == "OFF" {
            framed(p, u(i), 155. + 20. * j, 33., 15., value, dim, back, dim, 10.5);
        } else {
            cell(p, u(i), 155. + 20. * j, 33., 16., if value == "정상" { "" } else { value }, amber, ink, 12.);
        }
    };
    let last = n - 1;
    mark(0, 0., if s.ato { "정상" } else { "OFF" });
    mark(0, 1., "정상");
    mark(last, 0., "OFF");
    mark(last, 1., "OFF");
    for i in 0..n {
        if is_motor(f, i) {
            mark(i, 2., &inverter(s, i));
        }
        mark(i, 3., &cylinder(s, i));
        if let Some(pump) = compressors(s, i, "OFF") {
            mark(i, 4., "정상");
            mark(i, 5., if pump == "OFF" { "OFF" } else { "정상" });
        }
    }
    let mid = x + n as f64 * dx / 2.;
    across(p, dim, 1.3, [u(0) + 34., 243.], [mid - 5., 243.]);
    across(p, dim, 1.3, [mid + 5., 243.], [u(last) - 1., 243.]);
    across(p, dim, 1.3, [mid - 5., 238.], [mid - 5., 248.]);
    across(p, dim, 1.3, [mid + 5., 238.], [mid + 5., 248.]);
    across(p, dim, 1.3, [4., 282.], [508., 282.]);
    for (a, b, c) in [(104., "유지보수", "메뉴"), (176., "출고전", "시험"), (248., "상태", "확인"), (392., "로그", "오프")] {
        boxed(p, a, 289., 66., 46., css("#f5dc2f"), back, 3.);
        text(p, b, a + 33., 303., 13., dim, 58.);
        text(p, c, a + 33., 320., 13., dim, 58.);
    }
}

// ---- KORAIL ----
fn voltage(s: &CabState) -> (&'static str, &'static str) {
    match s.changeover {
        Some(c) if c.power != Power::Ac => ("DC", if c.neutral { "0" } else { "1.5" }),
        Some(c) if c.neutral => ("AC", "0"),
        _ => ("AC", "25"),
    }
}
/// "운전상태" of 331910 on the Gyeongui line and of the trainers for VVVF sets.
pub fn korail_page(p: &Pen, s: &CabState) {
    let back = css("#15161b");
    let blue = css("#2f8fe0");
    let pink = css("#f2a6dc");
    let grey = css("#d8d3cc");
    let f = s.train;
    let n = cars(f);
    let (kind, volts) = voltage(s);
    rect(p, 0., 0., 512., 340., back);
    rect(p, 0., 0., 512., 28., css("#1f9be8"));
    path(p, css("#4fb2f2"), &[90., 0., 120., 0., 104., 28., 74., 28.]);
    path(p, css("#4fb2f2"), &[390., 0., 420., 0., 404., 28., 374., 28.]);
    text(p, "운전상태", 42., 15., 16., WHITE, 76.);
    text(p, heading(s), 240., 15., 16., WHITE, 250.);
    text(p, clock(s), 460., 15., 17., WHITE, 96.);
    text(p, format!("{kind}  {volts} KV"), 50., 42., 15., grey, 92.);
    text(p, &f.number, 50., 60., 15., css("#d9c98a"), 92.);
    text(p, "출 입 문", 50., 83., 20., grey, 92.);
    text(p, "차량별 동작", 50., 106., 16., grey, 92.);
    let x = 112.;
    let dx = 304. / n as f64;
    for (i, name) in car_digits(f).iter().enumerate() {
        let u = x + i as f64 * dx;
        let a = if i == 0 { 6. } else { 0. };
        let b = if i == n - 1 { 6. } else { 0. };
        path(p, grey, &[u, 66., u, 48. + a, u + a, 48., u + dx - 2. - b, 48., u + dx - 2., 48. + b, u + dx - 2., 66.]);
        rect(p, u + 3., 51., dx - 8., 12., back);
        text(p, name, u + dx / 2. - 1., 58., 13., grey, dx - 8.);
        if collector(f, i) {
            for d in [-1., 1.] {
                path(p, WHITE, &[u + dx / 2. + d * 6. - 5., 46., u + dx / 2. + d * 6. + 3., 46., u + dx / 2. + d * 6. - 1., 38.]);
            }
        }
        let fill = |side: f64| if opened(side) { back } else { pink };
        boxed(p, u, 71., dx - 3., if opened(s.left) { 14. } else { 15. }, pink, fill(s.left), 1.5);
        boxed(p, u, 86., dx - 3., 15., pink, fill(s.right), 1.5);
        if opened(s.left) {
            text(p, "열림", u + dx / 2. - 1., 79., 11., pink, dx - 6.);
        }
        if opened(s.right) {
            text(p, "열림", u + dx / 2. - 1., 94., 11., pink, dx - 6.);
        }
        if !is_motor(f, i) {
            continue;
        }
        // Filled while the motor car draws or returns power.
        let on = live(s, i);
        if on {
            dot(p, u + dx / 2. - 1., 118., 10., pink);
        }
        ring(p, u + dx / 2. - 1., 118., 10., if on { pink } else { WHITE }, 3.);
    }
    // The page for brake tests lists cylinder pressure by car. Show that row
    // only while air acts.
    if let Some(b) = s.brakes.filter(|b| b.cars.iter().any(|c| c.bc >= 0.5)) {
        text(p, "BC압력(kPa)", 50., 145., 14., grey, 96.);
        for (i, c) in b.cars.iter().enumerate() {
            text(p, whole(c.bc), x + i as f64 * dx + dx / 2. - 1., 145., 15., WHITE, dx - 3.);
        }
    }
    let edge = css("#d6ecff");
    for (i, name) in ["모 터", "PWM", "VVVF", "SIV"].into_iter().enumerate() {
        framed(p, 430., 40. + i as f64 * 29., 78., 28., name, edge, blue, WHITE, 17.);
    }
    let y = 168.;
    boxed(p, 4., y - 8., 84., 18., grey, back, 1.5);
    text(p, "속도 / 제어", 46., y + 2., 13., grey, 78.);
    boxed(p, 4., y + 12., 504., 84., grey, back, 1.5);
    across(p, grey, 1.5, [4., y + 54.], [508., y + 54.]);
    framed(p, 5., y + 13., 84., 41., "속 도", grey, blue, WHITE, 18.);
    framed(p, 5., y + 55., 84., 40., "NOTCH", grey, blue, WHITE, 18.);
    text_right(p, format!("{} ㎞", whole(s.speed)), 226., y + 34., 25., WHITE, 126.);
    let emergency = s.notch == -9.;
    let notch = if emergency {
        "EB".to_owned()
    } else if s.notch != 0. {
        format!("{}{}.0", if s.notch > 0. { "P" } else { "B" }, js::string(s.notch.abs()))
    } else {
        "OFF".to_owned()
    };
    text_right(p, notch, 190., y + 76., 24., if emergency { css("#ff5c4d") } else { WHITE }, 100.);
    framed(p, 232., y + 13., 84., 41., signalling(s), grey, blue, WHITE, 18.);
    framed(p, 232., y + 55., 84., 40., "열차번호", grey, blue, WHITE, 17.);
    text_left(p, if s.limit != 0. { js::string(s.limit) } else { "Y".into() }, 330., y + 34., 22., css("#ffe07a"), 60.);
    text_left(p, s.number, 330., y + 76., 19., WHITE, 84.);
    text_right(p, format!("행선 {}", s.destination), 502., y + 70., 14., WHITE, 88.);
    text_right(p, clock(s), 502., y + 86., 14., WHITE, 88.);
    if let Some(notice) = notice(s) {
        cell(p, 4., 268., 504., 24., notice, warning(s), BLACK, 16.);
    } else if emergency {
        cell(p, 4., 268., 100., 24., "비상제동", css("#c4342e"), WHITE, 15.);
        cell(p, 108., 268., 86., 24., "체 결", css("#c4342e"), WHITE, 15.);
    }
    for (i, name) in ["운전", "차량", "고장", "시험", "", "제동", "기기", "서비스"].into_iter().enumerate() {
        let fill = if name.is_empty() { css("#f2f2f2") } else { css("#3f86d8") };
        framed(p, i as f64 * 64., 298., 63., 38., name, css("#cfe6ff"), fill, WHITE, 16.);
    }
}
fn heading(s: &CabState) -> String {
    format!("{}{}", s.next, if s.stopped { " 정차" } else { " 방면" })
}
/// "312x16" when new, and a sister set whose emergency notice was open.
pub fn korail_new_page(p: &Pen, s: &CabState) {
    let back = css("#33373d");
    let teal = css("#7aa9a6");
    let green = css("#86e04c");
    let f = s.train;
    let n = cars(f);
    let (kind, volts) = voltage(s);
    let emergency = s.notch == -9.;
    let k = Look {
        panel: back,
        line: css("#b9c0c4"),
        open: css("#ffe23c"),
        shut: css("#e59bea"),
        ok: green,
        ink: css("#17310e"),
    };
    rect(p, 0., 0., 512., 340., back);
    text_left(p, clock(s), 6., 12., 15., WHITE, 130.);
    boxed(p, 3., 22., 136., 19., teal, back, 1.);
    text_left(p, "가선전압", 8., 32., 12.5, WHITE, 60.);
    text_right(p, format!("{kind}  {volts} kV"), 134., 32., 13., WHITE, 70.);
    boxed(p, 3., 42., 136., 19., teal, back, 1.);
    text_left(p, "다음역", 8., 52., 12.5, WHITE, 60.);
    text_right(p, s.next, 134., 52., 13., WHITE, 84.);
    text_left(p, "차량번호", 8., 72., 12., WHITE, 60.);
    text_left(p, &f.number, 64., 72., 12.5, WHITE, 70.);
    for (x, w) in [(140., 62.), (202., 62.), (264., 96.)] {
        boxed(p, x, 3., w, 58., teal, back, 1.);
    }
    text(p, signalling(s), 171., 13., 11.5, css("#d8d2c4"), 56.);
    cell(p, 143., 21., 56., 37., or_dash(s.limit), css("#f2e64a"), css("#26240c"), 25.);
    text(p, handle(s.notch), 233., 33., 28., css("#efeadd"), 56.);
    text(p, whole(s.speed), 306., 30., 34., WHITE, 70.);
    text(p, "km/h", 341., 52., 11., WHITE, WIDE);
    let (state, fill) = if emergency {
        ("비상", css("#f2553f"))
    } else if s.notch < 0. {
        ("제동", css("#e8a63a"))
    } else if s.notch > 0. {
        ("역행", css("#3f9e55"))
    } else {
        ("타행", css("#59626a"))
    };
    cell(p, 361., 3., 58., 58., state, fill, WHITE, 20.);
    cell(p, 420., 3., 89., 17., if s.ato { "자동운전" } else { "수동운전" }, green, css("#1f3a10"), 12.);
    text(p, if s.stopped { "정차 중" } else { "운행 중" }, 464., 41., 15., WHITE, 84.);
    across(p, teal, 1., [3., 83.], [509., 83.]);
    let x = 100.;
    let dx = 372. / n as f64;
    pantographs(p, s, x, 88., dx, WHITE, 4.);
    p.set_fill_style(css("#efeec4"));
    round_rect(p, x, 94., n as f64 * dx, 20., [9., 9., 2., 2.]);
    p.fill();
    p.set_fill_style(css("#a6ee62"));
    round_rect(p, x, 94., dx, 20., [9., 0., 0., 2.]);
    p.fill();
    for (i, name) in car_digits(f).iter().enumerate() {
        let i = i as f64;
        if i > 0. {
            across(p, css("#9c9c84"), 1., [x + i * dx, 94.], [x + i * dx, 114.]);
        }
        text(p, name, x + (i + 0.5) * dx, 103., 13., css("#33352a"), dx - 4.);
        rect(p, x + i * dx + dx * 0.2, 110., dx * 0.6, 4., css("#3f4148"));
    }
    doors(p, &k, s, x, 119., dx, 19., s.left, 1.);
    doors(p, &k, s, x, 139., dx, 19., s.right, 1.);
    text(p, "출입문", 50., 125., 14., WHITE, 86.);
    cell(p, 10., 136., 80., 20., if any_open(s) { "열림" } else { "닫힘" }, css("#5fb3e8"), css("#fff27a"), 15.);
    text(p, "좌", 485., 129., 12., WHITE, WIDE);
    text(p, "우", 485., 149., 12., WHITE, WIDE);
    let side = |name: &str, y: f64| text_right(p, name, 94., y, 13.5, WHITE, 86.);
    side("추진장치", 181.);
    side("제동장치", 206.);
    side("보조전원", 231.);
    for i in (0..n).filter(|i| is_motor(f, *i)) {
        let u = x + (i as f64 + 0.5) * dx;
        let live = live(s, i);
        if live {
            dot(p, u, 181., 9., green);
        }
        ring(p, u, 181., 9., if live { green } else { WHITE }, 2.);
    }
    row(p, &k, s, x, 198., dx, 16., 12., |i| Some(if pressure(s, i) >= 0.5 { cylinder(s, i) } else { "".into() }));
    across(p, css("#aab0b6"), 1.5, [x + dx / 2., 231.], [x + (n as f64 - 0.5) * dx, 231.]);
    for i in (0..n).filter(|i| auxiliary(n, *i)) {
        cell(p, x + i as f64 * dx + 1., 223., dx - 3., 16., "SIV", css("#5a93dc"), WHITE, 11.5);
    }
    across(p, teal, 1., [3., 247.], [509., 247.]);
    text_left(p, "열차번호", 8., 259., 13., WHITE, 60.);
    text_left(p, s.number, 72., 259., 14., WHITE, 90.);
    text(p, "행선지", 300., 259., 13., WHITE, 60.);
    text_left(p, s.destination, 334., 259., 14., WHITE, 170.);
    let (message, fill) = match notice(s) {
        Some(notice) => (notice, warning(s)),
        None => (format!("{}{}", if s.stopped { "정차역 " } else { "다음역 " }, s.next), css("#7fd63e")),
    };
    cell(p, 3., 271., 506., 20., message, fill, css("#1d300f"), 14.);
    for (i, name) in
        ["고장정보", "상태정보", "출고검사", "기기정보", "차상신호", "비상조치", "냉난방", "서비스"].into_iter().enumerate()
    {
        framed(p, 2. + i as f64 * 63.6, 293., 63., 44., name, css("#c4d8f4"), css("#4378c4"), WHITE, 13.5);
    }
    if !emergency {
        return;
    }
    boxed(p, 96., 112., 300., 126., css("#ffb9a5"), css("#f2664c"), 2.);
    text(p, "비상제동 체결", 246., 152., 25., WHITE, 270.);
    framed(p, 208., 192., 76., 30., "확인", WHITE, css("#4c4f58"), WHITE, 15.);
}

// ---- Rotem monitors with an outlined consist: Shinbundang, Incheon 2 ----
/// "운전일반" of the D000 series. The three light metros have no published
/// page and take this one, as an estimate.
pub fn capsule_page(p: &Pen, s: &CabState) {
    let back = css("#1f2430");
    let cyan = css("#2aa6cf");
    let blue = css("#2a5cb8");
    let red = css("#e8352f");
    let lime = css("#62e06a");
    let f = s.train;
    let n = cars(f);
    let names = car_numbers(f);
    let digits = car_digits(f);
    rect(p, 0., 0., 512., 340., back);
    cell(p, 2., 2., 42., 24., "운전", css("#c9342e"), WHITE, 14.);
    cell(p, 2., 27., 42., 20., if s.ato { "자동" } else { "수동" }, cyan, WHITE, 13.);
    text_left(p, "열차번호", 50., 15., 12., WHITE, 54.);
    text_left(p, s.number, 106., 15., 14., lime, 70.);
    text(p, "운전일반", 256., 14., 20., WHITE, 110.);
    text_right(p, clock(s), 506., 14., 18., WHITE, 110.);
    cell(p, 46., 29., 34., 18., "보안", css("#4a5263"), WHITE, 12.);
    cell(p, 82., 29., 34., 18., "비상", if s.notch == -9. { red } else { css("#4a5263") }, WHITE, 12.);
    text(p, "출입문", 142., 33., 10.5, WHITE, WIDE);
    text(p, if any_open(s) { "열림" } else { "닫힘" }, 142., 45., 11., lime, WIDE);
    text(p, "다음역", 194., 38., 12., WHITE, 40.);
    text_left(p, s.next, 217., 38., 14., lime, 84.);
    text(p, "속도", 318., 33., 11., WHITE, WIDE);
    text(p, "km/h", 318., 45., 10., WHITE, WIDE);
    text_right(p, whole(s.speed), 366., 39., 22., css("#3fc0f0"), 46.);
    cell(p, 376., 29., 52., 18., "제한속도", css("#c9342e"), WHITE, 11.5);
    text_right(p, or_dash(s.limit), 504., 39., 21., css("#ff5a4f"), 60.);
    let x = 74.;
    let dx = 404. / n as f64;
    let short = n < 4;
    let height = if short { 40. } else { 34. };
    let y = 66.;
    p.set_stroke_style(WHITE);
    p.set_line_width(2.5);
    round_rect(p, x - 26., y, n as f64 * dx + 52., height, [24., 24., 6., 6.]);
    p.stroke();
    path(p, css("#e8ecec"), &[x - 42., y + 18., x - 32., y + 10., x - 32., y + 26.]);
    let door = |side: f64| if opened(side) { css("#ffd23a") } else { cyan };
    for i in 0..n {
        let u = x + i as f64 * dx;
        let role = match i {
            0 if short => "Mc1",
            _ if short => "Mc2",
            0 => "Tc1",
            _ if i == n - 1 => "Tc2",
            _ if !is_motor(f, i) => "T",
            _ if i % 2 == 1 => "M1",
            _ => "M2",
        };
        text(p, role, u + dx / 2., 58., 11.5, WHITE, WIDE);
        boxed(p, u + 2., y + 4., dx - 4., height - 8., css("#c9d6e4"), back, 1.5);
        for j in 0..f.doors.len() {
            let w = (dx - 10.) / f.doors.len() as f64;
            let a = u + 5. + j as f64 * w;
            rect(p, a, y + 3., w - 3., 6., door(s.left));
            rect(p, a, y + height - 9., w - 3., 6., door(s.right));
        }
        let name = names.as_ref().map_or_else(|| set_number(f, &digits[i]), |n| n[i].clone());
        text(p, name, u + dx / 2., y + height / 2. + 1., 15., WHITE, dx - 8.);
        if collector(f, i) {
            let a = u + dx * 0.62;
            line(p, css("#ff5a4f"), 2.5, &[[a, y - 9.], [a + 7., y - 5.], [a, y - 1.]]);
        }
    }
    text_left(p, "출입문", 6., 113., 12., WHITE, 60.);
    cell(p, 4., 122., 62., 24., "운전상태", blue, WHITE, 13.);
    let label = |name: &str, y: f64| text_left(p, name, 6., y, 12., WHITE, 62.);
    label("추진명령", 160.);
    text_right(p, percent(powering(s.notch)), 62., 176., 16., WHITE, 54.);
    label("제동명령", 196.);
    text_right(p, percent(braking(s.notch)), 62., 212., 16., if s.notch < 0. { css("#ff7ce8") } else { WHITE }, 54.);
    label("신호장치", 231.);
    label("보조전원", 248.);
    label("공기압축기", 265.);
    label("H V A C", 282.);
    for i in 0..n {
        let u = x + i as f64 * dx + dx * 0.18;
        let w = dx * 0.64;
        if is_motor(f, i) {
            let power = if unpowered(s) {
                0.
            } else if s.notch > 0. {
                powering(s.notch)
            } else {
                -js::round(regen(s, i) * 100.)
            };
            cell(p, u, 130., w, 16., "HSCB", cyan, WHITE, 12.);
            cell(p, u, 147., w, 16., "INV", cyan, WHITE, 12.);
            cell(p, u, 164., w, 17., format!("{}%", js::string(power)), cyan, WHITE, 13.);
        }
        // Brake cylinder pressure in bar, as on the real page.
        cell(p, u, 190., w, 17., bar(s, i), cyan, WHITE, 14.);
        if i == 0 || i == n - 1 {
            let (fill, ink) = if i > 0 { (cyan, WHITE) } else { (css("#dff3fa"), back) };
            cell(p, u, 224., w, 15., "VOBC", fill, ink, 12.);
        }
        if let Some(pump) = compressors(s, i, "정지") {
            cell(p, u, 241., w, 15., "SIV", cyan, WHITE, 12.);
            framed(p, u, 258., w, 14., pump, css("#6b788e"), back, WHITE, 11.);
        }
        cell(p, u, 275., w, 15., "24", cyan, WHITE, 12.);
    }
    text(p, "정상", 400., 214., 10., WHITE, WIDE);
    rect(p, 412., 210., 9., 8., cyan);
    text(p, "불량", 438., 214., 10., WHITE, WIDE);
    rect(p, 450., 210., 9., 8., red);
    rect(p, 0., 294., 512., 17., css("#1c5f74"));
    text_left(p, format!("메시지:  {}", heading(s)), 6., 303., 13., css("#ffd98a"), 480.);
    for (u, w, name) in [(2., 72., "고장정보"), (76., 72., "상태정보"), (150., 72., "서비스기기"), (338., 72., "검수정보"), (412., 98., "도움말")] {
        framed(p, u, 314., w, 24., name, css("#8fb4ee"), blue, WHITE, 13.);
    }
}
fn bar(s: &CabState, i: usize) -> String {
    js::to_fixed(pressure(s, i) / 100., 1)
}
/// The number of a car from its position digit.
fn set_number(f: &TrainSpec, digit: &str) -> String {
    format!("{}{digit}{}", &f.number[..1], &f.number[2..])
}
/// Incheon 2, "운전" page with a column of equipment under each car.
pub fn pair_page(p: &Pen, s: &CabState) {
    let back = css("#17181c");
    let cyan = css("#2f9fd8");
    let pale = css("#dfe8f2");
    let red = css("#d64a42");
    let f = s.train;
    let n = cars(f);
    let digits = car_digits(f);
    let open = any_open(s);
    rect(p, 0., 0., 512., 340., back);
    cell(p, 2., 2., 54., 30., "운전", css("#e8edf4"), css("#26499c"), 18.);
    cell(p, 2., 33., 54., 17., if s.ato { "자동" } else { "수동" }, css("#8fc3ea"), css("#10233c"), 12.);
    text(p, "운 전 화 면", 212., 15., 20., WHITE, 190.);
    text_right(p, clock(s), 506., 15., 19., WHITE, 120.);
    rect(p, 58., 33., 452., 17., css("#5a4f58"));
    text(p, s.number, 96., 42., 13., WHITE, 70.);
    let (state, fill) = if open { ("열림", css("#ffd23a")) } else { ("닫힘", css("#77b52e")) };
    cell(p, 140., 33., 60., 17., state, fill, css("#14240a"), 12.);
    text(p, format!("{} km/h", whole(s.speed)), 244., 42., 15., css("#c8f03e"), 80.);
    cell(p, 290., 33., 74., 17., "DC 750V", red, WHITE, 12.);
    cell(p, 366., 33., 68., 17., if s.notch == -9. { "비상제동".into() } else { handle(s.notch) }, css("#e2703a"), WHITE, 12.);
    let limit = if s.limit != 0. { format!("{} km/h", js::string(s.limit)) } else { "-".into() };
    cell(p, 436., 33., 74., 17., limit, red, WHITE, 12.);
    let x = 104.;
    let dx = 232. / n as f64;
    let y = 62.;
    p.set_stroke_style(pale);
    p.set_line_width(4.);
    round_rect(p, x - 14., y, n as f64 * dx + 22., 38., [18.; 4]);
    p.stroke();
    path(p, css("#d6e23a"), &[x - 38., y + 19., x - 24., y + 10., x - 24., y + 28.]);
    let door = |side: f64| if opened(side) { css("#ffd23a") } else { cyan };
    for i in 0..n {
        let u = x + i as f64 * dx;
        let w = dx - 6.;
        boxed(p, u, y + 5., w, 28., pale, css("#24324e"), 1.5);
        text(p, set_number(f, &digits[i]), u + w / 2., y + 20., 16., WHITE, w - 8.);
        for j in 0..f.doors.len() {
            let v = w / f.doors.len() as f64;
            rect(p, u + 3. + j as f64 * v, y + 6., v - 6., 5., door(s.left));
            rect(p, u + 3. + j as f64 * v, y + 27., v - 6., 5., door(s.right));
        }
        let a = u + w / 2. - 34.;
        rect(p, a - 3., 112., 74., 184., css("#0f6f62"));
        let power = if s.notch > 0. { powering(s.notch) } else { -js::round(regen(s, i) * 100.) };
        let column = ["HSCB", "INV 1", "INV 2", &percent(power), "VOBC", "SIV", &bar(s, i), "24"];
        for (j, v) in column.into_iter().enumerate() {
            cell(p, a, 114. + j as f64 * 22.7, 68., 21., v, if j % 2 == 1 { css("#3fb0e2") } else { cyan }, WHITE, 13.);
        }
    }
    for (j, name) in
        ["차단기", "추진장치", "", "추진/회생", "신호장치", "보조전원", "제동 (bar)", "실내온도"].into_iter().enumerate()
    {
        let c = if matches!(j, 3 | 6) { css("#f08be8") } else { WHITE };
        text_left(p, name, 8., 125. + j as f64 * 22.7, 13., c, 84.);
    }
    let facts = [
        ("다음역", s.next),
        ("종착역", s.destination),
        ("추진명령", &percent(powering(s.notch))),
        ("제동명령", &percent(braking(s.notch))),
        ("MR", &format!("{} kPa", whole(reservoir(s, 0)))),
    ];
    pairs(p, Pairs { x: 358., y: 126., w: 146., dy: 30., size: 14.5, label: css("#c9d4e2"), ..PLAIN }, &facts);
    rect(p, 2., 299., 508., 9., css("#f1efe6"));
    let (edge, key) = (css("#bcd6f6"), css("#4f83c8"));
    for (i, name) in ["고장정보", "상태정보", "냉난방", "서비스"].into_iter().enumerate() {
        framed(p, 2. + i as f64 * 75., 311., 73., 27., name, edge, key, WHITE, 14.);
    }
    framed(p, 420., 311., 90., 27., "검수정보", edge, key, WHITE, 14.);
}

// ---- Incheon 1, 1000 series ----
pub fn incheon_page(p: &Pen, s: &CabState) {
    let back = css("#16171a");
    let yellow = css("#f0d23c");
    let edge = css("#5fa6dc");
    let green = css("#58d62e");
    let red = css("#ff5d4c");
    let f = s.train;
    let n = cars(f);
    let k = Look {
        panel: back,
        line: css("#cfd6da"),
        open: red,
        shut: css("#2aa0ae"),
        ok: css("#e8eaf6"),
        ink: css("#25304e"),
    };
    rect(p, 0., 0., 512., 340., back);
    for (x, w) in [(2., 60.), (62., 172.), (234., 78.), (312., 198.)] {
        boxed(p, x, 2., w, 44., edge, back, 2.);
    }
    text(p, if s.ato { "A" } else { "M" }, 32., 25., 34., yellow, 52.);
    let head = Pairs { x: 68., y: 11., w: 160., dy: 13., size: 12.5, label: yellow, value: yellow, ..PLAIN };
    pairs(p, head, &[("시  각", &clock(s)), ("열차번호", s.number), ("다 음 역", s.next)]);
    text(p, "속도", 273., 12., 12., yellow, WIDE);
    text(p, format!("{} km/h", whole(s.speed)), 273., 31., 17., yellow, 72.);
    let state = [("주간제어", &*handle(s.notch)), ("ATC 속도", &or_dash(s.limit)), ("종 착 역", s.destination)];
    pairs(p, Pairs { x: 318., w: 134., ..head }, &state);
    let brown = css("#4a3034");
    cell(p, 458., 6., 24., 17., "비상", if s.notch == -9. { css("#ff3b30") } else { brown }, WHITE, 10.);
    cell(p, 484., 6., 24., 17., "보안", brown, WHITE, 10.);
    cell(p, 458., 26., 50., 16., if s.stopped { "정차" } else { "운행" }, css("#5c4a80"), WHITE, 11.);
    framed(p, 2., 48., 60., 17., "주 ATC", edge, back, yellow, 11.5);
    text(p, "D001", 84., 57., 12., yellow, WIDE);
    text(p, "운전 화면", 256., 57., 15., yellow, WIDE);
    let x = 92.;
    let dx = 408. / n as f64;
    pantographs(p, s, x, 69., dx, css("#d8e6b0"), 4.);
    diamond(p, x - 12., 86., 7., WHITE);
    for (i, name) in car_digits(f).iter().enumerate() {
        let u = x + i as f64 * dx;
        rect(p, u, 76., dx - 1., 20., green);
        text(p, name, u + dx / 2., 87., 15., css("#0d3a08"), dx - 6.);
    }
    doors(p, &k, s, x, 101., dx, 13., s.right, 8.);
    doors(p, &k, s, x, 117., dx, 13., s.left, 8.);
    let label = |name: &str, y: f64| text_left(p, name, 6., y, 12.5, yellow, 82.);
    label("우측문", 108.);
    label("좌측문", 124.);
    label("제동상태", 142.);
    label("제동통압", 158.);
    label("회    생", 174.);
    for i in 0..n {
        let (u, w) = (x + i as f64 * dx, dx - 6.);
        let (bc, regen) = (pressure(s, i), regen(s, i));
        let (state, fill) = if bc >= 0.5 || regen > 0. { ("체결", red) } else { ("완해", green) };
        cell(p, u, 135., w, 14., state, fill, back, 11.);
        cell(p, u, 151., w, 14., whole(bc), css("#2f8f2a"), WHITE, 12.);
        if is_motor(f, i) {
            cell(p, u, 167., w, 14., format!("{}%", whole(regen * 100.)), yellow, back, 11.5);
        } else {
            boxed(p, u, 167., w, 14., css("#7a6a3a"), back, 1.);
        }
    }
    for (i, name) in ["A T C", "V V V F", "제동장치", "S I V", "공기압축"].into_iter().enumerate() {
        label(name, 197. + 17. * i as f64);
    }
    let y = |i: f64| 190. + 17. * i;
    row(p, &k, s, x, y(0.), dx - 1., 14., 11., |i| fine(i == 0 || i == n - 1));
    row(p, &k, s, x, y(1.), dx - 1., 14., 11., |i| is_motor(f, i).then(|| if unpowered(s) { "OFF" } else { "정상" }.into()));
    row(p, &k, s, x, y(2.), dx - 1., 14., 11., |_| fine(true));
    supply(p, &k, s, x, y(3.), dx - 1., 14., 11.);
    row(p, &k, s, x, y(4.), dx - 1., 14., 11., |i| compressors(s, i, "정지"));
    for (u, w, name) in [(6., 92., "고장 정보"), (176., 92., "차량 상태"), (388., 118., "출고전 점검")] {
        framed(p, u, 284., w, 50., name, css("#c8e8f8"), css("#4aa3d4"), WHITE, 16.);
    }
}

// ---- GTX-A, "운전 정보" ----
pub fn express_page(p: &Pen, s: &CabState) {
    let back = css("#15171c");
    let blue = css("#2453c8");
    let grey = css("#aeb8c4");
    let slate = css("#2c3442");
    let f = s.train;
    let n = cars(f);
    let k = Look { panel: back, line: grey, open: css("#ffd23a"), shut: slate, ok: css("#2f6fd8"), ink: WHITE };
    rect(p, 0., 0., 512., 340., back);
    text(p, "운 전 정 보", 256., 15., 19., WHITE, 180.);
    text_right(p, clock(s), 504., 15., 17., WHITE, 110.);
    across(p, grey, 1., [3., 28.], [509., 28.]);
    let head = Pairs { x: 8., y: 40., w: 150., dy: 16., size: 13., label: grey, ..PLAIN };
    pairs(p, head, &[("열차번호", s.number), ("종 착 역", s.destination)]);
    pairs(p, Pairs { x: 182., ..head }, &[("다 음 역", s.next), ("운전모드", if s.ato { "ATO" } else { "ETCS 수동" })]);
    let orders = format!("{} / {} %", js::string(powering(s.notch)), js::string(braking(s.notch)));
    let limit = if s.limit != 0. { format!("{} km/h", js::string(s.limit)) } else { "-".into() };
    pairs(p, Pairs { x: 356., w: 148., cut: 0.5, ..head }, &[("추진 / 제동", &orders), ("제한속도", &limit)]);
    across(p, grey, 1., [3., 67.], [509., 67.]);
    let x = 66.;
    let dx = 436. / n as f64;
    let y = 92.;
    text_left(p, "가선전압", 6., 78., 12., grey, 60.);
    text_right(p, if unpowered(s) { "0.0 kV" } else { "25.0 kV" }, 504., 78., 14., WHITE, 70.);
    let end = x + n as f64 * dx;
    line(p, WHITE, 2., &[[x, y + 20.], [x + 12., y], [end - 12., y], [end, y + 20.], [x, y + 20.]]);
    for (i, name) in car_digits(f).iter().enumerate() {
        let a = i as f64;
        if i > 0 {
            across(p, WHITE, 1.5, [x + a * dx, y], [x + a * dx, y + 20.]);
        }
        let kind = if i == 0 || i == n - 1 {
            "TC"
        } else if is_motor(f, i) {
            "M"
        } else {
            "T"
        };
        text(p, format!("{kind}{name}{}", &f.number[2..]), x + (a + 0.5) * dx, y + 11., 12.5, WHITE, dx - 10.);
        if collector(f, i) {
            line(p, WHITE, 1.5, &[[x + (a + 0.35) * dx, y], [x + (a + 0.5) * dx, y - 7.], [x + (a + 0.65) * dx, y]]);
        }
    }
    doors(p, &k, s, x, 118., dx, 13., s.left, 5.);
    doors(p, &k, s, x, 134., dx, 13., s.right, 5.);
    for (y, name) in [
        (125., "좌측문"),
        (141., "우측문"),
        (166., "추진제어"),
        (186., "제동압력"),
        (206., "회생제동"),
        (226., "보조전원"),
        (246., "공기압축"),
        (266., "냉난방"),
    ] {
        text_left(p, name, 6., y, 12., grey, 56.);
    }
    for i in 0..n {
        let (u, w) = (x + i as f64 * dx, dx - 5.);
        if is_motor(f, i) {
            let (state, fill): (Text, Ink) = if unpowered(s) {
                ("차단".into(), css("#b03a34"))
            } else if s.notch > 0. {
                (format!("{}%", js::string(powering(s.notch))).into(), k.ok)
            } else {
                ("정상".into(), k.ok)
            };
            cell(p, u, 158., w, 16., state, fill, WHITE, 12.);
            boxed(p, u, 198., w, 16., grey, back, 1.);
            rect(p, u + 1., 199., (w - 2.) * js::min(1., regen(s, i)), 14., css("#3fa66a"));
            text(p, format!("{}%", whole(regen(s, i) * 100.)), u + w / 2., 207., 12., WHITE, WIDE);
        }
        cell(p, u, 178., w, 16., bar(s, i), if pressure(s, i) >= 0.5 { css("#a8722a") } else { slate }, WHITE, 12.5);
        cell(p, u, 258., w, 16., "24 ℃", slate, WHITE, 11.5);
    }
    row(p, &k, s, x, 218., dx - 3.5, 16., 12., |i| fine(auxiliary(n, i)));
    row(p, &Look { ok: slate, ..k }, s, x, 238., dx - 3.5, 16., 12., |i| compressors(s, i, "정지"));
    across(p, grey, 1., [3., 281.], [509., 281.]);
    text_left(p, heading(s), 8., 292., 13.5, css("#ffd98a"), 480.);
    for (i, name) in ["운전정보", "고장정보", "차량상태", "제동정보", "공조정보", "서비스", "검수"].into_iter().enumerate() {
        let fill = if i > 0 { blue } else { css("#4f86f0") };
        framed(p, 3. + i as f64 * 72.6, 304., 71., 32., name, css("#7fa2ee"), fill, WHITE, 13.5);
    }
}

/// The monitor each train carries.
pub fn train_monitor(p: &Pen, s: &CabState) {
    match s.train.code.as_str() {
        "K2" | "K3" | "K4" | "K5" => metro_page(p, s),
        "K6" | "K7" => rapid_page(p, s),
        "K8" => amber_page(p, s),
        "K9" => general_page(p, s, false),
        "Ke" | "KeX" => general_page(p, s, true),
        "K1" if s.train.number.starts_with("312") => korail_new_page(p, s),
        "Ki" => korail_new_page(p, s),
        "K1" | "Kc" | "Kd" | "Kf" | "Kh" => korail_page(p, s),
        "Ka" => incheon_page(p, s),
        "Kb" => pair_page(p, s),
        "Ko" => express_page(p, s),
        _ => capsule_page(p, s),
    }
}
