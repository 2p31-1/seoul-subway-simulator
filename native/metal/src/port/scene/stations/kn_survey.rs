//! What sets the stations of the Shinbundang Line from Sinsa to Pangyo apart
//! beside shinbundang.rs and shinbundang_sites.rs: ticket machines and other
//! fittings of the halls, benches, notices and small things on the platforms,
//! and the metal portals over two exits of Nonhyeon. Colours and kinds of
//! things are read off the photographs named at each piece. Where a piece
//! stands and how large it is are estimates. The words and pictures are our own.
use super::exit_form::Site;
use super::hall_fittings::print;
use super::k1n_survey::Face::*;
use super::k1n_survey::{Room, Spot};
use super::k7_survey::both;
use super::k9_survey::{photo_booth, stand};
use super::line2_halls::Upper;
use super::pipe_gate::red_frame;
use crate::canvas::{Pen, css};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::exit_shape::{panes, prism};
use crate::scene::geometry::*;
use crate::scene::subway_entrances::Entrance;

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code == "Kg"
}

// ---- Ticket halls ----

/// Dark ticket machines in a row from `from` along the left wall, with a plan
/// for the fingers after the last (40804, 54083, 40779, 54081, 36293). Whether
/// this line has machines of its own.
pub fn tickets(b: &Batch, id: &str, [left, y, from]: [f64; 3], count: f64, fits: impl Fn(f64, f64) -> bool) -> bool {
    const PITCH: f64 = 0.84;
    if !ours(b) {
        return false;
    }
    let front = print(b, "Shinbundang tickets", 336., 760., 0.9, |p| {
        rect(p, "#565a5e", 0., 0., 336., 760.);
        rect(p, "#141618", 0., 0., 336., 92.);
        rect(p, "#c4262e", 18., 32., 26., 26.);
        write(p, "승차권 발매 · 교통카드 충전", 186., 46., 26., 270., "#fff", 700);
        rect(p, "#1b1d20", 34., 118., 268., 210.);
        rect(p, "#e88a2c", 48., 132., 240., 182.);
        for i in 0..6 {
            rect(p, "#f8e6cc", 60. + f64::from(i % 3) * 74., 168. + f64::from(i / 3) * 68., 64., 54.);
        }
        rect(p, "#c4262e", 40., 360., 104., 58.);
        rect(p, "#202326", 58., 382., 68., 14.);
        rect(p, "#e4bc2c", 192., 360., 104., 58.);
        rect(p, "#202326", 210., 382., 68., 14.);
        rect(p, "#202326", 84., 470., 168., 74.);
        rect(p, "#3f4347", 0., 600., 336., 4.);
    });
    let wall = |d: f64, h: f64, out: f64, [high, long, deep]: [f64; 3], key: Mat, color: u32| {
        b.box_(key, d, left + out + deep / 2., y + h, deep, high, long, color);
    };
    let mut row: Option<[f64; 2]> = None;
    for i in js::range(0., count) {
        let d = from + (i + 0.5) * PITCH;
        if !fits(d, PITCH / 2.) {
            continue;
        }
        wall(d, 0.95, 0., [1.9, PITCH - 0.02, 0.6], Mat::PAINT, 0x565a5e);
        b.face(front, d, left + 0.606, y + 0.96, PITCH - 0.04, 1.84, HALF, WHITE, 0.);
        row = Some([row.map_or(d - PITCH / 2., |r| r[0]), d + PITCH / 2.]);
    }
    let Some([u, v]) = row else { return true };
    // The pale ledge in front of the row.
    wall((u + v) / 2., 0.86, 0.606, [0.05, v - u, 0.16], Mat::PAINT, 0xdcdcd7);
    if id == "D11" {
        // A blue board over them (36293).
        let head = print(b, "Shinbundang tickets head", 1024., 128., 1., |p| {
            rect(p, "#2456a6", 0., 0., 1024., 128.);
            write(p, "승차권자동발매기", 512., 66., 78., 900., "#fff", 700);
        });
        wall((u + v) / 2., 2.12, 0., [0.36, v - u, 0.5], Mat::PAINT, 0x2456a6);
        b.face(head, (u + v) / 2., left + 0.506, y + 2.12, 2.4, 0.3, HALF, WHITE, 0.);
    }
    let d = v + 0.36;
    if fits(d, 0.36) {
        let s = Spot { b, y, face: Left, at: d, line: left };
        s.block(Mat::PAINT, [0., 0.44, 0.1], [0.5, 0.88, 0.3], 0xdcdcd7);
        let sheet = |half: f64, near: f64, far: f64, up: f64, color: u32| {
            let at = |u: f64, out: f64| s.point(u, 1.14 - out * 0.45 + up, out);
            both(b, Mat::PAINT, [at(-half, far), at(half, far), at(half, near), at(-half, near)], color);
        };
        sheet(0.32, 0.03, 0.58, 0., 0x9ea2a4);
        sheet(0.27, 0.07, 0.54, 0.006, 0xc3c6c7);
        for (half, out) in [(0.2, 0.16), (0.13, 0.28), (0.2, 0.42)] {
            sheet(half, out, out + 0.014, 0.011, 0x55595c);
        }
    }
    true
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || upper.hall.windows.is_some() || !matches!(id, "D04" | "D05" | "D06" | "D09" | "D10" | "D11") {
        return;
    }
    let mut room = Room::new(b, upper);
    // The plan beside the ticket machines, see `tickets`.
    room.reserve(Left, [5.8, 6.8]);
    // The panels at the stairs, and the wall beside the way down.
    for face in [Left, Right] {
        room.reserve(face, [-60., -6.4]);
    }
    if id == "D10" {
        // The trees of shinbundang_sites.rs.
        room.reserve(Left, [12., 17.4]);
    }
    if matches!(id, "D05" | "D09" | "D10" | "D11") {
        // 31675 and 37723, 40807, 40785, 36301.
        stand(&mut room, Left, -1.65, 0.82, adjuster);
    }
    if matches!(id, "D09" | "D10" | "D11") {
        // 40803, 40778, 25944.
        stand(&mut room, Right, 2.6, OFFICE, office);
    }
    if matches!(id, "D04" | "D05" | "D06" | "D11") {
        // 24105 and 31970, 31674 and 31675, 31963, 31075.
        stand(&mut room, Right, -1.4, 0.7, banner);
    }
    match id {
        "D09" => {
            // 54082, 40806.
            stand(&mut room, Left, 13.4, LOCKERS, |s| parcels(s.b, s.at, [s.line, 1., s.y], LOCKERS));
            stand(&mut room, Left, 15.3, 0.84, |s| s.cabinet(0xe9ecec, "#1f8f8a", "현금 인출기"));
        }
        "D10" => {
            // Side by side in 40784. The booth is in 40783.
            if let Some(s) = room.slot(End, -1.2, LOCKERS) {
                end_parcels(&s);
            }
            stand(&mut room, End, 0.7, 0.84, |s| s.cabinet(0x2f5fa8, "#24509a", "현금 인출기"));
            // The end wall is too short for all three.
            stand(&mut room, Left, 1.6, 1.5, photo_booth);
            // In a corner in 40777.
            stand(&mut room, Right, 14., 1.3, super::kn_suji::flood_box);
        }
        "D11" => {
            // The lockers stand in a bay of the wall. 36292, 36291, 36299.
            stand(&mut room, Left, 17., 0.84, |s| s.cabinet(0xe9ecec, "#2c3034", "현금 인출기"));
            stand(&mut room, End, 1.4, 0.84, |s| s.cabinet(0xdfe3e4, "#24509a", "무인 민원 발급기"));
            stand(&mut room, End, -0.6, 1.5, photo_booth);
        }
        _ => {}
    }
}

