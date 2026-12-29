//! What stands against the walls below ground, Line 9 and the lines without a number: a table
//! of `under.rs`, whose models it shares. Which things a station has and what
//! they stand beside is seen in the photographs named at each row. The metres
//! and the sizes are estimates.
use super::under::{ORANGE, Piece, RED, Thing, Way};
use super::*;
use crate::canvas::{Align, Baseline, Font, Pen, css};
use crate::scene::korean_signs::station_font;
use crate::scene::stations::fit_out::wire_bin;
use crate::scene::stations::line2_campus::print;

/// Steel doors with a hose, an extinguisher, breathing sets and masks.
const RESCUE: Thing = Thing::Own(&Piece { name: "under rescue", half: 1.1, out: 0.07, draw: rescue });
/// Square bin of black wire with a clear bag.
const BASKET: Thing = Thing::Own(&Piece { name: "under basket", half: 0.22, out: 0.28, draw: basket });
/// Two of them side by side.
const BASKETS: Thing = Thing::Own(&Piece { name: "under baskets", half: 0.5, out: 0.28, draw: baskets });
/// Plain cream steel locker.
const LOCKER: Thing = Thing::Own(&Piece { name: "under locker", half: 0.46, out: 0.32, draw: locker });
/// Taller locker between two steel posts.
const TALL: Thing = Thing::Own(&Piece { name: "under tall locker", half: 0.46, out: 0.32, draw: tall });
/// White box with a defibrillator, low on the wall, and its two green notices.
const AED: Thing = Thing::Own(&Piece { name: "under aed", half: 0.42, out: 0.12, draw: aed });
/// Large extinguisher on two wheels.
pub(super) const CART: Thing = Thing::Own(&Piece { name: "under cart", half: 0.22, out: 0.27, draw: cart });
/// Two red drinks machines.
const RED_PAIR: Thing = Thing::Own(&Piece { name: "under red pair", half: 1.24, out: 0.42, draw: red_pair });
/// Two baskets of red bars side by side.
const RED_BASKETS: Thing = Thing::Own(&Piece { name: "under red baskets", half: 0.56, out: 0.36, draw: red_baskets });
/// Round wire bin.
const CAN: Thing = Thing::Own(&Piece { name: "under can", half: 0.28, out: 0.32, draw: can });
/// Grey steel bin with a window, alone or two in one.
const STEEL_BIN: Thing = Thing::Own(&Piece { name: "under steel bin", half: 0.25, out: 0.27, draw: steel_bin });
const STEEL_BINS: Thing = Thing::Own(&Piece { name: "under steel bins", half: 0.49, out: 0.27, draw: steel_bins });
/// Red box with two lamps, right under a name board.
const CALL: Thing = Thing::Own(&Piece { name: "under call box", half: 0.15, out: 0.06, draw: call });

