//! What sets the ticket halls of Incheon Line 2 between Citizens Park and
//! Incheon Grand Park apart, and the grey marks on the platforms where people
//! queue. The walls of k1n_survey.rs say where there is room, the machines and
//! benches are those of ki2_survey.rs and ki2_centre.rs. Colours and kinds of
//! things are read off the photographs named at each piece. Where a piece
//! stands and how large it is are estimates. The words are our own.
use super::hall_fittings::print;
use super::k1n_survey::Face::*;
use super::k1n_survey::{Room, Spot};
use super::ki2_centre::{exit_map, notices, poster};
use super::ki2_survey::{back, bench, bin, column_sheets, drinks, fare_machine, fare_machines, lit_map, ours, sand_box, touch_plan};
use super::line2_halls::Upper;
use crate::geom::color;
use crate::js;
use crate::material::Mat;
use crate::scene::concourse::{Flight, Hall, rect, write};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{Doors, TACTILE_TINT, doorway_marks};

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || !matches!(id, "I219" | "I220" | "I221" | "I222" | "I223" | "I224" | "I225" | "I226") {
        return;
    }
    let mut room = Room::new(b, upper);
    // The office of concourse.rs stands beside the gates.
    room.reserve(Right, [-2., 2.3]);
    if !upper.hall.doors {
        // The stairs come up along both walls.
        let landing = upper.hall.moving.map_or(upper.hall.well[1], |m| m[1]) + 0.3 - room.gate;
        for face in [Left, Right] {
            room.reserve(face, [-99., landing]);
        }
    }
    match id {
        "I219" => park(&mut room),
        "I220" => seokbawi(&mut room),
        "I221" => city_hall(&mut room, upper),
        "I222" => seokcheon(&mut room, upper),
        "I223" => moraenae(&mut room),
        "I224" => mansu(&mut room, upper),
        "I225" => namdong(&mut room),
        _ => grand_park(&mut room, upper),
    }
}

