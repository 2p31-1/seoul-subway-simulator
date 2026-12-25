//! What sets the ticket halls of Line 1 between Gaebong and Jung-dong apart, and
//! the machines on their platforms. The walls of k1n_survey.rs say where there
//! is room. Colours and kinds of things are read off the photographs named at
//! each piece. Where a piece stands and how large it is are estimates. The words
//! and pictures are our own.
use super::canopies::vendors;
use super::hall_fittings::print;
use super::k1n_survey::Face::*;
use super::k1n_survey::{Room, Spot};
use super::line2_halls::Upper;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{Hall, rect, write};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{GLOSS_PAVING, Wall, finish_materials};

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code.starts_with("K1")
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || upper.hall.windows.is_some() {
        return;
    }
    let build = match id {
        "143" => gaebong,
        "144" => oryu_dong,
        "146" => yeokgok,
        "147" => sosa,
        "148" => bucheon,
        "149" => jung_dong,
        _ => return,
    };
    finish_materials(&b.kit);
    if id == "149" {
        triangles(b, upper.hall);
    }
    build(&mut Room::new(b, upper));
}

/// Gaebong.
fn gaebong(room: &mut Room) {
    // 35890.
    room.adjuster(Left, -1.65);
    // 35885.
    if let Some(s) = room.slot(Left, 1.6, 0.84) {
        s.cabinet(0xb4b9bb, "#2b2f33", "보증금 환급기");
    }
    // White and grey (34624).
    if let Some(s) = room.slot(Left, 13.5, 3.) {
        s.shop(3., "#5f676c", "편의점", 0xd9dcdb);
    }
    // White doors (35886).
    if let Some(s) = room.slot(Left, 16.1, 1.8) {
        s.lockers(0xe6e8e7);
    }
    // 35887.
    room.vending(Right, 1.98, &[0xe2e5e6, 0x9fa3a6]);
    // The green and white one, and the machine for papers beside it (35887).
    if let Some(s) = room.slot(End, -1.05, 2.5) {
        books(&s, &GREEN);
    }
    if let Some(s) = room.slot(End, 1.2, 0.84) {
        s.cabinet(0xe6e8e8, "#24428c", "무인 민원발급기");
    }
}
/// Oryu-dong.
fn oryu_dong(room: &mut Room) {
    // 35880.
    room.adjuster(Left, -1.65);
    // 35877.
    if let Some(s) = room.slot(Left, 1.6, 0.84) {
        s.cabinet(0xb4b9bb, "#2b2f33", "보증금 환급기");
    }
    // 34621.
    if let Some(s) = room.slot(Left, 13.5, 3.) {
        s.shop(3., "#3f4347", "편의점", 0xaeb3b5);
    }
    // White doors (35872).
    if let Some(s) = room.slot(Left, 16.1, 1.8) {
        s.lockers(0xe6e8e7);
    }
    // 53841.
    if let Some(s) = room.slot(Right, -1.4, 0.7) {
        s.touch_plan();
    }
    // The booth for pictures and the telephone (35873).
    if let Some(s) = room.slot(Right, -7.6, 1.6) {
        super::k4_survey::photo_booth(room.b, &s);
    }
    // 35874.
    room.vending(Right, 1.98, &[0xe2e5e6, 0x9fa3a6]);
    if let Some(s) = room.slot(Right, 3.6, 0.5) {
        s.phone(0., 0xb1b6b8);
    }
    // 35875.
    if let Some(s) = room.slot(End, -1.05, 2.5) {
        books(&s, &GREEN);
    }
    // 35879.
    if let Some(s) = room.slot(End, 1.35, 2.) {
        s.shop(2., "#3f7a48", "꽃 · 화분", 0xb1b6b8);
    }
}
/// Yeokgok.
fn yeokgok(room: &mut Room) {
    // 35868.
    room.adjuster(Left, -1.65);
    // 35864.
    if let Some(s) = room.slot(Left, 1.6, 0.84) {
        s.cabinet(0xb4b9bb, "#2b2f33", "보증금 환급기");
    }
    // A dark front (34619).
    if let Some(s) = room.slot(Left, 13.5, 3.) {
        s.shop(3., "#26292c", "편의점", 0x3a3e42);
    }
    // 35862.
    room.vending(Right, 1.98, &[0x3a3f44, 0xd9dcdb]);
    // 35866.
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(0x6f9f6a, "화장실");
    }
    // Cream with orange (35867).
    if let Some(s) = room.slot(End, 0., 2.5) {
        books(&s, &ORANGE);
    }
}
/// Sosa.
fn sosa(room: &mut Room) {
    // 36531.
    room.adjuster(Left, -1.65);
    // 36530.
    if let Some(s) = room.slot(Left, 1.6, 0.84) {
        s.cabinet(0xb4b9bb, "#2b2f33", "보증금 환급기");
    }
    // Green over yellow (34762).
    if let Some(s) = room.slot(Left, 13.5, 3.) {
        s.shop(3., "#2f7d4f", "편의점", 0xe0c04a);
    }
    // 36528, 36530.
    room.vending(Right, 1.98, &[0x3a3f44, 0xd9dcdb]);
    // Steel and glass (36532).
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(0xb4babc, "역무실");
    }
    // 36527, 36534, 36533.
    if let Some(s) = room.slot(End, -1.4, 2.1) {
        sheets(&s, 0x6d7376);
    }
    if let Some(s) = room.slot(End, 0.3, 0.9) {
        s.timetable("#d8c23a");
    }
    if let Some(s) = room.slot(End, 1.6, 1.2) {
        s.doorway(0xb4babc, "화장실");
    }
}
/// Bucheon.
fn bucheon(room: &mut Room) {
    // 35858.
    room.adjuster(Left, -1.65);
    // Yellow sides (35855).
    if let Some(s) = room.slot(Left, 1.6, 0.84) {
        s.cabinet(0xe2b52c, "#2b2f33", "보증금 환급기");
    }
    // 34617.
    if let Some(s) = room.slot(Left, 13.5, 3.) {
        s.shop(3., "#3f4347", "편의점", 0xd9dcdb);
    }
    // Cream doors (35857).
    if let Some(s) = room.slot(Left, 16.1, 1.8) {
        s.lockers(0xe9e4d2);
    }
    // 35849.
    if let Some(s) = room.slot(Right, -1.4, 0.7) {
        s.touch_plan();
    }
    // Pink (35856) and blue (35848).
    if let Some(s) = room.slot(Right, 1.2, 0.84) {
        s.cabinet(0xdc9fb0, "#24428c", "무인 민원발급기");
    }
    if let Some(s) = room.slot(Right, 2.2, 0.84) {
        s.cabinet(0x2f6fc0, "#24428c", "현금 인출기");
    }
    // 30897, 34617.
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(0x3f9a94, "역무실");
    }
    // White, orange and brown (25770, 35851, 35853).
    if let Some(s) = room.slot(End, -1.05, 2.5) {
        books(&s, &ORANGE);
    }
    // 18972.
    if let Some(s) = room.slot(End, 1.35, 1.9) {
        s.bench(1.8);
    }
}
/// Jung-dong.
fn jung_dong(room: &mut Room) {
    // 35844.
    room.adjuster(Left, -1.65);
    // Yellow (35838).
    if let Some(s) = room.slot(Left, 1.6, 0.64) {
        super::k4_north::charger(room.b, &s);
    }
    // White doors, the telephone beside them (35839).
    if let Some(s) = room.slot(Left, 13., 1.8) {
        s.lockers(0xe6e8e7);
    }
    if let Some(s) = room.slot(Left, 14.2, 0.5) {
        s.phone(0., 0xb1b6b8);
    }
    // 53839.
    if let Some(s) = room.slot(Left, 15.8, 2.1) {
        sheets(&s, 0x6d7376);
    }
    // 35843.
    if let Some(s) = room.slot(Right, 1.5, 1.2) {
        s.doorway(0xb4babc, "화장실");
    }
    // 53838.
    if let Some(s) = room.slot(End, 0., 1.6) {
        s.plan(1.6);
    }
}

