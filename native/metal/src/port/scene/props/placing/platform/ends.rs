//! What closes the screen doors at the end of a platform, and small things of
//! single Korail stations that the tables of `platform.rs` have no word for.
//! Which things are there was seen in photographs. Sizes are estimates against
//! the doors, places along the platform are estimates unless noted.
use super::*;
use crate::course::{Course, Platform};
use crate::scene::turnout::platform_reach;

const HALF: f64 = js::PI / 2.;
const STEEL: u32 = 0xb4b9bb;

/// From the head of the train to the end of the last pane. The opening for the
/// stop indicator ends at 3.85 m.
pub(super) const PANES: f64 = 3.91;
/// The service door with its frame, and the pier behind it.
const DOOR: f64 = 0.78;
const PIER: f64 = 0.26;
/// The middle of the screen doors, from the edge, and their full height.
const WALL: f64 = 0.18;
const HIGH: f64 = 2.95;
/// A railing that stands back is this far from the edge.
const STRIP: f64 = 0.95;

/// What stands along the edge beyond the pier.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Rail {
    /// Upright bars in a rounded frame.
    Bars,
    /// A pane in the same frame.
    Glass,
    /// The bars stand back from the edge, which is open.
    Back,
    /// Nothing at all.
    Open,
}
/// How the screens end.
pub(super) struct Shut {
    pub(super) rail: Rail,
    /// From the head of the train to the end of the last pane.
    pub(super) panes: f64,
    /// The length of the service door, 0 without one.
    pub(super) door: f64,
}
/// Singil (#41169), Geumjeong (#7908, #23570), Seobinggo (#30445) and Choji (#42788, #18721): the screens
/// end in a service door and a grey pier, and a railing of 1.2 m goes on along
/// the edge. So they do on the Gyeongchun Line, seen from the cab: Sinnae
/// (#52821), Cheonmasan (#52804) and Daeseong-ri (#52802) at the end towards
/// Chuncheon, Pyeongnae-Hopyeong (#52809), Gapyeong (#52797) and Namchuncheon
/// (#52782) at the other. The far ends are taken to be alike. The trains of
/// six cars at Choji keep their screens as they are.
///
/// The platforms of the Gyeonggang Line are much longer than its trains. Their
/// screens go on to the pier near the end, and no door was seen: Samdong (#8594),
/// Sindundoyechon (#8615) and Icheon (#60891) towards Yeoju, Gyeonggi Gwangju
/// (#60802) towards Pangyo. The length of the railing is an estimate.
///
/// Banwol, from the cab (#8436 and the frame three seconds later), at the end
/// towards Daeyami: past the pier the edge is open, and the railing goes on
/// about a metre behind it. Hanyang University at Ansan (#42217): the screens
/// for the trains of six cars end in the pier without a door in sight, and the
/// railing goes on along the edge. The other ends are taken to be alike.
///
/// Dobong (#29510, #26749), Banghak (#29512) and platform 7 of Guro (#30591): the
/// panes go on to the pier without a door, and the railing begins right behind
/// it. At Eungbong (#26740) the edge beyond the pier is open. None shows which
/// end it is, and the other ends and platforms are taken to be alike.
fn closing(c: &Course, st: &Platform) -> Option<Shut> {
    let long = match (&*c.line.code, &*st.stop.code) {
        _ if bare() => return None,
        ("Kh", "K412") => 1.4,
        ("Kh", "K413" | "K416" | "K417") => 3.3,
        _ => 0.,
    };
    if long > 0. {
        // `half` follows the train of four cars, the platforms go on (`platform_reach`).
        let reach = js::min(platform_reach(c, st, -1.), platform_reach(c, st, 1.));
        let panes = reach - c.half_train - PIER - long;
        return (panes >= PANES).then_some(Shut { rail: Rail::Bars, panes, door: 0. });
    }
    let (rail, door) = match (&*c.line.code, &*st.stop.code) {
        ("K1" | "K1S" | "K1D", "138" | "P149") | ("Kc", "K112") | ("K4", "443") => (Rail::Bars, DOOR),
        ("K1" | "K1S" | "K1D", "114" | "115" | "141") => (Rail::Bars, 0.),
        ("Kc", "K115") => (Rail::Open, 0.),
        ("Kf" | "KfG", "P122" | "P128" | "P129" | "P131" | "P134" | "P139") => (Rail::Bars, DOOR),
        ("Kd", "K251") => (Rail::Bars, 0.),
        ("K4", "447") => (Rail::Back, DOOR),
        ("K4", "452") => (Rail::Glass, DOOR),
        _ => return None,
    };
    (st.half >= c.half_train + PANES + door + PIER).then_some(Shut { rail, panes: PANES, door })
}
/// Where the panes of the screen doors begin and end instead of at the ends of
/// the platform.
pub(crate) fn span(c: &Course, st: &Platform) -> Option<[f64; 2]> {
    let shut = closing(c, st)?;
    Some([-1., 1.].map(|way| c.shift(st.d, way * (c.half_train + shut.panes))))
}

