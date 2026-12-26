//! Line 5 at Hanam Geomdansan and from Dunchon-dong to Macheon: what its boards
//! say, which halls hang white beams and which dark ones, seats, the walls of
//! some exits and the porch of one. The tools are those of k5_survey.rs and
//! k5_west.rs.
//! What the parts are is read off the photographs named at each of them. Sizes
//! and where they stand are estimates.
use super::exit_form::Site;
use super::hall_fittings::print;
use super::k5_survey::{BANGHWA, Board, GANGDONG, GIMPO, HANAM, MACHEON, WANGSIMNI, door_posts};
use super::k5_west::{beside_columns, octagon};
use super::line2_halls::Upper;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::geometry::*;
use crate::scene::subway_entrances::Entrance;

/// `east` is the way to Macheon. Read: 4733 (Dunchon-dong), 4730 (Bangi), 4729
/// (Ogeum), 4727 (Gaerong), 4726 and 41348 (Geoyeo) to the west, 4731 (Olympic
/// Park) and 41344 (Geoyeo) to the east. Estimates: the way west at Olympic
/// Park, which follows its neighbours, and the way east at Dunchon-dong, Bangi,
/// Ogeum and Gaerong, which name the end of the line.
/// Hanam Geomdansan (6176, 7139) and Macheon (4725) have dark boards.
pub(super) fn board_of(id: &str, east: bool) -> Option<Board> {
    let names: &[(&str, &str)] = match (id, east) {
        ("P550", true) => &[MACHEON, ("거여", "Geoyeo"), ("오금", "Ogeum"), ("방이", "Bangi")],
        ("P554", true) => &[("마천 (종착역)", "Macheon (Terminal)")],
        ("P549" | "P551" | "P552" | "P553", true) => &[MACHEON],
        ("P552", false) => &[BANGHWA, HANAM],
        ("P549" | "P550" | "P551" | "P553" | "P554", false) => &[GANGDONG, WANGSIMNI, GIMPO, BANGHWA],
        _ => return None,
    };
    Some(Board { names, disc: id != "P549", number: None })
}
/// Halls with white beams over the gates: 32624 (Dunchon-dong), 32617 and 39791
/// (Olympic Park), 32613, 33935 and 39787 (Bangi), 32602 (Gaerong), 32598 and
/// 41342 (Geoyeo).
pub(super) fn white_beam(id: &str) -> bool {
    matches!(id, "P549" | "P550" | "P551" | "P553" | "P554")
}
/// Halls with charcoal ones: 42809, 45731 and 45733 (Hanam Geomdansan), 41624
/// to 41626 (Ogeum), 5846 and 32594 (Macheon).
pub(super) fn dark_beam(id: &str) -> bool {
    matches!(id, "558" | "P552" | "P555")
}

/// Called when the common hall stands, not where it has windows or doors.
pub(super) fn hall(b: &Batch, id: &str, upper: &Upper) {
    // Eight-sided seats: 35305 (Dunchon-dong), 39784 (Bangi), 30376 and 39736
    // (Macheon).
    if matches!(id, "P549" | "P551" | "P555") {
        for [d, x] in beside_columns(upper, 1.1) {
            octagon(b, d, x, upper.hall.y);
        }
    }
    // 39802, 39792, 39788, 39741.
    if matches!(id, "P549" | "P550" | "P551" | "P555") {
        door_posts(b, upper, 0xc08a5c);
    }
}

/// Seats of the platforms that are not of wood. `at` is the place along the
/// track, the place across it and the floor.
pub(super) fn bench(b: &Batch, id: &str, [d, x, f]: [f64; 3]) -> bool {
    match id {
        // Grey steel. The back is fixed to the wall and left out here (35298).
        "P553" => {
            for v in [-0.11, 0.11] {
                b.box_(Mat::STEEL, d, x + v, f + 0.43, 0.2, 0.05, 1.7, 0x9b9891);
            }
            for o in [-0.6, 0.6] {
                b.box_(Mat::STEEL, d + o, x, f + 0.2, 0.3, 0.4, 0.07, 0x7f7d78);
            }
            b.face(Mat::SHADOW, d, x, f + 0.03, 0.9, 2., 0., WHITE, -js::PI / 2.);
        }
        // Black cubes with a brown seat on a grey foot, apart from each other
        // (35294).
        "P555" => {
            for o in [-0.95, 0., 0.95] {
                b.box_(Mat::STEEL, d + o, x, f + 0.12, 0.4, 0.24, 0.4, 0x85827d);
                b.box_(Mat::STEEL, d + o, x, f + 0.33, 0.46, 0.2, 0.46, 0x1e1d1e);
                b.box_(Mat::PAINT, d + o, x, f + 0.435, 0.34, 0.014, 0.34, 0x5a3328);
            }
            b.face(Mat::SHADOW, d, x, f + 0.03, 0.9, 2.8, 0., WHITE, -js::PI / 2.);
        }
        _ => return false,
    }
    true
}

