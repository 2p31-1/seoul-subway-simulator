//! What sets the stations of Incheon Line 1 from Dongchun to Songdo Moonlight
//! Festival Park apart, in the manner of ki1_centre.rs. Colours and kinds of
//! things are read off the photographs named at each piece. Where a piece
//! stands and how large it is are estimates. The words are our own.
use super::canopies::vendors;
use super::exit_form::Site;
use super::k1n_survey::Face::*;
use super::k1n_survey::Room;
use super::k7_survey::both;
use super::k9_survey::{photo_booth, stand};
use super::ki1_centre::counter;
use super::ki1_north::{atm, grit, lockers, parcels, pew, tunnel, ways};
use super::ki1_survey::sand;
use super::line2_halls::Upper;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::concourse::Hall;
use crate::scene::exit_shape::prism;
use crate::scene::geometry::*;
use crate::scene::platform_finish::finish_materials;
use crate::scene::subway_entrances::Entrance;

const NAVY: u32 = 0x24489a;
const PALE: u32 = 0xe9ecee;

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code == "Ka"
}

// Platforms

/// Returns false where the common bench stands.
pub fn bench(b: &Batch, id: &str, d: f64, x: f64, f: f64) -> bool {
    if !ours(b) {
        return false;
    }
    // Colour of the plank and the stone, then where and how thick the stone is.
    let (wood, rock, at, thick) = match id {
        // 34571.
        "I131" => (0x5d4640, 0xa5a49f, 0.74, 0.3),
        // Dark slabs close both ends (7040, 7044, 34592).
        "I139" => (0x9c5a30, 0x55575a, 0.92, 0.08),
        _ => return false,
    };
    b.box_(Mat::PAINT, d, x, f + 0.43, 0.42, 0.06, if id == "I139" { 1.76 } else { 1.9 }, wood);
    for k in [-at, at] {
        let high = if id == "I139" { 0.47 } else { 0.4 };
        b.box_(Mat::BASE, d + k, x, f + high / 2., 0.42, high, thick, rock);
    }
    true
}

/// Returns false where the common machine stands.
pub fn machine(b: &Batch, id: &str, [d, beside]: [f64; 2], x: f64, s: f64, f: f64) -> bool {
    if !ours(b) || id != "I131" {
        return false;
    }
    // 35664.
    vendors(b, (d + beside) / 2., x, f, s, &[PALE, NAVY], true);
    true
}

// Halls