/// `screened` are the edges with screen doors, `ends` those of the platforms.
pub(crate) fn dress(b: &Batch, st: &Platform, screened: &[f64], platforms: &[[f64; 2]], ends: [f64; 2], floor: f64) {
    let shut = closing(&b.course, st);
    let stop = stop_on_screens(&b.course, st);
    let light = ends_light::look(&b.course.line.code, &st.stop.code);
    if shut.is_none() && !stop && light.is_none() {
        return;
    }
    // Each edge once, with the way from it onto its platform.
    let mut faces: Vec<[f64; 2]> = vec![];
    for &edge in screened {
        let near = |x: f64| js::abs(x - edge) < 0.05;
        let s = if platforms.iter().any(|p| near(p[0])) {
            1.
        } else if platforms.iter().any(|p| near(p[1])) {
            -1.
        } else {
            continue;
        };
        if !faces.iter().any(|f| js::abs(f[0] - edge) < 0.05) {
            faces.push([edge, s]);
        }
    }
    if let Some(look) = light {
        for &[edge, s] in &faces {
            let wide = platforms.iter().filter(|p| js::abs(p[0] - edge) < 0.05 || js::abs(p[1] - edge) < 0.05).map(|p| p[1] - p[0]);
            let wide = js::max_of(wide);
            for (way, end) in [(-1., ends[0]), (1., ends[1])] {
                ends_light::corner(b, st, look, [edge, s], wide, way, end, floor);
            }
        }
    }
    if let Some(shut) = shut {
        for &[edge, s] in &faces {
            for (way, end) in [(-1., ends[0]), (1., ends[1])] {
                close(b, st, &shut, [edge, s], way, end, floor);
            }
        }
    }
    if stop {
        // The same edge for the trains of both directions, on a main track and
        // not on the loop behind it.
        let key = |f: &[f64; 2]| (f[0] * b.course.dir < 0., js::abs(f[0]));
        if let Some(&[edge, s]) = faces.iter().min_by(|p, q| key(p).partial_cmp(&key(q)).unwrap()) {
            wall_stop(b, st, edge, s, floor);
        }
    }
}

