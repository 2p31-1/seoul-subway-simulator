//! `src/scene/stations/own-halls.ts`.
//!
//! What the ticket halls of the Gimpo Goldline and of the airport railway below
//! ground have of their own: ceilings, heads of the columns and works of art on
//! the wall. Sizes are estimates from doors, gates and columns in photographs.
//! The reliefs only keep the colours, the materials and the run of the shapes.
//! See docs/seoul-goldline.md and docs/seoul-arex-underground.md.
use super::nine_ceiling::{Room, Skip, annulus, disc, round};
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::scene::geometry::{Batch, HALF, P, P3, UNITS};
use crate::scene::platform_finish::{GRAIN_PITCH, WALL_GRAIN};

/// A column: distance, side, radius and height.
pub type Post = [f64; 4];

// The first draws of neighbouring seeds hardly differ, so mix the bits first.
fn chance(seed: usize) -> f64 {
    let n = (seed as u32).wrapping_add(1).wrapping_mul(0x9e37_79b1);
    let n = (n ^ n >> 15).wrapping_mul(0x85eb_ca6b);
    f64::from(n ^ n >> 13) / 4_294_967_296.
}
const WOOD: u32 = 0xb98a5c;
const BRIGHT: u32 = 0xf3f7fb;

/// Shaft that changes its radius, given as [height, radius] from the bottom.
fn turned_shaft(b: &Batch, key: Mat, d: f64, x: f64, line: &[[f64; 2]], color: u32, n: f64) {
    let p = |[h, r]: [f64; 2], i: f64| round(b, d, x, i, n, r, h);
    for pair in line.windows(2) {
        for i in js::range(0., n) {
            b.quad(key, p(pair[0], i), p(pair[0], i + 1.), p(pair[1], i + 1.), p(pair[1], i), color, 1.);
        }
    }
}
/// Dark ring let into the floor.
#[allow(clippy::too_many_arguments)]
fn floor_ring(b: &Batch, d: f64, x: f64, h: f64, inner: f64, outer: f64, color: u32, n: f64) {
    annulus(b, Mat::PAINT, d, x, h, inner, outer, color, n);
}
/// Ribbon under the ceiling whose middle swings to and fro along the hall.
#[allow(clippy::too_many_arguments)]
fn ribbon(b: &Batch, key: Mat, from: f64, to: f64, h: f64, width: f64, middle: impl Fn(f64) -> f64, color: u32) {
    let n = js::max(2., js::ceil((to - from) / 0.7));
    for i in js::range(0., n) {
        let u = from + (to - from) * i / n;
        let v = from + (to - from) * (i + 1.) / n;
        let (p, q) = (middle(u), middle(v));
        let at = |d: f64, x: f64| b.coord(d, x, h);
        b.quad(key, at(u, p - width / 2.), at(v, q - width / 2.), at(v, q + width / 2.), at(u, p + width / 2.), color, 1.);
    }
}

