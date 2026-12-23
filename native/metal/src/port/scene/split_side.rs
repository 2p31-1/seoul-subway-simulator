//! `src/scene/split-side.ts`.
use super::open_station::Apron;
use crate::course::{Course, Platform};

// Hankuk University of Foreign Studies began as one island. Platform 1 was
// added outside the road for Sinimun, and that face of the island was closed
// with a railing (#26741, #18611, #790). Trains for Hoegi still use the other
// face (#4482). OSM draws the two roads 8.5 m apart along the platforms.
pub struct Split {
    /// Between the two roads along the platforms.
    pub pitch: f64,
    /// Width of the outer platform.
    outer: f64,
}
const HUFS: Split = Split { pitch: 8.5, outer: 5.8 };
pub fn split_side(line: &str, code: &str) -> Option<&'static Split> {
    (code == "122" && line.starts_with("K1")).then_some(&HUFS)
}
pub fn split_aprons(c: &Course, st: &Platform) -> Option<Vec<Apron>> {
    let plan = split_side(&c.line.code, &st.stop.code).filter(|_| !st.absent)?;
    let (e, gap) = (st.edge, plan.pitch);
    Some(if st.side > 0. {
        vec![Apron { left: e, right: gap - e, fence: 1. }, Apron { left: gap + e, right: gap + e + plan.outer, fence: 1. }]
    } else {
        vec![Apron { left: -e - plan.outer, right: -e, fence: -1. }, Apron { left: e, right: gap - e, fence: -1. }]
    })
}
/// The closed face of the island, not the outer edge of the other platform.
pub fn closed_face(line: &str, code: &str, x: f64) -> bool {
    split_side(line, code).is_some_and(|plan| x > 0. && x < plan.pitch)
}
