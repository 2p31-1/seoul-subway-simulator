//! What stands in the ticket halls of Line 9 from Seokchon Gobun to VHS Medical
//! Center, and the glass boxes with a slatted roof over the escalators of
//! Seokchon, Dunchon Oryun and VHS Medical Center. The walls of k1n_survey.rs
//! say where there is room. Colours and kinds of things are read off the
//! photographs named at each piece. Where a piece stands and how large it is
//! are estimates. The words and pictures are our own.
use super::exit_form::{Site, TINTED};
use super::hall_fittings::print;
use super::k1n_survey::Face::*;
use super::k1n_survey::{Room, Spot};
use super::k9_east::{pale_lockers, shop};
use super::k9_survey::{ours, stand};
use super::line2_halls::Upper;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::geometry::Batch;
use crate::scene::subway_entrances::Entrance;

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || upper.hall.windows.is_some() {
        return;
    }
    let build = match id {
        "932" => seokchon_gobun,
        "933" => return seokchon(b, upper),
        "934" => songpanaru,
        "935" => hanseong_baekje,
        "936" => return dark_feet(b, upper),
        "937" => dunchon_oryun,
        "938" => vhs_medical_center,
        _ => return,
    };
    // The columns of Hanseong Baekje have a pale foot of their own.
    if id != "935" {
        dark_feet(b, upper);
    }
    let mut room = Room::new(b, upper);
    // The safety office beside the gates (nine_late.rs).
    room.reserve(Right, [0.4, 4.75]);
    // Beside the way down nobody could reach them.
    for face in [Left, Right] {
        room.reserve(face, [-60., -7.2]);
    }
    // Beds along the end wall (nine_ceiling.rs).
    if matches!(id, "934" | "937") {
        let far = upper.hall.z - upper.hall.gate;
        room.reserve(Left, [far - 2.2, far]);
    }
    build(&mut room);
}
/// A ring of dark stone in the floor round each column (32320, 39170, 39171;
/// 44590, 44592; 30180, 39144, 39145; 32621; 30176, 39127, 46958; 39121, 39122).
fn dark_feet(b: &Batch, upper: &Upper) {
    for &[d, x, r, _] in upper.posts {
        b.pole(Mat::BASE, d, x, upper.hall.y + 0.004, r + 0.36, 0.012, 0x4f5053);
    }
}
fn seokchon_gobun(room: &mut Room) {
    // 39169.
    stand(room, Left, 12., 1.1, pale_lockers);
    // 35189.
    shop(room, End, 0., 2.6, "#2a7f88", "편의점", 0x9da3a6);
}
/// A floor of dark boards before the bed, with two benches
/// (44594, 44595). The stone in the middle is a work of art and left out.
fn seokchon(b: &Batch, upper: &Upper) {
    dark_feet(b, upper);
    let hall = upper.hall;
    // As far as the bed runs in nine_ceiling.rs.
    let (l, r) = (hall.left + 0.45, hall.mouths[0] - 1.9);
    if r - l < 2. {
        return;
    }
    const DEEP: f64 = 2.6;
    let (y, front) = (hall.y, hall.z - 1.35 - DEEP);
    let m = (l + r) / 2.;
    b.box_(Mat::BASE, front + DEEP / 2., m, y + 0.012, r - l, 0.024, DEEP, 0x5f3527);
    for i in js::range(1., 19.) {
        b.box_(Mat::BASE, front + DEEP * i / 19., m, y + 0.0245, r - l, 0.003, 0.01, 0x351d16);
    }
    for x in [l + 0.9, r - 0.9] {
        let d = front + DEEP * 0.55;
        b.box_(Mat::BASE, d, x, y + 0.46, 1.2, 0.07, 0.46, 0x6b3f2c);
        for i in [-1., 1.] {
            for j in [-1., 1.] {
                b.box_(Mat::PAINT, d + i * 0.16, x + j * 0.42, y + 0.225, 0.05, 0.4, 0.05, 0x242526);
            }
        }
    }
}
fn songpanaru(room: &mut Room) {
    // 39145, 39146.
    stand(room, Left, 12., 0.9, papers);
    // 39148, 39150.
    stand(room, Left, 13.6, 1.1, pale_lockers);
    // 35184.
    shop(room, End, 0., 2.6, "#2a7f88", "편의점", 0x9da3a6);
}
fn hanseong_baekje(room: &mut Room) {
    // 39137.
    stand(room, Left, 12., 1.1, pale_lockers);
    // Glass in dark brown frames (35183).
    shop(room, End, 0., 2.6, "#2a7f88", "편의점", 0x3a2a22);
}
fn dunchon_oryun(room: &mut Room) {
    // 39128.
    stand(room, Left, 12., 1.1, pale_lockers);
    // 39127.
    stand(room, Left, 13.8, 1.3, fountain);
    // 35181.
    shop(room, End, 0., 2.6, "#2a7f88", "편의점", 0x9da3a6);
}
fn vhs_medical_center(room: &mut Room) {
    // 39118.
    stand(room, Left, 12., 1.1, pale_lockers);
    // 35179.
    shop(room, End, 0., 2.6, "#2a7f88", "편의점", 0x9da3a6);
}
/// The machine that prints certificates: a white case, a red front with a tall
/// screen between two lit strips (39145, 39146).
fn papers(s: &Spot) {
    let key = print(s.b, "Line 9 certificate machine", 336., 768., 1.05, |p| {
        rect(p, "#8f1f2c", 0., 0., 336., 768.);
        for x in [6., 320.] {
            rect(p, "#f7f4f2", x, 20., 10., 728.);
        }
        write(p, "무인민원발급기", 168., 36., 38., 280., "#fff", 700);
        rect(p, "#1d2023", 40., 66., 256., 330.);
        rect(p, "#dfeaf2", 50., 76., 236., 310.);
        rect(p, "#3568a8", 50., 76., 236., 44.);
        for i in 0..6 {
            let (col, row) = (f64::from(i % 2), f64::from(i / 2));
            rect(p, "#8fb4d6", 64. + col * 108., 138. + row * 80., 98., 64.);
        }
        rect(p, "#1d2023", 40., 414., 110., 70.);
        rect(p, "#d8b13c", 170., 414., 126., 26.);
        rect(p, "#1d2023", 170., 452., 126., 32.);
        rect(p, "#1d2023", 70., 600., 196., 90.);
        rect(p, "#e9edf0", 82., 612., 172., 14.);
    });
    s.block(Mat::PAINT, [0., 0.96, 0.], [0.82, 1.92, 0.62], 0xe9eaea);
    s.block(Mat::PAINT, [0., 0.96, 0.62], [0.86, 1.92, 0.05], 0x8f1f2c);
    s.face(key, [0., 0.98, 0.676], [0.82, 1.86]);
    s.block(Mat::PAINT, [0., 0.76, 0.67], [0.74, 0.04, 0.2], 0x8f1f2c);
    s.block(Mat::RUBBER, [0., 0.784, 0.7], [0.4, 0.008, 0.13], 0x1d2023);
}
/// Two steel basins for drinking, one lower than the other (39127).
fn fountain(s: &Spot) {
    for (u, h) in [(-0.3, 0.8), (0.3, 0.98)] {
        s.block(Mat::STEEL, [u, h - 0.03, 0.], [0.12, 0.16, 0.24], 0xb4b9bb);
        let [d, x] = s.place(u, 0.24);
        s.b.pole(Mat::STEEL, d, x, s.y + h, 0.19, 0.09, 0xc3c8ca);
        s.b.pole(Mat::STEEL, d, x, s.y + h + 0.046, 0.15, 0.004, 0x7d8386);
        s.block(Mat::STEEL, [u, h + 0.09, 0.1], [0.03, 0.09, 0.03], 0xd3d7d8);
    }
    s.block(Mat::PAINT, [0., 1.6, 0.], [0.3, 0.26, 0.01], 0x2f6fb5);
}

