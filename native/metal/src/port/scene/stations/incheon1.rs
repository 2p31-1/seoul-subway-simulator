//! `src/scene/stations/incheon1.ts`.
use crate::scene::open_concrete;
use super::bridge_hall::{deck_slab, plan_under_hall, stairs_hall};
use super::gyeyang_access::gyeyang_access;
use super::gyeyang_front::gyeyang_front;
use super::incheon1_guide::seoul;
use super::incheon2::{frames, seat};
use crate::canvas::{Align, Baseline, Font, Join, canvas_map, css};
use crate::course::{Course, Platform};
use crate::js;
use crate::lines::Stop;
use crate::material::{Mat, mat};
use crate::scene::concourse::{Hall, station_hall};
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::platform_access::{stair_holes, under_deck};
use crate::scene::platform_finish::GLOSS_PAVING;
use crate::scene::props::placing::platform::ends_light;
use crate::scene::signs::{SignKey, Signs};
use crate::scene::station_survey::station_survey;
use std::sync::Arc;

// The two surface stations at the north end of Incheon Line 1. Photographs
// are linked from docs/seoul-elevated-platforms.md. Sizes are estimates.
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// Gyeyang: one arched truss roof over both platforms and the tracks.
    Shed,
    /// Gyulhyeon: low canopies running out from a house over the tracks.
    Yard,
}
pub fn incheon1(c: &Course, st: &Platform) -> Option<Kind> {
    if c.line.code != "Ka" || !st.outside {
        return None;
    }
    match &*st.stop.code {
        "I110" => Some(Kind::Shed),
        "I111" => Some(Kind::Yard),
        _ => None,
    }
}

const PAINTED: u32 = 0xe6e7e3;
const MINT: u32 = 0x9fd0cb;
const GREEN: u32 = 0x1d5a43;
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
pub fn incheon1_station(b: &Batch, st: &Platform, kind: Kind, aprons: &[Apron], labels: &Signs, f: f64, gap: f64, a: f64, z: f64) {
    let c = gap / 2.;
    let r = aprons[1].right - c;
    let s = &Section { b, st, labels, f, a, z, c, r };
    let holes = stair_holes(&b.course, st, gap).into_iter().map(|[l, r]| [c + l, c + r]);
    under_deck(b, st.d, a, z, c - r, c + r, holes, 0x8e8f8a);
    match kind {
        Kind::Shed => {
            plan_under_hall(&b.course, st, aprons, f, st.d, None);
            shed(s);
            gyeyang_front(b, st, aprons, labels, f, gap, a, z);
        }
        Kind::Yard => {
            // The stairs along the outer walls come up through the floor of the house.
            if b.course.dir > 0. {
                stairs_hall(&b.course, st, &[c - r + YARD_STAIR, c + r - YARD_STAIR], c - r, c + r, HOUSE_HALF);
            }
            yard(s);
        }
    }
}

/// Round post with a lamp globe on either side.
fn globes(b: &Batch, d: f64, x: f64, y: f64, r: f64) {
    b.rod(Mat::STEEL, b.coord(d - r - 0.3, x, y - 0.2), b.coord(d + r + 0.3, x, y - 0.2), 0.03, 0xd2d4d0, 0.);
    for k in [-1., 1.] {
        for (h, q) in [(-0.1, 0.13), (0.02, 0.18), (0.14, 0.13)] {
            b.pole(Mat::BASE, d + k * (r + 0.3), x, y + h, q, 0.12, 0xf1ead8);
        }
    }
}
#[allow(clippy::too_many_arguments)]
pub fn board(b: &Batch, key: SignKey, d: f64, x: f64, y: f64, w: f64, h: f64, top: f64) {
    for j in [-0.62, 0.62] {
        b.box_(Mat::RUBBER, d, x + j, (top + y) / 2., 0.045, top - y, 0.045, 0x2a2d30);
    }
    b.box_(Mat::RUBBER, d, x, y, w + 0.1, h + 0.08, 0.18, 0x1f2226);
    for j in [-1., 1.] {
        b.face(key, d + j * 0.1, x, y, w, h, if j > 0. { PI } else { 0. }, WHITE, 0.);
    }
}

