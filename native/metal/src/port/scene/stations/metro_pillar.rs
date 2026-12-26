//! `src/scene/stations/metro-pillar.ts`.
use crate::canvas::{Pen, hex};
use crate::course::Platform;
use crate::js;
use crate::lines::{Line, Stop};
use crate::scene::korean_signs::same;
use crate::scene::sign_readings::{plate_reading, readings};
use crate::scene::station_plaques::{INK, Panel, WHITE, arrow, pill, spread, text};

// Name sheets on the columns of Lines 5 and 6. Commons and trip photographs
// of 527, 531, 534 and 543 show a white sheet in a violet frame, those of
// 623, 629, 630 and 635 an orange one in a black frame. The names of 610 and
// 628 changed later, and both have white sheets with a dotted line.
fn kana(name: &str) -> &'static str {
    readings(name).unwrap_or("")
}
fn spaced(name: &str) -> String {
    if js::length(name) == 2 { spread(name, "  ") } else { name.to_owned() }
}

fn violet(p: &Pen, stop: &Stop, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
    let hue = hex(0x4b2e83);
    p.set_fill_style(hue);
    p.fill_rect(0., 0., 614., 512.);
    p.set_fill_style(hex(0xf6f5f3));
    p.fill_rect(13., 13., 588., 486.);
    let long = js::length(&stop.name) > 4;
    let x = if long { 345. } else { 332. };
    pill(p, 54., 92., 86., 86., 43., hue);
    text(p, &stop.code, 97., 136., if js::length(&stop.code) > 3 { 30. } else { 40. }, 72., WHITE, 600, false);
    text(p, &spaced(&stop.name), x, 134., 86., if long { 410. } else { 330. }, INK, 600, false);
    text(p, &stop.en, x, 212., 40., 410., INK, 600, false);
    let written = |name: &str| plate_reading(&stop.code, name).unwrap_or_default();
    text(p, written(&stop.name), x, 262., 31., 410., INK, 500, false);
    p.set_fill_style(hue);
    p.fill_rect(13., 326., 588., 3.);
    for (stop, o) in [(prev, -side), (next, side)] {
        let Some(stop) = stop else { continue };
        let c = if same(stop, next) { INK } else { hex(0x77747c) };
        let at = 307. + o * 182.;
        text(p, &stop.name, at, 376., 50., 212., c, 600, false);
        text(p, &stop.en, at, 422., 28., 206., c, 600, false);
        text(p, written(&stop.name), at, 458., 20., 200., c, 500, false);
    }
    if next.is_some() {
        arrow(p, 307., 396., side, 74., INK);
    }
}

fn orange(p: &Pen, stop: &Stop, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
    let black = hex(0x22201f);
    p.set_fill_style(black);
    p.fill_rect(0., 0., 384., 522.);
    p.set_fill_style(hex(0xc9731d));
    p.fill_rect(8., 14., 368., 494.);
    let ring = |value: &str, x: f64, y: f64, r: f64, c| {
        p.begin_path();
        p.arc(x, y, r, 0., js::PI * 2.);
        p.set_stroke_style(c);
        p.set_line_width(2.4);
        p.stroke();
        text(p, value, x, y + 1., r * 0.94, r * 1.7, c, 600, false);
    };
    ring(&stop.code, 192., 68., 43., WHITE);
    if !super::k6_survey::pillar_names(p, stop) {
        text(p, &spaced(&stop.name), 192., 164., if js::length(&stop.name) > 5 { 50. } else { 72. }, 346., WHITE, 600, false);
        text(p, &stop.en, 192., 226., 38., 340., WHITE, 600, false);
    }
    text(p, kana(&stop.name), 192., 276., 30., 330., WHITE, 500, false);
    p.set_fill_style(black);
    p.fill_rect(8., 308., 368., 4.);
    p.fill_rect(190., 308., 4., 200.);
    for (stop, o) in [(prev, -side), (next, side)] {
        let Some(stop) = stop else { continue };
        let c = if same(stop, next) { WHITE } else { hex(0xf0cf9d) };
        let x = 192. + o * 92.;
        ring(&stop.code, x, 346., 25., c);
        text(p, &spaced(&stop.name), x, 404., 42., 168., c, 600, false);
        text(p, &stop.en, x, 445., 25., 166., c, 600, false);
        text(p, kana(&stop.name), x, 480., 20., 162., c, 500, false);
    }
    if next.is_some() {
        arrow(p, 192. + side * 152., 346., side, 38., WHITE);
    }
}

