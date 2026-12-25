//! src/train/arex.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::util::*;
// AREX set 223. Contours estimated from the official Yongyu arrival film
// (PnVALjQA0xU 00:58, 02:37) and the Jan 10 mainline trial (_XKAIfdnQ1o
// 05:02, 05:45). The 20 m car spacing stays fixed at the platform doors.
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::printing::PLACARD;
use crate::train::shell::CarSpace;

const MASK: f64 = rgb(0x101824);
const SILVER: f64 = rgb(0xe0e5eb);
/// The one light blue of the outside, sampled in sun and shade from two sets of the
/// 2025 batch. https://www.fnnews.com/news/202509120831124939
pub const SKY: f64 = rgb(0x0a93d8);
/// The apron below the bumper is bare grey metal, darker than the nose.
const APRON: f64 = rgb(0xa6abb0);

// type Decals=Record<string,Rect>

pub fn airport_nose(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
    let front = g.front;
    let half = g.half;
    let eave = g.eave;
    let edge = |x: f64| eave + (f.height - eave) * js::pow(js::max(0., 1. - js::pow(x / half, 2.)), 0.29);
    // The taper at the eaves runs into the existing curved car roof. The
    // broad nose has a convex centre and much tighter radii at the shoulders.
    let face = |depth: f64| {
        move |x: f64, y: f64| {
            let q = js::abs(x) / half;
            let z = -10.39 + 0.455 * (y - 2.05) - 0.35 * js::max(0., 2.05 - y) + 0.82 * js::max(0., 1.03 - y);
            let rake = mix(z, front, js::pow(clamp((y - 3.41) / js::max(0.01, edge(x) - 3.41), 0., 1.), 2.));
            let s = q * q * 0.174 + 0.826 * (1. - js::sqrt(js::max(0., 1. - js::pow(q, 6.))));
            [x, y, mix(rake, front, s) - depth]
        }
    };
    let F = face(0.);
    let sill = 2.04;
    let header = 3.078;
    let glass = |y: f64| 0.961 + (y - sill) * 0.175;
    let brim = |y: f64| 0.764 + 0.301 * (y - 1.23);
    let strip = |material: Finish, color: f64, lo: f64, hi: f64, left: &dyn Fn(f64) -> f64, right: &dyn Fn(f64) -> f64, n: f64, depth: f64| {
        let S = face(depth);
        m.patch(
            material,
            color,
            &(|u: f64, v: f64| {
                let y = mix(lo, hi, v);
                S(mix(left(y), right(y), u), y)
            }),
            n,
            js::max(2., js::ceil((hi - lo) * 6.)),
        );
    };
    let span = |material: Finish, color: f64, lo: f64, hi: f64, r: &dyn Fn(f64) -> f64, depth: f64| {
        strip(material, color, lo, hi, &(|y: f64| -r(y)), &r, 28., depth);
    };
    // The apron hides the automatic coupler.
    span(PAINT, APRON, 0.239, 0.659, &(|_: f64| half), 0.);
    span(ALLOY, rgb(0xcad0d8), 0.659, 1.254, &(|_: f64| half), 0.);
    m.patch(
        TRIM,
        rgb(0x3c424b),
        &(|u: f64, v: f64| {
            let x = (u - 0.5) * 2. * half;
            let z = F(x, 0.239)[2];
            [x, 0.239, mix(z, front, v)]
        }),
        28.,
        1.,
    );
    span(PAINT, MASK, 1.254, sill, &brim, 0.);
    span(PANE, rgb(0x2c4757), sill, header, &glass, 0.);
    span(PAINT, MASK, header, 3.45, &brim, 0.);
    for d in SIDES {
        strip(PAINT, MASK, sill, header, &(|y: f64| d * glass(y)), &(|y: f64| d * brim(y)), 3., 0.);
        strip(PAINT, SILVER, 1.254, TIP[0], &(|y: f64| d * brim(y)), &(|_: f64| d * half), 10., 0.);
        // A tapered quarter light extends the cab window around each cheek.
        let post = |y: f64| js::min(half - 0.006, brim(y) + 0.298);
        strip(PAINT, SILVER, 1.883, 3.158, &(|y: f64| d * brim(y)), &(|y: f64| d * post(y)), 10., 0.);
        strip(PANE, rgb(0x1f3448), 1.883, 3.158, &(|y: f64| d * post(y)), &(|_: f64| d * half), 10., 0.);
        strip(RUBBER, rgb(0x18212c), 1.883, 3.158, &(|y: f64| d * post(y)), &(|y: f64| d * js::min(half, post(y) + 0.034)), 2., 0.006);
        strip(PAINT, SILVER, 3.158, 3.45, &(|y: f64| d * brim(y)), &(|_: f64| d * half), 10., 0.);
        strip(PAINT, SKY, 1.94, 3.45, &(|y: f64| d * brim(y)), &(|y: f64| d * (brim(y) + 0.071 * (y - 1.94))), 4., 0.009);
        strip(PAINT, SKY, 3.389, 3.45, &(|y: f64| d * (brim(y) + 0.068 * (y - 1.94))), &(|_: f64| d * half), 5., 0.01);
        // The ribbon of the side ends in a point below the quarter light.
        let tip = |y: f64| d * mix(half, post(y), js::pow((y - TIP[0]) / (TIP[1] - TIP[0]), 1.8));
        strip(PAINT, SILVER, TIP[0], TIP[1], &(|y: f64| d * brim(y)), &tip, 10., 0.);
        strip(PAINT, SKY, TIP[0], TIP[1], &tip, &(|_: f64| d * half), 8., 0.);
        // Behind the edges where the columns do not meet.
        strip(PAINT, SILVER, TIP[0] - 0.05, TIP[1] + 0.03, &(|y: f64| d * brim(y)), &(|_: f64| d * half), 24., -0.014);
        strip(RUBBER, rgb(0x090f13), sill, header, &(|y: f64| d * glass(y)), &(|y: f64| d * (glass(y) + 0.042)), 2., 0.009);
        // Flush smoked housings follow the front mould. Only the two outboard
        // red elements light at the trailing end.
        let lamp = |a: f64, b: f64, h: f64, mat: Finish, color: f64, lift: f64| {
            let S = face(lift);
            m.patch(
                mat,
                color,
                &(|u: f64, v: f64| {
                    let t = mix(a, b, u);
                    S(d * (0.891 + 0.497 * t + 0.072 * v), 1.301 + 0.217 * t + h * v + 0.024 * t * t)
                }),
                8.,
                2.,
            );
        };
        lamp(-0.045, 1., 0.165, CHROME, rgb(0xcbd2d8), 0.014);
        lamp(0., 0.96, 0.151, RUBBER, rgb(0x10161f), 0.024);
        for j in js::range(0., 5.) {
            let t = 0.139 + j * 0.165;
            let x = d * (0.932 + 0.494 * t);
            let y = 1.373 + 0.241 * t;
            let on = if rear { j >= 3. } else { j < 3. };
            m.round(CHROME, rgb(0x8f9398), &face(0.043), x, y, 0.077, 0.077, 0.038, 3.);
            m.round(
                if on { if rear { LIGHT } else { LED } } else { TRIM },
                if on {
                    if rear { rgb(0xff2222) } else { rgb(0xfdfaff) }
                } else if j < 3. {
                    rgb(0x737d83)
                } else {
                    rgb(0x591d25)
                },
                &face(0.051),
                x,
                y,
                0.06,
                0.06,
                0.03,
                3.,
            );
        }
        // Pair of parked blades on the uninterrupted windscreen.
        let arm = face(0.036);
        let point = arm(d * 0.14, 1.995);
        let joint = arm(d * 0.792, 2.393);
        m.upright_wiper(&[[point, joint], [arm(d * 0.16, 1.974), arm(d * 0.791, 2.36)]], [arm(d * 0.758, 2.147), arm(d * 0.864, 2.902)], || {
            m.rod(TRIM, rgb(0x24272c), point, joint, 0.014, 8., 0.014, true);
            m.rod(TRIM, rgb(0x363c41), arm(d * 0.16, 1.974), arm(d * 0.791, 2.36), 0.007, 8., 0.007, true);
            m.rod(RUBBER, rgb(0x15191e), arm(d * 0.758, 2.147), arm(d * 0.864, 2.902), 0.012, 8., 0.012, true);
            m.rod(TRIM, rgb(0x464c53), face(0.018)(d * 0.14, 1.995), point, 0.047, 10., 0.047, true);
        });
        // Join the lower front to the side of the cab without a floating sill.
        m.quad(
            PAINT,
            APRON,
            [d * half, 0.239, front],
            [d * half, 0.239, -9.02],
            [d * half, 0.659, -8.59],
            [d * half, 0.659, front],
            None,
            None,
            None,
        );
        m.sheet(ALLOY, rgb(0xcad0d8), &side_at(d * half), front, 0.659, -8.59, 0.925, None);
    }
    // Rounded header, blue accents and painted A-pillars converge at the roof.
    m.patch(
        PAINT,
        MASK,
        &(|u: f64, v: f64| {
            let x = half * js::sin((u - 0.5) * js::PI);
            F(x, mix(3.45, edge(x), v))
        }),
        36.,
        8.,
    );
    let lip = |x: f64| 1.343 - 0.15 * js::pow(x / 0.938, 2.);
    m.patch(
        PAINT,
        SILVER,
        &(|u: f64, v: f64| {
            let x = half * js::sin((u - 0.5) * js::PI);
            let bottom = 0.907 + 0.334 * js::pow(x / half, 4.);
            face(0.021)(x, mix(bottom, js::max(lip(x), 1.268 + 0.067 * js::pow(x / half, 6.)), v))
        }),
        36.,
        5.,
    );
    m.tube(
        TRIM,
        rgb(0x3c424b),
        &js::range(0., 24.)
            .map(|i| {
                let y = 0.239 + 1.102 * i / 23.;
                face(if y < 0.88 { 0.008 } else { 0.03 })(0., y)
            })
            .collect::<Vec<_>>(),
        0.007,
        6.,
        false,
    );
    m.tube(TRIM, rgb(0x555e6a), &js::range(0., 49.).map(|i| (i / 24. - 1.) * 0.79).map(|x| face(0.028)(x, lip(x) + 0.002)).collect::<Vec<_>>(), 0.011, 6., false);
    for d in SIDES {
        for y in [1.41, 1.81] {
            m.round(CHROME, rgb(0xbfc7cd), &face(0.011), d * 0.575, y, 0.032, 0.032, 0.016, 5.);
        }
    }
    for y in [sill, header] {
        span(RUBBER, rgb(0x0b0d12), y - 0.021, y + 0.021, &(|yy: f64| glass(yy) + 0.025), 0.009);
    }
    // Divide the print into strips, otherwise the flat corners lift off the
    // compound curvature and the centre clips through the destination board.
    let label = |rect: Rect, x: f64, y: f64, w: f64, h: f64, finish: Finish| {
        let [a, b, c, e] = rect;
        let S = face(0.025);
        for i in js::range(0., 12.) {
            let l = x + w * (0.5 - i / 12.);
            let r = l - w / 12.;
            m.card(finish, [a + i * c / 12., b, c / 12., e], S(l, y + h / 2.), S(r, y + h / 2.), S(r, y - h / 2.), S(l, y - h / 2.));
        }
    };
    label(if rear { PLACARD.service } else { PLACARD.number }, -0.576, 1.911, 0.332, 0.096, GLYPH);
    label(PLACARD.operator, 0., 1.631, 0.796, 0.209, GLYPH);
    span(TRIM, rgb(0x303844), 3.144, 3.45, &(|_: f64| 0.772), 0.011);
    label(PLACARD.destination, 0., 3.296, 1.472, 0.265, INK);
    // The windscreen overhangs the original cab. Close the resulting gap
    // with an anti-glare shelf stepped down at the right-hand console.
    for [a, b, y] in [[-1.36, 0.303, 2.211], [0.303, 1.34, 1.967]] {
        m.patch(
            DESK,
            rgb(0x252831),
            &(|u: f64, v: f64| {
                let x = mix(a, b, u);
                [x, mix(y, 2.018, v), mix(front + 0.04, F(x, 2.018)[2] + 0.01, v)]
            }),
            14.,
            2.,
        );
        m.sheet(DESK, rgb(0x212731), &(|x: f64, y: f64| [x, y, front + 0.01]), a, 0.934, b, y, None);
    }
    m.quad(DESK, rgb(0x1f2630), [0.303, 2.211, front], [0.303, 1.967, front], F(0.303, 2.018), F(0.303, 2.018), None, None, None);
}

