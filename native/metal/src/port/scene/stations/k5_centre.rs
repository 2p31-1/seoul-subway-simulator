//! Line 5 from Yeouido to Gwanghwamun: what its boards say, which halls hang
//! dark ones, and what sets the halls apart. Line 5 halls further west with dark
//! boards are listed here too. The tools are those of k5_survey.rs and k5_west.rs.
//! What the parts are is read off the photographs named at each of them. Sizes
//! and where they stand are estimates.
use super::k5_survey::{BANGHWA, Board, GIMPO, HANAM, KKACHISAN, MACHEON, WANGSIMNI, door_posts};
use super::k5_west::{DISTRICT, GWANGHWAMUN, beside_columns, between_rows, gate_bay, octagon};
use super::line2_halls::Upper;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;

/// `east` is the way to Hanam and Macheon. 4197 from 2026 (Mapo) and 29706
/// (Chungjeongno), where one board names both ways. Towards Banghwa the board
/// of Mapo is taken to match its neighbours. Those of 527, 530 and 532 are in
/// k5_west.rs.
pub(super) fn board_of(id: &str, east: bool) -> Option<Board> {
    let names: &[(&str, &str)] = match (id, east) {
        ("528" | "531", true) => &[GWANGHWAMUN, WANGSIMNI, HANAM, MACHEON],
        ("528", false) => &[GIMPO, BANGHWA],
        ("531", false) => &[DISTRICT, KKACHISAN, GIMPO, BANGHWA],
        _ => return super::k5_east::board_of(id, east),
    };
    Some(Board { names, disc: id == "528", number: None })
}
/// Halls with white beams over the gates: 24987, 26361, 26382 and 28765
/// (Yeouido), 32163 (Mapo), 33717, 35113 and 38797 (Aeogae), 27466
/// (Chungjeongno), 23435 and 32155 (Seodaemun).
pub(super) fn white_beam(id: &str) -> bool {
    matches!(id, "526" | "528" | "530" | "531" | "532") || super::k5_east::white_beam(id)
}
/// Halls whose beams are charcoal instead: 28766, 29839 and 31844 (Magok), 29815,
/// 31817, 34996, 41070 and 41075 (Yeongdeungpo Market), 28717 from 2026
/// (Yeouinaru), 24298 (Gongdeok), 27884, 30064 and 32151 (Gwanghwamun).
pub fn dark_beams(route: &str, id: &str) -> bool {
    !WEB_LOOK && route.starts_with("K5") && (matches!(id, "514" | "524" | "527" | "529" | "533") || super::k5_east::dark_beam(id))
}

/// Called when the common hall stands, not where it has windows or doors.
pub(super) fn hall(b: &Batch, id: &str, upper: &Upper) {
    // Boards of pale wood beside the door of the staff room.
    const WOOD: u32 = 0xb8754d;
    match id {
        "528" => {
            // 38809.
            door_posts(b, upper, WOOD);
            tent(b, upper);
        }
        // 38786.
        "532" => door_posts(b, upper, 0x9a6b48),
        _ => super::k5_east::hall(b, id, upper),
    }
    // 35117, 38807 (Mapo) and 35114 (Aeogae).
    if matches!(id, "528" | "530") {
        for [d, x] in beside_columns(upper, 1.1) {
            octagon(b, d, x, upper.hall.y);
        }
    }
}
/// Brown slats rise to a ridge along the middle of the hall around the gates of
/// Mapo (30074, 32163, 38807).
fn tent(b: &Batch, upper: &Upper) {
    const PITCH: f64 = 0.32;
    let Some([u, v]) = gate_bay(upper) else { return };
    let Some([left, right]) = between_rows(upper) else { return };
    let mid = (left + right) / 2.;
    // Below the trays of the common lamps, which it hides.
    let (ridge, eave) = (upper.top - 0.08, upper.top - 0.34);
    let slope = |low: f64| [P(left, eave - low), P(mid, ridge - low), P(right, eave - low)];
    b.sweep(Mat::BASE, u, v, &slope(0.), 0x2f2622, 1., 3.2);
    for k in js::range(0., js::floor((v - u) / PITCH)) {
        let d = u + (k + 0.25) * PITCH;
        b.sweep(Mat::PAINT, d, d + PITCH * 0.6, &slope(0.03), 0x6f5644, 1., 3.2);
    }
    b.box_(Mat::PAINT, (u + v) / 2., mid, ridge - 0.05, 0.16, 0.08, v - u, 0xc9c4b8);
    let deep = upper.top - eave + 0.03;
    for d in [u, v] {
        b.box_(Mat::PAINT, d, mid, upper.top - deep / 2., right - left, deep, 0.05, 0xd5d3c6);
    }
    for (x, s) in [(left, 1.), (right, -1.)] {
        b.box_(Mat::PAINT, (u + v) / 2., x, upper.top - deep / 2., 0.05, deep, v - u, 0xd5d3c6);
        // One line of tubes along each foot of the slope.
        b.box_(Mat::LAMP, (u + v) / 2., x + s * 0.14, eave - 0.05, 0.08, 0.04, v - u - 0.4, 0xf4f6ff);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boards_name_the_ways_apart() {
        for id in ["528", "531"] {
            assert_eq!(board_of(id, true).unwrap().names.last(), Some(&MACHEON), "{id}");
            assert_eq!(board_of(id, false).unwrap().names.last(), Some(&BANGHWA), "{id}");
        }
        assert_eq!(board_of("533", true), None);
    }
    #[test]
    fn beams_are_white_or_dark() {
        for id in 510..=558 {
            let id = id.to_string();
            assert!(!(dark_beams("K5", &id) && super::super::k5_survey::white_beams("K5", &id)), "{id}");
        }
    }
}