/// Small round lamps scattered over the whole ceiling, except where `taken`.
fn downlights(b: &Batch, &Room { left, right, a, z, top, .. }: &Room, taken: impl Fn(f64, f64) -> bool) {
    let wide = right - left;
    let n = js::round(wide / 2.);
    let m = js::round((z - a) / 2.1);
    for i in js::range(0., m) {
        let shift = if i % 2. != 0. { 0.22 } else { -0.22 };
        for k in js::range(0., n) {
            let d = a + (z - a) * (i + 0.5) / m;
            let x = left + wide * (k + 0.5 + shift) / n;
            if !taken(d, x) {
                disc(b, Mat::LAMP, d, x, top - 0.012, 0.1, 0xf6f8ff);
            }
        }
    }
}
/// Boards round the head of a column of Unyang. Sizes are estimated from the shaft.
fn trumpet(b: &Batch, [d, x, r, h]: Post, y: f64) {
    const BOARDS: f64 = 44.;
    const PALE: u32 = 0xc69e6e;
    // Below the ceiling, and out from the shaft.
    const LINE: [[f64; 2]; 6] = [[0.98, 0.03], [0.7, 0.07], [0.5, 0.16], [0.33, 0.33], [0.2, 0.57], [0.12, 0.84]];
    for i in js::range(0., BOARDS) {
        let t = i * 2. * PI / BOARDS;
        for pair in LINE.windows(2) {
            let ([low, near], [high, far]) = (pair[0], pair[1]);
            let (rise, run) = (low - high, far - near);
            let e = r + (near + far) / 2.;
            let long = js::hypot(&[rise, run]) + 0.015;
            b.place_r(&UNITS.unit_box, Mat::PAINT, d + js::cos(t) * e, x + js::sin(t) * e, y + h - (low + high) / 2., 0.016, long, 0.05, PALE, -t, run.atan2(rise), 0.);
        }
    }
    for [down, out] in &LINE[2..] {
        for i in js::range(0., 22.) {
            let p = |i: f64| round(b, d, x, i, 22., r + out, y + h - down);
            b.rod(Mat::PAINT, p(i), p(i + 1.), 0.009, PALE, 0.);
        }
    }
}
/// Ceilings. Returns where the ordinary lamps are left out.
pub fn own_ceiling(b: &Batch, id: &str, room: &Room) -> Option<Skip> {
    let &Room { left, right, a, z, gate, top, .. } = room;
    let mid = (left + right) / 2.;
    let wide = right - left;
    match id {
        "G102" => {
            // Masan: a curved trough of light runs along the hall. 35405 and 32860.
            let middle = move |d: f64| mid + wide * 0.13 * js::sin((d - gate) * PI / 9.5);
            ribbon(b, Mat::LIGHT, a + 0.6, z - 0.5, top - 0.012, 2.5, middle, 0xb9bcbc);
            ribbon(b, Mat::STRIP, a + 0.6, z - 0.5, top - 0.02, 0.5, |d| middle(d) - 1.2, BRIGHT);
            ribbon(b, Mat::STRIP, a + 0.6, z - 0.5, top - 0.02, 0.5, |d| middle(d) + 1.2, BRIGHT);
            Some(Box::new(move |d, x| js::abs(x - middle(d)) < 1.9))
        }
        "G103" => {
            // Janggi: folded white sheets with sharp ridges outside the gates. 35409, 30566.
            let n = js::max(4., js::round((wide - 0.4) / 1.7));
            let pitch = (wide - 0.4) / n;
            for (i, d) in js::upto(gate + 2.6, f64::INFINITY, 1.5).take_while(|d| d + 1.5 < z - 0.3).enumerate() {
                for k in 0..n as usize {
                    let x = left + 0.2 + k as f64 * pitch;
                    let low = top - 0.1 - 0.3 * ((i * 2 + k) % 3) as f64 / 2.;
                    let p = |o: f64, v: f64, h: f64| b.coord(d + o, x + v * pitch, h);
                    let ridge = [p(0.2, 0.5, low), p(1.45, 0.5, low + 0.05)];
                    let high = top - 0.01;
                    b.quad(Mat::LIGHT, p(0., 0., high), ridge[0], ridge[1], p(1.5, 0., high), 0xf1f2f0, 1.);
                    b.quad(Mat::LIGHT, ridge[0], p(0., 1., high), p(1.5, 1., high), ridge[1], 0xc3c7ca, 1.);
                    b.quad(Mat::LIGHT, p(0., 0., high), p(0., 0.5, high), p(0., 1., high), ridge[0], 0xdadddd, 1.);
                }
            }
            None
        }
        "G104" => {
            // Unyang: waves of timber ribs between white shores. 30569, 32868.
            let middle = move |d: f64| mid + wide * 0.2 * js::sin((d - gate + 3.) * PI / 8.);
            for d in js::upto(a + 0.5, z - 0.4, 0.2) {
                b.box_(Mat::PAINT, d, middle(d), top - 0.11, 2.3 + 0.5 * js::sin(d * 0.5), 0.17, 0.045, 0xa86f52);
            }
            for s in [-1., 1.] {
                ribbon(b, Mat::STRIP, a + 0.5, z - 0.4, top - 0.03, 0.28, |d| middle(d) + s * 1.75, BRIGHT);
            }
            Some(Box::new(move |d, x| js::abs(x - middle(d)) < 2.2))
        }
        "G106" => {
            // Sau: square lamps between the unbroken rows. 30577, 30578.
            let n = js::max(3., js::round(wide / 3.4));
            for d in js::upto(a + 1.4, z - 0.8, 2.6) {
                for k in js::range(0., n - 1.) {
                    let x = left + wide * (k + 1.) / n;
                    b.sweep(Mat::STEEL, d - 0.34, d + 0.34, &[P(x - 0.34, top - 0.006), P(x + 0.34, top - 0.006)], 0xc6c9c8, 1., 3.2);
                    b.sweep(Mat::STRIP, d - 0.29, d + 0.29, &[P(x - 0.29, top - 0.012), P(x + 0.29, top - 0.012)], BRIGHT, 1., 3.2);
                }
            }
            None
        }
        "G105" => {
            // Geolpo Bukbyeon: glass panes in slanting bays between pale beams. 43628.
            let p = gate - 2.5;
            let q = js::min(z - 1.2, gate + 9.);
            let half = js::min(3.9, wide * 0.32);
            for i in js::range(0., 4.) {
                let l = mid - half + i * half / 2. + 0.14;
                let r = l + half / 2. - 0.28;
                b.sweep(Mat::LIGHT, p, q, &[P(l, top - 0.012), P(r, top - 0.012)], 0x9fc2ba, 1., 3.2);
                b.sweep(Mat::STRIP, p, q, &[P(l + 0.12, top - 0.02), P(l + 0.4, top - 0.02)], 0xe9fbf6, 1., 3.2);
                for d in js::upto(p + 1.4, q, 1.4) {
                    b.box_(Mat::STEEL, d, (l + r) / 2., top - 0.03, r - l, 0.03, 0.04, 0x8a9895);
                }
            }
            for i in js::range(0., 5.) {
                let x = mid - half + i * half / 2.;
                let beam = [P(x - 0.13, top), P(x - 0.13, top - 0.24), P(x + 0.13, top - 0.24), P(x + 0.13, top)];
                b.sweep(Mat::LIGHT, p, q, &beam, 0xd9dcda, 1., 3.2);
            }
            Some(Box::new(move |d, x| d > p - 0.6 && d < q + 0.6 && js::abs(x - mid) < half + 0.5))
        }
        "A11" => {
            // Terminal 2: a field of dark timber slats with thin lights. 27372.
            let (p, q, r) = (gate + 1.5, z - 1.5, mid - 0.4);
            for x in js::upto(left + 0.25, r, 0.27) {
                let slat = [P3(x, top - 0.004, 0.5), P(x, top - 0.14), P(x + 0.09, top - 0.14), P3(x + 0.09, top - 0.004, 0.5)];
                b.sweep(Mat::LIGHT, p, q, &slat, 0x7d6750, 1., 3.2);
            }
            for x in js::upto(left + 1.6, r, 2.16) {
                b.sweep(Mat::STRIP, p, q, &[P(x + 0.11, top - 0.05), P(x + 0.24, top - 0.05)], 0xfff4e2, 1., 3.2);
            }
            b.sweep(Mat::LIGHT, p, q, &[P(left, top - 0.002), P(r, top - 0.002)], 0x4d443b, 1., 3.2);
            downlights(b, room, |d, x| d > p - 0.4 && d < q + 0.4 && x < r + 0.4);
            Some(Box::new(|_, _| true))
        }
        "A09" => {
            // The cargo terminal: round lamps all over, and two rows of long ones
            // over the middle. 24881, 24889.
            downlights(b, room, |_, x| [-1., 1.].iter().any(|s| js::abs(x - mid - s * 1.5) < 0.45));
            for s in [-1., 1.] {
                for d in js::upto(a + 1.2, z - 1.4, 1.9) {
                    let lamp = [P(mid + s * 1.5 - 0.09, top - 0.015), P(mid + s * 1.5 + 0.09, top - 0.015)];
                    b.sweep(Mat::STRIP, d, d + 1.3, &lamp, BRIGHT, 1., 3.2);
                }
            }
            Some(Box::new(|_, _| true))
        }
        "A042" => {
            // Magongnaru: a lit cove follows the wall. 43722, 43724.
            for (x, s) in [(left, 1.), (right, -1.)] {
                b.sweep(Mat::LIGHT, a, z, &[P(x + s * 1.1, top), P(x + s * 1.1, top - 0.2), P(x, top - 0.2)], 0xe3e2de, 1., 3.2);
                b.sweep(Mat::STRIP, a, z, &[P(x + s * 1.13, top - 0.02), P(x + s * 1.45, top - 0.02)], BRIGHT, 1., 3.2);
            }
            Some(Box::new(move |_, x| x < left + 1.8 || x > right - 1.8))
        }
        _ => None,
    }
}