fn dotted(p: &Pen, stop: &Stop, side: f64, prev: Option<&Stop>, next: Option<&Stop>) {
    let grey = hex(0x6a6568);
    p.set_fill_style(hex(0x22201f));
    p.fill_rect(0., 0., 400., 560.);
    p.set_fill_style(WHITE);
    p.fill_rect(6., 14., 388., 532.);
    pill(p, 34., 66., 62., 62., 31., hex(0xd0632b));
    text(p, &stop.code, 65., 98., 29., 54., WHITE, 600, false);
    text(p, "응  암", 206., 96., 70., 190., INK, 600, false);
    text(p, "(서울기독대학교)", 206., 160., 35., 276., INK, 600, false);
    text(p, "Eungam", 206., 216., 34., 260., INK, 600, false);
    text(p, "(Seoul Christian Univ.)", 206., 250., 22., 260., INK, 500, false);
    text(p, kana(&stop.name), 206., 284., 24., 260., INK, 500, false);
    p.set_stroke_style(grey);
    p.set_line_width(2.);
    p.set_line_dash(&[4., 4.]);
    p.begin_path();
    p.move_to(44., 390.);
    p.line_to(356., 390.);
    p.stroke();
    p.set_line_dash(&[]);
    pill(p, 188., 378., 24., 24., 12., grey);
    pill(p, 191., 381., 18., 18., 9., WHITE);
    // Trains enter the loop from Saejeol, which is not the stop before in the list.
    let names = |stop: &Stop| (stop.name.to_string(), stop.en.to_string());
    let from = prev.map_or_else(|| ("새절".to_owned(), "Saejeol".to_owned()), names);
    for (stop, o, ahead) in [(Some(from), -side, false), (next.map(names), side, true)] {
        let Some((name, en)) = stop else { continue };
        let c = if ahead { INK } else { grey };
        let x = 200. + o * 104.;
        pill(p, x - 5., 385., 10., 10., 5., c);
        text(p, &name, x, 432., 36., 130., c, 600, false);
        text(p, &en, x, 466., 20., 130., c, 500, false);
        text(p, kana(&name), x, 490., 14., 130., c, 500, false);
    }
    if next.is_some() {
        arrow(p, 200. + side * 160., 390., side, 30., INK);
    }
}

pub fn metro_pillar(line: &Line, st: &Platform) -> Option<Panel> {
    let stop = st.stop.clone();
    let bend = |panel: Panel| Some(Panel { bend: true, ..panel });
    match (&*line.code, &*stop.code) {
        ("K6", "610") => bend(Panel::new(0.5, 0.7, 400., 560., move |p, side, prev, next| dotted(p, &stop, side, prev, next))),
        ("K6", "647") if !crate::material::WEB_LOOK => Some(super::k6_end::column_board(stop)),
        // Sinnae has its own boards, and the Hanam extension no such sheet.
        ("K6", "648") => None,
        // A dark plate above the sheet, with an arrow to the left, points the way to Line 1 at Dongmyo
        // (1233, 2079). Its size is an estimate.
        ("K6", "636") if !crate::material::WEB_LOOK => bend(Panel::new(0.5, 0.68 * 632. / 522., 384., 632., move |p, side, prev, next| {
            p.set_fill_style(hex(0x1d2640));
            p.fill_rect(0., 0., 384., 110.);
            arrow(p, 28., 60., -1., 36., WHITE);
            text(p, "1호선 갈아타는 곳", 214., 42., 40., 320., WHITE, 600, false);
            text(p, "Transfer To Line 1   1號線 換乘", 214., 84., 22., 320., WHITE, 500, false);
            p.save();
            p.translate(0., 110.);
            orange(p, &stop, side, prev, next);
            p.restore();
        })),
        ("K6", _) => bend(Panel::new(0.5, 0.68, 384., 522., move |p, side, prev, next| orange(p, &stop, side, prev, next))),
        (line, code) if line.starts_with("K5") && !code.parse::<u32>().is_ok_and(|n| n > 553) => {
            bend(Panel::new(0.6, 0.5, 614., 512., move |p, side, prev, next| violet(p, &stop, side, prev, next)))
        }
        _ => None,
    }
}
