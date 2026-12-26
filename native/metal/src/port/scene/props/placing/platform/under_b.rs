//! What stands against the walls below ground, the stations of Lines 5 to 8: a table
//! of `under.rs`, whose models it shares. Which things a station has and what
//! they stand beside is seen in the photographs named at each row. The metres
//! and the sizes are estimates.
use super::under::{ANY, BAY, BLUE, CABINET, NEXT, ORANGE, PINK, Piece, RED, Thing, YELLOW};
use super::*;
use crate::canvas::{Align, Baseline, Font, Pen, css};
use crate::scene::korean_signs::station_font;
use crate::scene::platform_finish::second_phase;
use crate::scene::stations::line2_campus::print;
use crate::scene::stations::platform_charts::wire_basket;

/// White drink machine without the maker's marks.
const DRINKS: Thing = Thing::Drinks(0xe9ebec);
/// Drink machine with a red body.
const RED_DRINKS: Thing = Thing::Drinks(0xb3281f);
/// Coffee machine with a red body, beside a white one (20168).
const COFFEE: Thing = Thing::Own(&Piece { name: "under coffee", half: 0.65, out: 0.42, draw: coffee });
/// Litter basket of black bars with clear bags, as beside the benches of Line 5.
pub(super) const BASKET: Thing = Thing::Own(&Piece { name: "under basket", half: 0.48, out: 0.3, draw: basket });

/// Dark square post with a lit head that marks the safe part of the platform.
/// The heads of the two stations differ in colour and the shafts in their words.
const PINK_POST: Thing = Thing::Own(&Piece { name: "under safe post", half: 0.2, out: 0.24, draw: pink_post });
const RED_POST: Thing = Thing::Own(&Piece { name: "under safe post", half: 0.2, out: 0.24, draw: red_post });

