//! What sets the stations of Incheon Line 1 from Ganseogogeori to Woninjae
//! apart, in the manner of ki1_north.rs. Colours and kinds of things are read
//! off the photographs named at each piece. Where a piece stands and how large
//! it is are estimates. The words and pictures are our own.
use super::canopies::vendors;
use super::exit_form::Site;
use super::hall_fittings::print;
use super::incheon2_underground::Along;
use super::k1n_survey::Face::*;
use super::k1n_survey::{Room, Spot};
use super::k7_survey::both;
use super::k9_survey::{photo_booth, stand};
use super::ki1_north::{atm, grit, lockers, marble, parcels, pew, tunnel, ways};
use super::ki1_survey::{frame, sand};
use super::line2_halls::Upper;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::concourse::{Hall, MOUTH_WIDTH, rect, write};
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

/// A plank on blocks of granite or on steel legs. Returns false where the
/// common bench stands.
pub fn bench(b: &Batch, id: &str, d: f64, x: f64, f: f64) -> bool {
    if !ours(b) {
        return false;
    }
    let (wood, legs): (u32, &[f64]) = match id {
        // Two round legs of steel (6099, 18937, 34549).
        "I123" => (0x4b3330, &[]),
        // 27764, 34553.
        "I124" => (0x5d4642, &[-0.78, 0.78]),
        // 34558.
        "I125" => (0xa96a3a, &[-0.74, 0., 0.74]),
        // 34561.
        "I126" => (0x54413c, &[-0.7, 0.7]),
        // 23506, 34564.
        "I127" => (0xb0713c, &[-0.74, 0., 0.74]),
        // 34565.
        "I128" => (0x6a5650, &[-0.74, 0.74]),
        // 34569.
        "I130" => (0x513a37, &[-0.78, 0.78]),
        _ => return false,
    };
    b.box_(Mat::PAINT, d, x, f + 0.43, 0.42, 0.06, 1.9, wood);
    for k in legs {
        b.box_(Mat::BASE, d + k, x, f + 0.2, 0.4, 0.4, 0.3, 0xa5a49f);
    }
    if legs.is_empty() {
        for k in [-0.62, 0.62] {
            b.pole(Mat::STEEL, d + k, x, f + 0.2, 0.06, 0.4, 0xb9bcbd);
        }
    }
    true
}

/// The drink machine beside a tall cabinet. Returns false where the common
/// machine stands.
pub fn machine(b: &Batch, id: &str, [d, beside]: [f64; 2], x: f64, s: f64, f: f64) -> bool {
    let paint = match id {
        _ if !ours(b) => return false,
        // 35602; 35614; 35631, 35632; 35642.
        "I124" | "I125" | "I127" | "I128" => [NAVY, PALE],
        // 35624.
        "I126" => [0xcdc4ab, 0x1f7a43],
        // 35655.
        "I130" => [0xd2cbb4, PALE],
        _ => return false,
    };
    // 가운데에서 5.13 m인 자리를 이름판 옆 물건(`under_c.rs`)이 설 만큼 옮긴다. 거리는 추정.
    let along = match id {
        // 이름판과 자판기 줄 사이의 소화기(35624).
        "I126" => 0.1,
        // 이름판 양쪽의 청정기와 키 큰 보관함(7566).
        "I127" => -5.73,
        _ => 0.,
    };
    vendors(b, (d + beside) / 2. + along * b.course.dir, x, f, s, &paint, true);
    true
}

/// Paint of the machine in the row of columns of Sinyeonsu (35646).
pub fn island_paint(id: &str) -> Option<u32> {
    (!WEB_LOOK && id == "I129").then_some(PALE)
}
/// The blue cabinet beside it (35646).
pub fn island(b: &Batch, id: &str, line: &Along, mid: f64, f: f64) {
    if ours(b) && id == "I129" {
        b.box_(Mat::PAINT, line.at(-19.34), mid, f + 0.92, 0.78, 1.84, 0.9, NAVY);
    }
}

// Halls

