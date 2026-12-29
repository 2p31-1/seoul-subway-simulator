//! Old station house of Yeoncheon (100-3), now a visitor centre, photographs
//! 26035, 28288 and 36619, the side of the tracks from 24870 and 25951: dark red
//! boards with a green band, wooden windows, and a gable with the blue name
//! over the door.
//!
//! The plan is OSM 609341984; the places of the windows are measured in 28288.
//! The side of the tracks is older than the front and simplified.
use super::street_face::{StreetFace, board, chord, spaced};
use crate::canvas::css;
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const RED: u32 = 0x7a2622;
const GREEN: u32 = 0x2a8159;
const SHINGLE: u32 = 0x5b6462;
const WOOD: u32 = 0xa5713f;
const HALF: f64 = 12.15;
const DEEP: f64 = -8.;
const EAVE: f64 = 3.75;
const RIDGE: f64 = 5.45;
/// Middle and half width of the gable, and its peak.
const GABLE: [f64; 2] = [4.4, 3.4];
const PEAK: f64 = 6.1;

/// Front to the road in the east, from south to north.
fn axis(t: f64) -> Frame {
    chord([8504.7, -59426.1], [8509.1, -59450.], t)
}
pub fn yeoncheon_house(b: &Batch) {
    b.on_axis(axis, || {
        let Some(f) = StreetFace::on_map(b) else { return };
        walls(&f);
        roof(&f);
        front(&f);
        back(&f);
        let worn = f.worn();
        f.pave(worn, [-HALF - 1., HALF + 1.], [0., 5.], 0xb0a698, 1.2, 0.01);
    });
}
fn walls(f: &StreetFace) {
    for v in [0., DEEP] {
        let out = if v == 0. { 1. } else { -1. };
        f.slab(PANEL, [-HALF, HALF], [v - 0.1, v + 0.1], [0., EAVE], RED);
        f.slab(PANEL, [-HALF, HALF], [v - 0.13, v + 0.13], [-0.8, 0.28], 0x9a9a94);
        f.slab(PANEL, [-HALF, HALF], [v + out * 0.1, v + out * 0.125], [2., 2.2], GREEN);
        // Boards.
        for y in js::upto(0.45, EAVE, 0.18) {
            f.slab(PANEL, [-HALF, HALF], [v + out * 0.1, v + out * 0.108], [y, y + 0.02], 0x601d1b);
        }
    }
    for a in [-HALF, HALF] {
        f.slab(PANEL, [a - 0.1, a + 0.1], [DEEP, 0.], [-0.8, EAVE], RED);
        f.slab(PANEL, [a - 0.125, a + 0.125], [DEEP, 0.], [2., 2.2], GREEN);
        window(f, [a + js::sign(a) * 0.12, -5.6], [1.2, 1.5], 1.7, true);
        window(f, [a + js::sign(a) * 0.12, -2.4], [1.2, 1.5], 1.7, true);
    }
}
/// Wooden window around `[a, v]`: two sashes with a bar in the upper part.
fn window(f: &StreetFace, [a, v]: [f64; 2], [w, h]: [f64; 2], low: f64, side: bool) {
    let slab = |[p, q]: [f64; 2], r: f64, y: [f64; 2], key: Mat, color: u32| {
        let out = if side { js::sign(a) } else if v < -1. { -1. } else { 1. };
        let over = |c: f64| {
            let (m, n) = (c, c + out * r);
            [js::min(m, n), js::max(m, n)]
        };
        if side { f.slab(key, over(a), [v + p, v + q], y, color) } else { f.slab(key, [a + p, a + q], over(v), y, color) }
    };
    slab([-w / 2., w / 2.], 0.03, [low, low + h], f.glass(), 0x3b4547);
    for (p, q) in [(-w / 2. - 0.07, -w / 2. + 0.03), (-0.035, 0.035), (w / 2. - 0.03, w / 2. + 0.07)] {
        slab([p, q], 0.07, [low - 0.05, low + h + 0.05], PANEL, WOOD);
    }
    for y in [low - 0.04, low + h * 0.55, low + h] {
        slab([-w / 2., w / 2.], 0.07, [y - 0.035, y + 0.035], PANEL, WOOD);
    }
    slab([-w / 2. - 0.12, w / 2. + 0.12], 0.12, [low - 0.12, low - 0.06], PANEL, WOOD);
}
fn roof(f: &StreetFace) {
    let (o, mid) = (0.55, DEEP / 2.);
    let (a, z) = (-HALF - o, HALF + o);
    // The ends slope for a short way, as in 26035.
    let (p, q) = (a + 1.6, z - 1.6);
    for v in [o, DEEP - o] {
        f.quad(PANEL, [[a, v, EAVE], [z, v, EAVE], [q, mid, RIDGE], [p, mid, RIDGE]], SHINGLE, 1.2);
        let fascia = |span| f.slab(PANEL, span, [v - 0.05, v + 0.05], [EAVE - 0.17, EAVE + 0.05], GREEN);
        if v > 0. {
            // The front fascia ends at the gable, above the separate door canopy (28288).
            let [m, w] = GABLE;
            fascia([a, m - w]);
            fascia([m + w, z]);
        } else {
            fascia([a, z]);
        }
        f.quad(PANEL, [[a, v, EAVE - 0.1], [z, v, EAVE - 0.1], [z, mid, EAVE - 0.1], [a, mid, EAVE - 0.1]], 0x47524d, 2.4);
        for i in js::range(1., 9.) {
            let t = i / 9.;
            let (w, y, e) = (v + (mid - v) * t, EAVE + (RIDGE - EAVE) * t + 0.01, 1.6 * t);
            f.rod([a + e, w, y], [z - e, w, y], 0.012, 0x434a48);
        }
    }
    for (x, r) in [(a, p), (z, q)] {
        f.quad(PANEL, [[x, o, EAVE], [x, DEEP - o, EAVE], [r, mid, RIDGE], [r, mid, RIDGE]], SHINGLE, 1.2);
        f.slab(PANEL, [x - 0.05, x + 0.05], [DEEP - o, o], [EAVE - 0.17, EAVE + 0.05], GREEN);
    }
    f.rod([p, mid, RIDGE], [q, mid, RIDGE], 0.07, 0x4d5654);
    // Cross gables over the doors on both sides.
    let [m, w] = GABLE;
    let foot = EAVE + 0.55;
    for (v, edge) in [(0.2, 0.75), (DEEP - 0.2, DEEP - 0.75)] {
        f.quad(PANEL, [[m - w, v, EAVE - 0.2], [m + w, v, EAVE - 0.2], [m + w, v, foot], [m - w, v, foot]], RED, 2.4);
        f.quad(PANEL, [[m - w, v, foot], [m + w, v, foot], [m, v, PEAK - 0.1], [m, v, PEAK - 0.1]], RED, 2.4);
        for s in [-1., 1.] {
            let x = m + s * (w + 0.5);
            let y = foot - 0.5 * (PEAK - foot) / w;
            f.quad(PANEL, [[x, edge, y], [m, edge, PEAK], [m, mid, PEAK], [x, mid, y]], SHINGLE, 1.2);
            f.quad(PANEL, [[x, edge, y - 0.24], [m, edge, PEAK - 0.24], [m, edge, PEAK + 0.04], [x, edge, y + 0.04]], GREEN, 2.4);
            f.quad(PANEL, [[x, edge, y - 0.1], [m, edge, PEAK - 0.1], [m, v, PEAK - 0.1], [x, v, y - 0.1]], 0x47524d, 2.4);
        }
    }
}
fn front(f: &StreetFace) {
    let v = 0.13;
    for (a, w, h, low) in [(-10.6, 1.1, 1., 2.15), (-9.1, 0.8, 1.55, 1.6), (-6.6, 1.5, 1.55, 1.6), (-3.1, 1.05, 1.8, 1.45), (-0.65, 1.15, 1.8, 1.45), (2.3, 0.95, 1.8, 1.45), (6.5, 1., 1.8, 1.45), (8.45, 1.2, 1.8, 1.45)] {
        window(f, [a, v], [w, h], low, false);
        // Finer glazing bars on the two wide windows of the street face.
        if w >= 1.2 {
            for x in [a - w * 0.25, a + w * 0.25] {
                f.slab(PANEL, [x - 0.018, x + 0.018], [v + 0.03, v + 0.06], [low, low + h], WOOD);
            }
        }
    }
    // Pair of wooden doors with panes, a light over them and a thin canopy.
    let m = GABLE[0];
    f.slab(PANEL, [m - 1., m + 1.], [v, v + 0.05], [0.35, 3.35], WOOD);
    for a in [m - 0.47, m + 0.47] {
        f.slab(f.glass(), [a - 0.36, a + 0.36], [v + 0.05, v + 0.07], [1.45, 2.45], 0x3b4547);
        f.slab(f.glass(), [a - 0.4, a + 0.4], [v + 0.05, v + 0.07], [2.75, 3.25], 0x3b4547);
        f.slab(PANEL, [a - 0.36, a + 0.36], [v + 0.05, v + 0.06], [0.55, 1.25], 0x8d5d31);
        f.slab(PANEL, [a - 0.36, a + 0.36], [v + 0.07, v + 0.09], [1.93, 1.97], WOOD);
        for pane in [[1.45, 2.45], [2.75, 3.25]] {
            f.slab(PANEL, [a - 0.02, a + 0.02], [v + 0.07, v + 0.08], pane, WOOD);
        }
        f.box_(Mat::STEEL, m + js::sign(a - m) * 0.08, v + 0.1, 1.45, 0.03, 0.3, 0.04, 0xc7c9c4);
    }
    f.slab(PANEL, [m - 2., m + 2.], [0.1, 1.], [3.55, 3.65], 0xa9b3a4);
    for (i, y) in [0.16, 0.32].into_iter().enumerate() {
        f.slab(PANEL, [m - 1.1, m + 1.1], [0.1, 0.95 - i as f64 * 0.4], [-0.3, y], 0x8a6a4b);
    }
    name(f, m, 0.24, 1.);
}
/// Blue board in a gable. The mark of the railway is left out.
fn name(f: &StreetFace, a: f64, v: f64, out: f64) {
    let key = board(f.b, "yeoncheon-house", [512., 256.], 0.6, |p, w, h| {
        p.set_fill_style(css("#e4e8ec"));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(css("#1f4fae"));
        p.fill_rect(0., h * 0.14, w, h * 0.86);
        p.set_fill_style(css("#ffffff"));
        spaced(p, "연천역", [w / 2., h * 0.47], h * 0.42, 0.15, w * 0.9);
        spaced(p, "Yeoncheon Station   漣川驛", [w / 2., h * 0.84], h * 0.14, 0., w * 0.9);
    });
    f.box_(PANEL, a, v + out * 0.05, 4.95, 2.1, 1.05, 0.14, 0xd9dde0);
    if out > 0. {
        f.sign(key, a, v + 0.125, 4.95, 2.05, 1.02);
    }
}
/// Side of the tracks: a deep eave on green posts before the doors.
fn back(f: &StreetFace) {
    let v = DEEP - 0.13;
    for a in [-9.6, -6.4, -3.2, 9.6] {
        window(f, [a, v], [1.4, 1.5], 1.5, false);
    }
    let m = GABLE[0];
    let edge = DEEP - 2.6;
    f.quad(PANEL, [[m - 5., DEEP, EAVE - 0.15], [m + 5., DEEP, EAVE - 0.15], [m + 5., edge, 3.05], [m - 5., edge, 3.05]], SHINGLE, 1.2);
    f.slab(PANEL, [m - 5., m + 5.], [edge - 0.05, edge + 0.05], [2.9, 3.08], GREEN);
    for a in [m - 4.8, m - 1.6, m + 1.6, m + 4.8] {
        let y = f.ground(a, edge + 0.1);
        f.box_(PANEL, a, edge + 0.1, (y + 2.9) / 2., 0.16, 2.9 - y, 0.16, GREEN);
    }
    f.slab(f.glass(), [m - 1., m + 1.], [v - 0.05, v], [0.1, 2.5], 0x3b4547);
    for a in [m - 1., m, m + 1.] {
        f.slab(PANEL, [a - 0.05, a + 0.05], [v - 0.09, v], [0., 2.55], WOOD);
    }
}
