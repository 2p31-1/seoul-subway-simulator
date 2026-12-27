//! Seohae Line from Siheung City Hall to Wonsi, and its own signs at Daegok and
//! Neunggok: parts found by comparing the stations with their photographs.
//! Numbers are photographs in the ledger. Places and sizes are estimates, words
//! and pictures are our own.
use super::canopies::vendors;
use super::fit_out::Side;
use super::hall_fittings::print;
use super::incheon1_guide::way as stops_ahead;
use super::k7_survey::{Face, Room};
use super::ki_survey::{self, Head, notice_frame, sand_box, tracks};
use super::line2_halls::Upper;
use super::seohae_guide::Way;
use super::seohae_maps::wall_maps;
use crate::canvas::{Align, Baseline, Font, Pen, css};
use crate::course::Platform;
use crate::js::PI;
use crate::lines::Stop;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{arrow, rect, write};
use crate::scene::geometry::{Batch, HALF, WHITE};
use crate::scene::korean_signs::station_font;
use crate::scene::sign_readings::reading;
use crate::scene::station_plaques::{INK, text};

const DARK: &str = "#26241f";
const YELLOW: &str = "#f3bd12";
const BLUE: &str = "#1f3f8f";

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code == "Ki"
}
fn disc(p: &Pen, color: &str, x: f64, y: f64, r: f64) {
    p.set_fill_style(css(color));
    p.begin_path();
    p.arc(x, y, r, 0., PI * 2.);
    p.fill();
}

/// Print over the platform doors. South of Sinhyeon the roundels follow the
/// names (4909, 7125, 7126, 27341, 3355, 4907, 4906, 4225, 6746, 6755, 4905, 4904, 7117,
/// 27369). At Daegok they stand on the side away from the arrow (7446, 7447, 7448,
/// 31389), at Neunggok before the names with the arrow between both (4927, 7418,
/// 7419, 7533).
pub fn head(line: &str, code: &str, side: f64, next: Option<&Stop>) -> Head {
    match code {
        _ if WEB_LOOK || line != "Ki" => ki_survey::head(line, code, next),
        "S11" => Head { turn: side, arrow: 354., bar: true },
        "S12" => Head { turn: 1., arrow: 144., bar: true },
        "S22" | "S23" | "S24" | "S25" | "S26" | "S27" | "S28" => Head { turn: -1., arrow: 354., bar: true },
        _ => ki_survey::head(line, code, next),
    }
}
/// Hanja and kana stand below the English name (4925, 5478, 6629, 27341, 3355, 6746).
pub fn three_rows(line: &str) -> bool {
    !WEB_LOOK && line == "Ki"
}
/// The open platforms whose doors carry the same print, with the stripe along the
/// foot: teal at Daegok, lime at Neunggok.
pub fn stripe(line: &str, code: &str) -> Option<u32> {
    match code {
        _ if WEB_LOOK || line != "Ki" => None,
        "S11" => Some(0x58bda4),
        "S12" => Some(0xa5d32f),
        _ => None,
    }
}

/// Names of two letters stand apart, with the small ones right beside them (3341,
/// 33308; 2901, 5919, 6741, 7488; 403, 33306; 7106, 7107, 7113, 27297, 33305). Seonbu
/// adds a hospital below (3315, 3349, 33307). True when drawn.
pub fn capsule(p: &Pen, stop: &Stop) -> bool {
    if WEB_LOOK || !matches!(&*stop.code, "S24" | "S25" | "S26" | "S27" | "S28") {
        return false;
    }
    let hospital = stop.code == "S25";
    let spaced: Vec<String> = stop.name.chars().map(String::from).collect();
    text(p, &spaced.join(" "), 810., if hospital { 112. } else { 132. }, 102., 270., INK, 600, false);
    if hospital {
        text(p, "(한도병원)", 810., 194., 38., 260., INK, 500, false);
    }
    p.set_fill_style(INK);
    p.set_text_align(Align::Left);
    p.set_text_baseline(Baseline::Middle);
    for (t, y, size) in [(&*stop.en, 108., 42.), (reading(&stop.name), 160., 32.)] {
        p.set_font(Font::new(station_font(false, t), 500, size));
        p.fill_text(t, 966., y, Some(350.));
    }
    true
}

