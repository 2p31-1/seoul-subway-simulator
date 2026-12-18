//! src/seoul/terminal.ts
use super::changeover::Signal;
use crate::course::Course;

/// Only the inbound platforms at Jangam and the two Incheon termini.
pub fn terminal_system(c: &Course) -> Option<Signal> {
    let code = c.stations.last()?.stop.code.as_str();
    match (c.line.code.as_str(), code, c.dir == 1.) {
        ("K7", "709", false) => Some(Signal::Atc),
        ("K1", "161", true) | ("Kd", "K272", true) => Some(Signal::Ats),
        _ => None,
    }
}
