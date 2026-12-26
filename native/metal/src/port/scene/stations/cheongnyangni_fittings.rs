//! What stands and hangs on the island of the Jungang Line expresses at
//! Cheongnyangni: two-line displays, white boards over the edges, the car mark on
//! a pole, a blue wrap with directions, steel cabinets and drinks machines beside
//! the columns, benches and small loudspeakers (42009, 42010, 42011, 42013, 46604).
//! The photographs show these things and their shapes. How often they come and
//! their sizes are estimates. The words are our own.
use super::canopies::vendors;
use super::nine_desk::sign;
use crate::canvas::{Align, Baseline, Font, Pen, css};
use crate::js::PI;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::korean_signs::station_font;

/// The island at one column. Offsets run towards Yongmun from the stop.
pub struct Island<'a> {
    /// Distance along the course at an offset.
    pub at: &'a dyn Fn(f64) -> f64,
    /// Middle of the island at a distance.
    pub middle: &'a dyn Fn(f64) -> f64,
    pub floor: f64,
    pub ceiling: f64,
    /// Half the width of the platform, and the radius of a column.
    pub half: f64,
    pub column: f64,
}

fn words(p: &Pen, text: &str, [x, y]: [f64; 2], size: f64, wide: f64, color: &str) {
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_fill_style(css(color));
    p.set_font(Font::new(station_font(true, text), 700, size));
    p.fill_text(text, x, y, Some(wide));
}
/// Green over red (42009, 46604).
fn display(p: &Pen) {
    p.set_fill_style(css("#141516"));
    p.fill_rect(0., 0., 768., 192.);
    words(p, "안전하게 모시겠습니다", [384., 56.], 62., 720., "#37e07a");
    words(p, "열차와 승강장 사이를 조심하세요", [384., 138.], 54., 720., "#ff4a3d");
}
/// White under a blue band (42010, 42011).
fn edge_board(p: &Pen) {
    p.set_fill_style(css("#f3f5f6"));
    p.fill_rect(0., 0., 512., 288.);
    p.set_fill_style(css("#1c4fa3"));
    p.fill_rect(0., 0., 512., 72.);
    words(p, "열차 타는 곳", [256., 37.], 44., 460., "#ffffff");
    words(p, "안동 · 강릉 · 부전", [256., 142.], 50., 460., "#1f2a3a");
    words(p, "Trains to Andong, Gangneung, Bujeon", [256., 214.], 28., 470., "#1f2a3a");
}
/// Red lozenge on a white disc (42009).
fn car_mark(p: &Pen) {
    p.clear_rect(0., 0., 256., 256.);
    p.set_fill_style(css("#f2f2ef"));
    p.begin_path();
    p.arc(128., 128., 124., 0., PI * 2.);
    p.fill();
    for (r, color) in [(104., "#cf2f3c"), (82., "#f2f2ef")] {
        p.set_fill_style(css(color));
        p.begin_path();
        p.move_to(128., 128. - r);
        p.line_to(128. + r, 128.);
        p.line_to(128., 128. + r);
        p.line_to(128. - r, 128.);
        p.close_path();
        p.fill();
    }
    words(p, "A", [128., 100.], 58., 90., "#26282b");
    words(p, "6", [128., 154.], 58., 90., "#26282b");
}
/// Blue sheet round the foot of a column (42009).
fn directions(p: &Pen) {
    p.set_fill_style(css("#123f96"));
    p.fill_rect(0., 0., 256., 224.);
    words(p, "타는 곳", [128., 56.], 46., 220., "#ffffff");
    words(p, "Trains", [128., 98.], 26., 220., "#ffffff");
    p.set_fill_style(css("#ffffff"));
    p.fill_rect(24., 122., 208., 3.);
    words(p, "중앙선  강릉선", [128., 158.], 30., 220., "#ffffff");
    words(p, "Jungang  Gangneung", [128., 194.], 20., 220., "#ffffff");
}

