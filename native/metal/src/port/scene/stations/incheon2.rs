//! src/scene/stations/incheon2.ts
//!
//! The elevated stations of Incheon Line 2 share a plan: two side platforms,
//! no posts on them, a roof left open above the tracks and the ticket hall
//! below the deck. Three roofs are told apart in the photographs linked from
//! docs/seoul-elevated-platforms.md. All dimensions are estimated from the
//! people, doors and trains in the pictures.
use crate::scene::open_concrete;
use super::arex_belts;
use super::bridge_hall::end_hall;
use super::geombawi::geombawi_passages;
use super::grand_park::grand_park_bridge;
use super::incheon2_ends::{EndWalk, end_walk, set_back};
use super::incheon2_guide::{incheon2_exit, incheon2_guide};
use super::shell_exits::shell_exits;
use crate::course::{Course, Platform};
use crate::geom::Color;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{keep_hall, station_hall};
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::platform_access::{UNDERPASS_DROP, stair_holes, under_deck, underpass_steps};
use crate::scene::platform_details::platform_details;
use crate::scene::rail_ground::{rail_crosshead, rail_foot};
use crate::scene::signs::Signs;
use crate::scene::station_survey::station_survey;
use crate::scene::way::gap_at;

/// Open band round a post, without the hidden faces of a full disc.
#[allow(clippy::too_many_arguments)]
pub fn band(b: &Batch, key: Mat, d: f64, x: f64, low: f64, high: f64, r: f64, color: u32) {
    let p = |i: f64, y: f64| b.coord(d + r * js::cos(PI * i / 7.), x + r * js::sin(PI * i / 7.), y);
    for i in js::range(0., 14.) {
        b.quad(key, p(i, low), p(i + 1., low), p(i + 1., high), p(i, high), color, 1.);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// Geomdan Oryu, Wanggil: elliptical shed with a window band.
    Shell,
    /// Geomam, Geombawi: shallow steel roof with exposed beams.
    Deck,
    /// Incheon Grand Park: suspended white ceiling, folded green front.
    Hall,
}
pub fn incheon2(c: &Course, st: &Platform) -> Option<Kind> {
    if c.line.code != "Kb" {
        return None;
    }
    match &*st.stop.code {
        "I201" | "I202" => Some(Kind::Shell),
        "I207" | "I208" => Some(Kind::Deck),
        "I226" => Some(Kind::Hall),
        _ => None,
    }
}

const PALE: u32 = 0xe9e8e2;
const ALUMINIUM: u32 = 0x9aa1a6;
const CHARCOAL: u32 = 0x34363a;
const ORANGE: u32 = 0xe07b2c;
const WOOD: u32 = 0x90613a;
const PANE: u32 = 0xb9d2d8;
const CLADDING: u32 = 0xb9bbbd;
const HALL_BOTTOM: f64 = -5.62;
/// How far each bay of the front of Incheon Grand Park swings out.
const SWING: f64 = 1.45;

struct Section<'a> {
    b: &'a Batch,
    st: &'a Platform,
    labels: &'a Signs,
    f: f64,
    a: f64,
    z: f64,
    /// Middle of the track pair, and from there to the outer platform edge.
    c: f64,
    r: f64,
}

#[allow(clippy::too_many_arguments)]
pub fn incheon2_station(b: &Batch, st: &Platform, kind: Kind, aprons: &[Apron], labels: &Signs, f: f64, gap: f64, a: f64, z: f64) {
    let c = gap / 2.;
    let r = aprons[1].right - c;
    let s = &Section { b, st, labels, f, a, z, c, r };
    let holes = stair_holes(&b.course, st, gap).into_iter().map(|[l, r]| [c + l, c + r]);
    under_deck(b, st.d, a, z, c - r, c + r, holes, 0x8e8f8a);
    match kind {
        Kind::Shell => {
            shell(s);
            shell_exits(b, st, f - UNDERPASS_DROP, r - 0.25);
            if st.stop.code == "I201" {
                oryu_rail(b, st, a, z);
            }
        }
        Kind::Deck => {
            deck(s);
            if st.stop.code == "I208" {
                geombawi_passages(b, st, c);
            }
        }
        Kind::Hall => {
            hall(s);
            grand_park_bridge(b, st, c);
        }
    }
    for side in [-1., 1.] {
        platform(s, side, kind);
    }
    // The part for people on foot takes the building from the foot of the stairs
    // to its end wall. Its windows lie behind those of the outer wall.
    let wells = [-1., 1.].map(|k| c + k * ((st.edge + c + r) / 2. + arex_belts::outward(&b.course, st, k > 0.)));
    // As wide as the way down, which lies by the windows.
    let door = if WEB_LOOK { 2.3 } else { arex_belts::belts(&b.course, st).map_or(2.1, |belts| 2. * belts.half + 0.14) };
    let at = st.d + 6.82;
    if let Some(mut room) = end_hall(at, 1., z + 2.1 - at, c - r + 0.5, c + r - 0.5, &wells, 13.82, Some(f - UNDERPASS_DROP), door) {
        if kind == Kind::Hall {
            // The link to the footbridge of Incheon Grand Park starts beside one door.
            room.mouths = [c - 3.1, c + 3.1];
        } else {
            room.windows = Some([[room.a + 1.2, st.d + 12.8]; 2]);
        }
        keep_hall(&b.course, st, room);
    }
    ticket_hall(s, kind);
}

// Offsets of a repeated frame from one end of the station to the other.
pub fn frames(a: f64, z: f64, pitch: f64, draw: impl Fn(f64, Option<f64>, f64)) {
    let n = js::round((z - a) / pitch);
    let step = (z - a) / n;
    for i in js::range_to(0., n) {
        draw(a + i * step, (i < n).then(|| a + (i + 1.) * step), i);
    }
}

/// Colours of the beams and the ceiling.
fn paints(b: &Batch, st: &Platform, side: f64) -> (u32, u32) {
    let survey = station_survey(&b.course.line.code, &st.stop.code);
    let details = platform_details(&b.course.line.code, &st.stop.code, -side * b.course.dir);
    (details.beam.or(survey.beam).unwrap_or(PALE), details.ceiling.or(survey.ceiling).unwrap_or(PALE))
}

