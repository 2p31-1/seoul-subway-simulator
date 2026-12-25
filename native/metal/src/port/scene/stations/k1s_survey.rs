//! Line 1 south of the river, from Yeongdeungpo to Gwanak: the foot of the walls
//! and what stands along them in the ticket halls, the far wall of the hall of
//! Guro, the shops behind platform 1 of Sindorim and the drink machines on the
//! platforms. The walls of k1n_survey.rs say where there is room in a common
//! hall. Colours and kinds of things are read off the photographs named at each
//! piece. Where a piece stands and how large it is are estimates. The words and
//! pictures are our own.
use super::canopies::vendors;
use super::hall_fittings::print;
use super::k1n_far::{case, desk, notices};
use super::k1n_survey::Face::*;
use super::k1n_survey::{Room, Spot};
use super::line2_halls::Upper;
use crate::canvas::{canvas_map, hex};
use crate::js;
use crate::material::{Mat, Material, WEB_LOOK, mat};
use crate::scene::concourse::{Hall, MOUTH_WIDTH, rect, write};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{GLOSS_PAVING, Wall, finish_materials};
use std::sync::Arc;

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code.starts_with("K1")
}

// ---- Ticket halls ----

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || upper.hall.windows.is_some() {
        return;
    }
    let build = match id {
        "139" => yeongdeungpo,
        "P142" => gasan,
        "P143" => doksan,
        "P144" => geumcheon,
        "P145" => seoksu,
        "P146" => gwanak,
        _ => return,
    };
    finish_materials(&b.kit);
    if id == "139" {
        lozenges(b, upper.hall);
    }
    build(&mut Room::new(b, upper));
}

/// Yeongdeungpo.
fn yeongdeungpo(room: &mut Room) {
    // 38183.
    room.adjuster(Left, -1.65);
    // 38192.
    if let Some(s) = room.slot(Left, 1.6, 1.2) {
        s.doorway(0xa9c4b8, "수유방");
    }
    // White doors (38187), a grey machine in a grey case (38188).
    if let Some(s) = room.slot(Right, 1.7, 1.8) {
        s.lockers(0xe6e8e8);
    }
    room.vending(Right, 3.4, &[0x8d9396]);
    // The shop in a dark frame (35028, 35031), the blue plan for the fingers
    // (38179) and the red telephones (38180).
    if let Some(s) = room.slot(End, -0.9, 2.8) {
        s.shop(2.8, "#3a3e42", "편의점", 0x33373a);
    }
    if let Some(s) = room.slot(End, 1.1, 0.7) {
        s.touch_plan();
    }
    if let Some(s) = room.slot(End, 1.9, 0.5) {
        s.phone(0., 0xc2352b);
    }
}
/// Gasan Digital Complex. The finish is that of the hall under the road.
fn gasan(room: &mut Room) {
    // 37820.
    room.adjuster(Left, -1.65);
    // The cash machine, blue all over (37816).
    if let Some(s) = room.slot(Left, 1.6, 0.84) {
        s.cabinet(0x2a5fb4, "#24428c", "현금 인출기");
    }
}
/// Doksan.
fn doksan(room: &mut Room) {
    // 37811.
    room.adjuster(Left, -1.65);
    // White, for certificates (34958).
    if let Some(s) = room.slot(Left, 1.6, 0.84) {
        s.cabinet(0xe6e8e8, "#24509a", "무인 민원발급기");
    }
    // By the stairs (34957).
    room.vending(Left, -8., &[0xb4b9bc]);
    // 34959.
    if let Some(s) = room.slot(Left, 14.2, 3.6) {
        s.shop(3.6, "#33373a", "편의점", 0x33373a);
    }
    // The window with a pale blue sheet over a black shelf, and the glass door
    // beside it (37809).
    if let Some(s) = room.slot(Right, 1.9, 2.2) {
        desk(room.b, &s, "역무실", 0xb5dbe8);
    }
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(0xa3aaad, "고객지원실");
    }
    // 19207.
    if let Some(s) = room.slot(End, 0., 1.9) {
        s.bench(1.8);
    }
}
/// Geumcheon-gu Office.
fn geumcheon(room: &mut Room) {
    // 26854, 31707, 34956, 37804.
    room.windows([2.25, 2.85], 0x33383c);
    // 37805.
    room.adjuster(Left, -1.65);
    // Two machines in blue grey (37803).
    room.vending(Right, 2.05, &[0x8c9dab, 0x8c9dab]);
    // 37804.
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(0xb4babc, "역무실");
    }
    // 37805.
    if let Some(s) = room.slot(End, 0., 1.4) {
        notices(room.b, &s, 2, 0x24509a);
    }
}
/// Seoksu.
fn seoksu(room: &mut Room) {
    // 31703, 31704, 37793, 37796, 37797.
    room.windows([2.25, 2.85], 0x33383c);
    // 37796.
    room.adjuster(Left, -1.65);
    // The booth for certificates (34953).
    if let Some(s) = room.slot(Left, 1.6, 0.84) {
        s.cabinet(0xe6e8e8, "#24509a", "무인 민원발급기");
    }
    // Behind green glass (34952).
    if let Some(s) = room.slot(Left, 13.6, 2.8) {
        s.shop(2.8, "#4a5458", "편의점", 0x7fa898);
    }
    // Navy board over the frosted doors (37798).
    if let Some(s) = room.slot(Left, -8., 1.2) {
        s.doorway(0xb4babc, "화장실");
    }
    // The lit green timetable (31703, 37796) and two machines (34952).
    if let Some(s) = room.slot(Right, 1.25, 0.9) {
        s.timetable("#4fae5a");
    }
    room.vending(Right, 3.2, &[0xb4b9bc, 0xc9cdce]);
    // Sheets in a case over the brick (37793).
    if let Some(s) = room.slot(End, 0., 1.6) {
        case(room.b, &s, 0x4a4e52, 3);
    }
}
/// Gwanak.
fn gwanak(room: &mut Room) {
    // 31698, 31699, 37789.
    room.windows([2.25, 2.85], 0x33383c);
    // 37789.
    room.adjuster(Left, -1.65);
    // 37786.
    if let Some(s) = room.slot(Left, 1.6, 0.84) {
        s.cabinet(0xe6e8e8, "#24509a", "무인 민원발급기");
    }
    // 37785.
    room.vending(Left, 13.4, &[0xe2e5e6, 0xe2e5e6]);
    // 37787; the dark door of the office (37788).
    if let Some(s) = room.slot(Right, 1.9, 2.2) {
        desk(room.b, &s, "표 사는 곳", 0xb5dbe8);
    }
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(0x3f474b, "역무실");
    }
}

