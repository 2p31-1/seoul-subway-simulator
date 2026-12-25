//! What stands against the walls of the side platforms below ground:
//! emergency telephones with their red plates, cases with relief goods, a
//! drink machine, a defibrillator and extinguishers on the floor. Which things
//! a station has and what they stand beside was seen in the photographs named
//! below. The metres along the platform and the sizes are estimates.
use super::*;
use crate::canvas::{Align, Baseline, Font, Pen, css};
use crate::scene::korean_signs::station_font;
use crate::scene::stations::lean_wall::lean_at;
use crate::scene::stations::line2_campus::print;
use crate::scene::stations::metro_kit::{extinguisher as bottle, sos_pillar};
use crate::scene::stations::platform_form::{Form, wall_runs};
use crate::scene::stations::platform_lift::platform_lift;

const RED: u32 = 0xb5202a;
const PINK: u32 = 0xd8256a;
const BLUE: u32 = 0x2f7fb5;
const YELLOW: u32 = 0xe0b81f;
const ORANGE: u32 = 0xd9812a;

#[derive(Clone, Copy)]
enum Thing {
    /// Colours of the plate and of the telephone below it.
    Phone(u32, u32),
    /// The red pillar of the older lines.
    Pillar,
    /// Relief goods behind two sliding panes, and the colour of the frame.
    Case(u32),
    /// Steel doors with small panes, let into the wall.
    Doors,
    Drinks(u32),
    Heart,
    Bottle,
    /// White doors with dark panes, level with the wall under a blue strip.
    Niche,
}
impl Thing {
    fn name(self) -> &'static str {
        match self {
            Thing::Phone(..) => "under phone",
            Thing::Pillar => "under pillar",
            Thing::Case(_) | Thing::Doors => "under case",
            Thing::Drinks(_) => "under drinks",
            Thing::Heart => "under heart",
            Thing::Bottle => "under bottle",
            Thing::Niche => "under niche",
        }
    }
    /// Half of the wall it takes up, with a little room.
    fn half(self) -> f64 {
        match self {
            Thing::Phone(..) => 0.28,
            Thing::Pillar => 0.27,
            Thing::Case(_) => 0.65,
            Thing::Doors => 0.7,
            Thing::Drinks(_) => 0.65,
            Thing::Heart => 0.33,
            Thing::Bottle => 0.2,
            Thing::Niche => 0.67,
        }
    }
    /// From the wall to the middle of it.
    fn out(self) -> f64 {
        match self {
            Thing::Phone(..) => 0.1,
            Thing::Pillar => 0.17,
            Thing::Case(_) => 0.24,
            Thing::Doors => 0.04,
            Thing::Drinks(_) => 0.42,
            Thing::Heart => 0.3,
            Thing::Bottle => 0.17,
            Thing::Niche => 0.04,
        }
    }
}

/// The things of each platform and about how far from its middle they stand, in
/// the direction of the first course. The free spot nearest to it is taken.
fn things(line: &str, stop: &str) -> &'static [(Thing, f64)] {
    use Thing::*;
    match (line, stop) {
        // Between two benches (7143, 7147) and at the end of one (42907).
        ("K5", "558") => &[(Doors, 39.3), (Phone(PINK, ORANGE), 28.)],
        // Past a name board and a hydrant (5836), beside a name board (36567).
        ("K7", "757") => &[(Phone(RED, YELLOW), 30.), (Case(0x746c57), -30.)],
        // Past a name board (6666), before the lift (6663).
        ("K7", "760") => &[(Phone(RED, YELLOW), -34.), (Case(0xc8743a), 28.)],
        // On the leaning wall, just before the foot of the stairs (6341). Both
        // directions share one model, whose stairs rise from 9.6 m before the
        // middle towards the end of the line.
        ("K7", "761") => &[(Phone(RED, ORANGE), -13.35)],
        // Between hydrants and a bench (6612), beside the hand lamps (6616), and
        // beside a hydrant near a corner (36185).
        ("K8", "804") => &[(Phone(PINK, ORANGE), 35.4), (Drinks(0xe9ebec), -28.), (Heart, -48.)],
        // Beside a name board (5794) and near a hydrant (42366).
        ("K3", "310") => &[(Phone(RED, YELLOW), 30.), (Bottle, -34.)],
        // Beside a name board (42369).
        ("K3", "311") => &[(Phone(RED, YELLOW), 30.)],
        // Between a name board and a bench (6816).
        ("K2", "238") => &[(Pillar, -35.)],
        // At the end of a picture, past a bench (7295).
        ("K4", "439") => &[(Bottle, 39.6)],
        // At the wall behind the stools (35385).
        ("K1" | "K1S" | "K1D", "128") => &[(Bottle, 30.)],
        _ => &[],
    }
}

