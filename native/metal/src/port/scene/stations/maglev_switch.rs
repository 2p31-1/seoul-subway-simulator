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
/// Steel moving beams with chevron plates on a concrete deck, the curved way
/// from one track to the other, and the signals at the open end.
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
        // The curved way over to the other track. The real beams bend to one side
        // or the other: both ways are shown at once, as at a crossover of rails.
        let m = (p + q) / 2.;
        let lean = |d: f64| {
            let e = js::min(1., js::max(0., (d - p - 2.) / (q - p - 4.)));
            gap(d) * e * e * (3. - 2. * e)
        };
        let turn = |d: f64| js::atan(lean(d + 0.5) - lean(d - 0.5));
        let curved = || Sweep { shift: Some(&lean), ..Default::default() };
        for s in [-1., 1.] {
            b.sweep_with(Mat::STEEL, u, v, &[P(s * 1.06, -1.05), P(s * 1.06, -0.23)], 0x9aa6ae, 1.8, 1.5, curved());
        }
        b.sweep_with(Mat::BASE, u, v, &[P(-0.2, -0.13), P(0.2, -0.13)], 0xdfe3e4, 1.8, 1.5, curved());
        for d in js::upto(js::ceil(u / 0.75) * 0.75 + 0.375, v, 0.75) {
            for s in [-1., 1.] {
                b.box_r(Mat::STEEL, d, lean(d) + s * 0.41, -0.185, 0.6, 0.05, 0.2, 0x6c7a84, s * 0.62 - turn(d), 0., 0.);
            }
        }
        for d in js::upto(js::ceil(u / 6.) * 6. + 3., v, 6.) {
            b.box_(Mat::BASE, d, lean(d), -1.45, 1.9, 0.5, 0.7, 0x6e7274);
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
