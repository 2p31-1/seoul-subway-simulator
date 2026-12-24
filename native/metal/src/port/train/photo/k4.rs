//! src/train/photo/K4.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::printing::PLACARD;
use crate::train::shell::CarSpace;
use crate::train::util::*;

// Dawonsys set 458. Front, side colours, light recesses and coupler cover:
// https://commons.wikimedia.org/wiki/File:서울교통공사_(신)458편성.jpg
// Roof curvature, marker lamps and glass perimeter on the sister set 454:
// https://commons.wikimedia.org/wiki/File:Seoul_Metro_4954_seen_from_near_apartment_building.jpg
// The body dimensions come from the common shell. Contours are photo estimates.
const IVORY: f64 = rgb(0xf5f4f0);
const MASK: f64 = rgb(0x1c2530);
const SEAL: f64 = rgb(0x090e13);
const STEEL: f64 = rgb(0x787c7e);

pub fn stripe(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, _cab: bool) {
    // The stainless sliding leaves are recessed and carry no painted bands.
    if js::abs(x) < f.width / 2. - 0.01 {
        return;
    }
    let side = js::sign(x);
    let S = side_at(x + side * 0.004);
    let b = f.floor;
    let crew = js::abs(z0 + f.length / 2. - 0.48) < 0.002;
    let bands = |a: f64, end: f64| {
        m.sheet(PAINT, rgb(0x244995), &S, a, b + 0.246, end, b + 0.492, None);
        m.sheet(PAINT, rgb(0xce3338), &S, a, b + 0.544, end, b + 0.6, None);
    };
    if crew {
        let door = z1 - 0.794;
        bands(z0 + 0.062, door);
        bands(z1 - 0.09, z1);
        // Dark wrap around the quarter window, outside the clear aperture.
        m.sheet(PAINT, MASK, &S, z0, b + 1.755, door, b + 1.875, None);
        m.quad(PAINT, MASK, S(z0, b + 0.702), S(door, b + 0.796), S(door, b + 0.849), S(z0, b + 0.849), None, None, None);
        for z in [z0, door - 0.038] {
            m.sheet(PAINT, MASK, &S, z, b + 0.849, z + 0.038, b + 1.755, None);
        }
        m.box_(TRIM, rgb(0x383c41), [x + 0.023 * side, b + 1.888, door - 0.42], [0.071, 0.028, 0.87]);
        // Brushed-metal lower crew-door panel and header.
        let leaf = side_at(x - side * 0.009);
        m.sheet(ALLOY, STEEL, &leaf, door + 0.007, b - 0.025, z1 - 0.097, b + 0.778, None);
        m.sheet(ALLOY, STEEL, &leaf, door + 0.007, b + 1.698, z1 - 0.097, b + 1.837, None);
        return;
    }
    bands(z0, z1);
    if z1 - z0 < 0.5 && z0 < 0. {
        let mid = (z0 + z1) * 0.5;
        m.sheet(PAINT, rgb(0x666d72), &S, z0, b + 1.58, z1, b + 1.868, None);
        m.sticker(INK, PLACARD.operator, &side_at(x + side * 0.008), mid, b + 0.936, -side * js::min(0.344, z1 - z0), 0.18);
    }
}