pub(super) fn close(b: &Batch, st: &Platform, &Shut { rail, panes, door }: &Shut, [edge, s]: [f64; 2], way: f64, end: f64, f: f64) {
    const LEAF: u32 = 0xb3b7b9;
    let c = &b.course;
    let at = |u: f64| c.shift(st.d, way * (c.half_train + panes + u));
    let x = edge + s * WALL;
    placed("closing", at(0.), edge);
    // The door is flush with the screens on both sides, under the same head.
    if door > 0. {
        let mid = at(DOOR / 2.);
        b.box_(Mat::BASE, mid, x, f + 1.12, 0.16, 2.12, DOOR - 0.06, LEAF);
        b.box_(Mat::BASE, mid, x, f + 0.03, 0.2, 0.06, DOOR, 0x777f82);
        b.box_(Mat::BASE, mid, x, f + (2.2 + HIGH) / 2., 0.24, HIGH - 2.2, DOOR, 0xa9adb0);
        add_detail(b, b.coord(mid, x, f), "Platform service door", |b, lod| {
            for face in [-1., 1.] {
                let q = x + face * 0.083;
                // The gap around the leaf.
                for u in [0.035, DOOR - 0.035] {
                    b.box_(Mat::RUBBER, at(u), q, f + 1.12, 0.012, 2.12, 0.012, 0x2b2f31);
                }
                b.box_(Mat::RUBBER, mid, q, f + 2.18, 0.012, 0.014, DOOR - 0.07, 0x2b2f31);
            }
            if lod == Lod::Near {
                // Hinges at the pier, the handle at the other side, both towards the platform.
                let q = x + s * 0.09;
                for y in [0.35, 1.12, 1.9] {
                    b.box_(Mat::STEEL, at(DOOR - 0.05), q, f + y, 0.02, 0.12, 0.05, 0x8d9295);
                }
                b.box_(Mat::STEEL, at(0.11), q, f + 1.05, 0.02, 0.14, 0.045, 0x8d9295);
                b.box_(Mat::STEEL, at(0.15), q + s * 0.022, f + 1.07, 0.02, 0.022, 0.12, 0x6d7275);
                // Rivets along both sides of the leaf.
                for i in 0..8 {
                    for u in [0.07, DOOR - 0.09] {
                        b.box_(Mat::STEEL, at(u), x + s * 0.082, f + 0.2 + 0.26 * f64::from(i), 0.006, 0.014, 0.014, 0x8f9497);
                    }
                }
            }
        });
    }
    b.box_(Mat::BASE, at(door + PIER / 2.), x, f + HIGH / 2., 0.26, HIGH, PIER, 0xa3a8ab);
    let from = door + PIER;
    // A pale case high on the outer face of the pier, kept off the edge.
    if !matches!(&*st.stop.code, "138" | "114" | "115" | "141" | "K115") {
        let (wide, high, y) = if rail == Rail::Glass { (0.32, 0.6, 1.75) } else { (0.24, 0.75, 1.95) };
        let q = edge + s * (0.06 + wide / 2.);
        b.box_(Mat::PAINT, at(from + 0.07), q, f + y, wide, high, 0.14, 0xdcd8c8);
        if rail == Rail::Glass {
            for i in 0..5 {
                b.box_(Mat::PAINT, at(from + 0.143), q, f + y - 0.22 + 0.11 * f64::from(i), wide - 0.04, 0.03, 0.008, 0xbdb9a9);
            }
        }
    }
    if rail == Rail::Open {
        return;
    }
    // Panels of about 2 m as far as the bars across the end of the platform.
    let start = at(from + 0.2);
    let long = (end - start) * way - 0.08;
    if long < 0.45 {
        return;
    }
    let x = if rail == Rail::Back { edge + s * STRIP } else { x };
    let n = js::ceil(long / 2.1);
    for i in js::range(0., n) {
        let [p, q] = [i, i + 1.].map(|j| start + way * long * j / n);
        hoop(b, [js::min(p, q) + 0.04, js::max(p, q) - 0.04], x, f, rail);
    }
}
/// One rounded frame of steel tube along the edge, 1.2 m high.
fn hoop(b: &Batch, [p, q]: [f64; 2], x: f64, f: f64, rail: Rail) {
    const TOP: f64 = 1.18;
    const BEND: f64 = 0.12;
    let at = |d: f64, y: f64| b.coord(d, x, f + y);
    let [_, steel] = sky(b);
    let tube = |a: Vector3, z: Vector3, r: f64| b.rod(steel, a, z, r, STEEL, 0.);
    for (d, way) in [(p, 1.), (q, -1.)] {
        tube(at(d, 0.), at(d, TOP - BEND), 0.025);
        let knee = (d + way * BEND * 0.3, TOP - BEND * 0.3);
        tube(at(d, TOP - BEND), at(knee.0, knee.1), 0.025);
        tube(at(knee.0, knee.1), at(d + way * BEND, TOP), 0.025);
        b.pole(steel, d, x, f + 0.008, 0.05, 0.016, 0x8a8f92);
    }
    tube(at(p + BEND, TOP), at(q - BEND, TOP), 0.025);
    for y in [1.03, 0.13] {
        tube(at(p, y), at(q, y), 0.018);
    }
    if rail == Rail::Glass {
        b.box_(Mat::GLASS, (p + q) / 2., x, f + 0.58, 0.012, 0.84, q - p - 0.08, 0xc4d6d8);
        return;
    }
    let n = js::ceil((q - p) / 0.14);
    for i in js::upto(1., n, 1.) {
        b.pole(steel, p + (q - p) * i / n, x, f + 0.58, 0.01, 0.9, STEEL);
    }
}

