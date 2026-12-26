//! Ticket halls of the later stages of Line 9, Eonju to VHS Medical Center,
//! which Seoul Metro runs: ticket machines, card adjusters and safety offices.
//! Ticket machines 36502, 36492, 39204, 39199, 39178, 39170, 39148 and 39138,
//! deposit refund 39200, 39179, 39149 and 39130, adjusters 39209, 39172, 39142,
//! 39135, 39122 and 26374. Sizes are read against the wall panels beside them,
//! and places along the walls are estimates.
use crate::canvas::{Align, Baseline, Font, Pen, css, rgba};
use crate::geom::{Vector3, color};
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::{Batch, HALF, WHITE, tint};
use crate::scene::korean_signs::station_font;
use crate::scene::stations::nine_desk::sign;

const NAVY: u32 = 0x2d3b7c;
const STEEL: u32 = 0xc3c7c8;

fn rect(p: &Pen, color: &str, x: f64, y: f64, w: f64, h: f64) {
    p.set_fill_style(css(color));
    p.fill_rect(x, y, w, h);
}
fn write(p: &Pen, text: &str, color: &str, x: f64, y: f64, size: f64, wide: f64) {
    p.set_fill_style(css(color));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(false, text), 700, size));
    p.fill_text(text, x, y, Some(wide));
}
/// Brushed steel, a black name plate with a gold rim, and a red notice over it.
fn front(p: &Pen, w: f64, h: f64, name: &str, latin: &str) {
    rect(p, "#b1ada6", 0., 0., w, h);
    for i in js::range(0., h / 3.) {
        p.set_fill_style(rgba(255., 252., 244., (0.05 + 0.05 * js::sin(i * 1.9)) as f32));
        p.fill_rect(0., i * 3., w, 1.5);
    }
    rect(p, "#2f4a9a", 8., 10., 34., 26.);
    rect(p, "#c23a33", w * 0.36, 8., w * 0.34, 24.);
    write(p, "CCTV 녹화 중", "#fff", w * 0.53, 21., 14., w * 0.3);
    rect(p, "#a98f55", 12., 40., w - 24., 58.);
    rect(p, "#15161a", 12., 45., w - 24., 48.);
    write(p, name, "#fff", w / 2., 63., 25., w - 40.);
    write(p, latin, "#e4e4e0", w / 2., 84., 11., w - 80.);
    // Kick plate and the edges of the door.
    rect(p, "#8d8a84", 0., h - 30., w, 3.);
    rect(p, "#7f7d79", 0., 0., 3., h);
    rect(p, "#7f7d79", w - 3., 0., 3., h);
}
/// The printed guide down the right side, with the dark handle over its edge.
fn strip(p: &Pen, x: f64, y: f64, h: f64) {
    rect(p, "#c9ad74", x - 5., y, 5., h);
    rect(p, "#2a62c0", x, y, 46., h);
    for i in js::range(0., 14.) {
        rect(p, "#dfe8f6", x + 7., y + 40. + i * 15., if i % 4. == 0. { 32. } else { 25. }, if i % 4. == 0. { 7. } else { 3. });
    }
    rect(p, "#1b1d20", x + 48., y + 52., 13., 92.);
}
/// Mouth where cards and change fall.
fn tray(p: &Pen, x: f64, y: f64) {
    rect(p, "#24262a", x, y, 78., 58.);
    rect(p, "#5d6064", x + 10., y + 26., 58., 20.);
}