/// Yeongdeungpo: red brown bands cross aslant in the pale floor, with a pale stone
/// where they meet (19200, 26850, 31870, 31877, 38181, 38187, 38188, 38192). Only
/// outside the gates, where the floor has no openings.
fn lozenges(b: &Batch, hall: &Hall) {
    const EVERY: f64 = 1.7;
    const HALF_BAND: f64 = 0.2;
    let &Hall { y, z, gate, left, right, .. } = hall;
    let (d0, d1, wide) = (gate + 1., z - 0.35, right - left);
    let sheet = |up: f64, color: u32, corners: [[f64; 2]; 4]| {
        let [p, q, r, s] = corners.map(|[d, x]| b.coord(d, x, y + up));
        b.quad(GLOSS_PAVING, p, q, r, s, color, 2.4);
    };
    let starts: Vec<f64> = js::upto(d0 - wide, d1, EVERY).collect();
    for &c in &starts {
        // How far across from its own side a band runs between both ends.
        let (from, to) = (js::max(0., d0 - c), js::min(wide, d1 - c));
        if to - from < 0.3 {
            continue;
        }
        let (u, v) = (c + from, c + to);
        let (l, r) = (left + from, left + to);
        sheet(0.004, 0x9c6e61, [[v - HALF_BAND, r], [v + HALF_BAND, r], [u + HALF_BAND, l], [u - HALF_BAND, l]]);
        let (l, r) = (right - to, right - from);
        sheet(0.006, 0x9c6e61, [[u - HALF_BAND, r], [u + HALF_BAND, r], [v + HALF_BAND, l], [v - HALF_BAND, l]]);
    }
    for &c in &starts {
        for &e in &starts {
            let x = (e - c + left + right) / 2.;
            let d = c + x - left;
            if x > left + HALF_BAND && x < right - HALF_BAND && d > d0 + HALF_BAND && d < d1 - HALF_BAND {
                sheet(0.008, 0xcfc6b8, [[d - HALF_BAND, x], [d, x + HALF_BAND], [d + HALF_BAND, x], [d, x - HALF_BAND]]);
            }
        }
    }
}

