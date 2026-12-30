//! What sets the stations of Incheon Line 1 from Gyeongin National University
//! of Education to Bupyeongsamgeori apart, in the manner of ki1_survey.rs.
//! Colours and kinds of things are read off the photographs named at each
//! piece. Where a piece stands and how large it is are estimates. The words and
//! pictures are our own.
use super::canopies::vendors;
use super::exit_form::{Site, stone_posts};
use super::hall_fittings::print;
use super::incheon2_underground::Along;
use super::k1n_survey::Face::*;
use super::k1n_survey::{Room, Spot};
use super::k7_survey::both;
use super::k9_survey::{photo_booth, stand};
use super::ki1_centre::counter;
use super::ki1_survey::{frame, way};
use super::line2_halls::Upper;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::concourse::{Hall, rect, write};
use crate::scene::exit_shape::{panes, prism};
use crate::scene::geometry::*;
use crate::scene::platform_finish::finish_materials;
use crate::scene::subway_entrances::Entrance;

const NAVY: u32 = 0x24489a;
const PALE: u32 = 0xe9ecee;

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code == "Ka"
}

// Platforms

/// A plank on two blocks of granite. Returns false where the common bench
/// stands.
pub fn bench(b: &Batch, id: &str, d: f64, x: f64, f: f64) -> bool {
    // 34849, 5572; 23123; 25582; 2513, 33138, 35815.
    if !ours(b) || !matches!(id, "I115" | "I117" | "I118" | "I120") {
        return false;
    }
    b.box_(Mat::PAINT, d, x, f + 0.43, 0.42, 0.06, 1.9, 0xb1743f);
    for k in [-1., 1.] {
        b.box_(Mat::BASE, d + k * 0.74, x, f + 0.2, 0.4, 0.4, 0.34, 0xa5a49f);
    }
    true
}

/// The drink machine beside a blue cabinet. Returns false where the common
/// machine stands.
pub fn machine(b: &Batch, id: &str, [d, beside]: [f64; 2], x: f64, s: f64, f: f64) -> bool {
    let color = match id {
        _ if !ours(b) => return false,
        // White (37083; 33138, 35815; 35576).
        "I115" | "I120" | "I121" => PALE,
        // Green (23123, 37065). A white one next to it is left out.
        "I117" => 0x2f7d4b,
        _ => return false,
    };
    // 갈산은 이름판 왼쪽에 키 큰 보관함(33372, `under_c.rs`)이 있어 그 너머 의자와 안내도
    // 사이로 옮긴다. 거리는 추정.
    let along = if id == "I117" { 4.47 } else { 0. };
    vendors(b, (d + beside) / 2. + along * b.course.dir, x, f, s, &[NAVY, color], true);
    true
}

/// Paint of the machine in the row of columns of Jakjeon (29580, 37074).
pub fn island_paint(id: &str) -> Option<u32> {
    (!WEB_LOOK && id == "I116").then_some(PALE)
}
/// The blue cabinet and the yellow coffee machine beside it (37074).
pub fn island(b: &Batch, id: &str, line: &Along, mid: f64, f: f64) {
    if !ours(b) || id != "I116" {
        return;
    }
    b.box_(Mat::PAINT, line.at(-19.34), mid, f + 0.92, 0.78, 1.84, 0.9, NAVY);
    let d = line.at(-20.18);
    b.box_(Mat::PAINT, d, mid, f + 0.9, 0.74, 1.8, 0.66, 0xe2a52c);
    for s in [-1., 1.] {
        b.box_(Mat::RUBBER, d, mid + s * 0.373, f + 1.1, 0.012, 0.3, 0.34, 0x33261c);
    }
}

