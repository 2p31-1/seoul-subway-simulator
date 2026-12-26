//! Colour light signals of the national railway beside the ones that the
//! block plan needs (`wayside.rs`): route indicators, repeaters, shunting and
//! calling-on signals and the signals of roads the player does not take.
//! docs/metal-parity/rail-signals.md has the sources.
//!
//! `models` draws one signal and hands each of its lamps to the caller.
//! `places` says where they stand, `state` which lamps are lit.
use super::signal_traffic::{Aspect, SignalState};
use crate::course::Course;
use std::sync::Arc;

pub mod gyeyang;
pub mod models;
pub mod places;
pub mod plan_head;
pub mod state;

/// What stands there. Sizes and the order of the lamps are in `models`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Home, starting, block and protecting signals, by the number of lamps.
    Main { lamps: u8 },
    /// Three white lamps that repeat a signal out of sight.
    Repeater,
    /// White lamps for up to three ways: an upright row, or one that turns to a side.
    RouteRows,
    /// One letter or figure for four ways and more.
    RouteText,
    /// Two arrows, the upper one to the right and the lower one to the left.
    RouteArrows,
    /// Lamps for moves in the yard over a dark box, their route indicator, on a post or low on
    /// the ground: two, or three with `route`, the third white. Three low ones beside the
    /// post of a signal have no box.
    Shunt { low: bool, route: bool },
    /// A slanting row of white lamps under a home signal.
    Calling,
}
/// What carries it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mount {
    /// A post of its own: concrete with a ladder, or a thin steel tube.
    Post,
    /// Under or beside another head on the same post. No post is drawn.
    Shared,
    /// Hung from a gantry or a beam, whose underside is `Site::top`.
    Hung,
    /// On arms from the wall of a tunnel, which is `Site::top` to the left of the driver.
    Wall,
    /// On a low concrete foot.
    Ground,
}
/// What is written on the plate of the post.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Plate {
    pub text: String,
    /// White letters on black instead of black on white.
    pub dark: bool,
}
/// One head. `d` runs along the course, `x` across it, as in `Batch::box_`.
#[derive(Clone, Debug, PartialEq)]
pub struct Site {
    pub d: f64,
    pub x: f64,
    /// Which way its trains run along `d`.
    pub dir: f64,
    pub kind: Kind,
    pub mount: Mount,
    /// The foot of the post, and the middle of the lowest lamp, over the rails.
    pub base: f64,
    pub low: f64,
    /// Underside of the gantry for `Mount::Hung`, and how far off the wall is for `Mount::Wall`.
    pub top: f64,
    /// The side of the post with the ladder: -1 left of the driver, 1 right.
    pub ladder: f64,
    pub plate: Option<Plate>,
    pub control: Watch,
}
/// Which part of the interlocking lights the head. Indices are those of the
/// stations of the course.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Watch {
    /// The signal of the block plan at this distance, on the player's road.
    Plan { at: f64 },
    /// A signal of the plan, repeated or accompanied.
    With { at: f64 },
    /// The way out of `ways` that the player's train will take there, from
    /// the left. It lights with the signal at `at`.
    Way { at: f64, own: u8, ways: u8 },
    /// Another road. It stays at danger while nothing is known of its trains.
    Rest,
}
/// A lamp, by its place in the head.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bulb {
    Green,
    Red,
    /// The yellow lamp of Y, and the second one of YY.
    Yellow,
    Second,
    /// Of a repeater: the middle one, the ends of the level, of the slanting
    /// and of the upright row. Of a route indicator the first is the middle and the lowest.
    Centre,
    Level,
    Slant,
    Upright,
    /// The end of a row of a route indicator, from the left.
    Row(u8),
    /// The whole face of a letter indicator.
    Letter,
    /// Lamps of a shunting signal: stop, proceed, and the white one.
    ShuntStop,
    ShuntGo,
    ShuntRoute,
    Calling,
}
/// Where a lamp shines. `yaw` as in `Batch::place_r`; `radius` in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lens {
    pub d: f64,
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub radius: f64,
    pub bulb: Bulb,
}
/// What a head shows.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Display {
    pub aspect: Option<Aspect>,
    /// The way to take, from the left. None is dark.
    pub way: Option<u8>,
    pub shunt: Option<bool>,
    pub calling: bool,
}

/// Draws the heads between `a` and `z`. `lamp` puts the glass of a lamp of the
/// head that was pushed last.
pub fn draw(stages: &models::Stages, c: &Arc<Course>, a: f64, z: f64, mut head: impl FnMut(&Site, &[Lens])) {
    let mut all = places::sites(c, a, z).into_iter().peekable();
    while let Some(mut site) = all.next() {
        // The number of the road goes below the indicator, as on the line that lends them.
        if let Some(under) = all.peek().filter(|under| places::lends(&site, under)).cloned() {
            let name = site.plate.take();
            plan_head::dress(stages, &site, &under, name);
        }
        // What a letter indicator says is lit up in its face, not on a plate.
        let says = if site.kind == Kind::RouteText { site.plate.take() } else { None };
        let mut lenses = vec![];
        stages.draw(&site, &mut |lens| match (&says, lens.bulb) {
            (Some(plate), Bulb::Letter) => lenses.extend(dots(&plate.text, lens, site.dir)),
            _ if site.kind == Kind::RouteArrows => lenses.extend(arrow(lens, site.dir)),
            _ => lenses.push(lens),
        });
        head(&site, &lenses);
    }
}
/// The first figure of a text as rows of lamps, five by seven, in the square
/// face around `at`.
fn dots(text: &str, at: Lens, dir: f64) -> Vec<Lens> {
    const FIGURES: [[u8; 7]; 10] = [
        [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111],
        [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        [0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b01110],
        [0b11111, 0b00001, 0b00010, 0b00100, 0b00100, 0b01000, 0b01000],
        [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110],
    ];
    let Some(figure) = text.chars().find_map(|c| c.to_digit(10)) else { return vec![] };
    let pitch = at.radius * 2. / 7.6;
    let mut out = vec![];
    for (row, bits) in FIGURES[figure as usize].into_iter().enumerate() {
        for column in (0..5).filter(|i| bits >> (4 - i) & 1 == 1) {
            let right = (column as f64 - 2.) * pitch;
            out.push(Lens { x: at.x + dir * right, y: at.y + (3. - row as f64) * pitch, radius: pitch * 0.42, ..at });
        }
    }
    out
}
/// An arrow as rows of lamps, seven high at its head and three along its shaft.
fn arrow(at: Lens, dir: f64) -> Vec<Lens> {
    let pitch = at.radius * 2. / 7.;
    let ahead = if at.bulb == Bulb::Row(2) { dir } else { -dir };
    let mut out = vec![];
    for column in 0..16 {
        let half = if column < 12 { 1 } else { 15 - column };
        for row in -half..=half {
            let along = (column as f64 - 7.5) * pitch;
            out.push(Lens { x: at.x + ahead * along, y: at.y + row as f64 * pitch, radius: pitch * 0.42, ..at });
        }
    }
    out
}
/// The colour of a lamp or None while it is out.
pub fn lit(site: &Site, bulb: Bulb, sim: &SignalState) -> Option<crate::geom::Color> {
    state::colour(bulb, &state::display(site, sim))
}
