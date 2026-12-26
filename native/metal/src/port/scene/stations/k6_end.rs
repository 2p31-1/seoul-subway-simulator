//! Line 6 from Sangwolgok to Bonghwasan: round benches and machines in two
//! ticket halls, the white column board of Bonghwasan, and the hanging boards of
//! the whole line. Kinds of things and colours are read off the photographs
//! named at each piece, places and sizes are estimates.
use super::k5_west::{beside_columns, octagon};
use super::k6_survey::second_name;
use super::k7_east::bulletin;
use super::k7_survey::{Face::*, Room, Spot};
use super::line2_halls::Upper;
use crate::canvas::{Pen, hex};
use crate::js;
use crate::lines::{Line, Stop};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::Hall;
use crate::scene::geometry::*;
use crate::scene::platform_finish::Wall;
use crate::scene::sign_readings::readings;
use crate::scene::station_plaques::{INK, Panel, WHITE as PALE, arrow, pill, text};

/// Called when the common hall stands. Hwarangdae has one bench with eight sides
/// (60138), Bonghwasan a row of them (34701).
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if WEB_LOOK || !b.course.line.code.starts_with("K6") || upper.hall.windows.is_some() {
        return;
    }
    let seats = match id {
        "646" => 1,
        "647" => 2,
        _ => return,
    };
    for [d, x] in beside_columns(upper, 1.1).into_iter().take(seats) {
        octagon(b, d, x, upper.hall.y);
    }
    if id == "646" {
        // 60138. Which wall carries the iron relief is an estimate.
        let mut room = Room::new(b, upper);
        let places = [(Left, 7.2), (Right, 7.2), (Left, 5.4), (Right, 5.4)];
        if let Some((s, wide)) = places.into_iter().find_map(|(face, wide)| room.slot(face, 4., wide).map(|s| (s, wide))) {
            relief(&s, wide);
        }
    }
    if id == "647" {
        let mut room = Room::new(b, upper);
        // 36175.
        if let Some(s) = room.slot(End, 0., 0.6) {
            s.phone(0.);
        }
        // 36170.
        if let Some(s) = room.slot(Left, -8.5, 1.5) {
            bulletin(&s);
        }
        // 36177.
        if let Some(s) = room.slot(Right, -9., 1.6) {
            goods(&s);
        }
        // 36180.
        if let Some(s) = room.slot(Left, -1.65, 0.8) {
            s.adjuster();
        }
    }
}
/// Bonghwasan: two courses of olive tiles run through the white ones on the
/// side walls of the ticket hall (36169, 36170, 36175, 36177). Their heights are
/// estimates, and the stepped patches are left out. `runs` holds the free
/// lengths of the left and of the right wall.
pub fn walls(b: &Batch, id: &str, hall: &Hall, facing: Wall, runs: &[Vec<[f64; 2]>; 2]) {
    if WEB_LOOK || !b.course.line.code.starts_with("K6") || id != "647" {
        return;
    }
    let &Hall { y, left, right, .. } = hall;
    for (list, x) in runs.iter().zip([left + 0.006, right - 0.006]) {
        for &[a, z] in list.iter().filter(|[a, z]| z - a > 0.1) {
            for low in [0.4, 2.2] {
                b.sweep(facing.material(), a, z, &[P(x, y + low), P(x, y + low + 0.2)], 0x96b459, facing.pitch(), 3.2);
            }
        }
    }
}
/// The long relief of dark iron behind the bench of Hwarangdae: a dark field
/// under a ridge with small shapes on it, two roads across it and two lines that cross them
/// (60138). The shapes are simplified and the sizes are estimates.
fn relief(s: &Spot, wide: f64) {
    const IRON: u32 = 0x35302b;
    // The rods stand out of the field and catch a little more light.
    const ROD: u32 = 0x4b433b;
    const FOOT: f64 = 0.55;
    // Height of the ridge, from the left end to the right one.
    const RIDGE: [f64; 24] = [
        2.28, 2.3, 2.33, 2.35, 2.38, 2.38, 2.4, 2.42, 2.43, 2.7, 2.7, 2.3, 2.2, 2.12, 1.95, 1.85, 1.75, 1.65, 1.55, 1.48, 1.43, 1.4, 1.35, 1.3,
    ];
    let long = wide - 0.3;
    let step = long / 24.;
    for (i, top) in RIDGE.into_iter().enumerate() {
        let u = -long / 2. + step * (i as f64 + 0.5);
        s.block(Mat::PAINT, [u, (FOOT + top) / 2., 0.004], [step + 0.004, top - FOOT, 0.03], IRON);
        if i % 3 == 1 {
            s.block(Mat::PAINT, [u, top + 0.06, 0.004], [0.09, 0.14, 0.03], IRON);
        }
    }
    for (h, high) in [(1.21, 0.14), (0.84, 0.1)] {
        s.block(Mat::PAINT, [0., h, 0.024], [long, high, 0.04], ROD);
    }
    for way in [-1., 1.] {
        for i in 0..20 {
            let t = i as f64 / 19. - 0.5;
            s.block(Mat::PAINT, [way * t * 2.2 - 0.4, 1.4 - t * 1.7, 0.034], [0.15, 0.11, 0.025], ROD);
        }
    }
}
/// A blue machine that sells small goods, and a narrow red cabinet with a
/// telephone and an extinguisher (36177), without words or brands.
fn goods(s: &Spot) {
    s.block(Mat::PAINT, [0.3, 0.92, 0.], [0.92, 1.84, 0.72], 0x2a3a8f);
    s.block(Mat::LIGHT, [0.19, 1.3, 0.72], [0.52, 0.74, 0.012], 0xdfe8ea);
    for (i, color) in [0xc9a0a8, 0x8fb0c8, 0xd8c9a0].into_iter().enumerate() {
        s.block(Mat::PAINT, [0.19, 1.06 + i as f64 * 0.23, 0.732], [0.44, 0.12, 0.012], color);
    }
    s.block(Mat::PAINT, [0.61, 1.3, 0.72], [0.2, 0.74, 0.012], 0x3f8fa8);
    s.block(Mat::RUBBER, [0.3, 0.42, 0.72], [0.4, 0.22, 0.012], 0x15181c);
    s.block(Mat::RED, [-0.55, 0.9, 0.], [0.34, 1.7, 0.22], 0xb8242c);
    s.block(Mat::RUBBER, [-0.55, 1.2, 0.22], [0.16, 0.62, 0.012], 0x4a4d50);
}

