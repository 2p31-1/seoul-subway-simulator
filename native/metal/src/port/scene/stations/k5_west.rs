//! Line 5 from Kkachisan to Singil: what its boards say, and what sets its
//! halls apart. The boards of five stations further on are here too. The tools
//! are those of k5_survey.rs.
//! What the parts are is read off the photographs named at each of them. Sizes
//! and where they stand are estimates.
use super::k5_survey::{BANGHWA, Board, GIMPO, HANAM, KKACHISAN, MACHEON, WANGSIMNI, door_posts};
use super::line2_halls::Upper;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;

const YEOUIDO: (&str, &str) = ("여의도", "Yeouido");
pub(super) const DISTRICT: (&str, &str) = ("영등포구청", "Yeongdeungpo-gu Office");
pub(super) const GWANGHWAMUN: (&str, &str) = ("광화문", "Gwanghwamun");
pub(super) const GUNJA: (&str, &str) = ("군자", "Gunja");

/// `east` is the way to Hanam and Macheon. Those boards were read at every
/// station here: 4706, 4684, 4682, 4680, 4542, 4541, 4539, 4602, 4601, 4600,
/// 4509 and 4430. Towards Banghwa only 30344 (Kkachisan) and 5430 (Singil)
/// could be read, the others are taken to match.
/// Yeongdeungpo Market (4540), 534 (4431, 4432) and 538 (4510) have dark boards.
pub(super) fn board_of(id: &str, east: bool) -> Option<Board> {
    let names: &[(&str, &str)] = match (id, east) {
        ("518", true) => &[HANAM, MACHEON],
        ("519" | "520" | "521" | "522", true) => &[DISTRICT, YEOUIDO, HANAM, MACHEON],
        ("523", true) => &[YEOUIDO, HANAM, MACHEON],
        ("525", true) => &[YEOUIDO, WANGSIMNI, HANAM, MACHEON],
        ("525", false) => &[DISTRICT, KKACHISAN, GIMPO, BANGHWA],
        ("527" | "530" | "532", true) => &[GWANGHWAMUN, WANGSIMNI, HANAM, MACHEON],
        ("539", true) => &[WANGSIMNI, GUNJA, HANAM, MACHEON],
        ("548", true) => &[("고덕", "Godeok"), HANAM, ("오금", "Ogeum"), MACHEON],
        ("518" | "519" | "520" | "521" | "522" | "523" | "527" | "530" | "532" | "539" | "548", false) => &[GIMPO, BANGHWA],
        _ => return super::k5_centre::board_of(id, east),
    };
    Some(Board { names, disc: matches!(id, "519" | "522" | "532" | "539"), number: None })
}
/// Halls with white beams over the gates: 32545, 32458, 32454, 35234, 31828 and
/// 35005, 35001, 31806. Yeongdeungpo Market has dark ones (31817, 41070).
pub(super) fn white_beam(id: &str) -> bool {
    matches!(id, "518" | "519" | "520" | "521" | "522" | "523" | "525") || super::k5_centre::white_beam(id)
}

