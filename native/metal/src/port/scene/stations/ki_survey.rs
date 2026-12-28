//! Seohae Line from Gimpo Airport to Sinhyeon: parts found by comparing the
//! stations with their photographs. Numbers are photographs in the ledger.
//! Places and sizes are estimates, words and pictures are our own.
use super::canopies::vendors;
use super::fit_out::{ROOF, Side};
use super::hall_fittings::print;
use super::incheon2_underground::hang_deep;
use super::k7_survey::{Face, Room};
use super::line2_halls::Upper;
use super::platform_lift::{lift_shaft, platform_lift};
use super::seohae_guide::Way;
use crate::canvas::{Pen, css};
use crate::course::Platform;
use crate::js::{self, PI};
use crate::lines::Stop;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{arrow, rect, write};
use crate::scene::geometry::{Batch, HALF, WHITE, WRAP_ANGLE, tint};
use crate::scene::sign_readings::reading;
use crate::scene::station_plaques::{INK, text};

const NAVY: &str = "#1c2550";
const LIME: &str = "#8cc63f";
const YELLOW: &str = "#f3bd12";
const DARK: &str = "#26241f";
/// The drink machines are all of this green.
const GREEN: u32 = 0x1c7a43;

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code == "Ki"
}
fn disc(p: &Pen, color: &str, x: f64, y: f64, r: f64) {
    p.set_fill_style(css(color));
    p.begin_path();
    p.arc(x, y, r, 0., PI * 2.);
    p.fill();
}
/// Two people in a lift under arrows, dark on white.
fn lift_mark(p: &Pen, x: f64, y: f64, r: f64) {
    rect(p, DARK, x - r, y - r, r * 2., r * 2.);
    rect(p, "#f4f5f3", x - r * 0.84, y - r * 0.84, r * 1.68, r * 1.68);
    rect(p, DARK, x - r * 0.03, y - r * 0.84, r * 0.06, r * 1.68);
    for k in [-1., 1.] {
        disc(p, DARK, x + k * r * 0.43, y - r * 0.38, r * 0.15);
        rect(p, DARK, x + k * r * 0.43 - r * 0.19, y - r * 0.2, r * 0.38, r * 0.72);
    }
}

/// Names of the direction boards in the order read outwards from the roundel.
/// Gimpo Airport and Bucheon Stadium set the end of the line beside it (4464,
/// 41340, 46556 and 46553; 4369, 7456 and 28, 6635, 7458, 28767). The board of
/// Sosa towards Ilsan leaves out Gimpo Airport (389, 4414, 6630).
pub fn board<'a>(stations: &'a [Platform], st: &Platform, stops: Vec<&'a Stop>) -> Vec<&'a Stop> {
    let Some(&end) = stops.last().filter(|_| !WEB_LOOK) else { return stops };
    let names: &[&str] = match (&*st.stop.code, &*end.name) {
        ("S13", "원시") => &["원시", "부천종합운동장"],
        ("S15", "원시") => &["원시", "소사"],
        ("S13" | "S15", "일산") => &["일산", "대곡"],
        ("S16", "일산") => &["부천종합운동장", "대곡", "일산"],
        // 4441, 4440, 4439, 6166, 29445.
        ("S23" | "S24" | "S25", "일산") => &["대곡", "일산"],
        // 7130, 516.
        ("S23", "원시") => &["달미", "원시"],
        ("S24", "원시") => &["선부", "원시"],
        _ => return stops,
    };
    names.iter().filter_map(|n| stations.iter().find(|s| s.stop.name == *n)).map(|s| &s.stop).collect()
}
/// Whether the board also says "타는 곳" (4464, 41340).
pub fn says_platform(st: &Platform, first: &Stop) -> bool {
    !WEB_LOOK && st.stop.code == "S13" && first.name == "원시"
}

