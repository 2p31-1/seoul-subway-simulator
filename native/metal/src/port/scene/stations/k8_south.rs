//! What sets the stations of Line 8 from Gangdong-gu Office to Jangji apart:
//! escape ladders and lit toilet signs on the platform walls, benches of two
//! planks, dark boards, and what stands along the walls of the hall at
//! Seokchon. The walls of k1n_survey.rs say where there is room. Colours and
//! kinds of things are read off the photographs named at each piece. Where a
//! piece stands and how large it is are estimates. The words and pictures are
//! our own.
use super::hall_fittings::print;
use super::k1n_survey::Face::*;
use super::k1n_survey::{Room, Spot};
use super::line2_halls::{Side, Upper};
use crate::canvas::{Pen, css};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::geometry::*;

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code == "K8"
}

/// The first section hangs white boards. Seokchon (32312, 44597, 44599, 44600,
/// 44606) and Garak Market (41514) have dark ones by now.
pub fn dark_boards(id: &str) -> bool {
    !WEB_LOOK && matches!(id, "815" | "817")
}

/// Two broad planks on short grey feet, without a back: Jamsil (27549),
/// Seokchon (5923, 35187, 39165), Songpa (4209, 25583) and Garak Market (7523).
/// `at` is the place along the track, the place across it and the floor.
pub fn bench(b: &Batch, id: &str, [d, x, f]: [f64; 3]) -> bool {
    if !ours(b) {
        return false;
    }
    let wood = match id {
        "814" | "815" => 0x8a4a2c,
        "816" => 0x88553c,
        "817" => 0x84492f,
        _ => return false,
    };
    for o in [-0.118, 0.118] {
        b.box_(Mat::PAINT, d, x + o, f + 0.41, 0.225, 0.07, 1.86, wood);
    }
    for o in [-0.62, 0.62] {
        b.box_(Mat::STEEL, d + o, x, f + 0.355, 0.42, 0.04, 0.12, 0x8d9092);
        b.box_(Mat::STEEL, d + o, x, f + 0.17, 0.3, 0.34, 0.1, 0x8d9092);
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 1.3, 3., 0., 0xffffff, -HALF);
    true
}

