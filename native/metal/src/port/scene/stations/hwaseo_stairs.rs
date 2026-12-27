//! Hwaseo (P154) from Deogyeong-daero in the east, photographs 24950, 28980,
//! 46455 and 46456: two stairs in tubes of green glass that meet at a flat top
//! beside the hall, on a cream wall with dark openings.
//!
//! The tubes are the eastern arm of OSM 479479094, 74 m long. The wall of the
//! hall in the app lies about 2.7 m behind them, and a short link closes the
//! gap. The openings and the link are a guess. The arm in the west is not built.
use super::stair_plots::Plot;
use super::street_face::{StreetFace, chord, entrance_board};
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const TUBE: u32 = 0x3f9b86;
const RIB: u32 = 0x6fb3a0;
const CREAM: u32 = 0xd3c7a9;
const MINT: u32 = 0x9cc6b6;
const HALF: f64 = 36.95;
const DEEP: f64 = -5.7;
/// Ends of the flat part, left and right.
const FLAT: [f64; 2] = [-9., 11.];

fn axis(t: f64) -> Frame {
    chord(PLOT.left, PLOT.right, t)
}
pub(super) const PLOT: Plot = Plot { left: [1026.8, 31230.8], right: [995.6, 31163.8], deep: -DEEP };
/// How far the link to the hall goes on behind the tubes.
const LINK: f64 = 3.;
/// `floor` is the level of the hall over the tracks.
pub fn hwaseo_stairs(b: &Batch, floor: f64) {
    b.on_axis(axis, || {
        let Some(f) = StreetFace::on_map(b) else { return };
        let high = floor - f.level;
        let y = |a: f64| {
            let t = if a < FLAT[0] { (a + HALF - 1.5) / (FLAT[0] + HALF - 1.5) } else { (HALF - 1.5 - a) / (HALF - 1.5 - FLAT[1]) };
            high * js::max(0., js::min(1., t))
        };
        // Arch over the stair: sill, spring and crown over the steps.
        let mid = DEEP / 2.;
        let arc = |j: f64| {
            let t = -1. + j / 5.;
            [mid + (0.15 - mid) * t, 1.9 + 1.9 * js::sqrt(js::max(0., 1. - t * t))]
        };
        let n = 32.;
        let at = |i: f64| -HALF + 2. * HALF * i / n;
        for i in js::range(0., n) {
            let (p, q) = (at(i), at(i + 1.));
            for j in js::range(0., 10.) {
                let ([u, g], [v, h]) = (arc(j), arc(j + 1.));
                f.quad(f.glass(), [[p, u, y(p) + g], [q, u, y(q) + g], [q, v, y(q) + h], [p, v, y(p) + h]], TUBE, 2.4);
                f.rod([p, u, y(p) + g], [p, v, y(p) + h], 0.045, RIB);
            }
            for w in [0.15, DEEP - 0.15] {
                let strip = |low: [f64; 2], up: [f64; 2], key: Mat, color: u32| {
                    f.quad(key, [[p, w, low[0]], [q, w, low[1]], [q, w, up[1]], [p, w, up[0]]], color, 2.4);
                };
                strip([y(p) + 1., y(q) + 1.], [y(p) + 1.9, y(q) + 1.9], f.glass(), TUBE);
                strip([y(p) - 0.8, y(q) - 0.8], [y(p) + 1., y(q) + 1.], PANEL, MINT);
                f.rod([p, w, y(p) + 1.], [p, w, y(p) + 1.9], 0.045, RIB);
                for o in [1., 1.9] {
                    f.rod([p, w, y(p) + o], [q, w, y(q) + o], 0.05, RIB);
                }
                f.rod([p, w, y(p) - 0.8], [q, w, y(q) - 0.8], 0.09, CREAM);
            }
            f.quad(PANEL, [[p, 0., y(p) - 0.5], [q, 0., y(q) - 0.5], [q, DEEP, y(q) - 0.5], [p, DEEP, y(p) - 0.5]], 0xb7b0a0, 2.4);
            // Cream wall below, set back a little.
            if js::max(y(p), y(q)) > 1.2 {
                let foot = js::min(f.ground(p, -0.4), f.ground(q, -0.4)) - 0.6;
                for w in [-0.4, DEEP + 0.4] {
                    f.quad(PANEL, [[p, w, foot], [q, w, foot], [q, w, y(q) - 0.5], [p, w, y(p) - 0.5]], CREAM, 2.4);
                }
            }
        }
        // Openings between piers under the higher part.
        for a in js::through(-24., 26., 5.) {
            let top = js::min(y(a - 1.7), y(a + 1.7)) - 1.6;
            if top > 2. {
                f.slab(f.glass(), [a - 1.7, a + 1.7], [-0.39, -0.36], [0.9, js::min(top, 5.6)], 0x3a4543);
                f.slab(PANEL, [a - 1.8, a + 1.8], [-0.4, -0.25], [0.78, 0.9], 0xe4dcc6);
            }
            f.box_(PANEL, a + 2.5, -0.2, (y(a + 2.5) - 1.4) / 2., 0.5, js::max(0.2, y(a + 2.5) - 0.6), 0.45, 0xe0d6bc);
        }
        // Steps, level on the flat part.
        let count = js::max(1., js::round(high / 0.17));
        for (from, to) in [(-HALF + 1.5, FLAT[0]), (HALF - 1.5, FLAT[1])] {
            for i in js::range(0., count) {
                let a = from + (to - from) * (i + 0.5) / count;
                f.box_(Mat::BASE, a, mid, y(a) - 0.05, js::abs(to - from) / count + 0.02, 0.28, -DEEP - 0.3, 0xb1ada4);
            }
        }
        f.slab(PANEL, FLAT, [DEEP, 0.], [high - 0.4, high], 0xaaa69d);
        let behind = [DEEP - LINK, DEEP + 0.1];
        f.slab(PANEL, FLAT, behind, [high - 0.4, high], 0xaaa69d);
        f.slab(PANEL, FLAT, behind, [high + 2.9, high + 3.1], MINT);
        for a in FLAT {
            f.slab(PANEL, [a - 0.1, a + 0.1], behind, [high - 0.8, high + 1.], MINT);
            f.slab(f.glass(), [a - 0.05, a + 0.05], behind, [high + 1., high + 2.9], TUBE);
        }
        for (s, exit) in [(-1., "4"), (1., "1")] {
            let x = s * (HALF + 0.05);
            for w in [0.1, DEEP - 0.1] {
                f.pole(PANEL, x, w, [-0.5, 2.], 0.11, RIB);
            }
            f.rod([x, 0.1, 2.75], [x, DEEP - 0.1, 2.75], 0.06, RIB);
            let sign = entrance_board(b, &format!("hwaseo-way-in-{exit}"), &[("P154", "#2a62b8")], ["화서", "Hwaseo", "華西"], exit);
            f.box_(Mat::PAINT, x + s * 0.1, mid, 2.75, 0.12, 0.5, 4.1, 0x1d4f9e);
            f.side_sign(sign, x + s * 0.18, mid, 2.75, 4., 0.458, s);
        }
        // Pavement around it.
        let worn = f.worn();
        f.pave(worn, [-HALF - 4., HALF + 4.], [DEEP, 3.], 0xaaa59a, 2.4, 0.01);
    });
}
