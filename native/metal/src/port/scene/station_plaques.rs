//! Station plaques, column signs and the airport railroad diagram
//! (src/scene/station-plaques.ts).
use super::korean_signs::{airport_mark, among, renewed, same, station_font};
use super::platform_finish::{refaced, second_phase};
use super::stations::column_sheet::column_sheet;
use super::stations::express_plaques::{express_plaque, island_plate, post_strip};
use super::stations::metro_pillar::metro_pillar;
use super::stations::line2_signs::elevated_plaque;
use super::stations::korail_boards::korail_board;
use super::stations::line_plaques::{line_plaque, standing_board};
use super::stations::{jichuk_boards, k5_walls, suin_sheets, uncheon_board};
use super::sign_readings::{plate_reading, reading, readings};
use crate::canvas::{css, hex, Align, Baseline, Cap, Font, Gradient, Ink, Join, Outline, Pen};
use crate::course::Platform;
use crate::js;
use crate::lines::{Line, Stop};
use crate::material::WEB_LOOK;
use crate::operators::{self, Operator};

pub type Paint = Box<dyn Fn(&Pen, f64, Option<&Stop>, Option<&Stop>) + Send + Sync>;
pub struct Panel {
    /// Metres from the middle of the name board up to the middle of this picture.
    pub lift: Option<f64>,
    /// Middle of the board above the rails on tunnel walls.
    pub at: f64,
    pub width: f64,
    pub height: f64,
    pub px: f64,
    pub py: f64,
    pub edge: Option<u32>,
    /// Height, width and colour.
    pub bands: Vec<(f64, f64, u32)>,
    pub enamel: bool,
    /// The sheet follows a wide round column. Its width comes from the radius.
    pub bend: bool,
    /// Height, panels per bay and colour.
    pub panels: Option<(f64, f64, u32)>,
    /// Every other column of panels has this colour.
    pub stripe: Option<u32>,
    pub paint: Paint,
}
impl Panel {
    pub(super) fn new(
        width: f64,
        height: f64,
        px: f64,
        py: f64,
        paint: impl Fn(&Pen, f64, Option<&Stop>, Option<&Stop>) + Send + Sync + 'static,
    ) -> Self {
        Self { lift: None, at: 2.49, width, height, px, py, edge: None, bands: Vec::new(), enamel: false, bend: false, panels: None, stripe: None, paint: Box::new(paint) }
    }
}
/// `text.split('').join(gap)`.
pub(super) fn spread(text: &str, gap: &str) -> String {
    let mut out = String::new();
    for (i, c) in text.chars().enumerate() {
        if i > 0 {
            out += gap;
        }
        out.push(c);
    }
    out
}

pub(super) const INK: Ink = hex(0x1c2025);
pub(super) const WHITE: Ink = hex(0xfafaf7);
pub(super) fn text(p: &Pen, t: &str, x: f64, y: f64, size: f64, w: f64, color: Ink, weight: u16, rail: bool) {
    p.set_fill_style(color);
    p.set_font(Font::new(station_font(rail, t), weight, size));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.fill_text(t, x, y, w);
}
pub(super) fn arrow(p: &Pen, x: f64, y: f64, side: f64, size: f64, color: Ink) {
    p.save();
    p.translate(x, y);
    p.scale(side * size / 50., size / 50.);
    p.set_fill_style(color);
    p.fill_path(&Outline::svg("M-25 -2H17L0 -19L3 -22L25 0L3 22L0 19L17 2H-25Z"));
    p.restore();
}
pub(super) fn pill(p: &Pen, x: f64, y: f64, w: f64, h: f64, r: f64, color: Ink) {
    p.set_fill_style(color);
    p.begin_path();
    p.round_rect(x, y, w, h, r);
    p.fill();
}
// Commons, 20250703 인천1호선 부평역 역명판. The large blank skirt is part
// of the floor-standing panel. Only the middle arrow changes direction. The
// same panel stands at every station of 1999 from Bakchon to Dongmak.
fn incheon_panel(p: &Pen, stop: &Stop, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
    let mut g = Gradient::linear(0., 0., 0., 1024.);
    g.add_color_stop(0., hex(0x272d39));
    g.add_color_stop(0.42, hex(0x515764));
    g.add_color_stop(1., hex(0x363c49));
    p.set_fill_style(g);
    p.fill_rect(0., 0., 512., 1024.);
    p.set_fill_style(hex(0x71a5d6));
    p.fill_rect(0., 0., 512., 35.);
    p.fill_rect(0., 454., 512., 14.);
    let bupyeong = stop.code == "I120";
    text(p, &stop.code, 256., 118., 37., 80., hex(0xcedff4), 600, false);
    text(p, &stop.name, 256., 208., 82., if js::length(&stop.name) > 2 { 424. } else { 214. }, WHITE, 600, false);
    if bupyeong {
        text(p, "(부평힘찬병원)", 256., 302., 36., 299., WHITE, 500, false);
    }
    let lower = if bupyeong { 46. } else { 0. };
    text(p, &stop.en, 256., 304. + lower, 34., if bupyeong { 244. } else { 420. }, WHITE, 500, false);
    text(p, reading(&stop.name), 256., 346. + lower, 21., if bupyeong { 227. } else { 400. }, WHITE, 500, false);
    if next.is_some() {
        arrow(p, 256., 544., side, 52., WHITE);
    }
    for (stop, o) in [(prev, -side), (next, side)] {
        let Some(stop) = stop else {
            continue;
        };
        let x = 256. + o * 154.;
        let c = if same(stop, next) { WHITE } else { hex(0x9a9da1) };
        text(p, &stop.name, x, 533., 29., 137., c, 600, false);
        text(p, &stop.en, x, 565., 15., 147., c, 500, false);
    }
}
// Commons, Q20823454 Geomdan Oryu A01, Q20823455 Wangil A01, Q208234780
// Platform photographs of Gyeyang (digmon2001, 223925333863) and Gyulhyeon.
// Only the pale blue strip at the head carries the line colour.
fn incheon_blue(p: &Pen, stop: &Stop, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
    p.set_fill_style(hex(0x45404a));
    p.fill_rect(0., 0., 816., 600.);
    p.set_fill_style(hex(0x8fb4e4));
    p.fill_rect(0., 0., 816., 54.);
    text(p, &stop.code, 408., 128., 40., 200., hex(0xd6d8dc), 500, false);
    text(p, &stop.name, 408., 216., 88., 600., WHITE, 700, false);
    text(p, &stop.en, 408., 294., 43., 640., WHITE, 500, false);
    text(p, readings(&stop.name).unwrap_or_default(), 408., 347., 32., 600., WHITE, 500, false);
    p.set_fill_style(hex(0x8a868d));
    p.fill_rect(18., 414., 780., 3.);
    if next.is_some() {
        p.save();
        p.translate(408., 498.);
        p.scale(side, 1.);
        p.set_stroke_style(WHITE);
        p.set_line_width(7.);
        p.begin_path();
        p.move_to(-34., 0.);
        p.line_to(34., 0.);
        p.move_to(4., -30.);
        p.line_to(34., 0.);
        p.line_to(4., 30.);
        p.stroke();
        p.restore();
    }
    for (other, o) in [(prev, -side), (next, side)] {
        let Some(other) = other else { continue };
        let x = 408. + o * 226.;
        let c = if o == side { WHITE } else { hex(0x85818a) };
        text(p, &other.name, x, 490., 40., 300., c, 600, false);
        text(p, &other.en, x, 534., 22., 300., c, 500, false);
    }
}

/// The boards of Songdo (422, 3067): brown, the English name above the Korean one, and a pale
/// band below with the two neighbours and a yellow triangle beside the next.
fn songdo_brown(p: &Pen, stop: &Stop, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
    p.set_fill_style(hex(0x4a3f44));
    p.fill_rect(0., 0., 816., 600.);
    p.set_fill_style(hex(0xa09f9c));
    p.fill_rect(0., 448., 816., 152.);
    let digits = stop.code.trim_start_matches('I');
    text(p, "I", 356., 72., 58., 40., hex(0xe0b13a), 700, false);
    text(p, digits, 428., 72., 56., 120., WHITE, 500, false);
    text(p, &stop.en, 408., 170., 92., 700., WHITE, 500, false);
    text(p, &stop.name, 408., 274., 66., 620., WHITE, 600, false);
    text(p, readings(&stop.name).unwrap_or_default(), 408., 356., 38., 600., WHITE, 500, false);
    for (other, o) in [(prev, -side), (next, side)] {
        let Some(other) = other else { continue };
        let x = 408. + o * 244.;
        let c = if o == side { hex(0x26262a) } else { hex(0x6a6568) };
        text(p, &other.en, x, 482., 34., 270., c, 500, false);
        text(p, &other.name, x, 526., 30., 270., c, 600, false);
        text(p, readings(&other.name).unwrap_or_default(), x, 564., 19., 270., c, 500, false);
        if o == side {
            p.save();
            p.translate(408. + o * 78., 482.);
            p.scale(side, 1.);
            p.set_fill_style(hex(0xe0b13a));
            p.begin_path();
            p.move_to(-11., -12.);
            p.line_to(11., 0.);
            p.line_to(-11., 12.);
            p.fill();
            p.restore();
        }
    }
}

// Gyulhyeon keeps an older upright board on the columns between the tracks
// (Naver blog gtree5115 224476551895). It faces the platform across the track, so its
// arrows run the other way from those on the wall behind the passengers.
fn incheon_green(p: &Pen, stop: &Stop, wall: f64, prev: Option<&Stop>, next: Option<&Stop>) {
    let side = -wall;
    let ink = hex(0x4a4c4e);
    let disc = |x: f64, y: f64, rx: f64, ry: f64| {
        p.begin_path();
        p.ellipse(x, y, rx, ry, 0., 0., 7.);
        p.fill();
    };
    p.set_fill_style(hex(0x8fc48a));
    p.fill_rect(0., 0., 400., 800.);
    p.set_fill_style(hex(0x2f8a41));
    disc(200., 262., 256., 218.);
    p.fill_rect(0., 340., 400., 460.);
    p.set_fill_style(hex(0xe9e6e2));
    disc(200., 282., 232., 214.);
    p.set_fill_style(hex(0xb5472f));
    p.begin_path();
    p.arc(172., 136., 17., 0., 7.);
    p.fill();
    text(p, "I", 172., 137., 24., 20., WHITE, 700, false);
    text(p, &stop.code[1..], 224., 137., 30., 70., hex(0x4d4f50), 500, false);
    text(p, &spread(&stop.name, "  "), 200., 228., 84., 290., ink, 700, false);
    text(p, &stop.en, 200., 358., 38., 220., ink, 500, false);
    text(p, readings(&stop.name).unwrap_or_default(), 200., 408., 28., 230., ink, 500, false);
    for (other, o, y) in [(next, side, 548.), (prev, -side, 676.)] {
        let Some(other) = other else { continue };
        let x = 200. + o * 18.;
        text(p, &other.name, x, y, 50., 170., WHITE, 600, false);
        text(p, &other.en, x, y + 40., 26., 150., WHITE, 500, false);
        text(p, readings(&other.name).unwrap_or_default(), x, y + 66., 17., 150., WHITE, 500, false);
        arrow(p, 200. + o * 142., y + 30., o, 66., WHITE);
    }
}

