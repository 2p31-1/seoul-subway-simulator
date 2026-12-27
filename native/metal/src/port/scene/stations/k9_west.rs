//! What stands along the walls of the ticket halls of Line 9 from Deungchon to
//! Saetgang. The walls of k1n_survey.rs say where there is room, the machines
//! that these halls share with the stations before them are in k9_survey.rs.
//! Colours and kinds of things are read off the photographs named at each
//! piece. Where a piece stands and how large it is are estimates. The words and
//! pictures are our own.
use super::hall_fittings::print;
use super::k1n_survey::Face::*;
use super::k1n_survey::{Room, Spot};
use super::k9_survey::{adjuster, cash, lockers, old_adjuster, ours, phones, photo_booth, salt_bin, stand};
use super::line2_halls::Upper;
use crate::js;
use crate::material::Mat;
use crate::scene::concourse::{rect, write};
use crate::scene::geometry::Batch;
use crate::scene::subway_entrances::Entrance;

/// The left pier of these exits leans and the posts behind lean with it:
/// 30232, 32386 and 33830 at Sinmokdong, 26178, 29979 and 33666 at Saetgang.
/// The other exits of both have not been photographed.
pub fn leans(e: &Entrance) -> bool {
    matches!(e.station, "신목동" | "샛강" | "신반포") && e.exit == "1"
}
/// The side of the leaning pier, positive to the left of somebody who goes in. At the first exit
/// of Sinbanpo it stands by the road on the right (4653, 32345).
pub fn leaning_side(e: &Entrance) -> f64 {
    if e.station == "신반포" { -1. } else { 1. }
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || upper.hall.windows.is_some() {
        return;
    }
    let build = match id {
        "909" => deungchon,
        "910" => yeomchang,
        "911" => sinmokdong,
        "912" => seonyudo,
        "913" => dangsan,
        "914" => assembly,
        "915" => yeouido,
        "916" => saetgang,
        _ => return,
    };
    let mut room = Room::new(b, upper);
    // The safety office beside the gates (nine_desk.rs).
    room.reserve(Right, [0.4, 4.75]);
    // Beside the way down nobody could reach them.
    for face in [Left, Right] {
        room.reserve(face, [-60., -7.2]);
    }
    build(&mut room);
}
// The first piece of the left wall stands at its near end, the next at the far
// one, so that a third finds room between them. The end wall is taken at
// Seonyudo, Yeouido and Saetgang (nine_beds).
fn deungchon(room: &mut Room) {
    // 39312.
    stand(room, Left, -1.65, 0.82, old_adjuster);
}
fn yeomchang(room: &mut Room) {
    // 39307.
    stand(room, Left, -1.65, 0.82, old_adjuster);
    // Cash, pictures and lockers in one row (30235, 39303).
    stand(room, Left, 12., 0.84, cash);
    stand(room, Left, 17., 1.7, lockers);
    stand(room, Left, 14., 1.5, photo_booth);
    // 39304, 39302.
    stand(room, End, -3., 1., phones);
    stand(room, End, 3., 0.84, |s| s.cabinet(0xdfe3e6, "#2c5a94", "무인민원발급기"));
    // 35216.
    if let Some(s) = room.slot(End, 0., 2.) {
        s.shop(2., "#2a6a58", "편의점", 0x9da3a6);
    }
}
fn sinmokdong(room: &mut Room) {
    // 39296.
    stand(room, Left, -1.65, 0.82, old_adjuster);
    // 39295, 32388.
    stand(room, Left, 12., 1.7, lockers);
    stand(room, Left, 13.8, 0.84, cash);
    // 35215.
    if let Some(s) = room.slot(Left, 17., 2.2) {
        s.shop(2.2, "#4a3f86", "편의점", 0x9da3a6);
    }
    // 39294, 39292.
    stand(room, End, -3., 1., phones);
    stand(room, End, 3., 1.2, salt_bin);
}
fn seonyudo(room: &mut Room) {
    // 39286.
    stand(room, Left, -1.65, 0.82, old_adjuster);
    // One row, clear of the stone cubes by the end wall (39282).
    stand(room, Left, 12., 1.5, photo_booth);
    stand(room, Left, 13.9, 0.84, cash);
    stand(room, Left, 15.2, 1.7, lockers);
}
fn dangsan(room: &mut Room) {
    // Shops under blue boards (24165, 40920, 40924): 24166 and 40915, 24168.
    if let Some(s) = room.slot(Left, 12., 2.4) {
        s.shop(2.4, "#c43a3a", "약국", 0x2a5f9e);
    }
    if let Some(s) = room.slot(Left, 17., 2.4) {
        s.shop(2.4, "#2b56a8", "뽑기 나라", 0x2a5f9e);
    }
    // 40921, 40922, 40923.
    stand(room, End, -3., 2.8, chips);
    // 24169.
    stand(room, End, 3., 1.2, salt_bin);
}
fn assembly(room: &mut Room) {
    // 39276.
    stand(room, Left, -1.65, 0.82, old_adjuster);
    // 39275, 39273.
    stand(room, Left, 12., 1.5, photo_booth);
    stand(room, Left, 17., 1.7, lockers);
    stand(room, Left, 14., 0.84, cash);
    // 39274.
    stand(room, End, -3., 0.6, telephone);
    // The shop with the blue frame by the gates (32379, 33826).
    if let Some(s) = room.slot(End, 3., 2.2) {
        s.shop(2.2, "#1f5fa8", "매점", 0x1f5fa8);
    }
}
fn yeouido(room: &mut Room) {
    // 40890, 40891, 40894, 40895.
    stand(room, Left, 12., SCREEN_WALL, screen_wall);
    // 40890.
    stand(room, Left, 17., 0.84, cash);
}
fn saetgang(room: &mut Room) {
    // 38522.
    stand(room, Left, -1.65, 0.82, adjuster);
    // 35060.
    if let Some(s) = room.slot(Left, 12., 2.2) {
        s.shop(2.2, "#1c6f86", "편의점", 0x3a4448);
    }
    // 38515, 38517.
    stand(room, Left, 17., 1.7, lockers);
    stand(room, Left, 14.5, 1., phones);
    // 38516.
    stand(room, Right, -1.4, 1.2, salt_bin);
}