/// The sheet round the columns of Bonghwasan is white in an orange frame, with
/// the number beside both names over a dotted line (334, 7052, 33200). It took
/// the place of the orange one in 20898.
pub fn column_board(stop: Stop) -> Panel {
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        let orange = hex(0xc87a30);
        p.set_fill_style(orange);
        p.fill_rect(0., 0., 480., 470.);
        p.set_fill_style(PALE);
        p.fill_rect(9., 9., 462., 452.);
        let write = |t: &str, x: f64, y: f64, size: f64, wide: f64, weight: u16| text(p, t, x, y, size, wide, INK, weight, false);
        pill(p, 56., 112., 62., 62., 31., orange);
        text(p, &stop.code, 87., 144., 27., 54., PALE, 600, false);
        match second_name("K6", &stop.code) {
            Some((ko, en)) => {
                write(&stop.name, 222., 138., 70., 190., 600);
                write(&format!("({ko})"), 388., 152., 31., 136., 600);
                write(&stop.en, 222., 210., 33., 182., 600);
                write(&format!("({en})"), 388., 213., 19., 140., 500);
            }
            None => {
                write(&stop.name, 285., 138., 70., 300., 600);
                write(&stop.en, 285., 210., 33., 300., 600);
            }
        }
        write(readings(&stop.name).unwrap_or_default(), 270., 252., 27., 280., 500);
        const LINE: f64 = 303.;
        p.set_stroke_style(INK);
        p.set_line_width(3.);
        p.set_line_dash(&[4., 4.]);
        p.begin_path();
        p.move_to(24., LINE);
        p.line_to(456., LINE);
        p.stroke();
        p.set_line_dash(&[]);
        pill(p, 226., LINE - 14., 28., 28., 14., INK);
        pill(p, 230., LINE - 10., 20., 20., 10., PALE);
        for (near, o) in [(prev, -side), (next, side)] {
            let Some(near) = near else { continue };
            let x = 240. + o * 132.;
            pill(p, x - 7., LINE - 7., 14., 14., 7., INK);
            write(&near.name, x, 346., 43., 180., 600);
            write(&near.en, x, 385., 23., 170., 500);
            write(readings(&near.name).unwrap_or_default(), x, 411., 17., 170., 500);
        }
        if next.is_some() {
            arrow(p, 240. + side * 200., LINE, side, 34., INK);
        }
    };
    Panel { bend: true, ..Panel::new(0.6, 0.588, 480., 470., paint) }
}

