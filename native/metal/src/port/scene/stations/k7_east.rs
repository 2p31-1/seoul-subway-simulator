//! Line 7 from Taereung to Junggok: parts found by comparing the stations with
//! their photographs. Numbers are photographs in the ledger. Pieces along the
//! walls of a hall are placed by `Room` in k7_survey.rs. Places and sizes are
//! estimates, words and pictures are our own.
use super::exit_form::{Site, TINTED};
use super::hall_crown::{Crown, crown_oval};
use super::hall_fittings::print;
use super::k7_survey::{Face::*, Room, Spot, both};
use super::line2_halls::Upper;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{Hall, rect, write};
use crate::scene::exit_shape::panes;
use crate::scene::geometry::*;
use crate::scene::subway_entrances::Entrance;

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if WEB_LOOK || b.course.line.code != "K7" || upper.hall.windows.is_some() {
        return;
    }
    match id {
        "717" => globe(b, upper),
        "720" => sangbong(&mut Room::new(b, upper)),
        "721" => myeonmok(&mut Room::new(b, upper)),
        "722" => sagajeong(&mut Room::new(b, upper)),
        "723" => yongmasan(&mut Room::new(b, upper)),
        _ => {}
    }
}

/// Sangbong.
fn sangbong(room: &mut Room) {
    // 36093.
    if let Some(s) = room.slot(End, 0., 1.2) {
        s.phone(-0.32);
        s.phone(0.32);
    }
    // Red photograph booth and blue cash machine (36099). 오른쪽 벽의 개찰구 안쪽은 석남행 계단이라 디딤판 위에
    // 섰다. 사진에는 옷 가게 옆의 넓은 바닥이라 개찰구 밖으로 옮긴다. 밖의 어느 벽인지는 추정이고, 둘이 나란히
    // 설 자리는 없어 왼쪽 벽 끝과 오른쪽 벽의 편의점 앞으로 나눈다.
    if let Some(s) = room.slot(Left, 16., 1.7) {
        s.photo_booth(0xc22a22, "#f3efe8");
    }
    if let Some(s) = room.slot(Right, 3.88, 0.9) {
        cash_machine(&s);
    }
    // 36101.
    if let Some(s) = room.slot(Left, -1.65, 0.8) {
        s.adjuster();
    }
    // 36097, 36102.
    if let Some(s) = room.hang(Left, -8.5, 1.5) {
        bulletin(&s);
    }
    // 34674.
    room.round_seat();
}
/// Myeonmok.
fn myeonmok(room: &mut Room) {
    // 39730.
    if let Some(s) = room.hang(Left, -8.5, 1.5) {
        bulletin(&s);
    }
    // 39732.
    if let Some(s) = room.slot(End, 0., 0.5) {
        s.phone(0.);
    }
    // 39731.
    if let Some(s) = room.slot(Right, -7.4, 1.) {
        snack_machine(&s);
    }
}
/// Sagajeong.
fn sagajeong(room: &mut Room) {
    // 39720.
    if let Some(s) = room.slot(End, 0., 1.2) {
        s.phone(-0.32);
        s.phone(0.32);
    }
    // 개찰구 안쪽의 벽은 계단이라 개찰구 곁에 둔다. 자리는 추정이다.
    if let Some(s) = room.slot(Left, -1.65, 1.66) {
        s.photo_booth(0xc22a22, "#f3efe8");
    }
    // 39724.
    if let Some(s) = room.hang(Left, -8.5, 1.5) {
        bulletin(&s);
    }
    // 39725.
    if let Some(s) = room.slot(Left, 11., 1.4) {
        certificates(&s);
    }
}
/// Yongmasan.
fn yongmasan(room: &mut Room) {
    // 39715. 구멍 뒤의 두 벽에는 책장과 승강기가 서므로 선반은 출구 쪽 끝 벽에 둔다. 자리는 추정이다.
    if let Some(s) = room.slot(End, 1., 2.1) {
        shelves(&s);
    }
    // 39714.
    if let Some(s) = room.slot(End, 0., 1.2) {
        s.phone(-0.32);
        s.phone(0.32);
    }
    // 39712.
    if let Some(s) = room.slot(Right, -9., 2.5) {
        library(&s);
    }
    // 35285.
    if let Some(s) = room.hang(Left, -8.5, 1.5) {
        bulletin(&s);
    }
}

