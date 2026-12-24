//! `src/scene/stations/gwanggyo.ts`.
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::signs::Signs;
use crate::scene::way::gap_at;

// Gwanggyo (D19), the open terminus of the Shinbundang line. Shapes follow the
// cab video te6Zs1Dt26g 42:06-42:30 and the platform photographs linked in
// docs/seoul-shinbundang-platforms.md. Heights are estimated from the doors.

/// Ratios of the way from Gwanggyo Jungang, from the mouth of the tunnel to the
/// station yard (te6Zs1Dt26g 2496 to 2513 s).
const HOOPS: [f64; 2] = [0.664, 0.845];
/// Steel hoops on a low kerb between the two roads of the cutting.
pub fn gwanggyo_hoops(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    if c.line.code != "Kg" {
        return;
    }
    let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
    let from = at("D18");
    let span = at("D19") - from;
    let [p, q] = HOOPS.map(|r| from + span * r);
    let (u, v) = (js::max(a, js::min(p, q)), js::min(z, js::max(p, q)));
    if v - u < 0.1 {
        return;
    }
    let mid = |d: f64| gap_at(c, d) / 2.;
    let tone = 0xb9ae9f;
    let kerb = [P(-0.42, -0.5), P(-0.42, -0.12), P(0.42, -0.12), P(0.42, -0.5)];
    b.sweep_with(Mat::CEMENT, u, v, &kerb, 0xb0a99b, 2., 2., Sweep { shift: Some(&mid), ..Sweep::default() });
    for d in js::upto(js::ceil(u / 4.5) * 4.5, v, 4.5) {
        let x = mid(d);
        for s in [-1., 1.] {
            b.pole(Mat::STEEL, d, x + s * 0.24, 0.4, 0.034, 1.04, tone);
        }
        b.box_(Mat::STEEL, d, x, 0.93, 0.55, 0.066, 0.066, tone);
        b.box_(Mat::STEEL, d, x, 0.36, 0.46, 0.05, 0.05, tone);
    }
}

/// Full-height windows behind two handrails, between square white posts.
#[allow(clippy::too_many_arguments)]
pub fn gwanggyo_walls(b: &Batch, a: f64, z: f64, lo: f64, hi: f64, f: f64, steel: u32) {
    let n = js::ceil((z - a) / 1.54);
    let pitch = (z - a) / n;
    let frame = 0xd5d8d8;
    for (x, s) in [(lo, -1.), (hi, 1.)] {
        b.sweep(Mat::CEMENT, a, z, &[P(x, 0.9), P(x, f + 0.2), P(x - s * 0.14, f + 0.2), P(x - s * 0.14, f)], 0xb4b2ac, 2., 3.2);
        b.sweep(Mat::GLASS, a, z, &[P(x, f + 0.2), P(x, 5.95)], 0xb9d2d6, 1., 3.2);
        for h in [f + 0.2, f + 1.12, f + 2.62, 5.88] {
            b.sweep(Mat::PAINT, a, z, &[P(x - s * 0.06, h), P(x - s * 0.06, h + 0.07), P(x + s * 0.05, h + 0.07)], frame, 1., 3.2);
        }
        for i in js::range_to(0., n) {
            let (w, l, color) = if i % 4. != 0. { (0.09, 0.07, frame) } else { (0.2, 0.18, steel) };
            b.box_(Mat::PAINT, a + i * pitch, x, (f + 5.95) / 2., w, 5.95 - f, l, color);
        }
        for h in [0.62, 0.92] {
            b.pipe(Mat::STEEL, a, z, x - s * 0.2, f + h, 0.026, 0xc3c7c8);
        }
        for i in js::upto(0., n, 2.) {
            let d = a + i * pitch;
            b.rod(Mat::STEEL, b.coord(d, x, f + 0.92), b.coord(d, x - s * 0.2, f + 0.92), 0.018, 0xa9adae, 0.);
        }
    }
}