/// The machine that settles fares: black plate, steel case, orange screen and
/// a bowed grey foot.
pub(super) fn adjuster(s: &Spot) {
    let key = print(s.b, "Shinbundang fare adjuster", 336., 480., 1., |p| {
        rect(p, "#b4b9bb", 0., 0., 336., 480.);
        rect(p, "#141618", 0., 0., 336., 72.);
        write(p, "교통카드 정산기", 168., 38., 36., 300., "#fff", 700);
        rect(p, "#1b1d20", 40., 104., 256., 190.);
        rect(p, "#e88a2c", 54., 118., 228., 162.);
        rect(p, "#f8e6cc", 76., 160., 184., 70.);
        rect(p, "#202326", 52., 340., 100., 66.);
        rect(p, "#e4bc2c", 192., 340., 92., 40.);
    });
    s.block(Mat::STEEL, [0., 1.32, 0.], [0.76, 1.1, 0.46], 0xb4b9bb);
    s.face(key, [0., 1.32, 0.466], [0.74, 1.06]);
    // The foot swells out in the middle.
    for (h, high, deep) in [(0.06, 0.12, 0.4), (0.22, 0.2, 0.47), (0.44, 0.24, 0.51), (0.665, 0.21, 0.48)] {
        s.block(Mat::PAINT, [0., h, 0.], [0.7, high, deep], 0x85898c);
    }
}