/// `count` ticket machines and a deposit refund machine in a row along the left
/// wall, from `from` onwards.
pub fn tickets(b: &Batch, left: f64, y: f64, from: f64, count: f64, fits: impl Fn(f64, f64) -> bool) {
    let ticket = sign(b, "nine-late-ticket", 360., 780., 0.3, |p| {
        let (w, h) = (360., 780.);
        front(p, w, h, "1회용 발매·교통카드 충전기", "Ticket Vending and Card Reload Device");
        rect(p, "#1c1e22", 10., 110., w - 20., 208.);
        rect(p, "#0d0f12", 26., 132., w - 52., 172.);
        rect(p, "#cfe6e4", 42., 144., w - 84., 148.);
        rect(p, "#f4f8f6", 42., 144., w - 84., 24.);
        for (i, tone) in ["#e3703a", "#8e3d63", "#74ad45", "#3a87c4"].iter().enumerate() {
            rect(p, tone, 58. + i as f64 * 63., 190., 52., 48.);
        }
        for i in 0..4 {
            rect(p, "#33484c", 78. + f64::from(i) * 52., 262., 42., 13.);
        }
        for (x, y, u, v) in [(16., 328., 74., 62.), (94., 328., 74., 62.), (174., 328., 84., 50.), (174., 384., 84., 62.)] {
            rect(p, "#202226", x, y, u, v);
            rect(p, "#4c4f54", x + 12., y + v * 0.5, u - 24., 7.);
        }
        rect(p, "#eac52c", 16., 394., 152., 50.);
        for i in js::range(0., 4.) {
            rect(p, "#5e5528", 26., 404. + i * 9., 118. - i * 14., 3.);
        }
        strip(p, 276., 326., 420.);
        tray(p, 104., 520.);
    });
    let refund = sign(b, "nine-late-refund", 260., 780., 0.3, |p| {
        let (w, h) = (260., 780.);
        front(p, w, h, "보증금 환급기", "Deposit Refund Device");
        rect(p, "#8b8984", 24., 196., 34., 34.);
        rect(p, "#1d1f23", 104., 186., 126., 72.);
        rect(p, "#e9e2cf", 114., 198., 78., 46.);
        rect(p, "#e07a35", 128., 210., 50., 20.);
        rect(p, "#d8392e", 204., 210., 16., 20.);
        rect(p, "#eef1f2", 136., 274., 88., 44.);
        rect(p, "#7fb4d8", 142., 280., 34., 30.);
        rect(p, "#202226", 136., 326., 94., 66.);
        rect(p, "#5d6064", 154., 350., 58., 12.);
        strip(p, 180., 402., 350.);
        tray(p, 26., 530.);
    });
    let mut d = from;
    for (face, wide) in std::iter::repeat_n((ticket, 0.9), count as usize).chain([(refund, 0.65)]) {
        let mid = d + wide / 2.;
        d += wide + 0.02;
        if !fits(mid, wide / 2.) {
            continue;
        }
        // Navy sides stand a little behind the steel front.
        b.box_(Mat::PAINT, mid, left + 0.35, y + 0.985, 0.66, 1.93, wide - 0.02, NAVY);
        b.box_(Mat::STEEL, mid, left + 0.7, y + 0.985, 0.05, 1.95, wide, STEEL);
        b.box_(Mat::RUBBER, mid, left + 0.36, y + 0.012, 0.7, 0.024, wide - 0.06, 0x3a3c3e);
        b.face(face, mid, left + 0.7275, y + 0.985, wide - 0.012, 1.94, HALF, WHITE, 0.);
        if wide > 0.8 {
            // Hood round the sunken screen.
            for s in [-1., 1.] {
                b.box_(Mat::PAINT, mid + s * 0.41, left + 0.745, y + 1.42, 0.045, 0.52, 0.03, 0x1c1e22);
            }
            b.box_(Mat::PAINT, mid, left + 0.755, y + 1.68, 0.065, 0.03, 0.85, 0x1c1e22);
        }
    }
}

