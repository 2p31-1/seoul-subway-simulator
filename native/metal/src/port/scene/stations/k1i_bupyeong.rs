//! What sets the ticket halls of Line 1 between Songnae and Dohwa apart, and the
//! machines on their platforms. The walls of k1n_survey.rs say where there is
//! room. Colours and kinds of things are read off the photographs named at each
//! piece. Where a piece stands and how large it is are estimates. The words are
//! our own.
use super::globe_lamp::globe;
use super::k1n_far::{case, notices};
use super::k1n_survey::Face::*;
use super::k1n_survey::Room;
use super::line2_halls::Upper;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{Hall, STEEL_SHAFTS};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{Wall, finish_materials};
use crate::scene::props::placing::platform::vendors_along;

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code.starts_with("K1")
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || upper.hall.windows.is_some() {
        return;
    }
    let build = match id {
        "150" => songnae,
        "151" => bugae,
        "152" => bupyeong,
        "153" => baegun,
        "154" => dongam,
        "155" => ganseok,
        "156" => juan,
        "157" => dohwa,
        _ => return,
    };
    finish_materials(&b.kit);
    if id == "151" {
        shafts(b, upper);
    }
    if id == "155" && !WEB_LOOK {
        guards(b, upper);
    }
    build(&mut Room::new(b, upper));
}

