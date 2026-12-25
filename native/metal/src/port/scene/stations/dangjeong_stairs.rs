//! Covered stairs of Dangjeong (P151), photographs 18867, 31889 and 38213:
//! three long shells of pale metal that lean against the hall, way in 3 in the
//! west and ways in 1 and 2 in the east, back to back. Two escalators and a
//! flight of steps lie under each, a row of windows climbs with them over a
//! tiled wall, and a round post and a hanging blue board stand at the mouth.
//!
//! The lines of the stairs are OSM 496250353, 496250354 and 496250356, the
//! passage to way in 3 is part of OSM 478207098. Heights follow the hall of the
//! app. Width, lanes and the height of the shells are read from the pictures.
use super::street_face::{StreetFace, banner, chord, entrance_board};
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const SHELL: u32 = 0xc9cccd;
const TILE: u32 = 0xc4c5c0;
const JOINT: u32 = 0x8f918e;
const FRAME: u32 = 0xd3d6d6;
const PANE: u32 = 0x3b4a50;
const DARK: u32 = 0x505458;
/// Half the width of a shell, and its opening over the steps.
const WIDE: f64 = 2.7;
const ROOM: f64 = 2.8;
const LID: f64 = 0.75;
/// Level floor at the mouth.
const SILL: f64 = 1.8;