// Set 458 carries the last three digits on both sides of each cab.
fn cab_digits(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, side: f64, rear: bool) {
    let b = f.floor;
    let S = side_at(side * (g.half + 0.004));
    let mid = (g.front + 0.062 + g.cab_back - 0.794) * 0.5;
    let y = b + 0.073;
    let first = f.doors[0] + f.door_width / 2.;
    m.sheet(PAINT, rgb(0x666d72), &S, first, b + 1.58, first + 0.56, b + 1.868, None);
    // Keep the accessibility sticker beside the first doors unobstructed.
    let label = |x: f64, v: f64| S(first + 1.31 - side * x * 0.56, y + v * 0.37);
    let pigment = rgb(0x484d50);
    m.sheet(PAINT, pigment, &label, -0.185, -0.144, -0.156, 0.144, None);
    m.sheet(PAINT, pigment, &label, -0.273, -0.049, -0.127, -0.009, None);
    m.quad(PAINT, pigment, label(-0.273, -0.009), label(-0.191, 0.144), label(-0.162, 0.144), label(-0.242, -0.009), None, None, None);
    for (i, digit) in (if rear { *b"958" } else { *b"058" }).into_iter().enumerate() {
        let i = i as f64;
        let x = 0.14 * (i - 0.5);
        let bar = |l: f64, y: f64, r: f64, h: f64| {
            m.sheet(PAINT, pigment, &label, x + l, y, x + r, h, None);
        };
        bar(-0.056, 0.108, 0.056, 0.144);
        bar(-0.056, -0.144, 0.056, -0.108);
        if digit != b'0' {
            bar(-0.056, -0.018, 0.056, 0.018);
        }
        bar(0.032, -0.108, 0.056, if digit == b'5' { 0. } else { 0.108 });
        bar(-0.056, if digit == b'5' || digit == b'9' { 0. } else { -0.108 }, -0.032, 0.108);
    }
    for (i, digit) in (if rear { *b"958" } else { *b"058" }).into_iter().enumerate() {
        let i = i as f64;
        let z = mid + side * (1. - i) * 0.141;
        if digit == b'5' {
            let outline =
                [[0.059, 0.138], [-0.054, 0.138], [-0.054, 0.011], [0.04, 0.011], [0.059, -0.01], [0.059, -0.118], [0.04, -0.138], [-0.059, -0.138]];
            m.tube(PAINT, rgb(0x484d50), &outline.iter().map(|[u, v]| S(z - side * u, y + v)).collect::<Vec<_>>(), 0.012, 5., false);
        } else if digit == b'9' {
            m.ring(PAINT, rgb(0x484d50), &S, z, y + 0.069, 0.124, 0.153, 0.039, 0.021);
            m.sheet(PAINT, rgb(0x484d50), &S, z - side * 0.062, y - 0.144, z - side * 0.041, y + 0.07, None);
            m.sheet(PAINT, rgb(0x484d50), &S, z - 0.046, y - 0.144, z + 0.046, y - 0.123, None);
        } else {
            m.ring(PAINT, rgb(0x484d50), &S, z, y, 0.124, 0.291, 0.039, 0.021);
            if digit == b'8' {
                m.sheet(PAINT, rgb(0x484d50), &S, z - 0.05, y - 0.01, z + 0.05, y + 0.01, None);
            }
        }
    }
}

fn lamps<R: Fn(f64, f64) -> V>(m: &CoachMesh, S: &impl Fn(f64) -> R, s: f64, b: f64, rear: bool) {
    // Four lenses sit in a swept pocket. Its inboard tip drops towards the
    // lower edge of the mask, while the outer edge follows the cheek radius.
    let pocket = |depth: f64, scale: f64| {
        move |u: f64, v: f64| {
            let a = (u - 0.5) * scale + 0.5;
            let t = (v - 0.5) * scale + 0.5;
            S(depth)(s * mix(0.92 + 0.186 * t, 1.406 + 0.012 * t, a), b + mix(0.173 + 0.225 * a, 0.676 + 0.018 * a, t))
        }
    };
    let outline = rounded(0.5, 0.5, 1., 1., 0.138, 4.);
    let layer = |mat: Finish, col: f64, depth: f64, scale: f64, inner: f64| {
        let contour = |w: f64| outline.iter().copied().map(|[x, y]| pocket(depth, w)(x, y)).collect::<Vec<_>>();
        m.loft(mat, col, &contour(scale), &contour(inner), true);
    };
    layer(PAINT, rgb(0xd8d9d4), 0.009, 1.14, 0.988);
    layer(TRIM, rgb(0x696e6c), 0.014, 1.015, 0.947);
    layer(CHROME, rgb(0xbec4c1), 0.021, 0.97, 0.83);
    layer(RUBBER, SEAL, 0.027, 0.85, 0.746);
    m.patch(GEL, rgb(0x31474d), &pocket(0.031, 0.764), 6., 3.);
    for row in [0., 1.] {
        for col in [0., 1.] {
            let marker = col == 1.;
            let on = marker == rear;
            let x = s * (1.137 + 0.12 * col + 0.021 * row);
            let y = b + 0.427 + 0.049 * col + row * 0.105;
            let color = if on {
                if marker { rgb(0xff2332) } else { rgb(0xfff8df) }
            } else if marker {
                rgb(0x6e2728)
            } else {
                rgb(0x607477)
            };
            m.round(CHROME, rgb(0x999f99), &S(0.047), x, y, 0.114, 0.098, 0.027, 3.);
            m.round(GEL, color, &S(0.054), x, y, 0.094, 0.078, 0.024, 3.);
            if on {
                m.rod(LED, color, S(0.056)(x, y), S(0.065)(x, y), 0.031, 10., 0.031, true);
                if !m.distant {
                    m.sticker(PANE, [if rear { 4. } else { 2. }, 0., 1., 1.], &S(0.08), x, y, 0.32, 0.22);
                }
            }
        }
    }
    if !m.distant {
        for [u, v] in [[0.03, 0.05], [0.53, 0.05], [0.96, 0.07], [0.95, 0.93], [0.51, 0.95], [0.06, 0.92]] {
            m.rod(TRIM, rgb(0x464c4d), pocket(0.021, 0.93)(u, v), pocket(0.029, 0.93)(u, v), 0.006, 6., 0.006, true);
        }
    }
}

