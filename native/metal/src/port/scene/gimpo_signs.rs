//! Long boards and the sheets bent round the columns of Gimpo Airport.
//!
//! Before the escalators up from B3 a board as long as the bay is wide hangs in
//! two halves, and the columns beside it carry the lines one changes to and the
//! floor (227). Those who come down the same escalators read a brown and a dark
//! half, a yellow sheet for Line 9 and a white one with the stops of the airport
//! railroad (4160, 4162). On B4 a board hangs over the aisle beside the foot
//! (41320). The marks of the companies are left out, and so are the small
//! translations. Sizes are read against the columns, 1.4 m thick.
use super::geometry::*;
use super::gimpo_banks::{BANKS, Place};
use super::stations::ceiling_props::exit_lamp;
use super::stations::moving_stairs::facing;
use crate::canvas::{Align, Baseline, Font, Pen, Stack, canvas_map, css};
use crate::js;
use crate::material::{Mat, mat};
use crate::operators::{self, Operator};
use std::sync::Arc;

const SANS: Stack = &["sans-serif"];
const BAY: f64 = 7.5;
/// The two rows of columns from the middle of the Line 9 road. The island is not
/// even about them: its middle lies nearer to the row of the airport railroad.
pub const ROWS: [f64; 2] = [5.94, 14.96];
/// The sheets on the columns, 1.4 m thick.
const SKIN: f64 = 0.71;
const PURPLE: &str = "#6b3fa0";
const NINE: &str = "#a48a52";
const GOLD: &str = "#8a6436";
const GREEN: &str = "#5fae3c";
const BLUE: &str = "#1c6fd0";
const DARK: &str = "#1a1c21";
const YELLOW: &str = "#f0b822";
const WHITE_INK: &str = "#ffffff";

fn rect(p: &Pen, color: &str, [x, y, w, h]: [f64; 4]) {
    p.set_fill_style(css(color));
    p.fill_rect(x, y, w, h);
}
fn text(p: &Pen, s: &str, [x, y]: [f64; 2], size: f64, wide: f64, ink: &str, align: Align) {
    p.set_text_align(align);
    p.set_text_baseline(Baseline::Middle);
    p.set_fill_style(css(ink));
    p.set_font(Font::new(SANS, 700, size));
    p.fill_text(s, x, y, wide);
}
fn left(p: &Pen, s: &str, at: [f64; 2], size: f64, wide: f64, ink: &str) {
    text(p, s, at, size, wide, ink, Align::Left);
}
fn badge(p: &Pen, [x, y]: [f64; 2], r: f64, color: &str, name: &str, ink: &str) {
    p.set_fill_style(css(color));
    p.begin_path();
    p.arc(x, y, r, 0., PI * 2.);
    p.fill();
    let long = name.chars().count() as f64;
    text(p, name, [x, y + r * 0.04], r * if long > 1. { 0.68 } else { 1.45 }, r * 1.7, ink, Align::Center);
}
/// An arrow of `r` to both sides of its middle, turned to the right in quarters.
fn arrow(p: &Pen, [x, y]: [f64; 2], r: f64, turn: f64, ink: &str) {
    let (s, c) = (js::sin(turn * HALF), js::cos(turn * HALF));
    let at = |u: f64, v: f64| (x + (u * c - v * s) * r, y + (u * s + v * c) * r);
    p.set_stroke_style(css(ink));
    p.set_line_width(r * 0.28);
    for line in [&[(0., 0.95), (0., -0.85)][..], &[(-0.72, -0.15), (0., -0.88), (0.72, -0.15)]] {
        p.begin_path();
        for (i, (u, v)) in line.iter().enumerate() {
            let (x, y) = at(*u, *v);
            if i == 0 { p.move_to(x, y) } else { p.line_to(x, y) }
        }
        p.stroke();
    }
}
/// Steps with an arrow along them, up or down to the right.
fn stairs(p: &Pen, [x, y]: [f64; 2], r: f64, up: bool, ink: &str) {
    let v = if up { -1. } else { 1. };
    p.set_stroke_style(css(ink));
    p.set_line_width(r * 0.2);
    p.begin_path();
    p.move_to(x - r, y - v * r * 0.8);
    for i in 0..4 {
        let (a, h) = (x - r + r * 0.5 * i as f64, y - v * r * (0.8 - 0.45 * i as f64));
        p.line_to(a + r * 0.25, h);
        p.line_to(a + r * 0.25, h + v * r * 0.45);
    }
    p.stroke();
    arrow(p, [x + r * 0.35, y - r * 0.45 * if up { 1. } else { 0.6 }], r * 0.5, if up { 0.5 } else { 1.5 }, ink);
}
/// The way out: the first and the last number in yellow squares.
fn exits(p: &Pen, x: f64, h: f64) {
    for (i, n) in ["1", "4"].into_iter().enumerate() {
        let x = x + 112. * i as f64;
        rect(p, YELLOW, [x, h * 0.13, 70., 70.]);
        text(p, n, [x + 35., h * 0.13 + 37.], 58., 60., "#17191c", Align::Center);
        text(p, "출구", [x + 35., h * 0.66], 32., 74., YELLOW, Align::Center);
        text(p, "EXIT", [x + 35., h * 0.86], 24., 70., YELLOW, Align::Center);
    }
    for i in 0..3 {
        rect(p, WHITE_INK, [x + 80. + 11. * i as f64, h * 0.13 + 32., 6., 6.]);
    }
}
fn way_out(p: &Pen, x: f64, h: f64) {
    left(p, "나가는 곳", [x, h * 0.52], 76., 300., YELLOW);
    left(p, "Way Out", [x + 310., h * 0.38], 34., 140., YELLOW);
    left(p, "出口", [x + 310., h * 0.68], 30., 140., YELLOW);
}
/// A name with its reading in Latin letters behind it.
fn named(p: &Pen, ko: &str, en: &str, [x, y]: [f64; 2], size: f64) -> f64 {
    let wide = size * ko.chars().count() as f64 * 0.92;
    left(p, ko, [x, y], size, wide, WHITE_INK);
    let more = size * 0.3 * en.chars().count() as f64;
    left(p, en, [x + wide + 8., y], size * 0.5, more, WHITE_INK);
    x + wide + more + 26.
}

