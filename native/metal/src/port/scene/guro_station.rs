//! src/scene/guro-station.ts
use super::platform_details::{platform_details, PlatformDetails};
use super::station_survey::{station_survey, Survey};
use crate::course::{Course, Platform};
use crate::js;
use crate::material::Mat;
use crate::scene::board_sizes::hang_board;
use crate::scene::geometry::{Batch, HALF, P, PI, Sweep, WHITE};
use crate::scene::guro_yard::{guro_layout, guro_station};
use crate::scene::open_station::Apron;
use crate::scene::platform_finish::ROOF_DECK;
use crate::scene::signs::Signs;
use crate::scene::stations::gate_room::{GateRoom, bands, column, panels};
use crate::scene::stations::landing::{HEAD, Hollow};

// OSM 311747051, 311747054, 311747052, 311747057, 311747055.
// Face 1 is on the north side. Each of the other four islands serves
// a pair of tracks. Keep the ordering independent of the driver's view.
pub fn guro_aprons(c: &Course, st: &Platform) -> Vec<Apron> {
    let p = guro_layout(c, guro_station(c).unwrap()).unwrap().positions;
    let s = c.dir;
    let e = st.edge;
    let span = |a: f64, b: f64, fence: f64| Apron { left: js::min(a, b), right: js::max(a, b), fence };
    let first = span(p[0] + s * e, p[0] + s * 9.16, s);
    std::iter::once(first).chain([1, 3, 5, 7].map(|i: usize| span(p[i] - s * e, p[i + 1] + s * e, 0.))).collect()
}

const IVORY: u32 = 0xe0e0d9;
const FRAME: u32 = 0x9ea8a6;
const PANE: u32 = 0x39494f;
const GREEN: u32 = 0x53776f;
const TRANSFER: f64 = -21.6;
const DECK: f64 = 7.46;
/// Where the stairs up to the ticket hall end on each platform.
fn final_stair(platform: usize) -> f64 {
    if platform < 2 { 124.2 } else { 129.4 }
}
fn flight(b: &Batch, at: &dyn Fn(f64) -> f64, q: f64, start: f64, end: f64, w: f64, f: f64) {
    let a = at(start);
    let z = at(end);
    let rise = DECK - f;
    let run = z - a;
    #[cfg(test)]
    super::props::placing::platform::clear::flight([a, z], q, 0.);
    let mid = (a + z) / 2.;
    let length = js::hypot(&[rise, run]);
    let pitch = js::atan(rise / run);
    let steps = js::ceil(rise / 0.17);
    for i in js::range(0., steps) {
        let d = a + run * (i + 0.5) / steps;
        let h = f + rise * (i + 1.) / steps;
        b.box_(Mat::CEMENT, d, q, h - 0.133, w, 0.267, js::abs(run) / steps + 0.015, 0xb8bab6);
    }
    b.box_r(Mat::BASE, mid, q, (f + DECK) / 2. - 0.36, w + 0.24, 0.41, length + 0.25, IVORY, 0., pitch, 0.);
    b.box_r(Mat::BASE, mid, q, (f + DECK) / 2. + 3.17, w + 0.56, 0.18, length + 0.27, FRAME, 0., pitch, 0.);
    for side in [-1., 1.] {
        let u = q + side * (w / 2. + 0.06);
        let h = (f + DECK) / 2.;
        b.box_r(Mat::BASE, mid, u, h + 0.56, 0.159, 1.44, length, IVORY, 0., pitch, 0.);
        b.box_r(Mat::STEEL, mid, u, h + 2.14, 0.076, 1.67, length, PANE, 0., pitch, 0.);
        b.box_r(Mat::BASE, mid, u, h + 3.01, 0.23, 0.4, length, IVORY, 0., pitch, 0.);
        b.rod(Mat::STEEL, b.coord(a, u - side * 0.139, f + 0.92), b.coord(z, u - side * 0.139, DECK + 0.92), 0.04, FRAME, 0.);
        for j in (0..=9).map(f64::from) {
            let d = a + run * j / 9.;
            let y = f + rise * j / 9.;
            b.box_(Mat::PAINT, d, u, y + 2.1, 0.124, 2.07, 0.099, IVORY);
        }
    }
    for i in (1..=3).map(f64::from) {
        b.box_r(Mat::LAMP, a + run * i / 4., q, f + rise * i / 4. + 3., 0.11, 0.055, 1.49, 0xe2f0f4, 0., pitch, 0.);
    }
}