/// The metres can be `ANY`, `NEXT` or `BELOW` of `under.rs` as well.
/// As `things` in `under.rs`, for the platforms of station.rs. A station that
/// has a row there is not read here.
pub(super) fn things(_line: &str, _stop: &str) -> &'static [(Thing, f64)] {
    &[]
}
/// The same for the platforms of fitout.rs and fit_out.rs. Here the metres are
/// taken as they are: nothing looks for a free place. A thing is on one platform
/// if the next station on a name board or a display in the photograph tells which.
pub(super) fn walls(line: &str, stop: &str) -> &'static [(Thing, f64, Way)] {
    use Thing::*;
    use Way::*;
    match (line, stop) {
        // The steel doors, a bench and the bin at its far end (34648, 44253,
        // 6599). The extinguisher stands alone at the wall (6593).
        ("Ka", "I108") => &[(RESCUE, -6.35, Both), (BASKET, -2.3, Both), (Bottle, 1.2, Both)],
        // A defibrillator right under a name board and the steel doors beside it
        // (979, 33168), towards Songdo the bin past them (33168, 36001). The
        // extinguisher stands at the wall between two benches (34650).
        ("Ka", "I109") => &[(AED, 3.1, Both), (RESCUE, 1.2, Both), (BASKET, -0.15, Up), (Bottle, 10.2, Both)],
        // The locker right beside the drinks machine (5577), the tower at the
        // end of a bench (34850).
        ("Ka", "I113") => &[(LOCKER, 4.5, Up), (Tower, -2.2, Both)],
        // Close to the left side of a name board (5632).
        ("Ka", "I114") => &[(Tower, 2.1, Down)],
        // At the left of a name board, the lamps between the two (7546).
        ("Ka", "I115") => &[(Lamps, 59.32, Up), (Tower, 60., Up)],
        // At the left of a name board (5625). The tall locker is at the left of
        // another, an extinguisher on the floor at its right (33372).
        ("Ka", "I117") => &[(Tower, -58.55, Down), (TALL, 4.3, Up), (Bottle, 1.45, Up)],
        // The name board between the two (41664).
        ("Ka", "I118") => &[(Tower, 2.15, Up), (LOCKER, 4.55, Up)],
        // At one end of a bench, the lamps past the other (34558) and beside a
        // name board (6102).
        ("Ka", "I125") => &[(Tower, -62.5, Both), (Lamps, -59.05, Down)],
        // The large extinguisher at the left of a name board and lamps at the
        // right (6103). A small one between a name board and the drinks machine
        // (35624). The locker past the machine has no room before the bench.
        ("Ka", "I126") => &[(CART, -58.6, Down), (Lamps, 59.5, Down), (Bottle, 4.5, Down)],
        // The name board between the two (7566).
        ("Ka", "I127") => &[(Tower, 4.2, Up), (TALL, 1.8, Up)],
        // At the end of a bench (34569).
        ("Ka", "I130") => &[(Tower, 9., Both)],
        // At one end of a bench, a hydrant past the other (34571).
        ("Ka", "I131") => &[(Tower, -5.05, Both)],
        // At the left of a name board (2748). A plate below it points to the
        // floor, but what stands there is out of the picture.
        ("Ka", "I133") => &[(Lamps, 59.46, Up)],
        // At the right of a name board (33121).
        ("Ka", "I137") => &[(Tower, 59.5, Down)],
        // Under the right end of a name board (25295). The bench is past the bin
        // there, here before it.
        ("Kd", "K212") => &[(CAN, 37.5, Down)],
        // Past the right end of a name board, towards Hanti (33401) and towards
        // Seonjeongneung (3056).
        ("Kd", "K215") => &[(Lamps, -4.6, Up), (Lamps, 4.6, Down)],
        // The plate and a telephone past the left end of a name board (33984).
        ("Kd", "K219") => &[(Phone(RED, ORANGE), 4.6, Up)],
        // At the right of a name board (19404), past the drinks machines (40035).
        ("Kd", "K220") => &[(Lamps, -43.8, Both), (Tower, -2.2, Both)],
        // Right before the drinks machines (40018).
        ("Kd", "K224") => &[(CAN, -1.9, Both)],
        // Between the drinks machines and a name board (39987).
        ("Kd", "K229") => &[(Tower, 3.6, Both)],
        // Past a name board and its benches (42219).
        ("Kd", "K231") => &[(Phone(RED, ORANGE), 42.6, Both)],
        // At the right end of a bench under a name board (19106; 33761).
        ("Kd", "K238") => &[(CAN, -53.5, Up)],
        // A metre from the left end of a name board (7582).
        ("Kd", "K243") => &[(Tower, 4.8, Up)],
        // At the end of a bench, before a name board (6287).
        ("Ko", "X103") => &[(BASKETS, 4.55, Both)],
        // Past the timetable at the right of a name board (7500).
        ("Ko", "X106") => &[(BASKET, 53.15, Down)],
        // At the end of a bench (6891), right under a name board (6893).
        ("KoS", "X109") => &[(Tower, 4.55, Both), (CALL, 8., Down)],
        // Two machines and the baskets at their right (407, 38355), on the platform
        // of the trains for Gwanggyo by its display (407).
        ("Kg", "D07") => &[(Row(under_row::WHITE_PAIR), 43.5, Up), (RED_BASKETS, 45.45, Up)],
        // One machine past the seats (961, 6430, 6437).
        ("Kg", "D13") => &[(Drinks(0xb3281f), 44., Both)],
        // Against the wall (960, 38340). What is beside them cannot be read.
        ("Kg", "D08") => &[(RED_PAIR, 44.65, Up)],
        // At the left of a name board (6782).
        ("Kg", "D15") => &[(STEEL_BIN, -38.4, Down)],
        // At the right of a name board (6791).
        ("Kg", "D16") => &[(STEEL_BINS, 38.3, Down)],
        // A large extinguisher at the left of a name board on either platform (529;
        // 33843). There it is the board over the relief goods, but the stairs are
        // too near to that one here.
        ("K9" | "K9X", "906") => &[(CART, 37.9, Down), (CART, 40.1, Up)],
        // At the right of the relief goods (33807).
        ("K9" | "K9X", "922") => &[(CART, -58.15, Up)],
        _ => &[],
    }
}

