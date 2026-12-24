//! Hanging boards and floor stickers of Incheon Line 2.
use super::incheon1_guide::{seoul, way};
use crate::canvas::{Align, Baseline, Pen, canvas_map, css};
use crate::course::Platform;
use crate::js::{self, PI};
use crate::lines::Stop;
use crate::material::{Mat, mat};
use crate::scene::geometry::Batch;
use std::sync::Arc;

/// The end of the line and the next stop, as the boards name them from the
/// arrow inwards. There is none at the last station.
pub fn bound<'a>(stations: &'a [Platform], st: &Platform, near: bool) -> Vec<&'a Stop> {
    let way = way(stations, st, near);
    // Gajeong and Gajeong Jungang Market also name Geomam (40669, 6867).
    let mid = if matches!(&*st.stop.code, "I211" | "I212") { way.iter().skip(1).find(|s| s.stop.code == "I207") } else { None };
    let mut out: Vec<&Stop> = Vec::new();
    for s in [way.last(), mid, way.first()].into_iter().flatten() {
        if !out.iter().any(|o| std::ptr::eq(*o, &s.stop)) {
            out.push(&s.stop);
        }
    }
    out
}
fn stroke(p: &Pen, points: &[&[[f64; 2]]]) {
    p.begin_path();
    for line in points {
        p.move_to(line[0][0], line[0][1]);
        for q in &line[1..] {
            p.line_to(q[0], q[1]);
        }
    }
    p.stroke();
}
fn dot(p: &Pen, x: f64, y: f64, r: f64) {
    p.begin_path();
    p.arc(x, y, r, 0., PI * 2.);
    p.fill();
}
/// Slim dark hanger: an arrow and the stations on the side of the doors, the
/// lift on the other (4316, 40699, 4556, 40624, 40606, 46222, 611, 40655).
pub fn incheon2_guide(b: &Batch, st: &Platform, near: bool, right: bool) -> Mat {
    let c = &b.course;
    let name = format!("Incheon 2 guide {} {} {near} {right}", st.stop.code, c.dir);
    let key = mat(&name);
    if !b.kit.has(key) {
        let map = canvas_map(1536., 200., |p, w, h| {
            let from = |u: f64| if right { w - u } else { u };
            let k = if right { 1. } else { -1. };
            p.set_fill_style(css("#292a2c"));
            p.fill_rect(0., 0., w, h);
            p.set_fill_style(css("#ffffff"));
            p.set_stroke_style(css("#ffffff"));
            p.set_text_baseline(Baseline::Middle);
            let arrow = |x: f64, to: f64| {
                p.set_line_width(11.);
                let m = h / 2.;
                stroke(p, &[&[[x - to * 42., m], [x + to * 42., m]], &[[x + to * 6., m - 38.], [x + to * 43., m], [x + to * 6., m + 38.]]]);
            };
            let stops = bound(&c.stations, st, near);
            p.set_text_align(if right { Align::Right } else { Align::Left });
            if stops.is_empty() {
                p.set_font(seoul(700, 66.));
                p.fill_text("내리는 곳", from(84.), 76., None);
                p.set_font(seoul(500, 27.));
                p.fill_text("Arrivals", from(84.), 138., None);
            } else {
                arrow(from(84.), k);
                let share: Vec<f64> = stops.iter().map(|s| js::length(&s.name) as f64 + 0.7).collect();
                let unit = js::min(70., 680. / share.iter().sum::<f64>());
                let mut left = 170.;
                for (s, share) in stops.iter().zip(share) {
                    let room = share * unit;
                    p.set_font(seoul(700, unit * 0.94));
                    p.fill_text(&s.name, from(left), 76., room - 14.);
                    p.set_font(seoul(500, 25.));
                    p.fill_text(&s.en, from(left), 138., room - 14.);
                    left += room;
                }
            }
            p.fill_rect(from(898.) - 2., 34., 4., h - 68.);
            // The lift, with its sign next to the arrow.
            arrow(from(w - 84.), -k);
            p.set_line_width(5.);
            let x = from(w - 222.);
            let m = h / 2.;
            p.stroke_rect(x - 48., m - 48., 96., 96.);
            p.stroke_rect(x - 30., m - 22., 60., 54.);
            stroke(p, &[&[[x - 14., m - 30.], [x - 14., m - 41.]], &[[x + 14., m - 41.], [x + 14., m - 30.]]]);
            for o in [-15., 0., 15.] {
                dot(p, x + o, m - 9., 5.);
                p.fill_rect(x + o - 5., m - 2., 10., 26.);
            }
            p.set_text_align(if right { Align::Left } else { Align::Right });
            p.set_font(seoul(700, 64.));
            p.fill_text("엘리베이터", from(w - 292.), 76., 320.);
            p.set_font(seoul(500, 26.));
            p.fill_text("Elevator", from(w - 292.), 138., None);
        });
        b.kit.sign(&name, &Arc::new(map), 0.92);
    }
    b.own_sign(key);
    key
}
/// Line met at the interchanges: number and colour.
fn other(code: &str) -> Option<(&'static str, &'static str)> {
    Some(match code {
        "I207" => ("공항", "#0090d2"),
        "I213" => ("7", "#747f00"),
        "I218" => ("1", "#0052a4"),
        "I221" => ("1", "#759cce"),
        _ => return None,
    })
}
/// Long yellow board ahead of the escalators. The arrow at one end points to
/// them, the words stand beside it and small pictograms at the other
/// end (23128, 1977, 7272, 23132, 6480, 20479). `above` marks the elevated
/// stations: a deeper yellow (6144, 423), with an arrow straight down at
/// Wanggil (19364) and, by likeness, at Geomdan Oryu. No photograph shows the
/// board of an interchange: the dark field with the other line is an estimate.
pub fn incheon2_exit(b: &Batch, st: &Platform, right: bool, above: bool) -> Mat {
    let link = other(&st.stop.code);
    let down = above && matches!(&*st.stop.code, "I201" | "I202");
    let name = format!("Incheon 2 exit {} {right} {above} {down}", link.map_or(String::new(), |(text, tint)| format!("{text} {tint}")));
    let key = mat(&name);
    if !b.kit.has(key) {
        let map = canvas_map(1536., 200., |p, w, h| {
            let from = |u: f64| if right { w - u } else { u };
            let k = if right { 1. } else { -1. };
            let m = h / 2.;
            let ink = css("#1e1f21");
            p.set_fill_style(css(if above { "#f7b11b" } else { "#f5d800" }));
            p.fill_rect(0., 0., w, h);
            p.set_stroke_style(ink);
            p.set_line_width(12.);
            if down {
                let x = from(106.);
                stroke(p, &[&[[x, 52.], [x, 148.]], &[[x - 40., 110.], [x, 150.], [x + 40., 110.]]]);
            } else {
                let x = from(62.);
                stroke(p, &[&[[from(150.), m], [x, m]], &[[x - k * 38., m - 42.], [x, m], [x - k * 38., m + 42.]]]);
            }
            p.set_fill_style(ink);
            p.set_text_baseline(Baseline::Middle);
            p.set_text_align(if right { Align::Right } else { Align::Left });
            p.set_font(seoul(600, 38.));
            p.fill_text("Exit", from(if right { 200. } else { 660. }), m - 30., None);
            p.set_font(seoul(500, 34.));
            p.fill_text("出口", from(if right { 200. } else { 660. }), m + 32., None);
            p.set_font(seoul(700, 104.));
            p.fill_text("나가는 곳", from(if right { 326. } else { 200. }), m + 4., 430.);
            p.fill_rect(from(if right { 298. } else { 646. }) - 1.5, 56., 3., h - 112.);
            let Some((line, colour)) = link else {
                // Toilets, lift and nursing room.
                p.set_line_width(3.);
                for i in 0..3 {
                    let (x, y) = (from(w - 300. + f64::from(i) * 100.), 88.);
                    p.stroke_rect(x - 29., y - 29., 58., 58.);
                    for &o in if i == 1 { &[-13., 0., 13.][..] } else { &[-11., 11.] } {
                        dot(p, x + o, y - 14., 5.);
                        let half = if i == 0 { 6. } else { 4. };
                        p.fill_rect(x + o - half, y - 6., half * 2., 24.);
                    }
                    p.fill_rect(x - 20., y + 42., 40., 5.);
                }
                return;
            };
            p.set_fill_style(css("#292a2c"));
            p.fill_rect(if right { 0. } else { w - 520. }, 0., 520., h);
            p.set_fill_style(css("#ffffff"));
            p.set_text_align(Align::Left);
            let left = if right { 40. } else { w - 480. };
            p.set_font(seoul(700, 60.));
            p.fill_text("갈아타는 곳", left, 78., 290.);
            p.set_font(seoul(500, 27.));
            p.fill_text("Transfer", left, 138., None);
            p.set_fill_style(css(colour));
            dot(p, left + 385., m, 50.);
            p.set_fill_style(css("#ffffff"));
            p.set_text_align(Align::Center);
            p.set_font(seoul(700, if js::length(line) > 1 { 40. } else { 62. }));
            p.fill_text(line, left + 385., m + 3., None);
        });
        b.kit.sign(&name, &Arc::new(map), 0.92);
    }
    b.own_sign(key);
    key
}
/// Round floor stickers at the foot of the escalators: no entry before the one
/// coming down, an arrow before the one going up (23128, 7272).
pub fn incheon2_mark(b: &Batch, up: bool) -> Mat {
    let name = if up { "Incheon 2 mark up" } else { "Incheon 2 mark down" };
    let key = mat(name);
    if !b.kit.has(key) {
        let map = canvas_map(256., 256., |p, w, h| {
            p.set_fill_style(css("#b9b9b8"));
            p.fill_rect(0., 0., w, h);
            p.set_fill_style(css(if up { "#2f6fb8" } else { "#c8323c" }));
            dot(p, 128., 128., 122.);
            p.set_fill_style(css("#e8e8e6"));
            dot(p, 128., 128., 94.);
            p.set_stroke_style(css("#2f6fb8"));
            p.set_line_width(20.);
            stroke(p, &[&[[128., 186.], [128., 70.]], &[[82., 116.], [128., 70.], [174., 116.]]]);
            if !up {
                p.set_stroke_style(css("#c8323c"));
                stroke(p, &[&[[60., 60.], [196., 196.]]]);
            }
        });
        b.kit.sign(name, &Arc::new(map), 0.6);
    }
    b.own_sign(key);
    key
}
