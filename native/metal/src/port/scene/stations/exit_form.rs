//! src/scene/stations/exit-form.ts
use super::seohae_exits::{number, pillar};
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, Material, WEB_LOOK, mat};
use crate::scene::exit_seen::{kit, seen};
use crate::scene::exit_shape::{Shape, exit_shape, listed};
use crate::scene::stations::lean_exits::lean;
use crate::scene::geometry::Batch;
use crate::scene::stairwell::ESCALATOR_WELL;
use crate::scene::stations::line2_mouths::lining;
use crate::scene::stations::moving_stairs::{Rig, Side, street_head};
use crate::scene::subway_entrances::Entrance;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock};

// Street furniture read from photographs of each exit. Exits that are not
// listed keep the plain shape. Sources in docs/seoul-exit-form.md.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lists<'a> {
    #[serde(borrow)]
    teal: HashSet<&'a str>,
    black: HashSet<&'a str>,
    blue: HashSet<&'a str>,
    slope: HashSet<&'a str>,
    stone: HashSet<&'a str>,
    iron: HashSet<&'a str>,
    round: HashSet<&'a str>,
    cap: HashSet<&'a str>,
    pier: HashSet<&'a str>,
    visor: HashSet<&'a str>,
    truss: HashSet<&'a str>,
    gable: HashSet<&'a str>,
    fan: HashSet<&'a str>,
    city: HashSet<&'a str>,
    flare: HashSet<&'a str>,
    beak: HashMap<&'a str, Hand>,
    #[serde(rename = "poleSide")]
    pole_side: HashMap<&'a str, Stand>,
    /// The post that carries the plate about the facilities.
    plate: HashMap<&'a str, Hand>,
    bow: HashSet<&'a str>,
    barrel: HashSet<&'a str>,
    shell: HashSet<&'a str>,
    head: HashMap<&'a str, Head>,
    /// Risers between the pavement and the landing.
    steps: HashMap<&'a str, f64>,
    mouth: HashMap<&'a str, &'a str>,
    /// `#rrggbb`.
    glaze: HashMap<&'a str, Vec<&'a str>>,
}
static LISTS: LazyLock<Lists<'static>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../data/exit-form.json")).unwrap());

/// Side as one walks in. The local +u is on the left.
#[derive(Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Hand {
    Left,
    Right,
}
/// Where the sign pillar stands, as one walks in: beside the mouth, or behind
/// the far end of the stairs.
#[derive(Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stand {
    Left,
    Right,
    Back,
}

/// Sign pillar beside an exit. The dark kits of Line 9 and of Incheon stand on
/// the ground like the black one, Korail's hangs on a pole like the teal one.
#[derive(Clone, Copy, PartialEq)]
pub enum Totem {
    Teal,
    Black,
    /// Korail stations of the Ilsan, Gwacheon and Ansan lines.
    Blue,
    Grey,
    Amber,
    /// Incheon Line 1: a pale head over sky blue (23512, 18536), its successor
    /// with a yellow number (1150, 23991), and the lantern pillars of Songdo
    /// (19016, 24858).
    Sky,
    Aqua,
    Plum,
    /// Slate all the way up, only the number is yellow (18601, 19015).
    Slate,
}
impl Totem {
    /// Body and head as printed, and the body behind them.
    fn colours(self) -> (&'static str, &'static str, u32) {
        match self {
            Totem::Teal => ("#1f5a60", "#f0b51e", 0x1c3c40),
            Totem::Black => ("#25242b", "#f0b51e", 0x25242b),
            Totem::Blue => ("#2456a8", "#f0b51e", 0x1d3f78),
            Totem::Grey => ("#45484c", "#f0b51e", 0x45484c),
            Totem::Amber => ("#575049", "#ee8a2a", 0xb3b0a9),
            Totem::Sky => ("#5f8fcb", "#dedccb", 0x5f8fcb),
            Totem::Aqua => ("#2f9fd0", "#f2c62a", 0x2f9fd0),
            Totem::Plum => ("#41343b", "#e79a35", 0x41343b),
            Totem::Slate => ("#46494e", "#46494e", 0x46494e),
        }
    }
}
/// What stands over the mouth of a sloping roof.
#[derive(Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Head {
    Board,
    Frame,
    Lip,
}
pub struct ExitForm {
    /// Risers between the pavement and the landing, 0 without a landing.
    pub steps: f64,
    pub pole: Option<Totem>,
    pub slope: bool,
    pub stone: bool,
    pub iron: bool,
    pub round: bool,
    /// Thick metal roof with round corners over open sides.
    pub cap: bool,
    /// Two broad stone piers below a thin tilted roof.
    pub pier: bool,
    pub visor: bool,
    /// Solid roof on lattice beams.
    pub truss: bool,
    /// The lattice beams carry a low gable.
    pub gable: bool,
    /// Standard canopy of the city's operator.
    pub city: bool,
    /// Side of the local `u` where its roof juts out.
    pub beak: Option<f64>,
    /// Side of the local `u` of the post with `facility_plate`.
    pub plate: Option<f64>,
    /// Struts fan out below the rim of a bowed roof.
    pub fan: bool,
    /// Thin roof that rises and widens towards the street.
    pub flare: bool,
    /// The sloping roof bends down to the kerb at the far end.
    pub bow: bool,
    /// Half barrel behind a straight lintel.
    pub barrel: bool,
    /// Glass on a net of tubes, see shell_roof.rs.
    pub shell: bool,
    pub head: Option<Head>,
    /// Lanes from left to right as seen from the street: `s` for stairs, `e`
    /// for an escalator.
    pub mouth: Option<&'static str>,
    pub glaze: Option<Glaze>,
}
/// Coloured panes over the roof and along the sides.
#[derive(Clone, Copy)]
pub struct Glaze {
    pub roof: u32,
    pub side: Option<u32>,
}
fn across(hand: Hand) -> f64 {
    if hand == Hand::Left { 1. } else { -1. }
}
pub fn exit_form(e: &Entrance) -> ExitForm {
    let id = &*format!("{}/{}", e.station, e.exit);
    let lists = &*LISTS;
    let paint = |c: &&str| u32::from_str_radix(&c[1..], 16).unwrap();
    let row = seen(e);
    let mut form = ExitForm {
        steps: lists.steps.get(id).copied().unwrap_or_else(|| super::seohae_exits::steps(id)),
        pole: if lists.teal.contains(id) {
            Some(Totem::Teal)
        } else if lists.black.contains(id) {
            Some(Totem::Black)
        } else {
            lists.blue.contains(id).then_some(Totem::Blue)
        },
        slope: lists.slope.contains(id),
        stone: lists.stone.contains(id),
        iron: lists.iron.contains(id),
        round: lists.round.contains(id),
        cap: lists.cap.contains(id),
        pier: lists.pier.contains(id),
        visor: lists.visor.contains(id),
        truss: lists.truss.contains(id),
        gable: lists.gable.contains(id),
        city: lists.city.contains(id),
        beak: lists.beak.get(id).copied().map(across),
        plate: lists.plate.get(id).copied().map(across),
        fan: lists.fan.contains(id),
        flare: lists.flare.contains(id),
        bow: lists.bow.contains(id),
        barrel: lists.barrel.contains(id),
        shell: lists.shell.contains(id),
        head: lists.head.get(id).copied(),
        mouth: lists.mouth.get(id).copied().or_else(|| super::seohae_exits::mouth(id)),
        glaze: lists.glaze.get(id).map(|c| Glaze { roof: paint(&c[0]), side: c.get(1).map(paint) }),
    };
    let Some(row) = row else { return form };
    form.steps = row.steps.unwrap_or(form.steps);
    form.mouth = row.mouth.or(form.mouth);
    form.stone = row.stone.unwrap_or(form.stone);
    form.iron = row.iron.unwrap_or(form.iron);
    form.city = row.city.unwrap_or(form.city);
    if let Some(pole) = row.pole {
        form.pole = pole.totem();
    }
    // A roof that was read again replaces the one listed before.
    if row.kit.is_some() || row.roof.is_some() {
        let roof = kit(e, "form").unwrap_or("");
        (form.slope, form.bow) = (roof == "slope" || roof == "bow", roof == "bow");
        (form.cap, form.pier, form.flare) = (roof == "cap", roof == "pier", roof == "flare");
        (form.truss, form.gable, form.fan, form.barrel, form.shell, form.visor, form.round) = Default::default();
        (form.head, form.glaze) = (None, None);
    }
    if wangsimni_four(e) {
        form.stone = true;
        form.iron = true;
    }
    form
}
/// `block(mat, u, h, v, width, height, depth, color)`
pub type Block<'a> = &'a dyn Fn(Mat, f64, f64, f64, f64, f64, f64, u32);
/// The entrance's own axes: `u` across the mouth, `v` into the stairs.
pub struct Site<'a> {
    pub point: &'a dyn Fn(f64, f64, f64) -> Vector3,
    pub block: Block<'a>,
    pub ground: &'a dyn Fn(f64, f64) -> f64,
    pub frame: u32,
    pub glaze: Option<Glaze>,
}
impl Site<'_> {
    /// Material and colour of a pane, plain unless it is coloured.
    pub fn pane(&self, color: Option<u32>, plain: u32) -> (Mat, u32) {
        color.map_or((Mat::GLASS, plain), |c| (TINTED, c))
    }
}
/// Coloured panes let half of the light through, plain ones nearly all.
pub const TINTED: Mat = mat("dangsan-skylight");
pub const PANE: u32 = 0x87bfc7;

