//! src/train/photo/K3.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::printing::PLACARD;
use crate::train::shell::CarSpace;
use crate::operators::{has_mark, Operator};
use crate::train::util::*;

// Seoul Metro 316, Dawonsys second batch, 3016 / 3916.
// https://www.korea.net/NewsFocus/Korea_in_photos/view?articleId=210686 (3016)
// https://www.wikitree.co.kr/articles/731655 (3916, red lower markers)
// https://traffic.gwangtori.com/5 (343, side treatment and equipment)
// Heights and contours estimated by scaling the three views to the bodyshell.
const BLACK: f64 = rgb(0x10151a);
const GRAPHITE: f64 = rgb(0x2d3239);
const STEEL: f64 = rgb(0xa5acaf);

pub const FASCIA: Finish = Finish::new([0.165, 0.24, 0.075, 1.]);

pub const STAINLESS: Finish = Finish::new([0.26, 0.43, 0.16, 2.]);

// type Project=(depth?:number)=>Surface

// Clip a printed rectangle into narrow vertical strips to follow the glass.
// Looking at the front from the track, positive local X is on the left.
fn decal(m: &CoachMesh, mat: Finish, rect: Rect, S: Surface, x: f64, y: f64, w: f64, h: f64) {
    let [u, v, r, t] = rect;
    let n = if w > 0.6 { 12. } else { 4. };
    for i in js::range(0., n) {
        let a = x + w * (0.5 - i / n);
        let b = a - w / n;
        m.card(mat, [u + r * i / n, v, r / n, t], S(a, y + h / 2.), S(b, y + h / 2.), S(b, y - h / 2.), S(a, y - h / 2.));
    }
}

fn badge<R: Fn(f64, f64) -> V>(m: &CoachMesh, P: &impl Fn(f64) -> R) {
    if !has_mark(Operator::City) {
        return;
    }
    let y = 1.741;
    let S = P(0.039);
    let center = S(0., y);
    m.rod(CHROME, STEEL, P(0.)(0., y), P(0.031)(0., y), 0.099, 22., 0.099, true);
    m.rod(TRIM, GRAPHITE, P(0.03)(0., y), P(0.037)(0., y), 0.092, 22., 0.092, true);
    let [u, v, w, h] = PLACARD.emblem;
    let uv = |a: f64, b: f64| [u + (0.5 - a / 2.) * w, 1. - v - (0.5 - b / 2.) * h];
    let edge = |t: f64| S(0.09 * js::cos(t), y + 0.09 * js::sin(t));
    let tex = |t: f64| uv(js::cos(t), js::sin(t));
    for i in js::range(0., 22.) {
        let a = js::PI * i / 11.;
        let b = js::PI * (i + 1.) / 11.;
        m.tri_textured(GLYPH, WHITE, edge(a), edge(b), center, [tex(a), tex(b), uv(0., 0.)]);
    }
}

