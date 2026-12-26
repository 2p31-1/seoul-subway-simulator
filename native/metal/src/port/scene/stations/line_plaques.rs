//! src/scene/stations/line-plaques.ts
use crate::canvas::{Ink, Outline, Pen, hex};
use crate::course::Platform;
use crate::js::{self, PI};
use crate::lines::{Line, Stop};
use crate::operators::{self, Operator, Slot};
use crate::scene::korean_signs::same;
use crate::scene::sign_readings::{plate_reading, reading};
use crate::scene::stations::column_sheet::pier_sheet;
use crate::scene::station_plaques::{arrow, pill, spread, text, Panel, INK, WHITE};

// Wall name boards of the lines 3 and 4 underground platforms. Seoul Metro
// lays a coloured strip along the whole wall and sets a white capsule over
// it. KORAIL hangs the capsule alone, with its strip under the ceiling.
// Sizes follow the 0.2 m tiles in the photographs of 325, 428 and 440.
struct Boards {
    metro: std::ops::RangeInclusive<u32>,
    /// Boards of another kind.
    not: &'static [&'static str],
    rail: &'static [&'static str],
    tone: u32,
}
// 339 has a high strip and 421 a renewed wall. The rest are in `board`.
const THIRD: Boards = Boards { metro: 320..=349, not: &["328", "329", "331", "335", "339"], rail: &["310", "312", "313", "315"], tone: 0xea7a35 };
const FOURTH: Boards =
    Boards { metro: 414..=434, not: &["421", "431"], rail: &["436", "437", "438", "439", "440", "441", "442"], tone: 0x2f94cf };

/// Framed boards of the renewed walls and of the 2010 and 2022 extensions.
struct Board {
    frame: u32,
    ground: u32,
    letters: u32,
    width: f64,
    height: f64,
}
const BLACK: u32 = 0x1c2025;
fn board(route: &str, code: &str) -> Option<Board> {
    let (frame, ground, letters, width, height) = match (route, code) {
        ("K3", "328") => (0xecebe6, 0xf7f7f8, BLACK, 1.66, 0.8),
        ("K3", "329") => (0xdc6a33, 0xf5f5f8, BLACK, 1.44, 1.02),
        ("K3", "331") => (0xdc6a33, 0xefeef6, BLACK, 1.66, 0.92),
        ("K3", "350") => (0xdc6a33, 0xf7f6f5, BLACK, 1.52, 0.9),
        // The letters set straight on the wall in 2010 have given way to boards (#33684, #33932).
        ("K3", "351" | "352") => (0xdc6a33, 0xf4f4f8, BLACK, 1.5, 1.05),
        ("K4", "405") => (0x1d1f22, 0x3f4247, 0xf4f5f6, 1.66, 1.),
        ("K4", "406") => (0x26282b, 0x7d828e, 0xf7f8fa, 2.1, 0.84),
        ("K4", "408") => (0x26282b, 0x6b7080, 0xf7f8fa, 1.66, 1.),
        ("K4", "413") => (0x3c93c4, 0xf6f5f3, BLACK, 1.5, 0.96),
        _ => return None,
    };
    Some(Board { frame, ground, letters, width, height })
}

/// Raised platforms whose capsule and strip stand on posts before the windows.
/// The strip goes on past the board for this far on either side.
pub const STRIP_REACH: f64 = 3.4;
pub fn window_strip(line: &str, code: &str) -> Option<u32> {
    (line == "K4" && matches!(code, "409" | "410" | "412")).then_some(FOURTH.tone)
}

