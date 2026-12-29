//! Line 7 from Sang-dong to Seongnam: parts found by comparing the stations
//! with their photographs. Numbers are photographs in the ledger. Pieces along
//! the walls of a hall are placed by `Room` in k7_survey.rs. Places and sizes
//! are estimates.
use super::exit_form::{Site, TINTED};
use super::k7_bucheon::{metal_brow, notices, photo_kiosk};
use super::k7_east::snack_machine;
use super::k7_river::{booth_pillar, white_lockers};
use super::k7_south::over;
use super::k7_survey::{Face::*, Room, Spot, both};
use super::line2_halls::Upper;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;
use crate::scene::subway_entrances::Entrance;

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if WEB_LOOK || b.course.line.code != "K7" || upper.hall.windows.is_some() {
        return;
    }
    let mut room = Room::new(b, upper);
    match id {
        "756" => {
            // 36319.
            if let Some(s) = room.slot(Left, -7.4, 0.8) {
                s.adjuster();
            }
            // 36321.
            if let Some(s) = room.hang(Left, -10.5, 2.7) {
                notices(&s);
            }
            // 36316.
            if let Some(s) = room.slot(Right, -7.4, 0.9) {
                photo_kiosk(&s);
            }
        }
        "757" => {
            // 42551, 44859.
            booth_pillar(b, upper.hall);
            // 36565.
            if let Some(s) = room.slot(Left, -8.5, 0.8) {
                s.adjuster();
            }
            // 36568.
            if let Some(s) = room.slot(Left, -10., 1.) {
                snack_machine(&s);
            }
            // 36562.
            if let Some(s) = room.hang(Right, -9., 2.7) {
                notices(&s);
            }
        }
        "760" => {
            // 38272, 44396.
            if let Some(s) = room.slot(Left, -8.5, 0.8) {
                s.adjuster();
            }
            // 38274, 44394.
            if let Some(s) = room.hang(Left, -10.5, 2.7) {
                notices(&s);
            }
            // 44398, 44402, 44403, 44404. They stand round the green columns there.
            for near in [13., 15.4] {
                if let Some(s) = room.slot(Left, near, 1.8) {
                    wood_bench(&s);
                }
            }
        }
        "761" => {
            // 43507.
            if let Some(s) = room.slot(Right, -8.5, 1.4) {
                white_lockers(&s);
            }
        }
        _ => {}
    }
}
/// Pale boards on two dark blocks.
fn wood_bench(s: &Spot) {
    for u in [-0.62, 0.62] {
        s.block(Mat::PAINT, [u, 0.2, 0.12], [0.3, 0.4, 0.42], 0x3a3b3d);
    }
    s.block(Mat::PAINT, [0., 0.43, 0.1], [1.64, 0.06, 0.46], 0xb98a58);
}