// Commons: Q20823454 Geomdan Oryu A02, Q20823455 Wangil A02 and the two
// station panoramas. The skin leans in again below the widest point.
fn shell(&Section { b, st, a, z, c, r, f, .. }: &Section) {
    let span = r + 0.45;
    let yc = 2.55;
    let open = 1.45;
    let low = a - 3.4;
    let high = z + 3.4;
    let top = |x: f64| yc + 5.02 * js::max(0., 1. - js::pow(x / span, 2.)).sqrt();
    let sill = f + 0.62;
    let head = f + 2.72;
    let out = |y: f64| span * (1. - js::pow((y - yc) / (if y > yc { 5.02 } else { 11. }), 2.)).sqrt();
    // Equal steps of the angle keep the tight shoulder round.
    let start = js::acos(open / span);
    let end = js::asin((head - yc) / 5.02);
    let roof: [[f64; 2]; 8] = std::array::from_fn(|i| {
        let i = i as f64;
        let t = start + (end - start) * i / 7.;
        [span * js::cos(t), yc + 5.02 * js::sin(t)]
    });
    for s in [-1., 1.] {
        let (beam, ceiling) = paints(b, st, s);
        let line = |points: &[[f64; 2]], inset: f64, light: f64| {
            points.iter().map(|[x, y]| P3(c + s * (x - inset), y - inset * 0.7, light)).collect::<Vec<_>>()
        };
        let top_line = line(&roof, 0., 1.);
        // The curved roof is nearly white in both panoramas, lighter than the walls below.
        b.sweep(open_concrete::sheet(b, &top_line), low, high, &top_line, 0xdde1e3, 1., 3.2);
        b.sweep(Mat::BASE, low, high, &line(&roof, 0.1, 1.5), ceiling, 1., 3.2);
        b.sweep(
            Mat::BASE,
            low,
            high,
            &[P(c + s * open, top(open) - 0.34), P(c + s * open, top(open) + 0.05), P(c + s * (open + 0.12), top(open) + 0.05)],
            beam,
            1.,
            3.2,
        );
        // Window band with a deep white sill, then the smooth lower panels.
        let glazing = [[out(head), head], [out((head + sill) / 2.), (head + sill) / 2.], [out(sill), sill]];
        b.sweep(Mat::GLASS, low, high, &line(&glazing, 0., 1.), PANE, 1., 3.2);
        let skirt = [sill, 0.95, -0.3, -1.4].map(|y| [out(y), y]);
        b.sweep(Mat::BASE, low, high, &line(&skirt, 0., 1.), CLADDING, 1., 3.2);
        b.sweep(Mat::BASE, a, z, &[P(c + s * out(sill), sill), P(c + s * (r - 0.14), sill), P(c + s * (r - 0.14), f)], PALE, 1., 3.2);
        for y in [sill, f + 1.2, f + 1.86, head] {
            let x = c + s * (out(y) - 0.07);
            b.sweep(
                Mat::PAINT,
                low,
                high,
                &[P(x, y - 0.045), P(x - s * 0.07, y - 0.045), P(x - s * 0.07, y + 0.045), P(x, y + 0.045)],
                PALE,
                1.,
                3.2,
            );
        }
        frames(low, high, 3.86, |d, next, _| {
            let sill_end = [out(sill), sill];
            let ends = roof.iter().skip(1).chain([&sill_end]);
            for (i, (&[x, y], &[u, v])) in roof.iter().zip(ends).enumerate() {
                let drop = if i < 7 { 0.18 } else { 0. };
                b.rod(Mat::PAINT, b.coord(d, c + s * (x - 0.21), y - 0.18), b.coord(d, c + s * (u - 0.21), v - drop), 0.13, beam, 0.15);
            }
            let Some(next) = next else { return };
            for t in [1. / 3., 2. / 3.] {
                b.rod(
                    Mat::PAINT,
                    b.coord(d + (next - d) * t, c + s * (out(head) - 0.06), head),
                    b.coord(d + (next - d) * t, c + s * (out(sill) - 0.06), sill),
                    0.027,
                    PALE,
                    0.054,
                );
            }
            // Round purlins run from rib to rib.
            for x in [3.9, 6.7] {
                b.rod(Mat::PAINT, b.coord(d, c + s * x, top(x) - 0.42), b.coord(next, c + s * x, top(x) - 0.42), 0.1, beam, 0.);
            }
        });
        end_glass(b, [a - 0.12, z + 0.12], c, s, st.edge + c + 0.42, span - 0.16, f, |x| top(x) - 0.12);
    }
    frames(low, high, 3.86, |d, _, _| b.box_(Mat::PAINT, d, c, top(open) - 0.19, 2. * open, 0.3, 0.24, PALE));
    for d in [low, high] {
        for s in [-1., 1.] {
            for pair in roof.windows(2) {
                let [from, to] = [pair[0], pair[1]].map(|[x, y]| b.coord(d, c + s * x, y - 0.08));
                b.rod(Mat::BASE, from, to, 0.11, ALUMINIUM, 0.12);
            }
        }
    }
}

/// A light steel railing with one rail stands on the parapet where the viaduct
/// leaves Geomdan Oryu, on the flank of the exits (Commons,
/// Q20823454_GeomdanOryu_Station_Panorama.jpg). The picture shows nine posts
/// towards Wanggil and eight towards the end of the track, up to its edges;
/// spacing and height are estimates.
fn oryu_rail(b: &Batch, st: &Platform, a: f64, z: f64) {
    const STEEL: u32 = 0xaeb3b5;
    const PITCH: f64 = 1.75;
    let c = &*b.course;
    let dir = c.dir;
    // Away from the middle of the two roads, to the side of the exits.
    let k = -dir * c.layout_sign(st.d);
    // Over the middle of the parapet of `incheon2_track::slab_parapet`.
    let x = |d: f64| if k < 0. { 0. } else { gap_at(c, d) } + k * 2.6;
    // The building ends 3.4 m past the platform.
    let ends = [(a - 3.4, -1.), (z + 3.4, 1.)];
    for (from, way) in ends {
        let n = if way == dir { 8. } else { 7. };
        let at = |i: f64| from + way * PITCH * i;
        for i in js::range_to(0., n) {
            // Past the terminus `d` runs below zero; `coord` carries it on.
            let d = at(i);
            b.pole(Mat::STEEL, d, x(d), 1.0, 0.03, 0.8, STEEL);
            if i == n {
                continue;
            }
            let e = at(i + 1.);
            b.rod(Mat::STEEL, b.coord(d, x(d), 1.38), b.coord(e, x(e), 1.38), 0.022, STEEL, 0.);
        }
    }
}

// Glazed screen across the end of each platform, clear of the train.
pub fn end_glass(b: &Batch, ends: [f64; 2], c: f64, s: f64, from: f64, to: f64, f: f64, top: impl Fn(f64) -> f64) {
    let n = 5.;
    let x = |i: f64| from + (to - from) * i / n;
    for d in ends {
        for i in js::range_to(0., n) {
            let h = js::max(top(x(i)), f + 1.);
            b.box_(Mat::PAINT, d, c + s * x(i), (h + f) / 2., 0.09, h - f, 0.11, PALE);
            if i == n {
                continue;
            }
            let next = js::max(top(x(i + 1.)), f + 1.);
            b.quad(
                Mat::GLASS,
                b.coord(d, c + s * x(i), f),
                b.coord(d, c + s * x(i + 1.), f),
                b.coord(d, c + s * x(i + 1.), next),
                b.coord(d, c + s * x(i), h),
                PANE,
                1.,
            );
        }
        for y in js::upto(f + 0.78, top(to - 0.9), 0.78) {
            b.box_(Mat::PAINT, d, c + s * (from + to) / 2., y, to - from, 0.05, 0.08, PALE);
        }
    }
}