/// Yellow exit board beside the stairs. A white panel with a lift stands on its
/// left at Gimpo Airport and Bucheon Stadium (7455, 42318, 46559, 47598); at Sosa
/// the transfer follows on blue (7168, 7171, 7174, 45788, 45802).
pub fn exit(b: &Batch, st: &Platform, way: Way) -> Option<Mat> {
    if !ours(b) || way == Way::Ahead {
        return None;
    }
    let left = way == Way::Left;
    let turn = if left { -PI / 2. } else { PI / 2. };
    match &*st.stop.code {
        "S13" | "S15" => Some(print(b, &format!("Seohae lift and exit {way:?}"), 760., 204., 0.92, |p| {
            rect(p, "#f4f5f3", 0., 0., 164., 204.);
            lift_mark(p, 82., 88., 56.);
            write(p, "Lift", 82., 176., 30., 140., DARK, 500);
            rect(p, YELLOW, 164., 0., 596., 204.);
            let (tip, mid) = if left { (246., 520.) } else { (678., 404.) };
            arrow(p, tip, 102., 58., turn, DARK);
            write(p, "나가는 곳", mid, 78., 82., 390., DARK, 700);
            write(p, "Exit  出口", mid, 156., 42., 390., DARK, 500);
        })),
        "S16" => Some(print(b, &format!("Sosa exit and transfer {way:?}"), 1066., 204., 0.92, |p| {
            rect(p, YELLOW, 0., 0., 510., 204.);
            rect(p, "#1f3f8f", 510., 0., 556., 204.);
            let at = |u: f64| if left { u } else { 510. - u };
            arrow(p, at(74.), 102., 50., turn, DARK);
            write(p, "나가는 곳", at(306.), 78., 72., 330., DARK, 700);
            write(p, "Exit  出口", at(306.), 154., 38., 330., DARK, 500);
            let at = |u: f64| if left { 510. + u } else { 1066. - u };
            arrow(p, at(70.), 102., 50., turn, "#ffffff");
            disc(p, "#ffffff", at(176.), 102., 42.);
            write(p, "1", at(176.), 104., 62., 60., "#1f3f8f", 700);
            write(p, "갈아타는 곳", at(386.), 78., 60., 310., "#ffffff", 700);
            write(p, "Transfer", at(386.), 154., 38., 310., "#ffffff", 500);
        })),
        _ => None,
    }
}
/// Width of the exit board over the platform.
pub fn exit_width(id: &str) -> f64 {
    if !WEB_LOOK && matches!(id, "S16" | "S26") { 2.3 } else { 1.64 }
}

/// Name on the white capsule. Gimpo Airport and Bucheon Stadium stack three
/// lines (5497, 5547, 41339, 46552, 47610; 2894, 5778, 5782, 6634, 6637). Sosa adds a
/// college in small letters (2859, 2898, 6631, 7164, 7169). True when drawn.
pub fn capsule(p: &Pen, stop: &Stop) -> bool {
    if WEB_LOOK {
        return false;
    }
    match &*stop.code {
        "S13" | "S15" => {
            text(p, &stop.name, 960., 92., 84., 700., INK, 600, false);
            text(p, &stop.en, 960., 159., 40., 640., INK, 500, false);
            text(p, reading(&stop.name), 960., 203., 28., 640., INK, 500, false);
        }
        "S16" => {
            text(p, "소 사", 760., 108., 98., 330., INK, 600, false);
            text(p, "(서울신대)", 760., 192., 40., 330., INK, 500, false);
            text(p, &stop.en, 1165., 104., 46., 310., INK, 500, false);
            text(p, reading(&stop.name), 1165., 160., 34., 310., INK, 500, false);
        }
        _ => return super::ki_south::capsule(p, stop),
    }
    true
}

/// Print over the platform doors.
pub struct Head {
    /// The roundel stands before the name at 1, after it at -1.
    pub turn: f64,
    /// Place of the arrow from the middle.
    pub arrow: f64,
    /// Red bar under the name of the station.
    pub bar: bool,
}
/// From Sosa to Sinhyeon the roundels follow the names, over a red bar (7162,
/// 7173, 3307, 7091, 7095, 4913, 4912, 4910). The bar is the same elsewhere (4925,
/// 5478, 7422, 4914, 7421, 6632, 6629, 4885). At the three stations of 2023 and on the
/// north side of Sosa they go before, with the arrow between both names (4925,
/// 5478, 7422, 7421, 4914, 4885, 6629).
pub fn head(line: &str, code: &str, next: Option<&Stop>) -> Head {
    let north = next.is_some_and(|s| s.name == "부천종합운동장");
    match code {
        _ if WEB_LOOK || line != "Ki" => Head { turn: 1., arrow: 354., bar: false },
        "S13" | "S14" | "S15" => Head { turn: 1., arrow: 144., bar: true },
        "S16" if north => Head { turn: 1., arrow: 144., bar: true },
        "S16" | "S17" | "S18" | "S19" | "S20" => Head { turn: -1., arrow: 354., bar: true },
        _ => Head { turn: 1., arrow: 354., bar: false },
    }
}

