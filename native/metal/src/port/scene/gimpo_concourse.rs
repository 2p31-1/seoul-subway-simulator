//! The hall on B2 of Gimpo Airport, the edge of B1 that looks down into it, and
//! the ramp from its north side to the other platform of Line 5.
//!
//! Walls, columns, openings, stairs and gates are read off plan A-101, the
//! heights off section A-111: 7.4 m from B2 to B1, 4.3 m from there to the
//! ceiling. The cross on the plan is open to B1, as photographs 24834 and 43634
//! show. The finish follows those two. Under B1 the ceiling is at 4.2 m, by
//! 24834. The lifts, ticket machines and what is on B1 are estimates.
//!
//! B1 goes on in every direction. Here only the passage of gimpo_mall.rs goes on
//! behind the gates, to one stair up to the street: the ways to the Gimpo
//! Goldline and the Seohae Line are not modelled. The escalators and the stair down to the unused platform of B3
//! are covered.
use super::geometry::*;
use super::gimpo_banks::{BANKS, HALF_WELL, LANES, LEVEL, Place, UP, between, escalators};
use super::gimpo_ceiling::outlets;
use super::gimpo_fittings::ramp as ramp_lining;
use super::gimpo_hall::{Board, bare, end_wall, gate_row, hang, hang_sized};
use super::gimpo_mall;
use super::gimpo_transfer::gimpo_layout;
use super::gimpo_walls::lined;
use super::gimpo_ways::{EAST_SIDE, RISE, SOFFIT, STONE, TOP, Way, line_five, stair};
use super::platform_finish::{PAVING, PAVING_PITCH};
use super::signs::Signs;
use crate::course::{Course, Platform};
use crate::geom::{Vector3, v3};
use crate::js;
use crate::lines::smoothstep;
use crate::material::Mat;

/// From wall to wall, along and across.
const HALL: [f64; 2] = [-74.6, 43.9];
const SIDES: [f64; 2] = [-11.85, 21.6];
/// Floor of B1 over B3, and the ceiling over both.
const B1: f64 = UP + 7.4;
const ROOF: f64 = B1 + 4.3;
const UNDER: f64 = UP + 4.2;
/// West of here B1 covers the hall, but for a gallery on the north side.
const OPEN: f64 = -44.4;
const GALLERY: [f64; 2] = [-21.7, -2.2];
/// The gallery goes on as a ledge.
const LEDGE: f64 = -9.7;
/// B1 between the heads of the two stairs, and the stairs.
const TONGUE: [f64; 2] = [3.15, 17.9];
const STAIRS: [[f64; 2]; 2] = [[3.15, 5.4], [15.65, 17.9]];
const FOOT: f64 = -25.6;
const START: f64 = -26.5;
/// Where the hall of B1 ends and the passage to the street begins.
const B1_END: f64 = -66.;
/// Housings of the gates on B2 and on B1, across. The last lane is the wide one.
const LOWER: [f64; 5] = [15.85, 16.77, 17.69, 18.61, 19.97];
const UPPER: [f64; 8] = [7.1, 8.02, 8.94, 9.86, 10.78, 11.7, 12.62, 13.98];
const ROWS: [f64; 3] = [-5.75, 6.04, 15.06];
const PALE: u32 = 0xb9b7b0;
const DARK: u32 = 0x62625f;
const SILVER: u32 = 0x9ea2a5;

/// 1 for an eye between the floor of B2 and the ceiling.
pub fn over_the_platforms(east: f64, up: f64) -> f64 {
    if up > ROOF + 0.5 {
        return 0.;
    }
    // The way down to B3 is a shaft: the light changes on its steps. The ramp belongs to the hall.
    smoothstep(UP - 1., UP + 1., up) * smoothstep(-120., -119., east) * (1. - smoothstep(HALL[1], HALL[1] + 1., east))
}

fn treads() -> Vec<f64> {
    // 45 risers of 16.4 cm with one landing.
    let mut out = vec![0.3; 44];
    out[21] = 1.2;
    out
}
fn head() -> f64 {
    FOOT - treads().iter().sum::<f64>()
}

