//! src/train/metro-display.ts. Displays on Seoul Metro cabs. Coordinates are
//! screen pixels, separate from the physical panel geometry. Position always
//! uses the timetable's station ordering, never the rotated Line 2 player route.
use super::fleet::TrainSpec;
use super::passenger_art::{WHITE as PALE, label, rect};
use crate::canvas::{Ink, Pen, css, rgba};
use crate::js;
use crate::seoul::brake_blend::BrakeBlend;
use crate::seoul::changeover::{ChangeoverState, Notice, Power, Signal};
use crate::seoul::dispatch::CabDisplay;
use crate::seoul::stock::stock;
use std::borrow::Cow;

type Text = Cow<'static, str>;
/// Sets with the wide desk of Seoul Metro lines 2 to 8.
pub fn metro_desk(code: &str) -> bool {
    matches!(code.as_bytes(), [b'K', b'2'..=b'8', ..])
}
const WHITE: Ink = css("#f4f7fa");
const INK: Ink = css("#16263a");
const CYAN: Ink = css("#80dffc");
const GOLD: Ink = css("#ffda4b");
const GREEN: Ink = css("#87f443");

fn time(n: f64) -> String {
    let [h, m, s] = [n / 3600., n / 60. % 60., n % 60.].map(f64::floor);
    format!("{:02}:{:02}:{:02}", h % 24., m % 60., s % 60.)
}
/// `cabTime`: the time of day on a cab monitor.
pub fn cab_time(n: f64) -> String {
    time(n)
}
fn booked(n: f64) -> Text {
    if n != 0. { time(n).into() } else { "—".into() }
}
fn handle(n: f64) -> Text {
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
/// The web's defaults of `label`: 620 wide, weight 700.
fn plain(p: &Pen, s: impl AsRef<str>, x: f64, y: f64, size: f64, c: Ink) {
    label(p, s, x, y, size, c, 620., 700., false);
}
fn within(p: &Pen, s: impl AsRef<str>, x: f64, y: f64, size: f64, c: Ink, max: f64) {
    label(p, s, x, y, size, c, max, 700., false);
}
fn disc(p: &Pen, x: f64, y: f64, r: f64, c: Ink) {
    p.set_fill_style(c);
    p.begin_path();
    p.arc(x, y, r, 0., js::PI * 2.);
    p.fill();
}
fn stroke(p: &Pen, c: Ink, width: f64, points: &[[f64; 2]]) {
    p.set_stroke_style(c);
    p.set_line_width(width);
    p.begin_path();
    for [x, y] in points {
        p.line_to(*x, *y);
    }
    p.stroke();
}

// The switch legends describe the selected circuit, even while coasting
// through a dead section. They are not a measurement of catenary voltage.
/// Reuse this part of the TGIS strip on the adjacent switch panel.
pub const SWITCH_REGION: [f64; 4] = [4., 296., 208., 40.];
/// Only refresh the cab atlas once per 5 m when the train is coasting.
fn approach_distance(s: &ChangeoverState) -> Option<f64> {
    (s.distance.is_finite() && s.distance > 0.).then(|| 5. * (s.distance / 5.).ceil())
}
/// What the drawings below depend on. Draw again when it changes.
pub type ChangeoverKey = (Power, Signal, bool, bool, Notice, Option<f64>);
pub fn changeover_key(s: &ChangeoverState) -> ChangeoverKey {
    (s.power, s.signal, s.neutral, s.traction_blocked, s.notice, approach_distance(s))
}
fn warning_fill(s: &ChangeoverState) -> Ink {
    if s.neutral {
        css("#ffb63e")
    } else if s.traction_blocked {
        css("#ff6e5c")
    } else {
        GOLD
    }
}
pub fn changeover_strip(p: &Pen, s: Option<&ChangeoverState>) {
    let [x, y, w, h] = SWITCH_REGION;
    rect(p, 0., y - 2., 512., 340. - y + 2., css("#101c2a"), 0.);
    let neutral = s.is_some_and(|s| s.neutral);
    for (i, mode) in ["AC", "DC", "ATS", "ATC"].into_iter().enumerate() {
        let selected = s.is_some_and(|s| s.power.name() == mode || s.signal.name() == mode);
        let color = if i >= 2 { CYAN } else if neutral { css("#ffbb51") } else { css("#81eeb1") };
        let i = i as f64;
        rect(p, x + i * w / 4., y, w / 4. - 2., h, if selected { color } else { css("#283d4b") }, 2.);
        within(p, mode, x + i * w / 4. + w / 8. - 1., y + h / 2. + 1., 22., if selected { INK } else { css("#a0aec3") }, w / 4. - 6.);
    }
    if let Some(s) = s.filter(|s| s.notice != Notice::None) {
        rect(p, 215., y, 293., h, warning_fill(s), 0.);
        within(p, s.notice.to_string(), 362., y + h / 2. + 1., 23., INK, 286.);
    } else {
        for (i, tab) in ["종합", "차량", "출입문", "설정"].into_iter().enumerate() {
            let x = i as f64 * 74.;
            rect(p, 215. + x, y, 72., h, if i > 0 { css("#374760") } else { css("#16669c") }, 0.);
            within(p, tab, 251. + x, y + h / 2. + 1., 18., WHITE, 69.);
        }
    }
}
pub fn changeover_alert(p: &Pen, s: &ChangeoverState, metro: bool) {
    if s.notice == Notice::None {
        return;
    }
    let distance = approach_distance(s).map(|d| format!("{d} m"));
    let warning = if s.neutral {
        "절연구간"
    } else if s.traction_blocked {
        "역행 차단"
    } else if s.required_signal() != s.signal {
        "신호 전환"
    } else {
        "절환 예고"
    };
    if metro {
        rect(p, 0., 0., 512., 28., warning_fill(s), 0.);
        within(p, s.notice.to_string(), 195., 15., 22., INK, 370.);
        within(p, distance.as_deref().unwrap_or(warning), 447., 15., 22., INK, 122.);
    } else {
        rect(p, 6., 7., 110., 74., warning_fill(s), 4.);
        within(p, warning, 61., 27., 22., INK, 104.);
        within(p, distance.as_deref().unwrap_or("확인"), 61., 60., 27., INK, 104.);
    }
}

pub fn metro_speed(p: &Pen, speed: f64, limit: f64, notch: f64, open: bool, display: Option<&CabDisplay>) {
    let ato = display.is_some_and(|d| d.ato);
    rect(p, 0., 0., 512., 340., css("#d7e7e8"), 0.);
    rect(p, 0., 0., 512., 27., css("#40778c"), 0.);
    plain(p, "운행 정보", 65., 15., 17., PALE);
    plain(p, if ato { "ATO" } else { "수동" }, 273., 15., 17., GOLD);
    plain(p, display.map_or(String::new(), |d| time(d.now)), 437., 15., 20., PALE);
    let (cx, cy) = (139., 155.);
    p.save();
    p.translate(cx, cy);
    p.scale(1., 0.77);
    p.translate(-cx, -cy);
    disc(p, cx, cy, 122., css("#8a9ea8"));
    disc(p, cx, cy, 117., css("#f3f6f3"));
    let point = |v: f64, r: f64| {
        let a = js::PI * (0.75 + js::min(v, 120.) / 80.);
        [cx + js::cos(a) * r, cy + js::sin(a) * r]
    };
    for i in js::through(0., 120., 2.) {
        let major = i % 10. == 0.;
        stroke(p, INK, if major { 3. } else { 1.4 }, &[point(i, 108.), point(i, if major { 97. } else { 102. })]);
        if major {
            let [x, y] = point(i, 81.);
            plain(p, js::string(i), x, y, 16., INK);
        }
    }
    if limit != 0. {
        stroke(p, css("#e53a2f"), 6., &[point(limit, 113.), point(limit, 92.)]);
    }
    stroke(p, css("#1465ac"), 5., &[point(speed, -15.), point(speed, 97.)]);
    disc(p, cx, cy, 11., INK);
    disc(p, cx, cy, 5., css("#85abbc"));
    plain(p, "km/h", cx, 184., 16., INK);
    plain(p, js::string(js::round(speed)), cx, 229., 53., INK);
    p.restore();
    rect(p, 273., 37., 33., 234., css("#344454"), 0.);
    let n = js::round(notch);
    for j in -9..=5 {
        let j = j as f64;
        let on = j == 0. || j > 0. && n >= j || j < 0. && n <= j;
        let color = if !on {
            css("#6c7a80")
        } else if j == 0. {
            WHITE
        } else if j > 0. {
            css("#50e888")
        } else {
            GOLD
        };
        rect(p, 277., 42. + (5. - j) * 15., 25., 13., color, 0.);
    }
    let fields: [Text; 10] = [
        "속도 제한".into(),
        if limit != 0. { format!("{} km/h", js::string(limit)).into() } else { "—".into() },
        "운전 모드".into(),
        if ato { "자동" } else { "수동" }.into(),
        "출입문".into(),
        if open { "열림" } else { "닫힘" }.into(),
        "주간제어".into(),
        handle(n),
        "제동".into(),
        if n < 0. { "체결" } else { "완해" }.into(),
    ];
    for (i, s) in fields.iter().enumerate() {
        let x = 316. + 97. * (i % 2) as f64;
        let y = 37. + 48. * (i / 2) as f64;
        let color = if i % 2 == 0 {
            css("#bdced4")
        } else if i == 5 && open {
            css("#ffd463")
        } else {
            css("#46d1dd")
        };
        rect(p, x, y, 92., 44., color, 3.);
        within(p, s, x + 46., y + 23., 21., INK, 86.);
    }
    rect(p, 0., 286., 512., 54., css("#f3f4ef"), 0.);
    let state = if open {
        "출입문 열림"
    } else if n == -9. {
        "비상 제동"
    } else if speed > limit && limit != 0. {
        "제한 속도 초과"
    } else {
        "출입문 닫힘"
    };
    within(p, state, 131., 313., 23., INK, 248.);
    within(p, format!("열차번호   {}", display.map_or("—", |d| &d.number)), 387., 313., 18., INK, 224.);
}

/// Match the scheduled visit, not just the station name. In particular, a
/// delayed first visit to Eungam can occur after the second scheduled arrival.
fn selected_visit(d: &CabDisplay, next: &str) -> Option<usize> {
    d.call_index
        .or_else(|| d.calls.iter().position(|c| c.name == next && js::or(c.departure, c.arrival) >= d.now - 60.))
        .or_else(|| d.calls.iter().rposition(|c| c.name == next))
}
fn overdue(seconds: f64) -> String {
    let mins = (seconds / 60.).floor();
    let rest = (seconds % 60.).floor();
    if mins != 0. { format!("지연 {mins}분 {rest}초") } else { format!("지연 {rest}초") }
}
fn effort(v: f64) -> Text {
    if v > 0. && v < 0.01 { "<1%".into() } else { format!("{}%", js::round(v * 100.)).into() }
}

/// Only visible numbers trigger an atlas upload. Recharge changes MR even
/// with the controller and speed unchanged.
pub fn brake_key(b: &BrakeBlend) -> Vec<i32> {
    let shown = |v: f64| if v > 0. && v < 0.01 { -1 } else { js::round(v * 100.) as i32 };
    let mut key = Vec::with_capacity(3 + 3 * b.cars.len());
    key.extend([i32::from(b.cut_out), shown(b.air), shown(b.regen)]);
    for c in &b.cars {
        key.extend([js::round(c.bc) as i32, js::round(c.mr) as i32, if c.motor { shown(c.regen) } else { -2 }]);
    }
    key
}

/// Both desk families have a car diagram above the live pressure matrix.
/// Keep each column centred on its own car. Regenerative effort belongs to
/// powered vehicles only, and the footer shows the blend across the train.
pub fn brake_matrix(p: &Pen, b: &BrakeBlend, metro: bool, notch: f64, doors: &str) {
    let (x, y, h) = if metro { (59., 149., 24.) } else { (68., 137., 28.) };
    let dx = (if metro { 450. } else { 438. }) / b.cars.len() as f64;
    let cell = |x: f64, y: f64, w: f64, h: f64, s: &str, bg: Ink, fg: Ink, size: f64| {
        rect(p, x, y, w - 2., h - 1., bg, 0.);
        label(p, s, x + (w - 2.) / 2., y + h * 0.53, size, fg, w - 5., 600., false);
    };
    for (i, name) in ["BC kPa", "MR kPa", "회생"].into_iter().enumerate() {
        cell(4., y + i as f64 * h, x - 4., h, name, css("#234463"), CYAN, 15.);
    }
    for (i, c) in b.cars.iter().enumerate() {
        let u = x + i as f64 * dx;
        let bc = js::round(c.bc);
        let (bg, fg) = if bc != 0. { (css("#76542d"), GOLD) } else { (css("#304764"), WHITE) };
        cell(u, y, dx, h, &js::string(bc), bg, fg, 17.);
        cell(u, y + h, dx, h, &js::string(js::round(c.mr)), css("#26435b"), CYAN, 17.);
        let regen = if c.motor { effort(c.regen) } else { "—".into() };
        let bg = if c.regen != 0. { css("#165538") } else { css("#26364a") };
        cell(u, y + 2. * h, dx, h, &regen, bg, if c.motor { GREEN } else { css("#8199ac") }, 16.);
    }
    let emergency = notch == -9.;
    let calm = css("#abed52");
    let values: [Text; 4] = [
        if emergency { "비상제동".into() } else { handle(notch) },
        if b.cut_out { "회생제동 개방".into() } else { format!("회생 {}", effort(b.regen)).into() },
        format!("공기 {}", effort(b.air)).into(),
        doors.to_owned().into(),
    ];
    let colors = [
        if emergency { css("#ff7152") } else { CYAN },
        if b.cut_out { GOLD } else { calm },
        if b.air != 0. { GOLD } else { CYAN },
        if doors == "닫힘" { calm } else { GOLD },
    ];
    for (i, title) in ["주간제어기", "회생제동", "공기제동", "출입문"].into_iter().enumerate() {
        let x = 4. + i as f64 * 126.;
        if !metro {
            cell(x, 225., 126., 24., title, css("#304764"), CYAN, 16.);
        }
        cell(x, if metro { 224. } else { 250. }, 126., if metro { 30. } else { 36. }, &values[i], colors[i], INK, 20.);
    }
}

pub fn metro_tgis(
    p: &Pen, f: &TrainSpec, next: &str, number: &str, speed: f64, notch: f64, left: f64, right: f64, stopped: bool,
    display: Option<&CabDisplay>, brakes: Option<&BrakeBlend>,
) {
    let [bg, base, dim, ok, alert] = [css("#13233f"), css("#234463"), css("#304764"), css("#abed52"), css("#ff7152")];
    rect(p, 0., 0., 512., 340., bg, 0.);
    let cell = |x: f64, y: f64, w: f64, h: f64, s: &str, bg: Ink, c: Ink, size: f64| {
        rect(p, x, y, w, h, css("#698aaa"), 0.);
        rect(p, x + 1., y + 1., w - 2., h - 2., bg, 0.);
        label(p, s, x + w * 0.5, y + h * 0.53, size, c, w - 4., 550., false);
    };
    rect(p, 4., 4., 75., 56., css("#0b334b"), 0.);
    within(p, js::string(js::round(speed)), 41., 23., 33., WHITE, 71.);
    plain(p, "km/h", 41., 49., 14., CYAN);
    let run = match display {
        Some(d) if d.calls.is_empty() => "자유 운전".into(),
        Some(d) if !d.number.is_empty() => format!("열번 {}", d.number),
        _ => format!("열번 {number}"),
    };
    cell(80., 4., 129., 27., &run, base, CYAN, 17.);
    cell(210., 4., 100., 27., &format!("{}호", f.number), base, CYAN, 17.);
    cell(311., 4., 77., 27., if display.is_some_and(|d| d.ato) { "자동" } else { "수동" }, base, WHITE, 17.);
    cell(389., 4., 119., 27., &display.map_or(String::new(), |d| time(d.now)), base, GOLD, 19.);
    cell(80., 32., 91., 28., if stopped { "정차역" } else { "다음 역" }, dim, WHITE, 17.);
    cell(172., 32., 216., 28., next, bg, GOLD, 21.);
    cell(389., 32., 119., 28., if stopped { "정차" } else { "운행" }, dim, WHITE, 17.);

    // Door pairs follow the consist's actual opening fraction. The simulator
    // supplies one command per side, not independent car fault indications.
    let doors = [left, right];
    let closed = doors.iter().all(|d| *d <= 0.01);
    let n = js::round(notch);
    let emergency = n == -9.;
    let dx = 450. / f.count;
    let open = match (left > 0.01, right > 0.01) {
        (true, true) => "양쪽 열림",
        (true, false) => "왼쪽 열림",
        (false, true) => "오른쪽 열림",
        _ => "닫힘",
    };
    plain(p, "호차", 30., 105., 16., CYAN);
    plain(p, "좌문", 30., 77., 16., WHITE);
    plain(p, "우문", 30., 136., 16., WHITE);
    for i in js::range(0., f.count) {
        let x = 59. + i * dx;
        if i > 0. {
            rect(p, x - 4., 102., 6., 5., css("#98b5ca"), 0.);
        }
        let end = i == 0. || i == f.count - 1.;
        rect(p, x, 89., dx - 3., 32., if i == 0. { css("#72dfff") } else { css("#d0e2ec") }, if end { 7. } else { 2. });
        plain(p, js::string(i + 1.), x + (dx - 3.) * 0.5, 106., 21., INK);
        for (side, d) in doors.into_iter().enumerate() {
            let y = 67. + 59. * side as f64;
            let width = (dx - 2.) / f.doors.len() as f64;
            for j in 0..f.doors.len() {
                let u = x + j as f64 * width;
                rect(p, u, y, width - 2., 17., if d > 0.01 { GOLD } else { css("#4f8d94") }, 0.);
                if d > 0.01 {
                    let gap = 1. + d * (width - 5.);
                    rect(p, u + (width - 2. - gap) / 2., y + 2., gap, 13., bg, 0.);
                }
            }
        }
        if brakes.is_none() {
            cell(x, 149., dx - 2., 22., if closed { "닫힘" } else { "열림" }, if closed { ok } else { GOLD }, INK, 15.);
            cell(x, 172., dx - 2., 22., &handle(n), if emergency { alert } else { dim }, if emergency { INK } else { WHITE }, 16.);
        }
    }
    if let Some(brakes) = brakes {
        brake_matrix(p, brakes, true, n, open);
    } else {
        plain(p, "출입문", 30., 161., 15., WHITE);
        plain(p, "지령", 30., 184., 15., WHITE);
        let (order, brake) = if emergency {
            ("제동", "비상제동")
        } else if n < 0. {
            ("제동", "체결")
        } else if n > 0. {
            ("역행", "완해")
        } else {
            ("중립", "완해")
        };
        let values = [handle(n), order.into(), brake.into(), open.into()];
        let lights = if emergency {
            [alert; 3]
        } else if n < 0. {
            [CYAN, GOLD, GOLD]
        } else {
            [CYAN, if n > 0. { ok } else { CYAN }, ok]
        };
        for (i, s) in ["주간제어기", "운전 지령", "제동", "출입문"].into_iter().enumerate() {
            let x = 4. + i as f64 * 126.;
            cell(x, 199., 125., 24., s, base, WHITE, 17.);
            let light = lights.get(i).copied().unwrap_or(if closed { ok } else { GOLD });
            cell(x, 224., 125., 30., &values[i], light, INK, 20.);
        }
    }
    let call = display.and_then(|d| d.calls.get(selected_visit(d, next)?));
    let [arrival, departure] = match call {
        Some(c) => [format!("도착 {}", booked(c.arrival)), format!("출발 {}", booked(c.departure))],
        None => ["자유 운전".into(), "시각표 없음".into()],
    };
    cell(4., 258., 250., 35., &arrival, base, WHITE, 20.);
    cell(255., 258., 253., 35., &departure, base, WHITE, 20.);
    for (i, s) in ["종합", "차량", "출입문", "제동", "공조", "설정", "정보"].into_iter().enumerate() {
        cell(4. + i as f64 * 72., 301., 71., 35., s, if i == 0 { css("#1890c7") } else { css("#405483") }, WHITE, 16.);
    }
}

/// A point on the drawn line and the direction of increasing station order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trace {
    pub x: f64,
    pub y: f64,
    pub a: f64,
}
/// Rounded rectangular loop, or a continuous serpentine for through routes.
/// Distance is expressed as a fractional stop index so the last-to-first
/// segment of the circle can interpolate in either direction.
pub fn trace_position(circle: bool, count: f64, position: f64) -> Trace {
    let t = if circle { (position % count + count) % count / count } else { js::max(0., js::min(1., position / js::max(1., count - 1.))) };
    let rows = if circle || count <= 31. { 2. } else { 3. };
    let height = 277. / (rows - 1.);
    let radius = if circle { 47. } else { height / 2. };
    let x = 76. + radius;
    let y = 163.;
    let width = 896. - 2. * x;
    let bend = js::PI * radius;
    let total = width * rows + (rows - 1.) * (bend + height - 2. * radius) + if circle { bend + height - 2. * radius } else { 0. };
    let mut u = t * total;
    for j in js::range(0., rows) {
        let sign = if j % 2. != 0. { -1. } else { 1. };
        let base = y + j * height;
        let from = if sign == 1. { x } else { x + width };
        let to = from + sign * width;
        if u <= width || !circle && j == rows - 1. {
            return Trace { x: from + u * sign, y: base, a: if sign == 1. { 0. } else { js::PI } };
        }
        u -= width;
        let dy = if circle && j == 1. { -1. } else { 1. };
        let v = height - 2. * radius;
        if u <= bend + v {
            let half = bend / 2.;
            let straight = u > half && u <= half + v;
            let passed = if u > half { v } else { 0. };
            let a = if straight { js::PI / 2. } else { (u - passed) / radius };
            let delta = if straight { u - half } else { passed };
            return Trace {
                x: to + sign * radius * js::sin(a),
                y: base + dy * (radius * (1. - js::cos(a)) + delta),
                a: js::atan2(dy * js::sin(a), sign * js::cos(a)),
            };
        }
        u -= bend + v;
    }
    Trace { x, y, a: 0. }
}

