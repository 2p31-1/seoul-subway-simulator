//! src/train/photo/K7.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::printing::PLACARD;
use crate::train::shell::CarSpace;
use crate::train::util::*;

// Second batch, set 762. No image textures are taken from the photographs.
// https://commons.wikimedia.org/wiki/File:Seoul_Metro_7000-Series.jpg — 7062, nose and front skirt.
// https://commons.wikimedia.org/wiki/File:Seoul_Metro_class_7000.jpg — 7136, tail lamps, side stripe and glass.
// https://commons.wikimedia.org/wiki/File:Seoul-Metropolitan-Rapid-Transit-7-JangAm-station-platform.jpg — door reveals.
// Front coordinates are as seen from outside. Dimensions are proportional
// estimates using the 3.12 m bodyshell, not manufacturer measurements.
const OLIVE: f64 = rgb(0x59652c);
const SILVER: f64 = rgb(0xd9d8cc);
const SEAL: f64 = rgb(0x191e21);
const GRAPHITE: f64 = rgb(0x343b3d);

const WAIST: f64 = 0.47;
const HALF_STRIPE: f64 = 0.17;
const LINE: f64 = 0.018;

const FINISH: Finish = Finish::new([0.335, 0.48, 0.064, 2.]);

pub fn stripe(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, _cab: bool) {
    let q = side_at(x + js::sign(x) * 0.0035);
    let h = f.floor + WAIST;
    m.sheet(PAINT, OLIVE, &q, z0, h - HALF_STRIPE, z1, h - LINE, None);
    m.sheet(ALLOY, SILVER, &q, z0, h - LINE, z1, h + LINE, None);
    m.sheet(PAINT, OLIVE, &q, z0, h + LINE, z1, h + HALF_STRIPE, None);
    // The door pockets slide behind the stainless skin. Only the fixed
    // panels carry the two shallow pressed seams.
    if js::abs(x) > f.width / 2. - 0.01 && m.detailed {
        for y in [f.floor + 0.062, f.floor + 0.717] {
            m.sheet(TRIM, rgb(0x9fa4a0), &q, z0, y, z1, y + 0.006, None);
            m.sheet(CHROME, rgb(0xe4e5df), &q, z0, y + 0.006, z1, y + 0.011, None);
        }
    }
}

