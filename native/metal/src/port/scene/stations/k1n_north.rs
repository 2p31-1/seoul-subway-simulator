//! What sets the ticket halls of Line 1 between Banghak and Nogyang apart. The
//! walls of k1n_survey.rs say where there is room, and most of the pieces are
//! drawn there. Colours and kinds of things are read off the photographs named
//! at each piece. Where a piece stands and how large it is are estimates.
use super::k1n_survey::Face::*;
use super::k1n_survey::Room;
use super::line2_halls::Upper;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{Wall, finish_materials};

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if WEB_LOOK || !b.course.line.code.starts_with("K1") || upper.hall.windows.is_some() {
        return;
    }
    let build = match id {
        "115" => banghak,
        "114" => dobong,
        "113" => dobongsan,
        "112" => mangwolsa,
        "111" => hoeryong,
        "110" => uijeongbu,
        "109" => ganeung,
        "108" => nogyang,
        _ => return,
    };
    finish_materials(&b.kit);
    build(&mut Room::new(b, upper));
}
/// Both walls: their place and the direction into the hall.
fn sides(room: &Room) -> [(f64, f64); 2] {
    [(room.left, 1.), (room.right, -1.)]
}

/// Banghak.
fn banghak(room: &mut Room) {
    // Narrow boards run along the ceiling (33332, 31354, 36865).
    let &mut Room { b, top, a, z, left, right, .. } = room;
    for x in js::upto(left + 0.3, right - 0.1, 0.3) {
        b.sweep(Mat::BASE, a, z, &[P(x - 0.012, top - 0.005), P(x + 0.012, top - 0.005)], 0x85898a, 1., 3.2);
    }
    // 33332.
    room.adjuster(Left, -1.65);
    if let Some(s) = room.slot(Left, 12.4, 0.9) {
        s.timetable("#e6c62f");
    }
    // 36865.
    if let Some(s) = room.slot(Right, 1.5, 1.2) {
        s.doorway(0x8d9396, "화장실");
    }
}
/// Dobong.
fn dobong(room: &mut Room) {
    // Upright tiles, broad tan stripes between cream ones (29509, 36855, 36857, 36860).
    let &mut Room { b, y, top, a, z, .. } = room;
    let (key, pitch) = (Wall::Upright.material(), Wall::Upright.pitch());
    for (x, s) in sides(room) {
        for d in js::upto(a + 0.2, z - 0.6, 1.) {
            b.sweep(key, d, d + 0.6, &[P(x + s * 0.006, y + 0.13), P(x + s * 0.006, top)], 0xc99f76, pitch, 3.2);
        }
    }
    // 36860.
    room.adjuster(Left, -1.65);
    // 36855.
    if let Some(s) = room.slot(Right, 1.5, 1.2) {
        s.doorway(0xa9d0c0, "역무실");
    }
    // Blue glass bricks by the toilets (36856).
    if let Some(s) = room.slot(Right, 3.2, 1.1) {
        s.block(Mat::STEEL, [0., 1.2, 0.], [1.06, 2.36, 0.06], 0xb4b9bb);
        for i in 0..4 {
            for j in 0..9 {
                let (u, h) = ((f64::from(i) - 1.5) * 0.24, 0.24 + f64::from(j) * 0.24);
                let color = if (i * 3 + j) % 4 == 0 { 0x8fd0e4 } else { 0x4fa3c8 };
                s.block(Mat::LIGHT, [u, h, 0.06], [0.21, 0.21, 0.012], color);
            }
        }
    }
}
/// Dobongsan, the side of Line 1. The desk by the gates is in concourse.json.
fn dobongsan(room: &mut Room) {
    // Blue glass in steel frames round the gates (26898, 41183, 47000).
    let &mut Room { b, y, top, a, gate, .. } = room;
    let to = gate - 0.7;
    let n = js::max(1., js::round((to - a) / 1.2));
    for (x, s) in sides(room) {
        b.sweep(Mat::PAINT, a, to, &[P(x + s * 0.008, y + 0.13), P(x + s * 0.008, top)], 0x5f97ba, 1., 3.2);
        for h in [0.95, 1.85, 2.6] {
            b.box_(Mat::STEEL, (a + to) / 2., x + s * 0.012, y + h, 0.024, 0.05, to - a, 0xb4babc);
        }
        for i in js::range(0., n + 1.) {
            b.box_(Mat::STEEL, a + (to - a) * i / n, x + s * 0.012, (y + top) / 2., 0.024, top - y, 0.05, 0xb4babc);
        }
    }
}
/// Mangwolsa, after its renewal. Photograph 25318 shows the hall before it.
fn mangwolsa(room: &mut Room) {
    // A line of light where the walls meet the ceiling (36870, 36871, 36874).
    let &mut Room { b, top, a, z, .. } = room;
    for (x, s) in sides(room) {
        b.box_(Mat::LAMP, (a + z) / 2., x + s * 0.03, top - 0.05, 0.05, 0.06, z - a - 0.2, 0xf4f8ff);
    }
    // 36876.
    room.adjuster(Left, -1.65);
    // 36869.
    room.vending(Left, 13.7, &[0x4a4e52, 0xd9dcdc]);
    // The machine that gives deposits back (36875), a door of milky glass (36871, 36872).
    if let Some(s) = room.slot(Right, 1.3, 0.84) {
        s.cabinet(0x8d9396, "#24509a", "보증금 환급기");
    }
    if let Some(s) = room.slot(Right, 2.8, 1.2) {
        s.doorway(0x93a49d, "화장실");
    }
}
/// Hoeryong. The blue desk by the gates is in concourse.json.
fn hoeryong(room: &mut Room) {
    // It takes the first metres of the right wall.
    let _desk = room.slot(Right, 1.5, 1.4);
    // High windows (29368, 31182).
    room.windows([2.3, 2.85], 0x4a5054);
    // 36523, 36524.
    room.adjuster(Left, -1.65);
    // 34758, 41802; 36512.
    if let Some(s) = room.slot(Left, 14.5, 4.4) {
        s.shop(4.4, "#2b2f33", "편의점", 0x3a3e42);
    }
    if let Some(s) = room.slot(Right, 3.5, 2.4) {
        s.shop(2.4, "#24282b", "와플 · 커피", 0x666e72);
    }
    // 36511.
    if let Some(s) = room.slot(End, -0.5, 0.84) {
        s.cabinet(0xdfe4ea, "#2a5fb0", "무인 민원발급기");
    }
    if let Some(s) = room.slot(End, 0.5, 0.9) {
        s.timetable("#a6cf2f");
    }
    // 36513.
    if let Some(s) = room.slot(Left, -8., 1.2) {
        s.doorway(0x7c6a8c, "화장실");
    }
}
/// Uijeongbu.
fn uijeongbu(room: &mut Room) {
    // A course of rose stone in the pale granite (36079, 36081, 36083).
    let &mut Room { b, y, a, z, .. } = room;
    for (x, s) in sides(room) {
        b.sweep(Mat::BASE, a, z, &[P(x + s * 0.006, y + 1.2), P(x + s * 0.006, y + 1.34)], 0xd0a48e, 1., 3.2);
    }
    // 30994, 36090.
    room.windows([2.3, 2.85], 0xc3c7c8);
    // 36087.
    room.adjuster(Left, -1.65);
    // Drinks and coffee under one grey case (34672).
    room.vending(Left, 12.9, &[0xd9762c, 0xb1b6b8]);
    // 34671, 36084.
    if let Some(s) = room.slot(Left, 15.6, 2.4) {
        s.shop(2.4, "#6d7376", "편의점", 0x8d9396);
    }
    // 36086; the green door of the car hire (36078).
    if let Some(s) = room.slot(Right, 1.5, 0.84) {
        s.cabinet(0xdadedf, "#3f78c0", "무인 민원발급기");
    }
    if let Some(s) = room.slot(Right, 3.2, 1.2) {
        s.doorway(0x2f8f45, "렌터카");
    }
    // 30996 and 36076.
    if let Some(s) = room.slot(End, -0.7, 1.9) {
        s.bench(1.8);
    }
    if let Some(s) = room.slot(End, 1.3, 0.7) {
        s.touch_plan();
    }
}
/// Ganeung.
fn ganeung(room: &mut Room) {
    // Dark green enamel on one side of the hall, with pale joints (29671, 37566, 37567).
    let &mut Room { b, y, top, z, gate, right, .. } = room;
    let from = gate + 0.75;
    let strip = |u: f64, v: f64, low: f64, high: f64, out: f64, color: u32| {
        b.sweep(Mat::PAINT, u, v, &[P(right - out, low), P(right - out, high)], color, 1., 3.2);
    };
    strip(from, z, y + 0.13, top, 0.006, 0x1f5f58);
    for h in [0.95, 1.8, 2.65] {
        strip(from, z, y + h - 0.008, y + h + 0.008, 0.009, 0xa9c2bd);
    }
    for d in js::upto(from + 1.2, z, 1.2) {
        strip(d - 0.008, d + 0.008, y + 0.13, top, 0.009, 0xa9c2bd);
    }
    // 37570.
    room.adjuster(Left, -1.65);
    // 34913.
    if let Some(s) = room.slot(Left, 13.6, 3.) {
        s.shop(3., "#2f3336", "편의점", 0x9a9fa1);
    }
    // 37569, 37567.
    if let Some(s) = room.slot(Right, 1.5, 0.84) {
        s.cabinet(0xe9ebea, "#4f9a55", "무인 민원발급기");
    }
    if let Some(s) = room.slot(Right, 3.2, 1.2) {
        s.doorway(0xa9d3bb, "역무실");
    }
    // The bench (37570) and the lit case by the way out (29671).
    if let Some(s) = room.slot(End, -0.7, 1.9) {
        s.bench(1.8);
    }
    if let Some(s) = room.slot(End, 1.3, 0.9) {
        s.timetable("#4fb84a");
    }
}
/// Nogyang.
fn nogyang(room: &mut Room) {
    // 31613, 31614, 37576.
    room.windows([2.3, 2.85], 0xdfe2e1);
    // 37579.
    room.adjuster(Left, -1.65);
    // Orange letters over the shop (34914, 37578).
    if let Some(s) = room.slot(Left, 13.6, 3.) {
        s.shop(3., "#c96f1e", "편의점", 0x9aa0a2);
    }
    // The blue machine with small doors (37577), the toilets (37575).
    room.vending(Right, 1.4, &[0x3f8fb0]);
    if let Some(s) = room.slot(Right, 3.2, 1.2) {
        s.doorway(0xc9cccb, "화장실");
    }
    // 37574.
    if let Some(s) = room.slot(End, 0., 1.1) {
        s.phone(-0.3, 0xb1b6b8);
        s.phone(0.3, 0xb1b6b8);
    }
}
