//! src/scene/stations/maglev-switch.ts
use crate::course::Course;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, P, Sweep};
use crate::scene::way::gap_at;

/// Crossovers of the airport maglev: before Long Term Parking on the terminal
/// side and before Paradise City on the Water Park side. Cab frames 55568 to
/// 55572, 8850, 55705 and 55706. Lengths and distances are estimates.
const SITES: [(&str, f64); 2] = [("102", -1.), ("104", 1.)];
const NEAR: f64 = 36.;
const FAR: f64 = 78.;
pub fn maglev_switches(c: &Course) -> Vec<[f64; 2]> {
    let at = |&(code, way): &(&'static str, f64)| {
        c.stations
            .iter()
            .filter(move |s| s.stop.code == code)
            .map(move |s| if way * c.dir > 0. { [s.d + NEAR, s.d + FAR] } else { [s.d - FAR, s.d - NEAR] })
    };
    SITES.iter().flat_map(at).collect()
}
/// Parts of a stretch which keep the ordinary walkway between the tracks.
pub fn clear_of_switch(c: &Course, a: f64, z: f64) -> Vec<[f64; 2]> {
    let mut out = vec![[a, z]];
    for [p, q] in maglev_switches(c) {
        out = out.into_iter().flat_map(|[u, v]| [[u, js::min(v, p)], [js::max(u, q), v]]).filter(|[u, v]| v - u > 0.05).collect();
    }
    out
}
/// Steel moving beams with chevron plates on a concrete deck, the spare beam
/// parked between the tracks, and the signals at the open end.
pub fn maglev_switch(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    for [p, q] in maglev_switches(c) {
        let u = js::max(a, p);
        let v = js::min(z, q);
        if v - u < 0.05 {
            continue;
        }
        let gap = |d: f64| gap_at(c, d);
        let mid = |d: f64| gap(d) / 2.;
        let wide = js::abs(gap((p + q) / 2.));
        b.sweep_with(
            Mat::CEMENT,
            u,
            v,
            &[P(-wide / 2. - 1.5, -1.9), P(-wide / 2. - 1.5, -1.72), P(wide / 2. + 1.5, -1.72), P(wide / 2. + 1.5, -1.9)],
            0xa8a59c,
            1.8,
            4.,
            Sweep { shift: Some(&mid), ..Default::default() },
        );
        let axes: [&dyn Fn(f64) -> f64; 2] = [&|_| 0., &gap];
        for axis in axes {
            for s in [-1., 1.] {
                b.sweep_with(
                    Mat::STEEL,
                    u,
                    v,
                    &[P(s * 1.075, -1.05), P(s * 1.075, -0.2)],
                    0x9aa6ae,
                    1.8,
                    4.,
                    Sweep { shift: Some(axis), ..Default::default() },
                );
            }
            for d in js::upto(js::ceil(u / 0.75) * 0.75, v, 0.75) {
                for s in [-1., 1.] {
                    b.box_r(Mat::STEEL, d, axis(d) + s * 0.41, -0.155, 0.6, 0.05, 0.2, 0x77858f, s * 0.62, 0., 0.);
                }
            }
            for d in js::upto(js::ceil(u / 6.) * 6., v, 6.) {
                b.box_(Mat::BASE, d, axis(d), -1.45, 1.5, 0.5, 0.5, 0x6e7274);
            }
        }
        // The spare beam rests askew in the middle.
        let m = (p + q) / 2.;
        let narrow = js::min(1.2, wide - 2.4);
        let turn = 0.028;
        if m >= a && m < z && narrow > 0.5 {
            let x = mid(m);
            b.box_r(Mat::STEEL, m, x, -0.75, narrow, 0.72, 13., 0xaeb5b8, turn, 0., 0.);
            b.box_r(Mat::BASE, m, x, -0.375, narrow * 0.62, 0.03, 12.8, 0x4c5459, turn, 0., 0.);
            b.box_r(Mat::BASE, m, x, -0.33, 0.2, 0.06, 12.8, 0xe3e7e8, turn, 0., 0.);
            for s in [-1., 1.] {
                b.box_(Mat::STEEL, m + s * 5., x, -1.42, narrow + 0.5, 0.6, 0.7, 0xc3c6c6);
            }
        }
        let end = if p + q > 2. * c.stations.iter().fold(f64::INFINITY, |n, s| if js::abs(s.d - m) < js::abs(n - m) { s.d } else { n }) {
            q
        } else {
            p
        };
        if end >= a && end < z {
            for s in [-1., 1.] {
                let x = mid(end) + s * 0.32;
                b.pole(Mat::STEEL, end, x, 0.1, 0.05, 3.3, 0xb8bcbe);
                b.box_(Mat::BASE, end, x, 1.95, 0.3, 0.5, 0.24, 0x1b1d1f);
                for k in [-1., 1.] {
                    b.box_(Mat::LAMP, end + k * 0.125, x, 1.9, 0.16, 0.16, 0.012, 0xe0322a);
                }
                b.box_(Mat::PAINT, end, x, 2.34, 0.3, 0.2, 0.04, 0xe9eae7);
            }
        }
    }
}