pub fn line_plaque(line: &Line, st: &Platform) -> Option<Panel> {
    let windows = st.outside && window_strip(&line.code, &st.stop.code).is_some();
    // Dongjak: upright sheets on the steel piers between the windows (#1240, #2512, #33811).
    if line.code == "K4" && st.stop.code == "431" {
        return Some(pier_sheet(&st.stop, "(현충원)", hex(0x2c7fbd)));
    }
    if st.outside && !windows {
        return hung(line, &st.stop);
    }
    let boards = match &*line.code {
        "K3" => &THIRD,
        "K4" => &FOURTH,
        _ => return None,
    };
    let code = &*st.stop.code;
    let strip = windows || code.parse().is_ok_and(|n: u32| boards.metro.contains(&n)) && !boards.not.contains(&code);
    let tone = boards.tone;
    if line.code == "K4" && code == "435" {
        return Some(portrait(&st.stop));
    }
    // The renewed walls of the Ilsan line have no strip at all. Two orange wings
    // with rounded ends name the neighbours beside the capsule.
    let wings = line.code == "K3" && matches!(code, "311" | "317" | "318");
    if line.code == "K3" && code == "339" {
        return Some(printed(&st.stop, tone));
    }
    if let Some(board) = board(&line.code, code) {
        let mut panel = framed(&st.stop, hex(tone), board);
        // The two newest Line 3 walls have a row of light boxes above.
        if line.code == "K3" && matches!(code, "351" | "352") {
            panel.bands = vec![(3.6, 0.34, 0xfdfdfb)];
        }
        return Some(panel);
    }
    if !strip && !wings && !boards.rail.contains(&code) {
        return None;
    }
    let wide = strip || wings;
    let w = if wide { 2048. } else { 1024. };
    let digits = if line.code == "K3" { INK } else { WHITE };
    // The strip of these walls ends with the neighbouring names.
    let short = line.code == "K4" && matches!(code, "423" | "436");
    let bands = match () {
        _ if wings || short => vec![],
        _ if strip => vec![(2.49, 0.24, tone)],
        _ if line.code == "K4" => vec![(4.2, 0.3, 0x3d74b4)],
        _ => vec![(3.63, 0.26, tone)],
    };
    let stop = st.stop.clone();
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        let css = hex(tone);
        if strip {
            p.set_fill_style(css);
            p.fill_rect(0., 69., w, 118.);
            for (stop, o) in [(prev, -side), (next, side)] {
                let Some(stop) = stop else { continue };
                let x = 1024. + o * 782.;
                let tint = if same(stop, next) { WHITE } else { hex(0xf6dcc9) };
                pill(p, x - 190., 98., 60., 60., 30., WHITE);
                text(p, &stop.code, x - 160., 129., 28., 52., css, 600, false);
                text(p, &stop.name, x - 44., 129., 48., 158., tint, 600, false);
                text(p, &stop.en, x + 116., 110., 25., 146., tint, 600, false);
                text(p, reading(&stop.name), x + 116., 146., 19., 146., tint, 500, false);
            }
            if next.is_some() {
                arrow(p, 1024. + side * 545., 128., side, 46., WHITE);
            }
        }
        if wings {
            for (stop, o) in [(prev, -side), (next, side)] {
                let Some(stop) = stop else { continue };
                let ahead = same(stop, next);
                let tint = if ahead { INK } else { hex(0x8d4a2b) };
                p.save();
                // The wing stops short of the capsule along its own outline.
                p.begin_path();
                let left = o < 0.;
                let [near, far] = if left { [100., 0.] } else { [0., 100.] };
                p.round_rect(if left { 72. } else { 1376. }, 28., 600., 200., [near, far, far, near]);
                p.clip();
                p.set_fill_style(hex(0xe8703a));
                p.fill_rect(0., 0., 2048., 256.);
                pill(p, 500., -10., 1048., 276., 138., hex(0x5a4a42));
                pill(p, 508., -6., 1032., 268., 134., hex(0xdcdcda));
                p.restore();
                let x = 1024. + o * 700.;
                pill(p, x - 124., 68., 60., 60., 30., if ahead { WHITE } else { hex(0x6d6763) });
                text(p, &stop.code, x - 94., 99., 27., 50., if ahead { css } else { WHITE }, 600, false);
                text(p, &stop.name, x + 24., 98., 58., 160., tint, 600, false);
                text(p, &stop.en, x, 150., 26., 240., tint, 600, false);
                text(p, reading(&stop.name), x, 186., 22., 240., tint, 500, false);
                if ahead {
                    arrow(p, 1024. + o * 880., 128., o, 64., INK);
                }
            }
        }
        p.save();
        p.translate((w - 1024.) / 2., 0.);
        pill(p, 2., 2., 1020., 252., 126., css);
        pill(p, 25., 25., 974., 206., 103., hex(0xf1f1ef));
        pill(p, 52., 60., 136., 136., 68., css);
        text(p, &stop.code, 120., 130., 60., 116., digits, 600, false);
        let name = if stop.name.chars().count() > 4 { stop.name.to_string() } else { spread(&stop.name, "  ") };
        text(p, &name, 568., 86., 86., 640., INK, 600, false);
        text(p, &stop.en, 568., 152., 37., 640., INK, 600, false);
        text(p, reading(&stop.name), 568., 202., 31., 600., INK, 500, false);
        p.restore();
    };
    Some(Panel {
        bands,
        enamel: true,
        ..Panel::new(if wide { 4.16 } else { 2.08 }, 0.52, w, 256., paint)
    })
}