/// Bays of the walls in station.rs.
const BAY: f64 = 4.7;
/// The stairs take up from 11 m before the middle to 0.9 m past it. Lines 1, 2
/// and 4 draw them the other way round for the trains back, so both sides are
/// left free. After them the foot of the stairs and two metres.
const STAIRS: f64 = 11. + 11.07;
/// The telephone of Seongnam hangs beside the stairs. It stands in nobody's way.
fn nearest(line: &str, stop: &str) -> f64 {
    if (line, stop) == ("K7", "761") { 11. + 1.8 } else { STAIRS }
}

/// Both side walls of a platform as station.rs draws them.
pub(crate) struct Sides<'a> {
    pub form: Option<&'a Form>,
    pub walls: [f64; 2],
    pub ends: [f64; 2],
    pub floor: f64,
    /// Width of the name boards.
    pub board: f64,
    /// Metres from the middle to the lockers.
    pub lockers: [f64; 2],
}

/// What hangs or stands against the walls already, in metres from the middle.
/// The boards are counted from one end, so trains of the two directions find
/// them in other bays. The places of both are left free.
fn taken(line: &str, stop: &str, half: f64, sides: &Sides) -> Vec<[f64; 2]> {
    let late = matches!(line, "K5" | "K7" | "K8");
    let plain = matches!(stop, "558" | "804");
    let end = js::floor((half - 3.) / BAY) as i32;
    let bays = (-end..=end).filter_map(|n| {
        let index = n + end;
        let room = if n == 0 || index % 3 == 1 {
            // Every other board of Lines 5 to 8 has lamps and a hydrant beside it.
            if late && index / 3 % 2 == 0 { 3.65 } else { sides.board / 2. + 0.05 }
        } else if plain {
            return None;
        } else if index % 10 == 2 {
            if late { 1.55 } else { 2.35 }
        } else if index % 5 == 2 || late && index % 6 != 0 {
            return None;
        } else {
            1.7
        };
        Some((f64::from(n) * BAY, room))
    });
    let bench = if line.starts_with("K1") { 2.3 } else { 1.1 };
    let benches = [18.8, 37.6].map(|o| (o, bench));
    let lockers = sides.lockers.map(|o| (o, 0.75)).into_iter().filter(|_| !late);
    let lift = platform_lift(line, stop).map(|lift| (lift.at, lift.width / 2. + 0.7));
    bays.chain(benches).chain(lockers).chain(lift).flat_map(|(o, room)| [[o - room, o + room], [-o - room, room - o]]).collect()
}
/// The free place nearest to `near` for something that is `room` wide to each
/// side, at least `least` from the middle.
fn place(taken: &[[f64; 2]], half: f64, least: f64, near: f64, room: f64) -> Option<f64> {
    let free = |u: &f64| {
        let far = js::abs(*u);
        far - room >= least && far + room <= half - 3. && taken.iter().all(|[from, to]| u + room <= *from || u - room >= *to)
    };
    js::range(0., 1200.).flat_map(|k| [near + k * 0.05, near - k * 0.05]).find(free)
}

