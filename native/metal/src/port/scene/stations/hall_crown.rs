//! `src/scene/stations/hall-crown.ts`.
use super::line56_halls::skylight;
use super::platform_form::{Vents, air_outlet};
use crate::geom::Color;
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::{Batch, P, Sweep};
use crate::scene::platform_finish::{CEILING, CEILING_PITCH, HALL_GLOW};
use serde::Deserialize;

/// Ticket halls of the Byeollae extension of Line 8 (2024) have one large
/// feature in the ceiling over the open area. Shapes from photographs, sizes
/// are estimates. See docs/seoul-concourse.md.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Crown {
    /// Citizens' Park on Incheon Line 2, a white oval strewn with small lamps (#30688).
    Dots,
    /// Incheon City Hall on Line 2, ovals one above the other (#27396, #27826).
    Steps,
    /// Byeollae, blue slats and short tubes in a broad oval.
    Louver,
    /// Dasan and Jangja Lake Park, an oval recess with a lit rim.
    Halo,
    /// Donggureung, a disc of downlights round the head of one column.
    Drop,
    /// Amsa History Park, hoops of light under an open black ceiling.
    Rings,
    /// Onam, a deep cream drum of downlights that hangs free. Its ribs are drawn
    /// with the hall in line34_halls. Not in the data of the web.
    #[serde(skip)]
    Bloom,
    /// Hanam City Hall on Line 5, a plain blue-grey round recess with panel lights.
    Well,
    /// Noksapyeong on Line 6, a glass dome in the middle of a wide cone.
    Eye,
}
/// Height of the topmost oval of `Crown::Steps`.
pub const STEPS_RISE: f64 = 0.36;
#[derive(Clone, Copy, Debug)]
pub struct Oval {
    pub d: f64,
    pub x: f64,
    /// Half length and half width.
    pub rd: f64,
    pub rx: f64,
}
/// Where the feature lies, halfway between the gates and the exits.
pub fn crown_oval(kind: Crown, gate: f64, z: f64, left: f64, right: f64) -> Oval {
    let most = if kind == Crown::Louver { 6.4 } else { 5.2 };
    let rd = js::min(most, (z - gate) / 2. - 2.6);
    let rx = js::min((right - left) / 2. - 1.1, most);
    let round = js::min(rd, rx);
    let [rd, rx] = if kind == Crown::Eye { [round, round] } else { [rd, rx] };
    Oval { d: (gate + z) / 2. + 0.4, x: (left + right) / 2., rd, rx }
}
pub fn in_oval(o: &Oval, d: f64, x: f64, m: f64) -> bool {
    js::pow((d - o.d) / (o.rd + m), 2.) + js::pow((x - o.x) / (o.rx + m), 2.) < 1.
}
const PARTS: usize = 36;
fn rim(o: &Oval, k: f64) -> Vec<[f64; 2]> {
    let at = |i| {
        let t = PI * 2. * i as f64 / PARTS as f64;
        [o.d - js::cos(t) * o.rd * k, o.x + js::sin(t) * o.rx * k]
    };
    (0..=PARTS).map(at).collect()
}
/// Panels round the oval in short lengths. They stop short of it, by less
/// than the width of the plain ring that closes the edge.
pub fn crown_ceiling(o: &Oval, a: f64, z: f64, left: f64, right: f64, emit: impl Fn(f64, f64, f64, f64)) {
    emit(a, o.d - o.rd, left, right);
    emit(o.d + o.rd, z, left, right);
    let edge = |i: usize| -js::cos(PI * i as f64 / PARTS as f64);
    for i in 0..PARTS {
        let (u, v) = (edge(i), edge(i + 1));
        let w = o.rx * js::sqrt(1. - if u * v < 0. { 0. } else { js::min(u * u, v * v) });
        emit(o.d + u * o.rd, o.d + v * o.rd, left, o.x - w);
        emit(o.d + u * o.rd, o.d + v * o.rd, o.x + w, right);
    }
}
pub fn hall_crown(b: &Batch, kind: Crown, o: &Oval, h: f64, color: u32, panel: u32, clear: impl Fn(f64) -> bool) {
    const GLOW: u32 = 0xf2f5ff;
    let at = |d: f64, x: f64, up: f64| b.coord(d, x, h + up);
    let ring = |key: Mat, [k0, h0]: [f64; 2], [k1, h1]: [f64; 2], c: u32, flip: bool| {
        let (p, q) = (rim(o, k0), rim(o, k1));
        for i in 0..PARTS {
            let mut s = [at(p[i][0], p[i][1], h0), at(p[i + 1][0], p[i + 1][1], h0), at(q[i + 1][0], q[i + 1][1], h1), at(q[i][0], q[i][1], h1)];
            if flip {
                s.reverse();
            }
            b.quad(key, s[0], s[1], s[2], s[3], c, 1.);
        }
    };
    // Seen from below, as a strip per pair of rim points.
    let disc = |key: Mat, k: f64, up: f64, c: u32, tile: f64| {
        let p = rim(o, k);
        let m = |l: f64| 2. * o.x - l;
        for i in 0..PARTS / 2 {
            let ([u, x], [v, q]) = (p[i], p[i + 1]);
            b.quad(key, at(u, m(x), up), at(u, x, up), at(v, q, up), at(v, m(q), up), c, tile);
        }
    };
    if matches!(kind, Crown::Louver | Crown::Halo | Crown::Well | Crown::Eye) {
        ring(Mat::BASE, [1., -0.003], [1.13, -0.003], panel, false);
    }
    match kind {
        Crown::Louver => {
            ring(Mat::PAINT, [1., 0.], [1., 0.42], color, true);
            disc(Mat::BASE, 1., 0.42, 0x16283f, 1.);
            let pitch = 0.42;
            for (i, d) in js::upto(o.d - o.rd + 0.24, o.d + o.rd - 0.1, pitch).enumerate() {
                let w = o.rx * js::sqrt(js::max(0., 1. - js::pow((d - o.d) / o.rd, 2.)));
                if w < 0.4 {
                    continue;
                }
                b.box_(Mat::PAINT, d, o.x, h + 0.13, 2. * w, 0.24, 0.07, color);
                // Short tubes hang between every third pair of slats, out of step.
                if i % 3 == 1 {
                    for x in js::upto(o.x - w + 0.7 + (i % 2) as f64 * 0.8, o.x + w - 0.7, 2.) {
                        b.box_(Mat::LAMP, d + pitch / 2., x, h + 0.07, 1.1, 0.05, 0.07, 0xeef4ff);
                    }
                }
            }
        }
        Crown::Dots => {
            ring(Mat::BASE, [1., -0.003], [1.13, -0.003], panel, false);
            ring(Mat::PAINT, [1., 0.], [1., 0.4], color, true);
            disc(CEILING, 1., 0.4, color, 4.8);
            // Curved rows, closer together than the panels.
            for [k, n] in [[0.86, 22.], [0.64, 16.], [0.42, 11.], [0.18, 5.]] {
                for i in js::range(0., n) {
                    let t = PI * 2. * (i + k * 3.) / n;
                    b.pole(Mat::LAMP, o.d + js::cos(t) * o.rd * k, o.x + js::sin(t) * o.rx * k, h + 0.39, 0.075, 0.02, GLOW);
                }
            }
        }
        Crown::Steps => {
            ring(Mat::BASE, [1., -0.003], [1.13, -0.003], panel, false);
            let step = STEPS_RISE / 3.;
            for (i, [k, l]) in [[1., 0.78], [0.78, 0.55], [0.55, 0.]].into_iter().enumerate() {
                let up = i as f64 * step;
                ring(Mat::PAINT, [k, up], [k, up + step], color, true);
                if l > 0. {
                    ring(CEILING, [k, up + step], [l, up + step], color, true);
                } else {
                    disc(CEILING, k, up + step, color, 4.8);
                }
                let n = [20., 13., 6.][i];
                let m = if l > 0. { (k + l) / 2. } else { k * 0.55 };
                for j in js::range(0., n) {
                    let t = PI * 2. * (j + 0.5) / n;
                    b.pole(Mat::LAMP, o.d + js::cos(t) * o.rd * m, o.x + js::sin(t) * o.rx * m, h + up + step - 0.008, 0.08, 0.02, GLOW);
                }
            }
        }
        Crown::Halo => {
            ring(Mat::LAMP, [1., 0.], [1., 0.2], GLOW, true);
            ring(CEILING, [1., 0.2], [0.9, 0.2], 0xe9e9e6, true);
            ring(Mat::LAMP, [0.9, 0.2], [0.9, 0.28], GLOW, true);
            disc(CEILING, 0.9, 0.28, color, 4.8);
            for i in js::range(0., 10.) {
                let t = PI * (i + 0.5) / 5.;
                b.pole(Mat::LAMP, o.d + js::cos(t) * o.rd * 0.62, o.x + js::sin(t) * o.rx * 0.62, h + 0.27, 0.07, 0.02, GLOW);
            }
        }
        Crown::Well => {
            ring(Mat::PAINT, [1., 0.], [1., 0.4], color, true);
            disc(CEILING, 1., 0.4, color, 4.8);
            let tray = |key: Mat, d: f64, x: f64, w: f64, up: f64, c: u32| {
                b.quad(key, at(d - w, x - w, up), at(d - w, x + w, up), at(d + w, x + w, up), at(d + w, x - w, up), c, 1.);
            };
            for i in js::range_to(-2., 2.) {
                for j in js::range_to(-2., 2.) {
                    let (d, x) = (o.d + i * 2.1, o.x + j * 2.1);
                    if in_oval(o, d, x, -0.6) {
                        tray(Mat::STEEL, d, x, 0.33, 0.385, 0xc6c9c8);
                        tray(Mat::LAMP, d, x, 0.29, 0.375, 0xe8f0ff);
                    }
                }
            }
        }
        Crown::Eye => {
            const DOME: f64 = 0.74;
            const STEPS: usize = 5;
            ring(Mat::BASE, [1., 0.], [DOME + 0.07, 0.42], color, true);
            ring(Mat::LIGHT, [DOME + 0.07, 0.42], [DOME, 0.46], 0xf1f2ee, true);
            let glass = skylight(b);
            let level = |i: usize| {
                let k = 1. - i as f64 / STEPS as f64;
                [DOME * k, 0.46 + 0.55 * (1. - k * k)]
            };
            for i in 0..STEPS {
                ring(glass, level(i), level(i + 1), 0xf4f8fb, true);
            }
            // Bars in triangles under the panes, every other hoop out of step.
            let node = |i: usize, j: f64| {
                let [k, up] = level(i);
                let t = PI * 2. * (j + (i % 2) as f64 / 2.) / 18.;
                at(o.d - js::cos(t) * o.rd * k, o.x + js::sin(t) * o.rx * k, up - 0.03)
            };
            for i in 0..STEPS {
                for j in js::range(0., 18.) {
                    let here = node(i, j);
                    let back = if i % 2 == 0 { j - 1. } else { j + 1. };
                    b.rod(Mat::PAINT, here, node(i, j + 1.), 0.022, 0xb9bcb8, 0.);
                    b.rod(Mat::PAINT, here, node(i + 1, j), 0.022, 0xb9bcb8, 0.);
                    if i + 1 < STEPS {
                        b.rod(Mat::PAINT, here, node(i + 1, back), 0.022, 0xb9bcb8, 0.);
                    }
                }
            }
        }
        Crown::Drop => {
            let low = -0.3;
            ring(Mat::PAINT, [1., low], [1., 0.], 0xdfe0e0, false);
            ring(Mat::PAINT, [0.48, low], [0.48, 0.], 0xf4f4f2, true);
            ring(Mat::PAINT, [1., low], [0.48, low], color, true);
            ring(Mat::LAMP, [0.5, low + 0.12], [0.46, low + 0.12], GLOW, true);
            for [k, n] in [[0.9, 18.], [0.72, 14.], [0.57, 10.]] {
                for i in js::range(0., n) {
                    let t = PI * 2. * (i + if k == 0.72 { 0.5 } else { 0. }) / n;
                    b.pole(Mat::LAMP, o.d + js::cos(t) * o.rd * k, o.x + js::sin(t) * o.rx * k, h + low - 0.006, 0.075, 0.02, GLOW);
                }
            }
            // Stepped head of the column.
            for [r, s] in [[0.72, -0.62], [0.84, -0.52], [0.96, -0.42], [1.1, -0.32]] {
                b.pole(Mat::PAINT, o.d, o.x, h + s, r, 0.07, 0xe6e6e4);
            }
        }
        Crown::Bloom => {
            let low = -0.72;
            ring(Mat::PAINT, [1., low], [1., 0.], 0xe9e4cf, false);
            ring(Mat::PAINT, [1., low], [0.95, low], 0xf1eee0, true);
            ring(Mat::PAINT, [0.95, low], [0.95, -0.4], 0xe9e4cf, true);
            disc(Mat::BASE, 0.95, -0.4, 0x6f6a35, 1.);
            disc(Mat::PAINT, 0.76, -0.46, 0xdfded6, 1.);
            for i in js::range(0., 12.) {
                let t = PI * 2. * (i + 0.5) / 12.;
                b.pole(Mat::LAMP, o.d + js::cos(t) * o.rd * 0.86, o.x + js::sin(t) * o.rx * 0.86, h - 0.415, 0.09, 0.02, GLOW);
            }
        }
        Crown::Rings => {
            let hoop = |d: f64, x: f64, r: f64| {
                let n = 20.;
                let p = |i: f64| at(d + js::cos(i / n * PI * 2.) * r, x + js::sin(i / n * PI * 2.) * r, -0.42);
                for i in js::range(0., n) {
                    b.rod(Mat::LAMP, p(i), p(i + 1.), 0.03, 0xf4f6ff, 0.);
                }
                for i in js::range(0., 3.) {
                    let q = p(i * n / 3.);
                    let mut up = q;
                    up.y += 0.42;
                    b.rod(Mat::RUBBER, q, up, 0.008, 0x2a2a2c, 0.);
                }
            };
            let mut i = 0;
            for d in js::upto(o.d - o.rd - 10., o.d + o.rd + 1., 3.7) {
                for u in [-0.68, 0., 0.68] {
                    let x = o.x + u * (o.rx + 0.6) + if i % 2 == 1 { 0.5 } else { -0.5 };
                    let r = [1.25, 0.85, 1.05][i % 3];
                    i += 1;
                    if clear(d) {
                        hoop(d, x, r);
                    }
                }
            }
            for x in js::through(o.x - o.rx, o.x + o.rx + 0.1, 2.1) {
                b.pipe(Mat::STEEL, o.d - o.rd - 9., o.d + o.rd + 2., x, h - 0.16, 0.05, 0x3c3d3f);
            }
        }
    }
}