/// The metres can be `ANY`, `NEXT` or `BELOW` of `under.rs` as well.
/// As `things` in `under.rs`. A station that has a row there is not read here.
pub(super) fn things(line: &str, stop: &str) -> &'static [(Thing, f64)] {
    use Thing::*;
    match (line, stop) {
        // Beside a name board (33582), and past the end of a bench (35019, 38146).
        ("K5" | "K5M", "511") => &[(Tower, ANY), (DRINKS, 42.3)],
        // Between a route map and a name board (41311), right beside one (33338).
        ("K5" | "K5M", "512") => &[(Tower, ANY)],
        // Beside a name board, the drinks next to it (39403). The blue cupboard and
        // the snack machine of that row are left out: the bay has no room for them.
        ("K5" | "K5M", "520") => &[(DRINKS, ANY), (CABINET, NEXT)],
        // Before the telephone (26808), and a green machine (39873), whose cupboard
        // and coffee machine are left out for the same reason.
        ("K5" | "K5M", "542") => &[(Drinks(0x2f7d4b), ANY), (Tower, ANY)],
        // Beside a name board (41348).
        ("K5M", "P554") => &[(Tower, ANY)],
        // Past a name board (24467, 2170), and at the end of a bench (42912).
        ("K5", "555") => &[(Phone(PINK, ORANGE), ANY), (CABINET, 41.7)],
        // Beside a name board (5561).
        ("K6", "644") => &[(Tower, ANY)],
        // From the stairs: the two machines, the blue locker, the basket (20168).
        // The telephone hangs farther on (4720).
        ("K7", "723") => &[(DRINKS, 26.2), (COFFEE, 27.9), (BASKET, 42.4), (Phone(RED, YELLOW), -54.5)],
        // Beside a name board (5877).
        ("K7", "732") => &[(BASKET, 54.3)],
        // Before a bench (6647).
        ("K7", "759") => &[(Case(0x8f9488), 42.3)],
        // Past a hydrant (53867), and before a name board (18799).
        ("K8", "806") => &[(Phone(PINK, YELLOW), 34.), (BASKET, -39.5)],
        // At the end of a bench (39165), and against the wall by a chart (20173).
        ("K8", "815") => &[(Bottle, 38.95), (BASKET, -44.9)],
        // Beside a name board (38035), past a hydrant (5681), below the lamps of a
        // name board (5683), and beside a framed notice (5684).
        ("K8", "824") => &[(DRINKS, 45.5), (Tower, -39.5), (Bottle, -44.6), (BASKET, 47.5)],
        // The walls of 1995 to 2001 on Lines 5 and 6 have bottles beside their red
        // cabinets already (`wall_cabinet`), so no station of theirs has one here.
        // A cooler (38134), a drink machine (38135), whose blue locker and snack
        // machine are left out: the bay has no room for them.
        ("K5" | "K5M", "513") => &[(DRINKS, ANY), (Tower, ANY)],
        // Beside a bench (4546).
        ("K5" | "K5M", "514") => &[(Tower, ANY)],
        // The machine near a name board (38113).
        ("K5" | "K5M", "515") => &[(RED_DRINKS, ANY)],
        // A red machine (38103).
        ("K5" | "K5M", "516") => &[(RED_DRINKS, ANY)],
        // Of the row with the drink machine (38081) the coffee machine and the locker
        // are left out.
        ("K5" | "K5M", "522") => &[(DRINKS, ANY)],
        // The machine beside a bench (38073), a cooler right of a name board (5522).
        ("K5" | "K5M", "523") => &[(RED_DRINKS, -42.3), (Tower, ANY)],
        // Left of a name board (33492).
        ("K5" | "K5M", "539") => &[(Tower, ANY)],
        // At the end of a bench (35375, only the edge is seen).
        ("K5" | "K5M", "540") => &[(Tower, -41.7)],
        // At the end of a bench (35308).
        ("K5M", "P549") => &[(Tower, 41.7)],
        // Right of a name board (33931).
        ("K5M", "P553") => &[(Tower, ANY)],
        // Left of a name board (7372).
        ("K6", "640") => &[(Tower, ANY)],
        // Left and right of a name board (5599; 2891, 5881, 5940). The bottle beside
        // the pillar is left out.
        ("K7", "717") => &[(Pillar, ANY), (Tower, NEXT)],
        // Beside a corner of the wall (25214).
        ("K7", "721") => &[(Bottle, 23.)],
        // Between a hydrant and a bench (5896, 35283).
        ("K7", "727") => &[(Bottle, ANY)],
        // By a notice board (37183).
        ("K7", "731") => &[(Tower, ANY)],
        // The cooler at the end of a bench (34941), the basket right of a name board
        // (5884), a bottle beside one (836), the two machines (37711).
        ("K7", "735") => &[(Tower, 41.7), (BASKET, ANY), (Bottle, NEXT), (Row(under_row::DRINKS_COFFEE), ANY)],
        // The two machines (36105).
        ("K7", "720") => &[(Row(under_row::DRINKS_DULL_COFFEE), ANY)],
        // Of the row with the drink machine (38041) two cupboards and the coffee machine
        // are left out: the bay has no room for them. The platform is an estimate.
        ("K5" | "K5M", "525") => &[(DRINKS, ANY)],
        // A blue machine (41005).
        ("K5" | "K5M", "526") => &[(Drinks(0x1c4f9c), ANY)],
        // Between a bench and a map, the stairs in sight (46056).
        ("K7", "743") => &[(BASKET, 26.2)],
        // From a bench: the telephone, then the post (36233).
        ("K8", "808") => &[(Phone(PINK, YELLOW), 39.), (PINK_POST, 40.)],
        // Between a bench and a hydrant (18693, 36243), and at the end of a bench (34714).
        ("K8", "809") => &[(RED_POST, 38.9), (BASKET, -39.4)],
        // Beside a name board (5886).
        ("K5" | "K5M", "547") => &[(Tower, ANY)],
        // Past the end of a bench (54099).
        ("K5", "554") => &[(BASKET, 39.3)],
        // The green machine (39779), whose cupboard and coffee machine are left out:
        // the bay has no room for them.
        ("K5M", "P552") => &[(Drinks(0x2f7d4b), ANY)],
        // Right of a name board (2443).
        ("K6", "618") => &[(Tower, ANY)],
        // Before a name board (26810).
        ("K6", "621") => &[(Tower, ANY)],
        // One of the two on either side of a name board (5928, 26786).
        ("K6", "633") => &[(Tower, ANY)],
        // The silver machine (41215) without the coffee machine beside it, and a
        // cooler past a chart (41212).
        ("K6", "634") => &[(DRINKS, ANY), (Tower, ANY)],
        // Left of a name board (2601), and past the end of a bench (911).
        ("K7", "716") => &[(Phone(RED, YELLOW), ANY), (BASKET, -39.4)],
        // Between two benches (25402, 25208).
        ("K7", "718") => &[(Bottle, -38.95)],
        // Right beside a name board, only the edge is seen (24446).
        ("K7", "719") => &[(DRINKS, ANY)],
        // Between two benches (25217).
        ("K7", "726") => &[(Bottle, 38.95)],
        // Right of a name board (3530), and left of one (5914). The baskets below that
        // board are left out: no board of this wall is free down to the floor.
        ("K7", "730") => &[(Phone(BLUE, 0x8f9396), ANY), (Tower, ANY)],
        // Before a name board, the bottle on the floor nearby (52966).
        ("K7", "741") => &[(Phone(RED, YELLOW), ANY), (Bottle, ANY)],
        // Before a name board (7179).
        ("K7", "744") => &[(BASKET, ANY)],
        // Right of a name board (4206).
        ("K7", "745") => &[(Phone(RED, YELLOW), ANY)],
        // Below its plate, near a name board (25338).
        ("K7", "746") => &[(Bottle, ANY)],
        // The white case at a name board (2636, 41506), the telephone near one (41508).
        ("K7", "758") => &[(Case(0xe4e6e4), ANY), (Phone(RED, YELLOW), ANY)],
        // The plate with the telephone, and a bottle (28681).
        ("K8", "813") => &[(Phone(RED, YELLOW), ANY), (Bottle, ANY)],
        // Right of a name board (27549).
        ("K8", "814") => &[(Tower, ANY)],
        // Beside a name board (4209, 2709), and at the end of a bench (4209, 25583).
        ("K8", "816") => &[(Phone(RED, YELLOW), ANY), (Bottle, -38.95)],
        // Right of a name board (5508), a bottle beside one (917, 41522), the machine
        // at the end of a bench (7523).
        ("K8", "817") => &[(BASKET, ANY), (Bottle, ANY), (Drinks(0xd8c3b0), -41.)],
        // Past the cooler that the station has already (20174).
        ("K8", "818") => &[(BASKET, ANY), (Bottle, NEXT)],
        // Before a name board (28500, 24694).
        ("K8", "822") => &[(BASKET, ANY)],
        // The blue machine at the wall (842).
        ("K8", "823") => &[(Drinks(0x3f78b8), ANY)],
        _ => &[],
    }
}

