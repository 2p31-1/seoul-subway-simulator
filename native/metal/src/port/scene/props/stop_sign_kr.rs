//! Stop signs of the Korail surface stations: the round "정지" plate with the
//! number of cars under it, on a post between two roads, and the plate with the
//! number between the rails. Drawn after photographs of Seonggyungwan Univ.,
//! Yeongdeungpo, Paldang, Yangsu, Bosan, Sanbon, Jungang and Gulbongsan. The
//! round plate of the Gyeonggang line and of Gulbongsan has the number itself.
//! Metres. The round plate and the one between the rails have the sizes of
//! `stop_guide.rs` and `terminal_markers.rs`, which the photographs bear out;
//! the rest is scaled from them, est.
use super::form::{Form, MATTE, METAL, Made};
use super::*;
use crate::canvas::{Align, Baseline, Font, LATIN, canvas_map, css};
use crate::course::Platform;
use crate::material::{Material, mat};
use crate::model::Range;
use crate::scene::korean_signs::{is_korail, station_font};
use crate::scene::rail_signals::places::rails;
use crate::scene::stop_guide::stop_plate;
use crate::seoul::changeover::Signal;
use crate::seoul::terminal::terminal_system;
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StopSign {
    /// p is on the axis of the post at the rail head, +Z looks at the train.
    Post,
    /// The same with the number in the round plate and nothing under it.
    Disc,
    /// p is between the rails at their heads, +Z looks at the train.
    Track,
}
use StopSign::*;

impl StopSign {
    pub const ALL: [Self; 3] = [Post, Disc, Track];
}

/// Diameter of the round plate and its middle above the rail head.
const DISC: f64 = 0.36;
const HIGH: f64 = 1.04;
/// The plate with the number, and its middle.
const CARS: [f64; 2] = [0.20, 0.15];
const LOW: f64 = 0.755;
/// Front of both plates from the axis of the post.
const FRONT: f64 = 0.034;
/// The plate between the rails, its middle below their heads and its lean.
const FLAT: [f64; 2] = [1.0, 0.19];
const SUNK: f64 = -0.06;
const LEAN: f64 = js::PI / 4.;

pub fn mesh(kind: StopSign, lod: Lod) -> Arc<Made> {
    static CACHE: LazyLock<Mutex<HashMap<(StopSign, bool), Arc<Made>>>> = LazyLock::new(Default::default);
    let near = lod == Lod::Near;
    let mut list = CACHE.lock().unwrap();
    list.entry((kind, near))
        .or_insert_with(|| {
            let mut f = Form::default();
            match kind {
                Post | Disc => post(&mut f, near, kind == Post),
                Track => track(&mut f, near),
            }
            Arc::new(f.done())
        })
        .clone()
}

const ZINC: u32 = 0x8f9596;

/// `plate`: with the one for the number under the round one.
fn post(f: &mut Form, near: bool, plate: bool) {
    f.rod(METAL, ZINC, [0., -0.55, 0.], [0., HIGH + 0.10, 0.], 0.021, if near { 10 } else { 4 });
    let n = if near { 28 } else { 12 };
    let round: Vec<[f64; 2]> = (0..n)
        .map(|i| {
            let (s, c) = js::sin_cos(i as f64 / n as f64 * 2. * js::PI);
            [DISC / 2. * c, HIGH + DISC / 2. * s]
        })
        .collect();
    // Dull sheets: a smooth back would throw the headlamps of the other road back.
    f.slab(MATTE, 0xb9bcba, &round, FRONT - 0.002, 0.004);
    if plate {
        f.block(MATTE, 0xb9bcba, [0., LOW, FRONT - 0.004], [CARS[0], CARS[1], 0.004], 0.);
    }
    if near {
        // Two clamps on the back of each plate.
        let clamps = [HIGH - 0.07, HIGH + 0.07, LOW - 0.04, LOW + 0.04];
        for &y in &clamps[..if plate { 4 } else { 2 }] {
            f.block(METAL, 0x6f7576, [0., y, 0.004], [0.09, 0.022, 0.052], 0.);
        }
    }
}