/// The two Eungam calls occupy one physical point. Draw the one-way
/// loop first, then follow the trunk across two rows to Sinnae.
pub fn eungam_position(count: f64, position: f64) -> Trace {
    let (join, base, r, span, bend) = (212., 260., 80., 506., 90.);
    if position < 6. {
        let a = position * js::PI / 3.;
        return Trace { x: join - r + r * js::cos(a), y: base - r * js::sin(a), a: -a - js::PI / 2. };
    }
    let u = (position - 6.) / (count - 7.) * (span * 2. + bend * js::PI);
    if u <= span {
        return Trace { x: join + u, y: base, a: 0. };
    }
    let t = js::min(js::PI, (u - span) / bend);
    Trace { x: join + span + bend * js::sin(t) - js::max(0., u - span - bend * js::PI), y: base + bend * (1. - js::cos(t)), a: t }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nearby<'a> {
    pub number: &'a str,
    pub position: f64,
    pub dir: f64,
    pub stopped: bool,
}
/// The trains ahead and behind. Compares fractional station indices along the
/// selected corridor. These values are timetable estimates, not measured
/// distances or headways.
pub fn adjacent_trains<'a>(code: &str, d: &'a CabDisplay) -> [Option<Nearby<'a>>; 2] {
    let [mut ahead, mut behind] = [None, None];
    let (mut front, mut back) = (f64::INFINITY, f64::NEG_INFINITY);
    let n = d.stations.len() as f64;
    let dir = d.marker_dir;
    for other in &d.others {
        if other.run.dir != dir {
            continue;
        }
        let train = Nearby { number: &other.run.number, position: other.position, dir, stopped: other.stopped };
        let mut offset = (train.position - d.position) * dir;
        // On the circle assign each train to its nearer side. Never present
        // the same train as both preceding and following after midnight.
        if code == "K2" && offset.abs() > n / 2. {
            offset -= js::sign(offset) * n;
        }
        if offset > 0. && offset < front {
            ahead = Some(train);
            front = offset;
        }
        if offset < 0. && offset > back {
            behind = Some(train);
            back = offset;
        }
    }
    [ahead, behind]
}

