//! More of what photographs of Line 4 show, between Suyu and Dongdaemun, with
//! two roofs, a wall of tiles and a parapet from further north. The kit for the
//! walls of the halls is that of k1n_survey.rs, some pieces come from
//! k4_survey.rs. Colours and kinds of things are read off the photographs named
//! at each piece. Places and sizes are estimates. Words, pictures and patterns
//! are our own.
use super::exit_form::{Site, TINTED};
use super::hall_fittings::print;
use super::k1n_survey::{Face, Room as Walls, Spot};
use super::k4_survey::{board, glazed, grey_lockers, photo_booth};
use super::line2_halls::Upper;
use crate::canvas::hex;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::exit_shape::panes;
use crate::scene::geometry::*;
use crate::scene::platform_finish::{Wall, finish_materials};
use crate::scene::subway_entrances::Entrance;

/// A level sheet on thin posts, with openings in it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Sheet {
    metal: u32,
    post: u32,
    /// Width of the metal along the edges and between the openings.
    edge: f64,
    bar: f64,
    bays: u32,
    /// Tall panes between the posts.
    panes: bool,
    /// A lit number stands on the front edge instead of a board below it.
    amber: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Roof {
    Sheet(Sheet),
    /// Exit 7 of Suyu.
    Frame,
}
/// 1414, 25892, 30057 (exit 3) and 26110, 28353 (exit 8).
const PALE: Sheet = Sheet { metal: 0xc3c4be, post: 0xb9bbb7, edge: 0.34, bar: 0.14, bays: 5, panes: true, amber: false };
/// 18984 (exit 1), 25890 (exit 2), 21660.
const DARK: Sheet = Sheet { metal: 0x45464a, post: 0x37383c, edge: 0.6, bar: 0.5, bays: 4, panes: false, amber: false };
/// 1119, 21330, 21341.
const TAN: Sheet = Sheet { metal: 0xa79c84, post: 0xa9aaa6, edge: 0.78, bar: 0.1, bays: 9, panes: true, amber: true };

fn roof_of(station: &str, exit: &str) -> Option<Roof> {
    Some(match (station, exit) {
        ("수유", "3" | "8") => Roof::Sheet(PALE),
        ("수유", "1" | "2") => Roof::Sheet(DARK),
        ("쌍문", "4") => Roof::Sheet(TAN),
        ("수유", "7") => Roof::Frame,
        _ => return None,
    })
}
/// Whether the exit brings a roof from here, see `own_hood` in line2_mouths.rs.
pub fn own(e: &Entrance) -> bool {
    !WEB_LOOK && roof_of(e.station, e.exit).is_some()
}
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    match roof_of(e.station, e.exit) {
        Some(Roof::Sheet(look)) => sheet(b, e, s, look),
        Some(Roof::Frame) => frame(b, e, s),
        None => {}
    }
}

