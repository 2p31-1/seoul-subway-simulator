//! src/scene/far-bridges.ts
use super::bridges::{Span, spans};
use super::dongho_truss::{DONGHO_PIERS, dongho_truss};
use super::han_crossings::{HAN_SPANS, HanSpan, deck_level, deck_offset};
use super::materials::LightMode;
use crate::course::Course;
use crate::js;
use crate::geom::{BoxGeometry, Color, Euler, Geometry, Matrix4, Quaternion, Vector3, v3};
use crate::material::{Mat, Material, Program, Side, Surfaces, mat};
use crate::model::{Draw, Instance, Model, ModelId, SceneSink};
use std::sync::{Arc, LazyLock};
use super::seoul_facades::MIRROR_LAYER;

const AXIS: Vector3 = v3(1., 0., 0.);
const PALE: u32 = 0xc0bbb0;
const CONCRETE: u32 = 0xaba89e;
const SHADOW: u32 = 0x696967;
const STEEL: u32 = 0x697178;
const SIDES: [f64; 2] = [-1., 1.];

// Shore piers in metres from the even-span layout. A lateral sweep over
// the projected seoul-streets rows found several bank roads under the
// default supports. Shift these along the bridge axis to the nearest
// clear shoulder. A null entry leaves the abutment over a junction open.
#[rustfmt::skip]
const PIER_SHIFT: &[(&str, &[(i32, Option<f64>)])] = &[
    ("방화대교", &[(15, Some(-50.))]), ("마곡대교", &[(17, Some(1.))]), ("가양대교", &[(2, Some(4.)), (21, Some(-22.))]),
    ("월드컵대교", &[(16, Some(-34.))]), ("성산대교", &[(1, Some(14.)), (15, Some(3.))]),
    ("양화대교 북단", &[(0, Some(11.))]), ("양화대교 남단", &[(8, Some(6.))]), ("당산철교", &[(0, None), (1, Some(8.)), (25, Some(-13.))]),
    ("서강대교", &[(4, Some(-9.)), (5, Some(3.))]), ("마포대교", &[(1, Some(6.))]), ("원효대교", &[(0, Some(9.)), (18, Some(-9.))]),
    ("한강철교", &[(0, Some(35.))]), ("동작대교", &[(0, Some(21.)), (4, Some(-3.)), (5, Some(-9.))]), ("한남대교", &[(25, Some(23.))]),
    ("성수대교", &[(2, Some(-12.)), (10, Some(-8.))]),
    ("영동대교", &[(1, Some(-7.)), (18, Some(2.))]), ("청담대교", &[(0, None), (1, Some(6.)), (6, Some(-26.)), (19, Some(2.)), (20, Some(1.))]),
    ("잠실대교", &[(1, Some(8.)), (24, Some(9.))]), ("잠실철교", &[(0, Some(1.)), (30, Some(-8.))]), ("올림픽대교", &[(0, Some(33.)), (18, Some(-9.))]),
    ("천호대교", &[(1, Some(-24.)), (19, Some(-14.)), (21, Some(-14.))]), ("광진교", &[(1, Some(-15.))]),
];

