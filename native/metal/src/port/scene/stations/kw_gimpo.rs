//! The Gimpo Goldline: ticket machines, what stands along the walls of the
//! ticket halls, and the numbers, ribs and lamps of the street exits. Halls,
//! columns and works of art are in own_halls.rs, platforms in goldline.rs.
//! Colours and kinds of things are read off the photographs named at each
//! piece. Where a piece stands and how large it is are estimates. The words
//! and pictures are our own.
use super::exit_form::Site;
use super::hall_fittings::print;
use super::k1n_survey::Face::{self, *};
use super::k1n_survey::{Room, Spot};
use super::k7_survey::both;
use super::line2_halls::Upper;
use crate::canvas::Pen;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::gimpo_fittings::{Anchor, Fitting, Shop, draw};
use crate::scene::geometry::{Batch, WHITE};
use crate::scene::subway_entrances::Entrance;

const STEEL: u32 = 0xa9adae;
const BRONZE: &str = "#94692f";

pub fn ours(code: &str) -> bool {
    !WEB_LOOK && code == "Km"
}
/// Front of a machine, 256 by 512: steel with one bronze edge, a black head
/// over a blue line, a screen, and coloured slots (40281, 40255, 40276).
pub fn machine(p: &Pen, head: &str, colors: [&str; 2]) {
    rect(p, "#b5b8b8", 0., 0., 256., 512.);
    rect(p, "#1b1d22", 0., 0., 256., 38.);
    write(p, head, 118., 20., 21., 220., "#f4f4f0", 700);
    rect(p, "#2f3fa8", 0., 38., 256., 14.);
    rect(p, "#23262b", 10., 62., 214., 128.);
    rect(p, "#e9f0f2", 34., 72., 150., 104.);
    for (i, color) in colors.into_iter().cycle().take(4).enumerate() {
        rect(p, color, 42. + i as f64 * 35., 104., 30., 38.);
    }
    rect(p, "#d5d8d8", 10., 190., 214., 14.);
    for (color, x) in [("#c2322e", 18.), (colors[0], 70.), ("#26282b", 122.)] {
        rect(p, color, x, 212., 44., 40.);
        rect(p, "#1b1d20", x + 8., 220., 28., 24.);
    }
    rect(p, "#26282b", 20., 276., 40., 48.);
    rect(p, "#26282b", 168., 282., 36., 22.);
    rect(p, BRONZE, 232., 0., 24., 512.);
}
fn refund_front(p: &Pen) {
    rect(p, "#b5b8b8", 0., 0., 192., 512.);
    rect(p, "#1b1d22", 0., 0., 192., 38.);
    write(p, "보증금 환급기", 86., 20., 22., 160., "#f4f4f0", 700);
    rect(p, "#2f3fa8", 0., 38., 192., 14.);
    rect(p, "#7d8388", 50., 90., 76., 250.);
    rect(p, "#eef2f2", 62., 122., 48., 34.);
    rect(p, "#e4e2da", 62., 172., 48., 34.);
    rect(p, "#26282b", 62., 232., 34., 26.);
    rect(p, "#26282b", 62., 286., 40., 30.);
    rect(p, "#c2322e", 140., 214., 10., 10.);
    rect(p, BRONZE, 170., 0., 22., 512.);
}
/// The common front of the ticket machines.
pub fn tickets(p: &Pen) {
    machine(p, "1회용 발매 · 충전", ["#e2a33a", "#6fae5a"]);
}
fn stand(room: &mut Room, face: Face, near: f64, wide: f64, draw: impl Fn(&Spot)) {
    if let Some(s) = room.slot(face, near, wide) {
        draw(&s);
    }
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(&b.course.line.code) || upper.hall.windows.is_some() || upper.hall.doors {
        return;
    }
    let hall = upper.hall;
    // It stands in the row of ticket machines of concourse.rs (40281, 40275,
    // 40285, 40292, 40260, 40265).
    if (upper.bare)(hall.gate + 4.88, 0.36, 0) && hall.gate + 5.4 < hall.z {
        refund(&Spot { b, y: hall.y, face: Left, at: hall.gate + 4.88, line: hall.left });
    }
    let mut room = Room::new(b, upper);
    // Beside the way down nobody could reach them.
    for face in [Left, Right] {
        room.reserve(face, [-60., -7.2]);
    }
    // Works of art of own_halls.rs hang here.
    if matches!(id, "G102" | "G105" | "G108" | "G109") {
        room.reserve(Right, [4.4, 60.]);
    }
    match id {
        "G104" => room.reserve(Left, [12.8, 14.]),
        "G108" | "G109" => room.reserve(Left, [12., 60.]),
        _ => {}
    }
    let room = &mut room;
    // 40262, 40272, 40276, 40282, 40288, 40293. None was photographed at Janggi
    // and Gimpo Airport.
    if !matches!(id, "G103" | "G109") {
        stand(room, Left, -1.65, 0.84, fares);
    }
    match id {
        "G102" => {
            stand(room, Right, 1.4, 0.8, information);
            stand(room, Right, 2.5, 0.5, charger);
            stand(room, Left, 14.2, 3., shop);
            stand(room, Left, 16.6, 0.7, |s| s.plant());
        }
        "G103" => {
            stand(room, Right, 1.4, 0.8, information);
            stand(room, Left, 14.2, 3., shop);
            stand(room, Left, 12.3, 0.7, |s| s.plant());
        }
        // 30569, 35411.
        "G104" => {
            stand(room, Right, 1.4, 0.8, information);
            stand(room, Left, 15.6, 2.8, shop);
        }
        // 43620, 40277, 40274.
        "G105" => {
            stand(room, Right, 1.4, 0.8, information);
            stand(room, Right, 2.5, 0.5, charger);
            stand(room, Right, 3.5, 0.9, rescue);
        }
        // 35415, 40280.
        "G106" => {
            stand(room, Left, 14.2, 3., shop);
            stand(room, Left, 16.6, 0.7, |s| s.plant());
        }
        // 35418, 44569; 44565, 44567.
        "G107" => {
            stand(room, Left, 14.2, 3., shop);
            stand(room, Right, 2.6, 2.4, screens);
        }
        // 35421, 43656; 40293; 43658, 43662.
        "G108" => {
            stand(room, End, 0., 3., shop);
            stand(room, Right, 1.2, 0.5, charger);
            stand(room, Right, 3.2, 1.9, boards);
        }
        // 34825, 43638; 36894, 41471, 43639.
        "G109" => {
            // Left of the way down: 29524, 34825 and 43638. It has an inside where
            // the ceiling leaves room for it.
            let tall = room.top - room.y >= 2.9;
            stand(room, End, 0., 3., |s| {
                if !(tall && convenience(s)) {
                    shop(s);
                }
            });
            stand(room, Right, 2.6, 2.8, |s| s.shop(2.8, "#8a4a2a", "갓 구운 빵", 0xb98a5c));
        }
        _ => {}
    }
}
/// Gurae: machines between the gates and the glazed screen at one end of the
/// island (40255), one that settles fares inside the gates at both (43557,
/// 43559, 43560). `gate` is the line of the gates, `e` points out of the station.
pub fn gurae(b: &Batch, gate: f64, e: f64, centre: f64, width: f64, floor: f64) {
    if WEB_LOOK {
        return;
    }
    let side = |s: f64, d: f64| Spot { b, y: floor, face: if s < 0. { Left } else { Right }, at: d, line: centre + s * (width / 2. - 0.3) };
    fares(&side(-e, gate - e * 1.5));
    // The same end of the station from either train.
    if e * b.course.dir > 0. {
        ticket(&side(-e, gate + e * 1.25));
        refund(&side(-e, gate + e * 2.2));
    }
}
/// Yangchon: two machines before the glass of the entrance room (40248,
/// 45564, 45567). `pane` is the glass at the higher end of the room.
pub fn yangchon(b: &Batch, pane: f64, wall: f64, k: f64, floor: f64) {
    if WEB_LOOK {
        return;
    }
    let at = |u: f64| Spot { b, y: floor, face: End, at: wall + k * u, line: pane - 0.08 };
    ticket(&at(2.95));
    refund(&at(3.9));
}

