//! src/scene/namwirye.ts
use crate::course::{Course, Platform};
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::board_sizes::hang_board;
use crate::scene::catenary::{support, supports, suspension};
use crate::scene::geometry::*;
use crate::scene::open_station::{Apron, Bench};
use crate::scene::platform_details::platform_details;
use crate::scene::props::placing::platform::ends_metro;
use crate::scene::signs::Signs;
use crate::scene::stations::namwirye_hall::namwirye_hall;
use crate::scene::stations::namwirye_platform::{escalators, glass_lift, panel_column, wide_board};
use crate::scene::stations::namwirye_yard::namwirye_yard;
use crate::scene::verge::verge;
use crate::scene::way::gap_at;

/// The way-out boards are lit orange, not yellow (6318, 6321).
const WAY_OUT: u32 = 0xffd6b8;
const IVORY: u32 = 0xe4e2dc;
const ALUMINIUM: u32 = 0xbcc3c4;
const SLATE: u32 = 0x46515a;

// t is measured from 821 towards Sanseong. Positive q is on the Wirye
// (Heolleung-ro) side. Dimensions estimated from Esri World Imagery,
// 37.46276 N 127.13923 E, not surveyed. Distances follow the model track.
// Cross-platform access: https://mediahub.seoul.go.kr/archives/2003578
pub fn namwirye_station(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, f: f64, gap: f64, bench: Bench) {
    let dir = b.course.dir;
    let at = |t: f64| st.d + t * dir;
    let a = st.d - st.half;
    let z = st.d + st.half;
    let center = gap / 2.;
    let outer = aprons[1].right - center;
    // Continuous steel shed, translucent strips along the two door lines
    // and a central bank of dark roof panels. The bridge replaces the roof
    // above the staircase. Leave clearance for the messenger and feeder.
    // Commons: 20211218 남위례역 승강장.jpg, Namwirye station platform.jpg
    let roof = 6.96;
    let roof_section = |lo: f64, hi: f64, stairs: bool| {
        let x = js::min(at(lo), at(hi));
        let y = js::max(at(lo), at(hi));
        let span = |key: Mat, l: f64, r: f64, h: f64, col: u32| b.sweep(key, x, y, &[P(center + l, h), P(center + r, h)], col, 1., 3.2);
        span(Mat::BASE, -2.7, 2.7, roof, SLATE);
        for s in [-1., 1.] {
            span(Mat::GLASS, s * 2.7, s * 4.49, roof, 0xcbe9ee);
            let limit = if stairs && s == -dir { outer - 3.16 } else { outer + 0.38 };
            span(Mat::BASE, s * 4.49, s * limit, roof, IVORY);
            span(Mat::PAINT, s * 4.49, s * limit, roof - 0.105, 0x727c82);
            let beam = platform_details(&b.course.line.code, &st.stop.code, -s * dir).beam.unwrap_or(ALUMINIUM);
            for q in [2.7, 4.48, 6.64, outer + 0.34] {
                if q > limit {
                    continue;
                }
                let u = center + s * q;
                b.sweep(
                    Mat::STEEL,
                    x,
                    y,
                    &[P(u, roof + 0.06), P(u, roof - 0.22), P(u + 0.095, roof - 0.22), P(u + 0.095, roof + 0.06)],
                    beam,
                    1.,
                    3.2,
                );
            }
        }
        let count = ((hi - lo) / 2.48).ceil();
        for i in js::range_to(0., count) {
            let d = at(lo + (hi - lo) * i / count);
            b.box_(
                Mat::BASE,
                d,
                center + (if stairs { dir * 1.77 } else { 0. }),
                roof - 0.07,
                2. * outer + 0.74 - (if stairs { 3.54 } else { 0. }),
                0.19,
                0.075,
                ALUMINIUM,
            );
            b.box_(Mat::STEEL, d, center, roof + 0.055, 5.46, 0.108, 0.073, ALUMINIUM);
        }
    };
    roof_section(-st.half, -8., false);
    roof_section(-8., 1., true);
    roof_section(9., st.half, false);
    supports(a, z, |d, _| {
        let shorten = if (d - at(-2.)).abs() < 6. { 3.3 } else { 0. };
        b.box_(Mat::STEEL, d, center + dir * shorten / 2., 6.55, 2. * outer + 0.2 - shorten, 0.31, 0.23, ALUMINIUM);
        for s in [-1., 1.] {
            suspension(b, d, center + s * gap / 2., s, 6.4, None);
        }
    });
    for &Apron { left, right, fence: s } in aprons {
        let wall = if s < 0. { left } else { right };
        let edge = if s < 0. { right } else { left };
        let north = s == dir;
        let bays = 20.;
        for end in [a, z] {
            b.box_(Mat::CEMENT, end, (left + right) / 2., (f - 0.52) / 2., right - left, f + 0.52, 0.2, 0x838889);
            b.box_(Mat::GLASS, end, (left + right) / 2., (roof + f) / 2., right - left, roof - f, 0.072, 0xa5bcc2);
            for i in js::range_to(0., 4.) {
                b.box_(Mat::BASE, end, left + 0.07 + (right - left - 0.14) * i / 4., (roof + f) / 2., 0.14, roof - f, 0.16, IVORY);
            }
            for h in [f + 0.09, f + 2.44, roof - 0.23] {
                b.box_(Mat::PAINT, end, (left + right) / 2., h, right - left, 0.31, 0.17, IVORY);
            }
            ends_metro::namwirye(b, st, end, [left, right], s, f);
        }
        for i in js::range(0., bays) {
            let t = st.half * (2. * i / bays - 1.);
            let d = at(t);
            let next = at(t + 2. * st.half / bays);
            let start = js::min(d, next);
            let end = js::max(d, next);
            let access = north && t >= -13. && t < 13.;
            let column = wall - s * 0.15;
            b.box_(Mat::PAINT, d, column, (roof + f) / 2., 0.29, roof - f, 0.29, IVORY);
            if north || t < -8. || t > 4. {
                b.box_(Mat::STEEL, d, (left + right) / 2., roof - 0.37, right - left, 0.33, 0.15, ALUMINIUM);
                b.rod(Mat::BASE, b.coord(d, column, roof - 1.29), b.coord(d, column - s * 1.48, roof - 0.43), 0.057, ALUMINIUM, 0.);
            }
            if !access {
                b.sweep(Mat::GLASS, start, end, &[P(wall, f + 0.53), P(wall, roof - 0.36)], 0xd6ecf1, 1., 3.2);
                b.sweep(
                    Mat::BASE,
                    start,
                    end,
                    // Just outside the platform slab, whose edge shares this plane.
                    &[P(wall + s * 0.02, -3.6), P(wall + s * 0.02, f + 0.55)],
                    IVORY,
                    1.,
                    3.2,
                );
                // Granite ledge with a dark skirting under a deep white window grid,
                // from the station photographs. Sizes are estimates.
                let ledge = [P(wall + s * 0.02, f + 0.55), P(wall - s * 0.4, f + 0.55), P(wall - s * 0.4, f + 0.1)];
                b.sweep(mat("paving"), start, end, &ledge, 0xb7b3ab, 1.6, 3.2);
                b.sweep(Mat::BASE, start, end, &[P(wall - s * 0.385, f + 0.1), P(wall - s * 0.385, f)], 0x33363a, 1., 3.2);
                for h in [f + 0.55, f + 1.62, f + 2.28, f + 3.5, roof - 0.47] {
                    b.sweep(Mat::PAINT, start, end, &[P(wall - s * 0.17, h), P(wall - s * 0.17, h + 0.14), P(wall, h + 0.14)], IVORY, 1., 3.2);
                }
                for j in js::range(1., 5.) {
                    let at = start + (end - start) * j / 5.;
                    b.box_(Mat::BASE, at, wall - s * 0.07, (roof + f + 0.55) / 2., 0.2, roof - f - 0.55, 0.13, IVORY);
                }
            }
            let m = (start + end) / 2.;
            for offset in [1.14, 4.73] {
                if !north && offset > 3. && t.abs() < 13. {
                    continue;
                }
                let q = edge + s * offset;
                for k in [-1., 1.] {
                    b.box_(Mat::STEEL, m + k * 2.1, q, roof - 1.01, 0.027, 1.58, 0.027, SLATE);
                }
                b.box_(Mat::PAINT, m, q, roof - 1.81, 0.17, 0.103, end - start - 0.12, ALUMINIUM);
                b.box_(Mat::STRIP, m, q, roof - 1.87, 0.118, 0.044, end - start - 0.19, 0xf9fffa);
            }
            if t.abs() < 13. {
                continue;
            }
            if i % 4. == 1. {
                let q = wall - s * 0.25;
                // The board covers the whole breadth of a flat white pillar.
                b.box_(Mat::PAINT, m, q, (roof + f) / 2., 0.096, roof - f, 0.52, IVORY);
                let plate = if s == st.side { labels.pole } else { labels.far_pole };
                b.face(plate, m, q - s * 0.052, f + 1.68, 0.5, 0.88, -s * HALF, 0xffffff, 0.);
            } else if i % 4. == 3. && i != 15. {
                // Across the middle of the window grid.
                let q = wall - s * 0.24;
                b.box_(Mat::PAINT, m, q, f + 1.86, 0.05, 0.72, 1.5, 0xa91c48);
                b.face(wide_board(b, (s == st.side) == (dir > 0.)), m, q - s * 0.029, f + 1.86, 1.48, 0.7, -s * HALF, 0xffffff, 0.);
            } else if i % 4. == 2. {
                bench(m, wall - s * 0.73, s);
            } else if i == 15. {
                waiting_room(b, start + 0.45, end - 0.45, wall - s * 0.42, s, f);
            }
            let near = s == st.side;
            if (near || labels.both()) && i % 3. == 0. {
                let q = edge + s * 2.09;
                if i % 2. == 1. {
                    hang_board(b, st, labels.led_at(near), m, q, f, roof - 0.1, 0.);
                    continue;
                }
                let (w, h) = (2.56, 0.51);
                for k in [-1., 1.] {
                    b.box_(Mat::STEEL, m, q + k * 0.77, roof - 1.49, 0.043, 2.79, 0.043, SLATE);
                    b.face(
                        labels.boarding(near),
                        m + k * 0.085,
                        q,
                        f + 2.75,
                        w,
                        h,
                        if k > 0. { PI } else { 0. },
                        0xffffff,
                        0.,
                    );
                }
                b.box_(Mat::RUBBER, m, q, f + 2.75, w + 0.091, h + 0.073, 0.16, 0x1f2630);
            }
        }
    }
    concourse(b, st, labels, f, center, outer);
}

