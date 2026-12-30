//! Screen doors of the underground stations of Lines 1 and 2, from platform
//! photographs of 2019 to 2025. The fixed panes take turns: lit advertisements,
//! the white map of the network over a red bar, and dark glass. Read at Seoul
//! Station, Jamsil, Gangnam, Sadang, Sindorim and Hongik University. That the
//! other stations have the same order is an estimate.
//!
//! Lines 3 and 4 have fewer advertisements and no red bar. Their notices and
//! frames are read at Myeong-dong, Express Bus Terminal, Seoul National
//! University of Education and Jongno 3-ga. Lines 7 and 8 have a few posters
//! too: seen at Konkuk University, Express Bus Terminal, Gasan Digital Complex
//! and Jamsil, estimated elsewhere.
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, HALF, WHITE};
use crate::scene::nine_signs::network;
use crate::scene::stations::line2_campus::print;

/// Red push bar of the fixed panes.
pub const PUSH_BAR: u32 = 0x933a37;

pub fn metro_doors(line: &str, stop: &str, outside: bool) -> bool {
    if WEB_LOOK || outside {
        return false;
    }
    match line {
        "K1" | "K1S" | "K1D" => ("128"..="133").contains(&stop) && stop.len() == 3,
        // Hanyang University has doors of its own.
        "K2" | "K2S" => stop != "209",
        _ => false,
    }
}

/// Underground stations of Seoul Metro on Lines 3 and 4. KORAIL runs the rest.
pub fn older_doors(line: &str, stop: &str, outside: bool, korail: bool) -> bool {
    !WEB_LOOK && !outside && !korail && stop.len() == 3 && (line == "K3" || line == "K4" && stop > "409")
}

/// Underground stations of Seoul Metro on Lines 7 and 8. Those of Bucheon and
/// Incheon, and of the Byeollae extension, are not among the photographs.
pub fn later_doors(line: &str, stop: &str, outside: bool) -> bool {
    !WEB_LOOK && !outside && stop.len() == 3 && (line == "K7" && stop <= "750" || line == "K8" && stop >= "810")
}

/// What hangs on the fixed pane before the door `i`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pane {
    Clear,
    Poster,
    Map,
}
pub fn pane(i: usize, metro: bool, older: bool, later: bool) -> Pane {
    match i % 4 {
        0 | 2 if metro => Pane::Poster,
        1 if metro => Pane::Map,
        1 if older || later => Pane::Poster,
        3 if older && i % 8 == 3 => Pane::Map,
        _ => Pane::Clear,
    }
}

/// Lit advertisement of Lines 7 and 8 before the door whose opening starts at
/// `door`. It hangs from the lintel almost to the floor in a slim white frame
/// and ends at the door post (5507, 5491, 5582, 21395). The opened leaf slides
/// behind it.
pub fn door_ad(b: &Batch, print: Mat, door: f64, gap: f64, x: f64, s: f64, f: f64) {
    let h = 1.96;
    let w = js::min(h, gap - 0.26);
    let (d, y) = (door - 0.13 - w / 2., f + 0.24 + h / 2.);
    b.box_(Mat::PAINT, d, x + s * 0.091, y, 0.122, h, w, 0xe6e8e7);
    b.box_(Mat::STRIP, d, x + s * 0.153, y, 0.004, h - 0.09, w - 0.09, 0xf3f5f4);
    b.face(print, d, x + s * 0.157, y, w - 0.1, w - 0.1, s * HALF, WHITE, 0.);
}

/// Map of the network on the upper part of a fixed pane.
pub fn map_board(b: &Batch, d: f64, x: f64, s: f64, f: f64, w: f64) {
    let map = print(b, "metro-map", 512., 384., |p, _, _| network(p));
    let h = w * 0.75;
    b.box_(Mat::PAINT, d, x, f + 1.12 + h / 2., 0.02, h + 0.03, w + 0.03, 0xd9dcdb);
    b.face(map, d, x + s * (0.0115 + b.print_gap(d)), f + 1.12 + h / 2., w, h, s * HALF, WHITE, 0.);
}