/// Pyeongtaek (#3638): the button that stops the trains is on the screen doors,
/// right beside a door. One was seen; which door it is, is an estimate.
fn stop_on_screens(c: &Course, st: &Platform) -> bool {
    !bare() && c.line.code.starts_with("K1") && &*c.line.code != "K1G" && &*st.stop.code == "P165"
}
fn wall_stop(b: &Batch, st: &Platform, edge: f64, s: f64, f: f64) {
    const ORANGE: u32 = 0xdf5a22;
    let c = &b.course;
    let t = &c.line.train;
    let aim = st.d - 33. * c.dir;
    let mut door = f64::INFINITY;
    for i in js::range(0., t.count) {
        for dz in t.doors.iter() {
            let d = c.shift(c.car(st.d, i), -dz);
            if js::abs(d - aim) < js::abs(door - aim) {
                door = d;
            }
        }
    }
    // Past the post of the door, clear of the opening.
    let d = door + c.dir * (js::max(1.96, t.door_width + 0.44) / 2. + 0.17);
    let x = edge + s * (WALL + 0.12);
    // Not one of the table: it is on the screens and faces the platform.
    placed("wall stop", d, edge);
    add_detail(b, b.coord(d, x, f), "Platform stop button", |b, _| {
        // A yellow case on the floor, a striped strip and the plate over it.
        let slab = |out: f64, deep: f64, y: f64, high: f64, wide: f64, color: u32| {
            b.box_(Mat::PAINT, d, x + s * (out + deep / 2.), f + y, deep, high, wide, color);
        };
        slab(0., 0.13, 0.57, 1.14, 0.24, 0xe4b21f);
        slab(0.13, 0.004, 0.62, 0.86, 0.18, 0xcf9f18);
        slab(0., 0.02, 1.3, 0.32, 0.12, 0xf0efe9);
        for i in 0..4 {
            slab(0.02, 0.003, 1.18 + 0.08 * f64::from(i), 0.035, 0.12, 0xb8252a);
        }
        slab(0., 0.05, 1.66, 0.37, 0.28, 0xe8b52a);
        slab(0.05, 0.004, 1.66, 0.35, 0.24, ORANGE);
        for y in [1.8, 1.75] {
            slab(0.054, 0.003, y, 0.03, 0.19, 0xf3efe6);
        }
        slab(0.054, 0.003, 1.61, 0.15, 0.15, 0xf3efe6);
        slab(0.057, 0.02, 1.61, 0.06, 0.06, 0x2a2326);
    });
}

/// Gimyujeong (#37602): under the two red plates a slim board stands against
/// the column down to the floor, with an orange intercom at its head. The
/// letters down the board are drawn as one pale line.
pub(super) fn emergency_post(f: &Frame<'_>) {
    const RED: u32 = 0xd0262b;
    f.block(0., 0.92, 0.04, 0.25, 1.84, 0.08, 0xb9bdbf);
    f.block(0., 0.8, 0.083, 0.2, 1.34, 0.008, RED);
    f.block(0., 1.65, 0.09, 0.2, 0.34, 0.02, 0xe0561f);
    f.block(0., 1.76, 0.102, 0.12, 0.06, 0.006, 0x3fae63);
    f.block(0., 1.62, 0.102, 0.045, 0.045, 0.012, 0xf1f0ea);
    f.block(0., 1.54, 0.102, 0.11, 0.03, 0.006, 0x34383a);
    // The picture of a receiver in a ring.
    f.block(0., 1.34, 0.089, 0.12, 0.12, 0.004, 0xf1f0ea);
    f.block(0., 1.34, 0.092, 0.085, 0.085, 0.004, RED);
    f.block(0., 1.34, 0.095, 0.025, 0.06, 0.004, 0xf1f0ea);
    f.block(0., 0.72, 0.089, 0.045, 0.78, 0.004, 0xf1f0ea);
    f.block(0., 0.06, 0.086, 0.2, 0.1, 0.008, 0xe6e6e2);
}