pub fn concourse(p: &Place, labels: &Signs) {
    let w = Way(p);
    floors(&w);
    walls(&w, labels);
    slab(&w);
    ceiling(&w);
    columns(&w);
    up_to_b1(&w);
    lifts(&w);
    free_area(&w);
    boards(&w);
    ramp(&w);
    super::gimpo_walls::concourse(&w, SIDES, &ramp_at, RAMP);
    line_five(&w, &EAST_SIDE);
}

/// Where the exits to the street are: at the end of the passage on B1, before the
/// stair that stands for all of them.
/// Returns the place before the gates and the one to stand at, with its distance along the track.
pub fn way_out(c: &Course, st: &Platform) -> Option<([Vector3; 2], f64)> {
    if st.layout.as_deref() != Some("stacked") || !matches!(&*st.stop.code, "902" | "A05") {
        return None;
    }
    let own = gimpo_layout(st, c.dir);
    let up = c.line.train.floor - 0.026 + B1 + if own.upper { 0. } else { LEVEL };
    let d = |east: f64| st.d + east * own.ahead;
    let at = |east: f64| {
        let p = c.place(d(east), own.x(gimpo_mall::MID) * c.layout_sign(d(east)), up);
        v3(p.x, p.y, p.z)
    };
    Some(([at(gimpo_mall::END + 10.), at(gimpo_mall::END + 4.)], d(gimpo_mall::END + 4.)))
}
/// Whether someone at `x`, `z` walks up the stair at the end or against the shutters beside it. `wish` is where they are heading.
pub fn at_the_shutters([inner, stand]: [Vector3; 2], [x, feet, z]: [f64; 3], wish: (f64, f64)) -> bool {
    let (dx, dz) = (stand.x - inner.x, stand.z - inner.z);
    let run = js::hypot(&[dx, dz]);
    let (u, v) = (dx / run, dz / run);
    let on = (x - stand.x) * u + (z - stand.z) * v;
    let off = (x - stand.x) * v - (z - stand.z) * u;
    on > 3. && on < 6. && off.abs() < SIDES[1] - SIDES[0] && (feet - stand.y).abs() < 1. && wish.0 * u + wish.1 * v > 0.5
}

/// Pale granite with a dark band across it at every other row of columns.
fn paved(w: &Way, run: [f64; 2], u: [f64; 2], y: f64) {
    let bands: Vec<_> = js::range(-5., 3.).map(|k| [k * 15. - 0.6, k * 15. + 0.6]).collect();
    let lay = |part: [f64; 2], color: u32| w.0.strip(PAVING, part, u[0], u[1], w.0.floor + y, color, PAVING_PITCH);
    let within: Vec<_> = bands.iter().map(|b| [js::max(b[0], run[0]), js::min(b[1], run[1])]).filter(|b| b[1] - b[0] > 0.01).collect();
    for part in between(run[0], run[1], &within) {
        lay(part, PALE);
    }
    for band in within {
        lay(band, DARK);
    }
}

fn floors(w: &Way) {
    let p = w.0;
    let (inner, outer) = (p.mid - HALF_WELL, p.mid + HALF_WELL);
    paved(w, HALL, [SIDES[0], inner], UP);
    paved(w, HALL, [outer, SIDES[1]], UP);
    let holes: Vec<_> = BANKS.iter().filter_map(|b| b.hatch()).collect();
    for part in between(HALL[0], HALL[1], &holes) {
        paved(w, part, [inner, outer], UP);
    }
    // Raised strips for the blind along the north aisle and before the steps.
    let line = |run: [f64; 2], u: [f64; 2]| p.strip(Mat::RIBS, run, u[0], u[1], p.floor + UP + 0.008, 0xe3b93a, 0.3);
    line([-72., 42.], [1.05, 1.35]);
    for [head, _] in holes {
        line([head - 3.6, head - 3.], [p.mid - 3.2, p.mid + 3.2]);
        line([head - 3.45, head - 3.15], [1.35, p.mid - 3.2]);
    }
    line([START + 2.9, START + 3.5], [TONGUE[0], TONGUE[1]]);
    // Covers over the ways to the platform where no train stops.
    for run in [[-43.6, -30.7], [16., 29.3]] {
        let u = w.from_mid(-5.7);
        p.block(Mat::STEEL, run, u, 3.8, [UP - 0.05, UP + 0.03], 0x7e8386);
        let (a, z) = (run[0] - 0.1, run[1] + 0.1);
        w.fence(&[[a, -7.7], [z, -7.7], [z, -3.7], [a, -3.7], [a, -7.7]], UP);
    }
}

