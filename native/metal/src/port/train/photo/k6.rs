//! src/train/photo/K6.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::util::*;
// Seoul Metro 6000 series. The body proportions and lamp positions are
// estimates from 6025 and 6021, not a survey of the simulated 617 set.
// https://www.songjs.com/photo_04/717023
// https://commons.wikimedia.org/wiki/File:운행종료_후_기지로_입고되는_서울도시철도_6호선_6000호대_621편성.JPG
// Service number / destination, and painted passenger doors:
// https://2427junction.com/koreareportsi.html (9401koreasinnae.jpg)
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::printing::PLACARD;
use crate::train::shell::CarSpace;

const MASK: f64 = rgb(0x141922);
const SEAL: f64 = rgb(0x0d1116);
const ORANGE: f64 = rgb(0xe18b48);
const IVORY: f64 = rgb(0xf8f5ea);

const BELT: [V; 3] = [[-0.163, -0.021, ORANGE], [-0.021, 0.021, IVORY], [0.021, 0.163, ORANGE]];

// Continue through the two sliding leaves using their inherited slide vector.
// The shallow pressed ribs above and below the windows stop at each jamb.
pub fn stripe(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, _cab: bool) {
    let s = js::sign(x);
    let b = f.floor;
    let S = side_at(x + s * 0.003);
    for [lo, hi, col] in BELT {
        m.sheet(PAINT, col, &S, z0, b + 0.447 + lo, z1, b + 0.447 + hi, None);
    }
    if m.distant || js::abs(x) < f.width / 2. - 0.001 || z1 - z0 < 1.95 {
        return;
    }
    let rib = side_at(x + s * 0.011);
    for h in [-0.125, 0.045, 0.215, 1.985, 2.202] {
        let y = b + h;
        m.quad(TRIM, rgb(0x757b7f), S(z0, y - 0.013), S(z1, y - 0.013), rib(z1, y - 0.006), rib(z0, y - 0.006), None, None, None);
        m.sheet(ALLOY, rgb(0xd4dbdd), &rib, z0, y - 0.006, z1, y + 0.006, None);
        m.quad(CHROME, rgb(0xe2e5e2), rib(z0, y + 0.006), rib(z1, y + 0.006), S(z1, y + 0.013), S(z0, y + 0.013), None, None, None);
    }
}

// type Bound=number|((x:number)=>number)

fn at(a: &dyn Fn(f64) -> f64, x: f64) -> f64 {
    a(x)
}

