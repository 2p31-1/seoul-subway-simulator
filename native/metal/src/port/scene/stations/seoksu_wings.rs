//! What stands beside the tracks at Seoksu (P145), photographs 1282, 1416,
//! 19465, 19476, 20032, 21027 and 31702. In the east the stairs of way in 1
//! come straight down to the north below a thick canopy; in the west those of
//! way in 2 turn at the bottom and leave towards the houses under a flat white
//! roof. Both are white concrete with dark panes, their roofs folded with the
//! flights, and each has a lift tower of green glass. From the eastern end a
//! footbridge hung from a white needle crosses the main road.
//!
//! The plan is OSM 315014335 and the footways 363247431 to 363247435. Heights
//! follow the hall of the app. The height of the needle (24 m), the number of
//! stays and the place of the eastern lift are estimates.
use super::street_face::{StreetFace, chord, entrance_board};
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const PLAIN: u32 = 0xe0ded6;
const SHEET: u32 = 0xc9cbc8;
const SHADE: u32 = 0xa9a8a2;
const PANE: u32 = 0x3d4c50;
const GREEN: u32 = 0x3f7d6b;
const FRAME: u32 = 0x2f5c50;
const RAIL: u32 = 0xe9ebea;

fn east(t: f64) -> Frame {
    chord([-6650.63, 14632.24], [-6654.51, 14608.56], t)
}
fn west(t: f64) -> Frame {
    chord([-6697.7, 14614.61], [-6693.65, 14639.28], t)
}
/// `floor` is the level of the hall over the tracks.
pub fn seoksu_wings(b: &Batch, floor: f64) {
    b.on_axis(east, || {
        if let Some(f) = StreetFace::on_map(b) {
            eastern(&f, floor - f.level);
            footbridge(&f, floor - f.level);
        }
    });
    b.on_axis(west, || {
        if let Some(f) = StreetFace::on_map(b) {
            western(&f, floor - f.level);
        }
    });
}
/// Covered stairs along the front, from `head` to `foot`, between two walls.
/// Two landings part three flights, and walls and roof fold with them.
fn climb(f: &StreetFace, [head, foot]: [f64; 2], [u, v]: [f64; 2], [low, high]: [f64; 2]) {
    let way = if foot > head { 1. } else { -1. };
    let rest = 1.4;
    let run = (js::abs(foot - head) - 2. * rest) / 3.;
    let fall = (high - low) / 3.;
    let mut nodes = vec![[head, high]];
    for k in 0..3 {
        let [a, y] = nodes[nodes.len() - 1];
        nodes.push([a + way * run, y - fall]);
        if k < 2 {
            nodes.push([a + way * (run + rest), y - fall]);
        }
    }
    let mid = (u + v) / 2.;
    for k in 1..nodes.len() {
        let ([p, g], [q, h]) = (nodes[k - 1], nodes[k]);
        for w in [u, v] {
            f.quad(PANEL, [[p, w, g - 0.7], [q, w, h - 0.7], [q, w, h + 1.], [p, w, g + 1.]], PLAIN, 2.4);
            f.quad(f.glass(), [[p, w, g + 1.], [q, w, h + 1.], [q, w, h + 2.4], [p, w, g + 2.4]], PANE, 2.4);
            let n = js::max(1., js::round(js::abs(q - p) / 1.5));
            for i in js::range_to(0., n) {
                let (a, y) = (p + (q - p) * i / n, g + (h - g) * i / n);
                f.box_(PANEL, a, w, y + 1.7, 0.1, 1.4, 0.12, 0x8f9796);
            }
            f.rod([p, w, g + 1.02], [q, w, h + 1.02], 0.06, 0xf0eee8);
        }
        let (o, i) = (js::min(u, v) - 0.4, js::max(u, v) + 0.4);
        f.quad(PANEL, [[p, o, g + 2.75], [q, o, h + 2.75], [q, i, h + 2.75], [p, i, g + 2.75]], SHEET, 0.6);
        f.quad(PANEL, [[p, o, g + 2.42], [q, o, h + 2.42], [q, i, h + 2.42], [p, i, g + 2.42]], SHADE, 2.4);
        for w in [o, i] {
            f.quad(PANEL, [[p, w, g + 2.4], [q, w, h + 2.4], [q, w, h + 2.78], [p, w, g + 2.78]], PLAIN, 2.4);
        }
        f.quad(PANEL, [[p, u, g - 0.45], [q, u, h - 0.45], [q, v, h - 0.45], [p, v, g - 0.45]], SHADE, 2.4);
        if js::abs(g - h) < 0.01 {
            f.quad(Mat::BASE, [[p, u, g], [q, u, h], [q, v, h], [p, v, g]], 0x9c9992, 2.4);
        } else {
            let count = js::max(1., js::round((g - h) / 0.165));
            let go = (q - p) / count;
            for j in js::range(0., count) {
                let y = g - j * (g - h) / count;
                f.box_(Mat::BASE, p + (j + 0.5) * go, mid, y - 0.2, js::abs(go) + 0.02, 0.3, js::abs(v - u) - 0.1, 0x9c9992);
            }
        }
        // Posts below the landings, off the tracks and the road.
        for w in [u, v] {
            let base = f.ground(p, w);
            if g - base > 1.6 && f.free(p, w, 0.6) {
                f.box_(PANEL, p, w, (base - 0.5 + g - 0.5) / 2., 0.45, g - base, 0.45, PLAIN);
            }
        }
    }
}
/// Passage at the level of the hall. `open` names the walls left out: the ends
/// at the lower and upper `a`, then the sides at the lower and upper `v`.
fn passage(f: &StreetFace, [a, z]: [f64; 2], [u, v]: [f64; 2], high: f64, open: [bool; 4]) {
    f.slab(PANEL, [a, z], [u, v], [high - 1., high], SHADE);
    f.slab(PANEL, [a - 0.4, z + 0.4], [u, v + 0.4], [high + 2.95, high + 3.25], SHEET);
    f.slab(PANEL, [a, z], [u, v], [high + 2.75, high + 2.95], PLAIN);
    for (i, x) in [a + 0.1, z - 0.1].into_iter().enumerate() {
        f.slab(PANEL, [x - 0.1, x + 0.1], [u, v], [high - 1.1, high], PLAIN);
        if open[i] {
            continue;
        }
        f.slab(PANEL, [x - 0.1, x + 0.1], [u, v], [high, high + 1.05], PLAIN);
        f.slab(f.glass(), [x - 0.03, x + 0.03], [u, v], [high + 1.05, high + 2.75], PANE);
        for w in js::through(u, v, 1.5) {
            f.box_(PANEL, x, w, high + 1.9, 0.12, 1.7, 0.1, 0x8f9796);
        }
    }
    for (i, w) in [u + 0.1, v - 0.1].into_iter().enumerate() {
        f.slab(PANEL, [a, z], [w - 0.1, w + 0.1], [high - 1.1, high], PLAIN);
        if open[i + 2] {
            continue;
        }
        f.slab(PANEL, [a, z], [w - 0.1, w + 0.1], [high, high + 1.05], PLAIN);
        f.slab(f.glass(), [a, z], [w - 0.03, w + 0.03], [high + 1.05, high + 2.75], PANE);
        for x in js::through(a, z, 1.5) {
            f.box_(PANEL, x, w, high + 1.9, 0.1, 1.7, 0.12, 0x8f9796);
        }
    }
    for x in [a + 0.3, z - 0.3] {
        for w in [u + 0.4, v - 0.3] {
            let base = f.ground(x, w);
            if f.free(x, w, 0.6) {
                f.box_(PANEL, x, w, (base - 0.5 + high - 1.) / 2., 0.6, high - base - 0.5, 0.6, PLAIN);
            }
        }
    }
}
/// Lift in green glass with belts of steel.
fn lift(f: &StreetFace, [a, z]: [f64; 2], [u, v]: [f64; 2], top: f64) {
    let base = f.ground((a + z) / 2., (u + v) / 2.);
    f.slab(f.glass(), [a, z], [u, v], [base, top - 0.4], GREEN);
    f.slab(PANEL, [a - 0.05, z + 0.05], [u - 0.05, v + 0.05], [base - 0.5, base + 0.5], SHADE);
    f.slab(PANEL, [a - 0.2, z + 0.2], [u - 0.2, v + 0.2], [top - 0.4, top], 0xb7bcba);
    for y in js::upto(base + 2.4, top - 0.8, 1.9) {
        f.slab(PANEL, [a - 0.05, z + 0.05], [u - 0.05, v + 0.05], [y - 0.06, y + 0.06], FRAME);
    }
    for x in [a, z] {
        for w in [u, v] {
            f.box_(PANEL, x, w, (base + top) / 2., 0.16, top - base, 0.16, FRAME);
        }
    }
    f.slab(Mat::STEEL, [(a + z) / 2. - 0.5, (a + z) / 2. + 0.5], [v, v + 0.04], [base, base + 2.1], 0x9fa9a8);
}
fn eastern(f: &StreetFace, high: f64) {
    let [u, v] = [-6.4, -0.5];
    passage(f, [-12., -6.], [-7., 3.], high, [false, true, true, true]);
    // The rest of the end wall beside the head of the stairs.
    f.slab(PANEL, [-6.2, -6.], [v, 3.], [high, high + 1.05], PLAIN);
    f.slab(f.glass(), [-6.13, -6.07], [v, 3.], [high + 1.05, high + 2.75], PANE);
    climb(f, [-6., 11.], [u, v], [0., high]);
    lift(f, [-5.4, -2.9], [0.6, 3.], high + 3.9);
    // Canopy over the mouth, deeper at the edge, with the board on top.
    let (o, i) = (u - 0.9, v + 0.9);
    f.slab(PANEL, [7.4, 13.], [o, i], [3.95, 4.2], SHEET);
    f.quad(PANEL, [[13., o, 3.95], [13., i, 3.95], [12.2, i, 3.3], [12.2, o, 3.3]], 0xbfc0bc, 1.2);
    f.quad(PANEL, [[8., o, 3.3], [12.2, o, 3.3], [12.2, i, 3.3], [8., i, 3.3]], 0xb4b5b1, 1.2);
    for w in [o, i] {
        f.quad(PANEL, [[7.4, w, 3.95], [13., w, 3.95], [12.2, w, 3.3], [8., w, 3.3]], 0xbfc0bc, 1.2);
    }
    for w in [u, v] {
        f.pole(PANEL, 11.8, w, [-0.3, 3.35], 0.16, 0xb9bbb8);
        f.box_(PANEL, 11.3, w, 0.5, 0.6, 1.4, 0.35, PLAIN);
    }
    f.box_(Mat::LAMP, 10.4, (u + v) / 2., 3.27, 0.3, 0.04, 1.1, 0xeef2f4);
    let sign = entrance_board(f.b, "seoksu-way-in-1", &[("P145", "#2a62b8")], ["석수", "Seoksu", "石水"], "1");
    let (w, h) = (5.2, 5.2 * 176. / 1536.);
    f.box_(Mat::PAINT, 12.6, (u + v) / 2., 4.55, 0.14, h + 0.1, w + 0.1, 0x1d4f9e);
    f.side_sign(sign, 12.69, (u + v) / 2., 4.55, w, h, 1.);
    let worn = f.worn();
    f.pave(worn, [10.8, 17.], [u - 1., 3.], 0xaaa59a, 1.6, 0.01);
}
fn western(f: &StreetFace, high: f64) {
    let rest = 1.65;
    let [u, v] = [-3.8, 0.];
    passage(f, [6., 12.5], [u, v], high, [true, false, true, false]);
    climb(f, [6., -5.5], [u, v], [rest, high]);
    lift(f, [9.8, 12.3], [0.1, 2.6], high + 4.2);
    // Landing where the stairs turn, and the last steps to the west.
    let [a, z] = [-12.3, -5.5];
    let mouth = 6.4;
    f.slab(PANEL, [a, z], [u, 2.4], [-0.6, rest], 0xa8a69f);
    let count = js::round(rest / 0.165);
    let go = 0.32;
    for i in js::range(0., count) {
        let y = rest - (i + 1.) * rest / count;
        f.slab(Mat::BASE, [a, z], [2.4 + i * go, 2.4 + (i + 1.) * go + 0.02], [-0.5, js::max(y, 0.02)], 0x9c9992);
    }
    // Low walls and panes on both sides and behind.
    let sides = [([a, a + 0.2], [u, 3.]), ([z - 0.2, z], [v, 3.]), ([a, z], [u, u + 0.2])];
    for ([p, q], [w, o]) in sides {
        f.slab(PANEL, [p, q], [w, o], [-0.6, rest + 1.], PLAIN);
        let (x, y) = ((p + q) / 2., (w + o) / 2.);
        let thin = |[p, q]: [f64; 2], m: f64| if q - p < 0.3 { [m - 0.03, m + 0.03] } else { [p, q] };
        f.slab(f.glass(), thin([p, q], x), thin([w, o], y), [rest + 1., rest + 2.6], PANE);
    }
    // Flat roof of pale sheets on ribs, open at the front.
    let top = rest + 3.1;
    f.slab(PANEL, [a - 0.4, z + 0.4], [u - 0.3, mouth], [top - 0.3, top], PLAIN);
    for i in js::range_to(0., 11.) {
        let w = u - 0.2 + (mouth - u + 0.1) * i / 11.;
        f.slab(PANEL, [a - 0.4, z + 0.4], [w - 0.05, w + 0.05], [top, top + 0.07], 0xb4b6b3);
    }
    for x in [a + 0.1, z - 0.1] {
        f.pole(PANEL, x, mouth - 0.5, [-0.3, top - 0.3], 0.13, 0xb9bbb8);
        f.pole(PANEL, x, 2.8, [-0.3, top - 0.3], 0.13, 0xb9bbb8);
        f.rod([x, 2.4, rest + 0.9], [x, 5.2, 0.9], 0.03, 0xb9bdbd);
    }
    let sign = entrance_board(f.b, "seoksu-way-in-2", &[("P145", "#2a62b8")], ["석수", "Seoksu", "石水"], "2");
    let (m, w) = ((a + z) / 2., 4.6);
    let h = w * 176. / 1536.;
    f.box_(Mat::PAINT, m, mouth + 0.05, top - 0.25, w + 0.1, h + 0.08, 0.1, 0x1d4f9e);
    f.sign(sign, m, mouth + 0.12, top - 0.25, w, h);
    f.pave(f.worn(), [a - 1.5, z + 1.5], [4.8, 10.], 0xaaa59a, 1.6, 0.01);
}
/// Deck between two points `[a, v, y]`, with railings.
fn deck(f: &StreetFace, p: [f64; 3], q: [f64; 3], steps: bool) {
    let long = js::hypot(&[q[0] - p[0], q[1] - p[1]]);
    let half = 1.7;
    let (n, m) = ((q[1] - p[1]) / long * half, -(q[0] - p[0]) / long * half);
    let edge = |t: f64, s: f64, up: f64| {
        let at = |k: usize| p[k] + (q[k] - p[k]) * t;
        [at(0) + s * n, at(1) + s * m, at(2) + up]
    };
    f.quad(Mat::BASE, [edge(0., -1., 0.), edge(1., -1., 0.), edge(1., 1., 0.), edge(0., 1., 0.)], if steps { 0x77777a } else { 0x86705d }, 2.4);
    f.quad(PANEL, [edge(0., -1., -0.55), edge(1., -1., -0.55), edge(1., 1., -0.55), edge(0., 1., -0.55)], 0xb9bcba, 2.4);
    if steps {
        // Bright noses, as on the photographs from above.
        let count = js::round(js::abs(q[2] - p[2]) / 0.17);
        for i in js::range(0., count) {
            let t = (i + 0.5) / count;
            f.rod(edge(t, -0.94, 0.02), edge(t, 0.94, 0.02), 0.035, 0xb7b9b8);
        }
    }
    let posts = js::max(1., js::round(long / 2.));
    for s in [-1., 1.] {
        f.quad(PANEL, [edge(0., s, -0.57), edge(1., s, -0.57), edge(1., s, 0.12), edge(0., s, 0.12)], RAIL, 2.4);
        for (up, r) in [(0.4, 0.02), (0.65, 0.02), (0.9, 0.02), (1.2, 0.045)] {
            f.rod(edge(0., s, up), edge(1., s, up), r, RAIL);
        }
        for i in js::range_to(0., posts) {
            f.rod(edge(i / posts, s, 0.), edge(i / posts, s, 1.2), 0.035, RAIL);
        }
    }
}
fn footbridge(f: &StreetFace, high: f64) {
    let hub = [-10., 33., high];
    let far = [-10., 57., high];
    let arms = [[-10., 3., high], far, [-37., 41., high]];
    deck(f, arms[0], [-10., 31.3, high], false);
    deck(f, [-10., 34.7, high], far, false);
    deck(f, [-11.7, 33., high], [-15., 33., high], false);
    deck(f, [-15., 33., high], arms[2], false);
    deck(f, arms[2], [-44., 41., high], false);
    f.slab(PANEL, [-12., -8.], [31., 35.], [high - 0.55, high], 0x86705d);
    // Stairs down from the hub, the far pavement and the southern end.
    for (p, o) in [([-8., 33.], [1., 0.]), ([-8.3, 57.], [1., 0.]), ([-44., 41.], [-1., 0.])] {
        let run = 17.5;
        let g = f.ground(p[0] + o[0] * run, p[1]);
        let m = (high + g) / 2.;
        let at = |t: f64, y: f64| [p[0] + o[0] * t, p[1] + o[1] * t, y];
        deck(f, at(0., high), at(8., m), true);
        deck(f, at(8., m), at(9.5, m), false);
        deck(f, at(9.5, m), at(run, g), true);
        let [a, v, _] = at(8.7, 0.);
        let base = f.ground(a, v);
        if m - base > 1.5 {
            f.pole(PANEL, a, v, [base - 0.5, m - 0.5], 0.3, SHADE);
        }
    }
    // Piers. Only the one below the needle stands in the road.
    let base = f.ground(hub[0], hub[1]);
    f.pole(PANEL, hub[0], hub[1], [base - 0.6, high - 0.5], 0.85, SHADE);
    for [a, v, _] in [[-10., 5.2, 0.], [-10., 55.5, 0.], [-42.5, 41., 0.]] {
        let g = f.ground(a, v);
        if f.free(a, v, 0.6) {
            f.pole(PANEL, a, v, [g - 0.6, high - 0.5], 0.45, PLAIN);
        }
    }
    lift(f, [-13.6, -11.], [58.9, 61.4], high + 3.9);
    deck(f, far, [-12.3, 59.2, high], false);
    // Needle beside the hub, thinner towards the top.
    let (x, y) = (-12.6, 35.2);
    let tip = base + 24.;
    let n = 8.;
    for i in js::range(0., n) {
        let r = 0.62 - 0.46 * i / n;
        f.pole(PANEL, x, y, [base - 0.4 + (tip - base) * i / n, base + (tip - base) * (i + 1.) / n], r, 0xf1f2f1);
    }
    for [a, v, _] in arms {
        for (i, t) in [0.35, 0.55, 0.75, 0.95].into_iter().enumerate() {
            let (p, q) = (hub[0] + (a - hub[0]) * t, hub[1] + (v - hub[1]) * t);
            let long = js::hypot(&[a - hub[0], v - hub[1]]);
            let (n, m) = ((v - hub[1]) / long * 1.7, -(a - hub[0]) / long * 1.7);
            for s in [-1., 1.] {
                f.rod([x, y, tip - 5. + i as f64 * 1.2], [p + s * n, q + s * m, high + 0.1], 0.025, 0xdfe2e2);
            }
        }
    }
    // White tent where the bridge meets the station.
    let (c, w) = ([-10., 5.], 2.3);
    let corners = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]].map(|[i, j]| [c[0] + i * w, c[1] + j * w]);
    for i in 0..4 {
        let ([a, v], [p, q]) = (corners[i], corners[(i + 1) % 4]);
        f.quad(PANEL, [[a, v, high + 2.7], [p, q, high + 2.7], [c[0], c[1], high + 4.6], [c[0], c[1], high + 4.6]], 0xf4f4f1, 2.4);
        f.pole(PANEL, a, v, [high - 0.5, high + 2.7], 0.06, RAIL);
    }
}
