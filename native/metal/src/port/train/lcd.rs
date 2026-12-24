//! src/train/lcd.ts
use super::dx_lcd::dx_line;
use super::gtx_lcd::gtx;
use super::light_rail_lcd::{Feed, light_rail};
use super::line_nine_lcd::{line_nine, line_nine_map};
use super::passenger_art::*;
use super::passenger_transfer::{Connection, transfer_doors, transfer_platform};
use super::printing::StopLabel;
use crate::canvas::*;
use crate::js;
use crate::lines::Network;
use crate::operators::{self, Operator, Slot};
use crate::scene::sign_readings::readings;
use crate::seoul::stock::seoul_label;

/// Chinese characters and kana of a station, one after the other.
fn spoken(station: &str) -> Vec<&'static str> {
    readings(station).map_or(Vec::new(), |r| r.split("  ").map(str::trim_start).filter(|s| !s.is_empty()).collect())
}
/// `stop?.code || other`
fn code_or<'a>(stop: Option<&'a StopLabel>, other: &'a str) -> &'a str {
    stop.map(|s| s.code.as_str()).filter(|s| !s.is_empty()).unwrap_or(other)
}

// Passenger information displays and original, locally drawn campaign art.

// The right-hand LCD and the narrow LED over the gangway occupy two
// adjacent rectangles in the passenger texture. The shell and printer must
// agree about this split, including the opposite cab of set 245.
pub fn gangway_led(code: &str, number: &str) -> bool {
    matches!(line_of(code), "K3" | "K4" | "K5") || code.starts_with("K2") && matches!(number, "2045" | "2545")
}

// Woojin set 519 at Gunja (7Xuj0rd0uHI) and set 510 on the way to
// Gwanghwamun (4l4nn5IjP1A). Keep these platform aliases line-specific.
fn line_five_alias(station: &str) -> Option<[&'static str; 2]> {
    Some(match station {
        "군자" => ["능동", "Neung-dong"],
        "동대문역사문화공원" => ["DDP", "DDP"],
        "광화문" => ["세종문화회관", "Sejong Center"],
        "종로3가" => ["탑골공원", "Tapgol Park"],
        _ => return None,
    })
}
pub fn gangway_board(p: &Pen, code: &str, next: &str, next_en: &str, door: f64, arriving: bool, en: bool) {
    let alias = line_five_alias(next).filter(|_| code.starts_with("K5"));
    let name = if en && !next_en.is_empty() { next_en } else { next };
    let caption = match alias {
        Some(alias) if !name.contains('(') => format!("{name}({})", alias[usize::from(en)]),
        _ => name.to_owned(),
    };
    rect(p, 0., 0., 640., 80., css("#161b21"), 0.);
    // The set 214 passage display (mPtTXbY8Wos) has green side indicators.
    // Sets on Lines 3 and 4 use the shared WHITE indicator treatment.
    if door != 0. && arriving {
        let x = if door < 0. { 19. } else { 621. };
        let d = if door < 0. { 1. } else { -1. };
        path(
            p,
            if code.starts_with("K2") { css("#90ff9a") } else { css("#ffffff") },
            &[x, 40., x + 43. * d, 10., x + 43. * d, 70.],
        );
    }
    let width = if door != 0. && arriving { 491. } else { 601. };
    metro_label(p, caption, 320., 42., 58., css("#ffec9a"), width, 600.);
}

// Use simulation seconds since the last departure / approach / stop.
// Only upload a new atlas when the visible page changes.
/// Station, door, transfer, readings, station, door.
const ARRIVAL_SEQUENCE: [f64; 6] = [2., 3., 4., 5., 6., 7.];
const METROPOLITAN_APPROACH: [f64; 7] = [0., 4., 2., 3., 1., 2., 6.];
const METROPOLITAN_TRAVEL: [f64; 6] = [5., 0., 1., 2., 3., 5.];
const PLATFORM_APPROACH: [f64; 6] = [0., 1., 2., 4., 0., 2.];
const LINE_FIVE_APPROACH: [f64; 7] = [0., 1., 2., 4., 0., 2., 7.];
const LINE_NINE_CYCLE: [f64; 9] = [0., 1., 2., 3., 8., 4., 5., 6., 7.];
pub fn passenger_page(code: &str, elapsed: f64, arriving: bool) -> f64 {
    let t = js::max(0., elapsed);
    let line = line_of(code);
    let turn = |t: f64, seconds: f64, pages: &[f64]| pages[((t / seconds).floor() % pages.len() as f64) as usize];
    match line {
        // Approximate dwell intervals from the Yongsan, Gangnam and Noryangjin
        // recordings. Align the first station page with the approach announcement.
        "K1" | "Kd" if !arriving && t < 9. => (t / 4.5).floor(),
        "K1" | "Kd" => turn(if arriving { t } else { t - 9. }, 3.5, &ARRIVAL_SEQUENCE),
        "K2" | "K3" => turn(t, 3., if arriving { &METROPOLITAN_APPROACH[..] } else { &METROPOLITAN_TRAVEL }),
        "K5" if arriving => turn(t, 3., &LINE_FIVE_APPROACH),
        "K4" | "K7" if arriving => turn(t, 3., &PLATFORM_APPROACH),
        "K9" => turn(t, 3.4, &LINE_NINE_CYCLE),
        "Ko" => (t / 4.).floor() % 4.,
        "Kg" if arriving => ((t / 3.).floor() + 1.) % 4.,
        "Kg" => (t / 5.).floor() % 2.,
        "Ka" => (t / 4.).floor() % 2.,
        "Kb" | "Kj" | "Kk" | "Kl" | "Km" | "Kn" | "Kp" => (t / 3.).floor() % 4.,
        "Kc" | "Kf" | "Kh" | "Ki" => (t / 2.8).floor() % 24.,
        "K4" | "K5" | "K6" | "K7" | "K8" => (t / 3.).floor() % 16.,
        _ => (t / 6.).floor() % 16.,
    }
}