const OFFICE: f64 = 3.6;
/// The office of the staff: green glass in steel frames with a double door.
fn office(s: &Spot) {
    let head = print(s.b, "Shinbundang information", 1024., 128., 1.05, |p| {
        rect(p, "#24272a", 0., 0., 1024., 128.);
        write(p, "고객안내센터", 330., 66., 78., 480., "#fff", 700);
        write(p, "INFORMATION", 800., 68., 44., 360., "#d9dcdc", 500);
    });
    let (steel, tall) = (0xb4b9bb, 2.16);
    // A dim room behind the panes.
    s.block(Mat::PAINT, [0., tall / 2., 0.], [OFFICE, tall, 0.02], 0x6f9184);
    s.block(Mat::GLASS, [0., tall / 2., 0.1], [OFFICE - 0.06, tall, 0.012], 0xa9d2c0);
    s.block(Mat::STEEL, [0., 2.34, 0.], [OFFICE, 0.36, 0.16], steel);
    s.face(head, [0., 2.34, 0.166], [2.4, 0.3]);
    s.block(Mat::STEEL, [0., 0.05, 0.08], [OFFICE, 0.1, 0.06], steel);
    for u in [-1.77, -0.87, 0.03, 1.77] {
        s.block(Mat::STEEL, [u, tall / 2., 0.08], [0.06, tall, 0.07], steel);
    }
    // The window has a ledge to speak across, the doors have long handles.
    s.block(Mat::STEEL, [0.9, 1.02, 0.08], [1.7, 0.05, 0.24], steel);
    for u in [-0.97, -0.77] {
        s.block(Mat::STEEL, [u, 1.1, 0.13], [0.025, 0.7, 0.04], 0xd3d7d8);
    }
}

/// The notice on two feet beside the gates between the lines.
fn banner(s: &Spot) {
    let key = print(s.b, "Shinbundang gate banner", 300., 780., 1., |p| {
        rect(p, "#f4f5f4", 0., 0., 300., 780.);
        rect(p, "#b5202c", 0., 0., 300., 190.);
        write(p, "신분당선", 150., 66., 58., 270., "#fff", 700);
        write(p, "환승 게이트", 150., 138., 46., 270., "#fff", 700);
        write(p, "교통카드를 한 번 더", 150., 270., 30., 270., "#26292c", 700);
        write(p, "대어 주세요", 150., 316., 30., 270., "#26292c", 700);
        rect(p, "#dfe3e5", 50., 380., 200., 220.);
        rect(p, "#54585c", 96., 420., 108., 150.);
        rect(p, "#e4bc2c", 110., 436., 80., 44.);
        rect(p, "#b5202c", 0., 740., 300., 40.);
    });
    s.block(Mat::PAINT, [0., 0.93, 0.32], [0.62, 1.6, 0.02], 0xe6e8e7);
    s.face(key, [0., 0.93, 0.346], [0.6, 1.56]);
    for k in [-0.22, 0.22] {
        s.block(Mat::STEEL, [k, 0.03, 0.14], [0.04, 0.06, 0.4], 0x9da3a5);
        s.block(Mat::STEEL, [k, 0.1, 0.32], [0.03, 0.12, 0.02], 0x9da3a5);
    }
}