// The centre of the pilot is continuous beneath a tapered well. The
// head, latch and jumper blocks project through it, not through its lip.
fn gear(m: &CoachMesh, f: &TrainSpec) {
    let z = -f.length / 2.;
    let h = f.floor - 0.225;
    let y = h - 0.086;
    let front = |x: f64, t: f64| [x, t, z + 0.274 + 0.138 * js::pow(x / 1.4, 4.) + 0.054 * (h - t)];
    let plate = |a: f64, b: f64, bottom: f64, upper: &dyn Fn(f64) -> f64| {
        m.patch(
            PAINT,
            rgb(0xdfe0db),
            &(|u: f64, v: f64| {
                let x = mix(a, b, u);
                front(x, mix(bottom, upper(js::abs(x)), v))
            }),
            if m.detailed { 10. } else { 4. },
            2.,
        );
    };
    let bottom = 0.202;
    let lip = 0.504;
    // White plate with a wide well. Its lower corners are rounded, as on
    // the second batch at Dobongsan (photo 9525a4d4, car number unread).
    let rim = |x: f64| {
        let t = clamp((x - 0.51) / 0.21, 0., 1.);
        mix(lip, h - 0.022, 0.5 * t + 0.5 * t * t * t)
    };
    plate(-0.51, 0.51, bottom, &rim);
    for s in SIDES {
        plate(s * 0.51, s * 0.72, bottom, &rim);
        plate(s * 0.72, s * 1.39, bottom, &(|_: f64| h - 0.022));
        let turn = |u: f64, v: f64| {
            let t = mix(bottom, h - 0.022, v);
            let x = 1.39 + u * (0.026 + 0.046 * v);
            let mut p = front(s * x, t);
            p[2] += 0.44 * u;
            p
        };
        m.patch(PAINT, rgb(0xc9cbc6), &turn, 3., 2.);
        let block = front(s * 0.978, h - 0.102);
        m.housing(RUBBER, rgb(0x191b1f), block, [0.196, 0.206, 0.037], 0.024, 'z', 4.);
        m.box_(TRIM, GRAPHITE, [block[0], block[1] + 0.02, block[2] - 0.03], [0.105, 0.117, 0.037]);
        m.rod(ALLOY, rgb(0x717370), [block[0], block[1], block[2] - 0.045], [block[0], block[1], block[2] - 0.062], 0.026, 8., 0.026, true);
        let mut recess = js::range_to(0., 6.).map(|i| 0.51 + 0.035 * i).map(|x| front(s * x, rim(x))).collect::<Vec<_>>();
        recess.push(front(s * 1.39, h - 0.022));
        m.loft(TRIM, rgb(0x454942), &recess, &recess.iter().copied().map(|[x, t, p]| [x, t, p + 0.128]).collect::<Vec<_>>(), false);
    }
    m.box_(TRIM, rgb(0x10151a), [0., h - 0.21, z + 0.59], [2.75, 0.615, 0.19]);
    m.box_(RUBBER, rgb(0x0c0e10), [0., 0.3 + h / 2. - 0.05, z + 0.47], [1.5, h - 0.4, 0.05]);
    // The head hardly reaches past the plate.
    let z = z + 0.2;
    m.box_(TRIM, rgb(0x3b3e3e), [0., y, z + 0.028], [0.447, 0.261, 0.397]);
    m.housing(ALLOY, rgb(0x5d605e), [0., y, z - 0.123], [0.43, 0.301, 0.096], 0.022, 'z', 4.);
    m.round(RUBBER, rgb(0x111517), &flat_at(z - 0.172), 0., y, 0.361, 0.215, 0.012, 5.);
    m.ring(TRIM, rgb(0x62645e), &flat_at(z - 0.175), 0., y, 0.396, 0.246, 0.019, 0.019);
    m.rod(TRIM, rgb(0x64625a), [-0.096, y, z - 0.155], [0.014, y - 0.004, z - 0.28], 0.073, 8., 0.046, true);
    m.box_(TRIM, rgb(0x565854), [0.102, y - 0.011, z - 0.193], [0.085, 0.116, 0.089]);
    m.rod(RUBBER, SEAL, [0.013, y - 0.004, z - 0.28], [0.013, y - 0.004, z - 0.284], 0.024, 10., 0.024, true);
    m.box_(TRIM, rgb(0x383c3c), [0., y - 0.177, z - 0.012], [0.404, 0.068, 0.132]);
    if !m.detailed {
        return;
    }
    for s in SIDES {
        for j in SIDES {
            m.rod(ALLOY, rgb(0x797b72), [s * 0.183, y + j * 0.106, z - 0.174], [s * 0.183, y + j * 0.106, z - 0.19], 0.011, 6., 0.011, true);
        }
        m.housing(TRIM, rgb(0x5b605c), [s * 0.438, y - 0.021, z + 0.183], [0.111, 0.206, 0.104], 0.013, 'z', 4.);
        for i in js::range(0., 4.) {
            m.box_(RUBBER, SEAL, [s * 0.438, y + 0.024 - i * 0.026, z + 0.125], [0.064, 0.012, 0.019]);
        }
        m.tube(
            RUBBER,
            rgb(0x242729),
            &[
                [s * 0.24, y - 0.01, z + 0.034],
                [s * 0.312, y - 0.17, z + 0.026],
                [s * 0.48, y - 0.171, z + 0.107],
                [s * 0.544, y - 0.129, z + 0.211],
                [s * 0.56, y + 0.01, z + 0.231],
            ],
            0.017,
            6.,
            false,
        );
    }
}

// type Skin=(depth?:number)=>Surface