const BIRD: [&str; 13] = [
    "...........00...",
    "............000.",
    ".000.......00...",
    "00000.....000...",
    "0000000..0000...",
    ".000000000000...",
    "..00000000000...",
    "...0000000000...",
    "....00000000....",
    ".....000000.....",
    "......0..0......",
    "......0..0......",
    ".....00.00......",
];

/// Shafts, reliefs and counters. True where the wall on the right is taken,
/// so that no advertisements hang there.
pub fn own_hall(b: &Batch, id: &str, &Room { left, right, z, gate, y, top, .. }: &Room, posts: &[Post], tall: f64) -> bool {
    let u = gate + 4.5;
    let v = z - 5.1;
    let mid = (u + v) / 2.;
    let long = v - u;
    let face = right - 0.03;
    let slab = |key: Mat, low: f64, high: f64, out: f64, color: u32| {
        let line = [P(right, y + high), P(right - out, y + high), P(right - out, y + low), P(right, y + low)];
        b.sweep(key, u, v, &line, color, 1., 3.2);
    };
    // Diamond, disc or tile on the wall, tipped by `turn`.
    let chip = |key: Mat, d: f64, h: f64, w: f64, tall: f64, color: u32, out: f64, turn: f64| {
        b.box_r(key, d, face - out / 2., y + h, out, tall, w, color, 0., turn, 0.);
    };
    if matches!(id, "A01" | "A02" | "A03" | "A04") {
        // Fluted pale metal shafts without level joints. 18627, 24863, 43077.
        for &[d, x, r, h] in posts {
            for i in js::range(0., 24.) {
                let at = |t: f64, v: f64| b.coord(d + js::cos(t) * (r + 0.004), x + js::sin(t) * (r + 0.004), y + v);
                let t = i * PI / 12.;
                b.quad(Mat::PAINT, at(t, 0.14), at(t + 0.028, 0.14), at(t + 0.028, h - 0.08), at(t, h - 0.08), 0x8f9192, 1.);
            }
        }
    }
    match id {
        "G102" => {
            // Folded metal sheet with orange moons over a long timber bench. The wall
            // bends round like that of a drum. 35405.
            let deep = 1.9;
            let n = 14.;
            let bend = |d: f64| right - 0.03 - deep * js::pow(2. * (d - u) / long - 1., 2.);
            let lean = |d: f64| js::atan(4. * deep * (2. * (d - u) / long - 1.) / long);
            let round = |key: Mat, low: f64, high: f64, out: f64, color: u32, lid: bool| {
                for i in js::range(0., n) {
                    let d = u + long * i / n;
                    let e = u + long * (i + 1.) / n;
                    let (p, q) = (bend(d) - out, bend(e) - out);
                    let (low, high) = (y + low, y + high);
                    b.quad(key, b.coord(d, p, low), b.coord(d, p, high), b.coord(e, q, high), b.coord(e, q, low), color, 1.);
                    if lid {
                        b.quad(
                            key,
                            b.coord(d, p, high),
                            b.coord(d, p + 0.5, high),
                            b.coord(e, q + 0.5, high),
                            b.coord(e, q, high),
                            color,
                            1.,
                        );
                    }
                }
            };
            let high = top - y;
            round(Mat::STEEL, 0.92, high - 0.3, 0., 0x85898c, false);
            round(Mat::BASE, high - 0.3, high, 0.03, 0xecebe7, false);
            for d in js::upto(u + 0.06, v, 0.12) {
                b.box_r(Mat::STEEL, d, bend(d) - 0.02, y + 0.92 + (high - 1.22) / 2., 0.04, high - 1.24, 0.05, 0x6c7174, lean(d), 0., 0.);
            }
            for (t, h, r, s) in [(0.17, 1.75, 0.36, 1.), (0.5, 1.5, 0.32, -1.), (0.83, 1.95, 0.42, 1.)] {
                for i in js::range(0., 9.) {
                    let d = u + long * t;
                    let q = PI * (i + 0.5) / 9.;
                    let sin = js::sin(q);
                    let e = d + js::cos(q) * r;
                    let tall = r * (0.25 + 0.5 * sin);
                    b.box_r(Mat::PAINT, e, bend(e) - 0.05, y + h - s * sin * r * 0.75, 0.05, tall, 0.12, 0xc96a35, lean(e), 0., 0.);
                }
            }
            round(Mat::PAINT, 0., 0.46, 0.62, 0x5a2f22, true);
            round(Mat::PAINT, 0.46, 0.92, 0.16, 0x6a3828, true);
            // White returns close the drum against the straight wall.
            for d in [u, v] {
                let side = |x: f64, low: f64, high: f64| {
                    b.quad(
                        Mat::BASE,
                        b.coord(d, x, low),
                        b.coord(d, x, high),
                        b.coord(d, right, high),
                        b.coord(d, right, low),
                        0xe4e3df,
                        1.,
                    );
                };
                side(bend(d) - 0.62, y, y + 0.92);
                side(bend(d) - 0.05, y + 0.92, top);
            }
            true
        }
        "G105" => {
            // Two great birds of small steel blocks over a silver ground. 43626.
            slab(mat("wall-square"), 0.14, 2.5, 0.03, 0xa5a8a6);
            for (t, s) in [(0.31, 1.), (0.69, -1.)] {
                for (j, row) in BIRD.iter().enumerate() {
                    for (i, _) in row.bytes().enumerate().filter(|&(_, c)| c == b'0') {
                        let d = u + long * t + s * (i as f64 - 7.5) * 0.15;
                        let color = if (i + j) % 3 != 0 { 0x6f6a60 } else { 0x8f897b };
                        chip(Mat::STEEL, d, 2.36 - j as f64 * 0.145, 0.125, 0.115, color, 0.09, 0.2 * s);
                    }
                }
            }
            for i in 0..js::max(0., js::ceil(js::floor(long / 0.16))) as usize {
                for j in 0..3 {
                    if chance(i * 7 + j) > 0.25 {
                        let color = if j % 2 == 1 { 0x9b9689 } else { 0x7c776c };
                        chip(Mat::STEEL, u + 0.08 + i as f64 * 0.16, 0.24 + j as f64 * 0.13, 0.12, 0.1, color, 0.06, 0.);
                    }
                }
            }
            // Gilded uprights glow in the stone of the columns. 43622, 43628.
            for &[d, x, r, h] in posts {
                let half = r * 0.8;
                for s in [-1., 1.] {
                    for o in [-0.5, 0., 0.5] {
                        b.box_(Mat::LAMP, d + s * (half + 0.008), x + o * half, y + h / 2., 0.035, h - 0.5, 0.012, 0xffd79a);
                        b.box_(Mat::LAMP, d + o * half, x + s * (half + 0.008), y + h / 2., 0.012, h - 0.5, 0.035, 0xffd79a);
                    }
                }
            }
            true
        }
        "G107" => {
            // Dark timber with a golden stream, a globe and pale discs, high on the
            // wall that ends the open storey. 44573, 30581.
            let low = 2.78;
            let high = top - y + tall - 0.42;
            let half = js::min(5.7, (right - left) / 2. - 1.2);
            let mx = (left + right) / 2.;
            let tier = high - low;
            let board = [P(mx - half, y + low), P(mx - half, y + high), P(mx + half, y + high), P(mx + half, y + low)];
            b.sweep(Mat::PAINT, z - 0.09, z, &board, 0x3c2a22, 1., 3.2);
            let at = |x: f64, h: f64| b.coord(z - 0.09, x, y + h);
            b.quad(Mat::PAINT, at(mx - half, low), at(mx - half, high), at(mx + half, high), at(mx + half, low), 0x3c2a22, 1.);
            let flow = |t: f64| low + tier * (0.5 - 0.17 * js::cos(t * 4.4 + 0.5));
            let spot = |x: f64, h: f64, r: f64, color: u32| {
                let p = |k: f64| b.coord(z - 0.125, x + js::cos(k * PI / 3.) * r, y + h + js::sin(k * PI / 3.) * r);
                for i in js::range(1., 5.) {
                    b.quad(Mat::PAINT, p(0.), p(i), p(i + 1.), p(i + 1.), color, 1.);
                }
            };
            for i in 0..64 {
                let t = (i as f64 + 0.5) / 64.;
                let x = mx + half * (2. * t - 1.);
                let ends = js::abs(t - 0.42);
                let color = if i % 3 != 0 { 0xd8a531 } else { 0xe9c65a };
                b.box_(Mat::PAINT, z - 0.11, x, y + flow(t), 2. * half / 64. + 0.01, tier * (0.1 + 0.1 * js::sin(t * PI)), 0.04, color);
                // Discs crowd towards both ends.
                for k in 0..5 {
                    if ends < 0.1 || chance(i * 9 + k) > 0.25 + ends * 1.5 {
                        continue;
                    }
                    let r = 0.05 + chance(i + k * 31) * 0.09;
                    let side = if k % 2 == 1 { -1. } else { 1. };
                    let h = flow(t) + side * (0.24 + chance(i * 5 + k) * tier * (0.16 + ends * 0.6));
                    if h - r > low + 0.06 && h + r < high - 0.06 {
                        spot(x + (chance(i + k * 7) - 0.5) * 0.2, h, r, [0xe9ebe8, 0x58a9b0, 0xcfd6d4][(i + k) % 3]);
                    }
                }
            }
            let ball = |i: f64, j: f64| {
                let e = PI * j / 8.;
                let t = PI * i / 8.;
                let r = 0.62;
                b.coord(
                    z - 0.1 - js::sin(e) * js::sin(t) * r * 0.6,
                    mx - half * 0.16 - js::sin(e) * js::cos(t) * r,
                    y + low + tier * 0.52 - js::cos(e) * r,
                )
            };
            for i in js::range(0., 8.) {
                for j in js::range(0., 8.) {
                    let color = if j == 2. || j == 5. { 0x3c2a22 } else { 0xe2ab2c };
                    b.quad(Mat::PAINT, ball(i, j), ball(i + 1., j), ball(i + 1., j + 1.), ball(i, j + 1.), color, 1.);
                }
            }
            // Wide dark arcs in the floor of the open storey, and bell lamps.
            for r in [2.6, 4.3, 6.] {
                for i in js::range(0., 16.) {
                    let p = |k: f64, e: f64| b.coord(z - 0.4 - js::sin(k * PI / 16.) * e, mx + js::cos(k * PI / 16.) * e, y + 0.007);
                    b.quad(Mat::PAINT, p(i, r), p(i, r + 0.62), p(i + 1., r + 0.62), p(i + 1., r), 0x55585c, 1.);
                }
            }
            if tall != 0. {
                for d in [z - 3.2, z - 7.4] {
                    for s in [-1., 1.] {
                        let x = mx + s * 1.9;
                        let h = top + tall;
                        b.box_(Mat::STEEL, d, x, h - 0.3, 0.03, 0.6, 0.03, 0xb9bdbe);
                        turned_shaft(b, Mat::STEEL, d, x, &[[h - 0.85, 0.26], [h - 0.68, 0.2], [h - 0.55, 0.06]], 0xc6c9ca, 12.);
                        disc(b, Mat::LAMP, d, x, h - 0.84, 0.2, 0xfff2d6);
                    }
                }
            }
            // The columns open like dishes below the ceiling.
            for &[d, x, r, h] in posts {
                let dish = [
                    [y + h - 0.95, r + 0.01],
                    [y + h - 0.62, r + 0.1],
                    [y + h - 0.42, r + 0.34],
                    [y + h - 0.3, r + 0.62],
                    [y + h - 0.16, r + 0.62],
                ];
                turned_shaft(b, Mat::BASE, d, x, &dish, 0xe9eae7, 20.);
                floor_ring(b, d, x, y + h - 0.16, r, r + 0.62, 0xd9dbd8, 20.);
            }
            true
        }
        "G108" => {
            let hole = |d: f64, h: f64, r: f64| b.box_(Mat::PAINT, d, left + 0.185, y + h, 0.006, r * 2., r * 1.5, 0x2b2a5e);
            // Raised diamonds in six colours, crowding along a pale board. 43649.
            slab(Mat::PAINT, 0.95, 2.45, 0.05, 0xe9eae7);
            let shades = [0xd8a62a, 0xb23a2c, 0x4a78bd, 0x6ca046, 0xd6742b, 0xf0f0ec, 0x3c4f96, 0xf0f0ec];
            for (i, d) in js::upto(u + 0.4, v - 0.35, 0.31).enumerate() {
                for j in 0..3 {
                    if chance(i * 13 + j * 5) < 0.24 {
                        continue;
                    }
                    let h = 1.24 + j as f64 * 0.4 + (i % 2) as f64 * 0.2;
                    let size = 0.34 + chance(i + j * 17) * 0.09;
                    if h + size * 0.71 < 2.44 {
                        let color = shades[js::floor(chance(i * 3 + j * 29) * 8.) as usize];
                        chip(Mat::PAINT, d, h, size, size, color, 0.08 + 0.05 * ((i + j) % 3) as f64, PI / 4.);
                    }
                }
            }
            // Rainbow planks with round holes beside frames set into each other. 43661.
            let p = gate + 12.5;
            let q = js::min(p + 4.2, z - 0.6);
            let x0 = left + 0.06;
            b.box_(Mat::STEEL, (p + q) / 2., left + 0.03, y + 1.68, 0.06, 1.72, q - p + 0.12, 0xa6a9ab);
            b.box_(Mat::PAINT, (p + q) / 2., left + 0.062, y + 1.68, 0.01, 1.6, q - p, 0x2b2a5e);
            let cell = (q - p) / 14.;
            let few = [0xe3c62f, 0xeceae4, 0x5da83c, 0x6fb4dc, 0x8a5aa8, 0xd8702c];
            let rest = [0xe3c62f, 0x6fb4dc, 0xe59ab8, 0xeceae4, 0xc23a2e];
            for n in (0..14).filter(|n| !(6..9).contains(n)) {
                let i = n as f64;
                let d = p + cell * (i + 0.5);
                let tall = 1.6 - if n < 6 { 0.04 * (5. - i) } else { 0.03 * (13. - i) };
                let color = if n < 6 { few[n] } else { rest[n - 9] };
                b.box_(Mat::PAINT, d, x0 + 0.07, y + 0.88 + tall / 2., 0.1, tall, cell * 0.72, color);
                for k in 0..2 {
                    hole(d, 1.15 + chance(n * 7 + k) * 0.4 + k as f64 * 0.5, cell * 0.24);
                }
            }
            for (k, color) in [0xc23a2e, 0xd8702c, 0xe3c62f, 0x5da83c, 0x6fb4dc, 0x3b3f96].into_iter().enumerate() {
                let k = k as f64;
                b.box_(Mat::PAINT, p + cell * 7.5, x0 + 0.11 - k * 0.008, y + 1.68, 0.02, 1.6 - k * 0.25, cell * (3. - k * 0.46), color);
            }
            for &[d, x, r, _] in posts {
                floor_ring(b, d, x, y + 0.012, r + 0.5, r + 0.95, 0x5e6062, 28.);
            }
            true
        }
        "G109" => {
            // Timber boards with a hedge between them, benches in front, and columns
            // that grow into the ceiling like trees. 41331, 41471.
            slab(Mat::PAINT, 0.14, 2.8, 0.04, WOOD);
            for d in js::upto(u + 0.3, v, 0.3) {
                b.box_(Mat::BASE, d, right - 0.043, y + 1.47, 0.008, 2.66, 0.012, 0x8a6440);
            }
            slab(Mat::BASE, 1.05, 1.85, 0.1, 0x2f4a2a);
            for i in 0..js::max(0., js::floor(long * 11.)) as usize {
                let s = 0.09 + chance(i * 3) * 0.09;
                let color = [0x3d6432, 0x4b7a3b, 0x2c5128][i % 3];
                let d = u + chance(i) * long;
                b.box_r(
                    Mat::BASE,
                    d,
                    right - 0.12,
                    y + 1.07 + chance(i + 90) * 0.76,
                    0.05,
                    s,
                    s,
                    color,
                    chance(i + 7) * 2.,
                    chance(i + 4) * 3.,
                    0.,
                );
            }
            slab(Mat::PAINT, 0., 0.45, 0.55, 0xdcd9d0);
            clockwork(b, left, gate + 12.1, z - 0.5, y);
            // Rust-coloured flagstones cover the middle of the open floor. 41471.
            for (i, d) in js::upto(gate + 2.2, f64::INFINITY, 0.9).take_while(|d| d + 0.9 < z - 3.4).enumerate() {
                let (mut x, mut j) = (left + 2.3, 0);
                while x < right - 2.3 {
                    let e = js::min(right - 2.3, x + 0.7 + chance(i * 37 + j) * 0.9);
                    let color = [0xb0603c, 0xa8573a, 0xbf7148, 0x9f5238][js::floor(chance(i * 11 + j * 5) * 4.) as usize];
                    b.sweep(mat("paving"), d, d + 0.9, &[P(x, y + 0.005), P(e, y + 0.005)], color, 1.2, 3.2);
                    x = e;
                    j += 1;
                }
            }
            for &[d, x, r, h] in posts {
                let trunk = [
                    [y + 0.45, r + 0.03],
                    [y + 1.3, r + 0.04],
                    [y + h - 1.05, r + 0.14],
                    [y + h - 0.6, r + 0.42],
                    [y + h - 0.28, r + 1.],
                    [y + h - 0.1, r + 1.75],
                ];
                turned_shaft(b, Mat::PAINT, d, x, &trunk, WOOD, 22.);
                for i in js::upto(0., 22., 2.) {
                    let p = |k: f64, e: f64| round(b, d, x, i, 22., e, y + k);
                    b.rod(Mat::BASE, p(0.5, r + 0.05), p(h - 1.05, r + 0.16), 0.012, 0x8a6440, 0.);
                    b.rod(Mat::BASE, p(h - 0.6, r + 0.44), p(h - 0.1, r + 1.76), 0.014, 0x8a6440, 0.);
                }
                // A stone seat goes round the foot.
                b.pole(Mat::BASE, d, x, y + 0.22, r + 0.42, 0.44, 0xd8d5cb);
            }
            true
        }
        "G104" => {
            // Thin boards on edge spread from the tiled shafts like a trumpet, held by
            // hoops. Charcoal ribs stand in the wall. 30569, 32868, 34047.
            for &post in posts {
                trumpet(b, post, y);
            }
            for (x, s) in [(left, 1.), (right, -1.)] {
                for d in [gate - 5.6, gate + 13.4] {
                    if d < z - 3.6 || s > 0. {
                        for i in js::range(0., 7.) {
                            b.box_(Mat::PAINT, d + (i - 3.) * 0.13, x + s * 0.035, y + 1.85, 0.05, 1.5, 0.06, 0x2f3236);
                        }
                    }
                }
            }
            false
        }
        "G103" => {
            // Lime shafts under a white collar, with a yellow line winding up. 35409, 30566.
            for &[d, x, r, h] in posts {
                b.pole(Mat::PAINT, d, x, y + (h - 0.3) / 2. + 0.07, r + 0.012, h - 0.44, 0x8fae22);
                let n = 40.;
                let p = |i: f64| {
                    let t = i * 2. * PI * 1.6 / n;
                    b.coord(d + js::cos(t) * (r + 0.02), x + js::sin(t) * (r + 0.02), y + 0.2 + (h - 0.6) * i / n)
                };
                for i in js::range(0., n) {
                    b.rod(Mat::PAINT, p(i), p(i + 1.), 0.02, 0xe3b52c, 0.);
                }
            }
            false
        }
        "G106" => {
            // Pale yellow lights stand on the corners of the square columns, and dark
            // boards with an arrow point to the platforms. 35416, 30578.
            for &[d, x, r, h] in posts {
                let half = r * 0.8;
                for s in [-1., 1.] {
                    for o in [-1., 1.] {
                        b.box_(Mat::LAMP, d + s * (half - 0.03), x + o * (half + 0.006), y + h / 2. + 0.2, 0.012, h - 1.1, 0.05, 0xffd27a);
                    }
                }
                for s in [-1., 1.] {
                    let f = d + s * (half + 0.012);
                    b.box_(Mat::PAINT, f, x, y + 1.02, half * 1.86, 1.96, 0.02, 0x1d1f21);
                    for o in [-1., 1.] {
                        let c = o * half * 0.46;
                        let q = |k: f64, e: f64| b.coord(f + s * 0.014, x + (c + o * k), y + e);
                        for (from, to) in [((-0.09, 1.74), (0.09, 1.74)), ((0.09, 1.74), (0.03, 1.8)), ((0.09, 1.74), (0.03, 1.68))] {
                            b.rod(Mat::PAINT, q(from.0, from.1), q(to.0, to.1), 0.012, 0xf2f2ee, 0.);
                        }
                        b.box_(Mat::PAINT, f + s * 0.012, x + c, y + 1.28, 0.16, 0.07, 0.004, 0xf2f2ee);
                    }
                }
            }
            false
        }
        "A02" => {
            // Upright strips of dark and pale stone. 24302, 24303.
            for (x, s) in [(left, 1.), (right, -1.)] {
                for (i, d) in js::upto(gate - 6., z - 0.3, 0.62).enumerate() {
                    if i % 2 == 1 {
                        let strip = [P(x + s * 0.01, y + 0.13), P(x + s * 0.01, top)];
                        b.sweep(WALL_GRAIN, d, js::min(z, d + 0.62), &strip, 0x777778, GRAIN_PITCH, 3.2);
                    }
                }
            }
            false
        }
        "A042" => {
            // White shells widen towards the ceiling over charcoal rings. 43722, 27507.
            for &[d, x, r, h] in posts {
                let shell = [
                    [y + 0.14, r + 0.05],
                    [y + 1.2, r + 0.05],
                    [y + 1.9, r + 0.12],
                    [y + 2.4, r + 0.27],
                    [y + h - 0.12, r + 0.52],
                    [y + h, r + 0.56],
                ];
                turned_shaft(b, Mat::BASE, d, x, &shell, 0xe4e4e0, 24.);
                for (k, e) in [(0.75, 0.055), (1.35, 0.065), (1.95, 0.165)] {
                    b.hoop(Mat::STEEL, d, x, y + k, r + e, 0.014, 0x8f9290);
                }
                floor_ring(b, d, x, y + 0.012, r + 0.55, r + 1.05, 0x55585a, 28.);
                floor_ring(b, d, x, y + 0.012, r + 1.3, r + 1.42, 0x55585a, 28.);
            }
            // Blue tiles with slender white and green trees on the wall. Photo 43711.
            if long < 4. {
                return false;
            }
            let (p, q) = (u + 0.2, v - 0.2);
            let cells = js::round((q - p) / 0.42);
            let size = (q - p) / cells;
            let (low, rows) = (0.42, 5.);
            let (foot, head) = (y + (low - 0.07), y + (low + rows * size + 0.07));
            let ground = [P(right, head), P(right - 0.03, head), P(right - 0.03, foot), P(right, foot)];
            b.sweep(Mat::PAINT, p - 0.07, q + 0.07, &ground, 0x3a3330, 1., 3.2);
            for i in js::range(0., cells) {
                for j in js::range(0., rows) {
                    let color = [0x4f7fb5, 0x5b8abb, 0x4676ad, 0x6793bf][((i * 5. + j * 7. + i * j) % 4.) as usize];
                    chip(Mat::PAINT, p + size * (i + 0.5), low + size * (j + 0.5), size - 0.012, size - 0.012, color, 0.045, 0.);
                }
            }
            let h = low + rows * size;
            let tree = |d: f64, from: f64, e: f64, to: f64, k: f64, c: u32| {
                b.rod(Mat::PAINT, b.coord(d, face - 0.052, y + from), b.coord(e, face - 0.052, y + to), k, c, 0.);
            };
            for (n, d) in js::upto(p + 0.3, q - 0.45, 0.36).enumerate() {
                let i = n as f64;
                let c = if n % 3 == 1 { 0x3d7a3f } else { 0xe3e6dc };
                let lean = 0.1 * js::sin(i * 2.1);
                let mid = low + (h - low) * (0.45 + 0.12 * js::sin(i * 1.7));
                tree(d, low + 0.02, d + lean, mid, 0.022, c);
                for k in [-1., 0., 1.] {
                    tree(d + lean, mid, d + lean + k * 0.17, mid + (h - mid) * if k != 0. { 0.68 } else { 0.85 }, 0.013, c);
                }
                for m in 0..20 {
                    let k = m as f64;
                    let spread = js::sqrt(k / 20.);
                    let color = [0xe9e4ea, 0x4c8a49, 0xd9b9cf, 0x376f3b][(m + n) % 4];
                    let (e, tall) = (d + lean + 0.32 * js::cos(k * 2.4) * spread, h - 0.37 + 0.33 * js::sin(k * 2.4) * spread);
                    chip(Mat::PAINT, e, tall, 0.09, 0.035, color, 0.056, k * 0.9);
                }
            }
            true
        }
        "A09" => {
            // Ribbed collars below the ceiling, and a blue crescent counter. 24881, 40826.
            for &[d, x, r, _] in posts {
                for i in js::range(0., 5.) {
                    b.pole(Mat::STEEL, d, x, y + 2.14 + i * 0.075, r + 0.02, 0.04, 0x9a9d9e);
                }
            }
            counter(b, mid, right - 0.15, y, 1.5, 0x2c62a8, 0xe5e7e6);
            b.box_(Mat::PAINT, mid, right - 0.1, y + 2.32, 0.12, 0.42, 3.4, 0x2456a6);
            true
        }
        "A11" => {
            // An information desk below a floating oval that glows from beneath. 42752, 47035.
            let x = right - 3.1;
            let c = |k: f64, i: f64, h: f64| {
                let t = i * 2. * PI / 32.;
                b.coord(mid + js::cos(t) * 3. * k, x + js::sin(t) * 1.75 * k, h)
            };
            // Rings of the oval, from [size, height] to [size, height].
            let bands = |list: &[(Mat, [f64; 2], [f64; 2], u32)]| {
                for i in js::range(0., 32.) {
                    for &(key, [k, h], [l, g], color) in list {
                        b.quad(key, c(k, i, h), c(k, i + 1., h), c(l, i + 1., g), c(l, i, g), color, 1.);
                    }
                }
            };
            if long < 6.5 || posts.iter().any(|&[d, q, r, _]| js::abs(d - mid) < 3. + r && js::abs(q - x) < 1.3 + r) {
                counter(b, mid, right - 0.15, y, 1.5, 0x2456a6, 0xf0f1f0);
            } else {
                bands(&[
                    (Mat::PAINT, [0.62, y], [0.66, y + 1.02], 0xf0f1f0),
                    (Mat::PAINT, [0.66, y + 1.02], [0.5, y + 1.02], 0xdfe2e4),
                    (Mat::PAINT, [0.64, y + 0.48], [0.652, y + 0.78], 0x2456a6),
                ]);
            }
            bands(&[
                (Mat::LIGHT, [1., top - 0.42], [1.04, top - 0.1], 0xf4f5f4),
                (Mat::STRIP, [1., top - 0.42], [0.84, top - 0.4], 0xfff3df),
                (Mat::LIGHT, [0.84, top - 0.4], [0., top - 0.36], 0x9a9b9b),
            ]);
            true
        }
        _ => false,
    }
}