// Incheon Grand Park A01 and Q20823481 Unyeon A02. The four photographed
// stations of Incheon Line 2 share this board, underground Unyeon included.
// The chevrons stand beside the next stop.
fn incheon_orange(p: &Pen, stop: &Stop, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
    let orange = hex(0xf08a24);
    p.set_fill_style(hex(0xe5861f));
    p.fill_rect(0., 0., 1044., 588.);
    p.set_fill_style(hex(0xb9b7ae));
    p.fill_rect(30., 30., 984., 528.);
    p.set_fill_style(hex(0x35383b));
    p.fill_rect(33., 33., 978., 522.);
    let wide = if stop.name.chars().count() > 2 { stop.name.to_string() } else { spread(&stop.name, " ") };
    text(p, &wide, 540., 136., 102., 560., WHITE, 700, false);
    let left = 540. - js::min(560., p.measure_text(&wide).width) / 2. - 22.;
    p.set_text_align(Align::Right);
    p.set_font(Font::new(station_font(false, "I"), 600, 44.));
    p.set_fill_style(orange);
    p.fill_text(&stop.code.replacen('I', "I ", 1), left, 108., 120.);
    text(p, &stop.en, 522., 226., 54., 640., WHITE, 600, false);
    text(p, reading(&stop.name), 522., 290., 36., 640., WHITE, 500, false);
    p.set_fill_style(hex(0xc9c9c4));
    p.fill_rect(100., 341., 844., 5.);
    p.fill_rect(519., 356., 5., 160.);
    if next.is_some() {
        let x = 522. + side * 395.;
        p.set_line_width(10.);
        p.set_line_cap(Cap::Butt);
        p.set_line_join(Join::Miter);
        for (i, c) in [(0., orange), (1., WHITE)] {
            let u = x - side * i * 26.;
            p.set_stroke_style(c);
            p.begin_path();
            p.move_to(u - side * 17., 400.);
            p.line_to(u + side * 17., 434.);
            p.line_to(u - side * 17., 468.);
            p.stroke();
        }
    }
    for (other, o) in [(prev, -side), (next, side)] {
        let ahead = o == side;
        let x = 522. + o * (if ahead { 196. } else { 216. });
        let c = if ahead { WHITE } else { hex(0x8f9294) };
        if let Some(other) = other {
            text(p, &other.name, x, 394., 43., 270., c, 600, false);
            text(p, &other.en, x, 440., 30., 270., c, 500, false);
            text(p, reading(&other.name), x, 481., 23., 270., c, 500, false);
        } else if !ahead {
            text(p, "당역종착", x, 394., 43., 270., c, 600, false);
            text(p, "Terminal Station", x, 440., 30., 270., c, 500, false);
            text(p, "终点站   終着駅", x, 481., 23., 270., c, 500, false);
        }
    }
}
// Commons, 20240907 신분당선 강남역 역명판. Aqua dotted glass occupies
// two of the four wall panels, with a blue enamel strip beneath the glass.
fn gangnam(p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
    p.set_fill_style(hex(0xe5e4e0));
    p.fill_rect(0., 0., 1500., 900.);
    p.set_fill_style(hex(0x878680));
    for i in (1..5).map(f64::from) {
        p.fill_rect(0., 180. * i - 1., 1500., 3.);
    }
    let mut g = Gradient::linear(0., 0., 0., 900.);
    g.add_color_stop(0., hex(0x174e73));
    g.add_color_stop(0.22, hex(0x3485a6));
    g.add_color_stop(0.39, hex(0xb6d1dc));
    g.add_color_stop(0.57, hex(0xb2d7e1));
    g.add_color_stop(0.72, hex(0x47a4c2));
    g.add_color_stop(1., hex(0x197da4));
    p.set_fill_style(g);
    p.fill_rect(375., 0., 750., 900.);
    p.set_fill_style(css("#d5e4e899"));
    p.begin_path();
    let mut y = 24.;
    while y < 900. {
        let mut x = 398.;
        while x < 1120. {
            let r = 2. + 11. * (1. - js::min(1., js::hypot(&[(x - 644.) / 362., (y - 453.) / 570.])));
            p.move_to(x + r, y);
            p.arc(x, y, r, 0., js::PI * 2.);
            x += 27.;
        }
        y += 28.;
    }
    p.fill();
    p.set_fill_style(hex(0x0e3773));
    p.fill_rect(375., 343., 750., 172.);
    p.set_fill_style(hex(0xc42332));
    p.fill_rect(375., 515., 750., 19.);
    p.set_fill_style(hex(0x53646e));
    for x in [396., 750., 1104.] {
        for y in [21., 320., 553., 877.] {
            p.begin_path();
            p.arc(x, y, 5., 0., js::PI * 2.);
            p.fill();
        }
    }
    text(p, "D07", 590., 394., 28., 53., WHITE, 500, false);
    text(p, "강   남", 750., 411., 69., 206., WHITE, 600, false);
    text(p, "Gangnam", 704., 467., 27., 159., WHITE, 500, false);
    for (stop, o) in [(prev, -side), (next, side)] {
        let Some(stop) = stop else {
            continue;
        };
        let centre = 750. + o * 556.;
        let x = centre + (if o < 0. && same(stop, next) { 78. } else { 0. });
        let c = if same(stop, next) { INK } else { hex(0x666565) };
        let yangjae = stop.code == "D08";
        text(p, &stop.code, x - 125., 403., 18., 42., c, 500, false);
        text(p, &stop.name, x - (if yangjae { 64. } else { 42. }), 410., 36., 109., c, 600, false);
        if yangjae {
            text(p, "(서초구청)", x + 26., 414., 23., 105., c, 600, false);
        }
        text(
            p,
            &format!("{}{}", stop.en, if yangjae { " (Seocho-gu Office)" } else { "" }),
            x - (if yangjae { 6. } else { 42. }),
            446.,
            17.,
            194.,
            c,
            500,
            false,
        );
        text(p, if yangjae { "良才 (瑞草區廳)" } else { "新論峴" }, x - 44., 471., 14., 124., c, 500, false);
        if same(stop, next) {
            arrow(p, centre + o * 132., 416., o, 47., c);
        }
    }
}
// The 2024-12-30 printed Seoul–Unjeongjungang timetable beside X106.
// This is a dated wall graphic, independent of the running service.
fn printed_schedule(p: &Pen) {
    let berry = hex(0x801344);
    p.set_fill_style(WHITE);
    p.fill_rect(1310., 40., 610., 306.);
    p.set_fill_style(berry);
    p.fill_rect(1310., 40., 610., 70.);
    text(p, "GTX A", 1371., 74., 26., 98., WHITE, 800, false);
    text(p, "열차운행 시각표", 1514., 61., 21., 174., WHITE, 600, false);
    text(p, "Train Timetable", 1514., 93., 15., 168., WHITE, 500, false);
    pill(p, 1842., 49., 51., 51., 26., WHITE);
    text(p, "서울", 1867., 69., 16., 37., INK, 600, false);
    text(p, "Seoul", 1867., 85., 10., 37., INK, 600, false);
    text(p, "운정중앙 방면", 1388., 130., 17., 121., INK, 600, false);
    text(p, "To Unjeongjungang", 1506., 130., 12., 109., INK, 500, false);
    text(p, "2024.12.30", 1843., 130., 11., 77., INK, 500, false);
    for j in (0..2).map(f64::from) {
        let x = 1356. + 275. * j;
        p.set_fill_style(INK);
        p.fill_rect(x, 149., 233., 1.);
        p.fill_rect(x, 167., 233., 1.);
        text(p, "시 Hour", x + 14., 158., 9., 27., INK, 600, false);
        text(p, "분 Minute", x + 55., 158., 9., 42., INK, 600, false);
        for i in (0..10).map(f64::from) {
            let h = 5. + j * 10. + i;
            let y = 176. + i * 15.;
            let minutes: &[f64] = if h == 5. {
                &[30., 45.]
            } else if h == 6. {
                &[0., 15., 25., 35., 45., 55.]
            } else if h == 23. {
                &[5., 15., 25., 40., 55.]
            } else if h == 24. {
                &[10., 25., 38.]
            } else {
                &[5., 15., 25., 35., 45., 55.]
            };
            text(p, &format!("{:0>2}", js::string(h)), x + 14., y, 11., 20., INK, 600, false);
            for (k, m) in minutes.iter().enumerate() {
                text(p, &format!("{:0>2}", js::string(*m)), x + 44. + k as f64 * 35., y, 11., 20., INK, 600, false);
            }
            p.set_fill_style(hex(0xb6b5b5));
            p.fill_rect(x, y + 7., 233., 0.7);
        }
    }
}
// Commons, 20241230 GTX-A 서울역 역명판. The terminal points to X105 on
// both faces. The timetable stays upright on the right of the assembly.
fn seoul(p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
    pill(p, 0., 26., 1310., 325., 15., hex(0x161719));
    let stop = next.or(prev);
    if let Some(stop) = stop {
        let o = if next.is_some() { side } else { -side };
        let x = 662. + o * 471.;
        pill(p, x - 41., 104., 82., 32., 5., WHITE);
        text(p, &stop.code, x, 121., 23., 71., INK, 600, false);
        text(p, &stop.name, x, 183., 55., 174., WHITE, 600, false);
        text(p, &stop.en, x, 228., 21., 179., WHITE, 600, false);
        text(p, reading(&stop.name), x, 254., 17., 181., WHITE, 500, false);
        arrow(p, x + o * 121., 181., o, 64., WHITE);
    }
    p.set_fill_style(WHITE);
    p.set_stroke_style(hex(0x78234a));
    p.set_line_width(13.);
    p.set_line_join(Join::Round);
    let bubble = Outline::svg("M388 10H939Q958 10 958 30V456L864 363H388Q368 363 368 343V30Q368 10 388 10Z");
    p.fill_path(&bubble);
    p.stroke_path(&bubble);
    pill(p, 600., 57., 126., 50., 9., INK);
    text(p, "X106", 663., 83., 37., 104., WHITE, 600, false);
    text(p, "서울역", 663., 181., 91., 281., INK, 600, false);
    text(p, "Seoul Station", 663., 252., 31., 219., INK, 600, false);
    text(p, "首尔站   ソウル駅", 663., 294., 27., 240., INK, 500, false);
    printed_schedule(p);
}
// Commons, 20260707 수인분당선 수원역 역명판 and 20260429 경의중앙선
// 홍대입구역 역명판. The coloured ends are concave at the centre.
fn korail_capsule(p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>, own: Option<&Stop>) {
    let tone = if own.is_some() { hex(0x31b9ae) } else { hex(0xeaa623) };
    for (stop, o) in [(prev, -side), (next, side)] {
        let Some(stop) = stop else {
            continue;
        };
        p.save();
        p.translate(768., 112.);
        p.scale(o, 1.);
        p.set_fill_style(tone);
        p.fill_path(&Outline::svg("M417 -76H690A76 76 0 0 1 690 76H417Q478 0 417 -76Z"));
        p.restore();
        let x = 768. + o * 581.;
        let c = if same(stop, next) {
            INK
        } else if own.is_some() {
            hex(0xb5d5ce)
        } else {
            WHITE
        };
        text(p, &stop.code, x - 12., 71., 23., 94., c, 500, true);
        text(p, &stop.name, x - 10., 112., 36., 121., c, 700, true);
        text(p, &stop.en, x - 12., 151., 18., 108., c, 500, true);
        text(p, reading(&stop.name).split(' ').next().unwrap(), x + 75., 151., 16., 52., c, 500, true);
    }
    pill(p, 335., 4., 866., 216., 108., tone);
    pill(p, 358., 27., 820., 170., 85., WHITE);
    pill(p, 382., 47., 130., 130., 65., tone);
    let Some(own) = own else {
        text(p, "K245", 447., 115., 64., 116., WHITE, 500, true);
        text(p, "수    원", 739., 110., 102., 274., INK, 700, true);
        text(p, "Suwon", 1010., 83., 42., 157., INK, 600, true);
        text(p, "水  原", 987., 143., 36., 102., INK, 500, true);
        return;
    };
    // Two-syllable names are set wide apart.
    let name = if js::length(&own.name) == 2 { spread(&own.name, "    ") } else { own.name.clone() };
    let hanja = if own.code == "K311" { "孝昌公園" } else { reading(&own.name).split(' ').next().unwrap() };
    text(p, &own.code, 447., 115., 64., 116., WHITE, 500, true);
    text(p, &name, 739., 110., 102., 363., INK, 700, true);
    text(p, &own.en, 1030., 83., 42., 206., INK, 600, true);
    text(p, hanja, 987., 143., 36., 146., INK, 500, true);
}
/// Side platforms of the Gyeongui Line below ground, Hyochang Park to Gajwa.
/// Commons and field photographs in docs/seoul-station-survey.md.
fn gyeongui(stop: &Stop) -> Option<Panel> {
    let (panels, stripe) = match &*stop.code {
        "K311" => ((1.24, 7., 0xa3a3a2), Some(0x8c8c8c)),
        "K312" => ((1.27, 7., 0xb4b4a6), Some(0x565a5b)),
        "K313" => ((1., 4., 0xb3b2ae), None),
        "K314" => ((0.73, 3., 0x494648), None),
        "K315" => ((0.66, 4., 0xc0beb6), None),
        _ => return None,
    };
    let own = stop.clone();
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| korail_capsule(p, side, prev, next, Some(&own));
    Some(Panel { panels: Some(panels), stripe, ..Panel::new(3.84, 0.56, 1536., 224., paint) })
}
// Earlier SMRT wall strips have a striped wedge above and below the name.
// The 614 wings sweep back on both edges. 618 retains the older typography
// without neighbouring numbers. These stops add a transfer strip.
fn wings(code: &str) -> Option<(u32, u32, Option<&'static str>)> {
    Some(match code {
        // Yeongdeungpo-gu Office, 20180915-151228
        "523" => (0x3f398d, 0x008575, None),
        // 20250727 5호선 여의도역 역명판
        "526" => (0x633a89, 0x633a89, None),
        // 5호선 역명판 2017.12.22, Wangsimni
        "540" => (0x615b94, 0x169a8b, None),
        // 20260626 6호선 연신내역 역명판
        "614" => (0xc48841, 0xdf925c, None),
        // Digital Media City, 20191022-092436
        // The strip is teal over blue: 2443, 4104, 4259.
        "618" => (0xb06816, if WEB_LOOK { 0x167fbc } else { 0x0c889c }, Some("数码媒体城")),
        // 20240810 암사역 역명판
        "810" => (0xc0607a, 0xc0607a, None),
        // 20240810 8호선 천호역 역명판
        "811" => (0xc0607a, 0x4a367c, None),
        _ => return None,
    })
}
/// Second names in brackets after the name, each read from a photograph
/// listed in docs/seoul-platform-form.md.
fn second_name(code: &str) -> Option<&'static str> {
    Some(match code {
        "716" => "서울과학기술대",
        "720" => "한국열린사이버대",
        "721" => "서일대입구",
        "738" => "살피재",
        "744" => "구로구청",
        "813" => "평화의문",
        "814" => "송파구청",
        "815" => "한솔병원",
        "823" => "성남법원·검찰청",
        "824" => "신구대학교",
        _ => return None,
    })
}
/// Lines 7 and 8 keep the same strip along the wall. Every stop listed here
/// was checked in a photograph (docs/seoul-elevated-platforms.md). Wings on
/// the outer wall of an island platform sweep back on both edges.
struct WallWing {
    hue: u32,
    strip: u32,
    /// Large enamelled panels. Joints of square and upright tiles are
    /// already in the wall finish.
    panels: Option<(f64, f64, u32)>,
    old: bool,
    swept: bool,
}
/// 709 stands in the open and draws its own strip on the tiled bay.
pub const JANGAM_STRIP: u32 = 0x4f7a35;
fn wall_wing(code: &str) -> Option<WallWing> {
    const OLIVE: u32 = 0x606d3d;
    const LATE: u32 = 0x69763f;
    const ROSE: u32 = 0xc0607a;
    let wing = |hue: u32, old: bool| WallWing { hue, strip: hue, panels: None, old, swept: false };
    let slab = |hue: u32, shade: u32| WallWing { panels: Some((1.2, 4., shade)), ..wing(hue, hue == OLIVE) };
    let island = |shade: u32| WallWing { swept: true, ..slab(OLIVE, shade) };
    let mut found = match code.parse::<u32>().ok()? {
        709 => WallWing { swept: true, ..wing(JANGAM_STRIP, true) },
        712 => island(0x67a84c),
        713 => island(0x6fa3a8),
        714 => island(0xcfc5c1),
        715 => island(0xcfc9c9),
        729 => island(0xcac7c2),
        742 => island(0xa3c2a6),
        750 => island(0xc6c5c2),
        716..=719 | 724..=726 | 730 | 733 | 734 | 736..=739 | 741 | 743 | 745 | 747 | 749 => wing(OLIVE, true),
        720..=723 | 727 | 731 | 735 => wing(LATE, false),
        732 => WallWing { panels: Some((0.6, 3., 0xe6e6e2)), ..wing(LATE, false) },
        740 => slab(OLIVE, 0xe4e2dd),
        744 => slab(OLIVE, 0xe5c9bb),
        748 => WallWing { swept: true, ..wing(LATE, true) },
        812 | 813 | 816 | 818 | 819 | 823..=827 => wing(ROSE, false),
        814 => slab(ROSE, 0xe2e0da),
        815 => slab(ROSE, 0xe0ddd6),
        817 => slab(ROSE, 0xb9b2a8),
        _ => return None,
    };
    // Transfer line colour above the green strip.
    match code {
        "717" => found.strip = 0xd98a4a,
        "725" => found.strip = 0x8f78b4,
        "727" | "814" => found.strip = 0x3aa277,
        "734" => found.strip = 0xe6814c,
        "736" => found.strip = 0x6fb9d8,
        "744" => (found.hue, found.strip) = (0x567537, 0x2f9e74),
        _ => {}
    }
    Some(found)
}
// Every stop opened with the second phase carries the same sign. Boards on
// tiled side walls end square. The tunnel wall opposite an island and the
// Eungam loop have wings swept back on both edges.
/// Walls of Lines 5 to 8 carry the strip above eye level: its middle is about
/// 1.9 m over the floor when read against tile courses, benches and wall feet.
const HIGH_STRIP: f64 = 0.46;
fn wing(route: &str, st: &Platform) -> Panel {
    let stop = &st.stop;
    let known = wings(&stop.code);
    let wall = wall_wing(&stop.code);
    let (line, strip, cn) = wall.as_ref().map(|w| (w.hue, w.strip, None)).or(known).unwrap_or_else(|| {
        let tone = match &route[..2] {
            // Deeper on the branch to Macheon (33930, 33931, 33936, 33940).
            "K5" if !WEB_LOOK && stop.code.starts_with('P') => 0x4f3390,
            "K5" => 0x4e4585,
            "K6" => 0xb06f2c,
            "K7" => 0x5d6c36,
            _ => 0xb85a74,
        };
        // Strip of the crossing line above the plain strip, on tiled walls. Tones
        // are estimates from the sign photographs in docs/seoul-platform-form.md.
        let strip = match &*stop.code {
            "518" => 0x16835a,
            "525" => 0x1c4fa3,
            "547" => 0xcf6f7d,
            "612" => 0xdf7a3a,
            "622" => 0x3f9e5f,
            "626" => 0x6b48b8,
            "633" => 0xe08a58,
            "634" => 0x4a3f86,
            "644" => 0x17429c,
            "645" => 0x4c6b43,
            _ => tone,
        };
        (tone, strip, None)
    });
    // Line 6 prints the far arrow and no numbers beside the neighbours. Listed
    // here are the stops where a photograph of the wall shows it (319, 320,
    // 551, 886, 887, 2599, 2600, 2628, 2777, 3627, 3812, 3828, 3832, 3857,
    // 3869, 3870, 3872, 3900, 3901, 3903, 3991, 4011, 4021, 4032, 4042, 5858,
    // 23576, 24663, 25008, 25398, 26494, 41214). Hapjeong and the newer print
    // of Taereung keep the numbers (4116, 2872).
    let early = !WEB_LOOK
        && matches!(
            &*stop.code,
            "610"
                | "611"
                | "612"
                | "613"
                | "615"
                | "616"
                | "617"
                | "619"
                | "620"
                | "621"
                | "623"
                | "624"
                | "626"
                | "629"
                | "630"
                | "631"
                | "632"
                | "633"
                | "634"
                | "635"
                | "636"
                | "637"
                | "638"
                | "639"
                | "640"
                | "641"
                | "642"
                | "643"
                | "644"
                | "646"
                | "647"
        );
    let old = wall.as_ref().map_or(early || stop.code == "614" || stop.code == "618", |w| w.old);
    let swept = if let Some(wall) = &wall {
        wall.swept
    } else if known.is_some() {
        stop.code == "614"
    } else {
        st.layout.as_deref() == Some("island") || ["611", "613", "614", "615", "618"].contains(&&*stop.code) || !WEB_LOOK && stop.code == "616"
    };
    // Extend the enamel strip to the adjoining wall. The vertical centre
    // of the printed strip is 39 px above the plaque's mounting centre.
    let up = if among(route, "5678") { HIGH_STRIP } else { 0. };
    // The strip beside the boards of Gimpo Airport is a redder violet (5495, 33338).
    let along = if !WEB_LOOK && stop.code == "512" { 0x6b1f4e } else { line };
    let mut bands = vec![(2.60 + up, 0.338, along)];
    if stop.code == "618" {
        bands.extend(if WEB_LOOK { [(2.878 + up, 0.102, 0x167fbc), (2.81 + up, 0.033, 0x064dca)] } else { [(2.895 + up, 0.068, 0x0c889c), (2.827 + up, 0.067, 0x2470c4)] });
    } else if stop.code == "540" && !WEB_LOOK {
        // Teal over green at Wangsimni (915, 2781, 2822, 3552).
        bands.extend([(2.981 + up, 0.125, 0x1f8a94), (2.856 + up, 0.125, 0x12843a)]);
    } else if strip != line {
        bands.push((2.86 + up, 0.138, strip));
    }
    // Konkuk University has a newer print: all names on the strip, a duller olive
    // and bare wings (photographs 2841, 5896, 5943 and 6824).
    let one_line = !WEB_LOOK && stop.code == "727";
    let (line, strip) = if one_line { (0x4a4f38, 0x23704f) } else { (line, strip) };
    if one_line {
        bands = vec![(2.60 + up, 0.338, line), (2.86 + up, 0.138, strip)];
    }
    if !WEB_LOOK && among(route, "5678") {
        // Aluminium edges hold the enamel.
        let top = if stop.code == "540" { 3.05 } else if bands.len() > 1 { 2.935 } else { 2.775 };
        bands.extend([(2.425 + up, 0.022, 0xb4b7b6), (2.775 + up, 0.018, 0xb4b7b6)]);
        if top > 2.8 && stop.code != "618" {
            bands.push((top + up, 0.018, 0xb4b7b6));
        }
        // White plates run above and below the strip at Mongchontoseong, each with
        // a thin metal edge (photographs 2449, 2477, 2688 and 5947).
        if stop.code == "813" {
            bands.extend([
                (2.909 + up, 0.25, 0xe9e8e6),
                (2.289 + up, 0.25, 0xe9e8e6),
                (3.043 + up, 0.018, 0xb4b7b6),
                (2.155 + up, 0.018, 0xb4b7b6),
            ]);
        }
    }
    let panels = if let Some(wall) = &wall {
        wall.panels
    } else if known.is_none() || matches!(&*stop.code, "523" | "540" | "810") {
        None
    } else if stop.code == "526" {
        Some((0.55, 6., 0xe4dfd8))
    } else {
        Some((0.69, 5., 0xe6e5df))
    };
    // Yaksu and Cheonggu print the way to the other line on the upper strip:
    // Yaksu on the face towards Cheonggu (3828), Cheonggu on both faces (2623
    // and 41217 towards Yaksu, 41212 towards Sindang). Which of the panels
    // carry it is an estimate.
    let change = match &*stop.code {
        "633" if !WEB_LOOK => Some(("3호선 갈아타는 곳", "Transfer to Line 3", "3號線 換乘", &["634"][..])),
        "634" if !WEB_LOOK => Some(("5호선 갈아타는 곳", "Transfer To Line 5", "5號線 換乘", &["633", "635"][..])),
        _ => None,
    };
    let stop = stop.clone();
    let six = super::stations::k6_survey::second_name(route, &stop.code).or_else(|| k5_walls::second_name(route, &stop.code));
    let split = route.starts_with("K5");
    let second = second_name(&stop.code).filter(|_| wall.is_some()).or(six.map(|n| n.0));
    // Hapjeong of Line 6 prints it on the green strip as Jamsil does, and has no
    // row of wings of its own (11606, 11600).
    let hapjeong = !WEB_LOOK && route.starts_with("K6") && stop.code == "622";
    let guide = wall.is_some() && (matches!(&*stop.code, "814" | "817") || !WEB_LOOK && stop.code == "815") || hapjeong;
    // Digital Media City writes both ways to the other lines on its two blue
    // stripes, towards World Cup Stadium from the wing on either wall (2815, 920).
    let media_city = !WEB_LOOK && route.starts_with("K6") && stop.code == "618";
    // Gongdeok hangs a dark board to Line 5 under the next name, on the face
    // that names Daeheung (3640).
    let gongdeok = !WEB_LOOK && route.starts_with("K6") && stop.code == "626";
    Panel {
        at: 2.49 + up,
        bands,
        panels,
        enamel: true,
        ..Panel::new(4.32, 2.07, 1536., 736., move |p, side, prev, next| {
            if strip != line {
                p.set_fill_style(hex(strip));
                if stop.code == "540" && !WEB_LOOK {
                    p.set_fill_style(hex(0x1f8a94));
                }
                if stop.code == "540" && !WEB_LOOK {
                    // Together almost as high as the violet one (915, 3552, 33995).
                    p.fill_rect(0., 171., 1536., 45.);
                    p.set_fill_style(hex(0x12843a));
                    p.fill_rect(0., 216., 1536., 45.);
                } else {
                    p.fill_rect(0., 212., 1536., 49.);
                }
                if stop.code == "618" {
                    p.set_fill_style(hex(if WEB_LOOK { 0x064dca } else { 0x2470c4 }));
                    p.fill_rect(0., if WEB_LOOK { 242. } else { 236. }, 1536., if WEB_LOOK { 12. } else { 25. });
                }
            }
            if gongdeok && next.is_some_and(|s| s.code == "625") {
                transfer_board(p, side);
            }
            if media_city {
                let stadium = if next.is_some_and(|s| s.code == "619") { side } else { -side };
                transfer_stripes(p, stadium);
            }
            if let Some((ko, en, cn, to)) = change {
                if next.is_some_and(|s| to.contains(&&*s.code)) {
                    text(p, ko, 180., 237., 34., 270., WHITE, 600, false);
                    text(p, en, 430., 226., 22., 240., WHITE, 500, false);
                    text(p, cn, 430., 249., 19., 240., WHITE, 500, false);
                }
            }
            // Transfer guide on the trailing side: printed on the green strip at
            // Jamsil (7524), on a separate orange plate at Garak Market (5505).
            if guide {
                // At Seokchon the plate is dark (2876, 5121, 33784, 39165).
                let nine = stop.code == "815";
                let orange = nine || stop.code == "817";
                let x = 768. - side * if orange { 485. } else { 560. };
                let y = if orange { 229. } else { 237. };
                if orange {
                    p.set_fill_style(hex(if nine { 0x3a3b41 } else { 0xe07a34 }));
                    p.fill_rect(x - 270., 196., 540., 66.);
                }
                p.save();
                p.translate(x + side * if orange { 232. } else { 165. }, y);
                p.scale(side, 1.);
                p.set_stroke_style(WHITE);
                p.set_line_width(7.);
                p.begin_path();
                p.move_to(-20., 0.);
                p.line_to(16., 0.);
                p.move_to(1., -15.);
                p.line_to(17., 0.);
                p.line_to(1., 15.);
                p.stroke();
                p.restore();
                let (label, size, room) = if nine { ("갈아타는 곳  9", 44., 380.) } else if orange { ("3호선 갈아타는 곳", 44., 380.) } else { ("2호선 갈아타는 곳", 34., 270.) };
                text(p, label, x, y, size, room, WHITE, 600, false);
            }
            // Taereung writes the way to Line 7 on the green strip, on the side
            // towards Hwarangdae (3569, 5593, 5595, 5937). Sizes are estimates.
            if !WEB_LOOK && stop.code == "645" {
                let to = if next.is_some_and(|s| s.code == "646") { side } else { -side };
                let x = 768. + to * 470.;
                arrow(p, x + to * 195., 237., to, 42., WHITE);
                text(p, "7호선 갈아타는 곳", x, 228., 30., 300., WHITE, 600, false);
                text(p, "Transfer to Line 7", x, 252., 16., 300., WHITE, 500, false);
            }
            p.save();
            p.translate(768., 329.);
            p.scale(-side, 1.);
            let top = if swept { "M-184 -65L70 -326H486L232 -65Z" } else { "M-184 -65L42 -326H200V-65Z" };
            let bottom = if swept { "M-184 65L130 405H543L232 65Z" } else { "M-184 65L88 405H200V65Z" };
            let blades = Outline::svg(&format!("{} {}", top, bottom));
            p.set_fill_style(hex(if one_line { 0x5c5936 } else { line }));
            p.fill_path(&blades);
            p.clip_path(&blades);
            p.set_fill_style(hex(0xf2f2eb));
            for i in (0..8).map(f64::from) {
                p.fill_rect(-200., -325. + i * 20., 768., 15. - i * 1.9);
                p.fill_rect(-200., 388. - i * 20., 768., 15. - i * 1.9);
            }
            p.restore();
            // The names at Taereung stand on a newer coral strip (2872, 5589, 5595,
            // 5887, 5938).
            p.set_fill_style(hex(if !WEB_LOOK && stop.code == "645" { 0xbd6a50 } else { line }));
            p.fill_rect(0., 269., 1536., 120.);
            if !WEB_LOOK {
                p.set_fill_style(hex(0xb4b7b6));
                p.fill_rect(0., 263., 1536., 7.);
                p.fill_rect(0., 388., 1536., 8.);
            }
            if one_line {
                one_line_names(p, &stop, side, prev, next);
                return;
            }
            pill(p, 710., 146., 116., 116., 58., WHITE);
            text(p, &stop.code, 768., 206., 53., 107., hex(line), 600, false);
            let cheonho = stop.code == "811";
            let size = if old { 86. } else { 75. };
            if let Some(second) = second {
                // Both parts keep clear of the arrows, 250 px to either side.
                let first = js::length(&stop.name) as f64 * size * 0.88;
                let rest = (js::length(second) as f64 + 0.5) * 38.;
                let fit = js::min(1., 450. / (first + rest + 10.));
                let at = 769. - (first + rest + 10.) * fit / 2.;
                text(p, &stop.name, at + first * fit / 2., 329., size * js::max(fit, 0.8), first * fit, WHITE, 600, false);
                text(p, &format!("({second})"), at + (first + 10. + rest / 2.) * fit, 336., 42. * js::max(fit, 0.8), rest * fit, WHITE, 600, false);
            } else {
                text(p, &stop.name, if cheonho { 682. } else { 769. }, 329., size, if cheonho { 172. } else { 456. }, WHITE, 600, false);
            }
            if cheonho {
                text(p, "(풍납토성)", 886., 340., 44., 191., WHITE, 600, false);
            }
            let cx = 768. - side * 48.;
            // On Line 5 the second name has a line of its own (875, 897, 33944, 52972).
            if let Some((_, own)) = six.filter(|_| split) {
                text(p, &stop.en, cx, 424., 42., 286., WHITE, 500, false);
                text(p, &format!("({own})"), cx, 462., 28., 286., WHITE, 500, false);
            } else {
                text(p, &format!("{}{}", stop.en, if cheonho { " (Pungnaptoseong)".to_owned() } else { six.map_or_else(String::new, |n| format!(" ({})", n.1)) }), cx, 437., 44., 286., WHITE, 500, false);
            }
            text(
                p,
                &if let Some(cn) = cn { format!("{}  {}", cn, reading(&stop.name)) } else { reading(&stop.name).to_owned() },
                cx - side * 19.,
                496.,
                29.,
                238.,
                WHITE,
                500,
                false,
            );
            for (near, o) in [(prev, -side), (next, side)] {
                let Some(near) = near else {
                    continue;
                };
                let x = 768. + o * 516.;
                let c = if same(near, next) { WHITE } else { hex(0xe3ddea) };
                if !old {
                    pill(p, x - 129., 293., 72., 72., 36., c);
                    text(p, &near.code, x - 93., 329., 31., 62., hex(line), 600, false);
                }
                let mid = x + (if old { 0. } else { 39. });
                text(p, &near.name, mid, 302., 39., 176., c, 600, false);
                text(p, &near.en, mid, 340., 22., 182., c, 500, false);
                text(p, readings(&near.name).unwrap_or_default(), mid, 369., 17., 181., c, 500, false);
            }
            if next.is_some() {
                arrow(p, 768. + side * (if old { 691. } else { 284. }), 329., side, if old { 107. } else { 67. }, WHITE);
                // The older prints have no small wedge beside the name (319, 2599,
                // 2628, 2777, 3244, 3627, 3903, 23576, 25008, 2600). Saejeol and
                // Hangangjin keep it, as their later prints do (885, 7592).
                let plain = !WEB_LOOK && matches!(&*stop.code, "624" | "629" | "630" | "635" | "636" | "637" | "638" | "642");
                if old && !plain {
                    p.save();
                    p.translate(768. + side * 268., 329.);
                    p.scale(side, 1.);
                    p.set_fill_style(WHITE);
                    p.fill_path(&Outline::svg("M-19 -22L22 0L-19 22Z"));
                    p.restore();
                }
            }
            if stop.code == "526" {
                let to = if next.is_some_and(|s| s.code == "527") { side } else { -side };
                let x = 768. + to * 507.;
                p.set_fill_style(WHITE);
                p.fill_rect(x - 250., 394., 500., 102.);
                arrow(p, x + to * 207., 445., to, 58., INK);
                p.set_fill_style(hex(0xa58d5e));
                p.fill_rect(x - 129., 394., 245., 102.);
                pill(p, x - 122., 409., 71., 71., 36., WHITE);
                text(p, "9", x - 87., 447., 48., 50., INK, 600, false);
                text(p, "개화", x + 30., 410., 22., 143., WHITE, 600, false);
                text(p, "Gaehwa", x + 30., 431., 13., 145., WHITE, 600, false);
                text(p, "중앙보훈병원", x + 30., 456., 23., 143., WHITE, 600, false);
                text(p, "VHS Medical Center", x + 30., 481., 13., 145., WHITE, 600, false);
                text(p, "갈아타는 곳", x - to * 190., 429., 25., 112., INK, 600, false);
                text(p, "Transfer", x - to * 190., 463., 20., 108., INK, 600, false);
            }
        })
    }
}
/// The board of Gongdeok to Line 5. `way` is the side of the sheet its arrow
/// points to. Sizes are estimates from the one photograph, which cuts off its
/// foot.
fn transfer_board(p: &Pen, way: f64) {
    let c = 768. + way * 516.;
    let left = c - 166.;
    p.set_fill_style(hex(0x26304a));
    p.fill_rect(left, 406., 332., 326.);
    arrow(p, left + 58., 470., way, 62., WHITE);
    text(p, "갈아타는 곳", left + 134., 545., 44., 232., WHITE, 600, false);
    text(p, "Transfer", left + 70., 590., 30., 108., WHITE, 500, false);
    text(p, "換乘  乗り換え", left + 92., 626., 22., 150., WHITE, 500, false);
    pill(p, left + 22., 650., 60., 60., 30., hex(0x7a4f9e));
    text(p, "5", left + 52., 682., 46., 40., WHITE, 600, false);
    for (x, ko, en, end) in [(146., "김포공항", "Gimpo Int'l Airport", "방화"), (262., "하남검단산", "Hanam Geomdansan", "마천")] {
        text(p, ko, left + x, 664., 25., 108., WHITE, 600, false);
        text(p, en, left + x, 689., 13., 108., WHITE, 500, false);
        text(p, end, left + x, 714., 23., 108., WHITE, 600, false);
    }
}
/// The two blue stripes of Digital Media City. `way` is the side of the sheet
/// on which World Cup Stadium lies. The arrow of the upper stripe points away
/// from there and that of the lower one towards it. Sizes are estimates.
fn transfer_stripes(p: &Pen, way: f64) {
    let c = 768. + way * 575.;
    p.set_fill_style(hex(0x3d9cc0));
    p.fill_rect(c - 192., 213., 384., 23.);
    arrow(p, c - way * 176., 224.5, -way, 22., WHITE);
    text(p, "경의·중앙선 갈아타는 곳", c - 72., 225., 19., 160., WHITE, 600, false);
    text(p, "Transfer to Gyeongui·Jungang Line", c + 87., 225., 13., 138., WHITE, 500, false);
    arrow(p, c + way * 176., 248.5, way, 22., WHITE);
    text(p, "공항철도 갈아타는곳", c + way * 72., 249., 20., 160., WHITE, 600, false);
    text(p, "Transfer to Airport Railroad", c - way * 87., 244., 14., 144., WHITE, 500, false);
    text(p, "空港鐵道 換乘", c - way * 87., 256., 10., 100., WHITE, 500, false);
}
/// Everything on the strip: the next stop, an arrow, the number and the name
/// with its readings, and the stop before.
fn one_line_names(p: &Pen, stop: &Stop, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
    let tone = hex(0x4a4f38);
    pill(p, 541., 285., 88., 88., 44., WHITE);
    text(p, &stop.code, 585., 331., 40., 74., tone, 600, false);
    text(p, &stop.name, 768., 331., 74., 262., WHITE, 600, false);
    text(p, &stop.en, 1012., 307., 38., 210., WHITE, 500, false);
    text(p, reading(&stop.name), 1012., 353., 26., 210., WHITE, 500, false);
    for (near, o) in [(prev, -side), (next, side)] {
        let Some(near) = near else { continue };
        // The names stand a little to the right of the middle.
        let x = if o < 0. { 210. } else { 1360. };
        let c = if same(near, next) { WHITE } else { hex(0xdfe0d8) };
        pill(p, x - 170., 293., 72., 72., 36., c);
        text(p, &near.code, x - 134., 330., 31., 62., tone, 600, false);
        text(p, &near.name, x + 20., 314., 42., 220., c, 600, false);
        text(p, &near.en, x - 24., 356., 20., 130., c, 500, false);
        text(p, readings(&near.name).unwrap_or_default(), x + 100., 356., 15., 110., c, 500, false);
    }
    if next.is_some() {
        arrow(p, if side < 0. { 450. } else { 1155. }, 329., side, if side < 0. { 60. } else { 44. }, WHITE);
    }
}
// Boards of the later extensions fill one 1.2 × 0.6 m wall panel. A white
// face in a frame of the line colour carries the route diagram, with the
// next stop under the arrow. Photographs are listed in
// docs/seoul-elevated-platforms.md.
fn route_board(stop: &Stop, hue: u32, edge: u32, width: f64, height: f64) -> Panel {
    // Taller boards at two stops space the same rows out and print larger.
    let py = js::round(960. * height / width);
    let (stop, hue, k) = (stop.clone(), hex(hue), py / 480.);
    let z = js::min(1.25, k);
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        let length = js::length(&stop.name) as f64;
        let size = if length > 5. { 68. } else { 86. } * z;
        let line = 289. * k;
        // Violet as the rim at Hanam Pungsan and Hanam City Hall (6677, 7435, 42879, 42881).
        let grey = hex(if !WEB_LOOK && matches!(&*stop.code, "556" | "557") { 0x6f4a9e } else { 0x59555c });
        // The only board at Sinnae points back to Bonghwasan.
        let head = if stop.code == "648" && next.is_none() { -side } else { side };
        p.set_fill_style(hue);
        p.fill_rect(0., 0., 960., py);
        p.set_fill_style(WHITE);
        p.fill_rect(24., 24., 912., py - 48.);
        let second = !WEB_LOOK && stop.code == "557";
        let wide = if second { 540. } else { js::min(560., length * size * 1.02) };
        let (x, r) = (480. + 52. * z, 48. * z);
        let left = x - wide / 2. - 26. * z - 2. * r;
        pill(p, left, 103. * k - r, 2. * r, 2. * r, r, hue);
        text(p, &stop.code, left + r, 105. * k, 39. * z, 80. * z, WHITE, 600, false);
        if second {
            // 7435, 42879.
            text(p, &stop.name, x - 130. * z, 103. * k, 68. * z, 280., INK, 600, false);
            text(p, "(덕풍·신장)", x + 145. * z, 107. * k, 44. * z, 250., INK, 600, false);
            text(p, "Hanam City Hall (Deokpung & Sinjang)", 480., 173. * k, 36. * z, 800., INK, 600, false);
        } else {
            text(p, &stop.name, x, 103. * k, size, 560., INK, 600, false);
            text(p, &stop.en, 480., 173. * k, 40. * z, 640., INK, 600, false);
        }
        text(p, readings(&stop.name).unwrap_or_default(), 480., 225. * k, 31. * z, 700., INK, 500, false);
        // Hanam Geomdansan ends the line: nothing leads to its empty side, and no arrow
        // stands where the trains arrive (333, 42878; 46720, 46765).
        let lone = |near: Option<&Stop>| !WEB_LOOK && stop.code == "558" && near.is_none();
        let empty = |o: f64| lone(if o == side { next } else { prev });
        p.set_stroke_style(grey);
        p.set_line_width(7.);
        p.set_line_dash(&[7., 6.]);
        p.begin_path();
        p.move_to(if empty(-1.) { 480. } else { 68. }, line);
        p.line_to(if empty(1.) { 480. } else { 893. }, line);
        p.stroke();
        p.set_line_dash(&[]);
        // Misa: a black line with a second small arrow to the next stop (2171, 2682).
        let misa = !WEB_LOOK && stop.code == "555";
        if misa && next.is_some() {
            p.set_stroke_style(INK);
            p.begin_path();
            p.move_to(480., line);
            p.line_to(480. + side * 381., line);
            p.stroke();
            arrow(p, 480. + side * 110., line, side, 30., INK);
        }
        pill(p, 452., line - 28., 56., 56., 28., grey);
        pill(p, 459., line - 21., 42., 42., 21., WHITE);
        if !lone(next) {
            arrow(p, 480. + head * 381., line, head, 76., if misa { INK } else { grey });
        }
        for (near, o) in [(prev, -side), (next, side)] {
            if lone(near) {
                continue;
            }
            let u = 480. + o * 225.;
            pill(p, u - 16., line - 16., 32., 32., 16., grey);
            let Some(near) = near else { continue };
            let c = if same(near, next) || head != side { INK } else { hex(0x8a878c) };
            text(p, &near.name, u, 348. * k, 42. * z, 320., c, 600, false);
            text(p, &near.en, u, 389. * k, 24. * z, 320., c, 500, false);
            text(p, readings(&near.name).unwrap_or_default(), u, 422. * k, 20. * z, 320., c, 500, false);
        }
    };
    Panel { edge: Some(edge), ..Panel::new(width, height, 960., py, paint) }
}
// Lit lime boards of the 2012 extension, and the unlit one at Gulpocheon.
fn lime_board(stop: &Stop, lit: bool) -> Panel {
    let stop = stop.clone();
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        p.set_fill_style(hex(if lit { 0x83b63c } else { 0x6a8a2c }));
        p.fill_rect(0., 0., 960., 480.);
        if lit {
            let mut g = Gradient::linear(0., 0., 0., 480.);
            g.add_color_stop(0., hex(0x83b03a));
            g.add_color_stop(0.5, hex(0xabd65c));
            g.add_color_stop(1., hex(0x7eac36));
            p.set_fill_style(g);
            p.fill_rect(0., 0., 960., 480.);
        }
        let wide = js::min(470., js::length(&stop.name) as f64 * 98.);
        text(p, &stop.name, 480., 142., 94., 470., WHITE, 700, false);
        text(p, &stop.code, 480. + wide / 2. + 42., 96., 32., 64., WHITE, 600, false);
        text(p, &stop.en, 480., 216., 38., 470., WHITE, 600, false);
        text(p, readings(&stop.name).unwrap_or_default(), 480., 260., 30., 470., WHITE, 500, false);
        p.set_fill_style(hex(0xf2d53a));
        p.save();
        p.translate(480. + side * (wide / 2. + if side > 0. { 100. } else { 52. }), 142.);
        p.scale(side, 1.);
        p.fill_path(&Outline::svg("M-14 -18L16 0L-14 18Z"));
        p.restore();
        for (near, o) in [(prev, -side), (next, side)] {
            let Some(near) = near else { continue };
            let c = if same(near, next) { WHITE } else { hex(0xc9dba6) };
            let u = 480. + o * 290.;
            text(p, &near.name, u, 344., 56., 320., c, 600, false);
            text(p, &near.en, u, 392., 29., 320., c, 500, false);
            text(p, readings(&near.name).unwrap_or_default(), u, 428., 24., 320., c, 500, false);
        }
    };
    Panel { edge: Some(if lit { 0x2b2b26 } else { 0x8a8d88 }), ..Panel::new(1.2, 0.6, 960., 480., paint) }
}
// Lit boards of the Gimpo Goldline, 2019 to 2026: a dotted line with a ring
// for this station and an arrow towards the next one.
fn goldline(stop: &Stop) -> Panel {
    let stop = stop.clone();
    let tone = hex(0xa98a2c);
    let paper = hex(0xeef2f6);
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        // Sau carries its second name on every plate (990, 34052).
        let second = |s: &Stop| s.code == "G106";
        let spaced = |s: &Stop| match js::length(&s.name) {
            _ if second(s) => "사우(김포시청)".to_string(),
            2 => spread(&s.name, "  "),
            _ => s.name.clone(),
        };
        let english = |s: &Stop| if second(s) { "Sau(Gimpo City Hall)".to_string() } else { s.en.to_string() };
        let third = |s: &Stop| if second(s) { "沙隅(金浦市厅)   サウ(キンポ市庁)" } else { reading(&s.name) };
        p.set_fill_style(paper);
        p.fill_rect(0., 0., 960., 472.);
        let x = if js::length(&stop.name) > 3 || second(&stop) { 300. } else { 368. };
        pill(p, x - 44., 56., 88., 88., 44., tone);
        text(p, &stop.code, x, 101., 30., 72., WHITE, 600, false);
        text(p, &spaced(&stop), 510., 100., 82., 340., INK, 600, false);
        text(p, &english(&stop), 480., 176., 38., 460., INK, 500, false);
        text(p, third(&stop), 480., 220., 30., 460., INK, 500, false);
        p.set_stroke_style(hex(0x6d747c));
        p.set_line_width(5.);
        p.set_line_dash(&[5., 7.]);
        p.begin_path();
        let (back, ahead) = (prev.is_some(), next.is_some());
        p.move_to(if back || side < 0. && ahead { 96. } else { 480. }, 284.);
        p.line_to(if ahead && side > 0. || back && side < 0. { 864. } else { 480. }, 284.);
        if back && ahead {
            p.move_to(96., 284.);
            p.line_to(864., 284.);
        }
        p.stroke();
        p.set_line_dash(&[]);
        p.set_fill_style(paper);
        p.begin_path();
        p.arc(480., 284., 17., 0., js::PI * 2.);
        p.fill();
        p.set_line_width(7.);
        p.stroke();
        for (station, o) in [(prev, -side), (next, side)] {
            let Some(station) = station else { continue };
            let x = 480. + o * 245.;
            let coming = same(station, next);
            let c = if coming { INK } else { hex(0x969ba0) };
            p.set_fill_style(hex(0x6d747c));
            p.begin_path();
            p.arc(x, 284., 9., 0., js::PI * 2.);
            p.fill();
            text(p, &spaced(station), x, 346., 46., 300., c, 600, false);
            text(p, &english(station), x, 389., 22., 300., c, 500, false);
            text(p, third(station), x, 419., 19., 300., c, 500, false);
            if coming {
                arrow(p, 480. + o * 388., 284., o, 58., hex(0x6d747c));
            }
        }
    };
    Panel { edge: Some(0x8a7134), ..Panel::new(1.34, 0.66, 960., 472., paint) }
}
// 20260829 인천국제공항철도 홍대입구역 역명판. Keep the pictogram
// above the type and destination pair below the fine white rule.
fn airport_hongik(p: &Pen, side: f64, _prev: Option<&Stop>, next: Option<&Stop>) {
    p.set_fill_style(hex(0x505b5f));
    p.fill_rect(0., 0., 672., 896.);
    airport_mark(p, 336., 198., 114.);
    text(p, "홍대입구", 336., 418., 84., 402., WHITE, 600, false);
    text(p, "Hongik Univ.", 336., 502., 44., 362., WHITE, 500, false);
    text(p, "弘大入口", 336., 558., 31., 315., WHITE, 500, false);
    p.set_fill_style(WHITE);
    p.fill_rect(64., 627., 544., 4.);
    let stops = if next.is_some_and(|s| s.code == "A02") {
        [("공덕", "Gongdeok", "孔德"), ("서울역", "Seoul Station", "ソウル駅  首尔站")]
    } else {
        [("디지털미디어시티", "Digital Media City", "数码媒体城"), ("김포공항", "Gimpo Int'l Airport", "金浦空港")]
    };
    for (i, (ko, en, sub)) in stops.iter().enumerate() {
        let i = i as f64;
        let x = 336. - side * 93.;
        let y = 708. + i * 91.;
        text(p, ko, x - 98., y, 43., 168., WHITE, 600, false);
        text(p, en, x + 105., y - 13., 23., 191., WHITE, 500, false);
        text(p, sub, x + 105., y + 16., 19., 187., WHITE, 500, false);
    }
    arrow(p, 336. + side * 211., 753., side, 124., WHITE);
}
// The same slate plate at Seoul, Gongdeok, Digital Media City and, twice as
// wide as high, Magongnaru. The list gives the next stop and a hub beyond.
fn airport_slate(line: &Line, stop: &Stop, wide: bool) -> Panel {
    let (stops, stop) = (line.stops.clone(), stop.clone());
    let paint = move |p: &Pen, side: f64, _prev: Option<&Stop>, next: Option<&Stop>| {
        p.set_fill_style(hex(0x505b5f));
        p.fill_rect(0., 0., if wide { 1024. } else { 672. }, if wide { 512. } else { 896. });
        let (x, w) = if wide { (300., 440.) } else { (336., 520.) };
        airport_mark(p, x, if wide { 110. } else { 198. }, if wide { 74. } else { 114. });
        text(p, &stop.name, x, if wide { 262. } else { 418. }, if wide { 82. } else { 84. }, w, WHITE, 600, false);
        text(p, &stop.en, x, if wide { 342. } else { 502. }, if wide { 42. } else { 44. }, w, WHITE, 500, false);
        text(p, reading(&stop.name), x, if wide { 400. } else { 558. }, 31., w, WHITE, 500, false);
        p.set_fill_style(WHITE);
        if wide {
            p.fill_rect(552., 60., 4., 392.);
        } else {
            p.fill_rect(64., 627., 544., 4.);
        }
        let Some(next) = next else {
            // Trains end at Seoul Station, and the plate says so (#18534, #26713).
            if stop.code == "A01" {
                text(p, "종착역", x, 708., 62., w, WHITE, 600, false);
                text(p, "Terminal Station", x, 775., 36., w, WHITE, 500, false);
                text(p, "終着駅 · 终点站", x, 825., 29., w, WHITE, 500, false);
            }
            return;
        };
        let find = |code: &str| stops.iter().position(|s| s.code == code).map_or(-1., |i| i as f64);
        let at = find(&stop.code);
        let step = js::sign(find(&next.code) - at);
        // The first interchange after the next stop.
        let beyond = |i: usize| (i as f64 - at) * step;
        let hub = (0..stops.len())
            .filter(|&i| beyond(i) > 1. && ["A01", "A03", "A05", "A10"].contains(&&*stops[i].code))
            .min_by(|&i, &j| beyond(i).total_cmp(&beyond(j)))
            .map(|i| &stops[i]);
        let cx = if wide { 790. } else { 336. - side * 93. };
        for (i, s) in [Some(next), hub].into_iter().flatten().enumerate() {
            let h = if wide { 120. + i as f64 * 100. } else { 708. + i as f64 * 91. };
            text(p, &s.name, cx - 98., h, 43., 168., WHITE, 600, false);
            text(p, &s.en, cx + 105., h - 13., 23., 191., WHITE, 500, false);
            text(p, reading(&s.name), cx + 105., h + 16., 19., 187., WHITE, 500, false);
        }
        if wide {
            arrow(p, 790., 390., side, 130., WHITE);
        } else {
            arrow(p, 336. + side * 211., 753., side, 124., WHITE);
        }
    };
    let [width, height, px, py] = if wide { [2.4, 1.2, 1024., 512.] } else { [1.5, 2., 672., 896.] };
    Panel { edge: Some(0x565656), ..Panel::new(width, height, px, py, paint) }
}
// Cargo Terminal: a pale stadium in a navy frame, set in the fluted band.
fn cargo_terminal(stop: &Stop) -> Panel {
    let stop = stop.clone();
    let navy = hex(0x1c3f78);
    Panel::new(2.6, 0.5, 1536., 296., move |p: &Pen, _, _, _| {
        p.clear_rect(0., 0., 1536., 296.);
        pill(p, 0., 0., 1536., 296., 148., hex(0x1f3f74));
        pill(p, 20., 20., 1496., 256., 128., hex(0xeceae4));
        text(p, &stop.name, 520., 152., 120., 660., navy, 600, false);
        text(p, &stop.en, 1130., 112., 54., 500., navy, 500, false);
        text(p, reading(&stop.name), 1130., 192., 44., 460., navy, 500, false);
    })
}
// Line 2, Commons: Wangsimni (20180916-080526), Jamsil
// (20180914-141438), Yeoksam (20250705). Yeoksam and Jamsil have
// the adjoining stations in the continuous band. At Jamsil that band is
// green beside the name and turns to pink over green, the colour of Line 8,
// behind the pictograms (#3337, #3555).
fn green_plaque(stop: &Stop) -> Panel {
    let stop = stop.clone();
    let yeoksam = stop.code == "221";
    let wangsimni = stop.code == "208";
    let jamsil = !WEB_LOOK && stop.code == "216";
    let wings = yeoksam || jamsil;
    let tone = hex(0x126a3b);
    let w = if wings { 2048. } else { 1024. };
    let ko = if yeoksam {
        "(센터필드)"
    } else if wangsimni {
        "(성동구청)"
    } else {
        "(송파구청)"
    };
    let en = if yeoksam {
        "(Centerfield)"
    } else if wangsimni {
        "(Seongdong-gu Office)"
    } else {
        "(Songpa-gu Office)"
    };
    let bands = match &*stop.code {
        "216" if jamsil => vec![(2.64, 0.19, 0xc9567f), (2.395, 0.3, 0x126a3b)],
        "216" => vec![],
        _ => vec![(2.49, if yeoksam { 0.18 } else { 0.22 }, 0x126a3b)],
    };
    let size = if jamsil { (5.52, 0.69) } else if yeoksam { (4.16, 0.52) } else { (2.76, 0.69) };
    Panel {
        bands,
        enamel: true,
        ..Panel::new(size.0, size.1, w, 256., move |p, side, prev, next| {
            if wings {
                p.set_fill_style(tone);
                if jamsil {
                    p.fill_rect(0., 37., w, 182.);
                } else {
                    p.fill_rect(0., 84., w, 88.);
                }
                for (station, o) in [(prev, -side), (next, side)] {
                    let Some(station) = station else {
                        continue;
                    };
                    let x = 1024. + o * 791.;
                    pill(p, x - 160., 100., 56., 56., 28., WHITE);
                    text(p, &station.code, x - 132., 128., 26., 48., tone, 600, false);
                    text(p, &station.name, x - 34., 128., 45., 113., WHITE, 600, false);
                    text(p, &station.en, x + 97., 111., 26., 123., WHITE, 600, false);
                    text(p, reading(&station.name), x + 97., 147., 18., 126., WHITE, 600, false);
                }
                if next.is_some() {
                    arrow(p, 1024. + side * 567., 128., side, 51., WHITE);
                }
            }
            p.save();
            p.translate((w - 1024.) / 2., 0.);
            pill(p, 0., 0., 1024., 256., 128., tone);
            pill(p, 23., 22., 978., 212., 106., hex(0xefefef));
            pill(p, 54., 60., 136., 136., 68., hex(0x087639));
            text(p, &stop.code, 122., 128., 62., 117., WHITE, 600, false);
            text(p, &if wangsimni { stop.name.clone() } else { spread(&stop.name, "  ") }, 452., 85., 89., 272., INK, 600, false);
            text(p, ko, 742., 99., 48., 252., INK, 600, false);
            text(p, &stop.en, 452., 152., 37., 253., INK, 600, false);
            text(p, en, 751., 154., 29., 268., INK, 600, false);
            text(p, reading(&stop.name), 451., 204., 32., 273., INK, 500, false);
            p.restore();
        })
    }
}
// Commons, Siheung_City_Hall_Stn._board. One lobe on each side of the white
// capsule; the stop behind the train is dimmed and only the next has an arrow.
fn seohae_capsule(p: &Pen, stop: &Stop, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
    let green = hex(0x5fb336);
    pill(p, 8., 42., 1744., 180., 90., green);
    for (other, o, ahead) in [(prev, -side, false), (next, side, true)] {
        let Some(other) = other else { continue };
        let x = 880. + o * 640.;
        let c = if ahead { WHITE } else { hex(0x3d7a2a) };
        p.set_fill_style(if ahead { WHITE } else { hex(0x6f7a72) });
        p.begin_path();
        p.arc(x - 104., 104., 27., 0., 7.);
        p.fill();
        text(p, &other.code, x - 104., 105., 22., 46., if ahead { INK } else { green }, 600, false);
        text(p, &other.name, x + if js::length(&other.name) > 3 { 18. } else { 6. }, 102., 46., 176., c, 600, false);
        text(p, &other.en, x + 8., 146., 25., 196., c, 500, false);
        text(p, reading(&other.name), x + 8., 180., 20., 196., c, 500, false);
        if ahead {
            p.save();
            p.translate(880. + o * 800., 132.);
            p.scale(o, 1.);
            p.set_stroke_style(WHITE);
            p.set_line_width(9.);
            p.begin_path();
            p.move_to(-34., 0.);
            p.line_to(24., 0.);
            p.move_to(-4., -27.);
            p.line_to(24., 0.);
            p.line_to(-4., 27.);
            p.stroke();
            p.restore();
        }
    }
    pill(p, 372., 2., 1016., 260., 130., green);
    pill(p, 398., 28., 964., 208., 104., WHITE);
    p.set_fill_style(green);
    p.begin_path();
    p.arc(508., 132., 72., 0., 7.);
    p.fill();
    text(p, &stop.code, 508., 133., 60., 122., WHITE, 500, false);
    if super::stations::ki_survey::capsule(p, stop) {
        return;
    }
    let (x, room) = if js::length(&stop.name) > 4 { (800., 400.) } else { (760., 330.) };
    text(p, &stop.name, x, 132., 102., room, INK, 600, false);
    text(p, &stop.en, 1165., 104., 46., 310., INK, 500, false);
    text(p, reading(&stop.name), 1165., 160., 34., 310., INK, 500, false);
}
/// 7호선 도봉산역 역명판, Commons and two visits in 2026. A green house
/// outline over the window sill. Only the neighbour ahead is printed.
fn dobongsan(p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
    let green = hex(0x4a632c);
    let pale = hex(0xe9ebe2);
    p.set_fill_style(green);
    p.fill_path(&Outline::svg("M480 6L948 398V792H12V398Z"));
    pill(p, 408., 64., 144., 144., 72., pale);
    text(p, "710", 480., 140., 72., 122., green, 600, false);
    text(p, "도봉산", 480., 300., 142., 470., WHITE, 600, false);
    p.set_fill_style(pale);
    p.fill_rect(12., 398., 936., 10.);
    p.fill_rect(12., 592., 936., 10.);
    text(p, "Dobongsan", 480., 456., 74., 420., WHITE, 500, false);
    text(p, reading("도봉산"), 480., 540., 46., 420., WHITE, 500, false);
    let o = if next.is_some() { side } else { -side };
    let Some(stop) = next.or(prev) else { return };
    arrow(p, 480. + o * 175., 700., o, 118., WHITE);
    text(p, &stop.name, 480. - o * 70., 672., 76., 250., WHITE, 600, false);
    text(p, &stop.en, 480. - o * 70., 744., 36., 240., WHITE, 500, false);
}
// Physical dimensions are estimated from wall tiles and neighbouring
// fittings. Panels without a steel edge use the canvas silhouette.
// 203 을지로3가, 217 잠실새내 and 220 선릉 hang plain green frames on the panel walls, the
// last one upright. No strip runs behind them. The Sillim Line prints the
// same layout in navy straight on a wall panel, without a frame.
fn line_board(stop: &Stop, tall: bool, sillim: bool) -> Panel {
    let stop = stop.clone();
    let (w, h) = if tall { (736., 1008.) } else { (1024., 592.) };
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        let c = w / 2.;
        let tone = hex(if sillim { 0x1f3c83 } else { 0x3a8f35 });
        let grey = hex(0x9da0a2);
        p.set_fill_style(hex(if sillim { 0xe9e9e6 } else { 0xf0f1f1 }));
        p.fill_rect(0., 0., w, h);
        if !sillim {
            p.set_stroke_style(tone);
            p.set_line_width(34.);
            p.stroke_rect(17., 17., w - 34., h - 34.);
        }
        let (x, y, r) = if tall { (c, 190., 76.) } else { (262., 140., 56.) };
        pill(p, x - r, y - r, r * 2., r * 2., r, tone);
        text(p, &stop.code, x, y + 3., r * 0.95, r * 1.6, WHITE, 600, false);
        // Name, English and other readings: height, size and width.
        let (x, rows) = if tall {
            (c, [(355., 150., w - 120.), (478., 62., w - 160.), (552., 42., w - 160.)])
        } else {
            (612., [(142., 120., 560.), (232., 48., w - 160.), (288., 34., w - 160.)])
        };
        for ((name, weight), (y, size, width)) in [(&*stop.name, 600), (&*stop.en, 600), (plate_reading(&stop.code, &stop.name).unwrap_or_default(), 500)].into_iter().zip(rows) {
            text(p, name, x, y, size, width, INK, weight, false);
        }
        let (y, reach) = if tall { (700., 200.) } else { (400., 270.) };
        p.set_stroke_style(grey);
        p.set_line_width(5.);
        p.begin_path();
        p.move_to(c - reach - 60., y);
        p.line_to(c + reach + 60., y);
        p.stroke();
        arrow(p, c + side * (reach + 70.), y, side, 44., hex(0x6b6e70));
        pill(p, c - 19., y - 19., 38., 38., 19., grey);
        pill(p, c - 12., y - 12., 24., 24., 12., WHITE);
        for (station, o) in [(prev, -side), (next, side)] {
            let Some(station) = station else { continue };
            let at = c + o * reach;
            let shade = if o == side { INK } else { hex(0x8b8d90) };
            pill(p, at - 15., y - 15., 30., 30., 15., shade);
            let [name, en] = if tall { [(68., 58., 260.), (126., 30., 250.)] } else { [(68., 48., 330.), (116., 25., 320.)] };
            text(p, &station.name, at, y + name.0, name.1, name.2, shade, 600, false);
            text(p, &station.en, at, y + en.0, en.1, en.2, shade, 500, false);
        }
    };
    // The Sillim Line prints the name on the wall panel itself (6939, 7574, 6956, 6946).
    let edge = if sillim { WEB_LOOK.then_some(0xd4d5d3) } else { Some(0x2c7a34) };
    Panel { edge, ..Panel::new(w / 768., h / 768., w, h, paint) }
}
/// Coloured part of a pill board, on the side the train does not head for.
struct Pill {
    width: f64,
    px: f64,
    hue: u32,
    from: f64,
    to: f64,
    /// Station number between the Korean and the other names.
    central: bool,
}
// Flat pill boards with the name on the line colour and white ends.
// Gasan Digital Complex and Sanseong, linked in
// docs/seoul-elevated-platforms.md. Sizes are read against the wall tiles.
fn pill_board(stop: &Stop, board: Pill) -> Panel {
    let Pill { width, px, hue, from, to, central } = board;
    let (stop, hue) = (stop.clone(), hex(hue));
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        pill(p, 0., 0., px, 192., 96., hex(0x8f979b));
        pill(p, 7., 7., px - 14., 178., 89., WHITE);
        // The arrow end is the wider one, on whichever side the train heads.
        let (l, r) = if side < 0. { (from, to) } else { (px - to, px - from) };
        let w = r - l;
        p.set_fill_style(hue);
        p.fill_rect(l, 7., w, 178.);
        let disc = if central { l + w * 0.48 } else { l + 94. };
        pill(p, disc - 62., 34., 124., 124., 62., WHITE);
        text(p, &stop.code, disc, 97., 58., 104., hue, 600, false);
        if central {
            text(p, &stop.name, (l + disc - 62.) / 2., 97., 76., disc - l - 92., WHITE, 600, false);
            let (x, room) = ((disc + 62. + r) / 2., r - disc - 92.);
            text(p, &stop.en, x, 74., 56., room, WHITE, 600, false);
            text(p, reading(&stop.name), x, 137., 36., room, WHITE, 500, false);
        } else {
            text(p, &spread(&stop.name, "  "), l + w * 0.45, 97., 92., w * 0.34, WHITE, 600, false);
            let x = l + w * 0.81;
            text(p, &stop.en, x, 75., 48., w * 0.31, WHITE, 500, false);
            text(p, reading(&stop.name), x, 130., 34., w * 0.31, WHITE, 500, false);
        }
        for (near, o, lead) in [(prev, -side, false), (next, side, true)] {
            let Some(near) = near else { continue };
            let inset = if lead { 170. } else { 40. };
            let x = if o < 0. { (l + inset) / 2. } else { (px + r - inset) / 2. };
            let color = if lead { INK } else { hue };
            text(p, &near.name, x, 66., 58., 220., color, 600, false);
            text(p, &near.en, x, 115., 32., 220., color, 500, false);
            text(p, reading(&near.name), x, 149., 24., 200., color, 500, false);
        }
        if next.is_some() {
            arrow(p, if side < 0. { 84. } else { px - 84. }, 96., side, 100., INK);
        }
    };
    Panel::new(width, width * 192. / px, px, 192., paint)
}
/// Square boards at Sinseol-dong (#1297, #34006), Dongdaemun (#1299, #34013)
/// and Jongno 5-ga (#52, #2243).
fn framed(stop: &Stop) -> Panel {
    let (navy, grey) = (hex(0x25408f), hex(0x55585c));
    let stop = stop.clone();
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        p.set_fill_style(navy);
        p.fill_rect(0., 0., 680., 550.);
        p.set_fill_style(hex(0xf3f4f5));
        p.fill_rect(13., 13., 654., 524.);
        let long = js::length(&stop.name) > 3;
        pill(p, if long { 144. } else { 158. }, 72., 92., 92., 46., navy);
        text(p, &stop.code, if long { 190. } else { 204. }, 119., 41., 82., WHITE, 600, false);
        text(p, &stop.name, if long { 384. } else { 390. }, 118., 86., if long { 290. } else { 270. }, INK, 600, false);
        text(p, &stop.en, 340., 200., 37., 420., INK, 500, false);
        text(p, reading(&stop.name), 340., 248., 29., 440., INK, 500, false);
        p.set_stroke_style(grey);
        p.set_line_width(4.);
        p.set_line_dash(&[5., 5.]);
        p.begin_path();
        p.move_to(65., 334.);
        p.line_to(615., 334.);
        p.stroke();
        p.set_line_dash(&[]);
        pill(p, 322., 316., 36., 36., 18., grey);
        pill(p, 328., 322., 24., 24., 12., WHITE);
        for (near, o) in [(prev, -side), (next, side)] {
            let Some(near) = near else { continue };
            let x = 340. + o * 156.;
            let c = if same(near, next) { INK } else { hex(0x7b7e82) };
            pill(p, x - 11., 323., 22., 22., 11., grey);
            text(p, &near.name, x, 407., 42., 210., c, 600, false);
            text(p, &near.en, x, 449., 21., 200., c, 500, false);
            text(p, reading(&near.name), x, 481., 18., 200., c, 500, false);
        }
        if next.is_some() {
            arrow(p, 340. + side * 276., 334., side, 64., grey);
        }
    };
    Panel { edge: Some(0x27418c), bands: vec![(2.98, 0.3, 0x8f9395)], ..Panel::new(1.36, 1.1, 680., 550., paint) }
}
/// Stations of the Ui-Sinseol Line with a second name.
fn ui_second_name(code: &str) -> Option<(&'static str, &'static str)> {
    Some(match code {
        "S110" => ("도선사입구", "Doseonsa"),
        "S112" => ("덕성여대", "Duksung Women's University"),
        "S118" => ("서경대", "Seokyeong University"),
        "S119" => ("국민대입구", "Kookmin University"),
        "S120" => ("돈암", "Donam"),
        _ => return None,
    })
}
/// Ui-Sinseol Line: a backlit black board set flush into the white wall
/// panels, 2.4 m wide beside 1.2 m panels. Hwagye and Samyang Sageori
/// photographs are linked in docs/seoul-station-survey.md. The lime disc
/// carries the station number instead of the operator's mark.
fn ui_board(stop: &Stop) -> Panel {
    let stop = stop.clone();
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        let (lime, dim, ground) = (hex(0x9bc92e), hex(0x8d9089), hex(0x17181a));
        let second = ui_second_name(&stop.code);
        let up = if second.is_some() { 24. } else { 0. };
        p.set_fill_style(ground);
        p.fill_rect(0., 0., 1200., 640.);
        let size = if js::length(&stop.name) > 5 { 86. } else { 104. };
        p.set_font(Font::new(station_font(false, &stop.name), 700, size));
        let w = js::min(700., js::or(p.measure_text(&stop.name).width, 400.));
        let x = 600. + 66.;
        pill(p, x - w / 2. - 136., 58. - up, 104., 104., 52., lime);
        text(p, &stop.code, x - w / 2. - 84., 113. - up, 40., 88., ground, 700, false);
        text(p, &stop.name, x, 112. - up, size, w, WHITE, 700, false);
        if let Some((name, _)) = second {
            text(p, &format!("({name})"), 600., 172., 42., 600., WHITE, 600, false);
        }
        let en = second.map_or_else(|| stop.en.clone(), |(_, en)| format!("{} ({en})", stop.en));
        let [y, h, z, k] = if second.is_some() { [226., 40., 276., 34.] } else { [210., 48., 268., 38.] };
        text(p, &en, 600., y, h, 1040., WHITE, 600, false);
        text(p, reading(&stop.name), 600., z, k, 900., WHITE, 500, false);
        // A dotted line with this station ringed at the centre.
        p.set_fill_style(WHITE);
        for u in js::upto(170., 1030., 9.) {
            p.fill_rect(u, 349., 5., 14.);
        }
        if next.is_some() {
            p.save();
            p.translate(600. + side * 452., 356.);
            p.scale(side, 1.);
            p.fill_path(&Outline::svg("M42 0L-4 -40L-22 -40L8 -8H-60V8H8L-22 40H-4Z"));
            p.restore();
        }
        pill(p, 574., 330., 52., 52., 26., WHITE);
        pill(p, 585., 341., 30., 30., 15., ground);
        for (near, o) in [(prev, -side), (next, side)] {
            let Some(near) = near else { continue };
            let u = 600. + o * 272.;
            let c = if same(near, next) { WHITE } else { dim };
            pill(p, u - 15., 341., 30., 30., 15., c);
            text(p, &near.name, u, 440., 56., 330., c, 700, false);
            text(p, &near.en, u, 498., 34., 330., c, 600, false);
            text(p, reading(&near.name), u, 542., 26., 330., c, 500, false);
        }
    };
    Panel { edge: Some(0x55595c), panels: Some((0.9, 3., 0xe9e9e7)), ..Panel::new(2.44, 1.3, 1200., 640., paint) }
}
// Lines 1 and 2 share a round-ended plaque on a band in the line colour.
// Mullae photographs are linked in docs/seoul-underground-platforms.md.
// `line_plaque` draws the plaques of the lines 3 and 4.
/// Band of a Line 2 wall that is two thirds as high as the plaque, not one
/// third: Sadang (#2873), Nakseongdae (#24596) and Ahyeon (#25525). Its upper
/// part takes the colour of the crossing line at Sindang (#5933), Seoul
/// National University of Education (#26249) and Yeongdeungpo-gu Office (#2855).
fn broad_band(route: &str, code: &str) -> Option<Option<u32>> {
    if WEB_LOOK || route != "K2" {
        return None;
    }
    match code {
        "226" | "227" | "242" => Some(None),
        "206" => Some(Some(0xcf8a58)),
        "223" => Some(Some(0xdf6b3f)),
        // A yellow band over the green one (1207, 2084, 2723).
        "220" => Some(Some(0xe3b02c)),
        "236" => Some(Some(0x6f4fa0)),
        _ => None,
    }
}
fn metro_capsule(route: &str, stop: &Stop, dir: f64) -> Option<Panel> {
    let number = stop.code.split('-').next().and_then(|n| n.parse::<u32>().ok());
    let color = match route.get(..2)? {
        "K1" if number.is_some_and(|n| n > 124 && n < 132) => 0x2b4a8f,
        "K2" => 0x12763f,
        _ => return None,
    };
    let metro1 = route.starts_with("K1");
    if metro1 && (renewed(&stop.code) || refaced(route, &stop.code, dir)) {
        return Some(framed(stop));
    }
    // Dongmyo adds the orange of Line 6 above the navy band (#3510, #25765).
    // Jongno 3-ga has orange over purple between its boards and navy only beside
    // the name (#271 of July 2024, #41364).
    let broad = broad_band(route, &stop.code);
    let bands = match &*stop.code {
        _ if let Some(Some(upper)) = broad => vec![(2.58, 0.14, upper), (2.42, 0.18, color)],
        _ if broad.is_some() => vec![(2.49, 0.32, color)],
        "127" if metro1 => vec![(2.655, 0.15, 0xcf8257), (2.49, 0.18, 0x2b4a8f)],
        "130" if metro1 => vec![(2.575, 0.17, 0xe88a2c), (2.405, 0.17, 0x5f3f86)],
        _ => vec![(2.49, 0.18, color)],
    };
    let stop = stop.clone();
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        let tone = hex(color);
        p.set_fill_style(tone);
        // Middle of the names beside the plaque.
        let mid = match broad {
            Some(None) => {
                p.fill_rect(0., 49., 2048., 158.);
                128.
            }
            Some(Some(upper)) => {
                p.fill_rect(0., 118., 2048., 89.);
                p.set_fill_style(hex(upper));
                p.fill_rect(0., 49., 2048., 69.);
                p.set_fill_style(tone);
                162.
            }
            None => {
                p.fill_rect(0., 84., 2048., 88.);
                128.
            }
        };
        for (station, o) in [(prev, -side), (next, side)] {
            let Some(station) = station else { continue };
            let x = 1024. + o * 791.;
            pill(p, x - 160., mid - 28., 56., 56., 28., WHITE);
            text(p, &station.code, x - 132., mid, 26., 48., tone, 600, false);
            text(p, &station.name, x - 34., mid, 45., 113., WHITE, 600, false);
            text(p, &station.en, x + 97., mid - 17., 26., 123., WHITE, 600, false);
            text(p, plate_reading(&stop.code, &station.name).unwrap_or("undefined"), x + 97., mid + 19., 18., 126., WHITE, 600, false);
        }
        if next.is_some() {
            arrow(p, 1024. + side * 567., mid, side, 51., WHITE);
        }
        p.save();
        p.translate(512., 0.);
        pill(p, 0., 0., 1024., 256., 128., tone);
        pill(p, 23., 22., 978., 212., 106., hex(0xefefef));
        pill(p, 54., 60., 136., 136., 68., tone);
        text(p, &stop.code, 122., 128., 62., 117., WHITE, 600, false);
        let name = if js::length(&stop.name) < 4 { spread(&stop.name, "  ") } else { stop.name.to_string() };
        text(p, &name, 580., 92., 96., 600., INK, 600, false);
        text(p, &stop.en, 580., 164., 42., 600., INK, 600, false);
        text(p, plate_reading(&stop.code, &stop.name).unwrap_or("undefined"), 580., 207., 29., 560., INK, 500, false);
        p.restore();
    };
    Some(Panel { bands, enamel: true, ..Panel::new(4.16, 0.52, 2048., 256., paint) })
}
/// Jichuk, whose boards hang under a valley roof.
pub fn butterfly_stop(line: &Line, st: &Platform) -> bool {
    line.code == "K3" && st.stop.code == "319"
}
pub fn station_plaque(line: &Line, st: &Platform, dir: f64) -> Option<Panel> {
    if st.stop.code == "K336" {
        return Some(uncheon_board::panel(&st.stop));
    }
    if butterfly_stop(line, st) {
        return Some(jichuk_boards::names(&st.stop));
    }
    if !WEB_LOOK && line.code == "K3" && st.stop.code == "316" {
        return Some(jichuk_boards::wall_capsule(&st.stop));
    }
    if suin_sheets::has_sheets(&line.code, &st.stop.code) {
        return Some(suin_sheets::panel(&st.stop));
    }
    if st.outside && matches!(line.code.get(..2), Some("K4" | "Kc" | "Kf")) && st.stop.code != "K114" {
        return line_plaque(line, st);
    }
    if line.code.starts_with("K1") && st.stop.code == "P172" {
        return Some(standing_board(&st.stop));
    }
    if st.outside && let Some(board) = korail_board(line, &st.stop) {
        return Some(board);
    }
    if line.code == "Km" {
        return Some(goldline(&st.stop));
    }
    if line.code == "K7" && st.stop.code == "710" {
        return Some(Panel::new(1.34, 1.12, 960., 800., dobongsan));
    }
    if line.code == "K7" && st.stop.code == "709" {
        return Some(wing(&line.code, st));
    }
    if line.code == "K6" && st.stop.code == "648" {
        return Some(route_board(&st.stop, 0xa8522b, 0xa8522b, 1.5, 1.05));
    }
    let stop = st.stop.clone();
    if line.code == "Ka" {
        if !st.outside && ("I112"..="I132").contains(&&*stop.code) {
            return Some(Panel {
                edge: Some(0xaeb2b7),
                ..Panel::new(1.09, 2.18, 512., 1024., move |p, side, prev, next| incheon_panel(p, &stop, side, prev, next))
            });
        }
        if !WEB_LOOK && !st.outside && ("I133"..="I138").contains(&&*stop.code) {
            return Some(Panel {
                edge: Some(0x34363a),
                ..Panel::new(1.36, 1., 816., 600., move |p, side, prev, next| songdo_brown(p, &stop, side, prev, next))
            });
        }
        let (width, height) = if st.outside { (1.02, 0.75) } else { (1.36, 1.) };
        return Some(Panel {
            edge: Some(0x34363a),
            ..Panel::new(width, height, 816., 600., move |p, side, prev, next| incheon_blue(p, &stop, side, prev, next))
        });
    }
    if line.code == "Ki" && !st.outside && st.layout.as_deref() == Some("side") && st.siding.is_none() {
        return Some(Panel::new(4.4, 0.66, 1760., 264., move |p, side, prev, next| seohae_capsule(p, &stop, side, prev, next)));
    }
    if line.code == "Kb" {
        return Some(Panel {
            edge: Some(0x34363a),
            ..Panel::new(1.74, 0.98, 1044., 588., move |p, side, prev, next| incheon_orange(p, &stop, side, prev, next))
        });
    }
    if st.outside {
        if ["K2", "K2S"].contains(&&*line.code) {
            return elevated_plaque(&stop);
        }
        return None;
    }
    let number = st.stop.code.parse().unwrap_or(f64::NAN);
    if line.code == "K7" && number > 750. {
        // Bucheon City Hall, 33384 and 7556: a white board in an olive rim.
        return Some(if number < 755. || number == 756. || number == 758. {
            lime_board(&st.stop, number != 758.)
        } else {
            route_board(&st.stop, 0x67702c, if number < 760. { 0x67702c } else { 0x24241f }, 1.2, 0.6)
        });
    }
    if line.code == "K8" && number < 810. {
        return Some(if number == 809. {
            route_board(&st.stop, 0xad1858, 0x454b4b, 1.2, 0.98)
        } else {
            route_board(&st.stop, 0xad1858, 0x27252c, 1.2, 0.6)
        });
    }
    // The Hanam extension has bare panel walls with framed boards.
    if line.code == "K5" && matches!(&*st.stop.code, "554" | "555" | "556" | "557" | "558") {
        let board = route_board(&st.stop, 0x5b3f96, 0x5b3f96, 1.2, 0.6);
        // All but Gangil have a black case round them (2682, 42881, 42879, 7149).
        let edge = if WEB_LOOK || st.stop.code == "554" { 0x5b3f96 } else { 0x1c1a20 };
        let at = if WEB_LOOK { board.at } else { k5_walls::BOARD };
        return Some(Panel { edge: Some(edge), at, ..board });
    }
    if !WEB_LOOK && line.code.starts_with("K5") && st.stop.code == "524" {
        return Some(k5_walls::market_board(&st.stop));
    }
    if !WEB_LOOK && line.code == "K5M" && st.stop.code == "P555" {
        return Some(k5_walls::terminal_board(&st.stop));
    }
    if line.code == "K8" && number == 820. {
        return Some(route_board(&st.stop, 0xcf4356, 0xcf4356, 1.1, 0.68));
    }
    if line.code == "K7" && st.stop.code == "746" {
        return Some(pill_board(&st.stop, Pill { width: 3.6, px: 1880., hue: 0x7b8420, from: 480., to: 1392., central: true }));
    }
    if line.code == "K8" && st.stop.code == "822" {
        return Some(pill_board(&st.stop, Pill { width: 2.3, px: 1472., hue: 0xbf3d78, from: 462., to: 1108., central: false }));
    }
    // Gasan and Sanseong carry pill boards, Bokjeong hangs its name on the columns.
    let plain = ["746", "820", "822"].contains(&&*st.stop.code);
    if among(&line.code, "5678") && !plain && (wings(&st.stop.code).is_some() || second_phase(&line.code, &st.stop.code)) {
        return Some(wing(&line.code, st));
    }
    if line.code == "K2" && ["208", "216", "221"].contains(&&*st.stop.code) {
        return Some(green_plaque(&st.stop));
    }
    if line.code == "K2" && (["203", "217"].contains(&&*st.stop.code) || WEB_LOOK && st.stop.code == "220") {
        return Some(line_board(&st.stop, st.stop.code == "220", false));
    }
    if line.code == "Kn" {
        return Some(line_board(&st.stop, false, true));
    }
    if line.code == "K3" || line.code == "K4" {
        return line_plaque(line, st);
    }
    Some(match (&*line.code, &*st.stop.code) {
        ("Ke", "A01" | "A02" | "A04") => airport_slate(line, &st.stop, false),
        ("Ke", "A042") => airport_slate(line, &st.stop, true),
        ("Ke", "A09") => cargo_terminal(&st.stop),
        ("Ke", "A03") => {
            Panel { edge: Some(0x565656), panels: Some((0.94, 4., 0x858181)), ..Panel::new(1.5, 2., 672., 896., airport_hongik) }
        }
        ("Kg", "D07") => Panel { edge: Some(0x939392), panels: Some((0.492, 4., 0xe4e3df)), ..Panel::new(4.1, 2.46, 1500., 900., gangnam) },
        ("Ko", "X106") => Panel { panels: Some((0.68, 4., 0xd3d0c9)), ..Panel::new(4.12, 1.03, 1920., 480., seoul) },
        ("Kd", "K245") => Panel {
            bands: vec![(1.617, 0.746, 0x68625c)],
            panels: Some((0.96, 4., 0xe6e3de)),
            ..Panel::new(3.84, 0.56, 1536., 224., |p, side, prev, next| korail_capsule(p, side, prev, next, None))
        },
        ("Kl", _) => ui_board(&st.stop),
        ("Kc" | "KcS", "K311" | "K312" | "K313" | "K314" | "K315") => return gyeongui(&st.stop),
        _ => return express_plaque(line, &st.stop).or_else(|| metro_capsule(&line.code, &st.stop, dir)),
    })
}
// Commons, Seoul-metro-548-Gangdong-station-sign-20180915-082516.
// A fixed platform sign shows *both* branches. The moving train and PSD
// still display the selected route's next stop, 549 or P549.
fn gangdong(p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
    let purple = hex(0x252252);
    p.set_fill_style(purple);
    p.fill_rect(0., 0., 640., 576.);
    p.set_fill_style(WHITE);
    p.fill_rect(12., 18., 616., 540.);
    pill(p, 90., 74., 108., 108., 54., purple);
    text(p, "548", 144., 128., 48., 87., WHITE, 600, false);
    text(p, "강  동", 371., 131., 104., 277., INK, 600, false);
    text(p, "Gangdong", 320., 240., 54., 407., INK, 600, false);
    text(p, "江东   カンドン", 320., 306., 40., 351., INK, 500, false);
    p.set_fill_style(INK);
    p.fill_rect(12., 359., 616., 3.);
    let east = if next.is_some_and(|s| s.code == "547") || prev.is_some_and(|s| s.code != "547") { -side } else { side };
    for (ko, en, sub, o) in [
        ("천호", "Cheonho", "千户   チョンホ", -194.),
        ("길동", "Gil-dong", "吉洞   キルトン", 98.),
        ("둔촌동", "Dunchon-dong", "遁村洞   トンチョンドン", 238.),
    ] {
        let x = 320. + east * o;
        let c = if next.is_some_and(|s| ko == s.name) { INK } else { hex(0x5a5960) };
        text(p, ko, x, 419., 46., 129., c, 600, false);
        text(p, en, x, 467., 26., 131., c, 600, false);
        text(p, sub, x, 503., 18., 124., c, 500, false);
    }
    if next.is_some() {
        arrow(p, 320. - east * 35., 455., side, 88., INK);
    }
}
// Turquoise sheet bent round the wide posts at Gongdeok, 20171103 and
// 20180516 경의중앙선 공덕역 역명판. The half of the next stop is in black.
fn gongdeok_column(stop: &Stop) -> Panel {
    let stop = stop.clone();
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        p.set_fill_style(hex(0x22aab4));
        p.fill_rect(0., 0., 400., 540.);
        p.set_fill_style(hex(0x4ac3c8));
        p.fill_rect(12., 14., 376., 512.);
        let number = |x: f64, y: f64, r: f64, s: &str, tone: Ink| {
            p.begin_path();
            p.arc(x, y, r, 0., js::PI * 2.);
            p.set_stroke_style(tone);
            p.set_line_width(2.5);
            p.stroke();
            text(p, s, x, y + 1., r * 0.8, r * 1.66, tone, 500, false);
        };
        number(200., 68., 45., &stop.code, INK);
        let letters: Vec<String> = stop.name.chars().map(String::from).collect();
        text(p, &letters.join("   "), 200., 165., 78., 250., INK, 600, false);
        text(p, &stop.en, 200., 224., 36., 250., INK, 500, false);
        text(p, reading(&stop.name), 200., 264., 28., 250., INK, 500, false);
        p.set_fill_style(INK);
        p.fill_rect(12., 304., 376., 3.);
        p.fill_rect(199., 304., 3., 222.);
        for (near, o, tone) in [(prev, -side, hex(0x56696c)), (next, side, INK)] {
            let Some(near) = near else { continue };
            let x = 200. + o * 96.;
            number(x, 346., 27., &near.code, tone);
            text(p, &near.name, x, 405., 40., 166., tone, 600, false);
            text(p, &near.en, x, 449., 24., 166., tone, 500, false);
            text(p, readings(&near.name).unwrap_or_default(), x, 484., 18., 166., tone, 500, false);
            if o == side {
                arrow(p, x + side * 62., 346., side, 38., INK);
            }
        }
    };
    Panel { bend: true, ..Panel::new(0.5, 0.675, 400., 540., paint) }
}