fn lights<R: Fn(f64, f64) -> V>(m: &CoachMesh, P: &impl Fn(f64) -> R, s: f64, rear: bool) {
    // The plated crossbar enters each lamp between two banks of LEDs.
    let strip = |mat: Finish, c: f64, d: f64, a: f64, b: f64, x0: f64, x1: f64, x2: f64, x3: f64| {
        m.patch(mat, c, &(|u: f64, v: f64| P(d)(s * mix(mix(x0, x1, u), mix(x2, x3, u), v), mix(a, b, v))), 8., 1.);
    };
    strip(RUBBER, rgb(0x06090d), 0.009, 1.415, 1.55, 1.001, 1.472, 0.813, 1.504);
    strip(RUBBER, rgb(0x06090d), 0.009, 1.55, 1.696, 0.813, 1.504, 0.94, 1.473);
    strip(STAINLESS, rgb(0xb3bdc3), 0.016, 1.429, 1.55, 1.012, 1.456, 0.833, 1.484);
    strip(STAINLESS, rgb(0xb3bdc3), 0.016, 1.55, 1.681, 0.833, 1.484, 0.953, 1.454);
    strip(FASCIA, BLACK, 0.02, 1.44, 1.55, 1.021, 1.442, 0.85, 1.473);
    strip(FASCIA, BLACK, 0.02, 1.55, 1.67, 0.85, 1.473, 0.961, 1.442);
    strip(STAINLESS, rgb(0xd4dcde), 0.025, 1.498, 1.60, 0.993, 1.401, 0.85, 1.401);
    strip(STAINLESS, rgb(0xe4e9ea), 0.017, 1.49, 1.608, 0., 1.018, 0., 0.842);
    for upper in [true, false] {
        let a = if upper { 0.966 } else { 1.104 };
        let b = 1.426;
        let y = if upper { 1.634 } else { 1.46 };
        let lit = upper != rear;
        let color = if lit { if rear { rgb(0xff1023) } else { rgb(0xfffaeb) } } else { rgb(0x687078) };
        strip(TRIM, rgb(0x48515a), 0.026, y - 0.032, y + 0.032, a - 0.023, b + 0.01, a - 0.023, b + 0.01);
        strip(
            if lit { GEL } else { ALLOY },
            if lit { if rear { rgb(0xf02931) } else { rgb(0xcfd9e0) } } else { rgb(0x636b71) },
            0.028,
            y - 0.025,
            y + 0.025,
            a,
            b,
            a,
            b,
        );
        let n = if m.distant {
            3.
        } else if upper {
            11.
        } else {
            8.
        };
        for i in js::range(0., n) {
            let left = mix(a, b, (i + 0.061) / n);
            let right = mix(a, b, (i + 0.94) / n);
            m.sheet(if lit { LED } else { CHROME }, color, &P(0.031), s * left, y - 0.019, s * right, y + 0.019, None);
        }
        if lit {
            for t in [0.25, 0.75] {
                m.sticker(PANE, [if rear { 4. } else { 2. }, 0., 1., 1.], &P(0.066), s * mix(a, b, t), y, 0.51, 0.234);
            }
        }
    }
}

fn running_gear(m: &CoachMesh, f: &TrainSpec, g: &CarSpace) {
    let front = -f.length / 2.;
    let y = f.floor - 0.324;
    let at = |x: f64, h: f64, z: f64| [x, h, front + z];
    m.box_(RUBBER, rgb(0x14171a), at(0., y - 0.073, 0.55), [2.55, 0.57, 0.17]);
    m.box_(TRIM, rgb(0x464b4e), at(0., y, 0.254), [0.55, 0.285, 0.624]);
    m.housing(TRIM, rgb(0x5a6065), at(0., y, -0.082), [0.383, 0.357, 0.213], 0.045, 'z', 4.);
    let plate = flat_at(front - 0.19);
    m.round(RUBBER, rgb(0x151b21), &plate, 0.063, y, 0.188, 0.239, 0.009, 5.);
    m.rod(ALLOY, rgb(0x777c7e), at(-0.11, y, -0.17), at(-0.038, y, -0.298), 0.083, 9., 0.046, true);
    m.rod(RUBBER, rgb(0x171b1d), at(-0.038, y, -0.297), at(-0.038, y, -0.3), 0.026, 8., 0.026, true);
    m.box_(RUBBER, rgb(0x1c2027), at(0., 0.561, -0.05), [0.442, 0.217, 0.199]);
    m.housing(TRIM, rgb(0x4b525c), at(0., 0.58, -0.151), [0.384, 0.132, 0.058], 0.017, 'z', 4.);
    for s in SIDES {
        m.fill(PAINT, rgb(0xffc322), &flat_at(front - 0.181), &[[s * 0.089, 0.49], [s * 0.138, 0.49], [s * 0.113, 0.537]]);
        let x = s * 0.922;
        m.housing(TRIM, rgb(0x272c31), at(x, 0.842, 0.212), [0.316, 0.303, 0.317], 0.053, 'z', 4.);
        for i in js::range(0., 4.) {
            m.box_(ALLOY, rgb(0x464b50), at(x, 0.702 + i * 0.075, 0.048), [0.283, 0.022, 0.066]);
        }
        m.box_(TRIM, GRAPHITE, at(s * 1.15, 0.698, 0.241), [0.111, 0.178, 0.156]);
        m.box_(ALLOY, STEEL, at(s * 1.15, 0.732, 0.157), [0.055, 0.044, 0.031]);
        // The white valances finish outside the absorber housings.
        m.sheet(PAINT, f.body, &side_at(s * g.half), g.front, 0.688, front + 1.114, f.floor - 0.225, None);
        if !m.distant {
            for dy in [-0.102, 0.102] {
                m.rod(CHROME, STEEL, at(s * 0.149, y + dy, -0.184), at(s * 0.149, y + dy, -0.197), 0.014, 6., 0.014, true);
            }
            m.tube(
                RUBBER,
                rgb(0x181d21),
                &[
                    at(s * 0.206, 0.709, 0.018),
                    at(s * 0.227, 0.579, 0.015),
                    at(s * 0.32, 0.513, 0.063),
                    at(s * 0.418, 0.542, 0.124),
                    at(s * 0.49, 0.646, 0.178),
                    at(s * 0.536, 0.882, 0.229),
                ],
                0.021,
                6.,
                false,
            );
        }
    }
}

