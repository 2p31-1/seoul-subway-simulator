//! Street entrance parts. Local +Z faces the street. Thresholds and signs
//! remain with the station. Width and depth come from the existing openings.
use super::{Batch, Frame, Lod, Mat, Vector3, ribbon, sheet};
use std::f64::consts::FRAC_PI_2;

const BAY: f64 = 7.36 / 6.;
const FRAME: u32 = 0x777b79;
const LIGHT: u32 = 0xb5b7b2;
const GLASS: u32 = 0xb5d1cb;

fn pane(f: &Frame<'_>, xy0: [f64; 2], xy1: [f64; 2]) {
    let [a, b] = xy0;
    let [c, d] = xy1;
    f.batch.quad(Mat::GLASS, f.at(a, b, 0.), f.at(c, d, 0.), f.at(c, d, -7.36), f.at(a, b, -7.36), GLASS, 1.);
}

/// #42390. A deep metal visor projects beyond both glazed walls. The
/// threshold centre is the origin. Replace the sloped canopy only, from
/// the existing parapet caps upwards. Estimate of the grid and overhang.
pub fn grid_visor(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let edge = 1.5;
    let top = 3.28;
    pane(&f, [-edge, top], [edge, top]);
    for side in [-edge, edge] {
        pane(&f, [side, 1.04], [side, top]);
        f.block(side, top, -3.68, 0.116, 0.14, 7.46, FRAME);
        if near {
            f.block(side, 1.065, -3.68, 0.092, 0.072, 7.46, 0x7e8180);
        }
    }
    // The two narrow longitudinal rails frame the central band.
    for x in [-0.5, 0.5] {
        f.block(x, top, -3.68, 0.055, 0.088, 7.42, 0x949794);
    }
    for i in 0..=6 {
        let z = -(i as f64) * BAY;
        f.block(0., top - 0.021, z, 3.14, 0.102, 0.092, FRAME);
        for side in [-edge, edge] {
            let post = if i == 0 { 0.12 } else { 0.066 };
            f.block(side, 2.125, z, post, 2.21, post, 0x888b87);
        }
        if near && (i == 2 || i == 4) {
            let x = if i == 2 { 0. } else { 0.5 };
            f.block(x, 3.16, z, 0.055, 0.16, 0.052, 0x565a55);
            f.block(x, 3.065, z, 0.13, 0.076, 0.44, 0x73756c);
            f.block(x, 3.023, z, 0.104, 0.016, 0.39, 0xdad9b7);
        }
    }
    f.block(0., 3.355, 0.535, 4.32, 0.17, 1.23, 0x969793);
    if near {
        for x in [-1.296, -0.432, 0.432, 1.296] {
            f.block(x, 3.357, 0.54, 0.016, 0.178, 1.236, 0x555956);
        }
        f.block(0., 3.437, 1.15, 4.33, 0.036, 0.034, 0xb0b1af);
    }
}

fn shoulder(i: usize, count: usize) -> [f64; 2] {
    let angle = i as f64 * FRAC_PI_2 / count as f64;
    [0.61 + 0.89 * angle.cos(), 2.48 + 0.89 * angle.sin()]
}

