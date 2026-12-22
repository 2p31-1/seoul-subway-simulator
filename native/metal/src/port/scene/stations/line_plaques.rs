//! src/scene/stations/line-plaques.ts
use crate::canvas::{hex, Pen};
use crate::course::Platform;
use crate::lines::{Line, Stop};
use crate::scene::korean_signs::same;
use crate::scene::sign_readings::reading;
use crate::scene::station_plaques::{arrow, pill, spread, text, Panel, INK, WHITE};

// Wall name boards of the lines 3 and 4 underground platforms. Seoul Metro
// lays a coloured strip along the whole wall and sets a white capsule over
// it. KORAIL hangs the capsule alone, with its strip under the ceiling.
// Sizes follow the 0.2 m tiles in the photographs of 325, 428 and 440.
struct Boards {
    metro: std::ops::RangeInclusive<u32>,
    /// Boards of another kind.
    not: [&'static str; 2],
    rail: &'static [&'static str],
    tone: u32,
}
// 339 has a high strip, 413 a framed board and 421 a renewed wall.
const THIRD: Boards = Boards { metro: 320..=352, not: ["335", "339"], rail: &["310", "312", "313", "315"], tone: 0xea7a35 };
const FOURTH: Boards =
    Boards { metro: 414..=434, not: ["421", "431"], rail: &["436", "437", "438", "439", "440", "441", "442"], tone: 0x2f94cf };

pub fn line_plaque(line: &Line, st: &Platform) -> Option<Panel> {
    let boards = match &*line.code {
        "K3" => &THIRD,
        "K4" => &FOURTH,
        _ => return None,
    };
    let code = &*st.stop.code;
    if st.outside {
        return None;
    }
    let strip = code.parse().is_ok_and(|n: u32| boards.metro.contains(&n)) && !boards.not.contains(&code);
    if !strip && !boards.rail.contains(&code) {
        return None;
    }
    let w = if strip { 2048. } else { 1024. };
    let tone = boards.tone;
    let digits = if line.code == "K3" { INK } else { WHITE };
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
        p.save();
        p.translate((w - 1024.) / 2., 0.);
        pill(p, 2., 2., 1020., 252., 126., css);
        pill(p, 25., 25., 974., 206., 103., hex(0xf1f1ef));
        pill(p, 52., 60., 136., 136., 68., css);
        text(p, &stop.code, 120., 130., 60., 116., digits, 600, false);
        let wide = if stop.name.chars().count() > 4 { stop.name.to_string() } else { spread(&stop.name, "  ") };
        text(p, &wide, 568., 86., 86., 640., INK, 600, false);
        text(p, &stop.en, 568., 152., 37., 640., INK, 600, false);
        text(p, reading(&stop.name), 568., 202., 31., 600., INK, 500, false);
        p.restore();
    };
    Some(Panel {
        bands: vec![if strip { (2.49, 0.24, tone) } else { (3.63, 0.26, tone) }],
        enamel: true,
        ..Panel::new(if strip { 4.16 } else { 2.08 }, 0.52, w, 256., paint)
    })
}