// 311x27 at Sungkyunkwan University (yJE1I0CW4UE) and Gyeongui–Jungang
// at Oksu (tUBS7Ol5Fuo). Two rows of amber station and red door indications
// are drawn underneath the dot matrix mask shared by the train's decals.
pub fn korail_led(p: &Pen, w: f64, h: f64, next: &str, en: &str, arriving: bool, side: f64, page: f64, destination: &str) {
    let roman = page % 2. == 1.;
    let first = |list: &[&str]| list.iter().find(|s| !s.is_empty()).map_or(String::new(), |s| s.to_string());
    let station = if roman { first(&[en, next, destination]).to_uppercase() } else { first(&[next, destination]) };
    let led = css("#d3e84b");
    let orange = css("#ff932c");
    rect(p, 0., 0., w, h, css("#141417"), 0.);
    let y = if side != 0. { h * 0.27 } else { h * 0.5 };
    label(
        p,
        if roman {
            if arriving { "STATION" } else { "NEXT" }
        } else if arriving {
            "이 번 역"
        } else {
            "다 음 역"
        },
        0.228 * w,
        y,
        0.44 * h,
        led,
        w * 0.37,
        600.,
        false,
    );
    label(p, station, 0.688 * w, y, 0.45 * h, orange, w * 0.52, 600., false);
    if side != 0. {
        label(p, if roman { "DOOR" } else { "내리실문" }, 0.228 * w, h * 0.755, h * 0.43, led, w * 0.37, 600., false);
        let cx = w * 0.682;
        let dx = if side < 0. { -w * 0.146 } else { w * 0.146 };
        let cy = h * 0.755;
        path(
            p,
            css("#ff3032"),
            &[
                cx - dx,
                cy - h * 0.105,
                cx + dx * 0.38,
                cy - h * 0.105,
                cx + dx * 0.38,
                cy - h * 0.205,
                cx + dx,
                cy,
                cx + dx * 0.38,
                cy + h * 0.205,
                cx + dx * 0.38,
                cy + h * 0.105,
                cx - dx,
                cy + h * 0.105,
            ],
        );
    }
}
// Show only the selected service's calls on the moving strip (express trains
// pass the intermediate local stations). Station indices follow travel order.
pub fn strip(p: &Pen, stops: &[StopLabel], i: f64, y: f64, color: Ink, en: bool) {
    let start = js::max(0., js::min(i - 2., stops.len() as f64 - 5.));
    let calls = window(stops, start, 5.);
    rect(p, 0., y - 8., 640., 16., color, 0.);
    for (k, s) in calls.iter().enumerate() {
        let k = k as f64;
        let x = (k + 0.5) * 640. / calls.len() as f64;
        let active = k + start == i;
        dot(p, x, y, if active { 16. } else { 11. }, if active { YELLOW } else { WHITE });
        dot(p, x, y, 7., INK);
        if active {
            path(p, YELLOW, &[x - 12., y - 36., x + 12., y - 36., x, y - 20.]);
        }
        label(
            p,
            if en { &s.en } else { &s.name },
            x,
            y + 38.,
            if en { 20. } else { 24. },
            if active { YELLOW } else { WHITE },
            121.,
            700.,
            false,
        );
    }
}
// The 312000 and Seoul Metro door displays show four calls, with the
// highlighted stop second on Line 1 and third on Line 2 when space allows.
fn four_calls(p: &Pen, stops: &[StopLabel], i: f64, line: &str, en: bool) {
    if at(stops, i).is_none() {
        return;
    }
    let korail = line == "K1" || line == "Kd";
    let light = line != "K2";
    let text = |p: &Pen, s: &str, x: f64, y: f64, size: f64, color: Ink, max: f64, weight: f64| {
        label(p, s, x, y, size, color, max, weight, !korail)
    };
    let first = js::max(0., js::min(i - (if korail { 1. } else { 2. }), stops.len() as f64 - 4.));
    let span = window(stops, first, 4.);
    let dx = 640. / span.len() as f64;
    let y = if korail { 288. } else { 293. };
    let color = if korail {
        if line == "Kd" { css("#e6b41e") } else { css("#212577") }
    } else if light {
        css("#ba5617")
    } else {
        css("#43b43c")
    };
    let bg = if light { WHITE } else { css("#08090e") };
    let fg = if light { INK } else { WHITE };
    rect(p, 0., y - 11., 640., 22., color, 0.);
    for (k, s) in span.iter().enumerate() {
        let k = k as f64;
        let x = dx * (k + 0.5);
        let active = first + k == i;
        if active && k > 0. {
            for j in 0..3 {
                let j = j as f64;
                let a = x - dx / 2. + 22. * (j - 1.);
                path(
                    p,
                    if line == "Kd" { WHITE } else { YELLOW },
                    &[a - 8., y - 8., a + 2., y - 8., a + 10., y, a + 2., y + 8., a - 8., y + 8., a, y],
                );
            }
        }
        dot(p, x, y, 20., bg);
        dot(p, x, y, 18., if active { YELLOW } else { WHITE });
        text(p, &s.code, x, y + 1., 15., INK, 33., 700.);
        text(
            p,
            if korail || !en { &s.name } else { english(Some(s), &s.name) },
            x,
            if korail { 322. } else { 335. },
            if korail { 21. } else { 24. },
            if active && !korail { if light { color } else { YELLOW } } else { fg },
            dx - 24.,
            700.,
        );
        if korail {
            text(p, &s.en, x, 343., 15., fg, dx - 24., 500.);
        }
    }
}
// Yongsan (KwMqnVzstEk) and Guseong (W8O1hK-9WRw). The active stop
// occupies the second circle. The two fleets swap the ad and passenger
// panels. The opening side belongs to the stop and never to the ad's side.
fn korail_panel(
    p: &Pen,
    line: &str,
    stops: &[StopLabel],
    i: f64,
    next: &str,
    destination: &str,
    side: f64,
    arriving: bool,
    page: f64,
    service: &str,
) {
    let stop = at(stops, i);
    let links = links(stop);
    let bundang = line == "Kd";
    let badge = if bundang { css("#e7b21a") } else { css("#212577") };
    let red = css("#b62240");
    let dest_en = english(stops.iter().find(|s| s.name == destination), "");
    let summary = page < 2.;
    let headline = !arriving && summary;
    // Sinchang K1913 (BkeQf-1395Y, 00:46) and Dongincheon limited
    // express (A4MwjNZlwVE, 00:27). A local using express tracks is
    // still a local. The green Seoul service follows the printed map key.
    let tag = if service.starts_with("일반") {
        ""
    } else if service.contains("특급") {
        "(특급)"
    } else if service.contains("급행") {
        "(급행)"
    } else {
        ""
    };
    let tag_color = if service == "서울 급행" { css("#238044") } else { css("#cd3727") };
    rect(p, 0., 0., 640., 360., WHITE, 0.);
    path(p, css("#eceff8"), &[0., 0., 640., 0., 640., 124., 340., 48., 0., 85.]);
    operators::word(p, Operator::Rail, Slot::Word, [492., 16., 124., 34.], css("#212577"));
    let width = if headline {
        js::min(if !tag.is_empty() { 248. } else { 344. }, (js::length(destination) as f64 + 1.) * 69.)
    } else if !tag.is_empty() {
        152.
    } else {
        215.
    };
    let x = if headline { 320. - width * 0.5 - (if !tag.is_empty() { 137. } else { 65. }) } else { 44. };
    let y = if headline { 175. } else { 39. };
    let r = if headline { 48. } else { 25. };
    dot(p, x, y, r, badge);
    label(p, if bundang { "수인분당" } else { "1호선" }, x, y + 2., r * 0.61, WHITE, r * 1.66, 700., false);
    let dest_x = if headline {
        if !tag.is_empty() { 295. } else { 367. }
    } else if !tag.is_empty() {
        151.
    } else {
        184.
    };
    label(
        p,
        &format!("{}행", destination),
        dest_x,
        if headline { 151. } else { 26. },
        if headline { 69. } else { 30. },
        INK,
        width,
        700.,
        false,
    );
    if !dest_en.is_empty() {
        label(
            p,
            &format!("For {}", dest_en),
            dest_x,
            if headline { 213. } else { 54. },
            if headline { 35. } else { 19. },
            INK,
            width,
            500.,
            false,
        );
    }
    if !tag.is_empty() {
        label(
            p,
            tag,
            if headline { dest_x + width / 2. + 90. } else { 270. },
            if headline { 160. } else { 26. },
            if headline { 53. } else { 25. },
            tag_color,
            if headline { 156. } else { 82. },
            700.,
            false,
        );
    }
    if headline {
        return;
    }
    let secondary = if page == 5. { spoken(next) } else { Vec::new() };
    let transfer = (page == 4. || (page == 5. && secondary.is_empty())) && !links.is_empty();
    let terminal = arriving && page == 7. && i == stops.len() as f64 - 1. && i >= 0.;
    let door = !terminal && side != 0. && (page == 3. || page == 7. || summary);
    label(
        p,
        next,
        320.,
        if summary {
            104.
        } else if transfer || door || terminal {
            115.
        } else {
            136.
        },
        if summary { 62. } else { 68. },
        INK,
        560.,
        700.,
        false,
    );
    if terminal {
        label(p, "이번 역은", 166., 191., 37., INK, 166., 550., false);
        label(p, "종착역", 321., 191., 41., red, 129., 700., false);
        label(p, "입니다", 471., 191., 37., INK, 142., 550., false);
        label(p, "This stop is the last station.", 320., 234., 26., INK, 518., 500., false);
    } else if !secondary.is_empty() {
        for (k, value) in secondary.iter().enumerate() {
            let k = k as f64;
            label(p, value, 320., 191. + 36. * k, 32., INK, 560., 550., false);
        }
    } else if summary || (!door && !transfer) {
        label(
            p,
            english(stop, ""),
            320.,
            if summary { 154. } else { 199. },
            if summary { 30. } else { 40. },
            INK,
            570.,
            550.,
            false,
        );
    }
    if door {
        let left = side < 0.;
        let dir = if left { "왼쪽" } else { "오른쪽" };
        let message = format!("Doors open on the {}", if left { "left" } else { "right" });
        if summary {
            label(
                p,
                if page == 1. { message } else { format!("내리실 문은 {}입니다", dir) },
                320.,
                198.,
                33.,
                red,
                530.,
                700.,
                false,
            );
        } else {
            label(p, "내리실 문은", 176., 186., 40., INK, 205., 550., false);
            label(p, dir, 362., 186., 44., red, 132., 700., false);
            label(p, "입니다", 512., 186., 40., INK, 124., 550., false);
            label(p, message, 320., 232., 26., INK, 526., 500., false);
        }
        let edge = if left { 22. } else { 618. };
        let step = if left { 21. } else { -21. };
        path(p, red, &[edge, 198., edge + step, 184., edge + step, 212.]);
    }
    if summary || transfer {
        let dx = js::min(300., 598. / js::max(1., links.len() as f64));
        for (k, id) in links.iter().enumerate() {
            let k = k as f64;
            let cx = 320. + dx * (k - (links.len() as f64 - 1.) / 2.);
            let name = seoul_label(id);
            if summary {
                transfer_badge(p, id, cx - dx / 2. + 22., 243., 20.);
                label(p, if page == 1. { name.en } else { name.name }, cx + 21., 243., 25., INK, dx - 49., 700., false);
            } else {
                let radius = js::min(42., dx * 0.22);
                let color = line_ink(id).unwrap_or(badge);
                transfer_badge(p, id, cx - dx / 2. + radius + 4., 209., radius);
                label(p, &name.name, cx + radius, 193., 39., color, dx - radius * 2. - 11., 700., false);
                label(p, &name.en, cx + radius, 231., 23., INK, dx - radius * 2. - 11., 550., false);
            }
        }
    }
    four_calls(p, stops, i, line, page % 2. == 1.);
}
// The retrofitted 321000, Gyeongchun and Gyeonggang sets repeat one feed
// across *both* aisle monitors. See Mangwoo (BWuIm-UozYc), 61a-1gc26 and
// 61a-1gg09. An independent YELLOW/green footer survives the ad cut.
fn korail_ticker(
    p: &Pen,
    stop: Option<&StopLabel>,
    next: &str,
    destination: &str,
    side: f64,
    arriving: bool,
    page: f64,
    ad: f64,
    doors: &[Connection],
    seohae: bool,
    now: Option<f64>,
) {
    let en = page % 2. == 1.;
    let links = links(stop);
    let slot = page % 8.;
    let transfer = !links.is_empty() && slot >= 4.;
    let door = side != 0. && !transfer && slot % 4. >= 2.;
    let mut key = if en {
        if arriving { "Station" } else { "Next" }
    } else if arriving {
        "이번역"
    } else {
        "다음역"
    };
    let mut value = if en { english(stop, next) } else { next }.to_owned();
    if door {
        key = if en { "Door" } else { "내리실문" };
        value = if en {
            if side < 0. { "LEFT" } else { "RIGHT" }
        } else if side < 0. {
            "왼 쪽"
        } else {
            "오른쪽"
        }
        .to_owned();
    } else if transfer {
        key = if en { "Transfer" } else { "환승" };
        let id = &links[((js::floor(page / 8.) * 2. + js::floor((slot - 4.) / 2.)) % links.len() as f64) as usize];
        let route = seoul_label(id);
        let position = doors.iter().find(|d| d.code == *id).map(|d| d.position.as_str());
        let name = if en { route.en } else { route.name };
        value = match position {
            Some(position) => format!("{name} {position}"),
            None => name.to_owned(),
        };
    }
    for x in [0., 640.] {
        p.save();
        p.translate(x, 0.);
        // Seohae set 391G11–18: two door-mounted screens with a separate
        // clock and English station names on their own (2CYlpgcIr9M).
        let top = if seohae { 33. } else { 0. };
        p.save();
        p.translate(0., top);
        campaign(p, ad, 640., 274. - top);
        p.restore();
        rect(p, 0., 274., 640., 86., css("#131418"), 0.);
        if seohae {
            rect(p, 0., 0., 640., top, css("#131418"), 0.);
            if let Some(now) = now {
                label(p, local_time(now, true), 320., 17., 23., WHITE, 205., 700., false);
            }
        }
        if !arriving && slot == 0. {
            label(p, &format!("{}행", destination), 320., 318., 60., css("#82f048"), 597., 700., false);
        } else if seohae && en && !transfer && !door {
            label(p, &value, 320., 317., 58., css("#65ed49"), 606., 700., false);
        } else {
            let key_width = if door || transfer { 227. } else { 190. };
            let split = if js::length(&value) as f64 > 9. { key_width + 14. } else { 282. };
            label(p, key, split - key_width / 2. - 8., 317., 54., css("#ffdd51"), key_width - 20., 700., false);
            label(p, ":", split, 317., 50., css("#ffdd51"), 15., 700., false);
            let width = js::min(610. - split, js::max(169., js::length(&value) as f64 * 49.));
            label(p, &value, split + 16. + width / 2., 317., 58., css("#65ed49"), width, 700., false);
        }
        p.restore();
    }
    rect(p, 632., 0., 16., 360., css("#121416"), 0.);
}
// Earlier Line 2 aisle units, e.g. Jamsilsaenae (qEYiD_ZRFJ8). The 4:3
// screens run the same video and a single bilingual YELLOW caption.
fn metro_ticker(p: &Pen, stop: Option<&StopLabel>, next: &str, ad: f64, incheon: bool, en: bool, arriving: bool) {
    let caption = match english(stop, "") {
        "" => next.to_owned(),
        en => format!("{next}({en})"),
    };
    for x in [0., 640.] {
        p.save();
        p.translate(x, 0.);
        campaign(p, ad, 640., 288.);
        rect(p, 0., 288., 640., 72., css("#10171a"), 0.);
        // Incheon 1017, Singeomdanjungang (cpOWrmK3hys). The door arrow
        // is a separate red lamp on the housing, not part of the LCD.
        if incheon && !en {
            label(p, if arriving { "이번역 :" } else { "다음역 :" }, 141., 325., 49., css("#6bde62"), 205., 700., false);
            label(p, next, 419., 325., 50., css("#fbf076"), 328., 700., false);
        } else {
            metro_label(p, if incheon { english(stop, next) } else { &caption }, 320., 325., 52., css("#f4ee72"), 614., 700.);
        }
        p.restore();
    }
    rect(p, 632., 0., 16., 360., css("#121416"), 0.);
}
// Gangnam (B33AjuvCv4U, 00:04–00:22). The right-hand ad keeps playing.
// Suseo (Ll-mICu7-QQ, 00:03–00:28) uses a YELLOW-to-WHITE variant.
fn four_stop_panel(
    p: &Pen,
    line: &str,
    stops: &[StopLabel],
    i: f64,
    next: &str,
    dest: &str,
    side: f64,
    arriving: bool,
    page: f64,
) {
    let stop = at(stops, i);
    let links = links(stop);
    let light = line == "K3";
    let color = if light { css("#b85811") } else { css("#329733") };
    let fg = if light { INK } else { WHITE };
    let phase = page % 4.;
    let en = phase % 2. == 1.;
    if light {
        let mut bg = Gradient::linear(0., 0., 0., 202.);
        bg.add_color_stop(0., css("#edc625"));
        bg.add_color_stop(1., WHITE);
        p.set_fill_style(&bg);
        p.fill_rect(0., 0., 640., 360.);
    } else {
        rect(p, 0., 0., 640., 360., css("#08090e"), 0.);
    }
    rect(p, 0., 0., 640., 7., color, 0.);
    path(p, color, &[412., 4., 640., 4., 640., 44., 455., 44.]);
    metro_label(p, operators::ko(Operator::City), 83., 30., 18., fg, 135., 700.);
    metro_label(p, dest, 536., 24., 26., WHITE, 166., 700.);
    if phase == 3. && !links.is_empty() {
        metro_label(p, "환승", 320., 56., 36., fg, 620., 700.);
        metro_label(p, "Transfer", 320., 94., 25., fg, 620., 700.);
        let h = js::min(75., 144. / links.len() as f64);
        for (k, id) in links.iter().enumerate() {
            let k = k as f64;
            let y = 186. + h * (k - (links.len() as f64 - 1.) / 2.);
            let name = seoul_label(id);
            rect(p, 49., y - h * 0.4, 542., h * 0.8, line_ink(id).unwrap_or(INK), h * 0.4);
            transfer_badge(p, id, 320., y, h * 0.49);
            metro_label(p, &name.name, 167., y, h * 0.49, WHITE, 188., 700.);
            metro_label(p, &name.en, 472., y, h * 0.42, WHITE, 188., 700.);
        }
    } else if side != 0. && (phase == 2. || phase == 3.) {
        let left = side < 0.;
        metro_label(p, "내리실 문은", 159., 139., 49., fg, 251., 700.);
        metro_label(p, if left { "왼쪽" } else { "오른쪽" }, 370., 137., 56., if light { color } else { YELLOW }, 164., 700.);
        metro_label(p, "입니다", 529., 139., 49., fg, 144., 700.);
        metro_label(p, &format!("Doors open on the {}", if left { "left" } else { "right" }), 320., 205., 34., fg, 620., 700.);
    } else {
        metro_label(
            p,
            if en {
                if arriving { "This stop" } else { "Next stop" }
            } else if arriving {
                "이번역"
            } else {
                "다음역"
            },
            320.,
            63.,
            34.,
            fg,
            620.,
            700.,
        );
        dot(p, 101., 143., 57., color);
        metro_label(p, code_or(stop, &line[1..]), 101., 145., 37., WHITE, 98., 700.);
        metro_label(p, if en { english(stop, next) } else { next }, 390., 145., if en { 58. } else { 75. }, fg, 434., 700.);
        let languages = if page == 4. { spoken(next) } else { Vec::new() };
        if !languages.is_empty() {
            for (k, word) in languages.iter().enumerate() {
                let k = k as f64;
                metro_label(p, word, 320., 204. + 34. * k, 30., fg, 565., 550.);
            }
        } else {
            metro_label(p, if en { next } else { english(stop, "") }, 320., 227., 36., fg, 572., 550.);
        }
    }
    four_calls(p, stops, i, line, en);
}
// Fixed public route diagram on Line 2. The ring is not the list of
// remaining calls (a short-turn or branch run only selects its highlight).
fn line_two_map(p: &Pen, network: &Network, active: &StopLabel, dest: &str) {
    let ring = &route(Some(network), "K2").expect("Line 2").stops[..];
    let stations = match ring {
        [first, rest @ .., last] if first.code == last.code => &ring[..=rest.len()],
        _ => ring,
    };
    let mid = js::ceil(stations.len() as f64 / 2.);
    let green = css("#57b735");
    rect(p, 0., 0., 640., 360., css("#090f17"), 0.);
    rect(p, 0., 0., 640., 6., green, 0.);
    path(p, green, &[424., 4., 640., 4., 640., 42., 457., 42.]);
    metro_label(p, dest, 538., 23., 21., WHITE, 167., 700.);
    let stop = |s: &StopLabel, x: f64, y: f64, angle: f64| {
        let selected = s.code == active.code;
        dot(
            p,
            x,
            y,
            if selected { 10. } else { 6. },
            if selected {
                YELLOW
            } else if !links(Some(s)).is_empty() {
                WHITE
            } else {
                css("#c6d97a")
            },
        );
        dot(p, x, y, if selected { 4. } else { 2. }, css("#1c391d"));
        p.save();
        p.translate(x, y);
        p.rotate(angle);
        metro_label(p, &s.name, 32., -6., if selected { 16. } else { 13. }, if selected { YELLOW } else { WHITE }, 54., 600.);
        p.restore();
    };
    rect(p, 26., 105., 568., 6., green, 0.);
    rect(p, 26., 274., 568., 6., green, 0.);
    for x in [26., 588.] {
        rect(p, x, 106., 6., 171., green, 0.);
    }
    for (j, s) in stations.iter().enumerate() {
        let j = j as f64;
        let top = j < mid;
        let n = if top { mid } else { stations.len() as f64 - mid };
        let x = 29. + 562. * (if top { j } else { stations.len() as f64 - 1. - j }) / (n - 1.);
        let y = if top { 108. } else { 277. };
        let branch = match s.code.as_str() {
            "211" => route(Some(network), "K2S"),
            "234" => route(Some(network), "K2D"),
            _ => None,
        };
        if let Some(branch) = branch {
            let z = if top { 181. } else { 209. };
            let sign = if top { 1. } else { -1. };
            rect(p, x - 2., js::min(y, z), 4., js::abs(z - y), green, 0.);
            let dx = 36.;
            rect(p, x, z - 2., dx * (branch.stops.len() as f64 - 1.) * sign, 4., green, 0.);
            for (k, v) in branch.stops.iter().enumerate() {
                let k = k as f64;
                if k != 0. {
                    stop(v, x + dx * sign * k, z, if top { -0.88 } else { 0.88 });
                }
            }
        }
        stop(s, x, y, if top { -0.94 } else { 0.94 });
    }
}
fn route_diagram(p: &Pen, stops: &[StopLabel], i: f64, dark: bool) {
    // The schematic is restricted to this service. Gangdong must never point
    // to the Hanam branch on a Macheon train, or vice versa.
    if !dark {
        rect(p, 0., 18., 640., 342., css("#f7f7fa"), 0.);
    }
    let n = js::max(1., js::ceil(stops.len() as f64 / (if dark { 4. } else { 3. })));
    let dx = 556. / js::max(1., n - 1.);
    let dy = if dark { 77. } else { 111. };
    for (j, s) in stops.iter().enumerate() {
        let j = j as f64;
        let row = js::floor(j / n);
        let k = j % n;
        let dir = if row % 2. != 0. { -1. } else { 1. };
        let x = 320. + dir * (k - (n - 1.) / 2.) * dx;
        let y = (if dark { 88. } else { 105. }) + row * dy;
        let color = if dark {
            css("#97a649")
        } else if j < i {
            css("#c9c8ca")
        } else {
            css("#9668bd")
        };
        let active = j == i;
        if j + 1. < stops.len() as f64 {
            if k == n - 1. {
                rect(p, x - 3., y, 6., dy, color, 0.);
            } else {
                rect(p, x, y - 3., dx * dir, 6., color, 0.);
            }
        }
        dot(p, x, y, if active { 12. } else { 8. }, color);
        dot(
            p,
            x,
            y,
            if active { 9. } else { 6. },
            if active {
                YELLOW
            } else if !links(Some(s)).is_empty() {
                css("#ffce73")
            } else {
                WHITE
            },
        );
        p.save();
        p.translate(x + 4., y - 16.);
        p.rotate(if dark { -0.61 } else { -0.81 });
        label(
            p,
            &s.name,
            13.,
            0.,
            if active { 17. } else { 14. },
            if dark {
                if active { YELLOW } else { WHITE }
            } else if active {
                css("#621b98")
            } else {
                INK
            },
            57.,
            700.,
            false,
        );
        p.restore();
    }
}
// Dongjak on set 450 (JFPudC1PYYY, 00:07–00:28) has the same six-call
// strip and capsule as Line 5. Only the latter shows the branch diagram.
fn six_stop_panel(
    p: &Pen,
    line: &str,
    stops: &[StopLabel],
    i: f64,
    next: &str,
    destination: &str,
    side: f64,
    stopped: bool,
    near: bool,
    page: f64,
) {
    let stop = at(stops, i);
    let links = links(stop);
    let color = if line == "K4" { css("#77b7e1") } else { css("#a27acc") };
    let phase = page % 4.;
    let map = line == "K5" && !stopped && !near && phase == 3.;
    if map {
        route_diagram(p, stops, i, false);
    }
    rect(p, 0., 0., 640., 15., color, 0.);
    path(p, color, &[513., 12., 640., 12., 640., 41., 536., 41.]);
    metro_label(p, &format!("{}행", destination), 582., 23., 20., WHITE, 93., 700.);
    if map {
        return;
    }
    // The end of the approach sequence shows a crossed-out train door
    // above a bilingual station notice (AtS9SYdDJV4, 01:27).
    if line == "K5" && page == 7. {
        let name = line_five_alias(next).map_or(next.to_owned(), |alias| format!("{next}({})", alias[0]));
        dot(p, 320., 148., 92., css("#df3b27"));
        dot(p, 320., 148., 78., css("#26272d"));
        for x in [266., 322.] {
            rect(p, x, 92., 52., 110., css("#e5e7ee"), 6.);
            rect(p, x + 9., 102., 34., 53., css("#303744"), 7.);
            rect(p, x, 174., 52., 10., color, 0.);
        }
        path(p, css("#df3b27"), &[247., 93., 261., 79., 393., 203., 379., 217.]);
        metro_label(p, "이번 역은", 89., 278., 31., WHITE, 129., 700.);
        metro_label(p, name, 334., 278., 34., YELLOW, 328., 700.);
        metro_label(p, "입니다", 565., 278., 31., WHITE, 115., 700.);
        metro_label(p, &format!("This Stop is {}", english(stop, next)), 320., 321., 27., WHITE, 574., 500.);
        return;
    }
    let first = js::max(0., js::min(i - 4., stops.len() as f64 - 6.));
    let span = window(stops, first, 6.);
    let dx = 542. / js::max(1., span.len() as f64 - 1.);
    if span.len() as f64 > 1. {
        rect(p, 49., 273., 542., 8., color, 0.);
    }
    for (k, s) in span.iter().enumerate() {
        let k = k as f64;
        let active = first + k == i;
        let x = if span.len() as f64 == 1. { 320. } else { 49. + k * dx };
        dot(p, x, 277., 18., WHITE);
        dot(p, x, 277., 16., if active { YELLOW } else { color });
        metro_label(p, &s.code, x, 278., 14., if active { INK } else { WHITE }, 29., 700.);
        metro_label(p, &s.name, x, 312., 20., if active { YELLOW } else { WHITE }, 95., 700.);
        metro_label(p, &s.en, x, 336., 13., if active { YELLOW } else { WHITE }, 92., 500.);
    }
    if phase == 1. && !links.is_empty() {
        metro_label(p, "환승", 320., 55., 33., WHITE, 620., 700.);
        let h = js::min(65., 155. / links.len() as f64);
        for (j, id) in links.iter().enumerate() {
            let j = j as f64;
            let y = 159. + (j - (links.len() as f64 - 1.) * 0.5) * h;
            let c = line_ink(id).unwrap_or(INK);
            rect(p, 0., y - h * 0.37, 640., h * 0.74, c, 0.);
            transfer_badge(p, id, 320., y, h * 0.46);
            metro_label(p, seoul_label(id).name, 179., y, h * 0.51, WHITE, 194., 700.);
            metro_label(p, seoul_label(id).en, 467., y, h * 0.43, WHITE, 193., 700.);
        }
    } else if (phase == 2. || (phase == 1. && links.is_empty())) && side != 0. {
        metro_label(p, "내리실 문은", 193., 129., 42., WHITE, 205., 700.);
        metro_label(p, if side < 0. { "왼쪽" } else { "오른쪽" }, 370., 129., 44., YELLOW, 131., 700.);
        metro_label(p, "입니다", 509., 129., 42., WHITE, 132., 700.);
        metro_label(
            p,
            &format!("Doors are on your {}", if side < 0. { "left" } else { "right" }),
            320.,
            188.,
            34.,
            WHITE,
            620.,
            700.,
        );
    } else {
        metro_label(p, if near || stopped { "이번역" } else { "다음역" }, 320., 56., 33., WHITE, 620., 700.);
        rect(p, 0., 133., 640., 43., color, 0.);
        rect(p, 68., 90., 504., 134., color, 65.);
        rect(p, 76., 98., 488., 118., WHITE, 59.);
        dot(p, 136., 157., 48., if line == "K4" { css("#217ab8") } else { css("#8756aa") });
        metro_label(p, code_or(stop, &line[1..]), 136., 159., 36., WHITE, 84., 700.);
        metro_label(p, next, 364., 139., 52., INK, 331., 700.);
        metro_label(p, english(stop, ""), 364., 186., 25., INK, 319., 550.);
    }
}
// Vertical strips on Line 6 and the older Line 8 fleet (wAvtx0caH6Q,
// 00:02–00:17). The revised Line 7 page keeps the station above a route
// diagram or bilingual door message (48NcSGa1jCY, 00:06 and 01:11).
fn vertical_panel(
    p: &Pen,
    line: &str,
    stops: &[StopLabel],
    i: f64,
    next: &str,
    destination: &str,
    side: f64,
    stopped: bool,
    near: bool,
    page: f64,
    doors: &[Connection],
    now: Option<f64>,
) {
    let stop = at(stops, i);
    let links = links(stop);
    let phase = page % 8.;
    let en = phase % 4. == 1.;
    let dest = if line == "K6" && destination == "응암" { "응암순환" } else { destination };
    let color = if line == "K6" { css("#bb652d") } else { line_ink(line).unwrap() };
    let mut bg = Gradient::linear(0., 0., 0., 169.);
    let seven = line == "K7";
    bg.add_color_stop(0., if seven { css("#172217") } else { css("#163560") });
    bg.add_color_stop(1., css("#11151b"));
    p.set_fill_style(&bg);
    p.fill_rect(0., 0., 640., 360.);
    if seven {
        metro_label(p, if near || stopped { "이번 역" } else { "다음 역" }, 56., 23., 21., WHITE, 102., 700.);
        for (n, link) in links.iter().take(3).enumerate() {
            let n = n as f64;
            transfer_badge(p, link, 25. + n * 31., 66., 15.);
        }
    } else {
        metro_label(p, operators::ko(Operator::City), 70., 26., 16., WHITE, 118., 700.);
        metro_label(
            p,
            if en {
                format!("To {}", english(stops.iter().find(|s| s.name == destination), destination))
            } else {
                format!("{} 행", dest)
            },
            313.,
            30.,
            39.,
            WHITE,
            326.,
            550.,
        );
    }
    if let Some(now) = now {
        metro_label(p, local_time(now, false), 580., 29., 31., WHITE, 104., 500.);
    }
    // The train advances *up* the strip. Select by index rather than
    // station name to keep the two Eungam visits distinct.
    let first = js::max(0., js::min(i - 1., stops.len() as f64 - 4.));
    rect(p, 510., 65., 12., 295., color, 0.);
    for (k, s) in window(stops, first, 4.).iter().enumerate() {
        let k = k as f64;
        let active = first + k == i;
        let y = 316. - 76. * k;
        dot(p, 516., y, if active { 7. } else { 4. }, if active { YELLOW } else { WHITE });
        let name = if en { &s.en } else { &s.name };
        metro_label(p, name, 580., y, 22., if active { YELLOW } else { WHITE }, 108., 500.);
        for (n, id) in self::links(Some(s)).iter().take(3).enumerate() {
            let n = n as f64;
            transfer_badge(p, id, 493. - n * 25., y, 12.);
        }
    }
    if phase % 4. == 2. && !links.is_empty() {
        metro_label(p, "환 승", 98., 167., 48., WHITE, 158., 500.);
        metro_label(p, "TRANSFER", 98., 225., 29., WHITE, 154., 500.);
        let d = js::min(123., 223. / links.len() as f64);
        for (k, id) in links.iter().enumerate() {
            let k = k as f64;
            let x = 304. + d * (k - (links.len() as f64 - 1.) * 0.5);
            transfer_badge(p, id, x, 178., d * 0.43);
            let position = doors.iter().find(|v| v.code == *id).map(|d| d.position.as_str());
            if let Some(position) = position {
                metro_label(p, position, x, 253., 26., WHITE, d - 2., 700.);
            }
        }
    } else if seven {
        // Jayang (h8Xt3itfcJQ) is shown with the park name on the LCD.
        let park = next == "자양" && stop.is_some_and(|s| s.code == "728");
        dot(p, 145., 70., 35., color);
        metro_label(p, code_or(stop, "7"), 145., 72., 26., WHITE, 62., 700.);
        metro_label(p, if park { "자양(뚝섬한강공원)" } else { next }, 312., 51., 41., WHITE, 247., 700.);
        metro_label(
            p,
            if park { "Jayang (Ttukseom Hangang Park)" } else { english(stop, "") },
            312.,
            92.,
            24.,
            WHITE,
            247.,
            700.,
        );
        if side != 0. && (near || stopped || phase % 4. == 1.) {
            metro_label(p, "내리실 문은", 108., 217., 33., WHITE, 177., 700.);
            metro_label(p, if side < 0. { "왼쪽" } else { "오른쪽" }, 254., 215., 39., css("#59c9fb"), 111., 700.);
            metro_label(p, "입니다", 362., 217., 33., WHITE, 101., 700.);
            metro_label(
                p,
                &format!("Doors are on your {}", if side < 0. { "LEFT" } else { "RIGHT" }),
                219.,
                272.,
                29.,
                WHITE,
                392.,
                700.,
            );
        } else {
            p.save();
            p.translate(0., 112.);
            p.scale(0.67, 0.69);
            route_diagram(p, stops, i, true);
            p.restore();
        }
    } else if !near && !stopped && phase >= 6. {
        let lines = [
            "쾌적한 지하철을 위해",
            "휴대전화는 진동으로",
            "설정해 주세요.",
            "동영상이나 음악을",
            "감상하실 때에는",
            "이어폰을 이용해 주세요.",
        ];
        for k in 0..4 {
            let k = k as f64;
            metro_label(p, lines[(k + (phase - 6.) * 2.) as usize], 210., 108. + 60. * k, 36., WHITE, 379., 500.);
        }
    } else {
        let soft = css("#cacdd0");
        metro_label(
            p,
            if en {
                "STATION"
            } else if near || stopped {
                "이 번 역"
            } else {
                "다 음 역"
            },
            86.,
            141.,
            37.,
            soft,
            147.,
            500.,
        );
        metro_label(p, if en { english(stop, next) } else { next }, 296., 141., 56., css("#fff26b"), 239., 600.);
        if side != 0. {
            metro_label(p, if en { "DOOR" } else { "내리실문" }, 86., 277., 37., soft, 146., 500.);
            metro_label(
                p,
                if en {
                    if side < 0. { "LEFT" } else { "RIGHT" }
                } else if side < 0. {
                    "왼 쪽"
                } else {
                    "오 른 쪽"
                },
                296.,
                277.,
                54.,
                css("#4eb9ff"),
                231.,
                600.,
            );
        }
    }
}
// AREX 223, A2075 Seoul to Hongik Univ. The full diagram and five-stop
// views, door messages and the gangway ticker share an atlas. The service
// provides the stop order and transfers. The timing is an approximation.
// https://wmiraew.tistory.com/374
// https://www.youtube.com/watch?v=A2Oj4Jx2TTQ
const AIRPORT_NAMES: [(&str, [&str; 2]); 14] = [
    ("서울역", ["ソウル駅", "首尔站"]),
    ("공덕", ["孔徳", "孔德"]),
    ("홍대입구", ["弘大入口", "弘大入口"]),
    ("디지털미디어시티", ["デジタル メディア シティ", "数码媒体城"]),
    ("마곡나루", ["麻谷ナル", "麻谷渡口"]),
    ("김포공항", ["金浦空港", "金浦机场"]),
    ("계양", ["桂陽", "桂阳"]),
    ("검암", ["黔岩", "黔岩"]),
    ("청라국제도시", ["青羅 国際都市", "青罗国际城"]),
    ("영종", ["永宗", "永宗"]),
    ("운서", ["雲西", "云西"]),
    ("공항화물청사", ["空港貨物 ターミナル", "机场货运楼"]),
    ("인천공항1터미널", ["仁川 国際空港 1ターミナル", "仁川机场 1号航站楼"]),
    ("인천공항2터미널", ["仁川 国際空港 2ターミナル", "仁川机场 2号航站楼"]),
];