fn walls(w: &Way, labels: &Signs) {
    let p = w.0;
    let tall = [UP, ROOF];
    // Large plates to the ceiling on the south, under B1 on the north and in the west.
    lined(w, HALL, SIDES[0], 1., [UP, UNDER]);
    w.wall(HALL, SIDES[0], -1., [UNDER, ROOF]);
    lined(w, [HALL[0], OPEN], SIDES[1], -1., [UP, UNDER]);
    w.wall([HALL[0], OPEN], SIDES[1], 1., [UNDER, ROOF]);
    lined(w, [OPEN, HALL[1]], SIDES[1], -1., tall);
    // East end, with the two pairs of doors of the plan.
    w.cross([HALL[1], HALL[1] + 0.2], SIDES, tall);
    for u in [4., 13.2] {
        p.block(Mat::PAINT, [HALL[1] - 0.04, HALL[1]], w.from_mid(u), 2.9, [UP + 0.02, UP + 2.3], 0x8f9495);
        for o in [-0.7, 0.7] {
            p.block(Mat::PAINT, [HALL[1] - 0.07, HALL[1] - 0.03], w.from_mid(u + o), 1.36, [UP + 0.02, UP + 2.22], 0xd6d8d6);
        }
    }
    // Lit advertisements on the south wall.
    if !labels.ads.is_empty() {
        for (i, east) in js::upto(-26.2, HALL[1] - 3., 7.5).enumerate() {
            let (d, x) = (p.at(east), (p.x)(SIDES[1] - 0.09));
            let inward = js::sign((p.x)(0.) - (p.x)(1.));
            p.block(Mat::STEEL, [east - 1.05, east + 1.05], w.from_mid(SIDES[1] - 0.04), 0.08, [UP + 0.75, UP + 2.85], 0x55595c);
            p.b.face(labels.ads[i % labels.ads.len()], d, x, p.floor + UP + 1.8, 1.95, 1.95, inward * HALF, WHITE, 0.);
        }
    }
    // West end: the rooms behind the free area, and north of them the ramp.
    let low = [UP, UNDER];
    w.cross([HALL[0] - 0.2, HALL[0]], [-5.93, 3.1], low);
    w.cross([HALL[0] - 0.2, HALL[0]], [-13.2, SIDES[0]], low);
    w.wall([HALL[0], -71.6], 3.1, 1., low);
    w.cross([-71.8, -71.6], [3.1, SIDES[1]], low);
    // Ticket machines: photograph 27561.
    for i in 0..5 {
        let u = w.from_mid(7. + f64::from(i) * 0.95);
        p.block(Mat::GRANITE, [-71.6, -70.9], u, 0.95, [UP, UP + 0.72], 0x9b9c98);
        p.block(Mat::PAINT, [-71.6, -71.15], u, 0.82, [UP + 0.72, UP + 1.75], 0xaeb3b6);
        p.block(Mat::STRIP, [-71.15, -71.135], u, 0.42, [UP + 1.2, UP + 1.52], 0x3f79b5);
        p.block(Mat::RUBBER, [-71.15, -71.13], u, 0.5, [UP + 0.86, UP + 1.06], 0x1c1f22);
        p.block(Mat::STRIP, [-71.5, -71.3], u, 0.9, [UP + 1.85, UP + 2.05], 0x2c6fc0);
    }
}

