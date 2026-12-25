//! Fittings of the oldest underground stations, Line 1 from Seoul Station to
//! Jongno 5-ga: on the platforms, in the ticket halls and at the street exits.
//! Colours and parts are read off the photographs named at each piece. Places
//! and sizes are estimates.
use super::exit_form::Site;
use super::hall_fittings::print;
use super::line2_halls::{Side, Upper};
use super::metro_kit::{extinguisher, sos_pillar};
use super::tower_cooler::tower_cooler;
use crate::canvas::{Pen, hex};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{Wall, finish_materials};
use crate::scene::station_plaques::{INK, WHITE as PALE, text};
use crate::scene::subway_entrances::Entrance;

/// Bays of the platform walls in station.rs.
const BAY: f64 = 4.7;

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code.starts_with("K1")
}

#[derive(Clone, Copy)]
enum Thing {
    Cooler,
    Phone,
}
/// Things against the wall, in our order. Jongno 3-ga 41363, Jongno 5-ga 35137.
fn things(id: &str) -> &'static [Thing] {
    match id {
        "130" => &[Thing::Cooler, Thing::Phone],
        "131" => &[Thing::Cooler],
        _ => &[],
    }
}
/// Clear of the stairs in the middle of the platform.
fn beside_stairs(o: f64) -> bool {
    !(-15. ..5.).contains(&o)
}
/// Gaps between two bays of posters, the nearest to the middle first, without
/// those of the lockers. The bays are those of station.rs.
fn gaps(half: f64) -> Vec<f64> {
    let end = js::floor((half - 3.) / BAY) as i32;
    let posters = |n: i32| n != 0 && n.abs() <= end && (n + end) % 3 != 1 && (n + end) % 5 != 2;
    let all: Vec<f64> = (-end..end).filter(|&n| posters(n) && posters(n + 1)).map(|n| (f64::from(n) + 0.5) * BAY).collect();
    let locker = |near: f64| all.iter().copied().min_by(|p, q| js::abs(p - near).total_cmp(&js::abs(q - near)));
    let taken = [locker(-25.85), locker(30.55)];
    let mut free: Vec<f64> = all.iter().copied().filter(|&o| beside_stairs(o) && js::abs(o) + 2. < half && !taken.contains(&Some(o))).collect();
    free.sort_by(|p, q| js::abs(*p).total_cmp(&js::abs(*q)));
    free
}

