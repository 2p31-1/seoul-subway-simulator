//! What sets the ticket halls of Line 1 between Yangju and Yeoncheon apart, and
//! the brick front of exit 3 of Dobong. The walls of k1n_survey.rs say where
//! there is room. Colours and kinds of things are read off the photographs named
//! at each piece. Where a piece stands and how large it is are estimates. The
//! words and pictures are our own.
use super::exit_form::Site;
use super::hall_fittings::print;
use super::k1n_survey::Face::*;
use super::k1n_survey::{Room, Spot, brick};
use super::line2_halls::Upper;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{Wall, finish_materials};
use crate::scene::subway_entrances::Entrance;

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if WEB_LOOK || !b.course.line.code.starts_with("K1") || upper.hall.windows.is_some() {
        return;
    }
    let build = match id {
        "107" => yangju,
        "106" => deokgye,
        "105" => deokjeong,
        "104" => jihaeng,
        "103" => dongducheon_jungang,
        "102" => bosan,
        "101" => dongducheon,
        "100" => soyosan,
        "100-1" => cheongsan,
        "100-2" => jeongok,
        "100-3" => yeoncheon,
        _ => return,
    };
    finish_materials(&b.kit);
    build(&mut Room::new(b, upper));
    if id == "102" {
        let hall = upper.hall;
        let st = b.course.nearest(hall.track_d(hall.gate));
        let lane = crate::scene::concourse::wide_gate(&b.course, st, hall);
        let [[a, z], [l, r]] = bosan_studs(hall.gate, lane);
        let y = hall.y + 0.012;
        b.sweep(Mat::BUMPS, a, z, &[P(l, y), P(r, y)], crate::scene::platform_finish::TACTILE_TINT, 0.3, 3.2);
    }
}

// 32210. The short transverse studded pad just before entry. Estimate
// two tiles across, flush with the existing ribs beginning at gate + 0.9.
// The separate branch further out is visible only in part.
fn bosan_studs(gate: f64, lane: f64) -> [[f64; 2]; 2] {
    [[gate + 0.6, gate + 0.9], [lane - 0.3, lane + 0.3]]
}

#[cfg(test)]
#[test]
fn bosan_studs_join_the_guide_inside_the_wide_gate() {
    for (gate, lane) in [(243.5, 1.75), (-481.7, -2.3)] {
        let [[a, z], [l, r]] = bosan_studs(gate, lane);
        assert_eq!(z, gate + 0.9);
        assert!((z - a - 0.3).abs() < 1e-8 && (r - l - 0.6).abs() < 1e-8);
        assert!(l < lane - 0.15 && r > lane + 0.15);
        // Centres are 1.36 m apart. Reserve 0.20 m for either housing.
        assert!(l > lane - 0.68 + 0.20 && r < lane + 0.68 - 0.20);
    }
}

