//! The tiled platform walls of the first phase of Line 9, Gaehwa to Sinnonhyeon.
//! Four rows of panels twice as wide as high stand on a granite dado, and after
//! several of them comes a narrow one, two rows high, with its joints half a row
//! off. The name of the station is one whole panel of the second row, without a
//! frame, next to a narrow one (529, 2072, 2163, 33843, 33836, 33829, 33818,
//! 33816, 7381, 27314, 25923, 26504, 28817 and 7573). A bench and a machine beside
//! the wall give rows of about 0.67 m (232). Four panels between two narrow ones
//! are an estimate: at least three are seen in 232.
use crate::canvas::{Align, Baseline, Font, Pen, css};
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::{Batch, HALF, P, WHITE};
use crate::scene::korean_signs::station_font;
use crate::scene::stations::line2_campus::print;

/// Length of a run of panels with its narrow one, and the width of each.
const RUN: f64 = 6.;
pub const PANEL: f64 = 1.42;
const NARROW: f64 = RUN - 4. * PANEL;
/// Joints above the floor. The last row ends at the ceiling.
const ROWS: [f64; 4] = [0.55, 1.225, 1.9, 2.575];
const HALF_ROWS: [f64; 2] = [1.5625, 2.9125];
/// Middle and height of a name.
pub const NAME: [f64; 2] = [(ROWS[1] + ROWS[2]) / 2., ROWS[2] - ROWS[1]];
const JOINT: u32 = 0x686866;

/// Joints from `a` to `z` on the wall at `x`. A name is `name` metres along the
/// line and the narrow panel follows it on the side of `way`.
pub fn joints(b: &Batch, [a, z]: [f64; 2], x: f64, f: f64, name: f64, way: f64) {
    let line = |from: f64, to: f64, h: f64| {
        let (from, to) = (js::max(from, a), js::min(to, z));
        if to - from > 0.02 {
            b.sweep(Mat::BASE, from, to, &[P(x, f + h - 0.012), P(x, f + h)], JOINT, 1., 3.2);
        }
    };
    for h in [0.13, ROWS[0]] {
        line(a, z, h);
    }
    let narrow = name + way * (PANEL + NARROW) / 2.;
    let from = narrow + js::floor((a - narrow) / RUN) * RUN;
    for d in js::upto(from, z + RUN, RUN) {
        for h in &ROWS[1..] {
            line(d + NARROW / 2., d + RUN - NARROW / 2., *h);
        }
        for h in HALF_ROWS {
            line(d - NARROW / 2., d + NARROW / 2., h);
        }
        let edge = d + NARROW / 2.;
        for q in [d - NARROW / 2., edge, edge + PANEL, edge + 2. * PANEL, edge + 3. * PANEL] {
            if q > a && q < z {
                b.box_(Mat::BASE, q, x, f + 1.63, 0.012, 3.21, 0.012, JOINT);
            }
        }
    }
}

/// How far the middle of the panel beside a name is, on the side of `o`.
pub fn beside(o: f64, way: f64) -> f64 {
    o * if o * way > 0. { PANEL + NARROW } else { PANEL }
}

/// The strip with the telephone numbers touches the lower edge of the name at
/// 906, 912, 918 and 925 (2072, 33829, 33818 and 33631). The numbers are left out.
pub fn help(b: &Batch, code: u32, d: f64, x: f64, s: f64, f: f64) {
    if !matches!(code, 906 | 912 | 918 | 925) {
        return;
    }
    let strip = print(b, "nine-help", 1024., 96., |p, w, h| {
        p.set_fill_style(css("#e6e4df"));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(css("#8a6230"));
        p.begin_path();
        p.round_rect(84., 14., 68., 68., 10.);
        p.fill();
        p.set_fill_style(css("#e6e4df"));
        p.begin_path();
        p.arc(118., 48., 24., 0., PI * 2.);
        p.fill();
        let write = |p: &Pen, text: &str, x: f64, y: f64, size: f64, ink: &str| {
            p.set_fill_style(css(ink));
            p.set_font(Font::new(station_font(false, text), 700, size));
            p.fill_text(text, x, y, None);
        };
        p.set_text_baseline(Baseline::Middle);
        p.set_text_align(Align::Center);
        write(p, "i", 118., 49., 36., "#8a6230");
        p.set_text_align(Align::Left);
        write(p, "9호선 고객안내", 178., 49., 54., "#8a6230");
        for (i, text) in ["역 안내", "고객지원센터", "문자서비스"].iter().enumerate() {
            let y = 20. + 28. * i as f64;
            p.fill_rect(612., y - 10., 4., 20.);
            write(p, text, 632., y, 21., "#3c3b39");
        }
    });
    b.face(strip, d, x + s * 0.021, f + ROWS[1] - 0.075, PANEL - 0.02, 0.13, s * HALF, WHITE, 0.);
}
