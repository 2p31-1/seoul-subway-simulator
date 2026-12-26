//! Boards over the platforms of Lines 3 and 4, `src/scene/stations/line34-boards.ts`.
//! Each one names fixed hubs, whatever the service, and marks the side of the
//! train with an arrow or the number of the line. Sources in
//! docs/seoul-line34-platforms.md.
use crate::canvas::{Align, Baseline, Font, Ink, Pen, hex};
use crate::js;
use crate::lines::Line;
use crate::material::WEB_LOOK;
use crate::scene::korean_signs::station_font;
use crate::scene::stations::hall_stands::plain_halls;
use crate::scene::subway_entrances::entrances;
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Style {
    Blue,
    Lit,
    Dark,
}
#[derive(Clone, Debug)]
pub struct HubBoard {
    /// Korean and English names.
    pub stops: Vec<(String, String)>,
    pub number: Option<String>,
    pub style: Style,
    pub mark: &'static str,
    /// Blue board with the line in a disc and the words for the tracks (#4390).
    pub tracks: bool,
    /// The lit board of Chang-dong is dark with pale names (#4280).
    pub night: bool,
}

#[derive(serde::Deserialize)]
struct Photographed {
    names: HashMap<String, Vec<String>>,
}
static PHOTOGRAPHED: LazyLock<Photographed> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../data/hub-boards.json")).unwrap());

/// Geumjeong has boards of its own, see geumjeong_signs.rs. The hubs of the
/// boards that have not been photographed stand here, nearest first.
pub fn hub_board(line: &Line, code: &str, dir: f64, number: &str) -> Option<HubBoard> {
    let up = dir > 0.;
    let three = match line.code.get(..2) {
        Some("K3") => true,
        Some("K4") => false,
        _ => return None,
    };
    if code == "443" {
        return None;
    }
    let n = code.parse::<f64>().unwrap_or(f64::NAN);
    let style = match three {
        true if n < 319. => Style::Blue,
        true => Style::Lit,
        false if n >= 435. => Style::Blue,
        false if n <= 408. => Style::Dark,
        false => Style::Lit,
    };
    // Towards Daehwa and Oido no blue board has been photographed. The end of
    // the section is an estimate.
    let plain: &[&str] = match (style, three, up) {
        (Style::Blue, true, false) => &["대화"],
        (Style::Blue, true, true) => &["불광", "종로3가", "교대", "오금"],
        (Style::Blue, false, true) => &["안산", "오이도"],
        (Style::Blue, false, false) => &["사당", "서울역", "불암산"],
        (Style::Dark, _, true) => &["노원", "오이도"],
        (_, true, true) => &["종로3가", "충무로", "고속터미널", "교대", "수서", "오금"],
        (_, true, false) => &["교대", "고속터미널", "충무로", "종로3가", "불광", "구파발", "대화"],
        (_, false, true) => &["노원", "동대문", "서울역", "사당", "금정", "안산", "오이도"],
        (_, false, false) => &["사당", "서울역", "동대문", "노원", "진접"],
    };
    let place = |name: &str| line.stops.iter().position(|s| &*s.name == name);
    let here = line.stops.iter().position(|s| &*s.code == code);
    let route = if three { "K3" } else { "K4" };
    let photo = PHOTOGRAPHED.names.get(&format!("{route}/{code}{}", if up { '+' } else { '-' }));
    let names: Vec<&str> = match photo {
        Some(names) => names.iter().map(|n| &**n).collect(),
        None => plain.to_vec(),
    };
    // A hub already passed, or the station itself, is left out.
    let ahead = |i: usize| match here {
        Some(here) if up => i > here,
        Some(here) => i < here,
        None => up,
    };
    let mut stops: Vec<(String, String)> = names
        .into_iter()
        .filter_map(|name| match place(name) {
            Some(i) if name == "왕십리" || ahead(i) => Some((line.stops[i].name.to_string(), line.stops[i].en.to_string())),
            None if name == "왕십리" => Some((name.to_string(), "Wangsimni".to_string())),
            _ => None,
        })
        .collect();
    if photo.is_none() && stops.len() > 5 {
        stops.drain(2..stops.len() - 3);
    }
    if stops.is_empty() {
        // The last station names the way back: 4487 (Jinjeop), 4621 (Oido).
        let end = if up { line.stops.last() } else { line.stops.first() };
        let back = !WEB_LOOK && end.is_some_and(|s| s.code == code);
        return if back { hub_board(line, code, -dir, number) } else { None };
    }
    // Line 3 leaves the track number out. Photographs give 3 towards Seoul at the
    // surface stations with four tracks.
    let four = matches!(code, "444" | "448" | "456") && !up;
    let number = (style == Style::Blue && !three).then(|| if four { "3".to_string() } else { number.to_string() });
    // Wondang: photographed towards Ogeum. The other board is taken to match it.
    let tracks = three && code == "316" && (up || !plain_halls());
    let night = !three && code == "412";
    Some(HubBoard { stops, style, mark: if three { "3" } else { "4" }, number, tracks, night })
}

