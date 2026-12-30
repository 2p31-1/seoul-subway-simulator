//! src/scene/stations/wonjong.ts
//!
//! Commons, 20230701 and 20260703 원종역 승강장. Each island serves one
//! direction from both faces, and its trains stop at the face towards the
//! middle: the strips over the screen doors point left (402, 2882, 4914). A lower ceiling with a winding edge runs along
//! the middle and hides the lamps that wash the raised strips over the doors.
//! No posts stand on the platform. Dimensions and the plan of the stairs are
//! estimates.
use super::fit_out::{piers, plate};
use super::incheon2::{seat, stone};
use super::incheon2_underground::{Access, Along, above_landing, access, hall_sill, hang, hang_deep, hood, lid_around, span};
use super::seohae_guide::ahead;
use crate::course::Platform;
use crate::geom::Color;
use crate::js;
use crate::material::Mat;
use crate::scene::concourse::station_hall;
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::platform_details::platform_details;
use crate::scene::signs::Signs;
use crate::scene::station_survey::station_survey;

/// The bank lies as at the other underground stations of the line, where the
/// ticket hall looks for it.
const BANK: f64 = 25.;
const MOUTH: f64 = 10.5;
/// The lowered ceiling hangs at 3.12 m, so the opening starts this much sooner
/// over the foot of the stairs. Without it a head met its edge on the ninth tread.
pub const WONJONG_EARLY: f64 = 0.6;
/// Where the openings start and end, from the middle of the platform.
const WELL: [f64; 2] = [BANK - MOUTH - WONJONG_EARLY, BANK + MOUTH];
const HALF_WIDTH: f64 = 1.55;
/// Width of the opening over the stairs. It lies 5 cm right of the middle.
pub const WONJONG_WELL: f64 = 2. * HALF_WIDTH - 0.1;
const NAVY: u32 = 0x1c2550;

