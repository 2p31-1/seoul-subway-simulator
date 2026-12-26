//! What stands in the ticket halls of Line 9 from Sinnonhyeon to Samjeon, the
//! columns of Samjeon with their rounded corners and the flat glass roof over
//! its exits. The walls of k1n_survey.rs say where there is room, the machines
//! that these halls share with others are in k9_survey.rs. Colours and kinds of
//! things are read off the photographs named at each piece. Where a piece
//! stands and how large it is are estimates. The words and pictures are our own.
use super::exit_form::{Site, TINTED};
use super::hall_fittings::print;
use super::k1n_survey::Face::{self, *};
use super::k1n_survey::{Room, Spot};
use super::k9_survey::{adjuster, cash, lockers, ours, phones, photo_booth, salt_bin, stand};
use super::line2_halls::Upper;
use super::hall_plants::{Kind, plant};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{arrow, rect, write};
use crate::scene::exit_shape::panes;
use crate::scene::geometry::Batch;
use crate::scene::subway_entrances::Entrance;

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || upper.hall.windows.is_some() {
        return;
    }
    let build = match id {
        "925" => sinnonhyeon,
        "926" => eonju,
        "927" => seonjeongneung,
        "928" => samseong_jungang,
        "929" => bongeunsa,
        "930" => return ways(b, upper),
        "931" => samjeon,
        _ => return,
    };
    let mut room = Room::new(b, upper);
    // The safety office beside the gates (nine_desk.rs, nine_late.rs).
    room.reserve(Right, [0.4, 4.75]);
    // Beside the way down nobody could reach them.
    for face in [Left, Right] {
        room.reserve(face, [-60., -7.2]);
    }
    match id {
        // The bed by the round light (nine_ceiling.rs) runs along this wall.
        "926" => room.reserve(Left, [9.6, 17.]),
        "931" => {
            // So does the one before the dark stone, at the end.
            let far = upper.hall.z - upper.hall.gate;
            room.reserve(Left, [far - 2.2, far]);
            // Dark stone lies round the feet of the columns (35191, 39178, 30189).
            for &[d, x, r, _] in upper.posts {
                soft_shaft(b, Mat::BASE, [d, x], upper.hall.y + 0.004, r + 0.24, 0.012, 0x4f5053);
            }
        }
        _ => {}
    }
    build(&mut room);
}
/// A shop in the wall: its board, what it sells and the frame.
pub(super) fn shop(room: &mut Room, face: Face, near: f64, wide: f64, board: &str, text: &str, frame: u32) {
    if let Some(s) = room.slot(face, near, wide) {
        s.shop(wide, board, text, frame);
    }
}
fn sinnonhyeon(room: &mut Room) {
    // 38361.
    stand(room, Left, -1.65, 0.82, adjuster);
    // Side by side in 38358.
    stand(room, Left, 12., 0.84, cash);
    stand(room, Left, 13.4, 1.7, lockers);
    // 38356, 38357.
    stand(room, Left, 17., 1.5, photo_booth);
    stand(room, End, -3., 1., phones);
    // Glasses (26832), hats beside them (38359).
    shop(room, End, 3., 2.2, "#24272b", "안경 · 모자", 0x3a3f44);
}
fn eonju(room: &mut Room) {
    // 34755, 36502.
    shop(room, End, 0., 2.6, "#2a7f88", "편의점", 0x9da3a6);
}
fn seonjeongneung(room: &mut Room) {
    // 36489.
    shop(room, Left, 12., 2., "#8a4a52", "양말 · 잡화", 0x9da3a6);
    // 36485.
    stand(room, Left, 17., 0.84, cash);
    // 36490.
    room.vending(Left, 14.6, &[0xb4b7b9]);
    // 36488.
    shop(room, End, 0., 2.4, "#24211f", "커피 · 과자", 0x2c2b2a);
    // 36491.
    stand(room, Right, -1.4, 1.2, salt_bin);
}
fn samseong_jungang(room: &mut Room) {
    // 32339, 39210.
    stand(room, Left, 14.5, PLANTER, planter);
    // 35198, 30196.
    shop(room, End, 0., 2.6, "#2a7f88", "편의점", 0x9da3a6);
    // 35198.
    stand(room, Right, -1.4, 1.2, salt_bin);
}
fn bongeunsa(room: &mut Room) {
    // 35196.
    shop(room, Left, 14.5, 2.6, "#2a7f88", "편의점", 0x9da3a6);
}
fn samjeon(room: &mut Room) {
    // 39177.
    stand(room, Left, 12., 1.1, pale_lockers);
    // 35191 and 39178, 39180.
    shop(room, End, -3., 2., "#2a7f88", "편의점", 0x9da3a6);
    shop(room, End, 3., 2., "#6a4a36", "빵", 0x8f9698);
    // 39179, 39182.
    stand(room, Right, -1.4, 1.2, salt_bin);
}

