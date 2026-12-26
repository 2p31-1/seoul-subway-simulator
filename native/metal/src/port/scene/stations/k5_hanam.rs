//! Line 5 from Gubeundari to Hanam City Hall: what its boards say, which halls
//! hang white beams and which dark ones, roofs of three exits, and what sets
//! the halls apart. The tools are those of k5_survey.rs and k5_west.rs.
//! What the parts are is read off the photographs named at each of them. Sizes
//! and where they stand are estimates.
use super::exit_form::Site;
use super::hall_fittings::print;
use super::k5_survey::{BANGHWA, Board, GANGDONG, GIMPO, HANAM, door_posts};
use super::k5_west::{GWANGHWAMUN, beside_columns, octagon};
use super::line2_halls::Upper;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::geometry::*;
use crate::scene::subway_entrances::Entrance;

/// `east` is the way to Hanam. Read: 4739 (Gubeundari), 4738 (Myeongil), 4737
/// (Godeok) and 4735 (Sangil-dong) to the west, 297 (Sangil-dong) to the east.
/// Estimates: the way east at the first three, which name the end of the line.
/// From Gangil on the boards are dark: 6180 (Gangil), 6179 (Misa), 6178 (Hanam
/// Pungsan) and 6177 (Hanam City Hall).
pub(super) fn board_of(id: &str, east: bool) -> Option<Board> {
    let names: &[(&str, &str)] = match (id, east) {
        ("550" | "551" | "552", true) => &[HANAM],
        ("550" | "551" | "552", false) => &[GANGDONG, GWANGHWAMUN, GIMPO, BANGHWA],
        ("553", true) => &[("강일", "Gangil"), HANAM],
        ("553", false) => &[GANGDONG, GIMPO, BANGHWA],
        _ => return super::k5_macheon::board_of(id, east),
    };
    Some(Board { names, disc: id != "551" && (id != "553" || east), number: None })
}
/// Halls with white beams over the gates: 32638 (Gubeundari), 32635
/// (Myeongil), 32631 (Godeok), 24993 and 32628 (Sangil-dong).
pub(super) fn white_beam(id: &str) -> bool {
    matches!(id, "550" | "551" | "552" | "553") || super::k5_macheon::white_beam(id)
}
/// Halls with charcoal ones: 42825 (Gangil), 24994 and 42821 (Misa), 42817
/// (Hanam Pungsan), 6683 and 42813 (Hanam City Hall).
pub(super) fn dark_beam(id: &str) -> bool {
    matches!(id, "554" | "555" | "556" | "557") || super::k5_macheon::dark_beam(id)
}

/// Called when the common hall stands, not where it has windows or doors.
pub(super) fn hall(b: &Batch, id: &str, upper: &Upper) {
    let y = upper.hall.y;
    match id {
        // 35317 (Gubeundari), 35316 (Myeongil).
        "550" | "551" => {
            for [d, x] in beside_columns(upper, 1.1) {
                octagon(b, d, x, y);
            }
        }
        // Rows of park benches face each other: 35312, 39817.
        "552" => {
            for [d, x] in beside_columns(upper, 1.) {
                park_bench(b, d - 0.75, x, y, -1.);
                park_bench(b, d + 0.75, x, y, 1.);
            }
        }
        // 39810.
        "553" => door_posts(b, upper, 0xc08a5c),
        "555" => around_column(b, upper),
        _ => super::k5_macheon::hall(b, id, upper),
    }
}
/// Brown slats on black iron. `back` is the side of the backrest along the hall.
fn park_bench(b: &Batch, d: f64, x: f64, y: f64, back: f64) {
    const SLAT: u32 = 0x6b4433;
    const IRON: u32 = 0x232427;
    for i in js::range(0., 4.) {
        b.box_(Mat::PAINT, d + (i - 1.5) * 0.105, x, y + 0.43, 1.5, 0.035, 0.09, SLAT);
    }
    for i in js::range(0., 3.) {
        b.box_(Mat::PAINT, d + back * (0.24 + i * 0.03), x, y + 0.56 + i * 0.11, 1.5, 0.09, 0.03, SLAT);
    }
    for o in [-0.62, 0.62] {
        b.box_(Mat::PAINT, d + back * 0.02, x + o, y + 0.39, 0.05, 0.05, 0.46, IRON);
        b.box_(Mat::PAINT, d + back * 0.27, x + o, y + 0.6, 0.05, 0.46, 0.05, IRON);
        for v in [-0.18, 0.18] {
            b.box_(Mat::PAINT, d + v, x + o, y + 0.19, 0.05, 0.38, 0.05, IRON);
        }
    }
    b.face(Mat::SHADOW, d, x, y + 0.016, 1.9, 0.9, 0., WHITE, -js::PI / 2.);
}
/// Benches of pale wood on steel frames along two sides of a column of Misa
/// outside the gates (42911, 42912).
fn around_column(b: &Batch, upper: &Upper) {
    const LONG: f64 = 1.5;
    let hall = upper.hall;
    let free = |p: &&[f64; 4]| p[0] > hall.gate + 1. && p[0] + p[2] + 0.8 < hall.z - 2.4;
    let Some(&[d, x, r, _]) = upper.posts.iter().filter(free).min_by(|p, q| p[0].total_cmp(&q[0])) else { return };
    let y = hall.y;
    for s in [-1., 1.] {
        let at = d + s * (r + 0.3);
        b.box_(Mat::PAINT, at, x, y + 0.42, LONG - 0.1, 0.05, 0.4, 0xb98a55);
        for o in [-LONG / 2. + 0.05, LONG / 2. - 0.05] {
            for v in [-0.17, 0.17] {
                b.box_(Mat::STEEL, at + v, x + o, y + 0.23, 0.08, 0.46, 0.06, 0xa5a9ab);
            }
            b.box_(Mat::STEEL, at, x + o, y + 0.44, 0.08, 0.06, 0.4, 0xa5a9ab);
        }
        b.box_(Mat::STEEL, at, x, y + 0.14, LONG - 0.1, 0.03, 0.03, 0xa5a9ab);
        b.face(Mat::SHADOW, at, x, y + 0.016, LONG + 0.4, 0.8, 0., WHITE, -js::PI / 2.);
    }
}