/// Green cloth under a navy head, where the operator pins its notices.
pub(super) fn bulletin(s: &Spot) {
    let title = print(s.b, "Line 7 bulletin head", 768., 128., 1., |p| {
        rect(p, "#24358a", 0., 0., 768., 128.);
        write(p, "우리 역 게시판", 384., 66., 62., 700., "#fff", 700);
    });
    s.block(Mat::PAINT, [0., 1.5, 0.], [1.4, 1.3, 0.05], 0x24358a);
    s.block(Mat::PAINT, [0., 1.4, 0.05], [1.32, 1.02, 0.006], 0x1f7a3c);
    s.face(title, [0., 2.03, 0.056], [1.2, 0.2]);
    for (u, h, wide, high, color) in [(-0.38, 1.55, 0.36, 0.5, 0xe9ecee), (0.05, 1.5, 0.34, 0.46, 0xd8e4ee), (0.42, 1.35, 0.32, 0.44, 0xf0ece0)] {
        s.block(Mat::PAINT, [u, h, 0.056], [wide, high, 0.003], color);
    }
}
pub(super) fn cash_machine(s: &Spot) {
    let title = print(s.b, "Line 7 cash machine", 512., 128., 1.1, |p| {
        rect(p, "#1f4fae", 0., 0., 512., 128.);
        write(p, "현금지급기", 256., 66., 80., 470., "#fff", 700);
    });
    s.block(Mat::PAINT, [0., 1.02, 0.02], [0.82, 2.04, 0.62], 0x1f4fae);
    s.block(Mat::PAINT, [0., 0.46, 0.64], [0.66, 0.84, 0.02], 0xe8eaec);
    s.block(Mat::RUBBER, [0., 1.36, 0.64], [0.56, 0.5, 0.012], 0x22262a);
    s.block(Mat::LIGHT, [-0.04, 1.42, 0.652], [0.36, 0.28, 0.004], 0xcfdde2);
    s.block(Mat::STEEL, [0., 1., 0.64], [0.6, 0.05, 0.14], 0xb4b9bb);
    s.face(title, [0., 1.86, 0.646], [0.76, 0.19]);
}
pub(super) fn snack_machine(s: &Spot) {
    s.block(Mat::PAINT, [0., 0.95, 0.02], [0.92, 1.9, 0.72], 0x1c3fae);
    s.block(Mat::LIGHT, [-0.08, 1.38, 0.74], [0.62, 0.66, 0.008], 0xf2ead6);
    for h in [1.2, 1.42, 1.64] {
        s.block(Mat::STEEL, [-0.08, h, 0.748], [0.62, 0.02, 0.01], 0x9aa0a4);
    }
    s.block(Mat::RUBBER, [0.36, 1.4, 0.74], [0.14, 0.5, 0.01], 0x20242a);
    s.block(Mat::RUBBER, [-0.08, 0.42, 0.74], [0.5, 0.18, 0.012], 0x15181c);
}
/// The green machine that prints certificates, under a dark screen.
pub(super) fn certificates(s: &Spot) {
    s.block(Mat::PAINT, [0., 0.45, 0.02], [1.3, 0.9, 0.66], 0x46b04a);
    s.block(Mat::PAINT, [0., 1.22, 0.02], [1.3, 0.64, 0.5], 0x2a2e33);
    s.block(Mat::PAINT, [0., 1.8, 0.02], [1.3, 0.5, 0.08], 0x1b1e22);
    for u in [-0.32, 0.32] {
        s.block(Mat::LIGHT, [u, 1.3, 0.52], [0.4, 0.3, 0.006], 0xcfdde2);
        s.block(Mat::STEEL, [u, 0.95, 0.52], [0.48, 0.05, 0.16], 0x8f9598);
    }
}
/// The library without a keeper: a lit screen, a dark hatch and a desk.
pub(super) fn library(s: &Spot) {
    let title = print(s.b, "Line 7 library", 1024., 128., 1.1, |p| {
        rect(p, "#2b2e33", 0., 0., 1024., 128.);
        write(p, "스마트 도서관", 512., 66., 88., 900., "#9ed04a", 700);
    });
    s.block(Mat::PAINT, [0., 0.95, 0.02], [2.4, 1.9, 0.8], 0x3a3d43);
    s.block(Mat::LIGHT, [-0.72, 1.12, 0.82], [0.76, 1.3, 0.008], 0x8fd0d6);
    s.block(Mat::RUBBER, [0.12, 1.12, 0.82], [0.4, 1.3, 0.01], 0x111316);
    s.block(Mat::PAINT, [0.8, 1.05, 0.82], [0.66, 1.5, 0.012], 0x8d9196);
    s.block(Mat::LIGHT, [0.8, 1.42, 0.832], [0.4, 0.3, 0.004], 0xcfdde2);
    s.face(title, [0., 2.04, 0.6], [2.1, 0.26]);
}
/// Open shelves of pale wood with a few books.
fn shelves(s: &Spot) {
    const WOOD: u32 = 0xc79a63;
    s.block(Mat::PAINT, [0., 0.9, 0.], [2., 1.8, 0.02], 0xa47c4c);
    for i in 0..5 {
        s.block(Mat::PAINT, [0., 0.02 + f64::from(i) * 0.44, 0.02], [2., 0.04, 0.3], WOOD);
    }
    for i in 0..6 {
        s.block(Mat::PAINT, [(f64::from(i) - 2.5) * 0.392, 0.9, 0.02], [0.04, 1.8, 0.3], WOOD);
    }
    for i in 0..12 {
        let (row, file) = (f64::from(i % 4), f64::from(i * 7 % 5));
        let color = [0xb5463c, 0x3f6f9e, 0xd9b44a, 0x5a8a58, 0xe6e2d6][i as usize % 5];
        s.block(Mat::PAINT, [(file - 2.) * 0.392 - 0.05, 0.17 + row * 0.44, 0.04], [0.2, 0.26, 0.2], color);
    }
}