fn airport_panel(
    p: &Pen,
    stops: &[StopLabel],
    i: f64,
    next: &str,
    dest: &str,
    side: f64,
    arriving: bool,
    page: f64,
    car: &str,
    opened: f64,
) {
    let navy = css("#103574");
    let accent = css("#007bbf");
    let pale = css("#b0bdce");
    let black = css("#15273e");
    let en = page % 2. == 1.;
    let lang = page % 4.;
    let stop = at(stops, i);
    let destination = stops.iter().find(|s| s.name == dest);
    rect(p, 0., 0., 1280., 360., css("#dbe4f4"), 0.);
    rect(p, 16., 1., 1248., 55., navy, 10.);
    label(p, "A’REX", 100., 30., 35., WHITE, 128., 850., false);
    rect(p, 175., 10., 2., 38., WHITE, 0.);
    label(p, if en { "Car No." } else { "호차번호" }, 220., 18., 13., WHITE, 72., 700., false);
    label(p, car, 220., 39., 22., WHITE, 72., 700., false);
    rect(p, 267., 10., 2., 38., WHITE, 0.);
    label(
        p,
        if en { format!("To {}", english(destination, dest)) } else { format!("{}행", dest) },
        488.,
        30.,
        28.,
        WHITE,
        398.,
        700.,
        false,
    );
    rect(p, 735., 10., 230., 36., css("#dfebff"), 18.);
    rect(p, 978., 10., 262., 36., css("#dfebff"), 18.);
    label(p, if en { "Railroad Police   1588-7722" } else { "범죄신고   1588-7722" }, 850., 29., 18., navy, 208., 700., false);
    label(
        p,
        if en { "Lost & Found   1599-7788" } else { "콜센터 · 유실물   1599-7788" },
        1109.,
        29.,
        18.,
        navy,
        238.,
        700.,
        false,
    );
    rect(p, 16., 66., 1248., 222., css("#f4f7ff"), 11.);
    let door = if side < 0. { "왼쪽" } else { "오른쪽" };
    let way = if side < 0. { "left" } else { "right" };
    let arrival = arriving && page % 4. < 2.;
    if arrival {
        label(p, if en { "This stop" } else { "이번 역은" }, 231., 135., 43., black, 276., 700., false);
        label(p, if en { english(stop, next) } else { next }, 724., 135., 67., accent, 661., 700., false);
        if !en {
            label(p, "입니다", 1138., 136., 43., black, 163., 700., false);
        }
        label(p, if en { next } else { english(stop, "") }, 640., 193., 30., black, 650., 550., false);
        if side != 0. {
            label(
                p,
                if en { format!("Doors open on the {way}") } else { format!("내리실 문은 {}입니다", door) },
                640.,
                249.,
                35.,
                navy,
                620.,
                700.,
                false,
            );
        }
    } else {
        let span = if page % 8. >= 4. { 5. } else { stops.len() as f64 };
        let first = js::max(0., js::min(i - 2., stops.len() as f64 - span));
        let list = window(stops, first, span);
        // The airport is always on the left of the diagram.
        let order = |s: Option<&StopLabel>| s.map_or(-1., |s| index_of(&AIRPORT_NAMES, |n| n.0 == s.name));
        let reverse = order(stops.first()) < order(stops.last());
        let dx = js::min(244., 1124. / js::max(1., list.len() as f64 - 1.));
        let place = |n: f64| 640. + (n - (list.len() as f64 - 1.) / 2.) * dx * (if reverse { -1. } else { 1. });
        let left = js::min(place(0.), place(list.len() as f64 - 1.));
        let width = dx * (list.len() as f64 - 1.);
        rect(p, left, 163., width, 14., navy, 0.);
        if i > first {
            let end = place(i - first);
            rect(p, js::min(place(0.), end), 163., js::abs(place(0.) - end), 14., pale, 0.);
        }
        for (k, call) in list.iter().enumerate() {
            let k = k as f64;
            let x = place(k);
            let active = k + first == i;
            let done = k + first < i;
            let c = if active {
                accent
            } else if done {
                css("#6a7997")
            } else {
                black
            };
            let translated = AIRPORT_NAMES.iter().find(|n| n.0 == call.name).and_then(|n| at(&n.1, lang - 2.));
            let name = if lang == 1. { english(Some(call), &call.name) } else { translated.copied().unwrap_or(&call.name) };
            let head = ["인천공항", "공항화물", "청라", "디지털", "김포"].into_iter().find(|h| lang == 0. && name.starts_with(h));
            let mut rows: Vec<&str> = match head {
                Some(head) => std::iter::once(head).chain(name[head.len()..].split(' ')).collect(),
                None => name.split(' ').collect(),
            };
            let (start, middle);
            if rows.len() > 3 {
                start = rows[..2].join(" ");
                middle = rows[2..rows.len() - 1].join(" ");
                rows = vec![&start, &middle, rows[rows.len() - 1]];
            }
            let lines = rows;
            for (j, line) in lines.iter().enumerate() {
                let j = j as f64;
                label(
                    p,
                    line,
                    x,
                    136. - (lines.len() as f64 - 1. - j) * 23.,
                    if lang == 1. { 18. } else { 21. },
                    c,
                    dx - 5.,
                    700.,
                    false,
                );
            }
            dot(
                p,
                x,
                170.,
                if active { 22. } else { 17. },
                if active {
                    accent
                } else if done {
                    pale
                } else {
                    navy
                },
            );
            dot(p, x, 170., 13., WHITE);
            if ["인천공항1", "인천공항2", "김포공항"].iter().any(|n| call.name.starts_with(n)) {
                label(p, "✈", x, 170., 18., navy, 22., 700., false);
            }
            for (j, id) in links(Some(call)).iter().take(4).enumerate() {
                let j = j as f64;
                let color = line_ink(id).unwrap_or(navy);
                let w = js::min(dx - 5., 138.);
                rect(p, x - w / 2., 195. + j * 21., w, 19., color, 9.);
                let transfer = seoul_label(id);
                label(
                    p,
                    if lang == 1. { transfer.en } else { transfer.name },
                    x,
                    205. + j * 21.,
                    15.,
                    WHITE,
                    w - 7.,
                    700.,
                    false,
                );
            }
        }
    }
    // Keep the lamp swatches separate from the visible LED on the gangway.
    rect(p, 0., 300., 1280., 60., css("#0a111a"), 0.);
    let station = if en { english(stop, next) } else { next };
    label(p, station, 640., 330., 47., WHITE, 724., 700., false);
    if side != 0. {
        label(
            p,
            if side < 0. { "◀◀" } else { "▶▶" },
            if side < 0. { 158. } else { 1122. },
            330.,
            39.,
            css("#53ebc9"),
            94.,
            700.,
            false,
        );
    }
    for s in [-1., 1.] {
        rect(p, if s < 0. { 0. } else { 1220. }, 300., 60., 60., if opened == s { css("#16ff85") } else { css("#626c75") }, 0.);
    }
}
/// What the displays inside of a car show at one moment.
#[derive(Clone, Copy)]
pub struct View<'a> {
    pub code: &'a str,
    pub stops: &'a [StopLabel],
    pub network: Option<&'a Network>,
    pub next: &'a str,
    pub destination: &'a str,
    pub side: f64,
    pub stopped: bool,
    pub near: bool,
    pub page: f64,
    /// Index of `next`, or -1.
    pub i: f64,
    pub now: Option<f64>,
    /// None: one after another, with the pages.
    pub ad: Option<f64>,
    pub car: &'a str,
    pub opened: f64,
    pub vehicle: &'a str,
    pub service_type: &'a str,
    pub speed_kmh: f64,
    pub remaining: f64,
}
pub fn passenger(p: &Pen, view: &View) {
    let View {
        code,
        stops,
        network,
        next,
        destination,
        side,
        stopped,
        near,
        page,
        i,
        now,
        ad,
        car,
        opened,
        vehicle,
        service_type,
        speed_kmh,
        remaining,
    } = *view;
    let mut ad = ad.unwrap_or((page / 4.).floor());
    if code == "Ke" {
        airport_panel(p, stops, i, next, destination, side, near || stopped, page, car, opened);
        return;
    }
    let line = line_of(code);
    let color = route_ink(network, code).or(line_ink(line)).unwrap_or(css("#1356a7"));
    // Keep branch displays local. Do not advertise Jamsil access on the
    // Seongsu shuttle or Incheon on a train for Sinchang.
    if ad == 0. {
        if line == "K1" && stops.iter().any(|s| s.name == "인천") {
            ad = 4.;
        }
        if line == "Kd" && stops.iter().any(|s| s.name == "서울숲") {
            ad = 5.;
        }
        if line == "K7" && stops.iter().any(|s| s.name == "자양") {
            ad = 6.;
        }
        if (line == "K2" || line == "K8") && stops.iter().any(|s| s.name == "잠실") {
            ad = 7.;
        }
    }
    if matches!(line, "Kb" | "Kj" | "Kk" | "Kl" | "Km" | "Kn" | "Kp") {
        let line_stops = route(network, line).map_or(stops, |l| &l.stops);
        light_rail(
            p,
            line,
            &Feed {
                stops,
                line_stops,
                i,
                next,
                destination,
                side,
                arriving: near || stopped,
                page,
                ad,
                now,
                speed: speed_kmh,
                remaining,
                vehicle,
            },
        );
        return;
    }
    if line == "Ko" {
        gtx(p, stops, network, i, next, destination, side, near || stopped, page, now, speed_kmh);
        return;
    }
    if line == "Kg" {
        dx_line(p, stops, i, next, destination, side, page, route(network, "Kg").map_or(stops, |l| &l.stops));
        p.save();
        p.translate(640., 0.);
        campaign(p, ad, 540., 304.);
        rect(p, 540., 0., 100., 360., css("#122b54"), 0.);
        rect(p, 0., 304., 640., 56., css("#081936"), 0.);
        operators::word(p, Operator::Shinbundang, Slot::WordOnDark, [549., 11., 82., 30.], WHITE);
        label(p, &format!("{}행", destination), 590., 89., 22., YELLOW, 92., 700., false);
        if let Some(now) = now {
            label(p, local_time(now, false), 590., 214., 26., WHITE, 87., 700., false);
        }
        label(p, if near || stopped { "이번 역" } else { "다음 역" }, 89., 332., 31., WHITE, 144., 700., false);
        label(p, if page % 2. != 0. { english(at(stops, i), next) } else { next }, 346., 332., 35., YELLOW, 349., 700., false);
        p.restore();
        return;
    }
    let doors = transfer_doors(code, stops, i, service_type);
    let shown = !doors.is_empty() || !car.is_empty() && matches!(line, "K2" | "K3" | "K4" | "K5" | "K7");
    let platform = at(stops, i).filter(|_| (near || stopped) && shown);
    if line == "Ka" || (line == "K2" && !vehicle.is_empty() && !gangway_led(code, vehicle)) {
        metro_ticker(p, at(stops, i), next, ad, line == "Ka", page % 2. == 1., near || stopped);
        return;
    }
    if line == "K4" || line == "K5" || line == "K6" || line == "K7" || line == "K8" {
        rect(p, 0., 0., 1280., 360., css("#08090e"), 0.);
        if let (Some(stop), true) = (platform, page == 4. && line != "K6" && line != "K8") {
            transfer_platform(p, code, stop, &doors, car, now);
        } else if line == "K4" || line == "K5" {
            six_stop_panel(p, line, stops, i, next, destination, side, stopped, near, page);
        } else {
            vertical_panel(p, line, stops, i, next, destination, side, stopped, near, page, &doors, now);
        }
        p.save();
        p.translate(640., 0.);
        campaign(p, ad, 640., if gangway_led(code, vehicle) { 280. } else { 360. });
        p.restore();
        return;
    }
    if line == "K9" {
        let express = code == "K9X" || service_type == "급행";
        if let (true, Some(whole)) = (page == 8., route(network, "K9").filter(|l| !l.stops.is_empty())) {
            line_nine_map(p, &whole.stops, next, destination, express, now);
            return;
        }
        line_nine(p, stops, i, next, destination, side, stopped || near, page, express, now, &doors, number(car));
        p.save();
        p.translate(640., 0.);
        campaign(p, ad, 640., 360.);
        p.restore();
        return;
    }
    if matches!(line, "Kc" | "Kf" | "Kh" | "Ki") {
        korail_ticker(p, at(stops, i), next, destination, side, near || stopped, page, ad, &doors, line == "Ki", now);
        return;
    }
    if line == "K1" || line == "Kd" {
        p.save();
        p.translate(if line == "Kd" { 640. } else { 0. }, 0.);
        campaign(p, ad, 640., 360.);
        p.restore();
        p.save();
        p.translate(if line == "Kd" { 0. } else { 640. }, 0.);
        if let (Some(stop), true) = (platform, page == 6.) {
            transfer_platform(p, code, stop, &doors, car, now);
        } else {
            korail_panel(p, line, stops, i, next, destination, side, near || stopped, page, service_type);
        }
        p.restore();
        rect(p, 632., 0., 16., 360., css("#121416"), 0.);
        return;
    }
    let stop = at(stops, i);
    let en = page % 2. == 1.;
    // Interchange IDs are resolved by the network builder (e.g. distinguish
    // the two unrelated stations named 신촌).
    let links = links(stop);
    let round = code == "K2" && stops.len() > 1 && stops[0].name == stops[stops.len() - 1].name;
    let inner = round && [1., -42.].contains(&(number(&stops[1].code) - number(&stops[0].code)));
    let dest = if round {
        if en {
            if inner { "Inner Circle" } else { "Outer Circle" }
        } else if inner {
            "내선순환"
        } else {
            "외선순환"
        }
        .to_owned()
    } else if en {
        stops.iter().find(|s| s.name == destination).map_or(destination, |s| &s.en).to_owned()
    } else {
        format!("{}행", destination)
    };
    if line == "K2" || line == "K3" {
        let ring = network.filter(|_| line == "K2" && page == 5. && route(network, "K2").is_some_and(|l| !l.stops.is_empty()));
        if let (Some(stop), Some(network)) = (stop, ring) {
            line_two_map(p, network, stop, &dest);
        } else if let (Some(stop), true) = (platform, page == 6.) {
            transfer_platform(p, code, stop, &doors, car, now);
        } else {
            four_stop_panel(p, line, stops, i, next, &dest, side, near || stopped, page);
        }
        p.save();
        p.translate(640., 0.);
        campaign(p, ad, 640., if gangway_led(code, vehicle) { 280. } else { 360. });
        p.restore();
        rect(p, 632., 0., 16., 360., css("#121416"), 0.);
        return;
    }
    rect(p, 0., 0., 1280., 360., INK, 0.);
    rect(p, 0., 0., 640., 75., color, 0.);
    label(
        p,
        if en {
            if near || stopped { "Now" } else { "Next" }
        } else if near || stopped {
            "이번 역"
        } else {
            "다음 역"
        },
        121.,
        40.,
        44.,
        WHITE,
        195.,
        700.,
        false,
    );
    label(p, dest, 443., 40., 40., WHITE, 337., 700., false);
    if let Some(stop) = stop.filter(|s| !s.code.is_empty()) {
        dot(p, 83., 175., 57., color);
        dot(p, 83., 175., 50., WHITE);
        label(p, &stop.code, 83., 178., 39., INK, 95., 700., false);
    }
    label(p, if en { english(stop, next) } else { next }, 382., 155., if en { 71. } else { 97. }, YELLOW, 453., 800., false);
    label(p, if en { next } else { english(stop, "") }, 382., 228., 36., WHITE, 442., 550., false);
    if side != 0. {
        rect(p, 0., 278., 640., 82., css("#10533e"), 0.);
        label(
            p,
            if en {
                format!("Doors open on the {}", if side < 0. { "left" } else { "right" })
            } else {
                format!("내리실 문은 {}입니다", if side < 0. { "왼쪽" } else { "오른쪽" })
            },
            320.,
            322.,
            42.,
            WHITE,
            565.,
            700.,
            false,
        );
    }
    p.save();
    p.translate(640., 0.);
    if !stopped && !near && page % 4. < 2. {
        campaign(p, js::floor(page / 4.), 640., 360.);
    } else {
        rect(p, 0., 0., 640., 75., color, 0.);
        label(p, if en { "Route information" } else { "정차역 안내" }, 320., 40., 41., WHITE, 620., 700., false);
        strip(p, stops, i, 149., color, en);
        if !links.is_empty() {
            label(p, if en { "Transfer" } else { "갈아타실 곳" }, 105., 282., 30., WHITE, 167., 700., false);
            let width = 404. / links.len() as f64;
            let mut x = 198.;
            for id in links.iter() {
                let c = route_ink(network, id).or(line_ink(id)).unwrap_or(css("#2577a1"));
                rect(p, x, 247., width - 7., 68., c, 31.);
                let name = seoul_label(id);
                label(p, if en { name.en } else { name.name }, x + (width - 7.) / 2., 283., 32., WHITE, width - 21., 700., false);
                x += width;
            }
        } else {
            label(p, if en { "Watch your step" } else { "내리실 때 발빠짐 주의" }, 320., 287., 39., YELLOW, 589., 700., false);
        }
    }
    p.restore();
    rect(p, 632., 0., 16., 360., css("#121416"), 0.);
}

