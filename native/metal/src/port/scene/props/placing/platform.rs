//! Small things of the platforms that photographs show and the station files
//! did not have. The stations ask here whether to place them.

pub(crate) mod arex;
pub(crate) mod by_walls;
pub(crate) mod ends;
pub(crate) mod ends_arex;
pub(crate) mod ends_gaehwa;
mod ends_gwanggyo;
pub(crate) mod ends_decks;
pub(crate) mod ends_metro;
pub(crate) mod ends_light;
pub(crate) mod ends_more;
pub(crate) mod ends_short;
pub(crate) mod lamps;
pub(crate) mod machines;
mod more;
mod more_b;
pub(crate) mod open_b;
pub(crate) mod open_metro;
pub(crate) mod overhead;
pub(crate) mod seats;
mod speakers;
pub(crate) mod stalls;
pub(crate) mod under;
mod under_b;
mod under_c;
mod under_cooler;
pub(crate) mod under_island;
mod under_low;
mod under_row;
pub(crate) mod uneven;
#[cfg(test)]
mod both_things;
#[cfg(test)]
mod both_ways;
#[cfg(test)]
pub(crate) mod clear;
#[cfg(test)]
mod one_model;
#[cfg(test)]
mod overlaps;
#[cfg(test)]
mod same_place;
#[cfg(test)]
mod seated;
use super::super::platform_korail::{self as kit, Kind};
use super::super::weathered::sky;
use super::super::{Frame, Mat};
use super::*;
use crate::material::mat;
use crate::scene::stations::canopies::vendors;
use crate::scene::stations::platform_furniture::{Shop, litter_basket, platform_shop};
use crate::material::WEB_LOOK;
use crate::course::{Course, Platform};
use crate::scene::way::gap_at;

/// Telephones with the red plate on the platform posts. Hoegi, Line 1.
pub(crate) fn phones(stop: &str) -> bool {
    !bare() && stop == "123"
}
/// Drink machines against the platform walls, and how far from the middle.
/// Ichon, Line 4: a green and a yellow one side by side. The distance is
/// chosen to keep clear of the seats and the hydrant, not measured. The posters
/// leave no joint at the same distance on both sides of the middle: from 70 m
/// the two directions find the nearest pair, 68.2 and 72.9 m.
pub(crate) fn machines(line: &str, stop: &str) -> Option<([u32; 2], f64)> {
    (!bare() && line == "K4" && stop == "430").then_some(([0x1f6a3e, 0xd9cf6a], 70.))
}
fn bare() -> bool {
    #[cfg(test)]
    return super::super::BARE.get();
    #[cfg(not(test))]
    false
}