// Naver blog digmon2001 223925333863 and gtree5115 224476542325; Commons
// Incheon-Rapid-Transit-1-Gyeyang-station-platform.
fn shed(section: &Section) {
    let &Section { b, st, f, a, z, c, r, .. } = section;
    let survey = station_survey("Ka", &st.stop.code);
    // The contact wire hangers are cut to this same curve.
    let y = |x: f64| 5.95 + 2.68 * (1. - js::pow(x / r, 2.));
    let eave = r + 0.72;
    let arc = |lift: f64| -> Vec<_> {
        (0..=10)
            .map(|i| {
                let x = -eave + (eave - -eave) * i as f64 / 10.;
                P(c + x, y(x) + lift)
            })
            .collect()
    };
    let rib = survey.beam.unwrap_or(0xb7b3aa);
    let ceiling = tint(survey.ceiling.unwrap_or(0x9d9992), 1.7);
    let n = js::round((z - a) / 7.7);
    let bay = (z - a) / n;
    for i in js::range(0., n) {
        let d = a + i * bay;
        let sky = d + bay / 2.;
        for [u, v] in [[d, sky - 0.72], [sky + 0.72, d + bay]] {
            b.sweep(open_concrete::roof(b), u, v, &arc(0.16), 0xa9aeb0, 1., 4.);
            b.sweep(Mat::BASE, u, v, &arc(0.), ceiling, 1., 4.);
        }
        b.sweep(Mat::GLASS, sky - 0.72, sky + 0.72, &arc(0.1), 0xe6efef, 1., 4.);
    }
    for s in [-1., 1.] {
        let edge = c + s * eave;
        let fascia = [P(edge, y(eave) - 0.12), P(edge, y(eave) + 0.22), P(c + s * (eave + 0.1), y(eave) + 0.22)];
        b.sweep(Mat::PAINT, a, z, &fascia, 0xc9ccca, 1., 6.);
    }
    // Purlins, then a shallow truss at every frame.
    for i in js::range_to(-5., 5.) {
        let (x, h) = (c + i * 1.7, y(i * 1.7));
        b.sweep(Mat::PAINT, a, z, &[P(x - 0.04, h - 0.01), P(x - 0.04, h - 0.12), P(x + 0.04, h - 0.12)], rib, 1., 7.);
    }
    frames(a + 0.2, z - 0.2, bay, |d, _, _| {
        let m = 8.;
        let at = |i: f64| -r + 0.55 + (2. * r - 1.1) * i / m;
        let low = |i: f64| y(at(i)) - 0.3 - 0.5 * js::sin(PI * i / m);
        let high = |i: f64| y(at(i)) - 0.16;
        for i in js::range(0., m) {
            let rod = |from: f64, to: f64, r: f64, width: f64| {
                b.rod(Mat::PAINT, b.coord(d, c + at(i), from), b.coord(d, c + at(i + 1.), to), r, rib, width);
            };
            rod(high(i), high(i + 1.), 0.075, 0.);
            rod(low(i), low(i + 1.), 0.055, 0.);
            if i % 2. == 1. { rod(high(i), low(i + 1.), 0.03, 0.06) } else { rod(low(i), high(i + 1.), 0.03, 0.06) }
        }
    });
    for s in [-1., 1.] {
        shed_side(section, s, bay, rib, &y);
    }
    // Service rooms close the platform ends below the open gable.
    let (from, to) = (st.edge + c + 0.55, r + 0.1);
    for d in [a + 0.1, z - 0.1] {
        for s in [-1., 1.] {
            let from = from + ends_light::room(&b.course, st, js::sign(d - (a + z) / 2.), s);
            b.box_(Mat::BASE, d, c + s * (from + to) / 2., f + 1.5, to - from, 3., 0.16, 0xb9bcbb);
            b.box_(Mat::STEEL, d, c + s * (from + to) / 2., f + 1.5, to - from + 0.01, 0.02, 0.18, 0x82878a);
        }
    }
}
fn shed_side(&Section { b, st, labels, f, a, z, c, r }: &Section, s: f64, bay: f64, rib: u32, y: &dyn Fn(f64) -> f64) {
    let dir = b.course.dir;
    let e = st.edge + c;
    let wall = r + 0.16;
    let x = |u: f64| c + s * u;
    let (sill, mid, head) = (f + 0.98, f + 2.72, y(wall) - 0.06);
    let sweep = |key: Mat, points: &[ProfilePoint], color: u32| b.sweep(key, a, z, points, color, 1., 6.);
    sweep(Mat::BASE, &[P(x(wall), -1.36), P(x(wall), sill), P(x(wall - 0.2), sill), P(x(wall - 0.2), f)], PAINTED);
    sweep(Mat::GLASS, &[P(x(wall), sill), P(x(wall), mid)], MINT);
    sweep(Mat::GLASS, &[P(x(wall), mid + 0.3), P(x(wall + 0.12), head)], MINT);
    let beam = [P(x(wall + 0.02), mid), P(x(wall - 0.2), mid), P(x(wall - 0.2), mid + 0.3), P(x(wall + 0.02), mid + 0.3)];
    sweep(Mat::BASE, &beam, PAINTED);
    for h in [sill + 0.04, f + 1.62] {
        let bar = [P(x(wall - 0.02), h - 0.04), P(x(wall - 0.1), h - 0.04), P(x(wall - 0.1), h + 0.04), P(x(wall - 0.02), h + 0.04)];
        sweep(Mat::PAINT, &bar, PAINTED);
    }
    // A brown line runs along the grey stone in front of the doors and thin
    // dark ones cross it (#24777, #29005, #20178).
    b.sweep(GLOSS_PAVING, a, z, &[P(x(e + 1.35), f + 0.004), P(x(e + 1.65), f + 0.004)], 0xb39c8c, 2., 3.2);
    frames(a + 3.8, z - 3.8, bay, |d, _, _| {
        b.sweep(GLOSS_PAVING, d - 0.06, d + 0.06, &[P(x(e + 0.02), f + 0.003), P(x(e + 1.75), f + 0.003)], 0x8c8780, 2., 3.2);
    });
    // Stainless rails run in front of a painted tile dado.
    for h in [0.92, 1.12, 1.34] {
        let rail = [P(x(wall - 0.34), f + h - 0.025), P(x(wall - 0.38), f + h), P(x(wall - 0.34), f + h + 0.025)];
        b.sweep(Mat::CHROME, a + 0.4, z - 0.4, &rail, 0xc8cbcb, 1., 5.);
    }
    mural(b, a, z, x(wall - 0.21), s, f);
    frames(a, z, bay / 4., |d, _, i| {
        b.box_(Mat::PAINT, d, x(wall - 0.05), (sill + mid) / 2., 0.1, mid - sill, 0.07, PAINTED);
        b.rod(Mat::PAINT, b.coord(d, x(wall - 0.05), mid + 0.3), b.coord(d, x(wall + 0.07), head), 0.07, PAINTED, 0.1);
        if i % 2. == 0. {
            b.box_(Mat::STEEL, d, x(wall - 0.3), f + 1.05, 0.2, 0.05, 0.05, 0xbabdbd);
        }
    });
    frames(a + 0.2, z - 0.2, bay, |d, _, i| {
        let q = x(r - 0.86);
        let top = y(r - 0.86) - 0.2;
        b.pole(Mat::BASE, d, q, (top + f) / 2., 0.21, top - f, 0xdcdeda);
        b.pole(Mat::CEMENT, d, q, f + 0.14, 0.36, 0.28, 0xb5b4ae);
        b.rod(Mat::PAINT, b.coord(d, q, f + 3.9), b.coord(d, x(r + 0.1), y(r) - 0.5), 0.07, rib, 0.);
        if i % 2. == 1. {
            globes(b, d, q, f + 2.95, 0.21);
        }
    });
    // A single line of tubes on long hangers over the middle of the platform.
    let lamp = x((e + r) / 2. - 0.5);
    let hang = f + 3.5;
    let trough = [P(lamp - 0.09, hang), P(lamp - 0.06, hang + 0.08), P(lamp + 0.06, hang + 0.08), P(lamp + 0.09, hang)];
    b.sweep(Mat::PAINT, a + 1., z - 1., &trough, 0xe2e4e1, 1., 6.);
    b.sweep(Mat::LAMP, a + 1., z - 1., &[P(lamp - 0.05, hang - 0.035), P(lamp + 0.05, hang - 0.035)], 0xf4f8ff, 1., 6.);
    let soffit = y(lamp - c);
    frames(a + 2., z - 2., bay / 2., |d, _, _| b.pole(Mat::STEEL, d, lamp, (hang + soffit) / 2., 0.022, soffit - hang, 0xe0e1de));
    let own = (s == -1.) == (st.side == -1.);
    gyeyang_access(b, st, labels, c + s * (e + r) / 2., s, f);
    for t in [-61., -46., -23., 23., 46., 61.] {
        if !super::ki1_survey::bench(b, &st.stop.code, st.d + t * dir, x(r - 1.5), f) {
            seat(b, st.d + t * dir, x(r - 1.5), f);
        }
    }
    for t in [-54., -31., -15.5, 15.5, 31., 54.] {
        plaque(b, labels, st.d + t * dir, x(wall - 0.13), x(wall - 0.155), f + 2.02, s, own);
    }
    let q = (e + r) / 2. - 0.25;
    for (t, led) in [(-50., true), (-27., false), (12., true), (36., false), (58., true)] {
        let guide = if own { labels.platform } else { labels.far_platform.unwrap_or(labels.platform) };
        let (key, w, h) = if led { (labels.led, 2.1, 0.6) } else { (guide, 2.5, 0.484) };
        board(b, key, st.d + t * dir, x(q), f + 2.7, w, h, y(q) - 0.3);
    }
    lift(b, st.d + 19.5 * dir, x((e + r) / 2. + 0.25), f);
    let vend = st.d - 37. * dir;
    b.box_(Mat::PAINT, vend, x(r - 0.75), f + 0.92, 0.72, 1.84, 0.96, 0xeef0ee);
    b.box_(Mat::LIGHT, vend - 0.08, x(r - 1.12), f + 1.28, 0.02, 0.86, 0.66, 0xb9cbd6);
    b.box_(Mat::PAINT, vend + 1.02 * dir, x(r - 0.75), f + 0.94, 0.7, 1.88, 0.9, 0x2362a4);
}
#[allow(clippy::too_many_arguments)]
fn plaque(b: &Batch, labels: &Signs, d: f64, back: f64, face: f64, y: f64, s: f64, own: bool) {
    b.box_(Mat::PAINT, d, back, y, 0.03, 0.81, 1.08, 0x34363a);
    b.face(labels.name_for(!own), d, face, y, 1.02, 0.75, -s * HALF, WHITE, 0.);
}