/// The instances of one crossing in its local frame.
struct Parts<'a> {
    s: &'a HanSpan,
    coarse: bool,
    fascia_light: u32,
    instances: Vec<Instance>,
    day: Vec<u32>,
    lights: Vec<u32>,
    start: Vector3,
    end: Vector3,
    rotation: Quaternion,
    scale: Vector3,
}
#[allow(clippy::too_many_arguments)]
impl Parts<'_> {
    fn is(&self, name: &str) -> bool {
        self.s.name == name
    }
    fn level(&self, d: f64) -> f64 {
        deck_level(self.s, d / self.s.length)
    }
    fn instance(&self) -> Instance {
        Instance::new(Matrix4::new().compose(self.start, self.rotation, self.scale), [0.; 3])
    }
    fn member(&mut self, a: f64, q: f64, y: f64, b: f64, r: f64, z: f64, w: f64, h: f64, col: u32, lit: u32) {
        self.start = v3(a, self.level(a) + y, q + deck_offset(self.s, a));
        self.end = v3(b, self.level(b) + z, r + deck_offset(self.s, b));
        let length = self.start.distance_to(self.end);
        if length < 0.001 {
            return;
        }
        self.start.lerp(self.end, 0.5);
        self.end.sub(self.start).normalize();
        self.rotation.set_from_unit_vectors(AXIS, self.end);
        self.scale.set(length, h, w);
        self.instances.push(self.instance());
        self.day.push(col);
        self.lights.push(lit);
    }
    fn bar(&mut self, a: f64, b: f64, q: f64, y: f64, w: f64, h: f64, col: u32, lit: u32, end_y: f64) {
        let (mut d, mut height) = (a, y);
        // Overlap the end faces at bends to avoid daylight along the outside
        // of the curve, particularly on Dongjak's northern approach.
        for p in self.s.curve.iter().flatten() {
            if p.d <= a + 0.01 || p.d >= b - 0.01 || p.d == 0. || p.d == self.s.length {
                continue;
            }
            let mid = y + (end_y - y) * (p.d - a) / (b - a);
            self.member(d, q, height, p.d + js::min(2., w * 0.1), q, mid, w, h, col, lit);
            d = p.d - js::min(2., w * 0.1);
            height = mid;
        }
        self.member(d, q, height, b, q, end_y, w, h, col, lit);
    }
    /// `bar` at one height and unlit.
    fn rail(&mut self, a: f64, b: f64, q: f64, y: f64, w: f64, h: f64, col: u32) {
        self.bar(a, b, q, y, w, h, col, 0, y);
    }
    fn post(&mut self, d: f64, q: f64, base: f64, top: f64, w: f64, depth: f64, col: u32) {
        self.member(d, q, base, d, q, top, w, depth, col, 0);
    }
    // Three crossed sections approximate the circular Hannam piers in
    // the same draw as the rectangular decks and the rest of the bridge.
    fn column(&mut self, d: f64, q: f64, base: f64, top: f64, r: f64, col: u32) {
        for i in 0..3 {
            let i = i as f64;
            self.post(d, q, base, top - i * 0.008, r * 1.73, r, col);
            if i != 0. {
                let turn = *Quaternion::default().set_from_axis_angle(AXIS, i * js::PI / 3.);
                self.rotation.multiply(turn);
                *self.instances.last_mut().unwrap() = self.instance();
            }
        }
    }
    fn deck(&mut self, a: f64, b: f64, q: f64, width: f64, y: f64, end_y: f64) {
        let (colour, fascia, coarse) = (self.s.colour, self.fascia_light, self.coarse);
        let mut strip = |r: f64, offset: f64, w: f64, h: f64, col: u32, lit: u32| self.bar(a, b, r, y + offset, w, h, col, lit, end_y + offset);
        // Asphalt and traffic markings in loaded road tiles sit just above
        // this continuous slab. Keep the fascias visible outside the lanes.
        if coarse {
            // The lit parapet alone is sub-pixel beyond about 2 km. Include
            // reflected light on the girder to retain a continuous silhouette.
            strip(q, -0.86, width, 2.65, colour, 0x625249);
            for sign in SIDES {
                strip(q + sign * width / 2., -0.21, 0.56, 1.62, PALE, fascia);
            }
            return;
        }
        strip(q, -0.48, width, 0.82, 0x56585a, 0);
        strip(q, -1.48, width - 0.85, 1.42, colour, 0);
        for sign in SIDES {
            let r = q + sign * (width / 2. - 0.18);
            strip(r, 0.25, 0.37, 0.71, PALE, 0);
            strip(r, -0.69, 0.65, 1.16, colour, fascia);
            strip(r - sign * 0.49, -2.1, 0.64, 0.29, SHADOW, 0);
        }
    }
    // Avoid a pier in either of the two Gyeongwon Line clearance envelopes.
    fn pier(&mut self, d: f64) {
        let w = self.s.width;
        let (foot, head) = (3.6 - self.level(d), -2.12);
        let cheongdam = self.is("청담대교");
        if self.coarse {
            self.post(d, 0., foot, head, w * 0.69, 4.1, CONCRETE);
            if cheongdam {
                self.post(d, 0., 0., 6.67, 3.5, 2.7, PALE);
            }
            return;
        }
        self.rail(d - 2.6, d + 2.6, 0., head - 0.74, w - 0.56, 1.55, CONCRETE);
        if self.is("원효대교") || self.is("광진교") {
            for side in SIDES {
                let q = side * w * 0.23;
                for sign in SIDES {
                    self.member(d, q, foot, d + sign * 9., q, head, 2.6, 3.6, CONCRETE, 0);
                }
            }
        } else if cheongdam {
            for side in SIDES {
                self.member(d, side * 2.3, foot, d, side * (w / 2. - 2.), head, 2.85, 3.5, CONCRETE, 0);
                self.post(d, side * (w / 2. - 0.7), -0.1, 6.65, 1.3, 2.3, PALE);
            }
        } else if self.is("동호대교") && d > 210. && d < 1050. {
            for q in [-10.75, 0., 10.75] {
                self.post(d, q, foot, head - 1., 3.6, 3.2, CONCRETE);
                for sign in SIDES {
                    self.member(d, q, head - 4.9, d, q + sign * 3.73, head - 1.31, 2.84, 2.9, CONCRETE, 0x775328);
                }
            }
        } else if self.is("한남대교") {
            for q in [-0.31, 0., 0.31] {
                self.column(d, q * w, foot, head - 1., 2., CONCRETE);
                self.column(d, q * w, foot, foot + 2.96, 3.1, SHADOW);
            }
        } else if self.is("한강대교 남단") || self.is("한강대교 북단") {
            for side in SIDES {
                let q = side * 12.9;
                self.rail(d - 2.2, d + 2.2, q, (head + foot) / 2., 12.2, head - foot, CONCRETE);
                self.rail(d - 2.5, d + 2.5, q, foot + 1.74, 13.2, 3.9, SHADOW);
            }
        } else {
            let columns: &[f64] = if w > 30. {
                &[-0.31, 0., 0.31]
            } else if w > 16. {
                &[-0.29, 0.29]
            } else {
                &[0.]
            };
            for q in columns {
                self.post(d, q * w, foot, head - 1., js::min(w * 0.38, 4.4), 3.3, CONCRETE);
            }
        }
    }
    fn rib(&mut self, a: f64, b: f64, q: f64, rise: f64, col: u32, base: f64) {
        let pieces = if self.coarse { 6. } else { 12. };
        let at = |i: f64| a + (b - a) * i / pieces;
        let y = |i: f64| base + 4. * rise * i * (pieces - i) / js::pow(pieces, 2.);
        let mut i = 0.;
        while i < pieces {
            self.member(at(i), q, y(i), at(i + 1.), q, y(i + 1.), 1.31, 1.48, col, self.s.light);
            if i != 0. && !self.coarse {
                self.post(at(i), q, if base < 0. { base + rise } else { base }, y(i), 0.37, 0.44, col);
            }
            i += 1.;
        }
    }
    fn truss(&mut self, offset: f64, a: f64, b: f64, mut panels: i32, base: f64, h: f64, col: u32) {
        if self.coarse {
            panels = 2 * (panels as f64 / 6.).ceil() as i32;
        }
        let light = self.s.light;
        self.bar(a, b, offset, base + h, 0.96, 1.14, col, light, base + h);
        let n = panels as f64;
        for i in 0..panels {
            let (d, next) = (a + (b - a) * i as f64 / n, a + (b - a) * (i + 1) as f64 / n);
            let odd = i % 2 != 0;
            self.member(d, offset, base + if odd { h } else { 0. }, next, offset, base + if odd { 0. } else { h }, 0.79, 0.91, col, light);
            if !odd && !self.coarse {
                self.post(d, offset, base, base + h, 0.74, 0.84, col);
            }
        }
        self.post(b, offset, base, base + h, 0.74, 0.84, col);
    }
}