/// Rows of coloured tiles and stone along the side walls. `runs` holds the
/// free lengths of the left and of the right wall.
pub fn walls(b: &Batch, id: &str, hall: &Hall, runs: &[Vec<[f64; 2]>; 2]) {
    if !ours(b) {
        return;
    }
    let (key, tile, rows): (Mat, f64, &[(f64, f64, u32)]) = match id {
        // Veined marble below white tiles (30789, 34557, 35605, 35606, 35607).
        "I125" => (mat("wall-marble"), 2.4, &[(0.13, 0.95, 0xcbb8a6)]),
        // Two double rows of light blue (29113, 30800, 35639, 35640, 35641).
        "I128" => (Mat::BASE, 1., &[(0.98, 1.05, 0x86aecb), (1.08, 1.15, 0x86aecb), (1.6, 1.67, 0x86aecb), (1.7, 1.77, 0x86aecb)]),
        // One brown row in speckled grey (33112, 35644, 35645).
        "I129" => (Mat::BASE, 1., &[(1.44, 1.76, 0xb08c7f)]),
        _ => return,
    };
    if id == "I125" {
        finish_materials(&b.kit);
    }
    if id == "I125" {
        // The end wall between the ways out has it as well (34557, 35606).
        let half = MOUTH_WIDTH / 2.;
        let (m, n) = (js::min(hall.mouths[0], hall.mouths[1]), js::max(hall.mouths[0], hall.mouths[1]));
        for [l, r] in [[hall.left, m - half], [m + half, n - half], [n + half, hall.right]] {
            if r - l > 0.05 {
                let at = |x: f64, h: f64| b.coord(hall.z - 0.014, x, hall.y + h);
                let sheet = [at(l, 0.13), at(l, 0.95), at(r, 0.95), at(r, 0.13)];
                for [p, q, u, v] in [[0, 1, 2, 3], [3, 2, 1, 0]].map(|i| i.map(|i: usize| sheet[i])) {
                    b.quad(key, p, q, u, v, 0xcbb8a6, tile);
                }
            }
        }
    }
    for (list, (x, s)) in runs.iter().zip([(hall.left, 1.), (hall.right, -1.)]) {
        let u = x + s * 0.014;
        for &[a, z] in list {
            for &(low, high, color) in rows {
                b.sweep(key, a, z, &[P(u, hall.y + low), P(u, hall.y + high)], color, tile, 3.2);
            }
        }
    }
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || upper.hall.windows.is_some() {
        return;
    }
    let build = match id {
        "I123" => ganseok,
        "I124" => city_hall,
        "I125" => arts,
        "I126" => terminal,
        "I127" => stadium_hall,
        "I128" => seonhak,
        "I129" => sinyeonsu,
        "I130" => woninjae,
        _ => return,
    };
    finish_materials(&b.kit);
    if id == "I125" {
        // 29103, 34556, 35610.
        marble(b, upper);
        // The columns stand in it too (35610).
        for &[d, x, r, _] in upper.posts {
            b.octagon(mat("post-marble"), d, x, upper.hall.y + 0.545, r + 0.009, 0.81, 0xcbb8a6);
        }
    }
    let mut room = Room::new(b, upper);
    // Beside the way down nobody could reach them.
    for face in [Left, Right] {
        room.reserve(face, [-60., -7.2]);
    }
    // The ticket offices of incheon_halls.rs.
    if matches!(id, "I123" | "I127") {
        room.reserve(Right, [-2., 4.7]);
    }
    build(&mut room);
}
fn ganseok(room: &mut Room) {
    // 35592.
    room.adjuster(Left, 1.6);
    // The two stand side by side (35590). The shop takes the left wall.
    stand(room, End, -3., 0.84, atm);
    stand(room, End, -0.6, 1.5, photo_booth);
    // 35586.
    stand(room, Right, 14., 1.8, lockers);
    // 35593. No wall has room for both.
    room.vending(Left, 19., &[PALE]);
    room.vending(Left, -1.6, &[0xcdb8a2]);
    // 35584.
    stand(room, End, 3., 1.1, grit);
}
fn city_hall(room: &mut Room) {
    // 30781.
    ways(room);
    // 35601.
    room.adjuster(Left, 1.6);
    // 35600.
    stand(room, Left, 12.8, 1.8, lockers);
    // 35599.
    stand(room, Right, 14., 2.3, counter);
    // 35594.
    stand(room, End, -0.7, 1.1, sand);
}
fn arts(room: &mut Room) {
    // 35613.
    room.adjuster(Left, 1.6);
    // 30788.
    stand(room, Left, 12.6, 0.84, atm);
    // 35612. The shops leave no room on the long walls.
    stand(room, End, 1.2, 1.8, lockers);
    // 35608.
    stand(room, Right, 14., 1.9, parcels);
    // 35604.
    stand(room, End, -0.7, 1.1, grit);
}
fn terminal(room: &mut Room) {
    // 35620.
    room.adjuster(Left, 1.6);
    // Cash and photographs beside one column (35618).
    stand(room, Left, 12.6, 0.84, atm);
    stand(room, Left, 13.9, 1.5, photo_booth);
    // 35619.
    stand(room, Right, 14., 1.8, lockers);
    // 35615.
    stand(room, End, -0.7, 1.1, sand);
}
fn stadium_hall(room: &mut Room) {
    // 30796.
    ways(room);
    // 35630.
    room.adjuster(Left, 1.6);
    // 35626.
    stand(room, Left, 12.8, 1.8, lockers);
    // 35627. The ticket office leaves no room on the right wall.
    stand(room, End, 3., 2.3, counter);
    // 35625.
    stand(room, End, -3., 1.1, grit);
}
fn seonhak(room: &mut Room) {
    // 30800.
    ways(room);
    // 35641.
    room.adjuster(Left, 1.6);
    // 35633.
    stand(room, Left, 12.8, 1.8, lockers);
    // 35636.
    stand(room, Left, 14.6, 1.5, photo_booth);
    // 35637.
    stand(room, Right, 14., 2.3, counter);
}
fn sinyeonsu(room: &mut Room) {
    // 35643.
    room.adjuster(Left, 1.6);
    // 35645.
    room.vending(Right, 13.5, &[NAVY]);
    // 29116.
    stand(room, End, -0.7, 1.1, grit);
}
fn woninjae(room: &mut Room) {
    // 30807.
    ways(room);
    // 35653.
    room.adjuster(Left, 1.6);
    // 35648.
    stand(room, Left, 12.6, 0.84, atm);
    // 35649.
    stand(room, Left, 14.4, 2.3, counter);
    // 35650.
    pew(room, 13.5);
}
/// The larger place to leave parcels: a low desk with a screen and a tall
/// locker below a light blue head (35599, 35627, 35637, 35649).
pub(super) fn counter(s: &Spot) {
    let title = print(s.b, "Incheon parcel desk", 768., 128., 1.05, |p| {
        rect(p, "#3a9fcf", 0., 0., 768., 128.);
        write(p, "무인 택배 접수", 384., 66., 74., 700., "#fff", 700);
    });
    let white = 0xeceeed;
    s.block(Mat::PAINT, [0., 1.07, 0.], [2.2, 2.14, 0.06], 0xdfe3e4);
    for u in [-1.07, 1.07] {
        s.block(Mat::PAINT, [u, 1.07, 0.], [0.06, 2.14, 0.62], 0x3a9fcf);
    }
    s.block(Mat::PAINT, [0., 2.02, 0.], [2.2, 0.32, 0.64], 0x3a9fcf);
    s.face(title, [0., 2.02, 0.646], [1.5, 0.25]);
    s.block(Mat::PAINT, [-0.36, 0.39, 0.06], [1.3, 0.78, 0.5], white);
    s.block(Mat::PAINT, [0.68, 0.76, 0.06], [0.7, 1.52, 0.5], white);
    // Screen, scales and the seams of the doors.
    s.block(Mat::RUBBER, [-0.74, 1.08, 0.16], [0.32, 0.56, 0.06], 0x2a2e33);
    s.block(Mat::LIGHT, [-0.74, 1.1, 0.22], [0.28, 0.46, 0.006], 0x9fd3ea);
    s.block(Mat::STEEL, [-0.24, 0.82, 0.14], [0.36, 0.06, 0.32], 0xb9bcbd);
    s.block(Mat::RUBBER, [-0.36, 0.39, 0.56], [0.01, 0.74, 0.004], 0x8d9294);
    s.block(Mat::RUBBER, [0.68, 0.8, 0.56], [0.66, 0.01, 0.004], 0x8d9294);
}

