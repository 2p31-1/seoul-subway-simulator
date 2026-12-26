//! src/train/dx-lcd.ts
use super::passenger_art::*;
use super::printing::StopLabel;
use crate::canvas::*;
use crate::js;
use crate::operators::{self, Operator, Slot};
use crate::scene::sign_readings::readings;
use crate::seoul::stock::seoul_label;

// D13–20 units have a single door display alternating with a printed map.
// Nonhyeon arrival, Lsy6gCMvulI, 00:03 / 00:27 / 00:48. Dongcheon bridge
// video and independent gangway caption: Nx01-gqMsWc.
const RED: Ink = css("#cb041b");
const PAPER: Ink = css("#fafafa");
const BLUE: Ink = css("#008acf");
const GREY: Ink = css("#45434a");

/// The Chinese characters in front of the kana.
fn hanja(station: &str) -> &'static str {
    let text = readings(station).unwrap_or_default();
    // Every ideograph of the list is in one of these blocks. Yangjae Citizen's
    // Forest ends in Hangul (#7910).
    let han = |c: char| {
        matches!(c, '々' | '〇' | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '가'..='힣' | '·')
    };
    &text[..text.find(|c| !han(c)).unwrap_or(text.len())]
}
// Small connecting-line mark on the map and inside station capsules.
fn interchange(p: &Pen, x: f64, y: f64, r: f64) {
    dot(p, x, y, r, INK);
    dot(p, x, y, r * 0.91, WHITE);
    dot(p, x, y, r * 0.84, css("#111d51"));
    dot(p, x + r * 0.23, y - r * 0.24, r * 0.54, RED);
    dot(p, x + r * 0.05, y + r * 0.33, r * 0.48, css("#ffda31"));
    dot(p, x - r * 0.27, y - r * 0.03, r * 0.34, css("#111d51"));
    dot(p, x + r * 0.26, y + r * 0.01, r * 0.24, RED);
}
fn diagram(p: &Pen, stops: &[StopLabel], current: &StopLabel, reverse: bool) {
    // Two rows of seven and Pangyo / Jeongja on the return curve.
    let mut ordered: Vec<_> = stops.iter().collect();
    ordered.sort_by(|a, b| js::compare(&a.code, &b.code));
    let active = index_of(&ordered, |s| s.code == current.code);
    let point = |i: f64| {
        if i < 7. {
            [68. + i * 70., 98.]
        } else if i < 9. {
            [535., 146. + 63. * (i - 7.)]
        } else {
            [488. - 70. * (i - 9.), 258.]
        }
    };
    for i in 0..ordered.len().saturating_sub(1) {
        let i = i as f64;
        let [x, y] = point(i);
        let [a, b] = point(i + 1.);
        let c = if reverse {
            if i < active { RED } else { GREY }
        } else if i >= active {
            RED
        } else {
            GREY
        };
        if y == b {
            rect(p, js::min(x, a), y - 6., js::abs(x - a), 12., c, 0.);
        } else if x == a {
            rect(p, x - 6., y, 12., b - y, c, 0.);
        } else {
            let bottom = i == 8.;
            let mid = if bottom { b - 27. } else { y + 27. };
            rect(p, 488., if bottom { b - 6. } else { y - 6. }, 20., 12., c, 0.);
            p.set_stroke_style(c);
            p.set_line_width(12.);
            p.begin_path();
            p.arc(508., mid, 27., if bottom { 0. } else { -js::PI / 2. }, if bottom { js::PI / 2. } else { 0. });
            p.stroke();
            rect(p, 529., if bottom { y } else { mid }, 12., if bottom { mid - y } else { b - mid }, c, 0.);
        }
    }
    for (k, s) in ordered.iter().enumerate() {
        let k = k as f64;
        let [x, y] = point(k);
        let relay = links(Some(s)).first();
        let corner = k == 7. || k == 8.;
        let tx = if corner { 587. } else { x };
        let ty = if corner {
            y - 6.
        } else if k < 7. {
            71.
        } else {
            290.
        };
        if relay.is_some() {
            interchange(p, x, y, 11.);
        } else {
            dot(p, x, y, 8., GREY);
            dot(p, x, y, 7., WHITE);
        }
        label(p, &s.name, tx, ty, if k == active { 17. } else { 14. }, INK, 67., 700., false);
        label(p, &s.en, tx, ty + 15., 10., INK, 68., 500., false);
        if let Some(relay) = relay {
            label(
                p,
                seoul_label(relay).name,
                if corner { 479. } else { x },
                if corner {
                    y
                } else if k < 7. {
                    121.
                } else {
                    235.
                },
                12.,
                INK,
                68.,
                600.,
                false,
            );
        }
        if k == active {
            path(p, css("#ffb000"), &[x - 6., y - 4., x + 6., y - 4., x, y + 5.]);
        }
    }
    for y in [98., 258.] {
        let sign = if reverse == (y == 98.) { -1. } else { 1. };
        path(
            p,
            RED,
            &[
                35. - 18. * sign,
                y - 4.,
                35.,
                y - 4.,
                35.,
                y - 11.,
                35. + 18. * sign,
                y,
                35.,
                y + 11.,
                35.,
                y + 4.,
                35. - 18. * sign,
                y + 4.,
            ],
        );
    }
    rect(p, 466., 315., 154., 31., INK, 14.);
    label(p, "신분당선    Shinbundang", 543., 331., 15., WHITE, 136., 700., false);
}
fn movement(p: &Pen, from: &StopLabel, to: &StopLabel) {
    rect(p, 105., 139., 424., 98., css("#565154"), 0.);
    for k in 0..3 {
        let k = k as f64;
        let x = 237. + 40. * k;
        path(p, PAPER, &[x, 168. - k * 7., x + 43., 158. - k * 7., x + 43., 211. - k * 4., x, 208. - k * 4.]);
        rect(p, x + 2., 174. - k * 7., 33., 16. + k * 3., INK, 0.);
        rect(p, x + 1., 195. - k * 4., 40., 7., RED, 0.);
    }
    rect(p, 349., 139., 53., 69., PAPER, 12.);
    rect(p, 355., 147., 46., 39., INK, 7.);
    rect(p, 352., 186., 51., 7., RED, 0.);
    for x in [362., 393.] {
        dot(p, x, 190., 3., WHITE);
    }
    for (x, c, s) in [(152., BLUE, from), (489., RED, to)] {
        dot(p, x, 187., 108., c);
        dot(p, x, 187., 83., PAPER);
        label(p, &s.name, x, 159., 34., c, 139., 700., false);
        label(p, &s.en, x, 194., 24., c, 145., 700., false);
        label(p, hanja(&s.name), x, 222., 20., c, 130., 700., false);
    }
}
pub fn dx_line(
    p: &Pen,
    stops: &[StopLabel],
    i: f64,
    next: &str,
    destination: &str,
    side: f64,
    page: f64,
    line_stops: &[StopLabel],
) {
    let stop = at(stops, i);
    rect(p, 0., 0., 640., 360., PAPER, 0.);
    rect(p, 12., 11., 127., 36., css("#10131a"), 18.);
    label(p, &format!("{}행", destination), 75., 30., 23., WHITE, 110., 700., false);
    operators::word(p, Operator::Shinbundang, Slot::Word, [506., 12., 114., 30.], INK);
    let before = at(stops, i - 1.);
    if let (true, Some(stop)) = (page % 4. == 0., stop) {
        diagram(p, line_stops, stop, stops[0].code > stops[stops.len() - 1].code);
    } else if let (true, Some(stop), Some(before)) = (page % 4. == 1., stop, before) {
        movement(p, before, stop);
    } else {
        let transfer = !links(stop).is_empty();
        let x = if transfer { 349. } else { 320. };
        rect(p, 123., 66., 394., 151., RED, 76.);
        rect(p, 146., 89., 348., 105., PAPER, 53.);
        if transfer {
            interchange(p, 207., 141., 35.);
        }
        label(p, next, x, 126., 47., INK, if transfer { 192. } else { 287. }, 700., false);
        let second = [english(stop, ""), hanja(next)].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("  |  ");
        label(p, second, x, 168., 21., INK, if transfer { 202. } else { 265. }, 500., false);
        if side == 0. {
            return;
        }
        let gap = if page % 4. == 2. { 0. } else { 35. };
        rect(p, 218., 227., 204., 133., css("#fff0c6"), 0.);
        for dir in [-1., 1.] {
            let dx = 320. + dir * (26. + gap);
            rect(p, dx - 26., 238., 52., 122., GREY, 0.);
            rect(p, dx - 24., 241., 48., 116., WHITE, 0.);
            rect(p, dx - 17., 251., 34., 44., css("#cddbe1"), 5.);
        }
        label(p, "내리실문은", 230., 294., 31., INK, 147., 700., false);
        label(p, if side < 0. { "왼쪽" } else { "오른쪽" }, 354., 294., 32., css("#ea8000"), 95., 700., false);
        label(p, "입니다", 453., 294., 31., INK, 92., 700., false);
    }
}
