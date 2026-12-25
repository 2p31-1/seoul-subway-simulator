//! What sets the ticket halls of Line 1 between Jemulpo and Dongincheon apart,
//! the machines on their platforms, and the high round ceilings of Bugae and
//! Jemulpo. The walls of k1n_survey.rs say where there is room. Colours and
//! kinds of things are read off the photographs named at each piece. Where a
//! piece stands and how large it is are estimates. The words are our own.
use super::arex_parts::rib;
use super::canopies::vendors;
use super::k1n_far::{case, notices};
use super::k1n_survey::Face::*;
use super::k1n_survey::{Room, Spot};
use super::line2_halls::Upper;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::Hall;
use crate::scene::geometry::*;
use crate::scene::platform_finish::{Wall, finish_materials};

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code.starts_with("K1")
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || upper.hall.windows.is_some() || !matches!(id, "151" | "158" | "159" | "160") {
        return;
    }
    finish_materials(&b.kit);
    match id {
        "151" => vault(b, upper, &BUGAE),
        "158" => {
            vault(b, upper, &JEMULPO);
            jemulpo(&mut Room::new(b, upper));
        }
        "159" => dowon(&mut Room::new(b, upper)),
        _ => dongincheon(&mut Room::new(b, upper)),
    }
}

const STEEL: u32 = 0xb4b9bb;
/// The steel machine that gives back the deposit of a single ticket.
fn refund(room: &mut Room) {
    if let Some(s) = room.slot(Left, 1.6, 0.84) {
        s.cabinet(STEEL, "#24509a", "보증금 환급기");
    }
}
/// Jemulpo.
fn jemulpo(room: &mut Room) {
    // 35763; 23356, 35760.
    room.adjuster(Left, -1.65);
    refund(room);
    // 23355, 23356, 35760.
    if let Some(s) = room.slot(Left, 13.5, 3.) {
        s.shop(3., "#2c2d31", "편의점", 0x3a3d42);
    }
    // 35756.
    if let Some(s) = room.slot(Right, 1.2, 0.84) {
        s.cabinet(0xe6e8e8, "#4a5560", "무인 민원발급기");
    }
    // 23357, 23359, 30852, 34596.
    for near in [-7.6, 2.7, 4.] {
        if let Some(s) = room.slot(Right, near, 1.2) {
            arched_window(&s);
        }
    }
    // Cream doors beside a navy machine (34596).
    if let Some(s) = room.slot(End, -1.4, 1.8) {
        s.lockers(0xe9e3cc);
    }
    if let Some(s) = room.slot(End, 0., 0.84) {
        s.cabinet(0x2c3b66, "#24305a", "무인 발급기");
    }
    // 29156, 34597.
    if let Some(s) = room.slot(End, 1.4, 1.6) {
        round_seat(&s);
    }
}
/// Dowon.
fn dowon(room: &mut Room) {
    // 35751; 35749.
    room.adjuster(Left, -1.65);
    refund(room);
    // Four side by side, two of them plain grey cases (35747).
    room.vending(Left, 14.4, &[0x9aa0a4, 0xe0e4e6, 0x9aa0a4, 0x8f9699]);
    // 35750.
    if let Some(s) = room.slot(Right, 1.2, 0.84) {
        s.cabinet(0xe6e8e8, "#24428c", "현금 인출기");
    }
    if let Some(s) = room.slot(Right, 2.8, 1.8) {
        s.lockers(0xd95a2c);
    }
    // 35748; 30849.
    if let Some(s) = room.slot(End, -1.2, 1.4) {
        notices(room.b, &s, 2, STEEL);
    }
    if let Some(s) = room.slot(End, 1., 1.6) {
        case(room.b, &s, 0x3a3f44, 3);
    }
}
/// Dongincheon, the hall below the platforms.
fn dongincheon(room: &mut Room) {
    // 35742; 28216, 35737.
    room.adjuster(Left, -1.65);
    refund(room);
    // 29150, 35738.
    if let Some(s) = room.slot(Left, 13.5, 3.) {
        s.shop(3., "#1f2224", "편의점", 0x8a8f92);
    }
    // Coffee and a plain grey case (35741).
    room.vending(Right, 1.98, &[0x7f8890, 0xb9c0c6]);
    // 35738.
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(STEEL, "역무실");
    }
    // Orange doors, books to borrow beside them (35739, 35740).
    if let Some(s) = room.slot(End, -0.8, 1.8) {
        s.lockers(0xe8602a);
    }
    if let Some(s) = room.slot(End, 0.8, 0.84) {
        s.cabinet(0xe9e4d4, "#6a7076", "도서 대출기");
    }
}
/// A window with a round head over a stone sill, two small panes at its foot.
fn arched_window(s: &Spot) {
    const HALF_WIDTH: f64 = 0.48;
    const N: i32 = 12;
    let (sill, spring) = (0.95, 1.95);
    let step = HALF_WIDTH * 2. / f64::from(N);
    for i in 0..N {
        let u = (f64::from(i) + 0.5) * step - HALF_WIDTH;
        let head = spring + js::sqrt(HALF_WIDTH * HALF_WIDTH - u * u);
        s.block(Mat::LIGHT, [u, (sill + head) / 2., 0.], [step, head - sill, 0.012], 0xdfeaf0);
    }
    for (u, h, wide, high) in [(0., 1.28, 0.96, 0.05), (0., 1.115, 0.05, 0.33), (-0.48, 1.45, 0.05, 1.), (0.48, 1.45, 0.05, 1.)] {
        s.block(Mat::PAINT, [u, h, 0.], [wide, high, 0.03], 0x2f4a44);
    }
    s.block(Mat::BASE, [0., sill - 0.04, 0.], [1.12, 0.08, 0.09], 0xb7aea2);
}
/// An orange seat with eight sides round a cone.
fn round_seat(s: &Spot) {
    let [d, x] = s.place(0., 0.9);
    for (at, r, high, color) in [(0.2, 0.52, 0.4, 0x9c4a2e), (0.43, 0.76, 0.07, 0xd0693f), (0.66, 0.24, 0.4, 0xc25a34), (0.92, 0.14, 0.12, 0xc25a34)]
    {
        s.b.octagon(Mat::PAINT, d, x, s.y + at, r, high, color);
    }
}

