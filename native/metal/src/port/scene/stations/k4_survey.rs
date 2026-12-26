//! What photographs of Line 4 between Jinjeop and Ssangmun show beyond the
//! shared parts: the roofs of the exits on the Jinjeop extension, things along
//! the walls of the ticket halls and the machines on the open platforms.
//! Colours and kinds of things are read off the photographs named at each
//! piece. Places and sizes are estimates. Words, signs and pictures are our own.
use super::canopies::vendors;
use super::exit_form::{Site, TINTED};
use super::hall_crown::{Crown, crown_oval};
use super::hall_fittings::print;
use super::hall_garden::{Garden, hall_garden};
use super::k1n_survey::{Face, Room as Walls, Spot};
use super::line2_halls::Upper;
use super::nine_ceiling::Room;
use crate::canvas::hex;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::exit_shape::{Corner, panes, prism};
use crate::scene::geometry::*;
use crate::scene::subway_entrances::Entrance;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Roof {
    /// Byeollaebyeolgaram.
    Gold,
    /// Onam.
    Granite,
    /// Jinjeop.
    Leaning,
    /// Exit 10 of Nowon.
    Dark,
}
fn roof_of(station: &str, exit: &str) -> Option<Roof> {
    Some(match (station, exit) {
        ("별내별가람", "1" | "2" | "3" | "4") => Roof::Gold,
        ("오남", "1" | "2" | "3") => Roof::Granite,
        // Exits 5 and 6 have no photograph. They are taken to be like 3 and 4.
        ("진접", "3" | "4" | "5" | "6") => Roof::Leaning,
        ("노원", "10") => Roof::Dark,
        _ => return None,
    })
}
/// Whether the exit brings a roof from here, see `own_hood` in line2_mouths.rs.
pub fn own(e: &Entrance) -> bool {
    !WEB_LOOK && roof_of(e.station, e.exit).is_some()
}
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    match roof_of(e.station, e.exit) {
        Some(Roof::Gold) => gold(b, e, s),
        Some(Roof::Granite) => granite(b, e, s),
        Some(Roof::Leaning) => leaning(b, e, s),
        Some(Roof::Dark) => dark(b, e, s),
        None => {}
    }
}

/// A level rectangle at height `h`.
fn flat([u0, u1]: [f64; 2], [v0, v1]: [f64; 2], h: f64) -> [Corner; 4] {
    [[u0, h, v0], [u1, h, v0], [u1, h, v1], [u0, h, v1]]
}
/// The name on a dark board that hangs across the mouth, facing the street.
pub(super) fn board(b: &Batch, e: &Entrance, s: &Site, [h, v]: [f64; 2], width: f64) {
    const HIGH: f64 = 0.3;
    let key = print(b, &format!("Seoul exit {}", e.node), 1024., js::round(1024. * HIGH / width), 0.92, |p| {
        let mid = 512. * HIGH / width;
        rect(p, "#33363a", 0., 0., 1024., mid * 2.);
        write(p, e.station, 430., mid, 64., 330., "#f8f7ee", 700);
        write(p, e.en, 720., mid, 28., 230., "#f8f7ee", 600);
        write(p, e.exit, 950., mid, 70., 90., "#ffca34", 700);
    });
    (s.block)(Mat::RUBBER, 0., h, v, width + 0.05, HIGH + 0.05, 0.1, 0x303336);
    (s.block)(key, 0., h, v - 0.054, width, HIGH, 0.008, 0xffffff);
}
/// Bays of glass between bars, along the roof from `from` to `to`.
pub(super) fn glazed(b: &Batch, s: &Site, half: f64, [from, to]: [f64; 2], bays: usize, top: &dyn Fn(f64) -> f64, bar: u32, thick: f64) {
    let line = |i: usize| from + (to - from) * i as f64 / bays as f64;
    let at = |u: f64, i: usize, up: f64| (s.point)(u, top(line(i)) + up, line(i));
    for i in 0..=bays {
        b.rod(Mat::PAINT, at(-half, i, 0.), at(half, i, 0.), thick, bar, 0.);
        if i == bays {
            continue;
        }
        super::k7_survey::both(b, TINTED, [at(-half, i, 0.05), at(-half, i + 1, 0.05), at(half, i + 1, 0.05), at(half, i, 0.05)], 0xc9d4d3);
        for u in [-half, 0., half] {
            b.rod(Mat::PAINT, at(u, i, 0.), at(u, i + 1, 0.), thick, bar, 0.);
        }
    }
}

