//! Loose fittings. Neither function selects a station, a side or a free opening.
use super::{Batch, Frame, Lod, Mat, Vector3, sheet};

/// Photos 126 and 417. A single inset timber seat, a thin metal return on
/// all four edges and two dark end plates. The opening runs down to the floor.
/// Estimated 1.80 × 0.52 m. Anchor on the floor at centre, +Z towards the
/// passenger. Reserve the whole footprint against a wall on a clear bay,
/// replacing any plinth seat there. Leave the cabinet and its approach clear.
pub fn inset_timber_seat(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let (end, inner, front, wood) = (0.90, 0.868, 0.26, 0.236);
    let (top, under) = (0.445, 0.386);
    let (black, rim) = (0x28292a, 0x525252);
    // Join the skin of the folded shell at its edges. There is no stretcher
    // across the opening or opaque slab behind it.
    for s in [-1., 1.] {
        let (x, i, z) = (s * end, s * inner, s * front);
        sheet(&f, [[x, 0., z], [x, 0., -z], [x, top, -z], [x, top, z]], black);
        sheet(&f, [[i, 0., -z], [i, 0., z], [i, under, z], [i, under, -z]], 0x1d1d20);
        f.floor((i + x) / 2., 0., 0., end - inner, 2. * front, black);
        f.floor((i + x) / 2., top, 0., end - inner, 2. * front, rim);
        f.floor(0., top, s * (front + wood) / 2., 2. * inner, front - wood, rim);
        for side in [-1., 1.] {
            f.face(side * (inner + end) / 2., under / 2., z, end - inner, under, 0x343538);
        }
        let bevel = if lod == Lod::Near { 0.008 } else { 0. };
        f.face(0., (top + under - bevel) / 2., z, 2. * end, top - under - bevel, black);
        if bevel > 0. {
            f.face(0., top - bevel / 2., z, 2. * end, bevel, 0x858483);
        }
    }
    f.floor(0., under, 0., 2. * inner, 2. * front, 0x332925);
    if lod == Lod::Near {
        // The staggered changes in grain stay flush within one continuous seat.
        let shades = [0x9e5832, 0xa45d32, 0x9a522d, 0xa15b35, 0x9c542f];
        let depth = wood * 2. / 6.;
        for row in 0..6 {
            let z = -wood + (row as f64 + 0.5) * depth;
            let mut x = -inner;
            for (col, part) in [0.31, 0.85, 1.36, 2. * inner].into_iter().enumerate() {
                let to = if col == 3 { inner } else { part - inner + (row % 2) as f64 * 0.22 };
                f.floor((x + to) / 2., top, z, to - x, depth, shades[(row * 3 + col) % shades.len()]);
                x = to;
            }
        }
    } else {
        f.floor(0., top, 0., 2. * inner, 2. * wood, 0x9f5831);
    }
}

const HALF: f64 = 1.01;
const EDGE: f64 = 1.09;
const RISE: f64 = 0.16;
const RUN: f64 = 0.30;
const LANDING: f64 = 1.20;
const LOWER: usize = 10;
const UPPER: usize = 9;
const RAIL: f64 = 1.05;
const CURB: f64 = 0.22;
const PATH: [[f64; 2]; 4] = [
    [0., 0.],
    [LOWER as f64 * RUN, LOWER as f64 * RISE],
    [LOWER as f64 * RUN + LANDING, LOWER as f64 * RISE],
    [(LOWER + UPPER) as f64 * RUN + LANDING, (LOWER + UPPER) as f64 * RISE],
];

/// A single rail with mitred changes of pitch. Each section is convex and
/// shared by adjoining runs. Only the two exposed ends have caps.
fn rail(f: &Frame<'_>, x: f64, section: &[[f64; 2]], colors: &[u32]) {
    let point = |[d, h]: [f64; 2], i: usize| {
        let [dx, dy] = section[i % section.len()];
        [x + dx, h + dy, -d]
    };
    for pair in PATH.windows(2) {
        for (i, &color) in colors.iter().enumerate() {
            let (a, b) = (pair[0], pair[1]);
            sheet(f, [point(a, i), point(b, i), point(b, i + 1), point(a, i + 1)], color);
        }
    }
    for i in (1..section.len() - 2).step_by(2) {
        let (a, b) = (PATH[0], PATH[3]);
        sheet(f, [point(a, 0), point(a, i), point(a, i + 1), point(a, i + 2)], 0x555a59);
        sheet(f, [point(b, 0), point(b, i + 2), point(b, i + 1), point(b, i)], 0x555a59);
    }
}

