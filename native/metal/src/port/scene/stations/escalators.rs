//! src/scene/stations/escalators.ts
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use super::escalator_gates::{Gates, Posts, keep_right};
use super::floor_print::{PRINT, SHEET};
use super::moving_stairs::{Climb, Rig, Side};
use crate::scene::geometry::*;

/// The only make with white posts before it.
const GOKSAN: Side = Side::Steel(0x6f7578);

/// Platforms of the Gyeongui and Jungang lines whose way up is a pair of
/// escalators between two columns: Goksan (5774), Unjeong with green glass
/// (20626), Cheongnyangni (42003) and Wangsimni (27995, 4238). Gives the
/// make of the balustrades.
pub fn escalator_pair(line: &str, code: &str) -> Option<Side> {
    let side = match code {
        "K323" => GOKSAN,
        "K117" => Side::Steel(0x6d7376),
        "K329" => Side::Glass(0xb9d9cc),
        "K116" => Side::Steel(0x7f8587),
        // Yeongjong, with clear panes (6709, 6711, 6807).
        "A072" if !WEB_LOOK => Side::Glass(0xc4d8d6),
        // Songdo, between two of the mauve columns (19384).
        "K267" if !WEB_LOOK => Side::Glass(0xa9c4c0),
        // Seodongtan (803).
        "P157-1" if !WEB_LOOK => Side::Steel(0x6d7376),
        _ => return None,
    };
    (matches!(line, "Kc" | "KcS") || code == "A072" && line == "Ke" || code == "K267" && line == "Kd" || code == "P157-1" && line.starts_with("K1") || code == "K117" && line.starts_with("Kf")).then_some(side)
}

/// Middle of the escalators of Cheongna from that of the steps between them, and the outer
/// edge of their sides, which stays clear of the columns.
const FLANK: f64 = 1.66;
const FLANK_EDGE: f64 = FLANK + 0.47;
/// Cheongna: an escalator on either side of the steps, between the two rows of columns
/// (18825). Green panes stand on a panelled skirt that reaches the floor (27413, 46913,
/// 46914). Widths are estimates.
pub fn flanks(b: &Batch, x: f64, f: f64, base: f64, top: f64, climb: f64) {
    let run = 14.4;
    let n = js::ceil((top - f) / 0.2);
    let pitch = run / n;
    let lane = Climb { b, d: base, way: climb, f, steps: n, run: pitch, rise: (top - f) / n, drift: 0., crest: false };
    for k in [-1., 1.] {
        let q = x + k * FLANK;
        for j in js::range(0., n) {
            // Wide enough to be read as a way out (register_exits).
            let h = (j + 1.) * (top - f) / n;
            b.box_(Mat::RUBBER, base + climb * (j + 0.5) * pitch, q, f + h - 0.105, 1., 0.2, pitch + 0.006, 0x1f2325);
        }
        lane.treads(q, 0.78);
        lane.plate(q, 0.8);
        for o in [-0.47, 0.47] {
            lane.side(q + o, Side::Tint(0x2f7a62));
        }
        b.box_(Mat::STEEL, base + climb * (run - 0.2), q, top - 0.05, 1., 0.112, 0.44, 0x8f9494);
        b.box_(Mat::BUMPS, base - climb * 1.1, q, f + 0.0105, 0.9, 0.024, 0.33, WHITE);
        let at = |t: f64, u: f64, h: f64| b.coord(base + climb * t, x + u, h);
        Rig { b, at: &at }.faces(Mat::BASE, &[[0., f, f + 0.12], [run, f, top - 0.1]], k * FLANK_EDGE, 0.03, 0xd9dcda);
    }
}

/// Two escalators side by side in the place of the steps. `side` is the make
/// of the balustrades.
#[allow(clippy::too_many_arguments)]
pub fn escalators(b: &Batch, x: f64, f: f64, exit: Mat, roof: f64, base: f64, top: f64, climb: f64, side: Side) {
    let run = 14.4;
    let n = js::ceil((top - f) / 0.2);
    let pitch = run / n;
    let at = |t: f64| base + climb * t;
    let lane = Climb { b, d: base, way: climb, f, steps: n, run: pitch, rise: (top - f) / n, drift: 0., crest: false };
    for k in [-1., 1.] {
        let q = x + k * 0.55;
        for j in js::range(0., n) {
            let h = (j + 1.) * (top - f) / n;
            // The dark body under the treads is wide enough to be read as a way
            // out (register_exits). One lane leads up and one down.
            b.box_(Mat::RUBBER, at((j + 0.5) * pitch), x + k * 0.515, f + h - 0.105, 1., 0.2, pitch + 0.006, 0x1f2325);
        }
        lane.treads(q, 0.78);
        lane.plate(q, 0.8);
    }
    // Three posts with railings back to the steps, dark but at Goksan, and
    // round prints between them (5774, 20626, 42003). Pads lie before them.
    lane.rig(|r| {
        let posts = if side == GOKSAN { Posts::White } else { Posts::Dark };
        let lanes = keep_right(r, &[x - 0.55, x + 0.55]);
        Gates { posts, lanes: &lanes, half: 0.55, outer: 0.72, before: [1.85, 0.], print: -0.45, lift: SHEET - PRINT, studs: false }.foot(r);
    });
    for u in [-1.02, -0.09, 0.09, 1.02] {
        lane.side(x + u, side);
    }
    if b.course.line.code.starts_with("Kc") && matches!(side, Side::Glass(_)) {
        super::unjeong_roof::flanks(b, x, f, [base, climb], [run, top - f]);
    }
    // The comb plate covers the end of the sides.
    b.box_(Mat::STEEL, at(run - 0.2), x, top - 0.05, 2.4, 0.112, 0.44, 0x8f9494);
    lane.notice(x);
    // The board hangs from two rods.
    for o in [-1., 1.] {
        b.box_(Mat::STEEL, at(-2.1), x + o * 0.8, (roof + f + 2.41) / 2., 0.048, roof - f - 2.41, 0.048, 0x899393);
    }
    b.box_(Mat::BASE, at(-2.1), x, f + 2.41, 2.35, 0.601, 0.174, 0x162434);
    b.face(exit, at(-2.2), x, f + 2.41, 2.29, 0.55, if climb == 1. { 0. } else { PI }, WHITE, 0.);
    b.box_(Mat::BUMPS, at(-2.35), x, f + 0.0105, 1.9, 0.024, 0.6, WHITE);
}