/// A thick sheet of gold metal on two broad piers. It juts out and widens over
/// the street, and behind it a glass roof bends down with the stairs (18561,
/// 30264, 32441; 23789; 23533, 24605; 23790).
fn gold(b: &Batch, e: &Entrance, s: &Site) {
    const GOLD: u32 = 0xc4b071;
    const SOFFIT: u32 = 0xa79a6d;
    let (front, back) = (-e.length / 2., e.length / 2.);
    let half = e.width / 2.;
    let edge = half - 0.13;
    let out = js::max(0., js::min(1.1, e.apron[2] - 0.3));
    let flare = js::max(0., js::min(0.32, js::min(e.apron[0], e.apron[1]) - 0.1));
    let (tip, root) = (front - out, front + 1.25);
    let (high, low) = (3.55, 3.2);
    let wide = half + flare;
    for side in [-1., 1.] {
        let across = |a: f64, z: f64| [js::min(side * a, side * z), js::max(side * a, side * z)];
        prism(
            b,
            s,
            Mat::PAINT,
            flat(across(half + 0.02, half - 0.26), [front + 0.05, front + 1.05], 0.),
            flat(across(wide, wide - 0.3), [tip + 0.25, root], low + 0.1),
            GOLD,
        );
        // A line of light inside either pier.
        b.rod(Mat::LAMP, (s.point)(side * (half - 0.29), 0.3, front + 0.55), (s.point)(side * (wide - 0.34), low, front + 0.35), 0.025, 0xfff6dc, 0.);
    }
    let cross = |h0: f64, h1: f64, v: f64, half: f64| -> [Corner; 4] { [[-half, h0, v], [half, h0, v], [half, h1, v], [-half, h1, v]] };
    prism(b, s, Mat::PAINT, cross(high, high + 0.32, tip, wide), cross(low, low + 0.42, root, wide - 0.06), GOLD);
    b.quad(
        Mat::PAINT,
        (s.point)(-wide + 0.05, high - 0.012, tip + 0.06),
        (s.point)(wide - 0.05, high - 0.012, tip + 0.06),
        (s.point)(wide - 0.1, low - 0.012, root),
        (s.point)(-wide + 0.1, low - 0.012, root),
        SOFFIT,
        1.,
    );
    let top = |v: f64| {
        let t = js::max(0., js::min(1., (v - root) / (back - root)));
        low + 0.2 - (low - 1.05) * js::pow(t, 1.9)
    };
    glazed(b, s, half - 0.02, [root, back - 0.05], 6, &top, GOLD, 0.05);
    for side in [-1., 1.] {
        panes(b, s, side * edge, root, back, &|v| top(v) - 0.04, GOLD);
        // The broad edge of the sheet runs down on both sides.
        const PARTS: usize = 8;
        let at = |i: usize| root + (back - root) * i as f64 / PARTS as f64;
        for i in 0..PARTS {
            let [p, q] = [at(i), at(i + 1)];
            let rim = |v: f64| -> [Corner; 4] {
                let (l, r) = (js::min(side * (half + 0.04), side * (half - 0.1)), js::max(side * (half + 0.04), side * (half - 0.1)));
                [[l, top(v) - 0.12, v], [r, top(v) - 0.12, v], [r, top(v) + 0.14, v], [l, top(v) + 0.14, v]]
            };
            prism(b, s, Mat::PAINT, rim(p), rim(q), GOLD);
        }
    }
    board(b, e, s, [2.72, front + 0.45], e.width - 0.75);
}