/// What lies inside the barrel that concourse.rs lifts between the columns.
struct Vault {
    /// The same number as `arch` in concourse.json.
    rise: f64,
    skin: (Mat, u32),
    ribs: u32,
    beam: u32,
    /// Narrow lines on the flat ceiling along both sides.
    edge: Option<u32>,
    /// A round window closes the far end.
    window: bool,
}
/// Dark ribs close together, green beams across, a window like a fan (28213,
/// 45612, 45613). The real one is higher: our building ends above it.
const BUGAE: Vault = Vault { rise: 2.7, skin: (Mat::PAINT, 0x24292d), ribs: 0x59636a, beam: 0x57aaa5, edge: None, window: true };
/// Grey beams under a raised middle, green lines beside it (23355, 23356, 23357),
/// green glass between dark ribs (23357).
const JEMULPO: Vault = Vault { rise: 2.6, skin: (Mat::LAMP, 0x86c9ae), ribs: 0x2f4a44, beam: 0x958d86, edge: Some(0x74b8a4), window: false };

fn vault(b: &Batch, upper: &Upper, look: &Vault) {
    let (hall, top) = (upper.hall, upper.top);
    let row = |s: f64| upper.posts.iter().map(move |&[_, x, r, _]| s * x + r / 0.95 + 0.35);
    if upper.posts.is_empty() {
        return;
    }
    // Between the same lines as the barrel of concourse.rs, a little inside it.
    let middle = (hall.left + hall.right) / 2.;
    let inner = |s: f64| js::max_of(row(s).filter(|&edge| edge < s * middle));
    let (l, r) = (inner(1.) + 0.08, -inner(-1.) - 0.08);
    let (a, z) = (hall.gate + 3.4 + 0.02, hall.z - 2.4 - 0.02);
    if !(l.is_finite() && r.is_finite()) || r - l < 2. || z - a < 4. {
        return;
    }
    let (mid, half) = ((l + r) / 2., (r - l) / 2.);
    const FOOT: f64 = 0.27;
    const N: usize = 14;
    let shell: Vec<[f64; 2]> = (0..=N)
        .map(|i| {
            let t = PI * i as f64 / N as f64;
            [mid - js::cos(t) * half, top + FOOT + js::pow(js::sin(t), 0.8) * (look.rise - FOOT - 0.06)]
        })
        .collect();
    for pair in shell.windows(2) {
        b.sweep(look.skin.0, a, z, &[P(pair[0][0], pair[0][1]), P(pair[1][0], pair[1][1])], look.skin.1, 1., 3.2);
    }
    let count = js::round((z - a) / 0.8);
    for i in js::range(0., count + 1.) {
        rib(b, a + 0.05 + (z - a - 0.1) * i / count, &shell, [mid, top], 0.06, 0.035, look.ribs);
    }
    // Beams along both sides, and across from column to column.
    for x in [l, r] {
        b.box_(Mat::PAINT, (a + z) / 2., x, top + 0.02, 0.1, 0.36, z - a, look.beam);
    }
    if let Some(edge) = look.edge {
        for [u, v] in [[l - 0.3, l - 0.14], [r + 0.14, r + 0.3]] {
            b.sweep(Mat::PAINT, a, z, &[P(u, top - 0.008), P(v, top - 0.008)], edge, 1., 3.2);
        }
    }
    let mut last = f64::NEG_INFINITY;
    let mut across: Vec<f64> = upper.posts.iter().map(|p| p[0]).filter(|&d| d > a + 0.5 && d < z - 0.5).collect();
    js::sort_by(&mut across, |p, q| p - q);
    for d in across {
        if d - last > 0.5 {
            b.box_(Mat::PAINT, d, mid, top + 0.1, r - l, 0.5, 0.4, look.beam);
            last = d;
        }
    }
    if look.window {
        fan(b, z - 0.05, mid, top + FOOT, js::min(half * 0.62, look.rise - FOOT - 0.5));
    }
}
/// Half a disc of bright panes with bars like a fan.
fn fan(b: &Batch, d: f64, x: f64, y: f64, r: f64) {
    const N: i32 = 16;
    let step = 2. * r / f64::from(N);
    for i in 0..N {
        let u = (f64::from(i) + 0.5) * step - r;
        let high = js::sqrt(r * r - u * u);
        b.box_(Mat::LIGHT, d, x + u, y + high / 2., step, high, 0.02, 0xe6eef2);
    }
    let at = |t: f64, k: f64| b.coord(d - 0.04, x - js::cos(t) * r * k, y + js::sin(t) * r * k);
    for i in 0..=6 {
        let t = PI * f64::from(i) / 6.;
        b.rod(Mat::PAINT, at(t, 0.), at(t, 1.), 0.03, 0x1f2427, 0.06);
    }
    for k in [0.4, 0.72, 1.] {
        for i in 0..12 {
            let t = |i: i32| PI * f64::from(i) / 12.;
            b.rod(Mat::PAINT, at(t(i), k), at(t(i + 1), k), 0.03, 0x1f2427, 0.06);
        }
    }
}