/// Called for every column, `i` its number and `t` its offset.
pub fn fittings(b: &Batch, r: &Island, i: i32, t: f64) {
    let &Island { floor: f, ceiling: top, half, column, .. } = r;
    let d = (r.at)(t);
    let x = (r.middle)(d);
    for k in [-1., 1.] {
        b.box_(Mat::RUBBER, d + k * (column + 0.07), x, f + 2.95, 0.16, 0.26, 0.14, 0x1d1f21);
    }
    // A sheet on either face of a hanging case, across the platform.
    let hang = |o: f64, x: f64, y: f64, [w, h, deep]: [f64; 3], key: Mat, case: u32| {
        let e = (r.at)(o);
        let x = (r.middle)(e) + x;
        for k in [-0.36, 0.36] {
            b.pole(Mat::STEEL, e, x + k * w, (top + y) / 2., 0.016, top - y, 0x9b9fa1);
        }
        b.box_(Mat::PAINT, e, x, y, w + 0.08, h + 0.08, deep, case);
        for v in [-1., 1.] {
            b.face(key, e + v * (deep / 2. + 0.006), x, y, w, h, if v > 0. { PI } else { 0. }, WHITE, 0.);
        }
    };
    match i.rem_euclid(3) {
        0 => {
            let key = sign(b, "Cheongnyangni edge board", 512., 288., 0.95, edge_board);
            for s in [-1., 1.] {
                hang(t + 9.4, s * (half - 1.1), top - 0.95, [0.9, 0.506, 0.12], key, 0xdfe2e3);
            }
        }
        1 => {
            let key = sign(b, "Cheongnyangni directions", 256., 224., 0.6, directions);
            for yaw in [HALF, -HALF] {
                b.wrap(key, d, x, f + 1., column + 0.035, 1.06, yaw, WHITE);
            }
            // The machine stands half a step before the place it is given.
            let e = (r.at)(t + 1.45);
            vendors(b, e + 0.62, (r.middle)(e), f, 1., &[0x8f9396], false);
        }
        _ => {
            // A steel cabinet with a small blue sign.
            let e = (r.at)(t + column + 0.36);
            let q = (r.middle)(e);
            b.box_(Mat::STEEL, e, q, f + 1.1, 0.62, 2.2, 0.5, 0xb3b7b8);
            for s in [-1., 1.] {
                b.box_(Mat::PAINT, e, q + s * 0.314, f + 1.62, 0.01, 0.18, 0.16, 0x1b3f9c);
                b.box_(Mat::BASE, e, q + s * 0.314, f + 0.5, 0.01, 0.3, 0.16, 0x4b4f52);
            }
            let key = sign(b, "Cheongnyangni display", 768., 192., 1.25, display);
            for s in [-1., 1.] {
                hang(t + 7., s * (half - 1.9), top - 0.75, [1.9, 0.475, 0.18], key, 0x2a2c2e);
            }
        }
    }
    if i.rem_euclid(3) != 0 {
        // A plain bench of brown planks on two feet.
        let e = (r.at)(t + 4.6);
        let q = (r.middle)(e);
        b.box_(Mat::PAINT, e, q, f + 0.43, 0.46, 0.07, 1.8, 0x7d5a43);
        for k in [-0.66, 0.66] {
            b.box_(Mat::BASE, e + k, q, f + 0.2, 0.38, 0.4, 0.12, 0x8f9090);
        }
    }
    if i == -3 {
        let name = "Cheongnyangni car mark";
        let fresh = !b.kit.has(crate::material::mat(name));
        let key = sign(b, name, 256., 256., 0.7, car_mark);
        if fresh {
            b.kit.edit(key, false, |m| m.alpha_test = 0.48);
        }
        let e = (r.at)(t + 6.);
        for s in [-1., 1.] {
            let q = (r.middle)(e) + s * (half - 0.75);
            b.pole(Mat::STEEL, e, q, (top + f + 2.1) / 2., 0.025, top - f - 2.1, 0xa5a9ab);
            for v in [-1., 1.] {
                b.face(key, e + v * 0.032, q, f + 2.42, 0.62, 0.62, if v > 0. { PI } else { 0. }, WHITE, 0.);
            }
        }
    }
}