/// A shallow barrel along the hall between its two rows of columns, `rise`
/// high, with a steel beam and a line of light along both sides.
pub fn barrel(b: &Batch, [a, z]: [f64; 2], [left, right]: [f64; 2], top: f64, rise: f64, color: Color) {
    const FOOT: f64 = 0.26;
    let n = 14.;
    let mid = (left + right) / 2.;
    let half = (right - left) / 2.;
    let p = |i: f64| {
        let t = PI * i / n;
        [mid - js::cos(t) * half, top + FOOT + js::pow(js::sin(t), 0.8) * (rise - FOOT)]
    };
    // Brighter towards the lamps behind the beams.
    for i in js::range(0., n) {
        let glow = HALL_GLOW.sqrt() * (2.1 + 0.9 * js::pow(js::abs(1. - (i + 0.5) / n * 2.), 2.));
        let ([x, h], [u, k]) = (p(i), p(i + 1.));
        let bright = Sweep { lum: Some(&|_, _, _| glow), ..Sweep::default() };
        b.sweep_with(CEILING, a, z, &[P(x, h), P(u, k)], color, CEILING_PITCH, 1.5, bright);
    }
    for (x, s) in [(left, 1.), (right, -1.)] {
        let mut beam = [P(x, top - 0.12), P(x + s * 0.06, top - 0.12), P(x + s * 0.06, top + FOOT)];
        let mut lamp = [P(x + s * 0.065, top + FOOT - 0.06), P(x + s * 0.065, top + FOOT)];
        if s < 0. {
            beam.reverse();
            lamp.reverse();
        }
        b.sweep(Mat::STEEL, a, z, &beam, 0x8f9193, 1., 3.2);
        b.sweep(Mat::LAMP, a, z, &lamp, 0xfff4e2, 1., 3.2);
    }
    let down = b.layout_sign(a) > 0.;
    for (d, s) in [(a, 1.), (z, -1.)] {
        for i in js::range(0., n) {
            let ([x, h], [u, k]) = (p(i), p(i + 1.));
            let mut q = [b.coord(d, x, top), b.coord(d, u, top), b.coord(d, u, k), b.coord(d, x, h)];
            if (s > 0.) == down {
                q.reverse();
            }
            b.quad(Mat::BASE, q[0], q[1], q[2], q[3], 0xd9d2c4, 1.);
        }
    }
}