pub const RISER: f64 = 0.155;
/// Granite landing in front of the mouth and the steps up to it. The number of
/// risers is counted on photographs, their size and the landing are estimates.
/// Warning blocks with rows of studs. `at` takes the local across and along.
pub fn studs(b: &Batch, at: &dyn Fn(f64, f64) -> Vector3, [u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) {
    b.quad(Mat::BUMPS, at(u0, v1), at(u1, v1), at(u1, v0), at(u0, v0), GUIDE, 0.3);
}
/// A flat piece of guide blocks in the open.
pub fn guide_blocks(b: &Batch, key: Mat, corners: [Vector3; 4]) {
    b.floor_quad(key, corners, GUIDE, 0.3);
}
/// Shade over the print of the guide blocks in the open.
pub const GUIDE: u32 = 0xffeccf;
/// A slope takes the place of the steps on one side: the side of the local `u` and its share of
/// the width, read off the photographs (42393, 20717, 20757, 1155).
fn slope_beside(e: &Entrance) -> Option<(f64, f64)> {
    if crate::material::WEB_LOOK {
        return None;
    }
    // Someone who walks in has the local +u on the left.
    match (e.station, e.exit) {
        ("정발산", "3") => Some((-1., 0.4)),
        ("남부터미널", "5") => Some((1., 0.3)),
        ("보문", "3") => Some((-1., 0.7)),
        ("학동", "2") => Some((1., 0.5)),
        _ => None,
    }
}
/// `steps` is the number that `exit_floor` fits to the pavement in front.
/// Returns how far the lowest step reaches out from the mouth.
pub fn front_steps(b: &Batch, e: &Entrance, s: &Site, steps: f64, skirt: f64) -> f64 {
    let front = -e.length / 2.;
    let [left, right, ahead, _] = e.apron;
    let side = js::min(js::min(left, right), 0.45);
    let [tread, landing] = front_flight(ahead, steps);
    // The pavement at the foot of the steps, from the landing.
    let foot = (s.ground)(0., front - landing - tread * (steps - 1.) - 0.1);
    let skirt = js::max(skirt, 0.25 - foot);
    let slope = slope_beside(e).filter(|_| steps > 1.);
    for i in js::range(0., steps) {
        // Each lower step reaches further out and a little to both sides.
        let reach = landing + tread * i;
        let top = -RISER * i;
        let w = e.width + 2. * js::min(0.15 * i, side);
        let depth = if i > 0. { tread } else { landing };
        let end = front - reach + depth / 2.;
        // The steps end at the slope beside them.
        let (centre, w) = match slope {
            Some((side, share)) if i > 0. => (-side * e.width * share / 2., w - e.width * share),
            _ => (0., w),
        };
        (s.block)(Mat::BASE, centre, (top - skirt) / 2., end, w, top + skirt, depth, if i % 2. != 0. { 0xb1aea7 } else { 0xb8b5ae });
        (s.block)(Mat::BASE, centre, top - 0.012, front - reach + 0.012, w, 0.03, 0.03, 0xd0cdc6);
        // Joints between the slabs, staggered from step to step (#528, #4661).
        let n = js::max(2., js::round(w / 1.2));
        let shift = if i % 2. != 0. { 0.5 } else { 0. };
        for j in js::range(1. - shift, n) {
            let u = w * (j / n - 0.5);
            if js::abs(u) < w / 2. - 0.2 {
                (s.block)(Mat::BASE, centre + u, (top - skirt) / 2. + 0.0015, end - 0.0015, 0.008, top + skirt, depth, 0x89867f);
            }
        }
    }
    if let Some((side, share)) = slope {
        let edge = side * e.width / 2.;
        let inner = edge - side * e.width * share;
        let [u0, u1] = [js::min(edge, inner), js::max(edge, inner)];
        let near = front - landing;
        // As gentle as the slab in front allows.
        let far = near - js::max(tread * (steps - 1.) + 0.1, js::min(ahead - 0.15 - landing, RISER * steps * 6.));
        let low = (s.ground)((u0 + u1) / 2., far) + 0.012;
        let at = |u: f64, h: f64, v: f64| (s.point)(u, h, v);
        b.quad(Mat::BASE, at(u0, 0., near), at(u1, 0., near), at(u1, low, far), at(u0, low, far), 0xb8b5ae, 1.2);
        for u in [u0, u1] {
            let foot = low - 0.3;
            b.quad(Mat::BASE, at(u, 0., near), at(u, low, far), at(u, foot, far), at(u, foot, near), 0xa9a69f, 1.2);
            b.quad(Mat::BASE, at(u, foot, near), at(u, foot, far), at(u, low, far), at(u, 0., near), 0xa9a69f, 1.2);
        }
    }
    let v = front - landing * 0.45;
    studs(b, &|u, v| (s.point)(u, 0.012, v), [0.25 - e.width / 2., e.width / 2. - 0.25], [v - 0.15, v + 0.15]);
    landing + tread * js::max(0., steps - 1.)
}

#[derive(Clone, Copy)]
pub struct Lane {
    /// Moving steps instead of stairs.
    pub lift: bool,
    pub u: f64,
    pub width: f64,
}
/// Lanes between the side walls. Escalators keep their size, stairs share the
/// rest. Someone who walks in has the local +u on the left.
pub fn lanes(width: f64, mouth: &str) -> Vec<Lane> {
    let room = width - if mouth == "s" { 0.49 } else { 0.62 };
    let count = mouth.chars().filter(|&k| k == 'e').count() as f64;
    let kinds = mouth.len() as f64;
    let stairs = kinds - count;
    let lift = js::min(if stairs != 0. { 1.6 } else { 9. }, room / kinds);
    let step = if stairs != 0. { (room - count * lift) / stairs } else { 0. };
    let mut u = room / 2.;
    let lane = |kind: char| {
        let width = if kind == 'e' { lift } else { step };
        u -= width;
        Lane { lift: kind == 'e', u: u + width / 2., width }
    };
    mouth.chars().map(lane).collect()
}
/// Whether the escalators run between panes: Line 9 (#528, #23705, #4661), and
/// the newest stations by the same rule.
pub fn glazed(e: &Entrance) -> bool {
    matches!(exit_shape(e).shape, Shape::Gate | Shape::Lean(_))
}
// Samgakji 2 (20849). Tape on the inside of the window posts behind the
// entrance. Follow the standard arch supports in subway_entrances. The
// number of bays and the stripe pitch are estimates, not survey dimensions.
fn samgakji_tape(e: &Entrance, point: &dyn Fn(f64, f64, f64) -> Vector3, mut draw: impl FnMut([Vector3; 4], u32)) {
    if (e.node, e.station, e.exit, e.roof, e.wall) != ("2385324666", "삼각지", "2", "arch", "glass") {
        return;
    }
    let bays = (e.length / 1.97).ceil();
    for side in [-1., 1.] {
        // 112 mm posts, with the paint 2 mm clear of the inward face.
        let u = side * (e.width / 2. - 0.13 - 0.058);
        for i in 1..=bays as usize {
            let v = -e.length / 2. + 0.11 + i as f64 * (e.length - 0.22) / bays;
            // Neighbouring stripes share their edges. The two ends are level.
            let edge = |row: i32, dv: f64| {
                let slope = if row == 0 || row == 17 { 0. } else { dv * 0.8 };
                point(u, 1.105 + f64::from(row) * 0.048 + slope, v + side * dv)
            };
            for j in 0..17 {
                draw(
                    [edge(j, -0.05), edge(j, 0.05), edge(j + 1, 0.05), edge(j + 1, -0.05)],
                    if j % 2 == 0 { 0xf7c32d } else { 0x232324 },
                );
            }
        }
    }
}

/// Heads of the escalators in the mouth, from the plates in the floor to the
/// handrails that go down out of sight, and rails between flights of stairs.
/// The slope is that of any escalator, the other sizes are estimates.
/// `panel` paints the steps below, where no hole is dug for real ones.
pub fn escalator_heads(b: &Batch, e: &Entrance, s: &Site, list: &[Lane], panel: bool) {
    let (point, block) = (s.point, s.block);
    let front = -e.length / 2.;
    let brink = front + 2.15;
    samgakji_tape(e, point, |[p, q, r, t], ink| {
        b.quad(Mat::PAINT, p, q, r, t, ink, 1.);
    });
    // Glass at the newer exits, dark steel at the others.
    let side = if glazed(e) { Side::Glass(0x9fb4b6) } else { Side::Steel(0x6f7577) };
    let lifts: Vec<&Lane> = list.iter().filter(|l| l.lift).collect();
    for (i, &&Lane { u, width, .. }) in lifts.iter().enumerate() {
        let back = e.length / 2. - 0.2;
        if panel {
            block(ESCALATOR_WELL, u, 0.036, (brink + back) / 2., width - 0.06, 0.016, back - brink, lining(e));
        }
        block(Mat::STEEL, u, 0.012, (front + 0.62 + brink) / 2., width - 0.06, 0.024, brink - front - 0.62, 0x8d908f);
        let edge = width / 2. - 0.16;
        street_head(b, &|t, q, h| point(q, h, brink + t), [u - edge, u + edge], front + 0.62 - brink, 0.5774, side);
        // Posts with the sensor that starts the steps, black towards the street,
        // with a light over them: green on the right of two, red on the left.
        let enter = i + 1 == lifts.len();
        for k in [-1., 1.] {
            let q = u + k * (width / 2. - 0.09);
            let v = front + 0.62;
            block(Mat::STEEL, q, 0.52, v, 0.13, 1.04, 0.13, 0xb4b6b4);
            block(Mat::BASE, q, 0.03, v, 0.17, 0.06, 0.17, 0x26282a);
            block(Mat::RUBBER, q, 0.6, v - 0.068, 0.09, 0.8, 0.008, 0x1a1c1e);
            block(Mat::LIGHT, q, 0.93, v - 0.074, 0.045, 0.045, 0.006, if enter { 0x35d060 } else { 0xe0303c });
            for h in [0.25, 0.36, 0.47] {
                block(Mat::PAINT, q, h, v - 0.0735, 0.06, 0.06, 0.004, 0xe4e5e1);
            }
        }
    }
    for pair in list.windows(2).filter(|p| !p[0].lift && !p[1].lift) {
        let x = pair[1].u + pair[1].width / 2.;
        let rail = |h: f64, v: f64| point(x, h, v);
        for h in [0.5, 0.9] {
            b.rod(Mat::STEEL, rail(h, front + 0.75), rail(h, front + 1.15), 0.025, s.frame, 0.);
        }
        b.rod(Mat::STEEL, rail(0.9, front + 1.15), rail(0.05, front + 2.75), 0.025, s.frame, 0.);
        for v in [front + 0.75, front + 1.15] {
            b.rod(Mat::STEEL, rail(0., v), rail(0.9, v), 0.025, s.frame, 0.);
        }
    }
}

/// Canopy that follows the stairs down from the mouth. The city's own type has
/// a dark rim and silver ribs. Its roof juts out over one side of the steps,
/// held by a bent post, while a straight dark post carries the other corner.
pub fn sloped_roof(b: &Batch, e: &Entrance, s: &Site, f: &ExitForm) {
    let (point, block, bow) = (s.point, s.block, f.bow);
    let (w, l, tint) = (e.width, e.length, e.tint);
    let edge = w / 2. - 0.13;
    let front = -l / 2.;
    let n = if bow { 8. } else { 5. };
    let (rib, rim, clear) = if f.city { (0x9c9b95, 0x454348, 0xc4ccce) } else { (tint, tint, tint) };
    let h = |t: f64| {
        if bow {
            0.55 + 2.4 * js::sqrt(1. - js::pow(js::max(0., (t - 0.05) / 0.97), 2.2))
        } else {
            2.9 - 1.42 * js::pow(js::max(0., (t - 0.12) / 0.88), 1.35)
        }
    };
    let at = |u: f64, i: f64, k: f64| point(u, h(i / n) + k, front + l * i / n);
    let (roof, over) = s.pane(s.glaze.map(|g| g.roof), clear);
    let (pane, tone) = s.pane(s.glaze.and_then(|g| g.side), PANE);
    for i in js::upto(0., n, 1.) {
        let far = [at(-w / 2., i + 1., 0.05), at(w / 2., i + 1., 0.05)];
        b.quad(roof, at(-w / 2., i, 0.05), far[0], far[1], at(w / 2., i, 0.05), over, 1.);
        if roof == TINTED {
            b.quad(roof, at(w / 2., i, 0.05), far[1], far[0], at(-w / 2., i, 0.05), over, 1.);
        }
        for side in [-1., 1.] {
            let u = side * edge;
            b.rod(Mat::STEEL, at(u, i, 0.), at(u, i + 1., 0.), 0.075, rim, 0.16);
            let (from, to) = (point(u, 1.07, front + l * i / n), point(u, 1.07, front + l * (i + 1.) / n));
            b.quad(pane, from, to, at(u, i + 1., 0.), at(u, i, 0.), tone, 1.);
            if pane == TINTED {
                b.quad(pane, at(u, i, 0.), at(u, i + 1., 0.), to, from, tone, 1.);
            }
        }
    }
    for i in js::through(0., n, 1.) {
        let v = js::min(l / 2. - 0.07, js::max(front + 0.07, front + l * i / n));
        let top = h(i / n);
        for side in [-1., 1.] {
            let tone = if i != 0. || Some(side) == f.beak { rib } else { rim };
            block(Mat::STEEL, side * edge, (1.03 + top) / 2., v, 0.11, top - 1.03, 0.11, tone);
        }
        block(Mat::STEEL, 0., top - 0.02, v, w, 0.1, 0.1, if i != 0. { rib } else { rim });
    }
    if f.city {
        for i in js::upto(0., n, 1.) {
            b.rod(Mat::STEEL, at(0., i, 0.), at(0., i + 1., 0.), 0.03, rib, 0.);
        }
    }
    if let Some(o) = f.beak {
        let out = js::min(1., e.apron[2] - 0.2);
        let tip = |k: f64| point(o * (w / 2. + 0.02), 2.9 + k, front - out);
        let near = |k: f64| point(-o * (w / 2. + 0.02), 2.9 + k, front);
        let far = |k: f64| point(o * (w / 2. + 0.02), 2.9 + k, front);
        // Both sides of the glass, as one looks up at it from the steps.
        b.quad(Mat::GLASS, near(0.05), far(0.05), tip(0.05), near(0.05), 0xc4ccce, 1.);
        b.quad(Mat::GLASS, near(0.05), tip(0.05), far(0.05), near(0.05), 0xc4ccce, 1.);
        b.rod(Mat::STEEL, near(0.), tip(0.), 0.09, rim, 0.2);
        b.rod(Mat::STEEL, tip(0.), far(0.), 0.08, rim, 0.18);
        b.rod(Mat::STEEL, point(0., 2.88, front - out * 0.48), point(0., 2.88, front), 0.03, rib, 0.);
        block(Mat::STEEL, -o * edge, 1.44, front + 0.06, 0.2, 2.9, 0.2, rim);
        let bend = |t: f64| {
            let turn = t * js::PI / 2.;
            let reach = (out * 0.86 + 0.1) * js::pow(1. - js::cos(turn), 1.25);
            point(o * edge, 1.03 + 1.8 * js::sin(turn), front + 0.1 - reach)
        };
        for k in js::range(0., 6.) {
            b.rod(Mat::STEEL, bend(k / 6.), bend((k + 1.) / 6.), 0.06, rib, 0.17);
        }
    }
    if f.fan {
        // Struts spread from one foot on each kerb to the rim of the roof.
        for side in [-1., 1.] {
            for t in [0.3, 0.46, 0.62] {
                let u = side * (edge + 0.09);
                b.rod(Mat::STEEL, point(u, 0.98, front + l * 0.74), point(u, h(t) - 0.03, front + l * t), 0.07, 0xa9afb0, 0.16);
            }
        }
    }
    if bow {
        // A flat lip shelters the steps.
        let out = js::min(0.7, e.apron[2] - 0.2);
        block(Mat::STEEL, 0., 2.98, front - out / 2., w + 0.16, 0.1, out, 0xb3b7b5);
    }
}

/// Front of a sloping roof. Hyehwa carries a pale board between leaning blue
/// pipes, Dongguk University a broad bright frame, Seonbawi a level glass lip.
pub fn roof_head(b: &Batch, e: &Entrance, s: &Site, kind: Head) {
    let (point, block) = (s.point, s.block);
    let (w, front) = (e.width, -e.length / 2.);
    let edge = w / 2. - 0.13;
    let room = e.apron[2] - 0.2;
    match kind {
        Head::Board => {
            let out = js::min(0.75, room);
            let blue = 0x7fbfe0;
            // The pipes lean back towards the roof and draw together as they rise.
            let at = |side: f64, t: f64| point(side * (edge - 0.16 * t), 0.1 + 3.75 * t, front - out * (1. - t));
            for side in [-1., 1.] {
                b.rod(Mat::PAINT, at(side, 0.), at(side, 1.), 0.075, blue, 0.);
                b.rod(Mat::PAINT, at(side, 0.72), point(side * edge, 2.86, front + 0.1), 0.05, blue, 0.);
            }
            for t in [0.7, 0.97] {
                b.rod(Mat::PAINT, at(-1., t), at(1., t), 0.06, blue, 0.);
            }
            b.quad(Mat::BASE, at(-1., 0.71), at(1., 0.71), at(1., 0.96), at(-1., 0.96), 0xe4e6dc, 1.);
            let shift = point(0., 0., 0.02);
            let inner = |side: f64, t: f64| *at(side, t).add(shift) - point(0., 0., 0.);
            b.quad(Mat::BASE, inner(1., 0.71), inner(-1., 0.71), inner(-1., 0.96), inner(1., 0.96), 0xc9ccc4, 1.);
            // Dark light box along the top edge.
            block(Mat::STEEL, 0., 4.02, front, w - 0.3, 0.3, 0.3, 0x55585b);
            block(Mat::RUBBER, 0., 4.02, front - 0.16, w - 0.42, 0.2, 0.02, 0x2c2f33);
        }
        Head::Frame => {
            let out = js::min(0.35, room);
            let pale = 0xc9ccc9;
            block(Mat::STEEL, 0., 2.98, front - out / 2. + 0.1, w + 0.3, 0.26, out + 0.2, pale);
            block(Mat::BASE, 0., 2.84, front - out / 2. + 0.1, w + 0.1, 0.02, out, 0xaeb1ae);
            for side in [-1., 1.] {
                let u = side * (w / 2. + 0.04);
                let (top, mid, low) = (point(u, 2.98, front), point(u, 2.6, front + e.length * 0.5), point(u, 1.56, e.length / 2.));
                b.rod(Mat::STEEL, top, mid, 0.09, pale, 0.2);
                b.rod(Mat::STEEL, mid, low, 0.09, pale, 0.2);
            }
        }
        Head::Lip => {
            let out = js::min(1.1, room);
            let (back, h, pale) = (front + 1.5, 3.24, 0xdfe2df);
            let x = w / 2. + js::min(js::min(0.3, e.apron[0] + 0.1), e.apron[1] + 0.1);
            let color = s.glaze.map_or(e.tint, |g| g.roof);
            for i in js::range(0., 3.) {
                let (u0, u1) = (-x + 2. * x * i / 3., -x + 2. * x * (i + 1.) / 3.);
                let v = front - out;
                b.quad(TINTED, point(u0, h + 0.04, v), point(u0, h + 0.04, back), point(u1, h + 0.04, back), point(u1, h + 0.04, v), color, 1.);
            }
            for i in js::range_to(0., 3.) {
                let u = -x + 2. * x * i / 3.;
                b.rod(Mat::PAINT, point(u, h, front - out), point(u, h, back), 0.05, pale, 0.12);
            }
            for v in [front - out, front, back] {
                b.rod(Mat::PAINT, point(-x, h, v), point(x, h, v), 0.05, pale, 0.14);
            }
            for side in [-1., 1.] {
                for v in [front + 0.07, back] {
                    b.rod(Mat::PAINT, point(side * edge, 1.03, v), point(side * edge, h, v), 0.05, pale, 0.);
                }
            }
        }
    }
}

/// Thin solid roof on lattice beams, higher at the street. The posts lean out.
pub fn truss_roof(b: &Batch, e: &Entrance, s: &Site, gable: bool) {
    let point = s.point;
    let w = e.width;
    let (front, back) = (-e.length / 2., e.length / 2.);
    let edge = w / 2. - 0.13;
    let n = 5.;
    let (green, pale) = (0x9dac9c, 0xc9ccc6);
    let right = w / 2. + js::min(0.62, e.apron[1] + 0.1);
    let left = w / 2. + js::min(0.62, e.apron[0] + 0.1);
    let tip = front - js::min(0.8, e.apron[2] - 0.2);
    let (ridge, low) = if gable { (0.62, 2.86) } else { (0., 3.18) };
    let h = |v: f64| low - 0.5 * (v - tip) / (back - tip);
    let at = |u: f64, v: f64, k: f64| {
        point(u, h(v) + k + ridge * (1. - js::abs(u) / if u < 0. { left } else { right }), v)
    };
    let slopes: &[[f64; 2]] = if gable { &[[-left, 0.], [0., right]] } else { &[[-left, right]] };
    for &[u, q] in slopes {
        b.quad(Mat::STEEL, at(u, tip, 0.1), at(u, back, 0.1), at(q, back, 0.1), at(q, tip, 0.1), 0xb7bab6, 1.);
        b.quad(Mat::BASE, at(q, tip, 0.), at(q, back, 0.), at(u, back, 0.), at(u, tip, 0.), pale, 1.);
        b.quad(Mat::STEEL, at(q, tip, 0.), at(u, tip, 0.), at(u, tip, 0.1), at(q, tip, 0.1), pale, 1.);
        b.quad(Mat::STEEL, at(u, back, 0.), at(q, back, 0.), at(q, back, 0.1), at(u, back, 0.1), pale, 1.);
    }
    b.quad(Mat::STEEL, at(-left, tip, 0.), at(-left, back, 0.), at(-left, back, 0.1), at(-left, tip, 0.1), pale, 1.);
    b.quad(Mat::STEEL, at(right, back, 0.), at(right, tip, 0.), at(right, tip, 0.1), at(right, back, 0.1), pale, 1.);
    // The heads of the posts reach the rim of the roof.
    let rim = |o: f64| if o < 0. { 0.18 - left } else { right - 0.18 };
    let bays = 2. * js::max(2., js::round(w / 1.9));
    let tie = |u: f64, v: f64| point(u, h(v) - 0.4, v);
    let (glass, tone) = s.pane(s.glaze.and_then(|g| g.side), PANE);
    for i in js::range_to(0., n) {
        let v = front + 0.08 + (e.length - 0.16) * i / n;
        for o in [-1., 1.] {
            b.rod(Mat::STEEL, point(o * edge, 1.03, v), at(rim(o), v, 0.), 0.05, green, 0.);
        }
        // One lattice beam over each pair of posts, level along its foot.
        b.rod(Mat::STEEL, tie(rim(-1.), v), tie(rim(1.), v), 0.032, green, 0.);
        let wide = (rim(1.) - rim(-1.)) / bays;
        for j in js::range(0., bays) {
            let u = rim(-1.) + wide * j;
            let q = u + wide;
            let m = (u + q) / 2.;
            b.rod(Mat::STEEL, at(u, v, -0.03), tie(m, v), 0.022, green, 0.);
            b.rod(Mat::STEEL, tie(m, v), at(q, v, -0.03), 0.022, green, 0.);
        }
        if i == n {
            continue;
        }
        let next = front + 0.08 + (e.length - 0.16) * (i + 1.) / n;
        for o in [-1., 1.] {
            b.quad(glass, point(o * edge, 1.07, v), point(o * edge, 1.07, next), at(rim(o), next, -0.04), at(rim(o), v, -0.04), tone, 1.);
        }
    }
}

/// Half barrel of coloured glass behind a straight lintel at the street.
pub fn barrel_roof(b: &Batch, e: &Entrance, s: &Site, list: &[Lane]) {
let (point, block) = (s.point, s.block);
let w = e.width;
let front = -e.length / 2.;
let back = e.length / 2.;
let r = w / 2. - 0.16;
let foot = 1.05;
let rise = 2.5;
let n = 10.;
let color = s.glaze.map_or(e.tint, |g| g.roof);
let rib = 0x6d8c74;
let lime = 0xc3c8a0;
let at = |i: f64, v: f64| point(-r * js::cos(js::PI * i / n), foot + rise * js::sin(js::PI * i / n), v);
for i in js::range(0., n) {
b.quad(TINTED, at(i, front), at(i, back), at(i + 1., back), at(i + 1., front), color, 1.);
// The far end is a fan of glass.
b.quad(TINTED, point(0., foot, back - 0.05), at(i, back - 0.05), at(i + 1., back - 0.05), point(0., foot, back - 0.05), color, 1.);
for k in js::range_to(0., 5.) {
let v = front + 0.05 + (e.length - 0.1) * k / 5.;
b.rod(Mat::STEEL, at(i, v), at(i + 1., v), 0.04, rib, 0.);
}
if i % 2. != 0. {
b.rod(Mat::STEEL, point(0., foot, back - 0.07), at(i, back - 0.07), 0.03, rib, 0.);
}
}
let right = js::min(0.25, e.apron[1]);
let left = js::min(0.25, e.apron[0]);
block(Mat::BASE, (right - left) / 2., 2.74, front - 0.12, w + left + right, 0.4, 0.5, lime);
let split = (list.len() > 1).then(|| list[0].u - js::sign(js::or(list[0].u, 1.)) * list[0].width / 2.);
for u in [-w / 2. + 0.12, w / 2. - 0.12].into_iter().chain(split) {
block(Mat::STEEL, u, 1.27, front - 0.05, 0.16, 2.54, 0.2, 0x9a9d92);
}
}

/// Escalator hall with a raised glass box over the mouth and a glass canopy
/// that reaches out in front of it.
pub fn front_visor(e: &Entrance, s: &Site) {
    let (w, tint, block) = (e.width, e.tint, s.block);
    let front = -e.length / 2.;
    let out = js::min(1.25, e.apron[2] - 0.3);
    let (glass, color) = s.pane(s.glaze.map(|g| g.roof), PANE);
    block(glass, 0., 2.97, front - out / 2., w + 0.3, 0.05, out, color);
    for v in [front - out + 0.06, front - out * 0.5] {
        block(Mat::STEEL, 0., 2.92, v, w + 0.3, 0.1, 0.1, tint);
    }
    for u in [-w / 2. - 0.1, 0., w / 2. + 0.1] {
        block(Mat::STEEL, u, 2.92, front - out / 2., 0.1, 0.12, out, tint);
    }
    // The box over the escalator heads stands half a metre above the roof.
    let (deep, top) = (1.9, 3.52);
    block(glass, 0., top, front + deep / 2., w, 0.05, deep, color);
    for v in [front + 0.06, front + deep - 0.06] {
        block(glass, 0., (2.95 + top) / 2., v, w - 0.1, top - 2.95, 0.03, color);
        block(Mat::STEEL, 0., top - 0.03, v, w, 0.09, 0.1, tint);
        for u in [-1., 1.] {
            block(Mat::STEEL, u * (w / 2. - 0.06), (2.9 + top) / 2., v, 0.1, top - 2.9, 0.1, tint);
        }
    }
    for u in [-1., 1.] {
        block(Mat::STEEL, u * (w / 2. - 0.06), top - 0.03, front + deep / 2., 0.1, 0.09, deep, tint);
    }
}

const FACE: [&str; 3] = ["Seoul", "Malgun Gothic", "sans-serif"];
/// Engraved granite posts on both sides of a stair.
pub fn stone_posts(b: &Batch, e: &Entrance, s: &Site) {
    engraved_posts(b, e, s, None);
}
/// The same with the plate of `facility_plate`. The post under it has no
/// letters: 1128, 20856 and 1127 show them on the other one only.
pub fn plated_posts(b: &Batch, e: &Entrance, s: &Site, form: &ExitForm) {
    engraved_posts(b, e, s, form.plate);
    terminal_lattice(e, |u, [v, h], [w, k], r| {
        b.rod(Mat::STEEL, (s.point)(u, h, v), (s.point)(u, k, w), r, 0x282727, 2. * r);
    });
}

// Express Bus Terminal 5, November 2018 (28660). Only the right side is
// clear. The openwork pattern and bay length are estimates. Keep it between
// the handrail and the panes, directly over the side wall's steel cap.
fn terminal_lattice(e: &Entrance, mut bar: impl FnMut(f64, [f64; 2], [f64; 2], f64)) {
    if (e.node, e.station, e.exit, e.roof, e.wall) != ("3146849639", "고속터미널", "5", "arch", "glass") {
        return;
    }
    let u = across(Hand::Right) * (e.width / 2. - 0.13 - 0.084);
    let start = -e.length / 2. + 0.43;
    let end = e.length / 2. - 0.11;
    let (low, top) = (1.084, 1.438);
    for h in [low, top] {
        bar(u, [start, h], [end, h], 0.018);
    }
    let bays = ((end - start) / 0.54).round().max(1.) as usize;
    let step = (end - start) / bays as f64;
    for i in 0..bays {
        let v = start + i as f64 * step;
        bar(u, [v, low], [v + step, top], 0.012);
        bar(u, [v, top], [v + step, low], 0.012);
        bar(u, [v + step, low], [v + step, top], 0.014);
    }
}
// Wangsimni 4 (#28663, 2018-09-15). A pair of pale, round-topped stones
// in front of the dark openwork on the sides and back. Dimensions estimated.
fn wangsimni_four(e: &Entrance) -> bool {
    !WEB_LOOK && (e.node, e.station, e.exit, e.roof, e.wall) == ("3403004994", "왕십리", "4", "open", "granite")
}

fn wangsimni_cap(u: f64, v: f64, mut face: impl FnMut([[f64; 3]; 4])) {
    // Match the full 0.40 by 0.46 m section below, then round both shoulders.
    let ring = |i: usize| {
        let (s, c) = js::sin_cos(i as f64 * js::PI / 8.);
        let (h, d) = (1.44 + 0.16 * s, 0.07 + 0.16 * c);
        [[u - 0.20, h, v - d], [u + 0.20, h, v - d], [u + 0.20, h, v + d], [u - 0.20, h, v + d]]
    };
    let mut a = ring(0);
    for i in 1..=4 {
        let z = ring(i);
        for j in 0..4 {
            let k = (j + 1) % 4;
            face([a[j], z[j], z[k], a[k]]);
        }
        a = z;
    }
    face([a[0], a[3], a[2], a[1]]);
}

fn engraved_posts(b: &Batch, e: &Entrance, s: &Site, plate: Option<f64>) {
    let key = mat("Seoul exit stone");
    if !b.kit.has(key) {
        let map = canvas_map(64., 192., |c, w, h| {
            // The letters are cut into the stone itself (28401, 28392, 28665).
            if WEB_LOOK {
                c.set_fill_style(css("#b3b0a9"));
                c.fill_rect(0., 0., w, h);
            }
            c.set_fill_style(css("#34332f"));
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            c.set_font(Font::new(&FACE, 700, 27.));
            for (i, t) in ["지", "하", "철", "입", "구"].into_iter().enumerate() {
                c.fill_text(t, w / 2., 34. + i as f64 * 31., w);
            }
        });
        b.kit.set("Seoul exit stone", Material { map: Some(Arc::new(map)), roughness: 0.9, transparent: !WEB_LOOK, depth_write: WEB_LOOK, ..Material::standard() });
    }
    b.own_sign(key);
    let four = wangsimni_four(e);
    for side in [-1., 1.] {
        let u = side * (e.width / 2. - if four { 0. } else { 0.17 });
        let v = -e.length / 2. + 0.2;
        if four {
            // Keep the inner edge beyond the warning tiles. Return the grip into the stone.
            (s.block)(Mat::BASE, u, 0.66, v, 0.4, 1.56, 0.46, 0xb3b0a9);
            wangsimni_cap(u, v, |q| {
                let [a, p, r, t] = q.map(|[x, y, z]| (s.point)(x, y, z));
                b.quad(Mat::BASE, a, p, r, t, 0xb3b0a9, 1.2);
            });
            let grip = |d: f64| (s.point)(u - side * d, 0.86, v - 0.16);
            b.rod(Mat::STEEL, grip(0.27), grip(0.18), 0.033, s.frame, 0.);
        } else {
            (s.block)(Mat::BASE, u, 0.72, v, 0.4, 1.44, 0.46, 0xb3b0a9);
            (s.block)(Mat::BASE, u, 1.47, v, 0.31, 0.07, 0.36, 0xa9a69f);
        }
        if plate != Some(side) {
            // The rear of the sheet lies inside the stone, or its mirrored letters show through.
            let (out, deep) = if WEB_LOOK { (0.235, 0.012) } else { (0.232, 0.008) };
            (s.block)(key, u, 0.83, v - out, 0.33, 1., deep, 0xffffff);
        }
    }
}

/// Grey plate of the city's operator about the facilities for the disabled, on
/// one of the two posts of the mouth: 1128, 20856 and 1127 on the left, 20861 and
/// 1178 on the right. `plate` lists the exits whose photographs show it. Others
/// have the letters on both posts (28665, 28415, 28423).
pub fn facility_plate(b: &Batch, e: &Entrance, s: &Site, form: &ExitForm) {
    let Some(side) = form.plate else { return };
    let key = mat("Seoul exit facilities");
    if !b.kit.has(key) {
        let map = canvas_map(128., 256., |c, w, h| {
            c.set_fill_style(css("#6f777c"));
            c.fill_rect(0., 0., w, h);
            c.set_fill_style(css("#eef0ef"));
            c.set_stroke_style(css("#eef0ef"));
            c.begin_path();
            c.arc(57., 34., 9., 0., js::PI * 2.);
            c.fill();
            c.set_line_width(8.);
            c.begin_path();
            c.move_to(58., 48.);
            c.line_to(61., 84.);
            c.line_to(85., 84.);
            c.line_to(94., 109.);
            c.stroke();
            c.begin_path();
            c.arc(60., 96., 24., 0.3, js::PI * 1.35);
            c.stroke();
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            for (text, y, size) in [("편의시설", 150., 25.), ("이용안내", 179., 25.), ("Accessibility", 212., 14.), ("information", 230., 14.)] {
                c.set_font(Font::new(&FACE, 700, size));
                c.fill_text(text, w / 2., y, w - 14.);
            }
        });
        b.kit.sign("Seoul exit facilities", &Arc::new(map), 0.7);
    }
    b.own_sign(key);
    let front = -e.length / 2.;
    let (u, v, h) = (side * (e.width / 2. - 0.17), front - 0.046, 0.9);
    (s.block)(Mat::STEEL, u, h, v, 0.33, 0.66, 0.014, 0x5c6367);
    (s.block)(key, u, h, v - 0.0095, 0.32, 0.64, 0.005, 0xffffff);
}

/// Yellow bin with sand for icy days beside the wall of an exit: 20859, 24885 and
/// 25828. Which of the others have one is an estimate, about one in four.
pub fn sand_bin(b: &Batch, e: &Entrance, s: &Site) {
    let seen = [("사당", "3"), ("시흥대야", "1"), ("운연", "1")].contains(&(e.station, e.exit));
    let lot = e.node.bytes().fold(7_u32, |n, c| n.wrapping_mul(31).wrapping_add(u32::from(c)));
    if e.above || !(seen || lot % 4 == 0) {
        return;
    }
    let [left, right, ..] = e.apron;
    // On the side with more room, clear of the pavement's edge.
    let (side, room) = if left > right { (-1., left) } else { (1., right) };
    if room < 1.1 {
        return;
    }
    const YELLOW: u32 = 0xe3a417;
    let (u, v) = (side * (e.width / 2. + 0.62), -e.length / 2. + 1.15);
    let y = (s.ground)(u, v) + 0.05;
    let at = |o: f64, h: f64, t: f64| (s.point)(u + o, y + h, v + t);
    let rig = Rig { b, at: &|t, q, h| at(q, h, t) };
    let middle = at(0., 0.4, 0.);
    // Walls that lean outwards under a rim.
    let ring = |h: f64, a: f64, c: f64| [at(-a, h, -c), at(a, h, -c), at(a, h, c), at(-a, h, c)];
    let (low, high) = (ring(0.04, 0.25, 0.36), ring(0.66, 0.34, 0.47));
    for i in 0..4 {
        let j = (i + 1) % 4;
        let corners = [low[i], low[j], high[j], high[i]];
        // Away from the middle of the bin.
        let far = |a: f64, m: f64| m + (a - m) * 6.;
        let eye = v3(
            far((low[i].x + low[j].x) / 2., middle.x),
            middle.y,
            far((low[i].z + low[j].z) / 2., middle.z),
        );
        rig.quad_to(Mat::PAINT, corners, eye, YELLOW);
    }
    // Rounded lid from the front to the back, closed at both ends.
    let bow = |i: f64| {
        let a = js::PI * i / 8.;
        [-0.38 * js::cos(a), 0.69 + 0.21 * js::sin(a)]
    };
    for i in js::range(0., 8.) {
        let ([o, h], [q, k]) = (bow(i), bow(i + 1.));
        rig.quad_to(Mat::PAINT, [at(o, h, -0.51), at(q, k, -0.51), at(q, k, 0.51), at(o, h, 0.51)], at(o * 9., 5., 0.), 0xefb322);
        for t in [-0.51, 0.51] {
            rig.quad_to(Mat::PAINT, [at(0., 0.69, t), at(o, h, t), at(q, k, t), at(0., 0.69, t)], at(0., 0.7, t * 9.), YELLOW);
        }
    }
    let rim = ring(0.68, 0.385, 0.515);
    for i in 0..4 {
        b.rod(Mat::PAINT, rim[i], rim[(i + 1) % 4], 0.022, 0xd99a12, 0.);
    }
    for t in [-0.24, 0.24] {
        (s.block)(Mat::RUBBER, u, y + 0.02, v + t, 0.42, 0.04, 0.08, 0x3a3630);
    }
}

/// Granite walls without a railing. Their rounded tops climb towards the far
/// end, where a straight wall closes the well.
pub fn round_walls(b: &Batch, e: &Entrance, s: &Site) {
    let point = s.point;
    let edge = e.width / 2. - 0.19;
    let front = -e.length / 2. + 0.3;
    let back = e.length / 2. - 0.19;
    let (n, color) = (6., 0xa8a49c);
    let top = |i: f64| {
        let t = i / n;
        0.92 + 0.62 * t * t * (3. - 2. * t)
    };
    for side in [-1., 1.] {
        for i in js::range(0., n) {
            let a = front + (back - front) * i / n;
            let z = front + (back - front) * (i + 1.) / n;
            let (h, k, u) = (top(i), top(i + 1.), side * edge);
            for o in [-0.19, 0.19] {
                b.quad(Mat::BASE, point(u + o, 0., a), point(u + o, 0., z), point(u + o, k, z), point(u + o, h, a), color, 1.);
            }
            b.rod(Mat::BASE, point(u, h, a), point(u, k, z), 0.19, color, 0.);
            let hand = u - side * 0.3;
            b.rod(Mat::STEEL, point(hand, h - 0.14, a), point(hand, k - 0.14, z), 0.025, s.frame, 0.);
        }
    }
    (s.block)(Mat::BASE, 0., 0.77, back, e.width, 1.54, 0.38, color);
}

// Two rows of small diamonds rather than the usual single wide X.
// Opposite diagonals are on opposite faces so that they do not flicker at their crossing.
fn wangsimni_mesh(length: f64, mut strip: impl FnMut([[f64; 2]; 4], f64)) {
    let cells = (length / 0.18).round().max(1.);
    for i in js::range(0., cells) {
        let (a, z) = (i / cells, (i + 1.) / cells);
        for y in [1.13, 1.32] {
            let h = y + 0.19;
            strip([[a, y - 0.012], [z, h - 0.012], [z, h + 0.012], [a, y + 0.012]], 0.003);
            strip([[a, h - 0.012], [z, y - 0.012], [z, y + 0.012], [a, h + 0.012]], -0.003);
        }
    }
}

/// Black cast railing over the low side walls and across the far end.
pub fn iron_rail(b: &Batch, e: &Entrance, s: &Site) {
    let edge = e.width / 2. - 0.13;
    let z = e.length / 2. - 0.11;
    let a = -e.length / 2. + 0.42;
    let black = 0x25282a;
    let run = |p: &dyn Fn(f64) -> (f64, f64), length: f64| {
        let at = |t: f64, h: f64| {
            let (u, v) = p(t);
            (s.point)(u, h, v)
        };
        let n = js::max(2., js::round(length / 0.62));
        for (h, r) in [(1.12, 0.05), (1.53, 0.075)] {
            b.rod(Mat::STEEL, at(0., h), at(1., h), r / 2., black, r);
        }
        if wangsimni_four(e) {
            let ((x0, z0), (x1, z1)) = (p(0.), p(1.));
            wangsimni_mesh(length, |strip, shift| {
                let [a, c, d, f] = strip.map(|[t, h]| {
                    let (x, z) = p(t);
                    (s.point)(x + shift * (z1 - z0) / length, h, z - shift * (x1 - x0) / length)
                });
                b.quad(Mat::STEEL, a, c, d, f, black, 1.);
                b.quad(Mat::STEEL, f, d, c, a, black, 1.);
            });
            let posts = (length / 1.15).round().max(1.);
            for i in js::through(0., posts, 1.) {
                // The back rail shares the two side end posts.
                if x0 != x1 && (i == 0. || i == posts) {
                    continue;
                }
                b.rod(Mat::STEEL, at(i / posts, 0.95), at(i / posts, 1.53), 0.026, black, 0.052);
            }
            return;
        }
        for i in js::upto(0., n, 1.) {
            for (from, to) in [(1.13, 1.51), (1.51, 1.13)] {
                b.rod(Mat::STEEL, at(i / n, from), at((i + 1.) / n, to), 0.013, black, 0.026);
            }
        }
        for i in js::through(0., n, 2.) {
            b.rod(Mat::STEEL, at(i / n, 1.), at(i / n, 1.53), 0.022, black, 0.044);
        }
    };
    for side in [-1., 1.] {
        run(&|t| (side * edge, a + (z - a) * t), z - a);
    }
    run(&|t| (-edge + 2. * edge * t, z), 2. * edge);
}

/// Face of a front fascia, for the number panel.
pub struct Fascia {
    pub u: f64,
    pub h: f64,
    pub v: f64,
    pub width: f64,
}
/// Thick metal roof with round corners on round posts. The sides stay open.
pub fn cap_roof(b: &Batch, e: &Entrance, s: &Site) -> Fascia {
    let point = s.point;
    let [left, right, ahead, rear] = e.apron;
    let edge = e.width / 2. - 0.13;
    let (r, low) = (0.42, 2.62);
    let x0 = -e.width / 2. - js::min(0.3, left + 0.1);
    let x1 = e.width / 2. + js::min(0.3, right + 0.1);
    let v0 = -e.length / 2. - js::min(0.75, ahead + 0.2);
    let v1 = e.length / 2. + js::min(0.3, rear + 0.05);
    // Half of the plan from the front to the back, [distance from the side, v].
    let turn = [0., 1., 2., 3.].map(|i| {
        let t = i * js::PI / 6.;
        [r - r * js::sin(t), r - r * js::cos(t)]
    });
    let near = turn.iter().map(|&[q, v]| [q, v0 + v]);
    let half: Vec<[f64; 2]> = near.chain(turn.iter().rev().map(|&[q, v]| [q, v1 - v])).collect();
    let bands = [(0., 0.11, 0xbfc1be), (0.11, 0.14, 0x53585a), (0.14, 0.25, 0xb7bab7), (0.25, 0.28, 0x53585a), (0.28, 0.4, 0xc4c6c3)];
    for pair in half.windows(2) {
        let [[a, va], [c, vc]] = [pair[0], pair[1]];
        let sheet = |h: f64, a: f64, va: f64, c: f64, vc: f64| {
            [point(x0 + a, low + h, va), point(x1 - a, low + h, va), point(x1 - c, low + h, vc), point(x0 + c, low + h, vc)]
        };
        let [p, q, t, u] = sheet(0., a, va, c, vc);
        b.quad(Mat::BASE, p, q, t, u, 0xb5a999, 1.);
        let [p, q, t, u] = sheet(0.4, c, vc, a, va);
        b.quad(Mat::STEEL, p, q, t, u, 0xa9acaa, 1.);
        for (h0, h1, color) in bands {
            let side = |p: (f64, f64), q: (f64, f64)| {
                let at = |(u, v): (f64, f64), h: f64| point(u, low + h, v);
                b.quad(Mat::STEEL, at(p, h0), at(q, h0), at(q, h1), at(p, h1), color, 1.);
            };
            side((x0 + a, va), (x0 + c, vc));
            side((x1 - c, vc), (x1 - a, va));
        }
    }
    for (h0, h1, color) in bands {
        for (from, to, v) in [(x1 - r, x0 + r, v0), (x0 + r, x1 - r, v1)] {
            b.quad(
                Mat::STEEL,
                point(from, low + h0, v),
                point(to, low + h0, v),
                point(to, low + h1, v),
                point(from, low + h1, v),
                color,
                1.,
            );
        }
    }
    for side in [-1., 1.] {
        for v in [-e.length / 2. + 0.42, 0.3, e.length / 2. - 0.3] {
            b.rod(Mat::STEEL, point(side * edge, 1., v), point(side * edge, low + 0.02, v), 0.13, 0xb4b2aa, 0.);
        }
        (s.block)(Mat::BASE, side * edge, 0.56, -e.length / 2. + 0.24, 0.34, 1.12, 0.46, 0xb3b0a9);
    }
    // Yangjae, Namtaeryeong and Geumho (28546): split granite outside the parapet.
    if matches!(&*e.station, "양재" | "남태령" | "금호") {
        // Rough upright slabs face the parapet, none quite as thick as the next.
        let n = js::round((e.length - 0.9) / 0.36);
        let w = (e.length - 0.9) / n;
        const TONES: [u32; 5] = [0xb9b2a6, 0xada69b, 0xc1bab0, 0xb3aca2, 0xa8a297];
        for side in [-1., 1.] {
            for i in js::range(0., n) {
                let k = (i * 7. + if side > 0. { 3. } else { 0. }) % 5.;
                let v = -e.length / 2. + 0.6 + (i + 0.5) * w;
                (s.block)(Mat::BASE, side * (edge + 0.105), 0.6, v, 0.05 + 0.012 * k, 0.74, w - 0.025, TONES[k as usize]);
            }
        }
    }
    Fascia { u: (x0 + x1) / 2., h: low + 0.2, v: v0, width: x1 - x0 - 2. * r }
}

/// Two broad stone piers that carry a thin roof tilted up to the street, in
/// front of a glass box over the stairs.
pub fn pier_roof(b: &Batch, e: &Entrance, s: &Site) {
    const DARK: u32 = 0x4d5153;
    let (point, block) = (s.point, s.block);
    let (w, l) = (e.width, e.length);
    let front = -l / 2.;
    let tip = front - js::min(0.95, e.apron[2] + 0.2);
    let end = front + 1.75;
    let h = |v: f64| 2.74 + 0.24 * (end - v) / (end - front + 0.95);
    let a = w / 2. + 0.05;
    // Corners of the underside and of the sheet above it.
    let low = |u: f64, v: f64| point(u, h(v), v);
    let high = |u: f64, v: f64| point(u, h(v) + if v == tip { 0.12 } else { 0.17 }, v);
    b.quad(Mat::STEEL, low(-a, tip), low(a, tip), low(a, end), low(-a, end), 0xb2b5b3, 1.);
    b.quad(Mat::STEEL, high(-a, end), high(a, end), high(a, tip), high(-a, tip), DARK, 1.);
    for ((u, v), (p, q)) in [((a, tip), (-a, tip)), ((-a, end), (a, end)), ((-a, tip), (-a, end)), ((a, end), (a, tip))] {
        b.quad(Mat::STEEL, low(u, v), low(p, q), high(p, q), high(u, v), DARK, 1.);
    }
    let mid = (end + l / 2.) / 2. - 0.1;
    block(Mat::BASE, 0., 2.79, mid, w, 0.12, l / 2. - end + 0.2, 0xa5a8a6);
    // 청구 1번(#20755, 2018-09-15)은 양쪽 감지주가 돌기둥 안쪽에 선다. 전면과 표지 자리는 유지한다.
    // 기둥과 받침의 뒤를 16 cm 줄여 받침이 문턱에서 50 cm에 끝난다. 밑판까지 35 mm를 남기는 추정치다.
    let trim = if (e.node, e.station, e.exit) == ("3401297208", "청구", "1") { 0.16 } else { 0. };
    let center = front + 0.3 - trim / 2.;
    for side in [-1., 1.] {
        let u = side * (w / 2. - 0.19);
        block(Mat::BASE, u, 0.25, center, 0.52, 0.5, 0.72 - trim, 0xa3a4a0);
        block(Mat::BASE, u, 1.65, center, 0.46, 2.3, 0.64 - trim, 0xbab9b4);
        block(Mat::RUBBER, u, 1.38, front - 0.022, 0.47, 0.012, 0.01, 0x6e706d);
        block(Mat::GLASS, side * (w / 2. - 0.13), 1.9, 0.35, 0.029, 1.69, l - 1., PANE);
    }
}

/// Thin solid roof that rises and widens towards the street, on two round
/// posts near the mouth and dark square ones behind.
pub fn flare_roof(b: &Batch, e: &Entrance, s: &Site) {
    let (point, block) = (s.point, s.block);
    let [left, right, ahead, _] = e.apron;
    let (w, l) = (e.width, e.length);
    let tip = -l / 2. - js::min(0.8, ahead - 0.2);
    let end = l / 2. + 0.1;
    let h = |v: f64| 2.55 + 0.65 * (end - v) / (end - tip);
    let reach = |room: f64, v: f64| w / 2. + 0.08 + js::min(0.5, room - 0.1) * (end - v) / (end - tip);
    let at = |side: f64, v: f64, up: f64| point(side * reach(if side < 0. { left } else { right }, v), h(v) + up, v);
    let rim = 0x8a837c;
    b.quad(Mat::PAINT, at(-1., tip, 0.), at(1., tip, 0.), at(1., end, 0.), at(-1., end, 0.), 0xd2cec6, 1.);
    b.quad(Mat::STEEL, at(-1., end, 0.14), at(1., end, 0.14), at(1., tip, 0.14), at(-1., tip, 0.14), 0x8c8a87, 1.);
    for ((o, v), (q, z)) in [((1., tip), (-1., tip)), ((-1., end), (1., end)), ((-1., tip), (-1., end)), ((1., end), (1., tip))] {
        b.quad(Mat::STEEL, at(o, v, 0.), at(q, z, 0.), at(q, z, 0.14), at(o, v, 0.14), rim, 1.);
    }
    // Pale slats close the ceiling over the lower half of the stairs.
    for i in js::range(0., 7.) {
        let a = 0.35 + i * 0.45;
        let z = a + 0.27;
        let slat = |u: f64, v: f64| point(u, h(v) - 0.03, v);
        let (from, to) = (-w / 2. + 0.35, w / 2. - 0.35);
        b.quad(Mat::PAINT, slat(from, a), slat(to, a), slat(to, z), slat(from, z), 0xdedcd2, 1.);
    }
    for side in [-1., 1.] {
        let u = side * (w / 2. - 0.13);
        let front = -l / 2. + 1.5;
        b.rod(Mat::STEEL, point(u, 1.03, front), point(u, h(front), front), 0.17, 0x8b9298, 0.);
        for v in [0.9, l / 2. - 0.35] {
            block(Mat::STEEL, u, (1.03 + h(v)) / 2., v, 0.17, h(v) - 1.03, 0.24, 0x35302f);
        }
    }
}

// Cheonggu 1 (20755). Plain route numbers in the two colours above the name.
const PIER_ROUTE_RADIUS: f64 = 13.;
type RouteDot = (&'static str, &'static str, f64);
fn pier_heading(e: &Entrance) -> (&'static [RouteDot], f64) {
    if (e.node, e.station, e.exit) == ("3401297208", "청구", "1") {
        (&[("5", "#8753ae", 17.), ("6", "#b36530", 47.)], 58.)
    } else {
        (&[], 18.)
    }
}

/// Number panel under the pier roof and upright name plates on both piers.
pub fn pier_signs(b: &Batch, e: &Entrance, s: &Site) {
    let front = -e.length / 2.;
    let write = |key: &str, w: f64, h: f64, draw: &dyn Fn(&Pen)| {
        if !b.kit.has(mat(key)) {
            let map = canvas_map(w, h, |c, w, h| {
                c.set_fill_style(css("#303338"));
                c.fill_rect(0., 0., w, h);
                c.set_text_align(Align::Center);
                c.set_text_baseline(Baseline::Middle);
                draw(c);
            });
            b.kit.sign(key, &Arc::new(map), 0.92);
        }
        b.own_sign(mat(key));
        mat(key)
    };
    let number = write(&format!("Seoul exit pier {}", e.node), 80., 64., &|c| {
        c.set_fill_style(css("#f0b51e"));
        c.set_font(Font::new(&FACE, 700, 50.));
        c.fill_text(e.exit, 40., 34., 70.);
    });
    let name = write(&format!("Seoul exit {}", e.node), 64., 256., &|c| {
        let (routes, top) = pier_heading(e);
        for &(line, colour, x) in routes {
            c.set_fill_style(css(colour));
            c.begin_path();
            c.arc(x, 30., PIER_ROUTE_RADIUS, 0., js::PI * 2.);
            c.fill();
            c.set_fill_style(css("#ffffff"));
            c.set_font(Font::new(&FACE, 700, 20.));
            c.fill_text(line, x, 31., 21.);
        }
        let pitch = js::min(42., (214. - top) / e.station.chars().count() as f64);
        c.set_fill_style(css("#f5f4ee"));
        c.set_font(Font::new(&FACE, 700, js::round(pitch * 0.86)));
        for (i, t) in e.station.chars().enumerate() {
            c.fill_text(t.encode_utf8(&mut [0; 4]), 32., top + pitch * (i as f64 + 0.5), 56.);
        }
        c.set_font(Font::new(&FACE, 700, 13.));
        c.fill_text(e.en, 32., 238., 58.);
    });
    (s.block)(Mat::RUBBER, 0., 2.42, front + 0.25, 0.6, 0.5, 0.12, 0x26292c);
    (s.block)(number, 0., 2.42, front + 0.185, 0.56, 0.45, 0.006, 0xffffff);
    for side in [-1., 1.] {
        (s.block)(name, side * (e.width / 2. - 0.19), 1.98, front - 0.027, 0.28, 1.12, 0.012, 0xffffff);
    }
}

/// Bodies of the four pillars of Incheon Line 1, 128 by 1024.
fn incheon_pillar(c: &Pen, e: &Entrance, colour: Totem) {
let (paint, cap, _) = colour.colours();
let w = 128.;
let h = 1024.;
let text = |t: &str, y: f64, size: f64, color: &str, width: f64| {
c.set_fill_style(css(color));
c.set_font(Font::new(&FACE, 700, size));
c.fill_text(t, w / 2., y, width);
};
let down = |t: &str, from: f64, to: f64, size: f64, color: &str| {
let count = t.chars().count() as f64;
let pitch = js::min(size * 1.12, (to - from) / count);
for (i, k) in t.chars().enumerate() {
text(k.encode_utf8(&mut [0; 4]), from + pitch * (i as f64 + 0.5), js::min(size, pitch * 0.92), color, w - 16.);
}
from + pitch * count
};
c.set_text_align(Align::Center);
c.set_text_baseline(Baseline::Middle);
c.set_fill_style(css(paint));
c.fill_rect(0., 0., w, h);
if colour == Totem::Sky {
c.set_fill_style(css(cap));
c.fill_rect(0., 0., w, 344.);
c.set_stroke_style(css("#2c2e30"));
c.set_line_width(7.);
c.begin_path();
c.arc(w / 2., 64., 27., 0.5, js::PI * 2.);
c.stroke();
c.begin_path();
c.move_to(w / 2. - 4., 64.);
c.line_to(w / 2. + 36., 64.);
c.stroke();
down("지하철", 116., 330., 58., "#2c2e30");
c.set_fill_style(css("#f4f4ef"));
c.begin_path();
c.arc(w / 2., 440., 40., 0., js::PI * 2.);
c.fill();
text(e.exit, 442., 56., paint, 60.);
text(e.en, down(e.station, 502., 900., 72., "#f4f4ef") + 26., 20., "#f4f4ef", w - 16.);
} else if colour == Totem::Aqua {
c.set_fill_style(css(cap));
c.fill_rect(0., 0., w, 140.);
text(e.exit, 72., 104., "#26282a", w - 16.);
c.set_fill_style(css("#eef0ee"));
c.fill_rect(0., 140., w, 330.);
down(e.station, 160., 460., 62., "#26282a");
c.set_fill_style(css("#eef0ee"));
c.begin_path();
c.arc(w / 2., 556., 38., 0., js::PI * 2.);
c.fill();
text(e.en, 650., 20., "#eef0ee", w - 16.);
} else if colour == Totem::Slate {
c.set_fill_style(css("#8f95b8"));
c.fill_rect(42., 30., 44., 46.);
c.fill_rect(36., 84., 56., 6.);
c.set_fill_style(css(paint));
c.fill_rect(48., 40., 32., 15.);
c.set_fill_style(css("#c9ccce"));
c.fill_rect(18., 112., w - 36., 2.);
text(e.exit, 162., 84., "#f0b51e", w - 16.);
text(e.en, down(e.station, 214., 470., 62., "#f0eee8") + 28., 18., "#d5d8da", w - 16.);
c.set_fill_style(css("#e9ebea"));
c.fill_rect(26., 560., 76., 34.);
c.set_fill_style(css("#8f9fd4"));
c.fill_rect(20., 664., w - 40., 26.);
c.set_fill_style(css("#3a3d41"));
for y in js::upto(706., h, 14.) {
c.fill_rect(0., y, w, 4.);
}
} else {
c.set_fill_style(css(cap));
c.fill_rect(0., 0., w, 120.);
c.set_fill_style(css("#2b2426"));
c.fill_rect(38., 28., 52., 46.);
c.fill_rect(32., 84., 64., 7.);
c.set_fill_style(css(cap));
c.fill_rect(45., 38., 38., 16.);
// The lantern: lit panes between thin frames.
c.set_fill_style(css("#d9cfae"));
c.fill_rect(0., 132., w, 168.);
c.set_fill_style(css("#8d7a62"));
for y in [120., 176., 232., 288.] {
c.fill_rect(0., y, w, 10.);
}
c.set_stroke_style(css("#f0eee8"));
c.set_line_width(5.);
c.begin_path();
c.arc(w / 2., 372., 32., 0., js::PI * 2.);
c.stroke();
text(e.exit, 374., 44., "#f0eee8", 48.);
text(e.en, down(e.station, 424., 900., 64., "#f0eee8") + 24., 20., "#f0eee8", w - 16.);
}
}
/// Blue name sign that reaches over open steps from one dark post, as at
/// Siheung City Hall (photographs 27267, 19328). Sizes are estimates.
fn arm_sign(b: &Batch, e: &Entrance, s: &Site, side: f64, name: &str) {
let front = -e.length / 2.;
let u = -side * (e.width / 2. + 0.12);
let dark = 0x4a4d50;
let y = js::min(0., (s.ground)(u, front + 0.3));
let long = 2.5;
(s.block)(Mat::PAINT, u, (y + 2.95) / 2., front + 0.3, 0.2, 2.95 - y, 0.24, dark);
(s.block)(Mat::PAINT, u + side * long / 2., 2.93, front + 0.3, long, 0.07, 0.2, dark);
let key = mat(name);
if !b.kit.has(key) {
let map = canvas_map(640., 112., |c, w, h| {
c.set_fill_style(css("#2456a8"));
c.fill_rect(0., 0., w, h);
c.set_text_align(Align::Center);
c.set_text_baseline(Baseline::Middle);
c.set_fill_style(css("#8fc31f"));
c.begin_path();
c.arc(62., h / 2., 32., 0., js::PI * 2.);
c.fill();
let text = |t: &str, x: f64, y: f64, size: f64, width: f64, weight: u16| {
c.set_fill_style(css("#f5f7fa"));
c.set_font(Font::new(&FACE, weight, size));
c.fill_text(t, x, y, width);
};
text("서해선", 62., h / 2. + 1., 17., 56., 700);
text(e.station, 232., h / 2. + 2., 56., 230., 700);
text(e.en, 432., h / 2. + 2., 20., 150., 500);
text("출입구", 538., h / 2. + 2., 18., 50., 500);
text(e.exit, 600., h / 2. + 3., 64., 50., 700);
});
b.kit.sign(name, &Arc::new(map), 0.92);
}
b.own_sign(key);
(s.block)(key, u + side * long / 2., 2.65, front + 0.3, long - 0.1, 0.44, 0.1, 0xffffff);
}
fn pole_side(e: &Entrance) -> Option<Stand> {
    let listed = || LISTS.pole_side.get(&*format!("{}/{}", e.station, e.exit)).copied();
    let right = || (super::kw_gimpo::pole_right(e) || super::seohae_exits::pole_right(e)).then_some(Stand::Right);
    seen(e).and_then(|row| row.side).or_else(listed).or_else(right)
}
/// Side of the local u where the pillar of a new exit stands.
pub fn lean_side(e: &Entrance) -> f64 {
    if pole_side(e) == Some(Stand::Right) { -1. } else { 1. }
}
/// Distance from the mouth to the edge of the lowest step.
pub fn steps_reach(e: &Entrance, steps: f64) -> f64 {
    if steps < 1. {
        return 0.;
    }
    let [tread, landing] = front_flight(e.apron[2], steps);
    landing + tread * (steps - 1.)
}
/// The depth of the treads of such steps and of the landing above them.
pub fn front_flight(ahead: f64, steps: f64) -> [f64; 2] {
    let room = ahead - 0.15;
    let tread = js::min(0.32, js::max(0.12, (room - 0.35) / js::max(1., steps - 1.)));
    [tread, js::max(0.35, js::min(1.1, room - tread * (steps - 1.)))]
}
/// The middle of the sign pillar beside an exit, in its `u` and `v`. None where
/// the map leaves no room for it.
pub fn pole_place(e: &Entrance) -> Option<[f64; 2]> {
    // 43686, 43698, 43704.
    if super::ka_survey::own(e) {
        return None;
    }
    let place = pole_room(e)?;
    Some(super::k6_west::pole_spot(e).or_else(|| super::kn_survey::pole_spot(e)).unwrap_or(place))
}
fn pole_room(e: &Entrance) -> Option<[f64; 2]> {
    let front = -e.length / 2.;
    // The pillar of the glass dome stands outside, by its front steps.
    if listed("dome", e) {
        return Some([-4.5, front - 3.2]);
    }
    // Someone who walks in has the local +u on the left.
    let [right, left, ahead, rear] = e.apron;
    // On the newest extensions it stands clear of the canopy, by the foot of the
    // steps on the side of the road (44419, 44411, 29288, 18675, 29297).
    if lean(e).is_some() && (js::max(left, right) >= 0.95 || ahead >= 1.6) {
        let side = lean_side(e);
        let room = if side > 0. { left } else { right };
        return Some([side * (e.width / 2. + js::max(0.32, js::min(room - 0.3, 1.2))), front - js::max(0.6, js::min(ahead - 0.5, 2.5))]);
    }
    let side = pole_side(e);
    if side == Some(Stand::Back) && rear >= 0.8 {
        return Some([0., e.length / 2. + 0.5]);
    }
    let beside = |side: f64, room: f64| (room >= 0.95).then_some([side * (e.width / 2. + 0.55), front + 0.45]);
    // Where a wall or the kerb is too near, photographs show it some metres
    // ahead of the corner on that side (20787, 28551). The distance is an estimate.
    let before = |side: f64| (ahead >= 1.6).then(|| [side * (e.width / 2. - 0.24), front - js::min(ahead - 0.4, 2.8)]);
    let read = match side {
        Some(Stand::Left) => beside(1., left).or_else(|| before(1.)),
        Some(Stand::Right) => beside(-1., right).or_else(|| before(-1.)),
        _ => None,
    };
    read.or_else(|| beside(1., left)).or_else(|| beside(-1., right)).or_else(|| before(1.))
}
/// Free-standing exit pillar with a yellow head beside the mouth. False
/// where the map leaves no room for it.
pub fn exit_pole(b: &Batch, e: &Entrance, s: &Site, pole: Totem, name: &str) -> bool {
    let Some([u, v]) = pole_place(e) else { return false };
    let black = !matches!(pole, Totem::Teal | Totem::Blue);
    let amber = pole == Totem::Amber;
    let (paint, cap, solid) = pole.colours();
    if pole == Totem::Black && !listed("arm", e) && super::exit_pillar::serves(e) {
        super::exit_pillar::exit_pillar(b, e, s, u, v, name);
        return true;
    }
    let key = mat(name);
    let seohae = number(e).filter(|_| pole == Totem::Blue);
    if !b.kit.has(key) {
        let map = canvas_map(128., if amber { 704. } else if black { 1024. } else if seohae.is_some() { 740. } else { 640. }, |c, w, h| {
            if let Some(number) = seohae {
                return pillar(c, e, number, w, h);
            }
            if matches!(pole, Totem::Sky | Totem::Aqua | Totem::Plum | Totem::Slate) {
                return incheon_pillar(c, e, pole);
            }
            let text = |t: &str, y: f64, size: f64, color: &str| {
                c.set_fill_style(css(color));
                c.set_font(Font::new(&FACE, 700, size));
                c.fill_text(t, w / 2., y, w - 16.);
            };
            c.set_fill_style(css(paint));
            c.fill_rect(0., 0., w, h);
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            c.set_fill_style(css(cap));
            c.fill_rect(0., 0., w, if black { 128. } else { 190. });
            // A plain front view of a train.
            c.set_fill_style(css("#26272a"));
            c.fill_rect(36., 24., 56., 60.);
            c.fill_rect(30., 94., 68., 7.);
            c.set_fill_style(css(cap));
            c.fill_rect(44., 36., 40., 20.);
            c.fill_rect(44., 67., 9., 8.);
            c.fill_rect(75., 67., 9., 8.);
            if amber {
                text(e.exit, 196., 84., "#f3efe6");
            } else if black {
                // The map has the exit of Solsaem without its number (45968).
                text(if !WEB_LOOK && e.station == "솔샘" { "1" } else { e.exit }, 188., 84., "#f0b51e");
                text("EXIT", 252., 25., "#f0eee8");
            } else {
                text(e.exit, 146., 72., "#26272a");
            }
            let count = e.station.chars().count() as f64;
            let (top, room) = (if amber { 282. } else if black { 320. } else { 222. }, if black { 330. } else { 300. });
            let pitch = js::min(74., room / count);
            let both = super::k6_east::pole_names(c, e, w, top);
            for (i, t) in e.station.chars().enumerate().filter(|_| both.is_none()) {
                text(t.encode_utf8(&mut [0; 4]), top + pitch * (i as f64 + 0.5), js::min(64., pitch * 0.92), "#f5f4ee");
            }
            text(e.en, both.unwrap_or(top + pitch * count) + 30., 20., "#f5f4ee");
        });
        b.kit.sign(name, &Arc::new(map), 0.92);
    }
    b.own_sign(key);
    if listed("arm", e) {
        arm_sign(b, e, s, js::or(js::sign(u), 1.), &format!("{name} arm"));
    }
    let y = (s.ground)(u, v);
    let block = s.block;
    if amber {
        // Pale stone up to the printed half, taller than the roofs (19302, 27257).
        block(Mat::BASE, u, y + 1.12, v, 0.44, 2.24, 0.44, solid);
        block(key, u, y + 3.4, v, 0.455, 2.4, 0.455, 0xffffff);
        block(Mat::RUBBER, u, y + 4.62, v, 0.47, 0.05, 0.47, 0x4b4640);
    } else if black {
        block(Mat::RUBBER, u, y + 1.86, v, 0.44, 3.72, 0.44, solid);
        block(key, u, y + 1.9, v, 0.455, 3.6, 0.455, 0xffffff);
        block(Mat::RUBBER, u, y + 3.73, v, 0.47, 0.06, 0.47, solid);
    } else if seohae.is_some() {
        // Taller than Korail's, on a dark tube (3290, 19341, 45646).
        b.rod(Mat::STEEL, (s.point)(u, y - 0.1, v), (s.point)(u, y + 2.2, v), 0.085, 0x4b4e52, 0.);
        block(key, u, y + 3.4, v, 0.43, 2.48, 0.43, 0xffffff);
        for h in [2.14, 4.66] {
            block(Mat::RUBBER, u, y + h, v, 0.46, 0.04, 0.46, 0x26334a);
        }
    } else {
        b.rod(Mat::STEEL, (s.point)(u, y - 0.1, v), (s.point)(u, y + 2., v), 0.075, 0x8f9794, 0.);
        block(key, u, y + 2.98, v, 0.42, 2.1, 0.42, 0xffffff);
        block(Mat::STEEL, u, y + 4.045, v, 0.44, 0.03, 0.44, 0xc9a02c);
        block(Mat::RUBBER, u, y + 1.92, v, 0.44, 0.03, 0.44, solid);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::subway_entrances::entrances;

    #[test]
    fn samgakji_two_tape_stays_on_both_rows_of_window_posts() {
        let e = entrances().find(|e| e.node == "2385324666").unwrap();
        let form = exit_form(e);
        assert!(matches!(exit_shape(e).shape, Shape::Plain) && !form.round);
        assert_eq!(form.mouth, Some("ee"));
        let mut black = [[0; 3]; 2];
        let mut yellow = [[0; 3]; 2];
        samgakji_tape(e, &v3, |corners, ink| {
            let side = usize::from(corners[0].x > 0.);
            let posts: [f64; 3] = [-0.73, 0.73, 2.19];
            let i = posts.iter().position(|&v| (corners[0].z - v).abs() < 0.056).unwrap();
            for p in corners {
                assert!((p.x.abs() - 0.912).abs() < 1e-6);
                assert!((p.z - posts[i]).abs() < 0.056 && p.y > 1.072 && p.y < 2.);
            }
            match ink {
                0x232324 => black[side][i] += 1,
                0xf7c32d => yellow[side][i] += 1,
                _ => panic!(),
            }
        });
        assert_eq!(black, [[8; 3]; 2]);
        assert_eq!(yellow, [[9; 3]; 2]);
        let other = entrances().find(|e| e.node == "2385324676").unwrap();
        samgakji_tape(other, &v3, |_, _| panic!());
    }

    #[test]
    fn cheonggu_one_keeps_both_escalators_clear_of_the_piers() {
        use crate::course::Course;
        use crate::material::Surfaces;
        use crate::seoul::network::{Database, departure};
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&db, "K5", 0, 1., None, None);
        let c = Arc::new(Course::new(&plan.line, 1., &tracks));
        let b = Batch::new(&c, &Surfaces::open(), "");
        for (exit, mouth, back) in [("1", "ee", 0.50), ("3", "ss", 0.66)] {
            let e = entrances().find(|e| (e.station, e.exit) == ("청구", exit)).unwrap();
            let form = exit_form(e);
            assert!(form.pier && form.mouth == Some(mouth));
            let parts = std::cell::RefCell::new(Vec::new());
            let block = |m: Mat, u: f64, y: f64, v: f64, w: f64, h: f64, d: f64, _: u32| {
                let z = v + e.length / 2.;
                parts.borrow_mut().push((m, u.abs() - w / 2., y - h / 2., z - d / 2., z + d / 2.));
            };
            let site = Site { point: &v3, block: &block, ground: &|_, _| 0., frame: 0, glaze: None };
            pier_roof(&b, e, &site);
            let piers = parts.take();
            let feet: Vec<_> = piers.iter().filter(|p| p.0 == Mat::BASE && p.2.abs() < 1e-6).collect();
            assert_eq!(feet.len(), 2);
            assert!(feet.iter().all(|p| p.1 > 2.2 && (p.3 + 0.06).abs() < 1e-6 && (p.4 - back).abs() < 1e-6));
            let shafts: Vec<_> = piers.iter().filter(|p| p.0 == Mat::BASE && (p.2 - 0.50).abs() < 1e-6).collect();
            assert_eq!(shafts.len(), 2);
            assert!(shafts.iter().all(|p| (p.3 + 0.02).abs() < 1e-6 && (p.4 - back + 0.04).abs() < 1e-6));
            if exit == "1" {
                let list = lanes(e.width, form.mouth.unwrap());
                assert_eq!(list.len(), 2);
                assert!(list.iter().all(|l| l.lift && l.width - 0.56 > 1.));
                escalator_heads(&b, e, &site, &list, false);
                let heads = parts.take();
                // The four sensor plinths stand on the floor. The black front covers start 20 cm above it.
                let plinths: Vec<_> = heads.iter().filter(|q| q.0 == Mat::BASE && q.2.abs() < 1e-6).collect();
                assert_eq!(plinths.len(), 4);
                assert_eq!(heads.iter().filter(|q| q.0 == Mat::RUBBER && (q.2 - 0.20).abs() < 1e-6).count(), 4);
                for p in feet {
                    assert!(plinths.iter().all(|q| (q.3 - p.4 - 0.035).abs() < 1e-6));
                    assert!(heads.iter().all(|q| q.3 >= p.4 + 0.034));
                }
            }
        }
    }

    #[test]
    fn cheonggu_one_has_two_routes_above_the_pier_name() {
        let e = entrances().find(|e| e.node == "3401297208").unwrap();
        assert!(exit_form(e).pier);
        let (routes, top) = pier_heading(e);
        assert_eq!(routes.len(), 2);
        assert_eq!((routes[0].0, routes[1].0), ("5", "6"));
        assert!(routes[0].2 > PIER_ROUTE_RADIUS && routes[1].2 + PIER_ROUTE_RADIUS < 64.);
        assert!(routes[1].2 - routes[0].2 > 2. * PIER_ROUTE_RADIUS);
        assert!(30. + PIER_ROUTE_RADIUS < top && top + 42. * (e.station.chars().count() as f64) < 231.);
        assert_eq!(entrances().filter(|e| !pier_heading(e).0.is_empty()).count(), 1);
        let other = entrances().find(|e| e.node == "3401297210").unwrap();
        assert!(pier_heading(other).0.is_empty());
        assert_eq!(pier_heading(other).1, 18.);
    }

    /// The plate hangs on a stone post, and only where a photograph shows it. 28665 shows none.
    #[test]
    fn plates_hang_on_the_posts_of_known_exits() {
        for id in LISTS.plate.keys() {
            let e = entrances().find(|e| format!("{}/{}", e.station, e.exit) == **id).unwrap_or_else(|| panic!("{id}"));
            let form = exit_form(e);
            assert!((form.stone || form.truss) && !form.pier, "{id}");
        }
        assert!(entrances().filter(|e| e.station == "김포공항").all(|e| exit_form(e).plate.is_none()));
    }

    #[test]
    fn wangsimni_four_keeps_the_studs_and_pole_clear() {
        let mut selected = entrances().filter(|e| wangsimni_four(e));
        let e = selected.next().unwrap();
        assert!(selected.next().is_none());
        let kind = exit_shape(e);
        assert!(kind.stone && kind.iron && matches!(kind.shape, Shape::Plain));
        assert!(!wangsimni_four(&Entrance { exit: "11", ..*e }));
        assert!(!wangsimni_four(&Entrance { node: "other", ..*e }));
        let [pole, _] = pole_place(e).unwrap();
        let half = e.width / 2.;
        let front = -e.length / 2.;
        for u in [-half, half] {
            let mut faces = 0;
            wangsimni_cap(u, front + 0.2, |q| {
                for [x, y, z] in q {
                    assert!(x.abs() > half - 0.215 && x < pole - 0.235);
                    assert!((1.439..=1.601).contains(&y) && (front - 0.031..=front + 0.431).contains(&z));
                }
                faces += 1;
            });
            assert_eq!(faces, 17);
        }
        for length in [e.length - 0.53, e.width - 0.26] {
            let mut counts = [0; 2];
            wangsimni_mesh(length, |strip, shift| {
                for [t, y] in strip {
                    assert!((0.0..=1.).contains(&t) && y > 1.072 && y < 1.53);
                }
                assert!(shift.abs() < 0.025);
                counts[usize::from(shift > 0.)] += 1;
            });
            assert!(counts[0] > 0 && counts[0] == counts[1]);
        }
    }

    #[test]
    fn terminal_five_lattice_is_inside_the_right_panes_above_the_cap() {
        let e = entrances().find(|e| e.node == "3146849639").unwrap();
        let kind = exit_shape(e);
        assert!(kind.stone && !kind.iron && matches!(kind.shape, Shape::Plain));
        let edge = e.width / 2. - 0.13;
        // Looking in from the pavement, sight is along +v. In world XZ,
        // sight crossed with up gives (-cos yaw, sin yaw), independently of Hand.
        let (s, c) = js::sin_cos(e.yaw);
        let right = |u: f64, v: f64| {
            let (dx, dz) = (c * u + s * v, -s * u + c * v);
            -c * dx + s * dz
        };
        // The number 5 pillar and the accessibility plate flank the same side.
        assert!(matches!(pole_side(e), Some(Stand::Right)));
        let plate = exit_form(e).plate.unwrap() * (e.width / 2. - 0.17);
        assert!(right(plate, -e.length / 2. - 0.046) > 0.);
        let mut bars = 0;
        terminal_lattice(e, |u, [v, h], [w, k], r| {
            // Inboard of the posts and panes, outboard of the handrail.
            assert!(u * plate > 0.);
            for along in [v, w] {
                let offset = right(u, along);
                assert!(offset + r < edge - 0.056 && offset - r > edge - 0.14 + 0.037);
            }
            assert!(v >= -e.length / 2. + 0.43 && w <= e.length / 2. - 0.109);
            assert!(h.min(k) - r > 1.06 && h.max(k) + r < 1.47);
            bars += 1;
        });
        assert_eq!(bars, 41);
        let other = entrances().find(|e| (e.station, e.exit) == ("고속터미널", "6")).unwrap();
        terminal_lattice(other, |_, _, _, _| panic!());
    }
}
