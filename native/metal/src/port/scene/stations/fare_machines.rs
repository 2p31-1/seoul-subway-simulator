//! Fronts of the machines that sell single tickets and load cards. The railway
//! has charcoal ones with a red and a yellow frame for the card over a bare steel
//! foot: 26256, 36069, 40794, 19748 and 19711. Incheon has ivory ones between
//! bent navy wings: 25933, 26135, 27826, 18891 and 40619. Those of the city are
//! in nine_late.rs. Sizes are estimates against the wall panels beside them.
use super::nine_desk::sign;
use super::nine_late;
use crate::canvas::{Align, Baseline, Font, Pen, css};
use crate::js;
use crate::lines::Line;
use crate::material::Mat;
use crate::operators::Operator;
use crate::scene::geometry::*;
use crate::scene::korean_signs::{station_font, station_operator};

#[derive(Clone, Copy, PartialEq)]
pub enum Make {
    City,
    Rail,
    Incheon,
    /// Green all over on the Seohae Line (18725).
    West,
}
/// Lines whose machines no photograph shows get those of the railway.
pub fn make(line: &Line, id: &str) -> Option<Make> {
    // Line 9 and the Gimpo line have fronts of their own in concourse.rs.
    if line.code.starts_with("K9") || line.code == "Km" {
        return None;
    }
    Some(match station_operator(line, id, false) {
        Some(Operator::City) => Make::City,
        Some(Operator::Incheon) => Make::Incheon,
        _ => Make::Rail,
    })
}

const W: f64 = 432.;
const H: f64 = 960.;

fn rect(p: &Pen, color: &str, x: f64, y: f64, w: f64, h: f64) {
    p.set_fill_style(css(color));
    p.fill_rect(x, y, w, h);
}
fn round(p: &Pen, color: &str, [x, y, w, h]: [f64; 4], r: f64) {
    p.set_fill_style(css(color));
    p.begin_path();
    p.round_rect(x, y, w, h, r);
    p.fill();
}
fn write(p: &Pen, text: &str, color: &str, x: f64, y: f64, size: f64, wide: f64) {
    p.set_fill_style(css(color));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(false, text), 700, size));
    p.fill_text(text, x, y, Some(wide));
}
/// A slot in a dark plate with a small label over it.
fn slot(p: &Pen, [x, y, w, h]: [f64; 4], label: &str) {
    rect(p, label, x + w * 0.12, y - 14., w * 0.76, 8.);
    round(p, "#17191b", [x, y, w, h], 5.);
    rect(p, "#5a5e61", x + w * 0.16, y + h * 0.45, w * 0.68, 5.);
}
/// Frame that a card is laid into.
fn cradle(p: &Pen, color: &str, [x, y]: [f64; 2]) {
    round(p, color, [x, y, 92., 78.], 6.);
    rect(p, "#1b1412", x + 14., y + 14., 64., 46.);
    rect(p, "#d8d4c8", x + 22., y + 26., 48., 30.);
}
/// Mouth where cards and change fall.
fn mouth(p: &Pen, [x, y, w, h]: [f64; 4]) {
    round(p, "#101213", [x, y, w, h], 7.);
    rect(p, "#3c4144", x + 8., y + h * 0.55, w - 16., h * 0.32);
}

