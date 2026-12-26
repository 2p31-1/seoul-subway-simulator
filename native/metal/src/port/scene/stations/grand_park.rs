//! src/scene/stations/grand-park.ts
//!
//! Footbridge of Incheon Grand Park Station to exits 2 and 3 on the far
//! pavement of the divided road. Commons, ITC-Incheon_Grand_Park_Stn-Exit_2
//! and the series 인천대공원역_2번_출입구, _3번_출입구, _육교_위: steel box
//! girder, arched green glazing, a flight one way and escalators the other,
//! a lift behind the landing. The mapped position of exit 2 fixes the place;
//! the level follows from the headroom over the road. Sizes are estimates.
use super::incheon2::stone;
use crate::canvas::{Align, Baseline, Font, canvas_map, css};
use crate::course::Platform;
use crate::geom::{Shade, Vector3};
use crate::js;
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::*;
use crate::scene::rail_ground::rail_street;
use std::sync::Arc;

const STEEL: u32 = 0xaeb6b5;
const GREEN: u32 = 0x5f8f7d;
const SHEET: u32 = 0xb4c4b8;
const PALE: u32 = 0xe2e6e3;
const DARK: u32 = 0x34363a;
const DECK: f64 = -2.05;
const NEAR: f64 = 8.6;
const LANDING: [f64; 2] = [40.4, 45.];
const LINE: [f64; 2] = [27.3, 30.9];
const INNER: f64 = 41.35;
const OUTER: f64 = 44.45;

/// Offsets along the platform and across the road from the track axis.
struct Site<'a> {
    b: &'a Batch,
    d: f64,
    c: f64,
    side: f64,
}
impl Site<'_> {
    fn at(&self, t: f64) -> f64 {
        self.d + t * self.b.course.dir
    }
    fn x(&self, u: f64) -> f64 {
        self.c - self.side * u
    }
    fn p(&self, t: f64, u: f64, h: f64) -> Vector3 {
        self.b.coord(self.at(t), self.x(u), h)
    }
    #[allow(clippy::too_many_arguments)]
    fn block<'c>(&self, key: Mat, t: f64, u: f64, h: f64, w: f64, k: f64, l: f64, color: impl Into<Shade<'c>>) {
        self.b.box_(key, self.at(t), self.x(u), h, w, k, l, color);
    }
    fn sign(&self, key: Mat, [t, u, h]: [f64; 3], w: f64, k: f64, yaw: f64) {
        self.b.face(key, self.at(t), self.x(u), h, w, k, yaw, WHITE, 0.);
    }
    fn ground(&self, t: f64, u: f64) -> f64 {
        rail_street(&self.b.course, self.at(t), self.x(u), -7.4)
    }
}