/// B1 and what is seen of it from below.
fn slab(w: &Way) {
    let p = w.0;
    let b = p.b;
    let soffit = |run: [f64; 2], u: [f64; 2]| w.ceiling(run, u, UNDER);
    let fascia = |run: [f64; 2], u: [f64; 2]| p.block(Mat::BASE, run, w.from_mid((u[0] + u[1]) / 2.), u[1] - u[0], [UNDER, B1], 0xe0e2e1);
    paved(w, [B1_END, OPEN], SIDES, B1);
    paved(w, [OPEN, GALLERY[0]], [SIDES[0], GALLERY[1]], B1);
    paved(w, [GALLERY[0], HALL[1]], [SIDES[0], LEDGE], B1);
    paved(w, [OPEN, head()], TONGUE, B1);
    soffit([HALL[0], OPEN], SIDES);
    soffit([OPEN, head()], TONGUE);
    soffit([GALLERY[0], HALL[1]], [SIDES[0], LEDGE]);
    // The edge of the gallery curves down to its underside.
    let edge = GALLERY[1];
    soffit([OPEN, GALLERY[0]], [SIDES[0], edge - 2.2]);
    let [a, z] = p.span([OPEN, GALLERY[0]]);
    let curve = [(-2.2, 0.), (-1.5, 0.08), (-0.9, 0.36), (-0.4, 0.86), (-0.1, 1.5), (0., 2.2), (0., B1 - UNDER)];
    b.sweep(Mat::LIGHT, a, z, &curve.map(|(o, y)| P((p.x)(edge + o), p.floor + UNDER + y)), 0xb9bcba, 1.8, 1.8);
    p.block(Mat::STEEL, [OPEN, GALLERY[0]], w.from_mid(edge + 0.02), 0.06, [B1 - 0.42, B1 - 0.36], 0x8f9497);
    fascia([GALLERY[0] - 0.02, GALLERY[0] + 0.12], [SIDES[0], edge - 0.9]);
    // Its rounded edge is closed at that end too.
    for pair in curve[2..].windows(2) {
        let at = |(o, y): (f64, f64)| w.point([GALLERY[0] + 0.12, edge + o], UNDER + y);
        let over = |(o, _): (f64, f64)| w.point([GALLERY[0] + 0.12, edge + o], B1);
        b.quad(Mat::BASE, at(pair[0]), at(pair[1]), over(pair[1]), over(pair[0]), 0xe0e2e1, 1.);
    }
    fascia([GALLERY[0], HALL[1]], [LEDGE - 0.1, LEDGE]);
    for u in [[edge, TONGUE[0]], [TONGUE[1], SIDES[1]]] {
        // From the inner end of the curve, which leaves a gap under it.
        fascia([OPEN, OPEN + 0.1], [if u[0] == edge { edge - 2.2 } else { u[0] }, u[1]]);
        w.fence(&[[OPEN, u[0]], [OPEN, u[1]]], B1);
    }
    for (u, s) in [(TONGUE[0], 1.), (TONGUE[1], -1.)] {
        fascia([OPEN, head()], [js::min(u, u + s * 0.1), js::max(u, u + s * 0.1)]);
        w.fence(&[[OPEN, u], [head(), u]], B1);
    }
    p.block(Mat::BASE, [head(), head() + 0.1], 0., TONGUE[1] - TONGUE[0], [UNDER, B1 - 0.75], 0xe0e2e1);
    // Between the stairs and the escalators.
    let machine = LANES[3] + 0.7;
    for [from, to] in [[STAIRS[0][1], p.mid - machine], [p.mid + machine, STAIRS[1][0]]] {
        p.block(Mat::BASE, [head(), head() + 0.1], w.from_mid((from + to) / 2.), to - from, [B1 - 0.75, B1], 0xe0e2e1);
        w.fence(&[[head(), from], [head(), to]], B1);
    }
    w.fence(&[[OPEN, edge], [GALLERY[0], edge], [GALLERY[0], LEDGE], [HALL[1], LEDGE]], B1);
    // Lamps in the low part of the ceiling.
    w.lamps([HALL[0], OPEN], &[-9., -3., 0.5, 10.6, 18.2], UNDER);
    w.lamps([OPEN, GALLERY[0]], &[-9.6, -7.6], UNDER);
    outlets(p, [HALL[0], OPEN], &[-7.9, 2.6, 16.8], UNDER);
}