/// Values the drawings of `scripts/port/canvas/*.mjs` are made from.
#[cfg(test)]
pub(super) mod cases {
    use super::*;
    use crate::lines::Line;
    use serde_json::Value;
    use std::sync::Arc;

    pub fn text(v: &Value) -> &str {
        v.as_str().unwrap_or_default()
    }
    pub fn num(v: &Value) -> f64 {
        v.as_f64().unwrap_or(f64::INFINITY)
    }
    pub fn stop(v: &Value) -> StopLabel {
        let links = v["transfers"].as_array().map(|list| list.iter().map(|t| text(t).into()).collect());
        let word = |k: &str| text(&v[k]).to_owned();
        let coord = |k: &str| v[k].as_f64().unwrap_or(0.);
        StopLabel { name: word("name"), en: word("en"), code: word("code"), d: coord("d"), x: coord("x"), y: coord("y"), transfers: links, ..StopLabel::default() }
    }
    pub fn network(v: &Value) -> Network {
        let line = |l: &Value| {
            let stops = l["stops"].as_array().unwrap().iter().map(stop).collect();
            Arc::new(Line { code: text(&l["code"]).into(), color: text(&l["color"]).into(), stops, ..Line::default() })
        };
        v.as_array().unwrap().iter().map(line).collect()
    }
    /// The calls `from..to` of a line, in the order of travel.
    pub fn calls(net: &Network, v: &Value) -> Vec<StopLabel> {
        let all = &route(Some(net), text(&v["code"])).unwrap().stops;
        let mut stops = all[num(&v["from"]) as usize..num(&v["to"]) as usize].to_vec();
        if v["back"] == true {
            stops.reverse();
        }
        stops
    }
}