const PAPER: Ink = hex(0xfafaf7);
const NIGHT: Ink = hex(0x1d2126);

fn letters(p: &Pen, rail: bool, t: &str, [x, y, size, w]: [f64; 4], color: Ink, weight: u16) {
    p.set_font(Font::new(station_font(rail, t), weight, size));
    p.set_fill_style(color);
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.fill_text(t, x, y, w);
}

/// 1280 × 256. `to` is the side of the train as the reader sees it.
pub fn paint_hub_board(p: &Pen, board: &HubBoard, to: f64) {
    let &HubBoard { ref stops, ref number, style, mark, tracks, night } = board;
    let lit = style == Style::Lit;
    let dark = style == Style::Dark;
    let rail = style == Style::Blue;
    let hue = if lit && !night { NIGHT } else { PAPER };
    let text = |t: &str, at: [f64; 4], color: Ink, weight: u16| letters(p, rail, t, at, color, weight);
    let disc = |x: f64, r: f64| {
        p.set_fill_style(if mark == "3" { hex(0xee7a2d) } else { hex(0x2f86c6) });
        p.begin_path();
        p.arc(x, 128., r, 0., js::PI * 2.);
        p.fill();
        text(mark, [x, 133., r * 1.45, r * 1.4], if lit && mark == "3" { NIGHT } else { PAPER }, 700);
    };
    p.set_fill_style(match style {
        Style::Blue => hex(match tracks {
            true => 0x23356d,
            false if plain_halls() => 0x1c4ea0,
            // Greyer than the web's blue, which the board's own light makes vivid (#4384, #4467).
            false => 0x27498a,
        }),
        Style::Lit => hex(0x26282c),
        Style::Dark => hex(0x202225),
    });
    p.fill_rect(0., 0., 1280., 256.);
    // The names keep clear of `near` on the side of the train and `far` opposite.
    let (mut near, mut far) = (200., 50.);
    if lit {
        p.set_fill_style(hex(if night { 0x2a2d30 } else { 0xf3f3ef }));
        p.fill_rect(16., 16., 1248., 224.);
        disc(640. + to * 518., 86.);
        p.set_fill_style(hex(0x8f9193));
        p.fill_rect(640. + to * 412. - 1.5, 16., 3., 224.);
        near = 246.;
        far = 36.;
    } else {
        let x = 640. + to * 544.;
        p.set_stroke_style(hue);
        p.set_line_width(17.);
        p.begin_path();
        p.move_to(x - to * 62., 128.);
        p.line_to(x + to * 58., 128.);
        p.move_to(x + to * 8., 76.);
        p.line_to(x + to * 62., 128.);
        p.line_to(x + to * 8., 180.);
        p.stroke();
        if dark {
            disc(640. + to * 392., 66.);
            text("타는 곳", [640. - to * 220., 128., 104., 330.], hue, 700);
            text("Tracks", [640. - to * 480., 92., 48., 170.], hue, 500);
            text("乘车  のりば", [640. - to * 480., 160., 30., 170.], hue, 500);
            near = 330.;
            far = 610.;
        } else if tracks {
            disc(640. + to * 390., 62.);
            near = 340.;
            far = 330.;
            text("타는 곳", [640. - to * 470., 104., 84., 260.], hue, 700);
            text("Platform", [640. - to * 470., 184., 38., 260.], hue, 500);
        } else if let Some(number) = number {
            let q = 640. + to * 386.;
            p.set_line_width(6.);
            p.begin_path();
            p.round_rect(q - 62., 62., 124., 132., 20.);
            p.stroke();
            text(number, [q, 132., 112., 96.], hue, 700);
            near = 350.;
        }
    }
    let from = if to < 0. { near } else { far };
    let end = 1280. - if to < 0. { far } else { near };
    // White boards read from the nearest stop on either face, the others from the arrow.
    let mut row: Vec<_> = stops.iter().collect();
    if (!lit || night) && to > 0. {
        row.reverse();
    }
    let count = row.len() as f64;
    let size = match row.len() {
        6.. => 66.,
        5 => 72.,
        _ if dark => 70.,
        _ => 82.,
    };
    let space = match lit {
        true if row.len() < 6 => 46.,
        true => 26.,
        false => 36.,
    };
    let measure = |name: &str| js::max(2.4, name.encode_utf16().count() as f64);
    let sum = row.iter().fold(0., |s, stop| s + measure(&stop.0));
    let em = js::min(size, (end - from - space * count) / sum);
    // Spread what is left over evenly between the names.
    let pad = (end - from - em * sum) / count;
    let mut x = from;
    for (i, (name, en)) in row.into_iter().enumerate() {
        let w = measure(name) * em + pad;
        if i > 0 && !dark {
            text("·", [x, 100., em * 0.75, 30.], hue, 700);
        }
        text(name, [x + w / 2., 100., em, w - space * 0.6], hue, 700);
        text(en, [x + w / 2., 182., em * 0.44, w - 18.], hue, 500);
        x += w;
    }
}

