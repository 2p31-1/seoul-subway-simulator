//! src/scene/stations/escalators.ts
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;

/// Platforms of the Gyeongui and Jungang lines whose way up is a pair of
/// escalators between two columns: Goksan (5774), Unjeong with green glass
/// (20626), Cheongnyangni (42003) and Wangsimni (27995, 4238). Gives the
/// colour of the balustrades.
pub fn escalator_pair(line: &str, code: &str) -> Option<u32> {
    let color = match code {
        "K323" | "K117" => 0x2c3135,
        "K329" => 0x3f7a66,
        "K116" => 0x4a5053,
        _ => return None,
    };
    (matches!(line, "Kc" | "KcS") || code == "K117" && line.starts_with("Kf")).then_some(color)
}

/// Two escalators side by side in the place of the steps. `side` is the colour
/// of the balustrades. The rails are rubber.
#[allow(clippy::too_many_arguments)]
pub fn escalators(b: &Batch, x: f64, f: f64, exit: Mat, roof: f64, base: f64, top: f64, climb: f64, side: u32) {
    let run = 14.4;
    let n = js::ceil((top - f) / 0.2);
    let pitch = run / n;
    let at = |t: f64| base + climb * t;
    for k in [-1., 1.] {
        let q = x + k * 0.55;
        for j in js::range(0., n) {
            let h = (j + 1.) * (top - f) / n;
            // The dark body under the treads is wide enough to be read as a way
            // out (register_exits). One lane leads up and one down.
            b.box_(Mat::RUBBER, at((j + 0.5) * pitch), x + k * 0.515, f + h - 0.105, 1., 0.2, pitch + 0.006, 0x1f2325);
            b.box_(Mat::STEEL, at((j + 0.5) * pitch), q, f + h - 0.09, 0.78, 0.18, pitch + 0.006, 0x33373a);
            b.box_(Mat::STEEL, at((j + 0.04) * pitch), q, f + h + 0.002, 0.78, 0.012, 0.03, 0x9b9f9f);
        }
        b.box_(Mat::STEEL, at(-0.75), q, f + 0.012, 0.8, 0.024, 1.3, 0x8f9494);
    }
    for u in [-1.02, 0., 1.02] {
        let wide = if u != 0. { 0.1 } else { 0.2 };
        let p = |t: f64, h: f64| b.coord(at(t), x + u, h);
        // The square end of the casing stays under the floor at the top.
        let last = if WEB_LOOK { run } else { run - 0.3 };
        b.rod(Mat::CEMENT, p(0., f - 0.1), p(last, top - 0.1 - (run - last) * (top - f) / run), 0.32, 0x6f7274, 0.36);
        b.quad(Mat::RUBBER, p(-0.6, f + 0.1), p(run, top + 0.1), p(run, top + 0.86), p(-0.6, f + 0.86), side, 1.);
        b.quad(Mat::RUBBER, p(run, top + 0.1), p(-0.6, f + 0.1), p(-0.6, f + 0.86), p(run, top + 0.86), side, 1.);
        b.rod(Mat::RUBBER, p(-1., f + 0.88), p(run, top + 0.9), 0.045, 0x141618, wide * 0.6);
        b.box_(Mat::STEEL, at(-0.75), x + u, f + 0.42, wide, 0.84, 0.62, 0x8d9292);
    }
    if !WEB_LOOK {
        // The comb plate covers the end of the casings.
        b.box_(Mat::STEEL, at(run - 0.2), x, top - 0.05, 2.4, 0.112, 0.44, 0x8f9494);
    }
    // A slim post with a push plate guards each side of the foot.
    for o in [-1., 1.] {
        b.box_(Mat::CHROME, at(-1.75), x + o * 1.12, f + 0.5, 0.14, 1., 0.12, 0xc6c9c9);
        b.box_(Mat::STEEL, at(-2.1), x + o * 0.8, (roof + f + 2.41) / 2., 0.048, roof - f - 2.41, 0.048, 0x899393);
    }
    b.box_(Mat::BASE, at(-2.1), x, f + 2.41, 2.35, 0.601, 0.174, 0x162434);
    b.face(exit, at(-2.2), x, f + 2.41, 2.29, 0.55, if climb == 1. { 0. } else { PI }, WHITE, 0.);
    b.box_(Mat::BUMPS, at(-2.35), x, f + 0.011, 1.9, 0.024, 0.6, WHITE);
}