/// The foot of the walls. `runs` are the stretches of the left and the right wall
/// beside shops and passages.
pub fn walls(b: &Batch, id: &str, hall: &Hall, runs: &[Vec<[f64; 2]>; 2]) {
    if !ours(b) || !matches!(id, "P143" | "P145" | "P146") {
        return;
    }
    finish_materials(&b.kit);
    let layer = |key: Mat, pitch: f64, heights: [f64; 2], out: f64, color: u32| course(b, hall, runs, (key, pitch), heights, out, color);
    match id {
        // Tilted grey tiles under two salmon courses (34957, 34958, 37809, 37810,
        // 37811, 31712).
        "P143" => {
            layer(tilted(b), TILTED, [0.13, 0.76], 0.006, 0xffffff);
            layer(Mat::BASE, 1., [0.76, 0.86], 0.007, 0xc9958a);
            layer(Mat::BASE, 1., [0.9, 1.], 0.007, 0xc9958a);
        }
        // Orange brown brick under a dark cap (31704, 34953, 37793, 37796, 37797).
        "P145" => {
            layer(Wall::Brick.material(), Wall::Brick.pitch(), [0.13, 1.], 0.008, 0xb8713f);
            layer(Mat::BASE, 1., [1., 1.05], 0.012, 0x4a3a30);
        }
        // Red brown boards (31698, 31699, 37789).
        _ => {
            layer(Mat::BASE, 1., [0.13, 1.], 0.008, 0x8a5138);
            for low in [0.34, 0.56, 0.78] {
                layer(Mat::BASE, 1., [low, low + 0.012], 0.01, 0x6a3c29);
            }
            layer(Mat::BASE, 1., [1., 1.05], 0.012, 0x33302e);
        }
    }
}
/// A course of the walls between two heights, `out` before them: along both sides
/// and between the ways out.
fn course(b: &Batch, hall: &Hall, runs: &[Vec<[f64; 2]>; 2], (key, pitch): (Mat, f64), [low, high]: [f64; 2], out: f64, color: u32) {
    let &Hall { y, z, left, right, mouths: [m, n], .. } = hall;
    for (i, (x, s)) in [(left, 1.), (right, -1.)].into_iter().enumerate() {
        for &[from, to] in runs[i].iter().filter(|[from, to]| to - from > 0.3) {
            b.sweep(key, from, to, &[P(x + s * out, y + low), P(x + s * out, y + high)], color, pitch, 3.2);
        }
    }
    let half = MOUTH_WIDTH / 2.;
    let (m, n) = (js::min(m, n), js::max(m, n));
    for [l, r] in [[left, m - half], [m + half, n - half], [n + half, right]] {
        if r - l > 0.02 {
            let at = |x: f64, h: f64| b.coord(z - out, x, y + h);
            b.quad(key, at(l, low), at(l, high), at(r, high), at(r, low), color, pitch);
        }
    }
}
/// Side of the picture of tilted tiles, two of them across.
const TILTED: f64 = 0.56;
/// Square tiles of 0.2 m that stand on a corner.
fn tilted(b: &Batch) -> Mat {
    let name = "Doksan tilted tiles";
    let key = mat(name);
    if !b.kit.has(key) {
        let map = canvas_map(512., 512., |p, w, _| {
            p.set_fill_style(hex(0xc3c9c9));
            p.fill_rect(0., 0., w, w);
            p.set_stroke_style(hex(0x8b9495));
            p.set_line_width(5.);
            for i in -2..=4 {
                let u = f64::from(i) * w / 2.;
                for lean in [-1., 1.] {
                    p.begin_path();
                    p.move_to(u - lean * w, -w);
                    p.line_to(u + lean * 2. * w, 2. * w);
                    p.stroke();
                }
            }
        })
        .repeating();
        b.kit.set(name, Material { map: Some(Arc::new(map)), roughness: 0.4, metalness: 0.02, ..Material::standard() });
    }
    key
}

// ---- Guro ----