/// A square gate of red-brown granite on pale stone before a glass box in a
/// black frame. A yellow sheet rises to a point at its far end (18560, 23788,
/// 45380, 45383, 45385, 45386, 45392, 45393, 4678).
fn granite(b: &Batch, e: &Entrance, s: &Site) {
    const RED: u32 = 0x8a5a54;
    const PALE: u32 = 0xa9aaa8;
    const BLACK: u32 = 0x2f3235;
    let (point, block) = (s.point, s.block);
    let (front, back) = (-e.length / 2., e.length / 2.);
    let half = e.width / 2.;
    let edge = half - 0.13;
    let (top, deep) = (3.35, 0.62);
    let mid = front + deep / 2. - 0.05;
    for side in [-1., 1.] {
        let u = side * (half - 0.12);
        block(Mat::BASE, u, 0.28, mid, 0.56, 0.56, deep + 0.08, PALE);
        block(Mat::BASE, u, (0.56 + top) / 2., mid, 0.46, top - 0.56, deep, RED);
        // Joints of the slabs.
        for h in [1.35, 2.15] {
            block(Mat::RUBBER, u, h, mid, 0.466, 0.012, deep + 0.006, 0x4a302d);
        }
        // The low wall under the glass.
        block(Mat::BASE, side * (half - 0.03), 0.26, (front + deep + back) / 2., 0.14, 0.52, back - front - deep, PALE);
    }
    block(Mat::BASE, 0., top - 0.25, mid, e.width - 0.7, 0.5, deep, RED);
    for u in [-0.6, 0.6] {
        block(Mat::RUBBER, u, top - 0.25, mid, 0.012, 0.506, deep + 0.006, 0x4a302d);
    }
    let from = front + deep;
    let roof = top - 0.3;
    glazed(b, s, edge, [from, back - 0.05], 6, &|_| roof, BLACK, 0.06);
    for side in [-1., 1.] {
        panes(b, s, side * edge, from, back, &|_| roof, BLACK);
    }
    // On the left of somebody who walks in (23788, 45383).
    let u = half + 0.03;
    let long = js::min(2.9, e.length * 0.4);
    let sheet = |u: f64| -> [Corner; 4] { [[u, 0.54, back], [u, 0.54, back - long], [u, 0.6, back - long], [u, top + 0.75, back]] };
    prism(b, s, Mat::PAINT, sheet(u), sheet(u + 0.07), 0xb9a21f);
    b.quad(
        Mat::GLASS,
        point(-edge, 1.05, back - 0.05),
        point(edge, 1.05, back - 0.05),
        point(edge, roof, back - 0.05),
        point(-edge, roof, back - 0.05),
        0xa9c4c4,
        1.,
    );
    board(b, e, s, [2.5, front + deep + 0.35], e.width - 0.85);
}

/// Two broad dark grey piers that lean outwards under a thick pale edge, and a
/// glass roof in white bars that falls with the stairs (18559, 23785).
fn leaning(b: &Batch, e: &Entrance, s: &Site) {
    const PIER: u32 = 0x5d6061;
    const EDGE: u32 = 0x9c9e99;
    const BAR: u32 = 0xe4e6e3;
    let (front, back) = (-e.length / 2., e.length / 2.);
    let half = e.width / 2.;
    let edge = half - 0.13;
    let out = js::max(0., js::min(0.55, e.apron[2] - 0.3));
    let flare = js::max(0., js::min(0.34, js::min(e.apron[0], e.apron[1]) - 0.1));
    let (tip, root) = (front - out, front + 0.8);
    let low = 3.02;
    for side in [-1., 1.] {
        let across = |a: f64, z: f64| [js::min(side * a, side * z), js::max(side * a, side * z)];
        prism(
            b,
            s,
            Mat::PAINT,
            flat(across(half + 0.02, half - 0.22), [front + 0.1, front + 0.75], 0.),
            flat(across(half + flare, half + flare - 0.36), [tip + 0.12, root - 0.05], low + 0.04),
            PIER,
        );
    }
    let wide = half + flare + 0.12;
    let section = |v: f64, h0: f64, h1: f64| -> [Corner; 4] { [[-wide, h0, v], [wide, h0, v], [wide, h1, v], [-wide, h1, v]] };
    prism(b, s, Mat::PAINT, section(tip, low + 0.1, low + 0.42), section(root, low, low + 0.42), EDGE);
    for u in [-0.9, 0., 0.9] {
        (s.block)(Mat::RUBBER, u, low + 0.26, tip - 0.002, 0.014, 0.31, 0.006, 0x6d6f6c);
    }
    let top = |v: f64| {
        let t = js::max(0., js::min(1., (v - root) / (back - root)));
        low + 0.22 - 1.55 * js::pow(t, 1.25)
    };
    glazed(b, s, half - 0.04, [root, back - 0.05], 7, &top, BAR, 0.05);
    for side in [-1., 1.] {
        panes(b, s, side * edge, root, back, &|v| top(v) - 0.04, BAR);
    }
    board(b, e, s, [2.55, front + 0.5], e.width - 0.7);
}

