//! src/scene/stations/platform-charts.ts
use super::platform_form::Leaning;
use crate::canvas::{Align, Baseline, Cap, Font, Join, Pen, hex};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, HALF, PI, WHITE};
use crate::scene::korean_signs::station_font;
use crate::scene::signs::SignKey;

// Charts on the platforms of Lines 5 and 6: the network map stuck on the fixed
// glass between the doors, and the framed boards on the wall. Read off the
// photographs listed in docs/seoul-platform-form.md. The drawings are our own
// and only follow the general look of the printed sheets.
#[derive(Clone, Copy, Debug)]
pub struct Charts {
    pub network: SignKey,
    pub guide: SignKey,
    pub sos: SignKey,
    pub screen: SignKey,
}
/// Pictures behind `Charts`: name, size, brightness and drawing.
pub const NETWORK: (&str, (usize, usize), f64) = ("network", (640, 448), 0.95);
pub const GUIDE: (&str, (usize, usize), f64) = ("guide", (768, 384), 0.95);
pub const SOS: (&str, (usize, usize), f64) = ("sos", (128, 112), 1.);
pub const SCREEN: (&str, (usize, usize), f64) = ("platform-screen", (320, 144), 1.);

#[allow(clippy::too_many_arguments)]
fn write(p: &Pen, t: &str, x: f64, y: f64, size: f64, width: f64, color: u32, align: Align) {
    p.set_fill_style(hex(color));
    p.set_font(Font::new(station_font(false, t), 600, size));
    p.set_text_align(align);
    p.set_text_baseline(Baseline::Middle);
    p.fill_text(t, x, y, width);
}
fn fill(p: &Pen, color: u32, x: f64, y: f64, w: f64, h: f64) {
    p.set_fill_style(hex(color));
    p.fill_rect(x, y, w, h);
}
/// Loose diagram of the lines, on a sheet of 640 by 448.
const TRACKS: [(u32, &[[f64; 2]]); 12] = [
    (0x31a354, &[[238., 196.], [318., 176.], [398., 176.], [430., 206.], [430., 262.], [398., 292.], [262., 292.], [214., 262.], [214., 216.], [238., 196.]]),
    (0x2a4aa0, &[[30., 330.], [150., 330.], [214., 268.], [284., 212.], [284., 150.], [392., 150.], [470., 92.], [470., 70.]]),
    (0xe07b30, &[[96., 84.], [196., 84.], [262., 150.], [336., 212.], [372., 292.], [372., 330.], [470., 362.]]),
    (0x3f9fd0, &[[330., 76.], [330., 150.], [306., 212.], [306., 330.], [250., 392.], [110., 392.]]),
    (0x7f55b0, &[[34., 196.], [120., 196.], [176., 240.], [250., 240.], [330., 200.], [460., 200.], [520., 150.], [600., 150.]]),
    (0x7f55b0, &[[500., 170.], [540., 232.], [600., 232.]]),
    (0xb5642c, &[[150., 130.], [206., 130.], [206., 176.], [270., 226.], [350., 226.], [430., 160.], [520., 110.]]),
    (0x6c7a2c, &[[540., 76.], [448., 120.], [448., 330.], [330., 330.], [200., 350.], [60., 350.]]),
    (0xd8588c, &[[520., 196.], [486., 262.], [486., 330.], [540., 378.]]),
    (0xb7a04a, &[[34., 236.], [176., 268.], [262., 310.], [420., 310.], [560., 280.]]),
    (0x74bfa6, &[[60., 150.], [176., 176.], [300., 196.], [420., 226.], [600., 196.]]),
    (0xe0b030, &[[430., 196.], [430., 330.], [400., 410.], [560., 410.]]),
];
pub fn network(p: &Pen) {
    let (w, h) = (640., 448.);
    fill(p, 0xf6f7f5, 0., 0., w, h);
    fill(p, 0x4b5157, 0., 0., w, 36.);
    write(p, "광역전철 노선도", 16., 19., 22., 200., 0xf6f7f5, Align::Left);
    p.set_line_join(Join::Round);
    p.set_line_cap(Cap::Round);
    for (color, points) in TRACKS {
        p.set_stroke_style(hex(color));
        p.set_line_width(5.);
        p.begin_path();
        p.move_to(points[0][0], points[0][1]);
        for &[x, y] in &points[1..] {
            p.line_to(x, y);
        }
        p.stroke();
        p.set_line_width(1.4);
        for pair in points.windows(2) {
            let ([x, y], [u, v]) = (pair[0], pair[1]);
            let n = js::max(1., js::round(js::hypot(&[u - x, v - y]) / 17.));
            for k in js::range(0., n) {
                p.begin_path();
                p.arc(x + (u - x) * k / n, y + (v - y) * k / n, 2.6, 0., 7.);
                p.set_fill_style(hex(0xffffff));
                p.fill();
                p.stroke();
            }
        }
    }
}
pub fn guide(p: &Pen) {
    let (w, h) = (768., 384.);
    fill(p, 0x9a9ea0, 0., 0., w, h);
    fill(p, 0x3f4d6b, 0., 0., w, 82.);
    write(p, "종합안내도", w / 2. - 20., 42., 40., 240., 0xffffff, Align::Right);
    write(p, "Information", w / 2., 44., 24., 170., 0xdfe4ec, Align::Left);
    for (x, wide, tone) in [(10., 188., 0xdfe6e2), (206., 188., 0xeef1f2), (402., 96., 0xf4f4ee), (506., 252., 0xdbe6d3)] {
        fill(p, tone, x, 92., wide, 282.);
        if wide < 100. {
            fill(p, 0xe9c52f, x, 92., wide, 30.);
            for i in js::range(0., 20.) {
                fill(p, 0x7f8486, x + 8., 132. + i * 12., wide - 18. - i * 7. % 30., 3.);
            }
        } else if x == 206. {
            // Section through the station.
            for (i, c) in [0xc9b283, 0xa9bccb, 0xd79a63].into_iter().enumerate() {
                let low = i as f64 * 52.;
                p.set_fill_style(hex(c));
                p.begin_path();
                p.move_to(x + 26., 190. + low);
                p.line_to(x + 150., 158. + low);
                p.line_to(x + 166., 178. + low);
                p.line_to(x + 42., 212. + low);
                p.fill();
            }
        } else {
            // Streets around it.
            p.set_stroke_style(hex(0xfbfbf8));
            for i in js::range(0., 7.) {
                p.set_line_width(if i % 3. != 0. { 4. } else { 11. });
                p.begin_path();
                p.move_to(x, 120. + i * 40.);
                p.line_to(x + wide, 100. + i * 42.);
                p.stroke();
                p.begin_path();
                p.move_to(x + 14. + i * wide / 7., 92.);
                p.line_to(x + 4. + i * wide / 6.6, 374.);
                p.stroke();
            }
            if wide > 200. {
                fill(p, 0x8fc0dd, x, 226., wide, 20.);
            }
        }
    }
}
pub fn sos(p: &Pen) {
    let (w, h) = (128., 112.);
    fill(p, 0xb8201c, 0., 0., w, h);
    p.set_fill_style(hex(0xf0e28a));
    // Handset over the letters.
    p.save();
    p.translate(w / 2., 40.);
    p.rotate(-0.7);
    p.fill_rect(-28., -6., 56., 10.);
    for x in [-28., 14.] {
        p.fill_rect(x, -6., 14., 22.);
    }
    p.restore();
    write(p, "SOS", w / 2., 91., 31., 110., 0xffffff, Align::Center);
}
/// Right half of the photographed screens: a plain safety notice. The left half
/// shows train times on the real ones and stays a dark route bar here.
pub fn screen(p: &Pen) {
    let (w, h) = (320., 144.);
    fill(p, 0x12181d, 0., 0., w, h);
    write(p, "승강장 안내", 14., 26., 21., 130., 0xf0a840, Align::Left);
    write(p, "Platform", 14., 52., 14., 130., 0xc8d2d8, Align::Left);
    fill(p, 0x38474f, 14., 88., 132., 5.);
    for i in [0., 1., 2., 3.] {
        p.set_fill_style(hex(if i == 2. { 0xf0a840 } else { 0x8fa3ad }));
        p.begin_path();
        p.arc(20. + i * 40., 90., 6., 0., 7.);
        p.fill();
    }
    fill(p, 0xe8eef0, 160., 8., w - 168., h - 16.);
    fill(p, 0x2f6fb0, 160., 8., w - 168., 28.);
    let middle = (152. + w) / 2.;
    write(p, "안전 안내", middle, 23., 17., 130., 0xffffff, Align::Center);
    write(p, "안전문에", middle, 66., 22., 130., 0x26343c, Align::Center);
    write(p, "기대지 마세요", middle, 98., 22., 136., 0x26343c, Align::Center);
}