pub(crate) fn fit(b: &Batch, st: &Platform, sides: &Sides) {
    let (line, stop) = (&*b.course.line.code, st.stop.code.as_str());
    let list = things(line, stop);
    if bare() || WEB_LOOK || list.is_empty() {
        return;
    }
    let mut full = taken(line, stop, st.half, sides);
    for &(thing, near) in list {
        let Some(u) = place(&full, st.half, nearest(line, stop), near, thing.half()) else { continue };
        let room = thing.half() + 0.4;
        full.push([u - room, u + room]);
        let d = st.d + u * b.course.dir;
        for (wall, s) in [(sides.walls[0], 1.), (sides.walls[1], -1.)] {
            let runs = wall_runs(sides.form, sides.ends[0], sides.ends[1], st.d, wall, s, Some(b.course.dir));
            let Some(run) = runs.iter().find(|run| d - room > run.a && d + room < run.z) else { continue };
            let lean = sides.form.is_some_and(|form| form.tilt);
            draw(b, thing, d, run.x, s, sides.floor, lean);
        }
    }
}
/// Things on the back walls of the lines of `Fit`.
pub(crate) fn back_wall(b: &Batch, st: &Platform, x: f64, s: f64, f: f64) {
    if bare() || WEB_LOOK {
        return;
    }
    let at = |u: f64| st.d + u * b.course.dir;
    match (&*b.course.line.code, st.stop.code.as_str()) {
        // Seoul Forest (46019): a red plate and a round call point on the wall
        // between the notices and the foot of the stairs.
        ("Kd", "K211") => {
            let d = at(12.8);
            placed("under phone", d, x + s * 0.1);
            plate(b, d, x, s, f, RED);
            b.pole(Mat::BASE, d, x + s * 0.03, f + 1.5, 0.05, 0.1, 0xe4e4e0);
            b.box_(Mat::BASE, d, x + s * 0.02, f + 1.5, 0.04, 0.12, 0.12, 0xdadbd8);
        }
        // Magongnaru (35224): bags on shelves in a grey frame, beside a bench.
        ("Ke", "A042") => draw(b, Thing::Case(0x8d979f), at(44.), x, s, f, false),
        _ => {}
    }
}
/// Sosa (36536): the goods are let into the wall. Between the map and a bench.
pub(crate) fn seohae_wall(b: &Batch, st: &Platform, x: f64, s: f64, f: f64) {
    if !bare() && !WEB_LOOK && (&*b.course.line.code, st.stop.code.as_str()) == ("Ki", "S16") {
        draw(b, Thing::Niche, st.d - 2.45 * b.course.dir, x, s, f, false);
    }
}
/// Incheon (42226, 42227): a red plate on a round pier and an extinguisher
/// below it. Which pier is an estimate. Both faces have them.
pub(crate) fn pier(b: &Batch, st: &Platform, d: f64, x: f64, r: f64, f: f64) {
    let here = (&*b.course.line.code, st.stop.code.as_str()) == ("Kd", "K272") && js::abs(d - st.d - 54. * b.course.dir) < 0.1;
    if bare() || WEB_LOOK || !here {
        return;
    }
    for s in [-1., 1.] {
        let face = x + s * r;
        placed("under plate", d, face + s * 0.2);
        plate(b, d, face, s, f, RED);
        draw(b, Thing::Bottle, d, face, s, f, false);
    }
}

fn draw(b: &Batch, thing: Thing, d: f64, x: f64, s: f64, f: f64, lean: bool) {
    placed(thing.name(), d, x + s * thing.out());
    match thing {
        Thing::Phone(sign, body) => {
            // Each part keeps to the wall at its own height.
            let at = |h: f64| x + s * if lean { lean_at(h) } else { 0. };
            plate(b, d, at(2.2), s, f, sign);
            telephone(b, d, at(1.2), s, f, body);
        }
        Thing::Pillar => sos_pillar(b, d, x, s, f),
        Thing::Case(frame) => relief_case(b, d, x, s, f, frame),
        Thing::Doors => steel_doors(b, d, x, s, f),
        // One machine of a row is drawn half a pitch before the middle.
        Thing::Drinks(body) => vendors(b, d + 0.62, x + s * 0.42, f, s, &[body], false),
        Thing::Heart => heart_stand(b, d, x + s * 0.3, s, f),
        Thing::Bottle => bottle(b, d, x + s * 0.17, f),
        Thing::Niche => niche(b, d, x, s, f),
    }
}