// Front elevations use the observer's left and right. The leading cab looks
// down -Z; the rear end is rotated once by buildCoach.
pub fn face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
    let h = g.half;
    let b = f.floor;
    let base = b - 0.225;
    let z = -f.length / 2.;
    let steps = if m.detailed { 48. } else { 32. };
    let cap = |x: f64| g.eave + (f.height - g.eave) * js::pow(js::max(0., 1. - js::pow(x / h, 2.)), 0.29);
    let S = |depth: f64| {
        move |x: f64, y: f64| {
            let q = js::abs(x) / h;
            let t = clamp((q - 0.806) / 0.194, 0., 1.);
            let turn = 0.066 * q * q + 0.228 * (1. - js::sqrt(1. - t * t));
            [-x, y, z + 0.111 + turn + 0.062 * js::pow(clamp((y - b) / 2.6, 0., 1.), 2.) - depth]
        }
    };
    let panel = |style: Finish, col: f64, left: f64, right: f64, lo: &dyn Fn(f64) -> f64, hi: &dyn Fn(f64) -> f64, d: f64, n: f64| {
        let p = S(d);
        m.patch(
            style,
            col,
            &(|u: f64, v: f64| {
                let x = mix(left, right, u);
                p(x, mix(at(&lo, x), at(&hi, x), v))
            }),
            n,
            2.,
        );
    };
    let sill = |x: f64| b + 0.792 + 0.068 * js::pow(clamp((js::abs(x) - 1.39) / 0.125, 0., 1.), 3.);
    let top = |x: f64| cap(x) - 0.127 - 0.043 * js::pow(clamp((js::abs(x) - 1.36) / 0.15, 0., 1.), 2.);
    let head = b + 2.011;
    let edge = h - 0.042;
    panel(ALLOY, f.body, -h, h, &|_: f64| base, &sill, 0., steps);
    panel(ALLOY, f.body, -edge, edge, &top, &cap, 0., steps);
    panel(PAINT, MASK, -edge, edge, &|_: f64| head, &top, 0., steps);
    panel(RUBBER, SEAL, -edge, edge, &(|x: f64| top(x) - 0.047), &top, 0.005, steps);
    panel(RUBBER, SEAL, -edge, edge, &sill, &(|x: f64| sill(x) + 0.048), 0., steps);
    panel(TRIM, rgb(0x38454a), -edge, edge, &|_: f64| head - 0.025, &|_: f64| head + 0.004, 0.004, steps);
    panel(PANE, rgb(0x142330), -edge, edge, &(|x: f64| sill(x) + 0.048), &|_: f64| head - 0.022, 0., steps);
    panel(ALLOY, rgb(0xb5bec5), -h, h, &|_: f64| base, &|_: f64| base + 0.038, 0.008, steps);
    for s in SIDES {
        panel(ALLOY, f.body, s * edge, s * h, &sill, &cap, 0., 6.);
        panel(RUBBER, SEAL, s * (edge - 0.023), s * edge, &sill, &top, 0.007, 3.);
        m.patch(
            ALLOY,
            f.body,
            &(|u: f64, v: f64| {
                let y = mix(base, g.eave, v);
                [s * h, y, mix(S(0.)(h, y)[2], g.front, u)]
            }),
            1.,
            4.,
        );
        stripe(m, f, s * h, S(0.)(h, b + 0.447)[2], g.front, false);
    }
    m.patch(
        ALLOY,
        f.body,
        &(|u: f64, v: f64| {
            let x = h * js::sin((u - 0.5) * js::PI);
            let y = cap(x);
            [-x, y, mix(S(0.)(x, y)[2], g.front, v)]
        }),
        steps,
        1.,
    );
    m.patch(
        TRIM,
        rgb(0x535963),
        &(|u: f64, v: f64| {
            let x = mix(-h, h, u);
            [-x, base, mix(S(0.)(x, base)[2], g.front, v)]
        }),
        steps,
        1.,
    );
    // Left stripe ends at the lamp. The right stripe fans around the drawbar
    // cut-out and meets the straight section with a horizontal tangent.
    let waist = |x: f64, off: f64| b + 0.307 + off + 0.14 * js::pow(clamp((js::abs(x) - 1.25) / 0.31, 0., 1.), 2.);
    for [lo, hi, color] in BELT {
        for [l, r] in [[-h, -0.689], [0.55, h]] {
            panel(PAINT, color, l, r, &(|x: f64| waist(x, lo)), &(|x: f64| waist(x, hi)), 0.009, 18.);
        }
        m.patch(
            PAINT,
            color,
            &(|u: f64, v: f64| {
                let t = 1. - u;
                let off = mix(lo, hi, v);
                S(0.009)(0.55 - (0.773 + off * 1.99) * t, base + 0.038 + (0.494 + off) * (1. - t * t))
            }),
            22.,
            1.,
        );
    }
    // Two vertical gaskets border the inset emergency door on the right.
    let door_l = 0.635;
    let door_r = 1.258;
    for x in [door_l, door_r] {
        panel(RUBBER, SEAL, x - 0.028, x + 0.028, &sill, &top, 0.012, 2.);
        panel(TRIM, rgb(0x444c51), x - 0.018, x - 0.011, &sill, &top, 0.014, 1.);
        panel(TRIM, rgb(0x4b5055), x - 0.005, x + 0.005, &|_: f64| base + 0.103, &sill, 0.014, 1.);
    }
    panel(TRIM, rgb(0x494e53), door_l, door_r, &|_: f64| base + 0.099, &|_: f64| base + 0.111, 0.014, 9.);
    panel(ALLOY, rgb(0xd5dbde), door_l, door_r, &|_: f64| base + 0.091, &|_: f64| base + 0.099, 0.015, 9.);
    panel(TRIM, rgb(0x484e54), -1.284, -1.276, &|_: f64| base, &sill, 0.004, 1.);
    let sign = |rect: Rect, x: f64, y: f64, width: f64, height: f64| {
        let [u, v, w, k] = rect;
        let p = S(0.016);
        let n = 8.;
        panel(
            RUBBER,
            SEAL,
            x - width / 2. - 0.019,
            x + width / 2. + 0.019,
            &|_: f64| y - height / 2. - 0.014,
            &|_: f64| y + height / 2. + 0.014,
            0.011,
            n,
        );
        for j in js::range(0., n) {
            let a = x - width / 2. + j * width / n;
            let r = a + width / n;
            m.card(INK, [u + w * j / n, v, w / n, k], p(a, y + height / 2.), p(r, y + height / 2.), p(r, y - height / 2.), p(a, y - height / 2.));
        }
    };
    sign(PLACARD.destination, 0.037, head + 0.19, 0.874, 0.237);
    sign(PLACARD.service, -0.802, head + 0.18, 0.412, 0.186);
    m.sticker(DARK_GLYPH, PLACARD.operator, &S(0.017), 0.012, b + 0.623, 0.706, 0.215);
    // The blade is parked above the lower gasket. Its spindle and crank are
    // outside the car; no opaque backing plate crosses the driver's eye line.
    let p = S(0.053);
    let pivot = p(-0.721, b + 0.665);
    m.wiper(pivot, [p(-0.636, b + 1.019), p(0.318, b + 1.021)], || {
        m.rod(TRIM, rgb(0x232627), S(0.004)(-0.721, b + 0.665), pivot, 0.036, 12., 0.036, true);
        m.rod(CHROME, rgb(0xb9bbbc), pivot, S(0.061)(-0.721, b + 0.665), 0.013, 8., 0.013, true);
        m.tube(TRIM, rgb(0x15191b), &[pivot, p(-0.542, b + 0.795), p(-0.207, b + 1.014), p(-0.097, b + 1.033)], 0.014, 7., false);
        m.tube(RUBBER, rgb(0x101316), &[p(-0.636, b + 1.019), p(-0.291, b + 1.035), p(0.068, b + 1.034), p(0.318, b + 1.021)], 0.013, 7., false);
        m.tube(TRIM, rgb(0x303438), &[p(-0.433, b + 1.037), p(-0.283, b + 1.057), p(0.088, b + 1.055), p(0.168, b + 1.033)], 0.008, 6., false);
    });
    for s in SIDES {
        lamp(m, &S, s, b + 0.308, rear);
    }
    number(m, &S(0.013), b - 0.036, rear);
    apron(m, f);
}

