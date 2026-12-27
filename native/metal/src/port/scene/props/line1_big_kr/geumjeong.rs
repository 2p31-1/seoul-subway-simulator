//! Geumjeong, P149. Local pieces only. Both courses see the same two islands.
//! At the measured apron midline aim +X at the Line 1 edge (start on K1,
//! edge on K4). Never mirror a bay onto the Line 4 side. Assign a post only
//! once to the common centre, preserving the opposite half of its head.
//!
//! Select complete 8 m cells centred on existing posts in the three roof
//! runs, excluding the stairs at |d - st.d| = 42..63 m. Cut out the same
//! half of both sweeps, roof_frame, crossbar and brace. Retain lamps, wires,
//! signs, cameras and platform hardware. Keep the short gable infills. Only
//! use the curved run after locating the lift, replacing its outside infill
//! and closing the step back to the gable at the other end.

use super::{Batch, Frame, Lod, Mat, Vector3, ribbon, sheet};
use std::f64::consts::{FRAC_PI_2, TAU};

const ROOF: f64 = 5.07;
const REACH: f64 = 3.60;
const COLUMN: f64 = ROOF - (1.15 - 0.026);
const BEAM: u32 = 0xbdb5a6;
const TRIM: u32 = 0xd4cebf;

#[derive(Clone, Copy, PartialEq)]
enum Cover {
    Up,
    Down,
    Lift,
}

// Meet the old ridge at x=0. The bolted beam straightens towards the eave.
// Width, rise, purlin pitch and all roof lengths are estimates.
fn deck(kind: Cover, x: f64) -> f64 {
    let t = x / REACH;
    if kind == Cover::Lift { 0.61 + 0.48 * t * (2. - t) } else { 0.61 * (1. - t) }
}

fn half_roof(f: &Frame<'_>, kind: Cover, half: f64, near: bool) {
    let lift = kind == Cover::Lift;
    let sections = if lift && near { 8 } else { 4 };
    let panels = if near { (half * 8.) as usize } else { 1 };
    let step = half * 2. / panels as f64;
    let underside = match kind {
        Cover::Down => 0x425956,
        Cover::Up => 0x817e74,
        Cover::Lift => 0xbcb7ad,
    };
    for i in 0..sections {
        let a = REACH * i as f64 / sections as f64;
        let b = REACH * (i + 1) as f64 / sections as f64;
        let (h, k) = (deck(kind, a), deck(kind, b));
        let top = if lift { 0x507ba4 } else { 0x909599 };
        sheet(f, [[a, h + 0.14, -half], [a, h + 0.14, half], [b, k + 0.14, half], [b, k + 0.14, -half]], top);
        // The bright strip over the down platform is partly hidden behind the lattice.
        let tint = if kind == Cover::Down && i == 0 { 0xd7c587 } else { underside };
        for j in 0..panels {
            let z = -half + j as f64 * step;
            let y = if near && j % 2 == 1 { 0.026 } else { 0. };
            let end = if near { 0.026 - y } else { 0. };
            sheet(f, [[a, h + y, z], [b, k + y, z], [b, k + end, z + step], [a, h + end, z + step]], tint);
        }
    }
    f.block(REACH - 0.046, deck(kind, REACH) + 0.056, 0., 0.092, 0.161, 2. * half, 0x456786);
    for x in [0.25, 1.63, 3.21] {
        f.block(x, deck(kind, x) - 0.036, 0., 0.075, 0.116, half * 2., BEAM);
    }
}

// End grain of the folded deck. Only at the outer end or the one change of
// section. The seam runs from the straight deck to the raised return.
fn end_skin(f: &Frame<'_>, z: f64, step: bool, near: bool) {
    let n = if near { 8 } else { 4 };
    for i in 0..n {
        let a = REACH * i as f64 / n as f64;
        let b = REACH * (i + 1) as f64 / n as f64;
        let h = |x| deck(Cover::Lift, x);
        let bottom = |x| if step { deck(Cover::Up, x) } else { h(x) };
        sheet(f, [[a, bottom(a), z], [b, bottom(b), z], [b, h(b) + 0.14, z], [a, h(a) + 0.14, z]], 0x6587a2);
    }
}

