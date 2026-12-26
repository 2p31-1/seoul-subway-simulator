//! What sets the first stations of Line 9 apart, from Gaehwa to Jeungmi: the
//! waiting room, machines and fence on the open platform of Gaehwa, benches and
//! machines at Gimpo Airport and Gayang, bright blades beside the lamps of
//! Yangcheon Hyanggyo and Jeungmi, the leaning frames of the exits of Jeungmi,
//! and what stands along the walls of the ticket halls. The walls of
//! k1n_survey.rs say where there is room. Colours and kinds of things are read
//! off the photographs named at each piece. Where a piece stands and how large
//! it is are estimates. The words and pictures are our own.
use super::canopies::vendors;
use super::exit_form::Site;
use super::goldline::purifier;
use super::hall_fittings::print;
use super::k1n_survey::Face::{self, *};
use super::k1n_survey::{Room, Spot};
use super::line2_halls::Upper;
use super::nine_machines::machines;
use crate::canvas::{Pen, css};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::exit_shape::prism;
use crate::scene::geometry::*;
use crate::scene::nine_station::hi_seoul;
use crate::scene::subway_entrances::Entrance;

const RED: u32 = 0xc4242b;

pub(super) fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code.starts_with("K9")
}

/// Gaehwa: a yellow plank on a box of grey sheet with letters on it (35231).
/// `at` is the place along the track, the place across it and the floor.
pub fn bench(b: &Batch, id: &str, [d, x, f]: [f64; 3]) -> bool {
    let own = ours(b) && id == "901";
    if own {
        b.box_(Mat::PAINT, d, x, f + 0.2, 0.38, 0.4, 1.74, 0x9a9da0);
        b.box_(Mat::PAINT, d, x, f + 0.425, 0.46, 0.05, 1.8, 0xd79e57);
        hi_seoul(b, d, x, f + 0.22, 0.194);
        b.face(Mat::SHADOW, d, x, f + 0.03, 1.1, 2.6, 0., WHITE, -HALF);
    }
    own
}