fn apron(m: &CoachMesh, f: &TrainSpec, g: &CarSpace) {
    let z = -f.length / 2.;
    let h = g.half;
    let y = f.floor - 0.37;
    m.box_(RUBBER, rgb(0x101519), [0., y - 0.028, z + 0.46], [2.58, 0.47, 0.31]);
    for s in SIDES {
        let upper = [
            [s * 1.02, y + 0.151, z + 0.121],
            [s * 1.31, y + 0.151, z + 0.176],
            [s * 1.494, y + 0.151, z + 0.245],
            [s * h, y + 0.151, z + 0.41],
            [s * h, y + 0.151, z + 0.89],
        ];
        let bottom = [
            [s * 1.18, y - 0.052, z + 0.207],
            [s * 1.29, y - 0.136, z + 0.234],
            [s * 1.448, y - 0.143, z + 0.29],
            [s * (h - 0.027), y - 0.136, z + 0.463],
            [s * (h - 0.023), y - 0.077, z + 0.879],
        ];
        m.loft(PAINT, IVORY, &upper, &bottom, false);
        m.loft(TRIM, rgb(0x464745), &bottom, &bottom.iter().copied().map(|[x, t, d]| [x, t - 0.017, d + 0.024]).collect::<Vec<_>>(), false);
        let x = 0.748 * s;
        m.housing(TRIM, rgb(0x4e4945), [x, y, z + 0.147], [0.38, 0.235, 0.56], 0.044, 'z', 4.);
        m.rod(ALLOY, rgb(0x676361), [x, y, z - 0.091], [x, y, z - 0.212], 0.104, 10., 0.104, true);
        for j in js::range(0., 5.) {
            m.box_(TRIM, rgb(0x25292e), [x, y - 0.105 + j * 0.053, z - 0.23], [0.434, 0.033, 0.137]);
        }
        m.box_(ALLOY, rgb(0x575754), [x, y, z - 0.173], [0.427, 0.26, 0.048]);
        m.rod(TRIM, STEEL, [s * 1.111, y + 0.04, z + 0.11], [s * 1.111, y - 0.087, z + 0.11], 0.025, 8., 0.025, true);
        m.tube(
            RUBBER,
            rgb(0x242426),
            &[
                [s * 0.177, y, z - 0.074],
                [s * 0.292, y - 0.264, z - 0.036],
                [s * 0.54, y - 0.36, z + 0.06],
                [s * 0.897, y - 0.31, z + 0.156],
                [s * 1.111, y - 0.087, z + 0.11],
            ],
            0.018,
            6.,
            false,
        );
    }
    // Shank, folding dust boot and the hose hanging under the knuckle.
    m.rod(ALLOY, rgb(0x635e53), [0., y, z + 0.33], [0., y, z - 0.189], 0.142, 14., 0.142, true);
    for d in [0.17, 0.029, -0.109] {
        m.rod(TRIM, STEEL, [0., y, z + d], [0., y, z + d - 0.028], 0.172, 12., 0.172, true);
    }
    m.housing(RUBBER, rgb(0x232327), [0., y, z - 0.21], [0.424, 0.306, 0.281], 0.062, 'z', 4.);
    for i in js::range(0., 3.) {
        m.tube(
            RUBBER,
            rgb(0x383536),
            &[
                [-0.185, y - 0.09 + i * 0.092, z - 0.353],
                [-0.047, y - 0.119 + i * 0.092, z - 0.373],
                [0.094, y - 0.074 + i * 0.089, z - 0.361],
                [0.177, y - 0.084 + i * 0.091, z - 0.349],
            ],
            0.012,
            6.,
            false,
        );
    }
    m.tube(
        TRIM,
        rgb(0xb19971),
        &[
            [0.142, y + 0.082, z - 0.09],
            [0.308, y + 0.024, z - 0.096],
            [0.517, y - 0.18, z - 0.042],
            [0.738, y - 0.271, z + 0.047],
            [1.092, y - 0.163, z + 0.093],
        ],
        0.012,
        6.,
        false,
    );
}