const STEEL: u32 = 0xb4b9bb;
/// The steel machine that gives back the deposit of a single ticket.
fn refund(room: &mut Room) {
    if let Some(s) = room.slot(Left, 1.6, 0.84) {
        s.cabinet(STEEL, "#24509a", "보증금 환급기");
    }
}
/// Songnae.
fn songnae(room: &mut Room) {
    // 35835; 35829.
    room.adjuster(Left, -1.65);
    refund(room);
    // White doors, the machine for papers beside them (35833, 35834).
    if let Some(s) = room.slot(Left, 13., 1.8) {
        s.lockers(0xe9e6da);
    }
    if let Some(s) = room.slot(Left, 14.5, 0.84) {
        s.cabinet(0xe6e8e8, "#24509a", "무인 민원발급기");
    }
    // 34613.
    room.vending(Left, 15.4, &[0xc3c7c8]);
    // 35832.
    if let Some(s) = room.slot(Right, 1.2, 0.84) {
        s.cabinet(0xe6e8e8, "#24509a", "현금 인출기");
    }
    if let Some(s) = room.slot(Right, 2.6, 1.2) {
        s.doorway(STEEL, "화장실");
    }
    // 35831.
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(STEEL, "역무실");
    }
    // Blue round white sheets (35827). 어귀 사이가 트여 있으면 옆벽에 둔다.
    if let Some(s) = room.slot(End, -0.4, 2.5).or_else(|| room.slot(Right, 16.2, 2.5)) {
        case(room.b, &s, 0x2f8fc4, 5);
    }
    // 35830.
    if let Some(s) = room.slot(End, 1.3, 0.5).or_else(|| room.slot(Right, 18.2, 0.5)) {
        s.phone(0., 0xb1b6b8);
    }
}
/// Bugae.
fn bugae(room: &mut Room) {
    // 35824; 35823.
    room.adjuster(Left, -1.65);
    refund(room);
    // A black machine and a grey one (35817).
    room.vending(Left, 13.3, &[0x3a3f44, 0xb4b9bb]);
    // 35818.
    if let Some(s) = room.slot(Left, 14.9, 0.5) {
        s.phone(0., 0xb1b6b8);
    }
    // Cream, beside a green door (35821).
    if let Some(s) = room.slot(Right, 1.2, 0.84) {
        s.cabinet(0xe9e4d2, "#3a5f8a", "무인 민원발급기");
    }
    if let Some(s) = room.slot(Right, 2.6, 1.2) {
        s.doorway(0x86b06a, "통신실");
    }
    // 35820.
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(STEEL, "화장실");
    }
    if let Some(s) = room.slot(End, 0., 1.6) {
        s.plan(1.6);
    }
}
/// Bupyeong, the hall below the platforms.
fn bupyeong(room: &mut Room) {
    // A shop under a black board (34608), clothes under a yellow one (30879).
    if let Some(s) = room.slot(Left, 13.5, 3.) {
        s.shop(3., "#1f2224", "편의점", 0x2b2e31);
    }
    if let Some(s) = room.slot(End, 0., 3.) {
        s.shop(3., "#c08a1e", "의류 · 잡화", 0xd9a62c);
    }
}
/// Baegun.
fn baegun(room: &mut Room) {
    // 35806; 35805.
    room.adjuster(Left, -1.65);
    refund(room);
    // White round the glass (34606).
    if let Some(s) = room.slot(Left, 13.5, 3.) {
        s.shop(3., "#4a4e52", "편의점", 0xe3e6e5);
    }
    // 35801.
    if let Some(s) = room.slot(Left, 15.4, 0.5) {
        s.phone(0., 0xb1b6b8);
    }
    // 35803; the green door of 35805 and 35806.
    if let Some(s) = room.slot(Right, 2.4, 1.2) {
        s.doorway(0x4f9a88, "역무실");
    }
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(0x3f6f62, "화장실");
    }
    // 35806.
    if let Some(s) = room.slot(End, 0., 2.) {
        case(room.b, &s, 0xb4b9bb, 4);
    }
}
/// Dongam.
fn dongam(room: &mut Room) {
    // 35800; 35797.
    room.adjuster(Left, -1.65);
    refund(room);
    // Bread under a black board (35799).
    if let Some(s) = room.slot(Left, 13.5, 3.) {
        s.shop(3., "#1f2224", "갓 구운 빵", 0x2b2e31);
    }
    // A blue one and a white one (35797).
    if let Some(s) = room.slot(Right, 1.2, 0.84) {
        s.cabinet(0x2b4fb8, "#24428c", "현금 인출기");
    }
    if let Some(s) = room.slot(End, 0.8, 0.84) {
        s.cabinet(0xe6e8e8, "#24428c", "현금 인출기");
    }
    // The green door behind the gates (30868).
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(0x4fa89a, "역무실");
    }
    // Cream doors, a white machine (35795).
    if let Some(s) = room.slot(End, -0.8, 1.8) {
        s.lockers(0xe9e0c8);
    }
    room.vending(Right, 2.5, &[0xe3e6e3]);
}
/// Ganseok.
fn ganseok(room: &mut Room) {
    // 35793; 35792.
    room.adjuster(Left, -1.65);
    refund(room);
    // 35788, 53835.
    if let Some(s) = room.slot(Left, 13.4, 2.5) {
        case(room.b, &s, 0x4a4e52, 5);
    }
    // Green doors (29167, 35789).
    if let Some(s) = room.slot(Right, 2.4, 1.2) {
        s.doorway(0x3f8f5c, "역무실");
    }
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(0x3f8f5c, "화장실");
    }
    // 53834.
    if let Some(s) = room.slot(End, 0., 1.6) {
        s.plan(1.6);
    }
}
/// Juan, the side of Line 1.
fn juan(room: &mut Room) {
    // 27807.
    room.adjuster(Left, -1.65);
    // 35776.
    if let Some(s) = room.slot(Right, -1.4, 0.7) {
        s.touch_plan();
    }
    if let Some(s) = room.slot(Left, 13.4, 2.) {
        case(room.b, &s, 0x6d7376, 4);
    }
    // Grey (30861).
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(0x9fa4a5, "역무실");
    }
}
/// Dohwa.
fn dohwa(room: &mut Room) {
    // 35772; 30855, 35771.
    room.adjuster(Left, -1.65);
    refund(room);
    // 30856.
    if let Some(s) = room.slot(Left, 13.2, 2.) {
        case(room.b, &s, 0xb4b9bb, 4);
    }
    // 35767.
    if let Some(s) = room.slot(Left, 14.8, 0.5) {
        s.phone(0., 0xb1b6b8);
    }
    // Boards on feet before the gates (30855, 35771).
    if let Some(s) = room.slot(End, -1.3, 1.4) {
        notices(room.b, &s, 2, 0x3a4f86);
    }
    // 35769.
    if let Some(s) = room.slot(End, 1.3, 1.2) {
        s.doorway(0x3f5f52, "화장실");
    }
    // A dark machine and two yellow ones (35773).
    room.vending(Right, 2.7, &[0x3a3f44, 0xd9d48a, 0xd9d48a]);
}
/// Bugae: black stone round the foot of the square columns (28213, 30885, 35819,
/// 35821, 35824), a globe on two of their faces (28213, 35819, 45613).
fn shafts(b: &Batch, upper: &Upper) {
    let y = upper.hall.y;
    for &[d, x, r, _] in upper.posts {
        // As wide as concourse.rs makes a square shaft.
        let half = r * 0.8;
        b.box_(Mat::BASE, d, x, y + 0.3, half * 2. + 0.03, 0.6, half * 2. + 0.03, 0x2a2b2e);
        for k in [-1., 1.] {
            b.box_(Mat::RUBBER, d + k * (half + 0.1), x, y + 2.3, 0.05, 0.05, 0.22, 0x2c2e30);
            globe(b, d + k * (half + 0.2), x, y + 2.12, 0.14);
        }
    }
}

/// Ganseok: bright steel round the corners of the tiled columns (29167, 30864).
fn guards(b: &Batch, upper: &Upper) {
    let y = upper.hall.y;
    for &[d, x, r, h] in upper.posts {
        // The round steel shafts have none.
        if STEEL_SHAFTS.contains(&r) {
            continue;
        }
        let half = r * 0.8;
        for (i, j) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
            b.box_(Mat::STEEL, d + i * (half - 0.02), x + j * (half - 0.02), y + 0.14 + (h - 0.24) / 2., 0.056, h - 0.24, 0.056, 0xc3c6c6);
        }
    }
}