/// Tiles of another colour on the side walls. `runs` holds the free lengths of
/// the left and of the right wall, without shops and passages.
pub fn walls(b: &Batch, id: &str, hall: &Hall, runs: &[Vec<[f64; 2]>; 2]) {
    if !ours(b) || !matches!(id, "158" | "159" | "160") {
        return;
    }
    finish_materials(&b.kit);
    let &Hall { y, left, right, .. } = hall;
    for (list, (x, s)) in runs.iter().zip([(left, 1.), (right, -1.)]) {
        let u = x + s * 0.006;
        let lay = |wall: Wall, [from, to]: [f64; 2], [low, high]: [f64; 2], color: u32| {
            b.sweep(wall.material(), from, to, &[P(u, y + low), P(u, y + high)], color, wall.pitch(), 3.2);
        };
        for &[a, z] in list.iter().filter(|[a, z]| z - a > 0.5) {
            match id {
                // A pinkish course (23359, 34596, 34598).
                "158" => lay(Wall::Granite, [a, z], [1.2, 1.6], 0xc9ae97),
                // Two rows of navy squares, set off against each other (30848,
                // 30849, 35747, 35748).
                "159" => {
                    for i in js::range(js::ceil(a / 0.4), js::floor(z / 0.4)) {
                        let d = i * 0.4;
                        lay(Wall::Square, [d, d + 0.2], [1.4, 1.6], 0x47608f);
                        lay(Wall::Square, [d + 0.2, d + 0.4], [1.6, 1.8], 0x47608f);
                    }
                }
                // A narrow brownish course (35736, 35738, 35740).
                _ => lay(Wall::Square, [a, z], [1.6, 1.8], 0xab8f7f),
            }
        }
    }
}

/// Machines on the platforms, in a dark grey case with an orange stripe at one end
/// (35765), or one alone (35753). `side` is where they look where there is no
/// fence, before a fence they turn their backs to it. Returns whether they stand
/// here, so that no seat does. Which bay is an estimate.
pub fn drinks(b: &Batch, id: &str, [d, x, f]: [f64; 3], side: f64, fence: f64, wide: f64) -> bool {
    if !ours(b) || !matches!(id, "158" | "159") {
        return false;
    }
    let (q, s) = if fence == 0. { (x, side) } else { (x + fence * (wide / 2. - 0.6), -fence) };
    if id == "159" {
        // One alone stands half a step before the place it is given.
        vendors(b, d + 0.62, q, f, s, &[0xdfe2e1], false);
        return true;
    }
    let paint = [0x5d6266, 0xd3d6d5, 0xd3d6d5];
    vendors(b, d, q, f, s, &paint, true);
    let long = 1.24 * paint.len() as f64;
    b.box_(Mat::PAINT, d, q, f + 1.98, 0.86, 0.2, long + 0.12, 0x5d6266);
    for k in [-1., 1.] {
        b.box_(Mat::PAINT, d + k * (long / 2. + 0.03), q, f + 0.935, 0.86, 1.87, 0.06, 0x5d6266);
    }
    b.box_(Mat::PAINT, d - long / 2. - 0.063, q + s * 0.2, f + 1.04, 0.2, 2.06, 0.012, 0xe39a2e);
    true
}