fn sheet(b: &Batch, e: &Entrance, s: &Site, look: Sheet) {
    let Sheet { metal, post, edge, bar, .. } = look;
    let (point, block) = (s.point, s.block);
    let (front, back) = (-e.length / 2., e.length / 2.);
    let half = e.width / 2.;
    let line = half - 0.13;
    let (low, thick) = (2.86, 0.24);
    let v0 = front - js::max(0., js::min(0.95, e.apron[2] - 0.3));
    let v1 = back + js::max(0., js::min(0.2, e.apron[3] - 0.1));
    // It keeps clear of whatever stands close beside the exit.
    let out = |room: f64| half + js::max(0., js::min(0.32, room - 0.05));
    let (u0, u1) = (-out(e.apron[0]), out(e.apron[1]));
    let h = low + thick / 2.;
    let mid = (u0 + u1) / 2.;
    for u in [u0 + edge / 2., u1 - edge / 2.] {
        block(Mat::PAINT, u, h, (v0 + v1) / 2., edge, thick, v1 - v0, metal);
    }
    let wide = u1 - u0 - 2. * edge;
    let (from, to) = (v0 + edge, v1 - edge);
    for v in [v0 + edge / 2., v1 - edge / 2.] {
        block(Mat::PAINT, mid, h, v, wide, thick, edge, metal);
    }
    let pitch = (to - from) / f64::from(look.bays);
    for i in 1..look.bays {
        block(Mat::PAINT, mid, h, from + pitch * f64::from(i), wide, thick - 0.06, bar, metal);
    }
    let (l, r, up) = (u0 + edge, u1 - edge, low + thick - 0.05);
    super::k7_survey::both(b, TINTED, [point(l, up, from), point(l, up, to), point(r, up, to), point(r, up, from)], 0xd3dcda);
    for side in [-1., 1.] {
        for v in [front + 0.3, 0.1, back - 0.25] {
            block(Mat::PAINT, side * line, (1.03 + low) / 2., v, 0.17, low - 1.03, 0.17, post);
        }
        if look.panes {
            panes(b, s, side * line, front + 0.3, back, &|_| low, post);
        }
    }
    if !look.amber {
        return board(b, e, s, [low - 0.28, front + 1.7], e.width - 0.7);
    }
    // Round lamps in the metal on both sides (1119).
    for u in [u0 + edge * 0.6, u1 - edge * 0.6] {
        for i in 0..4 {
            block(Mat::LAMP, u, low - 0.008, front + 0.5 + f64::from(i) * 1.7, 0.2, 0.014, 0.2, 0xfff3d8);
        }
    }
    let key = print(b, &format!("Seoul exit {}", e.node), 512., 152., 0.95, |p| {
        rect(p, "#2c2b2a", 0., 0., 512., 152.);
        p.set_stroke_style(hex(0xe9a62c));
        p.set_line_width(8.);
        p.begin_path();
        p.arc(84., 76., 50., 0., PI * 2.);
        p.stroke();
        write(p, e.exit, 84., 79., 74., 80., "#e9a62c", 700);
        write(p, "출입구", 320., 60., 78., 300., "#e9a62c", 700);
        write(p, "Entrance", 320., 124., 34., 300., "#e9a62c", 600);
    });
    let at = low + thick + 0.1;
    block(Mat::PAINT, 0., at, v0 + 0.03, 1.1, 0.34, 0.1, 0x2c2b2a);
    block(key, 0., at, v0 - 0.024, 1.04, 0.309, 0.008, 0xffffff);
}

