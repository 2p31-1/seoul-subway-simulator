//! What sets the last stations of Line 8 apart: things along the walls of the
//! hall at Dandaeogeori, and granite posts that stand clear of a roof. The
//! walls of k1n_survey.rs say where there is room. Colours and kinds of things
//! are read off the photographs named at each piece. Where a piece stands and
//! how large it is are estimates. The words and pictures are our own.
use super::exit_form::{Site, stone_posts};
use super::hall_fittings::print;
use super::k1n_survey::Face::*;
use super::k1n_survey::{Room, Spot};
use super::line2_halls::Upper;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::geometry::*;
use crate::scene::subway_entrances::Entrance;

/// Only the dark boards towards the trains are seen at Garak Market (41514).
/// Its boards towards the exits keep their white ground.
pub fn white_way_out(id: &str) -> bool {
    !WEB_LOOK && id == "817"
}

/// Tiles of the stairs: white at Gangdong-gu Office (27359, 28455), green at
/// Munjeong (3691) and Dandaeogeori (28432, 1144, 31801), blue at Jangji (1145),
/// yellow at Namhansanseong (20774, 20775), red brown at Sujin (28575, 1183).
/// Most have them on one side only and white ones on the other.
pub fn lining(station: &str, exit: &str) -> Option<u32> {
    if WEB_LOOK {
        return None;
    }
    match (station, exit) {
        ("강동구청", "3" | "5") => Some(0xd3d1c9),
        ("문정", "1") => Some(0xa3bd74),
        ("장지", "2") => Some(0x8db6c4),
        ("남한산성입구", "2" | "3") => Some(0xcdb552),
        ("단대오거리", "2" | "3" | "7") => Some(0xa9bb62),
        ("수진", "3" | "4") => Some(0xb97f63),
        _ => None,
    }
}

/// Granite posts before the steps, in front of the posts that carry the roof:
/// Songpa 1 (28428), Garak Market 4 (41523) and Jangji 3 (19337, 45985, 45986).
pub fn exit(b: &Batch, e: &Entrance, s: &Site) {
    if WEB_LOOK || !matches!((&*e.station, &*e.exit), ("송파", "1") | ("가락시장", "4") | ("장지", "3")) {
        return;
    }
    let block = |key: Mat, u: f64, h: f64, v: f64, w: f64, high: f64, deep: f64, color: u32| {
        (s.block)(key, u, h, v - 0.5, w, high, deep, color);
    };
    let clear = Site { point: s.point, block: &block, ground: s.ground, frame: s.frame, glaze: s.glaze };
    stone_posts(b, e, &clear);
    // Their feet reach the pavement.
    for side in [-1., 1.] {
        block(Mat::BASE, side * (e.width / 2. - 0.17), -0.15, -e.length / 2. + 0.2, 0.4, 0.3, 0.46, 0xb3b0a9);
    }
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if WEB_LOOK || b.course.line.code != "K8" || id != "824" || upper.hall.windows.is_some() {
        return;
    }
    let mut room = Room::new(b, upper);
    // The round desk beside the gates, and the way down with its guide panels.
    room.reserve(Right, [-2., 2.3]);
    for face in [Left, Right] {
        room.reserve(face, [-30., -7.6]);
    }
    // 38029.
    if let Some(s) = room.slot(Left, -1.65, 0.8) {
        s.cabinet(0x34459a, "#1f7a55", "보증금 환급");
    }
    // 38025. Between the extinguisher and the staff room.
    if let Some(s) = room.slot(Right, 14., 2.2) {
        umbrella_corner(&s);
    }
    // 38026. A little closer together, or the flower shop would leave no room.
    if let Some(s) = room.slot(Right, 3.4, 1.95) {
        for u in [-0.8, -0.44, 0.18, 0.8] {
            s.phone(u, 0xaeb3b5);
        }
    }
    // 38034. The shop takes the left wall.
    if let Some(s) = room.slot(End, 0., 3.2) {
        notices(&s);
    }
}
/// A steel box with a sloping lid for the sand, and the blue machine that
/// wraps wet umbrellas on its red mat.
fn umbrella_corner(s: &Spot) {
    s.block(Mat::STEEL, [-0.5, 0.14, 0.02], [1.1, 0.28, 0.62], 0xb4b8b9);
    let rim = [[0.28, 0.02], [0.8, 0.02], [0.8, 0.16], [0.28, 0.64]];
    let on = |u: f64, [h, out]: [f64; 2]| s.point(u, h, out);
    for (pair, color) in rim[1..].windows(2).zip([0xb4b8b9, 0xdfe3e4]) {
        super::k7_survey::both(s.b, Mat::STEEL, [on(-1.05, pair[0]), on(0.05, pair[0]), on(0.05, pair[1]), on(-1.05, pair[1])], color);
    }
    for u in [-1.05, 0.05] {
        super::k7_survey::both(s.b, Mat::STEEL, rim.map(|p| on(u, p)), 0xb4b8b9);
    }
    s.block(Mat::PAINT, [0.62, 0.006, 0.], [0.9, 0.012, 0.95], 0x8d2f2c);
    s.block(Mat::PAINT, [0.62, 0.56, 0.06], [0.8, 1.1, 0.46], 0x2b6cc4);
    let head = print(s.b, "Line 8 umbrella covers", 384., 96., 1.02, |p| {
        rect(p, "#f3f3ef", 0., 0., 384., 96.);
        write(p, "우산 비닐 포장기", 192., 50., 40., 360., "#c4452c", 700);
    });
    s.block(Mat::PAINT, [0.62, 1.2, 0.06], [0.8, 0.18, 0.46], 0xf3f3ef);
    s.face(head, [0.62, 1.2, 0.524], [0.72, 0.18]);
    for u in [0.42, 0.82] {
        s.block(Mat::RUBBER, [u, 1.02, 0.52], [0.16, 0.05, 0.008], 0x1f2f4c);
    }
}
/// Printed sheets in a row of steel frames.
fn notices(s: &Spot) {
    for (u, wide, color) in [(-1.1, 0.82, 0xc9674a), (-0.24, 0.62, 0x5f6f94), (0.44, 0.56, 0x7f9c86), (1.12, 0.62, 0xd9d6cb)] {
        s.block(Mat::STEEL, [u, 1.5, 0.], [wide, 1.16, 0.03], 0x9a9fa1);
        s.block(Mat::BASE, [u, 1.5, 0.03], [wide - 0.08, 1.08, 0.004], 0xeeece5);
        s.block(Mat::BASE, [u, 1.66, 0.034], [wide - 0.16, 0.66, 0.003], color);
        for h in [1.24, 1.16, 1.08] {
            s.block(Mat::BASE, [u, h, 0.034], [wide - 0.24, 0.02, 0.003], 0x6a6e70);
        }
    }
}