pub fn grand_park_bridge(b: &Batch, st: &Platform, c: f64) {
    // The road lies on the same side in the world, whichever way the layout runs.
    let site = &Site { b, d: st.d, c, side: b.course.dir * b.course.layout_sign(st.d) };
    let p = |t: f64, u: f64, h: f64| site.p(t, u, h);
    let mid = (LINE[0] + LINE[1]) / 2.;
    let centre = (LANDING[0] + LANDING[1]) / 2.;

    // White link from the end of the ticket hall.
    site.block(Mat::BASE, 26.8, 6.7, -0.95, 3.8, 4.1, 8.8, PALE);
    site.block(Mat::GLASS, mid, 8.63, -0.75, 0.05, 2.3, 2.5, 0x8fb7b0);
    // Girder, deck and the pier on the central reservation.
    let span = LANDING[0] - NEAR;
    site.block(Mat::BASE, mid, NEAR + span / 2., DECK - 0.68, span, 0.9, 2.1, STEEL);
    site.block(Mat::CEMENT, mid, NEAR + span / 2., DECK - 0.12, span, 0.24, 3.6, 0xb4b4ae);
    site.block(Mat::CEMENT, mid, centre, DECK - 0.2, LANDING[1] - LANDING[0], 0.4, 4.6, 0xb4b4ae);
    let pier = |t: f64, u: f64, w: f64| {
        let foot = site.ground(t, u) - 0.8;
        let top = DECK - 0.4;
        site.block(Mat::COLUMN, t, u, (top + foot) / 2., w, top - foot, w, 0xc4c6c2);
    };
    pier(mid, 22.9, 0.95);
    for t in LINE {
        for u in [41., 44.4] {
            pier(t, u, 0.55);
        }
    }
    // Arched glazing over the crossing.
    let arch: [[f64; 2]; 5] = std::array::from_fn(|i| {
        let q = PI * (0.12 + 0.76 * i as f64 / 4.);
        [mid - 2. * js::cos(q), DECK + 2.15 + 1.05 * js::sin(q)]
    });
    for (i, pair) in arch.windows(2).enumerate() {
        let ([t, h], [v, k]) = (pair[0], pair[1]);
        // The green sheet over the walkway reads as solid from the road.
        let (key, color) = if i % 3 != 0 { (Mat::BASE, 0x58a894) } else { (Mat::GLASS, 0x4fa08e) };
        b.quad(key, p(t, NEAR, h), p(t, LANDING[0], h), p(v, LANDING[0], k), p(v, NEAR, k), color, 1.);
    }
    let bays = 7.;
    for i in js::range_to(0., bays) {
        let u = NEAR + 0.1 + (span - 0.2) * i / bays;
        for t in LINE {
            b.rod(Mat::PAINT, p(t, u, DECK), p(t, u, DECK + 2.6), 0.05, GREEN, 0.);
        }
        for pair in arch.windows(2) {
            let ([t, h], [v, k]) = (pair[0], pair[1]);
            b.rod(Mat::PAINT, p(t, u, h), p(v, u, k), 0.04, GREEN, 0.);
        }
    }
    for t in LINE {
        for h in [0.18, 0.62, 1.12] {
            b.rod(Mat::STEEL, p(t, NEAR, DECK + h), p(t, LANDING[0], DECK + h), 0.028, STEEL, 0.);
        }
        site.block(Mat::GLASS, t, NEAR + span / 2., DECK + 0.6, span, 0.8, 0.03, 0xa9c8c2);
    }
    // Roof and corner posts of the landing, open towards the bridge.
    site.block(Mat::BASE, mid, centre, DECK + 2.95, 5., 0.16, 5.2, SHEET);
    site.block(Mat::PAINT, mid, centre, DECK + 2.82, 5.04, 0.14, 5.24, GREEN);
    for t in [27., 31.2] {
        for u in [40.6, 44.8] {
            b.rod(Mat::PAINT, p(t, u, DECK), p(t, u, DECK + 2.8), 0.07, GREEN, 0.);
        }
    }
    for h in [0.62, 1.12] {
        b.rod(Mat::STEEL, p(26.9, 45., DECK + h), p(31.3, 45., DECK + h), 0.028, STEEL, 0.);
    }
    // Lift behind the landing.
    let lift = site.ground(mid, 46.2) - 0.3;
    let head = DECK + 3.4;
    site.block(Mat::BASE, mid, 46.2, (lift + DECK) / 2., 2.3, DECK - lift, 2.5, 0xcfd3d1);
    site.block(Mat::GLASS, mid, 46.2, (DECK + head) / 2., 2.2, head - DECK, 2.4, 0x8fb7b0);
    site.block(Mat::BASE, mid, 46.2, head + 0.1, 2.4, 0.2, 2.6, STEEL);
    flight(site, 26.8, 17., "2");
    flight(site, 31.4, 42.3, "3");
}

