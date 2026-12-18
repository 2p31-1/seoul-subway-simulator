//! src/scene/stop-guide.ts
use super::korean_signs::station_font;
use crate::canvas::{hex, rgba, Align, Baseline, Font, Ink, Pen, Stack};
use crate::js;

const ARIAL: Stack = &["Arial", "sans-serif"];

#[derive(Clone, Debug, PartialEq)]
pub struct StopGuideState {
    pub word: &'static str,
    pub distance: String,
    pub red: bool,
    pub dim: bool,
}
// KRRI 2016-161, pp. 13–14, table 1-1-4. This is a visual indication.
// The game still handles stop acceptance and re-spotting in Simulation.
// https://www.codil.or.kr/filebank/original/RK/OTKCRK180694/OTKCRK180694.pdf#page=32
/// The web default of `entrance` is 20.
pub fn stop_guide_state(error: f64, open: f64, elapsed: f64, flash_error: bool, entrance: f64) -> Option<StopGuideState> {
    // The numeric row comes on at 20 m. Keep the overrun indication up
    // to the simulator's 1.25 m arrival window.
    if !error.is_finite() || error < -entrance || error > 1.25 {
        return None;
    }
    if error < -20. {
        return Some(StopGuideState {
            word: "진입",
            distance: String::new(),
            red: false,
            dim: false,
        });
    }
    let mm = js::round(error * 1000.);
    let word = if mm < -3000. {
        "진입"
    } else if mm < -400. {
        "미달"
    } else if mm > 400. {
        "초과"
    } else {
        "양호"
    };
    let error_lamp = word == "미달" || word == "초과";
    let unlocked = word == "양호" && open > 0.0001;
    let dim = (unlocked || error_lamp && flash_error) && elapsed % 1. >= 0.5;
    let distance = if js::abs(mm) <= 1000. {
        js::string(mm)
    } else {
        js::to_fixed(mm / 1000., 1) + "m"
    };
    let distance = if mm > 0. { format!("+{distance}") } else { distance };
    Some(StopGuideState {
        word,
        distance,
        red: error_lamp || unlocked,
        dim,
    })
}

// Dimensions of the wall plate and the free-standing EMU disc come from
// SR, 토목 일반, table 8-14 (한국철도공사). Applied as a shared approximation
// where a station-specific plate could not be verified.
// https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=260
pub fn stop_plate(p: &Pen, w: f64, h: f64, station: &str, count: f64, disc: bool, rail: bool) {
    p.set_text_baseline(Baseline::Middle);
    p.set_text_align(Align::Center);
    if disc {
        p.clear_rect(0., 0., w, h);
        for (r, color) in [(0.5, hex(0xfafafa)), (0.48, hex(0xd91222)), (0.295, hex(0xfafafa))] {
            p.set_fill_style(color);
            p.begin_path();
            p.arc(w / 2., h / 2., w * r, 0., js::PI * 2.);
            p.fill();
        }
        p.set_fill_style(hex(0x141719));
        p.set_font(Font::new(ARIAL, 700, w * 0.4));
        p.fill_text(&js::string(count), w / 2., h * 0.53, w * 0.45);
    } else if rail {
        p.set_fill_style(hex(0x008ecc));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(Ink::WHITE);
        p.set_font(Font::new(station_font(rail, station), 700, h * 0.16));
        p.fill_text(station, w / 2., h * 0.21, w * 0.82);
        p.set_font(Font::new(ARIAL, 700, h * 0.56));
        p.fill_text(&js::string(count), w / 2., h * 0.64, w * 0.69);
    } else {
        // Seoul council transportation committee, 2022-11-08, L944–946:
        // black ~300×500 mm board on lines 1–4. Shared urban-rail style here.
        // https://ms.smc.seoul.kr/record/recordView.do?key=66febf907df27571305e43ca9f65583f4c9854197dbfb4f82565f23569a0e030e375c1c595b1238b
        p.set_fill_style(hex(0x131618));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(hex(0xfafaf5));
        p.set_font(Font::new(ARIAL, 700, h * 0.61));
        p.fill_text(&js::string(count), w / 2., h * 0.527, w * 0.89);
        for top in [0., h * 0.81] {
            p.fill_rect(w * 0.474, top, w * 0.052, h * 0.19);
            p.fill_rect(w * 0.39, if top == 0. { h * 0.158 } else { h * 0.81 }, w * 0.22, h * 0.032);
        }
    }
}

pub fn stop_display(p: &Pen, w: f64, h: f64, state: Option<&StopGuideState>, bar: bool) {
    p.set_fill_style(hex(0x090e0e));
    p.fill_rect(0., 0., w, h);
    let Some(state) = state else { return };
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_fill_style(if !state.red {
        hex(0x41f760)
    } else if state.dim {
        hex(0x6b1814)
    } else {
        hex(0xff3520)
    });
    // The northbound Yongsan view shows a full-width green field above
    // signed millimetres. youtube.com/watch?v=vVKWyFbRGKY&t=4040s
    if bar && state.word == "양호" {
        p.fill_rect(w * 0.04, h * 0.055, w * 0.92, h * 0.53);
    } else {
        p.set_font(Font::new(station_font(true, state.word), 800, h * 0.5));
        p.fill_text(state.word, w / 2., h * 0.315, w * 0.92);
    }
    p.set_font(Font::new(&["monospace"], 700, h * 0.355));
    p.fill_text(&state.distance, w / 2., h * 0.816, w * 0.89);
    p.set_fill_style(rgba(0., 0., 0., 0.28));
    for x in js::upto(0., w, 5.) {
        p.fill_rect(x, 0., 1., h);
    }
    for y in js::upto(0., h, 5.) {
        p.fill_rect(0., y, w, 1.);
    }
}