/// Panelled screens flank the tracks at either end of the building. They
/// stand out past the roof in the front views of all three stations.
#[allow(clippy::too_many_arguments)]
fn end_walls(b: &Batch, ends: [f64; 2], c: f64, s: f64, from: f64, to: f64, top: f64) {
    for d in ends {
        b.box_(Mat::BASE, d, c + s * (from + to) / 2., (top - 1.4) / 2., to - from, top + 1.4, 0.18, 0xd9dcdb);
        for y in js::upto(0.3, top, 1.24) {
            b.box_(Mat::STEEL, d, c + s * (from + to) / 2., y, to - from + 0.01, 0.018, 0.19, 0x8f9698);
        }
        for i in js::range(1., 4.) {
            b.box_(Mat::STEEL, d, c + s * (from + (to - from) * i / 4.), (top - 1.4) / 2., 0.018, top + 1.4, 0.19, 0x8f9698);
        }
    }
}

/// Geomam closes both ends with one skin of silver panels. Its top follows the
/// roof round the outer corner and its foot reaches the hall below. Six by ten
/// panels are counted roughly from two pictures out of the driver's window.
fn panelled_end(b: &Batch, d: f64, out: f64, x: &dyn Fn(f64) -> f64, from: f64, to: f64, top: &dyn Fn(f64) -> f64) {
    const SILVER: u32 = 0xb3babd;
    const SEAM: u32 = 0x868e92;
    let cols: [f64; 8] = std::array::from_fn(|i| match i {
        0..6 => from + (to - 0.62 - from) * i as f64 / 5.,
        6 => to - 0.16,
        _ => to + 0.02,
    });
    let p = |u: f64, h: f64| b.coord(d, x(u), h);
    for (i, pair) in cols.windows(2).enumerate() {
        let [u, v] = [pair[0], pair[1]];
        b.quad(Mat::BASE, p(u, HALL_BOTTOM), p(v, HALL_BOTTOM), p(v, top(v)), p(u, top(u)), SILVER, 1.);
        if i < 5 {
            b.box_(Mat::STEEL, d + out * 0.01, x(v), (HALL_BOTTOM + top(v)) / 2., 0.02, top(v) - HALL_BOTTOM, 0.02, SEAM);
        }
    }
    for h in js::upto(HALL_BOTTOM + 1.2, top(to), 1.2) {
        b.box_(Mat::STEEL, d + out * 0.01, x((from + to) / 2.), h, to - from, 0.02, 0.02, SEAM);
    }
    // The return beside the track hides the edge of the skin.
    b.box_(Mat::BASE, d - out * 0.12, x(from), (HALL_BOTTOM + top(from)) / 2., 0.06, top(from) - HALL_BOTTOM, 0.24, SILVER);
}

