//! Ten shared, vertex-coloured rider meshes, each with a seated counterpart.
//! Extend both poses in lockstep. The sit morph relies on vertex order.
#[path = "../props/people/mod.rs"]
mod details;
use super::ease;
use super::figure::{Figure, Point, Sample};
use crate::geom::{Geometry, lerp as mix};
use crate::js::sign;
use seoul_math::{cos, exp, pow, sin};
use std::f64::consts::PI;
use std::sync::{Arc, OnceLock};

const CLOTHES: [u32; 10] =
    [0x303342, 0xb1a392, 0x637887, 0x272729, 0x792938, 0xebe2ce, 0x36433c, 0x353941, 0x605e55, 0x693f59];
const JEANS: [u32; 10] =
    [0x303039, 0x2e405c, 0x26252c, 0x252830, 0x484445, 0x505560, 0x4a5f78, 0x282832, 0x36353b, 0x3a2e38];
const SKIN: [u32; 10] =
    [0xbf876b, 0xe3b295, 0xdbab8f, 0xab7359, 0xe4b698, 0xd59d7f, 0xb98469, 0xf0c0a1, 0xc68e73, 0xd69f87];
const HAIR: [u32; 10] =
    [0x211d1c, 0x402b25, 0x18181e, 0x312522, 0x201b20, 0x50372f, 0x555053, 0x302323, 0xbcbab4, 0x918c8b];
const BLACK: u32 = 0x18171d;
const TAU: f64 = 2. * PI;

static MODELS: [[OnceLock<Arc<Geometry>>; 2]; 10] = [const { [const { OnceLock::new() }; 2] }; 10];
/// The shared model of an outfit, built on first use. The upright one has
/// four morph targets, in the order of the weights in `Crowd::add`.
pub fn commuter(id: usize, sitting: bool) -> Arc<Geometry> {
    let build = || {
        let mut out = dress(id, sitting).build();
        if !sitting {
            out.morphs = sway(&out, &commuter(id, true)).into();
            out.morphs_relative = true;
        }
        Arc::new(out.bound())
    };
    MODELS[id][sitting as usize].get_or_init(build).clone()
}