// 20260220 6호선 삼각지역 역명판 and Seoul-metro-729-Cheongdam-
// station-sign-20181123-105434. Keep Jayang's current name at 728.
fn round_column(stop: &Stop) -> Panel {
    let stop = stop.clone();
    // Itaewon has the same white board without a second name (130, 2076, 2441,
    // 3230, 33890).
    let second = stop.code == "628";
    let war = second || stop.code == "630";
    let hue = if war { INK } else { WHITE };
    Panel::new(0.5, 0.8, 400., 640., move |p, side, prev, next| {
        p.set_fill_style(if war { hex(0x252528) } else { hex(0x596525) });
        p.fill_rect(0., 0., 400., 640.);
        if war {
            p.set_fill_style(WHITE);
            p.fill_rect(5., 14., 390., 612.);
        }
        let number = |p: &Pen, x: f64, y: f64, r: f64, s: &str, tone: Ink| {
            p.begin_path();
            p.arc(x, y, r, 0., js::PI * 2.);
            if war {
                p.set_fill_style(tone);
                p.fill();
            } else {
                p.set_stroke_style(WHITE);
                p.set_line_width(r * 0.064);
                p.stroke();
            }
            text(p, s, x, y + 1., r * 0.86, r * 1.74, WHITE, 600, false);
        };
        number(p, 200., 95., 64., &stop.code, hex(0xbc7330));
        text(p, if war { &*stop.name } else { "청  담" }, 200., 226., 91., 301., hue, 600, false);
        if second {
            text(p, "(전쟁기념관)", 200., 301., 55., 331., hue, 600, false);
        }
        text(p, &stop.en, 200., if second { 364. } else if war { 318. } else { 315. }, 43., 309., hue, 500, false);
        if second {
            text(p, "(The War Memorial of Korea)", 200., 399., 22., 316., hue, 500, false);
        }
        text(
            p,
            if second { "三角地   サムガクチ" } else if war { readings(&stop.name).unwrap_or_default() } else { "清潭   チョンダム" },
            200.,
            if second { 437. } else if war { 372. } else { 377. },
            29.,
            313.,
            hue,
            500,
            false,
        );
        let y = if war { 478. } else { 426. };
        p.set_stroke_style(hue);
        p.set_line_width(2.7);
        p.begin_path();
        if war {
            p.set_line_dash(&[5., 4.]);
        }
        p.move_to(7., y);
        p.line_to(393., y);
        p.stroke();
        p.set_line_dash(&[]);
        if war {
            pill(p, 187., y - 13., 26., 26., 13., hue);
            pill(p, 190., y - 10., 20., 20., 10., WHITE);
        } else {
            p.set_fill_style(WHITE);
            p.fill_rect(199., y, 2., 214.);
        }
        if next.is_some() {
            arrow(p, 200. + side * 171., if war { y } else { y + 41. }, side, 34., hue);
        }
        for (station, o) in [(prev, -side), (next, side)] {
            let Some(station) = station else {
                continue;
            };
            let x = 200. + o * 101.;
            let c = if war && same(station, prev) { hex(0x6a6568) } else { hue };
            number(p, x, if war { 478. } else { 472. }, if war { 23. } else { 31. }, &station.code, c);
            text(p, &station.name, x, if war { 536. } else { 548. }, 35., 175., c, 600, false);
            text(p, &station.en, x, 582., 21., 173., c, 500, false);
            text(p, readings(&station.name).unwrap_or_default(), x, 609., 15., 174., c, 500, false);
        }
    })
}
// Seoul-metro-219-Samseong-station-sign-20180916-082816.jpg
fn samseong(p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
    p.set_fill_style(WHITE);
    p.fill_rect(0., 0., 400., 600.);
    pill(p, 138., 40., 124., 124., 62., hex(0x087639));
    text(p, "219", 200., 103., 61., 111., WHITE, 600, false);
    text(p, "삼  성", 200., 220., 79., 225., INK, 600, false);
    text(p, "(무역센터)", 200., 288., 46., 273., INK, 600, false);
    text(p, "Samseong", 200., 345., 38., 296., INK, 600, false);
    text(p, "(World Trade Center Seoul)", 200., 377., 22., 311., INK, 600, false);
    text(p, "三成   サムソン", 200., 415., 29., 211., INK, 600, false);
    p.set_stroke_style(INK);
    p.set_line_width(2.4);
    p.set_line_dash(&[4., 3.]);
    p.begin_path();
    p.move_to(25., 457.);
    p.line_to(375., 457.);
    p.stroke();
    p.set_line_dash(&[]);
    pill(p, 190., 447., 20., 20., 10., INK);
    pill(p, 193., 450., 14., 14., 7., WHITE);
    for (stop, o) in [(prev, -side), (next, side)] {
        let Some(stop) = stop else {
            continue;
        };
        let x = 200. + o * 98.;
        pill(p, x - 5., 452., 10., 10., 5., INK);
        text(p, &stop.name, x, 500., 36., 154., INK, 600, false);
        text(p, &stop.en, x, 539., 21., 170., INK, 600, false);
        text(p, reading(&stop.name), x, 565., 15., 176., INK, 600, false);
    }
    if next.is_some() {
        arrow(p, 200. + side * 162., 457., side, 34., INK);
    }
}
fn numbered(p: &Pen, x: f64, y: f64, r: f64, size: f64, code: &str, color: Ink) {
    p.begin_path();
    p.arc(x, y, r, 0., js::PI * 2.);
    p.set_stroke_style(color);
    p.set_line_width(r * 0.06);
    p.stroke();
    text(p, code, x, y + 1., r * size, r * 1.74, color, 600, false);
}
fn hanja(name: &str) -> &'static str {
    readings(name).and_then(|t| t.split("   ").next()).unwrap_or_default()
}
// Photograph 344, June 2026: a white sheet inside a thin green line, which
// replaced the green one of 2019. A line with a dot joins the neighbours.
fn onsu(p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
    let green = hex(0x5f7a24);
    for (color, x, y, w, h) in [(hex(0xd9dbdd), 0., 0., 480., 656.), (green, 26., 26., 428., 604.), (hex(0xf1f2f3), 37., 37., 406., 582.)] {
        p.set_fill_style(color);
        p.fill_rect(x, y, w, h);
    }
    let disc = |x: f64, y: f64, r: f64| {
        p.begin_path();
        p.arc(x, y, r, 0., js::PI * 2.);
        p.fill();
    };
    p.set_fill_style(green);
    disc(108., 142., 37.);
    text(p, "750", 108., 144., 33., 62., WHITE, 600, false);
    text(p, "온 수", 232., 142., 80., 164., INK, 600, false);
    text(p, "(성공회대입구)", 374., 152., 23., 122., INK, 600, false);
    text(p, "Onsu (Sungkonghoe Univ.)", 240., 214., 27., 330., INK, 500, false);
    text(p, "溫水   オンス", 240., 256., 25., 300., INK, 500, false);
    p.set_fill_style(INK);
    p.fill_rect(80., 352., 320., 3.);
    disc(240., 353., 8.);
    for (stop, o) in [(prev, -side), (next, side)] {
        let Some(stop) = stop else { continue };
        let x = 240. + o * 98.;
        text(p, &stop.name, x, 428., 40., 170., INK, 600, false);
        text(p, &stop.en, x, 474., 23., 170., INK, 500, false);
        text(p, readings(&stop.name).unwrap_or_default(), x, 508., 19., 170., INK, 500, false);
    }
    if next.is_some() {
        arrow(p, 240. + side * 166., 353., side, 34., INK);
    }
}
/// White sheet in an olive edge on the round columns of Bucheon Stadium (2951, 33190) and
/// Bupyeong-gu Office (5539, 6650). `extra` is the second name of the station.
fn white_sheet(stop: &Stop, extra: [&'static str; 2]) -> Panel {
    let stop = stop.clone();
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        let (olive, grey) = (hex(0x6f7f22), hex(0x77797b));
        for (color, inset) in [(hex(0x5b4a45), 0.), (olive, 13.), (hex(0xf3f3f1), 24.)] {
            p.set_fill_style(color);
            p.fill_rect(inset, inset, 760. - 2. * inset, 440. - 2. * inset);
        }
        let disc = |x: f64, y: f64, r: f64, c: Ink| {
            p.set_fill_style(c);
            p.begin_path();
            p.arc(x, y, r, 0., js::PI * 2.);
            p.fill();
        };
        disc(94., 100., 42., olive);
        text(p, &stop.code, 94., 102., 36., 70., WHITE, 600, false);
        text(p, &stop.name, 322., 100., 66., 350., INK, 600, false);
        text(p, &format!("({})", extra[0]), 612., 104., 38., 210., INK, 600, false);
        text(p, &format!("{} ({})", stop.en, extra[1]), 400., 168., 31., 620., INK, 500, false);
        text(p, readings(&stop.name).unwrap_or_default(), 400., 212., 29., 560., INK, 500, false);
        p.set_fill_style(grey);
        for i in 0..58 {
            p.fill_rect(80. + f64::from(i) * 10.4, 268., 5., 8.);
        }
        disc(380., 272., 17., grey);
        disc(380., 272., 10., WHITE);
        arrow(p, 380. + side * 312., 272., side, 40., INK);
        for (near, o) in [(prev, -side), (next, side)] {
            let Some(near) = near else { continue };
            let (x, c) = (380. + o * 206., if o == side { INK } else { grey });
            disc(x, 272., 9., grey);
            text(p, &near.name, x, 324., 40., 230., c, 600, false);
            text(p, &near.en, x, 362., 24., 230., c, 500, false);
            text(p, readings(&near.name).unwrap_or_default(), x, 392., 19., 230., c, 500, false);
        }
    };
    Panel { bend: true, ..Panel::new(0.95, 0.55, 760., 440., paint) }
}
// Upright board on the white pillars between the windows of Namwirye, from
// photograph 6320. A dotted line joins the two neighbours under the name.
fn namwirye(p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
    let (red, grey, sheet) = (hex(0xb51f47), hex(0x8d8f93), hex(0xf3f3f4));
    let ring = |x: f64, y: f64, r: f64| {
        p.begin_path();
        p.arc(x, y, r, 0., js::PI * 2.);
        p.fill();
    };
    p.set_fill_style(red);
    p.fill_rect(0., 0., 400., 704.);
    p.set_fill_style(sheet);
    p.fill_rect(22., 22., 356., 660.);
    p.set_fill_style(red);
    ring(200., 128., 65.);
    text(p, "821", 200., 131., 58., 108., WHITE, 600, false);
    text(p, "남 위 례", 200., 274., 84., 282., INK, 600, false);
    text(p, "Namwirye", 200., 348., 40., 250., INK, 500, false);
    text(p, "南慰礼   ナムィレ", 200., 396., 30., 250., INK, 500, false);
    p.set_stroke_style(grey);
    p.set_line_width(4.);
    p.set_line_dash(&[4., 7.]);
    p.begin_path();
    p.move_to(72., 468.);
    p.line_to(328., 468.);
    p.stroke();
    p.set_line_dash(&[]);
    p.set_fill_style(sheet);
    p.set_stroke_style(INK);
    ring(200., 468., 9.);
    p.stroke();
    for (stop, o) in [(prev, -side), (next, side)] {
        let Some(stop) = stop else { continue };
        let x = 200. + o * 80.;
        let c = if same(stop, next) { INK } else { grey };
        p.set_fill_style(c);
        ring(x, 468., 20.);
        text(p, &stop.code, x, 469., 18., 34., WHITE, 600, false);
        let spaced = stop.name.chars().map(String::from).collect::<Vec<_>>().join(" ");
        text(p, &spaced, x, 546., 42., 140., c, 600, false);
        text(p, &stop.en, x, 590., 21., 140., c, 500, false);
        text(p, hanja(&stop.name), x, 620., 18., 130., c, 500, false);
    }
    if next.is_some() {
        arrow(p, 200. + side * 138., 468., side, 34., INK);
    }
}
// Commons, Q69027_Gwangmyeongsageori_A01. The island towards Jangam.
fn gwangmyeong(p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
    p.set_fill_style(hex(0x1c1e1c));
    p.fill_rect(0., 0., 480., 800.);
    p.set_fill_style(hex(0x55812f));
    p.fill_rect(14., 14., 452., 772.);
    numbered(p, 240., 142., 72., 0.95, "748", WHITE);
    text(p, "광명사거리", 240., 278., 88., 400., WHITE, 600, false);
    text(p, "Gwangmyeongsageori", 240., 347., 42., 410., WHITE, 500, false);
    text(p, "光明사거리", 240., 402., 46., 300., WHITE, 500, false);
    p.set_fill_style(hex(0x1c1e1c));
    p.fill_rect(14., 455., 452., 3.);
    p.fill_rect(239., 455., 3., 331.);
    for (stop, o) in [(prev, -side), (next, side)] {
        let Some(stop) = stop else { continue };
        let x = 240. + o * 115.;
        let c = if same(stop, next) { WHITE } else { hex(0xa9cf7c) };
        numbered(p, x, 532., 42., 0.95, &stop.code, c);
        text(p, &stop.name, x, 632., 52., 200., c, 600, false);
        text(p, &stop.en, x, 690., 33., 200., c, 500, false);
        text(p, hanja(&stop.name), x, 740., 28., 200., c, 500, false);
    }
    if next.is_some() {
        arrow(p, 240. + side * 190., 532., side, 40., WHITE);
    }
}
// Commons, 까치울역·춘의역 승강장 2012 and 부천종합운동장역 역명판. Lit sheets
// lie across the columns west of Onsu.
fn bucheon(stop: &Stop) -> Panel {
    let stop = stop.clone();
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        let label = |s: &str, x: f64, y: f64, size: f64, w: f64, color: Ink, weight: u16| {
            p.set_fill_style(color);
            p.set_font(Font::new(station_font(false, s), weight, size));
            p.set_text_align(Align::Right);
            p.set_text_baseline(Baseline::Middle);
            p.fill_text(s, x, y, w);
        };
        p.set_fill_style(hex(0x55584a));
        p.fill_rect(0., 0., 720., 480.);
        let mut glow = Gradient::linear(0., 18., 0., 462.);
        for (t, c) in [(0., 0x6fa42a), (0.45, 0x4f8a35), (1., 0x7bb02b)] {
            glow.add_color_stop(t, hex(c));
        }
        p.set_fill_style(glow);
        p.fill_rect(18., 18., 684., 444.);
        let (edge, size) = if js::length(&stop.name) > 4 { (470., 74.) } else { (430., 82.) };
        label(&stop.name, edge, 138., size, 430., WHITE, 600);
        label(&stop.en, edge, 200., 31., 400., WHITE, 500);
        label(hanja(&stop.name), edge, 239., 28., 400., WHITE, 500);
        text(p, &stop.code, edge + 38., 104., 28., 64., WHITE, 500, false);
        if next.is_some() {
            p.set_fill_style(hex(0xe7c33c));
            p.begin_path();
            let x = edge + 46.;
            p.move_to(x - side * 12., 132.);
            p.line_to(x + side * 12., 146.);
            p.line_to(x - side * 12., 160.);
            p.fill();
        }
        for (other, o) in [(prev, -side), (next, side)] {
            let Some(other) = other else { continue };
            let x = if o > 0. { 672. } else { 316. };
            let c = if same(other, next) { WHITE } else { hex(0xa9bf94) };
            label(&other.name, x, 356., 44., 270., c, 600);
            label(&other.en, x, 396., 23., 270., c, 500);
            label(hanja(&other.name), x, 425., 21., 270., c, 500);
        }
    };
    Panel { bend: true, ..Panel::new(0.76, 0.51, 720., 480., paint) }
}

