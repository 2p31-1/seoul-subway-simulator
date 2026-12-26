//! What hangs beside the name boards on the platform walls of Lines 5 to 8:
//! the red case with three hand lamps (휴대용 비상조명등) and the steel fire
//! hydrant box with its round alarm lamp.
//!
//! Seen beside the board at Gaehwasan, Gimpo International Airport, Songjeong,
//! Magok, Haengdang, Gwangnaru, Cheonho and Konkuk University. Hydrants beside
//! it are seen at Cheonho and Konkuk University. The other stations have the
//! same pieces as an estimate. Sizes are read against the height of the name
//! strip, not measured.
use super::hall_fittings::print;
use super::platform_charts::wire_basket;
use crate::canvas::{Pen, css};
use crate::js::PI;
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::geometry::Batch;

/// On which side of the board the lamps hang for someone who faces the wall.
fn lamp_side(id: &str) -> f64 {
    match id {
        "511" | "514" | "539" | "546" => 1.,
        _ => -1.,
    }
}

pub struct Spot {
    /// Middle of the name board along the track.
    pub d: f64,
    /// Face of the wall, and the way it looks.
    pub x: f64,
    pub sign: f64,
    pub floor: f64,
    /// Underside of the ceiling.
    pub top: f64,
    /// How far a leaning wall stands into the room at the height of the signs.
    pub lean: f64,
}

/// `count` numbers the boards along the wall, `free` tells whether something
/// 0.8 m wide can stand there.
pub fn wall_safety(b: &Batch, id: &str, spot: &Spot, count: usize, free: impl Fn(f64) -> bool) {
    let &Spot { d, x, sign, floor: f, top, lean } = spot;
    let right = -sign * lamp_side(id);
    // Once along each wall, between the wing of a board and the next bay. The
    // bay is an estimate.
    if !WEB_LOOK && count == 1 && top > f + 2.6 && wheelchair_stop(id) {
        wheelchair_blade(b, d + right * 3., x + sign * lean, sign, f + 2.38);
    }
    // Baskets of black bars stand by the wall at Yeokchon (506), Digital Media
    // City (2443) and Mapo-gu Office (2993). The bay is an estimate.
    if !WEB_LOOK && count == 1 && matches!(id, "611" | "618" | "620") && free(d - right * 3.) {
        wire_basket(b, d - right * 3., x + sign * 0.27, f);
    }
    // Every 28 m. The benches take the foot of about every other of these boards.
    if count % 2 == 0 {
        hand_lamps(b, d + right * 1.5, x, sign, f + 1.36);
        if free(d - right * 1.75) {
            hydrant(b, d - right * 1.75, x, sign, f);
        }
        if free(d + right * 2.75) {
            guide_lamp(b, d + right * 2.75, x, sign, f + 0.74);
        }
        if count % 4 == 0 && free(d + right * 3.3) {
            // Hatch of the pipes behind the tiles.
            b.box_(Mat::STEEL, d + right * 3.3, x + sign * 0.012, f + 0.38, 0.024, 0.6, 0.42, 0x8f9291);
            b.box_(Mat::BASE, d + right * 3.14, x + sign * 0.025, f + 0.4, 0.004, 0.05, 0.03, 0x3b3d3d);
        }
        if top > f + 2.75 {
            relay(b, d + right * 2.6, x, sign, f + 2.54, 0.24);
            relay(b, d + right * 1.1, x, sign, f + 2.5, 0.17);
        }
    }
}

/// Stops whose photographs show a square wheelchair sign standing out from the
/// platform wall above the colour band: Yeokchon (506), Dokbawi (24999), Gusan
/// (299), Saejeol (24742), Digital Media City (920), Mapo-gu Office (826) and
/// Mangwon (827).
fn wheelchair_stop(id: &str) -> bool {
    matches!(id, "611" | "613" | "615" | "616" | "618" | "620" | "621")
}

/// A dark box square to the wall with a pale face on both sides.
fn wheelchair_blade(b: &Batch, d: f64, x: f64, s: f64, y: f64) {
    let face = print(b, "Line 6 wheelchair blade", 128., 128., 0.95, wheelchair_face);
    let q = x + s * 0.27;
    b.box_(Mat::STEEL, d, x + s * 0.03, y, 0.06, 0.08, 0.04, 0x3a3d40);
    b.box_(Mat::RUBBER, d, q, y, 0.42, 0.4, 0.07, 0x1f2226);
    b.face(face, d + 0.037, q, y, 0.34, 0.33, PI, 0xffffff, 0.);
    b.face(face, d - 0.037, q, y, 0.34, 0.33, 0., 0xffffff, 0.);
}

