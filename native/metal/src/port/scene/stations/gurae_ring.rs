//! src/scene/stations/gurae-ring.ts
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::stations::exit_form::Site;

// Gurae 1: the steps lie under a round raised walk. Its outer side swells in
// pale planks, white ribs curl over the railing, and the middle is open with a
// glazed lift rising through it. Photos 43590, 6380 to 6382. The map has no
// exit here, so the ring stands over the estimated one. Local v runs into the
// exit; the ring lies toward its mouth, clear of the road behind (OSM).
pub const RING_V: f64 = -2.8;
pub const REACH: f64 = 8.5;
const OPEN: f64 = 4.3;
pub fn ring(b: &Batch, s: &Site) {
    let (c, reach, open) = (RING_V, REACH, OPEN);
    let n = 36.;
    let plank = 0xd8d3c6;
    let rib = 0xe9e8e3;
    let low = 4.15;
    let at = |i: f64, r: f64, h: f64| {
        let a = i / n * 2. * PI;
        (s.point)(r * js::sin(a), h, c - r * js::cos(a))
    };
    // Swelling side, from the soffit out to the widest course and in again.
    let side = [[reach - 0.95, low], [reach - 0.3, low + 0.35], [reach - 0.02, low + 0.85], [reach, low + 1.3], [reach - 0.15, low + 1.75]];
    for i in js::range(0., n) {
        for j in 1..side.len() {
            let [r, h] = side[j - 1];
            let [q, k] = side[j];
            b.quad(Mat::BASE, at(i, r, h), at(i + 1., r, h), at(i + 1., q, k), at(i, q, k), if j % 2 != 0 { plank } else { 0xcfc9bb }, 1.2);
            b.rod(Mat::BASE, at(i, r, h), at(i + 1., r, h), 0.018, 0xa88f77, 0.);
        }
        b.quad(Mat::BASE, at(i, open, low), at(i, reach - 0.95, low), at(i + 1., reach - 0.95, low), at(i + 1., open, low), 0xc2c3c1, 1.2);
        b.quad(
            Mat::CEMENT,
            at(i, open, low + 1.35),
            at(i, reach - 0.1, low + 1.35),
            at(i + 1., reach - 0.1, low + 1.35),
            at(i + 1., open, low + 1.35),
            0xa79f94,
            1.2,
        );
        b.quad(Mat::BASE, at(i, open, low), at(i + 1., open, low), at(i + 1., open, low + 1.55), at(i, open, low + 1.55), 0xb9bab7, 1.2);
        // Railings round both edges.
        for [r, h] in [[reach - 0.25, 2.85], [open + 0.08, 2.55]] {
            b.rod(Mat::STEEL, at(i, r, low + h), at(i + 1., r, low + h), 0.035, 0xb9aa97, 0.);
            for k in [0., 0.25, 0.5, 0.75] {
                b.rod(Mat::STEEL, at(i + k, r, low + 1.4), at(i + k, r, low + h), 0.014, 0xb9aa97, 0.);
            }
        }
        if i % 2. != 0. {
            continue;
        }
        // Ribs follow the swelling and lean in over the walk.
        let line = [
            [reach - 0.75, low - 0.12],
            [reach + 0.06, low + 0.75],
            [reach + 0.14, low + 1.45],
            [reach - 0.05, low + 2.4],
            [reach - 0.75, low + 3.35],
        ];
        for pair in line.windows(2) {
            let ([r, h], [q, k]) = (pair[0], pair[1]);
            b.rod(Mat::PAINT, at(i, r, h), at(i, q, k), 0.075, rib, 0.);
        }
    }
    // Round columns in pale tiles, none before the mouth.
    for a in [38., 92., 148., 212., 268., 322.] {
        let u = (reach - 1.75) * js::sin(a * PI / 180.);
        let v = c - (reach - 1.75) * js::cos(a * PI / 180.);
        let foot = (s.ground)(u, v) - 0.3;
        b.rod(Mat::BASE, (s.point)(u, foot, v), (s.point)(u, low, v), 0.52, 0xdcdeda, 0.);
        for h in js::upto(0.9, low, 1.1) {
            b.rod(Mat::STEEL, (s.point)(u, h, v), (s.point)(u, h + 0.02, v), 0.526, 0x9ea29f, 0.);
        }
        // Spots in the soffit.
        b.rod(Mat::LAMP, at(a / 10. + 1.4, 6., low - 0.015), at(a / 10. + 1.4, 6., low + 0.01), 0.11, 0xfff6e4, 0.);
    }
    // Rough concrete wall with the toilets behind it, on the left of the mouth.
    for i in js::range(5., 11.) {
        let r = reach - 1.1;
        let g = js::min((s.ground)(r * js::sin(i / n * 6.283), c - r * js::cos(i / n * 6.283)), 0.) - 0.3;
        b.quad(Mat::CEMENT, at(i, r, g), at(i + 1., r, g), at(i + 1., r, low), at(i, r, low), 0xa5a6a2, 2.);
        b.quad(Mat::CEMENT, at(i, r - 0.3, g), at(i + 1., r - 0.3, g), at(i + 1., r - 0.3, low), at(i, r - 0.3, low), 0x9d9e9b, 2.);
    }
    // Glazed lift through the open middle.
    let u = -3.;
    let v = c - 1.1;
    let top = 9.4;
    (s.block)(Mat::GLASS, u, top / 2. - 0.2, v, 2.1, top + 0.4, 2.1, 0x8fa9a3);
    for x in [-1.05, 1.05] {
        for z in [-1.05, 1.05] {
            (s.block)(Mat::STEEL, u + x, top / 2. - 0.2, v + z, 0.13, top + 0.4, 0.13, 0x4b5553);
        }
    }
    for h in js::through(1.3, top, 1.35) {
        (s.block)(Mat::STEEL, u, h, v, 2.16, 0.08, 2.16, 0x4b5553);
    }
    (s.block)(Mat::BASE, u, top + 0.05, v, 2.4, 0.16, 2.4, 0x6f7a78);
    // The name board of exit-shape.ts hangs below the walk on two rods.
    for x in [-1., 1.] {
        (s.block)(Mat::STEEL, x, 3.85, c - reach + 2.1, 0.03, 0.65, 0.03, 0x53575a);
    }
}