pub fn column_plaque(line: &Line, st: &Platform) -> Option<Panel> {
    if line.code == "Ka" && st.stop.code == "I111" {
        let stop = st.stop.clone();
        return Some(Panel::new(0.5, 1., 400., 800., move |p, wall, prev, next| incheon_green(p, &stop, wall, prev, next)));
    }
    if line.code == "K8" && st.stop.code == "821" {
        return Some(Panel::new(0.5, 0.88, 400., 704., namwirye));
    }
    if butterfly_stop(line, st) {
        return Some(jichuk_boards::capsule(&st.stop));
    }
    if line.code == "Kh" {
        return post_strip(&st.stop);
    }
    if st.outside {
        return None;
    }
    if line.code == "Kd" {
        return island_plate(&st.stop);
    }
    if line.code == "K2" && st.stop.code == "219" {
        return Some(Panel::new(0.46, 0.69, 400., 600., samseong));
    }
    if line.code.starts_with("K5") && st.stop.code == "548" {
        return Some(Panel::new(0.54, 0.486, 640., 576., gangdong));
    }
    if (line.code == "K6" && (st.stop.code == "628" || !WEB_LOOK && st.stop.code == "630")) || (line.code == "K7" && st.stop.code == "729") {
        return Some(Panel { bend: line.code == "K6", ..round_column(&st.stop) });
    }
    // The text of the wall, printed round the column (6963, 6930, 6929).
    if !WEB_LOOK && line.code == "Kn" && matches!(&*st.stop.code, "S405" | "S408") {
        let board = line_board(&st.stop, false, true);
        return Some(Panel { bend: true, edge: None, width: 0.9, height: 0.52, ..board });
    }
    if line.code == "K7" {
        match &*st.stop.code {
            // On the island towards Jangam (2267, 3836).
            "748" if (WEB_LOOK && st.side > 0.) || (!WEB_LOOK && st.siding.as_deref() == Some("behind")) => return Some(Panel { bend: true, ..Panel::new(0.6, 1., 480., 800., gwangmyeong) }),
            "750" => return Some(Panel { bend: true, ..Panel::new(0.76, 1.04, 480., 656., onsu) }),
            "752" if !WEB_LOOK => return Some(white_sheet(&st.stop, ["부천우리병원", "Bucheon Woori Hospital"])),
            "759" if !WEB_LOOK => return Some(white_sheet(&st.stop, ["세림병원", "Serim General Hospital"])),
            "751" | "752" | "753" => return Some(bucheon(&st.stop)),
            _ => {}
        }
    }
    if line.code == "Kc" && st.stop.code == "K312" {
        return Some(gongdeok_column(&st.stop));
    }
    metro_pillar(line, st).or_else(|| column_sheet(line, st))
}
// Fixed concourse diagram. The two services and connections follow the
// public AREX chart, https://www.airportrailroad.com/train/normal/introduce.
// The orange line is passenger information, independent of player services.
/// A name which a preset may change is empty here: only the Gimpo line has one.
fn airport_links(code: &str) -> Option<&'static [(&'static str, Ink)]> {
    Some(match code {
        "A01" => const { &[("1호선", hex(0x164592)), ("4호선", hex(0x2ca7cb)), ("GTX-A", hex(0x892c66)), ("경의선", hex(0x6cbba8))] },
        "A02" => const { &[("5호선", hex(0x8260a4)), ("6호선", hex(0xb77233)), ("경의중앙선", hex(0x6cbba8))] },
        "A03" => const { &[("2호선", hex(0x148850)), ("경의중앙선", hex(0x6cbba8))] },
        "A04" => const { &[("6호선", hex(0xb77233)), ("경의중앙선", hex(0x6cbba8))] },
        "A042" => const { &[("9호선", hex(0xb69c58))] },
        "A05" => {
            const {
                &[("5호선", hex(0x8260a4)), ("9호선", hex(0xb69c58)), ("", hex(0xaa921d)), ("서해선", hex(0x89af43))]
            }
        }
        "A06" => const { &[("인천1호선", hex(0x73a8ca))] },
        "A07" => const { &[("인천2호선", hex(0xe18a21))] },
        _ => return None,
    })
}
fn stacked_names(code: &str) -> Option<&'static [&'static str]> {
    Some(match code {
        "A04" => &["디지털", "미디어", "시티"],
        "A071" => &["청라", "국제도시"],
        "A09" => &["공항", "화물청사"],
        "A10" => &["인천공항", "1터미널"],
        "A11" => &["인천공항", "2터미널"],
        _ => return None,
    })
}
pub fn airport_diagram(p: &Pen, stops: &[Stop], current: &str) {
    let blue = hex(0x057db9);
    let orange = hex(0xed8819);
    p.set_fill_style(WHITE);
    p.fill_rect(0., 0., 2048., 512.);
    text(p, "공항철도", 114., 44., 34., 158., INK, 600, false);
    text(p, "Airport Railroad", 323., 45., 23., 219., INK, 500, false);
    for (i, (local, en, col)) in [("일반열차", "All-stop", blue), ("직통열차", "Express", orange)].into_iter().enumerate() {
        let i = i as f64;
        let y = 234. + i * 53.;
        p.set_fill_style(col);
        p.fill_rect(145., y - 6., 1817., 12.);
        pill(p, 16., y - 24., 142., 48., 9., col);
        text(p, local, 87., y - 7., 23., 123., WHITE, 600, false);
        text(p, en, 87., y + 12., 14., 124., WHITE, 500, false);
    }
    for (i, Stop { code, name, .. }) in stops.iter().enumerate() {
        let i = i as f64;
        let code = code.as_str();
        let x = 219. + i * 1743. / (stops.len() as f64 - 1.);
        let own = [name.as_str()];
        let rows = stacked_names(code).unwrap_or(&own);
        let hot = code == current;
        let station_color = if hot { hex(0xbb301c) } else { INK };
        for (j, s) in rows.iter().enumerate() {
            let j = j as f64;
            text(p, s, x, 176. - (rows.len() as f64 - 1. - j) * 38., 34., 124., station_color, 600, false);
        }
        if code == "A05" || code == "A10" || code == "A11" {
            let y = 176. - rows.len() as f64 * 38. - 9.;
            pill(p, x - 56., y - 19., 112., 38., 6., INK);
            p.save();
            p.translate(x - 32., y);
            p.set_fill_style(WHITE);
            p.fill_path(&Outline::svg("M-2 -4V-14H2V-4L15 4V7L2 4V10L6 14H-6L-2 10V4L-15 7V4Z"));
            p.restore();
            text(p, if code == "A05" { "GMP" } else { "ICN" }, x + 17., y, 23., 66., WHITE, 600, false);
        } else if code == "A01" {
            p.set_stroke_style(INK);
            p.set_line_width(2.);
            p.stroke_rect(x - 37., 88., 74., 49.);
            text(p, "KTX", x, 113., 25., 64., hex(0x23417d), 600, false);
        }
        let express = code == "A01" || code == "A10" || code == "A11";
        if express || airport_links(code).is_some() {
            let h = if express { 91. } else { 38. };
            pill(p, x - 19., 215., 38., h, 19., station_color);
            pill(p, x - 13., 221., 26., h - 12., 13., WHITE);
        } else {
            pill(p, x - 7., 227., 14., 14., 7., WHITE);
        }
        if hot {
            p.set_fill_style(station_color);
            p.fill_rect(x - 25., 198., 50., 5.);
        }
        for (j, &(label, col)) in airport_links(code).unwrap_or_default().iter().enumerate() {
            let j = j as f64;
            let y = 341. + j * 39.;
            pill(p, x - 51., y - 9., 18., 18., 9., col);
            let label = if label.is_empty() { operators::ko(Operator::Gimpo) } else { label };
            text(p, label, x + 22., y, 19., 96., INK, 500, false);
        }
    }
    p.set_stroke_style(hex(0x79858e));
    p.set_line_width(2.);
    p.stroke_rect(1239., 341., 759., 121.);
    text(p, "직통열차는 서울역에서 인천공항까지 중간 정차역이 없습니다.", 1618., 380., 23., 692., INK, 600, false);
    text(p, "직통열차 이용 시 별도 승차권이 필요합니다.", 1618., 424., 27., 668., hex(0xae311e), 600, false);
}