// Halls

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || upper.hall.windows.is_some() {
        return;
    }
    let build = match id {
        "I115" => university,
        "I116" => jakjeon,
        "I117" => galsan,
        "I118" => district_office,
        "I119" => market,
        "I120" => bupyeong,
        "I121" => dongsu,
        "I122" => samgeori,
        _ => return,
    };
    finish_materials(&b.kit);
    match id {
        "I120" => feet(b, upper),
        "I121" => marble(b, upper),
        _ => {}
    }
    let mut room = Room::new(b, upper);
    // Beside the way down nobody could reach them.
    for face in [Left, Right] {
        room.reserve(face, [-60., -7.2]);
    }
    build(&mut room);
}
/// Dark strips that show the way to the stairs.
pub(super) fn ways(room: &mut Room) {
    for face in [Left, Right] {
        stand(room, face, -1.4, 0.66, way);
    }
}
fn university(room: &mut Room) {
    // 41835, two of them.
    ways(room);
    // 37082.
    room.adjuster(Left, 1.6);
    // 37075.
    stand(room, End, -0.7, 1.1, grit);
    // 37078.
    stand(room, Left, 12.6, 0.84, atm);
    // 37077.
    stand(room, Left, 14.4, 1.8, lockers);
    // The benches stand in a ring before a bed of plants (37079).
    pew(room, 13.5);
}
fn jakjeon(room: &mut Room) {
    // 37072.
    room.adjuster(Left, 1.6);
    // 37069.
    stand(room, Left, 12.6, 0.84, atm);
    // 37068.
    stand(room, Left, 14.4, 1.8, lockers);
    // 37067.
    if let Some(s) = room.slot(Right, 1.6, 0.5) {
        s.phone(0., 0xb9bdbe);
    }
    // 34847, 37071.
    pew(room, 13.5);
}
fn galsan(room: &mut Room) {
    // 41898.
    ways(room);
    // 37064.
    room.adjuster(Left, 1.6);
    // 37061.
    stand(room, Left, 12.6, 0.84, atm);
    stand(room, Left, 14.4, 1.8, lockers);
    // 34846.
    if let Some(s) = room.slot(Right, 13.5, 3.) {
        s.shop(3., "#4d7f5a", "편의점", 0xdfe3e1);
    }
}
fn district_office(room: &mut Room) {
    // 35544.
    stand(room, Left, 13., 2.3, counter);
    // 35550.
    if let Some(s) = room.slot(Right, 13.5, 3.) {
        s.shop(3., "#22282c", "편의점", 0x2b3033);
    }
    // 35543.
    stand(room, End, -0.7, 1.1, grit);
}
fn market(room: &mut Room) {
    // 30766.
    ways(room);
    // The three stand side by side (35556).
    stand(room, Left, 12.6, 1.8, lockers);
    stand(room, Left, 14.5, 1.5, photo_booth);
    stand(room, Left, 15.8, 0.84, atm);
}
fn bupyeong(room: &mut Room) {
    // 35811.
    room.adjuster(Left, 1.6);
    // 35810.
    stand(room, Left, 13., 1.9, parcels);
    // 35809.
    stand(room, End, -0.7, 1.1, grit);
    // 35813.
    room.vending(Right, 13.5, &[NAVY]);
}
fn dongsu(room: &mut Room) {
    // 30772.
    ways(room);
    // 35574.
    room.adjuster(Left, 1.6);
    // 29086, 35571. A cash machine (35570) stands by a column already.
    stand(room, Left, 13., 1.9, parcels);
    // 35569.
    stand(room, End, -0.7, 1.1, grit);
}
fn samgeori(room: &mut Room) {
    // 30776.
    ways(room);
    // 35582.
    room.adjuster(Left, 1.6);
    // 35577.
    stand(room, Left, 13., 1.9, parcels);
    // 35579.
    stand(room, Left, 14.8, 0.84, atm);
    // 35583.
    room.vending(Right, 13.5, &[PALE, 0xe5c7b6]);
    // 34547. The machines take the right wall.
    if let Some(s) = room.slot(End, 0., 1.9) {
        s.bench(1.8);
    }
}
pub(super) fn pew(room: &mut Room, near: f64) {
    if let Some(s) = room.slot(Right, near, 1.9) {
        s.bench(1.8);
    }
}
pub(super) fn atm(s: &Spot) {
    s.cabinet(0x2a5cae, "#2a5cae", "현금 인출기");
}
/// Cream doors in a blue frame with a sloping hood.
pub(super) fn lockers(s: &Spot) {
    s.lockers(0xe9e4d5);
    s.block(Mat::PAINT, [0., 2., 0.], [1.78, 0.2, 0.46], NAVY);
}
/// Six white doors with a screen in a blue frame (35571, 35577, 35810).
pub(super) fn parcels(s: &Spot) {
    let title = print(s.b, "Incheon parcels", 768., 128., 1.05, |p| {
        rect(p, "#24489a", 0., 0., 768., 128.);
        write(p, "무인 택배 접수", 384., 66., 74., 700., "#fff", 700);
    });
    s.block(Mat::PAINT, [0., 1.07, 0.], [1.86, 2.14, 0.6], NAVY);
    s.face(title, [0., 2.02, 0.606], [1.2, 0.2]);
    for i in 0..6 {
        let (u, h) = ((f64::from(i % 3) - 1.) * 0.57, 0.5 + f64::from(i / 3) * 0.9);
        s.block(Mat::PAINT, [u, h, 0.6], [0.55, 0.88, 0.02], 0xeceeed);
        if i != 3 {
            s.block(Mat::RUBBER, [u + 0.2, h, 0.62], [0.04, 0.14, 0.02], 0x22262a);
        }
    }
    s.block(Mat::LIGHT, [-0.57, 1.5, 0.62], [0.3, 0.46, 0.006], 0x9fd3ea);
}
/// The older yellow box of sand under a flat sloping lid.
pub(super) fn grit(s: &Spot) {
    let yellow = 0xf0c019;
    let name = print(s.b, "Incheon grit box", 256., 96., 0.95, |p| {
        rect(p, "#f4f4f0", 0., 0., 256., 96.);
        write(p, "모래함", 128., 50., 62., 230., "#22262a", 700);
    });
    const HALF_WIDE: f64 = 0.46;
    s.block(Mat::PAINT, [0., 0.22, 0.], [2. * HALF_WIDE, 0.44, 0.64], yellow);
    let p = |u: f64, [h, out]: [f64; 2]| s.point(u, h, out);
    let rim = [[0.44, 0.], [0.86, 0.], [0.86, 0.24], [0.44, 0.66]];
    for pair in rim[1..].windows(2) {
        let corners = [p(-HALF_WIDE, pair[0]), p(HALF_WIDE, pair[0]), p(HALF_WIDE, pair[1]), p(-HALF_WIDE, pair[1])];
        both(s.b, Mat::PAINT, corners, yellow);
    }
    for u in [-HALF_WIDE, HALF_WIDE] {
        both(s.b, Mat::PAINT, rim.map(|r| p(u, r)), yellow);
    }
    s.face(name, [0., 0.33, 0.646], [0.36, 0.135]);
}