/// Exit 3 of Myeongil is open stairs on the map, roofed with glass since
/// (30405, 32634).
pub fn cover(all: &mut [Entrance<'static>]) {
    if WEB_LOOK {
        return;
    }
    for e in all.iter_mut().filter(|e| e.station == "명일" && e.exit == "3") {
        (e.roof, e.wall) = ("glass", "glass");
    }
}
/// Walls of the stairs, by exit: yellow tiles (1126, 28391, 32634). Of these
/// only 32634 shows its number, 3, the others are taken to match.
pub fn lining(station: &str, exit: &str) -> Option<u32> {
    let yellow = !WEB_LOOK && station == "명일" && matches!(exit, "1" | "2" | "3");
    yellow.then_some(0xd2cda4).or_else(|| super::k5_macheon::lining(station, exit))
}
/// Exits with a roof of this file.
pub fn own_roof(station: &str, exit: &str) -> bool {
    !WEB_LOOK && (matches!(station, "하남시청" | "하남검단산") || station == "명일" && exit == "4")
}
pub fn roof(b: &Batch, e: &Entrance, s: &Site) {
    match e.station {
        "명일" => lattice(b, e, s),
        "하남검단산" => super::k5_macheon::porch(b, e, s),
        _ => nose(b, e, s),
    }
}
/// How far something may stand out over free pavement.
fn over(free: f64, most: f64) -> f64 {
    js::max(0.05, js::min(most, free - 0.3))
}
/// Hanam City Hall: a white frame round pale glass stands out over the steps on
/// two dark pillars, and a glass roof falls with the stairs behind it (44448,
/// 44449, 44452, 44453, 44455, 44459, 44462, 44464 and 46668, of all six exits).
fn nose(b: &Batch, e: &Entrance, s: &Site) {
    const ROWS: f64 = 6.;
    const TOP: f64 = 2.95;
    const LOW: f64 = 1.6;
    const WHITE_RIM: u32 = 0xe4e5e3;
    const DARK: u32 = 0x3a3b3e;
    const PALE: u32 = 0xbbcec4;
    let (point, block) = (s.point, s.block);
    let (w, l) = (e.width, e.length);
    let edge = w / 2. - 0.13;
    let front = -l / 2.;
    let tip = front - over(e.apron[2], 1.1);
    let root = front + 0.7;
    // The frame in front.
    let (deep, middle) = (root - tip, (root + tip) / 2.);
    for side in [-1., 1.] {
        block(Mat::PAINT, side * (w / 2. + 0.02), TOP + 0.05, middle, 0.12, 0.32, deep, WHITE_RIM);
        block(Mat::PAINT, side * (edge - 0.04), TOP / 2., front + 0.3, 0.34, TOP, 0.42, DARK);
    }
    for v in [tip + 0.06, root - 0.06] {
        block(Mat::PAINT, 0., TOP + 0.05, v, w + 0.16, 0.32, 0.12, WHITE_RIM);
    }
    block(Mat::PAINT, 0., TOP + 0.05, middle, 0.12, 0.2, deep, WHITE_RIM);
    block(Mat::GLASS, 0., TOP + 0.13, middle, w - 0.1, 0.03, deep - 0.1, PALE);
    // The roof over the stairs.
    let height = |i: f64| TOP - 0.1 - (TOP - 0.1 - LOW) * i / ROWS;
    let along = |i: f64| root + (l / 2. - root) * i / ROWS;
    let at = |u: f64, i: f64| point(u, height(i), along(i));
    for i in js::range(0., ROWS) {
        b.quad(Mat::GLASS, at(-edge, i), at(-edge, i + 1.), at(edge, i + 1.), at(edge, i), PALE, 1.);
        for u in [-edge, edge] {
            let foot = |i: f64| point(u, 1.07, along(i));
            b.quad(Mat::GLASS, foot(i), foot(i + 1.), at(u, i + 1.), at(u, i), 0xa9c8be, 1.);
            b.rod(Mat::STEEL, at(u, i), at(u, i + 1.), 0.06, 0xc3c8c6, 0.);
            b.rod(Mat::STEEL, foot(i + 1.), at(u, i + 1.), 0.03, 0xc3c8c6, 0.);
        }
        b.rod(Mat::STEEL, at(0., i), at(0., i + 1.), 0.045, 0xc3c8c6, 0.);
        b.rod(Mat::STEEL, at(-edge, i + 1.), at(edge, i + 1.), 0.035, 0xc3c8c6, 0.);
    }
    let sign = print(b, &format!("Hanam exit {} board", e.exit), 640., 96., 0.95, |p| {
        rect(p, "#3a3a39", 0., 0., 640., 96.);
        write(p, e.station, 270., 50., 52., 300., "#f4f4ee", 700);
        write(p, e.exit, 580., 50., 66., 60., "#f2b02c", 700);
    });
    block(sign, 0., TOP - 0.48, front + 0.08, js::min(2.1, w - 1.), 0.3, 0.05, 0xffffff);
    let number = print(b, &format!("Hanam exit {} number", e.exit), 96., 160., 0.9, |p| {
        rect(p, "#3a3b3e", 0., 0., 96., 160.);
        write(p, e.exit, 48., 84., 130., 90., "#e8992a", 700);
    });
    for side in [-1., 1.] {
        block(number, side * (edge + 0.136), 2.2, front + 0.3, 0.01, 0.56, 0.34, 0xffffff);
    }
}
/// Exit 4 of Myeongil: glass held above a pale steel lattice that runs far out
/// over the mouth and falls gently to the back, slanting struts, panes on a low
/// wall of rough stone (20250, 24991).
fn lattice(b: &Batch, e: &Entrance, s: &Site) {
    const ROWS: f64 = 9.;
    const STEEL: u32 = 0xb4b8b6;
    let point = s.point;
    let (w, l) = (e.width, e.length);
    let edge = w / 2. - 0.13;
    let front = -l / 2.;
    let (tip, end) = (front - over(e.apron[2], 1.8), l / 2.);
    let wide = w / 2. + over(js::min(e.apron[0], e.apron[1]), 0.4);
    let height = |v: f64| 3.3 - 1.2 * (v - tip) / (end - tip);
    let at = |u: f64, v: f64, up: f64| point(u, height(v) + up, v);
    let row = |i: f64| tip + (end - tip) * i / ROWS;
    for i in js::range(0., ROWS) {
        let (p, q) = (row(i), row(i + 1.));
        b.quad(Mat::GLASS, at(-wide, p, 0.16), at(-wide, q, 0.16), at(wide, q, 0.16), at(wide, p, 0.16), 0xcfe0dc, 1.);
        for u in [-edge, edge] {
            b.rod(Mat::STEEL, at(u, p, -0.06), at(u, q, -0.06), 0.075, STEEL, 0.);
        }
    }
    for i in js::through(0., ROWS, 1.) {
        b.rod(Mat::STEEL, at(-wide, row(i), 0.05), at(wide, row(i), 0.05), 0.045, STEEL, 0.);
    }
    for side in [-1., 1.] {
        let u = side * edge;
        (s.block)(Mat::BASE, side * (edge + 0.03), 0.3, 0., 0.32, 0.6, l, 0xb9b3a6);
        let post = |from: f64, to: f64| b.rod(Mat::STEEL, point(u, 0.6, from), at(u, to, -0.08), 0.07, STEEL, 0.);
        post(front + 0.15, front + 0.05);
        post(front + 2.6, front + 0.9);
        post(front + 2.7, front + 4.4);
        post(end - 0.1, end - 0.1);
        for i in js::range(0., 5.) {
            let v = |i: f64| front + 0.15 + (l - 0.25) * i / 5.;
            let (p, q) = (v(i), v(i + 1.));
            b.quad(Mat::GLASS, point(u, 1.07, p), point(u, 1.07, q), at(u, q, -0.12), at(u, p, -0.12), 0x9fc6bd, 1.);
        }
    }
    for v in [front + 0.4, 0.4] {
        (s.block)(Mat::LAMP, 0., height(v) - 0.1, v, 1.2, 0.05, 0.1, 0xf3f4e6);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boards_name_the_ways_apart() {
        for id in ["550", "551", "552", "553"] {
            assert_eq!(board_of(id, true).unwrap().names.last(), Some(&HANAM), "{id}");
            assert_eq!(board_of(id, false).unwrap().names.last(), Some(&BANGHWA), "{id}");
        }
        assert_eq!(board_of("554", true), None);
    }
    #[test]
    fn halls_have_one_kind_of_beam() {
        for id in 550..=557 {
            let id = id.to_string();
            assert!(white_beam(&id) != dark_beam(&id), "{id}");
        }
    }
    #[test]
    fn roofed_exits_are_on_the_map() {
        for (station, exit) in [("명일", "3"), ("명일", "4"), ("하남시청", "2")] {
            let there = |e: &&Entrance| e.station == station && e.exit == exit && e.roof != "open";
            assert!(crate::scene::subway_entrances::entrances().any(|e| there(&e)), "{station} {exit}");
        }
    }
}