/// Local origin at the floor, looking along +Z. Cross-sections keep jacket
/// shoulders, hips and knees distinct in profile.
fn dress(id: usize, sitting: bool) -> Figure {
    let mut parts = Figure::default();
    let idf = id as f64;
    let (jacket, trousers, face) = (CLOTHES[id], JEANS[id], SKIN[id]);
    let senior = id >= 8;
    let hair = HAIR[id];
    let hip = if sitting { 0.528 } else { 0.893 };
    let lean = if senior {
        0.121
    } else if sitting {
        0.036 + (id % 4) as f64 * 0.025
    } else {
        [0.012, 0.034, 0.048, 0.022, -0.006, 0.01, 0.041, 0.025][id]
    };
    let phone = !senior && id % 4 != 0 && id != 5;
    let head = hip + 0.685;
    let z = lean + (if phone { 0.074 } else { 0.012 });
    // Fitted outerwear, collar, seam, scarf.
    let cut = [1., 0.91, 0.98, 1.03, 0.93, 0.96, 1., 0.9, 1.04, 0.98][id];
    let waist = [0.95, 0.91, 1.02, 0.9, 0.93, 1.08, 0.99, 0.87, 1.08, 1.03][id];
    let short = matches!(id, 3 | 7);
    let lapel = id == 0 || id == 1 || id == 4 || senior;
    let hem = if lapel {
        -0.075
    } else if short {
        -0.02
    } else {
        0.018
    };
    let coat: [[f64; 5]; 13] = [
        [hem, 0.154, 0.098, 0.48, 0.],
        [hem + 0.009, 0.184, 0.131, 0.82, 0.],
        [hem + 0.03, 0.18, 0.128, 1., 0.],
        [0.098, 0.175, 0.136, 0.91, 0.02],
        [0.125, 0.17, 0.121, 0.54, 0.023],
        [0.146, 0.171, 0.132, 1.05, 0.025],
        [0.207, 0.16, 0.123, 0.76, -0.015],
        [0.254, 0.16, 0.124, 0.98, -0.02],
        [0.387, 0.182, 0.133, 1., 0.],
        [0.457, 0.19, 0.11, 0.95, 0.],
        [0.5, 0.176, 0.091, 1.04, 0.],
        [0.535, 0.083, 0.069, 0.68, 0.],
        [0.546, 0.044, 0.042, 0.4, 0.],
    ];
    let torso = |row: usize, a: f64, extra: f64| -> Sample {
        let [h, w, d, k, fold] = coat[row];
        let (u, v) = (sin(a), cos(a));
        let y = h + fold * sin(a * 2. + idf) + 0.009 * u * (if id % 2 == 1 { 1. } else { -1. });
        let drape = sin(a * 8. + idf + y * 3.) * 0.004;
        let size = 1. + (waist - 1.) * exp(-pow((h - 0.17) / 0.18, 2.));
        [
            w * cut * size * u,
            hip + y,
            (d * size + drape + extra) * v + lean * y * 2.,
            k * (0.9 + 19. * drape - 0.18 * u * u),
        ]
    };
    parts.surface(jacket, coat.len(), 24, true, |r, n| torso(r, TAU * n as f64 / 24., 0.));
    // Vary the opening and underlayer independently of the outer fabric.
    let lining =
        [0xa5b2bd, 0x51433c, 0xd2cbbb, 0x494b50, 0xc9b599, 0x716a61, 0xb7b09b, 0x25262b, 0x484840, 0xdbcdb3][id];
    let opening = [0.26, 0.11, 0.32, 0.5, 0.19, 0.44, 0.36, 0.5, 0.3, 0.22][id];
    let half = |r: usize| f64::max(0.016, (coat[r][0] - opening) * 1.72);
    parts.surface(lining, coat.len(), 7, false, |r, n| {
        let [x, y, z, k] = torso(r, (n as f64 - 3.) * half(r) / 3., 0.005);
        [x, y, z, k * (if n == 0 || n == 6 { 0.48 } else { 0.94 })]
    });
    if lapel {
        for s in [-1., 1.] {
            parts.surface(jacket, 5, 3, false, |r, n| {
                let a = half(7 + r) - 0.012;
                let width = [0.02, 0.16, 0.34, 0.16, 0.35][r];
                let n_ = n as f64;
                let [x, y, z, _] = torso(7 + r, s * a + (if s == 1. { n_ } else { 2. - n_ }) * s * width / 2., 0.009);
                [x, y, z, if n == 1 { 1.34 } else { 0.87 }]
            });
        }
    }
    details::closure(&mut parts, id, lapel, jacket, torso);
    parts.limb(face, [0., hip + 0.49, lean], [0., head - 0.04, z], 0.054, 0.047);
    parts.fabric(
        if lapel { jacket } else { 0x363339 },
        [0., hip + 0.51, lean],
        [0., hip + 0.562, lean],
        &[[0., 0.08, 0.65, 0.], [0.88, 0.073, 1., 0.], [1., 0.051, 0.56, 0.]],
    );
    if id == 9 {
        parts.oval(0xd2c3a5, [0., hip + 0.508, lean + 0.022], 0.235, 0.114, 0.213, 0.);
    }
    // A flat woven strap follows the coat around the shoulder and across
    // the chest. Keep the bag in both poses for the stand-to-sit morph.
    let bag = id == 4 || id == 9;
    if bag || id == 2 {
        let leather = if id == 9 { 0x6a5147 } else { 0x342d2c };
        parts.surface(leather, 9, 3, false, |r, n| {
            let (row, a) = (r + 3, 0.88 - 1.8 * r as f64 / 8.);
            let [x, y, z, _] = torso(row, a + (n as f64 - 1.) * 0.105, 0.018);
            [x, y, z, if n == 1 { 1.2 } else { 0.58 }]
        });
        if bag {
            let depth = if sitting { 0.242 } else { 0.193 };
            parts.surface(leather, 6, 12, true, |r, n| {
                let a = TAU * n as f64 / 12.;
                let (u, v) = (sin(a), cos(a));
                let radius = [0.1, 0.92, 1., 0.98, 0.88, 0.05][r];
                [
                    0.017 + 0.147 * radius * u,
                    hip + [0.04, 0.046, 0.071, 0.158, 0.183, 0.188][r],
                    depth + 0.066 * radius * v * (1. + 0.48 * u * u),
                    [0.36, 0.5, 0.9, 1., 0.66, 0.56][r],
                ]
            });
            parts.panel(0x917956, [0.017, hip + 0.134, depth + 0.065], 0.039, 0.019, 0.007, 0.);
        }
    }
    // Keep the gaze pivot's index range explicit: a high collar isn't hair,
    // and long hair below the shoulders still needs to turn with the face.
    let first = parts.vertices();
    let mask = id == 1 || id == 5;
    let glasses = id == 2 || id == 5 || id == 6 || senior;
    // Dimensions in mm. Taper the lower face independently of the temples.
    let jaw = [5., -4., -1., 3., -6., 1., 4., -3., 6., 2.][id];
    let chin = [-4., 1., 4., -2., 5., 0., -1., 3., -3., 2.][id];
    let eye_span = [32., 30., 31., 33., 31., 32., 30., 33., 32., 31.][id];
    let profile: [[f64; 6]; 16] = [
        [-112., 9., 68., 54., 0., 0.55],
        [-105., 29., 82., 21., 0., 0.79],
        [-88., 48., 86., -5., 0., 0.94],
        [-73., 57., 86., -39., 0., 0.92],
        [-62., 62., 90., -54., 0., 0.95],
        [-48., 68., 91., -70., 2., 0.95],
        [-41., 70., 91., -78., 10., 0.96],
        [-35., 72., 92., -84., 19., 0.99],
        [-28., 74., 93., -89., 14., 1.],
        [-17., 76., 94., -94., 8., 0.99],
        [-7., 77., 93., -98., 7., 0.97],
        [6., 78., 96., -101., 4., 0.98],
        [31., 78., 94., -100., 0., 1.],
        [65., 69., 82., -82., 0., 0.92],
        [97., 39., 50., -49., 0., 0.75],
        [112., 8., 10., -13., 0., 0.6],
    ];
    let angles = [0., 0.085, 0.18, 0.3, 0.44, 0.59, 0.78, 1., 1.32, 1.63, 2., 2.4, 2.78];
    let arc: Vec<f64> = angles.iter().copied().chain([PI]).chain(angles[1..].iter().rev().map(|a| TAU - a)).collect();
    let mut warmth = vec![];
    let mut skull = parts.surface(face, profile.len(), arc.len(), true, |r, n| {
        let [h, w, f, b, nose, k] = profile[r];
        let a = arc[n];
        let (u, v) = (sin(a), cos(a));
        let taper = ease((-h - 24.) / 64.);
        let x = u * (w + jaw * taper);
        // Local falloff avoids painting horizontal stripes around the head.
        let spot = |cx: f64, cy: f64, rx: f64, ry: f64| {
            if v <= 0. { 0. } else { exp(-(pow((x.abs() - cx) / rx, 2.) + pow((h - cy) / ry, 2.))) }
        };
        let (cheek, socket) = (spot(43., -30., 24., 19.), spot(eye_span, -7., 20., 10.));
        let bridge = nose * spot(0., h, 10., 1.) * (if mask { 0.62 } else { 1. });
        let (alar, shadow) = (spot(12., -39., 6., 6.), spot(7., -43., 11., 4.));
        let depth =
            (f + b) / 2. + v * (f - b) / 2. + bridge + 7. * alar + (if mask { -1. } else { 4. }) * cheek - 4. * socket;
        warmth.push(cheek + 0.6 * alar + 0.48 * spot(0., -35., 11., 7.) + 0.32 * spot(0., -62., 24., 10.));
        let occlusion =
            0.16 * socket + 0.31 * shadow + 0.13 * spot(0., -72., 19., 5.) + 0.09 * spot(51., 12., 21., 20.);
        [x * 0.001, head + (h + chin * taper) * 0.001, z + depth * 0.001, k * (1. - 0.14 * u * u - occlusion)]
    });
    for (i, w) in warmth.iter().enumerate() {
        skull.tint(i, [1. + 0.055 * w, 1. - 0.17 * w, 1. - 0.12 * w]);
    }
    // Sweep from a parted, scalloped hairline over the crown to the nape.
    // Part, fringe height, nape, crown, lateral fullness and curl (mm).
    let [parting, fringe, nape, crown, full, curl]: [f64; 6] = [
        [0.51, 50., -46., 124., 86., 2.],
        [-0.33, 54., -154., 129., 96., 4.],
        [0.59, 37., -58., 138., 91., 3.],
        [-0.46, 28., -38., 122., 86., 4.],
        [0.12, 65., -224., 127., 92., 2.],
        [-0.61, 40., -84., 134., 98., 6.],
        [0.36, 56., -50., 123., 87., 2.],
        [-0.28, 47., -192., 135., 99., 6.],
        [0.6, 83., -48., 118., 85., 2.],
        [-0.19, 62., -61., 124., 90., 3.],
    ][id];
    let cap = |r: usize, a: f64| -> Sample {
        let rf = r as f64;
        let (u, v, t) = (sin(a), cos(a), f64::max(0., rf - 1.) / 11.);
        let sweep = a + parting * t * 1.6 + 0.06 * sin(t * 8. + idf);
        let lock = sin(9. * sweep + idf) + 0.55 * sin(17. * sweep);
        let split = exp(-52. * pow(u - parting, 2.)) * f64::max(0., v);
        let front = fringe + 19. * split - 23. * u * u + 22. * parting * u;
        let crop = if nape > -65. { f64::max(0., 1. - v.abs() * 2.) * 35. } else { 0. };
        let border = mix(nape + v * 24. + crop, front, ease((v - 0.23) / 0.47)) + curl * lock;
        // Keep crown rows level even on shoulder-length styles. Turn the
        // first ring inward so the fringe casts a dark edge, not a paper cut.
        let base = f64::max(28., border + 9.);
        let h = if r < 2 {
            border
        } else if r < 5 {
            mix(border, base, (rf - 1.) / 4.)
        } else {
            base + (crown - base) * sin((rf - 5.) * PI / 14.)
        };
        let radius = f64::max(0.00001, 1. - pow(f64::max(0., h - 20.) / (crown - 20.), 2.)).sqrt();
        let (fall, lift) = (ease(-h / 160.), sin(t * PI));
        let volume = radius
            * (1. - 0.055 * split + 0.008 * curl * lock + 0.045 * lift * sin(a * 3. + idf))
            * (if r == 0 { 0.76 } else { 1. });
        let x = u * (full + fall * curl * sin(h * 0.055 + idf)) * volume - parting * 23. * t * t;
        let d = v * (112. + curl + 5. * lift) * volume - 28. * fall;
        [
            x * 0.001,
            head + h * 0.001,
            z + d * 0.001,
            (0.72 + 0.22 * lock + 0.37 * lift - 0.26 * split)
                * (if r == 0 {
                    0.36
                } else if r == 1 {
                    0.74
                } else {
                    1.
                }),
        ]
    };
    parts.surface(hair, 13, 48, true, |r, n| cap(r, TAU * n as f64 / 48.));
    details::fringe(&mut parts, hair, id, nape, parting, cap);
    // The back of the cut is visible past the neck on the longer styles.
    if nape < -120. {
        parts.surface(hair, 4, 17, false, |r, n| {
            let a = (n as f64 - 8.) * 0.21;
            let h = (nape - 17. + curl * sin(7. * a)) * (1. - r as f64 / 3.);
            [0.082 * sin(a), head + h * 0.001, z - 0.091 * cos(a) - 0.018, 0.37 + 0.13 * sin(9. * a)]
        });
    }
    if id == 9 {
        parts.oval(hair, [0., head + 0.037, z - 0.113], 0.103, 0.099, 0.105, 0.);
    }
    if mask {
        // Pleated mask wrapped under the jaw and tied behind the ears.
        parts.surface(0xe5e6e5, 5, 11, false, |row, col| {
            let h = [-0.108, -0.087, -0.062, -0.039, -0.017][row];
            let (u, row_) = ((col as f64 - 5.) / 5., row as f64);
            let lift = u.abs();
            [
                u * 0.076,
                head + h + (0.046 - row_ * 0.015) * lift,
                z + [0.058, 0.09, 0.103, 0.107, 0.107][row] - (0.048 + row_ * 0.007) * pow(lift, 1.65),
                1.,
            ]
        });
        for s in [-1., 1.] {
            for y in [-0.062, -0.032] {
                parts.limb(
                    0xf3eee8,
                    [s * 0.075, head + y, z + 0.03],
                    [s * 0.085, head - 0.009, z - 0.011],
                    0.0015,
                    0.0015,
                );
            }
        }
    } else {
        let width = [23., 21., 22., 24., 20., 21., 23., 22., 24., 21.][id];
        parts.surface(if id % 3 == 1 { 0xad5958 } else { 0x985c51 }, 5, 11, false, |r, n| {
            let u = (n as f64 - 5.) / 5.;
            let k = 1. - u * u;
            let bow = 1.7 * exp(-pow(u.abs() - 0.29, 2.) / 0.03);
            let y = -63. + chin * 0.43 + ((id % 3) as f64 - 1.) * 1.5 * u * u + k * [-5., -1., 0., 1., 4. + bow][r];
            [
                u * width * 0.001,
                head + y * 0.001,
                z + 0.0915 - 0.006 * u * u + k * [0., 0.002, 0.001, 0.002, 0.][r],
                [0.93, 1.13, 0.25, 0.5, 0.81][r],
            ]
        });
        for s in [-1., 1.] {
            parts.oval(0x673e37, [s * 0.009, head - 0.041, z + 0.101], 0.006, 0.003, 0.005, 0.);
        }
    }
    if glasses {
        parts.limb(BLACK, [-0.011, head, z + 0.104], [0.011, head, z + 0.104], 0.002, 0.002);
    }
    for s in [-1., 1.] {
        if nape < -70. {
            // These cuts fall over the ears. A modelled rim or a bud would
            // come through the hair.
            parts.oval(face, [s * 0.077, head - 0.019, z + 0.004], 0.024, 0.055, 0.03, -0.18);
        } else {
            details::ear(&mut parts, face, s, head, z, matches!(id, 2 | 3));
        }
        let (eye_y, eye_x) = (head - 0.008, s * eye_span * 0.001);
        let tilt = [1., 2., 0., 1.5, 2., 0.5, 0., 1., -1., -0.5][id] * 0.001;
        let opening = if senior {
            0.003
        } else if phone {
            0.0033
        } else {
            0.0042
        };
        // The iris follows the lid aperture rather than protruding as a ball.
        let mut eye = parts.surface(0xeadcd1, 4, 13, false, |r, n| {
            let u = (n as f64 - 6.) / 6.;
            let x = eye_x + u * 0.014;
            [
                x,
                eye_y + tilt * s * u + [-0.78, -0.2, 0.6, 1.][r] * opening * (1. - u * u),
                z + 0.092 - 7.8 * x * x - 0.001 * u * u,
                [0.58, 0.85, 0.76, 0.39][r],
            ]
        });
        for r in 0..4 {
            for n in 4..=8 {
                let k = if r == 0 {
                    1.5
                } else if r == 1 && n == 5 {
                    4.
                } else {
                    1.
                };
                eye.paint(r * 13 + n, [0.021 * k, 0.014 * k, 0.012 * k]);
            }
        }
        details::lower_lid(&mut parts, face, [eye_x, eye_y, z], opening, tilt * s);
        for brow in [false, true] {
            let c = if !brow {
                0x382526
            } else if senior {
                0x66554b
            } else {
                0x45302a
            };
            parts.surface(c, 2, 13, false, |r, n| {
                let u = (n as f64 - 6.) / 6.;
                let x = eye_x + u * (if brow { 0.02 } else { 0.014 });
                let y = if brow {
                    0.015 + (id % 3) as f64 * 0.0015 + 0.004 * (1. - u * u) + s * u * tilt
                } else {
                    opening * (1. - u * u) + s * u * tilt
                };
                [
                    x,
                    eye_y + y + r as f64 * (if brow { 0.005 } else { 0.0016 }) * (1. - 0.75 * u * u),
                    z + (if brow { 0.098 } else { 0.0925 }) - 7.8 * x * x - 0.001 * u * u,
                    0.81 + 0.32 * u * u,
                ]
            });
        }
        if senior {
            parts.oval(0xaa735d, [s * 0.044, head - 0.025, z + 0.081], 0.032, 0.002, 0.004, 0.);
            if id == 8 {
                parts.oval(hair, [s * 0.016, head - 0.052, z + 0.091], 0.035, 0.011, 0.013, 0.);
            }
        }
        if glasses {
            parts.rim(if id == 6 { 0x938669 } else { BLACK }).scale(1.1, 0.81, 1.).rotate_y(s * 0.22).translate(
                s * 0.036,
                head - 0.007,
                z + 0.099,
            );
            parts.limb(BLACK, [s * 0.063, head, z + 0.092], [s * 0.084, head + 0.006, z], 0.002, 0.002);
        }
    }
    parts
        .from(first)
        .translate(0., -head, -z)
        .rotate_x(if phone {
            0.37
        } else if senior {
            0.12
        } else {
            0.034
        })
        .rotate_y([-0.21, 0.08, -0.1, 0.025, 0.29, -0.05, 0.06, 0.14, -0.13, 0.16][id])
        .translate(0., head, z);
    let phone_x = [0., -0.025, 0.032, 0.002, 0., 0., -0.046, 0.018, 0., 0.][id];
    let phone_y = hip + [0., 0.256, 0.344, 0.226, 0., 0., 0.285, 0.313, 0., 0.][id];
    for s in [-1., 1.] {
        let grip = phone
            && match id {
                6 => s < 0.,
                2 => s > 0.,
                _ => true,
            };
        let a: Point = [s * 0.154 * cut, hip + 0.443, lean];
        let b: Point = [
            s * (if sitting { 0.166 } else { 0.192 }),
            hip + 0.174 + s * 0.014,
            lean + (if grip {
                0.082
            } else if bag {
                0.07
            } else {
                0.02
            }),
        ];
        let rest: Point = if bag {
            [s * 0.066, hip + 0.208 + s * 0.009, (if sitting { 0.204 } else { 0.254 }) + s * 0.015]
        } else if id == 5 && sitting {
            [s * 0.034, hip + 0.111, 0.231 + s * 0.022]
        } else if sitting {
            [s * 0.084, hip + 0.095, 0.282 + s * 0.025]
        } else {
            [s * 0.198, hip - 0.066, 0.083 + s * 0.03]
        };
        let c: Point = if grip { [phone_x + s * 0.05, phone_y - 0.029 + s * 0.007, lean + 0.259] } else { rest };
        if short {
            details::sleeves(&mut parts, face, jacket, a, b, c);
        } else {
            parts.fabric(
                jacket,
                b,
                a,
                &[
                    [-0.1, 0.032, 0.54, 0.],
                    [0., 0.055, 0.78, 0.],
                    [0.08, 0.059, 1., 0.01],
                    [0.14, 0.051, 0.48, 0.014],
                    [0.19, 0.057, 0.94, 0.014],
                    [0.4, 0.059, 0.85, 0.],
                    [0.85, 0.068, 1., 0.],
                    [1., 0.066, 1.1, 0.],
                    [1.15, 0.056, 1., 0.],
                    [1.22, 0.02, 0.89, 0.],
                ],
            );
            parts.fabric(
                lining,
                c,
                b,
                &[[0., 0.014, 0.26, 0.], [0., 0.038, 0.42, 0.], [0.02, 0.041, 0.83, 0.], [0.13, 0.042, 0.7, 0.]],
            );
            parts.fabric(
                jacket,
                c,
                b,
                &[
                    [0.13, 0.042, 0.48, 0.],
                    [0.16, 0.047, 1., 0.],
                    [0.56, 0.054, 0.91, 0.],
                    [0.69, 0.05, 0.52, -0.018],
                    [0.77, 0.059, 1., -0.014],
                    [0.87, 0.054, 0.65, 0.006],
                    [0.96, 0.058, 0.95, 0.],
                    [1.14, 0.035, 0.62, 0.],
                    [1.18, 0.004, 0.4, 0.],
                ],
            );
        }
        details::hand(&mut parts, face, c, s, grip, sitting || bag);
        let four = (id % 4) as f64;
        let knee: Point = [s * (0.081 + 0.008 * four), 0.491, if sitting { 0.374 } else { 0.037 }];
        let foot: Point =
            [s * (0.086 + 0.013 * four), 0.118, if sitting { 0.328 + s * 0.049 } else { 0.026 * s * (id % 3) as f64 }];
        parts.fabric(
            trousers,
            knee,
            [s * 0.084, hip, 0.],
            &[
                [-0.16, 0.031, 0.45, 0.],
                [-0.1, 0.066, 0.75, 0.],
                [0., 0.075, 1., 0.],
                [0.09, 0.069, 0.58, 0.014],
                [0.15, 0.076, 0.91, 0.012],
                [0.58, 0.086, 0.9, 0.],
                [0.94, 0.096, 0.62, 0.],
                [1.18, 0.081, 0.48, 0.],
            ],
        );
        // A creased trouser, wide denim and a cuffed jogger have different
        // drape at the ankle. Keep the same knee and shoe anchor in every cut.
        let leg_fit = [0.91, 0.96, 1.07, 0.88, 0.87, 1.09, 1.01, 1.12, 0.98, 1.06][id];
        let cuff = if short { 0.76 } else { leg_fit };
        parts.fabric(
            trousers,
            foot,
            knee,
            &[
                [-0.09, 0.043 * cuff, 0.4, 0.],
                [-0.08, 0.062 * cuff, 0.87, 0.],
                [-0.055, 0.062 * cuff, 1., 0.],
                [-0.052, 0.06 * cuff, 0.55, 0.],
                [0.025, 0.058 * leg_fit, 0.68, 0.016],
                [0.073, 0.064 * leg_fit, 0.95, 0.018],
                [0.17, 0.054 * leg_fit, 0.66, -0.018],
                [0.52, 0.064 * leg_fit, 0.89, 0.],
                [0.82, 0.066 * leg_fit, 0.94, 0.],
                [0.87, 0.061, 0.55, 0.014],
                [0.93, 0.073, 0.96, 0.01],
                [1., 0.074, 1., 0.],
                [1.14, 0.052, 0.83, 0.],
                [1.19, 0.012, 0.59, 0.],
            ],
        );
        // Shape the vamp down towards the toe, with a separate flat outsole.
        let trainer = id == 2 || id == 3 || id == 5 || id == 7;
        let shoe = if trainer {
            if id == 3 { 0xd6d4cd } else { 0x444953 }
        } else if id % 2 == 1 {
            0x493633
        } else {
            0x24232a
        };
        let welt = [0.031, 0.059, 0.132, 0.053, 0.94];
        let mut footwear = |color: u32, rings: &[[f64; 5]]| {
            parts
                .surface(color, rings.len(), 12, true, |r, n| {
                    let [h, w, d, offset, k] = rings[r];
                    let a = TAU * n as f64 / 12.;
                    let v = cos(a);
                    [w * sin(a) * (1. + 0.15 * v), h, offset + d * v, k * (1. - 0.13 * v * v)]
                })
                .rotate_y(s * (0.06 + 0.035 * four))
                .translate(foot[0], 0., foot[2]);
        };
        footwear(
            if trainer { 0xbebbb1 } else { 0x302e2c },
            &[
                [0.003, 0.002, 0.004, 0.05, 0.33],
                [0.003, 0.057, 0.128, 0.053, 0.46],
                [0.013, 0.06, 0.133, 0.053, 0.82],
                welt,
            ],
        );
        footwear(
            shoe,
            &[
                welt,
                [0.052, 0.058, 0.129, 0.052, 0.72],
                [0.076, 0.055, 0.114, 0.041, 1.],
                [0.094, 0.056, 0.083, 0.012, 0.83],
                [0.128, 0.053, 0.059, 0., 0.69],
                [0.128, 0.017, 0.02, 0., 0.38],
            ],
        );
        if trainer {
            details::trainers(&mut parts, id, foot, s * (0.06 + 0.035 * four));
        }
    }
    if phone {
        parts.panel(BLACK, [phone_x, phone_y, lean + 0.27], 0.078, 0.155, 0.013, 0.49);
        parts.panel(0x96adb7, [phone_x, phone_y, lean + 0.262], 0.072, 0.14, 0.002, 0.49);
    }
    if !sitting && matches!(id, 1 | 3 | 5 | 7) {
        details::backpack(&mut parts, id, hip, lean, torso);
    }
    parts
}