/// Main stops on the hanging boards, without the last one. `up` leads to Sinnae.
/// Read at Eungam (29083, 29084), Samgakji (29233, 29234), Dolgoji (42643),
/// Seokgye (5562, 45497), Cheonggu (41212, 41217) and Bonghwasan (4848, 7051);
/// between those the choice is ours.
fn main_stops(code: u32, up: bool) -> Vec<&'static str> {
    const UP: [(u32, &str); 9] = [
        (619, "월드컵경기장"),
        (622, "합정"),
        (626, "공덕"),
        (628, "삼각지"),
        (634, "청구"),
        (635, "신당"),
        (644, "석계"),
        (645, "태릉입구"),
        (646, "화랑대"),
    ];
    if up {
        let count = if code == 610 { 1 } else { 3 };
        return UP.iter().filter(|s| s.0 > code).take(count).map(|s| s.1).collect();
    }
    let down: &[(u32, &str)] = match code {
        610 => return vec!["역촌", "불광", "구산"],
        ..=615 => &[],
        616..=628 => &[(622, "합정"), (619, "월드컵경기장"), (612, "불광")],
        634 => &[(633, "약수"), (626, "공덕"), (619, "월드컵경기장")],
        629..=635 => &[(626, "공덕"), (622, "합정"), (619, "월드컵경기장")],
        _ => &[(635, "신당"), (626, "공덕"), (619, "월드컵경기장")],
    };
    down.iter().filter(|s| s.0 < code).map(|s| s.1).collect()
}
/// White boards with an orange number and the main stops ahead (2997, 4848,
/// 5562, 7051, 29233, 29234, 42643, 45497). Newer ones at Hapjeong (4428),
/// Cheonggu (41212, 41217) and Taereung (5591, 5594) are dark. False for Sinnae
/// and for other lines.
pub fn hanger(p: &Pen, line: &Line, here: &Stop, last: &Stop) -> bool {
    if WEB_LOOK || !line.code.starts_with("K6") || here.code == "648" {
        return false;
    }
    let (Ok(code), Ok(end)) = (here.code.parse::<u32>(), last.code.parse::<u32>()) else { return false };
    let dark = matches!(code, 622 | 634 | 645);
    let (ground, ink) = if dark { (hex(0x2b2a2c), PALE) } else { (hex(0xf1f1ee), INK) };
    let mut stops: Vec<&Stop> = main_stops(code, end > code)
        .into_iter()
        .filter(|name| *name != &*last.name)
        .filter_map(|name| line.stops.iter().find(|s| &*s.name == name))
        .collect();
    // Trains round the loop come back to Eungam.
    if code != 610 || end > code {
        stops.push(last);
    }
    p.set_fill_style(hex(0x26262b));
    p.fill_rect(0., 0., 1280., 256.);
    p.set_fill_style(ground);
    p.fill_rect(8., 12., 1264., 232.);
    pill(p, 32., 50., 156., 156., 78., hex(0xd58035));
    text(p, "6", 110., 131., 116., 100., PALE, 600, false);
    // Longer names take a wider share of the board.
    let share: Vec<f64> = stops.iter().map(|stop| js::max(2.4, js::length(&stop.name) as f64) + 0.9).collect();
    // A few names keep together beside the number.
    let unit = js::min(if dark { 100. } else { 130. }, 1040. / share.iter().fold(0., |sum, v| sum + v));
    let mut left = 212.;
    for (i, stop) in stops.into_iter().enumerate() {
        let wide = share[i] * unit;
        let x = left + wide / 2.;
        if i != 0 {
            text(p, "·", left, 104., 60., 24., ink, 600, false);
        }
        left += wide;
        text(p, &stop.name, x, 104., 76., wide - 26., ink, 600, false);
        text(p, &stop.en, x, 180., 36., wide - 18., ink, 500, false);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boards_name_the_stops_of_the_photographs() {
        assert_eq!(main_stops(644, true), ["태릉입구", "화랑대"]);
        assert_eq!(main_stops(628, true), ["청구", "신당", "석계"]);
        assert_eq!(main_stops(628, false), ["합정", "월드컵경기장", "불광"]);
        assert_eq!(main_stops(647, false), ["신당", "공덕", "월드컵경기장"]);
        assert_eq!(main_stops(634, true), ["신당", "석계", "태릉입구"]);
        assert_eq!(main_stops(634, false), ["약수", "공덕", "월드컵경기장"]);
        assert!(main_stops(647, true).is_empty());
    }
}