#[allow(clippy::too_many_arguments)]
pub fn wonjong_interior(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, a: f64, z: f64, f: f64, y: f64) {
    let dir = b.course.dir;
    let (route, id) = (&*b.course.line.code, &*st.stop.code);
    let grey = platform_details(route, id, 0.).ceiling.or(station_survey(route, id).ceiling).unwrap_or(0xbebdbb);
    let line = Along::new(st.d, dir);
    let at = |t: f64| line.at(t);
    let end = js::min(st.d - a, z - st.d);
    let beside = |t: f64, reach: f64| js::abs(js::abs(t) - BANK) < reach;
    let over = |t: f64, spare: f64| js::abs(t) > WELL[0] - spare && js::abs(t) < WELL[1] + spare;
    let roof = f + 3.62;
    let low = f + 3.12;
    let upper = above_landing(f, y);
    let white = tint(0xe9e8e4, 3.1);
    let pale = tint(grey, 1.08);
    let dim = tint(grey, 0.6);

    // The box around all four tracks, with a row of piers in the middle.
    let left = aprons[0].left - st.edge - 2.48;
    let right = aprons[0].left + aprons[1].right - left;
    let axis = (left + right) / 2.;
    let shafts: Vec<_> =
        aprons.iter().map(|p| [(p.left + p.right) / 2. - HALF_WIDTH + 0.1, (p.left + p.right) / 2. + HALF_WIDTH]).collect();
    let wells = [line.run(-WELL[1], -WELL[0]), line.run(WELL[0], WELL[1])].map(|(lo, hi)| [lo, hi]);
    lid_around(b, [a, z], [left, right], y + 0.16, &wells, &shafts, 0x454749);
    for x in [left, right] {
        b.sweep(Mat::CEMENT, a, z, &[P3(x, -0.36, 0.3), P3(x, 1.3, 0.8), P3(x, 2.7, 1.), P3(x, y + 0.16, 0.6)], 0x9b9d98, 2.4, 3.2);
    }
    let beam = [P(axis - 0.14, y + 0.16), P(axis - 0.14, y - 0.62), P(axis + 0.14, y - 0.62), P(axis + 0.14, y + 0.16)];
    b.sweep(Mat::CEMENT, a, z, &beam, tint(0x8b918b, 1.2), 2., 3.2);
    piers(b, &line, axis, y, end);

    for (index, p) in aprons.iter().enumerate() {
        let mid = (p.left + p.right) / 2.;
        let width = p.right - p.left;
        // Half width of the lowered ceiling. The two edges wind independently.
        let lip = |t: f64, s: f64| 1.95 + 0.42 * js::sin(t * 0.21 + s * 1.1) + 0.16 * js::sin(t * 0.47 - s);
        for s in [-1., 1.] {
            let x = |u: f64| mid + s * (width / 2. - u);
            let deep = width / 2.;
            hood(b, a, z, &x, f, roof, y, false, white, false);
            // Cove between the hood and the raised strip.
            b.sweep(Mat::PAINT, a, z, &[P(x(0.62), roof - 0.16), P(x(0.86), roof - 0.16), P(x(0.86), roof - 0.1)], 0xdadbd9, 1., 3.2);
            b.sweep(Mat::STRIP, a, z, &[P(x(0.62), roof - 0.012), P(x(0.84), roof - 0.012)], 0xffffff, 1., 3.2);
            let (lo, hi) = line.run(-end, end);
            let raised = [P3(x(0.62), roof, 1.12), P3(x(1.7), roof, 0.9), P3(x(deep - HALF_WIDTH), roof, 1.12)];
            b.sweep(Mat::LIGHT, lo, hi, &raised, pale, 1., 2.1);
            for u in js::upto(1.45, deep - HALF_WIDTH, 0.95) {
                b.sweep(Mat::PAINT, a, z, &[P(x(u), roof - 0.006), P(x(u + 0.012), roof - 0.006)], 0x77797a, 1., 3.2);
            }
            for (t, _) in span(-end + 0.4, end - 0.4, 1.2) {
                b.box_(Mat::PAINT, at(t), x((0.9 + deep - lip(t, s)) / 2.), roof - 0.005, deep - lip(t, s) - 0.9, 0.008, 0.012, 0x77797a);
            }
            // The lowered field, its upturned edge and the lamp behind it.
            // Cut at the openings, which start clear of heads on the treads.
            let count = js::ceil(2. * end / 1.5);
            let mut cuts: Vec<_> = js::range_to(0., count).map(|i| -end + i * 2. * end / count).collect();
            cuts.extend([-1., 1.].into_iter().flat_map(|k| WELL.map(|t| k * t)));
            js::sort_by(&mut cuts, |p, q| p - q);
            let q = |t: f64, u: f64, h: f64| b.coord(at(t), mid + s * u, h);
            for pair in cuts.windows(2) {
                let (t, n) = (pair[0], pair[1]);
                let (u, v) = (lip(t, s), lip(n, s));
                let open = if over((t + n) / 2., 0.) { 1.42 } else { 0. };
                let lamp = roof - 0.014;
                b.quad(Mat::LIGHT, q(t, open, low), q(n, open, low), q(n, v, low), q(t, u, low), dim, 1.);
                b.quad(Mat::PAINT, q(t, u, low), q(n, v, low), q(n, v, low + 0.2), q(t, u, low + 0.2), 0xd4d5d4, 1.);
                b.quad(Mat::STRIP, q(t, u - 0.14, lamp), q(n, v - 0.14, lamp), q(n, v + 0.03, lamp), q(t, u + 0.03, lamp), 0xffffff, 1.);
            }
            // Cross tubes and round diffusers over the doors.
            for (t, i) in span(-end + 2., end - 2., 5.6) {
                let u = (0.9 + deep - lip(t, s)) / 2.;
                tray(b, at(t), x(u), roof);
                if i % 2. != 0. {
                    ring(b, at(t + 1.5), x(u), roof);
                }
            }
            // Name boards on the lowered ceiling face the doors.
            for t in [-39., -7., 7., 39.] {
                let (w, h) = (2.3, 0.72);
                let c = low - 0.46;
                let k = mid + s * 0.62;
                for o in [-0.8, 0.8] {
                    b.box_(Mat::RUBBER, at(t) + o, k, (low + c) / 2., 0.032, low - c, 0.032, 0x24262a);
                }
                b.box_(Mat::RUBBER, at(t), k, c, 0.12, h * 0.68 + 0.07, w + 0.07, NAVY);
                b.face(labels.name_inside(index != 0, (s < 0.) != (index != 0)), at(t), k + s * 0.064, c, w, h * 0.68, s * HALF, WHITE, 0.);
            }
            let platform = labels.far_platform.filter(|_| index != 0).unwrap_or(labels.platform);
            // The arrow points to the doors on either face.
            let stops = ahead(&b.course.stations, st, index == 0);
            let boards = [-1., 1.].map(|v| super::ki_survey::wonjong_board(b, st, &stops, v * s * b.course.layout_sign(st.d) < 0.));
            for t in [-41., -10.5, 10.5, 41.] {
                let inward = if t < 0. { 1. } else { -1. };
                for (key, o, w, h, dark) in [(platform, 0., 2.2, 0.42, NAVY), (labels.led, 2.6, 1.9, 0.54, 0x15171a)] {
                    let q = x(2.05);
                    if o == 0. {
                        if let [Some(p), Some(n)] = boards {
                            hang_deep(b, at(t), &|e| q + e, roof, [0., 2.2, f + 2.78, 0.6], [p, n], dark, 0.15);
                            continue;
                        }
                    }
                    hang(b, at(t) + o * inward * dir, &|e| q + e, roof, [0., w, f + 2.72, h], key, dark);
                }
            }
        }
        for (t, _) in span(-end + 0.6, end - 0.6, 1.2) {
            if !over(t, 0.3) {
                b.box_(Mat::PAINT, at(t), mid, low - 0.004, lip(t, 1.) + lip(t, -1.) - 0.2, 0.006, 0.012, 0x6d6f70);
            }
        }
        for u in [-0.9, 0., 0.9] {
            for (from, to) in [(-end, -WELL[1]), (-WELL[0], WELL[0]), (WELL[1], end)] {
                let (lo, hi) = line.run(from, to);
                b.sweep(Mat::PAINT, lo, hi, &[P(mid + u, low - 0.005), P(mid + u + 0.012, low - 0.005)], 0x6d6f70, 1., 3.2);
            }
        }
        for (t, i) in span(-end + 2., end - 2., 5.6) {
            if over(t, 1.6) {
                continue;
            }
            tray(b, at(t), mid + 0.5, low);
            if i % 2. != 0. {
                ring(b, at(t + 1.7), mid - 0.6, low);
            }
        }

        // Stairs and escalators rise through the lowered ceiling.
        let skip = 3.4;
        let middle = |u: f64| mid + (u - skip - HALF_WIDTH);
        for k in [-1., 1.] {
            let cut = if k * dir > 0. && station_hall(&b.course, st).is_some() { hall_sill(f) } else { upper };
            access(b, &middle, skip + 2. * HALF_WIDTH, f, low, upper, &line.bank(k, BANK), white, &Access { early: WONJONG_EARLY, ..Access::new(cut) });
        }
        for k in [-1., 1.] {
            for j in [-1., 1.] {
                let t = k * (BANK + j * 13.4 + if j > 0. { 0.7 } else { 0. });
                b.box_(Mat::BUMPS, at(t), mid, f + 0.0105, 2. * HALF_WIDTH - 0.3, 0.025, 0.3, WHITE);
            }
        }
        for (t, _) in span(-end + 3., end - 3., 6.4) {
            if !beside(t, 13.4) {
                b.box_(Mat::GRANITE, at(t), mid, f + 0.004, width - 3.4, 0.007, 0.62, stone(0x5c5b5e, 4.));
            }
        }
        for t in [-41.2, -4.4, 4.4, 41.2] {
            for s in [-1., 1.] {
                seat(b, at(t), mid + s * 0.72, f);
            }
        }
        for t in [-1.3, 1.3] {
            // Glazed map stand between two posts.
            for o in [-1.1, 1.1] {
                b.box_(Mat::STEEL, at(t * 6.) + o, mid, f + 1.2, 0.09, 2.4, 0.09, 0x55596a);
            }
            b.box_(Mat::PAINT, at(t * 6.), mid, f + 1.5, 0.05, 1.36, 2.12, tint(0xc3cfc4, 1.7));
            for s in [-1., 1.] {
                b.face(labels.map, at(t * 6.), mid + s * 0.029, f + 1.5, 2.06, 0.52, s * HALF, WHITE, 0.);
            }
        }
        super::ki_survey::wonjong_machine(b, at(9.75), mid, f);
        for t in [-11.6, 11.6] {
            for s in [-1., 1.] {
                let q = mid + s * 1.3;
                let c = f + 2.66;
                for o in [-0.6, 0.6] {
                    b.box_(Mat::RUBBER, at(t), q + o, (low + c) / 2., 0.032, low - c, 0.032, 0x24262a);
                }
                b.box_(Mat::RUBBER, at(t), q, c, 2.16, 0.51, 0.15, 0xe9c51d);
                for v in [-1., 1.] {
                    b.face(labels.exit, at(t) + v * 0.082, q, c, 2.08, 0.44, if v > 0. { PI } else { 0. }, WHITE, 0.);
                }
            }
        }
    }
}

/// One tube in a tray across the platform.
fn tray(b: &Batch, d: f64, x: f64, h: f64) {
    b.box_(Mat::STEEL, d, x, h - 0.012, 1.29, 0.024, 0.27, 0xb8babb);
    b.box_(Mat::LAMP, d, x, h - 0.03, 1.24, 0.014, 0.17, 0xeaf2ff);
}

fn ring(b: &Batch, d: f64, x: f64, h: f64) {
    for (r, o, c) in [(0.32, 0.012, 0x8d9091), (0.27, 0.018, 0xb9bab9), (0.2, 0.024, 0x8b8d8e), (0.17, 0.03, 0xc4c5c4)] {
        plate(b, Mat::PAINT, d, x, r, h - o, Color::of(c));
    }
}
