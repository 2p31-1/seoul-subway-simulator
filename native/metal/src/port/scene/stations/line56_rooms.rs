//! Parts of the platforms of Lines 5 and 6 that only the app draws: the metal
//! cove between the screen doors and the lamps, the bored halls that give way
//! to a flat ceiling around the stairs, and the dark sheets round the columns
//! of transfer stations.
//! Photographs: coves 5494 and 4921 (Gimpo Airport), 4897 and 2979 (Hapjeong),
//! 922 (Gongdeok), 18520 (Samgakji); walls across the vault 2977 and 2981
//! (Hapjeong), 25292 (Korea University). Sizes are read off these against doors
//! 2.1 m high; how far the flat part reaches is an estimate.
use super::platform_form::{Form, wall_lean};
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css};
use crate::course::Platform;
use crate::geom::Color;
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::operators::{self, Operator};
use crate::scene::concourse::exit_numbers;
use crate::scene::geometry::*;
use crate::scene::korean_signs::station_font;
use std::sync::Arc;

/// Top of the door heads above the platform.
const HEAD: f64 = 2.92;
/// Metal cove from the head of the doors up to the row of lamps. `s` points
/// from the platform to the track, and `reach` is the distance of the upper
/// end from the edge.
#[allow(clippy::too_many_arguments)]
pub fn door_cove(b: &Batch, [a, z]: [f64; 2], edge: f64, s: f64, f: f64, top: f64, reach: f64, color: u32) {
    let low = f + HEAD;
    if top - low < 0.1 {
        return;
    }
    let foot = 0.285;
    let at = |i: f64, lift: f64| {
        let t = HALF * i / 6.;
        let out = foot + (reach - foot) * (1. - js::cos(t));
        P3(edge - s * (out + lift), low + (top - low) * js::sin(t), 0.82 + 0.4 * js::sin(t))
    };
    let face: Vec<_> = js::range_to(0., 6.).map(|i| at(i, 0.)).collect();
    let seam: Vec<_> = js::range_to(0., 6.).map(|i| at(i, 0.004)).collect();
    b.sweep(Mat::DOOR_HEAD, a, z, &face, color, 1., 3.2);
    for d in js::upto(a + 1.2, z, 2.4) {
        b.sweep(Mat::BASE, d - 0.006, d + 0.006, &seam, 0x7e8286, 1., 3.2);
    }
}

/// Barrel over a side platform, from the foot of the wall lining to the doors.
pub struct Barrel {
    pub axis: f64,
    pub half: f64,
    /// Half width of the ellipse on the side of the doors.
    pub far: f64,
    /// Angle at which that side ends.
    pub end: f64,
    pub spring: f64,
    pub rise: f64,
    s: f64,
    f: f64,
}
impl Barrel {
    /// Distance of the vault from the edge, where a metal cove meets it.
    pub const REACH: f64 = 0.42;
    pub fn new(form: &Form, crown: f64, spring: f64, [f, y]: [f64; 2], [back, edge]: [f64; 2], s: f64) -> Self {
        let axis = (back + edge - s * 0.05) / 2.;
        let rise = js::min(form.height + crown, y - f - 0.12) - spring;
        let (foot, toe) = match form.cove {
            Some(_) => (Self::foot(form, crown, spring, y - f), Self::REACH),
            None => (form.height, 0.05),
        };
        let end = js::asin((foot - spring) / rise);
        let far = js::abs(edge - s * toe - axis) / js::cos(end);
        Self { axis, half: js::abs(axis - back), far, end, spring, rise, s, f }
    }
    /// Height above the platform at which the vault ends over the doors.
    pub fn foot(form: &Form, crown: f64, spring: f64, room: f64) -> f64 {
        let rise = js::min(form.height + crown, room - 0.12) - spring;
        js::min(form.height + 0.5, spring + rise * 0.84)
    }
    pub fn under(&self, x: f64) -> f64 {
        let near = (x - self.axis) * self.s > 0.;
        let u = js::min(1., js::abs(x - self.axis) / if near { self.far } else { self.half });
        self.f + self.spring + self.rise * js::sqrt(1. - u * u)
    }
    /// The wall that closes the vault where the flat ceiling at `h` begins, in
    /// upright panels over a bright metal edge. It faces `way` along the track.
    pub fn close(&self, b: &Batch, d: f64, way: f64, edge: f64, h: f64, color: Color) {
        let u = (h - self.f - self.spring) / self.rise;
        let wall = self.axis - self.s * self.half * js::sqrt(js::max(0., 1. - u * u));
        let doors = edge - self.s * Self::REACH;
        // Drawn from the reader's left to the right.
        let (l, r) = if way > 0. { (js::max(wall, doors), js::min(wall, doors)) } else { (js::min(wall, doors), js::max(wall, doors)) };
        let n = js::max(4., js::round(js::abs(r - l) / 0.42));
        let x = |i: f64| l + (r - l) * i / n;
        for i in js::range(0., n) {
            let (p, q) = (x(i), x(i + 1.));
            let (c, e) = (js::max(h, self.under(p)), js::max(h, self.under(q)));
            b.quad(Mat::BASE, b.coord(d, p, h), b.coord(d, q, h), b.coord(d, q, e), b.coord(d, p, c), color, 1.);
            if i > 0. && c - h > 0.05 {
                b.box_(Mat::BASE, d + way * 0.004, p, (h + c) / 2., 0.014, c - h, 0.006, 0x6f6c66);
            }
        }
        b.box_(Mat::STEEL, d, (l + r) / 2., h + 0.045, js::abs(r - l), 0.17, 0.12, 0xc9cccd);
        b.box_(Mat::BASE, d + way * 0.063, (l + r) / 2., h + 0.138, js::abs(r - l), 0.012, 0.01, 0x55585a);
    }
}