fn concourse(b: &Batch, st: &Platform, labels: &Signs, f: f64, center: f64, outer: f64) {
    let dir = b.course.dir;
    let at = |t: f64| st.d + dir * t;
    let x = |q: f64| center + dir * q;
    let deck = 7.61;
    let top = 11.65;
    // The Moran-bound platform has its own stairs to the upper gates.
    let stair = x(1.6 - outer);
    for i in js::range(0., 40.) {
        let rise = (deck - f) * (i + 1.) / 40.;
        let d = at(-7.7 + 0.286 * i);
        b.box_(Mat::STEEL, d, stair, f + rise / 2., 2.52, rise, 0.29, 0x35383a);
        b.box_(Mat::STEEL, d - dir * 0.131, stair, f + rise, 2.1, 0.012, 0.03, 0xc9a43a);
    }
    escalators(b, at(-7.7), dir, 11.3, stair, f, deck);
    for s in [-1., 1.] {
        let u = stair + s * 1.33;
        b.box_(Mat::PAINT, at(-1.94), u, (deck + f) / 2., 0.13, deck - f, 11.9, IVORY);
        b.rod(Mat::STEEL, b.coord(at(-7.7), u - s * 0.1, f + 1.), b.coord(at(3.52), u - s * 0.1, deck + 0.84), 0.049, SLATE, 0.);
    }
    b.box_(Mat::BASE, at(6.3), stair, deck - 0.35, 3.2, 0.7, 5.5, IVORY);
    b.box_(Mat::PAINT, at(-3.5), stair, top, 3.46, 0.32, 9.1, IVORY);
    for k in [-1., 1.] {
        let q = stair + k * 1.6;
        b.box_(Mat::GLASS, at(-3.5), q, 9.22, 0.072, 4.65, 9., 0x86bac1);
        for t in js::through(-8., 1., 2.25) {
            b.box_(Mat::PAINT, at(t), q, 9.22, 0.121, 4.65, 0.105, IVORY);
        }
    }
    b.box_(Mat::GLASS, at(-8.), stair, 9.22, 3.2, 4.65, 0.072, 0x86bac1);
    b.box_(Mat::STRIP, at(-3.5), stair, top - 0.24, 0.13, 0.077, 8.92, 0xf8f6e5);
    b.box_(Mat::PAINT, at(-8.), stair, f + 2.91, 2.34, 0.62, 0.16, SLATE);
    b.face(labels.exit, at(-8.09), stair, f + 2.91, 2.25, 0.56, if dir > 0. { 0. } else { PI }, WAY_OUT, 0.);
    // Columns below the bridge and the lift behind them, 6326 and 6327. Their
    // distances along the platform are estimates.
    let column = stair + dir * 1.35;
    panel_column(b, at(4.6), column, f, deck - 0.6, None);
    panel_column(b, at(8.6), column, f, deck - 0.6, Some((if st.side == -dir { labels.pole } else { labels.far_pole }, dir)));
    glass_lift(b, at(11.2), x(0.3 - outer) + dir * 1.72, dir, f, 6.84);
    // Jamsil-bound platform and ground-level hall on the north side.
    let hall = x(outer + 8.5);
    b.box_(Mat::CEMENT, st.d, hall, f - 2.34, 17., 4.68, 26., 0x9a9b96);
    for i in js::range_to(-4., 4.) {
        b.box_(Mat::BASE, at(i * 3.25), x(outer + 17.), (deck + f) / 2., 0.26, deck - f, 0.27, IVORY);
        if i < 4. {
            b.box_(Mat::GLASS, at(i * 3.25 + 1.625), x(outer + 17.), (deck + f) / 2., 0.061, deck - f, 3.25, 0xb7dbe4);
        }
    }
    for side in [-1., 1.] {
        b.box_(Mat::GLASS, at(13. * side), hall, (deck + f) / 2., 17., deck - f, 0.067, 0xbdced5);
        b.box_(Mat::BASE, at(13. * side), hall, f + 0.44, 17., 0.88, 0.12, IVORY);
    }
    for i in js::range_to(-2., 2.) {
        b.box_(Mat::STEEL, at(i * 1.1), x(outer + 1.5), f + 0.5, 1.7, 1., 0.28, ALUMINIUM);
        b.box_(Mat::LIGHT, at(i * 1.1), x(outer + 0.68), f + 0.9, 0.08, 0.056, 0.22, 0x4dfabb);
    }
    b.box_(Mat::BASE, st.d, x(outer + 0.1), f + 2.64, 0.17, 0.67, 2.61, SLATE);
    b.face(labels.exit, st.d, x(outer), f + 2.64, 2.5, 0.63, -dir * HALF, WAY_OUT, 0.);
    // Glazed crossover into the upper floor of the station building.
    let passage = |from: f64, to: f64, t: f64, width: f64| {
        let u = x((from + to) / 2.);
        let d = at(t);
        let edge = if from < 0. { from + 3.2 } else { from };
        b.box_(Mat::BASE, d, x((edge + to) / 2.), deck - 0.29, to - edge, 0.58, width, IVORY);
        b.box_(Mat::PAINT, d, u, top, to - from, 0.32, width + 0.49, IVORY);
        for k in [-1., 1.] {
            let z = at(t + k * width / 2.);
            let start = if k < 0. { edge } else { from };
            let mid = x((start + to) / 2.);
            b.box_(Mat::GLASS, z, mid, (top + deck) / 2., to - start, top - deck, 0.065, 0x86bac1);
            b.box_(Mat::BASE, z, mid, deck + 0.42, to - start, 0.84, 0.19, 0x8f9c9d);
            // Recess the dark fascia under the ivory overhang and cap the sill.
            b.box_(Mat::PAINT, at(t + k * (width / 2. + 0.13)), mid, top - 0.3, to - start, 0.28, 0.12, SLATE);
            b.box_(Mat::STEEL, z, mid, deck + 0.88, to - start, 0.08, 0.29, ALUMINIUM);
            for q in js::upto(start, to, 2.54) {
                b.box_(Mat::PAINT, z, x(q), (top + deck) / 2., 0.095, top - deck, 0.11, IVORY);
            }
            b.box_(Mat::STRIP, at(t + k * width * 0.36), u, top - 0.24, to - from, 0.066, 0.096, 0xf8f6e5);
        }
    };
    passage(-outer, outer + 3.1, 5., 8.);
    namwirye_hall(b, st, center, labels.exterior);
    namwirye_yard(b, st);
}

