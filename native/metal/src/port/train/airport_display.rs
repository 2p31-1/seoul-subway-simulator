//! src/train/airport-display.ts. AREX 223. The left and right TCMS pages flank
//! a smaller, hard-key DMI.
use super::fleet::TrainSpec;
use super::geometry::Rect;
use crate::canvas::{Align, Baseline, Font, Ink, Pen, Stack, css};
use crate::js;
use crate::seoul::brake_blend::BrakeBlend;
use std::borrow::Cow;

const OFFSETS: [f64; 3] = [0., 340., 684.];
const fn page(offset: f64, width: f64) -> Rect {
    [(offset + 2.) / 1152., 2. / 628., (width - 4.) / 1152., 336. / 628.]
}
/// Reuse the entire 1024×340 cab strip of the existing display texture.
pub const AIRPORT_SCREENS: [Rect; 3] = [page(OFFSETS[0], 340.), page(OFFSETS[1], 344.), page(OFFSETS[2], 340.)];
const WHITE: Ink = css("#ebecf5");
const GREEN: Ink = css("#94ef56");
const YELLOW: Ink = css("#f8db42");
const CYAN: Ink = css("#61c4db");
const SANS: Stack = &["Noto Sans KR", "Apple SD Gothic Neo", "sans-serif"];

fn narrow(c: &Pen, s: impl AsRef<str>, x: f64, y: f64, size: f64, ink: Ink, width: Option<f64>) {
    c.set_fill_style(ink);
    c.set_font(Font::new(SANS, 600, size));
    c.fill_text(s.as_ref(), x, y, width);
}
fn label(c: &Pen, s: impl AsRef<str>, x: f64, y: f64, size: f64, ink: Ink) {
    narrow(c, s, x, y, size, ink, None);
}
fn whole(v: f64) -> String {
    js::string(js::round(v))
}
fn rect(c: &Pen, x: f64, y: f64, w: f64, h: f64, color: Ink) {
    c.set_fill_style(color);
    c.fill_rect(x, y, w, h);
}
fn line(c: &Pen, [x, y]: [f64; 2], [u, v]: [f64; 2], ink: Ink, width: f64) {
    c.set_stroke_style(ink);
    c.set_line_width(width);
    c.begin_path();
    c.move_to(x, y);
    c.line_to(u, v);
    c.stroke();
}

fn dmi(c: &Pen, speed: f64, limit: f64, handle: &str, doors: &str, next: &str, at_station: bool) {
    let over = limit > 0. && js::round(speed) > limit;
    let colour = if over { css("#ff4c2e") } else { css("#f0373c") };
    rect(c, 0., 0., 344., 340., css("#0d2546"));
    rect(c, 7., 7., 30., 32., colour);
    label(c, "운전", 22., 24., 12., WHITE);
    label(c, if limit > 0. { format!("제한  {}  km/h", whole(limit)) } else { "km/h".into() }, 271., 25., 15., WHITE);
    // Blue speed field, red hand and white numeric hub on the centre display.
    let polar = |v: f64, r: f64| {
        let angle = js::PI * (0.75 + 1.5 * js::min(1., v / 140.));
        [122. + r * js::cos(angle), 124. + r * js::sin(angle)]
    };
    for n in js::through(0., 140., 10.) {
        let major = n % 20. == 0.;
        line(c, polar(n, 82.), polar(n, if major { 74. } else { 78. }), css("#68819f"), 1.5);
        if major {
            let [u, v] = polar(n, 94.);
            label(c, js::string(n), u, v, 13., css("#a5bed8"));
        }
    }
    if limit > 0. {
        line(c, polar(limit, 82.), polar(limit, 65.), YELLOW, 5.);
    }
    line(c, [122., 124.], polar(speed, 79.), colour, 6.);
    c.begin_path();
    c.arc(122., 124., 28., 0., js::PI * 2.);
    c.set_fill_style(css("#13213a"));
    c.fill();
    c.set_stroke_style(colour);
    c.set_line_width(4.);
    c.stroke();
    label(c, whole(speed), 122., 125., 30., WHITE);
    label(c, "km/h", 122., 170., 15., WHITE);
    label(c, handle, 287., 186., 30., YELLOW);
    label(c, "속도", 284., 91., 14., css("#b5cee6"));
    label(c, if over { "초과" } else { "정상" }, 284., 114., 20., if over { css("#ff7056") } else { GREEN });
    rect(c, 7., 229., 223., 83., css("#abc1cd"));
    rect(c, 9., 231., 219., 79., css("#122039"));
    label(c, if at_station { "정차역" } else { "다음 역" }, 49., 253., 16., WHITE);
    narrow(c, if next.is_empty() { "—" } else { next }, 149., 253., 20., WHITE, Some(139.));
    label(c, "출입문", 49., 289., 16., WHITE);
    label(c, doors, 148., 289., 18., if doors == "닫힘" { WHITE } else { YELLOW });
    label(c, "AREX", 286., 269., 17., WHITE);
    rect(c, 0., 315., 344., 25., css("#25578d"));
    for (i, key) in ["◀", "▶", "△", "▽", "×", "↵"].into_iter().enumerate() {
        label(c, key, 27. + i as f64 * 58., 327., 17., WHITE);
    }
}