/// The plate and what lies on it, tipped back from the train.
fn tipped([x, y, z]: [f64; 3]) -> [f64; 3] {
    let (s, c) = js::sin_cos(LEAN);
    [x, SUNK + y * c + z * s, z * c - y * s]
}
fn track(f: &mut Form, near: bool) {
    let [w, h] = FLAT;
    f.moved(tipped, |f| f.block(MATTE, 0x777a76, [0., 0., -0.004], [w + 0.012, h + 0.006, 0.008], 0.));
    if near {
        for x in [-0.37, 0.37] {
            f.block(MATTE, 0x595d5d, [x, SUNK - 0.07, -0.02], [0.05, 0.10, 0.05], 0.);
        }
    }
}

/// Paints a face once. `w` and `h` are its size in metres. It is lit like the
/// post, or it glows at night. By day white comes out near #c3c2bf in the sun
/// and #979a9e in the shade, computed.
fn face(b: &Batch, name: &str, [w, h]: [f64; 2], paint: impl FnOnce(&crate::canvas::Pen, f64, f64)) -> Mat {
    let key = mat(name);
    if !b.kit.has(key) {
        let scale = 256. / js::max(w, h);
        let map = canvas_map(js::round(w * scale), js::round(h * scale), paint);
        b.kit.set(name, Material { map: Some(Arc::new(map)), alpha_test: 0.48, roughness: 0.64, ..Material::standard() });
    }
    b.own_sign(key);
    key
}
fn disc_face(b: &Batch) -> Mat {
    face(b, "kr-stop-disc", [DISC; 2], |p, w, h| {
        for (r, ink) in [(0.5, "#eeeeea"), (0.48, "#c4282b"), (0.28, "#eeeeea")] {
            p.set_fill_style(css(ink));
            p.begin_path();
            p.arc(w / 2., h / 2., w * r, 0., 2. * js::PI);
            p.fill();
        }
        p.set_fill_style(css("#1b1c1e"));
        p.set_text_align(Align::Center);
        p.set_text_baseline(Baseline::Middle);
        p.set_font(Font::new(station_font(true, "정지"), 700, h * 0.21));
        p.fill_text("정지", w / 2., h * 0.51, w * 0.44);
    })
}
/// The number in black in or under the round plate, in red between the rails.
fn number_face(b: &Batch, kind: StopSign, cars: u32) -> Mat {
    if kind == Disc {
        return face(b, &format!("kr-stop-number-{cars}"), [DISC; 2], |p, w, h| stop_plate(p, w, h, "", f64::from(cars), true, false));
    }
    let (name, size, ink, high) = match kind {
        Post | Disc => ("post", CARS, "#1b1c1e", 0.86),
        Track => ("track", FLAT, "#b3202e", 0.92),
    };
    face(b, &format!("kr-stop-{name}-{cars}"), size, |p, w, h| {
        p.set_fill_style(css("#eeeeea"));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(css(ink));
        p.set_text_align(Align::Center);
        p.set_text_baseline(Baseline::Middle);
        p.set_font(Font::new(LATIN, 700, h * high));
        p.fill_text(&cars.to_string(), w / 2., h * 0.53, w * 0.9);
    })
}

/// One sign at `p` with its faces.
pub fn stop_sign(b: &Batch, p: Vector3, yaw: f64, lod: Lod, kind: StopSign, cars: u32) {
    mesh(kind, lod).put(b, p, yaw);
    let mut turn = Matrix4::new();
    turn.make_rotation_y(yaw).set_position(p.x, p.y, p.z);
    let hang = |key: Mat, [w, h]: [f64; 2], at: fn([f64; 3]) -> [f64; 3], y: f64, z: f64| {
        // The unit plane, set out by its middle and its two edges.
        let point = |q: [f64; 3]| {
            let [x, y, z] = at(q);
            v3(x, y, z)
        };
        let middle = point([0., y, z]);
        let edge = |q: [f64; 3]| *point(q).sub(middle);
        let mut m = Matrix4::new();
        m.make_basis(edge([w, y, z]), edge([0., y + h, z]), edge([0., y, z + 1.]));
        m.set_position(middle.x, middle.y, middle.z);
        let mut pose = turn;
        pose.multiply(m);
        b.add(&UNITS.plane, key, &pose, 0xffffff);
    };
    match kind {
        Post => {
            hang(disc_face(b), [DISC; 2], |q| q, HIGH, FRONT + 0.002);
            hang(number_face(b, kind, cars), CARS, |q| q, LOW, FRONT + 0.002);
        }
        Disc => hang(number_face(b, kind, cars), [DISC; 2], |q| q, HIGH, FRONT + 0.002),
        Track => hang(number_face(b, kind, cars), FLAT, tipped, 0., 0.003),
    }
}

