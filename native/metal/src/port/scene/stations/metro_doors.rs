//! Screen doors of the underground stations of Lines 1 and 2, from platform
//! photographs of 2019 to 2025. The fixed panes take turns: lit advertisements,
//! the white map of the network over a red bar, and dark glass. Read at Seoul
//! Station, Jamsil, Gangnam, Sadang, Sindorim and Hongik University. That the
//! other stations have the same order is an estimate.
//!
//! Lines 3 and 4 have fewer advertisements and no red bar. Their notices and
//! frames are read at Myeong-dong, Express Bus Terminal, Seoul National
//! University of Education and Jongno 3-ga, those of Jamsil on Line 8 and
//! Express Bus Terminal on Line 7 at the stations themselves.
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

/// What hangs on the fixed pane before the door `i`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pane {
    Clear,
    Poster,
    Map,
}
pub fn pane(line: &str, stop: &str, i: usize, metro: bool, older: bool) -> Pane {
    let sparse = older || !WEB_LOOK && matches!((line, stop), ("K7", "734") | ("K8", "814"));
    match i % 4 {
        0 | 2 if metro => Pane::Poster,
        1 if metro => Pane::Map,
        1 if sparse => Pane::Poster,
        3 if older && i % 8 == 3 => Pane::Map,
        _ => Pane::Clear,
    }
}

/// Map of the network on the upper part of a fixed pane.
pub fn map_board(b: &Batch, d: f64, x: f64, s: f64, f: f64, w: f64) {
    let map = print(b, "metro-map", 512., 384., |p, _, _| network(p));
    let h = w * 0.75;
    b.box_(Mat::PAINT, d, x, f + 1.12 + h / 2., 0.02, h + 0.03, w + 0.03, 0xd9dcdb);
    b.face(map, d, x + s * 0.0115, f + 1.12 + h / 2., w, h, s * HALF, WHITE, 0.);
}