/// Citizens Park.
fn park(room: &mut Room) {
    // The bed of hall_garden.rs and the extinguisher beyond it.
    room.reserve(Left, [7., 15.5]);
    // 40628; 54071; 40625.
    if let Some(s) = room.slot(Left, -1.65, 0.84) {
        fare_machine(&s, 0.);
    }
    touch_plan(room, &[(Left, 1.6)]);
    sand_box(room, &[(Left, -8.3)]);
    // Orange walls and frosted glass (40627).
    if let Some(s) = room.slot(Right, 3.5, 2.2) {
        s.block(Mat::PAINT, [0., 1.22, 0.], [2.2, 2.44, 0.03], 0xdd7430);
        glass_door(&s, 0.45);
        name(&s, -0.55, "화장실");
    }
    // 40629, 33035.
    if let Some(s) = room.slot(End, 0., 3.) {
        cascade(&s);
    }
}
/// Seokbawi Market. The small lamps in its ceiling are in concourse.rs.
fn seokbawi(room: &mut Room) {
    // White boards are let into this wall, incheon_halls.rs.
    room.reserve(Left, [1.8, 7.2]);
    // 40620; 40615; 40616.
    if let Some(s) = room.slot(Left, -1.65, 0.84) {
        fare_machine(&s, 0.);
    }
    sand_box(room, &[(Left, -8.3)]);
    bin(room, &[(Left, -6.8)]);
    // 40617.
    touch_plan(room, &[(Right, 2.3)]);
    // 30685, 40616.
    if let Some(s) = room.slot(Right, 4.7, 1.2) {
        s.doorway(0xdd7430, "화장실");
    }
    // 33032.
    bench(room, &[(End, 0.)]);
}
/// Incheon City Hall, the hall of Line 2.
fn city_hall(room: &mut Room, upper: &Upper) {
    // 30783, 43170, 43189.
    column_sheets(room, upper);
    // 27826, 43187, 43188.
    fare_machines(room);
    // 43199.
    touch_plan(room, &[(Left, 1.6)]);
    // Orange panels with upright slots of yellow light (27396, 43189, 43200).
    if let Some(s) = room.slot(End, 0., 3.7) {
        s.block(Mat::PAINT, [0., 1.32, 0.], [3.7, 2.4, 0.03], 0xd9652a);
        for i in 0..6 {
            let u = (f64::from(i) - 2.5) * 0.6;
            s.block(Mat::PAINT, [u + 0.3, 1.32, 0.03], [0.008, 2.4, 0.002], 0x8e4420);
            s.block(Mat::LIGHT, [u, 1.55, 0.03], [0.09, 0.95, 0.006], 0xffd23a);
        }
    }
    // 43188, 43200.
    if let Some(s) = room.slot(Right, -7.6, 0.8) {
        s.plant();
    }
    // 43196.
    if let Some(s) = room.slot(Right, 2.3, 1.) {
        drinks(&s, 0., 0xe9e9e6);
    }
    if let Some(s) = room.slot(Right, 4.7, 1.2) {
        s.doorway(0xdd7430, "화장실");
    }
    // 43173.
    if let Some(s) = room.slot(Left, 13.2, 1.8) {
        honours(&s);
    }
}
/// Seokcheon Sageori.
fn seokcheon(room: &mut Room, upper: &Upper) {
    // 33028, 40609, 46228.
    column_sheets(room, upper);
    // 33028, 40610, 46223; 46224; 40608, 46227, 46231.
    fare_machines(room);
    touch_plan(room, &[(Left, 1.6)]);
    sand_box(room, &[(Left, -8.3)]);
    // 40609.
    if let Some(s) = room.slot(Right, 3.5, 1.3) {
        glass_door(&s, 0.);
        name(&s, 0., "화장실");
    }
    // 46225.
    if let Some(s) = room.slot(End, 0., 1.2) {
        exit_map(&s);
    }
}
/// Moraenae Market.
fn moraenae(room: &mut Room) {
    // 40603, 43967; 54068, 54069; 40598; 40599.
    if let Some(s) = room.slot(Left, -1.65, 0.84) {
        fare_machine(&s, 0.);
    }
    touch_plan(room, &[(Left, 1.6)]);
    sand_box(room, &[(Left, -8.3)]);
    bin(room, &[(Left, -6.8)]);
    // 6499; 40600.
    if let Some(s) = room.slot(Right, 2.3, 1.) {
        notices(&s, 1.);
    }
    if let Some(s) = room.slot(Right, 4.7, 1.2) {
        s.doorway(0x9a9fa1, "수유실");
    }
    // 40599.
    if let Some(s) = room.slot(End, 0., 3.7) {
        mosaic(&s);
        s.doorway(0xb9bcbc, "화장실");
    }
}
/// Mansu.
fn mansu(room: &mut Room, upper: &Upper) {
    // 33022.
    column_sheets(room, upper);
    // 33022, 40594; 54067; 40592.
    fare_machines(room);
    touch_plan(room, &[(Left, 1.6)]);
    sand_box(room, &[(Left, -8.3)]);
    // 40592; 40593, 43928.
    if let Some(s) = room.slot(Right, 2.3, 1.) {
        notices(&s, 1.);
    }
    if let Some(s) = room.slot(Right, 4.7, 1.2) {
        s.doorway(0xdd7430, "화장실");
    }
    // 33023, 43915.
    if let Some(s) = room.slot(Right, -7.5, 1.3) {
        poster(&s, 1.3);
    }
    // 43921, 43923.
    if let Some(s) = room.slot(End, 0., 3.7) {
        lit_map(&s);
        for k in [-1., 1.] {
            branches(&s, k);
        }
    }
    // 43922, 43923, 43927.
    if let Some(s) = room.slot(Left, 13.2, 1.2) {
        exit_map(&s);
    }
}
/// Namdong-gu Office.
fn namdong(room: &mut Room) {
    // 33019, 40587; 54066; 40585; 33019.
    fare_machines(room);
    touch_plan(room, &[(Left, 1.6)]);
    sand_box(room, &[(Left, -8.3)]);
    bin(room, &[(Left, -6.8)]);
    // 54066; 40586.
    if let Some(s) = room.slot(Right, 2.3, 1.) {
        notices(&s, 1.);
    }
    if let Some(s) = room.slot(Right, 4.7, 1.2) {
        s.doorway(0xa9b4b4, "수유실");
    }
    // 33020; 35484.
    if let Some(s) = room.slot(End, -1.2, 1.3) {
        poster(&s, 1.3);
    }
    bench(room, &[(End, 0.8)]);
}
/// Incheon Grand Park. The hall lies under the tracks and has no windows.
fn grand_park(room: &mut Room, upper: &Upper) {
    colours(room, upper);
    halos(room, upper);
    // 26186, 26218, 33016, 33017, 35482.
    if let Some(s) = back(room, upper, 0., 1.9) {
        s.block(Mat::PAINT, [0., 1.5, 0.012], [1.9, 1.2, 0.08], 0x33363a);
        s.block(Mat::LIGHT, [0., 1.5, 0.092], [1.78, 1.08, 0.004], 0xf1f4f6);
    }
    // 25596, 26186, 40580; 54065.
    if let Some(s) = room.slot(Left, -1.65, 0.84) {
        fare_machine(&s, 0.);
    }
    touch_plan(room, &[(Left, 1.6)]);
    // 26308; 40579.
    if let Some(s) = room.slot(Right, 2.3, 1.) {
        drinks(&s, 0., 0xdfe3e2);
    }
    if let Some(s) = room.slot(Right, 4.7, 1.2) {
        s.doorway(0xdd7430, "화장실");
    }
    // 26180.
    if let Some(s) = room.slot(End, 0., 1.6) {
        notices(&s, 1.6);
    }
}