/// #29321. Looking in, the right wall rolls into the roof, and the
/// fascia extends beyond the leaning outer post. Replace the old canopy
/// from the parapet, with the origin on the centre of the threshold.
/// The unseen rear depth and spacing are fitted to the existing opening.
pub fn rolled_shoulder(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let count = if near { 8 } else { 3 };
    pane(&f, [1.5, 1.04], [1.5, 2.48]);
    for i in 0..count {
        pane(&f, shoulder(i, count), shoulder(i + 1, count));
    }
    pane(&f, [0.61, 3.37], [-1.5, 3.37]);
    for i in 0..=6 {
        let z = -(i as f64) * BAY;
        let rib = if i == 0 { 0.19 } else { 0.124 };
        f.block(-1.5, 2.18, z, 0.146, 2.32, rib + 0.01, 0xb7b6ad);
        f.block(1.5, 1.75, z, rib, 1.46, rib, 0x98978d);
        f.block(-0.445, 3.37, z, 2.11, rib, rib, 0x898981);
        for k in 0..count {
            // Stagger end faces where adjacent straight chords meet.
            let depth = rib + if k % 2 == 0 { 0.012 } else { 0.024 };
            ribbon(&f, shoulder(k, count), shoulder(k + 1, count), z, rib, depth, 0x98968c);
        }
    }
    // Crossed straps between pairs of beams, below the flat glazing.
    for z in [0., -5. * BAY] {
        let back = z - BAY;
        for (a, c, h) in [(z, back, 3.32), (back, z, 3.35)] {
            let end =
                |x, z| [[x, h - 0.016, z - 0.04], [x, h + 0.016, z - 0.04], [x, h + 0.016, z + 0.04], [x, h - 0.016, z + 0.04]];
            let (l, r) = (end(-1.5, a), end(0.60, c));
            for i in 0..4 {
                let j = (i + 1) % 4;
                sheet(&f, [l[i], r[i], r[j], l[j]], 0x94948a);
            }
        }
    }
    f.block(-1.49, 3.34, -3.68, 0.145, 0.19, 7.54, 0x93938c);
    f.block(-0.44, 3.34, -3.68, 0.27, 0.16, 7.54, 0x777669);
    f.block(1.5, 1.094, -3.68, 0.123, 0.145, 7.54, 0xb39671);
    ribbon(&f, [1.43, 1.04], [1.77, 3.42], 0.105, 0.18, 0.185, LIGHT);
    f.block(0.19, 3.51, 0.167, 3.65, 0.232, 0.54, 0xaaa79d);
    if near {
        for i in 1..7 {
            f.block(-1.635 + 3.65 * i as f64 / 7., 3.51, 0.437, 0.012, 0.22, 0.017, 0x737166);
        }
        for j in 1..6 {
            f.block(-0.44, 3.258, -BAY * (j as f64 + 0.5), 0.15, 0.024, 0.39, 0xe5e0ca);
        }
    }
}

fn brow(t: f64) -> f64 {
    0.32 + 2.15 * t * (2. - t)
}

/// #18667. Only the visible left part of a curved canopy, with a warm
/// panelled edge, glazed bays and a pale tie to the wall. The origin is
/// the foot of the wall below its left end. Estimate of the curvature.
/// Use against a wall over the plaza doors. The far right is out of view.
pub fn tied_plaza_brow(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let count = if near { 12 } else { 6 };
    f.block(2.7, 3.46, 0.073, 5.4, 0.18, 0.146, 0x888a7d);
    for i in 0..count {
        let t = i as f64 / count as f64;
        let u = (i + 1) as f64 / count as f64;
        let (x, y) = (5.4 * t, 5.4 * u);
        let (a, c) = (brow(t), brow(u));
        let rim = |height, depth| [[x, height, a - depth], [y, height, c - depth]];
        let [l, r] = rim(3.04, 0.);
        let [s, v] = rim(3.39, 0.);
        let [j, k] = rim(3.49, 0.);
        let [h, g] = rim(3.04, 0.17);
        let [m, n] = rim(3.49, 0.17);
        sheet(&f, [l, r, v, s], if i % 2 == 0 { 0xc9ad90 } else { 0xd2b699 });
        sheet(&f, [s, v, k, j], 0x82877c);
        sheet(&f, [j, k, n, m], 0x9b9f90);
        sheet(&f, [h, g, r, l], 0x938274);
        sheet(&f, [g, h, m, n], 0x9e907d);
        if i == 0 {
            sheet(&f, [h, l, j, m], 0x86877b);
        }
        if i + 1 == count {
            sheet(&f, [r, g, n, k], 0x86877b);
        }
        f.batch.quad(
            Mat::GLASS,
            f.at(x, 3.46, 0.12),
            f.at(x, 3.46, a - 0.15),
            f.at(y, 3.46, c - 0.15),
            f.at(y, 3.46, 0.12),
            0xa7b3a7,
            1.,
        );
    }
    for i in 0..=count {
        let t = i as f64 / count as f64;
        let x = t * 5.4;
        let d = brow(t);
        f.block(x, 3.475, d / 2., 0.049, 0.104, d - 0.04, 0x84897d);
        if near && i != 0 && i != count {
            f.block(x, 3.26, d - 0.008, 0.016, 0.43, 0.055, 0x978c7d);
        }
    }
    // The shorter panes along the wall end at the curved fascia.
    if near {
        for z in [0.32, 0.54, 0.76] {
            let start = 5.4 * (1. - (1. - (z + 0.06 - 0.32) / 2.15_f64).sqrt());
            f.block((5.4 + start) / 2., 3.464, z, 5.4 - start, 0.054, 0.046, 0x96998e);
        }
    }
    // A tie embedded at both ends, inclined back to the wall.
    let at = |t: f64, x: f64, z: f64| [1.8 + 0.68 * t + x, 3.52 + 1.73 * t, brow(1. / 3.) - 0.09 + (0.155 - brow(1. / 3.)) * t + z];
    let ring = |t| [at(t, -0.044, -0.055), at(t, -0.044, 0.055), at(t, 0.044, 0.055), at(t, 0.044, -0.055)];
    let (a, c) = (ring(0.), ring(1.));
    for i in 0..4 {
        let j = (i + 1) % 4;
        sheet(&f, [a[i], a[j], c[j], c[i]], 0xd6d8c8);
    }
    f.block(1.8, 3.532, brow(1. / 3.) - 0.09, 0.21, 0.14, 0.18, 0x999e92);
    f.block(2.48, 5.25, 0.04, 0.22, 0.21, 0.14, 0x969988);
    if near {
        for x in [1.35, 4.5] {
            f.block(x, 3.584, 0.14, 0.074, 0.18, 0.08, 0x66695d);
            f.block(x, 3.692, 0.14, 0.214, 0.14, 0.17, 0x999c90);
        }
    }
}

