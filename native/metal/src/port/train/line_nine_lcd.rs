//! src/train/line-nine-lcd.ts
use super::passenger_art::*;
use super::passenger_transfer::Connection;
use super::printing::StopLabel;
use super::saloon_profile::saloon_profile_of;
use super::seated_load::{Stock, seat_density, seat_tier};
use crate::canvas::*;
use crate::js;
use crate::scene::sign_readings::readings;
use crate::seoul::network::boardable;
use crate::seoul::stock::seoul_label;

const GOLD: Ink = css("#cb8b37");
const PAPER: Ink = css("#fafbfd");
const DARK: Ink = css("#303744");

const LOCAL_BLUE: Ink = css("#155ebc");
const EXPRESS_RED: Ink = css("#db4d25");

// On a retrofitted 923 display the ad drops out for a full-width two-row
// route map (YK4iWpAFJ-Y, 01:55–02:01). All stations belong on this page.
// Only the four-station strip below is restricted to the selected working.
pub fn line_nine_map(p: &Pen, line: &[StopLabel], next: &str, destination: &str, express: bool, now: Option<f64>) {
    let color = if express { EXPRESS_RED } else { LOCAL_BLUE };
    rect(p, 0., 0., 1280., 360., PAPER, 0.);
    rect(p, 0., 0., 1280., 59., css("#edf1f5"), 0.);
    rect(p, 18., 10., 119., 39., color, 20.);
    metro_label(p, if express { "⑨ 급행" } else { "⑨ 일반" }, 78., 31., 23., WHITE, 103., 700.);
    if let Some(now) = now {
        metro_label(
            p,
            &format!("{:02}:{:02}", js::or((now / 3600.).floor() % 12., 12.), (now / 60.).floor() % 60.),
            211.,
            31.,
            26.,
            INK,
            121.,
            500.,
        );
    }
    let stop = line.iter().find(|s| s.name == next);
    metro_label(p, next, 562., 31., 36., INK, 267., 700.);
    metro_label(p, english(stop, ""), 844., 34., 22., INK, 272., 500.);
    rect(p, 1014., 10., 242., 39., css("#252537"), 21.);
    metro_label(p, &format!("{}행", destination), 1135., 31., 23., WHITE, 209., 700.);
    let count = js::ceil(line.len() as f64 / 2.);
    let dx = 1140. / js::max(1., count - 1.);
    let y1 = 132.;
    let y2 = 273.;
    let track = css("#c2b7a3");
    for y in [y1, y2] {
        rect(p, 70., y - 4., 1140., 8., track, 0.);
    }
    p.begin_path();
    p.set_stroke_style(track);
    p.set_line_width(8.);
    p.move_to(1210., y1);
    p.line_to(1234., y1);
    p.quadratic_curve_to(1264., y1, 1264., y1 + 30.);
    p.line_to(1264., y2 - 30.);
    p.quadratic_curve_to(1264., y2, 1234., y2);
    p.line_to(1210., y2);
    p.stroke();
    for (k, s) in line.iter().enumerate() {
        let k = k as f64;
        let top = k < count;
        let odd = k % 2. != 0.;
        let active = s.name == next;
        let rapid = boardable("K9X", &s.name);
        let x = 70. + dx * (if top { k } else { 2. * count - 1. - k });
        let y = if top { y1 } else { y2 };
        if active {
            dot(p, x, y, 24., GOLD);
        }
        dot(p, x, y, 17., if rapid { css("#c51838") } else { css("#9098a3") });
        metro_label(p, if rapid { "급행" } else { &s.code }, x, y + 1., 13., WHITE, 29., 700.);
        let ty = y + (if odd { 31. } else { -43. });
        let links = super::passenger_art::links(Some(s));
        metro_label(p, &s.name, x, ty, 16., if active { EXPRESS_RED } else { INK }, 2. * dx - 7., 700.);
        metro_label(p, &s.en, x, ty + 16., 12., DARK, 2. * dx - 7., 500.);
        for (j, link) in links.iter().enumerate() {
            let j = j as f64;
            transfer_badge(p, link, x + 15. * (j - (links.len() as f64 - 1.) / 2.), y + (if odd { 62. } else { -61. }), 7.);
        }
    }
}
// The 2026 display on set 923 (slH4gvA0DuM, 02:55–07:22) keeps the
// earlier station numbers at the left even when running to Gimpo Airport.
// The four stops are selected from the service, not the geographical line.
/// The line runs against its station numbers.
fn reversed(stops: &[StopLabel]) -> bool {
    let code = |s: Option<&StopLabel>| s.map_or(f64::NAN, |s| number(&s.code));
    code(stops.first()) > code(stops.last())
}
fn progress(p: &Pen, stops: &[StopLabel], visit: f64, english: bool) {
    let reverse = reversed(stops);
    let start = js::max(0., js::min(visit - (if reverse { 2. } else { 1. }), stops.len() as f64 - 4.));
    let calls = &stops[start as usize..stops.len().min(start as usize + 4)];
    let dx = 640. / js::max(1., calls.len() as f64);
    let place = |i: f64| dx * ((if reverse { calls.len() as f64 - i - 1. } else { i }) + 0.5);
    let y = 261.;
    rect(p, 0., y - 7., 640., 14., css("#e2e5e8"), 0.);
    for (k, call) in calls.iter().enumerate() {
        let k = k as f64;
        let active = start + k == visit;
        let x = place(k);
        let width = dx - 12.;
        if active && k != 0. {
            let sign = if reverse { -1. } else { 1. };
            for n in -1..=1 {
                let n = n as f64;
                let cx = x + sign * (17. * n - dx * 0.5);
                path(
                    p,
                    css("#3981c9"),
                    &[cx - 9. * sign, y - 9., cx, y - 9., cx + 9. * sign, y, cx, y + 9., cx - 9. * sign, y + 9., cx, y],
                );
            }
        }
        dot(p, x, y, if active { 31. } else { 21. }, if active { GOLD } else { css("#c9cbce") });
        metro_label(
            p,
            &call.code,
            x,
            y + 1.,
            if active { 23. } else { 16. },
            if active { WHITE } else { css("#6a6b6f") },
            if active { 56. } else { 36. },
            700.,
        );
        metro_label(
            p,
            if english { &call.en } else { &call.name },
            x,
            313.,
            20.,
            if active { INK } else { css("#545b66") },
            width,
            700.,
        );
        metro_label(
            p,
            if english { &call.name } else { &call.en },
            x,
            339.,
            14.,
            if active { DARK } else { css("#767c86") },
            width,
            500.,
        );
    }
}
fn door_message(p: &Pen, side: f64) {
    let left = side < 0.;
    p.save();
    p.translate(83., 160.);
    if left {
        p.scale(-1., 1.);
    }
    let blue = css("#365596");
    rect(p, -34., -49., 60., 97., blue, 8.);
    rect(p, -28., -43., 48., 85., PAPER, 5.);
    rect(p, 16., -20., 14., 41., PAPER, 0.);
    dot(p, -2., -28., 8., blue);
    path(
        p,
        blue,
        &[
            -6., -17., 4., -16., 16., 0., 9., 4., 2., -6., 2., 7., 15., 30., 7., 35., -6., 16., -16., 33., -24., 29., -10., 4.,
            -10., -1., -21., 10., -26., 4.,
        ],
    );
    path(p, blue, &[17., -4., 40., -4., 40., -14., 58., 0., 40., 14., 40., 4., 17., 4.]);
    p.restore();
    metro_label(p, &format!("내리실문은 {} 입니다.", if left { "왼쪽" } else { "오른쪽" }), 379., 142., 40., INK, 451., 600.);
    metro_label(p, &format!("Doors are on your {}.", if left { "left" } else { "right" }), 379., 190., 31., INK, 446., 500.);
}
fn clock(p: &Pen, now: f64) {
    let h = js::floor(now / 3600.) % 24.;
    metro_label(p, if h < 12. { "오전" } else { "오후" }, 56., 29., 22., INK, 80., 500.);
    metro_label(p, &format!("{:02}:{:02}", js::or(h % 12., 12.), (now / 60.).floor() % 60.), 56., 58., 23., INK, 92., 500.);
}
// A game-specific proxy for the occupancy panel. Categories are based on
// the simulated regular seats, not operator data or passengers standing.
const SPEC: Stock<'static> = Stock { code: "K9", number: "9017" };
fn car_load(p: &Pen, now: f64, reverse: bool, selected: f64, stop: Option<&StopLabel>) {
    let row_size = saloon_profile_of(SPEC.code, SPEC.number).unwrap().count;
    let density = seat_density(now / 3600., stop.map_or("", |s| &s.name), links(stop).len() as f64);
    for k in 0..6 {
        let k = k as f64;
        let coach = if reverse { k } else { 5. - k };
        let h = seat_tier(coach, density, row_size, 6., SPEC);
        let x = 10. + 91. * k;
        if coach + 1. == selected {
            rect(p, x - 1., 104., 87., 116., INK, 11.);
        }
        rect(p, x, 112., 85., 103., [css("#3360b1"), css("#287350"), css("#ba4424")][h as usize], 10.);
        metro_label(p, &format!("{}칸", js::string(coach + 1.)), x + 43., 139., 25., WHITE, 75., 700.);
        metro_label(p, ["여유", "보통", "혼잡"][h as usize], x + 43., 186., 26., WHITE, 75., 700.);
    }
    for x in [565., 594.] {
        path(p, css("#bac3cd"), &[x, 128., x + 17., 128., x + 40., 164., x + 17., 201., x, 201., x + 23., 164.]);
    }
}
pub fn line_nine(
    p: &Pen,
    stops: &[StopLabel],
    visit: f64,
    next: &str,
    destination: &str,
    side: f64,
    arriving: bool,
    page: f64,
    express: bool,
    now: Option<f64>,
    doors: &[Connection],
    selected: f64,
) {
    let stop = at(stops, visit);
    let links = links(stop);
    let phase = page % 4.;
    let en = page >= 4.;
    let accent = if express { EXPRESS_RED } else { LOCAL_BLUE };
    rect(p, 0., 0., 640., 360., PAPER, 0.);
    rect(p, 0., 0., 640., 89., css("#eff1f3"), 0.);
    rect(p, 0., 0., 640., 7., accent, 0.);
    path(p, accent, &[428., 6., 640., 6., 640., 53., 513., 53.]);
    dot(p, 504., 24., 16., WHITE);
    metro_label(p, "9", 504., 25., 25., accent, 24., 700.);
    metro_label(p, if express { "급 행" } else { "일 반" }, 570., 20., 27., WHITE, 89., 700.);
    metro_label(p, if express { "EXPRESS" } else { "ALL STOP" }, 570., 41., 13., WHITE, 89., 700.);
    if let Some(now) = now {
        clock(p, now);
    }
    dot(p, 141., 45., 36., GOLD);
    metro_label(p, stop.map(|s| s.code.as_str()).filter(|s| !s.is_empty()).unwrap_or("9"), 141., 47., 27., WHITE, 64., 700.);
    metro_label(p, next, 316., 30., 32., INK, 253., 650.);
    let reading = readings(next).filter(|_| phase % 2. == 1.);
    let secondary = reading.unwrap_or_else(|| english(stop, ""));
    metro_label(p, secondary, 316., 66., 19., DARK, 255., 500.);
    metro_label(p, &format!("{}행", destination), 539., 72., 21., DARK, 177., 550.);
    if let (true, Some(now)) = (phase == 3., now) {
        car_load(p, now, reversed(stops), selected, stop);
    } else if phase == 1. && side != 0. {
        door_message(p, side);
    } else if phase == 2. && !links.is_empty() {
        metro_label(p, "환 승", 90., 161., 42., DARK, 114., 600.);
        metro_label(p, "Transfer", 237., 141., 24., DARK, 143., 500.);
        metro_label(p, "乗り換え  换乘", 237., 176., 20., DARK, 149., 500.);
        let stride = js::min(90., 284. / links.len() as f64);
        for (n, id) in links.iter().enumerate() {
            let n = n as f64;
            let x = 367. + n * stride;
            let position = doors.iter().find(|d| d.code == *id).map(|d| d.position.as_str());
            transfer_badge(p, id, x, 150., js::min(31., stride * 0.4));
            metro_label(
                p,
                position.unwrap_or(seoul_label(id).name),
                x,
                203.,
                if position.is_some() { 24. } else { 17. },
                DARK,
                stride - 3.,
                500.,
            );
        }
    } else {
        let to = if en { english(stops.iter().find(|s| s.name == destination), destination) } else { destination };
        let end = visit == stops.len() as f64 - 1.;
        let title = if en {
            if arriving { "This stop" } else { "Next stop" }
        } else if arriving {
            "이번 역"
        } else {
            "다음 역"
        };
        metro_label(
            p,
            if phase == 3. { if en { format!("For {to}") } else { format!("{to} 방면") } } else { title.to_owned() },
            320.,
            120.,
            27.,
            DARK,
            566.,
            500.,
        );
        let name = if en { english(stop, next) } else { next };
        metro_label(
            p,
            if phase == 3. {
                if en {
                    if express { "Express" } else { "Local" }
                } else if express {
                    "급행열차"
                } else {
                    "일반열차"
                }
                .to_owned()
            } else {
                format!("{}{}", name, if end { if en { " · Last stop" } else { " 종착" } } else { "" })
            },
            320.,
            179.,
            50.,
            INK,
            566.,
            700.,
        );
    }
    progress(p, stops, visit, en);
}