const PLANTER: f64 = 3.2;
/// Shrubs in a tray of timber on a low step of grey tiles (32339, 39210).
fn planter(s: &Spot) {
    s.block(Mat::BASE, [0., 0.14, 0.], [PLANTER, 0.28, 1.5], 0x8f9695);
    s.block(Mat::BASE, [0., 0.3, 0.], [PLANTER, 0.04, 1.52], 0x6d4636);
    // Boards on the front and at the ends, earth between them.
    let timber = 0xa9693c;
    s.block(Mat::BASE, [0., 0.54, 1.14], [2.7, 0.44, 0.06], timber);
    for k in [-1., 1.] {
        s.block(Mat::BASE, [k * 1.32, 0.54, 0.], [0.06, 0.44, 1.14], timber);
    }
    s.block(Mat::BASE, [0., 0.68, 0.], [2.58, 0.04, 1.14], 0x4a3b2f);
    for h in [0.46, 0.6] {
        s.block(Mat::BASE, [0., h, 1.2], [2.7, 0.008, 0.002], 0x6d4636);
    }
    for i in 0..8_i32 {
        let [d, x] = s.place(-1.05 + 0.3 * f64::from(i), 0.42 + 0.3 * f64::from(i % 2));
        let n = i as usize;
        let (kind, h) = [(Kind::Tree, 1.1), (Kind::Strap, 0.7), (Kind::Palm, 1.3), (Kind::Heart, 0.6)][n % 4];
        plant(s.b, kind, [d, x], s.y + 0.7, h, n);
    }
}
/// White doors between dark blue sides, a screen in the middle (39177).
pub(super) fn pale_lockers(s: &Spot) {
    let key = print(s.b, "Line 9 pale lockers", 440., 760., 1., |p| {
        rect(p, "#eef1f3", 0., 0., 440., 760.);
        rect(p, "#24407a", 0., 0., 440., 46.);
        write(p, "물품보관 · 전달함", 220., 24., 30., 400., "#fff", 700);
        for (y, high) in [(64., 96.), (172., 96.), (280., 96.)] {
            rect(p, "#c9d1d8", 10., y, 204., high);
            rect(p, "#f7f9fa", 13., y + 3., 198., high - 6.);
            rect(p, "#3565ac", 24., y + 14., 120., 14.);
            rect(p, "#c23a3a", 24., y + 72., 160., 10.);
        }
        rect(p, "#24282b", 236., 176., 130., 96.);
        rect(p, "#4a8fd0", 244., 184., 114., 80.);
        rect(p, "#24282b", 380., 188., 40., 70.);
        rect(p, "#3565ac", 236., 64., 180., 60.);
        rect(p, "#dfe6ec", 236., 300., 180., 76.);
        for y in [396., 576.] {
            for x in [10., 224.] {
                rect(p, "#b9c1c8", x, y, 206., 172.);
                rect(p, "#f3f6f8", x + 3., y + 3., 200., 166.);
                rect(p, "#c9a23a", x + 12., y + 60., 14., 44.);
            }
        }
    });
    s.block(Mat::PAINT, [0., 0.99, 0.], [1.08, 1.98, 0.52], 0x22305a);
    s.block(Mat::PAINT, [0., 0.04, 0.52], [1.08, 0.08, 0.01], 0x55595c);
    s.face(key, [0., 1.03, 0.526], [1.06, 1.88]);
}