/// Build each crossing once in its local frame. A single instanced draw
/// contains the roadway, piers, lamps, arch ribs, truss panels and stays.
/// The +X axis runs from station 0 at the first abutment to the other bank.
fn parts(s: &HanSpan, coarse: bool) -> Parts<'_> {
    let (name, l, w, colour, light, n) = (s.name, s.length, s.width, s.colour, s.light, s.spans);
    let step = l / n as f64;
    let zero = v3(0., 0., 0.);
    let mut m = Parts {
        s,
        coarse,
        fascia_light: if name == "동호대교" { 0x3f70ff } else { light },
        instances: vec![],
        day: vec![],
        lights: vec![],
        start: zero,
        end: zero,
        rotation: Quaternion::default(),
        scale: zero,
    };
    let tied = name == "한강대교 남단";
    let cheongdam = name == "청담대교";
    let mixed = name == "동호대교" || name == "동작대교";
    let train = mixed || name == "잠실철교" || name == "당산철교" || name == "마곡대교" || cheongdam;
    let twin = tied || name == "한강대교 북단";
    let cable = name == "올림픽대교" || name == "월드컵대교";
    let arch = name == "서강대교" || name == "양화대교 북단" || name == "구리암사대교" || name == "방화대교";
    if mixed && !coarse {
        // Dongho has an 11 m railway down the centre and 10.5 m per
        // carriageway. The railhead is about 0.6 m below the roads at Oksu.
        let road = (w - 11.) / 2.;
        m.deck(0., l, 0., 11., -1.015, -1.015);
        for side in SIDES {
            m.deck(0., l, side * (5.5 + road / 2.), road, 0., 0.);
        }
    } else if twin {
        for side in SIDES {
            m.deck(0., l, side * 12.9, w - 25.8, 0., 0.);
        }
    } else if name == "한강철교" && !coarse {
        // Separate steel bridges on either side of the newer D tracks.
        for q in [-21., -7., 7., 21.] {
            m.deck(0., l, q, 12., 0., 0.);
        }
    } else {
        let join = if name == "양화대교 북단" || name == "양화대교 남단" { 3. } else { 0. };
        m.deck(-join, l + join, 0., w, 0., 0.);
    }
    if cheongdam {
        m.deck(0., l * 0.92, 0., w, 8.7, 8.7);
    }
    if name == "반포대교" {
        // Seoul Future Heritage 292: the lower, 18 m wide Jamsu crossing
        // gained its navigation hump in 1986. Align the crown with the
        // simulated ferry channel. Rise and gradient are visual estimates.
        let (centre, radius) = (step * 9.5, step * 3.);
        let mut ends = vec![0.];
        ends.extend((0..13).map(|i| centre - radius + i as f64 * step / 2.));
        ends.push(l);
        for i in 1..ends.len() {
            let (a, b) = (ends[i - 1], ends[i]);
            let lower = |d: f64| 9.35 + 3.15 * (1. + js::cos(js::PI * js::min(1., (d - centre).abs() / radius))) - deck_level(s, d / l);
            m.deck(a - 0.13, b + 0.13, 0., 18., lower(a), lower(b));
        }
    }

    let arch_half = match name {
        "방화대교" | "구리암사대교" => 90.,
        "서강대교" => 75.,
        _ => 56.,
    };
    // Separate the northern Dongho support from Ttukseom-ro below Oksu.
    if name == "동호대교" {
        for d in DONGHO_PIERS {
            m.pier(d);
        }
    } else {
        let shifts = PIER_SHIFT.iter().find(|v| v.0 == name).map_or(&[][..], |v| v.1);
        for i in 0..=n {
            let shift = match shifts.iter().find(|v| v.0 == i) {
                Some((_, None)) => continue,
                Some((_, Some(shift))) => *shift,
                None => 0.,
            };
            let d = i as f64 * step + shift;
            if name == "한남대교" && i > 0 && d < 127. {
                continue;
            }
            if cable && (d - l / 2.).abs() < 162. || arch && (d - l / 2.).abs() < arch_half + 22. {
                continue;
            }
            let k = i as f64 - n as f64 / 2.;
            if name == "동작대교" && k.abs() < 3. && k % 2. == 0. {
                continue;
            }
            m.pier(d);
        }
    }
    if arch {
        for side in SIDES {
            m.pier(l / 2. + side * arch_half);
        }
    }

    if tied {
        for i in 0..n {
            let i = i as f64;
            for side in SIDES {
                let offsets = if coarse { vec![side * 7.1] } else { vec![-7.1, 7.1] };
                for offset in offsets {
                    m.rib(i * step, (i + 1.) * step, side * 12.9 + offset, 11.8, colour, 0.35);
                }
                if coarse {
                    continue;
                }
                // Cross-bracing between the ribs is visible from the neighbouring
                // Line 1 railway. Leave the portal near the carriageways clear.
                let q = side * 12.9;
                let height = |j: f64| 0.35 + 11.8 * j * (12. - j) / 36.;
                for j in 3..=9 {
                    let k = if j % 2 != 0 { 7.1 } else { -7.1 };
                    let j = j as f64;
                    let (d, y) = ((i + j / 12.) * step, height(j));
                    m.member(d, q - 7.1, y, d, q + 7.1, y, 0.52, 0.68, colour, 0);
                    if j < 9. {
                        m.member(d, q + k, y, d + step / 12., q + -k, height(j + 1.), 0.37, 0.41, colour, 0);
                    }
                }
            }
        }
    }
    if name == "동작대교" {
        for side in SIDES {
            for i in [-3., -1., 1.] {
                m.rib(l / 2. + i * step, l / 2. + (i + 2.) * step, side * 5.4, 10.65, colour, 0.35);
            }
        }
    }
    if name == "성산대교" {
        for side in SIDES {
            for i in 0..n {
                let i = i as f64;
                // A shallow reverse arch below the deck is the distinctive profile.
                let q = side * (w / 2. - 1.);
                m.rib(i * step, (i + 1.) * step, q, 5.4, colour, -7.6);
                if !coarse {
                    m.post(i * step, q, -7.6, -2., 1.28, 1.46, colour);
                }
            }
        }
    }
    if arch {
        let half = arch_half;
        for side in SIDES {
            let q = side * (w / 2. - 1.1);
            if name == "서강대교" {
                // Inward-leaning red ribs, with no floodlighting near Bamseom.
                let t = |j: f64| j * (10. - j) / 25.;
                let offset = |j: f64| q + (side * 2. - q) * t(j);
                for j in 0..10 {
                    let j = j as f64;
                    let d = l / 2. - half + j * half * 0.2;
                    m.member(d, offset(j), t(j) * 29., d + half * 0.2, offset(j + 1.), t(j + 1.) * 29., 2.6, 3.6, 0xbc432a, 0);
                    if j != 0. && !coarse {
                        m.member(d, q, 0.16, d, offset(j), t(j) * 29., 0.32, 0.4, STEEL, 0);
                    }
                }
            } else {
                let rise = match name {
                    "방화대교" => 39.,
                    "양화대교 북단" => 21.,
                    _ => 26.,
                };
                m.rib(l / 2. - half, l / 2. + half, q, rise, if name == "양화대교 북단" { 0xd4d6ce } else { colour }, 0.35);
            }
        }
    }

    if name == "성수대교" || name == "마곡대교" {
        for side in SIDES {
            m.truss(side * (w / 2. - 1.5), step, l - step, (n - 2) * 6, -2., -5.8, colour);
        }
    }
    if name == "동호대교" {
        dongho_truss(&mut |a, x, y, b, u, v, w, h, col| m.member(a, x, y - 0.66, b, u, v - 0.66, w, h, col, light), coarse);
    }
    if name == "한강철교" {
        for side in SIDES {
            m.truss(side * 26., 0., l, n * 6, 0.35, 8.7, 0x556f64);
            if !coarse {
                m.truss(side * 12., 0., l, n * 6, 0.35, 9.8, 0x646e74);
            }
        }
    }
    if train && !coarse {
        let base = if mixed { -1.015 } else { 0. };
        for side in SIDES {
            let q = side * 2.16;
            m.rail(0., l, q, base + 0.05, 3.95, 0.39, 0x7a7168);
            for r in [-0.75, 0.75] {
                m.rail(0., l, q + r, base + 0.32, 0.15, 0.19, 0x373c41);
            }
        }
        let bays = (l / 47.).ceil();
        for i in 0..=bays as i32 {
            let d = i as f64 * l / bays;
            for side in SIDES {
                m.post(d, side * 4.59, base, 6.36, 0.21, 0.26, STEEL);
            }
            m.member(d, -4.7, 6.36, d, 4.7, 6.36, 0.26, 0.27, STEEL, 0);
        }
        for side in SIDES {
            m.rail(0., l, side * 2.16, 5.61, 0.087, 0.087, 0x343739);
        }
    }

    if cable {
        let olympic = name == "올림픽대교";
        let h = if olympic { 88. } else { 100. };
        let top = h + 5.7 - m.level(l / 2.);
        let lean = if olympic { 0. } else { -h * 0.2126 };
        let centre = l / 2.;
        // Four legs and twelve stays on each side of the Olympic cauldron.
        for side in SIDES {
            m.pier(centre + side * 145.);
            let foot = 5.7 - m.level(centre);
            if olympic {
                for face in SIDES {
                    m.member(centre + side * 15., face * 15., foot, centre + side * 3., face * 3., top, 3.24, 3.6, PALE, light);
                }
            } else {
                m.member(centre, side * 2., foot, centre + lean, side * 0.7, top, 3.2, 4.5, PALE, light);
            }
            for i in 1..=12 {
                let i = i as f64;
                let f = 0.63 + i * 0.025;
                m.member(centre + side * (18. + i * 10.5), 0., 0.2, centre + lean * f, 0., top * f, 0.56, 0.58, PALE, light);
            }
        }
        if olympic {
            m.bar(centre - 6., centre + 6., 0., top + 1., 12., 4., STEEL, 0xcac6ba, top + 1.);
            for i in -2..=2 {
                let i = i as f64;
                m.member(centre + 2. * i, 0., top, centre + 3. * i, 0., top + 14. - i.abs() * 3., 2.5, 3., 0xb0986b, 0xffba61);
            }
        }
    }

    if (!train || cheongdam) && !coarse {
        let (y, limit) = if cheongdam { (8.7, 0.92) } else { (0., 1.) };
        let count = (l * limit / 45.).floor();
        for i in 0..count as i32 {
            let d = l * limit * (i as f64 + 0.5) / count;
            if name == "한남대교" && d < 350. || name == "서강대교" && (d - l / 2.).abs() < 81. {
                continue;
            }
            for side in SIDES {
                let q = side * (w / 2. - 0.49);
                m.post(d, q, y, y + 8.6, 0.26, 0.29, STEEL);
                m.member(d, q, y + 8.5, d, q - side * 2.7, y + 8.5, 0.44, 0.49, PALE, 0xffd695);
            }
        }
    }
    m
}

