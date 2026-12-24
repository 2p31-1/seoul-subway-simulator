//! Relief goods cabinets in the platform walls of Line 9: masks in silver bags
//! behind two windows, under or beside the station name. Samseong Jungang has a
//! blue strip down the side (3449, 3521 and 2647), VHS Medical Center a red one
//! along the top (27859 and 3344). The part below the photographs is estimated.
use crate::canvas::{Align, Baseline, Font, Pen, css};
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::{Batch, HALF, WHITE, random};
use crate::scene::korean_signs::station_font;
use crate::scene::stations::line2_campus::print;

const W: f64 = 1024.;
const H: f64 = 460.;

fn rect(p: &Pen, color: &str, x: f64, y: f64, w: f64, h: f64) {
    p.set_fill_style(css(color));
    p.fill_rect(x, y, w, h);
}
fn write(p: &Pen, text: &str, x: f64, y: f64, size: f64, wide: f64) {
    p.set_fill_style(css("#ffffff"));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(false, text), 700, size));
    p.fill_text(text, x, y, Some(wide));
}
/// A door with a rounded window full of crumpled bags.
fn door(p: &Pen, x: f64, w: f64, seed: f64) {
    rect(p, "#85888a", x, 0., w, H);
    rect(p, "#c9cbcb", x + 4., 4., w - 8., H - 8.);
    let (l, t, u, v) = (x + 46., 46., w - 84., H - 110.);
    p.set_fill_style(css("#17191c"));
    p.begin_path();
    p.round_rect(l, t, u, v, 26.);
    p.fill();
    let rng = random(seed);
    let shades = ["#b9c0c6", "#8b949c", "#dfe4e8", "#69727a", "#a4adb5", "#5a7fae"];
    let bags = js::floor(u / 74.);
    for i in js::range(0., bags) {
        let (left, wide) = (l + 10. + i * (u - 20.) / bags, (u - 20.) / bags - 6.);
        let top = t + v * 0.28 + rng.next() * 40.;
        rect(p, "#99a2aa", left, top, wide, t + v - 12. - top);
        for k in 0..16 {
            p.set_fill_style(css(shades[k % 6]));
            let (a, b) = (left + rng.next() * wide * 0.7, top + rng.next() * (t + v - 60. - top));
            p.begin_path();
            p.move_to(a, b);
            p.line_to(a + 6. + rng.next() * wide * 0.3, b + rng.next() * 30.);
            p.line_to(a + rng.next() * wide * 0.3, b + 14. + rng.next() * 34.);
            p.fill();
        }
    }
    rect(p, "#3c4043", x + 14., H * 0.4, 16., 62.);
}
fn mask(p: &Pen, x: f64, y: f64, r: f64) {
    p.set_fill_style(css("#ffffff"));
    p.begin_path();
    p.arc(x, y, r, 0., PI * 2.);
    p.fill();
    p.set_fill_style(css("#1f55b5"));
    p.begin_path();
    p.round_rect(x - r * 0.66, y - r * 0.42, r * 1.32, r * 0.5, r * 0.2);
    p.fill();
    for k in [-0.36, 0.36] {
        p.begin_path();
        p.arc(x + k * r, y + r * 0.46, r * 0.2, 0., PI * 2.);
        p.fill();
    }
}
/// `x` is the face of the wall and `s` points away from it.
pub fn relief(b: &Batch, d: f64, x: f64, s: f64, f: f64, red: bool) {
    let front = print(b, "nine-relief-doors", W, H, |p, _, _| {
        door(p, 0., 378., 31.);
        door(p, 382., 642., 57.);
    });
    let y = f + 0.75;
    b.box_(Mat::PAINT, d, x + s * 0.012, y, 0.024, 0.74, 1.62, 0x9a9d9e);
    b.face(front, d, x + s * 0.026, y, 1.6, 0.72, s * HALF, WHITE, 0.);
    if red {
        let strip = print(b, "nine-relief-red", 1024., 144., |p, w, h| {
            rect(p, "#c2272d", 0., 0., w, h);
            mask(p, 330., h / 2., 40.);
            write(p, "구호용품 보관함", 570., 60., 62., 400.);
            write(p, "Relief Goods Storage", 570., 112., 24., 400.);
        });
        b.face(strip, d, x + s * 0.028, f + 1.235, 1.6, 0.225, s * HALF, WHITE, 0.);
    } else {
        let strip = print(b, "nine-relief-blue", 160., 560., |p, w, h| {
            rect(p, "#1f55b5", 0., 0., w, h);
            mask(p, w / 2., 78., 48.);
            for (i, c) in ["구", "호", "용", "품"].iter().enumerate() {
                write(p, c, w / 2., 186. + i as f64 * 84., 74., 90.);
            }
            write(p, "보관함", w / 2., 522., 34., 120.);
        });
        // At the reader's right, whichever way the wall faces.
        let o = s * b.layout_sign(d);
        b.face(strip, d + o * 0.92, x + s * 0.028, y, 0.2, 0.72, s * HALF, WHITE, 0.);
    }
}
