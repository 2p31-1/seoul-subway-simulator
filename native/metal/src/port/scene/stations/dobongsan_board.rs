//! White boards across the two platforms of Dobongsan with the way out and the
//! change to Line 1 (41190, 41455, 41193).
use crate::canvas::{Align, Baseline, Font, canvas_map, css};
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use crate::scene::korean_signs::station_font;
use std::sync::Arc;

fn print(b: &Batch) -> Mat {
    let name = "Dobongsan way board";
    let key = mat(name);
    if !b.kit.has(key) {
        let map = canvas_map(1600., 192., |c, w, h| {
            let fill = |x: f64, y: f64, u: f64, v: f64, color: &str| {
                c.set_fill_style(css(color));
                c.fill_rect(x, y, u, v);
            };
            fill(0., 0., w, h, "#eceeeb");
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            let text = |t: &str, x: f64, y: f64, size: f64, width: f64, color: &str| {
                c.set_fill_style(css(color));
                c.set_font(Font::new(station_font(false, t), 700, size));
                c.fill_text(t, x, y, Some(width));
            };
            text("↑", 74., 98., 130., 110., "#25272b");
            for (i, n) in ["1", "2", "3"].into_iter().enumerate() {
                let x = 176. + 92. * i as f64;
                fill(x, 60., 72., 72., "#eab526");
                text(n, x + 36., 98., 58., 60., "#25272b");
            }
            // Plain figures for the toilets.
            fill(484., 52., 88., 88., "#25272b");
            for x in [508., 548.] {
                c.set_fill_style(css("#eceeeb"));
                c.begin_path();
                c.arc(x, 72., 8., 0., PI * 2.);
                c.fill();
                c.fill_rect(x - 9., 84., 18., 44.);
            }
            fill(612., 10., 356., h - 20., "#f0c02c");
            text("나가는 곳", 790., 76., 78., 320., "#25272b");
            text("Way out  出口", 790., 142., 34., 320., "#25272b");
            text("갈아타는 곳", 1176., 76., 76., 360., "#25272b");
            text("Transfer  换乘  乗り換え", 1176., 142., 32., 360., "#25272b");
            c.set_fill_style(css("#1d50a2"));
            c.begin_path();
            c.arc(1430., 96., 46., 0., PI * 2.);
            c.fill();
            text("1", 1430., 100., 66., 60., "#ffffff");
            // Arrow that turns back.
            c.set_stroke_style(css("#25272b"));
            c.set_line_width(13.);
            c.begin_path();
            c.move_to(1562., 142.);
            c.line_to(1562., 84.);
            for i in 1..=12 {
                let a = PI * f64::from(i) / 12.;
                c.line_to(1536. + 26. * js::cos(a), 84. - 26. * js::sin(a));
            }
            c.line_to(1510., 112.);
            c.stroke();
            c.set_fill_style(css("#25272b"));
            c.begin_path();
            c.move_to(1484., 106.);
            c.line_to(1536., 106.);
            c.line_to(1510., 144.);
            c.fill();
        });
        b.kit.sign(name, &Arc::new(map), 0.95);
    }
    b.own_sign(key);
    key
}
/// Lit box 4.2 m long under two pipes, read from both ends of the platform.
pub fn way_board(b: &Batch, d: f64, x: f64, y: f64, roof: f64) {
    let key = print(b);
    b.box_(Mat::PAINT, d, x, y, 4.2, 0.54, 0.16, 0x3b3f43);
    for s in [-1., 1.] {
        b.face(key, d + s * 0.086, x, y, 4.1, 0.49, if s > 0. { PI } else { 0. }, WHITE, 0.);
        b.box_(Mat::STEEL, d, x + s * 1.7, (roof + y + 0.27) / 2., 0.045, roof - y - 0.27, 0.045, 0xa6a69e);
    }
    b.box_(Mat::STEEL, d, x, roof, 4.6, 0.08, 0.08, 0xa6a69e);
}