/// The main route uses its detailed track and supports here. Share this
/// lookup with distant track ribbons so only one model occupies a span.
pub fn han_bridge_models(c: &Course, water: &[Span]) -> Vec<(&'static HanSpan, Span)> {
    let mut active = vec![];
    for s in HAN_SPANS.iter() {
        if if s.rail == Some("K1") { c.track.han.is_none() } else { s.rail != Some(&*c.line.code) } {
            continue;
        }
        let found = water.iter().find(|q| {
            let p = c.frame(q.mid);
            js::hypot(&[p.x - s.x, p.z - s.z]) < if s.name == "방화대교" { 2100. } else { 570. }
        });
        if let Some(found) = found {
            active.push((s, *found));
        }
    }
    active
}

const SILHOUETTE: Mat = mat("far-han-bridges");
/// The unit box with the brightness of its faces in the vertex colours, as
/// the material takes no light.
static SHAPE: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    let mut g = BoxGeometry(&[]).bound();
    for v in &mut g.vertices {
        let [_, y, z] = v.normal;
        let f = if y > 0. {
            1.
        } else if y < 0. {
            0.42
        } else if z > 0. {
            0.86
        } else {
            0.71
        };
        v.color = [f; 3];
    }
    g.has.color = true;
    Arc::new(g)
});