/// Side of the tiles on these walls.
const TILE: f64 = 0.2;
const SALMON: u32 = 0xd39a86;
/// Tiles of another colour on the side walls. `runs` holds the free lengths of
/// the left and of the right wall, without shops and passages.
pub fn walls(b: &Batch, id: &str, hall: &Hall, top: f64, runs: &[Vec<[f64; 2]>; 2]) {
    if !ours(b) || !matches!(id, "143" | "144" | "148" | "149") {
        return;
    }
    finish_materials(&b.kit);
    let &Hall { y, left, right, .. } = hall;
    let (key, pitch) = (Wall::Square.material(), Wall::Square.pitch());
    for (list, (x, s)) in runs.iter().zip([(left, 1.), (right, -1.)]) {
        let u = x + s * 0.006;
        let course = |from: f64, to: f64, row: f64, color: u32| {
            let low = y + row * TILE;
            b.sweep(key, from, to, &[P(u, low), P(u, low + TILE)], color, pitch, 3.2);
        };
        for &[a, z] in list.iter().filter(|[a, z]| z - a > TILE * 2.) {
            let first = js::ceil(a / TILE);
            let count = js::floor(z / TILE) - first;
            let single = |i: f64, row: f64, color: u32| course((first + i) * TILE, (first + i + 1.) * TILE, row, color);
            match id {
                // Single tiles thrown over the cream wall: salmon and blue grey at
                // Gaebong (35885, 35888, 35889, 35893), salmon at Oryu-dong (35877,
                // 35878, 35880, 53841). Which ones is an estimate.
                "143" | "144" => {
                    let seed = if id == "143" { 35885. } else { 35877. };
                    let rng = random(seed + s);
                    for i in js::range(0., count) {
                        for row in 7..13 {
                            let draw = rng.next();
                            if draw < 0.12 {
                                let grey = id == "143" && draw < 0.05;
                                single(i, f64::from(row), if grey { 0x9fb0b8 } else { SALMON });
                            }
                        }
                    }
                }
                // Two teal courses (30897, 34616, 35852). Their height is an estimate.
                "148" => {
                    for row in [10., 12.] {
                        course(a, z, row, 0x5fa39b);
                    }
                }
                // One course at the foot, two high up (30893, 35839, 35843).
                _ => {
                    for row in [1., 10., 12.] {
                        course(a, z, row, 0xa9746a);
                    }
                }
            }
        }
        // A blue edge under the ceiling (26900, 30905).
        if id == "143" {
            for &[a, z] in list {
                b.sweep(Mat::PAINT, a, z, &[P(x + s * 0.02, top - 0.26), P(x + s * 0.02, top - 0.01)], 0x4a8fbd, 1., 3.2);
            }
        }
    }
}