/// A plate that stands out from the wall and is read along the platform.
fn plate(b: &Batch, d: f64, x: f64, s: f64, f: f64, color: u32) {
    let sign = print(b, "under-sos", 256., 256., handset);
    let (out, y) = (x + s * 0.22, f + 2.32);
    b.box_(Mat::STEEL, d, x + s * 0.02, y, 0.04, 0.2, 0.05, 0x9da1a2);
    b.box_(Mat::PAINT, d, out, y, 0.36, 0.36, 0.03, color);
    for o in [-1., 1.] {
        b.face(sign, d + o * 0.018, out, y, 0.33, 0.33, if o < 0. { 0. } else { js::PI }, 0xffffff, 0.);
    }
}
/// White handset over the letters.
fn handset(p: &Pen, _: f64, _: f64) {
    p.set_fill_style(css("#f6f4f0"));
    p.save();
    p.translate(120., 92.);
    p.rotate(-0.42);
    p.fill_rect(-34., -66., 26., 132.);
    for y in [-70., 28.] {
        p.fill_rect(-34., y, 62., 42.);
    }
    p.restore();
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(false, "SOS"), 800, 76.));
    p.fill_text("SOS", 128., 212., Some(220.));
}
/// Telephone with a black handset on the left and a dark dial.
fn telephone(b: &Batch, d: f64, x: f64, s: f64, f: f64, color: u32) {
    let y = f + 1.36;
    b.box_(Mat::STEEL, d, x + s * 0.02, y, 0.04, 0.46, 0.3, 0x9da1a2);
    b.box_(Mat::PAINT, d, x + s * 0.09, y, 0.12, 0.38, 0.25, color);
    b.box_(Mat::RUBBER, d - s * 0.075, x + s * 0.17, y, 0.05, 0.25, 0.05, 0x1c1e20);
    b.box_(Mat::RUBBER, d + s * 0.05, x + s * 0.152, y + 0.04, 0.008, 0.14, 0.1, 0x2b2e31);
}

/// Case with bags of masks on five shelves (36567). The red strips say what it
/// is for. The mark and the small print of the photograph are left out.
fn relief_case(b: &Batch, d: f64, x: f64, s: f64, f: f64, frame: u32) {
    let front = print(b, "under-relief", 480., 700., shelves);
    b.box_(Mat::PAINT, d, x + s * 0.24, f + 0.97, 0.42, 1.82, 1.2, frame);
    b.box_(Mat::RUBBER, d, x + s * 0.24, f + 0.03, 0.4, 0.06, 1.16, 0x23272b);
    b.box_(Mat::RUBBER, d, x + s * 0.452, f + 0.99, 0.004, 1.66, 1.08, 0x20252a);
    b.face(front, d, x + s * 0.457, f + 0.99, 1.06, 1.64, s * js::PI / 2., 0xffffff, 0.);
    // The two panes slide past each other.
    b.box_(Mat::PAINT, d, x + s * 0.465, f + 0.99, 0.02, 1.66, 0.07, frame);
    b.box_(Mat::RUBBER, d + 0.02, x + s * 0.477, f + 0.93, 0.004, 0.12, 0.02, 0x2b2e31);
}
fn shelves(p: &Pen, w: f64, h: f64) {
    const BAGS: [&str; 4] = ["#b9bfc3", "#d5d9db", "#a3abb1", "#c7ccce"];
    p.set_fill_style(css("#272d32"));
    p.fill_rect(0., 0., w, h);
    for row in 0..5 {
        let y = f64::from(row) * h / 5.;
        for i in 0..6 {
            let x = 12. + f64::from(i) * 78.;
            let low = f64::from((i * 5 + row * 3) % 4) * 7.;
            p.set_fill_style(css(BAGS[((i + row * 3) % 4) as usize]));
            p.fill_rect(x, y + 30. + low, 66., h / 5. - 42. - low);
            p.fill_rect(x + 14., y + 20. + low, 34., 14.);
        }
        p.set_fill_style(css("#8a9094"));
        p.fill_rect(0., y + h / 5. - 10., w, 8.);
    }
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    for (text, y) in [("구호용품보관함", 118.), ("화재발생시 사용", 300.)] {
        p.set_fill_style(css("#cf3326"));
        p.fill_rect(w / 2. + 14., y, w / 2. - 22., 54.);
        p.set_fill_style(css("#f6f4f0"));
        p.set_font(Font::new(station_font(false, text), 700, 32.));
        p.fill_text(text, w * 0.75, y + 27., Some(w / 2. - 34.));
    }
}