/// Toothed wheels, a clock and two travellers on the wall to the left.
/// Photo 43643. Only the idea is taken over, the arrangement is new.
fn clockwork(b: &Batch, x: f64, from: f64, to: f64, y: f64) {
    let long = to - from;
    let disc = |d: f64, h: f64, r: f64, out: f64, color: u32, key: Mat, n: f64| {
        let p = |i: f64| {
            let t = i * 2. * PI / n;
            b.coord(d + js::cos(t) * r, x + out, y + h + js::sin(t) * r)
        };
        // Opposite pairs of the rim close the round.
        for i in js::range(0., n / 2.) {
            b.quad(key, p(i), p(i + 1.), p(n - i - 1.), p(n - i), color, 1.);
        }
    };
    let cog = |d: f64, h: f64, r: f64, out: f64, color: u32| {
        let teeth = js::max(8., js::round(r * 46.));
        disc(d, h, r, out, color, Mat::STEEL, 20.);
        disc(d, h, r * 0.62, out + 0.006, 0xdcdddb, Mat::PAINT, 20.);
        disc(d, h, r * 0.2, out + 0.012, 0x5d5f60, Mat::PAINT, 20.);
        for i in js::range(0., teeth) {
            let t = i * 2. * PI / teeth;
            let (e, u) = (d + js::cos(t) * r * 1.06, y + h + js::sin(t) * r * 1.06);
            b.box_r(Mat::STEEL, e, x + out - 0.012, u, 0.024, PI * r / teeth, r * 0.16, color, 0., t, 0.);
        }
    };
    // Discs of sea green with pale lines behind the figures.
    for (t, h, r) in [(0.63, 1.35, 0.55), (0.72, 1.2, 0.4)] {
        disc(from + long * t, h, r, 0.014, 0x2fa3a8, Mat::PAINT, 20.);
        for k in [-2., -1., 0., 1., 2.] {
            let wide = 1.8 * r * js::sqrt(1. - js::pow(k * 0.32, 2.));
            b.box_(Mat::PAINT, from + long * t, x + 0.018, y + h + k * r * 0.32, 0.004, 0.02, wide, 0xe6eceb);
        }
    }
    // The train of wheels falls from the left and climbs again to the clock.
    for n in 0..13 {
        let i = n as f64;
        let t = 0.05 + i * 0.037;
        let r = 0.065 + 0.075 * chance(n * 11 + 3);
        let h = 2.28 - 1.05 * js::pow(js::sin(t * 3.1), 2.) + 0.08 * js::sin(i * 2.3);
        cog(from + long * t, h, r, 0.03 + 0.012 * (i % 3.), if n % 4 == 1 { 0x7a7c7d } else { 0xa9abaa });
    }
    for i in js::range(0., 7.) {
        let color = if i == 3. { 0xc2425a } else { 0x8d9091 };
        disc(from + long * (0.42 + i * 0.02), 1.72 + 0.12 * js::sin(i * 1.7), 0.035, 0.03, color, Mat::STEEL, 12.);
    }
    let (face, h) = (from + long * 0.88, 1.62);
    cog(face, h, 0.52, 0.05, 0x8f9292);
    disc(face, h, 0.45, 0.064, 0xe9eae7, Mat::PAINT, 24.);
    let mark = |t: f64, r: f64, out: f64, tall: f64, l: f64, color: u32| {
        b.box_r(Mat::PAINT, face + js::cos(t) * r, x + out, y + h + js::sin(t) * r, 0.004, tall, l, color, 0., t, 0.);
    };
    for i in js::range(0., 12.) {
        mark(i * PI / 6., 0.38, 0.067, 0.018, if i % 3. != 0. { 0.05 } else { 0.09 }, 0x3a3d40);
    }
    // The hands turn about their own middle.
    for (t, l) in [(0.9, 0.2), (2.4, 0.3)] {
        let (e, u) = (face + js::cos(t) * l / 2., y + h + js::sin(t) * l / 2.);
        b.box_r(Mat::PAINT, e, x + 0.071, u, 0.004, 0.022, l, 0x24282b, 0., t, 0.);
    }
    cog(from + long * 0.97, 0.85, 0.17, 0.035, 0x8a7fa8);
    // Travellers with cases as flat blue-grey plates.
    for (t, k, low) in [(0.6, 1., 0.4), (0.75, -1., 0.95)] {
        let d = from + long * t;
        let c = 0x55758c;
        disc(d, low + 1., 0.075, 0.041, c, Mat::PAINT, 14.);
        for [o, v, l, tall, turn] in [
            [0., 0.72, 0.2, 0.4, 0.],
            [-0.07, 0.3, 0.075, 0.52, -0.28],
            [0.07, 0.3, 0.075, 0.52, 0.28],
            [0.16, 0.62, 0.055, 0.36, 0.7],
            [0.34, 0.3, 0.24, 0.34, 0.],
            [0.29, 0.49, 0.03, 0.1, 0.],
        ] {
            b.box_r(Mat::PAINT, d + k * o, x + 0.03, y + low + v, 0.02, tall, l, c, 0., k * turn, 0.);
        }
    }
}
/// Half round counter against the wall on the right.
fn counter(b: &Batch, d: f64, x: f64, y: f64, r: f64, color: u32, top: u32) {
    let n = 14.;
    let p = |i: f64, k: f64, h: f64| {
        let t = PI * i / n;
        b.coord(d - js::cos(t) * k * 1.3, x - js::sin(t) * k, y + h)
    };
    for i in js::range(0., n) {
        b.quad(Mat::PAINT, p(i, r - 0.08, 0.), p(i + 1., r - 0.08, 0.), p(i + 1., r, 1.), p(i, r, 1.), color, 1.);
        b.quad(Mat::PAINT, p(i, r + 0.05, 1.), p(i + 1., r + 0.05, 1.), p(i + 1., r - 0.45, 1.), p(i, r - 0.45, 1.), top, 1.);
        b.quad(Mat::PAINT, p(i, r + 0.05, 0.93), p(i + 1., r + 0.05, 0.93), p(i + 1., r + 0.05, 1.), p(i, r + 0.05, 1.), top, 1.);
    }
    b.face(Mat::SHADOW, d, x - r / 2., y + 0.016, r * 2.6, r * 3., 0., 0xffffff, -HALF);
}