/// Express and local trains leave from different sides at Sports Complex. The
/// columns next to the gates say so on a sheet that is bent round them, red on
/// the one hand and white on the other (26025, 43148). Which hand is an
/// estimate, but it is the same one seen from in front and from behind.
fn ways(b: &Batch, upper: &Upper) {
    let gate = upper.hall.gate;
    let near = upper.posts.iter().filter(|p| p[0] < gate).fold(f64::MIN, |m, p| js::max(m, p[0]));
    for &[d, x, r, _] in upper.posts.iter().filter(|p| js::abs(p[0] - near) < 0.1) {
        for (yaw, red_left) in [(PI, true), (0., false)] {
            way_sheet(b, [d, x], r, upper.hall.y + 1.35, yaw, red_left);
        }
    }
}
/// Six flat strips make the bend.
fn way_sheet(b: &Batch, [d, x]: [f64; 2], r: f64, y: f64, facing: f64, red_left: bool) {
    const STRIPS: i32 = 6;
    const TURN: f64 = 22. * PI / 180.;
    const PART: f64 = 170.;
    const TALL: f64 = 590.;
    let out = r + 0.014;
    let wide = 2. * out * js::sin(TURN / 2.) / js::cos(TURN / 2.) + 0.001;
    for i in 0..STRIPS {
        let i = f64::from(i);
        let side = if red_left { "left" } else { "right" };
        let key = print(b, &format!("Line 9 express {side} {i}"), PART, TALL, 1., |p| {
            p.save();
            p.translate(-i * PART, 0.);
            let half = PART * 3.;
            for (express, l) in [(true, if red_left { 0. } else { half }), (false, if red_left { half } else { 0. })] {
                let (ground, ink) = if express { ("#cf3324", "#fff") } else { ("#edefe7", "#2a2c2e") };
                let (name, en) = if express { ("급행", "Express") } else { ("일반", "All Stop") };
                rect(p, ground, l, 0., half, TALL);
                // The arrow points away from the joint in the middle.
                let way = if l == 0. { -1. } else { 1. };
                let centre = l + half / 2.;
                arrow(p, centre + way * 130., 150., 78., way * PI / 2., ink);
                write(p, name, centre + way * 90., 370., 130., 280., ink, 700);
                write(p, en, centre + way * 90., 490., 62., 280., ink, 400);
            }
            p.restore();
        });
        let yaw = facing + (i - f64::from(STRIPS - 1) / 2.) * TURN;
        b.face(key, d - js::cos(yaw) * out, x + js::sin(yaw) * out, y, wide, 0.76, yaw, 0xffffff, 0.);
    }
}

/// A square shaft with broad round corners, `r` from its middle to a side.
/// Samjeon has them (30189, 32322, 33791, 39178).
pub fn soft_shaft(b: &Batch, key: Mat, [d, x]: [f64; 2], y: f64, r: f64, h: f64, color: u32) {
    let flat = r * 0.55;
    b.box_(key, d, x, y, flat * 2., h, r * 2., color);
    b.box_(key, d, x, y, r * 2., h, flat * 2., color);
    for i in [-1., 1.] {
        for j in [-1., 1.] {
            b.pole(key, d + i * flat, x + j * flat, y, r - flat, h, color);
        }
    }
}