/// Fittings of a side platform between Gimpo Airport and Sinhyeon.
pub fn platform(side: &Side, id: &str) {
    let &Side { b, s, width, f, end, roof, bank, .. } = side;
    if !ours(b) {
        return;
    }
    let at = |t: f64| side.line.at(t);
    let x = side.x;
    let wall = x(width);
    // A green drink machine in the corner past the staff door (6638, 36136 at
    // Bucheon Stadium, 36538, 36784, 36779, 36775, 41340). Which end is an estimate.
    if matches!(id, "S13" | "S15" | "S16" | "S17" | "S18" | "S19") && end > 45.7 {
        // `vendors` sets a single machine 0.62 m before the place it is given.
        vendors(b, at(44.8) + 0.62, x(width - 0.42), f, s, &[GREEN], false);
    }
    // Glazed lift shaft against the wall (6630, 7158, 7176; 6635, 6636; 41337, 4245).
    if let Some(lift) = platform_lift("Ki", id) {
        let d = at(lift.at);
        lift_shaft(b, &lift, d, wall, s, f, ROOF);
        let key = print(b, "Seohae lift board", 640., 128., 0.95, |p| {
            rect(p, "#f4f5f3", 0., 0., 640., 128.);
            lift_mark(p, 84., 64., 48.);
            write(p, "엘리베이터", 386., 50., 62., 440., DARK, 700);
            write(p, "Elevator", 386., 101., 32., 440., DARK, 500);
        });
        // Choji has a blue one, see `ki_south`.
        if id != "S26" {
            b.face(key, d, wall + s * (lift.width + 0.1), f + 2.86, 1.5, 0.3, s * HALF, WHITE, 0.);
        }
    }
    if id == "S15" {
        // The lowest panels of the square posts are white (6632, 6633, 6635, 6636,
        // 23810, 28767). The posts are those of `Side::posts`.
        for i in js::range_to(-8., 8.) {
            let t = i * 8.4;
            if js::abs(t) <= end - 3. && js::abs(js::abs(t) - bank) >= 14.2 {
                b.box_(Mat::PAINT, at(t), x(3.95), f + 0.44, 0.932, 0.62, 0.932, tint(0xdad8d3, 2.5));
            }
        }
        // Over the foot of the stairs (42318, 42319, 44350, 44351, 44352).
        let key = print(b, "Bucheon Stadium stairs board", 1024., 208., 0.92, |p| {
            rect(p, YELLOW, 0., 0., 470., 208.);
            rect(p, "#2b3037", 470., 0., 554., 208.);
            arrow(p, 66., 104., 54., 0., DARK);
            write(p, "나가는 곳", 292., 80., 72., 320., DARK, 700);
            write(p, "Exit  出口", 292., 156., 38., 320., DARK, 500);
            write(p, "갈아타는 곳", 660., 80., 60., 300., "#ffffff", 700);
            write(p, "Transfer", 660., 156., 36., 300., "#ffffff", 500);
            disc(p, "#747f00", 868., 104., 44.);
            write(p, "7", 868., 107., 62., 60., "#ffffff", 700);
            arrow(p, 966., 104., 54., 0., "#ffffff");
        });
        // Any further over the stairs, and somebody on the way down meets them with the head.
        for t in [-38.6, -12.4, 12.4, 38.6] {
            hang_deep(b, at(t), side.x, roof, [width - 0.92, 1.7, f + 2.75, 0.345], [key; 2], 0x2b2a26, 0.15);
        }
    }
}