/// A dark grey box over the mouth between cream walls (41228).
fn dark(b: &Batch, e: &Entrance, s: &Site) {
    const GREY: u32 = 0x55565a;
    const CREAM: u32 = 0xd8ccae;
    let block = s.block;
    let (front, back) = (-e.length / 2., e.length / 2.);
    let half = e.width / 2.;
    let out = js::max(0., js::min(0.9, e.apron[2] - 0.3));
    let under = 2.95;
    let long = back - front;
    for side in [-1., 1.] {
        block(Mat::BASE, side * (half - 0.1), (1.07 + under) / 2., 0., 0.18, under - 1.07, long, CREAM);
        block(Mat::PAINT, side * (half - 0.1), under / 2., front + 0.12, 0.22, under, 0.28, GREY);
    }
    block(Mat::PAINT, 0., under + 0.3, (front - out + back) / 2., e.width + 0.1, 0.6, long + out, GREY);
    // A plain front view of a train on the edge.
    let v = front - out - 0.004;
    block(Mat::PAINT, 0., under + 0.3, v, 0.24, 0.26, 0.008, 0xeeeeea);
    block(Mat::RUBBER, 0., under + 0.33, v - 0.005, 0.14, 0.13, 0.008, 0x2b2d30);
    block(Mat::LAMP, 0., under - 0.012, front - out / 2., 0.9, 0.02, 0.1, 0xfff6e4);
    board(b, e, s, [under - 0.22, front + 0.32], e.width - 0.6);
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper, room: &Room) {
    if WEB_LOOK || !b.course.line.code.starts_with("K4") || !matches!(id, "405" | "406" | "408" | "409" | "410") {
        return;
    }
    // Those of Buramsan and Sanggye lie under the platforms, between windows.
    if (upper.hall.windows.is_some() || upper.hall.doors) && !matches!(id, "409" | "410") {
        return;
    }
    let mut walls = Walls::new(b, upper);
    match id {
        "405" => {
            // At the end of the wall, past the bed of shrubs.
            if let Some(s) = walls.slot(Face::Left, 15.9, 2.5) {
                script(b, &s);
            }
            court(b, upper, room);
        }
        "406" => {
            if let Some(s) = walls.slot(Face::Right, 2.7, 3.7) {
                toilets(b, &s);
            }
            rings(b, upper);
            coloured_glass(b, upper);
        }
        // 39370.
        "408" => {
            if let Some(s) = walls.slot(Face::Right, 2.7, 3.7) {
                toilets(b, &s);
            }
        }
        "409" => {
            if let Some(s) = walls.slot(Face::Right, 2.7, 2.8) {
                service_desk(b, &s);
            }
            // 36034. On the end wall, clear of the windows.
            if let Some(s) = walls.slot(Face::End, 0., 2.8) {
                s.shop(2.8, "#3a3532", "빵집", 0x3a3532);
            }
        }
        _ => {
            if let Some(s) = walls.slot(Face::Right, 2.7, 2.6) {
                round_desk(b, &s);
            }
            // 36019.
            if let Some(s) = walls.slot(Face::Left, 12.4, 0.84) {
                s.cabinet(0x1a78b8, "#1d4f94", "현금 인출기");
            }
            // Both on the end wall, clear of the windows.
            if let Some(s) = walls.slot(Face::End, -3., 1.6) {
                photo_booth(b, &s);
            }
            if let Some(s) = walls.slot(Face::End, 3., 1.8) {
                grey_lockers(&s);
            }
            // 36020.
            if let Some(s) = walls.slot(Face::End, 0., 0.9) {
                s.phone(-0.22, 0xa9afb1);
                s.phone(0.22, 0xa9afb1);
            }
        }
    }
}