fn canopy(
    b: &Batch,
    st: &Platform,
    at: &dyn Fn(f64) -> f64,
    apron: &Apron,
    q: f64,
    front: f64,
    end: f64,
    f: f64,
    active: bool,
    labels: &Signs,
    bench: &dyn Fn(f64, f64, f64),
    survey: Survey,
    detail: PlatformDetails,
    [back, front_of]: [f64; 2],
) {
    let plinth = detail.base_height.unwrap_or(0.58);
    let frame_paint = survey.beam.unwrap_or(GREEN);
    let w = apron.right - apron.left;
    let ridge = 5.23;
    let h = 4.77;
    let navy = 0x356a9f;
    // Leave the centre clear above the glazed stairs, preserving the
    // narrow covered strips at each platform edge for changing trains.
    for side in [-1., 1.] {
        let edge = q + side * (w / 2. + 0.32);
        let inner = q + side * 1.58;
        let slope = |x: f64| ridge - (ridge - h) * js::abs(x - q) / (w / 2. + 0.32);
        for [a, z, left] in [[-101.5, front - 13.5, q], [front - 13.5, front + 14.4, inner], [front + 14.4, end, q]] {
            let start = js::min(at(a), at(z));
            let last = js::max(at(a), at(z));
            let top = slope(left);
            b.sweep(
                Mat::PAINT,
                start,
                last,
                &[P(left, top), P(edge, h), P(edge, h - 0.14)],
                0x5285ac,
                1.,
                3.2,
            );
            b.sweep_with(
                ROOF_DECK,
                start,
                last,
                &[P(edge, h - 0.14), P(left, top - 0.14)],
                detail.ceiling.unwrap_or(0x5285ac),
                0.8,
                3.2,
                Sweep { lum: Some(&|_, _, _| 2.6), ..Sweep::default() },
            );
        }
        let a = js::min(at(-101.5), at(end));
        let z = js::max(at(-101.5), at(end));
        b.sweep(Mat::BASE, a, z, &[P(edge, h - 0.284), P(edge, h + 0.041), P(edge - side * 0.06, h + 0.041)], navy, 1., 3.2);
        let strip = edge - side * 1.05;
        b.sweep(
            Mat::STEEL,
            a,
            z,
            &[P(strip - 0.1, h - 0.23), P(strip - 0.1, h - 0.08), P(strip + 0.1, h - 0.08), P(strip + 0.1, h - 0.23)],
            frame_paint,
            1.,
            3.2,
        );
        for t in js::upto(-99.8, end - 1.6, 3.3) {
            b.box_(Mat::LAMP, at(t), strip, h - 0.257, 0.142, 0.058, 3.07, 0xd9e7ed);
        }
    }
    let mut sold = false;
    for i in (0..29).map(f64::from) {
        let t = -98.2 + i * 7.13;
        let d = at(t);
        // Nor in front of the first treads.
        if js::abs(t - front) < 16.5 {
            continue;
        }
        b.box_(Mat::PAINT, d, q, (h + f) / 2., 0.34, h - f, 0.34, survey.post_color.unwrap_or(GREEN));
        b.box_(Mat::STEEL, d, q, f + plinth / 2., 0.42, plinth, 0.42, survey.base.unwrap_or(0x85898a));
        b.box_(Mat::BASE, d, q, h - 0.102, w + 0.56, 0.18, 0.159, frame_paint);
        for side in [-1., 1.] {
            b.rod(Mat::PAINT, b.coord(d, q, h - 1.27), b.coord(d, q + side * 1.58, h - 0.18), 0.088, frame_paint, 0.127);
            b.face(labels.pole, d, q + side * 0.176, f + 1.6, 0.311, 0.51, side * HALF, WHITE, 0.);
        }
        let pos = at(t + 3.58);
        if js::abs(t + 3.58 - front) < 16.41 || t > 94. {
            continue;
        }
        if !sold && i % 3. == 2. && t > 20. {
            sold = super::props::placing::platform::machine_row_along(b, &st.stop.code, pos, q, front_of, f, b.course.dir);
        }
        if i % 3. == 0. {
            b.box_(Mat::BASE, pos, q, h - 0.85, 0.12, 0.733, 3.71, 0x384b57);
            for k in [-1., 1.] {
                b.box_(Mat::STEEL, pos + k * 1.26, q, h - 0.38, 0.047, 0.73, 0.063, FRAME);
                b.face(labels.name_for(k > 0.), pos, q + k * 0.067, h - 0.85, 3.59, 0.701, k * HALF, WHITE, 0.);
            }
        } else if i % 3. == 1. {
            bench(pos, q, back);
        } else if active && i % 2. == 0. {
            hang_board(b, st, labels.led, pos, q, f, h, 0.);
        } else if active {
            b.box_(Mat::RUBBER, pos, q, h - 0.94, 2.46, 0.71, 0.16, 0x1a2528);
            for k in [-1., 1.] {
                b.face(
                    labels.platform,
                    pos + k * 0.09,
                    q,
                    h - 0.94,
                    2.4,
                    0.64,
                    if k == 1. { PI } else { 0. },
                    WHITE,
                    0.,
                );
                b.box_(Mat::STEEL, pos, q + k * 0.89, h - 0.44, 0.047, 0.78, 0.051, FRAME);
            }
        }
    }
    let start = at(end);
    b.box_(Mat::BASE, start, q, f + 2.53, 2.42, 0.614, 0.153, 0x172336);
    let s = b.course.dir;
    b.face(labels.exit, start - s * 0.089, q, f + 2.53, 2.31, 0.55, if s > 0. { 0. } else { PI }, WHITE, 0.);
}

