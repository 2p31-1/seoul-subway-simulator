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
    // Complete the dark skirt around the normally hidden automatic coupler.
    span(TRIM, rgb(0x555960), 0.239, 0.659, &(|_: f64| half), 0.);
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
        strip(PAINT, SILVER, 1.254, 1.741, &(|y: f64| d * brim(y)), &(|_: f64| d * half), 10., 0.);
        // A tapered quarter light extends the cab window around each cheek.
        let post = |y: f64| js::min(half - 0.006, brim(y) + 0.298);
        strip(PAINT, SILVER, 1.883, 3.158, &(|y: f64| d * brim(y)), &(|y: f64| d * post(y)), 10., 0.);
        strip(PANE, rgb(0x1f3448), 1.883, 3.158, &(|y: f64| d * post(y)), &(|_: f64| d * half), 10., 0.);
        strip(RUBBER, rgb(0x18212c), 1.883, 3.158, &(|y: f64| d * post(y)), &(|y: f64| d * js::min(half, post(y) + 0.034)), 2., 0.006);
        strip(PAINT, SILVER, 3.158, 3.45, &(|y: f64| d * brim(y)), &(|_: f64| d * half), 10., 0.);
        strip(PAINT, f.band, 1.94, 3.45, &(|y: f64| d * brim(y)), &(|y: f64| d * (brim(y) + 0.071 * (y - 1.94))), 4., 0.009);
        strip(PAINT, f.band, 3.389, 3.45, &(|y: f64| d * (brim(y) + 0.068 * (y - 1.94))), &(|_: f64| d * half), 5., 0.01);
        let tip = |y: f64| d * mix(half, post(y), (y - 1.741) / 0.142);
        strip(PAINT, SILVER, 1.741, 1.883, &(|y: f64| d * brim(y)), &tip, 10., 0.);
        strip(PAINT, f.band, 1.741, 1.883, &tip, &(|_: f64| d * half), 6., 0.);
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
            TRIM,
            rgb(0x555960),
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
    m.tube(TRIM, rgb(0x555e6a), &js::range(0., 21.).map(|i| face(0.03)((i - 10.) * 0.079, lip((i - 10.) * 0.079))).collect::<Vec<_>>(), 0.007, 6., false);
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

// All colour breaks on a leaf use the same moving local origin as its glass.
// Restrict the blue diagonal to solid areas below and beside the windows.
pub fn airport_stripe(m: &CoachMesh, f: &TrainSpec, x: f64, a: f64, b: f64, cab: bool, door: bool) {
    let S = side_at(x + js::sign(x) * 0.005);
    let y0 = if door { f.floor + 0.013 } else { f.floor - 0.225 };
    m.sheet(ALLOY, f.body, &S, a, y0, b, 1.818, None);
    if !door {
        m.sheet(ALLOY, f.body, &S, a, 3.158, b, f.height - 0.251, None);
    }
    let start = if cab { js::max(a, -5.32) } else { a };
    if start < b {
        for i in js::range(0., 3.) {
            let y = 1.166 + i * 0.188;
            m.sheet(PAINT, if i == 2. { f.accent } else { f.band }, &side_at(x + js::sign(x) * 0.008), start, y, b, y + 0.082, None);
        }
    }
    if cab && a < -4.46 {
        let end = js::min(-4.46, b);
        let patch = |color: f64, lower: &dyn Fn(f64) -> f64, upper: &dyn Fn(f64) -> f64, offset: f64| {
            let plane = side_at(x + js::sign(x) * offset);
            m.patch(
                PAINT,
                color,
                &(|u: f64, v: f64| {
                    let z = mix(a, end, u);
                    plane(z, mix(lower(z), upper(z), v))
                }),
                8.,
                1.,
            );
        };
        let low = |z: f64| js::max(y0, js::min(1.818, 1.124 + 0.421 * (z + 7.9)));
        let high = |z: f64| js::min(1.818, low(z) + 0.725);
        patch(SILVER, &(|z: f64| js::max(y0, low(z) - 0.243)), &low, 0.009);
        patch(f.band, &(|z: f64| js::max(y0, low(z))), &high, 0.012);
        // The diagonal intersects the door jams on both sides of the glass.
        let rise = |z: f64| js::min(3.441, 1.816 + 0.44 * (z + 7.9));
        let mark = |a: f64, b: f64, h: f64| {
            let S = side_at(x + js::sign(x) * 0.012);
            m.patch(
                PAINT,
                f.band,
                &(|u: f64, v: f64| {
                    let z = mix(a, b, u);
                    S(z, mix(1.817, js::min(h, rise(z)), v))
                }),
                2.,
                1.,
            );
        };
        if door {
            mark(a, a + 0.064, 2.96);
            mark(b - 0.064, b, 2.96);
        } else if end - a < 0.3 {
            mark(a, end, 2.96);
        } else {
            mark(a, a + 0.685, 3.03);
            m.fill(
                PAINT,
                f.band,
                &side_at(x + js::sign(x) * 0.012),
                &[[a + 0.685, 2.895], [a + 0.685, rise(a + 0.685)], [-4.944, 3.446], [-4.31, 3.446]],
            );
        }
    }
}

pub fn airport_side(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, side: f64, a: f64, b: f64, j: f64, cab: bool) {
    let x = g.half * side;
    let mid = (a + b) / 2.;
    airport_stripe(m, f, x, a, b, cab, false);
    if j == 1. || j == 3. {
        let S = side_at(x + side * 0.011);
        m.sheet(ALLOY, f.body, &S, mid - 0.983, 1.157, mid + 0.983, 1.682, None);
        m.sticker(DARK_GLYPH, PLACARD.emblem, &side_at(x + side * 0.014), mid, 1.404, -side * 1.722, 0.483);
    }
    if j == 2. {
        let S = side_at(x + side * 0.007);
        m.round(RUBBER, rgb(0x11171c), &S, mid, 3.037, 0.816, 0.18, 0.026, 5.);
        m.sticker(INK, PLACARD.destination, &side_at(x + side * 0.012), mid, 3.04, -side * 0.739, 0.148);
    }
}
