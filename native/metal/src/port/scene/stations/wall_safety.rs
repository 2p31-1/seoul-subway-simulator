//! What hangs beside the name boards on the platform walls of Lines 5 to 8:
//! the red case with three hand lamps (휴대용 비상조명등) and the steel fire
//! hydrant box with its round alarm lamp.
//!
//! Seen beside the board at Gaehwasan, Gimpo International Airport, Songjeong,
//! Magok, Haengdang, Gwangnaru, Cheonho and Konkuk University. Hydrants beside
//! it are seen at Cheonho and Konkuk University. The other stations have the
//! same pieces as an estimate. Sizes are read against the height of the name
//! strip, not measured.
use crate::material::{Mat, mat};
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
}

/// `count` numbers the boards along the wall, `free` tells whether something
/// 0.8 m wide can stand there.
pub fn wall_safety(b: &Batch, id: &str, spot: &Spot, count: usize, free: impl Fn(f64) -> bool) {
    let &Spot { d, x, sign, floor: f, top } = spot;
    let right = -sign * lamp_side(id);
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