fn framed_bay(f: &Frame<'_>, kind: Cover, near: bool) {
    half_roof(f, kind, 4., near);
    for x in [0.17, 1.8, 3.49] {
        f.block(x, -0.315, 0., 0.091, 0.086, 8., 0xb9ad96);
        let n = if near { 4 } else { 2 };
        for i in 0..n {
            let a = -4. + 8. * i as f64 / n as f64;
            let b = -4. + 8. * (i + 1) as f64 / n as f64;
            let top = deck(kind, x) - 0.006;
            for z in [a, b] {
                let q = (a + b) / 2.;
                sheet(f, [[x, -0.334, z], [x, top - 0.066, q], [x, top, q], [x, -0.268, z]], TRIM);
            }
        }
    }
    for z in [-2.66, 0., 2.66] {
        f.block(1.80, -0.32, z, 3.52, 0.095, 0.10, BEAM);
        for i in 0..2 {
            let a = 0.13 + 1.68 * i as f64;
            let x = a + 0.84;
            for u in [a, a + 1.68] {
                ribbon(f, [u, -0.30], [x, deck(kind, x) - 0.014], z, 0.058, 0.061, TRIM);
            }
        }
    }
    if kind == Cover::Down {
        // The triangles reach across the light well on No. 3 (#2100).
        // Alternate the inclined ties so the opening remains unobscured.
        for i in 0..4 {
            let z = -4. + 2. * i as f64;
            let (a, b) = if i % 2 == 0 { (0.26, 1.61) } else { (1.61, 0.26) };
            sheet(
                f,
                [
                    [a, deck(kind, a) - 0.07, z],
                    [b, deck(kind, b) - 0.07, z + 2.],
                    [b, deck(kind, b) - 0.014, z + 2.],
                    [a, deck(kind, a) - 0.014, z],
                ],
                BEAM,
            );
        }
        f.block(0.89, deck(kind, 0.89) - 0.033, 0., 0.068, 0.121, 8., TRIM);
    }
    ribbon(f, [0.14, -0.99], [1.55, -0.32], 0., 0.136, 0.116, BEAM);
}

/// No. 2, normal trussed bay behind the lift in #424. Anchor at rail +5.07.
pub fn up_bay(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    framed_bay(&Frame::new(b, p, yaw), Cover::Up, lod == Lod::Near);
}

/// No. 3, green underside, centre light strip and open cross lattice (#2100).
pub fn down_bay(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    framed_bay(&Frame::new(b, p, yaw), Cover::Down, lod == Lod::Near);
}

// Welded web with two offset flanges. The splice plates and bolt heads
// are on the faces of the web, not on the underside of the sheet metal.
fn curved_beam(f: &Frame<'_>, near: bool) {
    let n = if near { 8 } else { 4 };
    let upper = |x| deck(Cover::Lift, x) - 0.081;
    let lower = |x| upper(x) - 0.61 + 0.31 * x / REACH;
    for i in 0..n {
        let a = 0.09 + 3.41 * i as f64 / n as f64;
        let b = 0.09 + 3.41 * (i + 1) as f64 / n as f64;
        for z in [-0.027, 0.027] {
            sheet(f, [[a, lower(a), z], [b, lower(b), z], [b, upper(b), z], [a, upper(a), z]], 0xbcb1a0);
        }
        for (h, k) in [(lower(a), lower(b)), (upper(a), upper(b))] {
            ribbon(f, [a, h], [b, k], 0., 0.048, 0.194, TRIM);
        }
    }
    f.block(0.146, 0.222, 0., 0.115, 0.678, 0.28, BEAM);
    f.block(3.51, (lower(3.51) + upper(3.51)) / 2., 0., 0.05, 0.325, 0.188, TRIM);
    for sign in [-1., 1.] {
        for x in [1.35, 2.79] {
            let y = (upper(x) + lower(x)) / 2.;
            f.block(x, y, sign * 0.043, 0.232, 0.267, 0.036, 0xa0998b);
            if near {
                for u in [-0.067, 0.067] {
                    for v in [-0.091, 0., 0.091] {
                        f.block(x + u, y + v, sign * 0.072, 0.036, 0.036, 0.026, 0x736e62);
                    }
                }
            }
        }
    }
}