/// Large black triangles in the floor of Jung-dong (29187, 35839, 35843). They
/// lie under the tactile path. Their order is an estimate.
fn triangles(b: &Batch, hall: &Hall) {
    const LEG: f64 = 1.8;
    let &Hall { y, a, z, gate, left, right, .. } = hall;
    let h = y + 0.005;
    for [from, to] in [[a + 1.2, gate - 1.4], [gate + 1.4, z - 0.8]] {
        for (i, d) in js::upto(from, to - LEG, LEG * 2.).enumerate() {
            let shift = if i % 2 == 0 { 0. } else { LEG };
            for x in js::upto(left + 0.6 + shift, right - 0.6 - LEG, LEG * 2.) {
                let [p, q, r] = [[d, x], [d + LEG, x], [d, x + LEG]].map(|[d, x]| b.coord(d, x, h));
                // The hall may be turned round, so both sides are laid.
                b.quad(GLOSS_PAVING, p, q, r, r, 0x2b2a2b, 2.4);
                b.quad(GLOSS_PAVING, p, r, q, q, 0x2b2a2b, 2.4);
            }
        }
    }
}

/// Case, lines and title of a machine that lends books.
struct Shelf {
    name: &'static str,
    case: u32,
    line: u32,
    head: &'static str,
}
const GREEN: Shelf = Shelf { name: "green", case: 0xe9ece8, line: 0x4fa060, head: "#3f8f52" };
const ORANGE: Shelf = Shelf { name: "orange", case: 0xece6d8, line: 0xd9803a, head: "#7a4e35" };
/// The machine that lends books, 2.5 m wide: a screen on the left, books behind
/// glass on the right.
fn books(s: &Spot, look: &Shelf) {
    let title = print(s.b, &format!("Gyeongin books {}", look.name), 1024., 160., 1.2, |p| {
        rect(p, look.head, 0., 0., 1024., 160.);
        write(p, "스마트 도서관", 512., 82., 100., 960., "#fff", 700);
    });
    let screen = print(s.b, "Gyeongin books screen", 256., 512., 1.2, |p| {
        rect(p, "#eef3f1", 0., 0., 256., 512.);
        rect(p, "#3a7f9c", 0., 0., 256., 70.);
        write(p, "도서 대출", 128., 37., 40., 230., "#fff", 700);
        for i in 0..9 {
            let color = ["#c94b3f", "#4a83b8", "#e2b13c", "#5c9a63"][(i * 3 % 4) as usize];
            rect(p, color, 20. + f64::from(i % 3) * 76., 100. + f64::from(i / 3) * 130., 62., 104.);
        }
    });
    let row = print(s.b, "Gyeongin books row", 512., 128., 0.95, |p| {
        rect(p, "#24282a", 0., 0., 512., 128.);
        for i in 0..30 {
            let k = (i * 11 % 7) as usize;
            let color = ["#b9574a", "#4f7894", "#d9c9a3", "#5f8a5c", "#8a6a9a", "#d39a4a", "#e6e4dc"][k];
            let high = 82. + (k * 13 % 32) as f64;
            rect(p, color, 4. + f64::from(i) * 17., 126. - high, 14., high);
        }
    });
    s.block(Mat::PAINT, [0., 1., 0.], [2.44, 1.98, 0.68], look.case);
    s.block(Mat::PAINT, [0., 2.14, 0.3], [1.96, 0.31, 0.08], look.line);
    s.face(title, [0., 2.14, 0.386], [1.88, 0.294]);
    s.face(screen, [-0.8, 1.3, 0.686], [0.42, 0.84]);
    s.block(Mat::PAINT, [0.44, 1., 0.68], [1.46, 1.86, 0.01], look.line);
    s.block(Mat::PAINT, [0.44, 1., 0.69], [1.4, 1.8, 0.01], look.case);
    for i in 0..5 {
        s.face(row, [0.44, 0.28 + f64::from(i) * 0.36, 0.706], [1.24, 0.31]);
    }
}
/// Four white sheets in a flat case, 2 m wide.
fn sheets(s: &Spot, frame: u32) {
    let key = print(s.b, "Gyeongin notices", 1024., 448., 1., |p| {
        rect(p, "#d9dcdc", 0., 0., 1024., 448.);
        rect(p, "#24427c", 0., 0., 1024., 64.);
        write(p, "우리 역 소식", 512., 34., 40., 700., "#fff", 700);
        for i in 0..4 {
            let x = 18. + f64::from(i) * 252.;
            rect(p, "#f4f4f0", x, 84., 232., 344.);
            rect(p, ["#5a86b0", "#c9705c", "#6f9f7c", "#d3a34a"][i as usize], x + 18., 104., 196., 96.);
            for k in 0..7 {
                rect(p, "#9aa1a4", x + 18., 224. + f64::from(k) * 26., 196. - f64::from((k * 3 + i) % 4) * 26., 9.);
            }
        }
    });
    s.block(Mat::PAINT, [0., 1.5, 0.], [2., 0.94, 0.06], frame);
    s.face(key, [0., 1.5, 0.066], [1.94, 0.848]);
}