/// Plates on the railing beside the through road: yellow at Jungdong (#4334),
/// Bugae (#4330), Ganseok (#4320, #20491) and Dowon (#29154), white at
/// Oryu-dong (#34622), here without its words. Every fifth panel is an
/// estimate. `edge`, `out` and the panels are those of `express_fence`.
pub(crate) fn warnings(b: &Batch, stop: &str, a: f64, z: f64, edge: f64, out: f64, f: f64) {
    let yellow = match stop {
        _ if bare() => return,
        "149" | "151" | "155" | "159" => true,
        "144" => false,
        _ => return,
    };
    let n = js::ceil((z - a) / 2.15);
    let pitch = (z - a) / n;
    let x = edge - out * 0.28;
    for i in js::upto(2., n, 5.) {
        // The same panel from either direction.
        let bay = if b.course.dir > 0. { i } else { n - 1. - i };
        let d = a + (bay + 0.5) * pitch;
        placed("warning", d, x);
        b.box_(Mat::STEEL, d, x, f + 0.9, 0.016, 0.5, 0.66, 0xb8bbb9);
        if yellow {
            b.face(mat("caution-plate"), d, x - out * 0.011, f + 0.9, 0.64, 0.48, -out * HALF, 0xffffff, 0.);
        } else {
            b.box_(Mat::PAINT, d, x - out * 0.01, f + 0.9, 0.006, 0.48, 0.64, 0xf1f1ee);
            b.box_(Mat::PAINT, d, x - out * 0.014, f + 1., 0.004, 0.09, 0.44, 0xb8302c);
        }
    }
}

/// Jungnang (#30435): a small yellow plate to the right of the white one, if
/// the panel of the railing, `wide` across, has room for both.
pub(super) fn yellow_plate(b: &Batch, d: f64, way: f64, x: f64, y: f64, white: f64, wide: f64) {
    let aside = white / 2. + 0.14;
    if aside + 0.1 > wide / 2. {
        return;
    }
    let x = x + way * aside;
    b.box_(Mat::PAINT, d, x, y + 0.03, 0.18, 0.3, 0.012, 0xe6ac20);
    for (up, w) in [(0.1, 0.11), (0.03, 0.13), (-0.02, 0.13)] {
        b.box_(Mat::PAINT, d - way * 0.008, x, y + up, w, 0.018, 0.004, 0x3a3020);
    }
}

/// Tall cream cabinets with louvres in the narrow face, against a column near
/// the end of the platform: Singil (#5429) and Donong (#4521).
pub(super) fn louvres(columns: &Columns<'_>) {
    let (b, c) = (columns.b, &columns.b.course);
    if !louvred(&c.line.code, columns.stop) {
        return;
    }
    for i in columns.pick(&LOUVRE, &[]) {
        let at = &columns.list[i];
        placed("louvre", at.d, at.x);
        let yaw = b.frame(at.d).yaw + if columns.way() > 0. { js::PI } else { 0. };
        let p = b.coord(at.d + columns.way() * at.r, at.x, at.floor);
        add_detail(b, p, "Platform louvre cabinet", |b, lod| {
            let f = Frame::new(b, p, yaw);
            f.block(0., 1., 0.36, 0.38, 1.9, 0.6, 0xe3dcc4);
            f.block(0., 0.03, 0.36, 0.36, 0.06, 0.58, 0x5b5a55);
            f.block(0., 1.96, 0.36, 0.42, 0.03, 0.64, 0xcfc8b1);
            if lod == Lod::Near {
                for j in 0..16 {
                    f.block(0., 0.3 + 0.1 * f64::from(j), 0.662, 0.26, 0.022, 0.008, 0x9c967f);
                }
            }
        });
    }
}

pub(super) const LOUVRE: [f64; 1] = [83.];
pub(super) fn louvred(line: &str, stop: &str) -> bool {
    !bare() && matches!(home(line, stop), ("K1", "138") | ("Kc", "K124"))
}