fn traffic_strip(p: &Pen, code: &str, d: &CabDisplay) {
    let [ahead, behind] = adjacent_trains(code, d);
    let own = Nearby { number: &d.number, position: d.position, dir: d.marker_dir, stopped: d.stopped };
    let count = d.stations.len() as f64;
    let slot = |x: f64, caption: &str, train: Option<Nearby>, own: bool| {
        let c = if own { GOLD } else { CYAN };
        rect(p, x, 527., 294., 62., if own { css("#1c497b") } else { css("#243b61") }, 4.);
        within(p, caption, x + 49., 544., 17., c, 87.);
        let Some(t) = train else {
            return plain(p, "—", x + 151., 560., 21., WHITE);
        };
        let at = if t.stopped {
            js::round(t.position)
        } else if t.dir > 0. {
            t.position.floor() + 1.
        } else {
            t.position.ceil() - 1.
        };
        let i = if code == "K2" { (at + count) % count } else { js::max(0., js::min(count - 1., at)) };
        within(p, t.number, x + 49., 572., 21., WHITE, 89.);
        let late = d.delay_seconds.filter(|s| own && *s != 0.);
        let note: Text = match late {
            Some(s) => overdue(s).into(),
            None if own => "현재 위치".into(),
            None => "시각표 추정".into(),
        };
        within(p, note, x + 192., 544., 17., if late.is_some() { css("#ff9c75") } else { c }, 188.);
        let place = format!("{}{}", d.stations[i as usize], if t.stopped { " 정차" } else { " 방면" });
        within(p, place, x + 192., 572., 23., if own { GOLD } else { WHITE }, 187.);
        stroke(p, css("#4d6086"), 1., &[[x + 96., 534.], [x + 96., 582.]]);
    };
    slot(4., "후속", behind, false);
    slot(301., "본 열차", Some(own), true);
    slot(598., "선행", ahead, false);
}