pub fn face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
    let h = g.half;
    let base = -f.length / 2. + 0.099;
    let roof = f.height;
    let white = f.body;
    let P = |depth: f64| {
        move |x: f64, y: f64| {
            let q = js::abs(x) / h;
            let rake = 0.157 * js::pow(clamp((y - 1.49) / 2.24, 0., 1.), 1.46) + 0.037 * clamp((1.21 - y) / 0.52, 0., 1.);
            // Keep the skirt square enough to wrap the two longitudinal beams.
            let turn = js::pow(q, 12. + 26. * clamp((1.274 - y) / 0.355, 0., 1.));
            [x, y, base + mix(rake + 0.108 * q * q, g.front - base, turn) - depth]
        }
    };
    let S = P(0.);
    let n = if m.distant { 16. } else { 32. };
    // At waist height the black lacquer flares out over the lamp pockets,
    // then turns inboard leaving two pale cheeks alongside the windscreen.
    let width = |y: f64| 1.368 - 0.041 * clamp((y - 1.86) / 1.54, 0., 1.) + 0.153 * js::pow(1. - clamp((y - 1.685) / 0.174, 0., 1.), 2.);
    let under = |x: f64| 1.052 - 0.364 * js::pow(clamp((js::abs(x) - 1.055) / 0.204, 0., 1.), 1.32);
    let foot = |x: f64| 1.136 + 0.191 * js::pow(clamp((js::abs(x) - 1.17) / 0.351, 0., 1.), 1.18);
    let cap = |x: f64| g.eave + (roof - g.eave) * js::pow(js::max(0., 1. - js::pow(x / h, 2.)), 0.29);
    let lo = 2.018;
    let hi = 3.108;
    let shoulder = 3.443;
    let aperture = |y: f64| {
        1.294
            - 0.041 * (y - lo)
            - 0.14 * js::pow(clamp((lo + 0.133 - y) / 0.133, 0., 1.), 2.)
            - 0.053 * js::pow(clamp((y - hi + 0.058) / 0.058, 0., 1.), 2.)
    };
    let crown = |x: f64| 3.711 - 0.066 * js::pow(x / 1.327, 2.) - 0.131 * js::pow(clamp((js::abs(x) - 1.16) / 0.167, 0., 1.), 1.35);
    for s in SIDES {
        let patch = |mat: Finish, color: f64, x0: f64, x1: f64, below: &dyn Fn(f64) -> f64, above: &dyn Fn(f64) -> f64| {
            m.patch(
                mat,
                color,
                &(|u: f64, v: f64| {
                    let x = s * mix(x0, x1, u);
                    S(x, mix(below(x), above(x), v))
                }),
                js::max(2., js::ceil((x1 - x0) * n / 2.)),
                2.,
            );
        };
        for [a, b] in [[0., 1.055], [1.055, 1.259], [1.259, 1.45], [1.45, 1.521]] {
            patch(PAINT, white, a, b, &under, &foot);
            patch(FASCIA, BLACK, a, b, &foot, &(|_: f64| 1.685));
        }
        patch(PAINT, white, 1.521, h, &under, &(|_: f64| 1.685));
        // One compound-curved pane, with a real opening through the cab shell.
        for [a, b, steps] in [[1.685, 1.86, 6.], [1.86, lo, 2.], [lo, hi, 14.], [hi, shoulder, 3.]] {
            let clear = a == lo;
            m.patch(
                FASCIA,
                BLACK,
                &(|u: f64, v: f64| {
                    let y = mix(a, b, v);
                    S(s * mix(if clear { aperture(y) } else { 0. }, width(y), u), y)
                }),
                if clear { 3. } else { n / 2. },
                steps,
            );
            m.patch(
                PAINT,
                white,
                &(|u: f64, v: f64| {
                    let y = mix(a, b, v);
                    S(s * mix(width(y), h, u), y)
                }),
                6.,
                steps,
            );
        }
        patch(FASCIA, BLACK, 0., 1.327, &(|_: f64| shoulder), &crown);
        patch(PAINT, white, 0., 1.327, &crown, &cap);
        patch(PAINT, white, 1.327, 1.53, &(|_: f64| shoulder), &cap);
        patch(PAINT, white, 1.53, h, &(|_: f64| shoulder), &cap);
        lights(m, &P, s, rear);
    }
    m.patch(
        PANE,
        rgb(0x23343f),
        &(|u: f64, v: f64| {
            let y = mix(lo, hi, v);
            S(aperture(y) * (2. * u - 1.), y)
        }),
        n,
        14.,
    );
    m.patch(
        PAINT,
        white,
        &(|u: f64, v: f64| {
            let x = h * js::sin((u - 0.5) * js::PI);
            [x, cap(x), mix(S(x, cap(x))[2], g.front, v)]
        }),
        n,
        1.,
    );
    m.patch(
        TRIM,
        rgb(0x24292b),
        &(|u: f64, v: f64| {
            let x = mix(-h, h, u);
            [x, under(x), mix(S(x, under(x))[2], g.front, v)]
        }),
        n,
        1.,
    );
    decal(m, INK, PLACARD.destination, &P(0.014), 0., 3.389, 1.21, 0.199);
    // The tail-number cell is shallower. Crop the extra side margins so
    // 3916 has the same character proportions as 3016.
    let [u, v, w, h_number] = if rear { PLACARD.tail_number } else { PLACARD.number };
    let crop = PLACARD.number[2] * h_number / PLACARD.number[3];
    decal(m, GLYPH, [u + (w - crop) / 2., v, crop, h_number], &P(0.011), 0., 1.232, 0.394, 0.112);
    badge(m, &P);
    let p = P(0.055);
    m.rod(TRIM, rgb(0x25292e), S(0.111, 1.849), p(0.111, 1.849), 0.039, 10., 0.039, true);
    m.rod(CHROME, STEEL, p(0.111, 1.849), P(0.065)(0.111, 1.849), 0.016, 8., 0.016, true);
    m.wiper(p(0.111, 1.849), [p(-0.446, 2.193), p(-1.024, 2.463)], || {
        for dx in [0., 0.024] {
            m.rod(TRIM, rgb(0x1c2023), p(0.111 + dx, 1.849), p(-0.658 + dx, 2.312), 0.01, 7., 0.01, true);
        }
        m.tube(RUBBER, rgb(0x14161b), &[p(-0.446, 2.193), p(-0.662, 2.294), p(-0.866, 2.396), p(-1.024, 2.463)], 0.015, 7., false);
    });
    running_gear(m, f, g);
}

