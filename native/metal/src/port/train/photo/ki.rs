//! src/train/photo/Ki.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::doorway::{coat, light};
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::printing::PLACARD;
use crate::train::shell::CarSpace;
use crate::train::util::*;

// Seohae 391017, Dawonsys batch. 391013 shows the window belt and
// lamp positions. 391012 shows the shape and width of the windscreen.
// https://cdn.redaily.co.kr/news/photo/202309/6519_10512_4215.png
// https://stat.ameba.jp/user_images/20231028/20/h916-kibiexp31/8e/0b/j/o0640048015356925389.jpg
// https://cphoto.asiae.co.kr/listimglink/1/2025082508104394300_1756077043.jpg
const LIME: f64 = rgb(0x94d52f);
const WHITE: f64 = rgb(0xf2f3f3);
const GRAPHITE: f64 = rgb(0x555864);
const NAVY: f64 = rgb(0x1b3458);
const SEAL: f64 = rgb(0x111921);

pub fn stripe(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, _cab: bool) {
    let b = f.floor;
    let s = js::sign(x);
    let outer = side_at(x + s * 0.003);
    let band = |a: f64, z: f64, y: f64, h: f64, c: f64| {
        m.sheet(PAINT, c, &outer, a, b + y, z, b + h, None);
    };
    let len = z1 - z0;
    let mid = (z0 + z1) / 2.;
    // Door leaves slide inside the outer skin. Paint the green surround
    // on the moving panel itself and leave the stainless kick plate exposed.
    if js::abs(x) < f.width / 2. - 0.01 {
        band(z0, z1, 0.429, 0.59, GRAPHITE);
        if let (Some(light), Some(door)) = (light(&f.code), f.doors.iter().copied().find(|z| js::abs(z - mid) < f.door_width / 2.)) {
            let hole = door + js::sign(mid - door) * f.door_width / 4.;
            coat(m, LIME, &side_at(x + s * 0.003), [z0, z1], [b + 0.59, b + 1.86], hole, b, &light);
        }
        return;
    }
    let cab = js::abs(z0 + f.length / 2. - 0.48) < 0.001;
    band(z0, z1, 1.886, 2.349, GRAPHITE);
    if cab {
        let end = z1 - 0.794;
        band(z0, end, -0.225, 0.213, WHITE);
        band(z0, end, 0.213, 0.836, GRAPHITE);
        band(z0, end, 1.77, 1.886, GRAPHITE);
        band(end, z1, 1.859, 1.886, GRAPHITE);
        band(end, z1, -0.225, -0.041, WHITE);
        return;
    }
    if f.doors.iter().copied().any(|d| js::abs(d - f.door_width / 2. - z1) < 0.001) {
        band(z1, z1 + f.door_width, 1.877, 2.349, GRAPHITE);
        band(z1, z1 + f.door_width, -0.22, -0.012, WHITE);
    }
    band(z0, z1, -0.225, 0.429, WHITE);
    band(z0, z1, 0.429, 0.811, GRAPHITE);
    band(z0, z1, 1.748, 1.886, GRAPHITE);
    let terminal = js::abs(mid) > f.length / 2. - 3.6;
    let window = js::max(0., js::min(len - f.door_width - 0.106, if terminal { 1.19 } else { 2.34 }));
    if window > 0.15 {
        for d in SIDES {
            let a = mid + d * (window / 2. + 0.005);
            band(js::min(a, mid + d * len / 2.), js::max(a, mid + d * len / 2.), 0.811, 1.748, GRAPHITE);
        }
        m.ring(CHROME, rgb(0xd3d9dc), &side_at(x + s * 0.005), mid, b + 1.277, window + 0.038, 0.954, 0.088, 0.019);
        if !terminal {
            m.sticker(GLYPH, PLACARD.emblem, &side_at(x + s * 0.007), mid, b + 0.622, -s * 0.472, 0.118);
            if mid < 0. {
                m.sticker(DARK_GLYPH, PLACARD.number, &side_at(x + s * 0.006), mid, b + 0.283, -s * 0.425, 0.099);
            }
        }
    } else {
        band(z0, z1, 0.811, 1.748, GRAPHITE);
    }
}