/// Five steel doors with small panes, two above and three below, all but level
/// with the wall (42907).
fn steel_doors(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    b.box_(Mat::STEEL, d, x + s * 0.03, f + 1.02, 0.06, 1.8, 1.3, 0xa9adae);
    for [at, h, wide, tall] in
        [[-0.32, 1.52, 0.62, 0.76], [0.32, 1.52, 0.62, 0.76], [-0.42, 0.63, 0.42, 0.98], [0.22, 0.86, 0.82, 0.52], [0.22, 0.34, 0.82, 0.4]]
    {
        let q = d + s * at;
        b.box_(Mat::STEEL, q, x + s * 0.066, f + h, 0.012, tall, wide, 0xbec2c3);
        b.box_(Mat::RUBBER, q, x + s * 0.074, f + h, 0.004, tall * 0.56, wide * 0.6, 0x262c31);
        b.box_(Mat::BASE, q, x + s * 0.078, f + h - tall * 0.1, 0.004, tall * 0.32, wide * 0.5, 0xc4c9cb);
        b.box_(Mat::RUBBER, q + s * wide * 0.42, x + s * 0.078, f + h, 0.012, 0.12, 0.025, 0x25282a);
    }
}

/// White doors level with the wall, a tall pane beside two others, under a
/// blue strip (36536). The small print and the mark are left out.
fn niche(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let head = print(b, "under-strip", 640., 100., strip);
    b.box_(Mat::PAINT, d, x + s * 0.02, f + 1.26, 0.04, 1.2, 1.28, 0xe8e8e5);
    b.box_(Mat::PAINT, d, x + s * 0.02, f + 1.96, 0.04, 0.2, 1.28, BLUE);
    b.face(head, d, x + s * 0.044, f + 1.96, 1.26, 0.19, s * js::PI / 2., 0xffffff, 0.);
    for [at, h, wide, tall] in [[-0.42, 1.24, 0.26, 0.98], [0.2, 1.62, 0.66, 0.26], [0.2, 1.06, 0.66, 0.62]] {
        let q = d + s * at;
        b.box_(Mat::BASE, q, x + s * 0.041, f + h, 0.006, tall + 0.1, wide + 0.1, 0xd9dad7);
        b.box_(Mat::RUBBER, q, x + s * 0.046, f + h, 0.006, tall, wide, 0x23292d);
        b.box_(Mat::BASE, q, x + s * 0.051, f + h - tall * 0.16, 0.004, tall * 0.5, wide * 0.8, 0xa9b0b4);
    }
}
fn strip(p: &Pen, w: f64, h: f64) {
    const TEXT: &str = "구호용품보관함";
    p.set_fill_style(css("#2f7fb5"));
    p.fill_rect(0., 0., w, h);
    p.set_fill_style(css("#f6f4f0"));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(false, TEXT), 700, 58.));
    p.fill_text(TEXT, w / 2., h / 2., Some(w - 60.));
}

/// Red stand with a defibrillator behind a small window over a white sheet.
fn heart_stand(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let paint: u32 = 0xc42028;
    b.box_(Mat::PAINT, d, x, f + 0.02, 0.4, 0.04, 0.5, paint);
    b.box_(Mat::PAINT, d, x, f + 0.82, 0.12, 1.56, 0.42, paint);
    b.box_(Mat::BASE, d, x + s * 0.062, f + 1.3, 0.004, 0.42, 0.33, 0xe9e8e4);
    b.box_(Mat::RUBBER, d, x + s * 0.066, f + 1.31, 0.004, 0.3, 0.23, 0x3a1a20);
    b.box_(Mat::BASE, d, x + s * 0.062, f + 0.6, 0.004, 0.86, 0.35, 0xefeeea);
    for i in 0..5 {
        let h = f + 0.92 - f64::from(i) * 0.15;
        b.box_(Mat::PAINT, d - s * 0.13, x + s * 0.066, h, 0.004, 0.06, 0.05, paint);
        b.box_(Mat::BASE, d + s * 0.03, x + s * 0.066, h, 0.004, 0.015, 0.2, 0x8d9091);
    }
}