/// Loose shapes in the four colours of the tile dado. The pattern itself is
/// made up; the photographs show plants and flowers cut into large panels.
fn mural(b: &Batch, a: f64, z: f64, x: f64, s: f64, f: f64) {
    b.sweep(Mat::PAINT, a + 0.3, z - 0.3, &[P(x, f + 0.05), P(x, f + 0.86)], 0xe9e6dc, 1.9, 6.);
    let tones = [0x24408e, 0xe3b92c, 0x3b4249, 0x4c8fae, 0xd77b32];
    for i in 0..js::floor((z - a - 2.) / 2.6) as usize {
        let d = a + 1.6 + i as f64 * 2.6 + (i * 7 % 5) as f64 * 0.12;
        let k = i * 3 % 5;
        let h = 0.26 + (i * 5 % 4) as f64 * 0.07;
        let at = |o: f64, y: f64| b.coord(d + o, x - s * 0.012, y);
        b.rod(Mat::PAINT, at(-0.42, f + 0.16), at(0.3, f + 0.2 + h), 0.012, tones[k], 0.2 + 0.05 * (i % 3) as f64);
        b.rod(Mat::PAINT, at(0.62, f + 0.74), at(0.2, f + 0.24), 0.012, tones[(k + 2) % 5], 0.17);
        let height = 0.2 + (i % 2) as f64 * 0.16;
        b.box_(Mat::PAINT, d + 1.2, x - s * 0.008, f + 0.4 + (i % 3) as f64 * 0.12, 0.014, height, 0.3, tones[(k + 1) % 5]);
    }
}

