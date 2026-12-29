//! Lit wall panel with three maps under a dark head, photographed on the
//! platforms of Sosaeul (955), Seonbu (3350, 6166) and Siu (390). The maps here
//! are drawn with made-up streets. Sizes are read off the wall panels.
use super::incheon1_guide::seoul;
use crate::canvas::{Align, Baseline, Cap, Pen, canvas_map, css};
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use std::cell::Cell;
use std::sync::Arc;

const NAME: &str = "Seohae wall maps";
const W: f64 = 4.5;
const H: f64 = 1.95;
const HEAD: f64 = 0.42;

fn sheet(p: &Pen, x: f64, y: f64, u: f64, v: f64, seed: usize) {
    let n = Cell::new(seed as u64);
    let next = || {
        n.set(n.get() * 16807 % 2147483647);
        n.get() as f64 / 2147483647.
    };
    p.save();
    p.begin_path();
    p.rect(x, y, u, v);
    p.clip();
    p.set_fill_style(css(["#dfe8c8", "#eef1ee", "#dcecd6"][seed % 3]));
    p.fill_rect(x, y, u, v);
    for i in 0..26 {
        p.set_fill_style(css(["#c5dba6", "#f1ead2", "#bcd9ea", "#d3e6bd"][i % 4]));
        p.begin_path();
        p.ellipse(x + next() * u, y + next() * v, 14. + next() * 46., 9. + next() * 30., next() * 3., 0., 2. * PI);
        p.fill();
    }
    p.set_line_cap(Cap::Round);
    for i in 0..30 {
        let main = i % 7 == 0;
        p.set_stroke_style(css(if main { "#e9a44a" } else { "#ffffff" }));
        p.set_line_width(if main { 5. } else { 2.5 });
        let (a, b, t, r) = (x + next() * u, y + next() * v, next() * 3.2, 60. + next() * 240.);
        let (dx, dy) = (js::cos(t) * r, js::sin(t) * r);
        p.begin_path();
        p.move_to(a - dx, b - dy);
        p.quadratic_curve_to(a + next() * 30., b + next() * 30., a + dx, b + dy);
        p.stroke();
    }
    p.set_stroke_style(css("#7fb53b"));
    p.set_line_width(6.);
    p.begin_path();
    p.move_to(x + u * 0.2, y + v);
    p.bezier_curve_to(x + u * 0.3, y + v * 0.6, x + u * 0.7, y + v * 0.5, x + u * 0.6, y);
    p.stroke();
    p.set_fill_style(css("#d8362c"));
    p.begin_path();
    p.arc(x + u * 0.48, y + v * 0.54, 8., 0., 7.);
    p.fill();
    p.restore();
}

/// `t` is the distance along the track, `face` the wall and `s` the side it
/// looks to.
pub fn wall_maps(b: &Batch, t: f64, face: f64, s: f64, f: f64) {
    let key: Mat = mat(NAME);
    if !b.kit.has(key) {
        let map = canvas_map(1024., 444., |p, u, v| {
            p.set_fill_style(css("#2b3036"));
            p.fill_rect(0., 0., u, v);
            let top = v * HEAD / H;
            p.set_stroke_style(css("#e8ebec"));
            p.set_line_width(3.);
            p.begin_path();
            p.arc(u / 2., top / 2., 16., 0., 7.);
            p.stroke();
            p.set_fill_style(css("#e8ebec"));
            p.set_text_align(Align::Center);
            p.set_text_baseline(Baseline::Middle);
            p.set_font(seoul(700, 22.));
            p.fill_text("i", u / 2., top / 2. + 1., None);
            for i in 0..3 {
                sheet(p, 8. + i as f64 * (u / 3.), top, u / 3. - 14., v - top - 8., i + 1);
            }
        });
        b.kit.sign(NAME, &Arc::new(map), 1.05);
    }
    b.own_sign(key);
    b.box_(Mat::RUBBER, t, face + s * 0.03, f + 1.62, 0.06, H + 0.06, W + 0.06, 0x25292e);
    b.face(key, t, face + s * (0.066 + b.print_gap(t)), f + 1.62, W, H, s * HALF, WHITE, 0.);
}