pub fn traffic_display(p: &Pen, code: &str, d: &CabDisplay) {
    let n = d.stations.len();
    let count = n as f64;
    let circle = code == "K2";
    let line = stock(&code[..2]).unwrap().color;
    let point = |i: f64| if code == "K6" { eungam_position(count, i) } else { trace_position(circle, count, i) };
    let route = if circle {
        format!("2호선  {}", if d.dir == 1. { "내선순환" } else { "외선순환" })
    } else {
        let end = if d.dir == 1. { d.stations.last() } else { d.stations.first() };
        format!("{}호선  {} 방면", &code[1..2], end.map_or("", |s| s))
    };
    rect(p, 0., 0., 896., 594., css("#101b3f"), 0.);
    rect(p, 0., 0., 896., 53., css("#15254a"), 0.);
    within(p, "열차위치정보", 139., 28., 26., WHITE, 226.);
    plain(p, time(d.now), 448., 28., 35., GOLD);
    plain(p, "서울교통공사", 764., 28., 23., PALE);
    rect(p, 0., 54., 896., 43., css("#324b8a"), 0.);
    rect(p, 12., 59., 125., 33., css("#b63866"), 11.);
    plain(p, &d.number, 75., 77., 23., PALE);
    within(p, route, 305., 77., 23., WHITE, 305.);
    within(p, format!("시각표 기준  {}개 열차", d.others.len()), 728., 77., 21., WHITE, 310.);
    if n == 0 {
        return;
    }
    p.set_line_width(10.);
    p.set_stroke_style(line);
    p.begin_path();
    for i in 0..=220 {
        let q = point(i as f64 * (if circle { count } else { count - 1. }) / 220.);
        p.line_to(q.x, q.y);
    }
    p.stroke();
    for (i, name) in d.stations.iter().enumerate() {
        if code == "K6" && i == 0 {
            continue;
        }
        let q = point(i as f64);
        disc(p, q.x, q.y, 6., WHITE);
        disc(p, q.x, q.y, 3.6, line);
        p.save();
        let side = js::sin(q.a).abs() > 0.43;
        let angle = if side { -0.71 } else { -0.62 };
        let outside = if q.x < 448. { -1. } else { 1. };
        let x = if side { q.x + 44. * outside } else { q.x };
        let y = q.y + if side { 0. } else if q.y > 410. { 40. } else { -41. };
        if code == "K6" && i == 6 {
            p.translate(q.x + 9., q.y - 45.);
        } else if code == "K6" && i < 6 {
            p.translate(q.x + if i == 3 { -13. } else { 0. }, q.y + if i < 3 { -39. } else { 39. });
        } else {
            p.translate(js::max(31., js::min(864., x)), y);
        }
        p.rotate(angle);
        label(p, name, 0., 0., if n > 47 { 16. } else { 17. }, WHITE, if n > 30 { 54. } else { 70. }, 550., false);
        p.restore();
    }
    let marker = |at: f64, direction: f64, own: bool, stopped: bool| {
        let q = point(at);
        p.save();
        p.translate(q.x, q.y);
        p.rotate(q.a + js::PI * if direction < 0. { 1. } else { 0. });
        p.translate(0., if own { 15. } else { 13. });
        let still = css("#ecf9ff");
        p.set_fill_style(if own { GOLD } else if stopped { still } else { CYAN });
        p.begin_path();
        p.move_to(if own { 13. } else { 10. }, 0.);
        p.line_to(-8., -7.);
        p.line_to(-8., 7.);
        p.close_path();
        p.fill();
        if stopped {
            rect(p, -8., -7., 4., 14., if own { GOLD } else { still }, 0.);
        }
        if own {
            p.set_stroke_style(GOLD);
            p.set_line_width(4.);
            p.begin_path();
            p.arc(0., -15., 12., 0., 2. * js::PI);
            p.stroke();
            disc(p, 0., -15., 6., GOLD);
        }
        p.restore();
    };
    for train in &d.others {
        marker(train.position, train.run.dir, false, train.stopped);
    }
    marker(d.position, d.marker_dir, true, d.stopped);
    traffic_strip(p, code, d);
}