#[cfg(test)]
mod tests {
    use super::super::clear::{Drawn, drawn};
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::station::Station;
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::sync::Arc;

    /// Half the length along the wall, half the depth, the lowest and the
    /// highest part above the floor.
    fn size(name: &str) -> [f64; 4] {
        match name {
            "under phone" => [0.2, 0.32, 1.1, 2.52],
            "under pillar" => [0.21, 0.22, 0., 2.37],
            "under case" => [0.66, 0.25, 0., 1.94],
            "under drinks" => [0.58, 0.43, 0., 1.87],
            "under heart" => [0.26, 0.21, 0., 1.62],
            "under niche" => [0.66, 0.06, 0.6, 2.08],
            "under plate" => [0.2, 0.21, 2.12, 2.52],
            _ => [0.14, 0.14, 0., 0.6],
        }
    }
    /// Things that hang on the wall beside the foot of the stairs, as in the
    /// photographs 6341 and 46019. The 11.07 m are for what stands on the floor
    /// in the way of people before the stairs. These two reach at most 20 cm
    /// from the foot of the wall, and a plate above the heads, from 2.1 m up, at
    /// most 40 cm (an estimate). The last number is how far the foot of the wall
    /// stands out from where the thing is hung: that of Seongnam leans back.
    fn beside_stairs(line: &str, code: &str, name: &str) -> Option<f64> {
        match (line, code, name) {
            ("K7", "761", "under phone") => Some(lean_at(0.)),
            ("Kd", "K211", "under phone") => Some(0.),
            _ => None,
        }
    }
    /// Where the flights are, before and past the middle.
    fn flights(line: &str) -> [[f64; 2]; 2] {
        match line {
            "Kd" | "Ke" => [[16., 25.8], [-25.8, -16.]],
            "Ki" => [[14.5, 35.5], [-35.5, -14.5]],
            _ => [[-11., 0.9], [-0.9, 11.]],
        }
    }
    /// The foot of each flight in the model, from the middle along its course.
    fn feet(line: &str) -> &'static [f64] {
        if line == "Kd" { &[16., -16.] } else { &[-9.65] }
    }
    /// Every wall has its things. They are at the same spot on the ground from
    /// either direction, away from the stairs and the doors, and in nothing else.
    #[test]
    fn the_walls_below_ground_have_room() {
        const ROOM: f64 = 11.07;
        const SAME: f64 = 5.;
        const ROWS: [(&str, &str, &[&str]); 14] = [
            ("K5", "558", &["under case", "under phone"]),
            ("K7", "757", &["under phone", "under case"]),
            ("K7", "760", &["under phone", "under case"]),
            ("K7", "761", &["under phone"]),
            ("K8", "804", &["under phone", "under drinks", "under heart"]),
            ("K3", "310", &["under phone", "under bottle"]),
            ("K3", "311", &["under phone"]),
            ("K2", "238", &["under pillar"]),
            ("K4", "439", &["under bottle"]),
            ("K1", "128", &["under bottle"]),
            ("Kd", "K211", &["under phone"]),
            ("Ki", "S16", &["under niche"]),
            ("Ke", "A042", &["under case"]),
            ("Kd", "K272", &["under plate", "under bottle"]),
        ];
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        let mut wrong: Vec<String> = vec![];
        for (line, code, names) in ROWS {
            let mut seen: Vec<Vec<(&str, [f64; 2])>> = vec![];
            for dir in [1_f64, -1_f64] {
                let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let st = c.stations.iter().find(|s| s.stop.code == code && !s.absent).unwrap_or_else(|| panic!("{line} {code}"));
                PLACED.with_borrow_mut(Vec::clear);
                drop(drawn());
                drop(Station::new(&c, &kit, st, &net));
                // From here on `c` and `st` are those of the model.
                let Drawn { c, st, boxes, things, .. } = drawn().unwrap_or_else(|| panic!("{line} {code} gave no boxes"));
                let (floor, gap) = (c.line.train.floor - 0.026, gap_at(&c, st.d));
                let steps = flights(line);
                let mut bad = |what: String| wrong.push(format!("{line} {dir:+} {code} {what}"));
                let mut spots = vec![];
                for name in names {
                    let count = things.iter().filter(|t| t.0 == *name).count();
                    if count != 2 {
                        bad(format!("{name}: {count} on two walls"));
                    }
                }
                for &(name, d, x) in things.iter().filter(|t| t.0.starts_with("under ")) {
                    let u = (d - st.d) * c.dir;
                    let [long, deep, low, high] = size(name);
                    let away = steps.iter().map(|[from, to]| js::max(from - u, u - to)).fold(f64::INFINITY, js::min);
                    let hung = beside_stairs(line, code, name);
                    if away < if hung.is_some() { 1.5 } else { ROOM } {
                        bad(format!("{name} at {u:.1}: {away:.2} m from the stairs"));
                    }
                    let edge = js::min(js::abs(x), js::abs(x - gap)) - js::abs(st.edge) - deep;
                    if edge < 0.9 {
                        bad(format!("{name} at {u:.1}: {edge:.2} m from the edge"));
                    }
                    let ends = |at: f64, size: f64| [at - js::abs(size) / 2., at + js::abs(size) / 2.];
                    if let Some(foot) = hung {
                        // Before the lowest step, not past the top of the stairs.
                        if !feet(line).iter().any(|at| (1.5..4.5).contains(&js::abs(at - (d - st.d))) && away >= 1.5) {
                            bad(format!("{name} at {u:.1} is not beside the foot of the stairs"));
                        }
                        // The rows of tactile paving before the doors end within 1.5 m.
                        if edge < 1.5 {
                            bad(format!("{name} at {u:.1}: {edge:.2} m from the edge, over the paving"));
                        }
                        let s = if x < gap / 2. { 1. } else { -1. };
                        let wall = x - s * 0.1 + s * foot;
                        let mut parts = 0;
                        for q in &boxes {
                            let ([from, to], [under, top], [left, right]) = (ends(q.d - d, q.l), ends(q.y - floor, q.h), ends(q.x, q.w));
                            let near = js::max(left - x, x - right) < deep;
                            if near && from > -long - 0.01 && to < long + 0.01 && under > low - 0.01 && top < high + 0.01 {
                                parts += 1;
                                let reach = js::max((left - wall) * s, (right - wall) * s);
                                if reach > if under >= 2.1 { 0.405 } else { 0.205 } {
                                    bad(format!("{name} at {u:.1} reaches {reach:.2} m from the wall at {under:.2} m"));
                                }
                                continue;
                            }
                            // A name board, a notice or a display behind or right beside it.
                            let board = js::abs(q.h) > 0.3 && (0.3..5.).contains(&js::abs(q.l)) && under > 0.9;
                            if board && js::max(left - x, x - right) < deep + 0.4 && from < long + 0.3 && to > -long - 0.3 {
                                bad(format!("{name} at {u:.1} hides the board of {:.2}×{:.2} at {:.1}", q.l, q.h, (q.d - st.d) * c.dir));
                            }
                        }
                        if parts == 0 {
                            bad(format!("{name} at {u:.1} has no parts"));
                        }
                    }
                    for q in &boxes {
                        let ([from, to], [foot, top], [left, right]) = (ends(q.d - d, q.l), ends(q.y - floor, q.h), ends(q.x - x, q.w));
                        let own = from > -long - 0.01 && to < long + 0.01 && foot > low - 0.01 && top < high + 0.01;
                        let meets = from < long - 0.02 && to > 0.02 - long && foot < high - 0.02 && top > low + 0.02;
                        if !own && meets && left < deep - 0.02 && right > 0.02 - deep {
                            bad(format!("{name} at {u:.1} is in {:.2}×{:.2}×{:.2} at {:.1}", q.w, q.h, q.l, (q.d - st.d) * c.dir));
                        }
                    }
                    let p = c.place(d, x * c.layout_sign(d), 0.);
                    spots.push((name, [p.x, p.z]));
                }
                seen.push(spots);
            }
            for (here, there) in [(0, 1), (1, 0)] {
                for (name, p) in &seen[here] {
                    if !seen[there].iter().any(|(other, q)| other == name && (p[0] - q[0]).hypot(p[1] - q[1]) < SAME) {
                        wrong.push(format!("{line} {code} {name} at {:.1}, {:.1} is seen from one direction only", p[0], p[1]));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