/// Whether a stone that reaches `e` from a column keeps off the openings in
/// the floor.
fn solid(hall: &Hall, d: f64, x: f64, e: f64) -> bool {
    let along = [Some(hall.well), hall.moving, hall.rear].into_iter().flatten().any(|[from, to]| d + e > from && d - e < to);
    !along || hall.flights.iter().all(|f| js::abs(x - f.x) > f.width / 2. + e)
}
/// Dark red stone round the eight-sided columns (30877, 30878, 35811).
fn feet(b: &Batch, upper: &Upper) {
    for &[d, x, r, _] in upper.posts {
        if solid(upper.hall, d, x, r + 0.42) {
            b.octagon(Mat::BASE, d, x, upper.hall.y + 0.004, r + 0.42, 0.012, 0x6a3d36);
        }
    }
}
/// Squares of veined marble round the columns (29086, 29087, 30772, 35569,
/// 35572).
pub(super) fn marble(b: &Batch, upper: &Upper) {
    let hall = upper.hall;
    for &[d, x, r, _] in upper.posts {
        let e = r + 0.75;
        if !solid(hall, d, x, e) {
            continue;
        }
        let (l, w) = (js::max(hall.left + 0.05, x - e), js::min(hall.right - 0.05, x + e));
        b.sweep(mat("wall-marble"), d - e, d + e, &[P(l, hall.y + 0.01), P(w, hall.y + 0.01)], 0xcbb8a6, 2.4, 3.2);
    }
}

// Exits

#[derive(Clone, Copy)]
enum Canopy {
    /// Flat panes on painted fins, as at Bakchon.
    Fins(u32),
    /// Pale stone over two leaning legs, glass behind (4283).
    Stone,
    /// Green panes in a round tunnel of steel (23513).
    Tunnel,
}
fn canopy(e: &Entrance) -> Option<Canopy> {
    Some(match (e.station, e.exit) {
        // 29578.
        ("작전", "2") => Canopy::Fins(0x2560ae),
        // 23924.
        ("작전", "4") => Canopy::Fins(0xb3252f),
        ("부평시장", "2") => Canopy::Stone,
        ("동수", "2") => Canopy::Tunnel,
        _ => return None,
    })
}
pub fn own(e: &Entrance) -> bool {
    !WEB_LOOK && canopy(e).is_some()
}
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    match canopy(e) {
        Some(Canopy::Fins(color)) => frame(b, e, s, color, true),
        Some(Canopy::Stone) => stone(b, e, s),
        Some(Canopy::Tunnel) => tunnel(b, e, s),
        None => {}
    }
}

