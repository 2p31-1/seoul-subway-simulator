//! src/train/automated.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::printing::PLACARD;
use crate::train::shell::CarSpace;
use crate::train::util::*;

pub fn open_end(code: &str) -> bool {
    code == "Kj" || code == "Kn" || code == "Kk"
}

// Proportions estimated from photographs, using the existing body envelope.
// A10 / A14 https://2427junction.com/61a-8u101.jpg
// https://upload.wikimedia.org/wikipedia/commons/3/32/Uijeongbu_ULine_VAL208.jpg
// 105 https://upload.wikimedia.org/wikipedia/commons/8/87/Yongin_Everline_Innovia_ART_Railcar.jpg
// 103 https://cdn.incheonilbo.com/news/photo/202402/1233914_539905_718.jpg
// https://www.sillimlrt.com/kr/img/sub04/sub040301_img01.jpg
// https://mediahub.seoul.go.kr/uploads/mediahub/2023/02/PcKHOxKYUBnIqTkeMSgEYfTskhUzLQec.png
pub const SILLIM_BLUE: f64 = rgb(0x344963);

const EVER_BLUE: f64 = rgb(0x195ca6);

const VAL_GREEN: f64 = rgb(0x67b547);

/// The roof of a VAL 208 comes down to the nose over this length.
pub const VAL_BROW: f64 = 1.15;
/// The green line of the U Line widens towards the nose and bends upwards.
/// Lower and upper edge by the distance from the tip, read from B06:
/// https://2427junction.com/61a-8u103.jpg
fn val_sweep(z: f64) -> UV {
    let q = clamp((1.45 - z) / 1.4, 0., 1.);
    [1.19 + 0.27 * js::pow(q, 2.2), 1.261 + 0.78 * js::pow(q, 3.2)]
}
/// The nose leans back by 0.7 m between the lip and the roof.
fn val_rake(y: f64) -> f64 {
    if y < 1.04 { 0.25 * js::pow((1.04 - y) / 0.285, 2.) } else { 0.74 * js::pow((y - 1.04) / 1.91, 1.8) }
}

// Each half of the lower roundel is painted on its sliding door. The crown
// above the lintel stays fixed. No paint crosses a window or the centre seal.
pub fn sillim_door(m: &CoachMesh, f: &TrainSpec, x: f64, z: f64, d: f64) {
    let wall = side_at(x + js::sign(x) * 0.004);
    let edge = side_at(x + js::sign(x) * 0.006);
    let r = f.door_width / 2. - 0.006;
    let point = |t: f64| z + d * (0.006 + (r - 0.006) * t);
    let bottom = |t: f64| f.floor + 0.625 - 0.446 * js::sqrt(1. - t * t);
    m.patch(PAINT, f.body, &(|u: f64, v: f64| wall(point(u), mix(f.floor + 0.012, bottom(u), v))), 14., 1.);
    m.patch(PAINT, rgb(0x4c78aa), &(|u: f64, v: f64| edge(point(u), bottom(u) + 0.056 + 0.048 * v)), 14., 1.);
}