pub fn platform(b: &Batch, id: &str, side: &Side) {
    if !ours(b) || !matches!(id, "130" | "131") {
        return;
    }
    let &Side { a, z, x, sign, floor, centre, half, boards, .. } = side;
    let within = |d: f64, room: f64| d - room > a && d + room < z;
    let kinds = things(id);
    let places = gaps(half).into_iter().map(|o| centre + o).filter(|d| within(*d, 1.5));
    // Two of each kind along a platform.
    for (d, thing) in places.zip(kinds.iter().cycle()).take(kinds.len() * 2) {
        match thing {
            Thing::Cooler => tower_cooler(b, d, x + sign * 0.24, sign, floor, 0xe2e4e1),
            Thing::Phone => sos_pillar(b, d, x, sign, floor),
        }
    }
    // Benches stand below some of the name boards.
    let bench = |d: f64| [4., 8.].iter().any(|n| js::abs(js::abs(d - centre) - n * BAY) < 3.2);
    let free = boards.iter().filter(|d| beside_stairs(**d - centre) && within(**d, 2.2) && !bench(**d));
    for (i, &d) in free.enumerate() {
        if id == "130" && i % 2 == 0 {
            // Low steel cabinets with louvres (26246, 41366, 26175).
            for o in [-1.45, 1.45] {
                cabinet(b, d + o, x, sign, floor);
            }
        } else {
            // 26175, 28847
            lamp_case(b, d - 0.3, x, sign, floor + 0.88);
        }
        if id == "130" {
            // 3310, 25003
            extinguisher(b, d + 0.45, x + sign * 0.17, floor);
        }
    }
}
fn cabinet(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    b.box_(Mat::STEEL, d, x + s * 0.13, f + 0.46, 0.26, 0.92, 0.9, 0xb4b8b9);
    b.box_(Mat::RUBBER, d, x + s * 0.262, f + 0.46, 0.006, 0.76, 0.76, 0x4b5053);
    for k in js::range(0., 9.) {
        b.box_(Mat::STEEL, d, x + s * 0.268, f + 0.13 + k * 0.0825, 0.012, 0.045, 0.76, 0xb9bdbe);
    }
}
/// Red case with emergency lamps.
fn lamp_case(b: &Batch, d: f64, x: f64, s: f64, y: f64) {
    b.box_(Mat::PAINT, d, x + s * 0.05, y, 0.1, 0.4, 0.46, 0xa9262a);
    b.box_(Mat::BASE, d, x + s * 0.102, y - 0.02, 0.004, 0.22, 0.4, 0x2a1b1b);
    for o in [-0.13, 0., 0.13] {
        b.box_(Mat::PAINT, d + o, x + s * 0.112, y - 0.02, 0.02, 0.18, 0.07, 0xc23a38);
    }
}
/// Long low block of brown marble with yellow stickers, in place of the usual
/// bench at Jongno 5-ga (35137). `d` and `x` are its middle.
pub fn bench(b: &Batch, id: &str, [d, x, f]: [f64; 3]) -> bool {
    if !ours(b) || id != "131" {
        return false;
    }
    b.box_(Mat::RUBBER, d, x, f + 0.05, 0.34, 0.1, 3., 0x2b2726);
    b.box_(Mat::BASE, d, x, f + 0.24, 0.42, 0.3, 3.2, 0x5a453a);
    b.box_(Mat::BASE, d, x, f + 0.4, 0.44, 0.03, 3.22, 0x7a6153);
    for o in [-1.1, 0., 1.1] {
        b.pole(Mat::PAINT, d + o, x, f + 0.417, 0.07, 0.006, 0xe3c62c);
    }
    true
}

/// Called for the clear columns of the middle row. `i` is the number of the
/// column, `count` that of the one at the middle. White tower coolers stand
/// against two of them at Seoul Station (27409).
pub fn island(b: &Batch, id: &str, [i, count]: [f64; 2], [d, x, floor]: [f64; 3]) {
    if !ours(b) || id != "133" {
        return;
    }
    // Benches, machines and maps stand after other columns than these.
    let taken = |i: f64| i % 3. == 1. || i % 5. == 0. || i % 4. == 2.;
    let way = if i < count { -1. } else { 1. };
    if js::range(7., 12.).map(|k| count + way * k).find(|i| !taken(*i)) == Some(i) {
        tower_cooler(b, d + 0.86, x, way, floor, 0xe8eae8);
    }
}

/// Middle of a free stretch of the left wall past the map and the machines.
const PAST_MAP: f64 = 13.4;

pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) {
        return;
    }
    let &Upper { hall, top, bare, .. } = upper;
    let (y, wall, right, z) = (hall.y, hall.left, hall.right, hall.z);
    if hall.windows.is_some() {
        return;
    }
    let d = hall.gate + PAST_MAP;
    let free = |half: f64| d + half < z - 2.6 && bare(d, half + 0.1, 0);
    match id {
        // Veined grey marble on the wall, with a strip of it in the floor
        // (21093, 21099).
        "129" => {
            if free(1.3) {
                let stone = Wall::Marble;
                finish_materials(&b.kit);
                let lay = |p: ProfilePoint, q: ProfilePoint| b.sweep(stone.material(), d - 1.3, d + 1.3, &[p, q], 0xd6d6d4, stone.pitch(), 3.2);
                lay(P(wall + 0.012, y), P(wall + 0.012, top));
                lay(P(wall + 0.012, y + 0.004), P(wall + 1.2, y + 0.004));
            }
            // Yellow-green board beside the stairs to the street (21100, 23562).
            let at = z - 1.5;
            if bare(at, 0.5, 0) {
                let key = print(b, "Jonggak way out", 256., 640., 1., way_out);
                b.box_(Mat::STEEL, at, wall + 0.03, y + 1.35, 0.06, 1.8, 0.74, 0x8c9193);
                b.face(key, at, wall + 0.064, y + 1.35, 0.7, 1.75, HALF, WHITE, 0.);
            }
        }
        // A lit landscape (36676). The picture is our own.
        "130" => {
            if free(1.1) {
                let key = print(b, "Jongno landscape", 640., 480., 1.05, landscape);
                b.box_(Mat::STEEL, d, wall + 0.06, y + 1.5, 0.12, 1.64, 2.14, 0x6f7477);
                b.face(key, d, wall + 0.124, y + 1.5, 2., 1.5, HALF, WHITE, 0.);
            }
        }
        // White sheets on a black exhibition wall (38923).
        "131" => {
            if free(1.4) {
                b.box_(Mat::PAINT, d, wall + 0.04, y + 1.25, 0.08, 2.4, 2.8, 0x222326);
                for i in js::range(0., 4.) {
                    let u = d - 0.99 + i * 0.66;
                    b.box_(Mat::BASE, u, wall + 0.086, y + 1.5, 0.012, 0.68, 0.48, 0xeeede8);
                    b.box_(Mat::BASE, u, wall + 0.093, y + 1.6, 0.004, 0.34, 0.36, [0x8b9aa0, 0xa99b84, 0x7f8c79, 0x9d8f97][i as usize]);
                    b.box_(Mat::BASE, u, wall + 0.093, y + 1.27, 0.004, 0.05, 0.3, 0x55565a);
                }
            }
        }
        "132" => {
            // Timber round the door of the office (40175).
            let door = z - 2.6;
            for o in [-1.02, 1.02] {
                b.box_(Mat::PAINT, door + o, right - 0.07, y + 1.3, 0.14, 2.6, 0.16, 0x9a6d45);
            }
            b.box_(Mat::PAINT, door, right - 0.07, y + 2.68, 0.14, 0.16, 2.2, 0x9a6d45);
            // Black information box with a lit edge (40178).
            if free(0.7) {
                b.box_(Mat::PAINT, d, wall + 0.09, y + 1.05, 0.18, 2.1, 1.2, 0x1d1e21);
                b.box_(Mat::LAMP, d, wall + 0.06, y + 1.05, 0.03, 2.16, 1.28, 0xf2f4f6);
                b.box_(Mat::BASE, d, wall + 0.184, y + 1.45, 0.008, 0.7, 0.96, 0x45535f);
                b.box_(Mat::BASE, d, wall + 0.184, y + 0.93, 0.008, 0.14, 0.96, 0xd9dcdc);
            }
        }
        _ => {}
    }
}
fn way_out(p: &Pen) {
    p.set_fill_style(hex(0xc3cf2f));
    p.fill_rect(0., 0., 256., 640.);
    text(p, "나가는 곳", 128., 90., 50., 226., INK, 700, false);
    text(p, "Way out", 128., 146., 32., 210., INK, 500, false);
    p.set_fill_style(INK);
    p.fill_rect(24., 190., 208., 4.);
    // Up the stairs behind the board.
    for i in js::range(0., 5.) {
        p.fill_rect(48. + i * 32., 500. - i * 40., 32., 40. + i * 40.);
    }
    p.begin_path();
    p.move_to(60., 330.);
    p.line_to(128., 240.);
    p.line_to(196., 330.);
    p.fill();
}
fn landscape(p: &Pen) {
    for (i, sky) in [0x7fa9cf, 0x96b9d6, 0xafcbdd, 0xc9dce2].into_iter().enumerate() {
        p.set_fill_style(hex(sky));
        p.fill_rect(0., i as f64 * 60., 640., 61.);
    }
    let ridge = |color: u32, points: &[[f64; 2]]| {
        p.set_fill_style(hex(color));
        p.begin_path();
        p.move_to(0., 480.);
        for &[x, y] in points {
            p.line_to(x, y);
        }
        p.line_to(640., 480.);
        p.fill();
    };
    ridge(0x86a0ae, &[[0., 210.], [90., 170.], [180., 205.], [290., 130.], [380., 190.], [500., 150.], [640., 215.]]);
    ridge(0x5f8268, &[[0., 270.], [130., 225.], [260., 262.], [420., 215.], [560., 250.], [640., 235.]]);
    ridge(0x3f6446, &[[0., 330.], [170., 290.], [330., 325.], [500., 285.], [640., 320.]]);
    p.set_fill_style(hex(0x6e98a8));
    p.fill_rect(0., 380., 640., 100.);
    p.set_fill_style(hex(0xa9c5cb));
    for i in js::range(0., 5.) {
        p.fill_rect(40. + i * 118., 396. + i % 3. * 24., 90., 3.);
    }
}