/// The white body is cut open in the middle, from here down, and comes 0.54 m
/// below the floor on both sides. 391008 and 391912, the lime batch:
/// https://cdn.goyang1.com/news/photo/202306/20204_40337_5919.jpg
const LINTEL: f64 = 0.03;
const HEM: f64 = -0.535;
const OPENING: f64 = 1.05;

/// Cheeks, the recess between them with what hangs in it, and the snow plough.
/// `P` is the surface of the nose at a depth. Placed by the two photographs.
fn chin<R: Fn(f64, f64) -> V>(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, P: &impl Fn(f64) -> R) {
    let b = f.floor;
    let nose = -f.length / 2.;
    let back = nose + 0.47;
    let dark = rgb(0x14171a);
    let n = if m.distant { 4. } else { 10. };
    for d in SIDES {
        // The lower corner by the opening is round, and so is the outer one.
        let lip = |v: f64| HEM + (LINTEL - HEM) * v;
        let inner = |v: f64| OPENING + 0.06 * js::pow(js::max(0., 1. - v * 7.), 2.) - 0.05 * js::pow(js::max(0., v * 14. - 13.), 2.);
        m.patch(PAINT, WHITE, &(|u: f64, v: f64| P(0.)(d * mix(inner(v), g.half, u), b + lip(v))), 2. * n, n);
        m.patch(
            PAINT,
            WHITE,
            &(|u: f64, v: f64| {
                let y = b + mix(HEM, LINTEL + 0.2, v);
                [d * g.half, y, mix(P(0.)(g.half, y)[2], g.front + 0.16, u)]
            }),
            2.,
            2.,
        );
        let edge = |depth: f64| {
            let down = js::range_to(0., n).map(|j| 1. - j / n).map(|v| P(depth)(d * inner(v), b + lip(v)));
            let out = js::range_to(1., n).map(|j| P(depth)(d * mix(inner(0.), g.half, j / n), b + HEM));
            down.chain(out).collect::<Vec<_>>()
        };
        m.loft(TRIM, rgb(0x5b6065), &edge(0.), &edge(-0.05), false);
        let seam = |y: f64| js::range_to(0., n).map(|j| P(0.003)(d * mix(OPENING, g.half, j / n), b + y)).collect::<Vec<_>>();
        m.loft(RUBBER, rgb(0x3f4449), &seam(-0.034), &seam(-0.045), false);
        m.sheet(TRIM, rgb(0x24282b), &side_at(d * OPENING), P(0.)(OPENING, b)[2], b + HEM, back, b + LINTEL, None);
        // Brake hoses hang from a round notch at the edge.
        let notch = |z: f64| [d * 1.09, b - 0.2, P(z)(1.09, b - 0.2)[2]];
        m.rod(RUBBER, dark, notch(-0.03), notch(0.004), 0.092, 14., 0.092, true);
        if m.distant {
            continue;
        }
        m.rod(ALLOY, rgb(0x8d9294), notch(0.004), notch(0.035), 0.05, 10., 0.044, true);
        // Ribbed anticlimber and the row of sockets below it.
        let x = d * 0.82;
        let z = nose + 0.2;
        m.box_(TRIM, rgb(0x33383c), [x, b - 0.13, z + 0.1], [0.2, 0.22, 0.2]);
        for j in js::range(0., 3.) {
            m.housing(ALLOY, rgb(0xc3c8cb), [x, b - 0.066 - 0.062 * j, z - 0.01], [0.152, 0.052, 0.05], 0.012, 'z', 3.);
        }
        m.box_(TRIM, rgb(0x1e2225), [d * 0.86, b - 0.336, z + 0.05], [0.4, 0.104, 0.1]);
        for j in js::range(0., 4.) {
            m.box_(ENAMEL, if j == 1. { rgb(0x66705a) } else { rgb(0x30353a) }, [d * (0.72 + 0.092 * j), b - 0.336, z - 0.004], [0.068, 0.066, 0.012]);
        }
    }
    // Roof and rear wall of the recess.
    m.patch(TRIM, dark, &(|u: f64, v: f64| {
        let x = (2. * u - 1.) * OPENING;
        [x, b + LINTEL, mix(P(0.)(x, b + LINTEL)[2], back, v)]
    }), n, 1.);
    m.sheet(RUBBER, dark, &flat_at(back), -OPENING, b + HEM, OPENING, b + LINTEL, None);
    m.box_(TRIM, rgb(0x23272a), [0., b - 0.43, nose + 0.4], [2.02, 0.09, 0.12]);
    // A cast coupler with an open mouth, as on 391008. 391912 wears a cover.
    let y = b - 0.14;
    let near = nose - 0.05;
    m.rod(TRIM, rgb(0x4b4f51), [0., y, back], [0., y, near + 0.2], 0.1, 12., 0.1, true);
    m.housing(ALLOY, rgb(0x8c8a84), [0., y, near + 0.14], [0.36, 0.33, 0.28], 0.03, 'z', 4.);
    m.ring_with(ALLOY, rgb(0xa3a19a), &flat_at(near - 0.004), 0., y, 0.35, 0.32, 0.03, 0.05, &flat_at(near - 0.004), 0.02, 4.);
    m.round(RUBBER, dark, &flat_at(near - 0.003), 0., y, 0.255, 0.225, 0.02, 4.);
    m.rod(ALLOY, rgb(0xb3ae9f), [0.04, y + 0.03, near], [-0.02, y, near - 0.09], 0.055, 10., 0.03, true);
    m.box_(TRIM, rgb(0x5d5e5b), [0., y - 0.2, near + 0.16], [0.3, 0.07, 0.2]);
    // Plough: a flat plate between the cheeks.
    let plate = nose + 0.13;
    m.box_(ALLOY, rgb(0xaab3bc), [0., 0.505, plate], [2.05, 0.34, 0.022]);
    m.box_(TRIM, rgb(0x565c61), [0., 0.672, plate + 0.02], [2.05, 0.02, 0.06]);
    if m.distant {
        return;
    }
    for d in SIDES {
        m.box_(TRIM, rgb(0x3a3f43), [d * 0.7, 0.62, plate + 0.17], [0.08, 0.2, 0.32]);
    }
    // One hose hangs in a wide loop, the other lies over the plough. The
    // points are read from 391912: across and down from the lintel, and forward.
    let hose = |c: f64, r: f64, points: &[V]| {
        let path = points.iter().map(|[x, y, z]| [*x, b + LINTEL - y, plate - z]).collect::<Vec<_>>();
        m.tube(RUBBER, c, &path, r, 6., false);
    };
    hose(
        rgb(0x1d2022),
        0.021,
        &[
            [0.54, 0.2, -0.08], [0.52, 0.33, 0.02], [0.4, 0.55, 0.06], [0.35, 0.69, 0.07], [0.41, 0.8, 0.07], [0.52, 0.84, 0.07],
            [0.8, 0.8, 0.07], [1.05, 0.8, 0.07], [1.21, 0.7, 0.06], [1.24, 0.53, 0.05], [1.2, 0.34, 0.03], [1.1, 0.24, 0.],
        ],
    );
    hose(
        rgb(0x1d2022),
        0.026,
        &[[-0.56, 0.22, -0.08], [-0.52, 0.34, 0.02], [-0.43, 0.47, 0.06], [-0.3, 0.57, 0.07], [-0.13, 0.63, 0.07], [0.08, 0.64, 0.06], [0.27, 0.64, 0.05]],
    );
    for x in [0.54, -0.56] {
        m.rod(TRIM, rgb(0x565b5d), [x, b - 0.1, plate + 0.3], [x, b - 0.14, plate + 0.06], 0.036, 10., 0.036, true);
        m.rod(ALLOY, rgb(0xc4c6c2), [x, b - 0.14, plate + 0.07], [x, b - 0.14, plate + 0.04], 0.052, 12., 0.046, true);
    }
    m.housing(ALLOY, rgb(0xb6b5ab), [0.09, b + LINTEL - 0.56, plate - 0.06], [0.11, 0.16, 0.05], 0.012, 'z', 3.);
}