/// Half of the widest thing on the post.
const HALF: f64 = DISC / 2.;

/// Halfway to the next road on `side`, if the trains on both leave the post
/// `room` from their tracks. Past `WIDE` a platform may lie between the two.
fn between(axes: &[f64], side: f64, room: f64) -> Option<f64> {
    const WIDE: f64 = 5.6;
    let gap = axes.iter().map(|x| x * side).filter(|x| *x > 0.5).fold(f64::INFINITY, js::min);
    (gap <= WIDE && gap / 2. - HALF >= room).then_some(side * gap / 2.)
}

/// The batches of `Station::build` for the heads of trains other than the
/// player's. `terminal_markers` draws for the player's course only.
fn others(name: &str) -> bool {
    matches!(name, "Local head" | "Opposite head" | "Guest head")
}
/// Whether the plate between the rails is left to this file. The last stop of
/// Line 1 and of the Suin-Bundang line has one already for the player's train.
/// Below ground this file adds only the one that is missing there.
fn plated(terminus: bool, other: bool, below: bool) -> bool {
    if terminus { other } else { !below }
}

/// Whether the round plate itself has the number. Seen at Samdong, Gyeonggi
/// Gwangju, Sindundoyechon and Yeoju (y1SC3C0GhiI 495, 771, 1698 and 3042 s) and
/// at Gulbongsan. The other stations of the Gyeonggang line are taken to be alike.
fn numbered(line: &str, station: &str) -> bool {
    line == "Kh" || station == "P135"
}