/// Walls of the stairs, by exit.
pub(super) fn lining(station: &str, exit: &str) -> Option<u32> {
    if WEB_LOOK {
        return None;
    }
    Some(match (station, exit) {
        // Pale blue-green tiles, read at exit 4 (32623). Exit 1 is an estimate.
        ("둔촌동", "1") => 0xaebfbd,
        // Yellow-green bricks (3718, 28566, 32616).
        ("올림픽공원", "1" | "2") => 0xb3bb86,
        // Cream tiles (20732).
        ("방이", "1") => 0xcfc9a4,
        // White tiles, read at two exits whose number is not in the picture
        // (41601, 41621), the older four are taken to match.
        ("오금", "4" | "5" | "6" | "7") => 0xd0cdc6,
        // Blue-grey tiles (20742, 30379, 20756). Exit 1 is an estimate.
        ("거여", "1" | "2" | "4") => 0x9db0b6,
        _ => return None,
    })
}

/// Exit 3 of Hanam Geomdansan: a white frame with panes along the stairs, and a
/// sea green rim with round corners that stands out over the steps (42763,
/// 45709, 45710, 45744, 45746).
pub(super) fn porch(b: &Batch, e: &Entrance, s: &Site) {
    const BAYS: f64 = 5.;
    const TOP: f64 = 2.95;
    const DEEP: f64 = 0.36;
    const CORNER: f64 = 0.32;
    const FRAME: u32 = 0xe3e4e2;
    const RIM: u32 = 0x8fcfd0;
    let (point, block) = (s.point, s.block);
    let (w, l) = (e.width, e.length);
    let edge = w / 2. - 0.1;
    let front = -l / 2.;
    let end = l / 2.;
    let tip = front - js::max(0.05, js::min(0.8, e.apron[2] - 0.3));
    let root = front + 0.9;
    // The rim.
    let half = w / 2. + 0.06;
    let round = tip + CORNER;
    block(Mat::PAINT, 0., TOP, (tip + root) / 2., 2. * (half - CORNER), DEEP, root - tip, RIM);
    block(Mat::PAINT, 0., TOP, (round + root) / 2., 2. * half, DEEP, root - round, RIM);
    for side in [-1., 1.] {
        let u = side * (half - CORNER);
        b.rod(Mat::PAINT, point(u, TOP - DEEP / 2., round), point(u, TOP + DEEP / 2., round), CORNER, RIM, 0.);
        // Fills the round corner, as the rod has no ends.
        let fill = CORNER * 0.7;
        block(Mat::PAINT, u + side * fill / 2., TOP, round - fill / 2., fill, DEEP, fill, RIM);
    }
    block(Mat::PAINT, 0., TOP - DEEP / 2. - 0.01, (round + root) / 2., 2. * half - 0.1, 0.02, root - round, 0xeeefec);
    // Frame, panes and roof behind it.
    let height = TOP - 0.1;
    for side in [-1., 1.] {
        block(Mat::PAINT, side * edge, height / 2., front + 0.3, 0.26, height, 0.6, FRAME);
        block(Mat::PAINT, side * edge, height - 0.12, (root + end) / 2., 0.2, 0.3, end - root, FRAME);
        block(Mat::PAINT, side * edge, 1.14, (root + end) / 2., 0.2, 0.18, end - root, FRAME);
        let (from, pitch) = (front + 0.6, (end - front - 0.6) / BAYS);
        for i in js::range(0., BAYS) {
            let v = from + i * pitch;
            block(Mat::GLASS, side * edge, 1.9, v + pitch / 2., 0.03, 1.4, pitch - 0.2, 0x86c4c2);
            block(Mat::PAINT, side * edge, height / 2. + 0.5, v + pitch - 0.1, 0.2, height - 1., 0.2, if i % 2. == 0. { RIM } else { FRAME });
        }
        block(Mat::PAINT, side * (edge / 2. + 0.35), height, (root + end) / 2., edge - 0.7, 0.12, end - root, FRAME);
    }
    block(Mat::GLASS, 0., height, (root + end) / 2., 1.4, 0.04, end - root, 0xc4dedb);
    block(Mat::GLASS, 0., 1.95, end - 0.05, 2. * edge - 0.2, 1.5, 0.03, 0x86c4c2);
    let sign = print(b, &format!("Hanam Geomdansan exit {} board", e.exit), 640., 72., 0.95, |p| {
        rect(p, "#3f3936", 0., 0., 640., 72.);
        write(p, e.station, 270., 38., 42., 300., "#f4f4ee", 700);
        write(p, e.exit, 590., 38., 50., 50., "#f2b02c", 700);
    });
    block(sign, 0., TOP - 0.38, front + 0.08, js::min(2.4, w - 0.7), 0.26, 0.05, 0xffffff);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boards_name_the_ways_apart() {
        for id in ["P549", "P550", "P551", "P552", "P553", "P554"] {
            assert_ne!(board_of(id, true), board_of(id, false), "{id}");
        }
        for id in ["558", "P555"] {
            assert_eq!(board_of(id, true), None, "{id}");
        }
    }
    #[test]
    fn halls_have_one_kind_of_beam() {
        for id in ["558", "P549", "P550", "P551", "P552", "P553", "P554", "P555"] {
            assert!(white_beam(id) != dark_beam(id), "{id}");
        }
    }
    #[test]
    fn porch_is_on_the_map() {
        let there = |e: &Entrance| e.station == "하남검단산" && e.exit == "3";
        assert!(crate::scene::subway_entrances::entrances().any(there));
    }
}