/// The island of Gaehwa. `c` is its middle, `half` its half width. Metres `t`
/// count from the middle of the station away from the ticket hall, as in
/// gaehwa.rs: columns stand at every twelfth metre from 11, boards at 5, 29
/// and 53, benches at 17 and 41.
pub fn gaehwa(b: &Batch, middle: f64, c: f64, half: f64, f: f64) {
    if !ours(b) {
        return;
    }
    let dir = b.course.dir;
    let at = |t: f64| middle + dir * t;
    waiting_room(b, at(47.), c, f);
    // Machines between the columns (7348, 26496, 26541, 39366).
    vendors(b, at(25.2), c - 0.1, f, 1., &[0xc9cdd0, 0xc9cdd0], false);
    vendors(b, at(1.4), c + 0.1, f, -1., &[0x5d6266, 0xc9cdd0], false);
    // Red signs for the emergency telephone on the pipes (231, 7348, 26541, 26542).
    for t in [-1., 23.] {
        for s in [-1., 1.] {
            call_sign(b, at(t), c + s * 0.72, f + 2.25);
        }
    }
    fence(b, at(60.), dir, c, half, f);
}
/// A room round one of the columns: sheet above, glass below, blue seats
/// (26550, 32439, 39366, 41390).
fn waiting_room(b: &Batch, d: f64, c: f64, f: f64) {
    const LONG: f64 = 3.7;
    const WIDE: f64 = 1.3;
    const HEAD: f64 = 2.15;
    const TOP: f64 = 3.05;
    let (white, blue, steel) = (0xdadfe3, 0x98a4b2, 0xbfc3c5);
    for s in [-1., 1.] {
        // The band above is white along the sides and grey-blue at the ends.
        b.box_(Mat::PAINT, d, c + s * WIDE, f + (HEAD + TOP) / 2., 0.06, TOP - HEAD, 2. * LONG, white);
        b.box_(Mat::PAINT, d + s * LONG, c, f + (HEAD + TOP) / 2., 2. * WIDE + 0.06, TOP - HEAD, 0.06, blue);
        b.box_(Mat::GLASS, d, c + s * WIDE, f + HEAD / 2., 0.014, HEAD, 2. * LONG, 0xc6d8d8);
        b.box_(Mat::STEEL, d, c + s * WIDE, f + 0.05, 0.07, 0.1, 2. * LONG, steel);
        // White lines across the glass.
        for i in 0..4 {
            b.box_(Mat::PAINT, d, c + s * (WIDE + 0.01), f + 1.05 + f64::from(i) * 0.07, 0.004, 0.022, 2. * LONG - 0.1, 0xe9eeee);
        }
        for i in 0..=6 {
            let u = (f64::from(i) / 3. - 1.) * LONG;
            b.box_(Mat::STEEL, d + u, c + s * WIDE, f + HEAD / 2., 0.08, HEAD, 0.07, steel);
        }
        // A solid panel in the middle of each end and glass on either side of it.
        b.box_(Mat::PAINT, d + s * LONG, c, f + HEAD / 2., 1.1, HEAD, 0.06, blue);
        b.box_(Mat::PAINT, d + s * (LONG + 0.034), c, f + 1.5, 0.5, 0.36, 0.008, 0xe8e6df);
        for k in [-1., 1.] {
            b.box_(Mat::GLASS, d + s * LONG, c + k * 0.925, f + HEAD / 2., 0.7, HEAD, 0.014, 0xc6d8d8);
            b.box_(Mat::STEEL, d + s * LONG, c + k * 0.925, f + 0.05, 0.7, 0.1, 0.07, steel);
            b.box_(Mat::STEEL, d + s * (LONG + 0.02), c + k * 0.64, f + 1.05, 0.03, 0.4, 0.05, steel);
        }
        // Seats in two rows, back to back, between the column and the ends.
        for i in 0..4 {
            let q = d + s * (1.3 + f64::from(i) * 0.5);
            for k in [-1., 1.] {
                b.box_(Mat::PAINT, q, c + k * 0.27, f + 0.43, 0.42, 0.05, 0.45, 0x2f69b4);
                b.box_(Mat::PAINT, q, c + k * 0.05, f + 0.64, 0.04, 0.38, 0.45, 0x2f69b4);
            }
        }
        for u in [1.3, 2.8] {
            b.box_(Mat::STEEL, d + s * u, c, f + 0.2, 0.6, 0.4, 0.05, 0x7b8083);
        }
    }
    b.box_(Mat::PAINT, d, c, f + TOP + 0.03, 2. * WIDE + 0.1, 0.06, 2. * LONG + 0.1, 0xcfd4d7);
    b.box_(Mat::LAMP, d - 2.2, c, f + TOP - 0.02, 0.2, 0.02, 1.2, 0xeef2f4);
    b.box_(Mat::LAMP, d + 2.2, c, f + TOP - 0.02, 0.2, 0.02, 1.2, 0xeef2f4);
}
fn call_sign(b: &Batch, d: f64, x: f64, y: f64) {
    let key = print(b, "Gaehwa emergency sign", 192., 160., 1.05, |p| {
        rect(p, "#c4242b", 0., 0., 192., 160.);
        rect(p, "#fff", 8., 8., 176., 4.);
        rect(p, "#fff", 8., 148., 176., 4.);
        write(p, "비상", 46., 58., 40., 80., "#fff", 700);
        write(p, "SOS", 46., 108., 34., 80., "#fff", 700);
        handset(p, 126., 80., 0.9);
    });
    b.box_(Mat::PAINT, d, x, y, 0.36, 0.3, 0.05, RED);
    for (o, yaw) in [(-1., 0.), (1., PI)] {
        b.face(key, d + o * 0.028, x, y, 0.35, 0.292, yaw, WHITE, 0.);
    }
}
/// The receiver of a telephone, 100 pixels high at `k` = 1.
fn handset(p: &Pen, x: f64, y: f64, k: f64) {
    p.set_stroke_style(css("#fff"));
    p.set_line_width(16. * k);
    p.begin_path();
    p.arc(x + 34. * k, y, 46. * k, PI * 0.72, PI * 1.28);
    p.stroke();
    rect(p, "#fff", x - 8. * k, y - 48. * k, 28. * k, 24. * k);
    rect(p, "#fff", x - 8. * k, y + 24. * k, 28. * k, 24. * k);
}
/// Steel bars across the far end of the platform beside the last column, an
/// orange mirror and box and a black chair before them (32440, 47646 to 47648).
fn fence(b: &Batch, d: f64, dir: f64, c: f64, half: f64, f: f64) {
    let steel = 0xc3c6c6;
    for s in [-1., 1.] {
        let (from, to) = (0.78, half - 0.45);
        let mid = (from + to) / 2.;
        if to - from < 1. {
            continue;
        }
        for [l, r] in [[from, mid - 0.04], [mid + 0.04, to]] {
            let p = |x: f64, h: f64| b.coord(d, c + s * x, f + h);
            for h in [0.16, 1.24] {
                b.rod(Mat::STEEL, p(l + 0.1, h), p(r - 0.1, h), 0.024, steel, 0.);
            }
            // The corners of each panel are bent.
            for (x, k) in [(l, 1.), (r, -1.)] {
                b.rod(Mat::STEEL, p(x, 0.), p(x, 1.14), 0.024, steel, 0.);
                b.rod(Mat::STEEL, p(x, 1.14), p(x + k * 0.1, 1.24), 0.024, steel, 0.);
            }
            for x in js::upto(l + 0.13, r - 0.06, 0.13) {
                b.rod(Mat::STEEL, p(x, 0.16), p(x, 1.24), 0.011, steel, 0.);
            }
        }
    }
    let orange = 0xd9652a;
    let near = d - dir * 0.35;
    let x = c + half - 0.9;
    b.pole(Mat::PAINT, near, x, f + 0.75, 0.035, 1.5, orange);
    b.pole(Mat::PAINT, near, x, f + 0.04, 0.12, 0.08, orange);
    b.box_(Mat::PAINT, near - dir * 0.05, x, f + 1.72, 0.5, 0.66, 0.05, orange);
    b.box_(Mat::CHROME, near - dir * 0.08, x, f + 1.72, 0.42, 0.58, 0.012, 0xdfe6e8);
    b.box_(Mat::PAINT, near, c + half * 0.45, f + 0.45, 0.42, 0.82, 0.36, orange);
    b.box_(Mat::PAINT, near, c + half * 0.45, f + 0.88, 0.45, 0.06, 0.39, 0xe57a3a);
    // The chair stands before the column, whose foot is 0.77 deep.
    let q = d - dir * 2.15;
    b.box_(Mat::RUBBER, q, c, f + 0.44, 0.42, 0.06, 0.42, 0x202224);
    b.box_(Mat::RUBBER, q + dir * 0.2, c, f + 0.7, 0.42, 0.46, 0.05, 0x202224);
    for o in [-0.18, 0.18] {
        for k in [-0.18, 0.18] {
            b.box_(Mat::RUBBER, q + o, c + k, f + 0.21, 0.025, 0.42, 0.025, 0x202224);
        }
    }
}