/// How much of the railway's machine is seen, and what it is clad in.
#[derive(Clone, Copy, PartialEq)]
pub enum Cut {
    /// Down to the floor.
    Whole,
    /// Let into a wall above its foot (19735, 19748).
    Hung,
    /// Bare steel all over (37040).
    Bare,
    /// Green sheet down to the floor (18725).
    Green,
}
/// Metres across and down of a front 0.87 m wide.
pub fn size(cut: Cut) -> [f64; 2] {
    [0.87, 0.87 * if cut == Cut::Hung { HUNG } else { H } / W]
}
const HUNG: f64 = 700.;
pub fn rail(b: &Batch, cut: Cut) -> Mat {
    let name = match cut {
        Cut::Whole => "Fare machine rail",
        Cut::Hung => "Fare machine rail hung",
        Cut::Bare => "Fare machine rail bare",
        Cut::Green => "Fare machine rail green",
    };
    sign(b, name, W, if cut == Cut::Hung { HUNG } else { H }, 0.34, |p| {
        let green = cut == Cut::Green;
        rect(p, if cut == Cut::Bare { "#a4a7a6" } else if green { "#5f9136" } else { "#3b3e40" }, 0., 0., W, H);
        rect(p, if green { "#3f6a22" } else { "#22366f" }, 0., 0., W, 62.);
        write(p, "1회용발매·교통카드 충전기", "#fff", W / 2., 26., 30., W - 40.);
        write(p, "Ticket Vending and Card Reload Device", "#cfd6e6", W / 2., 49., 13., W - 90.);
        // The sunken screen with its four choices.
        rect(p, "#0c0d0e", 34., 92., 364., 262.);
        rect(p, "#eef4f4", 58., 110., 292., 208.);
        rect(p, "#b9d7ee", 58., 110., 292., 40.);
        for (i, tone) in ["#7db63f", "#e58a35", "#c9423c", "#3f86c4"].iter().enumerate() {
            round(p, tone, [72. + i as f64 * 68., 176., 60., 62.], 8.);
            rect(p, "#ffffffb0", 84. + i as f64 * 68., 206., 36., 7.);
        }
        rect(p, "#4b91cf", 58., 292., 292., 26.);
        rect(p, "#d9642f", 150., 366., 110., 24.);
        rect(p, "#2a2d2f", 0., 402., W, 4.);
        // Card cradles, coins and notes.
        cradle(p, "#c02a33", [34., 432.]);
        cradle(p, "#e6b325", [150., 424.]);
        slot(p, [272., 436., 92., 66.], "#c9cdce");
        rect(p, "#7fd06a", 380., 446., 16., 12.);
        mouth(p, [34., 536., 88., 92.]);
        mouth(p, [146., 548., 118., 72.]);
        slot(p, [292., 548., 72., 44.], "#c9cdce");
        // The steel foot stands out a little under the panel.
        rect(p, "#d6d8d6", 0., 656., W, 8.);
        rect(p, if green { "#588a31" } else { "#a9acab" }, 0., 664., W, H - 664.);
        for i in js::range(0., if green { 0. } else { 98. }) {
            rect(p, if i % 2. == 0. { "#ffffff1c" } else { "#0000000e" }, 0., 664. + i * 3., W, 1.5);
        }
        rect(p, "#6f7272", 0., H - 34., W, 3.);
        rect(p, "#4c4f50", 0., H - 14., W, 14.);
    })
}
fn incheon(b: &Batch) -> Mat {
    sign(b, "Fare machine Incheon", W, H, 0.34, |p| {
        rect(p, "#d3d1c6", 0., 0., W, H);
        rect(p, "#1f2a60", 0., 0., W, 66.);
        rect(p, "#b0863c", 0., 66., W, 5.);
        write(p, "1회용발매·교통카드 충전기", "#fff", W / 2., 27., 30., W - 40.);
        write(p, "Ticket Vending and Card Reload Device", "#cfd6e6", W / 2., 51., 13., W - 90.);
        round(p, "#17191c", [48., 112., 274., 180.], 8.);
        rect(p, "#8fc3ea", 60., 124., 250., 156.);
        rect(p, "#c9e4f6", 60., 124., 250., 60.);
        for (i, tone) in ["#e58a35", "#9a4fa5", "#5cae4c", "#6fb5c9"].iter().enumerate() {
            p.set_fill_style(css(tone));
            p.begin_path();
            p.arc(96. + i as f64 * 59., 196., 25., 0., PI * 2.);
            p.fill();
            round(p, "#3a78bd", [78. + i as f64 * 59., 246., 36., 18.], 9.);
        }
        rect(p, "#7d2c2c", 338., 122., 36., 22.);
        round(p, "#d13a32", [340., 262., 18., 18.], 9.);
        cradle(p, "#bb2430", [42., 372.]);
        cradle(p, "#e8b021", [152., 366.]);
        slot(p, [262., 372., 54., 82.], "#4c5052");
        // Notes and coins the machine takes.
        rect(p, "#f6f5ef", 328., 360., 76., 104.);
        rect(p, "#c8323a", 334., 366., 64., 12.);
        for (i, tone) in ["#58b06a", "#e9d23f", "#e9d23f", "#8fc7d8"].iter().enumerate() {
            rect(p, tone, 336. + (i % 2) as f64 * 31., 386. + (i / 2) as f64 * 36., 27., 30.);
        }
        mouth(p, [44., 508., 64., 62.]);
        mouth(p, [146., 494., 112., 78.]);
        slot(p, [306., 506., 66., 56.], "#4c5052");
        // Everything under the ledge is one plain sheet.
        rect(p, "#efede4", 0., 622., W, 10.);
        rect(p, "#c4c2b7", 0., 632., W, H - 632.);
        rect(p, "#8e8f8a", 0., H - 58., W, 4.);
        rect(p, "#a8aaa8", 0., H - 54., W, 54.);
    })
}

/// `count` machines in a row along the left wall, from `from` onwards.
pub fn machines(b: &Batch, make: Make, [left, y]: [f64; 2], from: f64, count: f64, fits: impl Fn(f64, f64) -> bool) {
    if make == Make::City {
        return nine_late::tickets(b, left, y, from, count - 1., fits);
    }
    let (face, body, wing) = match make {
        Make::Rail => (rail(b, Cut::Whole), 0x5b5f61, 0x17191b),
        Make::West => (rail(b, Cut::Green), 0x5f9136, 0x2c3a20),
        _ => (incheon(b), 0xc9c7bd, 0x1f2a4f),
    };
    for i in js::range(0., count) {
        let d = from + 0.45 + i * 0.94;
        if !fits(d, 0.45) {
            continue;
        }
        b.box_(Mat::PAINT, d, left + 0.35, y + 0.96, 0.66, 1.92, 0.88, body);
        b.face(face, d, left + 0.686, y + 0.97, 0.87, 1.93, HALF, WHITE, 0.);
        b.box_(Mat::RUBBER, d, left + 0.36, y + 0.012, 0.66, 0.024, 0.84, 0x2f3133);
        // A hood over the screen and wings that narrow towards the foot.
        b.box_(Mat::PAINT, d, left + 0.735, y + 1.925, 0.11, 0.03, 0.9, wing);
        for o in [-1., 1.] {
            for (h, high, deep) in [(1.69, 0.44, 0.11), (1.33, 0.28, 0.085), (1.07, 0.24, 0.05)] {
                b.box_(Mat::PAINT, d + o * 0.436, left + 0.68 + deep / 2., y + h, deep, high, 0.028, wing);
            }
        }
        // Lower edge of the panel.
        b.box_(Mat::STEEL, d, left + 0.7, y + if make != Make::Incheon { 0.61 } else { 0.665 }, 0.04, 0.022, 0.87, 0xc3c6c5);
    }
}