/// Lift-end half bay, no tube lattice (#424, #6153, #6158, #7858).
/// Anchor at rail +5.07. Keep the hanging display and its cable tray separate.
pub fn lift_bay(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    half_roof(&f, Cover::Lift, 4., lod == Lod::Near);
    curved_beam(&f, lod == Lod::Near);
}

/// Last five metres, +Z towards the lift. Centre 2.5 m inside the outer end.
/// Only if the lift is south of this cell and +X still faces Line 1. Require
/// a clear half-width of 3.60 m (270 mm inboard of the old eave).
pub fn lift_eave(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    half_roof(&f, Cover::Lift, 2.5, lod == Lod::Near);
    end_skin(&f, -2.486, false, lod == Lod::Near);
}

/// One vertical closure, centred at the change from trusses to curved beams.
pub fn lift_joint(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    end_skin(&f, -0.014, true, lod == Lod::Near);
    // Fold back into the deeper cell. Only the narrow edge is exposed.
    f.block(3.54, 0.61, -0.042, 0.086, 1.17, 0.11, BEAM);
}

fn column(f: &Frame<'_>, kind: Cover, near: bool) {
    let n = if near { 24 } else { 12 };
    // Colour breaks are separate courses of one skin. #424 and #6153
    // show two paint schemes of unknown date, not a dated repaint.
    let bands = match kind {
        Cover::Up => [(1.95, 0x9dc5ce), (2.17, 0x9f514d), (2.65, 0x9dc5ce), (COLUMN, 0xd9d6ca)],
        Cover::Lift => [(0.36, 0x1f537d), (1.66, 0x27669c), (COLUMN - 0.22, 0x7bbcd6), (COLUMN, 0x879a9b)],
        Cover::Down => [(0.36, 0x769c9c), (1.66, 0x91b4b1), (COLUMN - 0.20, 0x9abdb9), (COLUMN, 0xc4c3b8)],
    };
    f.block(0., 0.122, 0., 0.416, 0.244, 0.416, 0x717879);
    for i in 0..n {
        let at = |j: i32, y: f64| {
            let a = TAU * j as f64 / n as f64;
            [0.19 * a.cos(), y, 0.19 * a.sin()]
        };
        let mut lo = 0.244;
        for (hi, tint) in bands {
            sheet(f, [at(i, lo), at(i, hi), at(i + 1, hi), at(i + 1, lo)], tint);
            lo = hi;
        }
    }
    f.block(0., COLUMN - 0.048, 0., 0.412, 0.096, 0.412, 0x928c7c);
    if near {
        for x in [-0.172, 0.172] {
            for z in [-0.172, 0.172] {
                f.block(x, 0.264, z, 0.042, 0.04, 0.042, 0x545b60);
            }
        }
    }
}

/// No. 2, light cylinder with red band (#424). Use only the documented finish.
/// Each post replaces the existing shaft and footing. Keep b.upright.
pub fn up_post(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    column(&Frame::new(b, p, yaw), Cover::Up, lod == Lod::Near);
}

/// No. 3, round mint column visible behind the cabinet (#2100).
pub fn down_post(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    column(&Frame::new(b, p, yaw), Cover::Down, lod == Lod::Near);
}

/// Alternative two-tone blue finish beside the lift (#6153, #7858).
pub fn lift_post(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    column(&Frame::new(b, p, yaw), Cover::Lift, lod == Lod::Near);
}