/// Yangju.
fn yangju(room: &mut Room) {
    // 38879.
    room.adjuster(Left, -1.65);
    // 38877.
    room.vending(Left, 1.6, &[0x3a3f44]);
    // The visitor centre behind a brown frame (38876).
    if let Some(s) = room.slot(Left, 13.6, 3.) {
        front(room.b, &s, 3., 0x7a4a34, "#7a4a34", "관광안내소", 0xcaa77a);
    }
    // 38877.
    if let Some(s) = room.slot(Right, 1.5, 1.2) {
        s.doorway(0xb9bec0, "화장실");
    }
    // White over magenta (38875).
    if let Some(s) = room.slot(End, -0.6, 0.84) {
        s.cabinet(0xe6e8e8, "#2b2f33", "무인 민원발급기");
        s.block(Mat::PAINT, [0., 0.44, 0.56], [0.74, 0.66, 0.014], 0xc02c74);
    }
}
/// Deokgye.
fn deokgye(room: &mut Room) {
    // 38887.
    room.adjuster(Left, -1.65);
    // The shop and the estate agent behind milky green panes (35129).
    if let Some(s) = room.slot(Left, 12.9, 1.9) {
        s.shop(1.9, "#2f63b0", "편의점", 0xb1b6b8);
    }
    if let Some(s) = room.slot(Left, 14.8, 1.4) {
        front(room.b, &s, 1.4, 0xb4babc, "#2a2d30", "부동산", 0xb5d3bd);
    }
    // A white machine and a black one (30098).
    room.vending(Right, 2.05, &[0xe2e5e6, 0x2c3034]);
    // The grey door beside the shop (35129).
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(0x8d9396, "화장실");
    }
    // Two benches under a long case (38885).
    if let Some(s) = room.slot(End, 0., 3.) {
        s.bench(2.9);
        case(room.b, &s, 0x6d7376, 4);
    }
}
/// Deokjeong.
fn deokjeong(room: &mut Room) {
    // 38894.
    room.adjuster(Left, -1.65);
    // Blue all over (38892).
    if let Some(s) = room.slot(Left, 1.6, 0.84) {
        s.cabinet(0x2f6fc0, "#24428c", "무인 민원발급기");
    }
    // 30102, 38891.
    if let Some(s) = room.slot(Left, 13.6, 2.5) {
        library(room.b, &s, true);
    }
    // 30102, 38893.
    room.vending(Right, 2.05, &[0xd9762c, 0xe6d23c]);
    // 38893.
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(0x7f8f86, "수유방");
    }
    // 30102.
    if let Some(s) = room.slot(End, 0., 1.9) {
        s.bench(1.8);
    }
}
/// Jihaeng.
fn jihaeng(room: &mut Room) {
    // 38903.
    room.adjuster(Left, -1.65);
    // 38898.
    room.vending(Left, 1.6, &[0xe4e6e5]);
    // The shop without staff under a dark board (38901).
    if let Some(s) = room.slot(Left, 13.6, 3.) {
        s.shop(3., "#3f4347", "무인 매점", 0xaeb3b5);
    }
    // 38902.
    if let Some(s) = room.slot(Right, 2.05, 2.5) {
        library(room.b, &s, false);
    }
    // The glass door of the office (38899).
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(0xa9b8b2, "역무실");
    }
    // Maps under a blue head (38900).
    if let Some(s) = room.slot(End, 0., 1.6) {
        s.plan(1.6);
    }
}
/// Dongducheon Jungang.
fn dongducheon_jungang(room: &mut Room) {
    // 38907.
    room.adjuster(Left, -1.65);
    // 35132.
    room.vending(Left, 1.6, &[0xd3da62]);
    // 35133.
    if let Some(s) = room.slot(Left, 13.6, 3.) {
        s.shop(3., "#3f4347", "편의점", 0x6f9a86);
    }
    // Cream doors in a dark case (35133, 38906), the yellow door beside them (35133).
    if let Some(s) = room.slot(Right, 1.7, 1.8) {
        s.lockers(0xe6e4cf);
    }
    if let Some(s) = room.slot(Right, 3.4, 1.2) {
        s.doorway(0xe3dc8f, "수유방");
    }
    // 32207.
    if let Some(s) = room.slot(End, 0., 0.7) {
        notices(room.b, &s, 1, 0x24509a);
    }
}
/// Bosan.
fn bosan(room: &mut Room) {
    // A darker course in the pale panels (30110, 32211, 38911, 38912).
    let &mut Room { b, y, a, z, left, right, .. } = room;
    for (x, s) in [(left, 1.), (right, -1.)] {
        b.sweep(Mat::BASE, a, z, &[P(x + s * 0.006, y + 1.3), P(x + s * 0.006, y + 1.52)], 0xabaeae, 1., 3.2);
    }
    // 38912.
    room.adjuster(Left, -1.65);
    // Cream panes in steel (38909).
    if let Some(s) = room.slot(Left, 13.6, 3.) {
        front(room.b, &s, 3., 0x9aa0a2, "#24428c", "수유방", 0xefebcd);
    }
    // 30110.
    if let Some(s) = room.slot(Right, 1.5, 1.2) {
        s.doorway(0xb4babc, "여행안내소");
    }
    // 38911.
    if let Some(s) = room.slot(End, 0., 0.5) {
        s.phone(0., 0xb1b6b8);
    }
}
/// Dongducheon.
fn dongducheon(room: &mut Room) {
    // 36607.
    room.adjuster(Left, -1.65);
    // 33281.
    if let Some(s) = room.slot(Left, 1.6, 0.9) {
        s.timetable("#8fd32f");
    }
    // 29397, 34771.
    if let Some(s) = room.slot(Left, 14.5, 4.4) {
        s.shop(4.4, "#2a2522", "편의점", 0x3a3e42);
    }
    // 36606.
    room.vending(Right, 2.05, &[0xe2e5e6, 0xe8dc8a]);
    // 36604.
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(0xb4babc, "화장실");
    }
    // A blue blind behind the window of the staff, and the bench (36603, 36608).
    if let Some(s) = room.slot(End, -1., 2.2) {
        desk(room.b, &s, "역무실", 0x2456c4);
    }
    if let Some(s) = room.slot(End, 1.2, 1.9) {
        s.bench(1.8);
    }
}
/// Soyosan.
fn soyosan(room: &mut Room) {
    // 36060.
    room.adjuster(Left, -1.65);
    // Orange and yellow on both sides of the toilets (36058).
    room.vending(Left, 1.6, &[0xd9643a]);
    room.vending(Left, 12.6, &[0xe6d97a]);
    // Two boards in blue frames (36058, 36060).
    if let Some(s) = room.slot(Left, 14.4, 1.4) {
        notices(room.b, &s, 2, 0x2a5fb0);
    }
    // The ticket window with a black shelf (25312, 29243, 36057).
    if let Some(s) = room.slot(Right, 1.9, 2.2) {
        desk(room.b, &s, "표 사는 곳", 0xb9cdd6);
    }
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(0x8d9396, "화장실");
    }
    // 36056, 36057.
    if let Some(s) = room.slot(End, 0., 0.5) {
        defibrillator(room.b, &s);
    }
}
/// Cheongsan. The brown ceiling is in concourse.json.
fn cheongsan(room: &mut Room) {
    // 36641.
    room.adjuster(Left, -1.65);
    // 23682, 36639.
    if let Some(s) = room.slot(Left, 13.6, 3.4) {
        toilets(room.b, &s);
    }
    // 23681; 36638.
    if let Some(s) = room.slot(Right, 1.5, 1.2) {
        s.doorway(0xb4babc, "역무실");
    }
    if let Some(s) = room.slot(Right, 3.2, 1.2) {
        s.doorway(0x3f4a48, "수유방");
    }
    // Five white sheets in a black case (23680, 36637).
    if let Some(s) = room.slot(End, 0., 2.6) {
        case(room.b, &s, 0x2a2d30, 5);
    }
}
/// Jeongok.
fn jeongok(room: &mut Room) {
    // Blocks of light and dark stone below the white wall of the offices
    // (26097, 36630, 36631, 36632).
    let &mut Room { b, y, z, gate, right, .. } = room;
    let mut d = gate + 0.75;
    let mut i = 0;
    while d < z - 0.1 {
        let to = js::min(d + [0.62, 0.3, 0.75, 0.42, 0.66][i % 5], z);
        for row in 0..3 {
            let color = [0x9b9d9b, 0x5a5d60, 0x8a8d8c, 0x4c4f52, 0x9b9d9b, 0x74787a, 0x5a5d60][(i * 3 + row * 5) % 7];
            let low = y + 0.13 + row as f64 * 0.72;
            b.sweep(Mat::BASE, d, to, &[P(right - 0.006, low), P(right - 0.006, low + 0.712)], color, 1., 3.2);
        }
        d = to;
        i += 1;
    }
    // 36634.
    room.adjuster(Left, -1.65);
    // 36631.
    room.vending(Left, 1.6, &[0xe4e6e5]);
    // The case and the double rail along the white wall (34781, 36629, 36634).
    if let Some(s) = room.slot(Left, 14.2, 4.2) {
        case(room.b, &s, 0x4a4e52, 3);
        rail(&s, 4.1);
    }
    // 26097, 36630; 36631.
    if let Some(s) = room.slot(Right, 1.9, 2.2) {
        front(room.b, &s, 2.2, 0xb4babc, "#e9ebea", "역무실", 0xe3e6e4);
    }
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(0x9fb0a8, "수유방");
    }
    // 26097. 어귀 사이가 트여 있으면 반대쪽 개찰구 안의 벽에 둔다.
    if let Some(s) = room.slot(End, 0., 3.).or_else(|| room.slot(Right, 16.2, 3.)) {
        s.bench(1.8);
        rail(&s, 2.9);
    }
}
/// Yeoncheon.
fn yeoncheon(room: &mut Room) {
    // Polished black stone round the ticket machines (18872, 34776, 36623).
    let &mut Room { b, y, z, gate, left, right, .. } = room;
    let (key, pitch) = (Wall::Granite.material(), Wall::Granite.pitch());
    b.sweep(key, gate + 0.75, z, &[P(right - 0.012, y + 0.13), P(right - 0.012, y + 2.5)], 0x3a3b3f, pitch, 3.2);
    // Grey stone along the foot of the other wall (18872, 29401, 36624).
    b.sweep(key, gate + 0.75, z, &[P(left + 0.012, y + 0.13), P(left + 0.012, y + 1.05)], 0xa3a5a6, pitch, 3.2);
    // 34776; 36623.
    if let Some(s) = room.slot(Right, 1.9, 2.2) {
        desk(room.b, &s, "교통약자 우선창구", 0x59636a);
    }
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(0xa9b8b2, "역무실");
    }
    // The waiting room behind dark glass (36625).
    if let Some(s) = room.slot(Left, 14.5, 4.4) {
        front(room.b, &s, 4.4, 0xc3c8ca, "#e9ebea", "고객대기실", 0x33424c);
    }
    // 36622.
    if let Some(s) = room.slot(End, 0., 2.1) {
        notices(room.b, &s, 3, 0x3f4347);
    }
}