/// Opposing strides, a small lift of the trailing left or right shoe, and
/// sitting down. Weights keep people out of step without further models.
fn sway(stand: &Geometry, seat: &Geometry) -> [Vec<[f32; 3]>; 4] {
    let hip = 0.893;
    let mut out = [0; 4].map(|_| vec![[0f32; 3]; stand.vertices.len()]);
    let [stride, left, right, sit] = &mut out;
    for (i, v) in stand.vertices.iter().enumerate() {
        let p = v.position.map(f64::from);
        let leg = f64::max(0., 1. - p[1] / hip);
        stride[i][2] = (sign(p[0]) * 0.25 * leg) as f32;
        let lift = if p[0] < 0. { &mut *left } else { &mut *right };
        lift[i][1] = (0.07 * leg) as f32;
        // Both poses share vertex order up to the standing rider's
        // backpack, which folds against the coat.
        let at = seat.vertices.get(i).map_or([0., 0.68, -0.08], |q| q.position.map(f64::from));
        sit[i] = std::array::from_fn(|k| (at[k] - p[k]) as f32);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_outfits_are_finite_in_both_poses() {
        for id in 0..MODELS.len() {
            for sitting in [false, true] {
                let mesh = commuter(id, sitting);
                assert!(Arc::ptr_eq(&mesh, &commuter(id, sitting)));
                assert!(mesh.has.color && mesh.has.normal && mesh.sphere.is_some());
                assert_eq!(mesh.indices.len() % 3, 0);
                assert!(mesh.indices.iter().all(|&i| (i as usize) < mesh.vertices.len()));
                let mut top = 0_f32;
                let mut bottom = f32::MAX;
                for v in &mesh.vertices {
                    let [x, y, z] = v.position;
                    assert!(x.abs() < 0.36 && z.abs() < 0.65, "outfit {id} position {:?}", v.position);
                    assert!(y.is_finite() && v.normal.iter().all(|n| n.is_finite()));
                    assert!(v.color.iter().all(|&c| c >= 0. && c.is_finite()));
                    top = top.max(y);
                    bottom = bottom.min(y);
                }
                assert!((0.0..0.005).contains(&bottom));
                let expected = if sitting { 1.25..1.4 } else { 1.61..1.78 };
                assert!(expected.contains(&top), "outfit {id}, sitting={sitting}, height={top}");
                eprintln!("outfit={id} sitting={sitting} triangles={}", mesh.triangles());
            }
        }
    }

    #[test]
    fn sitting_morph_preserves_correspondence_even_for_short_sleeves() {
        for id in 0..MODELS.len() {
            let stand = commuter(id, false);
            let seat = commuter(id, true);
            assert_eq!(stand.morphs.len(), 4);
            assert!(stand.morphs_relative && seat.morphs.is_empty());
            assert_eq!(&stand.indices[..seat.indices.len()], &seat.indices);
            assert_eq!(stand.vertices.len() > seat.vertices.len(), matches!(id, 1 | 3 | 5 | 7));
            for morph in &stand.morphs {
                assert_eq!(morph.len(), stand.vertices.len());
                assert!(morph.iter().flatten().all(|v| v.is_finite()));
            }
            for (i, v) in seat.vertices.iter().enumerate() {
                for k in 0..3 {
                    let end = stand.vertices[i].position[k] + stand.morphs[3][i][k];
                    assert!((v.position[k] - end).abs() < 1e-6, "outfit {id} vertex {i}");
                }
            }
        }
    }
}