/// The hanging board of Wonjong names two stations one above the other and has a
/// white strip for the lift below (4451, 18830, 402, 36792). The strip leaves out
/// the way to turn back.
pub fn wonjong_board(b: &Batch, st: &Platform, stops: &[&Stop], right: bool) -> Option<Mat> {
    let (&next, &last) = (stops.first()?, stops.last()?);
    if !ours(b) {
        return None;
    }
    Some(print(b, &format!("Wonjong board {} {} {right}", st.stop.code, last.code), 1280., 349., 0.92, |p| {
        let from = |u: f64| if right { 1280. - u } else { u };
        rect(p, NAVY, 0., 0., 1280., 349.);
        rect(p, "#f1f3f4", 0., 240., 1280., 109.);
        arrow(p, from(104.), 120., 66., if right { PI / 2. } else { -PI / 2. }, "#ffffff");
        disc(p, LIME, from(264.), 120., 68.);
        write(p, "서해선", from(264.), 114., 40., 124., "#ffffff", 700);
        write(p, "Seohae Line", from(264.), 148., 16., 108., "#ffffff", 500);
        for (stop, y) in [(last, 40.), (next, 146.)] {
            write(p, &stop.name, from(560.), y, 56., 400., "#ffffff", 700);
            write(p, &stop.en, from(560.), y + 46., 27., 400., "#ffffff", 500);
            if next.code == last.code {
                break;
            }
        }
        write(p, "타는 곳", from(1010.), 88., 92., 420., "#ffffff", 700);
        write(p, "Platforms  站台  のりば", from(1010.), 178., 42., 440., "#ffffff", 500);
        lift_mark(p, 540., 294., 40.);
        write(p, "엘리베이터", 720., 280., 46., 260., DARK, 700);
        write(p, "Elevator", 720., 322., 24., 260., DARK, 500);
    }))
}
/// Drink machine beside the map stand of Wonjong (36792, 18830).
pub fn wonjong_machine(b: &Batch, d: f64, x: f64, f: f64) {
    if ours(b) {
        vendors(b, d + 0.62, x, f, 1., &[GREEN], false);
    }
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || !matches!(id, "S14" | "S15" | "S16" | "S19" | "S20") {
        return;
    }
    if id != "S15" {
        tracks(b, id, upper);
    }
    if upper.hall.windows.is_some() {
        return;
    }
    let mut room = Room::new(b, upper);
    if id == "S20" {
        return sand_box(b, &mut room);
    }
    notice_frame(b, &mut room);
}
/// Yellow sand box by the stairs of the way out (36766).
pub(super) fn sand_box(b: &Batch, room: &mut Room) {
    let Some(s) = room.slot(Face::Right, 12.5, 1.3) else { return };
    let key = print(b, "Seohae sand box", 256., 96., 1., |p| {
        rect(p, "#e8a417", 0., 0., 256., 96.);
        write(p, "모 래 함", 128., 50., 56., 230., DARK, 700);
    });
    s.block(Mat::PAINT, [0., 0.4, 0.06], [1.04, 0.68, 0.62], 0xe8a417);
    s.block(Mat::PAINT, [0., 0.78, 0.02], [1.18, 0.08, 0.7], 0xefae22);
    s.block(Mat::PAINT, [0., 0.87, 0.14], [1.12, 0.1, 0.46], 0xefae22);
    s.face(key, [0., 0.56, 0.686], [0.56, 0.21]);
}
/// Dark notice frame with sheets side by side (36793; 53856, 44364; 45792; 53912).
pub(super) fn notice_frame(b: &Batch, room: &mut Room) {
    let Some(s) = room.slot(Face::Right, 13.5, 3.) else { return };
    let key = print(b, "Seohae notice frame", 1160., 464., 0.95, |p| {
        rect(p, "#4b4e55", 0., 0., 1160., 464.);
        write(p, "알림판", 78., 38., 44., 120., "#ffffff", 700);
        write(p, "Information", 236., 41., 34., 170., "#ffffff", 500);
        let mut x = 18.;
        for (i, (wide, tone)) in [(200., "#d6a63a"), (200., "#3f6fa8"), (200., "#4d8f6d"), (200., ""), (308., "")].into_iter().enumerate() {
            rect(p, "#c9ccce", x, 76., wide - 8., 370.);
            rect(p, "#f2f4f3", x + 8., 84., wide - 24., 354.);
            // Blank notices: a coloured head and grey lines.
            if !tone.is_empty() {
                rect(p, tone, x + 14., 92., wide - 36., 46.);
                for k in 0..7 {
                    let long = (wide - 60.) * if (k + i) % 3 == 0 { 0.6 } else { 0.95 };
                    rect(p, "#aeb4b7", x + 24., 162. + k as f64 * 36., long, 10.);
                }
            }
            x += wide + 4.;
        }
    });
    s.block(Mat::PAINT, [0., 1.55, 0.], [2.94, 1.2, 0.05], 0x4b4e55);
    s.face(key, [0., 1.55, 0.056], [2.9, 1.16]);
}