/// The boxes of glass over escalators.
struct Case {
    /// How far the roof runs out over the pavement.
    nose: f64,
    slat: u32,
    /// The number hangs under the roof, else a train indicator.
    number: bool,
}
fn case(e: &Entrance) -> Option<Case> {
    Some(match (e.station, e.exit) {
        // 44619, 44624.
        ("석촌", "3" | "6") => Case { nose: 0., slat: 0x5d5a56, number: false },
        // 4634 and 32294, 19280, 27232.
        ("중앙보훈병원", "1" | "2" | "3") => Case { nose: 1.9, slat: 0x8a7c68, number: true },
        // 30175 and 46956 show exit 1, 19169 the glass over exit 2.
        ("둔촌오륜", "1" | "2") => Case { nose: 1.9, slat: 0x6f6a62, number: true },
        _ => return None,
    })
}
/// Whether the exit brings a roof from here, see `own_hood` in line2_mouths.rs.
pub fn own(e: &Entrance) -> bool {
    !WEB_LOOK && case(e).is_some()
}
/// Panes stand higher than the roof on three sides. The roof is a thin slab
/// with narrow slats below, on slim posts with yellow and black bands.
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    const UNDER: f64 = 2.72;
    const HIGH: f64 = 3.3;
    const PANE: u32 = 0xc3dfd6;
    const EDGE: u32 = 0x8fb8aa;
    const POST: u32 = 0xc3c5c3;
    let Some(Case { nose, slat, number }) = case(e) else { return };
    let (point, block) = (s.point, s.block);
    let (front, back) = (-e.length / 2., e.length / 2.);
    let side = e.width / 2. - 0.07;
    let v0 = front - js::max(0., js::min(nose, e.apron[2] - 0.4));
    let v1 = back - 0.12;
    let half = side - 0.06;
    let (v, long) = ((v0 + v1) / 2., v1 - v0);
    block(Mat::PAINT, 0., UNDER + 0.13, v, half * 2., 0.16, long, 0xb4b5b2);
    let n = js::round(long / 0.2);
    for i in js::range(0., n) {
        block(Mat::BASE, 0., UNDER + 0.03, v0 + long * (i + 0.5) / n, half * 2., 0.05, 0.12, slat);
    }
    // Panes along both sides and across the end, joined by bare edges.
    let sheet = |[u0, v0]: [f64; 2], [u1, v1]: [f64; 2]| {
        let (low, high) = (1.06, HIGH);
        super::k7_survey::both(b, TINTED, [point(u0, low, v0), point(u1, low, v1), point(u1, high, v1), point(u0, high, v0)], PANE);
        let (u, v) = ((u0 + u1) / 2., (v0 + v1) / 2.);
        let (wide, deep) = (js::max(0.03, js::abs(u1 - u0)), js::max(0.03, js::abs(v1 - v0)));
        block(Mat::PAINT, u, high, v, wide, 0.03, deep, EDGE);
        block(Mat::PAINT, u0, (low + high) / 2., v0, 0.022, high - low, 0.022, EDGE);
    };
    let from = front + 0.12;
    let rows = js::round((back - from) / 1.5);
    let at = |i: f64| from + (back - 0.06 - from) * i / rows;
    for i in js::range(0., rows) {
        for k in [-side, side] {
            sheet([k, at(i)], [k, at(i + 1.)]);
        }
    }
    for i in js::range(0., 3.) {
        sheet([-side + side * 2. * i / 3., at(rows)], [-side + side * 2. * (i + 1.) / 3., at(rows)]);
    }
    for k in [-1., 1.] {
        for v in [front + 0.55, 0.2, back - 0.5] {
            let u = k * (side - 0.14);
            block(Mat::PAINT, u, (1.05 + UNDER) / 2., v, 0.14, UNDER - 1.05, 0.14, POST);
            if v < 0. {
                for i in js::range(0., 8.) {
                    let tone = if i % 2. == 0. { 0xe6b422 } else { 0x26282a };
                    block(Mat::PAINT, u, 1.14 + i * 0.1, v, 0.15, 0.1, 0.15, tone);
                }
            }
        }
        block(Mat::LAMP, k * half * 0.6, UNDER - 0.005, 0.4, 0.07, 0.02, e.length * 0.6, 0xf3f4e6);
    }
    if !number {
        // 44619, 44624.
        block(Mat::RUBBER, 0., UNDER - 0.24, front + 0.6, 0.5, 0.4, 0.14, 0x232527);
        block(Mat::LAMP, 0., UNDER - 0.2, front + 0.526, 0.34, 0.12, 0.008, 0xd8453a);
        return;
    }
    let key = print(b, &format!("Seoul exit board {}", e.node), 320., 288., 0.92, |p| {
        rect(p, "#2b2c2e", 0., 0., 320., 288.);
        write(p, e.exit, 160., 118., 150., 200., "#f0a63a", 700);
        write(p, "출구  Exit", 160., 232., 36., 260., "#e9e6da", 600);
    });
    let v = js::min(front - 0.1, v0 + 1.);
    block(Mat::RUBBER, 0., UNDER - 0.33, v, 0.6, 0.54, 0.08, 0x2b2c2e);
    block(key, 0., UNDER - 0.33, v - 0.046, 0.58, 0.522, 0.008, 0xffffff);
    for u in [-0.22, 0.22] {
        block(Mat::STEEL, u, UNDER - 0.03, v, 0.02, 0.07, 0.02, 0x8f9497);
    }
}
