//! The Ui-Sinseol Line: what stands in the ticket halls, the ticket machines,
//! and the street exits between Bukhansan Ui and Jeongneung. Colours and kinds
//! of things are read off the photographs named at each piece. Where a piece
//! stands and how large it is are estimates. The words and pictures are our own.
use super::exit_form::{Site, Totem, exit_form, steps_reach};
use super::hall_fittings::print;
use super::k1n_survey::Face::{self, *};
use super::k1n_survey::{Room, Spot};
use super::k7_survey::both;
use super::line2_halls::Upper;
use crate::canvas::Pen;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::exit_shape::{panes, prism};
use crate::scene::geometry::{Batch, WHITE};
use crate::scene::subway_entrances::Entrance;

const LIME: &str = "#d3d52c";
const STEEL: u32 = 0xaeb2b3;

/// Whether this hall has the machines of the line: two for tickets and a
/// narrow one that pays deposits back (40426, 40437, 40443, 45893).
pub fn ours(code: &str) -> bool {
    !WEB_LOOK && code == "Kl"
}
/// Front of a machine, 256 by 512: steel, a black head, a screen and yellow
/// green panels (40426, 40437, 40443).
pub fn machine(p: &Pen, head: &str) {
    rect(p, "#b3b7b8", 0., 0., 256., 512.);
    rect(p, "#17191b", 14., 22., 228., 34.);
    write(p, head, 128., 40., 20., 216., "#f4f4f0", 700);
    rect(p, "#1b1e21", 22., 66., 212., 128.);
    rect(p, "#dfe9f2", 36., 80., 184., 98.);
    for (i, color) in ["#e28a3c", "#d9574c", "#4f9a6a", "#3f7fc0"].into_iter().enumerate() {
        rect(p, color, 44. + i as f64 * 44., 104., 36., 40.);
    }
    rect(p, LIME, 16., 200., 224., 88.);
    rect(p, "#c8412f", 30., 214., 56., 22.);
    rect(p, "#26282b", 30., 246., 56., 30.);
    rect(p, "#26282b", 122., 212., 62., 16.);
    rect(p, "#26282b", 122., 240., 62., 16.);
    rect(p, "#dcdfe0", 196., 226., 30., 30.);
    rect(p, LIME, 66., 304., 124., 112.);
    rect(p, "#26282b", 80., 344., 96., 58.);
    rect(p, "#8b8f91", 90., 354., 76., 32.);
    rect(p, "#8f9395", 0., 470., 256., 5.);
}
fn refund_front(p: &Pen) {
    rect(p, "#b3b7b8", 0., 0., 176., 512.);
    rect(p, "#17191b", 10., 26., 156., 40.);
    write(p, "보증금 환급기", 88., 47., 21., 146., "#f4f4f0", 700);
    rect(p, LIME, 58., 150., 90., 156.);
    rect(p, "#1b1e21", 68., 164., 70., 44.);
    rect(p, "#b9a7dd", 74., 170., 58., 32.);
    rect(p, "#26282b", 84., 236., 54., 40.);
    rect(p, "#26282b", 20., 330., 52., 32.);
    rect(p, "#8f9395", 0., 470., 176., 5.);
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
    // It stands in the row of ticket machines of concourse.rs.
    if (upper.bare)(hall.gate + 4.86, 0.34, 0) && hall.gate + 5.4 < hall.z {
        refund(&Spot { b, y: hall.y, face: Left, at: hall.gate + 4.86, line: hall.left });
    }
    monitors(b, id, upper);
    let mut room = Room::new(b, upper);
    // Beside the way down nobody could reach them.
    for face in [Left, Right] {
        room.reserve(face, [-60., -7.2]);
    }
    let room = &mut room;
    // 40427, 40452, 40459, 40464, 40467, 45890, 45938, 24508.
    stand(room, Left, -1.65, 0.84, fares);
    // 54052, 32970, 30642, 32976, 30647, 40143.
    if !matches!(id, "S115" | "S120" | "S121") {
        stand(room, Right, 1.4, 0.8, information);
    }
    // 40427, 45938, 40457, 30644, 35462, 26329.
    if !matches!(id, "S115" | "S120" | "S121") {
        stand(room, Right, 3., 1.04, rescue);
    }
    // 30626, 26646, 45932, 45944, 20564, 25760.
    if !matches!(id, "S121" | "S122") {
        stand(room, End, 0., 2.2, maps);
    }
    match id {
        // 45940, 45935.
        "S116" => stand(room, Left, 13.4, 1.8, |s| s.bench(1.7)),
        // 40456, 45951; 45946.
        "S117" => {
            stand(room, Left, 13., 1.6, |s| book_lender(s, 0.));
            stand(room, Left, 15.2, 1.7, book_return);
        }
        // 50214, 50215.
        "S120" => stand(room, Left, 14.5, 4.5, light_wall),
        _ => {}
    }
}
/// Solbat Park to Hwagye have their gates on the level of the platform, see
/// `ui_gates` for the room and what its numbers mean.
pub fn gate_room(b: &Batch, id: &str, [a, z]: [f64; 2], wall: f64, s: f64, floor: f64) {
    if WEB_LOOK {
        return;
    }
    const DEEP: f64 = 9.4;
    let dir = b.course.dir;
    let (mid, half) = ((a + z) / 2., (z - a) / 2.);
    let end = |u: f64| Spot { b, y: floor, face: if dir > 0. { Start } else { End }, at: wall - s * u, line: mid - dir * half };
    let rear = |v: f64| Spot { b, y: floor, face: if s > 0. { Left } else { Right }, at: mid + dir * v, line: wall - s * DEEP };
    // 40437, 40443, 26643.
    for u in [4.1, 5.1] {
        let key = print(b, "Ui ticket front", 256., 512., 1.05, |p| machine(p, "승차권 발매 · 충전"));
        end(u).block(Mat::STEEL, [0., 0.98, 0.79], [0.88, 1.94, 0.012], STEEL);
        end(u).face(key, [0., 0.98, 0.81], [0.88, 1.9]);
    }
    refund(&end(5.92));
    // 40434, 40439, 40444, 40447.
    fares(&end(0.55));
    // 40431, 30632, 40446.
    information(&end(7.));
    // 40446, on the other stations of this kind an estimate.
    rescue(&rear(-3.4));
    // 40442.
    if id == "S113" {
        book_lender(&rear(3.), 0.);
    }
}