/// Seonbawi: an upright frame on the renewed white panels, with the station
/// above the rule and the direction of travel below it.
fn portrait(stop: &Stop) -> Panel {
    let stop = stop.clone();
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        let (blue, light, grey) = (hex(0x1f63ad), hex(0x4aa3dc), hex(0x55585b));
        p.set_fill_style(WHITE);
        p.fill_rect(0., 0., 528., 768.);
        p.set_fill_style(blue);
        p.fill_rect(10., 10., 508., 748.);
        p.set_fill_style(hex(0xf4f5f5));
        p.fill_rect(28., 28., 472., 442.);
        p.fill_rect(28., 488., 472., 252.);
        pill(p, 209., 58., 110., 110., 55., light);
        text(p, &stop.code, 264., 115., 48., 92., WHITE, 600, false);
        text(p, &spread(&stop.name, " "), 264., 252., 104., 400., INK, 600, false);
        text(p, &stop.en, 264., 344., 44., 400., INK, 600, false);
        text(p, reading(&stop.name), 264., 406., 36., 400., INK, 500, false);
        for (stop, o) in [(prev, -side), (next, side)] {
            let Some(stop) = stop else { continue };
            let x = 264. + o * 142.;
            let ahead = same(stop, next);
            let hue = if ahead { INK } else { grey };
            pill(p, x - 27., 518., 54., 54., 27., if ahead { blue } else { light });
            text(p, &stop.code, x, 546., 24., 46., WHITE, 600, false);
            text(p, &stop.name, x, 614., 44., 170., hue, 600, false);
            text(p, &stop.en, x, 656., 20., 170., hue, 600, false);
            text(p, first_reading(stop), x, 686., 18., 170., INK, 500, false);
        }
        if next.is_some() {
            arrow(p, 264., 600., side, 76., INK);
        }
    };
    Panel { edge: Some(0xd9dbdc), enamel: true, ..Panel::new(0.9, 1.31, 528., 768., paint) }
}

fn first_reading(stop: &Stop) -> &str {
    reading(&stop.name).split(' ').next().unwrap_or_default()
}
fn plain(name: &str) -> String {
    if name.chars().count() > 3 { name.to_string() } else { spread(name, " ") }
}