fn lamp<R: Fn(f64, f64) -> V>(m: &CoachMesh, S: &impl Fn(f64) -> R, s: f64, y: f64, rear: bool) {
    let x = s * 0.941;
    m.round(RUBBER, SEAL, &S(0.023), x, y, 0.535, 0.276, 0.042, 5.);
    m.ring_with(ALLOY, rgb(0xb8bdba), &S(0.025), x, y, 0.527, 0.269, 0.039, 0.023, &S(0.064), js::max(0.001, 0.039 - 0.023), 5.);
    m.ring_with(CHROME, rgb(0xd0d3d0), &S(0.064), x, y, 0.481, 0.223, 0.018, 0.012, &S(0.037), js::max(0.001, 0.018 - 0.012), 5.);
    m.round(TRIM, rgb(0x363e41), &S(0.036), x, y, 0.459, 0.201, 0.02, 5.);
    for k in SIDES {
        let u = x + s * k * 0.113;
        let red = k > 0.;
        let on = red == rear;
        m.round(RUBBER, rgb(0x141b23), &S(0.042), u, y, 0.204, 0.174, 0.032, 5.);
        m.rod(CHROME, rgb(0x959b99), S(0.044)(u, y), S(0.057)(u, y), 0.079, 14., 0.072, true);
        m.rod(GEL, if red { rgb(0x521824) } else { rgb(0x858a82) }, S(0.057)(u, y), S(0.059)(u, y), 0.066, 16., 0.066, true);
        m.rod(
            if on { LED } else { TRIM },
            if on {
                if red { rgb(0xfe1826) } else { rgb(0xfff8da) }
            } else if red {
                rgb(0x35101a)
            } else {
                rgb(0x555c62)
            },
            S(0.059)(u, y),
            S(0.062)(u, y),
            if red { 0.043 } else { 0.054 },
            14.,
            if red { 0.043 } else { 0.054 },
            true,
        );
        if on {
            m.sticker(PANE, [if red { 4. } else { 2. }, 0., 1., 1.], &S(0.076), u, y, 0.414, 0.328);
        }
        if m.detailed {
            m.round(ALLOY, rgb(0x93999a), &S(0.033), u, y + 0.14, 0.084, 0.018, 0.005, 2.);
            for q in SIDES {
                m.rod(TRIM, rgb(0x5a5e60), S(0.052)(x + k * 0.248, y + q * 0.101), S(0.065)(x + k * 0.248, y + q * 0.101), 0.0065, 6., 0.0065, true);
            }
        }
    }
}