pub fn automated_bay(m: &CoachMesh, f: &TrainSpec, x: f64, a: f64, b: f64, j: f64, reverse: bool) {
    let side = js::sign(x);
    let S = side_at(x + side * 0.007);
    let mid = (a + b) / 2.;
    if f.code == "Kj" {
        let lead = j == 0.;
        if lead {
            let nose = -f.length / 2.;
            let end = js::min(b, nose + 1.45);
            m.patch(PAINT, VAL_GREEN, &(|u: f64, v: f64| {
                let z = mix(a, end, u);
                let [lo, hi] = val_sweep(z - nose);
                S(z, mix(lo, hi, v))
            }), 6., 1.);
            m.sheet(PAINT, VAL_GREEN, &S, end, 1.19, b, 1.261, None);
            m.sticker(DARK_GLYPH, if reverse { PLACARD.service } else { PLACARD.number }, &S, nose + 0.63, 2.2, -side * 0.301, 0.19);
            m.sticker(INK, PLACARD.operator, &S, nose + 0.47, 1.155, -side * 0.34, 0.098);
            // Joint with the nose, and the hatch over the wheel.
            let line = side_at(x + side * 0.008);
            m.sheet(RUBBER, rgb(0x23282c), &line, a - 0.007, 0.755, a + 0.007, 3.23, None);
            m.sheet(RUBBER, rgb(0x5a6064), &line, a + 0.45, 0.755, a + 0.456, 1.17, None);
        } else {
            m.sheet(PAINT, VAL_GREEN, &S, a, 1.19, b, 1.261, None);
        }
    } else if f.code == "Kk" && j != 1. {
        let dir = if j == 0. { 1. } else { -1. };
        let start = if dir > 0. { a } else { b };
        m.fill(PAINT, EVER_BLUE, &S, &[[start, 2.391], [start + dir * 0.42, 3.156], [start, 3.156]]);
        m.sticker(DARK_GLYPH, PLACARD.operator, &S, mid, 1.457, -side * 1.957, 0.304);
        m.sticker(DARK_GLYPH, PLACARD.service, &S, start + dir * 0.564, 2.942, -side * 0.234, 0.123);
        m.rod(TRIM, rgb(0x303239), [x, 2.71, start + dir * 0.497], S(start + dir * 0.497, 2.71), 0.058, 12., 0.058, true);
        m.rod(PAINT, rgb(0x942121), S(start + dir * 0.497, 2.71), side_at(x + side * 0.012)(start + dir * 0.497, 2.71), 0.044, 12., 0.044, true);
    } else if f.code == "Kn" {
        m.sheet(PAINT, f.body, &S, a, f.floor - 0.225, b, f.floor + 0.382, None);
        m.sheet(PAINT, rgb(0x5083b8), &S, a, f.floor + 0.548, b, f.floor + 0.584, None);
        m.sheet(PAINT, f.body, &S, a, 2.948, b, f.height - 0.251, None);
    }
}

// End elevations sampled from VAL 208, K-AGT and ART Mk II photographs.
// Each section gives the height, outer mask, inner gasket and open glass
// half-widths. Each width is relative to the local body, not a shared cab.
// type Row=[number,number,number,number]

const VAL_ROWS: [Rect; 12] = [
    [0.755, 0., 0., 0.],
    [1.12, 0., 0., 0.],
    [1.126, 0.788, 0.788, 0.],
    [1.161, 0.813, 0.813, 0.],
    [1.38, 0.81, 0.81, 0.],
    [1.388, 0.81, 0.81, 0.718],
    [1.422, 0.81, 0.81, 0.746],
    [2.894, 0.773, 0.773, 0.715],
    [2.929, 0.771, 0.771, 0.682],
    [2.936, 0.771, 0.771, 0.],
    [2.964, 0.744, 0.744, 0.],
    [2.971, 0., 0., 0.],
];

const SILLIM_ROWS: [Rect; 21] = [
    [0.755, 0., 0., 0.],
    [1.123, 0., 0., 0.],
    [1.152, 0.194, 0., 0.],
    [1.22, 0.357, 0.239, 0.],
    [1.335, 0.516, 0.421, 0.],
    [1.488, 0.65, 0.568, 0.],
    [1.681, 0.751, 0.675, 0.],
    [1.908, 0.824, 0.738, 0.],
    [1.914, 0.825, 0.74, 0.664],
    [1.945, 0.831, 0.748, 0.704],
    [2.163, 0.869, 0.778, 0.733],
    [2.371, 0.877, 0.789, 0.741],
    [2.596, 0.858, 0.773, 0.72],
    [2.779, 0.819, 0.732, 0.676],
    [2.934, 0.762, 0.666, 0.601],
    [3.052, 0.684, 0.57, 0.506],
    [3.122, 0.609, 0.498, 0.416],
    [3.149, 0.572, 0.442, 0.],
    [3.183, 0.52, 0.36, 0.],
    [3.215, 0.44, 0., 0.],
    [3.249, 0.321, 0., 0.],
];

const EVER_ROWS: [Rect; 17] = [
    [0.755, 0., 0., 0.],
    [1.225, 0., 0., 0.],
    [1.265, 0.398, 0., 0.],
    [1.36, 0.792, 0., 0.],
    [1.628, 0.83, 0., 0.],
    [1.694, 0.848, 0.492, 0.],
    [1.734, 0.854, 0.541, 0.],
    [1.794, 0.868, 0.569, 0.464],
    [1.844, 0.88, 0.577, 0.507],
    [2.115, 1., 0.602, 0.531],
    [2.891, 1., 0.678, 0.594],
    [2.977, 1., 0.678, 0.554],
    [3.031, 1., 0.622, 0.381],
    [3.066, 1., 0.566, 0.],
    [3.113, 1., 0.369, 0.],
    [3.175, 1., 0., 0.],
    [3.351, 1., 0., 0.],
];