fn refund(s: &Spot) {
    let key = print(s.b, "Ui deposit machine", 176., 512., 1.05, refund_front);
    s.block(Mat::STEEL, [0., 0.95, 0.], [0.62, 1.9, 0.68], 0x5d6265);
    s.block(Mat::STEEL, [0., 0.95, 0.68], [0.62, 1.9, 0.012], STEEL);
    s.face(key, [0., 0.95, 0.698], [0.6, 1.84]);
}
fn fares(s: &Spot) {
    let key = print(s.b, "Ui fare machine", 256., 512., 1.05, |p| machine(p, "승차권 정산 · 충전"));
    s.block(Mat::STEEL, [0., 0.97, 0.], [0.8, 1.94, 0.55], 0x5d6265);
    s.block(Mat::STEEL, [0., 0.97, 0.55], [0.8, 1.94, 0.012], STEEL);
    s.face(key, [0., 0.97, 0.568], [0.78, 1.88]);
}
/// Tilted plan for the fingers on a dark ribbed foot (54052, 40431).
fn information(s: &Spot) {
    let key = print(s.b, "Ui touch plan", 512., 420., 1., |p| {
        rect(p, "#34383d", 0., 0., 512., 420.);
        write(p, "INFORMATION", 130., 28., 30., 230., "#e9ebea", 700);
        rect(p, "#e9ebea", 16., 54., 480., 4.);
        for i in 0..5 {
            let t = f64::from(i);
            rect(p, "#dfe2e1", 40. + t * 22., 110. + t * 44., 250. - f64::from(i % 3) * 50., 4.);
            rect(p, "#dfe2e1", 70. + t * 52., 90., 4., 230. - f64::from(i % 2) * 60.);
            rect(p, "#dfe2e1", 370., 220. + t * 26., 96. - f64::from(i % 3) * 18., 6.);
        }
        rect(p, "#2f7fc8", 440., 360., 36., 36.);
    });
    s.block(Mat::PAINT, [0., 0.02, 0.05], [0.56, 0.04, 0.5], 0x2b2e31);
    s.block(Mat::PAINT, [0., 0.46, 0.14], [0.48, 0.88, 0.26], 0x3b3f43);
    for i in 0..7 {
        s.block(Mat::RUBBER, [0., 0.14 + f64::from(i) * 0.1, 0.4], [0.44, 0.012, 0.006], 0x24272a);
    }
    // The desk leans towards whoever stands before it.
    let at = |u: f64, up: f64, lift: f64| s.point(u, 0.94 + up * 0.42 + lift, 0.52 - up * 0.4);
    let sheet = |half: f64, lift: f64| [at(-half, 0., lift), at(half, 0., lift), at(half, 1., lift), at(-half, 1., lift)];
    both(s.b, Mat::PAINT, sheet(0.33, 0.), 0x3b3f43);
    let [p, q, r, t] = sheet(0.31, 0.008);
    let [p, q, r, t] = [(p, [0., 0.]), (q, [1., 0.]), (r, [1., 1.]), (t, [0., 1.])];
    s.b.quad_uv(key, [p, q, r, t], WHITE);
    s.b.quad_uv(key, [t, r, q, p], WHITE);
}
/// White case with rescue gear behind two narrow panes (40457, 45938, 40427).
fn rescue(s: &Spot) {
    let title = print(s.b, "Ui rescue case", 512., 80., 1., |p| {
        rect(p, "#eef0ef", 0., 0., 512., 80.);
        write(p, "인명 구조 기구", 256., 42., 44., 460., "#c4392f", 700);
    });
    for u in [-0.42, 0.42] {
        s.block(Mat::PAINT, [u, 0.05, 0.04], [0.06, 0.1, 0.3], 0xe9ebea);
    }
    s.block(Mat::PAINT, [0., 0.64, 0.], [0.96, 1.1, 0.36], 0xeceeed);
    s.face(title, [0., 1.11, 0.366], [0.8, 0.125]);
    for (u, tone) in [(-0.25, 0x4a4f52), (0.25, 0x8d9496)] {
        s.block(Mat::RUBBER, [u, 0.62, 0.36], [0.26, 0.76, 0.006], 0x24282b);
        for h in [0.4, 0.62, 0.84] {
            s.block(Mat::PAINT, [u, h, 0.366], [0.18, 0.12, 0.004], tone);
        }
    }
    s.block(Mat::PAINT, [-0.25, 0.4, 0.37], [0.1, 0.2, 0.004], 0xb5352c);
}
/// Two lit maps in a dark stand (26646, 30626, 45932, 20564).
fn maps(s: &Spot) {
    let key = print(s.b, "Ui twin maps", 1024., 900., 1.15, |p| {
        rect(p, "#24272a", 0., 0., 1024., 900.);
        rect(p, "#e9ebea", 496., 34., 32., 32.);
        for (i, x) in [30., 527.].into_iter().enumerate() {
            rect(p, "#eef3ea", x, 104., 467., 740.);
            write(p, ["주변 안내도", "역 안내도"][i], x + 233., 148., 42., 420., "#2c3033", 700);
            for j in 0..6 {
                let t = f64::from(j);
                rect(p, ["#cfe0bd", "#dde6ec"][i], x + 26. + f64::from(j % 2) * 210., 200. + t * 76., 190., 60.);
                rect(p, "#c9cdca", x + 20., 266. + t * 76., 427., 7.);
            }
            rect(p, "#b9cbd8", x + 60., 690., 340., 12.);
            rect(p, "#d6d92f", x + 210., 420., 26., 26.);
        }
    });
    s.block(Mat::PAINT, [0., 1.1, 0.02], [2.1, 2.2, 0.18], 0x24272a);
    s.face(key, [0., 1.24, 0.206], [2.04, 1.79]);
}
/// Two racks of books with a screen between them (40442, 40456, 45951).
fn book_lender(s: &Spot, u: f64) {
    let key = print(s.b, "Ui book lender", 720., 960., 1.05, |p| {
        rect(p, "#e6e8e7", 0., 0., 720., 960.);
        for x in [24., 496.] {
            rect(p, "#1c1e20", x, 60., 200., 860.);
            for i in 0..14 {
                let y = 80. + f64::from(i) * 59.;
                rect(p, "#d9dcda", x + 16., y + 40., 168., 7.);
                rect(p, ["#c9b48a", "#8fa7b8", "#b9685a", "#7f9a72"][i as usize % 4], x + 26., y + 24., 148., 16.);
            }
        }
        rect(p, "#1c1e20", 244., 40., 232., 880.);
        rect(p, "#e9ece9", 266., 90., 188., 300.);
        rect(p, "#5d9a4c", 284., 130., 152., 60.);
        rect(p, "#c9ced0", 262., 430., 88., 50.);
        rect(p, "#c9ced0", 370., 430., 88., 50.);
        rect(p, "#a9cf3a", 272., 660., 176., 120.);
    });
    let head = print(s.b, "Ui book lender head", 320., 160., 1.05, |p| {
        rect(p, "#22304a", 0., 0., 320., 160.);
        write(p, "지하철 도서관", 160., 52., 40., 290., "#f3d36a", 700);
        write(p, "책 빌리는 곳", 160., 112., 40., 290., "#fff", 700);
    });
    s.block(Mat::PAINT, [u, 0.96, 0.], [1.44, 1.92, 0.5], 0xe3e5e4);
    s.face(key, [u, 0.96, 0.506], [1.42, 1.89]);
    s.block(Mat::PAINT, [u, 2.07, 0.3], [0.56, 0.28, 0.03], 0x22304a);
    s.face(head, [u, 2.07, 0.336], [0.54, 0.27]);
}
/// Three white desks in one, green round the slot (45946).
fn book_return(s: &Spot) {
    let key = print(s.b, "Ui book return", 960., 560., 1.1, |p| {
        rect(p, "#eceeed", 0., 0., 960., 560.);
        for (i, color) in ["#8fd02c", "#e9ece9", "#cfe6dc"].into_iter().enumerate() {
            let x = 30. + i as f64 * 310.;
            rect(p, color, x, 60., 280., 330.);
            rect(p, ["#1c1e20", "#c9a24c", "#a9cfc0"][i], x + 40., 120., 200., 60.);
        }
        rect(p, "#1c1e20", 370., 260., 220., 120.);
        write(p, "책 돌려주는 곳", 480., 478., 48., 420., "#3a4044", 700);
    });
    s.block(Mat::PAINT, [0., 0.86, 0.], [1.62, 1.72, 0.55], 0xe9ebea);
    s.face(key, [0., 1.2, 0.556], [1.58, 0.92]);
    s.block(Mat::PAINT, [0., 0.86, 0.55], [1.56, 0.09, 0.14], 0xd9dcdb);
}
/// Lit squares of many colours in a dark frame, small dolls between them
/// (50214, 50215). Which square has which colour is not that of the wall.
fn light_wall(s: &Spot) {
    let key = print(s.b, "Sungshin light wall", 1024., 512., 1.3, |p| {
        const COLORS: [&str; 9] = ["#ef6fa0", "#8f8fe0", "#4f9a5c", "#b98fd8", "#4a4fb8", "#d9a93a", "#f08fb4", "#c8503c", "#7fb4d8"];
        rect(p, "#17181c", 0., 0., 1024., 512.);
        for i in 0..16 {
            for j in 0..8 {
                let k = (i * 5 + j * 7 + i * j * 3 + j * j) % 9;
                let (x, y) = (f64::from(i) * 64., f64::from(j) * 64.);
                rect(p, COLORS[k as usize], x + 1., y + 1., 62., 62.);
                if (i * 3 + j * 5) % 4 == 0 {
                    rect(p, "#3a2f4a", x + 25., y + 14., 14., 12.);
                    rect(p, "#3a2f4a", x + 21., y + 27., 22., 22.);
                }
            }
        }
    });
    s.block(Mat::PAINT, [0., 1.32, 0.], [4.4, 2.3, 0.1], 0x17181c);
    s.face(key, [0., 1.32, 0.106], [4.24, 2.12]);
}
/// A white case with two screens on the column nearest to the gates (32968,
/// 45891, 35459, 35461, 34004).
fn monitors(b: &Batch, id: &str, upper: &Upper) {
    // 26647, 40453, 45935; 26648, 32974.
    if !matches!(id, "S115" | "S116" | "S117" | "S118" | "S119" | "S122") {
        return;
    }
    let gate = upper.hall.gate;
    let near = upper.posts.iter().filter(|p| p[0] > gate + 1.);
    let Some(&[d, x, r, high]) = near.min_by(|p, q| p[0].total_cmp(&q[0])) else { return };
    if high < 2.7 {
        return;
    }
    let key = print(b, "Ui twin screens", 640., 200., 1.2, |p| {
        rect(p, "#dfe1e0", 0., 0., 640., 200.);
        rect(p, "#14181c", 14., 14., 300., 172.);
        rect(p, "#1f2f5c", 326., 14., 300., 172.);
        write(p, "열차 오는 곳", 164., 40., 28., 280., "#e9d24a", 700);
        for i in 0..3 {
            rect(p, ["#5fc46a", "#e9ebea", "#e28a3c"][i as usize], 34., 74. + f64::from(i) * 34., 250. - f64::from(i) * 40., 12.);
        }
        write(p, "안전한 하루 되세요", 476., 100., 28., 270., "#fff", 700);
    });
    let (at, y) = (d + r + 0.13, upper.hall.y + 2.32);
    b.box_(Mat::PAINT, at, x, y, 1.36, 0.46, 0.22, 0xdfe1e0);
    b.face(key, at + 0.116, x, y, 1.3, 0.406, PI, WHITE, 0.);
    b.box_(Mat::STEEL, at - 0.12, x, y, 0.3, 0.2, 0.12, 0xb4b9bb);
    // The way to the trains on a dark sheet lower on the shaft (32968, 45891).
    // The shaft is bare at the other stations (26647, 26648, 45935).
    if id != "S115" {
        return;
    }
    let way = print(b, "Ui column way", 384., 220., 1., |p| {
        rect(p, "#34383b", 0., 0., 384., 220.);
        write(p, "타는 곳", 192., 66., 54., 340., "#f4f4f0", 700);
        write(p, "Tracks", 192., 116., 28., 340., "#f4f4f0", 500);
        write(p, "북한산우이 · 신설동", 192., 168., 32., 340., "#d3d52c", 700);
    });
    b.box_(Mat::PAINT, d + r + 0.01, x, upper.hall.y + 1.55, 0.7, 0.42, 0.05, 0x34383b);
    b.face(way, d + r + 0.04, x, upper.hall.y + 1.55, 0.68, 0.39, PI, WHITE, 0.);
}

