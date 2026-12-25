//! Line 1 south of the river, from Suwon to Cheonan and Sinchang: the walls, the
//! ceilings and what stands along the walls in the ticket halls, and the drink
//! machines on the platforms. The walls of k1n_survey.rs say where there is room in
//! a common hall. Colours and kinds of things are read off the photographs named at
//! each piece. Where a piece stands and how large it is are estimates. The words and
//! pictures are our own.
use super::canopies::vendors;
use super::k1n_far::{case, desk, library};
use super::k1n_survey::Face::*;
use super::k1n_survey::{Face, Room, Spot};
use super::line2_halls::Upper;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{DOOR_HEAD, Hall, MOUTH_WIDTH, ROOM, door_span};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{GLOSS_PAVING, Wall, finish_materials};

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code.starts_with("K1")
}

// ---- Ticket halls ----

const STEEL_DOOR: u32 = 0xb4babc;

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) {
        return;
    }
    let build = match id {
        "P155" => suwon,
        "P156" => seryu,
        "P157" => byeongjeom,
        "P157-1" => seodongtan,
        "P158" => sema,
        "P159" => osan_college,
        "P160" => osan,
        "P161" => jinwi,
        "P162" => songtan,
        "P163" => seojeongni,
        "P164" => jije,
        "P165" => pyeongtaek,
        "P166" => seonghwan,
        "P167" => jiksan,
        "P168" => dujeong,
        "P169" => cheonan,
        "P170" => bongmyeong,
        "P171" => ssangyong,
        "P172" => asan,
        "P173" => tangjeong,
        "P174" => baebang,
        "P176" => onyang,
        "P177" => sinchang,
        _ => return,
    };
    finish_materials(&b.kit);
    let (site, top) = (upper.hall, upper.top);
    match id {
        "P157" => triangles(b, site),
        // 26857, 29657, 31588, 37494, 37500.
        "P160" => patches(b, site, top, [0xd59aa6, 0x7fb0b4]),
        // 29651, 31578, 34898, 34899, 37468.
        "P163" => patches(b, site, top, [0xc98a5c, 0xb9a68e]),
        // 29642, 31560, 31561.
        "P167" => patches(b, site, top, [0x7fa6cc, 0xd8b66a]),
        "P166" => red_ribs(b, site, top),
        "P173" => {
            slats(b, site, top);
            for &[d, x, r, high] in upper.posts {
                fins(b, [d, x], site.y, r, high);
            }
        }
        _ => {}
    }
    let mut room = Room::new(b, upper);
    // Nothing stands before the windows of the halls on a deck.
    if let Some(sides) = site.windows {
        for (face, [u, v]) in [Left, Right].into_iter().zip(sides) {
            room.reserve(face, [u - site.gate, v - site.gate]);
        }
    }
    build(&mut room);
}

fn door(room: &mut Room, face: Face, near: f64, color: u32, text: &str) {
    if let Some(s) = room.slot(face, near, 1.2) {
        s.doorway(color, text);
    }
}
fn shop(room: &mut Room, wide: f64, board: &str, frame: u32) {
    if let Some(s) = room.slot(Left, 14.2, wide) {
        s.shop(wide, board, "편의점", frame);
    }
}
fn office(room: &mut Room, text: &str) {
    if let Some(s) = room.slot(Right, 1.9, 2.2) {
        desk(room.b, &s, text, 0xb5dbe8);
    }
}
fn cabinet(room: &mut Room, color: u32, head: &str, text: &str) {
    if let Some(s) = room.slot(Left, 1.6, 0.84) {
        s.cabinet(color, head, text);
    }
}
fn posters(room: &mut Room, near: f64, frame: u32) {
    if let Some(s) = room.slot(End, near, 1.6) {
        case(room.b, &s, frame, 3);
    }
}
fn bench(room: &mut Room, near: f64) {
    if let Some(s) = room.slot(End, near, 1.9) {
        s.bench(1.8);
    }
}
fn touch(room: &mut Room, near: f64) {
    if let Some(s) = room.slot(End, near, 0.7) {
        s.touch_plan();
    }
}
fn lit(room: &mut Room, near: f64, picture: &str) {
    if let Some(s) = room.slot(End, near, 0.9) {
        s.timetable(picture);
    }
}