/// Jinjeop: slabs of dark stone with pale old letters cut into them (37049,
/// 37050). The strokes here are made up and spell nothing.
fn script(b: &Batch, s: &Spot) {
    let key = print(b, "Jinjeop cut letters", 960., 896., 0.9, |p| {
        rect(p, "#4d5355", 0., 0., 960., 896.);
        let rng = random(37049.);
        for col in 0..6 {
            for row in 0..5 {
                let (x, y) = (f64::from(col) * 160., f64::from(row) * 179.2);
                rect(p, ["#565c5e", "#4a5052", "#515759"][(col * 2 + row * 5) as usize % 3], x + 2., y + 2., 156., 175.);
                // Slabs without a letter, in no order.
                if (col * 3 + row * 7) % 5 == 1 {
                    continue;
                }
                p.set_stroke_style(hex(0xd9dbd6));
                p.set_line_width(7.);
                for k in 0..4 {
                    let (cx, cy) = (x + 50. + rng.next() * 60., y + 46. + f64::from(k) * 28.);
                    p.begin_path();
                    if (k + col + row) % 2 == 0 {
                        let from = rng.next() * PI;
                        p.arc(cx, cy, 14. + rng.next() * 16., from, from + PI * (0.8 + rng.next() * 0.7));
                    } else {
                        p.move_to(cx - 26., cy - 8. + rng.next() * 16.);
                        p.line_to(cx + 26., cy - 8. + rng.next() * 16.);
                        p.line_to(cx + 12. - rng.next() * 30., cy + 30.);
                    }
                    p.stroke();
                }
            }
        }
    });
    s.block(Mat::PAINT, [0., 1.36, 0.], [2.5, 2.44, 0.07], 0x3f4446);
    s.face(key, [0., 1.36, 0.076], [2.46, 2.3]);
}
/// Jinjeop: a winding bed of shrubs with a bench before it (37047, 34305) and
/// broad dark arcs in the floor round the foot of the white column (34305,
/// 23526).
fn court(b: &Batch, upper: &Upper, room: &Room) {
    let hall = upper.hall;
    let &Room { left, right, gate, z, y, lane, .. } = room;
    let clear = |d: f64, x: f64, half: [f64; 2]| {
        js::abs(x - lane) > half[1] + 0.5 && upper.posts.iter().all(|p| js::abs(p[0] - d) > half[0] + p[2] || js::abs(p[1] - x) > half[1] + p[2])
    };
    let bed = [gate + 10.8, left + 0.55];
    if z - gate > 14.6 && clear(bed[0], bed[1], [3.6, 0.55]) {
        hall_garden(b, hall, Garden::Curb, 37047.);
        let [d, x] = [gate + 9., left + 1.55];
        if clear(d, x, [0.9, 0.3]) {
            b.box_(Mat::PAINT, d, x, y + 0.44, 0.42, 0.05, 1.6, 0xb98a5e);
            for o in [-0.78, 0.78] {
                b.box_(Mat::STEEL, d + o, x, y + 0.21, 0.42, 0.42, 0.05, 0xa9aeb0);
                b.box_(Mat::STEEL, d + o, x, y + 0.62, 0.4, 0.04, 0.05, 0xa9aeb0);
            }
        }
    }
    // The column of `tree_dome`, which begins 3.2 m outside the gates.
    let from = gate + 3.2;
    let mid = (left + right) / 2.;
    let x0 = if js::abs(mid - lane) < 1. { lane + if lane > mid { -1.2 } else { 1.2 } } else { mid };
    let d0 = (from + z) / 2.;
    for (near, far) in [(0.75, 0.92), (2.3, 2.65), (4.1, 4.45)] {
        arc(b, [d0, x0, y + 0.0062], [near, far], 0x74787a, &|d, x| d > from && d < z - 0.6 && x > left + 1.2 && x < right - 0.2);
    }
}
/// A flat ring in the floor, where `on` allows it.
fn arc(b: &Batch, [d, x, y]: [f64; 3], [near, far]: [f64; 2], color: u32, on: &dyn Fn(f64, f64) -> bool) {
    const PARTS: usize = 48;
    let at = |i: usize, r: f64| {
        let t = PI * 2. * i as f64 / PARTS as f64;
        [d + js::cos(t) * r, x + js::sin(t) * r]
    };
    for i in 0..PARTS {
        let ends = [at(i, near), at(i + 1, near), at(i + 1, far), at(i, far)];
        if ends.iter().all(|p| on(p[0], p[1])) {
            let [p, q, r, s] = ends.map(|p| b.coord(p[0], p[1], y));
            b.quad(Mat::BASE, p, q, r, s, color, 1.);
        }
    }
}
/// Onam: dark rings in the floor below the hanging disc (45370, 45365).
fn rings(b: &Batch, upper: &Upper) {
    let hall = upper.hall;
    let o = crown_oval(Crown::Bloom, hall.gate, hall.z, hall.left, hall.right);
    let free = |d: f64, x: f64| d > hall.gate + 1.4 && d < hall.z - 0.6 && x > hall.left + 0.45 && x < hall.right - 0.45;
    for (near, far) in [(0.35, 0.6), (0.95, 1.25), (1.6, 1.95)] {
        arc(b, [o.d, o.x, hall.y + 0.0062], [near, far], 0x7f7d79, &free);
    }
}
/// Onam: a wall of small panes in many colours behind a black frame (23529,
/// 32446, 45368, 45369, 45372, 45373, 45374). It hangs on the wall behind the
/// stairs. The order of the colours is random.
fn coloured_glass(b: &Batch, upper: &Upper) {
    let hall = upper.hall;
    let room = hall.right - hall.left;
    if hall.rear.is_some() || room < 5. || upper.top - hall.y < 2.7 {
        return;
    }
    let key = print(b, "Onam coloured panes", 960., 560., 1.1, |p| {
        const TONES: [&str; 12] =
            ["#b3222c", "#2a3f9c", "#3f9fd0", "#2f8f58", "#d8cf3a", "#e9ecec", "#6b3a94", "#c2408f", "#1c2340", "#8fd0dc", "#d9762c", "#7a1f2a"];
        let rng = random(45374.);
        for col in 0..12 {
            for row in 0..14 {
                let (x, y) = (f64::from(col) * 80., f64::from(row) * 40.);
                let mut h = 0.;
                while h < 40. {
                    let tall = js::min(40. - h, 6. + rng.next() * 18.);
                    rect(p, TONES[(rng.next() * 12.) as usize % 12], x, y + h, 80., tall);
                    h += tall;
                }
                rect(p, "#20242a", x, y, 80., 1.5);
                rect(p, "#20242a", x, y, 1.5, 40.);
            }
        }
    });
    let wide = js::min(3.6, room - 1.2);
    let (x, h) = ((hall.left + hall.right) / 2., hall.y + 1.5);
    b.box_(Mat::PAINT, hall.a + 0.03, x, h, wide + 0.12, 2.22, 0.06, 0x26282b);
    b.face(key, hall.a + 0.066, x, h, wide, 2.1, PI, WHITE, 0.);
}
/// The toilets of the Jinjeop extension: a red and a blue sheet as high as a
/// door between both ways in (39377, 45365, 45371; 39370).
fn toilets(b: &Batch, s: &Spot) {
    for (side, tone, name, word) in [(-1., "#b8242f", "women", "여자화장실"), (1., "#4a86d0", "men", "남자화장실")] {
        let key = print(b, &format!("Jinjeop line toilet {name}"), 192., 608., 1., |p| {
            rect(p, tone, 0., 0., 192., 608.);
            // An arrow towards the way in.
            rect(p, "#fff", 56., 82., 80., 9.);
            p.set_stroke_style(hex(0xffffff));
            p.set_line_width(9.);
            p.begin_path();
            let (tip, back) = (96. + side * 42., 96. + side * 14.);
            p.move_to(back, 58.);
            p.line_to(tip, 86.);
            p.line_to(back, 114.);
            p.stroke();
            // A plain figure.
            p.set_fill_style(hex(0xffffff));
            p.begin_path();
            p.arc(96., 196., 19., 0., PI * 2.);
            p.fill();
            let hem = if side < 0. { 44. } else { 25. };
            p.begin_path();
            p.move_to(74., 222.);
            p.line_to(118., 222.);
            p.line_to(96. + hem, 312.);
            p.line_to(96. - hem, 312.);
            p.fill();
            rect(p, "#fff", 77., 308., 15., 62.);
            rect(p, "#fff", 100., 308., 15., 62.);
            write(p, word, 96., 430., 30., 170., "#fff", 700);
        });
        s.block(Mat::PAINT, [side * 0.46, 1.1, 0.], [0.62, 1.94, 0.012], 0xe9e9e4);
        s.face(key, [side * 0.46, 1.1, 0.018], [0.6, 1.9]);
        // The way in, shown as a grey recess.
        s.block(Mat::BASE, [side * 1.38, 1.08, 0.], [0.84, 2.16, 0.01], 0x787c7e);
        for (u, h, wide, high) in [(0.93, 1.1, 0.06, 2.2), (1.83, 1.1, 0.06, 2.2), (1.38, 2.2, 0.96, 0.06)] {
            s.block(Mat::STEEL, [side * u, h, 0.], [wide, high, 0.05], 0xb4b8b9);
        }
    }
}
/// Buramsan: the desk under a pale head, green glass over speckled pink stone
/// (36037).
fn service_desk(b: &Batch, s: &Spot) {
    let title = print(b, "Buramsan service desk", 1024., 144., 1., |p| {
        rect(p, "#d9c6a4", 0., 0., 1024., 144.);
        write(p, "고객 안내", 380., 74., 84., 460., "#6a6e70", 700);
        write(p, "Information", 760., 76., 46., 320., "#a78b4c", 700);
    });
    s.block(Mat::BASE, [0., 0.46, 0.], [2.7, 0.92, 0.5], 0xa9826c);
    s.block(Mat::PAINT, [0., 0.96, 0.], [2.76, 0.08, 0.62], 0x2a2b2d);
    s.block(TINTED, [0., 1.54, 0.4], [2.6, 1.08, 0.012], 0x9fb9ac);
    for u in [-1.32, -0.44, 0.44, 1.32] {
        s.block(Mat::STEEL, [u, 1.54, 0.38], [0.05, 1.08, 0.05], 0xb9bdbd);
    }
    s.block(Mat::PAINT, [0., 2.28, 0.], [2.76, 0.42, 0.6], 0xd9c6a4);
    s.face(title, [0., 2.28, 0.606], [2.6, 0.366]);
}
/// Sanggye: a round desk of pale boards and glass between white rims (36023).
fn round_desk(b: &Batch, s: &Spot) {
    const PARTS: usize = 10;
    const DEEP: f64 = 1.35;
    let at = |i: usize, k: f64, h: f64| {
        let t = PI * i as f64 / PARTS as f64;
        s.point(-js::cos(t) * 1.2 * k, h, js::sin(t) * DEEP * k)
    };
    for i in 0..PARTS {
        let strip = |key: Mat, k: f64, low: f64, high: f64, color: u32| {
            b.quad(key, at(i, k, low), at(i + 1, k, low), at(i + 1, k, high), at(i, k, high), color, 1.);
        };
        strip(Mat::PAINT, 1.04, 0., 0.12, 0xeceeec);
        strip(Mat::PAINT, 1., 0.12, 1., 0xbca596);
        strip(Mat::GLASS, 1., 1., 2.12, 0xd3dfe0);
        strip(Mat::PAINT, 1.04, 2.12, 2.42, 0xeceeec);
        for (h, color) in [(0.12, 0xeceeec), (1., 0xd9dcda), (2.12, 0xeceeec), (2.42, 0xeceeec)] {
            let hub = s.point(0., h, 0.);
            b.quad(Mat::PAINT, at(i, 1.04, h), at(i + 1, 1.04, h), hub, hub, color, 1.);
        }
    }
    let title = print(b, "Sanggye round desk", 512., 128., 1., |p| {
        rect(p, "#eceeec", 0., 0., 512., 128.);
        rect(p, "#4aa3d8", 40., 34., 110., 60.);
        write(p, "410", 95., 66., 44., 100., "#fff", 700);
        write(p, "안내", 310., 66., 66., 260., "#2f4f7c", 700);
    });
    s.face(title, [0., 2.27, DEEP * 1.04 + 0.01], [0.9, 0.225]);
}
/// Sanggye: a white booth for photographs with a dark curtain (36028).
pub(super) fn photo_booth(b: &Batch, s: &Spot) {
    let side = print(b, "Sanggye photo booth", 256., 640., 1., |p| {
        rect(p, "#4f97c4", 0., 0., 256., 640.);
        write(p, "즉석 사진", 128., 70., 50., 230., "#c8402f", 700);
        for i in 0..8 {
            let (x, y) = (28. + f64::from(i % 2) * 106., 130. + f64::from(i / 2) * 120.);
            rect(p, "#eef2f2", x, y, 92., 98.);
            p.set_fill_style(hex(0xb58a72));
            p.begin_path();
            p.arc(x + 46., y + 42., 20., 0., PI * 2.);
            p.fill();
            rect(p, "#3d4a5c", x + 18., y + 66., 56., 30.);
        }
    });
    s.block(Mat::PAINT, [-0.49, 0.99, 0.], [0.58, 1.94, 0.76], 0xe9ebeb);
    s.face(side, [-0.49, 1.2, 0.766], [0.46, 1.15]);
    s.block(Mat::PAINT, [0.66, 0.99, 0.], [0.24, 1.94, 0.76], 0xe9ebeb);
    s.block(Mat::PAINT, [0.17, 0.99, 0.], [0.74, 1.94, 0.05], 0xd5d8d8);
    s.block(Mat::PAINT, [0.17, 1.92, 0.05], [0.74, 0.08, 0.71], 0xe9ebeb);
    s.block(Mat::PAINT, [0.17, 0.05, 0.05], [0.74, 0.1, 0.71], 0x4a4d50);
    s.block(Mat::BASE, [0.17, 1.35, 0.7], [0.72, 1.06, 0.03], 0x23262e);
    s.block(Mat::STEEL, [0.17, 0.5, 0.2], [0.34, 0.05, 0.34], 0x9a9fa1);
    s.block(Mat::STEEL, [0.17, 0.28, 0.34], [0.06, 0.4, 0.06], 0x9a9fa1);
}
/// Sanggye: grey lockers in a dark case (36027).
pub(super) fn grey_lockers(s: &Spot) {
    s.block(Mat::PAINT, [0., 0.96, 0.], [1.76, 1.92, 0.5], 0x2b2d30);
    for col in 0..4 {
        for row in 0..4 {
            let (u, h) = ((f64::from(col) - 1.5) * 0.43, 0.32 + f64::from(row) * 0.45);
            s.block(Mat::PAINT, [u, h, 0.5], [0.4, 0.42, 0.02], 0xc3c8ca);
            s.block(Mat::RUBBER, [u + 0.15, h, 0.52], [0.05, 0.09, 0.012], 0x2c5fa8);
        }
    }
}