/// A square frame of dark metal before a box of green glass (2009). Newer than
/// the roof with rounded corners of 28352.
fn frame(b: &Batch, e: &Entrance, s: &Site) {
    const METAL: u32 = 0x35302d;
    let (point, block) = (s.point, s.block);
    let (front, back) = (-e.length / 2., e.length / 2.);
    let half = e.width / 2.;
    let edge = half - 0.13;
    let (top, deep) = (3.3, 0.6);
    let mid = front + deep / 2. - 0.04;
    for side in [-1., 1.] {
        block(Mat::PAINT, side * (half - 0.14), top / 2., mid, 0.32, top, deep, METAL);
        block(Mat::BASE, side * (half - 0.03), 0.5, (front + deep + back) / 2., 0.1, 1., back - front - deep, 0x3d3b3a);
    }
    block(Mat::PAINT, 0., top - 0.17, mid, e.width - 0.56, 0.34, deep, METAL);
    let (from, roof) = (front + deep - 0.05, top - 0.14);
    glazed(b, s, edge, [from, back - 0.05], 6, &|_| roof, METAL, 0.045);
    for side in [-1., 1.] {
        panes(b, s, side * edge, from, back, &|_| roof, METAL);
        // Green in front of the clear panes.
        let u = side * (edge + 0.04);
        super::k7_survey::both(b, TINTED, [point(u, 1.05, from), point(u, 1.05, back), point(u, roof, back), point(u, roof, from)], 0x8fbdb2);
    }
    board(b, e, s, [top - 0.55, front + deep + 0.1], e.width - 0.75);
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if WEB_LOOK || !b.course.line.code.starts_with("K4") || !matches!(id, "413" | "414" | "415" | "416" | "417" | "418" | "419" | "420" | "421") {
        return;
    }
    if upper.hall.windows.is_some() || upper.hall.doors {
        return;
    }
    let mut walls = Walls::new(b, upper);
    match id {
        "413" => {
            if let Some(s) = walls.slot(Face::Right, 2.5, 2.7) {
                tiles(b, &s);
            }
            beads(b, upper);
        }
        "414" => {
            if let Some(s) = walls.slot(Face::Left, -9., 3.6) {
                maze(b, &s);
            }
            if let Some(s) = walls.slot(Face::Right, 2.4, 2.6) {
                books(b, &s);
            }
            // 38753.
            if let Some(s) = walls.slot(Face::Left, -1.65, 0.84) {
                s.cabinet(0x1f4fa8, "#17346f", "현금 인출기");
            }
            if let Some(s) = walls.slot(Face::End, 0., 1.3) {
                for u in [-0.42, 0., 0.42] {
                    s.phone(u, 0xa9afb1);
                }
            }
        }
        "415" => {
            tubes(b, upper);
            // 38745, 38747, 38742.
            if let Some(s) = walls.slot(Face::Right, 1.7, 1.8) {
                grey_lockers(&s);
            }
            walls.vending(Face::Right, 3.6, &[0x23389a]);
            if let Some(s) = walls.slot(Face::End, 0., 0.7) {
                s.touch_plan();
            }
        }
        "416" => {
            if let Some(s) = walls.slot(Face::Right, 2.5, 3.3) {
                notices(b, &s);
            }
            // 38732.
            if let Some(s) = walls.slot(Face::Left, 12.4, 0.84) {
                s.cabinet(0x1f4fa8, "#17346f", "현금 인출기");
            }
            tiers(upper, &mut walls);
        }
        "417" => {
            if let Some(s) = walls.slot(Face::Right, 2.4, 2.6) {
                books(b, &s);
            }
            // 39653, 39646.
            if let Some(s) = walls.slot(Face::Left, 12.8, 1.6) {
                photo_booth(b, &s);
            }
            if let Some(s) = walls.slot(Face::Left, 14.6, 1.) {
                s.phone(-0.26, 0xa9afb1);
                s.phone(0.26, 0xa9afb1);
            }
        }
        "418" => {
            if let Some(s) = walls.slot(Face::Right, 2.7, 3.) {
                office(b, &s);
            }
        }
        "419" => {
            // 38712, 38717, 38713.
            if let Some(s) = walls.slot(Face::Left, 12.9, 1.8) {
                grey_lockers(&s);
            }
            if let Some(s) = walls.slot(Face::Left, 15.5, 2.6) {
                books(b, &s);
            }
            if let Some(s) = walls.slot(Face::Right, 1.6, 1.6) {
                photo_booth(b, &s);
            }
            if let Some(s) = walls.slot(Face::Right, 3.4, 1.) {
                relief(b, &s);
            }
            if let Some(s) = walls.slot(Face::End, 0., 0.7) {
                charger(b, &s);
            }
        }
        "420" => {
            // One long row (39636).
            for near in [12.9, 14.8] {
                if let Some(s) = walls.slot(Face::Left, near, 1.8) {
                    grey_lockers(&s);
                }
            }
            if let Some(s) = walls.slot(Face::Right, 2.7, 3.7) {
                gallery(b, &s);
            }
            if let Some(s) = walls.slot(Face::Left, -9., 2.4) {
                strips(&s);
            }
        }
        // 40170.
        _ => {
            if let Some(s) = walls.slot(Face::Left, 12.6, 0.7) {
                charger(b, &s);
            }
        }
    }
}