/// White panels, in troughs between dropped beams over the rows of columns. The
/// lamps run along the edges of the troughs.
fn ceiling(w: &Way) {
    let p = w.0;
    let run = [B1_END, HALL[1]];
    let [a, z] = p.span(run);
    let y = p.floor + ROOF;
    let mut from = SIDES[0];
    for row in ROWS {
        let [near, far] = [row - 1.5, row + 1.5];
        w.ceiling(run, [from, near], ROOF);
        let line = [(near, 0.), (near + 0.25, -0.45), (near + 0.7, -0.7), (far - 0.7, -0.7), (far - 0.25, -0.45), (far, 0.)];
        p.b.sweep(Mat::LIGHT, a, z, &line.map(|(u, h)| P((p.x)(u), y + h)), 0xc9cbc8, 1.8, 1.8);
        for (u, o) in [(near, -0.12), (far, 0.12)] {
            p.block(Mat::STRIP, run, w.from_mid(u + o), 0.16, [ROOF - 0.05, ROOF - 0.02], 0xfffbec);
        }
        // Small lamps in the middle of the trough.
        for east in js::upto(run[0] + 2., run[1] - 1., 3.75) {
            p.block(Mat::STRIP, [east - 0.13, east + 0.13], w.from_mid((from + near) / 2.), 0.26, [ROOF - 0.03, ROOF - 0.01], 0xfdfdf8);
            p.block(Mat::RUBBER, [east + 1.7, east + 2.], w.from_mid((from + near) / 2. + 1.1), 0.3, [ROOF - 0.02, ROOF - 0.01], 0x4a4d4e);
        }
        from = far;
    }
    w.ceiling(run, [from, SIDES[1]], ROOF);
    for east in js::upto(run[0] + 2., run[1] - 1., 3.75) {
        p.block(Mat::STRIP, [east - 0.13, east + 0.13], w.from_mid((from + SIDES[1]) / 2.), 0.26, [ROOF - 0.03, ROOF - 0.01], 0xfdfdf8);
    }
}

/// Silver columns through both floors, a metre across and longer along the hall.
fn columns(w: &Way) {
    let p = w.0;
    let (r, l) = (0.5, 0.335);
    for east in js::range(-9., 6.).map(|k| k * 7.5) {
        for u in ROWS {
            let across = w.from_mid(u);
            let piece = |key: Mat, more: f64, [low, high]: [f64; 2], color: u32| {
                p.block(key, [east - l, east + l], across, 2. * (r + more), [low, high], color);
                for o in [-l, l] {
                    p.b.pole(key, p.at(east + o), (p.x)(u), p.floor + (low + high) / 2., r + more, high - low, color);
                }
            };
            // Nothing is drawn of B1 behind its end.
            let top = if east < B1_END { UNDER } else { ROOF - 0.7 };
            piece(Mat::PAINT, 0., [UP, top], SILVER);
            piece(Mat::RUBBER, 0.012, [UP, UP + 0.2], 0x2e3134);
            for k in 1..5 {
                let y = UP + f64::from(k) * 2.4;
                if y < top {
                    piece(Mat::STEEL, 0.004, [y, y + 0.014], 0x74787b);
                }
            }
            if east > B1_END && (east < OPEN || u < 0. && east < GALLERY[0]) {
                piece(Mat::RUBBER, 0.012, [B1, B1 + 0.2], 0x2e3134);
            }
        }
    }
    // Upright lamps beside the foot of the stairs: photograph 43634.
    for u in [ROWS[1], ROWS[2]] {
        let face = -22.5 - l - r;
        p.block(Mat::STEEL, [face - 0.05, face + 0.02], w.from_mid(u), 0.2, [UP + 2.1, UP + 4.8], 0x8c9194);
        p.block(Mat::STRIP, [face - 0.06, face - 0.05], w.from_mid(u), 0.14, [UP + 2.15, UP + 4.75], 0xfcfdf8);
    }
}