// Commons Q54257 Geomam B02; platform photographs of Geombawi, 2016.
fn deck(&Section { b, st, a, z, c, r, f, .. }: &Section) {
    let geomam = st.stop.code == "I207";
    let open = 1.62;
    let low = a - 2.6;
    let high = z + 2.6;
    let wall = r + 0.12;
    let ridge = 6.42;
    let eave = 5.78;
    let back = c + set_back(st.edge);
    let y = |x: f64| ridge - (ridge - eave) * (x - open) / (wall - open);
    let sill = f + (if geomam { 0.98 } else { 1.16 });
    let head = if geomam { 5.22 } else { f + 3.42 };
    for s in [-1., 1.] {
        let (beam, ceiling) = paints(b, st, s);
        let x = |u: f64| c + s * u;
        let skin = if geomam {
            [
                P(x(open), ridge + 0.2),
                P(x(wall - 0.62), y(wall - 0.62) + 0.2),
                P(x(wall - 0.16), eave + 0.02),
                P(x(wall + 0.02), eave - 0.5),
            ]
        } else {
            [P(x(open), ridge + 0.2), P(x(wall + 0.3), eave + 0.2), P(x(wall + 0.3), eave - 0.1), P(x(wall), eave - 0.1)]
        };
        let past = if geomam { 0.3 } else { 0. };
        b.sweep(Mat::BASE, low - past, high + past, &skin, ALUMINIUM, 1., 3.2);
        b.sweep(Mat::BASE, low, high, &[P3(x(open), ridge, 1.5), P3(x(wall - 0.02), eave, 1.5)], ceiling, 1., 3.2);
        b.sweep(Mat::BASE, low, high, &[P(x(open), ridge + 0.2), P(x(open), ridge - 0.42), P(x(open + 0.1), ridge - 0.42)], PALE, 1., 3.2);
        for u in js::upto(open + 0.7, wall - 0.4, 1.06) {
            b.sweep(
                Mat::PAINT,
                low,
                high,
                &[P(x(u - 0.04), y(u) - 0.01), P(x(u - 0.04), y(u) - 0.13), P(x(u + 0.04), y(u) - 0.13), P(x(u + 0.04), y(u) - 0.01)],
                beam,
                1.,
                3.2,
            );
        }
        b.sweep(Mat::BASE, low, high, &[P(x(wall), -1.4), P(x(wall), sill)], ALUMINIUM, 1., 3.2);
        b.sweep(Mat::BASE, a, z, &[P(x(wall - 0.02), sill), P(x(r - 0.16), sill), P(x(r - 0.16), f)], PALE, 1., 3.2);
        b.sweep(Mat::GLASS, low, high, &[P(x(wall), sill), P(x(wall), head)], PANE, 1., 3.2);
        b.sweep(Mat::BASE, low, high, &[P(x(wall), head), P(x(wall), eave)], PALE, 1., 3.2);
        let bars: &[f64] = if geomam { &[sill, head] } else { &[sill, f + 2.3, head] };
        for &h in bars {
            b.sweep(
                Mat::PAINT,
                low,
                high,
                &[P(x(wall - 0.04), h - 0.045), P(x(wall - 0.12), h - 0.045), P(x(wall - 0.12), h + 0.045), P(x(wall - 0.04), h + 0.045)],
                PALE,
                1.,
                3.2,
            );
        }
        if !geomam {
            for h in [f + 0.96, f + 1.24] {
                b.sweep(
                    Mat::CHROME,
                    a,
                    z,
                    &[P(x(r - 0.34), h - 0.02), P(x(r - 0.34), h + 0.02), P(x(r - 0.38), h + 0.02)],
                    0xc9cccd,
                    1.,
                    3.2,
                );
            }
        }
        if geomam {
            // White balusters stand before the windows, behind the name boards.
            let u = x(r - 0.23);
            for (h, w) in [(f + 0.12, 0.018), (f + 1.3, 0.026)] {
                b.sweep(Mat::PAINT, a, z, &[P(u - s * w, h), P(u - s * w, h + 2. * w), P(u + s * w, h + 2. * w)], PALE, 1., 3.2);
            }
            for d in js::upto(a + 0.1, z, 0.17) {
                b.quad(
                    Mat::PAINT,
                    b.coord(d, u, f + 0.12),
                    b.coord(d + 0.024, u, f + 0.12),
                    b.coord(d + 0.024, u, f + 1.32),
                    b.coord(d, u, f + 1.32),
                    PALE,
                    1.,
                );
            }
            frames(a + 0.1, z - 0.1, 2.2, |d, _, _| b.box_(Mat::PAINT, d, u, f + 0.66, 0.04, 1.32, 0.045, PALE));
        }
        frames(low, high, if geomam { 4.5 } else { 4.1 }, |d, next, i| {
            b.box_(Mat::PAINT, d, x(wall - 0.16), (eave + f) / 2., 0.24, eave - f, 0.26, beam);
            b.rod(Mat::PAINT, b.coord(d, x(open), ridge - 0.24), b.coord(d, x(wall - 0.1), eave - 0.24), 0.18, beam, 0.17);
            let Some(next) = next else { return };
            let panes = if geomam { 5. } else { 4. };
            for j in js::range(1., panes) {
                b.box_(Mat::PAINT, d + (next - d) * j / panes, x(wall - 0.06), (sill + head) / 2., 0.09, head - sill, 0.055, PALE);
            }
            // Slender ties cross every other bay under the purlins.
            if i % 2. == 0. {
                for k in [0., 1.] {
                    let u = open + 1.2 + k * 3.3;
                    b.rod(Mat::STEEL, b.coord(d, x(u), y(u) - 0.3), b.coord(next, x(u + 3.3), y(u + 3.3) - 0.3), 0.014, 0xcfcfca, 0.);
                    b.rod(Mat::STEEL, b.coord(d, x(u + 3.3), y(u + 3.3) - 0.3), b.coord(next, x(u), y(u) - 0.3), 0.014, 0xcfcfca, 0.);
                }
            }
        });
        if geomam {
            let top = |u: f64| {
                if u > wall {
                    eave - 0.5
                } else if u > wall - 0.3 {
                    eave + 0.02
                } else {
                    y(u) + 0.2
                }
            };
            for (d, out) in [(low - 0.1, -1.), (high + 0.1, 1.)] {
                panelled_end(b, d, out, &x, back, wall, &top);
            }
        } else {
            end_walls(b, [low - 0.1, high + 0.1], c, s, back, wall + 0.9, ridge + 0.75);
        }
        for (d, skin) in [(a, low), (z, high)] {
            // The roof ends in a deep white beam over the walk.
            b.box_(Mat::PAINT, skin, x((open + back) / 2.), ridge - 0.12, back - open + 0.1, 0.72, 0.24, PALE);
            end_walk(b, &EndWalk { d, skin, x: &x, s, edge: st.edge + c, back, wall, f, ceiling: &y, tiled: geomam });
        }
    }
    frames(low, high, if geomam { 4.5 } else { 4.1 }, |d, _, _| b.box_(Mat::PAINT, d, c, ridge - 0.2, 2. * open, 0.34, 0.22, PALE));
}

// Commons Q20823480 Incheon grand park station platform and the street
// views 인천대공원역 2, ITC-Incheon Grand Park Stn-Exit 2.
fn hall(&Section { b, st, a, z, c, r, f, .. }: &Section) {
    let open = 2.02;
    let low = a - 1.8;
    let high = z + 1.8;
    let ceiling_y = 4.92;
    let roof = 6.72;
    let wall = r + 0.1;
    let back = c + set_back(st.edge);
    for s in [-1., 1.] {
        let (_, ceiling) = paints(b, st, s);
        let x = |u: f64| c + s * u;
        b.sweep(Mat::BASE, low, high, &[P3(x(open + 0.52), ceiling_y, 1.6), P3(x(wall), ceiling_y, 1.6)], ceiling, 1., 3.2);
        // Joints between the ceiling panels.
        for u in js::upto(open + 1.22, wall, 1.2) {
            b.sweep(Mat::RUBBER, low, high, &[P(x(u - 0.008), ceiling_y - 0.006), P(x(u + 0.008), ceiling_y - 0.006)], 0x8f8e8a, 1., 3.2);
        }
        b.sweep(
            Mat::BASE,
            low,
            high,
            &[P(x(open + 0.52), ceiling_y), P(x(open + 0.24), ceiling_y - 0.17), P(x(open), ceiling_y + 0.14), P(x(open), roof)],
            PALE,
            1.,
            3.2,
        );
        b.sweep(Mat::BASE, low, high, &[P(x(open), roof), P(x(wall + 0.5), roof), P(x(wall + 0.5), roof - 0.2)], 0xa9adaf, 1., 3.2);
        b.sweep(Mat::BASE, a, z, &[P(x(wall), f + 0.9), P(x(r - 0.18), f + 0.9), P(x(r - 0.18), f)], PALE, 1., 3.2);
        b.sweep(Mat::GLASS, low, high, &[P(x(wall), f + 0.9), P(x(wall), ceiling_y)], 0x5f9f8b, 1., 3.2);
        for h in [f + 0.94, f + 1.78, f + 2.92] {
            b.sweep(
                Mat::PAINT,
                low,
                high,
                &[P(x(wall - 0.03), h - 0.04), P(x(wall - 0.12), h - 0.04), P(x(wall - 0.12), h + 0.04), P(x(wall - 0.03), h + 0.04)],
                0x7d8a8d,
                1.,
                3.2,
            );
        }
        frames(low, high, 8., |d, next, _| {
            // Panelled piers stand against the windows.
            b.box_(Mat::BASE, d, x(r - 0.42), (ceiling_y + f) / 2., 0.74, ceiling_y - f, 0.86, 0xe2e6e3);
            b.box_(Mat::RUBBER, d, x(r - 0.42), f + 0.07, 0.76, 0.14, 0.88, 0x2c2e30);
            for h in js::upto(f + 0.96, ceiling_y, 0.96) {
                b.box_(Mat::STEEL, d, x(r - 0.42), h, 0.755, 0.018, 0.875, 0x8b9291);
            }
            let Some(next) = next else { return };
            // Bays face the same way on the ground in both running directions.
            let [from, to] = if b.course.dir > 0. { [d, next] } else { [next, d] };
            let at = |t: f64| from + (to - from) * t;
            for j in (1..4).map(f64::from) {
                b.box_(Mat::PAINT, at(0.47 * j / 3.), x(wall - 0.07), (ceiling_y + f + 0.9) / 2., 0.1, ceiling_y - f - 0.9, 0.06, 0x7d8a8d);
            }
            // The outer white panels have a panelled wall behind them.
            let m = at(0.735);
            let long = js::abs(next - d) * 0.53;
            b.box_(Mat::BASE, m, x(wall - 0.2), (ceiling_y + f) / 2., 0.2, ceiling_y - f, long, 0xdcdedb);
            for h in [f + 0.96, f + 1.92, f + 2.88] {
                b.box_(Mat::STEEL, m, x(wall - 0.305), h, 0.012, 0.016, long, 0x8b9291);
            }
            b.box_(Mat::RUBBER, m, x(wall - 0.31), f + 0.06, 0.02, 0.12, long, 0x2c2e30);
            facade(b, &x, from, to, wall, roof);
        });
        for d in [low, high] {
            b.box_(Mat::BASE, d, x((open + wall + 0.5) / 2.), (roof + ceiling_y) / 2., wall + 0.5 - open, roof - ceiling_y, 0.2, PALE);
        }
        end_walls(b, [low - 0.12, high + 0.12], c, s, back, wall + SWING + 0.25, roof + 0.3);
        for (d, skin) in [(a, low), (z, high)] {
            end_walk(b, &EndWalk { d, skin, x: &x, s, edge: st.edge + c, back, wall, f, ceiling: &|_| ceiling_y, tiled: false });
            // A dark pipe drains the roof beside the walk (front view 3021 s).
            let q = skin + js::sign(skin - d) * 0.16;
            let line = [[open + 0.2, ceiling_y + 0.1], [open + 0.2, ceiling_y - 0.32], [back - 0.09, ceiling_y - 0.42], [back - 0.09, f]];
            for pair in line.windows(2) {
                let [from, to] = [pair[0], pair[1]].map(|[u, h]| b.coord(q, x(u), h));
                b.rod(Mat::PAINT, from, to, 0.05, 0x43474a, 0.);
            }
        }
    }
    frames(low, high, 8., |d, _, _| b.box_(Mat::PAINT, d, c, ceiling_y + 0.72, 2. * open, 0.56, 0.5, PALE));
}

