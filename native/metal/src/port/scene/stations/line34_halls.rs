//! src/scene/stations/line34-halls.ts
//!
//! Features that only one ticket hall of Lines 3 and 4 has, read from
//! photographs taken at the gates. Links are in docs/seoul-concourse.md.
//! Sizes are estimates, and so are the places along the hall.
use crate::canvas::{Gradient, Pen, canvas_map, css};
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::scene::geometry::{Batch, HALF, P, WHITE};
use crate::scene::platform_finish::{GLOSS_PAVING, Wall};
use crate::scene::stations::hall_crown::{Crown, crown_oval};
use crate::scene::stations::line34_flights::{end_wall, flight_walls};
use crate::scene::stations::nine_ceiling::Room;
use crate::scene::stations::own_halls::Post;
use crate::scene::stations::platform_form::louver_material;
use std::sync::Arc;

/// A flight to the street behind the far wall.
pub struct Way {
    pub l: f64,
    pub r: f64,
    pub z: f64,
    pub end: f64,
    pub top: f64,
}
impl Way {
    fn sides(&self) -> [(f64, f64); 2] {
        [(self.l, 1.), (self.r, -1.)]
    }
}

fn walls(r: &Room) -> [(f64, f64); 2] {
    [(r.left, 1.), (r.right, -1.)]
}
/// Tiles of another colour along both walls, at `rows` of height and depth.
fn lines(b: &Batch, r: &Room, rows: &[(f64, f64)], color: u32) {
    for (x, s) in walls(r) {
        for &(at, deep) in rows {
            let line = [P(x + s * 0.007, r.y + at - deep / 2.), P(x + s * 0.007, r.y + at + deep / 2.)];
            b.sweep(Mat::PAINT, r.a, r.z, &line, color, 1., 3.2);
        }
    }
}
/// A strip of the ceiling between two distances and two offsets, seen from below.
fn strip(b: &Batch, h: f64, [u, l0, r0]: [f64; 3], [v, l1, r1]: [f64; 3], color: u32) {
    b.quad(Mat::PAINT, b.coord(u, l0, h), b.coord(u, r0, h), b.coord(v, r1, h), b.coord(v, l1, h), color, 1.);
}
/// Pyeongchon: concrete ribs in a deep grid. Every other bay holds a lamp.
fn waffle(b: &Batch, &Room { left, right, a, z, gate, top, .. }: &Room, color: u32) {
    let n = 2. * js::max(3., js::round((right - left) / 3.4));
    let w = (right - left) / n;
    let h = top - 0.17;
    for i in js::range(0., n) {
        // A lamp hangs in the middle of every other bay.
        let c = left + (i + 0.5) * w;
        b.sweep(Mat::BASE, a, z, &[P(c - 0.15, top), P(c - 0.08, h), P(c + 0.08, h), P(c + 0.15, top)], color, 1., 6.4);
    }
    for d in js::upto(gate + 0.75 - js::floor((gate + 0.75 - a) / 1.5) * 1.5, z - 0.1, 1.5) {
        if d > a + 0.1 {
            b.box_(Mat::BASE, d, (left + right) / 2., (top + h) / 2. + 0.004, right - left, 0.162, 0.17, color);
        }
    }
}
/// Rise of the glass over the hall of Jinjeop above its walls.
const DOME_RISE: f64 = 1.6;
/// Jinjeop: past the gates a shallow dome of glass in white triangles lights the
/// hall, on a column that branches like a tree. Dark slots are scattered over
/// pale walls (23526). The real dome is larger and stands above the street.
/// `glass` is the material of the panes and `high` the top of the walls.
pub fn tree_dome(b: &Batch, r: &Room, glass: Mat, high: f64) {
    const N: usize = 8;
    const M: usize = 10;
    const WALL: u32 = 0xdcdedb;
    const FRAME: u32 = 0xf1f2f0;
    let &Room { left, right, a, z, y, top, lane, .. } = r;
    let (mid, wide, long) = ((left + right) / 2., right - left, z - a);
    let at = |d: f64, x: f64| {
        let (u, v) = ((x - mid) * 2. / wide, (d - a) * 2. / long - 1.);
        high + DOME_RISE * (1. - u * u) * (1. - v * v)
    };
    for (x, s) in [(left, 1.), (right, -1.)] {
        b.sweep(GLOSS_PAVING, a, z, &[P(x, top), P(x, high)], WALL, 1.6, 3.2);
        for (i, d) in js::upto(a + 0.7, z - 0.5, 1.1).enumerate() {
            let h = top + 0.45 + ((i * 5) % 7) as f64 / 7. * (high - top - 0.9);
            b.box_(Mat::PAINT, d, x + s * 0.008, h, 0.016, 0.5, 0.07, 0x2f3134);
        }
    }
    for d in [a, z] {
        b.quad(GLOSS_PAVING, b.coord(d, left, top), b.coord(d, left, high), b.coord(d, right, high), b.coord(d, right, top), WALL, 1.6);
    }
    // Every other row of knots is half a pane out of step.
    let knot = |j: usize, i: usize| {
        let d = a + long * j as f64 / M as f64;
        let x = js::min(right, left + wide * (i as f64 + if j % 2 == 1 { 0.5 } else { 0. }) / N as f64);
        (d, x)
    };
    let bar = |p: (f64, f64), q: (f64, f64), thick: f64| {
        b.rod(Mat::PAINT, b.coord(p.0, p.1, at(p.0, p.1) - 0.04), b.coord(q.0, q.1, at(q.0, q.1) - 0.04), thick, FRAME, 0.);
    };
    for j in 0..=M {
        for i in 0..N {
            bar(knot(j, i), knot(j, i + 1), 0.045);
        }
        if j == M {
            break;
        }
        let (d, e) = (knot(j, 0).0, knot(j + 1, 0).0);
        for i in 0..=N {
            bar(knot(j, i), knot(j + 1, i), 0.045);
            if j % 2 == 1 && i < N {
                bar(knot(j, i), knot(j + 1, i + 1), 0.045);
            } else if j % 2 == 0 && i > 0 {
                bar(knot(j, i), knot(j + 1, i - 1), 0.045);
            }
        }
        for i in 0..N {
            let (l, r) = (left + wide * i as f64 / N as f64, left + wide * (i + 1) as f64 / N as f64);
            b.quad(glass, b.coord(d, l, at(d, l)), b.coord(e, l, at(e, l)), b.coord(e, r, at(e, r)), b.coord(d, r, at(d, r)), 0xfffaf2, 1.);
        }
    }
    // The trunk keeps clear of the tactile path.
    let d = (a + z) / 2.;
    let x = if js::abs(mid - lane) < 1. { lane + if lane > mid { -1.2 } else { 1.2 } } else { mid };
    let fork = y + super::survey_rest::fork(high - y);
    b.pole(Mat::PAINT, d, x, (y + fork) / 2., 0.17, fork - y, FRAME);
    b.pole(Mat::STEEL, d, x, y + 0.14, 0.24, 0.28, 0xb4b8b9);
    for i in js::range(0., 5.) {
        let t = PI * 2. * i / 5. + 0.3;
        let (p, q) = (d + js::cos(t) * js::min(2.6, long * 0.3), x + js::sin(t) * js::min(2., wide * 0.3));
        b.rod(Mat::PAINT, b.coord(d, x, fork - 0.05), b.coord(p, q, at(p, q) - 0.08), 0.085, FRAME, 0.);
    }
    b.face(Mat::SHADOW, d, x, y + 0.03, 1.6, 1.6, 0., WHITE, -HALF);
}
/// Half the width of the raised middle at Garak Market.
fn cove_half(left: f64, right: f64) -> f64 {
    js::min(2.1, (right - left) * 0.24)
}
/// Whether a lamp of the plain ceiling at `x` would hang above those ledges.
pub fn above_coves(route: &str, id: &str, x: f64, left: f64, right: f64) -> bool {
    route.starts_with("K3") && id == "350" && js::abs(x - (left + right) / 2.) > cove_half(left, right) - 0.7
}
/// Garak Market: the middle of the ceiling stands higher, between slanting
/// panels lit from behind a ledge along both sides (41513).
fn coves(b: &Batch, &Room { left, right, a, z, top, .. }: &Room) {
    const DROP: f64 = 0.34;
    let (c, half) = ((left + right) / 2., cove_half(left, right));
    for (wall, s) in [(left, -1.), (right, 1.)] {
        let (inner, ledge) = (c + s * half, c + s * (half + 0.7));
        b.sweep(Mat::STRIP, a, z, &[P(inner, top - 0.012), P(ledge, top - DROP + 0.05)], 0xfff4dc, 1., 6.4);
        b.sweep(Mat::BASE, a, z, &[P(ledge, top - DROP + 0.05), P(ledge, top - DROP), P(wall, top - DROP)], 0xe4e2db, 1., 6.4);
        for d in js::upto(a + 2., z - 1., 3.) {
            b.box_(Mat::LAMP, d, (ledge + wall) / 2., top - DROP - 0.012, 0.3, 0.02, 1.2, 0xe8f0ff);
        }
    }
}
/// Mia: open grids of reddish brown blades over the gates.
fn blades(b: &Batch, &Room { left, right, a, z, gate, top, .. }: &Room) {
    // The platform below has another ceiling, so nobody else need have made it.
    louver_material(&b.kit);
    b.sweep(
        mat("panel-louver"),
        js::max(a + 0.2, gate - 7.),
        js::min(z - 0.2, gate + 9.),
        &[P(left + 0.1, top - 0.014), P(right - 0.1, top - 0.014)],
        0xa5492e,
        1.2,
        4.2,
    );
}
/// Beomgye: green panels cross the ceiling over the gates.
fn green(b: &Batch, &Room { left, right, gate, top, .. }: &Room) {
    b.sweep(Mat::PAINT, gate - 2.6, gate + 2.6, &[P(left, top - 0.005), P(right, top - 0.005)], 0x74a78c, 1., 3.2);
}
/// Indeogwon: one more blue-green strip runs askew between the straight ones.
fn askew(b: &Batch, &Room { left, right, gate, top, .. }: &Room) {
    let m = (left + right) / 2.;
    let w = (right - left) * 0.27;
    strip(b, top - 0.008, [gate + 4.2, m - w - 0.24, m - w + 0.24], [gate + 10.6, m + w - 0.24, m + w + 0.24], 0x3f7f7c);
}
/// Maebong: two round ducts under the ceiling.
fn ducts(b: &Batch, &Room { left, right, a, z, gate, top, .. }: &Room) {
    let r = 0.3;
    for [x, s] in [[left, 1.], [right, -1.]] {
        let c = x + s * (r + 0.42);
        let u = js::max(a + 0.6, gate - 14.);
        let v = z - 3.4;
        b.pipe(Mat::BASE, u, v, c, top - r - 0.06, r, 0xc6b594);
        for d in js::upto(u + 1.2, v - 0.2, 1.6) {
            b.pipe(Mat::BASE, d - 0.03, d + 0.03, c, top - r - 0.06, r + 0.02, 0xa89a7e);
        }
    }
}
/// Ssangmun: glass drum with a brown foot and head in front of the gates.
fn drum(b: &Batch, &Room { left, right, gate, y, top, .. }: &Room) {
    let d = gate + 7.4;
    let x = (left + right) / 2.;
    let h = top - y;
    b.pole(Mat::PAINT, d, x, y + 0.29, 0.62, 0.58, 0x4b3a33);
    b.pole(Mat::STEEL, d, x, y + 0.62, 0.63, 0.08, 0xb7b9b9);
    b.pole(Mat::PAINT, d, x, y + (0.66 + h - 0.5) / 2., 0.3, h - 1.16, 0x34364a);
    b.pole(Mat::GLASS, d, x, y + (0.66 + h - 0.5) / 2., 0.58, h - 1.16, 0xa9bccb);
    b.pole(Mat::STEEL, d, x, y + h - 0.47, 0.63, 0.07, 0xb7b9b9);
    b.pole(Mat::PAINT, d, x, y + h - 0.22, 0.66, 0.44, 0x4b3a33);
    b.face(Mat::SHADOW, d, x, y + 0.016, 2.1, 2.1, 0., WHITE, -PI / 2.);
}
/// Dongdaemun History and Culture Park: brown brick with two blind arches.
fn arches(b: &Batch, &Room { right, gate, y, top, .. }: &Room) {
    let x = right;
    let u = gate - 1.9;
    let v = gate + 4.6;
    b.sweep(mat("wall-brick"), u, v, &[P(x - 0.06, y + 0.02), P(x - 0.06, top)], 0x6b4034, Wall::Brick.pitch(), 3.2);
    for d in [u, v] {
        b.box_(Mat::PAINT, d, x - 0.045, (y + top) / 2., 0.08, top - y, 0.08, 0x4d2f27);
    }
    for d in [gate - 0.2, gate + 2.9] {
        b.box_(Mat::PAINT, d, x - 0.066, y + 1.2, 0.012, 1.16, 1.16, 0x2c201d);
        for i in js::range(0., 6.) {
            b.box_(
                Mat::PAINT,
                d,
                x - 0.066,
                y + 1.78 + 0.0967 * (i + 0.5),
                0.012,
                0.0967,
                1.16 * js::sqrt(1. - js::pow(((i + 0.5) / 6.), 2.)),
                0x2c201d,
            );
        }
        // Bricks on edge follow the arch.
        for i in js::range_to(0., 12.) {
            let t = PI * i / 12.;
            b.box_(Mat::PAINT, d + js::cos(t) * 0.68, x - 0.07, y + 1.78 + js::sin(t) * 0.68, 0.02, 0.09, 0.09, 0x8a5644);
        }
    }
}
/// Sinyongsan: blue tiles step down along the wall beside the gates.
fn cascade(b: &Batch, r: &Room) {
    let steps = [
        [2.18, 2.5],
        [2.18, 2.5],
        [2.06, 2.5],
        [2.06, 2.42],
        [1.9, 2.42],
        [1.9, 2.34],
        [1.98, 2.5],
        [1.82, 2.5],
        [1.82, 2.42],
        [1.74, 2.34],
        [1.74, 2.26],
        [1.9, 2.26],
        [1.74, 2.18],
        [1.58, 2.02],
        [1.5, 1.94],
        [1.42, 1.86],
        [1.34, 1.7],
        [1.26, 1.62],
    ];
    for (x, s) in walls(r) {
        for (i, [lo, hi]) in steps.into_iter().enumerate() {
            let i = i as f64;
            let d = if s > 0. { r.gate - 2.5 + (i + 0.5) * 0.27 } else { r.gate + 4.5 - (i + 0.5) * 0.27 };
            b.box_(Mat::PAINT, d, x + s * 0.008, r.y + (lo + hi) / 2., 0.012, hi - lo, 0.27, 0x3d8fae);
        }
    }
}
/// Sookmyung Women's University: brown lines in pairs, crossed by threes.
fn plaid(b: &Batch, r: &Room) {
    lines(b, r, &[(0.95, 0.1), (1.2, 0.1), (2.1, 0.1), (2.35, 0.1)], 0xa48872);
    for (x, s) in walls(r) {
        for d in js::upto(r.gate - js::floor((r.gate - r.a - 1.) / 6.4) * 6.4 + 3.2, r.z - 1., 6.4) {
            for o in [-0.32, 0., 0.32] {
                b.box_(Mat::PAINT, d + o, x + s * 0.008, (r.y + r.top) / 2., 0.008, r.top - r.y, 0.1, 0xa48872);
            }
        }
    }
}
/// Byeollae-byeolgaram: a wall of coloured glass beside the gates.
fn stained(b: &Batch, &Room { right, gate, y, .. }: &Room) {
    let colors = [0x5d3a86, 0x2f8a4e, 0xd9a92c, 0x2d6aa8, 0xb8475f, 0x7fae3c, 0x2a2f55];
    let u = gate - 1.8;
    let n = 12.;
    let m = 5.;
    let w = 6.2 / n;
    let h = 2.2 / m;
    b.box_(Mat::STEEL, u + 3.1, right - 0.03, y + 1.5, 0.05, 2.3, 6.3, 0x3b3f43);
    for i in js::range(0., n) {
        for j in js::range(0., m) {
            b.box_(
                Mat::PAINT,
                u + (i + 0.5) * w,
                right - 0.06,
                y + 0.4 + (j + 0.5) * h,
                0.012,
                h - 0.02,
                w - 0.02,
                colors[((i * 3. + j * 5. + (i * j) % 4.) % 7.) as usize],
            );
        }
    }
}
/// Prints of the walls and columns, drawn once for every hall.
struct Print {
    name: &'static str,
    size: [f64; 2],
    light: f64,
    draw: fn(&Pen, f64, f64),
}
impl Print {
    fn key(&self, b: &Batch) -> Mat {
        let key = mat(self.name);
        if !b.kit.has(key) {
            b.kit.sign(self.name, &Arc::new(canvas_map(self.size[0], self.size[1], self.draw)), self.light);
        }
        b.own_sign(key);
        key
    }
}
/// Red brick with lighter bars that hook into each other at 45 degrees. The
/// woven figure of the real wall is simplified.
const MEANDER: Print = Print { name: "hall-meander", size: [768., 768.], light: 0.74, draw: meander };
/// White oblong tiles laid askew in short runs.
const ASKEW: Print = Print { name: "hall-askew", size: [768., 768.], light: 0.8, draw: askew_tiles };
/// Cream tiles with upright brown bricks of two lengths.
const BARS: Print = Print { name: "hall-bars", size: [256., 128.], light: 0.72, draw: brown_bars };
/// Two views of a forest: a fall between rocks, and trees in autumn.
const FALL: Print =
    Print { name: "hall-fall", size: [1024., 406.], light: 0.74, draw: |p, w, h| wood(p, w, h, ["#2f5a34", "#4a7d3c", "#6fa04a", "#244a34"], true) };