/// The row of the timetable which is marked.
pub fn card_row(d: &CabDisplay, next: &str) -> Option<usize> {
    if d.calls.is_empty() { d.call_index.or_else(|| d.itinerary.iter().position(|name| name == next)) } else { selected_visit(d, next) }
}
pub fn run_card(p: &Pen, d: &CabDisplay, next: &str, code: &str) {
    let free = d.calls.is_empty();
    rect(p, 0., 0., 304., 594., css("#f4f1e6"), 0.);
    plain(p, if free { "정차역 일람표" } else { "열차 운전시각표" }, 152., 34., 24., INK);
    plain(p, format!("{}호선", &code[1..2]), 49., 67., 18., INK);
    within(p, format!("{}{}", if free { "차량번호   " } else { "열차번호   " }, d.number), 191., 67., 19., INK, 200.);
    // Name, arrival and departure. `itinerary` is optional on the web, but
    // its only source, `Dispatch`, always sets it.
    let rows: Vec<(&str, [f64; 2])> = if free {
        d.itinerary.iter().map(|name| (&**name, [0., 0.])).collect()
    } else {
        d.calls.iter().map(|c| (&*c.name, [c.arrival, c.departure])).collect()
    };
    let selected = card_row(d, next);
    let first = (selected.map_or(-1, |i| i as i64) - 3).min(rows.len() as i64 - 16).max(0) as usize;
    let lines = &rows[first..rows.len().min(first + 16)];
    let grid = css("#777c78");
    let cols: &[f64] = if free { &[6., 67., 298.] } else { &[6., 103., 200., 298.] };
    rect(p, 6., 88., 292., 31., css("#d4d8d1"), 0.);
    let headers: &[&str] = if free { &["순번", "역    명"] } else { &["역  명", "도  착", "출  발"] };
    for (s, edge) in headers.iter().zip(cols.windows(2)) {
        plain(p, s, (edge[0] + edge[1]) / 2., 104., 17., INK);
    }
    for (i, (name, times)) in lines.iter().enumerate() {
        let y = 119. + 28. * i as f64;
        let active = Some(first + i) == selected;
        if active {
            rect(p, 6., y, 292., 28., css("#ffcea9"), 0.);
            rect(p, 6., y, cols[1] - 6., 28., css("#b7382c"), 0.);
        } else if i % 2 == 1 {
            rect(p, 6., y, 292., 28., css("#e9e7dc"), 0.);
        }
        let ink = if active { WHITE } else { INK };
        if free {
            plain(p, (first + i + 1).to_string(), 37., y + 15., 17., ink);
            within(p, name, 183., y + 15., 19., INK, 220.);
        } else {
            within(p, name, 55., y + 15., 17., ink, 91.);
            within(p, booked(times[0]), 152., y + 15., 18., INK, 90.);
            within(p, booked(times[1]), 249., y + 15., 18., INK, 90.);
        }
        stroke(p, grid, 1., &[[6., y], [298., y]]);
    }
    let bottom = 119. + 28. * lines.len() as f64;
    for x in cols {
        stroke(p, grid, 1., &[[*x, 88.], [*x, bottom]]);
    }
    for y in [88., bottom] {
        stroke(p, grid, 1., &[[6., y], [298., y]]);
    }
    let foot = if free {
        "자유 운전   ·   지정 시각표 없음".into()
    } else {
        format!("{} – {}  /  {} 역", first + 1, first + lines.len(), rows.len())
    };
    within(p, foot, 152., bottom + 14., 15., INK, 250.);
}