/// What stands in the hall of Guro. `ends` are the inner faces of the near wall
/// over the tracks and of the far one, `s` the way of the trains, `x` turns metres
/// of the plan into a place across and `stairs` are the middles of the platforms.
pub fn guro(b: &Batch, [near, far]: [f64; 2], s: f64, y: f64, x: &dyn Fn(f64) -> f64, stairs: &[f64]) {
    if !ours(b) {
        return;
    }
    finish_materials(&b.kit);
    let faces = if s > 0. { [Start, End] } else { [End, Start] };
    let wall = |u: f64| Spot { b, y, face: faces[1], at: x(u), line: far };
    // 40300.
    for u in [-46., -43.] {
        wall(u).doorway(0x8b9494, "화장실");
    }
    // 40296.
    wall(-38.).cabinet(0xc3c8ca, "#24509a", "무인 민원발급기");
    // Two blocks of white doors (40297).
    for u in [-32., -30.2] {
        wall(u).lockers(0xe6e8e8);
    }
    // 40302.
    wall(-22.).adjuster();
    // The pale yellow machine and the grey one (40295), benches along the wall (26851).
    cooler(&wall(-14.), 0xe6e2a0);
    cooler(&wall(-12.8), 0x9aa0a4);
    for u in [-17.4, 11.] {
        wall(u).bench(1.8);
    }
    // For telephones, hot drinks and photographs (40301).
    for (u, color, head, text) in [(5., 0xe3bd33, "#2c3034", "충전 보관함"), (5.9, 0x9aa0a4, "#7a2620", "따뜻한 음료"), (6.8, 0xe9ebea, "#2456b0", "증명사진")] {
        wall(u).cabinet(color, head, text);
    }
    // The large lit sheets (19203, 32888, 40303).
    for u in [-26., 15.] {
        lit_sheet(&wall(u));
    }
    // The shop among the stairs, seen through the gates (19203, 32888). It takes the
    // widest place between two of the doors.
    let mut ways: Vec<f64> = stairs.iter().copied().filter(|q| q * s > x(-29.) * s && q * s < x(1.) * s).collect();
    js::sort_by(&mut ways, |p, q| p - q);
    let gap = ways.windows(2).map(|w| (w[1] - w[0], (w[0] + w[1]) / 2.)).max_by(|p, q| p.0.total_cmp(&q.0));
    if let Some((_, at)) = gap.filter(|g| g.0 > 7.8) {
        Spot { b, y, face: faces[0], at, line: near }.shop(3.6, "#7a2620", "편의점", 0x3a3e42);
    }
}
/// A machine for cold drinks with a lit window.
fn cooler(s: &Spot, color: u32) {
    s.block(Mat::RUBBER, [0., 0.03, 0.02], [1.04, 0.06, 0.68], 0x24272a);
    s.block(Mat::PAINT, [0., 0.98, 0.], [1.1, 1.84, 0.74], color);
    s.block(Mat::LIGHT, [-0.12, 1.3, 0.74], [0.74, 1., 0.012], 0xdfe6e4);
    for row in 0..4 {
        let low = 0.86 + f64::from(row) * 0.24;
        s.block(Mat::STEEL, [-0.12, low - 0.02, 0.752], [0.74, 0.03, 0.02], 0xc9ced0);
        for i in 0..7 {
            let tone = [0x7a3b22, 0xd9d3c2, 0x3f8a4e, 0xc33a30, 0x2d5f9e, 0xd98b2b][((i * 5 + row * 2) % 6) as usize];
            s.block(Mat::BASE, [-0.42 + f64::from(i) * 0.1, low + 0.08, 0.752], [0.06, 0.16, 0.03], tone);
        }
    }
    s.block(Mat::RUBBER, [0.4, 1.24, 0.74], [0.16, 0.5, 0.012], 0x2e3338);
    s.block(Mat::RUBBER, [-0.12, 0.34, 0.74], [0.7, 0.2, 0.012], 0x22262a);
}
fn lit_sheet(s: &Spot) {
    let key = print(s.b, "Guro lit sheet", 1024., 576., 1.3, |p| {
        rect(p, "#f4f7f8", 0., 0., 1024., 576.);
        rect(p, "#3f8fc8", 0., 0., 1024., 150.);
        write(p, "우리 동네 소식", 512., 78., 84., 900., "#fff", 700);
        for i in 0..3 {
            let u = 60. + f64::from(i) * 316.;
            rect(p, ["#f0c05a", "#8cc48a", "#e59a8a"][i as usize], u, 200., 272., 220.);
            rect(p, "#8a949a", u, 452., 230., 16.);
            rect(p, "#b3babd", u, 488., 170., 14.);
        }
    });
    s.block(Mat::PAINT, [0., 1.6, 0.], [2.4, 1.4, 0.1], 0x2a2d30);
    s.face(key, [0., 1.6, 0.106], [2.3, 1.294]);
}