/// Suwon.
fn suwon(room: &mut Room) {
    // 38387.
    room.adjuster(Left, -1.65);
    // The dark machine that lends books (38382).
    if let Some(s) = room.slot(Right, 2.05, 2.5) {
        library(room.b, &s, true);
    }
    // 31974, 31977.
    door(room, Right, 4.2, STEEL_DOOR, "역무실");
    // Three white telephones on their posts (38379).
    if let Some(s) = room.slot(End, -1.2, 1.7) {
        for u in [-0.55, 0., 0.55] {
            s.block(Mat::STEEL, [u, 0.55, 0.], [0.2, 1.1, 0.08], 0xc3c8ca);
            s.phone(u, 0xe2e5e6);
        }
    }
    // The blue cash machine beside the grey ones (38386).
    if let Some(s) = room.slot(End, 0.9, 0.84) {
        s.cabinet(0x2a5fb4, "#24428c", "현금 인출기");
    }
}
/// Seryu.
fn seryu(room: &mut Room) {
    // The window under a blue blind and the green lit sheet (47130).
    office(room, "역무실");
    lit(room, 0., "#7ac243");
}
/// Byeongjeom.
fn byeongjeom(room: &mut Room) {
    // 35914.
    room.adjuster(Left, -1.65);
    // White doors in two blocks (35908, 35909).
    if let Some(s) = room.slot(End, -1.2, 1.8) {
        s.lockers(0xe9ebea);
    }
    // 35910.
    lit(room, 0.8, "#b9d3dc");
    // 35913.
    door(room, Left, -8., STEEL_DOOR, "화장실");
    // 29203.
    shop(room, 3.6, "#3a3e42", 0x33373a);
    // A grey machine and a pale blue one (33150, 35905), the grey doors (35912).
    room.vending(Right, 2.05, &[0x8d9396, 0xb9cdd8]);
    door(room, Right, 4., 0xc9cbcb, "역무실");
    // 35911.
    cabinet(room, 0xaeb3b5, "#24509a", "보증금 환급기");
}
/// Seodongtan.
fn seodongtan(room: &mut Room) {
    // 40365.
    room.adjuster(Left, -1.65);
    // Two pale yellow machines and the grey door beside them (40364).
    if let Some(s) = room.slot(End, -1.2, 1.7) {
        for (u, text) in [(-0.42, "과자"), (0.42, "시원한 음료")] {
            // The spots are taken as one, so each stands to its own side.
            let at = Spot { b: s.b, y: s.y, face: End, at: s.at + u, line: s.line };
            at.cabinet(0xe8e39a, "#c9762f", text);
        }
    }
    // The cash machine in its blue case (40363).
    if let Some(s) = room.slot(End, 0.4, 0.84) {
        s.cabinet(0x2a5fb4, "#24428c", "현금 인출기");
    }
    door(room, End, 1.6, STEEL_DOOR, "역무실");
}
/// Sema.
fn sema(room: &mut Room) {
    // Dark frames round both doors (37520).
    door(room, Left, -8., 0x2c3033, "화장실");
    // Two grey machines and the plank beside them (37521, 37522).
    room.vending(Right, 2.05, &[0x8d9396, 0x6f767a]);
    bench(room, 1.1);
    // 37521, 37522.
    posters(room, -1.1, 0x4a4e52);
    // 37519.
    door(room, Right, 4., 0xa9b4bb, "역무실");
}
/// Osan College.
fn osan_college(room: &mut Room) {
    // 31593, 34904, 37507.
    room.windows([2.25, 2.85], 0xd9dcda);
    // 34903.
    shop(room, 3.6, "#1f2426", 0x33373a);
    // 37507.
    if let Some(s) = room.slot(Right, 2.05, 2.5) {
        library(room.b, &s, true);
    }
    // Grey leaves between blue posts (37510).
    door(room, Right, 4.2, 0x2f62ae, "역무실");
    // 37509. The wall inside the gates has room for one, the other stands before them.
    room.vending(Left, -8., &[0x7f868a]);
    room.vending(Left, 1.6, &[0xb4b9bc]);
    // 34904.
    bench(room, -1.1);
    // The plan for the fingers (37508) and the lit sheet (37511).
    touch(room, 0.4);
    lit(room, 1.4, "#d9a0c0");
}
/// Osan.
fn osan(room: &mut Room) {
    // 31589, 31591.
    room.windows([2.25, 2.85], 0x2f7f78);
    // 37501.
    room.adjuster(Left, -1.65);
    // Blue all over (37496).
    cabinet(room, 0x2440b4, "#1c2f86", "현금 인출기");
    // 37498.
    room.vending(Right, 2.05, &[0xb4b9bc, 0x8d9396]);
    // Green glass (37499).
    door(room, Right, 4., 0x8fb8a8, "고객지원실");
    // 37497.
    posters(room, -1.1, 0x4a4e52);
    // 26857.
    bench(room, 1.1);
}
/// Jinwi.
fn jinwi(room: &mut Room) {
    // 25142, 31583.
    room.windows([2.25, 2.85], 0x9aa0a2);
    // Dark walls round the glass door (37488).
    door(room, Left, -8., 0x2c3033, "화장실");
    // 37486.
    room.vending(Right, 2.05, &[0xc3c8ca, 0x8d9396]);
    // The green door and the window beside it (37489).
    door(room, Right, 4., 0x2f6f62, "역무실");
    // 37490, 37485.
    posters(room, -1.1, 0x3a3e42);
    touch(room, 0.8);
}
/// Songtan.
fn songtan(room: &mut Room) {
    // 37480.
    room.adjuster(Left, -1.65);
    // A black front (29653, 34900, 47157).
    shop(room, 3.6, "#1f2426", 0x24282b);
    // 37479.
    office(room, "역무실");
    // Cream leaves (37476).
    door(room, Right, 4., 0xe0d8c0, "고객지원실");
    // Two dark machines (37474). The wall inside the gates has room for one,
    // the other stands before them.
    room.vending(Left, -8., &[0x4a4e52]);
    room.vending(Left, 1.6, &[0x4a4e52]);
    // The blue desk for the fingers (37475), the lit sheet (37477).
    touch(room, -0.9);
    lit(room, 0.6, "#2f3fb0");
}
/// Seojeong-ri.
fn seojeongni(room: &mut Room) {
    // 31579, 37464, 46939.
    room.windows([2.25, 2.85], 0x2f4a48);
    // 37469.
    room.adjuster(Left, -1.65);
    // 29651, 34899.
    shop(room, 3.6, "#d97a34", 0x4a4e52);
    // The pale machine that lends books (37463, 46938).
    if let Some(s) = room.slot(Right, 2.05, 2.5) {
        library(room.b, &s, false);
    }
    // 37467.
    door(room, Right, 4.2, STEEL_DOOR, "역무실");
    // 37468.
    door(room, Left, -8., STEEL_DOOR, "화장실");
    // The plan on a wooden stand (37466).
    touch(room, 0.);
}
/// Pyeongtaek Jije.
fn jije(room: &mut Room) {
    // 29649, 31574, 31575.
    room.windows([2.25, 2.85], 0x9aa5a2);
    // 29648, 34896.
    shop(room, 3.6, "#5f7378", 0x8d9294);
    // 37443.
    room.vending(Right, 2.05, &[0xe2e5e6, 0xc3c8ca]);
    // 37455.
    door(room, Right, 4., 0xa9afae, "역무실");
    // 37456.
    door(room, Left, -8., 0xc9cbc6, "화장실");
    // 37444, 29649.
    touch(room, -0.9);
    bench(room, 0.8);
}
/// Pyeongtaek.
fn pyeongtaek(room: &mut Room) {
    // 37436.
    room.adjuster(Left, -1.65);
    // A long block of white doors in a dark case (37427).
    if let Some(s) = room.slot(End, -1.3, 1.8) {
        s.lockers(0xe6e8e8);
    }
    // The grey door beside it (37427) and the white room for infants (37430).
    door(room, End, 1.2, 0x9aa3a8, "역무실");
    door(room, Right, 1.7, 0xd9dcd4, "수유방");
}
/// Seonghwan.
fn seonghwan(room: &mut Room) {
    // 31564, 31565, 37410.
    room.windows([2.25, 2.85], 0x33504a);
    // Two steel machines side by side (37413).
    room.adjuster(Left, -1.65);
    cabinet(room, 0xaeb3b5, "#2f8fd0", "보증금 환급기");
    // Green glass in steel (34892).
    office(room, "역무실");
    door(room, Right, 4., 0x2f6f62, "고객지원실");
    // The white box for photographs (37409).
    if let Some(s) = room.slot(End, -1.5, 0.84) {
        s.cabinet(0xe9ebea, "#3a3a5c", "증명사진");
    }
    // 37410, 37411.
    posters(room, 0.4, 0x7d8386);
}
/// Jiksan.
fn jiksan(room: &mut Room) {
    // 31560, 31561, 31562.
    room.windows([2.25, 2.85], 0x33302e);
    // 37404.
    room.adjuster(Left, -1.65);
    // Sheets of green glass (37403).
    door(room, Left, -8., 0x8fb8a8, "화장실");
    // 37403, 37402.
    door(room, Right, 1.9, 0xa3c0b4, "역무실");
    door(room, Right, 4., 0xa9c4b0, "고객지원실");
    // 37401.
    posters(room, 0., 0x8d9396);
}
/// Dujeong.
fn dujeong(room: &mut Room) {
    // 30976, 33179, 36048.
    room.windows([2.25, 2.85], 0x4a4442);
    // 36050.
    room.adjuster(Left, -1.65);
    // 36044.
    door(room, Left, -8., 0x5a6064, "화장실");
    // 36049, 36052.
    room.vending(Right, 2.05, &[0x3a3e42, 0xc3c8ca]);
    // Glass leaves (36045, 36048).
    door(room, Right, 4., 0x7fa8a4, "역무실");
    // 36045, 36046.
    posters(room, -1.1, 0x2c3033);
    // Black seats on a steel beam (36049).
    if let Some(s) = room.slot(End, 1.1, 1.9) {
        s.block(Mat::STEEL, [0., 0.34, 0.3], [1.8, 0.06, 0.06], 0xaeb3b5);
        for u in [-0.66, -0.22, 0.22, 0.66] {
            s.block(Mat::PAINT, [u, 0.42, 0.1], [0.42, 0.05, 0.42], 0x24272a);
            s.block(Mat::PAINT, [u, 0.68, 0.06], [0.42, 0.44, 0.04], 0x24272a);
        }
        for u in [-0.7, 0.7] {
            s.block(Mat::STEEL, [u, 0.16, 0.14], [0.05, 0.32, 0.34], 0xaeb3b5);
        }
    }
}
/// Cheonan.
fn cheonan(room: &mut Room) {
    // The long row of windows for tickets (27917).
    if let Some(s) = room.slot(End, 0., 2.2) {
        desk(room.b, &s, "표 사는 곳", 0xd3dde0);
    }
}
/// Bongmyeong.
fn bongmyeong(room: &mut Room) {
    // 31557, 37391.
    room.windows([2.25, 2.85], 0xb4babc);
    // 37395.
    room.adjuster(Left, -1.65);
    // 25341, 37392.
    office(room, "역무실");
    door(room, Right, 4., 0x8a9d96, "고객지원실");
    // 37393, 37394.
    door(room, Left, -8., 0xc9cbc9, "화장실");
    lit(room, 0., "#c4d94a");
}
/// Ssangyong.
fn ssangyong(room: &mut Room) {
    // The glass to the street (31554, 37384), here above the boards.
    room.windows([2.25, 2.85], 0xc3c8ca);
    // 37385.
    room.adjuster(Left, -1.65);
    // 37384.
    door(room, Left, -8., 0x9aa3a8, "화장실");
    // 37381.
    room.vending(Right, 2.05, &[0xc3c8ca, 0xe0c23c]);
    // 37383.
    door(room, Right, 4., 0xb9ccc8, "수유실");
    // 34888, 37380.
    bench(room, -1.1);
    touch(room, 0.6);
    // 29638.
    lit(room, 1.6, "#5fbf4a");
}
/// Asan.
fn asan(room: &mut Room) {
    // 37365.
    room.adjuster(Left, -1.65);
    // The blue one beside the gates (31546, 37364).
    cabinet(room, 0x24428c, "#1c2f6c", "보증금 환급기");
    // 29636, 34886.
    shop(room, 3.4, "#24282b", 0x8d9294);
    // 37359.
    office(room, "승차권 변경 · 반환");
    door(room, Right, 4., 0xaab4b8, "역무실");
    // 37360.
    door(room, Left, -8., STEEL_DOOR, "화장실");
}
/// Tangjeong.
fn tangjeong(room: &mut Room) {
    // Dark all over (37350, 45436).
    cabinet(room, 0x3a3e42, "#24428c", "교통카드 정산기");
    // 37348, 45446.
    door(room, Left, -8., 0xc3c8c6, "화장실");
    // 37346.
    room.vending(Right, 2.05, &[0x7d8386, 0x9aa0a4]);
    // Frosted leaves in steel (37347, 45443).
    door(room, Right, 4., 0xb9ccd0, "역무실");
    // Behind glass (34884, 45440).
    bench(room, 0.);
}
/// Baebang.
fn baebang(room: &mut Room) {
    // 37340.
    room.adjuster(Left, -1.65);
    // Green glass under a blue board (37337).
    office(room, "역무실");
    // 37338.
    door(room, Right, 4., 0xc4c6c0, "고객지원실");
    // 37336.
    touch(room, 0.);
}
/// Onyang Oncheon.
fn onyang(room: &mut Room) {
    // 37325.
    room.adjuster(Left, -1.65);
    // 34882.
    shop(room, 3.4, "#1f2426", 0x3a3e42);
    // White machines for tickets beside the window (37328, 37329).
    office(room, "표 사는 곳");
    door(room, Right, 4., 0xc4cbcb, "역무실");
    // 37326.
    door(room, Left, -8., 0x5f676b, "화장실");
    // 37322, 37323.
    if let Some(s) = room.slot(End, -1.3, 0.84) {
        s.cabinet(0xdfe08a, "#c9762f", "시원한 음료");
    }
    lit(room, 0.4, "#e2a0b4");
}
/// Sinchang.
fn sinchang(room: &mut Room) {
    // Panes high in the walls (26862, 26863, 29629).
    room.windows([2.3, 2.85], 0xc3c8ca);
    // 37311.
    room.adjuster(Left, -1.65);
    // 26863, 37306.
    shop(room, 2.8, "#4a5458", 0x7f898c);
    // 26862, 37307.
    office(room, "역무실");
    door(room, Right, 4., 0x6f9a94, "고객 쉼터");
    // 37308.
    door(room, Left, -8., 0xb0522c, "화장실");
    // 37310, 37309.
    posters(room, -1.1, 0x8d9396);
    bench(room, 1.1);
}

