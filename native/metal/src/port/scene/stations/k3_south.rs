//! Line 3 from Geumho to Yangjae, read station by station from the photographs
//! named at each piece: book machines, benches and the working deck of three
//! halls, the diamonds of Nambu Bus Terminal, a mosaic at Yangjae, tiles beside
//! the stairs, and the slatted house over exit 6 of Apgujeong. Sizes and places
//! are estimates. Pictures are our own.
use super::exit_form::Site;
use super::hall_fittings::print;
use super::k3_north::Kerb;
use super::k3_survey::sheet;
use super::line2_halls::Upper;
use super::nine_ceiling::Room;
use crate::canvas::{Pen, hex};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{Wall, finish_materials};
use crate::scene::station_plaques::text;
use crate::scene::subway_entrances::Entrance;

// ---- Walls ----

/// Nambu Bus Terminal: a large grey diamond with an open middle and a small rose
/// one on the pink tiles by the stairs (25356, 32068, 35074). The tiles inside
/// lie askew. Called for the length `run` of a side wall whose face is at `x`.
pub fn wall(b: &Batch, id: &str, run: [f64; 2], [x, sign]: [f64; 2], y: f64) {
    // Short pieces lie between shops and the staff room.
    if id != "341" || run[1] - run[0] < 9. {
        return;
    }
    finish_materials(&b.kit);
    let (key, pitch) = (Wall::Square.material(), Wall::Square.pitch());
    let skew = js::sqrt(2.) * pitch;
    for (at, outer, inner, color) in [(1.8, 1.15, 0.62, 0x9b9a92), (4.1, 0.72, 0.3, 0xb08a78)] {
        let (d, h) = (run[0] + at, y + 1.5);
        let p = |k: usize, r: f64| {
            let [u, v] = [[1., 0.], [0., 1.], [-1., 0.], [0., -1.]][k % 4].map(|t: f64| t * r);
            (b.coord(d + u, x + sign * 0.008, h + v), [(u + v) / skew, (v - u) / skew])
        };
        for k in 0..4 {
            let [q, r, s, t] = [p(k, outer), p(k + 1, outer), p(k + 1, inner), p(k, inner)];
            b.quad_uv(key, [q, r, s, t], tint(color, 0.96));
            b.quad_uv(key, [t, s, r, q], tint(color, 0.96));
        }
    }
}

// ---- Halls ----

