//! `src/scene/stations/seohae.ts`.
use crate::scene::open_concrete;
use super::bridge_hall::{clad_shell, deck_reach, plan_deck_hall};
use super::incheon1::{board, climb};
use super::incheon2::seat;
use super::neighbour::{hall_aprons, hall_sides, neunggok_hall};
use super::over_halls::HallLook;
use super::seohae_guide::{daegok_board, neunggok_board};
use crate::course::{Course, Platform};
use crate::js;
use crate::material::Mat;
use crate::scene::track_boards::hang_track_boards;
use crate::scene::concourse::Hall;
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::platform_details::platform_details;
use crate::scene::props::placing::platform::ends_more;
use crate::scene::signs::Signs;
use crate::scene::station_survey::station_survey;

// Seohae Line islands on the surface. Photographs are linked from
// docs/seoul-elevated-platforms.md. All sizes are estimates.
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// Daegok: thick cream columns in pairs under an arched middle bay.
    Vault,
    /// Neunggok: one row of grey columns, roof rising to either edge.
    Wings,
}
pub fn seohae(c: &Course, st: &Platform) -> Option<Kind> {
    if c.line.code != "Ki" || !st.outside {
        return None;
    }
    match &*st.stop.code {
        "S11" => Some(Kind::Vault),
        "S12" => Some(Kind::Wings),
        _ => None,
    }
}

/// The islands at Neunggok have screen doors only along the outer roads.
/// The other edge keeps short hoops of steel railing with gaps between them
/// (photographed in 2023 and 2025).
pub fn bar_edge(c: &Course, st: &Platform) -> bool {
    seohae(c, st) == Some(Kind::Wings) && st.siding.as_deref() == Some("outer")
}
pub fn bar_fence(b: &Batch, a: f64, z: f64, edge: f64, out: f64, f: f64) {
    const STEEL: u32 = 0xb4b6b3;
    let x = edge - out * 0.36;
    let n = js::round((z - a) / 4.9);
    let pitch = (z - a) / n;
    let l = 3.1;
    for i in js::range(0., n) {
        let m = a + (i + 0.5) * pitch;
        let p = |d: f64, h: f64| b.coord(d, x, f + h);
        for k in [-1., 1.] {
            b.pole(Mat::STEEL, m + k * l / 2., x, f + 0.5, 0.027, 1., STEEL);
            b.box_(Mat::STEEL, m + k * l / 2., x, f + 0.01, 0.13, 0.02, 0.13, 0x8b8d8b);
            b.rod(Mat::STEEL, p(m + k * l / 2., 1.), p(m + k * (l / 2. - 0.13), 1.12), 0.027, STEEL, 0.);
        }
        b.rod(Mat::STEEL, p(m - l / 2. + 0.13, 1.12), p(m + l / 2. - 0.13, 1.12), 0.027, STEEL, 0.);
        for h in [0.16, 0.96] {
            b.box_(Mat::STEEL, m, x, f + h, 0.032, 0.032, l, STEEL);
        }
        for j in js::range(1., 16.) {
            b.box_(Mat::STEEL, m - l / 2. + j * l / 16., x, f + 0.56, 0.018, 0.8, 0.018, STEEL);
        }
    }
}

const PAIR: f64 = 1.85;
/// First tread, from the middle of the platform.
const FOOT: f64 = -7.8;
/// The platform roof is open over the stairs from where heads reach it up to
/// the hall, which covers the gap.
const SLOT: [f64; 2] = [-5.4, 6.7];
const SLOT_HALF: f64 = 1.25;
#[allow(clippy::too_many_arguments)]
pub fn seohae_station(b: &Batch, st: &Platform, kind: Kind, aprons: &[Apron], labels: &Signs, f: f64, a: f64, z: f64) {
    let lo = aprons[0].left;
    let hi = aprons[aprons.len() - 1].right;
    b.sweep(Mat::CEMENT, a, z, &[P(lo, -1.36), P(lo, -0.42), P(hi, -0.42), P(hi, -1.36)], 0x767771, 2.2, 3.2);
    for apron in aprons {
        island(b, st, kind, apron, labels, f, a, z);
    }
    if neunggok_hall(&b.course, st) {
        // The model of the Gyeongui Line builds the walls and the floor, open over the stairs of
        // both lines. Here the hall is only planned, for somebody inside.
        let under = hall_aprons(&b.course, st, aprons);
        let [left, right] = hall_sides(&b.course, st, &under, [lo, hi]);
        plan_deck_hall(&b.course, st, &under, left, right);
        wavy_roof(b, st, lo, hi);
        return;
    }
    if let Some(hall) = plan_deck_hall(&b.course, st, aprons, lo, hi) {
        building(b, st, lo, hi, kind, &hall);
    }
}