/// AREX films PnVALjQA0xU (01:58) and Rr-qd-bRdO8 (02:36) show alternating
/// summary and bar pages. Fine legends and graduations are simulator values.
pub fn airport_display(
    c: &Pen, f: &TrainSpec, speed: f64, limit: f64, notch: f64, left: f64, right: f64, next: &str, at_station: bool,
    brakes: Option<&BrakeBlend>,
) {
    let handle: Cow<str> = if notch <= -9. {
        "EB".into()
    } else if notch < 0. {
        format!("B{}", -notch).into()
    } else if notch > 0. {
        format!("P{notch}").into()
    } else {
        "N".into()
    };
    let [left, right] = [left > 0.01, right > 0.01];
    let doors = match (left, right) {
        (true, true) => "양쪽 열림",
        (true, false) => "왼쪽 열림",
        (false, true) => "오른쪽 열림",
        _ => "닫힘",
    };
    let door = |open: bool| if open { "열림" } else { "닫힘" };
    let lamp = |open: bool| if open { YELLOW } else { GREEN };
    let car_width = 219. / f.count;
    c.save();
    c.begin_path();
    c.rect(0., 0., 1024., 340.);
    c.clip();
    c.set_text_align(Align::Center);
    c.set_text_baseline(Baseline::Middle);
    c.save();
    c.translate(OFFSETS[1], 0.);
    dmi(c, speed, limit, &handle, doors, next, at_station);
    c.restore();
    for panel in [0, 2] {
        let bars = panel == 2;
        c.save();
        c.translate(OFFSETS[panel], 0.);
        rect(c, 0., 0., 340., 340., css("#222432"));
        rect(c, 4., 4., 332., 48., CYAN);
        rect(c, 5., 5., 56., 46., css("#207fc0"));
        label(c, if handle == "EB" { "비상" } else { "일반" }, 33., 28., 20., WHITE);
        rect(c, 63., 5., 272., 46., css("#242833"));
        for x in [170., 247.] {
            line(c, [x, 5.], [x, 51.], CYAN, 1.5);
        }
        label(c, if bars { "제동 상태" } else { "종합 정보" }, 117., 17., 15., WHITE);
        label(c, format!("차량 {}", f.number), 117., 39., 15., YELLOW);
        label(c, "속도", 209., 17., 13., WHITE);
        label(c, whole(speed), 209., 39., 17., WHITE);
        label(c, "운전 지령", 292., 17., 13., WHITE);
        label(c, &handle, 292., 39., 17., WHITE);
        label(c, "◀", 44., 74., 15., YELLOW);
        for i in 0..f.count as usize {
            let x = 57. + i as f64 * car_width;
            let w = car_width - 2.;
            let mid = x + w * 0.5;
            let car = brakes.and_then(|b| b.cars.get(i));
            rect(c, x, 68., w, 19., css("#dcdde1"));
            rect(c, x + 2., 65., w - 4., 4., css("#a4b4ba"));
            label(c, (i + 1).to_string(), mid, 78., 15., css("#152134"));
            for j in 0..f.doors.len() {
                let u = x + 2. + j as f64 * (w - 3.) / f.doors.len() as f64;
                rect(c, u, 59., 5., 5., lamp(left));
                rect(c, u, 90., 5., 5., lamp(right));
            }
            if !bars {
                let shown = |v: Option<f64>| v.map_or("—".into(), whole);
                let rows = [
                    door(left).into(),
                    door(right).into(),
                    shown(car.map(|v| v.bc)),
                    shown(car.map(|v| v.mr)),
                    shown(car.filter(|v| v.motor).map(|v| v.regen * 100.)),
                ];
                for (r, v) in rows.iter().enumerate() {
                    narrow(c, v, mid, 118. + 30. * r as f64, 15., if v == "열림" { YELLOW } else { WHITE }, Some(w - 1.));
                }
            } else if let Some(car) = car {
                rect(c, mid - 7., 110., 14., 59., css("#363c4a"));
                rect(c, mid - 7., 169., 14., -59. * car.mr / 1000., YELLOW);
                label(c, whole(car.mr), mid, 180., 14., GREEN);
                rect(c, mid - 7., 203., 14., 47., css("#363c4a"));
                rect(c, mid - 7., 250., 14., -47. * car.bc / 500., GREEN);
                label(c, whole(car.bc), mid, 262., 14., GREEN);
            }
        }
        if bars {
            for (name, y) in [("MR", 169.), ("BC", 250.)] {
                line(c, [54., y], [285., y], GREEN, 1.);
                label(c, name, 29., y - 33., 15., YELLOW);
                label(c, "kPa", 29., y - 14., 13., WHITE);
                if brakes.is_none() {
                    label(c, "—", 170., y - 28., 16., WHITE);
                }
            }
        } else {
            for (i, name) in ["좌측문", "우측문", "BC", "MR", "회생"].into_iter().enumerate() {
                let y = 30. * i as f64;
                label(c, name, 29., 118. + y, 14., WHITE);
                line(c, [55., 133. + y], [277., 133. + y], css("#424957"), 1.);
            }
            label(c, "kPa", 307., 178., 13., WHITE);
            label(c, "kPa", 307., 208., 13., WHITE);
            label(c, "%", 307., 238., 13., WHITE);
        }
        rect(c, 0., 278., 340., 24., css("#97db56"));
        let state = format!("{}{next}     출입문 {doors}", if at_station { "정차  " } else { "다음  " });
        narrow(c, state, 170., 290., 15., css("#132429"), Some(325.));
        for (i, tab) in ["종합", "기기", "제동", "출입문", "안내"].into_iter().enumerate() {
            let x = i as f64 * 68.;
            rect(c, 2. + x, 304., 64., 33., if i == panel { css("#485e35") } else { css("#215e97") });
            label(c, tab, 34. + x, 321., 16., WHITE);
        }
        c.restore();
    }
    c.restore();
}