/// Height of the flat tops above the ridges.
pub const COFFER_RISE: f64 = 0.38;
/// Square pyramids sunk in a pale concrete ceiling, with a vent in every other
/// flat top. The tubes hang from the ridges between them, three metres apart
/// from the gates on. Photographs 26064 and 33943 of Godeok.
pub fn coffers(b: &Batch, [a, z, gate]: [f64; 3], left: f64, right: f64, top: f64, color: Color, panels: impl Fn(f64, f64, f64, f64)) {
    const RIDGE: f64 = 0.09;
    let n = js::max(3., js::round((right - left) / 2.8));
    let wide = (right - left) / n;
    let from = gate - js::floor((gate - a - 0.2) / 3.) * 3.;
    let count = js::floor((z - 0.2 - from) / 3.);
    let to = from + count * 3.;
    panels(a, from, left, right);
    panels(to, z, left, right);
    let [flat, lit, dim] = [1.6, 1.9, 1.35].map(|k| *color.clone().multiply_scalar(k * HALL_GLOW));
    // Where the layout is mirrored the corners run the other way round.
    let down = b.layout_sign(gate) > 0.;
    let face = |mut q: [[f64; 3]; 4], c: Color| {
        if !down {
            q.reverse();
        }
        let [p, q, r, s] = q.map(|[d, x, h]| b.coord(d, x, top + h));
        b.quad(Mat::BASE, p, q, r, s, c, 1.);
    };
    for i in js::range(0., count) {
        for k in js::range(0., n) {
            let u = from + i * 3.;
            let v = u + 3.;
            let l = left + k * wide;
            let r = l + wide;
            let q = wide * 0.3;
            let ring = [[u, l, 0.], [u, r, 0.], [v, r, 0.], [v, l, 0.]];
            let foot = [[u + RIDGE, l + RIDGE, 0.], [u + RIDGE, r - RIDGE, 0.], [v - RIDGE, r - RIDGE, 0.], [v - RIDGE, l + RIDGE, 0.]];
            let head = [[u + 0.95, l + q], [u + 0.95, r - q], [v - 0.95, r - q], [v - 0.95, l + q]].map(|[d, x]| [d, x, COFFER_RISE]);
            for j in 0..4 {
                let m = (j + 1) % 4;
                face([ring[m], ring[j], foot[j], foot[m]], flat);
                face([foot[m], foot[j], head[j], head[m]], if j % 2 == 1 { dim } else { lit });
            }
            face([head[3], head[2], head[1], head[0]], flat);
            if (i + k) % 2. == 0. {
                air_outlet(b, Vents::Square, u + 1.5, (l + r) / 2., top + COFFER_RISE);
            }
        }
    }
}