/// What stands between the columns of Line 9 at Gimpo Airport, and what is
/// round them. `i` counts the columns from the middle of the station, `s` points
/// from the track to the island. The airport railway sees the same island.
pub fn gimpo_column(b: &Batch, i: f64, d: f64, x: f64, s: f64, f: f64) {
    if WEB_LOOK {
        return;
    }
    match (i as i32).rem_euclid(4) {
        // A white cleaner of the air on either side of the column (41327).
        0 => {
            for o in [-1.05, 1.05] {
                purifier(b, d + o, x + s * 0.25, -s, f);
            }
        }
        // 36892.
        2 => machines(b, "902", d + 3.75, x + s * 0.42, -s, f, 1.),
        // Single blocks of pale stone with a timber seat (26555, 41329).
        _ => {
            for k in 0..4 {
                let q = d + 3.75 + (f64::from(k) - 1.5) * 0.9;
                b.box_(Mat::PAINT, q, x, f + 0.2, 0.5, 0.4, 0.5, 0xbdb7ad);
                b.box_(Mat::PAINT, q, x, f + 0.425, 0.52, 0.05, 0.52, 0x96613f);
            }
            b.face(Mat::SHADOW, d + 3.75, x, f + 0.03, 1.1, 4., 0., WHITE, -HALF);
            // The other lines in their colours (227, 4160, 4161, 4162).
            let key = print(b, "Gimpo transfer guide", 512., 352., 0.98, |p| {
                rect(p, "#24282c", 0., 0., 512., 112.);
                write(p, "갈아타는 곳", 296., 44., 50., 380., "#fff", 700);
                write(p, "Transfer", 296., 88., 28., 380., "#dfe3e5", 500);
                rect(p, "#fff", 48., 34., 10., 52.);
                p.set_fill_style(css("#fff"));
                p.begin_path();
                p.move_to(53., 18.);
                p.line_to(78., 48.);
                p.line_to(28., 48.);
                p.fill();
                for (i, (color, name)) in
                    [("#8b50a4", "5호선"), ("#a17e46", "김포골드라인"), ("#81a914", "서해선"), ("#0090d2", "공항철도")].into_iter().enumerate()
                {
                    let y = 112. + i as f64 * 60.;
                    rect(p, color, 0., y, 512., 60.);
                    write(p, name, 256., y + 31., 36., 480., "#fff", 700);
                }
            });
            let r = 0.71;
            let tall = r * WRAP_ANGLE * 352. / 512.;
            for yaw in [0., PI] {
                b.wrap(key, d, x, f + 1.62, r, tall, yaw, WHITE);
            }
        }
    }
}

/// The machine for snacks and the air cleaner between the last columns of each
/// island at Gayang (39329, 26545).
pub fn gayang(b: &Batch, middle: f64, x: f64, f: f64) {
    if ours(b) {
        let dir = b.course.dir;
        machines(b, "907", middle + 52.6 * dir, x - 0.42, 1., f, dir);
    }
}