/// What the columns and the edges of a Korail platform carry. Which things
/// are there was seen in photographs (props.md). No photograph tells which
/// column it is, so the distances are estimates, as are those between the
/// cameras. Metres from the stairs in the direction of the first course, so
/// that trains of both directions find the same column. The nearest one that is
/// clear of the stairs is taken.
#[derive(Clone, Copy, Default)]
pub(super) struct Fit {
    pub phones: &'static [f64],
    /// Red plates on each side of the column instead of on one.
    double: bool,
    pub hydrants: &'static [f64],
    /// Extinguishers at the foot of the column.
    pub bottles: &'static [f64],
    pub baskets: &'static [f64],
    pub cameras: bool,
    /// Buttons that stop the trains, an orange plate and case.
    pub stops: &'static [f64],
}
/// The line and the code a station is listed under. The Suin-Bundang trains
/// share the platforms of the Ansan line from Hanyang Univ. at Ansan to Oido.
fn home<'a>(line: &'a str, stop: &'a str) -> (&'a str, &'a str) {
    match (line, stop) {
        ("KfG", _) => ("Kf", stop),
        // Gajwa has the trains for Seoul Station on a platform of its own.
        ("KcS", "K315") => (line, stop),
        ("KcS" | "KcN" | "KcD", _) => ("Kc", stop),
        ("K1S" | "K1D" | "K1G", _) => ("K1", stop),
        ("Kd", "K251") => ("K4", "449"),
        ("Kd", "K252") => ("K4", "450"),
        ("Kd", "K253") => ("K4", "451"),
        ("Kd", "K254") => ("K4", "452"),
        ("Kd", "K255") => ("K4", "453"),
        ("Kd", "K256") => ("K4", "454"),
        ("Kd", "K257") => ("K4", "455"),
        ("Kd", "K258") => ("K4", "456"),
        _ => (line, stop),
    }
}
pub(super) fn fit(line: &str, stop: &str) -> Option<Fit> {
    if bare() {
        return None;
    }
    let none = Fit::default();
    Some(match home(line, stop) {
        ("Kc", "K111") => Fit { phones: &[18.], baskets: &[18.], cameras: true, ..none },
        ("Kc", "K112") => Fit { baskets: &[33.], ..none },
        ("Kc" | "Kf", "K117") => Fit { hydrants: &[-40., 40.], ..none },
        ("Kc" | "Kf", "K118") => Fit { phones: &[-18., 18.], double: true, baskets: &[-33., 33.], ..none },
        ("Kc" | "Kf", "K119") => Fit { cameras: true, ..none },
        ("Kc", "K120") => Fit { phones: &[18.], hydrants: &[18.], bottles: &[18.], cameras: true, ..none },
        ("Kf", "K120") => Fit { phones: &[45.], bottles: &[45.], baskets: &[-45.], cameras: true, ..none },
        ("Kc" | "Kf", "K121") => Fit { phones: &[18.], baskets: &[33.], ..none },
        ("Kc", "K126") => Fit { phones: &[18.], bottles: &[33.], baskets: &[-33.], ..none },
        ("Kd", "K210") => Fit { phones: &[-18.], hydrants: &[18.], baskets: &[-33.], cameras: true, ..none },
        ("K1", "135") => Fit { phones: &[33.], ..none },
        ("K1", "136") => Fit { baskets: &[-33., 33.], ..none },
        ("K1", "137") => Fit { phones: &[33.], baskets: &[-33.], ..none },
        ("K1", "138") => Fit { phones: &[33.], bottles: &[33.], baskets: &[-33.], ..none },
        ("K1", "139") => Fit { bottles: &[33.], baskets: &[33.], ..none },
        // The rooms and the shop on the wall of platform 1 leave no room from 24 to 47 m.
        ("K1", "140") => Fit { baskets: &[-33., 19.], ..none },
        ("K1", "P144") => Fit { bottles: &[53.], ..none },
        ("K1", "P147") => Fit { phones: &[-33.], bottles: &[-33.], ..none },
        ("K1", "119") => Fit { bottles: &[33.], baskets: &[-33.], ..none },
        ("K1", "123") => Fit { bottles: &[-33., 33.], ..none },
        // Second survey: the Incheon branch, the north and the south of Line 1
        // and the Ansan line.
        ("K1", "143" | "145" | "150" | "154" | "114") => Fit { cameras: true, ..none },
        ("K1", "144") => Fit { phones: &[43.], ..none },
        ("K1", "148") => Fit { bottles: &[-33.], baskets: &[24.], cameras: true, ..none },
        ("K1", "147" | "157") => Fit { stops: &[33.], ..none },
        ("K1", "149") => Fit { phones: &[33.], stops: &[33.], ..none },
        ("K1", "151") => Fit { phones: &[-33.], stops: &[-33.], bottles: &[-73.], cameras: true, ..none },
        ("K1", "152") => Fit { phones: &[33.], double: true, baskets: &[-24.], ..none },
        ("K1", "158") => Fit { phones: &[-43.], bottles: &[24.], baskets: &[-33.], ..none },
        ("K1", "159") => Fit { phones: &[33.], stops: &[-43.], ..none },
        ("K1", "160") => Fit { phones: &[33.], ..none },
        ("K1", "161") => Fit { phones: &[-33.], double: true, cameras: true, ..none },
        ("K1", "121") => Fit { phones: &[33.], baskets: &[-43.], ..none },
        ("K1", "120") => Fit { phones: &[-33.], cameras: true, ..none },
        ("K1", "118") => Fit { bottles: &[33.], ..none },
        ("K1", "116") => Fit { phones: &[43.], baskets: &[-33.], ..none },
        ("K1", "115") => Fit { bottles: &[-24.], baskets: &[33.], ..none },
        ("K1", "113") => Fit { bottles: &[43.], baskets: &[-33.], ..none },
        // A post of the shed stands before the column at 43 m.
        ("K1", "112") => Fit { phones: &[-33.], baskets: &[33.], ..none },
        ("K1", "111") => Fit { baskets: &[33.], ..none },
        ("K1", "110") => Fit { phones: &[33.], ..none },
        ("K1", "P146") => Fit { stops: &[33.], phones: &[-33.], bottles: &[33.], ..none },
        ("K1", "P150") => Fit { stops: &[-33.], ..none },
        ("K1", "P148") => Fit { stops: &[-33.], phones: &[43.], bottles: &[-43.], baskets: &[33.], ..none },
        ("K1", "P149") => Fit { phones: &[-33.], double: true, baskets: &[33.], cameras: true, ..none },
        ("K1", "P151") => Fit { phones: &[33.], ..none },
        ("K1", "P152") => Fit { phones: &[-39.], double: true, ..none },
        ("K1", "P153") => Fit { phones: &[-33.], double: true, ..none },
        ("K4", "444") => Fit { phones: &[33.], double: true, cameras: true, ..none },
        ("K4", "447") => Fit { baskets: &[-33.], ..none },
        ("K4", "448") => Fit { bottles: &[-33.], baskets: &[24.], ..none },
        ("K4", "449") => Fit { bottles: &[-33.], baskets: &[33.], cameras: true, ..none },
        ("K4", "450") => Fit { cameras: true, ..none },
        ("K4", "451") => Fit { baskets: &[-24.], cameras: true, ..none },
        ("K4", "452") => Fit { baskets: &[43.], ..none },
        (line, stop) => return more::fit(line, stop).or_else(|| more_b::fit(line, stop)).or_else(|| open_metro::fit(line, stop)),
    })
}
/// From the axis of a column to the edge of the stone or cone at its foot, where
/// that reaches further than the shaft. What stands on the floor is before it.
fn foot(stop: &str) -> f64 {
    match stop {
        "K111" | "K112" => 0.5,
        "K110" => 0.48,
        "P157-1" => 0.43,
        "K138" => 0.39,
        "P125" | "P130" => 0.31,
        "140" => 0.28,
        "P132" => 0.22,
        _ => 0.,
    }
}
/// From the axis of a column to the front of a downpipe on the side of the
/// baskets (`downpipe` in gyeongin.rs).
fn piped(stop: &str) -> f64 {
    match stop {
        "113" => 0.44,
        "138" => 0.27,
        _ => 0.,
    }
}
/// Dobongsan: a stone seat stands close to the other face of every second column,
/// so the extinguisher is behind it.
fn behind(stop: &str) -> bool {
    stop == "113"
}
/// Paint of the machines between two columns, seen in photographs. The Line 1
/// stations repeat a dark coffee machine beside a pale one. Where only one was
/// seen, only one stands.
pub(crate) fn vending(line: &str, stop: &str) -> Option<&'static [u32]> {
    use machines::{ESPRESSO, SLIM, SNACK, TOUCH, YELLOW};
    const COFFEE: u32 = 0x3b4044;
    const PALE: u32 = 0xe4e6e4;
    const GREY: u32 = 0xb4b8bb;
    const ORANGE: u32 = 0xd0662a;
    const BLACK: u32 = 0x222426;
    const CREAM: u32 = 0xe8dfa6;
    match home(line, stop) {
        _ if bare() => None,
        ("Kd", "K210") => Some(&[PALE, COFFEE]),
        ("Kd", "K209") => Some(&[SLIM | YELLOW, GREY]),
        ("Kc", "K111") => Some(&[PALE, SLIM | GREY]),
        ("K1", "135") => Some(&[GREY, PALE]),
        ("K1", "136" | "137" | "138" | "119") => Some(&[COFFEE, PALE]),
        // Yeongdeungpo #38185, Sindorim #39576, Guro #30590 and #40309. Another stand
        // of Yeongdeungpo has one machine for snacks (#2965).
        ("K1", "139") => Some(&[ESPRESSO | GREY, PALE]),
        // A stand by tracks without screens (#38194), taken to be that of the intercity platforms.
        // Which platform it stands on is an estimate.
        ("K1", "139 far") => Some(&[lamps::CUPS | GREY, TOUCH | GREY]),
        ("K1", "140") => Some(&[PALE, ESPRESSO | GREY]),
        ("K1", "141") => Some(&[SNACK | PALE]),
        ("K1", "P144") => Some(&[PALE, COFFEE]),
        ("K1", "P147") => Some(&[SLIM | GREY, SNACK | GREY, PALE]),
        // The second survey. Photographs by station are in props.md. At Onsu
        // and Baegun only the booth was seen, its machines are an estimate.
        // The coffee machine has pictures of cups (36526, 35882, 35892). All were taken by
        // day: that they are lit at night is an estimate from Unjeong (40417).
        ("K1", "143") => Some(&[lamps::CUPS | GREY, PALE]),
        ("K1", "144" | "111") => Some(&[lamps::CUPS | GREY, PALE]),
        ("K1", "145" | "153") => Some(&[COFFEE, PALE]),
        ("K1", "146") => Some(&[PALE, COFFEE]),
        ("K1", "147") => Some(&[PALE, COFFEE, PALE]),
        ("K1", "148" | "113") => Some(&[GREY, PALE]),
        ("K1", "150") => Some(&[GREY, GREY]),
        ("K1", "152") => Some(&[GREY, BLACK]),
        ("K1", "157") => Some(&[COFFEE]),
        ("K1", "158") => Some(&[GREY, PALE, SNACK | GREY]),
        ("K1", "159" | "P149") => Some(&[PALE]),
        ("K1", "122") => Some(&[ESPRESSO | GREY, PALE]),
        ("K1", "121") => Some(&[ESPRESSO | GREY, PALE, SNACK | GREY]),
        ("K1", "117") => Some(&[PALE, PALE]),
        // Five of them, two are cupboards (#36867). Dobong #36862.
        ("K1", "115") => Some(&[GREY, more::STORE | GREY, SLIM | GREY, PALE, more::STORE | GREY]),
        ("K1", "114") => Some(&[GREY, SLIM | GREY, more::STORE | GREY]),
        ("K4", "448") => Some(&[GREY, COFFEE]),
        ("K1", "112") => Some(&[GREY, GREY, GREY]),
        ("K1", "110") => Some(&[GREY, PALE, ORANGE]),
        // Cups by day too (37800, 37790, 37772).
        ("K1", "P145") => Some(&[lamps::CUPS | GREY, PALE]),
        ("K1", "P146") => Some(&[more::STORE | GREY, TOUCH | GREY, more::STORE | GREY, lamps::CUPS | GREY]),
        ("K1", "P148") => Some(&[lamps::CUPS | GREY, PALE, more::STORE | GREY]),
        ("K1", "P151") | ("K4", "444") => Some(&[CREAM, GREY]),
        ("K1", "P152") => Some(&[GREY]),
        // Handaeap (#43020).
        ("K4", "449") => Some(&[lamps::CUPS | CREAM, TOUCH | GREY]),
        // Jung-dong (#35846): the first is shut behind a plain sheet. Gunpo (#18857), Bugae (#35826).
        ("K1", "149") => Some(&[more::STORE | GREY, GREY]),
        ("K1", "P150") => Some(&[GREY, lamps::CUPS | CREAM, more::STORE | CREAM]),
        ("K1", "151") => Some(&[GREY, GREY]),
        ("K4", "450") => Some(&[GREY, GREY]),
        ("K4", "451") => Some(&[PALE, BLACK]),
        ("K4", "452") => Some(&[GREY, PALE, BLACK]),
        ("K4", "453") => Some(&[GREY, CREAM]),
        (line, stop) => more::vending(line, stop).or_else(|| more_b::vending(line, stop)),
    }
}
/// Whether the first of the row is a store cupboard with a print over a plain
/// door instead of a machine.
fn cupboard(line: &str, stop: &str) -> bool {
    matches!(
        home(line, stop),
        ("K1", "147" | "148" | "150" | "113" | "112" | "110" | "P151") | ("K4", "444" | "452")
    )
}
/// The booth around a row of machines: frame, header and the band on its ends.
struct Booth {
    frame: u32,
    header: u32,
    band: Option<u32>,
    /// Red, with a rounded back and eaves over the machines.
    round: bool,
}
fn booth(line: &str, stop: &str) -> Option<Booth> {
    const DARK: u32 = 0x4b4e52;
    const AMBER: u32 = 0xe8aa1e;
    const FLAME: u32 = 0xe2701f;
    let dark = |band| Some(Booth { frame: DARK, header: DARK, band: Some(band), round: false });
    match home(line, stop) {
        ("K1", "134" | "P142" | "143" | "144" | "149" | "153" | "158" | "P145") | ("K4", "444" | "449" | "450" | "451" | "453" | "455" | "456") => dark(FLAME),
        ("K1", "P162" | "P165") | ("Kc", "K335") => dark(FLAME),
        ("K1", "145" | "146" | "147" | "151" | "152" | "157" | "122" | "117" | "111" | "101" | "P172") => dark(AMBER),
        ("Kd", "K265") | ("Kf", "P124" | "P127" | "P130" | "P132") => dark(AMBER),
        // White in front, orange at the ends (#38194).
        ("K1", "139 far") => Some(Booth { frame: 0xe4e4e0, header: 0xe4e4e0, band: Some(0xd9642a), round: false }),
        // The bands of these two were not seen.
        ("Kd", "K264") | ("K1", "P143") => Some(Booth { frame: DARK, header: DARK, band: None, round: false }),
        ("Kf", "P128" | "P134" | "P137" | "P139" | "P140") | ("K1", "P176") => {
            Some(Booth { frame: 0xb3232b, header: 0xb3232b, band: None, round: true })
        }
        ("K1", "121") => Some(Booth { frame: 0xe4e4e1, header: 0x6b2338, band: None, round: false }),
        ("K1", "110") => Some(Booth { frame: 0xa9adb0, header: 0x55595d, band: None, round: false }),
        _ => None,
    }
}
/// Gaebong (#35892), Sosa (#31189), Nokcheon (#37158) and Jungang (#43014): an
/// open front, a plain cupboard door past the last machine and on both ends a
/// band between white lines with a dark plate. Sizes are estimates against
/// the machines. `from` and `to` are the ends of the row of machines, the
/// cupboard is past `to`.
fn draw_booth(b: &Batch, [from, to]: [f64; 2], x: f64, floor: f64, s: f64, booth: &Booth) {
    const STORE: f64 = 0.9;
    const DEEP: f64 = 0.92;
    const HIGH: f64 = 2.14;
    if booth.round {
        return round_booth(b, [js::min(from, to) - 0.1, js::max(from, to) + 0.1], x, floor, s, booth.frame);
    }
    let t = js::sign(to - from);
    let (first, last) = (from - t * 0.13, to + t * (STORE + 0.13));
    let [p, q] = [js::min(first, last), js::max(first, last)];
    let (mid, long) = ((p + q) / 2., q - p);
    b.box_(Mat::PAINT, mid, x - s * (DEEP / 2. - 0.02), floor + HIGH / 2., 0.04, HIGH, long, booth.frame);
    b.box_(Mat::PAINT, mid, x, floor + HIGH - 0.12, DEEP, 0.24, long, booth.header);
    let store = to + t * (0.02 + STORE / 2.);
    b.box_(Mat::PAINT, store, x, floor + 0.96, DEEP - 0.08, 1.88, STORE, booth.frame);
    let front = x + s * (DEEP / 2. - 0.034);
    b.box_(Mat::RUBBER, store - t * 0.05, front, floor + 0.96, 0.006, 1.8, 0.012, 0x24272a);
    b.box_(Mat::RUBBER, store - t * 0.13, front, floor + 1., 0.02, 0.06, 0.06, 0x24272a);
    if let Some(band) = booth.band {
        b.box_(Mat::PAINT, store + t * (STORE / 2. - 0.13), front, floor + 0.96, 0.008, 1.84, 0.2, band);
    }
    for (end, way) in [(p, -1.), (q, 1.)] {
        b.box_(Mat::PAINT, end - way * 0.05, x, floor + (HIGH - 0.24) / 2., DEEP, HIGH - 0.24, 0.1, booth.frame);
        let Some(band) = booth.band else { continue };
        b.box_(Mat::PAINT, end + way * 0.002, x, floor + HIGH / 2., 0.5, HIGH - 0.06, 0.006, 0xe9e9e4);
        b.box_(Mat::PAINT, end + way * 0.005, x, floor + HIGH / 2., 0.42, HIGH - 0.06, 0.006, band);
        b.box_(Mat::PAINT, end + way * 0.008, x, floor + 1.42, 0.42, 0.44, 0.006, 0x55585c);
    }
}
/// Shops on the platforms, without their lettering: Ichon by the railing
/// (#25126), Hoegi (#32665), Sindorim (#35265), Gasan Digital Complex (#3166),
/// Juan (#34602), Suwon (#28656) and Cheonan (#27942), both seen from afar. Which bay they take is an estimate.
pub(crate) fn shop(stop: &str) -> Option<Shop> {
    let (fascia, frame, panel) = match stop {
        _ if bare() => return None,
        "K111" => (0xc8421e, 0x8f4a35, 0xc9c6c0),
        "K118" => (0x5d666b, 0x626b70, 0xb9cfc8),
        "140" => (0x4b4853, 0x4b4853, 0x77747f),
        "P142" => (0x6a7074, 0x72787c, 0xdfe2df),
        "156" => (0x4a4744, 0x7b7f86, 0xb9bcc0),
        "P155" => (0xe3e8ec, 0x9aa0a4, 0xdfe2df),
        "P169" => (0x7c2b2a, 0x8d9296, 0xdfe2df),
        _ => return None,
    };
    Some(Shop { fascia, frame, panel, open: true })
}
/// The shop of a station file with a row of its own. False without one.
pub(crate) fn shop_at(b: &Batch, stop: &str, d: f64, x: f64, floor: f64) -> bool {
    let Some(shop) = shop(stop) else { return false };
    placed("shop", d, x);
    platform_shop(b, d, x, floor, &shop);
    true
}
/// Gangchon (#37611), Onyangoncheon (#37334) and Gapyeong (#53945): the back
/// bends over into the roof, the eaves reach out over the machines and the ends
/// have a print, here a plain darker panel. Sizes are estimates.
fn round_booth(b: &Batch, [p, q]: [f64; 2], x: f64, floor: f64, s: f64, red: u32) {
    const TOP: f64 = 2.42;
    const BACK: f64 = 0.46;
    const BEND: f64 = 0.4;
    let (mid, long) = ((p + q) / 2., q - p);
    let at = |out: f64, y: f64| (x + s * out, floor + y);
    let slab = |b: &Batch, d: f64, l: f64, out: f64, y: f64, w: f64, h: f64, color: u32| {
        let (u, v) = at(out, y);
        b.box_(Mat::PAINT, d, u, v, w, h, l, color);
    };
    slab(b, mid, long, -BACK + 0.02, (TOP - BEND) / 2., 0.04, TOP - BEND, red);
    // The bend, in steps that follow a quarter of a circle.
    let steps = 6;
    let arc = |i: i32| {
        let t = f64::from(i) / f64::from(steps) * js::PI / 2.;
        (-BACK + BEND * (1. - js::cos(t)), TOP - BEND + BEND * js::sin(t))
    };
    for i in 0..steps {
        let ((u, y), (v, h)) = (arc(i), arc(i + 1));
        slab(b, mid, long, (u + v) / 2. + 0.01, (y + h) / 2. - 0.01, v - u + 0.03, h - y + 0.03, red);
        // The ends are filled up to the bend.
        for end in [p, q] {
            slab(b, end, 0.08, (v + 0.44) / 2., (y + h) / 2., 0.44 - v, h - y, red);
        }
    }
    slab(b, mid, long + 0.08, 0.3, TOP - 0.13, 0.76, 0.26, red);
    for (end, way) in [(p, -1.), (q, 1.)] {
        slab(b, end, 0.08, 0., (TOP - BEND) / 2., 2. * BACK - 0.04, TOP - BEND, red);
        slab(b, end + way * 0.043, 0.006, 0., 0.93, 0.76, 1.7, 0x8c1a22);
    }
}
/// Uiwang (#38211): one machine in a red booth that looks along the platform.
/// Sizes are estimates against the machine.
fn red_booth(f: &Frame<'_>) {
    const RED: u32 = 0x9c1f26;
    for x in [-0.72, 0.72] {
        f.block(x, 1., -0.45, 0.4, 2., 0.9, RED);
    }
    f.block(0., 1., -0.87, 1.1, 2., 0.06, RED);
    f.block(0., 2.12, -0.43, 2.04, 0.26, 1., RED);
    f.block(0., 1.92, -0.3, 1.04, 0.1, 0.5, 0x1c1e20);
    machine_front(f, 0., 0xc6cacc);
}
/// One machine `at` metres to the right for somebody before it.
fn machine_front(f: &Frame<'_>, at: f64, color: u32) {
    f.block(at, 0.93, -0.42, 1.02, 1.84, 0.76, color);
    let cans = |b: &Batch, j: i32| {
        for i in 0..8 {
            let tone = [0xc9c2b4, 0x3a5f96, 0x3f8f4a, 0xb23a2a, 0xe0b250][(i * 2 + j as usize) % 5];
            let p = f.at(at - 0.4 + 0.092 * i as f64, 1.1 + 0.28 * f64::from(j), -0.018);
            b.block(lamps::GOODS, p.x, p.y, p.z, 0.055, 0.15, 0.03, tone, f.yaw);
        }
    };
    // The lit window, as in `vendors` in canopies.rs.
    f.panel(Mat::LIGHT, at - 0.08, 1.36, -0.028, 0.78, 0.86, 0xdfe6e4);
    for j in 0..3 {
        let y = 1. + 0.28 * f64::from(j);
        f.block(at - 0.08, y, -0.02, 0.76, 0.035, 0.02, 0xc9ced0);
        if !lamps::melts() {
            cans(f.batch, j);
        }
    }
    if lamps::melts() {
        lamps::melting(
            f.batch,
            f.at(at, 0.93, 0.),
            |b| (0..3).for_each(|j| cans(b, j)),
            |b| {
                for (j, tone) in (0..3).zip([0xc0bcab, 0xbcb5ae, 0xb9b6a9]) {
                    let p = f.at(at - 0.078, 1.1 + 0.28 * f64::from(j), -0.018);
                    b.block(lamps::GOODS, p.x, p.y, p.z, 0.699, 0.15, 0.03, tone, f.yaw);
                }
            },
        );
    }
    let p = f.at(at - 0.24, 0.62, -0.03);
    f.batch.block(lamps::GOODS, p.x, p.y, p.z, 0.36, 0.36, 0.012, 0x2f8b5c, f.yaw);
    f.block(at + 0.4, 1.1, -0.03, 0.14, 0.4, 0.014, 0x2e3338);
    f.block(at - 0.08, 0.24, -0.03, 0.66, 0.16, 0.014, 0x22262a);
}
/// Rows across an island that look along it: 1 the way its own trains go, -1
/// back towards them. Seobinggo (#39957), Yangsu (#37986), Guksu (#37965) and
/// Dowon (#35753) look back, Ungilsan (#37999) and Yangpyeong (#37942) ahead.
/// Ilsan (#36826) stands across too. Which way it looks is an estimate.
pub(crate) fn ahead(line: &str, stop: &str) -> Option<f64> {
    if bare() {
        return None;
    }
    match home(line, stop) {
        ("Kc", "K112" | "K130" | "K132" | "K326") | ("K1", "159") => Some(-1.),
        ("Kc", "K129" | "K135") => Some(1.),
        _ => None,
    }
}
/// The side a row on an island looks to, from the side away from its own track.
/// Most look at the doors of their own trains: Gaebong (#35892), Baegun
/// (#35808), Gwanak (#37790), Myeonghak (#37772), Noryangjin (#39270), Donong
/// (#37841), Unjeong (#40417), Wollong (#40392), Paju (#40383), Sareung
/// (#37141), Pyeongnae-Hopyeong (#40330), Maseok (#39902) and Gangchon (#37611).
/// Where no photograph tells, that is an estimate. These turn their backs to
/// the doors: Geumcheon-gu Office (#37808), Deokso (#37022), Baengma (#36810)
/// and Munsan (#36942).
pub(crate) fn front(line: &str, stop: &str, away: f64) -> f64 {
    let turned = matches!(home(line, stop), ("K1", "P144") | ("Kc", "K126" | "K324" | "K335"));
    if turned { away } else { -away }
}
/// How far a row reaches along the platform from its middle, with its booth and
/// some room to spare. One that looks along it needs that room in front.
pub(crate) fn row_reach(line: &str, stop: &str) -> f64 {
    let Some(paint) = vending(line, stop) else { return 0. };
    if ahead(line, stop).is_some() || home(line, stop) == ("K1", "P152") {
        return 2.4;
    }
    let past = match booth(line, stop) {
        Some(booth) if !booth.round => 1.03,
        Some(_) => 0.1,
        None => 0.,
    };
    let past = js::max(past, ends::pay_reach(line, stop));
    // One machine alone stands beside the middle.
    let aside = if paint.len() == 1 { 0.62 } else { 0. };
    paint.len() as f64 * 0.62 + aside + past + 0.5
}
/// `vendors_along`, or the same machines side by side across the island.
#[allow(clippy::too_many_arguments)]
pub(crate) fn island_vendors(b: &Batch, stop: &str, d: f64, x: f64, f: f64, s: f64, paint: &[u32], cabinet: bool, along: f64) {
    let Some(way) = ahead(&b.course.line.code, stop) else {
        return vendors_along(b, d, x, f, s, paint, cabinet, along);
    };
    let s = way * along;
    let yaw = b.frame(d).yaw + if s > 0. { js::PI } else { 0. };
    let f = Frame::new(b, b.coord(d + s * 0.42, x, f), yaw);
    for (k, &color) in paint.iter().enumerate() {
        let at = (k as f64 - (paint.len() as f64 - 1.) / 2.) * 1.16;
        #[cfg(test)]
        clear::across([d, x + at]);
        let store = cabinet && k == 0 || color >> 24 != 0;
        let color = color & 0xffffff;
        if !store {
            machine_front(&f, at, color);
            continue;
        }
        f.block(at, 0.93, -0.42, 1.1, 1.84, 0.76, color);
        f.block(at, 1.42, -0.034, 0.92, 0.5, 0.012, 0x8fa9b5);
        f.block(at - 0.45, 0.93, -0.03, 0.05, 0.22, 0.014, 0x2e3338);
    }
}
/// Which way the bays of a platform are counted: 1 along the train, -1 against
/// it. An island keeps its things where they are when it is seen from a train
/// of the other direction. Each of two islands is counted along its own trains:
/// at Yangsu (#37986, #37987), Maseok (#39902) and Gangchon (#6014, #37611) the
/// machines are ahead of the stairs or before the waiting room that way. One
/// between the tracks is counted from the start of the line, an estimate.
/// `alone` if the station has no other platform.
/// A platform with a wall is counted the same way where each direction has a
/// model of its own. Elsewhere both see the one drawn for the first course.
pub(crate) fn along(c: &Course, st: &Platform, [left, right]: [f64; 2], fence: f64, alone: bool) -> f64 {
    let one = alone && matches!(&*st.stop.code, "K117" | "K138" | "K209");
    if bare() || fence != 0. && !one && c.line.shared {
        return 1.;
    }
    #[cfg(test)]
    if fence == 0. || one {
        clear::island([left, right]);
    }
    let middle = gap_at(c, st.d) / 2.;
    let way = if one || left < middle && right > middle {
        c.dir
    } else if (left + right) / 2. < middle {
        1.
    } else {
        -1.
    };
    if borrowed(c, st) { -way } else { way }
}
/// Digital Media City and Korea Aerospace University: the trains for Seoul
/// Station share an island with those the other way on the Gyeongui-Jungang
/// line, whose count it keeps.
fn borrowed(c: &Course, st: &Platform) -> bool {
    !bare() && c.line.code == "KcS" && matches!(&*st.stop.code, "K316" | "K318")
}
/// Which way the metres of the tables run along the course. A row is counted along
/// the first course of the line it is listed under. The trains to Imjingang leave
/// Munsan the other way than those to Seoul, whose row they share.
pub(crate) fn counted(c: &Course, stop: &str) -> f64 {
    if !bare() && c.line.code == "KcN" && stop == "K335" { -c.dir } else { c.dir }
}
/// The side of an island away from the track of its own trains, or from the
/// first one if it lies between the two. The seats look there. `along` is that
/// of the function above.
pub(crate) fn away(c: &Course, st: &Platform, [left, right]: [f64; 2], along: f64) -> f64 {
    let flip = if borrowed(c, st) { -1. } else { 1. };
    let near = if along * flip > 0. { left } else { gap_at(c, st.d) - right };
    let side = if near > 0. { 1. } else { -1. };
    if along > 0. { side } else { -side }
}
/// `vendors` in the order of `along`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn vendors_along(b: &Batch, d: f64, x: f64, f: f64, s: f64, paint: &[u32], cabinet: bool, along: f64) {
    if along > 0. {
        return vendors(b, d, x, f, s, paint, cabinet);
    }
    let mut row = paint.to_vec();
    if cabinet {
        row[0] |= 1 << 24;
    }
    row.reverse();
    // One machine alone stands beside the middle.
    let d = if row.len() == 1 { d + 1.24 } else { d };
    vendors(b, d, x, f, s, &row, false);
}
/// The machines of a station file with a row of its own, `s` the side they
/// face. False if the station has none.
pub(crate) fn machine_row_along(b: &Batch, stop: &str, d: f64, x: f64, s: f64, floor: f64, along: f64) -> bool {
    let Some(paint) = vending(&b.course.line.code, stop) else { return false };
    let line = &b.course.line.code;
    placed("vending", d, x);
    #[cfg(test)]
    clear::look(d, x, if ahead(line, stop).is_some() || home(line, stop) == ("K1", "P152") { [along, 0.] } else { [0., s] });
    if home(line, stop) == ("K1", "P152") {
        let yaw = b.frame(d).yaw + if b.course.dir > 0. { js::PI } else { 0. };
        red_booth(&Frame::new(b, b.coord(d + b.course.dir * 0.45, x, floor), yaw));
        return true;
    }
    island_vendors(b, stop, d, x, floor, s, paint, cupboard(line, stop), along);
    if let Some(booth) = booth(line, stop) {
        // One machine alone stands beside the middle of its row (canopies.rs).
        let (half, mid) = (paint.len() as f64 * 0.62, if paint.len() == 1 { d - along * 0.62 } else { d });
        draw_booth(b, [mid - along * half, mid + along * half], x, floor, s, &booth);
    }
    ends::pay_unit(b, stop, d, x, s, floor, paint.len(), along);
    by_walls::beside(b, stop, d, x, s, floor, paint.len(), along);
    true
}