/// Map on the platform side of a fixed pane.
pub fn glass_chart(b: &Batch, charts: &Charts, d: f64, x: f64, s: f64, f: f64) {
    let w = 1.16;
    b.face(charts.network, d, x + s * 0.026, f + 1.47, w, w * 0.7, s * HALF, WHITE, 0.);
}
/// How far a leaning wall stands into the room, nothing at a plumb one.
fn depth(lean: Option<Leaning>, h: f64) -> f64 {
    lean.map_or(0., |lean| lean.at(h))
}
/// Framed board across the colour band. Line 6 hangs the wide board with a
/// dark blue heading, Line 5 a single sheet in a steel frame.
#[allow(clippy::too_many_arguments)]
pub fn wall_chart(b: &Batch, charts: &Charts, d: f64, x: f64, s: f64, f: f64, wide: bool, lean: Option<Leaning>) {
    let (w, h, print) = if wide { (2.7, 1.35, charts.guide) } else { (1.55, 1.09, charts.network) };
    let y = f + 1.6;
    // On a leaning wall the frame spans the curve like a chord.
    let (low, high) = (depth(lean, 1.6 - h / 2.), depth(lean, 1.6 + h / 2.));
    let tilt = js::atan((high - low) / h);
    let q = x + s * (low + high) / 2.;
    b.box_r(Mat::STEEL, d, q + s * 0.035, y, 0.07, h + 0.07, w + 0.07, 0xa4a8a9, 0., 0., -s * tilt);
    b.face(print, d, q + s * (0.074 + b.print_gap(d)), y, w, h, s * HALF, WHITE, tilt);
}
/// Red box square to the wall and a yellow telephone under it.
pub fn wall_phone(b: &Batch, charts: &Charts, d: f64, x: f64, s: f64, f: f64, lean: Option<Leaning>) {
    let y = f + 2.42;
    let out = x + s * (0.2 + depth(lean, 2.42));
    let x = x + s * depth(lean, 1.4);
    b.box_(Mat::PAINT, d, out, y, 0.36, 0.32, 0.09, 0xa81e1b);
    for o in [-1., 1.] {
        b.face(charts.sos, d + o * (0.047 + b.print_gap(d)), out, y, 0.34, 0.3, if o < 0. { 0. } else { PI }, WHITE, 0.);
    }
    b.box_(Mat::STEEL, d, x + s * 0.02, f + 1.4, 0.04, 0.5, 0.3, 0x9da1a2);
    b.box_(Mat::PAINT, d, x + s * 0.08, f + 1.4, 0.1, 0.36, 0.22, 0xe0b81f);
    b.box_(Mat::RUBBER, d - 0.06, x + s * 0.14, f + 1.4, 0.05, 0.24, 0.05, 0x1c1e20);
}
/// Litter basket of black bars with a clear bag in each half.
pub fn wire_basket(b: &Batch, d: f64, x: f64, f: f64) {
    let black = 0x1b1c1e;
    let (w, l) = (0.42, 0.86);
    for o in [-1., 1.] {
        for q in [-1., 1.] {
            b.box_(Mat::STEEL, d + o * l / 2., x + q * w / 2., f + 0.43, 0.03, 0.86, 0.03, black);
        }
    }
    for y in [f + 0.12, f + 0.5, f + 0.86] {
        for q in [-1., 1.] {
            b.box_(Mat::STEEL, d, x + q * w / 2., y, 0.022, 0.025, l, black);
        }
        for o in [-1., 0., 1.] {
            b.box_(Mat::STEEL, d + o * l / 2., x, y, w, 0.025, 0.022, black);
        }
    }
    for q in [-1., 1.] {
        for i in [1., 2., 3., 5., 6., 7.] {
            b.box_(Mat::STEEL, d - l / 2. + l * i / 8., x + q * w / 2., f + 0.49, 0.01, 0.74, 0.01, black);
        }
    }
    for o in [-1., 1.] {
        for i in [1., 2., 3.] {
            b.box_(Mat::STEEL, d + o * l / 2., x - w / 2. + w * i / 4., f + 0.49, 0.01, 0.74, 0.01, black);
        }
        b.box_(Mat::BASE, d + o * l / 4., x, f + 0.42, w - 0.07, 0.56, l / 2. - 0.07, if o < 0. { 0xc3c8c9 } else { 0xd3d5d2 });
    }
}
/// Red fire cabinet with a pale notice, and an extinguisher on the floor.
pub fn wall_cabinet(b: &Batch, d: f64, x: f64, s: f64, f: f64, lean: Option<Leaning>) {
    let y = f + 1.28;
    let q = x + s * depth(lean, 1.28);
    b.box_(Mat::PAINT, d, q + s * 0.06, y, 0.12, 0.72, 0.5, 0xb02a22);
    b.box_(Mat::BASE, d, q + s * 0.123, y + 0.12, 0.006, 0.3, 0.36, 0xd9d5cb);
    b.box_(Mat::BASE, d, q + s * 0.124, y - 0.2, 0.006, 0.1, 0.36, 0x7d1c17);
    b.box_(Mat::PAINT, d + 0.62, x + s * 0.16, f + 0.28, 0.13, 0.44, 0.13, 0xb8231c);
    b.box_(Mat::RUBBER, d + 0.62, x + s * 0.16, f + 0.54, 0.05, 0.08, 0.09, 0x1c1e20);
}
/// Pairs of displays that hang from the ceiling over every second door, turned
/// both ways along the platform and tilted down. `signs` is the phase of the
/// hanging signs, one every 12.4 m, which the displays keep clear of. The two
/// meet at the wall side like a V, with the pole between them.
#[allow(clippy::too_many_arguments)]
pub fn hanging_displays(b: &Batch, charts: &Charts, doors: &[f64], edge: f64, s: f64, f: f64, ceiling: f64, signs: f64) {
    let (x, y, tilt) = (edge + s * 0.62, f + 2.76, 0.22);
    for &door in doors.iter().skip(1).step_by(2) {
        let near = ((door - signs) % 12.4 + 18.6) % 12.4 - 6.2;
        let d = if !WEB_LOOK {
            // The pair reaches 0.8 m to both sides. It would hide the board, and the
            // screen that hangs 2.15 m beyond every third one.
            door - near + if near > -2.4 && near < 1.075 { -2.4 } else if near >= 1.075 && near < 4.55 { 4.55 } else { near }
        } else if js::abs(near) < 0.9 {
            door + if near < 0. { -1.1 } else { 1.1 }
        } else {
            door
        };
        // Any closer and the boards, 1.06 m wide, run through each other.
        let reach = if WEB_LOOK { 0.17 } else { 0.47 };
        let stem = if WEB_LOOK { x } else { x + s * js::sin(HALF * 0.42) * reach };
        b.pole(Mat::STEEL, d, stem, (y + ceiling) / 2., 0.022, ceiling - y, 0x4a4d50);
        if !WEB_LOOK {
            b.box_(Mat::STEEL, d, stem, y, 0.04, 0.05, 2. * js::cos(HALF * 0.42) * reach, 0x4a4d50);
        }
        for o in [-1., 1.] {
            let yaw = if o < 0. { s * HALF * 0.42 } else { PI - s * HALF * 0.42 };
            let at = |out: f64| (d - js::cos(yaw) * out, x + js::sin(yaw) * out, y - js::sin(tilt) * out);
            let (u, v, h) = at(reach);
            b.box_r(Mat::RUBBER, u, v, h, 1.06, 0.5, 0.1, 0x1c1e21, yaw, tilt, 0.);
            let (u, v, h) = at(reach + 0.054);
            b.box_r(charts.screen, u, v, h, 1., 0.45, 0.006, 0xffffff, yaw, tilt, 0.);
        }
    }
}