const LOCKERS: f64 = 2.6;
/// White doors with a column for the screen (54082, 40784, 36300).
fn parcel_doors(b: &Batch) -> Mat {
    print(b, "Shinbundang lockers", 832., 608., 0.92, |p| {
        rect(p, "#e9e8e2", 0., 0., 832., 608.);
        for i in 0..7 {
            let x = 6. + f64::from(i) * 118.;
            if i == 3 {
                rect(p, "#f6f6f2", x, 8., 112., 70.);
                write(p, "무인 보관함", x + 56., 30., 20., 104., "#b5202c", 700);
                write(p, "택배 서비스", x + 56., 58., 18., 104., "#24408c", 700);
                rect(p, "#24282b", x + 18., 120., 76., 92.);
                rect(p, "#a9bfca", x + 25., 128., 62., 72.);
                rect(p, "#c9ccca", x + 14., 240., 84., 60.);
                rect(p, "#2f3336", x + 34., 262., 44., 12.);
                rect(p, "#2f3336", x + 40., 400., 32., 44.);
                continue;
            }
            for (top, high) in [(8., 108.), (120., 108.), (232., 108.), (344., 108.), (456., 144.)] {
                rect(p, "#8f908c", x, top, 112., high);
                rect(p, "#efeee9", x + 2., top + 2., 108., high - 4.);
                rect(p, "#33373a", x + 8., top + 12., 10., 20.);
            }
        }
    })
}
fn end_words(b: &Batch) -> Mat {
    print(b, "Shinbundang lockers side", 160., 608., 0.92, |p| {
        rect(p, "#e9e8e2", 0., 0., 160., 608.);
        for (i, (word, color)) in
            [("무인", "#24408c"), ("물품", "#b5202c"), ("보관", "#b5202c"), ("택배", "#b5202c"), ("서비스", "#24408c")].into_iter().enumerate()
        {
            write(p, word, 80., 90. + i as f64 * 100., 52., 140., color, 700);
        }
    })
}
/// Lockers on a wall along the hall, round `d`. `s` points from the wall into
/// the room.
fn parcels(b: &Batch, d: f64, [wall, s, y]: [f64; 3], wide: f64) {
    const DEEP: f64 = 0.62;
    b.box_(Mat::PAINT, d, wall + s * DEEP / 2., y + 0.96, DEEP, 1.92, wide, 0xe9e8e2);
    b.face(parcel_doors(b), d, wall + s * (DEEP + 0.006), y + 0.96, wide - 0.02, 1.9, s * HALF, WHITE, 0.);
    let words = end_words(b);
    b.face(words, d - wide / 2. - 0.006, wall + s * DEEP / 2., y + 0.96, 0.5, 1.88, 0., WHITE, 0.);
    b.face(words, d + wide / 2. + 0.006, wall + s * DEEP / 2., y + 0.96, 0.5, 1.88, PI, WHITE, 0.);
}
fn end_parcels(s: &Spot) {
    s.block(Mat::PAINT, [0., 0.96, 0.], [LOCKERS, 1.92, 0.62], 0xe9e8e2);
    s.face(parcel_doors(s.b), [0., 0.96, 0.626], [LOCKERS - 0.02, 1.9]);
}
/// The bay of lockers in the common halls. Whether it was drawn here.
pub fn bay_lockers(b: &Batch, d: f64, wall: [f64; 3], wide: f64) -> bool {
    if ours(b) {
        parcels(b, d, wall, wide);
    }
    ours(b)
}

// ---- Platforms ----