/// A two-metre barrel of the north crossing. Anchor on the finished floor
/// at u=-61 m, +X across the tracks. Only replace closed bays clear of both
/// 2.84 m landing openings. Leave deck, stairs, beams and end towers intact.
/// #2531 and #20831 show the green covers at the approaches. The radius and
/// level of the elevated span follow the existing hall.
pub fn north_link(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let n = if near { 24 } else { 12 };
    let vault = |j: i32, r: f64| {
        let a = (2. * j as f64 / n as f64 - 1.) * FRAC_PI_2;
        (1.36 + r * a.cos(), r * a.sin())
    };
    for i in 0..n {
        let (h, z) = vault(i, 2.56);
        let (k, w) = vault(i + 1, 2.56);
        let c = if i % 2 == 0 { 0x669d90 } else { 0x6ca698 };
        sheet(&f, [[-1., h, z], [-1., k, w], [1., k, w], [1., h, z]], c);
        // A narrow zinc rib straddles the join, one rib per module.
        let (u, s) = vault(i, 2.627);
        let (v, t) = vault(i + 1, 2.627);
        let (m, a) = vault(i, 2.49);
        let (l, d) = vault(i + 1, 2.49);
        for (y0, z0, y1, z1) in [(u, s, v, t), (m, a, l, d)] {
            sheet(&f, [[-0.999, y0, z0], [-0.999, y1, z1], [-0.921, y1, z1], [-0.921, y0, z0]], 0x8c9692);
        }
        for x in [-0.999, -0.921] {
            sheet(&f, [[x, m, a], [x, l, d], [x, v, t], [x, u, s]], 0x576f6d);
        }
    }
    for sign in [-1., 1.] {
        let z = sign * 2.56;
        f.panel(Mat::GLASS, 0., 0.745, z, 2., 1.23, 0x679594);
        f.block(0., 0.08, z, 2., 0.16, 0.135, 0x809497);
        f.block(0., 0.31, z, 2., 0.175, 0.103, 0x478498);
        f.block(0., 1.34, z, 2., 0.115, 0.151, 0x5b7e79);
        f.block(-0.96, 0.73, z, 0.077, 1.31, 0.131, 0x6a7c7d);
        if near {
            f.block(0., 0.74, z, 0.056, 1.25, 0.089, 0x506866);
            f.block(0., 1.04, z, 2., 0.047, 0.074, 0x727d76);
        }
    }
}

// The centre light spans two stair returns. Round the exposed corners above
// the stairs are rounded, not the inside corners where the steps meet.
const FRONT: [(f64, f64, f64); 5] =
    [(-10.60, -8.08, 1.32), (-8.08, -4.62, 2.47), (-4.62, 4.62, 3.56), (4.62, 8.08, 2.47), (8.08, 10.60, 1.32)];

fn return_corner(f: &Frame<'_>, edge: f64, top: f64, sign: f64, near: bool) {
    let n = if near { 10 } else { 4 };
    let radial = |i: i32, r: f64| {
        let t = FRAC_PI_2 * i as f64 / n as f64;
        [edge + sign * r * t.sin(), top + r * t.cos()]
    };
    for i in 0..n {
        let [a, h] = radial(i, 0.50);
        let [b, k] = radial(i + 1, 0.50);
        let [c, m] = radial(i, 0.74);
        let [d, l] = radial(i + 1, 0.74);
        sheet(f, [[a, h, 0.30], [b, k, 0.30], [d, l, 0.30], [c, m, 0.30]], 0xe0d4b9);
        for (x, y, u, v) in [(a, h, b, k), (c, m, d, l)] {
            sheet(f, [[x, y, -0.08], [x, y, 0.30], [u, v, 0.30], [u, v, -0.08]], 0xb3a991);
        }
        // Drop the glazing line slightly below the arc so its end is a quad.
        sheet(f, [[a, top - 0.02, 0.], [b, top - 0.02, 0.], [b, k, 0.], [a, h, 0.]], 0x4b5558);
    }
}