const HALF: f64 = 1.58;
const RISE: f64 = 0.155;
const TOP: f64 = 2. * RISE;
const TREAD: f64 = 0.32;
const KERB: f64 = 0.18;
const HEAD: f64 = 1.10;
const BASE: f64 = -0.04;

#[derive(Clone, Copy)]
struct Approach {
    right: bool,
    ramp: f64,
    run: f64,
    edging: f64,
    stone: u32,
}

const GABLE: Approach = Approach { right: true, ramp: 1.19, run: 2.18, edging: 0., stone: 0xb1afa5 };
const LEFT: Approach = Approach { right: false, ramp: 1.25, run: 2.61, edging: 0.066, stone: 0xaaa9a6 };
const BROAD: Approach = Approach { right: true, ramp: 2.14, run: 2.36, edging: 0.095, stone: 0xc1bfb5 };

fn landing(f: &Frame<'_>, detail: Approach, lod: Lod) {
    // Work from the outside of the stairs towards the outer edge of the ramp.
    let Approach { right, ramp, run, edging, stone } = detail;
    let side = if right { 1. } else { -1. };
    let split = HALF - ramp;
    let near = lod == Lod::Near;
    let end = HEAD + run;
    let foot = HEAD + TREAD;
    let step_width = split + HALF;
    let step_x = side * (split - HALF) * 0.5;
    let slope = |z: f64| TOP * (end - z) / run;
    let profile = |x: f64, z0: f64, z1: f64, bottom: f64, h0: f64, h1: f64, color: u32| {
        sheet(f, [[side * x, bottom, z0], [side * x, h0, z0], [side * x, h1, z1], [side * x, bottom, z1]], color);
    };
    // Stone upper landing and a single tread between two risers.
    f.floor(0., TOP, HEAD / 2., 2. * HALF, HEAD, stone);
    f.floor(step_x, RISE, HEAD + TREAD / 2., step_width, TREAD, 0x9c9b96);
    f.face(step_x, 1.5 * RISE, HEAD, step_width, RISE, 0x84837e);
    f.face(step_x, (RISE + BASE) / 2., foot, step_width, RISE - BASE, 0x767570);
    for x in [-HALF, HALF] {
        profile(x, 0., HEAD, BASE, TOP, TOP, 0x84847e);
    }
    profile(-HALF, HEAD, foot, BASE, RISE, RISE, 0x82817b);
    profile(split, HEAD, foot, RISE, TOP, slope(foot), 0x9e9d96);
    profile(split, foot, end, BASE, slope(foot), 0., 0x91918b);
    profile(HALF, HEAD, end, BASE, TOP, 0., 0x8b8b86);
    f.face(side * (split + HALF) * 0.5, BASE / 2., end, ramp, -BASE, 0x888882);
    // Continuous sloping faces with stone courses. The outside toe meets
    // pavement height exactly. A raised kerb is used only where visible.
    let strip = |a: f64, b: f64, z0: f64, z1: f64, color: u32| {
        let at = |x: f64, z: f64| [side * x, slope(z), z];
        sheet(f, [at(a, z0), at(a, z1), at(b, z1), at(b, z0)], color);
    };
    let rows = if near { 4 } else { 1 };
    for i in 0..rows {
        let z = |j| HEAD + run * f64::from(j) / f64::from(rows);
        let shade = if i % 2 == 0 { stone } else { stone - 0x040404 };
        strip(split, HALF, z(i), z(i + 1), shade);
    }
    if edging > 0. {
        let w = KERB;
        // The kerb rises above the ramp towards the pavement, not at
        // the entrance. Leave only a small lip by the level landing.
        let lip = 0.008;
        for x in [split + w, split] {
            let point = |z, v| [side * x, slope(z) + v, z];
            sheet(f, [point(HEAD, 0.), point(HEAD, lip), point(end, edging), point(end, 0.)], 0x8d8d89);
        }
        let l = side * split;
        let r = side * (split + w);
        sheet(f, [[l, TOP + lip, HEAD], [r, TOP + lip, HEAD], [r, edging, end], [l, edging, end]], 0xbab9b2);
        for (z, h) in [(HEAD, lip), (end, edging)] {
            f.face(side * (split + w / 2.), slope(z) + h / 2., z, w, h, 0x999993);
        }
    }
    if near {
        // Narrow joints in the front risers and across the tread.
        let cuts = if step_width > 1.5 && right { 3 } else { 2 };
        for k in 1..cuts {
            let x = side * (step_width * f64::from(k) / f64::from(cuts) - HALF);
            f.block(x, RISE * 1.5, HEAD, 0.009, RISE - 0.008, 0.008, 0x625f58);
            f.block(x, RISE, HEAD + TREAD / 2., 0.009, 0.006, TREAD - 0.006, 0x726f68);
            f.block(x, RISE / 2., foot, 0.009, RISE - 0.008, 0.008, 0x625f58);
        }
    }
}