fn flight(site: &Site, from: f64, to: f64, exit: &str) {
    let b = site.b;
    let p = |t: f64, u: f64, h: f64| site.p(t, u, h);
    let s = js::sign(to - from);
    let u = (INNER + OUTER) / 2.;
    let foot = site.ground(to, u) + 0.12;
    let h = |t: f64| DECK + (foot - DECK) * (t - from) / (to - from);
    let plate = |key: Mat, q: f64, low: f64, high: f64, color: u32| {
        b.quad(key, p(from, q, h(from) + low), p(to, q, foot + low), p(to, q, foot + high), p(from, q, h(from) + high), color, 1.);
    };
    if exit == "2" {
        let n = 22.;
        for i in js::range(0., n) {
            let t = from + (to - from) * (i + 0.5) / n;
            site.block(Mat::GRANITE, t, u, h(t) - 0.1, 2.9, 0.2, js::abs(to - from) / n + 0.02, stone(0xb9b7b1, 3.4));
        }
    } else {
        for k in [-0.72, 0.72] {
            let q = u + k;
            b.quad(
                Mat::RUBBER,
                p(from, q - 0.5, h(from) + 0.02),
                p(from, q + 0.5, h(from) + 0.02),
                p(to, q + 0.5, foot + 0.02),
                p(to, q - 0.5, foot + 0.02),
                0x35383a,
                1.,
            );
            for e in [-0.58, 0.58] {
                plate(Mat::STEEL, q + e, -0.1, 0.7, 0xb9bdbe);
                b.rod(Mat::RUBBER, p(from, q + e, h(from) + 0.95), p(to, q + e, foot + 0.95), 0.05, 0x202325, 0.);
            }
        }
    }
    b.quad(
        Mat::BASE,
        p(from, INNER, h(from) - 0.55),
        p(to, INNER, foot - 0.12),
        p(to, OUTER, foot - 0.12),
        p(from, OUTER, h(from) - 0.55),
        0xa7aca9,
        1.,
    );
    let ground = |t: f64, u: f64| site.ground(t, u);
    forecourt(b, &p, &ground, [to, to + s * 6.5], [INNER - 1.9, OUTER + 0.6]);
    // The covering keeps parallel to the flight and levels out at the foot.
    let eave = to + s * 1.9;
    for w in [INNER - 0.2, OUTER + 0.2] {
        for o in [-0.06, 0.06] {
            plate(Mat::BASE, w + o, -0.55, 0.08, STEEL);
        }
        b.rod(Mat::PAINT, p(from, w, h(from) + 2.75), p(to, w, foot + 2.75), 0.05, GREEN, 0.);
        b.rod(Mat::PAINT, p(to, w, foot + 2.75), p(eave, w, foot + 2.75), 0.05, GREEN, 0.);
        for y in [0.62, 1.08] {
            b.rod(Mat::STEEL, p(from, w, h(from) + y), p(to, w, foot + y), 0.025, STEEL, 0.);
        }
        for i in js::range_to(1., 3.) {
            let t = from + (to - from) * i / 3.;
            b.rod(Mat::PAINT, p(t, w, h(t) - 0.1), p(t, w, h(t) + 2.75), 0.06, GREEN, 0.);
        }
        b.rod(Mat::PAINT, p(eave - s * 0.1, w, foot), p(eave - s * 0.1, w, foot + 2.75), 0.07, GREEN, 0.);
    }
    let a = INNER - 0.4;
    let z = OUTER + 0.4;
    for lift in [2.86, 2.94] {
        b.quad(Mat::BASE, p(from, a, h(from) + lift), p(from, z, h(from) + lift), p(to, z, foot + lift), p(to, a, foot + lift), SHEET, 1.);
        b.quad(Mat::BASE, p(to, a, foot + lift), p(to, z, foot + lift), p(eave, z, foot + lift), p(eave, a, foot + lift), SHEET, 1.);
    }
    // Dark fascia with the station name, and the pillar beside the mouth.
    let yaw = if s * b.course.dir > 0. { PI } else { 0. };
    let [name, post] = exit_boards(b, "인천대공원", "Incheon Grand Park", exit);
    site.block(Mat::RUBBER, eave, u, foot + 2.72, 4., 0.5, 0.16, DARK);
    site.sign(name, [eave + s * 0.09, u, foot + 2.72], 3.9, 0.488, yaw);
    let q = INNER - 1.1;
    let t = eave + s * 2.4;
    let base = site.ground(t, q);
    site.block(Mat::STEEL, t, q, base + 1.95, 0.42, 3.9, 0.42, 0x8b8e90);
    for k in [-1., 1.] {
        site.sign(post, [t + k * 0.215, q, base + 1.95], 0.42, 3.9, if k * b.course.dir > 0. { PI } else { 0. });
    }
}