/// Tiles of another colour on the side walls. `runs` holds the free lengths of
/// the left and of the right wall, without shops and passages.
pub fn walls(b: &Batch, id: &str, hall: &Hall, top: f64, runs: &[Vec<[f64; 2]>; 2]) {
    if !ours(b) || !matches!(id, "150" | "151" | "152" | "153" | "154" | "155" | "157") {
        return;
    }
    finish_materials(&b.kit);
    let &Hall { y, left, right, .. } = hall;
    for (list, (x, s)) in runs.iter().zip([(left, 1.), (right, -1.)]) {
        let u = x + s * 0.006;
        let lay = |wall: Wall, [from, to]: [f64; 2], [low, high]: [f64; 2], color: u32| {
            b.sweep(wall.material(), from, to, &[P(u, y + low), P(u, y + high)], color, wall.pitch(), 3.2);
        };
        for &[a, z] in list.iter().filter(|[a, z]| z - a > 0.5) {
            // Where the pieces of a row begin that repeat every `step`.
            let every = |step: f64| js::range(js::ceil(a / step), js::floor(z / step)).map(move |i| i * step);
            match id {
                // Two maroon courses (30889, 35831, 35835).
                "150" => {
                    for low in [0.4, 2.2] {
                        lay(Wall::Square, [a, z], [low, low + 0.2], 0x7d3247);
                    }
                }
                // Grey squares in two rows (35818, 35819, 35820, 45609).
                "151" => {
                    for d in every(0.6) {
                        for low in [0.6, 2.] {
                            lay(Wall::Mosaic, [d, d + 0.2], [low, low + 0.2], 0x8f979b);
                        }
                    }
                }
                // A violet blue band (29178, 30880, 33139).
                "152" => b.sweep(Mat::PAINT, a, z, &[P(u, y + 2.05), P(u, y + 2.27)], 0x5f6cb0, 1., 3.2),
                // Green lozenges with ragged edges (30874, 35801, 35802, 35803).
                // Their size is an estimate.
                "153" => {
                    let rng = random(35801. + s);
                    const STEP: f64 = 1.8;
                    for d in js::range(js::floor(a / STEP), js::ceil(z / STEP)).map(|i| i * STEP) {
                        for row in js::range(1., 14.) {
                            let near = 1. - js::abs(row - 7.) / 7.5;
                            let ends = [-1., 1.].map(|k| d + STEP / 2. + k * js::round(near * 8. + rng.next() * 2. - 1.) * 0.1);
                            let (from, to) = (js::max(ends[0], a), js::min(ends[1], z));
                            if to - from > 0.05 {
                                lay(Wall::Upright, [from, to], [row * 0.2, row * 0.2 + 0.2], 0x93bf74);
                            }
                        }
                    }
                }
                // Pale blue up to a navy course (30869, 35798, 35800).
                "154" => {
                    lay(Wall::Square, [a, z], [0., 1.], 0x9cc8d6);
                    lay(Wall::Square, [a, z], [1., 1.2], 0x34457c);
                }
                // Orange fields low on the wall (30864, 35788, 35789, 35793), a red
                // edge under the ceiling (30864, 35788, 35789).
                "155" => {
                    for d in every(4.8) {
                        lay(Wall::Upright, [d, d + 0.6], [0.2, 0.8], 0xdf8a55);
                    }
                    b.sweep(Mat::PAINT, a, z, &[P(x + s * 0.02, top - 0.26), P(x + s * 0.02, top - 0.01)], 0xc45a3e, 1., 3.2);
                }
                // A darker course of granite (35767, 35768, 35769).
                _ => lay(Wall::Granite, [a, z], [1.6, 2.], 0x979088),
            }
        }
    }
}

/// Machines on the platforms, side by side in a dark grey case with an orange
/// stripe at one end (35826, 53833). `side` is where they look where
/// there is no fence, before a fence they turn their backs to it. Returns whether
/// they stand here, so that no seat does. Which bay is an estimate.
pub fn drinks(b: &Batch, id: &str, [d, x, f]: [f64; 3], [side, along]: [f64; 2], fence: f64, wide: f64) -> bool {
    if !ours(b) || id != "156" {
        return false;
    }
    let paint = [0x5d6266, 0xd3d6d5, 0xd3d6d5];
    let (q, s) = if fence == 0. { (x, side) } else { (x + fence * (wide / 2. - 0.6), -fence) };
    vendors_along(b, d, q, f, s, &paint, true, along);
    let long = 1.24 * paint.len() as f64;
    b.box_(Mat::PAINT, d, q, f + 1.98, 0.86, 0.2, long + 0.12, 0x5d6266);
    for k in [-1., 1.] {
        b.box_(Mat::PAINT, d + k * (long / 2. + 0.03), q, f + 0.935, 0.86, 1.87, 0.06, 0x5d6266);
    }
    b.box_(Mat::PAINT, d - along * (long / 2. + 0.063), q + s * 0.2, f + 1.04, 0.2, 2.06, 0.012, 0xe39a2e);
    true
}
