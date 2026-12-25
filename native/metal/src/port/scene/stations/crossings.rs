//! src/scene/stations/crossings.ts
use crate::course::Platform;
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use super::landing::{FLOOR, Landing, walls};
use crate::scene::geometry::*;

const DANGSAN_SKYLIGHT: Mat = mat("dangsan-skylight");
const ROOF_DECK: Mat = mat("roof-deck");

// Structures over the tracks of the Gyeongchun Line, read off cab views of a
// Seoul-bound train (docs/seoul-station-survey.md). The bay they stand in
// comes from the stairs, and lengths and heights are estimates made against
// the screen doors.
const BUILT: [&str; 5] = ["K119", "K121", "P129", "P132", "P135"];
pub fn has_crossing(line: &str, code: &str) -> bool {
    BUILT.contains(&code) && (line.starts_with("Kf") || line == "Kc" && code.starts_with('K'))
}
/// `sides` are the outer edges of the platforms, `ends` their two ends and
/// `stairs` the middles of the stairs up.
#[allow(clippy::too_many_arguments)]
pub fn station_crossing(b: &Batch, st: &Platform, sides: [f64; 2], ends: [f64; 2], hall: f64, access: f64, f: f64, stairs: Vec<f64>) {
    let [lo, hi] = sides;
    let [a, z] = ends;
    let code = &*st.stop.code;
    let mid = (lo + hi) / 2.;
    let span = hi - lo;
    // Beside the train, sides swap with the direction of travel.
    let east = if b.course.dir < 0. { 1. } else { -1. };
    // Distances grow along the course, so Seoul lies behind an outbound train.
    let seoul = -b.course.dir;
    let pane = |d: f64, x: f64, y: f64, w: f64, h: f64, color: u32| b.box_(Mat::GLASS, d, x, y, w, h, 0.08, color);
    if code == "K119" {
        // Jungnang: a glazed vault over all four tracks, crossed by a gallery,
        // with a wheel window in either side wall.
        let from = access + seoul * 5.95;
        let to = access - seoul * 5.95;
        let deck = from - seoul * 3.9;
        let arch = [(-5.95, 8.62), (-5.25, 10.7), (-3.35, 12.2), (0., 12.75), (3.35, 12.2), (5.25, 10.7), (5.95, 8.62)]
            .map(|(q, y)| [access + q, y]);
        b.box_(Mat::CEMENT, from - seoul * 1.95, mid, 8.02, span, 1.15, 3.9, 0x9b968c);
        for y in [7.4, 8.66] {
            b.box_(Mat::PAINT, deck - seoul * 0.05, mid, y, span, 0.16, 0.2, 0xd3d7d0);
        }
        let n = js::round(span / 3.1);
        for pair in arch.windows(2) {
            let [d, y] = pair[0];
            let [e, h] = pair[1];
            for [l, r] in [[lo, hi], [hi, lo]] {
                b.quad(DANGSAN_SKYLIGHT, b.coord(d, l, y), b.coord(d, r, y), b.coord(e, r, h), b.coord(e, l, h), 0x9fdcd6, 1.);
            }
            for i in js::range_to(0., n) {
                let x = lo + span * i / n;
                b.rod(Mat::PAINT, b.coord(d, x, y - 0.04), b.coord(e, x, h - 0.04), 0.05, 0xcfd8d2, 0.1);
            }
            b.rod(Mat::PAINT, b.coord(d, lo, y), b.coord(d, hi, y), 0.05, 0xcfd8d2, 0.08);
        }
        for d in [from, to] {
            b.rod(Mat::PAINT, b.coord(d, lo, 8.62), b.coord(d, hi, 8.62), 0.09, 0xcfd8d2, 0.18);
        }
        for x in [lo, hi] {
            let s = if x == lo { 1. } else { -1. };
            let o = x + s * 0.12;
            let y = 8.5;
            let r = 2.75;
            b.box_(Mat::BASE, access, x, 5.6, 0.2, 0.5, 11.9, 0xd8d2bb);
            // Wall round the wheel, cut into sixteen steps.
            let rim = |t: f64, q: f64| b.coord(access + q * js::cos(t), x, y + q * js::sin(t));
            let edge = |t: f64| {
                let c = js::abs(js::cos(t));
                let v = js::sin(t);
                let k = js::min(5.95 / (c + 1e-6), (if v > 0. { 2.4 + 1.75 * (1. - c * c) } else { 2.9 }) / (js::abs(v) + 1e-6));
                js::max(r, k)
            };
            for i in js::range(0., 16.) {
                let t = i * PI / 8.;
                let u = t + PI / 8.;
                let q = [rim(t, r), rim(u, r), rim(u, edge(u)), rim(t, edge(t))];
                b.quad(Mat::BASE, q[0], q[1], q[2], q[3], 0xd8d2bb, 2.);
                b.quad(Mat::BASE, q[3], q[2], q[1], q[0], 0xd8d2bb, 2.);
                let g = [rim(t, 0.), rim(t, r), rim(u, r), rim(u, 0.)];
                b.quad(DANGSAN_SKYLIGHT, g[0], g[1], g[2], g[3], 0xb4e6e0, 1.);
                b.quad(DANGSAN_SKYLIGHT, g[3], g[2], g[1], g[0], 0xb4e6e0, 1.);
                let p = |w: f64, q: f64| b.coord(access + q * js::cos(w), o, y + q * js::sin(w));
                b.rod(Mat::PAINT, p(t, r), p(u, r), 0.12, 0xe4e6df, 0.2);
                b.rod(Mat::PAINT, p(t, 1.05), p(u, 1.05), 0.05, 0xe4e6df, 0.1);
                if i % 2. == 0. {
                    b.rod(Mat::PAINT, p(t, 1.05), p(t, r), 0.05, 0xe4e6df, 0.1);
                }
            }
        }
        return;
    }
    if code == "K121" {
        // Mangu: two rows of windows in a white hall, against a taller block.
        let room = Landing {
            d: [hall - 6.65, hall + 6.65],
            x: [lo - 0.8, hi + 0.8],
            under: 7.17,
            floor: FLOOR,
            stairs,
            open: [st.d - 1.25, st.d + 6.62],
        };
        room.build(b, 0x57564f, [0.45, 0.2]);
        let band = [[lo + 0.3, hi - 0.3], [8.93, 9.97]];
        walls(b, Mat::BASE, hall, mid, 10.75, span + 2., 6.2, 13.7, [0xe3e4e0; 2], &[band]);
        b.box_(Mat::BASE, hall, mid, 14.05, span + 3., 0.34, 15., 0xeceeea);
        for s in [-1., 1.] {
            let d = hall + s * 6.87;
            let n = js::round(span / 2.7);
            for [y, h] in [[9.45, 1.05], [12.1, 1.85]] {
                pane(d + s * 0.06, mid, y, span - 0.6, h, 0x3f747c);
                b.box_(Mat::STEEL, d + s * 0.11, mid, y + h * 0.16, span - 0.6, 0.06, 0.08, 0xc9d2d2);
                for i in js::range_to(0., n) {
                    b.box_(Mat::BASE, d + s * 0.02, lo + 0.3 + (span - 0.6) * i / n, y, 0.34, h + 0.04, 0.3, 0xe3e4e0);
                }
            }
            for x in [lo - 0.5, hi + 0.5] {
                b.box_(Mat::CEMENT, hall + s * 5.6, x, 3.6, 0.6, 7.2, 0.8, 0xb9b8b2);
            }
        }
        let x = (if east > 0. { hi } else { lo }) + east * 2.6;
        b.box_(Mat::BASE, hall + seoul * 2.5, x, 12.6, 5.4, 10.8, 19., 0xe6e7e3);
        for s in [-1., 1.] {
            for y in [10.4, 14.6] {
                b.box_(Mat::GLASS, hall + seoul * 2.5 + s * 9.52, x - east * 1.1, y, 0.9, 1.3, 0.08, 0x46585f);
            }
        }
        return;
    }
    if code == "P129" {
        // Cheonmasan: a teal passage between white eaves.
        // The stairs pass under its front wall, so the slab is open up to there.
        let room = Landing {
            d: [hall - 4.1, hall + 4.1],
            x: [lo - 1.3, hi + 1.3],
            under: 6.55, floor: FLOOR,
            stairs,
            open: [st.d - 1.25, st.d + 6.62],
        };
        room.build(b, 0x8e8f8c, [0.6, 0.2]);
        let n = js::round(span / 3.2);
        let middles: Vec<_> = js::range(0., n).map(|i| lo + span * (i + 0.5) / n).collect();
        let windows: Vec<_> = middles.iter().map(|x| [[x - 0.54, x + 0.54], [8.71, 9.79]]).collect();
        super::gyeongchun_sites::passage(b, &room, &middles);
        walls(b, Mat::BASE, hall, mid, 8.95, span + 3., 3.2, 8.6, [0x3f9698; 2], &windows);
        b.box_(Mat::BASE, hall, mid, 10.72, span + 3.4, 0.34, 11.4, 0xe9ebe8);
        walls(b, Mat::BASE, hall, mid, 7.5, span + 3.2, 0.3, 9.8, [0xe9ebe8; 2], &[]);
        for s in [-1., 1.] {
            let d = hall + s * 4.33;
            for &x in &middles {
                for o in [-0.595, 0.595] {
                    b.box_(Mat::PAINT, d, x + o, 9.25, 0.11, 1.3, 0.06, 0xf0f2f0);
                    b.box_(Mat::PAINT, d, x, 9.25 + o, 1.08, 0.11, 0.06, 0xf0f2f0);
                }
                b.box_(Mat::GLASS, d + s * 0.03, x, 9.25, 1.08, 1.08, 0.06, 0x7fb4ba);
                b.box_(Mat::PAINT, d + s * 0.06, x, 9.25, 0.08, 1.1, 0.04, 0xf0f2f0);
            }
            for x in [lo - 0.5, hi + 0.5] {
                b.box_(Mat::CEMENT, hall + s * 3.6, x, 3.4, 0.6, 6.8, 0.7, 0xb9b8b2);
            }
        }
        return;
    }
    if code == "P132" {
        // Cheongpyeong: a ribbed roof over both platforms in the middle of the
        // station. Its ribs run on past the eaves, rising to the station side.
        let from = st.d - 24.;
        let to = st.d + 24.;
        let l = lo - 1.4;
        let r = hi + 1.4;
        let low = 8.5;
        let high = 9.7;
        let y = |x: f64| low + (high - low) * (if east > 0. { (x - l) / (r - l) } else { (r - x) / (r - l) });
        b.sweep_with(
            ROOF_DECK,
            from,
            to,
            &[P(r, y(r)), P(l, y(l))],
            0xb9a387,
            0.9,
            8.,
            Sweep { lum: Some(&|_, _, _| 2.2), ..Sweep::default() },
        );
        b.sweep(Mat::BASE, from, to, &[P(l, y(l) + 0.12), P(r, y(r) + 0.12)], 0xc9ccc8, 2., 8.);
        for x in [l, r] {
            b.sweep(Mat::PAINT, from, to, &[P(x, y(x) - 0.3), P(x, y(x) + 0.3)], 0xd3d2cb, 1., 8.);
            b.sweep(Mat::PAINT, from, to, &[P(x, y(x) + 0.3), P(x, y(x) - 0.3)], 0xd3d2cb, 1., 8.);
        }
        for i in js::range_to(0., 16.) {
            let d = from + (to - from) * i / 16.;
            b.rod(Mat::PAINT, b.coord(d, l - 2.2, y(l - 2.2) - 0.2), b.coord(d, r + 2.2, y(r + 2.2) - 0.2), 0.1, 0xcfc5b2, 0.16);
        }
        for i in js::range_to(0., 4.) {
            let d = from + (to - from) * i / 4.;
            b.rod(Mat::PAINT, b.coord(d, l, y(l) - 0.55), b.coord(d, r, y(r) - 0.55), 0.2, 0xc4ab8a, 0.);
            for x in [lo - 0.5, hi + 0.5] {
                b.pole(Mat::PAINT, d, x, (f + y(x) - 0.5) / 2., 0.16, y(x) - 0.5 - f, 0xcfcdc5);
            }
        }
        return;
    }
    // Gulbongsan: the Seoul end of both platforms runs into a panelled hall
    // that stops short of the tunnel.
    let near = if b.course.dir > 0. { a - 1. } else { z - 23. };
    let c = near + 12.;
    for x in [lo - 0.5, hi + 0.5] {
        let s = if x < mid { 1. } else { -1. };
        b.box_(Mat::BASE, c, x, 3.9, 0.4, 10.2, 24., 0xb7babb);
        for y in [2.6, 4.4, 6.2] {
            b.box_(Mat::PAINT, c, x + s * 0.21, y, 0.02, 0.05, 23.8, 0x8d9193);
        }
        for i in js::range(0., 6.) {
            b.box_(Mat::GLASS, near + 2.5 + i * 3.8, x + s * 0.21, 3.4, 0.06, 1.1, 1.5, 0xcfe0e4);
        }
    }
    b.box_(Mat::BASE, c, mid, 8.9, span + 2., 0.7, 24.6, 0xc9ccca);
    b.sweep_with(
        Mat::BASE,
        near,
        near + 24.,
        &[P(hi + 0.4, 8.52), P(lo - 0.4, 8.52)],
        0xa3a7a8,
        2.,
        8.,
        Sweep { lum: Some(&|_, _, _| 1.6), ..Sweep::default() },
    );
    for d in [near, near + 24.] {
        b.box_(Mat::BASE, d, mid, 8.35, span + 1.6, 0.9, 0.5, 0xd6d8d5);
    }
    b.box_(Mat::LIGHT, c, mid + east * 1.4, 8.4, 0.3, 0.06, 20., 0xffffff);
}
