//! Route sheet wrapped round the columns of Noryangjin (photograph 736): a gold
//! head with the station, an arrow to the next one and the stops to the end of
//! the line. The photograph shows the side for Gaehwa; the other is drawn alike.
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css};
use crate::js::{self, PI};
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::{Batch, WHITE, WRAP_ANGLE};
use crate::scene::korean_signs::station_font;
use std::sync::Arc;

const W: f64 = 768.;
const H: f64 = 1280.;
const GOLD: &str = "#b8932f";

/// Every stop from 901 on. An express course carries only its own.
const STOPS: [(&str, &str); 38] = [
    ("개화", "Gaehwa"),
    ("김포공항", "Gimpo Int'l Airport"),
    ("공항시장", "Airport Market"),
    ("신방화", "Sinbanghwa"),
    ("마곡나루", "Magongnaru"),
    ("양천향교", "Yangcheon Hyanggyo"),
    ("가양", "Gayang"),
    ("증미", "Jeungmi"),
    ("등촌", "Deungchon"),
    ("염창", "Yeomchang"),
    ("신목동", "Sinmokdong"),
    ("선유도", "Seonyudo"),
    ("당산", "Dangsan"),
    ("국회의사당", "National Assembly"),
    ("여의도", "Yeouido"),
    ("샛강", "Saetgang"),
    ("노량진", "Noryangjin"),
    ("노들", "Nodeul"),
    ("흑석", "Heukseok"),
    ("동작", "Dongjak"),
    ("구반포", "Gubanpo"),
    ("신반포", "Sinbanpo"),
    ("고속터미널", "Express Bus Terminal"),
    ("사평", "Sapyeong"),
    ("신논현", "Sinnonhyeon"),
    ("언주", "Eonju"),
    ("선정릉", "Seonjeongneung"),
    ("삼성중앙", "Samseong Jungang"),
    ("봉은사", "Bongeunsa"),
    ("종합운동장", "Sports Complex"),
    ("삼전", "Samjeon"),
    ("석촌고분", "Seokchon Gobun"),
    ("석촌", "Seokchon"),
    ("송파나루", "Songpanaru"),
    ("한성백제", "Hanseong Baekje"),
    ("올림픽공원", "Olympic Park"),
    ("둔촌오륜", "Dunchon Oryun"),
    ("중앙보훈병원", "VHS Medical Center"),
];
/// The stop where the sheet hangs, 917, as an index.
const HERE: usize = 16;

