//! src/scene/stations/gyeyang-front.ts
use super::arex_hall_gyeyang::gyeyang_hall;
use super::arex_parts::{Seat, Shed, across, along};
use super::incheon1_guide::seoul;
use crate::canvas::{Align, Baseline, Join, canvas_map, css};
use crate::course::Platform;
use crate::material::mat;
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::signs::Signs;
use std::sync::Arc;

// The headhouse of Gyeyang belongs to both stations. The model of the airport
// railway, laid out on the outlines of OpenStreetMap (94974929, 94974934), is
// set on the course of Incheon Line 1 here. Origin and level of that station:
const X: f64 = -21361.93;
const Y: f64 = 19.5;
const Z: f64 = -638.23;

/// Planting keeps off the hall and the paving in front of its doors.
pub fn gyeyang_plot(x: f64, z: f64) -> bool {
    x > X - 39. && x < X + 39. && z > Z + 36. && z < Z + 62.
}

#[allow(clippy::too_many_arguments)]
pub fn gyeyang_front(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, f: f64, gap: f64, a: f64, z: f64) {
    let c = &b.course;
    let p = c.frame(st.d);
    let across_map = p.dx * c.layout_sign(st.d);
    let turn = if across_map > 0. { -1. } else { 1. };
    let seat = Seat {
        d: st.d + (X - p.x) * p.dx + (Z - p.z) * p.dz,
        run: if p.dx > 0. { -1. } else { 1. },
        x: (Z - p.z) / across_map,
        turn,
    };
    let s = Shed { b, st, aprons, labels, a, z, f: f + Y - p.y, gap, anchor: None, seat: Some(seat) };
    gyeyang_hall(&s);
    let name = "Gyeyang station front";
    let key = mat(name);
    if !b.kit.has(key) {
        // Blue cut-out letters in three rows (25925, 41304, 47003).
        let map = canvas_map(1024., 440., |q, w, h| {
            q.clear_rect(0., 0., w, h);
            q.set_fill_style(css("#3f76b4"));
            q.set_stroke_style(css("#3f76b4"));
            q.set_line_join(Join::Round);
            q.set_text_align(Align::Center);
            q.set_text_baseline(Baseline::Middle);
            let print = |text: &str, x: f64, y: f64, max: Option<f64>| {
                q.stroke_text(text, x, y, max);
                q.fill_text(text, x, y, max);
            };
            q.set_font(seoul(800, 196.));
            q.set_line_width(9.);
            for (t, i) in ["계", "양", "역"].into_iter().zip([-1., 0., 1.]) {
                print(t, w / 2. + i * 234., 106., None);
            }
            q.set_font(seoul(700, 104.));
            q.set_line_width(4.);
            print("Gyeyang Station", w / 2., 264., Some(980.));
            q.set_font(seoul(700, 84.));
            for (t, i) in ["桂", "陽", "驛"].into_iter().zip([-1., 0., 1.]) {
                print(t, w / 2. + i * 112., 384., None);
            }
        });
        b.kit.sign(name, &Arc::new(map), 0.92);
        b.kit.edit(key, false, |m| m.alpha_test = 0.48);
    }
    b.own_sign(key);
    // The fascia is 5.2 m high at its middle, 1.7 m before the glass.
    b.face(key, along(&s, 0.), across(&s, -45.8), s.f + 6.7, 9.2, 3.95, -turn * HALF, WHITE, 0.);
}
