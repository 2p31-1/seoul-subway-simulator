//! Screen doors of the underground stations of Lines 1 and 2, from platform
//! photographs of 2019 to 2025. The fixed panes take turns: lit advertisements,
//! the white map of the network over a red bar, and dark glass. Read at Seoul
//! Station, Jamsil, Gangnam, Sadang, Sindorim and Hongik University. That the
//! other stations have the same order is an estimate.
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

/// Map of the network on the upper part of a fixed pane.
pub fn map_board(b: &Batch, d: f64, x: f64, s: f64, f: f64, w: f64) {
    let map = print(b, "metro-map", 512., 384., |p, _, _| network(p));
    let h = w * 0.75;
    b.box_(Mat::PAINT, d, x, f + 1.12 + h / 2., 0.02, h + 0.03, w + 0.03, 0xd9dcdb);
    b.face(map, d, x + s * 0.0115, f + 1.12 + h / 2., w, h, s * HALF, WHITE, 0.);
}