/// No brake pipe is simulated. The third dial compares the first powered car
/// against the leading car instead of drawing a fictional BP reading.
pub fn pressure_gauge(p: &Pen, index: usize, brakes: Option<&BrakeBlend>) {
    let cars = brakes.map_or(&[][..], |b| &b.cars);
    let car = if index == 2 { (1..cars.len()).find(|i| cars[*i].motor) } else { Some(0) };
    let mr = index == 1;
    let max = if mr { 1200. } else { 600. };
    let pressure = car.and_then(|i| cars.get(i)).map(|c| if mr { c.mr } else { c.bc });
    let point = |i: f64, r: f64| {
        let a = js::PI * (0.75 + i * 0.05);
        [59. + js::cos(a) * r, 59. + js::sin(a) * r]
    };
    disc(p, 59., 59., 57., css("#878981"));
    disc(p, 59., 59., 54., css("#efece0"));
    for i in 0..=30 {
        let major = i % 5 == 0;
        let i = i as f64;
        stroke(p, INK, if major { 2. } else { 1. }, &[point(i, 50.), point(i, if major { 42. } else { 46. })]);
        if major {
            let [x, y] = point(i, 35.);
            label(p, js::string(i * max / 30.), x, y, 8., INK, 21., 550., false);
        }
    }
    let name = if mr { "MR" } else { "BC" };
    within(p, car.map_or(name.into(), |i| format!("{name} {}", i + 1)), 59., 40., 10., INK, 33.);
    within(p, "kPa", 59., 78., 10., INK, 30.);
    rect(p, 44., 86., 30., 15., css("#323741"), 2.);
    within(p, pressure.map_or("—".into(), |v| js::string(js::round(v))), 59., 94., 12., WHITE, 28.);
    if let Some(pressure) = pressure {
        let value = 30. * js::max(0., js::min(max, pressure)) / max;
        stroke(p, css("#922528"), 2.3, &[point(value, -8.), point(value, 42.)]);
    }
    disc(p, 59., 59., 4., INK);
}