// Exits

#[derive(Clone, Copy)]
enum Canopy {
    /// Flat panes on painted fins, as at Bakchon.
    Fins(u32),
    /// A broad metal collar that leans to the street, glass falling behind it.
    Collar,
    /// Green panes in a round tunnel of steel, as at Dongsu.
    Tunnel,
    /// A steel roof on columns with half a barrel of glass over the stairs.
    Stadium,
}
fn canopy(e: &Entrance) -> Option<Canopy> {
    Some(match (e.station, e.exit) {
        // 23965.
        ("간석오거리", "3") => Canopy::Fins(0xb3252f),
        // 29095.
        ("인천시청", "4") => Canopy::Collar,
        // 23991, 41995.
        ("인천시청", "5") => Canopy::Fins(0xc4252f),
        // 18601.
        ("예술회관", "2") => Canopy::Fins(0x2560ae),
        // 29101.
        ("예술회관", "8") => Canopy::Fins(0x6aae3a),
        // 19015, 29108, 47103.
        ("문학경기장", "2") => Canopy::Stadium,
        // Exit 1 in 29115; the others are taken to match it.
        ("신연수", _) => Canopy::Tunnel,
        // 29105, 34560. The real one is far wider.
        ("인천터미널", "6") => Canopy::Tunnel,
        _ => return None,
    })
}
pub fn own(e: &Entrance) -> bool {
    !WEB_LOOK && canopy(e).is_some()
}
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    match canopy(e) {
        Some(Canopy::Fins(color)) => frame(b, e, s, color, true),
        Some(Canopy::Collar) => collar(b, e, s),
        Some(Canopy::Tunnel) => tunnel(b, e, s),
        Some(Canopy::Stadium) => stadium(b, e, s),
        None => {}
    }
}