fn headlights<R: Fn(f64, f64) -> V>(m: &CoachMesh, surface: &impl Fn(f64) -> R, s: f64, y: f64, rear: bool) {
    let cx = s * 0.902;
    // Each opening is on a slightly different tangent of the rounded nose.
    // The inner square well is the headlight and the outer round lamp is red.
    let origin = surface(0.044)(cx, y);
    let S = |d: f64| move |x: f64, t: f64| [-x, t, origin[2] + (x - cx) * s * 0.088 - d];
    m.round(RUBBER, SEAL, &S(-0.017), cx, y, 0.546, 0.298, 0.048, 5.);
    m.ring_with(TRIM, rgb(0x787e7b), &S(-0.02), cx, y, 0.54, 0.29, 0.042, 0.013, &S(0.015), js::max(0.001, 0.042 - 0.013), 5.);
    m.ring_with(ALLOY, rgb(0xd7d5cd), &S(0.015), cx, y, 0.514, 0.264, 0.034, 0.027, &S(0.008), js::max(0.001, 0.034 - 0.027), 5.);
    m.round(TRIM, GRAPHITE, &S(0.003), cx, y, 0.462, 0.212, 0.023, 5.);
    m.ring(CHROME, SILVER, &S(0.009), cx, y, 0.466, 0.217, 0.018, 0.008);
    let inner = cx - s * 0.107;
    let outer = cx + s * 0.107;
    m.round(RUBBER, rgb(0x181e20), &S(0.007), outer, y, 0.183, 0.17, 0.024, 5.);
    let axis = |d: f64| S(d)(outer, y);
    m.rod(TRIM, rgb(0x282122), axis(0.009), axis(0.017), 0.076, 16., 0.076, true);
    m.rod(if rear { LED } else { GEL }, if rear { rgb(0xe10613) } else { rgb(0x3f1117) }, axis(0.017), axis(0.023), 0.061, 16., 0.061, true);
    m.round(CHROME, rgb(0xb5b1a3), &S(0.012), inner, y, 0.186, 0.158, 0.037, 5.);
    m.round(if rear { GEL } else { LIGHT }, if rear { rgb(0x585452) } else { rgb(0xffd48d) }, &S(0.014), inner, y, 0.157, 0.128, 0.029, 5.);
    if !rear {
        m.round(LED, rgb(0xffe9bd), &S(0.016), inner, y, 0.126, 0.067, 0.023, 5.);
    }
    if !m.detailed {
        return;
    }
    for i in [-1., 0., 1.] {
        m.sheet(
            CHROME,
            if rear { rgb(0x7d776c) } else { rgb(0xfcd8a5) },
            &S(0.018),
            inner - 0.064,
            y + i * 0.028,
            inner + 0.064,
            y + i * 0.028 + 0.003,
            None,
        );
    }
    for j in SIDES {
        for o in SIDES {
            m.rod(TRIM, rgb(0x4f5454), S(0.014)(cx + j * 0.221, y + o * 0.119), S(0.019)(cx + j * 0.221, y + o * 0.119), 0.005, 6., 0.005, true);
        }
        m.sheet(TRIM, rgb(0xb8b7ae), &S(0.013), cx - 0.109, y + j * 0.132, cx + 0.109, y + j * 0.148, None);
    }
}