fn lift(b: &Batch, d: f64, x: f64, f: f64) {
    // About as wide as it is deep, and nearly twice a person high (#24777).
    let (w, l, h) = (2.6, 2.7, 4.);
    let bars = [0.06, 1.04, 2.02, 3., h];
    let (pane, frame) = (0x3f8f7d, 0x24604f);
    for k in [-1., 1.] {
        b.box_(Mat::GLASS, d, x + k * w / 2., f + h / 2., 0.03, h, l, pane);
        b.box_(Mat::GLASS, d + k * l / 2., x, f + h / 2., w, h, 0.03, pane);
        for j in [-1., 1.] {
            b.box_(Mat::PAINT, d + k * l / 2., x + j * w / 2., f + h / 2., 0.09, h, 0.09, frame);
        }
        for y in bars {
            b.box_(Mat::PAINT, d + k * l / 2., x, f + y, w, 0.06, 0.07, frame);
        }
        for y in bars {
            b.box_(Mat::PAINT, d, x + k * w / 2., f + y, 0.07, 0.06, l, frame);
        }
    }
    b.box_(Mat::STEEL, d, x, f + h + 0.05, w + 0.1, 0.08, l + 0.1, 0x7c8784);
    b.box_(Mat::STEEL, d, x, f + 1.1, w - 0.4, 2.1, l - 0.5, 0x9fa6a5);
}

// Naver blog gtree5115 224476551895; Commons ITC-Gyulhyeon_Station-Platform
// and the two views of the street front. The house spans both platforms.
const HOUSE_HALF: f64 = 17.6;
const CANOPY_HALF: f64 = 57.;
/// Middle of the stairs from the outer edge of the platform.
const YARD_STAIR: f64 = 1.42;
const CANOPY: f64 = 4.72;
fn yard(section: &Section) {
    let &Section { b, st, f, a, z, c, r, .. } = section;
    let (lo, hi) = (st.d - HOUSE_HALF, st.d + HOUSE_HALF);
    let from = js::max(a + 0.5, st.d - CANOPY_HALF);
    let to = js::min(z - 0.5, st.d + CANOPY_HALF);
    let wall = r + 0.1;
    let hall = station_hall(&b.course, st);
    for s in [-1., 1.] {
        for [u, v] in [[from, lo], [hi, to]] {
            canopy(section, s, u, v);
        }
        for [u, v] in [[a, from], [to, z]] {
            if v - u >= 2. {
                open_end(section, s, u, v);
            }
        }
        yard_side(section, s, hall.is_some());
    }
    // Bare concrete columns between the tracks, some with an upright board.
    for i in js::range_to(-2., 2.) {
        let d = st.d + i * 7.6;
        b.box_(Mat::CEMENT, d, c, (6.3 - 1.36) / 2., 0.56, 6.3 + 1.36, 0.8, 0x9b9996);
        if i % 2. == 0. {
            continue;
        }
        for s in [-1., 1.] {
            b.box_(Mat::STEEL, d, c + s * 0.29, f + 1.62, 0.03, 1.02, 0.52, 0x7f8a80);
            let key = if s == st.side { section.labels.pole } else { section.labels.far_pole };
            b.face(key, d, c + s * (0.31 + b.print_gap(d)), f + 1.62, 0.5, 1., s * HALF, WHITE, 0.);
        }
    }
    house(b, st, lo, hi, c, wall, f, hall.as_deref());
    roof_name(b, st, lo, hi, c, wall);
}