fn framed(stop: &Stop, tone: Ink, Board { frame, ground, letters, width, height }: Board) -> Panel {
    let px = 1024.;
    let py = js::round(px * height / width);
    let stop = stop.clone();
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        let u = py / 614.;
        let dark = letters == BLACK;
        let faint = hex(if dark { 0x7b7d82 } else { 0xc3c7cd });
        let line = hex(if dark { 0x77797d } else { letters });
        let (ground, letters) = (hex(ground), hex(letters));
        p.set_fill_style(hex(frame));
        p.fill_rect(0., 0., px, py);
        p.set_fill_style(ground);
        p.fill_rect(18., 18., px - 36., py - 36.);
        let wide = js::min(560., plain(&stop.name).chars().count() as f64 * 88. * u);
        let x = 560.;
        pill(p, x - wide / 2. - 106. * u, 62. * u, 84. * u, 84. * u, 42. * u, tone);
        text(p, &stop.code, x - wide / 2. - 64. * u, 106. * u, 36. * u, 72. * u, WHITE, 600, false);
        text(p, &plain(&stop.name), x, 106. * u, 98. * u, wide + 20., letters, 600, false);
        text(p, &stop.en, x, 190. * u, 46. * u, 640., letters, 600, false);
        let written = |name: &str| plate_reading(&stop.code, name).unwrap_or("undefined");
        text(p, written(&stop.name), x, 244. * u, 34. * u, 640., letters, 500, false);
        let y = 334. * u;
        p.set_fill_style(line);
        for i in 0..46 {
            p.fill_rect(112. + i as f64 * 17.4, y - 3., 10., 6.);
        }
        pill(p, 512. - 14., y - 14., 28., 28., 14., line);
        pill(p, 512. - 8., y - 8., 16., 16., 8., ground);
        if next.is_some() {
            arrow(p, 512. + side * 428., y, side, 58. * u, line);
        }
        for (stop, o) in [(prev, -side), (next, side)] {
            let Some(stop) = stop else { continue };
            let at = 512. + o * 238.;
            let hue = if same(stop, next) { letters } else { faint };
            pill(p, at - 12., y - 12., 24., 24., 12., line);
            text(p, &plain(&stop.name), at, 418. * u, 58. * u, 350., hue, 600, false);
            text(p, &stop.en, at, 476. * u, 30. * u, 350., hue, 600, false);
            text(p, written(&stop.name), at, 518. * u, 24. * u, 350., hue, 500, false);
        }
    };
    Panel { edge: Some(frame), enamel: true, ..Panel::new(width, height, px, py, paint) }
}

/// Express Bus Terminal: the names are printed straight on a high strip.
fn printed(stop: &Stop, tone: u32) -> Panel {
    let stop = stop.clone();
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        let css = hex(tone);
        p.set_fill_style(css);
        p.fill_rect(0., 0., 2048., 178.);
        pill(p, 612., 46., 86., 86., 43., WHITE);
        text(p, &stop.code, 655., 91., 36., 70., css, 600, false);
        text(p, &stop.name, 960., 91., 88., 480., WHITE, 600, false);
        text(p, &stop.en, 1360., 64., 40., 300., WHITE, 600, false);
        text(p, reading(&stop.name), 1360., 118., 28., 300., WHITE, 500, false);
        for (stop, o) in [(prev, -side), (next, side)] {
            let Some(stop) = stop else { continue };
            let x = 1024. + o * 800.;
            let tint = if same(stop, next) { WHITE } else { hex(0xf6dcc9) };
            text(p, &stop.name, x, 70., 56., 230., tint, 600, false);
            text(p, &stop.en, x, 128., 26., 230., tint, 600, false);
        }
        if next.is_some() {
            arrow(p, 1024. + side * 600., 91., side, 60., WHITE);
        }
    };
    // The band runs along the top of the wall, above the letters (#919, #28936).
    Panel { at: 3.6, enamel: true, bands: vec![(3.6, 0.36, tone)], ..Panel::new(4.16, 0.36, 2048., 178., paint) }
}

