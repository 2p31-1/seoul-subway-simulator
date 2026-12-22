//! Station plaques, column signs and the airport railroad diagram
//! (src/scene/station-plaques.ts).
use super::korean_signs::{airport_mark, among, same, station_font};
use super::platform_finish::second_phase;
use super::stations::line2_signs::elevated_plaque;
use super::stations::line_plaques::line_plaque;
use super::sign_readings::{reading, readings};
use crate::canvas::{css, hex, Align, Baseline, Cap, Font, Gradient, Ink, Join, Outline, Pen};
use crate::course::Platform;
use crate::js;
use crate::lines::{Line, Stop};

pub type Paint = Box<dyn Fn(&Pen, f64, Option<&Stop>, Option<&Stop>) + Send + Sync>;
pub struct Panel {
    pub width: f64,
    pub height: f64,
    pub px: f64,
    pub py: f64,
    pub edge: Option<u32>,
    /// Height, width and colour.
    pub bands: Vec<(f64, f64, u32)>,
    pub enamel: bool,
    /// Height, panels per bay and colour.
    pub panels: Option<(f64, f64, u32)>,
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
        Self { width, height, px, py, edge: None, bands: Vec::new(), enamel: false, panels: None, paint: Box::new(paint) }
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
// of the floor-standing panel. Only the middle arrow changes direction.
fn bupyeong(p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
    let mut g = Gradient::linear(0., 0., 0., 1024.);
    g.add_color_stop(0., hex(0x272d39));
    g.add_color_stop(0.42, hex(0x515764));
    g.add_color_stop(1., hex(0x363c49));
    p.set_fill_style(g);
    p.fill_rect(0., 0., 512., 1024.);
    p.set_fill_style(hex(0x71a5d6));
    p.fill_rect(0., 0., 512., 35.);
    p.fill_rect(0., 454., 512., 14.);
    text(p, "I120", 256., 118., 37., 80., hex(0xcedff4), 600, false);
    text(p, "부평", 256., 208., 82., 214., WHITE, 600, false);
    text(p, "(부평힘찬병원)", 256., 302., 36., 299., WHITE, 500, false);
    text(p, "Bupyeong", 256., 350., 34., 244., WHITE, 500, false);
    text(p, reading("부평"), 256., 392., 21., 227., WHITE, 500, false);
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
fn korail_capsule(p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>, hongik: bool) {
    let tone = if hongik { hex(0x31b9ae) } else { hex(0xeaa623) };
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
        } else if hongik {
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
    text(p, if hongik { "K314" } else { "K245" }, 447., 115., 64., 116., WHITE, 500, true);
    text(p, if hongik { "홍대입구" } else { "수    원" }, 739., 110., 102., if hongik { 363. } else { 274. }, INK, 700, true);
    text(
        p,
        if hongik { "Hongik Univ." } else { "Suwon" },
        if hongik { 1030. } else { 1010. },
        83.,
        42.,
        if hongik { 206. } else { 157. },
        INK,
        600,
        true,
    );
    text(p, if hongik { "弘大入口" } else { "水  原" }, 987., 143., 36., if hongik { 146. } else { 102. }, INK, 500, true);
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
        "618" => (0xb06816, 0x167fbc, Some("数码媒体城")),
        // 20240810 암사역 역명판
        "810" => (0xba4174, 0xba4174, None),
        // 20240810 8호선 천호역 역명판
        "811" => (0xba4174, 0x4a367c, None),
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
    const OLIVE: u32 = JANGAM_STRIP;
    const LATE: u32 = 0x707a35;
    const ROSE: u32 = 0xc64573;
    let wing = |hue: u32, old: bool| WallWing { hue, strip: hue, panels: None, old, swept: false };
    let slab = |hue: u32, shade: u32| WallWing { panels: Some((1.2, 4., shade)), ..wing(hue, hue == OLIVE) };
    let island = |shade: u32| WallWing { swept: true, ..slab(OLIVE, shade) };
    let mut found = match code.parse::<u32>().ok()? {
        709 => WallWing { swept: true, ..wing(OLIVE, true) },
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
        "744" => found.strip = 0x2f9e74,
        _ => {}
    }
    Some(found)
}
// Every stop opened with the second phase carries the same sign. Boards on
// tiled side walls end square. The tunnel wall opposite an island and the
// Eungam loop have wings swept back on both edges.
fn wing(route: &str, st: &Platform) -> Panel {
    let stop = &st.stop;
    let known = wings(&stop.code);
    let wall = wall_wing(&stop.code);
    let (line, strip, cn) = wall.as_ref().map(|w| (w.hue, w.strip, None)).or(known).unwrap_or_else(|| {
        let tone = match &route[..2] {
            "K5" => 0x4e4585,
            "K6" => 0xb06f2c,
            "K7" => 0x5d6c36,
            _ => 0xb8426b,
        };
        (tone, tone, None)
    });
    let old = wall.as_ref().map_or(stop.code == "614" || stop.code == "618", |w| w.old);
    let swept = if let Some(wall) = &wall {
        wall.swept
    } else if known.is_some() {
        stop.code == "614"
    } else {
        st.layout.as_deref() == Some("island") || ["611", "613", "614", "615", "618"].contains(&&*stop.code)
    };
    // Extend the enamel strip to the adjoining wall. The vertical centre
    // of the printed strip is 39 px above the plaque's mounting centre.
    let mut bands = vec![(2.60, 0.338, line)];
    if stop.code == "618" {
        bands.extend([(2.878, 0.102, 0x167fbc), (2.81, 0.033, 0x064dca)]);
    } else if strip != line {
        bands.push((2.86, 0.138, strip));
    }
    let panels = if let Some(wall) = &wall {
        wall.panels
    } else if known.is_none() || stop.code == "523" || stop.code == "810" {
        None
    } else if stop.code == "526" {
        Some((0.55, 6., 0xe4dfd8))
    } else {
        Some((0.69, 5., 0xe6e5df))
    };
    let stop = stop.clone();
    Panel {
        bands,
        panels,
        enamel: true,
        ..Panel::new(4.32, 2.07, 1536., 736., move |p, side, prev, next| {
            if strip != line {
                p.set_fill_style(hex(strip));
                p.fill_rect(0., 212., 1536., 49.);
                if stop.code == "618" {
                    p.set_fill_style(hex(0x064dca));
                    p.fill_rect(0., 242., 1536., 12.);
                }
            }
            p.save();
            p.translate(768., 329.);
            p.scale(-side, 1.);
            let top = if swept { "M-184 -65L70 -326H486L232 -65Z" } else { "M-184 -65L42 -326H200V-65Z" };
            let bottom = if swept { "M-184 65L130 405H543L232 65Z" } else { "M-184 65L88 405H200V65Z" };
            let blades = Outline::svg(&format!("{} {}", top, bottom));
            p.set_fill_style(hex(line));
            p.fill_path(&blades);
            p.clip_path(&blades);
            p.set_fill_style(hex(0xf2f2eb));
            for i in (0..8).map(f64::from) {
                p.fill_rect(-200., -325. + i * 20., 768., 15. - i * 1.9);
                p.fill_rect(-200., 388. - i * 20., 768., 15. - i * 1.9);
            }
            p.restore();
            p.set_fill_style(hex(line));
            p.fill_rect(0., 269., 1536., 120.);
            pill(p, 710., 146., 116., 116., 58., WHITE);
            text(p, &stop.code, 768., 206., 53., 107., hex(line), 600, false);
            let cheonho = stop.code == "811";
            text(
                p,
                &stop.name,
                if cheonho { 682. } else { 769. },
                329.,
                if old { 86. } else { 75. },
                if cheonho { 172. } else { 456. },
                WHITE,
                600,
                false,
            );
            if cheonho {
                text(p, "(풍납토성)", 886., 340., 44., 191., WHITE, 600, false);
            }
            let cx = 768. - side * 48.;
            text(p, &format!("{}{}", stop.en, if cheonho { " (Pungnaptoseong)" } else { "" }), cx, 437., 44., 286., WHITE, 500, false);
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
                if old {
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
// 20240810 8호선 별내역 역명판. The terminal backlit diagram has a
// single neighbour and an empty, dotted approach from the other side.
fn byeollae(p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
    let rose = hex(0xad1858);
    p.set_fill_style(rose);
    p.fill_rect(0., 0., 960., 480.);
    p.set_fill_style(WHITE);
    p.fill_rect(27., 27., 906., 426.);
    pill(p, 290., 54., 96., 96., 48., rose);
    text(p, "804", 338., 103., 40., 81., WHITE, 600, false);
    text(p, "별내", 480., 101., 89., 205., INK, 600, false);
    text(p, "Byeollae", 480., 171., 41., 266., INK, 600, false);
    text(p, "别内   ピョルネ", 480., 224., 32., 316., INK, 500, false);
    p.set_stroke_style(hex(0x59555c));
    p.set_line_width(7.);
    p.set_line_dash(&[7., 6.]);
    p.begin_path();
    p.move_to(68., 289.);
    p.line_to(893., 289.);
    p.stroke();
    p.set_line_dash(&[]);
    pill(p, 452., 261., 56., 56., 28., hex(0x59555c));
    pill(p, 459., 268., 42., 42., 21., WHITE);
    for o in [-1., 1.] {
        pill(p, 464. + o * 236., 273., 32., 32., 16., hex(0x848188));
    }
    arrow(p, 480. + side * 381., 289., side, 76., hex(0x59555c));
    let station = next.or(prev);
    let Some(station) = station else {
        return;
    };
    let x = 480. + (if next.is_some() { side } else { -side }) * 236.;
    text(p, &station.name, x, 348., 41., 172., INK, 600, false);
    text(p, &station.en, x, 387., 24., 186., INK, 600, false);
    text(p, reading(&station.name), x, 420., 20., 185., INK, 600, false);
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
// Line 2, Commons: Wangsimni (20180916-080526), Jamsil
// (20180914-141438), Yeoksam (20250705). The first two are short
// plaques. Yeoksam has the adjoining stations in the continuous band.
fn green_plaque(stop: &Stop) -> Panel {
    let stop = stop.clone();
    let yeoksam = stop.code == "221";
    let wangsimni = stop.code == "208";
    let tone = hex(0x126a3b);
    let w = if yeoksam { 2048. } else { 1024. };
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
    let bands = if stop.code == "216" { vec![] } else { vec![(2.49, if yeoksam { 0.18 } else { 0.22 }, 0x126a3b)] };
    Panel {
        bands,
        enamel: true,
        ..Panel::new(if yeoksam { 4.16 } else { 2.76 }, if yeoksam { 0.52 } else { 0.69 }, w, 256., move |p, side, prev, next| {
            if yeoksam {
                p.set_fill_style(tone);
                p.fill_rect(0., 84., w, 88.);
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
// 217 잠실새내 and 220 선릉 hang plain green frames on the panel walls, the
// second one upright. No strip runs behind them.
fn green_frame(stop: &Stop, tall: bool) -> Panel {
    let stop = stop.clone();
    let (w, h) = if tall { (736., 1008.) } else { (1024., 592.) };
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        let c = w / 2.;
        let tone = hex(0x3a8f35);
        let grey = hex(0x9da0a2);
        p.set_fill_style(hex(0xf0f1f1));
        p.fill_rect(0., 0., w, h);
        p.set_stroke_style(tone);
        p.set_line_width(34.);
        p.stroke_rect(17., 17., w - 34., h - 34.);
        let (x, y, r) = if tall { (c, 190., 76.) } else { (262., 140., 56.) };
        pill(p, x - r, y - r, r * 2., r * 2., r, tone);
        text(p, &stop.code, x, y + 3., r * 0.95, r * 1.6, WHITE, 600, false);
        // Name, English and other readings: height, size and width.
        let (x, rows) = if tall {
            (c, [(355., 150., w - 120.), (478., 62., w - 160.), (552., 42., w - 160.)])
        } else {
            (612., [(142., 120., 560.), (232., 48., w - 160.), (288., 34., w - 160.)])
        };
        for ((name, weight), (y, size, width)) in [(&*stop.name, 600), (&*stop.en, 600), (reading(&stop.name), 500)].into_iter().zip(rows) {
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
    Panel { edge: Some(0x2c7a34), ..Panel::new(w / 768., h / 768., w, h, paint) }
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
// Lines 1 and 2 share a round-ended plaque on a band in the line colour.
// Mullae photographs are linked in docs/seoul-underground-platforms.md.
// `line_plaque` draws the plaques of the lines 3 and 4.
fn metro_capsule(route: &str, stop: &Stop) -> Option<Panel> {
    let number = stop.code.split('-').next().and_then(|n| n.parse::<u32>().ok());
    let color = match route.get(..2)? {
        "K1" if number.is_some_and(|n| n > 124 && n < 132) => 0x2b4a8f,
        "K2" if &*stop.code != "222" => 0x12763f,
        _ => return None,
    };
    let stop = stop.clone();
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        let tone = hex(color);
        p.set_fill_style(tone);
        p.fill_rect(0., 84., 2048., 88.);
        for (station, o) in [(prev, -side), (next, side)] {
            let Some(station) = station else { continue };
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
        p.save();
        p.translate(512., 0.);
        pill(p, 0., 0., 1024., 256., 128., tone);
        pill(p, 23., 22., 978., 212., 106., hex(0xefefef));
        pill(p, 54., 60., 136., 136., 68., tone);
        text(p, &stop.code, 122., 128., 62., 117., WHITE, 600, false);
        let name = if js::length(&stop.name) < 4 { spread(&stop.name, "  ") } else { stop.name.to_string() };
        text(p, &name, 580., 92., 96., 600., INK, 600, false);
        text(p, &stop.en, 580., 164., 42., 600., INK, 600, false);
        text(p, reading(&stop.name), 580., 207., 29., 560., INK, 500, false);
        p.restore();
    };
    Some(Panel { bands: vec![(2.49, 0.18, color)], enamel: true, ..Panel::new(4.16, 0.52, 2048., 256., paint) })
}
pub fn station_plaque(line: &Line, st: &Platform) -> Option<Panel> {
    if line.code == "K7" && st.stop.code == "710" {
        return Some(Panel::new(1.34, 1.12, 960., 800., dobongsan));
    }
    if line.code == "K7" && st.stop.code == "709" {
        return Some(wing(&line.code, st));
    }
    if st.outside {
        let stop = st.stop.clone();
        if ["K2", "K2S"].contains(&&*line.code) {
            return elevated_plaque(&stop);
        }
        return (line.code == "Kb").then(|| Panel {
            edge: Some(0x34363a),
            ..Panel::new(1.74, 0.98, 1044., 588., move |p, side, prev, next| incheon_orange(p, &stop, side, prev, next))
        });
    }
    if line.code == "K7" && st.stop.code == "746" {
        return Some(pill_board(&st.stop, Pill { width: 3.6, px: 1880., hue: 0x7b8420, from: 480., to: 1392., central: true }));
    }
    if line.code == "K8" && st.stop.code == "822" {
        return Some(pill_board(&st.stop, Pill { width: 2.3, px: 1472., hue: 0xbf3d78, from: 462., to: 1108., central: false }));
    }
    // Gasan and Sanseong carry pill boards, Bokjeong hangs its name on the columns.
    let plain = ["746", "820", "822"].contains(&&*st.stop.code);
    if among(&line.code, "5678") && !plain && (wings(&st.stop.code).is_some() || wall_wing(&st.stop.code).is_some() || second_phase(&line.code, &st.stop.code)) {
        return Some(wing(&line.code, st));
    }
    if line.code == "K2" && ["208", "216", "221"].contains(&&*st.stop.code) {
        return Some(green_plaque(&st.stop));
    }
    if line.code == "K2" && ["217", "220"].contains(&&*st.stop.code) {
        return Some(green_frame(&st.stop, st.stop.code == "220"));
    }
    if line.code == "K3" || line.code == "K4" {
        return line_plaque(line, st);
    }
    Some(match (&*line.code, &*st.stop.code) {
        ("K8", "804") => Panel { edge: Some(0x27252c), panels: Some((0.69, 4., 0xd7d5d1)), ..Panel::new(2.34, 1.17, 960., 480., byeollae) },
        ("Ke", "A03") => {
            Panel { edge: Some(0x565656), panels: Some((0.94, 4., 0x858181)), ..Panel::new(1.5, 2., 672., 896., airport_hongik) }
        }
        ("Ka", "I120") => Panel {
            edge: Some(0xaeb2b7),
            bands: vec![(2.93, 0.164, 0x36577d)],
            panels: Some((0.54, 5., 0xc3bbb1)),
            ..Panel::new(1.09, 2.18, 512., 1024., bupyeong)
        },
        ("Kg", "D07") => Panel { edge: Some(0x939392), panels: Some((0.492, 4., 0xe4e3df)), ..Panel::new(4.1, 2.46, 1500., 900., gangnam) },
        ("Ko", "X106") => Panel { panels: Some((0.68, 4., 0xd3d0c9)), ..Panel::new(4.12, 1.03, 1920., 480., seoul) },
        ("Kc", "K314") => Panel {
            panels: Some((0.73, 3., 0x494648)),
            ..Panel::new(3.84, 0.56, 1536., 224., |p, side, prev, next| korail_capsule(p, side, prev, next, true))
        },
        ("Kd", "K245") => Panel {
            bands: vec![(1.617, 0.746, 0x68625c)],
            panels: Some((0.96, 4., 0xe6e3de)),
            ..Panel::new(3.84, 0.56, 1536., 224., |p, side, prev, next| korail_capsule(p, side, prev, next, false))
        },
        _ => return metro_capsule(&line.code, &st.stop),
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
// 20260220 6호선 삼각지역 역명판 and Seoul-metro-729-Cheongdam-
// station-sign-20181123-105434. Keep Jayang's current name at 728.
fn round_column(stop: &Stop) -> Panel {
    let stop = stop.clone();
    let war = stop.code == "628";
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
        text(p, if war { "삼각지" } else { "청  담" }, 200., 226., 91., 301., hue, 600, false);
        if war {
            text(p, "(전쟁기념관)", 200., 301., 55., 331., hue, 600, false);
        }
        text(p, &stop.en, 200., if war { 364. } else { 315. }, 43., 309., hue, 500, false);
        if war {
            text(p, "(The War Memorial of Korea)", 200., 399., 22., 316., hue, 500, false);
        }
        text(
            p,
            if war { "三角地   サムガクチ" } else { "清潭   チョンダム" },
            200.,
            if war { 437. } else { 377. },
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
pub fn column_plaque(line: &Line, st: &Platform) -> Option<Panel> {
    if st.outside {
        return None;
    }
    if line.code == "K2" && st.stop.code == "219" {
        return Some(Panel::new(0.46, 0.69, 400., 600., samseong));
    }
    if line.code.starts_with("K5") && st.stop.code == "548" {
        return Some(Panel::new(0.54, 0.486, 640., 576., gangdong));
    }
    if (line.code == "K6" && st.stop.code == "628") || (line.code == "K7" && st.stop.code == "729") {
        return Some(round_column(&st.stop));
    }
    None
}
// Fixed concourse diagram. The two services and connections follow the
// public AREX chart, https://www.airportrailroad.com/train/normal/introduce.
// The orange line is passenger information, independent of player services.
fn airport_links(code: &str) -> Option<&'static [(&'static str, Ink)]> {
    Some(match code {
        "A01" => const { &[("1호선", hex(0x164592)), ("4호선", hex(0x2ca7cb)), ("GTX-A", hex(0x892c66)), ("경의선", hex(0x6cbba8))] },
        "A02" => const { &[("5호선", hex(0x8260a4)), ("6호선", hex(0xb77233)), ("경의중앙선", hex(0x6cbba8))] },
        "A03" => const { &[("2호선", hex(0x148850)), ("경의중앙선", hex(0x6cbba8))] },
        "A04" => const { &[("6호선", hex(0xb77233)), ("경의중앙선", hex(0x6cbba8))] },
        "A042" => const { &[("9호선", hex(0xb69c58))] },
        "A05" => {
            const {
                &[("5호선", hex(0x8260a4)), ("9호선", hex(0xb69c58)), ("김포골드라인", hex(0xaa921d)), ("서해선", hex(0x89af43))]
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
            text(p, label, x + 22., y, 19., 96., INK, 500, false);
        }
    }
    p.set_stroke_style(hex(0x79858e));
    p.set_line_width(2.);
    p.stroke_rect(1239., 341., 759., 121.);
    text(p, "직통열차는 서울역에서 인천공항까지 중간 정차역이 없습니다.", 1618., 380., 23., 692., INK, 600, false);
    text(p, "직통열차 이용 시 별도 승차권이 필요합니다.", 1618., 424., 27., 668., hex(0xae311e), 600, false);
}
