//! src/scene/stations/line1-halls.ts
//!
//! Ticket halls of the old underground part of Line 1 that were refitted.
//! Dongdaemun and Jongno 5-ga (photographs 21104, 21110, 23563, 21098) have
//! thin metal slats across the ceiling, unbroken tubes along the hall and
//! steel over pale granite on walls and columns. Sinseol-dong (23558, 32785)
//! has the same ceiling. Heights and pitches are estimates.
use crate::js;
use crate::material::Mat;
use crate::scene::concourse::{DOOR_HEAD, Hall, door_span};
use crate::scene::geometry::{Batch, P, tint};
use crate::scene::stations::nine_ceiling::Room;
use crate::scene::stations::own_halls::Post;
use crate::scene::stations::rail_halls::Ends;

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
/// Ends of the gates at the stations above the ground. Steel ones have only a
/// blue cap and rail. Next to most rows of them stands a wide gate with blue
/// ends (31239, 31245, 31249, 30753, 31488, 31185, 31235, 31881, 30976).
pub fn gate_ends(line: &str, id: &str) -> Ends {
    match id {
        // Blue all over at Guryong, navy with red leaves at Imae.
        "K218" if line == "Kd" => Ends::Rim,
        "K227" if line == "Kd" => Ends::Navy,
        _ if !line1(line) => Ends::Blue,
        "111" | "112" | "113" | "157" | "159" | "161" => Ends::Steel,
        "P173" => Ends::Rim,
        "100-3" | "100-2" | "100-1" | "116" | "118" | "134" | "147" | "P153" | "P168" => Ends::Wide,
        "160" | "P151" | "P155" | "P156" | "P157" | "P158" | "P159" | "P160" | "P161" | "P162" | "P163" | "P164" | "P166" | "P167" => Ends::Navy,
        _ => Ends::Blue,
    }
}
/// Middles of the sky blue belts on the tiled walls of Daebang and Singil
/// (32029, 29811, 31811). The heights are estimates.
pub fn wall_belts(line: &str, id: &str) -> &'static [f64] {
    if line1(line) && matches!(id, "137" | "138") { &[0.9, 1.95] } else { &[] }
}
/// Height of the sill above the floor of the hall.
pub const SILL: f64 = 0.9;
/// Windows in the wall where the stairs come up, seen behind the gates in the
/// photographs of these halls (31488, 31429, 31583, 31688, 31593, 31885).
/// Their number and size are estimates.
pub fn end_windows(line: &str, id: &str, hall: &Hall) -> Vec<[f64; 2]> {
    let shown = matches!(
        id,
        "118" | "121" | "122" | "143" | "144" | "146" | "149" | "150" | "151" | "155" | "158" | "P144" | "P146" | "P148" | "P152" | "P156" | "P157" | "P159" | "P161" | "P164" | "P166" | "P167" | "P177"
    );
    if !line1(line) || !shown || !hall.doors || hall.under {
        return vec![];
    }
    let mut doors: Vec<[f64; 2]> = hall.flights.iter().map(door_span).collect();
    js::sort_by(&mut doors, |p, q| p[0] - q[0]);
    let mut out = vec![];
    let mut from = hall.left;
    for [l, r] in doors.into_iter().chain([[hall.right, hall.right]]) {
        if l - from > 2.2 {
            out.push([from + 0.45, l - 0.45]);
        }
        from = r;
    }
    out
}
/// Parts of a course on that wall between `l` and `r` that leave the windows
/// free, each as its ends across and its heights above the floor.
pub fn beside_windows(panes: &[[f64; 2]], [l, r]: [f64; 2], [low, high]: [f64; 2]) -> Vec<[[f64; 2]; 2]> {
    let mut out = vec![];
    let mut from = l;
    for &[u, v] in panes.iter().filter(|p| p[0] >= l && p[1] <= r) {
        out.push([[from, u], [low, high]]);
        out.push([[u, v], [low, js::min(high, SILL)]]);
        out.push([[u, v], [js::max(low, DOOR_HEAD), high]]);
        from = v;
    }
    out.push([[from, r], [low, high]]);
    out.retain(|[_, h]| h[1] - h[0] > 0.005);
    out
}
/// Glass and frame of one of them. The opening goes through to the outside.
pub fn end_window(b: &Batch, hall: &Hall, [l, r]: [f64; 2]) {
    let (d, low, high) = (hall.a - 0.08, hall.y + SILL, hall.y + DOOR_HEAD);
    let (x, w, h) = ((l + r) / 2., r - l, (low + high) / 2.);
    b.box_(Mat::GLASS, d, x, h, w, high - low, 0.012, 0xc4d6d8);
    for y in [low, high - 0.56, high] {
        b.box_(Mat::PAINT, d, x, y, w + 0.06, 0.06, if y == low { 0.24 } else { 0.18 }, 0xd3d6d5);
    }
    let n = js::max(1., js::round(w / 1.3));
    for i in js::range_to(0., n) {
        b.box_(Mat::PAINT, d, l + w * i / n, h, 0.06, high - low, 0.18, 0xd3d6d5);
    }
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