/// Halves of the boards, 4.5 m long and 0.39 m high.
#[derive(Clone, Copy)]
enum Half {
    /// From B3 to the west (227).
    Change,
    Seoul,
    /// To the east (4160).
    Tracks,
    Incheon,
    /// Over the aisles (41320, 4162).
    Aisle4,
    Aisle3,
}
const SIZE: [f64; 2] = [2304., 200.];
fn draw_half(p: &Pen, w: f64, h: f64, half: Half) {
    let brown = matches!(half, Half::Tracks | Half::Aisle3);
    rect(p, if brown { "#7b6c4e" } else { DARK }, [0., 0., w, h]);
    let (top, low, mid) = (h * 0.3, h * 0.73, h * 0.5);
    let bar = |x: f64| rect(p, "#c9ccd0", [x, h * 0.14, 4., h * 0.72]);
    let row = |x: f64, y: f64, names: [(&str, &str); 2]| {
        let next = named(p, names[0].0, names[0].1, [x, y], 60.);
        rect(p, WHITE_INK, [next, y - 28., 4., 56.]);
        named(p, names[1].0, names[1].1, [next + 24., y], 60.)
    };
    let (banghwa, hanam) = ([("방화", "Banghwa"), ("개화산", "Gaehwasan")], [("하남검단산", "Hanam Geomdansan"), ("마천", "Macheon")]);
    match half {
        Half::Change => {
            badge(p, [110., mid], 78., PURPLE, "5", WHITE_INK);
            arrow(p, [250., top], 32., 0., WHITE_INK);
            arrow(p, [250., low], 32., -0.5, WHITE_INK);
            row(330., top, banghwa);
            row(330., low, hanam);
            exits(p, 1130., h);
            way_out(p, 1370., h);
            badge(p, [1900., mid], 74., "#a5793f", operators::badge(Operator::Gimpo), WHITE_INK);
            badge(p, [2060., mid], 74., GREEN, "서해선", WHITE_INK);
            arrow(p, [2210., mid], 68., 0., WHITE_INK);
        }
        Half::Seoul => {
            arrow(p, [90., mid], 62., -1., WHITE_INK);
            badge(p, [260., mid], 72., BLUE, "공항철도", WHITE_INK);
            left(p, "서울역", [360., h * 0.36], 66., 210., WHITE_INK);
            left(p, "Seoul Station", [360., h * 0.74], 36., 210., WHITE_INK);
            bar(590.);
            left(p, "디지털미디어시티", [620., h * 0.36], 62., 430., WHITE_INK);
            left(p, "Digital Media City", [620., h * 0.74], 36., 400., WHITE_INK);
            exits(p, 1140., h);
            arrow(p, [1440., mid], 68., 0., WHITE_INK);
            for (y, names, turn) in [(top, banghwa, 0.), (low, hanam, 0.5)] {
                let end = row(1540., y, names);
                debug_assert!(end < 2140.);
                badge(p, [2165., y], 34., PURPLE, "5", WHITE_INK);
                arrow(p, [2245., y], 32., turn, WHITE_INK);
            }
        }
        Half::Tracks => {
            arrow(p, [80., top], 34., -1., WHITE_INK);
            arrow(p, [80., low], 34., -1., WHITE_INK);
            badge(p, [180., top], 38., NINE, "9", WHITE_INK);
            badge(p, [180., low], 38., PURPLE, "5", WHITE_INK);
            row(250., top, [("중앙보훈병원", "VHS Medical Center"), ("당산", "Dangsan")]);
            row(250., low, hanam);
            left(p, "타는 곳", [1090., mid], 104., 330., WHITE_INK);
            rect(p, WHITE_INK, [1440., 46., 5., 108.]);
            left(p, "Track", [1466., h * 0.36], 50., 160., WHITE_INK);
            left(p, "乘车", [1466., h * 0.7], 36., 160., WHITE_INK);
            bar(1650.);
            arrow(p, [1780., mid], 66., -0.5, WHITE_INK);
            badge(p, [1960., mid], 68., NINE, "9", WHITE_INK);
            left(p, "개화", [2060., h * 0.36], 66., 200., WHITE_INK);
            left(p, "Gaehwa", [2060., h * 0.74], 38., 200., WHITE_INK);
        }
        Half::Incheon => {
            stairs(p, [120., mid + 6.], 70., false, WHITE_INK);
            badge(p, [310., mid], 74., BLUE, "공항철도", WHITE_INK);
            left(p, "인천국제공항 방면 (B4)", [420., h * 0.36], 70., 760., WHITE_INK);
            left(p, "For Incheon Int'l Airport", [420., h * 0.74], 38., 700., WHITE_INK);
            row(1330., top, [("홍대입구", "Hongik Univ."), ("서울역", "Seoul Stn.")]);
            row(1330., low, hanam);
            arrow(p, [2220., mid], 62., 1., WHITE_INK);
        }
        Half::Aisle4 => {
            badge(p, [110., mid], 78., PURPLE, "5", WHITE_INK);
            arrow(p, [250., top], 32., 0., WHITE_INK);
            stairs(p, [250., low], 34., true, WHITE_INK);
            row(330., top, hanam);
            row(330., low, banghwa);
            bar(1130.);
            way_out(p, 1170., h);
            badge(p, [1760., mid], 74., "#a5793f", operators::badge(Operator::Gimpo), WHITE_INK);
            badge(p, [1930., mid], 74., GREEN, "서해선", WHITE_INK);
            arrow(p, [2160., mid], 74., 1., WHITE_INK);
        }
        Half::Aisle3 => {
            arrow(p, [100., mid], 64., 0., WHITE_INK);
            exits(p, 240., h);
            way_out(p, 500., h);
            bar(1180.);
            badge(p, [1560., mid], 74., NINE, "9", WHITE_INK);
            left(p, "개화", [1670., h * 0.36], 70., 200., WHITE_INK);
            left(p, "Gaehwa", [1670., h * 0.74], 40., 200., WHITE_INK);
            arrow(p, [2140., mid], 74., 1., WHITE_INK);
        }
    }
}