/// Way out boards of the older metro sections: white with the exit numbers,
/// yellow with the words. Suyu (#20119, #24612).
pub fn way_out(line: &Line, code: &str) -> bool {
    code.parse::<u32>().is_ok_and(|n| match &*line.code {
        "K3" => (320..=349).contains(&n),
        "K4" => (413..=434).contains(&n),
        _ => false,
    })
}
pub fn exit_numbers(name: &str) -> Vec<u32> {
    let mut numbers: Vec<u32> = entrances()
        .filter(|e| e.station == name && !e.exit.is_empty() && e.exit.bytes().all(|c| c.is_ascii_digit()))
        .map(|e| e.exit.parse().unwrap())
        .collect();
    numbers.sort_unstable();
    numbers.dedup();
    numbers
}
/// 1024 × 256. `down` turns the arrow over a hall below the tracks.
pub fn paint_way_out(p: &Pen, name: &str, down: bool) {
    const INK: Ink = hex(0x1d2023);
    let mut list = exit_numbers(name);
    list.truncate(16);
    let count = list.len() as f64;
    let text = |t: &str, at: [f64; 4], weight: u16| letters(p, false, t, at, INK, weight);
    p.set_fill_style(hex(0x26282c));
    p.fill_rect(0., 0., 1024., 256.);
    p.set_fill_style(hex(0xf3f3ef));
    p.fill_rect(14., 14., 530., 228.);
    p.set_fill_style(hex(0xf4c81f));
    p.fill_rect(544., 14., 466., 228.);
    let k = if down { -1. } else { 1. };
    p.set_stroke_style(INK);
    p.set_line_width(20.);
    p.begin_path();
    p.move_to(92., 128. + 66. * k);
    p.line_to(92., 128. - 60. * k);
    p.move_to(42., 128. - 12. * k);
    p.line_to(92., 128. - 62. * k);
    p.line_to(142., 128. - 12. * k);
    p.stroke();
    // Up to three numbers stand in one row, more of them in two. The words
    // take the right end of the last row.
    let two = list.len() > 3;
    let per = if two { ((count + 1.6) / 2.).ceil() } else { count };
    let (wide, widest, largest) = if two { (348., 84., 38.) } else { (214., 92., 42.) };
    let step = js::min(widest, wide / js::max(1., per));
    let r = js::min(largest, step * 0.46);
    for (i, n) in list.iter().enumerate() {
        let i = i as f64;
        let x = 184. + step * (i % per + 0.5);
        let y = if two { 82. + (i / per).floor() * 92. } else { 128. };
        p.set_stroke_style(INK);
        p.set_line_width(4.);
        p.begin_path();
        p.arc(x, y, r, 0., js::PI * 2.);
        p.stroke();
        text(&n.to_string(), [x, y + 2., r * 1.2, r * 1.5], 700);
    }
    let from = if list.is_empty() {
        184.
    } else {
        let taken = count % per;
        184. + step * (if taken != 0. || two { taken } else { per }) + 8.
    };
    let room = js::min(if two { 150. } else { 134. }, 536. - from);
    let (y, size) = if two { (174., 46.) } else { (128., 50.) };
    text(if list.is_empty() { "출구" } else { "번 출구" }, [from + room / 2., y, size, room], 700);
    text("나가는 곳", [777., 96., 98., 420.], 700);
    text("Way Out", [700., 190., 48., 220.], 600);
    text("出口", [900., 190., 46., 120.], 600);
}