/// Machines before the wall of the open platforms: a blue cabinet beside a
/// white drink machine (36040 Buramsan, 36031 Sanggye, there with a yellow one)
/// and a green machine at Nowon (27919). `i` counts the bays, `at` is the
/// middle of this one, of the platform and its floor. Whether they stand here.
pub fn machines(b: &Batch, (route, id): (&str, &str), [i, bays]: [f64; 2], at: [f64; 3], fence: f64, wide: f64) -> bool {
    if WEB_LOOK || route != "K4" || fence == 0. || i != bays - 8. {
        return false;
    }
    let (paint, cabinet): (&[u32], bool) = match id {
        "409" => (&[0x1d3aa6, 0xe6e9ea], true),
        // White, blue and yellow from the left of whoever faces them (36031). The
        // bit above the colour marks the blue one as the cupboard, see `vendors`.
        "410" if fence * b.layout_sign(at[0]) > 0. => (&[0xd99a2b, 0x0100_0000 | 0x2f86bd, 0xe6e9ea], false),
        "410" => (&[0xe6e9ea, 0x0100_0000 | 0x2f86bd, 0xd99a2b], false),
        "411" => (&[0x2f7d4b], false),
        _ => return false,
    };
    let [d, center, floor] = at;
    // One alone stands half a step before the place it is given.
    let shift = if paint.len() == 1 { 0.62 } else { 0. };
    vendors(b, d + shift, center + fence * (wide * 0.5 - 0.6), floor, -fence, paint, cabinet);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roofs_belong_to_exits_of_the_file() {
        for (station, exits, roof) in [
            ("별내별가람", &["1", "2", "3", "4"][..], Roof::Gold),
            ("오남", &["1", "2", "3"][..], Roof::Granite),
            ("진접", &["3", "4", "5", "6"][..], Roof::Leaning),
            ("노원", &["10"][..], Roof::Dark),
        ] {
            for exit in exits {
                assert_eq!(roof_of(station, exit), Some(roof));
                assert!(crate::scene::subway_entrances::entrances().any(|e| e.station == station && e.exit == *exit));
            }
        }
        // The glass shell of exit 2 of Jinjeop stays.
        assert_eq!(roof_of("진접", "2"), None);
    }
}