/// The benches of 2022: an arched pale frame with round corners round a pale
/// board (24358 and 33634, 7472, 53779 and 47030, 2238 and 53794).
pub fn bench(b: &Batch, id: &str, [d, x, f]: [f64; 3]) -> bool {
    // The stations of 2016 have them in grey: 3592 and 35524, 35523, 6791 and
    // 35522, 586 and 35521.
    let grey = matches!(id, "D14" | "D15" | "D16" | "D17");
    if !ours(b) || !grey && !matches!(id, "D04" | "D05" | "D06") {
        return false;
    }
    const HALF_LONG: f64 = 0.95;
    const HIGH: f64 = 0.44;
    const THICK: f64 = 0.06;
    const ROUND: f64 = 0.15;
    let pale = tint(if grey { 0xa9aaa8 } else { 0xd9dad6 }, 1.35);
    // The outline from one foot to the other, `k` is 0 outside and 1 inside.
    let edge = |k: f64| {
        let (long, high, r) = (HALF_LONG - k * THICK, HIGH - k * THICK, ROUND - k * THICK);
        let mut line = vec![[-long, 0.]];
        for i in js::range_to(0., 4.) {
            let t = i / 4. * HALF;
            line.push([-long + r - r * js::cos(t), high - r + r * js::sin(t)]);
        }
        for i in js::range_to(0., 4.) {
            let t = i / 4. * HALF;
            line.push([long - r + r * js::sin(t), high - r + r * js::cos(t)]);
        }
        line.push([long, 0.]);
        line
    };
    let (outer, inner) = (edge(0.), edge(1.));
    let at = |p: [f64; 2], k: f64| b.coord(d + p[0], x + k * 0.22, f + p[1]);
    let sheet = |c: [crate::geom::Vector3; 4]| {
        b.quad(Mat::PAINT, c[0], c[1], c[2], c[3], pale, 1.);
        b.quad(Mat::PAINT, c[3], c[2], c[1], c[0], pale, 1.);
    };
    for i in 0..outer.len() - 1 {
        for line in [&outer, &inner] {
            sheet([at(line[i], -1.), at(line[i + 1], -1.), at(line[i + 1], 1.), at(line[i], 1.)]);
        }
        for k in [-1., 1.] {
            sheet([at(outer[i], k), at(outer[i + 1], k), at(inner[i + 1], k), at(inner[i], k)]);
        }
    }
    b.box_(Mat::PAINT, d, x, f + HIGH + 0.012, 0.4, 0.024, (HALF_LONG - ROUND) * 2., tint(0xd3b78f, 1.2));
    b.face(Mat::SHADOW, d, x, f + 0.026, 0.9, 2.4, 0., WHITE, -HALF);
    true
}

/// Where the benches stand beside the name panels.
pub fn seats_by_names(b: &Batch, id: &str) -> bool {
    ours(b) && matches!(id, "D06" | "D14" | "D15" | "D17")
}

/// The benches of 2011 are cream wedges that stand out of the wall, beside the
/// name boards (18855, 25539, 53790, 35528, 18854, 34182, 35530). `x` is the wall and `s`
/// points from the room to it, `rel` counts from the stopping place `mid`.
pub fn wall_seat(b: &Batch, id: &str, [mid, d, x, f]: [f64; 4], s: f64) -> bool {
    if !ours(b) || !matches!(id, "D07" | "D08" | "D09" | "D10" | "D11" | "D12") {
        return false;
    }
    const LONG: f64 = 1.9;
    // Clear of the boards, which hang every 16 m from 8 m on.
    let rel = d - mid;
    let board = 8. + js::round((rel - 8.) / 16.) * 16.;
    let off = rel - board;
    // Between the boards of Yangjae Citizen's Forest stand the plum trees.
    let forest = id == "D09";
    if forest && js::abs(off) > 7. {
        return true;
    }
    let d = mid + if forest || js::abs(off) < 3.1 { board + if off < 0. { -3.1 } else { 3.1 } } else { rel };
    let cream = |k: f64| tint(0xe2dccb, 1.35 * k);
    // Out from the wall and up.
    let outline = [[0., 0.2], [0.38, 0.35], [0.42, 0.38], [0.42, 0.44], [0., 0.46]];
    let at = |k: f64, [out, h]: [f64; 2]| b.coord(d + k * LONG / 2., x - s * out, f + h);
    for (i, shade) in [0.62, 0.8, 0.94, 1.05].into_iter().enumerate() {
        let (p, q) = (outline[i], outline[i + 1]);
        let c = [at(-1., p), at(1., p), at(1., q), at(-1., q)];
        b.quad(Mat::PAINT, c[0], c[1], c[2], c[3], cream(shade), 1.);
        b.quad(Mat::PAINT, c[3], c[2], c[1], c[0], cream(shade), 1.);
    }
    for k in [-1., 1.] {
        for (p, q, r) in [(0, 1, 4), (1, 3, 4), (1, 2, 3)] {
            let c = [at(k, outline[p]), at(k, outline[q]), at(k, outline[r])];
            b.quad(Mat::PAINT, c[0], c[1], c[2], c[0], cream(0.85), 1.);
            b.quad(Mat::PAINT, c[0], c[2], c[1], c[0], cream(0.85), 1.);
        }
    }
    // The grey panel for the back.
    b.box_(Mat::PAINT, d, x - s * 0.012, f + 0.6, 0.024, 0.28, LONG, tint(0xc9c8c3, 1.4));
    b.face(Mat::SHADOW, d, x - s * 0.24, f + 0.026, 0.8, 2.2, 0., WHITE, -HALF);
    true
}