/// Four escalators and a stair on either side of them.
fn up_to_b1(w: &Way) {
    let p = w.0;
    escalators(p, START, UP, &LANES, [2.4, 2.4], B1 - UP);
    for side in STAIRS {
        stair(w, FOOT, side, UP, B1 - UP, &treads());
    }
    // Posts that keep carts off the steps: photographs 227 and 43634.
    for o in [-3.6, -1.8, 0., 1.8, 3.6] {
        p.block(Mat::STEEL, [START + 2.75, START + 2.87], o, 0.12, [UP, UP + 0.95], 0xd2d5d6);
        p.block(Mat::RED, [START + 2.74, START + 2.88], o, 0.13, [UP + 0.8, UP + 0.86], 0xc4262b);
    }
}

fn lifts(w: &Way) {
    let p = w.0;
    for (floor, top) in [(UP, UNDER), (B1, ROOF)] {
        // Four cars back to back, over those between B3 and B4.
        let h = [floor, top];
        p.block(Mat::STEEL, [-58.86, -53.64], 0., 4.97, h, 0x91979a);
        for o in [-1., 1.] {
            p.block(Mat::GLASS, [-58.45, -54.05], o * 2.51, 0.05, [floor + 0.05, floor + 2.37], 0x5d737e);
            for k in [-1.3, 1.3] {
                p.block(Mat::BASE, [-56.25 + k - 0.46, -56.25 + k + 0.46], o * 2.55, 0.05, [floor + 0.02, floor + 2.2], 0xbcbfbf);
                p.block(Mat::RUBBER, [-56.25 + k - 0.006, -56.25 + k + 0.006], o * 2.58, 0.01, [floor + 0.02, floor + 2.2], 0x3c4144);
            }
        }
        if floor == UP {
            super::gimpo_walls::lift_fronts(w);
        }
        // The ends of the shaft are green glass in a steel frame, as at 43635.
        for (east, s) in [(-58.86, -1.), (-53.64, 1.)] {
            let at = |t: f64| [js::min(east, east + s * t), js::max(east, east + s * t)];
            for o in [-1.62, 0., 1.62] {
                p.block(Mat::GLASS, at(0.03), o, 1.5, [floor + 0.12, top - 0.12], 0x3f6b5f);
                for y in js::upto(floor + 1.3, top - 0.3, 1.2) {
                    p.block(Mat::STEEL, at(0.05), o, 1.56, [y - 0.03, y + 0.03], 0xb7bbbc);
                }
            }
            for o in [-2.43, -0.81, 0.81, 2.43] {
                p.block(Mat::STEEL, at(0.07), o, 0.1, h, 0xb7bbbc);
            }
        }
        // The one of the platform where no train stops.
        p.block(Mat::GLASS, [-59.1, -56.], w.from_mid(-5.75), 3.1, h, 0x86a79d);
        for (east, u) in [(-59.1, -7.3), (-59.1, -4.2), (-56., -7.3), (-56., -4.2)] {
            p.block(Mat::STEEL, [east - 0.09, east + 0.09], w.from_mid(u), 0.18, h, 0xb7bbbc);
        }
        p.block(Mat::BASE, [-56., -55.94], w.from_mid(-5.75), 1.1, [floor + 0.02, floor + 2.15], 0xbcbfbf);
    }
}

