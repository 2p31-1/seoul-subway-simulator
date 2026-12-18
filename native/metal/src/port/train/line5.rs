//! src/train/line5.ts. Woojin set 501. Car order is defined from the Hanam /
//! Macheon end. See Seoul's 2022 introduction photos and seat layout:
//! https://mediahub.seoul.go.kr/archives/2003699
use super::util::{count, rgb};
use crate::js;

const CARS: [&str; 8] = ["5101", "5201", "5301", "5401", "5501", "5601", "5701", "5001"];
pub fn line_five_car(lead: &str, index: f64) -> &'static str {
    CARS[if lead == "5001" { 7. - index } else { index } as usize]
}
/// Places of the first and the last call on the route, -1 when absent.
pub(super) fn ends(route: &[&str], calls: &[&str], destination: &str) -> [i64; 2] {
    let find = |name: Option<&str>| route.iter().position(|s| Some(*s) == name).map_or(-1, |i| i as i64);
    let last = calls.last().copied().filter(|name| !name.is_empty()).unwrap_or(destination);
    [find(calls.first().copied()), find(Some(last))]
}
/// `route` and `calls` are station names.
pub fn line_five_lead(route: &[&str], calls: &[&str], destination: &str) -> &'static str {
    let [first, last] = ends(route, calls, destination);
    if destination == "방화" || last >= 0 && first > last { "5001" } else { "5101" }
}
pub fn line_five_collector(lead: &str, index: f64) -> bool {
    matches!(line_five_car(lead, index), "5201" | "5601")
}

pub mod line_five_seats {
    use super::rgb;
    pub const ORDINARY: f64 = rgb(0xb67bc2);
    pub const PREGNANT: f64 = rgb(0xe491ba);
    pub const ACCESSIBLE: f64 = rgb(0x90c6da);
    pub const PRIORITY: f64 = rgb(0xe5bf62);
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub from: f64,
    pub to: f64,
    pub color: f64,
}
/// `side` is 1 by default.
pub fn line_five_bench(a: f64, b: f64, side: f64) -> Vec<Place> {
    let mid = (a + b) / 2.;
    // The four pale blue seats sit between two wider pink ones on ONE row.
    // https://mediahub.seoul.go.kr/archives/2003699
    // https://news.seoul.go.kr/traffic/archives/27958
    let priority = b - a < 2.;
    let accessible = side == 1. && js::abs(mid) < 1.;
    let places = if priority { js::min(3., js::floor((b - a) / 0.48)) } else { 6. };
    let mut z = mid - 0.24 * places - if accessible { 0.05 } else { 0. };
    count(0., places)
        .map(|j| {
            let pink = accessible && (j == 0. || j == places - 1.);
            let color = if priority {
                line_five_seats::PRIORITY
            } else if pink {
                line_five_seats::PREGNANT
            } else if accessible {
                line_five_seats::ACCESSIBLE
            } else {
                line_five_seats::ORDINARY
            };
            let from = z;
            z += if pink { 0.53 } else { 0.48 };
            Place { from, to: z, color }
        })
        .collect()
}