/// Bent blades of bright metal beside the lamps of the light box, at Yangcheon
/// Hyanggyo (232, 4670, 32412) and Jeungmi (531, 4668). `r` is half its width.
pub fn blades(b: &Batch, code: f64, runs: &[[f64; 2]], x: f64, r: f64, roof: f64) {
    if WEB_LOOK || !matches!(code as u32, 906 | 908 | 909 | 910 | 912 | 915 | 916 | 918 | 919 | 921 | 922) {
        return;
    }
    const PARTS: i32 = 4;
    let point = |u: f64, k: i32| {
        let t = f64::from(k) / f64::from(PARTS);
        P(x + (u * 0.65 - 0.2 + t * 0.5) * r, roof - 0.134 - 0.13 * t * t)
    };
    for u in [-1., 0., 1.] {
        for k in 0..PARTS {
            // Each strip a little darker towards the hanging edge.
            let color = [0xf1f3f4, 0xe3e6e8, 0xd2d6d9, 0xbfc4c8][k as usize];
            for &[from, to] in runs {
                b.sweep(Mat::STEEL, from, to, &[point(u, k), point(u, k + 1)], color, 1., 3.2);
            }
        }
    }
}

/// The exits of Jeungmi have one upright and one leaning pier, the latter on
/// the side of the road: 528, 27857 and 30240 on the right, 433 on the left.
/// Exit 2 follows the plan of the street. Tells how far the foot of the pier on
/// `side` stands in; positive sides lie to the left of somebody who goes in.
pub fn foot(e: &Entrance, side: f64) -> f64 {
    let road = match e.exit {
        "1" | "3" => -1.,
        _ => 1.,
    };
    let leans = e.station == "증미" && side == road || super::k9_west::leans(e) && side == 1.;
    if !WEB_LOOK && leans { -side * 0.46 } else { 0. }
}
/// Broad posts along both sides that lean towards the front (27858, 528, 433).
pub fn leaning_posts(b: &Batch, e: &Entrance, s: &Site) {
    if WEB_LOOK || e.station != "증미" && !super::k9_west::leans(e) {
        return;
    }
    const WIDE: f64 = 0.42;
    const LEAN: f64 = 0.8;
    let (front, back) = (-e.length / 2. + 0.7, e.length / 2.);
    let high = |v: f64| 2.86 - 0.62 * js::max(0., (v - front) / (back - front));
    for v in js::upto(front + 1.7, back - WIDE, 1.45) {
        let top = v - LEAN;
        for side in [-1., 1.] {
            let (p, q) = (side * (e.width / 2. - 0.05), side * (e.width / 2. + 0.09));
            let (l, r) = (js::min(p, q), js::max(p, q));
            let ring = |v: f64, near: f64, far: f64| [[l, near, v], [r, near, v], [r, far, v + WIDE], [l, far, v + WIDE]];
            prism(b, s, Mat::PAINT, ring(v, 0.3, 0.3), ring(top, high(top), high(top + WIDE)), e.tint);
        }
    }
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || upper.hall.windows.is_some() {
        return;
    }
    let build = match id {
        "903" => airport_market,
        "904" => sinbanghwa,
        "905" => magongnaru,
        "906" => hyanggyo,
        "908" => jeungmi,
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
pub(super) fn stand(room: &mut Room, face: Face, near: f64, wide: f64, draw: fn(&Spot)) {
    if let Some(s) = room.slot(face, near, wide) {
        draw(&s);
    }
}
pub(super) fn cash(s: &Spot) {
    s.cabinet(0x8d9396, "#4a4f55", "현금 인출기");
}
// The left wall is free for some five metres before the ways out, the end wall
// for less. The first piece of each row stands at its near end, the next at the
// far one, so that a third finds room between them.
fn airport_market(room: &mut Room) {
    // 39356.
    stand(room, Left, -1.65, 0.82, adjuster);
    stand(room, End, -0.9, 0.5, heart_case);
    // 35227, 39355.
    if let Some(s) = room.slot(Left, 12., 3.) {
        s.shop(3., "#3b5a9a", "편의점", 0x9da3a6);
    }
    // 39358.
    room.vending(Left, 17., &[0x2c62a8]);
    // 39357.
    stand(room, End, 0.6, 1., hydrant);
}
fn sinbanghwa(room: &mut Room) {
    // 39353.
    stand(room, Left, -1.65, 0.82, adjuster);
    // The booth and the lit plan next to it (39349), 39350.
    stand(room, Left, 12., 1.5, photo_booth);
    stand(room, Left, 17., 1.7, lockers);
    stand(room, Left, 14.1, 1.1, town_map);
    // 30255, 30256.
    if let Some(s) = room.slot(End, -3., 2.2) {
        s.shop(2.2, "#6a4a36", "옷 · 가방", 0x8f9698);
    }
    // 39351.
    stand(room, End, 3., 1.2, salt_bin);
}
fn magongnaru(room: &mut Room) {
    // 39341.
    stand(room, Left, -1.65, 0.82, adjuster);
    // Refunds and lockers in one row, cash beside them (39338).
    stand(room, Left, 12., 0.84, refund);
    stand(room, Left, 17., 1.7, lockers);
    stand(room, Left, 14., 1.7, lockers);
    stand(room, End, -3., 0.84, cash);
    // 39340.
    stand(room, End, 3., 1.2, salt_bin);
    stand(room, End, 0., 1.1, town_map);
}
fn hyanggyo(room: &mut Room) {
    // 39335.
    stand(room, Left, -1.65, 0.82, adjuster);
    // 23712.
    stand(room, Right, -1.4, 0.5, heart_case);
    // The house of brick (23711), 39332.
    stand(room, Left, 12., 2.5, brick_house);
    stand(room, Left, 17., 1.7, lockers);
    // 39331, 39330.
    stand(room, End, -3., 1., phones);
    stand(room, End, 3., 0.84, cash);
    // 35221.
    if let Some(s) = room.slot(End, 0., 2.) {
        s.shop(2., "#4a3f86", "편의점", 0x9da3a6);
    }
}
fn jeungmi(room: &mut Room) {
    // 39319.
    stand(room, Left, -1.65, 0.82, old_adjuster);
    // Shops with their goods outside (27824, 30242).
    if let Some(s) = room.slot(Left, 12., 2.8) {
        s.shop(2.8, "#1f5e66", "화장품", 0x3a4448);
    }
    // 39318.
    room.vending(Left, 17., &[0x2c62a8]);
    // 39316, 39315.
    stand(room, End, -3., 1., phones);
    stand(room, End, 3., 1.7, lockers);
}

/// The machine that settles fares: a black head round the screen, a gold
/// field with slots, grey below (39335, 39341, 39353, 39356, 39362).
pub(super) fn adjuster(s: &Spot) {
    let key = print(s.b, "Line 9 fare adjuster", 336., 480., 1., |p| {
        rect(p, "#1d2023", 0., 0., 336., 480.);
        write(p, "교통카드 정산 · 충전기", 168., 30., 28., 300., "#fff", 700);
        rect(p, "#b79a5c", 30., 54., 276., 10.);
        rect(p, "#e8eef0", 48., 104., 240., 132.);
        rect(p, "#c8a263", 76., 140., 74., 60.);
        rect(p, "#58b04a", 186., 140., 74., 60.);
        rect(p, "#c7a766", 24., 262., 288., 196.);
        rect(p, "#c0282f", 44., 284., 72., 54.);
        rect(p, "#1d2023", 58., 300., 44., 16.);
        rect(p, "#24282b", 134., 284., 72., 54.);
        rect(p, "#e8eef0", 146., 306., 48., 10.);
        rect(p, "#e9b92a", 48., 356., 150., 66.);
        rect(p, "#24282b", 96., 436., 120., 12.);
    });
    s.block(Mat::PAINT, [0., 0.38, 0.02], [0.72, 0.76, 0.52], 0xb4b7b8);
    s.block(Mat::PAINT, [0., 1.31, 0.], [0.78, 1.12, 0.58], 0x1d2023);
    s.face(key, [0., 1.31, 0.586], [0.77, 1.1]);
}
/// The older one of Jeungmi: grey from top to foot under a small black plate (39319).
pub(super) fn old_adjuster(s: &Spot) {
    let key = print(s.b, "Line 9 old fare adjuster", 336., 760., 0.96, |p| {
        rect(p, "#b9bcbb", 0., 0., 336., 760.);
        rect(p, "#24303c", 34., 24., 268., 62.);
        write(p, "교통카드 정산기", 168., 56., 32., 250., "#fff", 700);
        rect(p, "#e9ebea", 30., 120., 276., 210.);
        rect(p, "#24282b", 44., 136., 150., 170.);
        rect(p, "#e7c08a", 56., 148., 126., 130.);
        rect(p, "#2c3034", 212., 170., 80., 120.);
        rect(p, "#e9b92a", 212., 128., 80., 34.);
        rect(p, "#d8b13c", 50., 352., 150., 66.);
        rect(p, "#24282b", 64., 366., 122., 38.);
    });
    s.block(Mat::PAINT, [0., 0.92, 0.], [0.78, 1.84, 0.62], 0xb9bcbb);
    s.face(key, [0., 0.94, 0.626], [0.76, 1.72]);
}
/// Blue cases with a screen in the first column of doors (39315, 39332, 39338, 39350).
pub(super) fn lockers(s: &Spot) {
    let title = print(s.b, "Line 9 lockers", 512., 80., 1., |p| {
        rect(p, "#22262b", 0., 0., 512., 80.);
        write(p, "무인물품보관함", 256., 42., 48., 480., "#fff", 700);
    });
    s.block(Mat::PAINT, [0., 0.92, 0.], [1.62, 1.84, 0.56], 0x24539f);
    s.block(Mat::PAINT, [0., 1.94, 0.], [1.62, 0.2, 0.5], 0x22262b);
    s.face(title, [0., 1.94, 0.506], [1.2, 0.1875]);
    s.block(Mat::PAINT, [-0.54, 0.92, 0.56], [0.5, 1.78, 0.012], 0x2f62b5);
    s.block(Mat::RUBBER, [-0.54, 1.4, 0.572], [0.36, 0.34, 0.006], 0x1a1d20);
    s.block(Mat::LIGHT, [-0.54, 1.41, 0.578], [0.3, 0.24, 0.004], 0xcfe0ea);
    s.block(Mat::PAINT, [-0.54, 1.68, 0.572], [0.3, 0.14, 0.004], 0xe2c13f);
    s.block(Mat::RUBBER, [-0.54, 0.22, 0.572], [0.24, 0.08, 0.004], 0x1a1d20);
    for (col, u) in [0., 0.54].into_iter().enumerate() {
        let mut h = 0.05;
        for (row, high) in [0.55, 0.3, 0.3, 0.3, 0.3].into_iter().enumerate() {
            s.block(Mat::PAINT, [u, h + high / 2., 0.56], [0.5, high - 0.025, 0.012], 0x2f62b5);
            // Two of the doors carry a white notice, the others a dark pane.
            let notice = row == 4 || row == 3 && col == 1;
            let color = if notice { 0xe9eef2 } else { 0x243a5e };
            s.block(Mat::PAINT, [u, h + high / 2., 0.572], [0.36, high * 0.56, 0.004], color);
            h += high;
        }
    }
}
/// Deposits on single tickets are paid back here (39338).
fn refund(s: &Spot) {
    let key = print(s.b, "Line 9 deposit refund", 320., 384., 1., |p| {
        rect(p, "#c3b28a", 0., 0., 320., 384.);
        rect(p, "#e9ebea", 0., 0., 320., 52.);
        write(p, "보증금 환급기", 160., 28., 34., 300., "#24282b", 700);
        rect(p, "#24282b", 26., 72., 268., 220.);
        rect(p, "#5f7f9a", 42., 90., 150., 100.);
        rect(p, "#d8b13c", 42., 206., 110., 60.);
        rect(p, "#8d9396", 214., 96., 60., 60.);
        rect(p, "#24282b", 60., 320., 200., 30.);
    });
    s.block(Mat::PAINT, [0., 0.36, 0.], [0.74, 0.72, 0.68], 0xe3e6e6);
    s.block(Mat::PAINT, [0., 1.16, 0.], [0.74, 0.9, 0.56], 0xe3e6e6);
    s.face(key, [0., 1.16, 0.566], [0.72, 0.864]);
}
/// Two telephones on a grey board between two posts, a lit cube over each (39331).
pub(super) fn phones(s: &Spot) {
    let cube = print(s.b, "Line 9 telephone cube", 128., 128., 1.15, |p| {
        rect(p, "#2f3236", 0., 0., 128., 128.);
        handset(p, 56., 64., 0.75);
    });
    let grey = 0x77787a;
    s.block(Mat::PAINT, [0., 1.36, 0.04], [0.92, 0.8, 0.06], grey);
    s.block(Mat::PAINT, [0., 1., 0.1], [0.96, 0.05, 0.24], grey);
    for (k, color) in [(-0.24, 0xb9bfc2), (0.24, 0x8a3034)] {
        s.block(Mat::PAINT, [k, 0.5, 0.05], [0.16, 1., 0.1], grey);
        s.block(Mat::PAINT, [k, 0.03, 0.02], [0.28, 0.06, 0.34], grey);
        s.block(Mat::PAINT, [k, 1.84, 0.05], [0.12, 0.2, 0.06], grey);
        s.block(Mat::PAINT, [k, 2.03, 0.02], [0.2, 0.2, 0.2], 0x2f3236);
        s.face(cube, [k, 2.03, 0.225], [0.19, 0.19]);
        s.phone_at(k, color);
    }
}
/// The bright plan of the streets around with a yellow strip (39340, 39349).
fn town_map(s: &Spot) {
    let key = print(s.b, "Line 9 town map", 512., 640., 1.1, |p| {
        rect(p, "#eaf1f3", 0., 0., 512., 640.);
        for i in 0..42 {
            let (col, row) = (f64::from(i % 6), f64::from(i / 6));
            let color = ["#d6e2e6", "#cfe0cd", "#dcd9e8", "#e6dfcf"][(i * 5 / 3) as usize % 4];
            rect(p, color, 10. + col * 70., 12. + row * 76., 48. + f64::from(i % 3) * 6., 56.);
        }
        rect(p, "#fbfcfc", 0., 226., 420., 18.);
        rect(p, "#fbfcfc", 196., 0., 18., 540.);
        rect(p, "#bfa24a", 0., 306., 420., 7.);
        rect(p, "#d2392d", 188., 296., 34., 26.);
        rect(p, "#f7f8f8", 0., 544., 420., 96.);
        rect(p, "#f2c62e", 420., 0., 92., 640.);
        for i in 0..11 {
            rect(p, "#4a4432", 434., 30. + f64::from(i) * 54., 62. - f64::from(i % 3) * 10., 10.);
        }
    });
    s.block(Mat::PAINT, [0., 1.2, 0.], [1.06, 2.4, 0.1], 0x33353a);
    s.face(key, [0., 1.42, 0.104], [0.94, 1.175]);
    s.block(Mat::PAINT, [0., 2.2, 0.1], [0.12, 0.12, 0.004], 0xe9ebec);
    s.block(Mat::PAINT, [0., 2.2, 0.104], [0.03, 0.08, 0.002], 0x33353a);
}
/// The yellow box on wheels with salt against ice (39340, 39351).
pub(super) fn salt_bin(s: &Spot) {
    let name = print(s.b, "Line 9 salt bin", 256., 96., 0.92, |p| {
        rect(p, "#efa31b", 0., 0., 256., 96.);
        write(p, "제 설 함", 128., 50., 56., 230., "#3a2c14", 700);
    });
    let yellow = 0xefa31b;
    for (h, wide, deep) in [(0.24, 0.84, 0.42), (0.42, 0.92, 0.48), (0.58, 1., 0.54)] {
        s.block(Mat::PAINT, [0., h, 0.3 - deep / 2.], [wide, 0.2, deep], yellow);
    }
    s.block(Mat::PAINT, [0., 0.71, 0.02], [1.08, 0.07, 0.6], 0xf4ad2c);
    s.block(Mat::PAINT, [0., 0.785, 0.08], [0.96, 0.08, 0.46], 0xf4ad2c);
    s.face(name, [0., 0.565, 0.576], [0.4, 0.15]);
    for u in [-0.36, 0.36] {
        s.block(Mat::RUBBER, [u, 0.07, 0.42], [0.05, 0.14, 0.12], 0x24282b);
    }
}
/// A booth for passport pictures: a blue head, a dark pane, a curtain (39349).
pub(super) fn photo_booth(s: &Spot) {
    let head = print(s.b, "Line 9 photograph booth", 768., 160., 1.05, |p| {
        rect(p, "#1f4f8f", 0., 0., 768., 160.);
        rect(p, "#7fc4dc", 24., 26., 330., 108.);
        rect(p, "#e9b9c4", 414., 26., 330., 108.);
        write(p, "증명사진", 189., 82., 70., 300., "#1f2f4f", 700);
        write(p, "즉석 사진", 579., 82., 70., 300., "#5a2434", 700);
    });
    s.block(Mat::PAINT, [0., 0.98, 0.], [1.42, 1.9, 0.76], 0xe6e8e8);
    s.block(Mat::PAINT, [0., 2.04, 0.], [1.46, 0.3, 0.8], 0x1f4f8f);
    s.face(head, [0., 2.04, 0.806], [1.4, 0.2917]);
    s.block(Mat::PAINT, [-0.38, 1.34, 0.76], [0.56, 0.92, 0.01], 0x234f86);
    s.block(Mat::RUBBER, [-0.38, 1.36, 0.77], [0.46, 0.8, 0.006], 0x191c20);
    s.block(Mat::PAINT, [-0.38, 0.62, 0.76], [0.4, 0.26, 0.006], 0x5fa8c8);
    s.block(Mat::PAINT, [0.32, 1., 0.76], [0.62, 1.76, 0.008], 0xefe6cf);
    for k in 0..5 {
        s.block(Mat::RUBBER, [0.4 + f64::from(k) * 0.055, 1.12, 0.768], [0.035, 1.46, 0.02], 0x35332f);
    }
    s.block(Mat::PAINT, [0.14, 1.42, 0.768], [0.2, 0.44, 0.004], 0x3f86a8);
}
/// The white case with the machine for the heart, a red plate over it (23712, 39356).
fn heart_case(s: &Spot) {
    let plate = print(s.b, "Line 9 heart plate", 192., 128., 1., |p| {
        rect(p, "#c4242b", 0., 0., 192., 128.);
        write(p, "심장충격기", 96., 40., 34., 180., "#fff", 700);
        write(p, "AED", 96., 90., 48., 170., "#fff", 700);
    });
    s.block(Mat::PAINT, [0., 1.36, 0.], [0.42, 0.42, 0.2], 0xeceded);
    s.block(Mat::PAINT, [0., 1.34, 0.2], [0.26, 0.27, 0.006], 0x2a2624);
    s.block(Mat::PAINT, [0., 1.33, 0.206], [0.18, 0.18, 0.006], 0xe58a1f);
    s.block(Mat::RED, [0.12, 1.59, 0.08], [0.07, 0.05, 0.07], 0xffffff);
    s.face(plate, [0., 1.78, 0.012], [0.24, 0.16]);
}
/// Steel doors of the hydrant (39357).
fn hydrant(s: &Spot) {
    let name = print(s.b, "Line 9 hydrant", 128., 320., 0.9, |p| {
        rect(p, "#b9bdbf", 0., 0., 128., 320.);
        for (i, letter) in ["소", "화", "전"].into_iter().enumerate() {
            write(p, letter, 64., 60. + i as f64 * 100., 80., 110., "#b3262c", 700);
        }
    });
    s.block(Mat::STEEL, [0., 0.86, 0.], [0.94, 1.5, 0.04], 0xb9bdbf);
    s.block(Mat::RUBBER, [0., 1.24, 0.04], [0.9, 0.012, 0.002], 0x55595c);
    s.face(name, [0.26, 0.76, 0.044], [0.22, 0.55]);
    s.block(Mat::RED, [-0.26, 1.42, 0.04], [0.12, 0.12, 0.04], 0xffffff);
    s.block(Mat::LAMP, [0.02, 1.46, 0.04], [0.07, 0.05, 0.03], 0xd8352c);
    s.block(Mat::RUBBER, [-0.38, 0.8, 0.04], [0.03, 0.16, 0.02], 0x3b3d3d);
}
/// The corner house of dark brick with pale joints, a screen and a rack of
/// leaflets before it (23711). Its corners are square here.
fn brick_house(s: &Spot) {
    const WIDE: f64 = 2.2;
    const HIGH: f64 = 2.5;
    const DEEP: f64 = 0.7;
    let brick = |name: &str, wide: f64| {
        print(s.b, name, wide * 400., HIGH * 400., 0.92, |p| {
            rect(p, "#b9b5ae", 0., 0., wide * 400., HIGH * 400.);
            for row in 0..36 {
                let y = f64::from(row) * 28.;
                let shift = if row % 2 == 0 { 0. } else { 45. };
                for i in 0..12 {
                    let color = ["#57504c", "#625a55", "#4d4744", "#6a625c"][((row * 7 + i * 5) % 4) as usize];
                    rect(p, color, f64::from(i) * 90. - shift, y, 83., 21.);
                }
            }
        })
    };
    let (front, flank) = (brick("Line 9 brick front", WIDE), brick("Line 9 brick side", DEEP));
    s.block(Mat::PAINT, [0., HIGH / 2., 0.], [WIDE, HIGH, DEEP], 0x5d5652);
    s.face(front, [0., HIGH / 2., DEEP + 0.004], [WIDE, HIGH]);
    for k in [-1., 1.] {
        let [d, x] = s.place(k * (WIDE / 2. + 0.004), DEEP / 2.);
        let ahead = (if s.face == Right { -k } else { k }) * s.b.layout_sign(d);
        s.b.face(flank, d, x, s.y + HIGH / 2., DEEP, HIGH, if ahead > 0. { PI } else { 0. }, WHITE, 0.);
    }
    let name = print(s.b, "Line 9 local gallery", 768., 160., 1.08, |p| {
        rect(p, "#2f2a22", 0., 0., 768., 160.);
        write(p, "우리 동네 홍보관", 384., 84., 88., 720., "#f1eee6", 700);
    });
    s.block(Mat::PAINT, [0., 2.16, DEEP], [1.5, 0.33, 0.05], 0x2f2a22);
    s.face(name, [0., 2.16, DEEP + 0.054], [1.46, 0.304]);
    s.block(Mat::RUBBER, [-0.3, 1.42, DEEP], [1.1, 0.78, 0.05], 0x15171a);
    s.block(Mat::LIGHT, [-0.3, 1.44, DEEP + 0.05], [0.5, 0.32, 0.004], 0x8fa6bf);
    for (h, out) in [(0.46, 0.3), (0.84, 0.2)] {
        s.block(Mat::PAINT, [0.7, h, DEEP], [0.6, 0.05, out], 0x5b5e61);
        for i in 0..4 {
            let color = [0x9aa63f, 0xe4e2da, 0xc9a24a, 0xb9c7d2][i as usize];
            s.block(Mat::PAINT, [0.5 + f64::from(i) * 0.135, h + 0.13, DEEP + out - 0.08], [0.11, 0.2, 0.02], color);
        }
    }
    for k in [0.42, 0.98] {
        s.block(Mat::PAINT, [k, 0.55, DEEP], [0.03, 1.1, 0.16], 0x5b5e61);
    }
}
impl Spot<'_> {
    /// A telephone before the board of `phones`.
    fn phone_at(&self, u: f64, color: u32) {
        self.block(Mat::PAINT, [u, 1.36, 0.1], [0.28, 0.44, 0.12], color);
        self.block(Mat::RUBBER, [u - 0.08, 1.38, 0.22], [0.06, 0.26, 0.05], 0x22262a);
        self.block(Mat::STEEL, [u + 0.05, 1.42, 0.22], [0.12, 0.14, 0.01], 0xc3c8ca);
    }
}
