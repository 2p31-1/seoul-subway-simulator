//! Line 5 from Dapsimni to Gil-dong: what its boards say, which halls hang
//! white beams and which dark ones, exits that were roofed over, and what sets
//! the halls apart. The tools are those of k5_survey.rs and k5_west.rs.
//! What the parts are is read off the photographs named at each of them. Sizes
//! and where they stand are estimates.
use super::exit_form::Site;
use super::k5_survey::{BANGHWA, Board, GANGDONG, GIMPO, HANAM, MACHEON, WANGSIMNI, door_posts};
use super::k5_west::{GWANGHWAMUN, beside_columns, between_rows, gate_bay, octagon};
use super::line2_halls::Upper;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;
use crate::scene::subway_entrances::Entrance;

const CHEONHO: (&str, &str) = ("천호", "Cheonho");

/// `east` is the way to Hanam and Macheon. Read: 33461, 37562 (Achasan) and
/// 37549 (Gwangnaru) to the east, 4740 (Gil-dong) to the west. Estimates: the
/// other way at each of the three. Achasan and Gwangnaru follow the end of an
/// older board of Cheonho (2994), Gil-dong names the end of its branch.
/// Janghanpyeong (30419) and Cheonho (50102, 50111) have dark boards. Gangdong
/// is in k5_west.rs.
pub(super) fn board_of(id: &str, east: bool) -> Option<Board> {
    let names: &[(&str, &str)] = match (id, east) {
        ("545" | "546", true) => &[CHEONHO, GANGDONG, HANAM, MACHEON],
        ("545" | "546", false) => &[WANGSIMNI, GWANGHWAMUN, GIMPO, BANGHWA],
        ("549", true) => &[HANAM],
        ("549", false) => &[GANGDONG, GWANGHWAMUN, GIMPO, BANGHWA],
        _ => return super::k5_hanam::board_of(id, east),
    };
    Some(Board { names, disc: id != "546", number: None })
}
/// Halls with white beams over the gates: 35325 (Janghanpyeong), 29668, 31607
/// and 37557 (Achasan), 23489, 29665 and 31604 (Gwangnaru), 29412, 29413 and
/// 34785 (Gangdong), 18885, 30413, 32642 and 39846 (Gil-dong).
pub(super) fn white_beam(id: &str) -> bool {
    matches!(id, "543" | "545" | "546" | "548" | "549") || super::k5_hanam::white_beam(id)
}
/// Halls with charcoal ones: 41933 and 41934 (Dapsimni), 25986 (Gunja).
pub(super) fn dark_beam(id: &str) -> bool {
    matches!(id, "542" | "544") || super::k5_hanam::dark_beam(id)
}

/// Called when the common hall stands, not where it has windows or doors.
pub(super) fn hall(b: &Batch, id: &str, upper: &Upper) {
    match id {
        "542" => {
            rafters(b, upper);
            lanterns(b, upper);
        }
        // 34912.
        "545" => {
            for [d, x] in beside_columns(upper, 1.1) {
                octagon(b, d, x, upper.hall.y);
            }
        }
        // 39847.
        "549" => door_posts(b, upper, 0xc08a5c),
        _ => super::k5_hanam::hall(b, id, upper),
    }
}
/// White beams rise to a ridge under a dark roof around the gates of Dapsimni,
/// with silver ducts above them (26807, 33950, 39867, 39871, 41933).
fn rafters(b: &Batch, upper: &Upper) {
    const PITCH: f64 = 1.1;
    let Some([u, v]) = gate_bay(upper) else { return };
    let Some([left, right]) = between_rows(upper) else { return };
    let mid = (left + right) / 2.;
    // Below the trays of the common lamps, which it hides.
    let (ridge, eave) = (upper.top - 0.08, upper.top - 0.3);
    b.sweep(Mat::BASE, u, v, &[P(left, eave), P(mid, ridge), P(right, eave)], 0x24272a, 1., 3.2);
    for (x, s) in [(left, 1.), (right, -1.)] {
        let across = (mid - left) * 0.42;
        b.pipe(Mat::STEEL, u, v, x + s * across, eave + 0.06, 0.13, 0xaeb4b8);
        b.box_(Mat::PAINT, (u + v) / 2., x, upper.top - 0.17, 0.05, 0.34, v - u, 0xd5d3c6);
    }
    let bays = js::max(2., js::round((v - u) / PITCH));
    for k in js::range(0., bays + 1.) {
        let d = u + (v - u) * k / bays;
        for x in [left, right] {
            b.rod(Mat::PAINT, b.coord(d, x, eave - 0.06), b.coord(d, mid, ridge - 0.06), 0.045, 0xdfe1df, 0.);
        }
    }
    b.box_(Mat::PAINT, (u + v) / 2., mid, ridge - 0.08, 0.1, 0.1, v - u, 0xdfe1df);
    // Round lamps hang between the beams.
    for k in js::upto(0., bays, 2.) {
        let d = u + (v - u) * (k + 0.5) / bays;
        for x in [(left * 2. + mid) / 3., (right * 2. + mid) / 3.] {
            b.box_(Mat::LAMP, d, x, eave - 0.02, 0.3, 0.05, 0.3, 0xf4f6ff);
        }
    }
    let deep = 0.34;
    for d in [u, v] {
        b.box_(Mat::PAINT, d, mid, upper.top - deep / 2., right - left, deep, 0.05, 0xd5d3c6);
    }
}
/// Lamps of red, white and blue glass on both sides of the columns of Dapsimni,
/// after the silk lanterns of old (26807, 32650, 39871, 41933 to 41936).
fn lanterns(b: &Batch, upper: &Upper) {
    let y = upper.hall.y;
    for &[d, x, r, h] in upper.posts.iter().filter(|p| p[3] > 2.7) {
        let high = js::min(2.45, h - 0.4);
        for s in [-1., 1.] {
            let at = d + s * (r + 0.2);
            b.box_(Mat::STEEL, d + s * (r + 0.1), x, y + high + 0.2, 0.03, 0.03, 0.22, 0x8d9294);
            for (o, tall, color) in [(0.1, 0.13, 0xe04a3c), (0., 0.07, 0xf6f4ec), (-0.1, 0.13, 0x3f6fd0)] {
                b.box_(Mat::LAMP, at, x, y + high + o, 0.14, tall, 0.14, color);
            }
        }
    }
}