/// Grey card adjuster with a blue rim beside the gates, on the paid side.
pub fn adjuster(b: &Batch, d: f64, left: f64, y: f64) {
    let console = sign(b, "nine-late-console", 300., 256., 0.35, |p| {
        let (w, h) = (300., 256.);
        rect(p, "#c4c8ca", 0., 0., w, h);
        rect(p, "#16181b", 40., 8., w - 80., 34.);
        write(p, "교통카드 정산·충전기", "#fff", w / 2., 26., 19., w - 96.);
        rect(p, "#1d2024", 34., 60., 150., 172.);
        rect(p, "#e9efec", 46., 72., 126., 146.);
        rect(p, "#86a9c0", 62., 100., 94., 70.);
        rect(p, "#d2453a", 214., 76., 22., 22.);
        rect(p, "#e08d31", 214., 112., 38., 14.);
        rect(p, "#24272a", 208., 150., 54., 34.);
    });
    let mouth = sign(b, "nine-late-adjuster", 300., 480., 0.12, |p| {
        let (w, h) = (300., 480.);
        rect(p, "#b2b8bc", 0., 0., w, h);
        rect(p, "#2f51b4", 0., 0., w, 44.);
        rect(p, "#4bb05a", 24., 10., 52., 24.);
        rect(p, "#dfe7f5", 96., 14., 150., 6.);
        rect(p, "#dfe7f5", 96., 26., 110., 4.);
        rect(p, "#2a2d31", 34., 58., 210., 74.);
        rect(p, "#e6bf2e", 50., 104., 40., 20.);
        rect(p, "#54585c", 108., 74., 116., 34.);
        rect(p, "#1c1e21", 14., 60., 14., 96.);
        rect(p, "#8f969a", 0., 148., w, 3.);
    });
    let side = sign(b, "nine-late-side", 160., 480., 0.12, |p| {
        let (w, h) = (160., 480.);
        rect(p, "#2549b0", 0., 0., w, h);
        for (i, text) in ["교통카드", "정산·", "충전기"].iter().enumerate() {
            write(p, text, "#fff", w / 2., 60. + i as f64 * 34., 27., w - 20.);
        }
        for i in js::range(0., 3.) {
            rect(p, "#b9c7ea", 28., 176. + i * 12., 96., 4.);
        }
    });
    const W: f64 = 0.6;
    const GREY: u32 = 0xb9bec1;
    let at = |s: f64, x: f64, h: f64| -> Vector3 { b.coord(d + s * W / 2., left + x, y + h) };
    b.box_(Mat::PAINT, d, left + 0.31, y + 0.5, 0.56, 0.96, W, GREY);
    b.box_(Mat::PAINT, d, left + 0.32, y + 1.02, 0.66, 0.075, W + 0.02, 0x2a4cb2);
    for s in [-1., 1.] {
        // The head leans back over a blue rim.
        b.quad(Mat::PAINT, at(s, 0.03, 1.05), at(s, 0.62, 1.05), at(s, 0.44, 1.5), at(s, 0.03, 1.56), color(0x2a4cb2), 1.);
        b.face(side, d + s * (W / 2. + 0.004), left + 0.19, y + 0.76, 0.3, 0.9, if s > 0. { PI } else { 0. }, WHITE, 0.);
    }
    b.quad(Mat::PAINT, at(-1., 0.62, 1.05), at(1., 0.62, 1.05), at(1., 0.44, 1.5), at(-1., 0.44, 1.5), color(GREY), 1.);
    b.quad(Mat::PAINT, at(-1., 0.44, 1.5), at(1., 0.44, 1.5), at(1., 0.03, 1.56), at(-1., 0.03, 1.56), color(GREY), 1.);
    let lean = js::atan2(0.18, 0.45);
    b.face(console, d, left + 0.535, y + 1.277, W - 0.05, 0.46, HALF, WHITE, -lean);
    b.face(mouth, d, left + 0.594, y + 0.5, W - 0.03, 0.94, HALF, WHITE, 0.);
}