/// The corner of B2 outside the gates, and the gates on B1.
fn free_area(w: &Way) {
    let p = w.0;
    let line = -59.2;
    w.fence(&[[-71.6, 3.1], [-66.6, 3.1]], UP);
    w.fence(&[[-61.6, 3.1], [-60.4, 3.3], [-59.5, 4.], [line, 5.], [line, 7.8]], UP);
    // Five lanes across the hall.
    for i in 0..6 {
        let east = -66.6 + f64::from(i);
        p.block(Mat::STEEL, [east - 0.1, east + 0.1], w.from_mid(2.5), 1.6, [UP, UP + 0.95], 0xc3c8c9);
        p.block(Mat::RUBBER, [east - 0.09, east + 0.09], w.from_mid(2.5), 1.5, [UP + 0.95, UP + 1.], 0x24282b);
        for o in [-0.62, 0.62] {
            p.block(Mat::STRIP, [east - 0.05, east + 0.05], w.from_mid(2.5 + o), 0.1, [UP + 1., UP + 1.006], 0x49b86b);
        }
    }
    w.fence(&[[line, 13.4], [line, 15.65]], UP);
    gate_row(p, line, UP, &LOWER, [15.65, SIDES[1]]);
    let b1 = -50.;
    w.fence(&[[b1, SIDES[0]], [b1, 6.6]], B1);
    gate_row(p, b1, B1, &UPPER, [6.6, 14.5]);
    w.fence(&[[b1, 14.5], [b1, SIDES[1]]], B1);
    for (east, u, y, top) in [(line, 17.9, UP, UNDER), (b1, 10.55, B1, ROOF - 0.7)] {
        hang_sized(p, east, w.from_mid(u), y + 2.75, top, 3.2, Some(Board::Out), Some(Board::In));
    }
    // North of the passage B1 goes on behind a shutter.
    let (from, to) = (SIDES[0], gimpo_mall::SIDES[0]);
    end_wall(p, B1_END, 1., w.from_mid((from + to) / 2.), to - from, [B1, ROOF]);
    gimpo_mall::passage(w, B1_END, B1, ROOF);
}

fn boards(w: &Way) {
    let p = w.0;
    let y = UP + 2.95;
    // From the columns on both sides, not from the high ceiling.
    let frame = |east: f64| {
        p.block(Mat::STEEL, [east - 0.05, east + 0.05], 0., 8.2, [UP + 3.32, UP + 3.42], 0x8c9194);
        hang(p, east, 0., y, UP + 3.34, Some(Board::Hall), Some(Board::Hall));
    };
    for east in [-45., -15., 15.] {
        frame(east);
    }
    frame(-22.5);
    // To the ramp.
    hang_sized(p, -72.8, w.from_mid(-8.9), UP + 2.7, UNDER, 5.2, Some(Board::FiveWest), Some(Board::Back));
}

const RAMP: [f64; 2] = [-13.2, -5.93];
/// Where the slopes and the rests of the ramp meet, from the hall on.
const BREAKS: [f64; 8] = [-74.6, -83.4, -84.6, -93.1, -94.3, -102.8, -104., -112.5];
/// Floor of the ramp at each of these.
fn ramp_step(i: usize) -> f64 {
    UP + (RISE - UP) / 4. * i.div_ceil(2) as f64
}
fn ramp_at(east: f64) -> f64 {
    let i = BREAKS.partition_point(|b| *b >= east).clamp(1, 7) - 1;
    let t = ((BREAKS[i] - east) / (BREAKS[i] - BREAKS[i + 1])).clamp(0., 1.);
    ramp_step(i) + (ramp_step(i + 1) - ramp_step(i)) * t
}