/// Blue cut-out letters on a light frame along the edges of the roof. Views
/// from the platform and from the street show them on an end and on a front.
fn roof_name(b: &Batch, st: &Platform, lo: f64, hi: f64, c: f64, wall: f64) {
    const NAME: &str = "Gyulhyeon roof name";
    let key = mat(NAME);
    let (w, h, y) = (9.6, 1.2, 12.5);
    if !b.kit.has(key) {
        let map = canvas_map(1024., 128., |p, u, v| {
            let face = |weight, size| Font::new(&["Seoul", "sans-serif"], weight, size);
            p.clear_rect(0., 0., u, v);
            p.set_fill_style(css("#2563a0"));
            p.set_stroke_style(css("#2563a0"));
            p.set_line_join(Join::Round);
            p.set_text_baseline(Baseline::Middle);
            p.set_text_align(Align::Left);
            p.set_font(face(800, 118.));
            for (i, t) in ["귤", "현", "역"].into_iter().enumerate() {
                let x = 8. + i as f64 * 158.;
                p.set_line_width(7.);
                p.stroke_text(t, x, 68., None);
                p.fill_text(t, x, 68., None);
            }
            p.set_font(face(700, 66.));
            p.set_line_width(4.);
            p.stroke_text("Gyulhyeon Station", 474., 82., 542.);
            p.fill_text("Gyulhyeon Station", 474., 82., 542.);
        });
        b.kit.sign(NAME, &Arc::new(map), 0.92);
        b.kit.edit(key, false, |m| m.alpha_test = 0.48);
    }
    b.own_sign(key);
    let board = |d: f64, x: f64, yaw: f64| {
        let along = js::abs(yaw) == HALF;
        b.face(key, d, x, y, w, h, yaw, WHITE, 0.);
        let back = if yaw == PI {
            -0.05
        } else if yaw == 0. {
            0.05
        } else {
            0.
        };
        let side = if along { -js::sign(yaw) * 0.05 } else { 0. };
        let p = |t: f64, q: f64| {
            let mut v = if along { b.coord(d + t, x, q) } else { b.coord(d, x + t, q) };
            *v.add(*b.coord(d + back, x + side, q).sub(b.coord(d, x, q)))
        };
        for q in [y - 0.55, y + 0.55] {
            b.rod(Mat::STEEL, p(-w / 2., q), p(w / 2., q), 0.025, 0xa9b0b4, 0.);
        }
        for i in js::range_to(0., 6.) {
            b.rod(Mat::STEEL, p((i / 6. - 0.5) * w, 11.58), p((i / 6. - 0.5) * w, y + 0.6), 0.025, 0xa9b0b4, 0.);
        }
    };
    board(lo - 0.2, c, 0.);
    board(hi + 0.2, c, PI);
    for s in [-1., 1.] {
        board(st.d, c + s * (wall + 0.3), s * HALF);
    }
}
fn canopy(&Section { b, st, f, c, r, .. }: &Section, s: f64, u: f64, v: f64) {
    let e = st.edge + c;
    let wall = r + 0.1;
    let roof = CANOPY;
    let survey = station_survey("Ka", &st.stop.code);
    let x = |u: f64| c + s * u;
    let sweep = |key: Mat, points: &[ProfilePoint], color: u32, step: f64| b.sweep(key, u, v, points, color, 1., step);
    // Shallow corrugated roof draining to the outside wall.
    let sheet = [P(x(e - 0.1), roof + 0.42), P(x(e - 0.1), roof + 0.62), P(x(wall + 0.5), roof + 0.24), P(x(wall + 0.5), roof + 0.02)];
    sweep(open_concrete::roof(b), &sheet, 0x8e9496, 5.);
    sweep(Mat::BASE, &[P3(x(e - 0.1), roof + 0.42, 1.3), P3(x(wall + 0.5), roof + 0.02, 1.3)], survey.ceiling.unwrap_or(0x787a80), 5.);
    for q in js::upto(e + 0.5, r, 1.05) {
        let fall = 0.066 * (q - e);
        let rib = [P(x(q - 0.035), roof + 0.36 - fall), P(x(q - 0.035), roof + 0.24 - fall), P(x(q + 0.035), roof + 0.24 - fall)];
        sweep(Mat::PAINT, &rib, 0x9ba0a2, 7.);
    }
    let duct = [P(x(e + 0.95), roof - 0.02), P(x(e + 0.95), roof - 0.12), P(x(e + 1.2), roof - 0.12), P(x(e + 1.2), roof - 0.02)];
    sweep(Mat::STEEL, &duct, 0x858a8c, 7.);
    // White dado, small panes in the lower row and tall ones above.
    let (sill, row, head) = (f + 1.02, f + 1.62, f + 3.02);
    sweep(Mat::BASE, &[P(x(wall), -1.36), P(x(wall), sill), P(x(wall - 0.18), sill), P(x(wall - 0.18), f)], 0xdddcda, 5.);
    sweep(Mat::GLASS, &[P(x(wall), sill), P(x(wall), head)], MINT, 5.);
    sweep(Mat::BASE, &[P(x(wall), head), P(x(wall), roof + 0.1)], PAINTED, 5.);
    for h in [sill + 0.03, row, row + 0.42, head] {
        let (near, far) = (x(wall - 0.02), x(wall - 0.1));
        sweep(Mat::PAINT, &[P(near, h - 0.035), P(far, h - 0.035), P(far, h + 0.035), P(near, h + 0.035)], PAINTED, 7.);
    }
    frames(u, v, 1.45, |d, _, _| b.box_(Mat::PAINT, d, x(wall - 0.05), (sill + head) / 2., 0.1, head - sill, 0.07, PAINTED));
    let post = survey.post_color.unwrap_or(0xcecdcc);
    frames(u + 1.6, v - 1.6, 6.1, |d, _, i| {
        // The front posts stand behind the doors, the rear ones by the wall.
        for (q, h) in [(e + 1.02, roof + 0.3), (r - 0.62, roof + 0.06)] {
            b.pole(Mat::BASE, d, x(q), (f + h) / 2., 0.125, h - f, post);
            b.pole(Mat::BASE, d, x(q), f + 0.24, 0.17, 0.1, 0xc3c4c3);
            b.pole(Mat::BASE, d, x(q), f + 0.1, 0.24, 0.2, 0xb9babb);
        }
        b.rod(Mat::PAINT, b.coord(d, x(e), roof + 0.22), b.coord(d, x(wall), roof - 0.06), 0.15, 0x9ba0a2, 0.11);
        if i % 3. == 1. {
            if !super::ki1_survey::bench(b, &st.stop.code, d + 2.3, x(r - 0.55), f) {
                seat(b, d + 2.3, x(r - 0.55), f);
            }
        }
    });
    let lamp = x((e + r) / 2. + 0.1);
    let trough = [P(lamp - 0.09, roof - 0.1), P(lamp - 0.06, roof - 0.02), P(lamp + 0.06, roof - 0.02), P(lamp + 0.09, roof - 0.1)];
    b.sweep(Mat::PAINT, u + 0.4, v - 0.4, &trough, 0xd9dbd8, 1., 7.);
    for d in js::upto(u + 1., v - 1., 2.4) {
        b.box_(Mat::LAMP, d, lamp, roof - 0.13, 0.1, 0.035, 1.35, 0xf4f8ff);
    }
}
/// Uncovered end with a wavy balustrade and lamp standards.
fn open_end(&Section { b, f, c, r, .. }: &Section, s: f64, u: f64, v: f64) {
    let wall = r + 0.1;
    let x = |u: f64| c + s * u;
    let kerb = [P(x(wall), -1.36), P(x(wall), f + 0.38), P(x(wall - 0.2), f + 0.38), P(x(wall - 0.2), f)];
    b.sweep(Mat::CEMENT, u, v, &kerb, 0xbdbbb4, 2., 5.);
    let rail = x(wall - 0.1);
    let n = js::round((v - u) / 2.4);
    let step = (v - u) / n;
    for i in js::range_to(0., n) {
        let d = u + i * step;
        b.pole(Mat::STEEL, d, rail, f + 0.82, 0.035, 0.9, 0xb4b7b8);
        if i == n {
            continue;
        }
        for j in js::range(0., 6.) {
            let at = |t: f64| b.coord(d + step * t, rail, f + 1.22 + 0.1 * js::sin(PI * t));
            b.rod(Mat::STEEL, at(j / 6.), at((j + 1.) / 6.), 0.028, 0xc3c6c7, 0.);
            b.box_(Mat::STEEL, d + step * ((j + 0.5) / 6.), rail, f + 0.82, 0.025, 0.78, 0.025, 0xb4b7b8);
        }
    }
    let (post, q) = ((u + v) / 2., x(r - 0.75));
    b.pole(Mat::STEEL, post, q, f + 2.1, 0.06, 4.2, 0xb9bbb9);
    globes(b, post, q, f + 4.3, 0.12);
}
fn yard_side(&Section { b, st, labels, f, c, r, .. }: &Section, s: f64, hall: bool) {
    let dir = b.course.dir;
    let e = st.edge + c;
    let wall = r + 0.1;
    let x = |u: f64| c + s * u;
    let own = (s == -1.) == (st.side == -1.);
    let q = x(r - YARD_STAIR);
    climb(b, st.d - if hall { 7.8 } else { 7.4 } * dir, q, f, dir);
    b.face(labels.exit, st.d - 8.35 * dir, q, f + 2.55, 2.2, 0.5, if dir > 0. { 0. } else { PI }, WHITE, 0.);
    b.box_(Mat::RUBBER, st.d - 8.25 * dir, q, f + 2.55, 2.3, 0.58, 0.16, 0x24262a);
    for k in [-0.8, 0.8] {
        b.box_(Mat::RUBBER, st.d - 8.25 * dir, q + k, (f + 2.8 + 6.3) / 2., 0.045, 6.3 - f - 2.8, 0.045, 0x24262a);
    }
    // Dark green columns carry the house. Two rows clear the stair.
    for i in js::range_to(-2., 2.) {
        let (d, q) = (st.d + i * 7.6, x(e + 2.02));
        b.pole(Mat::PAINT, d, q, (f + 6.3) / 2., 0.33, 6.3 - f, GREEN);
        b.pole(Mat::CHROME, d, q, f + 0.16, 0.345, 0.32, 0xb9bcba);
        if i % 2. != 0. {
            globes(b, d, q, f + 2.95, 0.33);
        }
    }
    for t in [-46., -34., -22., 22., 34., 46.] {
        plaque(b, labels, st.d + t * dir, x(wall - 0.13), x(wall - 0.155), f + 2.06, s, own);
    }
    let q = x((e + r) / 2. - 0.15);
    for t in [-41., 26.] {
        board(b, labels.led, st.d + t * dir, q, f + 2.62, 2.1, 0.6, CANOPY);
    }
    for t in [-28., 43.] {
        guide(b, st, s, st.d + t * dir, q, f + 2.62, CANOPY);
    }
}