/// Exits of Jongno 3-ga on the main street: a wheelchair plate covers one of
/// the two stone posts, and a small sign with the number stands on the far wall
/// (28655, 28654, 3762, 29415; the sign alone 26123).
pub fn exit(b: &Batch, e: &Entrance, s: &Site) {
    if WEB_LOOK || e.station != "종로3가" {
        return;
    }
    // Somebody walking in has the local +u on the left.
    let post = match e.exit {
        "2" => None,
        "9" | "10" => Some(1.),
        "11" | "13" => Some(-1.),
        _ => return,
    };
    if let Some(side) = post {
        let key = print(b, "Jongno wheelchair plate", 128., 384., 0.9, wheelchair);
        // Over the letters of `stone_posts`.
        (s.block)(key, side * (e.width / 2. - 0.17), 0.83, -e.length / 2. - 0.05, 0.35, 1.03, 0.014, 0xffffff);
    }
    if e.exit == "9" {
        return;
    }
    let key = print(b, &format!("Jongno exit number {}", e.exit), 384., 96., 0.92, |p| {
        p.set_fill_style(hex(0x232326));
        p.fill_rect(0., 0., 384., 96.);
        p.set_fill_style(hex(0xe8892b));
        p.fill_rect(0., 0., 104., 96.);
        text(p, e.exit, 52., 50., 66., 90., INK, 700, false);
        text(p, "출입구", 244., 50., 52., 240., PALE, 700, false);
    });
    let v = e.length / 2. - 0.11;
    (s.block)(Mat::RUBBER, 0., 1.12, v, 1.02, 0.28, 0.06, 0x232326);
    (s.block)(key, 0., 1.12, v - 0.034, 0.98, 0.245, 0.008, 0xffffff);
}
fn wheelchair(p: &Pen) {
    p.set_fill_style(hex(0x5f7d99));
    p.fill_rect(0., 0., 128., 384.);
    p.set_fill_style(PALE);
    p.begin_path();
    p.arc(54., 66., 11., 0., PI * 2.);
    p.fill();
    p.set_stroke_style(PALE);
    p.set_line_width(10.);
    p.begin_path();
    p.move_to(56., 82.);
    p.line_to(60., 124.);
    p.line_to(88., 124.);
    p.line_to(98., 156.);
    p.stroke();
    p.begin_path();
    p.arc(60., 138., 27., 0.3, PI * 1.35);
    p.stroke();
    for (word, y) in [("휠체어", 220.), ("리프트", 258.)] {
        text(p, word, 64., y, 32., 112., PALE, 700, false);
    }
    text(p, "Wheelchair", 64., 300., 18., 112., PALE, 500, false);
    text(p, "lift", 64., 324., 18., 112., PALE, 500, false);
}