/// Thin steel over the grey wall of Moraenae Market, with a groove every hand's
/// breadth (33026, 40603, 43966, 43969). Which wall has it is an estimate.
pub fn walls(b: &Batch, id: &str, hall: &Hall, top: f64, runs: &[Vec<[f64; 2]>; 2]) {
    if !ours(b) || id != "I223" {
        return;
    }
    let &Hall { y, right, .. } = hall;
    for &[a, z] in &runs[1] {
        b.sweep(Mat::PAINT, a, z, &[P(right - 0.004, y + 0.14), P(right - 0.004, top)], 0xc3c6c7, 1., 3.2);
        for h in js::upto(y + 0.26, top - 0.04, 0.12) {
            b.sweep(Mat::PAINT, a, z, &[P(right - 0.007, h), P(right - 0.007, h + 0.014)], 0x8d9294, 1., 3.2);
        }
    }
}

/// A frosted pane in a steel frame.
fn glass_door(s: &Spot, u: f64) {
    s.block(Mat::STEEL, [u, 1.1, 0.], [1.2, 2.2, 0.06], 0xaeb2b4);
    s.block(Mat::PAINT, [u, 1.06, 0.06], [1.04, 2.04, 0.012], 0xb9c8c9);
    s.block(Mat::STEEL, [u + 0.4, 1.05, 0.072], [0.03, 0.5, 0.03], 0xd0d3d4);
}
fn name(s: &Spot, u: f64, text: &str) {
    let key = print(s.b, &format!("Incheon 2 room {text}"), 384., 112., 1.05, |p| {
        rect(p, "#2c2a2b", 0., 0., 384., 112.);
        write(p, text, 192., 58., 62., 340., "#fff", 700);
    });
    s.block(Mat::PAINT, [u, 2.34, 0.03], [0.74, 0.22, 0.05], 0x2c2a2b);
    s.face(key, [u, 2.34, 0.086], [0.7, 0.204]);
}
/// Water runs down rough granite in violet light, behind a kerb.
fn cascade(s: &Spot) {
    // The scanned granite is nearly black in these greys, the wall is pale
    // (40629, 33035).
    const GREYS: [u32; 4] = [0xb4b3ae, 0xc2c0ba, 0xa7a5a1, 0xccc9c3];
    for i in 0..6_usize {
        for j in 0..6_usize {
            let (u, h) = ((i as f64 - 2.5) * 0.5, 0.2 + j as f64 * 0.4);
            // The two dark courses are dry.
            let dry = i == 0 || i == 5;
            let out = 0.06 + ((i * 5 + j * 3) % 4) as f64 * 0.012;
            let color = if dry { 0x55585a } else { GREYS[(i * 3 + j * 7) % 4] };
            s.block(Mat::BASE, [u, h, 0.], [0.49, 0.39, out], color);
        }
    }
    for (u, wide, color) in [(-0.7, 0.16, 0xc9a6ee), (-0.2, 0.1, 0xb58ae0), (0.35, 0.2, 0xc9a6ee), (0.8, 0.1, 0xb58ae0)] {
        s.block(Mat::PAINT, [u, 1.25, 0.1], [wide, 2.1, 0.004], color);
        s.block(Mat::LIGHT, [u, 0.5, 0.12], [wide + 0.04, 0.05, 0.05], 0xb469ff);
    }
    // The water in its trough.
    s.block(Mat::BASE, [0., 0.2, 0.62], [3., 0.4, 0.22], 0xb5b2ac);
    for k in [-1., 1.] {
        s.block(Mat::BASE, [k * 1.41, 0.2, 0.], [0.18, 0.4, 0.62], 0xb5b2ac);
    }
    s.block(Mat::GLASS, [0., 0.27, 0.11], [2.64, 0.02, 0.51], 0x5c7480);
}
/// Names on black tiles under a line of gold.
fn honours(s: &Spot) {
    let key = print(s.b, "City Hall honours", 896., 640., 1.05, |p| {
        rect(p, "#efece2", 0., 0., 896., 640.);
        write(p, "명장의 전당", 448., 74., 64., 700., "#a8812c", 700);
        for x in [56., 482.] {
            rect(p, "#2a2c2e", x, 150., 358., 34.);
            for i in 0..6 {
                for j in 0..5 {
                    rect(p, "#23272a", x + f64::from(i) * 60., 200. + f64::from(j) * 70., 56., 66.);
                    if x < 100. && j < 2 {
                        rect(p, "#c4a24a", x + f64::from(i) * 60. + 14., 214. + f64::from(j) * 70., 28., 34.);
                    }
                }
            }
        }
    });
    s.block(Mat::PAINT, [0., 1.45, 0.], [1.8, 1.32, 0.05], 0x4a4540);
    s.face(key, [0., 1.45, 0.056], [1.74, 1.243]);
}
/// Half a disc of small green tiles round the door.
fn mosaic(s: &Spot) {
    const GREENS: [&str; 5] = ["#5f8f63", "#7aa67a", "#4d7a55", "#90b48c", "#6a9a6c"];
    const WIDE: f64 = 3.64;
    const HIGH: f64 = 2.5;
    const FOOT: f64 = 0.13;
    const STRIPS: u32 = 40;
    // Tiles of 5 cm (40599).
    let key = print(s.b, "Moraenae green tiles", 1092., 750., 0.9, |p| {
        rect(p, "#3f5a44", 0., 0., 1092., 750.);
        for i in 0..78_u32 {
            for j in 0..54_u32 {
                let color = GREENS[((i * 7 + j * 3 + i * j) % 5) as usize];
                rect(p, color, f64::from(i) * 14. + 1., f64::from(j) * 14. + 1., 12., 12.);
            }
        }
    });
    let on = |k: u32, top: bool| {
        let t = f64::from(k) / f64::from(STRIPS);
        let arc = HIGH * js::sqrt(js::max(0., 1. - (2. * t - 1.) * (2. * t - 1.)));
        let h = if top { js::max(FOOT, arc) } else { FOOT };
        (s.point((t - 0.5) * WIDE, h, 0.012), [t, h / HIGH])
    };
    for k in 0..STRIPS {
        let [p, q, r, t] = [on(k, false), on(k + 1, false), on(k + 1, true), on(k, true)];
        s.b.quad_uv(key, [p, q, r, t], WHITE);
        s.b.quad_uv(key, [t, r, q, p], WHITE);
    }
}
/// Bare brown branches beside the map, `k` tells the side.
fn branches(s: &Spot, k: f64) {
    // The trunk, the bough that leans over the map, and the twigs.
    let paths: [[f64; 4]; 7] = [
        [1.5, 0.13, 1.5, 1.25],
        [1.5, 0.85, 1.06, 1.08],
        [1.5, 1.25, 1.24, 1.42],
        [1.24, 1.42, 1.02, 2.5],
        [1.5, 1.25, 1.58, 2.5],
        [1.5, 0.95, 1.74, 1.5],
        [1.74, 1.5, 1.8, 2.45],
    ];
    for [u, h, v, w] in paths {
        s.b.rod(Mat::PAINT, s.point(k * u, h, 0.02), s.point(k * v, w, 0.02), 0.026, 0x4a352b, 0.);
    }
}
/// Large panes of colour on the wall between the stairs (26186, 26218, 33016,
/// 33017, 30671, 35482).
fn colours(room: &Room, upper: &Upper) {
    const WIDE: f64 = 0.6;
    const INKS: [u32; 7] = [0x4f9a63, 0xa9c95a, 0xe0883c, 0xd9cdb0, 0x7fb98a, 0xc9d99a, 0xb7a9b8];
    let &Room { b, y, top, a, left, right, .. } = room;
    let s = Spot { b, y, face: Start, at: 0., line: a };
    let n = js::floor((right - left - 0.1) / WIDE);
    let from = (left + right - (n - 1.) * WIDE) / 2.;
    for i in 0..n as usize {
        let x = from + i as f64 * WIDE;
        let clear = |f: &Flight| js::abs(x - f.x) > f.width / 2. + WIDE / 2. + 0.12;
        if !upper.hall.flights.iter().all(clear) {
            continue;
        }
        let rows = js::floor((top - y - 0.14) / 0.42);
        let tall = (top - y - 0.14) / rows;
        for j in 0..rows as usize {
            // Two neighbours now and then have one colour, as on site.
            let ink = INKS[(i / 2 * 5 + j * 3 + (i + j) % 3) % 7];
            let s = Spot { at: x, ..s };
            s.block(Mat::PAINT, [0., 0.14 + (j as f64 + 0.5) * tall, 0.], [WIDE - 0.012, tall - 0.012, 0.01], ink);
        }
    }
}
/// Rings of white light round the head of every column (25596, 26218, 33016,
/// 35482).
fn halos(room: &Room, upper: &Upper) {
    let &Room { b, top, left, right, .. } = room;
    for &[d, x, r, _] in upper.posts.iter().filter(|p| p[2] > 0.) {
        let room = js::min(x - left, right - x) - 0.1;
        for (reach, key, ink) in [(0.45, Mat::LIGHT, 0xf6f8ff), (0.85, Mat::PAINT, 0xd9dcdc), (1.2, Mat::LIGHT, 0xf6f8ff)] {
            if r + reach < room {
                b.hoop(key, d, x, top - 0.12, r + reach, 0.07, ink);
            }
        }
    }
}