/// On the wall behind every platform. Which name boards have the lit sign, and
/// under which one the ladder lies, are estimates.
pub fn platform(b: &Batch, id: &str, side: &Side) {
    if !ours(b) || !matches!(id, "812" | "813" | "814" | "817" | "823" | "824") {
        return;
    }
    let &Side { x, sign, floor, ceiling, centre, boards, .. } = side;
    let spot = |at: f64| Spot { b, y: floor, face: if sign > 0. { Left } else { Right }, at, line: x };
    if id != "813" {
        // Clear of the strip, and at transfer stations of the plate above it.
        let h = if matches!(id, "812" | "823" | "824") { 2.25 } else { 2.47 };
        for &at in boards.iter().filter(|&&at| quiet(side, at)) {
            if h + 0.16 < ceiling {
                toilet_sign(&spot(at), h, (centre > at) == (sign * b.layout_sign(at) > 0.));
            }
        }
    }
    if matches!(id, "812" | "813" | "814")
        && let Some(at) = ladder_place(side)
    {
        ladder(&spot(at));
    }
}
/// Boards without the lamps and the hydrant of wall_safety.rs.
fn quiet(side: &Side, at: f64) -> bool {
    let first = js::min_of(side.boards.iter().copied());
    at != side.centre && js::round((at - first) / 14.1) % 2. != 0.
}
/// The place nearest to a quiet board and then to the stairs with nothing at
/// the foot of the wall: no bench, locker, cooler, chart, telephone or poster.
fn ladder_place(side: &Side) -> Option<f64> {
    const HALF_LONG: f64 = 1.36;
    let &Side { a, z, centre, half, boards, .. } = side;
    let first = centre - js::floor((half - 3.) / 4.7) * 4.7;
    let taken = |d: f64| {
        let o = d - centre;
        // Two benches stand together at each of these places.
        let bench = [-37.6, -18.8, 18.8, 37.6].iter().any(|at| o > at - 1.1 - HALF_LONG && o < at + 3.6 + HALF_LONG);
        let locker = [-25.85, 30.55].iter().any(|at| js::abs(o - at) < 4. + HALF_LONG);
        let lamps = boards.iter().any(|&at| !quiet(side, at) && js::abs(d - at) < 3.7 + HALF_LONG);
        // Bays between the boards that station.rs fills.
        let near = js::round((d - first) / 4.7);
        let full = [near - 1., near, near + 1.].iter().any(|&i| {
            let filled = i % 6. == 5. || i % 6. == 3. || i % 6. == 0.;
            filled && js::abs(d - first - i * 4.7) < 1.8 + HALF_LONG
        });
        js::abs(o) < 20. + HALF_LONG || bench || locker || lamps || full
    };
    let away = |d: f64| js::min_of(boards.iter().filter(|&&at| quiet(side, at)).map(|at| js::abs(d - at)));
    let mut best: Option<(f64, f64)> = None;
    for d in js::upto(a + HALF_LONG + 0.4, z - HALF_LONG - 0.4, 0.1) {
        if taken(d) {
            continue;
        }
        let cost = away(d) + js::abs(d - centre) * 0.01;
        if best.is_none_or(|(_, least)| cost < least) {
            best = Some((d, cost));
        }
    }
    best.map(|(d, _)| d)
}
/// Aluminium steps that lead down to the track in an emergency. They lie on
/// their side at the foot of the wall below a sheet that shows their use:
/// Gangdong-gu Office (2450, 2476), Mongchontoseong (2449, 5947), Jamsil (2473).
fn ladder(s: &Spot) {
    let (bright, dull) = (0xc4c8c9, 0x9fa4a6);
    for h in [0.1, 0.5] {
        s.block(Mat::STEEL, [0., h, 0.04], [2.5, 0.06, 0.2], bright);
    }
    for i in 0..9 {
        s.block(Mat::STEEL, [f64::from(i) * 0.29 - 1.16, 0.3, 0.05], [0.09, 0.36, 0.17], if i % 2 == 0 { dull } else { bright });
    }
    // The foot of the steps, folded up across the middle.
    s.block(Mat::STEEL, [0.1, 0.32, 0.24], [0.07, 0.62, 0.05], bright);
    s.block(Mat::RUBBER, [0.1, 0.03, 0.22], [0.1, 0.05, 0.09], 0x2a2d2f);
    let sheet = print(s.b, "Line 8 escape steps", 384., 288., 1., |p| {
        rect(p, "#f1f0ec", 0., 0., 384., 288.);
        rect(p, "#d9622a", 24., 16., 336., 42.);
        write(p, "비상 사다리 사용 방법", 192., 38., 25., 316., "#fff", 700);
        rect(p, "#8f9496", 28., 72., 328., 152.);
        rect(p, "#5d6264", 28., 172., 328., 52.);
        p.set_stroke_style(css("#eceeee"));
        p.set_line_width(7.);
        for o in [0., 46.] {
            p.begin_path();
            p.move_to(120. + o, 92.);
            p.line_to(214. + o, 206.);
            p.stroke();
        }
        p.set_line_width(5.);
        for k in 0..5 {
            let k = f64::from(k);
            p.begin_path();
            p.move_to(132. + k * 19., 106. + k * 23.);
            p.line_to(178. + k * 19., 106. + k * 23.);
            p.stroke();
        }
        write(p, "승강장 끝에 걸고 한 사람씩 내려가세요", 192., 252., 18., 340., "#3a3d40", 500);
    });
    s.block(Mat::PAINT, [-1.02, 1.32, 0.], [0.62, 0.47, 0.012], 0xb9bcbc);
    s.face(sheet, [-1.02, 1.32, 0.015], [0.6, 0.45]);
}
/// A small lit box above the strip with the way to the toilets: Gangdong-gu
/// Office (5922, 5949, 27296), Jamsil (2436, 2473, 2935, 3887) and Garak Market
/// (5506, 5508, 5509), Namhansanseong (7460) and Dandaeogeori (5679, 5683,
/// 33563). The arrow points to the stairs.
fn toilet_sign(s: &Spot, h: f64, right: bool) {
    let key = print(s.b, if right { "Line 8 toilets right" } else { "Line 8 toilets left" }, 320., 144., 1.1, |p| {
        rect(p, "#25272b", 0., 0., 320., 144.);
        rect(p, "#f6f6f2", 6., 6., 308., 132.);
        let k = if right { 1. } else { -1. };
        let at = |u: f64| 160. + k * u;
        figure(p, at(-104.), false);
        figure(p, at(-38.), true);
        p.set_stroke_style(css("#25272b"));
        p.set_line_width(11.);
        p.begin_path();
        p.move_to(at(34.), 72.);
        p.line_to(at(112.), 72.);
        p.move_to(at(80.), 40.);
        p.line_to(at(114.), 72.);
        p.line_to(at(80.), 104.);
        p.stroke();
    });
    // Beside the blades of the name board, on the side of the stairs.
    let u = if right { 1.45 } else { -1.45 };
    s.block(Mat::PAINT, [u, h, 0.], [0.6, 0.28, 0.12], 0x2b2d31);
    s.face(key, [u, h, 0.124], [0.57, 0.257]);
}
fn figure(p: &Pen, x: f64, skirt: bool) {
    let color = if skirt { "#c23348" } else { "#2f5fa8" };
    p.set_fill_style(css(color));
    p.begin_path();
    p.arc(x, 34., 11., 0., PI * 2.);
    p.fill();
    let (top, foot) = if skirt { (9., 24.) } else { (18., 14.) };
    p.begin_path();
    p.move_to(x - top, 49.);
    p.line_to(x + top, 49.);
    p.line_to(x + foot, 94.);
    p.line_to(x - foot, 94.);
    p.fill();
    rect(p, color, x - 11., 92., 8., 30.);
    rect(p, color, x + 3., 92., 8., 30.);
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || id != "815" || upper.hall.windows.is_some() {
        return;
    }
    let mut room = Room::new(b, upper);
    // The round desk beside the gates, and the way down with its guide panels.
    room.reserve(Right, [-2., 2.3]);
    for face in [Left, Right] {
        room.reserve(face, [-30., -7.6]);
    }
    // 39158.
    if let Some(s) = room.slot(Left, -1.65, 0.8) {
        s.cabinet(0x34459a, "#1f7a55", "보증금 환급");
    }
    // 39160, 39163, 44600.
    if let Some(s) = room.slot(Right, 3.4, 1.7) {
        notice_board(&s);
    }
    room.vending(Left, 14.5, &[0x1f3fa0]);
    // 39156.
    if let Some(s) = room.slot(End, -0.4, 2.1) {
        phone_shelf(&s);
    }
    // 39159.
    if let Some(s) = room.slot(End, 1.2, 0.56) {
        chair_charger(&s);
    }
}
/// Green felt in a dark frame below a blue head.
fn notice_board(s: &Spot) {
    let head = print(s.b, "Line 8 notice board", 768., 128., 1.02, |p| {
        rect(p, "#2a3f9a", 0., 0., 768., 128.);
        write(p, "역 게시판", 384., 66., 64., 600., "#fff", 700);
    });
    s.block(Mat::PAINT, [0., 1.42, 0.], [1.62, 1.24, 0.05], 0x2b2f33);
    s.block(Mat::BASE, [0., 1.42, 0.05], [1.54, 1.16, 0.004], 0x1d6b42);
    s.block(Mat::PAINT, [0., 2.17, 0.], [1.64, 0.28, 0.07], 0x2a3f9a);
    s.face(head, [0., 2.17, 0.074], [1.6, 0.267]);
    for (u, h, wide, high, color) in [(0.32, 1.5, 0.42, 0.6, 0x2c3350), (-0.42, 1.6, 0.3, 0.42, 0xe9e7df)] {
        s.block(Mat::BASE, [u, h, 0.054], [wide, high, 0.004], color);
    }
}
/// Two public telephones over a steel shelf, and a white locker with a dark case.
fn phone_shelf(s: &Spot) {
    s.block(Mat::STEEL, [-0.42, 0.76, 0.], [1.2, 0.04, 0.42], 0xb9bdbf);
    s.block(Mat::STEEL, [-0.42, 0.2, 0.04], [1.12, 0.03, 0.34], 0xa9adaf);
    for u in [-0.98, 0.14] {
        s.block(Mat::STEEL, [u, 0.37, 0.36], [0.04, 0.74, 0.04], 0xa9adaf);
    }
    for u in [-0.72, -0.14] {
        s.phone(u, 0xaeb3b5);
    }
    s.block(Mat::PAINT, [0.63, 0.95, 0.], [0.78, 1.9, 0.54], 0x25282e);
    for (u, h, high) in [(0.45, 0.5, 0.78), (0.81, 0.32, 0.42), (0.81, 0.74, 0.34), (0.45, 1.36, 0.8)] {
        s.block(Mat::PAINT, [u, h, 0.54], [0.33, high, 0.008], 0xe9e8e4);
    }
    s.block(Mat::RUBBER, [0.81, 1.42, 0.54], [0.3, 0.24, 0.01], 0x1b1f22);
    s.block(Mat::LIGHT, [0.81, 1.42, 0.55], [0.25, 0.18, 0.004], 0xcfdde2);
}
/// The yellow charger for electric wheelchairs.
fn chair_charger(s: &Spot) {
    let yellow = 0xe9a41c;
    s.block(Mat::PAINT, [0., 0.05, 0.02], [0.52, 0.08, 0.46], yellow);
    s.block(Mat::PAINT, [0., 0.52, 0.06], [0.44, 0.88, 0.36], yellow);
    s.block(Mat::PAINT, [0., 1.2, 0.04], [0.42, 0.42, 0.04], yellow);
    s.block(Mat::RUBBER, [0., 0.84, 0.42], [0.26, 0.12, 0.008], 0x25282a);
    let mark = print(s.b, "Line 8 wheelchair charger", 192., 192., 1., |p| {
        rect(p, "#e9a41c", 0., 0., 192., 192.);
        write(p, "전동휠체어", 96., 66., 32., 176., "#2b2a26", 700);
        write(p, "급속충전기", 96., 114., 32., 176., "#2b2a26", 700);
    });
    s.face(mark, [0., 0.48, 0.424], [0.34, 0.34]);
}
