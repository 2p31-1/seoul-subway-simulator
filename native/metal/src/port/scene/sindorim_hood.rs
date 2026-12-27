//! src/scene/sindorim-hood.ts
//!
//! Between the Sindorim portal and the viaduct to Daerim the line climbs in
//! an open cutting. A steel lattice of slats stands on the wall beside the
//! Daerim-bound track and curves over that track only. A few pipe arches
//! carry on to the other wall. Cab footage gPu-4oOsXZc, 1788 to 1801 s.
//! Distances come from the time in the footage and the section from the
//! height of the train, so both are estimates.
//! A low brown wall runs between the two tracks under the lattice (1794 to
//! 1801 s); its height, posts and start are estimates too.
use crate::course::Course;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, P, Sweep};
use crate::scene::way::{gap_at, interval};

const WALL: f64 = 2.6;
const FOOT: f64 = 4.;
const SPRING: f64 = 6.;
const CROWN: f64 = 8.5;
const EDGE: f64 = 0.6;
/// From Sindorim to Daerim as one, the hood and the wall between the tracks.
const HOOD: [f64; 2] = [0.172, 0.302];
const DIVIDER: [f64; 2] = [0.22, 0.302];
/// The top of that wall above the rails.
const TOP: f64 = 0.6;
pub struct Hood {
    pub a: f64,
    pub z: f64,
    side: f64,
}
pub fn sindorim_hood(c: &Course) -> Option<Hood> {
    let [a, z] = stretch(c, HOOD)?;
    Some(Hood { a, z, side: if c.dir < 0. { -1. } else { 1. } })
}
/// Distances along `c` of two fractions of the way from Sindorim to Daerim.
fn stretch(c: &Course, [p, q]: [f64; 2]) -> Option<[f64; 2]> {
    if c.line.code != "K2" {
        return None;
    }
    let name = |i: usize| c.stations.get(i).map(|s| s.stop.name.as_str());
    let ahead = |i: usize| i.checked_add_signed(-c.dir as isize);
    let from = c.stations.iter().enumerate().find(|&(i, s)| s.stop.name == "신도림" && ahead(i).and_then(name) == Some("대림"))?.1;
    let to = &c.stations[ahead(from.index)?];
    let at = |t: f64| from.d + (to.d - from.d) * t;
    let (u, v) = (at(p), at(q));
    Some([js::min(u, v), js::max(u, v)])
}
/// The wall between the two tracks, none where the web is compared.
fn draw_divider(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let Some([from, to]) = stretch(c, DIVIDER).filter(|_| !WEB_LOOK) else { return };
    let (a, z) = (js::max(a, from), js::min(z, to));
    if z - a < 0.1 {
        return;
    }
    let mid = |d: f64| gap_at(c, d) / 2.;
    let line = [
        P(-0.05, -0.6),
        P(-0.05, TOP - 0.06),
        P(-0.13, TOP - 0.06),
        P(-0.13, TOP),
        P(0.13, TOP),
        P(0.13, TOP - 0.06),
        P(0.05, TOP - 0.06),
        P(0.05, -0.6),
    ];
    b.sweep_with(Mat::PAINT, a, z, &line, 0x8c5a30, 2., 2.5, Sweep { shift: Some(&mid), ..Default::default() });
    interval(a, z, 2.5, &mut |d, _| b.box_(Mat::PAINT, d, mid(d), (TOP - 0.66) / 2., 0.16, TOP + 0.54, 0.1, 0x553a2a), 0.);
}
const SLAT: u32 = 0x8b9293;
const RIB: u32 = 0x767d7f;
pub fn draw_sindorim_hood(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let Some(hood) = sindorim_hood(c).filter(|h| z > h.a && a < h.z) else { return };
    let from = js::max(a, hood.a);
    let to = js::min(z, hood.z);
    draw_divider(b, a, z);
    let s = hood.side;
    let mid = |d: f64| gap_at(c, d) / 2.;
    let w = mid((from + to) / 2.) + WALL;
    // The two roads draw apart within a section, and the walls with them.
    let wide = |d: f64| if c.line.shared { (mid(d) + WALL) / w } else { 1. };
    // From the top of the straight part to the free edge over the track.
    let curve = |t: f64| [EDGE + (w - EDGE) * js::cos(t * PI / 2.), SPRING + (CROWN - SPRING) * js::sin(t * PI / 2.)];
    for y in js::upto(FOOT, SPRING, 0.42) {
        b.sweep_with(
            Mat::STEEL,
            from,
            to,
            &[P(s * w, y), P(s * w, y + 0.27)],
            SLAT,
            1.,
            6.,
            Sweep { shift: Some(&mid), stretch: Some(&wide), ..Default::default() },
        );
    }
    for i in js::range(0., 13.) {
        let p = curve(i / 13.);
        let q = curve((i + 0.62) / 13.);
        b.sweep_with(
            Mat::STEEL,
            from,
            to,
            &[P(s * p[0], p[1]), P(s * q[0], q[1])],
            SLAT,
            1.,
            6.,
            Sweep { shift: Some(&mid), stretch: Some(&wide), ..Default::default() },
        );
    }
    for i in js::range(js::ceil((from - hood.a) / 2.5), f64::INFINITY) {
        if hood.a + i * 2.5 >= to {
            break;
        }
        let d = hood.a + i * 2.5;
        let (x, k) = (mid(d), wide(d));
        b.box_(Mat::STEEL, d, x + s * (w * k + 0.05), (FOOT + SPRING) / 2., 0.1, SPRING - FOOT, 0.1, RIB);
        for j in js::range(0., 4.) {
            let p = curve(j / 4.);
            let q = curve((j + 1.) / 4.);
            b.rod(Mat::STEEL, b.coord(d, x + s * p[0] * k, p[1] + 0.05), b.coord(d, x + s * q[0] * k, q[1] + 0.05), 0.04, RIB, 0.08);
        }
        if i % 18. != 9. {
            continue;
        }
        // Pipe arch on to the opposite wall.
        for j in js::range(0., 5.) {
            let at = |n: f64| {
                let [u, v] = curve(1. - n / 5.);
                b.coord(d, x - s * u * k + (if n != 0. { 0. } else { 2. * s * EDGE * k }), v)
            };
            b.rod(Mat::STEEL, at(j), at(j + 1.), 0.15, 0xa3a9aa, 0.);
        }
        b.box_(Mat::STEEL, d, x - s * w * k, (FOOT + SPRING) / 2., 0.3, SPRING - FOOT, 0.3, 0xa3a9aa);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;

    /// Under the lattice both ways, with room for a car on either side.
    #[test]
    fn the_wall_stands_between_the_tracks_under_the_hood() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { db.route("K2").stops.len() - 1 };
            let (plan, tracks) = departure(&db, "K2", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let hood = sindorim_hood(&c).unwrap();
            let [a, z] = stretch(&c, DIVIDER).unwrap();
            assert!(a >= hood.a - 0.01 && z <= hood.z + 0.01 && z - a > 50., "{a} {z}");
            for i in 0..=20 {
                let d = a + (z - a) * f64::from(i) / 20.;
                assert!(gap_at(&c, d).abs() / 2. > 1.75, "{d} {}", gap_at(&c, d));
            }
        }
    }
}