/// What the wall of the safety office looks like.
#[derive(Clone, Copy, PartialEq)]
enum Office {
    /// Long window with posters and a plain grey door in the panelled wall:
    /// 36503, 39205, 35194 and 43151.
    Counter,
    /// Frosted glass from the floor up between posts of this colour.
    /// Steel 39180, 39173, 39151 and 39119, dark 39139 and 39132.
    Glass(u32),
}
impl Office {
    /// Seonjeongneung, Seokchon and Olympic Park have no photograph of theirs
    /// and take the commonest one.
    fn of(id: &str) -> Self {
        match id {
            "926" | "928" | "929" | "930" => Self::Counter,
            "935" | "937" => Self::Glass(0x34383b),
            _ => Self::Glass(STEEL),
        }
    }
}
/// A lit room behind glass, frosted from `frost` of the height down.
fn inside(p: &Pen, w: f64, h: f64, frost: f64) {
    rect(p, "#a9b6b1", 0., 0., w, h);
    rect(p, "#ced7d3", 0., 0., w, h * 0.2);
    for i in js::range(0., 3.) {
        rect(p, "#fbfdfc", w * (0.06 + i * 0.33), h * 0.06, w * 0.22, h * 0.03);
    }
    rect(p, "#bdbbb0", w * 0.08, h * 0.3, w * 0.26, h * 0.5);
    rect(p, "#838a88", w * 0.46, h * 0.36, w * 0.18, h * 0.4);
    rect(p, "#d3d1c7", w * 0.72, h * 0.28, w * 0.2, h * 0.5);
    // Stripes that close up towards the frosted lower half.
    for i in js::range(0., 10.) {
        p.set_fill_style(rgba(214., 226., 222., 0.78));
        p.fill_rect(0., h * (frost - 0.2 + i * 0.02), w, h * (0.004 + i * 0.0017));
    }
    p.set_fill_style(rgba(196., 211., 206., 0.94));
    p.fill_rect(0., h * frost, w, h * (1. - frost));
}
/// The ringed i over the name of the office.
fn badge(p: &Pen, x: f64, y: f64, r: f64, ink: &str) {
    p.set_stroke_style(css(ink));
    p.set_line_width(r * 0.13);
    p.begin_path();
    p.arc(x, y, r, 0., PI * 2.);
    p.stroke();
    write(p, "i", ink, x, y + r * 0.04, r * 1.4, r);
}
/// Safety office on the right wall next to the gates, `y` to `top` high.
pub fn office(b: &Batch, id: &str, right: f64, y: f64, top: f64, gate: f64) {
    let x = right - 0.035;
    let from = gate + 0.5;
    let post = |d: f64, low: f64, high: f64, c: u32| b.box_(Mat::STEEL, d, x, y + (low + high) / 2., 0.055, high - low, 0.06, c);
    let rail = |u: f64, v: f64, h: f64, c: u32| b.box_(Mat::STEEL, (u + v) / 2., x, y + h, 0.055, 0.05, v - u, c);
    match Office::of(id) {
        Office::Counter => {
            let view = sign(b, "nine-late-counter", 960., 400., 0.8, |p| {
                let (w, h) = (960., 400.);
                inside(p, w, h, 0.62);
                // Two maps hang behind the upper panes and the frosting carries the name.
                for x in [500., 734.] {
                    rect(p, "#3b3f45", x, 14., 212., 174.);
                    rect(p, "#eef0ee", x + 5., 32., 202., 150.);
                    for (i, tone) in ["#3a63ae", "#4aa35a", "#e08a3a", "#7a5a9a", "#c9a53a"].iter().enumerate() {
                        let k = i as f64;
                        p.set_stroke_style(css(tone));
                        p.set_line_width(2.5);
                        p.begin_path();
                        p.move_to(x + 14., 56. + k * 24.);
                        p.line_to(x + 70. + k * 12., 62. + (k * 37.) % 90.);
                        p.line_to(x + 196., 50. + (k * 53.) % 116.);
                        p.stroke();
                    }
                }
                for x in [130., 610., 846.] {
                    write(p, "서울지하철", "#66757a", x, 318., 22., 170.);
                }
            });
            let plate = sign(b, "nine-late-plate", 256., 128., 0.3, |p| {
                let (w, h) = (256., 128.);
                rect(p, "#6b6f73", 0., 0., w, h);
                badge(p, 40., 64., 20., "#fff");
                write(p, "고객안전실", "#fff", 156., 52., 34., 170.);
                write(p, "Customer Safety Office", "#e6e6e2", 156., 88., 14., 170.);
            });
            let (sill, head, wide) = (0.96, 2.06, 2.3);
            let to = from + wide;
            b.face(view, from + wide / 2., x, y + (sill + head) / 2., wide, head - sill, -HALF, tint(WHITE, 1.15), 0.);
            for i in js::range_to(0., 4.) {
                post(from + wide * i / 4., sill, head, STEEL);
            }
            for h in [sill, (sill + head) / 2. - 0.06, head] {
                rail(from, to, h, STEEL);
            }
            // Plain grey door in a darker frame, with its plate beside it.
            let door = to + 0.98;
            b.box_(Mat::PAINT, door, right - 0.025, y + 1.08, 0.05, 2.16, 1.08, 0x7d8182);
            b.box_(Mat::PAINT, door, right - 0.045, y + 1.05, 0.03, 2.08, 0.94, 0xc3c6c5);
            b.box_(Mat::STEEL, door - 0.38, right - 0.085, y + 1.02, 0.05, 0.05, 0.13, 0x8d9294);
            b.box_(Mat::STEEL, door + 0.2, right - 0.09, y + 1.98, 0.05, 0.06, 0.26, 0x8d9294);
            b.face(plate, to + 0.22, right - 0.02, y + 1.9, 0.34, 0.17, -HALF, WHITE, 0.);
        }
        Office::Glass(frame) => {
            let pane = sign(b, "nine-late-pane", 320., 640., 0.8, |p| {
                let (w, h) = (320., 640.);
                inside(p, w, h, 0.58);
                badge(p, w * 0.72, h * 0.22, 26., "#4a5558");
                write(p, "고객안전실", "#4a5558", w * 0.72, h * 0.3, 26., 150.);
                rect(p, "#f4f4ef", w * 0.1, h * 0.36, 74., 52.);
                rect(p, "#4d86c6", w * 0.1, h * 0.36, 74., 12.);
            });
            let plain = sign(b, "nine-late-glass", 320., 640., 0.8, |p| inside(p, 320., 640., 0.58));
            let leaf = sign(b, "nine-late-doors", 480., 640., 0.8, |p| {
                let (w, h) = (480., 640.);
                inside(p, w, h, 0.48);
                rect(p, "#8d9496", w / 2. - 3., 0., 6., h);
                for s in [-1., 1.] {
                    let x = w / 2. + s * 24.;
                    rect(p, "#eceeee", x - 5., h * 0.36, 10., h * 0.34);
                    rect(p, "#8f9698", x + 3., h * 0.36, 2., h * 0.34);
                    disc(p, "#2f63b0", w / 2. + s * 130., h * 0.42, 15.);
                    rect(p, "#e9ecec", w / 2. + s * 130. - 10., h * 0.42 - 3., 20., 5.);
                }
                rect(p, "#f6f5ef", 46., 200., 74., 54.);
                rect(p, "#7c2f66", 46., 200., 74., 14.);
            });
            let (head, high) = (2.24, js::min(2.72, top - y - 0.12));
            let mut d = from;
            for (key, wide, door) in [(pane, 1.08, false), (leaf, 1.72, true), (plain, 1.08, false)] {
                let mid = d + wide / 2.;
                let (low, up) = if door { (0.03, head) } else { (0.1, high) };
                b.face(key, mid, x, y + (low + up) / 2., wide, up - low, -HALF, tint(WHITE, 1.1), 0.);
                if door {
                    // Clear light over the door, and two bars to pull.
                    b.box_(Mat::GLASS, mid, x, y + (head + high) / 2., 0.012, high - head, wide, 0xb7c8c4);
                    b.box_(Mat::PAINT, mid, x + 0.02, y + (head + high) / 2., 0.01, high - head, wide, 0xb4bfbb);
                    for s in [-1., 1.] {
                        b.box_(Mat::STEEL, mid + s * 0.085, x - 0.06, y + 1.1, 0.03, 0.78, 0.03, 0xd7dadb);
                    }
                } else {
                    rail(d, d + wide, 0.06, frame);
                    rail(d, d + wide, 1.02, frame);
                }
                post(d, 0., high, frame);
                d += wide;
            }
            post(d, 0., high, frame);
            rail(from, d, head, frame);
            rail(from, d, high, frame);
        }
    }
}
fn disc(p: &Pen, color: &str, x: f64, y: f64, r: f64) {
    p.set_fill_style(css(color));
    p.begin_path();
    p.arc(x, y, r, 0., PI * 2.);
    p.fill();
}