/// Exits the map has as open stairs, roofed with glass since: 30415 and 32645
/// (Janghanpyeong), 21400 and 23261 (Gunja), 23204 (Gwangnaru).
fn covered(station: &str, exit: &str) -> bool {
    matches!((station, exit), ("장한평", "6") | ("군자", "4" | "5") | ("광나루", "2"))
}
pub fn cover(all: &mut [Entrance<'static>]) {
    if WEB_LOOK {
        return;
    }
    for e in all.iter_mut().filter(|e| covered(e.station, e.exit)) {
        (e.roof, e.wall) = ("glass", "glass");
    }
}
/// Walls of the stairs, by exit.
pub fn lining(station: &str, exit: &str) -> Option<u32> {
    if WEB_LOOK {
        return None;
    }
    Some(match (station, exit) {
        // Grey stone (32649).
        ("답십리", "5") => 0xa39c93,
        // Pink tiles (20730, 28373, 32645).
        ("장한평", _) => 0xcdb3a4,
        // Green tiles (3679, 24989, 28388).
        ("아차산", "4" | "5") => 0xb4bd8a,
        // Yellow tiles (28389, 28404).
        ("광나루", "1" | "2") => 0xc4b888,
        // Pale blue tiles (20736, 23919, 28379, 32641).
        ("길동", _) => 0xbdcbd0,
        _ => return None,
    })
}
/// Exit 1 of Gangdong stands under a roof of its own.
pub fn own_roof(station: &str, exit: &str) -> bool {
    !WEB_LOOK && station == "강동" && exit == "1"
}
/// A level lattice of pale steel under glass, on round posts that branch at the
/// top (4429, 20249).
pub fn roof(b: &Batch, e: &Entrance, s: &Site) {
    const TOP: f64 = 3.5;
    const FORK: f64 = 2.2;
    const STEEL: u32 = 0xb9c0bb;
    let (point, block) = (s.point, s.block);
    let (w, l) = (e.width, e.length);
    let edge = w / 2. - 0.13;
    let over = |free: f64, most: f64| js::max(0.05, js::min(most, free - 0.3));
    let (from, to) = (-w / 2. - over(e.apron[0], 0.8), w / 2. + over(e.apron[1], 0.8));
    let (front, back) = (-l / 2. - over(e.apron[2], 1.4), l / 2. + over(e.apron[3], 0.5));
    let (mid, middle) = ((from + to) / 2., (front + back) / 2.);
    block(Mat::GLASS, mid, TOP + 0.09, middle, to - from, 0.03, back - front, 0xc9dcd8);
    let (rows, columns) = (js::round((back - front) / 1.1), js::round((to - from) / 1.1));
    for i in js::through(0., rows, 1.) {
        block(Mat::STEEL, mid, TOP, front + (back - front) * i / rows, to - from, 0.11, 0.07, STEEL);
    }
    for i in js::through(0., columns, 1.) {
        block(Mat::STEEL, from + (to - from) * i / columns, TOP, middle, 0.07, 0.11, back - front, STEEL);
    }
    for side in [-1., 1.] {
        for v in [-l / 2. + 0.35, 0., l / 2. - 0.35] {
            let u = side * edge;
            b.rod(Mat::STEEL, point(u, 1.05, v), point(u, FORK, v), 0.085, STEEL, 0.);
            for (du, dv) in [(-0.5, -0.9), (-0.5, 0.9), (0.5, -0.9), (0.5, 0.9)] {
                let tip = |a: f64, low: f64, high: f64| js::max(low, js::min(high, a));
                let end = point(tip(u + du, from + 0.05, to - 0.05), TOP - 0.04, tip(v + dv, front + 0.05, back - 0.05));
                b.rod(Mat::STEEL, point(u, FORK - 0.03, v), end, 0.045, STEEL, 0.);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boards_name_the_ways_apart() {
        for id in ["545", "546", "549"] {
            assert_ne!(board_of(id, true), board_of(id, false), "{id}");
            assert_eq!(board_of(id, false).unwrap().names.last(), Some(&BANGHWA), "{id}");
        }
        assert_eq!(board_of("543", true), None);
        assert_eq!(board_of("547", false), None);
    }
    #[test]
    fn halls_have_one_kind_of_beam() {
        for id in ["542", "543", "544", "545", "546", "548", "549"] {
            assert!(white_beam(id) != dark_beam(id), "{id}");
        }
    }
    #[test]
    fn covered_exits_are_on_the_map() {
        let glass = |station: &str, exit: &str| crate::scene::subway_entrances::entrances().any(|e| e.station == station && e.exit == exit && e.roof == "glass");
        for (station, exit) in [("장한평", "6"), ("군자", "4"), ("군자", "5"), ("광나루", "2")] {
            assert!(glass(station, exit), "{station} {exit}");
        }
    }
}
