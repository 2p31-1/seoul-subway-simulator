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
    /// The roads at the other faces of two islands: outside of the outer platform, and
    /// between the two roads. Metres from the road beside the outer platform.
    others: Option<[f64; 2]>,
}
const HUFS: Split = Split { pitch: 8.5, outer: 5.8, others: None };
/// Chuncheon has two islands and four roads. Trains arrive at platform 4 and leave from 2
/// (station guide and OSM 942194594, 942194597). The roads of 5 and 3 lie at -15.0 and
/// +4.4 m and that of 2 at +17.9 m beside the stop (OSM). They close up by up to 1.4 m
/// at the ends, where the platforms here stay straight. Widths follow from the roads.
const CHUNCHEON: Split = Split { pitch: 17.9, outer: 0., others: Some(CHUNCHEON_ROADS) };
pub const CHUNCHEON_ROADS: [f64; 2] = [-14.8, 4.4];
pub fn split_side(line: &str, code: &str) -> Option<&'static Split> {
    if code == "P140" && line.starts_with("Kf") {
        return Some(&CHUNCHEON);
    }
    (code == "122" && line.starts_with("K1")).then_some(&HUFS)
}
pub fn split_aprons(c: &Course, st: &Platform) -> Option<Vec<Apron>> {
    let plan = split_side(&c.line.code, &st.stop.code).filter(|_| !st.absent)?;
    let (e, gap) = (st.edge, plan.pitch);
    if let Some([beyond, between]) = plan.others {
        let [outer, inner] = [[beyond + e, -e], [between + e, gap - e]];
        // From the opposite road the same two islands lie the other way round.
        let [p, q] = if st.side > 0. { [inner, outer].map(|[l, r]| [gap - r, gap - l]) } else { [outer, inner] };
        return Some([p, q].map(|[left, right]| Apron { left, right, fence: 0. }).to_vec());
    }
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