// Each bay of the street front swings out from the wall. White panels narrow
// towards the foot, leaving the green curtain wall between them.
fn facade(b: &Batch, x: impl Fn(f64) -> f64, d: f64, next: f64, wall: f64, roof: f64) {
    let foot = HALL_BOTTOM;
    let out = |t: f64| wall + 0.12 + SWING * t;
    let at = |t: f64| d + (next - d) * t;
    let cap = roof - 0.62;
    let p = |t: f64, h: f64, lift: f64| b.coord(at(t), x(out(t) + lift), h);
    // A white band closes the top of the glass (photographs 19019, 25927).
    b.quad(Mat::GLASS, p(0., foot, 0.), p(1., foot, 0.), p(1., cap, 0.), p(0., cap, 0.), 0x3f7d70, 1.);
    b.quad(Mat::BASE, p(0., cap, 0.04), p(1., cap, 0.04), p(1., roof, 0.04), p(0., roof, 0.04), 0xe6e9e8, 1.);
    b.quad(Mat::BASE, p(0.62, foot, 0.05), p(1., foot, 0.05), p(1., roof, 0.05), p(0.38, roof, 0.05), 0xe6e9e8, 1.);
    b.quad(Mat::BASE, b.coord(next, x(wall), foot), p(1., foot, 0.), p(1., roof, 0.), b.coord(next, x(wall), roof), 0xd6dada, 1.);
    let left = |h: f64| 0.62 - 0.24 * (h - foot) / (roof - foot);
    // Flat strip between two corners of a bay, a little off its face.
    let strip = |key: Mat, [t, h]: [f64; 2], [u, k]: [f64; 2], lift: f64, color: u32| {
        b.quad(key, p(t, h, lift), p(u, h, lift), p(u, k, lift), p(t, k, lift), color, 1.);
    };
    for i in (1..13).map(f64::from) {
        let h = foot + (cap - foot) * i / 13.;
        strip(Mat::PAINT, [0., h], [left(h), h + 0.05], 0.03, 0xa8bdb8);
    }
    for i in (1..6).map(f64::from) {
        let t = i * 0.095;
        strip(Mat::PAINT, [t, foot], [t + 0.007, js::min(cap, foot + (roof - foot) * (0.62 - t) / 0.24)], 0.03, 0xa8bdb8);
    }
    // Open joints between the cladding panels.
    for h in js::upto(foot + 0.62, roof - 0.1, 0.62) {
        strip(Mat::BASE, [left(h), h], [1., h + 0.022], 0.056, 0x9aa3a3);
    }
    for t in js::upto(0.5, 0.99, 0.125) {
        strip(Mat::BASE, [t, js::max(foot, foot + (roof - foot) * (0.62 - t) / 0.24)], [t + 0.004, roof], 0.056, 0x9aa3a3);
    }
}