#[cfg(test)]
thread_local! {
    /// What was placed: its name, metres along and across the line.
    pub(crate) static PLACED: std::cell::RefCell<Vec<(&'static str, f64, f64)>> = const { std::cell::RefCell::new(vec![]) };
}
pub(crate) fn placed(_name: &'static str, _d: f64, _x: f64) {
    #[cfg(test)]
    PLACED.with_borrow_mut(|p| p.push((_name, _d, _x)));
}

pub(crate) struct Column {
    pub d: f64,
    pub x: f64,
    /// Radius, or half the width of a square one.
    pub r: f64,
    pub floor: f64,
}
/// The columns of one platform that are clear of the stairs. When the last of
/// them is known and this goes out of scope, each thing of the table goes to
/// the column nearest to its distance. The sides of a column have the name
/// boards, so all this is on the faces that look along the platform.
pub(crate) struct Columns<'a> {
    b: &'a Batch,
    stop: &'a str,
    access: f64,
    list: Vec<Column>,
    /// The outer edge of a side platform and the side it is on.
    pub back: Option<[f64; 2]>,
}
impl<'a> Columns<'a> {
    pub fn new(b: &'a Batch, stop: &'a str, access: f64) -> Self {
        Self { b, stop, access, list: vec![], back: None }
    }
    pub fn add(&mut self, column: Column) {
        self.list.push(column);
    }
    /// Metres along and across the line of each.
    pub fn places(&self) -> impl Iterator<Item = [f64; 2]> + '_ {
        self.list.iter().map(|at| [at.d, at.x])
    }
    /// The way the tables count.
    fn way(&self) -> f64 {
        counted(&self.b.course, self.stop)
    }
    /// Metres along the line of those with a button that stops the trains.
    pub fn buttons(&self) -> Vec<f64> {
        let Some(fit) = fit(&self.b.course.line.code, self.stop) else { return vec![] };
        self.pick(fit.stops, &self.pick(fit.hydrants, &[])).into_iter().map(|i| self.list[i].d).collect()
    }
    /// Metres along the line of those with something that stands on the floor or that
    /// somebody has to step up to.
    pub fn laden(&self) -> Vec<f64> {
        let line = &self.b.course.line.code;
        let mut all = if ends::louvred(line, self.stop) { self.pick(&ends::LOUVRE, &[]) } else { vec![] };
        if let Some(fit) = fit(line, self.stop) {
            let hydrants = self.pick(fit.hydrants, &[]);
            let taken = [self.pick(fit.stops, &hydrants), hydrants].concat();
            all.extend(self.pick(fit.phones, &[]));
            all.extend(self.pick(fit.bottles, &[]));
            all.extend(self.pick(fit.baskets, &taken));
            all.extend(taken);
        }
        all.into_iter().map(|i| self.list[i].d).collect()
    }
    /// The nearest columns to the places, none twice and none of `taken`.
    fn pick(&self, places: &[f64], taken: &[usize]) -> Vec<usize> {
        let dir = self.way();
        let mut found: Vec<usize> = vec![];
        for p in places {
            // Trains of both directions agree on ties and on the row.
            let key = |c: &Column| {
                let u = (c.d - self.access) * dir;
                let off = js::abs(u - p);
                (js::round(off * 100.), -js::round(u * 100.), js::round(c.x * dir * 100.))
            };
            let free = (0..self.list.len()).filter(|i| !found.contains(i) && !taken.contains(i));
            found.extend(free.min_by(|&i, &j| key(&self.list[i]).partial_cmp(&key(&self.list[j])).expect("finite")));
        }
        found
    }
}
/// `Columns::laden` of the posts of one platform, as `Batch::shafts` has them.
fn laden(b: &Batch, stop: &str, access: f64, posts: &[[f64; 4]]) -> Vec<f64> {
    // Nothing is put at them when this goes out of scope.
    let mut columns = std::mem::ManuallyDrop::new(Columns::new(b, stop, access));
    columns.list = posts.iter().map(|&[d, x, r, floor]| Column { d, x, r, floor }).collect();
    let found = columns.laden();
    columns.list = vec![];
    found
}
/// For the roofs that bring columns of their own: puts the things at those that
/// were noted while the station was drawn, platform by platform.
pub(crate) fn at_uprights(b: &Batch, stop: &str, access: f64, platforms: &[[f64; 2]]) {
    let mut noted = b.uprights.take();
    for [left, right] in platforms.iter().copied().chain([[f64::NEG_INFINITY, f64::INFINITY]]) {
        let mut columns = Columns::new(b, stop, access);
        for [d, x, r, floor] in noted.extract_if(.., |u| u[1] > left && u[1] < right) {
            columns.add(Column { d, x, r, floor });
        }
    }
    overhead::hang(b, stop, platforms);
}
impl Drop for Columns<'_> {
    fn drop(&mut self) {
        self.b.shafts.borrow_mut().extend(self.list.iter().map(|at| [at.d, at.x, at.r, at.floor]));
        ends::louvres(self);
        speakers::speakers(self);
        let (b, stop) = (self.b, self.stop);
        let c = &b.course;
        let Some(fit) = fit(&c.line.code, stop) else { return };
        let ahead = self.way();
        // A frame on the face towards the end of the first course, or its opposite.
        let face = |at: &Column, way: f64| {
            let s = way * ahead;
            #[cfg(test)]
            clear::look(at.d, at.x, [s, 0.]);
            let yaw = b.frame(at.d).yaw + if s > 0. { js::PI } else { 0. };
            (b.coord(at.d + s * at.r, at.x, at.floor), yaw)
        };
        let hydrants = self.pick(fit.hydrants, &[]);
        for i in self.pick(fit.phones, &[]) {
            let at = &self.list[i];
            placed("phone", at.d, at.x);
            let (p, yaw) = face(at, 1.);
            // The columns of Mangwolsa, Cheonmasan and Cheongsan are at the outer wall,
            // so the plate is on the side of the platform.
            let side = if matches!(stop, "112" | "P129" | "100-1") {
                js::sign(at.x - gap_at(c, at.d) / 2.) * ahead * c.layout_sign(at.d)
            } else {
                1.
            };
            let one = [side];
            let sides = if fit.double { &[-1., 1.][..] } else { &one[..] };
            add_detail(b, p, "Platform telephone", |b, _| telephone(&Frame::new(b, p, yaw), at.r, sides, stop));
        }
        let buttons = self.pick(fit.stops, &hydrants);
        for &i in &buttons {
            let at = &self.list[i];
            placed("stop", at.d, at.x);
            let (p, yaw) = face(at, -1.);
            // At Jiksan (#18860) both sides towards the tracks have a case.
            let aside = !WEB_LOOK && stop == "P167";
            add_detail(b, p, "Platform stop button", |b, _| {
                let f = Frame::new(b, p, yaw);
                if !aside {
                    stop_case(&f);
                }
                stop_plate(&f, at.r);
            });
            for o in if aside { &[-1., 1.][..] } else { &[] } {
                let p = b.coord(at.d, at.x + o * at.r, at.floor);
                let yaw = b.frame(at.d).yaw + o * js::PI / 2. * b.layout_sign(at.d);
                add_detail(b, p, "Platform stop button", |b, _| stop_case(&Frame::new(b, p, yaw)));
            }
        }
        for &i in &hydrants {
            let at = &self.list[i];
            placed("hydrant", at.d, at.x);
            let (p, yaw) = face(at, -1.);
            add_detail(b, p, "Platform hydrant", |b, _| hydrant(&Frame::new(b, p, yaw)));
        }
        for i in self.pick(fit.bottles, &[]) {
            let at = &self.list[i];
            // Wolgye (#34858): on the floor before the wall, not at a column. The
            // masts of the overhead line stand in the wall, elsewhere for each
            // direction, so it is clear of their feet and flanges.
            if let Some([wall, s]) = self.back.filter(|_| stop == "118") {
                let x = wall - s * 0.66;
                placed("bottle", at.d, x);
                let p = b.coord(at.d, x, at.floor);
                let yaw = b.frame(at.d).yaw - s * js::PI / 2. * b.layout_sign(at.d);
                add_detail(b, p, "Platform extinguisher", |b, lod| {
                    kit::model(b, p, yaw, 0, lod, Kind::Extinguisher);
                });
                continue;
            }
            placed("bottle", at.d, at.x);
            // Beside the hydrant if there is one. At Anyang it hangs on the column.
            let beside = hydrants.contains(&i);
            let (p, yaw) = face(at, if beside || behind(stop) { -1. } else { 1. });
            let hung = if stop == "P147" { 0.4 } else { 0. };
            add_detail(b, p, "Platform extinguisher", |b, lod| {
                let f = Frame::new(b, p, yaw);
                // At Dobongsan (#783) it stands beside the downpipe.
                let x = if beside {
                    0.56
                } else if behind(stop) {
                    0.2
                } else {
                    0.
                };
                let out = js::max(0., foot(stop) - at.r);
                kit::model(b, f.at(x, hung, 0.15 + out), yaw, 0, lod, Kind::Extinguisher);
                if !beside && !behind(stop) {
                    // The plinth of Hanyang Univ. at Ansan is as high as the plate.
                    let z = if matches!(stop, "449" | "K251") { 0.037 } else { 0.008 };
                    f.block(x, 1.05, z, 0.2, 0.28, 0.01, 0xc0272d);
                }
            });
        }
        for (n, i) in self.pick(fit.baskets, &[hydrants, buttons].concat()).into_iter().enumerate() {
            let at = &self.list[i];
            placed("basket", at.d, at.x);
            let (p, _) = face(at, -1.);
            let d = at.d - ahead * (js::max(js::max(at.r, foot(stop)), piped(stop)) + 0.3);
            add_detail(b, p, "Platform basket", |b, _| uneven::basket(b, stop, n as f64, [d, at.x], at.floor, -ahead, false));
        }
    }
}
/// Baskets that stand against the outer wall or fence instead of a column:
/// Hannam (#39948), Eungbong (#19673), Cheongnyangni (#35378), Yangwon (#37850)
/// and Jungang on both of its lines (#42925).
pub(super) fn walled(line: &str, stop: &str) -> bool {
    let here = matches!((line, stop), ("Kc", "K113" | "K115" | "K117" | "K122") | ("Kf" | "KfG", "K117") | ("K4", "450") | ("Kd", "K252"));
    !bare() && (here || more_b::walled(line, stop))
}
/// `wall` is the inner face of the wall and `s` the side it is on.
pub(crate) fn wall_basket(b: &Batch, stop: &str, d: f64, wall: f64, s: f64, floor: f64) {
    if !walled(&b.course.line.code, stop) {
        return;
    }
    let x = wall - s * 0.42;
    placed("basket", d, x);
    add_detail(b, b.coord(d, x, floor), "Platform basket", |b, _| uneven::basket(b, stop, 0., [d, x], floor, 0., false));
}
/// A pale case at the height of a hand and, above people, red plates that
/// stand out from the column on `sides`.
fn telephone(f: &Frame<'_>, r: f64, sides: &[f64], stop: &str) {
    // Singil (#24458), Deokso (#18586), Seokgye (#41826) and others: an
    // intercom with a green button. The one of Uijeongbu (#30998) is red.
    let case = match stop {
        "138" | "K126" | "144" | "158" | "161" | "120" | "444" | "K261" | "K323" | "K328" => Some(0xe0691f),
        "110" | "K250" | "K260" | "K315" | "K325" | "K335" => Some(0xb8302c),
        _ => None,
    };
    if stop == "P138" {
        ends::emergency_post(f);
    } else if matches!(stop, "P123" | "P134" | "P129" | "100") {
        // Galmae (#38415), Gapyeong (#511): three red cells on a steel stand
        // against the column. Those of Cheonmasan and Soyosan stand on their own.
        f.block(0., 1.02, 0.1, 0.44, 2.04, 0.18, 0xa3a8aa);
        f.block(0., 1.24, 0.196, 0.34, 1.3, 0.014, 0xc2272d);
        for y in [0.82, 1.03, 1.45] {
            f.block(0., y, 0.205, 0.34, 0.012, 0.006, 0xe9e6e0);
        }
        f.block(-0.05, 1.24, 0.206, 0.13, 0.15, 0.008, 0xf1f0ea);
        for y in [1.68, 0.93] {
            f.block(0.08, y, 0.207, 0.07, 0.07, 0.01, 0x2f9a55);
            f.block(-0.07, y, 0.206, 0.1, 0.05, 0.006, 0x2a2d30);
        }
        lamps::buttons(f);
    } else if let Some(case) = case {
        f.block(0., 1.2, 0.05, 0.3, 0.5, 0.1, case);
        f.block(0., 1.39, 0.102, 0.26, 0.07, 0.006, 0xf1f0ea);
        f.block(0., 1.24, 0.102, 0.16, 0.12, 0.006, 0x34383a);
        f.block(0., 1.07, 0.108, 0.07, 0.07, 0.018, 0x2f9a55);
        lamps::help(f, stop);
    } else {
        f.block(0., 1.42, 0.08, 0.26, 0.42, 0.16, 0xd9dcdb);
        f.block(0.05, 1.44, 0.165, 0.08, 0.24, 0.03, 0x2a2d30);
    }
    // No plate was seen at Seokgye, Gajwa, Munsan and Galmae.
    if matches!(stop, "120" | "K315" | "K335" | "P123") {
        return;
    }
    f.block(0., 1.74, 0.012, 0.24, 0.12, 0.012, 0xb52534);
    let plate = mat("phone-plate");
    let back = Frame::new(f.batch, f.at(0., 0., -2. * r), f.yaw + js::PI);
    // Outside the two tubes of Maseok.
    let half = if stop == "P130" { 0.48 } else { r };
    // In the middle of the column, or before the struts of a roof that rise from there.
    let z = -r + if matches!(stop, "110" | "116" | "P146" | "P152" | "P163") { 0.1 } else { 0. };
    for s in sides {
        let x = s * (half + 0.24);
        f.block(s * (half + 0.03), 2.52, z, 0.08, 0.05, 0.03, 0x8d9295);
        f.block(x, 2.52, z, 0.36, 0.36, 0.03, 0xb52534);
        f.panel(plate, x, 2.52, z + 0.019, 0.35, 0.35, 0xffffff);
        back.panel(plate, -x, 2.52, -2. * r - z + 0.019, 0.35, 0.35, 0xffffff);
    }
}
const ORANGE: u32 = 0xdf5a22;
/// The button that stops the trains, Gunpo (#28758) and Bugae (#29183): a case
/// and a white strip down the column. Sizes are estimates, the strip has no
/// letters.
fn stop_case(f: &Frame<'_>) {
    f.block(0., 1.62, 0.07, 0.24, 0.3, 0.14, ORANGE);
    f.block(0., 1.66, 0.143, 0.14, 0.14, 0.008, 0xf0efe9);
    f.block(0., 1.66, 0.152, 0.06, 0.06, 0.012, 0xb3201f);
    f.block(0., 1.2, 0.006, 0.14, 0.48, 0.01, 0xf1f1ee);
    f.block(0., 1.2, 0.012, 0.05, 0.4, 0.004, 0xb52534);
}
/// The orange plate with an arrow that stands out from the column above it.
fn stop_plate(f: &Frame<'_>, r: f64) {
    let x = -(r + 0.29);
    f.block(-(r + 0.03), 2.2, -r, 0.1, 0.05, 0.03, 0x8d9295);
    f.block(x, 2.2, -r, 0.46, 0.34, 0.03, ORANGE);
    // Both faces carry a dotted button on the outside and an arrow down.
    for s in [-1., 1.] {
        let z = -r + s * 0.018;
        f.block(x - 0.11, 2.2, z, 0.17, 0.26, 0.006, 0xf3efe6);
        f.block(x - 0.11, 2.26, z + s * 0.004, 0.08, 0.08, 0.004, 0xb3201f);
        f.block(x - 0.11, 2.14, z + s * 0.004, 0.08, 0.08, 0.004, 0xb3201f);
        f.block(x + 0.1, 2.2, z, 0.16, 0.2, 0.006, 0xf3efe6);
        f.block(x + 0.1, 2.225, z + s * 0.004, 0.045, 0.1, 0.004, 0xb3201f);
        f.block(x + 0.1, 2.16, z + s * 0.004, 0.1, 0.04, 0.004, 0xb3201f);
    }
}
/// Stainless case, 0.74 × 1.62 m as on the walls (wall_safety.rs), 0.25 m
/// deep, est.
fn hydrant(f: &Frame<'_>) {
    let p = f.at(0., 0.98, 0.125);
    f.batch.block(Mat::STEEL, p.x, p.y, p.z, 0.74, 1.62, 0.25, 0xa3a6a5, f.yaw);
    f.block(0., 0.085, 0.12, 0.70, 0.17, 0.22, 0x6d7171);
    for y in [1.785, 1.2, 0.178] {
        f.block(0., y, 0.25, 0.70, 0.008, 0.004, 0x4c4f4f);
    }
    for x in [-0.35, 0.35] {
        f.block(x, 0.98, 0.25, 0.008, 1.6, 0.004, 0x4c4f4f);
    }
    f.block(-0.06, 1.46, 0.262, 0.13, 0.13, 0.024, 0xb3201f);
    f.block(0.14, 1.5, 0.262, 0.07, 0.05, 0.024, 0xc9322c);
    f.block(0., 1.68, 0.251, 0.24, 0.05, 0.004, 0xe9e6e0);
    // The plates are painted for the app only.
    if !WEB_LOOK {
        f.panel(mat("hydrant-name"), 0., 0.72, 0.254, 0.14, 0.455, 0xffffff);
        // The lamp beside the bell is always lit (#42929, #33750, #19368).
        f.panel(Mat::LIGHT, 0.14, 1.5, 0.2745, 0.055, 0.035, lamps::ALARM);
    }
}