/// Yellow exit board with the numbers of the exits at Siheung Neunggok (7124,
/// 7133, 7134), and the board of Choji that leads to two other lines (50323,
/// 50324, 50325, 50326).
pub fn exit(b: &Batch, st: &Platform, way: Way) -> Option<Mat> {
    if !ours(b) || way == Way::Ahead {
        return None;
    }
    let left = way == Way::Left;
    match &*st.stop.code {
        "S23" => Some(print(b, &format!("Siheung Neunggok exit {way:?}"), 760., 204., 0.92, |p| {
            rect(p, YELLOW, 0., 0., 760., 204.);
            let at = |u: f64| if left { u } else { 760. - u };
            arrow(p, at(88.), 102., 58., if left { -PI / 2. } else { PI / 2. }, DARK);
            for (i, n) in ["1", "2", "3", "4"].into_iter().enumerate() {
                let (x, y) = (at(222.) + [-39., 39.][i % 2], [58., 146.][i / 2]);
                rect(p, DARK, x - 35., y - 39., 70., 78.);
                write(p, n, x, y + 3., 64., 60., YELLOW, 700);
            }
            write(p, "나가는 곳", at(520.), 78., 84., 410., DARK, 700);
            write(p, "Way out  出口", at(520.), 156., 42., 410., DARK, 500);
        })),
        "S26" => Some(print(b, "Choji transfer and exit", 1066., 204., 0.92, |p| {
            rect(p, BLUE, 0., 0., 640., 204.);
            rect(p, YELLOW, 640., 0., 426., 204.);
            arrow(p, 62., 102., 56., 0., "#ffffff");
            disc(p, "#2f9fd8", 164., 102., 44.);
            write(p, "4", 164., 105., 62., 60., "#ffffff", 700);
            disc(p, "#f0b323", 268., 102., 44.);
            write(p, "수인", 268., 84., 32., 74., DARK, 700);
            write(p, "분당", 268., 120., 32., 74., DARK, 700);
            write(p, "갈아타는 곳", 476., 78., 60., 300., "#ffffff", 700);
            write(p, "Transfer", 476., 154., 38., 300., "#ffffff", 500);
            write(p, "나가는 곳", 804., 78., 64., 290., DARK, 700);
            write(p, "Exit  出口", 804., 154., 38., 290., DARK, 500);
            arrow(p, 1004., 102., 56., 0., DARK);
        })),
        _ => None,
    }
}

/// Fittings of a side platform between Siheung City Hall and Wonsi.
pub fn platform(side: &Side, id: &str) {
    let &Side { b, s, width, f, end, .. } = side;
    if !ours(b) {
        return;
    }
    let at = |t: f64| side.line.at(t);
    let x = side.x;
    // Drink machines (36760, 36750, 36737, 28970, 36727), at Wonsi in blue (36720).
    // The door and the bin beside them are the common ones.
    let paint = match id {
        "S22" | "S23" | "S25" | "S26" | "S27" => Some(0x1c7a43),
        "S28" => Some(0x1d3f8f),
        _ => None,
    };
    if let Some(paint) = paint.filter(|_| end > 45.7) {
        // `vendors` sets a single machine 0.62 m before the place it is given.
        vendors(b, at(44.8) + 0.62, x(width - 0.42), f, s, &[paint], false);
    }
    if id == "S26" {
        // Lit panel of three maps (956, 2270, 6742, 50319). The lift takes the place of
        // the other one.
        wall_maps(b, at(3.75), x(width), s, f);
        // Words on the yellow strips from the floor to the ceiling (6744, 6740).
        // The arrow turns to the stairs beyond the strip.
        let words = |right: bool| print(b, &format!("Choji way out strip {right}"), 144., 480., 0.95, |p| {
            rect(p, "#e0a51c", 0., 0., 144., 480.);
            arrow(p, 72., 70., 50., if right { PI / 4. } else { -PI / 4. }, DARK);
            for (i, n) in ["2", "3", "4"].into_iter().enumerate() {
                let x = 28. + i as f64 * 44.;
                rect(p, DARK, x - 19., 156., 38., 42.);
                write(p, n, x, 178., 34., 32., "#e0a51c", 700);
            }
            write(p, "나가는 곳", 72., 262., 34., 130., DARK, 700);
            write(p, "Way out", 72., 304., 24., 120., DARK, 500);
        });
        for t in [-10.94, 10.94] {
            let right = (at(t) - at(0.)) * s * b.layout_sign(at(t)) > 0.;
            b.face(words(right), at(t), x(width) + s * 0.024, f + 1.85, 0.34, 1.133, s * HALF, WHITE, 0.);
        }
        // The board of the lift is blue (50321, 50322).
        let key = print(b, "Choji lift board", 640., 128., 0.95, |p| {
            rect(p, BLUE, 0., 0., 640., 128.);
            rect(p, "#ffffff", 36., 20., 88., 88.);
            rect(p, BLUE, 42., 26., 76., 76.);
            rect(p, "#ffffff", 78., 26., 4., 76.);
            for u in [60., 100.] {
                disc(p, "#ffffff", u, 46., 7.);
                rect(p, "#ffffff", u - 8., 56., 16., 34.);
            }
            write(p, "엘리베이터", 386., 50., 62., 440., "#ffffff", 700);
            write(p, "Elevator", 386., 101., 32., 440., "#ffffff", 500);
        });
        b.face(key, at(-5.05), x(width) + s * 2., f + 2.86, 1.5, 0.3, s * HALF, WHITE, 0.);
    }
}