fn platform(&Section { b, st, labels, f, a, z, c, r, .. }: &Section, s: f64, kind: Kind) {
    let dir = b.course.dir;
    let near = s == -1.;
    let edge = st.edge + c;
    let mid = c + s * (edge + r) / 2.;
    let x = |u: f64| c + s * u;
    let lamp_y = if kind == Kind::Hall { 4.88 } else { f + 3.42 };
    let ceiling = if kind == Kind::Hall { 4.92 } else { 5.7 };
    // Twin rows of tubes in an open trough, with the cable tray between them.
    let rows = if kind == Kind::Deck { [edge + 0.98, r - 1.7] } else { [edge + 1.32, r - 1.72] };
    for u in rows {
        if kind == Kind::Hall {
            for d in js::upto(a + 2., z, 4.4) {
                b.box_(Mat::LAMP, d, x(u), lamp_y, 0.3, 0.04, 1.2, 0xf4f8ff);
            }
            continue;
        }
        // The row over the doors lies as a pale streak on the polished floor.
        if u == rows[0] {
            b.sweep(Mat::REFLECTION, a + 1., z - 1., &[P(x(u + 0.1), f + 0.021), P(x(u + 0.5), f + 0.021)], tint(0xffffff, 3.), 0.4, 3.2);
        }
        let row = |lo: f64, hi: f64| {
            let case = [
                P(x(u - 0.11), lamp_y - 0.01),
                P(x(u - 0.07), lamp_y + 0.08),
                P(x(u + 0.07), lamp_y + 0.08),
                P(x(u + 0.11), lamp_y - 0.01),
            ];
            b.sweep(Mat::PAINT, lo, hi, &case, 0xd6d7d3, 1., 3.2);
            b.sweep(Mat::LAMP, lo, hi, &[P(x(u - 0.045), lamp_y - 0.045), P(x(u + 0.045), lamp_y - 0.045)], 0xf4f8ff, 1., 3.2);
        };
        if st.stop.code == "I207" {
            // Geomam has single fittings with gaps between them (#19365, #7996).
            for i in js::range(0., f64::INFINITY).take_while(|i| a + 1.4 + i * 1.62 + 1.24 < z - 1.) {
                row(a + 1.4 + i * 1.62, a + 2.64 + i * 1.62);
            }
        } else {
            row(a + 1., z - 1.);
        }
        for d in js::upto(a + 3., z - 1., 7.7) {
            b.pole(Mat::STEEL, d, x(u), (ceiling + lamp_y) / 2., 0.017, ceiling - lamp_y, 0xb9bbb8);
        }
    }
    if kind != Kind::Hall {
        let u = rows[0] + 0.62;
        b.sweep(
            Mat::STEEL,
            a + 1.,
            z - 1.,
            &[P(x(u - 0.16), lamp_y + 0.36), P(x(u - 0.16), lamp_y + 0.28), P(x(u + 0.16), lamp_y + 0.28), P(x(u + 0.16), lamp_y + 0.36)],
            0xc6c9c8,
            1.,
            3.2,
        );
    }
    let well = mid + s * arex_belts::outward(&b.course, st, s > 0.);
    if let Some(belts) = arex_belts::belts(&b.course, st) {
        arex_belts::descend(b, well, f, st.d, ceiling, labels, belts, true, 1.);
        exit_board(b, st, well, s, f);
    } else {
        stairs(b, st, well, s, f);
    }
    // Timber benches, boards with an orange border and a drinks machine
    // are all kept against the outside wall.
    for t in if kind == Kind::Hall { [-18.4, -10.4, 13.6, 18.2] } else { [-17., -12.4, 11.2, 17.4] } {
        seat(b, st.d + t * dir, x(r - 0.62), f);
    }
    for t in if kind == Kind::Hall { [-14., 10.] } else { [-9.4, 13.9] } {
        let d = st.d + t * dir;
        let q = x(r - 0.36);
        // The plate leaves a rim of the dark board on either side (#34167, #34164).
        b.box_(Mat::RUBBER, d, q, f + 1.2, 0.13, 2.4, 1.54, CHARCOAL);
        for i in (0..8).map(f64::from) {
            b.box_(Mat::RUBBER, d, q - s * 0.07, f + 0.12 + i * 0.105, 0.02, 0.03, 1.52, 0x222427);
        }
        b.face(labels.name_for(near == (st.side == 1.)), d, q - s * 0.09, f + 1.62, 1.17, 0.66, -s * HALF, WHITE, 0.);
    }
    let vend = st.d + 20.1 * dir;
    let v = x(r - 0.6);
    b.box_(Mat::PAINT, vend, v, f + 0.92, 0.72, 1.84, 0.96, 0xeef0ee);
    b.box_(Mat::LIGHT, vend - 0.08, v - s * 0.37, f + 1.28, 0.02, 0.86, 0.66, 0xb9cbd6);
    b.box_(Mat::PAINT, vend + 1.02 * dir, v, f + 0.94, 0.7, 1.88, 0.9, 0x2a5597);
    for (t, screen) in [(-14.6, true), (-3.4, false), (9.6, true), (18.2, false)] {
        let d = st.d + t * dir;
        let q = x(edge + 1.95);
        let h = f + (if screen { 2.72 } else { 2.66 });
        let w = if screen { 2.1 } else { 2.9 };
        let k = if screen { 0.6 } else { 0.378 };
        for j in [-0.62, 0.62] {
            b.box_(Mat::RUBBER, d, q + j, (ceiling + h) / 2., 0.045, ceiling - h, 0.045, 0x24262a);
        }
        b.box_(Mat::RUBBER, d, q, h, w + 0.1, k + 0.09, 0.18, 0x1f2226);
        if screen {
            b.box_(Mat::PAINT, d, q, h - k / 2. - 0.07, w + 0.1, 0.045, 0.22, ORANGE);
        }
        for j in [-1., 1.] {
            let key = if screen { labels.led } else { incheon2_guide(b, st, near, j * s * b.course.layout_sign(st.d) > 0.) };
            b.face(key, d + j * 0.1, q, h, w, k, if j > 0. { PI } else { 0. }, WHITE, 0.);
        }
    }
}

/// The scanned granite is dark and brown. Pale grey stone needs its cast
/// taken out and more light than paint.
pub fn stone(color: u32, gain: f64) -> Color {
    let Color { r, g, b } = tint(color, gain);
    Color { r: r * 0.87, g: g * 1.02, b: b * 1.25 }
}
pub fn seat(b: &Batch, d: f64, x: f64, f: f64) {
    b.box_(Mat::PAINT, d, x, f + 0.43, 0.42, 0.07, 1.9, WOOD);
    for j in [-1., 1.] {
        b.box_(Mat::STEEL, d + j * 0.62, x, f + 0.2, 0.3, 0.4, 0.06, 0xa9aaa6);
        b.box_(Mat::CHROME, d + j * 0.34, x, f + 0.53, 0.36, 0.03, 0.03, 0xc4c6c4);
    }
}

// The hall lies below the tracks. Glazed balustrades stand on a stone kerb
// around the opening; the aisle past it keeps to the screen doors.
pub fn stairs(b: &Batch, st: &Platform, x: f64, s: f64, f: f64) {
    const PANEL: u32 = 0x8fc2c4;
    const RAILS: [f64; 4] = [0.2, 0.41, 0.62, 0.83];
    // Plain steel bars at Incheon Grand Park (#423, #6144).
    let bars = st.stop.code == "I226";
    let d = st.d;
    underpass_steps(b, d, x, f);
    b.box_(Mat::BUMPS, d - 7.32, x, f + 0.0105, 2.18, 0.025, 0.4, WHITE);
    for k in [-1., 1.] {
        let q = x + k * 1.13;
        if bars {
            for h in RAILS {
                b.pipe(Mat::CHROME, d - 7., d + 7., q, f + h, 0.017, 0xc9cccb);
            }
        } else {
            b.box_(Mat::GRANITE, d, q, f + 0.11, 0.16, 0.22, 14.1, 0xa9a9a5);
            b.box_(Mat::GLASS, d, q, f + 0.62, 0.024, 0.78, 14., PANEL);
        }
        b.pipe(Mat::CHROME, d - 7., d + 7., q, f + 1.05, 0.032, 0xd9dcdc);
        for i in (0..=7).map(f64::from) {
            b.box_(Mat::STEEL, d - 7. + 2. * i, q, f + 0.63, 0.05, 0.84, 0.05, 0xb7babb);
        }
    }
    if bars {
        for h in RAILS {
            b.box_(Mat::CHROME, d + 7., x, f + h, 2.24, 0.034, 0.034, 0xc9cccb);
        }
    } else {
        b.box_(Mat::GLASS, d + 7., x, f + 0.62, 2.24, 0.78, 0.024, PANEL);
    }
    b.box_(Mat::CHROME, d + 7., x, f + 1.05, 2.26, 0.05, 0.05, 0xd9dcdc);
    exit_board(b, st, x, s, f);
}