/// The ribbon falls from the top of the dark band over the first window to its lowest
/// point behind the crew door, then narrows to the tip on the cheek of the nose.
/// https://www.fnnews.com/news/202509120831124939
const LOWEST: f64 = -8.65;
fn ribbon_low(z: f64) -> f64 {
    if z < LOWEST { mix(1.33, TIP[0], (LOWEST - z) / 0.87) } else { js::min(DARK_TOP, 1.33 + 0.393 * (z - LOWEST)) }
}
fn ribbon_high(z: f64) -> f64 {
    if z < -9.2 {
        mix(2., TIP[1], clamp((-9.2 - z) / 0.32, 0., 1.))
    } else if z < LOWEST {
        mix(2.49, 2., (LOWEST - z) / 0.55)
    } else {
        js::min(DARK_TOP, 2.49 + 0.184 * (z - LOWEST))
    }
}
const DARK_TOP: f64 = 3.158;
/// Height of the ribbon where the side meets the nose.
const TIP: [f64; 2] = [1.52, 1.883];

/// The part of the ribbon between `a` and `b`, cut out around a light given by its
/// centre, size and corner radius. A door leaf passes its closed place and carries its part.
pub fn airport_ribbon(m: &CoachMesh, x: f64, a: f64, b: f64, [cz, cy, w, h, r]: [f64; 5]) {
    let S = side_at(x);
    // Short walls have no window.
    let (w, h, r) = (if w < 0.15 { -1. } else { w + 0.024 }, h + 0.024, r + 0.012);
    let mut cuts: Vec<f64> = js::range(0., 7.)
        .flat_map(|i| {
            let d = w / 2. - r * (1. - js::sin(i * js::PI / 12.));
            [cz - d, cz + d]
        })
        .chain([a, b, LOWEST, -9.2])
        .chain(js::range(1., js::ceil((b - a) / 0.2)).map(|i| a + 0.2 * i))
        .filter(|z| *z >= a && *z <= b)
        .collect();
    cuts.sort_by(f64::total_cmp);
    let half = |z: f64| {
        let d = clamp(js::abs(z - cz) - w / 2. + r, 0., r);
        h / 2. - r + js::sqrt(r * r - d * d)
    };
    let part = |p: f64, q: f64, lo: &dyn Fn(f64) -> f64, hi: &dyn Fn(f64) -> f64| {
        let (l0, l1) = (lo(p), lo(q));
        let (h0, h1) = (js::max(l0, hi(p)), js::max(l1, hi(q)));
        if h0 - l0 > 0.001 || h1 - l1 > 0.001 {
            m.quad(PAINT, SKY, S(p, l0), S(q, l1), S(q, h1), S(p, h0), None, None, None);
        }
    };
    for pair in cuts.windows(2) {
        let [p, q] = [pair[0], pair[1]];
        if q - p < 0.0005 {
            continue;
        }
        if js::abs((p + q) / 2. - cz) < w / 2. {
            part(p, q, &ribbon_low, &|z: f64| js::min(ribbon_high(z), cy - half(z)));
            part(p, q, &|z: f64| js::max(ribbon_low(z), cy + half(z)), &ribbon_high);
        } else {
            part(p, q, &ribbon_low, &ribbon_high);
        }
    }
}