/// The front of a room: panes in a frame, a glass door in the middle and a board
/// over it. `shade` is what shows behind the glass.
fn front(b: &Batch, s: &Spot, wide: f64, frame: u32, board: &str, text: &str, shade: u32) {
    let ink = if board == "#e9ebea" { "#24303a" } else { "#fff" };
    let title = print(b, &format!("Line 1 room {text}"), 1024., 160., 1.05, |p| {
        rect(p, board, 0., 0., 1024., 160.);
        write(p, text, 512., 82., 88., 940., ink, 700);
    });
    s.block(Mat::PAINT, [0., 1.09, 0.], [wide - 0.02, 2.18, 0.02], shade);
    s.block(Mat::GLASS, [0., 1.09, 0.11], [wide - 0.06, 2.14, 0.012], 0xdfeaec);
    s.block(Mat::PAINT, [0., 2.36, 0.], [wide, 0.4, 0.22], frame);
    let long = js::min(wide - 0.1, 2.2);
    s.face(title, [0., 2.36, 0.226], [long, long * 0.156]);
    s.block(Mat::PAINT, [0., 0.05, 0.08], [wide, 0.1, 0.08], frame);
    let door = js::min(0.52, wide / 2. - 0.2);
    for u in [wide / 2. - 0.05, door] {
        for k in [-1., 1.] {
            s.block(Mat::PAINT, [k * u, 1.08, 0.07], [0.08, 2.16, 0.1], frame);
        }
    }
    for k in [-1., 1.] {
        s.block(Mat::STEEL, [k * 0.09, 1.05, 0.124], [0.03, 0.5, 0.04], 0xb4b9bb);
    }
}
/// A window of the staff in a steel frame, over a deep black shelf.
pub(super) fn desk(b: &Batch, s: &Spot, text: &str, pane: u32) {
    let title = print(b, &format!("Line 1 window {text}"), 768., 128., 1.05, |p| {
        rect(p, "#24428c", 0., 0., 768., 128.);
        write(p, text, 384., 66., 68., 720., "#fff", 700);
    });
    s.block(Mat::STEEL, [0., 1.62, 0.], [2.1, 1.14, 0.04], 0xb4b9bb);
    s.block(Mat::PAINT, [0., 1.62, 0.04], [1.98, 1.02, 0.01], pane);
    s.block(Mat::STEEL, [0., 1.62, 0.05], [0.04, 1.02, 0.02], 0xb4b9bb);
    s.block(Mat::PAINT, [0., 1., 0.], [2.16, 0.12, 0.42], 0x1d1f22);
    s.block(Mat::PAINT, [0., 2.42, 0.], [1.72, 0.32, 0.1], 0x24303f);
    s.face(title, [0., 2.42, 0.106], [1.68, 0.28]);
}
/// The machine that lends books, 2.5 m wide. The dark one has a white desk at its
/// right end and green letters on top (30102, 38891), the cream one five rows of
/// books between green lines (38902).
pub(super) fn library(b: &Batch, s: &Spot, dark: bool) {
    let name = if dark { "무인 도서관" } else { "스마트 도서관" };
    let title = print(b, &format!("Line 1 books {name}"), 1024., 160., 1.4, |p| {
        rect(p, if dark { "#1c1f21" } else { "#e4dfd0" }, 0., 0., 1024., 160.);
        write(p, name, 512., 82., 104., 960., if dark { "#7de08a" } else { "#2a2d30" }, 700);
    });
    let screen = print(b, "Line 1 books screen", 256., 512., 1.2, |p| {
        rect(p, "#d9eef3", 0., 0., 256., 512.);
        rect(p, "#2f8fb8", 0., 0., 256., 70.);
        write(p, "책 빌리기", 128., 37., 40., 230., "#fff", 700);
        for i in 0..12 {
            let color = ["#c94b3f", "#4a83b8", "#e2b13c", "#5c9a63"][(i * 3 % 4) as usize];
            rect(p, color, 20. + f64::from(i % 3) * 76., 92. + f64::from(i / 3) * 100., 62., 82.);
        }
    });
    let books = print(b, "Line 1 books spines", 512., 128., 0.95, |p| {
        rect(p, "#1b1f22", 0., 0., 512., 128.);
        for i in 0..32 {
            let k = (i * 7 % 6) as usize;
            let color = ["#46606a", "#7d5a48", "#51704f", "#8a8574", "#39475f", "#6a3f42"][k];
            let high = 84. + (k * 11 % 30) as f64;
            rect(p, color, 4. + f64::from(i) * 16., 126. - high, 13., high);
        }
    });
    let case = if dark { 0x45494c } else { 0xe9e6da };
    s.block(Mat::PAINT, [0., 1., 0.], [2.44, 1.94, 0.68], case);
    s.block(Mat::PAINT, [0., 2.13, 0.3], [1.96, 0.32, 0.08], 0x24282a);
    s.face(title, [0., 2.13, 0.386], [1.92, 0.3]);
    if dark {
        s.face(screen, [-0.82, 1.18, 0.686], [0.56, 1.12]);
        s.block(Mat::RUBBER, [-0.02, 1.16, 0.68], [0.3, 1.2, 0.01], 0x17191b);
        s.block(Mat::PAINT, [0.76, 1., 0.68], [0.84, 1.86, 0.02], 0xe4e6e6);
        s.block(Mat::LAMP, [0.32, 1., 0.68], [0.02, 1.86, 0.03], 0x8fe0b0);
        s.block(Mat::LIGHT, [0.76, 1.42, 0.7], [0.5, 0.32, 0.01], 0xa8dfe0);
        s.block(Mat::RUBBER, [0.76, 1.04, 0.7], [0.5, 0.26, 0.01], 0x2a2d30);
        return;
    }
    s.face(screen, [-0.78, 1.3, 0.686], [0.42, 0.84]);
    s.block(Mat::PAINT, [0.44, 0.98, 0.68], [1.46, 1.84, 0.01], 0x4fae4e);
    s.block(Mat::PAINT, [0.44, 0.98, 0.69], [1.4, 1.78, 0.01], case);
    for i in 0..5 {
        s.face(books, [0.44, 0.27 + f64::from(i) * 0.355, 0.706], [1.24, 0.27]);
    }
}
/// Standing boards 0.66 m apart, each with a head in the colour of its frame.
pub(super) fn notices(b: &Batch, s: &Spot, count: i32, frame: u32) {
    let key = print(b, "Line 1 notices", 256., 640., 1., |p| {
        rect(p, "#7d8287", 0., 0., 256., 640.);
        for (x, y, w, h, color) in [(24., 30., 208., 210., "#f4f1e6"), (24., 262., 98., 140., "#e8d27a"), (134., 262., 98., 140., "#dfe8ee")] {
            rect(p, color, x, y, w, h);
        }
        rect(p, "#c9574a", 40., 48., 176., 40.);
        for i in 0..6 {
            rect(p, "#8a9096", 40., 110. + f64::from(i) * 20., 176. - f64::from(i % 3) * 30., 7.);
        }
    });
    let title = print(b, "Line 1 notices head", 256., 64., 1.05, |p| {
        rect(p, "#24303f", 0., 0., 256., 64.);
        write(p, "알림판", 128., 33., 38., 230., "#fff", 700);
    });
    for i in 0..count {
        let u = (f64::from(i) - f64::from(count - 1) / 2.) * 0.66;
        s.block(Mat::PAINT, [u, 0.92, 0.1], [0.62, 1.8, 0.1], frame);
        s.block(Mat::PAINT, [u, 0.02, 0.02], [0.6, 0.04, 0.4], 0x3a3e42);
        s.face(title, [u, 1.71, 0.206], [0.54, 0.135]);
        s.face(key, [u, 0.99, 0.206], [0.5, 1.25]);
    }
}
/// White sheets side by side in a flat case on the wall.
pub(super) fn case(b: &Batch, s: &Spot, frame: u32, count: i32) {
    let title = print(b, "Line 1 case head", 512., 64., 1.05, |p| {
        rect(p, "#4a4e52", 0., 0., 512., 64.);
        write(p, "알림판 Information", 256., 33., 36., 480., "#fff", 700);
    });
    let sheets = print(b, "Line 1 case sheets", 256., 384., 1., |p| {
        rect(p, "#eef1ee", 0., 0., 256., 384.);
        rect(p, "#cfe0dc", 18., 20., 220., 130.);
        for i in 0..8 {
            rect(p, "#aab2b4", 18., 176. + f64::from(i) * 24., 220. - f64::from(i % 3) * 40., 8.);
        }
    });
    let wide = f64::from(count) * 0.48;
    s.block(Mat::PAINT, [0., 1.6, 0.], [wide + 0.08, 0.92, 0.06], frame);
    s.face(title, [-wide / 2. + 0.42, 2., 0.066], [0.8, 0.1]);
    for i in 0..count {
        s.face(sheets, [(f64::from(i) - f64::from(count - 1) / 2.) * 0.48, 1.54, 0.066], [0.45, 0.675]);
    }
}
/// Two steel tubes, one for the hand of a child.
fn rail(s: &Spot, wide: f64) {
    for h in [0.66, 0.86] {
        s.block(Mat::STEEL, [0., h, 0.06], [wide, 0.036, 0.036], 0xb9bec0);
    }
    let n = js::round(wide / 1.2);
    for i in js::range(0., n + 1.) {
        s.block(Mat::STEEL, [(i / n - 0.5) * (wide - 0.1), 0.77, 0.], [0.03, 0.24, 0.07], 0xb9bec0);
    }
}
/// The white box beside the ticket window.
fn defibrillator(b: &Batch, s: &Spot) {
    let key = print(b, "Line 1 defibrillator", 256., 256., 1.05, |p| {
        rect(p, "#f3f4f3", 0., 0., 256., 256.);
        write(p, "AED", 128., 40., 52., 220., "#23272a", 700);
        rect(p, "#23272a", 40., 78., 176., 152.);
        rect(p, "#c9332f", 84., 124., 88., 66.);
    });
    s.block(Mat::PAINT, [0., 1.36, 0.], [0.42, 0.42, 0.2], 0xf1f2f1);
    s.block(Mat::PAINT, [0., 1.59, 0.06], [0.12, 0.04, 0.12], 0xc9332f);
    s.face(key, [0., 1.36, 0.206], [0.4, 0.4]);
}
/// Both toilets: a red upright board and a navy one beside doors in steel, white
/// tiles between them (23682, 36639). The figures are plain bars and discs.
fn toilets(b: &Batch, s: &Spot) {
    for (side, letter, back, words) in [(-1., "W", "#c9393d", "여자화장실"), (1., "M", "#1f2c55", "남자화장실")] {
        let board = print(b, &format!("Line 1 toilet {letter}"), 256., 1024., 1., |p| {
            rect(p, back, 0., 0., 256., 1024.);
            write(p, letter, 128., 200., 130., 200., "#fff", 700);
            rect(p, "#fff", 104., 500., 48., 48.);
            if side < 0. {
                for i in 0..5 {
                    let w = 64. + f64::from(i) * 22.;
                    rect(p, "#fff", 128. - w / 2., 566. + f64::from(i) * 46., w, 46.);
                }
            } else {
                rect(p, "#fff", 78., 566., 100., 200.);
            }
            rect(p, "#fff", 92., 766., 30., 170.);
            rect(p, "#fff", 134., 766., 30., 170.);
        });
        let title = print(b, &format!("Line 1 toilet {words}"), 512., 128., 1.1, |p| {
            rect(p, "#f1f3f2", 0., 0., 512., 128.);
            write(p, words, 256., 66., 66., 480., "#23272a", 700);
        });
        let (door, plate) = (side * 1.16, side * 0.42);
        s.block(Mat::STEEL, [door, 1.09, 0.], [1.02, 2.18, 0.03], 0xb4b9bb);
        s.block(Mat::PAINT, [door, 1.05, 0.03], [0.9, 2.1, 0.006], 0x9fa3a3);
        s.block(Mat::PAINT, [door, 2.36, 0.], [1.02, 0.3, 0.1], 0x24282b);
        s.face(title, [door, 2.36, 0.106], [0.98, 0.245]);
        s.block(Mat::PAINT, [plate, 1.29, 0.], [0.44, 2.44, 0.04], if side < 0. { 0xc9393d } else { 0x1f2c55 });
        s.face(board, [plate, 1.29, 0.046], [0.44, 1.76]);
    }
}