/// The doors stand 14 cm out from the wall. A red line on the floor keeps the
/// place before them free. Its lettering and the small print are left out.
fn rescue(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let front = print(b, "under-rescue", 840., 688., doors);
    b.box_(Mat::STEEL, d, x + s * 0.07, f + 0.97, 0.14, 1.74, 2.12, 0xa9adae);
    b.face(front, d, x + s * (0.144 + b.print_gap(d)), f + 0.97, 2.1, 1.72, s * js::PI / 2., 0xffffff, 0.);
    let tape: u32 = 0xc8323a;
    for o in [-1., 1.] {
        b.face(Mat::PAINT, d + o * 1.05, x + s * 0.45, f + 0.028, 0.58, 0.1, 0., tape, -js::PI / 2.);
    }
    b.face(Mat::PAINT, d, x + s * 0.79, f + 0.028, 0.1, 2.2, 0., tape, -js::PI / 2.);
}
/// 400 to the metre. From the left the hose, the extinguisher, and the
/// breathing sets over the masks.
fn doors(p: &Pen, w: f64, h: f64) {
    let rect = |color: &str, x: f64, y: f64, w: f64, h: f64| {
        p.set_fill_style(css(color));
        p.fill_rect(x, y, w, h);
    };
    let window = |x: f64, y: f64, w: f64, h: f64| {
        p.set_fill_style(css("#23282c"));
        p.begin_path();
        p.round_rect(x, y, w, h, 18.);
        p.fill();
    };
    rect("#b9bdbe", 0., 0., w, h);
    for [x, y, l, t] in [
        [286., 0., 4., 688.],
        [574., 0., 4., 688.],
        [0., 150., 286., 4.],
        [0., 262., 286., 4.],
        [290., 380., 284., 4.],
        [578., 138., 262., 4.],
        [578., 424., 262., 4.],
    ] {
        rect("#7d8284", x, y, l, t);
    }
    // Bell and lamp over the hose.
    for (x, r, color) in [(78., 30., "#b3272a"), (142., 13., "#d8423c")] {
        p.set_fill_style(css(color));
        p.begin_path();
        p.arc(x, 208., r, 0., js::PI * 2.);
        p.fill();
    }
    window(324., 456., 186., 190.);
    window(612., 32., 172., 74.);
    window(612., 200., 172., 190.);
    window(612., 484., 172., 170.);
    // An extinguisher, a mask with its bottle, and bags.
    rect("#b3272a", 392., 536., 48., 104.);
    rect("#1b1d1f", 404., 512., 24., 26.);
    rect("#4c545a", 640., 226., 100., 96.);
    rect("#6f777c", 664., 330., 88., 44.);
    for i in 0..6 {
        let (col, row) = (f64::from(i % 3), f64::from(i / 3));
        rect(if i % 2 == 0 { "#dfe2e3" } else { "#c3c8ca" }, 622. + col * 52., 498. + row * 74., 46., 68.);
    }
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    for (text, x, y) in [("비상용 손전등", 698., 68.), ("산소호흡기", 698., 170.), ("방독면", 698., 454.), ("소화기", 417., 418.)]
    {
        rect("#eef0ee", x - 66., y - 18., 132., 36.);
        p.set_fill_style(css("#274a86"));
        p.set_font(Font::new(station_font(false, text), 700, 25.));
        p.fill_text(text, x, y, Some(122.));
    }
}