/// Five stepped lights on the west end of the south hall (#132, #2115,
/// #23571). +Z faces the street. Place at u=70, rail +7.64, 0.34 m out
/// from the slab edge. Replace only the five old stepped end panels and
/// their frames. Preserve the main roof, backing, overpass and all signs.
pub fn south_front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    for (i, (a, b, h)) in FRONT.into_iter().enumerate() {
        let left = i <= 2;
        let right = i >= 2;
        let l = if left { a + 0.74 } else { a };
        let r = if right { b - 0.74 } else { b };
        let sill = h - 0.74;
        f.face((a + b) / 2., (sill - 0.02) / 2., 0., b - a, sill - 0.02, 0x3d494f);
        f.face((l + r) / 2., sill + 0.24, 0., r - l, 0.52, 0x4b5558);
        f.block((l + r) / 2., h - 0.12, 0.11, r - l, 0.24, 0.38, 0xe0d4b9);
        for (outer, x, sign) in [(left, l, -1.), (right, r, 1.)] {
            if !outer {
                continue;
            }
            return_corner(&f, x, sill, sign, near);
            f.block(x + sign * 0.62, sill / 2., 0.11, 0.24, sill, 0.38, 0xe0d4b9);
        }
        let cols = if i == 2 { 6 } else { 2 };
        for j in 1..cols {
            let x = l + (r - l) * j as f64 / cols as f64;
            f.block(x, (h - 0.23) / 2., 0.047, 0.064, h - 0.23, 0.12, 0x444b49);
        }
        f.block((a + b) / 2., 0.18, 0.056, b - a - 0.52, 0.072, 0.126, 0x7e7768);
        // Tie each bay back to the retained brick wall below the eaves.
        f.block((a + b) / 2., 0.345, -0.256, b - a - 0.25, 0.144, 0.54, 0x435254);
        if near {
            f.block((l + r) / 2., sill, 0.032, r - l, 0.044, 0.082, 0x7a807d);
        }
    }
    f.block(0., -0.046, 0.016, 21.32, 0.104, 0.24, 0xd4cdb9);
    for sign in [-1., 1.] {
        // Long pale inclined trim over each flight behind the glazing.
        for (x, y, u, v) in [(2.1, 1.64, 4.40, 0.56), (4.64, 0.56, 7.80, 0.04)] {
            ribbon(&f, [x * sign, y], [u * sign, v], 0.111, 0.146, 0.078, 0xcfc9b4);
        }
    }
    f.block(0., 1.64, 0.123, 4.22, 0.16, 0.08, 0xdad3be);
}

#[cfg(test)]
pub(super) const SAMPLES: &[super::Sample] = &[
    ("up_bay", up_bay),
    ("down_bay", down_bay),
    ("lift_bay", lift_bay),
    ("lift_eave", lift_eave),
    ("lift_joint", lift_joint),
    ("up_post", up_post),
    ("down_post", down_post),
    ("lift_post", lift_post),
    ("north_link", north_link),
    ("south_front", south_front),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lift_section_meets_the_ridge_and_rises_outward() {
        assert_eq!(deck(Cover::Lift, 0.), deck(Cover::Up, 0.));
        let mut prior = 1.;
        for i in 0..8 {
            let x = REACH * i as f64 / 8.;
            let rise = deck(Cover::Lift, x + REACH / 8.) - deck(Cover::Lift, x);
            assert!(rise > 0. && rise < prior);
            prior = rise;
        }
        assert!(ROOF + deck(Cover::Lift, REACH) + 0.14 < 6.61);
        assert!(ROOF - 0.36 > 4.52);
        assert!((COLUMN + 1.124 - ROOF).abs() < 1e-8);
    }

    #[test]
    fn short_cells_keep_the_stairs_and_the_west_return_clear() {
        for i in -12i32..=12 {
            if (5..=8).contains(&i.abs()) {
                continue;
            }
            let station = (8 * i).abs();
            assert!(station + 4 <= 42 || (station - 4 >= 63 && station + 4 <= 105));
        }
        for pair in FRONT.windows(2) {
            assert_eq!(pair[0].1, pair[1].0);
        }
        for (i, (l, r, h)) in FRONT.into_iter().enumerate() {
            assert_eq!(FRONT[4 - i], (-r, -l, h));
            assert!(h > 0.76 && r - l > 1.48 && l >= -12. && r <= 12.);
        }
    }
}