/// The blue board KORAIL hangs under the canopies from Geumjeong to Oido. The
/// neighbour behind the train is dimmed. The yellow bar folds up into a barb
/// at the end the train leaves by. Proportions follow the photographs of 443,
/// 446, 451, 453 and 455. The other stations share them.
/// Boards of the Gyeongui-Jungang and Gyeongchun lines whose numbers sit in
/// green discs. Boards seen elsewhere on these lines have open white rings.
/// 110, 119, 120, 123, 325, 335 and 336 have no legible photograph and follow
/// the green disc.
#[rustfmt::skip]
fn green_disc(route: &str, code: &str) -> bool {
    match route {
        "Kc" => matches!(
            code,
            "K110" | "K120" | "K121" | "K122" | "K123" | "K135" | "K136" | "K137" | "K315" | "K318" | "K319" | "K320" | "K322"
                | "K325" | "K328" | "K336" | "K337" | "P313"
        ),
        _ => matches!(code, "K117" | "K120" | "K121" | "P122" | "P123" | "P124"),
    }
}
/// Second names in brackets, as far as the photographs can be read.
fn second_name(code: &str) -> Option<&'static str> {
    Some(match code {
        "P124" => "(삼육대학교)",
        "P135" => "(제이드가든)",
        "P136" => "(엘리시안강촌)",
        "P140" => "(한림대)",
        "K333" => "(서영대학교)",
        "K334" => "(두원대학)",
        // Line 4 as photographed (#3891, #24627, #3553, #548).
        "448" => "(안산대학교)",
        "450" => "(서울예술대학교)",
        "451" => "(고대안산병원)",
        "455" => "(한국산업기술대)",
        _ => return None,
    })
}
/// Broken into two lines, here and beside its neighbours.
const MEDIA_CITY: &str = "디지털미디어시티";
fn hung(line: &Line, stop: &Stop) -> Option<Panel> {
    let north = matches!(&*line.code, "Kc" | "Kf");
    let number = stop.code.parse().unwrap_or(0);
    // Oksu has its own enamel boards.
    if if north { stop.code == "K114" } else { line.code != "K4" || !(443..=456).contains(&number) } {
        return None;
    }
    // The older boards leave the station number as an open ring.
    let open = if north { !green_disc(&line.code, &stop.code) } else { matches!(number, 443 | 453) };
    let second = second_name(&stop.code);
    let green = hex(0x1f9c86);
    let stop = stop.clone();
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        let ring = |v: &str, x: f64, y: f64, r: f64, tint: Ink, fill: Option<Ink>| {
            p.begin_path();
            p.arc(x, y, r, 0., PI * 2.);
            if let Some(fill) = fill {
                p.set_fill_style(fill);
                p.fill();
            }
            p.set_stroke_style(tint);
            p.set_line_width(2.4);
            p.stroke();
            text(p, v, x, y + 1., r * 0.82, r * 1.6, tint, 600, true);
        };
        let wide = |name: &str, gap: &str| if name.chars().count() == 2 { spread(name, gap) } else { name.to_string() };
        p.set_fill_style(hex(if north { 0x1a55ad } else { 0x134a9f }));
        p.fill_rect(0., 0., 960., 320.);
        // Names of four letters and more push the number to the left.
        let long = north && js::length(&stop.name) > 3;
        let y = if second.is_some() { 58. } else { 74. };
        let fill = if north { green } else { hex(0x3aa3d6) };
        ring(&stop.code, if long { 290. } else { 318. }, y - 2., 38., WHITE, (!open).then_some(fill));
        if stop.name == MEDIA_CITY {
            text(p, "디지털", 500., 45., 58., 330., WHITE, 700, true);
            text(p, "미디어시티", 500., 107., 58., 330., WHITE, 700, true);
        } else {
            let size = match second {
                Some(_) => 78.,
                None if long => 74.,
                None => 92.,
            };
            let (x, width) = if long { (500., 330.) } else { (486., 236.) };
            text(p, &wide(&stop.name, "  "), x, y, size, width, WHITE, 700, true);
        }
        let (at, large, small) = if second.is_some() { (161., 35., 29.) } else { (160., 41., 34.) };
        if let Some(second) = second {
            text(p, second, 480., 117., 34., 240., WHITE, 600, true);
        }
        text(p, &stop.en, 452., at, large, 232., WHITE, 600, true);
        text(p, first_reading(&stop), 624., 160., small, 96., WHITE, 500, true);
        for (stop, o) in [(prev, -side), (next, side)] {
            let Some(stop) = stop else { continue };
            let x = 480. + o * 352.;
            let tint = if same(stop, next) { WHITE } else { hex(0x5f83bb) };
            let reading = first_reading(stop);
            // Green discs stand before the neighbour's name, open rings above it.
            let beside = north && !open;
            if beside {
                ring(&stop.code, x - 76., 100., 24., tint, Some(if same(stop, next) { green } else { hex(0x19688f) }));
            } else {
                ring(&stop.code, x, 64., 24., tint, None);
            }
            let at = if beside { x + 22. } else { x };
            if stop.name == MEDIA_CITY {
                text(p, "디지털", at, if beside { 84. } else { 103. }, 28., 138., tint, 700, true);
                text(p, "미디어시티", at, if beside { 118. } else { 133. }, 28., 138., tint, 700, true);
            } else {
                let (y, width) = if beside { (102., 138.) } else { (116., 166.) };
                text(p, &wide(&stop.name, " "), at, y, 46., width, tint, 700, true);
            }
            text(p, &stop.en, x - if reading.is_empty() { 0. } else { 28. }, 160., 23., 112., tint, 500, true);
            text(p, reading, x + 58., 160., 20., 54., tint, 500, true);
        }
        p.save();
        p.translate(480., 207.);
        p.scale(side, 1.);
        p.set_fill_style(hex(0xf0b323));
        let bar = if next.is_some() { "M-456 0H456L412 48H384L406 17H-456Z" } else { "M-456 0H456V17H-456Z" };
        p.fill_path(&Outline::svg(bar));
        p.restore();
        operators::word(p, Operator::Rail, Slot::WordOnDark, [396., 250., 168., 44.], WHITE);
    };
    Some(Panel { edge: Some(0x53637a), ..Panel::new(2.4, 0.8, 960., 320., paint) })
}

