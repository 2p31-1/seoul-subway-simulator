//! src/scene/stations/line34-halls.ts
//!
//! Features that only one ticket hall of Lines 3 and 4 has, read from
//! photographs taken at the gates. Links are in docs/seoul-concourse.md.
//! Sizes are estimates, and so are the places along the hall.
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::scene::geometry::{Batch, P, WHITE};
use crate::scene::platform_finish::Wall;
use crate::scene::stations::nine_ceiling::Room;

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
fn waffle(b: &Batch, &Room { left, right, a, z, gate, top, .. }: &Room) {
    let n = 2. * js::max(3., js::round((right - left) / 3.4));
    let w = (right - left) / n;
    let h = top - 0.17;
    let color = 0xb9ab86;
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
/// Mia: open grids of reddish brown blades over the gates.
fn blades(b: &Batch, &Room { left, right, a, z, gate, top, .. }: &Room) {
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
pub fn line_hall(b: &Batch, station: (&str, &str), room: &Room) {
    match station {
        ("K3", "324") => lines(b, room, &[(0.95, 0.24), (2.05, 0.24)], 0x8a5b41),
        ("K3", "343") => ducts(b, room),
        ("K4", "408") => stained(b, room),
        ("K4", "413") => drum(b, room),
        ("K4", "415") => blades(b, room),
        ("K4", "422") => arches(b, room),
        ("K4", "427") => plaid(b, room),
        ("K4", "429") => cascade(b, room),
        ("K4", "440") => askew(b, room),
        ("K4", "441") => waffle(b, room),
        ("K4", "442") => green(b, room),
        _ => {}
    }
}