/// Where the trains go, in white on grey towards the track, and the way out in
/// black on yellow, on one hanging board (4495). The size is an estimate.
fn guide(b: &Batch, st: &Platform, s: f64, d: f64, x: f64, y: f64, top: f64) {
    let stations = &b.course.stations;
    let own = (s == -1.) == (st.side == -1.);
    let next = if own { stations.get(st.index + 1) } else { st.index.checked_sub(1).map(|i| &stations[i]) }.map(|s| &s.stop);
    let end = &stations[if own { stations.len() - 1 } else { 0 }].stop;
    let (w, h) = (2.9, 0.44);
    // The next stop and the last one, once each.
    let stops = |pick: fn(&Stop) -> &str, gap: &str| {
        let last = pick(end);
        match next.map(pick).filter(|s| !s.is_empty() && *s != last) {
            Some(first) => format!("{first}{gap}{last}"),
            None => last.to_owned(),
        }
    };
    let print = |left: bool| {
        let name = format!("Gyulhyeon guide {}{s}{left}", b.course.dir);
        let key = mat(&name);
        if !b.kit.has(key) {
            let map = canvas_map(1024., 155., |p, u, v| {
                let half = u * 0.49;
                let (to, out) = if left { (0., half) } else { (u - half, 0.) };
                p.set_fill_style(css("#59626a"));
                p.fill_rect(to, 0., half, v);
                p.set_fill_style(css("#e8b83a"));
                p.fill_rect(out, 0., u - half, v);
                p.set_text_align(Align::Center);
                p.set_text_baseline(Baseline::Middle);
                p.set_line_width(9.);
                let arrow = |at: f64, k: f64, color: &str| {
                    p.set_stroke_style(css(color));
                    p.begin_path();
                    p.move_to(at - k * 30., v / 2.);
                    p.line_to(at + k * 30., v / 2.);
                    p.move_to(at + k * 4., v / 2. - 26.);
                    p.line_to(at + k * 30., v / 2.);
                    p.line_to(at + k * 4., v / 2. + 26.);
                    p.stroke();
                };
                let k = if left { -1. } else { 1. };
                let mid = to + half / 2. - k * 34.;
                p.set_fill_style(css("#ffffff"));
                p.set_font(seoul(700, 47.));
                p.fill_text(&stops(|s| &s.name, " "), mid, v * 0.42, half - 110.);
                p.set_font(seoul(500, 21.));
                p.fill_text(&stops(|s| &s.en, "  "), mid, v * 0.76, half - 110.);
                arrow(if left { 48. } else { u - 48. }, k, "#ffffff");
                p.set_fill_style(css("#26282b"));
                p.set_font(seoul(700, 62.));
                p.fill_text("나가는 곳", out + (u - half) / 2., v * 0.52, 300.);
                arrow(if left { u - 54. } else { 54. }, -k, "#26282b");
            });
            b.kit.sign(&name, &Arc::new(map), 0.92);
        }
        b.own_sign(key);
        key
    };
    for j in [-1.1, 1.1] {
        b.box_(Mat::RUBBER, d, x + j, (top + y) / 2., 0.03, top - y, 0.03, 0x8d9194);
    }
    b.box_(Mat::RUBBER, d, x, y, w + 0.04, h + 0.04, 0.12, 0x4a5056);
    // The track lies to the left of somebody who looks ahead from the platform on the right.
    for j in [-1., 1.] {
        let key = print(s * b.course.layout_sign(d) * j < 0.);
        b.face(key, d + j * (0.066 + b.print_gap(d)), x, y, w, h, if j > 0. { PI } else { 0. }, WHITE, 0.);
    }
}

