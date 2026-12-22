//! `src/scene/stations/column-sheet.ts`.
use crate::canvas::{Pen, hex};
use crate::course::Platform;
use crate::lines::{Line, Stop};
use crate::scene::korean_signs::same;
use crate::scene::sign_readings::reading;
use crate::scene::station_plaques::{Panel, arrow, pill, spread, text};

// Name sheets bent round the wide columns of lines 3 and 4. The older ones
// close with two cells for the neighbours, as at Gupabal, Yeonsinnae, Hongje,
// Gyeongbokgung, Yaksu and Daechi. The renewed ones draw a dotted route, as at
// Dongnimmun, Jongno 3-ga, Euljiro 3-ga, Gireum, Hansung University and
// Myeongdong. The arrow stands beside the next stop. Photographs in
// docs/seoul-line34-platforms.md.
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
    let route = matches!((&*line.code, code), ("K3", "313" | "326" | "329" | "330") | ("K4", "417" | "419" | "424"));
    let s = st.stop.clone();
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        let (black, grey, slate, line, sheet) = (hex(0x1c2025), hex(0x6f7173), hex(0x54565a), hex(0x3b3d41), hex(0xf4f4f6));
        let pick = |dotted: f64, cells: f64| if route { dotted } else { cells };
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
        text(p, &name, 288., pick(254., 268.), pick(94., 104.), 492., black, 700, false);
        let small = if route { black } else { slate };
        text(p, &s.en, 288., pick(328., 360.), pick(44., 56.), 492., small, 600, false);
        text(p, reading(&s.name), 288., pick(376., 416.), pick(28., 34.), 480., small, 500, false);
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
            p.fill_rect(17., 466., 542., 4.);
            p.fill_rect(286., 466., 4., 285.);
        }
        for (stop, o) in [(prev, -side), (next, side)] {
            let Some(stop) = stop else { continue };
            let ahead = same(stop, next);
            let x = 288. + o * pick(128., 136.);
            if route {
                let hue = if ahead { black } else { grey };
                pill(p, x - 7., 471., 14., 14., 7., hue);
                text(p, &stop.name, x, 550., 50., 230., hue, 600, false);
                text(p, &stop.en, x, 602., 27., 220., hue, 500, false);
                text(p, reading(&stop.name), x, 638., 20., 210., hue, 500, false);
            } else {
                let ink = hex(0x45474b);
                disc(x - if ahead { side * 46. } else { 0. }, 534., 43., &stop.code);
                if ahead {
                    arrow(p, x + side * 62., 534., side, 66., black);
                }
                text(p, &stop.name, x, 624., 54., 238., black, 600, false);
                text(p, &stop.en, x, 678., 31., 236., ink, 600, false);
                text(p, reading(&stop.name), x, 718., 22., 230., ink, 500, false);
            }
        }
    };
    Some(Panel { bend: true, ..Panel::new(0.5, 0.667, 576., 768., paint) })
}