/// Called by k3_centre.rs for halls without windows and doors on the lines `K3`.
pub fn hall(b: &Batch, id: &str, upper: &Upper, room: &Room) {
    match id {
        "334" => {
            compass(b, upper, room);
            if let Some(d) = by_the_wall(upper, room, 12.6, LIBRARY) {
                library(b, d, room);
                if let Some(d) = by_the_wall(upper, room, d - room.gate + LIBRARY + 0.6, SLATS) {
                    slat_bench(b, d, room);
                }
            }
        }
        "336" => {
            if let Some(d) = by_the_wall(upper, room, 12.6, LIBRARY) {
                library(b, d, room);
            }
            round_benches(b, upper, room);
        }
        "338" => {
            if let Some(d) = by_the_wall(upper, room, 12.2, DECK) {
                deck(b, d, upper, room);
            }
        }
        "342" => mosaic(b, upper, room),
        _ => super::k3_end::hall(b, id, upper, room),
    }
}
/// The first place by the left wall, `from` metres outside the gates or further,
/// where `half` metres to both sides are free. The path to the exits runs across
/// 3.3 m before the end of the hall.
pub(super) fn by_the_wall(upper: &Upper, room: &Room, from: f64, half: f64) -> Option<f64> {
    (0..24).map(|i| room.gate + from + half + 0.3 * f64::from(i)).find(|&d| d + half < room.z - 3.6 && (upper.bare)(d, half + 0.15, 0))
}
/// Whether no column stands within `r` of a place.
fn clear(upper: &Upper, d: f64, x: f64, r: f64) -> bool {
    upper.posts.iter().all(|&[p, q, thick, _]| js::hypot(&[p - d, q - x]) > thick + r)
}
/// Half the length of a book machine.
const LIBRARY: f64 = 1.1;
/// A machine that lends books: a screen, shelves behind glass and a desk for the
/// cards (39547, 39534, 47189).
fn library(b: &Batch, d: f64, &Room { left, y, .. }: &Room) {
    let key = print(b, "K3 book machine", 880., 820., 0.9, book_machine);
    b.box_(Mat::RUBBER, d, left + 0.42, y + 1.06, 0.78, 2., LIBRARY * 2., 0x2a2c31);
    b.box_(Mat::RUBBER, d, left + 0.42, y + 0.03, 0.7, 0.06, LIBRARY * 2. - 0.1, 0x151618);
    b.face(key, d, left + 0.814, y + 1.06, LIBRARY * 2. - 0.06, 1.94, HALF, WHITE, 0.);
    let head = print(b, "K3 book machine head", 512., 72., 1., |p| {
        p.set_fill_style(hex(0x3f8fc4));
        p.fill_rect(0., 0., 512., 72.);
        text(p, "스마트 도서관", 256., 38., 44., 420., hex(0xffffff), 700, false);
    });
    b.box_(Mat::RUBBER, d, left + 0.4, y + 2.2, 0.1, 0.26, 1.75, 0x24262a);
    b.face(head, d, left + 0.456, y + 2.2, 1.7, 0.24, HALF, WHITE, 0.);
}
fn book_machine(p: &Pen) {
    let fill = |color: u32, x: f64, y: f64, w: f64, h: f64| {
        p.set_fill_style(hex(color));
        p.fill_rect(x, y, w, h);
    };
    fill(0x2a2c31, 0., 0., 880., 820.);
    // Screen with a list of covers.
    fill(0xd8e4ec, 60., 110., 220., 560.);
    fill(0x4d86b8, 60., 110., 220., 70.);
    for i in 0..12 {
        let (u, v) = (f64::from(i % 3), f64::from(i / 3));
        fill([0xc96a4a, 0x5b9f7c, 0xd8b45a, 0x6f78a8, 0x8a5a78][(i * 3 % 5) as usize], 76. + u * 68., 206. + v * 112., 52., 76.);
        fill(0x8f989e, 76. + u * 68., 290. + v * 112., 52., 6.);
    }
    // Five shelves of books.
    fill(0xe9f0f2, 330., 70., 280., 690.);
    let rng = random(334.);
    for shelf in 0..5 {
        let foot = 190. + f64::from(shelf) * 134.;
        fill(0x9aa3a8, 340., foot, 260., 8.);
        let mut x = 348.;
        while x < 580. {
            let (wide, high) = (8. + rng.next() * 9., 66. + rng.next() * 30.);
            let color = [0xb8483a, 0x3f6f9a, 0xe0c065, 0x4f8a64, 0xeeeae0, 0x75507a, 0xd07f3c][(rng.next() * 6.99) as usize];
            fill(color, x, foot - high, wide, high);
            x += wide + 2.;
        }
    }
    // Desk with a small screen, a card reader and the slot.
    fill(0xc9ced1, 660., 130., 170., 540.);
    fill(0x20303c, 684., 160., 122., 96.);
    fill(0x63b7e2, 692., 168., 106., 80.);
    fill(0x3a4046, 690., 290., 50., 60.);
    fill(0xc0392f, 756., 290., 46., 60.);
    fill(0x2b3036, 684., 420., 122., 150.);
}
/// Half the length of the bench of Geumho.
const SLATS: f64 = 0.85;
/// Geumho: a bench of dark slats without a back on iron feet (35259).
fn slat_bench(b: &Batch, d: f64, &Room { left, y, .. }: &Room) {
    for k in 0..4 {
        b.box_(Mat::PAINT, d, left + 0.2 + f64::from(k) * 0.115, y + 0.43, 0.1, 0.04, SLATS * 2., 0x8a4f33);
    }
    for o in [-0.62, 0.62] {
        for x in [0.2, 0.54] {
            b.box_(Mat::RUBBER, d + o, left + x, y + 0.2, 0.05, 0.4, 0.05, 0x3a3634);
        }
        b.box_(Mat::RUBBER, d + o, left + 0.37, y + 0.38, 0.4, 0.05, 0.05, 0x3a3634);
    }
}
/// Geumho: a pale disc with a compass rose in the floor outside the gates (30316).
fn compass(b: &Batch, upper: &Upper, room: &Room) {
    const R: f64 = 0.75;
    let &Room { left, right, gate, z, y, lane, .. } = room;
    let side = if right - lane > lane - left { 1. } else { -1. };
    let x = lane + side * (R + 0.9);
    let place = (0..10).map(|i| gate + 7. + 0.5 * f64::from(i)).find(|&d| d + R < z - 4. && clear(upper, d, x, R + 0.2));
    let Some(d) = place.filter(|_| x - R > left + 1. && x + R < right - 1.) else { return };
    b.pole(Mat::BASE, d, x, y + 0.006, R, 0.012, 0xe2e1db);
    b.pole(Mat::BASE, d, x, y + 0.007, R * 0.74, 0.013, 0x6b6c69);
    b.pole(Mat::BASE, d, x, y + 0.0075, R * 0.7, 0.014, 0xe2e1db);
    for (turns, long, wide) in [([0., 2.], 1.24, 0.075), ([1., 3.], 0.8, 0.05)] {
        for k in turns {
            b.box_r(Mat::BASE, d, x, y + 0.016, wide, 0.003, long, 0x55565a, k * PI / 4., 0., 0.);
        }
    }
}
/// Apgujeong: round wooden seats with a tall drum to lean on (35257).
fn round_benches(b: &Batch, upper: &Upper, room: &Room) {
    const SEAT: f64 = 0.82;
    let &Room { left, gate, z, y, lane, .. } = room;
    let x = left + 2.15;
    if js::abs(lane - x) < SEAT + 0.6 {
        return;
    }
    for d in [gate + 9.6, gate + 13.2].into_iter().filter(|&d| d + SEAT < z - 4. && clear(upper, d, x, SEAT + 0.35)) {
        b.pole(Mat::PAINT, d, x, y + 0.16, 0.5, 0.32, 0x7a4524);
        b.pole(Mat::PAINT, d, x, y + 0.38, SEAT, 0.12, 0xa8622f);
        for (r, low) in [(0.36, 0.44), (0.33, 0.58), (0.3, 0.72)] {
            b.pole(Mat::PAINT, d, x, y + low + 0.07, r, 0.14, 0x8f5128);
        }
        b.face(Mat::SHADOW, d, x, y + 0.016, 2.1, 2.1, 0., WHITE, -HALF);
    }
}
/// Half the length of the deck of Jamwon.
const DECK: f64 = 1.6;
/// Jamwon: a wooden deck with a low rail, a long table and a sheet about silk on
/// the wall behind (39524, 39527).
fn deck(b: &Batch, d: f64, upper: &Upper, room: &Room) {
    const WOOD: u32 = 0xb98a55;
    const DEEP: f64 = 1.7;
    let &Room { left, y, lane, .. } = room;
    // Nobody squeezes past between the rail and a column.
    let free = upper.posts.iter().all(|&[p, q, r, _]| js::abs(p - d) > DECK + r + 0.3 || q - r - left > DEEP + 0.8);
    if lane - left < DEEP + 1.2 || !free {
        return;
    }
    b.box_(Mat::PAINT, d, left + DEEP / 2., y + 0.14, DEEP, 0.28, DECK * 2., 0x9a7146);
    for i in js::range(0., 11.) {
        b.box_(Mat::PAINT, d, left + 0.08 + i * 0.154, y + 0.288, 0.14, 0.02, DECK * 2., 0x8a6440);
    }
    // Posts and rails on the open sides, but for the way up at one end.
    let front = left + DEEP - 0.04;
    let post = |d: f64, x: f64| b.box_(Mat::PAINT, d, x, y + 0.56, 0.08, 0.56, 0.08, WOOD);
    for i in js::range_to(0., 4.) {
        post(d - DECK + 0.04 + i * (DECK * 2. - 0.08) / 4., front);
    }
    post(d - DECK + 0.04, left + 0.1);
    b.box_(Mat::PAINT, d, front, y + 0.86, 0.12, 0.05, DECK * 2., WOOD);
    b.box_(Mat::PAINT, d - DECK + 0.04, left + DEEP / 2., y + 0.86, DEEP - 0.06, 0.05, 0.12, WOOD);
    b.box_(Mat::PAINT, d, front, y + 0.56, 0.04, 0.05, DECK * 2., WOOD);
    // Table and bench.
    b.box_(Mat::PAINT, d + 0.2, left + 0.5, y + 0.95, 0.6, 0.05, 2., 0xc79a62);
    b.box_(Mat::PAINT, d + 0.2, left + 1.1, y + 0.7, 0.28, 0.05, 1.8, 0xc79a62);
    for o in [-0.7, 1.1] {
        b.box_(Mat::PAINT, d + o, left + 0.5, y + 0.61, 0.5, 0.63, 0.07, 0xa97c4a);
        b.box_(Mat::PAINT, d + o, left + 1.1, y + 0.49, 0.24, 0.38, 0.06, 0xa97c4a);
    }
    let key = print(b, "Jamwon silk sheet", 640., 320., 0.85, silk);
    b.face(key, d, left + 0.014, y + 1.85, 2.6, 1.3, HALF, WHITE, 0.);
}
/// Reels, cloth and lines of text on a tan ground.
fn silk(p: &Pen) {
    let fill = |color: u32, x: f64, y: f64, w: f64, h: f64| {
        p.set_fill_style(hex(color));
        p.fill_rect(x, y, w, h);
    };
    fill(0xbfae8a, 0., 0., 640., 320.);
    fill(0x5a4a38, 24., 22., 250., 16.);
    for i in 0..7 {
        fill(0x86765c, 24., 60. + f64::from(i) * 14., if i == 6 { 90. } else { 170. }, 4.);
    }
    for i in 0..5 {
        let x = 70. + f64::from(i) * 118.;
        p.set_fill_style(hex([0xefe8d8, 0xd98a45, 0xe5c65a, 0x9fb07a, 0xc9695a][i as usize]));
        p.begin_path();
        p.arc(x, 236., 40., 0., PI * 2.);
        p.fill();
        fill(0x6a4c30, x - 7., 180., 14., 112.);
        fill(0x86765c, x - 36., 300., 72., 4.);
    }
    for i in 0..4 {
        fill([0x7d6a50, 0x94805f, 0x6f5f48, 0xa5916d][i as usize], 250. + f64::from(i) * 94., 60., 80., 92.);
    }
}
/// Yangjae: a mosaic of hills and fields in small tiles beside the gates (27469,
/// 38332, 38336, 46718).
fn mosaic(b: &Batch, upper: &Upper, room: &Room) {
    let &Room { a, gate, y, left, .. } = room;
    let half = 2.2;
    let d = gate - 9.5;
    if d - half < a + 0.3 || !(upper.bare)(d, half, 0) {
        return;
    }
    let high = upper.top - y - 0.5;
    let key = print(b, "Yangjae mosaic", 880., 480., 0.85, |p| hills(p, 880., 480.));
    b.face(key, d, left + 0.014, y + 0.16 + high / 2., half * 2., high, HALF, WHITE, 0.);
}
fn hills(p: &Pen, w: f64, h: f64) {
    const N: usize = 88;
    const M: usize = 48;
    let rng = random(342.);
    p.set_fill_style(hex(0x55605f));
    p.fill_rect(0., 0., w, h);
    let (u, v) = (w / N as f64, h / M as f64);
    for i in 0..N {
        for j in 0..M {
            let (s, t) = (i as f64 / N as f64, 1. - j as f64 / M as f64);
            let far = 0.66 + 0.12 * js::sin(s * 7. + 0.6);
            let near = 0.36 + 0.14 * js::sin(s * 5. + 2.4);
            let color = if t > far {
                if js::hypot(&[(s - 0.24) * 1.8, t - 0.86]) < 0.07 { 0xe2a63a } else { 0x6fa3ae }
            } else if t > near {
                // Slopes in slanting strips.
                [0x4f7f5c, 0x7d9c56, 0xb0653c][(js::floor((s * 1.6 + t) * 7.) as usize) % 3]
            } else {
                // Fields spread from a point on the hills.
                let turn = js::atan2(s - 0.55, near + 0.12 - t);
                [0x4766a0, 0x86ad62, 0xd98a45, 0x5a5f94, 0xc7b465][(js::floor((turn + 2.) * 3.4) as usize) % 5]
            };
            p.set_fill_style(hex(color));
            p.fill_rect(i as f64 * u + 0.7, j as f64 * v + 0.7, u - 1.4, v - 1.4);
            // Hardly two tiles have the same tone.
            p.set_global_alpha(rng.next() * 0.16);
            p.set_fill_style(hex(if rng.next() < 0.5 { 0x000000 } else { 0xffffff }));
            p.fill_rect(i as f64 * u + 0.7, j as f64 * v + 0.7, u - 1.4, v - 1.4);
            p.set_global_alpha(1.);
        }
    }
}