fn basket(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    wire(b, d, x + s * 0.28, f);
}
fn baskets(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    for o in [-0.25, 0.25] {
        wire(b, d + o, x + s * 0.28, f);
    }
}
fn wire(b: &Batch, d: f64, x: f64, f: f64) {
    let (high, wide, black): (f64, f64, u32) = (0.72, 0.4, 0x1d1f21);
    b.box_(Mat::GLASS, d, x, f + 0.38, wide - 0.06, high - 0.14, wide - 0.06, 0xdfe6e6);
    b.box_(Mat::RUBBER, d, x, f + 0.05, wide - 0.02, 0.02, wide - 0.02, black);
    for y in [0.06, 0.38, high] {
        for o in [-1., 1.] {
            b.box_(Mat::RUBBER, d + o * wide / 2., x, f + y, wide, 0.018, 0.018, black);
            b.box_(Mat::RUBBER, d, x + o * wide / 2., f + y, 0.018, 0.018, wide, black);
        }
    }
    for o in [-1., 1.] {
        for k in -2..=2 {
            let q = f64::from(k) * wide / 4.;
            let thick = if js::abs(q) > 0.19 { 0.022 } else { 0.01 };
            b.box_(Mat::RUBBER, d + q, x + o * wide / 2., f + high / 2., thick, high, thick, black);
            b.box_(Mat::RUBBER, d + o * wide / 2., x + q, f + high / 2., thick, high, thick, black);
        }
    }
}

fn locker(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let (q, front) = (x + s * 0.32, x + s * 0.602);
    b.box_(Mat::PAINT, d, q, f + 0.95, 0.56, 1.8, 0.86, 0xdcd8cc);
    b.box_(Mat::RUBBER, d, q, f + 0.025, 0.52, 0.05, 0.82, 0x33373a);
    // The edge of the one door, its handle and a small plate.
    b.box_(Mat::BASE, d - s * 0.4, front, f + 0.95, 0.004, 1.74, 0.008, 0x8f8b80);
    b.box_(Mat::RUBBER, d + s * 0.34, front + s * 0.008, f + 0.98, 0.02, 0.14, 0.03, 0x2b2e31);
    b.box_(Mat::BASE, d + s * 0.2, front, f + 1.74, 0.004, 0.05, 0.2, 0xf0efea);
}

fn tall(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let q = x + s * 0.32;
    b.box_(Mat::PAINT, d, q, f + 1.09, 0.56, 2.06, 0.8, 0xdedcd5);
    b.box_(Mat::RUBBER, d, q, f + 0.03, 0.52, 0.06, 0.78, 0x33373a);
    for o in [-1., 1.] {
        b.box_(Mat::STEEL, d + o * 0.4, x + s * 0.59, f + 1.07, 0.06, 2.1, 0.07, 0xb3b5b5);
    }
    // A plate on the panel, without its small print.
    b.box_(Mat::BASE, d, x + s * 0.602, f + 1.84, 0.004, 0.06, 0.2, 0xf4f3ef);
}

fn aed(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let (y, front) = (f + 0.74, x + s * 0.202);
    b.box_(Mat::PAINT, d, x + s * 0.11, y, 0.18, 0.42, 0.36, 0xeeeeea);
    b.box_(Mat::RUBBER, d + s * 0.02, front, y - 0.02, 0.004, 0.26, 0.2, 0x25282b);
    b.box_(Mat::PAINT, d - s * 0.05, front, y + 0.16, 0.004, 0.05, 0.12, 0xc42028);
    b.box_(Mat::RUBBER, d - s * 0.14, front, y - 0.02, 0.006, 0.13, 0.04, 0x25282b);
    b.box_(Mat::PAINT, d, x + s * 0.11, y + 0.23, 0.06, 0.04, 0.08, 0xc42028);
    // A plain white mark is all there is on the green ones.
    for o in [-0.3, 0.3] {
        b.box_(Mat::PAINT, d + o, x + s * 0.025, y + 0.08, 0.01, 0.26, 0.2, 0x1f8a4c);
        b.box_(Mat::BASE, d + o, x + s * 0.032, y + 0.1, 0.004, 0.07, 0.09, 0xf2f4f0);
    }
}

fn call(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let (y, front) = (f + 1.06, x + s * 0.102);
    b.box_(Mat::PAINT, d, x + s * 0.05, y, 0.1, 0.36, 0.24, 0xc42028);
    b.box_(Mat::BASE, d, front, y + 0.145, 0.004, 0.04, 0.2, 0xefece8);
    for o in [-0.08, 0.08] {
        b.box_(Mat::LIGHT, d, front, y + o, 0.004, 0.04, 0.05, 0x3fae6a);
    }
}