/// The dark top of the nose runs on over the front of the roof, above a line that thins
/// out over the first window. The rest of the roof edge is plain.
pub fn airport_crown(m: &CoachMesh, x: f64, front: f64, eave: f64, height: f64) {
    const END: f64 = -5.9;
    let side = js::sign(x);
    let out = js::abs(x) + 0.006;
    // The same steps as the roof below it.
    m.patch(
        PAINT,
        MASK,
        &(|u: f64, v: f64| {
            let a = u * js::PI / 2.;
            [side * out * js::sin(a), eave + 0.006 + (height - eave) * js::pow(js::max(0., js::cos(a)), 0.58), mix(front, END, v)]
        }),
        if m.detailed { 16. } else { 7. },
        1.,
    );
    let S = side_at(x + side * 0.01);
    m.fill(PAINT, SKY, &S, &[[front, eave - 0.13], [front, eave + 0.004], [END, eave + 0.004], [END, eave - 0.012]]);
}

/// `light` is the window or the pane of the leaf, as for `airport_ribbon`.
pub fn airport_stripe(m: &CoachMesh, f: &TrainSpec, x: f64, a: f64, b: f64, cab: bool, door: bool, light: [f64; 5]) {
    let S = side_at(x + js::sign(x) * 0.005);
    let y0 = if door { f.floor + 0.013 } else { f.floor - 0.225 };
    m.sheet(ALLOY, f.body, &S, a, y0, b, 1.818, None);
    if !door {
        m.sheet(ALLOY, f.body, &S, a, DARK_TOP, b, f.height - 0.251, None);
    }
    // Three thin lines in one colour. They stop behind the name on the first car.
    for i in js::range(0., 3.) {
        let y = 1.073 + i * 0.19;
        let start = if cab { js::max(a, -3.85 - i * 0.1) } else { a };
        if start < b {
            m.sheet(PAINT, SKY, &side_at(x + js::sign(x) * 0.008), start, y, b, y + 0.055, None);
        }
    }
    if cab && a < -4. {
        airport_ribbon(m, x + js::sign(x) * 0.012, a, js::min(b, -3.9), light);
    }
}

pub fn airport_side(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, side: f64, a: f64, b: f64, j: f64, cab: bool, light: [f64; 5]) {
    let x = g.half * side;
    let mid = (a + b) / 2.;
    airport_stripe(m, f, x, a, b, cab, false, light);
    if j == 1. || j == 3. {
        let S = side_at(x + side * 0.011);
        let mid = if cab && j == 1. { mid - 0.15 } else { mid };
        if !cab || j == 3. {
            m.sheet(ALLOY, f.body, &S, mid - 0.983, 1.05, mid + 0.983, 1.682, None);
        }
        m.sticker(DARK_GLYPH, PLACARD.emblem, &side_at(x + side * 0.014), mid, 1.404, -side * 1.722, 0.483);
    }
    if j == 2. {
        let S = side_at(x + side * 0.007);
        m.round(RUBBER, rgb(0x11171c), &S, mid, 3.037, 0.816, 0.18, 0.026, 5.);
        m.sticker(INK, PLACARD.destination, &side_at(x + side * 0.012), mid, 3.04, -side * 0.739, 0.148);
    }
}