/// Asan stands its boards by the railing, blue over a dark foot (55, 25520 and
/// 33425). 1.6 × 1.7 m is an estimate from the railing, taken as 1.1 m high.
pub fn standing_board(stop: &Stop) -> Panel {
    let stop = stop.clone();
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        let ring = |v: &str, x: f64, y: f64, r: f64, tint: Ink| {
            p.begin_path();
            p.arc(x, y, r, 0., PI * 2.);
            p.set_stroke_style(tint);
            p.set_line_width(3.);
            p.stroke();
            text(p, v, x, y + 1., r * 0.82, r * 1.6, tint, 600, true);
        };
        p.set_fill_style(hex(0x1260ad));
        p.fill_rect(0., 0., 768., 816.);
        ring(&stop.code, 148., 176., 50., WHITE);
        text(p, &spread(&stop.name, "  "), 420., 172., 176., 420., WHITE, 700, true);
        text(p, "(선문대)", 384., 334., 84., 330., WHITE, 600, true);
        p.set_fill_style(WHITE);
        p.fill_rect(104., 396., 560., 5.);
        p.fill_rect(358., 396., 5., 94.);
        text(p, &stop.en, 226., 448., 68., 230., WHITE, 600, true);
        text(p, first_reading(&stop), 460., 448., 48., 150., WHITE, 500, true);
        for (stop, o) in [(prev, -side), (next, side)] {
            let Some(stop) = stop else { continue };
            let x = 384. + o * 226.;
            let tint = if same(stop, next) { WHITE } else { hex(0x6fa0d2) };
            ring(&stop.code, x, 548., 32., tint);
            text(p, &spread(&stop.name, " "), x, 630., 74., 280., tint, 700, true);
            text(p, &stop.en, x, 688., 30., 240., tint, 500, true);
        }
        p.save();
        p.translate(384., 742.);
        p.scale(side * 0.78, 1.);
        p.set_fill_style(hex(0xf5b55a));
        let bar = if next.is_some() { "M-456 0H456L396 42H362L390 20H-456Z" } else { "M-456 0H456V20H-456Z" };
        p.fill_path(&Outline::svg(bar));
        p.restore();
    };
    Panel::new(1.6, 1.7, 768., 816., paint)
}