/// Green and white line plan on the columns outside the gates (33264; 45622, 45623,
/// 45624; 29483, 29484; 19327, 31304). Those of Wonjong are square.
pub(super) fn tracks(b: &Batch, id: &str, upper: &Upper) {
    let stations = &b.course.stations;
    let Some(here) = stations.iter().position(|s| s.stop.code == id) else { return };
    let mut ways: [Vec<&str>; 2] = [
        stations[..here].iter().rev().map(|s| &*s.stop.name).collect(),
        stations[here + 1..].iter().map(|s| &*s.stop.name).collect(),
    ];
    // Ilsan on the left whichever way the course runs.
    if ways[1].last() == Some(&"일산") {
        ways.swap(0, 1);
    }
    let name = &*stations[here].stop.name;
    let key = print(b, &format!("Seohae tracks {id}"), 512., 880., 0.95, |p| {
        rect(p, "#f3f5f4", 0., 0., 512., 880.);
        rect(p, "#58a63c", 0., 0., 512., 130.);
        write(p, "타는 곳", 210., 68., 76., 270., "#ffffff", 700);
        write(p, "Tracks", 420., 70., 38., 130., "#ffffff", 500);
        rect(p, "#58a63c", 254., 130., 4., 750.);
        for (i, way) in ways.iter().enumerate() {
            let left = i as f64 * 256.;
            if let Some(end) = way.last() {
                write(p, &format!("{end} 방면"), left + if i == 0 { 144. } else { 112. }, 176., 38., 170., DARK, 700);
                arrow(p, left + if i == 0 { 34. } else { 222. }, 176., 20., if i == 0 { -PI / 2. } else { PI / 2. }, DARK);
            }
            let line = left + 178.;
            let step = js::min(52., 600. / js::max(1., way.len() as f64));
            rect(p, "#58a63c", line - 5., 240., 10., step * way.len() as f64 + 10.);
            disc(p, "#d8343c", line, 240., 17.);
            write(p, name, left + 86., 240., 27., 140., "#d8343c", 700);
            for (k, stop) in way.iter().enumerate() {
                let y = 240. + (k as f64 + 1.) * step;
                disc(p, "#58a63c", line, y, 11.);
                disc(p, "#ffffff", line, y, 6.);
                write(p, stop, left + 86., y, 25., 140., DARK, 500);
            }
        }
    });
    let gate = upper.hall.gate;
    let far = |p: &&[f64; 4]| p[0] > gate + 2.;
    let first = upper.posts.iter().filter(far).map(|p| p[0]).fold(f64::INFINITY, f64::min);
    for &[d, x, r, _] in upper.posts.iter().filter(far).filter(|p| p[0] < first + 0.5) {
        let y = upper.hall.y + 1.68;
        if id == "S14" {
            let wide = r * 1.3;
            b.face(key, d + r * 0.8 + 0.02, x, y, wide, wide * 880. / 512., PI, WHITE, 0.);
        } else {
            // The panels of `seohae_halls` stand 2 cm off the shaft.
            let r = r + 0.034;
            b.wrap(key, d, x, y, r, r * WRAP_ANGLE * 880. / 512., PI, WHITE);
        }
    }
}