// ---- Floors, ceilings and columns ----

/// Byeongjeom: black triangles point at each other in the brown grey floor (30914,
/// 35905, 35907, 35913). Only outside the gates.
fn triangles(b: &Batch, hall: &Hall) {
    let &Hall { y, z, gate, left, right, .. } = hall;
    let mid = (left + right) / 2.;
    for (i, d) in js::upto(gate + 3.2, z - 3.6, 3.6).enumerate() {
        for x in [mid - 4.2, mid, mid + 4.2] {
            let x = x + if i % 2 == 0 { 0. } else { 2.1 };
            if x < left + 1.2 || x > right - 1.2 {
                continue;
            }
            for s in [-1., 1.] {
                let at = |u: f64, v: f64| b.coord(d + u, x + v, y + 0.004);
                // Blunt at the tip. Both run the same way round.
                let (tip, foot) = (s * 0.04, s * 0.85);
                let (p, q) = (js::min(tip, foot), js::max(tip, foot));
                let half = |u: f64| if u == foot { 0.8 } else { 0.03 };
                b.quad(GLOSS_PAVING, at(p, half(p)), at(q, half(q)), at(q, -half(q)), at(p, -half(p)), 0x35373a, 2.4);
            }
        }
    }
}
/// A sheet under the ceiling, as bright as the panels round it.
fn overhead(b: &Batch, [u, v]: [f64; 2], [l, r]: [f64; 2], h: f64, color: u32) {
    let bright = |_: f64, _: f64, _: f64| 1.8;
    let glow = Sweep { lum: Some(&bright), ..Sweep::default() };
    b.sweep_with(Mat::BASE, u, v, &[P(l, h), P(r, h)], color, 1., 3.2, glow);
}
/// Panels in two colours between the rows of lamps. Their order is an estimate.
fn patches(b: &Batch, hall: &Hall, top: f64, colors: [u32; 2]) {
    let &Hall { a, z, gate, left, right, .. } = hall;
    let first = gate - js::floor((gate - a - 1.) / 3.) * 3.;
    for (i, d) in js::upto(first, z - 2.3, 3.).enumerate() {
        for (j, x) in js::upto(left + 0.6 + (i % 3) as f64 * 1.2, right - 1.3, 3.6).enumerate() {
            overhead(b, [d + 0.9, d + 2.1], [x, x + 1.2], top - 0.006, colors[(i + j) % 2]);
        }
    }
}
/// Seonghwan: red ribs under the barrel over the open floor (29643, 31563). The
/// barrel is that of concourse.rs for `ARCH` and `GIRTH` of its row.
fn red_ribs(b: &Batch, hall: &Hall, top: f64) {
    const ARCH: f64 = 1.9;
    const GIRTH: f64 = 0.42;
    const FOOT: f64 = 0.26;
    const PARTS: f64 = 14.;
    let &Hall { z, gate, left, right, .. } = hall;
    let aisle = (right - left) * if hall.flights.len() == 1 { 0.27 } else { 0.34 };
    let (mid, half) = ((left + right) / 2., (right - left) / 2. - aisle - GIRTH - 0.35);
    let at = |d: f64, i: f64| {
        let t = PI * i / PARTS;
        b.coord(d, mid - js::cos(t) * (half - 0.12), top + FOOT + js::pow(js::sin(t), 0.8) * (ARCH - FOOT) - 0.1)
    };
    for d in js::upto(gate + 4., z - 2.6, 2.4) {
        for i in js::range(0., PARTS) {
            b.rod(Mat::PAINT, at(d, i), at(d, i + 1.), 0.07, 0xa23c4a, 0.14);
        }
    }
}
/// Tangjeong: white slats along the hall under a dark ceiling (31543, 42586, 45436,
/// 45438, 45448).
fn slats(b: &Batch, hall: &Hall, top: f64) {
    let &Hall { a, z, left, right, .. } = hall;
    for x in js::upto(left + 0.2, right - 0.2, 0.36) {
        overhead(b, [a + 0.1, z - 0.1], [x, x + 0.14], top - 0.02, 0xe6e4de);
    }
}
/// Tangjeong: white fins up the broad columns that spread out under the ceiling
/// (29634, 42586, 45441, 45445).
fn fins(b: &Batch, [d, x]: [f64; 2], y: f64, r: f64, high: f64) {
    const COUNT: f64 = 36.;
    let bend = high - 0.75;
    for i in js::range(0., COUNT) {
        let (u, v) = (js::cos(2. * PI * i / COUNT), js::sin(2. * PI * i / COUNT));
        let at = |out: f64, up: f64| b.coord(d + u * (r + out), x + v * (r + out), y + up);
        b.rod(Mat::PAINT, at(0.03, 0.16), at(0.03, bend), 0.03, 0xeeece6, 0.06);
        b.rod(Mat::PAINT, at(0.03, bend), at(0.26, high - 0.3), 0.03, 0xeeece6, 0.06);
        b.rod(Mat::PAINT, at(0.26, high - 0.3), at(0.75, high - 0.05), 0.03, 0xeeece6, 0.06);
    }
}