/// White sheets with green arrows on the floor of Choji, where people wait in four
/// lines (1255 towards Wonsi, 956 towards Ilsan). They lie between the row of studs
/// and the ribbed slabs. One on either side of a door and the sizes are estimates.
/// `s` points from the track into the platform.
pub fn queue_marks(b: &Batch, id: &str, doors: &[f64], edge: f64, s: f64, f: f64) {
    const GREEN: &str = "#5aa02c";
    if !ours(b) || id != "S26" {
        return;
    }
    let key = print(b, "Choji four lines", 440., 400., 0.95, |p| {
        rect(p, GREEN, 0., 0., 440., 400.);
        write(p, "네 줄", 220., 34., 46., 200., "#ffffff", 700);
        for x in [12., 226.] {
            rect(p, "#eef0ea", x, 66., 202., 322.);
            for y in [152., 304.] {
                arrow(p, x + 101., y, 58., 0., "#3c6b22");
            }
        }
    });
    for &d in doors {
        for o in [-1.3, 1.3] {
            b.face(key, d + o, edge + s * 1.18, f + super::floor_print::SHEET, 0.86, 0.782, s * HALF, WHITE, -PI / 2.);
        }
    }
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || !matches!(id, "S22" | "S23" | "S24" | "S25" | "S26" | "S27" | "S28") {
        return;
    }
    // 45650, 45661, 45663.
    if id == "S28" {
        tracks(b, id, upper);
    }
    if id == "S26" {
        transfer_strip(b, upper);
    }
    if upper.hall.windows.is_some() {
        return;
    }
    let mut room = Room::new(b, upper);
    // 36753, 36746, 36741, 36733, 44634, 36723, 53908.
    notice_frame(b, &mut room);
    // 36744, 36721, 36715.
    if matches!(id, "S23" | "S27" | "S28") {
        sand_box(b, &mut room);
    }
    // 36747, 45687; 36740; 36732; 42995, 44634, 44642.
    if matches!(id, "S23" | "S24" | "S25" | "S26") {
        washroom(b, &mut room);
    }
}

/// Black way into the washrooms with a glazed opening. The real one is a recess;
/// here it is a panel on the wall.
fn washroom(b: &Batch, room: &mut Room) {
    let Some(s) = room.slot(Face::Left, -14., 3.6) else { return };
    let key = print(b, "Seohae washroom front", 1080., 750., 0.8, |p| {
        rect(p, "#17181a", 0., 0., 1080., 750.);
        write(p, "화장실", 540., 66., 62., 300., "#f4f5f3", 700);
        write(p, "Toilet", 540., 118., 30., 300., "#c9ccce", 500);
        rect(p, "#a9adb0", 190., 166., 700., 584.);
        rect(p, "#2a2d30", 202., 178., 676., 572.);
        rect(p, "#8d9294", 420., 230., 240., 520.);
        rect(p, "#d5d8d8", 432., 242., 216., 330.);
        rect(p, "#b1b5b5", 432., 572., 216., 178.);
        for (x, wide) in [(310., 34.), (770., 52.)] {
            disc(p, "#e4e7e7", x, 346., 22.);
            rect(p, "#e4e7e7", x - wide / 2., 376., wide, 78.);
            rect(p, "#e4e7e7", x - 16., 454., 32., 74.);
        }
    });
    s.block(Mat::PAINT, [0., 1.25, 0.], [3.6, 2.5, 0.06], 0x17181a);
    s.face(key, [0., 1.25, 0.066], [3.58, 2.486]);
}

