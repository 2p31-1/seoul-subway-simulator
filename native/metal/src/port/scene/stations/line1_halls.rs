//! src/scene/stations/line1-halls.ts
//!
//! Ticket halls of the old underground part of Line 1 that were refitted.
//! Dongdaemun and Jongno 5-ga (photographs 21104, 21110, 23563, 21098) have
//! thin metal slats across the ceiling, unbroken tubes along the hall and
//! steel over pale granite on walls and columns. Sinseol-dong (23558, 32785)
//! has the same ceiling. Heights and pitches are estimates.
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, P, tint};
use crate::scene::stations::nine_ceiling::Room;
use crate::scene::stations::own_halls::Post;

/// Slats and tubes, and whether steel covers the heads of the columns.
fn fit(id: &str) -> Option<SlatHall> {
    match id {
        "126" => Some(SlatHall { steel: false }),
        "128" | "129" => Some(SlatHall { steel: true }),
        _ => None,
    }
}
#[derive(Clone, Copy)]
pub struct SlatHall {
    pub steel: bool,
}
/// Charcoal boards with a yellow field for the way out: 26773, 41361 and 32810
/// show them at Jongno 3-ga and City Hall as well.
const CHARCOAL: [&str; 5] = ["126", "128", "129", "130", "132"];
fn line1(line: &str) -> bool {
    line.starts_with("K1")
}
pub fn charcoal_boards(line: &str, id: &str) -> bool {
    line1(line) && CHARCOAL.contains(&id)
}
pub fn slat_hall(line: &str, id: &str) -> Option<SlatHall> {
    if line1(line) { fit(id) } else { None }
}
/// Steel covers the upper part from here up, above the floor.
const SEAM: f64 = 2.08;
// Dark gaps shimmer in the distance, so they are only a shade darker.
const PITCH: f64 = 0.2;
const SLAT: f64 = 0.125;
pub fn slat_ceiling(b: &Batch, &Room { left, right, a, z, top, .. }: &Room, aisle: f64) {
    b.sweep(Mat::BASE, a, z, &[P(left, top + 0.05), P(right, top + 0.05)], 0x7b7f81, 1., 3.2);
    let n = js::floor((z - a) / PITCH);
    for i in js::range(0., n) {
        let d = a + (i + 0.5) * (z - a) / n;
        b.sweep(Mat::PAINT, d - SLAT / 2., d + SLAT / 2., &[P(left, top), P(right, top)], 0xb7babb, 1., 3.2);
    }
    // Tubes on the inner side of the columns and along both walls.
    for x in [left + 0.35, left + aisle + 0.95, right - aisle - 0.95, right - 0.35] {
        b.sweep(
            Mat::STEEL,
            a + 0.1,
            z - 0.1,
            &[P(x - 0.13, top), P(x - 0.13, top - 0.03), P(x + 0.13, top - 0.03), P(x + 0.13, top)],
            0xc6c9c8,
            1.,
            3.2,
        );
        b.sweep(Mat::LAMP, a + 0.15, z - 0.15, &[P(x - 0.09, top - 0.04), P(x + 0.09, top - 0.04)], 0xe8f0ff, 1., 3.2);
    }
    // Single downlights over the middle.
    for d in js::upto(a + 3., z - 1.5, 6.) {
        b.box_(Mat::LAMP, d, (left + right) / 2., top - 0.02, 0.2, 0.03, 0.2, 0xe8f0ff);
    }
}
pub fn steel_heads(b: &Batch, &Room { left, right, a, z, y, top, .. }: &Room, posts: &[Post]) {
    let tint = 0x8b8f92;
    for [x, s] in [[left, 1.], [right, -1.]] {
        b.sweep(Mat::STEEL, a, z, &[P(x + s * 0.014, y + SEAM), P(x + s * 0.014, top)], tint, 1., 3.2);
    }
    // The end walls, above the doors of the exits.
    for [d, low] in [[a + 0.014, SEAM], [z - 0.014, 2.5]] {
        b.quad(Mat::STEEL, b.coord(d, left, y + low), b.coord(d, left, top), b.coord(d, right, top), b.coord(d, right, y + low), tint, 1.);
    }
    for &[d, x, r, h] in posts {
        b.box_(Mat::STEEL, d, x, y + (SEAM + h) / 2., r * 1.6 + 0.016, h - SEAM, r * 1.6 + 0.016, tint);
    }
}