/// What the stations of 1995 to 2001 have on their walls besides the boards and
/// seats that `taken` in `under.rs` counts: metres from the middle, and the room
/// to each side. The caller leaves the same places free on the other side.
pub(super) fn fixed(line: &str, stop: &str, half: f64, lockers: [f64; 2]) -> Vec<(f64, f64)> {
    if !matches!(line, "K5" | "K5M" | "K6" | "K7" | "K8") || !second_phase(line, stop) {
        return vec![];
    }
    // The glazed case of Lines 7 and 8 may have an air cooler at its end.
    let glazed = matches!(line, "K7" | "K8");
    let mut list = lockers.map(|o| (o, if glazed { 1.5 } else { 0.4 })).to_vec();
    if glazed {
        return list;
    }
    // Charts, telephones and red cabinets of Lines 5 and 6 (platform_charts.rs).
    let end = js::floor((half - 3.) / BAY) as i32;
    for n in -end..=end {
        match (n + end) % 6 {
            5 => list.push((f64::from(n) * BAY, 1.4)),
            3 => list.push((f64::from(n) * BAY, 0.8)),
            _ => {}
        }
    }
    // The second bench of each pair, and the basket beside the first.
    for o in [-37.6, -18.8, 18.8, 37.6] {
        list.extend([(o + 2.4, 1.1), (o - 2., 0.5)]);
    }
    list
}

fn coffee(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    // One machine of a row is drawn half a pitch before the middle.
    vendors(b, d + 0.62, x + s * 0.42, f, s, &[0xb3281f], false);
}
fn basket(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    wire_basket(b, d, x + s * 0.3, f);
}
fn pink_post(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let words = print(b, "under-safe-pink", 96., 512., |p, w, h| upright(p, w, h, "안심역사"));
    safe_post(b, d, x + s * 0.24, s, f, 0xe8407a, words);
}
fn red_post(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let words = print(b, "under-safe-red", 96., 512., |p, w, h| upright(p, w, h, "안전구역"));
    safe_post(b, d, x + s * 0.24, s, f, 0xe2452c, words);
}
/// The words and the handset are on the three sides that are seen.
fn safe_post(b: &Batch, d: f64, x: f64, s: f64, f: f64, head: u32, words: Mat) {
    const HALF: f64 = 0.1;
    let sign = print(b, "under-safe-call", 128., 192., call);
    b.box_(Mat::PAINT, d, x, f + 0.85, HALF * 2., 1.7, HALF * 2., 0x2b2c30);
    b.box_(Mat::LIGHT, d, x, f + 1.87, HALF * 2., 0.34, HALF * 2., head);
    b.box_(Mat::PAINT, d, x, f + 2.05, HALF * 2. + 0.01, 0.02, HALF * 2. + 0.01, 0x2b2c30);
    let front = HALF + 0.004;
    for (at, out, yaw) in [(d, x + s * front, s * js::PI / 2.), (d - front, x, 0.), (d + front, x, js::PI)] {
        b.face(words, at, out, f + 1.24, 0.14, 0.75, yaw, 0xffffff, 0.);
        b.face(sign, at, out, f + 1.87, 0.18, 0.27, yaw, 0xffffff, 0.);
    }
}
/// One letter below the other.
fn upright(p: &Pen, w: f64, h: f64, text: &str) {
    p.set_fill_style(css("#e9e9e6"));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(false, text), 700, 84.));
    let step = h / text.chars().count() as f64;
    for (i, letter) in text.chars().enumerate() {
        p.fill_text(&letter.to_string(), w / 2., (i as f64 + 0.5) * step, Some(w));
    }
}
/// Handset over the words for an emergency call.
fn call(p: &Pen, w: f64, h: f64) {
    const TEXT: &str = "비상전화";
    p.set_fill_style(css("#f8f6f2"));
    p.save();
    p.translate(w / 2., h * 0.4);
    p.rotate(-0.42);
    p.fill_rect(-20., -42., 16., 84.);
    for y in [-44., 18.] {
        p.fill_rect(-20., y, 38., 26.);
    }
    p.restore();
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(false, TEXT), 700, 28.));
    p.fill_text(TEXT, w / 2., h * 0.86, Some(w - 8.));
}