// 2024 trackside photo (Commons 54220767709), EFLHdRhwE2o 00:30–00:53
// and pJ2bq173mHo 01:16–02:07 show lattice portals and open views.
// Short screens on the residential edges are illustrative. Their limits
// are estimated from the neighbouring blocks, not a wall survey.
struct Screen {
    start: f64,
    end: f64,
    side: f64,
}
const SCREENS: [Screen; 3] = [
    Screen { start: -372., end: -237., side: 1. },
    Screen { start: 132., end: 339., side: -1. },
    Screen { start: 264., end: 432., side: 1. },
];

// The Sanseong hillside climbs more steeply in the final cutting.
fn wall_height(t: f64) -> f64 {
    if t > 0. { js::max(0., (t - 423.) * 0.038) } else { js::max(0., (-t - 426.) * 0.043) }
}
/// Height over the rails of the walls that `namwirye_approach` draws, 3.72 m from the outer tracks.
pub fn namwirye_wall(c: &Course, d: f64) -> Option<f64> {
    let st = c.nearest(d);
    (&*c.line.code == "K8" && st.stop.code == "821").then(|| wall_height((d - st.d) * c.dir))
}
fn boundary(b: &Batch, a: f64, z: f64, st: &Platform, side: f64, edge: f64) {
    let dir = b.course.dir;
    let at = |t: f64| st.d + dir * t;
    let lo = js::min((a - st.d) * dir, (z - st.d) * dir);
    let hi = lo + z - a;
    for run in &SCREENS {
        if run.side != side * dir || lo >= run.end || hi <= run.start {
            continue;
        }
        let start = js::min(at(run.start), at(run.end));
        let end = js::max(at(run.start), at(run.end));
        let u = js::max(start, a);
        let v = js::min(end, z);
        let x = edge + side * 0.19;
        b.sweep(Mat::GLASS, u, v, &[P(x, 1.49), P(x, 3.29)], 0x94c4c8, 1., 3.2);
        for y in [0.29, 0.69, 1.09] {
            b.sweep(Mat::PAINT, u, v, &[P(x, y), P(x - side * 0.03, y + 0.036), P(x - side * 0.03, y + 0.396)], 0x9aafb1, 1., 3.2);
        }
        for h in [1.49, 2.39, 3.29] {
            b.sweep(
                Mat::BASE,
                u,
                v,
                &[P(x - 0.044, h - 0.033), P(x - 0.044, h + 0.035), P(x + 0.044, h + 0.035), P(x + 0.044, h - 0.033)],
                SLATE,
                1.,
                3.2,
            );
        }
    }
    let mut i = (lo / 3.).ceil();
    while i * 3. <= hi {
        'next: {
            let t = i * 3.;
            let d = at(t);
            if d < a || d >= z {
                break 'next;
            }
            if SCREENS.iter().any(|r| side * dir == r.side && t >= r.start && t <= r.end) {
                b.box_(Mat::BASE, d, edge + side * 0.19, 1.82, 0.15, 3.02, 0.121, SLATE);
                b.box_(Mat::STEEL, d, edge + side * 0.11, 1.82, 0.035, 3.02, 0.144, ALUMINIUM);
            }
            let height = wall_height(t);
            if height < 0.1 {
                break 'next;
            }
            let x = edge + side * 0.59;
            b.box_(Mat::CEMENT, d, x, (height - 1.25) / 2., 0.44, height + 1.25, 3.031, 0x96948a);
            b.box_(Mat::BASE, d, x, height, 0.57, 0.172, 3.032, 0xbdbdb4);
            b.box_(Mat::BASE, d - 1.47, x - side * 0.219, (height - 0.55) / 2., 0.021, height + 0.55, 0.053, SLATE);
            if i % 8. == 0. {
                b.box_(Mat::PAINT, d, x - side * 0.26, height - 0.27, 0.11, 0.22, 0.91, SLATE);
                b.box_(Mat::STRIP, d, x - side * 0.326, height - 0.28, 0.052, 0.1, 0.83, 0xf9e8ce);
            }
        }
        i += 1.;
    }
}

