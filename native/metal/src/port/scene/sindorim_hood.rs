//! src/scene/sindorim-hood.ts
//!
//! Between the Sindorim portal and the viaduct to Daerim the line climbs in
//! an open cutting. A steel lattice of slats stands on the wall beside the
//! Daerim-bound track and curves over that track only. A few pipe arches
//! carry on to the other wall. Cab footage gPu-4oOsXZc, 1788 to 1801 s.
//! Distances come from the time in the footage and the section from the
//! height of the train, so both are estimates.
use crate::course::Course;
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::{Batch, P, Sweep};
use crate::scene::way::gap_at;

const WALL: f64 = 2.6;
const FOOT: f64 = 4.;
const SPRING: f64 = 6.;
const CROWN: f64 = 8.5;
const EDGE: f64 = 0.6;
pub struct Hood {
    pub a: f64,
    pub z: f64,
    side: f64,
}
pub fn sindorim_hood(c: &Course) -> Option<Hood> {
    if c.line.code != "K2" {
        return None;
    }
    let name = |i: usize| c.stations.get(i).map(|s| s.stop.name.as_str());
    let ahead = |i: usize| i.checked_add_signed(-c.dir as isize);
    let from = c.stations.iter().enumerate().find(|&(i, s)| s.stop.name == "신도림" && ahead(i).and_then(name) == Some("대림"))?.1;
    let to = &c.stations[ahead(from.index)?];
    let at = |t: f64| from.d + (to.d - from.d) * t;
    let (u, v) = (at(0.172), at(0.302));
    Some(Hood { a: js::min(u, v), z: js::max(u, v), side: if c.dir < 0. { -1. } else { 1. } })
}
const SLAT: u32 = 0x8b9293;
const RIB: u32 = 0x767d7f;
pub fn draw_sindorim_hood(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let Some(hood) = sindorim_hood(c).filter(|h| z > h.a && a < h.z) else { return };
    let from = js::max(a, hood.a);
    let to = js::min(z, hood.z);
    let s = hood.side;
    let mid = |d: f64| gap_at(c, d) / 2.;
    let w = mid((from + to) / 2.) + WALL;
    // The two roads draw apart within a section, and the walls with them.
    let wide = |d: f64| if crate::seoul::map::on(&c.line.code) { (mid(d) + WALL) / w } else { 1. };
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
