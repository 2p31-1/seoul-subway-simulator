//! Hanging boards of the Seohae Line.
use super::incheon1_guide::{seoul, way};
use crate::canvas::{Align, Baseline, Ink, Pen, canvas_map, css};
use crate::course::Platform;
use crate::js::{self, PI};
use crate::lines::Stop;
use crate::material::{Mat, mat};
use crate::scene::geometry::Batch;
use std::sync::Arc;

/// The next stop, the hubs beyond it and the end of the line, or none at the
/// end. The boards name the hubs between those two (4448, 4450, 4446).
pub fn ahead<'a>(stations: &'a [Platform], st: &Platform, near: bool) -> Vec<&'a Stop> {
    let way = way(stations, st, near);
    let last = way.len().saturating_sub(1);
    let hub = |s: &Platform| matches!(&*s.stop.name, "김포공항" | "대곡" | "초지");
    way.iter().enumerate().filter(|(n, s)| *n == 0 || *n == last || hub(s)).map(|(_, s)| &s.stop).collect()
}
/// A shaft and the head at its end.
fn arrow(p: &Pen, shaft: [[f64; 2]; 2], head: [[f64; 2]; 3]) {
    p.begin_path();
    p.move_to(shaft[0][0], shaft[0][1]);
    p.line_to(shaft[1][0], shaft[1][1]);
    p.move_to(head[0][0], head[0][1]);
    p.line_to(head[1][0], head[1][1]);
    p.line_to(head[2][0], head[2][1]);
    p.stroke();
}
fn sign(b: &Batch, name: &str, w: f64, h: f64, draw: impl FnOnce(&Pen, f64, f64)) -> Mat {
    let key = mat(name);
    if !b.kit.has(key) {
        b.kit.sign(name, &Arc::new(canvas_map(w, h, draw)), 0.92);
    }
    b.own_sign(key);
    key
}
/// Navy hanger with an arrow towards the doors, the line roundel beside it and
/// the stops in the order they are reached.
pub fn seohae_guide(b: &Batch, st: &Platform, near: bool, right: bool) -> Mat {
    let c = &b.course;
    sign(b, &format!("Seohae guide {} {} {near} {right}", st.stop.code, c.dir), 1280., 246., |p, w, h| {
        let from = |u: f64| if right { w - u } else { u };
        let k = if right { 1. } else { -1. };
        let m = h / 2.;
        let white = css("#ffffff");
        p.set_fill_style(css("#1c2550"));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(white);
        p.set_text_align(Align::Center);
        p.set_text_baseline(Baseline::Middle);
        let stops = super::ki_survey::board(&c.stations, st, ahead(&c.stations, st, near));
        if stops.is_empty() {
            p.set_font(seoul(700, 104.));
            p.fill_text("내리는 곳", w / 2., 98., None);
            p.set_font(seoul(500, 46.));
            p.fill_text("Arrivals", w / 2., 190., None);
            return;
        }
        p.set_stroke_style(white);
        p.set_line_width(17.);
        let x = from(94.);
        arrow(p, [[x - k * 58., m], [x + k * 56., m]], [[x + k * 2., m - 56.], [x + k * 58., m], [x + k * 2., m + 56.]]);
        p.set_fill_style(css("#8cc63f"));
        p.begin_path();
        p.arc(from(258.), m, 82., 0., PI * 2.);
        p.fill();
        p.set_fill_style(white);
        p.set_font(seoul(700, 48.));
        p.fill_text("서해선", from(258.), m - 6., 150.);
        p.set_font(seoul(500, 19.));
        p.fill_text("Seohae Line", from(258.), m + 34., 130.);
        // Longer names take a wider share.
        let share: Vec<f64> = stops.iter().map(|s| js::max(2.3, js::length(&s.name) as f64) + 0.5).collect();
        let lead = super::ki_survey::says_platform(st, stops[0]);
        if lead {
            p.set_font(seoul(700, 84.));
            p.fill_text("타는 곳", from(1118.), 98., 270.);
            p.set_font(seoul(500, 40.));
            p.fill_text("Platforms", from(1118.), 186., 270.);
        }
        let unit = js::min(112., if lead { 600. } else { 900. } / share.iter().sum::<f64>());
        let mut left = 360.;
        for (s, share) in stops.iter().zip(share) {
            let room = share * unit;
            let at = from(left + room / 2.);
            left += room;
            p.set_font(seoul(700, js::min(96., unit * 0.94)));
            p.fill_text(&s.name, at, 98., room - 10.);
            p.set_font(seoul(500, js::min(44., unit * 0.45)));
            p.fill_text(&s.en, at, 186., room - 12.);
        }
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    Ahead,
    Left,
    Right,
}
/// Yellow exit board of the stations without a transfer. Far from the stairs
/// it is long and points ahead (390, 955), beside them short and points to the
/// flight along the wall (19295, 513).
pub fn seohae_exit(b: &Batch, st: &Platform, way: Way) -> Option<Mat> {
    if let Some(key) = super::ki_south::exit(b, st, way).or_else(|| super::ki_survey::exit(b, st, way)) {
        return Some(key);
    }
    if !matches!(&*st.stop.code, "S17" | "S18" | "S19" | "S20" | "S22" | "S23" | "S24" | "S25" | "S27" | "S28") {
        return None;
    }
    let long = way == Way::Ahead;
    Some(sign(b, &format!("Seohae exit {way:?}"), if long { 1200. } else { 760. }, 204., |p, w, h| {
        p.set_fill_style(css("#f3bd12"));
        p.fill_rect(0., 0., w, h);
        let (x, to) = if way == Way::Left { (104., -1.) } else { (w - 104., 1.) };
        let m = h / 2.;
        p.set_stroke_style(css("#26241f"));
        p.set_fill_style(css("#26241f"));
        p.set_line_width(17.);
        if long {
            arrow(p, [[x, 164.], [x, 44.]], [[x - 48., 92.], [x, 42.], [x + 48., 92.]]);
        } else {
            arrow(p, [[x - to * 62., m], [x + to * 56., m]], [[x + to * 8., m - 50.], [x + to * 58., m], [x + to * 8., m + 50.]]);
        }
        let c = if long { w / 2. } else { w / 2. - to * 78. };
        p.set_text_align(Align::Center);
        p.set_text_baseline(Baseline::Middle);
        p.set_font(seoul(700, 84.));
        p.fill_text("나가는 곳", c, 78., 440.);
        p.set_font(seoul(500, 42.));
        p.fill_text("Way out  出口", c, 156., 440.);
    }))
}

const TEAL: &str = "#77c4a3";
const LIME: &str = "#8cc63f";
fn disc(p: &Pen, x: f64, y: f64, r: f64, color: &str, ink: Ink, lines: &[&str]) {
    p.set_fill_style(css(color));
    p.begin_path();
    p.arc(x, y, r, 0., PI * 2.);
    p.fill();
    p.set_fill_style(ink);
    p.set_text_align(Align::Center);
    p.set_font(seoul(700, r * if lines.len() > 1 { 0.5 } else { 0.56 }));
    for (i, t) in lines.iter().enumerate() {
        p.fill_text(t, x, y + (i as f64 - (lines.len() as f64 - 1.) / 2.) * r * 0.56, r * 1.75);
    }
}
/// Navy board across an island at Daegok: each half points to the line on its
/// own edge (43381). The photograph shows the southbound island; the names for
/// the other direction follow the ends of both lines. `right`: the Seohae Line
/// runs on the reader's right.
pub fn daegok_board(b: &Batch, st: &Platform, near: bool, right: bool) -> Mat {
    let c = &b.course;
    let end = &(if near { c.stations.last() } else { c.stations.first() }).unwrap().stop;
    let south = end.code > st.stop.code;
    sign(b, &format!("Daegok board {} {near} {right}", c.dir), 1792., 268., |p, w, h| {
        let m = h / 2.;
        p.set_fill_style(css("#232b63"));
        p.fill_rect(0., 0., w, h);
        p.set_text_baseline(Baseline::Middle);
        let half = |left: bool, color: &str, ink: Ink, roundel: &[&str], names: &[(&str, &str)]| {
            let x = |u: f64| if left { u } else { w - u };
            let k = if left { -1. } else { 1. };
            p.set_stroke_style(css("#ffffff"));
            p.set_line_width(17.);
            let tip = x(80.);
            arrow(p, [[x(262.), m], [tip, m]], [[tip - k * 62., m - 62.], [tip, m], [tip - k * 62., m + 62.]]);
            disc(p, x(388.), m, 88., color, ink, roundel);
            p.set_fill_style(css("#ffffff"));
            let room = 360. / names.len() as f64;
            for (i, (name, en)) in names.iter().enumerate() {
                let at = x(505. + room * (i as f64 + 0.5));
                p.set_font(seoul(700, 86.));
                p.fill_text(name, at, h * 0.41, room - 14.);
                p.set_font(seoul(500, 40.));
                p.fill_text(en, at, h * 0.72, room - 14.);
            }
        };
        half(!right, LIME, css("#ffffff"), &["서해선"], &[(&end.name, &end.en)]);
        let others: &[(&str, &str)] = if south { &[("용문", "Yongmun"), ("서울역", "Seoul Stn.")] } else { &[("문산", "Munsan")] };
        half(right, TEAL, css("#1f3d38"), &["경의", "중앙선"], others);
        p.set_fill_style(css("#ffffff"));
        p.fill_rect(w / 2. - 2., h * 0.2, 4., h * 0.6);
    })
}
/// Slate and yellow board before the stairs at Neunggok (43070). The transfer
/// stands on the outer half, to the reader's left or right.
pub fn neunggok_board(b: &Batch, right: bool) -> Mat {
    sign(b, &format!("Neunggok board {right}"), 1280., 250., |p, w, h| {
        let m = h / 2.;
        let x = |u: f64| if right { w - u } else { u };
        let up = |at: f64, ink: &str| {
            p.set_stroke_style(css(ink));
            p.set_line_width(17.);
            arrow(p, [[at, m + 66.], [at, m - 58.]], [[at - 50., m - 10.], [at, m - 62.], [at + 50., m - 10.]]);
        };
        p.set_text_baseline(Baseline::Middle);
        p.set_fill_style(css("#46525a"));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(css("#f2b91c"));
        p.fill_rect(if right { 0. } else { w * 0.58 }, 0., w * 0.42, h);
        up(x(92.), "#ffffff");
        disc(p, x(240.), m, 68., TEAL, css("#1f3d38"), &["경의", "중앙"]);
        let words = |ink: &str, ko: &str, en: &str, at: f64, room: f64| {
            p.set_fill_style(css(ink));
            p.set_font(seoul(700, 76.));
            p.fill_text(ko, at, h * 0.4, room);
            p.set_font(seoul(500, 36.));
            p.fill_text(en, at, h * 0.72, room);
        };
        words("#ffffff", "갈아타는 곳", "Transfer", x(530.), 400.);
        up(x(w - 80.), "#26282a");
        words("#26282a", "나가는 곳", "Way out", x(940.), 340.);
    })
}