// Dedicated at-grade section. Do not extrapolate Sanseong's deep
// station elevation into an artificial 27 m high wall at this portal.
pub fn namwirye_approach(b: &Batch, a: f64, z: f64, st: &Platform) {
    let c = &b.course;
    let gap = gap_at(c, (a + z) / 2.);
    b.sweep(Mat::STONE, a, z, &[P(-3., -0.48), P(gap + 3., -0.48)], 0x817968, 2., 3.2);
    for side in [-1., 1.] {
        let axis = |_: f64| if side > 0. { gap } else { 0. };
        let bank =
            [P(1.72, -0.31), P(2.53, -0.44), P(3.06, -0.48), P(4.8, -1.64), P(9.1, -8.2), P(13., -17.)].map(|[x, y, k]| [side * x, y, k]);
        b.sweep_with(Mat::STONE, a, z, &bank, 0x8e8571, 2., 2., Sweep { shift: Some(&axis), ..Sweep::default() });
        verge(b, a, z, side, &axis, false);
        let u = axis(0.) + side * 2.18;
        b.sweep(Mat::CEMENT, a, z, &[P(u - 0.18, -0.43), P(u - 0.18, -0.23), P(u + 0.18, -0.23), P(u + 0.18, -0.43)], 0xbcb7aa, 1., 3.2);
        let edge = axis(0.) + side * 3.13;
        b.sweep(
            Mat::BASE,
            a,
            z,
            &[P(edge, -0.7), P(edge, 0.29), P(edge + side * 0.17, 0.29), P(edge + side * 0.17, -0.7)],
            0x97958d,
            1.,
            3.2,
        );
        boundary(b, a, z, st, side, edge);
        let first = ((a - st.d) / 3.).ceil();
        let mut j = first;
        while st.d + 3. * j < z {
            b.box_(Mat::STEEL, st.d + 3. * j, edge, 0.76, 0.067, 1.24, 0.071, ALUMINIUM);
            j += 1.;
        }
        for h in [0.64, 1.09, 1.37] {
            b.sweep(Mat::STEEL, a, z, &[P(edge, h), P(edge, h + 0.042)], ALUMINIUM, 1., 3.2);
        }
    }
    supports(a, z, |d, _| support(b, d, &[0., gap], -2.72, gap + 2.72));
}