/// Coloured rows, stone and squares along the side walls. `runs` holds the
/// free lengths of the left and of the right wall.
pub fn walls(b: &Batch, id: &str, hall: &Hall, runs: &[Vec<[f64; 2]>; 2]) {
    if !ours(b) {
        return;
    }
    const TEAL: u32 = 0x5f9f98;
    let (key, tile, rows): (Mat, f64, &[(f64, f64, u32)]) = match id {
        // Teal rows and a yellow one in white tiles (30813, 30814, 35662).
        "I131" => (Mat::BASE, 1., &[(1., 1.1, TEAL), (1.3, 1.4, TEAL), (1.9, 2., TEAL), (2.1, 2.2, 0xd9bd55)]),
        // One light blue row in white tiles (30818, 35667, 35668, 35669).
        "I132" => (Mat::BASE, 1., &[(1.5, 1.7, 0x9cc3da)]),
        // Small blue squares in the upper row of panels (30826, 30827, 30828,
        // 33117, 35692, 35696).
        "I135" => (Mat::BASE, 1., &[(1.95, 2.2, 0x5b8cc0)]),
        // Veined stone at the height of the eyes (30832, 35701, 35704, 35705).
        "I136" => (mat("wall-marble"), 2.4, &[(1.2, 1.75, 0xa59c94)]),
        _ => return,
    };
    if id == "I136" {
        finish_materials(&b.kit);
    }
    for (list, (x, s)) in runs.iter().zip([(hall.left, 1.), (hall.right, -1.)]) {
        let u = x + s * 0.014;
        for &[a, z] in list {
            for &(low, high, color) in rows {
                let line = [P(u, hall.y + low), P(u, hall.y + high)];
                if id == "I135" {
                    for d in js::upto(a + 1., z - 0.6, 2.7) {
                        b.sweep(key, d, d + 0.25, &line, color, tile, 3.2);
                    }
                } else {
                    b.sweep(key, a, z, &line, color, tile, 3.2);
                }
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
        "I131" => dongchun,
        "I132" => dongmak,
        "I133" => campus,
        "I134" => technopark,
        "I135" => bit_zone,
        "I136" => university,
        "I137" => central_park,
        "I138" => business,
        "I139" => moonlight,
        _ => return,
    };
    finish_materials(&b.kit);
    let mut room = Room::new(b, upper);
    // Beside the way down nobody could reach them.
    for face in [Left, Right] {
        room.reserve(face, [-60., -7.2]);
    }
    build(&mut room);
}
fn dongchun(room: &mut Room) {
    // 35660.
    stand(room, Left, 13.9, 1.5, photo_booth);
    // 35659.
    stand(room, End, -0.7, 1.1, grit);
}
fn dongmak(room: &mut Room) {
    // 35671.
    room.adjuster(Left, 1.6);
    // Cash and the sand box stand side by side (35669).
    stand(room, Left, 12.6, 0.84, atm);
    stand(room, Left, 13.6, 1.1, sand);
    // 35670.
    stand(room, Right, 14., 1.9, parcels);
    // 35668, 35669.
    room.vending(Right, 16., &[NAVY]);
}
fn campus(room: &mut Room) {
    // 35679.
    room.adjuster(Left, 1.6);
    // 35678.
    stand(room, Left, 12.6, 0.84, atm);
    room.vending(Left, 13.8, &[NAVY]);
    // 35674.
    stand(room, Left, 15.4, 1.5, photo_booth);
    // 35675.
    stand(room, Right, 14., 1.9, parcels);
    // 35672, 25593.
    stand(room, End, -0.7, 1.1, sand);
}
fn technopark(room: &mut Room) {
    // 30824.
    ways(room);
    // 35688.
    room.adjuster(Left, 1.6);
    // 35683.
    stand(room, Left, 12.8, 1.8, lockers);
    // 35682.
    stand(room, Left, 14.6, 1.5, photo_booth);
    // 35684.
    stand(room, Right, 14., 1.9, parcels);
    // 35686.
    room.vending(Right, 16., &[NAVY]);
    // 35680.
    stand(room, End, -0.7, 1.1, sand);
}
fn bit_zone(room: &mut Room) {
    // 35697.
    room.adjuster(Left, 1.6);
    // 35692.
    stand(room, Left, 12.6, 0.84, atm);
    // 35690.
    stand(room, Right, 14., 1.9, parcels);
}
fn university(room: &mut Room) {
    // 30832.
    ways(room);
    // 35705.
    room.adjuster(Left, 1.6);
    // The two stand side by side (35701).
    stand(room, Left, 12.6, 0.84, atm);
    room.vending(Left, 13.8, &[NAVY]);
    // 35699.
    stand(room, Left, 15.6, 1.8, lockers);
    // 35700.
    stand(room, Right, 14., 2.3, counter);
    // 35698.
    stand(room, End, -0.7, 1.1, sand);
}
fn central_park(room: &mut Room) {
    // 35717.
    room.adjuster(Left, 1.6);
    // 35715.
    stand(room, Left, 12.6, 0.84, atm);
    // 35709.
    stand(room, Left, 14.4, 1.8, lockers);
    // The telephone hangs beside the desk (35710).
    stand(room, Right, 14., 2.3, counter);
    if let Some(s) = room.slot(Right, 15.5, 0.5) {
        s.phone(0., 0xb9bcbd);
    }
    // 35713, 35716.
    room.vending(Right, 16.6, &[NAVY]);
}
fn business(room: &mut Room) {
    // 30838.
    ways(room);
    // 35726.
    room.adjuster(Left, 1.6);
    // 35725.
    room.vending(Left, 13., &[0xd9d08c]);
    // 35722.
    stand(room, Right, 14., 2.3, counter);
    // 35719.
    stand(room, End, -0.7, 1.1, sand);
}
fn moonlight(room: &mut Room) {
    // 45476.
    ways(room);
    // The bench stands beside it (35734).
    room.adjuster(Left, 1.6);
    pew(room, 13.5);
    // 35728.
    stand(room, Left, 14., 2.3, counter);
    // 45458, 45462.
    stand(room, End, -0.7, 1.1, sand);
}

// Exits

#[derive(Clone, Copy)]
enum Canopy {
    /// A pale metal roof that swells behind the mouth and falls with the
    /// stairs, over green panes.
    Wave,
    /// Green panes in a round tunnel of steel, as at Dongsu.
    Tunnel,
}
fn canopy(e: &Entrance) -> Option<Canopy> {
    Some(match (e.station, e.exit) {
        // 19016; 25424, 29130; 25425.
        ("캠퍼스타운", "1" | "3" | "4")
        // 7359, 23343, 29138, 46412.
        | ("인천대입구", "1")
        // 29141; 24858.
        | ("센트럴파크", "2" | "4")
        // 29144.
        | ("국제업무지구", "2") => Canopy::Wave,
        // 18574.
        ("동막", "1") => Canopy::Tunnel,
        _ => return None,
    })
}
pub fn own(e: &Entrance) -> bool {
    !WEB_LOOK && canopy(e).is_some()
}
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    match canopy(e) {
        Some(Canopy::Wave) => wave(b, e, s),
        Some(Canopy::Tunnel) => tunnel(b, e, s),
        None => {}
    }
}

fn wave(b: &Batch, e: &Entrance, s: &Site) {
    const N: usize = 16;
    const METAL: u32 = 0xcfccc4;
    const FRAME: u32 = 0xb9bab5;
    const THICK: f64 = 0.16;
    let (w, l) = (e.width, e.length);
    let (front, back, edge) = (-l / 2., l / 2., w / 2. - 0.13);
    let out = w / 2. + js::min_of([0.12, e.apron[0], e.apron[1]]);
    let tip = front - js::max(0., js::min(0.7, e.apron[2] - 0.3));
    let crest = front + l * 0.32;
    // Underside of the roof. It meets the walls at the far end.
    let high = |v: f64| {
        if v < crest {
            2.8 + 0.6 * js::sin(PI / 2. * (v - tip) / (crest - tip))
        } else {
            1.2 + 2.2 * js::sqrt(js::max(0., 1. - js::pow((v - crest) / (back - crest), 2.2)))
        }
    };
    let at = |i: usize| tip + (back - tip) * i as f64 / N as f64;
    let (green, tone) = s.pane(Some(0x6fa9a0), 0xa9c4c4);
    let strip = w * 0.14;
    for i in 0..N {
        let (v0, v1) = (at(i), at(i + 1));
        // Panes in the middle of the slope light the stairs (29141, 29144).
        let lit = v0 > crest && i + 2 < N;
        let slab = |u0: f64, u1: f64| {
            let line = |up: f64| [(u0, v0), (u1, v0), (u1, v1), (u0, v1)].map(|(u, v)| [u, high(v) + up, v]);
            prism(b, s, Mat::PAINT, line(0.), line(THICK), METAL);
        };
        if lit {
            slab(-out, -strip);
            slab(strip, out);
            let p = |u: f64, v: f64| (s.point)(u, high(v) + 0.1, v);
            both(b, green, [p(-strip, v0), p(strip, v0), p(strip, v1), p(-strip, v1)], tone);
            b.rod(Mat::PAINT, p(-strip, v0), p(strip, v0), 0.05, FRAME, 0.);
        } else {
            slab(-out, out);
        }
        // Side panes from the walls to the roof, behind the stone posts.
        let from = js::max(v0, front + 0.45);
        if v1 <= from + 0.05 {
            continue;
        }
        for side in [-1., 1.] {
            let p = |h: f64, v: f64| (s.point)(side * edge, h, v);
            let top = |v: f64| js::max(1.06, high(v));
            both(b, green, [p(1.05, from), p(1.05, v1), p(top(v1), v1), p(top(from), from)], tone);
            b.rod(Mat::PAINT, p(1.05, from), p(top(from), from), 0.055, FRAME, 0.);
        }
    }
    // The far end is closed.
    let end = |u: f64, h: f64| (s.point)(u, h, back - 0.04);
    both(b, green, [end(-edge, 0.98), end(edge, 0.98), end(edge, 1.2), end(-edge, 1.2)], tone);
    // A lower bow springs from the walls along both sides (20093, 24858, 29138).
    for side in [-1., 1.] {
        let from = front + l * 0.2;
        let bow = |i: usize| {
            let k = i as f64 / 10.;
            let v = from + (back - 0.3 - from) * k;
            (s.point)(side * edge, js::min(1.08 + 0.95 * js::sin(PI * k), high(v) - 0.05), v)
        };
        for i in 0..10 {
            b.rod(Mat::PAINT, bow(i), bow(i + 1), 0.12, METAL, 0.2);
        }
    }
}