// A one-car EverLine has two outward-looking ends on the same rigid car.
// A reversed trailer on either rubber line is rotated by its car parent.
pub fn automated_end(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, trailing: bool, mirror: bool) {
    let val = f.code == "Kj";
    let kn = f.code == "Kn";
    let ever = f.code == "Kk";
    let sign = if mirror { -1. } else { 1. };
    let half = g.half;
    let z = -f.length / 2.;
    let white = f.body;
    let blue = if kn {
        rgb(0x5185cb)
    } else if ever {
        EVER_BLUE
    } else {
        rgb(0x17489f)
    };
    let dark = rgb(0x12181e);
    let red = rgb(0xe53940);
    let S = |depth: f64| {
        move |x: f64, y: f64| {
            let u = js::abs(x) / half;
            let rake = if val { val_rake(y) } else { 0.117 * js::pow(y - 1.78, 2.) };
            let curve = if val { 0.105 * js::pow(u, 6.) } else { 0.183 * js::pow(u, 4.) + 0.075 * u * u };
            if val {
                // Straight sides behind the nose. The brow over the glass meets the roof.
                let lean = js::min(curve + rake * (1. - 0.12 * js::pow(u, 4.)), g.shoulder - z - 0.065 - 0.004);
                return [sign * x, y, sign * (z + 0.065 + lean - depth)];
            }
            [sign * x, y, sign * (z + 0.065 + curve + rake * (1. - 0.64 * js::pow(u, 4.)) - depth)]
        }
    };
    let edge = S(0.);
    let rows: &[Rect] = if val {
        &VAL_ROWS
    } else if kn {
        &SILLIM_ROWS
    } else {
        &EVER_ROWS
    };
    let panel = |a: Rect, b: Rect, j: f64, c: f64, mat: Finish| {
        for d in SIDES {
            let width = |row: Rect, t: f64| mix(row[j as usize], if j == 1. { 1. } else { row[(j - 1.) as usize] }, t);
            if width(a, 0.) == width(a, 1.) && width(b, 0.) == width(b, 1.) {
                continue;
            }
            m.patch(mat, c, &(|u: f64, v: f64| edge(d * half * mix(width(a, u), width(b, u), v), mix(a[0], b[0], v))), 6., 2.);
        }
    };
    for k in js::range(1., rows.len() as f64) {
        let a = rows[(k - 1.) as usize];
        let b = rows[k as usize];
        panel(a, b, 1., white, PAINT);
        panel(a, b, 2., blue, PAINT);
        panel(a, b, 3., dark, RUBBER);
        if js::truthy(a[3]) || js::truthy(b[3]) {
            m.patch(PANE, rgb(0x213645), &(|u: f64, v: f64| edge((2. * u - 1.) * half * mix(a[3], b[3], v), mix(a[0], b[0], v))), 16., 2.);
        }
    }
    let base = f.floor - 0.225;
    let top = rows[rows.len() - 1];
    let join = if mirror { g.back } else { g.shoulder };
    // The crown is low where the roof of the U Line starts.
    let brow = if val { 0.3 } else { 1. };
    let cap = |x: f64| g.eave + brow * (f.height - g.eave) * js::pow(js::max(0., 1. - js::pow(x / half, 2.)), 0.29);
    let last = |x: f64| top[0] + (if kn { 0.033 * js::max(0., 1. - js::pow(x / (half * top[1]), 2.)) } else { 0. });
    let across = |lo: &dyn Fn(f64) -> f64, hi: &dyn Fn(f64) -> f64, c: f64, depth: f64| {
        let face = S(depth);
        m.patch(
            PAINT,
            c,
            &(|u: f64, v: f64| {
                let x = half * js::sin(js::PI * (u - 0.5));
                face(x, mix(lo(x), hi(x), v))
            }),
            32.,
            3.,
        );
    };
    if kn {
        across(&(|_: f64| top[0]), &last, blue, 0.);
    }
    across(&last, &cap, if ever { blue } else { white }, 0.);
    if val {
        across(&(|_: f64| 2.999), &(|_: f64| 3.219), red, 0.008);
        across(&(|_: f64| 1.018), &(|_: f64| 1.089), blue, 0.008);
    }
    for d in SIDES {
        let x = d * half;
        let cheek = |lo: f64, hi: f64, c: f64, off: f64| {
            m.patch(
                PAINT,
                c,
                &(|u: f64, v: f64| {
                    let y = mix(lo, hi, v);
                    [sign * (x + d * off), y, mix(edge(x, y)[2], join, u)]
                }),
                1.,
                12.,
            );
        };
        cheek(base, g.eave, white, 0.);
        if val {
            cheek(2.999, 3.219, red, 0.003);
            cheek(1.018, 1.089, blue, 0.003);
            m.patch(
                PAINT,
                VAL_GREEN,
                &(|u: f64, v: f64| {
                    // Both edges start on the slanted corner.
                    let edge_at = |k: usize| {
                        let mut from = 0.2;
                        for _ in 0..6 {
                            from = edge(x, val_sweep(from)[k])[2] - z;
                        }
                        let from = mix(from, join - z, u);
                        [from, val_sweep(from)[k]]
                    };
                    let ([a, lo], [b, hi]) = (edge_at(0), edge_at(1));
                    [sign * (x + d * 0.007), mix(lo, hi, v), sign * (z + mix(a, b, v))]
                }),
                8.,
                3.,
            );
            m.patch(
                PAINT,
                VAL_GREEN,
                &(|u: f64, v: f64| S(0.014)(d * half * mix(0.809 - 0.014 * v, 1., u), mix(1.45, 2.1 - 0.29 * u, v))),
                7.,
                3.,
            );
        } else if ever {
            m.patch(
                PAINT,
                blue,
                &(|u: f64, v: f64| {
                    let y = mix(2.115 + 0.276 * u, g.eave, v);
                    [sign * (x + d * 0.005), y, mix(edge(x, y)[2], join, u)]
                }),
                4.,
                2.,
            );
        }
    }
    for roof in [true, false] {
        m.patch(
            if roof { PAINT } else { TRIM },
            if roof { white } else { dark },
            &(|u: f64, v: f64| {
                let x = half * js::sin(js::PI * (u - 0.5));
                let y = if roof { cap(x) } else { base };
                [sign * x, y, mix(edge(x, y)[2], join, v)]
            }),
            32.,
            1.,
        );
    }
    if val {
        // From the low crown over the glass up to the full roof.
        m.patch(
            PAINT,
            white,
            &(|u: f64, v: f64| {
                let x = half * js::sin(js::PI * (u - 0.5));
                let rise = mix(brow, 1., js::sin(v * js::PI / 2.));
                let y = g.eave + rise * (f.height - g.eave) * js::pow(js::max(0., 1. - js::pow(x / half, 2.)), 0.29);
                [sign * x, y, sign * (join + VAL_BROW * v)]
            }),
            32.,
            6.,
        );
    }
    let sticker = |mat: Finish, rect: Rect, x: f64, y: f64, w: f64, h: f64| {
        let [u, v, du, dv] = rect;
        let label = S(0.023);
        for k in js::range(0., 12.) {
            let l = x + w * (0.5 - k / 12.);
            let r = l - w / 12.;
            m.card(mat, [u + k * du / 12., v, du / 12., dv], label(l, y + h / 2.), label(r, y + h / 2.), label(r, y - h / 2.), label(l, y - h / 2.));
        }
    };
    if val {
        sticker(INK, PLACARD.operator, 0.255, 1.246, 0.443, 0.147);
        sticker(DARK_GLYPH, if trailing { PLACARD.service } else { PLACARD.number }, 0.557, 3.098, 0.459, 0.166);
        m.wiper(S(0.036)(-0.574, 1.103), [S(0.049)(-0.352, 1.17), S(0.049)(0.327, 1.17)], || {
            m.rod(TRIM, dark, S(0.036)(-0.574, 1.103), S(0.049)(-0.249, 1.175), 0.013, 8., 0.013, true);
            m.rod(RUBBER, dark, S(0.049)(-0.352, 1.17), S(0.049)(0.327, 1.17), 0.012, 8., 0.012, true);
        });
    } else if kn {
        sticker(INK, PLACARD.operator, 0., 1.665, 0.824, 0.211);
        sticker(INK, if trailing { PLACARD.tail_number } else { PLACARD.number }, 0., 1.438, 0.551, 0.149);
        m.fill(TRIM, rgb(0x6a4024), &S(0.018), &[[-0.067, 0.834], [0.067, 0.834], [0.095, 1.143], [-0.095, 1.143]]);
        m.fill(LIGHT, rgb(0xff4315), &S(0.028), &[[-0.049, 0.857], [0.049, 0.857], [0.073, 1.116], [-0.073, 1.116]]);
        if !m.distant {
            for k in js::range(0., 7.) {
                m.sheet(PAINT, rgb(0x923619), &S(0.034), -0.051, 0.877 + k * 0.032, 0.051, 0.884 + k * 0.032, None);
            }
        }
    } else {
        sticker(GLYPH, PLACARD.number, 0., 1.495, 0.593, 0.238);
        sticker(DARK_GLYPH, PLACARD.operator, 0., 1.011, 1.72, 0.254);
        m.wiper(S(0.039)(0.047, 1.714), [S(0.058)(-0.272, 2.034), S(0.059)(-0.529, 2.648)], || {
            m.rod(TRIM, rgb(0x222931), S(0.004)(0.047, 1.714), S(0.067)(0.047, 1.714), 0.051, 12., 0.051, true);
            m.rod(TRIM, dark, S(0.039)(0.047, 1.714), S(0.058)(-0.291, 2.158), 0.024, 9., 0.024, true);
            m.rod(RUBBER, dark, S(0.058)(-0.272, 2.034), S(0.059)(-0.529, 2.648), 0.021, 7., 0.021, true);
        });
    }
    for d in SIDES {
        if val {
            m.round(TRIM, rgb(0x4c5051), &S(0.013), d * 0.652, 1.238, 0.203, 0.139, 0.028, 5.);
            m.round(
                if trailing { PAINT } else { LIGHT },
                if trailing { rgb(0x49494b) } else { rgb(0xfff2d7) },
                &S(0.022),
                d * 0.652,
                1.238,
                0.144,
                0.091,
                0.017,
                5.,
            );
        } else {
            if kn {
                m.fill(TRIM, rgb(0xa1a3a9), &S(0.033), &[[d * 0.497, 0.913], [d * 0.575, 1.063], [d * 1.047, 1.151], [d * 1.071, 0.913]]);
                m.fill(PAINT, white, &S(0.042), &[[d * 0.538, 0.931], [d * 0.596, 1.043], [d * 1.039, 1.126], [d * 1.053, 0.931]]);
                m.fill(
                    if trailing { LIGHT } else { PAINT },
                    if trailing { rgb(0xda2111) } else { rgb(0x671b24) },
                    &S(0.052),
                    &[[d * 0.603, 0.956], [d * 0.641, 1.021], [d * 0.8, 1.06], [d * 0.798, 0.956]],
                );
            }
            let bulb = |x: f64, y: f64, on: bool, active: f64, off: f64| {
                let l = d * x;
                m.rod(TRIM, dark, S(0.007)(l, y), S(0.054)(l, y), 0.113, 16., 0.113, true);
                m.rod(CHROME, rgb(0x898c92), S(0.054)(l, y), S(0.062)(l, y), 0.084, 16., 0.084, true);
                m.rod(if on { LIGHT } else { PAINT }, if on { active } else { off }, S(0.062)(l, y), S(0.077)(l, y), 0.064, 16., 0.064, true);
            };
            bulb(if kn { 0.939 } else { 0.964 }, if kn { 1.018 } else { 1.51 }, !trailing, rgb(0xffedcf), rgb(0x626263));
            if ever {
                bulb(1.193, 1.636, trailing, rgb(0xef2717), rgb(0x992324));
            }
        }
    }
    let P = |x: f64, y: f64, dz: f64| [x, y, sign * (z + dz)];
    m.box_(
        TRIM,
        rgb(0x252a2c),
        P(0., 0.629, 0.407),
        [
            if val {
                half * 1.86
            } else if kn {
                1.38
            } else {
                2.28
            },
            0.245,
            0.324,
        ],
    );
    m.box_(TRIM, rgb(0x35383c), P(0., 0.525, 0.267), [1.109, 0.051, 0.249]);
    m.box_(ALLOY, rgb(0x707373), P(0., 0.418, 0.088), [0.436, 0.076, 0.31]);
    m.housing(ALLOY, rgb(0x757575), P(0., 0.569, 0.047), [0.46, 0.236, 0.32], 0.04, 'z', 4.);
    if val {
        m.housing(TRIM, rgb(0x21272b), P(0., 0.749, 0.039), [0.486, 0.144, 0.259], 0.028, 'z', 4.);
        m.fill(PAINT, rgb(0xffc020), &(|x: f64, y: f64| P(x, y, -0.094)), &[[0., 0.805], [-0.053, 0.71], [0.053, 0.71]]);
        m.box_(RUBBER, rgb(0x21272b), P(0., 0.745, -0.097), [0.012, 0.035, 0.006]);
    }
    for d in SIDES {
        m.rod(TRIM, rgb(0x70787a), P(d * 0.109, 0.582, -0.078), P(d * 0.109, 0.582, -0.124), 0.101, 12., 0.101, true);
        m.rod(RUBBER, dark, P(d * 0.109, 0.582, -0.125), P(d * 0.109, 0.582, -0.136), 0.069, 12., 0.069, true);
        if !m.distant {
            m.rod(TRIM, rgb(0x777b7a), P(d * 0.348, 0.603, 0.284), P(d * 0.348, 0.63, 0.121), 0.074, 10., 0.074, true);
            m.box_(TRIM, rgb(0x454a4f), P(d * 0.327, 0.541, 0.169), [0.135, 0.206, 0.136]);
            for i in js::range(0., 4.) {
                m.box_(TRIM, rgb(0x797e80), P(d * 0.337, 0.482 + 0.039 * i, 0.084), [0.115, 0.019, 0.065]);
            }
            m.tube(
                RUBBER,
                rgb(0x272929),
                &[
                    P(d * 0.164, 0.419, 0.051),
                    P(d * 0.297, 0.322, 0.009),
                    P(d * 0.443, 0.301, 0.013),
                    P(d * 0.516, 0.342, 0.054),
                    P(d * 0.561, 0.541, 0.257),
                ],
                0.023,
                6.,
                false,
            );
            m.rod(TRIM, rgb(0x8c8483), P(d * 0.443, 0.301, 0.008), P(d * 0.493, 0.325, 0.033), 0.026, 7., 0.026, true);
        }
        if kn || ever {
            let skirt = |y: f64, inner: f64, outer: f64, front: f64| {
                vec![P(d * inner, y, front), P(d * outer, y, front + 0.046), P(d * outer, y, 0.814), P(d * inner, y, 0.814)]
            };
            let upper = if kn { skirt(0.761, 0.667, 1.104, 0.153) } else { skirt(0.757, 1.128, 1.592, 0.223) };
            let lower = if kn { skirt(0.154, 0.584, 0.992, 0.274) } else { skirt(0.417, 1.242, 1.482, 0.389) };
            m.loft(PAINT, if kn { white } else { blue }, &upper, &lower, true);
            m.quad(TRIM, dark, lower[0], lower[1], lower[2], lower[3], None, None, None);
            if kn && d == 1. {
                m.box_(PAINT, white, P(0., 0.186, 0.546), [1.912, 0.064, 0.54]);
            }
        } else {
            m.housing(TRIM, rgb(0x31353b), P(d * 0.744, 0.635, 0.245), [0.533, 0.273, 0.186], 0.032, 'z', 4.);
            m.box_(
                if trailing { LIGHT } else { PAINT },
                if trailing { rgb(0xeb2428) } else { rgb(0x8a1b1c) },
                P(d * 0.791, 0.649, 0.132),
                [0.247, 0.092, 0.04],
            );
        }
    }
    if !m.distant {
        let limit = half - 0.23;
        let h = if val { 1.374 } else { 1.816 };
        // The VAL keeps this sill thin, as three seats reach up to it.
        // https://2427junction.com/61a-8u107.jpg
        let [at, deep, rail] = if val { [0.47, 0.2, 0.61] } else { [0.613, 0.421, 0.795] };
        let shade = if val { rgb(0xd9d6cb) } else if kn { rgb(0xe2e5e8) } else { rgb(0xd3d1ca) };
        // White on Sillim and EverLine: 61a-8sl16.jpg, 61a-8y116.jpg.
        m.housing(TRIM, shade, P(0., (h + f.floor) / 2. - 0.018, at), [2. * limit, h - f.floor, deep], 0.037, 'z', 4.);
        let lid = if val { (RUBBER, rgb(0x202931)) } else { (LINING, shade) };
        m.box_(lid.0, lid.1, P(0., h - 0.023, at - 0.003), [2. * limit, 0.034, deep + 0.061]);
        m.tube(
            RAIL,
            rgb(0xaaaeb2),
            &[
                P(-limit, h - 0.053, rail),
                P(-limit, h + 0.093, rail),
                P(-limit + 0.06, h + 0.147, rail),
                P(limit - 0.06, h + 0.147, rail),
                P(limit, h + 0.093, rail),
                P(limit, h - 0.053, rail),
            ],
            0.015,
            10.,
            false,
        );
    }
}