/// The sheets on the columns.
#[derive(Clone, Copy)]
enum Sheet {
    /// The other lines in their colours, and the floor (227, left).
    Lines,
    /// The floor with where the trains go, over a list of ways (227, right).
    Floor,
    List,
    /// The list on B4 (41320).
    Low,
    Rules,
    /// 4162.
    Nine,
    /// 4160, right.
    Airport,
}
/// Name, pixels, angle from the way it faces to the outer side, arc and heights.
type Cut = (&'static str, [f64; 2], f64, f64, [f64; 2]);
fn cut(sheet: Sheet) -> Cut {
    match sheet {
        Sheet::Lines => ("Gimpo column lines", [512., 720.], 0.78, 1.56, [0.42, 1.92]),
        Sheet::Floor => ("Gimpo column floor", [512., 340.], 0.96, 1.2, [1.89, 2.46]),
        Sheet::List | Sheet::Low => ("Gimpo column list", [512., 640.], 0.88, 1.38, [0.58, 1.84]),
        Sheet::Rules => ("Gimpo column rules", [360., 640.], -0.64, 0.72, [0.85, 1.76]),
        Sheet::Nine => ("Gimpo column nine", [420., 720.], 0.42, 1.1, [0.95, 2.05]),
        Sheet::Airport => ("Gimpo column airport", [420., 800.], 0.42, 1.1, [0.85, 2.15]),
    }
}
fn draw_sheet(p: &Pen, w: f64, h: f64, sheet: Sheet, b4: bool) {
    let line = |y: f64| rect(p, "#d4d7d9", [0., y, w, 4.]);
    match sheet {
        Sheet::Lines => {
            for (y, tall, color, name, rows) in [
                (0., 268., "#33276e", "5", [("하남검단산 방면", false), ("방화 · 개화산 방면", true)]),
                (268., 186., GOLD, operators::badge(Operator::Gimpo), [("김포 양촌 방면", true), ("", false)]),
                (454., 184., GREEN, "서해선", [("대곡 · 원시 방면", true), ("", false)]),
            ] {
                rect(p, color, [0., y, w, tall]);
                left(p, "갈아타는 곳", [30., y + 40.], 46., 260., WHITE_INK);
                left(p, "Transfer · 换乘", [30., y + 78.], 22., 240., WHITE_INK);
                if name == "5" {
                    text(p, "5", [420., y + 62.], 108., 100., WHITE_INK, Align::Center);
                } else {
                    badge(p, [420., y + 54.], 46., WHITE_INK, name, color);
                }
                for (i, (way, climb)) in rows.into_iter().filter(|r| !r.0.is_empty()).enumerate() {
                    let y = y + if name == "5" { 148. + 74. * i as f64 } else { 142. };
                    left(p, way, [30., y], 34., 310., WHITE_INK);
                    if climb { stairs(p, [420., y], 28., true, WHITE_INK) } else { arrow(p, [420., y], 30., -0.5, WHITE_INK) }
                }
            }
            rect(p, "#1d1f22", [0., 638., w, 82.]);
            text(p, "현재 층은 지하 3층입니다.", [w / 2., 662.], 36., 460., WHITE_INK, Align::Center);
            text(p, "You are on the B3.", [w / 2., 698.], 28., 400., WHITE_INK, Align::Center);
        }
        Sheet::Floor => {
            rect(p, "#4b4e50", [0., 0., w, 172.]);
            rect(p, "#a9abab", [0., 172., w, 168.]);
            text(p, "지하3층", [w / 2., 46.], 54., 300., WHITE_INK, Align::Center);
            text(p, "B3", [w / 2., 118.], 84., 200., WHITE_INK, Align::Center);
            text(p, "중앙보훈병원 방면", [w / 2., 232.], 54., 470., WHITE_INK, Align::Center);
            text(p, "To VHS Medical Center", [w / 2., 292.], 36., 470., WHITE_INK, Align::Center);
        }
        Sheet::List | Sheet::Low => {
            rect(p, "#25282b", [0., 0., w, h]);
            left(p, "갈아타는 곳", [230., 40.], 44., 260., WHITE_INK);
            left(p, "Transfer", [230., 78.], 24., 200., WHITE_INK);
            badge(p, [150., 54.], 42., PURPLE, "5", WHITE_INK);
            for (y, way, en, climb) in
                [(150., "하남검단산 · 마천 방면", "Hanam Geomdansan · Macheon", false), (240., "방화 · 개화산 방면", "Banghwa · Gaehwasan", true)]
            {
                if climb {
                    stairs(p, [150., y], 32., true, WHITE_INK)
                } else {
                    arrow(p, [150., y], 34., 0.5, WHITE_INK)
                }
                left(p, way, [230., y - 12.], 32., 270., WHITE_INK);
                left(p, en, [230., y + 22.], 20., 270., WHITE_INK);
            }
            line(300.);
            stairs(p, [150., 346.], 32., true, WHITE_INK);
            left(p, "갈아타는 곳", [230., 338.], 42., 260., WHITE_INK);
            for (y, color, name, way) in [(412., "#a5793f", operators::badge(Operator::Gimpo), "양촌 | 사우"), (484., GREEN, "서해선", "대곡 | 원시")] {
                badge(p, [150., y], 33., color, name, WHITE_INK);
                left(p, way, [230., y], 34., 260., WHITE_INK);
            }
            line(526.);
            stairs(p, [150., 558.], 24., true, WHITE_INK);
            left(p, "공항 가는 길  Airport", [230., 558.], 32., 260., WHITE_INK);
            line(590.);
            let here = if b4 { "현재층은 지하4층 B4" } else { "현재층은 지하3층 B3" };
            text(p, here, [w / 2., 616.], 32., 420., YELLOW, Align::Center);
        }
        Sheet::Rules => {
            rect(p, "#f3cf1c", [0., 0., w, h]);
            left(p, "무리한 승차는", [36., 100.], 42., 290., "#1d1e1c");
            left(p, "사고로 이어집니다.", [36., 154.], 42., 290., "#1d1e1c");
            for (i, words) in
                [["문이 닫힐 때", "뛰어들지 않기"], ["계단과 통로에서", "뛰지 않기"], ["손잡이 잡고", "두 줄로 서기"]].into_iter().enumerate()
            {
                let y = 280. + 128. * i as f64;
                left(p, words[0], [36., y - 16.], 24., 190., "#1d1e1c");
                left(p, words[1], [36., y + 16.], 24., 190., "#1d1e1c");
                rect(p, "#1d1e1c", [36., y + 46., 288., 2.]);
                badge(p, [274., y], 44., if i < 2 { "#c5342c" } else { "#3a3d3c" }, "", WHITE_INK);
                badge(p, [274., y], 37., "#f7f4ea", "", WHITE_INK);
                badge(p, [270., y - 18.], 7., "#24282a", "", WHITE_INK);
                rect(p, "#24282a", [264., y - 9., 12., 32.]);
            }
        }
        Sheet::Nine => {
            rect(p, "#eceded", [0., 0., w, h]);
            rect(p, "#d8da2a", [16., 116., w - 32., 300.]);
            badge(p, [76., 66.], 36., NINE, "9", WHITE_INK);
            left(p, "호선 타는 곳", [132., 52.], 48., 260., "#17191a");
            left(p, "Track To Line 9", [132., 92.], 25., 240., "#17191a");
            for y in [116., 416., h - 20.] {
                rect(p, "#5b5f60", [16., y, w - 32., 2.]);
            }
            rect(p, "#5b5f60", [110., 116., 2., h - 136.]);
            for (y, floor, name) in [(250., "B3", "지하3층"), (540., "B4", "지하4층")] {
                text(p, floor, [62., y], 48., 80., "#17191a", Align::Center);
                text(p, name, [62., y + 46.], 20., 80., "#17191a", Align::Center);
            }
            for (y, ko, en) in [
                (148., "중앙보훈병원 방면", "To VHS Medical Center"),
                (212., "고속터미널", "Express Bus Terminal"),
                (276., "당산", "Dangsan"),
                (480., "개화 방면", "To Gaehwa"),
            ] {
                text(p, ko, [262., y], 32., 270., "#17191a", Align::Center);
                text(p, en, [262., y + 27.], 18., 260., "#17191a", Align::Center);
            }
            arrow(p, [262., 362.], 38., -1., "#17191a");
            text(p, "한층 더 내려가셔서", [262., 586.], 28., 270., "#17191a", Align::Center);
            text(p, "이용하시기 바랍니다", [262., 624.], 28., 270., "#17191a", Align::Center);
        }
        Sheet::Airport => {
            rect(p, "#eceff1", [0., 0., w, h]);
            rect(p, "#1e2c4c", [0., 0., w, 84.]);
            badge(p, [60., 42.], 30., BLUE, "공항", WHITE_INK);
            left(p, "공항철도 타는 곳", [106., 32.], 34., 290., WHITE_INK);
            left(p, "Airport Railroad", [106., 64.], 20., 260., WHITE_INK);
            let stops = [
                "서울역",
                "공덕",
                "홍대입구",
                "디지털미디어시티",
                "마곡나루",
                "김포공항",
                "계양",
                "검암",
                "청라국제도시",
                "영종",
                "운서",
                "공항화물청사",
                "인천공항1터미널",
                "인천공항2터미널",
            ];
            for (i, name) in stops.into_iter().enumerate() {
                let (y, here) = (122. + 45. * i as f64, i == 5);
                let color = if i <= 5 { "#2a63b4" } else { "#7d8790" };
                if i + 1 < stops.len() {
                    rect(p, color, [296., y, 14., 45.]);
                }
                badge(p, [303., y], 13., if here { "#cf2b30" } else { color }, "", WHITE_INK);
                text(p, name, [276., y], 25., 200., if here { "#cf2b30" } else { "#23272a" }, Align::Right);
            }
            for (y, floor, turn) in [(170., "B3", 1.), (470., "B4", 2.)] {
                left(p, floor, [16., y], 34., 60., "#17191a");
                arrow(p, [38., y + 48.], 20., turn, "#17191a");
            }
            rect(p, "#1b1d1f", [0., h - 64., w, 64.]);
            text(p, "나가는 곳  Way Out", [w / 2., h - 31.], 32., 380., YELLOW, Align::Center);
        }
    }
}

fn print(p: &Place, name: &str, size: [f64; 2], glow: f64, draw: impl Fn(&Pen, f64, f64)) -> Mat {
    let key = mat(name);
    if !p.b.kit.has(key) {
        p.b.kit.sign(name, &Arc::new(canvas_map(size[0], size[1], draw)), glow);
    }
    p.b.own_sign(key);
    key
}
/// 1 where `u` grows to the right of who looks at what faces `out` (1 is east).
fn right(p: &Place, east: f64, out: f64) -> f64 {
    let at = |e: f64, u: f64| p.b.coord(p.at(east + e), (p.x)(p.mid + u), 0.);
    let (o, t, q) = (at(0., 0.), at(-out, 0.), at(0., 1.));
    js::sign(-(t.z - o.z) * (q.x - o.x) + (t.x - o.x) * (q.z - o.z))
}
/// From the middle of the island to the columns on the side `side`.
fn column(mid: f64, side: f64) -> f64 {
    (ROWS[usize::from(side > 0.)] - mid) * side
}
/// A sheet on the column at `east` on the side `side` that faces `out`.
fn bend(p: &Place, east: f64, side: f64, out: f64, sheet: Sheet) {
    let b4 = matches!(sheet, Sheet::Low);
    let (name, size, middle, arc, [low, top]) = cut(sheet);
    let name = if b4 { format!("{name} B4") } else { name.to_string() };
    let key = print(p, &name, size, 0.8, |g, w, h| draw_sheet(g, w, h, sheet, b4));
    let turn = right(p, east, out) * side;
    let column = column(p.mid, side);
    let at = |s: f64, r: f64, y: f64| {
        let a = middle + turn * s * arc / 2.;
        p.b.coord(p.at(east + out * js::cos(a) * r), (p.x)(p.mid + side * (column + js::sin(a) * r)), p.floor + y)
    };
    let n = 10;
    for i in 0..n {
        let [a, z] = [i, i + 1].map(|i| 2. * f64::from(i) / f64::from(n) - 1.);
        let corner = |s: f64, v: f64| (at(s, SKIN, low + (top - low) * v), [(s + 1.) / 2., v]);
        let corners = [corner(a, 0.), corner(z, 0.), corner(z, 1.), corner(a, 1.)];
        p.b.quad_uv(key, facing(corners, at((a + z) / 2., 9., low)), WHITE);
    }
}
/// Half a board with its middle `u` from that of the island.
fn hang(p: &Place, east: f64, u: f64, [y, ceiling]: [f64; 2], out: f64, half: Half) {
    let (w, h) = (4.48, 0.39);
    p.block(Mat::RUBBER, [east - 0.07, east + 0.07], u, w, [y - h / 2. - 0.02, y + h / 2. + 0.02], 0x26282b);
    for o in [-1.5, 0.05, 1.5] {
        p.block(Mat::STEEL, [east - 0.018, east + 0.018], u + o, 0.036, [y + h / 2., ceiling], 0xa9aeb0);
    }
    let key = print(p, &format!("Gimpo long board {}", half as u8), SIZE, 1.02, |g, w, h| draw_half(g, w, h, half));
    let yaw = if out * p.ahead > 0. { PI } else { 0. };
    p.b.face(key, p.at(east + out * 0.076), (p.x)(p.mid + u), p.floor + y, w - 0.05, h, yaw, WHITE, 0.);
}
/// The two halves across the bay.
fn long(p: &Place, east: f64, heights: [f64; 2], out: f64, [l, r]: [Half; 2]) {
    let turn = right(p, east, out);
    hang(p, east, -2.25 * turn, heights, out, l);
    hang(p, east, 2.25 * turn, heights, out, r);
}

/// The column beside or before the foot of the flight up.
fn column_before(foot: f64) -> f64 {
    js::ceil(foot / BAY) * BAY
}
/// Whether a column of B3 carries the sheets of 227 and nothing else.
pub fn dressed(upper: bool, i: f64) -> bool {
    upper && BANKS.iter().filter_map(|b| b.foot(true)).any(|foot| js::abs(column_before(foot) - i * BAY) < 0.1)
}
/// Everything of this file on one floor. The side of the airport railroad is 1.
pub fn signs(p: &Place, upper: bool, ceiling: f64) {
    let clear = 0.84;
    if !upper {
        for foot in BANKS.iter().filter_map(|b| b.foot(false)) {
            let east = column_before(foot);
            bend(p, east, 1., 1., Sheet::Low);
            hang(p, east + clear, 6.1, [2.72, ceiling], 1., Half::Aisle4);
        }
        return;
    }
    let heights = [2.68, ceiling];
    for foot in BANKS.iter().filter_map(|b| b.foot(true)) {
        let east = column_before(foot);
        long(p, east + clear, heights, 1., [Half::Change, Half::Seoul]);
        // Two green lamps hang from it.
        for side in [-1., 1.] {
            let d = p.at(east + clear);
            exit_lamp(p.b, d, (p.x)(p.mid + side * 1.75), p.floor + heights[0] - 0.4, p.floor + heights[0] - 0.2);
        }
        bend(p, east, 1., 1., Sheet::Lines);
        for sheet in [Sheet::Floor, Sheet::List, Sheet::Rules] {
            bend(p, east, -1., 1., sheet);
        }
        // From the posts to the columns.
        for side in [-1., 1.] {
            let column = column(p.mid, side);
            let at = |t: f64, y: f64| {
                let (e, u) = (foot + t * (east - foot - 0.42), side * (3.68 + t * (column - 0.56 - 3.68)));
                p.b.coord(p.at(e), (p.x)(p.mid + u), p.floor + y)
            };
            for (y, r) in [(0.86, 0.02), (0.17, 0.016)] {
                p.b.rod(Mat::STEEL, at(0., y), at(1., y), r, 0xc6cacb, 0.);
            }
            for i in 1..7 {
                let t = f64::from(i) / 7.;
                p.b.rod(Mat::STEEL, at(t, 0.17), at(t, 0.86), 0.0075, 0xc6cacb, 0.);
            }
        }
    }
    // Before the flights down, and where those from above arrive on the first bay.
    let heads = BANKS.iter().filter_map(|b| b.head()).map(|head| js::floor(head / BAY) * BAY);
    for east in heads.chain([-2. * BAY]) {
        long(p, east - clear, heights, -1., [Half::Tracks, Half::Incheon]);
        bend(p, east, -1., -1., Sheet::Nine);
        bend(p, east, 1., -1., Sheet::Airport);
    }
    bend(p, -4. * BAY, -1., -1., Sheet::Nine);
    hang(p, -4. * BAY - clear, -6.1, heights, -1., Half::Aisle3);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_boards_hang_by_columns_before_the_flights() {
        let at: Vec<_> = BANKS.iter().filter_map(|b| b.foot(true)).map(column_before).collect();
        assert_eq!(at, [-22.5, 7.5, 37.5]);
        for (foot, east) in BANKS.iter().filter_map(|b| b.foot(true)).zip(at) {
            assert!(east - foot > 0.5 && east - foot < 2.);
            assert!(dressed(true, east / BAY) && !dressed(false, east / BAY));
        }
        assert!(!dressed(true, -2.));
    }
}
