//! What stands along the walls of the ticket halls of Line 9 from Noryangjin to
//! Sapyeong, and the canopies of glass in a grid of beams over five of their
//! exits. The walls of k1n_survey.rs say where there is room, the machines that
//! these halls share with the stations before them are in k9_survey.rs. Colours
//! and kinds of things are read off the photographs named at each piece. Where
//! a piece stands and how large it is are estimates. The words and pictures are
//! our own.
use super::exit_form::{Site, TINTED, Totem};
use super::hall_fittings::print;
use super::k1n_survey::Face::*;
use super::k1n_survey::{Room, Spot};
use super::k9_survey::{cash, lockers, old_adjuster, ours, phones, photo_booth, salt_bin, stand};
use super::line2_halls::Upper;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::exit_shape::{panes, prism};
use crate::scene::geometry::Batch;
use crate::scene::subway_entrances::Entrance;

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || upper.hall.windows.is_some() {
        return;
    }
    let build = match id {
        "917" => noryangjin,
        "918" => nodeul,
        "919" => heukseok,
        "921" => gubanpo,
        "922" => sinbanpo,
        "924" => sapyeong,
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
/// A shop in the wall: its board, what it sells and the frame.
fn shop(room: &mut Room, face: super::k1n_survey::Face, near: f64, wide: f64, board: &str, text: &str, frame: u32) {
    if let Some(s) = room.slot(face, near, wide) {
        s.shop(wide, board, text, frame);
    }
}
fn noryangjin(room: &mut Room) {
    // Clothes (30220, 50530) and cosmetics (50524).
    shop(room, Left, 12., 2.2, "#24272b", "옷 가게", 0x3a3f44);
    shop(room, Left, 17., 2.2, "#2b2f33", "화장품", 0x3a3f44);
    // 46980.
    stand(room, End, 0., REEDS, reeds);
}
fn nodeul(room: &mut Room) {
    // 39260.
    stand(room, Left, -1.65, 0.82, old_adjuster);
    // 39255.
    stand(room, Left, 12., LIBRARY, library);
    // Side by side in 39256, but the wall has no room here for all three.
    stand(room, Left, 17., 1.7, lockers);
    // 39259.
    stand(room, End, -3., 1., phones);
    // 35210.
    shop(room, End, 3., 2.2, "#2a7f88", "편의점", 0x3a4448);
    stand(room, End, 0., 0.84, cash);
}
fn heukseok(room: &mut Room) {
    // 39252.
    stand(room, Left, -1.65, 0.82, old_adjuster);
    // 39246, 39248, 39249.
    stand(room, Left, 12., 1.7, lockers);
    stand(room, Left, 13.8, 0.84, cash);
    stand(room, Left, 17., 1.5, photo_booth);
    // 35208 and, behind the cash machine, 39248.
    shop(room, End, -3., 2., "#2a7f88", "편의점", 0x3a4448);
    shop(room, End, 3., 2., "#2a4a78", "커피", 0x34424e);
}
fn gubanpo(room: &mut Room) {
    // 39234.
    stand(room, Left, -1.65, 0.82, old_adjuster);
    // Library, pictures and lockers in one row (39229). The lockers find no room
    // beside the other two here.
    stand(room, Left, 12., LIBRARY, library);
    stand(room, Left, 14.3, 1.5, photo_booth);
    // 39231.
    stand(room, Left, 17., 0.84, cash);
    stand(room, End, 3., 1.7, lockers);
    // 39230.
    stand(room, End, -3., 1., phones);
    // 39228.
    stand(room, Right, -1.4, 1.2, salt_bin);
}
fn sinbanpo(room: &mut Room) {
    // 39226, 47162.
    stand(room, Left, -1.65, 0.82, old_adjuster);
    // 39222.
    stand(room, Left, 12., 1.7, lockers);
    // Side by side in 39223.
    stand(room, Left, 17., 0.84, cash);
    stand(room, Left, 15.8, 1.5, photo_booth);
}
fn sapyeong(room: &mut Room) {
    // 39218.
    stand(room, Left, -1.65, 0.82, old_adjuster);
    // Side by side in 39217.
    stand(room, Left, 12., 0.84, cash);
    stand(room, Left, 13.3, 1.5, photo_booth);
    // 35200.
    shop(room, Left, 17., 2.2, "#2a7f88", "편의점", 0x3a4448);
    // The study room under a blue band (23475, 23476, 30199).
    shop(room, End, 0., 2.6, "#1f6fae", "스터디 카페", 0x8fa3b0);
    // 39213.
    stand(room, Right, -1.4, 1.2, salt_bin);
}

const LIBRARY: f64 = 2.4;
/// Dark cases that lend books, with a lit screen and a lit name above them
/// (39255, 39229).
fn library(s: &Spot) {
    let name = print(s.b, "Line 9 book machine name", 768., 96., 1.2, |p| {
        rect(p, "#1b1d20", 0., 0., 768., 96.);
        write(p, "스마트 도서관", 384., 50., 66., 700., "#eaf6ff", 700);
    });
    let screen = print(s.b, "Line 9 book machine screen", 192., 448., 1.15, |p| {
        rect(p, "#e6f2f4", 0., 0., 192., 448.);
        rect(p, "#2f8fa8", 0., 0., 192., 70.);
        write(p, "책 빌리기", 96., 36., 34., 176., "#fff", 700);
        for i in 0..12 {
            let (col, row) = (f64::from(i % 3), f64::from(i / 3));
            let color = ["#c8674f", "#5a7fb0", "#d9b04a", "#6f9f72", "#8a6fa8"][(i * 2 % 5) as usize];
            rect(p, color, 18. + col * 54., 92. + row * 86., 44., 66.);
        }
    });
    s.block(Mat::PAINT, [0., 1.0, 0.], [LIBRARY, 2., 0.62], 0x222427);
    for i in 0..3 {
        for j in 0..2 {
            let k = (i + j) % 2;
            let at = [-0.88 + f64::from(i) * 0.56, 0.54 + f64::from(j) * 0.92, 0.62];
            s.block(Mat::PAINT, at, [0.53, 0.89, 0.012], [0x5b5d60, 0x3b3d40][k as usize]);
        }
    }
    s.face(screen, [0.86, 1.36, 0.626], [0.44, 1.0267]);
    s.block(Mat::RUBBER, [0.86, 0.66, 0.62], [0.4, 0.2, 0.014], 0x0f1011);
    s.block(Mat::PAINT, [0., 2.16, 0.], [2.1, 0.26, 0.1], 0x1b1d20);
    s.face(name, [0., 2.16, 0.106], [2., 0.25]);
}

const REEDS: f64 = 3.4;
/// Pale slabs with a drawing in ink. The wall at Noryangjin shows branches of a
/// willow (46980), ours a bank of reeds.
fn reeds(s: &Spot) {
    let key = print(s.b, "Line 9 reeds in ink", 1360., 800., 0.95, |p| {
        rect(p, "#d6d1c2", 0., 0., 1360., 800.);
        for i in 0..46 {
            let n = f64::from(i);
            let x = 20. + n * 29. + 9. * js::sin(n * 2.4);
            let tall = 260. + 150. * js::sin(n * 0.17) + 90. * js::sin(n * 1.9);
            let bend = 26. + 14. * js::sin(n * 0.8);
            let tone = ["#4a4a46", "#6d6c66", "#8f8d84"][(i % 3) as usize];
            // Stalks lean over the further up they get.
            let at = |t: f64| (x + bend * t * t, 790. - tall * t);
            for k in 0..24 {
                let (u, v) = at(f64::from(k) / 24.);
                rect(p, tone, u, v - tall / 24., 3.5, tall / 24. + 1.);
            }
            for k in 0..9 {
                let (u, v) = at(1. - f64::from(k) * 0.022);
                let long = 10. + 2.4 * f64::from(k);
                rect(p, tone, u - long * 0.3, v, long, 4.);
            }
        }
        // Joints of the slabs.
        for i in 1..8 {
            rect(p, "#b9b4a5", f64::from(i) * 170., 0., 2., 800.);
        }
        for i in 1..5 {
            rect(p, "#b9b4a5", 0., f64::from(i) * 160., 1360., 2.);
        }
    });
    s.block(Mat::PAINT, [0., 1.4, 0.], [REEDS, 2., 0.03], 0xc9c4b5);
    s.face(key, [0., 1.4, 0.034], [REEDS - 0.04, 1.96]);
}

/// Sapyeong has the dark pillars of the line at both exits (30198, 24068).
pub fn totem(e: &Entrance) -> Option<Totem> {
    (!WEB_LOOK && e.station == "사평").then_some(Totem::Grey)
}
/// A canopy of glass between crossed beams.
struct Grid {
    metal: u32,
    /// Two broad piers and a closed strip between them, else pairs of slim legs.
    broad: bool,
    /// Round stubs of granite before the piers.
    stubs: bool,
}
fn grid(e: &Entrance) -> Option<Grid> {
    Some(match (e.station, e.exit) {
        // 33803, 32341 and 30198 show exit 1, 2030 and 23472 one without its number.
        ("사평", "1" | "2") => Grid { metal: 0x7d7873, broad: true, stubs: false },
        // 42677, 42676 and 42673, 42674.
        ("구반포", "2" | "3") => Grid { metal: 0x85837f, broad: false, stubs: true },
        // 24894, 19880.
        ("동작", "5") => Grid { metal: 0x7c7a78, broad: true, stubs: true },
        _ => return None,
    })
}
/// Whether the exit brings a roof from here, see `own_hood` in line2_mouths.rs.
pub fn own(e: &Entrance) -> bool {
    !WEB_LOOK && grid(e).is_some()
}
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    const THICK: f64 = 0.3;
    const ROWS: f64 = 8.;
    let Some(Grid { metal, broad, stubs }) = grid(e) else { return };
    let (point, block) = (s.point, s.block);
    let (front, back) = (-e.length / 2., e.length / 2.);
    let line = e.width / 2. - 0.13;
    // It keeps clear of whatever stands close beside the exit.
    let v0 = front - js::max(0., js::min(1., e.apron[2] - 0.3));
    let v1 = back + js::max(0., js::min(0.2, e.apron[3] - 0.1));
    let out = |room: f64| e.width / 2. + js::max(0., js::min(0.25, room - 0.05));
    let (u0, u1) = (-out(e.apron[0]), out(e.apron[1]));
    // The roof falls a little towards the far end.
    let top = |v: f64| 3.18 - 0.36 * (v - v0) / (v1 - v0);
    let along = |u: f64, wide: f64, [from, to]: [f64; 2], [high, low]: [f64; 2]| {
        let ring = |v: f64| {
            let (l, r) = (u - wide / 2., u + wide / 2.);
            [[l, top(v) - low, v], [l, top(v) - high, v], [r, top(v) - high, v], [r, top(v) - low, v]]
        };
        prism(b, s, Mat::PAINT, ring(from), ring(to), metal);
    };
    for u in [u0 + 0.13, u1 - 0.13] {
        along(u, 0.26, [v0, v1], [0., THICK]);
    }
    let middle = (u0 + u1) / 2.;
    let inner = u1 - u0 - 0.52;
    let across = |v: f64, deep: f64| {
        along(middle, inner, [v - deep / 2., v + deep / 2.], [0., THICK]);
    };
    across(v0 + 0.08, 0.16);
    across(v1 - 0.08, 0.16);
    let pitch = (v1 - v0) / ROWS;
    for i in js::range(1., ROWS) {
        let v = v0 + pitch * i;
        along(middle, inner, [v - 0.04, v + 0.04], [0.06, 0.24]);
    }
    for k in [0.25, 0.5, 0.75] {
        along(u0 + 0.26 + inner * k, 0.08, [v0 + 0.16, v1 - 0.16], [0.06, 0.24]);
    }
    if broad {
        // The closed strip between the piers (2030, 33803).
        along(middle, inner, [front + 0.2, front + 1.1], [0.02, THICK + 0.04]);
    }
    let pane = |u: f64, v: f64| point(u, top(v) - 0.05, v);
    let (l, r) = (u0 + 0.2, u1 - 0.2);
    super::k7_survey::both(b, TINTED, [pane(l, v0 + 0.1), pane(l, v1 - 0.1), pane(r, v1 - 0.1), pane(r, v0 + 0.1)], 0xd3dcda);
    let under = |v: f64| top(v) - THICK + 0.01;
    for side in [-1., 1.] {
        // Wider at the top, along the street and into the mouth.
        let leg = |half: f64, inward: f64, [a, z]: [f64; 2], [p, q]: [f64; 2]| {
            let ring = |inward: f64, near: [f64; 2], far: [f64; 2]| {
                let (x, y) = (side * (line + half), side * (line - half - inward));
                let (l, r) = (js::min(x, y), js::max(x, y));
                [[l, near[1], near[0]], [r, near[1], near[0]], [r, far[1], far[0]], [l, far[1], far[0]]]
            };
            let (low, high) = (ring(0., [a, 0.02], [z, 0.02]), ring(inward, [p, under(p)], [q, under(q)]));
            prism(b, s, Mat::PAINT, low, high, metal);
        };
        if broad {
            leg(0.17, 0.16, [front + 0.5, front + 1.05], [front + 0.1, front + 1.3]);
        } else {
            leg(0.12, 0., [front + 0.45, front + 0.65], [front + 0.05, front + 0.25]);
            leg(0.12, 0., [front + 0.6, front + 0.8], [front + 1.05, front + 1.25]);
        }
        if stubs {
            let x = side * line;
            b.rod(Mat::BASE, point(x, -0.45, front + 0.14), point(x, 0.5, front + 0.14), 0.25, 0x8f8d89, 0.);
        }
        panes(b, s, side * line, front + 1.25, back, &|v| under(v), metal);
    }
    // The train indicator (2030, 33803, 42673, 42677).
    let v = front + 1.55;
    let wide = js::min(1.5, e.width * 0.4);
    block(Mat::RUBBER, 0., under(v) - 0.24, v, wide, 0.24, 0.1, 0x232527);
    block(Mat::LAMP, -0.12, under(v) - 0.21, v - 0.057, wide * 0.68, 0.07, 0.008, 0x9fc43a);
    // The board lies on the front edge (32341, 33803, 19880).
    const HIGH: f64 = 0.27;
    let long = js::min(2.6, inner);
    let key = print(b, &format!("Seoul exit board {}", e.node), 1024., js::round(1024. * HIGH / long), 0.92, |p| {
        let mid = 512. * HIGH / long;
        rect(p, "#26282b", 0., 0., 1024., mid * 2.);
        write(p, e.exit, 60., mid, 70., 90., "#ffca34", 700);
        write(p, e.station, 400., mid, 64., 330., "#f8f7ee", 700);
        write(p, e.en, 730., mid, 30., 260., "#f8f7ee", 600);
    });
    block(Mat::RUBBER, middle, top(v0) - THICK / 2., v0 - 0.012, long + 0.03, HIGH + 0.02, 0.02, 0x26282b);
    block(key, middle, top(v0) - THICK / 2., v0 - 0.028, long, HIGH, 0.008, 0xffffff);
}