/// Seen from the west, from north to south.
fn west(t: f64) -> Frame {
    chord([-2645.4, 24645.7], [-2645.4, 24680.9], t)
}
/// Seen from the east, from south to north.
fn east(t: f64) -> Frame {
    chord([-2597.6, 24690.6], [-2597.6, 24634.4], t)
}
/// `floor` is the level of the hall over the tracks.
pub fn dangjeong_stairs(b: &Batch, floor: f64) {
    b.on_axis(west, || {
        let Some(f) = StreetFace::on_map(b) else { return };
        let high = floor - f.level;
        shell(&f, [13.9, -17.6], high, "3");
        passage(&f, high);
        let (a, v) = (-19.4, 5.2);
        let y = f.ground(a, v);
        f.box_(Mat::PAINT, a, v - 0.12, y + 3.1, 0.95, 6.6, 0.2, 0x1d4f9e);
        banner(&f, "dangjeong-post", [a, v], [y + 1.6, y + 6.2], 0.85, "#1d4f9e", "#fff", "당정역");
    });
    b.on_axis(east, || {
        let Some(f) = StreetFace::on_map(b) else { return };
        let high = floor - f.level;
        shell(&f, [1.3, 28.1], high, "1");
        shell(&f, [-1.3, -28.1], high, "2");
        // Landing between the two, open to the hall.
        f.slab(PANEL, [-1.3, 1.3], [-WIDE, WIDE], [high - 0.5, high], TILE);
        f.slab(PANEL, [-1.3, 1.3], [WIDE - 0.2, WIDE], [f.ground(0., WIDE) - 0.5, high + 0.95], TILE);
        f.slab(f.glass(), [-1.3, 1.3], [WIDE - 0.14, WIDE - 0.08], [high + 0.95, high + ROOM], PANE);
        f.slab(PANEL, [-1.3, 1.3], [-WIDE, WIDE + 0.1], [high + ROOM, high + ROOM + LID], SHELL);
    });
}
/// One shell from its `head` at the hall to its `foot` on the street.
fn shell(f: &StreetFace, [head, foot]: [f64; 2], high: f64, exit: &str) {
    let way = if foot > head { 1. } else { -1. };
    let base = f.ground(foot, 0.);
    let toe = foot - way * SILL;
    let stair = |a: f64| base + (high - base) * js::max(0., js::min(1., (toe - a) / (toe - head)));
    let floor_at = |a: f64, v: f64| f.ground(a, v) - 0.5;
    let n = js::max(4., js::round(js::abs(foot - head) / 1.95));
    let at = |i: f64| if i >= n { foot } else { head + (toe - head) * i / (n - 1.) };
    // Pieces from the head: the last one is level, over the mouth.
    for i in js::range(0., n) {
        let (p, q) = (at(i), at(i + 1.));
        let (g, h) = (stair(p), stair(q));
        for s in [-1., 1.] {
            let v = s * WIDE;
            let mouth = i == n - 1.;
            if !mouth {
                f.quad(PANEL, [[p, v, floor_at(p, v)], [q, v, floor_at(q, v)], [q, v, h + 0.95], [p, v, g + 0.95]], TILE, 2.4);
                f.rod([p, v, g + 0.95], [q, v, h + 0.95], 0.07, FRAME);
                f.rod([p, v, g + 1.75], [q, v, h + 1.75], 0.04, FRAME);
            }
            f.quad(f.glass(), [[p, v - s * 0.05, g + 0.95], [q, v - s * 0.05, h + 0.95], [q, v - s * 0.05, h + ROOM], [p, v - s * 0.05, g + ROOM]], PANE, 2.4);
            f.rod([p, v, g + 0.95], [p, v, g + ROOM], 0.09, FRAME);
            // Fascia below the edge of the roof.
            let e = v + s * 0.1;
            f.quad(PANEL, [[p, e, g + ROOM], [q, e, h + ROOM], [q, e, h + ROOM + LID], [p, e, g + ROOM + LID]], SHELL, 2.4);
            f.rod([p, e + s * 0.005, g + ROOM], [p, e + s * 0.005, g + ROOM + LID], 0.012, JOINT);
        }
        let w = WIDE + 0.1;
        for (o, color) in [(ROOM, 0xb2b1a9), (ROOM + LID, SHELL)] {
            f.quad(PANEL, [[p, -w, g + o], [q, -w, h + o], [q, w, h + o], [p, w, g + o]], color, 2.4);
        }
        f.rod([p, -w, g + ROOM + LID + 0.01], [p, w, g + ROOM + LID + 0.01], 0.015, JOINT);
        if i % 3. == 1. {
            f.box_(Mat::LAMP, (p + q) / 2., 0., (g + h) / 2. + ROOM - 0.06, 1.1, 0.05, 0.16, 0xeef2f4);
        }
    }
    // Joints of the tiles, which end where the wall does.
    for s in [-1., 1.] {
        for k in js::range(1., 9.) {
            let y = base + k * 0.95;
            let end = if y > high + 0.9 { continue } else { toe - (toe - head) * js::max(0., (y - base - 0.95) / (high - base)) };
            let (p, q) = (js::min(head, end), js::max(head, end));
            f.slab(Mat::BASE, [p, q], [s * WIDE - 0.008, s * WIDE + 0.008], [y - 0.012, y + 0.012], JOINT);
        }
    }
    lanes(f, [head, toe], [base, high]);
    // Mouth: edge of the roof, posts and the board.
    let (low, up) = (base + ROOM, base + ROOM + LID);
    let (p, q) = (js::min(foot, foot + way * 0.12), js::max(foot, foot + way * 0.12));
    f.slab(PANEL, [p, q], [-WIDE - 0.1, WIDE + 0.1], [low, up], SHELL);
    for v in [-WIDE, WIDE] {
        f.pole(Mat::PAINT, foot - way * 0.2, v, [base - 0.4, low], 0.11, FRAME);
    }
    f.slab(Mat::BASE, [js::min(foot, toe), js::max(foot, toe)], [-WIDE, WIDE], [base - 0.4, base + 0.02], 0x8f8e89);
    let sign = entrance_board(f.b, &format!("dangjeong-way-in-{exit}"), &[("P151", "#2a62b8")], ["당정", "Dangjeong", "堂井"], exit);
    let (w, y) = (3.4, low - 0.34);
    let h = w * 176. / 1536.;
    let a = foot - way * 0.4;
    f.box_(Mat::PAINT, a, 0.4, y, 0.1, h + 0.06, w + 0.06, 0x1d4f9e);
    f.side_sign(sign, a + way * 0.06, 0.4, y, w, h, way);
}
/// Two escalators behind a tiled parapet, and the steps on the open side.
fn lanes(f: &StreetFace, [head, toe]: [f64; 2], [base, high]: [f64; 2]) {
    let count = js::max(1., js::round((high - base) / 0.165));
    let go = (toe - head) / count;
    for i in js::range(0., count) {
        let y = base + (i + 1.) * (high - base) / count;
        f.box_(Mat::BASE, toe - (i + 0.5) * go, 1.5, y - 0.2, js::abs(go) + 0.02, 0.4, 2.2, if i % 2. == 0. { 0x8f8d88 } else { 0x9a9893 });
    }
    let slope = |v: [f64; 2], o: f64, key: Mat, color: u32| {
        f.quad(key, [[head, v[0], high + o], [toe, v[0], base + o], [toe, v[1], base + o], [head, v[1], high + o]], color, 2.4);
    };
    slope([-2.6, 0.2], 0.03, Mat::BASE, 0x3a3d3f);
    // Parapet between the steps and the escalators.
    for v in [0.2, 0.42] {
        f.quad(PANEL, [[head, v, high - 0.3], [toe, v, base - 0.3], [toe, v, base + 0.95], [head, v, high + 0.95]], TILE, 2.4);
    }
    slope([0.2, 0.42], 0.95, PANEL, SHELL);
    for v in [-2.45, -1.35, -1.15, 0.05] {
        f.quad(PANEL, [[head, v, high], [toe, v, base], [toe, v, base + 0.85], [head, v, high + 0.85]], 0x6f7679, 2.4);
        f.rod([head, v, high + 0.9], [toe, v, base + 0.9], 0.045, 0x1f2122);
    }
    f.rod([head, 2.45, high + 0.85], [toe, 2.45, base + 0.85], 0.03, 0xb9bdbd);
}
/// Passage from the hall to the head of way in 3, on dark columns.
fn passage(f: &StreetFace, high: f64) {
    let ([a, z], [u, v]) = ([13.9, 23.3], [-7.2, 3.9]);
    f.slab(PANEL, [a, z], [u, v], [high - 1.3, high], DARK);
    f.slab(PANEL, [a, z], [u, v + 0.3], [high + 3.55, high + 4.3], DARK);
    f.glazing([a + WIDE * 0.2, z], v, [high, high + 3.55], [1.9, 1.8], PANE, 0x6d7274);
    f.slab(f.glass(), [z - 0.06, z], [u, v], [high, high + 3.55], PANE);
    f.slab(f.glass(), [a, a + 0.06], [u, -WIDE - 0.1], [high, high + 3.55], PANE);
    for x in [a + 0.8, z - 0.8] {
        f.pole(PANEL, x, v - 0.8, [f.ground(x, v - 0.8) - 0.4, high - 1.3], 0.35, 0x3b3e41);
    }
}