fn plate([u0, u1]: [f64; 2], [v0, v1]: [f64; 2], h: f64) -> [[f64; 3]; 4] {
    [[u0, h, v0], [u1, h, v0], [u1, h, v1], [u0, h, v1]]
}

fn collar(b: &Batch, e: &Entrance, s: &Site) {
    const METAL: u32 = 0x8f8980;
    const STEEL: u32 = 0xa9adad;
    let (w, l) = (e.width, e.length);
    let (front, back, edge) = (-l / 2., l / 2., w / 2. - 0.13);
    let lean = js::max(0., js::min(0.7, e.apron[2] - 0.3));
    let out = w / 2. + js::min_of([0.12, e.apron[0], e.apron[1]]);
    // Underside of the beam. It rises towards the street.
    let brow = |v: f64| 3. - 0.16 * (v - front);
    let (tip, rear) = (front - lean, front + 0.9);
    for side in [-1., 1.] {
        let (p, q) = (side * out, side * (w / 2. - 0.3));
        let u = [js::min(p, q), js::max(p, q)];
        let mut head = plate(u, [tip, rear], 0.);
        for c in &mut head {
            c[1] = brow(c[2]);
        }
        prism(b, s, Mat::STEEL, plate(u, [front + 0.25, rear], 0.02), head, METAL);
    }
    let line = |up: f64| plate([-out, out], [tip, rear], 0.).map(|[u, _, v]| [u, brow(v) + up, v]);
    prism(b, s, Mat::STEEL, line(0.), line(0.34), METAL);
    // The panes run down to the walls at the far end.
    let high = |v: f64| 2.84 - 1.5 * js::max(0., (v - rear) / (back - rear));
    let (glass, tone) = s.pane(None, 0xa9c4c4);
    let roof = |u: f64, v: f64| (s.point)(u, high(v) + 0.07, v);
    both(b, glass, [roof(-edge, rear), roof(edge, rear), roof(edge, back), roof(-edge, back)], tone);
    for i in 0..=7 {
        let v = rear + 0.05 + (back - rear - 0.1) * f64::from(i) / 7.;
        (s.block)(Mat::STEEL, 0., high(v), v, 2. * edge, 0.1, 0.07, STEEL);
    }
    for side in [-1., 1.] {
        panes(b, s, side * edge, rear, back, &high, STEEL);
        b.rod(Mat::STEEL, (s.point)(side * edge, high(rear), rear), (s.point)(side * edge, high(back), back), 0.05, STEEL, 0.);
    }
}