// ---- Walls ----

/// A course of the walls: material and its pitch, both heights, how far before the
/// wall it lies, and its colour.
type Course = ((Mat, f64), [f64; 2], f64, u32);

/// `runs` are the stretches of the left and the right wall beside shops and
/// passages.
pub fn walls(b: &Batch, id: &str, hall: &Hall, runs: &[Vec<[f64; 2]>; 2]) {
    if !ours(b) {
        return;
    }
    let of = |wall: Wall| (wall.material(), wall.pitch());
    let plain = (Mat::BASE, 1.);
    let course: Course = match id {
        // White panels inside the gates, stone outside them (31597, 31598, 37519,
        // 37520, 37521, 37522; 284, 25142, 31584, 37487, 37489, 37490).
        "P158" | "P161" => (of(Wall::Panel), [0.13, hall.high.unwrap_or(ROOM)], 0.006, 0xe2e3e0),
        // Pinkish stone under the pale one (31590, 37494, 37495).
        "P160" => (of(Wall::Granite), [0.13, 1.], 0.008, 0xcdb8a6),
        // Grey stone under pale panels (31575, 37444, 37455, 37456).
        "P164" => (of(Wall::Granite), [0.13, 1.2], 0.008, 0x9fa2a3),
        // Pink band (37401, 37402, 37403).
        "P167" => (plain, [1., 1.2], 0.007, 0xd7b8a9),
        // Pale band (37338, 37339, 37340).
        "P174" => (plain, [1.1, 1.3], 0.007, 0xcfd2cf),
        // Dark band (31537, 37325, 37326, 37327, 37329).
        "P176" => (plain, [1.1, 1.32], 0.007, 0x84898c),
        "P168" => return uprights(b, hall, runs),
        _ => return,
    };
    finish_materials(&b.kit);
    let inside = matches!(id, "P158" | "P161");
    sides(b, hall, runs, if inside { hall.gate - 0.8 } else { hall.z }, course);
    if !inside {
        far_end(b, hall, course);
    }
    near_end(b, hall, course);
}
/// Dujeong: broad dark stripes up the white walls (29241, 34661, 36044, 36045,
/// 36046, 36049, 36050).
fn uprights(b: &Batch, hall: &Hall, runs: &[Vec<[f64; 2]>; 2]) {
    let &Hall { y, left, right, .. } = hall;
    let top = hall.high.unwrap_or(ROOM);
    for (i, (x, s)) in [(left, 1.), (right, -1.)].into_iter().enumerate() {
        for &[from, to] in &runs[i] {
            for u in js::upto(from + 1., to - 0.6, 2.6) {
                b.sweep(Mat::BASE, u, u + 0.45, &[P(x + s * 0.007, y + 0.13), P(x + s * 0.007, y + top)], 0x85868a, 1., 3.2);
            }
        }
    }
}
fn sides(b: &Batch, hall: &Hall, runs: &[Vec<[f64; 2]>; 2], until: f64, ((key, pitch), [low, high], out, color): Course) {
    let &Hall { y, left, right, .. } = hall;
    for (i, (x, s)) in [(left, 1.), (right, -1.)].into_iter().enumerate() {
        for &[from, to] in &runs[i] {
            let to = js::min(to, until);
            if to - from > 0.3 {
                b.sweep(key, from, to, &[P(x + s * out, y + low), P(x + s * out, y + high)], color, pitch, 3.2);
            }
        }
    }
}
/// The same between the ways out.
fn far_end(b: &Batch, hall: &Hall, course: Course) {
    let &Hall { left, right, mouths, .. } = hall;
    let half = MOUTH_WIDTH / 2.;
    let (m, n) = (js::min(mouths[0], mouths[1]), js::max(mouths[0], mouths[1]));
    for across in [[left, m - half], [m + half, n - half], [n + half, right]] {
        sheet(b, hall.y, hall.z - course.2, across, course.1, course);
    }
}
/// The same round the doors to the platforms.
fn near_end(b: &Batch, hall: &Hall, course: Course) {
    if !hall.doors {
        return;
    }
    let mut doors: Vec<[f64; 2]> = hall.flights.iter().map(door_span).collect();
    js::sort_by(&mut doors, |p, q| p[0] - q[0]);
    let (d, [low, high]) = (hall.a + course.2, course.1);
    let mut from = hall.left;
    for [l, r] in doors.into_iter().chain([[hall.right; 2]]) {
        sheet(b, hall.y, d, [from, l], [low, high], course);
        if high > DOOR_HEAD {
            sheet(b, hall.y, d, [l, r], [DOOR_HEAD, high], course);
        }
        from = r;
    }
}
fn sheet(b: &Batch, y: f64, d: f64, [l, r]: [f64; 2], [low, high]: [f64; 2], ((key, pitch), _, _, color): Course) {
    if r - l > 0.02 {
        let at = |x: f64, h: f64| b.coord(d, x, y + h);
        b.quad(key, at(l, low), at(l, high), at(r, high), at(r, low), color, pitch);
    }
}