/// The floor before the screen doors. Photographs of the platforms show grey
/// marks beside every door, behind the outer triangles: a strip with the words
/// for the safety line, a thick line that runs off the edge and turns outward,
/// and an arrow to the door.
#[rustfmt::skip]
fn queue_marks(id: &str) -> bool {
    matches!(
        id,
        // 40734; 30722, 40727; 40690; 40684; 40675; 40668; 38263; 40661.
        "I202" | "I203" | "I208" | "I209" | "I211" | "I212" | "I213" | "I214"
        // 40652; 40646; 40638; 35785; 40631; 40623; 43179, 43182; 6498, 40605; 40590.
            | "I215" | "I216" | "I217" | "I218" | "I219" | "I220" | "I221" | "I223" | "I225"
    )
}
/// `doors` are the middles of the doors, `edge` the edge of the platform and
/// `s` the way from it to the wall.
#[allow(clippy::too_many_arguments)]
pub fn safety_line(b: &Batch, id: &str, doors: &[f64], edge: f64, s: f64, f: f64, width: f64, y: f64) {
    if !ours(b) {
        return;
    }
    // The stations above the ground have no triangles from station.rs
    // (40734, 40690, 40581).
    if matches!(id, "I202" | "I208" | "I226") {
        doorway_marks(b, doors, edge, s, f, width, y, Doors::Arrows, false, color(TACTILE_TINT), false, None, None, false);
    }
    if !queue_marks(id) {
        return;
    }
    const GREY: u32 = 0x5b5e60;
    // Top of the sheet, above the stone and below the triangles.
    const TOP: f64 = 0.018;
    const THIN: f64 = 0.008;
    let words = print(b, "Incheon 2 safety line", 512., 128., 1., |p| {
        rect(p, "#5b5e60", 0., 0., 512., 128.);
        write(p, "안전선", 118., 66., 66., 200., "#e9ebea", 700);
        write(p, "Safety Line", 356., 68., 48., 280., "#e9ebea", 500);
    });
    let at = |u: f64| edge + s * u;
    for &door in doors {
        for o in [-1., 1.] {
            // The outer triangles stand there as well.
            let d = door + o * (width / 2. - 0.14);
            // From (t, u) to (v, w): away from the door, and off the edge.
            let line = |[t, u]: [f64; 2], [v, w]: [f64; 2], wide: f64, up: f64| {
                let (t, v) = (o * t, o * v);
                let long = js::hypot(&[v - t, w - u]) + wide * 0.4;
                let turn = js::atan2(-s * (w - u), v - t);
                let mid = f + TOP - THIN / 2. + up;
                b.box_r(Mat::PAINT, d + (t + v) / 2., at((u + w) / 2.), mid, wide, THIN, long, GREY, turn, 0., 0.);
            };
            b.box_(Mat::PAINT, d, at(0.838), f + TOP - THIN / 2., 0.076, THIN, 0.28, GREY);
            // To be read from the platform, facing the train.
            b.face(words, d, at(0.838), f + TOP + 0.002, 0.27, 0.0675, s * HALF, WHITE, -HALF);
            line([-0.107, 0.876], [-0.107, 1.12], 0.066, 0.);
            line([-0.107, 1.12], [0.12, 1.38], 0.066, 0.001);
            line([0.12, 1.15], [0., 0.98], 0.036, 0.);
            line([-0.012, 0.965], [0.115, 0.965], 0.036, 0.001);
            line([-0.012, 0.965], [-0.012, 1.09], 0.036, 0.002);
        }
    }
}