#[cfg(test)]
mod tests {
use super::*;
    use crate::oracle::{Value, check};
    use crate::scene::guro_yard::fixture::{KIT, bench, drawn, labels, station};
    use crate::scene::gyeongwon_yard::fixture::{chunks, course, floor, sides};

    #[test]
    fn same_as_web() {
        check("scene/namwirye", |_, input| {
            let c = course(input);
            let st = station(&c, "821");
            Value::object([
                ("hall", drawn(&c, |b| namwirye_station(b, st, &sides(&c, st), &labels(&KIT), floor(&c), gap_at(&c, st.d), &bench(b)))),
                ("track", chunks(&c, st.d - 660., st.d + 660., 60., |b, a, z| namwirye_approach(b, a, z, st))),
            ])
        });
    }
}

/// Glazed waiting room against the windows, with tiled corner posts and a
/// grey fascia. From a station photograph. Position and size are estimates.
fn waiting_room(b: &Batch, a: f64, z: f64, back: f64, s: f64, f: f64) {
    let front = back - s * 2.1;
    let mid = (a + z) / 2.;
    let cross = (back + front) / 2.;
    let head = f + 2.5;
    b.box_(Mat::PAINT, mid, front, head + 0.24, 0.1, 0.48, z - a, 0x6f6b7a);
    for d in [a, z] {
        b.box_(Mat::PAINT, d, cross, head + 0.24, 2.1, 0.48, 0.1, 0x6f6b7a);
    }
    b.box_(Mat::BASE, mid, cross, head + 0.46, 2.1, 0.06, z - a, IVORY);
    for d in [a + 0.24, z - 0.24] {
        b.box_(Mat::BASE, d, front, f + 1.5, 0.48, 3., 0.48, 0xe6ddcd);
    }
    let pane = |d: f64, x: f64, w: f64, l: f64| {
        b.box_(Mat::GLASS, d, x, f + 1.72, w, 1.56, l, 0xd8ecec);
        b.box_(Mat::PAINT, d, x, f + 0.5, w, 0.88, l, 0xbfd6d0);
        b.box_(Mat::PAINT, d, x, f + 1.18, w + 0.012, 0.06, l, 0x2c4c9c);
    };
    pane(mid, front, 0.03, z - a - 0.96);
    for d in [a, z] {
        pane(d, (back + front + s * 0.24) / 2., 1.86, 0.03);
    }
    for i in js::range(1., 4.) {
        b.box_(Mat::STEEL, a + 0.48 + (z - a - 0.96) * i / 4., front, f + 1.25, 0.06, 2.5, 0.05, ALUMINIUM);
    }
    for d in [a, z] {
        b.box_(Mat::STEEL, d, cross, f + 1.25, 0.05, 2.5, 0.06, ALUMINIUM);
    }
    b.box_(Mat::STRIP, mid, cross, head + 0.4, 0.12, 0.04, z - a - 1., 0xf8f6e5);
}