/// The treads rise by the outer wall towards the running direction. Their
/// spacing matches the common stair, so that passengers can use it.
pub fn climb(b: &Batch, base: f64, x: f64, f: f64, dir: f64) {
    let (top, w) = (7.62, 2.14);
    let n = js::ceil((top - f) / 0.163);
    let pitch = 14.4 / n;
    for j in js::range(0., n) {
        let d = base + dir * j * pitch;
        let h = (j + 1.) * (top - f) / n;
        let thick = js::min(h, 0.62);
        b.box_(Mat::CEMENT, d, x, f + h - thick / 2., w, thick, pitch + 0.006, 0xa3a29d);
        b.box_(Mat::STEEL, d - dir * pitch * 0.41, x, f + h, w, 0.018, 0.05, 0xcdc9bf);
    }
    let head = base + dir * 14.4;
    for o in [-1., 1.] {
        let q = x + o * w / 2.;
        b.rod(Mat::BASE, b.coord(base, q, f + 0.1), b.coord(head, q, top - 0.1), 0.04, 0xd4d4d0, 0.62);
        for h in [0.34, 0.98] {
            b.rod(Mat::CHROME, b.coord(base, q, f + h), b.coord(head, q, top + h), 0.034, 0xd2d5d5, 0.);
        }
        for i in js::range_to(0., 12.) {
            b.box_(Mat::STEEL, base + dir * 14.4 * i / 12., q, f + 0.5 + i / 12. * (top - f), 0.045, 0.96, 0.045, 0xb0b4b4);
        }
    }
    b.box_(Mat::BUMPS, base - dir * 0.5, x, f + 0.0105, w, 0.025, 0.4, WHITE);
}