/// Ssangmun: small glazed tiles in orange, brown and cream in a wall of pale
/// sheets (38770, 32148). Which tile has which colour is our own.
fn tiles(b: &Batch, s: &Spot) {
    let key = print(b, "Ssangmun small tiles", 832., 640., 0.95, |p| {
        rect(p, "#d8d2c4", 0., 0., 832., 640.);
        let rng = random(38770.);
        for col in 0..26 {
            for row in 0..20 {
                // Broad slanting bands with ragged edges.
                let t = f64::from(col) * 0.21 + f64::from(row) * 0.34 + rng.next() * 0.55;
                let tone = match (t % 3.2) as u32 {
                    0 => ["#c9752b", "#d98a35"],
                    1 => ["#8e4d22", "#a75f2a"],
                    2 => ["#efe9da", "#e3dac6"],
                    _ => ["#d8a25c", "#efe9da"],
                };
                rect(p, tone[usize::from(rng.next() < 0.4)], f64::from(col) * 32. + 1.5, f64::from(row) * 32. + 1.5, 29., 29.);
            }
        }
    });
    s.block(Mat::PAINT, [0., 1.42, 0.], [2.66, 2.06, 0.02], 0xe7e5df);
    s.face(key, [0., 1.42, 0.026], [2.6, 2.]);
}
/// Ssangmun: beads on threads under the ceiling by the stairs (38770, 32148).
fn beads(b: &Batch, upper: &Upper) {
    let hall = upper.hall;
    let rng = random(32148.);
    let from = hall.gate - 4.2;
    for x in js::upto(hall.left + 0.4, hall.right - 0.4, 0.16) {
        for row in 0..3 {
            let d = from + f64::from(row) * 0.3 + rng.next() * 0.2;
            let drop = 0.12 + rng.next() * 0.3;
            b.box_(Mat::PAINT, d, x, upper.top - drop, 0.035, 0.035, 0.035, 0xf4f4f0);
        }
    }
}
/// Suyu: dark lines at right angles in a wall of grey brick by the gates
/// (32143, 32144). The course of the lines is our own.
fn maze(b: &Batch, s: &Spot) {
    let key = print(b, "Suyu dark lines", 1080., 360., 0.9, |p| {
        rect(p, "#b3a694", 0., 0., 1080., 360.);
        for row in 0..12 {
            rect(p, "#998d7d", 0., f64::from(row) * 30., 1080., 2.);
        }
        let rng = random(32143.);
        for i in 0..9 {
            let x = 12. + f64::from(i) * 120.;
            // Nested corners, open to a side that changes.
            for k in 0..3 {
                let (o, w) = (f64::from(k) * 34., 14.);
                let flip = rng.next() < 0.5;
                rect(p, "#2f2c2b", if flip { x + o } else { x + 96. - o }, 14. + o, w, 332. - 2. * o);
                rect(p, "#2f2c2b", x + o, if (i + k) % 2 == 0 { 14. + o } else { 332. - o }, 110. - 2. * o, w);
            }
        }
    });
    finish_materials(&b.kit);
    s.block(Mat::BASE, [0., 0.76, 0.], [3.6, 1.26, 0.02], 0xa99c8b);
    s.block(Mat::BASE, [0., 1.99, 0.], [3.6, 1.2, 0.02], 0xb3a694);
    s.face(key, [0., 1.99, 0.026], [3.6, 1.2]);
}
/// A machine that lends books: dark drawers in rows, a screen between them
/// (38758, 21444 Suyu; 39648 Gireum; 38712 Hansung University).
fn books(b: &Batch, s: &Spot) {
    let title = print(b, "Line 4 book machine", 768., 128., 1.1, |p| {
        rect(p, "#24303a", 0., 0., 768., 128.);
        write(p, "책 빌리는 곳", 384., 66., 74., 700., "#a9d84a", 700);
    });
    s.block(Mat::PAINT, [0., 0.98, 0.], [2.5, 1.96, 0.56], 0xd9dcdb);
    for col in 0..6 {
        // The screen takes the third place.
        if col == 2 {
            continue;
        }
        let u = (f64::from(col) - 2.5) * 0.41;
        s.block(Mat::RUBBER, [u, 1., 0.56], [0.36, 1.8, 0.01], 0x24272a);
        for row in 0..11 {
            s.block(Mat::PAINT, [u, 0.19 + f64::from(row) * 0.162, 0.57], [0.33, 0.135, 0.012], 0x3b3f43);
        }
    }
    s.block(Mat::PAINT, [-0.205, 1., 0.56], [0.38, 1.8, 0.02], 0x33383c);
    s.block(Mat::LIGHT, [-0.205, 1.42, 0.58], [0.28, 0.36, 0.006], 0xd5e3e6);
    s.block(Mat::STEEL, [-0.205, 1.02, 0.58], [0.3, 0.12, 0.05], 0xb4b9bb);
    s.block(Mat::PAINT, [0., 2.14, 0.1], [1.5, 0.28, 0.1], 0x24303a);
    s.face(title, [0., 2.14, 0.206], [1.44, 0.24]);
}
/// Mia: bright blue pipes run along the grey sheets (32140, 38742, 38745,
/// 38749), and higher up over the ticket machines (38744, 38747).
fn tubes(b: &Batch, upper: &Upper) {
    const BLUE: u32 = 0x4fa3bf;
    let hall = upper.hall;
    let run = |side: usize, from: f64, to: f64, heights: &[f64]| {
        let x = if side == 0 { hall.left + 0.06 } else { hall.right - 0.06 };
        let n = js::max(1., js::round((to - from) / 1.2));
        let step = (to - from) / n;
        for i in js::range(0., n) {
            let d = from + (i + 0.5) * step;
            if (upper.bare)(d, step / 2., side) {
                for &h in heights {
                    b.box_(Mat::PAINT, d, x, hall.y + h, 0.045, 0.045, step, BLUE);
                }
            }
        }
    };
    let mid = [0.62, 0.73, 0.84, 0.95];
    // Clear of the machines on the left and of the staff room on the right.
    run(0, hall.a + 0.2, hall.gate - 0.8, &mid);
    run(0, hall.gate + 6.5, hall.z - 0.2, &mid);
    run(1, hall.a + 0.2, hall.gate - 0.8, &mid);
    run(1, hall.gate + 5.4, hall.z - 5., &mid);
    run(0, hall.gate + 0.9, hall.gate + 6.5, &[2.2, 2.31, 2.42]);
}
/// Miasageori: notices in a dark recess of a white wall (38734, 38735).
pub(super) fn notices(b: &Batch, s: &Spot) {
    let key = print(b, "Miasageori notices", 1120., 400., 1.05, |p| {
        rect(p, "#d9dcdc", 0., 0., 1120., 400.);
        rect(p, "#24327c", 0., 0., 1120., 66.);
        write(p, "우리 역 게시판", 560., 35., 42., 600., "#fff", 700);
        for i in 0..4 {
            let x = 20. + f64::from(i) * 275.;
            rect(p, ["#f3f1ea", "#f1d9d6", "#dbe7f1", "#f4e8c4"][i as usize], x, 84., 255., 298.);
            rect(p, ["#4a7fb8", "#c2544c", "#3f8a78", "#d08a2e"][i as usize], x + 20., 104., 215., 90.);
            for k in 0..6 {
                rect(p, "#8d9396", x + 20., 220. + f64::from(k) * 24., 215. - f64::from((k * 3 + i) % 4) * 28., 9.);
            }
        }
    });
    s.block(Mat::PAINT, [0., 1.5, 0.], [3.24, 1.36, 0.02], 0x3a3c42);
    s.block(Mat::STEEL, [0., 1.5, 0.02], [2.76, 1.02, 0.04], 0xc3c7c8);
    s.face(key, [0., 1.5, 0.066], [2.7, 0.964]);
}
/// Miasageori: three broad steps of pale wood to sit on, before a screen of
/// upright slats (38738).
fn tiers(upper: &Upper, walls: &mut Walls) {
    const WIDE: f64 = 3.6;
    const DEEP: f64 = 0.46;
    let hall = upper.hall;
    // None where a column stands in the way.
    let blocked = |p: &[f64; 4]| p[0] + p[2] > hall.gate + 11.9 && p[1] - p[2] < hall.left + 3. * DEEP + 0.1;
    if upper.posts.iter().any(blocked) {
        return;
    }
    let Some(s) = walls.slot(Face::Left, 15.2, WIDE) else { return };
    // Nor before the way out in the end wall.
    if s.at + WIDE / 2. > hall.z - 2.2 {
        return;
    }
    for i in 0..3 {
        let (out, high) = (f64::from(i) * DEEP, 1.2 - f64::from(i) * 0.4);
        s.block(Mat::PAINT, [0., high / 2. - 0.02, out], [WIDE, high - 0.04, DEEP], 0xe9e8e4);
        s.block(Mat::PAINT, [0., high - 0.02, out], [WIDE, 0.04, DEEP + 0.02], 0xb98f63);
    }
    let n = 18;
    for i in 0..n {
        let u = (f64::from(i) + 0.5) / f64::from(n) - 0.5;
        s.block(Mat::PAINT, [u * WIDE, 1.85, 0.], [0.07, 1.26, 0.06], 0xe4ddcf);
    }
}
/// Sungshin Women's University: steel doors of the office between brick, notices
/// beside them (38728).
pub(super) fn office(b: &Batch, s: &Spot) {
    let title = print(b, "Sungshin office", 640., 128., 1.05, |p| {
        rect(p, "#e9ecec", 0., 0., 640., 128.);
        p.set_fill_style(hex(0x24428c));
        p.begin_path();
        p.arc(86., 64., 40., 0., PI * 2.);
        p.fill();
        write(p, "i", 86., 67., 60., 40., "#fff", 700);
        write(p, "고객 안내", 370., 66., 70., 420., "#24428c", 700);
    });
    for u in [-1.05, -0.29] {
        s.block(Mat::STEEL, [u, 1.06, 0.], [0.74, 2.12, 0.04], 0xb4b9bb);
        s.block(Mat::GLASS, [u, 1.46, 0.04], [0.5, 0.8, 0.008], 0xcfdadc);
    }
    for u in [-0.74, -0.6] {
        s.block(Mat::CHROME, [u, 1.05, 0.04], [0.03, 0.5, 0.05], 0xd9dcdc);
    }
    s.block(Mat::PAINT, [-0.67, 2.32, 0.], [1.5, 0.3, 0.1], 0xe9ecec);
    s.face(title, [-0.67, 2.32, 0.106], [1.44, 0.288]);
    for u in [0.46, 1.06] {
        s.block(Mat::STEEL, [u, 1.6, 0.], [0.54, 0.9, 0.04], 0xa9aeb0);
        s.block(Mat::LIGHT, [u, 1.6, 0.04], [0.46, 0.82, 0.006], 0xe3e8e6);
    }
}
/// The blue case with glass doors and things for an emergency (38713).
pub(super) fn relief(b: &Batch, s: &Spot) {
    let title = print(b, "Hansung relief case", 512., 96., 1., |p| {
        rect(p, "#2f66b0", 0., 0., 512., 96.);
        write(p, "구호용품 보관함", 256., 50., 56., 480., "#fff", 700);
    });
    s.block(Mat::PAINT, [0., 0.96, 0.], [0.96, 1.92, 0.42], 0x2f66b0);
    s.face(title, [0., 1.78, 0.426], [0.9, 0.169]);
    for u in [-0.23, 0.23] {
        for h in [0.5, 1.26] {
            s.block(Mat::RUBBER, [u, h, 0.42], [0.4, 0.68, 0.008], 0x2b3036);
            s.block(Mat::PAINT, [u, h - 0.16, 0.428], [0.32, 0.22, 0.006], 0xd9d4c4);
            s.block(Mat::PAINT, [u, h + 0.14, 0.428], [0.3, 0.12, 0.006], 0xb8352c);
            s.block(Mat::GLASS, [u, h, 0.436], [0.4, 0.68, 0.008], 0xb9cdd2);
        }
    }
}
/// The yellow case that charges wheelchairs (38716 Hansung University, 40170
/// Dongdaemun).
pub(super) fn charger(b: &Batch, s: &Spot) {
    let key = print(b, "Line 4 wheelchair charger", 256., 256., 1., |p| {
        rect(p, "#e2a21c", 0., 0., 256., 256.);
        write(p, "휠체어 충전", 128., 44., 40., 236., "#2c2b2a", 700);
        // A plain wheelchair.
        p.set_stroke_style(hex(0xffffff));
        p.set_line_width(13.);
        p.begin_path();
        p.arc(124., 176., 46., 0.6, PI * 1.35);
        p.stroke();
        p.begin_path();
        p.move_to(112., 104.);
        p.line_to(116., 160.);
        p.line_to(166., 160.);
        p.line_to(186., 212.);
        p.stroke();
    });
    s.block(Mat::PAINT, [0., 0.52, 0.], [0.56, 1.04, 0.4], 0xe2a21c);
    s.face(key, [0., 0.52, 0.406], [0.5, 0.5]);
    s.block(Mat::STEEL, [0., 0.94, 0.4], [0.34, 0.1, 0.03], 0x9a9fa1);
    s.block(Mat::PAINT, [0., 1.36, 0.1], [0.5, 0.42, 0.06], 0xe2a21c);
    s.block(Mat::RUBBER, [0., 1.36, 0.16], [0.42, 0.32, 0.006], 0x24272a);
    s.block(Mat::PAINT, [0., 1.09, 0.1], [0.08, 0.14, 0.05], 0xe2a21c);
}
/// Hyehwa: pictures in broad brown frames on a cream wall (39641, 39643).
fn gallery(b: &Batch, s: &Spot) {
    s.block(Mat::BASE, [0., 1.48, 0.], [3.7, 2.5, 0.015], 0xe9dfcf);
    for i in 0..3 {
        let key = print(b, &format!("Hyehwa picture {i}"), 320., 320., 0.95, |p| {
            rect(p, "#efe6d6", 0., 0., 320., 320.);
            let rng = random(39641. + f64::from(i));
            for side in 0..2 {
                let x = 26. + f64::from(side) * 142.;
                rect(p, ["#dfe6e4", "#f0d9b4", "#cfd9e6"][((i + side) % 3) as usize], x, 70., 126., 176.);
                for _ in 0..7 {
                    let tone = ["#b8483c", "#3f6f9e", "#d9a63a", "#5a8a5c", "#4a4550"][(rng.next() * 5.) as usize % 5];
                    p.set_fill_style(crate::canvas::css(tone));
                    p.begin_path();
                    p.arc(x + 24. + rng.next() * 78., 96. + rng.next() * 124., 7. + rng.next() * 15., 0., PI * 2.);
                    p.fill();
                }
            }
        });
        let u = (f64::from(i) - 1.) * 1.2;
        s.block(Mat::PAINT, [u, 1.55, 0.015], [1.12, 1.36, 0.03], 0x9a5a34);
        s.block(Mat::PAINT, [u, 1.55, 0.045], [1.02, 1.26, 0.004], 0xefe6d6);
        s.face(key, [u, 1.55, 0.054], [1., 1.]);
    }
}
/// Hyehwa: long strips of white, teal and brown, laid like bricks (30350,
/// 39636, 39639).
fn strips(s: &Spot) {
    const HIGH: f64 = 0.24;
    for row in 0..11 {
        let mut u = -1.2;
        let mut i = row * 5;
        while u < 1.19 {
            let long = js::min(1.2 - u, [0.5, 0.8, 0.65][i % 3]);
            let color = [0xe6e6df, 0x7fa39c, 0xe6e6df, 0x5a4038, 0xe6e6df][(i + row) % 5];
            s.block(Mat::BASE, [u + long / 2., 0.13 + (row as f64 + 0.5) * HIGH, 0.], [long - 0.008, HIGH - 0.008, 0.012], color);
            u += long;
            i += 1;
        }
    }
}