/// Where the train of the batch stops. The plate lies ahead of its nose and
/// the post stands beside that, away from the platform. That every surface
/// station of Korail has both is an estimate from a dozen of them, as are the
/// distances from the nose.
pub(crate) fn fit(b: &Batch, st: &Platform) {
    #[cfg(test)]
    if BARE.get() {
        return;
    }
    let c = &*b.course;
    let train = &c.line.train;
    let d = c.shift(st.berth, c.half_train + 0.8);
    let shown = is_korail(&c.line, &st.stop.code, st.outside) && js::truthy(train.wire);
    if !shown || st.absent || st.siding.as_deref() == Some("bypass") {
        return;
    }
    let cars = train.count as u32;
    let below = c.tunnel(d) || c.tunnel(st.d);
    let last = c.stations.last().is_some_and(|s| s.index == st.index);
    let terminus = last && terminal_system(c) == Some(Signal::Ats);
    if plated(terminus, others(b.name), below) {
        // At a terminus where `terminal_markers` has it for the player, right at the nose.
        let at = if terminus { st.berth + c.half_train } else { d };
        banded(b, at, 0., Track, cars, 120.);
    }
    // Gwangmyeong has its own disc on the platform.
    if below || st.stop.code == "P144-1" || js::abs(c.beside(d)) > 0.1 {
        return;
    }
    // The room `rail_signals` leaves, with the lean of the cars to either side.
    let lean = js::abs(js::sin(c.frame(d).roll)) * (HIGH + HALF);
    let overhang = js::abs(c.curvature(d)) * train.length * train.length * 0.066;
    let room = js::max(1.7, train.width / 2. + lean + overhang + 0.045);
    if let Some(x) = between(&rails(c, d), -st.side, room) {
        let kind = if numbered(&c.line.code, &st.stop.code) { Disc } else { Post };
        banded(b, d + 0.7, x, kind, cars, 250.);
    }
}
fn banded(b: &Batch, d: f64, x: f64, kind: StopSign, cars: u32, reach: f64) {
    let (p, yaw) = (b.coord(d, x, 0.), b.frame(d).yaw);
    for (lod, near, far) in [(Lod::Near, 0., 25.), (Lod::Mid, 25., reach)] {
        let part = Batch::new(&b.course, &b.kit, "Stop sign");
        stop_sign(&part, p, yaw, lod, kind, cars);
        let mut model = part.finish();
        for draw in &mut model.draws {
            draw.range = Some(Range { center: p, near, far, hysteresis: 0. });
        }
        b.append(model);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::storefronts::testing::batch;

    /// Most triangles near and far.
    const COSTS: [(StopSign, usize, usize); 3] = [(Post, 220, 80), (Disc, 220, 80), (Track, 40, 14)];

    #[test]
    fn costs_and_volumes() {
        for (kind, near, far) in COSTS {
            for (lod, most) in [(Lod::Near, near), (Lod::Mid, far)] {
                let made = mesh(kind, lod);
                println!("{kind:?} {lod:?} {:.3?} {}", made.bounds(), made.triangles());
                assert!(made.triangles() <= most, "{kind:?} {lod:?} {}", made.triangles());
                assert!(form::volume(&made) > 0., "{kind:?}");
            }
        }
        assert_eq!(COSTS.map(|c| c.0), StopSign::ALL);
    }
    /// The post is no wider than the room asked for it, and the plate stays
    /// between the rails and hardly above them.
    #[test]
    fn signs_keep_to_their_room() {
        for lod in [Lod::Near, Lod::Mid] {
            for kind in [Post, Disc] {
                let [low, high] = mesh(kind, lod).bounds();
                assert!(low[0] > -HALF - 1e-4 && high[0] < HALF + 1e-4, "{low:?} {high:?}");
                assert!(high[1] < 1.23, "{high:?}");
            }
            let [low, high] = mesh(Track, lod).bounds();
            assert!(low[0] > -0.60 && high[0] < 0.60 && high[1] < 0.02, "{low:?} {high:?}");
        }
    }
    #[test]
    fn posts_stand_between_two_roads_with_room() {
        assert_eq!(between(&[0., 4.2, 8.4], 1., 1.7), Some(2.1));
        assert_eq!(between(&[0., -4.2, 4.6], -1., 1.7), Some(-2.1));
        // Too close, an island between them, no other road.
        assert_eq!(between(&[0., 3.6], 1., 1.7), None);
        assert_eq!(between(&[0., 12.], 1., 1.7), None);
        assert_eq!(between(&[0., 4.2], -1., 1.7), None);
    }
    /// One plate at every head, whoever drives.
    #[test]
    fn each_head_has_one_plate() {
        for below in [false, true] {
            assert!(!plated(true, false, below) && plated(true, true, below));
        }
        for other in [false, true] {
            assert!(plated(false, other, false) && !plated(false, other, true));
        }
        assert!(others("Opposite head") && !others("Station head"));
        // The names are those that the station gives its batches.
        let station = include_str!("../station.rs");
        for name in ["Local head", "Opposite head", "Guest head"] {
            assert!(others(name) && station.contains(&format!("kit, \"{name}\")")), "{name}");
        }
    }
    /// The plate looks up and at the train.
    #[test]
    fn the_plate_between_the_rails_leans_back() {
        let [front, middle] = [[0., 0., 1.], [0.; 3]].map(tipped);
        assert!(front[1] - middle[1] > 0.5 && front[2] - middle[2] > 0.5);
    }
    #[test]
    fn faces_are_painted_once() {
        let b = batch();
        for kind in StopSign::ALL {
            for cars in [4, 10] {
                let key = number_face(&b, kind, cars);
                assert!(b.kit.has(key) && number_face(&b, kind, cars) == key);
            }
            stop_sign(&b, v3(0., 0., 0.), 0.3, Lod::Near, kind, 10);
        }
        assert!(b.kit.has(disc_face(&b)));
    }
}