/// Machines on the platforms, side by side in a grey case with a stripe. `side`
/// is where they look where there is no fence, before a fence they turn their
/// backs to it. Returns whether they stand here, so that no seat does. Which bay
/// is an estimate.
pub fn drinks(b: &Batch, id: &str, [d, x, f]: [f64; 3], side: f64, fence: f64, wide: f64) -> bool {
    if !ours(b) {
        return false;
    }
    let (paint, cabinet, stripe): (&[u32], bool, Option<u32>) = match id {
        // 35892; 35882.
        "143" | "144" => (&[0x9fa3a6, 0xd9dcdb], true, Some(0xd9762c)),
        // 4171, 24532.
        "145" => (&[0xe0b23a, 0xd9762c], false, None),
        // 35870.
        "146" => (&[0x3a3f44, 0xd9dcdb], false, None),
        // Four of them (4413, 31189, 31190), three find room here.
        "147" => (&[0x9fa3a6, 0xd9dcdb, 0x3a3f44], false, Some(0xe09a34)),
        // 35860.
        "148" => (&[0xe2e5e6, 0xe2e5e6], true, None),
        // 35846.
        "149" => (&[0xd9762c, 0x9fa3a6], false, None),
        _ => return false,
    };
    let (q, s) = if fence == 0. { (x, side) } else { (x + fence * (wide / 2. - 0.6), -fence) };
    vendors(b, d, q, f, s, paint, cabinet);
    if let Some(stripe) = stripe {
        let long = 1.24 * paint.len() as f64;
        b.box_(Mat::PAINT, d, q, f + 2.02, 0.86, 0.3, long + 0.12, 0x9a9ea1);
        b.box_(Mat::PAINT, d, q + s * 0.436, f + 2.02, 0.012, 0.1, long + 0.12, stripe);
        for k in [-1., 1.] {
            b.box_(Mat::PAINT, d + k * (long / 2. + 0.03), q, f + 0.935, 0.86, 1.87, 0.06, 0x9a9ea1);
        }
    }
    true
}