#[cfg(test)]
mod tests {
    use super::cases::{calls, num, text};
    use super::*;

    #[test]
    fn displays_equal_the_web() {
        let web = seoul_canvas::trace::Web::run("lcd");
        let net = cases::network(&web.values["network"]);
        for row in web.values["pages"].as_array().unwrap() {
            assert_eq!(passenger_page(text(&row[0]), num(&row[1]), row[2] == true), num(&row[3]), "{row}");
        }
        for row in web.values["led"].as_array().unwrap() {
            assert_eq!(gangway_led(text(&row[0]), text(&row[1])), row[2] == true, "{row}");
        }
        web.check_all("campaign.", |p, w, h, v| campaign(p, num(&v["variant"]), w, h));
        web.check_all("korail.", |p, w, h, v| {
            let word = |k: &str| text(&v[k]);
            korail_led(p, w, h, word("next"), word("en"), v["arriving"] == true, num(&v["side"]), num(&v["page"]), word("destination"));
        });
        web.check_all("gangway.", |p, _, _, v| {
            let word = |k: &str| text(&v[k]);
            gangway_board(p, word("code"), word("next"), word("en"), num(&v["side"]), v["arriving"] == true, v["english"] == true);
        });
        web.check_all("view.", |p, _, _, v| {
            let word = |k: &str| text(&v[k]);
            let stops = calls(&net, v);
            passenger(
                p,
                &View {
                    code: word("code"),
                    stops: &stops,
                    network: (v["network"] == true).then_some(&net),
                    next: word("next"),
                    destination: word("destination"),
                    side: num(&v["side"]),
                    stopped: v["stopped"] == true,
                    near: v["near"] == true,
                    page: num(&v["page"]),
                    i: num(&v["i"]),
                    now: v["now"].as_f64(),
                    ad: v["ad"].as_f64(),
                    car: word("car"),
                    opened: num(&v["opened"]),
                    vehicle: word("vehicle"),
                    service_type: word("service"),
                    speed_kmh: num(&v["speed"]),
                    remaining: num(&v["remaining"]),
                },
            );
        });
    }
}