/// Panels and stone of the stairs: Sang-dong (31080), Samsan Gymnasium (42547,
/// 44852), Gulpocheon (25028), Bupyeong-gu Office (29018).
pub fn lining(station: &str, exit: &str) -> Option<u32> {
    if WEB_LOOK {
        return None;
    }
    match (station, exit) {
        ("상동", "1") => Some(0xb7b0a5),
        ("삼산체육관", "2" | "4") => Some(0xdcdbd6),
        ("굴포천", "2") => Some(0xdadbd8),
        ("부평구청", "6") => Some(0xcdd6d1),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Fall {
    /// Samsan Gymnasium: bent beams over an arch on both sides (41893, 42528,
    /// 42533, 44863, 44867, 44875).
    Arches,
    /// Gulpocheon: a metal brow on leaning piers, straight down behind it (19007, 41501).
    Brow,
    /// The part of Bupyeong-gu Office for Line 7: green glass behind a round
    /// lip (4267, 4268, 29013, 41675, 46602).
    Lip,
}
/// Exits with a roof of this file.
pub fn own_roof(station: &str, exit: &str) -> bool {
    !WEB_LOOK
        && match station {
            "상동" | "굴포천" => true,
            // Exit 5 has a flat tilted roof over glass walls (42542, 44868).
            "삼산체육관" => exit != "5",
            "부평구청" => matches!(exit, "5" | "6" | "7"),
            _ => false,
        }
}
pub fn roof(b: &Batch, e: &Entrance, s: &Site) {
    match e.station {
        // 4387, 25224.
        "상동" => metal_brow(b, e, s),
        "삼산체육관" => falling(b, e, s, Fall::Arches),
        "굴포천" => falling(b, e, s, Fall::Brow),
        _ => falling(b, e, s, Fall::Lip),
    }
}

/// Glass that falls from the mouth to the far end, over granite walls that run
/// on beside the steps.
fn falling(b: &Batch, e: &Entrance, s: &Site, kind: Fall) {
    const WALL: f64 = 1.02;
    const ROWS: f64 = 8.;
    let (point, block) = (s.point, s.block);
    let (w, l) = (e.width, e.length);
    let (front, back) = (-l / 2., l / 2.);
    let edge = w / 2. - 0.13;
    let (skin, glass, granite) = match kind {
        Fall::Arches => (0xa9a7a2, 0xb9d6d0, 0xb1afaa),
        Fall::Brow => (0xaaa49b, 0xb9d6d0, 0xa8a5a0),
        Fall::Lip => (0x7b8283, 0x7fc0b0, 0xa3a19d),
    };
    let most = if kind == Fall::Arches { 0.12 } else { 0.25 };
    let (lo, hi) = (-w / 2. - over(e, 0, most), w / 2. + over(e, 1, most));
    let (mid, wide) = ((lo + hi) / 2., hi - lo);
    let tip = front - js::max(0.2, js::min(1.1, e.apron[2] - 0.3));
    let end = back - 0.04;
    let brow = front + 0.75;
    let from = if kind == Fall::Brow { brow } else { tip };
    let height = |v: f64| {
        let t = js::max(0., js::min(1., (v - from) / (end - from)));
        match kind {
            Fall::Arches => 1.12 + 2.03 * js::sqrt(1. - js::pow(0.97 * t, 2.)),
            Fall::Lip => 1.3 + 1.8 * js::sqrt(1. - js::pow(0.95 * t, 2.4)),
            Fall::Brow => 2.92 - 1.32 * t,
        }
    };
    let row = |i: f64| from + (end - from) * i / ROWS;
    // Panes and bars of the roof, down to the far end.
    for i in js::range(0., ROWS + 1.) {
        let v = row(i);
        b.rod(Mat::STEEL, point(lo, height(v), v), point(hi, height(v), v), if i == 0. { 0.07 } else { 0.035 }, skin, 0.);
        if i < ROWS {
            let z = row(i + 1.);
            both(b, TINTED, [point(lo, height(v) + 0.05, v), point(hi, height(v) + 0.05, v), point(hi, height(z) + 0.05, z), point(lo, height(z) + 0.05, z)], glass);
            for u in [-edge, 0., edge] {
                let thick = if u == 0. { 0.025 } else { 0.09 };
                b.rod(Mat::PAINT, point(u, height(v), v), point(u, height(z), z), thick, skin, 2. * thick);
            }
        }
    }
    // Panes along the stairs, from the wall to the roof.
    let start = if kind == Fall::Brow { brow } else { front + 0.12 };
    let place = |i: f64| start + (end - start) * i / ROWS;
    let out = js::max(0., js::min(0.9, e.apron[2] - 0.3));
    for side in [-1., 1.] {
        let u = side * edge;
        for i in js::range(0., ROWS + 1.) {
            let v = place(i);
            if height(v) > WALL + 0.1 && (kind != Fall::Arches || i == 1.) {
                b.rod(Mat::PAINT, point(u, WALL, v), point(u, height(v), v), if kind == Fall::Arches { 0.1 } else { 0.04 }, skin, 0.);
            }
            if i < ROWS {
                let z = place(i + 1.);
                both(b, TINTED, [point(u, WALL, v), point(u, WALL, z), point(u, height(z), z), point(u, height(v), v)], glass);
            }
        }
        block(Mat::BASE, u, WALL / 2., 0., 0.22, WALL, l - 0.04, granite);
        if out > 0.05 {
            block(Mat::BASE, side * (edge - 0.03), 0., front - out / 2. + 0.2, 0.32, 1.7, out + 0.02, granite);
        }
    }
    match kind {
        Fall::Arches => {
            block(Mat::PAINT, mid, height(tip) + 0.02, tip + 0.09, wide, 0.3, 0.18, skin);
            const PARTS: usize = 12;
            let (middle, half) = (front + l * 0.36, l * 0.28);
            for side in [-1., 1.] {
                let at = |k: usize| {
                    let t = PI * k as f64 / PARTS as f64;
                    point(side * edge, WALL + 1.12 * js::sin(t), middle - half * js::cos(t))
                };
                for k in 0..PARTS {
                    b.rod(Mat::PAINT, at(k), at(k + 1), 0.13, skin, 0.26);
                }
            }
        }
        Fall::Lip => {
            block(Mat::PAINT, mid, height(tip) + 0.09, (tip + front) / 2., wide, 0.16, front - tip, skin);
            b.rod(Mat::PAINT, point(lo, height(tip) + 0.06, tip), point(hi, height(tip) + 0.06, tip), 0.13, skin, 0.);
        }
        Fall::Brow => {
            block(Mat::PAINT, mid, 2.88, (tip + brow) / 2., wide, 0.32, brow - tip, skin);
            for side in [-1., 1.] {
                let u = side * (edge - 0.05);
                b.rod(Mat::PAINT, point(u, WALL - 0.02, front + 0.42), point(u, 2.74, front + 0.12), 0.17, skin, 0.34);
            }
        }
    }
    for u in [-w * 0.25, w * 0.25] {
        let v = front + 0.3;
        let low = if kind == Fall::Brow { 2.71 } else { height(v) - 0.06 };
        block(Mat::LAMP, u, low, v, 0.3, 0.03, 0.14, 0xf4f6f2);
    }
    let v = back - 0.06;
    both(b, TINTED, [point(-edge, WALL, v), point(edge, WALL, v), point(edge, height(v), v), point(-edge, height(v), v)], glass);
}