/// From the edge to the pole of a camera, the height of the lens over the
/// platform and the distance between two of them, est.
const INSET: f64 = 0.9;
const LENS: f64 = 2.95;
const APART: f64 = 25.;
pub(crate) struct Edges {
    pub from: f64,
    pub to: f64,
    pub left: f64,
    pub right: f64,
    /// The side with a wall or a fence instead of a track, or 0.
    pub fence: f64,
    pub access: f64,
    pub floor: f64,
}
/// Cameras on bent poles above both edges, looking away from the stairs.
/// `soffit` is about the underside of the roof; what they hang from is looked up when the
/// station is drawn (`overhead::hang`). Called once for each platform.
pub(crate) fn cameras(b: &Batch, stop: &str, e: &Edges, soffit: impl Fn(f64) -> f64) {
    let c = &b.course;
    if !fit(&c.line.code, stop).is_some_and(|f| f.cameras) {
        return;
    }
    for (k, edge) in [(-1., e.left), (1., e.right)] {
        if e.fence == k {
            continue;
        }
        let x = edge - k * INSET;
        let top = soffit(x);
        // Without a roof nothing would carry them.
        if top < e.floor + LENS + 0.3 {
            continue;
        }
        for n in -4..4 {
            let u = (f64::from(n) + 0.5) * APART;
            let d = e.access + c.dir * u;
            if d > e.from + 2. && d < e.to - 2. {
                b.hung.borrow_mut().push([d, x, -k, c.dir * js::sign(u), e.floor, top]);
            }
        }
    }
}
/// The pole comes down from the roof, bends towards the track and carries a box camera, as at
/// Darwol (#216), Bucheon (#275), Wangsimni (#20180), Goksan (#393), Singil Oncheon (#6693),
/// Jeongwang (#18775) and Oido (#25800). `inward` is the way from the edge onto the platform.
/// Sizes are estimates. With an `arm` it comes from a column so far to the right, or to the
/// left if less than 0, level with the top of the pole, and bends along the platform.
fn camera(b: &Batch, [d, x]: [f64; 2], y: f64, top: f64, [way, inward]: [f64; 2], arm: Option<f64>) {
    overhead::held(b, if arm.is_some() { "arm camera" } else { "camera" }, d, x, b.coord(d, x, y));
    add_detail(b, b.coord(d, x, y), "Platform camera", |b, _| {
        let at = |s: f64, y: f64| b.coord(d + way * s, x, y);
        let pole = |a: Vector3, z: Vector3| b.rod(Mat::PAINT, a, z, 0.024, 0xd9dad6, 0.);
        let bend = |s: f64, y: f64| if arm.is_some() { at(-s, y) } else { b.coord(d, x + inward * s, y) };
        pole(bend(0.32, top), bend(0.32, y - 0.08));
        if let Some(arm) = arm {
            pole(at(-0.32, top), b.coord(d - way * 0.32, x + arm, top));
        }
        pole(bend(0.32, y - 0.08), bend(0.24, y - 0.15));
        pole(bend(0.24, y - 0.15), at(0., y - 0.15));
        pole(at(0., y - 0.15), at(0., y));
        b.rod(Mat::PAINT, at(-0.17, y + 0.09), at(0.17, y + 0.03), 0.055, 0xdededa, 0.);
        b.rod(Mat::PAINT, at(-0.19, y + 0.14), at(0.21, y + 0.07), 0.03, 0xe8e8e4, 0.);
        b.rod(Mat::RUBBER, at(0.17, y + 0.03), at(0.18, y + 0.028), 0.042, 0x17191c, 0.);
    });
}