/// Older Line 6 panel with luminous segmented speed arc and digital centre.
pub fn arc_speed(p: &Pen, speed: f64, limit: f64, notch: f64, display: Option<&CabDisplay>) {
    rect(p, 0., 0., 512., 340., css("#161921"), 0.);
    p.save();
    p.translate(256., 167.);
    p.scale(1., 0.69);
    disc(p, 0., 0., 156., css("#6f7378"));
    disc(p, 0., 0., 150., css("#07090e"));
    let pos = |i: f64, r: f64| [js::cos(js::PI * (0.75 + i * 0.015)) * r, js::sin(js::PI * (0.75 + i * 0.015)) * r];
    for i in 0..=100 {
        let major = i % 10 == 0;
        let i = i as f64;
        let c = if i <= speed { css("#ffc32c") } else if i <= limit { css("#e44e2f") } else { css("#343844") };
        stroke(p, c, 4., &[pos(i, 122.), pos(i, 144.)]);
        if major {
            let [x, y] = pos(i, 101.);
            plain(p, js::string(i), x, y, 17., WHITE);
        }
    }
    plain(p, js::string(js::round(speed)), 0., 0., 73., css("#ed4827"));
    plain(p, "km/h", 0., 45., 16., PALE);
    plain(p, if display.is_some_and(|d| d.ato) { "ATO" } else { "수동" }, 0., 101., 24., GREEN);
    p.restore();
    within(p, handle(notch), 46., 68., 31., CYAN, 83.);
    plain(p, "제한", 456., 46., 20., PALE);
    within(p, js::string(limit), 458., 82., 32., GOLD, 81.);
    plain(p, display.map_or(String::new(), |d| time(d.now)), 256., 316., 22., PALE);
}