/// How far the unit below reaches past the machines.
pub(super) fn pay_reach(line: &str, stop: &str) -> f64 {
    pay_gap(line, stop, true).map_or(0., |gap| gap + PAY_WIDE)
}
const PAY_WIDE: f64 = 0.4;
/// From the machines to the unit, past the ends of the booth. A square one has
/// a cupboard on one side.
fn pay_gap(line: &str, stop: &str, cupboard: bool) -> Option<f64> {
    if bare() || !matches!(home(line, stop), ("Kc", "K331") | ("Kf", "P134") | ("K1", "P165")) {
        return None;
    }
    Some(match booth(line, stop) {
        Some(booth) if !booth.round && cupboard => 1.21,
        Some(_) => 0.23,
        None => 0.05,
    })
}
/// A slim unit for cards at the right end of the machines: Geumchon (#40401),
/// Gapyeong (#53945) and Pyeongtaek (#37440). `d`, `x` and `s` are those of
/// the row and `count` its machines.
#[allow(clippy::too_many_arguments)]
pub(super) fn pay_unit(b: &Batch, stop: &str, d: f64, x: f64, s: f64, floor: f64, count: usize, along: f64) {
    let Some(gap) = pay_gap(&b.course.line.code, stop, s * along > 0.) else { return };
    let d = d + s * (count as f64 * 0.62 + gap + PAY_WIDE / 2.);
    let x = x + s * 0.18;
    placed("pay", d, x);
    add_detail(b, b.coord(d, x, floor), "Platform payment unit", |b, _| {
        let front = |out: f64, y: f64, high: f64, wide: f64, color: u32| {
            b.box_(Mat::PAINT, d, x + s * (0.17 + out), floor + y, 0.008, high, wide, color);
        };
        b.box_(Mat::PAINT, d, x, floor + 0.79, 0.34, 1.5, PAY_WIDE, 0x8d9b9d);
        b.box_(Mat::BASE, d, x, floor + 0.02, 0.3, 0.04, 0.36, 0x4b5052);
        front(0.004, 1.0, 0.98, 0.34, 0x3f7f86);
        front(0.009, 1.3, 0.2, 0.26, 0x16242c);
        front(0.009, 1.06, 0.12, 0.13, 0x24282a);
        front(0.009, 0.8, 0.05, 0.2, 0xdfe3e2);
    });
}