// Relative to the shared platform centre. Positive t points towards
// Guil / Gasan; u is positive towards Gyeongin-ro (platform 1).
pub fn build_guro(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, f: f64, bench: &dyn Fn(f64, f64, f64)) {
    let detail = platform_details(&b.course.line.code, &st.stop.code, 0.);
    let survey = station_survey(&b.course.line.code, &st.stop.code);
    let c = &b.course;
    let s = c.dir;
    let d = guro_station(c).unwrap();
    let at = |t: f64| d + t * s;
    let layout = guro_layout(c, d).unwrap();
    let (p, player) = (layout.positions, layout.player);
    let x = |u: f64| p[2] + s * (u - 0.3);
    let grade = |t: f64| c.surface_level(at(t)) - c.frame(at(t)).y - 0.24;
    let centres: Vec<f64> = aprons.iter().map(|a| (a.left + a.right) / 2.).collect();
    let beam = |t: f64, q: f64, y: f64, w: f64, h: f64, l: f64, color: u32| b.box_(Mat::BASE, at(t), q, y, w, h, l, color);
    let ground = |t: f64, q: f64, w: f64, l: f64, top: f64| {
        let bottom = grade(t);
        b.box_(Mat::CEMENT, at(t), q, (bottom + top) / 2., w, top - bottom, l, 0xb9b9b1);
    };
    // The ticket hall (OSM 252928033) spans the tracks beyond the last
    // doors. Roof breaks and stair enclosures follow the KORAIL cab views
    // vVKWyFbRGKY 48:16 / S9hQu2RW5nw 31:20. Heights are estimated.
    let wing = |a: f64, z: f64, l: f64, r: f64, color: u32, hollow: Option<&Hollow>| {
        let t = (a + z) / 2.;
        let q = x((l + r) / 2.);
        let w = r - l;
        let len = z - a;
        beam(t, q, 6.99, w, 0.96, len, 0xbebdb5);
        match hollow {
            Some(hollow) => {
                hollow.box_(b, Mat::BASE, at(t), q, 9.36, w, 3.82, len, IVORY);
                hollow.room.shell(b, HEAD);
                panels(b, &hollow.room, hollow.room.floor + HEAD);
                bands(b, &hollow.room, 7.2, at(136.2));
            }
            None => beam(t, q, 9.36, w, 3.82, len, IVORY),
        }
        beam(t, q, 11.34, w + 0.53, 0.34, len + 0.58, 0xc5c8c3);
        b.box_(Mat::PAINT, at(t), q, 11.58, w + 0.23, 0.18, len + 0.28, color);
        for u in [l, r] {
            beam(t, x(u), 11.75, 0.21, 0.41, len + 0.62, FRAME);
        }
        for i in js::upto(l + 1.22, r - 0.5, 1.22) {
            beam(t, x(i), 11.684, 0.037, 0.04, len + 0.1, 0x9ea5a6);
        }
        for i in js::upto(a + 0.3, z, 1.64) {
            beam(i, q, 6.36, w, 0.30, 0.21, 0x676b69);
        }
        for v in [a, z] {
            beam(v, q, 11.18, w + 0.48, 0.18, 0.68, 0xb2b5b2);
            beam(v, q, 11.51, w + 0.52, 0.49, 0.45, IVORY);
        }
    };
    // Its three parts are one room, with a door for the stairs of each platform.
    for (a, l, r, color, [near, far]) in [(124.1, 2., 21.4, 0x55798a, [0., 0.2]), (129.6, -30.1, 2., 0x4482a0, [0., 0.]), (128.7, -58.6, -30.1, 0x74645a, [0.2, 0.])] {
        let [lo, hi] = [x(l), x(r)].map(|x| x * s);
        let mut hall = Hollow::new([at(a + 0.2), at(143.7)], [x(l + near), x(r - far)], DECK + 0.02);
        for (i, &q) in centres.iter().enumerate().filter(|(_, q)| **q * s > lo && **q * s < hi) {
            hall = hall.door(at(final_stair(i)), q, 3.41);
        }
        wing(a, 143.9, l, r, color, Some(&hall));
    }
    // The free passage runs along the far wall, past gates in the middle of a
    // fence, between round white columns (photographs 19203, 26851, 30586).
    let [lo, hi] = [x(-58.4), x(21.2)];
    let floor = DECK + 0.02;
    GateRoom { gate: at(138.9), out: s, x: [js::min(lo, hi), js::max(lo, hi)], floor, lanes: 7., blue: false }.build(b, st, labels);
    for u in js::upto(-54., 20., 7.2) {
        column(b, at(134.6), x(u), floor, HEAD, true);
    }
    for [a, z, l, r] in [[124.7, 168.9, 21.4, 35.7], [127.4, 160.1, -77.4, -58.6], [83.5, 127.4, -72.5, -58.6]] {
        wing(a, z, l, r, 0x818888, None);
        let t = (a + z) / 2.;
        let q = x((l + r) / 2.);
        ground(t, q, r - l, z - a, 6.53);
        for side in [-1., 1.] {
            let u = x(if side < 0. { l - 0.06 } else { r + 0.06 });
            beam(t, u, 3.43, 0.09, 6.17, z - a, IVORY);
            b.box_(Mat::STEEL, at(t), u, 9.32, 0.14, 1.85, z - a - 2.2, PANE);
            for i in js::upto(a + 1.2, z - 1., 1.42) {
                beam(i, u, 9.32, 0.2, 1.87, 0.07, FRAME);
            }
            for i in js::upto(a + 2.4, z - 2., 5.2) {
                b.box_(Mat::STEEL, at(i), u, 4.66, 0.15, 0.64, 2.46, PANE);
                beam(i, u, 4.66, 0.21, 0.65, 0.08, IVORY);
                if r < 0. && side > 0. {
                    beam(i, u + s * 0.23, 3.69, 0.45, 0.79, 1.3, 0xb9c2bc);
                    for j in (-2..=2).map(f64::from) {
                        beam(i, u + s * 0.47, 3.69 + j * 0.106, 0.043, 0.035, 1.08, 0x606867);
                    }
                }
            }
            let v = if side > 0. { z } else { a };
            b.box_(Mat::STEEL, at(v + side * 0.081), q, 9.43, r - l - 2.1, 1.74, 0.142, PANE);
            for i in js::upto(l + 1.16, r - 1., 1.5) {
                beam(v + side * 0.15, x(i), 9.43, 0.114, 1.78, 0.095, FRAME);
            }
            if side > 0. {
                b.box_(Mat::STEEL, at(v + 0.086), q, 2.24, r - l - 2.1, 4.56, 0.21, PANE);
                beam(v + 1.49, q, 4.61, r - l, 0.22, 3.09, 0xabb4b7);
                for i in js::upto(l + 1.23, r - 1., 1.68) {
                    beam(v + 0.2, x(i), 2.29, 0.122, 4.63, 0.091, FRAME);
                }
            }
        }
    }
    // A single short dark window over each pair of tracks, with deeper
    // haunches at the piers. The rear face is visible from the branch.
    for [i, j, t] in [[0., 1., 124.1], [2., 3., 129.6], [4., 5., 129.6], [6., 7., 128.7], [8., 10., 128.7]] {
        let q = (p[i as usize] + p[j as usize]) / 2.;
        for side in [-1., 1.] {
            let end = if side < 0. { t } else { 143.9 };
            b.box_(Mat::LIGHT, at(end + side * 0.068), q, 9.51, 3.56, 1.48, 0.156, 0x3f5059);
            b.box_(Mat::LIGHT, at(end + side * 0.147), q, 10.05, 1.54, 0.054, 0.022, 0x91a3ab);
            for k in [-1., 1.] {
                beam(end + side * 0.16, q + k * 0.88, 9.51, 0.079, 1.53, 0.055, FRAME);
                beam(end + side * 0.13, q, 9.51 + k * 0.78, 3.83, 0.108, 0.21, FRAME);
                let edge = (if k == s { p[i as usize] } else { p[j as usize] }) + k * 3.72;
                b.rod(Mat::BASE, b.coord(at(end), edge, 6.09), b.coord(at(end), edge - k * 3.08, 6.54), 0.23, IVORY, 0.43);
            }
        }
    }
    // OSM 842067227 is a separate, much narrower enclosed transfer
    // bridge; its ten stairways (842067228–37) run in opposing pairs.
    let outer = centres[0] + s * 2.08;
    let inner = centres[4] - s * 2.08;
    let w = js::abs(outer - inner);
    let mid = (outer + inner) / 2.;
    beam(TRANSFER, mid, 6.97, w, 0.99, 6.24, 0xb4b2a9);
    let mut bridge = Hollow::new([at(TRANSFER - 2.85), at(TRANSFER + 2.85)], [outer - s * 0.2, inner + s * 0.2], DECK + 0.02);
    for &q in &centres {
        for side in [-1., 1.] {
            bridge = bridge.door(at(TRANSFER + side * 3.1), q, 2.52);
        }
    }
    let beside = |key: Mat, t: f64, q: f64, y: f64, w: f64, h: f64, l: f64, color: u32| bridge.box_(b, key, at(t), q, y, w, h, l, color);
    beside(Mat::BASE, TRANSFER, mid, 9.07, w, 3.27, 6.21, IVORY);
    bridge.room.finish(b);
    beam(TRANSFER, mid, 10.79, w + 0.59, 0.23, 6.86, FRAME);
    for side in [-1., 1.] {
        let t = TRANSFER + side * 3.16;
        beam(t, mid, 6.39, w, 0.34, 0.28, 0x777d7b);
        beside(Mat::STEEL, t, mid, 9.56, w - 0.49, 1.51, 0.155, PANE);
        beside(Mat::BASE, t, mid, 8.79, w, 0.105, 0.33, FRAME);
        let n = js::ceil(w / 1.53);
        for j in js::range(0., n) {
            let u = mid + (j + 0.5 - n / 2.) * (w - 0.46) / n;
            beside(Mat::BASE, t, u - w / (2. * n), 9.56, 0.113, 1.53, 0.24, IVORY);
            if j % 2. == 0. {
                beside(Mat::LIGHT, t + side * 0.083, u, 9.56, w / n - 0.23, 1.34, 0.05, 0x82908e);
            }
        }
    }
    for (i, apron) in aprons.iter().enumerate() {
        let i = i as f64;
        let q = centres[i as usize];
        let width = apron.right - apron.left;
        let end = final_stair(i as usize);
        let front = TRANSFER + (2. - i) * 0.12;
        for side in [-1., 1.] {
            let t = front + side * 3.05;
            flight(b, &at, q, t + side * (if side > 0. { 12.14 } else { 11.23 }), t, 2.52, f);
            beam(t, q, 4.18, 2.94, 6.56, 0.39, IVORY);
        }
        // The final stair rises beyond the last screen door, not within
        // the ordinary waiting area. Keep service rooms over each island.
        let ext = end - 105.0;
        ground(105. + ext / 2., q, width - 0.06, ext + 0.1, f - 0.11);
        beam(105. + ext / 2., q, f - 0.061, width, 0.13, ext + 0.1, 0xb0ada5);
        flight(b, &at, q, end - 16.7, end, 3.41, f);
        ground(end - 3.25, q, 3.78, 6.63, 4.53);
        ground((end + 144.) / 2., q, 4.18, 144.4 - end, 6.53);
        // Service rooms fill the triangular spaces under the stair flights.
        // Narrow grilles face the tracks, below the inclined window ribbon.
        for j in (0..10).map(f64::from) {
            let h = f + j * 0.63;
            beam(end - 15.6 + j * 1.7, q, (h + f) / 2., 3.48, h - f + 0.24, 1.76, IVORY);
        }
        beam(144.15, q, 3.16, 4.29, 6.51, 0.29, IVORY);
        beam(144.39, q, 1.44, 1.49, 2.85, 0.22, 0x818481);
        beam(144.44, q, 3.06, 2.45, 0.16, 1.09, 0xb7aea5);
        for side in [-1., 1.] {
            let u = q + side * 2.1;
            beam((end + 144.) / 2., u, 3.4, 0.094, 6.2, 144.4 - end, IVORY);
            for j in (0..3).map(f64::from) {
                let t = end + 2.1 + 4.26 * j;
                b.box_(Mat::STEEL, at(t), u + side * 0.057, 2.81, 0.083, 0.91, 2.17, PANE);
                beam(t, u + side * 0.102, 2.81, 0.047, 0.94, 0.068, FRAME);
                beam(t, u + side * 0.119, 2.32, 0.12, 0.092, 2.28, FRAME);
            }
            for j in (0..3).map(f64::from) {
                b.box_(Mat::STEEL, at(end - 1.13 - j * 2.37), q + side * 1.9, 2.09, 0.072, 0.76, 1.25, PANE);
            }
            for t in [end + 0.52, 143.49] {
                beam(t, u, 3.29, 0.6, 6.67, 0.81, IVORY);
            }
            beam(143.58, u + side * 0.26, 3.21, 0.118, 6.51, 0.19, FRAME);
        }
        if i == 0. {
            let u = q + s * 3.56;
            for y in [0.38, 0.73, 1.09] {
                // Short lengths, since the platform curves.
                for t in js::upto(-105., 105., 6.) {
                    b.pipe(Mat::STEEL, at(t), at(t + 6.), u, f + y, 0.042, FRAME);
                }
            }
            for t in js::through(-105., 105., 2.) {
                beam(t, u, f + 0.59, 0.061, 1.18, 0.061, FRAME);
            }
        }
        let active = player < 9. && js::abs(q) < width / 2. + st.edge + 0.01;
        // The backs of the seats and the fronts of the machines keep their sides
        // on the ground, whichever track the train is on. Platform 1 has a fence
        // on the outside.
        let sides = [if i < 2. { s } else { -s }, if i == 0. { -s } else { s }];
        canopy(b, st, &at, apron, q, front, end - 16.7, f, active, labels, bench, survey, detail, sides);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::guro_yard::fixture::{KIT, bench, course, drawn, labels, platforms, station};

    #[test]
    fn same_as_web() {
        crate::oracle::check("scene/guro-station", |_, input| {
            let (c, f) = (course(input), input["f"].num());
            let st = station(&c, "141");
            let aprons = guro_aprons(&c, st);
            let model = drawn(&c, |b| build_guro(b, st, &aprons, &labels(&KIT), f, &bench(b)));
            vec![platforms(&aprons), model].into()
        });
    }
}