// ---- Platforms ----

/// Two machines in one case on a platform, `[d, x, f]` at the middle of its foot,
/// facing side `s`: Byeongjeom (35917), Sema (37524), Osan College (37514), Jinwi
/// (37493), Songtan (37483), Pyeongtaek Jije (37460), Pyeongtaek (37440), Ssangyong
/// (37388), Asan (37370), Onyang Oncheon in red (37334) and Sinchang (37317).
pub fn drinks(b: &Batch, id: &str, [d, x, f]: [f64; 3], s: f64) -> bool {
    const ORANGE: u32 = 0xd98a2e;
    if !ours(b) {
        return false;
    }
    let (frame, stripe, paint) = match id {
        "P157" => (0xc9cdce, None, [0xb4b9bc, 0xdfe2e2]),
        "P158" | "P159" | "P161" => (0x8f979c, None, [0x9aa3a9, 0xb4b9bc]),
        "P162" | "P165" | "P172" => (0x4f5458, Some(ORANGE), [0x5f6468, 0xb4b9bc]),
        "P164" => (0xb4b9bc, None, [0xb4b9bc, 0xc3c8ca]),
        "P171" => (0xb4b9bc, None, [0xc3c8ca, 0xc2352b]),
        "P177" => (0x5f666a, None, [0xb4b9bc, 0xe2e5e6]),
        "P176" => (0xa82a30, None, [0x9aa0a4, 0xb4b9bc]),
        _ => return false,
    };
    vendors(b, d, x, f, s, &paint, false);
    b.box_(Mat::PAINT, d, x, f + 1.95, 0.86, 0.16, 2.72, frame);
    b.box_(Mat::PAINT, d, x - s * 0.41, f + 0.95, 0.04, 1.84, 2.48, frame);
    for k in [-1., 1.] {
        b.box_(Mat::PAINT, d + k * 1.3, x, f + 0.935, 0.86, 1.87, 0.12, frame);
        if let Some(color) = stripe {
            b.box_(Mat::PAINT, d + k * 1.364, x, f + 0.95, 0.5, 1.8, 0.012, color);
        }
    }
    true
}
