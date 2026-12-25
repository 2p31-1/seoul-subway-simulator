//! Light boxes that lean out over the platform doors of Line 2, in rows in
//! front of the pale door heads. Seen at 202 (#25572), 203 (#25700), 205
//! (#28634), 216 (#4182), 219 (#46789), 220 (#28623), 221 (#28338), 222
//! (#29923), 223 (#27391), 226 (#26217), 236 (#27375, #29821), 238 (#24548),
//! 239 (#24788) and 241 (#25152, #25153). The photographs of 201, 206 to 208,
//! 217, 218, 224, 225, 227 to 230, 235, 240, 242 and 243 show none. Sizes,
//! tilt and spacing are estimates. The prints are the invented ones of the
//! wall posters.
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;

/// Every how many door gaps a row of boxes hangs.
fn step(line: &str, stop: &str) -> Option<usize> {
    match (line, stop) {
        ("K2", "202" | "203" | "220" | "222" | "223" | "238" | "241") => Some(2),
        ("K2", "205" | "216" | "219" | "221" | "226" | "236" | "239") => Some(4),
        _ => None,
    }
}

/// `x` is the middle of the door frame and `s` points into the platform. A row
/// hangs halfway between two doors, clear of the station names above them. The
/// forty doors leave 39 gaps, so odd ones are the same from either direction.
#[allow(clippy::too_many_arguments)]
pub fn door_adverts(b: &Batch, line: &str, stop: &str, prints: &[Mat; 4], doors: &[f64], x: f64, s: f64, f: f64, ceiling: f64) {
    let Some(step) = step(line, stop).filter(|_| !WEB_LOOK) else { return };
    const TILT: f64 = 0.42;
    const PANES: f64 = 3.;
    let (wide, tall) = (0.82, 0.62);
    let row = PANES * wide + 0.08;
    let (q, y) = (x + s * 0.36, js::min(f + 2.72, ceiling - 0.37));
    // A point `out` in front of the boxes and `up` along them.
    let at = |out: f64, up: f64| (q + s * (out * js::cos(TILT) + up * js::sin(TILT)), y - out * js::sin(TILT) + up * js::cos(TILT));
    let shell = |d: f64, out: f64, up: f64, thick: f64, high: f64, long: f64, color: u32| {
        let (x, y) = at(out, up);
        b.box_r(Mat::STEEL, d, x, y, thick, high, long, color, 0., 0., -s * TILT);
    };
    for (i, pair) in doors.windows(2).enumerate().filter(|(i, _)| i % step == 1) {
        let gap = pair[1] - pair[0];
        if gap < row + 2.2 {
            continue;
        }
        let d = (pair[0] + pair[1]) / 2.;
        shell(d, -0.05, 0., 0.1, tall + 0.08, row, 0xb4b8ba);
        for k in [-1., 1.] {
            shell(d, 0.008, k * (tall / 2. + 0.02), 0.024, 0.04, row, 0xc9cccd);
            // Arms back to the door head.
            b.box_(Mat::STEEL, d + k * row * 0.36, x + s * 0.2, y - 0.02, 0.24, 0.05, 0.05, 0x8d9296);
        }
        for k in [0., 1., 2.] {
            let o = d + (k - 1.) * wide;
            let (x, y) = at(0.006, 0.);
            b.face(prints[(i / step) % 4], o, x, y, wide - 0.05, tall, s * HALF, WHITE, TILT);
        }
    }
}