/// Called when the common hall stands, not where it has windows or doors.
pub(super) fn hall(b: &Batch, id: &str, upper: &Upper) {
    // Boards of pale wood beside the door of the staff room.
    const WOOD: u32 = 0xb8754d;
    match id {
        "518" => bare_roof(b, upper),
        "520" => {
            // 39400.
            door_posts(b, upper, WOOD);
            for [d, x] in beside_columns(upper, 1.1) {
                octagon(b, d, x, upper.hall.y);
            }
        }
        "521" => grating(b, upper),
        "522" => {
            // 38079.
            door_posts(b, upper, WOOD);
            duct(b, upper);
        }
        "524" => {
            // 38057, 41123.
            door_posts(b, upper, WOOD);
            mesh_roof(b, upper);
            for [d, x] in beside_columns(upper, 1.05) {
                bed(b, d, x, upper.hall.y);
            }
        }
        // 38038.
        "525" => door_posts(b, upper, WOOD),
        _ => super::k5_centre::hall(b, id, upper),
    }
}
/// Length of ceiling around the gates that can be made over. None in halls that
/// are higher than usual, or too short.
pub(super) fn gate_bay(upper: &Upper) -> Option<[f64; 2]> {
    let hall = upper.hall;
    let (u, v) = (js::max(hall.a + 0.3, hall.gate - 5.), js::min(hall.z - 3., hall.gate + 6.));
    (hall.tall.is_none() && hall.high.is_none() && v - u > 4.).then_some([u, v])
}
/// The clear width between the rows of columns.
pub(super) fn between_rows(upper: &Upper) -> Option<[f64; 2]> {
    let mid = (upper.hall.left + upper.hall.right) / 2.;
    let left = js::max_of(upper.posts.iter().filter(|p| p[1] < mid).map(|p| p[1] + p[2])) + 0.05;
    let right = js::min_of(upper.posts.iter().filter(|p| p[1] > mid).map(|p| p[1] - p[2])) - 0.05;
    (3. ..30.).contains(&(right - left)).then_some([left, right])
}
/// Up to two places outside the gates, past columns of the left row, with
/// `half` a width free around each.
pub(super) fn beside_columns(upper: &Upper, half: f64) -> Vec<[f64; 2]> {
    let hall = upper.hall;
    let row = js::min_of(upper.posts.iter().map(|p| p[1]));
    let clear = |d: f64| upper.posts.iter().all(|p| js::abs(p[1] - row) > half + p[2] || js::abs(p[0] - d) > half + p[2]);
    let mut spots: Vec<[f64; 2]> = vec![];
    for post in upper.posts.iter().filter(|p| js::abs(p[1] - row) < 0.05 && p[0] > hall.gate + 1.) {
        let d = post[0] + 2.6;
        // The machines on the wall keep their queue.
        if spots.len() < 2 && d + half < hall.z - 2.4 && row - half > hall.left + 1.6 && clear(d) {
            spots.push([d, row]);
        }
    }
    spots
}
/// Red-brown bench with eight sides, a white seat and a box in the middle
/// (35237, 30272).
pub(super) fn octagon(b: &Batch, d: f64, x: f64, y: f64) {
    const RED: u32 = 0x5e2420;
    const SEAT: u32 = 0xe4e2dc;
    b.octagon(Mat::STEEL, d, x, y + 0.13, 0.7, 0.26, 0x55585a);
    b.octagon(Mat::PAINT, d, x, y + 0.34, 1.06, 0.16, RED);
    b.octagon(Mat::BASE, d, x, y + 0.423, 0.99, 0.014, SEAT);
    b.octagon(Mat::PAINT, d, x, y + 0.6, 0.45, 0.36, RED);
    b.octagon(Mat::PAINT, d, x, y + 0.83, 0.39, 0.12, RED);
    b.octagon(Mat::BASE, d, x, y + 0.896, 0.34, 0.014, SEAT);
    b.face(Mat::SHADOW, d, x, y + 0.016, 2.6, 2.6, 0., WHITE, -js::PI / 2.);
}
/// Square seat of grey tiles under polished stone, with a flower bed in it
/// (38053, 41071, 41072, 41074).
fn bed(b: &Batch, d: f64, x: f64, y: f64) {
    b.box_(Mat::BASE, d, x, y + 0.2, 1.8, 0.4, 1.8, 0xa3a39d);
    b.box_(Mat::STEEL, d, x, y + 0.42, 2., 0.05, 2., 0x8a8783);
    b.box_(Mat::BASE, d, x, y + 0.53, 1.04, 0.18, 1.04, 0xb4b4b0);
    b.box_(Mat::BASE, d, x, y + 0.623, 0.94, 0.012, 0.94, 0x3b2f25);
    for i in js::range(0., 36.) {
        let turn = i * 2.4;
        let out = 0.07 * js::sqrt(i);
        let tall = 0.34 + 0.05 * (i % 4.);
        let green = [0x3f6b34, 0x55823f, 0x2f5529][i as usize % 3];
        b.box_r(Mat::BASE, d + js::cos(turn) * out, x + js::sin(turn) * out, y + 0.62 + tall / 2., 0.035, tall, 0.012, green, turn, 0.3, 0.2);
    }
    b.face(Mat::SHADOW, d, x, y + 0.016, 2.5, 2.5, 0., WHITE, -js::PI / 2.);
}
/// Kkachisan has no ceiling around the gates: dark concrete, square lamps and
/// thick silver pipes along the walls (27894, 32545, 33904, 35272, 39620).
fn bare_roof(b: &Batch, upper: &Upper) {
    const PIPE: f64 = 0.24;
    let Some([u, v]) = gate_bay(upper) else { return };
    let (left, right) = (upper.hall.left, upper.hall.right);
    // Below the trays of the common lamps, which it hides.
    let lid = upper.top - 0.075;
    b.sweep(Mat::BASE, u, v, &[P(left, lid), P(right, lid)], 0x2b2e30, 1., 3.2);
    for d in [u, v] {
        b.box_(Mat::PAINT, d, (left + right) / 2., upper.top - 0.08, right - left, 0.16, 0.06, 0xd8d8d3);
    }
    let steps = js::max(2., js::round((v - u) / 2.2));
    let rows = js::max(2., js::round((right - left - 2.) / 2.4));
    let (long, wide) = ((v - u) / steps, (right - left - 2.) / rows);
    for k in js::range(0., steps) {
        let d = u + (k + 0.5) * long;
        // Ribs of the slab, with the lamps between them.
        b.box_(Mat::BASE, d - long / 2. + 0.1, (left + right) / 2., lid - 0.05, right - left, 0.1, 0.2, 0x34383a);
        for i in js::range(0., rows) {
            b.box_(Mat::LAMP, d + 0.1, left + 1. + (i + 0.5) * wide, lid - 0.06, 0.52, 0.04, 0.52, 0xf2f5ff);
        }
    }
    for x in [left + 0.42, right - 0.42] {
        b.pipe(Mat::STEEL, u, v, x, upper.top - 0.3, PIPE, 0xb4b8ba);
        for k in js::range(0., steps) {
            b.pipe(Mat::STEEL, u + (k + 0.5) * long - 0.03, u + (k + 0.5) * long + 0.03, x, upper.top - 0.3, PIPE + 0.012, 0x84898c);
        }
    }
}
/// Brown honeycomb across the ceiling at the gates of Omokgyo (32450, 33859,
/// 25555).
fn grating(b: &Batch, upper: &Upper) {
    const CELL: f64 = 0.2;
    let hall = upper.hall;
    if gate_bay(upper).is_none() {
        return;
    }
    let (u, v) = (hall.gate - 0.6, hall.gate + 1.8);
    let (left, right) = (hall.left, hall.right);
    let lid = upper.top - 0.075;
    b.sweep(Mat::BASE, u, v, &[P(left, lid), P(right, lid)], 0x3d3128, 1., 3.2);
    let (rows, columns) = (js::round((v - u) / CELL), js::round((right - left) / CELL));
    for k in js::range(0., rows + 1.) {
        b.box_(Mat::PAINT, u + (v - u) * k / rows, (left + right) / 2., lid - 0.03, right - left, 0.06, 0.018, 0x9c7c62);
    }
    for i in js::range(1., columns) {
        b.box_(Mat::PAINT, (u + v) / 2., left + (right - left) * i / columns, lid - 0.03, 0.018, 0.06, v - u, 0x9c7c62);
    }
}
/// A broad round duct bulges out of the ceiling beside the stairs of
/// Yangpyeong (25291, 31829, 35004).
fn duct(b: &Batch, upper: &Upper) {
    let hall = upper.hall;
    if hall.tall.is_some() || hall.high.is_some() || hall.gate - hall.a < 6. {
        return;
    }
    b.pipe(Mat::PAINT, hall.a + 0.1, hall.gate - 2., hall.left + 0.7, upper.top + 0.1, 0.5, 0xc9d3c4);
}
/// Around the gates of Yeongdeungpo Market dark mesh lies in yellow ribs, with
/// a round beam and a row of tubes along each side (31817, 41070, 41071, 41122,
/// 41123).
fn mesh_roof(b: &Batch, upper: &Upper) {
    const BEAM: f64 = 0.36;
    const RIB: u32 = 0xcbb47c;
    let Some([u, v]) = gate_bay(upper) else { return };
    let Some([left, right]) = between_rows(upper) else { return };
    let lid = upper.top - 0.075;
    b.sweep(Mat::BASE, u, v, &[P(left, lid), P(right, lid)], 0x4a3d2b, 1., 3.2);
    let (rows, columns) = (js::round((v - u) / 1.2), js::round((right - left) / 1.2));
    for k in js::range(0., rows + 1.) {
        b.box_(Mat::PAINT, u + (v - u) * k / rows, (left + right) / 2., lid - 0.04, right - left, 0.08, 0.09, RIB);
    }
    for i in js::range(1., columns) {
        b.box_(Mat::PAINT, (u + v) / 2., left + (right - left) * i / columns, lid - 0.035, 0.09, 0.07, v - u, RIB);
    }
    for (x, s) in [(left + BEAM, 1.), (right - BEAM, -1.)] {
        b.pipe(Mat::PAINT, u, v, x, upper.top + 0.03, BEAM, 0xd9c48d);
        b.box_(Mat::LAMP, (u + v) / 2., x + s * (BEAM + 0.1), lid - 0.1, 0.06, 0.04, v - u - 0.4, 0xfff6e2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boards_name_the_ways_apart() {
        for id in ["518", "519", "520", "521", "522", "523", "525", "527", "530", "532", "539", "548"] {
            assert_ne!(board_of(id, true), board_of(id, false), "{id}");
            assert_eq!(board_of(id, true).unwrap().names.last(), Some(&MACHEON), "{id}");
            assert_eq!(board_of(id, false).unwrap().names.last(), Some(&BANGHWA), "{id}");
        }
        for id in ["524", "534", "538"] {
            assert_eq!(board_of(id, true), None, "{id}");
        }
    }
}