/// Notices behind glass under a red bar on the wall of a side platform
/// (53991, 38354, 53869), in the place that shinbundang_sites.rs leaves free.
/// `s` points from the wall into the room.
pub fn platform(b: &Batch, id: &str, [centre, x]: [f64; 2], s: f64, f: f64) {
    if !ours(b) || !matches!(id, "D04" | "D07" | "D11") {
        return;
    }
    let sheets = print(b, "Shinbundang notices", 1120., 420., 0.95, |p| {
        rect(p, "#b9bbb9", 0., 0., 1120., 420.);
        for (i, head) in ["첫차 · 막차 시각", "운임 안내", "안전 수칙", "알려 드립니다"].into_iter().enumerate() {
            let x = 14. + i as f64 * 277.;
            rect(p, "#f4f5f2", x, 14., 261., 392.);
            rect(p, ["#3f7fb8", "#7a93a8", "#c8553f", "#4d9a88"][i], x + 12., 28., 237., 50.);
            write(p, head, x + 130., 54., 27., 220., "#fff", 700);
            for k in 0..9 {
                let long = 226. - f64::from((k * 5 + i as i32 * 3) % 7) * 18.;
                rect(p, if k % 3 == 0 { "#8fa6b8" } else { "#aeb3b5" }, x + 18., 104. + f64::from(k) * 32., long, 11.);
            }
        }
    });
    let d = centre + 35.6;
    b.box_(Mat::PAINT, d, x + s * 0.03, f + 1.68, 0.06, 1.42, 2.9, tint(0xb9bbb9, 1.3));
    b.box_(Mat::PAINT, d, x + s * 0.045, f + 2.16, 0.07, 0.05, 2.9, tint(0xb5202c, 1.3));
    b.face(sheets, d, x + s * (0.066 + b.print_gap(d)), f + 1.54, 2.8, 1.05, s * HALF, WHITE, 0.);
    if id == "D11" {
        // Steel doors under one end of it.
        b.box_(Mat::STEEL, d + 0.8, x + s * 0.02, f + 0.58, 0.04, 0.66, 1.2, 0xb4b9bb);
        b.box_(Mat::RUBBER, d + 0.8, x + s * 0.042, f + 0.58, 0.004, 0.64, 0.012, 0x4f5457);
    }
}