pub fn face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
    let b = f.floor;
    let h = g.half;
    let base = b - 0.225;
    let cap = |x: f64| f.height - (f.height - g.eave) * (0.75 * js::pow(x / h, 2.) + 0.25 * js::pow(x / h, 8.));
    let skin = |depth: f64| {
        move |x: f64, y: f64| {
            let q = js::abs(x) / h;
            let z = -f.length / 2. + 0.142 + 0.081 * q * q + 0.058 * js::pow(q, 6.) + 0.094 * js::pow(q, 24.) + 0.072 * js::pow((y - b) / 2., 2.);
            [-x, y, z - depth]
        }
    };
    let band = |mat: Finish, color: f64, l: f64, r: f64, low: &dyn Fn(f64) -> f64, high: &dyn Fn(f64) -> f64, d: f64, n: f64, rows: f64| {
        let p = skin(d);
        m.patch(
            mat,
            color,
            &(|u: f64, v: f64| {
                let x = mix(l, r, u);
                p(x, mix(low(x), high(x), v))
            }),
            if m.detailed { n } else { js::max(1., js::ceil(n / 2.)) },
            rows,
        );
    };
    let sill = b + 0.94;
    let head = |x: f64| cap(x) - 0.143;
    let crown = |x: f64| cap(x) - 0.039;
    let notch = |x: f64| base + 0.088 * js::sqrt(js::max(0., 1. - js::pow(js::max(0., js::abs(x) - 0.277) / 0.081, 2.)));
    band(FINISH, f.body, -h, h, &notch, &|_: f64| sill, 0., 72., 4.);
    band(TRIM, rgb(0x787e80), -h, h, &|_: f64| b - 0.088, &|_: f64| b - 0.078, 0.005, 64., 1.);
    band(FINISH, f.body, -h, h, &head, &cap, 0., 64., 3.);
    band(CHROME, rgb(0xdedfd9), -h, h, &crown, &(|x: f64| crown(x) + 0.016), 0.004, 54., 1.);
    // Four pieces of glass including the wraparound quarter lights. The
    // right-hand escape door follows its own joint down to the bottom seam.
    let joints = [-h, -1.302, 0.534, 1.193, h];
    for i in js::range(1., joints.len() as f64) {
        let l = joints[(i - 1.) as usize];
        let r = joints[i as usize];
        let ql = if i == 1. { 0.051 } else { 0.024 };
        let qr = if i == 4. { 0.051 } else { 0.024 };
        let left = l + ql;
        let right = r - qr;
        let radius = if i == 1. || i == 4. { 0.069 } else { 0.019 };
        let arc = |x: f64| {
            let dx = js::max(0., radius - js::min(x - left, right - x));
            radius - js::sqrt(js::max(0., js::pow(radius, 2.) - js::pow(dx, 2.)))
        };
        let bottom = |x: f64| sill + 0.032 + arc(x);
        let top = |x: f64| head(x) - 0.036 - arc(x);
        band(RUBBER, SEAL, l, left, &|_: f64| sill, &head, 0.003, 3., 5.);
        band(RUBBER, SEAL, right, r, &|_: f64| sill, &head, 0.003, 3., 5.);
        band(RUBBER, SEAL, left, right, &|_: f64| sill, &bottom, 0.003, 18., 1.);
        band(RUBBER, SEAL, left, right, &top, &head, 0.003, 18., 1.);
        band(PANE, rgb(0x243138), left, right, &bottom, &top, 0., if i == 2. { 32. } else { 18. }, 8.);
        if i == 3. || i == 4. {
            band(TRIM, rgb(0x242628), l - 0.006, l + 0.006, &|_: f64| b - 0.078, &head, 0.012, 1., 10.);
            band(CHROME, SILVER, l + 0.007, l + 0.01, &|_: f64| b - 0.078, &|_: f64| sill, 0.012, 1., 6.);
        }
    }
    for s in SIDES {
        let edge = s * h;
        m.patch(
            FINISH,
            f.body,
            &(|u: f64, v: f64| {
                let y = mix(base, g.eave, v);
                [-edge, y, mix(skin(0.)(edge, y)[2], g.front, u)]
            }),
            1.,
            10.,
        );
    }
    m.patch(
        FINISH,
        f.body,
        &(|u: f64, v: f64| {
            let a = (u - 0.5) * js::PI;
            let x = h * js::sin(a);
            let y = cap(x);
            let roof = g.eave + (f.height - g.eave) * js::pow(js::max(0., js::cos(a)), 0.58);
            [-x, mix(y, roof, v), mix(skin(0.)(x, y)[2], g.front, v)]
        }),
        if m.detailed { 32. } else { 14. },
        4.,
    );
    m.patch(
        TRIM,
        GRAPHITE,
        &(|u: f64, v: f64| {
            let x = mix(-h, h, u);
            let y = notch(x);
            [-x, y, mix(skin(0.)(x, y)[2], g.front, v)]
        }),
        58.,
        1.,
    );
    // Olive bands with a narrow unpainted centre. The right-hand pair
    // sweeps out of the bottom seam and levels off under the escape door.
    let centre = |x: f64| b + WAIST - 0.117 + 0.117 * js::pow(js::abs(x) / h, 10.);
    for (lo, hi, mat, c) in [(-HALF_STRIPE, -LINE, PAINT, OLIVE), (-LINE, LINE, ALLOY, SILVER), (LINE, HALF_STRIPE, PAINT, OLIVE)] {
        band(mat, c, -h, -0.534, &(|x: f64| centre(x) + lo), &(|x: f64| centre(x) + hi), 0.007, 32., 1.);
        let path = |offset: f64, u: f64| {
            // The stripes leave the lower cut line diagonally, then become
            // horizontal at the tangent to the marker-light housing.
            let rise = 1. - js::pow(1. - u, 2.);
            let height = centre(0.61) + offset - (b - 0.078);
            skin(0.007)(0.61 - (0.79 + offset * 2.08) * (1. - u), b - 0.078 + height * rise)
        };
        m.patch(mat, c, &(|u: f64, v: f64| path(mix(lo, hi, v), u)), if m.detailed { 30. } else { 16. }, 2.);
        band(mat, c, 0.61, h, &(|x: f64| centre(x) + lo), &(|x: f64| centre(x) + hi), 0.007, 30., 1.);
        for s in SIDES {
            m.patch(
                mat,
                c,
                &(|u: f64, v: f64| {
                    let y = b + WAIST + mix(lo, hi, v);
                    [-s * (h + 0.0035), y, mix(skin(0.)(h, y)[2], g.front, u)]
                }),
                2.,
                1.,
            );
        }
    }
    for s in SIDES {
        headlights(m, &skin, s, centre(0.902), rear);
    }
    // Only one wiper. The blade lies almost horizontally just above the sill.
    let p = skin(0.047);
    let arm = skin(0.061);
    m.wiper(arm(-0.836, sill - 0.124), [p(-0.638, sill + 0.139), p(0.029, sill + 0.154)], || {
        m.rod(TRIM, GRAPHITE, skin(0.001)(-0.836, sill - 0.124), arm(-0.836, sill - 0.124), 0.025, 10., 0.025, true);
        m.tube(
            TRIM,
            rgb(0x191c1e),
            &[arm(-0.836, sill - 0.124), arm(-0.741, sill - 0.077), arm(-0.449, sill + 0.093), arm(-0.295, sill + 0.143)],
            0.011,
            6.,
            false,
        );
        m.tube(RUBBER, rgb(0x121619), &[p(-0.638, sill + 0.139), p(-0.289, sill + 0.151), p(0.029, sill + 0.154)], 0.012, 6., false);
        if m.detailed {
            m.tube(TRIM, GRAPHITE, &[arm(-0.576, sill + 0.143), arm(-0.29, sill + 0.16), arm(-0.036, sill + 0.159)], 0.006, 6., false);
            m.rod(CHROME, rgb(0x767974), p(-0.835, sill - 0.124), skin(0.068)(-0.835, sill - 0.124), 0.014, 8., 0.014, true);
        }
    });
    // Recessed LED case behind the curved glass, above the driver's eye.
    band(TRIM, rgb(0x191e20), -1.302, 0.534, &|_: f64| b + 2.014, &(|x: f64| head(x) + 0.03), -0.024, 24., 2.);
    let card = |rect: Rect, style: Finish, x: f64, y: f64, w: f64, dy: f64, depth: f64| {
        let [a, z, du, dv] = rect;
        let n = 8.;
        let P = skin(depth);
        for i in js::range(0., n) {
            let l = x - w / 2. + w * i / n;
            let r = l + w / n;
            m.card(style, [a + du * i / n, z, du / n, dv], P(l, y + dy / 2.), P(r, y + dy / 2.), P(r, y - dy / 2.), P(l, y - dy / 2.));
        }
    };
    // Keep the emissive dots on the outer coating. The glass shader
    // attenuates a second layer of lit text inside the windshield.
    card(PLACARD.service, INK, -0.979, b + 2.158, 0.435, 0.178, 0.004);
    card(PLACARD.destination, INK, -0.149, b + 2.158, 1.12, 0.216, 0.004);
    let number = if rear { PLACARD.tail_number } else { PLACARD.number };
    // The tail region is shorter in the atlas, with proportionally smaller
    // type. Keep the stamped numerals the same physical size at both ends.
    card(number, GLYPH, -0.898, b + 0.025, 0.416 * PLACARD.number[3] / number[3], 0.121, 0.009);
    gear(m, f);
}