const FRAME: u32 = 0xe4e3dc;
const SKIN: u32 = 0xd9d6cc;
/// Street front: an arcade beside the platforms, with round windows above.
#[allow(clippy::too_many_arguments)]
fn house(b: &Batch, st: &Platform, lo: f64, hi: f64, c: f64, wall: f64, f: f64, hall: Option<&Hall>) {
    let (under, floor, top) = (6.36, 7.12, 11.3);
    match hall {
        Some(hall) => deck_slab(b, st, hall, [lo - st.d, hi - st.d], [c - wall - 0.1, c + wall + 0.1], 0xa19f98),
        None => b.box_(Mat::CEMENT, st.d, c, (under + floor) / 2., 2. * wall + 0.3, floor - under, hi - lo, 0xa19f98),
    }
    // The beams and the lamps stop at the openings of the stairs.
    let cut = |d: f64, reach: f64| hall.filter(|hall| d > hall.well[0] - reach && d < hall.well[1] + reach);
    frames(lo + 0.6, hi - 0.6, 5.6, |d, _, _| {
        let mut from = c - wall;
        for [p, q] in cut(d, 0.3).map_or(vec![], |hall| hall.holes()).into_iter().chain([[c + wall; 2]]) {
            if p - from > 0.01 {
                b.box_(Mat::BASE, d, (from + p) / 2., under - 0.12, p - from, 0.28, 0.42, 0x96958f);
            }
            from = q;
        }
    });
    for x in [-0.5, 0.5] {
        for d in js::upto(lo + 1.6, hi - 1., 2.4) {
            if cut(d, 0.8).is_some() {
                continue;
            }
            b.box_(Mat::LAMP, d, c + x * (wall + st.edge + c), under - 0.07, 0.12, 0.05, 1.35, 0xf4f8ff);
        }
    }
    b.box_(Mat::BASE, st.d, c, top + 0.14, 2. * wall + 0.8, 0.28, hi - lo + 0.7, 0xb4b5b0);
    let n = 7.;
    let bay = (hi - lo) / n;
    for s in [-1., 1.] {
        let q = c + s * (wall + 0.12);
        b.sweep(Mat::BASE, lo, hi, &[P(q, -1.36), P(q, f + 0.42)], SKIN, 1., 5.);
        let string =
            [P(q + s * 0.06, floor - 0.5), P(q + s * 0.12, floor - 0.42), P(q + s * 0.12, floor - 0.2), P(q + s * 0.06, floor - 0.12)];
        b.sweep(Mat::BASE, lo, hi, &string, FRAME, 1., 5.);
        for i in js::range(0., n) {
            let d = lo + (i + 0.5) * bay;
            arcade(b, d, q, s, bay, f, floor);
            // Two bays have square windows, as on the photographed front.
            let y = 9.3;
            if i == 3. || i == 4. {
                b.box_(Mat::STEEL, d, q + s * 0.03, y, 0.08, 2., bay * 0.74, 0x33665b);
            } else {
                b.rod(Mat::STEEL, b.coord(d, q - s * 0.05, y), b.coord(d, q + s * 0.07, y), 0.92, 0x33665b, 0.);
            }
            b.box_(Mat::PAINT, d, q + s * 0.08, y, 0.04, 0.06, 1.8, FRAME);
            b.box_(Mat::PAINT, d, q + s * 0.08, y, 0.04, 1.8, 0.06, FRAME);
            b.box_(Mat::BASE, d - bay / 2., q + s * 0.05, (top + f) / 2., 0.18, top - f, 0.34, FRAME);
        }
        b.sweep(Mat::BASE, lo, hi, &[P(q, floor - 0.5), P(q, top)], SKIN, 1., 5.);
    }
    // The gables face along the line, with a long dark window over the tracks.
    for d in [lo, hi] {
        b.box_(Mat::BASE, d, c, (floor + top) / 2., 2. * wall + 0.24, top - floor, 0.2, SKIN);
        b.box_(Mat::STEEL, d, c, 9.3, 2. * wall - 3., 1.9, 0.26, 0x3c6f63);
        for i in js::range_to(-4., 4.) {
            b.box_(Mat::PAINT, d, c + i * (2. * wall - 3.) / 9., 9.3, 0.08, 1.9, 0.3, FRAME);
        }
        b.box_(Mat::PAINT, d, c, 8.22, 2. * wall - 2.6, 0.14, 0.32, FRAME);
    }
}
/// One arch of the street front around `d`.
fn arcade(b: &Batch, d: f64, q: f64, s: f64, bay: f64, f: f64, floor: f64) {
    let spring = f + 1.55;
    let half = bay * 0.38;
    let crown = spring + half;
    let p = |d: f64, y: f64, lift: f64| b.coord(d, q + s * lift, y);
    let wall = |a, b_, c, d| b.quad(Mat::BASE, a, b_, c, d, SKIN, 1.);
    for k in [-1., 1.] {
        let (pier, jamb) = (d + k * bay / 2., d + k * half);
        wall(p(pier, f + 0.42, 0.), p(jamb, f + 0.42, 0.), p(jamb, spring, 0.), p(pier, spring, 0.));
    }
    b.quad(
        Mat::GLASS,
        p(d - half, f + 0.42, -0.06),
        p(d + half, f + 0.42, -0.06),
        p(d + half, crown, -0.06),
        p(d - half, crown, -0.06),
        0x5fa28e,
        1.,
    );
    let m = 8.;
    let ring = |j: f64| [d + half * js::cos(PI * j / m), spring + half * js::sin(PI * j / m)];
    for j in js::range(0., m) {
        let ([u, y], [v, h]) = (ring(j), ring(j + 1.));
        wall(p(u, y, 0.), p(v, h, 0.), p(v, floor - 0.5, 0.), p(u, floor - 0.5, 0.));
        b.rod(Mat::PAINT, p(u, y, 0.03), p(v, h, 0.03), 0.05, FRAME, 0.12);
        if j % 2. == 0. && j != 0. {
            b.rod(Mat::PAINT, p(d, spring, -0.02), p(u, y, -0.02), 0.03, FRAME, 0.);
        }
    }
    for k in [-1., 1.] {
        let (pier, jamb) = (d + k * bay / 2., d + k * half);
        wall(p(pier, spring, 0.), p(jamb, spring, 0.), p(jamb, floor - 0.5, 0.), p(pier, floor - 0.5, 0.));
    }
    for y in [f + 1.02, spring] {
        b.rod(Mat::PAINT, p(d - half, y, -0.02), p(d + half, y, -0.02), 0.04, FRAME, 0.);
    }
    for j in js::range(1., 4.) {
        let u = d - half + half * j / 2.;
        b.rod(Mat::PAINT, p(u, f + 0.42, -0.02), p(u, spring, -0.02), 0.03, FRAME, 0.);
    }
}