/// One telephone on a post under a lit cube (39274).
fn telephone(s: &Spot) {
    let cube = print(s.b, "Line 9 one telephone cube", 128., 128., 1.15, |p| {
        rect(p, "#2f3236", 0., 0., 128., 128.);
        rect(p, "#f4f6f6", 50., 30., 14., 68.);
        rect(p, "#f4f6f6", 62., 30., 18., 18.);
        rect(p, "#f4f6f6", 62., 80., 18., 18.);
    });
    let grey = 0x77787a;
    s.block(Mat::PAINT, [0., 0.03, 0.02], [0.3, 0.06, 0.36], grey);
    s.block(Mat::PAINT, [0., 0.85, 0.05], [0.16, 1.7, 0.1], grey);
    s.block(Mat::PAINT, [0., 1.02, 0.12], [0.52, 0.05, 0.3], grey);
    s.block(Mat::PAINT, [0., 1.7, 0.05], [0.5, 0.05, 0.3], grey);
    s.block(Mat::PAINT, [0., 1.36, 0.15], [0.3, 0.46, 0.14], 0x5d6266);
    s.block(Mat::RUBBER, [-0.09, 1.38, 0.29], [0.06, 0.28, 0.05], 0x22262a);
    s.block(Mat::STEEL, [0.05, 1.42, 0.29], [0.13, 0.15, 0.01], 0xc3c8ca);
    s.block(Mat::PAINT, [0., 1.84, 0.05], [0.1, 0.26, 0.08], grey);
    s.block(Mat::PAINT, [0., 2.05, 0.02], [0.22, 0.22, 0.22], 0x2f3236);
    s.face(cube, [0., 2.05, 0.245], [0.21, 0.21]);
}
/// Broken tiles, pale at the edges and blue and green across the middle. The
/// wall at Dangsan shows trees in these colours (40923), ours drifts of them.
fn chips(s: &Spot) {
    let key = print(s.b, "Line 9 broken tiles", 1120., 760., 0.95, |p| {
        rect(p, "#c3c0b6", 0., 0., 1120., 760.);
        for row in 0..38 {
            for col in 0..56 {
                let (i, j) = (f64::from(col), f64::from(row));
                let k = (col * 7 + row * 11 + col * row % 5) % 6;
                let mid = 17. + 5. * js::sin(i * 0.21) + 2. * js::sin(i * 0.67 + 1.);
                let deep = 7. + 2.5 * js::sin(i * 0.33 + 2.);
                let away = js::abs(j - mid) / deep;
                let color = if away < 0.55 {
                    ["#3f6f86", "#4a7f63", "#2f5f7a", "#6a9471", "#3f7f8e", "#58865a"][k as usize]
                } else if away < 1. && k % 2 == 0 {
                    ["#7fa3a4", "#8fae8e", "#93aeb4"][(k / 2) as usize]
                } else {
                    ["#efece2", "#e6e2d6", "#f4f1e9", "#e9e6dd", "#dedacd", "#f0ede4"][k as usize]
                };
                let shift = f64::from((col * 3 + row * 5) % 4);
                rect(p, color, i * 20. + shift * 0.6, j * 20. + (3. - shift) * 0.5, 16.5 + shift * 0.5, 17.);
            }
        }
    });
    s.block(Mat::PAINT, [0., 1.4, 0.], [2.8, 1.94, 0.03], 0xc3c0b6);
    s.face(key, [0., 1.4, 0.034], [2.76, 1.87]);
}
const SCREEN_WALL: f64 = 3.6;
/// Bronze boards with a great screen, and stone cubes with timber lids before
/// them (40894, 40895).
fn screen_wall(s: &Spot) {
    let view = print(s.b, "Line 9 city screen", 896., 512., 1.15, |p| {
        rect(p, "#bfe3f0", 0., 0., 896., 512.);
        for i in 0..14 {
            let x = f64::from(i) * 64.;
            let high = 90. + f64::from(i * 37 % 110);
            rect(p, ["#8fb9cf", "#a4c9d8", "#7fabc4"][(i % 3) as usize], x, 380. - high, 56., high);
        }
        rect(p, "#8cbf7a", 0., 380., 896., 132.);
        rect(p, "#f7fafa", 60., 40., 776., 110.);
        write(p, "우리 동네 소식", 448., 97., 76., 740., "#24507a", 700);
    });
    let words = print(s.b, "Line 9 city screen words", 384., 512., 1.05, |p| {
        rect(p, "#8f6f4c", 0., 0., 384., 512.);
        write(p, "생활 정보 화면", 192., 60., 46., 350., "#fff6e2", 700);
        for i in 0..9 {
            rect(p, "#d9c7a8", 24., 130. + f64::from(i) * 34., 330. - f64::from(i * 53 % 90), 9.);
        }
    });
    s.block(Mat::PAINT, [0., 1.3, 0.], [SCREEN_WALL, 2.6, 0.04], 0x8f6f4c);
    s.block(Mat::STEEL, [0., 0.08, 0.04], [SCREEN_WALL, 0.16, 0.01], 0xa9acad);
    for k in [-0.9, 0., 0.9] {
        s.block(Mat::RUBBER, [k, 1.38, 0.04], [0.012, 2.44, 0.002], 0x3f3224);
    }
    s.block(Mat::PAINT, [-0.72, 1.55, 0.04], [1.96, 1.18, 0.08], 0x17191b);
    s.face(view, [-0.72, 1.55, 0.124], [1.8, 1.0286]);
    s.face(words, [0.9, 1.6, 0.046], [0.84, 1.12]);
    for k in [-1.35, -0.45, 0.45, 1.35] {
        s.block(Mat::BASE, [k, 0.18, 0.3], [0.38, 0.36, 0.38], 0xb1b0aa);
        s.block(Mat::BASE, [k, 0.39, 0.28], [0.42, 0.06, 0.42], 0xa8683a);
    }
}