/// The board hangs over the aisle by the doors and points to the way down at `x`.
fn exit_board(b: &Batch, st: &Platform, x: f64, s: f64, f: f64) {
    let d = st.d;
    if !WEB_LOOK && st.stop.code == "I202" {
        // On a dark round post at the corner of the opening (#6147, #19364). Sizes are estimates.
        let post = x - s * 1.52;
        let q = post - s * 0.9;
        b.pole(Mat::PAINT, d - 7.6, post, f + 1.47, 0.09, 2.94, 0x43474b);
        b.box_(Mat::RUBBER, d - 7.6, q, f + 2.66, 1.66, 0.27, 0.15, 0x24262a);
        for j in [-1., 1.] {
            let key = incheon2_exit(b, st, j * s * b.course.layout_sign(d) < 0., true);
            b.face(key, d - 7.6 + j * 0.082, q, f + 2.66, 1.6, 0.208, if j > 0. { PI } else { 0. }, WHITE, 0.);
        }
        return;
    }
    let q = x - s * 1.3;
    let side = b.course.layout_sign(d);
    b.box_(Mat::RUBBER, d - 7.6, q, f + 2.66, 2.48, 0.39, 0.15, 0x24262a);
    for j in [-1., 1.] {
        let key = incheon2_exit(b, st, j * s * side < 0., true);
        b.face(key, d - 7.6 + j * 0.082, q, f + 2.66, 2.4, 0.3125, if j > 0. { PI } else { 0. }, WHITE, 0.);
    }
    for j in [-0.78, 0.78] {
        b.box_(Mat::RUBBER, d - 7.6, q + j, f + 3.5, 0.032, 1.3, 0.032, 0x24262a);
    }
}

/// Panoramas of Geomdan Oryu and Wanggil: the glazing of the hall narrows
/// towards the foot, and a glass lift shaft stands before it.
fn curtain(b: &Batch, st: &Platform, x: &dyn Fn(f64) -> f64, w: f64, low: f64, high: f64) {
    let top = -1.36;
    let foot = HALL_BOTTOM;
    let u = |h: f64| w - 0.2 * (top - h) / (top - foot);
    let wide = 13.;
    let narrow = 5.5;
    let sill = foot + 0.9;
    let side = |h: f64| narrow + (wide - narrow) * (h - sill) / (top - sill);
    let p = |t: f64, h: f64, out: f64| b.coord(st.d + t, x(u(h) + out), h);
    for [a, z] in [[low, st.d - wide], [st.d + wide, high]] {
        b.sweep(Mat::BASE, a, z, &[P(x(u(top)), top), P(x(u(foot)), foot)], CLADDING, 1., 3.2);
    }
    b.sweep(Mat::BASE, st.d - wide, st.d + wide, &[P(x(u(sill)), sill), P(x(u(foot)), foot)], CLADDING, 1., 3.2);
    let frame = 0xdfe3e2;
    for k in [-1., 1.] {
        b.quad(Mat::BASE, p(k * narrow, sill, 0.), p(k * wide, sill, 0.), p(k * wide, top, 0.), p(k * wide, top, 0.), CLADDING, 1.);
        b.rod(Mat::PAINT, p(k * narrow, sill, 0.03), p(k * wide, top, 0.03), 0.09, frame, 0.);
    }
    b.quad(Mat::GLASS, p(-narrow, sill, 0.), p(narrow, sill, 0.), p(wide, top, 0.), p(-wide, top, 0.), 0x8fc4bf, 1.);
    for t in js::through(-12., 12., 1.5) {
        let h = if js::abs(t) <= narrow { sill } else { sill + (js::abs(t) - narrow) * (top - sill) / (wide - narrow) };
        b.rod(Mat::PAINT, p(t, h, 0.02), p(t, top, 0.02), 0.04, frame, 0.08);
    }
    // Joints of the panels beside and below the glass (panoramas of both stations).
    // Eight even rows; `ticket_hall` draws the second and the sixth.
    const JOINT: u32 = 0x989ea1;
    for h in [1., 3., 4., 5., 7.].map(|k| foot + (top - foot) * k / 8.) {
        let spans = if h < sill { vec![[low - st.d, high - st.d]] } else { vec![[low - st.d, -side(h)], [side(h), high - st.d]] };
        for [u, v] in spans {
            b.rod(Mat::PAINT, p(u, h, 0.012), p(v, h, 0.012), 0.014, JOINT, 0.014);
        }
    }
    for t in js::upto(low - st.d + 0.6, high - st.d - 0.1, 1.2) {
        // Up to the foot of the glass, which rises to either side of the shaft.
        let h = if js::abs(t) >= wide {
            top
        } else if js::abs(t) <= narrow {
            sill
        } else {
            sill + (js::abs(t) - narrow) * (top - sill) / (wide - narrow)
        };
        b.rod(Mat::PAINT, p(t, foot, 0.012), p(t, h, 0.012), 0.014, JOINT, 0.014);
    }
    let mid = (sill + top) / 2.;
    b.rod(Mat::PAINT, p(-side(mid), mid, 0.02), p(side(mid), mid, 0.02), 0.05, frame, 0.);
    // The shaft passes the window band and ends in a panelled head.
    let q = x(w + 1.25);
    let h = 6.9;
    b.box_(Mat::BASE, st.d, q, (foot + sill) / 2., 2.1, sill - foot, 2.7, CLADDING);
    b.box_(Mat::BASE, st.d, q, h + 0.45, 2.1, 0.9, 2.7, CLADDING);
    b.box_(Mat::BASE, st.d, q, 0.1, 2.12, 0.5, 2.72, CLADDING);
    b.box_(Mat::GLASS, st.d, q, (sill + h) / 2., 2., h - sill, 2.6, 0x9fcac8);
    b.box_(Mat::STEEL, st.d, q, (sill + h) / 2., 0.5, h - sill, 0.14, 0x9aa1a6);
    for d in [-1.3, 1.3] {
        for o in [-1., 1.] {
            b.box_(Mat::PAINT, st.d + d, q + o, (sill + h) / 2., 0.12, h - sill, 0.12, 0xd7dbda);
        }
    }
    for y in js::upto(sill + 1.3, h, 1.3) {
        for o in [-1., 1.] {
            b.box_(Mat::PAINT, st.d, q + o * 1.01, y, 0.05, 0.07, 2.6, 0xd7dbda);
        }
    }
}