/// Exits with the roof of this file, by the number they show.
fn canopy<'a>(e: &Entrance<'a>) -> Option<&'a str> {
    Some(match (e.station, e.exit) {
        ("북한산우이", "1" | "2") | ("가오리", "2") | ("삼양" | "삼양사거리" | "북한산보국문" | "정릉", "1") => e.exit,
        // Of the same kind as exit 1 (45900, 45901, 45902).
        ("삼양", "2") => e.exit,
        // The map has one exit without a number. This kind stands over exit 1 (45968, 45969).
        ("솔샘", "") => "1",
        _ => return None,
    })
}
/// The pillar of Solsaem (26665, 45967, 45968). Those of the other exits are in
/// exit-form.json.
pub fn totem(e: &Entrance) -> Option<Totem> {
    (!WEB_LOOK && e.station == "솔샘").then_some(Totem::Black)
}
/// Stations whose stairs lie within a tall building.
fn housed(e: &Entrance) -> bool {
    e.exit.is_empty() && matches!(e.station, "솔밭공원" | "4.19민주묘지")
}
/// Whether the exit brings a roof from here, see `own_hood` in line2_mouths.rs.
pub fn own(e: &Entrance) -> bool {
    !WEB_LOOK && (canopy(e).is_some() || housed(e))
}
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    match canopy(e) {
        Some(number) => portal(b, e, s, number),
        None => house(b, e, s),
    }
}
/// Large glazed panels line the stairs (32955, 32962, 32966, 32969, 32975, 32978).
pub fn lining(e: &Entrance) -> Option<u32> {
    own(e).then_some(0xe2e3e2)
}
/// Two broad piers, a thin dark roof that rises to the street, a lantern with
/// the number, glass on granite, and a tall plate with the name at the back
/// (19062, 30625, 30638, 45902, 45908, 45913, 45916, 45965).
fn portal(b: &Batch, e: &Entrance, s: &Site, number: &str) {
    const FLAT: f64 = 2.72;
    const PIER: u32 = 0xaaa59f;
    const ROOF: u32 = 0x3d3e41;
    let (point, block) = (s.point, s.block);
    let (w, front, back) = (e.width, -e.length / 2., e.length / 2.);
    let tip = front - js::min(0.75, js::max(0.1, e.apron[2] - 0.2));
    let bend = front + 1.4;
    let under = |v: f64| FLAT + 0.42 * js::max(0., (bend - v) / (bend - tip));
    let u = w / 2. + js::min(0.1, js::max(0., js::min(e.apron[0], e.apron[1])));
    let deep = |v: f64| if v == tip { 0.2 } else { 0.24 };
    let cut = |v: f64| [[-u, under(v), v], [u, under(v), v], [u, under(v) + deep(v), v], [-u, under(v) + deep(v), v]];
    prism(b, s, Mat::PAINT, cut(tip), cut(bend), ROOF);
    prism(b, s, Mat::PAINT, cut(bend), cut(back + 0.1), ROOF);
    let sky = |u: f64, v: f64| point(u, under(v) - 0.006, v);
    let edge = w / 2. - 0.13;
    for [v0, v1] in [[tip + 0.05, bend], [bend, back]] {
        both(b, Mat::PAINT, [sky(-u + 0.04, v0), sky(u - 0.04, v0), sky(u - 0.04, v1), sky(-u + 0.04, v1)], 0xc9cac9);
    }
    // Round lamps in the soffit (19062, 30638).
    for v in [front + 0.2, front + 2.4, front + 4.6] {
        for x in [-0.6, 0.6] {
            block(Mat::LAMP, x, under(v) - 0.02, v, 0.16, 0.02, 0.16, 0xf5f4ea);
        }
    }
    for side in [-1., 1.] {
        let x = side * (w / 2. - 0.2);
        let high = under(front + 0.5) + 0.04;
        block(Mat::BASE, x, high / 2., front + 0.5, 0.42, high, 0.62, PIER);
        for h in [0.75, 1.5, 2.25] {
            block(Mat::BASE, x, h, front + 0.5, 0.426, 0.012, 0.626, 0x7d7873);
        }
        // Plans and rules on both piers.
        block(Mat::PAINT, x, 1.6, front + 0.184, 0.27, 0.46, 0.012, 0x2b2d30);
        block(Mat::PAINT, x, 1.6, front + 0.176, 0.23, 0.38, 0.006, if side > 0. { 0xe3e4de } else if (e.station, number) == ("삼양", "2") { 0xc9d3dc } else { 0xd9cf7a });
        panes(b, s, side * edge, front + 0.85, back, &|_| FLAT - 0.02, 0x9da2a3);
    }
    // Low granite walls hold the landing (19062, 30638, 45969).
    let reach = steps_reach(e, exit_form(e).steps) - 0.3;
    if reach > 0.25 {
        for side in [-1., 1.] {
            block(Mat::BASE, side * (w / 2. - 0.12), 0.1, front - reach / 2., 0.24, 0.72, reach, 0xb7b3ab);
            block(Mat::BASE, side * (w / 2. - 0.12), 0.48, front - reach / 2., 0.28, 0.05, reach + 0.03, 0xc6c2ba);
        }
    }
    let lamp = print(b, &format!("Ui exit number {number}"), 128., 144., 1.15, |p| {
        rect(p, "#1c1d20", 0., 0., 128., 144.);
        write(p, number, 64., 62., 96., 110., "#f0a02c", 700);
        write(p, "출입구", 64., 124., 20., 110., "#f4f4f0", 700);
    });
    let hang = front + 0.45;
    block(Mat::RUBBER, 0., 2.44, hang, 0.56, 0.62, 0.3, 0x1c1d20);
    block(Mat::STEEL, 0., (2.75 + under(hang)) / 2., hang, 0.3, js::max(0.02, under(hang) - 2.74), 0.06, 0x54575a);
    block(lamp, 0., 2.44, hang - 0.154, 0.53, 0.596, 0.006, 0xffffff);
    // The back is glazed on both sides of the plate.
    let end = back - 0.06;
    for side in [-1., 1.] {
        let (near, far) = (side * 0.27, side * (edge - 0.04));
        both(b, Mat::GLASS, [point(near, 1., end), point(far, 1., end), point(far, FLAT, end), point(near, FLAT, end)], 0xa9c4c4);
        block(Mat::STEEL, side * (edge + 0.27) / 2., 2.05, end, edge - 0.27, 0.05, 0.05, 0x9da2a3);
    }
    let plate = print(b, &format!("Ui exit plate {}", e.node), 128., 840., 1., |p| {
        rect(p, "#8d8985", 0., 0., 128., 840.);
        rect(p, "#eceeed", 26., 20., 76., 84.);
        // A plain front view of a train.
        rect(p, "#4a4c4f", 40., 32., 48., 46.);
        rect(p, "#eceeed", 47., 42., 34., 16.);
        rect(p, "#4a4c4f", 36., 86., 56., 6.);
        rect(p, "#efa32a", 22., 126., 84., 92.);
        write(p, number, 64., 174., 76., 78., "#2b2c2e", 700);
        let count = e.station.chars().count() as f64;
        let pitch = js::min(62., 330. / count);
        for (i, t) in e.station.chars().enumerate() {
            write(p, t.encode_utf8(&mut [0; 4]), 64., 248. + pitch * (i as f64 + 0.5), pitch * 0.86, 110., "#f4f4f0", 700);
        }
        write(p, e.en, 64., 274. + pitch * count, 16., 116., "#f4f4f0", 700);
    });
    let post = back + 0.08;
    let low = js::min(0., (s.ground)(0., back + 0.2)) - 0.1;
    let high = 3.3;
    block(Mat::BASE, 0., (low + high) / 2., post, 0.52, high - low, 0.34, 0x8d8985);
    block(plate, 0., high - 1.62, post + 0.174, 0.49, 3.2, 0.006, 0xffffff);
}
/// Room that a house takes beside the stairs.
fn spread(e: &Entrance) -> f64 {
    js::max(0., js::min(js::min(e.apron[0], e.apron[1]), 1.2) - 0.15)
}
/// Whether a tree or a post would stand in one of the houses below.
pub fn in_house(e: &Entrance, u: f64, v: f64, radius: f64) -> bool {
    own(e) && housed(e) && js::abs(u) < e.width / 2. + spread(e) + radius && js::abs(v) < e.length / 2. + 0.6 + radius
}
/// A tall box of pale panels over a glazed ground floor in dark frames
/// (19063, 24784, 26656, 30628; 20270, 26658, 30631, 32960). The real houses
/// are several times as large. This one keeps to the free room of the map.
fn house(b: &Batch, e: &Entrance, s: &Site) {
    const GLASS_TOP: f64 = 3.4;
    const TOP: f64 = 10.4;
    const PANEL: u32 = 0xc9c8c4;
    const FRAME: u32 = 0x4c5054;
    let (point, block) = (s.point, s.block);
    let (front, back) = (-e.length / 2., e.length / 2. + 0.45);
    let (long, mid) = (back - front, (front + back) / 2.);
    let half = e.width / 2. + spread(e);
    let door = e.width / 2. - 0.3;
    let mut low = 0.;
    for u in [-half, half] {
        for v in [front, back] {
            low = js::min(low, (s.ground)(u, v));
        }
    }
    let foot = low - 0.15;
    for side in [-1., 1.] {
        let x = side * (half + e.width / 2.) / 2.;
        let wide = half - e.width / 2.;
        if wide > 0.05 {
            block(Mat::BASE, x, (foot + 0.02) / 2., mid, wide, 0.02 - foot, long, 0x8f9296);
        }
        // Panes between flat dark rails.
        let edge = side * (half - 0.04);
        both(b, Mat::GLASS, [point(edge, 0., front), point(edge, 0., back), point(edge, GLASS_TOP, back), point(edge, GLASS_TOP, front)], 0xa9c4c0);
        for h in [0.12, 0.8, 1.48, 2.16, 2.84] {
            block(Mat::PAINT, edge, h, mid, 0.08, 0.07, long, FRAME);
        }
        let n = js::max(2., js::round(long / 1.6));
        for i in js::range(0., n + 1.) {
            block(Mat::PAINT, edge, GLASS_TOP / 2., front + 0.05 + (long - 0.1) * i / n, 0.09, GLASS_TOP, 0.07, FRAME);
        }
        // The front beside the doors.
        let (p, q) = (side * door, side * half);
        both(b, Mat::GLASS, [point(p, 0., front), point(q, 0., front), point(q, GLASS_TOP, front), point(p, GLASS_TOP, front)], 0xa9c4c0);
        for h in [0.12, 0.8, 1.48, 2.16] {
            block(Mat::PAINT, (p + q) / 2., h, front, half - door, 0.07, 0.08, FRAME);
        }
        for u in [p, q] {
            block(Mat::PAINT, u, GLASS_TOP / 2., front, 0.09, GLASS_TOP, 0.1, FRAME);
        }
        // Door leaves stand open.
        block(Mat::GLASS, side * (door - 0.07), 1.1, front - 0.42, 0.02, 2.1, 0.76, 0xa9c4c0);
        for v in [front - 0.05, front - 0.8] {
            block(Mat::PAINT, side * (door - 0.07), 1.1, v, 0.05, 2.2, 0.06, FRAME);
        }
        block(Mat::PAINT, side * (door - 0.07), 2.17, front - 0.42, 0.05, 0.06, 0.8, FRAME);
    }
    // Panes over the doors.
    both(
        b,
        Mat::GLASS,
        [point(-door, 2.75, front), point(door, 2.75, front), point(door, GLASS_TOP, front), point(-door, GLASS_TOP, front)],
        0xa9c4c0,
    );
    block(Mat::BASE, 0., GLASS_TOP / 2., back - 0.06, 2. * half, GLASS_TOP, 0.12, 0xb9b9b6);
    // A grey ledge under the box.
    let out = js::min(0.3, js::max(0., e.apron[2] - 0.2));
    block(Mat::PAINT, 0., GLASS_TOP + 0.22, mid - out / 2., 2. * half, 0.44, long + out, 0x9ba0a4);
    let from = GLASS_TOP + 0.44;
    let high = TOP - from;
    block(Mat::BASE, 0., from + high / 2., mid, 2. * half, high, long, PANEL);
    for h in js::upto(from + 1.1, TOP - 0.5, 1.1) {
        block(Mat::BASE, 0., h, mid, 2. * half + 0.012, 0.014, long + 0.012, 0xa3a29f);
    }
    // Solbat Park (exit 2) is of glass from the corner on the left of the doors. A strip of
    // louvres and a blank wall follow on the front (26655, 24784, 30628).
    let glazed = e.station == "솔밭공원";
    if glazed {
        const PANE: u32 = 0x94a9ab;
        const BAR: u32 = 0x5b6063;
        let [u0, u1] = [-0.2 * half, half];
        let end = front + long * 0.66;
        let (mu, mv) = ((u0 + u1) / 2., (front + end) / 2.);
        block(Mat::PAINT, mu, from + high / 2., front - 0.012, u1 - u0, high - 0.1, 0.02, PANE);
        block(Mat::PAINT, half + 0.012, from + high / 2., mv, 0.02, high - 0.1, end - front, PANE);
        for t in [0., 0.14, 0.21, 0.37, 0.58, 0.65, 0.81, 1.] {
            let h = from + 0.05 + t * (high - 0.1);
            block(Mat::PAINT, mu, h, front - 0.03, u1 - u0 + 0.05, 0.05, 0.05, BAR);
            block(Mat::PAINT, half + 0.03, h, mv, 0.05, 0.05, end - front, BAR);
        }
        for i in js::range_to(0., 6.) {
            block(Mat::PAINT, u0 + (u1 - u0) * i / 6., from + high / 2., front - 0.03, 0.05, high - 0.1, 0.05, BAR);
            block(Mat::PAINT, half + 0.03, from + high / 2., front + (end - front) * i / 6., 0.05, high - 0.1, 0.05, BAR);
        }
        let (u, w) = (-0.3 * half, 0.2 * half);
        block(Mat::PAINT, u, from + high / 2., front - 0.01, w, high - 0.1, 0.03, 0x85888a);
        for h in js::upto(from + 0.15, TOP - 0.15, 0.24) {
            block(Mat::PAINT, u, h, front - 0.03, w - 0.04, 0.05, 0.03, 0xa9acad);
        }
    }
    // Louvres from top to bottom (26656, 30631).
    for side in [-1., 1.].into_iter().filter(|_| !glazed) {
        block(Mat::PAINT, side * (half + 0.01), from + high / 2., mid + long * 0.12, 0.03, high - 0.1, 1.2, 0x85888a);
        for h in js::upto(from + 0.15, TOP - 0.15, 0.24) {
            block(Mat::PAINT, side * (half + 0.03), h, mid + long * 0.12, 0.03, 0.05, 1.16, 0xa9acad);
        }
    }
    block(Mat::BASE, 0., TOP + 0.05, mid, 2. * half + 0.06, 0.1, long + 0.06, 0x8f9296);
    for v in [front + 1.2, front + 3.4] {
        block(Mat::LAMP, 0., GLASS_TOP - 0.02, v, 0.9, 0.03, 0.3, 0xf3f4e6);
    }
    let board = print(b, &format!("Ui house {}", e.node), 720., 96., 1.05, |p| {
        rect(p, "#4b4643", 0., 0., 720., 96.);
        rect(p, "#a3c62f", 24., 26., 44., 44.);
        write(p, e.station, 250., 50., 50., 330., "#f6f5ee", 700);
        write(p, e.en, 540., 52., 24., 230., "#f6f5ee", 700);
        // Its number at the far end (24784, 30628, and 20270, 30631 at 4.19).
        write(p, "2", 690., 52., 46., 40., "#f0bd16", 700);
    });
    block(Mat::PAINT, 0., 2.52, front - 0.04, 2. * door, 0.44, 0.16, 0x4b4643);
    let wide = js::min(2. * door - 0.1, 2.9);
    block(board, 0., 2.52, front - 0.124, wide, wide * 0.1333, 0.006, 0xffffff);
}