fn case(s: &Spot, wide: f64) {
    s.block(Mat::STEEL, [0., 0.05, 0.02], [wide - 0.06, 0.1, 0.62], 0x7f8486);
    s.block(Mat::STEEL, [0., 0.97, 0.], [wide, 1.88, 0.68], STEEL);
}
fn ticket(s: &Spot) {
    let key = print(s.b, "Gimpo ticket front", 256., 512., 1.05, tickets);
    case(s, 0.88);
    s.face(key, [0., 0.98, 0.686], [0.87, 1.84]);
}
fn fares(s: &Spot) {
    let key = print(s.b, "Gimpo fare front", 256., 512., 1.05, |p| machine(p, "교통카드 정산 · 충전", ["#e8803a", "#3fa9c4"]));
    case(s, 0.82);
    s.face(key, [0., 0.98, 0.686], [0.81, 1.84]);
}
fn refund(s: &Spot) {
    let key = print(s.b, "Gimpo refund front", 192., 512., 1.05, refund_front);
    case(s, 0.66);
    s.face(key, [0., 0.98, 0.686], [0.65, 1.84]);
}
/// Tilted plan with a blue border on a charcoal foot (43562, 54043, 40264).
fn information(s: &Spot) {
    let key = print(s.b, "Gimpo touch plan", 512., 384., 1., |p| {
        rect(p, "#2f7fae", 0., 0., 512., 384.);
        write(p, "역사 점자 안내도", 256., 24., 26., 400., "#f4f6f6", 700);
        rect(p, "#eef0ec", 24., 48., 464., 306.);
        for i in 0..4 {
            let t = f64::from(i);
            rect(p, "#5b6166", 90. + t * 20., 110. + t * 46., 230. - f64::from(i % 3) * 40., 4.);
            rect(p, "#5b6166", 110. + t * 66., 90., 4., 190. - f64::from(i % 2) * 50.);
            rect(p, "#8d9498", 390., 90. + t * 30., 74. - f64::from(i % 3) * 14., 7.);
        }
        rect(p, "#b03028", 456., 326., 16., 16.);
    });
    s.block(Mat::PAINT, [0., 0.48, 0.06], [0.62, 0.96, 0.3], 0x3a3d41);
    let at = |u: f64, up: f64, lift: f64| s.point(u, 0.94 + up * 0.4 + lift, 0.52 - up * 0.36);
    let sheet = |half: f64, lift: f64| [at(-half, 0., lift), at(half, 0., lift), at(half, 1., lift), at(-half, 1., lift)];
    both(s.b, Mat::PAINT, sheet(0.35, 0.), 0x3a3d41);
    // A lid closes the desk towards the wall and in front.
    s.block(Mat::PAINT, [0., 1.1, 0.12], [0.66, 0.4, 0.04], 0x3a3d41);
    s.block(Mat::PAINT, [0., 0.9, 0.36], [0.66, 0.08, 0.15], 0x3a3d41);
    let [p, q, r, t] = sheet(0.31, 0.008);
    let [p, q, r, t] = [(p, [0., 0.]), (q, [1., 0.]), (r, [1., 1.]), (t, [0., 1.])];
    s.b.quad_uv(key, [p, q, r, t], WHITE);
    s.b.quad_uv(key, [t, r, q, p], WHITE);
}
/// The yellow case that charges wheelchairs (40293, 35405, 40277).
fn charger(s: &Spot) {
    s.block(Mat::PAINT, [0., 0.04, 0.06], [0.44, 0.08, 0.34], 0xb9862a);
    s.block(Mat::PAINT, [0., 0.52, 0.04], [0.42, 0.88, 0.38], 0xe9ac22);
    s.block(Mat::PAINT, [0., 0.99, 0.04], [0.42, 0.06, 0.3], 0xd99c1c);
    s.block(Mat::PAINT, [0., 0.76, 0.42], [0.28, 0.26, 0.008], 0xe6e8e6);
    s.block(Mat::RUBBER, [-0.06, 0.8, 0.428], [0.1, 0.07, 0.004], 0x2a2d30);
    s.block(Mat::PAINT, [0., 0.36, 0.42], [0.22, 0.2, 0.006], 0xf6f3e6);
}
/// White wall case with a heart starter, posters and gas masks below (40274).
fn rescue(s: &Spot) {
    let key = print(s.b, "Gimpo rescue wall", 384., 768., 1., |p| {
        rect(p, "#ecedeb", 0., 0., 384., 768.);
        rect(p, "#dfe1df", 14., 40., 170., 170.);
        write(p, "심장충격기", 99., 66., 26., 150., "#c43a30", 700);
        rect(p, "#2a2d30", 50., 96., 98., 84.);
        for (x, color) in [(200., "#c8453a"), (288., "#3a5fa8")] {
            rect(p, color, x, 40., 78., 30.);
            for j in 0..5 {
                rect(p, "#9aa1a5", x + 6., 84. + f64::from(j) * 24., 66. - f64::from(j % 3) * 14., 8.);
            }
        }
        write(p, "화재용 긴급 대피 마스크", 192., 270., 26., 340., "#c43a30", 700);
        for y in [310., 530.] {
            rect(p, "#26292c", 100., y, 184., 190.);
            rect(p, "#b9bfc1", 130., y + 40., 54., 100.);
            rect(p, "#b9bfc1", 200., y + 40., 54., 100.);
        }
    });
    s.block(Mat::PAINT, [0., 0.98, 0.], [0.86, 1.72, 0.16], 0xe9ebe9);
    s.face(key, [0., 0.98, 0.166], [0.84, 1.68]);
}
fn convenience(s: &Spot) -> bool {
    let back = Anchor { at: [0., 0.], facing: [0., 1.], y: 0. };
    let Some(faces) = draw(s.b, |[u, out], h| s.point(u, h, out), back, Fitting::Shop(Shop::Compact)) else { return false };
    let head = print(s.b, "Gimpo shop head", 672., 100., 1.2, |p| {
        rect(p, "#40327e", 0., 0., 672., 100.);
        write(p, "편의점", 336., 54., 66., 400., "#fff", 800);
    });
    for face in faces {
        face.paint(s.b, head);
    }
    true
}
fn shop(s: &Spot) {
    let wide = if matches!(s.face, End) { 2.9 } else { 2.7 };
    s.shop(wide, "#40327e", "편의점", 0x2c2f36);
}
/// Two tall lit screens with round corners, a yellow panel for the way out
/// between them (44565, 44567).
fn screens(s: &Spot) {
    let screen = print(s.b, "Gimpo tall screen", 256., 512., 1.2, |p| {
        rect(p, "#eef3f4", 0., 0., 256., 512.);
        rect(p, "#5f9fd0", 0., 0., 256., 120.);
        write(p, "우리 동네 병원", 128., 64., 30., 230., "#fff", 700);
        for i in 0..5 {
            rect(p, "#8aa0ac", 34., 160. + f64::from(i) * 34., 188. - f64::from(i % 3) * 40., 10.);
        }
        rect(p, "#7fb98f", 0., 380., 256., 132.);
    });
    let way = print(s.b, "Gimpo way out panel", 160., 768., 1., |p| {
        rect(p, "#e0a224", 0., 0., 160., 768.);
        write(p, "나가는 곳", 80., 200., 34., 146., "#26282b", 700);
        write(p, "Exit", 80., 244., 24., 140., "#26282b", 500);
        write(p, "승강기", 80., 520., 32., 146., "#26282b", 700);
        write(p, "Elevator", 80., 560., 22., 146., "#26282b", 500);
        for y in [110., 440.] {
            rect(p, "#26282b", 46., y, 68., 7.);
            rect(p, "#26282b", 100., y - 12., 7., 31.);
        }
    });
    for u in [-0.78, 0.78] {
        s.block(Mat::PAINT, [u, 1.35, 0.], [0.76, 1.5, 0.08], 0x24282d);
        s.face(screen, [u, 1.36, 0.086], [0.66, 1.32]);
    }
    s.block(Mat::PAINT, [0., 1.35, 0.], [0.42, 2.0, 0.012], 0xe0a224);
    s.face(way, [0., 1.35, 0.018], [0.41, 1.97]);
}
/// A charcoal board with lit maps and a tall dark screen (43658, 43662, 43663).
fn boards(s: &Spot) {
    let key = print(s.b, "Gimpo map board", 512., 900., 1.15, |p| {
        rect(p, "#3a3d42", 0., 0., 512., 900.);
        write(p, "종합 안내", 256., 60., 40., 440., "#f2f3f0", 700);
        rect(p, "#f0f2ec", 24., 170., 290., 420.);
        rect(p, "#e4e9ec", 330., 170., 158., 420.);
        for i in 0..6 {
            let t = f64::from(i);
            rect(p, "#c3d3b0", 40. + f64::from(i % 2) * 130., 190. + t * 62., 116., 48.);
            rect(p, "#8d989d", 344., 200. + t * 56., 126. - f64::from(i % 3) * 26., 10.);
        }
        rect(p, "#d5a13a", 160., 360., 22., 22.);
    });
    s.block(Mat::PAINT, [-0.42, 1.08, 0.], [1., 2.1, 0.12], 0x3a3d42);
    s.face(key, [-0.42, 1.15, 0.126], [0.96, 1.69]);
    s.block(Mat::PAINT, [0.54, 1.35, 0.], [0.72, 1.6, 0.1], 0x1f2226);
    s.block(Mat::LIGHT, [0.54, 1.38, 0.1], [0.6, 1.34, 0.006], 0x3d4a58);
}