/// One crossing as instances of the unit box.
pub struct Silhouette {
    instances: Vec<Instance>,
    /// Colours by day, and those of the lamps and floodlights or 0.
    day: Vec<u32>,
    lights: Vec<u32>,
}
impl Silhouette {
    pub fn new(span: &HanSpan, coarse: bool) -> Self {
        let Parts { instances, day, lights, .. } = parts(span, coarse);
        Self { instances, day, lights }
    }
    pub fn illuminate(&mut self, mode: LightMode) {
        let night = match mode {
            LightMode::Day => None,
            LightMode::Dusk => Some((0.42, 0.49)),
            LightMode::Night => Some((0.078, 1.4)),
        };
        for ((i, &day), &light) in self.instances.iter_mut().zip(&self.day).zip(&self.lights) {
            let mut color = Color::of(day);
            if let Some((ambient, glow)) = night {
                color.multiply_scalar(ambient);
                if light != 0 {
                    color.add(*Color::of(light).multiply_scalar(glow));
                }
            }
            i.color = color.to_array().map(|v| v as f32);
        }
    }
    /// The draw stands at the first abutment, turned along the bridge, and
    /// also shows in the mirror of the river.
    pub fn model(&self, span: &HanSpan) -> Model {
        let mut model = Model::default();
        // Through a quaternion, as three.js does: it differs in the last bit.
        let turn = *Quaternion::default().set_from_euler(Euler::new(0., -js::atan2(span.dz, span.dx), 0.));
        let local = *Matrix4::new().compose(v3(span.a[0], 0., span.a[1]), turn, v3(1., 1., 1.));
        let node = model.node(0, local);
        let mut draw = Draw::instanced(&SHAPE, SILHOUETTE, self.instances.clone());
        draw.node = node;
        draw.layers |= MIRROR_LAYER;
        model.push(draw);
        model
    }
}