/// Whether the exit brings a roof from here, see `own_hood` in line2_mouths.rs.
/// 30188 and 32321 show exit 4. The others follow it.
pub fn own(e: &Entrance) -> bool {
    // So does exit 2 of Seokchon Gobun (4643).
    !WEB_LOOK && (e.station == "삼전" || e.station == "석촌고분" && e.exit == "2")
}
/// A flat roof of glass in a dark rim on posts of grey metal, with the name on
/// a dark beam between the front posts.
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    const TOP: f64 = 3.12;
    const UNDER: f64 = TOP - 0.28;
    const METAL: u32 = 0x868881;
    const RIM: u32 = 0x3b3a39;
    let (point, block) = (s.point, s.block);
    let (front, back) = (-e.length / 2., e.length / 2.);
    let line = e.width / 2. - 0.13;
    // It keeps clear of whatever stands close beside the exit.
    let v0 = front - js::max(0., js::min(0.9, e.apron[2] - 0.3));
    let v1 = back + js::max(0., js::min(0.2, e.apron[3] - 0.1));
    let out = |room: f64| e.width / 2. + js::max(0., js::min(0.3, room - 0.05));
    let (u0, u1) = (-out(e.apron[0]), out(e.apron[1]));
    let (u, v) = ((u0 + u1) / 2., (v0 + v1) / 2.);
    for at in [u0 + 0.08, u1 - 0.08] {
        block(Mat::PAINT, at, TOP - 0.12, v, 0.16, 0.24, v1 - v0, RIM);
    }
    let inner = u1 - u0 - 0.32;
    for at in [v0 + 0.08, v1 - 0.08] {
        block(Mat::PAINT, u, TOP - 0.12, at, inner, 0.24, 0.16, RIM);
    }
    // Crossed beams below the panes (32321).
    for at in [-line, 0., line] {
        block(Mat::PAINT, at, TOP - 0.18, v, 0.14, 0.18, v1 - v0 - 0.32, METAL);
    }
    let rows = js::round((v1 - v0) / 1.6);
    for i in js::range(1., rows) {
        block(Mat::PAINT, u, TOP - 0.17, v0 + (v1 - v0) * i / rows, inner, 0.14, 0.1, METAL);
    }
    let pane = |u: f64, v: f64| point(u, TOP - 0.05, v);
    let (l, r) = (u0 + 0.1, u1 - 0.1);
    super::k7_survey::both(b, TINTED, [pane(l, v0 + 0.1), pane(l, v1 - 0.1), pane(r, v1 - 0.1), pane(r, v0 + 0.1)], 0xbfd2d8);
    let post = front + 0.32;
    for side in [-1., 1.] {
        let x = side * line;
        block(Mat::PAINT, x, (0.5 + UNDER) / 2., post, 0.34, UNDER - 0.5, 0.42, METAL);
        block(Mat::BASE, x, 0.27, post, 0.44, 0.54, 0.56, 0xbdbab2);
        block(Mat::PAINT, x, UNDER / 2. + 0.5, back - 0.14, 0.2, UNDER - 1., 0.2, METAL);
        panes(b, s, x, front + 0.55, back - 0.24, &|_| UNDER, METAL);
    }
    const HIGH: f64 = 0.3;
    let long = line * 2. - 0.36;
    let key = print(b, &format!("Seoul exit board {}", e.node), 1024., js::round(1024. * HIGH / long), 0.92, |p| {
        let mid = 512. * HIGH / long;
        rect(p, "#46423f", 0., 0., 1024., mid * 2.);
        write(p, "9", 60., mid, 50., 60., "#f8f7ee", 700);
        write(p, e.station, 400., mid - 4., 66., 240., "#f8f7ee", 700);
        write(p, e.en, 640., mid, 32., 200., "#f8f7ee", 600);
        rect(p, "#f2b62a", 914., mid - 40., 80., 80.);
        write(p, e.exit, 954., mid + 2., 64., 70., "#26282b", 700);
    });
    block(Mat::PAINT, 0., 2.52, post, long, HIGH, 0.14, 0x46423f);
    block(key, 0., 2.52, post - 0.076, long - 0.02, HIGH - 0.02, 0.008, 0xffffff);
}
