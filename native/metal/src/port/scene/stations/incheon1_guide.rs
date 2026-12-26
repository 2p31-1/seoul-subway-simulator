//! Hanging direction and exit boards of the underground part of Incheon Line 1.
use crate::canvas::{Align, Baseline, Font, canvas_map, css};
use crate::course::Platform;
use crate::js::{self, PI};
use crate::lines::Stop;
use crate::material::{Mat, mat};
use crate::scene::geometry::Batch;
use std::sync::Arc;

pub(super) fn seoul(weight: u16, size: f64) -> Font {
    Font::new(&["Seoul", "sans-serif"], weight, size)
}
/// Platforms still to come, in the order they are reached.
pub(super) fn way<'a>(stations: &'a [Platform], st: &Platform, near: bool) -> Vec<&'a Platform> {
    let i = stations.iter().position(|s| s.stop.code == st.stop.code && s.d == st.d).unwrap_or(0);
    if near { stations[i + 1..].iter().collect() } else { stations[..i].iter().rev().collect() }
}

/// Bakchon to Dongmak opened in 1999 and kept their plain grey boxes.
pub fn early(st: &Platform) -> bool {
    ("I112"..="I132").contains(&&*st.stop.code)
}
/// The next stop, the hubs some boards add and the end of the line, or none at
/// the last station (4352 at I107, 4302 at I134, 4306 at I138; the others name
/// two stations).
pub fn heading<'a>(stations: &'a [Platform], st: &Platform, near: bool) -> Vec<&'a Stop> {
    let way = way(stations, st, near);
    let north = way.last().is_some_and(|s| s.stop.code == "I107");
    let code = &*st.stop.code;
    let hubs: &[&str] = if code <= "I109" && !north {
        &["I110", "I120"]
    } else if north && (code.contains("I134") || code.contains("I138")) {
        &["I120"]
    } else {
        &[]
    };
    let last = way.len().saturating_sub(1);
    way.iter().enumerate().filter(|(n, s)| *n == 0 || *n == last || hubs.contains(&&*s.stop.code)).map(|(_, s)| &s.stop).collect()
}
/// 1999: a deep grey box with two names and no arrow (4291, 4294, 4297, 4281,
/// 4287). Later stations: a slim dark hanger whose arrow points to the doors,
/// with a small lift sign at the other end (4302, 4303, 4304, 4306, 6592). The
/// names always read from the next stop to the end of the line.
pub fn incheon1_guide(b: &Batch, st: &Platform, near: bool, right: bool) -> Mat {
    let c = &b.course;
    let old = early(st);
    let name = format!("Incheon 1 guide {} {} {near} {}", st.stop.code, c.dir, old || right);
    let key = mat(&name);
    if b.kit.has(key) {
        b.own_sign(key);
        return key;
    }
    let (w, h) = if old { (1024., 265.) } else { (1536., 191.) };
    let map = canvas_map(w, h, |p, w, h| {
        p.set_fill_style(css(if old { "#686a6d" } else { "#2b2b31" }));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(css("#ffffff"));
        p.set_stroke_style(css("#ffffff"));
        p.set_text_baseline(Baseline::Middle);
        p.set_text_align(Align::Left);
        let stops = heading(&c.stations, st, near);
        // The names take the room between `lo` and `hi`, set against the arrow.
        let lay = |lo: f64, hi: f64, most: f64, end: bool| {
            let names: Vec<(&str, &str)> =
                if stops.is_empty() { vec![super::ki1_survey::last_stop(&st.stop.code)] } else { stops.iter().map(|s| (&*s.name, &*s.en)).collect() };
            let share: Vec<f64> = names.iter().map(|(s, _)| js::max(2.4, js::length(s) as f64) + 0.55).collect();
            let all: f64 = share.iter().sum();
            let unit = js::min(most, (hi - lo) / all);
            let mut x = if end { hi - all * unit } else { lo };
            for ((name, en), share) in names.into_iter().zip(share) {
                let room = share * unit - unit * 0.35;
                p.set_font(seoul(600, unit * 0.94));
                p.fill_text(name, x, h * 0.4, room);
                p.set_font(seoul(500, js::max(22., unit * 0.4)));
                p.fill_text(en, x, h * 0.72, room);
                x += share * unit;
            }
        };
        if old {
            return lay(70., w - 40., 100., false);
        }
        let from = |u: f64| if right { w - u } else { u };
        let k = if right { 1. } else { -1. };
        if !stops.is_empty() {
            let x = from(92.);
            p.set_line_width(12.);
            p.begin_path();
            p.move_to(x - k * 44., h / 2.);
            p.line_to(x + k * 44., h / 2.);
            p.move_to(x + k * 6., h / 2. - 39.);
            p.line_to(x + k * 45., h / 2.);
            p.line_to(x + k * 6., h / 2. + 39.);
            p.stroke();
        }
        if right { lay(230., w - 170., 72., true) } else { lay(170., w - 230., 72., false) }
        let x = from(w - 100.);
        p.set_line_width(5.);
        p.stroke_rect(x - 42., h / 2. - 46., 84., 84.);
        p.stroke_rect(x - 26., h / 2. - 22., 52., 46.);
        p.begin_path();
        for o in [-12., 12.] {
            p.move_to(x + o, h / 2. - 28.);
            p.line_to(x + o, h / 2. - 39.);
        }
        p.stroke();
        for o in [-13., 0., 13.] {
            p.begin_path();
            p.arc(x + o, h / 2. - 11., 4., 0., PI * 2.);
            p.fill();
            p.fill_rect(x + o - 4., h / 2. - 5., 8., 22.);
        }
    });
    b.kit.sign(&name, &Arc::new(map), 0.92);
    b.own_sign(key);
    key
}
/// Amber exit board of 1999 with its arrow in front (#23123, #18938). The
/// boards at Bupyeong and Bupyeong-gu Office also name the other line and stay
/// with the common one.
pub fn incheon1_exit(b: &Batch, st: &Platform) -> Option<Mat> {
    const NAME: &str = "Incheon 1 exit";
    if !early(st) || matches!(&*st.stop.code, "I118" | "I120") {
        return None;
    }
    let key = mat(NAME);
    if !b.kit.has(key) {
        let map = canvas_map(640., 208., |p, w, h| {
            p.set_fill_style(css("#eea51c"));
            p.fill_rect(0., 0., w, h);
            p.set_stroke_style(css("#25221d"));
            p.set_fill_style(css("#25221d"));
            p.set_line_width(24.);
            p.begin_path();
            p.move_to(100., 176.);
            p.line_to(100., 48.);
            p.move_to(48., 98.);
            p.line_to(100., 44.);
            p.line_to(152., 98.);
            p.stroke();
            p.set_text_align(Align::Left);
            p.set_text_baseline(Baseline::Middle);
            p.set_font(seoul(700, 100.));
            p.fill_text("나가는 곳", 196., 76., 404.);
            p.set_font(seoul(600, 48.));
            p.fill_text("Way Out", 200., 160., 220.);
            p.set_font(seoul(500, 44.));
            p.fill_text("出 口", 470., 160., 120.);
        });
        b.kit.sign(NAME, &Arc::new(map), 0.92);
    }
    b.own_sign(key);
    Some(key)
}
