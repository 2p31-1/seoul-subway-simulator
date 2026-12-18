//! src/train/korail-seats.ts
// KORAIL's May 2022 renewal order, 450 → 480 mm
// https://info.korail.com/info/selectBbsNttView.do?bbsNo=199&key=911&nttNo=15924
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bench {
    pub count: f64,
    pub pitch: f64,
}
const ORIGINAL: Bench = Bench { count: 7., pitch: 0.45 };
const RENEWED: Bench = Bench { count: 6., pitch: 0.48 };

/// Long seats between doors. The end bays have three places in both fleets.
pub fn korail_bench(number: &str) -> Bench {
    if number == "312025" { RENEWED } else { ORIGINAL }
}