/// Small windows and louvres in the panels past the glass, away from the
/// stairs (Commons, Q20823454_GeomdanOryu_Station_Panorama.jpg). Places are
/// measured from the lift shaft with its width as the scale; sizes are estimates.
fn oryu_windows(b: &Batch, st: &Platform, x: &dyn Fn(f64) -> f64, w: f64, low: f64, high: f64) {
    // Distance from the shaft towards the end of the track, height, width, height of the opening.
    const WINDOWS: [[f64; 4]; 3] = [[11.2, -4.04, 0.4, 0.46], [14.6, -4.04, 1.1, 0.46], [17.8, -4.04, 1.1, 0.46]];
    const LOUVRES: [[f64; 4]; 2] = [[20.3, -2.57, 1.1, 0.4], [23.2, -2.57, 1.1, 0.4]];
    let u = |h: f64| w - 0.2 * (-1.36 - h) / (-1.36 - HALL_BOTTOM);
    for (list, louvre) in [(&WINDOWS[..], false), (&LOUVRES[..], true)] {
        for &[t, h, long, tall] in list {
            let d = st.d - t * b.course.dir;
            if d - long / 2. < low || d + long / 2. > high {
                continue;
            }
            b.box_(Mat::PAINT, d, x(u(h) + 0.02), h, 0.05, tall + 0.1, long + 0.1, 0xd7dbda);
            if louvre {
                for k in [-1.5, -0.5, 0.5, 1.5] {
                    b.box_(Mat::STEEL, d, x(u(h) + 0.05), h + k * tall / 4., 0.02, 0.035, long, 0x7d8386);
                }
            } else {
                b.box_(Mat::GLASS, d, x(u(h) + 0.05), h, 0.02, tall, long, 0x55777a);
            }
        }
    }
}

fn ticket_hall(&Section { b, st, f, a, z, c, r, .. }: &Section, kind: Kind) {
    let floor = f - UNDERPASS_DROP;
    let low = a - 1.6;
    let high = z + 1.6;
    let w = r - 0.1;
    let front = kind == Kind::Hall;
    b.sweep(Mat::CEMENT, low, high, &[P(c - w, HALL_BOTTOM), P(c + w, HALL_BOTTOM)], 0x9d9f9c, 2., 3.2);
    let room = station_hall(&b.course, st);
    let ends = room.as_ref().map_or(vec![[low, high]], |room| vec![[low, room.a - 0.1], [room.z + 1.7, high]]);
    for [u, v] in ends {
        if v - u > 0.02 {
            b.sweep(Mat::GRANITE, u, v, &[P(c - w + 0.1, floor), P(c + w - 0.1, floor)], 0xb7b2aa, 2., 3.2);
        }
    }
    for i in (-3..=3).map(f64::from) {
        if room.as_ref().is_some_and(|room| st.d + i * 6.2 >= room.a - 0.7) {
            continue;
        }
        for k in [-1., 1.] {
            b.box_(Mat::LAMP, st.d + i * 6.2, c + k * 4.4, -1.46, 0.6, 0.05, 1.2, 0xf6f8f4);
        }
    }
    for s in [-1., 1.] {
        let x = |u: f64| c + s * u;
        if kind == Kind::Shell {
            curtain(b, st, &x, w, low, high);
            // Only the flank with the exits of Geomdan Oryu is seen clearly enough.
            if st.stop.code == "I201" && s == -b.course.dir * b.course.layout_sign(st.d) {
                oryu_windows(b, st, &x, w, low, high);
            }
        } else if !front {
            // Metal cladding with a ribbon window along the middle of the hall.
            let from = st.d - 13.;
            let to = st.d + 13.;
            let sill = floor + 1.02;
            let head = -2.16;
            for [u, v] in [[low, from], [to, high]] {
                b.sweep(Mat::BASE, u, v, &[P(x(w), -1.36), P(x(w - 0.2), HALL_BOTTOM)], ALUMINIUM, 1., 3.2);
            }
            b.sweep(Mat::BASE, from, to, &[P(x(w), -1.36), P(x(w - 0.05), head)], ALUMINIUM, 1., 3.2);
            b.sweep(Mat::BASE, from, to, &[P(x(w - 0.13), sill), P(x(w - 0.2), HALL_BOTTOM)], ALUMINIUM, 1., 3.2);
            b.sweep(Mat::GLASS, from, to, &[P(x(w - 0.05), head), P(x(w - 0.13), sill)], 0x9cc3c6, 1., 3.2);
            for i in (0..=13).map(f64::from) {
                b.rod(
                    Mat::PAINT,
                    b.coord(from + 2. * i, x(w - 0.05), head),
                    b.coord(from + 2. * i, x(w - 0.13), sill),
                    0.045,
                    0xdfe3e2,
                    0.,
                );
            }
        }
        for i in (1..4).map(f64::from) {
            let h = HALL_BOTTOM + (-1.36 - HALL_BOTTOM) * i / 4.;
            if !front && i != 2. {
                b.sweep(
                    Mat::STEEL,
                    low,
                    high,
                    &[P(x(w + 0.012 - 0.2 * (1. - i / 4.)), h - 0.012), P(x(w + 0.012 - 0.2 * (1. - i / 4.)), h + 0.012)],
                    0x8d9296,
                    1.,
                    3.2,
                );
            }
        }
    }
    for d in [low, high] {
        b.box_(Mat::BASE, d, c, (HALL_BOTTOM - 1.36) / 2., 2. * w - 0.2, -1.36 - HALL_BOTTOM, 0.16, if front { PALE } else { ALUMINIUM });
    }
    for t in [-15., 0., 15.] {
        let d = st.d + t;
        let soffit = rail_crosshead(b, d, c, HALL_BOTTOM, 2. * w - 1.2, 0.9, 2., 0xb4b2aa);
        for k in [-1., 1.] {
            let q = c + k * 5.2;
            let foot = rail_foot(&b.course, d, q, -11.4, 1.5, 1.5);
            if foot < soffit - 0.1 {
                b.box_(Mat::COLUMN, d, q, (foot + soffit) / 2., 1.5, soffit - foot, 1.5, 0xaaa79e);
            }
        }
    }
}