/// Black strip on a column that shows the way to the other two lines (50339,
/// 50341, 50342).
fn transfer_strip(b: &Batch, upper: &Upper) {
    let gate = upper.hall.gate;
    let near = upper.posts.iter().filter(|p| p[0] > gate + 2.).min_by(|p, q| p[0].total_cmp(&q[0]));
    let Some(&[d, x, r, h]) = near else { return };
    let key = print(b, "Choji transfer strip", 320., 1280., 0.92, |p| {
        rect(p, "#2b2d30", 0., 0., 320., 1280.);
        arrow(p, 160., 150., 76., 0., "#ffffff");
        write(p, "갈아타는 곳", 160., 300., 50., 280., "#ffffff", 700);
        write(p, "Transfer", 160., 350., 30., 280., "#ffffff", 500);
        rect(p, "#8c9093", 30., 392., 260., 3.);
        for (y, color, mark, names) in [(470., "#2f9fd8", "4", ["서울역", "오이도"]), (640., "#f0b323", "수인", ["왕십리", "인천"])] {
            for (i, name) in names.into_iter().enumerate() {
                write(p, name, 110., y - 28. + i as f64 * 58., 42., 170., "#ffffff", 700);
            }
            disc(p, color, 250., y, 42.);
            write(p, mark, 250., y + 2., 36., 74., "#ffffff", 700);
        }
    });
    // The panels of `seohae_halls` stand 2 cm off the shaft.
    let r = r + 0.02;
    let (wide, tall) = (r * 0.9, (h - 0.24).min(2.6));
    let mid = upper.hall.y + 0.2 + tall / 2.;
    b.box_(Mat::PAINT, d - r + 0.045, x, mid, wide, tall, 0.12, 0x2b2d30);
    b.face(key, d - r - 0.019, x, mid, wide, tall.min(wide * 4.), 0., WHITE, 0.);
}

/// Hanging board of Neunggok with the number of the platform between the roundel
/// and the arrow (4466; 46971). `side` is that of the platform, `place` its
/// distance, x, height and the roof. False leaves the common board.
pub fn neunggok_way(b: &Batch, st: &Platform, near: bool, side: f64, [d, x, y, roof]: [f64; 4]) -> bool {
    if !ours(b) || st.stop.code != "S12" {
        return false;
    }
    let ahead = stops_ahead(&b.course.stations, st, near);
    let Some(last) = ahead.last() else { return false };
    let south = last.stop.name == "원시";
    let number = if south { "4" } else { "5" };
    let names: &[(&str, &str)] = if south { &[("김포공항", "Gimpo Int'l Airport"), ("원시", "Wonsi")] } else { &[("대곡", "Daegok")] };
    for o in [-0.62, 0.62] {
        b.box_(Mat::RUBBER, d, x + o, (roof + y) / 2., 0.045, roof - y, 0.045, 0x2a2d30);
    }
    b.box_(Mat::RUBBER, d, x, y, 2.6, 0.564, 0.18, 0x1f2226);
    for v in [-1., 1.] {
        // The arrow points to the doors, towards the middle of the station.
        let right = v * -side * b.course.layout_sign(d) < 0.;
        let key = print(b, &format!("Neunggok way {number} {right}"), 1280., 248., 0.95, |p| {
            let from = |u: f64| if right { 1280. - u } else { u };
            rect(p, BLUE, 0., 0., 1280., 248.);
            arrow(p, from(104.), 124., 74., if right { PI / 2. } else { -PI / 2. }, "#ffffff");
            write(p, number, from(262.), 130., 150., 110., "#ffffff", 700);
            disc(p, "#8cc63f", from(420.), 124., 78.);
            write(p, "서해선", from(420.), 118., 46., 142., "#ffffff", 700);
            write(p, "Seohae Line", from(420.), 158., 18., 124., "#ffffff", 500);
            let room = if names.len() > 1 { 360. } else { 480. };
            for (i, (name, en)) in names.iter().enumerate() {
                let at = from(530. + room * (i as f64 + 0.5));
                write(p, name, at, 100., 92., room - 24., "#ffffff", 700);
                write(p, en, at, 186., 42., room - 24., "#ffffff", 500);
            }
        });
        b.face(key, d + v * 0.1, x, y, 2.5, 0.484, if v > 0. { PI } else { 0. }, WHITE, 0.);
    }
    true
}