/// Seobinggo (#39958): a red extinguisher on the floor inside the glass waiting
/// room, by its door. `d` and `x` are the middle of the room.
pub(crate) fn room_bottle(b: &Batch, stop: &str, d: f64, x: f64, floor: f64) {
    if bare() || stop != "K112" {
        return;
    }
    bottle(b, d + 2.25 * b.course.dir, x - 0.7 * b.course.dir, floor);
}
/// A red extinguisher that stands on the floor.
pub(crate) fn bottle(b: &Batch, d: f64, x: f64, floor: f64) {
    if bare() {
        return;
    }
    let p = b.coord(d, x, floor);
    placed("bottle", d, x);
    let yaw = b.frame(d).yaw + if b.course.dir > 0. { 0. } else { js::PI };
    add_detail(b, p, "Platform extinguisher", |b, lod| {
        kit::model(b, p, yaw, 0, lod, Kind::Extinguisher);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::lane_station::on_map;
    use crate::scene::pieces::{points, put};
    use crate::scene::turnout::platform_end;
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;

    fn course(db: &Arc<Database>, line: &str, dir: f64) -> Arc<Course> {
        let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
        let (plan, tracks) = departure(db, line, start, dir, None, None);
        Arc::new(Course::new(&plan.line, dir, &tracks))
    }

    /// Nothing reaches the swept vehicle, and the service doors stand beyond
    /// the last door of the train.
    #[test]
    fn ends_of_the_screens_clear_the_train() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let gyeongchun = ["P122", "P128", "P129", "P131", "P134", "P139"].map(|code| ("Kf", code));
        let others = [("K1", "138"), ("K1S", "138"), ("Kc", "K112"), ("K4", "452"), ("K1S", "P149"), ("K4", "443"), ("K1S", "P165")];
        let ansan = [("K4", "447"), ("Kd", "K251")];
        let gyeonggang = ["K412", "K413", "K416", "K417"].map(|code| ("Kh", code));
        let plain = [("K1", "114"), ("K1", "115"), ("K1", "141"), ("Kc", "K115")];
        // Everything that is wrong, told at the end.
        let mut wrong: Vec<String> = vec![];
        for (line, code) in others.into_iter().chain(gyeongchun).chain(gyeonggang).chain(ansan).chain(plain) {
            for dir in [1., -1.] {
                let c = course(&db, line, dir);
                let st = c.stations.iter().find(|st| &*st.stop.code == code).unwrap();
                // Trains of both directions can see the model of one of them.
                let stand = on_map(&c, st).filter(|s| s.home.course.line.code == c.line.code);
                let (c, st) = stand.as_ref().map_or((&c, st), |s| (&s.home.course, &s.st));
                let edge = st.side * st.edge;
                let platform = if st.side > 0. { [edge, edge + 6.] } else { [edge - 6., edge] };
                let ends = [platform_end(c, st, -1.), platform_end(c, st, 1.)];
                let floor = c.line.train.floor - 0.026;
                let b = Batch::new(c, &kit, "platform");
                PLACED.with_borrow_mut(Vec::clear);
                // The far edge is on the loop. It has no button.
                let far = edge + st.side * 6.;
                let screened = if code == "P165" { vec![far, edge] } else { vec![edge, edge] };
                dress(&b, st, &screened, &[platform], ends, floor);
                if code == "P165" {
                    let there = PLACED.with_borrow(|p| p.first().is_some_and(|p| (p.2 - edge).abs() < 0.01));
                    if !there {
                        wrong.push(format!("{line} {dir} {code}: {:?}, the edge at {edge:.2}", PLACED.with_borrow(Vec::clone)));
                    }
                }
                let want: usize = if code == "P165" { 1 } else { 2 };
                let count: usize = PLACED.with_borrow(Vec::len);
                if count != want {
                    wrong.push(format!("{line} {dir} {code}: {count} buttons, not {want}"));
                }
                if let Some([from, to]) = span(c, st) {
                    let last = (0..c.line.train.count as usize).map(|i| c.car(st.d, i as f64));
                    let reach = c.length_of_car / 2.;
                    let beyond = last.clone().all(|d| d - reach > from && d + reach < to);
                    if !beyond {
                        wrong.push(format!("{line} {dir} {code}: the train reaches past {from:.1} to {to:.1}"));
                    }
                    let within = from > ends[0] + 1. && to < ends[1] - 1.;
                    if !within {
                        wrong.push(format!("{line} {dir} {code}: {from:.1} to {to:.1} on a platform of {ends:.1?}"));
                    }
                }
                let model = b.finish();
                let mut bodies = std::collections::BTreeMap::new();
                let mut spare_of = |model: &crate::model::Model| {
                    let mut spare = f64::INFINITY;
                    for q in points(model) {
                        // The distance along the line, in three steps.
                        let mut d = st.d;
                        for _ in 0..3 {
                            let axis = c.frame(d);
                            d += (q.x - axis.x) * axis.dx + (q.z - axis.z) * axis.dz;
                        }
                        let axis = c.frame(d);
                        let side = st.side * c.layout_sign(d);
                        let lateral = axis.flat(-(q.x - axis.x) * axis.dz + (q.z - axis.z) * axis.dx) * side;
                        let body = *bodies.entry((d * 2.).round() as i64).or_insert_with(|| {
                            let extent = c.length_of_car / 2.;
                            (-20..=20).fold(c.line.train.width / 2., |body: f64, step| {
                                let z = f64::from(step) * extent / 20.;
                                body.max(c.body_edge(c.shift(d, z), z, st.side, None))
                            })
                        });
                        spare = spare.min(lateral - body);
                    }
                    spare
                };
                let spare = spare_of(&model);
                // A box or a mesh on the track would be seen.
                if put(c, &kit, [st.d, 0.0_f64, 1.0_f64]).iter().any(|m| spare_of(m) > 0.0_f64) {
                    wrong.push(format!("{line} {dir} {code}: a thing on the track is not seen"));
                }
                println!("{line} {dir:+} {code}: {spare:.3} m to the train");
                let roomy = spare > 0. && spare.is_finite();
                if !roomy {
                    wrong.push(format!("{line} {dir} {code}: {spare:.3} m to the train"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn bare_stations_have_none_of_it() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let c = course(&db, "K1", 1.);
        let st = c.stations.iter().find(|st| &*st.stop.code == "138").unwrap();
        super::super::super::super::BARE.set(true);
        let b = Batch::new(&c, &kit, "platform");
        let edge = st.side * st.edge;
        dress(&b, st, &[edge], &[[edge, edge + 6.], [edge - 6., edge]], [st.d - st.half, st.d + st.half], 1.1);
        warnings(&b, "149", st.d - 100., st.d + 100., edge, st.side, 1.1);
        let (none, model) = (span(&c, st).is_none(), b.finish());
        super::super::super::super::BARE.set(false);
        assert!(none && model.draws.is_empty());
    }
}