// ---- Exits ----

/// Yangjae: cream tiles with a deep band of red brown (3713, 27285, 27470, 27487,
/// 46719).
static YANGJAE: Kerb = Kerb { wall: Wall::Square, courses: &[(0.03, 0.95, 0xd9d1bd), (0.42, 0.8, 0x8f3f2b)], slant: None };
/// Jamwon: cream and yellow tiles (19130, 20713, 30309, 32505).
static JAMWON: Kerb = Kerb { wall: Wall::Square, courses: &[(0.03, 0.95, 0xe2d9c4), (0.22, 0.62, 0xd3a652)], slant: None };
/// Apgujeong: two orange brown lines on cream (1164).
static APGUJEONG: Kerb = Kerb { wall: Wall::Upright, courses: &[(0.03, 0.95, 0xdccfae), (0.2, 0.36, 0xbd7a45), (0.6, 0.76, 0xbd7a45)], slant: None };
/// Tiles on the inner faces of the walls round the stairs, drawn by k3_north.rs.
pub(super) fn kerb(e: &Entrance) -> Option<&'static Kerb> {
    match (e.station, e.exit) {
        ("양재", "2" | "7" | "8" | "11" | "12") => Some(&YANGJAE),
        ("잠원", _) => Some(&JAMWON),
        ("압구정", "4") => Some(&APGUJEONG),
        _ => super::k3_end::kerb(e),
    }
}
/// Whether an exit has the roof of this file. It brings its own walls.
pub fn own_roof(e: &Entrance) -> bool {
    !WEB_LOOK && (e.station, e.exit) == ("압구정", "6") || super::k3_end::own_roof(e)
}
/// Apgujeong, exit 6: a thin flat roof on walls of upright grey slats, open to the
/// street, with glass at the far end and granite at the foot (47188).
pub fn roof(b: &Batch, e: &Entrance, s: &Site) {
    if super::k3_end::own_roof(e) {
        return super::k3_end::roof(b, e, s);
    }
    const SLAT: u32 = 0xa3a5a4;
    const DARK: u32 = 0x5e6265;
    const HEAD: f64 = 3.05;
    let (w, l, front, back) = (e.width, e.length, -e.length / 2., e.length / 2.);
    let edge = w / 2. - 0.1;
    let [left, right, ahead, rear] = e.apron;
    let over = |room: f64, most: f64| js::max(0., js::min(most, room - 0.2));
    let out = w / 2. + over(js::min(left, right), 0.2);
    let (tip, tail) = (front - over(ahead, 0.35), back + over(rear, 0.15));
    (s.block)(Mat::BASE, 0., HEAD + 0.07, (tip + tail) / 2., out * 2., 0.14, tail - tip, DARK);
    (s.block)(Mat::BASE, 0., HEAD - 0.01, (front + back) / 2., w - 0.3, 0.03, l - 0.3, 0xc9cbca);
    let n = js::round(l / 0.21);
    for side in [-1., 1.] {
        for i in js::range(0., n) {
            let v = front + (i + 0.5) * l / n;
            (s.block)(Mat::STEEL, side * edge, (1.06 + HEAD) / 2., v, 0.2, HEAD - 1.06, 0.045, SLAT);
        }
        (s.block)(Mat::GLASS, side * (edge - 0.07), (1.06 + HEAD) / 2., 0., 0.02, HEAD - 1.06, l - 0.1, 0xb9c6c8);
        (s.block)(Mat::LAMP, side * (edge - 0.24), HEAD - 0.05, 0., 0.05, 0.04, l * 0.7, 0xf3f4e6);
        (s.block)(Mat::BASE, side * (edge + 0.02), 0.56, front + 0.26, 0.38, 1.12, 0.52, 0xc6c3bb);
    }
    let pane = |u: f64, h: f64| (s.point)(u * edge, h, back - 0.05);
    sheet(b, Mat::GLASS, [pane(-1., 0.97), pane(1., 0.97), pane(1., HEAD), pane(-1., HEAD)], 0xa9c2c6, 1.);
    for i in js::range_to(-4., 4.) {
        (s.block)(Mat::STEEL, i / 4. * edge, (0.97 + HEAD) / 2., back - 0.05, 0.035, HEAD - 0.97, 0.05, DARK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::stations::wall_patterns::wall_pattern;

    #[test]
    fn rows_of_the_halls_can_be_read() {
        for id in ["334", "336", "338", "342"] {
            assert!(wall_pattern("K3 hall", id, 0.).is_some(), "{id}");
        }
    }
    #[test]
    fn pictures_can_be_painted() {
        book_machine(&Pen::new(880., 820.));
        silk(&Pen::new(640., 320.));
        hills(&Pen::new(880., 480.), 880., 480.);
    }
}