fn cart(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let q = x + s * 0.27;
    b.pole(Mat::PAINT, d, q, f + 0.46, 0.13, 0.72, 0xb3272a);
    b.pole(Mat::PAINT, d, q, f + 0.85, 0.07, 0.08, 0xb3272a);
    b.pole(Mat::RUBBER, d, q, f + 0.92, 0.035, 0.07, 0x1f2123);
    b.box_(Mat::BASE, d, q + s * 0.131, f + 0.5, 0.004, 0.26, 0.12, 0xe9e7e0);
    for o in [-1., 1.] {
        // Wheels and the two bars of the handle behind the bottle.
        b.box_(Mat::RUBBER, d + o * 0.17, q - s * 0.1, f + 0.1, 0.2, 0.2, 0.04, 0x1f2123);
        b.box_(Mat::PAINT, d + o * 0.13, q - s * 0.15, f + 0.62, 0.025, 1.04, 0.025, 0xb3272a);
    }
    b.box_(Mat::PAINT, d, q - s * 0.15, f + 1.14, 0.025, 0.025, 0.285, 0xb3272a);
}

fn red_pair(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    vendors(b, d, x + s * 0.42, f, s, &[0xb3281f; 2], false);
}

fn red_baskets(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    for o in [-0.27, 0.27] {
        under_low::basket(b, [d + o, x + s * 0.36, f], 0xb3281f);
    }
}

fn can(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    wire_bin(b, d, x + s * 0.32, f);
}

fn steel_bin(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    grey_bin(b, d, x + s * 0.27, s, f);
}
fn steel_bins(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    for o in [-0.23, 0.23] {
        grey_bin(b, d + o, x + s * 0.27, s, f);
    }
}
fn grey_bin(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let front = x + s * 0.212;
    b.box_(Mat::PAINT, d, x, f + 0.44, 0.42, 0.88, 0.45, 0x9b9793);
    // The hole in the top, the window with the bag and a white plate.
    b.box_(Mat::RUBBER, d, x, f + 0.882, 0.26, 0.004, 0.3, 0x24272a);
    b.box_(Mat::RUBBER, d, front, f + 0.54, 0.004, 0.36, 0.35, 0x5c6163);
    b.box_(Mat::GLASS, d, front + s * 0.004, f + 0.52, 0.004, 0.3, 0.31, 0xcfd5d6);
    b.box_(Mat::BASE, d, front, f + 0.79, 0.004, 0.07, 0.2, 0xeeefec);
}