pub fn stripe(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, _cab: bool) {
    let side = js::sign(x);
    let S = side_at(x + side * 0.004);
    let b = f.floor;
    let door = js::abs(x) < f.width / 2. - 0.015;
    m.sheet(PAINT, f.band, &S, z0, b + 0.279, z1, b + 0.423, None);
    if door {
        return;
    }
    // The sill under the previous door and header over the next stay fixed.
    let after_door = f.doors.iter().copied().any(|z| js::abs(z + f.door_width / 2. - z0) < 0.001);
    m.sheet(PAINT, rgb(0xbcc2c7), &S, if after_door { z0 - f.door_width } else { z0 }, b - 0.158, z1, b - 0.004, None);
    if z0 == -f.length / 2. + 0.48 {
        let inner = side_at(x + side * 0.007);
        m.sticker(INK, PLACARD.operator, &inner, z1 - 0.356, b + 0.596, -side * 0.455, 0.156);
        m.box_(CHROME, rgb(0xc8cdd0), [x + side * 0.013, b + 0.16, z1 - 0.431], [0.022, 0.041, 0.671]);
        return;
    }
    // The narrow panel between the crew and passenger doors carries the
    // slanted start of the grey band. Intermediate cars have no bevel.
    let start = if z1 - z0 < 0.56 { z1 } else { z0 };
    let end = if z1 < f.doors[(f.doors.len() as f64 - 1.) as usize] { z1 + f.door_width } else { z1 };
    let bevel = if start == z1 { 0.36 } else { 0. };
    m.fill(PAINT, rgb(0xb9c0c6), &S, &[[start, b + 1.885], [end, b + 1.885], [end, f.height - 0.428], [start + bevel, f.height - 0.428]]);
}
