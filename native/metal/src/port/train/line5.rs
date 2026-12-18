//! `src/train/line5.ts`.
const CARS: [&str; 8] = ["5101", "5201", "5301", "5401", "5501", "5601", "5701", "5001"];

pub fn line_five_car(lead: &str, index: usize) -> &'static str {
    CARS[if lead == "5001" { 7 - index } else { index }]
}
/// `route` and `calls` are station names.
pub fn line_five_lead(route: &[&str], calls: &[&str], destination: &str) -> &'static str {
    let find = |name: Option<&str>| name.and_then(|n| route.iter().position(|s| *s == n)).map_or(-1, |i| i as i64);
    let first = find(calls.first().copied());
    let last = find(Some(calls.last().copied().filter(|n| !n.is_empty()).unwrap_or(destination)));
    if destination == "방화" || last >= 0 && first > last { "5001" } else { "5101" }
}
pub fn line_five_collector(lead: &str, index: usize) -> bool {
    matches!(line_five_car(lead, index), "5201" | "5601")
}

pub mod line_five_seats {
    pub const ORDINARY: u32 = 0xb67bc2;
    pub const PREGNANT: u32 = 0xe491ba;
    pub const ACCESSIBLE: u32 = 0x90c6da;
    pub const PRIORITY: u32 = 0xe5bf62;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub from: f64,
    pub to: f64,
    pub color: u32,
}

/// Seats of one bench between `a` and `b`. `side` defaults to 1 on the web.
pub fn line_five_bench(a: f64, b: f64, side: f64) -> Vec<Place> {
    use line_five_seats::*;
    let mid = (a + b) / 2.;
    // The four pale blue seats sit between two wider pink ones on ONE row.
    let (priority, accessible) = (b - a < 2., side == 1. && mid.abs() < 1.);
    let count = if priority { 3f64.min(((b - a) / 0.48).floor()) } else { 6. };
    let mut z = mid - 0.24 * count - (if accessible { 0.05 } else { 0. });
    let count = count.max(0.) as usize;
    (0..count)
        .map(|j| {
            let pink = accessible && (j == 0 || j == count - 1);
            let color = if priority {
                PRIORITY
            } else if pink {
                PREGNANT
            } else if accessible {
                ACCESSIBLE
            } else {
                ORDINARY
            };
            let from = z;
            z += if pink { 0.53 } else { 0.48 };
            Place { from, to: z, color }
        })
        .collect()
}
