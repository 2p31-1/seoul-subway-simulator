//! The flights of Gayang rise through the roof of the platforms to a landing.
//! Those at both ends start on the platform and rise beyond it, where the
//! lining of the tunnel lies over them. The width and the depth of the landing
//! are estimates.
use crate::course::Course;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::gayang::gayang_aprons;
use crate::scene::geometry::{Batch, P, ProfilePoint};
use crate::scene::way::{gap_at, siding_at};

/// From the middle of the station to the foot of the flights at its ends, and
/// of the one in between.
pub const ENDS: f64 = 80.8;
pub const MIDDLE: f64 = 24.;
/// Metres from the foot of a flight: where its opening starts, where the last
/// tread ends and where the landing does.
pub const END_OPEN: f64 = 2.6;
// Opening estimated from headroom. At the lower ceiling over
// the middle flight, open at the first panel joint. Even allowing 6 cm of
// wall, 22 cm of body, 28 cm of sole and 18 cm of travel, the sixth tread
// still has 3.12 - 6 * 0.162 = 2.148 m above it.
pub const MIDDLE_OPEN: f64 = if WEB_LOOK { END_OPEN } else { 1. };
const HEAD: f64 = 29. * 0.293;
const BACK: f64 = HEAD + 2.4;
const HALF: f64 = 1.12;

/// An opening for a flight: its stretch of the line and its sides.
#[derive(Clone, Copy, Debug)]
pub struct Shaft {
    pub a: f64,
    pub z: f64,
    pub left: f64,
    pub right: f64,
}
pub fn shaft(d: f64, x: f64, dir: f64, open: f64) -> Shaft {
    let [p, q] = [open, BACK].map(|u| d + dir * u);
    Shaft { a: js::min(p, q), z: js::max(p, q), left: x - HALF, right: x + HALF }
}
/// Those through the lining of the tunnel between `a` and `z`.
pub fn end_shafts(c: &Course, a: f64, z: f64) -> Vec<Shaft> {
    if WEB_LOOK || !c.line.code.starts_with("K9") {
        return vec![];
    }
    let Some(st) = c.stations.iter().find(|st| st.stop.code == "907") else { return vec![] };
    let islands = gayang_aprons(st, gap_at(c, st.d), siding_at(c, st.d));
    let mut all: Vec<_> = islands.iter().flat_map(|p| [-1., 1.].map(|s| shaft(st.d + s * ENDS, (p.left + p.right) / 2., s, END_OPEN))).collect();
    all.retain(|s| s.a < z && s.z > a);
    all.sort_by(|p, q| p.left.total_cmp(&q.left));
    all
}
/// Calls `lay` with each stretch between `a` and `z` and the shafts across it.
pub fn stretches(shafts: &[Shaft], a: f64, z: f64, mut lay: impl FnMut(f64, f64, &[Shaft])) {
    let mut marks: Vec<_> = shafts.iter().flat_map(|s| [s.a, s.z]).filter(|&d| d > a && d < z).chain([a, z]).collect();
    marks.sort_by(f64::total_cmp);
    for w in marks.windows(2).filter(|w| w[1] - w[0] > 0.001) {
        let d = (w[0] + w[1]) / 2.;
        let across: Vec<_> = shafts.iter().copied().filter(|s| s.a < d && s.z > d).collect();
        lay(w[0], w[1], &across);
    }
}
/// What is left of `from..to` across the line beside the shafts.
pub fn beside(shafts: &[Shaft], from: f64, to: f64) -> Vec<[f64; 2]> {
    let mut out = vec![];
    let mut x = from;
    for s in shafts {
        out.push([x, s.left]);
        x = s.right;
    }
    out.push([x, to]);
    out.retain(|[l, r]| r - l > 0.01);
    out
}
/// The box lining in parts, open where the shafts pass its flat roof. `across`
/// turns a place beside the line into one of the profile.
pub fn pierced(profile: &[ProfilePoint], shafts: &[Shaft], across: impl Fn(f64) -> f64) -> Vec<Vec<ProfilePoint>> {
    let half = profile.len() / 2;
    let [_, roof, light] = profile[half];
    let mut parts = vec![];
    let mut part = profile[..half].to_vec();
    for s in shafts {
        part.push([across(s.left), roof, light]);
        parts.push(part);
        part = vec![[across(s.right), roof, light]];
    }
    part.extend(&profile[half..]);
    parts.push(part);
    parts
}
/// The walls round a flight above `low`, its landing and a lit ceiling.
pub fn landing(b: &Batch, d: f64, x: f64, dir: f64, f: f64, low: f64, open: f64) {
    if WEB_LOOK {
        return;
    }
    let Shaft { a, z, left, right } = shaft(d, x, dir, open);
    let floor = f + 29. * 0.162;
    let top = floor + 2.6;
    let (wide, long, tall) = (right - left, z - a, top - low);
    for q in [left + 0.03, right - 0.03] {
        b.box_(Mat::LIGHT, (a + z) / 2., q, low + tall / 2., 0.06, tall, long, 0xb9b8b1);
    }
    b.box_(Mat::LIGHT, d + dir * (open + 0.03), x, low + tall / 2., wide, tall, 0.06, 0xa9a8a2);
    b.box_(Mat::LIGHT, d + dir * (BACK - 0.03), x, (floor + top) / 2. - 0.06, wide, top - floor + 0.12, 0.06, 0xc3c2bb);
    b.box_(Mat::GRANITE, d + dir * (HEAD + BACK) / 2., x, floor - 0.06, wide, 0.12, BACK - HEAD, 0xd2d5d0);
    b.box_(Mat::BUMPS, d + dir * (HEAD + 0.45), x, floor + 0.007, 1.57, 0.014, 0.3, 0xffffff);
    b.sweep(Mat::LIGHT, a, z, &[P(left, top), P(right, top)], 0xc9c8c1, 1., 3.2);
    for u in js::upto(END_OPEN + 1.4, BACK - 0.5, 2.6) {
        b.box_(Mat::LAMP, d + dir * u, x, top - 0.03, 1.2, 0.03, 0.2, 0xe8f0ff);
    }
}