pub fn face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
    let b = f.floor;
    let h = g.half;
    let top = g.eave;
    let foot = b + 0.247;
    let ledge = b + 0.642;
    let sill = b + 0.872;
    let head = b + 1.891;
    let paint_at = |depth: f64| {
        move |x: f64, y: f64| {
            let t = js::abs(x / h);
            let k = clamp((y - b) / (top - b), 0., 1.);
            let z = -f.length / 2. + 0.128 + 0.117 * k * k;
            [x, y, mix(z, g.front, 0.302 * t * t + 0.227 * js::pow(t, 6.) + 0.471 * js::pow(t, 19.)) - depth]
        }
    };
    let S = paint_at(0.);
    let cap = |x: f64| top + (f.height - top) * js::pow(js::max(0., 1. - js::pow(x / h, 2.)), 0.29);
    let arc = |y: f64| clamp((y - ledge) / (top - ledge), 0., 1.);
    let frame = |y: f64| 1.083 + 0.383 * (1. - js::pow(1. - arc(y), 2.2)) - 0.178 * js::pow(js::max(0., 1. - arc(y) * 8.), 2.);
    let width = |y: f64| {
        let t = clamp((y - sill) / (head - sill), 0., 1.);
        1.037 + 0.188 * t - 0.049 * js::pow(js::max(0., 1. - js::min(t, 1. - t) * 18.), 2.)
    };
    let outer = |_: f64| h;
    let row = |mat: Finish, col: f64, y0: f64, y1: f64, edge: &dyn Fn(f64) -> f64, n: f64, depth: f64| {
        let P = paint_at(depth);
        m.patch(
            mat,
            col,
            &(|u: f64, v: f64| {
                let y = mix(y0, y1, v);
                P((1. - 2. * u) * edge(y), y)
            }),
            if m.detailed { 42. } else { 24. },
            n,
        );
    };
    row(PAINT, WHITE, b + LINTEL, foot, &outer, 3., 0.);
    let shoulder = |y: f64| 1.555 - 0.65 * js::pow((y - foot) / (ledge - foot), 2.);
    row(PAINT, GRAPHITE, foot, ledge, &shoulder, 9., 0.);
    row(PAINT, LIME, ledge, sill, &frame, 8., 0.);
    row(PANE, rgb(0x293459), sill, head, &width, 18., 0.);
    row(PAINT, SEAL, head, top - 0.103, &(|_: f64| 1.254), 4., 0.);
    row(PAINT, LIME, top - 0.103, top, &frame, 4., 0.);
    for d in SIDES {
        let strip = |a: f64, z: f64, left: &dyn Fn(f64) -> f64, right: &dyn Fn(f64) -> f64, c: f64, n: f64| {
            m.patch(
                PAINT,
                c,
                &(|u: f64, v: f64| {
                    let y = mix(a, z, v);
                    S(d * mix(left(y), right(y), u), y)
                }),
                6.,
                n,
            );
        };
        strip(ledge, top, &frame, &outer, NAVY, 32.);
        strip(sill, head, &width, &(|y: f64| width(y) + 0.046), SEAL, 18.);
        strip(sill, head, &(|y: f64| width(y) + 0.046), &frame, LIME, 18.);
        let inside = paint_at(-0.028);
        m.patch(
            TRIM,
            rgb(0x272c38),
            &(|u: f64, v: f64| {
                let y = mix(sill - 0.26, head + 0.42, v);
                inside(d * mix(width(y), h - 0.075, u), y)
            }),
            9.,
            30.,
        );
        m.patch(
            RUBBER,
            SEAL,
            &(|u: f64, v: f64| {
                let y = mix(sill, head, v);
                paint_at(-0.029 * u)(d * width(y), y)
            }),
            1.,
            18.,
        );
        strip(head, top - 0.103, &(|_: f64| 1.254), &frame, LIME, 5.);
        // Small fillet where the dark cab shoulders meet the grey window belt.
        strip(foot, ledge, &shoulder, &outer, NAVY, 9.);
        let q = frame(top);
        for [l, r, c] in [[0., q, LIME], [q, h, NAVY]] {
            m.patch(
                PAINT,
                c,
                &(|u: f64, v: f64| {
                    let x = d * mix(l, r, u);
                    S(x, mix(top, cap(x), v))
                }),
                14.,
                3.,
            );
        }
        // Two round projectors in a pointed charcoal recess on each side.
        let y = b + 0.432;
        let pocket = |inset: f64, depth: f64, c: f64| {
            let P = paint_at(depth);
            m.patch(
                TRIM,
                c,
                &(|u: f64, v: f64| {
                    let a = mix(0.484 + inset, 1.063 - inset, u);
                    let r = js::min(js::min(0.094, u * 0.265 + 0.034), 0.45 * (1. - u) + 0.044) - inset;
                    P(d * (a + 0.041 * (v - 0.5)), y + 0.037 * u + r * (2. * v - 1.))
                }),
                12.,
                2.,
            );
        };
        pocket(0., 0.008, rgb(0x323946));
        pocket(0.013, 0.017, rgb(0x0d151f));
        for j in [0., 1.] {
            let x = d * (0.681 + j * 0.218);
            let cy = y + 0.016 + j * 0.012;
            let point = |k: f64| paint_at(k)(x, cy);
            let n = if m.detailed { 20. } else { 10. };
            let on = !rear || j == 1.;
            m.rod(RUBBER, SEAL, point(0.017), point(0.029), 0.078, n, 0.078, true);
            m.rod(CHROME, rgb(0xc2cace), point(0.028), point(0.043), 0.067, n, 0.061, true);
            m.rod(TRIM, rgb(0x323943), point(0.042), point(0.046), 0.055, n, 0.055, true);
            m.rod(
                if on { LED } else { GEL },
                if on { if rear { rgb(0xff1527) } else { rgb(0xfffaec) } } else { rgb(0x55606d) },
                point(0.046),
                point(0.053),
                0.044,
                n,
                0.039,
                true,
            );
        }
        // Mirrored bottom pivots carry two parked blades on the single pane.
        let pivot = paint_at(0.039)(d * 0.096, sill - 0.122);
        let blade = |t: f64| paint_at(0.03)(d * (0.096 + t * 0.976), sill - 0.122 + t * 0.786);
        m.wiper(pivot, [blade(0.25), blade(0.986)], || {
            m.rod(RUBBER, SEAL, S(d * 0.096, sill - 0.122), pivot, 0.042, 12., 0.042, true);
            m.rod(TRIM, rgb(0x232b33), pivot, blade(0.53), 0.019, 7., 0.011, true);
            m.tube(RUBBER, rgb(0x10171a), &js::range(0., 9.).map(|i| blade(0.25 + i * 0.092)).collect::<Vec<_>>(), 0.013, 6., false);
            if m.detailed {
                m.rod(RUBBER, SEAL, blade(0.51), blade(0.65), 0.023, 6., 0.023, true);
            }
        });
    }
    row(RUBBER, SEAL, sill - 0.036, sill, &(|y: f64| width(sill) + 0.038 - (sill - y) * 0.51), 1., 0.004);
    row(TRIM, rgb(0x363b47), head, head + 0.026, &(|_: f64| 1.24), 1., 0.005);
    m.patch(
        PAINT,
        WHITE,
        &(|u: f64, v: f64| {
            let x = js::sin((u - 0.5) * js::PI) * h;
            let y = cap(x);
            [x, y, mix(S(x, y)[2], g.front, v)]
        }),
        42.,
        1.,
    );
    chin(m, f, g, &paint_at);
    m.sticker(INK, PLACARD.service, &paint_at(0.013), 0.588, b + 2.066, -0.446, 0.19);
    m.sticker(INK, PLACARD.destination, &paint_at(0.013), -0.324, b + 2.066, -1.047, 0.217);
    m.sticker(GLYPH, PLACARD.emblem, &paint_at(0.012), 0., b + 0.435, -0.55, 0.145);
    m.sticker(
        DARK_GLYPH,
        if rear { PLACARD.tail_number } else { PLACARD.number },
        &paint_at(0.012),
        0.,
        b + 0.113,
        if rear { -0.733 } else { -0.625 },
        0.148,
    );
}