fn stone(b: &Batch, e: &Entrance, s: &Site) {
    const PALE_STONE: u32 = 0xcfccc4;
    const STEEL: u32 = 0xa9adad;
    let (w, l) = (e.width, e.length);
    let (front, back, edge) = (-l / 2., l / 2., w / 2. - 0.13);
    let lean = js::max(0., js::min(0.6, e.apron[2] - 0.3));
    let out = w / 2. + js::min_of([0.1, e.apron[0], e.apron[1]]);
    let plate = |[u0, u1]: [f64; 2], [v0, v1]: [f64; 2], h: f64| [[u0, h, v0], [u1, h, v0], [u1, h, v1], [u0, h, v1]];
    // The legs widen upwards and lean towards the street.
    for side in [-1., 1.] {
        let (p, q) = (side * out, side * (w / 2. - 0.36));
        let u = [js::min(p, q), js::max(p, q)];
        prism(b, s, Mat::BASE, plate(u, [front + 0.35, front + 1.05], 0.02), plate(u, [front + 0.25 - lean, front + 1.2], 2.68), PALE_STONE);
    }
    let beam = [front - 0.1 - lean, front + 1.2];
    prism(b, s, Mat::BASE, plate([-out, out], beam, 2.68), plate([-out, out], beam, 3.22), PALE_STONE);
    // Joints of the slabs.
    for h in [2.95, 3.215] {
        (s.block)(Mat::BASE, 0., h, beam[0] - 0.004, 2. * out, 0.012, 0.01, 0x8f8c86);
    }
    let high = |v: f64| 2.72 - 0.4 * js::max(0., (v - front - 1.2) / (back - front - 1.2));
    let (glass, tone) = s.pane(None, 0xa9c4c4);
    let roof = |u: f64, v: f64| (s.point)(u, high(v) + 0.07, v);
    let from = front + 1.2;
    both(b, glass, [roof(-edge, from), roof(edge, from), roof(edge, back), roof(-edge, back)], tone);
    for i in 0..=6 {
        let v = from + 0.05 + (back - from - 0.1) * f64::from(i) / 6.;
        (s.block)(Mat::STEEL, 0., high(v), v, 2. * edge, 0.12, 0.08, STEEL);
    }
    for side in [-1., 1.] {
        panes(b, s, side * edge, from - 0.1, back, &high, STEEL);
    }
    let end = |u: f64, h: f64| (s.point)(u, h, back - 0.1);
    both(b, glass, [end(-edge, 0.98), end(edge, 0.98), end(edge, high(back)), end(-edge, high(back))], tone);
}

pub(super) fn tunnel(b: &Batch, e: &Entrance, s: &Site) {
    const N: usize = 10;
    const BAYS: usize = 7;
    // The arch springs from the coping of the walls.
    const FOOT: f64 = 1.05;
    let (w, l) = (e.width, e.length);
    let (front, back, r) = (-l / 2., l / 2., w / 2. - 0.05);
    // Mint pipes and turquoise panes at the bus terminal (29105, 34560).
    let (steel, green) = if e.station == "인천터미널" { (0x9cc9ae, 0x3f9f9c) } else { (0x8f8f8a, 0x2f7358) };
    let at = |i: usize, v: f64, k: f64| {
        let a = PI * i as f64 / N as f64;
        (s.point)(js::cos(a) * (r + k), FOOT + js::sin(a) * (r + 0.5 + k), v)
    };
    let (glass, tone) = s.pane(Some(green), 0xa9c4c4);
    let mouth = front + 0.75;
    for i in 0..N {
        // A broad steel hoop in front.
        for k in [0.08, -0.16] {
            both(b, Mat::STEEL, [at(i, mouth - 0.3, k), at(i + 1, mouth - 0.3, k), at(i + 1, mouth, k), at(i, mouth, k)], steel);
        }
        for v in [mouth - 0.3, mouth] {
            both(b, Mat::STEEL, [at(i, v, 0.08), at(i + 1, v, 0.08), at(i + 1, v, -0.16), at(i, v, -0.16)], steel);
        }
        both(b, glass, [at(i, mouth, 0.), at(i + 1, mouth, 0.), at(i + 1, back - 0.1, 0.), at(i, back - 0.1, 0.)], tone);
        for j in 1..=BAYS {
            let v = mouth + (back - 0.14 - mouth) * j as f64 / BAYS as f64;
            b.rod(Mat::STEEL, at(i, v, -0.03), at(i + 1, v, -0.03), 0.03, steel, 0.);
        }
        // The far end is glazed too.
        let middle = (s.point)(0., FOOT, back - 0.1);
        both(b, glass, [middle, at(i, back - 0.1, 0.), at(i + 1, back - 0.1, 0.), at(i + 1, back - 0.1, 0.)], tone);
    }
    stone_posts(b, e, s);
}