struct Deck {
    id: ModelId,
    shape: Silhouette,
    coarse: bool,
    visible: bool,
    mode: LightMode,
}
/// The silhouettes of every crossing the player is not driving over.
pub struct FarBridges {
    /// Parallel to `HAN_SPANS`, like `active`.
    decks: Vec<Option<Deck>>,
    active: Vec<Option<Span>>,
}
impl FarBridges {
    pub fn new(kit: &Surfaces, c: &Course) -> Self {
        // The program is the skyline fog of seoul-landmarks.ts.
        // The colours belong to the material itself: the copy for a draw with
        // `vertex_colors` would lose the program.
        let material = Material { vertex_colors: true, ..Material::basic() }.with_program(Program("far-han-bridges"), vec![]);
        kit.set("far-han-bridges", material);
        kit.edit(SILHOUETTE, false, |m| {
            m.side = Side::Front;
            m.force_single_pass = false;
        });
        let near = han_bridge_models(c, &spans(c));
        let active = HAN_SPANS.iter().map(|s| near.iter().find(|v| std::ptr::eq(v.0, s)).map(|v| v.1)).collect();
        Self { decks: HAN_SPANS.iter().map(|_| None).collect(), active }
    }
    pub fn update(&mut self, sink: &mut dyn SceneSink, x: f64, z: f64, mode: LightMode, visible: bool, d: Option<f64>) {
        let squared = |v: f64| v * v;
        for ((s, deck), detail) in HAN_SPANS.iter().zip(&mut self.decks).zip(&self.active) {
            // The same limits as Rivers.update, including the discontinuous
            // sections on K2. The player can see one bridge from the other.
            let near = detail.is_some_and(|q| d.is_none_or(|d| q.a < d + 2160. && q.b > d - 2160.));
            let dist = squared(x - s.x) + squared(z - s.z);
            if !visible || near || dist > squared(12000. + s.length / 2.) {
                if let Some(m) = deck
                    && m.visible
                {
                    m.visible = false;
                    sink.set_draw_visible(m.id, 0, false);
                }
                continue;
            }
            // The 240 m margin avoids switching back and forth on bends.
            let coarse = dist > squared(if deck.as_ref().is_some_and(|m| m.coarse) { 1840. } else { 2080. });
            match deck {
                Some(m) if m.coarse == coarse => {
                    if !m.visible {
                        m.visible = true;
                        sink.set_draw_visible(m.id, 0, true);
                    }
                    if m.mode != mode {
                        m.mode = mode;
                        m.shape.illuminate(mode);
                        sink.write_instances(m.id, 0, 0, &m.shape.instances);
                    }
                }
                _ => {
                    if let Some(m) = deck {
                        sink.remove(m.id);
                    }
                    let mut shape = Silhouette::new(s, coarse);
                    shape.illuminate(mode);
                    *deck = Some(Deck { id: sink.insert(shape.model(s)), shape, coarse, visible: true, mode });
                }
            }
        }
    }
    pub fn dispose(&mut self, sink: &mut dyn SceneSink) {
        for deck in self.decks.iter_mut().filter_map(Option::take) {
            sink.remove(deck.id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check, course, model};
    use std::collections::HashMap;

    const MODES: [LightMode; 3] = [LightMode::Day, LightMode::Dusk, LightMode::Night];
    /// What a renderer would show.
    #[derive(Default)]
    struct Stage {
        models: HashMap<ModelId, Model>,
        next: u64,
    }
    impl SceneSink for Stage {
        fn insert(&mut self, model: Model) -> ModelId {
            self.next += 1;
            self.models.insert(ModelId(self.next), model);
            ModelId(self.next)
        }
        fn remove(&mut self, id: ModelId) {
            self.models.remove(&id).expect("only live models are removed");
        }
        fn set_transform(&mut self, _: ModelId, _: usize, _: &Matrix4) {
            unreachable!()
        }
        fn set_node_visible(&mut self, _: ModelId, _: usize, _: bool) {
            unreachable!()
        }
        fn set_draw_visible(&mut self, id: ModelId, draw: usize, visible: bool) {
            self.models.get_mut(&id).unwrap().draws[draw].visible = visible;
        }
        fn write_instances(&mut self, id: ModelId, draw: usize, first: usize, instances: &[Instance]) {
            self.models.get_mut(&id).unwrap().draws[draw].instances[first..first + instances.len()].copy_from_slice(instances);
        }
        fn set_instance_count(&mut self, _: ModelId, _: usize, _: usize) {
            unreachable!()
        }
        fn write_morph_weights(&mut self, _: ModelId, _: usize, _: &[f32]) {
            unreachable!()
        }
        fn write_texture(&mut self, _: u64, _: [u32; 4], _: &[u8]) {
            unreachable!()
        }
    }

    #[test]
    fn same_as_web() {
        let kit = Surfaces::open();
        check("scene/far-bridges", |case, input| {
            if case == "material" {
                FarBridges::new(&kit, &course(input));
                return (&*kit.material(SILHOUETTE)).into();
            }
            if case == "models" {
                FarBridges::new(&kit, &course(&crate::oracle::web("scene/bridges")["K7+"]["input"]));
                let one = |v: &Value| {
                    let q = v.nums();
                    let span = &HAN_SPANS[q[0] as usize];
                    let mut shape = Silhouette::new(span, q[1] != 0.);
                    shape.illuminate(MODES[q[2] as usize]);
                    model(&shape.model(span), &kit)
                };
                return input.list().iter().map(one).collect::<Vec<_>>().into();
            }
            let mut stage = Stage::default();
            let mut far = FarBridges::new(&kit, &course(input));
            let step = |v: &Value| {
                let q = v.nums();
                far.update(&mut stage, q[1], q[2], MODES[q[3] as usize], q[4] != 0., (q[5] != 0.).then_some(q[0]));
                let shown = |s: &HanSpan| {
                    let here = |m: &&Model| m.nodes[1].local.elements[12] == s.a[0] && m.nodes[1].local.elements[14] == s.a[1];
                    let draw = &stage.models.values().find(here)?.draws[0];
                    draw.visible.then(|| [draw.instances.len() as f64, draw.instances[0].color[0] as f64])
                };
                HAN_SPANS.iter().map(shown).collect::<Vec<_>>()
            };
            let steps: Vec<_> = input["steps"].list().iter().map(step).collect();
            far.dispose(&mut stage);
            assert!(stage.models.is_empty());
            steps.into()
        });
    }
}