const AUTUMN: Print =
    Print { name: "hall-autumn", size: [1024., 640.], light: 0.74, draw: |p, w, h| wood(p, w, h, ["#b5482a", "#d98a2f", "#e3b545", "#8a3a26"], false) };
fn meander(p: &Pen, w: f64, h: f64) {
    p.set_fill_style(css("#5a2f27"));
    p.fill_rect(0., 0., w, h);
    p.translate(w / 2., h / 2.);
    p.rotate(PI / 4.);
    let (c, n) = (30., 20.);
    let wrap = |v: f64| (v % 6. + 6.) % 6.;
    for i in js::range(-n, n) {
        for j in js::range(-n, n) {
            // Squares of three bars, joined at the ends and turned about in turn.
            let flat = (js::floor(i / 6.) + js::floor(j / 6.)) % 2. == 0.;
            let (along, over) = if flat { (i, j) } else { (j, i) };
            let (u, v) = (wrap(along), wrap(over));
            let light = u < 5. && (v % 2. == 0. || v == 1. && u == 4. || v == 3. && u == 0.);
            p.set_fill_style(css(match light {
                true if (i * 5. + j * 3.) % 4. != 0. => "#a2845a",
                true => "#94764f",
                false if (i * 7. + j * 3.) % 5. != 0. => "#7a3d32",
                false => "#6e352b",
            }));
            // Long bricks of two cells, with a joint between them.
            let end = if along % 2. == 0. { 1.5 } else { 0. };
            let [x, y] = if flat { [end, 1.5] } else { [1.5, end] };
            p.fill_rect(i * c + x, j * c + y, c - x + 0.3, c - y + 0.3);
        }
    }
}
fn askew_tiles(p: &Pen, w: f64, h: f64) {
    p.set_fill_style(css("#8b8d8c"));
    p.fill_rect(0., 0., w, h);
    p.translate(w / 2., h / 2.);
    p.rotate(-PI / 4.);
    let u = 58.;
    for i in js::range(-12., 12.) {
        for j in js::range(-12., 12.) {
            // Two tiles make a square, and the squares turn about in rows.
            let x = i * 2. * u + (j % 2.) * u;
            let y = j * 2. * u;
            p.set_fill_style(css(["#eceeec", "#e4e6e4", "#f1f2f0"][(((i * 2. + j) % 3. + 3.) % 3.) as usize]));
            for o in [0., u] {
                if (i + j) % 2. != 0. {
                    p.fill_rect(x + 2., y + o + 2., 2. * u - 4., u - 4.);
                } else {
                    p.fill_rect(x + o + 2., y + 2., u - 4., 2. * u - 4.);
                }
            }
        }
    }
}
fn brown_bars(p: &Pen, w: f64, h: f64) {
    p.set_fill_style(css("#ded3b6"));
    p.fill_rect(0., 0., w, h);
    for i in js::range(0., 8.) {
        let (high, color) = if i % 2. != 0. { (0.92, "#7a5545") } else { (0.6, "#8d6a55") };
        p.set_fill_style(css(color));
        p.fill_rect(i * 32. + 3., h * (1. - high) / 2., 26., h * high);
    }
}
fn wood(p: &Pen, w: f64, h: f64, leaves: [&str; 4], fall: bool) {
    let mut sky = Gradient::linear(0., 0., 0., h);
    sky.add_color_stop(0., css(if fall { "#a9c7b8" } else { "#cfd8dc" }));
    sky.add_color_stop(0.6, css(leaves[3]));
    sky.add_color_stop(1., css(if fall { "#3d4d4c" } else { "#5a4632" }));
    p.set_fill_style(sky);
    p.fill_rect(0., 0., w, h);
    p.set_fill_style(css("#4a3a2e"));
    for i in js::range(0., 17.) {
        p.fill_rect(js::trunc(i * w / 17. + (i * 37. % 23.)), h * 0.1, 6. + i * 5. % 9., h * 0.75);
    }
    let dot = |x: f64, y: f64, r: f64| {
        p.begin_path();
        p.arc(x, y, r, 0., PI * 2.);
        p.fill();
    };
    let blob = |i: f64, low: f64, span: f64, r: f64| {
        dot((i * 197.3) % w, h * (low + (i * 0.6180339 % 1.) * span), r * (0.6 + (i * 13. % 19.) / 16.));
    };
    let crowns = |n: f64, from: f64, span: f64, r: f64| {
        for i in js::range(0., n) {
            p.set_fill_style(css(leaves[((i * 7. + js::floor(i / 8.)) % 4.) as usize]));
            p.set_global_alpha(0.7);
            blob(i + from, 0., span, r);
        }
    };
    crowns(900., 0., 0.72, 8.);
    p.set_global_alpha(1.);
    if fall {
        p.set_fill_style(css("#4c5553"));
        for i in js::range(0., 90.) {
            dot(w * (0.43 + (i * 0.6180339 % 1.) * 0.17), h * (0.14 + (i * 0.7548776 % 1.) * 0.62), 9. + i % 9.);
        }
        // Thin veils of water, broken by the rocks.
        for i in js::range(0., 70.) {
            let y = 0.13 + (i * 0.7548776 % 1.) * 0.45;
            let x = 0.47 + (i * 0.6180339 % 1.) * 0.07 + (y - 0.13) * if i % 2. != 0. { 0.05 } else { -0.03 };
            p.set_fill_style(css(if i % 3. != 0. { "#dfe9ea" } else { "#b9cfd2" }));
            p.set_global_alpha(0.85);
            p.fill_rect(w * x, h * y, 2. + i % 4., h * (0.1 + i % 5. * 0.03));
        }
        p.set_global_alpha(1.);
        p.set_fill_style(css("#6f9296"));
        p.fill_rect(0., h * 0.78, w, h * 0.22);
        p.set_fill_style(css("#d5e2e2"));
        for i in js::range(0., 70.) {
            p.fill_rect((i * 83.) % w, h * (0.79 + (i * 7. % 20.) / 100.), 18. + i * 11. % 40., 2.);
        }
        p.set_fill_style(css("#565d5b"));
        for i in js::range(0., 70.) {
            blob(i, 0.74, 0.24, 11.);
        }
        p.set_fill_style(css("#717a77"));
        for i in js::range(0., 70.) {
            blob(i, 0.73, 0.24, 6.);
        }
    } else {
        p.set_fill_style(css("#8a5a34"));
        p.fill_rect(0., h * 0.84, w, h * 0.16);
        for i in js::range(0., 420.) {
            p.set_fill_style(css(leaves[(i % 3.) as usize]));
            blob(i, 0.8, 0.2, 3.);
        }
    }
    crowns(700., 3., if fall { 0.7 } else { 0.82 }, 4.);
    p.set_global_alpha(1.);
}
/// One print repeated along both walls, and up the flights to the street.
fn papered(b: &Batch, r: &Room, ways: &[Way], print: &Print) {
    let key = print.key(b);
    let run = |x: f64, s: f64, u: f64, v: f64, low: f64, high: f64| {
        let n = js::max(1., js::round((v - u) / (high - low)));
        let w = (v - u) / n;
        for i in js::range(0., n) {
            b.face(key, u + (i + 0.5) * w, x + s * 0.006, (low + high) / 2., w, high - low, s * PI / 2., WHITE, 0.);
        }
    };
    for (x, s) in walls(r) {
        run(x, s, r.a, r.z, r.y + 0.13, r.top);
    }
    for way in ways {
        for (x, s) in way.sides() {
            run(x, s, way.z, way.end, r.y, way.top);
        }
    }
}
/// Dongdaemun: bare steel sheets line the flights to the street.
fn sheets(b: &Batch, &Room { y, .. }: &Room, ways: &[Way]) {
    for way in ways {
        for (x, s) in way.sides() {
            b.sweep(Mat::STEEL, way.z, way.end, &[P(x + s * 0.006, y + 0.02), P(x + s * 0.006, way.top)], 0xc6cbce, 1., 3.2);
            for d in js::upto(way.z + 1.2, way.end - 0.1, 1.2) {
                b.box_(Mat::BASE, d, x + s * 0.008, (y + way.top) / 2., 0.004, way.top - y, 0.012, 0x7d8386);
            }
        }
    }
}
/// Hansung University: dark rings with blades like a fan round the columns.
fn fans(b: &Batch, &Room { top, .. }: &Room, posts: &[Post]) {
    for &[d, x, r, _] in posts {
        let n = 36.;
        let (inner, out, h) = (r + 0.12, 1.5, top - 0.034);
        b.pole(Mat::PAINT, d, x, top - 0.014, out + 0.06, 0.026, 0x241f1a);
        for i in js::range(0., n) {
            let t = PI * 2. * i / n;
            let w = PI / n * 0.5;
            let at = |q: f64, o: f64| b.coord(d + js::cos(t + o) * q, x + js::sin(t + o) * q, h);
            b.quad(Mat::PAINT, at(inner, -w), at(inner, w), at(out, w), at(out, -w), 0x9b907e, 1.);
        }
    }
}
/// Gireum: rows of upright brown bricks round the square columns.
fn bars(b: &Batch, &Room { y, .. }: &Room, posts: &[Post]) {
    let key = BARS.key(b);
    for &[d, x, r, _] in posts {
        for at in [0.56, 1.94] {
            let o = r * 0.8 + 0.008;
            let w = r * 1.6;
            for s in [-1., 1.] {
                b.face(key, d + s * o, x, y + at, w, 0.42, if s > 0. { PI } else { 0. }, WHITE, 0.);
                b.face(key, d, x + s * o, y + at, w, 0.42, -s * PI / 2., WHITE, 0.);
            }
        }
    }
}
/// Hoehyeon: forest views on the walls of the open area.
fn forests(b: &Batch, &Room { left, right, gate, y, .. }: &Room) {
    for (print, x, s, u, v) in [(&FALL, right, -1., 4.6, 10.9), (&AUTUMN, left, 1., 12.3, 16.3)] {
        let (low, high) = (0.2, 2.7);
        b.box_(Mat::STEEL, gate + (u + v) / 2., x + s * 0.04, y + (low + high) / 2., 0.08, high - low + 0.06, v - u + 0.06, 0xb9bdbe);
        b.face(print.key(b), gate + (u + v) / 2., x + s * 0.083, y + (low + high) / 2., v - u, high - low, s * PI / 2., WHITE, 0.);
    }
}
/// Jamwon: red stone squares with a metal star, let into the floor.
fn stars(b: &Batch, &Room { left, right, gate, y, .. }: &Room) {
    for t in [0.36, 0.64] {
        let d = gate + 7.4;
        let x = left + (right - left) * t;
        b.face(Mat::BASE, d, x, y + 0.0055, 1.8, 1.8, 0., 0x8c4a40, -PI / 2.);
        b.pole(Mat::STEEL, d, x, y + 0.004, 0.42, 0.008, 0x8f8878);
        for k in [0., 1., 2., 3.] {
            b.box_r(Mat::STEEL, d, x, y + 0.009, 0.045, 0.003, 0.78, 0xc9a95a, k * PI / 4., 0., 0.);
        }
    }
}
/// Mia: broad dark stripes cross the open floor askew.
fn askew_floor(b: &Batch, &Room { left, right, gate, z, y, .. }: &Room) {
    let h = y + 0.0045;
    let (slant, wide) = (2.6, 1.5);
    let mut d = gate + 1.6;
    while d + wide + slant < z - 0.6 {
        let at = |d: f64, x: f64| b.coord(d, x, h);
        b.quad(
            GLOSS_PAVING,
            at(d + wide, left + 0.42),
            at(d + slant + wide, right - 0.42),
            at(d + slant, right - 0.42),
            at(d, left + 0.42),
            0x7d8082,
            2.4,
        );
        d += 2. * wide;
    }
}
/// White posts from the foot to the head of the round booth, with a glazed door
/// between two of them. `band` crosses the door.
fn jambs(b: &Batch, &Room { right, gate, y, .. }: &Room, band: Option<u32>) {
    let x = right - 2.15;
    let r = 1.37;
    for k in js::range(0., 6.) {
        let t = PI * (k + 0.5) / 3.;
        b.box_r(Mat::PAINT, gate + js::cos(t) * r, x + js::sin(t) * r, y + 1.15, 0.2, 2.06, 0.07, 0xf0f0ec, -t, 0., 0.);
    }
    // The bent door faces the open area.
    for t in [-PI / 9., 0., PI / 9.] {
        let at = |q: f64, h: f64, tall: f64, color: u32| {
            b.box_r(Mat::PAINT, gate + js::cos(t) * q, x + js::sin(t) * q, h, 0.487, tall, 0.02, color, -t, 0., 0.);
        };
        at(r + 0.012, y + 1.13, 2.02, 0xb4c2c5);
        if let Some(band) = band {
            at(r + 0.018, y + 1.3, 0.16, band);
        }
    }
    b.box_(Mat::STEEL, gate + js::cos(0.4) * (r + 0.06), x + js::sin(0.4) * (r + 0.06), y + 1.1, 0.03, 0.5, 0.03, 0x9aa0a2);
}
/// Nokbeon: tan and orange tiles on edge up the square columns (#39461).
fn stripes(b: &Batch, &Room { y, .. }: &Room, posts: &[Post]) {
    for &[d, x, r, tall] in posts {
        let o = r * 0.8 + 0.006;
        let h = tall - 0.34;
        for (at, wide, color) in [(-0.2, 0.1, 0xc99a66), (0.02, 0.1, 0xcf8f58), (0.24, 0.06, 0xc99a66)] {
            for s in [-1., 1.] {
                b.face(Mat::PAINT, d + s * o, x + at, y + 0.34 + h / 2., wide, h, if s > 0. { PI } else { 0. }, color, 0.);
                b.face(Mat::PAINT, d + at, x + s * o, y + 0.34 + h / 2., wide, h, -s * PI / 2., color, 0.);
            }
        }
    }
}
/// Beomgye: brown pieces on edge between the pale ones, in two rows low on
/// the round columns (#30017).
fn pieces(b: &Batch, &Room { y, .. }: &Room, posts: &[Post]) {
    const N: f64 = 16.;
    for &[d, x, r, _] in posts {
        let q = r + 0.012;
        for i in js::range(0., N) {
            let t = PI * 2. * i / N;
            let w = PI / N * 0.46;
            let at = |o: f64, h: f64| b.coord(d + js::cos(t + o) * q, x + js::sin(t + o) * q, y + h);
            for [low, high] in [[0.18, 0.54], [0.75, 1.11]] {
                b.quad(Mat::PAINT, at(-w, low), at(w, low), at(w, high), at(-w, high), 0x8d745f, 1.);
            }
        }
    }
}
/// Rings of quads round a vertical axis, through `line` of radius and height.
fn turned(b: &Batch, key: Mat, d: f64, x: f64, line: &[[f64; 2]], color: u32) {
    const N: f64 = 28.;
    let at = |i: f64, [r, h]: [f64; 2]| b.coord(d + js::cos(PI * 2. * i / N) * r, x + js::sin(PI * 2. * i / N) * r, h);
    for pair in line.windows(2) {
        for i in js::range(0., N) {
            b.quad(key, at(i, pair[0]), at(i + 1., pair[0]), at(i + 1., pair[1]), at(i, pair[1]), color, 1.);
        }
    }
}
/// Byeollae Byeolgaram: a thick column that opens under the oval, inside a
/// round balustrade of glass (#23534).
fn balustrade(b: &Batch, &Room { left, right, gate, z, y, top, .. }: &Room) {
    let o = crown_oval(Crown::Halo, gate, z, left, right);
    let r = js::min(2.5, js::min(o.rd, o.rx) - 0.4);
    turned(b, Mat::BASE, o.d, o.x, &[[0.66, y], [0.66, top - 1.15], [0.72, top - 0.8], [0.9, top - 0.42], [1.25, top - 0.08], [1.3, top + 0.24]], 0xe9e8e2);
    turned(b, Mat::PAINT, o.d, o.x, &[[r + 0.06, y], [r + 0.06, y + 0.16], [r - 0.06, y + 0.16], [r - 0.06, y]], 0xdcdcd6);
    turned(b, Mat::GLASS, o.d, o.x, &[[r, y + 0.18], [r, y + 1.08]], 0xc3d6d8);
    turned(b, Mat::STEEL, o.d, o.x, &[[r - 0.03, y + 1.1], [r + 0.03, y + 1.1], [r + 0.03, y + 1.15], [r - 0.03, y + 1.15], [r - 0.03, y + 1.1]], 0xb9bdbe);
    for i in js::range(0., 14.) {
        let t = PI * 2. * i / 14.;
        b.pole(Mat::STEEL, o.d + js::cos(t) * r, o.x + js::sin(t) * r, y + 0.62, 0.022, 0.94, 0xb4b8b9);
    }
}
/// The Jinjeop extension hangs charcoal boards with a yellow field for the way
/// out, unlike the rest of the line (#23530, #23534, #18881).
pub fn jinjeop(line: &str, id: &str) -> bool {
    line == "K4" && matches!(id, "405" | "406" | "408")
}
/// Onam: yellow ribs under the hanging disc run together and bend down into a
/// ring, and white ribs cross the ceiling round it (#23530).
fn blossom(b: &Batch, room: &Room) {
    let &Room { left, right, gate, z, y, top, .. } = room;
    // Upright lines of pale blue light between the wall panels (#23530, #32447).
    for (x, s) in walls(room) {
        for d in js::upto(gate + 2.4, z - 0.8, 3.6) {
            b.box_(Mat::LAMP, d, x + s * 0.012, (y + top) / 2. - 0.05, 0.02, top - y - 0.5, 0.05, 0xa9e6f2);
        }
    }
    const N: f64 = 32.;
    const FOOT: f64 = 1.12;
    let o = crown_oval(Crown::Bloom, gate, z, left, right);
    let at = |t: f64, r: f64, h: f64| b.coord(o.d + js::cos(t) * r * o.rd, o.x + js::sin(t) * r * o.rx, top - h);
    let run = [(0.94, 0.6), (0.5, 0.66), (0.3, 0.7), (0.21, 0.78), (0.175, 0.92), (0.17, FOOT)];
    for i in js::range(0., N) {
        let t = PI * 2. * i / N;
        for pair in run.windows(2) {
            b.rod(Mat::PAINT, at(t, pair[0].0, pair[0].1), at(t, pair[1].0, pair[1].1), 0.034, 0xd6c83c, 0.);
        }
        for h in [FOOT, FOOT - 0.05] {
            b.rod(Mat::PAINT, at(t, 0.17, h), at(t + PI * 2. / N, 0.17, h), 0.03, 0xd6c83c, 0.);
        }
    }
    let h = top - 0.03;
    for s in [-1., 1.] {
        for k in [-1., 1.] {
            let (from, to) = (o.x + s * o.rx * 0.72, if s < 0. { left } else { right });
            let (u, v) = (o.d + k * o.rd * 0.72, o.d + k * (o.rd + 1.8));
            strip(b, h, [u - 0.17, from, from + s * 0.24], [v - 0.17, to - s * 0.24, to], 0xf4f3ec);
        }
    }
}
/// Banwol: three round openings side by side in a dark ceiling before the gates,
/// each with a deep pale rim and rough bright stone above (#41534). The hall
/// has no room for the rims, so they hang a little below its ceiling.
fn openings(b: &Batch, room: &Room) {
    let &Room { left, right, gate, top, .. } = room;
    let r = js::min(1.3, (right - left) / 7.5);
    b.box_(Mat::BASE, gate + 3.4, (left + right) / 2., top - 0.02, right - left, 0.03, 2. * r + 1., 0x8f7f76);
    for i in js::range(0., 3.) {
        let x = left + (right - left) * (2. * i + 1.) / 6.;
        b.pole(Mat::BASE, gate + 3.4, x, top - 0.075, r + 0.14, 0.09, 0xc9b8aa);
        b.pole(Mat::BASE, gate + 3.4, x, top - 0.115, r, 0.02, 0x9c8a7d);
        b.pole(Mat::LAMP, gate + 3.4, x, top - 0.12, r * 0.86, 0.02, 0xb9a08c);
    }
}
/// `posts` are the columns of the hall and `ways` its flights to the street.
pub fn line_hall(b: &Batch, station: (&str, &str), room: &Room, posts: &[Post], ways: &[Way]) {
    match station {
        ("K3", "320") => jambs(b, room, Some(0xe8792b)),
        ("K3", "338") => stars(b, room),
        ("K4", "417") => {
            bars(b, room, posts);
            jambs(b, room, None);
        }
        ("K4", "419") => fans(b, room, posts),
        ("K4", "421") => sheets(b, room, ways),
        // Myeongdong keeps the askew tiles, Seoul Station the woven brick.
        ("K4", "424") => papered(b, room, ways, &ASKEW),
        ("K4", "425") => forests(b, room),
        ("K4", "426") => papered(b, room, ways, &MEANDER),
        ("K3", "324") if crate::material::WEB_LOOK => lines(b, room, &[(0.95, 0.24), (2.05, 0.24)], 0x8a5b41),
        ("K3", "323") => stripes(b, room, posts),
        ("K3", "325") => {
            lines(b, room, &[(0.98, 0.07), (1.14, 0.07)], 0xf1f0ea);
            if crate::material::WEB_LOOK {
                lines(b, room, &[(2.02, 0.07), (2.18, 0.07)], 0xf1f0ea);
            }
        }
        ("K3", "327") => waffle(b, room, 0x55544d),
        ("K3", "350") => coves(b, room),
        ("K4", "435") => {
            lines(b, room, &[(0.44, 0.6)], 0xb5703f);
            lines(b, room, &[(0.96, 0.1), (2.08, 0.1), (2.34, 0.1)], 0x5f8262);
        }
        ("K4", "438") => {
            lines(b, room, &[(0.9, 0.1), (1.86, 0.1)], 0xc9905c);
            lines(b, room, &[(1.14, 0.1), (2.12, 0.1)], 0xb8968a);
        }
        ("K3", "343") => {
            ducts(b, room);
            jambs(b, room, None);
        }
        ("K4", "406") => blossom(b, room),
        ("K4", "408") => {
            stained(b, room);
            balustrade(b, room);
        }
        ("K4", "413") => drum(b, room),
        ("K4", "415") => {
            blades(b, room);
            askew_floor(b, room);
            jambs(b, room, None);
        }
        ("K4", "422") => arches(b, room),
        ("K4", "427") => plaid(b, room),
        ("K4", "429") => cascade(b, room),
        ("K4", "440") => askew(b, room),
        ("K4", "441") => waffle(b, room, 0xb9ab86),
        ("K4", "447") => openings(b, room),
        ("K4", "442") => {
            if crate::material::WEB_LOOK {
                green(b, room);
            }
            pieces(b, room, posts);
        }
        _ => {}
    }
    for way in ways {
        flight_walls(b, station, room.y, way);
    }
    end_wall(b, station, room, ways);
}