/// An extinguisher at the foot of every other column of Nonhyeon (7472, 24422,
/// 29726) and the red plate of the telephone on the shaft (7472, 47030).
pub fn column(b: &Batch, id: &str, [d, x, f]: [f64; 3], r: f64, i: f64) {
    if !ours(b) || id != "D05" || i % 2. != 0. {
        return;
    }
    let u = d + r + 0.12;
    b.box_(Mat::PAINT, u, x, f + 0.03, 0.24, 0.06, 0.22, 0xa8232a);
    b.pole(Mat::PAINT, u, x, f + 0.27, 0.075, 0.42, 0xb8242b);
    b.pole(Mat::RUBBER, u, x, f + 0.52, 0.03, 0.08, 0x202326);
    b.box_(Mat::RUBBER, u, x + 0.05, f + 0.56, 0.16, 0.025, 0.03, 0x202326);
    let plate = print(b, "Shinbundang telephone", 128., 128., 1., |p| {
        rect(p, "#c4262e", 0., 0., 128., 128.);
        p.set_fill_style(css("#fff"));
        p.fill_rect(38., 28., 16., 72.);
        p.fill_rect(54., 28., 26., 20.);
        p.fill_rect(54., 80., 26., 20.);
    });
    let q = d - r - 0.14;
    b.box_(Mat::PAINT, q, x, f + 2.3, 0.02, 0.24, 0.24, 0xc4262e);
    // It stands out from the shaft and is read from both sides.
    for k in [-1., 1.] {
        b.face(plate, q, x + k * 0.012, f + 2.3, 0.23, 0.23, k * HALF, WHITE, 0.);
    }
}

/// The upright joints of the enamel sheets round the columns of Gangnam and
/// Yangjae. One runs down the face towards each end of the platform (407, 960,
/// 6124, 29925). No view shows two on one column, and none shows the sides.
pub fn seams(b: &Batch, id: &str, [d, x, f]: [f64; 3], r: f64, h: f64) {
    if !ours(b) || !matches!(id, "D07" | "D08") {
        return;
    }
    let q = r + 0.005;
    let half = 0.006 / q;
    let p = |t: f64, y: f64| b.coord(d + js::sin(t) * q, x + js::cos(t) * q, y);
    for t in [HALF, -HALF] {
        let c = [p(t - half, f + 0.14), p(t + half, f + 0.14), p(t + half, f + h), p(t - half, f + h)];
        b.quad(Mat::BASE, c[0], c[1], c[2], c[3], tint(if WEB_LOOK { 0x6c7073 } else { 0x9b9da0 }, 1.), 1.);
    }
}

fn amber(p: &Pen, wide: f64) {
    rect(p, "#e0921f", 0., 0., wide, 1000.);
    write(p, "나가는 곳", wide / 2., 520., wide * 0.2, wide * 0.86, "#26221c", 700);
    write(p, "Way Out", wide / 2., 520. + wide * 0.18, wide * 0.11, wide * 0.7, "#26221c", 500);
}
/// Words on the amber panels at the stairs of Nonhyeon and Sinnonhyeon (5585,
/// 5587, 31965). `side` is the face of the panel beside the stairs, with the
/// way it looks across, `back` that of the panel at their end, with the way it
/// looks along. Both run from `low` up by `high`.
pub fn way_out(b: &Batch, side: [f64; 3], back: [f64; 3], [low, high]: [f64; 2]) {
    if !ours(b) {
        return;
    }
    let y = low + high / 2.;
    let [d, x, k] = side;
    let k = js::sign(k);
    let wide = print(b, "Shinbundang way out wide", 340., 1000., 1., |p| amber(p, 340.));
    b.face(wide, d, x + k * 0.016, y, 0.9, high - 0.01, k * HALF, WHITE, 0.);
    let [d, x, e] = back;
    let slim = print(b, "Shinbundang way out slim", 160., 1000., 1., |p| amber(p, 160.));
    b.face(slim, d + e * 0.016, x, y, 0.42, high - 0.01, if e > 0. { PI } else { 0. }, WHITE, 0.);
}

// ---- Street exits ----