/// Stations for the test of `under.rs`, with the names of what every wall has.
#[cfg(test)]
pub(super) const ROWS: &[(&str, &str, &[&str])] = &[
    ("Ka", "I108", &["under rescue", "under basket", "under bottle"]),
    ("Ka", "I109", &["under aed", "under rescue", "under basket", "under bottle"]),
    ("Ka", "I113", &["under locker", "under tower"]),
    ("Ka", "I114", &["under tower"]),
    ("Ka", "I115", &["under tower", "under lamps"]),
    ("Ka", "I117", &["under tower", "under tall locker", "under bottle"]),
    ("Ka", "I118", &["under tower", "under locker"]),
    ("Ka", "I125", &["under tower", "under lamps"]),
    ("Ka", "I126", &["under cart", "under lamps", "under bottle"]),
    ("Ka", "I127", &["under tower", "under tall locker"]),
    ("Ka", "I130", &["under tower"]),
    ("Ka", "I131", &["under tower"]),
    ("Ka", "I133", &["under lamps"]),
    ("Ka", "I137", &["under tower"]),
    ("Kd", "K212", &["under can"]),
    ("Kd", "K215", &["under lamps"]),
    ("Kd", "K219", &["under phone"]),
    ("Kd", "K220", &["under lamps", "under tower"]),
    ("Kd", "K224", &["under can"]),
    ("Kd", "K229", &["under tower"]),
    ("Kd", "K231", &["under phone"]),
    ("Kd", "K238", &["under can"]),
    ("Kd", "K243", &["under tower"]),
    ("Ko", "X103", &["under baskets"]),
    ("Ko", "X106", &["under basket"]),
    ("KoS", "X109", &["under tower", "under call box"]),
    ("Kg", "D07", &["under pair", "under red baskets"]),
    ("Kg", "D08", &["under red pair"]),
    ("Kg", "D13", &["under drinks"]),
    ("Kg", "D15", &["under steel bin"]),
    ("Kg", "D16", &["under steel bins"]),
    ("K9", "906", &["under cart"]),
    ("K9", "922", &["under low goods", "under cart"]),
    // From nine_relief.rs.
    ("K9", "908", &["under goods"]),
    ("K9", "911", &["under low goods"]),
    ("K9", "916", &["under low goods"]),
    ("K9", "925", &["under goods"]),
    ("K9", "926", &["under goods"]),
    ("K9", "929", &["under goods"]),
];
/// Half the length along the wall, half the depth, the lowest and the highest
/// part of the models that are drawn in this file.
#[cfg(test)]
pub(super) const SIZES: &[(&str, [f64; 4])] = &[
    ("under rescue", [1.06, 0.07, 0.09, 1.85]),
    ("under basket", [0.22, 0.22, 0., 0.74]),
    ("under baskets", [0.47, 0.22, 0., 0.74]),
    ("under locker", [0.44, 0.31, 0., 1.86]),
    ("under tall locker", [0.44, 0.31, 0., 2.13]),
    ("under aed", [0.41, 0.1, 0.52, 1.]),
    ("under call box", [0.13, 0.07, 0.87, 1.25]),
    ("under cart", [0.2, 0.22, 0., 1.17]),
    ("under red pair", [1.2, 0.43, 0., 1.87]),
    ("under red baskets", [0.55, 0.28, 0., 0.8]),
    ("under can", [0.27, 0.27, 0., 0.78]),
    ("under steel bin", [0.24, 0.23, 0., 0.9]),
    ("under steel bins", [0.47, 0.23, 0., 0.9]),
    ("under goods", [0.82, 0.02, 0.37, 1.35]),
    ("under low goods", [0.82, 0.02, 0.15, 1.13]),
];
/// Where the flights of a line are, before and past the middle.
#[cfg(test)]
pub(super) const FLIGHTS: &[(&str, [[f64; 2]; 2])] = &[
    ("Ko", [[20., 29.8], [-29.8, -20.]]),
    ("KoS", [[20., 29.8], [-29.8, -20.]]),
    ("Kg", [[16., 25.8], [-25.8, -16.]]),
    // `flight` of concourse.rs from 14 m on: 35 steps of 0.292 m to the hall.
    ("K9", [[14., 24.1], [-24.1, -14.]]),
];
/// Things on one of the two platforms.
#[cfg(test)]
pub(super) const ONE: &[(&str, &str, &str)] = &[
    ("Ka", "I109", "under basket"),
    ("Ka", "I113", "under locker"),
    ("Ka", "I114", "under tower"),
    ("Ka", "I115", "under tower"),
    ("Ka", "I115", "under lamps"),
    ("Ka", "I117", "under tower"),
    ("Ka", "I117", "under tall locker"),
    ("Ka", "I117", "under bottle"),
    ("Ka", "I118", "under tower"),
    ("Ka", "I118", "under locker"),
    ("Ka", "I125", "under lamps"),
    ("Ka", "I126", "under cart"),
    ("Ka", "I126", "under lamps"),
    ("Ka", "I126", "under bottle"),
    ("Ka", "I127", "under tower"),
    ("Ka", "I127", "under tall locker"),
    ("Ka", "I133", "under lamps"),
    ("Ka", "I137", "under tower"),
    ("Kd", "K212", "under can"),
    ("Kd", "K219", "under phone"),
    ("Kd", "K238", "under can"),
    ("Kd", "K243", "under tower"),
    ("Ko", "X106", "under basket"),
    ("KoS", "X109", "under call box"),
    ("Kg", "D07", "under pair"),
    ("Kg", "D07", "under red baskets"),
    ("Kg", "D08", "under red pair"),
    ("Kg", "D15", "under steel bin"),
    ("Kg", "D16", "under steel bins"),
    ("K9", "908", "under goods"),
    ("K9", "911", "under low goods"),
    ("K9", "916", "under low goods"),
    ("K9", "922", "under low goods"),
    ("K9", "922", "under cart"),
    ("K9", "925", "under goods"),
    ("K9", "929", "under goods"),
];