/// Length after which the pattern of the pavers returns.
pub const PAVERS: f64 = 1.6;
/// Green pavers of 20 cm with a white one in every eighth place, the same
/// round all elevated stations of the line (#27239, #27241, #3284, #27253).
pub fn green_pavers(b: &Batch) -> Mat {
    const NAME: &str = "green-pavers";
    if !b.kit.has(mat(NAME)) {
        let map = canvas_map(256., 256., |p, w, _| {
            let rng = random(201.);
            let step = w / 8.;
            p.set_fill_style(css("#59716a"));
            p.fill_rect(0., 0., w, w);
            for j in 0..8 {
                for i in 0..8 {
                    let white = i % 4 == j / 2 % 2 * 2 && j % 2 == 0;
                    let light = rng.next();
                    let tone = if white {
                        "#d9dcd6"
                    } else if light < 0.3 {
                        "#6f9187"
                    } else if light < 0.65 {
                        "#7d9b91"
                    } else {
                        "#8aa79d"
                    };
                    p.set_fill_style(css(tone));
                    p.fill_rect(f64::from(i) * step + 0.8, f64::from(j) * step + 0.8, step - 1.6, step - 1.6);
                }
            }
        });
        b.kit.set(NAME, Material { map: Some(Arc::new(map.repeating())), roughness: 0.9, ..Material::standard() });
    }
    mat(NAME)
}
/// Green pavers in front of a flight, laid on the slope of the ground.
pub fn forecourt(
    b: &Batch,
    p: &dyn Fn(f64, f64, f64) -> Vector3,
    ground: &dyn Fn(f64, f64) -> f64,
    [from, to]: [f64; 2],
    [near, far]: [f64; 2],
) {
    paved(b, p, ground, [from, to], [near, far], (green_pavers(b), 0xffffff, PAVERS));
}
/// The same in another material, given with its colour and pitch.
pub fn paved(
    b: &Batch,
    p: &dyn Fn(f64, f64, f64) -> Vector3,
    ground: &dyn Fn(f64, f64) -> f64,
    [from, to]: [f64; 2],
    [near, far]: [f64; 2],
    (key, color, pitch): (Mat, u32, f64),
) {
    let n = 4.;
    let q = |i: f64, j: f64| {
        let t = from + (to - from) * i / n;
        let u = near + (far - near) * j / 2.;
        p(t, u, ground(t, u) + 0.07)
    };
    for i in js::range(0., n) {
        for j in [0., 1.] {
            b.quad(key, q(i, j), q(i + 1., j), q(i + 1., j + 1.), q(i, j + 1.), color, pitch);
        }
    }
}

const FACE: [&str; 2] = ["Seoul", "sans-serif"];
/// Station name over the mouth of an exit and on the pillar beside it, as
/// photographed at the elevated stations of Incheon Line 2.
pub fn exit_boards(b: &Batch, ko: &str, en: &str, exit: &str) -> [Mat; 2] {
    let name = format!("{en} exit {exit}");
    let post = format!("{name} pillar");
    let keys = [mat(&name), mat(&post)];
    if !b.kit.has(keys[0]) {
        let map = canvas_map(512., 64., |c, w, k| {
            c.set_fill_style(css("#34363a"));
            c.fill_rect(0., 0., w, k);
            c.set_fill_style(css("#f2a900"));
            c.begin_path();
            c.arc(36., 32., 20., 0., 7.);
            c.fill();
            c.fill_rect(w - 58., 8., 48., 48.);
            c.set_text_baseline(Baseline::Middle);
            c.set_text_align(Align::Left);
            c.set_fill_style(css("#ffffff"));
            c.set_font(Font::new(&FACE, 700, 34.));
            c.fill_text(ko, 76., 34., None);
            c.set_font(Font::new(&FACE, 500, 19.));
            c.fill_text(en, 264., 34., None);
            c.set_text_align(Align::Center);
            c.set_fill_style(css("#34363a"));
            c.set_font(Font::new(&FACE, 700, 36.));
            c.fill_text(exit, w - 34., 34., None);
        });
        b.kit.sign(&name, &Arc::new(map), 0.92);
    }
    if !b.kit.has(keys[1]) {
        let map = canvas_map(96., 768., |c, w, k| {
            c.set_fill_style(css("#8b8e90"));
            c.fill_rect(0., 0., w, k);
            c.set_fill_style(css("#303236"));
            c.fill_rect(0., 96., w, 430.);
            c.set_fill_style(css("#ee8a1e"));
            c.fill_rect(0., 0., w, 96.);
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            c.set_fill_style(css("#ffffff"));
            c.fill_rect(30., 22., 36., 44.);
            c.set_fill_style(css("#ee8a1e"));
            c.fill_rect(36., 28., 24., 16.);
            c.set_fill_style(css("#ffca34"));
            c.set_font(Font::new(&FACE, 700, 58.));
            c.fill_text(exit, 48., 142., None);
            c.set_fill_style(css("#ffffff"));
            c.set_font(Font::new(&FACE, 700, 50.));
            for (i, t) in ko.chars().enumerate() {
                c.fill_text(t.encode_utf8(&mut [0; 4]), 48., 214. + i as f64 * 56., None);
            }
        });
        b.kit.sign(&post, &Arc::new(map), 0.92);
    }
    for key in keys {
        b.own_sign(key);
    }
    keys
}