/// Whether the railing at the ends of a platform has a door and a white plate.
fn gate(stop: &str) -> Option<(bool, bool)> {
    match stop {
        _ if bare() => None,
        "K114" | "K119" | "120" => Some((true, true)),
        "K126" => Some((true, false)),
        "K124" | "K259" | "K316" | "P136" | "114" => Some((false, true)),
        "K412" | "K413" | "K417" | "P129" | "P131" | "P134" => Some((false, false)),
        _ => None,
    }
}
/// The side of the short panel of that railing, 1 for the right of the line.
/// `middle` lies between the two tracks. Oksu (#655), Jungnang (#30435) and
/// Deokso (#31438) have it away from there, Donong (#4521), Digital
/// Media City (#46795), Baegyang-ri (#20482) and Darwol (#216) towards it. On an
/// island between the tracks it is on the right for somebody who faces the
/// end, as at Seokgye (#26464). Dobong (#29510) shows no side and is taken to
/// be like Oksu, and so are the ends that no photograph shows.
fn gate_side(stop: &str, middle: f64, [left, right]: [f64; 2], way: f64) -> f64 {
    if left < middle && right > middle {
        return way;
    }
    let out = js::sign((left + right) / 2. - middle);
    if matches!(stop, "K124" | "K259" | "K316" | "P136") { -out } else { out }
}
/// A railing right across the end of a platform instead of the plain bars:
/// rounded frames of steel tube with upright bars, a door and a white plate.
/// Seen at Oksu (#655, #47553), Jungnang (#30435) and Deokso (#31438), whose
/// door has no plate, and at Seokgye (#26464). At Gapyeong (#511) there is
/// neither a door nor a plate in sight, nor at Cheonmasan (#52804),
/// Daeseong-ri (#26911), Samdong (#60793), Gyeonggi Gwangju (#60802) and Icheon
/// (#60888). At Digital Media City (#46795), Baegyang-ri (#20482), Darwol (#216),
/// Donong (#4521) and Dobong (#29510) only the plate is certain. Heights and
/// widths are estimates. `way` points from the platform to its end along d.
pub(crate) fn end_gate(b: &Batch, stop: &str, d: f64, way: f64, [left, right]: [f64; 2], floor: f64) -> bool {
    if !bare() && stop == "K130" {
        low_wall(b, d, way, [left, right], floor);
        return true;
    }
    let Some((door, plate)) = gate(stop) else { return false };
    let [flat, steel] = sky(b);
    let side = gate_side(stop, gap_at(&b.course, d) / 2., [left, right], way);
    // The island of Digital Media City lies between the pairs of two services.
    // Its plate is on the side of the pair for Yongsan, whichever draws it.
    let side = if stop == "K316" && b.course.line.code == "KcS" { -side } else { side };
    let w = right - left - 0.1;
    // Metres from the end of the long panel.
    let at = |u: f64| if side > 0. { left + 0.05 + u } else { right - 0.05 - u };
    let span = |u: f64, v: f64| [js::min(at(u), at(v)), js::max(at(u), at(v))];
    let doorway = if door { 0.8 } else { 0. };
    let wide = (w - doorway) * 0.6;
    let short = span(wide + doorway, w);
    let mut spans = vec![span(0., wide), short];
    if door {
        spans.push(span(wide, wide + doorway));
    }
    // The door, or else the middle of the short panel.
    placed("gate", d, if door { at(wide + doorway / 2.) } else { (short[0] + short[1]) / 2. });
    #[cfg(test)]
    clear::end([left, right]);
    for [p, q] in &spans {
        let [p, q] = [p + 0.03, q - 0.03];
        for y in [1.15, 1.03, 0.12] {
            // Flat towards the train. Smooth steel would throw the headlamps back.
            b.box_(flat, d, (p + q) / 2., floor + y, q - p, 0.05, 0.05, 0xb4b9bb);
        }
        for x in [p, q] {
            b.pole(steel, d, x, floor + 0.575, 0.025, 1.15, 0xb4b9bb);
        }
        let n = js::ceil((q - p) / 0.14);
        for i in js::upto(1., n, 1.) {
            b.pole(steel, d, p + (q - p) * i / n, floor + 0.575, 0.011, 0.91, 0xb4b9bb);
        }
    }
    if door {
        let x = at(wide + doorway - 0.1);
        b.box_(flat, d - way * 0.04, x, floor + 0.9, 0.12, 0.16, 0.05, 0x7d8386);
        for y in [0.3, 0.9] {
            b.pole(steel, d, at(wide), floor + y, 0.034, 0.12, 0x8a8f92);
        }
    }
    if plate {
        let [p, q] = short;
        let long = js::min(0.9, q - p - 0.2);
        // At Oksu (#655) beside the door. A column hides the middle.
        let x = if stop == "K114" { at(wide + doorway + 0.1 + long / 2.) } else { (p + q) / 2. };
        no_entry(b, d - way * 0.04, way, x, floor + 0.68, long);
        if stop == "K119" {
            ends::yellow_plate(b, d - way * 0.04, way, (p + q) / 2., floor + 0.68, js::min(0.9, q - p - 0.2), q - p);
        }
    }
    true
}
/// The white plate, `wide` across, read from the platform.
fn no_entry(b: &Batch, d: f64, way: f64, x: f64, y: f64, wide: f64) {
    let high = wide * 0.7 / 0.9;
    b.box_(Mat::PAINT, d, x, y, wide, high, 0.012, 0xf1f1ee);
    if !WEB_LOOK {
        let yaw = if way > 0. { 0. } else { js::PI };
        b.face(mat("no-entry"), d - way * 0.009, x, y, wide, high, yaw, 0xffffff, 0.);
    }
}
/// Yangsu (#427) has a low wall of concrete across the end, with the white
/// plate on it and no railing. Its height and depth are estimates.
fn low_wall(b: &Batch, d: f64, way: f64, [left, right]: [f64; 2], floor: f64) {
    const HIGH: f64 = 0.8;
    let (x, w) = ((left + right) / 2., right - left - 0.1);
    placed("gate", d, x);
    b.box_(Mat::CEMENT, d, x, floor + HIGH / 2., w, HIGH, 0.2, 0xa9a69c);
    b.box_(Mat::CEMENT, d, x, floor + HIGH + 0.02, w, 0.04, 0.26, 0xb6b2a7);
    no_entry(b, d - way * 0.108, way, x, floor + 0.45, 0.66);
}
/// Sindorim closes its platforms with a tiled wall as high as a railing and
/// a low steel frame with hoops on it (#23770, #51284). Heights are
/// estimates. The photographs show one end; the others are taken to be alike.
pub(crate) fn tiled_end(b: &Batch, d: f64, [left, right]: [f64; 2], floor: f64) -> bool {
    if bare() {
        return false;
    }
    let (x, w, high) = ((left + right) / 2., right - left - 0.1, 0.95);
    placed("gate", d, x);
    b.box_(Mat::BASE, d, x, floor + high / 2., w, high, 0.16, 0xd9cdca);
    b.box_(Mat::CEMENT, d, x, floor + high + 0.02, w, 0.04, 0.2, 0xb9b6b0);
    for s in [-1., 1.] {
        let face = d + s * 0.081;
        for j in js::upto(1., 5., 1.) {
            b.box_(Mat::BASE, face, x, floor + j * high / 5., w, 0.012, 0.004, 0x8f8583);
        }
        let n = js::ceil(w / 0.2);
        for i in js::upto(1., n, 1.) {
            b.box_(Mat::BASE, face, left + 0.05 + w * i / n, floor + high / 2., 0.012, high, 0.004, 0x8f8583);
        }
    }
    let top = floor + high + 0.62;
    b.box_(Mat::BASE, d, x, top, w, 0.045, 0.045, 0xb4b9bb);
    let n = js::ceil(w / 1.6);
    for i in js::through(0., n, 1.) {
        b.pole(Mat::STEEL, d, left + 0.075 + (w - 0.05) * i / n, floor + high + 0.31, 0.024, 0.62, 0xb4b9bb);
    }
    // Hoops stand on the wall between the posts.
    let n = js::ceil(w / 0.4);
    for i in js::upto(0., n, 1.) {
        let u = left + 0.05 + w * (i + 0.5) / n;
        for s in [-1., 1.] {
            b.pole(Mat::STEEL, d, u + s * 0.11, floor + high + 0.2, 0.011, 0.36, 0xb4b9bb);
        }
        b.box_(Mat::STEEL, d, u, floor + high + 0.38, 0.24, 0.022, 0.022, 0xb4b9bb);
    }
    true
}
/// Dowon (#18747): steel steps from both platforms down to the ground beyond
/// their end. The photograph shows one end of the station, which one is an
/// estimate, as are the sizes. `ends_more::FLIGHTS` has the other stations.
pub(crate) fn end_steps(b: &Batch, stop: &str, d: f64, way: f64, [left, right]: [f64; 2], floor: f64) {
    ends_more::dress(b, stop, d, way, [left, right], floor);
    const GROUND: f64 = -0.45;
    const TREAD: f64 = 0.22;
    let deck = ends_decks::deck(b, stop, d, way, [left, right]);
    let Some(x) = deck.or_else(|| ends_more::flight(&b.course, stop, d, way, [left, right])) else { return };
    let count = js::ceil((floor - GROUND) / 0.2);
    let run = TREAD * count;
    let d = ends_gwanggyo::landing(b, stop, d, way, x, floor, run);
    let [flat, steel] = sky(b);
    placed("steps", d, x);
    let rise = (floor - GROUND) / count;
    for i in js::upto(1., count, 1.) {
        b.box_(flat, d + way * (0.02 + TREAD * i), x, floor - rise * i, 0.8, 0.03, TREAD, 0xa3a9ab);
    }
    for s in [-1., 1.] {
        let u = x + s * 0.42;
        let at = |t: f64, up: f64| b.coord(d + way * (0.1 + run * t), u, floor + (GROUND - floor) * t + up);
        b.rod(flat, at(0., -0.06), at(1., 0.), 0.05, 0x9aa0a2, 0.1);
        b.rod(steel, at(0., 0.9), at(1., 0.9), 0.022, 0xb4b9bb, 0.);
        b.rod(steel, at(0., 0.48), at(1., 0.48), 0.016, 0xb4b9bb, 0.);
        for t in [0., 0.5, 1.] {
            b.rod(steel, at(t, 0.), at(t, 0.9), 0.02, 0xb4b9bb, 0.);
        }
    }
}