// ---- Platforms ----

/// Platform 1 of Sindorim: shops side by side in dark frames up to the stairs, a
/// white room beyond them, then a low wall of pale pink tiles under slats
/// (51243..51257; 51258..51260; 51261..51274; 9987..9993). `x` is the middle of
/// the glazed wall on side `s`, `reach` half the length of the platform.
pub fn sindorim(b: &Batch, [d, dir]: [f64; 2], x: f64, s: f64, f: f64, reach: f64) {
    const LONG: f64 = 4.;
    const DEEP: f64 = 1.5;
    let at = |t: f64| d + dir * t;
    let names = ["편의점", "커피 · 빵", "안경", "김밥", "휴대폰"];
    for (i, t) in js::upto(-98., -18.1, LONG).enumerate() {
        let mid = at(t + LONG / 2.);
        b.box_(Mat::BASE, mid, x - s * DEEP / 2., f + 1.36, DEEP, 2.72, LONG, 0x44494c);
        let front = Spot { b, y: f, face: if s > 0. { Right } else { Left }, at: mid, line: x - s * DEEP };
        front.shop(LONG, "#44494c", names[i % names.len()], 0x565c60);
    }
    let mid = at(-12.);
    b.box_(Mat::BASE, mid, x - s * DEEP / 2., f + 1.36, DEEP, 2.72, 7.6, 0xe1e1dc);
    b.box_(Mat::BASE, mid, x - s * (DEEP + 0.01), f + 0.09, 0.03, 0.18, 7.58, 0x4b4d4e);
    for o in [-2., 2.] {
        b.box_(Mat::STEEL, mid + o, x - s * (DEEP + 0.01), f + 1.05, 0.03, 2.1, 0.95, 0xb9bab5);
    }
    let (p, q) = (at(-8.), at(reach));
    let (a, z) = (js::min(p, q), js::max(p, q));
    b.sweep(Mat::BASE, a, z, &[P(x - s * 0.08, f), P(x - s * 0.08, f + 1.28)], 0xc6b1b2, 1., 3.2);
    for h in js::upto(1.5, 3.1, 0.22) {
        b.sweep(Mat::STEEL, a, z, &[P(x - s * 0.07, f + h), P(x - s * 0.02, f + h + 0.1)], 0x8f979a, 1., 3.2);
    }
}

/// Two machines in one case on a platform, `[d, x, f]` at the middle of its foot,
/// facing side `s`. Yeongdeungpo in grey with orange ends (2965, 38185, 38194,
/// 51347, 51348), Doksan in black (37812), Geumcheon-gu Office (37808) and Gwanak
/// (33509, 37790) in grey, Seoksu with an orange stripe (37800).
pub fn drinks(b: &Batch, id: &str, [d, x, f]: [f64; 3], s: f64) -> bool {
    if !ours(b) {
        return false;
    }
    let (frame, end, wide, paint) = match id {
        "139" => (0x55595d, 0xdc8a30, 0.62, [0x8d9396, 0xc3c8ca]),
        "P143" => (0x2f3336, 0x2f3336, 0., [0xb4b9bc, 0xb4b9bc]),
        "P144" => (0x9aa0a4, 0x9aa0a4, 0., [0xb4b9bc, 0xa6acaf]),
        "P145" => (0x8f9396, 0xdb7434, 0.14, [0x7d8386, 0xc3c8ca]),
        "P146" => (0x9aa0a4, 0x9aa0a4, 0., [0x9fa9ac, 0xb4b9bc]),
        _ => return false,
    };
    vendors(b, d, x, f, s, &paint, false);
    b.box_(Mat::PAINT, d, x, f + 1.95, 0.86, 0.16, 2.72, frame);
    b.box_(Mat::PAINT, d, x - s * 0.41, f + 0.95, 0.04, 1.84, 2.48, frame);
    for k in [-1., 1.] {
        b.box_(Mat::PAINT, d + k * 1.3, x, f + 0.935, 0.86, 1.87, 0.12, frame);
        if wide > 0. {
            b.box_(Mat::PAINT, d + k * 1.364, x, f + 0.95, wide, 1.8, 0.012, end);
        }
    }
    true
}