/// Stations for the test of `under.rs`, with the names of what every wall has.
#[cfg(test)]
pub(super) const ROWS: &[(&str, &str, &[&str])] = &[
    ("K5", "511", &["under tower", "under drinks"]),
    ("K5M", "511", &["under tower", "under drinks"]),
    ("K5", "512", &["under tower"]),
    ("K5", "520", &["under cabinet", "under drinks"]),
    ("K5", "542", &["under tower", "under drinks"]),
    ("K5M", "P554", &["under tower"]),
    ("K5", "555", &["under phone", "under cabinet"]),
    ("K6", "644", &["under tower"]),
    ("K7", "723", &["under drinks", "under coffee", "under basket", "under phone"]),
    ("K7", "732", &["under basket"]),
    ("K7", "759", &["under case"]),
    ("K8", "806", &["under phone", "under basket"]),
    ("K8", "815", &["under bottle", "under basket"]),
    ("K8", "824", &["under drinks", "under tower", "under bottle", "under basket"]),
    ("K5", "513", &["under drinks", "under tower"]),
    ("K5", "514", &["under tower"]),
    ("K5", "515", &["under drinks"]),
    ("K5", "516", &["under drinks"]),
    ("K5", "522", &["under drinks"]),
    ("K5", "523", &["under drinks", "under tower"]),
    ("K5", "539", &["under tower"]),
    ("K5", "540", &["under tower"]),
    ("K5M", "P549", &["under tower"]),
    ("K5M", "P553", &["under tower"]),
    ("K6", "640", &["under tower"]),
    ("K7", "717", &["under pillar", "under tower"]),
    ("K7", "721", &["under bottle"]),
    ("K7", "727", &["under bottle"]),
    ("K7", "731", &["under tower"]),
    ("K7", "735", &["under tower", "under basket", "under bottle", "under pair"]),
    ("K7", "720", &["under pair"]),
    ("K5", "525", &["under drinks"]),
    ("K5", "526", &["under drinks"]),
    ("K7", "743", &["under basket"]),
    ("K8", "808", &["under phone", "under safe post"]),
    ("K8", "809", &["under safe post", "under basket"]),
    ("K5", "547", &["under tower"]),
    ("K5M", "547", &["under tower"]),
    ("K5", "554", &["under basket"]),
    ("K5M", "P552", &["under drinks"]),
    ("K6", "618", &["under tower"]),
    ("K6", "621", &["under tower"]),
    ("K6", "633", &["under tower"]),
    ("K6", "634", &["under drinks", "under tower"]),
    ("K7", "716", &["under phone", "under basket"]),
    ("K7", "718", &["under bottle"]),
    ("K7", "719", &["under drinks"]),
    ("K7", "726", &["under bottle"]),
    ("K7", "730", &["under phone", "under tower"]),
    ("K7", "741", &["under phone", "under bottle"]),
    ("K7", "744", &["under basket"]),
    ("K7", "745", &["under phone"]),
    ("K7", "746", &["under bottle"]),
    ("K7", "758", &["under case", "under phone"]),
    ("K8", "813", &["under phone", "under bottle"]),
    ("K8", "814", &["under tower"]),
    ("K8", "816", &["under phone", "under bottle"]),
    ("K8", "817", &["under basket", "under bottle", "under drinks"]),
    ("K8", "818", &["under basket", "under bottle"]),
    ("K8", "822", &["under basket"]),
    ("K8", "823", &["under drinks"]),
];
/// Half the length along the wall, half the depth, the lowest and the highest
/// part of the models that are drawn in this file.
#[cfg(test)]
pub(super) const SIZES: &[(&str, [f64; 4])] =
    &[("under coffee", [0.58, 0.43, 0., 1.87]), ("under basket", [0.45, 0.23, 0., 0.9]), ("under safe post", [0.13, 0.13, 0., 2.08])];