pub fn face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
    let h = g.half;
    let b = f.floor;
    let base = b - 0.225;
    let z = -f.length / 2. + 0.064;
    let S = |depth: f64| {
        move |x: f64, y: f64| {
            let a = js::abs(x) / h;
            let t = clamp((y - b) / 2.6, 0., 1.);
            [x, y, z + 0.19 * t + 0.081 * a * a + 0.132 * js::pow(a, 10.) + 0.041 * clamp((b - y) / 0.225, 0., 1.) - depth]
        }
    };
    let n = if m.distant { 8. } else { 16. };
    // Each row defines the lower edge of a strip, the outer frit and the
    // transparent opening. No opaque surface is placed behind the windscreen.
    let rows = [
        [-0.225, 0., 0.],
        [0.009, 0., 0.],
        [0.025, 0.662, 0.],
        [0.046, 0.722, 0.],
        [0.105, 0.777, 0.],
        [0.652, 1.025, 0.],
        [0.761, 1.097, 0.],
        [0.872, 1.233, 0.],
        [0.903, 1.293, 0.948],
        [0.955, 1.389, 1.067],
        [1.064, 1.496, 1.156],
        [1.21, h, 1.197],
        [1.756, h, 1.246],
        [1.859, h, 1.219],
        [1.908, 1.556, 1.152],
        [1.913, 1.555, 0.],
        [2.012, 1.536, 0.],
        [2.109, 1.499, 0.],
        [2.19, 1.45, 0.],
        [2.253, 1.393, 0.],
    ];
    let crown = |x: f64| g.eave + (f.height - g.eave) * js::pow(js::max(0., 1. - js::pow(x / h, 2.)), 0.34);
    for s in SIDES {
        for i in js::range(1., rows.len() as f64) {
            let [lo, q0, w0] = rows[(i - 1.) as usize];
            let [hi, q1, w1] = rows[i as usize];
            let segment = |mat: Finish, color: f64, l: f64, r: f64, t: f64, u: f64, count: f64| {
                if l == r && t == u {
                    return;
                }
                m.patch(mat, color, &(|x: f64, y: f64| S(0.)(s * mix(mix(l, r, x), mix(t, u, x), y), b + mix(lo, hi, y))), count, 1.);
            };
            segment(PANE, rgb(0x152830), 0., w0, 0., w1, n);
            segment(PAINT, MASK, w0, q0, w1, q1, n);
            segment(PAINT, IVORY, q0, h, q1, h, 6.);
            if js::truthy(w0) && js::truthy(w1) {
                m.rod(RUBBER, SEAL, S(0.007)(s * w0, b + lo), S(0.007)(s * w1, b + hi), 0.016, 7., 0.016, true);
            }
        }
        let top = |x: f64| crown(x) - 0.047 - (crown(1.393) - 0.047 - b - 2.253) * js::pow(clamp((x - 0.87) / 0.523, 0., 1.), 3.);
        // The outermost strip converges onto a single point. An explicit
        // normal there avoids a triangular shadow at the top of each cheek.
        for i in js::range(0., n) {
            let x = i * 1.393 / n;
            let r = (i + 1.) * 1.393 / n;
            m.quad(PAINT, MASK, S(0.)(s * x, b + 2.253), S(0.)(s * r, b + 2.253), S(0.)(s * r, top(r)), S(0.)(s * x, top(x)), None, None, None);
        }
        m.patch(PAINT, IVORY, &(|u: f64, v: f64| S(0.)(s * u * 1.393, mix(top(1.393 * u), crown(1.393 * u), v))), n, 1.);
        m.patch(
            PAINT,
            IVORY,
            &(|u: f64, v: f64| {
                let x = mix(1.393, h, u);
                S(0.)(s * x, mix(b + 2.253, crown(x), v))
            }),
            6.,
            1.,
        );
        for [lo, hi, lo_side, hi_side, col] in [
            [base, b, base, b, IVORY],
            [b, b + 1.21, b, b + 0.702, IVORY],
            [b + 1.21, b + 1.859, b + 0.702, b + 1.875, MASK],
            [b + 1.859, g.eave, b + 1.875, g.eave, IVORY],
        ] {
            m.patch(
                PAINT,
                col,
                &(|u: f64, v: f64| {
                    let y = mix(mix(lo, hi, v), mix(lo_side, hi_side, v), u);
                    [s * h, y, mix(S(0.)(s * h, y)[2], g.front, u)]
                }),
                1.,
                3.,
            );
        }
        lamps(m, &S, s, b, rear);
        if !m.distant && f.number == "4058" {
            cab_digits(m, f, g, s, rear);
        }
    }
    m.patch(
        PAINT,
        IVORY,
        &(|u: f64, v: f64| {
            let x = h * js::sin(js::PI * (u - 0.5));
            let y = crown(x);
            [x, y, mix(S(0.)(x, y)[2], g.front, v)]
        }),
        2. * n,
        1.,
    );
    m.patch(
        TRIM,
        rgb(0x31373c),
        &(|u: f64, v: f64| {
            let x = mix(-h, h, u);
            [x, base, mix(S(0.)(x, base)[2], g.front, v)]
        }),
        2. * n,
        1.,
    );
    let sign = |rect: Rect, y: f64, w: f64, height: f64, finish: Finish| {
        let [a, b, width, hh] = rect;
        let p = S(0.011);
        for j in js::range(0., n) {
            let x = w * (0.5 - j / n);
            let r = x - w / n;
            m.card(
                finish,
                [a + j * width / n, b, width / n, hh],
                p(x, y + height / 2.),
                p(r, y + height / 2.),
                p(r, y - height / 2.),
                p(x, y - height / 2.),
            );
        }
    };
    sign(PLACARD.destination, b + 2.083, 1.625, 0.237, INK);
    sign(PLACARD.emblem, b + 0.464, 0.833, 0.155, GLYPH);
    sign(if rear { PLACARD.tail_number } else { PLACARD.number }, b + 0.178, if rear { 0.625 } else { 0.39 }, 0.118, GLYPH);
    for [y, w] in [[0.902, 0.949], [1.909, 1.152]] {
        m.tube(RUBBER, SEAL, &js::range(0., 13.).map(|i| S(0.008)(w * (i - 6.) / 6., b + y)).collect::<Vec<_>>(), 0.014, 6., false);
    }
    let p = S(0.055);
    for s in SIDES {
        let x = if s == 1. { 0.754 } else { 0.041 };
        let blade = 0.443 * s;
        m.wiper(p(x, b + 0.793), [p(blade - 0.407, b + 0.985), p(blade + 0.407, b + 0.972)], || {
            m.rod(TRIM, rgb(0x363739), S(0.)(x, b + 0.793), p(x, b + 0.793), 0.041, 10., 0.041, true);
            m.rod(RUBBER, SEAL, p(x, b + 0.793), p(blade, b + 0.968), 0.014, 7., 0.014, true);
            m.rod(TRIM, MASK, p(x + 0.029, b + 0.791), p(blade + 0.028, b + 0.948), 0.01, 6., 0.01, true);
            m.tube(RUBBER, SEAL, &[p(blade - 0.407, b + 0.985), p(blade, b + 0.955), p(blade + 0.407, b + 0.972)], 0.013, 6., false);
            if !m.distant {
                let linkage = S(0.07);
                m.rod(CHROME, rgb(0x84898b), linkage(blade - 0.091, b + 0.983), linkage(blade + 0.087, b + 0.948), 0.008, 6., 0.008, true);
                m.rod(ALLOY, STEEL, p(blade, b + 0.955), linkage(blade, b + 0.955), 0.018, 8., 0.018, true);
            }
        });
    }
    apron(m, f, g);
}