/// The real roof spans a whole square; this one keeps to the paving round the
/// stairs.
fn stadium(b: &Batch, e: &Entrance, s: &Site) {
    const N: usize = 12;
    const LOW: f64 = 2.75;
    const HIGH: f64 = 3.45;
    const STEEL: u32 = 0xb4b7b8;
    let (w, l) = (e.width, e.length);
    let (front, back, edge) = (-l / 2., l / 2., w / 2. - 0.13);
    let room = |k: usize, most: f64| js::max(0., js::min(most, e.apron[k] - 0.4));
    let (left, right) = (-w / 2. - room(0, 1.8), w / 2. + room(1, 1.8));
    let (v0, v1) = (front - room(2, 1.8), back + room(3, 0.8));
    prism(b, s, Mat::STEEL, plate([left, right], [v0, v1], LOW), plate([left, right], [v0, v1], HIGH), STEEL);
    // The seam half way up the edge.
    for v in [v0 - 0.003, v1 + 0.003] {
        (s.block)(Mat::BASE, (left + right) / 2., 3.1, v, right - left, 0.02, 0.006, 0x7f8486);
    }
    for u in [left - 0.003, right + 0.003] {
        (s.block)(Mat::BASE, u, 3.1, (v0 + v1) / 2., 0.006, 0.02, v1 - v0, 0x7f8486);
    }
    for v in [v0 + 0.35, v1 - 0.35] {
        for u in [left + 0.3, right - 0.3] {
            b.rod(Mat::STEEL, (s.point)(u, (s.ground)(u, v), v), (s.point)(u, LOW, v), 0.17, 0xa9acad, 0.);
        }
    }
    for side in [-1., 1.] {
        panes(b, s, side * edge, front + 0.5, back, &|_| LOW, 0xa9adad);
    }
    // Half a barrel of glass, closed at both ends.
    let r = js::min(right, -left) - 0.35;
    let (from, to) = (front + 0.6, v1 - 0.4);
    let (glass, tone) = s.pane(None, 0xa9c4c4);
    let at = |i: usize, v: f64, k: f64| {
        let a = PI * i as f64 / N as f64;
        (s.point)(js::cos(a) * (r + k), HIGH + js::sin(a) * (r + k) * 0.72, v)
    };
    for i in 0..N {
        both(b, glass, [at(i, from, 0.), at(i + 1, from, 0.), at(i + 1, to, 0.), at(i, to, 0.)], tone);
        for j in 0..=5 {
            let v = from + (to - from) * f64::from(j) / 5.;
            b.rod(Mat::STEEL, at(i, v, 0.02), at(i + 1, v, 0.02), if j % 5 == 0 { 0.09 } else { 0.035 }, STEEL, 0.);
        }
        for v in [from, to] {
            let middle = (s.point)(0., HIGH, v);
            both(b, glass, [middle, at(i, v, 0.), at(i + 1, v, 0.), at(i + 1, v, 0.)], tone);
            if i > 0 && i % 2 == 0 {
                b.rod(Mat::STEEL, middle, at(i, v, 0.), 0.03, STEEL, 0.);
            }
        }
    }
}