/// Taereung: a bronze globe on a black dome under the round recess (44934).
/// It stands beside the way to the gates, where the photograph has it in the
/// middle of a wider hall.
fn globe(b: &Batch, upper: &Upper) {
    const R: f64 = 0.76;
    let &Hall { y, z, gate, left, right, .. } = upper.hall;
    let oval = crown_oval(Crown::Well, gate, z, left, right);
    let x = oval.x - 1.9;
    let free = |d: f64| {
        let posts = upper.posts.iter().all(|p| (p[0] - d).hypot(p[1] - x) > p[2] + R + 0.7);
        // A board to the exits hangs 6.5 m beyond the gates.
        posts && js::abs(d - gate - 6.5) > R + 0.5 && d > gate + 3.4 && d < z - 3.4
    };
    let Some(d) = [0., 0.6, -0.6, 1.2, -1.2, 1.8, -1.8, 2.4, -2.4].into_iter().map(|o| oval.d + o).find(|d| free(*d)) else { return };
    if x - R - 1.5 < left || upper.top - y < 2.8 {
        return;
    }
    // Dark and pale stones in the floor round it.
    b.pole(Mat::BASE, d, x, y + 0.004, R + 0.36, 0.008, 0x56524d);
    b.pole(Mat::BASE, d, x, y + 0.007, R + 0.14, 0.01, 0x8f8a83);
    let ball = |middle: f64, from: f64, color: u32| {
        const ROWS: f64 = 10.;
        const PARTS: f64 = 24.;
        let at = |i: f64, k: f64| {
            let (lift, turn) = (from + (PI / 2. - from) * i / ROWS, 2. * PI * k / PARTS);
            let out = R * js::cos(lift);
            b.coord(d + out * js::cos(turn), x + out * js::sin(turn), y + middle + R * js::sin(lift))
        };
        for i in js::range(0., ROWS) {
            for k in js::range(0., PARTS) {
                both(b, Mat::PAINT, [at(i, k), at(i, k + 1.), at(i + 1., k + 1.), at(i + 1., k)], color);
            }
        }
    };
    ball(0.42, -0.58, 0x2b2c29);
    ball(1.88, -PI / 2., 0x6b4f35);
    // Points of light on the dome.
    for i in 0..18 {
        let (lift, turn) = (0.1 + f64::from(i * 5 % 9) * 0.1, f64::from(i) * 2.4);
        let out = (R + 0.004) * js::cos(lift);
        b.box_(Mat::LIGHT, d + out * js::cos(turn), x + out * js::sin(turn), y + 0.42 + (R + 0.004) * js::sin(lift), 0.02, 0.02, 0.02, 0xf0c860);
    }
}