/// Steel rib that stands against the windows and bends over into the roof
/// (photographs 46508 and 40747), with hangers for the light trunking.
#[allow(clippy::too_many_arguments)]
pub fn gwanggyo_rib(b: &Batch, d: f64, lo: f64, hi: f64, side: f64, f: f64, trays: &[f64], color: u32) {
    let wall = if side < 0. { lo } else { hi };
    let at = |u: f64| wall - side * u;
    let roof = |x: f64| {
        let t = 2. * (x - lo) / (hi - lo) - 1.;
        5.95 + 2.68 * (1. - t * t)
    };
    let line = [
        [0.3, f],
        [0.3, 4.7],
        [0.38, 5.3],
        [0.62, 5.85],
        [1.05, 6.28],
        [1.75, roof(at(1.75)) - 0.14],
        [2.75, roof(at(2.75)) - 0.14],
    ];
    for (i, w) in line.windows(2).enumerate() {
        let ([u, h], [v, k]) = (w[0], w[1]);
        let (dx, dy) = (at(v) - at(u), k - h);
        let length = js::hypot(&[dx, dy]) + if i > 0 { 0.05 } else { 0. };
        b.box_r(Mat::PAINT, d, (at(u) + at(v)) / 2., (h + k) / 2., 0.32, length, 0.2, color, 0., 0., -js::atan2(dx, dy));
    }
    b.box_(Mat::STEEL, d, at(0.3), f + 0.1, 0.42, 0.2, 0.32, 0xa9adae);
    for &x in trays {
        b.box_(Mat::STEEL, d, x, (5.34 + roof(x) - 0.1) / 2., 0.03, roof(x) - 5.44, 0.03, 0x9a9ea0);
    }
}

/// White panelled ticket hall over both tracks, with a row of small windows.
pub fn gwanggyo_house(b: &Batch, d: f64, lo: f64, hi: f64, labels: &Signs) {
    let (l, r) = (lo - 1.6, hi + 6.4);
    let (x, w) = ((l + r) / 2., r - l);
    let (bottom, top, long) = (6.46, 13.4, 14.);
    let (wall, seam) = (0xe9e8e3, 0xbfbeb9);
    b.box_(Mat::CEMENT, d, x, bottom + 0.29, w, 0.58, long, 0x6f6e6b);
    b.box_(Mat::BASE, d, x, (bottom + 0.58 + top) / 2., w - 0.1, top - bottom - 0.58, long - 0.1, wall);
    b.box_(Mat::BASE, d, x, top + 0.12, w + 0.3, 0.24, long + 0.3, 0xc9c8c3);
    for j in js::range_to(-3., 3.) {
        b.box_(Mat::BASE, d + j * 2.1, x, bottom - 0.1, w, 0.24, 0.2, 0x5f6062);
    }
    for s in [-1., 1.] {
        let face = d + s * long / 2.;
        for y in js::upto(bottom + 1.55, top, 1.02) {
            b.box_(Mat::BASE, face, x, y, w, 0.02, 0.012, seam);
        }
        for q in js::upto(l + 1.5, r - 0.2, 1.5) {
            b.box_(Mat::BASE, face, q, (bottom + 0.58 + top) / 2., 0.02, top - bottom - 0.6, 0.012, seam);
        }
        // Narrow casements in pairs above the slab.
        for q in js::upto(l + 2.1, r - 1., 3.4) {
            for h in [bottom + 1.5, bottom + 2.1] {
                b.box_(Mat::GLASS, face + s * 0.012, q, h, 0.62, 0.5, 0.02, 0x5b6d74);
                b.box_(Mat::PAINT, face + s * 0.016, q, h - 0.27, 0.7, 0.05, 0.04, 0xd9dad7);
            }
        }
        b.face(labels.exterior, face + s * 0.03, r - 5.6, top - 2.2, 6.4, 1.28, if s > 0. { PI } else { 0. }, WHITE, 0.);
    }
    for (q, s) in [(l, -1.), (r, 1.)] {
        b.sweep(
            Mat::STEEL,
            d - long / 2. + 1.4,
            d + long / 2. - 1.4,
            &[P(q + s * 0.012, bottom + 2.6), P(q + s * 0.012, bottom + 3.9)],
            0x6d8087,
            1.,
            3.2,
        );
        for j in js::range_to(-3., 3.) {
            b.box_(Mat::PAINT, d + j * 1.7, q + s * 0.02, bottom + 3.25, 0.05, 1.3, 0.07, 0xd9dad7);
        }
    }
    // Round steel columns between and beyond the tracks, on concrete feet.
    for q in [lo - 1., (lo + hi) / 2., hi + 1., r - 1.] {
        for t in [-5.6, 0., 5.6] {
            b.pole(Mat::PAINT, d + t, q, (bottom - 0.4) / 2., 0.16, bottom + 0.4, 0xd2d5d4);
            b.box_(Mat::CEMENT, d + t, q, -0.1, 0.5, 0.8, 0.62, 0xb4b2ac);
        }
    }
}