// Black raised car numerals on the stainless panel under the left lamp.
// https://namu.moe/w/서울교통공사/차량번호 — 617 carries 6017 and 6117.
fn number(m: &CoachMesh, p: Surface, y: f64, rear: bool) {
    let stroke = |x: f64, points: &[UV]| {
        m.tube(RUBBER, rgb(0x141c28), &points.iter().map(|[a, v]| p(x + a, y + v)).collect::<Vec<_>>(), 0.009, 6., false);
    };
    let seven = |x: f64| {
        stroke(x, &[[-0.046, 0.052], [0.042, 0.052], [0.009, 0.009], [-0.014, -0.055]]);
    };
    stroke(
        -1.124,
        &[
            [0.035, 0.046],
            [0.012, 0.056],
            [-0.022, 0.051],
            [-0.043, 0.017],
            [-0.042, -0.026],
            [-0.029, -0.049],
            [0.007, -0.054],
            [0.034, -0.04],
            [0.041, -0.013],
            [0.027, 0.009],
            [-0.012, 0.013],
            [-0.041, -0.006],
        ],
    );
    let one = |x: f64| {
        stroke(x, &[[-0.029, 0.031], [0.003, 0.053], [0.003, -0.055]]);
    };
    if rear {
        one(-1.003);
    } else {
        m.tube(
            RUBBER,
            rgb(0x141c28),
            &js::range(0., 14.).map(|j| p(-1.003 + 0.043 * js::cos(j * js::PI / 7.), y + 0.054 * js::sin(j * js::PI / 7.))).collect::<Vec<_>>(),
            0.009,
            6.,
            true,
        );
    }
    one(-0.887);
    seven(-0.778);
}