/// Tiles of the stairs: cream green at Taereung (44929, 44930, 44932), pale blue
/// at Meokgol (1137, 1140), cream at Myeonmok (32589) and pink at Junggok (23293).
pub fn lining(station: &str, exit: &str) -> Option<u32> {
    if WEB_LOOK {
        return None;
    }
    match (station, exit) {
        ("태릉입구", _) => Some(0xc9d29c),
        ("먹골", _) => Some(0xa3c6cb),
        ("면목", "1") => Some(0xd9cfac),
        ("중곡", "1") => Some(0xd6bdb2),
        _ => None,
    }
}

/// Exits with a roof of this file.
pub fn own_roof(station: &str, exit: &str) -> bool {
    !WEB_LOOK && station == "사가정" && exit == "1"
}
/// Exit 1 of Sagajeong: beams that run out over the steps, tubes across them
/// and below those glass in fields of yellow green, green and clear (4721,
/// 32585). 3684 shows the frame before it was painted white.
pub fn roof(b: &Batch, e: &Entrance, s: &Site) {
    const ROWS: f64 = 9.;
    const FRAME: u32 = 0xd3d7d3;
    let point = s.point;
    let (w, l) = (e.width, e.length);
    let (front, back) = (-l / 2., l / 2.);
    let edge = w / 2. - 0.13;
    let nose = js::max(0.2, js::min(1.1, e.apron[2] - 0.3));
    let side = js::max(0.1, js::min(0.4, js::min(e.apron[0], e.apron[1]) - 0.1));
    let tip = front - 0.3;
    let height = |v: f64| 2.95 - 1.55 * (v - tip) / (back - tip);
    for i in js::range(0., ROWS) {
        let v = |i: f64| tip + (back - tip) * i / ROWS;
        let (near, far) = (v(i), v(i + 1.));
        let row = [point(-edge, height(near), near), point(edge, height(near), near), point(edge, height(far), far), point(-edge, height(far), far)];
        let (key, color) = [(TINTED, 0xc3d02e), (Mat::GLASS, 0xc3d0d0), (TINTED, 0x4fb04a)][i as usize % 3];
        both(b, key, row, color);
        let rail = |v: f64| {
            let h = height(v) + 0.1;
            b.rod(Mat::PAINT, point(-w / 2. - side, h, v), point(w / 2. + side, h, v), 0.045, FRAME, 0.);
        };
        rail(near);
        if i + 1. == ROWS {
            rail(far);
        }
    }
    for u in [-edge, 0., edge] {
        let start = tip - nose;
        b.rod(Mat::PAINT, point(u, height(start) + 0.2, start), point(u, height(back) + 0.2, back), 0.06, FRAME, 0.);
    }
    for u in [-edge, edge] {
        for v in [front + 0.12, 0., back - 0.12] {
            (s.block)(Mat::PAINT, u, (1.03 + height(v) + 0.14) / 2., v, 0.13, height(v) + 0.14 - 1.03, 0.13, FRAME);
        }
        panes(b, s, u, front + 0.2, back - 0.2, &|v| height(v) - 0.05, FRAME);
    }
}