#[allow(clippy::too_many_arguments)]
fn island(b: &Batch, st: &Platform, kind: Kind, &Apron { left, right, .. }: &Apron, labels: &Signs, f: f64, a: f64, z: f64) {
    let survey = station_survey("Ki", &st.stop.code);
    let vault = kind == Kind::Vault;
    let c = (left + right) / 2.;
    let half = (right - left) / 2.;
    let near = left <= st.edge + 0.05 && right >= -st.edge - 0.05;
    let detail = platform_details("Ki", &st.stop.code, if near { b.course.dir } else { -b.course.dir });
    let beam = detail.beam.or(survey.beam).unwrap_or(0x938777);
    let ceiling = detail.ceiling.or(survey.ceiling).unwrap_or(0x736961);
    let edge = half + 0.35;
    let y = |u: f64| {
        let u = js::abs(u);
        if !vault {
            4.62 + 0.98 * js::pow(u / edge, 0.8)
        } else if u < PAIR {
            4.72 + 0.86 * (1. - js::pow(u / PAIR, 2.))
        } else {
            4.72 + 0.62 * js::pow((u - PAIR) / (edge - PAIR), 0.7)
        }
    };
    let line = |us: &[f64], lift: f64, shade: f64| us.iter().map(|&u| P3(c + u, y(u) + lift, shade)).collect::<Vec<_>>();
    let bays = js::round((z - a) / if vault { 8.6 } else { 7.2 });
    let pitch = (z - a) / bays;
    let slot = SLOT.map(|d| st.d + d);
    let over_stairs = |d: f64| d > slot[0] && d < slot[1];
    // Strips of the roof along the platform, in two halves beside the slot.
    let strips = |u: f64, v: f64, us: &[f64], lay: &dyn Fn(f64, f64, &[f64])| {
        for [p, q] in [[u, js::min(v, slot[0])], [js::max(u, slot[1]), v]] {
            if q - p > 0.01 {
                lay(p, q, us);
            }
        }
        let (p, q) = (js::max(u, slot[0]), js::min(v, slot[1]));
        if q - p > 0.01 {
            let left: Vec<_> = us.iter().copied().filter(|u| *u < -SLOT_HALF - 0.01).chain([-SLOT_HALF]).collect();
            let right: Vec<_> = [SLOT_HALF].into_iter().chain(us.iter().copied().filter(|u| *u > SLOT_HALF + 0.01)).collect();
            for half in [left, right].iter().filter(|half| half.len() > 1) {
                lay(p, q, half);
            }
        }
    };
    let skin = |u: f64, v: f64, us: &[f64], lift: f64, color: u32| {
        strips(u, v, us, &|p, q, us| b.sweep(Mat::BASE, p, q, &line(us, lift, 1.), color, 1., 5.));
    };
    let soffit = |u: f64, v: f64, us: &[f64]| {
        strips(u, v, us, &|p, q, us| b.sweep(Mat::BASE, p, q, &line(us, 0., 1.25), tint(ceiling, 3.4), 1., 5.));
    };
    if vault {
        let far = (edge + PAIR) / 2.;
        let us = [-edge, -far, -PAIR, -1.25, -0.6, 0., 0.6, 1.25, PAIR, far, edge];
        skin(a, z, &us, 0.2, 0x8f8d88);
        soffit(a, z, &us);
    } else {
        let us = [-edge, -edge * 0.62, -edge * 0.3, -0.12, 0.12, edge * 0.3, edge * 0.62, edge];
        let grey = 0x9aa1a3;
        for i in js::range(0., bays) {
            // Yellowed translucent sheets in the middle of each bay.
            let d = a + i * pitch;
            let m = d + pitch / 2.;
            for [u, v] in [[d, m - 1.15], [m + 1.15, d + pitch]] {
                skin(u, v, &us, 0.12, grey);
                soffit(u, v, &us);
            }
            for s in [-1., 1.] {
                let pane = line(&[s * edge * 0.3, s * edge * 0.62, s * edge * 0.93], 0.06, 1.);
                b.sweep(Mat::GLASS, m - 1.15, m + 1.15, &pane, 0xe9e2b4, 1., 5.);
                b.sweep(Mat::BASE, m - 1.15, m + 1.15, &line(&[s * edge * 0.93, s * edge], 0.1, 1.), grey, 1., 5.);
            }
            skin(m - 1.15, m + 1.15, &[-edge * 0.3, -0.12, 0.12, edge * 0.3], 0.1, grey);
        }
    }
    for s in [-1., 1.] {
        let fascia = [P(c + s * edge, y(edge) - 0.12), P(c + s * edge, y(edge) + 0.24), P(c + s * (edge - 0.08), y(edge) + 0.24)];
        b.sweep(Mat::PAINT, a, z, &fascia, if vault { beam } else { 0xc3c8c9 }, 1., 6.);
    }
    let ribs = if vault { [-3.9, -2.9, -1.15, -0.4, 0.4, 1.15, 2.9, 3.9] } else { [-4., -3., -2., -1., 1., 2., 3., 4.] };
    for u in ribs.into_iter().filter(|u| js::abs(*u) < half) {
        let rib = [P(c + u - 0.04, y(u) - 0.01), P(c + u - 0.04, y(u) - 0.13), P(c + u + 0.04, y(u) - 0.13)];
        let runs = if js::abs(u) < SLOT_HALF + 0.05 { vec![[a, slot[0]], [slot[1], z]] } else { vec![[a, z]] };
        for [p, q] in runs {
            b.sweep(Mat::PAINT, p, q, &rib, beam, 1., 7.);
        }
    }
    // Twin lines of tubes above the platform edges.
    for s in [-1., 1.] {
        let x = c + s * (half - 1.15);
        let h = y(half - 1.15) - 0.34;
        b.sweep(
            Mat::PAINT,
            a + 0.6,
            z - 0.6,
            &[P(x - 0.1, h), P(x - 0.07, h + 0.09), P(x + 0.07, h + 0.09), P(x + 0.1, h)],
            0xd9d9d4,
            1.,
            6.,
        );
        b.sweep(Mat::LAMP, a + 0.6, z - 0.6, &[P(x - 0.055, h - 0.035), P(x + 0.055, h - 0.035)], 0xf4f8ff, 1., 6.);
    }
    let stair = |d: f64| js::abs(d - st.d) < 10.2;
    let outer = half + 0.2;
    for i in js::range(0., bays) {
        let d = a + (i + 0.5) * pitch;
        let open = over_stairs(d);
        let girder = match (vault, open) {
            (true, false) => vec![0., 0.65, 1.3, PAIR, 3.2, outer],
            (true, true) => vec![1.42, PAIR, 3.2, outer],
            (false, false) => vec![0., 1.2, 2.6, outer],
            (false, true) => vec![1.42, 2.6, outer],
        };
        for s in [-1., 1.] {
            for pair in girder.windows(2) {
                let [from, to] = [pair[0], pair[1]].map(|u| b.coord(d, c + s * u, y(u) - 0.22));
                b.rod(Mat::PAINT, from, to, 0.15, beam, 0.17);
            }
        }
        // The arms leave the column in a curve below the girder.
        for &q in if vault || stair(d) { &[-PAIR, PAIR][..] } else { &[0.][..] } {
            let x = c + q;
            let top = y(q) - 0.2;
            if vault {
                b.pole(Mat::BASE, d, x, f + 1.42, 0.36, 2.84, survey.post_color.unwrap_or(0xded6c9));
                b.pole(Mat::BASE, d, x, f + 0.1, 0.375, 0.2, survey.base.unwrap_or(0x716a62));
                b.pole(Mat::RUBBER, d, x, f + 1.46, 0.363, 0.016, 0x8d857a);
                b.box_(Mat::PAINT, d, x, (f + 2.84 + top) / 2., 0.3, top - f - 2.84, 0.3, beam);
            } else {
                b.pole(Mat::BASE, d, x, (f + top) / 2., 0.27, top - f, survey.post_color.unwrap_or(0x9da8b0));
                b.pole(Mat::BASE, d, x, f + 0.12, 0.29, 0.24, 0x7f878b);
            }
            let (reach, down) = if vault { (0.72, 0.62) } else { (1.25, 0.8) };
            for k in [-1., 1.].into_iter().filter(|k| !open || k * q > 0.) {
                let mut from = b.coord(d, x + k * 0.13, top - down);
                for (u, h) in [(0.32, 0.42), (0.66, 0.16), (1., 0.02)] {
                    let to = b.coord(d, x + k * reach * u, y(q + k * reach * u) - 0.24 - h * down);
                    b.rod(Mat::PAINT, from, to, 0.12, beam, 0.14);
                    from = to;
                }
            }
            b.face(Mat::SHADOW, d, x, f + 0.036, 2.1, 2.4, 0., WHITE, -HALF);
        }
        if stair(d) || i == bays - 1. || stair(d + pitch) {
            continue;
        }
        let m = d + pitch / 2.;
        if i % 2. != 0. {
            // Suspended name board, read from both edges of the island.
            let h = f + 2.72;
            b.box_(Mat::STEEL, m, c, h, 0.13, 0.76, 3.46, 0x2d4c78);
            for k in [-1.2, 1.2] {
                b.box_(Mat::STEEL, m + k, c, (h + y(0.)) / 2., 0.05, y(0.) - h, 0.05, 0x5a6064);
            }
            for j in [-1., 1.] {
                b.face(labels.name_for(j == st.side), m, c + j * 0.075, h, 3.36, 0.7, j * HALF, WHITE, 0.);
            }
            continue;
        }
        seat(b, m, c, f);
        if vault && i % 4. == 2. {
            // One board spans the island. Both of its edges have trains, and the
            // Seohae Line keeps to the same one on either island.
            let (q, h) = (d + 1.1, f + 2.98);
            let edges = js::sign(st.edge - c) * if near { 1. } else { -1. };
            b.box_(Mat::STEEL, q, c, h, 4.1, 0.7, 0.2, 0x232b63);
            for k in [-1.7, 1.7] {
                b.box_(Mat::STEEL, q, c + k, (h + 0.35 + y(k)) / 2., 0.07, y(k) - h - 0.35, 0.07, beam);
            }
            for v in [-1., 1.] {
                let key = daegok_board(b, st, near, v * edges * b.course.layout_sign(q) < 0.);
                b.face(key, q + v * 0.105, c, h, 4.02, 0.6, if v > 0. { PI } else { 0. }, WHITE, 0.);
            }
            continue;
        }
        let side = if c > 0. { 1. } else { -1. };
        let (q, x, roof) = (d + 1.1, c - side * (half - 2.05), y(half - 2.05) - 0.2);
        if i % 4. == 0. {
            hang_track_boards(b, st, labels, q, [left, right, 0.], f, &|x| y(x - c) - 0.2, 0.);
        } else {
            if !super::ki_south::neunggok_way(b, st, near, side, [q, x, f + 2.62, roof]) {
                board(b, labels.platform, q, x, f + 2.62, 2.5, 0.484, roof);
            }
        }
    }
    if !vault {
        // Read on the way to the stairs, one board on each side of the columns.
        for v in [-1., 1.] {
            for q in [-1., 1.] {
                let (d, x, h) = (st.d + v * 13.4, c + q * 2.05, f + 2.72);
                b.box_(Mat::STEEL, d, x, h, 2.72, 0.56, 0.12, 0x3c464c);
                for k in [-1., 1.] {
                    let top = y(q * 2.05 + k);
                    b.box_(Mat::STEEL, d, x + k, (h + 0.28 + top) / 2., 0.035, top - h - 0.28, 0.035, 0x5a6064);
                }
                let key = neunggok_board(b, v * q * b.course.layout_sign(d) < 0.);
                b.face(key, d + v * 0.065, x, h, 2.66, 0.52, if v > 0. { PI } else { 0. }, WHITE, 0.);
            }
        }
    }
    climb(b, st.d + FOOT, c, f, 1.);
    b.box_(Mat::RUBBER, st.d - 8.5, c, f + 2.55, 2.3, 0.58, 0.16, 0x24262a);
    b.face(labels.exit, st.d - 8.6, c, f + 2.55, 2.2, 0.5, 0., WHITE, 0.);
    b.face(labels.exit, st.d - 8.4, c, f + 2.55, 2.2, 0.5, PI, WHITE, 0.);
    for k in [-0.8, 0.8] {
        b.box_(Mat::RUBBER, st.d - 8.5, c + k, (f + 2.8 + y(k)) / 2., 0.045, y(k) - f - 2.8, 0.045, 0x24262a);
    }
    glass_case(b, st, c, f, kind);
    for end in [a, z] {
        b.box_(Mat::CEMENT, end, c, (f - 0.51) / 2., 2. * half, f + 0.51, 0.16, 0x777875);
        if ends_more::leaves(b, &st.stop.code, end, js::sign(end - (a + z) / 2.), [left, right], f) {
            continue;
        }
        for h in [0.42, 0.78, 1.14] {
            b.box_(Mat::STEEL, end, c, f + h, 2. * half, 0.045, 0.045, 0xb6babb);
        }
        let n = js::ceil(2. * half / 1.1);
        for j in js::range_to(0., n) {
            b.box_(Mat::STEEL, end, left + 0.05 + j * (2. * half - 0.1) / n, f + 0.58, 0.05, 1.16, 0.05, 0xb0b5b7);
        }
    }
}