/// Buramsan: brick round the opening of the stairs with a black coping, and
/// panes in black frames on it (30974). `d` is the middle of the opening, which
/// people enter at its near end.
pub fn parapet(b: &Batch, route: &str, id: &str, [d, x, f]: [f64; 3]) -> bool {
    const HALF_WELL: f64 = 1.13;
    const HIGH: f64 = 1.02;
    const TOP: f64 = 2.15;
    const BLACK: u32 = 0x26282b;
    if WEB_LOOK || !route.starts_with("K4") || id != "409" {
        return false;
    }
    finish_materials(&b.kit);
    let (key, pitch) = (Wall::Brick.material(), Wall::Brick.pitch());
    for s in [-1., 1.] {
        let q = x + s * HALF_WELL;
        for o in [-0.08, 0.08] {
            b.sweep(key, d - 7.05, d + 7.13, &[P(q + o, f), P(q + o, f + HIGH)], 0xb59a86, pitch, 3.2);
        }
        b.box_(Mat::BASE, d - 7.055, q, f + HIGH / 2., 0.16, HIGH, 0.01, 0xb59a86);
        b.box_(Mat::BASE, d + 0.04, q, f + HIGH + 0.03, 0.22, 0.06, 14.26, BLACK);
        b.box_(Mat::GLASS, d + 0.04, q, f + (HIGH + TOP) / 2., 0.014, TOP - HIGH - 0.12, 14.1, 0xb9ccd2);
        b.box_(Mat::PAINT, d + 0.04, q, f + TOP, 0.08, 0.08, 14.18, BLACK);
        for i in js::range(0., 11.) {
            b.box_(Mat::PAINT, d - 7. + i * 1.408, q, f + (HIGH + TOP) / 2., 0.07, TOP - HIGH, 0.06, BLACK);
        }
    }
    let end = d + 7.05;
    b.box_(Mat::BASE, end, x, f + HIGH / 2., 2. * HALF_WELL - 0.16, HIGH, 0.16, 0xb59a86);
    b.box_(Mat::BASE, end, x, f + HIGH + 0.03, 2. * HALF_WELL - 0.22, 0.06, 0.22, BLACK);
    b.box_(Mat::GLASS, end, x, f + (HIGH + TOP) / 2., 2. * HALF_WELL - 0.1, TOP - HIGH - 0.12, 0.014, 0xb9ccd2);
    b.box_(Mat::PAINT, end, x, f + TOP, 2. * HALF_WELL, 0.08, 0.08, BLACK);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roofs_belong_to_exits_of_the_file() {
        for (station, exit) in [("수유", "1"), ("수유", "2"), ("수유", "3"), ("수유", "7"), ("수유", "8"), ("쌍문", "4")] {
            assert!(roof_of(station, exit).is_some());
            assert!(crate::scene::subway_entrances::entrances().any(|e| e.station == station && e.exit == exit));
        }
        assert_eq!(roof_of("수유", "6"), None);
    }
}