fn apron(m: &CoachMesh, f: &TrainSpec) {
    let z = -f.length / 2.;
    let top = f.floor - 0.226;
    let y = top - 0.112;
    let steel = rgb(0xb2bcc1);
    // Bent lower return and the deep U cut for the coupler.
    let row = |s: f64, h: f64, inside: f64, setback: f64, width: f64| {
        vec![
            [s * inside, h, z + setback],
            [s * (width - 0.203), h, z + setback + 0.042],
            [s * width, h, z + setback + 0.19],
            [s * width, h, z + 0.885],
        ]
    };
    let low = 0.165;
    let edge = 0.475;
    for s in SIDES {
        let a = row(s, top, 0.63, 0.137, 1.505);
        let v = row(s, edge + 0.047, 0.549, 0.188, 1.441);
        let w = row(s, edge, 0.504, 0.194, 1.431);
        let d = row(s, low, 0.504, 0.229, 1.388);
        m.loft(ALLOY, steel, &a, &v, false);
        m.loft(ALLOY, steel, &v, &w, false);
        m.loft(ALLOY, steel, &w, &d, false);
        m.loft(TRIM, rgb(0x667078), &d, &d.iter().copied().map(|[x, h, t]| [x, h - 0.019, t + 0.012]).collect::<Vec<_>>(), false);
        m.quad(ALLOY, steel, w[0], [0., edge, z + 0.19], [0., low, z + 0.225], d[0], None, None, None);
        m.quad(TRIM, rgb(0x667078), d[0], [0., low, z + 0.225], [0., low - 0.019, z + 0.237], [s * 0.504, low - 0.019, z + 0.241], None, None, None);
        let lip = [a[0], v[0], w[0], [0., edge, z + 0.19]];
        m.loft(TRIM, rgb(0x54595b), &lip, &lip.iter().copied().map(|[x, h, t]| [x, h, t + 0.072]).collect::<Vec<_>>(), false);
        let x = s * 0.921;
        m.round(RUBBER, rgb(0x15191b), &flat_at(z + 0.136), x, top - 0.065, 0.196, 0.127, 0.026, 3.);
        m.rod(TRIM, rgb(0x383e40), [x, top - 0.067, z + 0.14], [x, top - 0.067, z + 0.113], 0.049, 8., 0.042, true);
        m.box_(TRIM, rgb(0x383d40), [s * 0.321, y - 0.137, z + 0.298], [0.452, 0.053, 0.087]);
        m.tube(
            RUBBER,
            rgb(0x141719),
            &[
                [s * 0.235, y + 0.068, z + 0.18],
                [s * 0.287, y - 0.167, z + 0.198],
                [s * 0.396, y - 0.226, z + 0.212],
                [s * 0.485, y - 0.189, z + 0.224],
                [s * 0.501, y + 0.03, z + 0.266],
            ],
            0.021,
            6.,
            false,
        );
    }
    m.box_(TRIM, rgb(0x24292c), [0., y - 0.144, z + 0.485], [1.37, 0.573, 0.226]);
    m.box_(RUBBER, rgb(0x16191b), [0., edge - 0.018, z + 0.32], [1.086, 0.062, 0.219]);
    m.box_(TRIM, rgb(0x303536), [0., y, z + 0.135], [0.417, 0.266, 0.508]);
    m.housing(TRIM, rgb(0x575751), [0., y, z - 0.103], [0.362, 0.26, 0.131], 0.024, 'z', 4.);
    let front = flat_at(z - 0.173);
    m.round(RUBBER, rgb(0x111517), &front, 0., y, 0.284, 0.197, 0.016, 5.);
    m.ring_with(ALLOY, rgb(0x84837a), &front, 0., y, 0.333, 0.231, 0.022, 0.021, &flat_at(z - 0.183), js::max(0.001, 0.022 - 0.021), 5.);
    m.rod(TRIM, rgb(0x929289), [-0.055, y, z - 0.178], [0.011, y, z - 0.278], 0.071, 10., 0.044, true);
    m.rod(RUBBER, SEAL, [0.011, y, z - 0.278], [0.015, y, z - 0.28], 0.028, 10., 0.028, true);
    m.box_(TRIM, rgb(0x676962), [0.08, y - 0.019, z - 0.187], [0.071, 0.103, 0.061]);
}