/// Lines met at a stop, as the discs beside it on the sheet.
fn discs(code: u32) -> &'static [(&'static str, &'static str)] {
    match code {
        902 => &[("5", "#8b50a4"), ("공항", "#0090d2"), ("서해", "#81a914"), ("김포", "#a17e46")],
        905 => &[("공항", "#0090d2")],
        913 => &[("2", "#00a23f")],
        915 => &[("5", "#8b50a4")],
        916 => &[("신림", "#6789ca")],
        917 => &[("1", "#0052a4")],
        920 => &[("4", "#00a4e3")],
        923 => &[("7", "#697215"), ("3", "#ef7c1c")],
        925 => &[("신분", "#d4003b")],
        927 => &[("분당", "#fabe00")],
        930 => &[("2", "#00a23f")],
        933 => &[("8", "#e6186c")],
        936 => &[("5", "#8b50a4")],
        _ => &[],
    }
}
fn write(p: &Pen, text: &str, color: &str, [x, y]: [f64; 2], size: f64, align: Align, wide: f64) {
    p.set_fill_style(css(color));
    p.set_text_align(align);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(false, text), 700, size));
    p.fill_text(text, x, y, Some(wide));
}
fn disc(p: &Pen, color: &str, x: f64, y: f64, r: f64) {
    p.set_fill_style(css(color));
    p.begin_path();
    p.arc(x, y, r, 0., PI * 2.);
    p.fill();
}
fn arrow(p: &Pen, from: [f64; 2], to: [f64; 2]) {
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let long = js::hypot(&[dx, dy]);
    let (u, v) = (dx / long * 24., dy / long * 24.);
    p.set_stroke_style(css(GOLD));
    p.set_line_width(9.);
    p.begin_path();
    p.move_to(from[0], from[1]);
    p.line_to(to[0], to[1]);
    p.move_to(to[0] - u - v, to[1] - v + u);
    p.line_to(to[0], to[1]);
    p.line_to(to[0] - u + v, to[1] - v - u);
    p.stroke();
}
fn draw(p: &Pen, stops: &[usize]) {
    let (here, end) = (STOPS[stops[0]], STOPS[stops[stops.len() - 1]]);
    p.set_fill_style(css("#e4e8ee"));
    p.fill_rect(0., 0., W, H);
    p.set_fill_style(css(GOLD));
    p.fill_rect(0., 0., W, 138.);
    disc(p, "#ffffff", 262., 69., 44.);
    write(p, "9", GOLD, [262., 71.], 68., Align::Center, 60.);
    write(p, here.0, "#ffffff", [326., 52.], 58., Align::Left, 400.);
    write(p, here.1, "#ffffff", [326., 106.], 30., Align::Left, 400.);
    // Next stops on the left, then the whole way down the sheet.
    arrow(p, [128., 252.], [40., 252.]);
    write(p, &format!("{}방면", end.0), "#33363a", [36., 340.], 36., Align::Left, 230.);
    write(p, &format!("To {}", end.1), "#5b5f64", [36., 376.], 20., Align::Left, 230.);
    for (i, &stop) in stops.iter().skip(1).take(2).enumerate() {
        let y = 460. + i as f64 * 74.;
        write(p, STOPS[stop].0, "#7b7f84", [36., y], 30., Align::Left, 230.);
        write(p, STOPS[stop].1, "#94989c", [36., y + 27.], 16., Align::Left, 230.);
    }
    arrow(p, [362., 200.], [362., 276.]);
    let (top, foot) = (204., H - 66.);
    let pitch = (foot - top) / (stops.len() - 1) as f64;
    p.set_fill_style(css("#8d6f2a"));
    p.fill_rect(507., top - 34., 10., foot - top + 50.);
    for (i, &stop) in stops.iter().enumerate() {
        let y = top + i as f64 * pitch;
        let met = discs(stop as u32 + 901);
        for (k, (name, color)) in met.iter().enumerate() {
            let x = 462. - k as f64 * 46.;
            disc(p, color, x, y, 21.);
            write(p, name, "#ffffff", [x, y + 1.], if name.chars().count() > 1 { 16. } else { 30. }, Align::Center, 36.);
        }
        disc(p, if met.is_empty() { "#f6f7f8" } else { "#b3261f" }, 512., y, 8.);
        if i == 0 {
            p.set_fill_style(css(GOLD));
            p.fill_rect(540., y - 25., 170., 50.);
        }
        let ink = if i == 0 { "#ffffff" } else { "#2b2d30" };
        write(p, STOPS[stop].0, ink, [550., y - 7.], js::min(31., pitch * 0.6), Align::Left, 200.);
        write(p, STOPS[stop].1, if i == 0 { "#ffffff" } else { "#6c7075" }, [550., y + 16.], js::min(14., pitch * 0.28), Align::Left, 200.);
    }
}
/// The sheet on a column of radius `r`, for trains to Gaehwa or, when `out`,
/// to VHS Medical Center.
pub fn route_sheet(b: &Batch, out: bool, [d, x, f]: [f64; 3], r: f64, yaw: f64) {
    let name = if out { "nine-sheet-vhs" } else { "nine-sheet-gaehwa" };
    let key: Mat = mat(name);
    if !b.kit.has(key) {
        let stops: Vec<_> = if out { (HERE..STOPS.len()).collect() } else { (0..=HERE).rev().collect() };
        let map = Some(Arc::new(canvas_map(W, H, |p, _, _| draw(p, &stops))));
        b.kit.set(name, Material { map, roughness: 0.5, ..Material::standard() });
    }
    let tall = (r + 0.012) * WRAP_ANGLE * H / W;
    b.wrap(key, d, x, f + 0.68 + tall / 2., r + 0.012, tall, yaw, WHITE);
}
/// Charcoal and yellow band with the numbers of the exits round the first columns
/// past the gates: 23477 and 32342 at Sapyeong. There it points to the left; here
/// all exits lie further on, so the arrow points ahead.
pub fn exit_band(b: &Batch, id: &str, exits: &[&str], [d, x, f]: [f64; 3], r: f64) {
    const W: f64 = 640.;
    const H: f64 = 720.;
    let name = format!("nine-exit-band-{id}");
    let key: Mat = mat(&name);
    if !b.kit.has(key) {
        let map = canvas_map(W, H, |p, w, h| {
            p.set_fill_style(css("#2b2f36"));
            p.fill_rect(0., 0., w, h * 0.45);
            p.set_fill_style(css("#f0bd1f"));
            p.fill_rect(0., h * 0.45, w, h * 0.55);
            arrow(p, [150., 238.], [150., 76.]);
            write(p, "나가는 곳", "#f2f3f4", [250., 136.], 62., Align::Left, 340.);
            write(p, "Way out", "#c3c8ce", [250., 202.], 34., Align::Left, 340.);
            let list = exits.iter().take(4).copied().collect::<Vec<_>>().join(" ");
            write(p, &list, "#1d1f22", [84., 460.], 190., Align::Left, 500.);
            write(p, "출구  Exit", "#1d1f22", [90., 632.], 46., Align::Left, 460.);
        });
        b.kit.set(&name, Material { map: Some(Arc::new(map)), roughness: 0.45, ..Material::standard() });
    }
    b.own_sign(key);
    b.wrap(key, d, x, f + 1.42, r + 0.012, js::min(1.34, (r + 0.012) * WRAP_ANGLE * H / W), 0., WHITE);
}
/// Way to the Bundang Line round the columns of Seonjeongneung: 25416, 28949
/// and 29361. Every other column keeps its station name, which is an estimate.
pub fn transfer_sheet(b: &Batch, [d, x, f]: [f64; 3], r: f64, yaw: f64) {
    const W: f64 = 1024.;
    const H: f64 = 560.;
    let key: Mat = mat("nine-sheet-bundang");
    if !b.kit.has(key) {
        let map = canvas_map(W, H, |p, w, h| {
            p.set_fill_style(css("#0a51b0"));
            p.fill_rect(0., 0., w, h);
            p.set_fill_style(css("#1b1d20"));
            p.fill_rect(w * 0.6, 0., w * 0.4, h);
            disc(p, "#f5c417", 150., 150., 96.);
            write(p, "분당선", "#1b1d20", [150., 138.], 56., Align::Center, 170.);
            write(p, "Bundang Line", "#1b1d20", [150., 184.], 22., Align::Center, 160.);
            write(p, "갈아타는 곳", "#ffffff", [54., 372.], 92., Align::Left, 480.);
            write(p, "Transfer  換乘  乗り換え", "#ffffff", [54., 456.], 38., Align::Left, 480.);
            for (x, name, en) in [(650., "수원", "Suwon"), (826., "왕십리", "Wangsimni")] {
                write(p, name, "#ffffff", [x, 392.], 48., Align::Left, 165.);
                write(p, en, "#ffffff", [x, 442.], 28., Align::Left, 165.);
            }
            p.set_stroke_style(css("#ffffff"));
            p.set_line_width(12.);
            p.begin_path();
            p.move_to(790., 170.);
            p.line_to(960., 170.);
            p.move_to(896., 106.);
            p.line_to(960., 170.);
            p.line_to(896., 234.);
            p.stroke();
        });
        b.kit.set("nine-sheet-bundang", Material { map: Some(Arc::new(map)), roughness: 0.5, ..Material::standard() });
    }
    b.wrap(key, d, x, f + 1.62, r + 0.012, (r + 0.012) * WRAP_ANGLE * H / W, yaw, WHITE);
}