/// Glazed cheeks along the rising stair; at Neunggok the panes at the head
/// are teal.
fn glass_case(b: &Batch, st: &Platform, c: f64, f: f64, kind: Kind) {
    let base = st.d + FOOT;
    let (head, frame) = if kind == Kind::Wings { (0x35b6a0, 0xc3c8c9) } else { (0x9fc8c6, 0xb9b3a7) };
    let top = 6.3;
    let h = |t: f64| js::min(top, f + 1.05 + (t - base) / 14.4 * (7.62 - f));
    for s in [-1., 1.] {
        let x = c + s * 1.24;
        for i in js::range(0., 8.) {
            let d = base + 1.8 * i;
            let (u, v) = (h(d), h(d + 1.8));
            b.box_(Mat::PAINT, d, x, (f + top) / 2., 0.07, top - f, 0.09, frame);
            if u < top - 0.05 {
                let color = if i > 4. { head } else { 0xb9d2d4 };
                b.quad(Mat::GLASS, b.coord(d, x, u), b.coord(d + 1.8, x, v), b.coord(d + 1.8, x, top), b.coord(d, x, top), color, 1.);
            }
        }
    }
}

/// The ticket hall across the tracks, over the heads of the stairs.
fn building(b: &Batch, st: &Platform, lo: f64, hi: f64, kind: Kind, hall: &Hall) {
    let wings = kind == Kind::Wings;
    let (wall, glass, trim) = if wings { (0xd4d7d5, 0x57a998, 0xdcdedc) } else { (0xb8b5ad, 0x7f9ea6, 0xc4c1b9) };
    let look = HallLook { wall, glass, trim, frame: Some(0xe2e4e2), vault: None, gable: None };
    clad_shell(b, st, lo, hi, hall, look);
    if wings {
        wavy_roof(b, st, lo, hi);
    }
}
/// Neunggok has a roof that dips and rises again across the tracks.
fn wavy_roof(b: &Batch, st: &Platform, lo: f64, hi: f64) {
    let Some([from, to]) = deck_reach(&b.course, st).map(|reach| reach.map(|d| st.d + d)) else { return };
    let (c, span) = ((lo + hi) / 2., hi - lo + 2.6);
    let foot = 11.97;
    let n = 20.;
    let h = |t: f64| foot + 0.95 + 0.75 * js::sin(2. * PI * t) * js::sign(b.course.dir);
    let p = |t: f64, d: f64, lift: f64| b.coord(d, c - span / 2. - 0.5 + t * (span + 1.), h(t) + lift);
    for j in js::range(0., n) {
        let (t, u) = (j / n, (j + 1.) / n);
        b.quad(open_concrete::roof(b), p(t, from - 0.7, 0.), p(u, from - 0.7, 0.), p(u, to + 0.7, 0.), p(t, to + 0.7, 0.), 0xaeb3b3, 1.);
        for d in [from - 0.7, to + 0.7] {
            b.quad(Mat::BASE, p(t, d, 0.), p(u, d, 0.), p(u, d, -0.22), p(t, d, -0.22), 0xdcdedc, 1.);
        }
        for d in [from, to] {
            let q = |t: f64, y: f64| b.coord(d, c - span / 2. + t * span, y);
            b.quad(Mat::GLASS, q(t, foot), q(u, foot), q(u, h(u) - 0.02), q(t, h(t) - 0.02), 0x6ab7a7, 1.);
        }
    }
    // The ends towards the streets.
    for (t, x) in [(0., c - span / 2.), (1., c + span / 2.)] {
        b.box_(Mat::BASE, (from + to) / 2., x, (foot + h(t)) / 2., 0.12, h(t) - foot, to - from, 0xd4d7d5);
    }
}