fn balustrade(f: &Frame<'_>, s: f64, lod: Lod) {
    let x = s * RAIL;
    let bright = 0xc6cccb;
    let dark = 0x565d61;
    if lod == Lod::Near {
        let section = [
            [-0.022, 0.884],
            [0.022, 0.884],
            [0.034, 0.901],
            [0.034, 0.932],
            [0.020, 0.948],
            [-0.020, 0.948],
            [-0.034, 0.932],
            [-0.034, 0.901],
        ];
        rail(f, x, &section, &[dark, 0x777977, dark, bright, 0x989fa1, bright, dark, 0x777977]);
    } else {
        let section = [[-0.032, 0.884], [0.032, 0.884], [0.032, 0.948], [-0.032, 0.948]];
        rail(f, x, &section, &[dark, 0x727a79, bright, 0x727a79]);
    }
    for pair in PATH.windows(2) {
        let ([a, low], [b, high]) = (pair[0], pair[1]);
        let point = |d: f64, y: f64| f.at(x, y, -d);
        let [p, q, r, t] = [point(a, low + CURB), point(b, high + CURB), point(b, high + 0.884), point(a, low + 0.884)];
        let [i, j, k, l] = if s > 0. { [p, q, r, t] } else { [t, r, q, p] };
        f.batch.quad(Mat::GLASS, i, j, k, l, 0x82a6a4, 1.);
    }
    let post = |d: f64, y: f64| {
        f.block(x, y + 0.55, -d, 0.042, 0.70, 0.042, 0x92999a);
        if lod == Lod::Near {
            f.block(x, y + 0.253, -d, 0.064, 0.094, 0.064, dark);
            f.block(x, y + 0.854, -d, 0.054, 0.046, 0.058, bright);
        }
    };
    for (i, [d, h]) in PATH.into_iter().enumerate() {
        let inset = match i {
            0 => 0.034,
            3 => -0.034,
            _ => 0.,
        };
        post(d + inset, h + inset * RISE / RUN);
    }
    for i in [0, 2] {
        let ([d, h], [e, k]) = (PATH[i], PATH[i + 1]);
        post((d + e) / 2., (h + k) / 2.);
    }
}

/// Photos 6547 and 6548, viewed from below. Open straight stone stairs,
/// glazing and steel rails to either side, with a level break in the rails.
/// The visible section only. Counts, landing, rise and width are estimates.
/// Origin at the foot on the centreline, climb towards -Z. Requires an
/// independently verified stair opening and both floor levels. No header,
/// signs, walls or moving parts. Do not put this over an escalator.
pub fn glass_sided_flights(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let (stone, side, trim) = (0xb2b0ad, 0xd2d0ca, 0x68686a);
    let cheek = |x: f64, mut points: [[f64; 3]; 4], color| {
        if x < 0. {
            points.reverse();
        }
        sheet(&f, points, color);
    };
    for (part, pair) in PATH.windows(2).enumerate() {
        let ([a, low], [b, high]) = (pair[0], pair[1]);
        let (u, v) = ((low - 0.20).max(0.), high - 0.20);
        sheet(&f, [[-EDGE, u, -a], [-EDGE, v, -b], [EDGE, v, -b], [EDGE, u, -a]], trim);
        for s in [-1., 1.] {
            let (x, y) = (s * EDGE, s * HALF);
            let (l, h) = (low + CURB, high + CURB);
            cheek(x, [[x, u, -a], [x, v, -b], [x, h, -b], [x, l, -a]], side);
            cheek(x, [[y, l, -a], [x, l, -a], [x, h, -b], [y, h, -b]], trim);
        }
        let n = [LOWER, 1, UPPER][part];
        let (run, rise) = ((b - a) / n as f64, (high - low) / n as f64);
        for j in 0..n {
            let start = a + run * j as f64;
            let end = start + run;
            let top = low + rise * (j + 1) as f64;
            if rise > 0. {
                f.face(0., top - rise / 2., -start, HALF * 2., rise, 0x858587);
            }
            let lip = if lod == Lod::Near && rise > 0. { 0.032 } else { 0. };
            if lip > 0. {
                f.floor(0., top, -start - lip / 2., HALF * 2., lip, 0x737272);
            }
            f.floor(0., top, -(start + end + lip) / 2., HALF * 2., run - lip, stone);
            for x in [-HALF, HALF] {
                cheek(x, [[x, top, -start], [x, top + CURB - rise, -start], [x, top + CURB, -end], [x, top, -end]], side);
            }
        }
    }
    let [end, top] = PATH[3];
    f.face(0., top - 0.10, -end, 2. * EDGE, 0.20, trim);
    for s in [-1., 1.] {
        let x = s * (EDGE + HALF) / 2.;
        f.face(x, CURB / 2., 0., EDGE - HALF, CURB, side);
        f.face(x, top + CURB / 2., -end, EDGE - HALF, CURB, side);
        balustrade(&f, s, lod);
    }
}

#[cfg(test)]
pub(super) const SAMPLES: &[super::Sample] =
    &[("inset_timber_seat", inset_timber_seat), ("glass_sided_flights", glass_sided_flights)];

#[test]
fn stair_break_is_level_and_rails_clear_the_treads() {
    let [foot, start, finish, head] = PATH;
    assert_eq!(foot, [0., 0.]);
    assert_eq!(start[1], finish[1]);
    assert!((finish[0] - start[0] - LANDING).abs() < 1e-9);
    for ([d, h], [end, top], count) in [(foot, start, LOWER), (finish, head, UPPER)] {
        let run = (end - d) / count as f64;
        let step = (top - h) / count as f64;
        assert!((step - RISE).abs() < 1e-9 && (run - RUN).abs() < 1e-9);
        assert!(step < CURB);
    }
    let rail = RAIL - 0.034..=RAIL + 0.034;
    assert!(*rail.start() > HALF && *rail.end() < EDGE);
}