/// Exits under a roof of this file.
pub fn own(e: &Entrance) -> bool {
    !WEB_LOOK && e.station == "논현" && matches!(e.exit, "3" | "4")
}
/// The pillar stands beside the walls in front of the portal (41853, 47029).
pub fn pole_spot(e: &Entrance) -> Option<[f64; 2]> {
    own(e).then_some([e.width / 2. + 1.5, -e.length / 2. - 1.7])
}
/// Dark metal round the mouth, a plate over it that spreads to the front and
/// the sides, glass between dark posts behind it, and walls of dark granite
/// (41853, 47029).
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    const DARK: u32 = 0x46484c;
    const GRANITE: u32 = 0x66686a;
    let (w, l) = (e.width, e.length);
    let (block, half, edge) = (s.block, w / 2., w / 2. - 0.13);
    let (front, back) = (-l / 2., l / 2.);
    for side in [-1., 1.] {
        // Over the pale walls of the common exit.
        block(Mat::BASE, side * edge, 0.54, 0., 0.25, 1.08, l + 0.02, GRANITE);
        // They run on towards the street.
        block(Mat::BASE, side * (half + 0.12), 0.36, front - 0.9, 0.3, 1.2, 1.8, GRANITE);
        block(Mat::BASE, side * (half + 0.12), 0.98, front - 0.9, 0.36, 0.05, 1.86, 0x8b8d8e);
        block(Mat::PAINT, side * (half + 0.1), 1.32, front + 0.42, 0.6, 2.64, 0.84, DARK);
        block(Mat::STEEL, side * (half + 0.1), 1.5, front - 0.002, 0.6, 0.012, 0.006, 0xb9b2a0);
        panes(b, s, side * edge, front + 0.84, back, &|_| 2.52, 0x2f3134);
        red_frame(b, s, side * (edge - 0.09), front + 1.5, 2.45, 0.3);
    }
    let ring = |h: f64, out: f64, ahead: f64| {
        let (u, v, z) = (half + out, front - ahead, front + 0.86);
        [[-u, h, v], [u, h, v], [u, h, z], [-u, h, z]]
    };
    prism(b, s, Mat::PAINT, ring(2.62, 0.42, 0.05), ring(3.06, 0.9, 0.95), DARK);
    prism(b, s, Mat::PAINT, ring(3.06, 0.93, 0.98), ring(3.16, 0.93, 0.98), 0x55585c);
    block(Mat::PAINT, 0., 2.6, (front + 0.8 + back) / 2., w + 0.1, 0.16, back - front - 0.8, DARK);
    // Two rows of lamps in the metal ceiling.
    for u in [-half * 0.45, half * 0.45] {
        block(Mat::LAMP, u, 2.515, front + l * 0.45, 0.12, 0.012, l * 0.5, 0xf4f3ea);
    }
    block(Mat::GLASS, 0., 1.76, back - 0.1, w - 0.4, 1.52, 0.012, 0xa9c4c4);
    let name = print(b, &format!("Shinbundang exit {}", e.node), 960., 112., 1., |p| {
        rect(p, "#2b2a2c", 0., 0., 960., 112.);
        p.set_fill_style(css("#c4262e"));
        p.begin_path();
        p.arc(70., 56., 40., 0., PI * 2.);
        p.fill();
        write(p, "D05", 70., 58., 32., 70., "#fff", 700);
        write(p, e.station, 220., 58., 66., 180., "#fff", 700);
        write(p, e.en, 410., 58., 34., 170., "#fff", 500);
        write(p, "출구", 800., 58., 28., 60., "#f2c230", 500);
        write(p, e.exit, 890., 58., 78., 90., "#f2c230", 700);
    });
    block(Mat::RUBBER, 0., 2.41, front + 0.3, 2.82, 0.36, 0.1, 0x2b2a2c);
    block(name, 0., 2.41, front + 0.246, 2.76, 0.322, 0.006, 0xffffff);
}
/// Bent red bars on the glass of the other exits: 431 and 20844. That of
/// Pangyo stands on exit 3 (26188, 26028), exit 2 is taken to be alike.
pub fn exit(b: &Batch, e: &Entrance, s: &Site) {
    if WEB_LOOK || !matches!((e.station, e.exit), ("양재", "9" | "10") | ("판교", "2")) {
        return;
    }
    for side in [-1., 1.] {
        red_frame(b, s, side * (e.width / 2. - 0.03), -e.length / 2. + e.length * 0.35, 2.48, 0.3);
    }
}