/// Where a column sheet leads: line, empty for that to Gimpo, colour of its disc and both ends.
struct Link(&'static str, &'static str, &'static str, &'static str);
struct Sheet {
    route: &'static str,
    id: &'static str,
    ground: &'static str,
    links: &'static [Link],
    /// Exits on the yellow foot.
    exits: Option<&'static str>,
}
const NINE: Link = Link("9", "#a49163", "개화 · 중앙보훈병원", "Gaehwa · VHS Medical Center");
const SEVEN: Link = Link("7", "#6d7a34", "장암 · 석남", "Jangam · Seongnam");
/// Photographs 5405 (Yeouido), 18777 (Gimpo Airport), 20136 (Yeongdeungpo-gu
/// Office), 28649 (Jongno 3-ga), 24635 (Gunja), 24310 (Gongdeok) and 5592
/// (Taereung). The exits at 523 and 534 follow the exit list of the station.
const SHEETS: [Sheet; 7] = [
    Sheet { route: "K5", id: "526", ground: "#1b1c20", links: &[NINE], exits: None },
    Sheet {
        route: "K5",
        id: "512",
        ground: "#1d2433",
        links: &[
            Link("공항", "#2f86c0", "서울역 · 인천국제공항", "Seoul Station · Incheon Airport"),
            NINE,
            Link("서해", "#7fae3f", "일산 · 원시", "Ilsan · Wonsi"),
            Link("", "#9a7a3c", "사우 · 양촌", "Sau · Yangchon"),
        ],
        exits: None,
    },
    Sheet { route: "K5", id: "523", ground: "#1b1c20", links: &[Link("2", "#3a9a4a", "신도림 · 홍대입구", "Sindorim · Hongik Univ.")], exits: Some("나가는 곳") },
    Sheet {
        route: "K5",
        id: "534",
        ground: "#1b1c20",
        links: &[Link("1", "#23408c", "서울역 · 청량리", "Seoul Station · Cheongnyangni"), Link("3", "#e07a2c", "대화 · 오금", "Daehwa · Ogeum")],
        exits: Some("나가는 곳"),
    },
    Sheet { route: "K5", id: "544", ground: "#2a2c30", links: &[SEVEN], exits: None },
    Sheet { route: "K6", id: "626", ground: "#33343a", links: &[Link("5", "#6a3f96", "김포공항 · 하남검단산", "Gimpo Airport · Hanam Geomdansan")], exits: None },
    Sheet { route: "K6", id: "645", ground: "#33343a", links: &[SEVEN], exits: Some("나가는 곳") },
];
/// Read later: 4198 (Gongdeok), 28601 (Chungjeongno). The way of Line 2 is that of the
/// wall of the same station (53966).
const MORE_SHEETS: [Sheet; 2] = [
    Sheet {
        route: "K5",
        id: "529",
        ground: "#1b1c20",
        links: &[
            Link("6", "#b5632c", "응암 · 신내", "Eungam · Sinnae"),
            Link("공항", "#2f86c0", "서울역 · 인천국제공항", "Seoul Station · Incheon Airport"),
            Link("경의", "#4f9f86", "문산 · 용문", "Munsan · Yongmun"),
        ],
        exits: None,
    },
    Sheet { route: "K5", id: "531", ground: "#1b1c20", links: &[Link("2", "#3a9a4a", "시청 · 합정", "City Hall · Hapjeong")], exits: Some("나가는 곳") },
];
fn rect(p: &Pen, color: &str, x: f64, y: f64, w: f64, h: f64) {
    p.set_fill_style(css(color));
    p.fill_rect(x, y, w, h);
}
fn text(p: &Pen, t: &str, x: f64, y: f64, size: f64, wide: f64, weight: u16, color: &str, align: Align) {
    p.set_font(Font::new(station_font(false, t), weight, size));
    p.set_fill_style(css(color));
    p.set_text_align(align);
    p.set_text_baseline(Baseline::Middle);
    p.fill_text(t, x, y, wide);
}
fn upward(p: &Pen, x: f64, y: f64, size: f64, color: &str) {
    p.set_stroke_style(css(color));
    p.set_line_width(size * 0.13);
    for line in [&[[0., 0.5], [0., -0.44]][..], &[[-0.36, -0.08], [0., -0.46], [0.36, -0.08]]] {
        p.begin_path();
        for (i, &[u, v]) in line.iter().enumerate() {
            let (x, y) = (x + u * size, y + v * size);
            if i == 0 { p.move_to(x, y) } else { p.line_to(x, y) }
        }
        p.stroke();
    }
}
const TALL: f64 = 1200.;
fn paint(p: &Pen, sheet: &Sheet) {
    const WHITE: &str = "#f3f3f1";
    rect(p, sheet.ground, 0., 0., 512., TALL);
    upward(p, 256., 130., 130., WHITE);
    text(p, "갈아타는 곳", 256., 262., 74., 400., 600, WHITE, Align::Center);
    text(p, "Transfer", 256., 324., 36., 300., 500, WHITE, Align::Center);
    let foot = if sheet.exits.is_some() { 330. } else { 60. };
    let step = js::min(190., (TALL - foot - 390.) / sheet.links.len() as f64);
    for (i, &Link(name, color, ends, en)) in sheet.links.iter().enumerate() {
        let y = 440. + step * i as f64;
        let name = if name.is_empty() { operators::badge(Operator::Gimpo) } else { name };
        p.set_fill_style(css(color));
        p.begin_path();
        p.arc(82., y, 48., 0., PI * 2.);
        p.fill();
        text(p, name, 82., y + 3., if name.len() == 1 { 64. } else { 34. }, 80., 600, WHITE, Align::Center);
        text(p, ends, 146., y - 18., 40., 346., 600, WHITE, Align::Left);
        text(p, en, 146., y + 28., 25., 346., 500, "#d5d6d6", Align::Left);
    }
    if let Some(exits) = sheet.exits {
        rect(p, "#f0b41e", 0., TALL - foot, 512., foot);
        text(p, exits, 200., TALL - foot + 110., 72., 330., 600, "#1d1c1a", Align::Center);
        text(p, "Way Out", 200., TALL - foot + 178., 36., 300., 500, "#1d1c1a", Align::Center);
        upward(p, 430., TALL - foot + 120., 96., "#1d1c1a");
    }
}
/// Arrow along the platform. `way` is 1 to the right and -1 to the left.
fn sideways(p: &Pen, x: f64, y: f64, size: f64, way: f64, color: &str) {
    p.set_stroke_style(css(color));
    p.set_line_width(size * 0.13);
    for line in [&[[-0.5, 0.], [0.44, 0.]][..], &[[0.08, -0.36], [0.46, 0.], [0.08, 0.36]]] {
        p.begin_path();
        for (i, &[u, v]) in line.iter().enumerate() {
            let (x, y) = (x + u * size * way, y + v * size);
            if i == 0 { p.move_to(x, y) } else { p.line_to(x, y) }
        }
        p.stroke();
    }
}
/// Suseo: the exits on yellow above, the other lines on dark below.
fn paint_suseo(p: &Pen, way: f64) {
    const WHITE: &str = "#f3f3f1";
    const INK: &str = "#1d1c1a";
    rect(p, "#f0c01e", 0., 0., 512., 600.);
    rect(p, "#3a3b40", 0., 600., 512., 600.);
    sideways(p, 256., 180., 130., way, INK);
    text(p, "나가는 곳", 256., 320., 74., 420., 600, INK, Align::Center);
    text(p, "Exit 出口", 256., 388., 40., 300., 500, INK, Align::Center);
    for (row, numbers) in [["1", "1-1", "2", "3", "4"], ["5", "5-1", "5-2", "6", "7"]].iter().enumerate() {
        for (i, number) in numbers.iter().enumerate() {
            let (x, y) = (96. + 80. * i as f64, 460. + 70. * row as f64);
            rect(p, INK, x - 32., y - 30., 64., 60.);
            text(p, number, x, y + 3., 42., 58., 700, WHITE, Align::Center);
        }
    }
    sideways(p, 256., 690., 100., -way, WHITE);
    text(p, "갈아타는 곳", 256., 800., 70., 420., 600, WHITE, Align::Center);
    text(p, "Transfer 換乘 乗り換え", 256., 866., 34., 420., 500, WHITE, Align::Center);
    let rows = [("#e5a11c", ["청량리", "인천"], ["Cheongnyangni", "Incheon"]), ("#8d5b8e", ["수서", "동탄"], ["Suseo", "Dongtan"])];
    for (i, (color, ko, en)) in rows.into_iter().enumerate() {
        let y = 970. + 120. * i as f64;
        p.set_fill_style(css(color));
        p.begin_path();
        p.arc(56., y, 34., 0., PI * 2.);
        p.fill();
        rect(p, WHITE, 286., y - 36., 4., 80.);
        for (j, x) in [190., 384.].into_iter().enumerate() {
            text(p, ko[j], x, y - 10., 56., 170., 600, WHITE, Align::Center);
            text(p, en[j], x, y + 36., 26., 170., 500, "#d5d6d6", Align::Center);
        }
    }
}
/// The sheets of Suseo face both tracks, where the name sheets would be.
fn suseo_sheets(b: &Batch, d: f64, x: f64, floor: f64, radius: f64) {
    let r = radius + 0.012;
    let tall = js::min(2.3, r * WRAP_ANGLE * TALL / 512.);
    for (yaw, way) in [(HALF, 1.), (-HALF, -1.)] {
        let name = format!("Column way K3 349 {way}");
        let key = mat(&name);
        if !b.kit.has(key) {
            b.kit.sign(&name, &Arc::new(canvas_map(512., TALL, |p, _, _| paint_suseo(p, way))), 0.9);
        }
        b.own_sign(key);
        b.wrap(Mat::STEEL, d, x, floor + 0.32 + tall / 2., r - 0.003, tall + 0.03, yaw, 0x6d7174);
        b.wrap(key, d, x, floor + 0.32 + tall / 2., r, tall, yaw, WHITE);
    }
}
/// Ogeum: a narrow plate with the arrow, the ends of Line 5 and a large 5 over
/// the purple (28468). Its size is an estimate.
fn ogeum_plates(b: &Batch, d: f64, x: f64, floor: f64, radius: f64) {
    const NAME: &str = "Column way K3 352";
    let key = mat(NAME);
    if !b.kit.has(key) {
        let picture = canvas_map(256., 500., |p, _, _| {
            const WHITE: &str = "#f3f3f1";
            rect(p, "#2b2234", 0., 0., 256., 260.);
            rect(p, "#4a2482", 0., 260., 256., 240.);
            sideways(p, 180., 60., 90., 1., WHITE);
            for (i, [a, z]) in [["개롱", "마천"], ["방화", "상일동"]].into_iter().enumerate() {
                let y = 148. + 62. * i as f64;
                text(p, a, 64., y, 36., 112., 600, WHITE, Align::Center);
                text(p, z, 190., y, 36., 112., 600, WHITE, Align::Center);
                rect(p, WHITE, 126., y - 22., 3., 44.);
            }
            text(p, "5", 70., 350., 160., 110., 700, WHITE, Align::Center);
            text(p, "타는 곳", 128., 448., 34., 220., 600, WHITE, Align::Center);
            text(p, "Track 乗車", 128., 482., 24., 220., 500, WHITE, Align::Center);
        });
        b.kit.sign(NAME, &Arc::new(picture), 0.9);
    }
    b.own_sign(key);
    let (wide, high) = (js::min(0.44, radius * 1.3), 0.86);
    for (s, yaw) in [(-1., 0.), (1., PI)] {
        b.box_(Mat::STEEL, d + s * (radius - 0.03), x, floor + 1.3, wide + 0.02, high + 0.02, 0.07, 0x6d7174);
        b.face(key, d + s * (radius + 0.007), x, floor + 1.3, wide, high, yaw, WHITE, 0.);
    }
}
/// Sheets that face both ends of the platform and keep clear of the name
/// board, which faces `front`. True where they take the place of the name sheet.
#[allow(clippy::too_many_arguments)]
pub fn way_sheets(b: &Batch, route: &str, id: &str, d: f64, x: f64, floor: f64, radius: f64, front: f64) -> bool {
    let route = if route == "K5M" { "K5" } else { route };
    if (route, id) == ("K6", "628") {
        transfer_band(b, d, x, floor, radius);
        return false;
    }
    match (route, id) {
        ("K3", "349") => {
            suseo_sheets(b, d, x, floor, radius);
            return true;
        }
        ("K3", "352") => ogeum_plates(b, d, x, floor, radius),
        _ => {}
    }
    let Some(sheet) = SHEETS.iter().chain(&MORE_SHEETS).find(|s| (s.route, s.id) == (route, id)) else { return false };
    let name = format!("Column way {route} {id}");
    let key = mat(&name);
    if !b.kit.has(key) {
        b.kit.sign(&name, &Arc::new(canvas_map(512., TALL, |p, _, _| paint(p, sheet))), 0.9);
    }
    b.own_sign(key);
    let r = radius + 0.012;
    let tall = js::min(2.3, r * WRAP_ANGLE * TALL / 512.);
    for yaw in [-front * 0.16, PI + front * 0.16] {
        b.wrap(Mat::STEEL, d, x, floor + 0.32 + tall / 2., r - 0.003, tall + 0.03, yaw, 0x6d7174);
        b.wrap(key, d, x, floor + 0.32 + tall / 2., r, tall, yaw, WHITE);
    }
    false
}
/// Light blue band with the way to Line 4 all the way round the columns of
/// Samgakji, above the name sheets (25976, 5986, 30964). The arrow is
/// left out, as which way it points on each column is not known. Sizes are
/// estimates.
fn transfer_band(b: &Batch, d: f64, x: f64, floor: f64, radius: f64) {
    const NAME: &str = "Column band K6 628";
    let key = mat(NAME);
    if !b.kit.has(key) {
        let picture = canvas_map(512., 128., |p, _, _| {
            rect(p, "#3a9fd4", 0., 0., 512., 128.);
            text(p, "4호선 갈아타는 곳", 256., 50., 58., 470., 600, "#f3f3f1", Align::Center);
            text(p, "Transfer to Line 4", 256., 100., 32., 400., 500, "#f3f3f1", Align::Center);
        });
        b.kit.sign(NAME, &Arc::new(picture), 0.9);
    }
    b.own_sign(key);
    // Four arcs close the ring. Two stand a little further out where they lap.
    for (yaw, out) in [(0., 0.012), (PI, 0.012), (HALF, 0.0135), (-HALF, 0.0135)] {
        b.wrap(key, d, x, floor + 2.3, radius + out, 0.24, yaw, WHITE);
    }
}
/// How the boards over a side platform look.
#[derive(Clone, Copy, PartialEq)]
enum WayBoard {
    /// White from end to end, with the exits on yellow and two pictograms (907, 822).
    White,
    /// Half of it yellow (820, 821, 823).
    Split,
}
fn way_board_of(route: &str, id: &str) -> Option<WayBoard> {
    match (route.get(..2)?, id) {
        ("K5", "515" | "551") => Some(WayBoard::White),
        ("K5", "545" | "549" | "552") => Some(WayBoard::Split),
        _ => None,
    }
}
const LONG: f64 = 1280.;
const DEEP: f64 = 208.;
/// `right` puts the arrow at the right end.
fn paint_board(p: &Pen, kind: WayBoard, exits: &[&str], right: bool) {
    const INK: &str = "#1d1c1a";
    const YELLOW: &str = "#f3b81f";
    let mid = DEEP / 2.;
    // Distances from the end with the arrow.
    let at = |x: f64| if right { LONG - x } else { x };
    let field = |color: &str, u: f64, v: f64| rect(p, color, js::min(at(u), at(v)), 0., v - u, DEEP);
    field("#f6f6f2", 0., LONG);
    upward(p, at(96.), mid, 116., INK);
    let badge = |name: &str, x: f64, w: f64| {
        rect(p, YELLOW, x - w / 2., mid - 40., w, 80.);
        text(p, name, x, mid + 4., 62., w - 10., 600, INK, Align::Center);
    };
    let (first, last) = (exits.first().copied(), exits.last().copied());
    match kind {
        WayBoard::White => {
            let c = at(500.);
            if let (Some(first), Some(last)) = (first, last) {
                badge(first, c - 190., 74.);
                text(p, "···", c - 122., mid, 44., 60., 600, INK, Align::Center);
                badge(last, c - 54., 74.);
            }
            text(p, "출구", c + 70., mid - 18., 74., 150., 600, INK, Align::Center);
            text(p, "Exit  出口", c + 70., mid + 48., 32., 150., 500, INK, Align::Center);
            // Toilets and the lift.
            for (i, heads) in [2., 1.].into_iter().enumerate() {
                let x = at(900. + 200. * i as f64);
                p.set_stroke_style(css(INK));
                p.set_line_width(5.);
                p.stroke_rect(x - 66., mid - 68., 132., 136.);
                for k in js::range(0., heads) {
                    let u = x + (k - (heads - 1.) / 2.) * 54.;
                    p.set_fill_style(css(INK));
                    p.begin_path();
                    p.arc(u, mid - 38., 12., 0., PI * 2.);
                    p.fill();
                    rect(p, INK, u - 15., mid - 22., 30., 42.);
                    rect(p, INK, u - 11., mid + 20., 22., 30.);
                }
            }
        }
        WayBoard::Split => {
            field(YELLOW, 640., LONG);
            if let (Some(first), Some(last)) = (first, last) {
                text(p, &format!("{first} ~ {last}번"), at(400.), mid - 22., 70., 380., 600, INK, Align::Center);
                text(p, "출구", at(400.), mid + 52., 46., 300., 600, INK, Align::Center);
            }
            text(p, "나가는 곳", at(960.) - 70., mid + 4., 104., 420., 600, INK, Align::Center);
            text(p, "Exit", at(960.) + 220., mid - 22., 46., 110., 500, INK, Align::Center);
            text(p, "出口", at(960.) + 220., mid + 34., 38., 110., 500, INK, Align::Center);
        }
    }
}
/// Wide way-out board across a side platform on side `s` of the track, hung
/// from `ceiling`. The arrow is at the end by the wall. False where the station
/// has no such board.
pub fn way_board(b: &Batch, st: &Platform, [d, x, h]: [f64; 3], ceiling: f64, s: f64) -> bool {
    const WIDE: f64 = 2.6;
    let (route, id) = (&*b.course.line.code, &*st.stop.code);
    let Some(kind) = way_board_of(route, id) else { return false };
    let exits = exit_numbers(&b.course, st);
    let print = |right: bool| {
        let name = format!("Way board {id} {}", if right { "right" } else { "left" });
        let key = mat(&name);
        if !b.kit.has(key) {
            b.kit.sign(&name, &Arc::new(canvas_map(LONG, DEEP, |p, _, _| paint_board(p, kind, &exits, right))), 0.9);
        }
        b.own_sign(key);
        key
    };
    let high = WIDE * DEEP / LONG;
    let x = x + s * 0.35;
    b.box_(Mat::RUBBER, d, x, h, WIDE + 0.07, high + 0.07, 0.13, 0x25282b);
    let wall = s * b.layout_sign(d) > 0.;
    b.plate(print(wall), d, x, h, WIDE, high, 0., 0.071, WHITE);
    b.plate(print(!wall), d, x, h, WIDE, high, PI, 0.071, WHITE);
    for off in [-0.9, 0.9] {
        b.box_(Mat::STEEL, d, x + off, (ceiling + h + high / 2.) / 2., 0.03, ceiling - h - high / 2., 0.03, 0x2c2f32);
    }
    true
}
/// How far to lower the board at the foot of the stairs, and how far to move it
/// from a wall that leans in, so that its upper corner stays clear (#2977,
/// #25292). `h` is the height of its middle above the platform and `room` the
/// free width beside it at the floor. None beside an upright wall.
pub fn board_by_leaning_wall(form: &Form, [depth, top]: [f64; 2], h: f64, room: f64) -> Option<[f64; 2]> {
    const DROP: f64 = 0.2;
    let lean = wall_lean(form, depth, top)?;
    Some([DROP, js::max(0., lean.at(h - DROP + 0.28) + 0.05 - room)])
}
const DUCT: f64 = 0.27;
/// Lower half of the duct under the ridge at Gunja (18460, 21396).
pub fn duct(x: f64, y: f64) -> Vec<ProfilePoint> {
    let at = |i: f64| (PI * i / 12., 0.78 + 0.2 * js::abs(js::cos(PI * i / 12.)));
    js::range_to(0., 12.).map(at).map(|(t, k)| P3(x - js::cos(t) * DUCT, y - js::sin(t) * DUCT, k)).collect()
}
/// Dark sleeve round it with the way to Line 7, read from both sides.
pub fn duct_names(b: &Batch, i: usize, d: f64, x: f64, y: f64) {
    const LONG: f64 = 5.;
    let ends = ["부평구청 · 석남", "장암 · 도봉산"][i % 2];
    let name = format!("Gunja duct {}", i % 2);
    let key = mat(&name);
    if !b.kit.has(key) {
        let print = canvas_map(1600., 128., |p, _, _| {
            rect(p, "#2a2723", 0., 0., 1600., 128.);
            p.set_fill_style(css("#6c7a2f"));
            p.begin_path();
            p.arc(130., 64., 48., 0., PI * 2.);
            p.fill();
            text(p, "7", 130., 68., 70., 80., 600, "#f3f3f1", Align::Center);
            text(p, "갈아타는 곳", 450., 68., 84., 460., 600, "#f3f3f1", Align::Center);
            text(p, ends, 1140., 68., 88., 700., 600, "#f3f3f1", Align::Center);
        });
        b.kit.sign(&name, &Arc::new(print), 0.9);
    }
    b.own_sign(key);
    let r = DUCT + 0.02;
    let high = LONG * 128. / 1600.;
    for s in [-1., 1.] {
        b.face(key, d, x + s * r * js::cos(0.72), y - r * js::sin(0.72), LONG, high, s * HALF, WHITE, 0.72);
    }
    for o in [-1., 1.] {
        b.box_(Mat::RUBBER, d + o * (LONG / 2. + 0.02), x, y - 0.12, r * 1.7, 0.36, 0.04, 0x1d1b19);
    }
}
/// Pale tile with round holes among the panels at Samgakji (29233, 29234).
pub fn holed_tile(b: &Batch, d: f64, x: f64, h: f64) {
    for o in [-0.31, 0.31] {
        b.box_(Mat::BASE, d + o, x, h - 0.008, 0.6, 0.016, 0.6, 0xe3dfd2);
        for i in [-1., 0., 1.] {
            for j in [-1., 0., 1.] {
                b.pole(Mat::RUBBER, d + o + i * 0.17, x + j * 0.17, h - 0.016, 0.042, 0.004, 0x1c1b1a);
            }
        }
    }
}
/// Metal of the cove: brushed steel over the later doors, white enamel over
/// the first ones.
pub fn cove_color(route: &str, id: &str) -> Option<u32> {
    let head = super::door_heads::door_head(route, id)?;
    Some(if head.band.is_some() { 0xb7bcc0 } else { 0xe4e5e7 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coves_follow_the_doors_and_leave_out_other_lines() {
        assert_eq!(cove_color("K5", "512"), Some(0xe4e5e7));
        assert_eq!(cove_color("K6", "622"), Some(0xb7bcc0));
        assert_eq!(cove_color("K6", "648"), None);
        assert_eq!(cove_color("K7", "725"), None);
    }
    #[test]
    fn the_vault_of_hapjeong_meets_its_cove() {
        let form = Form { crown: Some(1.1), leans: Some(1.2), cove: Some(0), ..Form::default() };
        for s in [1., -1.] {
            let (back, edge) = (-s * 6., 0.);
            let vault = Barrel::new(&form, 1.1, 1.2, [1., 6.], [back, edge], s);
            let foot = 1. + Barrel::foot(&form, 1.1, 1.2, 5.);
            assert!((vault.under(edge - s * Barrel::REACH) - foot).abs() < 1e-9);
            assert!(vault.under(vault.axis) > foot + 0.4);
            assert!((vault.under(back) - 2.2).abs() < 1e-9);
        }
    }
}