/// Indicators use the same door thresholds and speed rounding as the LCD.
/// Their meanings follow available simulation signals, not individual relays.
pub const CAB_LAMPS: [&str; 6] = ["비상제동", "출입문 닫힘", "속도 초과", "역행", "제동", "정차"];
pub fn cab_indicators(speed: f64, limit: f64, notch: f64, open: bool, stopped: bool) -> [bool; 6] {
    [notch == -9., !open, limit > 0. && speed > limit + 0.4, notch > 0., notch < 0., stopped]
}
pub fn annunciator(p: &Pen, i: usize, on: bool) {
    let [lit, off] = match i {
        0 | 2 => [css("#ff4430"), css("#702620")],
        1 | 3 => [css("#34ef9d"), css("#135337")],
        _ => [css("#ffcc34"), css("#7a531c")],
    };
    disc(p, 10.5, 11., 8.25, if on { lit } else { off });
    disc(p, 9., 8.5, 5.6, if on { rgba(255., 255., 194., 0.26) } else { rgba(248., 246., 213., 0.065) });
    disc(p, 8., 6., 2.4, rgba(255., 255., 255., 0.23));
}
pub fn digital_repeater(p: &Pen, speed: f64) {
    const MASKS: [u8; 10] = [63, 6, 91, 79, 102, 109, 125, 7, 127, 111];
    const SEGMENTS: [[[f64; 2]; 2]; 7] = [
        [[0., 8.], [21., 8.]],
        [[22., 9.], [22., 28.]],
        [[22., 31.], [22., 51.]],
        [[0., 52.], [21., 52.]],
        [[0., 31.], [0., 51.]],
        [[0., 9.], [0., 28.]],
        [[0., 30.], [21., 30.]],
    ];
    let digits = format!("{:03}", js::round(speed));
    for (i, digit) in digits.bytes().take(3).enumerate() {
        let x = 15. + i as f64 * 34.;
        let mask = MASKS[(digit - b'0') as usize];
        for (j, line) in SEGMENTS.iter().enumerate() {
            let color = if mask & 1 << j != 0 { css("#ff3063") } else { css("#401928") };
            stroke(p, color, 5., &line.map(|[u, v]| [x + u, v]));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::airport_display::airport_display;
    use super::super::fleet::get_train_spec;
    use super::super::metro_desk::route_canvas;
    use super::*;
    use crate::oracle::course;
    use crate::seoul::dispatch::{DisplayCall, Neighbour};
    use crate::seoul::service::Run;
    use serde_json::Value;
    use std::sync::Arc;

    fn oracle(v: &Value) -> crate::oracle::Value {
        use crate::oracle::Value as O;
        match v {
            Value::Null => O::Null,
            Value::Bool(v) => O::Bool(*v),
            Value::Number(v) => O::Num(v.as_f64().unwrap()),
            Value::String(v) => O::Text(v.clone()),
            Value::Array(v) => O::List(v.iter().map(oracle).collect()),
            Value::Object(v) => O::Object(v.iter().map(|(k, v)| (k.clone(), oracle(v))).collect()),
        }
    }
    fn text(v: &Value) -> &str {
        v.as_str().unwrap_or_default()
    }
    fn num(v: &Value) -> f64 {
        v.as_f64().unwrap_or(f64::INFINITY)
    }
    fn names(v: &Value) -> Vec<String> {
        v.as_array().unwrap().iter().map(|s| text(s).into()).collect()
    }
    fn display(v: &Value) -> Option<CabDisplay> {
        let list = |k: &str| v[k].as_array().unwrap().iter();
        (!v.is_null()).then(|| CabDisplay {
            stations: names(&v["stations"]),
            position: num(&v["position"]),
            dir: num(&v["dir"]),
            others: list("others")
                .map(|o| Neighbour {
                    run: Arc::new(Run { number: text(&o["number"]).into(), type_: "".into(), key: "".into(), dir: num(&o["dir"]), calls: vec![] }),
                    position: num(&o["position"]),
                    stopped: o["stopped"] == true,
                })
                .collect(),
            calls: list("calls")
                .map(|c| DisplayCall { name: text(&c["name"]).into(), arrival: num(&c["arrival"]), departure: num(&c["departure"]) })
                .collect(),
            number: text(&v["number"]).into(),
            now: num(&v["now"]),
            ato: v["ato"] == true,
            call_index: v["callIndex"].as_u64().map(|i| i as usize),
            itinerary: names(&v["itinerary"]),
            marker_dir: num(&v["markerDir"]),
            stopped: v["stopped"] == true,
            delay_seconds: v["delaySeconds"].as_f64(),
        })
    }
    fn brakes(f: &TrainSpec, v: &Value) -> Option<BrakeBlend> {
        (!v.is_null()).then(|| {
            let mut b = BrakeBlend::new(f);
            b.cut_out = v["cutOut"] == true;
            for s in v["steps"].as_array().unwrap() {
                b.update(num(&s[0]), num(&s[1]), num(&s[2]), s[3] == true, s[4] == true);
            }
            b
        })
    }

    #[test]
    fn displays_equal_the_web() {
        let web = seoul_canvas::trace::Web::run("cab");
        let spec = |v: &Value| get_train_spec(text(&v["code"]), v["vehicle"].as_str());
        web.check_all("speed.", |p, _, _, v| {
            let d = display(&v["display"]);
            if v["arc"] == true {
                arc_speed(p, num(&v["speed"]), num(&v["limit"]), num(&v["notch"]), d.as_ref());
            } else {
                metro_speed(p, num(&v["speed"]), num(&v["limit"]), num(&v["notch"]), v["open"] == true, d.as_ref());
            }
        });
        web.check_all("tgis.", |p, _, _, v| {
            let f = spec(v);
            metro_tgis(
                p, &f, text(&v["next"]), text(&v["number"]), num(&v["speed"]), num(&v["notch"]), num(&v["left"]), num(&v["right"]),
                v["stopped"] == true, display(&v["display"]).as_ref(), brakes(&f, &v["brakes"]).as_ref(),
            );
        });
        web.check_all("matrix.", |p, _, _, v| {
            let f = spec(v);
            brake_matrix(p, &brakes(&f, &v["brakes"]).unwrap(), false, num(&v["notch"]), text(&v["doors"]));
        });
        web.check_all("gauge.", |p, _, _, v| {
            pressure_gauge(p, num(&v["index"]) as usize, brakes(&spec(v), &v["brakes"]).as_ref());
        });
        web.check_all("route.", |p, _, _, v| {
            route_canvas(p, text(&v["code"]), &display(&v["display"]).unwrap(), text(&v["next"]));
        });
        web.check_all("lamp.", |p, _, _, v| annunciator(p, num(&v["i"]) as usize, v["on"] == true));
        web.check_all("digits.", |p, _, _, v| digital_repeater(p, num(&v["speed"])));
        web.check_all("airport.", |p, _, _, v| {
            let f = spec(v);
            airport_display(
                p, &f, num(&v["speed"]), num(&v["limit"]), num(&v["notch"]), num(&v["left"]), num(&v["right"]), text(&v["next"]),
                v["stopped"] == true, brakes(&f, &v["brakes"]).as_ref(),
            );
        });
        let trips: Vec<_> = web.values["trips"].as_array().unwrap().iter().map(|v| course(&oracle(v))).collect();
        let state = |v: &Value| {
            let course = &trips[num(&v["trip"]) as usize];
            let mut s = ChangeoverState::new(course, num(&v["from"]), num(&v["final"]), false);
            for at in v["positions"].as_array().unwrap() {
                s.update(num(at), v["automatic"] == true);
            }
            s
        };
        web.check_all("strip.", |p, _, _, v| changeover_strip(p, (!v.is_null()).then(|| state(v)).as_ref()));
        web.check_all("alert.", |p, _, _, v| changeover_alert(p, &state(v), v["metro"] == true));
        for row in web.values["indicators"].as_array().unwrap() {
            let ours = cab_indicators(num(&row[0]), num(&row[1]), num(&row[2]), row[3] == true, row[4] == true);
            assert_eq!(serde_json::json!(ours), row[5], "{row}");
        }
    }
}