/// Exits whose board k1n_far.rs hangs itself.
pub fn named(e: &Entrance) -> bool {
    !WEB_LOOK && e.station == "도봉" && e.exit == "3"
}
/// Exit 3 of Dobong lies in the brick front of the building: a pale eave juts
/// out over the mouth, the blue board stands on it (3662, 21302). The wall
/// reaches as far as the paving beside the entrance.
pub fn exit(b: &Batch, e: &Entrance, s: &Site) {
    if !named(e) {
        return;
    }
    const EAVE: f64 = 2.9;
    let front = -e.length / 2.;
    let half = e.width / 2.;
    let [l, r] = [-half - js::min(e.apron[0], 1.4), half + js::min(e.apron[1], 1.4)];
    for [from, to] in [[l, -half - 0.02], [half + 0.02, r]] {
        if to - from < 0.2 {
            continue;
        }
        let low = js::min((s.ground)(from, front), (s.ground)(to, front));
        if low.is_finite() && low > -1.5 {
            brick(b, s, [from, to], [low, EAVE + 0.1], front + 0.1);
        }
    }
    brick(b, s, [l, r], [EAVE + 0.1, 4.], front + 0.1);
    let out = js::min(0.7, js::max(0.2, e.apron[2] - 0.2));
    (s.block)(Mat::BASE, 0., EAVE, front + 0.1 - out / 2., e.width + 0.04, 0.22, out, 0xcfcabd);
    let key = print(b, &format!("Seoul exit {}", e.node), 1024., 208., 1., |p| {
        rect(p, "#2456b0", 0., 0., 1024., 208.);
        write(p, "114", 100., 108., 62., 150., "#fff", 700);
        write(p, e.station, 330., 108., 120., 280., "#fff", 700);
        write(p, e.en, 590., 108., 56., 220., "#fff", 600);
        write(p, e.exit, 760., 108., 110., 90., "#fff", 700);
        write(p, "출입구", 906., 108., 58., 180., "#fff", 700);
    });
    (s.block)(Mat::PAINT, 0., EAVE + 0.5, front - 0.02, 2.36, 0.52, 0.16, 0x9aa3a8);
    (s.block)(key, 0., EAVE + 0.5, front - 0.106, 2.3, 0.467, 0.008, 0xffffff);
}