/// The exits of the line under the kit of `hood` in exit_shape.rs.
pub fn kit(e: &Entrance) -> bool {
    !WEB_LOOK && !e.exit.is_empty() && matches!(e.station, "양촌" | "구래" | "마산" | "장기" | "운양" | "걸포북변" | "사우" | "풍무" | "고촌")
}
/// The boards over exits 3 and 4 of Gurae name the underground walkway and
/// not the station (6375, 6378).
pub fn way_name(e: &Entrance) -> Option<(&'static str, &'static str)> {
    (!WEB_LOOK && matches!((e.station, e.exit), ("구래", "3" | "4"))).then_some(("지하보도", "Underground walkway"))
}
/// Glazed white panels go down beside the moving stairs (43665, 43666, 45573,
/// 44572). The other stations are taken to be alike.
pub fn lining(e: &Entrance) -> Option<u32> {
    kit(e).then_some(0xe3e4e0)
}
/// Whether the dark pillar stands to the right of whoever walks in (45557,
/// 4776, 30564, 30568, 44557, 43671, 43677, 43679).
pub fn pole_right(e: &Entrance) -> bool {
    !WEB_LOOK && matches!((e.station, e.exit), ("양촌" | "고촌", "2") | ("마산" | "장기" | "운양" | "풍무" | "고촌", "1"))
}
/// Dark ribs close the sides next to the mouth and carry the number in amber
/// (6373, 45560, 43616, 44560). Round lamps in the soffit (32859, 43604, 44555),
/// oblong ones in two rows at Gochon (43670, 43681).
pub fn exit(b: &Batch, e: &Entrance, s: &Site) {
    if !kit(e) {
        return;
    }
    const DARK: u32 = 0x3b3e42;
    let front = -e.length / 2.;
    let edge = e.width / 2. - 0.13;
    let number = print(b, &format!("Gimpo exit number {}", e.exit), 128., 160., 1.05, |p| {
        rect(p, "#3b3e42", 0., 0., 128., 160.);
        write(p, e.exit, 64., 84., 150., 116., "#e8952a", 700);
    });
    let [near, far] = [front + 0.5, front + 1.6];
    for side in [-1., 1.] {
        (s.block)(Mat::PAINT, side * edge, 1.94, (near + far) / 2., 0.1, 1.78, far - near, DARK);
        for v in js::upto(near + 0.06, far, 0.11) {
            (s.block)(Mat::PAINT, side * (edge + 0.065), 1.94, v, 0.03, 1.78, 0.05, 0x2f3236);
        }
        (s.block)(number, side * (edge + 0.085), 2.12, far - 0.42, 0.008, 0.72, 0.576, 0xffffff);
    }
    if e.station == "고촌" {
        for side in [-1., 1.] {
            for v in js::upto(front + 0.9, e.length / 2. - 0.5, 1.3) {
                (s.block)(Mat::LAMP, side * (edge - 0.6), 2.822, v, 0.16, 0.022, 0.5, 0xf6f5ec);
            }
        }
        return;
    }
    let spot = |u: f64, v: f64| b.rod(Mat::LAMP, (s.point)(u, 2.805, v), (s.point)(u, 2.833, v), 0.085, 0xf6f5ec, 0.);
    for u in [-0.36, -0.12, 0.12, 0.36] {
        spot(u * e.width, front + 0.28);
    }
    for v in js::upto(front + 1.5, e.length / 2. - 0.4, 1.4) {
        for u in [-0.22, 0.22] {
            spot(u * e.width, v);
        }
    }
}