/// #42393. Right-hand pale slope under the gable, two shallow steps
/// on the left. Estimate of the split. Replace the approach only, with
/// p on the lower pavement under the back of the landing. Keep the gable.
pub fn gable_apron(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    landing(&Frame::new(b, p, yaw), GABLE, lod);
}

/// #20717. Left ramp with granite edging, two steps on the right.
/// Replace the two front risers and landing at pavement height below
/// the threshold. Keep the existing tactile band above the landing.
/// Ramp length and edging height are estimates.
pub fn granite_left_ramp(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    landing(&Frame::new(b, p, yaw), LEFT, lod);
}

/// #20757. Broad light ramp and long edging to the right of a narrow
/// flight. #20771 shows a different entrance. Origin as for gable_apron.
/// Fit only where the entire estimated run is clear of the street.
/// Retain the two tactile bands and the existing parapet.
pub fn wide_right_ramp(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    landing(&Frame::new(b, p, yaw), BROAD, lod);
}

#[cfg(test)]
pub(super) const SAMPLES: &[super::Sample] = &[
    ("grid_visor", grid_visor),
    ("gable_apron", gable_apron),
    ("rolled_shoulder", rolled_shoulder),
    ("granite_left_ramp", granite_left_ramp),
    ("tied_plaza_brow", tied_plaza_brow),
    ("wide_right_ramp", wide_right_ramp),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_curve_meets_the_upright_and_roof_at_both_distances() {
        for n in [3, 8] {
            assert_eq!(shoulder(0, n), [1.5, 2.48]);
            let [x, y] = shoulder(n, n);
            assert!((x - 0.61).abs() < 1e-9 && (y - 3.37).abs() < 1e-9);
            for i in 0..n {
                let [x, y] = shoulder(i, n);
                let [u, v] = shoulder(i + 1, n);
                assert!(x > u && y < v);
            }
        }
    }

    #[test]
    fn the_approaches_have_separate_treads_and_ramps() {
        for (a, right) in [(GABLE, true), (LEFT, false), (BROAD, true)] {
            assert_eq!(a.right, right);
            assert!(2. * HALF - a.ramp > 0.95);
            let clear = a.ramp - if a.edging > 0. { KERB } else { 0. };
            assert!(clear > 1.);
            assert!(TOP * (1. - TREAD / a.run) > RISE);
        }
    }
}