/// Four gentle slopes with level rests between them, up to Line 5.
fn ramp(w: &Way) {
    let p = w.0;
    let (sides, ends, floor) = (RAMP, BREAKS, ramp_step);
    for i in 0..7 {
        let (a, z) = ([ends[i], floor(i)], [ends[i + 1], floor(i + 1)]);
        let lay = |key: Mat, u: [f64; 2], over: f64, color: u32, tile: f64| {
            let corners = [[a, [u[0], 0.]], [z, [u[0], 0.]], [z, [u[1], 0.]], [a, [u[1], 0.]]];
            p.b.quad_uv(key, corners.map(|[[e, y], [v, _]]| (w.point([e, v], y + over), [e / tile, v / tile])), color);
        };
        lay(PAVING, sides, 0., STONE, PAVING_PITCH);
        lay(Mat::LIGHT, sides, 3.1, SOFFIT, 1.8);
        lay(Mat::RIBS, [-9.72, -9.42], 0.008, 0xe3b93a, 0.3);
        for u in [-11.3, -7.8] {
            lay(Mat::STRIP, [u - 0.13, u + 0.13], 3.06, 0xfcfdf8, 1.);
        }
        for u in [sides[0] + 0.07, sides[1] - 0.07] {
            for over in [0.65, 0.88] {
                p.b.rod(Mat::STEEL, w.point([a[0], u], a[1] + over), w.point([z[0], u], z[1] + over), 0.02, 0xc4c8c9, 0.);
            }
        }
    }
    let height = [UP, RISE + 3.1];
    for (u, room, end) in [(sides[0], 1., -119.4), (sides[1], -1., -114.1)] {
        w.wall([end, ends[7]], u, -room, height);
        bare(p, [ends[7], ends[0]], w.from_mid(u), -room, height);
        for i in 0..7 {
            ramp_lining(p.b, |at, y| w.point(at, y), [ends[i], ends[i + 1]], u, room, [floor(i), floor(i + 1)]);
        }
    }
    // Over the low end, where the hall is higher.
    w.cross([HALL[0] - 0.1, HALL[0] + 0.1], sides, [UP + 3.1, UNDER]);
    // The top, as wide as the mouth.
    let fan = [[-112.5, sides[0]], [-119.4, sides[0]], [-116.9, -5.6], [-112.5, sides[1]]];
    w.sheet(PAVING, fan, RISE, STONE, PAVING_PITCH);
    w.sheet(Mat::LIGHT, fan, TOP, SOFFIT, 1.8);
    w.cross([-112.6, -112.4], sides, [TOP, RISE + 3.1]);
    w.beam(Mat::BASE, [-114.1, sides[1] + 0.1], [-116.9, -5.5], 0.2, [RISE, TOP], 0xe2e4e3);
    w.lamps([-117., -112.5], &[-11.3, -7.8], TOP);
    hang_sized(p, -113.4, w.from_mid(-9.6), RISE + 2.3, TOP, 4.6, Some(Board::FiveWest), Some(Board::Back));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::gimpo_banks::tilted;
    #[test]
    fn the_flights_to_b1_end_at_its_edge() {
        assert_eq!(treads().len(), 44);
        let top = START - (B1 - UP) / tilted();
        assert!((top - -39.3).abs() < 0.1, "{top}");
        // The floor of B1 begins at the head of the stairs. The level end of the escalators bridges the rest.
        assert!((OPEN..top).contains(&head()) && top - head() < 2.4, "{}", head());
        // Whoever comes up from B3 steps off under B1, clear of its fascia.
        let [west, _] = BANKS[0].hatch().unwrap();
        assert!((west - -40.2).abs() < 0.1 && UNDER - UP > 2.1);
    }
    #[test]
    fn the_ramp_climbs_to_line_five() {
        assert_eq!([0., -84., -150.].map(ramp_at), [UP, UP + (RISE - UP) / 4., RISE]);
    }
    #[test]
    fn everything_stands_clear_of_the_wells() {
        for hole in BANKS.iter().filter_map(|b| b.hatch()) {
            assert!(hole[0] > HALL[0] && hole[1] < HALL[1]);
            assert!(ROWS[1] + 0.5 < 10.625 - HALF_WELL && ROWS[2] - 0.5 > 10.625 + HALF_WELL);
        }
        assert!(STAIRS[0][1] < ROWS[1] - 0.5 && STAIRS[1][0] > ROWS[2] + 0.5);
        assert!(FOOT < -22.5 - 0.835, "the stairs begin before the columns with the lamps");
    }
}
