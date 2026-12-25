//! `src/scene/stations/column-sheet.ts`.
use crate::canvas::{Ink, Pen, hex};
use crate::course::Platform;
use crate::lines::{Line, Stop};
use crate::scene::korean_signs::same;
use crate::scene::sign_readings::plate_reading;
use crate::scene::station_plaques::{Panel, arrow, pill, spread, text};
use crate::scene::stations::line_plaques::line_plaque;

// Name sheets bent round the wide columns of lines 3 and 4. Between 2018 and
// 2023 the Seoul Metro stations changed to sheets with a dotted route, where the
// arrow stands beyond the next stop. The KORAIL section past Jichuk kept a
// divided sheet with one arrow between the neighbours.
// Photographs in docs/seoul-line34-platforms.md.
pub fn column_sheet(line: &Line, st: &Platform) -> Option<Panel> {
    let tone = match &*line.code {
        "K3" => hex(0xe2703a),
        "K4" => hex(0x2c7fbd),
        _ => return None,
    };
    let code = &*st.stop.code;
    // The Gwacheon and Ansan lines carry blue KORAIL sheets.
    if st.outside || line.code == "K4" && code.parse::<u32>().is_ok_and(|n| n > 434) {
        return None;
    }
    // Anguk: the pale framed board of the walls lies flat on the square columns.
    if line.code == "K3" && code == "328" {
        return line_plaque(line, st).map(|board| Panel { width: 1.18, height: 1.18 * board.height / board.width, ..board });
    }
    let route = line.code != "K3" || code.parse::<u32>().is_ok_and(|n| n > 318);
    Some(Panel { bend: true, ..sheet(&st.stop, None, tone, route, 0.5) })
}
/// The same sheet lying flat on a pier.
pub fn pier_sheet(stop: &Stop, second: &'static str, tone: Ink) -> Panel {
    Panel { edge: Some(0x2c7fbd), enamel: true, ..sheet(stop, Some(second), tone, true, 0.84) }
}
fn sheet(stop: &Stop, second: Option<&'static str>, tone: Ink, route: bool, width: f64) -> Panel {
    let s = stop.clone();
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        let (black, grey, slate, line, sheet) = (hex(0x1c2025), hex(0x6f7173), hex(0x54565a), hex(0x3b3d41), hex(0xf4f4f6));
        let pick = |dotted: f64, cells: f64| if route { dotted } else { cells };
        let reading = |name: &str| plate_reading(&s.code, name).unwrap_or("undefined");
        let disc = |x: f64, y: f64, r: f64, n: &str| {
            pill(p, x - r, y - r, 2. * r, 2. * r, r, tone);
            text(p, n, x, y + r * 0.05, r * 1.05, r * 1.75, black, 600, false);
        };
        p.set_fill_style(tone);
        p.fill_rect(0., 0., 576., 768.);
        p.set_fill_style(sheet);
        p.fill_rect(17., 17., 542., 734.);
        disc(288., pick(118., 112.), pick(62., 74.), &s.code);
        // Short names are set wide.
        let name = if s.name.encode_utf16().count() < 4 { spread(&s.name, " ") } else { s.name.to_string() };
        // A second name in brackets lifts the first.
        let lift = if second.is_some() { 24. } else { 0. };
        if let Some(second) = second {
            text(p, second, 288., 292., 38., 492., black, 600, false);
        }
        text(p, &name, 288., pick(254., 268.) - lift, pick(94., 104.), 492., black, 700, false);
        let small = if route { black } else { slate };
        text(p, &s.en, 288., pick(328., 360.) + lift * 0.4, pick(44., 56.), 492., small, 600, false);
        text(p, reading(&s.name), 288., pick(376., 416.) + lift * 0.4, pick(28., 34.), 480., small, 500, false);
        p.set_fill_style(line);
        if route {
            for i in 0..37 {
                p.fill_rect(48. + i as f64 * 13., 476., 6., 4.);
            }
            pill(p, 275., 465., 26., 26., 13., line);
            pill(p, 280., 470., 16., 16., 8., sheet);
            if next.is_some() {
                arrow(p, 288. + side * 236., 478., side, 30., black);
            }
        } else {
            p.set_fill_style(tone);
            p.fill_rect(17., 460., 542., 11.);
            arrow(p, if prev.is_some() { 288. } else { 288. + side * 30. }, 590., side, 100., black);
        }
        for (stop, o) in [(prev, -side), (next, side)] {
            let Some(stop) = stop else { continue };
            let ahead = same(stop, next);
            let hue = if ahead { black } else { grey };
            if route {
                let x = 288. + o * 128.;
                pill(p, x - 7., 471., 14., 14., 7., hue);
                text(p, &stop.name, x, 550., 50., 230., hue, 600, false);
                text(p, &stop.en, x, 602., 27., 220., hue, 500, false);
                text(p, reading(&stop.name), x, 638., 20., 210., hue, 500, false);
            } else {
                let x = 288. + o * 170.;
                disc(x, 522., 34., &stop.code);
                text(p, &stop.name, x, 600., 50., 196., hue, 600, false);
                text(p, &stop.en, x, 650., 27., 196., hue, 600, false);
                text(p, reading(&stop.name), x, 688., 20., 190., hue, 500, false);
            }
        }
    };
    Panel::new(width, width * 0.667 / 0.5, 576., 768., paint)
}