/// A seated figure and its wheel, dark on white.
fn wheelchair_face(p: &Pen) {
    const INK: &str = "#1c2440";
    p.set_fill_style(css("#eceeea"));
    p.fill_rect(0., 0., 128., 128.);
    p.set_fill_style(css(INK));
    p.begin_path();
    p.arc(56., 24., 11., 0., PI * 2.);
    p.fill();
    p.set_stroke_style(css(INK));
    p.set_line_width(11.);
    p.begin_path();
    p.move_to(55., 40.);
    p.line_to(59., 72.);
    p.line_to(86., 72.);
    p.line_to(98., 102.);
    p.line_to(110., 98.);
    p.stroke();
    p.begin_path();
    p.move_to(58., 54.);
    p.line_to(82., 54.);
    p.stroke();
    p.set_line_width(8.);
    p.begin_path();
    p.arc(56., 80., 29., PI * 0.1, PI * 1.45);
    p.stroke();
}

pub(crate) fn hand_lamps(b: &Batch, d: f64, x: f64, s: f64, y: f64) {
    const RED: u32 = 0xb3201f;
    b.box_(Mat::PAINT, d, x + s * 0.05, y, 0.1, 0.5, 0.5, RED);
    let front = x + s * 0.101;
    b.box_(Mat::BASE, d, front, y + 0.2, 0.006, 0.045, 0.3, 0xe9e6e0);
    b.box_(Mat::BASE, d, front, y + 0.02, 0.004, 0.27, 0.42, 0x2a1b1b);
    for o in [-0.13, 0., 0.13] {
        b.box_(Mat::PAINT, d + o, front + s * 0.012, y + 0.075, 0.024, 0.1, 0.082, 0xc23a38);
        b.box_(Mat::PAINT, d + o, front + s * 0.01, y - 0.035, 0.02, 0.15, 0.052, 0xa92c2b);
        b.box_(Mat::BASE, d + o, front + s * 0.021, y - 0.02, 0.004, 0.05, 0.034, 0xdcd8d2);
    }
    b.box_(Mat::BASE, d, front, y - 0.185, 0.006, 0.09, 0.42, 0xd8b52c);
}

/// Low green arrows that lead both ways to the exits, in a grey frame. Seen at
/// Konkuk University (#5943) and Hapjeong (#1208).
fn guide_lamp(b: &Batch, d: f64, x: f64, s: f64, y: f64) {
    b.box_(Mat::BASE, d, x + s * 0.012, y, 0.024, 0.23, 0.58, 0xb7b6ae);
    b.face(mat("guide-lamp"), d, x + s * 0.027, y, 0.36, 0.13, s * crate::js::PI / 2., 0xffffff, 0.);
}

/// White relay of a radio network on a bracket above the strip (#5943, #2841).
fn relay(b: &Batch, d: f64, x: f64, s: f64, y: f64, size: f64) {
    b.box_(Mat::STEEL, d, x + s * 0.03, y, 0.06, 0.05, 0.05, 0x9a9c9b);
    b.box_(Mat::BASE, d, x + s * 0.09, y, 0.07, size * 1.12, size, 0xe3e3df);
    b.box_(Mat::RUBBER, d + size * 0.3, x + s * 0.03, y + size * 0.56 + 0.12, 0.012, 0.26, 0.012, 0x55585a);
}

fn hydrant(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let front = x + s * 0.062;
    b.box_(Mat::STEEL, d, x + s * 0.03, f + 0.98, 0.06, 1.62, 0.74, 0xa3a6a5);
    // The door leaves a dark gap all around, and one below the alarm panel.
    for (y, h) in [(1.785, 0.008), (1.2, 0.008), (0.178, 0.008)] {
        b.box_(Mat::BASE, d, front, f + y, 0.004, h, 0.7, 0x4c4f4f);
    }
    for o in [-0.35, 0.35] {
        b.box_(Mat::BASE, d + o, front, f + 0.98, 0.004, 1.6, 0.008, 0x4c4f4f);
    }
    b.box_(Mat::PAINT, d - 0.06, front + s * 0.01, f + 1.46, 0.024, 0.13, 0.13, 0xb3201f);
    b.box_(Mat::LAMP, d + 0.14, front + s * 0.01, f + 1.5, 0.024, 0.05, 0.07, 0xc9322c);
    b.box_(Mat::BASE, d, front, f + 1.68, 0.004, 0.05, 0.24, 0xe9e6e0);
    b.box_(Mat::BASE, d + 0.22, front, f + 1.06, 0.004, 0.2, 0.15, 0xe6ddd8);
    b.face(mat("hydrant-name"), d, front + s * 0.004, f + 0.72, 0.14, 0.455, s * crate::js::PI / 2., 0xffffff, 0.);
}
